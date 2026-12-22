# src/authority.rs, lines 13387 to 14086, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
13387:     fn execute_grounded(
13388:         &mut self,
13389:         b: &mut Binding,
13390:         p: &Proposal,
13391:         record: &mut Value,
13392:         focus: Option<FocusProgram>,
13393:         hover: Option<RunHover<'_>>,
13394:         guard: Option<&run_grounding::VisualGuard<'_>>,
13395:     ) -> Result<()> {
13396:         if let Some(run) = hover {
13397:             run.window.check()?;
13398:             require(b.credits.contains(&p.frame), "stale_frame")?;
13399:         }
13400:         let a = &p.decision.action;
13401:         let (before, pixels, _) = self
13402:             .publication
13403:             .as_ref()
13404:             .ok_or_else(|| Fault::refuse("missing_publication"))?;
13405:         b.refresh()?;
13406:         x11::focus(&b.x, b.w.xid)?;
13407:         require(
13408:             p.target == p.frame
13409:                 && b.grant.as_ref() == Some(&(p.frame.clone(), (b.geometry, b.control)))
13410:                 && before.host == p.host
13411:                 && before.session == p.session
13412:                 && before.frame_id == p.frame
13413:                 && before.sequence == b.sequence
13414:                 && before.geometry_epoch == b.geometry
13415:                 && before.control_epoch == b.control,
13416:             "stale_target",
13417:         )?;
13418:         p.check_extent(before.width, before.height)?;
13419:         let raster = a
13420:             .raster()
13421:             .then(|| RasterProof::new(p, before, pixels))
13422:             .transpose()?;
13423:         let mut popups = b.popups.clone();
13424:         if let Some(proof) = &raster {
13425:             proof.hide(&popups);
13426:         }
13427:         let before_document = b
13428:             .owned_browser
13429:             .as_ref()
13430:             .map(|browser| {
13431:                 browser
13432:                     .publication
13433:                     .as_ref()
13434:                     .filter(|at| at.frame == before.frame_id)
13435:                     .map(|at| at.document_id.clone())
13436:                     .ok_or_else(|| Fault::refuse("stale_frame"))
13437:             })
13438:             .transpose()?;
13439:         let (source, revision) = (b.w.clone(), b.program.as_ref().map(|p| p.focus.0));
13440:         record["before"] = json!(before);
13441:         let save = focus.is_none() && a.kind == "key" && a.keysym.as_deref() == Some("ctrl+s");
13442:         require(
13443:             a.kind == "type"
13444:                 || save
13445:                 || !a
13446:                     .element_id
13447:                     .as_deref()
13448:                     .is_some_and(|id| id.starts_with("edit-"))
13449:                 || b.program_edit.is_none(),
13450:             "invalid_editable_target",
13451:         )?;
13452:         let mut editable = if (a.kind == "type"
13453:             || save
13454:                 && a.element_id
13455:                     .as_deref()
13456:                     .is_some_and(|id| id.starts_with("edit-")))
13457:             && let Some(editor) = &b.program_edit
13458:         {
13459:             if a.kind == "type" && a.text.as_ref().is_some_and(|text| text.contains('\n')) {
13460:                 let reason = "multiline_text_use_one_key_visible_per_call";
13461:                 record["error_detail"] =
13462:                     json!({"stage":"program_input","reason":reason,"path":"/action/text"});
13463:                 return Err(Fault::refuse(reason));
13464:             }
13465:             require(
13466:                 a.element_id.as_deref() == Some(&Editable::element_id(&p.frame)) && focus.is_none(),
13467:                 "invalid_editable_target",
13468:             )?;
13469:             let publication = editor
13470:                 .publication
13471:                 .as_ref()
13472:                 .filter(|view| view.frame == p.frame && view.drawable == source)
13473:                 .ok_or_else(|| Fault::refuse("ax_target_not_issued"))?;
13474:             let issued = publication
13475:                 .snapshot()?
13476:                 .editable
13477:                 .as_ref()
13478:                 .ok()
13479:                 .filter(|target| {
13480:                     if save {
13481:                         target.focused
13482:                     } else {
13483:                         target.insertable()
13484:                     }
13485:                 })
13486:                 .cloned()
13487:                 .ok_or_else(|| Fault::refuse("ax_editable_unavailable"))?;
13488:             Some(issued)
13489:         } else {
13490:             None
13491:         };
13492:         let mut click = a
13493:             .program_click_id()
13494:             .map(|id| {
13495:                 b.program_edit
13496:                     .as_ref()
13497:                     .and_then(|editor| editor.click(&p.frame, &b.w, id))
13498:                     .cloned()
13499:                     .ok_or_else(|| Fault::refuse("ax_target_not_issued"))
13500:             })
13501:             .transpose()?;
13502:         let mut gesture = if let Some(target) = &click {
13503:             let (x, y) = target.point()?;
13504:             Gesture::Click(x, y)
13505:         } else {
13506:             match a.kind.as_str() {
13507:                 "wait" | "done" => {
13508:                     if a.kind == "wait" {
13509:                         authority_sleep(Duration::from_millis(a.ms.unwrap_or(0).into()))?;
13510:                     } else {
13511:                         record["effect"] = json!({});
13512:                     }
13513:                     b.grant.take();
13514:                     return Ok(());
13515:                 }
13516:                 _ => visual_gesture(a)?,
13517:             }
13518:         };
13519:         let clipboard = matches!(gesture, Gesture::Copy | Gesture::Paste(_));
13520:         if clipboard {
13521:             x11::clipboard_vacant(&b.x)?;
13522:             require(b.program.is_some(), "clipboard_display_unproved")?;
13523:             if let Gesture::Paste(text) = &mut gesture {
13524:                 let clip = b
13525:                     .clipboard
13526:                     .as_ref()
13527:                     .filter(|clip| {
13528:                         clip.drawable == b.w.xid
13529:                             && clip.geometry == b.geometry
13530:                             && clip.generation <= b.control
13531:                     })
13532:                     .ok_or_else(|| Fault::refuse("clipboard_source_unproved"))?;
13533:                 text.clone_from(&clip.text);
13534:             }
13535:         }
13536:         if (raster.is_some() || clipboard)
13537:             && let Some(view) = b
13538:                 .program_edit
13539:                 .as_ref()
13540:                 .and_then(|edit| edit.publication.as_ref())
13541:         {
13542:             require(
13543:                 view.frame == p.frame && view.drawable == source,
13544:                 "ax_target_not_issued",
13545:             )?;
13546:             let allow_unregistered = !clipboard && click.is_none() && editable.is_none();
13547:             if let Some(snapshot) = view.raster_snapshot(b.main(), allow_unregistered)? {
13548:                 match ProgramEdit::raster_target(snapshot, &gesture)? {
13549:                     Some(ProgramTarget::Click(target)) => click = Some(target.clone()),
13550:                     Some(ProgramTarget::Editable(target)) => editable = Some(target.clone()),
13551:                     None => {}
13552:                 }
13553:             }
13554:         }
13555:         if matches!(gesture, Gesture::VisualText(_)) && b.program_edit.is_some() {
13556:             require(
13557:                 ProgramEdit::raster_text_receiver(&source, b.main(), editable.as_ref()),
13558:                 "ax_editable_unavailable",
13559:             )?;
13560:         }
13561:         let dispatch = Instant::now();
13562:         let program_target = click
13563:             .as_ref()
13564:             .map(ProgramTarget::Click)
13565:             .or_else(|| editable.as_ref().map(ProgramTarget::Editable));
13566:         let semantic_receiver = || {
13567:             let edit = b
13568:                 .program_edit
13569:                 .as_ref()
13570:                 .ok_or_else(|| Fault::refuse("clipboard_receiver_unproved"))?;
13571:             let target =
13572:                 program_target.ok_or_else(|| Fault::refuse("clipboard_receiver_unproved"))?;
13573:             let publication = edit
13574:                 .publication
13575:                 .as_ref()
13576:                 .filter(|view| view.frame == p.frame && view.drawable == b.w)
13577:                 .ok_or_else(|| Fault::refuse("ax_target_not_issued"))?;
13578:             let view = RasterTargetView::from(target, publication.snapshot()?)?;
13579:             let editable_path = match target {
13580:                 ProgramTarget::Editable(edit) => Some(edit.object()),
13581:                 ProgramTarget::Click(_) => None,
13582:             };
13583:             let access = edit
13584:                 .raster_access
13585:                 .as_ref()
13586:                 .ok_or_else(|| Fault::refuse("clipboard_receiver_unproved"))?;
13587:             access.receiver(
13588:                 &b.w,
13589:                 &x11::title(&b.x, b.w.xid)?,
13590:                 &view,
13591:                 editable_path,
13592:                 &gesture,
13593:             )
13594:         };
13595:         let semantic_edit = if raster.is_none() {
13596:             match gesture {
13597:                 Gesture::Copy | Gesture::Paste(_) => Some(semantic_receiver()?),
13598:                 Gesture::VisualText(_) if editable.is_some() => semantic_receiver().ok(),
13599:                 _ => None,
13600:             }
13601:         } else {
13602:             None
13603:         };
13604:         let gedit_insert = a.kind == "type" && ProgramEdit::expects_editor(&source, b.main());
13605:         let x = Arc::clone(&b.x);
13606:         let mut wake = RasterWake {
13607:             run_motion: false,
13608:             x: &x,
13609:             damage: None,
13610:             moved: false,
13611:         };
13612:         // Passive facts of a legacy semantic click for the private V1
13613:         // observer: the issued publication's crop of the exact control. A run
13614:         // step proves its own visible effect.
13615:         b.click_feedback = match (&click, &raster, hover, guard, program_target) {
13616:             (Some(_), None, None, None, Some(target)) => {
13617:                 program_click_feedback(b, target, before, pixels)
13618:             }
13619:             _ => None,
13620:         };
13621:         // A confirmation can replace the startup dialog with its primary. Runs prove their own steps.
13622:         let confirms = matches!(gesture, Gesture::Click(..))
13623:             || matches!(&gesture, Gesture::Chord(keys) if keys.as_slice() == [0xff0d]);
13624:         let mut startup = None;
13625:         let mut browser_press = BrowserPress::default();
13626:         let ack = timed("dispatch_input", || {
13627:             b.dispatch(
13628:                 &p.frame,
13629:                 &gesture,
13630:                 focus,
13631:                 program_target,
13632:                 raster.as_ref().map(|proof| RasterDispatch {
13633:                     proof,
13634:                     wake: &mut wake,
13635:                     hover,
13636:                     guard,
13637:                     browser_press: &mut browser_press,
13638:                     startup: (confirms && hover.is_none() && guard.is_none())
13639:                         .then_some(&mut startup),
13640:                 }),
13641:             )
13642:         });
13643:         let feedback = b.click_feedback.take();
13644:         if hover.is_some() {
13645:             record["motion"] = json!(wake.run_motion);
13646:         }
13647:         let delivery = b.activation.as_mut().and_then(|a| a.delivery.take());
13648:         let (dispatch_ns, dispatch_end_mono_ns) = delivery.as_ref().map_or_else(
13649:             || (ns(dispatch), crate::action::mono_ns()),
13650:             |d| {
13651:                 (
13652:                     d.dispatch_end.duration_since(dispatch).as_nanos() as u64,
13653:                     d.dispatch_end_mono_ns,
13654:                 )
13655:             },
13656:         );
13657:         let acknowledged = Instant::now();
13658:         record["dispatch_ns"] = json!(dispatch_ns);
13659:         record["dispatch_end_mono_ns"] = json!(dispatch_end_mono_ns);
13660:         if ack.is_ok() || b.uncertain {
13661:             record["dispatch_count"] = json!(1);
13662:         }
13663:         record["ack"] = ack?.0;
13664:         // A Program input can open or close a window. A Run proves its own steps, and a save has
13665:         // its own readback. The window set still dates from the last refresh before the input.
13666:         if focus.is_none()
13667:             && hover.is_none()
13668:             && (raster.is_some()
13669:                 || click.is_some()
13670:                 || matches!(gesture, Gesture::Chord(_)) && !save)
13671:             && let (Some(q), Some(windows)) = (&b.program, &mut b.dead.program)
13672:             && revision == Some(q.focus.0)
13673:         {
13674:             windows.input = Some(ProgramInput {
13675:                 issued: [&p.session, &p.host, &p.frame].map(String::clone),
13676:                 receiver: source.xid,
13677:                 acknowledged,
13678:                 next: windows.next,
13679:                 revision: q.focus.0,
13680:                 control: b.control,
13681:                 grabbed: false,
13682:                 held: false,
13683:                 foreign: false,
13684:             });
13685:         }
13686:         if matches!(gesture, Gesture::Copy) {
13687:             record["effect"] = json!({"kind":"private-clipboard-copy",
13688:                 "sha256":record["ack"]["clipboard_sha256"],
13689:                 "generation":record["ack"]["clipboard_generation"]});
13690:             return Ok(());
13691:         }
13692:         if click.is_some() && raster.is_none() {
13693:             if let Some(facts) = feedback
13694:                 .as_ref()
13695:                 .and_then(crate::cdp::ClickFeedback::evidence)
13696:             {
13697:                 record["feedback"] = facts;
13698:             }
13699:             return Ok(());
13700:         }
13701:         if raster.is_none()
13702:             && editable.is_some()
13703:             && !save
13704:             && let Some(edit) = b.program_edit.as_mut()
13705:         {
13706:             edit.history = None;
13707:         }
13708:         if focus.is_some() && !delivery.is_some_and(|d| d.proved) {
13709:             b.uncertain = true;
13710:             b.revoke();
13711:             return Err(Fault::refuse("delivery_uncertain"));
13712:         }
13713:         #[cfg(test)]
13714:         tests::interpose(&tests::BEFORE_SETTLE);
13715:         // The Lab lane takes the armed proof at this split point. Its window
13716:         // settles this ordinal while a later press crosses.
13717:         #[cfg(test)]
13718:         if let Some(lane) = b.dead.overlap.as_mut() {
13719:             lane.sent = Some(overlap::Sent {
13720:                 proof: raster.ok_or_else(|| Fault::refuse("unjoined_effect"))?,
13721:                 gesture,
13722:                 before: serde_json::from_value(json!(before))?,
13723:                 source,
13724:                 revision,
13725:             });
13726:             return Ok(());
13727:         }
13728:         let expected = p.expected_change(before.width, before.height);
13729:         let region = expected.unwrap_or((0, 0, before.width, before.height));
13730:         let start = Instant::now();
13731:         let legacy_cap = if b.owned_browser.is_some() { 4 } else { 2 };
13732:         let until = child_deadline(4.0, Duration::from_secs(legacy_cap));
13733:         let until = hover.map_or(until, |run| until.min(run.window.deadline()));
13734:         let mut polls = 0;
13735:         let mut insert_unproved = None;
13736:         let program_caret = b.program.is_some() && matches!(gesture, Gesture::Chord(_));
13737:         let ax_fallback = raster.as_ref().and_then(|proof| proof.ax_fallback.get());
13738:         let positioned_click = raster
13739:             .as_ref()
13740:             .is_some_and(|proof| proof.positioned_program_click.get().is_some());
13741:         let unbound_browser_pointer = before_document.is_some()
13742:             && raster
13743:                 .as_ref()
13744:                 .is_some_and(|proof| proof.unbound_pointer_path(&gesture).is_some());
13745:         let until = if let Some(run) = hover.filter(|_| unbound_browser_pointer) {
13746:             // Leave room for the final Run window check and the effect receipt.
13747:             let budget = AuthorityDeadline::admit(Kind::Ordinary).budget;
13748:             until.min(AuthorityDeadline::before_completion(
13749:                 budget,
13750:                 run.window.deadline(),
13751:             ))
13752:         } else {
13753:             until
13754:         };
13755:         // Start no Browser poll that would leave a CDP read in flight at the
13756:         // cutoff: the last one finishes inside a reserve taken from that time.
13757:         let (until, drain) = if b.owned_browser.is_some() {
13758:             let reserve = BROWSER_READ_RESERVE.min(until.saturating_duration_since(start) / 4);
13759:             (until - reserve, until)
13760:         } else {
13761:             (until, until)
13762:         };
13763:         // Whether the last poll found a modal window of this Program above the receiver.
13764:         let covered = Cell::new(false);
13765:         let mut dwell = RasterDwell::new(
13766:             if !positioned_click
13767:                 && raster.as_ref().is_some_and(|proof| {
13768:                     proof
13769:                         .receiver
13770:                         .borrow()
13771:                         .as_ref()
13772:                         .and_then(RasterReceiver::control)
13773:                         .is_some()
13774:                 })
13775:             {
13776:                 Duration::from_millis(100)
13777:             } else {
13778:                 RASTER_STABILITY
13779:             },
13780:         );
13781:         let settle_program_ax = ax_fallback.is_none() && !positioned_click;
13782:         let download_triggered = |b: &Binding| {
13783:             b.owned_browser
13784:                 .as_ref()
13785:                 .is_some_and(|browser| browser.port.download_triggered())
13786:         };
13787:         let settle = || -> Result<Option<Frame>> {
13788:             let modal = focus.is_some();
13789:             let mut active = false;
13790:             if let Some(run) = hover {
13791:                 run.window.check()?;
13792:             }
13793:             let (click_paint, scoped_paint) = if let (Some(proof), Some(control)) =
13794:                 (&raster, record["ack"]["control_epoch"].as_u64())
13795:             {
13796:                 let witness = (&source, before.geometry_epoch, control);
13797:                 let scoped = browser_press
13798:                     .scoped
13799:                     .map(|press| press.paint(b, proof.region, acknowledged..until, witness, hover))
13800:                     .transpose()?
13801:                     .flatten();
13802:                 let click = if let (None, Some(press)) = (&scoped, browser_press.point) {
13803:                     press.paint(b, proof, &gesture, acknowledged..until, witness, hover)?
13804:                 } else {
13805:                     None
13806:                 };
13807:                 (click, scoped)
13808:             } else {
13809:                 (None, None)
13810:             };
13811:             let prompt_browser_paint = click_paint.is_some() || scoped_paint.is_some();
13812:             dwell.scoped_paint = scoped_paint;
13813:             if let Some(proof) = &raster {
13814:                 b.dead.raster = Some(RasterFence {
13815:                     drawable: b.w.xid,
13816:                     region: proof.region,
13817:                     damage: if wake.damage.is_some() {
13818:                         b.x.extension_information("DAMAGE")?.map(|e| e.first_event)
13819:                     } else {
13820:                         None
13821:                     },
13822:                     dirty: false,
13823:                 });
13824:             }
13825:             loop {
13826:                 if let Some(run) = hover {
13827:                     run.window.check()?;
13828:                 }
13829:                 authority_live()?;
13830:                 if raster.is_some() && Instant::now() >= until {
13831:                     break;
13832:                 }
13833:                 polls += 1;
13834:                 if modal && !active {
13835:                     active = b.advance_activation().map_err(|error| {
13836:                         if matches!(error.code.as_str(), "deadline" | CHILD_DEADLINE) {
13837:                             error
13838:                         } else {
13839:                             Fault::refuse("unjoined_effect")
13840:                         }
13841:                     })?;
13842:                     if !active {
13843:                         require(settle_retry(until)?, "unjoined_effect")?;
13844:                         continue;
13845:                     }
13846:                 }
13847:                 // Changes replayed by the wait invalidate the old anchor, but
13848:                 // the following capture can still establish a fresh one.
13849:                 dwell.interrupted(&mut b.dead);
13850:                 let capture_started = Instant::now();
13851:                 if unbound_browser_pointer
13852:                     && !prompt_browser_paint
13853:                     && dwell.first.is_none()
13854:                     && record["effect"]["after"].is_object()
13855:                     && until.saturating_duration_since(capture_started) <= RASTER_STABILITY
13856:                 {
13857:                     // Keep the joined frame when another capture has no room to dwell.
13858:                     break;
13859:                 }
13860:                 #[cfg(not(test))]
13861:                 let capture = b.capture_frame(&p.session, &p.host, settle_program_ax);
13862:                 #[cfg(test)]
13863:                 let capture = if tests::DROP_SETTLE_FRAME.replace(false) {
13864:                     Err(Fault::refuse("window_not_viewable"))
13865:                 } else {
13866:                     b.capture_frame(&p.session, &p.host, settle_program_ax)
13867:                 };
13868:                 // A publication can fail after minting its input grant. No
13869:                 // settlement probe, successful or otherwise, may export it.
13870:                 b.grant.take();
13871:                 covered.set(matches!(&capture, Err(e) if e.code == "unjoined_effect"));
13872:                 let (meta, bytes) = match dwell.reset_on_error(capture) {
13873:                     Ok(frame) => frame,
13874:                     Err(e) if matches!(e.code.as_str(), "deadline" | CHILD_DEADLINE) => {
13875:                         return Err(e);
13876:                     }
13877:                     Err(e) => {
13878:                         b.dead.lose_raster_coverage();
13879:                         #[cfg(test)]
13880:                         if let Some(canvas) = &mut b.dead.canvas {
13881:                             canvas.invalidate("lost_capture");
13882:                         }
13883:                         if e.code == "stale_target"
13884:                             && !b.dead.main_lost
13885:                             && b.program.is_some()
13886:                             && b.dead.program.is_none()
13887:                         {
13888:                             let main = b.main();
13889:                             if let Ok(attributes) = b.x.get_window_attributes(main)
13890:                                 && matches!(x11::sibling_reply(main, attributes.reply()), Ok(None))
13891:                             {
13892:                                 b.dead.main_lost = true;
13893:                             }
13894:                         }
13895:                         let browser_transition = b.owned_browser.is_some()
13896:                             && matches!(
13897:                                 e.code.as_str(),
13898:                                 "rotated_document" | "foreign_or_failed_reply"
13899:                             );
13900:                         let pending = browser_transition
13901:                             || matches!(
13902:                                 e.code.as_str(),
13903:                                 "unjoined_effect" | "late_frame" | "window_not_viewable"
13904:                             );
13905:                         if b.program.is_some() && !pending {
13906:                             return Err(e);
13907:                         }
13908:                         let coherent = if let Some(a) = &b.activation {
13909:                             a.valid().is_ok()
13910:                                 && a.cut == FocusCut::Destination
13911:                                 && b.program.as_ref().unwrap().focus.0 == a.stamp.0 + 1
13912:                         } else {
13913:                             b.w == source
13914:                                 && b.geometry == before.geometry_epoch
13915:                                 && record["ack"]["control_epoch"].as_u64() == Some(b.control)
13916:                         };
13917:                         let custody = if let Some(q) = &b.program {
13918:                             let d = deadline_display_lock(&q.display)?;
13919:                             d.idle().is_ok()
13920:                                 && (d.revision, d.focus) == q.focus
13921:                                 && (modal || revision == Some(d.revision))
13922:                         } else {
13923:                             true
13924:                         };
13925:                         if unbound_browser_pointer
13926:                             && coherent
13927:                             && custody
13928:                             && !b.dead.main_lost
13929:                             && record["effect"]["after"].is_object()
13930:                             && matches!(e.code.as_str(), "cdp_send_failed" | "cdp_read_failed")
13931:                         {
13932:                             // A CDP capture can reach the child cutoff with delivery already joined.
13933:                             authority_live()?;
13934:                         }
13935:                         if coherent
13936:                             && custody
13937:                             && !b.dead.main_lost
13938:                             && pending
13939:                             && if raster.is_some() {
13940:                                 wake.retry(b, &mut dwell, until)?
13941:                             } else {
13942:                                 settle_retry(until)?
13943:                             }
13944:                         {
13945:                             continue;
13946:                         }
13947:                         return Err(
13948:                             if b.program.is_some() || b.dead.main_lost || !coherent || !custody {
13949:                                 Fault::refuse("unjoined_effect")
13950:                             } else {
13951:                                 e
13952:                             },
13953:                         );
13954:                     }
13955:                 };
13956:                 release(&mut b.credits, meta["frame_id"].as_str().unwrap())?;
13957:                 let f: Frame = serde_json::from_value(meta)?;
13958:                 if modal {
13959:                     return Ok(Some(f));
13960:                 }
13961:                 let same_drawable = source == b.w;
13962:                 let joined = same_drawable
13963:                     && revision == b.program.as_ref().map(|p| p.focus.0)
13964:                     && joined(before, &f, &record["ack"]);
13965:                 if let Some(proof) = &raster {
13966:                     proof.hide(&b.popups);
13967:                     require(
13968:                         joined
13969:                             && (record["ack"]["native"] == "checked_xtest"
13970:                                 || record["ack"]["native"] == "checked_cdp"
13971:                                     && matches!(gesture, Gesture::VisualText(_))
13972:                                     && b.owned_browser.is_some())
13973:                             && record["dispatch_count"] == 1,
13974:                         "unjoined_effect",
13975:                     )?;
13976:                     if dwell.interrupted(&mut b.dead) {
13977:                         if let Some(mut trial) = b.dead.raster_trial.take() {
13978:                             if RasterSource::read(b, &f).as_ref() == Some(&trial.mask.source)
13979:                                 && trial.interrupted(&f, &bytes, capture_started).is_some()
13980:                             {
13981:                                 #[cfg(test)]
13982:                                 if let Some(extra) = &mut b.dead.raster_extra {
13983:                                     extra.stable &= trial.stable;
13984:                                 }
13985:                                 b.dead.raster_trial = Some(trial);
13986:                             } else {
13987:                                 b.dead.lose_raster_coverage();
13988:                             }
13989:                         }
13990:                         continue;
13991:                     }
13992:                     let after_document = if let Some(browser) = &b.owned_browser {
13993:                         let at = browser
13994:                             .publication
13995:                             .as_ref()
13996:                             .filter(|at| at.frame == f.frame_id)
13997:                             .ok_or_else(|| Fault::refuse("unjoined_effect"))?;
13998:                         let readback = proof.browser_readback.borrow();
13999:                         if let Some(field) = readback
14000:                             .as_ref()
14001:                             .and_then(BrowserRasterReadback::text_field)
14002:                         {
14003:                             if !at.popups.is_empty() {
14004:                                 check_observed_browser_text_surface(
14005:                                     &at.popups,
14006:                                     field,
14007:                                     proof.region,
14008:                                 )?;
14009:                                 #[cfg(test)]
14010:                                 tests::interpose(&tests::BEFORE_BROWSER_POPUP_RECHECK);
14011:                                 let same_popups = x11::grabbed(&b.x, || {
14012:                                     let live = x11::browser_surface(&b.x, &b.w)?;
14013:                                     check_browser_text_surface(
14014:                                         &b.x,
14015:                                         &b.w,
14016:                                         &live,
14017:                                         field,
14018:                                         proof.region,
14019:                                     )?;
14020:                                     Ok(live == at.popups)
14021:                                 })?;
14022:                                 if !same_popups {
14023:                                     b.dead.lose_raster_coverage();
14024:                                     dwell.reset();
14025:                                     if !wake.retry(b, &mut dwell, until)? {
14026:                                         break;
14027:                                     }
14028:                                     continue;
14029:                                 }
14030:                             }
14031:                         } else {
14032:                             check_browser_raster_surface(&at.popups, &gesture, proof.region)?;
14033:                         }
14034:                         Some(at.document_id.clone())
14035:                     } else {
14036:                         None
14037:                     };
14038:                     let rgb = RasterProof::crop(&f, &bytes, proof.region)?;
14039:                     let sha256 = frame::digest(&rgb);
14040:                     let (x, y, w, h) = proof.region;
14041:                     record["effect"] = json!({"after":f,"region":{"x":x,"y":y,"w":w,"h":h},
14042:                         "before_region_sha256":proof.before_sha256,"region_changed":false});
14043:                     if let Some(reason) = ax_fallback {
14044:                         record["effect"]["ax_fallback"] = json!(reason);
14045:                     }
14046:                     if download_triggered(b) {
14047:                         authority_live()?;
14048:                         return Ok(None);
14049:                     }
14050:                     if let Some(paint) = &click_paint
14051:                         && (after_document != before_document
14052:                             || !paint.confirms(&f, &bytes, &rgb)?)
14053:                     {
14054:                         break;
14055:                     }
14056:                     if let Some(paint) = &dwell.scoped_paint
14057:                         && (after_document != before_document
14058:                             || !RasterProof::rows(&f, &bytes, paint.outer)?
14059:                                 .flatten()
14060:                                 .eq(&paint.rgb))
14061:                     {
14062:                         break;
14063:                     }
14064:                     let probe = RasterProbe {
14065:                         started: capture_started,
14066:                         sequence: f.sequence,
14067:                         frame_id: &f.frame_id,
14068:                         document: after_document.as_deref(),
14069:                         rgb: &rgb,
14070:                         sha256: &sha256,
14071:                     };
14072:                     // A caret can blink during a document-bound CDP edit or focus change.
14073:                     let browser_caret = after_document.is_some()
14074:                         && after_document == before_document
14075:                         && proof
14076:                             .browser_readback
14077:                             .borrow()
14078:                             .as_ref()
14079:                             .is_some_and(|readback| {
14080:                                 matches!(gesture, Gesture::Click(..))
14081:                                     || readback.text_field().is_some()
14082:                             });
14083:                     let mut validated = None;
14084:                     let mature = dwell.observe_joined(
14085:                         proof,
14086:                         &gesture,
```
