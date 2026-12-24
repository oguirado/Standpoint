"""Translate only the MCP fields that carry reusable names."""

from collections import OrderedDict
from copy import deepcopy
import re
from secrets import choice, token_hex, token_urlsafe
from string import ascii_lowercase


_LIMIT = 16_384
_BINDING = dict(session_id="s", observation_id="o", frame_id="f")
_ACTION = dict(target="t", element_id="t", mark_id="t")
_LOCATOR = {"id": "t", "relation": {"anchor": {"id": "t"}}}
_PREDICATE = {"target": _LOCATOR}
_STEP = dict(target=_LOCATOR, target_id="t", precondition=_PREDICATE,
             wait_until=_PREDICATE | dict(container=_LOCATOR, state=_PREDICATE))
_ARGS = _BINDING | dict(context="c", action=_ACTION, cursor="p", container="t",
                        decision=dict(observation="o", action=_ACTION))
_RUN_ARGS = dict(context="c", run_id="r", steps=[_STEP])
_VIEW = _BINDING | dict(context="c", frame={"id": "f"}, targets=[{"id": "t"}],
                        structure={"nodes": [{"id": "t"}]}, text=_BINDING)
_OFFER = dict(context="c", next_cursor="p", observation=_VIEW)
_COVERING = {"covering": {"targets": ["t"]}}
_RESULT = _VIEW | _OFFER | _COVERING | dict(next_context="c", run_id="r", sessions=[_BINDING | {"context": "c"}],
                                           run={"serial_sessions": ["s"]}, step_correction={"step": _STEP})
_CORRECTION = {"send_instead": {"arguments": _ARGS}}
_REPLY = _OFFER | _CORRECTION | dict(result=_RESULT, successor=_OFFER, error_detail=_COVERING)
SLIM_TOOLS = {"standpoint_session_open", "standpoint_observe", "standpoint_propose",
              "standpoint_wait_verify", "standpoint_run", "standpoint_session_close"}


def reply_options(tool):
    options = {"detail": {"enum": ["full"], "description": "Include the full diagnostic reply."}}
    if tool == "standpoint_observe":
        options["marks"] = {"type": "boolean", "description": "Include unnamed visual marks in targets."}
    return options if tool in SLIM_TOOLS else {}


def _advertise_reply_options(tool, schema):
    options = reply_options(tool)
    if not options:
        return schema

    def extend(form):
        if "properties" in form or form.get("unevaluatedProperties") is False:
            return form | {"properties": form.get("properties", {}) | options}
        return form | {"oneOf": [extend(branch) for branch in form["oneOf"]]}

    if tool == "standpoint_run":
        # Advertise both execute and rejoin without adding fields to native Run requests.
        return schema | {"$defs": schema["$defs"] | {mode: extend(schema["$defs"][mode])
                                                     for mode in ("Execute", "Rejoin")}}
    return extend(schema)


def _pattern(kind):
    # The Run sigil reserves a spelling outside the grammar of client-chosen run IDs.
    return kind + r"[a-z]{3}[0-9]+" + ("~" if kind == "r" else "")


def is_run_alias(value):
    return isinstance(value, str) and re.fullmatch(_pattern("r"), value) is not None


def advertised_schema(tool, schema):
    fields = {"standpoint_propose": {"context": "c"}, "standpoint_session_close": {"context": "c"},
              "standpoint_observe": {"cursor": "p"}, "standpoint_run": {"run_id": "r"}}.get(tool)
    if fields is None:
        return _advertise_reply_options(tool, schema)

    def project(node):
        if isinstance(node, dict):
            return {key: ({"anyOf": [value, {"type": "string", "pattern": "^" + _pattern(fields[key])
                                            + r"(?![\s\S])"}]} if key in fields else project(value))
                    for key, value in node.items()}
        return [project(value) for value in node] if isinstance(node, list) else node

    return _advertise_reply_options(tool, project(schema))


def _translate(value, fields, name):
    if fields == "c" and isinstance(value, dict):
        fields = _BINDING
    if isinstance(fields, dict) and isinstance(value, dict):
        return value | {key: _translate(value[key], field, name) for key, field in fields.items() if key in value}
    if isinstance(fields, list) and isinstance(value, list):
        return [_translate(item, fields[0], name) for item in value]
    if isinstance(fields, str) and isinstance(value, str):
        return name(fields, value)
    if fields is _LOCATOR and isinstance(value, str):
        return name("t", value)  # Compact Run steps use a bare ID.
    return value


class Aliases:
    def __init__(self):
        self.tag = "".join(choice(ascii_lowercase) for _ in range(3))
        self.counter = 0
        self.by_name = OrderedDict()
        self.by_alias = {}
        self.capabilities = OrderedDict()
        self.unissued = {"c": token_urlsafe(32), "p": token_hex(16)}

    def _shorten(self, kind, value):
        if len(value) <= 20:
            return value
        key = kind, value
        if key in self.by_name:
            self.by_name.move_to_end(key)
            return self.by_name[key]
        self.counter += 1
        alias = f"{kind}{self.tag}{self.counter}" + ("~" if kind == "r" else "")
        self.by_name[key], self.by_alias[alias] = alias, key
        if len(self.by_name) > _LIMIT:
            _, expired = self.by_name.popitem(last=False)
            del self.by_alias[expired]
        return alias

    def _expand(self, kind, value):
        key = self.by_alias.get(value)
        if key is not None and key[0] == kind:
            self.by_name.move_to_end(key)
            return key[1]
        # These fields validate syntax before checking whether the name was issued.
        unissued = self.unissued.get(kind)
        if (unissued is not None and (kind != "c" or len(value) != len(unissued))
                and re.fullmatch(_pattern(kind), value)):
            return unissued
        return value

    def arguments(self, tool, value):
        return _translate(value, _RUN_ARGS if tool == "standpoint_run" else _ARGS, self._expand)

    def correction_arguments(self, value):
        # A refused call may use the observation ID where it needed the context.
        return _translate(value, {"context": "o"}, self._expand)

    def reply(self, value):
        return _translate(value, _REPLY, self._shorten)

    def repeated_capabilities(self, session, value):
        same = self.capabilities.get(session) == value
        self.capabilities[session] = deepcopy(value)
        self.capabilities.move_to_end(session)
        if len(self.capabilities) > _LIMIT:
            self.capabilities.popitem(last=False)
        return same

    def error(self, value):
        return _translate(value, _CORRECTION, self._shorten)
