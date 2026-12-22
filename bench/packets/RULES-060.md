# standpoint/program.py, lines 1 to 751, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/program.py

```text
1: """Open a dynamic Program through the resident's executable identity check."""
2: 
3: import ctypes
4: import inspect
5: import json
6: import math
7: import os
8: import re
9: import stat
10: import struct
11: import subprocess
12: import time
13: from contextlib import contextmanager, nullcontext
14: from contextvars import ContextVar
15: from dataclasses import dataclass, replace
16: from functools import partial
17: from hashlib import sha256
18: from pathlib import Path
19: from types import SimpleNamespace
20: 
21: 
22: _dispatch_trace = ContextVar("program_dispatch_trace", default=None)
23: _PROGRAM_READBACK_LIMIT = 64 * 1024 * 1024  # Match the resident's bounded snapshot.
24: 
25: 
26: @contextmanager
27: def _dispatch_span(name, *, enabled=True, spans=None):
28:     if spans is None and enabled:
29:         spans = _dispatch_trace.get()
30:     if spans is None:
31:         yield
32:         return
33:     begin = time.monotonic_ns()
34:     try:
35:         yield
36:     finally:
37:         spans.append((name, begin, time.monotonic_ns()))
38: 
39: 
40: class ParentDeadline(Exception):
41:     """A native child stopped at the allowance its parent passed down."""
42: 
43: 
44: _CHILD_DEADLINES = frozenset({"deadline", "child_deadline"})
45: 
46: 
47: def bounded_child(call, deadline):
48:     """Run native child work inside the parent's absolute monotonic deadline.
49: 
50:     A native that accepts ``deadline_ns`` refuses once the allowance is spent and
51:     carries the remainder as the resident's operation budget, so capture and its
52:     AX reads end with the parent. Other callables keep their own budget once
53:     started. ``None`` and positive infinity mean no parent allowance. Any other
54:     deadline, including NaN and negative infinity, must still be ahead of the
55:     clock, so a queued or late caller never starts child work.
56:     """
57:     if deadline is None or deadline == math.inf:
58:         return call()
59:     if not time.monotonic() < deadline:
60:         raise ParentDeadline("deadline")
61:     try:
62:         accepts = "deadline_ns" in inspect.signature(call).parameters
63:     except (TypeError, ValueError):
64:         accepts = False
65:     if not accepts:
66:         return call()
67:     try:
68:         return call(deadline_ns=max(0, int(deadline * 1_000_000_000)))
69:     except (OSError, ValueError) as error:
70:         if getattr(error, "code", None) in _CHILD_DEADLINES:
71:             raise ParentDeadline(error.code) from error
72:         raise
73: 
74: 
75: class LaunchUnavailable(Exception):
76:     def __init__(self, code):
77:         super().__init__(code)
78:         self.code = code
79: 
80: 
81: class ProgramActionRefused(Exception):
82:     """Program input stopped before native dispatch."""
83: 
84:     def __init__(self, code, reason=None):
85:         super().__init__(code)
86:         self.code = code
87:         self.error_detail = {"stage": "program_input", "reason": reason} if reason else None
88: 
89: 
90: def program_window(session, binding, meta, status=None, *, project=None):
91:     from standpoint.computer_use import _program_window, native_status
92:     from standpoint.session import require
93: 
94:     status = native_status(session) if status is None else status
95:     if "program_windows" in status:
96:         require(status["host"] == meta["host"] and status["session"] == meta["session"]
97:                 and status["control_epoch"] == meta["control_epoch"], "stale Program window set")
98:         binding = status["program_windows"]["root"]
99:     if project is None:
100:         project = _program_window
101:     return project(session, binding, meta)
102: 
103: 
104: _WINDOW_KEY_REFUSALS = {
105:     "stale_window": "STALE_WINDOW",
106:     "stale_process": "STALE_WINDOW",
107:     "stale_frame": "STALE_FRAME",
108:     "stale_focus": "STALE_FRAME",
109:     "focus_mismatch": "STALE_FRAME",
110:     "stale_geometry": "STALE_FRAME",
111:     "invalid_grant": "STALE_FRAME",
112:     "stale_target": "STALE_FRAME",
113:     "target_mismatch": "STALE_FRAME",
114:     "window_not_viewable": "STALE_FRAME",
115:     "foreign_focus": "UNSUPPORTED_CAPABILITY",
116:     "modal_blocks_window": "UNSUPPORTED_CAPABILITY",
117:     "occluded": "UNSUPPORTED_CAPABILITY",
118:     "drawable_obscured": "UNSUPPORTED_CAPABILITY",
119:     "drawable_clipped": "UNSUPPORTED_CAPABILITY",
120:     "foreign_drawable": "UNSUPPORTED_CAPABILITY",
121:     "window_limit": "UNSUPPORTED_CAPABILITY",
122:     "unsupported_key": "UNSUPPORTED_CAPABILITY",
123:     "unsupported_chord": "UNSUPPORTED_CAPABILITY",
124:     "custody_unavailable": "CANCELLED",
125: }
126: 
127: 
128: def program_window_key(session, frame_id, chord):
129:     try:
130:         raw = session.key(frame_id, chord)
131:     except ValueError as error:
132:         if getattr(error, "rc", None) != 2:
133:             raise
134:         reason = getattr(error, "code", None)
135:         code = _WINDOW_KEY_REFUSALS.get(reason)
136:         if code is None:
137:             raise
138:         raise ProgramActionRefused(code, reason) from error
139:     return json.loads(raw)
140: 
141: 
142: def select_program_window(session, frame_id, index):
143:     return program_window_key(session, frame_id, f"select_window:{index}")
144: 
145: 
146: def resolve_program(argv):
147:     from standpoint import _native
148: 
149:     return json.loads(_native.resolve_program(argv))
150: 
151: 
152: _PROGRAM_REFUSALS = {
153:     "invalid_arguments": "LAUNCH_FAILED",
154:     "program_not_found": "LAUNCH_NOT_FOUND",
155:     "ambiguous_executable": "AMBIGUOUS_EXECUTABLE",
156:     "unsupported_launch_policy": "UNSUPPORTED_CAPABILITY",
157:     "executable_replaced": "EXECUTABLE_REPLACED",
158:     "unsupported_handoff": "UNSUPPORTED_HANDOFF",
159:     "launcher_bus_owner_unproved": "WINDOW_UNPROVED",
160:     "launcher_exited": "LAUNCHER_EXITED",
161:     "window_unproved": "WINDOW_UNPROVED",
162:     "ambiguous_window": "AMBIGUOUS_WINDOW",
163: }
164: 
165: _RESIDENT_PROGRAM_REFUSALS = {
166:     "xvfb_unavailable",
167:     "display_not_ready",
168:     "invalid_display_lock",
169:     "display_unproved",
170:     "display_peer_mismatch",
171:     "xres_unavailable",
172:     "bus_unavailable",
173:     "bus_unproved",
174:     "host_stopping",
175:     "invalid_request",
176:     "invalid_client_list",
177:     "window_limit",
178:     "staging_exists",
179: }
180: 
181: 
182: @dataclass(frozen=True)
183: class ProgramDocument:
184:     path: Path
185:     title: str
186:     parent_identity: tuple[int, int]
187:     file_identity: tuple[int, int] | None = None
188: 
189:     def matches(self, window):
190:         return (window is not None and not window.dialog
191:                 and window.title in (self.title, "*" + self.title))
192: 
193:     def sample(self):
194:         from standpoint.computer_use import _exchange_file_info, _exchange_file_read
195: 
196:         parent = self.path.parent
197:         directory = os.open(parent, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
198:         try:
199:             info = os.fstat(directory)
200:             if (info.st_dev, info.st_ino) != self.parent_identity:
201:                 raise OSError("Program document directory changed")
202:             identity = _exchange_file_info(directory, self.path.name)
203:             if self.file_identity is not None and identity[:2] != self.file_identity:
204:                 raise OSError("Program document replaced")
205:             data = _exchange_file_read(directory, self.path.name, identity)
206:             if not os.path.samestat(info, parent.lstat()):
207:                 raise OSError("Program document directory changed")
208:             return identity, data
209:         finally:
210:             os.close(directory)
211: 
212:     def read(self):
213:         return self.sample()[1]
214: 
215: 
216: class SaveAsUnproved(ValueError):
217:     pass
218: 
219: 
220: class _SaveAsPending(SaveAsUnproved):
221:     pass
222: 
223: 
224: # Linux inotify records directory changes even when a path is replaced with identical bytes.
225: _MODIFY, _ATTRIB, _CLOSE_WRITE, _MOVED_FROM, _MOVED_TO, _CREATE, _DELETE = 2, 4, 8, 64, 128, 256, 512
226: _FILE_CHANGES = _MODIFY | _ATTRIB | _CLOSE_WRITE | _MOVED_FROM | _MOVED_TO | _CREATE | _DELETE
227: _DIR_CHANGES = 1024 | 2048
228: _INOTIFY_EVENT = struct.Struct("=iIII")
229: _LIBC = ctypes.CDLL(None)
230: 
231: 
232: @dataclass(frozen=True)
233: class ProgramDocuments:
234:     path: Path
235:     identity: tuple[int, int]
236: 
237:     @classmethod
238:     def create(cls, path):
239:         path.mkdir(mode=0o700)
240:         info = path.lstat()
241:         return cls(path, (info.st_dev, info.st_ino))
242: 
243:     def destination(self, folder, value):
244:         from standpoint.computer_use import _program_filename
245: 
246:         parent, _, name = value.rpartition("/")
247:         if not value.startswith("/") and folder is not None:
248:             parent = os.path.join(folder, parent) if parent else str(folder)
249:         if parent != str(self.path):
250:             raise SaveAsUnproved("save_as_outside_document_directory")
251:         if not _program_filename(name):
252:             raise SaveAsUnproved("save_as_invalid_filename")
253:         return name
254: 
255:     @contextmanager
256:     def watch(self, name, *, original=None):
257:         try:
258:             directory = os.open(self.path, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
259:         except OSError as error:
260:             raise SaveAsUnproved("save_as_document_directory_changed") from error
261:         try:
262:             self.check(directory)
263:             fd = _LIBC.inotify_init1(os.O_CLOEXEC | os.O_NONBLOCK)
264:             if fd < 0:
265:                 raise SaveAsUnproved("save_as_document_watch_unavailable")
266:             try:
267:                 if _LIBC.inotify_add_watch(fd, f"/proc/self/fd/{directory}".encode(),
268:                                           _FILE_CHANGES | _DIR_CHANGES) < 0:
269:                     raise SaveAsUnproved("save_as_document_watch_unavailable")
270:                 watch = _SaveAsWatch(self, directory, fd, name, original)
271:                 watch.arm()
272:                 yield watch
273:             finally:
274:                 os.close(fd)
275:         finally:
276:             os.close(directory)
277: 
278:     def check(self, directory):
279:         info = os.fstat(directory)
280:         if ((info.st_dev, info.st_ino) != self.identity or info.st_uid != os.getuid()
281:                 or stat.S_IMODE(info.st_mode) != 0o700 or not os.path.samestat(info, self.path.lstat())):
282:             raise SaveAsUnproved("save_as_document_directory_changed")
283: 
284: 
285: class _SaveAsWatch:
286:     def __init__(self, documents, directory, fd, name, original):
287:         self.documents, self.directory, self.fd, self.name = documents, directory, fd, name
288:         self.original = original
289:         self.events = []
290: 
291:     def arm(self):
292:         try:
293:             os.stat(self.name, dir_fd=self.directory, follow_symlinks=False)
294:         except FileNotFoundError:
295:             if self.original is not None:
296:                 raise SaveAsUnproved("save_document_replaced") from None
297:         else:
298:             if self.original is None:
299:                 raise SaveAsUnproved("save_as_destination_exists")
300:         try:
301:             self.inventory = self._inventory()
302:         except OSError as error:
303:             raise SaveAsUnproved("save_as_document_inventory_unproved") from error
304:         candidate = self.inventory.pop(self.name, None)
305:         if candidate != self.original:
306:             raise SaveAsUnproved("save_as_destination_exists" if self.original is None else "save_document_replaced")
307:         if self._events():
308:             raise SaveAsUnproved("save_as_directory_changed_before_dispatch")
309: 
310:     def _inventory(self):
311:         from standpoint.computer_use import _exchange_file_info
312: 
313:         self.documents.check(self.directory)
314:         return {name: _exchange_file_info(self.directory, name) for name in os.listdir(self.directory)}
315: 
316:     def _events(self):
317:         # A saturated queue is itself a loss of evidence. Bound ingestion under churn.
318:         try:
319:             data = os.read(self.fd, 65536)
320:         except BlockingIOError:
321:             return self.events
322:         offset = 0
323:         while offset < len(data):
324:             wd, mask, cookie, size = _INOTIFY_EVENT.unpack_from(data, offset)
325:             start = offset + _INOTIFY_EVENT.size
326:             offset = start + size
327:             if wd < 0 or not size or offset > len(data):
328:                 raise SaveAsUnproved("save_as_document_watch_lost")
329:             name = os.fsdecode(data[start:offset].split(b"\0", 1)[0])
330:             self.events.append((name, mask, cookie))
331:         if len(self.events) > 256:
332:             raise SaveAsUnproved("save_as_document_watch_lost")
333:         return self.events
334: 
335:     def _check_events(self):
336:         events = self._events()
337:         target = [(mask, cookie) for name, mask, cookie in events if name == self.name]
338:         born = [(mask, cookie) for mask, cookie in target if mask & (_CREATE | _MOVED_TO)]
339:         if len(born) > 1 or any(mask & (_DELETE | _MOVED_FROM) for mask, _ in target):
340:             raise SaveAsUnproved("save_as_file_replaced")
341:         sibling = [(name, mask, move) for name, mask, move in events if name != self.name]
342:         target_closes = sum(mask == _CLOSE_WRITE for mask, _ in target)
343:         old_inode_only = {_ATTRIB, _CLOSE_WRITE}
344:         if not sibling:
345:             if not born and target_closes <= 1 and all(mask in old_inode_only for mask, _ in target):
346:                 # GIO may first close the unchanged old inode, then create its temporary file.
347:                 raise _SaveAsPending("save_as_file_not_created")
348:             if target_closes > 1 or target_closes == 1 and target[-1][0] != _CLOSE_WRITE:
349:                 raise SaveAsUnproved("save_as_file_replaced")
350:             if not born:
351:                 if self.original is not None and target_closes:
352:                     return False
353:                 raise _SaveAsPending("save_as_file_not_created")
354:             if born[0][0] == _CREATE and self.original is None:
355:                 if target_closes:
356:                     return True
357:                 raise _SaveAsPending("save_as_file_not_created")
358:             raise SaveAsUnproved("save_as_file_replaced")
359: 
360:         # A GIO sibling may still be open or awaiting its paired rename. Any
361:         # other sibling event invalidates the proof, even before the target exists.
362:         temp, first, _ = sibling[0]
363:         temp_closes = sum(mask == _CLOSE_WRITE for _, mask, _ in sibling)
364:         if (temp in self.inventory or not temp.startswith(".goutputstream-") or first != _CREATE
365:                 or any(name != temp or mask not in {_ATTRIB, _MODIFY, _CLOSE_WRITE, _MOVED_FROM}
366:                        for name, mask, _ in sibling[1:]) or temp_closes > 1
367:                 or any(mask == _MOVED_FROM for _, mask, _ in sibling[:-1])):
368:             raise SaveAsUnproved("save_as_other_file_changed")
369:         if not born:
370:             if (not target or self.original is not None and target_closes <= 1
371:                     and all(mask in old_inode_only for mask, _ in target)):
372:                 raise _SaveAsPending("save_as_file_not_created")
373:             raise SaveAsUnproved("save_as_other_file_changed")
374:         origin, cookie = born[0]
375:         if origin == _MOVED_TO:
376:             transfer = target.index((origin, cookie))
377:             before, after = target[:transfer], target[transfer + 1:]
378:             closes = temp_closes + sum(mask == _CLOSE_WRITE for mask, _ in after)
379:             if (sibling[-1][1:] == (_MOVED_FROM, cookie) and cookie
380:                     # GIO can open and close the old inode before publishing its
381:                     # replacement. The old name must receive no modification.
382:                     and all(self.original is not None and mask in old_inode_only for mask, _ in before)
383:                     and sum(mask == _CLOSE_WRITE for mask, _ in before) <= 1
384:                     and all(mask in old_inode_only for mask, _ in after) and closes <= 1):
385:                 if closes:
386:                     return True
387:                 raise _SaveAsPending("save_as_file_not_created")
388:         raise SaveAsUnproved("save_as_other_file_changed")
389: 
390:     def verify(self, expected):
391:         from standpoint.computer_use import _exchange_file_info, _exchange_file_read
392: 
393:         try:
394:             self.documents.check(self.directory)
395:         except OSError as error:
396:             raise SaveAsUnproved("save_as_document_directory_changed") from error
397:         moved = self._check_events()
398:         try:
399:             identity = _exchange_file_info(self.directory, self.name)
400:             if not moved and identity[:2] != self.original[:2]:
401:                 raise SaveAsUnproved("save_document_replaced")
402:             data = _exchange_file_read(self.directory, self.name, identity)
403:             inventory = self._inventory()
404:             if inventory.pop(self.name) != identity:
405:                 raise SaveAsUnproved("save_as_file_replaced")
406:         except (OSError, KeyError) as error:
407:             raise SaveAsUnproved("save_as_file_replaced") from error
408:         if inventory != self.inventory:
409:             raise SaveAsUnproved("save_as_other_file_changed")
410:         if self._check_events() != moved:
411:             raise SaveAsUnproved("save_as_file_replaced")
412:         if data not in expected:
413:             raise SaveAsUnproved("save_as_buffer_mismatch")
414:         return identity, data
415: 
416: 
417: class _ProgramSession:
418:     """Publish the proved document on its existing Program window row."""
419: 
420:     def __init__(self, session, allocation):
421:         self.session, self.allocation = session, allocation
422: 
423:     def __getattr__(self, name):
424:         return getattr(self.session, name)
425: 
426:     def status(self):
427:         status = json.loads(self.session.status())
428:         document = self.allocation.program_document
429:         if document is not None and document.file_identity is not None:
430:             rows = status.get("program_windows", {}).get("windows", ())
431:             matches = [row for row in rows if row["title"] in (document.title[:80], ("*" + document.title)[:80])]
432:             if len(matches) == 1:
433:                 row, = matches
434:                 row["title"] = document.path.name
435:                 try:
436:                     size = document.sample()[0][4]
437:                 except OSError:
438:                     pass
439:                 else:
440:                     row["document"] = {"basename": document.path.name, "size": size}
441:         return json.dumps(status)
442: 
443: 
444: _KEYS = {"tab", "return", "escape"}
445: WINDOW_CHANGED = "program_window_changed"  # Delivered input left another window of the Program active.
446: _CALCULATOR_BUTTONS = frozenset("0 1 2 3 4 5 6 7 8 9 + − × ÷ = . ( )".split())
447: 
448: 
449: @dataclass(frozen=True)
450: class ProgramControls:
451:     application: str
452:     window: str
453:     focus: tuple[str, str] | None
454:     values: tuple[tuple[str, str], ...]
455:     controls: tuple[tuple[str, str, tuple[int, ...], int], ...] = ()
456:     dialog: bool = False
457:     entry: tuple[str, str] | None = None
458:     entry_box: tuple[int, ...] | None = None
459:     folder: Path | None = None
460:     documents_box: tuple[int, ...] | None = None
461:     controls_complete: bool = True
462: 
463:     def chooser(self):
464:         return (self.application, self.window, self.focus, self.entry, self.entry_box,
465:                 self.folder, self.documents_box)
466: 
467:     def control(self, target):
468:         if not self.controls_complete:
469:             return None
470:         bounds = tuple(target["box"][k] for k in ("x", "y", "w", "h"))
471:         matched = [(node, state) for node, name, box, state in self.controls
472:                    if (name, box) == (target["name"], bounds)]
473:         return matched[0] if len(matched) == 1 else None
474: 
475:     def click_refusal(self, target, *, calculator):
476:         if calculator:
477:             if target["role"] != "button" or target["name"] not in _CALCULATOR_BUTTONS or len(self.values) != 1:
478:                 return "calculator_value_unavailable"
479:         elif target["role"] == "button" or self.control(target) is None:
480:             return "control_effect_unavailable"
481:         return None
482: 
483: 
484: def _process_stat(pid, birth):
485:     path = Path("/proc") / str(pid)
486:     if path.stat().st_uid != os.getuid():
487:         raise ValueError("foreign Program process")
488:     fields = (path / "stat").read_text().rsplit(")", 1)[1].split()
489:     if int(fields[19]) != birth:
490:         raise ValueError("Program process identity changed")
491:     return fields
492: 
493: 
494: class ProgramReadback:
495:     """Read live controls from the private bus of a resident-owned Program."""
496: 
497:     def __init__(self, allocation, session, argv):
498:         self.allocation, self.session = allocation, session
499:         self.binding = allocation.binding
500:         executable = Path(self.binding["binding"]["executable"]).name
501:         self.calculator = executable == "gnome-calculator"
502:         self.editor = executable == "gedit"
503:         self.question = executable == "zenity" and argv[1:] == ["--question"]
504: 
505:     def window(self, meta):
506:         return program_window(self.session, self.binding["binding"], meta)
507: 
508:     def _pinned_path(self, key):
509:         pin = self.allocation.resources[key]
510:         path = Path(pin["path"])
511:         info = path.lstat()
512:         if (info.st_dev, info.st_ino, info.st_uid) != (pin["dev"], pin["ino"], os.getuid()):
513:             raise ValueError("Program resource changed")
514:         return str(path)
515: 
516:     def read(self, window, *, deadline=None):
517:         if window is None:
518:             return None
519:         try:
520:             with _dispatch_span("program_readback"):
521:                 return self._read(window, deadline=deadline)
522:         except (OSError, ValueError, KeyError, TypeError, IndexError):
523:             return None
524: 
525:     def _read(self, window, *, deadline):
526:         bus = self.binding["bus"]
527:         access = self.binding["accessibility"]
528:         if access["status"] != "witnessed" or window.title is None:
529:             return None
530:         self._pinned_path("bus_socket")
531:         _process_stat(bus["pid"], bus["start_time"])
532:         _process_stat(access["pid"], access["start_time"])
533:         _, pid, birth = window.drawable
534:         _process_stat(pid, birth)
535:         if deadline is None:
536:             deadline = time.monotonic() + 3
537:         if time.monotonic() >= deadline:
538:             return None
539: 
540:         kind = "controls"
541:         if self.question:
542:             kind = "question"
543:         elif self.editor and _save_as_window(window):
544:             kind = "save_as"
545:         request = dict(drawable=window.drawable, main=window.main, title=window.title,
546:                        root_origin=window.root_origin, size=window.size, parent=window.parent,
547:                        kind=kind, deadline_ns=int(deadline * 1e9))
548:         row = json.loads(self.session.program_window("readback:" + json.dumps(request, ensure_ascii=False)))
549:         if "readback_page" in row:
550:             page = row["readback_page"]
551:             token, total = page["token"], page["total"]
552:             if (not isinstance(token, str) or not re.fullmatch(r"[a-f0-9]{48}", token)
553:                     or type(total) is not int or not 0 < total <= _PROGRAM_READBACK_LIMIT):
554:                 return None
555:             payload = bytearray()
556:             while True:
557:                 if (time.monotonic() >= deadline
558:                         or (page["token"], page["total"], page["offset"]) != (token, total, len(payload))
559:                         or not isinstance(page["data"], str)):
560:                     return None
561:                 chunk = page["data"].encode()
562:                 if not chunk or len(payload) + len(chunk) > total:
563:                     return None
564:                 payload.extend(chunk)
565:                 if len(payload) == total:
566:                     break
567:                 request = dict(token=token, offset=len(payload))
568:                 page = json.loads(self.session.program_window("readback:" + json.dumps(request)))["readback_page"]
569:             row = json.loads(payload)
570: 
571:         self._pinned_path("bus_socket")
572:         _process_stat(pid, birth)
573:         if time.monotonic() >= deadline:
574:             return None
575:         app = row["application"]
576:         return ProgramControls(
577:             app, row["window"], (app, row["focus"]) if row["focus"] else None,
578:             tuple(tuple(value) for value in row["values"]),
579:             tuple((node, name, tuple(bounds), states) for node, name, bounds, states in row["controls"]),
580:             row["question"], tuple(row["entry"]) if row["entry"] is not None else None,
581:             tuple(row["entry_box"]) if row["entry_box"] is not None else None,
582:             Path(row["folder"]) if row["folder"] is not None else None,
583:             tuple(row["documents_box"]) if row["documents_box"] is not None else None,
584:             controls_complete=row.get("controls_complete") is True,
585:         )
586: 
587:     def exit_status(self, window):
588:         """Join a retained child exit status to disappearance on its owned display."""
589:         _, pid, birth = window.drawable
590:         app = self.binding["app"]
591:         if not self.question or window.main != window.drawable[0] or (app["pid"], app["start_time"]) != (pid, birth):
592:             return None
593:         try:
594:             proc = _process_stat(pid, birth)
595:             if proc[0] != "Z" or int(proc[2]) != app["pgid"]:
596:                 return None
597:             status = int(proc[49])  # /proc/PID/stat field 52, exit_code, in waitpid form.
598:             if not os.WIFEXITED(status):
599:                 return None
600:             self._pinned_path("display_socket")
601:             authority = self._pinned_path("xauthority")
602:             _process_stat(self.binding["xvfb_pid"], self.binding["xvfb_start"])
603:             tree = subprocess.run(
604:                 ["/usr/bin/xwininfo", "-root", "-tree"],
605:                 env={"DISPLAY": self.binding["display"], "XAUTHORITY": authority, "LC_ALL": "C"},
606:                 capture_output=True, check=True, timeout=1,
607:             ).stdout
608:             _process_stat(self.binding["xvfb_pid"], self.binding["xvfb_start"])
609:             self._pinned_path("display_socket")
610:             if (b"Root window id:" in tree
611:                     and re.search(rb"(?m)^\s*" + hex(window.main).encode() + rb"\s", tree) is None):
612:                 return os.WEXITSTATUS(status)
613:         except (OSError, ValueError, KeyError, TypeError, IndexError, subprocess.SubprocessError):
614:             pass
615:         return None
616: 
617: 
618: def program_interaction(action):
619:     return action["kind"] == "click" or (
620:         action["kind"] == "key" and (action["keysym"] or "").lower() in _KEYS)
621: 
622: 
623: def program_reply(reply, action):
624:     # P1 click terminals acknowledge delivery but lack an effect member.
625:     terminal = reply["terminal"]
626:     if action["kind"] == "click" and terminal["status"] == "settled" and "effect" not in terminal:
627:         return dict(reply, terminal=dict(terminal, effect={}))
628:     # The common exchange validator predates the native raster terminal. Keep
629:     # the original terminal for settlement, including the distinction from a proved effect.
630:     from standpoint.observation import RASTER_ACTIONS
631:     if (window_receipt(terminal, action) or action["kind"] in RASTER_ACTIONS and terminal["status"] == "unproved"
632:             and terminal.get("reason") in {"region_change_unproved", "download_unproved"}):
633:         return dict(reply, terminal=dict(terminal, status="settled"))
634:     return reply
635: 
636: 
637: def window_receipt(terminal, action):
638:     """Whether a delivered key or raster action names the window that the resident joined after it."""
639:     from standpoint.observation import RASTER_ACTIONS
640: 
641:     before, after = terminal.get("before"), (terminal.get("effect") or {}).get("after")
642:     return (terminal["status"] == "unproved" and (action["kind"] == "key" or action["kind"] in RASTER_ACTIONS)
643:             and isinstance(before, dict) and isinstance(after, dict)
644:             and terminal.get("reason") == ("region_change_unproved" if after.get("xid") == before.get("xid")
645:                                            else WINDOW_CHANGED))
646: 
647: 
648: def startup_successor(terminal):
649:     """The frame of the primary that a settled confirmation put in place of its startup dialog."""
650:     effect = terminal.get("effect")
651:     if (terminal.get("status") == "settled" and isinstance(effect, dict)
652:             and effect.get("kind") == "program-startup-dialog-closed" and isinstance(effect.get("after"), dict)):
653:         return effect["after"]
654:     return None
655: 
656: 
657: def _interaction_witness(observed, action, readback):
658:     controls = observed.program_controls
659:     target = None
660:     key = (action["keysym"] or "").lower()
661:     if readback is None or controls is None or observed.window is None:
662:         raise ProgramActionRefused("UNSUPPORTED_CAPABILITY", "control_readback_unavailable")
663:     if action["kind"] == "click":
664:         target = next((row for row in observed.targets if row["id"] == action["element_id"]
665:                        and "click" in row["actions"] and row["source"] == "atspi"), None)
666:         if target is None:
667:             raise ProgramActionRefused("UNSUPPORTED_CAPABILITY", "click_target_not_issued")
668:         if reason := controls.click_refusal(target, calculator=readback.calculator):
669:             raise ProgramActionRefused("UNSUPPORTED_CAPABILITY", reason)
670:     elif action["element_id"] is not None or controls.focus is None or key != "tab" and not controls.dialog:
671:         raise ProgramActionRefused("UNSUPPORTED_CAPABILITY", "key_effect_unavailable")
672:     return controls, target
673: 
674: 
675: def _recheck_interaction(observed, readback, controls):
676:     try:
677:         if (readback.read(observed.window) == controls
678:                 and readback.window(observed.metadata) == observed.window):
679:             return
680:     except (OSError, ValueError):
681:         pass
682:     raise ProgramActionRefused("STALE_FRAME", "program_focus_or_control_changed")
683: 
684: 
685: def _save_bytes(text):
686:     buffer = text.encode("utf-8")
687:     return (buffer,) if buffer.endswith(b"\n") else (buffer, buffer + b"\n")
688: 
689: 
690: def _save_delta(document, text, *, sample_identity=False):
691:     identity = None
692:     try:
693:         if sample_identity:
694:             identity, before = document.sample()
695:         else:
696:             before = document.read()
697:         before.decode("utf-8")
698:         expected = _save_bytes(text)
699:     except (OSError, ValueError) as error:
700:         raise ProgramActionRefused("UNSUPPORTED_CAPABILITY", "save_parent_unproved") from error
701:     if b"\r" in before or before.startswith(b"\xef\xbb\xbf") or before in expected:
702:         raise ProgramActionRefused("UNSUPPORTED_CAPABILITY")
703:     return identity, before, expected
704: 
705: 
706: def _wait_for_save(probe, session, epoch):
707:     deadline = time.monotonic() + 1
708:     while True:
709:         try:
710:             return probe()
711:         except _SaveAsPending:
712:             remaining = deadline - time.monotonic()
713:             if remaining <= 0:
714:                 raise
715:             time.sleep(min(0.025, remaining))
716:             if time.monotonic() >= deadline:
717:                 raise
718:             # The dispatch guard checks the pre-action epoch. Retrying requires
719:             # custody at the epoch proved by the action's own native receipt.
720:             try:
721:                 status = json.loads(session.status())
722:             except (OSError, ValueError) as error:
723:                 raise SaveAsUnproved("save_as_custody_unproved") from error
724:             if status.get("holder") != "ai" or status.get("control_epoch") != epoch:
725:                 raise SaveAsUnproved("save_as_custody_unproved")
726: 
727: 
728: def _save_as_window(window):
729:     return window is not None and window.dialog and window.title == "Save As"
730: 
731: 
732: def _focused_filename(controls):
733:     if controls.entry is not None and controls.focus == (controls.application, controls.entry[0]):
734:         return controls.entry[1]
735:     return None
736: 
737: 
738: def _save_as_enter_focus(window, decision):
739:     action = decision["action"]
740:     return (_save_as_window(window)
741:             and action["kind"] == "key" and (action["keysym"] or "").lower() == "enter"
742:             and action["element_id"] is None
743:             and decision["expectation"] == {"kind": "state_change", "region": None})
744: 
745: 
746: class _GeditSaveAs:
747:     def __init__(self, allocation, readback):
748:         self.allocation, self.readback = allocation, readback
749:         self.documents = allocation.program_documents
750:         self.pending = None
751: 
```
