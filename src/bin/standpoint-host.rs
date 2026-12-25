use standpoint_engine::{Fault, Result, environment, ipc, require};
use std::{
    env,
    ffi::OsString,
    os::fd::AsFd,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

fn run(mut args: impl Iterator<Item = OsString>) -> Result<()> {
    rustix::process::umask(rustix::fs::Mode::from_raw_mode(0o077));
    // Let the journal handle EFBIG and unlink its staging file under a file-size quota.
    // SAFETY: this empty signal handler performs no operations in signal context.
    unsafe { signal_hook::low_level::register(signal_hook::consts::SIGXFSZ, || {})? };
    let mut socket = None;
    let mut work = None;
    let mut owner = None;
    let mut keep = None;
    let mut reserved_display = None;
    while let Some(k) = args.next() {
        let mut value = || args.next().ok_or_else(|| Fault::refuse("missing_path"));
        match k.to_str() {
            Some("--keep") => require(keep.replace(value()?).is_none(), "duplicate_option")?,
            Some("--owner-pid" | "--reserved-display") => {
                let slot = if k == "--owner-pid" {
                    &mut owner
                } else {
                    &mut reserved_display
                };
                require(slot.replace(value()?).is_none(), "duplicate_option")?;
            }
            Some("--socket" | "--work-dir") => {
                let slot = if k == "--socket" {
                    &mut socket
                } else {
                    &mut work
                };
                require(
                    slot.replace(PathBuf::from(value()?)).is_none(),
                    "duplicate_option",
                )?;
            }
            _ => return Err(Fault::refuse("invalid_option")),
        }
    }
    let socket = socket.ok_or_else(|| Fault::refuse("missing_socket"))?;
    let work = work.ok_or_else(|| Fault::refuse("missing_work_dir"))?;
    if owner.is_some() {
        environment::leave_guard(&socket, &work)?;
    }
    let stop = Arc::new(AtomicBool::new(false));
    for s in [signal_hook::consts::SIGTERM, signal_hook::consts::SIGINT] {
        signal_hook::flag::register(s, stop.clone())?;
    }
    let mut keeper = None;
    if let Some(owner) = owner {
        use rustix::process::{Pid, Signal, getppid, set_parent_process_death_signal};

        let expected = owner
            .to_str()
            .and_then(|s| s.parse::<i32>().ok())
            .filter(|&pid| pid > 1)
            .and_then(Pid::from_raw)
            .ok_or_else(|| Fault::refuse("invalid_owner_pid"))?;
        // Arm in the exec'd host, then check for death before the arm.
        if keep.is_some() {
            keeper = Some(expected.as_raw_pid() as u32);
        } else {
            set_parent_process_death_signal(Some(Signal::TERM))?;
        }
        require(
            getppid() == Some(expected) && !stop.load(Ordering::Acquire),
            "owner_exited_before_start",
        )?;
    }
    // The kernel frees the user's name at exit, including on an interrupted launch.
    let _name = if let Some(name) = keep {
        use std::os::{
            linux::net::SocketAddrExt,
            unix::net::{SocketAddr, UnixDatagram},
        };
        require(
            keeper.is_some() && reserved_display.is_some(),
            "missing_owner",
        )?;
        let address = format!(
            "standpoint-keep-{}-{}",
            rustix::process::getuid().as_raw(),
            name.to_string_lossy()
        );
        Some(
            UnixDatagram::bind_addr(&SocketAddr::from_abstract_name(address.as_bytes())?)
                .map_err(|_| Fault::refuse("session_name_taken"))?,
        )
    } else {
        None
    };
    if let Some(display) = reserved_display {
        let number = standpoint_engine::x11::display_number(
            display
                .to_str()
                .ok_or_else(|| Fault::refuse("invalid_display"))?,
        )?;
        // The controller gives us its bound socket as stdin. Retain the
        // reservation until native teardown and keep it out of app children.
        let stdin = std::io::stdin();
        let fd = stdin.as_fd();
        let address = rustix::net::getsockname(fd)
            .and_then(rustix::net::SocketAddrUnix::try_from)
            .map_err(|_| Fault::refuse("display_reservation_lost"))?;
        require(
            address.abstract_name() == Some(format!("standpoint-display-{number}").as_bytes()),
            "display_reservation_lost",
        )?;
        rustix::io::fcntl_setfd(fd, rustix::io::FdFlags::CLOEXEC)?;
    }
    // Adoption alone does not grant wait or signal custody over a process.
    rustix::process::set_child_subreaper(Some(rustix::process::Pid::INIT))
        .map_err(Fault::runtime)?;
    let served = ipc::serve_with_owner(&socket, &work, stop, keeper);
    environment::dismiss_guard();
    served
}
fn main() {
    let mut args = env::args_os().skip(1).peekable();
    if args
        .next_if(|arg| arg == "--discover-dependencies")
        .is_some()
    {
        if args.next().is_some() {
            let error = Fault::refuse("invalid_option");
            eprintln!("{error}");
            std::process::exit(error.rc.into());
        }
        println!("{}", environment::effective_dependencies());
    } else if let Err(e) = run(args) {
        eprintln!("{e}");
        std::process::exit(e.rc.into());
    }
}
