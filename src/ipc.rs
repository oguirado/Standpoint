use crate::{
    Fault, Result,
    authority::{
        Operation, Output, Service,
        run_executor::{Published, Report, RunJob},
    },
    budget::{BudgetReport, Calibration, Kind, RequestBudget, WireBudget},
    environment::{temporary_overflow_uid, trusted_directory_owner_mode, untrusted_directory},
    frame::{self, Frame, MAX_BODY},
    require, run_protocol as run,
    run_reactor::{Control as RunControl, Input as RunInput, Owner},
    token,
};
use nix::sys::socket::{UnixCredentials, getsockopt, sockopt::PeerCredentials};
use rustix::{
    event::{PollFd, PollFlags, poll},
    process::getuid,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json, value::RawValue};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{ErrorKind, Read, Write},
    net::Shutdown,
    ops::{Deref, DerefMut},
    os::unix::{
        fs::{FileTypeExt, MetadataExt, PermissionsExt},
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    sync::{
        Arc, Condvar, LockResult, Mutex, MutexGuard, PoisonError, TryLockError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

/// Room for a plan of the largest size. It is a string in its request, where a quote that JSON had
/// written with one backslash takes four bytes.
const HEADER: usize = 2 * crate::run_protocol::MAX_REQUEST_BYTES + 128 * 1024;
/// The longest header of an ordinary reply.
const REPLY_HEADER: usize = 256 * 1024;
fn request_kind(op: Option<&str>) -> Kind {
    match op {
        Some("open_owned_browser" | "open_program") => Kind::OwnedOpen,
        Some("close" | "detach") => Kind::Teardown,
        _ => Kind::Ordinary,
    }
}

fn request_budget(kind: Kind) -> RequestBudget {
    RequestBudget::current(kind)
}

fn peer(s: &UnixStream, uid: u32) -> Result<UnixCredentials> {
    // Linux can report PID zero for a same-UID peer outside this PID namespace.
    // rustix::net::UCred cannot represent that PID.
    let p = getsockopt(s, PeerCredentials).map_err(Fault::runtime)?;
    require(p.uid() == uid, "peer_uid_mismatch")?;
    Ok(p)
}
pub(crate) fn connect_local(path: &Path) -> Result<UnixStream> {
    local_socket(path).map_err(Fault::runtime)
}

fn local_socket(path: &Path) -> rustix::io::Result<UnixStream> {
    use rustix::net::{self, AddressFamily, SocketAddrUnix, SocketFlags, SocketType};
    let address = SocketAddrUnix::new(path)?;
    let fd = net::socket_with(
        AddressFamily::UNIX,
        SocketType::STREAM,
        SocketFlags::NONBLOCK | SocketFlags::CLOEXEC,
        None,
    )?;
    net::connect(&fd, &address)?;
    rustix::io::ioctl_fionbio(&fd, false)?;
    Ok(UnixStream::from(fd))
}

fn connect_until(path: &Path, end: Instant) -> Result<UnixStream> {
    use rustix::io::Errno;
    let mut attempt = 0;
    loop {
        remaining(end)?;
        match local_socket(path) {
            Ok(socket) => {
                remaining(end)?;
                return Ok(socket);
            }
            Err(Errno::AGAIN) => {
                thread::sleep(remaining(end)?.min(RequestBudget::backoff(attempt)));
                attempt += 1;
            }
            Err(Errno::INTR) => continue,
            Err(error) => return Err(Fault::runtime(error)),
        }
    }
}

pub(crate) fn endpoint(path: &Path) -> Result<&Path> {
    check_socket_length(path)?;
    require(
        path.is_absolute()
            && !path.as_os_str().as_encoded_bytes().contains(&0)
            && path.file_name().is_some(),
        "invalid_endpoint",
    )?;
    let dir = path
        .parent()
        .ok_or_else(|| Fault::refuse("invalid_endpoint"))?;
    private_endpoint_directory(dir)?;
    Ok(dir)
}

pub(crate) fn check_socket_length(path: &Path) -> Result<()> {
    const LIMIT: usize = 107;
    let length = path.as_os_str().len();
    if length > LIMIT {
        let mut fault = Fault::refuse("socket_path_too_long");
        fault.detail = format!("private socket path is {length} bytes (limit {LIMIT} bytes)");
        return Err(fault);
    }
    Ok(())
}

fn private_endpoint_directory(dir: &Path) -> Result<()> {
    let m = fs::symlink_metadata(dir)?;
    require(
        dir.is_absolute()
            && dir.canonicalize()? == dir
            && m.is_dir()
            && m.uid() == getuid().as_raw()
            && m.mode() & 0o7777 == 0o700,
        "invalid_endpoint",
    )?;
    let overflow_uid = temporary_overflow_uid();
    for ancestor in dir.ancestors().skip(1) {
        let m = fs::symlink_metadata(ancestor)?;
        require(m.is_dir(), "invalid_endpoint")?;
        if !trusted_directory_owner_mode(ancestor, &m, overflow_uid) {
            return Err(untrusted_directory("invalid_endpoint", ancestor, &m));
        }
    }
    Ok(())
}
fn check_socket(path: &Path) -> Result<fs::Metadata> {
    endpoint(path)?;
    let m = fs::symlink_metadata(path)?;
    require(
        m.file_type().is_socket() && m.uid() == getuid().as_raw() && m.mode() & 0o777 == 0o600,
        "invalid_socket",
    )?;
    Ok(m)
}
fn remaining(end: Instant) -> Result<Duration> {
    end.checked_duration_since(Instant::now())
        .filter(|d| !d.is_zero())
        .ok_or_else(|| Fault::refuse("deadline"))
}
fn wire_io(error: std::io::Error, end: Instant) -> Fault {
    if matches!(error.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock)
        && let Err(expired) = remaining(end)
    {
        return expired;
    }
    Fault::runtime(error)
}
fn read_exact(s: &mut UnixStream, buf: &mut [u8], end: Instant) -> Result<()> {
    read_exact_with(s, buf, end, |_| {})
}
fn read_exact_with(
    s: &mut UnixStream,
    mut buf: &mut [u8],
    end: Instant,
    mut received: impl FnMut(&[u8]),
) -> Result<()> {
    while !buf.is_empty() {
        s.set_read_timeout(Some(remaining(end)?))?;
        let n = match s.read(buf) {
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            result => result.map_err(|error| wire_io(error, end))?,
        };
        require(n != 0, "truncated_message")?;
        received(&buf[..n]);
        buf = &mut buf[n..];
    }
    remaining(end).map(drop)
}
fn header<T: DeserializeOwned>(s: &mut UnixStream, end: Instant) -> Result<T> {
    decode_header(|buf| read_exact(s, buf, end))
}
fn decode_header<T: DeserializeOwned>(mut read: impl FnMut(&mut [u8]) -> Result<()>) -> Result<T> {
    let mut size = [0; 4];
    read(&mut size)?;
    let n = u32::from_be_bytes(size) as usize;
    require(n > 0 && n <= HEADER, "invalid_header_length")?;
    let mut data = vec![0; n];
    read(&mut data)?;
    Ok(serde_json::from_slice(&data)?)
}
fn send(s: &mut UnixStream, msg: &impl Serialize, body: &[u8], end: Instant) -> Result<()> {
    let h = serde_json::to_vec(msg)?;
    send_header(s, &h, body, end)
}

fn send_header(s: &mut UnixStream, h: &[u8], body: &[u8], end: Instant) -> Result<()> {
    write_packet(h, body, |mut buf| {
        while !buf.is_empty() {
            s.set_write_timeout(Some(remaining(end)?))?;
            let n = match s.write(buf) {
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                result => result.map_err(|error| wire_io(error, end))?,
            };
            require(n != 0, "short_write")?;
            buf = &buf[n..];
        }
        Ok(())
    })
}

fn write_packet(h: &[u8], body: &[u8], mut write: impl FnMut(&[u8]) -> Result<()>) -> Result<()> {
    require(
        h.len() <= HEADER && body.len() <= MAX_BODY,
        "invalid_length",
    )?;
    for buf in [&(h.len() as u32).to_be_bytes()[..], h, body] {
        write(buf)?;
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    version: u8,
    request_id: String,
    body_len: usize,
    op: String,
    args: Box<RawValue>,
    custody: Option<Custody>,
    budget: Option<WireBudget>,
    #[serde(default)]
    proposal_control: bool,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Custody {
    host: String,
    epoch: u64,
}
impl Request {
    fn validate(&self) -> Result<()> {
        require(
            self.version == 1
                && if self.op == "run" {
                    (1..=run::MAX_REQUEST_BYTES).contains(&self.body_len)
                } else {
                    self.body_len == 0
                }
                && (self.custody.is_none() || matches!(self.op.as_str(), "close" | "detach"))
                && (!self.proposal_control || self.op == "propose")
                && self.request_id.len() == 48
                && self.request_id.bytes().all(|b| b.is_ascii_hexdigit()),
            "invalid_request",
        )
    }
    fn operation(&self) -> Result<Operation> {
        self.validate()?;
        require(self.body_len == 0, "invalid_request")?;
        Ok(serde_json::from_str(&format!(
            "{{\"op\":{},\"args\":{}}}",
            serde_json::to_string(&self.op)?,
            self.args
        ))?)
    }
}
fn envelope(op: &Operation, id: &str) -> Result<Value> {
    Ok(request_header(serde_json::to_value(op)?, id))
}
fn request_header(mut request: Value, id: &str) -> Value {
    request["version"] = json!(1);
    request["request_id"] = json!(id);
    request["body_len"] = json!(0);
    request
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply<T> {
    version: u8,
    request_id: String,
    body_len: usize,
    result: Option<T>,
    error: Option<Fault>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    native_timing: Option<Value>,
}
/// Bytes an ordinary reply header leaves for its result value.
pub(crate) fn result_room() -> usize {
    let frame = encode_reply(&"0".repeat(48), Ok((Value::Null, vec![])), None)
        .map_or(REPLY_HEADER, |(header, _)| header.len());
    REPLY_HEADER.saturating_sub(frame) + "null".len()
}
fn encode_reply(
    id: &str,
    result: Result<Output>,
    native_timing: Option<Value>,
) -> Result<(Vec<u8>, Vec<u8>)> {
    let (v, e, body) = match result {
        Ok((v, body)) => (Some(v), None, body),
        Err(e) => (None, Some(e), vec![]),
    };
    let mut envelope = Reply {
        version: 1,
        request_id: id.into(),
        body_len: body.len(),
        result: v,
        error: e,
        native_timing,
    };
    let mut header = serde_json::to_vec(&envelope)?;
    if header.len() > REPLY_HEADER {
        let frame_timing = envelope.native_timing.take();
        let result_timing = envelope
            .result
            .as_mut()
            .and_then(Value::as_object_mut)
            .and_then(|result| result.remove("_native_timing"));
        // A terminal receipt is persisted and rejoined by exact content.
        if frame_timing.is_some() || result_timing.is_some() {
            header = serde_json::to_vec(&envelope)?;
        }
    }
    Ok((header, body))
}
fn reply(s: &mut UnixStream, id: &str, result: Result<Output>, end: Instant) -> Result<()> {
    let native_timing = result
        .as_ref()
        .is_ok_and(|(_, body)| !body.is_empty())
        .then(crate::authority::native_timing)
        .flatten();
    let (header, body) = encode_reply(id, result, native_timing)?;
    require(header.len() <= REPLY_HEADER, "invalid_length")?;
    send_header(s, &header, &body, end)
}
fn receive(s: &mut UnixStream, id: &str, end: Instant, capture: Option<&str>) -> Result<Received> {
    let r: Reply<Box<RawValue>> = header(s, end)?;
    require(
        r.version == 1
            && r.request_id == id
            && r.body_len <= MAX_BODY
            && r.error.is_some() != r.result.is_some(),
        "invalid_reply",
    )?;
    if let Some(e) = r.error {
        require(r.body_len == 0, "invalid_reply")?;
        return Err(e);
    }
    let raw = r.result.unwrap();
    if let Some(session) = capture {
        let f: Frame = serde_json::from_str(raw.get())?;
        f.verify(session, r.body_len)?;
        let t = Instant::now();
        let mut bytes = vec![0; r.body_len];
        let mut digest = Sha256::new();
        read_exact_with(s, &mut bytes, end, |chunk| digest.update(chunk))?;
        let transfer = frame::ns(t);
        require(
            crate::hex(&digest.finalize()) == f.sha256,
            "invalid_frame_digest",
        )?;
        let mut result = serde_json::to_value(&f)?;
        result["transfer_ns"] = json!(transfer);
        if let Some(timing) = r.native_timing {
            result["_native_timing"] = timing;
        }
        Ok(Received {
            result,
            frame: Some(f),
            bytes,
            credit: None,
            budget: None,
        })
    } else {
        require(r.body_len == 0, "unexpected_body")?;
        Ok(Received {
            result: serde_json::from_str(raw.get())?,
            frame: None,
            bytes: vec![],
            credit: None,
            budget: None,
        })
    }
}

pub struct Credit {
    channel: UnixStream,
    op: Operation,
    id: String,
}
impl Credit {
    /// Pin the exact process that delivered this frame on its retained credit channel.
    pub fn peer_pin(&self, path: &Path) -> Result<PeerPin> {
        let socket = check_socket(path)?;
        peer_pin(&self.channel, &socket)
    }

    pub fn release(mut self) -> Result<()> {
        let end = Instant::now() + Duration::from_secs(2);
        send(&mut self.channel, &envelope(&self.op, &self.id)?, &[], end)?;
        receive(&mut self.channel, &self.id, end, None)?;
        Ok(())
    }
}
pub struct Received {
    pub frame: Option<Frame>,
    pub result: Value,
    pub bytes: Vec<u8>,
    pub credit: Option<Credit>,
    /// Local transport budget frozen before connecting.
    pub budget: Option<BudgetReport>,
}
pub struct Control {
    stream: UnixStream,
    pub epoch: u64,
}
impl Control {
    pub fn take(path: &Path, frame: &Frame) -> Result<Self> {
        Self::take_on(path, frame, None)
    }

    pub fn take_pinned(path: &Path, frame: &Frame, pin: PeerPin) -> Result<Self> {
        Self::take_on(path, frame, Some(pin))
    }

    fn take_on(path: &Path, frame: &Frame, pin: Option<PeerPin>) -> Result<Self> {
        let op = Operation::HumanControl {
            session: frame.session.clone(),
            host: frame.host.clone(),
            geometry: frame.geometry_epoch,
            epoch: frame.control_epoch,
        };
        let (control, _) = Self::request(path, pin, op)?;
        require(
            frame.control_epoch.checked_add(1) == Some(control.epoch),
            "invalid_reply",
        )?;
        Ok(control)
    }

    pub fn take_viewer(
        path: &Path,
        pin: PeerPin,
        session: &str,
        host: &str,
    ) -> Result<(Self, u64)> {
        let op = Operation::HumanControl {
            session: session.into(),
            host: host.into(),
            geometry: 0,
            epoch: 0,
        };
        let (control, result) = Self::request(path, Some(pin), op)?;
        let geometry = result["geometry_epoch"]
            .as_u64()
            .ok_or_else(|| Fault::refuse("invalid_reply"))?;
        Ok((control, geometry))
    }

    fn request(path: &Path, pin: Option<PeerPin>, op: Operation) -> Result<(Self, Value)> {
        let budget = request_budget(Kind::Ordinary);
        let mut stream = authenticate_budgeted(path, pin, &budget)?;
        let result = exchange(&mut stream, &op, &budget)?;
        let epoch = result["control_epoch"]
            .as_u64()
            .ok_or_else(|| Fault::refuse("invalid_reply"))?;
        require(result["holder"] == "human", "invalid_reply")?;
        Ok((Self { stream, epoch }, result))
    }
    pub fn input(&mut self, input: crate::authority::custody::Input) -> Result<Value> {
        let returning = matches!(input, crate::authority::custody::Input::Return);
        let result = exchange(
            &mut self.stream,
            &Operation::HumanInput {
                epoch: self.epoch,
                input,
            },
            &request_budget(Kind::Ordinary),
        )?;
        let (holder, epoch) = if returning {
            ("ai", self.epoch.checked_add(1))
        } else {
            ("human", Some(self.epoch))
        };
        require(
            result["holder"] == holder && result["control_epoch"].as_u64() == epoch,
            "invalid_reply",
        )?;
        Ok(result)
    }
}
fn exchange(stream: &mut UnixStream, op: &Operation, budget: &RequestBudget) -> Result<Value> {
    let id = token()?;
    let end = budget.ipc_deadline();
    let mut request = envelope(op, &id)?;
    put_budget(&mut request, budget)?;
    send(stream, &request, &[], end)?;
    Ok(receive(stream, &id, end, None)?.result)
}
pub fn call(path: &Path, op: Operation) -> Result<Received> {
    call_pinned(path, op, None)
}

/// Identity delivered by the supervisor which launched the resident.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PeerPin {
    pub device: u64,
    pub inode: u64,
    pub pid: u32,
    pub start: u64,
}

pub fn call_pinned(path: &Path, op: Operation, pin: Option<PeerPin>) -> Result<Received> {
    checked_call(path, op, pin, None, None)
}

/// Let callers reuse the admission across retries or an encompassing viewer update.
/// The caller constructs the budget for the operation class it is about to execute.
pub fn call_pinned_with_budget(
    path: &Path,
    op: Operation,
    pin: Option<PeerPin>,
    budget: &RequestBudget,
) -> Result<Received> {
    checked_call(path, op, pin, None, Some(budget))
}

/// Bound a child call by its parent's absolute `CLOCK_MONOTONIC` deadline.
/// A spent allowance refuses before connecting. The remainder travels as the
/// wire budget, so the resident's operation and its AX reads end with the parent.
pub fn call_pinned_within(
    path: &Path,
    op: Operation,
    pin: Option<PeerPin>,
    deadline_ns: u64,
) -> Result<Received> {
    let budget = parent_budget(Kind::Ordinary, deadline_ns)?;
    checked_call(path, op, pin, None, Some(&budget))
}

fn parent_budget(kind: Kind, deadline_ns: u64) -> Result<RequestBudget> {
    let budget = request_budget(kind);
    // Read the clock after the budget starts so its deadlines cannot pass the parent's.
    let left = deadline_ns.saturating_sub(crate::action::mono_ns());
    require(left > 0, "deadline")?;
    Ok(budget.limit(Duration::from_nanos(left)))
}

pub fn close_owned(
    path: &Path,
    pin: PeerPin,
    session: String,
    host: String,
    epoch: u64,
) -> Result<Received> {
    checked_call(
        path,
        Operation::Close { session },
        Some(pin),
        Some(Custody { host, epoch }),
        None,
    )
}
pub fn detach_borrowed(
    path: &Path,
    pin: PeerPin,
    session: String,
    host: String,
    epoch: u64,
) -> Result<Received> {
    checked_call(
        path,
        Operation::Detach { session },
        Some(pin),
        Some(Custody { host, epoch }),
        None,
    )
}
fn checked_call(
    path: &Path,
    op: Operation,
    pin: Option<PeerPin>,
    custody: Option<Custody>,
    budget: Option<&RequestBudget>,
) -> Result<Received> {
    let mut request = serde_json::to_value(&op)?;
    if let Some(custody) = custody {
        request["custody"] = serde_json::to_value(custody)?;
    }
    let expected = match &op {
        Operation::Capture { session }
        | Operation::CapturePicture { session }
        | Operation::ViewCapture { session } => Some(session.as_str()),
        _ => None,
    };
    wire_call(
        path,
        pin,
        request,
        expected,
        matches!(op, Operation::Propose { .. }),
        budget,
    )
}

pub fn pin_peer(path: &Path) -> Result<PeerPin> {
    let budget = request_budget(Kind::Ordinary);
    let before = check_socket(path)?;
    let socket = connect_until(path, budget.connect_deadline())?;
    let pin = peer_pin(&socket, &before)?;
    let after = check_socket(path)?;
    require(
        (before.dev(), before.ino()) == (after.dev(), after.ino()),
        "foreign_endpoint",
    )?;
    Ok(pin)
}

fn peer_pin(socket: &UnixStream, metadata: &fs::Metadata) -> Result<PeerPin> {
    let credentials = peer(socket, getuid().as_raw())?;
    let pid = u32::try_from(credentials.pid()).map_err(Fault::runtime)?;
    require(pid > 1, "peer_pid_unavailable")?;
    Ok(PeerPin {
        device: metadata.dev(),
        inode: metadata.ino(),
        pid,
        start: crate::x11::start(pid)?,
    })
}

fn put_budget(request: &mut Value, budget: &RequestBudget) -> Result<()> {
    if let Some(wire) = budget.wire() {
        request["budget"] = serde_json::to_value(wire)?;
    }
    Ok(())
}

fn wire_call(
    path: &Path,
    pin: Option<PeerPin>,
    request: Value,
    capture: Option<&str>,
    proposing: bool,
    budget: Option<&RequestBudget>,
) -> Result<Received> {
    let local;
    let budget = if let Some(budget) = budget {
        budget
    } else {
        local = request_budget(request_kind(request["op"].as_str()));
        &local
    };
    let mut s = authenticate_budgeted(path, pin, budget)
        .map_err(|error| budget.annotate(error, "connect"))?;
    let end = budget.ipc_deadline();
    let id = token()?;
    let mut request = request_header(request, &id);
    if request["op"] != "identity" {
        put_budget(&mut request, budget)?;
    }
    send(&mut s, &request, &[], end).map_err(|error| budget.annotate(error, "ipc_write"))?;
    let mut received = receive(&mut s, &id, end, capture).map_err(|e| {
        let e = if e.detail == "deadline" {
            budget.annotate(e, "ipc_read")
        } else {
            e
        };
        if proposing {
            proposal_reply_error(e)
        } else {
            e
        }
    })?;
    if let Some(frame) = &received.frame {
        received.credit = Some(Credit {
            channel: s,
            op: Operation::Release {
                session: frame.session.clone(),
                frame: frame.frame_id.clone(),
            },
            id,
        });
    }
    received.budget = Some(budget.report(None, None)?);
    Ok(received)
}

fn proposal_uncertain(error: Fault) -> Fault {
    Fault {
        rc: 1,
        code: "proposal_reply_uncertain".into(),
        detail: error.to_string(),
    }
}

fn proposal_reply_error(error: Fault) -> Fault {
    if error.rc == 1
        || error.code.starts_with("invalid_message")
        || matches!(
            error.code.as_str(),
            "unexpected_body"
                | "invalid_reply"
                | "deadline"
                | "invalid_header_length"
                | "truncated_message"
        )
    {
        proposal_uncertain(error)
    } else {
        error
    }
}

// A run owns one full-duplex connection from negotiation through terminal
// delivery. No global cancellation lookup, second listener slot or user ID can
// address its writer. Legacy control and frame credits keep their v1 envelopes.
fn run_principal(p: &UnixCredentials) -> Result<String> {
    let pid = u32::try_from(p.pid()).map_err(|_| Fault::refuse("peer_pid_unavailable"))?;
    require(pid > 1, "peer_pid_unavailable")?;
    Ok(format!(
        "{}:{}:{pid}:{}",
        p.uid(),
        p.gid(),
        crate::x11::start(pid)?
    ))
}

fn run_policy() -> run::Capabilities {
    use run::Route::*;
    run::Capabilities {
        min_room_ms: [
            (Atspi, 100),
            (Visual, 100),
            (Cdp, RunInput::Browser.room().as_millis() as u32),
        ]
        .into(),
        evidence_policy: "v1".into(),
    }
}

fn run_capabilities() -> Value {
    let mut caps = json!(run_policy());
    caps["request"] = json!(run::RequestSchema::V1);
    caps["reply"] = json!(run::ReplySchema::V1);
    caps["max_request_bytes"] = json!(run::MAX_REQUEST_BYTES);
    caps["max_reply_bytes"] = json!(run::MAX_REPLY_BYTES);
    caps["max_receipt_bytes"] = json!(run::MAX_RECEIPT_BYTES);
    caps["max_steps"] = json!(run::PUBLIC_STEPS);
    // Unoffered actions and direct select steps refuse before input.
    // A first click can infer an effect when its proof route is unavailable.
    // Enter still requires its requested route before input.
    caps["cdp_steps"] = json!({
        "unoffered": "unsupported_capability",
        "select": "unsupported_capability",
        "activation_min_room_ms": RunInput::Navigation.room().as_millis() as u32,
        "click": {
            "delivery": {"editable": "unsupported_expectation", "activation": "unproved"},
            "state": {"editable": "settles", "activation": "inferred",
                      "handled_form_submit": "settles"},
            "document": {"editable": "inferred", "activation": "inferred",
                         "link_or_form": "settles_on_navigation"},
        },
        "type": {"value": {"editable": "settles"}},
        "key": {
            "state": {"enter": "unsupported_expectation", "other": "settles"},
            "document": {"enter": "unsupported_expectation", "other": "unsupported_expectation",
                         "form_enter": "settles_on_navigation"},
        },
    });
    caps
}

pub fn pinned_run_capabilities(path: &Path, pin: PeerPin, host: &str) -> Result<Value> {
    let response = wire_call(
        path,
        Some(pin),
        json!({"op":"run_capabilities","args":{"host":host}}),
        None,
        false,
        None,
    )?;
    require(response.result == run_capabilities(), "incompatible_run")?;
    Ok(response.result)
}

#[derive(Clone)]
struct RunBinding {
    principal: String,
    host: String,
    route: run::Route,
    latest: Arc<Mutex<LatestRunFrame>>,
}

// Keep the sequence after the last credit closes. A delayed, older capture
// must never become current by arriving after a newer one's release.
#[derive(Default)]
struct LatestRunFrame {
    sequence: u64,
    credit: std::sync::Weak<RunFrame>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RunFrame {
    frame_id: String,
    route: run::Route,
    width: u16,
    height: u16,
    sha256: String,
    control_epoch: u64,
    sequence: u64,
    expires_ns: u64,
    #[serde(skip)]
    handed_off: Arc<AtomicBool>,
}

impl RunBinding {
    fn matches(&self, p: &UnixCredentials) -> bool {
        run_principal(p).is_ok_and(|who| who == self.principal)
    }

    fn current(&self) -> Option<Arc<RunFrame>> {
        self.latest.lock().ok()?.credit.upgrade()
    }

    fn publish(
        &self,
        session: &str,
        output: &Output,
        budget: RequestBudget,
    ) -> Option<Arc<RunFrame>> {
        let f: Frame = serde_json::from_value(output.0.clone()).ok()?;
        f.verify(session, output.1.len()).ok()?;
        if f.host != self.host {
            return None;
        }
        // Same ceiling as observation_lifetime. The frame credit and grant
        // can both expire earlier and are rechecked under the binding lock.
        let lifetime = budget.scaled(180.0).min(Duration::from_secs(300));
        let frame = Arc::new(RunFrame {
            frame_id: f.frame_id,
            route: self.route,
            width: f.width,
            height: f.height,
            sha256: f.sha256,
            control_epoch: f.control_epoch,
            sequence: f.sequence,
            expires_ns: crate::action::mono_ns().checked_add(lifetime.as_nanos() as u64)?,
            handed_off: Default::default(),
        });
        let mut latest = self.latest.lock().ok()?;
        if latest.sequence < frame.sequence {
            latest.sequence = frame.sequence;
            latest.credit = Arc::downgrade(&frame);
        }
        Some(frame)
    }
}

impl RunFrame {
    // The native frame ID is the opaque run context. The capture issued the
    // full-frame digest only. A plan cannot issue its own predicate hashes.
    fn with_observation<T>(&self, f: impl FnOnce(run::Observation<'_>) -> Result<T>) -> Result<T> {
        let (width, height) = (u32::from(self.width), u32::from(self.height));
        let area = run::Rect {
            x: 0,
            y: 0,
            w: width,
            h: height,
        };
        f(run::Observation {
            context: &self.frame_id,
            capabilities: &run_policy(),
            width,
            height,
            route: self.route,
            regions: &[(area, &self.sha256)],
        })
    }

    fn claim(&self, body: &[u8], binding: &str) -> Result<run::Claim> {
        require(
            self.width > 0
                && self.height > 0
                && self.control_epoch > 0
                && self.sequence > 0
                && crate::native::digest_form(&self.frame_id, 48)
                && crate::native::digest_form(&self.sha256, 64),
            "invalid_frame",
        )?;
        require(self.expires_ns > crate::action::mono_ns(), "stale_frame")?;
        self.with_observation(
            |observed| match run::admit(body, binding, None, Some(&observed))? {
                run::Admission::Execute { claim, .. } => Ok(claim),
                _ => Err(Fault::refuse("unknown_run")),
            },
        )
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RunOffer {
    host: String,
    session: String,
    sha256: String,
    ingress_ns: u64,
}

impl RunOffer {
    fn binding(&self, principal: &str) -> Result<String> {
        Ok(frame::digest(&serde_json::to_vec(&[
            principal,
            &self.host,
            &self.session,
        ])?))
    }

    fn decode(&self, body: &[u8]) -> Result<run::Request> {
        require(frame::digest(body) == self.sha256, "invalid_run_digest")?;
        run::Request::decode(body)
    }
}

fn run_id(request: &run::Request) -> &str {
    match request {
        run::Request::Execute(plan) => &plan.run_id,
        run::Request::Rejoin { run_id, .. } => run_id,
    }
}

fn run_budget(
    budget: RequestBudget,
    request: &run::Request,
    wire: Option<&WireBudget>,
) -> RequestBudget {
    let budget = match request {
        run::Request::Execute(_) => budget.for_long_run(),
        _ => budget,
    };
    let budget = wire.map_or(budget, |wire| budget.admit_wire(wire));
    match request {
        run::Request::Execute(plan) => budget.limit(Duration::from_millis(plan.timeout_ms.into())),
        run::Request::Rejoin { .. } => budget,
    }
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
enum RunAdmission {
    Execute {
        frame: RunFrame,
    },
    // The journal validated every saved step identity before this read-only
    // snapshot. Pin its complete bytes, including timing, at negotiation.
    Rejoin {
        plan_digest: String,
        reply_sha256: String,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RunReady {
    ticket: String,
    binding: String,
    ingress_ns: u64,
    sha256: String,
    run_id: String,
    admission: RunAdmission,
}

// Keep identities, not the caller's text or token, while the result is in
// flight. A canonical retry can verify more than an ID-only journal read.
enum RunProof {
    Live(run::Claim),
    Repeat {
        policy: String,
        steps: Vec<StepIdentity>,
    },
}

struct StepIdentity {
    action: String,
    expectation: String,
    read: bool,
    wait: bool,
}

fn verify_snapshot(saved: &run::Reply, proof: Option<&RunProof>) -> Result<()> {
    use run::{RunStatus::*, StepStatus::*};
    let rows = &saved.receipts;
    require(
        !saved.evidence_policy.is_empty() && rows.len() <= run::MAX_STEPS,
        "invalid_prefix",
    )?;
    saved.check_progress()?;
    require(
        match saved.stop_index {
            Some(at) => {
                (saved.status == Cancelled)
                    == (rows[usize::from(at)].status == CancelledBeforeInput)
            }
            None => saved.status == Completed || rows.len() < run::MAX_STEPS,
        },
        "invalid_stop_index",
    )?;
    for (index, row) in rows.iter().enumerate() {
        row.encode()?;
        require(
            usize::from(row.index) == index
                && row.plan_digest == saved.plan_digest
                && row.evidence_policy == saved.evidence_policy,
            "receipt_mismatch",
        )?;
    }
    if let Some(RunProof::Repeat { policy, steps }) = proof {
        require(
            policy == &saved.evidence_policy
                && (if saved.status == Pending {
                    rows.len() < steps.len()
                } else {
                    rows.len() == steps.len()
                })
                && rows.iter().zip(steps).all(|(r, step)| {
                    r.action_digest == step.action
                        && r.expectation_digest == step.expectation
                        && match r.status {
                            Settled => !step.read && (!step.wait || r.wait_outcome.is_some()),
                            Passed => step.read,
                            _ => {
                                !step.read
                                    || (r.dispatch_count == Some(0) && !r.motion && r.ack.is_none())
                            }
                        }
                }),
            "receipt_mismatch",
        )?;
    }
    Ok(())
}

impl RunReady {
    fn authenticate(&self, offer: &RunOffer, principal: &str) -> Result<()> {
        require(
            crate::native::digest_form(&self.ticket, 48)
                && self.sha256 == offer.sha256
                && self.ingress_ns == offer.ingress_ns
                && self.binding == offer.binding(principal)?,
            "stale_negotiation",
        )
    }

    fn claim(&self, body: &[u8], request: &run::Request) -> Result<Option<RunProof>> {
        require(self.run_id == run_id(request), "wrong_run")?;
        match &self.admission {
            RunAdmission::Execute { frame } => frame
                .claim(body, &self.binding)
                .map(RunProof::Live)
                .map(Some),
            RunAdmission::Rejoin {
                plan_digest,
                reply_sha256,
            } => {
                require(
                    crate::native::digest_form(plan_digest, 64)
                        && crate::native::digest_form(reply_sha256, 64),
                    "invalid_reply",
                )?;
                if let run::Request::Execute(plan) = request {
                    require(
                        frame::digest(&request.encode()?) == *plan_digest,
                        "run_body_changed",
                    )?;
                    let steps = plan
                        .steps
                        .iter()
                        .map(|s| {
                            Ok(StepIdentity {
                                action: s.action_digest()?,
                                expectation: s.expectation_digest()?,
                                read: s.is_read(),
                                wait: s.wait_until.is_some(),
                            })
                        })
                        .collect::<Result<_>>()?;
                    return Ok(Some(RunProof::Repeat {
                        policy: plan.evidence_policy.clone(),
                        steps,
                    }));
                }
                Ok(None)
            }
        }
    }

    fn verify_reply(&self, body: &[u8], claim: Option<&RunProof>) -> Result<run::Reply> {
        require(
            !body.is_empty() && body.len() <= run::MAX_REPLY_BYTES,
            "invalid_length",
        )?;
        let reply = match (&self.admission, claim) {
            (RunAdmission::Execute { .. }, Some(RunProof::Live(claim))) => {
                require(claim.binding == self.binding, "wrong_binding")?;
                run::Reply::decode(body, claim)?
            }
            (
                RunAdmission::Rejoin {
                    plan_digest,
                    reply_sha256,
                },
                None | Some(RunProof::Repeat { .. }),
            ) => {
                require(frame::digest(body) == *reply_sha256, "receipt_mismatch")?;
                let saved: run::Reply = serde_json::from_slice(body)?;
                require(
                    saved.plan_digest == *plan_digest
                        && saved.next_context.is_none()
                        && serde_json::to_vec(&saved)? == body,
                    "receipt_mismatch",
                )?;
                verify_snapshot(&saved, claim)?;
                saved
            }
            _ => return Err(Fault::refuse("wrong_binding")),
        };
        require(reply.run_id == self.run_id, "wrong_run")?;
        Ok(reply)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum RunCommand {
    Start,
    Cancel,
    Disconnect,
}

// Decode the original JSON for duplicate keys, then reject serde's
// alternate positional-struct and singleton-map enum representations.
fn run_message<T: DeserializeOwned + Serialize>(raw: &RawValue) -> Result<T> {
    let value: T =
        serde_json::from_str(raw.get()).map_err(|_| Fault::refuse("invalid_run_message"))?;
    require(
        serde_json::to_value(&value)? == serde_json::from_str::<Value>(raw.get())?,
        "invalid_run_message",
    )?;
    Ok(value)
}

// Both directions share one authenticated connection. The writer never
// takes a reader lock or needs a second slot in the resident's accept loop.
trait RunChannel: Sized + Send {
    fn duplicate(&self) -> Result<Self>;
    fn credentials(&self) -> Result<UnixCredentials>;
    fn read_bytes(&mut self, buf: &mut [u8], end: Instant) -> Result<()>;
    fn write_frame(&mut self, head: &[u8], body: &[u8], end: Instant) -> Result<()>;
    fn finish(&self, how: Shutdown);

    fn envelope<T: DeserializeOwned>(&mut self, end: Instant) -> Result<T> {
        decode_header(|buf| self.read_bytes(buf, end))
    }

    fn message(&mut self, message: &impl Serialize, body: &[u8], end: Instant) -> Result<()> {
        self.write_frame(&serde_json::to_vec(message)?, body, end)
    }

    fn respond(&mut self, id: &str, value: Result<Value>, end: Instant) -> Result<()> {
        let (header, bytes) = encode_reply(id, value.map(|v| (v, vec![])), None)?;
        self.write_frame(&header, &bytes, end)
    }
}

impl RunChannel for UnixStream {
    fn duplicate(&self) -> Result<Self> {
        Ok(self.try_clone()?)
    }
    fn credentials(&self) -> Result<UnixCredentials> {
        peer(self, getuid().as_raw())
    }
    fn read_bytes(&mut self, buf: &mut [u8], end: Instant) -> Result<()> {
        read_exact(self, buf, end)
    }
    fn write_frame(&mut self, head: &[u8], body: &[u8], end: Instant) -> Result<()> {
        send_header(self, head, body, end)
    }
    fn finish(&self, how: Shutdown) {
        let _ = self.shutdown(how);
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RunSignal {
    ticket: String,
    command: RunCommand,
}

impl RunSignal {
    fn read(socket: &mut impl RunChannel, principal: &str, end: Instant) -> Result<Self> {
        let signal = run_message(&socket.envelope::<Box<RawValue>>(end)?)?;
        require(
            run_principal(&socket.credentials()?)? == principal,
            "wrong_binding",
        )?;
        Ok(signal)
    }

    fn start(self, ticket: &str) -> Result<()> {
        require(self.ticket == ticket, "stale_negotiation")?;
        match self.command {
            RunCommand::Start => Ok(()),
            RunCommand::Cancel => Err(Fault::refuse("cancelled")),
            RunCommand::Disconnect => Err(Fault::refuse("disconnected")),
        }
    }
}

// A reader can see cancellation before Owner::queue installs its Control.
// Latch exactly once and never take the reactor lock under this mutex.
#[derive(Default)]
struct RunWake(Mutex<WakeState>);

// Proposal dispatch stays on its connection's worker. Only the scoped R13
// reader can update its wake, and only the Browser raster writer uses it.
thread_local! {
    static PROPOSAL_WAKE: std::cell::RefCell<Option<Arc<RunWake>>> = const { std::cell::RefCell::new(None) };
}

struct ProposalWakeGuard<'a>(&'a std::cell::RefCell<Option<Arc<RunWake>>>);

impl Drop for ProposalWakeGuard<'_> {
    fn drop(&mut self) {
        self.0.replace(None);
    }
}

pub(crate) fn has_proposal_control() -> bool {
    PROPOSAL_WAKE.with(|wake| wake.borrow().is_some())
}

/// Order an input write and the connection reader's interrupt under one lock.
pub(crate) fn proposal_input<T>(send: impl FnOnce() -> Result<T>) -> Result<T> {
    PROPOSAL_WAKE.with(|slot| {
        let wake = slot.borrow();
        let state = wake.as_ref().map(|wake| wake.state());
        match state.as_ref().and_then(|state| state.reason) {
            Some(RunCommand::Cancel) => Err(Fault::refuse("cancelled")),
            Some(RunCommand::Disconnect) => Err(Fault::refuse("disconnected")),
            _ => send(),
        }
    })
}

#[derive(Default)]
struct WakeState {
    control: Option<RunControl>,
    reason: Option<RunCommand>,
}

// Wake the scoped reader even during unwinding. Local shutdown after the
// terminal must not look like a peer disconnect to a retained ticket.
struct RunReaderGuard<'a, S: RunChannel> {
    socket: &'a mut S,
    wake: &'a RunWake,
}

impl<S: RunChannel> Drop for RunReaderGuard<'_, S> {
    fn drop(&mut self) {
        self.wake.state().control.take();
        self.socket.finish(Shutdown::Read);
    }
}

impl RunWake {
    fn state(&self) -> MutexGuard<'_, WakeState> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn deliver(control: &RunControl, command: RunCommand) {
        match command {
            RunCommand::Cancel => control.cancel(),
            RunCommand::Disconnect => control.disconnect(),
            RunCommand::Start => unreachable!(),
        }
    }

    fn bind(&self, control: RunControl) {
        let mut state = self.state();
        if let Some(command) = state.reason {
            drop(state);
            Self::deliver(&control, command);
        } else {
            state.control = Some(control);
        }
    }

    fn interrupt(&self, command: RunCommand) {
        let mut state = self.state();
        if state.reason.is_none() {
            state.reason = Some(command);
            if let Some(control) = state.control.take() {
                drop(state);
                Self::deliver(&control, command);
            }
        }
    }

    fn accept(&self, ticket: &str, signal: RunSignal) -> bool {
        if signal.ticket != ticket || signal.command == RunCommand::Start {
            return false;
        }
        self.interrupt(signal.command);
        true
    }

    fn listen(&self, ticket: &str, mut next: impl FnMut() -> Result<RunSignal>) {
        while let Ok(signal) = next() {
            if self.accept(ticket, signal) {
                return;
            }
        }
        self.interrupt(RunCommand::Disconnect);
    }

    fn during<S: RunChannel>(
        socket: &mut S,
        principal: &str,
        ticket: &str,
        end: Instant,
        work: impl FnOnce(&mut S, &Arc<Self>) -> Result<()>,
    ) -> Result<()> {
        let mut reader = socket.duplicate()?;
        let wake = Arc::new(Self::default());
        thread::scope(|scope| {
            thread::Builder::new().spawn_scoped(scope, || {
                wake.listen(ticket, || RunSignal::read(&mut reader, principal, end))
            })?;
            let guard = RunReaderGuard {
                socket,
                wake: &wake,
            };
            work(guard.socket, &wake)
        })
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RunTiming {
    begin_ns: u64,
    end_ns: u64,
    stages: Vec<(String, u64, u64)>,
}

impl RunTiming {
    fn capture() -> Result<Self> {
        let value =
            crate::authority::native_timing().ok_or_else(|| Fault::refuse("invalid_run_timing"))?;
        let mut timing: Self = serde_json::from_value(value)?;
        // Collapse internal AX spans into the wire stage at its first start.
        // Every span contributes its exclusive time, including resumed stages.
        let is_ax = |name: &str| {
            matches!(
                name,
                "atspi" | "ax_control_event" | "ax_control_probe" | "ax_control_fallback"
            )
        };
        if let Some(first) = timing.stages.iter().position(|row| is_ax(&row.0)) {
            let mut duration = 0;
            let mut keep_first = true;
            timing.stages.retain(|(name, _, ns)| {
                if is_ax(name) {
                    duration += ns;
                    std::mem::take(&mut keep_first)
                } else {
                    true
                }
            });
            timing.stages[first].0 = "atspi".into();
            timing.stages[first].2 = duration;
        }
        Ok(timing)
    }

    fn validate(&self, ingress: u64) -> Result<()> {
        let mut total = 0u64;
        let mut previous = None;
        for (i, (name, first, duration)) in self.stages.iter().enumerate() {
            require(
                matches!(
                    name.as_str(),
                    "dispatch"
                        | "atspi"
                        | "cdp"
                        | "dispatch_input"
                        | "launch"
                        | "observe_capture"
                        | "settle_probe"
                        | "poll_wait"
                        | "queue_wait"
                        | "settle_wait"
                ) && *duration > 0
                    && *first < self.end_ns
                    && *duration <= self.end_ns - first
                    && first
                        .checked_sub(self.begin_ns)
                        .is_some_and(|offset| offset <= total)
                    && previous.map_or(*first == self.begin_ns, |start| start < *first)
                    && self.stages[..i].iter().all(|(other, _, _)| other != name),
                "invalid_run_timing",
            )?;
            previous = Some(*first);
            total = total
                .checked_add(*duration)
                .ok_or_else(|| Fault::refuse("invalid_run_timing"))?;
        }
        require(
            self.begin_ns >= ingress
                && self.begin_ns < self.end_ns
                && self.end_ns <= crate::action::mono_ns()
                && self.end_ns - self.begin_ns == total,
            "invalid_run_timing",
        )
    }
}

// Separate attempt measurements from the closed run reply. In particular
// replay must not inherit the original attempt's spans or shadow verdicts.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RunSeal {
    sha256: String,
    seal: String,
    fresh_execute: bool,
    timing: RunTiming,
    shadow: Vec<ShadowVerdict>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    fresh_graphical: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShadowVerdict {
    index: u8,
    profile: String,
    would_settle: bool,
}

impl RunSeal {
    fn digest(&self, id: &str, ready: &RunReady, size: usize) -> Result<String> {
        let terminal = frame::digest(&serde_json::to_vec(&(
            id,
            ready,
            size,
            &self.sha256,
            self.fresh_execute,
            &self.timing,
            &self.shadow,
        ))?);
        if self.fresh_graphical {
            Ok(frame::digest(&serde_json::to_vec(&(
                terminal,
                "fresh_graphical",
            ))?))
        } else {
            Ok(terminal)
        }
    }

    fn seal(id: &str, ready: &RunReady, report: &Report) -> Result<(Self, Vec<u8>)> {
        let body = serde_json::to_vec(&report.reply)?;
        require(body.len() <= run::MAX_REPLY_BYTES, "reply_too_large")?;
        let mut result = Self {
            sha256: frame::digest(&body),
            seal: String::new(),
            fresh_execute: report.fresh_execute,
            timing: RunTiming::capture()?,
            shadow: serde_json::from_value(json!(report.shadow))?,
            fresh_graphical: report.fresh_graphical,
        };
        result.seal = result.digest(id, ready, body.len())?;
        Ok((result, body))
    }

    fn encode(id: &str, ready: &RunReady, report: &Report) -> Result<(Vec<u8>, Vec<u8>)> {
        let (result, body) = Self::seal(id, ready, report)?;
        let header = serde_json::to_vec(&Reply {
            version: 1,
            request_id: id.into(),
            body_len: body.len(),
            result: Some(result),
            error: None,
            native_timing: None,
        })?;
        require(header.len() <= HEADER, "invalid_length")?;
        Ok((header, body))
    }

    fn open(
        self,
        id: &str,
        ready: &RunReady,
        body: &[u8],
        claim: Option<&RunProof>,
    ) -> Result<RunResult> {
        require(frame::digest(body) == self.sha256, "invalid_run_digest")?;
        require(
            self.seal == self.digest(id, ready, body.len())?,
            "invalid_run_seal",
        )?;
        let reply = ready.verify_reply(body, claim)?;
        require(
            !self.fresh_execute || matches!(ready.admission, RunAdmission::Execute { .. }),
            "invalid_run_seal",
        )?;
        require(
            !self.fresh_graphical || matches!(ready.admission, RunAdmission::Execute { .. }),
            "invalid_run_freshness",
        )?;
        self.timing.validate(ready.ingress_ns)?;
        require(
            reply.timing.queue_ms <= reply.timing.elapsed_ms
                && u64::from(reply.timing.elapsed_ms)
                    <= (self.timing.end_ns - ready.ingress_ns) / 1_000_000,
            "invalid_run_timing",
        )?;
        for (i, row) in self.shadow.iter().enumerate() {
            require(
                matches!(claim, Some(RunProof::Live(_)))
                    && usize::from(row.index) < reply.receipts.len()
                    && matches!(row.profile.as_str(), "H1" | "C1" | "V1" | "G1")
                    && self.shadow[..i]
                        .iter()
                        .all(|old| old.index != row.index || old.profile != row.profile),
                "invalid_shadow",
            )?;
        }
        let measurements = json!({
            "request_id": id, "ingress_ns": ready.ingress_ns, "run_id": ready.run_id,
            "binding":ready.binding, "seal":self.seal,
            "plan_digest": reply.plan_digest, "request_sha256": ready.sha256,
            "reply_sha256": self.sha256, "reply_bytes": body.len(),
            "fresh_execute": self.fresh_execute,
            "_native_timing": self.timing, "shadow": self.shadow,
        });
        Ok(RunResult {
            reply,
            measurements,
            fresh_graphical: self.fresh_graphical,
        })
    }
}

/// Only the closed reply carries a decision. Measurements are private telemetry.
pub struct RunResult {
    pub reply: run::Reply,
    pub measurements: Value,
    pub fresh_graphical: bool,
}

struct PreparedRun {
    ready: RunReady,
    body: Vec<u8>,
    job: RunJob,
    saved: Option<Report>,
    binding: Option<RunBinding>,
    budget: RequestBudget,
    _flight: Arc<str>,
}

impl PreparedRun {
    fn prepare(
        shared: &State,
        stop: &AtomicBool,
        principal: &str,
        offer: &RunOffer,
        body: Vec<u8>,
        budget: RequestBudget,
        wire: Option<&WireBudget>,
    ) -> Result<Self> {
        let request = offer.decode(&body)?;
        let budget = run_budget(budget, &request, wire);
        let end = budget.operation_deadline();
        let mut guard = queued_state(shared, end)?;
        if let Some(pending) = guard.1.opening.get(&offer.session).cloned() {
            guard = await_open(shared, guard, &pending, stop, end)?;
        }
        require(!stop.load(Ordering::Acquire), "host_stopping")?;
        require(guard.0.incarnation == offer.host, "foreign_host")?;
        let binding = guard.1.runs.get(&offer.session).cloned();
        require(
            binding
                .as_ref()
                .is_none_or(|b| b.principal == principal && b.host == offer.host),
            "wrong_binding",
        )?;
        let job = guard.0.run_job(principal, &offer.session, budget);
        let flight = guard.1.enter(&offer.session);
        drop(guard);

        // A retired session and a spent grant still have a scoped read path.
        // None cannot mint an admission. Never turn a lookup fault into a retry.
        let (admission, saved) = match job.execute(&body, None, |_| unreachable!()) {
            Ok(report) => {
                let admission = RunAdmission::Rejoin {
                    plan_digest: report.reply.plan_digest.clone(),
                    reply_sha256: frame::digest(&serde_json::to_vec(&report.reply)?),
                };
                (admission, Some(report))
            }
            Err(e) if e.code == "invalid_context" => {
                let frame = binding
                    .as_ref()
                    .and_then(RunBinding::current)
                    .ok_or_else(|| Fault::refuse("invalid_context"))?;
                (
                    RunAdmission::Execute {
                        frame: (*frame).clone(),
                    },
                    None,
                )
            }
            Err(error) => return Err(error),
        };
        let ready = RunReady {
            ticket: token()?,
            binding: offer.binding(principal)?,
            ingress_ns: offer.ingress_ns,
            sha256: offer.sha256.clone(),
            run_id: run_id(&request).into(),
            admission,
        };
        ready.claim(&body, &request)?;
        remaining(end)?;
        Ok(Self {
            ready,
            body,
            job,
            saved,
            binding,
            budget,
            _flight: flight,
        })
    }

    fn execute(&mut self, wake: &RunWake) -> Result<Report> {
        if let Some(snapshot) = self.saved.take() {
            return Ok(snapshot);
        }
        let RunAdmission::Execute { frame } = &self.ready.admission else {
            return Err(Fault::refuse("stale_negotiation"));
        };
        // Negotiation cannot extend a capture's lifetime. If a simultaneous
        // execute already consumed it, only the journal can answer this call.
        if !self
            .binding
            .as_ref()
            .and_then(RunBinding::current)
            .is_some_and(|live| Arc::ptr_eq(&live.handed_off, &frame.handed_off))
        {
            return self
                .job
                .execute(&self.body, None, |_| unreachable!())
                .map_err(|error| {
                    if error.code == "invalid_context" {
                        Fault::refuse("stale_frame")
                    } else {
                        error
                    }
                });
        }
        let now = Instant::now();
        let left = frame.expires_ns.saturating_sub(crate::action::mono_ns());
        require(left > 0, "stale_frame")?;
        let end = self
            .budget
            .operation_deadline()
            .min(now + Duration::from_nanos(left));
        crate::x11::deadline(end);
        frame.with_observation(|observed| {
            self.job.execute(
                &self.body,
                Some(Published {
                    frame_id: &frame.frame_id,
                    observed,
                    observation_end: end,
                    provider_end: end,
                    lease_end: end,
                }),
                |control| {
                    // Grounding can consume the original credit while it
                    // holds the binding. Its exact capture socket still
                    // receives one release ACK when the client lets go.
                    frame.handed_off.store(true, Ordering::Release);
                    wake.bind(control);
                },
            )
        })
    }
}

fn read_run_offer(
    request: &Request,
    budget: RequestBudget,
    read: impl FnOnce(&mut [u8]) -> Result<()>,
) -> Result<(RunOffer, Vec<u8>)> {
    request.validate()?;
    require(request.op == "run", "invalid_request")?;
    let offer: RunOffer = run_message(&request.args)?;
    require(
        crate::native::digest_form(&offer.host, 48)
            && crate::native::digest_form(&offer.session, 48),
        "wrong_binding",
    )?;
    // Legacy calls can fall back to local accept time. A run must demonstrate
    // that the original monotonic origin survived WireBudget::admit.
    let wire = json!(request.budget);
    let admitted = json!(budget.wire());
    require(
        offer.ingress_ns > 0
            && wire["started_ns"] == offer.ingress_ns
            && admitted["started_ns"] == offer.ingress_ns
            && wire["time_namespace"] == admitted["time_namespace"],
        "invalid_run_clock",
    )?;
    let mut body = vec![0; request.body_len];
    read(&mut body)?;
    Ok((offer, body))
}

fn handle_run(
    socket: &mut impl RunChannel,
    shared: &State,
    stop: &AtomicBool,
    request: Request,
    p: UnixCredentials,
    intake: RequestBudget,
) -> Result<()> {
    let id = &request.request_id;
    let wire = request.budget.as_ref();
    // Bound the opaque offer by its wire clock and the largest Run budget.
    // Once decoded, prepare applies the exact cap for the admitted plan.
    let budget = wire.map_or(intake, |wire| intake.for_long_run().admit_wire(wire));
    let prepared = crate::authority::timed("dispatch", || {
        let (offer, body) = read_run_offer(&request, budget, |buf| {
            socket.read_bytes(buf, budget.operation_deadline())
        })?;
        let principal = run_principal(&p)?;
        let plan = PreparedRun::prepare(shared, stop, &principal, &offer, body, intake, wire)?;
        Ok((plan, principal))
    });
    let (plan, principal) = match prepared {
        Ok(value) => value,
        Err(error) => return socket.respond(id, Err(error), budget.ipc_deadline()),
    };
    plan.serve(socket, stop, id, &principal)
}

impl PreparedRun {
    fn serve(
        mut self,
        socket: &mut impl RunChannel,
        stop: &AtomicBool,
        id: &str,
        principal: &str,
    ) -> Result<()> {
        let end = self.budget.ipc_deadline();
        socket.respond(id, Ok(json!(self.ready)), end)?;
        let start = (|| {
            let signal = RunSignal::read(socket, principal, self.budget.operation_deadline())?;
            require(!stop.load(Ordering::Acquire), "host_stopping")?;
            signal.start(&self.ready.ticket)
        })();
        if let Err(error) = start {
            return socket.respond(id, Err(error), end);
        }

        // Keep the control reader alive across execution, cleanup and output.
        // A lost transport reply never rewrites a durable input outcome.
        let ticket = self.ready.ticket.clone();
        RunWake::during(socket, principal, &ticket, end, |socket, wake| {
            let result = crate::authority::timed("dispatch", || self.execute(wake));
            match result {
                Err(error) => socket.respond(id, Err(terminal_error(error)), end),
                Ok(report) => match RunSeal::encode(id, &self.ready, &report) {
                    Ok((head, bytes)) => socket.write_frame(&head, &bytes, end),
                    Err(error) => socket.respond(id, Err(run_uncertain(error)), end),
                },
            }
        })
    }
}

fn run_uncertain(reason: Fault) -> Fault {
    if reason.code == "run_reply_uncertain" {
        return reason;
    }
    Fault {
        rc: 1,
        code: "run_reply_uncertain".into(),
        detail: reason.code,
    }
}

// A terminal read or encode can fail *inside* the executor, before a Report
// reaches the IPC encoder. After start only definite refusals are actionable.
fn terminal_error(error: Fault) -> Fault {
    if error.rc == 2
        && matches!(
            error.code.as_str(),
            "cancelled"
                | "disconnected"
                | "deadline"
                | "host_stopping"
                | "stale_negotiation"
                | "invalid_context"
                | "stale_frame"
                | "stale_target"
                | "stale_focus"
                | "stale_geometry"
                | "display_ended"
                | "retired_session"
                | "unsupported_target"
                | "session_busy"
                | "rotated_document"
                | "stale_browser_target"
                | "takeover"
                | "closed"
                | "queue_overflow"
                | "run_body_changed"
        )
    {
        error
    } else {
        run_uncertain(error)
    }
}

enum CallPhase<S> {
    Ready(S),
    Running(S),
    Refused(&'static str),
    Finished,
}

fn interrupt_call<S: RunChannel>(
    phase: &Mutex<CallPhase<S>>,
    reason: &'static str,
    signal: impl FnOnce(&mut S, bool) -> Result<()>,
) {
    let mut phase = phase.lock().unwrap_or_else(PoisonError::into_inner);
    let (mut socket, running) = match std::mem::replace(&mut *phase, CallPhase::Finished) {
        CallPhase::Ready(socket) => {
            *phase = CallPhase::Refused(reason);
            (socket, false)
        }
        CallPhase::Running(socket) => (socket, true),
        old => {
            *phase = old;
            return;
        }
    };
    drop(phase);
    // Keep the response readable even if this signal racing a terminal fails.
    if signal(&mut socket, running).is_err() {
        socket.finish(Shutdown::Write);
    }
}

/// A fresh proposal owns one authenticated socket and never uses it for rejoin.
pub struct ProposalCall {
    id: String,
    request: Value,
    budget: RequestBudget,
    phase: Mutex<CallPhase<UnixStream>>,
}

impl ProposalCall {
    pub fn connect(
        path: &Path,
        pin: PeerPin,
        proposal: Box<crate::action::Proposal>,
    ) -> Result<Self> {
        let budget = request_budget(Kind::Ordinary);
        let id = token()?;
        let mut request = envelope(&Operation::Propose { proposal }, &id)?;
        request["proposal_control"] = json!(true);
        put_budget(&mut request, &budget)?;
        let socket = authenticate_budgeted(path, Some(pin), &budget)
            .map_err(|error| budget.annotate(error, "connect"))?;
        Ok(Self {
            id,
            request,
            budget,
            phase: Mutex::new(CallPhase::Ready(socket)),
        })
    }

    fn interrupt(&self, command: RunCommand, reason: &'static str) {
        interrupt_call(&self.phase, reason, |socket, running| {
            if !running {
                return Ok(());
            }
            socket.message(
                &RunSignal {
                    ticket: self.id.clone(),
                    command,
                },
                &[],
                self.budget.ipc_deadline(),
            )
        });
    }

    pub fn cancel(&self) {
        self.interrupt(RunCommand::Cancel, "cancelled");
    }

    pub fn disconnect(&self) {
        self.interrupt(RunCommand::Disconnect, "disconnected");
    }

    pub fn execute(&self) -> Result<Value> {
        let mut phase = self.phase.lock().map_err(Fault::runtime)?;
        match *phase {
            CallPhase::Refused(code) => return Err(Fault::refuse(code)),
            CallPhase::Ready(_) => (),
            _ => return Err(Fault::refuse("proposal_already_started")),
        }
        let CallPhase::Ready(mut socket) = std::mem::replace(&mut *phase, CallPhase::Finished)
        else {
            unreachable!()
        };
        let end = self.budget.ipc_deadline();
        remaining(self.budget.operation_deadline())?;
        let control = socket.duplicate()?;
        socket
            .message(&self.request, &[], end)
            .map_err(proposal_uncertain)?;
        *phase = CallPhase::Running(control);
        drop(phase);
        let result = receive(&mut socket, &self.id, end, None).map_err(proposal_reply_error);
        *self.phase.lock().map_err(Fault::runtime)? = CallPhase::Finished;
        result.map(|reply| reply.result)
    }
}

/// Pinned, single-use attempt. Bind this object to the RPC before execute().
/// A new negotiation (including ID-only rejoin) always gets a different ticket.
pub struct RunCall(RunClient<UnixStream>);

struct RunClient<S> {
    id: String,
    ready: RunReady,
    claim: Option<RunProof>,
    end: Instant,
    phase: Mutex<CallPhase<S>>,
}

fn ingress_budget(ingress_ns: Option<u64>, kind: Kind) -> Result<RequestBudget> {
    let now_ns = crate::action::mono_ns();
    let now = Instant::now();
    let start = ingress_ns.unwrap_or(now_ns);
    require(start != 0, "invalid_run_clock")?;
    let age = now_ns
        .checked_sub(start)
        .ok_or_else(|| Fault::refuse("invalid_run_clock"))?;
    let began = now
        .checked_sub(Duration::from_nanos(age))
        .ok_or_else(|| Fault::refuse("deadline"))?;
    Ok(RequestBudget::at(
        began,
        start,
        Calibration::process(),
        kind,
    ))
}

impl RunCall {
    pub fn connect(
        path: &Path,
        pin: PeerPin,
        host: &str,
        session: &str,
        body: &[u8],
        ingress_ns: Option<u64>,
    ) -> Result<Self> {
        let budget = ingress_budget(ingress_ns, Kind::Ordinary)?;
        let call = RunClient::negotiate(
            |b| {
                // Queue time counts against the operation. Only the socket
                // handshake gets its own interval starting here.
                let interval = b.connect_deadline() - b.ingress();
                let end = (Instant::now() + interval).min(b.operation_deadline());
                remaining(end)?;
                let stream = authenticate_with(path, Some(pin), |p| connect_until(p, end))?;
                remaining(end)?;
                Ok(stream)
            },
            host,
            session,
            body,
            budget,
        )?;
        Ok(Self(call))
    }

    pub fn cancel(&self) {
        self.0.interrupt(RunCommand::Cancel, "cancelled")
    }

    pub fn disconnect(&self) {
        self.0.interrupt(RunCommand::Disconnect, "disconnected")
    }

    pub fn execute(&self) -> Result<RunResult> {
        self.0.execute()
    }
}

impl<S: RunChannel> RunClient<S> {
    fn negotiate(
        connect: impl FnOnce(&RequestBudget) -> Result<S>,
        host: &str,
        session: &str,
        body: &[u8],
        budget: RequestBudget,
    ) -> Result<Self> {
        let request = run::Request::decode(body)?;
        let budget = run_budget(budget, &request, None);
        let mut socket = connect(&budget)?;
        let end = budget.ipc_deadline();
        let id = token()?;
        let wire = json!(budget.wire());
        let offer = RunOffer {
            host: host.into(),
            session: session.into(),
            sha256: frame::digest(body),
            ingress_ns: wire["started_ns"]
                .as_u64()
                .ok_or_else(|| Fault::refuse("invalid_run_clock"))?,
        };
        let request_header = json!({"op":"run", "version":1, "request_id":id, "body_len":body.len(),
            "budget":wire, "args":offer});
        socket.message(&request_header, body, end)?;
        let response: Reply<RunReady> = run_message(&socket.envelope::<Box<RawValue>>(end)?)?;
        require(
            response.version == 1
                && response.request_id == id
                && response.body_len == 0
                && response.native_timing.is_none()
                && response.error.is_some() != response.result.is_some(),
            "invalid_reply",
        )?;
        if let Some(error) = response.error {
            return Err(error);
        }
        let ready = response.result.unwrap();
        ready.authenticate(&offer, &run_principal(&UnixCredentials::new())?)?;
        let claim = ready.claim(body, &request)?;
        Ok(Self {
            id,
            ready,
            claim,
            end,
            phase: Mutex::new(CallPhase::Ready(socket)),
        })
    }

    fn signal(&self, socket: &mut S, command: RunCommand) -> Result<()> {
        let packet = RunSignal {
            ticket: self.ready.ticket.clone(),
            command,
        };
        socket.message(&packet, &[], self.end)
    }

    fn interrupt(&self, command: RunCommand, reason: &'static str) {
        interrupt_call(&self.phase, reason, |socket, _| {
            self.signal(socket, command)
        });
    }

    fn execute(&self) -> Result<RunResult> {
        let mut phase = self.phase.lock().map_err(Fault::runtime)?;
        match *phase {
            CallPhase::Refused(code) => return Err(Fault::refuse(code)),
            CallPhase::Ready(_) => (),
            _ => return Err(Fault::refuse("run_already_started")),
        }
        let CallPhase::Ready(mut socket) = std::mem::replace(&mut *phase, CallPhase::Finished)
        else {
            unreachable!()
        };
        // Expiry before Start is certain. Once the write begins, only a
        // resident terminal or a later rejoin can establish the outcome.
        remaining(self.end)?;
        let control = socket.duplicate()?;
        self.signal(&mut socket, RunCommand::Start)
            .map_err(run_uncertain)?;
        *phase = CallPhase::Running(control);
        drop(phase);
        // Never hold the write side's mutex across reads or proof validation.
        let result = self.receive(|buf| socket.read_bytes(buf, self.end));
        *self.phase.lock().map_err(Fault::runtime)? = CallPhase::Finished;
        result.map_err(run_uncertain)?
    }

    // Only a well-framed resident refusal is a known outcome. A damaged or
    // missing terminal after start requires rejoin, never an automatic retry.
    fn receive(&self, mut read: impl FnMut(&mut [u8]) -> Result<()>) -> Result<Result<RunResult>> {
        let r: Reply<RunSeal> = run_message(&decode_header::<Box<RawValue>>(&mut read)?)?;
        require(
            r.version == 1
                && r.request_id == self.id
                && r.native_timing.is_none()
                && r.error.is_some() != r.result.is_some(),
            "invalid_reply",
        )?;
        if let Some(error) = r.error {
            require(r.body_len == 0, "invalid_reply")?;
            return Ok(Err(terminal_error(error)));
        }
        require(
            (1..=run::MAX_REPLY_BYTES).contains(&r.body_len),
            "invalid_length",
        )?;
        let mut body = vec![0; r.body_len];
        read(&mut body)?;
        Ok(Ok(r.result.unwrap().open(
            &self.id,
            &self.ready,
            &body,
            self.claim.as_ref(),
        )?))
    }
}

// Handlers that release the service mutex retain a ticket until they can no longer
// change that binding's holder or epoch. Idle frame credits only release bytes.
#[derive(Default)]
struct Flights {
    kept: Option<Kept>,
    runs: std::collections::HashMap<String, RunBinding>,
    enrollment: Option<PathBuf>,
    opened_before: bool,
    live_measured_host: std::collections::HashSet<String>,
    measured: std::collections::HashMap<String, events::Session>,
    retired: std::collections::VecDeque<(String, events::Drain)>,
    active: Vec<std::sync::Weak<str>>,
    opening: std::collections::HashMap<String, Arc<OpenAck>>,
}
struct Kept {
    controller: Option<(u32, std::os::fd::OwnedFd)>,
    output: Option<crate::environment::ProgramOutput>,
    screen: Option<crate::environment::KeptScreen>,
    page_title: Option<String>,
}

impl Kept {
    fn claim(pid: u32) -> Result<(u32, std::os::fd::OwnedFd)> {
        use rustix::process::{Pid, PidfdFlags, pidfd_open};
        let process =
            Pid::from_raw(pid as i32).ok_or_else(|| Fault::refuse("invalid_owner_pid"))?;
        Ok((pid, pidfd_open(process, PidfdFlags::empty())?))
    }

    fn holder(&self) -> Option<u32> {
        let (pid, fd) = self.controller.as_ref()?;
        let mut fds = [PollFd::new(fd, PollFlags::IN)];
        // A poll error cannot grant a second writer.
        (!matches!(poll(&mut fds, Some(&Default::default())), Ok(1))).then_some(*pid)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeptRequest {
    host: String,
    session: String,
    action: String,
}

impl Flights {
    fn kept_request(&mut self, req: KeptRequest, peer: &UnixCredentials) -> Result<Output> {
        let active = self.active(&req.session);
        let kept = self
            .kept
            .as_mut()
            .ok_or_else(|| Fault::refuse("unknown_session"))?;
        let binding = self
            .runs
            .get_mut(&req.session)
            .ok_or_else(|| Fault::refuse("unknown_session"))?;
        require(binding.host == req.host, "foreign_host")?;
        let pid = peer.pid() as u32;
        let holder = kept.holder();
        match req.action.as_str() {
            "inspect" => {
                let title = kept
                    .page_title
                    .clone()
                    .or_else(|| kept.screen.as_ref().and_then(|x| x.title().ok().flatten()));
                return Ok((
                    json!({"holder_pid":holder, "title":title.unwrap_or_default()}),
                    vec![],
                ));
            }
            "acquire" if holder.is_none() => {
                // Neither a late capture nor a pending input can cross this boundary.
                require(!active, "session_busy")?;
                let principal = run_principal(peer)?;
                kept.controller = Some(Kept::claim(pid)?);
                binding.principal = principal;
                binding.latest = Default::default();
            }
            "acquire" => return Ok((json!({"holder_pid":holder,"busy":true}), vec![])),
            "release" if holder == Some(pid) => {
                kept.controller = None;
                binding.principal.clear();
                binding.latest = Default::default();
            }
            "output" if holder == Some(pid) => {
                let output = kept
                    .output
                    .as_ref()
                    .ok_or_else(|| Fault::refuse("no_program_output"))?;
                return Ok((json!({"output":output.read()}), vec![]));
            }
            _ => return Err(Fault::refuse("invalid_request")),
        }
        Ok((json!({"holder_pid":kept.holder()}), vec![]))
    }

    fn retirement(&mut self, session: &str) -> Option<events::Drain> {
        self.runs.remove(session);
        self.live_measured_host.remove(session);
        if let Some(measured) = self.measured.remove(session) {
            let drain = measured.sink.request_close(true);
            if self.retired.len() == 128 {
                self.retired.pop_front();
            }
            self.retired.push_back((session.into(), drain.clone()));
            Some(drain)
        } else {
            self.retired
                .iter()
                .find(|(id, _)| id == session)
                .map(|(_, d)| d.clone())
        }
    }

    fn enter(&mut self, session: &str) -> Arc<str> {
        self.active.retain(|ticket| ticket.strong_count() != 0);
        let ticket = Arc::<str>::from(session);
        self.active.push(Arc::downgrade(&ticket));
        ticket
    }
    fn active(&self, session: &str) -> bool {
        self.active
            .iter()
            .filter_map(|t| t.upgrade())
            .any(|s| &*s == session)
    }
}
impl Flights {
    fn close_session(
        &mut self,
        state: &mut Service,
        session: &str,
        owned: bool,
        epoch: Option<u64>,
        drain: &mut Option<events::Drain>,
    ) -> Result<crate::authority::Output> {
        let result = state.close(session, owned, epoch)?;
        *drain = self.retirement(session);
        Ok(result)
    }
}

type State = Arc<StateCell>;
type StateData = (Service, Flights);

struct StateCell {
    data: Mutex<StateData>,
    wait_lock: Mutex<()>,
    released: Condvar,
}

impl StateCell {
    fn new(service: Service, flights: Flights) -> Self {
        Self {
            data: Mutex::new((service, flights)),
            wait_lock: Mutex::new(()),
            released: Condvar::new(),
        }
    }

    fn guard<'a>(&'a self, data: MutexGuard<'a, StateData>) -> StateGuard<'a> {
        StateGuard {
            state: self,
            data: Some(data),
        }
    }

    fn lock(&self) -> LockResult<StateGuard<'_>> {
        match self.data.lock() {
            Ok(data) => Ok(self.guard(data)),
            Err(error) => Err(PoisonError::new(self.guard(error.into_inner()))),
        }
    }
}

struct StateGuard<'a> {
    state: &'a StateCell,
    data: Option<MutexGuard<'a, StateData>>,
}

impl Deref for StateGuard<'_> {
    type Target = StateData;

    fn deref(&self) -> &StateData {
        self.data.as_deref().unwrap()
    }
}

impl DerefMut for StateGuard<'_> {
    fn deref_mut(&mut self) -> &mut StateData {
        self.data.as_deref_mut().unwrap()
    }
}

impl Drop for StateGuard<'_> {
    fn drop(&mut self) {
        drop(self.data.take());
        // The waiter holds this mutex from its failed try_lock until it starts waiting.
        // No service work holds it, so a timed wait only relocks this short handoff.
        let _wait = self
            .state
            .wait_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        self.state.released.notify_all();
    }
}

fn queued_state(shared: &State, end: Instant) -> Result<StateGuard<'_>> {
    remaining(end)?;
    let attempt = match shared.data.try_lock() {
        Err(TryLockError::WouldBlock) => crate::authority::timed("queue_wait", || {
            #[cfg(test)]
            budget_tests::QUEUE_WAITING.with(|slot| {
                if let Some(waiting) = slot.take() {
                    waiting.send(()).unwrap();
                }
            });
            let mut wait = shared.wait_lock.lock().map_err(Fault::runtime)?;
            loop {
                let left = remaining(end)?;
                match shared.data.try_lock() {
                    Err(TryLockError::WouldBlock) => {
                        (wait, _) = shared
                            .released
                            .wait_timeout(wait, left)
                            .map_err(Fault::runtime)?;
                    }
                    attempt => return Ok::<_, Fault>(attempt),
                }
            }
        })?,
        attempt => attempt,
    };
    match attempt {
        Ok(data) => {
            let guard = shared.guard(data);
            remaining(end)?;
            Ok(guard)
        }
        Err(TryLockError::Poisoned(error)) => {
            // Acquiring a poisoned mutex still takes the lock and must notify on release.
            Err(Fault::runtime(PoisonError::new(
                shared.guard(error.into_inner()),
            )))
        }
        Err(TryLockError::WouldBlock) => unreachable!(),
    }
}

// A poisoned lock can recover custody, but can no longer admit or publish an Open.
fn resume_open(shared: &State) -> (StateGuard<'_>, Result<()>) {
    match shared.lock() {
        Ok(guard) => (guard, Ok(())),
        Err(poisoned) => {
            let error = Fault::runtime(&poisoned);
            (poisoned.into_inner(), Err(error))
        }
    }
}

struct OpenAck {
    display: String,
    resolved: Mutex<bool>,
    changed: Condvar,
}

fn await_open<'a>(
    shared: &'a State,
    guard: StateGuard<'a>,
    pending: &OpenAck,
    stop: &AtomicBool,
    end: Instant,
) -> Result<StateGuard<'a>> {
    drop(guard);
    {
        let locked = pending.resolved.lock().map_err(Fault::runtime)?;
        let (resolved, _) = pending
            .changed
            .wait_timeout_while(locked, remaining(end)?, |done| !*done)
            .map_err(Fault::runtime)?;
        require(*resolved, "deadline")?;
    }
    let guard = queued_state(shared, end)?;
    require(!stop.load(Ordering::Acquire), "host_stopping")?;
    remaining(end)?;
    Ok(guard)
}

struct Opened {
    session: String,
    display: String,
    owned: bool,
}

fn open_reply(
    shared: &State,
    mut guard: StateGuard<'_>,
    stop: &AtomicBool,
    end: Instant,
    opened: Opened,
    send: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let Opened {
        session,
        display,
        owned,
    } = opened;
    let pending = Arc::new(OpenAck {
        display,
        resolved: Mutex::new(false),
        changed: Condvar::new(),
    });
    guard.1.opening.insert(session.clone(), pending.clone());
    drop(guard);
    let sent = send();
    let (mut guard, usable) = resume_open(shared);
    let (state, flights) = &mut *guard;
    let sent = sent
        .and(usable)
        .and_then(|()| require(!stop.load(Ordering::Acquire), "host_stopping"));
    let mut drain = None;
    let settled = if sent.is_err() {
        flights
            .close_session(state, &session, owned, None, &mut drain)
            .map(drop)
    } else {
        Ok(())
    };
    flights.opening.remove(&session);
    *pending.resolved.lock().map_err(Fault::runtime)? = true;
    pending.changed.notify_all();
    drop(guard);
    if let Some(drain) = drain {
        drain.wait(end);
    }
    settled.and(sent)
}

fn handle_at(
    mut s: UnixStream,
    shared: State,
    stop: Arc<AtomicBool>,
    began: Instant,
    began_ns: u64,
    calibration: Calibration,
) -> Result<()> {
    let p = peer(&s, getuid().as_raw())?;
    let intake = RequestBudget::at(began, began_ns, calibration, Kind::Ordinary);
    let req: Request = header(&mut s, intake.operation_deadline())?;
    let _timing = matches!(
        req.op.as_str(),
        "capture"
            | "capture_picture"
            | "open_owned_browser"
            | "open_program"
            | "browser_input"
            | "propose"
            | "run"
    )
    .then(crate::authority::TimingRequest::start);
    let mut budget = RequestBudget::at(began, began_ns, calibration, request_kind(Some(&req.op)));
    if let Some(wire) = req.budget.as_ref() {
        budget = wire.admit(began, began_ns, budget);
    }
    if req.op == "run" {
        return handle_run(&mut s, &shared, &stop, req, p, intake);
    }
    let operation_end = budget.operation_deadline();
    let queue_end = if matches!(req.op.as_str(), "view_capture" | "view_status") {
        operation_end.min(Instant::now() + Duration::from_millis(100))
    } else {
        operation_end
    };
    let guard = match queued_state(&shared, queue_end) {
        Ok(guard) => guard,
        Err(error) if queue_end < operation_end && error.code == "deadline" => {
            req.operation()?;
            return reply(
                &mut s,
                &req.request_id,
                Err(Fault::refuse("session_busy")),
                budget.ipc_deadline(),
            );
        }
        Err(error) => {
            return reply(
                &mut s,
                &req.request_id,
                Err(budget.annotate(error, "queue")),
                budget.ipc_deadline(),
            );
        }
    };
    handle_queued(s, &shared, &stop, req, p, budget, guard)
}

fn handle_queued<'a>(
    mut s: UnixStream,
    shared: &'a State,
    stop: &AtomicBool,
    req: Request,
    p: UnixCredentials,
    budget: RequestBudget,
    mut guard: StateGuard<'a>,
) -> Result<()> {
    let operation_end = budget.operation_deadline();
    let end = budget.ipc_deadline();
    let operation_fault = |error: Fault| {
        if error.code == "deadline"
            && matches!(
                req.op.as_str(),
                "open_program" | "open_owned_browser" | "profile_open"
            )
            && let Ok(Value::Object(mut attempt)) = serde_json::from_str(&error.detail)
            && attempt.contains_key("stage")
            && let Ok(report) = budget.report(None, Some("operation"))
            && let Ok(Value::Object(report)) = serde_json::to_value(report)
        {
            // The caller needs both the admitted budget and the launch/rollback proof.
            attempt.extend(report);
            Fault {
                detail: Value::Object(attempt).to_string(),
                ..error
            }
        } else {
            budget.annotate(error, "operation")
        }
    };
    let queue_refusal = |error| Err(budget.annotate(error, "queue"));
    let send_reply = |s: &mut UnixStream, result| reply(s, &req.request_id, result, end);
    let respond = |s, result: Result<_>| send_reply(s, result.map_err(operation_fault));
    if req.op == "identity" {
        req.validate()?;
        require(
            serde_json::from_str::<Value>(req.args.get())? == json!({}),
            "invalid_request",
        )?;
        let identity = require(!stop.load(Ordering::Acquire), "host_stopping").and_then(|()| {
            remaining(operation_end)?;
            Ok((
                json!({"host":guard.0.incarnation, "request_budget":budget.report(None, None)?}),
                vec![],
            ))
        });
        drop(guard);
        return respond(&mut s, identity);
    }
    if stop.load(Ordering::Acquire) {
        drop(guard);
        let stopped = Fault::refuse("host_stopping");
        // A checked close can distinguish this refusal from a lost teardown reply.
        if req.custody.is_some() && req.operation().is_ok() {
            return send_reply(&mut s, Err(stopped));
        }
        return Err(stopped);
    }
    if let Err(error) = remaining(operation_end) {
        drop(guard);
        return respond(&mut s, Err(error));
    }
    crate::x11::deadline(operation_end);
    if req.op == "kept" {
        req.validate()?;
        let result = guard
            .1
            .kept_request(serde_json::from_str(req.args.get())?, &p);
        drop(guard);
        return respond(&mut s, result);
    }
    if req.op == "run_capabilities" {
        let result = (|| {
            req.validate()?;
            #[derive(Serialize, Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Query {
                host: String,
            }
            let query: Query = run_message(&req.args)?;
            require(query.host == guard.0.incarnation, "foreign_host")?;
            run_principal(&p)?;
            Ok((run_capabilities(), vec![]))
        })();
        drop(guard);
        return respond(&mut s, result);
    }
    let op = req.operation()?;
    require(
        !matches!(op, Operation::Release { .. }),
        "invalid_credit_channel",
    )?;

    let action = match &op {
        Operation::Type { session, .. }
        | Operation::Key { session, .. }
        | Operation::BrowserInput { session, .. } => Some(session.clone()),
        _ => None,
    };
    let display = match &op {
        Operation::Open { display, .. }
        | Operation::OpenAct { display, .. }
        | Operation::OpenFixture { display, .. }
        | Operation::Attach { display, .. } => Some(display.as_str()),
        Operation::ProfileOpen(q) => Some(q.display.as_str()),
        Operation::OpenProgram(q) => Some(q.display()),
        Operation::OpenOwnedBrowser(q) => Some(q.display()),
        Operation::ProviderAttach(r) => Some(r.surface().display.as_str()),
        _ => None,
    }
    .map(str::to_owned);
    let creates = display.is_some();
    let observation = op.observation_kind();
    let session = match &op {
        Operation::HumanControl { session, .. }
        | Operation::Type { session, .. }
        | Operation::Key { session, .. }
        | Operation::BrowserInput { session, .. }
        | Operation::Issue { session, .. }
        | Operation::Cancel { session, .. }
        | Operation::Close { session }
        | Operation::Detach { session }
        | Operation::ViewStatus { session }
        | Operation::FocusProgram { session, .. }
        | Operation::ProgramWindow { session, .. } => Some(session),
        Operation::OpenProgram(q) => match &q.placement {
            crate::authority::Placement::Join { session, .. } => Some(session),
            crate::authority::Placement::New { .. } => None,
        },
        Operation::Propose { proposal } | Operation::Rejoin { proposal } => Some(&proposal.session),
        _ => observation.as_ref().map(|(session, _)| session),
    };
    if let Some(pending) = session.and_then(|id| guard.1.opening.get(id)).cloned() {
        guard = match await_open(shared, guard, &pending, stop, operation_end) {
            Ok(ready) => ready,
            Err(error) => return send_reply(&mut s, queue_refusal(error)),
        };
    }
    let (state, flights) = &mut *guard;
    if let Some(kept) = &flights.kept
        && !matches!(
            op,
            Operation::ViewStatus { .. }
                | Operation::ViewCapture { .. }
                | Operation::HumanControl { .. }
                | Operation::HumanInput { .. }
        )
        && (kept.holder() != Some(p.pid() as u32) || (creates && !flights.runs.is_empty()))
    {
        return send_reply(&mut s, Err(Fault::refuse("wrong_binding")));
    }
    if display
        .as_ref()
        .is_some_and(|d| flights.opening.values().any(|open| &open.display == d))
    {
        drop(guard);
        return send_reply(&mut s, Err(Fault::refuse("session_busy")));
    }
    if let Some(expected) = &req.custody {
        let mut drain = None;
        let mut checked = (|| {
            let (Operation::Close { session } | Operation::Detach { session }) = &op else {
                return Err(Fault::refuse("invalid_request"));
            };
            require(!flights.active(session), "session_busy")?;
            require(state.incarnation == expected.host, "foreign_host")?;
            let owned = matches!(op, Operation::Close { .. });
            flights.close_session(state, session, owned, Some(expected.epoch), &mut drain)
        })();
        drop(guard);
        events::attach_completion(&mut checked, drain, end);
        return respond(&mut s, checked);
    }
    if let Err(error) = remaining(operation_end) {
        drop(guard);
        return respond(&mut s, Err(error));
    }
    let owner = session.and_then(|id| state.run_owner(id));
    if (action.is_some()
        || matches!(op, Operation::Propose { .. })
        || observation
            .as_ref()
            .is_some_and(|(_, kind)| *kind != crate::authority::Observation::View))
        && owner.is_some_and(Owner::taking)
    {
        drop(guard);
        return respond(&mut s, Err(Fault::refuse("session_busy")));
    }
    let rejoin = matches!(op, Operation::Rejoin { .. });
    if let Operation::Propose { proposal } | Operation::Rejoin { proposal } = op {
        let principal = if req.proposal_control {
            match run_principal(&p) {
                Ok(principal) => Some(principal),
                Err(error) => {
                    drop(guard);
                    return respond(&mut s, Err(error));
                }
            }
        } else {
            None
        };
        let _flight = flights.enter(&proposal.session);
        let job = state.job(&proposal);
        let session = proposal.session.clone();
        let boundary = (!rejoin)
            .then(|| flights.measured.get_mut(&session)?.sink.begin())
            .flatten();
        drop(guard);
        let execute = || {
            let result = job.run(*proposal, rejoin);
            if let Some(start) = boundary
                && let Ok(mut guard) = shared.lock()
                && let Some(measured) = guard.1.measured.get_mut(&session)
            {
                if let Ok((value, _)) = &result {
                    measured.terminal(value, start);
                }
                measured.sink.end(start);
            }
            result
        };
        if let Some(principal) = principal {
            return RunWake::during(&mut s, &principal, &req.request_id, end, |socket, wake| {
                let result = PROPOSAL_WAKE.with(|slot| {
                    slot.replace(Some(Arc::clone(wake)));
                    let _wake_guard = ProposalWakeGuard(slot);
                    execute()
                });
                reply(
                    socket,
                    &req.request_id,
                    result.map_err(operation_fault),
                    end,
                )
            });
        }
        return respond(&mut s, execute());
    }
    if let Operation::HumanControl {
        session,
        host,
        geometry,
        epoch,
    } = op
    {
        let _flight = flights.enter(&session);
        let viewer = viewer_window(p.pid());
        let owner = owner.filter(|_| host == state.incarnation).cloned();
        let keeper = viewer.as_ref().map(|_| p.pid());
        let requested = (geometry, epoch);
        let current = keeper.is_some() && requested == (0, 0);
        let reservation = owner
            .as_ref()
            .map_or(Ok(()), |o| o.request_take(keeper))
            .and_then(|_| state.reserve(&session, &host));
        // A refused reservation must release its request before observers enter.
        let mut guard = Some(guard);
        let taken = reservation.and_then(|lease| {
            drop(guard.take());
            let (geometry, epoch) = if current { lease.epochs } else { requested };
            lease.acquire(geometry, epoch, keeper.is_some())
        });
        if let Some(owner) = owner
            && !matches!(&taken, Err(e) if matches!(e.code.as_str(), "session_busy" | "held_input" | "stale_view"))
        {
            owner.clear_take(p.pid());
        }
        drop(guard);
        let (lease, epoch) = match taken {
            Ok(pair) => pair,
            Err(error) => return respond(&mut s, Err(error)),
        };
        let mut granted = json!({"holder":"human","control_epoch":epoch});
        if current {
            granted["geometry_epoch"] = json!(lease.epochs.0);
        }
        send_reply(&mut s, Ok((granted, vec![])))?;
        loop {
            wait_message(&s, stop, || {
                if viewer.as_ref().is_some_and(|viewer| {
                    let mut fds = [PollFd::new(viewer, PollFlags::IN)];
                    poll(&mut fds, Some(&rustix::event::Timespec::default())).is_ok_and(|n| n != 0)
                }) {
                    lease.window_gone();
                }
            })?;
            let began_ns = crate::action::mono_ns();
            let began = Instant::now();
            let mut budget =
                RequestBudget::at(began, began_ns, Calibration::process(), Kind::Ordinary);
            let request: Request = header(&mut s, budget.operation_deadline())?;
            if let Some(wire) = request.budget.as_ref() {
                budget = wire.admit(began, began_ns, budget);
            }
            let mut respond = |result: Result<Output>| {
                reply(
                    &mut s,
                    &request.request_id,
                    result.map_err(|error| budget.annotate(error, "operation")),
                    budget.ipc_deadline(),
                )
            };
            if let Err(error) = remaining(budget.operation_deadline()) {
                return respond(Err(error));
            }
            crate::x11::deadline(budget.operation_deadline());
            let Operation::HumanInput { epoch, input } = request.operation()? else {
                return Err(Fault::refuse("invalid_control_channel"));
            };
            if lease.reply(epoch, input, respond)? {
                return Ok(());
            }
        }
    }
    if let Some(session) = action {
        let _flight = flights.enter(&session);
        let input = state.direct_input(&session, op);
        drop(guard);
        return input(&mut |mut result| {
            if let Ok((info, _)) = &mut result {
                attach_native_timing(info);
            }
            reply(
                &mut s,
                &req.request_id,
                result.map_err(operation_fault),
                end,
            )
        });
    }
    if let Operation::ViewStatus { session } = op {
        let view = state.view(session, false);
        drop(guard);
        return respond(&mut s, view.and_then(|view| view(operation_end)));
    }
    if let Some((session, kind)) = observation {
        use crate::authority::Observation;
        // A witness names the frame that it describes. It takes no credit of its own.
        let captured = !matches!(kind, Observation::ProgramEditable(_));
        let flight = flights.enter(&session);
        let remember_page = flights.kept.is_some()
            && matches!(kind, crate::authority::Observation::OwnedBrowser(_));
        let publication = flights
            .runs
            .get(&session)
            .filter(|binding| {
                matches!(kind, Observation::Frame | Observation::Picture) && binding.matches(&p)
            })
            .cloned();
        let started = flights
            .measured
            .get_mut(&session)
            .and_then(|m| m.sink.begin());
        let capture_view = kind == Observation::View;
        let observe = (!capture_view).then(|| state.observation(session.clone(), kind.clone()));
        let view = capture_view.then(|| state.view(session.clone(), true));
        let view_credit = capture_view.then(|| state.credit_releaser(&session));
        drop(guard);
        let result = match observe {
            Some(observe) => observe.and_then(|observe| observe(Some(operation_end))),
            None => view.unwrap().and_then(|view| view(operation_end)),
        };
        // Chrome's X title is a custody token. Keep the last observed tab title
        // in memory alongside the session, even after its controller exits.
        if remember_page
            && let Ok((value, _)) = &result
            && let Some(tabs) = value.get("tabs").and_then(Value::as_array)
            && let Ok(mut guard) = shared.lock()
            && let Some(kept) = &mut guard.1.kept
        {
            kept.page_title = tabs
                .iter()
                .find(|tab| tab["active"] == true)
                .and_then(|tab| tab["title"].as_str())
                .map(|title| title.chars().take(200).collect());
        }
        // Only a live ordinary capture can back a new run. Keep its descriptor
        // (never the raster) until the same credit channel is released.
        let published = publication
            .and_then(|binding| binding.publish(&session, result.as_ref().ok()?, budget));
        let ended = started.map(|start| (start, crate::action::mono_ns()));
        if let Some((start, at)) = ended
            && let Ok(mut guard) = shared.lock()
            && let Some(measured) = guard.1.measured.get_mut(&session)
        {
            measured.sink.observe(
                at,
                start,
                result
                    .as_ref()
                    .ok()
                    .map(|(v, _)| v)
                    .filter(|v| captured && v["frame_id"].is_string()),
            );
            measured.sink.end(start);
        }
        drop(flight);
        let frame = result
            .as_ref()
            .ok()
            .filter(|_| captured)
            .and_then(|(v, _)| v["frame_id"].as_str())
            .map(str::to_owned);
        let sent = respond(&mut s, result);
        if let Some(frame) = frame {
            return settle_lease(
                &mut s,
                &req.request_id,
                &session,
                &frame,
                stop,
                sent,
                || {
                    let release = match view_credit {
                        Some(release) => release?(frame.clone()),
                        None => {
                            let release = shared
                                .lock()
                                .map_err(Fault::runtime)?
                                .0
                                .release_credit(&session, frame.clone())?;
                            release()
                        }
                    };
                    let result = match release {
                        Err(error)
                            if error.code == "already_released"
                                && published.as_ref().is_some_and(|p| {
                                    p.frame_id == frame && p.handed_off.load(Ordering::Acquire)
                                }) =>
                        {
                            Ok((json!({"released":frame}), vec![]))
                        }
                        result => result,
                    };
                    if started.is_some()
                        && result.is_ok()
                        && let Ok(mut guard) = shared.lock()
                        && let Some(measured) = guard.1.measured.get_mut(&session)
                    {
                        measured.sink.release(&frame);
                    }
                    result
                },
            );
        }
        return sent;
    }
    if creates && p.pid() <= 0 {
        drop(guard);
        return send_reply(&mut s, Err(Fault::refuse("peer_pid_unavailable")));
    }
    let enrollment = flights.enrollment.as_ref().and_then(|_| match &op {
        Operation::OpenAct { run, .. } | Operation::OpenFixture { run, .. } => Some(run.clone()),
        Operation::OpenProgram(q) => Some(q.run.clone()),
        Operation::OpenOwnedBrowser(q) => Some(q.run.clone()),
        Operation::ProviderAttach(r) => Some(r.run().to_owned()),
        Operation::Attach {
            browser: Some(b), ..
        } => Some(b.run.clone()),
        Operation::Attach { ax: Some(a), .. } => Some(a.run.clone()),
        _ => None,
    });
    let route = match &op {
        Operation::OpenOwnedBrowser(_) => Some(run::Route::Cdp),
        Operation::OpenProgram(q) if q.executable_identity.is_some() => Some(run::Route::Atspi),
        Operation::OpenProgram(_) => Some(run::Route::Visual),
        _ => None,
    };
    let mut drain = None;
    let mut result = match &op {
        Operation::Close { session } | Operation::Detach { session } => {
            let owned = matches!(op, Operation::Close { .. });
            flights.close_session(state, session, owned, None, &mut drain)
        }
        Operation::OpenProgram(_) | Operation::OpenOwnedBrowser(_) => {
            let kind = request_kind(Some(req.op.as_str()));
            crate::authority::with_open_budget(budget, kind, || state.request(op))
        }
        Operation::ProfileOpen(q) if q.mode == "launch" => {
            crate::authority::with_open_budget(budget, Kind::Ordinary, || state.request(op))
        }
        Operation::Open { .. } | Operation::OpenAct { .. } | Operation::OpenFixture { .. } => {
            crate::authority::with_open_budget(budget, Kind::Ordinary, || state.request(op))
        }
        _ => remaining(operation_end).and_then(|_| state.request(op)),
    };
    if let Some(run) = enrollment
        && let Some(grant) = &flights.enrollment
        && let Ok((v, _)) = &mut result
        && let Some(session) = v["session"].as_str()
    {
        let reset = if !flights.opened_before {
            "cold"
        } else if flights.live_measured_host.is_empty() {
            "warm"
        } else {
            "overlap"
        };
        match events::Sink::enroll(grant, &run, reset) {
            Ok(sink) => {
                flights
                    .measured
                    .insert(session.into(), events::Session::new(sink));
            }
            Err(_) => v["measurement"] = json!("invalid_assignment"),
        }
    }
    if creates && let Ok((info, _)) = &mut result {
        if let Some(kept) = &mut flights.kept {
            kept.output = crate::environment::PROGRAM_OUTPUT.take();
            kept.screen = crate::environment::KeptScreen::new(info).ok();
        }
        if flights.enrollment.is_some()
            && let Some(id) = info["session"].as_str()
        {
            flights.opened_before = true;
            flights.live_measured_host.insert(id.into());
        }
        info["peer_uid"] = json!(p.uid());
        info["peer_pid"] = json!(p.pid());
        info["peer_gid"] = json!(p.gid());
    }
    if let Some(display) = display
        && let Ok((info, _)) = &mut result
        && let Some(session) = info["session"].as_str().map(str::to_owned)
    {
        if let Some(route) = route
            && info["mode"] == "owned"
            && let Ok(principal) = run_principal(&p)
        {
            flights.runs.insert(
                session.clone(),
                RunBinding {
                    principal,
                    host: state.incarnation.clone(),
                    route,
                    latest: Default::default(),
                },
            );
        }
        let opened = Opened {
            session,
            display,
            owned: info["mode"] == "owned",
        };
        attach_native_timing(info);
        let mut expired = false;
        let outcome = open_reply(shared, guard, stop, end, opened, || {
            if let Err(error) = remaining(operation_end) {
                expired = true;
                return Err(error);
            }
            send_reply(&mut s, result)
        });
        return match outcome {
            Err(error) if expired => respond(&mut s, Err(error)),
            result => result,
        };
    }
    drop(guard);
    events::attach_completion(&mut result, drain, end);
    if creates && let Ok((info, _)) = &mut result {
        attach_native_timing(info);
    }
    respond(&mut s, result)
}

fn attach_native_timing(info: &mut Value) {
    if let Some(info) = info.as_object_mut()
        && let Some(timing) = crate::authority::native_timing()
    {
        info.insert("_native_timing".into(), timing);
    }
}
// Only the viewer's own keeper has a window process to monitor.
fn viewer_window(pid: i32) -> Option<std::os::fd::OwnedFd> {
    let proc = PathBuf::from(format!("/proc/{pid}"));
    let binary = fs::read_link(proc.join("exe")).ok()?;
    if binary.file_name()? != "standpoint-viewer"
        || !fs::read(proc.join("cmdline"))
            .ok()?
            .split(|b| *b == 0)
            .any(|arg| arg == b"--hold")
    {
        return None;
    }
    let parent = || -> Option<i32> {
        fs::read_to_string(proc.join("stat"))
            .ok()?
            .rsplit_once(") ")?
            .1
            .split_whitespace()
            .nth(1)?
            .parse()
            .ok()
    };
    let pid = parent()?;
    let fd = rustix::process::pidfd_open(
        rustix::process::Pid::from_raw(pid)?,
        rustix::process::PidfdFlags::empty(),
    )
    .ok()?;
    (parent()? == pid && fs::read_link(format!("/proc/{pid}/exe")).ok()? == binary).then_some(fd)
}

fn wait_message(s: &UnixStream, stop: &AtomicBool, check: impl Fn()) -> Result<()> {
    let mut marker = [0u8; 1];
    use rustix::net::{RecvFlags, recv};
    // Held views have no idle expiry. A partial release is subject to the wire deadline.
    s.set_read_timeout(Some(Duration::from_millis(250)))?;
    while !stop.load(Ordering::Acquire) {
        check();
        match recv(s, &mut marker[..], RecvFlags::PEEK) {
            Ok((0, _)) => return Err(Fault::refuse("stream_disconnected")),
            Ok(_) => break,
            Err(rustix::io::Errno::AGAIN | rustix::io::Errno::INTR) => continue,
            Err(e) => return Err(Fault::runtime(e)),
        }
    }
    require(!stop.load(Ordering::Acquire), "host_stopping")
}
fn settle_lease(
    s: &mut UnixStream,
    id: &str,
    session: &str,
    frame: &str,
    stop: &AtomicBool,
    sent: Result<()>,
    settle: impl FnOnce() -> Result<Output>,
) -> Result<()> {
    let released = (|| {
        sent?;
        wait_message(s, stop, || {})?;
        let r: Request = header(s, Instant::now() + Duration::from_secs(2))?;
        require(
            r.request_id == id
                && matches!(r.operation()?,Operation::Release{session:s,frame:f} if s==session && f==frame),
            "invalid_credit_channel",
        )
    })();
    let settlement = settle();
    released?;
    reply(s, id, settlement, Instant::now() + Duration::from_secs(1))
}
struct Endpoint {
    path: PathBuf,
    identity: (u64, u64),
}
impl Endpoint {
    fn remove(&self) -> Result<()> {
        let m = fs::symlink_metadata(&self.path)?;
        require((m.dev(), m.ino()) == self.identity, "endpoint_replaced")?;
        fs::remove_file(&self.path)?;
        Ok(())
    }
}
pub fn serve(path: &Path, work: &Path, stop: Arc<AtomicBool>) -> Result<()> {
    serve_with_owner(path, work, stop, None)
}

pub fn serve_with_owner(
    path: &Path,
    work: &Path,
    stop: Arc<AtomicBool>,
    owner: Option<u32>,
) -> Result<()> {
    if endpoint(path)? != work {
        private_endpoint_directory(work).map_err(|_| Fault::refuse("invalid_work_directory"))?;
    }
    // Prime the startup probes before publishing a ready endpoint.
    Calibration::process();
    let service = Service::new(work)?;
    let incarnation = service.incarnation.clone();
    let enrollment = std::env::var_os("STANDPOINT_MEAS_GRANTS").map(PathBuf::from);
    if enrollment.is_some() {
        let _ = events::image_digest();
    }
    let state = Arc::new(StateCell::new(
        service,
        Flights {
            kept: owner.map(Kept::claim).transpose()?.map(|controller| Kept {
                controller: Some(controller),
                output: None,
                screen: None,
                page_title: None,
            }),
            enrollment,
            ..Default::default()
        },
    ));
    let listener = UnixListener::bind(path)?;
    let m = fs::symlink_metadata(path).map_err(Fault::cleanup)?;
    if !m.file_type().is_socket() || m.uid() != getuid().as_raw() {
        return Err(Fault::cleanup("bound socket identity unavailable"));
    }
    let guard = Endpoint {
        path: path.into(),
        identity: (m.dev(), m.ino()),
    };
    let mut workers = vec![];
    let result = (|| {
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
        check_socket(path)?;
        listener.set_nonblocking(true)?;
        crate::profile::sweep_orphan_clones(work);
        println!(
            "{}",
            json!({"ready":true,"socket":path,"host":incarnation,"pid":std::process::id(),"start_time":crate::x11::start(std::process::id())?,"uid":getuid().as_raw()})
        );
        accept_connections(&mut workers, &state, &stop, &listener, owner.map(|_| work))
    })();
    drop(listener);
    let automatic = owner.is_some() && !stop.load(Ordering::Acquire) && result.is_ok();
    finish_connections(result, workers, &state, &stop, &guard)?;
    if owner.is_some() {
        fs::File::create_new(work.join("closed"))?.write_all(incarnation.as_bytes())?;
        if automatic {
            let run = work
                .parent()
                .ok_or_else(|| Fault::refuse("invalid_work_directory"))?;
            if let Ok(bytes) = fs::read(run.join("allocation.json")) {
                let mut receipt: Value = serde_json::from_slice(&bytes)?;
                require(receipt["session"]["host"] == incarnation, "foreign_host")?;
                receipt["status"] = json!("closed");
                receipt["owned_objects_absent"] = json!(true);
                let mut file = fs::File::create_new(run.join("control-receipt.json"))?;
                file.write_all(&serde_json::to_vec(&receipt)?)?;
                file.sync_all()?;
                fs::remove_file(run.join("custody.json"))?;
            }
            if let Some(parent) = path.parent().filter(|parent| *parent != work) {
                let _ = fs::remove_dir(parent);
            }
        }
    }
    Ok(())
}

type Worker = (UnixStream, thread::JoinHandle<()>);

fn accept_connections(
    workers: &mut Vec<Worker>,
    state: &State,
    stop: &Arc<AtomicBool>,
    listener: &UnixListener,
    kept_work: Option<&Path>,
) -> Result<()> {
    let mut check = Instant::now();
    let mut readiness = [PollFd::new(listener, PollFlags::IN)];
    let stop_check = Duration::from_millis(2)
        .try_into()
        .map_err(Fault::runtime)?;
    while !stop.load(Ordering::Acquire) {
        if let Some(work) = kept_work
            && Instant::now() >= check
        {
            check = Instant::now() + Duration::from_millis(500);
            let Ok(data) = state.data.try_lock() else {
                continue;
            };
            let guard = state.guard(data);
            let flights = &guard.1;
            if flights.runs.is_empty() || !work.join("../allocation.json").is_file() {
                if flights.kept.as_ref().and_then(Kept::holder).is_none() {
                    break;
                }
            } else if let Some(id) = flights.runs.keys().next()
                && !flights.active(id)
                && let Some(kept) = &flights.kept
                && kept.screen.as_ref().is_some_and(|screen| screen.over())
            {
                break;
            }
        }
        for i in (0..workers.len()).rev() {
            if workers[i].1.is_finished() {
                workers
                    .swap_remove(i)
                    .1
                    .join()
                    .map_err(|_| Fault::cleanup("connection panicked"))?;
            }
        }
        match listener.accept() {
            Ok((s, _)) if workers.len() < 32 => {
                let began_ns = crate::action::mono_ns();
                let began = Instant::now();
                let shared = state.clone();
                let flag = stop.clone();
                let wake = s.try_clone()?;
                workers.push((
                    wake,
                    thread::Builder::new().spawn(move || {
                        let _ = handle_at(s, shared, flag, began, began_ns, Calibration::process());
                    })?,
                ));
            }
            Ok((s, _)) => {
                let _ = s.shutdown(Shutdown::Both);
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                match poll(&mut readiness, Some(&stop_check)) {
                    Ok(0) | Err(rustix::io::Errno::INTR) => {}
                    Ok(_) => require(
                        readiness[0].revents().contains(PollFlags::IN),
                        "listener_unavailable",
                    )?,
                    Err(e) => return Err(Fault::runtime(e)),
                }
            }
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

fn finish_connections(
    result: Result<()>,
    workers: Vec<Worker>,
    state: &State,
    stop: &AtomicBool,
    guard: &Endpoint,
) -> Result<()> {
    stop.store(true, Ordering::Release);
    for (s, _) in &workers {
        let _ = s.shutdown(Shutdown::Both);
    }
    let mut joined = Ok(());
    for (_, w) in workers {
        joined = joined.and(w.join().map_err(|_| Fault::cleanup("connection panicked")));
    }
    let mut service = match state.lock() {
        Ok(lock) => lock,
        Err(poison) => {
            joined = joined.and(Err(Fault::cleanup("service poisoned")));
            poison.into_inner()
        }
    };
    if service.1.kept.is_some() {
        crate::x11::deadline(request_budget(Kind::Teardown).operation_deadline());
    }
    let cleanup = service.0.shutdown();
    let removed = guard.remove().map_err(Fault::cleanup);
    cleanup.and(removed).and(joined).and(result)
}
pub fn identify(path: &Path, pin: Option<PeerPin>) -> Result<String> {
    identity(path, pin)?["host"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| Fault::refuse("invalid_reply"))
}

/// Query the frozen resident admission without changing its sessions.
pub fn identity(path: &Path, pin: Option<PeerPin>) -> Result<Value> {
    Ok(wire_call(
        path,
        pin,
        json!({"op":"identity","args":{}}),
        None,
        false,
        None,
    )?
    .result)
}

#[cfg(test)]
#[allow(dead_code)] // Used by the Lab overlays.
fn authenticated(path: &Path, pin: Option<PeerPin>) -> Result<UnixStream> {
    authenticate_budgeted(path, pin, &request_budget(Kind::Ordinary))
}

fn authenticate_budgeted(
    path: &Path,
    pin: Option<PeerPin>,
    budget: &RequestBudget,
) -> Result<UnixStream> {
    let end = budget.connect_deadline();
    let stream = authenticate_with(path, pin, |path| connect_until(path, end))?;
    remaining(end)?;
    Ok(stream)
}

fn authenticate_with(
    path: &Path,
    pin: Option<PeerPin>,
    connect: impl FnOnce(&Path) -> Result<UnixStream>,
) -> Result<UnixStream> {
    let before = check_socket(path)?;
    if let Some(pin) = &pin {
        require(
            (before.dev(), before.ino()) == (pin.device, pin.inode),
            "foreign_endpoint",
        )?;
    }
    let s = connect(path)?;
    let credentials = peer(&s, getuid().as_raw())?;
    if let Some(pin) = pin {
        let after = check_socket(path)?;
        require(
            (after.dev(), after.ino()) == (pin.device, pin.inode)
                && Some(pin.pid) == u32::try_from(credentials.pid()).ok()
                && pin.pid > 1
                && crate::x11::start(pin.pid)? == pin.start,
            "foreign_endpoint",
        )?;
    }
    Ok(s)
}

// The Lab overlay can supply tests that need access to the events module's internals.
#[cfg(test)]
#[allow(unused_macros)]
macro_rules! ipc_event_tests {
    () => {};
}

#[cfg(test)]
#[allow(unused_macros)]
macro_rules! ipc_budget_tests {
    () => {};
}

#[cfg(test)]
mod budget_tests {
    use std::sync::mpsc;

    thread_local! {
        pub(super) static QUEUE_WAITING: std::cell::Cell<Option<mpsc::Sender<()>>> =
            const { std::cell::Cell::new(None) };
    }

    ipc_budget_tests!();
}

mod events {
    //! Medición measurement rows (`vp.meas.row.v0`): enrolment against a private
    //! hook-assignment grant, one writer thread per run, and the sealed clock proof.
    use crate::action::{mono_ns, valid_id};
    use crate::frame::digest;
    use rustix::fs::{CWD, Mode, OFlags, RenameFlags, renameat_with};
    use serde_json::{Map, Value, json};
    use std::collections::HashSet;
    use std::fs::{self, File};
    use std::io::{self, Read, Write};
    use std::os::unix::fs::MetadataExt;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Condvar, LockResult, Mutex, MutexGuard, OnceLock, PoisonError};
    use std::time::{Duration, Instant};

    /// Rows queued ahead of the writer; a row beyond them is dropped.
    const SLOTS: usize = 8;
    const LINE_MAX: usize = 4096;
    const FILE_MAX: u64 = 16 * 1024;
    /// The longest a close waits for the writer's outcome.
    const DRAIN: Duration = Duration::from_secs(2);
    const OWN: OFlags = OFlags::NOFOLLOW.union(OFlags::CLOEXEC);
    const OFFER_LOG: &str = "surface-offers.jsonl";
    const RELEASE_LOG: &str = "surface-releases.jsonl";
    const SURFACE: &str = "standpoint.surface";
    /// Terminal stages: row name, end stamp, then the stage's own duration (`*_ns`)
    /// or its start stamp (`*_mono_ns`).
    #[rustfmt::skip]
    const STAGES: [(&str, &str, &str); 4] = [
        ("stage.journal_sync", "/admitted_mono_ns", "/journal_sync_ns"),
        ("stage.dispatch", "/dispatch_end_mono_ns", "/dispatch_begin_mono_ns"),
        ("stage.effect_wait", "/settle_end_mono_ns", "/effect_wait_ns"),
        ("stage.effect_verify", "/effect/verified_mono_ns", "/dispatch_end_mono_ns"),
    ];

    fn check(ok: bool, reason: &str) -> io::Result<()> {
        ok.then_some(()).ok_or_else(|| io::Error::other(reason))
    }
    /// Ours, with no group or other permission bits.
    fn owned(meta: &fs::Metadata) -> bool {
        meta.uid() == rustix::process::geteuid().as_raw() && meta.mode() & 0o077 == 0
    }
    /// A small private regular file with one link, read without following a final symlink.
    fn read_owned(path: &Path) -> io::Result<Vec<u8>> {
        let fd = rustix::fs::open(path, OWN | OFlags::RDONLY | OFlags::NONBLOCK, Mode::empty())?;
        let (file, mut bytes) = (File::from(fd), Vec::new());
        let meta = file.metadata()?;
        let private = meta.is_file() && meta.nlink() == 1 && owned(&meta);
        check(private && meta.len() <= FILE_MAX, "unsafe_measurement_file")?;
        file.take(FILE_MAX + 1).read_to_end(&mut bytes)?;
        check(bytes.len() as u64 == meta.len(), "unstable_file")?;
        Ok(bytes)
    }
    fn create(path: &Path) -> io::Result<File> {
        let flags = OWN | OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::APPEND;
        Ok(rustix::fs::open(path, flags, Mode::RUSR | Mode::WUSR)?.into())
    }
    /// Removes a name this run created; true once the name is gone.
    fn withdraw(path: &Path) -> bool {
        fs::remove_file(path).map_or_else(|e| e.kind() == io::ErrorKind::NotFound, |()| true)
    }
    fn fields(value: Value) -> Map<String, Value> {
        serde_json::from_value(value).unwrap_or_default()
    }
    fn gauge(name: &str, unit: &str, value: u64) -> Value {
        json!({"kind":"gauge","name":name,"unit":unit,"value":value})
    }
    /// A companion line: the frame's identity under Medición's names, plus `extra`.
    fn frame_line(f: &Value, extra: Value) -> Value {
        let mut line = fields(json!({"offer_id":f["frame_id"],"generation":f["sequence"],
            "incarnation":f["host"],"epoch":f["geometry_epoch"],"control_epoch":f["control_epoch"],
            "sha256":f["sha256"]}));
        line.extend(fields(extra));
        Value::Object(line)
    }

    /// A row's time, body and optional companion line.
    type Row = (u64, Value, Option<(&'static str, Value)>);
    /// The producer/writer handoff and the close disposition, under one lock.
    #[derive(Default)]
    struct State {
        queue: Vec<Row>,
        open: Vec<u64>,
        dropped: u64,
        close: Option<bool>,
        outcome: Option<&'static str>,
        verdict: Option<&'static str>,
        proof: Option<PathBuf>,
    }
    type Shared = (Mutex<State>, Condvar);
    fn unpoison<T>(result: LockResult<T>) -> T {
        result.unwrap_or_else(PoisonError::into_inner)
    }
    fn lock(shared: &Shared) -> MutexGuard<'_, State> {
        unpoison(shared.0.lock())
    }
    fn update(shared: &Shared, change: impl FnOnce(&mut State)) {
        change(&mut lock(shared));
        shared.1.notify_all();
    }

    /// One enrolled run. Rows queue without blocking; a row stamped at or after an open
    /// boundary (`begin`) waits for that boundary's `end`, so row times stay monotone.
    pub struct Sink {
        shared: Arc<Shared>,
        pin: String,
        ids: HashSet<String>,
        readers: bool,
    }
    impl Sink {
        pub fn enroll(grant: &Path, run: &str, reset: &str) -> io::Result<Self> {
            check(
                valid_id(run)
                    && run.starts_with(|c: char| c.is_ascii_alphanumeric())
                    && grant.is_absolute()
                    && fs::canonicalize(grant)? == grant,
                "invalid_enrollment",
            )?;
            let root = grant.join(run);
            for dir in [grant.to_path_buf(), root.clone(), root.join(SURFACE)] {
                let meta = fs::symlink_metadata(dir)?;
                check(meta.is_dir() && owned(&meta), "unsafe_measurement_dir")?;
            }
            let raw = read_owned(&root.join("hook-assignment.json"))?;
            let pin = digest(&raw);
            let pinned = read_owned(&grant.join(format!("{run}.sha256")))?;
            check(pinned == pin.as_bytes(), "assignment_digest")?;
            let a: Value = serde_json::from_slice(&raw)?;
            let short = |s: &str| valid_id(s) && s.len() <= 32;
            let ids: Option<HashSet<String>> = (a["proposal_ids"].as_array())
                .filter(|ids| ids.len() <= 32)
                .and_then(|ids| {
                    ids.iter()
                        .map(|i| i.as_str().filter(|i| short(i)).map(Into::into))
                        .collect()
                });
            let labels = a.get("labels").cloned().unwrap_or_else(|| json!({}));
            let labeled = labels.as_object().is_some_and(|l| {
                l.iter().all(|(k, v)| {
                    ["pair_id", "arm", "order", "block"].contains(&k.as_str())
                        && v.as_str().is_some_and(short)
                })
            });
            let registry = digest(&read_owned(&root.join("registry.jsonl"))?);
            let argv = digest(&fs::read("/proc/self/cmdline")?);
            let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id")?;
            let namespace = fs::metadata("/proc/self/ns/time")?.ino();
            let build = image_digest()?;
            let basis =
                json!({"clock_id":"CLOCK_MONOTONIC","boot":boot.trim(),"time_namespace":namespace});
            check(
                a["schema"] == "standpoint.hook-assignment/v1"
                    && a["run_id"] == run
                    && a["planned_run_id"] == run
                    && a["registry_sha256"] == registry
                    && a["writers"][SURFACE] == build
                    && a["clock_basis"] == basis
                    && labeled,
                "foreign_assignment",
            )?;
            let assigned = a["reset"]
                .as_str()
                .filter(|r| matches!(*r, "cold" | "warm"));
            let (Some(ids), Some(assigned)) = (ids, assigned) else {
                return Err(io::Error::other("foreign_assignment"));
            };
            let pid = std::process::id();
            let birth = crate::x11::start(pid).map_err(|f| io::Error::other(f.code))?;
            let process = json!([pid, birth]);
            let same = a["surface_process"] == process && a["surface_argv_sha256"] == argv;
            check(same && reset == assigned, "surface_process")?;
            let readers = a["readers"].as_array().is_some_and(|r| !r.is_empty());
            let logs: &[&'static str] = if readers {
                &[OFFER_LOG, RELEASE_LOG]
            } else {
                &[]
            };
            let mut envelope = fields(labels);
            envelope.extend(fields(
                json!({"schema":"vp.meas.row.v0","component":SURFACE,
                "run_id":run,"pid":pid,"clock":"monotonic","build":build}),
            ));
            let res = rustix::time::clock_getres(rustix::time::ClockId::Monotonic);
            let clock = fields(
                json!({"component":SURFACE,"clock_id":"CLOCK_MONOTONIC","pid":pid,
                "birth":birth,"boot":boot.trim(),"time_namespace":namespace,"reset":assigned,
                "resolution_ns":res.tv_sec as u64 * 1_000_000_000 + res.tv_nsec as u64}),
            );
            let opened = mono_ns();
            let mut writer = Writer {
                shared: Arc::default(),
                rows: create(&root.join(SURFACE).join(format!("{run}.jsonl")))?,
                logs: (logs.iter())
                    .map(|&log| Ok((log, create(&root.join(log))?)))
                    .collect::<io::Result<_>>()?,
                envelope,
                clock,
                root,
                opened,
                seq: 0,
                last: 0,
                lost: 0,
                failed: false,
            };
            let open = json!({"kind":"run_open","argv_sha256":argv,"config_sha256":pin});
            writer.append((opened, open, None), true)?;
            let shared = writer.shared.clone();
            std::thread::Builder::new()
                .name("measurement".into())
                .spawn(move || writer.run())?;
            Ok(Self {
                shared,
                pin,
                ids,
                readers,
            })
        }
        pub(super) fn begin(&mut self) -> Option<u64> {
            let mut s = lock(&self.shared);
            if s.open.len() >= SLOTS {
                s.dropped += 1;
                return None;
            }
            let start = mono_ns();
            s.open.push(start);
            Some(start)
        }
        pub(super) fn end(&mut self, start: u64) {
            update(&self.shared, |s| {
                if let Some(i) = s.open.iter().position(|&open| open == start) {
                    s.open.remove(i);
                }
            });
        }
        pub(super) fn release(&mut self, id: &str) {
            if self.readers {
                let at = mono_ns();
                let line = json!({"event":"release","offer_id":id,"observed_ns":at});
                self.push(
                    at,
                    gauge("frame.released", "credits", 1),
                    Some((RELEASE_LOG, line)),
                );
            }
        }
        pub(super) fn observe(&mut self, at: u64, start: u64, frame: Option<&Value>) {
            let offer = frame.filter(|_| self.readers).map(|f| {
                let took = json!({"capture":f["capture_ns"],"normalize":f["normalize_ns"],
                    "hash":f["hash_ns"],"publish":f["publish_ns"]});
                let extra = json!({"format":"RGB24","width":f["width"],"height":f["height"],
                    "stride":f["stride"],"offer_ns":at,"source_durations_ns":took});
                (OFFER_LOG, frame_line(f, extra))
            });
            let span =
                json!({"kind":"span","name":"stage.observe","dur_ns":at.saturating_sub(start)});
            self.push(at, span, offer);
        }
        pub(super) fn request_close(self, ok: bool) -> Drain {
            update(&self.shared, |s| s.close = Some(ok));
            Drain(self.shared.clone(), self.pin.clone())
        }
        fn push(&mut self, at: u64, body: Value, side: Option<(&'static str, Value)>) {
            update(&self.shared, |s| {
                if s.queue.len() < SLOTS {
                    s.queue.push((at, body, side));
                } else {
                    s.dropped += 1;
                }
            });
        }
    }
    impl Drop for Sink {
        /// A run whose sink goes away unclosed ends as a producer error.
        fn drop(&mut self) {
            update(&self.shared, |s| {
                s.close.get_or_insert(false);
            });
        }
    }

    /// The only thread that writes a run's files.
    struct Writer {
        shared: Arc<Shared>,
        rows: File,
        logs: Vec<(&'static str, File)>,
        envelope: Map<String, Value>,
        clock: Map<String, Value>,
        root: PathBuf,
        opened: u64,
        seq: u64,
        last: u64,
        lost: u64,
        failed: bool,
    }
    impl Writer {
        fn run(mut self) {
            let (ok, dropped) = loop {
                let (rows, close, dropped) = self.take();
                for row in rows {
                    self.failed = self.failed || self.append(row, false).is_err();
                }
                if let Some(ok) = close {
                    break (ok, dropped);
                }
            };
            let (outcome, proof) = self.close(ok, dropped);
            update(&self.shared, |s| {
                // A drain that already timed out has disowned the proof.
                match proof {
                    Some(proof) if s.verdict.is_some() => {
                        withdraw(&proof);
                    }
                    proof => s.proof = proof,
                }
                s.outcome = Some(outcome);
            });
        }
        /// Rows stamped before every open boundary, in time order; at close, all rows.
        fn take(&self) -> (Vec<Row>, Option<bool>, u64) {
            let mut s = lock(&self.shared);
            loop {
                if s.close.is_some() {
                    s.dropped += s.open.len() as u64;
                    s.open.clear();
                }
                let open = s.open.iter().copied().min();
                let (mut ready, held): (Vec<Row>, _) = std::mem::take(&mut s.queue)
                    .into_iter()
                    .partition(|row| open.is_none_or(|open| row.0 < open));
                s.queue = held;
                if !ready.is_empty() || s.close.is_some() {
                    ready.sort_by_key(|row| row.0);
                    return (ready, s.close, s.dropped);
                }
                s = unpoison(self.shared.1.wait(s));
            }
        }
        fn append(&mut self, (at, body, side): Row, required: bool) -> io::Result<()> {
            let mut row = self.envelope.clone();
            row.extend(fields(body));
            row.insert("t_mono_ns".into(), at.into());
            row.insert("seq".into(), self.seq.into());
            let text = Value::Object(row).to_string() + "\n";
            let companion = if let Some((name, mut line)) = side {
                let (_, log) = self
                    .logs
                    .iter_mut()
                    .find(|(log, _)| *log == name)
                    .ok_or_else(|| io::Error::other("missing_measurement_companion"))?;
                line["row_ref"] = json!([SURFACE, self.seq]);
                let line = format!("{line}\n");
                check(
                    line.len() <= LINE_MAX,
                    "measurement_companion_line_too_long",
                )?;
                Some((log, line))
            } else {
                None
            };
            if at < self.last || text.len() > LINE_MAX {
                check(!required, "unwritable_required_measurement_row")?;
                // Writing it would break time order or the line bound: it is lost.
                self.lost += 1;
                return Ok(());
            }
            self.rows.write_all(text.as_bytes())?;
            if let Some((log, line)) = companion {
                log.write_all(line.as_bytes())?;
            }
            (self.seq, self.last) = (self.seq + 1, at);
            Ok(())
        }
        /// Writes the last row and, for a run without loss, publishes the clock proof.
        fn close(&mut self, ok: bool, dropped: u64) -> (&'static str, Option<PathBuf>) {
            let (at, lost) = (mono_ns(), dropped + self.lost);
            if self.failed {
                return ("io_error", None);
            }
            let row = if lost > 0 {
                json!({"kind":"counter","name":"metadata.dropped","value":lost})
            } else {
                let status = if ok { "ok" } else { "error" };
                json!({"kind":"run_close","rows":self.seq + 1,"status":status})
            };
            let written = self
                .append((at, row, None), true)
                .and_then(|()| self.rows.sync_data())
                .and_then(|()| self.logs.iter().try_for_each(|(_, log)| log.sync_data()));
            if written.is_err() {
                return ("io_error", None);
            }
            if lost > 0 {
                return ("metadata_loss", None);
            }
            let pending = self.root.join(format!(".clock-{SURFACE}.pending"));
            let proof = self.root.join(format!("clock-{SURFACE}.json"));
            let mut clock = Value::Object(self.clock.clone());
            clock["valid_ns"] = json!([self.opened, at]);
            let Ok(mut file) = create(&pending) else {
                return ("io_error", None);
            };
            let rename = || renameat_with(CWD, &pending, CWD, &proof, RenameFlags::NOREPLACE);
            let sealed = (file.write_all(clock.to_string().as_bytes()))
                .and_then(|()| file.sync_all())
                .and_then(|()| Ok(rename()?));
            match sealed {
                Ok(()) => (if ok { "sealed" } else { "producer_error" }, Some(proof)),
                Err(_) if withdraw(&pending) => ("io_error", None),
                Err(_) => ("cleanup_unproved", None),
            }
        }
    }
    impl Drop for Writer {
        /// A writer that stops without an outcome (a panic) leaves its drain disconnected.
        fn drop(&mut self) {
            update(&self.shared, |s| {
                s.outcome.get_or_insert("disconnected");
            });
        }
    }

    /// A closed run's disposition and assignment pin; clones share the disposition.
    #[derive(Clone)]
    pub(super) struct Drain(Arc<Shared>, String);
    impl Drain {
        /// The writer's outcome if it arrives by `end` (at most `DRAIN` away), else
        /// `timeout`, which withdraws a published proof. The first answer sticks.
        pub(super) fn wait(&self, end: Instant) -> &'static str {
            let end = end.min(Instant::now() + DRAIN);
            let mut s = lock(&self.0);
            loop {
                let now = Instant::now();
                if let Some(verdict) = s.verdict {
                    return verdict;
                } else if now >= end {
                    s.verdict = Some("timeout");
                    if let Some(proof) = s.proof.take() {
                        withdraw(&proof);
                    }
                } else if let Some(outcome) = s.outcome {
                    s.verdict = Some(outcome);
                } else {
                    s = unpoison(self.0.1.wait_timeout(s, end - now)).0;
                }
            }
        }
    }

    /// Adds the measurement disposition to a successful reply.
    pub(super) fn attach_completion(
        result: &mut crate::Result<crate::authority::Output>,
        drain: Option<Drain>,
        end: Instant,
    ) {
        if let (Some(drain), Ok((Value::Object(reply), _))) = (drain, result) {
            reply.insert("measurement_close".into(), drain.wait(end).into());
            reply.insert("measurement_assignment_sha256".into(), drain.1.into());
        }
    }

    /// The sha256 of this process's executable, read once.
    pub(super) fn image_digest() -> io::Result<&'static str> {
        static IMAGE: OnceLock<String> = OnceLock::new();
        if let Some(image) = IMAGE.get() {
            return Ok(image);
        }
        let image = digest(&fs::read("/proc/self/exe")?);
        Ok(IMAGE.get_or_init(|| image))
    }

    /// A surface session's sink and the proposals whose terminal it has counted.
    pub(super) struct Session {
        pub(super) sink: Sink,
        counted: HashSet<String>,
    }
    impl Session {
        pub(super) fn new(sink: Sink) -> Self {
            Self {
                sink,
                counted: HashSet::new(),
            }
        }
        /// Rows for the first terminal of an assigned proposal admitted at or after `start`.
        pub(super) fn terminal(&mut self, value: &Value, start: u64) {
            let (id, t) = (value["proposal_id"].as_str(), &value["terminal"]);
            let (Some(id), Some(admitted)) = (id, t["admitted_mono_ns"].as_u64()) else {
                return;
            };
            if admitted < start || !self.sink.ids.contains(id) || !self.counted.insert(id.into()) {
                return;
            }
            let corr = json!({"proposal_id":id});
            let stamp = |at: &str| t.pointer(at).and_then(Value::as_u64);
            for (name, end, from) in STAGES {
                let Some(at) = stamp(end) else {
                    continue;
                };
                let took = if name == "stage.dispatch"
                    && let Some(duration) = t["dispatch_ns"].as_u64()
                {
                    Some(duration)
                } else {
                    let Some(from_ns) = stamp(from) else {
                        continue;
                    };
                    match from.ends_with("_mono_ns") {
                        true => at.checked_sub(from_ns),
                        false => Some(from_ns),
                    }
                };
                if let Some(took) = took {
                    let span = json!({"kind":"span","name":name,"dur_ns":took,"corr":corr});
                    self.sink.push(at, span, None);
                }
            }
            let mut row = gauge("action.terminal", "terminals", 1);
            row["corr"] = corr;
            self.sink.push(mono_ns(), row, None);
        }
    }

    #[cfg(test)]
    ipc_event_tests!();
}
