# src/run_executor.rs, lines 2362 to 3126, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/run_executor.rs

```text
2362:     fn seal(&mut self, at: usize, verdict: overlap::Verdict) -> Result<()> {
2363:         let lab = self
2364:             .lab
2365:             .as_deref_mut()
2366:             .ok_or_else(|| Fault::refuse("unsupported"))?;
2367:         let b = &mut *self.grounding.binding;
2368:         let index = lab.sent[at].index;
2369:         let ordinal = lab.lane.retire(b, index);
2370:         // An overlapped receipt closes at its successor's input publication
2371:         // when one was sent, which is the frame the next intent names.
2372:         let successor = lab
2373:             .sent
2374:             .get(at + 1)
2375:             .map(|next| &next.receipt)
2376:             .or(lab.staged.as_ref().map(|staged| &staged.entry.receipt))
2377:             .filter(|next| next.index == index + 1)
2378:             .map(|next| next.sequence[0]);
2379:         let entry = &mut lab.sent[at];
2380:         let r = &mut entry.receipt;
2381:         r.elapsed_ms = duration_ms(entry.start.elapsed());
2382:         let mut taint = ordinal.as_ref().and_then(|o| o.taint);
2383:         match verdict {
2384:             overlap::Verdict::Settled(proof) if !b.uncertain => {
2385:                 let proof = *proof;
2386:                 r.epoch[1] = r.epoch[0].saturating_add(1);
2387:                 r.sequence[1] = successor.unwrap_or(proof.sequence);
2388:                 r.status = Settled;
2389:                 r.custody = Custody::Released;
2390:                 r.reason = "verified".into();
2391:                 r.native_outcome = Some("verified".into());
2392:                 r.stability_policy = Some("full-region".into());
2393:                 r.stability_ms = Some(joined_stability_ms(proof.proved_ns).min(r.elapsed_ms));
2394:                 r.evidence_digest = Some(frame::digest(&serde_json::to_vec(&(
2395:                     &r.proposal_id,
2396:                     &r.action_digest,
2397:                     &r.expectation_digest,
2398:                     &proof.frame,
2399:                     &proof.frame_sha256,
2400:                     &proof.effect,
2401:                 ))?));
2402:                 entry.trace.effect_ns = Some(proof.proved_ns);
2403:                 entry.trace.visible_sha256 = Some(proof.visible);
2404:                 entry.trace.successor_id = Some(proof.frame);
2405:                 RUN_EVIDENCE.with_borrow_mut(|evidence| {
2406:                     evidence.insert(
2407:                         index,
2408:                         Evidence {
2409:                             frame_sha256: proof.frame_sha256,
2410:                             proof: proof.effect,
2411:                             wait: None,
2412:                         },
2413:                     );
2414:                 });
2415:                 taint = None;
2416:             }
2417:             overlap::Verdict::Settled(_) => {
2418:                 stamp(b, r);
2419:                 stop(r, &Fault::refuse("delivery_uncertain"), true);
2420:             }
2421:             overlap::Verdict::Unproved(why) => {
2422:                 stamp(b, r);
2423:                 stop(r, &Fault::refuse(why), b.uncertain);
2424:             }
2425:             overlap::Verdict::Open => return Err(Fault::refuse("event_order")),
2426:         }
2427:         if let Some(ordinal) = &ordinal {
2428:             lab.lane
2429:                 .mark("proof", index, json!({"marks":ordinal.marks,"taint":taint}));
2430:         }
2431:         self.seal_written(at, taint)
2432:     }
2433: 
2434:     /// Move the front lane ordinal into the public record, in ordinal order.
2435:     /// Beyond a stop the public reply cannot carry it: the Lab record does.
2436:     fn publish(&mut self) -> Result<Overlapped> {
2437:         let lab = self
2438:             .lab
2439:             .as_deref_mut()
2440:             .ok_or_else(|| Fault::refuse("unsupported"))?;
2441:         require(lab.sent.first().is_some_and(|s| s.sealed), "event_order")?;
2442:         let entry = lab.sent.remove(0);
2443:         let receipt = Receipt::decode(&entry.receipt.encode()?)?;
2444:         let success = receipt.status == Settled;
2445:         let public = !lab.stopped;
2446:         overlap_cut("publish", entry.index);
2447:         if public {
2448:             // Reserve the next lane ordinal's exact proposal in the same
2449:             // barrier, when it was grounded on this receipt's closing stamps.
2450:             let next = lab
2451:                 .sent
2452:                 .first()
2453:                 .filter(|next| {
2454:                     success
2455:                         && next.index == entry.index + 1
2456:                         && (next.receipt.epoch[0], next.receipt.sequence[0])
2457:                             == (receipt.epoch[1], receipt.sequence[1])
2458:                 })
2459:                 .map(|next| next.proposal.clone());
2460:             let flight = match entry.flight {
2461:                 Some(flight) => Ok(flight),
2462:                 None => self
2463:                     .journal
2464:                     .begin(
2465:                         entry.index,
2466:                         Some(&entry.proposal),
2467:                         receipt.epoch[0],
2468:                         receipt.sequence[0],
2469:                     )
2470:                     .map(|(_, flight)| flight),
2471:             };
2472:             let finished = flight.and_then(|flight| {
2473:                 self.journal
2474:                     .finish(entry.receipt, next.as_deref(), flight)
2475:                     .map(drop)
2476:             });
2477:             if let Err(error) = finished {
2478:                 return Err(self.barrier_failed(error));
2479:             }
2480:             lab.public += 1;
2481:             lab.stopped = !success;
2482:             self.trace.push(entry.trace);
2483:             if success {
2484:                 self.slots.push(entry.index);
2485:                 self.grounding.overlapped_commit(entry.region)?;
2486:             }
2487:         } else {
2488:             lab.outside
2489:                 .push(json!({"index":entry.index,"proposal_id":entry.proposal,
2490:                 "status":receipt.status,"reason":receipt.reason,"custody":receipt.custody,
2491:                 "dispatch_count":receipt.dispatch_count,"ack":receipt.ack,
2492:                 "receipt_sha256":frame::digest(&receipt.encode()?),"trace":entry.trace}));
2493:         }
2494:         lab.lane
2495:             .mark("published", entry.index, json!({"public":public}));
2496:         if receipt.status == InputUncertain {
2497:             self.fence();
2498:         }
2499:         Ok(Overlapped::Terminal {
2500:             receipt: Box::new(receipt),
2501:             public,
2502:         })
2503:     }
2504: 
2505:     fn lane_poll(&mut self, index: u8, window: &mut StepWindow<'_>) -> Result<Overlapped> {
2506:         let lab = self
2507:             .lab
2508:             .as_deref_mut()
2509:             .ok_or_else(|| Fault::refuse("unsupported"))?;
2510:         let at = lab
2511:             .sent
2512:             .iter()
2513:             .position(|s| s.index == index)
2514:             .ok_or_else(|| Fault::refuse("invalid_step_index"))?;
2515:         if !lab.sent[at].sealed {
2516:             let b = &mut *self.grounding.binding;
2517:             // The shared sample, its pause and the application reply run
2518:             // only in a window cut at this ordinal's original deadline. The
2519:             // window minted to seal an expiring ordinal is later than that
2520:             // and never advances F, G or J.
2521:             let end = lab.lane.end(index);
2522:             let own = end.is_some_and(|end| Instant::now() < end && window.deadline() <= end);
2523:             let oldest = lab.lane.oldest() == Some(index);
2524:             if oldest && own && !b.uncertain {
2525:                 let sampled: Result<()> = with_child_deadline(window.deadline(), || {
2526:                     lab.lane.pause(window)?;
2527:                     // A joined reply asks for one more sample at once: J.
2528:                     // Anything still open after it waits for the next pass.
2529:                     for _ in 0..2 {
2530:                         if !lab.lane.probe(
2531:                             b,
2532:                             &lab.session,
2533:                             &lab.host,
2534:                             lab.liveness.as_mut(),
2535:                             window,
2536:                         )? {
2537:                             break;
2538:                         }
2539:                     }
2540:                     Ok(())
2541:                 });
2542:                 match sampled {
2543:                     Err(error) if error.code == CHILD_DEADLINE => (),
2544:                     // The ordinal's own original deadline. Its verdict below
2545:                     // is the factual one. The run's clock is checked again
2546:                     // by the next window.
2547:                     Err(error)
2548:                         if error.code == "deadline"
2549:                             && lab.lane.end(index).is_some_and(|end| Instant::now() >= end) => {}
2550:                     other => other?,
2551:                 }
2552:             }
2553:             if b.uncertain {
2554:                 lab.lane.abandon("delivery_uncertain");
2555:             }
2556:             match lab.lane.verdict(index) {
2557:                 overlap::Verdict::Open => {
2558:                     if let Some(end) = end.filter(|_| oldest && !own) {
2559:                         // Wait out the last instants of its deadline unsampled.
2560:                         std::thread::sleep(
2561:                             end.saturating_duration_since(Instant::now())
2562:                                 .min(Duration::from_millis(5)),
2563:                         );
2564:                     }
2565:                     return Ok(Overlapped::Pending {
2566:                         anchored: lab.lane.anchored(index),
2567:                         closed: lab.lane.closed(),
2568:                         end: end.unwrap_or_else(Instant::now),
2569:                     });
2570:                 }
2571:                 verdict => self.seal(at, verdict)?,
2572:             }
2573:         }
2574:         if at == 0 {
2575:             self.publish()
2576:         } else {
2577:             Ok(Overlapped::Sealed)
2578:         }
2579:     }
2580: 
2581:     /// A barrier, a withdrawn ordinal or a closed lane: the ordinary guarded
2582:     /// serial route, on fresh grounding after a complete drain.
2583:     fn lane_serial(
2584:         &mut self,
2585:         index: u8,
2586:         step: &Step,
2587:         window: &mut StepWindow<'_>,
2588:     ) -> Result<Overlapped> {
2589:         require(self.lab()?.sent.is_empty(), "overlap_barrier")?;
2590:         if self.lab()?.stale {
2591:             match self.grounding.reground(window) {
2592:                 Ok(()) => self.lab()?.stale = false,
2593:                 Err(error) => {
2594:                     self.stop.get_or_insert(error);
2595:                 }
2596:             }
2597:         }
2598:         self.lab()?.lane.mark("serial", index, json!({}));
2599:         let receipt = StepExecutor::<Receipt>::execute(self, index, step, window)?;
2600:         let lab = self.lab()?;
2601:         lab.public += 1;
2602:         lab.stopped = !matches!(receipt.status, Settled | Passed);
2603:         Ok(Overlapped::Terminal {
2604:             receipt: Box::new(receipt),
2605:             public: true,
2606:         })
2607:     }
2608: 
2609:     /// The scheduler lost its writer. Every lane ordinal already sent still
2610:     /// gets its own terminal. Returns the next public ordinal and whether
2611:     /// the public record already has its stop.
2612:     fn abort_lane(&mut self, fault: &Fault) -> Result<Option<(usize, bool)>> {
2613:         if self.lab.is_none() {
2614:             return Ok(None);
2615:         }
2616:         let why = match fault.code.as_str() {
2617:             "cancelled" => "cancelled",
2618:             "disconnected" => "disconnected",
2619:             "deadline" => "deadline",
2620:             "takeover" => "takeover",
2621:             "closed" => "closed",
2622:             "input_uncertain" => "input_uncertain",
2623:             _ => "run_stopped",
2624:         };
2625:         self.lab()?.lane.abandon(why);
2626:         for at in 0..self.lab()?.sent.len() {
2627:             if !self.lab()?.sent[at].sealed {
2628:                 let index = self.lab()?.sent[at].index;
2629:                 let verdict = self.lab()?.lane.verdict(index);
2630:                 self.seal(at, verdict)?;
2631:             }
2632:         }
2633:         while !self.lab()?.sent.is_empty() {
2634:             self.publish()?;
2635:         }
2636:         // H2: the staged move never pressed. Beyond a public stop the Lab
2637:         // record carries it. Otherwise it is the next public ordinal.
2638:         if self.lab()?.staged.is_some() {
2639:             if self.lab()?.stopped {
2640:                 self.retire_staged(why)?;
2641:             } else {
2642:                 self.staged_stop(fault)?;
2643:             }
2644:         }
2645:         let lab = self.lab()?;
2646:         Ok(Some((lab.public, lab.stopped)))
2647:     }
2648: 
2649:     fn lab_report(&mut self, decisions: Option<Vec<Value>>) -> Option<Value> {
2650:         let lab = self.lab.as_deref_mut()?;
2651:         overlap::Lane::disarm(self.grounding.binding);
2652:         let mut serial: Vec<_> = lab.serial.iter().copied().collect();
2653:         serial.sort_unstable();
2654:         Some(
2655:             json!({"max_in_flight":lab.record.max_in_flight(),"h2":lab.h2,
2656:             "boundaries":std::mem::take(&mut lab.lane.log),
2657:             "decisions":decisions,"measure":lab.lane.measure,"syncs":lab.record.syncs,
2658:             "outside_prefix":std::mem::take(&mut lab.outside),"serial_route":serial,
2659:             "public_receipts":lab.public,"public_stop":lab.stopped}),
2660:         )
2661:     }
2662: }
2663: 
2664: #[cfg(test)]
2665: impl StepExecutor<Overlapped> for GuiExecutor<'_, '_> {
2666:     fn execute(
2667:         &mut self,
2668:         index: u8,
2669:         step: &Step,
2670:         window: &mut StepWindow<'_>,
2671:     ) -> Result<Overlapped> {
2672:         let lab = self.lab()?;
2673:         let staged = lab.staged.as_ref().is_some_and(|s| s.entry.index == index);
2674:         let stage = lab.h2 && !lab.sent.is_empty();
2675:         if lab.sent.iter().any(|s| s.index == index) {
2676:             self.lane_poll(index, window)
2677:         } else if staged {
2678:             self.lane_press(index, step, window)
2679:         } else if lab.serial.contains(&index)
2680:             || lab.lane.closed().is_some()
2681:             || overlap_shape(step).is_none()
2682:             || self.stop.is_some()
2683:         {
2684:             self.lane_serial(index, step, window)
2685:         } else if stage {
2686:             self.lane_stage(index, step, window)
2687:         } else {
2688:             self.lane_dispatch(index, step, window)
2689:         }
2690:     }
2691: }
2692: 
2693: #[cfg(test)]
2694: impl RunJob {
2695:     /// The Lab record's durable facts for one run, as a rejoin reads them.
2696:     pub fn overlap_evidence(&self, run_id: &str) -> Result<Option<Value>> {
2697:         self.ledger.overlap_evidence(self.scope(), run_id)
2698:     }
2699: }
2700: 
2701: fn visual_proposal(
2702:     step: &Step,
2703:     guard: &VisualGuard<'_>,
2704:     f: &Frame,
2705:     run: &str,
2706:     proposal: &str,
2707: ) -> Result<Box<Proposal>> {
2708:     let (x, y) = guard.point;
2709:     let mut action = json!({"x":null,"y":null,"keysym":null,"text":null,"ms":null,"element_id":null,"mark_id":null});
2710:     let (kind, point) = match &step.action {
2711:         Command::ClickAt {} => ("click_at", true),
2712:         Command::RightClick {} => ("right_click", true),
2713:         Command::Scroll { dx, dy } => {
2714:             action["dx"] = json!(dx);
2715:             action["dy"] = json!(dy);
2716:             ("scroll", true)
2717:         }
2718:         Command::Type { text } => {
2719:             action["text"] = json!(text);
2720:             ("type_visible", false)
2721:         }
2722:         Command::Key { keysym } => {
2723:             action["keysym"] = json!(keysym);
2724:             ("key_visible", false)
2725:         }
2726:         _ => return Err(Fault::refuse("unsupported_action")),
2727:     };
2728:     action["kind"] = json!(kind);
2729:     if point {
2730:         action["x"] = json!(x);
2731:         action["y"] = json!(y);
2732:     }
2733:     let body = json!({"run":run,"host":f.host,"session":f.session,"frame":f.frame_id,"target":f.frame_id,
2734:         "proposal_id":proposal,"decision":{"schema":"cu.action/v1","observation":f.frame_id,"action":action,
2735:         "expectation":{"kind":"changed_region","region":guard.region},"confidence":1.0,"need_reasoning":null}});
2736:     let mut proposal = Proposal::decode(&body.to_string())?;
2737:     proposal.normalize_visual()?;
2738:     Ok(proposal)
2739: }
2740: 
2741: struct Attempt<'a, 'w> {
2742:     r: &'a mut Receipt,
2743:     trace: &'a mut StepTrace,
2744:     window: &'a mut StepWindow<'w>,
2745:     owner: &'a Owner,
2746:     subjects: &'a HashMap<String, Subject>,
2747:     raster: &'a mut Option<RasterObservation>,
2748:     document_frame: Option<String>,
2749: }
2750: 
2751: impl Attempt<'_, '_> {
2752:     fn perform(
2753:         &mut self,
2754:         run: &mut Grounding<'_>,
2755:         step: &Step,
2756:         ready: Ready<'_>,
2757:         keep_value: bool,
2758:     ) -> Result<Option<Box<BrowserRasterReadback>>> {
2759:         let r = &mut *self.r;
2760:         let trace = &mut *self.trace;
2761:         let window = &mut *self.window;
2762:         let mut subject = None;
2763:         let mut feedback = None;
2764:         let mut signalled = false;
2765:         let proposal = r.proposal_id.clone();
2766:         let proof = match ready {
2767:             Ready::Region => {
2768:                 let state = step
2769:                     .wait_until
2770:                     .as_ref()
2771:                     .ok_or_else(|| Fault::refuse("invalid_read_step"))?;
2772:                 let proof = if let Some(id) = page_wait(step) {
2773:                     let Some(Subject::Container(anchor)) = self.subjects.get(&container_key(id))
2774:                     else {
2775:                         return Err(Fault::refuse("invalid_anchor"));
2776:                     };
2777:                     let found = wait_page(run.binding, state, anchor, window)?;
2778:                     let proof = json!({"predicate":frame::digest(&serde_json::to_vec(state)?),
2779:                         "matched":found});
2780:                     r.matched = Some(found);
2781:                     proof
2782:                 } else {
2783:                     wait(
2784:                         run.binding,
2785:                         state,
2786:                         None,
2787:                         self.owner,
2788:                         window,
2789:                         matches!(step.action, Command::Assert {}),
2790:                     )?
2791:                 };
2792:                 r.wait_outcome = Some("verified".into());
2793:                 proof
2794:             }
2795:             Ready::Visual(guard, proposal, training) => {
2796:                 precondition(run.binding, step, None, self.subjects, window)?;
2797:                 run.binding.dead.run_region = RegionCheck::from_step(step);
2798:                 let mut record = json!({"dispatch_count":0});
2799:                 let hover = RunHover {
2800:                     motion: Stamp {
2801:                         generation: r.epoch[0],
2802:                         sequence: r.sequence[0],
2803:                     },
2804:                     window,
2805:                     // A hint does not certify the end of hover painting.
2806:                     terminal: &|_, _| Ok(false),
2807:                 };
2808:                 run.binding.dead.raster_trial =
2809:                     training.and_then(|m| RasterTrial::arm(*m, run.binding, &proposal));
2810:                 trace.input_ns = Some(mono_ns());
2811:                 #[cfg(test)]
2812:                 if let Some(lane) = run.binding.dead.h0.as_mut() {
2813:                     lane.step = Some(r.index);
2814:                 }
2815:                 // What the grant of this proposal was issued for, before input.
2816:                 #[cfg(test)]
2817:                 let issued = (run.binding.geometry, r.epoch[0], run.binding.w.xid);
2818:                 #[cfg(test)]
2819:                 let result = if run
2820:                     .binding
2821:                     .dead
2822:                     .canvas_step
2823:                     .as_ref()
2824:                     .is_some_and(|(digest, index)| *digest == r.plan_digest && *index == r.index)
2825:                     && matches!(step.action, Command::ClickAt {})
2826:                     && matches!(step.target, Some(Locator::Point { .. }))
2827:                 {
2828:                     run.binding.dead.canvas_step = None;
2829:                     canvas::execute(run, *guard, &proposal, &mut record, hover)
2830:                 } else {
2831:                     run.execute_visual(*guard, &proposal, &mut record, hover)
2832:                 };
2833:                 #[cfg(not(test))]
2834:                 let result = run.execute_visual(*guard, &proposal, &mut record, hover);
2835:                 let trial = run.binding.dead.raster_trial.take();
2836:                 #[cfg(test)]
2837:                 let extra = run.binding.dead.raster_extra.take();
2838:                 run.binding.dead.run_region = None;
2839:                 r.motion = record["motion"] == true;
2840:                 #[cfg(test)]
2841:                 if let Some(rewrite) = REWRITE_VISUAL_ACK.take() {
2842:                     rewrite(&mut record["ack"]);
2843:                 }
2844:                 // H0: a click with two native events, or any ACK that names
2845:                 // a rest witness, is a known delivery only when that witness
2846:                 // joins this proposal on a plan that opted in. The count
2847:                 // alone never proves the absence of a motion.
2848:                 #[cfg(test)]
2849:                 if !run.binding.uncertain && record["dispatch_count"] == 1 {
2850:                     let ack = &record["ack"];
2851:                     let two = matches!(step.action, Command::ClickAt {})
2852:                         && ack["events"].as_u64() == Some(2);
2853:                     if (two || !ack["rest"].is_null())
2854:                         && !(run.binding.dead.h0.is_some()
2855:                             && matches!(step.action, Command::ClickAt {})
2856:                             && record["motion"] == false
2857:                             && rest_ack(&proposal, ack, issued))
2858:                     {
2859:                         run.binding.uncertain = true;
2860:                         r.dispatch_count = None;
2861:                         return Err(Fault::refuse("delivery_uncertain"));
2862:                     }
2863:                 }
2864:                 if run.binding.uncertain {
2865:                     r.dispatch_count = None;
2866:                 } else if record["dispatch_count"] == 1 {
2867:                     r.dispatch_count = Some(1);
2868:                     let ack = &record["ack"];
2869:                     if ack["frame_id"] == proposal.frame
2870:                         && ack["control_epoch"].as_u64() == r.epoch[0].checked_add(1)
2871:                         && ack["events"].as_u64().is_some_and(|n| n > 0)
2872:                         && matches!(
2873:                             ack["native"].as_str(),
2874:                             Some("checked_xtest" | "checked_cdp")
2875:                         )
2876:                     {
2877:                         trace.ack_ns = record["dispatch_end_mono_ns"].as_u64();
2878:                         r.ack = Some(true);
2879:                     } else {
2880:                         run.binding.uncertain = true;
2881:                         return Err(Fault::refuse("delivery_uncertain"));
2882:                     }
2883:                 }
2884:                 if r.ack == Some(true) && result.is_ok() {
2885:                     *self.raster = trial.and_then(|t| t.successor(run.binding));
2886:                 }
2887:                 #[cfg(test)]
2888:                 if record["status"] == "unproved" && record["reason"] == "region_change_unproved" {
2889:                     *self.raster = extra;
2890:                 }
2891:                 result?;
2892:                 let effect = record["effect"].take();
2893:                 require(
2894:                     r.ack == Some(true) && effect["region_changed"] == true,
2895:                     "unjoined_effect",
2896:                 )?;
2897:                 let proved_ns = record["settle_end_mono_ns"]
2898:                     .as_u64()
2899:                     .ok_or_else(|| Fault::refuse("unjoined_effect"))?;
2900:                 r.stability_policy = Some("full-region".into());
2901:                 r.stability_ms = Some(joined_stability_ms(proved_ns));
2902:                 trace.visible_sha256 = effect["recapture_region_sha256"]
2903:                     .as_str()
2904:                     .map(str::to_owned);
2905:                 effect
2906:             }
2907:             Ready::Semantic(guard) => {
2908:                 let owner = self.owner;
2909:                 let id = guard.id().to_owned();
2910:                 let target = Subject::from_binding(run.binding, &id)?;
2911:                 subject = Some(target);
2912:                 let result =
2913:                     run.execute_semantic(*guard, proposal.as_deref(), window, |b, current, w| {
2914:                         require(id == current, "stale_target")?;
2915:                         let target = subject.as_ref();
2916:                         if step.is_read() {
2917:                             let state = step
2918:                                 .wait_until
2919:                                 .as_ref()
2920:                                 .ok_or_else(|| Fault::refuse("invalid_read_step"))?;
2921:                             let selected = predicate_target(step, state, target, self.subjects)?;
2922:                             let value = wait(
2923:                                 b,
2924:                                 state,
2925:                                 selected,
2926:                                 owner,
2927:                                 w,
2928:                                 matches!(step.action, Command::Assert {}),
2929:                             )?;
2930:                             r.wait_outcome = Some("verified".into());
2931:                             return Ok(value);
2932:                         }
2933:                         precondition(b, step, target, self.subjects, w)?;
2934:                         if let Some(selected) = subject.as_mut() {
2935:                             selected.arm_value_wait(b, step, keep_value)?;
2936:                         }
2937:                         let mut delivery = Delivery {
2938:                             b,
2939:                             window: w,
2940:                             r,
2941:                             trace,
2942:                         };
2943:                         let (proof, local) = if delivery.b.owned_browser.is_some() {
2944:                             delivery.browser(step, current)?
2945:                         } else {
2946:                             delivery.program(step, current, owner)?
2947:                         };
2948:                         feedback = Some(local);
2949:                         Ok(proof)
2950:                     });
2951:                 let (proof, local) = match (feedback, result) {
2952:                     // Grounding quite deliberately refuses to transfer any
2953:                     // target across a document change. Only a declared,
2954:                     // acknowledged navigation can take a *new* observation.
2955:                     (Some(Feedback::Navigation(nav)), Err(e))
2956:                         if e.code == "rotated_document"
2957:                             && matches!(step.expect, Some(Expect::Document {})) =>
2958:                     {
2959:                         let (proof, local) =
2960:                             nav.recapture(run.binding, window, &mut self.document_frame)?;
2961:                         (proof, Some(Feedback::Stable(local)))
2962:                     }
2963:                     (_, Err(e)) => return Err(e),
2964:                     (Some(Feedback::Navigation(_)), Ok(_)) => {
2965:                         return Err(Fault::refuse("unjoined_effect"));
2966:                     }
2967:                     (local, Ok(proof)) => (proof, local),
2968:                 };
2969:                 if !step.is_read() {
2970:                     let stability = match local {
2971:                         Some(Feedback::Stable(local)) => {
2972:                             local.join(run.binding, window)?;
2973:                             signalled = matches!(
2974:                                 local.witnessed,
2975:                                 Witnessed::Control {
2976:                                     signalled: true,
2977:                                     ..
2978:                                 }
2979:                             );
2980:                             trace.visible_sha256 = Some(local.digest);
2981:                             duration_ms(local.stability)
2982:                         }
2983:                         Some(Feedback::JoinedSince(proved_ns)) => {
2984:                             trace.visible_sha256 =
2985:                                 proof["visible_sha256"].as_str().map(str::to_owned);
2986:                             joined_stability_ms(proved_ns)
2987:                         }
2988:                         _ => return Err(Fault::refuse("unjoined_effect")),
2989:                     };
2990:                     require(trace.visible_sha256.is_some(), "visible_effect_unproved")?;
2991:                     r.stability_policy = Some("semantic-visible".into());
2992:                     r.stability_ms = Some(stability);
2993:                 }
2994:                 proof
2995:             }
2996:         };
2997:         window.check()?;
2998:         let b = &mut *run.binding;
2999:         b.holder.ai()?;
3000:         b.refresh()?;
3001:         require(!b.uncertain && b.activation.is_none(), "delivery_uncertain")?;
3002:         let frame = current(b)?;
3003:         trace.successor_id = Some(frame.frame_id.clone());
3004:         if !step.is_read() {
3005:             require(
3006:                 r.dispatch_count == Some(1)
3007:                     && r.ack == Some(true)
3008:                     && r.epoch[0].checked_add(1) == Some(frame.control_epoch)
3009:                     && frame.sequence > r.sequence[0]
3010:                     && trace.frame_id.as_deref() != Some(&frame.frame_id),
3011:                 "unjoined_effect",
3012:             )?;
3013:             r.native_outcome = Some("verified".into());
3014:         }
3015:         trace.effect_ns = Some(mono_ns());
3016:         r.evidence_digest = Some(frame::digest(&serde_json::to_vec(&(
3017:             &r.proposal_id,
3018:             &r.action_digest,
3019:             &r.expectation_digest,
3020:             &frame.frame_id,
3021:             &frame.sha256,
3022:             &proof,
3023:         ))?));
3024:         #[cfg(test)]
3025:         RUN_EVIDENCE.with_borrow_mut(|evidence| {
3026:             evidence.insert(
3027:                 trace.index,
3028:                 Evidence {
3029:                     frame_sha256: frame.sha256.clone(),
3030:                     proof,
3031:                     wait: None,
3032:                 },
3033:             );
3034:         });
3035:         if !step.is_read()
3036:             && let Some(predicate) = &step.wait_until
3037:         {
3038:             let verified = (|| {
3039:                 let selected = predicate_target(step, predicate, subject.as_ref(), self.subjects)?;
3040:                 let same = selected
3041:                     .zip(subject.as_ref())
3042:                     .is_some_and(|(a, b)| std::ptr::eq(a, b));
3043:                 let state = if signalled && same && scoped_change(predicate) {
3044:                     predicate_state(predicate)
3045:                 } else {
3046:                     predicate
3047:                 };
3048:                 wait(b, state, selected, self.owner, window, false)
3049:             })();
3050:             match verified {
3051:                 Ok(state) => {
3052:                     r.wait_outcome = Some("verified".into());
3053:                     r.evidence_digest = Some(frame::digest(&serde_json::to_vec(&(
3054:                         &r.evidence_digest,
3055:                         &state,
3056:                     ))?));
3057:                     #[cfg(test)]
3058:                     RUN_EVIDENCE.with_borrow_mut(|evidence| {
3059:                         evidence.get_mut(&trace.index).unwrap().wait = Some(state);
3060:                     });
3061:                 }
3062:                 Err(error) => {
3063:                     if matches!(error.code.as_str(), "wait_unmet" | "assertion_failed") {
3064:                         r.wait_outcome = Some("unmet".into());
3065:                     }
3066:                     return Err(error);
3067:                 }
3068:             }
3069:         }
3070:         window.check()?;
3071:         b.refresh()?;
3072:         require(
3073:             Some(&current(b)?.frame_id) == trace.successor_id.as_ref(),
3074:             "stale_frame",
3075:         )?;
3076:         window.check()?;
3077:         Ok(match subject {
3078:             Some(Subject::Field { value, .. }) if keep_value => value,
3079:             _ => None,
3080:         })
3081:     }
3082: }
3083: 
3084: fn current(b: &Binding) -> Result<&Frame> {
3085:     b.holder.ai()?;
3086:     let f = &b
3087:         .visual
3088:         .as_ref()
3089:         .and_then(|v| v.publication.as_ref())
3090:         .ok_or_else(|| Fault::refuse("stale_frame"))?
3091:         .0;
3092:     require(
3093:         !b.retired
3094:             && !b.uncertain
3095:             && b.owned.is_some()
3096:             && b.credits.contains(&f.frame_id)
3097:             && b.grant
3098:                 .as_ref()
3099:                 .is_some_and(|(id, at)| *id == f.frame_id && *at == (b.geometry, b.control))
3100:             && (b.sequence, b.geometry, b.control)
3101:                 == (f.sequence, f.geometry_epoch, f.control_epoch),
3102:         "stale_frame",
3103:     )?;
3104:     Ok(f)
3105: }
3106: 
3107: fn rect(r: Rect) -> Result<(u16, u16, u16, u16)> {
3108:     let n = |v| u16::try_from(v).map_err(|_| Fault::refuse("outside_frame"));
3109:     Ok((n(r.x)?, n(r.y)?, n(r.w)?, n(r.h)?))
3110: }
3111: 
3112: pub(super) struct RegionCheck(Rect, String);
3113: 
3114: impl RegionCheck {
3115:     fn from_step(step: &Step) -> Option<Self> {
3116:         if let Some(Predicate::Region {
3117:             r#box: area,
3118:             sha256,
3119:         }) = &step.precondition
3120:         {
3121:             Some(Self(*area, sha256.clone()))
3122:         } else {
3123:             None
3124:         }
3125:     }
3126: 
```
