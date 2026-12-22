# src/x11.rs, lines 3195 to 4052, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/x11.rs

```text
3195:     impl RecordedInput {
3196:         /// As `prove`, and more. Between the inner markers the server read
3197:         /// exactly this client's press and release with their round trips,
3198:         /// it delivered both button edges there and nowhere else, no other
3199:         /// client's marker fell inside the bracket, and no motion was
3200:         /// delivered to any client or reported raw.
3201:         pub(crate) fn prove_rest(self, markers: Markers) -> Result<Proof> {
3202:             let _deadline = XDeadline::limit();
3203:             let invalid = || Fault::refuse("invalid_input_record");
3204:             require(self.record.motionless, "invalid_input_record")?;
3205:             let end = self.end.ok_or_else(invalid)?;
3206:             let (mut started, mut ended) = (false, false);
3207:             // Inner markers seen so far.
3208:             let mut inner = 0;
3209:             let mut bytes = 0;
3210:             let mut delivered = Vec::new();
3211:             for _ in 0..MAX_RECORD_REPLIES {
3212:                 let packet = self
3213:                     .record
3214:                     .observer
3215:                     .wait_for_reply_or_error(self.record.sequence)?;
3216:                 bytes += packet.len();
3217:                 require(bytes <= MAX_RECORD_BYTES, "invalid_input_record")?;
3218:                 let data = record_payload(&packet)?;
3219:                 let client = wire_u32(&packet, 12);
3220:                 match packet[1] {
3221:                     RECORD_FROM_CLIENT if client == self.host => {
3222:                         let (marks, remainder) = data.as_chunks::<8>();
3223:                         require(
3224:                             packet[8] == RECORD_SEQUENCE && packet[9] == 0 && remainder.is_empty(),
3225:                             "invalid_input_record",
3226:                         )?;
3227:                         for mark in marks {
3228:                             require(
3229:                                 mark[4] == NO_OPERATION_REQUEST && wire_u16(mark, 6) == 1,
3230:                                 "invalid_input_record",
3231:                             )?;
3232:                             let sequence = wire_u32(mark, 0);
3233:                             if sequence == self.begin {
3234:                                 require(!started, "invalid_input_record")?;
3235:                                 started = true;
3236:                             } else if sequence == end {
3237:                                 require(started && !ended && inner == 2, "invalid_input_record")?;
3238:                                 ended = true;
3239:                             } else if started && !ended {
3240:                                 // The press and release are delivered between
3241:                                 // the two inner markers, never around them.
3242:                                 let edges = if inner == 0 { 0 } else { self.expected.len() };
3243:                                 require(
3244:                                     inner < 2
3245:                                         && sequence == [markers.0, markers.1][inner]
3246:                                         && delivered.len() == edges,
3247:                                     REQUESTS,
3248:                                 )?;
3249:                                 inner += 1;
3250:                             }
3251:                         }
3252:                     }
3253:                     RECORD_FROM_SERVER if started && !ended => {
3254:                         require(
3255:                             packet[8] == RECORD_SEQUENCE && packet[9] == 0 && client != 0,
3256:                             "invalid_input_record",
3257:                         )?;
3258:                         motion_free(data, self.record.xi, self.record.delivery_headers_only)?;
3259:                         let before = delivered.len();
3260:                         self.prove_events(data, client, &mut delivered)?;
3261:                         require(delivered.len() == before || inner == 1, REQUESTS)?;
3262:                     }
3263:                     RECORD_FROM_SERVER | RECORD_FROM_CLIENT if !started || ended => (),
3264:                     RECORD_END => {
3265:                         require(
3266:                             started && ended && data.is_empty() && packet[9] == 0,
3267:                             "invalid_input_record",
3268:                         )?;
3269:                         // Between the two recorded markers the server read
3270:                         // this client's two inputs and their round trips.
3271:                         let enclosed = markers.1.wrapping_sub(markers.0).wrapping_sub(1);
3272:                         require(enclosed == ENCLOSED, REQUESTS)?;
3273:                         self.prove_raw(&delivered)?;
3274:                         return Ok(Proof {
3275:                             requests: (enclosed - 1) / 2,
3276:                             enclosed,
3277:                             delivered: delivered.len(),
3278:                         });
3279:                     }
3280:                     // Another client's recorded marker inside the bracket.
3281:                     RECORD_FROM_CLIENT => return Err(Fault::refuse("foreign_input_request")),
3282:                     _ => return Err(invalid()),
3283:                 }
3284:             }
3285:             Err(invalid())
3286:         }
3287:     }
3288: }
3289: 
3290: fn live_identity(x: &X, witness: &Witness) -> Result<()> {
3291:     require(
3292:         process_identity(witness.pid)? == (witness.start_time, witness.executable.clone()),
3293:         "stale_process",
3294:     )?;
3295:     live(x, witness, false)
3296: }
3297: 
3298: pub(crate) fn program_hit(
3299:     x: &X,
3300:     w: &Witness,
3301:     px: u16,
3302:     py: u16,
3303:     owned: impl Fn(u32) -> bool,
3304: ) -> Result<Hit> {
3305:     let hit = hit_path(x, w, px, py)?;
3306:     for &id in &hit.windows {
3307:         require(client_pid(x, id)?.is_some_and(&owned), "foreign_receiver")?;
3308:     }
3309:     Ok(hit)
3310: }
3311: 
3312: fn hit_path(x: &X, w: &Witness, px: u16, py: u16) -> Result<Hit> {
3313:     require(px < w.width && py < w.height, "outside_viewport")?;
3314:     let pos = (
3315:         i16::try_from(i32::from(w.x) + i32::from(px)).map_err(Fault::runtime)?,
3316:         i16::try_from(i32::from(w.y) + i32::from(py)).map_err(Fault::runtime)?,
3317:     );
3318:     let mut id = root(x);
3319:     let mut windows = Vec::new();
3320:     for _ in 0..32 {
3321:         if id == w.xid || !windows.is_empty() {
3322:             windows.push(id);
3323:         }
3324:         let child = x
3325:             .translate_coordinates(root(x), id, pos.0, pos.1)?
3326:             .reply()
3327:             .map_err(|e| target_error(id, e))?
3328:             .child;
3329:         if child == 0 {
3330:             require(!windows.is_empty(), "foreign_receiver")?;
3331:             return Ok(Hit {
3332:                 point: pos,
3333:                 windows,
3334:             });
3335:         }
3336:         id = child;
3337:     }
3338:     Err(Fault::refuse("foreign_receiver"))
3339: }
3340: pub(crate) fn position(x: &X, w: &Witness, px: u16, py: u16) -> Result<()> {
3341:     inject(
3342:         x,
3343:         MOTION_NOTIFY_EVENT,
3344:         0,
3345:         hit(x, w, px, py, |pid| pid == w.pid)?,
3346:     )
3347: }
3348: 
3349: #[derive(Clone, Copy, Debug, PartialEq, Eq)]
3350: pub(crate) enum HoverMotion {
3351:     X11,
3352:     Cdp,
3353: }
3354: 
3355: thread_local! {
3356:     static HOVER_RECHECK: std::cell::Cell<Option<[i64; 2]>> = const { std::cell::Cell::new(None) };
3357: }
3358: 
3359: /// Reuse the authority's original X11 binding without moving the pointer again.
3360: // Kept for the X86E-r2 Lab alignment unit after 793d113 restored the hosted-proven cdp.rs; no caller today.
3361: #[allow(dead_code)]
3362: pub(crate) fn recheck_owned_hover(
3363:     screen: [i64; 2],
3364:     motion: impl FnOnce() -> Result<HoverMotion>,
3365: ) -> Result<()> {
3366:     struct Restore(Option<[i64; 2]>);
3367:     impl Drop for Restore {
3368:         fn drop(&mut self) {
3369:             HOVER_RECHECK.set(self.0);
3370:         }
3371:     }
3372:     let _restore = Restore(HOVER_RECHECK.replace(Some(screen)));
3373:     require(motion()? == HoverMotion::X11, "stale_geometry")
3374: }
3375: 
3376: /// Move on the owned display with no button injection and prove the root landing.
3377: pub(crate) fn owned_hover_motion(
3378:     x: &X,
3379:     w: &Witness,
3380:     center: [i64; 2],
3381:     authority_live: impl FnOnce() -> Result<()>,
3382: ) -> Result<HoverMotion> {
3383:     grabbed(x, || {
3384:         require(
3385:             !browser_surface(x, w)?
3386:                 .iter()
3387:                 .any(|&rect| covers(rect, center)),
3388:             "stale_browser_target",
3389:         )?;
3390:         let [px, py] =
3391:             center.map(|coord| u16::try_from(coord).map_err(|_| Fault::refuse("stale_geometry")));
3392:         let (px, py) = (px?, py?);
3393:         let point = hit(x, w, px, py, |pid| pid == w.pid)?;
3394:         let root = root(x);
3395:         let pointer = x.query_pointer(root)?.reply()?;
3396:         require(
3397:             pointer.same_screen
3398:                 && u16::from(pointer.mask) == 0
3399:                 && x.query_keymap()?.reply()?.keys == [0; 32],
3400:             "stale_focus",
3401:         )?;
3402:         pointer_idle(x, w.xid)?;
3403:         let at_point = (pointer.root_x, pointer.root_y) == point;
3404:         if let Some(screen) = HOVER_RECHECK.get() {
3405:             require(
3406:                 at_point && [i64::from(point.0), i64::from(point.1)] == screen,
3407:                 "stale_geometry",
3408:             )?;
3409:             authority_live()?;
3410:             return Ok(HoverMotion::X11);
3411:         }
3412:         let use_cdp = at_point
3413:             || x.extension_information(xtest::X11_EXTENSION_NAME)?
3414:                 .is_none();
3415:         authority_live()?;
3416:         if use_cdp {
3417:             return Ok(HoverMotion::Cdp);
3418:         }
3419:         position(x, w, px, py)?;
3420:         let after = x.query_pointer(root)?.reply()?;
3421:         require(
3422:             after.same_screen
3423:                 && (after.root_x, after.root_y) == point
3424:                 && u16::from(after.mask) == 0,
3425:             "stale_geometry",
3426:         )?;
3427:         Ok(HoverMotion::X11)
3428:     })
3429: }
3430: 
3431: /// Move inside the witnessed window, then press and always release button 1.
3432: pub fn click(x: &X, w: &Witness, px: u16, py: u16) -> Result<()> {
3433:     click_at(x, hit(x, w, px, py, |pid| pid == w.pid)?)
3434: }
3435: pub(crate) fn click_at(x: &X, pos: (i16, i16)) -> Result<()> {
3436:     inject(x, MOTION_NOTIFY_EVENT, 0, pos)?;
3437:     button(x, 1, || Ok(()))
3438: }
3439: 
3440: fn button(x: &X, detail: u8, held: impl FnOnce() -> Result<()>) -> Result<()> {
3441:     let result = inject(x, BUTTON_PRESS_EVENT, detail, (0, 0)).and_then(|_| held());
3442:     result.and(inject(x, BUTTON_RELEASE_EVENT, detail, (0, 0)))
3443: }
3444: 
3445: /// The private X server behind a connection that may still hold a button down.
3446: pub(crate) struct ButtonServer(OwnedFd);
3447: 
3448: impl ButtonServer {
3449:     fn pin(x: &X) -> Result<Self> {
3450:         let peer = socket_peercred(&x.stream().0).map_err(Fault::runtime)?;
3451:         let pid = peer.pid.as_raw_pid() as u32;
3452:         let birth = start(pid)?;
3453:         let server = pidfd_open(peer.pid, PidfdFlags::empty()).map_err(Fault::runtime)?;
3454:         require(
3455:             peer.uid == getuid() && start(pid)? == birth,
3456:             "display_peer_mismatch",
3457:         )?;
3458:         // A reply after the pin proves that the peer kept its PID until then.
3459:         x.get_input_focus()?.reply()?;
3460:         Ok(Self(server))
3461:     }
3462: 
3463:     /// Kill the server and prove its exit. No button outlives its server.
3464:     pub(crate) fn stop(&self, until: Instant) -> Result<()> {
3465:         match pidfd_send_signal(&self.0, Signal::KILL) {
3466:             Ok(()) | Err(Errno::SRCH) => {}
3467:             Err(error) => return Err(Fault::cleanup(error)),
3468:         }
3469:         let mut exit = [PollFd::new(&self.0, PollFlags::IN)];
3470:         loop {
3471:             let left = until.saturating_duration_since(Instant::now());
3472:             match poll(&mut exit, Some(&left.try_into().map_err(Fault::cleanup)?)) {
3473:                 Ok(0) => return Err(Fault::cleanup("display exit unproved")),
3474:                 Ok(_) if exit[0].revents().contains(PollFlags::IN) => return Ok(()),
3475:                 Ok(_) => return Err(Fault::cleanup("display exit unreadable")),
3476:                 Err(Errno::INTR) => {}
3477:                 Err(error) => return Err(Fault::cleanup(error)),
3478:             }
3479:         }
3480:     }
3481: }
3482: 
3483: /// An HTML drag runs in Chrome's own X11 loop, which a server grab stops.
3484: struct BrowserDrag<'a> {
3485:     w: &'a Witness,
3486:     selection: Atom,
3487:     owner: Window,
3488: }
3489: 
3490: impl<'a> BrowserDrag<'a> {
3491:     fn watch(x: &X, w: &'a Witness) -> Result<Self> {
3492:         let selection = x.intern_atom(false, b"XdndSelection")?.reply()?.atom;
3493:         let owner = x.get_selection_owner(selection)?.reply()?.owner;
3494:         Ok(Self {
3495:             w,
3496:             selection,
3497:             owner,
3498:         })
3499:     }
3500: 
3501:     /// Rest at `end` without the grab until the page can answer the drag it
3502:     /// started, or until it has started none. Then retake the grab and recheck.
3503:     fn rest(&self, x: &X, end: (i16, i16)) -> Result<()> {
3504:         ServerGrab(Some(x)).release()?;
3505:         let rested = (|| {
3506:             let mut until = Instant::now() + DRAG_START;
3507:             let mut started = false;
3508:             while Instant::now() < until {
3509:                 crate::authority::require_child_room(DRAG_RELEASE)?;
3510:                 if !started {
3511:                     let owner = x.get_selection_owner(self.selection)?.reply()?.owner;
3512:                     started = owner != 0
3513:                         && owner != self.owner
3514:                         && client_pid(x, owner)? == Some(self.w.pid);
3515:                     if started {
3516:                         until = Instant::now() + DRAG_ACCEPT;
3517:                     }
3518:                 }
3519:                 std::thread::sleep(Duration::from_millis(5));
3520:             }
3521:             Ok(())
3522:         })();
3523:         (|| -> Result<()> {
3524:             x.grab_server()?.check()?;
3525:             Ok(())
3526:         })()
3527:         .inspect_err(|_| disconnect(x))?;
3528:         rested.and_then(|()| self.recheck(x, end))
3529:     }
3530: 
3531:     /// Any foreign window over the browser refuses the drop, even one that only
3532:     /// takes input. The browser's own drag image may cover it, but no other popup.
3533:     fn recheck(&self, x: &X, end: (i16, i16)) -> Result<()> {
3534:         live_identity(x, self.w)?;
3535:         browser_surface(x, self.w)?;
3536:         let owned = |id| require(client_pid(x, id)? == Some(self.w.pid), "foreign_receiver");
3537:         owned(focus(x, self.w.xid)?)?;
3538:         let atom = |name| Ok::<_, Fault>(x.intern_atom(false, name)?.reply()?.atom);
3539:         let kind = atom(b"_NET_WM_WINDOW_TYPE")?;
3540:         let image = atom(b"_NET_WM_WINDOW_TYPE_DND")?;
3541:         overlaps(x, self.w, true, |id, _| {
3542:             owned(id)?;
3543:             let property = x
3544:                 .get_property(false, id, kind, AtomEnum::ATOM, 0, 1)?
3545:                 .reply()?;
3546:             require(
3547:                 property.bytes_after == 0 && property.value32().is_some_and(|v| v.eq([image])),
3548:                 "unproved_browser_popup",
3549:             )?;
3550:             Ok(true)
3551:         })?;
3552:         // The drag image hides the browser from a hit test that starts at the root.
3553:         let mut id = self.w.xid;
3554:         for depth in 0.. {
3555:             require(depth < 32, "foreign_receiver")?;
3556:             id = x
3557:                 .translate_coordinates(root(x), id, end.0, end.1)?
3558:                 .reply()?
3559:                 .child;
3560:             if id == 0 {
3561:                 break;
3562:             }
3563:             owned(id)?;
3564:         }
3565:         let pointer = x.query_pointer(root(x))?.reply()?;
3566:         require(
3567:             pointer.same_screen
3568:                 && (pointer.root_x, pointer.root_y) == end
3569:                 && pointer.mask == KeyButMask::BUTTON1
3570:                 && x.query_keymap()?.reply()?.keys == [0; 32],
3571:             "input_state_changed",
3572:         )?;
3573:         crate::authority::authority_live()
3574:     }
3575: }
3576: 
3577: pub(crate) struct PointerInput {
3578:     start: (i16, i16),
3579:     path: Vec<(i16, i16)>,
3580:     clicks: Vec<u8>,
3581:     double_click: bool,
3582: }
3583: 
3584: impl PointerInput {
3585:     /// Certify every point crossed, including points between injected move events.
3586:     pub(crate) fn prepare(
3587:         x: &X,
3588:         w: &Witness,
3589:         action: PointerAction,
3590:         owned: impl Fn(u32) -> bool,
3591:     ) -> Result<Self> {
3592:         let to = action.destination();
3593:         let from = match action {
3594:             PointerAction::Drag(from, _) => from,
3595:             _ => to,
3596:         };
3597:         let start = program_hit(x, w, from.0, from.1, &owned)?.point;
3598:         let mut path = Vec::new();
3599:         let (dx, dy) = (
3600:             i32::from(to.0) - i32::from(from.0),
3601:             i32::from(to.1) - i32::from(from.1),
3602:         );
3603:         let steps = dx.abs().max(dy.abs());
3604:         for i in 1..=steps {
3605:             let px = (i32::from(from.0) + (i * dx).div_euclid(steps)) as u16;
3606:             let py = (i32::from(from.1) + (i * dy).div_euclid(steps)) as u16;
3607:             let hit = program_hit(x, w, px, py, &owned)?;
3608:             if i % 8 == 0 || i == steps {
3609:                 path.push(hit.point);
3610:             }
3611:         }
3612:         let logical = match action {
3613:             PointerAction::Scroll(_, dx, dy) => {
3614:                 let horizontal =
3615:                     std::iter::repeat_n(if dx < 0 { 6 } else { 7 }, usize::from(dx.unsigned_abs()));
3616:                 let vertical =
3617:                     std::iter::repeat_n(if dy < 0 { 4 } else { 5 }, usize::from(dy.unsigned_abs()));
3618:                 vertical.chain(horizontal).collect()
3619:             }
3620:             PointerAction::Drag(..) => vec![1],
3621:             PointerAction::DoubleClick(..) => vec![1, 1],
3622:             PointerAction::RightClick(..) => vec![3],
3623:         };
3624:         let mapping = x.get_pointer_mapping()?.reply()?.map;
3625:         let clicks = logical
3626:             .into_iter()
3627:             .map(|logical| {
3628:                 mapping
3629:                     .iter()
3630:                     .position(|&b| b == logical)
3631:                     .and_then(|i| u8::try_from(i + 1).ok())
3632:                     .ok_or_else(|| Fault::refuse("unsupported_button"))
3633:             })
3634:             .collect::<Result<_>>()?;
3635:         Ok(Self {
3636:             start,
3637:             path,
3638:             clicks,
3639:             double_click: matches!(action, PointerAction::DoubleClick(_)),
3640:         })
3641:     }
3642: 
3643:     pub(crate) fn event_count(&self) -> usize {
3644:         1 + self.path.len() + self.clicks.len() * 2
3645:     }
3646: 
3647:     /// `browser` is the owned Browser window of a drag, never another gesture,
3648:     /// with the slot that keeps its server while the button may be down.
3649:     pub(crate) fn deliver(
3650:         &self,
3651:         x: &X,
3652:         browser: Option<(&Witness, &mut Option<ButtonServer>)>,
3653:     ) -> Result<()> {
3654:         if let Some((w, held)) = browser {
3655:             // Stop X work at the work cutoff. The reserve after it belongs to `held`.
3656:             let previous = END.get();
3657:             END.set(previous.map(crate::authority::before_work_end));
3658:             let result = self.drag_browser(x, w, held);
3659:             if held.is_some() {
3660:                 disconnect(x);
3661:             }
3662:             END.set(previous);
3663:             return result;
3664:         }
3665:         inject(x, MOTION_NOTIFY_EVENT, 0, self.start)?;
3666:         let start = Instant::now();
3667:         for (index, &detail) in self.clicks.iter().enumerate() {
3668:             if self.double_click && index == 1 {
3669:                 // Give the server distinct event times for the two genuine clicks.
3670:                 std::thread::sleep(Duration::from_millis(25));
3671:             }
3672:             button(x, detail, || {
3673:                 for &point in &self.path {
3674:                     #[cfg(test)]
3675:                     require(!tests::FAIL_DRAG_MOVE.replace(false), "delivery_uncertain")?;
3676:                     inject(x, MOTION_NOTIFY_EVENT, 0, point)?;
3677:                 }
3678:                 Ok(())
3679:             })?;
3680:         }
3681:         require(
3682:             !self.double_click || start.elapsed() < Duration::from_millis(200),
3683:             "double_click_interval_unproved",
3684:         )?;
3685:         require(
3686:             u16::from(x.query_pointer(root(x))?.reply()?.mask) == 0,
3687:             "pointer_release_unproved",
3688:         )
3689:     }
3690: 
3691:     /// `held` is set before the press and cleared only by a proved release.
3692:     fn drag_browser(&self, x: &X, w: &Witness, held: &mut Option<ButtonServer>) -> Result<()> {
3693:         let [button] = self.clicks[..] else {
3694:             return Err(Fault::refuse("unsupported_button"));
3695:         };
3696:         inject(x, MOTION_NOTIFY_EVENT, 0, self.start)?;
3697:         let drag = BrowserDrag::watch(x, w)?;
3698:         *held = Some(ButtonServer::pin(x)?);
3699:         let end = *self.path.last().unwrap_or(&self.start);
3700:         let dragged = inject(x, BUTTON_PRESS_EVENT, button, (0, 0))
3701:             .and_then(|()| {
3702:                 self.path
3703:                     .iter()
3704:                     .try_for_each(|&point| inject(x, MOTION_NOTIFY_EVENT, 0, point))
3705:             })
3706:             .and_then(|()| drag.rest(x, end));
3707:         if dragged.is_err() {
3708:             // Release over the source, not over an unproved receiver.
3709:             inject(x, MOTION_NOTIFY_EVENT, 0, self.start)?;
3710:         }
3711:         inject(x, BUTTON_RELEASE_EVENT, button, (0, 0))?;
3712:         require(
3713:             u16::from(x.query_pointer(root(x))?.reply()?.mask) == 0,
3714:             "pointer_release_unproved",
3715:         )?;
3716:         *held = None;
3717:         dragged
3718:     }
3719: }
3720: 
3721: pub fn deliver(x: &X, strokes: &[Stroke]) -> Result<()> {
3722:     let send = |kind, key| -> Result<()> {
3723:         xtest::fake_input(x, kind, key, 0, root(x), 0, 0, 0)?.check()?;
3724:         Ok(())
3725:     };
3726:     for stroke in strokes {
3727:         let mut held = Vec::new();
3728:         let result = (|| {
3729:             for &key in &stroke.codes {
3730:                 held.push(key);
3731:                 send(KEY_PRESS_EVENT, key)?;
3732:             }
3733:             Ok(())
3734:         })();
3735:         let mut released = Ok(());
3736:         for key in held.into_iter().rev() {
3737:             if let Err(e) = send(KEY_RELEASE_EVENT, key) {
3738:                 released = Err(e);
3739:             }
3740:         }
3741:         result.and(released)?;
3742:     }
3743:     Ok(())
3744: }
3745: 
3746: pub(crate) fn clipboard_vacant(x: &X) -> Result<()> {
3747:     let clipboard = x.intern_atom(false, b"CLIPBOARD")?.reply()?.atom;
3748:     require(
3749:         x.get_selection_owner(clipboard)?.reply()?.owner == 0,
3750:         "foreign_clipboard_owner",
3751:     )
3752: }
3753: 
3754: /// A separate authenticated connection owns the selection only for this transfer.
3755: pub(crate) struct Selection {
3756:     x: X,
3757:     window: Window,
3758:     clipboard: Atom,
3759:     targets: Atom,
3760:     utf8: Atom,
3761:     plain: Atom,
3762: }
3763: 
3764: impl Selection {
3765:     pub(crate) fn offer(x: X) -> Result<Self> {
3766:         let atom = |name| Ok::<_, Fault>(x.intern_atom(false, name)?.reply()?.atom);
3767:         let (clipboard, targets, utf8, plain) = (
3768:             atom(b"CLIPBOARD")?,
3769:             atom(b"TARGETS")?,
3770:             atom(b"UTF8_STRING")?,
3771:             atom(b"text/plain;charset=utf-8")?,
3772:         );
3773:         let window = x.generate_id().map_err(Fault::runtime)?;
3774:         grabbed(&x, || {
3775:             clipboard_vacant(&x)?;
3776:             x.create_window(
3777:                 0,
3778:                 window,
3779:                 root(&x),
3780:                 0,
3781:                 0,
3782:                 1,
3783:                 1,
3784:                 0,
3785:                 WindowClass::INPUT_ONLY,
3786:                 0,
3787:                 &CreateWindowAux::new(),
3788:             )?
3789:             .check()?;
3790:             x.set_selection_owner(window, clipboard, 0u32)?.check()?;
3791:             require(
3792:                 x.get_selection_owner(clipboard)?.reply()?.owner == window,
3793:                 "clipboard_owner_changed",
3794:             )
3795:         })?;
3796:         Ok(Self {
3797:             x,
3798:             window,
3799:             clipboard,
3800:             targets,
3801:             utf8,
3802:             plain,
3803:         })
3804:     }
3805: 
3806:     pub(crate) fn check(&self, x: &X) -> Result<()> {
3807:         require(
3808:             x.get_selection_owner(self.clipboard)?.reply()?.owner == self.window,
3809:             "clipboard_owner_changed",
3810:         )
3811:     }
3812: 
3813:     pub(crate) fn transfer(&self, w: &Witness, text: &str) -> Result<()> {
3814:         let until = Instant::now() + Duration::from_millis(650);
3815:         loop {
3816:             match self.x.poll_for_event()? {
3817:                 Some(Event::SelectionClear(_)) => {
3818:                     return Err(Fault::refuse("clipboard_owner_changed"));
3819:                 }
3820:                 Some(Event::SelectionRequest(request)) if request.response_type & 0x80 == 0 => {
3821:                     if let Some(property) = grabbed(&self.x, || self.answer(w, text, request))? {
3822:                         return self.consumed(request.requestor, property, until);
3823:                     }
3824:                 }
3825:                 _ => require(
3826:                     crate::authority::retry_poll(until),
3827:                     "clipboard_transfer_unproved",
3828:                 )?,
3829:             }
3830:             require(Instant::now() < until, "clipboard_transfer_unproved")?;
3831:         }
3832:     }
3833: 
3834:     fn answer(
3835:         &self,
3836:         w: &Witness,
3837:         text: &str,
3838:         request: SelectionRequestEvent,
3839:     ) -> Result<Option<Atom>> {
3840:         let x = &self.x;
3841:         self.check(x)?;
3842:         require(
3843:             request.owner == self.window && request.selection == self.clipboard,
3844:             "clipboard_owner_changed",
3845:         )?;
3846:         let allowed = client_pid(x, request.requestor)? == Some(w.pid)
3847:             && process_identity(w.pid)? == (w.start_time, w.executable.clone())
3848:             && focus(x, w.xid).is_ok();
3849:         let property = if request.property == 0 {
3850:             request.target
3851:         } else {
3852:             request.property
3853:         };
3854:         let mut reply = SelectionNotifyEvent {
3855:             response_type: SELECTION_NOTIFY_EVENT,
3856:             sequence: 0,
3857:             time: request.time,
3858:             requestor: request.requestor,
3859:             selection: request.selection,
3860:             target: request.target,
3861:             property: 0,
3862:         };
3863:         let mut transferred = false;
3864:         if allowed && request.target == self.targets {
3865:             x.change_property32(
3866:                 PropMode::REPLACE,
3867:                 request.requestor,
3868:                 property,
3869:                 AtomEnum::ATOM,
3870:                 &[self.targets, self.utf8, self.plain],
3871:             )?
3872:             .check()?;
3873:             reply.property = property;
3874:         } else if allowed && (request.target == self.utf8 || request.target == self.plain) {
3875:             x.change_property8(
3876:                 PropMode::REPLACE,
3877:                 request.requestor,
3878:                 property,
3879:                 request.target,
3880:                 text.as_bytes(),
3881:             )?
3882:             .check()?;
3883:             reply.property = property;
3884:             transferred = true;
3885:         }
3886:         x.send_event(false, request.requestor, EventMask::NO_EVENT, reply)?
3887:             .check()?;
3888:         Ok(transferred.then_some(property))
3889:     }
3890: 
3891:     fn consumed(&self, requestor: Window, property: Atom, until: Instant) -> Result<()> {
3892:         let x = &self.x;
3893:         loop {
3894:             self.check(x)?;
3895:             if x.get_property(false, requestor, property, AtomEnum::ANY, 0, 0)?
3896:                 .reply()?
3897:                 .type_
3898:                 == 0
3899:             {
3900:                 return Ok(());
3901:             }
3902:             if !crate::authority::retry_poll(until) {
3903:                 x.delete_property(requestor, property)?.check()?;
3904:                 return Err(Fault::refuse("clipboard_transfer_unproved"));
3905:             }
3906:         }
3907:     }
3908: 
3909:     pub(crate) fn clear(self) -> Result<()> {
3910:         grabbed(&self.x, || {
3911:             let still_owned = self.check(&self.x);
3912:             self.x.destroy_window(self.window)?.check()?;
3913:             still_owned?;
3914:             clipboard_vacant(&self.x)
3915:         })
3916:     }
3917: }
3918: 
3919: const RECORD_SEQUENCE: u8 = 4;
3920: const RECORD_FROM_SERVER: u8 = 0;
3921: const RECORD_FROM_CLIENT: u8 = 1;
3922: const RECORD_START: u8 = 4;
3923: const RECORD_END: u8 = 5;
3924: const MAX_RECORD_BYTES: usize = 64 * 1024;
3925: const MAX_RECORD_REPLIES: usize = 256;
3926: const MAX_RAW_NOTIFICATIONS: usize = 8;
3927: // The observer also needs one poll to prove that no unmatched raw event remains.
3928: const MAX_RECORDED_INPUT_EVENTS: usize = MAX_RECORD_REPLIES - MAX_RAW_NOTIFICATIONS - 1;
3929: const XVFB_HEADER_ONLY_RELEASE: u32 = 12_101_011;
3930: 
3931: struct XDeadline(Option<Instant>);
3932: impl XDeadline {
3933:     fn limit() -> Self {
3934:         Self::cap(Instant::now() + Duration::from_secs(1))
3935:     }
3936: 
3937:     fn cap(until: Instant) -> Self {
3938:         Self(END.with(|end| end.replace(Some(end.get().map_or(until, |limit| limit.min(until))))))
3939:     }
3940: }
3941: impl Drop for XDeadline {
3942:     fn drop(&mut self) {
3943:         END.set(self.0);
3944:     }
3945: }
3946: 
3947: fn extension_request<const N: usize>(opcode: u8, minor: u8) -> [u8; N] {
3948:     let mut request = [0; N];
3949:     request[..2].copy_from_slice(&[opcode, minor]);
3950:     request[2..4].copy_from_slice(&((N / 4) as u16).to_ne_bytes());
3951:     request
3952: }
3953: 
3954: fn ext_words<const N: usize>(opcode: u8, minor: u8, words: &[u32]) -> [u8; N] {
3955:     let mut request = extension_request::<N>(opcode, minor);
3956:     let (body, _) = request[4..].as_chunks_mut::<4>();
3957:     for (slot, word) in body[..words.len()].iter_mut().zip(words) {
3958:         *slot = word.to_ne_bytes();
3959:     }
3960:     request
3961: }
3962: 
3963: fn ext_void<'a>(
3964:     x: &'a X,
3965:     request: &[u8],
3966: ) -> std::result::Result<VoidCookie<'a, X>, ConnectionError> {
3967:     x.send_request_without_reply(&[io::IoSlice::new(request)], vec![])
3968: }
3969: 
3970: fn ext_reply<'a>(
3971:     x: &'a X,
3972:     request: &[u8],
3973: ) -> std::result::Result<Cookie<'a, X, u8>, ConnectionError> {
3974:     x.send_request_with_reply(&[io::IoSlice::new(request)], vec![])
3975: }
3976: 
3977: fn wire_u16(bytes: &[u8], offset: usize) -> u16 {
3978:     u16::from_ne_bytes(bytes[offset..offset + 2].try_into().unwrap())
3979: }
3980: fn wire_u32(bytes: &[u8], offset: usize) -> u32 {
3981:     u32::from_ne_bytes(bytes[offset..offset + 4].try_into().unwrap())
3982: }
3983: 
3984: fn record_payload(packet: &[u8]) -> Result<&[u8]> {
3985:     require(
3986:         (32..=MAX_RECORD_BYTES).contains(&packet.len())
3987:             && packet[0] == 1
3988:             && packet.len() == 32 + 4 * wire_u32(packet, 4) as usize,
3989:         "invalid_input_record",
3990:     )?;
3991:     Ok(&packet[32..])
3992: }
3993: 
3994: fn check_record_start(start: &[u8]) -> Result<()> {
3995:     require(
3996:         record_payload(start)?.is_empty() && start[1] == RECORD_START && start[9] == 0,
3997:         "record_unavailable",
3998:     )
3999: }
4000: 
4001: fn record_opcode(observer: &X) -> Result<u8> {
4002:     let opcode = observer
4003:         .extension_information("RECORD")?
4004:         .ok_or_else(|| Fault::refuse("record_unavailable"))?
4005:         .major_opcode;
4006:     let mut query = extension_request::<8>(opcode, 0);
4007:     query[4..6].copy_from_slice(&1u16.to_ne_bytes());
4008:     query[6..8].copy_from_slice(&13u16.to_ne_bytes());
4009:     let version = ext_reply(observer, &query)?.raw_reply()?;
4010:     require(
4011:         record_payload(&version)?.is_empty()
4012:             && wire_u16(&version, 8) == 1
4013:             && wire_u16(&version, 10) >= 13,
4014:         "record_unavailable",
4015:     )?;
4016:     Ok(opcode)
4017: }
4018: 
4019: /// EWMH PING liveness for a witnessed window on the owned display. The
4020: /// observer factory opens disposable authenticated connections to the same X
4021: /// server using the active X deadline. Reuse this hook for a receiver's lifetime
4022: /// so consecutive requests cannot reuse a server timestamp.
4023: pub struct WmPing<'a, F> {
4024:     x: &'a X,
4025:     witness: &'a Witness,
4026:     connect: F,
4027:     last_stamp: Option<u32>,
4028: }
4029: 
4030: impl<'a, F> WmPing<'a, F> {
4031:     pub fn new(x: &'a X, witness: &'a Witness, connect: F) -> Self {
4032:         Self {
4033:             x,
4034:             witness,
4035:             connect,
4036:             last_stamp: None,
4037:         }
4038:     }
4039: }
4040: 
4041: impl<F: FnMut() -> Result<X>> AppLiveness for WmPing<'_, F> {
4042:     fn round_trip(&mut self, last_press: Instant, window: &StepWindow<'_>) -> Result<()> {
4043:         window.check()?;
4044:         require(last_press <= Instant::now(), "ping_unproved")?;
4045:         let _deadline = XDeadline::cap(window.deadline());
4046:         let result = self.ping(window);
4047:         window.check()?;
4048:         result
4049:     }
4050: }
4051: 
4052: impl<F: FnMut() -> Result<X>> WmPing<'_, F> {
```
