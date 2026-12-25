use crate::{
    Fault, OsCause, Result,
    atspi::ProgramAccess,
    authority::{
        authority_live, child_deadline, deadline_display_lock, open_cleanup_end,
        open_cleanup_grace, open_deadline, retry_poll, with_open_cleanup_grace,
    },
    budget::{Kind, RequestBudget},
    cdp::{BACKGROUND_TIMERS, ProfilePort},
    frame::digest,
    profile::{self, Candidate, Persistent},
    require, token,
    x11::{self, Witness, X},
};
use nix::libc;
use nix::sys::socket::{getsockopt, sockopt::PeerCredentials};
use rustix::event::{PollFd, PollFlags, poll};
use rustix::process::{
    Pid, PidfdFlags, Signal, WaitId, WaitIdOptions, WaitIdStatus, WaitOptions, getpgid, getpgrp,
    getuid, kill_process_group, pidfd_open, pidfd_send_signal, test_kill_process,
    test_kill_process_group, waitid, waitpgid,
};
use rustix::{fs as fd, io::Errno};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::os::unix::fs::{FileExt, FileTypeExt, OpenOptionsExt};
use std::os::unix::{fs::MetadataExt, process::CommandExt};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::{ffi::OsStrExt, net::UnixStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, TryLockError, mpsc},
    thread,
    time::{Duration, Instant},
};
use x11rb::{
    connection::Connection,
    protocol::{Event, xproto::*, xtest},
};

const SYSTEM_BIN: &str = "/usr/bin";
const DEPENDENCY_SCHEMA: &str = "standpoint.effective-dependencies/v1";
/// How long a browser may take to show its window. A program has the whole time of its opening.
const WINDOW_TIMEOUT: Duration = Duration::from_secs(25);

struct BrowserWindowEvents {
    x: X,
    root: Window,
    properties: [Atom; 4],
}

impl BrowserWindowEvents {
    fn arm(x: X) -> Result<Self> {
        let root = x11::root(&x);
        let net_name = x.intern_atom(false, b"_NET_WM_NAME")?.reply()?.atom;
        let role = x.intern_atom(false, b"WM_WINDOW_ROLE")?.reply()?.atom;
        x.change_window_attributes(
            root,
            &ChangeWindowAttributesAux::new().event_mask(EventMask::SUBSTRUCTURE_NOTIFY),
        )?
        .check()?;
        Ok(Self {
            x,
            root,
            properties: [
                AtomEnum::WM_NAME.into(),
                AtomEnum::WM_CLASS.into(),
                net_name,
                role,
            ],
        })
    }

    fn watch(self, group: Pid, until: Instant) -> io::Result<BrowserWindowWake> {
        let Self {
            x,
            root,
            properties,
        } = self;
        let x = Arc::new(x);
        let observer = Arc::clone(&x);
        let (send, ready) = mpsc::sync_channel(1);
        let worker = thread::Builder::new().spawn(move || {
            let x = &*observer;
            x11::deadline(until);
            let owned = |window| {
                x11::client_pid(x, window)
                    .is_ok_and(|pid| pid.is_some_and(|pid| member(pid, group)))
            };
            while Instant::now() < until && !x11::disconnected(x) {
                let Ok(event) = x.wait_for_event() else {
                    break;
                };
                let window = match event {
                    Event::CreateNotify(e)
                        if e.response_type == CREATE_NOTIFY_EVENT
                            && e.parent == root
                            && !e.override_redirect
                            && owned(e.window) =>
                    {
                        // Chrome can set the role or title after mapping.
                        if let Ok(cookie) = x.change_window_attributes(
                            e.window,
                            &ChangeWindowAttributesAux::new()
                                .event_mask(EventMask::PROPERTY_CHANGE),
                        ) {
                            let _ = cookie.check();
                        }
                        continue;
                    }
                    Event::MapNotify(e)
                        if e.response_type == MAP_NOTIFY_EVENT
                            && e.event == root
                            && !e.override_redirect =>
                    {
                        e.window
                    }
                    Event::PropertyNotify(e)
                        if e.response_type == PROPERTY_NOTIFY_EVENT
                            && e.state == Property::NEW_VALUE
                            && properties.contains(&e.atom) =>
                    {
                        e.window
                    }
                    _ => continue,
                };
                if owned(window) {
                    let _ = send.try_send(());
                }
            }
        })?;
        Ok(BrowserWindowWake {
            x,
            ready,
            worker: Some(worker),
        })
    }
}

struct BrowserWindowWake {
    x: Arc<X>,
    ready: mpsc::Receiver<()>,
    worker: Option<thread::JoinHandle<()>>,
}

impl BrowserWindowWake {
    fn wait(&self, until: Instant) {
        let now = Instant::now();
        let until = until.min(child_deadline(4.0, until.saturating_duration_since(now)));
        let tick = until.min(now + Duration::from_millis(25));
        crate::authority::timed("poll_wait", || {
            // Events are hints: keep the bounded retry for marker changes and early events.
            if self
                .ready
                .recv_timeout(tick.saturating_duration_since(Instant::now()))
                == Err(mpsc::RecvTimeoutError::Disconnected)
            {
                thread::sleep(tick.saturating_duration_since(Instant::now()));
            }
        });
    }
}

impl Drop for BrowserWindowWake {
    fn drop(&mut self) {
        x11::disconnect(&self.x);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

struct ProfileStartup {
    deadline: Instant,
    seed_home: Option<PathBuf>,
}

impl ProfileStartup {
    fn current(kind: Kind) -> Self {
        Self {
            deadline: startup_deadline(kind),
            seed_home: std::env::var_os("HOME").map(PathBuf::from),
        }
    }
}

fn startup_deadline(kind: Kind) -> Instant {
    open_deadline().unwrap_or_else(|| RequestBudget::current(kind).operation_deadline())
}

pub(crate) fn startup_span(seconds: f64) -> Duration {
    Duration::from_secs_f64(seconds * crate::budget::Calibration::process().scale())
}

/// Refuse with `reason` unless `end` is still ahead.
fn in_time(end: Instant, reason: &str) -> Result<()> {
    require(Instant::now() < end, reason)
}

fn refusal_detail(code: &str, detail: impl Into<String>) -> Fault {
    Fault {
        detail: detail.into(),
        ..Fault::refuse(code)
    }
}

pub(crate) fn startup_io(error: impl Into<io::Error>) -> Fault {
    error.into().into()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileIdentity {
    pub(crate) path: PathBuf,
    dev: u64,
    ino: u64,
    bytes: u64,
    ctime: (i64, i64),
    #[serde(default, skip_serializing_if = "Option::is_none")]
    program: Option<Box<ProgramFile>>,
}

/// How the file of a program was named, what it contains and what runs it. It decides nothing:
/// it shows afterwards what was started.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProgramFile {
    entry: PathBuf,
    /// Only small readable scripts have a content digest.
    sha256: Option<String>,
    interpreter: Option<FileIdentity>,
}

fn system_io(error: io::Error, reason: &str) -> Fault {
    use io::ErrorKind::*;
    match error.kind() {
        NotFound | NotADirectory | PermissionDenied => Fault::refuse(reason),
        _ => error.into(),
    }
}

/// `Ok(None)` for a missing entry.
fn existing<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        result => result.map(Some),
    }
}

fn access(path: impl AsRef<Path>, mode: fd::Access) -> rustix::io::Result<()> {
    fd::accessat(fd::CWD, path.as_ref(), mode, fd::AtFlags::EACCESS)
}

/// Replace a refusal (rc 2) and pass any other fault through.
fn on_refusal(refusal: impl Fn() -> Fault) -> impl Fn(Fault) -> Fault {
    move |e| if e.rc == 2 { refusal() } else { e }
}

impl FileIdentity {
    fn new(path: PathBuf, m: &fs::Metadata) -> Self {
        Self {
            path,
            dev: m.dev(),
            ino: m.ino(),
            bytes: m.len(),
            ctime: (m.ctime(), m.ctime_nsec()),
            program: None,
        }
    }

    fn trusted(m: &fs::Metadata, system_owner: u32) -> bool {
        m.uid() == system_owner && m.mode() & 0o022 == 0
    }

    fn check_trust(ok: bool, path: &Path, m: &fs::Metadata, reason: &str) -> Result<()> {
        if !ok && reason == "wrong_owner_or_mode" {
            return Err(refusal_detail(
                reason,
                format!(
                    "{reason}: {} uid={} mode={:04o}",
                    path.display(),
                    m.uid(),
                    m.mode() & 0o7777
                ),
            ));
        }
        require(ok, reason)
    }

    pub(crate) fn open(path: &Path, root: &Path, reason: &str) -> Result<(FileIdentity, fs::File)> {
        let real = path.canonicalize().map_err(|e| system_io(e, reason))?;
        require(real.starts_with(root), reason)?;
        // A private user namespace may show the system owner as an overflow UID.
        let system_owner = fs::metadata("/usr")?.uid();
        let namespace_root = fs::symlink_metadata("/")?;
        Self::check_trust(
            namespace_root.is_dir() && namespace_root.mode() & 0o022 == 0,
            Path::new("/"),
            &namespace_root,
            reason,
        )?;
        let root_owner = namespace_root.uid();
        for dir in real
            .ancestors()
            .skip(1)
            .take_while(|p| p.parent().is_some())
        {
            let m = fs::symlink_metadata(dir).map_err(|e| system_io(e, reason))?;
            // A private mount layout can add ancestors above the system-owned root.
            let trusted = Self::trusted(&m, system_owner)
                || (!dir.starts_with(root) && Self::trusted(&m, root_owner));
            Self::check_trust(m.is_dir() && trusted, dir, &m, reason)?;
        }
        let file = fd::openat2(
            fd::CWD,
            &real,
            fd::OFlags::RDONLY | fd::OFlags::NONBLOCK | fd::OFlags::CLOEXEC,
            fd::Mode::empty(),
            fd::ResolveFlags::NO_SYMLINKS,
        )
        .map(fs::File::from)
        .map_err(|e| match e {
            Errno::LOOP => Fault::refuse(reason),
            _ => system_io(e.into(), reason),
        })?;
        let m = file.metadata()?;
        Self::check_trust(
            m.is_file() && Self::trusted(&m, system_owner),
            &real,
            &m,
            reason,
        )?;
        Ok((Self::new(real, &m), file))
    }

    pub(crate) fn unchanged(&self, reason: &str) -> Result<()> {
        let m = fs::symlink_metadata(&self.path).map_err(|e| system_io(e, reason))?;
        require(m.is_file() && self.matches(&m), reason)
    }

    pub(crate) fn executable(&self, reason: &str) -> Result<()> {
        access(&self.path, fd::Access::EXEC_OK).map_err(|e| system_io(e.into(), reason))
    }

    fn matches(&self, m: &fs::Metadata) -> bool {
        self.inode() == (m.dev(), m.ino())
            && self.bytes == m.len()
            && self.ctime == (m.ctime(), m.ctime_nsec())
    }

    pub(crate) fn inode(&self) -> (u64, u64) {
        (self.dev, self.ino)
    }

    pub(crate) fn witness(&self, pid: u32, start: u64, reason: &str) -> Result<()> {
        require(
            x11::start(pid).ok() == Some(start)
                && fs::metadata(format!("/proc/{pid}/exe")).is_ok_and(|m| self.matches(&m))
                && x11::start(pid).ok() == Some(start),
            reason,
        )
    }

    fn witnessed(&self, pid: u32, start: u64, reason: &str) -> Result<Value> {
        self.witness(pid, start, reason)?;
        Ok(json!({"status":"witnessed","image":self,"pid":pid,"start_time":start}))
    }
}

pub(crate) struct Executable {
    pub(crate) image: FileIdentity,
    file: fs::File,
}

impl Executable {
    pub(crate) fn system(name: &str, reason: &str) -> Result<Self> {
        Self::pinned(SYSTEM_BIN, name, reason)
    }

    fn pinned(root: &str, name: &str, reason: &str) -> Result<Self> {
        let path = Path::new(root).join(name);
        let binary = Self::open(&path, Path::new(root), reason)?;
        require(binary.image.path == path, reason)?;
        Ok(binary)
    }

    pub(crate) fn open(path: &Path, root: &Path, reason: &str) -> Result<Self> {
        let (image, file) = FileIdentity::open(path, root, reason)?;
        Self::from_file(image, file, reason)
    }

    fn from_file(image: FileIdentity, mut file: fs::File, reason: &str) -> Result<Self> {
        crate::native::check_elf(&mut file, true).map_err(on_refusal(|| Fault::refuse(reason)))?;
        image.executable(reason)?;
        image.unchanged(reason)?;
        Ok(Self { image, file })
    }

    pub(crate) fn command(&self) -> Command {
        // Keep this file open through spawn: the kernel execs this exact image.
        let mut command = Command::new(format!("/proc/self/fd/{}", self.file.as_raw_fd()));
        command.arg0(&self.image.path);
        command
    }
}

pub(crate) fn editor() -> Result<Executable> {
    Executable::system("gedit", "editor_unavailable")
}

const NOT_FOUND: &str = "program_not_found";
const NOT_EXECUTABLE: &str = "program_not_executable";
const REPLACED: &str = "executable_replaced";

/// The folders of a normal login. A service or a desktop client can lack some in its `PATH`.
const LOGIN_PATH: &str = "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin:\
    /usr/games:/usr/local/games:/snap/bin";

/// Where a person finds a program by its name, in the order in which their shell looks.
fn program_folders() -> Vec<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut folders = vec![];
    for folder in std::env::split_paths(&path)
        .chain(std::env::split_paths(LOGIN_PATH))
        .chain(
            home.iter()
                .flat_map(|home| [".local/bin", "bin"].map(|name| home.join(name))),
        )
    {
        if folder.is_absolute() && !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    folders
}

fn startable(path: &Path) -> bool {
    path.is_file() && access(path, fd::Access::EXEC_OK).is_ok()
}

/// A file that a person can start, held open from the check to the start.
struct ProgramExecutable {
    image: FileIdentity,
    file: fs::File,
    /// The kernel starts this very file. A script or a foreign image is opened again by its
    /// interpreter, so that it starts by its path.
    native: bool,
    /// Without an interpreter line and without binary data, a shell runs it.
    text: bool,
}

impl ProgramExecutable {
    fn open(entry: &Path) -> Result<Self> {
        let path = entry.canonicalize().map_err(|e| system_io(e, NOT_FOUND))?;
        let file = fs::File::from(
            fd::open(
                &path,
                fd::OFlags::PATH | fd::OFlags::CLOEXEC,
                fd::Mode::empty(),
            )
            .map_err(|e| system_io(e.into(), NOT_FOUND))?,
        );
        let m = file.metadata()?;
        require(m.is_file(), NOT_EXECUTABLE)?;
        let mut image = FileIdentity::new(path, &m);
        image.executable(NOT_EXECUTABLE)?;
        // Execution needs no right to read.
        let mut content = fs::OpenOptions::new()
            .read(true)
            .custom_flags(fd::OFlags::NONBLOCK.bits() as i32)
            .open(format!("/proc/self/fd/{}", file.as_raw_fd()))
            .ok();
        let mut header = [0; 256];
        let count = match &content {
            Some(content) => content.read_at(&mut header, 0)?,
            None => 0,
        };
        let header = &header[..count];
        let interpreter = header.strip_prefix(b"#!").and_then(|line| {
            let line = line.split(|&b| b == b'\n').next()?;
            let path = line
                .split(|&b| b == b' ' || b == b'\t')
                .find(|word| !word.is_empty())?;
            let real = Path::new(std::ffi::OsStr::from_bytes(path))
                .canonicalize()
                .ok()?;
            let m = fs::metadata(&real).ok()?;
            Some(FileIdentity::new(real, &m))
        });
        let native = content
            .as_mut()
            .is_none_or(|content| crate::native::check_elf(content, true).is_ok());
        let shebang = header.starts_with(b"#!");
        let text = !native && !shebang && !header.iter().any(|b| matches!(b, 0 | 0x7f));
        let sha256 = match &content {
            Some(content) if (shebang || text) && m.len() <= 64 * 1024 => {
                let mut bytes = vec![0; m.len() as usize];
                content
                    .read_exact_at(&mut bytes, 0)
                    .map_err(|e| system_io(e, REPLACED))?;
                Some(digest(&bytes))
            }
            _ => None,
        };
        image.program = Some(Box::new(ProgramFile {
            entry: entry.to_owned(),
            sha256,
            interpreter,
        }));
        Ok(Self {
            native,
            text,
            image,
            file,
        })
    }

    fn entry(&self) -> &Path {
        &self.image.program.as_ref().unwrap().entry
    }

    fn command(&self) -> Command {
        if !self.native {
            return Command::new(self.entry());
        }
        // Keep this file open through spawn: the kernel execs this exact image.
        let mut command = Command::new(format!("/proc/self/fd/{}", self.file.as_raw_fd()));
        command.arg0(self.entry());
        command
    }

    /// Where the program finds others by name: where the person does, as at a login, and beside
    /// its own file.
    fn search_path(&self, person: Option<&String>) -> Result<OsString> {
        let mut folders: Vec<_> = person
            .map(std::env::split_paths)
            .into_iter()
            .flatten()
            .collect();
        folders.extend(std::env::split_paths(LOGIN_PATH));
        folders.extend(self.entry().parent().map(Path::to_owned));
        let mut seen = BTreeSet::new();
        folders.retain(|folder| seen.insert(folder.clone()));
        std::env::join_paths(folders).map_err(|_| Fault::refuse("invalid_arguments"))
    }

    /// The kernel's own reason for not starting the file.
    fn refused(&self, error: Fault) -> Fault {
        let cause = serde_json::from_str::<OsCause>(&error.detail).ok();
        let Some(errno) = cause.and_then(|cause| cause.errno) else {
            return error;
        };
        let reason = io::Error::from_raw_os_error(errno);
        let missing = errno == Errno::NOENT.raw_os_error();
        refusal_detail(
            if missing && !self.entry().exists() {
                REPLACED
            } else {
                NOT_EXECUTABLE
            },
            if missing {
                "its interpreter is missing".into()
            } else {
                reason.to_string()
            },
        )
    }

    /// Whether the name still leads to the file that was checked, with the same interpreter.
    fn check(&self) -> Result<()> {
        let real = self
            .entry()
            .canonicalize()
            .map_err(|e| system_io(e, REPLACED))?;
        require(
            real == self.image.path && self.image.matches(&self.file.metadata()?),
            REPLACED,
        )?;
        let interpreter = self.image.program.as_ref().unwrap().interpreter.as_ref();
        interpreter.map_or(Ok(()), |file| file.unchanged(REPLACED))
    }
}

fn program_name(name: &str) -> bool {
    !matches!(name, "" | "." | "..") && !name.contains(|c: char| c == '/' || c.is_control())
}

fn argv_bytes_valid(argv: &[String]) -> bool {
    argv.len() <= 128
        && argv.iter().map(|a| a.len() + 1).sum::<usize>() <= 8192
        && !argv.iter().any(|a| a.contains('\0'))
}

fn program_argv(argv: &[String]) -> Result<&str> {
    let exe = argv
        .first()
        .ok_or_else(|| Fault::refuse("invalid_arguments"))?;
    require(
        argv_bytes_valid(argv) && (program_name(exe) || Path::new(exe).is_absolute()),
        "invalid_arguments",
    )?;
    Ok(exe)
}

/// The file that a path names, or the first one in `folders` that a name starts.
fn program_entry(exe: &str, folders: &[PathBuf]) -> Result<PathBuf> {
    let path = Path::new(exe);
    if path.is_absolute() {
        return Ok(path.to_owned());
    }
    let entries: Vec<_> = folders.iter().map(|folder| folder.join(path)).collect();
    if let Some(entry) = entries.iter().find(|entry| startable(entry)) {
        return Ok(entry.clone());
    }
    let present = entries.iter().any(|entry| entry.is_file());
    Err(Fault::refuse(if present {
        NOT_EXECUTABLE
    } else {
        NOT_FOUND
    }))
}

/// Inspect the file that `argv` starts without starting a process.
pub fn resolve_program(argv: &[String]) -> Result<FileIdentity> {
    let entry = program_entry(program_argv(argv)?, &program_folders())?;
    Ok(ProgramExecutable::open(&entry)?.image)
}

/// Open the file that the caller resolved. The caller can have another `PATH`, so that the
/// recorded entry decides, and the name only has to agree with it.
fn pin_program(argv: &[String], expected: &FileIdentity) -> Result<ProgramExecutable> {
    let exe = Path::new(program_argv(argv)?);
    let entry = expected
        .program
        .as_ref()
        .map(|program| program.entry.as_path())
        .filter(|entry| {
            exe == *entry || entry.is_absolute() && entry.file_name() == Some(exe.as_os_str())
        })
        .ok_or_else(|| Fault::refuse(REPLACED))?;
    let binary = ProgramExecutable::open(entry).map_err(on_refusal(|| Fault::refuse(REPLACED)))?;
    require(binary.image == *expected, REPLACED)?;
    Ok(binary)
}

/// The names of everything that a person can start by its name.
pub fn installed_program_names() -> Result<Vec<String>> {
    let mut names = BTreeSet::new();
    for folder in program_folders() {
        // A folder of the search path can be missing or closed to this account.
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            if let Ok(name) = entry.file_name().into_string()
                && program_name(&name)
                && startable(&entry.path())
            {
                names.insert(name);
            }
        }
    }
    Ok(names.into_iter().collect())
}

pub(crate) fn dependency_result(result: Result<Value>) -> Value {
    match result {
        Ok(row) => row,
        Err(e) => json!({"status":"unavailable","reason":e.code}),
    }
}

fn launch_dependencies() -> Value {
    json!({"schema":DEPENDENCY_SCHEMA,"ocr":crate::vision::ocr_dependency()})
}

/// Inspect installed graphical dependencies without opening or enumerating browser profiles.
pub fn effective_dependencies() -> Value {
    let mut report = launch_dependencies();
    let executable = |result: Result<Executable>| {
        dependency_result(result.map(|e| json!({"status":"resolved","image":e.image})))
    };
    report["xvfb"] = executable(Executable::system("Xvfb", "xvfb_unavailable"));
    report["session_bus"] = executable(Executable::system("dbus-daemon", "bus_unavailable"));
    report["editor"] = executable(editor());
    report["chrome"] = profile::chrome_dependency();
    report
}

fn present(path: &Path) -> std::io::Result<bool> {
    Ok(profile::optional_meta(path)?.is_some())
}

fn pin_path(path: &Path) -> Result<fs::File> {
    Ok(fd::open(
        path,
        fd::OFlags::PATH | fd::OFlags::NOFOLLOW | fd::OFlags::CLOEXEC,
        fd::Mode::empty(),
    )
    .map(fs::File::from)?)
}

fn probe_display_socket(path: &Path) -> rustix::io::Result<UnixStream> {
    use rustix::net::{self, AddressFamily, SocketAddrUnix, SocketFlags, SocketType};
    let fd = net::socket_with(
        AddressFamily::UNIX,
        SocketType::STREAM,
        SocketFlags::NONBLOCK | SocketFlags::CLOEXEC,
        None,
    )?;
    net::connect(&fd, &SocketAddrUnix::new(path)?)?;
    Ok(UnixStream::from(fd))
}

// Readiness only wakes; the caller still proves exit, reap or absence.
fn wait_for_exit_wake(handles: &[OwnedFd], until: Instant, fallback: Duration) {
    let mut fds: Vec<_> = handles
        .iter()
        .map(|fd| PollFd::new(fd, PollFlags::IN))
        .collect();
    while !fds.is_empty() {
        let remaining = until.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return;
        }
        let Ok(timeout) = remaining.try_into() else {
            break;
        };
        match poll(&mut fds, Some(&timeout)) {
            Ok(0) => return,
            Ok(_) if fds.iter().any(|fd| fd.revents().contains(PollFlags::IN)) => return,
            Err(Errno::INTR) => continue,
            _ => break,
        }
    }
    thread::sleep(fallback.min(until.saturating_duration_since(Instant::now())));
}

fn recorded_pidfd(pid: Pid, birth: u64) -> Option<OwnedFd> {
    let handle = pidfd_open(pid, PidfdFlags::empty()).ok()?;
    (x11::start(pid.as_raw_pid() as u32).ok() == Some(birth)).then_some(handle)
}

fn open_cleanup_deadline(until: Instant) -> Instant {
    // Only the rollback scope receives the separate teardown allowance.
    open_cleanup_end()
        .or_else(open_deadline)
        .map_or(until, |end| until.min(end))
}

fn reap_profile_crashpad(root: &Path) -> Result<()> {
    let mut database = OsString::from("--database=");
    database.push(root.join("Crash Reports"));
    let until = open_cleanup_deadline(Instant::now() + Duration::from_secs(2));
    // Crashpad detaches from Chrome's group and the resident adopts it.
    for pid in host_children()? {
        let proc = PathBuf::from(format!("/proc/{pid}"));
        if existing(fs::read_to_string(proc.join("comm")))?
            .is_none_or(|c| c.trim() != "chrome_crashpad")
        {
            continue;
        }
        let birth = match x11::start(pid.as_raw_pid() as u32) {
            Ok(birth) => birth,
            Err(e) if e.code == "stale_process" => continue,
            Err(e) => return Err(e),
        };
        let handle = match pidfd_open(pid, PidfdFlags::empty()) {
            Ok(handle) => handle,
            Err(Errno::SRCH) => continue,
            Err(e) => return Err(e.into()),
        };
        let Some(args) = existing(fs::read(proc.join("cmdline")))? else {
            continue;
        };
        // An empty command line is an exited helper; another clone's live helper stays.
        if !args.is_empty() && !args.split(|&b| b == 0).any(|a| a == database.as_bytes()) {
            continue;
        }
        match x11::start(pid.as_raw_pid() as u32) {
            Ok(current) if current == birth => (),
            Ok(_) => continue,
            Err(e) if e.code == "stale_process" => continue,
            Err(e) => return Err(e),
        }
        loop {
            match waitid(
                WaitId::PidFd(handle.as_fd()),
                WaitIdOptions::EXITED | WaitIdOptions::NOHANG,
            ) {
                Ok(Some(_)) | Err(Errno::CHILD | Errno::SRCH) => break,
                Ok(None) if Instant::now() < until => {
                    wait_for_exit_wake(
                        std::slice::from_ref(&handle),
                        until,
                        Duration::from_millis(5),
                    );
                }
                Ok(None) => return Err(Fault::cleanup("profile crash handler still running")),
                Err(e) => return Err(e.into()),
            }
        }
    }
    Ok(())
}

/// Every host thread's children; the host is a subreaper of detached descendants.
fn host_children() -> Result<Vec<Pid>> {
    process_children(Path::new("/proc/self"))
}

fn process_children(proc: &Path) -> Result<Vec<Pid>> {
    let mut pids = vec![];
    for task in fs::read_dir(proc.join("task"))? {
        let Some(children) = existing(fs::read_to_string(task?.path().join("children")))? else {
            continue;
        };
        let parsed = children
            .split_whitespace()
            .map(|raw| raw.parse::<i32>().ok());
        pids.extend(
            parsed
                .flatten()
                .filter(|&p| p > 1)
                .filter_map(Pid::from_raw),
        );
    }
    Ok(pids)
}
// A managed client has WM_STATE; a bare client is a root child. Stopping at clients
// keeps toolkit children from posing as top-levels.
pub(crate) fn profile_clients(x: &X, pid: u32, birth: u64) -> Result<Vec<Witness>> {
    let role = x.intern_atom(true, b"WM_WINDOW_ROLE")?.reply()?.atom;
    let mut result = vec![];
    clients(x, false, |id, _| match x11::witness(x, id, pid, birth) {
        Ok(w) => {
            // Confirm a browser toplevel; under a reparenting WM, WM_STATE marks the client.
            let browser = role != 0
                && x11::sibling_reply(
                    id,
                    x.get_property(false, id, role, AtomEnum::STRING, 0, 32)?
                        .reply(),
                )?
                .is_some_and(|v| v.bytes_after == 0 && v.value == b"browser");
            if browser {
                result.push(w);
            }
            Ok(true)
        }
        Err(e) if racing(&e) => Ok(false),
        Err(e) => Err(e),
    })?;
    Ok(result)
}

fn racing(e: &Fault) -> bool {
    matches!(
        e.code.as_str(),
        "target_mismatch" | "stale_target" | "window_not_viewable"
    )
}

fn focus_program_window(x: &X, xid: u32, fresh: bool) -> Result<()> {
    // On the first open, make the chosen window receive both the keyboard and
    // clicks in the part of its picture that overlaps another owned window.
    let focus = x.get_input_focus()?.reply()?.focus;
    if fresh && (focus <= 1 || focus == x11::root(x)) {
        x11::give_keyboard(x, xid)?;
    }
    Ok(())
}

fn ready_window(x: &X, main: &Witness, fresh: bool) -> Result<(Witness, String)> {
    // Ownership, viewability and focus hold on one live window; geometry and class may change.
    let owner = (main.pid, main.start_time, main.executable.clone());
    let ready = x11::drawable(x, main.xid, owner, false, true)?;
    focus_program_window(x, ready.xid, fresh)?;
    let title = x11::title(x, ready.xid)?;
    Ok((ready, title))
}

/// Whether a window calls itself the splash of a program that still starts.
fn splash(x: &X, id: Window) -> Result<bool> {
    let [kind, splash] = [&b"_NET_WM_WINDOW_TYPE"[..], b"_NET_WM_WINDOW_TYPE_SPLASH"]
        .map(|name| x.intern_atom(true, name));
    let (kind, splash) = (kind?.reply()?.atom, splash?.reply()?.atom);
    let kinds = x
        .get_property(false, id, kind, AtomEnum::ATOM, 0, 16)?
        .reply()?;
    Ok(splash != 0
        && kinds
            .value32()
            .is_some_and(|mut kinds| kinds.any(|kind| kind == splash)))
}

fn lost_candidate(error: Fault) -> Fault {
    if racing(&error) || matches!(error.code.as_str(), "stale_process") {
        Fault::refuse("window_unproved")
    } else {
        error
    }
}

/// One selected window inside its readiness attempt.
pub(crate) struct Opening {
    pub(crate) drawable: Witness,
    pub(crate) title: String,
}

/// What an attempt binds: the display, the app group and its first process.
pub(crate) struct OpeningSeat<'a> {
    pub(crate) x: &'a X,
    pub(crate) display: &'a Display,
    pub(crate) group: Pid,
    pub(crate) process: (u32, u64),
}

/// Bind one attempt. The callee takes display custody, grabs the server once, runs `ready`
/// and enrolls its watches before it releases either.
pub(crate) type Enroll<'a> =
    &'a mut dyn FnMut(&OpeningSeat<'_>, &mut dyn FnMut() -> Result<Opening>) -> Result<Opening>;

/// The stage and rule that refused the last Program candidate.
type CandidateRule = (&'static str, &'static str);
const CANDIDATE_LOST: CandidateRule = ("readiness", "candidate_lost");
const NO_WINDOW: CandidateRule = ("discovery", "no_candidate");
const FOREIGN_WINDOW: CandidateRule = ("discovery", "outside_group_or_no_owner");

#[derive(Default)]
struct OpenTrace {
    /// The launched application's child, once it exists.
    application: Option<usize>,
    candidate: Option<CandidateRule>,
}

impl OpenTrace {
    /// Add the candidate diagnostic to an ordinary refusal or to one cut off by its deadline.
    fn attach(&self, mut error: Fault) -> Fault {
        let expired = crate::authority::open_deadline().is_some_and(|end| Instant::now() >= end);
        if let Some((stage, reason)) = self.candidate
            && error.rc != 3
            && (expired
                || matches!(
                    error.code.as_str(),
                    "window_unproved" | "ambiguous_window" | "deadline"
                ))
            && let Ok(mut detail) = serde_json::from_str::<Value>(&error.detail)
            && detail.is_object()
        {
            detail["candidate_stage"] = json!(stage);
            detail["candidate_reason"] = json!(reason);
            error.detail = detail.to_string();
        }
        error
    }
}

/// Walk candidate clients; a client `claim` recognises has its subtree skipped.
fn clients(x: &X, program: bool, mut claim: impl FnMut(u32, bool) -> Result<bool>) -> Result<()> {
    let root = x11::root(x);
    let state = x.intern_atom(true, b"WM_STATE")?.reply()?.atom;
    let mut todo: Vec<_> = x
        .query_tree(root)?
        .reply()?
        .children
        .into_iter()
        .map(|id| (id, true))
        .collect();
    let list = x.intern_atom(true, b"_NET_CLIENT_LIST")?.reply()?.atom;
    let mut listed = BTreeSet::new();
    if list != 0 {
        let v = x
            .get_property(false, root, list, AtomEnum::WINDOW, 0, 4096)?
            .reply()?;
        if v.type_ != 0 {
            require(
                v.type_ == u32::from(AtomEnum::WINDOW) && v.format == 32 && v.bytes_after == 0,
                "invalid_client_list",
            )?;
            listed.extend(
                v.value32()
                    .ok_or_else(|| Fault::refuse("invalid_client_list"))?,
            );
        }
    }
    let mut visited = 0;
    while let Some((id, direct)) = todo.pop() {
        visited += 1;
        require(visited + todo.len() <= 4096, "window_limit")?;
        let Some(a) = x11::sibling_reply(id, x.get_window_attributes(id)?.reply())? else {
            continue;
        };
        if a.class != WindowClass::INPUT_OUTPUT {
            continue;
        }
        let managed = if state != 0 {
            let Some(v) =
                x11::sibling_reply(id, x.get_property(false, id, state, state, 0, 2)?.reply())?
            else {
                continue;
            };
            v.type_ == state && v.format == 32 && v.value_len == 2 && v.bytes_after == 0
        } else {
            false
        };
        if (!a.override_redirect || program && direct)
            && (direct || managed || listed.contains(&id))
            && claim(id, a.override_redirect)?
        {
            continue;
        }
        if !managed
            && a.map_state == MapState::VIEWABLE
            && let Some(tree) = x11::sibling_reply(id, x.query_tree(id)?.reply())?
        {
            require(
                visited + todo.len() + tree.children.len() <= 4096,
                "window_limit",
            )?;
            todo.extend(tree.children.into_iter().map(|id| (id, false)));
        }
    }
    Ok(())
}

/// A separate reader of the private root, and the process that ends last in its session. Looking
/// there must never refresh an input grant or consume events on the agent's connection.
pub(crate) struct KeptScreen(X, (u32, u64));

impl KeptScreen {
    pub(crate) fn new(opened: &Value) -> Result<Self> {
        let display = x11::display_number(opened["display"].as_str().unwrap_or_default())?;
        let auth = Path::new(opened["xauthority"].as_str().unwrap_or_default());
        let server = opened["xvfb_pid"].as_u64().map(|pid| pid as u32);
        let last = opened.get("app").unwrap_or(&opened["binding"]);
        let last = last["pid"].as_u64().zip(last["start_time"].as_u64());
        let (pid, birth) = last.ok_or_else(|| Fault::refuse("stale_process"))?;
        let x = x11::connect(display, &x11::cookie(auth, display)?, server)?;
        Ok(Self(x, (pid as u32, birth)))
    }

    /// Whether the program has ended. One without a window for a while can still open the next.
    pub(crate) fn over(&self) -> bool {
        let (pid, birth) = self.1;
        !x11::process_identity(pid).is_ok_and(|(since, _)| since == birth)
    }

    pub(crate) fn title(&self) -> Result<Option<String>> {
        let x = &self.0;
        for id in x
            .query_tree(x11::root(x))?
            .reply()?
            .children
            .into_iter()
            .rev()
        {
            let Some(a) = x11::sibling_reply(id, x.get_window_attributes(id)?.reply())? else {
                continue;
            };
            if a.class == WindowClass::INPUT_OUTPUT
                && a.map_state == MapState::VIEWABLE
                && !a.override_redirect
            {
                return Ok(Some(x11::title(x, id)?.chars().take(200).collect()));
            }
        }
        Ok(None)
    }
}

/// Standalone gedit: private keyfile settings, no session or system bus.
fn gedit(
    binary: &Executable,
    home: &Path,
    display: &str,
    auth: &Path,
    cwd: &Path,
) -> Result<Command> {
    let conf = home.join(".config/glib-2.0/settings");
    fs::create_dir_all(&conf)?;
    fs::write(
        conf.join("keyfile"),
        "[org/gnome/gedit/preferences/editor]\nensure-trailing-newline=false\n",
    )?;
    let mut editor = binary.command();
    private_env(&mut editor, home, display, auth)
        .current_dir(cwd)
        .env("GSETTINGS_BACKEND", "keyfile")
        .env("GTK_USE_PORTAL", "0")
        .env("NO_AT_BRIDGE", "1")
        .env("GIO_USE_VFS", "local")
        .env("DBUS_SESSION_BUS_ADDRESS", "disabled:")
        .args(["--standalone", "--wait"]);
    Ok(editor)
}

#[derive(Serialize)]
struct ClosePhase {
    elapsed_ns: u128,
    outcome: &'static str,
}

impl ClosePhase {
    fn finished(started: Instant, outcome: &'static str) -> Self {
        Self {
            elapsed_ns: started.elapsed().as_nanos(),
            outcome,
        }
    }

    fn waited(started: Instant, reached: bool, success: &'static str) -> Self {
        Self::finished(started, if reached { success } else { "expired" })
    }
}

#[derive(Default, Serialize)]
struct BrowserClosePhases {
    #[serde(skip_serializing_if = "Option::is_none")]
    window_notify: Option<ClosePhase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cdp_release: Option<ClosePhase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    profile_idle_after_notify: Option<ClosePhase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    profile_idle_after_owner_term: Option<ClosePhase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    group_term: Option<ClosePhase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    group_term_grace: Option<GroupTermGrace>,
    #[serde(skip_serializing_if = "Option::is_none")]
    group_reap: Option<ClosePhase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    profile_cleanup: Option<ClosePhase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    program_exit_after_notify: Option<ClosePhase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    escapee_term_grace: Option<GroupTermGrace>,
}

/// A Program's WM_DELETE_WINDOW allowance before its group drains.
const PROGRAM_NOTIFY_GRACE: Duration = Duration::from_secs(1);
const BROWSER_HELPER_TERM_GRACE: Duration = Duration::from_millis(100);
/// A persistent profile outlives the session, so its browser gets longer to write it.
const PERSISTENT_EXIT_GRACE: Duration = Duration::from_secs(5);
/// An instance escapee's TERM allowance before KILL.
const ESCAPEE_TERM_GRACE: Duration = Duration::from_secs(1);

/// comm is mutable: publish only a simple name.
fn simple_name(name: &str) -> Option<String> {
    (!name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b' ' | b'.' | b'-' | b'_')))
    .then(|| name.to_owned())
}

fn process_name(pid: impl std::fmt::Display) -> Option<String> {
    let comm = fs::read_to_string(format!("/proc/{pid}/comm")).ok()?;
    simple_name(comm.trim_end_matches('\n'))
}

/// The variable that names the instance of a program. A home and a display can have several.
const SESSION_MARK: &str = "STANDPOINT_SESSION";

/// Whether a host adoptee has this instance's own `mark` in its environment. Only a process
/// the instance started inherits it; an unreadable environment proves nothing.
fn instance_escapee(pid: i32, mark: &std::ffi::OsStr) -> bool {
    fs::read(format!("/proc/{pid}/environ"))
        .is_ok_and(|environ| environ.split(|&b| b == 0).any(|e| e == mark.as_bytes()))
}

#[derive(Serialize)]
struct GroupTermGrace {
    #[serde(flatten)]
    timing: ClosePhase,
    #[serde(skip_serializing_if = "Option::is_none")]
    survivors: Option<Vec<TermSurvivor>>,
    #[serde(skip)]
    escalated: bool,
}

#[derive(Serialize)]
struct TermSurvivor {
    pid: i32,
    class: &'static str,
    name: Option<String>,
}

fn wait_idle(profile: &Candidate, timeout: Duration) -> ClosePhase {
    let started = Instant::now();
    let end = open_cleanup_grace(started + timeout);
    while profile.native_idle().is_err() {
        let remaining = end.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return ClosePhase::waited(started, false, "idle");
        }
        // Chrome may still be shutting down when it removes its singleton files.
        thread::sleep(remaining.min(Duration::from_millis(25)));
    }
    ClosePhase::waited(started, true, "idle")
}

/// Send WM_DELETE_WINDOW to the sealed window while it still advertises the protocol.
fn delete_window(x: &X, w: &Witness, check: impl FnOnce(&Witness) -> Result<()>) -> Result<bool> {
    let stamp = server_time(x)?;
    // Reacquire the sealed XID under the grab so a replacement never gets the close.
    x11::grabbed(x, || {
        let now = match x11::witness(x, w.xid, w.pid, w.start_time) {
            Err(e) if e.code == "stale_target" => return Ok(false),
            result => result?,
        };
        // The subscription survives reparenting but not XID destruction or reuse.
        if !x
            .get_window_attributes(w.xid)?
            .reply()?
            .your_event_mask
            .contains(EventMask::STRUCTURE_NOTIFY)
        {
            return Ok(false);
        }
        require(
            now.executable == w.executable && now.class == w.class,
            "target_mismatch",
        )?;
        check(&now)?;
        let protocols = x.intern_atom(true, b"WM_PROTOCOLS")?.reply()?.atom;
        let delete = x.intern_atom(true, b"WM_DELETE_WINDOW")?.reply()?.atom;
        if protocols == 0
            || delete == 0
            || !x
                .get_property(false, w.xid, protocols, AtomEnum::ATOM, 0, 64)?
                .reply()?
                .value32()
                .is_some_and(|mut atoms| atoms.any(|a| a == delete))
        {
            return Ok(false);
        }
        let event = ClientMessageEvent::new(32, w.xid, protocols, [delete, stamp, 0, 0, 0]);
        x.send_event(false, w.xid, EventMask::NO_EVENT, event)?
            .check()?;
        Ok(true)
    })
}

fn server_time(x: &X) -> Result<u32> {
    use x11rb::wrapper::ConnectionExt as _;
    let id = x.generate_id().map_err(Fault::runtime)?;
    x.create_window(
        0,
        id,
        x11::root(x),
        0,
        0,
        1,
        1,
        0,
        WindowClass::INPUT_ONLY,
        0,
        &CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE),
    )?
    .check()?;
    let result = (|| {
        x.change_property8(
            PropMode::REPLACE,
            id,
            AtomEnum::WM_NAME,
            AtomEnum::STRING,
            b"time",
        )?
        .check()?;
        loop {
            if let Event::PropertyNotify(e) = x.wait_for_event().map_err(Fault::runtime)?
                && e.window == id
            {
                return Ok(e.time);
            }
        }
    })();
    x.destroy_window(id)?.check()?;
    result
}

/// Field `n` after the command name of `/proc/<pid>/stat`.
fn stat_field<T: std::str::FromStr>(pid: impl std::fmt::Display, n: usize) -> Option<T> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    stat.rsplit_once(')')?
        .1
        .split_whitespace()
        .nth(n)?
        .parse()
        .ok()
}

// A process group led outside this PID namespace can be reported as zero.
fn in_profile_group(pid: Pid, group: Pid) -> bool {
    group.as_raw_pid() > 1 && stat_field(pid.as_raw_pid(), 2) == Some(group.as_raw_pid())
}

fn owned_profile_process(pid: u32, pgid: Pid) -> Result<Pid> {
    let owner = Pid::from_raw(i32::try_from(pid).map_err(Fault::runtime)?)
        .ok_or_else(|| Fault::refuse("invalid_child_group"))?;
    require(in_profile_group(owner, pgid), "singleton_forward")?;
    Ok(owner)
}

struct Group {
    child: Child,
    pgid: Pid,
    since: Option<u64>,
    reaped: bool,
    launch_stderr: Option<LaunchStderr>,
    /// The program below a first process, which leads the group in its place.
    main: Option<Pid>,
}

const STDERR_TAIL_BYTES: usize = 512;
const STDERR_TAIL_LINES: usize = 3;
const STDERR_CAPTURE_BYTES: usize = 64 * 1024;
const START_BYTES: usize = 4096;

#[derive(Default)]
enum StderrEscape {
    #[default]
    Text,
    Escape,
    Sequence,
    ControlString,
    ControlStringEscape,
}

impl StderrEscape {
    fn keeps(&mut self, byte: u8) -> bool {
        use StderrEscape::*;
        if byte == b'\n' {
            *self = Text;
            return true;
        }
        *self = match (&*self, byte) {
            (Text, 0x1b) => Escape,
            (Text, _) => return true,
            (Escape, b'[') => Sequence,
            (Escape, b']' | b'P' | b'X' | b'^' | b'_') => ControlString,
            (Escape, 0x20..=0x2f) => Sequence,
            (Sequence, 0x20..=0x3f) => Sequence,
            (ControlString | ControlStringEscape, 0x07) | (ControlStringEscape, b'\\') => Text,
            (ControlString | ControlStringEscape, 0x1b) => ControlStringEscape,
            (ControlString | ControlStringEscape, _) => ControlString,
            (_, 0x1b) => Escape,
            _ => Text,
        };
        false
    }
}

struct StderrBuffer {
    bytes: Vec<u8>,
    partial_start: bool,
    first: Vec<u8>,
    eof: bool,
}

// Hand the reader of this launch to the opening IPC worker. Only the kept
// resident retains a copy, and only for the lifetime of this program.
thread_local! {
    pub(crate) static PROGRAM_OUTPUT: std::cell::Cell<Option<ProgramOutput>> = const { std::cell::Cell::new(None) };
}
pub(crate) struct ProgramOutput(Arc<Mutex<StderrBuffer>>, Vec<String>);
impl ProgramOutput {
    pub(crate) fn read(&self) -> String {
        let tail = self.0.lock().unwrap();
        let mut lines = tail.bytes.split(|&byte| byte == b'\n');
        if tail.partial_start {
            lines.next();
        }
        if !tail.eof {
            lines.next_back();
        }
        redact_lines(lines, &self.1, STDERR_CAPTURE_BYTES, usize::MAX)
    }
}

struct LaunchStderr {
    reader: Arc<UnixStream>,
    buffer: Arc<Mutex<StderrBuffer>>,
    done: mpsc::Receiver<bool>,
    /// What the program was given and a receipt must not repeat.
    secrets: Vec<String>,
}

impl LaunchStderr {
    fn start(secrets: Vec<String>) -> io::Result<(Self, OwnedFd)> {
        let (reader, writer) = UnixStream::pair()?;
        let reader = Arc::new(reader);
        let buffer = Arc::new(Mutex::new(StderrBuffer {
            bytes: Vec::with_capacity(STDERR_CAPTURE_BYTES),
            partial_start: false,
            first: Vec::new(),
            eof: false,
        }));
        let (finished, done) = mpsc::channel();
        let source = Arc::clone(&reader);
        let output = Arc::clone(&buffer);
        thread::Builder::new().spawn(move || {
            let mut chunk = [0; 4096];
            let mut escape = StderrEscape::default();
            let eof = loop {
                let count = match (&*source).read(&mut chunk) {
                    Ok(0) => break true,
                    Ok(count) => count,
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => break false,
                };
                let mut retained = 0;
                for j in 0..count {
                    let byte = chunk[j];
                    if escape.keeps(byte) {
                        chunk[retained] = byte;
                        retained += 1;
                    }
                }
                let mut tail = output.lock().unwrap();
                let count = retained.min(START_BYTES - tail.first.len());
                tail.first.extend_from_slice(&chunk[..count]);
                let overflow = (tail.bytes.len() + retained).saturating_sub(STDERR_CAPTURE_BYTES);
                if overflow > 0 {
                    tail.partial_start = tail.bytes[overflow - 1] != b'\n';
                    tail.bytes.drain(..overflow);
                }
                tail.bytes.extend_from_slice(&chunk[..retained]);
            };
            output.lock().unwrap().eof = eof;
            let _ = finished.send(eof);
        })?;
        let capture = Self {
            reader,
            buffer,
            done,
            secrets,
        };
        Ok((capture, writer.into()))
    }

    fn first(&self) -> String {
        let buffer = self.buffer.lock().unwrap();
        let mut lines = buffer.first.split(|&byte| byte == b'\n');
        if !buffer.eof || buffer.first.len() == START_BYTES {
            lines.next_back();
        }
        // Redaction can expand a short path. Keep the beginning of the
        // diagnostics even when their redacted form exceeds the byte limit.
        let mut first = redact_lines(lines, &self.secrets, usize::MAX, usize::MAX);
        first.truncate(first.floor_char_boundary(START_BYTES));
        first
    }

    fn tail(&self, exited: bool) -> String {
        // A descendant can inherit stderr and outlive the launcher.
        let eof = if exited {
            self.done
                .recv_timeout(Duration::from_millis(40))
                .unwrap_or(false)
        } else {
            self.done.try_recv().unwrap_or(false)
        };
        let tail = self.buffer.lock().unwrap();
        let mut lines = tail.bytes.split(|&byte| byte == b'\n');
        if tail.partial_start {
            lines.next();
        }
        if !eof || tail.bytes.ends_with(b"\n") {
            lines.next_back();
        }
        // A clipped prefix may hold part of a path or secret: never publish it.
        let clipped = tail.partial_start.then_some(b"[truncated]".as_slice());
        redact_stderr_tail(clipped.into_iter().chain(lines), &self.secrets)
    }
}

impl Drop for LaunchStderr {
    fn drop(&mut self) {
        let _ = self.reader.shutdown(std::net::Shutdown::Read);
    }
}

fn redact_stderr_tail<'a>(
    lines: impl DoubleEndedIterator<Item = &'a [u8]>,
    given: &[String],
) -> String {
    redact_lines(lines, given, STDERR_TAIL_BYTES, STDERR_TAIL_LINES)
}

fn redact_lines<'a>(
    lines: impl DoubleEndedIterator<Item = &'a [u8]>,
    given: &[String],
    limit: usize,
    line_limit: usize,
) -> String {
    let paths = ["HOME", "TMPDIR", "XDG_RUNTIME_DIR"]
        .map(|key| std::env::var(key).ok().filter(|value| !value.is_empty()));
    let mut secrets = stderr_secret_values(std::env::vars_os());
    secrets.extend_from_slice(given);
    let mut tail = Vec::new();
    let mut remaining = limit;
    for line in lines.rev() {
        let line: String = String::from_utf8_lossy(line)
            .chars()
            .filter(|&c| c == '\t' || (!c.is_control() && !matches!(
                c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}'
            )))
            .collect();
        if line.trim().is_empty() {
            continue;
        }
        let mut line = redact_stderr_line(line.trim(), &paths, &secrets);
        if line.len() > remaining {
            let mut end = remaining;
            while !line.is_char_boundary(end) {
                end -= 1;
            }
            line.truncate(end);
        }
        remaining -= line.len();
        tail.push(line);
        if remaining <= 1 || tail.len() == line_limit {
            break;
        }
        remaining -= 1;
    }
    tail.reverse();
    tail.join("\n")
}

fn secret_name(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    // PGPASSWORD, MYSQL_PWD and GH_PAT, but not the current folder.
    if ["PASSWORD", "PWD", "PAT"]
        .iter()
        .any(|end| name.ends_with(end))
    {
        return !matches!(name.as_str(), "PWD" | "OLDPWD") && !name.ends_with("COMPAT");
    }
    name.split(['_', '-']).any(|part| {
        [
            "TOKEN",
            "TOKENS",
            "SECRET",
            "SECRETS",
            "KEY",
            "APIKEY",
            "ACCESSTOKEN",
            "AUTHTOKEN",
            "REFRESHTOKEN",
            "IDTOKEN",
            "SESSIONTOKEN",
            "CLIENTSECRET",
            "PRIVATEKEY",
            "PASS",
            "PASSWD",
            "PASSWORD",
            "PASSPHRASE",
            "AUTH",
            "AUTHORIZATION",
            "COOKIE",
            "COOKIES",
            "CREDENTIAL",
            "CREDENTIALS",
            "BEARER",
            "JWT",
        ]
        .contains(&part)
    })
}

fn stderr_secret_values(env: impl IntoIterator<Item = (OsString, OsString)>) -> Vec<String> {
    // Keep credential components and scalar exclusions in sync with the MCP projection.
    let mut secrets = Vec::new();
    for (_, value) in env
        .into_iter()
        .filter(|(key, _)| secret_name(&key.to_string_lossy()))
    {
        let Ok(value) = value.into_string() else {
            continue;
        };
        secrets.extend(
            value
                .lines()
                .map(str::trim)
                .filter(|part| {
                    !part.is_empty()
                        && !(part.len() == 1 && part.as_bytes()[0].is_ascii_digit())
                        && ![
                            "true", "false", "yes", "no", "on", "off", "none", "null", "auto",
                            "always", "never", "x11", "wayland", "tty", "user", "root",
                        ]
                        .contains(&part.to_ascii_lowercase().as_str())
                })
                .map(str::to_owned),
        );
    }
    secrets.sort_unstable_by_key(|value| std::cmp::Reverse(value.len()));
    secrets
}

fn stderr_credential_header(name: &str) -> bool {
    [
        "authorization",
        "proxy-authorization",
        "api-key",
        "x-api-key",
        "x-auth-token",
        "token",
        "secret",
        "pass",
        "password",
        "passwd",
        "passphrase",
        "cookie",
        "set-cookie",
        "credential",
        "credentials",
        "jwt",
    ]
    .contains(&name.to_ascii_lowercase().as_str())
}

fn stderr_path_root(path: &str, root: &str) -> bool {
    let root = root.trim_end_matches('/');
    !root.is_empty()
        && path.strip_prefix(root).is_some_and(|suffix| {
            suffix.is_empty()
                || suffix.starts_with(|c: char| {
                    c.is_whitespace() || matches!(c, '/' | ':' | ',' | ')' | ']' | '}' | '\'' | '"')
                })
        })
}

fn stderr_path_label(word: &str, paths: &[Option<String>; 3]) -> Option<&'static str> {
    if stderr_path_root(word, "/home")
        || paths[0]
            .as_deref()
            .is_some_and(|root| stderr_path_root(word, root))
    {
        return Some("[home]");
    }
    if ["/tmp", "/var/tmp", "/run"]
        .into_iter()
        .chain(paths[1..].iter().flatten().map(String::as_str))
        .any(|root| stderr_path_root(word, root))
    {
        return Some("[runtime path]");
    }
    let lower = word.to_ascii_lowercase();
    // Chromium's log prefix holds a numeric MMDD/HHMMSS.microseconds field.
    if lower.contains('\\')
        || lower.contains("%2f")
        || lower.contains("%5c")
        || word.split_once('/').is_some_and(|(prefix, suffix)| {
            let digits =
                |part: &str, width| part.len() == width && part.bytes().all(|b| b.is_ascii_digit());
            let timestamp = prefix
                .rsplit_once(':')
                .is_some_and(|(_, day)| digits(day, 4))
                && suffix.split_once(':').is_some_and(|(clock, _)| {
                    clock
                        .split_once('.')
                        .is_some_and(|(time, fraction)| digits(time, 6) && digits(fraction, 6))
                });
            !timestamp
        })
    {
        return Some("[path]");
    }
    None
}

fn stderr_token(word: &str) -> bool {
    word.len() >= 24
        && !word.starts_with("--")
        && word
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        && (word.bytes().any(|b| b.is_ascii_digit())
            || word.bytes().any(|b| b.is_ascii_lowercase())
                && word.bytes().any(|b| b.is_ascii_uppercase()))
}

fn redact_stderr_line(line: &str, paths: &[Option<String>; 3], secrets: &[String]) -> String {
    // Parse the original text so a secret cannot rewrite a flag or hide a path.
    let mut spans = Vec::new();
    let mut rest = line;
    let mut secret_value = false;
    let mut profile_value = false;
    while !rest.is_empty() {
        let space = rest.len() - rest.trim_start().len();
        rest = &rest[space..];
        let offset = line.len() - rest.len();
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let word = rest[..end].trim_start_matches(['(', '[', '{']);
        let leading = end - word.len();
        let (key, value) = word
            .split_once('=')
            .filter(|(key, _)| {
                !key.is_empty()
                    && key
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
            })
            .unwrap_or(("", word));
        let start = end - value.len();
        let env_assignment = !key.is_empty()
            && key.starts_with(|c: char| c.is_ascii_uppercase() || c == '_')
            && key
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
        let profile_flag = match key {
            "--user-data-dir" => Some("--user-data-dir=[profile]"),
            "--profile-directory" => Some("--profile-directory=[profile]"),
            _ => None,
        };
        let profile = profile_value;
        profile_value = matches!(word, "--user-data-dir" | "--profile-directory");
        if profile_value {
            spans.push((offset + leading, offset + end, word));
        }
        let credential =
            env_assignment || (!key.is_empty() && key != "--password-store" && secret_name(key));
        let quoted = value.starts_with(['\'', '"']);
        let content = &rest[start + usize::from(quoted)..];
        let (raw, stop) = if quoted {
            let quote = rest.as_bytes()[start] as char;
            let close = content
                .char_indices()
                .find(|&(at, c)| c == quote && !content[..at].ends_with('\\'));
            let count = close.map_or(content.len(), |(at, _)| at);
            (
                &content[..count],
                start + 1 + count + usize::from(close.is_some()),
            )
        } else {
            // A configured root may contain spaces, even unquoted.
            let count = paths
                .iter()
                .flatten()
                .filter(|root| stderr_path_root(content, root))
                .map(|root| root.trim_end_matches('/').len())
                .max()
                .unwrap_or(0);
            let length = count
                + content[count..]
                    .find(char::is_whitespace)
                    .unwrap_or(content.len() - count);
            (&content[..length], start + length)
        };
        let suffix = raw.trim_end_matches(['.', ',', ':', ')', ']', '}', ';']);
        let path = stderr_path_label(suffix, paths);
        let scheme = word.eq_ignore_ascii_case("bearer") || word.eq_ignore_ascii_case("basic");
        let redact = credential || (secret_value && !scheme) || stderr_token(suffix);
        secret_value = (secret_value && scheme)
            || word.eq_ignore_ascii_case("bearer")
            || (path.is_none() && word.strip_suffix(':').is_some_and(stderr_credential_header));

        let replacement = if let Some(flag) = profile_flag {
            Some((leading, flag))
        } else if profile {
            Some((start, "[profile]"))
        } else if redact {
            Some((leading, "[redacted]"))
        } else {
            path.map(|label| (start, label))
        };
        if let Some((from, label)) = replacement {
            let punctuation = if quoted { 0 } else { raw.len() - suffix.len() };
            spans.push((offset + from, offset + stop - punctuation, label));
            rest = &rest[stop..];
        } else {
            rest = &rest[end..];
        }
    }

    for value in secrets {
        for (start, _) in line.match_indices(value) {
            let end = start + value.len();
            // A short value can also occur inside ordinary words.
            if value.len() >= 4
                || !(line[..start].ends_with(char::is_alphanumeric)
                    || line[end..].starts_with(char::is_alphanumeric))
            {
                spans.push((start, end, "[redacted]"));
            }
        }
    }
    spans.sort_by_key(|&(start, end, _)| (start, std::cmp::Reverse(end)));
    let mut clean = String::new();
    let mut copied = 0;
    let mut spans = spans.into_iter().peekable();
    while let Some((start, mut end, mut label)) = spans.next() {
        while let Some((_, next_end, _)) = spans.next_if(|&(next_start, _, _)| next_start < end) {
            if next_end > end {
                end = next_end;
                label = "[redacted]";
            }
        }
        clean.push_str(&line[copied..start]);
        clean.push_str(label);
        copied = end;
    }
    clean.push_str(&line[copied..]);
    clean
}

fn child_first_line(child: &mut Child, cap: u64) -> Option<mpsc::Receiver<String>> {
    let pipe = child.stdout.take()?;
    let (tx, rx) = mpsc::sync_channel(1);
    thread::spawn(move || {
        let mut buf = String::new();
        if BufReader::new(pipe.take(cap)).read_line(&mut buf).is_ok() {
            let _ = tx.send(buf);
        }
    });
    Some(rx)
}

fn display_fault(code: &str, display: u16, reason: impl std::fmt::Display) -> Fault {
    refusal_detail(code, format!("display :{display}: {reason}"))
}

fn display_lock_path(display: u16) -> PathBuf {
    PathBuf::from(format!("/tmp/.X{display}-lock"))
}

fn wait_exit_code(status: WaitIdStatus) -> Option<i32> {
    status
        .exit_status()
        .or_else(|| status.terminating_signal().map(|n| -n))
}

/// The exit of `pid`, if any, without reaping it.
fn peek_exit(pid: Pid) -> Result<Option<WaitIdStatus>> {
    waitid(
        WaitId::Pid(pid),
        WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT,
    )
    .map_err(Fault::cleanup_io)
}

impl Group {
    fn status(&self) -> Result<Option<WaitIdStatus>> {
        peek_exit(self.pgid)
    }

    fn exited(&self) -> Result<bool> {
        Ok(self.status()?.is_some())
    }

    fn exit_code(&self) -> Result<Option<i32>> {
        Ok(self.status()?.and_then(wait_exit_code))
    }

    fn check_display_running(&self, display: u16) -> Result<()> {
        if let Some(status) = self.status()? {
            let exit =
                wait_exit_code(status).map_or_else(|| "unavailable".into(), |n| n.to_string());
            return Err(display_fault(
                "display_not_ready",
                display,
                format!("Xvfb exited with status {exit}"),
            ));
        }
        Ok(())
    }

    fn wait_display(&mut self, display: u16, until: Instant) -> Result<()> {
        let began = Instant::now();
        let mut line = child_first_line(&mut self.child, 16);
        let expected = format!("{display}\n");
        loop {
            self.check_display_running(display)?;
            let remaining = until.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(display_fault(
                    "display_not_ready",
                    display,
                    format!(
                        "Xvfb readiness timed out after {} ms",
                        began.elapsed().as_millis()
                    ),
                ));
            }
            let interval = remaining.min(Duration::from_millis(20));
            if let Some(rx) = &line {
                match rx.recv_timeout(interval) {
                    Ok(value) if !value.is_empty() => {
                        self.check_display_running(display)?;
                        if value == expected {
                            return Ok(());
                        }
                        return Err(display_fault(
                            "display_not_ready",
                            display,
                            "Xvfb reported an invalid display number",
                        ));
                    }
                    Ok(_) | Err(mpsc::RecvTimeoutError::Disconnected) => line = None,
                    Err(mpsc::RecvTimeoutError::Timeout) => (),
                }
            } else {
                thread::sleep(interval);
            }
        }
    }

    fn wait_exit(
        &self,
        handle: Option<&OwnedFd>,
        until: Instant,
        interval: Duration,
    ) -> Result<bool> {
        loop {
            if self.exited()? {
                return Ok(true);
            }
            if Instant::now() >= until {
                return Ok(false);
            }
            wait_for_exit_wake(
                handle.map(std::slice::from_ref).unwrap_or_default(),
                until,
                interval,
            );
        }
    }

    fn close(&mut self) -> Result<()> {
        self.close_with_term_grace(None, false)
    }

    fn live_members(&self) -> io::Result<Vec<TermSurvivor>> {
        if let Some(main) = self.main {
            let class = |pid| match pid {
                pid if pid == main => "leader",
                pid if in_profile_group(pid, self.pgid) => "member",
                _ => "escapee",
            };
            return Ok(descendants(self.pgid)
                .into_iter()
                .map(|pid| TermSurvivor {
                    pid: pid.as_raw_pid(),
                    class: class(pid),
                    name: process_name(pid),
                })
                .collect());
        }
        let mut members = Vec::new();
        for entry in fs::read_dir("/proc")? {
            let entry = entry?;
            let Some(pid) = entry
                .file_name()
                .to_str()
                .and_then(|name| name.parse::<i32>().ok())
            else {
                continue;
            };
            // A group in an outer PID namespace reads as zero: compare the raw value first.
            // SAFETY: getpgid takes a numeric PID and no pointers.
            let pgid = unsafe { nix::libc::getpgid(pid) };
            if pgid != self.pgid.as_raw_pid() {
                continue;
            }
            let Some(stat) = existing(fs::read(entry.path().join("stat")))? else {
                continue;
            };
            let stat = String::from_utf8_lossy(&stat);
            let invalid = || io::Error::other("owned group member stat unreadable");
            let (header, fields) = stat.rsplit_once(')').ok_or_else(invalid)?;
            let (_, name) = header.split_once(" (").ok_or_else(invalid)?;
            let mut fields = fields.split_whitespace();
            let state = fields.next().ok_or_else(invalid)?;
            let group = fields
                .nth(1)
                .and_then(|n| n.parse::<i32>().ok())
                .ok_or_else(invalid)?;
            let threads = fields
                .nth(14)
                .and_then(|n| n.parse::<u32>().ok())
                .ok_or_else(invalid)?;
            if self.pgid.as_raw_pid() != group || (matches!(state, "Z" | "X") && threads <= 1) {
                continue;
            }
            let name = simple_name(name);
            members.push(TermSurvivor {
                pid,
                class: if pid == self.pgid.as_raw_pid() {
                    "leader"
                } else {
                    "member"
                },
                name,
            });
        }
        members.sort_unstable_by_key(|member| member.pid);
        Ok(members)
    }

    fn close_with_term_grace(
        &mut self,
        mut phases: Option<&mut BrowserClosePhases>,
        browser_notified: bool,
    ) -> Result<()> {
        let reap_started;
        if !self.reaped {
            // The unreaped direct child pins the PGID through the last signal.
            require(
                self.pgid.as_raw_pid() > 1
                    && Pid::from_child(&self.child) == self.pgid
                    && getpgid(Some(self.pgid)).map_err(Fault::cleanup_io)? == self.pgid,
                "invalid_child_group",
            )?;
            if let Some(birth) = self.since {
                require(
                    x11::start(self.child.id()).ok() == Some(birth),
                    "stale_process",
                )?;
            }
            self.status()?;
            let handle = pidfd_open(self.pgid, PidfdFlags::empty()).ok();
            let signal = |sig, leader_only| {
                if self.main.is_some() && !self.exited()? {
                    // The first process stays. It takes over what each member leaves behind
                    // and ends after the last one, which proves that nothing is left.
                    if sig == Signal::KILL {
                        // A program can have stopped it, and then it takes over nothing.
                        let _ = rustix::process::kill_process(self.pgid, Signal::CONT);
                    }
                    return Ok(if signal_tree(self.pgid, sig) {
                        "sent"
                    } else {
                        "absent"
                    });
                }
                let result = if leader_only {
                    rustix::process::kill_process(self.pgid, sig)
                } else {
                    kill_process_group(self.pgid, sig)
                };
                match result {
                    Ok(()) => Ok("sent"),
                    Err(Errno::SRCH) => Ok("absent"),
                    Err(e) => Err(Fault::cleanup_io(e)),
                }
            };
            // Profile idle can precede Chrome's exit. Signal the browser first
            // so it can shut down its children through the normal exit path.
            let term_started = Instant::now();
            let mut term =
                ClosePhase::finished(term_started, signal(Signal::TERM, browser_notified)?);
            let started = Instant::now();
            let deadline = open_cleanup_grace(started + Duration::from_secs(2));
            let leader_exited =
                self.wait_exit(handle.as_ref(), deadline, Duration::from_millis(10))?;
            if let Some(phases) = phases.as_deref_mut() {
                let helper_signal_ns = if browser_notified && leader_exited {
                    let group_started = Instant::now();
                    let group_term =
                        ClosePhase::finished(group_started, signal(Signal::TERM, false)?);
                    if group_term.outcome == "sent" {
                        term.outcome = group_term.outcome;
                    }
                    term.elapsed_ns += group_term.elapsed_ns;
                    group_term.elapsed_ns
                } else {
                    0
                };
                phases.group_term = Some(term);
                // The leader stays unreaped while survivors get the rest of the grace.
                // A zombie cannot respond to TERM.
                let (deadline, interval) = if browser_notified {
                    (
                        deadline.min(Instant::now() + BROWSER_HELPER_TERM_GRACE),
                        Duration::from_millis(5),
                    )
                } else {
                    (deadline, Duration::from_millis(25))
                };
                let (exited, survivors) = loop {
                    let members = self.live_members().ok();
                    if leader_exited && members.as_ref().is_some_and(Vec::is_empty) {
                        break (true, None);
                    }
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if !leader_exited || remaining.is_zero() {
                        break (false, members);
                    }
                    thread::sleep(remaining.min(interval));
                };
                // Report this wait; keep the close method across retries.
                let escalated = !exited
                    || phases
                        .group_term_grace
                        .as_ref()
                        .is_some_and(|phase| phase.escalated);
                let mut timing = ClosePhase::waited(started, exited, "exited");
                // The follow-up signal is already counted in group_term.
                timing.elapsed_ns = timing.elapsed_ns.saturating_sub(helper_signal_ns);
                phases.group_term_grace = Some(GroupTermGrace {
                    timing,
                    survivors,
                    escalated,
                });
            }
            reap_started = Instant::now();
            // Descendants can outlive a leader that exited during TERM grace. A tree can grow
            // between its reading and the signal, so that it is read again until it is empty.
            let until = open_cleanup_deadline(Instant::now() + Duration::from_secs(2));
            loop {
                signal(Signal::KILL, false)?;
                let next = until.min(Instant::now() + Duration::from_millis(50));
                if self.wait_exit(handle.as_ref(), next, Duration::from_millis(5))? {
                    break;
                }
                if Instant::now() >= until {
                    return Err(Fault::cleanup("child termination unproved"));
                }
            }
            self.child.wait().map_err(Fault::cleanup_io)?;
            self.reaped = true;
        } else {
            reap_started = Instant::now();
        }
        let until = open_cleanup_deadline(Instant::now() + Duration::from_secs(2));
        loop {
            match waitpgid(self.pgid, WaitOptions::NOHANG) {
                Ok(Some(_)) | Err(Errno::INTR) if Instant::now() < until => continue,
                Ok(Some(_)) | Err(Errno::INTR) => {
                    return Err(Fault::cleanup("child group reap timed out"));
                }
                Ok(None) | Err(Errno::CHILD) => (),
                Err(e) => return Err(Fault::cleanup_io(e)),
            }
            match test_kill_process_group(self.pgid) {
                Err(Errno::SRCH) => {
                    if let Some(phases) = phases {
                        phases.group_reap = Some(ClosePhase::finished(reap_started, "reaped"));
                    }
                    return Ok(());
                }
                Ok(()) if Instant::now() < until => {
                    let handles: Vec<_> = host_children()
                        .unwrap_or_default()
                        .into_iter()
                        .filter(|&pid| in_profile_group(pid, self.pgid))
                        .filter_map(|pid| {
                            let birth = x11::start(pid.as_raw_pid() as u32).ok()?;
                            let handle = recorded_pidfd(pid, birth)?;
                            in_profile_group(pid, self.pgid).then_some(handle)
                        })
                        .collect();
                    // Group exit and adoption do not depend on any one pidfd.
                    let interval = Duration::from_millis(5);
                    wait_for_exit_wake(&handles, until.min(Instant::now() + interval), interval);
                }
                _ => return Err(Fault::cleanup("child group disappearance unproved")),
            }
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ChromeTempDiagnostic {
    detail: String,
    cause: Option<OsCause>,
}

fn launch_stage_detail(error: &mut Fault, stage: &str, exit_status: Option<i32>) -> Value {
    if error.code.is_empty()
        || !error
            .code
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    {
        error.code = "launch_failed".into();
    }
    let mut detail = json!({"stage":stage,"reason":error.code,"exit_status":exit_status});
    if let Ok(cause) = serde_json::from_str::<OsCause>(&error.detail) {
        detail["cause"] = json!(cause);
    } else if matches!(
        error.code.as_str(),
        "socket_path_too_long" | "invalid_message"
    ) {
        detail["detail"] = json!(error.detail);
    } else if matches!(stage, "browser_launch" | "program_open")
        && let Ok(diagnostic) = serde_json::from_str::<ChromeTempDiagnostic>(&error.detail)
    {
        detail["detail"] = json!(diagnostic.detail);
        if let Some(cause) = diagnostic.cause {
            detail["cause"] = json!(cause);
        }
    }
    if error.code == "browser_window_timeout" {
        // Clients classify a proved open refusal by this code.
        error.code = "window_profile_unproved".into();
    }
    detail
}

pub(crate) fn browser_open_stage(mut error: Fault, stage: &str, exit_status: Option<i32>) -> Fault {
    error.detail = launch_stage_detail(&mut error, stage, exit_status).to_string();
    error
}

fn with_launch_stderr(mut error: Fault, stage: &str, group: Option<&Group>) -> Fault {
    let exit_status = group.and_then(|group| group.exit_code().ok().flatten());
    let mut tail = group
        .and_then(|group| group.launch_stderr.as_ref())
        .map(|stderr| stderr.tail(exit_status.is_some()))
        .or_else(|| (error.code == NOT_EXECUTABLE).then(|| error.detail.clone()));
    if stage == "browser_launch"
        && error.code == "launcher_exited"
        && group.is_some()
        && tail.as_ref().is_none_or(String::is_empty)
    {
        tail = Some("[launcher exited without captured stderr]".into());
    }
    let mut detail = launch_stage_detail(&mut error, stage, exit_status);
    detail["child_stderr_tail"] = json!(tail);
    if let Some(capture) = group.and_then(|group| group.launch_stderr.as_ref()) {
        detail["child_output"] = json!(capture.first());
    }
    if tail.is_none() {
        detail["launch_reason"] = detail["reason"].clone();
    }
    error.detail = detail.to_string();
    error
}

fn temporary_root() -> Result<PathBuf> {
    let configured = std::env::var_os("TMPDIR")
        .filter(|value| !value.is_empty())
        .map_or_else(|| PathBuf::from("/tmp"), PathBuf::from);
    validate_temporary_root(&configured)
}

pub(crate) fn temporary_overflow_uid() -> Option<u32> {
    let uid_map = fs::read_to_string("/proc/self/uid_map").ok()?;
    let overflow_uid = fs::read_to_string("/proc/sys/kernel/overflowuid")
        .ok()?
        .trim()
        .parse()
        .ok()?;
    unmapped_overflow_uid(&uid_map, overflow_uid)
}

fn unmapped_overflow_uid(uid_map: &str, overflow_uid: u32) -> Option<u32> {
    if uid_map.is_empty() {
        return None;
    }
    for mapping in uid_map.lines() {
        let mut fields = mapping.split_ascii_whitespace().map(|field| {
            if field.len() > 10 || !field.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            field.parse::<u32>().ok()
        });
        let inside = fields.next()??;
        let _outside = fields.next()??;
        let count = fields.next()??;
        // A mapped overflow UID can be a real owner in the namespace.
        if inside == 0
            || count == 0
            || fields.next().is_some()
            || (overflow_uid >= inside && overflow_uid - inside < count)
        {
            return None;
        }
    }
    Some(overflow_uid)
}

pub(crate) fn trusted_temporary_owner_mode(
    uid: u32,
    mode: u32,
    overflow_uid: Option<u32>,
    final_path: bool,
) -> bool {
    let caller = getuid().as_raw();
    let sticky = mode & 0o1000 != 0;
    if overflow_uid == Some(uid) && uid != caller {
        // An unmapped final directory must be sticky; an unmapped ancestor may
        // instead be read-only to group and other, as on a typical /home.
        return if final_path {
            sticky
        } else {
            mode & 0o022 == 0 || mode & 0o002 != 0 && sticky
        };
    }
    (uid == 0 || uid == caller) && (mode & 0o022 == 0 || uid == 0 && sticky)
}

pub(crate) fn trusted_directory_owner_mode(
    path: &Path,
    info: &fs::Metadata,
    overflow_uid: Option<u32>,
) -> bool {
    trusted_temporary_owner_mode(info.uid(), info.mode(), overflow_uid, false)
        || info.uid() == getuid().as_raw()
            && info.mode() & 0o022 == 0o020
            && private_group_parent(path, info).is_some()
}

fn private_group_parent(path: &Path, info: &fs::Metadata) -> Option<()> {
    let dir = fd::openat2(
        fd::CWD,
        path,
        fd::OFlags::RDONLY | fd::OFlags::DIRECTORY | fd::OFlags::CLOEXEC,
        fd::Mode::empty(),
        fd::ResolveFlags::NO_SYMLINKS,
    )
    .ok()?;
    let pinned = fs::File::from(dir);
    let current = pinned.metadata().ok()?;
    if (
        current.dev(),
        current.ino(),
        current.uid(),
        current.gid(),
        current.mode(),
    ) != (info.dev(), info.ino(), info.uid(), info.gid(), info.mode())
        || !matches!(
            fd::fgetxattr_query(&pinned, "system.posix_acl_access"),
            Err(Errno::NODATA)
        )
    {
        return None;
    }
    private_group(info.uid(), info.gid())
}

fn local_account_sources(
    policy: &str,
    compat_includes: impl Fn(&str) -> Option<bool>,
) -> Option<()> {
    // Match cli.py::_private_group. Enumeration needs local NSS sources.
    let mut seen = [false; 5];
    for line in policy.lines() {
        let line = line.split('#').next()?;
        let Some((name, sources)) = line.split_once(':') else {
            continue;
        };
        let name = name.trim_matches([' ', '\t']);
        let index = match name {
            "passwd" => 0,
            "group" => 1,
            "passwd_compat" => 2,
            "group_compat" => 3,
            "initgroups" => 4,
            _ => continue,
        };
        let mut sources = sources.split_ascii_whitespace().peekable();
        if seen[index]
            || sources.peek().is_none()
            || index < 2
                && sources.clone().any(|source| source == "compat")
                && compat_includes(name)?
            || !sources.all(|source| matches!(source, "files" | "compat" | "systemd"))
        {
            return None;
        }
        seen[index] = true;
    }
    (seen[0] && seen[1]).then_some(())
}

fn private_group(uid: u32, gid: u32) -> Option<()> {
    local_account_sources(
        &fs::read_to_string("/etc/nsswitch.conf").ok()?,
        |database| {
            // A compat include can consult NIS even without an explicit *_compat row.
            let local = fs::read_to_string(Path::new("/etc").join(database)).ok()?;
            Some(local.lines().any(|line| line.trim_start().starts_with('+')))
        },
    )?;
    let getent = |database| {
        let output = Command::new("/usr/bin/getent")
            .arg(database)
            .env_clear()
            .output()
            .ok()?;
        output
            .status
            .success()
            .then_some(String::from_utf8(output.stdout).ok()?)
    };
    let passwd = getent("passwd")?;
    let mut name = None;
    for line in passwd.lines() {
        let [user, _, number, primary, _, _, _] = line.split(':').collect::<Vec<_>>()[..] else {
            return None;
        };
        let (number, primary) = (number.parse::<u32>().ok()?, primary.parse::<u32>().ok()?);
        if number == uid || primary == gid {
            if name.is_some() || user.is_empty() || number != uid || primary != gid {
                return None;
            }
            name = Some(user);
        }
    }
    let name = name?;
    if passwd
        .lines()
        .filter(|line| line.split(':').next() == Some(name))
        .count()
        != 1
    {
        return None;
    }
    let group = getent("group")?;
    let mut found = false;
    for line in group.lines() {
        let [group, _, number, members] = line.split(':').collect::<Vec<_>>()[..] else {
            return None;
        };
        let number = number.parse::<u32>().ok()?;
        if group == name || number == gid {
            if found
                || group != name
                || number != gid
                || (!members.is_empty() && members.split(',').any(|member| member != name))
            {
                return None;
            }
            found = true;
        }
    }
    found.then_some(())
}

fn private_runtime_owner_mode(uid: u32, mode: u32) -> bool {
    uid == getuid().as_raw() && mode & 0o7777 == 0o700
}

pub(crate) fn untrusted_directory(code: &str, path: &Path, info: &fs::Metadata) -> Fault {
    let mut detail = format!("Untrusted directory {}.", path.display());
    if info.uid() == getuid().as_raw() && info.mode() & 0o022 == 0o020 {
        let path = path.to_string_lossy().replace('\'', "'\\''");
        detail.push_str(&format!(" Run chmod g-w '{path}'."));
    }
    refusal_detail(code, detail)
}

#[derive(Clone, Copy)]
enum PrivateParent {
    Staging,
    Temporary,
    Runtime,
}

impl PrivateParent {
    fn trusts(self, uid: u32, mode: u32) -> bool {
        mode & 0o2000 == 0
            && match self {
                Self::Staging => true,
                Self::Temporary => {
                    trusted_temporary_owner_mode(uid, mode, temporary_overflow_uid(), true)
                }
                Self::Runtime => private_runtime_owner_mode(uid, mode),
            }
    }
}

fn validate_temporary_root(configured: &Path) -> Result<PathBuf> {
    let unusable = || {
        refusal_detail(
            "tmpdir_unusable",
            format!("unusable TMPDIR: {}", configured.display()),
        )
    };
    let root = configured.canonicalize().map_err(|_| unusable())?;
    let overflow_uid = temporary_overflow_uid();
    for path in root.ancestors() {
        let info = fs::symlink_metadata(path).map_err(|_| unusable())?;
        let mode = info.mode();
        let trusted = if path == root {
            mode & 0o2000 == 0 && trusted_temporary_owner_mode(info.uid(), mode, overflow_uid, true)
        } else {
            trusted_directory_owner_mode(path, &info, overflow_uid)
        };
        if !info.is_dir() {
            return Err(unusable());
        }
        if !trusted {
            if path != root && info.uid() == getuid().as_raw() && mode & 0o022 == 0o020 {
                return Err(untrusted_directory("tmpdir_unusable", path, &info));
            }
            return Err(unusable());
        }
    }
    access(&root, fd::Access::WRITE_OK | fd::Access::EXEC_OK).map_err(|_| unusable())?;
    Ok(root)
}

fn create_private_socket_directory(
    root: &Path,
    prefix: &str,
    socket_suffix: &Path,
    parent_policy: PrivateParent,
) -> Result<(PathBuf, fs::File)> {
    for _ in 0..4 {
        let path = root.join(format!("{prefix}{}", &token()?[..8]));
        crate::ipc::check_socket_length(&path.join(socket_suffix))?;
        match create_private_directory_under(&path, parent_policy) {
            Ok(directory) => return Ok((path, directory)),
            Err(error) if error.code == "staging_exists" => continue,
            Err(error) => return Err(error),
        }
    }
    Err(Fault::refuse("staging_exists"))
}

fn private_directory_error_message(error: &Fault) -> String {
    serde_json::from_str::<OsCause>(&error.detail)
        .ok()
        .and_then(|cause| cause.errno)
        .map_or_else(
            || error.detail.clone(),
            |errno| io::Error::from_raw_os_error(errno).to_string(),
        )
}

fn chrome_tmpdir_fault(mut fault: Fault, detail: String) -> Fault {
    fault.detail = json!(ChromeTempDiagnostic {
        detail,
        cause: serde_json::from_str(&fault.detail).ok(),
    })
    .to_string();
    fault
}

const STAGING_CLEANUP_UNPROVED: &str = "staging_cleanup_unproved";

fn chrome_temporary_directory(
    configured: &Path,
    runtime: Option<&Path>,
    fallback: &Path,
) -> Result<(PathBuf, fs::File)> {
    let runtime = runtime.filter(|path| !path.as_os_str().is_empty());
    // Chromium's singleton socket lives in a random subdirectory of TMPDIR.
    let singleton = Path::new(".org.chromium.Chromium.XXXXXX/SingletonSocket");
    let socket_path = |prefix| configured.join(format!("{prefix}00000000")).join(singleton);
    let create_configured = |prefix| {
        create_private_socket_directory(configured, prefix, singleton, PrivateParent::Temporary)
            .map_err(|error| {
                let detail = format!(
                    "Chrome TMPDIR {}: {}",
                    configured.display(),
                    private_directory_error_message(&error)
                );
                chrome_tmpdir_fault(error, detail)
            })
    };
    if crate::ipc::check_socket_length(&socket_path("standpoint-chrome-")).is_ok() {
        return create_configured("standpoint-chrome-");
    }
    let mut fault = match crate::ipc::check_socket_length(&socket_path("c-")) {
        Ok(()) => return create_configured("c-"),
        Err(fault) => fault,
    };

    let private_runtime = runtime.filter(|path| {
        fs::symlink_metadata(path)
            .is_ok_and(|info| info.is_dir() && private_runtime_owner_mode(info.uid(), info.mode()))
    });
    let mut failures = Vec::new();
    let mut creation_failure = None;
    for (root, parent_policy) in private_runtime
        .map(|root| (root, PrivateParent::Runtime))
        .into_iter()
        .chain([(fallback, PrivateParent::Temporary)])
    {
        if !root.is_absolute() || !validate_temporary_root(root).is_ok_and(|path| path == root) {
            continue;
        }
        match create_private_socket_directory(root, "sp-", singleton, parent_policy) {
            Ok(directory) => return Ok(directory),
            Err(error) => {
                failures.push(format!(
                    "{}: {}",
                    root.display(),
                    private_directory_error_message(&error)
                ));
                let fatal = matches!(
                    error.code.as_str(),
                    "staging_parent_unproved" | "staging_replaced" | STAGING_CLEANUP_UNPROVED
                );
                if error.code != "socket_path_too_long" {
                    creation_failure = Some(error);
                }
                if fatal {
                    break;
                }
            }
        }
    }
    let mut detail = format!(
        "Chrome TMPDIR {}: {}; no short private directory under XDG_RUNTIME_DIR {} or {}",
        configured.display(),
        fault.detail,
        runtime.map_or_else(|| "<unset>".into(), |path| path.display().to_string()),
        fallback.display(),
    );
    for failure in failures {
        detail.push_str("; ");
        detail.push_str(&failure);
    }
    if let Some(error) = creation_failure {
        Err(chrome_tmpdir_fault(error, detail))
    } else {
        fault.detail = detail;
        Err(fault)
    }
}

fn create_private_directory(path: &Path) -> Result<fs::File> {
    create_private_directory_under(path, PrivateParent::Staging)
}

#[cfg(test)]
thread_local! {
    static FAIL_SHORT_DIRECTORY_OPEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static SECRETS_PROXY_FIXTURE: std::cell::Cell<Option<Executable>> = const { std::cell::Cell::new(None) };
}

fn create_private_directory_under(path: &Path, parent_policy: PrivateParent) -> Result<fs::File> {
    let (parent, name) = path
        .parent()
        .zip(path.file_name())
        .ok_or_else(|| Fault::refuse("staging_parent_unproved"))?;
    let parent = fd::openat2(
        fd::CWD,
        parent,
        fd::OFlags::PATH | fd::OFlags::DIRECTORY | fd::OFlags::CLOEXEC,
        fd::Mode::empty(),
        fd::ResolveFlags::NO_SYMLINKS,
    )
    .map_err(startup_io)?;
    let info = fd::fstat(&parent).map_err(startup_io)?;
    if !parent_policy.trusts(info.st_uid, info.st_mode) {
        return Err(refusal_detail(
            "staging_parent_unproved",
            format!(
                "untrusted staging parent (mode={:04o})",
                info.st_mode & 0o7777
            ),
        ));
    }
    fd::mkdirat(
        &parent,
        name,
        fd::Mode::RUSR | fd::Mode::WUSR | fd::Mode::XUSR,
    )
    .map_err(|e| match e {
        Errno::EXIST => Fault::refuse("staging_exists"),
        _ => startup_io(e),
    })?;
    let unproved = |detail: String| Fault {
        code: STAGING_CLEANUP_UNPROVED.into(),
        ..Fault::cleanup(format!("private directory {}: {detail}", path.display()))
    };
    // Capture the identity without another fd so rollback works even on EMFILE.
    let created = fd::statat(&parent, name, fd::AtFlags::SYMLINK_NOFOLLOW)
        .map_err(|error| unproved(error.to_string()))?;
    if fd::FileType::from_raw_mode(created.st_mode) != fd::FileType::Directory
        || created.st_uid != getuid().as_raw()
        || created.st_dev != info.st_dev
        || created.st_mode & 0o7077 != 0
    {
        return Err(unproved("directory identity unproved after mkdirat".into()));
    }
    let opened = (|| {
        let dir = fs::File::from(
            fd::openat(
                &parent,
                name,
                fd::OFlags::RDONLY
                    | fd::OFlags::DIRECTORY
                    | fd::OFlags::NOFOLLOW
                    | fd::OFlags::CLOEXEC,
                fd::Mode::empty(),
            )
            .map_err(startup_io)?,
        );
        let actual = fd::fstat(&dir).map_err(startup_io)?;
        require(
            (created.st_dev, created.st_ino) == (actual.st_dev, actual.st_ino),
            "staging_replaced",
        )?;
        #[cfg(test)]
        if matches!(parent_policy, PrivateParent::Temporary)
            && name.as_bytes().starts_with(b"sp-")
            && FAIL_SHORT_DIRECTORY_OPEN.replace(false)
        {
            fd::mkdirat(&dir, "residual", fd::Mode::RWXU)?;
            return Err(Fault::runtime("injected post-create failure"));
        }
        check_private_directory(path, &dir)?;
        Ok(dir)
    })();
    opened.map_err(
        |error| match rollback_private_directory(&parent, name, &created) {
            Ok(()) => error,
            Err(cleanup) => unproved(format!(
                "{}; rollback failed: {cleanup}",
                private_directory_error_message(&error)
            )),
        },
    )
}

fn rollback_private_directory(
    parent: &OwnedFd,
    name: &std::ffi::OsStr,
    created: &fd::Stat,
) -> Result<()> {
    let current = fd::statat(parent, name, fd::AtFlags::SYMLINK_NOFOLLOW)?;
    require(
        (created.st_dev, created.st_ino) == (current.st_dev, current.st_ino),
        "staging_replaced",
    )?;
    Ok(fd::unlinkat(parent, name, fd::AtFlags::REMOVEDIR)?)
}

fn check_private_directory(path: &Path, directory: &fs::File) -> Result<()> {
    let current = profile::read_directory(path)?.metadata()?;
    let owned = directory.metadata()?;
    require(
        (current.dev(), current.ino()) == (owned.dev(), owned.ino())
            && current.uid() == getuid().as_raw()
            && current.mode() & 0o7777 == 0o700,
        "staging_replaced",
    )
}

fn remove_private_directory(path: &Path, directory: &fs::File) -> Result<()> {
    if open_cleanup_end().is_some_and(|end| Instant::now() >= end) {
        return Err(Fault::cleanup("startup staging cleanup deadline"));
    }
    check_private_directory(path, directory)?;
    profile::drain_directory(directory).map_err(Fault::cleanup)?;
    check_private_directory(path, directory)?;
    fs::remove_dir(path).map_err(Fault::cleanup)
}

fn remove_optional_directory(directory: &Option<(PathBuf, fs::File)>) -> Result<()> {
    if let Some((path, pin)) = directory {
        remove_private_directory(path, pin)?;
    }
    Ok(())
}

fn cleanup_proved(result: Result<()>, first: &mut Option<Fault>) -> bool {
    match result {
        Ok(()) => true,
        Err(error) => {
            first.get_or_insert_with(|| Fault::cleanup(error));
            false
        }
    }
}

static LAUNCHED: Mutex<BTreeSet<i32>> = Mutex::new(BTreeSet::new());

/// A program launched into an instance: an absolute argv or the gedit preset.
#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Launch {
    Argv { argv: Vec<String> },
    Gedit { open: Option<String> },
}
impl Launch {
    pub(crate) fn check(&self) -> Result<()> {
        match self {
            Self::Argv { argv } => require(
                argv.first().is_some_and(|a| a.starts_with('/')) && argv_bytes_valid(argv),
                "invalid_arguments",
            ),
            Self::Gedit { open } => require(open.as_deref().is_none_or(seed_name), "invalid_seed"),
        }
    }
}

/// Where the home of a program is.
#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Home {
    /// A folder of the session, which goes with it.
    #[default]
    New,
    /// A folder that Standpoint keeps under a name.
    Named(PathBuf),
    /// The home of the person who runs the server.
    Mine(PathBuf),
}

/// What an operator decides about the surroundings of a program or a browser. A value of `env` or
/// of the person has no printed form here, so that no receipt and no log can repeat it.
#[derive(Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Surroundings {
    cwd: Option<PathBuf>,
    home: Home,
    /// What passes on from the person: language, time zone and proxy, or with their home everything.
    person: BTreeMap<String, String>,
    /// What the operator adds. A name without a value is taken away.
    env: BTreeMap<String, Option<String>>,
    /// Whether a file may run with the rights of its owner, as `sudo` does.
    privileges: bool,
}

/// What leads to the windows of the session and to their names. Nobody else gives it.
const OURS: [&str; 3] = ["DISPLAY", "XAUTHORITY", "AT_SPI_BUS_ADDRESS"];
/// What would lead a program from there to the desktop of the person, or names a place that is
/// only the server's. `PATH` is joined with the folders of a login.
const NOT_PASSED: [&str; 17] = [
    "CLUTTER_BACKEND",
    "DBUS_SESSION_BUS_ADDRESS",
    "DESKTOP_STARTUP_ID",
    "ELECTRON_OZONE_PLATFORM_HINT",
    "GDK_BACKEND",
    "MOZ_ENABLE_WAYLAND",
    "NO_AT_BRIDGE",
    "OLDPWD",
    "PATH",
    "PWD",
    "QT_QPA_PLATFORM",
    "SDL_VIDEODRIVER",
    "SESSION_MANAGER",
    "WAYLAND_DISPLAY",
    "WAYLAND_SOCKET",
    "XDG_ACTIVATION_TOKEN",
    "XDG_SESSION_TYPE",
];

impl Surroundings {
    /// Lay what passes on from the person, and then what the operator names, over what the
    /// session gives.
    fn lay_over(&self, cmd: &mut Command) -> Result<()> {
        require(
            self.env.iter().all(|(name, value)| {
                !name.is_empty()
                    && !name.contains(['=', '\0'])
                    && !OURS.contains(&name.as_str())
                    && value.as_ref().is_none_or(|value| !value.contains('\0'))
            }),
            "invalid_arguments",
        )?;
        cmd.envs(self.person.iter().filter(|(name, value)| {
            let name = name.as_str();
            let language = name == "LANG" || name.starts_with("LC_");
            !OURS.contains(&name) && !NOT_PASSED.contains(&name) && (!language || spoken(value))
        }));
        for (name, value) in &self.env {
            match value {
                Some(value) => cmd.env(name, value),
                None => cmd.env_remove(name),
            };
        }
        if let Some(cwd) = &self.cwd {
            require(
                cwd.is_absolute() && cwd.is_dir() && access(cwd, fd::Access::EXEC_OK).is_ok(),
                "cwd_unavailable",
            )?;
            cmd.current_dir(cwd);
        }
        Ok(())
    }

    /// What the last lines of a program must not repeat: each value that the operator gave, and
    /// each credential in the environment that it started with, also in the address of a proxy.
    fn secrets(&self, cmd: &Command) -> Vec<String> {
        let credentials = cmd
            .get_envs()
            .filter_map(|(name, value)| Some((name.to_owned(), value?.to_owned())));
        let signed = self.person.values().filter(|value| value.contains('@'));
        let given = self.env.values().flatten().chain(signed);
        stderr_secret_values(credentials.chain(given.map(|value| ("SECRET".into(), value.into()))))
    }

    /// What a receipt says of it: names, never a value.
    fn receipt(&self) -> Value {
        let home = match self.home {
            Home::New => "new",
            Home::Named(_) => "named",
            Home::Mine(_) => "mine",
        };
        json!({"cwd":self.cwd,"home":home,"env":self.env.keys().collect::<Vec<_>>(),
            "privileges":self.privileges})
    }
}

/// Whether this system has a language. A program that is told another one falls back to ASCII.
fn spoken(language: &str) -> bool {
    use nix::libc;

    let Ok(name) = std::ffi::CString::new(language) else {
        return false;
    };
    // SAFETY: the name outlives both calls, and a found locale is freed once.
    let found = unsafe {
        let locale = libc::newlocale(libc::LC_ALL_MASK, name.as_ptr(), std::ptr::null_mut());
        if !locale.is_null() {
            libc::freelocale(locale);
        }
        !locale.is_null()
    };
    found && !matches!(language, "" | "C" | "POSIX")
}

/// A run-owned seed directory pinned by identity and its `manifest.json` digest.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeedRef {
    pub path: PathBuf,
    pub dev: u64,
    pub ino: u64,
    pub manifest_sha256: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Seed {
    name: String,
    length: u64,
    sha256: String,
}
const MANIFEST: &str = "manifest.json";
fn seed_name(name: &str) -> bool {
    name.strip_suffix(".txt").is_some_and(|stem| {
        !stem.is_empty()
            && stem
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    })
}

fn entries(dir: &fs::File) -> Result<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    for e in fd::Dir::read_from(dir)? {
        authority_live()?;
        let name = e?.file_name().to_string_lossy().into_owned();
        if name != "." && name != ".." {
            names.insert(name);
        }
    }
    Ok(names)
}

/// Copy the pinned seeds into the leased exchange in order; return their names.
fn stage_seeds(seeds: &SeedRef, exchange: &fs::File) -> Result<Vec<String>> {
    require(seeds.path.is_absolute(), "seed_mismatch")?;
    let source =
        profile::read_directory(&seeds.path).map_err(|_| Fault::refuse("seed_mismatch"))?;
    let m = source.metadata()?;
    require(
        (m.dev(), m.ino()) == (seeds.dev, seeds.ino)
            && m.uid() == getuid().as_raw()
            && m.mode() & 0o077 == 0,
        "seed_mismatch",
    )?;
    // A FIFO or device must refuse, never block the host.
    let read = |name: &str, cap: u64| -> Result<Vec<u8>> {
        authority_live()?;
        let flags =
            fd::OFlags::RDONLY | fd::OFlags::NOFOLLOW | fd::OFlags::NONBLOCK | fd::OFlags::CLOEXEC;
        let f = fs::File::from(
            fd::openat(&source, name, flags, fd::Mode::empty())
                .map_err(|_| Fault::refuse("seed_mismatch"))?,
        );
        let m = f.metadata()?;
        require(
            m.is_file() && m.nlink() == 1 && m.len() <= cap,
            "seed_mismatch",
        )?;
        let mut bytes = vec![];
        (&f).take(cap + 1).read_to_end(&mut bytes)?;
        let now = fd::statat(&source, name, fd::AtFlags::SYMLINK_NOFOLLOW)?;
        require(
            bytes.len() as u64 == m.len() && (now.st_dev, now.st_ino) == (m.dev(), m.ino()),
            "seed_mismatch",
        )?;
        Ok(bytes)
    };
    let manifest = read(MANIFEST, 1 << 16)?;
    require(digest(&manifest) == seeds.manifest_sha256, "seed_mismatch")?;
    let list: Vec<Seed> =
        serde_json::from_slice(&manifest).map_err(|_| Fault::refuse("invalid_seed"))?;
    let names: Vec<String> = list.iter().map(|s| s.name.clone()).collect();
    let unique: BTreeSet<String> = names.iter().cloned().collect();
    require(
        (1..=64).contains(&list.len())
            && unique.len() == list.len()
            && list
                .iter()
                .all(|s| seed_name(&s.name) && s.length <= 1 << 20)
            && list.iter().map(|s| s.length).sum::<u64>() <= 16 << 20,
        "invalid_seed",
    )?;
    let mut inventory = unique.clone();
    inventory.insert(MANIFEST.into());
    require(entries(&source)? == inventory, "seed_mismatch")?;
    for s in &list {
        let bytes = read(&s.name, s.length)?;
        require(
            bytes.len() as u64 == s.length
                && digest(&bytes) == s.sha256
                && std::str::from_utf8(&bytes).is_ok(),
            "seed_mismatch",
        )?;
        authority_live()?;
        let flags = fd::OFlags::RDWR
            | fd::OFlags::CREATE
            | fd::OFlags::EXCL
            | fd::OFlags::NOFOLLOW
            | fd::OFlags::CLOEXEC;
        let f = fs::File::from(
            fd::openat(
                exchange,
                s.name.as_str(),
                flags,
                fd::Mode::RUSR | fd::Mode::WUSR,
            )
            .map_err(|e| match e {
                Errno::EXIST => Fault::refuse("staging_exists"),
                e => e.into(),
            })?,
        );
        (&f).write_all(&bytes)?;
        f.sync_all()?;
        let mut back = vec![0; bytes.len()];
        f.read_exact_at(&mut back, 0)?;
        require(
            back == bytes && f.metadata()?.len() == s.length,
            "seed_mismatch",
        )?;
    }
    require(
        entries(exchange)? == unique && digest(&read(MANIFEST, 1 << 16)?) == seeds.manifest_sha256,
        "seed_mismatch",
    )?;
    Ok(names)
}

/// A canonical `WxHx24` screen within signed X11 coordinates and the frame extent.
pub(crate) fn screen(s: &str) -> Result<String> {
    let mut parts = s.split('x').map(|p| {
        p.parse::<u16>()
            .ok()
            .filter(|&v| (1..=32767).contains(&v) && p == v.to_string())
    });
    let (Some(Some(w)), Some(Some(h)), Some(Some(24)), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(Fault::refuse("invalid_screen"));
    };
    crate::frame::extent(w, h)?;
    Ok(s.into())
}

/// The shared private Xvfb; the last member instance to leave closes it.
pub(crate) struct DisplayCustody {
    server: Owned,
    screen: String,
    cookie: [u8; 16],
    pid: (u32, u64),
    /// Member instance directories and their launched app groups.
    members: BTreeMap<PathBuf, Option<Pid>>,
    /// The HUMAN lease that holds display-wide input.
    input: Option<String>,
    /// The last focus activation and the display custody revision.
    pub(crate) focus: u64,
    pub(crate) revision: u64,
}
pub(crate) type Display = Arc<Mutex<DisplayCustody>>;

impl DisplayCustody {
    fn new(server: Owned, screen: String) -> Display {
        Arc::new(Mutex::new(Self {
            server,
            screen,
            cookie: [0; 16],
            pid: (0, 0),
            members: BTreeMap::new(),
            input: None,
            focus: 0,
            revision: 0,
        }))
    }
    pub(crate) fn observe_display(&self) -> Result<X> {
        let (pid, birth) = self.pid;
        require(x11::start(pid)? == birth, "display_replaced")?;
        let x = x11::connect(self.server.display, &self.cookie, Some(pid))?;
        require(x11::start(pid)? == birth, "display_replaced")?;
        Ok(x)
    }

    /// Admit an instance before spawn; a join inherits the screen and refuses held input.
    fn admit(&mut self, dir: &Path, asked: Option<&str>) -> Result<()> {
        if let Some(asked) = asked {
            require(screen(asked)? == self.screen, "screen_mismatch")?;
        }
        self.idle()?;
        self.members.insert(dir.into(), None);
        self.advance();
        Ok(())
    }
    pub(crate) fn advance(&mut self) {
        self.revision = self.revision.saturating_add(1);
    }
    pub(crate) fn activate(&mut self) -> Result<()> {
        self.idle()?;
        self.advance();
        self.focus = self.revision;
        Ok(())
    }
    /// Refuse AI input, activation and focus while a HUMAN lease holds the display.
    pub(crate) fn idle(&self) -> Result<()> {
        require(self.revision != u64::MAX, "epoch_exhausted")?;
        require(self.input.is_none(), "custody_unavailable")
    }
    /// Hold display-wide input for one HUMAN lease.
    pub(crate) fn take(&mut self, lease: &str) -> Result<()> {
        self.idle()?;
        self.input = Some(lease.into());
        self.advance();
        Ok(())
    }
    /// Release input only to the lease that holds it.
    pub(crate) fn give(&mut self, lease: &str) {
        if self.input.as_deref() == Some(lease) {
            self.input = None;
            self.advance();
        }
    }
    /// Whether a single session lives on this display.
    pub(crate) fn alone(&self) -> bool {
        self.members.len() < 2
    }
    pub(crate) fn owns(&self, pid: u32) -> bool {
        self.members.values().flatten().any(|&g| member(pid, g))
    }
}

/// A new private display with this screen, or a member's display.
pub(crate) enum Seat<'a> {
    New(String),
    Join(Display, Option<&'a str>),
}

struct Program {
    display: Option<Display>,
    exchange: Option<fs::File>,
    /// Host adoptees before launch; any later one escaped.
    baseline: BTreeSet<(i32, u64)>,
    escaped: Vec<(i32, u64)>,
    /// The launched app group, which receives the close notification and TERM grace.
    app: Option<Pid>,
    /// The display release receipt, kept until every other custody is proved gone.
    released: Option<Value>,
}

impl Program {
    fn new(display: Option<Display>, baseline: BTreeSet<(i32, u64)>) -> Self {
        Self {
            display,
            exchange: None,
            baseline,
            escaped: vec![],
            app: None,
            released: None,
        }
    }
}

/// Whether a window-owning PID belongs to an app: it is in the recorded group, or below the
/// process that leads it. A program's first process leads all that a launcher ever starts. This
/// process started every session, so that its own tree tells none of them apart.
pub(crate) fn member(pid: u32, group: Pid) -> bool {
    let leader = group.as_raw_pid() as u32;
    owned_profile_process(pid, group).is_ok()
        || leader != std::process::id()
            && x11::start(leader).is_ok_and(|birth| x11::descends_from(pid, (leader, birth)))
}

/// Every live process below `root`. A process that has ended and waits for its parent is none.
fn descendants(root: Pid) -> Vec<Pid> {
    let mut found: Vec<Pid> = vec![];
    let mut todo = vec![root];
    while let Some(pid) = todo.pop() {
        let children = process_children(&process_path(pid.as_raw_pid() as u32)).unwrap_or_default();
        todo.extend(children.iter().filter(|child| !found.contains(child)));
        found.extend(children);
    }
    found.retain(|pid| {
        stat_field::<char>(pid, 0).is_some_and(|state| {
            !matches!(state, 'Z' | 'X') || stat_field::<u32>(pid, 17).is_some_and(|n| n > 1)
        })
    });
    found
}

/// Signal every process below `root`. The handle pins each one before its place is read again.
fn signal_tree(root: Pid, signal: Signal) -> bool {
    let mut sent = false;
    for pid in descendants(root) {
        if let Ok(handle) = pidfd_open(pid, PidfdFlags::empty())
            && member(pid.as_raw_pid() as u32, root)
        {
            sent |= pidfd_send_signal(&handle, signal).is_ok();
        }
    }
    sent
}

/// The guard of this resident, and where a process of the session tells it its number.
static GUARD: std::sync::OnceLock<(Pid, UnixStream)> = std::sync::OnceLock::new();

/// Leave a guard beside this process, before its first thread. Their line closes when this
/// process ends, in whatever way. Then the guard ends what the session still has. Until then it
/// waits in one read.
pub fn leave_guard(socket: &Path, work: &Path) -> Result<()> {
    let (mut line, report) = UnixStream::pair()?;
    // The pipes of Chrome take 3 and 4 in a child, so this end moves out of their way.
    let report = UnixStream::from(rustix::io::fcntl_dupfd_cloexec(report, 5)?);
    // SAFETY: this process has one thread, so the child can go on like any other process. The
    // reservation of the display at 0 stays with the resident alone.
    unsafe {
        match libc::fork() {
            0 => drop(report),
            pid => {
                let guard = Pid::from_raw(pid.max(0)).ok_or_else(io::Error::last_os_error)?;
                let _ = GUARD.set((guard, report));
                return Ok(());
            }
        }
        libc::setsid();
        libc::prctl(libc::PR_SET_NAME, c"standpoint-end".as_ptr());
        libc::dup2(line.as_raw_fd(), 0);
    }
    let (mut started, mut pid) = (vec![], [0; 4]);
    while line.read_exact(&mut pid).is_ok() {
        let pid = Pid::from_raw(i32::from_ne_bytes(pid));
        started.extend(pid.and_then(|p| Some((p, pidfd_open(p, PidfdFlags::empty()).ok()?))));
    }
    let (began, now, mut asked) = (Instant::now(), Default::default(), false);
    while began.elapsed() < Duration::from_secs(4) {
        started.retain(|(_, h)| poll(&mut [PollFd::new(h, PollFlags::IN)], Some(&now)) != Ok(1));
        if started.is_empty() {
            break;
        }
        let late = began.elapsed() > Duration::from_millis(1500);
        let signal = if late { Signal::KILL } else { Signal::TERM };
        for &(root, _) in started.iter().filter(|_| late || !asked) {
            // The first process of a program adopts what its children leave, so it goes last.
            if !signal_tree(root, signal) || !late {
                let _ = kill_process_group(root, signal);
            }
        }
        asked = true;
        thread::sleep(Duration::from_millis(20));
    }
    // The journal of the actions has the texts that were typed.
    for entry in fs::read_dir(work).into_iter().flatten().flatten() {
        let name = entry.file_name();
        if name.as_bytes().starts_with(b"act-") || name.as_bytes().starts_with(b".stage-") {
            let _ = fs::remove_file(entry.path());
        }
    }
    // A resident that ends by itself has removed its socket.
    if fs::remove_file(socket).is_ok() {
        let _ = socket.parent().map(fs::remove_dir);
    }
    std::process::exit(0)
}

/// The session is over. The guard ends what is still there and goes before this process does.
pub fn dismiss_guard() {
    if let Some((guard, line)) = GUARD.get() {
        let _ = line.shutdown(std::net::Shutdown::Both);
        let _ = waitid(WaitId::Pid(*guard), WaitIdOptions::EXITED);
    }
}

/// Have the child tell the guard its number before it becomes another program.
fn guarded(cmd: &mut Command) {
    let Some(line) = GUARD.get().map(|(_, line)| line.as_raw_fd()) else {
        return;
    };
    // SAFETY: both calls are safe between fork and exec, and the line stays open.
    unsafe {
        cmd.pre_exec(move || {
            let pid = libc::getpid();
            libc::send(line, (&raw const pid).cast(), 4, libc::MSG_NOSIGNAL);
            Ok(())
        });
    }
}

/// Start a program below a first process of its own. That process adopts what a launcher
/// detaches or forgets, starts the services that the private bus asks for, and ends when nothing
/// is left, with the exit of the program. So the tree below it is the session.
fn below_first_process(
    cmd: &mut Command,
    entry: &Path,
    text: bool,
    services: Option<(Vec<String>, fs::File)>,
    privileges: bool,
) -> Result<()> {
    use nix::libc;

    /// The words of a command as the kernel reads them. Only its methods lead to the pointers,
    /// so that a closure takes the words along.
    struct Words {
        _words: Vec<std::ffi::CString>,
        pointers: Vec<usize>,
    }
    impl Words {
        fn new(words: Vec<Vec<u8>>) -> Result<Self> {
            let words: Vec<_> = words
                .into_iter()
                .map(std::ffi::CString::new)
                .collect::<std::result::Result<_, _>>()
                .map_err(|_| Fault::refuse("invalid_arguments"))?;
            let pointers = words.iter().map(|word| word.as_ptr() as usize);
            Ok(Self {
                pointers: pointers.chain([0]).collect(),
                _words: words,
            })
        }
        fn first(&self) -> *const libc::c_char {
            self.pointers[0] as *const _
        }
        fn all(&self) -> *const *const libc::c_char {
            self.pointers.as_ptr().cast()
        }
    }
    let bytes = |word: &std::ffi::OsStr| word.as_bytes().to_vec();
    let program = Words::new(vec![bytes(cmd.get_program())])?;
    let argv = std::iter::once(bytes(entry.as_os_str())).chain(cmd.get_args().map(bytes));
    let argv = Words::new(argv.collect())?;
    let environment = cmd
        .get_envs()
        .filter_map(|(key, value)| Some([key.as_bytes(), value?.as_bytes()].join(&b'=')));
    let environment = Words::new(environment.collect())?;
    let (services, requests) = services.unzip();
    let services = services
        .unwrap_or_default()
        .into_iter()
        .map(|exec| {
            Words::new(
                ["/bin/sh", "-c", &format!("exec {exec}")]
                    .map(Vec::from)
                    .into(),
            )
        })
        .collect::<Result<Vec<_>>>()?;

    let last = io::Error::last_os_error;
    // SAFETY: between fork and exec only async-signal-safe calls run, on memory that was built
    // before the fork and that this closure owns.
    unsafe {
        let run = move |program: &Words, argv: &Words, signals: &libc::sigset_t| {
            // Nothing outlives the first process. Unless the operator asked for it, nothing gains
            // rights that this account lacks: a set-user-ID file runs without them.
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
            libc::sigprocmask(libc::SIG_SETMASK, signals, std::ptr::null_mut());
            libc::execve(program.first(), argv.all(), environment.all());
        };
        let first = move || {
            let mut all = std::mem::zeroed::<libc::sigset_t>();
            let mut signals = std::mem::zeroed::<libc::sigset_t>();
            libc::sigfillset(&mut all);
            if libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1) < 0
                || !privileges && libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) < 0
                || libc::sigprocmask(libc::SIG_BLOCK, &all, &mut signals) < 0
            {
                return Err(last());
            }
            let main = libc::fork();
            if main < 0 {
                return Err(last());
            }
            if main == 0 {
                run(&program, &argv, &signals);
                let error = last();
                // The caller's own exec hands a file without an interpreter line to a shell.
                return if text && error.raw_os_error() == Some(libc::ENOEXEC) {
                    Ok(())
                } else {
                    Err(error)
                };
            }
            // The exec pipe of the caller, its sockets and its displays stay out of here.
            libc::prctl(libc::PR_SET_NAME, c"standpoint-init".as_ptr());
            libc::dup2(requests.as_ref().map_or(-1, |file| file.as_raw_fd()), 0);
            libc::syscall(
                libc::SYS_close_range,
                u32::from(requests.is_some()),
                u32::MAX,
                0,
            );
            let events = libc::signalfd(-1, &all, libc::SFD_NONBLOCK);
            let mut watched =
                [requests.as_ref().map_or(-1, |_| 0), events].map(|fd| libc::pollfd {
                    fd,
                    events: libc::POLLIN,
                    revents: 0,
                });
            let (mut exit, mut live, mut service) = (0, true, 0);
            loop {
                let mut status = 0;
                match libc::waitpid(-1, &mut status, libc::WNOHANG) {
                    0 => (),
                    -1 => break,
                    pid => {
                        if pid == main {
                            (exit, live) = (status, false);
                        }
                        continue;
                    }
                }
                libc::poll(watched.as_mut_ptr(), 2, -1);
                let mut event = std::mem::zeroed::<libc::signalfd_siginfo>();
                let size = std::mem::size_of_val(&event);
                while libc::read(events, (&raw mut event).cast(), size) == size as isize {
                    // A signal for the program can only name the process that leads its group.
                    if live && event.ssi_signo != libc::SIGCHLD as u32 {
                        libc::kill(main, event.ssi_signo as i32);
                    }
                }
                let mut byte = 0_u8;
                while watched[0].fd == 0 && libc::read(0, (&raw mut byte).cast(), 1) == 1 {
                    if byte.is_ascii_digit() {
                        service = service * 10 % 1000 + usize::from(byte - b'0');
                    } else if let Some(argv) =
                        services.get(std::mem::take(&mut service).wrapping_sub(1))
                        && libc::fork() == 0
                    {
                        // A service has nothing of ours, and nobody reads what it writes.
                        libc::syscall(libc::SYS_close_range, 0, u32::MAX, 0);
                        for _ in 0..3 {
                            libc::open(c"/dev/null".as_ptr(), libc::O_RDWR);
                        }
                        run(argv, argv, &signals);
                        libc::_exit(127);
                    }
                }
            }
            if libc::WIFSIGNALED(exit) {
                // End as the program did, without a core file of the caller's memory.
                let none = libc::rlimit {
                    rlim_cur: 0,
                    rlim_max: 0,
                };
                libc::setrlimit(libc::RLIMIT_CORE, &none);
                libc::signal(libc::WTERMSIG(exit), libc::SIG_DFL);
                libc::sigprocmask(libc::SIG_UNBLOCK, &all, std::ptr::null_mut());
                libc::kill(libc::getpid(), libc::WTERMSIG(exit));
            }
            libc::_exit(libc::WEXITSTATUS(exit))
        };
        cmd.pre_exec(first);
    }
    Ok(())
}

async fn private_bus_stream(
    socket: &Path,
    bus: (u32, u64),
    reason: &str,
) -> Result<tokio::net::UnixStream> {
    let stream = tokio::net::UnixStream::connect(socket).await?;
    let peer = stream.peer_cred()?;
    require(
        peer.uid() == getuid().as_raw()
            && peer.pid() == i32::try_from(bus.0).ok()
            && x11::start(bus.0)? == bus.1,
        reason,
    )?;
    Ok(stream)
}

struct AccessibilityBus(String);

#[zbus::interface(name = "org.a11y.Bus")]
impl AccessibilityBus {
    fn get_address(&self) -> &str {
        &self.0
    }
}

struct AccessibilityStatus;

#[zbus::interface(name = "org.a11y.Status")]
impl AccessibilityStatus {
    #[zbus(property)]
    fn is_enabled(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn screen_reader_enabled(&self) -> bool {
        false
    }
}

fn publish_accessibility_bus(
    access: &ProgramAccess,
    address: &str,
    deadline: Instant,
) -> Result<(zbus::Connection, tokio::runtime::Runtime)> {
    const UNAVAILABLE: &str = "ax_discovery_unavailable";
    const PATH: &str = "/org/a11y/bus";
    let until = deadline.min(Instant::now() + startup_span(4.0));
    in_time(until, UNAVAILABLE)?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()?;
    let connection = runtime.block_on(async {
        tokio::time::timeout_at(until.into(), async {
            let stream = private_bus_stream(&access.socket, access.bus, UNAVAILABLE).await?;
            // Both discovery and the explicit AT-SPI address lead to the verified registry.
            zbus::connection::Builder::unix_stream(stream)
                .auth_mechanism(zbus::AuthMechanism::External)
                .serve_at(PATH, AccessibilityBus(address.to_owned()))
                .and_then(|builder| builder.serve_at(PATH, AccessibilityStatus))
                .and_then(|builder| builder.name("org.a11y.Bus"))
                .map_err(Fault::runtime)?
                .build()
                .await
                .map_err(Fault::runtime)
        })
        .await
        .map_err(|_| Fault::refuse(UNAVAILABLE))?
    })?;
    Ok((connection, runtime))
}

/// A cleared environment: private HOME and XDG trees, the display, no system bus.
/// Same-UID private state is isolation, not a sandbox.
fn private_env<'a>(
    cmd: &'a mut Command,
    home: &Path,
    display: &str,
    auth: &Path,
) -> &'a mut Command {
    cmd.env_clear()
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_DATA_HOME", home.join(".local/share"))
        .env("XDG_CACHE_HOME", home.join(".cache"))
        .env("XDG_STATE_HOME", home.join(".local/state"))
        .env("XDG_RUNTIME_DIR", home)
        .env("TMPDIR", home)
        .env("PATH", "/usr/bin:/bin")
        .env("LANG", "C.UTF-8")
        .env("DISPLAY", display)
        .env("XAUTHORITY", auth)
        .env("GDK_BACKEND", "x11")
        .env("DBUS_SYSTEM_BUS_ADDRESS", "disabled:")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
}

fn seed_fontconfig_cache(home: &Path, target: &fs::File, deadline: Instant) -> io::Result<()> {
    const FILES: usize = 64;
    const BYTES: u64 = 16 * 1024 * 1024;
    let until = deadline.min(Instant::now() + Duration::from_secs(1));
    if Instant::now() >= until {
        return Ok(());
    }
    let dir_flags = fd::OFlags::RDONLY | fd::OFlags::DIRECTORY | fd::OFlags::CLOEXEC;
    let file_flags = fd::OFlags::NOFOLLOW | fd::OFlags::NONBLOCK | fd::OFlags::CLOEXEC;
    let private = fd::Mode::RUSR | fd::Mode::WUSR;
    let verified = |m: &fs::Metadata| m.uid() == getuid().as_raw() && m.mode() & 0o022 == 0;
    if !home.is_absolute()
        || home
            .components()
            .any(|c| c == std::path::Component::ParentDir)
    {
        return Ok(());
    }
    let source = fs::File::from(fd::openat2(
        fd::CWD,
        home.join(".cache/fontconfig"),
        dir_flags,
        fd::Mode::empty(),
        fd::ResolveFlags::NO_SYMLINKS,
    )?);
    if !verified(&source.metadata()?) {
        return Ok(());
    }
    let mut target = target.try_clone()?;
    for name in [c".cache", c"fontconfig"] {
        if Instant::now() >= until {
            return Ok(());
        }
        match fd::mkdirat(&target, name, private | fd::Mode::XUSR) {
            Ok(()) | Err(Errno::EXIST) => (),
            Err(error) => return Err(error.into()),
        }
        target = fd::openat(
            &target,
            name,
            dir_flags | fd::OFlags::NOFOLLOW,
            fd::Mode::empty(),
        )?
        .into();
        if !verified(&target.metadata()?) {
            return Ok(());
        }
    }
    let (mut files, mut bytes) = (0, 0);
    for entry in fd::Dir::read_from(&source)?.take(4 * FILES) {
        if Instant::now() >= until || files == FILES || bytes == BYTES {
            break;
        }
        let entry = entry?;
        let name = entry.file_name();
        if !name
            .to_str()
            .ok()
            .and_then(|n| n.rsplit_once(".cache-"))
            .is_some_and(|(stem, suffix)| {
                !stem.is_empty() && !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit())
            })
            || entry.file_type() != fd::FileType::RegularFile
        {
            continue;
        }
        let input = match fd::openat(
            &source,
            name,
            fd::OFlags::RDONLY | file_flags,
            fd::Mode::empty(),
        ) {
            Ok(input) => fs::File::from(input),
            Err(_) => continue,
        };
        let before = input.metadata()?;
        if !before.is_file()
            || !verified(&before)
            || before.nlink() != 1
            || before.len() > BYTES - bytes
        {
            continue;
        }
        let Ok(output) = fd::openat(
            &target,
            name,
            fd::OFlags::WRONLY | fd::OFlags::CREATE | fd::OFlags::EXCL | file_flags,
            private,
        ) else {
            continue;
        };
        files += 1;
        bytes += before.len();
        let mut remaining = before.len();
        let mut output = fs::File::from(output);
        while remaining > 0 && Instant::now() < until {
            match io::copy(&mut (&input).take(remaining.min(64 * 1024)), &mut output) {
                Ok(n) if n > 0 => remaining -= n,
                _ => break,
            }
        }
        if remaining != 0
            || Instant::now() >= until
            || !input.metadata().is_ok_and(|after| {
                (after.len(), after.ctime(), after.ctime_nsec())
                    == (before.len(), before.ctime(), before.ctime_nsec())
            })
        {
            fd::unlinkat(&target, name, fd::AtFlags::empty())?;
        }
    }
    Ok(())
}

fn program_env(cmd: &mut Command, bus: &str, accessibility: bool) {
    // Keep desktop helpers inside the owned app group.
    cmd.env("GIO_USE_VFS", "local")
        .env("GTK_USE_PORTAL", "0")
        .env("GSETTINGS_BACKEND", "keyfile");
    if accessibility {
        cmd.env("AT_SPI_BUS_ADDRESS", bus);
    } else {
        cmd.env("NO_AT_BRIDGE", "1");
    }
}

/// Host children outside every launched group and the host's own, as (pid, birth,
/// zombie). Unreadable evidence leaves the census unproved.
fn adoptees() -> Result<Vec<(i32, u64, bool)>> {
    let launched = LAUNCHED.lock().map_err(Fault::cleanup)?;
    let own = getpgrp().as_raw_pid();
    let mut found = vec![];
    for pid in host_children().map_err(Fault::cleanup)? {
        let stat = fs::read_to_string(format!("/proc/{pid}/stat"));
        #[cfg(test)]
        let stat = gte_census_stat(pid, stat);
        let Some(stat) = existing(stat).map_err(Fault::cleanup)? else {
            continue;
        };
        let f: Vec<_> = stat
            .rsplit_once(')')
            .map_or(vec![], |(_, s)| s.split_whitespace().collect());
        match (
            f.first(),
            f.get(2).and_then(|g| g.parse::<i32>().ok()),
            f.get(19).and_then(|t| t.parse::<u64>().ok()),
        ) {
            (Some(&state), Some(pgid), Some(start)) => {
                if pgid != own && !launched.contains(&pgid) {
                    found.push((pid.as_raw_pid(), start, state == "Z"));
                }
            }
            _ => return Err(Fault::cleanup(format!("host child {pid} unproved"))),
        }
    }
    Ok(found)
}

/// Census host adoptees after the groups drained. One outside `baseline` escaped, whatever
/// its environment; only a recorded, exited escapee is reaped, by identity.
fn census(baseline: &BTreeSet<(i32, u64)>, escaped: &mut Vec<(i32, u64)>) -> Result<()> {
    let found = adoptees()?;
    // The pidfd pins the escapee before its birth is rechecked.
    let reap =
        |pid: i32, start| match Pid::from_raw(pid).map(|p| pidfd_open(p, PidfdFlags::empty())) {
            Some(Ok(handle)) => {
                let options = WaitIdOptions::EXITED | WaitIdOptions::NOHANG;
                x11::start(pid as u32).ok() == Some(start)
                    && matches!(
                        waitid(WaitId::PidFd(handle.as_fd()), options),
                        Ok(Some(_)) | Err(Errno::CHILD)
                    )
            }
            Some(Err(Errno::SRCH)) => true,
            _ => false,
        };
    *escaped = found
        .into_iter()
        .filter(|&(pid, start, zombie)| {
            !baseline.contains(&(pid, start))
                && !(zombie && escaped.contains(&(pid, start)) && reap(pid, start))
        })
        .map(|(pid, start, _)| (pid, start))
        .collect();
    if escaped.is_empty() {
        return Ok(());
    }
    Err(Fault::cleanup(format!("escaped children {escaped:?}")))
}

struct SourceAccess {
    source: profile::SourceIdentity,
    samples: u64,
    peak: Option<u64>,
    complete: bool,
    clone_argv: Option<bool>,
}

impl SourceAccess {
    fn new(source: profile::SourceIdentity) -> Self {
        Self {
            source,
            samples: 0,
            peak: None,
            complete: true,
            clone_argv: None,
        }
    }

    fn receipt(&self) -> Value {
        json!({
            "user_data_dir_is_clone": self.clone_argv,
            "samples": self.samples,
            "source_fd_count": self.peak.filter(|&peak| peak > 0 || self.complete),
            "scan_complete": self.samples > 0 && self.complete,
        })
    }
}

/// The owned browser's keyring route: one filtering proxy from a private instance socket to
/// the caller's session bus, open to `org.freedesktop.secrets` alone. The product only asks
/// the bus which names exist, never calls the keyring, and keeps two counts of the proxy log.
const SECRETS: &str = "org.freedesktop.secrets";
// As short as the instance's own bus socket name, so any directory fitting one fits both.
const SECRETS_SOCKET: &str = "bus";
const DB: &str = "org.freedesktop.DBus";

#[derive(Default)]
struct SecretsCalls {
    /// Calls passed on to the keyring service.
    keyring: u64,
    /// Messages stopped for a destination outside the scope.
    refused: u64,
    /// The keyring owner's unique name as the bus last told it; never written to a receipt.
    owner: Option<String>,
}

struct SecretsProxy {
    pid: u32,
    start: Option<u64>,
    socket: PathBuf,
    socket_pending: bool,
}

#[derive(Default)]
struct Secrets {
    /// The caller's session bus, until the proxy is up.
    upstream: Option<String>,
    /// The proxy holding the route, or that held it until a failed check.
    proxy: Option<SecretsProxy>,
    image: Option<FileIdentity>,
    calls: Arc<Mutex<SecretsCalls>>,
    reason: Option<&'static str>,
    /// The password store named to Chrome.
    store: Option<&'static str>,
    /// Whether the keyring had an owner when the bus was last asked.
    owner: Option<bool>,
    /// Whether the proxy then showed only the scope's names.
    proved: Option<bool>,
    granted: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum Route {
    Granted,
    Failed(&'static str),
}

pub(crate) fn bus_address(socket: &Path) -> String {
    let mut address = String::from("unix:path=");
    for &byte in socket.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"-_/.\\*".contains(&byte) {
            address.push(char::from(byte));
        } else {
            address.push_str(&format!("%{byte:02x}"));
        }
    }
    address
}

/// Only one session bus Unix socket, `unix:path=/…` with an optional GUID, may be forwarded to.
fn session_bus(address: &str) -> bool {
    let Some(rest) = address.strip_prefix("unix:path=") else {
        return false;
    };
    let (path, tail) = rest.split_once(',').unwrap_or((rest, ""));
    !address.contains(['\0', ';'])
        && !path.contains(',')
        && Path::new(path).is_absolute()
        && path.len() < 104
        && (tail.is_empty()
            || tail.strip_prefix("guid=").is_some_and(|guid| {
                guid.len() == 32 && guid.bytes().all(|byte| byte.is_ascii_hexdigit())
            }))
}

/// Questions to a bus socket in the documented wire format: the greeting, then one call at a time.
struct BusAsk {
    stream: std::os::unix::net::UnixStream,
    serial: u32,
    until: Instant,
}

enum Answer {
    Body(Vec<u8>),
    Error(String),
}

const NO_OWNER: &str = "org.freedesktop.DBus.Error.NameHasNoOwner";

impl BusAsk {
    fn connect(socket: &Path, until: Instant) -> Result<Self> {
        Self::remaining(until)?;
        crate::ipc::endpoint(socket)?;
        let m = fs::symlink_metadata(socket)?;
        require(
            m.file_type().is_socket() && m.uid() == getuid().as_raw(),
            "invalid_secrets_socket",
        )?;
        let mut ask = Self {
            stream: crate::ipc::connect_local(socket)?,
            serial: 0,
            until,
        };
        // The UID check also covers a kernel-reported PID of zero.
        require(
            getsockopt(&ask.stream, PeerCredentials)
                .map_err(Fault::runtime)?
                .uid()
                == getuid().as_raw(),
            "secrets_peer_mismatch",
        )?;
        // The bus authenticates the kernel-reported peer.
        let uid = getuid().as_raw().to_string();
        let hex: String = uid.bytes().map(|byte| format!("{byte:02x}")).collect();
        write!(ask, "\0AUTH EXTERNAL {hex}\r\n")?;
        let consent = ask.line(until)?;
        require(consent.starts_with("OK "), "secrets_bus_refused")?;
        // The bus may send its identity after consent.
        let _ = ask.line(until.min(Instant::now() + Duration::from_millis(50)));
        ask.write_all(b"BEGIN\r\n")?;
        Ok(ask)
    }

    fn remaining(until: Instant) -> io::Result<Duration> {
        until
            .checked_duration_since(Instant::now())
            .filter(|left| !left.is_zero())
            .ok_or_else(|| io::ErrorKind::TimedOut.into())
    }

    fn line(&mut self, until: Instant) -> Result<String> {
        let mut line = Vec::new();
        loop {
            let mut byte = [0u8; 1];
            self.stream
                .set_read_timeout(Some(Self::remaining(until)?))?;
            match self.stream.read(&mut byte) {
                Ok(0) => break,
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e.into()),
            }
            if byte[0] == b'\n' {
                break;
            }
            require(line.len() < 256, "invalid_bus_message")?;
            line.push(byte[0]);
        }
        Ok(String::from_utf8_lossy(&line)
            .trim_end_matches('\r')
            .to_owned())
    }

    /// A bus daemon method call with `body` marshalled under `signature`.
    fn call(&mut self, member: &str, signature: &str, body: &[u8]) -> Result<Answer> {
        // Each field is padded to eight bytes; the array ends with its last field.
        let (mut fields, mut end) = (Vec::new(), 0);
        let mut field = |code: u8, kind: u8, value: &[u8]| {
            fields.extend([code, 1, kind, 0]);
            // A string or path is four-byte aligned with a u32 length; a signature has a u8 one.
            while kind != b'g' && fields.len() % 4 != 0 {
                fields.push(0);
            }
            if kind == b'g' {
                fields.push(value.len() as u8);
            } else {
                fields.extend((value.len() as u32).to_le_bytes());
            }
            fields.extend(value);
            fields.push(0);
            end = fields.len();
            while fields.len() % 8 != 0 {
                fields.push(0);
            }
        };
        field(1, b'o', b"/org/freedesktop/DBus");
        field(6, b's', DB.as_bytes());
        field(2, b's', DB.as_bytes());
        field(3, b's', member.as_bytes());
        if !signature.is_empty() {
            field(8, b'g', signature.as_bytes());
        }
        self.serial += 1;
        let mut message = vec![b'l', 1, 0, 1];
        message.extend((body.len() as u32).to_le_bytes());
        message.extend(self.serial.to_le_bytes());
        message.extend((end as u32).to_le_bytes());
        message.extend(&fields[..end]);
        while message.len() % 8 != 0 {
            message.push(0);
        }
        // No padding after the body: it would read as the next message.
        message.extend(body);
        self.write_all(&message)?;
        // Skip the bus's own signals; return only this call's answer.
        let serial = self.serial;
        loop {
            let (reply, answer) = self.answer()?;
            if reply == Some(serial) {
                return Ok(answer);
            }
        }
    }

    /// One message: the call it answers, if any, and its answer.
    fn answer(&mut self) -> Result<(Option<u32>, Answer)> {
        let invalid = || Fault::refuse("invalid_bus_message");
        let mut message = [0u8; 16].to_vec();
        self.read_exact(&mut message[..16])?;
        let (body_len, fields_len) = (
            word(&message, 4).ok_or_else(invalid)? as usize,
            word(&message, 12).ok_or_else(invalid)? as usize,
        );
        require(
            message[0] == b'l' && message[3] == 1 && body_len <= 1 << 20 && fields_len <= 1 << 16,
            "invalid_bus_message",
        )?;
        // The header ends on an eight-byte boundary.
        let header = (16 + fields_len).div_ceil(8) * 8;
        message.resize(header + body_len, 0);
        self.read_exact(&mut message[16..])?;
        let (mut at, mut reply, mut error) = (16, None, None);
        while at + 2 < 16 + fields_len && message[at] != 0 {
            let code = message[at];
            // A field is a code, a one-type signature and its value.
            require(
                message.get(at + 1) == Some(&1) && message.get(at + 3) == Some(&0),
                "invalid_bus_message",
            )?;
            let kind = message[at + 2];
            at += 4;
            match kind {
                b's' | b'o' => {
                    at += (4 - at % 4) % 4;
                    let size = word(&message, at).ok_or_else(invalid)?;
                    require(
                        size < 256 && at + 5 + size as usize <= message.len(),
                        "invalid_bus_message",
                    )?;
                    let size = size as usize;
                    let value =
                        String::from_utf8_lossy(&message[at + 4..at + 4 + size]).into_owned();
                    at += 5 + size;
                    if code == 4 {
                        error = Some(value);
                    }
                }
                b'u' => {
                    at += (4 - at % 4) % 4;
                    if code == 5 {
                        reply = word(&message, at);
                    }
                    at += 4;
                }
                b'g' => {
                    let end = message[at..]
                        .iter()
                        .position(|&byte| byte == 0)
                        .unwrap_or(0);
                    at += end + 1;
                }
                _ => return Err(invalid()),
            }
            at += (8 - at % 8) % 8;
        }
        // Body offsets count from the body's start.
        let body = message[header..].to_vec();
        Ok((reply, error.map_or(Answer::Body(body), Answer::Error)))
    }
}

/// The little-endian u32 at `at`, if present.
fn word(bytes: &[u8], at: usize) -> Option<u32> {
    bytes
        .get(at..at + 4)
        .and_then(|word| word.try_into().ok())
        .map(u32::from_le_bytes)
}

/// A body's single string.
fn text(body: &[u8]) -> Result<String> {
    let size = word(body, 0).unwrap_or(u32::MAX);
    // The body may end with padding.
    require(
        size < 256 && body.len() >= 5 + size as usize && body[4 + size as usize] == 0,
        "invalid_bus_message",
    )?;
    let size = size as usize;
    Ok(String::from_utf8_lossy(&body[4..4 + size]).into_owned())
}

/// A body's string array.
fn texts(body: &[u8]) -> Result<Vec<String>> {
    let end = 4 + word(body, 0).unwrap_or(u32::MAX) as usize;
    require(end <= body.len(), "invalid_bus_message")?;
    let (mut at, mut names) = (4, Vec::new());
    while at < end {
        // A name never starts with zero; padding does.
        while at < end && body[at] == 0 {
            at += 1;
        }
        require(at + 5 <= end, "invalid_bus_message")?;
        let size = word(body, at).unwrap_or(u32::MAX);
        require(
            size < 256 && at + 5 + size as usize <= end,
            "invalid_bus_message",
        )?;
        let size = size as usize;
        names.push(String::from_utf8_lossy(&body[at + 4..at + 4 + size]).into_owned());
        at += 5 + size;
    }
    require(!names.is_empty(), "invalid_bus_message")?;
    Ok(names)
}

impl Read for BusAsk {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.stream
            .set_read_timeout(Some(Self::remaining(self.until)?))?;
        self.stream.read(buf)
    }
}

impl Write for BusAsk {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.stream
            .set_write_timeout(Some(Self::remaining(self.until)?))?;
        self.stream.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

fn text_body(value: &str) -> Vec<u8> {
    let mut body = (value.len() as u32).to_le_bytes().to_vec();
    body.extend(value.bytes());
    body.push(0);
    body
}

/// Ask the bus daemon behind the route (never the keyring) for the keyring owner's unique
/// name and whether the proxy shows only the scope's names.
fn names_behind(socket: &Path, until: Instant) -> Result<(Option<String>, bool)> {
    let refused = || Fault::refuse("secrets_bus_refused");
    let mut ask = BusAsk::connect(socket, until)?;
    let me = match ask.call("Hello", "", &[])? {
        Answer::Body(body) => text(&body)?,
        Answer::Error(_) => return Err(refused()),
    };
    // The later list proves the stream stayed aligned past this call's body.
    let owner = match ask.call("GetNameOwner", "s", &text_body(SECRETS))? {
        Answer::Body(body) => Some(text(&body)?),
        Answer::Error(name) if name == NO_OWNER => None,
        Answer::Error(_) => return Err(refused()),
    };
    let listed = match ask.call("ListNames", "", &[])? {
        Answer::Body(body) => texts(&body)?,
        Answer::Error(_) => return Err(refused()),
    };
    let scope =
        |name: &str| matches!(name, DB | SECRETS) || name == me || owner.as_deref() == Some(name);
    let scoped = listed.len() <= 256 && listed.iter().all(|name| scope(name));
    Ok((owner, scoped))
}

/// Split `bytes` at the first `separator`.
fn cut<'a>(bytes: &'a [u8], separator: &[u8]) -> Option<(&'a [u8], &'a [u8])> {
    let at = bytes
        .windows(separator.len())
        .position(|window| window == separator)?;
    Some((&bytes[..at], &bytes[at + separator.len()..]))
}

/// Count the proxy's output on one pipe without keeping it.
fn tally(mut pipe: impl Read, calls: Arc<Mutex<SecretsCalls>>) {
    let (mut line, mut buffer, mut signal) = (Vec::new(), [0u8; 4096], false);
    loop {
        let read = match pipe.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        for &byte in &buffer[..read] {
            if byte == b'\n' {
                account(&line, &mut signal, &calls);
                line.clear();
            } else if line.len() < 4096 {
                line.push(byte);
            }
        }
    }
    account(&line, &mut signal, &calls);
}

/// One proxy log line, in order; `signal` marks a preceding bus-to-browser signal line.
///
/// A browser call `C7: -> <destination> call <iface>.<member> at <path>` reached the keyring
/// when its destination is the scope's name or the owner's unique name. A stopped call logs
/// the same way, then `Filtering message …` and/or `*HIDDEN* (ping)`, and the proxy answers
/// it itself: `B4: <- (no sender) return from C7`; each such answer counts one refusal. A
/// signal not passed on is followed by `*FILTERED IN*`. Nothing else is kept.
fn account(line: &[u8], signal: &mut bool, calls: &Arc<Mutex<SecretsCalls>>) {
    let Ok(mut calls) = calls.lock() else {
        return;
    };
    // `C7: -> <destination> call …`
    let call = cut(line, b" -> ").and_then(|(_, rest)| cut(rest, b" "));
    if let Some((name, kind)) = call
        && kind.starts_with(b"call")
    {
        calls.keyring += u64::from(
            name == SECRETS.as_bytes()
                || calls
                    .owner
                    .as_deref()
                    .is_some_and(|owner| owner.as_bytes() == name),
        );
    }
    // `B4: <- <sender> return|signal …`: only the proxy's own answers lack a sender.
    let (unsent, kind) = cut(line, b" <- ")
        .map(|(_, rest)| match rest.strip_prefix(b"(no sender) ") {
            Some(kind) => (true, Some(kind)),
            None => (false, cut(rest, b" ").map(|(_, kind)| kind)),
        })
        .unwrap_or((false, None));
    let stopped = unsent && kind.is_some_and(|kind| kind.starts_with(b"return"));
    let filtered = *signal && line == b"*FILTERED IN*";
    *signal = kind.is_some_and(|kind| kind.starts_with(b"signal"));
    calls.refused += u64::from(stopped || filtered);
}

fn process_path(pid: u32) -> PathBuf {
    PathBuf::from(format!("/proc/{pid}"))
}

/// Read only fd metadata of a witnessed process; hits survive fds vanishing mid-sample.
fn source_fds(source: &profile::SourceIdentity, pid: u32, birth: u64) -> (u64, bool) {
    if x11::start(pid).ok() != Some(birth) {
        return (0, false);
    }
    let Ok(fds) = fs::read_dir(process_path(pid).join("fd")) else {
        return (0, false);
    };
    let mut count = 0;
    let mut complete = true;
    for fd in fds {
        let Ok(fd) = fd else {
            complete = false;
            continue;
        };
        let path = fd.path();
        let target = fs::read_link(&path);
        let meta = fs::metadata(&path);
        if target.as_ref().is_ok_and(|target| {
            let bytes = target.as_os_str().as_bytes();
            let target = Path::new(std::ffi::OsStr::from_bytes(
                bytes.strip_suffix(b" (deleted)").unwrap_or(bytes),
            ));
            target.starts_with(&source.root)
        }) || meta
            .as_ref()
            .is_ok_and(|m| source.inodes.contains(&(m.dev(), m.ino())))
        {
            count += 1;
        }
        complete &= target.is_ok() && meta.is_ok();
    }
    if x11::start(pid).ok() != Some(birth) {
        return (0, false);
    }
    (count, complete)
}

fn browser_processes(
    root: &Path,
    group: &Group,
    owner: (Pid, u64),
) -> Result<BTreeSet<(u32, u64)>> {
    let (owner_pid, owner_birth) = (owner.0.as_raw_pid() as u32, owner.1);
    let leader = group.child.id();
    let birth = group.since.ok_or_else(|| Fault::refuse("stale_process"))?;
    require(
        x11::start(leader)? == birth
            && in_profile_group(owner.0, group.pgid)
            && x11::start(owner_pid)? == owner_birth,
        "stale_process",
    )?;
    let mut queue = vec![(leader, birth), (owner_pid, owner_birth)];
    let mut database = OsString::from("--database=");
    database.push(root.join("Crash Reports"));
    // A reparented crashpad joins this clone by its database argument.
    for pid in host_children()? {
        let pid = pid.as_raw_pid() as u32;
        let proc = process_path(pid);
        let Some(comm) = existing(fs::read_to_string(proc.join("comm")))? else {
            continue;
        };
        if comm.trim() == "chrome_crashpad" {
            let birth = x11::start(pid)?;
            let mut args = Vec::new();
            fs::File::open(proc.join("cmdline"))?
                .take(65537)
                .read_to_end(&mut args)?;
            require(
                args.len() <= 65536 && x11::start(pid)? == birth,
                "stale_process",
            )?;
            if args
                .split(|&byte| byte == 0)
                .any(|arg| arg == database.as_bytes())
            {
                queue.push((pid, birth));
            }
        }
    }
    let mut processes = BTreeSet::new();
    while let Some((pid, birth)) = queue.pop() {
        if !processes.insert((pid, birth)) {
            continue;
        }
        require(x11::start(pid)? == birth, "stale_process")?;
        for child in process_children(&process_path(pid))? {
            let child = child.as_raw_pid() as u32;
            queue.push((child, x11::start(child)?));
        }
        require(x11::start(pid)? == birth, "stale_process")?;
    }
    Ok(processes)
}

pub struct Owned {
    temp_root: PathBuf,
    dir: PathBuf,
    display: u16,
    children: Vec<Group>,
    resources: Vec<(PathBuf, fs::File)>,
    reaped: Vec<Value>,
    profile_lease: Option<fs::File>,
    profile_child: Option<Pid>,
    profile_launch_attempted: bool,
    profile: Option<Candidate>,
    profile_cloned: bool,
    owned_browser: bool,
    source_access: Option<SourceAccess>,
    secrets: Secrets,
    profile_markers: Option<profile::NativeMarkers>,
    profile_tmp: Option<(PathBuf, fs::File)>,
    external_tmp_cleanup_error: Option<Fault>,
    socket_dir: Option<(PathBuf, fs::File)>,
    /// The user-data root when it is not the staging directory itself.
    fixture_root: Option<(PathBuf, fs::File)>,
    /// That root is a persistent profile outside the staging tree, kept through teardown.
    persistent: bool,
    staging_removed: bool,
    notified: bool,
    close_phases: BrowserClosePhases,
    owner: Option<(Pid, u64)>,
    directory: fs::File,
    bound_display: bool,
    display_image: Option<FileIdentity>,
    program: Option<Program>,
    program_access: Option<ProgramAccess>,
    program_bus_service: Option<(zbus::Connection, tokio::runtime::Runtime)>,
    pub(crate) surroundings: Surroundings,
    home_lease: Option<fs::File>,
}
impl Owned {
    pub fn new(work: &Path, display: u16) -> Result<Self> {
        let temp_root = temporary_root()?;
        let dir = work.join(format!("e-{}", &token()?[..16]));
        let directory = create_private_directory(&dir)?;
        profile::sweep_orphan_clones(work);
        Ok(Self {
            temp_root,
            profile_lease: None,
            profile_child: None,
            profile_launch_attempted: false,
            profile: None,
            profile_cloned: false,
            owned_browser: false,
            source_access: None,
            secrets: Secrets::default(),
            profile_markers: None,
            profile_tmp: None,
            external_tmp_cleanup_error: None,
            socket_dir: None,
            fixture_root: None,
            persistent: false,
            staging_removed: false,
            notified: false,
            close_phases: BrowserClosePhases::default(),
            owner: None,
            directory,
            surroundings: Surroundings::default(),
            home_lease: None,
            dir,
            display,
            children: vec![],
            resources: vec![],
            reaped: vec![],
            bound_display: false,
            display_image: None,
            program: None,
            program_access: None,
            program_bus_service: None,
        })
    }

    pub(crate) fn take_program_access(&mut self) -> Option<ProgramAccess> {
        self.program_access.take()
    }
    fn check_staging(&self) -> Result<()> {
        check_private_directory(&self.dir, &self.directory)
    }

    fn bus_socket(&self) -> PathBuf {
        self.socket_dir
            .as_ref()
            .map_or(&self.dir, |(path, _)| path)
            .join(SECRETS_SOCKET)
    }

    fn retain_external_tmp_failure(&mut self, error: &Fault) {
        if error.code == STAGING_CLEANUP_UNPROVED {
            self.external_tmp_cleanup_error = Some(error.clone());
        }
    }

    /// Another connection to the private display of a browser.
    pub(crate) fn observe_display(&self) -> Result<X> {
        let cookie = x11::cookie(&self.dir.join("Xauthority"), self.display)?;
        x11::connect(self.display, &cookie, None)
    }

    fn allocate_bus_socket(&mut self) -> Result<PathBuf> {
        if self.socket_dir.is_none() && crate::ipc::check_socket_length(&self.bus_socket()).is_err()
        {
            let directory = create_private_socket_directory(
                &self.temp_root,
                "sp-",
                Path::new(SECRETS_SOCKET),
                PrivateParent::Temporary,
            )
            .inspect_err(|error| self.retain_external_tmp_failure(error))?;
            self.socket_dir = Some(directory);
        }
        if let Some((path, directory)) = &self.socket_dir {
            check_private_directory(path, directory)?;
        }
        let socket = self.bus_socket();
        crate::ipc::endpoint(&socket)?;
        Ok(socket)
    }

    /// A program makes sockets in both folders, and the names have to fit.
    fn program_runtime_env(&self, cmd: &mut Command) {
        if let Some((path, _)) = &self.socket_dir {
            cmd.env("XDG_RUNTIME_DIR", path).env("TMPDIR", path);
        }
    }

    /// The one place where the environment of a program is put together: what the session gives,
    /// then what passes on from the person, and last what the operator names.
    fn surround(
        &self,
        cmd: &mut Command,
        binary: &ProgramExecutable,
        (display, auth, bus): (&str, &Path, &str),
    ) -> Result<()> {
        let given = &self.surroundings;
        let home = match &given.home {
            Home::New => &self.dir,
            Home::Named(home) | Home::Mine(home) => home,
        };
        private_env(cmd, home, display, auth)
            .current_dir(&self.dir)
            .env("DBUS_SESSION_BUS_ADDRESS", bus)
            .env_remove("DBUS_SYSTEM_BUS_ADDRESS");
        program_env(cmd, bus, self.program_access.is_some());
        self.program_runtime_env(cmd);
        if matches!(given.home, Home::Mine(_)) {
            // Its own folders and settings are where the person's programs look for them.
            for name in [
                "XDG_CONFIG_HOME",
                "XDG_DATA_HOME",
                "XDG_CACHE_HOME",
                "XDG_STATE_HOME",
                "TMPDIR",
                "GIO_USE_VFS",
                "GTK_USE_PORTAL",
                "GSETTINGS_BACKEND",
            ] {
                cmd.env_remove(name);
            }
        } else {
            // A silent output that keeps time, for programs that do not start without one.
            cmd.env("SDL_AUDIODRIVER", "dummy")
                .env("ALSOFT_DRIVERS", "null");
        }
        cmd.env("PATH", binary.search_path(given.person.get("PATH"))?);
        given.lay_over(cmd)
    }

    /// Keep a named home from its deletion while a session uses it. Several can use it at once.
    fn hold_home(&mut self) -> Result<()> {
        let Home::Named(path) = &self.surroundings.home else {
            return Ok(());
        };
        let home = profile::read_directory(path)
            .map_err(on_refusal(|| Fault::refuse("persistent_home_unsafe")))?;
        let m = home.metadata()?;
        require(m.uid() == getuid().as_raw(), "persistent_home_unsafe")?;
        let until = Instant::now() + Duration::from_secs(1);
        while fd::flock(&home, fd::FlockOperation::NonBlockingLockShared).is_err() {
            // A list of the homes holds each one for a moment.
            in_time(until, "persistent_home_in_use")?;
            thread::sleep(Duration::from_millis(10));
        }
        // A deletion can have come first and left this handle on a removed folder.
        require(
            fs::symlink_metadata(path)
                .is_ok_and(|now| (now.dev(), now.ino()) == (m.dev(), m.ino())),
            "persistent_home_in_use",
        )?;
        self.home_lease = Some(home);
        Ok(())
    }

    // Chrome's singleton markers live in the user-data root: the fixture root, else the clone.
    fn singleton_root(&self) -> &fs::File {
        self.fixture_root
            .as_ref()
            .map_or(&self.directory, |(_, root)| root)
    }

    fn check_root(&self) -> Result<()> {
        self.check_staging()?;
        match &self.fixture_root {
            // Teardown never touches a persistent root by path, only through its handle.
            Some((path, root)) if !self.persistent => check_private_directory(path, root),
            _ => Ok(()),
        }
    }

    pub(crate) fn check_profile_roots(&self) -> Result<()> {
        self.check_root()?;
        if let Some((path, directory)) = &self.profile_tmp {
            check_private_directory(path, directory)?;
        }
        Ok(())
    }

    fn remember(&mut self, path: PathBuf) -> Result<()> {
        let entry = pin_path(&path)?;
        self.resources.push((path, entry));
        Ok(())
    }
    fn launch(&mut self, cmd: &mut Command) -> Result<(u32, u64)> {
        self.spawn(cmd, Stdio::null(), None)
    }

    fn launch_application(&mut self, cmd: &mut Command) -> Result<(u32, u64)> {
        let (capture, errors) = LaunchStderr::start(self.surroundings.secrets(cmd))
            .map(|(capture, errors)| (Some(capture), errors.into()))
            .unwrap_or_else(|_| (None, Stdio::null()));
        let launched = self.spawn(cmd, errors, capture);
        // Drop the command's writer so an exited child yields EOF.
        cmd.stderr(Stdio::null());
        launched
    }

    /// Launch a program below its first process. What it writes last explains an early end.
    fn launch_program(
        &mut self,
        cmd: &mut Command,
        binary: Option<&ProgramExecutable>,
        services: Option<(Vec<String>, fs::File)>,
    ) -> Result<(u32, u64)> {
        let program = PathBuf::from(cmd.get_program());
        let (entry, text) = binary.map_or((program.as_path(), false), |binary| {
            (binary.entry(), binary.text)
        });
        cmd.env(SESSION_MARK, &self.dir);
        guarded(cmd); // The first process never comes to what is added after it.
        below_first_process(cmd, entry, text, services, self.surroundings.privileges)?;
        let (capture, output) =
            LaunchStderr::start(self.surroundings.secrets(cmd)).map_err(startup_io)?;
        PROGRAM_OUTPUT.set(Some(ProgramOutput(
            capture.buffer.clone(),
            capture.secrets.clone(),
        )));
        cmd.stdout(output.try_clone().map_err(startup_io)?);
        let launched = self.spawn(cmd, output.into(), Some(capture));
        // Drop the command's writers so an exited child yields EOF.
        cmd.stdout(Stdio::null()).stderr(Stdio::null());
        let (pid, start) = launched?;
        let main = process_children(&process_path(pid))?.first().copied();
        let group = self.children.last_mut().unwrap();
        group.main = Some(main.unwrap_or(group.pgid));
        Ok((pid, start))
    }

    fn spawn(
        &mut self,
        cmd: &mut Command,
        errors: Stdio,
        launch_stderr: Option<LaunchStderr>,
    ) -> Result<(u32, u64)> {
        let mut launched = LAUNCHED.lock().map_err(Fault::runtime)?;
        if let Some(end) = open_deadline() {
            in_time(end, "deadline")?;
        }
        guarded(cmd);
        let child = cmd
            .stderr(errors)
            .process_group(0)
            .spawn()
            .map_err(startup_io)?;
        #[cfg(test)]
        AUDISS39_STARTUP_SPAWNS.set(AUDISS39_STARTUP_SPAWNS.get() + 1);
        let pid = child.id();
        let pgid = Pid::from_child(&child);
        self.children.push(Group {
            child,
            pgid,
            since: None,
            reaped: false,
            launch_stderr,
            main: None,
        });
        launched.insert(pgid.as_raw_pid());
        drop(launched);
        #[cfg(test)]
        if GTE_GROUP_BIRTH_ERROR.replace(false) {
            return Err(Fault::runtime("injected group birth read failure"));
        }
        let since = x11::start(pid)?;
        self.children.last_mut().unwrap().since = Some(since);
        Ok((pid, since))
    }
    fn private_display(
        &mut self,
        screen: &str,
        deadline: Instant,
    ) -> Result<(X, PathBuf, u32, u64, [u8; 16])> {
        let until = deadline.min(Instant::now() + startup_span(6.0));
        let n = self.display;
        let socket = x11::xsocket(n);
        let lock = display_lock_path(n);
        if present(&lock)? || present(&socket)? {
            return Err(display_fault(
                "display_occupied",
                n,
                "X11 lock or socket already exists",
            ));
        }
        let check_startup_deadline = || {
            in_time(until, "display_not_ready")
                .map_err(|_| display_fault("display_not_ready", n, "Xvfb startup timed out"))
        };
        let start_fault = |error: Fault| {
            if error.code == "runtime" {
                chrome_tmpdir_fault(error, "the start of the display server".into())
            } else {
                error
            }
        };
        check_startup_deadline()?;
        let binary = Executable::system("Xvfb", "xvfb_unavailable").map_err(start_fault)?;
        let auth = self.dir.join("Xauthority");
        let mut secret = [0; 16];
        fs::File::open("/dev/urandom")
            .and_then(|mut source| source.read_exact(&mut secret))
            .map_err(|error| start_fault(error.into()))?;
        x11::write_auth(&auth, n, &secret).map_err(start_fault)?;
        self.remember(auth.clone()).map_err(start_fault)?;
        let display = format!(":{n}");
        let mut server = binary.command();
        server
            .env_clear()
            .current_dir(&self.dir)
            .args([
                &display,
                "-displayfd",
                "1",
                "-screen",
                "0",
                screen,
                "-nolisten",
                "tcp",
                "-noreset",
                "-auth",
            ])
            .arg(&auth)
            .stdin(Stdio::null())
            .stdout(Stdio::piped());
        #[cfg(test)]
        if let Some(wait) = BEFORE_STARTUP_DISPLAY_SPAWN.take() {
            wait(deadline, &self.dir);
        }
        check_startup_deadline()?;
        let launched = self.launch(&mut server);
        self.bound_display = !self.children.is_empty();
        let (server_pid, server_start) = launched.map_err(start_fault)?;
        // displayfd only announces readiness; the authenticated peer PID proves custody.
        let connect = || {
            #[cfg(test)]
            if let Some(hook) = LOSTX1_DISPLAY_READY.take() {
                hook(n, server_pid);
            }
            // Hold the inode so an unlinked socket cannot pass as inode reuse.
            let pinned = pin_path(&socket)?;
            let before = pinned.metadata()?;
            let x = x11::connect(n, &secret, Some(server_pid))?;
            let after = fs::symlink_metadata(&socket)?;
            require(
                before.file_type().is_socket()
                    && after.uid() == getuid().as_raw()
                    && (before.dev(), before.ino()) == (after.dev(), after.ino()),
                "display_peer_mismatch",
            )?;
            Ok((x, pinned))
        };
        let startup = self.children[0]
            .wait_display(n, until)
            .and_then(|_| connect());
        let (x, socket_info) = match startup {
            Ok(ready) => ready,
            Err(error) => {
                let server = &self.children[0];
                if error.code == "runtime" {
                    // Xvfb can unlink the socket just before its exit becomes observable.
                    let end = until.min(Instant::now() + Duration::from_millis(100));
                    let _ = server.wait_exit(None, end, Duration::from_millis(2));
                }
                // A failed startup can race a different X server for this number.
                // A signalled child can leave its socket before announcing readiness.
                if let Ok(pinned) = pin_path(&socket)
                    && let Ok(meta) = pinned.metadata()
                    && meta.file_type().is_socket()
                    && meta.uid() == getuid().as_raw()
                    && match probe_display_socket(&socket) {
                        Ok(stream) => getsockopt(&stream, PeerCredentials)
                            .is_ok_and(|peer| peer.pid() as u32 == server_pid),
                        Err(Errno::CONNREFUSED) => {
                            server.status().is_ok_and(|status| {
                                status.is_some_and(|s| s.terminating_signal().is_some())
                            }) && matches!(present(&lock), Ok(false))
                                && fs::metadata(&auth).and_then(|m| m.modified()).is_ok_and(
                                    |staged| meta.modified().is_ok_and(|created| created >= staged),
                                )
                        }
                        Err(_) => false,
                    }
                    && fs::symlink_metadata(&socket)
                        .is_ok_and(|entry| (entry.dev(), entry.ino()) == (meta.dev(), meta.ino()))
                {
                    self.resources.push((socket, pinned));
                }
                return Err(server.check_display_running(n).err().unwrap_or_else(|| {
                    if error.code == "runtime" {
                        chrome_tmpdir_fault(
                            error,
                            format!("the socket of the private display :{n}"),
                        )
                    } else {
                        error
                    }
                }));
            }
        };
        self.resources.push((socket, socket_info));
        let lock_fault = |error: io::Error| {
            chrome_tmpdir_fault(
                error.into(),
                format!("the lock of the private display :{n}"),
            )
        };
        // Xvfb with -displayfd creates no lock of its own. Leave any new lock to its owner.
        #[cfg(test)]
        if present(&lock).map_err(lock_fault)?
            && let Some(hook) = LOSTX1_LOCK_READ.take()
        {
            hook(n, server_pid);
        }
        require(!present(&lock).map_err(lock_fault)?, "invalid_display_lock")?;
        binary
            .image
            .witness(server_pid, server_start, "display_unproved")?;
        if Instant::now() >= until {
            return Err(display_fault(
                "display_not_ready",
                n,
                "Xvfb authentication timed out",
            ));
        }
        self.display_image = Some(binary.image);
        Ok((x, auth, server_pid, server_start, secret))
    }

    fn display_dependency(&self, pid: u32, start: u64) -> Result<Value> {
        self.display_image
            .as_ref()
            .ok_or_else(|| Fault::refuse("display_unproved"))?
            .witnessed(pid, start, "display_unproved")
    }

    pub fn open(&mut self, seed: &str) -> Result<(X, Witness, Value)> {
        let deadline = startup_deadline(Kind::Ordinary);
        let binary = editor()?;
        let (x, auth, server_pid, server_start, _) =
            self.private_display("1024x768x24", deadline)?;
        let display = format!(":{}", self.display);
        xtest::get_version(&x, 2, 2)?.reply()?;
        let output = self.dir.join("note.txt");
        fs::write(&output, seed)?;
        let mut editor = gedit(&binary, &self.dir, &display, &auth, &self.dir)?;
        let until = deadline.min(Instant::now() + startup_span(6.0));
        in_time(until, "missing_editor_window")?;
        let (pid, since) = self.launch(editor.arg(&output))?;
        let mut dependencies = launch_dependencies();
        dependencies["xvfb"] = self.display_dependency(server_pid, server_start)?;
        loop {
            in_time(until, "missing_editor_window")?;
            require(!self.children[1].exited()?, "editor_exited")?;
            let mut found = Vec::new();
            for id in x.query_tree(x11::root(&x))?.reply()?.children {
                if let Ok(w) = x11::witness(&x, id, pid, since)
                    && w.class.split('\0').any(|c| c.eq_ignore_ascii_case("gedit"))
                    && w.executable == binary.image.path
                    && x.get_property(false, id, AtomEnum::WM_NAME, AtomEnum::ANY, 0, 256)?
                        .reply()?
                        .value
                        .windows(8)
                        .any(|s| s == b"note.txt")
                {
                    found.push(w);
                }
            }
            require(found.len() <= 1, "ambiguous_editor")?;
            if let Some(w) = found.pop() {
                in_time(until, "missing_editor_window")?;
                dependencies["editor"] =
                    binary
                        .image
                        .witnessed(w.pid, w.start_time, "editor_unproved")?;
                x.set_input_focus(InputFocus::PARENT, w.xid, 0u32)?
                    .check()?;
                let focus = x11::focus(&x, w.xid)?;
                in_time(until, "missing_editor_window")?;
                return Ok((
                    x,
                    w,
                    json!({"display":display,"xauthority":auth,"output_path":output,"xvfb_pid":server_pid,"xvfb_start":server_start,"focus":focus,"effective_dependencies":dependencies}),
                ));
            }
            retry_poll(until);
        }
    }
    pub(crate) fn is_profile(&self) -> bool {
        self.profile.is_some()
    }

    pub(crate) fn is_program(&self) -> bool {
        self.program.is_some()
    }

    pub(crate) fn has_custody(&self, remove_staging: bool) -> bool {
        self.external_tmp_cleanup_error.is_some() || self.retryable_custody(remove_staging)
    }

    fn retryable_custody(&self, remove_staging: bool) -> bool {
        !self.children.is_empty()
            || !self.resources.is_empty()
            || self.bound_display
            || self.profile_lease.is_some()
            || self
                .secrets
                .proxy
                .as_ref()
                .is_some_and(|proxy| proxy.socket_pending)
            || self.socket_dir.is_some()
            || (remove_staging && (!self.staging_removed || self.profile_tmp.is_some()))
            || self
                .program
                .as_ref()
                .is_some_and(|p| p.display.is_some() || !p.escaped.is_empty())
    }

    pub(crate) fn owns_display(&self, n: u16) -> bool {
        let member = self.program.as_ref().is_some_and(|p| p.display.is_some());
        (self.bound_display || member) && self.display == n
    }

    /// Whether the session's display is its own. A profile opened on the desktop only borrows one.
    pub(crate) fn owns_its_display(&self) -> bool {
        self.owns_display(self.display)
    }

    /// Stand for an environment whose display the test has started by itself.
    #[cfg(test)]
    pub(crate) fn on_its_display(mut self) -> Self {
        self.bound_display = true;
        self
    }

    // The X socket can vanish before other owned resources; a saved external
    // cleanup fault alone leaves nothing to retry.
    pub(crate) fn blocks_display(&self, n: u16, remove_staging: bool) -> bool {
        self.display == n && self.retryable_custody(remove_staging)
    }

    /// Launch a program on a new or joined private display. Membership and groups are
    /// recorded before their fallible checks, so rollback releases them.
    pub(crate) fn open_program_enrolled(
        &mut self,
        seat: Seat,
        launch: &Launch,
        seeds: Option<&SeedRef>,
        expected: Option<&FileIdentity>,
        enroll: Enroll<'_>,
    ) -> Result<(X, Witness, Display, Pid, Value)> {
        let mut trace = OpenTrace::default();
        self.open_program_inner(seat, launch, seeds, expected, enroll, &mut trace)
            .map_err(|error| {
                let Some(i) = trace.application else {
                    return error;
                };
                let error = with_launch_stderr(error, "program_open", self.children.get(i));
                if expected.is_some() {
                    trace.attach(error)
                } else {
                    error
                }
            })
    }

    /// Open without an authority binding to enroll.
    #[cfg(test)]
    pub(crate) fn open_program(
        &mut self,
        seat: Seat,
        launch: &Launch,
        seeds: Option<&SeedRef>,
        expected: Option<&FileIdentity>,
    ) -> Result<(X, Witness, Display, Pid, Value)> {
        self.open_program_enrolled(seat, launch, seeds, expected, &mut |seat, ready| {
            x11::grabbed(seat.x, ready)
        })
    }

    fn open_program_inner(
        &mut self,
        seat: Seat,
        launch: &Launch,
        seeds: Option<&SeedRef>,
        expected: Option<&FileIdentity>,
        enroll: Enroll<'_>,
        trace: &mut OpenTrace,
    ) -> Result<(X, Witness, Display, Pid, Value)> {
        let deadline = startup_deadline(if expected.is_some() {
            Kind::OwnedOpen
        } else {
            Kind::Ordinary
        });
        let binary = match (launch, expected) {
            (Launch::Argv { argv }, Some(image)) => Some(pin_program(argv, image)?),
            (_, None) => {
                launch.check()?;
                None
            }
            _ => return Err(Fault::refuse("invalid_arguments")),
        };
        let baseline = adoptees()?.into_iter().map(|(p, t, _)| (p, t)).collect();
        let n = self.display;
        let (d, asked, fresh) = match seat {
            Seat::New(screen) => {
                let server = Owned::new(self.dir.parent().unwrap_or(&self.dir), n)?;
                (DisplayCustody::new(server, screen), None, true)
            }
            Seat::Join(d, asked) => (d, asked, false),
        };
        let mut c = if fresh {
            // No other holders: record it before the cutoff check so rollback
            // removes the new server staging.
            d.try_lock().map_err(Fault::runtime)?
        } else {
            deadline_display_lock(&d)?
        };
        c.admit(&self.dir, asked)?;
        self.program = Some(Program::new(Some(d.clone()), baseline));
        authority_live()?;
        let x = if fresh {
            let screen = c.screen.clone();
            let (x, _, pid, start, cookie) = c.server.private_display(&screen, deadline)?;
            (c.cookie, c.pid) = (cookie, (pid, start));
            x
        } else {
            require(x11::start(c.pid.0)? == c.pid.1, "display_replaced")?;
            x11::connect(n, &c.cookie, Some(c.pid.0))?
        };
        let (auth, screen, server) = (c.server.dir.join("Xauthority"), c.screen.clone(), c.pid);
        let mut dependencies = launch_dependencies();
        dependencies["xvfb"] = c.server.display_dependency(server.0, server.1)?;
        drop(c);
        xtest::get_version(&x, 2, 2)?.reply()?;
        let display = format!(":{n}");
        let exchange = self.dir.join("exchange");
        let mut info = json!({"display":display,"screen":screen,"xauthority":auth,
            "xvfb_pid":server.0,"xvfb_start":server.1});
        let mut names = vec![];
        if let Some(seeds) = seeds {
            let dir = profile::create_directory(&self.directory, c"exchange")?;
            let dir = profile::exclusive(dir, "exchange_busy")?;
            let m = dir.metadata()?;
            (info["exchange"], info["exchange_dev"], info["exchange_ino"]) =
                (json!(exchange), json!(m.dev()), json!(m.ino()));
            let program = self.program.as_mut().unwrap();
            names = stage_seeds(seeds, program.exchange.insert(dir))?;
            info["seeds"] = json!(names);
        }
        let seeded_cwd = seeds.map(|_| exchange.as_path());
        // Leave room in the runtime path for a program's socket name and UUID.
        let socket_room = "x".repeat(52);
        let short_directory = |root: &Path| {
            create_private_socket_directory(
                root,
                "sp-",
                Path::new(&socket_room),
                PrivateParent::Temporary,
            )
        };
        let runtime = match short_directory(&self.temp_root) {
            Err(error) if error.code == "socket_path_too_long" => {
                short_directory(&validate_temporary_root(Path::new("/tmp"))?)
            }
            result => result,
        };
        self.socket_dir =
            Some(runtime.inspect_err(|error| self.retain_external_tmp_failure(error))?);
        let (mut cmd, editor, services) = match launch {
            Launch::Gedit { open } => {
                require(
                    open.as_ref().is_none_or(|o| names.contains(o)),
                    "invalid_seed",
                )?;
                // A named seed is the last argument; otherwise gedit browses the exchange.
                let browse = open.is_none() && seeds.is_some();
                let cwd = if browse { &exchange } else { &self.dir };
                let binary = editor()?;
                let mut cmd = gedit(&binary, &self.dir, &display, &auth, cwd)?;
                if browse {
                    use std::fmt::Write as _;
                    let mut uri = String::from("file://");
                    for &b in exchange.canonicalize()?.as_os_str().as_bytes() {
                        if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) {
                            uri.push(char::from(b));
                        } else {
                            write!(uri, "%{b:02X}").unwrap();
                        }
                    }
                    let settings = format!(
                        "[org/gnome/gedit/preferences/ui]\nside-panel-visible=true\n\
                        [org/gnome/gedit/plugins]\nactive-plugins=['filebrowser']\n\
                        [org/gnome/gedit/plugins/filebrowser]\ntree-view=true\nroot='{uri}'\nvirtual-root='{uri}'\nopen-at-first-doc=false\n\
                        [org/gnome/gedit/state/window]\nside-panel-active-page='GeditFileBrowserPanel'\n"
                    );
                    fs::OpenOptions::new()
                        .append(true)
                        .open(self.dir.join(".config/glib-2.0/settings/keyfile"))?
                        .write_all(settings.as_bytes())?;
                }
                cmd.args(open.iter().map(|o| exchange.join(o)));
                self.program_runtime_env(&mut cmd);
                (cmd, Some(binary), None)
            }
            Launch::Argv { argv } => {
                let services = binary.is_some().then(|| self.bus_services()).transpose()?;
                let (bus, dependency) = self.bus(&display, &auth, binary.is_some(), deadline)?;
                let bus_process = self.children.last().unwrap();
                let identity = (bus_process.child.id(), bus_process.since.unwrap());
                dependencies["session_bus"] = dependency;
                info["bus"] = self.last_group();
                info["bus"]["address"] = json!(bus);
                if self.socket_dir.is_some() {
                    info["bus"]["home"] = json!(self.dir);
                }
                let mut cmd = match &binary {
                    Some(binary) => binary.command(),
                    None => Command::new(&argv[0]),
                };
                cmd.args(&argv[1..]);
                if let Some(binary) = &binary {
                    match self.program_registry(&display, &auth, &bus, identity, deadline) {
                        Ok((access, dependency)) => {
                            info["accessibility"] = dependency;
                            self.program_access = Some(access);
                        }
                        Err(error) if error.rc == 3 => return Err(error),
                        Err(error) => {
                            info["accessibility"] =
                                json!({"status":"unavailable","reason":error.code});
                        }
                    }
                    self.hold_home()?;
                    self.surround(&mut cmd, binary, (&display, &auth, &bus))?;
                    info["environment"] = self.surroundings.receipt();
                } else {
                    private_env(&mut cmd, &self.dir, &display, &auth)
                        .current_dir(seeded_cwd.unwrap_or(&self.dir))
                        .env("DBUS_SESSION_BUS_ADDRESS", &bus);
                    self.program_runtime_env(&mut cmd);
                    self.surroundings.lay_over(&mut cmd)?;
                }
                (cmd, None, services)
            }
        };
        in_time(deadline, "deadline")?;
        trace.application = Some(self.children.len());
        let (pid, start) = self
            .launch_program(&mut cmd, binary.as_ref(), services)
            .map_err(|e| {
                binary
                    .as_ref()
                    .map_or(e.clone(), |binary| binary.refused(e))
            })?;
        let group = self.children.last().unwrap().pgid;
        info["app"] = self.last_group();
        let mut c = deadline_display_lock(&d)?;
        c.members.insert(self.dir.clone(), Some(group));
        c.advance();
        drop(c);
        self.program.as_mut().unwrap().app = Some(group);
        #[cfg(test)]
        if let Some(started) = AUDISS39_PROGRAM_SPAWNED.take() {
            started(pid, server.0);
        }
        // A large program can take long for its first window, and has the whole opening for it. The
        // last second goes to the reason if none comes.
        let until = if binary.is_some() {
            deadline
                .checked_sub(Duration::from_secs(1))
                .unwrap_or(deadline)
        } else {
            deadline.min(Instant::now() + WINDOW_TIMEOUT)
        };
        #[cfg(test)]
        let until = GTE_PROGRAM_WINDOW
            .take()
            .map_or(until, |span| until.min(Instant::now() + span));
        let application = self.children.last().unwrap();
        // A splash can wait for the window that it announces, but not for ever.
        let started = Instant::now();
        let announced = |w: &Witness| {
            let starts = |seconds: f64| started.elapsed() < startup_span(seconds);
            // A launcher draws its own without the class of a client window, and then starts
            // the program. The started file itself needs no class.
            let launcher = || {
                let own = binary
                    .as_ref()
                    .is_some_and(|b| b.image.path == w.executable);
                !own && starts(1.0)
                    || Pid::from_raw(w.pid as i32).is_some_and(|pid| !descendants(pid).is_empty())
            };
            starts(8.0) && (splash(&x, w.xid).unwrap_or(false) || w.class.is_empty() && launcher())
        };
        trace.candidate = Some(NO_WINDOW);
        let (main, ready) = loop {
            if binary.is_some() || Instant::now() >= until {
                require(!application.exited()?, "launcher_exited")?;
            }
            if Instant::now() >= until {
                return Err(Fault::refuse("window_unproved"));
            }
            let mut visible = Vec::new();
            clients(&x, binary.is_some(), |id, popup| {
                let mut read = || -> Result<Option<Witness>> {
                    let Some(owner) = x11::client_pid(&x, id)?.filter(|&p| member(p, group)) else {
                        if trace.candidate == Some(NO_WINDOW) && x11::viewable(&x, id)? {
                            trace.candidate = Some(FOREIGN_WINDOW);
                        }
                        return Ok(None);
                    };
                    x11::witness_with(&x, id, owner, x11::start(owner)?, false).map(Some)
                };
                match read() {
                    Ok(Some(w)) => {
                        visible.push((w, popup));
                        Ok(true)
                    }
                    Ok(None) => Ok(false),
                    Err(e) if racing(&e) || e.code == "stale_process" => Ok(false),
                    Err(e) => Err(e),
                }
            })?;
            // This witness names the launch receipt. The private screen is the surface.
            let keyboard = x11::keyboard(&x)?;
            if let Some(window) = visible
                .into_iter()
                .filter(|(w, _)| binary.is_none() || !announced(w))
                // A popup can have a lower XID than the main window. Prefer the
                // main surface when neither has the keyboard.
                .min_by_key(|(w, popup)| (Some(w.xid) != keyboard, *popup, w.xid))
                .map(|(w, _)| w)
            {
                #[cfg(test)]
                PROGRAM_SELECTED.with_borrow_mut(|observer| {
                    if let Some(observer) = observer {
                        observer(&x, window.xid);
                    }
                });
                if binary.is_none() {
                    break (window, None);
                }
                let mut ready = || {
                    let (drawable, title) = ready_window(&x, &window, fresh)?;
                    Ok(Opening { drawable, title })
                };
                let seat = OpeningSeat {
                    x: &x,
                    display: &d,
                    group,
                    process: (pid, start),
                };
                let opening = enroll(&seat, &mut ready).map_err(lost_candidate);
                require(!application.exited()?, "launcher_exited")?;
                match opening {
                    Ok(opening) => {
                        trace.candidate = None;
                        break (opening.drawable, Some(opening.title));
                    }
                    Err(e) if e.code == "window_unproved" => trace.candidate = Some(CANDIDATE_LOST),
                    Err(e) => return Err(e),
                }
            }
            if !retry_poll(until) {
                require(!application.exited()?, "launcher_exited")?;
                return Err(Fault::refuse("window_unproved"));
            }
        };
        // The preset fills the screen from the origin before it is ready.
        let main = if let Some(binary) = editor {
            dependencies["editor"] =
                binary
                    .image
                    .witnessed(main.pid, main.start_time, "editor_unproved")?;
            let mut size = screen.split('x').map(|v| v.parse::<u16>().unwrap_or(0));
            let (width, height) = (size.next().unwrap_or(0), size.next().unwrap_or(0));
            let aux = ConfigureWindowAux::new()
                .x(0)
                .y(0)
                .width(u32::from(width))
                .height(u32::from(height));
            x.configure_window(main.xid, &aux)?.check()?;
            let until = deadline.min(Instant::now() + Duration::from_secs(3));
            loop {
                in_time(until, "geometry_unproved")?;
                let w = x11::witness_with(&x, main.xid, main.pid, main.start_time, false)?;
                in_time(until, "geometry_unproved")?;
                if (w.x, w.y, w.width, w.height) == (0, 0, width, height) {
                    break w;
                }
                retry_poll(until);
            }
        } else {
            main
        };
        let (main, title) =
            if let (Some(binary), Some(title)) = (&binary, ready) {
                // What was started, the processes from there to the window, and what owns it.
                let mut processes = vec![];
                let mut next = main.pid;
                while next != pid {
                    require(member(next, group), "window_unproved")?;
                    processes.push(json!({"pid":next,"start_time":x11::start(next)?}));
                    next = stat_field(next, 1).ok_or_else(|| Fault::refuse("window_unproved"))?;
                }
                info["program_launcher"] = json!({"image":binary.image,"processes":processes,
                "file_unchanged":binary.check().is_ok()});
                let owner = fs::metadata(process_path(main.pid).join("exe")).map_err(startup_io)?;
                info["program_image"] = FileIdentity::new(main.executable.clone(), &owner)
                    .witnessed(main.pid, main.start_time, "window_unproved")?;
                (main, title)
            } else {
                focus_program_window(&x, main.xid, fresh)?;
                let title = x11::title(&x, main.xid)?;
                (main, title)
            };
        info["title"] = json!(title);
        info["effective_dependencies"] = dependencies;
        in_time(deadline, "deadline")?;
        Ok((x, main, d, group, info))
    }

    fn program_registry(
        &mut self,
        display: &str,
        auth: &Path,
        address: &str,
        bus: (u32, u64),
        deadline: Instant,
    ) -> Result<(ProgramAccess, Value)> {
        const UNAVAILABLE: &str = "ax_registry_unavailable";
        let unavailable = |_| Fault::refuse(UNAVAILABLE);
        let root = Path::new("/usr/libexec");
        let binary = Executable::open(&root.join("at-spi2-registryd"), root, UNAVAILABLE)
            .map_err(unavailable)?;
        let mut cmd = binary.command();
        private_env(&mut cmd, &self.dir, display, auth)
            .current_dir(&self.dir)
            .env("DBUS_SESSION_BUS_ADDRESS", address)
            .env("AT_SPI_BUS_ADDRESS", address)
            .stderr(Stdio::null())
            .process_group(i32::try_from(bus.0).map_err(|_| Fault::refuse(UNAVAILABLE))?);
        self.program_runtime_env(&mut cmd);
        // The bus group's close reaps the registry; it never shares the app's X11 custody.
        in_time(deadline, UNAVAILABLE)?;
        let mut child = cmd.spawn().map_err(|_| Fault::refuse(UNAVAILABLE))?;
        let pid = child.id();
        let startup = (|| {
            let start = x11::start(pid).map_err(unavailable)?;
            let access = ProgramAccess {
                socket: self.bus_socket(),
                bus,
                registry: (pid, start),
                image: binary.image,
            };
            access.wait_ready()?;
            let mut dependency = access.image.witnessed(pid, start, UNAVAILABLE)?;
            dependency["discovery"] = dependency_result(
                publish_accessibility_bus(&access, address, deadline).map(|service| {
                    self.program_bus_service = Some(service);
                    json!({"status":"witnessed","name":"org.a11y.Bus"})
                }),
            );
            Ok((access, dependency))
        })();
        if startup.is_err() {
            // The child stays waitable; the bus group owns it if this cleanup cannot prove exit.
            child.kill().map_err(Fault::cleanup)?;
            let end = deadline.min(Instant::now() + Duration::from_secs(2));
            while child.try_wait().map_err(Fault::cleanup)?.is_none() {
                in_time(deadline, "deadline")?;
                in_time(end, "ax_registry_cleanup_timeout").map_err(Fault::cleanup)?;
                wait_for_exit_wake(&[], end, Duration::from_millis(5));
            }
        }
        startup
    }

    /// Let the private bus start the applications that a launcher asks it for, as the bus of a
    /// desktop does. Only a service with an application entry of its own name counts: portals,
    /// keyrings and other helpers of the desktop stay away. The bus passes the request on, so
    /// that the service starts below the program's first process.
    fn bus_services(&self) -> Result<(Vec<String>, fs::File)> {
        let folder = self.dir.join("services");
        fs::create_dir(&folder)?;
        let requests = self.dir.join("service-requests");
        fd::mknodat(
            fd::CWD,
            &requests,
            fd::FileType::Fifo,
            fd::Mode::RUSR | fd::Mode::WUSR,
            0,
        )?;
        let requests = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(fd::OFlags::NONBLOCK.bits() as i32)
            .open(requests)?;
        let mut services = BTreeMap::new();
        for data in ["/usr/local/share", "/usr/share"].map(Path::new) {
            for entry in fs::read_dir(data.join("dbus-1/services"))
                .into_iter()
                .flatten()
                .flatten()
            {
                let Some(name) = entry
                    .path()
                    .file_stem()
                    .and_then(|n| n.to_str())
                    .map(str::to_owned)
                else {
                    continue;
                };
                if data.join(format!("applications/{name}.desktop")).is_file()
                    && let Ok(text) = fs::read_to_string(entry.path())
                    && text
                        .lines()
                        .any(|line| line.trim() == format!("Name={name}"))
                    && let Some(exec) = text.lines().find_map(|line| line.strip_prefix("Exec="))
                {
                    services.entry(name).or_insert(exec.to_owned());
                }
            }
        }
        for (index, name) in services.keys().enumerate() {
            fs::write(
                folder.join(format!("{name}.service")),
                format!(
                    "[D-BUS Service]\nName={name}\nExec=/bin/sh -c 'echo {} >\"$HOME/service-requests\"'\n",
                    index + 1
                ),
            )?;
        }
        Ok((services.into_values().collect(), requests))
    }

    /// Start the private session bus in the foreground; return its verified address.
    fn bus(
        &mut self,
        display: &str,
        auth: &Path,
        qualified: bool,
        deadline: Instant,
    ) -> Result<(String, Value)> {
        let until = deadline.min(Instant::now() + startup_span(4.0));
        in_time(until, "bus_unproved")?;
        let socket = self.allocate_bus_socket()?;
        let address = bus_address(&socket);
        let binary = Executable::system("dbus-daemon", "bus_unavailable")?;
        let mut cmd = binary.command();
        if qualified {
            let config = self.dir.join("session-bus.conf");
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&config)?;
            let services = self.dir.join("services").to_string_lossy().into_owned();
            let services = services.replace('&', "&amp;").replace('<', "&lt;");
            write!(
                file,
                r#"<busconfig>
<type>session</type>
<listen>{address}</listen>
<servicedir>{services}</servicedir>
<auth>EXTERNAL</auth>
<policy context="default">
    <allow send_destination="*"/>
    <allow receive_sender="*"/>
    <allow own="*"/>
</policy>
</busconfig>"#
            )?;
            cmd.arg("--config-file").arg(config);
        } else {
            cmd.arg("--session").arg(format!("--address={address}"));
        }
        private_env(&mut cmd, &self.dir, display, auth)
            .current_dir(&self.dir)
            .stdout(Stdio::piped())
            .args(["--nofork", "--nopidfile", "--print-address=1"]);
        self.program_runtime_env(&mut cmd);
        in_time(until, "bus_unproved")?;
        let (pid, start) = self.launch(&mut cmd)?;
        let group = self.children.last_mut().unwrap();
        let line = child_first_line(&mut group.child, 4096).and_then(|line| {
            line.recv_timeout(until.saturating_duration_since(Instant::now()))
                .ok()
        });
        if let Some(status) = group.exit_code()? {
            return Err(refusal_detail(
                "bus_unproved",
                format!("private bus exited with status {status}"),
            ));
        }
        if Instant::now() >= until {
            return Err(refusal_detail(
                "bus_unproved",
                "private bus readiness timed out",
            ));
        }
        let line = line.as_deref().unwrap_or_default();
        let line = line.trim_end();
        require(
            line.starts_with(&format!("{address},guid=")),
            "bus_unproved",
        )?;
        let dependency = binary.image.witnessed(pid, start, "bus_unproved")?;
        in_time(until, "bus_unproved")?;
        Ok((line.into(), dependency))
    }

    fn last_group(&self) -> Value {
        let g = self.children.last().unwrap();
        json!({"pid":g.child.id(),"start_time":g.since,"pgid":g.pgid.as_raw_pid()})
    }

    /// Drain groups, census and drain escapes, remove staging, then leave the display
    /// (the last member closes the server). The display goes even when other custody
    /// stays, so no private X server outlives a failed close; the failure names what
    /// remains and keeps it for a retry.
    fn close_instance(&mut self) -> Result<Value> {
        let p = self.program.as_mut().unwrap();
        p.exchange.take();
        let result = self.close_owned().and_then(|mut receipt| {
            // Staging stays while an escapee may still use it.
            let drained = self.census_escapes();
            if self.close_phases.escapee_term_grace.is_some() {
                receipt["close_method"] = json!("group_drain");
                receipt["close_phases"] = json!(self.close_phases);
            }
            drained?;
            self.remove_staging()?;
            Ok(receipt)
        });
        let left = self.leave_display();
        let mut receipt = match (result, left) {
            (Ok(receipt), Ok(())) => receipt,
            (Err(error), _) | (_, Err(error)) => return Err(self.residual_fault(error)),
        };
        if let Some(Value::Object(released)) = &self.program.as_ref().unwrap().released {
            for (key, value) in released {
                receipt[key] = value.clone();
            }
        }
        self.finish_cleanup(receipt)
    }

    /// Census host adoptees. TERM, then KILL after a grace, each escapee proved to be
    /// this instance's; an unproved one is only named.
    fn census_escapes(&mut self) -> Result<()> {
        let mut mark = OsString::from(SESSION_MARK);
        mark.push("=");
        mark.push(&self.dir);
        let p = self.program.as_mut().unwrap();
        let started = Instant::now();
        let deadline = open_cleanup_deadline(started + Duration::from_secs(2));
        let term_until = open_cleanup_grace(started + ESCAPEE_TERM_GRACE).min(deadline);
        let (mut termed, mut killed) = (BTreeMap::new(), BTreeSet::new());
        let result = loop {
            let before = p.escaped.clone();
            let error = match census(&p.baseline, &mut p.escaped) {
                Ok(()) => break Ok(()),
                Err(error) => error,
            };
            // Only a recorded escapee is reaped: a new one earns one more census.
            let fresh = p.escaped.iter().any(|id| !before.contains(id));
            let now = Instant::now();
            let mut handles = vec![];
            for &(pid, birth) in &p.escaped {
                let Some(handle) = Pid::from_raw(pid).and_then(|q| recorded_pidfd(q, birth)) else {
                    continue;
                };
                // Ownership, once proved, survives an exit or a rewritten environment.
                if termed.contains_key(&(pid, birth)) || instance_escapee(pid, &mark) {
                    if let std::collections::btree_map::Entry::Vacant(entry) =
                        termed.entry((pid, birth))
                    {
                        entry.insert(process_name(pid));
                        let _ = pidfd_send_signal(&handle, Signal::TERM);
                    }
                    if now >= term_until && killed.insert((pid, birth)) {
                        let _ = pidfd_send_signal(&handle, Signal::KILL);
                    }
                } else {
                    continue;
                }
                handles.push(handle);
            }
            if (handles.is_empty() && !fresh) || now >= deadline {
                break Err(error);
            }
            let interval = Duration::from_millis(25);
            let wake = deadline.min(now + interval);
            let wake = if killed.len() < termed.len() {
                wake.min(term_until.max(now))
            } else {
                wake
            };
            wait_for_exit_wake(&handles, wake, interval);
        };
        if !termed.is_empty() {
            let live = |id: &(i32, u64)| p.escaped.contains(id);
            let survivors: Vec<_> = termed
                .iter()
                .filter(|(id, _)| killed.contains(*id) || live(id))
                .map(|(&(pid, _), name)| TermSurvivor {
                    pid,
                    class: "escapee",
                    name: name.clone(),
                })
                .collect();
            let exited = result.is_ok() && survivors.is_empty();
            self.close_phases.escapee_term_grace = Some(GroupTermGrace {
                timing: ClosePhase::waited(started, exited, "exited"),
                escalated: !exited,
                survivors: (!survivors.is_empty()).then_some(survivors),
            });
        }
        result
    }

    /// Leave the shared display once; the last member closes the server. The release
    /// receipt stays with the instance until its close is proved.
    fn leave_display(&mut self) -> Result<()> {
        let p = self.program.as_mut().unwrap();
        let Some(d) = p.display.clone() else {
            return Ok(());
        };
        // An expired rollback can still release an uncontended display; waiting
        // for a sibling respects the request cutoff.
        let mut c = match d.try_lock() {
            Ok(c) => c,
            Err(TryLockError::WouldBlock) => deadline_display_lock(&d).map_err(Fault::cleanup)?,
            Err(TryLockError::Poisoned(error)) => return Err(Fault::cleanup(error)),
        };
        c.members.remove(&self.dir);
        c.advance();
        let released = if c.members.is_empty() {
            match c.server.rollback() {
                Ok(server) => json!({"outcome":"closed","server":server}),
                Err(e) => {
                    c.members.insert(self.dir.clone(), None);
                    c.advance();
                    return Err(e);
                }
            }
        } else {
            let live = x11::start(c.pid.0).ok() == Some(c.pid.1);
            json!({"outcome":"retained","display_clean":false,
                "members":c.members.keys().collect::<Vec<_>>(),
                "server":{"pid":c.pid.0,"start_time":c.pid.1,"live":live}})
        };
        drop(c);
        p.display = None;
        p.released = Some(released);
        Ok(())
    }

    /// Name what a failed close left: live groups, escapees, the display and staging.
    fn residual_fault(&self, error: Fault) -> Fault {
        let mut residual: Vec<Value> = self
            .children
            .iter()
            .map(|g| json!({"kind":"process_group","pid":g.child.id(),"name":process_name(g.child.id())}))
            .collect();
        let p = self.program.as_ref().unwrap();
        residual.extend(
            p.escaped.iter().map(
                |&(pid, _)| json!({"kind":"escaped_child","pid":pid,"name":process_name(pid)}),
            ),
        );
        if p.display.is_some() {
            residual.push(json!({"kind":"private_display","display":self.display}));
        }
        if !self.staging_removed {
            residual.push(json!({"kind":"staging"}));
        }
        let display = p
            .released
            .as_ref()
            .map_or(json!("held"), |released| released["outcome"].clone());
        Fault {
            code: error.code.clone(),
            detail: json!({"cause":error.to_string(),"residual":residual,"display":display})
                .to_string(),
            rc: error.rc,
        }
    }

    pub(crate) fn open_profile(
        &mut self,
        p: &mut Candidate,
        lease: Option<fs::File>,
        desktop: Option<&Path>,
        cdp: bool,
        observer: &mut Option<ProfilePort>,
        entry: Option<(&str, Option<&str>)>,
    ) -> Result<(X, Witness, Value)> {
        self.open_profile_until(
            p,
            lease,
            desktop,
            cdp,
            observer,
            entry,
            ProfileStartup::current(Kind::Ordinary),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn open_profile_until(
        &mut self,
        p: &mut Candidate,
        lease: Option<fs::File>,
        desktop: Option<&Path>,
        cdp: bool,
        observer: &mut Option<ProfilePort>,
        entry: Option<(&str, Option<&str>)>,
        startup: ProfileStartup,
    ) -> Result<(X, Witness, Value)> {
        self.profile_launch_attempted = false;
        let ProfileStartup {
            deadline,
            seed_home,
        } = startup;
        in_time(deadline, "deadline")?;
        let mut copy = None;
        self.profile_lease = Some(if let Some(lease) = lease {
            lease
        } else {
            // The staging directory is the user-data root.
            self.profile_cloned = true;
            self.check_staging()?;
            let (clone, report) = p.copy_to(&self.dir, &self.directory, deadline)?;
            self.check_staging()?;
            let lease = clone.lease_until(deadline)?;
            *p = clone;
            copy = Some(report);
            lease
        });
        self.profile = Some(p.clone());
        if self.profile_cloned {
            // A profile that cannot be edited safely opens with its zoom.
            let _ = p.clear_zoom();
        }
        let mut dependencies = launch_dependencies();
        let (x, auth, window_events) = if let Some(auth) = desktop {
            (
                x11::connect(self.display, &x11::cookie(auth, self.display)?, None)?,
                auth.to_owned(),
                None,
            )
        } else {
            // A fixture entry opens at the legacy browser geometry.
            let screen = match entry {
                Some((_, screen)) => screen.unwrap_or("1280x900x24"),
                None => "1024x768x24",
            };
            let (x, auth, pid, start, cookie) = self.private_display(screen, deadline)?;
            dependencies["xvfb"] = self.display_dependency(pid, start)?;
            let events = self
                .owned_browser
                .then(|| {
                    x11::connect(self.display, &cookie, Some(pid))
                        .and_then(BrowserWindowEvents::arm)
                        .ok()
                })
                .flatten();
            (x, auth, events)
        };
        let display = format!(":{}", self.display);
        let mut cmd = p.command()?;
        if let Some((url, screen)) = entry {
            let dimensions = screen.unwrap_or("1280x900x24").rsplit_once('x').unwrap().0;
            cmd.arg("--window-position=0,0")
                .arg(format!("--window-size={}", dimensions.replace('x', ",")))
                .arg(url);
        }
        if self.profile_cloned {
            private_env(&mut cmd, &self.dir, &display, &auth).current_dir(&self.dir);
            if let Some(home) = seed_home {
                // Chrome builds a cache when no verified source exists.
                let _ = seed_fontconfig_cache(&home, &self.directory, deadline);
            }
            if !p.is_fresh() {
                // Fresh launches get this with the rest of their background policy.
                cmd.arg(BACKGROUND_TIMERS);
            }
            if self.owned_browser {
                cmd.args([
                    "--ozone-platform=x11",
                    "--hide-crash-restore-bubble",
                    "--disable-features=Translate",
                ]);
                let routed = match self.secrets.upstream.take() {
                    Some(upstream) => {
                        match self.secrets_route(&upstream, &display, &auth, deadline)? {
                            Route::Granted => true,
                            Route::Failed(reason) => {
                                self.secrets.reason = Some(reason);
                                false
                            }
                        }
                    }
                    None => false,
                };
                // Without the route Chrome keeps the basic store.
                if routed {
                    self.secrets.store = Some("gnome-libsecret");
                    cmd.env("DBUS_SESSION_BUS_ADDRESS", bus_address(&self.bus_socket()))
                        .arg("--password-store=gnome-libsecret");
                } else {
                    self.secrets.store = Some("basic");
                    cmd.env("DBUS_SESSION_BUS_ADDRESS", "disabled:")
                        .arg("--password-store=basic");
                }
            }
            let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
            let (tmp, directory) =
                chrome_temporary_directory(&self.temp_root, runtime.as_deref(), Path::new("/tmp"))
                    .inspect_err(|error| self.retain_external_tmp_failure(error))?;
            cmd.env("TMPDIR", &tmp);
            self.profile_tmp = Some((tmp, directory));
            // Otherwise Chrome's crash service uses the default data directory.
            cmd.env("BREAKPAD_DUMP_LOCATION", self.dir.join("Crash Reports"))
                .arg("--disable-breakpad");
            self.surroundings.lay_over(&mut cmd)?;
        } else {
            cmd.env("DISPLAY", &display)
                .env("XAUTHORITY", &auth)
                .env("GDK_BACKEND", "x11")
                .env("PATH", "/usr/bin:/bin")
                .env_remove("WAYLAND_DISPLAY")
                .stdin(Stdio::null())
                .stdout(Stdio::null());
        }
        if cdp {
            *observer = Some(ProfilePort::pipe(&mut cmd)?);
        }
        let until = deadline.min(Instant::now() + WINDOW_TIMEOUT);
        let w = self.launch_profile(p, &x, cmd, until, window_events)?;
        dependencies["chrome"] = p.witnessed_dependency(&w)?;
        in_time(deadline, "browser_window_timeout")?;
        let mut info =
            json!({"display":display,"xauthority":auth,"effective_dependencies":dependencies});
        if let Some((tmp, _)) = &self.profile_tmp {
            info["chrome_tmpdir"] = json!(tmp.to_string_lossy());
        }
        if let Some(copy) = copy {
            info["clone"] = copy;
        }
        Ok((x, w, info))
    }

    /// Launch Chrome on a fresh private root in this staging tree, leased through teardown.
    pub(crate) fn open_fixture(
        &mut self,
        url: &str,
        observer: &mut Option<ProfilePort>,
    ) -> Result<(X, Witness, Candidate, Value)> {
        let startup = ProfileStartup::current(Kind::Ordinary);
        let mut p = self.fresh_browser_profile()?;
        let lease = p.lease()?;
        let (x, w, info) = self.open_profile_until(
            &mut p,
            Some(lease),
            None,
            true,
            observer,
            Some((url, None)),
            startup,
        )?;
        Ok((x, w, p, info))
    }

    fn fresh_browser_profile(&mut self) -> Result<Candidate> {
        self.profile_cloned = true;
        self.check_staging()?;
        let path = self.dir.join("chrome");
        let root = create_private_directory(&path)?;
        let default = profile::create_directory(&root, c"Default")?;
        self.fixture_root = Some((path.clone(), root));
        let preferences = fd::openat(
            &default,
            "Preferences",
            fd::OFlags::WRONLY
                | fd::OFlags::CREATE
                | fd::OFlags::EXCL
                | fd::OFlags::NOFOLLOW
                | fd::OFlags::CLOEXEC,
            fd::Mode::RUSR | fd::Mode::WUSR,
        )?;
        fs::File::from(preferences).write_all(
            br#"{"autofill":{"profile_enabled":false,"credit_card_enabled":false,"enabled":false},
                 "credentials_enable_service":false,"profile":{"password_manager_enabled":false}}"#,
        )?;
        self.check_root()?;
        profile::fixture(&path)
    }

    /// `secrets_bus` is the keyring bus for a clone of a real profile; `secrets_access` is the
    /// caller's opt-out. Fresh and `seeded` (handle-seeded, not the account's) profiles never
    /// get the route.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn open_owned_browser(
        &mut self,
        source: Option<Candidate>,
        url: &str,
        screen: &str,
        identity: &FileIdentity,
        observer: &mut Option<ProfilePort>,
        secrets_access: bool,
        secrets_bus: Option<String>,
        seeded: bool,
    ) -> Result<(X, Witness, Candidate, Value, Option<Value>)> {
        self.open_owned_browser_until(
            source,
            url,
            screen,
            identity,
            observer,
            secrets_access,
            secrets_bus,
            seeded,
            ProfileStartup::current(Kind::OwnedOpen),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn open_owned_browser_until(
        &mut self,
        source: Option<Candidate>,
        url: &str,
        screen: &str,
        identity: &FileIdentity,
        observer: &mut Option<ProfilePort>,
        secrets_access: bool,
        secrets_bus: Option<String>,
        seeded: bool,
        startup: ProfileStartup,
    ) -> Result<(X, Witness, Candidate, Value, Option<Value>)> {
        in_time(startup.deadline, "deadline")?;
        self.owned_browser = true;
        let account = source.is_some() && !seeded;
        let secrets_bus = secrets_bus.filter(|_| account && secrets_access);
        self.secrets = Secrets {
            reason: if !account {
                Some("disabled_by_policy")
            } else if !secrets_access {
                Some("opt_out")
            } else if secrets_bus.is_none() {
                Some("bus_unavailable")
            } else {
                None
            },
            upstream: secrets_bus,
            ..Secrets::default()
        };
        let prepare_fault = |error| browser_open_stage(error, "profile_prepare", None);
        let (mut p, clone) = if let Some(source) = source {
            self.profile_cloned = true;
            self.check_staging()?;
            let (mut clone, receipt, source) = source
                .copy_owned_to(&self.dir, &self.directory, startup.deadline)
                .map_err(|e| browser_open_stage(e, "profile_clone", None))?;
            self.source_access = Some(SourceAccess::new(source));
            self.check_staging()?;
            clone.prepare().map_err(prepare_fault)?;
            (clone, Some(receipt))
        } else {
            (self.fresh_browser_profile().map_err(prepare_fault)?, None)
        };
        p.check_browser_image(identity)?;
        let lease = p.lease_until(startup.deadline)?;
        let (x, w, info) =
            self.launch_owned_browser(&mut p, lease, observer, (url, screen), startup)?;
        Ok((x, w, p, info, clone))
    }

    /// Open Chrome on a leased persistent profile. The profile stays outside the staging tree,
    /// so teardown removes everything but the profile. It never gets the account's keyring.
    pub(crate) fn open_persistent_browser(
        &mut self,
        profile: Persistent,
        url: &str,
        screen: &str,
        identity: &FileIdentity,
        observer: &mut Option<ProfilePort>,
    ) -> Result<(X, Witness, Candidate, Value)> {
        let startup = ProfileStartup::current(Kind::OwnedOpen);
        in_time(startup.deadline, "deadline")?;
        self.owned_browser = true;
        self.secrets.reason = Some("disabled_by_policy");
        self.profile_cloned = true;
        self.persistent = true;
        let Persistent {
            candidate: mut p,
            root,
            ..
        } = profile;
        let lease = root.try_clone().map_err(startup_io)?;
        self.check_staging()
            .and_then(|()| check_private_directory(&p.root, &root))
            .and_then(|()| profile::track_staging(&self.dir))
            .map_err(|e| browser_open_stage(e, "profile_prepare", None))?;
        self.fixture_root = Some((p.root.clone(), root));
        p.check_browser_image(identity)?;
        let (x, w, info) =
            self.launch_owned_browser(&mut p, lease, observer, (url, screen), startup)?;
        Ok((x, w, p, info))
    }

    fn launch_owned_browser(
        &mut self,
        p: &mut Candidate,
        lease: fs::File,
        observer: &mut Option<ProfilePort>,
        (url, screen): (&str, &str),
        startup: ProfileStartup,
    ) -> Result<(X, Witness, Value)> {
        self.open_profile_until(
            p,
            Some(lease),
            None,
            true,
            observer,
            Some((url, Some(screen))),
            startup,
        )
        .map_err(|e| {
            if self.profile_launch_attempted {
                with_launch_stderr(e, "browser_launch", self.profile_group())
            } else {
                browser_open_stage(e, "browser_launch", None)
            }
        })
    }

    /// After owned_ready checked the exact browser switches on the CDP pipe.
    pub(crate) fn confirm_clone_argv(&mut self) {
        if let Some(access) = &mut self.source_access {
            access.clone_argv = Some(true);
        }
    }

    pub(crate) fn sample_source_access(&mut self) -> Option<Value> {
        let access = self.source_access.as_ref()?;
        let mut complete = false;
        let mut peak = 0;
        if let Some((group, owner)) = self.profile_group().zip(self.owner) {
            // Repeat a racing sample; hits from incomplete attempts count.
            for _ in 0..3 {
                let Ok(processes) = browser_processes(&self.dir, group, owner) else {
                    continue;
                };
                let mut hits = 0;
                let mut covered = true;
                for &(pid, birth) in &processes {
                    let (count, scanned) = source_fds(&access.source, pid, birth);
                    hits += count;
                    covered &= scanned;
                }
                peak = peak.max(hits);
                if covered
                    && browser_processes(&self.dir, group, owner)
                        .is_ok_and(|after| after == processes)
                {
                    complete = true;
                    break;
                }
            }
        }
        let access = self.source_access.as_mut().unwrap();
        access.samples += 1;
        access.peak = Some(access.peak.unwrap_or_default().max(peak));
        access.complete &= complete;
        Some(access.receipt())
    }

    /// Ask the bus behind the route which names exist; keep its owner answer.
    fn names_behind(&mut self, until: Instant) -> Result<(Option<String>, bool)> {
        let answer = names_behind(&self.bus_socket(), until);
        let scoped = match &answer {
            Ok((owner, true)) => Some(owner.as_ref()),
            _ => None,
        };
        self.secrets.owner = scoped.map(|owner| owner.is_some());
        self.secrets.proved = answer.as_ref().ok().map(|(_, proved)| *proved);
        if let Ok(mut calls) = self.secrets.calls.lock() {
            calls.owner = scoped.flatten().cloned();
        }
        answer
    }

    /// Start and scope-check the keyring route before the browser sees it; an unavailable
    /// route leaves the basic store. No browser or keyring message is read.
    fn secrets_route(
        &mut self,
        upstream: &str,
        display: &str,
        auth: &Path,
        deadline: Instant,
    ) -> Result<Route> {
        let until = deadline.min(Instant::now() + startup_span(4.0));
        if !session_bus(upstream) {
            return Ok(Route::Failed("bus_unavailable"));
        }
        if Instant::now() >= until {
            return Ok(Route::Failed("bus_unreachable"));
        }
        let binary = Executable::system("xdg-dbus-proxy", "secrets_proxy_unavailable");
        #[cfg(test)]
        let binary = binary.or_else(|error| SECRETS_PROXY_FIXTURE.take().ok_or(error));
        let Ok(binary) = binary else {
            return Ok(Route::Failed("proxy_unavailable"));
        };
        let socket = match self.allocate_bus_socket() {
            Ok(socket) => socket,
            Err(error) if error.code == STAGING_CLEANUP_UNPROVED => return Err(error),
            Err(_) => return Ok(Route::Failed("socket_path_unavailable")),
        };
        if present(&socket)? {
            return Ok(Route::Failed("socket_path_unavailable"));
        }
        let mut cmd = binary.command();
        cmd.arg(upstream).arg(&socket).args([
            "--filter",
            "--log",
            "--talk=org.freedesktop.secrets",
        ]);
        private_env(&mut cmd, &self.dir, display, auth)
            .current_dir(&self.dir)
            .stdout(Stdio::piped());
        if Instant::now() >= until {
            return Ok(Route::Failed("bus_unreachable"));
        }
        let index = self.children.len();
        let spawned = self.spawn(&mut cmd, Stdio::piped(), None);
        let Some(group) = self.children.get_mut(index) else {
            return Ok(Route::Failed("proxy_unavailable"));
        };
        self.secrets.proxy = Some(SecretsProxy {
            pid: group.child.id(),
            start: group.since,
            socket,
            socket_pending: true,
        });
        let (pid, start) = match spawned {
            Ok(identity) => identity,
            Err(_) => {
                self.retire_failed_proxy(index, deadline)?;
                return Ok(Route::Failed("proxy_unavailable"));
            }
        };
        let (out, err) = (group.child.stdout.take(), group.child.stderr.take());
        let pipes: [Option<Box<dyn Read + Send>>; 2] =
            [out.map(|p| Box::new(p) as _), err.map(|p| Box::new(p) as _)];
        for pipe in pipes.into_iter().flatten() {
            let calls = Arc::clone(&self.secrets.calls);
            thread::spawn(move || tally(pipe, calls));
        }
        // The socket exists before the proxy listens: ask until the bus answers.
        let mut answer = Err("bus_unreachable");
        while Instant::now() < until {
            if self.children.last().unwrap().exited()? {
                answer = Err("proxy_failed");
                break;
            }
            match self.names_behind(until) {
                // An on-demand service may have an owner by now.
                Ok((_, true)) if Instant::now() < until => {
                    answer = Ok(());
                    break;
                }
                Ok((_, true)) => break,
                Ok(_) => {
                    answer = Err("scope_unproved");
                    break;
                }
                Err(_) => {
                    retry_poll(until);
                }
            }
        }
        self.secrets.image = Some(binary.image.clone());
        let reason = answer
            .err()
            .or_else(|| {
                binary
                    .image
                    .witnessed(pid, start, "secrets_proxy_unproved")
                    .err()
                    .map(|_| "proxy_failed")
            })
            .or_else(|| (Instant::now() >= until).then_some("bus_unreachable"));
        match reason {
            None => {
                self.remember(self.bus_socket())?;
                self.secrets.proxy.as_mut().unwrap().socket_pending = false;
                self.secrets.granted = true;
                Ok(Route::Granted)
            }
            Some(reason) => {
                self.retire_failed_proxy(index, deadline)?;
                self.secrets.owner = None;
                self.secrets.proved = None;
                if let Ok(mut calls) = self.secrets.calls.lock() {
                    calls.owner = None;
                }
                Ok(Route::Failed(reason))
            }
        }
    }

    fn retire_failed_proxy(&mut self, index: usize, deadline: Instant) -> Result<()> {
        // At the cutoff, rollback owns the group and pending socket.
        in_time(deadline, "deadline")?;
        if let Err(error) = self.reap_group(index) {
            in_time(deadline, "deadline")?;
            return Err(error);
        }
        self.remove_pending_proxy_socket()
    }

    fn remove_pending_proxy_socket(&mut self) -> Result<()> {
        let Some(proxy) = self
            .secrets
            .proxy
            .as_mut()
            .filter(|proxy| proxy.socket_pending)
        else {
            return Ok(());
        };
        let (path, directory) = self
            .socket_dir
            .as_ref()
            .map_or((self.dir.as_path(), &self.directory), |(path, dir)| {
                (path.as_path(), dir)
            });
        check_private_directory(path, directory).map_err(Fault::cleanup)?;
        match fd::statat(directory, SECRETS_SOCKET, fd::AtFlags::SYMLINK_NOFOLLOW) {
            Ok(entry) => {
                require(
                    fd::FileType::from_raw_mode(entry.st_mode) == fd::FileType::Socket,
                    "proxy_socket_replaced",
                )
                .map_err(Fault::cleanup)?;
                fd::unlinkat(directory, SECRETS_SOCKET, fd::AtFlags::empty())
                    .map_err(Fault::cleanup)?;
            }
            Err(Errno::NOENT) => (),
            Err(error) => return Err(Fault::cleanup(error)),
        }
        proxy.socket_pending = false;
        Ok(())
    }

    /// Release the group and record its receipt only after proving disappearance.
    fn reap_group(&mut self, index: usize) -> Result<()> {
        let group = &mut self.children[index];
        let app = self.program.as_ref().and_then(|p| p.app);
        let is_profile = self.profile_child == Some(group.pgid);
        if is_profile || app == Some(group.pgid) {
            group.close_with_term_grace(
                Some(&mut self.close_phases),
                is_profile && self.owned_browser && self.notified,
            )?;
        } else {
            group.close()?;
        }
        let group = self.children.remove(index);
        if let Ok(mut launched) = LAUNCHED.lock() {
            launched.remove(&group.pgid.as_raw_pid());
        }
        self.reaped
            .push(json!({"pid":group.child.id(),"start_time":group.since}));
        Ok(())
    }

    /// The route once the browser is open: grant, store, and whether the keyring is
    /// unreachable rather than refused by the site.
    pub(crate) fn secrets_receipt(&mut self) -> Value {
        // Only a standing route is asked again; a failed one's socket is gone.
        if self.secrets.granted {
            let until = child_deadline(4.0, startup_span(4.0));
            let _ = self.names_behind(until);
        }
        let secrets = &self.secrets;
        let granted = secrets.granted;
        let calls = secrets
            .calls
            .lock()
            .map(|calls| (calls.keyring, calls.refused))
            .unwrap_or_default();
        let (keyring_reachability, diagnosis) = match (granted, secrets.owner) {
            (true, Some(true)) => ("reachable", "keyring_reachable"),
            (true, Some(false)) => ("unreachable", "keyring_unreachable"),
            (true, None) => ("unknown", "unknown"),
            (false, _) if matches!(secrets.reason, Some("disabled_by_policy" | "opt_out")) => {
                ("not_requested", "secrets_disabled")
            }
            (false, _) => ("unreachable", "keyring_unreachable"),
        };
        let mut receipt = json!({
            "secrets_grant": if granted { "scoped_proxy" } else { "none" },
            "session_bus": if granted { "scoped_proxy" } else { "disabled_by_policy" },
            "scope": if granted && secrets.proved == Some(true) { SECRETS } else { "none" },
            "route": granted.then_some("xdg-dbus-proxy"),
            "proxy_identity": granted.then(|| json!({
                "pid": secrets.proxy.as_ref().map(|proxy| proxy.pid),
                "start_time": secrets.proxy.as_ref().and_then(|proxy| proxy.start),
                "image": secrets.image,
            })),
            "reason": secrets.reason,
            "password_store_requested": secrets.store,
            "service_owner": secrets.owner,
            "scope_proved": secrets.proved.filter(|_| granted),
            "browser_calls": granted.then(|| json!({"keyring": calls.0, "refused": calls.1})),
            "keyring_reachability": keyring_reachability,
            "diagnosis": diagnosis,
            "site_decision": "unknown",
        });
        if granted && self.socket_dir.is_some() {
            receipt["socket_path"] = json!(self.bus_socket());
        }
        receipt
    }

    /// Whether the proxy is gone and its socket left the staging tree.
    fn secrets_removal(&self) -> Value {
        let Some(proxy) = &self.secrets.proxy else {
            return json!({"proxy":null,"proxy_lifecycle":"not_created","socket_absent":null,
                          "removal_proved":true});
        };
        let reaped = self
            .reaped
            .iter()
            .any(|row| row["pid"] == proxy.pid && row["start_time"] == json!(proxy.start));
        let absent = present(&proxy.socket).ok().map(|exists| !exists);
        json!({
            "proxy": {"pid": proxy.pid, "start_time": proxy.start},
            "proxy_lifecycle": if !reaped {
                "unproved"
            } else if self.secrets.granted {
                "reaped"
            } else {
                "retired_at_open"
            },
            "socket_absent": absent,
            "removal_proved": reaped && absent == Some(true),
        })
    }

    fn launch_profile(
        &mut self,
        p: &mut Candidate,
        x: &X,
        mut cmd: Command,
        until: Instant,
        window_events: Option<BrowserWindowEvents>,
    ) -> Result<Witness> {
        in_time(until, "browser_window_timeout")?;
        let next = self.children.len();
        self.profile_launch_attempted = true;
        let launched = self.launch_application(&mut cmd);
        self.profile_child = self.children.get(next).map(|group| group.pgid);
        launched?;
        drop(cmd);
        let group = self.children.last().unwrap();
        let wake = window_events.and_then(|events| events.watch(group.pgid, until).ok());
        let mut saw_window = false;
        loop {
            require(!group.exited()?, "launcher_exited")?;
            if Instant::now() >= until {
                return Err(Fault::refuse(if saw_window {
                    "window_profile_unproved"
                } else {
                    "browser_window_timeout"
                }));
            }
            if let Some(holder) = p.native_owner()? {
                let pid = holder.pid;
                let owner = owned_profile_process(pid, group.pgid)?;
                let birth = x11::start(pid)?;
                let mut found = None;
                if self.profile_cloned && self.profile_markers.is_none() {
                    self.profile_markers = Some(self.witness_markers(holder)?);
                }
                self.owner = Some((owner, birth));
                let clients = profile_clients(x, pid, birth)?;
                saw_window |= !clients.is_empty();
                for w in clients {
                    match p.startup_seal(x, &w) {
                        Ok(seal) => {
                            require(found.replace((w, seal)).is_none(), "ambiguous_window")?
                        }
                        Err(e)
                            if matches!(
                                e.code.as_str(),
                                "application_mismatch"
                                    | "profile_uninitialized"
                                    | "window_profile_unproved"
                                    | "stale_target"
                            ) => {}
                        Err(e) => return Err(e),
                    }
                }
                if let Some((w, seal)) = found {
                    require(!group.exited()?, "launcher_exited")?;
                    in_time(until, "window_profile_unproved")?;
                    if self.profile_cloned {
                        self.profile_markers = Some(self.witness_markers(holder)?);
                    }
                    in_time(until, "window_profile_unproved")?;
                    p.seal(seal);
                    self.profile = Some(p.clone());
                    return Ok(w);
                }
            }
            if let Some(wake) = &wake {
                wake.wait(until);
            } else {
                retry_poll(until);
            }
        }
    }

    fn witness_markers(&self, holder: profile::NativeOwner) -> Result<profile::NativeMarkers> {
        if self.persistent {
            profile::NativeMarkers::witnessed_persistent(self.singleton_root(), holder)
        } else {
            profile::NativeMarkers::witnessed(self.singleton_root(), holder)
        }
    }

    fn profile_group(&self) -> Option<&Group> {
        self.children
            .iter()
            .find(|g| !g.reaped && Some(g.pgid) == self.profile_child)
    }

    fn notify(&self, x: &X, w: &Witness, p: &Candidate) -> Result<bool> {
        let pid = Pid::from_raw(i32::try_from(w.pid).map_err(Fault::runtime)?)
            .ok_or_else(|| Fault::refuse("invalid_child_group"))?;
        let Some(group) = self
            .profile_group()
            .filter(|g| in_profile_group(pid, g.pgid))
        else {
            return Ok(false);
        };
        // A browser that already left (as when its session bus goes) has nothing to
        // notify; its group drains as not notified.
        if group.exited()? {
            return Ok(false);
        }
        delete_window(x, w, |now| p.witness(x, now, false))
    }

    /// Ask a live Program's main window to close and give its app group a bounded exit.
    /// A refusal, an unsupported protocol or a late exit leaves the group to drain.
    fn notify_program(&mut self, x: &X, w: &Witness) {
        self.notified = false;
        let app = self.program.as_ref().and_then(|p| p.app);
        let Some(group) = self
            .children
            .iter()
            .find(|g| !g.reaped && Some(g.pgid) == app)
        else {
            return;
        };
        if !member(w.pid, group.pgid) || group.exited().unwrap_or(true) {
            return;
        }
        let handle = pidfd_open(group.pgid, PidfdFlags::empty()).ok();
        if !matches!(
            with_open_cleanup_grace(|| delete_window(x, w, |_| Ok(()))),
            Ok(true)
        ) {
            return;
        }
        let started = Instant::now();
        let until = open_cleanup_grace(started + PROGRAM_NOTIFY_GRACE);
        let exited = group
            .wait_exit(handle.as_ref(), until, Duration::from_millis(10))
            .unwrap_or(false);
        self.notified = exited;
        self.close_phases.program_exit_after_notify =
            Some(ClosePhase::waited(started, exited, "exited"));
    }

    pub(crate) fn finish_with(
        &mut self,
        x: &X,
        w: &Witness,
        after_notify: impl FnOnce(),
    ) -> Result<Value> {
        if self.profile.is_none() && self.program.is_some() {
            self.notify_program(x, w);
        }
        self.finish_with_notification(|owned, profile| owned.notify(x, w, profile), after_notify)
    }

    fn finish_with_notification(
        &mut self,
        notify: impl FnOnce(&Self, &Candidate) -> Result<bool>,
        after_notify: impl FnOnce(),
    ) -> Result<Value> {
        self.sample_source_access();
        let Some(profile) = &self.profile else {
            after_notify();
            return if self.program.is_some() {
                self.close_instance()
            } else {
                self.close()
            };
        };
        // The closing pipe asks a persistent browser to end with all its windows.
        let notification = if self.persistent {
            Ok(false)
        } else if !self.profile_cloned || self.check_profile_roots().is_ok() {
            let started = Instant::now();
            let notification = with_open_cleanup_grace(|| notify(self, profile));
            if self.owned_browser
                && let Ok(sent) = notification
            {
                self.close_phases.window_notify = Some(ClosePhase::finished(
                    started,
                    if sent { "sent" } else { "not_sent" },
                ));
            }
            notification
        } else {
            Ok(false)
        };
        let release_started = Instant::now();
        after_notify();
        if self.owned_browser {
            self.close_phases.cdp_release = Some(ClosePhase::finished(release_started, "released"));
        }
        self.notified = false;
        if matches!(notification, Ok(true)) {
            let phase = wait_idle(profile, Duration::from_secs(3));
            self.notified = phase.outcome == "idle";
            self.close_phases.profile_idle_after_notify = Some(phase);
        }
        match (notification, self.rollback()) {
            (Err(first), Err(residual)) => Err(Fault::cleanup(format!("{first}; {residual}"))),
            // A proved rollback settles the close even when the display could not be notified.
            (_, result) => result,
        }
    }
    pub fn rollback(&mut self) -> Result<Value> {
        #[cfg(test)]
        AUDISS39_ROLLBACK_CUTOFF.set(open_cleanup_end());
        if self.program.is_some() {
            return self.close_instance();
        }
        self.teardown()
    }
    fn teardown(&mut self) -> Result<Value> {
        let receipt = self.close_owned()?;
        self.remove_staging()?;
        self.finish_cleanup(receipt)
    }
    /// Unlink the pinned staging tree once nothing it holds is outstanding.
    fn remove_staging(&mut self) -> Result<()> {
        if !self.profile_cloned
            && self.children.is_empty()
            && self.resources.is_empty()
            && !self.bound_display
            && !self.staging_removed
        {
            remove_private_directory(&self.dir, &self.directory)?;
            self.staging_removed = true;
        }
        Ok(())
    }
    pub fn close(&mut self) -> Result<Value> {
        let receipt = self.close_owned()?;
        self.finish_cleanup(receipt)
    }

    fn finish_cleanup(&self, receipt: Value) -> Result<Value> {
        // The saved fault keeps custody after all other proved cleanup.
        if let Some(error) = &self.external_tmp_cleanup_error {
            return Err(Fault::cleanup(error));
        }
        Ok(receipt)
    }

    /// Chrome ends by itself once its CDP pipe closes, and writes its state first. TERM ends it
    /// at once and can lose the last cookies, so a persistent profile gets this wait before it.
    fn await_persistent_exit(&mut self) {
        let Some((profile, group)) =
            self.profile.as_ref().zip(self.profile_group()).filter(|_| {
                self.persistent && self.close_phases.profile_idle_after_notify.is_none()
            })
        else {
            return;
        };
        let started = Instant::now();
        let until = open_cleanup_grace(started + PERSISTENT_EXIT_GRACE);
        // The network helper that holds the cookies can outlive the browser, so wait for both.
        while !group.live_members().is_ok_and(|live| live.is_empty()) && Instant::now() < until {
            thread::sleep(Duration::from_millis(20));
        }
        let idle = profile.native_idle().is_ok();
        self.notified = idle;
        self.close_phases.profile_idle_after_notify =
            Some(ClosePhase::waited(started, idle, "idle"));
    }

    fn prove_clone_idle(&self) -> Result<()> {
        if self.persistent {
            return self
                .fixture_root
                .as_ref()
                .map_or(Ok(()), |(_, root)| Persistent::retire(root));
        }
        let profile = self.profile.as_ref();
        if let Some(profile) = profile {
            let root = self
                .fixture_root
                .as_ref()
                .map_or(&self.dir, |(path, _)| path);
            require(&profile.root == root, "staging_replaced")?;
        }
        // Only a symlink is Chrome's native lock; other entries drain with the tree.
        match fd::statat(
            self.singleton_root(),
            "SingletonLock",
            fd::AtFlags::SYMLINK_NOFOLLOW,
        ) {
            Ok(entry) if fd::FileType::from_raw_mode(entry.st_mode) == fd::FileType::Symlink => (),
            Ok(_) | Err(Errno::NOENT) => return Ok(()),
            Err(error) => return Err(Fault::cleanup(error)),
        }
        let profile = profile.ok_or_else(|| Fault::cleanup("clone profile unproved"))?;
        if let Some(owner) = profile.native_owner()? {
            let pid = Pid::from_raw(i32::try_from(owner.pid).map_err(Fault::cleanup)?)
                .ok_or_else(|| Fault::cleanup("clone owner unproved"))?;
            require(test_kill_process(pid) == Err(Errno::SRCH), "profile_busy")?;
        }
        Ok(())
    }

    fn close_owned(&mut self) -> Result<Value> {
        let mut first = None;
        self.await_persistent_exit();
        if let Some((pid, birth)) = self.owner.take()
            && pid.as_raw_pid() > 1
            && let Some(group) = self.profile_group()
            && !self.notified
            && let Ok(handle) = pidfd_open(pid, PidfdFlags::empty())
            && in_profile_group(pid, group.pgid)
            && x11::start(pid.as_raw_pid() as u32).ok() == Some(birth)
        {
            match pidfd_send_signal(handle, Signal::TERM) {
                Ok(()) => {
                    if let Some(profile) = &self.profile
                        && (!self.profile_cloned || self.check_profile_roots().is_ok())
                    {
                        self.close_phases.profile_idle_after_owner_term =
                            Some(wait_idle(profile, Duration::from_secs(2)));
                    }
                }
                Err(Errno::SRCH) => (),
                Err(e) => first = Some(Fault::cleanup(e)),
            }
        }
        for i in (0..self.children.len()).rev() {
            cleanup_proved(self.reap_group(i), &mut first);
        }
        if !self.children.is_empty() {
            return Err(first.unwrap());
        }
        self.program_bus_service.take();
        let cleanup_started = Instant::now();
        let proxy_socket_gone = cleanup_proved(self.remove_pending_proxy_socket(), &mut first);
        let helpers_gone = !self.profile_cloned
            || self.staging_removed
            || cleanup_proved(reap_profile_crashpad(&self.dir), &mut first);
        let staging_proved = !self.profile_cloned
            || self.staging_removed
            || cleanup_proved(self.check_root(), &mut first);
        let display_socket = x11::xsocket(self.display);
        self.resources.retain(|(path, entry)| {
            let (dir, name) = match path.strip_prefix(&self.dir) {
                Ok(name) if self.profile_cloned => {
                    if !staging_proved {
                        return true;
                    }
                    (self.directory.as_fd(), name)
                }
                _ => (fd::CWD, path.as_path()),
            };
            let result = (|| {
                if path == &display_socket {
                    match probe_display_socket(path) {
                        Err(Errno::NOENT) => return Ok(()),
                        Err(Errno::CONNREFUSED) => (),
                        _ => return Err(Fault::cleanup("display socket still reachable")),
                    }
                }
                let pinned = fd::fstat(entry).map_err(Fault::cleanup)?;
                match fd::statat(dir, name, fd::AtFlags::SYMLINK_NOFOLLOW) {
                    Ok(m) if (m.st_dev, m.st_ino) == (pinned.st_dev, pinned.st_ino) => {
                        fd::unlinkat(dir, name, fd::AtFlags::empty()).map_err(Fault::cleanup)
                    }
                    Ok(_) => Err(Fault::cleanup("owned path replaced")),
                    Err(Errno::NOENT) => Ok(()),
                    Err(e) => Err(Fault::cleanup(e)),
                }
            })();
            if let Err(e) = result {
                first.get_or_insert(e);
                true
            } else {
                false
            }
        });
        if self.bound_display {
            let lock = display_lock_path(self.display);
            match present(&display_socket)
                .and_then(|socket| present(&lock).map(|lock| socket || lock))
            {
                Ok(false) => self.bound_display = false,
                Ok(true) => {
                    first.get_or_insert_with(|| Fault::cleanup("residual display socket or lock"));
                }
                Err(e) => {
                    first.get_or_insert_with(|| Fault::cleanup(e));
                }
            }
        }
        if !self.profile_cloned {
            if self.profile_child.is_none() {
                self.profile_lease.take();
            } else if !self.owned_browser
                && let Some(p) = &self.profile
            {
                // A retained or foreign marker blocks a new lease on its own.
                let native = p.native_idle();
                if native.is_ok() || native.as_ref().is_err_and(|e| e.code == "profile_busy") {
                    self.profile_lease.take();
                }
                if cleanup_proved(native, &mut first) {
                    self.profile_child = None;
                }
            }
        }
        if self.profile_cloned && helpers_gone {
            if staging_proved
                && proxy_socket_gone
                && !self.staging_removed
                && self
                    .resources
                    .iter()
                    .all(|(path, _)| !path.starts_with(&self.dir))
                && cleanup_proved(self.prove_clone_idle(), &mut first)
            {
                // Retire witnessed legacy markers in order; the tree drain covers later ones.
                if !self.owned_browser
                    && let Some(markers) = &self.profile_markers
                {
                    let _ = markers.release(self.singleton_root());
                }
                if cleanup_proved(
                    remove_private_directory(&self.dir, &self.directory),
                    &mut first,
                ) {
                    self.staging_removed = true;
                    self.profile_child = None;
                    self.profile_lease.take();
                    if self.persistent {
                        // The profile stays. Its lease ends with the last handle on it.
                        self.fixture_root = None;
                    }
                }
            }
            if cleanup_proved(remove_optional_directory(&self.profile_tmp), &mut first) {
                self.profile_tmp = None;
            }
        }
        if let Some(e) = first {
            return Err(e);
        }
        remove_optional_directory(&self.socket_dir)?;
        if self.owned_browser && self.profile_cloned && self.staging_removed {
            self.close_phases.profile_cleanup = Some(ClosePhase::finished(
                cleanup_started,
                if self.persistent { "kept" } else { "removed" },
            ));
        }
        let forced = self
            .close_phases
            .group_term_grace
            .as_ref()
            .is_some_and(|phase| phase.escalated);
        let method = if self.notified && !forced {
            "graceful"
        } else {
            "group_drain"
        };
        let mut receipt = json!({"reaped":self.reaped,"display_clean":true,"close_method":method});
        if self.owned_browser || forced || self.program.is_some() {
            receipt["close_phases"] = json!(self.close_phases);
        }
        if self.owned_browser {
            receipt["outcome"] = json!("closed");
            if let Some(access) = &self.source_access {
                receipt["source_access"] = access.receipt();
            }
            receipt["secrets"] = self.secrets_removal();
        }
        self.socket_dir = None;
        Ok(receipt)
    }
}

pub fn attach(display: u16, auth: &Path, xid: u32, pid: u32, since: u64) -> Result<(X, Witness)> {
    let x = x11::connect(display, &x11::cookie(auth, display)?, None)?;
    let w = x11::witness(&x, xid, pid, since)?;
    Ok((x, w))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{SocketAddr, UnixListener};

    /// A display is unused only when neither its files nor its abstract X socket exist:
    /// a server whose files were removed, or that lives in another mount namespace,
    /// still holds `@/tmp/.X11-unix/X{n}` and makes a fresh Xvfb exit with status 1.
    pub(crate) fn display_unused(n: u16) -> bool {
        let address = SocketAddr::from_abstract_name(format!("/tmp/.X11-unix/X{n}")).unwrap();
        !x11::xsocket(n).exists()
            && !display_lock_path(n).exists()
            && UnixListener::bind_addr(&address).is_ok()
    }

    /// Put a second session on the display.
    pub(crate) fn share(display: &Display) {
        let mut d = display.lock().unwrap();
        for member in ["first", "second"] {
            d.members.insert(member.into(), None);
        }
    }

    pub(crate) fn custody(work: &Path) -> Display {
        DisplayCustody::new(Owned::new(work, 200).unwrap(), "1024x768x24".into())
    }

    pub(crate) fn authenticated_custody(display: &x11::tests::TestDisplay) -> Display {
        let custody = custody(&display.work);
        {
            let mut d = custody.lock().unwrap();
            (d.server.display, d.cookie, d.pid) = display.identity();
        }
        custody
    }
}

#[cfg(test)]
type StartupDisplayBarrier = std::cell::RefCell<Option<Box<dyn FnOnce(Instant, &Path)>>>;

#[cfg(test)]
type StartupProgramBarrier = std::cell::RefCell<Option<Box<dyn FnOnce(u32, u32)>>>;

#[cfg(test)]
type DisplayTestHook = std::cell::RefCell<Option<Box<dyn FnOnce(u16, u32)>>>;

#[cfg(test)]
type ProgramSelectionObserver = std::cell::RefCell<Option<Box<dyn FnMut(&X, u32)>>>;

#[cfg(test)]
thread_local! {
    pub(crate) static BEFORE_STARTUP_DISPLAY_SPAWN: StartupDisplayBarrier = const { std::cell::RefCell::new(None) };
    static LOSTX1_DISPLAY_READY: DisplayTestHook = const { std::cell::RefCell::new(None) };
    static LOSTX1_LOCK_READ: DisplayTestHook = const { std::cell::RefCell::new(None) };
    pub(crate) static AUDISS39_STARTUP_SPAWNS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(crate) static AUDISS39_PROGRAM_SPAWNED: StartupProgramBarrier = const { std::cell::RefCell::new(None) };
    pub(crate) static AUDISS39_ROLLBACK_CUTOFF: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
    static GTE_GROUP_BIRTH_ERROR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static GTE_CENSUS_READ_ERROR: std::cell::Cell<Option<(u32, Errno)>> = const { std::cell::Cell::new(None) };
    static GTE_PROGRAM_WINDOW: std::cell::Cell<Option<Duration>> = const { std::cell::Cell::new(None) };
    static PROGRAM_SELECTED: ProgramSelectionObserver = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn gte_census_stat(pid: Pid, stat: io::Result<String>) -> io::Result<String> {
    match GTE_CENSUS_READ_ERROR.get() {
        Some((target, error)) if pid.as_raw_pid() as u32 == target => {
            Err(io::Error::from_raw_os_error(error.raw_os_error()))
        }
        _ => stat,
    }
}
