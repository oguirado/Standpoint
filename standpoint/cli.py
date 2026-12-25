"""Standpoint CLI for control, host access and native replay."""

import argparse
import ctypes
import errno
from base64 import b64encode
from collections import Counter
from contextlib import ExitStack, closing, contextmanager, suppress
from dataclasses import replace
import fcntl
from functools import partial
import grp
from itertools import chain
import json
import math
import os
from pathlib import Path
import pwd
import re
import select
from shlex import quote
import shutil
import signal
import socket
import sqlite3
import stat
import struct
import subprocess
import sys
import sysconfig
import tempfile
import threading
import time
from types import SimpleNamespace
from urllib.parse import unquote_to_bytes, urlsplit
from uuid import uuid4

from contracts.wire import WireError, positive, sha256
from standpoint import script
from standpoint.computer_use import (
    UnsettledAction, cancel_native_frame, native_status,
)
from standpoint.control import LAUNCH_LIST, SESSION_OPEN
from standpoint.coordinator import (
    Settlement, TransportCoordinator, _EVIDENCE_NAME, _KeptTurnUnavailable, _TRANSPORT_DATABASE, _TRANSPORT_DB_FILES,
    _TRANSPORT_NAME, _TRANSPORT_OWNER, _TRANSPORT_SHUTDOWN, _TransportJournal, _kept_epoch, _session_status,
)
from standpoint.observation import OCR_PACKAGE_HINTS
from standpoint.program import LaunchUnavailable, ProgramActionRefused, _execute_edit, program_window
from standpoint.runtime_identity import (
    RUNTIME_MANIFEST, NativeRuntimeError, admit_native_runtime as _admit_native_runtime, check_native_runtime,
    checkout_revision,
)
from standpoint.session import (
    ENV, TIMEOUT, AttachedFixture, DisplayRangeExhausted, LaunchPrerequisiteError, ROOT, _display_address, _display_paths,
    _host_socket, _private_directory_unavailable, _require_private_mode, _reserve_display as _reserve_display_candidates,
    _x_socket_absent,
    digest, fixture_manifest, json_bytes,
    private_directory, program_screen, program_seed_name, require,
)
from tools import check_pins


OK, FAILED, REFUSED, CLEANUP_FAILED = 0, 1, 2, 3
SIGNAL_EXIT = {signal.SIGINT: 130, signal.SIGTERM: 143}
OPERATION_ERRORS = (WireError, OSError, ValueError, TimeoutError, subprocess.SubprocessError)
VIEWER_TOOLS = ("Xvfb", "openbox", "xmessage", "xdotool")
VIEWER_ENV = {"LANG": "C.UTF-8", "PATH": os.defpath}
BOARD_LETTERS = tuple("ABCDEFGHIJKLMNOPQRSTUVWXYZ")
CALLER_DISPLAY = re.compile(r"(?:unix)?:([0-9]+)(?:\.0)?")
DIRECTORY_FLAGS = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW
DEFAULT_MAX_RETAINED_RUNS = 16
CHROME_MIN_WIDTH = 500
HOST_SOCKET_RELATIVE = "host/h.sock"
UNIX_SOCKET_PATH_LIMIT = 107


class _UnsafeDirectoryAncestor(LaunchPrerequisiteError):
    """A directory walk refused an ancestor's owner or mode."""


def __getattr__(name):
    # Keep the existing module attributes available to provisioned callers on demand.
    if name == "measurement":
        from standpoint import measurement
        return measurement
    if name == "readback_evidence":
        from standpoint import outcome
        return outcome
    raise AttributeError(name)


class _HostParser(argparse.ArgumentParser):
    def error(self, message):
        self.exit(2, json.dumps({"rc": 2, "code": "invalid_arguments", "detail": message}) + "\n")


def _window_id(value):
    try:
        xid = int(value, 0)
    except ValueError as exc:
        raise argparse.ArgumentTypeError("expected a positive 32-bit window ID") from exc
    if not 0 < xid <= 0xffffffff:
        raise argparse.ArgumentTypeError("expected a positive 32-bit window ID")
    return xid


def _screen(size):
    if not re.fullmatch(r"[1-9][0-9]{0,4}x[1-9][0-9]{0,4}", size):
        raise argparse.ArgumentTypeError(f"{size!r} is not a width and a height, such as 390x844")
    return size + "x24"


def _allowances(value):
    allowed = set(value.split(","))
    if not allowed <= {"home", "sudo"}:
        raise argparse.ArgumentTypeError("expected home, sudo or home,sudo")
    return allowed


def _parser(*, host_errors=False):
    parser_class = _HostParser if host_errors else argparse.ArgumentParser
    parser = parser_class(
        prog="standpoint", description=__doc__,
        epilog="Exit codes: 0 completed, 1 run failed, 2 refused/preflight, "
               "3 teardown or receipt failed, 130 interrupted, 143 terminated.",
    )
    commands = parser.add_subparsers(dest="command", required=True)
    host = commands.add_parser("host", help="use a resident Standpoint host on a private socket")
    host.add_argument("--socket", type=Path, required=True)
    ops = host.add_subparsers(dest="op", required=True)
    profiles = ops.add_parser("profiles", help="list existing Google Chrome profiles or discover gedit")
    profiles.add_argument("--app")
    selected = ops.add_parser(
        "profile-open", help="observe an existing Google Chrome profile",
        description="Observe a Chrome profile. Launch defaults to a disposable private copy of the selected profile.",
    )
    selected.add_argument("--app", default="chrome")
    for profile_parser in (profiles, selected):
        profile_parser.add_argument("--user-data-dir", help="existing Google Chrome user data directory")
    selected.add_argument("--profile-id")
    selected.add_argument("--mode", choices=("launch", "attach"), required=True)
    selected.add_argument("--placement", choices=("private", "desktop"), default=argparse.SUPPRESS,
                          help="required for attach, defaults to private for launch")
    selected.add_argument("--viewer", choices=("none",), required=True)
    selected.add_argument("--route", choices=("observe", "cdp"), required=True)
    selected.add_argument("--display", required=True)
    selected.add_argument("--xauthority")
    selected.add_argument("--xid", type=_window_id)
    selected.add_argument("--pid", type=int)
    selected.add_argument("--start-time", type=int)
    opening = ops.add_parser("open", help="start an owned editor")
    opening.add_argument("--display", required=True)
    opening.add_argument("--seed-file", type=Path, required=True)
    attachment = ops.add_parser("attach", help="observe a borrowed X11 client")
    attachment.add_argument("--display")
    attachment.add_argument("--xauthority")
    attachment.add_argument("--xid", type=lambda s: int(s, 0), required=True)
    attachment.add_argument("--pid", type=int, required=True)
    attachment.add_argument("--start-time", type=int, required=True)
    for name, help_text in (
        ("observe-profile", "read the bound Chrome document"),
        ("capture", "capture the bound drawable"), ("type", "type text using a frame grant"),
        ("key", "send a key chord using a frame grant"), ("cancel", "retire a frame grant"),
        ("close", "close an owned session"), ("detach", "detach a borrowed session"),
    ):
        op = ops.add_parser(name, help=help_text)
        op.add_argument("--session", required=True)
        if name == "capture":
            op.add_argument("--rgb-out", type=Path)
        if name in {"type", "key", "cancel"}:
            op.add_argument("--frame", required=True)
        if name == "type":
            op.add_argument("--text", required=True)
        if name == "key":
            op.add_argument("--chord", required=True)
    commands.add_parser("tasks", help="report retirement of the frozen task catalogue")
    sessions = commands.add_parser("sessions", help="list kept sessions or close one by name")
    close = sessions.add_subparsers(dest="op").add_parser("close", help="close a kept session")
    close.add_argument("name")
    commands.add_parser("profile-list", help="list the persistent browser profiles and the homes that Standpoint keeps")
    deletion = commands.add_parser(
        "profile-delete", help="delete one persistent browser profile and the sign-ins it keeps, or one home")
    deletion.add_argument("name", help="name given to the profile or home when a session opened it")
    deletion.add_argument("--home", action="store_true", help="delete the home of programs with this name")
    view = commands.add_parser(
        "view", help="watch a live session in a window of this desktop, and take control of it",
        description="List this user's live sessions and who controls each one. With an ID, or when there is only "
                    "one session, open its window. Closing the window leaves the session as it is.",
    )
    view.add_argument("session", nargs="?", metavar="ID", help="session to open, as listed or longer")
    run = commands.add_parser(
        "run", help="retired task execution or an explicitly attached native replay",
        epilog="Native attachment form: standpoint run --task-file TASK_FILE --fixture-dir FIXTURE_DIR "
               "--profile {Browser,Program,GTK} --no-viewer. See ADR 0015 for the fixture contract.",
    )
    run.add_argument("task", nargs="?", help="historical frozen task text")
    run.add_argument("--task-file", type=Path, help="external UTF-8 task file (requires --fixture-dir)")
    run.add_argument("--fixture-dir", type=Path, help="external fixture directory (requires --task-file)")
    run.add_argument("--profile", help="Browser, Program or borrowed GTK for --task-file")
    run.add_argument("--workspace", type=Path, help="reserve a fresh RUN_ID/exchange under the private run directory")
    run.add_argument("--entry-url", help=argparse.SUPPRESS)
    run.add_argument("--receipt-out", type=Path, help="export the receipt to a new file in a private directory")
    viewer = run.add_mutually_exclusive_group()
    viewer.add_argument("--viewer", choices=("private", "desktop", "none"), default="private",
                        help="use none for native attachments")
    viewer.add_argument("--no-viewer", dest="viewer", action="store_const", const="none",
                        help="alias for --viewer none")
    run.add_argument("--viewer-geometry", metavar="WxH+X+Y", help="desktop viewer content size and position")
    run.add_argument("--action-timeout", type=float, metavar="SECONDS",
                     help=argparse.SUPPRESS)
    run.add_argument("--reset-stratum", choices=("cold", "warm"), default="cold", help="record the episode reset stratum in its evidence")
    play = commands.add_parser("script", help="run a Python script that drives pages and programs",
                               description=script.__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    play.add_argument("file", help="the script, or - for the standard input")
    play.add_argument("arguments", nargs=argparse.REMAINDER, help="what the script finds in sys.argv")
    mcp = commands.add_parser("mcp", help="serve Standpoint tools over stdio")
    mcp.add_argument("--board", choices=BOARD_LETTERS, metavar="LETTER",
                     help="group this conversation's desktop windows under one capital letter")
    mcp.add_argument("--receiver-grant", type=Path,
                     help="allow one handoff from an operator-selected private receiver JSON file")
    mcp.add_argument("--screen", type=_screen, metavar="WxH",
                     help="size of the private screen of each session, 1280x900 by default")
    mcp.add_argument("--batch", action="store_const", const=True,
                     help="add one tool, standpoint_batch, that moves several screens with one call")
    mcp.add_argument("task", nargs="?", help=argparse.SUPPRESS)
    control = commands.add_parser("control", help="dispatch Standpoint control requests as JSON lines")
    control.add_argument("task", nargs="?", help=argparse.SUPPRESS)
    for command in (mcp, control):
        command.add_argument("--allow", type=_allowances, metavar="home,sudo",
                             help="let a program that the client opens use your own home, PATH and variables (home), "
                                  "or gain the rights that sudo gives (sudo). Without home it gets another home, but "
                                  "can still reach every file of your account")
        command.add_argument("--viewer", choices=("private", "desktop", "none"),
                             default="desktop" if command is mcp else "none",
                             help="a live desktop window (default for mcp), a private Xvfb viewer, "
                                  "or none (default for control)")
        command.epilog = (
            "Task-free sessions retain the newest proved-closed runs. Set STANDPOINT_MAX_RETAINED_RUNS "
            "to a nonnegative decimal integer (0 prunes every proved-closed run). "
            f"An unset, empty or invalid value uses {DEFAULT_MAX_RETAINED_RUNS}."
        )
    doctor = commands.add_parser("doctor", help="check native capabilities and runtime identity")
    for command in (doctor, mcp, control):
        command.add_argument("--resident-lane", type=Path,
                             help="private Program registration directory containing lane.json")
    for command in (run, doctor, mcp, control):
        if command is not doctor:
            if command is not run:
                command.add_argument("--profile", help=argparse.SUPPRESS)
            command.add_argument("--surface", type=Path, help=argparse.SUPPRESS)
            command.add_argument("--entry", help=argparse.SUPPRESS)
            command.add_argument("--storage-key", help=argparse.SUPPRESS)
            command.add_argument("--open-file", help=argparse.SUPPRESS)
        command.add_argument("--runs", type=Path, help="private run directory (STANDPOINT_RUNS)")
    return parser


def _binary(path):
    resolved = path.resolve(strict=True)
    require(resolved.is_file() and os.access(resolved, os.X_OK), f"executable unavailable: {path.name}")
    return resolved


def _revision(root):
    try:
        root = root.resolve(strict=True)
    except (OSError, RuntimeError, ValueError) as error:
        raise WireError("Standpoint origin unavailable") from error
    if (root / ".git").exists():
        return checkout_revision(root)
    origin_error = "foreign installed Standpoint origin"
    try:
        from standpoint import _native
        origin = Path(_native.__file__)
        resolved = origin.resolve(strict=True)
    except (AttributeError, ImportError, OSError, RuntimeError, TypeError, ValueError) as error:
        raise WireError(origin_error) from error
    require(origin.is_absolute() and resolved.is_file() and resolved.parent == root / "standpoint", origin_error)
    revision = getattr(_native, "BUILD_REVISION", None)
    require(isinstance(revision, str) and re.fullmatch(r"[a-f0-9]{40}", revision),
            "installed Standpoint build revision unavailable or invalid")
    return revision


def _runtime_home():
    runtime = os.environ.get("XDG_RUNTIME_DIR")
    parent = Path(runtime) if runtime else Path("/run/user") / str(os.getuid())
    private_directory(parent)
    path = parent / "standpoint"
    path.mkdir(mode=0o700, exist_ok=True)
    private_directory(path)
    return path


def _control_paths(args):
    runs_arg = args.runs or os.environ.get("STANDPOINT_RUNS")
    args.runs_notice = None
    if runs_arg is not None:
        requested = Path(runs_arg).absolute()
        if args.command == "run":
            private_directory(requested)
            return _runtime_home(), requested
        try:
            with _directory_fd(requested):
                return None, requested
        except LaunchPrerequisiteError as exc:
            reason = " ".join(str(exc).splitlines())
            if isinstance(exc, _UnsafeDirectoryAncestor):
                reason = f"ancestor ownership or permissions (mode {exc.error_detail['mode']}). {reason}"
            # A later refusal still names the folder that the person asked for.
            args.runs_notice = f"Refused {str(requested)!r} because {reason}"
    home = _runtime_home()
    runs = home / "runs"
    runs.mkdir(mode=0o700, exist_ok=True)
    with _directory_fd(runs):
        if runs_arg is not None:
            args.runs_notice = f"Using {str(runs)!r}. {args.runs_notice}"
    return home, runs


def _unmapped_overflow_uid(uid_map, overflow_uid):
    if not 0 <= overflow_uid < 2**32:
        return None
    for row in uid_map.removesuffix("\n").split("\n"):
        fields = re.findall(r"[^ \t\r\f]+", row)
        if len(fields) != 3 or not all(len(field) <= 10 and field.isascii() and field.isdecimal()
                                       for field in fields):
            return None
        inside, outside, count = map(int, fields)
        if not (0 < inside < 2**32 and 0 <= outside < 2**32 and 0 < count < 2**32):
            return None
        # A mapped overflow UID can identify a real owner in the namespace.
        if inside <= overflow_uid < inside + count:
            return None
    return overflow_uid


def _private_group(uid, gid):
    try:
        # Match environment.rs::local_account_sources. Enumeration needs local NSS sources.
        databases = set()
        for line in Path("/etc/nsswitch.conf").read_text(encoding="utf-8").split("\n"):
            name, colon, services = line.partition("#")[0].partition(":")
            name = name.strip(" \t")
            if not colon or name not in ("passwd", "group", "passwd_compat", "group_compat", "initgroups"):
                continue
            sources = re.findall(r"[^ \t\r\f]+", services)
            if name in databases or not sources or set(sources) - {"files", "compat", "systemd"}:
                return False
            # A compat include can consult NIS even without an explicit *_compat row.
            if name in ("passwd", "group") and "compat" in sources:
                accounts = Path("/etc", name).read_text(encoding="utf-8")
                if any(line.lstrip().startswith("+") for line in accounts.splitlines()):
                    return False
            databases.add(name)
        if not {"passwd", "group"} <= databases:
            return False
        user = pwd.getpwuid(uid)
        group, = (entry for entry in grp.getgrall()
                  if entry.gr_gid == gid or entry.gr_name == user.pw_name)
        return (user.pw_uid == uid and user.pw_gid == gid == group.gr_gid and user.pw_name == group.gr_name
                and all(member == user.pw_name for member in group.gr_mem)
                and [entry for entry in pwd.getpwall()
                     if entry.pw_gid == gid or entry.pw_uid == uid or entry.pw_name == user.pw_name] == [user])
    except (KeyError, OSError, ValueError):
        return False


def _private_group_parent(fd, uid, gid):
    try:
        # An extended ACL can grant someone else access through the group mode bits.
        os.getxattr(fd, "system.posix_acl_access")
    except OSError as error:
        return error.errno == errno.ENODATA and _private_group(uid, gid)
    return False


def _trusted_owner_mode(uid, mode, overflow_uid, *, final_path=False, gid=None, directory_fd=None):
    # Keep in sync with environment.rs::trusted_directory_owner_mode.
    caller = os.getuid()
    sticky = bool(mode & stat.S_ISVTX)
    if uid == overflow_uid and uid != caller:
        if final_path:
            return sticky
        return not mode & 0o022 or (bool(mode & 0o002) and sticky)
    return (uid in (0, caller) and (not mode & 0o022 or (uid == 0 and sticky))
            or uid == caller and not final_path and mode & 0o022 == 0o020
            and directory_fd is not None and _private_group_parent(directory_fd, uid, gid))


def _ancestor_remedy(path, info):
    try:
        login_home = Path(pwd.getpwuid(os.getuid()).pw_dir)
    except (KeyError, OSError, ValueError):
        login_home = None
    label = quote(str(path))
    for home in (Path(os.environ.get("HOME", "")), login_home):
        if home is not None and home != Path("/") and path.is_relative_to(home):
            label = "~" if path == home else "~/" + quote(str(path.relative_to(home)))
            break
    problem = f"Untrusted directory {label}."
    if info.st_uid != os.getuid():
        return f"{problem} Choose a run directory with trusted ancestors."
    mode = "go-w" if info.st_mode & stat.S_IWOTH else "g-w"
    return f"{problem} Run chmod {mode} {label}."


@contextmanager
def _directory_fd(path, *, temporary=False):
    if not temporary:
        private_directory(path)
    overflow_uid = None
    try:
        uid_map = Path("/proc/self/uid_map").read_text(encoding="ascii")
        overflow = int(Path("/proc/sys/kernel/overflowuid").read_text(encoding="ascii"))
        overflow_uid = _unmapped_overflow_uid(uid_map, overflow)
    except (OSError, ValueError):
        pass
    fd = os.open("/", DIRECTORY_FLAGS)
    try:
        # Walk every component without following links. L3 uses absolute paths,
        # so each parent must also prevent another UID from renaming its child.
        ancestor = Path("/")
        for component in path.parts[1:]:
            parent = os.fstat(fd)
            if not _trusted_owner_mode(parent.st_uid, parent.st_mode, overflow_uid,
                                       gid=parent.st_gid, directory_fd=fd):
                mode = f"{stat.S_IMODE(parent.st_mode):04o}"
                remedy = _ancestor_remedy(ancestor, parent)
                raise _UnsafeDirectoryAncestor(
                    remedy, "private_prefix_required", remedy, mode=mode)
            ancestor /= component
            try:
                child = os.open(component, DIRECTORY_FLAGS, dir_fd=fd)
            except OSError as exc:
                raise _private_directory_unavailable(ancestor, exc) from exc
            os.close(fd)
            fd = child
        info = os.fstat(fd)
        if temporary:
            require(not info.st_mode & stat.S_ISGID
                    and _trusted_owner_mode(info.st_uid, info.st_mode, overflow_uid, final_path=True)
                    and os.access(".", os.W_OK | os.X_OK, dir_fd=fd, effective_ids=True),
                    f"unsafe or unwritable temporary directory: {path}")
        else:
            _require_private_mode(path, info)
        yield fd
    finally:
        os.close(fd)


def _temporary_root():
    path = Path(os.environ.get("TMPDIR") or "/tmp")
    try:
        root = path.resolve(strict=True)
        with _directory_fd(root, temporary=True):
            return root
    except (OSError, ValueError, RuntimeError) as error:
        raise LaunchPrerequisiteError(
            f"unusable TMPDIR: {path}", "tmpdir_unusable",
            f"Choose an existing, writable and trusted TMPDIR in place of {str(path)!r}.",
            code="tmpdir_unusable") from error


def _require_same_directory(path, fd):
    with _directory_fd(path) as current:
        require(os.path.samestat(os.fstat(fd), os.fstat(current)), f"directory changed: {path}")


def _require_fresh(directory, name, message):
    try:
        os.stat(name, dir_fd=directory, follow_symlinks=False)
    except FileNotFoundError:
        return
    raise WireError(message)


@contextmanager
def _exclusive(home, *, desktop=False):
    with _directory_fd(home) as fd:
        pending = home / "custody.json"
        if not desktop:
            try:
                fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError as exc:
                raise WireError("another Standpoint CLI run holds custody") from exc
            _require_fresh(fd, pending.name, f"prior Standpoint run retains custody; inspect {pending}")
        yield pending, fd


def _publish(path, value, *, directory_fd=None):
    _publish_bytes(path, json_bytes(value) + b"\n", directory_fd=directory_fd)


def _publish_bytes(path, data, *, directory_fd=None):
    with _directory_fd(path.parent) as fd:
        if directory_fd is not None:
            require(os.path.samestat(os.fstat(directory_fd), os.fstat(fd)),
                    f"directory changed: {path.parent}")
        temporary = f".standpoint-{uuid4().hex}"
        flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW
        stream_fd = os.open(temporary, flags, 0o600, dir_fd=fd)
        try:
            with os.fdopen(stream_fd, "wb") as stream:
                stream.write(data)
                stream.flush()
                os.fsync(stream.fileno())
            _require_same_directory(path.parent, fd)
            os.link(temporary, path.name, src_dir_fd=fd, dst_dir_fd=fd, follow_symlinks=False)
        finally:
            os.unlink(temporary, dir_fd=fd)
        os.fsync(fd)
        _require_same_directory(path.parent, fd)


def _publish_output(path, value, fd, errors, name):
    try:
        _publish(path, value, directory_fd=fd)
    except OPERATION_ERRORS as exc:
        errors[name] = str(exc)
        return None
    return str(path)


def _run_outputs(receipt, errors, destination, runs_fd, export, export_fd):
    if errors:
        receipt["output_errors"] = errors
    result = {"receipt": _publish_output(destination, receipt, runs_fd, errors, "local_receipt")}
    if export is not None:
        if errors:
            receipt["output_errors"] = errors
        result["receipt_out"] = _publish_output(export, receipt, export_fd, errors, "receipt_export")
    if errors:
        result["output_errors"] = errors
    return result


def _release_custody(pending, fd):
    _require_same_directory(pending.parent, fd)
    os.unlink(pending.name, dir_fd=fd)
    os.fsync(fd)


@contextmanager
def _exchange_fd(exchange, run_fd):
    # The private run directory pins the staging name.
    fd = os.open(exchange.name, DIRECTORY_FLAGS, dir_fd=run_fd)
    try:
        yield fd
    finally:
        os.close(fd)


def _require_same_exchange(exchange, run_fd, fd):
    current = os.stat(exchange.name, dir_fd=run_fd, follow_symlinks=False)
    require(os.path.samestat(os.fstat(fd), current), f"exchange directory changed: {exchange}")


def _require_run_paths(exchange, runs_fd, run_fd, exchange_fd):
    _require_same_directory(exchange.parent.parent, runs_fd)
    if run_fd is not None:
        _require_same_directory(exchange.parent, run_fd)
    if exchange_fd is not None:
        _require_same_exchange(exchange, run_fd, exchange_fd)


def _process_start(pid, *, include_zombie=False):
    try:
        _, separator, tail = Path(f"/proc/{pid}/stat").read_text().rpartition(")")
    except FileNotFoundError:
        return None
    fields = tail.split()
    require(separator and len(fields) > 19 and fields[19].isdigit(), "process identity is unreadable")
    birth = int(fields[19])
    require(not include_zombie or birth > 0, "process identity is unreadable")
    return None if not include_zombie and fields[0] == "Z" else birth


def _publish_custody(pending, fd, record):
    pid = os.getpid()
    birth = _process_start(pid)
    require(birth is not None, "custody owner identity is absent")
    _publish(pending, {**record, "pid": pid, "pid_starttime": birth}, directory_fd=fd)


class _ActionInterrupted(UnsettledAction):
    """The launcher vanished or the owned action exceeded its deadline."""


class _Cancellation:
    def __init__(self):
        self.received = []
        self._native_attempt = None
        self.launcher_pid = None
        self.deadline = None
        self.action_timeout = None
        self.guard_reason = None

    def guard_signal(self, signum, _frame):
        if signum == signal.SIGUSR1 and os.getppid() == self.launcher_pid:
            return
        if signum == signal.SIGALRM and (self.deadline is None or time.monotonic() < self.deadline):
            return
        self.guard_reason = self.guard_reason or ("launcher_died" if signum == signal.SIGUSR1 else "deadline_expired")
        self.cancel_native_attempt()
        if self.deadline is not None:
            raise _ActionInterrupted(self.guard_reason)

    @contextmanager
    def action(self):
        if self.launcher_pid is None:
            yield
            return
        self.check()
        self.deadline = time.monotonic() + self.action_timeout
        try:
            signal.setitimer(signal.ITIMER_REAL, self.action_timeout)
            self.check()
            yield
            if time.monotonic() >= self.deadline:
                self.guard_signal(signal.SIGALRM, None)
            self.check()
        finally:
            self.deadline = None
            signal.setitimer(signal.ITIMER_REAL, 0)

    def request(self, signum, _frame):
        # The handler may run during acquisition, a cleanup call or another
        # handler. Record the request without locks, I/O or exceptions.
        self.received.append(signum)
        self.cancel_native_attempt()

    def cancel_native_attempt(self):
        token = self._native_attempt
        if token is not None:
            token.cancel()

    @contextmanager
    def native_attempt(self, token):
        require(self._native_attempt is None, "a native attempt is already active")
        self._native_attempt = token
        try:
            if self.is_set():
                token.cancel()
            yield
        finally:
            self._native_attempt = None

    @property
    def signum(self):
        return self.received[0] if self.received else None

    def is_set(self):
        return bool(self.received) or self.guard_reason is not None

    def check(self):
        if self.guard_reason:
            raise _ActionInterrupted(self.guard_reason)
        if self.is_set():
            raise InterruptedError("run cancelled")

    @contextmanager
    def signals(self):
        handlers = {sig: signal.signal(sig, self.request) for sig in SIGNAL_EXIT}
        try:
            yield
        finally:
            for sig, handler in handlers.items():
                signal.signal(sig, handler)
            for sig in self.received[1:]:
                print(f"standpoint: additional {signal.Signals(sig).name} recorded. "
                      "Cancellation and teardown continued.", file=sys.stderr)


def _poll_pidfd(pidfd, timeout):
    ready, mask = select.poll(), select.POLLIN | select.POLLHUP
    ready.register(pidfd, mask)
    end = time.monotonic() + timeout
    while (remaining := end - time.monotonic()) > 0:
        try:
            events = ready.poll(math.ceil(remaining * 1000))
        except InterruptedError:
            continue
        if any(event & mask for _, event in events):
            return max(0, end - time.monotonic())
        if events:
            raise OSError("viewer pidfd readiness unproved")
        break
    return None


def _stop_process(process):
    if process.poll() is not None:
        return
    try:
        process.terminate()
        try:
            process.wait(timeout=3)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait(timeout=3)
    except ProcessLookupError:
        if process.poll() is None:
            raise


def _stop_pid(pid, birth):
    """Stop a verified non-direct process by pidfd when its supervisor already exited."""
    if pid is None or _process_start(pid) != birth:
        return
    try:
        pidfd = os.pidfd_open(pid)
    except ProcessLookupError:
        return
    try:
        if _process_start(pid) != birth:
            return
        for sig in (signal.SIGTERM, signal.SIGKILL):
            try:
                signal.pidfd_send_signal(pidfd, sig)
            except ProcessLookupError:
                return
            if _poll_pidfd(pidfd, 3) is not None:
                return
        raise TimeoutError(f"process {pid} did not exit")
    finally:
        os.close(pidfd)


def _read_json_line(fd, buf, end, *, name, check=None, timeout_msg=None):
    while b"\n" not in buf:
        if check is not None:
            check()
        remaining = end - time.monotonic()
        require(remaining > 0, timeout_msg or f"{name} timed out")
        if select.select([fd], [], [], min(.05, remaining) if check else remaining)[0]:
            chunk = os.read(fd, 4096)
            require(chunk and len(buf) + len(chunk) <= 8192, f"{name} stream ended or overflowed")
            buf += chunk
    line, buf = buf.split(b"\n", 1)
    row = _native_reply(line, f"invalid {name}")
    require(isinstance(row, dict), f"invalid {name}")
    return row, buf


_O_DIR = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC
_XVFB_ERR = "private Xvfb did not provide an admitted display"


def _stat_id(parent_fd, name):
    st = os.stat(name, dir_fd=parent_fd, follow_symlinks=False)
    return (st.st_dev, st.st_ino)


# Sole spawner and reaper for an unmanaged private Xvfb seat and its optional passive viewer.
# Holds controller pidfd, pinned run dir fd and duplicate reservation socket before creating
# Xauthority or spawning children, releasing the reservation only after cleanup completes.
_DISPLAY_SUPERVISOR = """
from contextlib import suppress
import json, os, select, signal, struct, subprocess, sys, time

owner_fd, run_fd, res_fd, viewer_out_fd = map(int, sys.argv[1:5])
scratch, xvfb_bin, display_name = sys.argv[5:8]
PI, PH = select.POLLIN, select.POLLIN | select.POLLHUP
O_DIR = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC
O_NEW = os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW | os.O_CLOEXEC
XVFB_ERR = "private Xvfb did not provide an admitted display"
wake_r, wake_w = os.pipe()
for fd in (wake_r, wake_w):
    os.set_blocking(fd, False)
signal.set_wakeup_fd(wake_w, warn_on_full_buffer=False)
for sig in (signal.SIGTERM, signal.SIGINT):
    signal.signal(sig, lambda *_: None)

def send(**kw):
    with suppress(BrokenPipeError, OSError):
        os.write(1, (json.dumps(kw, separators=(",", ":")) + "\\n").encode())

def close_fds(*fds):
    for fd in fds:
        if fd is not None and fd >= 0:
            with suppress(OSError):
                os.close(fd)

def poll_once(extra=(), timeout=None, *, base=True):
    p = select.poll()
    for fd, mask in (((owner_fd, PI), (wake_r, PI)) if base else ()) + tuple(extra):
        p.register(fd, mask)
    try:
        return dict(p.poll(timeout))
    except InterruptedError:
        return dict(p.poll(0))

def owner_gone():
    return bool(poll_once(timeout=0))

def proc_start(pid):
    with suppress(FileNotFoundError), open(f"/proc/{pid}/stat", errors="replace") as f:
        _, sep, tail = f.read().rpartition(")")
        p = tail.split()
        return int(p[19]) if sep and len(p) > 19 and p[19].isdigit() else None

targets = {"viewer": [None, None], "xvfb": [None, None]}
ids = {"work": None, "auth": None}
work_name = work_fd = None

def spawn(name, argv, **kw):
    proc = subprocess.Popen(argv, stdin=subprocess.DEVNULL, start_new_session=True, **kw)
    pfd = None
    with suppress(AttributeError, OSError):
        pfd = os.pidfd_open(proc.pid)
    targets[name] = [proc, pfd]
    return proc, proc_start(proc.pid)

def close_pfd(entry):
    close_fds(entry[1])
    entry[1] = None

def stop_target(name):
    entry = targets[name]
    proc, pfd = entry
    if proc is None or proc.poll() is not None:
        close_pfd(entry)
        return None
    try:
        for sig in (signal.SIGTERM, signal.SIGKILL):
            try:
                proc.send_signal(sig)
            except ProcessLookupError:
                if proc.poll() is not None:
                    break
                raise
            end = time.monotonic() + 3.0
            if pfd is None:
                with suppress(subprocess.TimeoutExpired):
                    proc.wait(timeout=3.0)
            else:
                while (rem := end - time.monotonic()) > 0:
                    ev = poll_once(((pfd, PH),), int(rem * 1000) + 1, base=False)
                    if ev.get(pfd, 0) & PH:
                        proc.wait(timeout=max(0.05, end - time.monotonic()))
                        break
                    if ev:
                        raise OSError("child pidfd readiness unproved")
            if proc.poll() is not None:
                break
        else:
            raise subprocess.TimeoutExpired(proc.args, 3.0)
    except (OSError, subprocess.SubprocessError) as exc:
        return str(exc)
    close_pfd(entry)
    return None

def remove_auth():
    err = None
    for key, pfd, name, fn, msg in (
        ("auth", work_fd, "Xauthority", os.unlink, "viewer authority changed"),
        ("work", run_fd, work_name, os.rmdir, "viewer display directory changed"),
    ):
        if pfd is None or name is None or ids[key] is None:
            continue
        try:
            st = os.stat(name, dir_fd=pfd, follow_symlinks=False)
            if (st.st_dev, st.st_ino) != ids[key]:
                err = err or msg
                continue
            fn(name, dir_fd=pfd)
            ids[key] = None
        except FileNotFoundError:
            ids[key] = None
        except OSError as exc:
            err = err or str(exc)
    return err

def run():
    global work_name, work_fd, viewer_out_fd
    if owner_gone():
        return
    for _ in range(32):
        name = f"standpoint-display-{os.urandom(6).hex()}"
        with suppress(FileExistsError):
            os.mkdir(name, 0o700, dir_fd=run_fd)
            work_name = name
            break
    else:
        raise OSError("could not create viewer display directory")
    work_fd = os.open(work_name, O_DIR, dir_fd=run_fd)
    ids["work"] = (st := os.fstat(work_fd)).st_dev, st.st_ino
    req = display_name[1:].encode("ascii")
    with os.fdopen(os.open("Xauthority", O_NEW, 0o600, dir_fd=work_fd), "wb") as stream:
        ids["auth"] = (st := os.fstat(stream.fileno())).st_dev, st.st_ino
        stream.write(struct.pack("!H", 65535) + b"".join(
            struct.pack("!H", len(f)) + f for f in (b"", req, b"MIT-MAGIC-COOKIE-1", os.urandom(16))))
    work_path = f"{scratch}/{work_name}"
    auth_path = f"{work_path}/Xauthority"
    if owner_gone():
        return
    rfd, wfd = os.pipe()
    try:
        try:
            xvfb, xvfb_start = spawn("xvfb", [xvfb_bin, display_name, "-displayfd", str(wfd),
                                              "-screen", "0", "1700x1050x24", "-nolisten", "tcp",
                                              "-noreset", "-auth", auth_path],
                                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, pass_fds=(wfd,))
        finally:
            os.close(wfd)
        end, num = time.monotonic() + 5.0, b""
        while not num.endswith(b"\\n"):
            rem = end - time.monotonic()
            if rem <= 0:
                raise OSError("private Xvfb did not become ready")
            ev = poll_once(((rfd, PH), (0, PH)), min(50, int(rem * 1000) + 1))
            if ev.get(owner_fd) or ev.get(wake_r) or ev.get(0):
                return
            if ev.get(rfd):
                chunk = os.read(rfd, 32)
                num += chunk
                if not chunk or len(num) > 32:
                    raise OSError(XVFB_ERR)
        if num.strip() != req or xvfb.poll() is not None:
            raise OSError(XVFB_ERR)
    finally:
        os.close(rfd)
    if owner_gone():
        return
    send(event="seat_ready", work=work_name, auth=auth_path, work_id=list(ids["work"]),
         auth_id=list(ids["auth"]), xvfb_pid=xvfb.pid, xvfb_start=xvfb_start)

    buf = b""
    while not owner_gone():
        while b"\\n" in buf:
            line, buf = buf.split(b"\\n", 1)
            if not line:
                continue
            cmd = json.loads(line.decode())
            op = cmd.get("op")
            if op == "spawn_viewer":
                if owner_gone():
                    return
                if targets["viewer"][0] is not None or viewer_out_fd < 0:
                    send(event="error", error="viewer channel unavailable")
                    continue
                lfd = os.open(cmd["log"], O_NEW, 0o600, dir_fd=run_fd)
                try:
                    v, v_start = spawn("viewer", cmd["argv"], env={**os.environ, "HOME": work_path},
                                       stdout=viewer_out_fd, stderr=lfd)
                finally:
                    close_fds(lfd, viewer_out_fd)
                    viewer_out_fd = -1
                if owner_gone():
                    return
                send(event="viewer_started", pid=v.pid, start=v_start)
            elif op in ("stop_viewer", "stop_xvfb", "remove_auth"):
                err = remove_auth() if op == "remove_auth" else stop_target(op[5:])
                send(event=op, ok=err is None, error=err)
            elif op == "stop":
                return
        ev = poll_once(((0, PH), *((p, PI) for _, p in targets.values() if p is not None)))
        if ev.get(owner_fd) or ev.get(wake_r):
            return
        for entry in targets.values():
            if entry[1] is not None and ev.get(entry[1]):
                with suppress(Exception):
                    entry[0].wait(timeout=0)
                close_pfd(entry)
        if ev.get(0):
            chunk = os.read(0, 4096)
            if not chunk:
                # A kept seat belongs to the resident even after the controller's pipe closes.
                if len(sys.argv) > 8:
                    poll_once()
                return
            buf += chunk

cleanup_err = None
try:
    run()
except Exception as exc:
    send(event="error", error=str(exc))
finally:
    for fn in (lambda: stop_target("viewer"), lambda: stop_target("xvfb"), remove_auth):
        err = fn()
        if cleanup_err is None:
            cleanup_err = err
    with suppress(ValueError, OSError):
        signal.set_wakeup_fd(-1)
    close_fds(*(p for _, p in targets.values()), work_fd, run_fd, owner_fd, viewer_out_fd, wake_r, wake_w, res_fd)
raise SystemExit(0 if cleanup_err is None else 1)
"""


class _Display:
    """Start an authenticated Xvfb with a run-owned foreground sentinel."""

    def __init__(self, binaries, scratch, cancel, stack, *, check=None, name=None, managed=True,
                 run_fd=None, reservation=None, viewer_stdout=None, resident=None):
        check = cancel.check if check is None else check
        check()
        self.name = name = _private_display(stack) if name is None else name
        self.processes, self._targets, self._sup_buf, self._closed = [], {}, b"", False
        self.work_name = self.work_id = self.auth_id = self.supervisor = None
        if not managed:
            self.auth = None
            owner_fd, sup_run_fd, sup_res_fd = os.pidfd_open(resident or os.getpid()), -1, -1
            try:
                sup_run_fd = os.dup(run_fd) if run_fd is not None else os.open(scratch, _O_DIR)
                sup_res_fd = os.dup(reservation.fileno()) if reservation is not None else -1
                sup_out_fd = -1 if viewer_stdout is None else viewer_stdout
                pass_fds = tuple(fd for fd in (owner_fd, sup_run_fd, sup_res_fd, sup_out_fd) if fd >= 0)
                self.supervisor = subprocess.Popen(
                    [sys.executable, "-IBS", "-c", _DISPLAY_SUPERVISOR,
                     *map(str, (owner_fd, sup_run_fd, sup_res_fd, sup_out_fd, scratch, binaries["Xvfb"], name)),
                     *(["kept"] if resident else [])],
                    env=VIEWER_ENV, pass_fds=pass_fds, start_new_session=True,
                    stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                )
            finally:
                for fd in (owner_fd, sup_run_fd, sup_res_fd):
                    if fd >= 0:
                        os.close(fd)
            self.processes.append((self.supervisor, _process_start(self.supervisor.pid, include_zombie=True)))
            stack.callback(self.close)
            row = self._read_reply(time.monotonic() + 6, check=check)
            require(row.get("event") == "seat_ready", row.get("error") or _XVFB_ERR)
            self.work_name, self.auth = row["work"], Path(row["auth"])
            self.work_id, self.auth_id = tuple(row["work_id"]), tuple(row["auth_id"])
            xvfb_pid, xvfb_start = row["xvfb_pid"], row["xvfb_start"]
            require(positive(xvfb_pid) and positive(xvfb_start), _XVFB_ERR)
            self._targets["xvfb"] = (xvfb_pid, xvfb_start)
            self.processes.insert(0, (SimpleNamespace(pid=xvfb_pid), xvfb_start))
            return
        work = Path(stack.enter_context(tempfile.TemporaryDirectory(prefix="standpoint-display-", dir=scratch)))
        auth = work / "Xauthority"
        # Native X11 reads the display number from the cookie. Verify the same
        # number on Xvfb's readiness pipe before using the authenticated seat.
        number_requested = name[1:].encode("ascii")
        fields = (b"", number_requested, b"MIT-MAGIC-COOKIE-1", os.urandom(16))
        fd = os.open(auth, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        with os.fdopen(fd, "wb") as stream:
            stream.write(struct.pack("!H", 65535))
            for field in fields:
                stream.write(struct.pack("!H", len(field)) + field)

        def start(argv, env, **options):
            check()
            process = subprocess.Popen(
                argv, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL, start_new_session=True, **options,
            )
            stack.callback(_stop_process, process)
            return process

        read_fd, write_fd = os.pipe()
        try:
            try:
                server = start([binaries["Xvfb"], name, "-displayfd", str(write_fd),
                                "-screen", "0", "1700x1050x24",
                                "-nolisten", "tcp", "-noreset", "-auth", auth], VIEWER_ENV, pass_fds=(write_fd,))
            finally:
                os.close(write_fd)
            # Xvfb writes the number and its newline separately; closing before the newline fails it with EPIPE.
            deadline, number = time.monotonic() + 5, b""
            while not number.endswith(b"\n"):
                check()
                remaining = deadline - time.monotonic()
                require(remaining > 0, "private Xvfb did not become ready")
                if select.select([read_fd], [], [], min(.05, remaining))[0]:
                    chunk = os.read(read_fd, 32)
                    number += chunk
                    require(chunk and len(number) <= 32, _XVFB_ERR)
            number = number.strip()
            require(number == number_requested and server.poll() is None, _XVFB_ERR)
        finally:
            os.close(read_fd)
        self.auth = auth
        env = {**VIEWER_ENV, "DISPLAY": self.name, "XAUTHORITY": str(auth), "HOME": str(work)}
        wm = start([binaries["openbox"], "--sm-disable", "--config-file", "/dev/null"], env)
        title = f"standpoint-sentinel-{uuid4().hex}"
        sentinel = start([binaries["xmessage"], "-title", title, "-geometry", "180x80+10+10",
                          "Standpoint focus sentinel"], env)

        deadline = time.monotonic() + 8

        def xdotool(*args):
            check()
            argv = [binaries["xdotool"], *args]
            end = min(deadline, time.monotonic() + 2)
            with ExitStack() as probe:
                process = subprocess.Popen(argv, env=env, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
                probe.enter_context(process.stdout)
                probe.callback(_stop_process, process)
                while True:
                    check()
                    remaining = end - time.monotonic()
                    if remaining <= 0:
                        raise subprocess.TimeoutExpired(argv, 2)
                    try:
                        stdout, _ = process.communicate(timeout=min(.05, remaining))
                        return process.returncode, stdout.strip()
                    except subprocess.TimeoutExpired:
                        continue

        while time.monotonic() < deadline:
            check()
            exited = [f"{name} rc={rc}" for name, child in (("Xvfb", server), ("openbox", wm), ("xmessage", sentinel))
                      if (rc := child.poll()) is not None]
            require(not exited, "private display startup failed: " + ", ".join(exited))
            try:
                rc, xid = xdotool("search", "--onlyvisible", "--name", f"^{title}$")
                if (rc == 0 and xid.isdigit()
                        and xdotool("windowactivate", "--sync", xid)[0] == 0
                        and xdotool("getactivewindow")[1] == xid):
                    self.sentinel = int(xid)
                    return
            except subprocess.TimeoutExpired:
                pass
            time.sleep(.05)
        raise WireError("private foreground sentinel could not be verified")

    def _read_reply(self, end, *, check=None):
        row, self._sup_buf = _read_json_line(
            self.supervisor.stdout.fileno(), self._sup_buf, end,
            name="viewer supervisor reply", check=check, timeout_msg="viewer supervisor timed out",
        )
        return row

    def _command(self, payload, end, *, check=None):
        self.supervisor.stdin.write(json_bytes(payload) + b"\n")
        self.supervisor.stdin.flush()
        return self._read_reply(end, check=check)

    def _request(self, op, timeout, message):
        if self.supervisor is None or self.supervisor.poll() is not None:
            return False
        try:
            row = self._command({"op": op}, time.monotonic() + timeout)
            require(row.get("event") == op and row.get("ok") is True, row.get("error") or message)
            return True
        except (BrokenPipeError, OSError, WireError):
            if self.supervisor.poll() is None:
                raise
            return False

    def spawn_viewer(self, argv, log_name, end, *, check=None):
        if check is not None:
            check()
        row = self._command({"op": "spawn_viewer", "argv": list(map(str, argv)), "log": log_name}, end, check=check)
        require(row.get("event") == "viewer_started" and positive(row.get("pid")) and positive(row.get("start")),
                row.get("error") or "viewer process startup unproved")
        self._targets["viewer"] = pair = (row["pid"], row["start"])
        return pair

    def _stop_managed(self, target, message):
        pid, start = self._targets.get(target, (None, None))
        if pid is not None and not self._request(f"stop_{target}", 8, message):
            _stop_pid(pid, start)

    def stop_viewer(self):
        self._stop_managed("viewer", "viewer stop unproved")

    def stop_xvfb(self):
        self._stop_managed("xvfb", "viewer Xvfb stop unproved")

    def remove_auth(self, *, run_fd=None):
        if (self.work_name is None or self._request("remove_auth", 5, "viewer authority removal unproved")
                or run_fd is None or self.work_id is None):
            return
        with suppress(FileNotFoundError):
            wfd = os.open(self.work_name, _O_DIR, dir_fd=run_fd)
            try:
                require(((st := os.fstat(wfd)).st_dev, st.st_ino) == self.work_id, "viewer display directory changed")
                if self.auth_id is not None:
                    with suppress(FileNotFoundError):
                        require(_stat_id(wfd, "Xauthority") == self.auth_id, "viewer authority changed")
                        os.unlink("Xauthority", dir_fd=wfd)
            finally:
                os.close(wfd)
            require(_stat_id(run_fd, self.work_name) == self.work_id, "viewer display directory changed")
            os.rmdir(self.work_name, dir_fd=run_fd)

    def verify_auth_absent(self, *, run_fd=None, check_path=True):
        if run_fd is not None and self.work_name is not None and self.work_id is not None:
            with suppress(FileNotFoundError):
                require(_stat_id(run_fd, self.work_name) != self.work_id, "viewer authority removal unproved")
        if check_path and self.auth is not None:
            require(not os.path.lexists(self.auth), "viewer authority removal unproved")

    def close(self):
        if self._closed or self.supervisor is None:
            return
        sup = self.supervisor
        if sup.stdin and not sup.stdin.closed:
            with suppress(BrokenPipeError, OSError, ValueError):
                sup.stdin.write(b'{"op":"stop"}\n')
                sup.stdin.flush()
            with suppress(OSError):
                sup.stdin.close()
        try:
            sup.wait(timeout=8)
        except subprocess.TimeoutExpired:
            _stop_process(sup)
        if sup.stdout and not sup.stdout.closed:
            with suppress(OSError):
                sup.stdout.close()
        require(sup.returncode == 0, f"viewer supervisor cleanup failed (rc={sup.returncode})")
        self._closed = True


class _SessionViewer:
    """Present an owned receiver on a private X11 seat with separate focus and input state."""

    def __init__(self):
        self.reservation, self.display = ExitStack(), ExitStack()
        self.name = self.seat = self.viewer_pid = self.viewer_start = self.run_fd = self.number = None
        self._done = set()

    def start(self, allocation):
        end = time.monotonic() + 4

        def check():
            require(time.monotonic() < end, "viewer startup deadline")
            allocation._check_paths()

        check()
        binary, xvfb = _viewer_binary(), shutil.which("Xvfb", path=os.defpath)
        require(xvfb is not None, "viewer requires Xvfb")
        self.run_fd = allocation.run_fd
        self.name, reservation = self.reservation.enter_context(_reserve_display())
        viewer_r, viewer_w = os.pipe()
        try:
            try:
                self.seat = _Display(
                    {"Xvfb": xvfb}, allocation.run, None, self.display,
                    check=check, name=self.name, managed=False,
                    run_fd=allocation.run_fd, reservation=reservation, viewer_stdout=viewer_w,
                    resident=allocation.resources["host"]["pid"] if getattr(allocation, "keep", None) else None,
                )
            finally:
                os.close(viewer_w)
            check()
            binding, seat = allocation.binding, self.seat
            argv = [binary, "--socket", allocation.socket, "--session", binding["session"],
                    "--display", seat.name, "--xauthority", seat.auth]
            self.viewer_pid, self.viewer_start = seat.spawn_viewer(argv, "viewer.log", end, check=check)
            ready, paint = self._first_paint(viewer_r, binding, end)
        finally:
            os.close(viewer_r)
        return {"status": "passive", "display": seat.name, "xauthority": str(seat.auth),
                "pid": self.viewer_pid, "xid": ready, "paint": paint, "window": self.number}

    @property
    def window(self):
        if self.number is not None and _process_start(self.viewer_pid) == self.viewer_start:
            return self.number

    def _first_paint(self, fd, binding, end):
        ready, pending = None, b""
        while True:
            row, pending = _read_json_line(fd, pending, end, name="viewer receipt",
                                           timeout_msg="viewer paint unproved")
            if row.get("event") == "ready":
                ready = row.get("xid")
                self.number = row.get("window")
                require(positive(ready) and row.get("pid") == self.viewer_pid and positive(self.number),
                        "foreign viewer receipt")
            elif row.get("event") == "paint" and row.get("visible") is True:
                require(ready is not None and row.get("session") == binding["session"]
                        and row.get("host") == binding["host"]
                        and _process_start(self.viewer_pid) == self.viewer_start
                        and sha256(row.get("sha256"))
                        and all(positive(row.get(k)) for k in ("width", "height", "control_epoch", "geometry_epoch")),
                        "foreign viewer paint")
                return ready, row

    def _once(self, key, active, fn):
        if active and key not in self._done:
            fn()
            self._done.add(key)

    def _stop_viewer(self):
        self._once("viewer", self.viewer_pid is not None, lambda: self.seat.stop_viewer())

    def _stop_xvfb(self):
        self._once("xvfb", self.seat is not None, lambda: self.seat.stop_xvfb())

    def _remove_auth(self):
        self._once("auth", self.seat is not None, lambda: self.seat.remove_auth(run_fd=self.run_fd))

    def _stop_supervisor(self):
        self._once("supervisor", self.seat is not None, lambda: self.seat.close())

    def _verify_removed(self, dispose):
        procs = [(SimpleNamespace(pid=self.viewer_pid), self.viewer_start)] if self.viewer_pid is not None else []
        for child, birth in procs + (self.seat.processes if self.seat is not None else []):
            require(_process_start(child.pid, include_zombie=True) != birth, "viewer process removal unproved")
        if self.name is not None:
            lock, socket_path = _display_paths(self.name[1:])
            require(not os.path.lexists(lock) and _x_socket_absent(socket_path), "viewer display removal unproved")
        if self.seat is not None:
            self.seat.verify_auth_absent(run_fd=self.run_fd, check_path=not dispose)

    def close(self, *, dispose=False):
        first_error = None

        def step(fn):
            nonlocal first_error
            try:
                fn()
            except OPERATION_ERRORS as error:
                if first_error is None:
                    first_error = error

        for fn in (self._stop_viewer, self._stop_xvfb, self._remove_auth):
            step(fn)
        if first_error is None or dispose:
            for fn in (self._stop_supervisor, self.display.close):
                step(fn)
        if first_error is None:
            step(lambda: self._verify_removed(dispose))
        if first_error is None or dispose:
            step(self.reservation.close)
        if first_error is not None:
            raise first_error


_WINDOW_REFUSALS = {
    'runtime: {"errno":2,"kind":"not_found"}': "DISPLAY {display} has no file at XAUTHORITY {authority}",
    "display_unavailable": "no X server answers on DISPLAY {display}",
    "display_auth_rejected": "DISPLAY {display} refused X11 setup with XAUTHORITY {authority}",
    "display_peer_mismatch": "another user's process serves this DISPLAY",
    "invalid_authority": "XAUTHORITY {authority} is not a private file of yours with an entry for this DISPLAY ({display})",
    "standpoint_display": "Standpoint made this DISPLAY for a session",
}


def _window_line(session, reason=None):
    """Tell a person in one line where the window of a session is, or why there is none and what helps."""
    command = f"`standpoint view {session[:6]}`"
    if reason is None:
        return f"This session is open in a window on the desktop. {command} opens it again."
    reason, code = " ".join(reason.split()), reason.partition(":")[0]
    if words := _WINDOW_REFUSALS.get(reason, _WINDOW_REFUSALS.get(code)):
        location = words.format(display=os.environ.get("DISPLAY", ""),
                                authority=os.environ.get("XAUTHORITY") or Path.home() / ".Xauthority")
        reason = f"{location} ({code})"
    return (f"No window: {reason.rstrip('.')}. Run {command} in a terminal of your desktop, "
            "where DISPLAY and XAUTHORITY are its own.")


class _DesktopWindow:
    """Show a session in a live window on the display of whoever started this command."""

    process = number = None

    @property
    def window(self):
        if self.process is not None and self.process.poll() is None:
            return self.number

    def start(self, allocation, focus="quiet"):
        display = os.environ.get("DISPLAY", "")
        require(CALLER_DISPLAY.fullmatch(display) or re.fullmatch(r"localhost:[0-9]+(?:\.0)?", display),
                "a window needs a local X display or an SSH-forwarded localhost display in DISPLAY")
        binding = allocation.binding
        argv = [_viewer_binary(), "--socket", allocation.socket, "--session", binding["session"],
                "--display", display, "--xauthority",
                os.environ.get("XAUTHORITY") or Path.home() / ".Xauthority",
                "--target", f"{binding['display']},{binding['xauthority']}", "--window", focus]
        # The window may outlive this command, so its log is not a file of the run.
        env = VIEWER_ENV.copy()
        if board := getattr(allocation, "board", None):
            env["STANDPOINT_BOARD"] = board
        with os.fdopen(os.memfd_create("viewer"), "w+b") as log:
            self.process = subprocess.Popen(argv, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                            stderr=log, start_new_session=True)
            with self.process.stdout as ready:
                try:
                    event, _ = _read_json_line(ready.fileno(), b"", time.monotonic() + 5, name="viewer")
                    require(event.get("event") == "ready" and event.get("pid") == self.process.pid
                            and positive(event.get("window")), "the viewer ended before it showed its window")
                    self.number = event["window"]
                except WireError as error:
                    self.close()
                    log.seek(0)
                    raise WireError(log.read(4096).decode(errors="replace").strip() or str(error)) from error
        return {"status": "desktop", "pid": self.process.pid, "window": self.number}

    def close(self, *, dispose=False):
        if self.process is not None:
            _stop_process(self.process)


class _EarlierWindow:
    """The window that an earlier server opened for a kept session. It ends with the session."""
    close = staticmethod(lambda *, dispose=False: None)

    def __init__(self, run, session):
        self.session, self.receipt = session, {}
        with suppress(OSError, ValueError):
            self.receipt = json.loads((run / "viewer.json").read_bytes())

    @property
    def window(self):
        with suppress(OSError):
            if self.session in Path(f"/proc/{self.receipt.get('pid')}/cmdline").read_text().split("\0"):
                return self.receipt.get("window")


def _page_title(resident, session):
    """The page title that the server of this Browser session holds from the AI's last observation."""
    with suppress(OSError, TypeError, ValueError):
        server = re.search(r"^PPid:\t(\d+)", (resident / "status").read_text(), re.M)[1]
        for fd in Path(f"/proc/{server}/fd").iterdir():
            with suppress(OSError):
                if os.readlink(fd) == f"/memfd:standpoint-{session} (deleted)":
                    return fd.read_text()
    return ""


def _kept_call(host, binding, action):
    """A small request on the same socket, pinned like the frame and input channels."""
    from secrets import token_hex

    pin = host["socket"]
    request_id = token_hex(24)
    body = json_bytes(dict(version=1, request_id=request_id, body_len=0, op="kept",
                           args=dict(host=binding["host"], session=binding["session"], action=action)))
    with socket.socket(socket.AF_UNIX) as channel:
        channel.settimeout(5)
        path = Path(pin["path"])
        require(_resource_path(path) == pin, "resident socket changed")
        channel.connect(str(path))
        pid, uid, _ = struct.unpack("3i", channel.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12))
        require(uid == os.getuid() and pid == host["pid"] and _process_start(pid) == host["start_time"]
                and _resource_path(path) == pin, "foreign resident")
        channel.sendall(len(body).to_bytes(4, "big") + body)
        with channel.makefile("rb") as stream:
            length = int.from_bytes(stream.read(4), "big")
            require(0 < length <= 256 * 1024, "invalid resident reply length")
            reply = json.loads(stream.read(length))
    require(reply["version"] == 1 and reply["request_id"] == request_id and reply["body_len"] == 0,
            "foreign resident reply")
    if reply["error"]:
        code = reply["error"]["code"]
        raise LaunchPrerequisiteError("kept session unavailable", code, "inspect_session", code=code)
    return reply["result"]


def _resident_memory(pid):
    """Resident set of the host and the children it owns. Shared pages count in each process."""
    pending, visited, pages = [pid], set(), 0
    while pending:
        child = pending.pop()
        if child in visited:
            continue
        visited.add(child)
        proc = Path(f"/proc/{child}")
        with suppress(OSError, ValueError, IndexError):
            pages += int((proc / "statm").read_text().split()[1])
            for path in (proc / "task").glob("*/children"):
                with suppress(OSError):
                    pending.extend(map(int, path.read_text().split()))
    return pages * os.sysconf("SC_PAGE_SIZE") if pages else None


def _live_sessions(*, kept=False, name=None):
    """This user's Program and Browser sessions, from the residents that serve them now."""
    for process in Path("/proc").iterdir():
        try:
            if not process.name.isdecimal() or process.stat().st_uid != os.getuid():
                continue
            if kept and (process / "comm").read_text().strip() != "standpoint-host":
                continue
            argv = (process / "cmdline").read_text().split("\0")
            if Path(argv[0]).name != "standpoint-host" or "--work-dir" not in argv:
                continue
            if kept and ("--keep" not in argv or name is not None and argv[argv.index("--keep") + 1] != name):
                continue
            from standpoint._native import Client
            run = Path(argv[argv.index("--work-dir") + 1]).parent
            private_directory(run)
            opened = json.loads((run / "allocation.json").read_bytes())
            board = opened.get("board")
            binding, host = opened["session"], opened["resources"]["host"]
            socket = host["socket"]
            require(host["pid"] == int(process.name) and binding["mode"] == "owned", "foreign resident")
            client = Client(Path(socket["path"]), peer=(socket["dev"], socket["ino"], host["pid"], host["start_time"]))
            require(client.verify_peer() == binding["host"], "foreign resident")
            session = client.session(binding["session"])
            status = _retry_busy(native_status, session) if kept else native_status(session)
            info = {}
            if kept:
                require(argv[argv.index("--keep") + 1] == opened["name"], "session name changed")
                info = _kept_call(host, binding, "inspect")
            windows = status.get("program_windows", {}).get("windows") or [
                {"title": info.get("title", "") if kept else _page_title(process, binding["session"])}]
            title = max(windows, key=lambda row: row.get("focused", False))["title"]
        except (OSError, ValueError, KeyError, TypeError, IndexError):
            # A resident that is starting, closing or borrowed has no session to watch.
            continue
        holder = "none" if status.get("input_fenced") else status["holder"]
        row = SimpleNamespace(
            id=binding["session"], binding=binding, socket=socket["path"],
            board=board if board in BOARD_LETTERS else None,
            control={"ai": "AI", "human": "human"}.get(holder, "none"),
            title="".join(filter(str.isprintable, title)) or Path(binding["binding"]["executable"]).name)
        if kept:
            row.run, row.opened, row.session, row.client = run, opened, session, client
            row.status = status
            row.public = {key: opened[key] for key in ("name", "kind", "since")}
            row.public.update(title=row.title, memory_bytes=_resident_memory(host["pid"]),
                              holder_pid=info["holder_pid"], state="HUMAN" if holder == "human" else
                              "BUSY" if info["holder_pid"] else "AVAILABLE")
        yield row


def _sessions(name):
    if name is None:
        for row in _live_sessions(kept=True):
            print(json.dumps(row.public, ensure_ascii=False))
        return OK
    allocation = _DynamicAllocation.acquire(name)
    try:
        require(allocation.close(), "kept session cleanup unproved")
    except _KeptTurnUnavailable:
        allocation.disconnect()
        raise
    finally:
        allocation.dispose()
    print(f"Closed {name}.")
    return OK


def _view(wanted):
    sessions = sorted(_live_sessions(), key=lambda row: row.id)
    if wanted is None:
        print("ID      CONTROL  SESSION" if sessions else "No live sessions.")
        for row in sessions:
            print(f"{row.id[:6]}  {row.control:<7}  {row.title}")
        if len(sessions) != 1:
            return OK
    else:
        sessions = [row for row in sessions if row.id.startswith(wanted)]
        require(len(sessions) == 1, f"{len(sessions)} live sessions match {wanted}. "
                "`standpoint view` lists the live sessions and their IDs.")
    session, = sessions
    try:
        _DesktopWindow().start(session, "front")
    except OPERATION_ERRORS as error:
        raise WireError(_window_line(session.id, str(error))) from error
    print(_window_line(session.id), file=sys.stderr)
    return OK


def _attached_registration(receipt, kind, browser_storage_key=None):
    from standpoint.control import decode_message

    env_key = "STANDPOINT_ACT_BROWSER" if kind == "browser" else "STANDPOINT_ACT_AX"
    raw = os.environ.get(env_key, "")
    require(0 < len(raw.encode("utf-8", "surrogatepass")) <= 16384, f"explicit {kind} registration required")
    try:
        reg = decode_message(raw)
    except (ValueError, RecursionError) as exc:
        raise WireError(f"invalid {kind} registration JSON") from exc

    def fields(row, text, unsigned=(), nested=(), optional=()):
        return (isinstance(row, dict) and row.keys() - set(optional) == set(text) | dict(unsigned).keys() | set(nested)
                and all(isinstance(row[k], str) and not re.search(r"[\x00\ud800-\udfff]", row[k]) for k in text)
                and all(type(row[k]) is int and 0 <= row[k] < 1 << bits for k, bits in unsigned))

    require(fields(reg, ("display", "xauthority", "task_sha256"),
                   (("xid", 32), ("pid", 32), ("start_time", 64)), (kind, "fixture_manifest")),
            f"invalid {kind} registration fields")
    try:
        manifest = json_bytes(reg.pop("fixture_manifest"), allow_nan=False)
    except (ValueError, RecursionError) as exc:
        raise WireError(f"invalid {kind} registration JSON") from exc
    require(reg.pop("task_sha256") == receipt["task_sha256"] and manifest == json_bytes(receipt["fixture_manifest"]),
            f"foreign {kind} registration")
    task = receipt["task"].strip().rstrip(".!").rstrip()
    if kind == "ax":
        ax = reg["ax"]
        target = re.fullmatch(r"check ([\w .-]{1,128}?) in ([\w .-]{1,128}?) and leave that application open",
                              task, re.IGNORECASE)
        require(fields(ax, ("socket", "bus_id", "app", "title", "name"), (("sentinel", 32),),
                       ("actionable",))
                and ax["actionable"] is True and target is not None
                and (ax["name"], ax["title"]) == target.groups(),
                "invalid ax registration fields")
        ax["run"] = receipt["run_id"]
        return reg
    browser = reg["browser"]
    require(fields(browser, ("exe",), (("sentinel", 32), ("sentinel_pid", 32), ("sentinel_start", 64)),
                   ("criteria",), ("endpoint",))
            and fields(browser["criteria"], ("initial", "heading", "link", "destination", "effect_heading"),
                       optional=("preference",))
            and (browser.get("endpoint") is None
                 or fields(browser["endpoint"], ("browser_id", "target"), (("port", 16),))),
            "invalid browser registration fields")
    target = re.fullmatch(r"set the (?:catalogue )?([\w -]{1,128}?) preference to ([\w -]{1,128}?)"
                          r" and reload the page", task, re.IGNORECASE)
    if target or "preference" in browser["criteria"]:
        preference = browser["criteria"].get("preference")
        require(fields(preference, ("label", "value", "storage_key")) and target is not None
                and (preference["label"], preference["value"]) == target.groups()
                and preference["storage_key"] == browser_storage_key,
                "foreign browser preference")
    browser["run"] = receipt["run_id"]
    return reg


def _native_reply(raw, reason):
    try:
        reply = json.loads(raw)
        json_bytes(reply, allow_nan=False)
    except (ValueError, TypeError, RecursionError) as exc:
        raise WireError(reason) from exc
    return reply


def _process_identity(pid, birth):
    return type(pid) is int and 1 < pid < 1 << 32 and type(birth) is int and 0 < birth < 1 << 64


def _window_identity(row):
    return (isinstance(row, dict) and type(row.get("xid")) is int and 0 < row["xid"] < 1 << 32
            and _process_identity(row.get("pid"), row.get("start_time")))


def _browser_binding(binding, reg):
    return _window_identity(binding) and all(binding[k] == reg[k] for k in ("xid", "pid", "start_time"))


def _host_binary():
    return Path(sysconfig.get_path("scripts")) / "standpoint-host"


class _RuntimeManifestPrerequisite(LaunchPrerequisiteError, NativeRuntimeError):
    """A selected manifest refusal with instructions for the launch caller."""


def admit_native_runtime(root, host, *, selected_release=None):
    try:
        return _admit_native_runtime(root, host, selected_release=selected_release)
    except NativeRuntimeError as error:
        reason = getattr(error, "code", None)
        if reason in {"missing_runtime_manifest", "invalid_runtime_manifest"}:
            action = f"Restore {RUNTIME_MANIFEST} by reinstalling the selected Standpoint release."
            raise _RuntimeManifestPrerequisite(reason, reason, action, code=reason) from error
        raise


def _viewer_binary():
    try:
        return _binary(_host_binary().with_name("standpoint-viewer"))
    except (OSError, RuntimeError, ValueError) as exc:
        raise WireError("viewer requires standpoint-viewer") from exc


def _socket_roots(temp_root):
    """Parents for a relocated socket: TMPDIR, then a private XDG_RUNTIME_DIR, then a trusted /tmp."""
    roots = [temp_root]
    runtime = os.environ.get("XDG_RUNTIME_DIR")
    if runtime and os.path.isabs(runtime):
        try:
            path = Path(runtime)
            info = os.lstat(path)
            if (stat.S_ISDIR(info.st_mode) and info.st_uid == os.getuid()
                    and stat.S_IMODE(info.st_mode) == 0o700 and path.resolve(strict=True) == path):
                with _directory_fd(path, temporary=True):
                    roots.append(path)
        except (OSError, ValueError, RuntimeError):
            pass
    try:
        fallback = Path("/tmp").resolve(strict=True)
        with _directory_fd(fallback, temporary=True):
            roots.append(fallback)
    except (OSError, ValueError, RuntimeError):
        pass
    return list(dict.fromkeys(roots))


@contextmanager
def _private_socket_path(path, *, retain_directory=None, temp_root=None, owner=None):
    if len(os.fsencode(path)) <= UNIX_SOCKET_PATH_LIMIT:
        yield path
        return
    # A deep runs directory or TMPDIR must not make the socket unbindable.
    name = f"sp-{uuid4().hex[:8]}"
    candidates = [root / name / path.name for root in
                  _socket_roots(_temporary_root() if temp_root is None else temp_root)]
    socket = next((item for item in candidates if len(os.fsencode(item)) <= UNIX_SOCKET_PATH_LIMIT), None)
    if socket is None:
        length = min(len(os.fsencode(item)) for item in candidates)
        raise LaunchPrerequisiteError(
            f"private socket path is {length} bytes (limit {UNIX_SOCKET_PATH_LIMIT} bytes)",
            "socket_path_too_long",
            "Choose a shorter socket name, or set TMPDIR or XDG_RUNTIME_DIR to a shorter private directory.",
            length_bytes=length, limit_bytes=UNIX_SOCKET_PATH_LIMIT)
    directory = socket.parent
    directory.mkdir(mode=0o700)
    with _directory_fd(directory) as fd:
        try:
            if retain_directory is not None:
                retain_directory(directory, fd)
            yield socket
        finally:
            if owner is None or not owner.detached:
                _require_same_directory(directory, fd)
                directory.rmdir()


def _socket_at(socket, local, temp_root=None):
    if socket == local:
        return True
    roots = _socket_roots(_temporary_root() if temp_root is None else temp_root)
    return (socket.name == local.name and socket.parent.parent in roots
            and re.fullmatch(r"sp-[0-9a-f]{8}", socket.parent.name))


def _claimed_host_socket(run_dir, temp_root):
    # The owned-Browser launcher uses the socket already published by the allocation.
    name = "custody.json"
    with _directory_fd(run_dir) as fd:
        flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
        with os.fdopen(os.open(name, flags, dir_fd=fd), "rb") as stream:
            info = os.fstat(stream.fileno())
            require(stat.S_ISREG(info.st_mode) and info.st_uid == os.getuid() and info.st_nlink == 1,
                    "invalid resident custody marker")
            marker = json.load(stream)
            require(_retention_stamp(info) == _retention_stamp(os.stat(name, dir_fd=fd, follow_symlinks=False)),
                    "resident custody marker changed")
    require(isinstance(marker, dict) and marker.get("run_id") == run_dir.name
            and marker.get("pid") == os.getpid() and marker.get("pid_starttime") == _process_start(os.getpid()),
            "foreign resident custody marker")
    local = run_dir / HOST_SOCKET_RELATIVE
    raw = marker.get("socket")
    require(isinstance(raw, str), "invalid resident socket placement")
    socket = Path(raw)
    require(raw == str(socket) and _socket_at(socket, local, temp_root), "invalid resident socket placement")
    if socket != local:
        with _directory_fd(socket.parent) as fd:
            require(_resource_path(socket.parent, os.fstat(fd)) == marker.get("socket_directory"),
                    "resident socket directory changed")
    return socket


@contextmanager
def _owned_host(run_dir, *, runtime=None, display_reservation=None, evidence=None, sock=None, temp_root=None,
                doctor_fds=None, receiver_pin=None):
    """Run this run's private standpoint-host; yield a client pinned to its socket and process."""
    if temp_root is None:
        temp_root = _temporary_root()
    if sock is None and evidence is not None and display_reservation is not None:
        sock = _claimed_host_socket(run_dir, temp_root)
    if sock is None:
        with _private_socket_path(run_dir / HOST_SOCKET_RELATIVE, temp_root=temp_root) as sock, _owned_host(
                run_dir, runtime=runtime, display_reservation=display_reservation, evidence=evidence,
                sock=sock, temp_root=temp_root, doctor_fds=doctor_fds, receiver_pin=receiver_pin) as host:
            yield host
        return
    if runtime is None:
        from standpoint._native import Client
        binary = _host_binary()
    else:
        Client = runtime.module.Client
        runtime.host.check_current()
        binary = runtime.host.path

    work = run_dir / "host"
    write_dir = run_dir if doctor_fds is None else Path(f"/proc/self/fd/{doctor_fds[1]}")
    os.mkdir(write_dir / work.name, 0o700)
    if evidence is not None:
        evidence.update(work=_resource_path(work), socket_path=str(sock))
    # An assigned measurement run enrolls the host through its existing grants input.
    env = {**ENV, "TMPDIR": str(temp_root),
           **{key: os.environ[key] for key in ("STANDPOINT_MEAS_GRANTS",) if key in os.environ}}
    if runtime_dir := os.environ.get("XDG_RUNTIME_DIR"):
        env["XDG_RUNTIME_DIR"] = runtime_dir
    with (write_dir / "standpoint-host.log").open("xb") as log:
        command = [binary, "--socket", sock, "--work-dir", work, "--owner-pid", str(os.getpid())]
        stdin = subprocess.DEVNULL
        if display_reservation is not None:
            display, stdin = display_reservation
            command.extend(("--reserved-display", display))
        if doctor_fds is not None:
            runs_fd, run_fd = doctor_fds
            with _doctor_directory_errors():
                _require_same_directory(run_dir.parent, runs_fd)
                _require_same_directory(run_dir, run_fd)
        with ExitStack() as launch:
            if receiver_pin is not None:
                # A dedicated resident receives a single immutable operator pin.
                # No path in an ordinary host work directory can enable input.
                require(display_reservation is None, "conflicting receiver")
                fd = os.memfd_create("standpoint-receiver", os.MFD_CLOEXEC | os.MFD_ALLOW_SEALING)
                stdin = launch.enter_context(os.fdopen(fd, "w+b"))
                stdin.write(json_bytes(receiver_pin))
                stdin.seek(0)
                fcntl.fcntl(fd, fcntl.F_ADD_SEALS,
                            fcntl.F_SEAL_GROW | fcntl.F_SEAL_SHRINK | fcntl.F_SEAL_WRITE | fcntl.F_SEAL_SEAL)
            keep = (json.loads((run_dir / "custody.json").read_bytes()).get("keep")
                    if display_reservation is not None and evidence is not None else None)
            if keep:
                command.extend(("--keep", keep))
            proc = subprocess.Popen(command, env=env, stdin=stdin, stdout=log, stderr=subprocess.STDOUT,
                                    start_new_session=bool(keep))
    try:
        if evidence is not None:
            evidence["pid"] = proc.pid
            evidence["start_time"] = _process_start(proc.pid, include_zombie=True)
        deadline = time.monotonic() + TIMEOUT
        while True:
            if (status := proc.poll()) is not None:
                if (keep and status == REFUSED
                        and b"session_name_taken" in (write_dir / "standpoint-host.log").read_bytes()):
                    raise LaunchPrerequisiteError(
                        "session name taken", "session_name_taken", f"Another session is opening as {keep}. "
                        "Resume it later with standpoint_session_resume, or use another name.", code="REFUSED")
                require(False, f"standpoint-host exited {status}")
            # The host makes the socket 0600 after it listens.
            if os.path.lexists(sock) and stat.S_IMODE((st := sock.lstat()).st_mode) == 0o600:
                break
            require(time.monotonic() < deadline, "timed out waiting for standpoint-host")
            time.sleep(0.02)
        require(stat.S_ISSOCK(st.st_mode) and st.st_uid == os.getuid(), "foreign standpoint-host socket")
        start = _process_start(proc.pid)
        require(_process_identity(proc.pid, start), "standpoint-host process identity unavailable")
        if runtime is not None:
            runtime.host.check_running(proc.pid)
        client = Client(sock, peer=(st.st_dev, st.st_ino, proc.pid, start))
        incarnation = client.verify_peer()
        require(isinstance(incarnation, str) and incarnation and _process_start(proc.pid) == start,
                "standpoint-host incarnation or process identity unavailable")
        if runtime is not None:
            runtime.host.check_running(proc.pid)
        if evidence is not None:
            evidence.update(start_time=start, incarnation=incarnation, socket=_resource_path(sock, st))
        yield client, proc, incarnation
    finally:
        wait_started = time.monotonic_ns()
        detached = evidence is not None and evidence.pop("detached", False)
        if not detached and proc.poll() is None:
            proc.terminate()
            outcome = "exited"
            try:
                proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                outcome = "expired"
                proc.kill()
                proc.wait(timeout=3)
            if evidence is not None:
                evidence["exit_wait"] = {"elapsed_ns": time.monotonic_ns() - wait_started, "outcome": outcome}
        if evidence is not None and not detached:
            evidence["returncode"] = proc.returncode


def _program_group(group):
    return (isinstance(group, dict) and _process_identity(group.get("pid"), group.get("start_time"))
            and type(group.get("pgid")) is int and group["pgid"] == group["pid"])


def _visual_session(session, host, display, browser, *, program=None, seeds=None):
    metadata = _native_reply(session.metadata, "invalid native binding")
    require(isinstance(metadata, dict) and isinstance(metadata.get("host"), str) and metadata["host"]
            and host in (None, metadata["host"]) and metadata.get("session") == session.id
            and metadata.get("mode") == "owned" and _window_identity(metadata.get("binding")),
            "invalid native binding")
    _display_surface(metadata, display)
    if browser:
        require(isinstance(metadata.get("cdp"), dict), "invalid native fixture binding")
        return metadata

    require(program is not None, "missing native Program request")
    app, bus = metadata.get("app"), metadata.get("bus")
    screen = program["placement"].get("screen")
    require(host == metadata["host"] and metadata.get("instance") == session.id
            and program_screen(metadata.get("screen")) and screen in (None, metadata["screen"])
            and _process_identity(metadata.get("xvfb_pid"), metadata.get("xvfb_start"))
            and _program_group(app) and metadata["xvfb_pid"] not in (app["pid"], metadata["binding"]["pid"])
            and "title" in metadata and (metadata["title"] is None or isinstance(metadata["title"], str))
            and "output_path" not in metadata and "cdp" not in metadata, "invalid native Program binding")
    if program["launch"]["kind"] == "argv":
        require(_program_group(bus) and bus["pid"] not in (app["pid"], metadata["xvfb_pid"], metadata["binding"]["pid"])
                and isinstance(bus.get("address"), str)
                and re.fullmatch(r"unix:path=/[^,\x00]+,guid=[0-9a-f]{32}", bus["address"]), "invalid native Program bus")
    else:
        require("bus" not in metadata, "unexpected native Program bus")
    fields = {"exchange", "exchange_dev", "exchange_ino", "seeds"}
    if "seeds" in program:
        names = metadata.get("seeds")
        source = program["seeds"]
        require(fields <= metadata.keys() and isinstance(metadata["exchange"], str)
                and Path(metadata["exchange"]).is_absolute() and "\0" not in metadata["exchange"]
                and all(type(metadata[key]) is int and metadata[key] > 0 for key in ("exchange_dev", "exchange_ino"))
                and (metadata["exchange_dev"], metadata["exchange_ino"]) != (source["dev"], source["ino"])
                and isinstance(names, list) and names and all(program_seed_name(name) for name in names)
                and len(set(names)) == len(names) <= 64
                and program["launch"].get("open") in (*names, None)
                and (seeds is None or tuple(names) == tuple(seeds)), "invalid native Program exchange")
    else:
        require(not fields.intersection(metadata), "unexpected native Program exchange")
    return metadata


@contextmanager
def _host_exchange_fd(binding):
    with _directory_fd(Path(binding["exchange"])) as fd:
        info = os.fstat(fd)
        require((info.st_dev, info.st_ino) == (binding["exchange_dev"], binding["exchange_ino"]),
                "foreign native Program exchange")
        yield fd


# The native X11 interface reserves displays below 121 and uses u16 numbers.
_PRIVATE_DISPLAYS = range(121, 1 << 16)


class _PrivateDisplayExhausted(DisplayRangeExhausted):
    @property
    def next_action(self):
        return f"{self} Check the X11 and Standpoint owners before opening with a new request ID."


def _display_blockers():
    # This snapshot is diagnostic. The allocator's binds and X11 probes decide admission.
    with Path("/proc/net/unix").open(encoding="utf-8", errors="surrogateescape") as table:
        names = {fields[7] for line in table if len(fields := line.rstrip("\n").split(maxsplit=7)) == 8}
    counts = Counter()
    for number in _PRIVATE_DISPLAYS:
        lock, path = _display_paths(number)
        if os.fsdecode(_display_address(number)).replace("\0", "@", 1) in names:
            counts["Standpoint reservations"] += 1
        elif os.fspath(path) in names or f"@{path}" in names:
            counts["bound X11 sockets"] += 1
        elif os.path.lexists(lock):
            counts["X11 locks"] += 1
        elif os.path.lexists(path):
            counts["leftover X11 socket paths"] += 1
    return ", ".join(f"{kind} = {count}" for kind, count in sorted(counts.items()))


@contextmanager
def _reserve_display():
    first, end = _PRIVATE_DISPLAYS.start, _PRIVATE_DISPLAYS.stop
    configured = os.environ.get("STANDPOINT_DISPLAY_RANGE")
    preferred_first, preferred_end = first, end
    if configured is not None:
        match = re.fullmatch(r"0*([0-9]{1,5})-0*([0-9]{1,5})", configured)
        if match is None or not 1 <= int(match[1]) <= int(match[2]) < end:
            message = f"invalid STANDPOINT_DISPLAY_RANGE: expected FIRST-LAST with 1 <= FIRST <= LAST <= {end - 1}"
            raise LaunchPrerequisiteError(message, "invalid_display_range", message, stage="display_reservation")
        preferred_first = max(first, int(match[1]))
        preferred_end = max(first, int(match[2]) + 1)

    # A cookie and the resident handoff both name the reserved display before Xvfb starts.
    numbers = chain(range(preferred_end, end), range(first, preferred_first))
    if preferred_first < preferred_end:
        start = preferred_first + int.from_bytes(os.urandom(2), "big") % (preferred_end - preferred_first)
        numbers = chain(range(start, preferred_end), range(preferred_first, start), numbers)
    with ExitStack() as stack:
        try:
            seat = stack.enter_context(_reserve_display_candidates(numbers))
        except DisplayRangeExhausted as error:
            blockers = ""
            with suppress(OSError):
                blockers = _display_blockers()
            detail = f"Observed blockers by display ({blockers})." if blockers else "Check for reservations and X11 paths."
            raise _PrivateDisplayExhausted(
                f"Private display pool :{first} through :{end - 1} was exhausted. {detail}"
            ) from error
        yield seat


def _private_display(stack):
    name, _ = stack.enter_context(_reserve_display())
    return name


def _open_refused(exc, *, program=None):
    """Recognize refusals issued before creation or after verified rollback.

    >>> from types import SimpleNamespace
    >>> def refused(code):
    ...     return _open_refused(SimpleNamespace(rc=REFUSED, code=code))
    >>> [refused(code) for code in ("display_busy", "truncated_message", "deadline", "invalid_session")]
    [True, False, False, False]
    """
    code = getattr(exc, "code", None)
    if getattr(exc, "rc", None) != REFUSED or not isinstance(code, str):
        return False
    if code in {"display_busy", "invalid_display", "invalid_run", "invalid_arguments", "session_limit"}:
        return True
    if program is None:
        return code in {"display_occupied", "invalid_seed"}
    if code in {"cleanup_pending", "invalid_seed", "seed_mismatch", "exchange_busy"}:
        return True
    placement = program["placement"]["kind"]
    if placement == "new":
        return code in {"display_occupied", "invalid_screen", "launcher_exited",
                        "window_unproved", "geometry_unproved"}
    return placement == "join" and code in {"foreign_host", "not_program", "session_busy"}


def _open_diagnostic(exc):
    return {"code": getattr(exc, "code", None), "rc": getattr(exc, "rc", None),
            "detail": getattr(exc, "detail", str(exc))}


def _resize_window(session, width, height):
    """Chrome opens no window under 500 pixels, and keeps a narrower one that its display gives it."""
    opened = json.loads(session.metadata)
    subprocess.run(["xdotool", "windowsize", "--sync", str(opened["binding"]["xid"]), width, height],
                   env=VIEWER_ENV | {"DISPLAY": opened["display"], "XAUTHORITY": opened["xauthority"]},
                   check=True, capture_output=True, timeout=5)


def _attempt_open(receipt, open_session, *args, program=None):
    if screen := receipt.get("screen"):
        width, height, depth = screen.split("x")
        if "browser_family" in args[0] and int(width) < CHROME_MIN_WIDTH:
            require(shutil.which("xdotool", path=os.defpath), "a page this narrow requires xdotool")
            receipt["narrow"], screen = (width, height), f"{CHROME_MIN_WIDTH}x{height}x{depth}"
        args[0]["placement"]["screen"] = screen
    receipt["open_started"] = True
    try:
        return open_session(*args)
    except OPERATION_ERRORS as exc:
        receipt["open_attempt"] = {**_open_diagnostic(exc),
                                   "outcome": "refused" if _open_refused(exc, program=program) else "UNCERTAIN_OUTCOME"}
        raise


def _verified_stop(binding, session, reply, display):
    """Join verified close evidence to the session it removed. Keep the native reply as received."""
    require(isinstance(binding, dict) and binding.get("session") == session.id, "foreign close binding")
    if "cdp" in binding:
        _fixture_cleanup(binding, reply, display)
    elif "instance" in binding:
        _program_cleanup(binding, reply, display)
    else:
        _editor_cleanup(binding, reply, display)
    return {"native": reply, "session": session.id, "host": binding["host"],
            "binding": binding["binding"], "removed_verified": True}


def _retry_busy(fn, *args, seconds=1.5):
    """Repeat a call that the resident refused before running it, as while a viewer samples the session."""
    deadline = time.monotonic() + seconds
    while True:
        try:
            return fn(*args)
        except ValueError as error:
            if ("session_busy" not in (getattr(error, "code", None), getattr(error.__cause__, "code", None))
                    or time.monotonic() >= deadline):
                raise
            time.sleep(.02)


def _close_visual(binding, session, display, receipt, *, epoch=None):
    proof = receipt["stop"] = {"session": session.id}
    try:
        close = session.close if epoch is None else partial(session.close_owned, binding["host"], epoch)
        proof["native"] = _retry_busy(close, seconds=5)
    except ValueError as exc:
        proof["native"] = {"rc": getattr(exc, "rc", None), "code": getattr(exc, "code", None),
                           "detail": getattr(exc, "detail", str(exc))}
        raise
    proof["native"] = _native_reply(proof["native"], "native teardown unproved")
    receipt["stop"] = _verified_stop(binding, session, proof["native"], display)


def _program_persist(exchange, run_fd, exchange_fd):
    def persist(proposal):
        _require_same_exchange(exchange, run_fd, exchange_fd)
        _publish(exchange.parent / (proposal["proposal_id"] + ".json"), proposal, directory_fd=run_fd)
    return persist


def _execute_native(args, request, seed, receipt, cancel, custody_fd, runs_fd, export_fd,
                    pending, destination, export, paths):
    from standpoint._native import Client
    from standpoint.computer_use import EditorRecording, run_native_editor, run_native_target

    browser = request.profile.kind == "browser"
    checkbox = getattr(args, "borrowed_gtk", False)
    borrowed = browser or checkbox
    if borrowed:
        reg = _attached_registration(receipt, "browser" if browser else "ax",
                                     getattr(args, "browser_storage_key", None))
    else:
        display = os.environ.get("STANDPOINT_ACT_DISPLAY")
        require(display and re.fullmatch(r":[1-9][0-9]*", display), "explicit private editor display required")
    source = EditorRecording()
    source.measurement = None
    if "VP_MEAS_DIR" in os.environ or "VP_MEAS_PIN" in os.environ or "VP_MEAS_RUN" in os.environ:
        from standpoint import measurement

        try:
            source.measurement = measurement.NativeRun(os.environ, receipt, source, args.reset_stratum,
                                                       "Browser" if browser else "Program")
        except measurement.HOOK_ERRORS:
            receipt["measurement"] = {"status": "REFUSED", "reason": "invalid_assignment"}
    client = Client(Path(os.environ["STANDPOINT_ACT_SOCKET"]))
    run_id = receipt["run_id"]
    _require_same_directory(destination.parent, runs_fd)
    os.mkdir(run_id, mode=0o700, dir_fd=runs_fd)
    _publish(pending, {"run_id": run_id, "receipt": str(destination), "socket": os.environ["STANDPOINT_ACT_SOCKET"]},
             directory_fd=custody_fd)
    session = None
    binding = None
    opened = False
    attach_refused = False
    rc = FAILED
    run_fd = exchange_fd = None
    errors = {}
    receipt.update(steps=[], mode=source.mode, provenance="offline_fixture", transcript_sha256=source.sha,
                   provider_inference_ns=None, reset_stratum=args.reset_stratum, owned_objects_absent=None)
    try:
        cancel.check()
        run_fd = paths.enter_context(_directory_fd(request.exchange.parent))
        os.mkdir(request.exchange.name, mode=0o700, dir_fd=run_fd)
        exchange_fd = paths.enter_context(_exchange_fd(request.exchange, run_fd))
        seed_text = None if borrowed else seed.decode()
        opened = True
        if source.measurement is not None:
            open_start = time.monotonic_ns()
        session = client.attach(**reg) if borrowed else client.open_act(run_id, display, seed_text)
        if source.measurement is not None:
            ready = time.monotonic_ns()
            source.measurement.edges.append(measurement.Sample(ready, "span", "stage.ready", {"dur_ns": ready-open_start}))
        metadata = _native_reply(session.metadata, "invalid native binding")
        require(isinstance(metadata, dict) and isinstance(metadata.get("host"), str) and metadata["host"]
                and metadata.get("session") == session.id
                 and metadata.get("mode") == ("borrowed" if borrowed else "owned")
                and _window_identity(metadata.get("binding")), "invalid native binding")
        binding = metadata
        if borrowed:
            require(_browser_binding(binding["binding"], reg), "invalid native binding")
        else:
            _editor_surface(binding, display)
        receipt["session"] = binding
        if source.measurement is not None and binding.get("measurement") == "invalid_assignment":
            source.measurement = None
            receipt["measurement"] = {"status": "REFUSED", "reason": "invalid_assignment"}

        def persist(proposal):
            _require_same_exchange(request.exchange, run_fd, exchange_fd)
            path = request.exchange.parent / (proposal["proposal_id"] + ".json")
            _publish(path, proposal, directory_fd=run_fd)

        if borrowed:
            effect = run_native_target(session, client, args.task, receipt, source, cancel, persist,
                                       checkbox=checkbox)
        else:
            run_native_editor(session, client, args.task, seed, receipt, source, cancel, persist)
        rc = OK
    except UnsettledAction as exc:
        receipt.update(error=str(exc), reason=str(exc), input_unsettled=True)
    except (*OPERATION_ERRORS, KeyError, TypeError, RecursionError) as exc:
        receipt["error"] = str(exc)
        receipt["reason"] = getattr(exc, "code", str(exc))
        native_rc = getattr(exc, "rc", None)
        terminals = (step["reply"]["terminal"] for step in receipt["steps"] if "reply" in step)
        late = any(t["status"] == "settled" or t["dispatch_count"] == 1 for t in terminals)
        if opened and session is None and getattr(exc, "code", None) == "invalid_binding":
            # The binding can be lost when decoding a successful Open/Attach reply.
            rc = FAILED
        elif native_rc in (None, REFUSED):
            rc = FAILED if late or (native_rc is None and opened and session is None) else REFUSED
        else:
            rc = native_rc
        if opened and session is None and rc == REFUSED:
            if borrowed:
                attach_refused = True
            else:
                receipt["owned_objects_absent"] = True
    finally:
        if session is not None:
            if source.measurement is not None:
                cleanup_start = time.monotonic_ns()
            try:
                if borrowed:
                    reason = "browser detach unproved" if browser else "borrowed detach unproved"
                    stop = _native_reply(session.detach(), reason)
                    bound = receipt.get("session", {}).get("binding")
                    detached = stop.get("detached") if isinstance(stop, dict) else None
                    require(bound is not None and _browser_binding(detached, reg)
                            and json_bytes(detached) == json_bytes(bound), reason)
                    receipt["stop"] = stop
                else:
                    stop = _native_reply(session.close(), "editor teardown unproved")
                    _editor_cleanup(binding, stop, display)
                    receipt.update(stop=stop, owned_objects_absent=True)
            except (*OPERATION_ERRORS, KeyError, TypeError, RecursionError) as exc:
                receipt["cleanup_error"] = str(exc)
                rc = CLEANUP_FAILED
            if source.measurement is not None:
                stopped = time.monotonic_ns()
                source.measurement.edges.append(measurement.Sample(stopped, "span", "stage.cleanup", {"dur_ns": stopped-cleanup_start}))
        if rc == OK and not borrowed:
            from standpoint.outcome import editor_evidence

            try:
                effect = editor_evidence(receipt)
            except OPERATION_ERRORS as exc:
                receipt["error"] = str(exc)
                rc = FAILED
        try:
            _require_run_paths(request.exchange, runs_fd, run_fd, exchange_fd)
            _require_same_directory(pending.parent, custody_fd)
            if (rc != CLEANUP_FAILED and not receipt.get("input_unsettled")
                    and (not opened or receipt["owned_objects_absent"]
                         or (borrowed and (receipt.get("stop") or attach_refused)))):
                _release_custody(pending, custody_fd)
                released = True
            else:
                released = False
        except OPERATION_ERRORS as exc:
            receipt["cleanup_error"] = str(exc)
            rc = CLEANUP_FAILED
            released = False
        if rc != CLEANUP_FAILED:
            rc = SIGNAL_EXIT.get(cancel.signum, rc)
        if rc == OK and released:
            receipt["evidence"] = effect
        receipt.update(status={OK: "completed", FAILED: "unknown", REFUSED: "refused",
                               CLEANUP_FAILED: "cleanup_failed"}.get(rc, "cancelled"),
                       closed_ns=time.monotonic_ns())
        if source.measurement is not None:
            try:
                pin = source.measurement.finish(receipt)
                receipt["measurement"] = {"status": "CLOSED", "hook_sha256": pin}
            except measurement.HOOK_ERRORS as exc:
                receipt["measurement"] = {"status": "PARTIAL", "reason": "measurement_close_unproved"}
                errors["measurement"] = str(exc)
        outputs = _run_outputs(receipt, errors, destination, runs_fd, export, export_fd)
        if not released:
            print(f"{receipt.get('cleanup_error', receipt.get('error', 'removal unproved'))}; "
                  f"run retains custody at {pending}", file=sys.stderr)
    print(json.dumps({"run_id": run_id, "status": receipt["status"], "custody_released": released, **outputs}))
    return rc


# Keep the existing Program intake boundary for callers that wrap editor admission.
_execute_editor = _execute_native


class RunRetired(WireError):
    """The frozen CLI task runner has retired."""


def _execute():
    raise RunRetired("RUN_RETIRED")


def _run_attached(args, fixture, runs, pending, custody_fd, paths, intake, cancel, argv):
    from standpoint.outcome import fixture_identity

    runs_fd = paths.enter_context(_directory_fd(runs))
    run_id = f"sp-{uuid4().hex}"
    if args.workspace is not None:
        require(args.workspace.name == "exchange" and args.workspace.parent.parent == runs
                and args.workspace.resolve() == args.workspace,
                "foreign exchange; use a fresh RUN_ID/exchange under the private run directory")
        run_id = args.workspace.parent.name
    request = fixture.request(runs, run_id, workspace=args.workspace)
    args.task = request.task
    if args.workspace is not None:
        desktop_marker = pending.with_name(f"custody.{run_id}.json")
        _require_fresh(custody_fd, desktop_marker.name, f"prior Standpoint run retains custody; inspect {desktop_marker}")
    row = fixture.stimulus(args.task)
    destination = runs / f"{run_id}.receipt.json"
    conflict = "run ID already exists; choose a fresh exchange"
    _require_fresh(runs_fd, run_id, conflict)
    _require_fresh(runs_fd, destination.name, conflict)
    export = args.receipt_out.absolute() if args.receipt_out is not None else None
    export_fd = None
    if export is not None:
        export_fd = paths.enter_context(_directory_fd(export.parent))
        _require_fresh(export_fd, export.name, "receipt output already exists")
    files = fixture.fixture_files(args.task)
    fixture_lock = fixture_identity(fixture, args.task, files)
    browser = request.profile.kind == "browser"
    gtk = args.borrowed_gtk
    open_on_start = row.get("open_on_start")
    require(browser or (request.profile.kind == "program" and len(files) == 1
                        and (open_on_start is None or open_on_start in files)),
            "unsupported native editor intake")
    if browser:
        args.browser_storage_key = row.get("readback_storage_key")
    seed = None if browser or gtk else next(iter(files.values()))
    kind = "browser" if browser else "ax" if gtk else "editor"
    receipt = {"schema": f"standpoint.{kind}-run/v1", "run_id": run_id, "task": args.task,
               "fixture_lock": fixture_lock, "fixture_manifest": fixture_manifest(files),
               "argv": argv, "intake_ns": intake, "clock": "monotonic", **fixture.external_input}
    execute = _execute_editor if kind == "editor" else _execute_native
    return execute(args, request, seed, receipt, cancel, custody_fd,
                   runs_fd, export_fd, pending, destination, export, paths)


def _display_surface(binding, expected_display=None):
    display, auth = binding.get("display"), binding.get("xauthority")
    require(isinstance(display, str) and re.fullmatch(r":[1-9][0-9]*", display)
            and (expected_display is None or display == expected_display)
            and isinstance(auth, str) and "\0" not in auth and Path(auth).is_absolute(),
            "display teardown unproved")
    return display, auth


def _display_removed(display, auth):
    n = display[1:]
    require(all(not os.path.lexists(path) for path in
                (auth, f"/tmp/.X{n}-lock", f"/tmp/.X11-unix/X{n}")), "display teardown unproved")


def _editor_surface(binding, expected_display=None):
    require(isinstance(binding, dict) and _window_identity(binding.get("binding"))
            and _process_identity(binding.get("xvfb_pid"), binding.get("xvfb_start"))
            and binding["binding"]["pid"] != binding["xvfb_pid"], "editor teardown unproved")
    owned = {(binding["binding"]["pid"], binding["binding"]["start_time"]),
             (binding["xvfb_pid"], binding["xvfb_start"])}
    return (owned, *_display_surface(binding, expected_display))


def _editor_cleanup(binding, stop, expected_display=None):
    owned, display, auth = _editor_surface(binding, expected_display)
    children = stop.get("reaped") if isinstance(stop, dict) else None
    require(isinstance(children, list) and len(children) == len(owned) and stop.get("display_clean") is True
            and all(isinstance(row, dict) and _process_identity(row.get("pid"), row.get("start_time"))
                    for row in children)
            and {(row["pid"], row["start_time"]) for row in children} == owned
            and all(_process_start(pid) != birth for pid, birth in owned), "editor teardown unproved")
    _display_removed(display, auth)


def _fixture_cleanup(binding, stop, expected_display):
    """The fixture publishes no display-server identity: every reaped child and the window owner are gone."""
    display, auth = _display_surface(binding, expected_display)
    owner = (binding["binding"]["pid"], binding["binding"]["start_time"])
    children = stop.get("reaped") if isinstance(stop, dict) else None
    require(isinstance(children, list) and children and stop.get("display_clean") is True
            and all(isinstance(row, dict) and _process_identity(row.get("pid"), row.get("start_time"))
                    for row in children)
            and all(_process_start(pid) != birth
                    for pid, birth in [owner, *((row["pid"], row["start_time"]) for row in children)]),
            "fixture teardown unproved")
    _display_removed(display, auth)
    _secrets_removed(binding, stop, children)


def _secrets_removed(binding, stop, children):
    """The proxy of the keyring route is gone and its socket left, checked here and not only reported."""
    secrets = binding.get("secrets")
    if not (isinstance(secrets, dict) and secrets.get("secrets_grant") == "scoped_proxy"):
        return
    # A binding that says a route stood must say which proxy held it.
    proxy = secrets.get("proxy_identity")
    require(isinstance(proxy, dict) and _process_identity(proxy.get("pid"), proxy.get("start_time")),
            "secrets route proxy identity unproved")
    removal = stop.get("secrets")
    require(isinstance(removal, dict) and removal.get("proxy_lifecycle") == "reaped"
            and removal.get("socket_absent") is True and removal.get("removal_proved") is True,
            "secrets route removal unproved")
    recorded = removal.get("proxy")
    require(isinstance(recorded, dict) and (recorded.get("pid"), recorded.get("start_time")) == (
        proxy["pid"], proxy["start_time"]), "secrets route proxy replaced")
    # The route's proxy is a reaped child of the instance by identity, and is no longer running.
    require(any((row.get("pid"), row.get("start_time")) == (proxy["pid"], proxy["start_time"]) for row in children)
            and _process_start(proxy["pid"], include_zombie=True) != proxy["start_time"],
            "secrets route proxy removal unproved")
    root = binding.get("clone", {}).get("root")
    reason = "secrets route socket placement unproved"
    require(isinstance(root, str) and Path(root).is_absolute() and "\0" not in root
            and ".." not in Path(root).parts, reason)
    local = Path(root) / "bus"
    raw = secrets.get("socket_path", str(local))
    require(isinstance(raw, str) and "\0" not in raw and len(os.fsencode(raw)) <= 107, reason)
    socket = Path(raw)
    require(raw == str(socket) and _socket_at(socket, local), reason)
    require(not os.path.lexists(socket) and (socket == local or not os.path.lexists(socket.parent)),
            "secrets route socket removal unproved")


def _program_cleanup(binding, stop, expected_display):
    display, auth = _display_surface(binding, expected_display)
    reason = "Program teardown unproved"
    methods = ("graceful", "group_drain")

    def reaped(proof, expected):
        children = proof.get("reaped")
        require(proof.get("close_method") in methods and isinstance(children, list)
                and len(children) == len(expected) and all(isinstance(row, dict)
                    and _process_identity(row.get("pid"), row.get("start_time")) for row in children)
                and {(row["pid"], row["start_time"]) for row in children} == expected
                and all(_process_start(pid, include_zombie=True) != birth for pid, birth in expected), reason)

    require(isinstance(stop, dict) and isinstance(stop.get("server"), dict), reason)
    groups = [binding["app"]] + ([binding["bus"]] if "bus" in binding else [])
    reaped(stop, {(group["pid"], group["start_time"]) for group in groups})
    owner = binding["binding"]
    require(_process_start(owner["pid"], include_zombie=True) != owner["start_time"], reason)
    server, birth = stop["server"], (binding["xvfb_pid"], binding["xvfb_start"])
    if stop.get("outcome") == "retained":
        members = stop.get("members")
        require(stop.get("display_clean") is False and isinstance(members, list) and members
                and all(isinstance(path, str) and "\0" not in path and Path(path).is_absolute()
                        and ".." not in Path(path).parts and str(Path(path)) == path for path in members)
                and len(members) == len(set(members))
                and ("exchange" not in binding or str(Path(binding["exchange"]).parent) not in members)
                and _process_identity(server.get("pid"), server.get("start_time"))
                and (server["pid"], server["start_time"]) == birth and server.get("live") is True, reason)
    else:
        require(stop.get("outcome") == "closed" and stop.get("display_clean") is True
                and server.get("display_clean") is True and "members" not in stop, reason)
        reaped(server, {birth})
        _display_removed(display, auth)


def _resident_doctor(directory):
    from standpoint.control import provisioned_peer

    stage = "display"
    report = {"stages": {}, "start_ns": time.monotonic_ns()}
    session = None
    binding = None
    status = FAILED
    try:
        client, config = provisioned_peer(directory)
        seed = "Doctor started.\n"
        marker = "owned " + uuid4().hex + "\n"
        session = client.open(config["display"], seed)
        metadata = _native_reply(session.metadata, "foreign doctor binding")
        require(isinstance(metadata, dict) and metadata.get("host") == config["host"]
                and metadata.get("mode") == "owned" and metadata.get("display") == config["display"]
                and metadata.get("session") == session.id, "foreign doctor binding")
        _editor_surface(metadata, config["display"])
        report["binding"] = binding = metadata
        report["stages"][stage] = time.monotonic_ns()
        stage = "frame"
        frame = session.capture()
        try:
            meta = json.loads(frame.metadata)
            require(all(meta[k] == binding["binding"][k] for k in ("xid", "pid", "start_time"))
                    and meta["host"] == binding["host"] and meta["session"] == session.id
                    and frame.describe()["frame_sha256"] == meta["sha256"], "foreign doctor frame")
        finally:
            del frame
        report.update(frame=meta)
        report["stages"][stage] = time.monotonic_ns()
        stage = "input"
        path = Path(binding["output_path"])
        require(path.read_bytes() == seed.encode(), "foreign doctor seed")
        session.type_text(meta["frame_id"], marker)
        save = session.capture()
        try:
            save_id = json.loads(save.metadata)["frame_id"]
        finally:
            del save
        session.key(save_id, "ctrl+s")
        expected = (seed + marker).encode()
        deadline = time.monotonic() + 3
        while path.read_bytes() != expected and time.monotonic() < deadline:
            time.sleep(.02)
        require(path.read_bytes() == expected, "owned input effect missing")
        report["effect_sha256"] = digest(expected)
        report["stages"][stage] = time.monotonic_ns()
        stage = "refusal"
        try:
            session.type_text(save_id, "stale")
        except ValueError as exc:
            require(getattr(exc, "code", None) == "invalid_grant", "unexpected input refusal")
            report["refusal"] = exc.code
        else:
            raise WireError("consumed input grant accepted")
        require(path.read_bytes() == expected, "refused input changed document")
        report["stages"][stage] = time.monotonic_ns()
        status = OK
    except (*OPERATION_ERRORS, KeyError, TypeError, RecursionError) as exc:
        report.update(failed_stage=stage, error=str(exc))
    finally:
        if session is not None:
            try:
                raw = session.close()
                report["stop"] = raw if isinstance(raw, str) else None
                stop = report["stop"] = _native_reply(raw, "editor teardown unproved")
                require(binding is not None, "doctor binding unproved")
                _editor_cleanup(binding, stop, config["display"])
                report["cleanup"] = report.pop("stop")
                report["stages"]["cleanup"] = time.monotonic_ns()
            except (*OPERATION_ERRORS, KeyError, TypeError, RecursionError) as exc:
                report["cleanup_error"] = str(exc)
                status = CLEANUP_FAILED
    report.update(rc=status, end_ns=time.monotonic_ns())
    print(json.dumps(report))
    return status


@contextmanager
def _doctor_directory_errors():
    try:
        yield
    except _UnsafeDirectoryAncestor as exc:
        raise WireError(f"unsafe runs directory ancestor (mode={exc.error_detail['mode']}). {exc}") from exc
    except LaunchPrerequisiteError as exc:
        mode = exc.error_detail.get("mode")
        problem = "runs directory unavailable" if mode is None else f"unsafe runs directory (mode={mode})"
        raise WireError(f"{problem}. {exc.error_detail['next_action']}") from exc
    except OSError as exc:
        raise WireError("runs directory unavailable. Check directory access and ownership.") from exc
    except WireError as exc:
        raise WireError("runs directory changed. Provide an existing owner-only directory.") from exc


def _doctor_dependencies(runtime):
    try:
        if runtime is not None:
            runtime.host.check_current()
        host = _host_binary() if runtime is None else runtime.host.path
        report = json.loads(subprocess.check_output(
            [host, "--discover-dependencies"], env=ENV, timeout=5, stderr=subprocess.DEVNULL))
    except OPERATION_ERRORS:
        return {}
    return report if isinstance(report, dict) else {}


def _doctor(_args, root, runs):
    from standpoint.control import _host_calibration
    from standpoint.coordinator import _RunUnavailable, _probe_run

    check_pins.planner_output_schema(root)
    if (root / ".git").exists():
        scope, runtime = "source_checkout_smoke", None
        _, extension = check_native_runtime(root)
    else:
        scope = "installed_release"
        runtime = _admit_native_runtime(root, _host_binary())
        extension = runtime.extension
    prefix = "doctor-"
    # TemporaryDirectory appends eight characters. Check the socket route before allocating scratch.
    candidate = runs / f"{prefix}XXXXXXXX" / HOST_SOCKET_RELATIVE
    with ExitStack() as scratch_paths:
        doctor_fds = None
        if len(os.fsencode(candidate)) <= UNIX_SOCKET_PATH_LIMIT:
            with _doctor_directory_errors():
                runs_fd = scratch_paths.enter_context(_directory_fd(runs))
                # Keep allocation and cleanup attached to the checked directory even if it is renamed.
                scratch = scratch_paths.enter_context(
                    tempfile.TemporaryDirectory(prefix=prefix, dir=f"/proc/self/fd/{runs_fd}"))
                run = runs / Path(scratch).name
                run_fd = os.open(scratch, DIRECTORY_FLAGS)
                scratch_paths.callback(os.close, run_fd)
                _require_private_mode(run, os.fstat(run_fd))
                doctor_fds = (runs_fd, run_fd)
        else:
            run = Path(scratch_paths.enter_context(tempfile.TemporaryDirectory(prefix=prefix, dir=runs)))
        with _owned_host(run, runtime=runtime, doctor_fds=doctor_fds) as peer:
            probe = _probe_run(root, run, peer=peer) if runtime is not None else _RunUnavailable(
                "run_manifest_unavailable")
        plans = ({"available": False, "reason": probe.reason} if isinstance(probe, _RunUnavailable)
                 else {"available": True})
        dependencies = _doctor_dependencies(runtime)
    capabilities = {tool: shutil.which(tool, path=os.defpath) is not None
                    for tool in ("git", "tesseract", *VIEWER_TOOLS, "dbus-daemon")}
    try:
        _viewer_binary()
    except WireError:
        capabilities["standpoint-viewer"] = False
    else:
        capabilities["standpoint-viewer"] = True
    hints = {
        "git": "Install Ubuntu package git to work with a source checkout.",
        "Xvfb": "Install Ubuntu package xvfb for private X11 displays.",
        "dbus-daemon": "Install Ubuntu package dbus-daemon for private session buses.",
        "openbox": "Install Ubuntu package openbox for the managed private viewer.",
        "xdotool": "Install Ubuntu package xdotool for focus and placement in the managed viewer.",
        "xmessage": "Install Ubuntu package x11-utils for the managed private viewer's focus sentinel.",
        "standpoint-viewer": "Restore standpoint-viewer from the selected Standpoint release for live viewing.",
        "tesseract": OCR_PACKAGE_HINTS["ocr_binary_unavailable"],
        "tesseract-data": OCR_PACKAGE_HINTS["ocr_data_unavailable"],
        "chrome": "Use the google-chrome-stable package on Ubuntu for owned Browser sessions.",
    }
    ocr = dependencies.get("ocr")
    if isinstance(ocr, dict):
        if ocr.get("status") == "resolved":
            capabilities["tesseract-data"] = True
        elif ocr.get("reason") == "ocr_data_unavailable":
            capabilities["tesseract-data"] = False
        if "tesseract-data" in capabilities:
            capabilities["tesseract"] = True
        elif ocr.get("reason") == "ocr_binary_unavailable":
            capabilities["tesseract"] = False
    chrome = dependencies.get("chrome")
    if isinstance(chrome, dict) and chrome.get("status") in ("resolved", "unavailable"):
        capabilities["chrome"] = chrome["status"] == "resolved"
    print(json.dumps({"pins_checked": ["planner_output_schema", "native_extension", "resident_peer"],
                      **({"runs_notice": _args.runs_notice} if getattr(_args, "runs_notice", None) else {}),
                      "runtime": "available", "runtime_scope": scope, "extension": extension,
                      "capabilities": capabilities, "plans": plans,
                      "dependency_hints": {tool: hints[tool] for tool, present in capabilities.items() if not present},
                      "host_calibration": _host_calibration()}))
    return OK


def _resource_path(path, info=None):
    info = path.lstat() if info is None else info
    return {"path": str(path), "dev": info.st_dev, "ino": info.st_ino}


def _max_retained_runs():
    raw = os.environ.get("STANDPOINT_MAX_RETAINED_RUNS", "")
    if re.fullmatch(r"[0-9]+", raw):
        try:
            return int(raw)
        except ValueError:
            pass
    return DEFAULT_MAX_RETAINED_RUNS


def _retention_stamp(info):
    return info.st_dev, info.st_ino, info.st_mtime_ns, info.st_ctime_ns


def _abandoned_run(run, run_fd):
    """Prove that the server, the resident, the display and the socket of a run are gone. Return its server."""
    def read(name):
        with os.fdopen(os.open(name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=run_fd), "rb") as stream:
            return json.load(stream)

    try:
        marker = read("custody.json")
        server = marker["pid"], marker["pid_starttime"]
        require(_process_start(server[0]) != server[1], "run has its server")
        with suppress(FileNotFoundError), _exchange_fd(run / "host", run_fd) as host:
            fcntl.flock(host, fcntl.LOCK_EX | fcntl.LOCK_NB)  # A resident holds this lock while it lives.
        with suppress(FileNotFoundError):
            display = read("allocation.json")["session"]["effective_dependencies"]["xvfb"]
            require(_process_start(display["pid"]) != display["start_time"], "run has its display")
        require(marker["run_id"] == run.name and not os.path.lexists(marker["socket"]), "run has its socket")
    except (KeyError, TypeError) as error:
        raise WireError("run custody unproved") from error
    return server


def _closed_run_proof(run, run_fd):
    directory = os.fstat(run_fd)
    _require_private_mode(run, directory)
    with suppress(FileNotFoundError):
        marker = os.stat("custody.json", dir_fd=run_fd, follow_symlinks=False)
        _abandoned_run(run, run_fd)
        return _retention_stamp(directory), _retention_stamp(marker)
    receipt_name = "control-receipt.json"
    flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
    with os.fdopen(os.open(receipt_name, flags, dir_fd=run_fd), "rb") as stream:
        info = os.fstat(stream.fileno())
        require(stat.S_ISREG(info.st_mode) and info.st_uid == os.getuid() and info.st_nlink == 1,
                "run receipt is not a private regular file")
        receipt = json.load(stream)
        current = os.stat(receipt_name, dir_fd=run_fd, follow_symlinks=False)
        require(_retention_stamp(current) == _retention_stamp(info), "run receipt changed")
    require(isinstance(receipt, dict) and receipt.get("run_id") == run.name
            and receipt.get("status") == "closed" and receipt.get("owned_objects_absent") is True,
            "run closure unproved")
    require(receipt.get("input_uncertain") is not True, "run retains unresolved input")
    resources = receipt.get("resources")
    require(isinstance(resources, dict) and resources.get("run") == _resource_path(run, directory),
            "run receipt belongs to a different directory")
    _require_fresh(run_fd, "custody.json", "run retains custody")
    stamp = _retention_stamp(directory)
    require(_retention_stamp(os.fstat(run_fd)) == stamp, "run directory changed")
    return stamp, _retention_stamp(info)


def _rename_run_noreplace(runs_fd, source, destination):
    # Linux renameat2 with RENAME_NOREPLACE prevents overwriting a concurrently created entry.
    rename = getattr(ctypes.CDLL(None, use_errno=True), "renameat2", None)
    if rename is None:
        raise OSError("renameat2 unavailable")
    if rename(runs_fd, os.fsencode(source), runs_fd, os.fsencode(destination), 1) != 0:
        error = ctypes.get_errno()
        raise OSError(error, os.strerror(error), source)


def _prune_closed_runs(runs, runs_identity):
    if not shutil.rmtree.avoids_symlink_attacks:
        return
    _reclaim_transports(runs)  # The runs of a killed server prove that its transport is over.
    keep = _max_retained_runs()
    try:
        with _directory_fd(runs) as runs_fd:
            require(os.path.samestat(os.fstat(runs_fd), runs_identity), "run inventory changed")
            closed = []
            with os.scandir(runs_fd) as entries:
                for entry in entries:
                    if not entry.name.startswith("s"):
                        continue
                    run = runs / entry.name
                    try:
                        info = entry.stat(follow_symlinks=False)
                        _require_private_mode(run, info)
                        with _exchange_fd(run, runs_fd) as run_fd:
                            proof = _closed_run_proof(run, run_fd)
                            require(proof[0] == _retention_stamp(info), "run changed during inventory")
                    except (*OPERATION_ERRORS, RecursionError):
                        continue
                    closed.append((info.st_mtime_ns, entry.name, proof))

            closed.sort(reverse=True)
            for _, name, proof in reversed(closed[keep:]):
                run = runs / name
                try:
                    with _exchange_fd(run, runs_fd) as run_fd:
                        require(_closed_run_proof(run, run_fd) == proof, "run changed before pruning")
                        _require_same_directory(runs, runs_fd)
                        _require_same_exchange(run, runs_fd, run_fd)
                        # Isolate the name before recursive deletion and verify what actually moved.
                        staged = f".standpoint-prune-{uuid4().hex}"
                        _rename_run_noreplace(runs_fd, name, staged)
                        try:
                            _require_same_exchange(runs / staged, runs_fd, run_fd)
                            directory, receipt = _closed_run_proof(run, run_fd)
                            # Rename changes directory ctime, but not identity, mtime or receipt.
                            require(directory[:-1] == proof[0][:-1] and receipt == proof[1],
                                    "run changed during pruning")
                            shutil.rmtree(staged, dir_fd=runs_fd)
                        except (*OPERATION_ERRORS, RecursionError):
                            _rename_run_noreplace(runs_fd, staged, name)
                except (*OPERATION_ERRORS, RecursionError):
                    continue
    except OPERATION_ERRORS:
        # Retention is opportunistic and cannot change an already successful close.
        return


_TRANSPORT_STAGE = ".standpoint-reclaim-"


class _RetainTransport(ValueError):
    pass


def _transport_domain():
    boot = Path("/proc/sys/kernel/random/boot_id").read_text(encoding="ascii").strip()
    require(re.fullmatch(r"[a-f0-9-]{36}", boot) is not None
            and os.readlink("/proc/self") == str(os.getpid()), "transport owner domain unproved")
    namespace = os.stat("/proc/self/ns/pid")
    return {"boot_id": boot, "pid_namespace": [namespace.st_dev, namespace.st_ino]}


def _record_transport_owner(directory, identity):
    try:
        with _directory_fd(directory) as fd:
            require(os.path.samestat(identity, os.fstat(fd)), "transport directory changed")
            lifetime = _transport_domain() | {"pid": os.getpid(),
                                              "start_time": _process_start(os.getpid(), include_zombie=True)}
            journal = os.stat(_TRANSPORT_DATABASE, dir_fd=fd, follow_symlinks=False)
            _publish(directory / _TRANSPORT_OWNER, {
                "version": 1, "directory": _resource_path(directory, identity),
                "journal": [journal.st_dev, journal.st_ino], "owner": lifetime,
            }, directory_fd=fd)
    except OPERATION_ERRORS:
        # An unrecorded owner can serve normally. Its state cannot be reclaimed.
        return


def _record_transport_shutdown(directory, identity):
    try:
        with _directory_fd(directory) as fd:
            require(os.path.samestat(identity, os.fstat(fd)), "transport directory changed")
            _publish(directory / _TRANSPORT_SHUTDOWN, {"status": "closing"}, directory_fd=fd)
    except OPERATION_ERRORS:
        return


def _transport_file(fd, name):
    info = os.stat(name, dir_fd=fd, follow_symlinks=False)
    if not (stat.S_ISREG(info.st_mode) and info.st_uid == os.getuid() and info.st_nlink == 1
            and stat.S_IMODE(info.st_mode) == 0o600):
        raise _RetainTransport("unsafe_transport_contents")
    return (*_retention_stamp(info), info.st_size)


def _transport_files(fd):
    names = os.listdir(fd)
    if any(name not in _TRANSPORT_DB_FILES and name not in {_TRANSPORT_OWNER, _TRANSPORT_SHUTDOWN}
           and not _EVIDENCE_NAME.fullmatch(name) for name in names):
        raise _RetainTransport("unsafe_transport_contents")
    return {name: _transport_file(fd, name) for name in names}


def _transport_owner_proof(directory, fd):
    try:
        stamp = _transport_file(fd, _TRANSPORT_OWNER)
        flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
        with os.fdopen(os.open(_TRANSPORT_OWNER, flags, dir_fd=fd), "rb") as stream:
            info = os.fstat(stream.fileno())
            require((*_retention_stamp(info), info.st_size) == stamp and 0 < info.st_size <= 4096,
                    "transport owner record changed")
            receipt = json.loads(stream.read(4097))
        require(_transport_file(fd, _TRANSPORT_OWNER) == stamp and isinstance(receipt, dict)
                and receipt.get("version") == 1 and isinstance(receipt.get("owner"), dict),
                "invalid transport owner record")
    except (*OPERATION_ERRORS, RecursionError) as error:
        raise _RetainTransport("owner_unproved") from error
    if receipt.get("directory") != _resource_path(directory, os.fstat(fd)):
        raise _RetainTransport("directory_changed")
    return receipt, stamp


def _check_transport_owner(owner, *, local):
    try:
        pid, birth = owner.get("pid"), owner.get("start_time")
        require(positive(pid) and positive(birth)
                and all(owner.get(key) == value for key, value in _transport_domain().items()),
                "transport owner domain changed")
        live = _process_start(pid, include_zombie=True) == birth
    except OPERATION_ERRORS as error:
        raise _RetainTransport("owner_unproved") from error
    if local and (not live or pid != os.getpid()):
        raise _RetainTransport("owner_unproved")
    if not local and live:
        raise _RetainTransport("owner_live")


def _transport_journal_reason(fd, receipt, files, **over):
    journal = files.get(_TRANSPORT_DATABASE)
    if journal is None or list(journal[:2]) != receipt.get("journal"):
        raise _RetainTransport("journal_unproved")
    # Pin existing SQLite files before SQLite opens them. Only shared-memory
    # bookkeeping may change during the read.
    wal = _TRANSPORT_DATABASE + "-wal"
    shm = _TRANSPORT_DATABASE + "-shm"
    try:
        with ExitStack() as pins:
            for name in _TRANSPORT_DB_FILES & files.keys():
                pin = os.open(name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=fd)
                pins.callback(os.close, pin)
            reason = _TransportJournal.retention(fd, wal_present=wal in files, **over)
    except sqlite3.Error as error:
        code = getattr(error, "sqlite_errorcode", 0) & 255
        raise _RetainTransport("evidence_in_use" if code in {sqlite3.SQLITE_BUSY, sqlite3.SQLITE_LOCKED}
                               else "journal_unproved") from error
    except (AttributeError, KeyError, TypeError, RecursionError, ValueError) as error:
        raise _RetainTransport("journal_unproved") from error
    current = _transport_files(fd)
    if any(current.get(name) != files.get(name) for name in (current.keys() | files.keys()) - {shm}):
        raise _RetainTransport("directory_changed")
    return reason, current


def _lease_transport_files(fd, files, stack):
    # Kernel write leases also detect SQLite handles, raw file opens and mmaps
    # held by readers outside Standpoint. A new opener requests a lease break.
    leased = {}
    for name, stamp in files.items():
        file_fd = os.open(name, os.O_RDWR | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=fd)
        stack.callback(os.close, file_fd)
        info = os.fstat(file_fd)
        if (*_retention_stamp(info), info.st_size) != stamp:
            raise _RetainTransport("directory_changed")
        try:
            # Use an ignored default signal while installing the lease, then clear the signal owner.
            fcntl.fcntl(file_fd, fcntl.F_SETSIG, signal.SIGURG)
            fcntl.fcntl(file_fd, fcntl.F_SETLEASE, fcntl.F_WRLCK)
            fcntl.fcntl(file_fd, fcntl.F_SETOWN, 0)
        except BlockingIOError as error:
            raise _RetainTransport("evidence_in_use") from error
        except (AttributeError, OSError) as error:
            raise _RetainTransport("reclamation_unavailable") from error
        leased[name] = file_fd
    return leased


def _remove_transport(directory, parent_fd, fd, files, owner, *, local):
    parent = directory.parent
    staged = directory.name.startswith(_TRANSPORT_STAGE)
    target = directory if staged else parent / (_TRANSPORT_STAGE + directory.name)
    _require_same_directory(parent, parent_fd)
    _require_same_exchange(directory, parent_fd, fd)
    with ExitStack() as leases:
        leased = _lease_transport_files(fd, files, leases)
        if not staged:
            _rename_run_noreplace(parent_fd, directory.name, target.name)
        removing = False
        try:
            _require_same_directory(parent, parent_fd)
            _require_same_exchange(target, parent_fd, fd)
            if _transport_files(fd) != files:
                raise _RetainTransport("directory_changed")
            _check_transport_owner(owner, local=local)
            if any(fcntl.fcntl(file_fd, fcntl.F_GETLEASE) != fcntl.F_WRLCK for file_fd in leased.values()):
                raise _RetainTransport("evidence_in_use")
            # Keep the owner record and the journal until the last unlinks so
            # an interrupted sweep can recheck the same directory on retry.
            for name in sorted(files, key=lambda name: (name == _TRANSPORT_OWNER, name == _TRANSPORT_DATABASE)):
                _require_same_exchange(target, parent_fd, fd)
                if _transport_file(fd, name) != files[name]:
                    raise _RetainTransport("directory_changed")
                if fcntl.fcntl(leased[name], fcntl.F_GETLEASE) != fcntl.F_WRLCK:
                    raise _RetainTransport("evidence_in_use")
                os.unlink(name, dir_fd=fd)
                removing = True
            _require_same_exchange(target, parent_fd, fd)
            os.rmdir(target.name, dir_fd=parent_fd)
            os.fsync(parent_fd)
        except (*OPERATION_ERRORS, RecursionError):
            if not staged and not removing:
                try:
                    _rename_run_noreplace(parent_fd, target.name, directory.name)
                except OSError:
                    # Preserve both entries if the original name has been occupied.
                    pass
            raise


def _abandoned_runs(runs, owner):
    """How many sessions of a server that was killed are over."""
    count = 0
    for run in runs.glob("s*"):
        with suppress(*OPERATION_ERRORS, RecursionError), _directory_fd(run) as fd:
            count += _abandoned_run(run, fd) == (owner["pid"], owner["start_time"])
    return count


def _try_reclaim_transport(directory, parent_fd, *, owner=None):
    if directory.name.startswith(_TRANSPORT_STAGE):
        original = directory.with_name(directory.name.removeprefix(_TRANSPORT_STAGE))
    else:
        original = directory
    try:
        with _exchange_fd(directory, parent_fd) as fd:
            info = os.fstat(fd)
            _require_private_mode(directory, info)
            _require_same_exchange(directory, parent_fd, fd)
            if owner is not None and not os.path.samestat(owner, info):
                return "directory_changed"
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            receipt, stamp = _transport_owner_proof(original, fd)
            _check_transport_owner(receipt["owner"], local=owner is not None)
            files = _transport_files(fd)
            if files.get(_TRANSPORT_OWNER) != stamp:
                return "directory_changed"
            over = 0 if owner is not None else _abandoned_runs(directory.parent, receipt["owner"])
            if owner is None and _TRANSPORT_SHUTDOWN in files and not over:
                return "teardown_unproved"
            reason, files = _transport_journal_reason(fd, receipt, files, **({"over": over} if over else {}))
            if owner is not None and reason in {None, "input_uncertain"} and _TRANSPORT_SHUTDOWN in files:
                _require_same_directory(directory.parent, parent_fd)
                _require_same_exchange(directory, parent_fd, fd)
                os.unlink(_TRANSPORT_SHUTDOWN, dir_fd=fd)
                os.fsync(fd)
                del files[_TRANSPORT_SHUTDOWN]
            if reason is None:
                _remove_transport(directory, parent_fd, fd, files, receipt["owner"], local=owner is not None)
            return reason
    except _RetainTransport as error:
        return str(error)
    except BlockingIOError:
        return "evidence_in_use"
    except (FileNotFoundError, NotADirectoryError, WireError):
        return "directory_changed"
    except OSError as error:
        return "directory_changed" if error.errno in {errno.ELOOP, errno.EEXIST} else "reclamation_unavailable"


def _reclaim_transport(directory, *, owner):
    with _directory_fd(directory.parent) as fd:
        return _try_reclaim_transport(directory, fd, owner=owner)


def _reclaim_transports(runs):
    retained = {}
    try:
        with _directory_fd(runs) as fd:
            for name in sorted(os.listdir(fd)):
                if _TRANSPORT_NAME.fullmatch(name.removeprefix(_TRANSPORT_STAGE)):
                    if reason := _try_reclaim_transport(runs / name, fd):
                        retained[name] = reason
    except OPERATION_ERRORS:
        retained["inventory"] = "reclamation_unavailable"
    return retained


class _DynamicAllocation:
    """One coordinator actor's private resident, display and application custody."""

    keep = None
    close_epoch = None
    reattached = False
    detached = False

    def __init__(self, runs, launch, *, selected_release=None, show_viewer=False, desktop=False, board=None, screen=None):
        self.runs, self.launch = runs, launch
        self.selected_release = selected_release
        self.show_viewer, self.viewer = show_viewer, None
        self.desktop, self.window_line = desktop, None
        self.board = board if desktop else None
        suffix = b64encode(uuid4().bytes, altchars=b"-_").decode("ascii").rstrip("=")
        self.run_id = f"s{suffix}"
        self.run = runs / self.run_id
        self.pending = self.run / "custody.json"
        self.paths, self.host = ExitStack(), ExitStack()
        self.resources = {}
        self.socket_directories = {}
        self.temp_root = None
        self.receipt = {"run_id": self.run_id, "resources": self.resources} | ({"screen": screen} if screen else {})
        self.session = self.binding = None
        self.custody = self.removed = self.disposed = False
        self.close_recorded = False
        self.cleanup_attempts = 0

    @classmethod
    def acquire(cls, name, check=None):
        from standpoint.program import ProgramDocument, ProgramReadback

        row = next(_live_sessions(kept=True, name=name), None)
        if row is None:
            raise LaunchPrerequisiteError("no such kept session", "unknown_session", "inspect_session")
        if check is not None:
            check(row.opened["session"].get("environment", {}))
        # A viewer can keep acquisition busy. Refuse an observed human turn before competing with it.
        if row.public["holder_pid"] is None and not row.status.get("ended"):
            _kept_epoch(row.status, closing=False)
        kind = row.public["kind"]
        allocation = cls(row.run.parent, {"kind": kind})
        allocation.keep, allocation.reattached = name, True
        allocation.run, allocation.run_id = row.run, row.run.name
        allocation.pending = row.run / "custody.json"
        allocation.receipt, allocation.resources = row.opened, row.opened["resources"]
        allocation.session, allocation.binding = row.session, row.binding
        allocation.incarnation = row.binding["host"]
        allocation.display = row.binding["display"]
        allocation.display_endpoint = f"display:{allocation.display[1:]}"
        allocation.socket = Path(row.socket)
        with ExitStack() as stack:
            allocation.runs_fd = stack.enter_context(_directory_fd(allocation.runs))
            allocation.runs_identity = os.fstat(allocation.runs_fd)
            allocation.run_fd = stack.enter_context(_directory_fd(row.run))
            require(_resource_path(row.run, os.fstat(allocation.run_fd)) == allocation.resources["run"]
                    and row.opened["run_id"] == row.run.name, "foreign run")
            allocation.marker = _resource_path(allocation.pending)
            allocation._check_paths()
            if directory := allocation.resources.get("host_socket_directory"):
                path = allocation.socket.parent
                fd = stack.enter_context(_directory_fd(path))
                require(_resource_path(path, os.fstat(fd)) == directory, "foreign socket directory")
                allocation.socket_directories[path] = fd
            execute = partial(_execute_edit, row.client, row.run.name)
            if kind == "program":
                doc = row.opened.get("document")
                document = (ProgramDocument(Path(doc["path"]), doc["title"], tuple(doc["parent_identity"]))
                            if doc else None)
                readback = ProgramReadback(allocation, row.session) if "bus" in row.binding else None
                allocation.program_document, allocation.program_readback = document, readback
                allocation.execute_decision = partial(execute, document=document, readback=readback)
            else:
                allocation.execute_raster = execute
            reply = _retry_busy(allocation.kept_call, "acquire")
            if reply.get("busy"):
                pid = reply["holder_pid"]
                raise LaunchPrerequisiteError(f"{name} held by process {pid}", "session_busy",
                                              f"Process {pid} holds {name}. Wait for it to disconnect.", holder_pid=pid)
            require(reply["holder_pid"] == os.getpid(), "kept session claim failed")
            allocation.custody = True
            allocation.paths = stack.pop_all()
        return allocation

    def kept_call(self, action):
        return _kept_call(self.resources["host"], self.binding, action)

    def disconnect(self):
        """Only the connection's file descriptors go away. The resident still owns the display."""
        self.disposed = self.detached = True
        host = self.resources["host"]
        host["detached"] = True
        closed = self.run / "host/closed"
        try:
            if isinstance(self.viewer, _SessionViewer):
                self.viewer.seat.supervisor.stdin.close()
                self.viewer.reservation.close()
            self.host.close()
            if not closed.exists():
                try:
                    self.kept_call("release")
                except (OSError, ValueError):
                    if not closed.exists() and _process_start(host["pid"]) == host["start_time"]:
                        raise
        finally:
            self.paths.close()

    def ended(self):
        """Only native shutdown can issue this proof after the last window goes away."""
        try:
            return (self.keep and self.custody and not self.pending.exists()
                    and (self.run / "host/closed").read_text() == self.incarnation)
        except OSError:
            return False

    def argv(self):
        from standpoint.coordinator import LaunchUnavailable

        kind = self.launch["kind"]
        if kind == "program":
            executable, *arguments = self.launch["argv"]
        elif kind == "browser" and self.launch["profile"]["mode"] == "fresh":
            executable = self.launch["executable"]
            if Path(executable).name not in {"google-chrome", "google-chrome-stable", "chromium", "chromium-browser"}:
                raise LaunchUnavailable("UNSUPPORTED_CAPABILITY")
            url = self.launch["url"]
            try:
                parsed = urlsplit(url)
            except ValueError:
                raise LaunchUnavailable("LAUNCH_FAILED") from None
            if not (url == "about:blank" or parsed.scheme == "data" or
                    (parsed.scheme in {"http", "https"} and parsed.hostname)):
                raise LaunchUnavailable("UNSUPPORTED_CAPABILITY")
            # Native Program sets the cwd, HOME and all XDG roots to this instance's staging.
            arguments = ["--user-data-dir=profile", "--no-first-run", "--no-default-browser-check",
                         "--disable-crashpad-for-testing", "--ozone-platform=x11",
                         "--window-position=0,0", "--window-size=1200,820", "--", url]
        else:
            raise LaunchUnavailable("UNSUPPORTED_CAPABILITY")
        installed = shutil.which(executable, path=os.defpath)
        if not installed:
            raise LaunchUnavailable("LAUNCH_NOT_FOUND")
        # Preserve argv[0]'s basename for programs whose wrappers use it to choose a mode.
        return [installed, *arguments]

    def _claim(self):
        if self.keep:
            existing = next(_live_sessions(kept=True, name=self.keep), None)
            if existing is not None:
                owner = existing.public["holder_pid"]
                action = (f"Process {owner} holds {self.keep}." if owner else
                          f"Resume {self.keep} with standpoint_session_resume.")
                raise LaunchPrerequisiteError("session name taken", "session_name_taken", action, code="REFUSED")
            with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as name:
                try:
                    name.bind(f"\0standpoint-keep-{os.getuid()}-{self.keep}")
                except OSError as error:
                    raise LaunchPrerequisiteError("session name taken", "session_name_taken",
                                                  f"Another program holds the name {self.keep}. Use another name.",
                                                  code="REFUSED") from error
        if self.temp_root is None:
            self.temp_root = _temporary_root()
        self.runs_fd = self.paths.enter_context(_directory_fd(self.runs))
        self.socket = self._claim_socket(self.run / HOST_SOCKET_RELATIVE, "host_socket_directory")
        os.mkdir(self.run_id, mode=0o700, dir_fd=self.runs_fd)
        self.run_fd = self.paths.enter_context(_directory_fd(self.run))
        _require_same_directory(self.runs, self.runs_fd)
        self.runs_identity = os.fstat(self.runs_fd)
        self.resources["run"] = _resource_path(self.run, os.fstat(self.run_fd))
        marker = {"run_id": self.run_id, "receipt": str(self.run / "control-receipt.json"),
                  "socket": str(self.socket)}
        if self.keep:
            marker["keep"] = self.keep
            self.receipt.update(name=self.keep, kind=self.launch["kind"],
                                since=time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()))
        if "host_socket_directory" in self.resources:
            marker["socket_directory"] = self.resources["host_socket_directory"]
        _publish_custody(self.pending, self.run_fd, marker)
        self.custody = True
        self.marker = _resource_path(self.pending, os.stat(self.pending.name, dir_fd=self.run_fd,
                                                          follow_symlinks=False))

    def _claim_socket(self, path, key):
        def retain(directory, fd):
            pinned = os.dup(fd)
            self.paths.callback(os.close, pinned)
            self.socket_directories[directory] = pinned
            self.resources[key] = _resource_path(directory, os.fstat(pinned))

        return self.host.enter_context(_private_socket_path(path, retain_directory=retain, temp_root=self.temp_root,
                                                           owner=self))

    def _close_host(self):
        if self.reattached and not self.removed:
            host = self.resources["host"]
            _stop_pid(host["pid"], host["start_time"])
            require((self.run / "host/closed").read_text() == self.incarnation, "resident exit unproved")
            host["shutdown_verified"] = True
        self.host.close()
        # ExitStack consumes a failed removal callback. The pinned fd lets a later close retry.
        for directory, fd in self.socket_directories.items():
            if os.path.lexists(directory):
                _require_same_directory(directory, fd)
                directory.rmdir()

    def _check_paths(self):
        _require_same_directory(self.runs, self.runs_fd)
        _require_same_directory(self.run, self.run_fd)
        marker = os.stat(self.pending.name, dir_fd=self.run_fd, follow_symlinks=False)
        require(_resource_path(self.pending, marker) == self.marker, "instance custody marker changed")

    def _check_reservation(self, reservation):
        require(reservation.fileno() >= 0 and reservation.getsockname() == _display_address(self.display[1:]),
                "private display reservation lost")
        info, recorded = os.fstat(reservation.fileno()), self.resources["reservation"]
        require((info.st_dev, info.st_ino) == (recorded["dev"], recorded["ino"]),
                "private display reservation changed")

    def _surface_resources(self, binding):
        work = self.run / "host"
        require(_resource_path(work) == self.resources["host"]["work"], "host work directory changed")
        auth = Path(binding["xauthority"])
        address = binding["bus"]["address"].split(",guid=", 1)[0].removeprefix("unix:path=")
        bus = Path(os.fsdecode(unquote_to_bytes(address)))
        home = Path(binding["bus"].get("home", bus.parent))
        require(auth.name == "Xauthority" and auth.parent.parent == work
                and home.parent == work and auth.parent != home and bus.name == "bus"
                and _socket_at(bus, home / "bus", self.temp_root),
                "native resources outside the instance")
        directories = [(auth.parent, "display_home"), (home, "home")]
        if bus.parent != home:
            directories.append((bus.parent, "bus_directory"))
        for path, key in directories:
            with _directory_fd(path) as fd:
                self.resources[key] = _resource_path(path, os.fstat(fd))
        lock, socket_path = _display_paths(self.display[1:])
        for path, key, kind in ((auth, "xauthority", stat.S_ISREG), (bus, "bus_socket", stat.S_ISSOCK),
                                (socket_path, "display_socket", stat.S_ISSOCK), (lock, "display_lock", stat.S_ISREG)):
            if key == "display_lock" and not os.path.lexists(path):
                continue
            info = path.lstat()
            require(info.st_uid == os.getuid() and kind(info.st_mode), f"invalid owned {key}")
            self.resources[key] = _resource_path(path, info)

    def _record(self, filename, **fields):
        if self.keep and filename == "allocation.json" and (doc := getattr(self, "program_document", None)):
            fields["document"] = dict(path=str(doc.path), title=doc.title, parent_identity=doc.parent_identity)
        if self.board and filename == "allocation.json":
            fields["board"] = self.board
        return _publish_output(self.run / filename, {**self.receipt, **fields}, self.run_fd,
                               self.receipt, "receipt_output_error")

    def start_viewer(self):
        if self.reattached:
            earlier = _EarlierWindow(self.run, self.binding["session"])
            shown = earlier.receipt.get("status") == "desktop"
            if earlier.window and (shown or not self.desktop):  # A private one shows a person nothing.
                self.viewer, self.window_line = earlier, _window_line(self.binding["session"]) if shown else None
                return
        elif narrow := self.receipt.get("narrow"):  # The session is recorded by now, so a failure closes it.
            _resize_window(self.session, *narrow)
        if not self.show_viewer and not self.desktop:
            return
        self.viewer = _DesktopWindow() if self.desktop else _SessionViewer()
        receipt = {"backend": "x11", "native_wayland": "wayland_unsupported"}
        try:
            receipt.update(self.viewer.start(self))
        except Exception as error:  # The session goes on without its viewer, whatever went wrong.
            reason = str(error) or type(error).__name__ if self.desktop else "viewer_startup_unproved"
            receipt.update(status="unavailable", reason=getattr(error, "code", None) or reason)
            try:
                self._close_viewer()
            except OPERATION_ERRORS:
                self.receipt["viewer_removed"] = False
        if self.desktop:
            self.window_line = _window_line(self.binding["session"], receipt.get("reason"))
        self.resources["viewer"] = receipt
        if self.reattached:
            (self.run / "viewer.json").unlink(missing_ok=True)
        _publish_output(self.run / "viewer.json", receipt, self.run_fd, self.receipt, "viewer_output_error")

    @property
    def window(self):
        return getattr(self.viewer, "window", None)

    def _close_viewer(self, *, dispose=False):
        if self.viewer is None:
            return
        try:
            self.viewer.close(dispose=dispose)
        except OPERATION_ERRORS:
            self.receipt["viewer_removed"] = False
            raise
        self.viewer = None
        self.receipt["viewer_removed"] = True

    def verify_human_return(self, status):
        """Prove the returning receiver and release the frame credit before the agent observes."""
        self._check_paths()
        frame = _retry_busy(self.session.capture)
        failed, cancel_detail = False, None
        try:
            meta = _native_reply(frame.metadata, "invalid returning frame")
            require(_window_identity(meta) and all(meta[k] == status[k]
                    for k in ("host", "session", "control_epoch")), "invalid returning receiver")
            binding = self.binding["binding"]
            if "instance" in self.binding:
                _retry_busy(program_window, self.session, binding, meta, status)
            else:
                require(all(meta[k] == binding[k] for k in ("xid", "pid", "start_time")),
                        "foreign returning receiver")
        except BaseException:
            failed = True
            raise
        finally:
            current, frame = frame, None
            try:
                cancel_native_frame(self.session, current)
            except Exception as error:
                if not failed:
                    cancel_detail = str(error) or "returning frame cancellation failed"
            finally:
                current = None
        if cancel_detail is not None:
            raise WireError(cancel_detail)

    def rejoin_proposal(self, body):
        from standpoint._native import Client

        host = self.resources["host"]
        socket = host["socket"]
        require((body["run"], body["host"], body["session"]) ==
                (self.run_id, host["incarnation"], self.session.id), "foreign native recovery")
        self._check_paths()
        client = Client(socket["path"], peer=(socket["dev"], socket["ino"], host["pid"], host["start_time"]))
        require(client.verify_peer() == body["host"], "foreign native recovery peer")
        return _native_reply(client.proposal(json_bytes(body).decode(), True), "native recovery unproved")

    def open(self):
        browser = self.launch["kind"] == "browser"
        if browser:
            self.open_stage = "allocation"
            self._claim()
            self.open_stage = "browser_identity"
        argv = self.argv()
        runtime = admit_native_runtime(ROOT, _host_binary(), selected_release=self.selected_release)
        if browser:
            self.open_stage = "display_reservation"
        else:
            self._claim()
        self.display, reservation = self.paths.enter_context(_reserve_display())
        self.display_endpoint = f"display:{self.display[1:]}"
        info = os.fstat(reservation.fileno())
        self.resources["reservation"] = {"display": self.display, "dev": info.st_dev, "ino": info.st_ino}
        self._record("reservation.json", status="starting")
        self._check_paths()
        if browser:
            self.open_stage = "resident_start"
        self.resources["host"] = host = {}
        client, _, self.incarnation = self.host.enter_context(
            _owned_host(self.run, runtime=runtime, display_reservation=(self.display, reservation),
                        evidence=host, sock=self.socket, temp_root=self.temp_root))
        self._record("resident.json", status="starting")
        self._check_paths()
        self._check_reservation(reservation)
        program = {"run": self.run_id, "placement": {"kind": "new", "display": self.display,
                                                      "screen": "1280x900x24"},
                   "launch": {"kind": "argv", "argv": argv}}
        if browser:
            from standpoint.coordinator import surroundings

            self.open_stage = "browser_launch"
            program["environment"] = surroundings(self.launch)
        self.session = _attempt_open(self.receipt, client.open_program, program, program=program)
        if browser:
            self.open_stage = "browser_binding"
        binding = _visual_session(self.session, self.incarnation, self.display, False, program=program)
        self.receipt["session"] = binding
        self._check_reservation(reservation)
        self._surface_resources(binding)
        self._check_paths()
        self.binding = binding
        self._record("allocation.json", status="open")
        if browser:
            self.execute_raster = partial(_execute_edit, client, self.run_id)
        return self.session

    def _check_removed(self):
        host = self.resources.get("host", {})
        if "work" in host:
            require(_resource_path(self.run / "host") == host["work"], "host work directory changed")
            require(not os.path.lexists(host["socket_path"]), "resident socket removal unproved")
        if self.custody:
            require(not os.path.lexists(self.socket), "resident socket removal unproved")
        if "pid" in host:
            # A resident that was refused before it served, as for a taken name, has made nothing.
            unserved = "incarnation" not in host and host.get("returncode") == REFUSED
            require(host.get("returncode") == OK or host.get("shutdown_verified") is True or unserved, "resident exit unproved")
        for key in ("home", "display_home", "bus_socket", "bus_directory", "display_socket", "display_lock",
                    "host_socket_directory"):
            if key in self.resources:
                require(not os.path.lexists(self.resources[key]["path"]), f"instance {key} removal unproved")

    def close(self):
        if self.removed:
            return True
        if not self.custody:
            self.dispose()
            return "cleanup_error" not in self.receipt
        if self.disposed:
            return False
        if self.ended():
            self.disconnect()
            self.custody, self.removed = False, True
            return True
        if self.keep and self.binding is not None and self.close_epoch is None and not self.cleanup_attempts:
            try:
                status = _session_status(self.session, self.incarnation)
            except (OSError, ValueError) as error:
                raise _KeptTurnUnavailable() from error
            self.close_epoch = _kept_epoch(status, closing=True)
        self.cleanup_attempts += 1
        try:
            self._check_paths()
            # Check the turn in the resident before stopping a viewer that could have just taken it.
            stop = self.receipt.get("stop", {})
            needs_stop = self.binding is not None and (
                stop.get("removed_verified") is not True or stop["native"].get("outcome") != "closed")
            if needs_stop and self.close_epoch is not None:
                _close_visual(self.binding, self.session, self.display, self.receipt, epoch=self.close_epoch)
            viewer_error = None
            try:
                self._close_viewer()
            except OPERATION_ERRORS as error:
                viewer_error = error
            if self.binding is None:
                attempted = self.receipt.get("open_attempt", {})
                require(not self.receipt.get("open_started") or attempted.get("outcome") == "refused",
                        "instance startup or rollback unproved")
            else:
                if needs_stop and self.close_epoch is None:
                    _close_visual(self.binding, self.session, self.display, self.receipt)
                require(self.receipt["stop"]["native"].get("outcome") == "closed", "owned display removal unproved")
            self._close_host()
            host = self.resources.get("host", {})
            self.receipt["host_exit"] = ([{"pid": host["pid"], "returncode": host.get("returncode")}]
                                         if "pid" in host else [])
            if viewer_error is not None:
                raise viewer_error
            self._check_removed()
            self._check_paths()
            self.receipt.pop("cleanup_error", None)
            if not self.close_recorded:
                self.close_recorded = self._record("control-receipt.json", owned_objects_absent=True,
                                                   status="closed") is not None
            _release_custody(self.pending, self.run_fd)
        except OPERATION_ERRORS as error:
            if (self.close_epoch is not None and getattr(error, "rc", None) == REFUSED
                    and getattr(error, "code", None) in {"stale_lease", "session_busy"}):
                self.close_epoch = None
                self.cleanup_attempts = 0
                raise _KeptTurnUnavailable() from error
            self.receipt["cleanup_error"] = str(error)
            self._record(f"cleanup-{self.cleanup_attempts}.json", status="cleanup_failed")
            return False
        self.receipt.pop("cleanup_error", None)
        self.custody = False
        self.removed = True
        self.dispose()
        _prune_closed_runs(self.runs, self.runs_identity)
        return True

    def dispose(self):
        if self.disposed:
            return
        self.disposed = True
        try:
            for fn in (lambda: self._close_viewer(dispose=True), self._close_host):
                try:
                    fn()
                except OPERATION_ERRORS as error:
                    self.receipt.setdefault("cleanup_error", str(error))
            if (self.custody or self.removed) and not self.close_recorded:
                self._record("control-receipt.json", owned_objects_absent=self.removed,
                             status="closed" if self.removed else "cleanup_failed")
        finally:
            self.paths.close()


class _ReceiverGrant:
    """Pin the operator input before reading any tool requests."""

    def __init__(self, path):
        self.lock = threading.Lock()
        self.pin = None
        if path is None:
            return
        try:
            with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb") as stream:
                info = os.fstat(stream.fileno())
                require(stat.S_ISREG(info.st_mode) and info.st_uid == os.getuid() and info.st_nlink == 1
                        and not info.st_mode & 0o077 and info.st_size <= 4096, "invalid receiver grant")
                body = stream.read(4097)
            require(len(body) <= 4096, "invalid receiver grant")
            data = json.loads(body)
            now = time.monotonic_ns()
            require(isinstance(data, dict)
                    and isinstance(data["id"], str) and len(data["id"]) == 32
                    and all(ch in "0123456789abcdef" for ch in data["id"])
                    and isinstance(data["display"], str) and data["display"].startswith(":")
                    and data["display"][1:].isdigit()
                    and isinstance(data["xauthority"], str) and Path(data["xauthority"]).is_absolute()
                    and type(data["pid"]) is int and data["pid"] > 0
                    and type(data["xid"]) is int and data["xid"] > 0
                    and type(data["start_time"]) is int and data["start_time"] >= 0
                    and type(data["expires_ns"]) is int and now < data["expires_ns"] <= now + 300_000_000_000
                    and ("tab" not in data or isinstance(data["tab"], dict)), "invalid receiver grant")
            self.selection = {key: data[key] for key in ("display", "xauthority", "pid", "xid", "start_time")}
            self.identity = data["id"]
            self.pin = dict(path=str(path.absolute()), dev=info.st_dev, ino=info.st_ino,
                            ctime_ns=info.st_ctime_ns, sha256=digest(body))
        except (KeyError, TypeError, ValueError, OSError, WireError, RecursionError):
            # Other launches remain available. Never expose the grant in a diagnostic.
            return

    def take(self, identity):
        with self.lock:
            require(self.pin is not None and self.identity == identity, "receiver unavailable")
            pin, self.pin = self.pin, None
            return pin, self.selection


class _ReceiverAllocation(_DynamicAllocation):
    """Own only the private resident. The application and display are borrowed."""

    def open(self):
        pin, selection = self.grant.take(self.launch["id"])
        runtime = admit_native_runtime(ROOT, _host_binary(), selected_release=self.selected_release)
        self._claim()
        self.display = selection["display"]
        self.display_endpoint = f"display:{self.display[1:]}"
        self.resources["host"] = host = {}
        client, _, self.incarnation = self.host.enter_context(
            _owned_host(self.run, runtime=runtime, evidence=host, sock=self.socket,
                        temp_root=self.temp_root, receiver_pin=pin))
        self._check_paths()
        self.session = client.attach(**selection)
        return self.session

    def execute_decision(self, observed, decision, identity, cancellation):
        meta = observed.metadata
        key = decision["action"]["keysym"].capitalize()
        body = dict(proposal_id=identity, frame=meta["frame_id"], control_epoch=meta["control_epoch"],
                    id=meta["id"], key=key)
        observed.persist_native(body, digest(json_bytes(body)))
        if cancellation.is_set():
            raise ProgramActionRefused("CANCELLED")
        try:
            receipt = json.loads(self.session.key(meta["frame_id"], key))
        except ValueError as exc:
            if getattr(exc, "rc", None) == 2:
                raise ProgramActionRefused("REFUSED") from exc
            raise
        expected = meta["index"] + (1 if key == "Down" else -1)
        require(receipt == dict(id=meta["id"], frame_id=meta["frame_id"], before=meta["index"],
                                after=expected, control_epoch=meta["control_epoch"]+1),
                "foreign receiver acknowledgement")
        return Settlement(receipt["control_epoch"], native_reply=receipt)

    def close(self):
        if self.session is not None:
            detached = json.loads(self.session.detach())
            require(detached["detached"]["xid"] == self.grant.selection["xid"], "detach unproved")
            self.session = None
            self.receipt["detached"] = True
        return super().close()


def _browser_listing_contract(coordinator):
    # Extend the task-free registry shared by MCP and raw control.
    operations = coordinator.registry._operations
    listing = operations[LAUNCH_LIST]
    fields = listing.args["properties"]
    browser = fields | {"kind": {"const": "browser"}, "include_profiles": {
        "type": "boolean",
        "description": "Include account Chrome profile labels and IDs. An explicit absolute root scopes discovery to that root.",
    }}
    other = fields | {"kind": {"enum": [kind for kind in fields["kind"]["enum"] if kind != "browser"]}}
    listing = replace(listing, args=listing.args | {
        "properties": fields | {"include_profiles": browser["include_profiles"]},
        "oneOf": [listing.args | {"properties": properties} for properties in (browser, other)],
    })
    # Project each raw alternative with the same MCP envelope as the listing.
    listing.legacy_schema["oneOf"] = [
        replace(listing, args=branch).legacy_schema for branch in listing.args["oneOf"]
    ]
    operations[LAUNCH_LIST] = listing


class _WindowCoordinator(TransportCoordinator):
    """Tell whoever opened a session where its window is."""

    def _list(self, request):
        answer = super()._list(request)
        if not answer.ok:
            return answer
        kept = {row.public["name"]: row.public for row in _live_sessions(kept=True)}
        with self.lock:
            for entry in answer.result["sessions"]:
                actor = self.sessions.get(entry["session_id"])
                name = getattr(getattr(actor, "allocation", None), "keep", None)
                if name in kept:
                    entry.update(kept.pop(name) | {"state": entry["state"]})
        answer.result["sessions"].extend(kept.values())
        return answer

    def _record(self, request, sha, outcome):
        allocation = getattr(self.flights.get(request["request_id"]), "allocation", None)
        opened = request["op"] == SESSION_OPEN or getattr(request, "joining", False)
        if opened and outcome.ok and (line := getattr(allocation, "window_line", None)):
            outcome = replace(outcome, result=outcome.result | {"viewer": line})
        return super()._record(request, sha, outcome)


def _check_allowed(launch, allowed):
    """Only the person who starts the server opens their home to programs, or lets them gain rights."""
    asked = {name for name, wanted in (("home", launch.get("home") == "mine"), ("sudo", launch.get("privileges")))
             if wanted}
    if missing := sorted(asked - allowed):
        raise LaunchPrerequisiteError(
            f"this server does not allow {' and '.join(missing)}", f"{missing[0]}_not_allowed",
            f'To allow it, the person adds "--allow", "{",".join(sorted(asked | allowed))}" to the args of the '
            "Standpoint entry in the client and starts it again.", code="REFUSED")


def _serve_control(args, runs, *, selected_release=None):
    from standpoint.control import serve_cli
    from standpoint.mcp import serve as serve_mcp

    serve = serve_mcp if args.command == "mcp" else serve_cli
    if getattr(args, "batch", None):
        serve = partial(serve, board=True)

    cancel = _Cancellation()

    grant = _ReceiverGrant(getattr(args, "receiver_grant", None))

    def allocate(launch):
        if launch["kind"] == "receiver":
            allocation = _ReceiverAllocation(runs, launch, selected_release=selected_release)
            allocation.grant = grant
            return allocation
        check = partial(_check_allowed, allowed=getattr(args, "allow", None) or set())
        viewer = getattr(args, "viewer", "none")
        if launch["kind"] == "kept":
            allocation = _DynamicAllocation.acquire(launch["name"], check)
            allocation.show_viewer, allocation.desktop = viewer == "private", viewer == "desktop"
            allocation.board = getattr(args, "board", None) if allocation.desktop else None
            return allocation
        check(launch)
        return _DynamicAllocation(runs, launch, selected_release=selected_release,
                                  show_viewer=viewer == "private", desktop=viewer == "desktop",
                                  board=getattr(args, "board", None), screen=getattr(args, "screen", None))

    with cancel.signals():
        for name, reason in _reclaim_transports(runs).items():
            print(f"standpoint: retained transport {name} ({reason})", file=sys.stderr)
        coordinator = _WindowCoordinator(runs, allocate=allocate)
        coordinator.runs_notice = getattr(args, "runs_notice", None)
        _browser_listing_contract(coordinator)
        status = OK
        try:
            serve(coordinator, sys.stdin.buffer, sys.stdout.buffer, cancelled=cancel.is_set)
        except Exception:
            print("standpoint: control transport failed", file=sys.stderr)
            status = REFUSED
        finally:
            if not coordinator.shutdown():
                print("standpoint: control teardown failed", file=sys.stderr)
                status = REFUSED
            elif coordinator.retained_state:
                print(f"standpoint: retained transport {coordinator.state.name} ({coordinator.retained_state})",
                      file=sys.stderr)
    if status == OK and cancel.signum is not None:
        return SIGNAL_EXIT[cancel.signum]
    return status


def _host_request_error(rc, code, detail):
    print(json.dumps({"rc": rc, "code": code, "detail": detail}), file=sys.stderr)
    return rc


def _wayland_only(display):
    return os.environ.get("WAYLAND_DISPLAY") and not CALLER_DISPLAY.fullmatch(display or "")


def _wayland_refusal():
    return _host_request_error(REFUSED, "wayland_unsupported", "native Wayland capture and input are unsupported")


def _profile_request(args):
    try:
        from standpoint._native import Client, HostError
    except ImportError as exc:
        return _host_request_error(1, "runtime", str(exc))
    try:
        client = Client(args.socket)
        if args.op == "profiles":
            print(client.profiles(args.app, args.user_data_dir))
        else:
            request = {k: v for k, v in vars(args).items() if k not in {"command", "op", "socket", "config"}}
            print(client.profile_open(request).metadata)
        return 0
    except HostError as exc:
        return _host_request_error(exc.rc, exc.code, exc.detail)
    except (TypeError, ValueError, OverflowError) as exc:
        return _host_request_error(2, "invalid_arguments", str(exc))


def _persistent_request(args):
    try:
        from standpoint._native import HostError, delete_persistent_profile, persistent_profiles
    except ImportError as exc:
        return _host_request_error(1, "runtime", str(exc))
    from standpoint.coordinator import (
        _launch_recovery, delete_persistent_home, persistent_home_rows, persistent_store,
    )

    try:
        store = persistent_store()
        if args.command == "profile-list":
            reply = {"profiles": [{"name": name, "state": state} for name, state in persistent_profiles(store)]}
            if homes := persistent_home_rows():
                reply["homes"] = homes
        elif args.home:
            if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]{0,63}", args.name):
                return _host_request_error(REFUSED, "persistent_profile_name", _launch_recovery("persistent_profile_name"))
            try:
                delete_persistent_home(args.name)
            except FileNotFoundError:
                return _host_request_error(REFUSED, "persistent_home_missing", "No home has this name.")
            except BlockingIOError:
                return _host_request_error(REFUSED, "persistent_home_in_use", "A live session uses this home. Close it first.")
            reply = {"name": args.name, "state": "deleted"}
        else:
            delete_persistent_profile(store, args.name)
            reply = {"name": args.name, "state": "deleted"}
        print(json.dumps(reply))
        return OK
    except HostError as exc:
        return _host_request_error(exc.rc, exc.code, _launch_recovery(exc.code) or exc.detail)
    except (OSError, RuntimeError, ValueError) as exc:
        return _host_request_error(REFUSED, "persistent_profile_unavailable", str(exc))


def main(argv=None):
    intake = time.monotonic_ns()
    arguments = list(sys.argv[1:] if argv is None else argv)
    parser = _parser(host_errors=arguments[:1] == ["host"])
    args = parser.parse_args(arguments)
    if args.command == "host":
        if args.op in {"profiles", "profile-open"}:
            return _profile_request(args)
        if args.op == "attach":
            if _wayland_only(args.display if args.xauthority else None):
                return _wayland_refusal()
            missing = [flag for flag in ("display", "xauthority") if getattr(args, flag) is None]
            if missing:
                parser.error("the following arguments are required: " + ", ".join("--" + flag for flag in missing))
        from standpoint.session import host_request
        return host_request(args)
    if args.command in {"profile-list", "profile-delete"}:
        return _persistent_request(args)
    try:
        if args.command == "script":
            return script.main(args.file, args.arguments)
        if getattr(args, "resident_lane", None) is not None:
            require(all(value is None for key, value in vars(args).items()
                        if key not in {"command", "resident_lane", "viewer"}) and
                    "--viewer" not in [arg.split("=")[0] for arg in arguments],
                    "--resident-lane provisions its own surface and runtime")
            if not sys.flags.isolated:
                os.execv(sys.executable, [sys.executable, "-IB", "-m", "standpoint", *arguments])
            if args.command == "doctor":
                return _resident_doctor(args.resident_lane)
            from standpoint.control import ResidentControl, serve_cli
            from standpoint.mcp import serve as serve_mcp
            serve = serve_mcp if args.command == "mcp" else serve_cli
            with closing(ResidentControl(args.resident_lane)) as control:
                if "VP_MEAS_DIR" in os.environ or "VP_MEAS_PIN" in os.environ or "VP_MEAS_RUN" in os.environ:
                    from standpoint import measurement

                    try:
                        measurement.enroll_transport(os.environ, control, args.command, arguments)
                    except measurement.HOOK_ERRORS:
                        print("measurement refused: invalid transport assignment", file=sys.stderr)
                serve(control, sys.stdin.buffer, sys.stdout.buffer)
            return OK
        display = os.environ.get("DISPLAY", "")
        if args.command == "doctor" and _wayland_only(display):
            return _wayland_refusal()
        external = args.command == "run" and (args.task_file is not None or args.fixture_dir is not None)
        if args.command == "run":
            if not (external and "STANDPOINT_ACT_SOCKET" in os.environ and (
                    args.profile in {"Browser", "GTK"}
                    or os.environ.get("STANDPOINT_ACT_RECORDING") or os.environ.get("WENDER_REPLAY_FILE"))):
                return _execute()
            require(args.action_timeout is None,
                    "action timeout requires a finite positive deadline on an ordinary headless run")
            require(args.viewer_geometry is None, "--viewer-geometry is unavailable for attached runs")
        if args.command == "tasks":
            raise WireError("TASKS_RETIRED")
        if args.command == "view":
            return _view(args.session)
        if args.command == "sessions":
            return _sessions(getattr(args, "name", None))
        if args.command in {"mcp", "control"}:
            require(all(value is None for value in (args.task, args.profile, args.surface, args.entry,
                                                    args.storage_key, args.open_file)), "TASK_ALLOCATION_RETIRED")
            _, runs = _control_paths(args)
            return _serve_control(args, runs)
        if args.command == "doctor":
            _, runs = _control_paths(args)
            return _doctor(args, ROOT, runs)
        require(args.task_file is not None and args.fixture_dir is not None,
                "--task-file and --fixture-dir must be supplied together")
        require(args.task is None and all(value is None for value in (args.surface, args.entry, args.storage_key,
                                                                     args.open_file, args.entry_url)),
                "task-file form conflicts with positional task, --surface or legacy surface options")
        args.borrowed_gtk = args.profile == "GTK"
        if args.borrowed_gtk:
            require(args.viewer == "none" and "STANDPOINT_ACT_SOCKET" in os.environ
                    and "STANDPOINT_ACT_AX" in os.environ, "GTK task requires an explicit borrowed attachment")
        require(args.viewer == "none", "attached run requires --viewer none")
        profile = "Program" if args.borrowed_gtk else args.profile
        fixture = AttachedFixture(ROOT, args.task_file, args.fixture_dir, profile)
        home, runs = _control_paths(args)
        cancel = _Cancellation()
        with cancel.signals(), _exclusive(home) as (pending, custody_fd), ExitStack() as paths:
            return _run_attached(args, fixture, runs, pending, custody_fd, paths, intake, cancel, arguments)
    except (WireError, ValueError, KeyError, OSError, subprocess.SubprocessError) as exc:
        notice = getattr(args, "runs_notice", None)
        print(f"standpoint: {notice.removesuffix('.')}. Then: {exc}" if notice else f"standpoint: {exc}", file=sys.stderr)
        return REFUSED


if __name__ == "__main__":
    raise SystemExit(main())
