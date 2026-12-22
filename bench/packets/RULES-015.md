# src/authority.rs, lines 10281 to 10999, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
10281:     fn note(&mut self, event: &Event) -> bool {
10282:         let hit = match event {
10283:             Event::UnmapNotify(e) => e.window == self.drawable || e.event == self.drawable,
10284:             Event::MapNotify(e) => e.window == self.drawable || e.event == self.drawable,
10285:             Event::ReparentNotify(e) => e.window == self.drawable || e.event == self.drawable,
10286:             Event::DestroyNotify(e) => e.window == self.drawable || e.event == self.drawable,
10287:             Event::ConfigureNotify(e) => e.window == self.drawable || e.event == self.drawable,
10288:             Event::VisibilityNotify(e) => e.window == self.drawable,
10289:             Event::Unknown(raw)
10290:                 if raw.len() == 32 && Some(raw[0]) == self.damage && raw[1] & 0x7f == 0 =>
10291:             {
10292:                 // DAMAGE RawRectangles is relative to the subscribed drawable.
10293:                 // Child coordinates cannot be excluded using the parent's R.
10294:                 let area = |i| [raw[i], raw[i + 1]];
10295:                 let x = i32::from(i16::from_ne_bytes(area(16)));
10296:                 let y = i32::from(i16::from_ne_bytes(area(18)));
10297:                 let (left, top, width, height) = self.region;
10298:                 raw[4..8] != self.drawable.to_ne_bytes()
10299:                     || (x < i32::from(left) + i32::from(width)
10300:                         && y < i32::from(top) + i32::from(height)
10301:                         && x + i32::from(u16::from_ne_bytes(area(20))) > i32::from(left)
10302:                         && y + i32::from(u16::from_ne_bytes(area(22))) > i32::from(top))
10303:             }
10304:             _ => false,
10305:         };
10306:         self.dirty |= hit;
10307:         hit
10308:     }
10309: }
10310: 
10311: /// Reuse the checked motion's DAMAGE subscription after the button. A hit
10312: /// wakes a full capture; silence never licenses skipping an intervening tick.
10313: struct RasterWake<'x> {
10314:     run_motion: bool,
10315:     x: &'x X,
10316:     damage: Option<x11::HoverDamage<'x>>,
10317:     moved: bool,
10318: }
10319: 
10320: // Matches HoverDamage's replay cap on the shared X reader.
10321: const RASTER_PENDING_LIMIT: usize = 128;
10322: 
10323: #[derive(Debug, PartialEq, Eq)]
10324: enum RasterSignal {
10325:     Hint,
10326:     Timer,
10327:     Lost,
10328: }
10329: 
10330: impl RasterWake<'_> {
10331:     fn arm(&mut self, hit: &x11::Hit) {
10332:         // Optional hint only. The checked motion and full wait work even
10333:         // when this X server cannot provide a DAMAGE subscription.
10334:         self.damage = x11::HoverDamage::arm(self.x, hit).ok().flatten();
10335:     }
10336: 
10337:     fn replay(&self, b: &mut Binding, pending: Vec<Event>) -> Result<()> {
10338:         let epoch = (b.geometry, b.control);
10339:         let replay = drain_pending(
10340:             &b.x,
10341:             b.main(),
10342:             (&mut b.geometry, &mut b.control, &mut b.dead),
10343:             pending,
10344:             |_| true,
10345:         );
10346:         if replay.is_err() || epoch != (b.geometry, b.control) {
10347:             b.revoke();
10348:             replay?;
10349:             return Err(Fault::refuse("unjoined_effect"));
10350:         }
10351:         Ok(())
10352:     }
10353: 
10354:     fn retry(&mut self, b: &mut Binding, dwell: &mut RasterDwell, until: Instant) -> Result<bool> {
10355:         let until = DEADLINE.get().map_or(until, |d| until.min(d.end()));
10356:         let now = Instant::now();
10357:         let wake = dwell.next_poll(now, until);
10358:         if wake > now {
10359:             if let Some(watch) = &self.damage {
10360:                 let fence = b.dead.raster;
10361:                 let region = !self.moved || dwell.first.is_some();
10362:                 let size = b.dead.raster_trial.as_ref().map(|t| t.mask.size());
10363:                 #[cfg(test)]
10364:                 let canvas = b.dead.canvas.is_some();
10365:                 let mut covered = true;
10366:                 let signal = dwell.wait_damage(
10367:                     wake,
10368:                     |end, events| {
10369:                         #[cfg(test)]
10370:                         if canvas {
10371:                             return x11::canvas::wait(self.x, end, events);
10372:                         }
10373:                         match fence {
10374:                             Some(fence) if region => fence.wait_region(end, events, || {
10375:                                 let event = self.x.poll_for_event()?;
10376:                                 if let (Some(size), Some(e)) = (size, &event) {
10377:                                     covered &= fence.known_extent(e, size);
10378:                                 }
10379:                                 Ok(event)
10380:                             }),
10381:                             _ => {
10382:                                 // HoverDamage consumes off-point paint without
10383:                                 // exposing its extent to the region observer.
10384:                                 covered = false;
10385:                                 watch.wait(end, events)
10386:                             }
10387:                         }
10388:                     },
10389:                     |pending| self.replay(b, pending),
10390:                 );
10391:                 #[cfg(test)]
10392:                 for event in h0::WOKE.take() {
10393:                     if let Some(rest) = &mut b.dead.rest {
10394:                         rest.note(&event);
10395:                     }
10396:                 }
10397:                 let signal = signal?;
10398:                 if !covered || signal == RasterSignal::Lost {
10399:                     b.dead.lose_raster_coverage();
10400:                 }
10401:                 if signal == RasterSignal::Lost {
10402:                     #[cfg(test)]
10403:                     if let Some(canvas) = &mut b.dead.canvas {
10404:                         canvas.invalidate("lost_coverage");
10405:                     }
10406:                     self.damage = None;
10407:                 }
10408:             } else {
10409:                 timed("poll_wait", || {
10410:                     std::thread::sleep(wake.saturating_duration_since(Instant::now()))
10411:                 });
10412:             }
10413:         }
10414:         match authority_live() {
10415:             Err(error) if error.code == CHILD_DEADLINE => Ok(false),
10416:             other => other.map(|()| Instant::now() < until),
10417:         }
10418:     }
10419: }
10420: 
10421: /// Private, active Run adapter. The ordinary visual executor retains the
10422: /// grant, XTEST pair, ACK, F/G/J and journal. The extra observer can veto a
10423: /// proof, never manufacture one. Its lifetime also bounds the generation.
10424: #[cfg(test)]
10425: mod canvas {
10426:     use super::*;
10427:     use run_grounding::{Grounding, GuardPhase, VisualGuard};
10428:     use x11::canvas::{Canvas, OBSERVE, PAIRS};
10429: 
10430:     // Keep the full serial hover and F-to-G stability windows, plus room for
10431:     // motion, press, capture and the independent final join.
10432:     const SERIAL_RESERVE: Duration = Duration::from_millis(1200);
10433: 
10434:     fn probe_room(end: Instant, legs: usize) -> bool {
10435:         Instant::now() + OBSERVE * (legs as u32) < end
10436:     }
10437: 
10438:     pub(super) fn own_crossing(event: &Event, requests: &[u16; 4]) -> bool {
10439:         matches!(event, Event::EnterNotify(e) | Event::LeaveNotify(e)
10440:             if matches!(e.mode, NotifyMode::GRAB | NotifyMode::UNGRAB) && requests[2..].contains(&e.sequence))
10441:     }
10442: 
10443:     fn state(b: &mut Binding) -> &mut Canvas {
10444:         b.dead.canvas.as_deref_mut().unwrap()
10445:     }
10446: 
10447:     // A revoked canvas cannot arm. Without a taint the ordinary executor
10448:     // still owes the step its full serial dwell inside the original deadline.
10449:     fn disarmed(b: &mut Binding) -> Result<bool> {
10450:         if state(b).audit.taint.is_some() {
10451:             Err(Fault::refuse("canvas_coverage"))
10452:         } else {
10453:             Ok(false)
10454:         }
10455:     }
10456: 
10457:     // One writer and reader throughout. Never sleep while holding the server
10458:     // grab. Every interval starts *after* checked motion, landing and capture.
10459:     fn calibrate(
10460:         b: &mut Binding,
10461:         guard: &VisualGuard<'_>,
10462:         p: &Proposal,
10463:         hover: RunHover<'_>,
10464:         watch: &mut x11::HoverDamage<'_>,
10465:         probe_end: Instant,
10466:     ) -> Result<bool> {
10467:         let x = Arc::clone(&b.x);
10468:         let window = hover.window;
10469:         let Some(points) = state(b).points(&x)? else {
10470:             return Ok(false);
10471:         };
10472:         let display = b.program.as_ref().unwrap().display.clone();
10473:         for (i, (enter, point)) in points
10474:             .into_iter()
10475:             .flat_map(|(a, b)| [(true, a), (false, b)])
10476:             .enumerate()
10477:         {
10478:             window.check()?;
10479:             let legs = PAIRS * 2 - i;
10480:             if !probe_room(probe_end, legs) {
10481:                 return disarmed(b);
10482:             }
10483:             // The initial refresh joins the frame. Before each motion the
10484:             // queued events and the checked grab rejoin that same generation.
10485:             b.drain()?;
10486:             let lock_end = probe_end - OBSERVE * legs as u32;
10487:             let d = match with_child_deadline(lock_end, || deadline_display_lock(&display)) {
10488:                 Err(error) if error.code == CHILD_DEADLINE => return disarmed(b),
10489:                 result => result?,
10490:             };
10491:             let armed = x11::grabbed(&x, || {
10492:                 d.idle()?;
10493:                 b.holder.ai()?;
10494:                 let program = b
10495:                     .program
10496:                     .as_ref()
10497:                     .ok_or_else(|| Fault::refuse("not_program"))?;
10498:                 require((d.revision, d.focus) == program.focus, "stale_focus")?;
10499:                 let owners = program.owners(&x, &b.w)?;
10500:                 let owned = |pid| owners.contains_key(&pid);
10501:                 program.pixels(&x, &b.w, owned)?;
10502:                 x11::unobscured(&x, &b.w)?;
10503:                 let main = b.main();
10504:                 let probe = x11::input_idle(&x, main)?;
10505:                 drain_observing(
10506:                     &x,
10507:                     main,
10508:                     (&mut b.geometry, &mut b.control, &mut b.dead),
10509:                     |e| {
10510:                         !own_crossing(e, &probe)
10511:                             && !matches!(e, Event::FocusIn(f) | Event::FocusOut(f)
10512:                         if matches!(f.mode, NotifyMode::GRAB | NotifyMode::UNGRAB) && probe.contains(&f.sequence))
10513:                     },
10514:                 )?;
10515:                 let pointer = x.query_pointer(x11::root(&x))?.reply()?;
10516:                 require(
10517:                     pointer.same_screen
10518:                         && u16::from(pointer.mask) == 0
10519:                         && pointer.child == if enter { 0 } else { main }
10520:                         && x.query_keymap()?.reply()?.keys == [0; 32],
10521:                     "input_state_changed",
10522:                 )?;
10523:                 let canvas = b.dead.canvas.as_mut().unwrap();
10524:                 match canvas.identity(&x, &b.w, b.geometry) {
10525:                     Err(error) if error.code == "canvas_coverage" => return Ok(false),
10526:                     result => result?,
10527:                 }
10528:                 canvas.sample(&x)?;
10529:                 if !canvas.available() {
10530:                     // The previous leg ended on paint or changed pixels.
10531:                     return Ok(false);
10532:                 }
10533:                 require(
10534:                     b.credits.contains(&p.frame)
10535:                         && b.grant.as_ref().is_some_and(|(id, epoch)| {
10536:                             *id == p.frame && *epoch == (b.geometry, b.control)
10537:                         })
10538:                         && !b.retired
10539:                         && !b.uncertain,
10540:                     "invalid_grant",
10541:                 )?;
10542:                 guard.recheck(&x, &b.w, false, main, owned, GuardPhase::BeforeMotion)?;
10543:                 if let Some(condition) = &b.dead.run_region {
10544:                     condition.check(&x, &b.w)?;
10545:                 }
10546:                 authority_live()?;
10547:                 if !probe_room(probe_end, legs) {
10548:                     return Ok(false);
10549:                 }
10550:                 canvas.probe(watch, point, enter, window)?;
10551:                 Ok(true)
10552:             })?;
10553:             drop(d);
10554:             if !armed {
10555:                 return disarmed(b);
10556:             }
10557:             tests::interpose(&tests::AFTER_CANVAS_MOTION);
10558:             b.drain()?;
10559:             if !probe_room(probe_end, legs) {
10560:                 return disarmed(b);
10561:             }
10562:             state(b).start_leg(&x)?;
10563:             let end = Instant::now() + OBSERVE;
10564:             if end + OBSERVE * (legs - 1) as u32 >= probe_end {
10565:                 return disarmed(b);
10566:             }
10567:             loop {
10568:                 window.check()?;
10569:                 authority_live()?;
10570:                 if !state(b).available() {
10571:                     return disarmed(b);
10572:                 }
10573:                 let now = Instant::now();
10574:                 if now >= end {
10575:                     break;
10576:                 }
10577:                 authority_sleep((end - now).min(Duration::from_millis(10)))?;
10578:                 state(b).sample(&x)?;
10579:                 b.drain()?;
10580:             }
10581:             window.check()?;
10582:             tests::interpose(&tests::CANVAS_LEG_END);
10583:             state(b).sample(&x)?;
10584:             b.drain()?;
10585:             if !state(b).available() {
10586:                 return disarmed(b);
10587:             }
10588:             state(b).end_leg(&x)?;
10589:         }
10590:         Ok(probe_room(probe_end, 0) && state(b).seal())
10591:     }
10592: 
10593:     pub(super) fn execute(
10594:         run: &mut Grounding<'_>,
10595:         guard: VisualGuard<'_>,
10596:         p: &Proposal,
10597:         record: &mut Value,
10598:         hover: RunHover<'_>,
10599:     ) -> Result<()> {
10600:         let b = &mut run.binding;
10601:         let window = hover.window;
10602:         let (px, py) = guard.point;
10603:         let region = p.raster_region()?;
10604:         let deadline = DEADLINE
10605:             .get()
10606:             .map_or(window.deadline(), |d| d.end().min(window.deadline()));
10607:         let Some(probe_end) = deadline.checked_sub(SERIAL_RESERVE) else {
10608:             return run.execute_visual(guard, p, record, hover);
10609:         };
10610:         if b.owned.is_none()
10611:             || b.profile.is_some()
10612:             || b.owned_browser.is_some()
10613:             || b.browser.is_some()
10614:             || b.program_edit.is_some()
10615:             || b.program.as_ref().is_none_or(|program| program.main != b.w)
10616:             || !px.checked_sub(region.0).is_some_and(|v| v < region.2)
10617:             || !py.checked_sub(region.1).is_some_and(|v| v < region.3)
10618:             || !probe_room(probe_end, 2 * PAIRS)
10619:         {
10620:             return run.execute_visual(guard, p, record, hover);
10621:         }
10622:         window.check()?;
10623:         b.refresh()?;
10624:         let frame = run.frame()?;
10625:         require(
10626:             frame.frame_id == p.frame
10627:                 && frame.control_epoch == hover.motion.generation
10628:                 && frame.sequence == hover.motion.sequence
10629:                 && p.decision.action.point() == Some(guard.point)
10630:                 && p.decision.action.kind == "click_at",
10631:             "stale_frame",
10632:         )?;
10633:         let b = &mut run.binding;
10634:         let x = Arc::clone(&b.x);
10635:         let root = x11::root(&x);
10636:         let mut masks = WatchRollback {
10637:             x: &x,
10638:             outgoing: None,
10639:             incoming: None,
10640:         };
10641:         let watch = x11::grabbed(&x, || {
10642:             let hit = x11::program_hit(&x, &b.w, px, py, |pid| pid == b.w.pid)?;
10643:             if x.query_tree(root)?.reply()?.children != [b.w.xid]
10644:                 || !x.query_tree(b.w.xid)?.reply()?.children.is_empty()
10645:             {
10646:                 return Ok(None);
10647:             }
10648:             add_watch(&x, root, x11::canvas::root_mask(), &mut masks.outgoing)?;
10649:             add_watch(&x, b.w.xid, x11::canvas::mask(), &mut masks.incoming)?;
10650:             let Some(watch) = x11::HoverDamage::arm(&x, &hit)? else {
10651:                 return Ok(None);
10652:             };
10653:             let canvas = match Canvas::new(
10654:                 &x,
10655:                 &watch,
10656:                 &b.w,
10657:                 b.geometry,
10658:                 hover.motion,
10659:                 region,
10660:                 hit.point,
10661:             ) {
10662:                 Err(error) if error.code == "canvas_coverage" => return Ok(None),
10663:                 result => result?,
10664:             };
10665:             b.dead.canvas = Some(Box::new(canvas));
10666:             Ok(Some(watch))
10667:         })?;
10668:         let Some(mut watch) = watch else {
10669:             drop(masks);
10670:             return run.execute_visual(guard, p, record, hover);
10671:         };
10672:         let calibration = b
10673:             .drain()
10674:             .and_then(|_| calibrate(b, &guard, p, hover, &mut watch, probe_end))
10675:             .and_then(|armed| {
10676:                 if armed {
10677:                     tests::interpose(&tests::AFTER_CALIBRATION);
10678:                     if !probe_room(probe_end, 0) {
10679:                         b.drain()?;
10680:                         return disarmed(b);
10681:                     }
10682:                 }
10683:                 Ok(armed)
10684:             });
10685:         let moved = state(b).moved;
10686:         let result = match calibration {
10687:             Ok(true) => {
10688:                 let terminal = |stamp, step: &StepWindow<'_>| {
10689:                     step.check()?;
10690:                     Ok(stamp == hover.motion && step.deadline() == window.deadline())
10691:                 };
10692:                 run.execute_visual(
10693:                     guard,
10694:                     p,
10695:                     record,
10696:                     RunHover {
10697:                         terminal: &terminal,
10698:                         ..hover
10699:                     },
10700:                 )
10701:                 .and_then(|_| {
10702:                     x11::grabbed(&x, || {
10703:                         window.check()?;
10704:                         let b = &mut run.binding;
10705:                         // The extra observer vetoes only an accelerated proof.
10706:                         // A step that kept the serial dwell is the ordinary
10707:                         // executor's own result.
10708:                         if state(b).audit.early {
10709:                             b.dead
10710:                                 .canvas
10711:                                 .as_mut()
10712:                                 .unwrap()
10713:                                 .identity(&b.x, &b.w, b.geometry)?;
10714:                             b.drain()?;
10715:                             require(state(b).audit.taint.is_none(), "canvas_tainted")?;
10716:                         }
10717:                         Ok(())
10718:                     })
10719:                 })
10720:             }
10721:             Ok(false) => {
10722:                 let mut canvas = b.dead.canvas.take().unwrap();
10723:                 canvas.revoke("uncalibrated");
10724:                 let safe = canvas.audit.taint.is_none();
10725:                 tests::CANVAS_AUDIT.set(Some(canvas.audit));
10726:                 drop(watch);
10727:                 drop(masks);
10728:                 let outcome = if safe {
10729:                     run.execute_visual(guard, p, record, hover)
10730:                 } else {
10731:                     Err(Fault::refuse("canvas_coverage"))
10732:                 };
10733:                 if moved {
10734:                     record["motion"] = json!(true);
10735:                 }
10736:                 return outcome;
10737:             }
10738:             Err(error) => Err(error),
10739:         };
10740:         let mut canvas = run.binding.dead.canvas.take().unwrap();
10741:         if result.is_err() {
10742:             canvas.revoke("interrupted");
10743:         }
10744:         tests::CANVAS_AUDIT.set(Some(canvas.audit));
10745:         if moved {
10746:             record["motion"] = json!(true);
10747:         }
10748:         result
10749:     }
10750: }
10751: 
10752: /// Isolated Lab builds only: H0 stays off in release. A pure raster left
10753: /// click whose pointer already rests on the same owned hit, with a sealed
10754: /// rest certificate, sends one checked press and one checked release and no
10755: /// motion. The ordinary final guard, grant, intent, ACK, F, G, J and journal
10756: /// stay as they are. A withheld credit takes the ordinary full staged hover.
10757: #[cfg(test)]
10758: mod h0 {
10759:     use super::*;
10760: 
10761:     thread_local! {
10762:         /// Paint a region wait consumed as its wake, for the rest tracker.
10763:         pub(super) static WOKE: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) };
10764:     }
10765: 
10766:     #[derive(Default)]
10767:     pub(super) struct Lane {
10768:         /// The ordinal the executor is attempting.
10769:         pub(super) step: Option<u8>,
10770:         /// Every decision: armed, credited, withheld, unsent or uncertain.
10771:         pub(super) log: Vec<Value>,
10772:     }
10773: 
10774:     impl Lane {
10775:         pub(super) fn record(&mut self, mut entry: Value) {
10776:             entry["index"] = json!(self.step);
10777:             entry["at_ns"] = json!(crate::action::mono_ns());
10778:             self.log.push(entry);
10779:         }
10780:     }
10781: 
10782:     /// Whether a failed no-motion delivery leaves a motion on record: the
10783:     /// bracket reported one, or held more than the checked press and release.
10784:     /// A lost ACK, a held button or an unclosed bracket sent none.
10785:     pub(super) fn moved(error: &Fault) -> bool {
10786:         matches!(error.code.as_str(), x11::rest::MOTION | x11::rest::REQUESTS)
10787:     }
10788: }
10789: 
10790: /// Isolated Lab builds only: H2 stays off in release. After the checked ACK
10791: /// and validated F of one ordinal, the next may take its single checked
10792: /// motion while that proof is still open. Its press waits for the earlier
10793: /// terminal and then re-enters the ordinary wait and final guard with this
10794: /// recorded move. Nothing here presses, settles or shortens a window.
10795: #[cfg(test)]
10796: mod h2 {
10797:     use super::*;
10798: 
10799:     /// The motion-only half answers with this once the move is recorded.
10800:     pub(super) const STAGED: &str = "h2_staged";
10801:     /// Beyond the hover window itself, inside the step's own deadline.
10802:     pub(super) const ROOM: Duration = Duration::from_millis(150);
10803: 
10804:     /// One real checked motion and what it stays bound to.
10805:     pub(super) struct Move {
10806:         pub(super) point: (i16, i16),
10807:         pub(super) receiver: Option<x11::Hit>,
10808:         pub(super) geometry: Option<Vec<[i32; 5]>>,
10809:         /// Geometry and control epochs of the grant that authorized it.
10810:         pub(super) issued: (u64, u64),
10811:         pub(super) region: RasterBox,
10812:         /// The whole R before the motion, as compared under that grab.
10813:         pub(super) baseline: Vec<u8>,
10814:         pub(super) motion: Stamp,
10815:         /// Taken after UngrabServer: the hover window starts here.
10816:         pub(super) at: Instant,
10817:         pub(super) at_ns: u64,
10818:         pub(super) used: bool,
10819:     }
10820: 
10821:     pub(super) enum Slot {
10822:         /// Stop after the checked motion and record it.
10823:         Stage,
10824:         Staged(Box<Move>),
10825:         /// Resume at the wait and final guard without another motion.
10826:         Resume(Box<Move>),
10827:     }
10828: }
10829: 
10830: /// Isolated Lab builds only: S1 stays off in release. A later press may cross
10831: /// once every open predecessor has a validated F, while their proofs are
10832: /// still open. Each ordinal keeps its own ACK, both baselines, F, G and J.
10833: /// This window can withhold or taint a proof. It never supplies one.
10834: #[cfg(test)]
10835: mod overlap {
10836:     use super::*;
10837:     use crate::{action::mono_ns, run_reactor::AppLiveness};
10838: 
10839:     pub(super) const UNQUALIFIED: &str = "overlap_hover_unqualified";
10840:     pub(super) const TAINTED: &str = "overlap_tainted";
10841:     /// Between two click points, on at least one axis.
10842:     pub(super) const POINT_GAP: u32 = 96;
10843:     const TICK: Duration = Duration::from_millis(25);
10844: 
10845:     /// The armed proof of one checked press, taken at the split point.
10846:     pub(super) struct Sent {
10847:         pub(super) proof: RasterProof,
10848:         pub(super) gesture: Gesture,
10849:         pub(super) before: Frame,
10850:         pub(super) source: Witness,
10851:         pub(super) revision: Option<u64>,
10852:     }
10853: 
10854:     #[derive(Default)]
10855:     pub(super) struct Detach {
10856:         /// A predecessor is still open: refuse the press unless erratum 2 holds.
10857:         pub(super) strict: bool,
10858:         pub(super) hover_clean: Option<bool>,
10859:         pub(super) sent: Option<Sent>,
10860:     }
10861: 
10862:     struct Matured {
10863:         f_frame: String,
10864:         f_sha256: String,
10865:         sha256: String,
10866:         frame: String,
10867:         sequence: u64,
10868:     }
10869: 
10870:     pub(super) struct Proof {
10871:         pub(super) effect: Value,
10872:         /// The independent J, later than G and than the joined reply.
10873:         pub(super) frame: String,
10874:         pub(super) frame_sha256: String,
10875:         pub(super) sequence: u64,
10876:         pub(super) visible: String,
10877:         pub(super) proved_ns: u64,
10878:     }
10879: 
10880:     pub(super) enum Verdict {
10881:         Open,
10882:         Settled(Box<Proof>),
10883:         Unproved(&'static str),
10884:     }
10885: 
10886:     #[derive(Clone, Default, Serialize)]
10887:     pub(super) struct Marks {
10888:         pub(super) f_ns: Option<u64>,
10889:         pub(super) g_ns: Option<u64>,
10890:         pub(super) j_ns: Option<u64>,
10891:         pub(super) probes: u32,
10892:         pub(super) resets: u32,
10893:     }
10894: 
10895:     pub(super) struct Ordinal {
10896:         pub(super) index: u8,
10897:         pub(super) end: Instant,
10898:         pub(super) region: RasterBox,
10899:         pub(super) hover_clean: bool,
10900:         pub(super) taint: Option<&'static str>,
10901:         pub(super) marks: Marks,
10902:         sent: Sent,
10903:         ack: Value,
10904:         // This ordinal's place among the lane's acknowledged presses, and
10905:         // the number of input attempts the lane had made by then.
10906:         own: u64,
10907:         inputs: u64,
10908:         dwell: RasterDwell,
10909:         f: Option<(String, Instant)>,
10910:         g: Option<Matured>,
10911:         proof: Option<Box<Proof>>,
10912:         fault: Option<&'static str>,
10913:     }
10914: 
10915:     #[derive(Default, Serialize)]
10916:     pub(super) struct Measure {
10917:         pub(super) probes: u32,
10918:         pub(super) capture_ns: u64,
10919:         pub(super) diff_ns: u64,
10920:         pub(super) diff_ns_max: u64,
10921:         pub(super) pings: u32,
10922:         pub(super) ping_ns: u64,
10923:         pub(super) ping_ns_max: u64,
10924:         pub(super) withheld: u32,
10925:         pub(super) lost_samples: u32,
10926:         pub(super) resets: u32,
10927:     }
10928: 
10929:     pub(super) struct Lane {
10930:         open: Vec<Ordinal>,
10931:         presses: u64,
10932:         inputs: u64,
10933:         last_press: Option<Instant>,
10934:         base: Option<Vec<u8>>,
10935:         closed: Option<&'static str>,
10936:         // The press frontier a joined application reply answered, and when.
10937:         live: Option<(u64, Instant)>,
10938:         // H2: the staged moves of later ordinals, and the latest of them.
10939:         moves: u64,
10940:         last_move: Option<Instant>,
10941:         due: Instant,
10942:         pub(super) log: Vec<Value>,
10943:         pub(super) measure: Measure,
10944:     }
10945: 
10946:     fn intersects(a: RasterBox, b: RasterBox) -> bool {
10947:         let wide = |v: u16| u32::from(v);
10948:         wide(a.0) < wide(b.0) + wide(b.2)
10949:             && wide(b.0) < wide(a.0) + wide(a.2)
10950:             && wide(a.1) < wide(b.1) + wide(b.3)
10951:             && wide(b.1) < wide(a.1) + wide(a.3)
10952:     }
10953: 
10954:     fn inside(outer: RasterBox, inner: RasterBox) -> bool {
10955:         let wide = |v: u16| u32::from(v);
10956:         outer.0 <= inner.0
10957:             && outer.1 <= inner.1
10958:             && wide(inner.0) + wide(inner.2) <= wide(outer.0) + wide(outer.2)
10959:             && wide(inner.1) + wide(inner.3) <= wide(outer.1) + wide(outer.3)
10960:     }
10961: 
10962:     /// Whether any byte outside every open region differs between two
10963:     /// whole-window samples of the same layout.
10964:     pub(super) fn strayed(before: &[u8], after: &[u8], width: u16, open: &[RasterBox]) -> bool {
10965:         let stride = usize::from(width) * 3;
10966:         if before.len() != after.len() || stride == 0 || !before.len().is_multiple_of(stride) {
10967:             return true;
10968:         }
10969:         let rows = before.chunks_exact(stride).zip(after.chunks_exact(stride));
10970:         for (y, (old, new)) in rows.enumerate() {
10971:             if old == new {
10972:                 continue;
10973:             }
10974:             let mut spans: Vec<_> = open
10975:                 .iter()
10976:                 .filter(|r| (usize::from(r.1)..usize::from(r.1) + usize::from(r.3)).contains(&y))
10977:                 .map(|r| {
10978:                     let start = usize::from(r.0) * 3;
10979:                     (
10980:                         start.min(stride),
10981:                         (start + usize::from(r.2) * 3).min(stride),
10982:                     )
10983:                 })
10984:                 .collect();
10985:             spans.sort_unstable();
10986:             let mut at = 0;
10987:             for (start, end) in spans {
10988:                 if start > at && old[at..start] != new[at..start] {
10989:                     return true;
10990:                 }
10991:                 at = at.max(end);
10992:             }
10993:             if old[at..] != new[at..] {
10994:                 return true;
10995:             }
10996:         }
10997:         false
10998:     }
10999: 
```
