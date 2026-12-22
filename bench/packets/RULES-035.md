# src/action.rs, lines 1 to 893, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/action.rs

```text
1: //! Resident-owned proposal identity, closed editor decisions and durable replay.
2: use crate::{Fault, Result, frame::digest, require, token};
3: use rustix::fs::{
4:     AtFlags, FallocateFlags, FlockOperation, Mode as FileMode, OFlags, RenameFlags, fallocate,
5:     flock, openat, renameat, renameat_with, statat, unlinkat,
6: };
7: use serde::{Deserialize, Deserializer, Serialize};
8: use serde_json::{Value, json};
9: use std::{
10:     collections::HashSet,
11:     fs::File,
12:     io::Read,
13:     os::unix::fs::{FileExt, MetadataExt},
14:     path::{Path, PathBuf},
15:     sync::{Arc, Mutex, MutexGuard},
16: };
17: 
18: #[path = "run_journal.rs"]
19: pub mod run_journal;
20: use run_journal::Spent;
21: 
22: /// Proposals in one history segment. A full, settled segment is closed and the
23: /// next proposal opens its successor.
24: const MAX_ENTRIES: usize = 32;
25: /// Closed segments that still answer with their terminals. The identities of
26: /// older ones stay spent.
27: const CLOSED_SEGMENTS: u32 = 32;
28: const MAX_JOURNAL_BYTES: usize = 512 * 1024;
29: /// More than one bounded proposal and its bounded terminal.
30: const ENTRY_ROOM: usize = 64 * 1024;
31: const MAX_FILES: usize = 4096;
32: 
33: fn nullable<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
34:     d: D,
35: ) -> std::result::Result<Option<T>, D::Error> {
36:     Option::deserialize(d)
37: }
38: #[derive(Clone, Debug, Serialize, Deserialize)]
39: #[serde(deny_unknown_fields)]
40: pub struct Decision {
41:     schema: String,
42:     observation: String,
43:     pub action: Action,
44:     expectation: Expectation,
45:     confidence: f64,
46:     #[serde(deserialize_with = "nullable")]
47:     need_reasoning: Option<bool>,
48: }
49: #[derive(Clone, Debug, Serialize, Deserialize)]
50: #[serde(deny_unknown_fields)]
51: struct Expectation {
52:     kind: String,
53:     #[serde(deserialize_with = "nullable")]
54:     region: Option<Region>,
55: }
56: #[derive(Clone, Debug, Serialize, Deserialize)]
57: #[serde(deny_unknown_fields)]
58: struct Region {
59:     x: u16,
60:     y: u16,
61:     w: u16,
62:     h: u16,
63: }
64: #[derive(Clone, Debug, Serialize, Deserialize)]
65: #[serde(deny_unknown_fields)]
66: pub struct Action {
67:     pub kind: String,
68:     #[serde(deserialize_with = "nullable")]
69:     pub(crate) x: Option<i32>,
70:     #[serde(deserialize_with = "nullable")]
71:     pub(crate) y: Option<i32>,
72:     #[serde(deserialize_with = "nullable")]
73:     pub(crate) keysym: Option<String>,
74:     #[serde(deserialize_with = "nullable")]
75:     pub text: Option<String>,
76:     #[serde(deserialize_with = "nullable")]
77:     pub ms: Option<u32>,
78:     #[serde(deserialize_with = "nullable")]
79:     pub element_id: Option<String>,
80:     #[serde(deserialize_with = "nullable")]
81:     mark_id: Option<i32>,
82:     #[serde(default, skip_serializing_if = "Option::is_none")]
83:     dx: Option<i16>,
84:     #[serde(default, skip_serializing_if = "Option::is_none")]
85:     dy: Option<i16>,
86:     #[serde(default, skip_serializing_if = "Option::is_none")]
87:     from: Option<Point>,
88:     #[serde(default, skip_serializing_if = "Option::is_none")]
89:     to: Option<Point>,
90: }
91: #[derive(Clone, Copy, Debug, Serialize, Deserialize)]
92: #[serde(deny_unknown_fields)]
93: struct Point {
94:     x: u16,
95:     y: u16,
96: }
97: 
98: #[derive(Clone, Copy)]
99: pub(crate) enum PointerAction {
100:     Scroll((u16, u16), i16, i16),
101:     Drag((u16, u16), (u16, u16)),
102:     DoubleClick((u16, u16)),
103:     RightClick((u16, u16)),
104: }
105: 
106: impl PointerAction {
107:     pub(crate) fn destination(self) -> (u16, u16) {
108:         match self {
109:             Self::Drag(_, point)
110:             | Self::Scroll(point, _, _)
111:             | Self::DoubleClick(point)
112:             | Self::RightClick(point) => point,
113:         }
114:     }
115: }
116: 
117: pub(crate) fn valid_text(text: &str, allow_return: bool) -> bool {
118:     !text.is_empty()
119:         && text.len() <= 1024
120:         && text
121:             .chars()
122:             .all(|c| !c.is_control() || allow_return && c == '\n')
123: }
124: 
125: pub(crate) fn valid_visual_text(text: &str) -> bool {
126:     !text.is_empty()
127:         && text.len() <= 1024
128:         && text
129:             .chars()
130:             .all(|c| !c.is_control() || matches!(c, '\t' | '\n'))
131: }
132: 
133: /// Chord names and their X keysyms.
134: const KEYSYMS: &[(&str, u32)] = &[
135:     ("ctrl", 0xffe3),
136:     ("shift", 0xffe1),
137:     ("home", 0xff50),
138:     ("end", 0xff57),
139:     ("left", 0xff51),
140:     ("right", 0xff53),
141:     ("up", 0xff52),
142:     ("down", 0xff54),
143:     ("backspace", 0xff08),
144:     ("delete", 0xffff),
145:     ("return", 0xff0d),
146:     ("enter", 0xff0d),
147:     ("tab", 0xff09),
148:     ("escape", 0xff1b),
149:     ("a", 0x61),
150:     ("c", 0x63),
151:     ("o", 0x6f),
152:     ("s", 0x73),
153:     ("v", 0x76),
154:     ("y", 0x79),
155:     ("z", 0x7a),
156:     ("0", 0x30),
157:     ("1", 0x31),
158:     ("2", 0x32),
159:     ("3", 0x33),
160:     ("4", 0x34),
161:     ("5", 0x35),
162:     ("6", 0x36),
163:     ("7", 0x37),
164:     ("8", 0x38),
165:     ("9", 0x39),
166:     ("plus", 0x2b),
167:     ("minus", 0x2d),
168:     ("asterisk", 0x2a),
169:     ("slash", 0x2f),
170:     ("equal", 0x3d),
171:     ("period", 0x2e),
172: ];
173: 
174: const VISUAL_KEYSYMS: &[(&str, u32)] = &[
175:     ("alt", 0xffe9),
176:     ("multiply", 0x2a),
177:     ("pageup", 0xff55),
178:     ("page_up", 0xff55),
179:     ("prior", 0xff55),
180:     ("pagedown", 0xff56),
181:     ("page_down", 0xff56),
182:     ("next", 0xff56),
183:     ("f1", 0xffbe),
184:     ("f2", 0xffbf),
185:     ("f3", 0xffc0),
186:     ("f4", 0xffc1),
187:     ("f5", 0xffc2),
188:     ("f6", 0xffc3),
189:     ("f7", 0xffc4),
190:     ("f8", 0xffc5),
191:     ("f9", 0xffc6),
192:     ("f10", 0xffc7),
193:     ("f11", 0xffc8),
194:     ("f12", 0xffc9),
195:     ("kp_enter", 0xff8d),
196:     ("kp_multiply", 0xffaa),
197:     ("kp_add", 0xffab),
198:     ("kp_separator", 0xffac),
199:     ("kp_subtract", 0xffad),
200:     ("kp_decimal", 0xffae),
201:     ("kp_divide", 0xffaf),
202:     ("kp_equal", 0xffbd),
203:     ("kp_0", 0xffb0),
204:     ("kp_1", 0xffb1),
205:     ("kp_2", 0xffb2),
206:     ("kp_3", 0xffb3),
207:     ("kp_4", 0xffb4),
208:     ("kp_5", 0xffb5),
209:     ("kp_6", 0xffb6),
210:     ("kp_7", 0xffb7),
211:     ("kp_8", 0xffb8),
212:     ("kp_9", 0xffb9),
213: ];
214: 
215: fn keysym(name: &str, visible: bool) -> Option<u32> {
216:     KEYSYMS
217:         .iter()
218:         .chain(VISUAL_KEYSYMS.iter().filter(|_| visible))
219:         .find(|(known, _)| known.eq_ignore_ascii_case(name))
220:         .map(|(_, sym)| *sym)
221:         .or_else(|| match name.as_bytes() {
222:             [letter] if visible && letter.is_ascii_alphabetic() => {
223:                 Some(u32::from(letter.to_ascii_lowercase()))
224:             }
225:             _ => None,
226:         })
227: }
228: 
229: fn visual_chord(keys: &[u32]) -> bool {
230:     const MODIFIERS: [u32; 3] = [0xffe3, 0xffe9, 0xffe1];
231:     let Some((key, modifiers)) = keys.split_last() else {
232:         return false;
233:     };
234:     let mut remaining = MODIFIERS.as_slice();
235:     !MODIFIERS.contains(key)
236:         && modifiers.iter().all(|modifier| {
237:             if let Some(index) = remaining.iter().position(|m| m == modifier) {
238:                 remaining = &remaining[index + 1..];
239:                 true
240:             } else {
241:                 false
242:             }
243:         })
244: }
245: 
246: impl Action {
247:     pub(crate) fn raster(&self) -> bool {
248:         matches!(
249:             self.kind.as_str(),
250:             "click_at"
251:                 | "type_visible"
252:                 | "key_visible"
253:                 | "scroll"
254:                 | "drag"
255:                 | "double_click"
256:                 | "right_click"
257:         )
258:     }
259: 
260:     pub(crate) fn pointer_action(&self) -> Result<PointerAction> {
261:         let invalid = || Fault::refuse("invalid_pointer_gesture");
262:         require(
263:             self.element_id.is_none()
264:                 && self.keysym.is_none()
265:                 && self.text.is_none()
266:                 && self.ms.is_none()
267:                 && (self.kind == "scroll" || self.dx.is_none() && self.dy.is_none())
268:                 && (self.kind == "drag" || self.from.is_none() && self.to.is_none()),
269:             "invalid_pointer_gesture",
270:         )?;
271:         Ok(match self.kind.as_str() {
272:             "scroll" => {
273:                 let point = self.point().ok_or_else(invalid)?;
274:                 let (dx, dy) = self.dx.zip(self.dy).ok_or_else(invalid)?;
275:                 require(
276:                     (1..=16)
277:                         .contains(&(u32::from(dx.unsigned_abs()) + u32::from(dy.unsigned_abs()))),
278:                     "invalid_scroll_delta",
279:                 )?;
280:                 PointerAction::Scroll(point, dx, dy)
281:             }
282:             "drag" => {
283:                 let (from, to) = self.from.zip(self.to).ok_or_else(invalid)?;
284:                 require(
285:                     (1..=1024).contains(&from.x.abs_diff(to.x).max(from.y.abs_diff(to.y))),
286:                     "invalid_drag_path",
287:                 )?;
288:                 PointerAction::Drag((from.x, from.y), (to.x, to.y))
289:             }
290:             "double_click" => PointerAction::DoubleClick(self.point().ok_or_else(invalid)?),
291:             "right_click" => PointerAction::RightClick(self.point().ok_or_else(invalid)?),
292:             _ => return Err(invalid()),
293:         })
294:     }
295: 
296:     pub(crate) fn chord(&self) -> Result<Vec<u32>> {
297:         let visible = self.kind == "key_visible";
298:         self.keysym
299:             .as_deref()
300:             .unwrap_or_default()
301:             .split('+')
302:             .map(|name| keysym(name, visible))
303:             .collect::<Option<Vec<_>>>()
304:             .filter(|syms| {
305:                 if visible {
306:                     return visual_chord(syms);
307:                 }
308:                 syms.len() <= 8
309:                     && (syms.len() == 1
310:                         || !syms
311:                             .iter()
312:                             .any(|sym| matches!(sym, 0x2a..=0x2b | 0x2d..=0x39 | 0x3d)))
313:                     && (matches!(syms.as_slice(), [0xffe3, 0x63 | 0x76 | 0x79 | 0x7a])
314:                         || !syms
315:                             .iter()
316:                             .any(|sym| matches!(sym, 0x63 | 0x76 | 0x79 | 0x7a)))
317:             })
318:             .ok_or_else(|| Fault::refuse("unsupported_chord"))
319:     }
320:     pub(crate) fn point(&self) -> Option<(u16, u16)> {
321:         Some((u16::try_from(self.x?).ok()?, u16::try_from(self.y?).ok()?))
322:     }
323: 
324:     pub(crate) fn program_click_id(&self) -> Option<&str> {
325:         self.element_id
326:             .as_deref()
327:             .filter(|id| self.kind == "click" && id.starts_with("click-"))
328:     }
329: }
330: #[derive(Clone, Copy, PartialEq)]
331: enum Mode {
332:     Editor,
333:     Browser,
334:     Visual,
335: }
336: #[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
337: #[serde(rename_all = "lowercase")]
338: pub(crate) enum FocusProgram {
339:     Dialog,
340:     Main,
341: }
342: 
343: fn present_focus<'de, D: Deserializer<'de>>(
344:     d: D,
345: ) -> std::result::Result<Option<FocusProgram>, D::Error> {
346:     FocusProgram::deserialize(d).map(Some)
347: }
348: 
349: #[derive(Clone, Debug, Serialize, Deserialize)]
350: #[serde(deny_unknown_fields)]
351: pub struct Proposal {
352:     pub run: String,
353:     pub proposal_id: String,
354:     pub host: String,
355:     pub session: String,
356:     pub frame: String,
357:     pub target: String,
358:     pub decision: Decision,
359:     #[serde(
360:         default,
361:         deserialize_with = "present_focus",
362:         skip_serializing_if = "Option::is_none"
363:     )]
364:     pub(crate) focus_program: Option<FocusProgram>,
365: }
366: pub fn mono_ns() -> u64 {
367:     let now = rustix::time::clock_gettime(rustix::time::ClockId::Monotonic);
368:     now.tv_sec as u64 * 1_000_000_000 + now.tv_nsec as u64
369: }
370: impl Proposal {
371:     pub fn decode(body: &str) -> Result<Box<Self>> {
372:         require(body.len() <= 16 * 1024, "proposal_too_large")?;
373:         Ok(serde_json::from_str(body)?)
374:     }
375:     pub fn check_extent(&self, w: u16, h: u16) -> Result<()> {
376:         require(
377:             self.decision.expectation.region.as_ref().is_none_or(|r| {
378:                 r.x.checked_add(r.w).is_some_and(|x| x <= w)
379:                     && r.y.checked_add(r.h).is_some_and(|y| y <= h)
380:             }),
381:             "invalid_expectation_region",
382:         )
383:     }
384:     pub(crate) fn guest_region(&self) -> Result<(u16, u16, u16, u16)> {
385:         let r = self
386:             .decision
387:             .expectation
388:             .region
389:             .as_ref()
390:             .ok_or_else(|| Fault::refuse("guest_region_required"))?;
391:         Ok((r.x, r.y, r.w, r.h))
392:     }
393:     pub(crate) fn raster_region(&self) -> Result<(u16, u16, u16, u16)> {
394:         let expectation = &self.decision.expectation;
395:         let r = expectation
396:             .region
397:             .as_ref()
398:             .filter(|r| expectation.kind == "changed_region" && r.w > 0 && r.h > 0)
399:             .ok_or_else(|| Fault::refuse("invalid_expectation_region"))?;
400:         Ok((r.x, r.y, r.w, r.h))
401:     }
402:     /// The region a visual change is awaited in (whole frame when unset); `None` expects none.
403:     pub(crate) fn expected_change(&self, w: u16, h: u16) -> Option<(u16, u16, u16, u16)> {
404:         let e = &self.decision.expectation;
405:         (e.kind != "none").then(|| {
406:             e.region
407:                 .as_ref()
408:                 .map_or((0, 0, w, h), |r| (r.x, r.y, r.w, r.h))
409:         })
410:     }
411:     pub(crate) fn expects_state_change(&self) -> bool {
412:         let e = &self.decision.expectation;
413:         e.kind == "state_change" && e.region.is_none()
414:     }
415:     pub fn normalize(&mut self) -> Result<String> {
416:         self.normalize_for(Mode::Editor)
417:     }
418: 
419:     /// Coordinates, chords and text for an owned visual binding; the frame grant is the target.
420:     pub fn normalize_visual(&mut self) -> Result<String> {
421:         self.normalize_for(Mode::Visual)
422:     }
423: 
424:     /// The caller must still check the element against the binding's issued grant.
425:     pub fn normalize_browser_click(&mut self) -> Result<String> {
426:         require(self.decision.action.kind == "click", "unsupported_action")?;
427:         self.normalize_for(Mode::Browser)
428:     }
429: 
430:     fn normalize_for(&mut self, m: Mode) -> Result<String> {
431:         if self.decision.action.raster() {
432:             require(
433:                 m == Mode::Visual && self.decision.action.element_id.is_none(),
434:                 "unsupported_action",
435:             )?;
436:             self.raster_region()?;
437:         }
438:         require(
439:             self.focus_program.is_none()
440:                 || m == Mode::Visual
441:                     && self.expects_state_change()
442:                     && matches!(self.decision.action.kind.as_str(), "key" | "click"),
443:             "unsupported_action",
444:         )?;
445:         let d = &mut self.decision;
446:         require(
447:             d.schema == "cu.action/v1"
448:                 && (0.0..=1.0).contains(&d.confidence)
449:                 && matches!(
450:                     d.expectation.kind.as_str(),
451:                     "changed_region" | "state_change" | "none"
452:                 )
453:                 && (m != Mode::Visual
454:                     || d.expectation.kind != "changed_region"
455:                     || d.expectation.region.is_some())
456:                 && d.expectation.region.as_ref().is_none_or(|r| {
457:                     r.w > 0
458:                         && r.h > 0
459:                         && r.x.checked_add(r.w).is_some()
460:                         && r.y.checked_add(r.h).is_some()
461:                 }),
462:             "invalid_decision",
463:         )?;
464:         let a = &mut d.action;
465:         let pointed = match m {
466:             Mode::Visual => matches!(
467:                 a.kind.as_str(),
468:                 "click" | "click_at" | "scroll" | "double_click" | "right_click"
469:             ),
470:             _ => a.kind == "guest_click",
471:         };
472:         require(
473:             (pointed || a.x.is_none() && a.y.is_none()) && a.mark_id.is_none(),
474:             "unsupported_coordinates",
475:         )?;
476:         require(
477:             matches!(a.kind.as_str(), "scroll" | "drag")
478:                 || (a.dx.is_none() && a.dy.is_none() && a.from.is_none() && a.to.is_none()),
479:             "invalid_pointer_gesture",
480:         )?;
481:         match a.kind.as_str() {
482:             "guest_click" | "guest_key" if m != Mode::Visual => {
483:                 require(
484:                     d.expectation.kind == "changed_region"
485:                         && d.expectation.region.is_some()
486:                         && a.text.is_none()
487:                         && a.ms.is_none()
488:                         && a.element_id.is_none()
489:                         && if a.kind == "guest_click" {
490:                             a.x.is_some() && a.y.is_some() && a.keysym.is_none()
491:                         } else {
492:                             a.keysym.as_deref().is_some_and(|s| {
493:                                 s.len() == 1 && (0x20..=0x7e).contains(&s.as_bytes()[0])
494:                             })
495:                         },
496:                     "invalid_guest_gesture",
497:                 )?;
498:             }
499:             "click" if m == Mode::Browser => require(
500:                 a.text.is_none()
501:                     && a.keysym.is_none()
502:                     && a.ms.is_none()
503:                     && a.element_id.as_deref().is_some_and(valid_id)
504:                     && d.expectation.kind == "state_change"
505:                     && d.expectation.region.is_none(),
506:                 "invalid_browser_click",
507:             )?,
508:             "click" | "click_at" if m == Mode::Visual => {
509:                 let target = match a.program_click_id() {
510:                     Some(id) => {
511:                         a.x.is_none()
512:                             && a.y.is_none()
513:                             && valid_id(id)
514:                             && self.focus_program.is_none()
515:                     }
516:                     None => a.point().is_some(),
517:                 };
518:                 require(
519:                     a.text.is_none() && a.keysym.is_none() && a.ms.is_none() && target,
520:                     "invalid_visual_click",
521:                 )?;
522:             }
523:             "type" | "type_visible" => require(
524:                 a.keysym.is_none()
525:                     && a.ms.is_none()
526:                     && a.text.as_ref().is_some_and(|s| {
527:                         // A visual text may be whitespace alone; an editor edit must be observable.
528:                         let kept = if m == Mode::Visual {
529:                             s.as_str()
530:                         } else {
531:                             s.trim()
532:                         };
533:                         !kept.is_empty()
534:                             && if m == Mode::Visual && a.kind == "type_visible" {
535:                                 valid_visual_text(s)
536:                             } else {
537:                                 valid_text(s, true)
538:                             }
539:                     }),
540:                 "invalid_text",
541:             )?,
542:             "scroll" | "drag" | "double_click" | "right_click" => {
543:                 a.pointer_action()?;
544:             }
545:             "copy" | "paste" if m == Mode::Visual => require(
546:                 d.expectation.kind == "state_change"
547:                     && d.expectation.region.is_none()
548:                     && a.keysym.is_none()
549:                     && a.text.is_none()
550:                     && a.ms.is_none()
551:                     && a.element_id.is_none(),
552:                 "invalid_clipboard_action",
553:             )?,
554:             "key" | "key_visible" => {
555:                 require(
556:                     a.text.is_none()
557:                         && a.ms.is_none()
558:                         && (m == Mode::Visual
559:                             || a.keysym
560:                                 .as_deref()
561:                                 .is_some_and(|s| s.eq_ignore_ascii_case("ctrl+s"))),
562:                     "unsupported_chord",
563:                 )?;
564:                 match (a.kind.as_str(), a.chord()?.as_slice()) {
565:                     ("key_visible", [0xffe3, 0x63]) => {
566:                         return Err(Fault::refuse("invalid_clipboard_action"));
567:                     }
568:                     ("key", [0xffe3, 0x63 | 0x76]) => require(
569:                         d.expectation.kind == "state_change" && d.expectation.region.is_none(),
570:                         "invalid_clipboard_action",
571:                     )?,
572:                     _ => {}
573:                 }
574:                 a.keysym = a.keysym.as_deref().map(str::to_ascii_lowercase);
575:             }
576:             "wait" | "done" => require(
577:                 a.text.is_none()
578:                     && a.keysym.is_none()
579:                     && a.element_id.is_none()
580:                     && if a.kind == "wait" {
581:                         a.ms.is_some_and(|ms| ms <= 1000)
582:                     } else {
583:                         a.ms.is_none()
584:                     },
585:                 "invalid_control",
586:             )?,
587:             _ => return Err(Fault::refuse("unsupported_action")),
588:         }
589:         require(
590:             valid_id(&self.run) && valid_id(&self.proposal_id),
591:             "invalid_identifier",
592:         )?;
593:         Ok(digest(&serde_json::to_vec(self)?))
594:     }
595: }
596: pub fn valid_id(s: &str) -> bool {
597:     !s.is_empty()
598:         && s.len() <= 128
599:         && s.bytes()
600:             .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
601: }
602: #[derive(Serialize, Deserialize)]
603: #[serde(deny_unknown_fields)]
604: pub struct Entry {
605:     pub proposal: Proposal,
606:     pub digest: String,
607:     pub terminal: Option<Value>,
608:     #[serde(default, skip_serializing_if = "first_segment")]
609:     segment: u32,
610:     #[serde(skip)]
611:     closed: Option<Closed>,
612: }
613: impl Entry {
614:     fn answer(&self, digest: &str) -> Result<Value> {
615:         require(self.digest == digest, "proposal_body_changed")?;
616:         Ok(self.terminal.clone().unwrap_or_else(
617:             || json!({"status":"unknown","reason":"intent_without_terminal","dispatch_count":null}),
618:         ))
619:     }
620: }
621: fn first_segment(segment: &u32) -> bool {
622:     *segment == 0
623: }
624: 
625: /// Read access to the segments behind a live history.
626: #[derive(Clone)]
627: struct Closed {
628:     dir: Arc<File>,
629:     spent: Arc<Mutex<Spent>>,
630: }
631: impl Closed {
632:     fn lookup(&self, run: &str, live: u32, id: &str, digest: &str) -> Result<Option<Value>> {
633:         let known = self
634:             .spent
635:             .lock()
636:             .map_err(|_| Fault::refuse("run_fenced"))?
637:             .contains(&self.dir, spent_proposal(run, id)?)?;
638:         if !known {
639:             return Ok(None);
640:         }
641:         for segment in (live.saturating_sub(CLOSED_SEGMENTS)..live).rev() {
642:             let Some((_, bytes)) = read_private(
643:                 &self.dir,
644:                 &history_name(run, Some(segment)),
645:                 MAX_JOURNAL_BYTES,
646:             )?
647:             else {
648:                 break;
649:             };
650:             let history: History = unseal(&bytes)?;
651:             require(
652:                 history.run == run && history.segment()? == segment,
653:                 "corrupt_journal",
654:             )?;
655:             if let Some(entry) = history.find(id) {
656:                 return entry.answer(digest).map(Some);
657:             }
658:         }
659:         Err(Fault::refuse("proposal_retired"))
660:     }
661: }
662: 
663: /// The live segment has the history's own name. A closed one adds its ordinal.
664: fn history_name(run: &str, closed: Option<u32>) -> String {
665:     let key = digest(run.as_bytes());
666:     closed.map_or_else(
667:         || format!("act-{key}.json"),
668:         |segment| format!("act-{key}.{segment}.json"),
669:     )
670: }
671: 
672: fn spent_proposal(run: &str, id: &str) -> Result<u128> {
673:     run_journal::spent_id(&digest(&serde_json::to_vec(&("proposal", run, id))?))
674: }
675: 
676: #[derive(Serialize, Deserialize)]
677: #[serde(deny_unknown_fields)]
678: pub struct History {
679:     pub run: String,
680:     pub host: String,
681:     pub session: String,
682:     pub entries: Vec<Entry>,
683: }
684: impl History {
685:     pub fn lookup(&self, id: &str, digest: &str) -> Result<Option<Value>> {
686:         if let Some(entry) = self.find(id) {
687:             return entry.answer(digest).map(Some);
688:         }
689:         match self.entries.first() {
690:             Some(Entry {
691:                 closed: Some(closed),
692:                 segment,
693:                 ..
694:             }) => closed.lookup(&self.run, *segment, id, digest),
695:             _ => Ok(None),
696:         }
697:     }
698:     fn find(&self, id: &str) -> Option<&Entry> {
699:         self.entries.iter().find(|e| e.proposal.proposal_id == id)
700:     }
701:     /// Every entry of one file belongs to the same segment.
702:     fn segment(&self) -> Result<u32> {
703:         let segment = self.entries.first().map_or(0, |e| e.segment);
704:         require(
705:             self.entries.iter().all(|e| e.segment == segment),
706:             "corrupt_journal",
707:         )?;
708:         Ok(segment)
709:     }
710:     fn full(&self) -> Result<bool> {
711:         Ok(self.entries.len() >= MAX_ENTRIES
712:             || serde_json::to_vec(self)?.len() > MAX_JOURNAL_BYTES - ENTRY_ROOM)
713:     }
714:     pub(crate) fn settled(&self) -> Result<()> {
715:         require(
716:             self.entries.iter().all(|e| {
717:                 e.terminal.as_ref().is_some_and(|t| {
718:                     matches!(
719:                         t["status"].as_str(),
720:                         Some("settled" | "refused" | "unproved")
721:                     )
722:                 })
723:             }),
724:             "run_fenced",
725:         )
726:     }
727:     pub fn admit(&mut self, proposal: &Proposal, digest: &str) -> Result<()> {
728:         // An open or uncertain entry keeps its fence, also in a full segment.
729:         self.settled()?;
730:         let (mut segment, closed) = self
731:             .entries
732:             .first()
733:             .map_or((0, None), |e| (e.segment, e.closed.clone()));
734:         if self.full()? {
735:             segment = segment
736:                 .checked_add(1)
737:                 .ok_or_else(|| Fault::refuse("proposal_limit"))?;
738:             // Ledger::write closes the durable copy before this one replaces it.
739:             self.entries.clear();
740:         }
741:         self.entries.push(Entry {
742:             proposal: proposal.clone(),
743:             digest: digest.into(),
744:             terminal: None,
745:             segment,
746:             closed,
747:         });
748:         Ok(())
749:     }
750: }
751: // The paired Lab can sample the resident's own syncs and fail the next
752: // segment allocation on the executing thread, including through Service.
753: #[cfg(test)]
754: thread_local! {
755:     static SEGMENT_FAULT: std::cell::Cell<Option<rustix::io::Errno>> = const { std::cell::Cell::new(None) };
756:     static AFTER_SYNC: std::cell::Cell<fn(&File, u64)> = const { std::cell::Cell::new(|_, _| {}) };
757: }
758: 
759: /// Lock the work directory inode, including services started on alternate socket names.
760: pub struct Ledger {
761:     dir: Arc<File>,
762:     path: PathBuf,
763:     // flock excludes other residents, not concurrent jobs in this one. Hold
764:     // this guard only over file transactions, never over native input.
765:     in_flight: Mutex<HashSet<String>>,
766:     // Always taken after in_flight, or alone by a history lookup.
767:     spent: Arc<Mutex<Spent>>,
768:     #[cfg(test)]
769:     before_sync: fn(&File) -> std::io::Result<()>,
770: }
771: impl Drop for Ledger {
772:     // A descriptor inherited by a forked child can outlive close until its
773:     // exec, so release the lock on the pinned descriptor, not by last close.
774:     fn drop(&mut self) {
775:         let _ = flock(&self.dir, FlockOperation::Unlock);
776:     }
777: }
778: impl Ledger {
779:     pub fn new(path: &Path) -> Result<Self> {
780:         let dir = Arc::new(File::from(
781:             rustix::fs::open(
782:                 path,
783:                 OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
784:                 FileMode::empty(),
785:             )
786:             .map_err(Fault::runtime)?,
787:         ));
788:         flock(&dir, FlockOperation::NonBlockingLockExclusive)
789:             .map_err(|_| Fault::refuse("work_directory_busy"))?;
790:         Ok(Self {
791:             dir,
792:             path: path.into(),
793:             in_flight: Mutex::default(),
794:             spent: Arc::default(),
795:             #[cfg(test)]
796:             before_sync: |_| Ok(()),
797:         })
798:     }
799:     fn transaction(&self) -> Result<MutexGuard<'_, HashSet<String>>> {
800:         self.in_flight
801:             .lock()
802:             .map_err(|_| Fault::refuse("run_fenced"))
803:     }
804:     fn spent(&self) -> Result<MutexGuard<'_, Spent>> {
805:         self.spent.lock().map_err(|_| Fault::refuse("run_fenced"))
806:     }
807:     fn check_dir(&self) -> Result<()> {
808:         let m = self.dir.metadata()?;
809:         let p = std::fs::symlink_metadata(&self.path)?;
810:         require(
811:             p.is_dir()
812:                 && (m.dev(), m.ino()) == (p.dev(), p.ino())
813:                 && m.mode() & 0o777 == 0o700
814:                 && m.uid() == rustix::process::getuid().as_raw(),
815:             "ledger_directory_changed",
816:         )
817:     }
818:     fn name(&self, run: &str) -> Result<String> {
819:         require(valid_id(run), "invalid_run")?;
820:         self.check_dir()?;
821:         Ok(history_name(run, None))
822:     }
823:     pub(crate) fn check_unused(&self, run: &str) -> Result<()> {
824:         self.require_absent(&self.name(run)?, "run_exists")
825:     }
826:     fn require_absent(&self, name: &str, occupied: &str) -> Result<()> {
827:         match statat(&self.dir, name, AtFlags::SYMLINK_NOFOLLOW) {
828:             Err(rustix::io::Errno::NOENT) => Ok(()),
829:             Ok(_) => Err(Fault::refuse(occupied)),
830:             Err(error) => Err(Fault::runtime(error)),
831:         }
832:     }
833:     pub fn read(&self, run: &str) -> Result<History> {
834:         let name = self.name(run)?;
835:         let mut history: History = self
836:             .read_record(&name)?
837:             .ok_or_else(|| Fault::refuse("journal_unavailable"))?;
838:         require(history.run == run, "corrupt_journal")?;
839:         history.segment()?;
840:         if let Some(first) = history.entries.first_mut() {
841:             first.closed = Some(Closed {
842:                 dir: self.dir.clone(),
843:                 spent: self.spent.clone(),
844:             });
845:         }
846:         Ok(history)
847:     }
848:     fn read_record<T: serde::de::DeserializeOwned + Serialize>(
849:         &self,
850:         name: &str,
851:     ) -> Result<Option<T>> {
852:         let Some((_, bytes)) = self.read_file(name)? else {
853:             return Ok(None);
854:         };
855:         Ok(Some(unseal(&bytes)?))
856:     }
857: 
858:     fn read_file(&self, name: &str) -> Result<Option<(File, Vec<u8>)>> {
859:         read_private(&self.dir, name, MAX_JOURNAL_BYTES)
860:     }
861:     /// Reserve directory entries. Under pressure the oldest finished runs that
862:     /// have already been reported give up theirs.
863:     fn reserve(&self, count: usize) -> Result<()> {
864:         loop {
865:             match self.reserve_files(count) {
866:                 Err(full) if full.code == "journal_capacity" => {
867:                     if !self.retire_runs()? {
868:                         return Err(full);
869:                     }
870:                 }
871:                 other => return other,
872:             }
873:         }
874:     }
875:     fn reserve_files(&self, count: usize) -> Result<()> {
876:         let mut available = MAX_FILES;
877:         for entry in std::fs::read_dir(&self.path)? {
878:             entry?;
879:             require(available > count, "journal_capacity")?;
880:             available -= 1;
881:         }
882:         Ok(())
883:     }
884:     fn sync(&self, file: &File) -> Result<()> {
885:         #[cfg(test)]
886:         (self.before_sync)(file)?;
887:         #[cfg(test)]
888:         let start = std::time::Instant::now();
889:         file.sync_all()?;
890:         #[cfg(test)]
891:         AFTER_SYNC.get()(file, crate::frame::ns(start));
892:         Ok(())
893:     }
```
