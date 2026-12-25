"""Open a dynamic Program through the resident's executable identity check."""

import inspect
import json
import math
import os
import re
import shutil
import subprocess
import time
from contextlib import contextmanager
from contextvars import ContextVar
from dataclasses import dataclass
from functools import partial
from pathlib import Path
from types import SimpleNamespace
from unicodedata import normalize

from standpoint.protocol import chord, clipboard_action


_dispatch_trace = ContextVar("program_dispatch_trace", default=None)
_PROGRAM_READBACK_LIMIT = 64 * 1024 * 1024  # Match the resident's bounded snapshot.


@contextmanager
def _dispatch_span(name, *, enabled=True, spans=None):
    if spans is None and enabled:
        spans = _dispatch_trace.get()
    if spans is None:
        yield
        return
    begin = time.monotonic_ns()
    try:
        yield
    finally:
        spans.append((name, begin, time.monotonic_ns()))


class ParentDeadline(Exception):
    """A native child stopped at the allowance its parent passed down."""


_CHILD_DEADLINES = frozenset({"deadline", "child_deadline"})


def bounded_child(call, deadline):
    """Run native child work inside the parent's absolute monotonic deadline.

    A native that accepts ``deadline_ns`` refuses once the allowance is spent and
    carries the remainder as the resident's operation budget, so capture and its
    AX reads end with the parent. Other callables keep their own budget once
    started. ``None`` and positive infinity mean no parent allowance. Any other
    deadline, including NaN and negative infinity, must still be ahead of the
    clock, so a queued or late caller never starts child work.
    """
    if deadline is None or deadline == math.inf:
        return call()
    if not time.monotonic() < deadline:
        raise ParentDeadline("deadline")
    try:
        accepts = "deadline_ns" in inspect.signature(call).parameters
    except (TypeError, ValueError):
        accepts = False
    if not accepts:
        return call()
    try:
        return call(deadline_ns=max(0, int(deadline * 1_000_000_000)))
    except (OSError, ValueError) as error:
        if getattr(error, "code", None) in _CHILD_DEADLINES:
            raise ParentDeadline(error.code) from error
        raise


class LaunchUnavailable(Exception):
    def __init__(self, code):
        super().__init__(code)
        self.code = code


class ProgramActionRefused(Exception):
    """Program input stopped before native dispatch."""

    def __init__(self, code, reason=None):
        super().__init__(code)
        self.code = code
        self.error_detail = {"stage": "program_input", "reason": reason} if reason else None


def program_window(session, binding, meta, status=None, *, project=None):
    from standpoint.computer_use import _program_window, native_status
    from standpoint.session import require

    status = native_status(session) if status is None else status
    if "program_windows" in status:
        require(status["host"] == meta["host"] and status["session"] == meta["session"]
                and status["control_epoch"] == meta["control_epoch"], "stale Program window set")
        binding = status["program_windows"]["root"]
    if project is None:
        project = _program_window
    return project(session, binding, meta)


_WINDOW_KEY_REFUSALS = {
    "stale_window": "STALE_WINDOW",
    "stale_process": "STALE_WINDOW",
    "stale_frame": "STALE_FRAME",
    "stale_focus": "STALE_FRAME",
    "focus_mismatch": "STALE_FRAME",
    "stale_geometry": "STALE_FRAME",
    "invalid_grant": "STALE_FRAME",
    "stale_target": "STALE_FRAME",
    "target_mismatch": "STALE_FRAME",
    "window_not_viewable": "STALE_FRAME",
    "foreign_focus": "UNSUPPORTED_CAPABILITY",
    "modal_blocks_window": "UNSUPPORTED_CAPABILITY",
    "occluded": "UNSUPPORTED_CAPABILITY",
    "drawable_obscured": "UNSUPPORTED_CAPABILITY",
    "drawable_clipped": "UNSUPPORTED_CAPABILITY",
    "foreign_drawable": "UNSUPPORTED_CAPABILITY",
    "window_limit": "UNSUPPORTED_CAPABILITY",
    "unsupported_key": "UNSUPPORTED_CAPABILITY",
    "unsupported_chord": "UNSUPPORTED_CAPABILITY",
    "custody_unavailable": "CANCELLED",
}


def program_window_key(session, frame_id, chord):
    try:
        raw = session.key(frame_id, chord)
    except ValueError as error:
        if getattr(error, "rc", None) != 2:
            raise
        reason = getattr(error, "code", None)
        code = _WINDOW_KEY_REFUSALS.get(reason)
        if code is None:
            raise
        raise ProgramActionRefused(code, reason) from error
    return json.loads(raw)


def select_program_window(session, frame_id, index):
    return program_window_key(session, frame_id, f"select_window:{index}")


def resolve_program(argv):
    from standpoint import _native

    return json.loads(_native.resolve_program(argv))


_PROGRAM_REFUSALS = {
    "invalid_arguments": "LAUNCH_FAILED",
    "program_not_found": "LAUNCH_NOT_FOUND",
    "program_not_executable": "LAUNCH_FAILED",
    "cwd_unavailable": "LAUNCH_FAILED",
    "persistent_home_in_use": "LAUNCH_FAILED",
    "persistent_home_unsafe": "LAUNCH_FAILED",
    "executable_replaced": "EXECUTABLE_REPLACED",
    "launcher_exited": "LAUNCHER_EXITED",
    "window_unproved": "WINDOW_UNPROVED",
    "ambiguous_window": "AMBIGUOUS_WINDOW",
}

_RESIDENT_PROGRAM_REFUSALS = {
    "xvfb_unavailable",
    "display_not_ready",
    "invalid_display_lock",
    "display_unproved",
    "display_peer_mismatch",
    "xres_unavailable",
    "bus_unavailable",
    "bus_unproved",
    "host_stopping",
    "invalid_request",
    "invalid_client_list",
    "window_limit",
    "staging_exists",
}


@dataclass(frozen=True)
class ProgramDocument:
    path: Path
    title: str
    parent_identity: tuple[int, int]
    file_identity: tuple[int, int] | None = None

    def matches(self, window):
        if window is None or window.dialog or window.title is None:
            return False
        title = normalize("NFC", self.title)
        displayed = normalize("NFC", window.title).removeprefix("*")
        return displayed == title or displayed.startswith(title + " - ")

    def sample(self):
        from standpoint.computer_use import _exchange_file_info, _exchange_file_read

        parent = self.path.parent
        directory = os.open(parent, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
        try:
            info = os.fstat(directory)
            if (info.st_dev, info.st_ino) != self.parent_identity:
                raise OSError("Program document directory changed")
            identity = _exchange_file_info(directory, self.path.name)
            if self.file_identity is not None and identity[:2] != self.file_identity:
                raise OSError("Program document replaced")
            data = _exchange_file_read(directory, self.path.name, identity)
            if not os.path.samestat(info, parent.lstat()):
                raise OSError("Program document directory changed")
            return identity, data
        finally:
            os.close(directory)

    def read(self):
        return self.sample()[1]


_KEYS = {"tab", "return", "escape"}


@dataclass(frozen=True)
class ProgramControls:
    application: str
    window: str
    focus: tuple[str, str] | None
    values: tuple[tuple[str, str], ...]
    controls: tuple[tuple[str, str, tuple[int, ...], int], ...] = ()
    dialog: bool = False
    controls_complete: bool = True

    def control(self, target):
        if not self.controls_complete:
            return None
        bounds = tuple(target["box"][k] for k in ("x", "y", "w", "h"))
        matched = [(node, state) for node, name, box, state in self.controls
                   if (name, box) == (target["name"], bounds)]
        return matched[0] if len(matched) == 1 else None

    def click_refusal(self, target):
        if self.values:
            # Legacy independently supplied value readbacks use one control value.
            if target["role"] != "button" or len(self.values) != 1:
                return "control_effect_unavailable"
        elif target["role"] == "button" or self.control(target) is None:
            return "control_effect_unavailable"
        return None


def _process_stat(pid, birth):
    path = Path("/proc") / str(pid)
    if path.stat().st_uid != os.getuid():
        raise ValueError("foreign Program process")
    fields = (path / "stat").read_text().rsplit(")", 1)[1].split()
    if int(fields[19]) != birth:
        raise ValueError("Program process identity changed")
    return fields


class ProgramReadback:
    """Read live controls from the private bus of a resident-owned Program."""

    def __init__(self, allocation, session, _argv=None):
        self.allocation, self.session = allocation, session
        self.binding = allocation.binding

    def window(self, meta):
        return program_window(self.session, self.binding["binding"], meta)

    def _pinned_path(self, key):
        pin = self.allocation.resources[key]
        path = Path(pin["path"])
        info = path.lstat()
        if (info.st_dev, info.st_ino, info.st_uid) != (pin["dev"], pin["ino"], os.getuid()):
            raise ValueError("Program resource changed")
        return str(path)

    def read(self, window, *, deadline=None):
        if window is None:
            return None
        try:
            with _dispatch_span("program_readback"):
                return self._read(window, deadline=deadline)
        except (OSError, ValueError, KeyError, TypeError, IndexError):
            return None

    def _read(self, window, *, deadline):
        bus = self.binding["bus"]
        access = self.binding["accessibility"]
        if access["status"] != "witnessed" or window.title is None:
            return None
        self._pinned_path("bus_socket")
        _process_stat(bus["pid"], bus["start_time"])
        _process_stat(access["pid"], access["start_time"])
        _, pid, birth = window.drawable
        _process_stat(pid, birth)
        if deadline is None:
            deadline = time.monotonic() + 3
        if time.monotonic() >= deadline:
            return None

        request = dict(drawable=window.drawable, main=window.main, title=window.title,
                       root_origin=window.root_origin, size=window.size, parent=window.parent,
                       kind="controls", deadline_ns=int(deadline * 1e9))
        row = json.loads(self.session.program_window("readback:" + json.dumps(request, ensure_ascii=False)))
        if "readback_page" in row:
            page = row["readback_page"]
            token, total = page["token"], page["total"]
            if (not isinstance(token, str) or not re.fullmatch(r"[a-f0-9]{48}", token)
                    or type(total) is not int or not 0 < total <= _PROGRAM_READBACK_LIMIT):
                return None
            payload = bytearray()
            while True:
                if (time.monotonic() >= deadline
                        or (page["token"], page["total"], page["offset"]) != (token, total, len(payload))
                        or not isinstance(page["data"], str)):
                    return None
                chunk = page["data"].encode()
                if not chunk or len(payload) + len(chunk) > total:
                    return None
                payload.extend(chunk)
                if len(payload) == total:
                    break
                request = dict(token=token, offset=len(payload))
                page = json.loads(self.session.program_window("readback:" + json.dumps(request)))["readback_page"]
            row = json.loads(payload)

        self._pinned_path("bus_socket")
        _process_stat(pid, birth)
        if time.monotonic() >= deadline:
            return None
        app = row["application"]
        return ProgramControls(
            app, row["window"], (app, row["focus"]) if row["focus"] else None,
            tuple(tuple(value) for value in row["values"]),
            tuple((node, name, tuple(bounds), states) for node, name, bounds, states in row["controls"]),
            row["question"],
            controls_complete=row.get("controls_complete") is True,
        )

    def exit_status(self, window):
        """Join a retained child exit status to disappearance on its owned display."""
        _, pid, birth = window.drawable
        app = self.binding["app"]
        if window.main != window.drawable[0] or (app["pid"] == pid and app["start_time"] != birth):
            return None
        try:
            if app["pid"] != pid:
                # The session's first process retains the launched program's exit status.
                try:
                    if _process_stat(pid, birth)[0] != "Z":
                        return None
                except FileNotFoundError:
                    pass
                pid, birth = app["pid"], app["start_time"]
            proc = _process_stat(pid, birth)
            if proc[0] != "Z" or int(proc[2]) != app["pgid"]:
                return None
            status = int(proc[49])  # /proc/PID/stat field 52, exit_code, in waitpid form.
            if not os.WIFEXITED(status):
                return None
            self._pinned_path("display_socket")
            authority = self._pinned_path("xauthority")
            _process_stat(self.binding["xvfb_pid"], self.binding["xvfb_start"])
            tree = subprocess.run(
                ["/usr/bin/xwininfo", "-root", "-tree"],
                env={"DISPLAY": self.binding["display"], "XAUTHORITY": authority, "LC_ALL": "C"},
                capture_output=True, check=True, timeout=1,
            ).stdout
            _process_stat(self.binding["xvfb_pid"], self.binding["xvfb_start"])
            self._pinned_path("display_socket")
            if (b"Root window id:" in tree
                    and re.search(rb"(?m)^\s*" + hex(window.main).encode() + rb"\s", tree) is None):
                return os.WEXITSTATUS(status)
        except (OSError, ValueError, KeyError, TypeError, IndexError, subprocess.SubprocessError):
            pass
        return None


def program_interaction(action):
    return action["kind"] == "click" or (
        action["kind"] == "key" and chord(action) in _KEYS)


def program_reply(reply, action):
    # P1 click terminals acknowledge delivery but lack an effect member. The common exchange
    # validator also predates the terminal of an arrived input whose effect is unproved. Keep
    # the original terminal for settlement, including the distinction from a proved effect.
    terminal = reply["terminal"]
    if (action["kind"] == "click" and terminal["status"] == "settled" and "effect" not in terminal
            or terminal["status"] == "unproved" and isinstance(terminal.get("ack"), dict)
            and isinstance(terminal.get("reason"), str)):
        return dict(reply, terminal=dict(terminal, status="settled", effect=terminal.get("effect") or {}))
    return reply


def _interaction_witness(observed, action, readback):
    controls = observed.program_controls
    target = None
    key = chord(action)
    if readback is None or controls is None or observed.window is None:
        raise ProgramActionRefused("UNSUPPORTED_CAPABILITY", "control_readback_unavailable")
    if action["kind"] == "click":
        target = next((row for row in observed.targets if row["id"] == action["element_id"]
                       and "click" in row["actions"] and row["source"] == "atspi"), None)
        if target is None:
            raise ProgramActionRefused("UNSUPPORTED_CAPABILITY", "click_target_not_issued")
        if reason := controls.click_refusal(target):
            raise ProgramActionRefused("UNSUPPORTED_CAPABILITY", reason)
    elif action["element_id"] is not None or controls.focus is None or key != "tab" and not controls.dialog:
        raise ProgramActionRefused("UNSUPPORTED_CAPABILITY", "key_effect_unavailable")
    return controls, target


def _recheck_interaction(observed, readback, controls):
    try:
        if (readback.read(observed.window) == controls
                and readback.window(observed.metadata) == observed.window):
            return
    except (OSError, ValueError):
        pass
    raise ProgramActionRefused("STALE_FRAME", "program_focus_or_control_changed")


def _save_bytes(text):
    buffer = text.encode("utf-8")
    return (buffer,) if buffer.endswith(b"\n") else (buffer, buffer + b"\n")


def _save_delta(document, text):
    try:
        before = document.read()
        before.decode("utf-8")
        expected = _save_bytes(text)
    except (OSError, ValueError) as error:
        raise ProgramActionRefused("UNSUPPORTED_CAPABILITY", "save_parent_unproved") from error
    if b"\r" in before or before.startswith(b"\xef\xbb\xbf") or before in expected:
        raise ProgramActionRefused("UNSUPPORTED_CAPABILITY")
    return before, expected


def _execute_edit(client, run, observed, decision, identity, cancellation, *, document=None, readback=None):
    from standpoint import computer_use as cu
    from standpoint.coordinator import Settlement
    from standpoint.observation import RASTER_ACTIONS, program_editable
    from standpoint.session import json_bytes, require

    meta = observed.metadata
    frame_id = meta["frame_id"]
    action = decision["action"]
    if cancellation.is_set():
        raise ProgramActionRefused("CANCELLED")
    require(decision["observation"] == observed.identity, "foreign Program decision")
    interaction = program_interaction(action)
    raster = action["kind"] in RASTER_ACTIONS
    clipboard = clipboard_action(action)
    save = action["kind"] == "key" and chord(action) == "ctrl+s"
    controls = target = edit = None
    if clipboard is not None:
        edit, _ = program_editable(observed.frame, meta)
    elif interaction:
        controls, target = _interaction_witness(observed, action, readback)
    elif not raster:
        edit, _ = program_editable(observed.frame, meta)
        if (action["kind"] != "type" and not save or edit is None or not edit["focused"]
                or action["kind"] == "type" and edit["selection"] is not None
                or action["element_id"] not in (None, edit["element_id"])):
            raise ProgramActionRefused("UNSUPPORTED_CAPABILITY", "editable_unavailable")
    expected_save = ()
    if save:
        if document is None or not document.matches(observed.window):
            raise ProgramActionRefused("UNSUPPORTED_CAPABILITY")
        before, expected_save = _save_delta(document, edit["text"])
    native_action = (action if interaction or raster or clipboard is not None
                     else dict(action, element_id=edit["element_id"]))
    body = {"run": run, "proposal_id": identity, "host": meta["host"], "session": meta["session"],
            "frame": frame_id, "target": frame_id,
            "decision": dict(decision, observation=frame_id, action=native_action)}
    expected = cu._proposal_digest(json_bytes(body).decode(), "visual")
    trace = {}

    def persist(submitted):
        if cancellation.is_set():
            raise ProgramActionRefused("CANCELLED")
        if observed.persist_native is not None:
            observed.persist_native(submitted, expected)
        if interaction:
            _recheck_interaction(observed, readback, controls)
        if save:
            try:
                if document.read() != before:
                    raise ValueError("Program document changed")
            except (OSError, ValueError) as error:
                raise ProgramActionRefused("UNSUPPORTED_CAPABILITY", "save_parent_unproved") from error
        if not raster and cancellation.is_set():
            raise ProgramActionRefused("CANCELLED")

    original_reply = None

    def program_proposal(raw, rejoin):
        nonlocal original_reply
        if raster and not rejoin and cancellation.is_set():
            raise ProgramActionRefused("CANCELLED")
        # A hold can end while its request is still in flight.
        if raster and not rejoin and (getattr(cancellation, "request_scoped", False) or action["kind"] == "hold"):
            control = client.proposal_control(raw)
            cancellation.attach_native(control)
            try:
                reply = control.execute()
            except ValueError as error:
                if getattr(error, "rc", None) == 2 and getattr(error, "code", None) in {"cancelled", "disconnected"}:
                    raise ProgramActionRefused("CANCELLED") from error
                raise
        else:
            reply = client.proposal(raw, rejoin)
        original_reply = json.loads(reply, object_pairs_hook=cu.check_pins.unique_object)
        return json.dumps(program_reply(original_reply, action))

    try:
        port = SimpleNamespace(proposal=program_proposal, verify_peer=client.verify_peer)
        cu.exchange_proposal(port, body, trace, persist, expected_digest=expected, compare_journal=False)
        native_reply = original_reply or trace["reply"]
        terminal = native_reply["terminal"]
    except cu.UnsettledAction as error:
        error.trace = trace
        raise
    epoch = meta["control_epoch"] + int(terminal["dispatch_count"] == 1)
    return Settlement(epoch, native_reply=native_reply, native_body=body,
                      issued_editable=edit, expected_save=expected_save, program_controls=controls,
                      program_target=target)


_EDITOR_STARTUP_SECONDS = 4.0


def _editor_startup_unready(failure):
    if failure is not None:
        return {"ax_readiness": "unavailable", "reason": failure}, failure
    return {"ax_readiness": "pending", "reason": "ax_deadline", "next_action": "observe"}, "ax_deadline"


@contextmanager
def _startup_capture_span(progress):
    captures = getattr(progress, "captures", None)
    if captures is None:
        with _dispatch_span("discarded_capture"):
            yield
        return
    # Publish the start before calling capture. The waiter can snapshot this
    # interval at its deadline while the worker still owns the frame.
    interval = [time.monotonic_ns(), None]
    captures.append(interval)
    try:
        yield
    finally:
        interval[1] = time.monotonic_ns()


def _editor_startup_limitation(session, binding, deadline, stopping, progress):
    from standpoint.computer_use import cancel_native_frame
    from standpoint.observation import _program_witness

    # The parent's absolute deadline bounds every child. The worker never
    # starts a fresh allowance, even when it was queued behind other work.
    last = None
    while not stopping() and time.monotonic() < deadline:
        frame = meta = None
        try:
            with _startup_capture_span(progress):
                frame = bounded_child(session.capture, deadline)
            meta = json.loads(frame.metadata)
            if (meta["host"] != binding["host"] or meta["session"] != session.id
                    or any(meta[key] != binding["binding"][key] for key in ("xid", "pid", "start_time"))):
                progress.failure = "ax_witness_unavailable"
                return _editor_startup_unready(progress.failure)
            if stopping() or time.monotonic() >= deadline:
                break
            witness_frame = frame
            if callable(read := getattr(frame, "program_editable", None)):
                witness_frame = SimpleNamespace(program_editable=partial(bounded_child, read, deadline))
            _, reason, ax = _program_witness(witness_frame, meta)
            if reason == "ax_witness_unavailable":
                progress.failure = reason
                return _editor_startup_unready(reason)
            if stopping():
                break
            progress.failure = None
            # The bounded read returned inside the allowance. Its readiness
            # survives a clock tick and the frame disposal that follow it, so
            # record it before either can reach the waiter.
            if ax.get("ax_readiness") in ("ready", "unavailable"):
                progress.ready = ax, reason
                return progress.ready
            if time.monotonic() >= deadline:
                break
            if ax.get("ax_readiness") == "pending":
                last = ax, reason
        except ParentDeadline:
            break
        except (OSError, ValueError, KeyError, TypeError):
            if last is None:
                progress.failure = "ax_witness_unavailable"
        finally:
            if frame is not None:
                cancel_native_frame(session, frame, meta)
                del frame
        time.sleep(max(0, min(0.05, deadline - time.monotonic())))
    if last is not None:
        return last
    return _editor_startup_unready(progress.failure)


def _program_file(argv, environment):
    """The file that a name starts where the operator's own `PATH`, or that of the person, leads."""
    path, home = environment["env"].get("PATH"), environment["home"]
    if path is None and "mine" in home:
        path = os.pathsep.join([environment["person"].get("PATH", ""),
                                *(os.path.join(home["mine"], name) for name in (".local/bin", "bin"))])
    found = path and "/" not in argv[0] and shutil.which(argv[0], path=path)
    return [found, *argv[1:]] if found and os.path.isabs(found) else argv


def open_program(allocation, argv, environment=None):
    from standpoint import cli

    # The transport allocator also serves browser and existing test adapters. Its
    # native Program route uses the same custody and teardown methods as those callers.
    if not isinstance(allocation, cli._DynamicAllocation):
        return allocation.open(), None

    runtime = cli.admit_native_runtime(cli.ROOT, cli._host_binary(), selected_release=allocation.selected_release)
    try:
        image = json.loads(runtime.module.resolve_program(_program_file(argv, environment) if environment else argv))
    except runtime.module.HostError as error:
        raise LaunchUnavailable(_PROGRAM_REFUSALS.get(error.code, "LAUNCH_FAILED")) from error

    allocation._claim()
    display, reservation = allocation.paths.enter_context(cli._reserve_display())
    allocation.display = display
    allocation.display_endpoint = f"display:{display[1:]}"
    info = os.fstat(reservation.fileno())
    allocation.resources["reservation"] = {"display": display, "dev": info.st_dev, "ino": info.st_ino}
    allocation._record("reservation.json", status="starting")
    allocation._check_paths()
    allocation.resources["host"] = host = {}
    client, _, allocation.incarnation = allocation.host.enter_context(
        cli._owned_host(allocation.run, runtime=runtime, display_reservation=(display, reservation),
                        evidence=host, temp_root=allocation.temp_root))
    allocation._record("resident.json", status="starting")
    allocation._check_paths()
    allocation._check_reservation(reservation)

    request = {
        "run": allocation.run_id,
        "placement": {"kind": "new", "display": display, "screen": "1280x900x24"},
        "launch": {"kind": "argv", "argv": argv},
        "executable_identity": image,
    }
    if environment:
        request["environment"] = environment
    try:
        session = cli._attempt_open(allocation.receipt, client.open_program, request, program=request)
    except runtime.module.HostError as error:
        if error.rc == cli.REFUSED and (
            cli._open_refused(error, program=request)
            or error.code in _PROGRAM_REFUSALS
            or error.code in _RESIDENT_PROGRAM_REFUSALS
        ):
            allocation.receipt["open_attempt"]["outcome"] = "refused"
            raise LaunchUnavailable(_PROGRAM_REFUSALS.get(error.code, "LAUNCH_FAILED")) from error
        raise
    allocation.session = session
    binding = cli._visual_session(session, allocation.incarnation, display, False, program=request)
    allocation.receipt["session"] = binding
    allocation.binding = binding
    # The file that was started need not be the one that owns the window. The receipt names both.
    window, owner = binding["binding"], binding.get("program_image", {})
    cli.require(binding.get("program_launcher", {}).get("image") == image
                and (owner.get("status"), owner.get("pid"), owner.get("start_time"))
                == ("witnessed", window["pid"], window["start_time"])
                and owner["image"]["path"] == window["executable"], "unproved Program executable")
    allocation._check_reservation(reservation)
    allocation._surface_resources(binding)
    allocation._check_paths()
    document = None
    if len(argv) == 2:
        path = Path(argv[1])
        if path.is_absolute():
            try:
                if path.resolve(strict=True) == path and path.is_file():
                    info = path.parent.stat()
                    # The title at launch may still be Untitled Document. Each
                    # publication must prove the requested file including its directory.
                    title = f"{path.name} ({path.parent})"
                    document = ProgramDocument(path, title, (info.st_dev, info.st_ino))
            except OSError:
                pass
    allocation.program_document = document
    readback = ProgramReadback(allocation, session) if "bus" in binding else None
    allocation.program_readback = readback
    allocation._record("allocation.json", status="open")
    allocation.execute_decision = partial(_execute_edit, client, allocation.run_id, document=document,
                                          readback=readback)
    return session, image
