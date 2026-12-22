# src/run_grounding.rs, lines 1 to 900, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/run_grounding.rs

```text
1: //! Run-local grounding. Only the binding's writer can issue or spend a private
2: //! publication. The issued observation anchors templates and the first input.
3: //! A settled input hands its independently confirmed publication to the next.
4: use super::*;
5: use crate::{
6:     atspi::run_ax as ax,
7:     cdp::current_control,
8:     run_protocol::{
9:         Action as RunAction, Anchor, Expect, Locator, Predicate, Receipt, Rect, Relation, Step,
10:         StepStatus,
11:     },
12:     run_reactor::{Probe, Source, Watermark},
13: };
14: use atspi_common::{RelationType, Role};
15: use std::io::IoSlice;
16: 
17: type Pixel = (u16, u16);
18: 
19: fn contains(outer: Rect, inner: Rect) -> bool {
20:     inner.w > 0
21:         && inner.h > 0
22:         && inner
23:             .x
24:             .checked_sub(outer.x)
25:             .is_some_and(|x| x.checked_add(inner.w).is_some_and(|r| r <= outer.w))
26:         && inner
27:             .y
28:             .checked_sub(outer.y)
29:             .is_some_and(|y| y.checked_add(inner.h).is_some_and(|b| b <= outer.h))
30: }
31: 
32: fn extent(w: u16, h: u16) -> Rect {
33:     Rect {
34:         x: 0,
35:         y: 0,
36:         w: w.into(),
37:         h: h.into(),
38:     }
39: }
40: 
41: /// A checked, tightly packed RGB rectangle, in observation coordinates. A
42: /// narrow read may only answer a question wholly inside its actual extent.
43: #[derive(Clone, Copy)]
44: pub(super) struct Plane<'a> {
45:     area: Rect,
46:     rgb: &'a [u8],
47: }
48: 
49: impl<'a> Plane<'a> {
50:     pub(super) fn new(area: Rect, rgb: &'a [u8]) -> Result<Self> {
51:         require(
52:             contains(extent(u16::MAX, u16::MAX), area)
53:                 && frame::extent(area.w as u16, area.h as u16)? == rgb.len(),
54:             "invalid_extent",
55:         )?;
56:         Ok(Self { area, rgb })
57:     }
58: 
59:     fn row(self, x: u32, y: u32, w: u32) -> &'a [u8] {
60:         let start = ((y - self.area.y) * self.area.w + (x - self.area.x)) as usize * 3;
61:         &self.rgb[start..start + w as usize * 3]
62:     }
63: 
64:     fn copy(self, area: Rect) -> Result<Vec<u8>> {
65:         require(contains(self.area, area), "outside_frame")?;
66:         let mut bytes = Vec::with_capacity(area.w as usize * area.h as usize * 3);
67:         for y in area.y..area.y + area.h {
68:             bytes.extend_from_slice(self.row(area.x, y, area.w));
69:         }
70:         Ok(bytes)
71:     }
72: }
73: 
74: /// Horspool on one discriminating RGB row. The jump table is just a filter:
75: /// collisions shorten a jump, and only complete byte equality can produce a hit.
76: pub(super) struct Template {
77:     frame: Rect,
78:     source: Rect,
79:     search: Rect,
80:     offset: (u32, u32),
81:     bytes: Vec<u8>,
82:     probe: u32,
83:     prefix: usize,
84:     background: [u8; 3],
85:     skip: [u16; 257],
86:     wait: Duration,
87: }
88: 
89: fn bucket(pixel: &[u8], background: [u8; 3]) -> usize {
90:     // Keep an unrelated colour from shortening every jump on a flat
91:     // background. All other collisions still take the shorter safe jump.
92:     if pixel == background {
93:         256
94:     } else {
95:         (pixel[0] ^ pixel[1].rotate_left(3) ^ pixel[2].rotate_left(5)) as usize
96:     }
97: }
98: 
99: impl Template {
100:     pub(super) fn new(frame: Plane<'_>, locator: &Locator) -> Result<Self> {
101:         let Locator::Match {
102:             r#ref,
103:             search,
104:             offset,
105:             await_ms,
106:         } = locator
107:         else {
108:             return Err(Fault::refuse("invalid_match"));
109:         };
110:         let source = r#ref.r#box;
111:         require(
112:             contains(frame.area, source)
113:                 && contains(frame.area, *search)
114:                 && source.w <= search.w
115:                 && source.h <= search.h
116:                 && offset.x < source.w
117:                 && offset.y < source.h
118:                 && *await_ms > 0,
119:             "invalid_match",
120:         )?;
121:         let bytes = frame.copy(source)?;
122:         let stride = source.w as usize * 3;
123:         // A rounded corner can end in several background pixels. Using
124:         // that row verbatim makes the search advance one pixel at a time
125:         // over every blank line. Sample only to choose a useful row and
126:         // prefix. The skip distances below use its actual RGB bytes.
127:         let mut samples = Vec::with_capacity(32 * 32);
128:         for y in (search.y..search.y + search.h).step_by(search.h.div_ceil(32) as usize) {
129:             let row = frame.row(search.x, y, search.w);
130:             samples.extend(
131:                 row.as_chunks::<3>()
132:                     .0
133:                     .iter()
134:                     .step_by(search.w.div_ceil(32) as usize)
135:                     .copied(),
136:             );
137:         }
138:         samples.sort_unstable();
139:         let background = samples
140:             .chunk_by(|a, b| a == b)
141:             .max_by_key(|run| run.len())
142:             .ok_or_else(|| Fault::refuse("invalid_match"))?[0];
143:         let (probe, len, _) = bytes
144:             .chunks_exact(stride)
145:             .enumerate()
146:             .map(|(i, row)| {
147:                 let pixels = row.as_chunks::<3>().0;
148:                 let len = pixels
149:                     .iter()
150:                     .rposition(|p| *p != background)
151:                     .map_or(pixels.len(), |last| last + 1);
152:                 let run = pixels[..len]
153:                     .iter()
154:                     .rev()
155:                     .take_while(|p| **p != background)
156:                     .count();
157:                 let transitions = pixels.windows(2).filter(|pair| pair[0] != pair[1]).count();
158:                 (i, len, (run, transitions))
159:             })
160:             .max_by_key(|&(_, _, score)| score)
161:             .ok_or_else(|| Fault::refuse("invalid_match"))?;
162:         let prefix = len * 3;
163:         let mut skip = [len as u16; 257];
164:         let anchor = &bytes[probe * stride..probe * stride + prefix];
165:         for (i, pixel) in anchor[..prefix - 3].as_chunks::<3>().0.iter().enumerate() {
166:             skip[bucket(pixel, background)] = (len - 1 - i) as u16;
167:         }
168:         Ok(Self {
169:             frame: frame.area,
170:             source,
171:             search: *search,
172:             offset: (offset.x, offset.y),
173:             bytes,
174:             probe: probe as u32,
175:             prefix,
176:             background,
177:             skip,
178:             wait: Duration::from_millis((*await_ms).into()),
179:         })
180:     }
181: 
182:     fn exact_at(&self, image: Plane<'_>, area: Rect) -> Result<bool> {
183:         require(
184:             contains(image.area, area) && (area.w, area.h) == (self.source.w, self.source.h),
185:             "incomplete_search",
186:         )?;
187:         Ok(self
188:             .bytes
189:             .chunks_exact(area.w as usize * 3)
190:             .enumerate()
191:             .all(|(dy, expected)| image.row(area.x, area.y + dy as u32, area.w) == expected))
192:     }
193: 
194:     /// The dirty rectangle only selects the first scan line. In particular
195:     /// the wraparound pass still tests placements outside and straddling it.
196:     pub(super) fn find(
197:         &self,
198:         image: Plane<'_>,
199:         dirty: Option<Rect>,
200:         end: Instant,
201:     ) -> Result<Option<Rect>> {
202:         let search = self.search;
203:         require(contains(image.area, search), "incomplete_search")?;
204:         let Rect { w, h, .. } = self.source;
205:         let x_end = search.x + search.w - w;
206:         let y_end = search.y + search.h - h;
207:         let first = dirty
208:             .filter(|d| contains(self.frame, *d))
209:             .map_or(search.y, |d| d.y.clamp(search.y, y_end));
210:         let stride = w as usize * 3;
211:         let start = self.probe as usize * stride;
212:         let probe = &self.bytes[start..start + self.prefix];
213:         let tail = &probe[self.prefix - 3..];
214:         let mut hit = None;
215:         for y in (first..=y_end).chain(search.y..first) {
216:             require(Instant::now() < end, "match_timeout")?;
217:             let row = image.row(search.x, y + self.probe, search.w);
218:             let mut x = search.x;
219:             while x <= x_end {
220:                 let left = (x - search.x) as usize * 3;
221:                 let right = left + self.prefix;
222:                 let last = &row[right - 3..right];
223:                 if last == tail && &row[left..right] == probe {
224:                     let at = Rect { x, y, w, h };
225:                     let matched = self.exact_at(image, at)?;
226:                     require(Instant::now() < end, "match_timeout")?;
227:                     if matched {
228:                         require(hit.is_none(), "ambiguous_target")?;
229:                         hit = Some(at);
230:                     }
231:                 }
232:                 x += u32::from(self.skip[bucket(last, self.background)]);
233:             }
234:         }
235:         require(Instant::now() < end, "match_timeout")?;
236:         Ok(hit)
237:     }
238: 
239:     /// Translate the issued expectation once, preserving its displacement
240:     /// from ref.box. This is independent of the click offset inside the box.
241:     pub(super) fn resolve(&self, hit: Rect, effect: Rect) -> Result<(Pixel, Rect)> {
242:         require(
243:             contains(self.search, hit)
244:                 && (hit.w, hit.h) == (self.source.w, self.source.h)
245:                 && contains(self.frame, effect),
246:             "outside_frame",
247:         )?;
248:         let translate = |v, from, to| {
249:             u32::try_from(i64::from(v) - i64::from(from) + i64::from(to))
250:                 .map_err(|_| Fault::refuse("outside_frame"))
251:         };
252:         let region = Rect {
253:             x: translate(effect.x, self.source.x, hit.x)?,
254:             y: translate(effect.y, self.source.y, hit.y)?,
255:             ..effect
256:         };
257:         require(contains(self.frame, region), "outside_frame")?;
258:         Ok((
259:             (
260:                 (hit.x + self.offset.0) as u16,
261:                 (hit.y + self.offset.1) as u16,
262:             ),
263:             region,
264:         ))
265:     }
266: }
267: 
268: // A whole-drawable RawRectangles subscription. Use the existing X reader,
269: // including drains done inside capture, so structural events stay ordered.
270: // Missing, stale, synthetic or dropped hints cannot remove any placement.
271: pub(super) struct SearchDamage {
272:     x: Arc<X>,
273:     opcode: u8,
274:     event: u8,
275:     drawable: u32,
276:     id: u32,
277:     dirty: Option<Rect>,
278:     // The Lab lane keeps every rectangle in arrival order. None after more
279:     // than it can hold: ordered coverage is then lost, never assumed.
280:     #[cfg(test)]
281:     ordered: Option<Vec<(u16, u16, u16, u16)>>,
282: }
283: 
284: #[cfg(test)]
285: impl SearchDamage {
286:     const ORDERED_LIMIT: usize = 256;
287: 
288:     pub(super) fn lane(x: &Arc<X>, drawable: u32) -> Result<Option<Self>> {
289:         Ok(Self::arm(x, drawable)?.map(|mut damage| {
290:             damage.ordered = Some(Vec::new());
291:             damage
292:         }))
293:     }
294: 
295:     /// Everything read since the previous call, in order.
296:     pub(super) fn ordered(&mut self) -> Option<Vec<(u16, u16, u16, u16)>> {
297:         self.ordered.as_mut().map(std::mem::take)
298:     }
299: }
300: 
301: impl SearchDamage {
302:     fn request<const N: usize>(opcode: u8, minor: u8, word: u32) -> [u8; N] {
303:         let mut bytes = [0; N];
304:         bytes[..2].copy_from_slice(&[opcode, minor]);
305:         bytes[2..4].copy_from_slice(&((N / 4) as u16).to_ne_bytes());
306:         bytes[4..8].copy_from_slice(&word.to_ne_bytes());
307:         bytes
308:     }
309: 
310:     fn arm(x: &Arc<X>, drawable: u32) -> Result<Option<Self>> {
311:         let Some(info) = x.extension_information("DAMAGE")? else {
312:             return Ok(None);
313:         };
314:         let opcode = info.major_opcode;
315:         let version = Self::request::<12>(opcode, 0, 1);
316:         let reply = x
317:             .send_request_with_reply::<u8>(&[IoSlice::new(&version)], vec![])?
318:             .raw_reply()?;
319:         if reply.len() != 32 || reply[8..12] != 1u32.to_ne_bytes() {
320:             return Ok(None);
321:         }
322:         let id = x.generate_id().map_err(Fault::runtime)?;
323:         let mut create = Self::request::<16>(opcode, 1, id);
324:         create[8..12].copy_from_slice(&drawable.to_ne_bytes());
325:         x.send_request_without_reply(&[IoSlice::new(&create)], vec![])?
326:             .check()?;
327:         Ok(Some(Self {
328:             x: Arc::clone(x),
329:             opcode,
330:             event: info.first_event,
331:             drawable,
332:             id,
333:             dirty: None,
334:             #[cfg(test)]
335:             ordered: None,
336:         }))
337:     }
338: 
339:     pub(super) fn note(&mut self, event: &Event) {
340:         if let Event::Unknown(bytes) = event
341:             && bytes.len() == 32
342:             && bytes[0] == self.event
343:             && bytes[1] & 0x7f == 0
344:             && bytes[4..8] == self.drawable.to_ne_bytes()
345:             && bytes[8..12] == self.id.to_ne_bytes()
346:         {
347:             let at = |i| u32::from(u16::from_ne_bytes([bytes[i], bytes[i + 1]]));
348:             #[cfg(test)]
349:             if let Some(all) = &mut self.ordered {
350:                 if all.len() < Self::ORDERED_LIMIT {
351:                     all.push((at(16) as u16, at(18) as u16, at(20) as u16, at(22) as u16));
352:                 } else {
353:                     self.ordered = None;
354:                 }
355:             }
356:             self.dirty = Some(Rect {
357:                 x: at(16),
358:                 y: at(18),
359:                 w: at(20),
360:                 h: at(22),
361:             });
362:         }
363:     }
364: }
365: 
366: impl Drop for SearchDamage {
367:     fn drop(&mut self) {
368:         let destroy = Self::request::<8>(self.opcode, 2, self.id);
369:         if let Ok(cookie) = self
370:             .x
371:             .send_request_without_reply(&[IoSlice::new(&destroy)], vec![])
372:         {
373:             cookie.ignore_error();
374:         }
375:     }
376: }
377: 
378: fn tuple(r: Rect) -> (u16, u16, u16, u16) {
379:     (r.x as u16, r.y as u16, r.w as u16, r.h as u16)
380: }
381: 
382: fn union(a: Rect, b: Rect) -> Rect {
383:     let (x, y) = (a.x.min(b.x), a.y.min(b.y));
384:     Rect {
385:         x,
386:         y,
387:         w: (a.x + a.w).max(b.x + b.w) - x,
388:         h: (a.y + a.h).max(b.y + b.h) - y,
389:     }
390: }
391: 
392: fn padded(r: Rect, frame: Rect, pad: u32) -> Rect {
393:     let (x, y) = (r.x.saturating_sub(pad), r.y.saturating_sub(pad));
394:     Rect {
395:         x,
396:         y,
397:         w: (r.x + r.w + pad).min(frame.w) - x,
398:         h: (r.y + r.h + pad).min(frame.h) - y,
399:     }
400: }
401: 
402: /// Called with the server already grabbed. Browser publications are screen
403: /// composites. A drawable read (or another grab) would change that contract.
404: fn read_pixels(x: &X, w: &Witness, browser: bool, area: Rect) -> Result<Vec<u8>> {
405:     require(contains(extent(w.width, w.height), area), "outside_frame")?;
406:     if !browser {
407:         return x11::captured_region(x, w, tuple(area));
408:     }
409:     let setup = x.setup();
410:     let screen = &setup.roots[0];
411:     let origin = |base: i16, delta: u32| {
412:         i16::try_from(i64::from(base) + i64::from(delta))
413:             .map_err(|_| Fault::refuse("outside_frame"))
414:     };
415:     let (_, _, width, height) = tuple(area);
416:     let reply = x
417:         .get_image(
418:             ImageFormat::Z_PIXMAP,
419:             screen.root,
420:             origin(w.x, area.x)?,
421:             origin(w.y, area.y)?,
422:             width,
423:             height,
424:             u32::MAX,
425:         )?
426:         .reply()?;
427:     require(
428:         reply.depth == screen.root_depth && reply.visual == screen.root_visual,
429:         "visual_mismatch",
430:     )?;
431:     let format = setup
432:         .pixmap_formats
433:         .iter()
434:         .find(|f| f.depth == reply.depth)
435:         .ok_or_else(|| Fault::refuse("unsupported_layout"))?;
436:     let visual = screen
437:         .allowed_depths
438:         .iter()
439:         .filter(|d| d.depth == reply.depth)
440:         .flat_map(|d| &d.visuals)
441:         .find(|v| v.visual_id == reply.visual)
442:         .ok_or_else(|| Fault::refuse("unsupported_visual"))?;
443:     frame::normalize(
444:         width,
445:         height,
446:         *format,
447:         *visual,
448:         setup.image_byte_order,
449:         &reply.data,
450:     )
451: }
452: 
453: #[derive(Default, Debug, Clone, Copy)]
454: pub(super) struct Trace {
455:     pub full: u32,
456:     pub narrow: u32,
457:     pub field_reads: u32,
458:     pub walks: u32,
459:     pub reused: u32,
460:     pub damage_hints: u32,
461:     pub successor_ns: u64,
462: }
463: 
464: struct Receiver {
465:     hit: x11::Hit,
466:     geometry: Vec<[i32; 5]>,
467:     focus: u32,
468: }
469: 
470: impl Receiver {
471:     fn read(b: &Binding, point: Pixel) -> Result<Self> {
472:         let owners = b
473:             .program
474:             .as_ref()
475:             .map(|p| p.owners(&b.x, &b.w))
476:             .transpose()?;
477:         x11::grabbed(&b.x, || {
478:             if b.owned_browser.is_some() {
479:                 require(
480:                     x11::browser_surface(&b.x, &b.w)?.is_empty(),
481:                     "stale_browser_target",
482:                 )?;
483:             } else {
484:                 x11::unobscured(&b.x, &b.w)?;
485:             }
486:             let hit = x11::program_hit(&b.x, &b.w, point.0, point.1, |pid| {
487:                 owners
488:                     .as_ref()
489:                     .map_or(pid == b.w.pid, |set| set.contains_key(&pid))
490:             })?;
491:             Ok(Self {
492:                 geometry: hit.geometry(&b.x)?,
493:                 hit,
494:                 focus: x11::focus(&b.x, b.w.xid)?,
495:             })
496:         })
497:     }
498: 
499:     fn check(
500:         &self,
501:         x: &X,
502:         w: &Witness,
503:         point: Pixel,
504:         focus: u32,
505:         owned: impl Fn(u32) -> bool,
506:     ) -> Result<()> {
507:         require(focus == self.focus, "stale_focus")?;
508:         let hit = x11::program_hit(x, w, point.0, point.1, owned)?;
509:         require(hit == self.hit, "stale_hover_receiver")?;
510:         require(hit.geometry(x)? == self.geometry, "stale_geometry")
511:     }
512: }
513: 
514: struct Pin {
515:     frame: String,
516:     sequence: u64,
517:     epoch: u64,
518:     action: String,
519:     expectation: String,
520:     end: Instant,
521: }
522: 
523: impl Pin {
524:     fn new(frame: &Frame, step: &Step, window: &StepWindow<'_>) -> Result<Self> {
525:         Ok(Self {
526:             frame: frame.frame_id.clone(),
527:             sequence: frame.sequence,
528:             epoch: frame.control_epoch,
529:             action: step.action_digest()?,
530:             expectation: step.expectation_digest()?,
531:             end: window.deadline(),
532:         })
533:     }
534: 
535:     fn check(&self, frame: &Frame, window: &StepWindow<'_>) -> Result<()> {
536:         window.check()?;
537:         require(
538:             self.frame == frame.frame_id
539:                 && self.sequence == frame.sequence
540:                 && self.epoch == frame.control_epoch
541:                 && window.deadline() == self.end,
542:             "stale_frame",
543:         )
544:     }
545: }
546: 
547: pub(super) enum GuardPhase {
548:     BeforeMotion,
549:     AfterHover,
550:     Text,
551: }
552: 
553: pub(super) struct GuardCell {
554:     pub(super) area: Rect,
555:     expected: Vec<u8>,
556: }
557: 
558: impl GuardCell {
559:     fn new(frame: Plane<'_>, area: Rect) -> Result<Self> {
560:         Ok(Self {
561:             area,
562:             expected: frame.copy(area)?,
563:         })
564:     }
565: 
566:     pub(super) fn check(&self, live: Plane<'_>) -> Result<()> {
567:         if live.area == self.area {
568:             return require(live.rgb == self.expected, "stale_region");
569:         }
570:         require(live.copy(self.area)? == self.expected, "stale_region")
571:     }
572: }
573: 
574: pub(super) fn visual_cells(
575:     issued: &VisualPublication,
576:     current: &VisualPublication,
577:     effects: &[Rect],
578:     step: &Step,
579:     point: Pixel,
580:     region: Rect,
581: ) -> Result<(GuardCell, Option<GuardCell>)> {
582:     let area = extent(issued.0.width, issued.0.height);
583:     let pixels = Plane::new(area, &current.1)?;
584:     let target = Rect {
585:         x: point.0.into(),
586:         y: point.1.into(),
587:         w: 1,
588:         h: 1,
589:     };
590:     let fixed = matches!(step.target, Some(Locator::Point { .. }));
591:     // A read alone cannot rebase a point. Only committed() reopens the
592:     // writer after an input advances the epoch, retaining its final J.
593:     if fixed && current.0.control_epoch > issued.0.control_epoch {
594:         // A dependent point cannot claim an earlier effect, by its proof box
595:         // or by its click point alone. Adjacent half-open boxes are disjoint,
596:         // even if their old padding intersected.
597:         let claims = |probe: Rect| {
598:             effects.iter().any(|r| {
599:                 r.x < probe.x + probe.w
600:                     && probe.x < r.x + r.w
601:                     && r.y < probe.y + probe.h
602:                     && probe.y < r.y + r.h
603:             })
604:         };
605:         require(
606:             step.independent == Some(true) || !(claims(region) || claims(target)),
607:             "stale_region",
608:         )?;
609:         // Never guard the intervening pixels when a point is outside its
610:         // proof box. Both reads still happen under the same X server grab.
611:         let anchor = (!contains(region, target))
612:             .then(|| GuardCell::new(pixels, target))
613:             .transpose()?;
614:         return Ok((GuardCell::new(pixels, region)?, anchor));
615:     }
616:     let cell = GuardCell::new(pixels, padded(union(region, target), area, 1))?;
617:     if fixed {
618:         cell.check(Plane::new(area, &issued.1)?)?;
619:     }
620:     Ok((cell, None))
621: }
622: 
623: /// A non-cloneable placement, bound to one publication and deadline. It is
624: /// checked in both grabs, including when a hover witness falls back to dwell.
625: pub(super) struct VisualGuard<'s> {
626:     pin: Pin,
627:     pub point: Pixel,
628:     pub region: Rect,
629:     action: &'s RunAction,
630:     receiver: Receiver,
631:     cell: GuardCell,
632:     anchor: Option<GuardCell>,
633:     matched: Option<(Template, Rect)>,
634:     pub(super) caret: Cell<Option<CaretRegion>>,
635:     full: Cell<u32>,
636:     narrow: Cell<u32>,
637: }
638: 
639: const POINT_PAINT_WINDOW: Duration = Duration::from_millis(150);
640: 
641: /// An unbound Browser click needs a prompt repaint under the pressed point,
642: /// with the same surrounding pixels before the press and through settlement.
643: pub(super) struct BrowserRegion {
644:     region: Rect,
645:     outer: Rect,
646:     point: Pixel,
647:     perimeter: String,
648:     pressed_ns: u64,
649: }
650: 
651: impl BrowserRegion {
652:     pub(super) fn press(
653:         x: &X,
654:         w: &Witness,
655:         proof: &RasterProof,
656:         point: Pixel,
657:         pixels: &[u8],
658:     ) -> Result<Option<Self>> {
659:         let (left, top, width, height) = proof.region;
660:         let region = Rect {
661:             x: left.into(),
662:             y: top.into(),
663:             w: width.into(),
664:             h: height.into(),
665:         };
666:         let point_box = Rect {
667:             x: point.0.into(),
668:             y: point.1.into(),
669:             w: 1,
670:             h: 1,
671:         };
672:         if pixels != proof.before_rgb || !contains(region, point_box) {
673:             return Ok(None);
674:         }
675:         let outer = padded(region, extent(w.width, w.height), 1);
676:         if outer == region {
677:             return Ok(None);
678:         }
679:         let bytes = timed("observe_capture", || read_pixels(x, w, true, outer))?;
680:         let plane = Plane::new(outer, &bytes)?;
681:         Ok((plane.copy(region)? == pixels).then(|| Self {
682:             region,
683:             outer,
684:             point,
685:             perimeter: perimeter(plane, outer, region),
686:             pressed_ns: crate::action::mono_ns(),
687:         }))
688:     }
689: 
690:     pub(super) fn paint(
691:         self,
692:         b: &mut Binding,
693:         proof: &RasterProof,
694:         gesture: &Gesture,
695:         window: std::ops::Range<Instant>,
696:         witness: (&Witness, u64, u64),
697:         hover: Option<RunHover<'_>>,
698:     ) -> Result<Option<BrowserPaint>> {
699:         let cutoff = (window.start + POINT_PAINT_WINDOW).min(window.end);
700:         let (source, geometry, control) = witness;
701:         let check_window = || {
702:             if let Some(run) = hover {
703:                 run.window.check()?;
704:             }
705:             authority_live()
706:         };
707:         let (x, y) = (u32::from(self.point.0), u32::from(self.point.1));
708:         let offset = ((y - self.region.y) as usize * self.region.w as usize
709:             + (x - self.region.x) as usize)
710:             * 3;
711:         while Instant::now() < cutoff {
712:             check_window()?;
713:             let capture = (|| {
714:                 b.refresh()?;
715:                 if b.w != *source || (b.geometry, b.control) != (geometry, control) {
716:                     return Ok(None);
717:                 }
718:                 let Some(bytes) = x11::grabbed(&b.x, || {
719:                     if !x11::browser_surface(&b.x, &b.w)?.is_empty() {
720:                         return Ok(None);
721:                     }
722:                     timed("observe_capture", || {
723:                         read_pixels(&b.x, &b.w, true, self.outer)
724:                     })
725:                     .map(Some)
726:                 })?
727:                 else {
728:                     return Ok(None);
729:                 };
730:                 let plane = Plane::new(self.outer, &bytes)?;
731:                 if Instant::now() >= cutoff
732:                     || perimeter(plane, self.outer, self.region) != self.perimeter
733:                 {
734:                     return Ok(None);
735:                 }
736:                 plane.copy(self.region).map(Some)
737:             })();
738:             let rgb = match capture {
739:                 Ok(Some(rgb)) => rgb,
740:                 Err(error) if matches!(error.code.as_str(), "deadline" | CHILD_DEADLINE) => {
741:                     return Err(error);
742:                 }
743:                 _ => break,
744:             };
745:             if proof.changed(&rgb, gesture, None)
746:                 && rgb[offset..offset + 3] != proof.before_rgb[offset..offset + 3]
747:             {
748:                 check_window()?;
749:                 if Instant::now() >= cutoff {
750:                     break;
751:                 }
752:                 return Ok(Some(BrowserPaint {
753:                     press: self,
754:                     rgb,
755:                     paint_ns: crate::action::mono_ns(),
756:                 }));
757:             }
758:             if !settle_retry(cutoff)? {
759:                 break;
760:             }
761:         }
762:         Ok(None)
763:     }
764: }
765: 
766: fn perimeter(plane: Plane<'_>, outer: Rect, region: Rect) -> String {
767:     let left = ((region.x - outer.x) * 3) as usize;
768:     let right = left + (region.w * 3) as usize;
769:     let mut border = Vec::new();
770:     for y in outer.y..outer.y + outer.h {
771:         let row = plane.row(outer.x, y, outer.w);
772:         if (region.y..region.y + region.h).contains(&y) {
773:             border.extend_from_slice(&row[..left]);
774:             border.extend_from_slice(&row[right..]);
775:         } else {
776:             border.extend_from_slice(row);
777:         }
778:     }
779:     frame::digest(&border)
780: }
781: 
782: pub(super) struct BrowserPaint {
783:     press: BrowserRegion,
784:     rgb: Vec<u8>,
785:     paint_ns: u64,
786: }
787: 
788: impl BrowserPaint {
789:     pub(super) fn confirms(&self, frame: &Frame, pixels: &[u8], crop: &[u8]) -> Result<bool> {
790:         let plane = Plane::new(extent(frame.width, frame.height), pixels)?;
791:         Ok(crop == self.rgb
792:             && perimeter(plane, self.press.outer, self.press.region) == self.press.perimeter)
793:     }
794: 
795:     pub(super) fn record(&self, effect: &mut Value, document: &str, baseline: &str) {
796:         effect["document_id"] = json!(document);
797:         effect["pressed_region_sha256"] = json!(baseline);
798:         effect["perimeter_sha256"] = json!(self.press.perimeter);
799:         effect["pressed_mono_ns"] = json!(self.press.pressed_ns);
800:         effect["paint_mono_ns"] = json!(self.paint_ns);
801:     }
802: }
803: 
804: impl VisualGuard<'_> {
805:     // Only the native dwell can authorize this exception, after observing
806:     // a bounded blink and independent content change on a Program chord.
807:     // J cannot discover a new mask or enlarge the one proved by F and G.
808:     fn confirms(&self, effect: &Value, crop: &[u8]) -> bool {
809:         let actual = frame::digest(crop);
810:         effect["before_region_sha256"] != actual
811:             && (effect["recapture_region_sha256"] == actual
812:                 || self.caret.get().is_some_and(|caret| {
813:                     matches!(self.action, RunAction::Key { .. })
814:                         && caret.witness(crop, self.region.w as usize) == effect["caret"]
815:                 }))
816:     }
817: 
818:     fn admits(&self, p: &Proposal) -> Result<()> {
819:         let action = &p.decision.action;
820:         let matches = match self.action {
821:             RunAction::ClickAt {} => {
822:                 action.kind == "click_at" && action.point() == Some(self.point)
823:             }
824:             RunAction::RightClick {} => {
825:                 action.kind == "right_click" && action.point() == Some(self.point)
826:             }
827:             RunAction::Scroll { dx, dy } => {
828:                 action.kind == "scroll"
829:                     && matches!(
830:                         action.pointer_action()?,
831:                         PointerAction::Scroll(at, x, y) if at == self.point && (x,y) == (*dx,*dy)
832:                     )
833:             }
834:             RunAction::Type { text } => {
835:                 action.kind == "type_visible" && action.text.as_ref() == Some(text)
836:             }
837:             RunAction::Key { keysym } => {
838:                 action.kind == "key_visible" && action.keysym.as_ref() == Some(keysym)
839:             }
840:             _ => false,
841:         };
842:         require(
843:             matches
844:                 && p.focus_program.is_none()
845:                 && p.frame == self.pin.frame
846:                 && p.target == p.frame
847:                 && p.raster_region()? == tuple(self.region),
848:             "stale_target",
849:         )
850:     }
851: 
852:     pub(super) fn recheck(
853:         &self,
854:         x: &X,
855:         w: &Witness,
856:         browser: bool,
857:         focus: u32,
858:         owned: impl Fn(u32) -> bool,
859:         phase: GuardPhase,
860:     ) -> Result<()> {
861:         self.receiver.check(x, w, self.point, focus, owned)?;
862:         // After motion the receiver may have painted its highlight. Dispatch
863:         // samples the full pre-button region under this same grab for the
864:         // remaining hover wait and the second effect baseline.
865:         let area = match (&self.matched, &phase) {
866:             (None, GuardPhase::AfterHover) => return Ok(()),
867:             (Some((t, _)), GuardPhase::AfterHover) => t.search,
868:             (None, _) => self.cell.area,
869:             (Some((t, _)), _) => union(self.cell.area, t.search),
870:         };
871:         if let Some(anchor) = &self.anchor {
872:             self.narrow.set(self.narrow.get() + 1);
873:             let bytes = timed("observe_capture", || {
874:                 read_pixels(x, w, browser, anchor.area)
875:             })?;
876:             anchor.check(Plane::new(anchor.area, &bytes)?)?;
877:         }
878:         let counter = if area == extent(w.width, w.height) {
879:             &self.full
880:         } else {
881:             &self.narrow
882:         };
883:         counter.set(counter.get() + 1);
884:         let bytes = timed("observe_capture", || read_pixels(x, w, browser, area))?;
885:         let live = Plane::new(area, &bytes)?;
886:         if let Some((template, hit)) = &self.matched {
887:             require(
888:                 template.find(live, None, self.pin.end)? == Some(*hit),
889:                 "stale_target",
890:             )?;
891:         }
892:         match phase {
893:             GuardPhase::AfterHover => Ok(()),
894:             GuardPhase::BeforeMotion => self.cell.check(live),
895:             GuardPhase::Text => self.check_text_guard(live),
896:         }
897:     }
898: 
899:     // Only the proof region is subject to dispatch's bound-field or caret
900:     // check. Keep the rest byte-exact, including a point outside the region.
```
