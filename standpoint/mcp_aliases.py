"""Translate only the MCP fields that carry reusable names."""

from collections import Counter, OrderedDict
from contextvars import ContextVar
from copy import deepcopy
from dataclasses import dataclass
from difflib import SequenceMatcher
import re
from secrets import choice, randbits, token_hex, token_urlsafe
from string import ascii_lowercase


semantic_view = ContextVar("semantic_view", default=False)
_LIMIT = 16_384
_BINDING = dict(session_id="s", observation_id="o", frame_id="f")
_ACTION = dict(target="t", element_id="t", mark_id="t")
_LOCATOR = {"id": "t", "relation": {"anchor": {"id": "t"}}}
_PREDICATE = {"target": _LOCATOR}
_STEP = dict(target=_LOCATOR, target_id="t", precondition=_PREDICATE,
             wait_until=_PREDICATE | dict(container=_LOCATOR, state=_PREDICATE))
_ARGS = _BINDING | dict(context="c", action=_ACTION, cursor="p", container=_LOCATOR,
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
    if tool in SLIM_TOOLS - {"standpoint_session_close"}:
        options["view"] = {"enum": ["changes", "full"], "description":
                           "Use changes with the last applied view.seq as base. Full replaces the table."}
        options["base"] = {"type": "integer", "minimum": 0}
    if tool == "standpoint_observe":
        options["marks"] = {"type": "boolean", "description": "Include unnamed visual marks in targets."}
        options["find"] = {"type": "string", "minLength": 1, "description":
                           "Return up to five controls whose names contain this text, ignoring case."}
        options["role"] = {"type": "string", "minLength": 1, "description": "Restrict find to this role."}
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
              "standpoint_observe": {"context": "c", "cursor": "p"}, "standpoint_run": {"run_id": "r"}}.get(tool)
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


@dataclass
class _Table:
    scope: tuple
    observation: str
    token: str | None
    seq: int
    names: dict
    issued: dict
    rows: dict
    complete: bool


class Aliases:
    def __init__(self):
        self.tag = "".join(choice(ascii_lowercase) for _ in range(3))
        self.counter = 0
        self.by_name = OrderedDict()
        self.by_alias = {}
        self.capabilities = OrderedDict()
        self.tables = OrderedDict()
        self.seq = randbits(48)
        self.dispatcher = None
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
        fields = _RUN_ARGS if tool == "standpoint_run" else _ARGS
        if tool == "standpoint_observe":
            fields = fields | {"target": "t"}
        args = _translate(value, fields, self._expand)
        if tool in {"standpoint_propose", "standpoint_run", "standpoint_watch", "standpoint_observe"}:
            return self.expand(args, fields, observe=tool == "standpoint_observe" and "target" not in args)
        return args

    def expand(self, arguments, fields=_ARGS, *, observe=False):
        from standpoint.protocol import InvalidRequest

        token = None if observe else arguments.get("context")
        base = arguments.get("base")
        check_base = isinstance(token, str) and type(base) is int and base >= 0
        dispatcher = self.dispatcher
        issued = {}

        def resolve(kind, value):
            if kind != "t" or not re.fullmatch(_pattern("d"), value):
                return value
            if value in issued:
                return issued[value]
            raise InvalidRequest(-32602, "/context", "stale_target", "a target from this context", "observe_again")

        if self.tables and (isinstance(token, str) or observe and "container" in arguments):
            with dispatcher._contexts_lock, dispatcher.lock:
                # Observe reads the current session's pane without taking a grant.
                if observe:
                    session = arguments.get("session_id")
                    if "session_id" not in arguments and len(dispatcher.sessions) == 1:
                        session = next(iter(dispatcher.sessions))
                else:
                    session = next((sid for sid, table in self.tables.items() if table.token == token), None)
                table = self.tables.get(session) if isinstance(session, str) else None
                actor = dispatcher.sessions.get(session) if table else None
                if (actor is not None and table.token is not None and dispatcher._session_tokens.get(session) == table.token
                        and getattr(actor.observation, "identity", None) == table.observation
                        and (not check_base or base == table.seq)):
                    issued = table.issued
                    return _translate(arguments, fields, resolve)
        if check_base:
            raise InvalidRequest(-32602, "/base", "stale_view", "the latest applied view.seq", "observe_again")
        return _translate(arguments, fields, resolve)

    def reset(self):
        self.tables.clear()
        self.capabilities.clear()

    def semantic(self, tool, args):
        if (tool not in SLIM_TOOLS or tool == "standpoint_session_close" or args.get("detail") == "full"
                or args.get("marks") or args.keys() & {"cursor", "area", "areas"}):
            return False
        include = args.get("include", args.get("successor_include", args.get("ready_include")))
        if include is not None and include != ["targets"]:
            return False
        return ("view" in args or "base" in args or "find" in args or getattr(self.dispatcher, "machine", False) is True
                or tool == "standpoint_propose" and isinstance(args.get("context"), str)
                and any(t.token == args["context"] for t in self.tables.values()))

    def project(self, reply, arguments):
        """Publish only the named projection, and only against a base the reader applied."""
        if not self.tables and not semantic_view.get() and "find" not in arguments:
            return reply
        envelope = reply.get("successor", reply)
        parent = envelope.get("result", envelope)
        observed = parent.get("observation", parent)
        if not isinstance(observed, dict) or "targets" not in observed:
            return reply
        rows = observed["targets"]
        if "find" in arguments:
            word, role = arguments["find"].casefold(), arguments.get("role")
            reply["matches"] = [row for row in rows if word in row["name"].casefold()
                                and (not role or row["role"] == role)][:5]
            if semantic_view.get():
                del observed["targets"]
        if "observation_id" not in observed or "session_id" not in observed:
            return reply
        session = self._expand("s", observed["session_id"])
        if observed.get("surface", {}).get("kind") not in (None, "program", "browser"):
            self.tables.pop(session, None)
            observed["targets"] = rows
            return reply
        oid = self._expand("o", observed["observation_id"])
        context = envelope.get("context")
        token = self._expand("c", context) if isinstance(context, str) else None
        dispatcher = self.dispatcher
        if not hasattr(dispatcher, "_contexts_lock") or not hasattr(dispatcher, "sessions"):
            # A bound lane without a native lifetime can only offer a replacement.
            if (semantic_view.get() and "find" not in arguments
                    and all(row.get("source") in {"cdp", "atspi"} for row in rows)):
                self.seq += 1
                envelope["view"] = dict(base=None, seq=self.seq, put=observed.pop("targets"), drop=[])
            return reply
        with dispatcher._contexts_lock, dispatcher.lock:
            actor = dispatcher.sessions.get(session)
            if getattr(actor, "kind", None) not in (None, "program", "browser"):
                self.tables.pop(session, None)
                observed["targets"] = rows
                return reply
            live = getattr(actor, "observation", None)
            if live is None or live.identity != oid or dispatcher._session_tokens.get(session) != token:
                return reply
            old = self.tables.get(session)
            if not semantic_view.get() or "find" in arguments:
                if old and old.observation != oid:
                    del self.tables[session]
                return reply
            if (any(row.get("source") not in {"cdp", "atspi"} for row in rows) or len(rows) > _LIMIT
                    or not getattr(actor, "lease", None)):
                self.tables.pop(session, None)
                return reply
            scope = (id(actor), actor.lease.authority_epoch, live.document_id,
                     observed.get("surface", {}).get("window_id"))
            keys = getattr(live, "view_keys", {})
            targets = [self._expand("t", row["id"]) for row in rows]
            counts = Counter(key for key in keys.values() if isinstance(key, str))
            complete = not (token is None or observed.get("targets_omitted") or envelope.get("next_cursor")
                            or observed.get("ax_readiness", "ready") != "ready"
                            or observed.get("ax_coverage", {}).get("status", "complete") != "complete"
                            or {"browser_targets_truncated", "ax_click_budget_omitted", "ax_click_inventory_changed",
                                "ax_tree_cut", "window_beyond_screen"}.intersection(observed.get("limitations", ())))
            if old and old.observation == oid:
                table, base = old, None
            else:
                continuous = old and old.scope == scope and old.complete and complete
                reset = arguments.get("view") == "full" or any(
                    key in arguments for key in ("include", "successor_include", "ready_include"))
                base = old if continuous and arguments.get("base") == old.seq and not reset else None
                self.seq += 1
                table = _Table(scope, oid, token, self.seq, {}, {}, {}, complete)
                for target, row in zip(targets, rows):
                    key = keys.get(target)
                    known = isinstance(key, str) and key and counts[key] == 1
                    name = old.names.get(key) if continuous and known else None
                    if name is None:
                        self.counter += 1
                        name = f"d{self.tag}{self.counter}"
                    if known:
                        table.names[key] = name
                    table.issued[name] = target
                    table.rows[name] = row | {"id": name}
                self.tables[session] = table
                self.tables.move_to_end(session)
                if len(self.tables) > 16:
                    self.tables.popitem(last=False)
        # GTK click refusals include frame-local IDs. Keep each warning
        # outside the patch, addressed to the row the reader actually sees.
        if observed.get("limitations"):
            names = {target: name for name, target in table.issued.items()}
            observed["limitations"] = [
                reason + sep + names.get(target, target)
                for reason, sep, target in (item.rpartition(":") for item in observed["limitations"])
            ]
        previous = base.rows if base else {}
        envelope["view"] = dict(base=base.seq if base else None, seq=table.seq,
                                put=[row for key, row in table.rows.items() if previous.get(key) != row],
                                drop=[key for key in previous if key not in table.rows])
        del observed["targets"]
        return reply

    def candidates(self, reply, arguments):
        """Suggest only controls shown to this reader, never the actor's hidden inventory."""
        result = reply["result"]
        if result.get("reason") not in {"ambiguous_target", "relation_unproved", "invalid_anchor",
                                       "stale_target", "stale_browser_target", "ax_target_missing", "look_first"}:
            return
        index, steps = result.get("stop_index", 0), arguments.get("steps", ())
        if not steps or type(index) is not int or not 0 <= index < len(steps):
            return
        target = steps[index].get("target")
        query = target.get("relation", {}) if isinstance(target, dict) else {}
        token = reply.get("successor", {}).get("context")
        token = self._expand("c", token) if isinstance(token, str) else arguments.get("context")
        table = next((t for t in self.tables.values() if token and t.token == token), None)
        observation = reply.get("successor", result).get("observation", {})
        rows = table.rows.values() if table else observation.get("targets", ())
        if rows and query.get("name"):
            word = query["name"].casefold()

            def distance(row):
                return row["role"] != query.get("role"), -SequenceMatcher(None, word, row["name"].casefold()).ratio()

            reply["candidates"] = sorted(rows, key=distance)[:5]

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
