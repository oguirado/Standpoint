# src/authority.rs, lines 7366 to 8145, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
7366:     pub fn request(&mut self, op: Operation) -> Result<Output> {
7367:         use Operation::*;
7368:         let _deadline = match &op {
7369:             Close { session } => return self.close(session, true, None),
7370:             Detach { session } => return self.close(session, false, None),
7371:             OpenOwnedBrowser(_) => AuthorityDeadline::admit(Kind::OwnedOpen).enter(),
7372:             _ => AuthorityDeadline::admit(Kind::Ordinary).enter(),
7373:         };
7374:         authority_live()?;
7375:         match op {
7376:             Profiles { app, user_data_dir } => Ok(json_output(crate::profile::discover(
7377:                 app.as_deref(),
7378:                 user_data_dir.as_deref(),
7379:             )?)),
7380:             ProfileOpen(q) => self.profile_open(*q),
7381:             OpenOwnedBrowser(q) => self.open_owned_browser(*q),
7382:             BrowserInput {
7383:                 session,
7384:                 frame,
7385:                 input,
7386:             } => self.binding(&session)?.browser_input(&frame, input),
7387:             OpenAct {
7388:                 run,
7389:                 display,
7390:                 seed,
7391:                 visual,
7392:             } => {
7393:                 require(crate::action::valid_id(&run), "invalid_run")?;
7394:                 let (info, body) = self.request(Open {
7395:                     display,
7396:                     seed: seed.clone(),
7397:                 })?;
7398:                 let id = info["session"]
7399:                     .as_str()
7400:                     .ok_or_else(|| Fault::runtime("missing session"))?;
7401:                 let setup = (|| -> Result<()> {
7402:                     authority_live()?;
7403:                     if visual {
7404:                         self.start_run(&run, id)?;
7405:                         self.binding(id)?.visual = Some(Visual {
7406:                             run,
7407:                             publication: None,
7408:                         });
7409:                         return Ok(());
7410:                     }
7411:                     let doc = Document::new(
7412:                         Path::new(
7413:                             info["output_path"]
7414:                                 .as_str()
7415:                                 .ok_or_else(|| Fault::refuse("invalid_document"))?,
7416:                         ),
7417:                         &seed,
7418:                     )?;
7419:                     self.start_run(&run, id)?;
7420:                     self.binding(id)?.editor = Some(Editor {
7421:                         run,
7422:                         doc,
7423:                         disk: seed,
7424:                         publication: None,
7425:                         projection: None,
7426:                         targets: None,
7427:                     });
7428:                     Ok(())
7429:                 })();
7430:                 if let Err(e) = setup {
7431:                     self.close(id, true, None).map_err(Fault::cleanup)?;
7432:                     return Err(e);
7433:                 }
7434:                 Ok((info, body))
7435:             }
7436:             OpenFixture {
7437:                 run,
7438:                 display,
7439:                 url,
7440:                 title,
7441:             } => {
7442:                 require(crate::action::valid_id(&run), "invalid_run")?;
7443:                 let origin = fixture_origin(&url)?;
7444:                 require(!title.is_empty(), "invalid_arguments")?;
7445:                 let n = x11::display_number(&display)?;
7446:                 self.require_display_available(n)?;
7447:                 self.admit_owned()?;
7448:                 require(self.live.len() < 8, "session_limit")?;
7449:                 let id = token()?;
7450:                 let mut owned = Owned::new(&self.work, n)?;
7451:                 let mut port = None;
7452:                 let outcome = match owned.open_fixture(&url, &mut port) {
7453:                     Err(e) => {
7454:                         drop(port.take());
7455:                         let e = open_fault(e);
7456:                         let _cleanup = open_cleanup_scope();
7457:                         Err((e, owned.rollback()))
7458:                     }
7459:                     Ok((x, w, profile, mut info)) => {
7460:                         let check = (|| {
7461:                             watch(&x, w.xid)?;
7462:                             let mut port =
7463:                                 port.ok_or_else(|| Fault::runtime("missing CDP pipe"))?;
7464:                             require_child_room(Duration::from_secs(3))?;
7465:                             info["cdp"] = port.ready(&profile, &x, &w, &url, &title)?;
7466:                             profile.confirm(&x, &w, true)?;
7467:                             authority_live()?;
7468:                             Ok(port)
7469:                         })();
7470:                         match check {
7471:                             Ok(port) => Ok((x, w, info, profile, port)),
7472:                             Err(e) => {
7473:                                 let e = open_fault(e);
7474:                                 let cleanup = cleanup_failed_open(&mut owned, &x, &w, &e);
7475:                                 Err((e, cleanup))
7476:                             }
7477:                         }
7478:                     }
7479:                 };
7480:                 let (x, w, info, profile, port) = match outcome {
7481:                     Ok(opened) => opened,
7482:                     Err((e, Ok(_))) => return Err(e),
7483:                     Err((e, Err(clean))) => {
7484:                         self.keep_custody(id, owned, true, None);
7485:                         return Err(Fault::cleanup(format!("{e}; {clean}")));
7486:                     }
7487:                 };
7488:                 let mut b = Binding::new(x, w, Some(owned));
7489:                 b.visual = Some(Visual {
7490:                     run: run.clone(),
7491:                     publication: None,
7492:                 });
7493:                 b.fixture = Some(Fixture {
7494:                     origin,
7495:                     entry: url,
7496:                     profile,
7497:                     port,
7498:                     document: None,
7499:                 });
7500:                 let out = self.publish(n, b, info, id.clone());
7501:                 if let Err(e) = authority_live().and_then(|()| self.start_run(&run, &id)) {
7502:                     self.close(&id, true, None).map_err(Fault::cleanup)?;
7503:                     return Err(e);
7504:                 }
7505:                 Ok(out)
7506:             }
7507:             OpenProgram(q) => self.open_program(*q),
7508:             FocusProgram {
7509:                 session,
7510:                 host,
7511:                 control_epoch,
7512:             } => {
7513:                 require(host == self.incarnation, "foreign_host")?;
7514:                 self.binding(&session)?.focus_program(control_epoch)
7515:             }
7516:             ProgramWindow { session, frame } => self.binding(&session)?.program_window(&frame),
7517:             ProgramEditable { session, frame } => self.binding(&session)?.program_editable(&frame),
7518:             Issue { session, frame } => self.binding(&session)?.issue(&frame),
7519:             Propose { .. } | Rejoin { .. } => Err(Fault::refuse("proposal_requires_journal")),
7520:             Open { display, seed } => {
7521:                 let n = x11::display_number(&display)?;
7522:                 self.require_display_available(n)?;
7523:                 self.admit_owned()?;
7524:                 require(self.live.len() < 8, "session_limit")?;
7525:                 require(seed.len() <= 4096, "invalid_seed")?;
7526:                 let id = token()?;
7527:                 let mut owned = Owned::new(&self.work, n)?;
7528:                 let opened = owned
7529:                     .open(&seed)
7530:                     .and_then(|(x, w, v)| {
7531:                         watch(&x, w.xid)?;
7532:                         authority_live()?;
7533:                         Ok((x, w, v))
7534:                     })
7535:                     .map_err(open_fault);
7536:                 match opened {
7537:                     Ok((x, w, info)) => {
7538:                         Ok(self.publish(n, Binding::new(x, w, Some(owned)), info, id))
7539:                     }
7540:                     Err(e) => {
7541:                         let _cleanup = open_cleanup_scope();
7542:                         match owned.rollback() {
7543:                             Ok(receipt) => Err(Fault {
7544:                                 detail: receipt.to_string(),
7545:                                 ..e
7546:                             }),
7547:                             Err(clean) => {
7548:                                 self.keep_custody(id, owned, true, None);
7549:                                 Err(Fault::cleanup(clean))
7550:                             }
7551:                         }
7552:                     }
7553:                 }
7554:             }
7555:             Attach {
7556:                 display,
7557:                 xauthority,
7558:                 xid,
7559:                 pid,
7560:                 start_time,
7561:                 browser,
7562:                 ax,
7563:             } => self.attach(
7564:                 Surface {
7565:                     display,
7566:                     xauthority,
7567:                     xid,
7568:                     pid,
7569:                     start_time,
7570:                 },
7571:                 browser,
7572:                 ax,
7573:                 None,
7574:                 None,
7575:             ),
7576:             ProviderAttach(registration) => {
7577:                 use crate::provider::{Adapter, Registration::*};
7578:                 match *registration {
7579:                     X11Atspi {
7580:                         surface,
7581:                         ax,
7582:                         required,
7583:                     } => self.attach(
7584:                         surface,
7585:                         None,
7586:                         Some(Box::new(ax)),
7587:                         Some(Agreement::new(Adapter::X11Atspi, required, false)?),
7588:                         None,
7589:                     ),
7590:                     RemoteViewer {
7591:                         surface,
7592:                         viewer,
7593:                         required,
7594:                     } => self.attach(
7595:                         surface,
7596:                         None,
7597:                         None,
7598:                         Some(Agreement::new(
7599:                             Adapter::RemoteViewer,
7600:                             required,
7601:                             viewer.bridge.is_some(),
7602:                         )?),
7603:                         Some(viewer),
7604:                     ),
7605:                 }
7606:             }
7607:             ViewStatus { session } => {
7608:                 let mut b = self.binding(&session)?;
7609:                 // A program reports the epoch after the focus moves its display has seen; a
7610:                 // refusal here returns on its next operation.
7611:                 if b.program.is_some() {
7612:                     let _ = b.refresh();
7613:                 }
7614:                 let windows = b
7615:                     .dead
7616:                     .program
7617:                     .is_some()
7618:                     .then(|| b.window_status())
7619:                     .transpose()?;
7620:                 let mut status = json!({"host":self.incarnation,"session":session,"holder":b.holder_name(),"control_epoch":b.control,
7621:                  "frames":b.view_releases+u64::from(b.view_credit.is_some()),"charged_bytes":b.view_bytes,
7622:                  "peak_charged_bytes":b.view_peak,"released":b.view_releases});
7623:                 if b.receiver.is_some() {
7624:                     status["receiver"] = b.receiver_status().inspect_err(|_| b.uncertain = true)?;
7625:                 }
7626:                 if b.uncertain && matches!(b.holder, Holder::Ai) {
7627:                     status["input_fenced"] = json!(true);
7628:                 }
7629:                 if let Holder::Human { epoch, .. } = &b.holder {
7630:                     status["human_take_epoch"] = json!(epoch);
7631:                 }
7632:                 if let Some((take, returned)) = b.human_return {
7633:                     status["human_return"] = json!({"take_epoch":take,"control_epoch":returned});
7634:                 }
7635:                 if let Some(provider) = &b.provider {
7636:                     status["provider"] = json!(provider);
7637:                 }
7638:                 if let Some(windows) = windows {
7639:                     status["program_windows"] = windows;
7640:                 }
7641:                 Ok(json_output(status))
7642:             }
7643:             HumanControl { .. } | HumanInput { .. } => {
7644:                 Err(Fault::refuse("invalid_control_channel"))
7645:             }
7646:             ViewCapture { .. }
7647:             | Capture { .. }
7648:             | ObserveProfile { .. }
7649:             | BrowserObserve { .. }
7650:             | BrowserText { .. }
7651:             | ObserveLink { .. }
7652:             | CaptureGuest { .. }
7653:             | ObserveViewerWidget { .. }
7654:             | ObserveCheckbox { .. }
7655:             | GroundPublication { .. }
7656:             | Elements { .. }
7657:             | Storage { .. } => {
7658:                 let (session, kind) = op.observation_kind().unwrap();
7659:                 self.observation(session, kind)?(None)
7660:             }
7661:             Type {
7662:                 session,
7663:                 frame,
7664:                 text,
7665:             } => self.input(&session, &frame, Gesture::Text(text)),
7666:             Key {
7667:                 session,
7668:                 frame,
7669:                 chord,
7670:             } => {
7671:                 if matches!(chord.as_str(), "Up" | "Down") {
7672:                     let mut b = self.binding(&session)?;
7673:                     require(b.receiver.is_some(), "unsupported_chord")?;
7674:                     return b.receiver_key(&frame, chord == "Down");
7675:                 }
7676:                 // Session.key also carries Program window selection over the existing binding.
7677:                 if let Some(index) = chord.strip_prefix("select_window:") {
7678:                     let index = index
7679:                         .parse()
7680:                         .map_err(|_| Fault::refuse("invalid_window_index"))?;
7681:                     return self.binding(&session)?.select_program_window(&frame, index);
7682:                 }
7683:                 if matches!(chord.as_str(), "ctrl+n" | "ctrl+shift+n") {
7684:                     let mut b = self.binding(&session)?;
7685:                     require(b.dead.program.is_some(), "unsupported_chord")?;
7686:                     let keys = if chord == "ctrl+n" {
7687:                         vec![0xffe3, 0x6e]
7688:                     } else {
7689:                         vec![0xffe3, 0xffe1, 0x6e]
7690:                     };
7691:                     let (mut ack, bytes) = b.act(&frame, &Gesture::Chord(keys))?;
7692:                     ack["xid"] = json!(b.w.xid);
7693:                     return Ok((ack, bytes));
7694:                 }
7695:                 require(chord == "ctrl+s", "unsupported_chord")?;
7696:                 self.input(&session, &frame, Gesture::Save)
7697:             }
7698:             Close { .. } | Detach { .. } => unreachable!(),
7699:             Cancel { session, frame } => {
7700:                 let mut b = self.binding(&session)?;
7701:                 if let Some(receiver) = &mut b.receiver {
7702:                     return receiver.cancel(&frame);
7703:                 }
7704:                 require(
7705:                     b.grant.as_ref().is_some_and(|(id, _)| id == &frame),
7706:                     "already_terminal",
7707:                 )?;
7708:                 // Ending one observation does not revoke the session's copied selection.
7709:                 b.revoke_publication();
7710:                 Ok(json_output(json!({"cancelled":frame})))
7711:             }
7712:             Release { .. } => Err(Fault::refuse("invalid_credit_channel")),
7713:         }
7714:     }
7715:     pub(crate) fn observation(
7716:         &self,
7717:         session: String,
7718:         kind: Observation,
7719:     ) -> Result<impl FnOnce(Option<Instant>) -> Result<Output> + use<>> {
7720:         let binding = self
7721:             .live
7722:             .get(&session)
7723:             .map(|e| e.binding.clone())
7724:             .ok_or_else(|| Fault::refuse("retired_session"))?;
7725:         let host = self.incarnation.clone();
7726:         let deadline = AuthorityDeadline::admit(Kind::Ordinary);
7727:         Ok(move |end: Option<Instant>| {
7728:             let deadline = end.map_or(deadline, |end| {
7729:                 deadline.limit(AuthorityDeadline::before_completion(deadline.budget, end))
7730:             });
7731:             let _scope = deadline.enter();
7732:             let mut b = if kind == Observation::View {
7733:                 binding.try_lock().map_err(try_lock_fault)?
7734:             } else {
7735:                 deadline_lock(&binding)?
7736:             };
7737:             authority_live()?;
7738:             if let Observation::ProgramReadback(body) = &kind {
7739:                 // The tagged frame string retains the existing ProgramWindow transport.
7740:                 return b.program_readback(body);
7741:             }
7742:             if let Some(provider) = &b.provider {
7743:                 let capability = match kind {
7744:                     Observation::View | Observation::Frame => Capability::PackedRgb,
7745:                     Observation::Checkbox => Capability::ObserveCheckbox,
7746:                     Observation::Guest => Capability::GuestFrame,
7747:                     Observation::ViewerWidget => Capability::ObserveViewerWidget,
7748:                     _ => return Err(Fault::refuse("unsupported_capability")),
7749:                 };
7750:                 require(provider.allows(capability), "unsupported_capability")?;
7751:                 b.revoke();
7752:             }
7753:             if kind == Observation::View {
7754:                 require(b.view_credit.is_none(), "view_credit_exhausted")?;
7755:                 let out = b.sample(&session, &host, true)?;
7756:                 b.view_bytes = out.1.len();
7757:                 b.view_peak = b.view_peak.max(b.view_bytes);
7758:                 b.view_credit = Some(out.0["frame_id"].as_str().unwrap().into());
7759:                 return Ok(out);
7760:             }
7761:             b.holder.ai()?;
7762:             if let Observation::GroundPublication(id) = &kind {
7763:                 return b.ground_publication(id).map(json_output);
7764:             }
7765:             if let Observation::Fixture(frame, read) = &kind {
7766:                 let view = b.fixture_read(*frame, read)?;
7767:                 authority_live()?;
7768:                 return Ok(json_output(view));
7769:             }
7770:             if let Observation::OwnedBrowser(frame) = &kind {
7771:                 return b.browser_observe(frame).map(json_output);
7772:             }
7773:             if let Observation::BrowserText(frame, container, page) = &kind {
7774:                 return b
7775:                     .browser_text(frame, container.as_deref(), *page)
7776:                     .map(json_output);
7777:             }
7778:             if kind == Observation::Frame {
7779:                 if let Some(ax) = &mut b.ax {
7780:                     ax.revoke();
7781:                 }
7782:                 if b.profile.is_some() {
7783:                     return b.capture(&session, &host);
7784:                 }
7785:                 return b.observe(&session, &host);
7786:             }
7787:             if matches!(kind, Observation::ViewerWidget | Observation::Guest) {
7788:                 require(!b.retired, "retired_session")?;
7789:                 require(!b.uncertain, "delivery_uncertain")?;
7790:                 let viewer = b
7791:                     .viewer
7792:                     .as_ref()
7793:                     .ok_or_else(|| Fault::refuse("viewer_required"))?;
7794:                 if kind == Observation::Guest {
7795:                     require(b.credits.len() < 2, "frame_credit_exhausted")?;
7796:                 }
7797:                 require_child_room(viewer_observe_cap(&viewer.registration))?;
7798:                 let mut published_sequence = None;
7799:                 let result: Result<Output> = (|| {
7800:                     let widget = b.viewer_guard()?;
7801:                     let Binding {
7802:                         w,
7803:                         viewer,
7804:                         sequence,
7805:                         provider,
7806:                         ..
7807:                     } = &mut *b;
7808:                     let viewer = viewer
7809:                         .as_mut()
7810:                         .ok_or_else(|| Fault::refuse("viewer_required"))?;
7811:                     let out = if kind == Observation::Guest {
7812:                         let next = sequence
7813:                             .checked_add(1)
7814:                             .ok_or_else(|| Fault::refuse("sequence_exhausted"))?;
7815:                         require_child_room(Duration::from_secs(3))?;
7816:                         let out = viewer.publish(
7817:                             &session,
7818:                             &host,
7819:                             w,
7820:                             next,
7821:                             provider
7822:                                 .as_ref()
7823:                                 .is_some_and(|p| p.allows(Capability::GuestGesture)),
7824:                         )?;
7825:                         published_sequence = Some(next);
7826:                         out
7827:                     } else {
7828:                         json_output(widget)
7829:                     };
7830:                     b.viewer_guard()?;
7831:                     authority_live()?;
7832:                     if let Some(next) = published_sequence {
7833:                         b.sequence = next;
7834:                         b.credits.insert(out.0["frame_id"].as_str().unwrap().into());
7835:                     }
7836:                     Ok(out)
7837:                 })();
7838:                 if let Err(e) = &result {
7839:                     if e.code != "deadline" {
7840:                         b.retire();
7841:                     } else if published_sequence.is_some() {
7842:                         b.viewer.as_mut().unwrap().revoke();
7843:                     }
7844:                 }
7845:                 return result;
7846:             }
7847:             require(!b.retired, "retired_session")?;
7848:             require(!b.uncertain, "delivery_uncertain")?;
7849:             if kind == Observation::Profile {
7850:                 b.refresh()?;
7851:                 let before = (b.geometry, b.control);
7852:                 let projection = b.project()?;
7853:                 b.refresh()?;
7854:                 same_publication(before, (b.geometry, b.control))?;
7855:                 authority_live()?;
7856:                 return Ok(json_output(projection));
7857:             }
7858:             if kind == Observation::Checkbox {
7859:                 b.refresh()?;
7860:                 let epoch = (b.geometry, b.control);
7861:                 require_child_room(Duration::from_secs(3))?;
7862:                 let Binding { x, w, ax, .. } = &mut *b;
7863:                 let mut view = ax
7864:                     .as_mut()
7865:                     .ok_or_else(|| Fault::refuse("ax_required"))?
7866:                     .observe(x, w, epoch)?;
7867:                 b.refresh()?;
7868:                 if let Err(e) =
7869:                     same_publication(epoch, (b.geometry, b.control)).and_then(|()| authority_live())
7870:                 {
7871:                     b.revoke();
7872:                     return Err(e);
7873:                 }
7874:                 if b.provider
7875:                     .as_ref()
7876:                     .is_some_and(|p| !p.allows(Capability::ToggleWithEffect))
7877:                 {
7878:                     b.revoke();
7879:                     view["target"] = Value::Null;
7880:                     view["element_id"] = Value::Null;
7881:                 }
7882:                 b.grant = view["target"]
7883:                     .as_str()
7884:                     .map(|_| (view["frame"].as_str().unwrap().into(), epoch));
7885:                 return Ok(json_output(view));
7886:             }
7887:             require(b.profile.is_none(), "observation_only")?;
7888:             let Binding { x, w, browser, .. } = &mut *b;
7889:             let browser = browser
7890:                 .as_mut()
7891:                 .ok_or_else(|| Fault::refuse("browser_required"))?;
7892:             require_child_room(Duration::from_secs(2))?;
7893:             let view = browser.observe(x, w)?;
7894:             authority_live()?;
7895:             Ok(json_output(view))
7896:         })
7897:     }
7898:     pub(crate) fn release_credit(
7899:         &self,
7900:         id: &str,
7901:         frame: String,
7902:     ) -> Result<impl FnOnce() -> Result<Output> + use<>> {
7903:         let binding = self
7904:             .live
7905:             .get(id)
7906:             .map(|e| e.binding.clone())
7907:             .ok_or_else(|| Fault::refuse("retired_session"))?;
7908:         Ok(move || {
7909:             let mut b = binding.lock().map_err(Fault::runtime)?;
7910:             if b.view_credit.as_ref() == Some(&frame) {
7911:                 b.view_credit = None;
7912:                 b.view_bytes = 0;
7913:                 b.view_releases += 1;
7914:             } else {
7915:                 release(&mut b.credits, &frame)?;
7916:             }
7917:             if b.provider.is_some() {
7918:                 b.revoke();
7919:             }
7920:             Ok(json_output(json!({"released":frame})))
7921:         })
7922:     }
7923:     fn binding(&self, id: &str) -> Result<AuthorityGuard<'_, Binding>> {
7924:         self.live
7925:             .get(id)
7926:             .ok_or_else(|| Fault::refuse("retired_session"))?
7927:             .binding
7928:             .try_lock()
7929:             .map_err(try_lock_fault)
7930:     }
7931:     pub(crate) fn job(&self, p: &Proposal) -> Job {
7932:         Job {
7933:             ledger: self.ledger.clone(),
7934:             binding: self.live.get(&p.session).map(|e| e.binding.clone()),
7935:             host: self.incarnation.clone(),
7936:             deadline: AuthorityDeadline::admit(Kind::Ordinary),
7937:         }
7938:     }
7939:     fn input(&mut self, s: &str, f: &str, g: Gesture) -> Result<Output> {
7940:         let mut b = self.binding(s)?;
7941:         require(
7942:             b.editor.is_none() && (b.visual.is_none() || b.owned_browser.is_some()),
7943:             "act_requires_proposal",
7944:         )?;
7945:         b.act(f, &g)
7946:     }
7947:     pub fn uncertain(&mut self, session: &str) {
7948:         if let Some(binding) = self.live.get(session)
7949:             && let Ok(mut b) = binding.binding.lock()
7950:         {
7951:             b.uncertain = true;
7952:             b.revoke();
7953:         }
7954:     }
7955:     pub(crate) fn close(&mut self, s: &str, owned: bool, epoch: Option<u64>) -> Result<Output> {
7956:         // Custody recovery and a checked close outlive an ordinary work cutoff.
7957:         // In that case avoid graceful profile notification on the expiring X11 lane.
7958:         let expired = authority_live().is_err();
7959:         let failed_open = open_cleanup_scope();
7960:         let _scope = failed_open
7961:             .is_none()
7962:             .then(|| DeadlineGuard(DEADLINE.replace(None)));
7963:         if let Some(retired) = self.retired.iter().find(|item| item.session == s) {
7964:             require(retired.owned == owned, "wrong_custody")?;
7965:             if let Some(epoch) = epoch {
7966:                 let epoch_at_close = retired
7967:                     .close_epoch
7968:                     .or_else(|| {
7969:                         retired
7970:                             .receipt
7971:                             .as_ref()
7972:                             .ok()?
7973:                             .get("control_epoch")?
7974:                             .as_u64()
7975:                     })
7976:                     .ok_or_else(|| Fault::refuse("retired_session"))?;
7977:                 require(epoch_at_close == epoch, "stale_lease")?;
7978:             }
7979:             return retired.receipt.clone().map(json_output);
7980:         }
7981:         if let Some(pending) = self.pending.get(s) {
7982:             require(owned, "wrong_custody")?;
7983:             if epoch.is_some() {
7984:                 require(pending.close_epoch == epoch, "stale_lease")?;
7985:             }
7986:             let mut pending = self.pending.remove(s).unwrap();
7987:             let receipt = if pending.remove_staging {
7988:                 pending.env.rollback()
7989:             } else {
7990:                 pending.env.close()
7991:             }
7992:             .map_err(Fault::cleanup);
7993:             if receipt.is_err()
7994:                 && self.keep_custody(
7995:                     s.into(),
7996:                     pending.env,
7997:                     pending.remove_staging,
7998:                     pending.close_epoch,
7999:                 )
8000:             {
8001:                 return receipt.map(json_output);
8002:             }
8003:             return self.remember_close(s, true, pending.close_epoch, receipt);
8004:         }
8005:         let entry = self
8006:             .live
8007:             .get(s)
8008:             .ok_or_else(|| Fault::refuse("retired_session"))?;
8009:         require(entry.owned == owned, "wrong_custody")?;
8010:         // Teardown can recover custody from a poisoned binding without reopening it to input.
8011:         let (mut b, poisoned) = match entry.binding.try_lock() {
8012:             Ok(b) => (b, false),
8013:             Err(TryLockError::Poisoned(error)) => (error.into_inner(), true),
8014:             Err(TryLockError::WouldBlock) => return Err(Fault::refuse("session_busy")),
8015:         };
8016:         require(b.owned.is_some() == owned, "wrong_custody")?;
8017:         if let Some(epoch) = epoch {
8018:             let holder = b.holder_name();
8019:             require(
8020:                 (holder == "ai" || (!owned && holder == "fenced")) && b.control == epoch,
8021:                 "stale_lease",
8022:             )?;
8023:         }
8024:         // Keep CDP through live sampling and window notification. EOF then gives
8025:         // Chrome a chance to exit before waiting for profile idle and draining the group.
8026:         let owned_browser = b.owned_browser.take();
8027:         b.retire();
8028:         let fixture = b.fixture.take();
8029:         let view_owner = b.view.owner.take();
8030:         let release_cdp = move || {
8031:             drop(owned_browser);
8032:             drop(fixture);
8033:             drop(view_owner);
8034:         };
8035:         let result = if let Some(mut env) = b.owned.take() {
8036:             // No window is left to ask once a drag has ended its display.
8037:             let silent = expired || b.drag_ended;
8038:             let result = if failed_open.is_some() || poisoned || (silent && env.is_profile()) {
8039:                 release_cdp();
8040:                 env.rollback()
8041:             } else {
8042:                 env.finish_with(&b.x, &b.w, release_cdp)
8043:             };
8044:             result.map_err(|e| (env, e))
8045:         } else {
8046:             release_cdp();
8047:             Ok(json!({"detached":b.w, "control_epoch":b.control}))
8048:         };
8049:         drop(b);
8050:         self.live.remove(s);
8051:         match result {
8052:             Ok(receipt) => self.remember_close(s, owned, epoch, Ok(receipt)),
8053:             Err((env, e)) => {
8054:                 let remove_staging = failed_open.is_some() || env.is_profile() || env.is_program();
8055:                 let fault = Fault::cleanup(e);
8056:                 if self.keep_custody(s.into(), env, remove_staging, epoch) {
8057:                     return Err(fault);
8058:                 }
8059:                 self.remember_close(s, owned, epoch, Err(fault))
8060:             }
8061:         }
8062:     }
8063: 
8064:     fn keep_custody(
8065:         &mut self,
8066:         id: String,
8067:         env: Owned,
8068:         remove_staging: bool,
8069:         close_epoch: Option<u64>,
8070:     ) -> bool {
8071:         if env.has_custody(remove_staging) {
8072:             self.pending.insert(
8073:                 id,
8074:                 Pending {
8075:                     close_epoch,
8076:                     env,
8077:                     remove_staging,
8078:                 },
8079:             );
8080:             return true;
8081:         }
8082:         false
8083:     }
8084: 
8085:     fn remember_close(
8086:         &mut self,
8087:         s: &str,
8088:         owned: bool,
8089:         close_epoch: Option<u64>,
8090:         receipt: Result<Value>,
8091:     ) -> Result<Output> {
8092:         if self.retired.len() == 128 {
8093:             self.retired.pop_front();
8094:         }
8095:         self.retired.push_back(Retired {
8096:             session: s.into(),
8097:             owned,
8098:             close_epoch,
8099:             receipt: receipt.clone(),
8100:         });
8101:         receipt.map(json_output)
8102:     }
8103: 
8104:     fn admit_owned(&mut self) -> Result<()> {
8105:         authority_live()?;
8106:         if self.live.len() + self.pending.len() >= 8 {
8107:             let _ = self.retry_rollback();
8108:         }
8109:         authority_live()?;
8110:         require(self.live.len() + self.pending.len() < 8, "session_limit")
8111:     }
8112: 
8113:     fn retry_rollback(&mut self) -> Result<()> {
8114:         let mut first = None;
8115:         for id in self.pending.keys().cloned().collect::<Vec<_>>() {
8116:             if let Err(e) = self.close(&id, true, None) {
8117:                 first.get_or_insert(e);
8118:             }
8119:         }
8120:         first.map_or(Ok(()), Err)
8121:     }
8122:     pub fn shutdown(&mut self) -> Result<()> {
8123:         let mut first = None;
8124:         let retry = self.retry_rollback();
8125:         for id in self.live.keys().cloned().collect::<Vec<_>>() {
8126:             if let Err(e) = self.close(&id, self.live[&id].owned, None) {
8127:                 first.get_or_insert(e);
8128:             }
8129:         }
8130:         first.map_or(retry, Err)
8131:     }
8132: }
8133: 
8134: pub(crate) enum Gesture {
8135:     /// Editor typing: Ctrl+End, then the text appended at end of document.
8136:     Text(String),
8137:     /// Visual typing at the guest's caret, without moving it first.
8138:     VisualText(String),
8139:     Save,
8140:     Chord(Vec<u32>),
8141:     Click(u16, u16),
8142:     Pointer(PointerAction),
8143:     Copy,
8144:     Paste(String),
8145: }
```
