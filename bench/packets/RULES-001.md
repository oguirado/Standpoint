# src/authority.rs, lines 1 to 1022, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
1: #[path = "custody.rs"]
2: pub mod custody;
3: #[path = "run_executor.rs"]
4: pub mod run_executor;
5: 
6: /// Only the owner of a prepared line console can offer this policy. In
7: /// particular a graphical VM frame cannot admit a session locator.
8: pub(crate) fn serial_run_policy() -> crate::run_protocol::Capabilities {
9:     use crate::run_protocol::{Capabilities, Route};
10:     Capabilities {
11:         min_room_ms: [(Route::Serial, 100)].into(),
12:         evidence_policy: "v1".into(),
13:     }
14: }
15: 
16: #[path = "run_grounding.rs"]
17: mod run_grounding;
18: use crate::{
19:     Fault, Result,
20:     action::{Action, FocusProgram, History, Ledger, PointerAction, Proposal},
21:     atspi::{
22:         APP_UNREGISTERED, Checkbox, ClickTarget, EDITABLE_MISSING, EDITABLE_UNAVAILABLE,
23:         EditSnapshot, Editable, FocusedDocument, PROGRAM_READ_BUDGET, PROGRAM_STARTUP_BUDGET,
24:         ProgramRead, ProgramReader, ProgramSample, ProgramSnapshot, Registration as AxRegistration,
25:         WINDOW_MISMATCH, run_ax,
26:     },
27:     budget::{Kind, RequestBudget},
28:     cdp::{
29:         Browser, BrowserField, BrowserInput, BrowserRasterReadback, JavaScriptDialog,
30:         OwnedDocument, PaintReadiness, ProfilePort, Registration, click_fault,
31:     },
32:     effect::Document,
33:     environment::{self, Owned},
34:     frame::{self, Frame, ns},
35:     provider::{Agreement, Capability, Surface},
36:     require,
37:     run_reactor::{HoverQualifier, Stamp, StepWindow},
38:     token,
39:     x11::{self, Witness, X},
40: };
41: use custody::Holder;
42: use serde::{Deserialize, Serialize};
43: use serde_json::{Value, json};
44: use std::{
45:     cell::{Cell, RefCell},
46:     collections::{HashMap, HashSet, VecDeque},
47:     ops::{Deref, DerefMut},
48:     path::{Path, PathBuf},
49:     sync::{
50:         Arc, Condvar, LockResult, Mutex as StdMutex, MutexGuard, PoisonError, TryLockError,
51:         TryLockResult, Weak,
52:     },
53:     time::{Duration, Instant},
54: };
55: use x11rb::{
56:     connection::{Connection, RequestConnection},
57:     protocol::{Event, xproto::*},
58: };
59: 
60: // Keep time for restoring watches and recording a terminal after the last child.
61: const COMPLETION_RESERVE_SECONDS: f64 = 0.25;
62: const PROGRAM_POST_PROBE_RESERVE: Duration = Duration::from_millis(100);
63: const BROWSER_READ_RESERVE: Duration = Duration::from_millis(250);
64: const CHILD_DEADLINE: &str = "child_deadline";
65: /// The time a delivered input that lost its window keeps to join the next one.
66: const WINDOW_CHANGE_ROOM: Duration = Duration::from_millis(500);
67: /// How long an input whose window stays active waits for another window to open.
68: const WINDOW_LINGER: Duration = Duration::from_secs(1);
69: 
70: #[derive(Clone, Copy)]
71: struct AuthorityDeadline {
72:     budget: RequestBudget,
73:     work_end: Instant,
74:     child_end: Option<Instant>,
75:     scale_children: bool,
76:     startup_cleanup_end: Option<Instant>,
77:     cleanup_grace_end: Option<Instant>,
78: }
79: 
80: thread_local! {
81:     static DEADLINE: Cell<Option<AuthorityDeadline>> = const { Cell::new(None) };
82:     static TIMING: RefCell<Option<NativeTiming>> = const { RefCell::new(None) };
83: }
84: 
85: #[cfg(test)]
86: type StartupBrowserBarrier = RefCell<Option<Box<dyn FnOnce()>>>;
87: 
88: #[cfg(test)]
89: thread_local! {
90:     pub(crate) static AUDISS39_OPEN_CUTOFF: Cell<Option<Instant>> = const { Cell::new(None) };
91:     pub(crate) static AUDISS39_BROWSER_READY: StartupBrowserBarrier = const { RefCell::new(None) };
92: }
93: 
94: #[derive(Default, Serialize)]
95: struct NativeTiming {
96:     begin_ns: u64,
97:     end_ns: u64,
98:     // One row per stage in first-occurrence order: name, first start, exclusive duration.
99:     stages: Vec<(&'static str, u64, u64)>,
100:     #[serde(skip)]
101:     active: Option<(&'static str, u64)>,
102: }
103: 
104: impl NativeTiming {
105:     fn pause(&mut self, now: u64) {
106:         if let Some((name, start)) = self.active.take()
107:             && now > start
108:         {
109:             if self.stages.is_empty() {
110:                 self.begin_ns = start;
111:             } else if self.end_ns < start {
112:                 self.record("dispatch", self.end_ns, start);
113:             }
114:             self.record(name, start, now);
115:             self.end_ns = now;
116:         }
117:     }
118: 
119:     fn record(&mut self, name: &'static str, start: u64, end: u64) {
120:         if let Some(row) = self.stages.iter_mut().find(|row| row.0 == name) {
121:             row.2 += end - start;
122:         } else {
123:             self.stages.push((name, start, end - start));
124:         }
125:     }
126: }
127: 
128: pub(crate) struct TimingRequest;
129: 
130: impl TimingRequest {
131:     pub(crate) fn start() -> Self {
132:         TIMING.replace(Some(NativeTiming::default()));
133:         Self
134:     }
135: }
136: 
137: impl Drop for TimingRequest {
138:     fn drop(&mut self) {
139:         TIMING.replace(None);
140:     }
141: }
142: 
143: struct TimingStage(Option<&'static str>);
144: 
145: impl Drop for TimingStage {
146:     fn drop(&mut self) {
147:         TIMING.with_borrow_mut(|current| {
148:             if let Some(timing) = current {
149:                 let now = crate::action::mono_ns();
150:                 timing.pause(now);
151:                 timing.active = self.0.map(|name| (name, now));
152:             }
153:         });
154:     }
155: }
156: 
157: pub(crate) fn timed<T>(name: &'static str, work: impl FnOnce() -> T) -> T {
158:     let _stage = TIMING.with_borrow_mut(|current| {
159:         current.as_mut().map(|timing| {
160:             let now = crate::action::mono_ns();
161:             let parent = timing.active.map(|(name, _)| name);
162:             timing.pause(now);
163:             timing.active = Some((name, now));
164:             TimingStage(parent)
165:         })
166:     });
167:     work()
168: }
169: 
170: fn timed_proposal_hover<T>(proposal: bool, hover: impl FnOnce() -> T) -> T {
171:     // The Run timing seal uses the public stage inventory.
172:     if proposal {
173:         timed("hover", hover)
174:     } else {
175:         hover()
176:     }
177: }
178: 
179: pub(crate) fn native_timing() -> Option<Value> {
180:     TIMING.with_borrow(|current| {
181:         current
182:             .as_ref()
183:             .filter(|timing| !timing.stages.is_empty())
184:             .map(|timing| json!(timing))
185:     })
186: }
187: 
188: struct DeadlineGuard(Option<AuthorityDeadline>);
189: 
190: impl Drop for DeadlineGuard {
191:     fn drop(&mut self) {
192:         DEADLINE.set(self.0);
193:     }
194: }
195: 
196: struct OpenDeadlineGuard {
197:     _authority: DeadlineGuard,
198:     previous_x11_end: Instant,
199: }
200: 
201: impl Drop for OpenDeadlineGuard {
202:     fn drop(&mut self) {
203:         x11::deadline(self.previous_x11_end);
204:     }
205: }
206: 
207: impl AuthorityDeadline {
208:     fn new(budget: RequestBudget, scale_children: bool) -> Self {
209:         Self {
210:             budget,
211:             work_end: Self::before_completion(budget, budget.operation_deadline()),
212:             child_end: None,
213:             scale_children,
214:             startup_cleanup_end: None,
215:             cleanup_grace_end: None,
216:         }
217:     }
218: 
219:     fn before_completion(budget: RequestBudget, end: Instant) -> Instant {
220:         end.checked_sub(budget.scaled(COMPLETION_RESERVE_SECONDS))
221:             .unwrap_or(end.min(Instant::now()))
222:     }
223: 
224:     fn admit(kind: Kind) -> Self {
225:         // The legacy call sites can still have an earlier X11 cutoff. Keep their
226:         // child caps until the caller passes the budget that governs that cutoff.
227:         DEADLINE
228:             .get()
229:             .unwrap_or_else(|| Self::new(RequestBudget::current(kind), false))
230:     }
231: 
232:     fn limit(self, end: Instant) -> Self {
233:         Self {
234:             work_end: self.work_end.min(end),
235:             ..self
236:         }
237:     }
238: 
239:     fn end(self) -> Instant {
240:         self.child_end
241:             .map_or(self.work_end, |end| end.min(self.work_end))
242:     }
243: 
244:     fn limit_child(self, end: Instant) -> Self {
245:         Self {
246:             child_end: Some(self.end().min(end)),
247:             ..self
248:         }
249:     }
250: 
251:     fn enter(self) -> DeadlineGuard {
252:         DeadlineGuard(DEADLINE.replace(Some(self)))
253:     }
254: 
255:     fn enter_open(self, previous_x11_end: Instant) -> OpenDeadlineGuard {
256:         x11::deadline(self.end());
257:         OpenDeadlineGuard {
258:             _authority: self.enter(),
259:             previous_x11_end,
260:         }
261:     }
262: }
263: 
264: /// Run authority work with the budget already admitted by its caller.
265: /// The transport still owns its X11, reply and response deadlines.
266: pub fn with_request_budget<T>(budget: RequestBudget, work: impl FnOnce() -> T) -> T {
267:     let end = budget.operation_deadline();
268:     let _scope = DEADLINE
269:         .get()
270:         .map_or_else(
271:             || AuthorityDeadline::new(budget, true),
272:             |parent| parent.limit(AuthorityDeadline::before_completion(parent.budget, end)),
273:         )
274:         .enter();
275:     work()
276: }
277: 
278: pub(crate) fn with_open_budget<T>(
279:     budget: RequestBudget,
280:     kind: Kind,
281:     work: impl FnOnce() -> T,
282: ) -> T {
283:     let parent = AuthorityDeadline::new(budget, true);
284:     // Leave room inside the operation for rollback. Browser rollback can drain
285:     // the browser and its helpers as well as the display. The IPC reserve still
286:     // belongs to the reply.
287:     let rollback = Duration::from_secs(if kind == Kind::OwnedOpen { 5 } else { 2 });
288:     let cutoff = parent
289:         .work_end
290:         .checked_sub(rollback)
291:         .unwrap_or(parent.work_end.min(Instant::now()));
292:     let _scope = AuthorityDeadline {
293:         startup_cleanup_end: Some(parent.work_end),
294:         ..parent.limit(cutoff)
295:     }
296:     .enter_open(budget.operation_deadline());
297:     #[cfg(test)]
298:     AUDISS39_OPEN_CUTOFF.set(open_deadline());
299:     work()
300: }
301: 
302: pub(crate) fn open_deadline() -> Option<Instant> {
303:     let deadline = DEADLINE.get()?;
304:     deadline.startup_cleanup_end.map(|_| deadline.end())
305: }
306: 
307: fn open_fault(error: Fault) -> Fault {
308:     if error.rc != 3 && open_deadline().is_some_and(|end| Instant::now() >= end) {
309:         Fault {
310:             detail: error.detail,
311:             ..Fault::refuse("deadline")
312:         }
313:     } else {
314:         error
315:     }
316: }
317: 
318: fn open_cleanup_scope() -> Option<OpenDeadlineGuard> {
319:     let current = DEADLINE.get()?;
320:     let end = current.startup_cleanup_end?;
321:     // Share one grace period across notification, TERM and all owned groups.
322:     // Leave the rest of the reserve for forced exits, reaping and removal proof.
323:     let grace_end = current.work_end + end.saturating_duration_since(current.work_end) / 2;
324:     Some(
325:         AuthorityDeadline {
326:             work_end: end,
327:             child_end: None,
328:             startup_cleanup_end: None,
329:             cleanup_grace_end: Some(grace_end),
330:             ..current
331:         }
332:         .enter_open(current.end()),
333:     )
334: }
335: 
336: pub(crate) fn open_cleanup_end() -> Option<Instant> {
337:     let current = DEADLINE.get()?;
338:     current.cleanup_grace_end.map(|_| current.end())
339: }
340: 
341: pub(crate) fn open_cleanup_grace(until: Instant) -> Instant {
342:     DEADLINE
343:         .get()
344:         .and_then(|current| current.cleanup_grace_end)
345:         .or_else(open_deadline)
346:         .map_or(until, |end| until.min(end))
347: }
348: 
349: pub(crate) fn with_open_cleanup_grace<T>(work: impl FnOnce() -> T) -> T {
350:     let _scope = DEADLINE.get().and_then(|current| {
351:         let end = current.cleanup_grace_end?;
352:         Some(current.limit_child(end).enter_open(current.end()))
353:     });
354:     work()
355: }
356: 
357: pub(crate) fn authority_live() -> Result<()> {
358:     if let Some(deadline) = DEADLINE.get() {
359:         let now = Instant::now();
360:         require(now < deadline.work_end, "deadline")?;
361:         require(now < deadline.end(), CHILD_DEADLINE)?;
362:     }
363:     Ok(())
364: }
365: 
366: /// `end`, or the admitted work cutoff if it comes first.
367: pub(crate) fn before_work_end(end: Instant) -> Instant {
368:     DEADLINE.get().map_or(end, |d| end.min(d.end()))
369: }
370: 
371: pub(crate) fn child_deadline(seconds: f64, original: Duration) -> Instant {
372:     let now = Instant::now();
373:     DEADLINE.get().map_or(now + original, |d| {
374:         let cap = if d.scale_children {
375:             d.budget.scaled(seconds)
376:         } else {
377:             original
378:         };
379:         (now + cap).min(d.end())
380:     })
381: }
382: 
383: pub(crate) fn browser_click_focus_deadline() -> Instant {
384:     let now = Instant::now();
385:     DEADLINE.get().map_or(now + Duration::from_secs(1), |d| {
386:         (now + d.budget.scaled(1.0)).min(d.end())
387:     })
388: }
389: 
390: #[cfg(test)]
391: pub(crate) fn before_browser_click_document_recheck() {
392:     tests::interpose(&tests::BEFORE_SETTLE);
393: }
394: 
395: fn with_child_deadline<T>(end: Instant, work: impl FnOnce() -> T) -> T {
396:     let _scope = DEADLINE.get().map(|parent| parent.limit_child(end).enter());
397:     work()
398: }
399: 
400: pub(crate) fn require_child_room(duration: Duration) -> Result<()> {
401:     require(
402:         DEADLINE
403:             .get()
404:             .is_none_or(|d| Instant::now() + duration <= d.work_end),
405:         "deadline",
406:     )?;
407:     authority_live()
408: }
409: 
410: fn authority_sleep(duration: Duration) -> Result<()> {
411:     require_child_room(duration)?;
412:     require(
413:         DEADLINE
414:             .get()
415:             .is_none_or(|d| Instant::now() + duration <= d.end()),
416:         CHILD_DEADLINE,
417:     )?;
418:     timed("settle_wait", || std::thread::sleep(duration));
419:     authority_live()
420: }
421: 
422: fn viewer_observe_cap(registration: &crate::vm::Registration) -> Duration {
423:     // Widget lookup and the optional bridge check each have a three-second timeout.
424:     Duration::from_secs(if registration.bridge.is_some() { 6 } else { 3 })
425: }
426: 
427: fn cleanup_failed_open(owned: &mut Owned, x: &X, w: &Witness, error: &Fault) -> Result<Value> {
428:     cleanup_failed_open_with(owned, x, w, error, || {})
429: }
430: 
431: fn cleanup_failed_open_with(
432:     owned: &mut Owned,
433:     x: &X,
434:     w: &Witness,
435:     error: &Fault,
436:     release_cdp: impl FnOnce(),
437: ) -> Result<Value> {
438:     let skip_notify = error.code == "deadline" || authority_live().is_err();
439:     let cleanup = open_cleanup_scope();
440:     if skip_notify {
441:         let _legacy_scope = cleanup
442:             .is_none()
443:             .then(|| DeadlineGuard(DEADLINE.replace(None)));
444:         release_cdp();
445:         owned.rollback()
446:     } else {
447:         owned.finish_with(x, w, release_cdp)
448:     }
449: }
450: 
451: // The custody submodule imports the same binding lock through its parent.
452: use AuthorityLock as Mutex;
453: 
454: struct AuthorityLock<T> {
455:     data: StdMutex<T>,
456:     handoff: StdMutex<()>,
457:     released: Condvar,
458: }
459: 
460: impl<T> AuthorityLock<T> {
461:     fn new(data: T) -> Self {
462:         Self {
463:             data: StdMutex::new(data),
464:             handoff: StdMutex::new(()),
465:             released: Condvar::new(),
466:         }
467:     }
468: 
469:     fn guard<'a>(&'a self, data: MutexGuard<'a, T>) -> AuthorityGuard<'a, T> {
470:         AuthorityGuard {
471:             lock: self,
472:             data: Some(data),
473:         }
474:     }
475: 
476:     fn wrap<'a>(
477:         &'a self,
478:         result: LockResult<MutexGuard<'a, T>>,
479:     ) -> LockResult<AuthorityGuard<'a, T>> {
480:         match result {
481:             Ok(data) => Ok(self.guard(data)),
482:             Err(error) => Err(PoisonError::new(self.guard(error.into_inner()))),
483:         }
484:     }
485: 
486:     fn lock(&self) -> LockResult<AuthorityGuard<'_, T>> {
487:         self.wrap(self.data.lock())
488:     }
489: 
490:     fn try_lock(&self) -> TryLockResult<AuthorityGuard<'_, T>> {
491:         match self.data.try_lock() {
492:             Ok(data) => Ok(self.guard(data)),
493:             Err(TryLockError::Poisoned(error)) => {
494:                 Err(PoisonError::new(self.guard(error.into_inner())).into())
495:             }
496:             Err(TryLockError::WouldBlock) => Err(TryLockError::WouldBlock),
497:         }
498:     }
499: }
500: 
501: struct AuthorityGuard<'a, T> {
502:     lock: &'a AuthorityLock<T>,
503:     data: Option<MutexGuard<'a, T>>,
504: }
505: 
506: impl<T> Deref for AuthorityGuard<'_, T> {
507:     type Target = T;
508: 
509:     fn deref(&self) -> &T {
510:         self.data.as_deref().unwrap()
511:     }
512: }
513: 
514: impl<T> DerefMut for AuthorityGuard<'_, T> {
515:     fn deref_mut(&mut self) -> &mut T {
516:         self.data.as_deref_mut().unwrap()
517:     }
518: }
519: 
520: impl<T> Drop for AuthorityGuard<'_, T> {
521:     fn drop(&mut self) {
522:         drop(self.data.take());
523:         // Pair release with the waiter's last try_lock before it sleeps.
524:         let _handoff = self
525:             .lock
526:             .handoff
527:             .lock()
528:             .unwrap_or_else(PoisonError::into_inner);
529:         self.lock.released.notify_all();
530:     }
531: }
532: 
533: fn deadline_lock<T>(lock: &AuthorityLock<T>) -> Result<AuthorityGuard<'_, T>> {
534:     let Some(deadline) = DEADLINE.get() else {
535:         return lock.lock().map_err(Fault::runtime);
536:     };
537:     authority_live()?;
538:     let attempt = match lock.try_lock() {
539:         Err(TryLockError::WouldBlock) => timed("queue_wait", || {
540:             let mut handoff = lock.handoff.lock().map_err(Fault::runtime)?;
541:             loop {
542:                 authority_live()?;
543:                 match lock.try_lock() {
544:                     Err(TryLockError::WouldBlock) => {
545:                         #[cfg(test)]
546:                         tests::interpose(&tests::BEFORE_AUTHORITY_WAIT);
547:                         let left = deadline.end().saturating_duration_since(Instant::now());
548:                         (handoff, _) = lock
549:                             .released
550:                             .wait_timeout(handoff, left)
551:                             .map_err(Fault::runtime)?;
552:                     }
553:                     // Convert the result after releasing the handoff so dropping an
554:                     // acquired (including poisoned) guard can notify other waiters.
555:                     attempt => return Ok::<_, Fault>(attempt),
556:                 }
557:             }
558:         })?,
559:         attempt => attempt,
560:     };
561:     let guard = attempt.map_err(Fault::runtime)?;
562:     authority_live()?;
563:     Ok(guard)
564: }
565: 
566: fn try_lock_fault<T>(error: TryLockError<T>) -> Fault {
567:     match error {
568:         TryLockError::WouldBlock => Fault::refuse("session_busy"),
569:         TryLockError::Poisoned(error) => Fault::runtime(error),
570:     }
571: }
572: 
573: // Display custody is also locked by environment's launch and teardown code.
574: pub(crate) fn deadline_display_lock(
575:     lock: &StdMutex<environment::DisplayCustody>,
576: ) -> Result<MutexGuard<'_, environment::DisplayCustody>> {
577:     let Some(deadline) = DEADLINE.get() else {
578:         return lock.lock().map_err(Fault::runtime);
579:     };
580:     loop {
581:         authority_live()?;
582:         match lock.try_lock() {
583:             Ok(guard) => {
584:                 authority_live()?;
585:                 return Ok(guard);
586:             }
587:             Err(TryLockError::WouldBlock) => {
588:                 if !retry_named_poll(deadline.end(), "queue_wait") {
589:                     authority_live()?;
590:                 }
591:             }
592:             Err(error) => return Err(Fault::runtime(error)),
593:         }
594:     }
595: }
596: 
597: #[derive(Serialize, Deserialize)]
598: #[serde(
599:     tag = "op",
600:     content = "args",
601:     rename_all = "snake_case",
602:     deny_unknown_fields
603: )]
604: pub enum Operation {
605:     Profiles {
606:         app: Option<String>,
607:         user_data_dir: Option<PathBuf>,
608:     },
609:     ProfileOpen(Box<crate::profile::Open>),
610:     Open {
611:         display: String,
612:         seed: String,
613:     },
614:     OpenAct {
615:         run: String,
616:         display: String,
617:         seed: String,
618:         #[serde(default, skip_serializing_if = "std::ops::Not::not")]
619:         visual: bool,
620:     },
621:     OpenFixture {
622:         run: String,
623:         display: String,
624:         url: String,
625:         title: String,
626:     },
627:     OpenProgram(Box<ProgramOpen>),
628:     OpenOwnedBrowser(Box<OwnedBrowserOpen>),
629:     BrowserObserve {
630:         session: String,
631:         frame: String,
632:     },
633:     BrowserText {
634:         session: String,
635:         frame: String,
636:         container: Option<String>,
637:         page: usize,
638:     },
639:     BrowserInput {
640:         session: String,
641:         frame: String,
642:         input: BrowserInput,
643:     },
644:     FocusProgram {
645:         session: String,
646:         host: String,
647:         control_epoch: u64,
648:     },
649:     ProgramWindow {
650:         session: String,
651:         frame: String,
652:     },
653:     ProgramEditable {
654:         session: String,
655:         frame: String,
656:     },
657:     Issue {
658:         session: String,
659:         frame: String,
660:     },
661:     Propose {
662:         proposal: Box<Proposal>,
663:     },
664:     Rejoin {
665:         proposal: Box<Proposal>,
666:     },
667:     Attach {
668:         display: String,
669:         xauthority: PathBuf,
670:         xid: u32,
671:         pid: u32,
672:         start_time: u64,
673:         #[serde(default, skip_serializing_if = "Option::is_none")]
674:         browser: Option<Box<Registration>>,
675:         #[serde(default, skip_serializing_if = "Option::is_none")]
676:         ax: Option<Box<AxRegistration>>,
677:     },
678:     ProviderAttach(Box<crate::provider::Registration>),
679:     CaptureGuest {
680:         session: String,
681:     },
682:     ObserveViewerWidget {
683:         session: String,
684:     },
685:     ObserveCheckbox {
686:         session: String,
687:     },
688:     ObserveProfile {
689:         session: String,
690:     },
691:     ObserveLink {
692:         session: String,
693:     },
694:     Capture {
695:         session: String,
696:     },
697:     GroundPublication {
698:         session: String,
699:         frame: String,
700:     },
701:     Elements {
702:         session: String,
703:         frame: u64,
704:         text_of: Option<String>,
705:         text_container: Option<String>,
706:     },
707:     Storage {
708:         session: String,
709:         frame: u64,
710:         key: String,
711:     },
712:     ViewStatus {
713:         session: String,
714:     },
715:     ViewCapture {
716:         session: String,
717:     },
718:     HumanControl {
719:         session: String,
720:         host: String,
721:         geometry: u64,
722:         epoch: u64,
723:     },
724:     HumanInput {
725:         epoch: u64,
726:         input: custody::Input,
727:     },
728:     Type {
729:         session: String,
730:         frame: String,
731:         text: String,
732:     },
733:     Key {
734:         session: String,
735:         frame: String,
736:         chord: String,
737:     },
738:     Close {
739:         session: String,
740:     },
741:     Detach {
742:         session: String,
743:     },
744:     Cancel {
745:         session: String,
746:         frame: String,
747:     },
748:     Release {
749:         session: String,
750:         frame: String,
751:     },
752: }
753: #[derive(Clone, PartialEq)]
754: pub(crate) enum Observation {
755:     Frame,
756:     View,
757:     Link,
758:     Checkbox,
759:     ViewerWidget,
760:     Guest,
761:     Profile,
762:     GroundPublication(String),
763:     OwnedBrowser(String),
764:     BrowserText(String, Option<String>, usize),
765:     ProgramReadback(String),
766:     Fixture(u64, FixtureRead),
767: }
768: /// A fixture read scoped to one visual publication sequence.
769: #[derive(Clone, PartialEq)]
770: pub(crate) enum FixtureRead {
771:     Elements {
772:         text_of: Option<String>,
773:         text_container: Option<String>,
774:     },
775:     Storage {
776:         key: String,
777:     },
778: }
779: impl Operation {
780:     pub(crate) fn observation_kind(&self) -> Option<(String, Observation)> {
781:         let (session, kind) = match self {
782:             Self::ViewCapture { session } => (session, Observation::View),
783:             Self::Capture { session } => (session, Observation::Frame),
784:             Self::GroundPublication { session, frame } => {
785:                 (session, Observation::GroundPublication(frame.clone()))
786:             }
787:             Self::ObserveProfile { session } => (session, Observation::Profile),
788:             Self::BrowserObserve { session, frame } => {
789:                 (session, Observation::OwnedBrowser(frame.clone()))
790:             }
791:             Self::BrowserText {
792:                 session,
793:                 frame,
794:                 container,
795:                 page,
796:             } => (
797:                 session,
798:                 Observation::BrowserText(frame.clone(), container.clone(), *page),
799:             ),
800:             Self::ProgramWindow { session, frame } => (
801:                 session,
802:                 Observation::ProgramReadback(frame.strip_prefix(PROGRAM_READBACK_PREFIX)?.into()),
803:             ),
804:             Self::ObserveLink { session } => (session, Observation::Link),
805:             Self::CaptureGuest { session } => (session, Observation::Guest),
806:             Self::ObserveViewerWidget { session } => (session, Observation::ViewerWidget),
807:             Self::ObserveCheckbox { session } => (session, Observation::Checkbox),
808:             Self::Elements {
809:                 session,
810:                 frame,
811:                 text_of,
812:                 text_container,
813:             } => (
814:                 session,
815:                 Observation::Fixture(
816:                     *frame,
817:                     FixtureRead::Elements {
818:                         text_of: text_of.clone(),
819:                         text_container: text_container.clone(),
820:                     },
821:                 ),
822:             ),
823:             Self::Storage {
824:                 session,
825:                 frame,
826:                 key,
827:             } => (
828:                 session,
829:                 Observation::Fixture(*frame, FixtureRead::Storage { key: key.clone() }),
830:             ),
831:             _ => return None,
832:         };
833:         Some((session.clone(), kind))
834:     }
835: }
836: /// Open an owned X11 program on a new private display or beside a live program.
837: #[derive(Serialize, Deserialize)]
838: #[serde(deny_unknown_fields)]
839: pub struct ProgramOpen {
840:     pub run: String,
841:     pub placement: Placement,
842:     pub launch: environment::Launch,
843:     #[serde(default, skip_serializing_if = "Option::is_none")]
844:     pub executable_identity: Option<environment::FileIdentity>,
845:     #[serde(default, skip_serializing_if = "Option::is_none")]
846:     pub seeds: Option<environment::SeedRef>,
847: }
848: #[derive(Serialize, Deserialize)]
849: #[serde(deny_unknown_fields)]
850: pub struct OwnedBrowserOpen {
851:     pub run: String,
852:     pub placement: Placement,
853:     pub executable_identity: environment::FileIdentity,
854:     pub browser_family: String,
855:     pub profile_mode: String,
856:     pub source_profile_identity: Option<String>,
857:     /// The session bus a clone of a real profile may reach the keyring on.
858:     #[serde(default, skip_serializing_if = "Option::is_none")]
859:     pub secrets_bus: Option<String>,
860:     /// `Some(false)` keeps a clone of a real profile from the keyring.
861:     #[serde(default, skip_serializing_if = "Option::is_none")]
862:     pub secrets_access: Option<bool>,
863:     #[serde(default, skip_serializing_if = "Option::is_none")]
864:     pub user_data_dir: Option<PathBuf>,
865:     #[serde(default, skip_serializing_if = "Option::is_none")]
866:     pub profile_label: Option<String>,
867:     pub initial_url: String,
868:     pub requested_capabilities: Vec<String>,
869: }
870: 
871: impl OwnedBrowserOpen {
872:     pub(crate) fn display(&self) -> &str {
873:         match &self.placement {
874:             Placement::New { display, .. } | Placement::Join { display, .. } => display,
875:         }
876:     }
877: }
878: #[derive(Serialize, Deserialize)]
879: #[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
880: pub enum Placement {
881:     New {
882:         display: String,
883:         screen: String,
884:     },
885:     Join {
886:         display: String,
887:         host: String,
888:         session: String,
889:         #[serde(default, skip_serializing_if = "Option::is_none")]
890:         screen: Option<String>,
891:     },
892: }
893: impl ProgramOpen {
894:     pub(crate) fn display(&self) -> &str {
895:         match &self.placement {
896:             Placement::New { display, .. } | Placement::Join { display, .. } => display,
897:         }
898:     }
899: }
900: pub type Output = (Value, Vec<u8>);
901: 
902: const PROGRAM_READBACK_PREFIX: &str = "readback:";
903: // Covers the aggregate of the legacy walk's node and per-reply bounds.
904: const PROGRAM_READBACK_LIMIT: usize = 64 * 1024 * 1024;
905: 
906: #[derive(Deserialize)]
907: #[serde(untagged)]
908: enum ProgramReadbackQuery {
909:     Read(ProgramReadbackRequest),
910:     Page(ProgramReadbackPage),
911:     Input(ProgramInputWindow),
912: }
913: 
914: /// The window that the input issued for this frame left active.
915: #[derive(Deserialize)]
916: #[serde(deny_unknown_fields)]
917: struct ProgramInputWindow {
918:     input: String,
919: }
920: 
921: #[derive(Deserialize)]
922: #[serde(deny_unknown_fields)]
923: struct ProgramReadbackRequest {
924:     drawable: (u32, u32, u64),
925:     main: u32,
926:     title: String,
927:     root_origin: (i16, i16),
928:     size: (u16, u16),
929:     parent: Option<u32>,
930:     kind: run_ax::ReadbackKind,
931:     deadline_ns: u64,
932: }
933: 
934: #[derive(Deserialize)]
935: #[serde(deny_unknown_fields)]
936: struct ProgramReadbackPage {
937:     token: String,
938:     offset: usize,
939: }
940: 
941: struct ProgramReadbackSnapshot {
942:     token: String,
943:     window: Value,
944:     end: Instant,
945:     payload: String,
946:     next: usize,
947: }
948: 
949: impl ProgramReadbackSnapshot {
950:     fn page(&mut self) -> Value {
951:         // The serialized payload only needs its quotes and backslashes escaped again.
952:         // Leave room for that expansion and for the page metadata.
953:         let room = (crate::ipc::result_room() - 256) / 2;
954:         let start = self.next;
955:         let mut stop = self.payload.len().min(start + room);
956:         while !self.payload.is_char_boundary(stop) {
957:             stop -= 1;
958:         }
959:         self.next = stop;
960:         json!({"readback_page": {
961:             "token": self.token, "offset": start, "total": self.payload.len(),
962:             "data": &self.payload[start..stop],
963:         }})
964:     }
965: }
966: 
967: fn json_output(value: Value) -> Output {
968:     (value, Vec::new())
969: }
970: 
971: #[derive(Default)]
972: struct ProfileView {
973:     // A borrowed session cannot keep its owner's connection alive.
974:     owner: Option<Arc<AuthorityLock<ProfilePort>>>,
975:     reader: Option<Weak<AuthorityLock<ProfilePort>>>,
976: }
977: impl ProfileView {
978:     fn own(port: ProfilePort) -> Self {
979:         let owner = Arc::new(AuthorityLock::new(port));
980:         Self {
981:             reader: Some(Arc::downgrade(&owner)),
982:             owner: Some(owner),
983:         }
984:     }
985:     fn port(&self) -> Result<Arc<AuthorityLock<ProfilePort>>> {
986:         self.reader
987:             .as_ref()
988:             .and_then(Weak::upgrade)
989:             .ok_or_else(|| Fault::refuse("missing_endpoint"))
990:     }
991:     fn read(&self, p: &crate::profile::Candidate, x: &X, w: &Witness) -> Result<Value> {
992:         let port = self.port()?;
993:         let mut port = deadline_lock(&port)?;
994:         require_child_room(Duration::from_secs(2))?;
995:         port.read(p, x, w)
996:     }
997:     fn invalidate(&self) {
998:         if let Some(port) = self.reader.as_ref().and_then(Weak::upgrade) {
999:             port.lock().unwrap_or_else(|e| e.into_inner()).invalidate();
1000:         }
1001:     }
1002: }
1003: /// A launched program's custody link. Its binding's `w` is the active drawable: the main
1004: /// window or the currently selected owned top-level and its transient chain.
1005: struct Program {
1006:     display: environment::Display,
1007:     group: rustix::process::Pid,
1008:     process_root: Option<(u32, u64)>,
1009:     main: Witness,
1010:     /// The last observed display revision and explicit focus stamp.
1011:     focus: (u64, u64),
1012:     path: x11::FocusPath,
1013: }
1014: type Watch = (u32, EventMask);
1015: type Owners = HashMap<u32, (u64, PathBuf)>;
1016: 
1017: #[derive(PartialEq, Eq)]
1018: enum TransientValue {
1019:     Parent(Option<u32>),
1020:     Malformed,
1021: }
1022: 
```
