# src/run_executor.rs, lines 1 to 825, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/run_executor.rs

```text
1: //! Resident GUI runs. A job snapshots the authenticated binding, then waits
2: //! and executes without holding the service lock. Only the journal can turn
3: //! a step into a returned success or a successor into input authority.
4: use super::*;
5: #[cfg(test)]
6: use crate::action::run_journal::{InFlight, overlap::Overlap};
7: use crate::{
8:     action::{
9:         mono_ns,
10:         run_journal::{JournalTiming, Run, RunAdmission, RunScope},
11:     },
12:     atspi::run_ax as ax,
13:     cdp::{
14:         RunField,
15:         page_wait::{Anchor, Progress, Want},
16:     },
17:     run_protocol::{
18:         self, Action as Command, Admission, Custody, Expect, Locator, Observation, Plan, Predicate,
19:         PropertyValue, Receipt, Rect, Reply, Request, Route, Step, StepStatus,
20:     },
21:     run_reactor::{
22:         AppLiveness, Control, Input, Owner, Probe, RunClock, SettlementScheduler, Source,
23:         StepExecutor, Transport, Watermark, Writer,
24:     },
25: };
26: use StepStatus::{
27:     CancelledBeforeInput, Deviated, InputUncertain, Passed, Refused, Settled, Unproved,
28: };
29: use run_grounding::{Grounding, SemanticGuard, VisualGuard};
30: use run_protocol::skills::{Invocation, Review, Scope as SkillScope};
31: 
32: /// All fields come from the resident's retained observation and lease, never
33: /// from the request. The context names this exact frame on this binding.
34: pub struct Published<'a> {
35:     pub frame_id: &'a str,
36:     pub observed: Observation<'a>,
37:     pub observation_end: Instant,
38:     pub provider_end: Instant,
39:     pub lease_end: Instant,
40: }
41: 
42: /// Measurement at the executor boundary, on CLOCK_MONOTONIC. In particular
43: /// CDP acknowledges an edit to this caller *after* its field readback. The
44: /// later effect mark includes independent recapture. These are milestones,
45: /// not additive spans in the transport's timing vocabulary.
46: #[derive(Debug, Serialize)]
47: pub struct StepTrace {
48:     pub index: u8,
49:     pub route: Route,
50:     pub input_ns: Option<u64>,
51:     pub ack_ns: Option<u64>,
52:     pub effect_ns: Option<u64>,
53:     pub commit_ns: Option<u64>,
54:     pub visible_sha256: Option<String>,
55:     pub frame_id: Option<String>,
56:     pub successor_id: Option<String>,
57: }
58: 
59: #[cfg(test)]
60: #[derive(Debug)]
61: pub(super) struct Evidence {
62:     pub frame_sha256: String,
63:     pub proof: Value,
64:     pub wait: Option<Value>,
65: }
66: 
67: #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
68: pub enum Profile {
69:     H1,
70:     C1,
71:     V1,
72:     G1,
73: }
74: 
75: #[derive(Debug, Serialize)]
76: pub struct Shadow {
77:     pub index: u8,
78:     pub profile: Profile,
79:     pub would_settle: bool,
80: }
81: 
82: #[derive(Debug)]
83: pub struct Report {
84:     pub reply: Reply,
85:     pub trace: Vec<StepTrace>,
86:     pub journal: Vec<JournalTiming>,
87:     pub shadow: Vec<Shadow>,
88: }
89: 
90: impl RasterObservation {
91:     pub(super) fn evaluate(&self, step: &StepTrace) -> Option<bool> {
92:         let (ack, commit) = (step.ack_ns?, step.commit_ns?);
93:         if step.route != Route::Visual
94:             || step.input_ns? > ack
95:             || ack >= commit
96:             || step.frame_id.as_ref() != Some(&self.input)
97:             || step.successor_id != self.successor
98:         {
99:             return None;
100:         }
101:         match (&self.successor, step.effect_ns) {
102:             (Some(_), Some(effect))
103:                 if ack <= effect
104:                     && effect < commit
105:                     && step.visible_sha256.as_ref() == Some(&self.digest) => {}
106:             // An independent Lab J never becomes a native successor.
107:             #[cfg(test)]
108:             (None, None) if step.visible_sha256.is_none() => {}
109:             _ => return None,
110:         }
111:         Some(self.changed && self.stable)
112:     }
113: }
114: 
115: impl Report {
116:     fn replay(reply: Reply) -> Self {
117:         Self {
118:             reply,
119:             trace: Vec::new(),
120:             journal: Vec::new(),
121:             shadow: Vec::new(),
122:         }
123:     }
124: 
125:     /// Passive profiles see only immutable observations after the terminal
126:     /// barriers. None means no verdict. In particular there is no comparison
127:     /// against the default verdict and no path back to a writer or receipt.
128:     pub fn record_shadow(
129:         &mut self,
130:         profile: Profile,
131:         evaluate: impl Fn(&StepTrace) -> Option<bool>,
132:     ) {
133:         for step in &self.trace {
134:             if let Some(would_settle) = evaluate(step)
135:                 && !self
136:                     .shadow
137:                     .iter()
138:                     .any(|v| v.index == step.index && v.profile == profile)
139:             {
140:                 self.shadow.push(Shadow {
141:                     index: step.index,
142:                     profile,
143:                     would_settle,
144:                 });
145:             }
146:         }
147:     }
148: }
149: 
150: /// One FIFO and one irreversible uncertainty fence per live incarnation.
151: /// A retired binding still has a read path to its original scoped records.
152: pub struct RunJob {
153:     ledger: Arc<Ledger>,
154:     live: Option<(Owner, Arc<AuthorityLock<Binding>>)>,
155:     principal: String,
156:     incarnation: String,
157:     session: String,
158:     budget: RequestBudget,
159: }
160: 
161: impl Service {
162:     pub fn run_job(&self, principal: &str, session: &str, budget: RequestBudget) -> RunJob {
163:         RunJob {
164:             ledger: self.ledger.clone(),
165:             live: self
166:                 .live
167:                 .get(session)
168:                 .map(|l| (l.run_owner.clone(), l.binding.clone())),
169:             principal: principal.to_owned(),
170:             incarnation: self.incarnation.clone(),
171:             session: session.to_owned(),
172:             budget,
173:         }
174:     }
175: }
176: 
177: impl RunJob {
178:     fn scope(&self) -> RunScope<'_> {
179:         RunScope {
180:             principal: &self.principal,
181:             incarnation: &self.incarnation,
182:             session: &self.session,
183:         }
184:     }
185: 
186:     fn lookup(&self, bytes: &[u8]) -> Result<Reply> {
187:         match self.ledger.admit_run(self.scope(), bytes, None)? {
188:             RunAdmission::Rejoin(reply) => Ok(reply),
189:             RunAdmission::Execute(_) => Err(Fault::refuse("invalid_context")),
190:         }
191:     }
192: 
193:     // ID-only replay validates the sealed step identities in this job's
194:     // principal, incarnation and session. A pending snapshot may contain
195:     // only successful receipts, so matching its prefix alone is insufficient.
196:     fn check_predecessor(&self, chain: &run_protocol::Chain) -> Result<()> {
197:         let query = Request::Rejoin {
198:             schema: run_protocol::RequestSchema::V1,
199:             run_id: chain.run_id.clone(),
200:         };
201:         let predecessor = self.lookup(&query.encode()?)?;
202:         require(
203:             predecessor.status == run_protocol::RunStatus::Completed
204:                 && predecessor.stop_index.is_none()
205:                 && predecessor.receipts.len() == usize::from(predecessor.verified_prefix)
206:                 && predecessor.receipts.iter().all(|r| {
207:                     matches!(r.status, Settled | Passed) && r.custody == Custody::Released
208:                 }),
209:             "incomplete_predecessor",
210:         )?;
211:         require(
212:             predecessor.verified_prefix == chain.verified_prefix,
213:             "invalid_prefix",
214:         )
215:     }
216: 
217:     /// The control reader retains this handle independently of the writer.
218:     pub fn owner(&self) -> Result<Owner> {
219:         self.live
220:             .as_ref()
221:             .map(|(owner, _)| owner.clone())
222:             .ok_or_else(|| Fault::refuse("retired_session"))
223:     }
224: 
225:     pub fn execute(
226:         &self,
227:         bytes: &[u8],
228:         published: Option<Published<'_>>,
229:         queued: impl FnOnce(Control),
230:     ) -> Result<Report> {
231:         self.execute_inner(
232:             bytes,
233:             published,
234:             queued,
235:             None,
236:             #[cfg(test)]
237:             None,
238:         )
239:     }
240: 
241:     /// The resident supplies the review and authenticated current scope.
242:     /// No trigger, page, or untrusted wire field can provide either one.
243:     pub fn execute_skill(
244:         &self,
245:         bytes: &[u8],
246:         published: Option<Published<'_>>,
247:         review: &Review,
248:         scope: &SkillScope,
249:         queued: impl FnOnce(Control),
250:     ) -> Result<Report> {
251:         let call = Invocation::decode(bytes)?;
252:         let prior = match self.lookup(&call.rejoin()?) {
253:             Ok(reply) => Some(reply),
254:             Err(e) if e.code == "unknown_run" => None,
255:             Err(e) => return Err(e),
256:         };
257:         let original = call.context().to_owned();
258:         let (body, context) = review.expand(call).map_err(|e| {
259:             if prior.is_some() {
260:                 Fault::refuse("run_body_changed")
261:             } else {
262:                 e
263:             }
264:         })?;
265:         if prior.is_some() {
266:             // The journal compares the full normalized expansion, even after
267:             // withdrawal. Neither a grant nor renewed trust is needed to read.
268:             return self.lookup(&body).map(Report::replay);
269:         }
270:         let mut live = published.ok_or_else(|| Fault::refuse("holder_required"))?;
271:         require(
272:             original == live.observed.context && original == live.frame_id,
273:             "invalid_context",
274:         )?;
275:         review.qualification(scope)?;
276:         live.observed.context = &context;
277:         self.execute_inner(
278:             &body,
279:             Some(live),
280:             queued,
281:             Some((review, scope)),
282:             #[cfg(test)]
283:             None,
284:         )
285:     }
286: 
287:     fn execute_inner(
288:         &self,
289:         bytes: &[u8],
290:         published: Option<Published<'_>>,
291:         queued: impl FnOnce(Control),
292:         skill: Option<(&Review, &SkillScope)>,
293:         #[cfg(test)] trigger: Option<&standing::Gate<'_>>,
294:     ) -> Result<Report> {
295:         // A retry never needs an unspent frame, queue slot, or a live writer.
296:         match self.lookup(bytes) {
297:             Ok(reply) => return Ok(Report::replay(reply)),
298:             Err(e) if e.code == "invalid_context" && published.is_some() => (),
299:             Err(e) => return Err(e),
300:         }
301:         let live = published.ok_or_else(|| Fault::refuse("invalid_context"))?;
302:         let key = frame::digest(&serde_json::to_vec(&[
303:             &self.principal,
304:             &self.incarnation,
305:             &self.session,
306:         ])?);
307:         let Admission::Execute {
308:             request: Request::Execute(plan),
309:             claim,
310:         } = run_protocol::admit(bytes, &key, None, Some(&live.observed))?
311:         else {
312:             return Err(Fault::refuse("unknown_run"));
313:         };
314:         let (owner, binding) = self
315:             .live
316:             .as_ref()
317:             .ok_or_else(|| Fault::refuse("retired_session"))?;
318:         let clock = RunClock::new(
319:             self.budget,
320:             plan.timeout_ms,
321:             live.lease_end
322:                 .min(live.observation_end)
323:                 .min(live.provider_end),
324:             self.budget.scaled(COMPLETION_RESERVE_SECONDS),
325:             self.budget.scaled(0.05),
326:         )?;
327:         let ticket = owner.queue(clock)?;
328:         let skill_control = skill.map(|_| ticket.control());
329:         #[cfg(test)]
330:         let trigger_control = trigger.map(|_| ticket.control());
331:         queued(ticket.control());
332:         let mut writer = ticket.acquire()?;
333:         // Never replace an earlier caller deadline with a new per-call budget.
334:         let _scope = DEADLINE
335:             .get()
336:             .unwrap_or_else(|| AuthorityDeadline::new(self.budget, true))
337:             .limit(writer.clock().work_end())
338:             .enter();
339:         let mut b = deadline_lock(binding)?;
340:         // Another writer may have won while this caller waited.
341:         match self.lookup(bytes) {
342:             Ok(reply) => return Ok(Report::replay(reply)),
343:             Err(e) if e.code == "invalid_context" => (),
344:             Err(e) => return Err(e),
345:         }
346:         #[cfg(test)]
347:         let _consent = trigger
348:             .zip(trigger_control)
349:             .map(|(gate, c)| gate.attach(c))
350:             .transpose()?;
351:         let _registration = skill
352:             .zip(skill_control)
353:             .map(|((review, scope), control)| review.attach(scope, control))
354:             .transpose()?;
355:         let review = skill.map(|(review, _)| review);
356:         // Only a new claim depends on the predecessor. Its terminal is
357:         // immutable and conveys no grant or observation to this writer.
358:         if let Some(chain) = &plan.chain {
359:             self.check_predecessor(chain)?;
360:         }
361:         let initial = b
362:             .visual
363:             .as_ref()
364:             .and_then(|v| v.publication.as_ref())
365:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
366:         let f = &initial.0;
367:         require(
368:             f.frame_id == live.frame_id
369:                 && f.session == self.session
370:                 && f.host == self.incarnation
371:                 && u32::from(f.width) == live.observed.width
372:                 && u32::from(f.height) == live.observed.height,
373:             "stale_frame",
374:         )?;
375:         require(
376:             match live.observed.route {
377:                 Route::Atspi => b.program_edit.is_some(),
378:                 Route::Cdp => b.owned_browser.is_some(),
379:                 Route::Visual => true,
380:                 Route::Serial => false,
381:             },
382:             "unsupported_target",
383:         )?;
384:         let first = writer.step(&plan.steps[0], live.observation_end, live.provider_end)?;
385:         // The Lab's one-shot opt-in names one admitted body. The reader and
386:         // custody for its liveness observer outlive the executor below.
387:         #[cfg(test)]
388:         let (selected, reader, receiver, custody) = (
389:             b.dead.overlap_select.take(),
390:             Arc::clone(&b.x),
391:             b.w.clone(),
392:             b.program.as_ref().map(|p| p.display.clone()),
393:         );
394:         // H2 is its own one-shot opt-in. Its Lab record holds the open
395:         // predecessor and the staged successor: two intents.
396:         #[cfg(test)]
397:         let (selected, h2) = match b.dead.h2_select.take() {
398:             Some(digest) => (Some((digest, H2_DEPTH)), true),
399:             None => (selected, false),
400:         };
401:         // H0 is a one-shot opt-in on the ordinary serial schedule, never
402:         // beside the overlap or H2 lane. Its lane and rest tracker end with
403:         // this call on every exit.
404:         #[cfg(test)]
405:         let mut b = H0Scope::enter(&mut b, selected.is_none(), &claim.plan_digest);
406:         let mut scheduler = SerialScheduler {
407:             claim: &claim,
408:             observation_end: live.observation_end,
409:             provider_end: live.provider_end,
410:             first_end: first.deadline(),
411:         };
412:         let subjects = Subject::issued(&b, &plan);
413:         let grounding = with_child_deadline(first.deadline(), || {
414:             Grounding::begin(&mut b, live.frame_id, &first)
415:         })?;
416:         #[cfg(test)]
417:         if let Some(gate) = trigger {
418:             gate.reserve(&claim)?;
419:             if let Some(interrupt) = standing::AFTER_RESERVE.take() {
420:                 interrupt()?;
421:             }
422:             first.check()?;
423:             gate.check()?;
424:         }
425:         let journal = match self
426:             .ledger
427:             .admit_run(self.scope(), bytes, Some(&live.observed))?
428:         {
429:             RunAdmission::Rejoin(reply) => return Ok(Report::replay(reply)),
430:             RunAdmission::Execute(run) => run,
431:         };
432:         #[cfg(test)]
433:         RUN_EVIDENCE.with_borrow_mut(|evidence| evidence.clear());
434:         let mut executor = GuiExecutor {
435:             #[cfg(test)]
436:             trigger,
437:             review,
438:             owner,
439:             grounding,
440:             journal,
441:             subjects,
442:             route: live.observed.route,
443:             slots: Vec::new(),
444:             trace: Vec::with_capacity(plan.steps.len()),
445:             raster: HashMap::new(),
446:             stop: None,
447:             failed_barrier: false,
448:             #[cfg(test)]
449:             lab: None,
450:         };
451:         #[cfg(test)]
452:         if let Some((digest, depth)) = selected
453:             && digest == claim.plan_digest
454:         {
455:             let liveness = x11::WmPing::new(&reader, &receiver, move || {
456:                 let display = custody
457:                     .as_deref()
458:                     .ok_or_else(|| Fault::refuse("ping_unavailable"))?;
459:                 deadline_display_lock(display)?.observe_display()
460:             });
461:             executor.lab = Lab::open(
462:                 &self.ledger,
463:                 self.scope(),
464:                 &plan,
465:                 &claim.plan_digest,
466:                 depth,
467:                 executor.grounding.binding,
468:                 Box::new(liveness),
469:             )?;
470:             if let Some(lab) = &mut executor.lab {
471:                 lab.h2 = h2;
472:             }
473:         }
474:         #[cfg(test)]
475:         let mut lane = executor.lab.as_ref().map(|lab| OverlapScheduler {
476:             claim: &claim,
477:             observation_end: live.observation_end,
478:             provider_end: live.provider_end,
479:             first_end: scheduler.first_end,
480:             max_in_flight: lab.record.max_in_flight(),
481:             h2: lab.h2,
482:             decisions: Vec::new(),
483:         });
484:         #[cfg(test)]
485:         let outcome = match &mut lane {
486:             Some(lane) => lane.run(&mut writer, &plan, &mut executor),
487:             None => scheduler.run(&mut writer, &plan, &mut executor),
488:         };
489:         #[cfg(not(test))]
490:         let outcome = scheduler.run(&mut writer, &plan, &mut executor);
491:         if let Err(fault) = outcome
492:             && !executor.failed_barrier
493:         {
494:             // Cancellation/deadline between steps cannot leave a permanent
495:             // PENDING prefix. Commit an explicit no-send at the next ordinal.
496:             #[cfg(not(test))]
497:             let (i, stopped) = (executor.trace.len(), false);
498:             // Every lane ordinal already sent keeps its own factual terminal.
499:             #[cfg(test)]
500:             let (i, stopped) = executor
501:                 .abort_lane(&fault)?
502:                 .unwrap_or((executor.trace.len(), false));
503:             if stopped {
504:                 // The lane's own stop is already the public one.
505:             } else if let Some(step) = plan.steps.get(i) {
506:                 executor.stop_before(i as u8, step, fault)?;
507:             } else {
508:                 return Err(fault);
509:             }
510:         }
511:         #[cfg(test)]
512:         let lab = executor.lab_report(lane.map(|lane| lane.decisions));
513:         let failed = executor.failed_barrier;
514:         if failed && let Some(review) = review {
515:             review.quarantine();
516:         }
517:         let trace = std::mem::take(&mut executor.trace);
518:         let raster = std::mem::take(&mut executor.raster);
519:         let journal = executor
520:             .journal
521:             .timing()
522:             .iter()
523:             .map(|t| JournalTiming {
524:                 barrier: t.barrier,
525:                 index: t.index,
526:                 journal_sync_ns: t.journal_sync_ns,
527:             })
528:             .collect();
529:         drop(executor);
530:         #[cfg(test)]
531:         b.end();
532:         #[cfg(test)]
533:         if let Some(mut report) = lab {
534:             // Read back what a later rejoin will read: the durable facts.
535:             report["journal"] = json!(self.ledger.overlap_evidence(self.scope(), &plan.run_id)?);
536:             OVERLAP_REPORT.set(Some(report));
537:         }
538:         let mut reply = self.lookup(bytes)?;
539:         if failed {
540:             // Only a sealed unresolved intent can report the failed step.
541:             require(
542:                 reply
543:                     .receipts
544:                     .iter()
545:                     .any(|r| r.reason == "intent_without_terminal" && r.custody == Custody::Fenced),
546:                 "journal_unavailable",
547:             )?;
548:         }
549:         reply.timing = writer.timing();
550:         reply.encode(&claim)?;
551:         let mut report = Report {
552:             reply,
553:             trace,
554:             journal,
555:             shadow: Vec::new(),
556:         };
557:         report.record_shadow(Profile::V1, |step| {
558:             (step.route != Route::Visual && step.ack_ns.is_some())
559:                 .then_some(step.visible_sha256.is_some())
560:         });
561:         report.record_shadow(Profile::G1, |step| raster.get(&step.index)?.evaluate(step));
562:         Ok(report)
563:     }
564: }
565: 
566: /// Serial is the only schedule selected by the resident. An executor returns
567: /// only after the terminal barrier and the disposition of its private frame.
568: pub struct SerialScheduler<'a> {
569:     pub claim: &'a run_protocol::Claim,
570:     pub observation_end: Instant,
571:     pub provider_end: Instant,
572:     pub first_end: Instant,
573: }
574: 
575: impl SettlementScheduler for SerialScheduler<'_> {
576:     fn run(
577:         &mut self,
578:         writer: &mut Writer,
579:         plan: &Plan,
580:         executor: &mut dyn StepExecutor,
581:     ) -> Result<Vec<Receipt>> {
582:         // Check the whole admitted body before even the first executor
583:         // call. Step digests alone do not bind timeouts or the projection.
584:         let mut request = serde_json::to_value(plan)?;
585:         request["mode"] = json!("execute");
586:         run_protocol::admit(
587:             &serde_json::to_vec(&request)?,
588:             &self.claim.binding,
589:             Some(self.claim),
590:             None,
591:         )?;
592:         let mut out: Vec<Receipt> = Vec::with_capacity(plan.steps.len());
593:         for (i, step) in plan.steps.iter().enumerate() {
594:             let end = if i == 0 {
595:                 self.first_end.min(self.provider_end)
596:             } else {
597:                 self.provider_end
598:             };
599:             let mut window = writer.step(step, self.observation_end, end)?;
600:             let receipt = executor.execute(i as u8, step, &mut window)?;
601:             receipt.encode()?;
602:             require(
603:                 usize::from(receipt.index) == i
604:                     && receipt.plan_digest == self.claim.plan_digest
605:                     && receipt.action_digest == step.action_digest()?
606:                     && receipt.expectation_digest == step.expectation_digest()?
607:                     && receipt.evidence_policy == plan.evidence_policy,
608:                 "receipt_mismatch",
609:             )?;
610:             let success = matches!(receipt.status, Settled | Passed);
611:             if success {
612:                 require(
613:                     (receipt.status == Passed) == step.is_read()
614:                         && out.last().is_none_or(|prior| {
615:                             prior.epoch[1] == receipt.epoch[0]
616:                                 && prior.sequence[1] <= receipt.sequence[0]
617:                         })
618:                         && receipt.proposal_id.as_ref().is_none_or(|id| {
619:                             !out.iter().any(|r| r.proposal_id.as_ref() == Some(id))
620:                         })
621:                         && (step.wait_until.is_none()
622:                             || receipt.wait_outcome.as_deref() == Some("verified")),
623:                     "receipt_mismatch",
624:                 )?;
625:             }
626:             out.push(receipt);
627:             if !success {
628:                 break;
629:             }
630:         }
631:         Ok(out)
632:     }
633: }
634: 
635: struct GuiExecutor<'a, 'b> {
636:     #[cfg(test)]
637:     trigger: Option<&'a standing::Gate<'a>>,
638:     review: Option<&'a Review>,
639:     owner: &'a Owner,
640:     grounding: Grounding<'b>,
641:     journal: Run<'a>,
642:     subjects: HashMap<String, Subject>,
643:     route: Route,
644:     // Region predicates have no locator. Grounding's slots name only
645:     // committed targets, the journal names every instruction.
646:     slots: Vec<u8>,
647:     trace: Vec<StepTrace>,
648:     raster: HashMap<u8, RasterObservation>,
649:     stop: Option<Fault>,
650:     failed_barrier: bool,
651:     #[cfg(test)]
652:     lab: Option<Box<Lab<'a>>>,
653: }
654: 
655: impl StepTrace {
656:     fn new(index: u8, route: Route) -> Self {
657:         Self {
658:             index,
659:             route,
660:             input_ns: None,
661:             ack_ns: None,
662:             effect_ns: None,
663:             commit_ns: None,
664:             visible_sha256: None,
665:             frame_id: None,
666:             successor_id: None,
667:         }
668:     }
669: 
670:     fn acknowledged(&mut self, r: &mut Receipt) {
671:         self.ack_ns = Some(mono_ns());
672:         r.dispatch_count = Some(1);
673:         r.ack = Some(true);
674:     }
675: }
676: 
677: fn stamp(b: &Binding, r: &mut Receipt) {
678:     r.epoch[1] = b.control;
679:     r.sequence[1] = b.sequence;
680: }
681: 
682: fn duration_ms(duration: Duration) -> u32 {
683:     u32::try_from(duration.as_millis()).unwrap_or(u32::MAX)
684: }
685: 
686: // Both producers rejoin the native paint proof to a separately captured
687: // successor. Measure that bracket without estimating the provider's dwell.
688: fn joined_stability_ms(proved_ns: u64) -> u32 {
689:     duration_ms(Duration::from_nanos(mono_ns().saturating_sub(proved_ns)))
690: }
691: 
692: fn reason(fault: &Fault) -> String {
693:     if fault.code.len() <= 48 && crate::action::valid_id(&fault.code) {
694:         fault.code.clone()
695:     } else {
696:         "native_failure".into()
697:     }
698: }
699: 
700: fn stop(r: &mut Receipt, fault: &Fault, uncertain: bool) {
701:     r.custody = Custody::Released;
702:     // A read that stops after its match reports no match.
703:     r.matched = None;
704:     r.reason = reason(fault);
705:     r.status = if uncertain {
706:         r.custody = Custody::Fenced;
707:         r.reason = "delivery_uncertain".into();
708:         InputUncertain
709:     } else if r.dispatch_count == Some(0)
710:         && r.wait_outcome.is_none()
711:         && matches!(fault.code.as_str(), "cancelled" | "disconnected")
712:     {
713:         CancelledBeforeInput
714:     } else if r.proposal_id.is_none() || r.wait_outcome.as_deref() == Some("unmet") {
715:         Deviated
716:     } else if r.dispatch_count == Some(1) {
717:         Unproved
718:     } else {
719:         Refused
720:     };
721: }
722: 
723: fn reserve(r: &Receipt) -> Result<()> {
724:     // Check the escaped policy as well as the largest terminal fields before
725:     // motion. A recovery intent is substantially smaller than its receipt.
726:     let mut bound = serde_json::to_value(r)?;
727:     bound["reason"] = json!("x".repeat(48));
728:     bound["status"] = json!(CancelledBeforeInput);
729:     bound["epoch"][1] = json!(u64::MAX);
730:     bound["sequence"][1] = json!(u64::MAX);
731:     bound["elapsed_ms"] = json!(u32::MAX);
732:     bound["stability_ms"] = json!(u32::MAX);
733:     bound["stability_policy"] = json!("semantic-visible");
734:     bound["evidence_digest"] = json!(r.plan_digest);
735:     bound["native_outcome"] = json!("verified");
736:     bound["wait_outcome"] = json!("verified");
737:     bound["custody"] = json!(Custody::Released);
738:     bound["dispatch_count"] = Value::Null;
739:     require(
740:         serde_json::to_vec(&bound)?.len() <= run_protocol::MAX_RECEIPT_BYTES,
741:         "receipt_too_large",
742:     )
743: }
744: 
745: enum Ready<'s> {
746:     Visual(Box<VisualGuard<'s>>, Box<Proposal>, Option<Box<RasterMask>>),
747:     Semantic(Box<SemanticGuard<'s>>),
748:     Region,
749: }
750: 
751: impl GuiExecutor<'_, '_> {
752:     fn project(&self, index: u8, step: &Step) -> Result<Option<Step>> {
753:         use run_protocol::{Anchor, Locator, Relation};
754:         if self.slots.len() == usize::from(index) {
755:             return Ok(None);
756:         }
757:         // Keep the journal plan and predicates in the caller's coordinate
758:         // system. Only the locator resolved by Grounding needs a local anchor.
759:         let mut local: Step = serde_json::from_slice(&serde_json::to_vec(step)?)?;
760:         let target = if local.is_read() {
761:             let mut state = local.wait_until.as_mut();
762:             if let Some(Predicate::Event { state: proof, .. }) = state {
763:                 state = Some(proof);
764:             }
765:             match state {
766:                 Some(Predicate::Node { target, .. } | Predicate::Text { target, .. }) => {
767:                     Some(target)
768:                 }
769:                 _ => None,
770:             }
771:         } else {
772:             local.target.as_mut()
773:         };
774:         let Some(Locator::Relation { relation }) = target else {
775:             return Ok(None);
776:         };
777:         if matches!(relation, Relation::FocusSuccessor { .. }) {
778:             require(
779:                 self.slots.last().copied() == index.checked_sub(1),
780:                 "relation_unproved",
781:             )?;
782:         }
783:         let anchor = match relation {
784:             Relation::Child { anchor, .. }
785:             | Relation::ControlledBy { anchor }
786:             | Relation::LabelledBy { anchor }
787:             | Relation::FocusSuccessor { anchor } => anchor,
788:         };
789:         let Anchor::Step(ordinal) = anchor else {
790:             return Ok(None);
791:         };
792:         *ordinal = self
793:             .slots
794:             .iter()
795:             .position(|v| v == ordinal)
796:             .ok_or_else(|| Fault::refuse("invalid_anchor"))? as u8;
797:         Ok(Some(local))
798:     }
799: 
800:     fn fence(&mut self) {
801:         self.owner.input_uncertain();
802:         self.grounding.binding.uncertain = true;
803:         self.grounding.binding.revoke();
804:     }
805: 
806:     fn stop_before(&mut self, index: u8, step: &Step, fault: Fault) -> Result<()> {
807:         let proposal = (!step.is_read()).then(token).transpose()?;
808:         let b = &self.grounding.binding;
809:         let mut trace = StepTrace::new(index, self.route);
810:         if let Err(error) =
811:             self.journal
812:                 .step(index, proposal.as_deref(), b.control, b.sequence, |_, r| {
813:                     r.dispatch_count = Some(0);
814:                     stop(r, &fault, false);
815:                     Ok(())
816:                 })
817:         {
818:             self.fence();
819:             return Err(error);
820:         }
821:         trace.commit_ns = Some(mono_ns());
822:         self.trace.push(trace);
823:         Ok(())
824:     }
825: 
```
