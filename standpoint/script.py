"""Drive pages and programs from Python, each on a screen of its own.

    standpoint script - <<'PY'
    s = open_page("http://127.0.0.1:8000/", screen="390x844")    # or open_program("godot", "--path", ".")
    s.type("Boat", "Ondina"); s.choose("Status", "Ready"); s.click("Save")
    s.wait("Saved")
    s.picture("after.png"); print(s.text())
    PY

A control c is its name as you read it, or a place in the picture: s.at(x, y). The rest is ordinary Python.
  s.click(c)  s.double_click(c)  s.right_click(c)  s.type(c, text)  s.type(text)  s.choose(c, option)
  s.key("ctrl+s")  s.drag(c, c)  s.scroll(5)  s.hold(c, ms=500, keys=["w"])  s.run(steps)  give the receipt.
  s.wait(words, seconds=30) returns when they are on the screen, with gone=True when they are not.
  s.names()  s.text()  s.windows()  s.picture(path) read it. Without a path the picture is a numbered file,
  and its folder goes when the script ends well.
  sessions() lists what is open, join(id) takes one, and s.close() comes by itself at the end.
In a page, type replaces what the field held, or adds to it with replace=False.
An input that was refused raises Refused, which says what to do. One that arrived without a proof goes on and
is named at the end, or raises with open_page(url, strict=True). profile="work" keeps the sign-ins of a page.
While a person has the control, the script waits at its next input.
STANDPOINT_SCRIPT_LOG=FILE gets a JSON line for each act, STANDPOINT_PICTURES=DIR the numbered pictures, and they stay.
"""

import atexit
from base64 import b64decode
from contextlib import contextmanager, suppress
from difflib import get_close_matches
from functools import partial, partialmethod
from itertools import count
import json
import linecache
import os
from pathlib import Path
import pwd
import re
import shutil
import subprocess
import sys
from tempfile import TemporaryFile, mkdtemp
from threading import Lock
import time
import traceback

from standpoint.observation import readable

__all__ = ["Refused", "join", "open_page", "open_program", "play", "sessions"]
_opened, _unproved, _numbers, _files = [], [], count(1), Lock()
_folder, _environment = None, dict(os.environ)
_private = partial(os.open, mode=0o600)


class Refused(Exception):
    """It was not done, or nobody saw it done. The message says what to do, and `receipt` is the whole answer."""

    def __init__(self, message, reason=None, receipt=None):
        super().__init__(message)
        self.reason, self.receipt = reason, receipt


class Name(str):
    """The name of a control, with its `role`, `box` and what else the view says of it."""

    def __new__(cls, row):
        return super().__new__(cls, row["name"])

    def __init__(self, row):
        vars(self).update(row)


def _say(line):
    print(readable(str(line)), file=sys.stderr, flush=True)


class _Server:
    """A line to a server of one session, so that no thread waits for the session of another."""

    def __init__(self, screen):
        # A Python that is not the installation's still starts the server in the installation's. A source tree has none.
        root = Path(__file__).resolve().parents[1]
        python = os.path.normpath(root / "../../../bin/python")
        boot = "import sys; sys.path.insert(0, sys.argv.pop(1)); from standpoint.cli import main; sys.exit(main())"
        env = _environment.copy()
        if not os.path.isdir(env.get("XDG_RUNTIME_DIR") or f"/run/user/{os.getuid()}"):
            env["XDG_RUNTIME_DIR"] = os.path.expanduser("~/.cache/standpoint")
            os.makedirs(env["XDG_RUNTIME_DIR"], mode=0o700, exist_ok=True)
        self.errors, self.lock, self.calls = TemporaryFile(), Lock(), count(1)
        self.process = subprocess.Popen(
            [python if os.path.exists(python) else sys.executable, "-IB", "-c", boot, root, "mcp",
             *(["--screen", screen] if screen else [])],
            env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.errors, start_new_session=True)
        self.ask("initialize", protocolVersion="2025-06-18")

    def ask(self, method, **params):
        with self.lock:
            number, reply = next(self.calls), {}
            line = json.dumps({"jsonrpc": "2.0", "id": number, "method": method, "params": params})
            try:
                self.process.stdin.write(line.encode() + b"\n")
                self.process.stdin.flush()
                while reply.get("id") != number:
                    reply = json.loads(self.process.stdout.readline())
            except (OSError, ValueError):
                closed = self.process.stdin.closed or self.stop()  # One that ended by itself is waited for.
                self.errors.seek(0)
                said = self.errors.read().decode(errors="replace").strip().rpartition("\n")[2]
                raise Refused("This session is closed. Open another." if closed else
                              f"The server of this session ended. {said}", "server_ended") from None
        return reply

    def __call__(self, tool, arguments):
        reply = self.ask("tools/call", name=tool, arguments=arguments)
        if "error" in reply:
            return reply["error"], []
        text, *pictures = reply["result"]["content"]
        return json.loads(text["text"]), [b64decode(picture["data"]) for picture in pictures]

    def stop(self):
        with suppress(OSError):
            self.process.stdin.close()
        self.process.wait()


def _advice(reply):
    """The reason of an answer, and what it says to do about it."""
    detail, result = reply.get("error_detail") or {}, reply.get("result") or {}
    reason = next(filter(None, (part.get("reason") for part in (
        detail, result.get("delivery") or {}, result, reply.get("data") or {}))), str(reply.get("code")))
    for field, says in dict(expected="It takes {}.", options="It has {}.", child_stderr_tail="It said: {}").items():
        if value := detail.get(field):
            rows = value if isinstance(value, list) else [value]
            return reason, says.format(", ".join(str(row["label"] if isinstance(row, dict) else row) for row in rows))
    ways = [way for way in (reply.get("message"), detail.get("next_action"), reply.get("next_action")) if way]
    says = next((way for way in ways if " " in way), "".join(ways[:1]).replace("_", " "))
    if inputs := reply.get("inputs"):
        says = f"{inputs}. {says}"
    if covering := (detail.get("covering") or {}).get("name"):
        says += f' "{covering}" covers it.'
    return reason, says


def _middle(row):
    box = row["box"]
    return box["x"] + box["w"] // 2, box["y"] + box["h"] // 2


class Session:
    """One page or program on its screen. Every act takes the newest view and returns the server's receipt.

    `window` is the number in the title of the window where a person can watch it and take the control.
    """

    id = window = _token = _image = _told = None

    def __init__(self, call, where, *, strict=False, log=None):
        self._call, self._where, self.strict = call, where, strict
        self._log = log or os.environ.get("STANDPOINT_SCRIPT_LOG") or os.devnull
        self._view, self._rows, self._actions = {}, [], []

    @property
    def _page(self):
        return self._view.get("surface", {}).get("kind") == "browser"

    def _take(self, reply, pictures):
        """Keep the view that came with an answer. Only one with controls and a context takes input."""
        result, carrier = reply.get("result") or {}, reply.get("successor") or reply
        view, token = carrier.get("observation") or result.get("observation") or result, carrier.get("context")
        where = result.get("next_context") or result.get("context") or reply.get("context")
        if isinstance(where, dict):
            self._where, self.id = {"context": where}, where["session_id"]
        if "frame" in view:
            self._view, self._rows = view, view.get("targets", self._rows)
            self._token = token if isinstance(token, str) and "targets" in view else None
            self._actions = (view.get("capabilities") or {}).get("actions", self._actions)
        self._image = pictures[0] if pictures else self._image
        return reply

    def _look(self, *more, include=("image", "targets"), **options):
        """One look at the screen. A page that is just changing refuses some, for two seconds at most."""
        until, reply = time.monotonic() + 2, {}
        while not reply.get("ok"):
            reply, pictures = self._call("standpoint_observe", {
                **self._where, "include": [*include, *more], **options})
            self._take(reply, pictures)
            if not reply.get("ok"):
                reason, says = _advice(reply)
                # A binding that got old brings the new one with it. Any other lost right to look is final.
                final = "message" in reply or reply["code"] == "NO_LEASE" and "next_context" not in reply["result"]
                late = time.monotonic() > until
                if late and self._human("The script goes on"):  # The page that comes back gets its two seconds too.
                    late, until = False, time.monotonic() + 2
                if final or reason == "text_changed" or late:
                    raise Refused(f"The screen cannot be read: {reason}. {says}", reason, reply)
        view = reply["result"]
        if "image" in include and not pictures and (self._image is None or not isinstance(self._call, _Server)):
            # On the line of another program the last picture may have gone to that program.
            area = {"x": 0, "y": 0, "w": view["frame"]["width"], "h": view["frame"]["height"]}
            self._take({}, self._call("standpoint_observe", {**self._where, "area": area})[1])
        return view

    def _human(self, then):
        """Whether a person has the control now, as the server says. If so, a moment passes before the answer."""
        for _ in range(5):  # A server that cannot tell yet is asked again.
            reply = self._call("standpoint_session_list", {})[0]
            if reply.get("code") != "HOLD":
                break
            time.sleep(0.2)
        mine = {"session_id": self.id, "state": "HUMAN"}.items()
        if held := any(mine <= row.items() for row in (reply.get("result") or {}).get("sessions", ())):
            self._tell(then)
            time.sleep(0.5)
        return held

    def _tell(self, then):
        if self._told != then:  # Once in a turn.
            self._told = then
            _say(f"A person has the control. {then} when they give it back.")

    def _ready(self):
        """Have a view to act on. While a person has the control, wait here until they give it back."""
        patience = {}
        while not self._token:
            self._look(**patience)
            if not self._token and self._view.get("holder") != "human":
                raise Refused("This view takes no input: " + ", ".join(self._view.get("limitations", ())), "no_input")
            if not self._token and not patience:
                patience = {"timeout_ms": 30_000}
                self._tell("The script goes on")
        self._told = None

    def _send(self, action):
        """Spend the view on one action or plan, and take the view that shows what came of it."""
        token, self._token = self._token, None
        if "steps" in action:
            tool, action = "standpoint_run", {"run_id": f"script-{time.time_ns()}", "return": "compact", **action}
        else:
            tool, action = "standpoint_propose", {"action": action, "successor_include": ["image", "targets"]}
        reply, pictures = self._call(tool, {"context": token, **action})
        asked = reply.get("request_id")
        while reply.get("code") == "ACCEPTED" or (reply.get("result") or {}).get("status") == "pending":
            reply, pictures = self._call("standpoint_wait_verify", {"original_request_id": asked, "timeout_ms": 30_000})
        return self._take(reply, pictures)

    def _act(self, act, on, action):
        """Do one act. What was proved unsent goes again from a new look, and nothing else does."""
        label = f'{act} "{on}"' if isinstance(on, str) else f"{act} at {on[0]},{on[1]}" if on else act
        with self._line(act, on) as row:
            for _ in range(3):
                self._ready()
                reply = self._send(sent := action())
                row["code"] = code = reply.get("code")
                (reason, says), inputs = _advice(reply), reply.get("inputs", "")
                delivery = (reply.get("result") or {}).get("delivery") or {}
                # A plan says in its reason that its view got old or that a person has the control.
                again = "steps" in sent and reason.startswith(("stale_", "human_"))
                if (delivery.get("status") not in (None, "not_sent") or inputs.startswith(("arrived", "unknown"))
                        or not (again or reply.get("retryable") or code == "NO_LEASE"
                                or (reply.get("data") or {}).get("next_action") == "observe_again")):
                    break
            if code not in ("SETTLED", "COMPLETED"):
                row["reason"] = reason
                if reason == "browser_effect_already_present":
                    pass  # The server read that the field has this text, or the list this choice.
                elif not self.strict and (code == "UNPROVED" or code == "STOPPED" and inputs.startswith("arrived")
                                          and "not sent" not in inputs and "unknown" not in inputs):
                    _unproved.append(f"{row['n']} {label}: it arrived, and no effect of it was proved ({reason}).")
                else:
                    raise Refused(f"{label}: {reason}. {says}", reason, reply)
            return reply

    @contextmanager
    def _line(self, act, on):
        """Leave the line of one act, however it ends. The act puts the `code` of its answer in it."""
        began, before, kind = time.monotonic(), self._image, "place" if on and not isinstance(on, str) else "name"
        row = {"n": next(_numbers), "act": act, kind: on, "code": "REFUSED", "reason": None}
        try:
            yield row
        except Refused as error:
            row |= {"code": row["code"] if isinstance(row["code"], str) else "REFUSED", "reason": error.reason}
            raise
        finally:
            row |= {"ms": round((time.monotonic() - began) * 1000), "changed": self._image != before}
            with open(self._log, "a", encoding="utf-8", opener=_private) as log:
                log.write(json.dumps(row, ensure_ascii=False) + "\n")

    def _named(self, name):
        """The control of this view with that name, or else the only one whose name contains it."""
        wanted = name.casefold()
        for fits in (name.__eq__, lambda one: one.casefold() == wanted, lambda one: wanted in one.casefold()):
            rows = [row for row in self._rows if fits(row["name"])]
            # Parts that only take the mouse, and words read in the picture, give way to a control.
            rows = [row for row in rows if row["source"] != "visual" and row["role"] not in (
                "draggable", "dropzone", "pointer")] or rows
            if len(rows) > 1:
                there = "; ".join('{role} "{name}" at {},{}'.format(*_middle(row), **row) for row in rows[:9])
                raise Refused(f'"{name}" is there {len(rows)} times: {there}. Say the whole name, or the place: '
                              "s.at(x, y).", "ambiguous_name")
            if rows:
                return rows[0]

    def _find(self, name, *, far=True):
        """Look for a control as a person does: here, and if the page has a word of it, to its end and its start."""
        if row := self._named(name):
            return row
        self._look()
        self._ready()
        outside = "outside_view" in self._view
        if far and outside and not self._named(name):
            text = self.text().casefold()
            far = any(word in text for word in re.findall(r"\w{3,}", name.casefold()))
        step = max(1, (self._view["frame"]["height"] - 200) // 120)  # A notch of the wheel is 120 pixels.
        for side, dy in (("below", step), ("above", -step)):
            more = far and side in self._view.get("outside_view", {})
            while more and not self._named(name):
                more = self._send({"kind": "scroll", "dy": dy}).get("code") == "SETTLED"
                self._ready()
        if row := self._named(name):
            return row
        near = ", ".join(f'"{one}"' for one in get_close_matches(name, {row["name"] for row in self._rows}, 3, 0.4))
        raise Refused(f'There is no "{name}"' + (f", only {near}" if near else "") + ". s.names() has the names, and "
                      "what has none goes by its place: s.at(x, y)." + (" The page has more: s.scroll(5)." if outside
                                                                       else ""), "unknown_name")

    def _aim(self, on, kind):
        """The action on a control: by its name where the program takes that, else by its place."""
        if isinstance(on, str):
            row = self._find(on)
            if not row["enabled"]:
                raise Refused(f'"{on}" is there but disabled. Do first what enables it.', "disabled")
            if kind == "click" and "click" in row["actions"]:
                return {"kind": "click", "target": row["id"]}
            if row.get("covered"):
                raise Refused(f'Something covers "{on}". Close that first.', "covered")
            on = _middle(row)
        return {"kind": "click_at" if kind == "click" else kind} | (dict(zip("xy", on)) if on else {})

    @staticmethod
    def at(x, y):
        return round(x), round(y)

    def click(self, on, act="click"):
        return self._act(act, on, lambda: self._aim(on, act))

    double_click = partialmethod(click, act="double_click")
    right_click = partialmethod(click, act="right_click")

    def type(self, on, text=None, *, replace=True):
        if text is None:
            on, text = None, on
        if isinstance(on, str) and self._page:
            return self._act("type", on, lambda: {
                "kind": "type", "target": self._find(on)["id"], "text": text, "replace": replace})
        typed = {"kind": "type_visible", "text": text}
        if on is not None:
            try:  # In one plan, so that the text stays out if the press went beside the field and changed nothing.
                return self._act("type", on, lambda: {"timeout_ms": 50_000, "steps": [self._aim(on, "click"), typed]})
            except Refused as error:
                if error.reason != "region_change_unproved" or not self._has_keyboard(on, error.receipt):
                    raise
        return self._act("type", None, lambda: typed)

    def _has_keyboard(self, on, reply):
        """Whether the view after a press has the keyboard in the pressed field. Then it was there before.

        A plan goes on by itself only where a caret blinks on the pressed line. Some never do, or stop after a while."""
        if "not sent 1 " not in reply.get("inputs", "") or not reply.get("successor"):
            return False
        if isinstance(on, str):
            try:
                row = self._named(on)
            except Refused:
                return False
            if row is None:
                return False
            on = _middle(row)
        x, y = on
        fields = [row["box"] for row in self._rows if row["focused"] and "type" in row["actions"]]
        return any(0 <= x - box["x"] < box["w"] and 0 <= y - box["y"] < box["h"] for box in fields)

    def choose(self, on, option):
        def action():
            nonlocal row
            row = self._find(on) if isinstance(on, str) else {}
            return {"kind": "type", "target": row["id"], "text": option} if "select" in row else self._aim(on, "click")

        row = {}
        receipt = self._act("choose", on, action)
        return receipt if "select" in row else self.click(option)

    def key(self, keys, times=1):
        # A page reads back what a key did to its fields. In a program the picture proves more.
        return self._act("key", keys, lambda: {
            "kind": "key" if self._page and "key" in self._actions else "key_visible", "keysym": keys,
            **({"count": times} if times > 1 else {})})

    def scroll(self, dy=0, dx=0, on=None):
        return self._act("scroll", on, lambda: self._aim(on, "scroll") | {"dy": dy, "dx": dx})

    def drag(self, on, to):
        def place(end):
            x, y = _middle(self._find(end)) if isinstance(end, str) else end
            return {"x": x, "y": y}

        return self._act("drag", on, lambda: {"kind": "drag", "from": place(on), "to": place(to)})

    def hold(self, on=None, ms=500, **more):
        return self._act("hold", on, lambda: self._aim(on, "hold") | {"ms": ms, **more})

    def run(self, steps, seconds=30):
        """Send a plan in one call. Each step is an action of the server, and its `target` is a name in view."""
        return self._act("run", None, lambda: {"timeout_ms": round(seconds * 1000), "steps": [
            step | {"target": self._find(step["target"], far=False)["id"]}
            if isinstance(step.get("target"), str) else step for step in steps]})

    def wait(self, words, seconds=30, *, gone=False):
        with self._line("wait", words) as row:
            until = time.monotonic() + max(seconds, 1)  # A look takes its own time.
            while row["code"] != "OK":
                if time.monotonic() > until:
                    raise Refused(f'"{words}" is {"still" if gone else "not"} on the screen after {seconds} s. '
                                  "s.text() and s.picture() show what is.", "wait_unmet")
                try:
                    if any(words.casefold() in text.casefold() for text in self._read()) is not gone:
                        row["code"] = "OK"
                except Refused as error:  # A page that loads or writes on can refuse a look. A closed one refuses all.
                    if (error.receipt or {}).get("code", "NO_LEASE") == "NO_LEASE":
                        raise

    def _read(self):
        """The names on the screen, and the text of a page or the letters in the picture of a program."""
        more = "text" if self._page else "ocr"
        read = self._look(more).get(more) or {}
        return [row["name"] for row in self._rows] + [
            self.text() if read.get("pages", 1) > 1 else read.get("text") or ""]

    def names(self):
        self._look()
        return [Name(row) for row in self._rows if row["name"]]

    def text(self):
        if not self._page:
            return self._read()[-1]
        for left in (2, 1, 0):
            try:
                page = self._look(include=("text",))
                rest = [self._look(include=("text",), page=number)["text"] for number in range(2, page["pages"] + 1)]
                return "".join([page["text"], *rest])
            except Refused as error:  # The page wrote on between two of its parts.
                if not left or error.reason != "text_changed":
                    raise

    def windows(self):
        view = self._look()
        return view.get("windows") or view.get("tabs") or []

    def picture(self, path=None):
        global _folder
        self._look()
        if self._image is None:
            raise Refused("The screen gave no picture. Take it again.", "no_picture")
        numbered = path is None
        with _files:
            if numbered:
                if not (folder := os.environ.get("STANDPOINT_PICTURES") or _folder):
                    folder = _folder = mkdtemp(prefix="standpoint-")
                    _say(f"pictures: {folder}")
                os.makedirs(folder, mode=0o700, exist_ok=True)
                path = next(path for path in (os.path.join(folder, f"{number:03}.png") for number in count(1))
                            if not os.path.exists(path))
            with open(path, "wb", opener=_private if numbered else None) as file:
                file.write(self._image)
        return str(path)

    def close(self):
        if self in _opened:
            _opened.remove(self)
        try:
            while self._human("The session closes"):
                pass  # Each answer takes a moment.
            reply, _ = self._call("standpoint_session_close", self._where)
        finally:
            if isinstance(self._call, _Server):
                self._call.stop()
        if (reply.get("result") or {}).get("state") != "CLOSED":
            reason, says = _advice(reply)
            raise Refused(f"close: {reason}. {says}", reason, reply)
        return reply


def _open(launch, name, screen, call, **options):
    if screen and call:
        raise ValueError("screen= needs a server of its own, and this script runs on the line of another program")
    session = Session(call, {}, **options)
    with session._line("open", name) as row:
        session._call = call or _Server(screen)
        reply = session._take(*session._call("standpoint_session_open", {
            "launch": launch, "ready_include": ["image", "targets"]}))
        row["code"] = reply.get("code")
        if not reply.get("ok"):
            if not call:
                session._call.stop()
            reason, says = _advice(reply)
            raise Refused(f"open {name}: {reason}. {says}", reason, reply)
    session.window = reply["result"].get("window")
    _opened.append(session)
    if not session._view:
        session._look()
    return session


def open_page(url, *, screen=None, profile=None, strict=False, log=None, call=None):
    """Open an address or a file in a Chrome of its own. The name of a `profile` keeps its sign-ins."""
    launch = {"kind": "browser", "url": Path(url).resolve().as_uri() if os.path.exists(url) else url}
    if profile:
        launch["profile"] = {"mode": "persistent", "name": profile}
    # What follows the path can be a secret, and the name of an act is in the log.
    return _open(launch, re.split("[?#]", str(url), maxsplit=1)[0], screen, call, strict=strict, log=log)


def open_program(*argv, screen=None, strict=False, log=None, call=None):
    """Open an installed program. It starts in a folder of its own, so what is here goes with its full path."""
    program, *rest = map(str, argv)
    argv = [os.path.abspath(program) if "/" in program else program,
            *(os.path.abspath(part) if os.path.exists(part) else part for part in rest)]
    return _open({"kind": "program", "argv": argv}, program, screen, call, strict=strict, log=log)


def sessions(call=None):
    """The open sessions of this script, or of the program whose line `call` is."""
    return [row for line in ([call] if call else [session._call for session in _opened])
            for row in (line("standpoint_session_list", {})[0].get("result") or {}).get("sessions", ())]


def join(id=None, *, strict=False, log=None, call=None):
    """Go on with an open session, by its id or context, or without one with the only one there is."""
    if call is None:
        found = [session for session in _opened if id in (session.id, None)]
        if len(found) == 1:
            return found[0]
    known, where = [row["session_id"] for row in sessions(call) if "session_id" in row], {}
    if call is None or id is None and len(known) != 1:
        raise Refused(f"There is no single session {id or 'to join'}. sessions() lists them.", "unknown_session")
    if id is not None and id not in known:
        where = {"context": id}
    elif len(known) > 1:  # Without a binding the server names those of all, and looks at none.
        rows = call("standpoint_observe", {"include": ["image"]})[0]["result"]["sessions"]
        where = {"context": next(row["context"] for row in rows if row["session_id"] == id)}
    session = Session(call, where, strict=strict, log=log)
    session._look(detail="full")  # A line tells the capabilities of a session once. This asks for them again.
    return session


def play(source, file="<script>", *, session=None, **options):
    """Run the text of a script. With `call`, on the line of another program, whose session is its `s`.

    `call(tool, arguments)` sends one tool call of MCP and returns its JSON reply and the PNG files in it.
    """
    call, code = options.get("call"), compile(source, file, "exec")
    if call is not None:  # Two scripts can share a line. By an object of its own each knows what it opened.
        call = options["call"] = partial(call)
    names = {name: partial(globals()[name], **options) for name in ("open_page", "open_program", "join")}
    names |= {"__name__": "__main__", "__file__": file, "Refused": Refused, "sessions": partial(sessions, call)}
    if call is None:
        return exec(code, names)
    names["s"] = join(session, **options)
    try:
        exec(code, names)
    except Exception:
        _finish(True, names["s"], call=call)
        raise
    finally:
        _finish(False, call=call)


def main(file, arguments=()):
    """The command: run a file, or the standard input for `-`, as Python does."""
    source = sys.stdin.read() if file == "-" else Path(file).read_text(encoding="utf-8")
    sys.argv, name = [file, *arguments], "<stdin>" if file == "-" else file
    sys.path.insert(0, os.path.dirname(os.path.abspath(file)))
    linecache.cache[name] = len(source), None, source.splitlines(True), name
    if ".sp-mcp-" in os.environ.get("HOME", ""):  # The installed command has a home for its server. A script has yours.
        os.environ["HOME"] = pwd.getpwuid(os.getuid()).pw_dir
        for variable in ("CACHE_HOME", "CONFIG_HOME", "DATA_HOME", "STATE_HOME", "RUNTIME_DIR"):
            os.environ.pop(f"XDG_{variable}", None)
    try:
        play(source, name)
    except Exception as error:
        sys.last_value, told = error, traceback.TracebackException.from_exception(error)
        for part in filter(None, (told, told.__cause__, told.__context__)):
            part.stack = traceback.StackSummary.from_list([row for row in part.stack if row.filename != __file__])
        _say("".join(told.format()).rstrip())
        return 1
    return 0


def _finish(failed, *joined, call=None):
    """Leave the last picture of a script that failed, close what it opened, and name what was not proved."""
    for session in (*joined, *(one for one in _opened if call is None or one._call is call)):
        picture = [lambda: _say(f"the screen at the end: {session.picture()}")] * failed
        for last in picture + [session.close] * (session in _opened):
            try:
                last()
            except Exception as error:  # Whatever the picture does, the session is closed.
                _say(error)
    while _unproved:
        _say(_unproved.pop(0))


def _leave():
    _finish(failed := hasattr(sys, "last_value"))
    if _folder and not failed:
        shutil.rmtree(_folder, ignore_errors=True)


atexit.register(_leave)
