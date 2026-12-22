# standpoint/coordinator.py, lines 1 to 655, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/coordinator.py

```text
1: """Private stdio transport authority and serialized native session lifecycles."""
2: 
3: from collections import Counter, deque
4: from collections.abc import Mapping
5: from concurrent.futures import FIRST_COMPLETED, Future, TimeoutError, wait
6: from contextlib import ExitStack, closing, contextmanager, nullcontext
7: from contextvars import copy_context
8: from copy import deepcopy
9: from dataclasses import dataclass, replace
10: from functools import partial
11: from hashlib import sha256
12: import json
13: import math
14: import os
15: from pathlib import Path
16: from queue import SimpleQueue
17: import re
18: from select import POLLIN, poll
19: import shutil
20: import sqlite3
21: import stat
22: import sys
23: from threading import Event, Lock, RLock, Thread, Timer, get_ident
24: import time
25: from types import SimpleNamespace
26: from tempfile import mkdtemp
27: from uuid import uuid4
28: 
29: from contracts import wire
30: from standpoint.computer_use import (
31:     SurfaceView, _prepare, _program_window, _proposal_digest, _same_drawable, _visual_strokes,
32:     cancel_frame, cancel_native_frame, describe_native_frame, native_status, validate_proposal_reply,
33: )
34: from standpoint.control import (
35:     BOUND, CAPABILITIES, LAUNCH_LIST, OBSERVE, OBSERVATION_SCHEMAS, PROPOSE, RECEIVER_OBSERVATION, SESSION, SESSION_CLOSE,
36:     SESSION_LIST, SESSION_OPEN, SESSION_RESUME, WAIT_VERIFY, ControlLease, Dispatcher, LaneIdentity, Outcome,
37:     RequestStore, _OBSERVATION_EXPIRY, _hold, _opaque_proposal_refusal, _past_result, _reply as _control_reply,
38:     _request_scale, _transient_context_read, _unbound, _unsent_refusal, _without_view, canonical,
39: )
40: from standpoint.decision_source import SuppliedDecision
41: from standpoint.effects import (
42:     _EffectProof, TextSample, box_in_bounds, crop_sha256, delivery_evidence, exact_edit, text_effect, verification_result,
43: )
44: from standpoint.protocol import (
45:     REQUEST, RUN, RUN_INPUT, RUN_TOOL, InvalidRequest, OperationRegistry, RunOperation, _CONTRACTS, _ENVELOPE,
46:     _canonical_op, _schema_key, clipboard_action, negotiated_run, program_ax_state, remedy,
47:     validate, validate_run, visual_text,
48: )
49: from standpoint.observation import (
50:     BROWSER_FIRST_PAINT_PENDING, BROWSER_VISUAL_PENDING, CLICK_AT_FALLBACK, CLIPBOARD_EFFECTS, DESCRIPTION_LIMIT,
51:     POINTER_ACTIONS, RASTER_ACTIONS,
52:     SCHEMA as OBSERVATION_SCHEMA, TARGET_PAGE_SCHEMA, TEXT_PAGE_SCHEMA, TEXT_RECEIVER_EFFECTS, TEXT_RECEIVER_LIMITS,
53:     ObservationEvidence,
54:     compact_browser_tabs, observation_expiry, observation_remaining_ns, public_observation,
55:     public_target, _edit_witness, _program_witness, _read_program_witness,
56: )
57: from standpoint.discovery import BrowserInventory, InvalidCursor, PreparedVmInventory, ProgramInventory, _account_root
58: from standpoint.prepared_vm import (
59:     PreparedVmError, PreparedVmHandle, _NativeSerial, _SerialConsole, _registration, serial_action_allowed, serial_provider,
60: )
61: from standpoint.program import (
62:     LaunchUnavailable, ParentDeadline, ProgramActionRefused, ProgramControls, _EDITOR_STARTUP_SECONDS,
63:     _PROGRAM_REFUSALS, _RESIDENT_PROGRAM_REFUSALS,
64:     WINDOW_CHANGED, _editor_startup_limitation, _dispatch_span, _dispatch_trace, _editor_startup_unready,
65:     _focused_filename, _process_stat, _save_as_enter_focus, _save_as_window, _save_delta,
66:     _execute_edit, bounded_child, open_program, program_interaction,
67:     program_reply, program_window, program_window_key, select_program_window, startup_successor, window_receipt,
68: )
69: from standpoint.runtime_identity import NativeRuntimeError
70: from standpoint.session import DisplayRangeExhausted, LaunchPrerequisiteError, digest, json_bytes, require
71: 
72: 
73: FACADE_SECONDS = 15
74: _SHUTDOWN_SECONDS = 30
75: MAX_OPEN_SESSIONS = 16
76: # A connection can replay its last 256 admitted request IDs. A trim batch may retain
77: # older replies briefly. In-flight work and the live open/current proposal stay pinned.
78: _REPLAY_REQUESTS = 256
79: _JOURNAL_BATCH = 32
80: _EVIDENCE_NAME = re.compile(r"[a-f0-9]{64}\.(?:json|png)")
81: _TRANSPORT_NAME = re.compile(r"transport-[a-f0-9]{32}")
82: _TRANSPORT_OWNER = "transport-owner.json"
83: _TRANSPORT_SHUTDOWN = "transport-shutdown.json"
84: _TRANSPORT_DATABASE = "requests.sqlite"
85: _TRANSPORT_DB_FILES = frozenset({_TRANSPORT_DATABASE, _TRANSPORT_DATABASE + "-wal", _TRANSPORT_DATABASE + "-shm"})
86: _REVALIDATION_RESERVE = 1.0
87: _ORIGINAL_OPERATIONS = {SESSION_OPEN, OBSERVE, PROPOSE, SESSION_RESUME, SESSION_CLOSE}
88: _TIMEOUT = {"type": "integer", "minimum": 0, "maximum": 30000}
89: _OCR_LANGUAGES = {
90:     "type": "array", "minItems": 1, "maxItems": 4, "uniqueItems": True,
91:     "description": "Ordered Tesseract language IDs. Omit to use the installed defaults.",
92:     "items": {"type": "string", "pattern": r"^(?!(?:osd|equ)(?![\s\S]))[a-z]{3}(?:_[a-z]{2,5}){0,2}(?![\s\S])"},
93: }
94: _REGION_KEYS = ("x", "y", "w", "h")
95: # Click roles the native Program inventory publishes (atspi.rs click_role).
96: _SUCCESSOR_CLICK_ROLES = frozenset({"button", "togglebutton", "menuitem", "row"})
97: _REGION = _CONTRACTS.resolve({"$ref": "decision-v1.schema.json#/$defs/Region"})
98: _POINT = _CONTRACTS.resolve({"$ref": "decision-v1.schema.json#/$defs/Point"})
99: _SCROLL_DELTA = _CONTRACTS.resolve({"$ref": "decision-v1.schema.json#/$defs/ScrollDelta"})
100: _VISUAL_TEXT = _CONTRACTS.resolve({"$ref": "decision-v1.schema.json#/$defs/VisualText"})
101: _VISUAL_KEYSYM = _CONTRACTS.resolve({"$ref": "decision-v1.schema.json#/$defs/VisualKeysym"})
102: _ID = _CONTRACTS.resolve({"$ref": "#/$defs/Id"})
103: # A dynamic observe reads Browser text against the current view instead of taking a new one.
104: _TEXT_FIELDS = {
105:     "container": _ID | {
106:         "description": 'With include ["text"], the ID of a target of the current view inside the pane to read. '
107:                        "The pane is the container of the Run page waits. Omit it for the whole page."},
108:     "page": {"type": "integer", "minimum": 1, "maximum": 4096, "description":
109:              'With include ["text"], the page of the text, from 1. Page 1 starts a reading. Any later page ends it '
110:              "with text_changed if the text is no longer the one that page 1 had."},
111: }
112: _TEXT_ROOM_SECONDS = .5
113: _VIEW_FIELDS = ("include", "ocr_languages", *_TEXT_FIELDS)
114: _DRAWABLE_KEYS = ("host", "session", "xid", "pid", "start_time")
115: _WINDOW_KEYS = (*_DRAWABLE_KEYS, "geometry_epoch", "width", "height")
116: _FRAME_KEYS = (*_WINDOW_KEYS, "frame_id", "sequence", "sha256", "control_epoch")
117: _WINDOW_SHORTCUTS = ("ctrl+n", "ctrl+shift+n")
118: _CONTROL_WAKE_SPANS = {"ax_control_probe", "ax_control_event", "ax_control_fallback"}
119: _SUCCESSOR_RECAPTURE_S = 2.0
120: _PROGRAM_BUSY_RETRY_SECONDS = 1.5
121: _PROGRAM_BUSY_PAUSE = 0.02
122: # The private V1 shadow of legacy semantic clicks. The profile is off: an
123: # observation never reaches a reply, the request journal or published evidence.
124: _SHADOW_SCHEMA = "standpoint.legacy.shadow/v1"
125: _SHADOW_FACTS = frozenset({"region", "cold_sha256", "pressed_sha256", "hover", "cold_ns", "pressed_ns", "ack_ns"})
126: _SHADOW_PIXELS = 1 << 18
127: _SHADOW_RUNS = 1024
128: _SHADOW_LEDGER = 64
129: _SHADOW_FOCUS_PAD = 8
130: _SHADOW_EXTRA_SAMPLES = 8
131: # AT-SPI CHECKED, EXPANDED and SELECTED. Pointer motion alone can set SELECTED on a menu item.
132: _AX_CHECKED, _AX_EXPANDED, _AX_SELECTED = 1 << 4, 1 << 10, 1 << 23
133: # A Lab observer may supply extra raw samples of the same action here as
134: # (metadata, rgb, begin_ns) rows. A release has none and takes no extra capture.
135: _LEGACY_SHADOW_SAMPLER = None
136: # The observer's sample clock is CLOCK_MONOTONIC, as the native ACK clock is.
137: _shadow_clock, _shadow_cost_clock = time.monotonic_ns, time.perf_counter_ns
138: _NEXT_ACTION = {
139:     "ACCEPTED": "wait_original", "HOLD": "wait_original", "REQUEST_ID_CONFLICT": "reconcile_request",
140:     "STALE_FRAME": "observe", "STALE_WINDOW": "observe",
141:     "UNSUPPORTED_CAPABILITY": "inspect_actions", "NO_LEASE": "inspect_session",
142:     "UNPROVED": "inspect_session", "INPUT_UNCERTAIN": "inspect_session", "UNCERTAIN_OUTCOME": "inspect_session",
143: }
144: 
145: 
146: def _caret_content_sha256(rgb, width, box, caret):
147:     x, y, w, h = box
148:     cx, cy, cw, ch = caret
149:     hashed = sha256()
150:     view = memoryview(rgb)
151:     zeros = bytes(cw * 3)
152:     for row in range(h):
153:         offset = ((y + row) * width + x) * 3
154:         pixels = view[offset:offset + w * 3]
155:         if cy <= row < cy + ch:
156:             hashed.update(pixels[:cx * 3])
157:             hashed.update(zeros)
158:             hashed.update(pixels[(cx + cw) * 3:])
159:         else:
160:             hashed.update(pixels)
161:     return hashed.hexdigest()
162: 
163: 
164: def _reason(value, fallback):
165:     return value if isinstance(value, str) and re.fullmatch(r"[a-z][a-z0-9]*(?:_[a-z0-9]+)*", value) else fallback
166: 
167: 
168: @contextmanager
169: def _program_exit_wake(window):
170:     """Keep the original modal process pinned across delivery and exit."""
171:     fd = None
172:     try:
173:         _, pid, birth = window.drawable
174:         _process_stat(pid, birth)
175:         fd = os.pidfd_open(pid)
176:         _process_stat(pid, birth)
177:         ready = poll()
178:         ready.register(fd, POLLIN)
179:     except (AttributeError, OSError, ValueError):
180:         ready = None
181:     try:
182:         yield ready
183:     finally:
184:         if fd is not None:
185:             os.close(fd)
186: 
187: 
188: def _with_error_detail(reply, supplied=None):
189:     code = reply["code"]
190:     if reply["ok"] and code in {"OK", "SETTLED", "ACCEPTED"}:
191:         return reply
192:     detail = dict(supplied or reply.get("error_detail") or {})
193:     delivery = reply["result"].get("delivery") or {}
194:     detail.setdefault("stage", reply["op"])
195:     fallback = _reason(delivery.get("reason"), code.lower())
196:     reason = detail.get("reason")
197:     named_option = (code == "REFUSED" and detail["stage"] == "browser_input"
198:                     and fallback in _BROWSER_OPTION_REFUSALS and isinstance(reason, str)
199:                     and re.fullmatch(rf'{fallback} "(?:[^"\\\x00-\x1f]|\\[a-z"\\0-9])*"', reason))
200:     detail["reason"] = reason if named_option else _reason(reason, fallback)
201:     action = _NEXT_ACTION.get(code) or (remedy(code) or {}).get("next_action", "inspect_session")
202:     if code == "UNPROVED" and "next_context" in reply["result"]:
203:         action = "observe"
204:     if detail["stage"] in {"browser_input", "browser_observe"}:
205:         action = detail.pop("next_action", reply.get("next_action", reply["result"].get("next_action", action)))
206:         return reply | {"error_detail": detail, "next_action": action}
207:     detail.setdefault("next_action", reply["result"].get("next_action", action))
208:     if (reply["op"] == SESSION_OPEN and code not in {"CANCELLED", "CLEANUP_UNPROVED", "HOLD"}
209:             and detail["next_action"] == _launch_recovery(detail["reason"])):
210:         return reply | {"error_detail": detail, "next_action": detail["next_action"]}
211:     return reply | {"error_detail": detail}
212: 
213: 
214: def _no_lease(reason, next_action="inspect_session", *, next_context=None):
215:     result = {"next_context": next_context} if next_context is not None else {}
216:     return Outcome(False, "NO_LEASE", result, error_detail={"reason": reason, "next_action": next_action})
217: 
218: 
219: def _capacity_hold(stage, reason):
220:     return _hold(stage, reason, remedy(reason)["next_action"])
221: 
222: 
223: def _reply(request, sha, outcome):
224:     reply = _control_reply(request, sha, outcome)
225:     if not outcome.ok:
226:         reply["result"].update({key: deepcopy(value) for key, value in outcome.result.items()
227:                            if key in {"proposal_id", "observation_id", "status", "delivery", "effect", "goal",
228:                                       "evidence_levels", "decision_sha256", "planner_calls", "original_request_id",
229:                                       "next_action", "next_context", "windows"}})
230:         if "next_context" in reply["result"] and "observation" in outcome.result:
231:             reply["result"]["observation"] = deepcopy(outcome.result["observation"])
232:     action = (reply["error_detail"]["next_action"] if outcome.code == "HOLD"
233:               else _NEXT_ACTION.get(outcome.code))
234:     if action is not None and (isinstance(request, _FacadeRequest) or "original_request_id" in request["args"]
235:                                or outcome.code in {"ACCEPTED", "UNPROVED", "UNSUPPORTED_CAPABILITY"}):
236:         detail = outcome.error_detail or {}
237:         reply["result"].setdefault("next_action", detail.get("next_action", action))
238:     return _with_error_detail(reply, outcome.error_detail if outcome.code != "HOLD" else None)
239: 
240: 
241: class _TimedRequest(dict):
242:     """Carry the response deadline and claim ownership outside the journaled request body."""
243: 
244:     owns_claim = False
245: 
246: 
247: class _FacadeRequest(_TimedRequest):
248:     """The rendering preference does not change the digest of a normalized action."""
249: 
250: 
251: class _FacadeRegistry(OperationRegistry):
252:     """Extend the task-free registry while the provisioned lanes keep their own contracts."""
253: 
254:     def __init__(self, handlers):
255:         super().__init__(handlers)
256:         include = deepcopy(self._operations[OBSERVE].args["properties"]["include"])
257:         optional_include = include | {"minItems": 0}
258:         for op, extra in {
259:             SESSION_OPEN: {"ready_include": optional_include, "ocr_languages": _OCR_LANGUAGES},
260:             OBSERVE: {"ocr_languages": _OCR_LANGUAGES, "include": include | {
261:                 "description": include["description"]
262:                 + ' Use ["text"] alone for the exact visible text of the current Browser view, in pages. Next to other'
263:                   ' sections, text adds page 1 of the whole page to the new view.',
264:                 "items": {"enum": [*include["items"]["enum"], "text"]},
265:                 "maxItems": include["maxItems"] + 1}} | _TEXT_FIELDS,
266:             PROPOSE: {"successor_include": optional_include},
267:             SESSION_CLOSE: {},
268:             SESSION_RESUME: {},
269:         }.items():
270:             spec = self._operations[op]
271:             args = deepcopy(spec.args)
272:             args["properties"].update(timeout_ms=_TIMEOUT, **extra)
273:             self._operations[op] = replace(spec, args=args)
274:         self._operations[OBSERVE].legacy_schema["not"] = {
275:             "required": ["cursor"], "anyOf": [{"required": [field]} for field in _VIEW_FIELDS],
276:         }
277:         spec = self._operations[PROPOSE]
278:         minimal = deepcopy(spec.minimal)
279:         minimal["properties"].update(timeout_ms=_TIMEOUT, successor_include=optional_include)
280:         actions = minimal["properties"]["action"]["oneOf"]
281:         native_actions = spec.args["properties"]["decision"]["properties"]["action"]["oneOf"]
282:         by_kind = {item["properties"]["kind"].get("const"): item for item in actions}
283:         slots = next(item for item in native_actions if item["properties"]["kind"].get("const") == "type")
284:         null_slots = {key: {"type": "null"} for key in slots["properties"]}
285:         select = {"kind": {"const": "select_window"},
286:                   "index": {"type": "integer", "minimum": 0, "maximum": (1 << 32) - 1}}
287:         actions.append(self._object(select))
288:         native_actions.append(self._object(null_slots | select))
289:         coordinate = _REGION["properties"]["x"]
290:         click_fields = {"kind": {"const": "click_at"}, "region": _REGION}
291:         actions.append({"properties": {"kind": {"const": "click_at"}}, "oneOf": [
292:             self._object(click_fields | {"x": coordinate, "y": coordinate}),
293:             self._object(click_fields | {"mark_id": by_kind["click"]["properties"]["target"]}),
294:         ]})
295:         for kind, field, underlying in (("type_visible", "text", _VISUAL_TEXT),
296:                                         ("key_visible", "keysym", _VISUAL_KEYSYM)):
297:             actions.append(self._object({"kind": {"const": kind}, field: underlying, "region": _REGION}))
298:             native_actions.append(self._object(null_slots
299:                                                | {"kind": {"const": kind}, field: underlying}))
300:         point_slots = null_slots | {"kind": {"const": "click_at"}}
301:         native_actions.append({
302:             "properties": {"kind": {"const": "click_at"}},
303:             "oneOf": [self._object(point_slots | {"x": coordinate, "y": coordinate}),
304:                       self._object(point_slots | {"element_id": by_kind["click"]["properties"]["target"]})],
305:         })
306:         for kind in POINTER_ACTIONS:
307:             fields = _POINT["properties"]
308:             if kind == "scroll":
309:                 fields = fields | {"dx": _SCROLL_DELTA, "dy": _SCROLL_DELTA}
310:             elif kind == "drag":
311:                 fields = {"from": _POINT, "to": _POINT}
312:             fields = fields | {"kind": {"const": kind}}
313:             actions.append(self._object(fields | {"region": _REGION}))
314:             native_actions.append(self._object(null_slots | fields))
315:         self._operations[PROPOSE] = replace(spec, minimal=minimal)
316:         wait = self._operations[WAIT_VERIFY]
317:         self.original = self._object({"original_request_id": _ID, "timeout_ms": _TIMEOUT}, ("original_request_id",))
318:         modern = self._object({"request_id": wait.request_id, "dry_run": {"type": "boolean"}}
319:                               | self.original["properties"], ("request_id", "dry_run", "original_request_id"))
320:         self.wait_schema = {"type": "object", "oneOf": [wait.legacy_schema, modern]}
321: 
322:     def manifest(self):
323:         manifest = super().manifest()
324:         for tool in manifest["tools"]:
325:             if self._tools[tool["name"]] == WAIT_VERIFY:
326:                 tool["inputSchema"] = deepcopy(self.wait_schema)
327:         return manifest
328: 
329:     def set_run(self, operation):
330:         if operation is None:
331:             self._tools.pop(RUN_TOOL, None)
332:             self._operations.pop(RUN, None)
333:         else:
334:             self._operations[RUN] = operation
335:             self._tools[RUN_TOOL] = RUN
336: 
337:     @property
338:     def run_capabilities(self):
339:         operation = self._operations.get(RUN)
340:         return operation.capabilities if operation is not None else None
341: 
342:     @staticmethod
343:     def _object(properties, required=None):
344:         return {"type": "object", "additionalProperties": False, "properties": properties,
345:                 "required": list(properties if required is None else required)}
346: 
347:     @staticmethod
348:     def _validate_gesture(action, path):
349:         if action["kind"] == "drag":
350:             start, end = action["from"], action["to"]
351:             if not 1 <= max(abs(start[axis] - end[axis]) for axis in ("x", "y")) <= 1024:
352:                 raise InvalidRequest(-32602, path + "/to", "out_of_bounds", "drag distance of 1 to 1024 pixels")
353:         elif action["kind"] == "scroll" and not 1 <= abs(action["dx"]) + abs(action["dy"]) <= 16:
354:             raise InvalidRequest(-32602, path + "/dy", "out_of_bounds", "sum of absolute deltas from 1 to 16")
355: 
356:     def from_raw(self, verb, envelope, identity):
357:         if verb == RUN:
358:             raise InvalidRequest(-32601)
359:         started = time.monotonic()
360:         if (isinstance(envelope, dict) and isinstance(envelope.get("args"), dict)
361:                 and "original_request_id" in envelope["args"]):
362:             validate(envelope, _ENVELOPE)
363:             if (not isinstance(verb, str) or _canonical_op(verb) != WAIT_VERIFY
364:                     or _canonical_op(envelope["op"]) != WAIT_VERIFY):
365:                 raise InvalidRequest(-32601)
366:             validate(envelope["request_id"], self._operations[WAIT_VERIFY].request_id, "/request_id")
367:             validate(envelope["context"], self._object({}), "/context")
368:             validate(envelope["args"], self.original, "/args")
369:             normalized = self._normalize(WAIT_VERIFY, envelope, identity, mcp=True)
370:         else:
371:             normalized = super().from_raw(verb, envelope, identity)
372:         if normalized["op"] == PROPOSE:
373:             self._validate_gesture(normalized["args"]["decision"]["action"], "/args/decision/action")
374:         request_type = (_FacadeRequest if normalized["op"] == OBSERVE and "labels" in normalized["args"].get("include", ())
375:                         else _TimedRequest)
376:         request = request_type(normalized)
377:         request.started = started
378:         return request
379: 
380:     def from_mcp(self, tool, params, identity, *, resolve_context=None):
381:         started = time.monotonic()
382:         op = self.mcp_operation(tool)
383:         if op == RUN:
384:             if isinstance(params, dict):
385:                 # Every other tool needs these two fields. In a run they change nothing.
386:                 params = {key: value for key, value in params.items()
387:                           if not (key == "request_id" and isinstance(value, str) or key == "dry_run" and value is False)}
388:             validate_run(params)
389:             return params
390:         if isinstance(params, dict) and op == WAIT_VERIFY and "original_request_id" in params:
391:             validate(params, self.wait_schema["oneOf"][1])
392:             request = self.from_raw(op, {"schema": REQUEST, "op": op, "context": {},
393:                                       "request_id": params["request_id"], "dry_run": params["dry_run"],
394:                                       "args": {key: params[key] for key in self.original["properties"]
395:                                                if key in params}}, identity)
396:             request.started = started
397:             return request
398:         compact = self._operations[op].compact(params)
399:         action = params.get("action") if compact else None
400:         if (isinstance(action, dict) and action.get("kind") == "type"
401:                 and isinstance(action.get("text"), str) and "\t" in action["text"]):
402:             raise InvalidRequest(-32602, "/action/text", "tab_in_text",
403:                                  "Use type_visible with an observed exact-text-multiline receiver for literal tabs")
404:         normalized = super().from_mcp(tool, params, identity, resolve_context=resolve_context)
405:         if op == PROPOSE:
406:             decision = normalized["args"]["decision"]
407:             self._validate_gesture(decision["action"], "/action")
408:             if decision["action"]["kind"] in RASTER_ACTIONS and decision["expectation"]["region"] is None:
409:                 raise InvalidRequest(-32602, "/action/region", "required", "region where the change is expected")
410:         labels = op == OBSERVE and "labels" in normalized["args"].get("include", ("labels",))
411:         request = (_FacadeRequest if compact or labels else _TimedRequest)(normalized)
412:         request.started = started
413:         return request
414: 
415:     def _normalize(self, op, envelope, identity, *, mcp=False):
416:         request = super()._normalize(op, envelope, identity, mcp=mcp)
417:         if op == OBSERVE:
418:             args = request["args"]
419:             include = args.get("include", ())
420:             if "cursor" in args:
421:                 fields, expected = _VIEW_FIELDS, "projection from the issuing view"
422:             elif list(include) == ["text"]:
423:                 fields, expected = ("ocr_languages",), 'include ["text"] alone'
424:             else:
425:                 fields, expected = () if "text" in include else _TEXT_FIELDS, 'include ["text"]'
426:             for field in fields:
427:                 if field in args:
428:                     path = "" if mcp else "/args"
429:                     raise InvalidRequest(-32602, f"{path}/{field}", "mixed_forms", expected)
430:         return request
431: 
432: 
433: def _target_noun(row):
434:     return "mark" if row["source"] == "visual" else "target"
435: 
436: 
437: def _context(lease):
438:     return {key: getattr(lease, key) for key in (*BOUND, "session_id")}
439: 
440: 
441: # A nested view carries no binding. The reply context and result.context or result.next_context bind it.
442: _VIEW_BINDINGS = frozenset({"context", "next_context"})
443: 
444: 
445: def _nested_view(reply):
446:     result = reply.get("result")
447:     view = result.get("observation") if isinstance(result, Mapping) else None
448:     if not isinstance(view, Mapping) or view.get("schema") not in OBSERVATION_SCHEMAS or _VIEW_BINDINGS.isdisjoint(view):
449:         return reply
450:     view = {key: value for key, value in view.items() if key not in _VIEW_BINDINGS}
451:     return reply | {"result": result | {"observation": view}}
452: 
453: 
454: def _original_next_action(reply, action, replace_actions):
455:     current = dict(reply)
456:     if "next_action" in reply and reply["next_action"] in replace_actions:
457:         current["next_action"] = action
458:     for key in ("result", "error_detail"):
459:         fields = reply.get(key)
460:         if fields is not None and fields.get("next_action") in replace_actions:
461:             current[key] = fields | {"next_action": action}
462:     return current
463: 
464: 
465: @dataclass(frozen=True)
466: class _ClickFeedback:
467:     """Bounded local facts of one legacy semantic click, held until its private verdict."""
468: 
469:     region: tuple[int, int, int, int]
470:     cold: bytes
471:     # Rows of (left, right) pixel runs that changed between the cold crop and the button guard.
472:     hover: dict[int, tuple[tuple[int, int], ...]]
473:     cold_sha256: str
474:     pressed_sha256: str
475:     ack_ns: int
476: 
477: 
478: @dataclass(frozen=True)
479: class _ShadowSample:
480:     """The same crop of one raw successor, copied while its capture was joined."""
481: 
482:     metadata: dict
483:     crop: bytes
484:     begin_ns: int
485:     cutoff: float
486:     timely: bool
487: 
488: 
489: def _crop(rgb, width, box):
490:     x, y, w, h = box
491:     with memoryview(rgb) as view:
492:         return b"".join(view[(row * width + x) * 3:(row * width + x + w) * 3] for row in range(y, y + h))
493: 
494: 
495: def _focus_region(box, meta):
496:     """The native focus crop of a Browser field: its box and the clipped outline margin."""
497:     x, y, w, h = (box[key] for key in _REGION_KEYS)
498:     left, top = max(x - _SHADOW_FOCUS_PAD, 0), max(y - _SHADOW_FOCUS_PAD, 0)
499:     return (left, top, min(x + w + _SHADOW_FOCUS_PAD, meta["width"]) - left,
500:             min(y + h + _SHADOW_FOCUS_PAD, meta["height"]) - top)
501: 
502: 
503: def _shadow_sample(proposal, meta, rgb, begin_ns, *, cutoff):
504:     """Copy the private observer's crop from one joined raw successor. This never raises."""
505:     feedback = getattr(proposal, "feedback", None)
506:     if not isinstance(feedback, _ClickFeedback):
507:         return
508:     try:
509:         deadline = getattr(proposal, "deadline", None)
510:         cutoff = cutoff if deadline is None else min(cutoff, deadline)
511:         proposal.sample = None
512:         if box_in_bounds(feedback.region, meta["width"], meta["height"]):
513:             crop = _crop(rgb, meta["width"], feedback.region)
514:             proposal.sample = _ShadowSample(meta, crop, begin_ns, cutoff, time.monotonic() < cutoff)
515:     except Exception:
516:         proposal.sample = None
517: 
518: 
519: def _latched_transition(target, before, after):
520:     """Whether a Program control state changed in a way pointer motion alone cannot cause."""
521:     mask = _AX_CHECKED if target.get("role") == "menuitem" else _AX_CHECKED | _AX_EXPANDED | _AX_SELECTED
522:     return type(before) is int and type(after) is int and bool((before ^ after) & mask)
523: 
524: 
525: def _join_click_facts(facts, meta, frame, box):
526:     """Join native click facts to the observation they were issued on.
527: 
528:     Return the retained facts, or the reason this action has no usable baseline.
529:     """
530:     if facts is None:
531:         return "native_facts_absent"
532:     if not (isinstance(facts, dict) and set(facts) == _SHADOW_FACTS):
533:         return "native_facts_invalid"
534:     region, hover = facts["region"], facts["hover"]
535:     cold_ns, pressed_ns, ack_ns = (facts[key] for key in ("cold_ns", "pressed_ns", "ack_ns"))
536:     if not (box_in_bounds(region, meta["width"], meta["height"]) and region[2] * region[3] <= _SHADOW_PIXELS
537:             and wire.sha256(facts["cold_sha256"]) and wire.sha256(facts["pressed_sha256"])
538:             and (cold_ns is None or wire.positive(cold_ns)) and wire.positive(pressed_ns) and wire.positive(ack_ns)
539:             and (cold_ns is None or cold_ns <= pressed_ns) and pressed_ns <= ack_ns
540:             and (hover is None) == (facts["cold_sha256"] == facts["pressed_sha256"])):
541:         return "native_facts_invalid"
542:     runs, last = {}, (-1, 0)
543:     if hover is not None:
544:         if not (isinstance(hover, list) and 0 < len(hover) <= _SHADOW_RUNS):
545:             return "native_facts_invalid"
546:         for run in hover:
547:             # Each run is [row, left, right) inside the crop, in row order and disjoint.
548:             if not (isinstance(run, list) and len(run) == 3 and all(type(edge) is int for edge in run)
549:                     and 0 <= run[0] < region[3] and 0 <= run[1] < run[2] <= region[2]
550:                     and (run[0], run[1]) >= last):
551:                 return "native_facts_invalid"
552:             runs.setdefault(run[0], []).append((run[1], run[2]))
553:             last = (run[0], run[2])
554:     if tuple(region) != tuple(box):
555:         return "foreign_extent"
556:     cold = _crop(frame, meta["width"], region)
557:     if digest(cold) != facts["cold_sha256"]:
558:         # The surface changed between the observation and this click's first sample.
559:         return "cold_baseline_changed"
560:     return _ClickFeedback(tuple(region), cold, {row: tuple(spans) for row, spans in runs.items()},
561:                           facts["cold_sha256"], facts["pressed_sha256"], ack_ns)
562: 
563: 
564: def _local_delta(cold, after, width, hover):
565:     """Whether a later crop shows new local pixels against both click baselines.
566: 
567:     This is the run's crop comparison: at least 6 changed pixels spanning 3 by 3.
568:     A pixel that already changed before the button earns no credit, so a hover
569:     highlight and its later fade stay out. A caret is too narrow to qualify.
570:     `hover` maps a crop row to its (left, right) runs of such pixels.
571:     """
572:     if len(after) != len(cold) or after == cold:
573:         return False
574:     stride = width * 3
575:     left, right, top, bottom, count = width, -1, None, -1, 0
576:     for y in range(len(cold) // stride):
577:         before, row = cold[y * stride:(y + 1) * stride], after[y * stride:(y + 1) * stride]
578:         if before == row:
579:             continue
580:         changed = int.from_bytes(before, "big") ^ int.from_bytes(row, "big")
581:         first = (stride * 8 - changed.bit_length()) // 24
582:         last = (stride * 8 - (changed & -changed).bit_length()) // 24
583:         spans, begin = [], first
584:         for hover_left, hover_right in hover.get(y, ()):
585:             spans.append((begin, min(hover_left, last + 1)))
586:             begin = max(begin, hover_right)
587:         spans.append((begin, last + 1))
588:         for begin, end in spans:
589:             for x in range(begin, end):
590:                 if before[3 * x:3 * x + 3] != row[3 * x:3 * x + 3]:
591:                     count += 1
592:                     left, right = min(left, x), max(right, x)
593:                     top = y if top is None else top
594:                     bottom = y
595:         if top is not None and count >= 6 and right >= left + 2 and bottom >= top + 2:
596:             return True
597:     return False
598: 
599: 
600: class Observation:
601:     def __init__(self, identity, session, frame, metadata, window, targets=(), document_id=None, *,
602:                  scale=1.0, request_id=None, expires_ns=None):
603:         self.identity, self.frame, self.metadata = identity, frame, metadata
604:         self.request_id = request_id
605:         self.view_grant = None
606:         self.session, self.window = session, window
607:         self.persist_native = None
608:         self.targets = targets
609:         self.target_pages = None
610:         self.document_id = document_id
611:         self.browser_tabs = None
612:         self.browser_modal = False
613:         self.text_receiver = None
614:         self.clipboard_actions = frozenset()
615:         self.program_controls = None
616:         self.windows = None
617:         self.raster = False
618:         self.program_raster_actions = frozenset()
619:         default_expiry = observation_expiry(scale)
620:         self.expires_ns = default_expiry if expires_ns is None else min(default_expiry, expires_ns)
621:         self.lock = Lock()
622:         self.timer = Timer(max(0, observation_remaining_ns(self.expires_ns)) / 1e9, self.release)
623:         self.timer.daemon = True
624:         try:
625:             self.timer.start()
626:         except RuntimeError:
627:             self.timer = None
628:             raise
629: 
630:     def claim(self):
631:         with self.lock:
632:             if self.frame is None or observation_remaining_ns(self.expires_ns) <= 0 or self.timer is None:
633:                 return False
634:             self.timer.cancel()
635:             self.timer = None
636:             return True
637: 
638:     def release(self):
639:         with self.lock:
640:             # A timer that began before cancellation must leave a claimed frame alone.
641:             if self.timer is not None:
642:                 self.timer.cancel()
643:                 self.timer = None
644:                 self.finish()
645: 
646:     def finish(self):
647:         # Revoke the grant before dropping the ordinary frame credit.
648:         try:
649:             cancel_frame(self.session, self.metadata["frame_id"])
650:         finally:
651:             self.target_pages = None
652:             self.frame = None
653: 
654: 
655: @dataclass
```
