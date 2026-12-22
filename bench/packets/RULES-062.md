# standpoint/observation.py, lines 1 to 578, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/observation.py

```text
1: """Public observation projections and owner-private evidence."""
2: 
3: import json
4: import os
5: import re
6: import stat
7: import time
8: from uuid import uuid4
9: 
10: from standpoint.program import _CALCULATOR_BUTTONS, _dispatch_span
11: from standpoint.protocol import CLIPBOARD_ACTIONS, program_ax_state
12: from standpoint.session import digest, json_bytes, require
13: 
14: 
15: SCHEMA = "standpoint.observation/v1"
16: TARGET_PAGE_SCHEMA = "standpoint.observation.targets-page/v1"
17: TEXT_PAGE_SCHEMA = "standpoint.observation.text-page/v1"
18: PNG = "image/png"
19: PNG_MAGIC = b"\x89PNG\r\n\x1a\n"
20: # The native RGB extent is bounded independently. Allow encoder overhead at that limit.
21: IMAGE_LIMIT = 33 * 1024 * 1024
22: DESCRIPTION_LIMIT = 64 * 1024
23: POINTER_ACTIONS = ("scroll", "drag", "double_click", "right_click")
24: RASTER_ACTIONS = ("click_at", "key_visible", "type_visible", *POINTER_ACTIONS)
25: CLICK_AT_FALLBACK = "click_at_fallback:"
26: TEXT_RECEIVER_EFFECTS = {"single_line": "exact-text-single-line", "multiline": "exact-text-multiline"}
27: CLIPBOARD_EFFECTS = {kind: f"private-clipboard-{kind}" for kind in sorted(CLIPBOARD_ACTIONS)}
28: TEXT_RECEIVER_LIMITS = {"literal_tab_unsupported", "multiline_text_unsupported",
29:                         "text_keymap_only", "text_receiver_unproved"}
30: BROWSER_FIRST_PAINT_PENDING = "browser_first_paint_pending"
31: # A joined native witness found an initial document barrier or a blank canvas.
32: # OCR and visual labels wait for a successor frame while semantic targets remain available.
33: BROWSER_VISUAL_PENDING = "browser_visual_pending"
34: COMPACT_TARGET_LIMIT = 24
35: _COMPACT_CALCULATOR_LIMIT = 12
36: _COMPACT_EDITABLE_PROGRAM_LIMIT = 12
37: _CALCULATOR_KEYPAD = frozenset("0123456789+=")
38: _OCR_UNAVAILABLE = {"ocr_unavailable", "ocr_binary_unavailable", "ocr_data_unavailable"}
39: _OCR_LIMITATIONS = _OCR_UNAVAILABLE | {"ocr_label_limit", "ocr_no_text", "ocr_timeout"}
40: _OCR_BLOCK_AMBIGUOUS = "ocr_block_ambiguous"
41: _OCR_MARK_TEXT_LIMIT = 128  # Match the native crop label bound.
42: 
43: _NS_PER_SECOND = 1_000_000_000
44: 
45: 
46: def observation_lifetime(scale):
47:     return min(300, 180 * scale)
48: 
49: 
50: def observation_expiry(scale):
51:     return time.monotonic_ns() + round(observation_lifetime(scale) * _NS_PER_SECOND)
52: 
53: 
54: def observation_remaining_ns(expires_ns):
55:     return expires_ns - time.monotonic_ns()
56: 
57: 
58: def compact_browser_tabs(tabs):
59:     """Keep title and origin text short even for pages with noisy metadata."""
60:     result = []
61:     for tab in tabs:
62:         origin = tab["origin"]
63:         # Schemes and runs of up to three digits have compact encodings. Budget
64:         # every other origin character individually and reserve room for the keys.
65:         units = re.findall(r"https?://|[0-9]{1,3}|.", origin)
66:         origin_units = len(units)
67:         if origin_units > 20:
68:             origin = "".join(units[:17]) + "..."
69:             origin_units = 20
70:         title = []
71:         budget = min(12, 22 - origin_units)
72:         for char in tab["title"]:
73:             if not char.isprintable():
74:                 continue
75:             budget -= 2 if char in {'"', '\\'} else len(char.encode())
76:             if budget < 0:
77:                 break
78:             title.append(char)
79:         row = dict(index=tab["index"], title="".join(title), origin=origin, active=tab["active"])
80:         if row["active"] and tab.get("visual_status") == "visual_unpainted":
81:             row["visual_status"] = "visual_unpainted"
82:         result.append(row)
83:     return result
84: 
85: 
86: class ObservationEvidence:
87:     def __init__(self, directory, owner, *, directory_identity=None, prefix=""):
88:         self.directory, self.owner = directory, owner
89:         self.directory_identity = directory_identity
90:         self.prefix = prefix
91: 
92:     def _check_directory(self, fd, *, pin=False):
93:         current = os.fstat(fd)
94:         if self.directory_identity is None and pin:
95:             self.directory_identity = current
96:         require(self.directory_identity is not None and os.path.samestat(self.directory_identity, current),
97:                 "observation evidence directory changed")
98: 
99:     @staticmethod
100:     def _read(fd, name, sha256, limit):
101:         flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
102:         with os.fdopen(os.open(name, flags, dir_fd=fd), "rb") as stream:
103:             info = os.fstat(stream.fileno())
104:             require(stat.S_ISREG(info.st_mode) and info.st_uid == os.getuid()
105:                     and stat.S_IMODE(info.st_mode) == 0o600 and info.st_nlink == 1
106:                     and 0 < info.st_size <= limit, "unsafe observation evidence")
107:             data = stream.read(limit + 1)
108:             require(len(data) == info.st_size and digest(data) == sha256, "observation evidence digest mismatch")
109:         return data
110: 
111:     def publish(self, data, extension, limit):
112:         from standpoint.cli import _directory_fd, _publish_bytes, _require_same_directory
113: 
114:         require(0 < len(data) <= limit, "observation evidence outside size bound")
115:         sha256 = digest(data)
116:         name = f"{sha256}.{extension}"
117:         with _directory_fd(self.directory) as fd:
118:             self._check_directory(fd, pin=True)
119:             try:
120:                 _publish_bytes(self.directory / name, data, directory_fd=fd)
121:             except FileExistsError:
122:                 # Another observation may already have published these exact bytes.
123:                 self._read(fd, name, sha256, limit)
124:                 _require_same_directory(self.directory, fd)
125:         return {"path": self.prefix + name, "sha256": sha256}
126: 
127:     def read_image(self, reference, identity):
128:         from standpoint.cli import _directory_fd, _require_same_directory
129: 
130:         if identity != self.owner or not isinstance(reference, dict) or set(reference) != {"path", "sha256"}:
131:             return None
132:         sha256 = reference["sha256"]
133:         if not isinstance(sha256, str) or re.fullmatch(r"[a-f0-9]{64}", sha256) is None:
134:             return None
135:         name = f"{sha256}.png"
136:         if reference["path"] != self.prefix + name:
137:             return None
138:         try:
139:             with _directory_fd(self.directory) as fd:
140:                 self._check_directory(fd)
141:                 data = self._read(fd, name, sha256, IMAGE_LIMIT)
142:                 _require_same_directory(self.directory, fd)
143:             return data if data.startswith(PNG_MAGIC) else None
144:         except (OSError, ValueError):
145:             return None
146: 
147: 
148: def public_target(identity, role, name, bounds, *, enabled, focused, editable, source, actions, select=None):
149:     row = {"id": identity, "role": role, "name": name, "box": dict(zip(("x", "y", "w", "h"), bounds, strict=True)),
150:            "enabled": enabled, "focused": focused, "editable": editable, "source": source, "actions": actions}
151:     if select is not None:
152:         row["select"] = select
153:     return row
154: 
155: 
156: def _read_program_witness(frame, meta):
157:     """Read the raw raster grant and the AX witness eligible for semantic use."""
158:     read = getattr(frame, "program_editable", None)
159:     reason = "ax_bridge_unavailable"
160:     if not callable(read):
161:         return None, None, reason, {"ax_readiness": "unavailable", "reason": reason}
162:     try:
163:         witness = json.loads(read())
164:         require(witness["frame_id"] == meta["frame_id"]
165:                 and all(_frame_box(box, meta) for box in witness.get("popups", ())), "foreign Program witness")
166:         ax = program_ax_state(witness)
167:         require(ax or "raster_input" not in witness, "missing Program raster readiness")
168:         if ax.get("ax_readiness") in ("pending", "unavailable"):
169:             return witness, None, ax["reason"], ax
170:         return witness, witness, None, ax
171:     except (OSError, ValueError, KeyError, TypeError):
172:         reason = "ax_witness_unavailable"
173:         return None, None, reason, {"ax_readiness": "unavailable", "reason": reason}
174: 
175: 
176: def _program_witness(frame, meta):
177:     _, witness, reason, ax = _read_program_witness(frame, meta)
178:     return witness, reason, ax
179: 
180: 
181: def _frame_box(bounds, meta):
182:     x, y, w, h = bounds
183:     return (all(type(v) is int for v in bounds) and x >= 0 and y >= 0
184:             and 0 < w <= meta["width"] - x and 0 < h <= meta["height"] - y)
185: 
186: 
187: def _edit_witness(edit, reason, meta):
188:     if edit is None:
189:         return None, reason
190:     try:
191:         if edit["status"] == "unavailable":
192:             reason = edit["reason"]
193:             require(isinstance(reason, str) and re.fullmatch(r"[a-z_]{1,64}", reason),
194:                     "invalid editable reason")
195:             return None, reason
196:         require(edit["status"] == "available" and edit["element_id"] == "edit-" + meta["frame_id"]
197:                 and _frame_box(edit["bounds"], meta)
198:                 and edit["enabled"] is True and edit["visible"] is True and type(edit["focused"]) is bool,
199:                 "invalid editable geometry or state")
200:         text, caret, selection = edit["text"], edit["caret"], edit["selection"]
201:         require(isinstance(text, str) and len(text) <= 4096 and type(caret) is int and 0 <= caret <= len(text)
202:                 and (selection is None or isinstance(selection, list) and len(selection) == 2
203:                      and all(type(n) is int for n in selection) and 0 <= selection[0] < selection[1] <= len(text)),
204:                 "invalid editable text")
205:         # Keep the existing editable snapshot independent of the click inventory.
206:         click_fields = {"click_targets", "click_budget_omitted", "click_budget_omitted_count",
207:                         "click_inventory_changed", "ax_tree_cut", "ax_coverage", "popups"}
208:         return {key: value for key, value in edit.items() if key not in click_fields}, None
209:     except (OSError, ValueError, KeyError, TypeError):
210:         return None, "ax_witness_unavailable"
211: 
212: 
213: def program_editable(frame, meta):
214:     """Read the resident's editable witness for this ordinary publication."""
215:     witness, reason, _ = _program_witness(frame, meta)
216:     return _edit_witness(witness, reason, meta)
217: 
218: 
219: def _program_raster_actions(witness, ax, edit, *, editor):
220:     readiness, reason = ax.get("ax_readiness"), ax.get("reason")
221:     # Window-scoped AX can still be joined on an incomplete tree. The resident
222:     # supplies a separate raster grant for unregistered non-editors and legacy captures.
223:     scoped = readiness == "unavailable" and witness.get("ax_scope") in ("window", "spreadsheet")
224:     fallback = not editor and (readiness, reason) in (
225:         ("pending", "ax_app_unregistered"), ("unavailable", "ax_bridge_unavailable"),
226:     )
227:     if readiness != "ready" and not scoped and not fallback:
228:         return set()
229:     raster = witness.get("raster_input")
230:     if not isinstance(raster, dict):
231:         return set()
232:     actions = {"click_at", *POINTER_ACTIONS} if raster.get("pointer") is True else set()
233:     if raster.get("key") is True:
234:         actions.add("key_visible")
235:     if raster.get("text") is True and (not editor or edit is not None and edit["focused"]):
236:         actions.add("type_visible")
237:     return actions
238: 
239: 
240: def _program_click_targets(witness, meta, input_available, click_filter, refusals):
241:     if witness is None:
242:         return [], False, None
243:     try:
244:         targets = []
245:         click_refusals = {}
246:         rows = witness.get("click_targets", [])
247:         omitted = witness.get("click_budget_omitted", False)
248:         require(isinstance(rows, list) and type(omitted) is bool, "invalid Program target inventory")
249:         for index, (role, name, bounds, focused) in enumerate(rows):
250:             require(role in ("button", "togglebutton", "menuitem", "row") and isinstance(name, str)
251:                     and _frame_box(bounds, meta) and type(focused) is bool,
252:                     "invalid Program click target")
253:             target = public_target(f"click-{meta['frame_id']}-{index}", role, name, bounds,
254:                                    enabled=True, focused=focused, editable=False, source="atspi",
255:                                    actions=["click"] if input_available else [])
256:             if target["actions"] and click_filter is not None:
257:                 verdict = click_filter(target)
258:                 if isinstance(verdict, str) and verdict:
259:                     click_refusals[target["id"]] = verdict
260:                 if not verdict or isinstance(verdict, str):
261:                     target["actions"] = []
262:             targets.append(target)
263:         count = witness.get("click_budget_omitted_count")
264:         known_count = omitted and witness.get("ax_readiness") == "ready" and type(count) is int and count > 0
265:         refusals.update(click_refusals)
266:         return targets, omitted, count if known_count else None
267:     except (ValueError, KeyError, TypeError):
268:         return [], False, None
269: 
270: 
271: _AX_CUT_REASONS = ("ax_node_budget", "ax_child_limit", "ax_depth_limit", "ax_walk_deadline", "ax_viewport_unproved")
272: 
273: 
274: def _program_coverage(witness, ax, cut_count):
275:     coverage = witness.get("ax_coverage")
276:     if not isinstance(coverage, dict):
277:         return None
278:     scope = "spreadsheet" if witness.get("ax_scope") == "spreadsheet" else "window"
279:     if coverage.get("scope") != scope:
280:         return None
281:     fields = {"scope", "status", "reasons"}
282:     status, reasons = coverage.get("status"), coverage.get("reasons")
283:     cut = witness.get("ax_tree_cut")
284:     readiness = ax.get("ax_readiness")
285:     if status == "unavailable":
286:         if (coverage.keys() == fields and scope == "window" and readiness == "unavailable"
287:                 and ax.get("reason") in ("ax_deadline", "ax_tree_incomplete")
288:                 and reasons == [ax["reason"]] and cut is None):
289:             return coverage
290:         return None
291:     if readiness != "ready":
292:         reason = ax.get("reason")
293:         if (scope != "spreadsheet" or readiness != "unavailable" or witness.get("status") != "unavailable"
294:                 or witness.get("reason") != reason or reason in ("ax_witness_unavailable", "ax_bridge_unavailable")):
295:             return None
296:     if status == "complete" and coverage.keys() == fields and reasons == [] and cut is None:
297:         return coverage
298:     count = coverage.get("omitted_subtrees")
299:     if (status == "partial" and coverage.keys() == fields | {"omitted_subtrees"}
300:             and type(count) is int and count == cut_count
301:             and isinstance(reasons, list) and 0 < len(reasons) <= len(_AX_CUT_REASONS)
302:             and all(reason in _AX_CUT_REASONS for reason in reasons) and len(set(reasons)) == len(reasons)):
303:         return coverage
304:     return None
305: 
306: 
307: def _program_tree_cut(witness, meta):
308:     """Return a validated subtree count and limitations for a bounded AT-SPI walk."""
309:     cut = witness.get("ax_tree_cut")
310:     if cut is None:
311:         return None, []
312:     try:
313:         count, rows, request = cut["count"], cut["subtrees"], cut["request"]
314:         require(type(count) is int and count > 0 and isinstance(rows, list) and len(rows) <= min(count, 8)
315:                 and request in ("focus_then_observe", "unavailable"), "invalid AX tree cut")
316:         names = ["ax_tree_cut", f"ax_tree_cut_count:{count}", f"ax_tree_cut_request:{request}"]
317:         for reason, role, name, bounds in rows:
318:             require(reason in _AX_CUT_REASONS and isinstance(role, str) and re.fullmatch(r"[a-z][a-z _-]{0,47}", role)
319:                     and isinstance(name, str) and len(name) <= 64
320:                     and (bounds is None or isinstance(bounds, list) and len(bounds) == 4
321:                          and all(type(value) is int for value in bounds)), "invalid AX tree cut")
322:             label = f"ax_tree_cut:{reason}:{role}:{name}"
323:             if bounds is not None and _frame_box(bounds, meta):
324:                 label += "@" + ",".join(map(str, bounds))
325:             names.append(label)
326:         return count, names
327:     except (KeyError, TypeError, ValueError):
328:         return None, ["ax_tree_cut"]
329: 
330: 
331: def _image(frame, evidence):
332:     try:
333:         png = frame.encode_png()
334:         require(isinstance(png, bytes) and png.startswith(PNG_MAGIC), "invalid observation PNG")
335:         ref = evidence.publish(png, "png", IMAGE_LIMIT)
336:         return {"mime_type": PNG, "sha256": ref["sha256"], "evidence": ref}
337:     except (OSError, ValueError):
338:         return {"status": "failed"}
339: 
340: 
341: def _ocr_failure(error):
342:     code = getattr(error, "code", None)
343:     if code == "ocr_invalid_lang":
344:         raise error
345:     detail = getattr(error, "detail", None)
346:     return detail if code == "ocr_unavailable" and detail in _OCR_UNAVAILABLE else code
347: 
348: 
349: def _ocr(frame, meta, text, options):
350:     try:
351:         blocks = []
352:         if text is None:
353:             area = (0, 0, meta["width"], meta["height"])
354:             read_blocks = getattr(frame, "ocr_blocks", None)
355:             if callable(read_blocks):
356:                 text, raw_blocks = read_blocks(area, **options)
357:                 require(isinstance(raw_blocks, (list, tuple)) and len(raw_blocks) <= 256, "invalid OCR blocks")
358:                 for entry in raw_blocks:
359:                     require(isinstance(entry, (list, tuple)) and len(entry) == 2, "invalid OCR block")
360:                     block_text, bounds = entry
361:                     require(isinstance(block_text, str) and block_text
362:                             and len(block_text.encode("utf-8")) <= DESCRIPTION_LIMIT
363:                             and isinstance(bounds, (list, tuple)) and len(bounds) == 4
364:                             and _frame_box(bounds, meta), "invalid OCR block")
365:                     blocks.append({"text": block_text, "box": dict(zip(("x", "y", "w", "h"), bounds, strict=True))})
366:             else:
367:                 text = frame.ocr(area, **options)
368:         require(isinstance(text, str) and len(text.encode("utf-8")) <= DESCRIPTION_LIMIT, "invalid OCR output")
369:         return {"status": "available", "text": text, "blocks": blocks}, None
370:     except (OSError, TypeError, ValueError) as error:
371:         reason = _ocr_failure(error)
372:         return {"status": "unavailable" if reason in _OCR_UNAVAILABLE else "failed"}, reason
373: 
374: 
375: def _box_intersection(a, b):
376:     left, top = max(a["x"], b["x"]), max(a["y"], b["y"])
377:     right = min(a["x"] + a["w"], b["x"] + b["w"])
378:     bottom = min(a["y"] + a["h"], b["y"] + b["h"])
379:     return max(0, right - left) * max(0, bottom - top)
380: 
381: 
382: def _box_iou(a, b):
383:     intersection = _box_intersection(a, b)
384:     return intersection / (a["w"] * a["h"] + b["w"] * b["h"] - intersection) if intersection else 0
385: 
386: 
387: def _visual_inventory(inventory, meta):
388:     require(inventory["source"] == "visual" and inventory["coordinate_space"] == "frame"
389:             and inventory["frame_id"] == meta["frame_id"] and inventory["rgb_sha256"] == meta["sha256"]
390:             and (inventory["width"], inventory["height"]) == (meta["width"], meta["height"]),
391:             "foreign visual inventory")
392:     geometry = []
393:     seen = set()
394:     for mark in inventory["marks"]:
395:         identity, bounds = mark["id"], mark["box"]
396:         require(isinstance(identity, str) and identity and identity not in seen and _frame_box(bounds, meta),
397:                 "invalid visual mark")
398:         seen.add(identity)
399:         geometry.append((identity, tuple(bounds)))
400:     limits = {key: inventory[key] for key in ("inventory_version", "limit", "scan_complete", "truncated", "omitted")}
401:     return geometry, limits
402: 
403: 
404: def _uncovered_mark_indices(geometry, semantic_boxes):
405:     indices = []
406:     for index, (_, bounds) in enumerate(geometry):
407:         box = dict(zip(("x", "y", "w", "h"), bounds, strict=True))
408:         if not any(_box_iou(box, semantic) >= 0.5 for semantic in semantic_boxes):
409:             indices.append(index)
410:     return indices
411: 
412: 
413: def _visual_targets(frame, meta, semantic_boxes):
414:     try:
415:         geometry, limits = _visual_inventory(frame.marks(), meta)
416:     except (AttributeError, OSError, ValueError, KeyError, TypeError):
417:         return [], None, ()
418:     targets = [public_target(identity, "region", "", bounds, enabled=True, focused=False,
419:                              editable=False, source="visual", actions=["click_at"])
420:                for identity, bounds in (geometry[index] for index in _uncovered_mark_indices(geometry, semantic_boxes))]
421:     return targets, limits, geometry
422: 
423: 
424: def _join_ocr_blocks(selected, geometry, blocks):
425:     matches = {identity: [] for identity in selected}
426:     mark_boxes = [(identity, dict(zip(("x", "y", "w", "h"), bounds, strict=True))) for identity, bounds in geometry]
427:     for block in blocks:
428:         box = block["box"]
429:         block_area = box["w"] * box["h"]
430:         overlaps = [(identity, mark_box, 4 * area >= 3 * block_area) for identity, mark_box in mark_boxes
431:                     if (area := _box_intersection(box, mark_box))]
432:         covering_boxes = [mark_box for _, mark_box, covers_text in overlaps if covers_text]
433:         # A substantial overlap can enclose smaller marks made from the same glyphs.
434:         candidates = [
435:             (identity, covers_text) for identity, mark_box, covers_text in overlaps
436:             if covers_text or not any(
437:                 _box_intersection(mark_box, outer) == mark_box["w"] * mark_box["h"]
438:                 for outer in covering_boxes
439:             )
440:         ]
441:         for identity, covers_text in candidates:
442:             if identity in matches:
443:                 matches[identity].append((block, covers_text, len(candidates)))
444:     reasons = set()
445:     for identity, candidates in matches.items():
446:         if not candidates:
447:             continue
448:         row = selected[identity]
449:         block, covers_text, mark_count = candidates[0]
450:         if len(candidates) != 1 or mark_count != 1:
451:             row["label_reason"] = _OCR_BLOCK_AMBIGUOUS
452:             reasons.add(_OCR_BLOCK_AMBIGUOUS)
453:             continue
454:         if covers_text and len(block["text"]) <= _OCR_MARK_TEXT_LIMIT:
455:             row["name"] = block["text"]
456:     return reasons
457: 
458: 
459: def _label_retained_marks(frame, meta, rows, geometry, limits, options, *, require_inventory=False):
460:     selected = {row["id"]: row for row in rows if row["source"] == "visual" and not row["name"]}
461:     reasons = set()
462:     if not selected:
463:         return reasons
464:     indices = [index for index, (identity, _) in enumerate(geometry) if identity in selected]
465:     try:
466:         label_selected = getattr(frame, "_label_marks", None)
467:         selected_batch = callable(label_selected)
468:         inventory = (label_selected(indices, **options) if selected_batch
469:                      else frame.marks(include_ocr=True, **options))
470:         try:
471:             same_inventory = _visual_inventory(inventory, meta) == (geometry, limits)
472:         except (ValueError, KeyError, TypeError):
473:             same_inventory = False
474:         if not same_inventory:
475:             return None if require_inventory else reasons
476:         updates = []
477:         for index in indices:
478:             mark = inventory["marks"][index]
479:             label = mark.get("label") or {}
480:             name = label["text"] if label.get("trusted") is False else ""
481:             updates.append((selected[mark["id"]], name, mark.get("label_reason")))
482:         ocr = inventory.get("ocr") or {}
483:         crop_reasons = {reason for _, _, reason in updates} | {ocr.get("code"), ocr.get("reason")}
484:         unavailable = None
485:         if ocr.get("status") == "unavailable":
486:             unavailable = next((code for code in (ocr.get("reason"), ocr.get("code")) if code in _OCR_UNAVAILABLE),
487:                                "ocr_unavailable")
488:             crop_reasons.add(unavailable)
489:         if crop_reasons & _OCR_UNAVAILABLE:
490:             crop_reasons.add("ocr_unavailable")
491:         for row, name, reason in updates:
492:             row["name"] = name
493:             if not name and reason is None:
494:                 reason = unavailable
495:             if reason:
496:                 row.setdefault("label_reason", reason)
497:         if skipped := sum(reason == "ocr_label_limit" for _, _, reason in updates):
498:             # Legacy frames label the entire raw inventory in one batch.
499:             cap = len(indices) - skipped if selected_batch else sum(
500:                 mark.get("label_reason") != "ocr_label_limit" for mark in inventory["marks"]
501:             )
502:             reasons.add(f"ocr_label_limit:cap={cap},skipped={skipped}")
503:         reasons.update(crop_reasons & _OCR_LIMITATIONS)
504:     except (AttributeError, OSError, ValueError, KeyError, TypeError) as error:
505:         reason = _ocr_failure(error)
506:         if reason in _OCR_UNAVAILABLE:
507:             reasons.add("ocr_unavailable")
508:             for row in selected.values():
509:                 row.setdefault("label_reason", reason)
510:         if reason in _OCR_LIMITATIONS:
511:             reasons.add(reason)
512:     return reasons
513: 
514: 
515: def _label_targets(frame, meta, rows, geometry, limits, ocr, reason, options, *, require_inventory=False):
516:     if reason in _OCR_UNAVAILABLE:
517:         for row in rows:
518:             if row["source"] == "visual" and not row["name"]:
519:                 row.setdefault("label_reason", reason)
520:         return {"ocr_unavailable", reason}
521:     reasons = set()
522:     if blocks := ocr.get("blocks"):
523:         selected = {row["id"]: row for row in rows if row["source"] == "visual"}
524:         reasons.update(_join_ocr_blocks(selected, geometry, blocks))
525:     if require_inventory:
526:         crops = _label_retained_marks(frame, meta, rows, geometry, limits, options, require_inventory=True)
527:     else:
528:         crops = _label_retained_marks(frame, meta, rows, geometry, limits, options)
529:     return None if crops is None else reasons | crops
530: 
531: 
532: def _ocr_options(frame, languages, expires_ns):
533:     options = {} if languages is None else {"languages": languages}
534:     if expires_ns is not None and (budget := getattr(frame, "ocr_budget", None)):
535:         options["budget"] = budget(expires_ns)
536:     return options
537: 
538: 
539: def _compact_names(rows):
540:     return [dict(row, name=row["name"][:64]) for row in rows]
541: 
542: 
543: class CompactTargetPages:
544:     """Keep the compact tail in its capture order and label it as pages are read."""
545: 
546:     def __init__(self, rows, limit, label):
547:         self.rows = rows
548:         self.limit = limit
549:         self.label = label
550:         self.cursors = tuple(uuid4().hex for _ in range(0, len(rows), limit))
551:         self.rendered = {}
552: 
553:     def index(self, cursor):
554:         try:
555:             return self.cursors.index(cursor)
556:         except ValueError:
557:             return None
558: 
559:     def read(self, index, frame, expires_ns):
560:         start = index * self.limit
561:         rows = [row.copy() for row in self.rows[start:start + self.limit]]
562:         limitations = self.label(frame, rows, expires_ns)
563:         if limitations is None:
564:             return None
565:         result = {"targets": _compact_names(rows), "targets_omitted": len(self.rows) - start - len(rows)}
566:         if limitations:
567:             result["limitations"] = sorted(limitations)
568:         return rows, result
569: 
570: 
571: def _target_order(row, calculator):
572:     # Keep the basic keypad available in the calculator's smaller compact inventory.
573:     calculator_button = calculator and row["source"] == "atspi" and row["role"] == "button"
574:     return (not row["actions"], not (calculator_button and row["name"] in _CALCULATOR_KEYPAD),
575:             not row["focused"],
576:             not (calculator_button and row["name"] in _CALCULATOR_BUTTONS))
577: 
578: 
```
