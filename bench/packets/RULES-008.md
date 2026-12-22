# src/authority.rs, lines 5307 to 6006, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
5307:                 &self.x,
5308:                 main,
5309:                 (geometry, control, dead),
5310:                 self.activation.as_mut(),
5311:             )?;
5312:             if let Some(a) = &mut self.activation {
5313:                 a.valid()?;
5314:                 require(
5315:                     focus.focus == target && focus.revert_to == a.revert,
5316:                     "stale_focus",
5317:                 )?;
5318:                 a.probing = true;
5319:                 let idle = x11::input_idle(&self.x, target);
5320:                 let events = drain_events(&self.x, main, (geometry, control, dead), Some(a));
5321:                 a.probing = false;
5322:                 idle.and(events)?;
5323:                 a.valid()?;
5324:             }
5325:             require(*geometry == issued.0, "stale_geometry")?;
5326:             require(*control == issued.1, "stale_focus")?;
5327:             if let Some(run) = run_hover {
5328:                 run.window.check()?;
5329:                 require(
5330:                     self.credits.contains(frame)
5331:                         && self
5332:                             .grant
5333:                             .as_ref()
5334:                             .is_some_and(|(id, at)| id == frame && *at == issued),
5335:                     "stale_frame",
5336:                 )?;
5337:             }
5338:             if let Some(selection) = &selection {
5339:                 selection.check(&self.x)?;
5340:                 require(
5341:                     x11::client_pid(&self.x, focus.focus)? == Some(self.w.pid),
5342:                     "foreign_receiver",
5343:                 )?;
5344:             }
5345:             if copied.is_some() {
5346:                 require(
5347:                     x11::focus(&self.x, target)? == focus.focus
5348:                         && x11::client_pid(&self.x, focus.focus)? == Some(self.w.pid),
5349:                     "foreign_receiver",
5350:                 )?;
5351:                 x11::clipboard_vacant(&self.x)?;
5352:             }
5353:             authority_live()?;
5354:             // Validate before hover motion and resolve again under the second grab.
5355:             let positioned_button = if staged_right {
5356:                 let mapping = self.x.get_pointer_mapping()?.reply()?.map;
5357:                 let button = mapping
5358:                     .iter()
5359:                     .position(|&logical| logical == 3)
5360:                     .and_then(|i| u8::try_from(i + 1).ok())
5361:                     .ok_or_else(|| Fault::refuse("unsupported_button"))?;
5362:                 Some(button)
5363:             } else {
5364:                 staged.as_ref().map(|_| 1)
5365:             };
5366:             if run_hover.is_some()
5367:                 && let Some(condition) = &dead.run_region
5368:             {
5369:                 condition.check(&self.x, &self.w)?;
5370:             }
5371:             #[cfg(test)]
5372:             if dead.h2.is_some() && staged.is_none() {
5373:                 // Only a staged left click can stop at its motion or adopt one.
5374:                 require(
5375:                     stage_click && !staged_right && run_hover.is_some(),
5376:                     "unsupported_action",
5377:                 )?;
5378:             }
5379:             #[cfg(test)]
5380:             let mut rest_delivery = None;
5381:             #[cfg(test)]
5382:             if h0 && staged.is_none() {
5383:                 let proof = raster.expect("staged raster proof");
5384:                 let pixels = rest_pixels.take().expect("pre-button region");
5385:                 let why = dead.rest.as_ref().and_then(|rest| rest.audit.invalid);
5386:                 // The bracket opens first: the server records everything
5387:                 // from here to the release. Then the tracker's own round
5388:                 // trips, every event their replies buffered, and the seal.
5389:                 let opened = (|| {
5390:                     require(dead.rest.is_some(), "rest_unarmed")?;
5391:                     let record = rest_recording
5392:                         .take()
5393:                         .ok_or_else(|| Fault::refuse("record_unavailable"))??;
5394:                     let delivery =
5395:                         record.begin(&self.x, &self.w, owned_hit.as_ref(), &strokes, owned)?;
5396:                     require(pixels == proof.before_rgb, "rest_pixels")?;
5397:                     dead.rest.as_mut().expect("armed rest").check(
5398:                         &self.x,
5399:                         &self.w,
5400:                         owned_hit.as_ref(),
5401:                         click_point.ok_or_else(|| Fault::refuse("rest_binding"))?,
5402:                         proof.region,
5403:                         *geometry,
5404:                     )?;
5405:                     Ok(delivery)
5406:                 })();
5407:                 let sealed = match opened {
5408:                     Ok(delivery) => {
5409:                         drain(&self.x, main, geometry, control, dead)?;
5410:                         require(*geometry == issued.0, "stale_geometry")?;
5411:                         require(*control == issued.1, "stale_focus")?;
5412:                         let rest = dead.rest.as_mut().expect("armed rest");
5413:                         rest.seal(&pixels)
5414:                             .map(|certificate| (delivery, certificate))
5415:                     }
5416:                     Err(error) => Err(error),
5417:                 };
5418:                 match sealed {
5419:                     Ok((delivery, certificate)) => {
5420:                         // The whole pre-button R of this grab is the observed
5421:                         // frame and the tracker's baseline at once.
5422:                         proof.pre_input_rgb.replace(Some(pixels));
5423:                         proof.positioned_program_click.set(program_click);
5424:                         // No motion armed the settle wake. Arm it under this
5425:                         // grab, before the press, as a staged click does: the
5426:                         // F-to-G dwell and the last G readback keep their
5427:                         // DAMAGE fence and wake on this reader.
5428:                         if let Some(hit) = owned_hit.as_ref() {
5429:                             wake.as_deref_mut().expect("staged raster wake").arm(hit);
5430:                         }
5431:                         rest_delivery = Some(delivery);
5432:                         rested = Some(certificate);
5433:                     }
5434:                     Err(error) => {
5435:                         // Withheld. The tracker ends here and the click takes
5436:                         // the ordinary full staged hover below, if admissible.
5437:                         let why = dead
5438:                             .rest
5439:                             .as_ref()
5440:                             .and_then(|rest| rest.audit.invalid)
5441:                             .or(why);
5442:                         let audit = dead.rest.take().map(|mut rest| rest.retire(&self.x));
5443:                         if let Some(lane) = dead.h0.as_mut() {
5444:                             lane.record(json!({"credited":false,"withheld":error.code,
5445:                                 "why":why,"audit":audit}));
5446:                         }
5447:                     }
5448:                 }
5449:             }
5450:             #[cfg(test)]
5451:             let positioned_button = if rested.is_some() {
5452:                 Some(1)
5453:             } else {
5454:                 positioned_button
5455:             };
5456:             #[cfg(test)]
5457:             let stage_click = stage_click && rested.is_none();
5458:             if stage_click && staged.is_none() {
5459:                 let proof = raster.expect("staged raster proof");
5460:                 let (left, top, width, height) = proof.region;
5461:                 let pixel = click_point.filter(|&(px, py)| {
5462:                     px.checked_sub(left).is_some_and(|x| x < width)
5463:                         && py.checked_sub(top).is_some_and(|y| y < height)
5464:                 });
5465:                 #[cfg(test)]
5466:                 if let Some(h2::Slot::Resume(held)) = dead.h2.as_mut() {
5467:                     // H2: adopt the one recorded move instead of moving. It
5468:                     // stays bound to its receiver, point, geometry, region,
5469:                     // grant generation and motion stamp, and is spent here
5470:                     // whatever this guard finds.
5471:                     let used = std::mem::replace(&mut held.used, true);
5472:                     require(!used, "already_dispatched")?;
5473:                     let run = run_hover.ok_or_else(|| Fault::refuse("stale_probe"))?;
5474:                     run.window.check()?;
5475:                     require(
5476:                         run.motion == held.motion && issued == held.issued,
5477:                         "stale_frame",
5478:                     )?;
5479:                     require(proof.region == held.region, "stale_target")?;
5480:                     let pointer = self.x.query_pointer(x11::root(&self.x))?.reply()?;
5481:                     require(
5482:                         hit == Some(held.point) && (pointer.root_x, pointer.root_y) == held.point,
5483:                         "input_state_changed",
5484:                     )?;
5485:                     require(owned_hit == held.receiver, "stale_hover_receiver")?;
5486:                     let geometry = owned_hit
5487:                         .as_ref()
5488:                         .map(|hit| hit.geometry(&self.x))
5489:                         .transpose()?;
5490:                     require(geometry == held.geometry, "stale_geometry")?;
5491:                     if pixel.is_some()
5492:                         && let Some(hit) = owned_hit.as_ref()
5493:                     {
5494:                         wake.as_deref_mut().expect("staged raster wake").arm(hit);
5495:                     }
5496:                     // The hover window still starts at the real motion.
5497:                     return Ok((
5498:                         None,
5499:                         Some(StagedRasterClick {
5500:                             point: held.point,
5501:                             receiver: owned_hit,
5502:                             geometry,
5503:                             probe: None,
5504:                             until: Some(held.at + RASTER_STABILITY),
5505:                             pending: Vec::new(),
5506:                             early: false,
5507:                         }),
5508:                     ));
5509:                 }
5510:                 let probe = if let (Some(run), Some(pixel)) =
5511:                     (run_hover, pixel.filter(|_| unbound_raster_click))
5512:                 {
5513:                     x11::HoverQualification::arm(
5514:                         &self.x,
5515:                         &self.w,
5516:                         pixel,
5517:                         owned,
5518:                         hover_events
5519:                             .take()
5520:                             .ok_or_else(|| Fault::refuse("already_dispatched"))?,
5521:                         run.window,
5522:                     )?
5523:                 } else {
5524:                     None
5525:                 };
5526:                 let wake = wake.as_deref_mut().expect("staged raster wake");
5527:                 if probe.is_none()
5528:                     && pixel.is_some()
5529:                     && let Some(hit) = owned_hit.as_ref()
5530:                 {
5531:                     wake.arm(hit);
5532:                 }
5533:                 #[cfg(test)]
5534:                 let probe = if let Some(canvas) = &mut dead.canvas {
5535:                     let mut probe = probe.ok_or_else(|| Fault::refuse("canvas_coverage"))?;
5536:                     canvas.bind(
5537:                         &mut probe,
5538:                         run_hover
5539:                             .ok_or_else(|| Fault::refuse("stale_probe"))?
5540:                             .motion,
5541:                         *geometry,
5542:                     )?;
5543:                     Some(probe)
5544:                 } else {
5545:                     probe
5546:                 };
5547:                 let stage = timed_proposal_hover(measure_hover, || {
5548:                     StagedRasterClick::start(
5549:                         wake,
5550:                         hit.expect("witnessed raster click"),
5551:                         owned_hit,
5552:                         probe,
5553:                         run_hover,
5554:                         &moved,
5555:                     )
5556:                 })?;
5557:                 #[cfg(test)]
5558:                 if let (Some(canvas), Some(probe)) = (&mut dead.canvas, &stage.probe) {
5559:                     canvas.actual(probe);
5560:                 }
5561:                 #[cfg(test)]
5562:                 if matches!(dead.h2, Some(h2::Slot::Stage)) {
5563:                     // H2: stop at the checked motion. Hand back what the
5564:                     // hover witness had read and record the single-use move
5565:                     // with the pre-hover R this grab just compared.
5566:                     let mut stage = stage;
5567:                     let run = run_hover.ok_or_else(|| Fault::refuse("stale_probe"))?;
5568:                     let mut events = std::mem::take(&mut stage.pending);
5569:                     if let Some(mut probe) = stage.probe.take() {
5570:                         events.append(&mut probe.take_pending());
5571:                     }
5572:                     drain_pending(
5573:                         &self.x,
5574:                         main,
5575:                         (&mut *geometry, &mut *control, &mut *dead),
5576:                         events,
5577:                         |_| true,
5578:                     )?;
5579:                     dead.h2 = Some(h2::Slot::Staged(Box::new(h2::Move {
5580:                         point: stage.point,
5581:                         receiver: stage.receiver.take(),
5582:                         geometry: stage.geometry.take(),
5583:                         issued,
5584:                         region: proof.region,
5585:                         baseline: proof.before_rgb.clone(),
5586:                         motion: run.motion,
5587:                         at: Instant::now(),
5588:                         at_ns: crate::action::mono_ns(),
5589:                         used: false,
5590:                     })));
5591:                     return Err(Fault::refuse(h2::STAGED));
5592:                 }
5593:                 return Ok((None, Some(stage)));
5594:             }
5595:             let delivery = recording
5596:                 .take()
5597:                 .map(|record| record?.begin(&self.x, &self.w, owned_hit.as_ref(), &strokes, owned))
5598:                 .transpose()?;
5599:             #[cfg(test)]
5600:             let delivery = rest_delivery.or(delivery);
5601:             if let Some(press) = &mut press {
5602:                 require(self.credits.contains(frame), "stale_frame")?;
5603:                 press.check(&self.x, &self.w)?;
5604:             }
5605:             authority_live()?;
5606:             if let Some(run) = run_hover {
5607:                 run.window.check()?;
5608:             }
5609:             #[cfg(test)]
5610:             if let Some(canvas) = &mut dead.canvas {
5611:                 let stage = staged
5612:                     .as_ref()
5613:                     .ok_or_else(|| Fault::refuse("stale_probe"))?;
5614:                 require(positioned_button == Some(1), "unsupported_button")?;
5615:                 canvas.press(stage.early)?;
5616:             }
5617:             #[cfg(test)]
5618:             if h0
5619:                 && staged.is_some()
5620:                 && dead.rest.is_none()
5621:                 && positioned_button == Some(1)
5622:                 && let (Some(hit), Some(pixel), Some(proof)) =
5623:                     (owned_hit.as_ref(), click_point, raster)
5624:             {
5625:                 // Arm under the grab of this staged press, before the press
5626:                 // and before any baseline: the guard above has just validated
5627:                 // the pointer on this hit.
5628:                 let armed =
5629:                     x11::rest::Rest::arm(&self.x, &self.w, hit, pixel, proof.region, *geometry);
5630:                 let entry = match armed {
5631:                     Ok(mut rest) => {
5632:                         rest.pressed(1);
5633:                         let generation = rest.audit.generation;
5634:                         dead.rest = Some(Box::new(rest));
5635:                         json!({"armed":true,"generation":generation})
5636:                     }
5637:                     Err(error) => json!({"armed":false,"reason":error.code}),
5638:                 };
5639:                 if let Some(lane) = dead.h0.as_mut() {
5640:                     lane.record(entry);
5641:                 }
5642:             }
5643:             if guard.is_some() {
5644:                 // The private writer owns this credit. Leave room for proof
5645:                 // probes even when another caller still owns a frame.
5646:                 release(&mut self.credits, frame)?;
5647:             }
5648:             if browser_insert.is_some() {
5649:                 self.grant.take();
5650:                 return Ok((None, None));
5651:             }
5652:             if let Some(feedback) = self.click_feedback.as_mut() {
5653:                 // The passive crop of a legacy semantic click, under the grab
5654:                 // of its motion and press.
5655:                 feedback.guarded(&self.x, &self.w, true);
5656:             }
5657:             if let (Some(join), Some(windows), Some(owners)) =
5658:                 (startup.as_deref_mut(), &dead.program, &owners)
5659:             {
5660:                 // The offer and the hover can both predate a change of the dialog's role.
5661:                 let confirmed = matches!(g, Gesture::Chord(_));
5662:                 *join = Binding::startup_join(&self.x, windows, &self.w, owners, confirmed)?;
5663:             }
5664:             crate::ipc::proposal_input(|| {
5665:                 self.grant.take();
5666:                 attempted = true;
5667:                 #[cfg(test)]
5668:                 if rested.is_some() {
5669:                     // H0: the pointer already rests on the hit. One checked
5670:                     // press, one checked release and no motion.
5671:                     dead.rest.as_mut().expect("armed rest").pressed(1);
5672:                     pointer_events = Some(2);
5673:                     let point = hit.expect("witnessed raster click");
5674:                     rest_markers = Some(x11::rest::press_release(&self.x, 1, point)?);
5675:                     return Ok(());
5676:                 }
5677:                 if let Some(pointer) = pointer_input {
5678:                     // The staged approach is hover qualification. Count the committed gesture.
5679:                     pointer_events = Some(pointer.event_count());
5680:                     pointer.deliver(&self.x, browser_drag.then_some((&self.w, &mut held)))?;
5681:                 } else if let Some(button) = positioned_button {
5682:                     let press = x11::inject(&self.x, BUTTON_PRESS_EVENT, button, (0, 0));
5683:                     press.and(x11::inject(&self.x, BUTTON_RELEASE_EVENT, button, (0, 0)))?;
5684:                     if staged_right {
5685:                         let pointer = self.x.query_pointer(x11::root(&self.x))?.reply()?;
5686:                         require(u16::from(pointer.mask) == 0, "pointer_release_unproved")?;
5687:                         pointer_events = Some(3);
5688:                     }
5689:                 } else if let Some(pos) = hit {
5690:                     x11::click_at(&self.x, pos)?;
5691:                 } else {
5692:                     x11::deliver(&self.x, &strokes)?;
5693:                 }
5694:                 Ok(())
5695:             })?;
5696:             #[cfg(test)]
5697:             {
5698:                 tests::interpose(&tests::BEFORE_XTEST_ACK);
5699:                 require(!tests::FAIL_XTEST_ACK.replace(false), "delivery_uncertain")?;
5700:             }
5701:             #[cfg(test)]
5702:             let delivery = if rested.is_some() {
5703:                 // A bracket that cannot close leaves this press unproved.
5704:                 let delivery = delivery.ok_or_else(|| Fault::refuse("invalid_input_record"))?;
5705:                 Some(delivery.end(&self.x)?)
5706:             } else {
5707:                 delivery.and_then(|delivery| delivery.end(&self.x).ok())
5708:             };
5709:             #[cfg(not(test))]
5710:             let delivery = delivery.and_then(|delivery| delivery.end(&self.x).ok());
5711:             if d.is_none() {
5712:                 x11::focus(&self.x, target)?;
5713:             }
5714:             Ok((delivery, None))
5715:         };
5716:         let mut dispatch = |mut staged: Option<_>| {
5717:             if let Some(stage) = &mut staged {
5718:                 let stage: &mut StagedRasterClick<'_> = stage;
5719:                 let proof = raster.expect("staged raster proof");
5720:                 let waited = timed_proposal_hover(measure_hover, || {
5721:                     stage.wait(
5722:                         run_hover,
5723:                         Some((proof, &mut || raster_pixels(proof.region))),
5724:                     )
5725:                 });
5726:                 #[cfg(test)]
5727:                 if waited.is_ok()
5728:                     && stage.early
5729:                     && let Some(canvas) = &mut self.dead.canvas
5730:                 {
5731:                     canvas.qualified();
5732:                 }
5733:                 // Replay events consumed by the hover witness even when the wait failed.
5734:                 drain_pending(
5735:                     &self.x,
5736:                     main,
5737:                     (&mut self.geometry, &mut self.control, &mut self.dead),
5738:                     std::mem::take(&mut stage.pending),
5739:                     |_| true,
5740:                 )?;
5741:                 waited?;
5742:                 #[cfg(test)]
5743:                 tests::interpose(&tests::AFTER_RASTER_HOVER);
5744:             }
5745:             if raster.is_some()
5746:                 && let Some(browser) = &mut self.owned_browser
5747:             {
5748:                 browser.port.clear_download_triggered();
5749:                 if staged.is_some() {
5750:                     let at = browser
5751:                         .publication
5752:                         .as_ref()
5753:                         .filter(|at| at.frame == frame)
5754:                         .ok_or_else(|| Fault::refuse("stale_frame"))?;
5755:                     #[cfg(test)]
5756:                     tests::check_hover_document(staged.as_ref().is_some_and(|stage| stage.early))?;
5757:                     // CDP may need Chrome's own X connection to complete.
5758:                     owned_cdp_deadline(&mut browser.port)?;
5759:                     browser.port.check_owned_document(
5760:                         &browser.profile,
5761:                         &self.x,
5762:                         &self.w,
5763:                         &at.document,
5764:                     )?;
5765:                     // Lab only. Observe the unbound proposal after hover, before
5766:                     // the final grabbed baseline. Never offer this as readback.
5767:                     #[cfg(test)]
5768:                     if run_hover.is_none()
5769:                         && focus.is_none()
5770:                         && self.dead.overlap.is_none()
5771:                         && let (Some(proof), Gesture::Click(x, y)) = (raster, g)
5772:                         && proof.browser_readback.borrow().is_none()
5773:                         && tests::CANVAS_VOTE.with_borrow(Option::is_some)
5774:                     {
5775:                         proof.canvas_probe.replace(crate::cdp::CanvasProbe::arm(
5776:                             &mut browser.port,
5777:                             &at.document,
5778:                             &self.w,
5779:                             (*x, *y),
5780:                             proof.region,
5781:                             &proof.before_rgb,
5782:                         ));
5783:                         // Even a withheld probe may have crossed a rotation.
5784:                         owned_cdp_deadline(&mut browser.port)?;
5785:                         browser.port.check_owned_document(
5786:                             &browser.profile,
5787:                             &self.x,
5788:                             &self.w,
5789:                             &at.document,
5790:                         )?;
5791:                     }
5792:                     if guard.is_some() {
5793:                         // Re-prove scale and the full applicable field policy
5794:                         // after trusted motion, outside the final X grab.
5795:                         let fields = browser.port.owned_fields(
5796:                             &at.document,
5797:                             &self.w,
5798:                             frame,
5799:                             self.sequence,
5800:                         )?;
5801:                         require(at.fields.as_ref() == Some(&fields), "stale_browser_target")?;
5802:                         browser.port.check_owned_document(
5803:                             &browser.profile,
5804:                             &self.x,
5805:                             &self.w,
5806:                             &at.document,
5807:                         )?;
5808:                     }
5809:                 }
5810:             }
5811:             x11::grabbed(&self.x, || {
5812:                 dispatch_grabbed(
5813:                     self.owned_browser.as_ref(),
5814:                     staged,
5815:                     &mut self.geometry,
5816:                     &mut self.control,
5817:                     &mut self.dead,
5818:                 )
5819:             })
5820:         };
5821:         let outcome = dispatch(None).and_then(|(mut delivery, mut staged)| {
5822:             while let Some(stage) = staged {
5823:                 (delivery, staged) = dispatch(Some(stage))?;
5824:             }
5825:             Ok(delivery)
5826:         });
5827:         if run_hover.is_some()
5828:             && let Some(wake) = &mut wake
5829:         {
5830:             let sent = attempted && matches!(g, Gesture::Click(..) | Gesture::Pointer(_));
5831:             // H0 requests no motion with its press. An uncertain delivery
5832:             // reports one only when its own bracket saw or cannot exclude it.
5833:             #[cfg(test)]
5834:             let sent = sent && (rested.is_none() || outcome.as_ref().is_err_and(h0::moved));
5835:             wake.run_motion = moved.get() || sent;
5836:         }
5837:         if moved.get() && outcome.is_err() {
5838:             // A failed hover may have consumed authority events or changed the
5839:             // visible receiver. Require a new publication before another action.
5840:             self.grant.take();
5841:         }
5842:         #[cfg(test)]
5843:         if let Some(h2::Slot::Staged(held)) = &mut self.dead.h2 {
5844:             // As the ordinary dwell does: count from after UngrabServer.
5845:             held.at = Instant::now();
5846:         }
5847:         let outcome = outcome.and_then(|outcome| {
5848:             if let Some(text) = browser_insert {
5849:                 authority_live()?;
5850:                 let browser = self.owned_browser.as_mut().expect("owned browser");
5851:                 let readback = raster.expect("raster browser").browser_readback.borrow();
5852:                 crate::ipc::proposal_input(|| {
5853:                     browser.port.insert_raster_text(
5854:                         (&browser.profile, &self.x, &self.w),
5855:                         readback.as_ref().expect("checked browser readback"),
5856:                         text,
5857:                         &mut attempted,
5858:                     )
5859:                 })?;
5860:             }
5861:             Ok(outcome)
5862:         });
5863:         let outcome = if let Some(selection) = selection {
5864:             let delivered = outcome.and_then(|outcome| {
5865:                 selection.transfer(&self.w, transfer.expect("selection text"))?;
5866:                 Ok(outcome)
5867:             });
5868:             let cleared = selection.clear();
5869:             delivered.and_then(|outcome| cleared.map(|()| outcome))
5870:         } else {
5871:             outcome
5872:         };
5873:         let result = outcome.and_then(|delivery| {
5874:             if d.is_none() {
5875:                 self.refresh()?;
5876:                 require(
5877:                     (self.geometry, self.control, self.w.xid) == (issued.0, issued.1, target),
5878:                     "delivery_uncertain",
5879:                 )?;
5880:             }
5881:             Ok(delivery)
5882:         });
5883:         #[cfg(test)]
5884:         if let (Some(certificate), Err(error)) = (&rested, &result) {
5885:             // The sealed credit was not turned into a known click.
5886:             if attempted && let Some(rest) = self.dead.rest.as_mut() {
5887:                 rest.invalidate("delivery");
5888:             }
5889:             if let Some(lane) = self.dead.h0.as_mut() {
5890:                 let outcome = if attempted { "uncertain" } else { "unsent" };
5891:                 lane.record(json!({"credited":false,outcome:error.code,"certificate":certificate}));
5892:             }
5893:         }
5894:         #[cfg(test)]
5895:         if result.is_err()
5896:             && let Some(proof) = raster
5897:         {
5898:             proof.stop_canvas(self);
5899:         }
5900:         if attempted && result.is_err() {
5901:             self.uncertain = true;
5902:             self.revoke();
5903:             if let Some(server) = held {
5904:                 // The button may be down on a display that no longer takes input
5905:                 // from here. End that private display inside the operation reserve.
5906:                 let until = AuthorityDeadline::admit(Kind::Ordinary)
5907:                     .budget
5908:                     .operation_deadline();
5909:                 let stopped = server.stop(until);
5910:                 self.drag_ended = stopped.is_ok();
5911:                 self.retire();
5912:                 stopped?;
5913:             }
5914:             return Err(Fault::refuse("delivery_uncertain"));
5915:         }
5916:         let delivery = result?;
5917:         // H0: prove the bracket after ungrabbing X. Exactly this client's
5918:         // checked press and release, the scoped receiver and source, and no
5919:         // motion requested, delivered or raw. Anything less is not a known
5920:         // click.
5921:         #[cfg(test)]
5922:         let (delivery, rest_proof) = match rested.take() {
5923:             Some(certificate) => {
5924:                 let proved = delivery
5925:                     .zip(rest_markers)
5926:                     .ok_or_else(|| Fault::refuse("invalid_input_record"))
5927:                     .and_then(|(delivery, markers)| delivery.prove_rest(markers));
5928:                 match proved {
5929:                     Ok(record) => (None, Some((certificate, record))),
5930:                     Err(error) => {
5931:                         self.uncertain = true;
5932:                         self.revoke();
5933:                         if let Some(rest) = self.dead.rest.as_mut() {
5934:                             rest.invalidate("delivery");
5935:                         }
5936:                         if h0::moved(&error)
5937:                             && let Some(wake) = &mut wake
5938:                         {
5939:                             wake.run_motion = true;
5940:                         }
5941:                         if let Some(lane) = self.dead.h0.as_mut() {
5942:                             lane.record(json!({"credited":false,"uncertain":error.code,
5943:                                 "certificate":certificate}));
5944:                         }
5945:                         return Err(Fault::refuse("delivery_uncertain"));
5946:                     }
5947:                 }
5948:             }
5949:             None => (delivery, None),
5950:         };
5951:         self.control = issued.1 + 1;
5952:         if let Some(feedback) = self.click_feedback.as_mut() {
5953:             feedback.acknowledged();
5954:         }
5955:         let mut ack = json!({"frame_id":frame,"control_epoch":self.control,"native":"checked_xtest","strokes":strokes.len()});
5956:         if browser_insert.is_some() {
5957:             ack["native"] = json!("checked_cdp");
5958:         }
5959:         if let Some(text) = copied {
5960:             ack["native"] = json!("checked_private_clipboard");
5961:             let sha256 = frame::digest(text.as_bytes());
5962:             self.clipboard = Some(ProgramClipboard {
5963:                 text,
5964:                 drawable: target,
5965:                 geometry: issued.0,
5966:                 generation: self.control,
5967:             });
5968:             ack["clipboard_sha256"] = json!(sha256);
5969:             ack["clipboard_generation"] = json!(self.control);
5970:         }
5971:         if transfer.is_some() {
5972:             ack["selection_cleared"] = json!(true);
5973:         }
5974:         if let Gesture::Paste(text) = g
5975:             && let Some(source) = &self.clipboard
5976:         {
5977:             ack["clipboard_sha256"] = json!(frame::digest(text.as_bytes()));
5978:             ack["clipboard_generation"] = json!(source.generation);
5979:         }
5980:         if let Some(proof) = raster {
5981:             proof.dispatched.set(true);
5982:             ack["events"] = json!(match g {
5983:                 Gesture::Click(..) => 3,
5984:                 Gesture::Pointer(_) => pointer_events.expect("pointer event count"),
5985:                 _ if browser_insert.is_some() => 1,
5986:                 _ => strokes.iter().map(x11::Stroke::event_count).sum::<usize>(),
5987:             });
5988:             if matches!(g, Gesture::Pointer(_)) {
5989:                 ack["buttons_released"] = json!(true);
5990:             }
5991:             #[cfg(test)]
5992:             if let Some((certificate, record)) = &rest_proof {
5993:                 // The actual native events of this path, as the server
5994:                 // recorded them, and the rest witness that licensed it.
5995:                 ack["events"] = json!(record.requests);
5996:                 ack["rest"] = json!({"certificate":certificate,"record":record,"motion":false,
5997:                     "released":true,"frame_id":frame,"issued":[issued.0, issued.1]});
5998:                 if let Some(wake) = &mut wake {
5999:                     wake.run_motion = false;
6000:                 }
6001:                 if let Some(lane) = self.dead.h0.as_mut() {
6002:                     lane.record(json!({"credited":true,"certificate":certificate,"record":record}));
6003:                 }
6004:             }
6005:         }
6006:         if let Some(a) = self.activation.as_mut() {
```
