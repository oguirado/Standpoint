//! A control stream owns exactly one private target until return or disconnect.
use super::*;
use crate::x11::{inject, position};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Input {
    Key {
        code: u8,
        symbols: Vec<u32>,
        down: bool,
    },
    Button {
        button: u8,
        down: bool,
        x: u16,
        y: u16,
    },
    Motion {
        x: u16,
        y: u16,
    },
    Return,
}

#[derive(Default)]
pub(super) enum Holder {
    #[default]
    Ai,
    Taking(String),
    Human {
        lease: String,
        geometry: u64,
        epoch: u64,
        /// What the input is aimed at: the drawable proved at take, or the last picture that the
        /// person got of a screen of our own.
        target: Box<Witness>,
        /// The windows that were there at the last press or key.
        known: HashSet<u32>,
        keys: HashSet<u8>,
        buttons: HashSet<u8>,
    },
    Fenced,
}
impl Holder {
    pub(super) fn name(&self) -> &'static str {
        match self {
            Self::Taking(_) => "draining",
            Self::Ai => "ai",
            Self::Human { .. } => "human",
            Self::Fenced => "fenced",
        }
    }
    pub(super) fn ai(&self) -> Result<()> {
        require(matches!(self, Self::Ai), "custody_unavailable")
    }
}

pub fn retryable_delivery(e: &Fault) -> bool {
    e.rc == 2
        && matches!(
            e.code.as_str(),
            "held_input"
                | "invalid_key_transition"
                | "invalid_button_transition"
                | "outside_viewport"
        )
}
pub fn retryable_reconciliation(e: &Fault) -> bool {
    e.rc == 2
        && matches!(
            e.code.as_str(),
            "invalid_document"
                | "human_edit_unreconciled"
                | "unstable_document"
                | "buffer_mismatch"
        )
}

fn server_keys(x: &X) -> Result<HashSet<u8>> {
    let keys = x.query_keymap()?.reply()?.keys;
    Ok((0..=u8::MAX)
        .filter(|k| keys[usize::from(*k / 8)] & (1 << (*k % 8)) != 0)
        .collect())
}
fn server_buttons(x: &X) -> Result<HashSet<u8>> {
    let mask = u16::from(x.query_pointer(x11::root(x))?.reply()?.mask);
    Ok((1..=5).filter(|b| mask & (1 << (7 + b)) != 0).collect())
}
fn neutral(x: &X) -> Result<bool> {
    Ok(server_keys(x)?.is_empty() && u16::from(x.query_pointer(x11::root(x))?.reply()?.mask) == 0)
}
fn keyboard_layout(x: &X) -> Result<(Vec<u32>, Vec<u8>)> {
    let setup = x.setup();
    let first = setup.min_keycode;
    let keys = x
        .get_keyboard_mapping(first, setup.max_keycode - first + 1)?
        .reply()?;
    let modifiers = x.get_modifier_mapping()?.reply()?;
    Ok((keys.keysyms, modifiers.keycodes))
}

pub(crate) struct Lease {
    pub(crate) epochs: (u64, u64),
    began: Instant,
    layout: Option<(Vec<u32>, Vec<u8>)>,
    ledger: Arc<Ledger>,
    binding: Arc<Mutex<Binding>>,
    id: String,
    session: String,
    host: String,
}
impl Service {
    pub(crate) fn reserve(&self, session: &str, host: &str) -> Result<Lease> {
        require(host == self.incarnation, "foreign_host")?;
        let entry = self
            .live
            .get(session)
            .ok_or_else(|| Fault::refuse("retired_session"))?;
        let handle = &entry.binding;
        let mut b = handle.try_lock().map_err(|busy| {
            // A hold in flight ends for a person. Any other input finishes first.
            entry.asked.store(true, Ordering::Release);
            try_lock_fault(busy)
        })?;
        require(
            b.owned.is_some() && b.profile.is_none(),
            "private_target_required",
        )?;
        for other in self
            .live
            .values()
            .filter(|e| e.pid == b.w.pid && !Arc::ptr_eq(&e.binding, handle))
        {
            let other = other.binding.try_lock().map_err(try_lock_fault)?;
            require(
                other.w.pid != b.w.pid || (other.browser.is_none() && other.ax.is_none()),
                "shared_input_receiver",
            )?;
        }
        b.holder.ai()?;
        require(!b.uncertain, "delivery_uncertain")?;
        let id = token()?;
        // A program's HUMAN custody holds input for its whole display, blocking siblings.
        if let Some(p) = &b.program {
            p.display.try_lock().map_err(try_lock_fault)?.take(&id)?;
        }
        b.holder = Holder::Taking(id.clone());
        Ok(Lease {
            epochs: (b.geometry, b.control),
            began: Instant::now(),
            layout: None,
            binding: handle.clone(),
            id,
            session: session.into(),
            host: host.into(),
            ledger: self.ledger.clone(),
        })
    }
}
impl Lease {
    pub(crate) fn acquire(
        mut self,
        geometry: u64,
        epoch: u64,
        viewer: bool,
    ) -> Result<(Self, u64)> {
        let mut b = self.binding.lock().map_err(Fault::runtime)?;
        require(
            matches!(&b.holder,Holder::Taking(id) if *id==self.id),
            "invalid_lease",
        )?;
        if let Some(editor) = &b.editor {
            self.ledger.read(&editor.run)?.settled()?;
        }
        // The window that a screen of our own shows may change at any time, also now.
        let whole = b.whole_screen();
        let fresh = |b: &Binding| b.control == epoch && (whole || b.geometry == geometry);
        b.refresh()?;
        require(fresh(&b), "stale_view")?;
        let next = epoch
            .checked_add(1)
            .ok_or_else(|| Fault::refuse("epoch_exhausted"))?;
        let known = x11::grabbed(&b.x, || {
            if !whole {
                validate_target(&b.x, &b.w)?;
            }
            require(neutral(&b.x)?, "held_input")?;
            if viewer {
                self.layout = keyboard_layout(&b.x).ok();
            }
            // A borrowed window is watched alone, and nothing else on its desktop is asked for.
            let windows = if whole { b.desk().shown()? } else { vec![] };
            Ok(windows.iter().map(|window| window.id).collect())
        })?;
        b.refresh()?;
        require(fresh(&b), "stale_view")?;
        b.revoke();
        b.control = next;
        b.holder = Holder::Human {
            lease: self.id.clone(),
            geometry,
            epoch: next,
            target: Box::new(if whole {
                x11::on_root(&b.x, &b.w)
            } else {
                b.w.clone()
            }),
            known,
            keys: HashSet::new(),
            buttons: HashSet::new(),
        };
        b.human_window_gone = false;
        self.began = Instant::now();
        drop(b);
        Ok((self, next))
    }
}
/// The screen of a session as a person uses it.
struct Desk<'a> {
    x: &'a X,
    program: Option<&'a Program>,
}
impl Desk<'_> {
    fn shown(&self) -> Result<Vec<x11::Shown>> {
        x11::shown(self.x, |id| {
            self.program.map_or(Ok(true), |p| p.ours(self.x, id))
        })
    }
    /// Move the pointer to a point of the picture, and name the window there.
    fn point(&self, picture: &Witness, px: u16, py: u16) -> Result<Option<u32>> {
        let owned = |pid| self.program.is_none_or(|p| p.owned(pid));
        let hit = x11::program_hit(self.x, picture, px, py, owned)?;
        inject(self.x, MOTION_NOTIFY_EVENT, 0, hit.point)?;
        Ok(hit.top(self.x))
    }
    /// Hand the keyboard on as a window manager does: to the window of a press, to a dialog that
    /// opened since the last input, and to the highest window if no window of ours has it.
    fn keyboard(&self, pressed: Option<u32>, known: &mut HashSet<u32>) -> Result<()> {
        let (x, windows) = (self.x, self.shown()?);
        let holder = x11::keyboard(x)?;
        let dialog = |id| matches!(x11::transient_parent(x, id), Ok(Some(_)));
        let mut managed = windows.iter().rev().filter(|w| w.ours && !w.popup);
        let next = if pressed.is_some() {
            pressed
        } else if windows.iter().any(|w| w.ours && Some(w.id) == holder) {
            let opened = |id| !known.contains(&id) && dialog(id);
            managed
                .find(|w| opened(w.id) && x11::accepts_keyboard(x, w.id).unwrap_or(false))
                .map(|w| w.id)
        } else {
            managed.next().map(|w| w.id)
        };
        *known = windows.iter().map(|w| w.id).collect();
        let Some(id) = next.filter(|_| next != holder) else {
            return Ok(());
        };
        x11::give_keyboard(x, id)?;
        if x11::keyboard(x)? == Some(id) {
            // The dialogs over it stay over it.
            let above = windows.iter().skip_while(|w| w.id != id).skip(1);
            for w in above.filter(|w| w.ours && !w.popup && dialog(w.id)) {
                let raise = ConfigureWindowAux::new().stack_mode(StackMode::ABOVE);
                x11::sibling_reply(w.id, x.configure_window(w.id, &raise)?.check())?;
            }
        }
        Ok(())
    }
    /// A key may only reach a window of this session.
    fn receives(&self) -> Result<()> {
        let holder = x11::keyboard(self.x)?;
        let ours = match (holder, self.program) {
            (Some(id), Some(p)) => p.ours(self.x, id)?,
            _ => true,
        };
        require(ours, "foreign_receiver")
    }
}
fn validate_target(x: &X, w: &Witness) -> Result<()> {
    let class = !w.class.is_empty();
    require(
        x11::witness_with(x, w.xid, w.pid, w.start_time, class)? == *w,
        "stale_geometry",
    )?;
    x11::unobscured(x, w)?;
    x11::focus(x, w.xid)?;
    Ok(())
}

impl Lease {
    pub(crate) fn window_gone(&self) {
        if let Ok(mut b) = self.binding.lock()
            && matches!(&b.holder, Holder::Human { lease, .. } if lease == &self.id)
        {
            // The keeper observes this and restores the keyboard before closing its stream.
            b.human_window_gone = true;
        }
    }

    pub(crate) fn reply(
        &self,
        epoch: u64,
        input: Input,
        send: impl FnOnce(Result<Output>) -> Result<()>,
    ) -> Result<bool> {
        let mut b = self.binding.lock().map_err(Fault::runtime)?;
        let window_gone = b.human_window_gone;
        if window_gone
            && !matches!(
                input,
                Input::Return | Input::Key { down: false, .. } | Input::Button { down: false, .. }
            )
        {
            return send(Err(Fault::refuse("viewer_closed"))).map(|()| false);
        }
        let returning = matches!(input, Input::Return);
        let result = self.apply(&mut b, epoch, input);
        let done = returning && result.is_ok();
        if let Err(e) = send(result) {
            if done {
                b.holder = Holder::Fenced;
                b.revoke();
            }
            return Err(e);
        }
        if done {
            b.human_return = Some((epoch, b.control, self.began.elapsed(), window_gone));
        }
        Ok(done)
    }
    fn apply(&self, b: &mut Binding, epoch: u64, input: Input) -> Result<Output> {
        let whole = b.whole_screen();
        if let Err(e) = b.refresh() {
            // Whatever the windows of our own screen do, only the end of the program ends the turn.
            if !whole || b.retired || b.ended() {
                self.fence(b);
            }
            return Err(e);
        }
        let (geometry, expected, target) = match &b.holder {
            Holder::Human {
                lease,
                geometry,
                epoch,
                target,
                ..
            } if lease == &self.id => (*geometry, *epoch, target.clone()),
            _ => return Err(Fault::refuse("invalid_lease")),
        };
        // A dialog opening or closing moves the active drawable off a target pinned in a window.
        if b.control != expected || !whole && (geometry != b.geometry || b.w != *target) {
            self.fence(b);
            return Err(Fault::refuse("stale_lease"));
        }
        require(epoch == expected, "stale_lease")?;
        let returning = matches!(input, Input::Return);
        // Keep the receiver fenced through every checked request, including partial delivery.
        let mut holder = std::mem::replace(&mut b.holder, Holder::Fenced);
        let Holder::Human {
            keys,
            buttons,
            known,
            ..
        } = &mut holder
        else {
            unreachable!()
        };
        let main = b.main();
        let x = &b.x;
        let w = &target;
        let desk = Desk {
            x,
            program: b.program.as_ref().filter(|_| whole),
        };
        let delivery = x11::grabbed(x, || {
            if !whole {
                validate_target(x, w)?;
                drain(x, main, &mut b.geometry, &mut b.control, &mut b.dead)?;
                require(epoch == b.control && geometry == b.geometry, "stale_lease")?;
            }
            require(
                server_keys(x)? == *keys && server_buttons(x)? == *buttons,
                "input_state_changed",
            )?;
            match input {
                Input::Return => {
                    require(
                        keys.is_empty() && buttons.is_empty() && neutral(x)?,
                        "held_input",
                    )?;
                    if b.human_window_gone {
                        require(
                            self.layout.as_ref() == Some(&keyboard_layout(x)?),
                            "keyboard_layout_mismatch",
                        )?;
                    }
                    if whole {
                        // The AI finds the keyboard where the person would.
                        desk.keyboard(None, known)?;
                    }
                    Ok(())
                }
                Input::Motion { x, y } if whole => desk.point(w, x, y).map(drop),
                Input::Motion { x, y } => position(&b.x, w, x, y),
                Input::Key {
                    code,
                    down,
                    symbols,
                } => {
                    let setup = b.x.setup();
                    require(
                        b.x.get_keyboard_mapping(code, 1)?.reply()?.keysyms == symbols,
                        "keyboard_layout_mismatch",
                    )?;
                    require(
                        (setup.min_keycode..=setup.max_keycode).contains(&code)
                            && keys.contains(&code) != down,
                        "invalid_key_transition",
                    )?;
                    if down {
                        if whole {
                            desk.keyboard(None, known)?;
                            desk.receives()?;
                        }
                        keys.insert(code);
                    }
                    inject(
                        &b.x,
                        if down {
                            KEY_PRESS_EVENT
                        } else {
                            KEY_RELEASE_EVENT
                        },
                        code,
                        (0, 0),
                    )?;
                    if !down {
                        keys.remove(&code);
                    }
                    Ok(())
                }
                Input::Button { button, down, x, y } => {
                    require(
                        (1..=5).contains(&button) && buttons.contains(&button) != down,
                        "invalid_button_transition",
                    )?;
                    if whole {
                        let pressed = desk.point(w, x, y)?.filter(|_| down && button < 4);
                        if pressed.is_some() {
                            desk.keyboard(pressed, known)?;
                        }
                    } else {
                        position(&b.x, w, x, y)?;
                    }
                    if down {
                        buttons.insert(button);
                    }
                    inject(
                        &b.x,
                        if down {
                            BUTTON_PRESS_EVENT
                        } else {
                            BUTTON_RELEASE_EVENT
                        },
                        button,
                        (0, 0),
                    )?;
                    if !down {
                        buttons.remove(&button);
                    }
                    Ok(())
                }
            }
        });
        b.holder = holder;
        if let Err(e) = delivery {
            // A place or a key of another session was not sent, and the turn goes on.
            if !retryable_delivery(&e) && !(whole && e.code == "foreign_receiver") {
                self.fence(b);
            }
            return Err(e);
        }
        if returning {
            let document = if b.editor.is_some() {
                let sample = match b.sample(&self.session, &self.host, true) {
                    Ok(sample) => sample,
                    Err(e) => {
                        self.fence(b);
                        return Err(e);
                    }
                };
                b.editor.as_ref().unwrap().reconcile(sample).map(Some)
            } else {
                Ok(None)
            };
            // OCR and document I/O ran without the server grab. Recheck even on
            // a repairable document refusal before allowing another human input.
            let main = b.main();
            let mut current = || {
                b.refresh()?;
                x11::grabbed(&b.x, || {
                    drain(&b.x, main, &mut b.geometry, &mut b.control, &mut b.dead)?;
                    require(
                        (epoch, geometry, &*target) == (b.control, b.geometry, &b.w),
                        "stale_lease",
                    )?;
                    validate_target(&b.x, &target)?;
                    require(neutral(&b.x)?, "input_state_changed")
                })
            };
            // A whole screen is given back as it is.
            if !whole && let Err(e) = current() {
                self.fence(b);
                return Err(e);
            }
            let edit = document.inspect_err(|e| {
                if !retryable_reconciliation(e) {
                    self.fence(b);
                }
            })?;
            let Some(next) = epoch.checked_add(1) else {
                self.fence(b);
                return Err(Fault::refuse("epoch_exhausted"));
            };
            if let Some((saved, expected, proof)) = edit {
                let e = b.editor.as_mut().unwrap();
                e.doc.saved = (expected == saved).then_some(proof);
                e.doc.expected = expected;
                e.disk = saved;
                e.projection = None;
                e.publication = None;
            }
            if whole && let Ok(Some(id)) = x11::keyboard(&b.x) {
                b.dead.chosen(id);
            }
            if let Some(browser) = &mut b.owned_browser {
                browser.port.recount_tabs();
            }
            b.control = next;
            b.revoke();
            b.holder = Holder::Ai;
            b.release_input(&self.id);
        }
        Ok((
            json!({"holder":if returning {"ai"} else {"human"},"control_epoch":b.control}),
            vec![],
        ))
    }
    fn fence(&self, b: &mut Binding) {
        if matches!(&b.holder,Holder::Human{lease,..} if lease==&self.id) {
            b.end_turn();
        }
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        x11::deadline(Instant::now() + Duration::from_secs(2));
        let mut b = match self.binding.lock() {
            Ok(b) => b,
            Err(error) => {
                // Release only this lease's reservation. The poisoned binding
                // cannot prove a receiver for X11 input releases.
                error.into_inner().release_input(&self.id);
                return;
            }
        };
        if matches!(&b.holder,Holder::Taking(id) if id==&self.id) {
            b.holder = Holder::Ai;
            b.release_input(&self.id);
        } else if b.human_window_gone
            && let Holder::Human { epoch, .. } = b.holder
            && self.apply(&mut b, epoch, Input::Return).is_ok()
        {
            b.human_return = Some((epoch, b.control, self.began.elapsed(), true));
        } else {
            self.fence(&mut b);
        }
    }
}
impl Editor {
    fn reconcile(&self, (meta, rgb): Output) -> Result<(String, String, Value)> {
        let frame = serde_json::from_value(meta)?;
        let (bytes, proof) = self.doc.read()?;
        let saved = String::from_utf8(bytes).map_err(|_| Fault::refuse("invalid_document"))?;
        let expected = match Document::buffer(&frame, &rgb, &saved) {
            Ok(_) => saved.clone(),
            Err(e) if e.code == "buffer_mismatch" => {
                require(saved == self.disk, "human_edit_unreconciled")?;
                if saved == self.doc.expected {
                    return Err(e);
                }
                Document::buffer(&frame, &rgb, &self.doc.expected)?;
                self.doc.expected.clone()
            }
            Err(e) => return Err(e),
        };
        require(self.doc.read()?.1 == proof, "unstable_document")?;
        Ok((saved, expected, proof))
    }
}

// A dedicated resident may receive one operator selection at startup. The
// tool request carries only its public id. Ordinary attachments have no pin.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    id: String,
    display: String,
    xauthority: PathBuf,
    pid: u32,
    start_time: u64,
    executable: PathBuf,
    xid: u32,
    expires_ns: u64,
    tab: Option<crate::cdp::TabLink>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pin {
    path: PathBuf,
    dev: u64,
    ino: u64,
    ctime_ns: i128,
    sha256: String,
}

impl Pin {
    fn check(&self) -> Result<Vec<u8>> {
        use std::{
            fs::OpenOptions,
            io::Read,
            os::unix::fs::{MetadataExt, OpenOptionsExt},
        };
        require(self.path.is_absolute(), "receiver_revoked")?;
        let f = OpenOptions::new()
            .read(true)
            .custom_flags(
                (rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK).bits() as i32,
            )
            .open(&self.path)
            .map_err(|_| Fault::refuse("receiver_revoked"))?;
        let m = f.metadata()?;
        require(
            m.is_file()
                && m.nlink() == 1
                && m.mode() & 0o077 == 0
                && m.uid() == rustix::process::getuid().as_raw()
                && m.dev() == self.dev
                && m.ino() == self.ino
                && i128::from(m.ctime()) * 1_000_000_000 + i128::from(m.ctime_nsec())
                    == self.ctime_ns,
            "receiver_revoked",
        )?;
        let mut bytes = Vec::new();
        f.take(4097).read_to_end(&mut bytes)?;
        require(
            bytes.len() <= 4096 && frame::digest(&bytes) == self.sha256,
            "receiver_revoked",
        )?;
        Ok(bytes)
    }
}

pub(super) struct Receiver {
    pin: Pin,
    id: String,
    expires: u64,
    target: Witness,
    tab: Option<crate::cdp::LinkedTab>,
    issued: Option<(String, u32, u64)>,
    // Drop releases the seat even on resident loss. Serialize across transports.
    _seat: std::os::unix::net::UnixDatagram,
}

impl Receiver {
    pub(super) fn take(display: &str, auth: &Path, b: &Binding) -> Result<Option<Box<Self>>> {
        use std::io::Read;
        use std::os::{
            linux::net::SocketAddrExt,
            unix::net::{SocketAddr, UnixDatagram},
        };
        // Never consult a file in a borrowed application's directory. Only
        // the launching operator can pass the private resident this descriptor.
        if std::fs::read_link("/proc/self/fd/0").as_deref().ok()
            != Some(Path::new("/memfd:standpoint-receiver (deleted)"))
        {
            return Ok(None);
        }
        let mut bytes = Vec::new();
        std::io::stdin()
            .lock()
            .take(16385)
            .read_to_end(&mut bytes)?;
        require(bytes.len() <= 16384, "invalid_receiver")?;
        let pin: Pin = serde_json::from_slice(&bytes)?;
        let s: Selection = serde_json::from_slice(&pin.check()?)?;
        let w = &b.w;
        let now = crate::action::mono_ns();
        require(
            s.display == display
                && s.xauthority == auth
                && s.xauthority.is_absolute()
                && s.executable.is_absolute()
                && s.pid == w.pid
                && s.start_time == w.start_time
                && s.xid == w.xid
                && s.executable == w.executable
                && s.id.len() == 32
                && s.id.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
                && s.expires_ns > now
                && s.expires_ns - now <= 300_000_000_000,
            "invalid_receiver",
        )?;
        let addr =
            SocketAddr::from_abstract_name(format!("standpoint.receiver.{display}").as_bytes())?;
        let seat =
            UnixDatagram::bind_addr(&addr).map_err(|_| Fault::refuse("shared_input_receiver"))?;
        validate_target(&b.x, w)?;
        let tab = s.tab.map(|link| link.open(w, &s.id)).transpose()?;
        let mut receiver = Self {
            pin,
            id: s.id,
            expires: s.expires_ns,
            target: w.clone(),
            tab,
            issued: None,
            _seat: seat,
        };
        receiver.index(&b.x)?;
        Ok(Some(Box::new(receiver)))
    }

    fn live(&self) -> Result<()> {
        self.pin.check()?;
        require(crate::action::mono_ns() < self.expires, "receiver_expired")?;
        authority_live()
    }

    fn check_title(x: &X, xid: u32) -> Result<()> {
        let title = x11::title(x, xid)?.to_lowercase();
        require(
            ![
                "sign in",
                "sign-in",
                "log in",
                "login",
                "password",
                "challenge",
                "captcha",
                "verification code",
                "verify you are human",
                "human verification",
                "not a robot",
                "two-factor",
                "2fa",
                "security check",
                "passcode",
                "iniciar sesión",
                "iniciar sesion",
                "contraseña",
                "contrasena",
                "verificación humana",
                "verifica que eres humano",
            ]
            .iter()
            .any(|marker| title.contains(marker)),
            "receiver_unavailable",
        )
    }

    fn window(&self, x: &X) -> Result<u32> {
        validate_target(x, &self.target)?;
        require(
            x11::transient(x, self.target.xid)?.is_none() && neutral(x)?,
            "receiver_busy",
        )?;
        Self::check_title(x, self.target.xid)?;
        let property = x.intern_atom(true, b"_STANDPOINT_SELECTION")?.reply()?.atom;
        require(property != 0, "receiver_unavailable")?;
        let value = x
            .get_property(false, self.target.xid, property, AtomEnum::STRING, 0, 16)?
            .reply()?;
        require(
            value.format == 8 && value.bytes_after == 0,
            "receiver_unavailable",
        )?;
        std::str::from_utf8(&value.value)
            .ok()
            .and_then(|v| v.strip_prefix(&self.id)?.strip_prefix(':')?.parse().ok())
            .ok_or_else(|| Fault::refuse("receiver_unavailable"))
    }

    fn index(&mut self, x: &X) -> Result<u32> {
        self.live()?;
        if let Some(tab) = &mut self.tab {
            validate_target(x, &self.target)?;
            require(
                neutral(x)? && x11::transient(x, self.target.xid)?.is_none(),
                "receiver_busy",
            )?;
            Self::check_title(x, self.target.xid)?;
            tab.index()
        } else {
            self.window(x)
        }
    }

    pub(super) fn status(&mut self, x: &X, epoch: u64) -> Result<Value> {
        let index = self.index(x)?;
        if self
            .issued
            .as_ref()
            .is_none_or(|(_, i, e)| (*i, *e) != (index, epoch))
        {
            self.issued = Some((token()?, index, epoch));
        }
        let kind = if self.tab.is_some() {
            "browser"
        } else {
            "program"
        };
        Ok(
            json!({"id":self.id,"kind":kind,"index":index,"expires_ns":self.expires,
            "frame_id":self.issued.as_ref().unwrap().0,"xid":self.target.xid}),
        )
    }

    // Send to the exact client. XTEST could be redirected by a focus or grab change.
    fn send(&self, x: &X, before: u32, down: bool, attempted: &mut bool) -> Result<()> {
        let setup = x.setup();
        let first = setup.min_keycode;
        let map = x
            .get_keyboard_mapping(first, setup.max_keycode - first + 1)?
            .reply()?;
        let sym = if down { 0xff54 } else { 0xff52 };
        require(map.keysyms_per_keycode != 0, "unsupported_key")?;
        let code = map
            .keysyms
            .chunks(usize::from(map.keysyms_per_keycode))
            .position(|row| row[0] == sym)
            .ok_or_else(|| Fault::refuse("unsupported_key"))?;
        x11::grabbed(x, || {
            require(self.window(x)? == before, "stale_frame")?;
            let id = self.target.xid;
            require(x11::focus(x, id)? == id, "focus_mismatch")?;
            self.live()?;
            *attempted = true;
            for (ty, mask) in [
                (KEY_PRESS_EVENT, EventMask::KEY_PRESS),
                (KEY_RELEASE_EVENT, EventMask::KEY_RELEASE),
            ] {
                x.send_event(
                    false,
                    id,
                    mask,
                    KeyPressEvent {
                        response_type: ty,
                        detail: first + code as u8,
                        sequence: 0,
                        time: 0,
                        root: x11::root(x),
                        event: id,
                        child: 0,
                        root_x: 0,
                        root_y: 0,
                        event_x: 0,
                        event_y: 0,
                        state: KeyButMask::default(),
                        same_screen: true,
                    },
                )?
                .check()?;
            }
            Ok(())
        })
    }

    fn step(
        &mut self,
        x: &X,
        epoch: u64,
        frame: &str,
        down: bool,
        attempted: &mut bool,
    ) -> Result<(u32, u32)> {
        let (id, before, at) = self
            .issued
            .take()
            .ok_or_else(|| Fault::refuse("invalid_grant"))?;
        require(
            id == frame && at == epoch && self.index(x)? == before,
            "stale_frame",
        )?;
        let after = before
            .checked_add_signed(if down { 1 } else { -1 })
            .ok_or_else(|| Fault::refuse("selection_limit"))?;
        self.live()?;
        if let Some(tab) = &mut self.tab {
            tab.select(before, after, attempted)?;
        } else {
            self.send(x, before, down, attempted)?;
        }
        let end = child_deadline(0.5, Duration::from_millis(500));
        loop {
            let current = self.index(x)?;
            if current == after {
                return Ok((before, after));
            }
            require(
                current == before && Instant::now() < end,
                "receiver_unproved",
            )?;
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Binding {
    /// Whether the session has a screen of its own, so that all that a person does there is theirs
    /// to do. Another binding is one window, and any change of it ends the turn.
    pub(super) fn whole_screen(&self) -> bool {
        self.surface() == Surface::Screen
            && (self.program.is_some() || self.owned_browser.is_some())
    }
    fn desk(&self) -> Desk<'_> {
        Desk {
            x: &self.x,
            program: self.program.as_ref(),
        }
    }
    /// End the turn of a person, if there is one, who does not give the control back. What they
    /// still hold is released, and nobody has the input.
    pub(super) fn end_turn(&mut self) {
        if !matches!(self.holder, Holder::Human { .. }) {
            return;
        }
        let Holder::Human {
            lease,
            keys,
            buttons,
            target,
            ..
        } = std::mem::replace(&mut self.holder, Holder::Fenced)
        else {
            unreachable!()
        };
        self.release_input(&lease);
        self.revoke();
        self.control = self.control.saturating_add(1);
        // Never send releases to a different or already retired target.
        if !self.retired {
            let _room = x11::XDeadline::release();
            let _ = x11::grabbed(&self.x, || {
                if self.whole_screen() {
                    self.desk().receives()?;
                } else {
                    validate_target(&self.x, &target)?;
                }
                for key in keys {
                    inject(&self.x, KEY_RELEASE_EVENT, key, (0, 0))?;
                }
                for button in buttons {
                    inject(&self.x, BUTTON_RELEASE_EVENT, button, (0, 0))?;
                }
                require(neutral(&self.x)?, "drain_unproved")
            });
        }
    }
    /// Whether the program or browser has left, and not only its windows.
    pub(super) fn ended(&self) -> bool {
        if self.retired || x11::disconnected(&self.x) {
            return false;
        }
        let (leader, birth) = match &self.program {
            Some(p) => (
                p.group.as_raw_pid() as u32,
                p.process_root.map(|(_, birth)| birth),
            ),
            None => (self.w.pid, Some(self.w.start_time)),
        };
        let alive = x11::process_identity(leader)
            .is_ok_and(|(since, _)| birth.is_none_or(|birth| birth == since));
        // A program can leave its windows to another process of its group.
        !alive
            && self.program.as_ref().is_none_or(|p| {
                let own = std::process::id();
                owners(&self.x, |pid| {
                    pid != own && environment::member(pid, p.group)
                })
                .is_ok_and(|owners| owners.is_empty())
            })
    }
    /// Name the browser window that a person uses: the one with the keyboard or its dialog, else
    /// the one of before, else the highest.
    pub(super) fn follow_browser(&mut self) -> Result<()> {
        match self.drain() {
            // That window is gone. The browser may have another one.
            Err(e) if e.code == "stale_target" => (),
            drained => drained?,
        }
        let (x, pid, birth) = (&self.x, self.w.pid, self.w.start_time);
        require(x11::process_identity(pid)?.0 == birth, "stale_process")?;
        let next = x11::grabbed(x, || {
            let windows = environment::profile_clients(x, pid, birth)?;
            let named = |id| windows.iter().find(|w| Some(w.xid) == id).cloned();
            let mut active = x11::keyboard(x)?;
            for _ in 0..8 {
                match active {
                    Some(id) if named(active).is_none() => {
                        active = x11::transient_parent(x, id).unwrap_or(None);
                    }
                    _ => break,
                }
            }
            let highest = || {
                let mut shown = x11::shown(x, |_| Ok(true)).ok()?.into_iter().rev();
                shown.find_map(|window| named(Some(window.id)))
            };
            Ok(named(active)
                .or_else(|| named(Some(self.w.xid)))
                .or_else(highest))
        })?;
        let Some(next) = next else {
            return Ok(());
        };
        if next.xid != self.w.xid {
            watch(x, next.xid)?;
            self.dead.observed.remove(&self.w.xid);
            if let Some(b) = &mut self.owned_browser
                && let Ok(seal) = b.profile.native_seal(&next)
            {
                b.profile.seal(seal);
            }
        }
        self.dead.main_lost = false;
        self.geometry += u64::from(next != self.w);
        self.w = next;
        Ok(())
    }
    /// What a person sees of the session during their turn: its screen, cut to its windows. The
    /// next input is aimed at this picture.
    pub(super) fn turn_view(&mut self, session: &str, host: &str) -> Result<Output> {
        if let Err(e) = self.refresh() {
            if !self.retired && self.ended() {
                self.end_turn();
            }
            return Err(e);
        }
        let (picture, (rgb, bpp, capture_ns, normalize_ns)) = x11::grabbed(&self.x, || {
            let picture = x11::screen_picture(&self.x, &self.w, &self.desk().shown()?);
            let pixels = x11::captured(&self.x, &picture)?;
            Ok((picture, pixels))
        })?;
        let started = Instant::now();
        let sha256 = frame::digest(&rgb);
        let hash_ns = ns(started);
        self.view_sequence += 1;
        let whole = &self.x.setup().roots[0];
        let (width, height) = (whole.width_in_pixels, whole.height_in_pixels);
        let Holder::Human {
            geometry, target, ..
        } = &mut self.holder
        else {
            return Err(Fault::refuse("invalid_lease"));
        };
        **target = picture;
        let f = Frame {
            session: session.into(),
            host: host.into(),
            pid: self.w.pid,
            start_time: self.w.start_time,
            frame_id: token()?,
            sequence: self.view_sequence,
            // A turn has one geometry. No window that opens in it ends it.
            geometry_epoch: *geometry,
            control_epoch: self.control,
            xid: self.w.xid,
            width: target.width,
            height: target.height,
            stride: usize::from(target.width) * 3,
            depth: target.depth,
            bpp,
            source: "x11.GetImage".into(),
            guest: None,
            screen: ((target.width, target.height) != (width, height))
                .then_some((target.x, target.y, width, height)),
            moving: Vec::new(),
            sha256,
            capture_ns,
            normalize_ns,
            hash_ns,
            publish_ns: ns(started),
        };
        Ok((serde_json::to_value(&f)?, rgb))
    }

    pub(super) fn receiver_status(&mut self) -> Result<Value> {
        self.holder.ai()?;
        self.refresh()?;
        require(!self.uncertain && self.geometry == 1, "receiver_revoked")?;
        self.receiver
            .as_mut()
            .ok_or_else(|| Fault::refuse("borrowed_read_only"))?
            .status(&self.x, self.control)
    }

    pub(super) fn receiver_key(&mut self, frame: &str, down: bool) -> Result<Output> {
        self.holder.ai()?;
        self.refresh()?;
        require(!self.uncertain && self.geometry == 1, "receiver_revoked")?;
        let receiver = self
            .receiver
            .as_mut()
            .ok_or_else(|| Fault::refuse("borrowed_read_only"))?;
        let mut attempted = false;
        let result = receiver.step(&self.x, self.control, frame, down, &mut attempted);
        if attempted {
            self.control += 1;
        }
        match result {
            Ok((before, after)) => Ok(json_output(
                json!({"frame_id":frame,"before":before,"after":after,
                "control_epoch":self.control,"id":receiver.id}),
            )),
            Err(_) if attempted => {
                self.uncertain = true;
                Err(Fault::runtime("delivery_uncertain"))
            }
            Err(e) => Err(e),
        }
    }
}

impl Receiver {
    pub(super) fn revoke(&mut self) {
        self.issued = None;
    }

    pub(super) fn cancel(&mut self, frame: &str) -> Result<Output> {
        require(
            self.issued.as_ref().is_some_and(|(id, _, _)| id == frame),
            "already_terminal",
        )?;
        self.issued = None;
        Ok(json_output(json!({"cancelled":frame})))
    }
}
