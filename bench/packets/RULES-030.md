# src/atspi.rs, lines 1 to 895, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/atspi.rs

```text
1: //! Bound AT-SPI observations and one-shot GTK checkbox Action delivery.
2: use crate::{
3:     Fault, Result,
4:     action::{Proposal, mono_ns},
5:     ipc, require, token,
6:     x11::{self, Witness, X},
7: };
8: use atspi_common::{CoordType, ObjectRefOwned, Role, State, StateSet, events::EventBodyOwned};
9: use rustix::process::getuid;
10: use serde::{Deserialize, Serialize};
11: use serde_json::{Value, json};
12: use std::{
13:     collections::{BTreeSet, HashMap, HashSet},
14:     fs,
15:     future::{Future, poll_fn},
16:     os::unix::fs::{FileTypeExt, MetadataExt},
17:     path::{Path, PathBuf},
18:     pin::Pin,
19:     sync::{Arc, Weak},
20:     time::{Duration, Instant},
21: };
22: use tokio::{
23:     net::UnixStream,
24:     runtime::{Builder, Runtime},
25:     sync::Notify,
26:     task::JoinHandle,
27:     time::{sleep, sleep_until, timeout, timeout_at},
28: };
29: use x11rb::protocol::{res, xproto::*};
30: use zbus::{
31:     AuthMechanism, Connection, MatchRule, Message, MessageStream,
32:     export::futures_core::Stream,
33:     message::Type,
34:     zvariant::{DynamicDeserialize, DynamicType, OwnedValue},
35: };
36: 
37: const DB: &str = "org.freedesktop.DBus";
38: const DB_PATH: &str = "/org/freedesktop/DBus";
39: const ACC: &str = "org.a11y.atspi.Accessible";
40: const APP: &str = "org.a11y.atspi.Application";
41: const ACT: &str = "org.a11y.atspi.Action";
42: const ROOT: &str = "/org/a11y/atspi/accessible/root";
43: const REGISTRY: &str = "org.a11y.atspi.Registry";
44: const REGISTRY_PATH: &str = "/org/a11y/atspi/registry";
45: const OBJECT_EVENT: &str = "org.a11y.atspi.Event.Object";
46: const STATE_EVENT: &str = "object:state-changed";
47: const TEXT_EVENT: &str = "object:text-changed";
48: const COMPONENT: &str = "org.a11y.atspi.Component";
49: const TEXT: &str = "org.a11y.atspi.Text";
50: pub(crate) const APP_UNREGISTERED: &str = "ax_app_unregistered";
51: pub(crate) const WINDOW_MISMATCH: &str = "ax_window_mismatch";
52: pub(crate) const EDITABLE_MISSING: &str = "ax_editable_missing";
53: pub(crate) const EDITABLE_UNAVAILABLE: &str = "ax_editable_unavailable";
54: pub(crate) const AX_DEADLINE: &str = "ax_deadline";
55: const TREE_INCOMPLETE: &str = "ax_tree_incomplete";
56: pub(crate) const PROGRAM_STARTUP_BUDGET: Duration = Duration::from_secs(5);
57: pub(crate) const PROGRAM_READ_BUDGET: Duration = Duration::from_millis(1500);
58: const CONTROL_SUBSCRIBE_BUDGET: Duration = Duration::from_millis(100);
59: const PROGRAM_POLL_INTERVAL: Duration = Duration::from_millis(25);
60: const PROGRAM_TREE_BUDGET: Duration = Duration::from_millis(400);
61: const LIMIT: i32 = 4096;
62: // Leave space for the frame, dispatch receipt and proposal/rejoin metadata.
63: const EDITABLE_JSON_TEXT_LIMIT: usize = 4096;
64: const CLICK_JSON_LIMIT: usize = 8192;
65: const PROGRAM_TREE_DEPTH: usize = 24;
66: // GTK4 nests header and path bar controls deeper than the Run reader's limit.
67: // The observation walk and its click receiver recheck share this bound.
68: pub(crate) const PROGRAM_WALK_DEPTH: usize = 32;
69: // AXP1: a large window is walked within node, probe and time budgets. A cut
70: // keeps the proved part of the walk and names each subtree it left out.
71: const PROGRAM_TREE_NODES: usize = 192;
72: const PROGRAM_TREE_PROBES: usize = 768;
73: const PROGRAM_TREE_CHILDREN: usize = 128;
74: const PROGRAM_CHROME_RESERVE: usize = 128;
75: // AXP1 r2: chrome lists at most this many probes ahead of the content, so a
76: // wide menu bar cannot starve the document (a Calc spreadsheet) of probes.
77: const PROGRAM_CHROME_PROBES: usize = 512;
78: // AXP1 r2: a recursive Collection query runs to its end in the application's
79: // main loop, even after the client stops waiting. It is never sent to a window
80: // whose walk met a virtual container (a Calc sheet reports 2^31 - 1 cells).
81: const PROGRAM_HINT_CHILDREN: i32 = 1 << 16;
82: const PROGRAM_CUT_VIEWS: usize = 8;
83: const PROGRAM_CUT_NAME: usize = 64;
84: const FOCUS_HINT_BUDGET: Duration = Duration::from_millis(60);
85: const COLLECTION: &str = "org.a11y.atspi.Collection";
86: pub(crate) const CUT_NODE_BUDGET: &str = "ax_node_budget";
87: pub(crate) const CUT_CHILD_LIMIT: &str = "ax_child_limit";
88: pub(crate) const CUT_DEPTH_LIMIT: &str = "ax_depth_limit";
89: pub(crate) const CUT_DEADLINE: &str = "ax_walk_deadline";
90: const CUT_VIEWPORT: &str = "ax_viewport_unproved";
91: pub(crate) const EDITABLE_OUTSIDE_WALK: &str = "ax_editable_outside_walk";
92: 
93: #[path = "run_ax.rs"]
94: pub mod run_ax;
95: 
96: type Rect = (i32, i32, i32, i32);
97: 
98: fn relative((x, y, width, height): Rect, drawable: Rect) -> Rect {
99:     (x - drawable.0, y - drawable.1, width, height)
100: }
101: 
102: #[derive(Clone, Debug, PartialEq, Eq)]
103: pub(crate) struct ClickTarget {
104:     application: String,
105:     window: String,
106:     object: String,
107:     role: &'static str,
108:     native_role: u32,
109:     name: String,
110:     bounds: Rect,
111:     viewport: Rect,
112:     frames: Vec<EmbeddedFrame>,
113:     focused: bool,
114: }
115: 
116: impl ClickTarget {
117:     fn view(&self) -> Value {
118:         json!([self.role, self.name, self.bounds, self.focused])
119:     }
120: 
121:     pub(crate) fn point(&self) -> Result<(u16, u16)> {
122:         let (x, y, w, h) = self.bounds;
123:         let coordinate = |value| u16::try_from(value).map_err(Fault::runtime);
124:         Ok((coordinate(x + w / 2)?, coordinate(y + h / 2)?))
125:     }
126: }
127: 
128: pub(crate) type EditSnapshot = std::result::Result<Editable, String>;
129: 
130: #[derive(Clone, Debug, PartialEq, Eq)]
131: pub(crate) struct FocusedDocument {
132:     object: ObjectRefOwned,
133:     pub(crate) bounds: Rect,
134: }
135: 
136: pub(crate) struct ProgramSnapshot {
137:     pub(crate) editable: EditSnapshot,
138:     pub(crate) targets: Vec<ClickTarget>,
139:     pub(crate) click_budget_omitted_count: usize,
140:     pub(crate) geometry_withheld: bool,
141:     pub(crate) click_inventory_stable: bool,
142:     pub(crate) cut: TreeCut,
143:     pub(crate) walk_failure: Option<&'static str>,
144: }
145: 
146: impl ProgramSnapshot {
147:     pub(crate) fn click_views(&self) -> Value {
148:         Value::Array(self.targets.iter().map(ClickTarget::view).collect())
149:     }
150: 
151:     /// Whether the click inventory covers the whole joined window.
152:     pub(crate) fn inventory_complete(&self) -> bool {
153:         self.walk_failure.is_none()
154:             && self.click_inventory_stable
155:             && self.click_budget_omitted_count == 0
156:             && !self.geometry_withheld
157:             && self.cut.is_empty()
158:     }
159: }
160: 
161: /// Subtrees a bounded window walk left out, in the order it would have
162: /// visited them. Every published target was still read and proved.
163: #[derive(Clone, Debug, Default, PartialEq, Eq)]
164: pub(crate) struct TreeCut {
165:     count: usize,
166:     reasons: BTreeSet<&'static str>,
167:     subtrees: Vec<CutSubtree>,
168:     focus_first: bool,
169:     pub(crate) document: Option<FocusedDocument>,
170: }
171: 
172: #[derive(Clone, Debug, PartialEq, Eq)]
173: struct CutSubtree {
174:     reason: &'static str,
175:     role: &'static str,
176:     name: String,
177:     bounds: Option<Rect>,
178: }
179: 
180: impl TreeCut {
181:     pub(crate) fn is_empty(&self) -> bool {
182:         self.count == 0
183:     }
184: 
185:     /// The cut of a joined pair. A subtree either read left out stays named,
186:     /// and the larger count is a lower bound of what the pair left out.
187:     fn merge(&mut self, other: Self) {
188:         if other.is_empty() {
189:             return;
190:         }
191:         if self.is_empty() {
192:             *self = other;
193:             return;
194:         }
195:         self.count = self.count.max(other.count);
196:         self.reasons.extend(other.reasons);
197:         for subtree in other.subtrees {
198:             if self.subtrees.len() < PROGRAM_CUT_VIEWS && !self.subtrees.contains(&subtree) {
199:                 self.subtrees.push(subtree);
200:             }
201:         }
202:         self.focus_first &= other.focus_first;
203:     }
204: 
205:     /// The witness view. `request` names how a client brings a cut subtree
206:     /// into the next walk: the walk descends the focused path first when the
207:     /// application answers an AT-SPI Collection focus query.
208:     pub(crate) fn view(&self) -> Value {
209:         let subtrees: Vec<Value> = self
210:             .subtrees
211:             .iter()
212:             .map(|cut| json!([cut.reason, cut.role, cut.name, cut.bounds]))
213:             .collect();
214:         json!({
215:             "count": self.count,
216:             "subtrees": subtrees,
217:             "request": if self.focus_first { "focus_then_observe" } else { "unavailable" },
218:         })
219:     }
220: }
221: 
222: /// The joined receiver identity: registry, application, window, the proved
223: /// focus set and the spreadsheet scope. A bounded walk's cut stays on the
224: /// snapshot, so two reads of one window compare equal however they were cut.
225: #[derive(PartialEq, Eq)]
226: pub(crate) struct ProgramReceiver {
227:     registry: String,
228:     app: String,
229:     window: String,
230:     focused: Option<Vec<String>>,
231:     spreadsheet: Option<String>,
232: }
233: 
234: impl ProgramReceiver {
235:     /// The window walk produced a focus sample, possibly with cut branches.
236:     pub(crate) fn tree_complete(&self) -> bool {
237:         self.focused.is_some()
238:     }
239: 
240:     pub(crate) fn spreadsheet(&self) -> bool {
241:         self.spreadsheet.is_some()
242:     }
243: }
244: 
245: pub(crate) struct ProgramSample {
246:     pub(crate) receiver: ProgramReceiver,
247:     pub(crate) snapshot: ProgramSnapshot,
248:     pub(crate) retained: bool,
249:     _control_wake: Option<Arc<ControlWake>>,
250: }
251: 
252: #[cfg(test)]
253: impl ProgramSample {
254:     /// The sample of a walk that refused the tree as malformed: no focus proof,
255:     /// no editable and no targets, as `ProgramWindow::limited` publishes it.
256:     pub(crate) fn refused_tree(mut self) -> Self {
257:         self.receiver.focused = None;
258:         self.snapshot = ProgramWindow::limited(&self.receiver.window, TREE_INCOMPLETE).snapshot;
259:         self
260:     }
261: }
262: 
263: impl ProgramSample {
264:     pub(crate) fn coverage_view(&self) -> Value {
265:         let scope = if self.receiver.spreadsheet() {
266:             "spreadsheet"
267:         } else {
268:             "window"
269:         };
270:         let cut = &self.snapshot.cut;
271:         if let Some(reason) = self.snapshot.walk_failure {
272:             json!({"scope": scope, "status": "unavailable", "reasons": [reason]})
273:         } else if cut.is_empty() {
274:             json!({"scope": scope, "status": "complete", "reasons": []})
275:         } else {
276:             json!({
277:                 "scope": scope,
278:                 "status": "partial",
279:                 "reasons": cut.reasons,
280:                 "omitted_subtrees": cut.count,
281:             })
282:         }
283:     }
284: 
285:     pub(crate) fn insert_candidate(&self, issued: &Editable) -> Result<Option<&Editable>> {
286:         require(
287:             self.receiver.app == issued.application
288:                 && self.receiver.window == issued.window
289:                 && self.receiver.focused.as_ref().is_none_or(|focus| {
290:                     focus.contains(&issued.object)
291:                         || focus.is_empty() && !self.snapshot.cut.is_empty()
292:                 }),
293:             "ax_edit_receiver_changed",
294:         )?;
295:         Ok(self.snapshot.editable.as_ref().ok())
296:     }
297: 
298:     /// Join the two halves of one capture. The receiver identity and the
299:     /// editable must hold across both reads. A control is published only when
300:     /// both reads proved it unchanged, and a cut in either read stays named.
301:     pub(crate) fn join(before: Self, mut after: Self, expects_editor: bool) -> Result<Self> {
302:         let receiver_changed = before.receiver != after.receiver
303:             || before.snapshot.cut.document != after.snapshot.cut.document;
304:         if receiver_changed || before.snapshot.editable != after.snapshot.editable {
305:             let same_window = before.receiver.registry == after.receiver.registry
306:                 && before.receiver.app == after.receiver.app
307:                 && before.receiver.window == after.receiver.window;
308:             let reason = if same_window
309:                 && [&before.snapshot.editable, &after.snapshot.editable]
310:                     .into_iter()
311:                     .any(|editable| editable.as_ref().is_err_and(|reason| reason == AX_DEADLINE))
312:             {
313:                 AX_DEADLINE
314:             } else if receiver_changed {
315:                 "ax_receiver_changed"
316:             } else {
317:                 "ax_editable_changed"
318:             };
319:             return Err(Fault::refuse(reason));
320:         }
321:         if let Err(reason) = &after.snapshot.editable
322:             && expects_editor
323:             && matches!(reason.as_str(), EDITABLE_MISSING | EDITABLE_UNAVAILABLE)
324:         {
325:             return Err(Fault::refuse(reason));
326:         }
327:         let before_omitted = before.snapshot.click_budget_omitted_count;
328:         let after_omitted = after.snapshot.click_budget_omitted_count;
329:         let geometry_withheld =
330:             before.snapshot.geometry_withheld || after.snapshot.geometry_withheld;
331:         let complete =
332:             !geometry_withheld && before.snapshot.cut.is_empty() && after.snapshot.cut.is_empty();
333:         if (before_omitted > 0) != (after_omitted > 0)
334:             || complete && before.snapshot.targets != after.snapshot.targets
335:         {
336:             // A changed inventory cannot prove a control absent.
337:             after.snapshot.targets.clear();
338:             after.snapshot.click_inventory_stable = false;
339:         } else {
340:             // A control proved by only one read lay in the other read's cut.
341:             let held = &before.snapshot.targets;
342:             after
343:                 .snapshot
344:                 .targets
345:                 .retain(|target| held.contains(target));
346:         }
347:         // The samples can omit the same controls. Their maximum is a lower bound.
348:         after.snapshot.click_budget_omitted_count = before_omitted.max(after_omitted);
349:         after.snapshot.click_inventory_stable &= before.snapshot.click_inventory_stable;
350:         after.snapshot.geometry_withheld = geometry_withheld;
351:         after.snapshot.cut.merge(before.snapshot.cut);
352:         Ok(after)
353:     }
354: }
355: 
356: #[derive(Clone, Copy)]
357: pub(crate) enum ProgramRead<'a> {
358:     Observe { expects_editor: bool },
359:     Recheck(Option<&'a ClickTarget>),
360: }
361: 
362: pub(crate) fn contains(outer: Rect, inner: Rect) -> bool {
363:     let end = |origin: i32, size: i32| i64::from(origin) + i64::from(size);
364:     inner.2 > 0
365:         && inner.3 > 0
366:         && outer.0 <= inner.0
367:         && outer.1 <= inner.1
368:         && end(inner.0, inner.2) <= end(outer.0, outer.2)
369:         && end(inner.1, inner.3) <= end(outer.1, outer.3)
370: }
371: 
372: /// An embedded pane must use its forward parent's window coordinate frame.
373: pub(crate) fn embedded_pane(clip: Rect, parent: Rect, pane: Rect) -> bool {
374:     contains(clip, parent) && contains(parent, pane)
375: }
376: 
377: #[derive(Clone, Debug, PartialEq, Eq)]
378: struct EmbeddedFrame {
379:     parent: String,
380:     pane: String,
381:     parent_bounds: Rect,
382:     bounds: Rect,
383:     index: Option<i32>,
384: }
385: 
386: async fn pane_bounds(
387:     bus: &Connection,
388:     app: &str,
389:     parent: &str,
390:     pane: &str,
391: ) -> Option<(Rect, Rect)> {
392:     let parent = component_extents(bus, app, parent, CoordType::Window)
393:         .await
394:         .ok()?;
395:     let pane = component_extents(bus, app, pane, CoordType::Window)
396:         .await
397:         .ok()?;
398:     Some((parent, pane))
399: }
400: 
401: fn endpoint_in_view(bounds: Rect, (x, y, width, height): Rect) -> bool {
402:     // At a wrapped line the caret can be visible while the glyph's bottom is clipped.
403:     height > 0
404:         && y.checked_add(height / 2)
405:             .is_some_and(|middle| contains(bounds, (x, middle, width, 1)))
406: }
407: 
408: #[derive(Clone, Debug, PartialEq, Eq)]
409: pub(crate) struct Editable {
410:     application: String,
411:     window: String,
412:     object: String,
413:     bounds: Rect,
414:     viewport: Rect,
415:     pub(crate) focused: bool,
416:     text: String,
417:     caret: i32,
418:     needs_insert_scope: bool,
419:     selection: Option<(i32, i32)>,
420: }
421: 
422: pub(crate) struct InsertScope<'a> {
423:     pub(crate) receiver: (&'a str, &'a str, &'a str, &'a str),
424:     pub(crate) value: (&'a str, usize),
425: }
426: 
427: impl InsertScope<'_> {
428:     fn matches(&self, registry: &str, edit: &Editable) -> bool {
429:         self.receiver == (registry, &edit.application, &edit.window, &edit.object)
430:             && self.value == (&edit.text, edit.caret as usize)
431:             && edit.insertable()
432:     }
433: }
434: 
435: impl Editable {
436:     pub(crate) fn object(&self) -> &str {
437:         &self.object
438:     }
439: 
440:     pub(crate) fn element_id(frame: &str) -> String {
441:         format!("edit-{frame}")
442:     }
443: 
444:     pub(crate) fn view(&self, frame: &str) -> Value {
445:         json!({"status":"available","frame_id":frame,"element_id":Self::element_id(frame),
446:             "bounds":self.bounds,"enabled":true,"visible":true,"focused":self.focused,
447:             "text":self.text,"caret":self.caret,"selection":self.selection})
448:     }
449: 
450:     pub(crate) fn insertable(&self) -> bool {
451:         self.focused && self.selection.is_none()
452:     }
453: 
454:     pub(crate) fn proves_insert(&self, after: &Self, text: &str) -> bool {
455:         self.check_insert(after, text)
456:             .is_ok_and(|complete| complete)
457:     }
458: 
459:     pub(crate) fn check_insert(&self, after: &Self, text: &str) -> Result<bool> {
460:         require(
461:             self.insertable()
462:                 && after.insertable()
463:                 && self.application == after.application
464:                 && self.window == after.window
465:                 && self.object == after.object,
466:             "ax_edit_receiver_changed",
467:         )?;
468:         // The two reads each bound the focused object in their own viewport.
469:         self.insert_progress(&after.text, after.caret as usize, text)
470:     }
471: 
472:     pub(crate) fn insert_progress(&self, after: &str, caret: usize, text: &str) -> Result<bool> {
473:         let at =
474:             usize::try_from(self.caret).map_err(|_| Fault::refuse("ax_edit_caret_mismatch"))?;
475:         let requested = text.chars().count();
476:         // The application can consume a checked XTEST burst across multiple polls.
477:         let inserted = after
478:             .chars()
479:             .count()
480:             .checked_sub(self.text.chars().count())
481:             .filter(|&count| count <= requested)
482:             .ok_or_else(|| Fault::refuse("ax_edit_value_mismatch"))?;
483:         require(
484:             self.text
485:                 .chars()
486:                 .take(at)
487:                 .chain(text.chars().take(inserted))
488:                 .chain(self.text.chars().skip(at))
489:                 .eq(after.chars()),
490:             "ax_edit_value_mismatch",
491:         )?;
492:         require(caret == at + inserted, "ax_edit_caret_mismatch")?;
493:         Ok(inserted != 0 && inserted == requested)
494:     }
495: }
496: 
497: /// The accessibility registry and its transport are resident-owned children.
498: pub(crate) struct ProgramAccess {
499:     pub socket: PathBuf,
500:     pub bus: (u32, u64),
501:     pub registry: (u32, u64),
502:     pub image: crate::environment::FileIdentity,
503: }
504: 
505: impl ProgramAccess {
506:     pub(crate) fn wait_ready(&self) -> Result<()> {
507:         const UNAVAILABLE: &str = "ax_registry_unavailable";
508:         let rt = Builder::new_current_thread()
509:             .enable_all()
510:             .build()
511:             .map_err(program_reader_init)?;
512:         let limit = crate::authority::child_deadline(5.0, PROGRAM_STARTUP_BUDGET);
513:         let budget = limit.saturating_duration_since(Instant::now());
514:         require(!budget.is_zero(), UNAVAILABLE)?;
515:         bounded_for(&rt, budget, async {
516:             let bus = self.connect().await?;
517:             let id: String = call(&bus, DB, DB_PATH, DB, "GetId", &()).await?;
518:             let names = zbus::fdo::DBusProxy::new(&bus)
519:                 .await
520:                 .map_err(Fault::runtime)?;
521:             let name = zbus::names::BusName::try_from(REGISTRY).map_err(Fault::runtime)?;
522:             loop {
523:                 self.image
524:                     .witness(self.registry.0, self.registry.1, UNAVAILABLE)?;
525:                 match names.get_name_owner(name.clone()).await {
526:                     Ok(owner) => {
527:                         identity(&bus, &id, owner.as_str(), self.registry.0).await?;
528:                         check_program_registry(&bus, owner.as_str(), self).await?;
529:                         return Ok(());
530:                     }
531:                     Err(zbus::fdo::Error::NameHasNoOwner(_)) => sleep(PROGRAM_POLL_INTERVAL).await,
532:                     Err(error) => return Err(Fault::runtime(error)),
533:                 }
534:             }
535:         })
536:         .map_err(|error| match error.code.as_str() {
537:             "ax_bus_unavailable" | "ax_bus_mismatch" | "ax_peer_mismatch" | "invalid_ax_socket" => {
538:                 error
539:             }
540:             _ => Fault {
541:                 code: UNAVAILABLE.into(),
542:                 ..error
543:             },
544:         })
545:     }
546: 
547:     async fn connect(&self) -> Result<Connection> {
548:         check_program_bus(self)?;
549:         connect_peer(&self.socket, Some(self.bus.0))
550:             .await
551:             .map_err(program_bus_connect_error)
552:     }
553: 
554:     async fn probe_connection(
555:         &self,
556:         retained: &mut Option<ProgramConnection>,
557:     ) -> Result<(Connection, String)> {
558:         check_program_bus(self)?;
559:         let socket = ax_socket_identity(&self.socket).map_err(program_bus_connect_error)?;
560:         if let Some(connection) = retained {
561:             require(socket == connection.socket, "ax_bus_mismatch")?;
562:             // A failed call can precede zbus marking the socket closed.
563:             if !connection.bus.is_closed()
564:                 && let Ok(id) = call(&connection.bus, DB, DB_PATH, DB, "GetId", &()).await
565:             {
566:                 return Ok((connection.bus.clone(), id));
567:             }
568:         }
569:         *retained = None;
570:         let bus = self.connect().await?;
571:         let id = call(&bus, DB, DB_PATH, DB, "GetId", &()).await?;
572:         require(
573:             ax_socket_identity(&self.socket).map_err(program_bus_connect_error)? == socket,
574:             "ax_bus_mismatch",
575:         )?;
576:         *retained = Some(ProgramConnection {
577:             bus: bus.clone(),
578:             socket,
579:             events: None,
580:         });
581:         Ok((bus, id))
582:     }
583: }
584: 
585: fn program_bus_connect_error(error: Fault) -> Fault {
586:     if error.code == "runtime" {
587:         Fault {
588:             code: "ax_bus_unavailable".into(),
589:             ..error
590:         }
591:     } else {
592:         error
593:     }
594: }
595: 
596: fn program_reader_init(error: std::io::Error) -> Fault {
597:     Fault {
598:         detail: error.to_string(),
599:         ..Fault::refuse("ax_reader_init")
600:     }
601: }
602: 
603: struct ProgramConnection {
604:     bus: Connection,
605:     socket: (u64, u64),
606:     events: Option<ControlRegistration>,
607: }
608: 
609: struct ControlRegistration {
610:     registry: String,
611:     app: String,
612:     text: bool,
613:     complete: bool,
614: }
615: 
616: impl ControlRegistration {
617:     async fn ensure(
618:         bus: &Connection,
619:         registration: &mut Option<Self>,
620:         registry: &str,
621:         app: &str,
622:         text: bool,
623:     ) -> Result<()> {
624:         Self::ensure_with(
625:             registration,
626:             registry,
627:             app,
628:             text,
629:             async |event, register| {
630:                 if register {
631:                     call::<(), _>(
632:                         bus,
633:                         registry,
634:                         REGISTRY_PATH,
635:                         REGISTRY,
636:                         "RegisterEvent",
637:                         &(event, Vec::<String>::new(), app),
638:                     )
639:                     .await
640:                 } else {
641:                     call::<(), _>(
642:                         bus,
643:                         registry,
644:                         REGISTRY_PATH,
645:                         REGISTRY,
646:                         "DeregisterEvent",
647:                         &event,
648:                     )
649:                     .await
650:                 }
651:             },
652:         )
653:         .await
654:     }
655: 
656:     async fn ensure_with(
657:         registration: &mut Option<Self>,
658:         registry: &str,
659:         app: &str,
660:         text: bool,
661:         mut update: impl AsyncFnMut(&str, bool) -> Result<()>,
662:     ) -> Result<()> {
663:         if let Some(old) = registration.as_ref()
664:             && old.registry == registry
665:         {
666:             if old.complete && old.app == app && old.text == text {
667:                 return Ok(());
668:             }
669:             // Keep the old scope until deregistration finishes so interrupted setup can retry.
670:             for event in [STATE_EVENT, TEXT_EVENT]
671:                 .into_iter()
672:                 .take(1 + usize::from(old.text))
673:             {
674:                 update(event, false).await?;
675:             }
676:         }
677:         // Record the scope before sending requests. A cancelled call may already have registered it.
678:         *registration = Some(Self {
679:             registry: registry.into(),
680:             app: app.into(),
681:             text,
682:             complete: false,
683:         });
684:         for event in [STATE_EVENT, TEXT_EVENT]
685:             .into_iter()
686:             .take(1 + usize::from(text))
687:         {
688:             update(event, true).await?;
689:         }
690:         registration
691:             .as_mut()
692:             .expect("control registration scope")
693:             .complete = true;
694:         Ok(())
695:     }
696: }
697: 
698: struct ControlWake {
699:     registry: String,
700:     connection: Option<zbus::names::OwnedUniqueName>,
701:     drawable: Witness,
702:     target: ClickTarget,
703:     expires: Instant,
704:     events: Option<ControlEvents>,
705: }
706: 
707: enum ControlWatch {
708:     Armed(Arc<ControlWake>),
709:     Capturing(Weak<ControlWake>),
710:     Published(Weak<ControlWake>),
711: }
712: 
713: fn control_event(message: &Message, app: &str, node: &str, value: Option<&str>) -> bool {
714:     let header = message.header();
715:     if header.sender().map(|name| name.as_str()) != Some(app)
716:         || header.interface().map(|name| name.as_str()) != Some(OBJECT_EVENT)
717:         || header.message_type() != Type::Signal
718:     {
719:         return false;
720:     }
721:     let path = header.path().map(|path| path.as_str());
722:     match header.member().map(|name| name.as_str()) {
723:         Some("StateChanged") if path == Some(node) => message
724:             .body()
725:             .deserialize::<EventBodyOwned>()
726:             .is_ok_and(|event| {
727:                 matches!(event.kind.as_str(), "checked" | "expanded" | "selected")
728:                     && matches!(event.detail1, 0 | 1)
729:             }),
730:         Some("TextChanged") if value.is_some() && path == value => message
731:             .body()
732:             .deserialize::<EventBodyOwned>()
733:             .is_ok_and(|event| {
734:                 matches!(
735:                     event.kind.as_str(),
736:                     "insert" | "delete" | "insert:system" | "delete:system"
737:                 )
738:             }),
739:         _ => false,
740:     }
741: }
742: 
743: struct ControlEvents {
744:     ready: Arc<Notify>,
745:     drains: Vec<JoinHandle<()>>,
746:     #[cfg(test)]
747:     first_signal_ns: Arc<std::sync::atomic::AtomicU64>,
748: }
749: 
750: impl ControlEvents {
751:     async fn subscribe(
752:         bus: &Connection,
753:         app: &str,
754:         node: &str,
755:         value: Option<&str>,
756:     ) -> Result<Self> {
757:         // A retained connection can still have messages from a previous subscription.
758:         let barrier = bus
759:             .call_method(Some(DB), DB_PATH, Some(DB), "GetId", &())
760:             .await
761:             .map_err(Fault::runtime)?;
762:         Self::subscribe_after(bus, app, node, value, &barrier).await
763:     }
764: 
765:     async fn subscribe_after(
766:         bus: &Connection,
767:         app: &str,
768:         node: &str,
769:         value: Option<&str>,
770:         barrier: &Message,
771:     ) -> Result<Self> {
772:         let barrier = barrier.recv_position();
773:         let mut streams = Vec::new();
774:         for (member, path) in [("StateChanged", Some(node)), ("TextChanged", value)] {
775:             if let Some(path) = path {
776:                 let rule = MatchRule::builder()
777:                     .msg_type(Type::Signal)
778:                     .sender(app)
779:                     .map_err(Fault::runtime)?
780:                     .interface(OBJECT_EVENT)
781:                     .map_err(Fault::runtime)?
782:                     .member(member)
783:                     .map_err(Fault::runtime)?
784:                     .path(path)
785:                     .map_err(Fault::runtime)?
786:                     .build();
787:                 streams.push(
788:                     MessageStream::for_match_rule(rule, bus, Some(64))
789:                         .await
790:                         .map_err(Fault::runtime)?,
791:                 );
792:             }
793:         }
794:         let ready = Arc::new(Notify::new());
795:         #[cfg(test)]
796:         let first_signal_ns = Arc::new(std::sync::atomic::AtomicU64::new(0));
797:         let mut drains = Vec::new();
798:         for mut stream in streams {
799:             let (app, node, value) = (app.to_owned(), node.to_owned(), value.map(str::to_owned));
800:             let signal = ready.clone();
801:             #[cfg(test)]
802:             let received = first_signal_ns.clone();
803:             drains.push(tokio::spawn(async move {
804:                 while let Some(message) = poll_fn(|cx| Pin::new(&mut stream).poll_next(cx)).await {
805:                     if let Ok(message) = message
806:                         && message.recv_position() > barrier
807:                         && control_event(&message, &app, &node, value.as_deref())
808:                     {
809:                         #[cfg(test)]
810:                         {
811:                             use std::sync::atomic::Ordering::Relaxed;
812:                             let _ = received.compare_exchange(0, mono_ns(), Relaxed, Relaxed);
813:                         }
814:                         signal.notify_one();
815:                     }
816:                 }
817:             }));
818:         }
819:         Ok(Self {
820:             ready,
821:             drains,
822:             #[cfg(test)]
823:             first_signal_ns,
824:         })
825:     }
826: }
827: 
828: impl Drop for ControlEvents {
829:     fn drop(&mut self) {
830:         for drain in &self.drains {
831:             drain.abort();
832:         }
833:     }
834: }
835: 
836: async fn wait_for_control(events: Option<&ControlEvents>, end: Instant) -> bool {
837:     if let Some(events) = events {
838:         timeout_at(end.into(), events.ready.notified())
839:             .await
840:             .is_ok()
841:     } else {
842:         sleep_until(end.into()).await;
843:         false
844:     }
845: }
846: 
847: impl ControlWake {
848:     async fn wait(&self, end: Instant, initial: bool) {
849:         let span = if initial {
850:             "ax_control_probe"
851:         } else if wait_for_control(
852:             self.events.as_ref(),
853:             end.min(Instant::now() + PROGRAM_POLL_INTERVAL),
854:         )
855:         .await
856:         {
857:             "ax_control_event"
858:         } else {
859:             "ax_control_fallback"
860:         };
861:         crate::authority::timed(span, || ());
862:     }
863: }
864: 
865: pub(crate) struct ProgramReader {
866:     service: ProgramAccess,
867:     connection: Option<ProgramConnection>,
868:     bus_id: Option<String>,
869:     wake: Option<ControlWatch>,
870:     /// When each process was first read absent, or `None` once it has registered.
871:     absent: HashMap<(u32, u64), Option<Instant>>,
872:     runtime: Runtime,
873:     #[cfg(test)]
874:     startup_budget: Duration,
875: }
876: 
877: impl ProgramReader {
878:     pub(crate) fn new(service: ProgramAccess) -> Result<Self> {
879:         let runtime = Builder::new_current_thread()
880:             .enable_all()
881:             .build()
882:             .map_err(program_reader_init)?;
883:         Ok(Self {
884:             service,
885:             connection: None,
886:             bus_id: None,
887:             wake: None,
888:             absent: HashMap::new(),
889:             runtime,
890:             #[cfg(test)]
891:             startup_budget: PROGRAM_STARTUP_BUDGET,
892:         })
893:     }
894: 
895:     #[cfg(test)]
```
