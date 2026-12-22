# src/authority.rs, lines 3428 to 4130, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
3428:     fn input_custody(&self) -> Result<&ProgramInput> {
3429:         self.holder.ai()?;
3430:         let (p, input) = (|| {
3431:             Some((
3432:                 self.program.as_ref()?,
3433:                 self.dead.program.as_ref()?.input.as_ref()?,
3434:             ))
3435:         })()
3436:         .ok_or_else(|| Fault::refuse("stale_frame"))?;
3437:         let d = deadline_display_lock(&p.display)?;
3438:         d.idle()?;
3439:         require(d.revision == input.revision, "custody_unavailable")?;
3440:         require(!input.foreign, "foreign_focus")?;
3441:         Ok(input)
3442:     }
3443: 
3444:     /// Prove the window that the last checked input left active in this Program. Nothing is sent.
3445:     /// Two frames at one epoch show that its mapping and layout have settled.
3446:     fn changed_window(&mut self, until: Instant) -> Result<Frame> {
3447:         self.input_custody()?;
3448:         let mut settled: Option<Frame> = None;
3449:         loop {
3450:             authority_live()?;
3451:             let next = self.active_window();
3452:             // No settlement probe may export an input grant.
3453:             self.grant.take();
3454:             settled = match (settled, next) {
3455:                 (Some(old), Ok(f))
3456:                     if (old.xid, old.geometry_epoch, old.control_epoch)
3457:                         == (f.xid, f.geometry_epoch, f.control_epoch) =>
3458:                 {
3459:                     return Ok(f);
3460:                 }
3461:                 (_, Ok(f)) => Some(f),
3462:                 (_, Err(e)) if window_moved(&e) => None,
3463:                 (_, Err(e)) => return Err(e),
3464:             };
3465:             // A Program that left the display opens no other window.
3466:             let program = self.program.as_ref().unwrap();
3467:             let running = !owners(&self.x, |pid| program.owned(pid))?.is_empty();
3468:             require(running && settle_retry(until)?, "unjoined_effect")?;
3469:         }
3470:     }
3471: 
3472:     fn active_window(&mut self) -> Result<Frame> {
3473:         self.refresh()?;
3474:         let input = self.input_custody()?;
3475:         let ([session, host, _], next) = (input.issued.clone(), input.next);
3476:         let (x, windows) = (&self.x, self.dead.program.as_ref().unwrap());
3477:         let opened = |id| windows.live.get(id).filter(|(index, _)| *index >= next);
3478:         // Without a window manager a new window can open above the one that keeps the focus.
3479:         let stack = x.query_tree(x11::root(x))?.reply()?.children;
3480:         if let Some((index, _)) = stack.iter().rev().find_map(opened)
3481:             && (opened(&self.w.xid).is_none() || x11::unobscured(x, &self.w).is_err())
3482:         {
3483:             self.refresh_program_windows(Some((*index, None)))?;
3484:             self.revoke();
3485:         }
3486:         let (meta, _) = self.capture_frame(&session, &host, false)?;
3487:         release(&mut self.credits, meta["frame_id"].as_str().unwrap())?;
3488:         let f: Frame = serde_json::from_value(meta)?;
3489:         let input = self.input_custody()?;
3490:         if f.xid == input.receiver {
3491:             // The window that received the input joins only by its own finished keyboard grabs,
3492:             // and only when no other window took its place meanwhile.
3493:             let lingered = input.acknowledged.elapsed() >= WINDOW_LINGER;
3494:             require(input.grabbed || !lingered, "program_window_unchanged")?;
3495:             require(
3496:                 lingered && !input.held && f.control_epoch == input.control,
3497:                 "unjoined_effect",
3498:             )?;
3499:         }
3500:         // A grab that is still held would take the next input away from this window.
3501:         let (main, x) = (self.main(), &self.x);
3502:         x11::grabbed(x, || {
3503:             let probe = x11::input_idle(x, x11::focus(x, f.xid)?)?;
3504:             drain_observing(
3505:                 x,
3506:                 main,
3507:                 (&mut self.geometry, &mut self.control, &mut self.dead),
3508:                 |event| !own_probe(event, &probe),
3509:             )
3510:         })?;
3511:         require(
3512:             (f.geometry_epoch, f.control_epoch) == (self.geometry, self.control),
3513:             "unjoined_effect",
3514:         )?;
3515:         self.input_custody()?;
3516:         Ok(f)
3517:     }
3518: 
3519:     /// Join again, under the custody of its checked ACK, the window that an input left active.
3520:     fn input_window(&mut self, frame: &str) -> Result<Output> {
3521:         require(!self.uncertain, "delivery_uncertain")?;
3522:         require(self.input_custody()?.issued[2] == frame, "stale_frame")?;
3523:         let after = self.changed_window(Instant::now() + WINDOW_CHANGE_ROOM)?;
3524:         Ok(json_output(json!({"frame_id":frame,"after":after})))
3525:     }
3526: 
3527:     fn window_status(&mut self) -> Result<Value> {
3528:         let p = self.program.as_ref().unwrap();
3529:         let x = &self.x;
3530:         let owned = owners(x, |pid| p.owned(pid))?;
3531:         x11::grabbed(x, || {
3532:             drain_events(
3533:                 x,
3534:                 p.main.xid,
3535:                 (&mut self.geometry, &mut self.control, &mut self.dead),
3536:                 None,
3537:             )?;
3538:             let windows = self.dead.program.as_ref().unwrap();
3539:             let focused = p.focused(x, |pid| owned.contains_key(&pid)).is_ok();
3540:             let mut rows = Vec::new();
3541:             for (&id, (index, known)) in &windows.live {
3542:                 if windows.base(x, id)?.is_none() {
3543:                     continue;
3544:                 }
3545:                 let Ok(window) = owned_drawable(x, id, &owned) else {
3546:                     continue;
3547:                 };
3548:                 if same_target(&window, known).is_err() {
3549:                     continue;
3550:                 }
3551:                 rows.push((*index, json!({
3552:                     "index":index,"title":x11::title(x, id)?.chars().take(80).collect::<String>(),
3553:                     "focused":focused && p.path.first().is_some_and(|entry| entry.0 == id),
3554:                 })));
3555:             }
3556:             rows.sort_unstable_by_key(|(index, _)| *index);
3557:             let mut status = json!({
3558:                 "windows":rows.into_iter().map(|(_, row)| row).collect::<Vec<_>>(),
3559:                 "root":drawable_identity(&p.main),
3560:             });
3561:             if windows.current_startup(x, &self.w, &owned)?.is_some() {
3562:                 status["startup_dialog"] = drawable_identity(&self.w);
3563:             }
3564:             Ok(status)
3565:         })
3566:     }
3567:     fn viewer_guard(&mut self) -> Result<Value> {
3568:         self.refresh()?;
3569:         let viewer = self
3570:             .viewer
3571:             .as_ref()
3572:             .ok_or_else(|| Fault::refuse("viewer_required"))?;
3573:         require(
3574:             viewer.epoch == (self.geometry, self.control),
3575:             "viewer_geometry_changed",
3576:         )?;
3577:         require_child_room(viewer_observe_cap(&viewer.registration))?;
3578:         viewer.observe(&self.x, &self.w)
3579:     }
3580:     fn project(&self) -> Result<Value> {
3581:         self.view.read(
3582:             self.profile
3583:                 .as_ref()
3584:                 .ok_or_else(|| Fault::refuse("profile_required"))?,
3585:             &self.x,
3586:             &self.w,
3587:         )
3588:     }
3589: 
3590:     fn browser_publication(&mut self, id: &str) -> Result<()> {
3591:         require(!self.retired, "retired_session")?;
3592:         require(self.owned_browser.is_some(), "owned_browser_required")?;
3593:         self.holder.ai()?;
3594:         require(!self.uncertain, "delivery_uncertain")?;
3595:         self.owned.as_ref().unwrap().check_profile_roots()?;
3596:         self.refresh()?;
3597:         require(
3598:             self.grant.as_ref().is_some_and(|(frame, epoch)| {
3599:                 frame == id && *epoch == (self.geometry, self.control)
3600:             }) && self.credits.contains(id),
3601:             "stale_frame",
3602:         )
3603:     }
3604: 
3605:     fn browser_observe(&mut self, id: &str) -> Result<Value> {
3606:         self.browser_publication(id)?;
3607:         let b = self.owned_browser.as_mut().unwrap();
3608:         let at = b
3609:             .publication
3610:             .as_mut()
3611:             .filter(|at| at.frame == id)
3612:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
3613:         owned_cdp_deadline(&mut b.port)?;
3614:         let surface = (&b.profile, self.x.as_ref(), &self.w);
3615:         if let Some(dialog) = &at.dialog {
3616:             require(
3617:                 b.port.check_owned_dialog(surface, &at.document)?.as_ref() == Some(dialog),
3618:                 "stale_browser_target",
3619:             )?;
3620:             let projection = json!({
3621:                 "publication":id,"sequence":self.sequence,"document_id":at.document_id,
3622:                 "modal":true,"limitations":["js_dialog_open"],
3623:                 "targets":[{
3624:                     "id":dialog.target(id),"role":"dialog","name":dialog.kind(),
3625:                     "box":[0,0,self.w.width,self.w.height],"enabled":true,
3626:                     "focused":true,"editable":false,"actions":if b.key { vec!["key"] } else { vec![] }
3627:                 }]
3628:             });
3629:             at.dialog_observed = true;
3630:             self.browser_publication(id)?;
3631:             authority_live()?;
3632:             return Ok(projection);
3633:         }
3634:         b.port
3635:             .check_owned_document(&b.profile, &self.x, &self.w, &at.document)?;
3636:         let fields = if at.document.tab_selected {
3637:             b.port
3638:                 .owned_fields(&at.document, &self.w, id, self.sequence)?
3639:         } else {
3640:             Vec::new()
3641:         };
3642:         b.port
3643:             .check_owned_document(&b.profile, &self.x, &self.w, &at.document)?;
3644:         require(
3645:             at.fields.as_ref().is_none_or(|old| old == &fields),
3646:             "stale_browser_target",
3647:         )?;
3648:         let targets = fields
3649:             .iter()
3650:             .map(|field| {
3651:                 let mut row = field.row.clone();
3652:                 let covered = at
3653:                     .popups
3654:                     .iter()
3655:                     .any(|&rect| x11::covers(rect, field.center()));
3656:                 row["actions"] = json!(browser_actions(
3657:                     b.click && !covered,
3658:                     b.type_text,
3659:                     b.key,
3660:                     field
3661:                 ));
3662:                 row
3663:             })
3664:             .collect::<Vec<_>>();
3665:         let mut focused = fields.iter().filter(|field| field.row["focused"] == true);
3666:         let text_receiver = focused
3667:             .next()
3668:             .filter(|field| {
3669:                 b.type_text
3670:                     && focused.next().is_none()
3671:                     && !at
3672:                         .popups
3673:                         .iter()
3674:                         .any(|&rect| x11::covers(rect, field.center()))
3675:             })
3676:             .and_then(BrowserField::text_receiver);
3677:         at.fields = Some(fields);
3678:         let document_id = at.document_id.clone();
3679:         let clear_surface = at.popups.is_empty()
3680:             && x11::grabbed(&self.x, || x11::browser_surface(&self.x, &self.w))
3681:                 .is_ok_and(|popups| popups.is_empty());
3682:         let clipboard_receiver = b.key && clear_surface && text_receiver.is_some();
3683:         let handoff = at.document.handoff_eligible()
3684:             && at.world_revision == b.port.owned_world_revision()
3685:             && clear_surface;
3686:         // Layout boxes can precede document or canvas paint. Visual readiness
3687:         // follows the captured frame independently of the semantic inventory.
3688:         let current = at.world_revision == b.port.owned_world_revision();
3689:         let paint_pending = current && at.paint_pending;
3690:         let first_paint_pending = current && targets.is_empty() && at.first_paint_pending;
3691:         let (mut projection, offer) = b.port.tab_projection(
3692:             &at.document,
3693:             b.key && clear_surface,
3694:             b.type_text && clear_surface,
3695:         );
3696:         require(
3697:             at.tab_offer.as_ref().is_none_or(|old| old == &offer),
3698:             "rotated_document",
3699:         )?;
3700:         at.tab_offer = Some(offer);
3701:         self.browser_publication(id)?;
3702:         authority_live()?;
3703:         // Join the existing credit without offering another credit on this reply.
3704:         projection["publication"] = json!(id);
3705:         projection["sequence"] = json!(self.sequence);
3706:         projection["document_id"] = json!(document_id);
3707:         projection["targets"] = json!(targets);
3708:         if let Some(receiver) = text_receiver {
3709:             projection["text_receiver"] = json!(receiver);
3710:         }
3711:         if clipboard_receiver {
3712:             projection["clipboard_receiver"] = json!(true);
3713:         }
3714:         projection["handoff"] = json!(handoff);
3715:         if first_paint_pending {
3716:             projection["first_paint_pending"] = json!(true);
3717:         }
3718:         if paint_pending {
3719:             projection["paint_pending"] = json!(true);
3720:         }
3721:         Ok(projection)
3722:     }
3723: 
3724:     /// Read text of the document behind this publication. The view keeps its credit and grant.
3725:     fn browser_text(&mut self, id: &str, container: Option<&str>, page: usize) -> Result<Value> {
3726:         self.browser_publication(id)?;
3727:         let b = self.owned_browser.as_mut().unwrap();
3728:         let at = b
3729:             .publication
3730:             .as_ref()
3731:             .filter(|at| at.frame == id)
3732:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
3733:         require(at.dialog.is_none(), "js_dialog_open")?;
3734:         let field = container
3735:             .map(|id| {
3736:                 at.fields
3737:                     .iter()
3738:                     .flatten()
3739:                     .find(|field| field.row["id"] == id)
3740:             })
3741:             .map(|field| field.ok_or_else(|| Fault::refuse("stale_browser_target")))
3742:             .transpose()?;
3743:         require(at.document.tab_selected, "stale_browser_target")?;
3744:         owned_cdp_deadline(&mut b.port)?;
3745:         b.port
3746:             .check_owned_document(&b.profile, &self.x, &self.w, &at.document)?;
3747:         let text = b.port.container_text(&at.document, field, page)?;
3748:         b.port
3749:             .check_owned_document(&b.profile, &self.x, &self.w, &at.document)?;
3750:         self.browser_publication(id)?;
3751:         authority_live()?;
3752:         Ok(text)
3753:     }
3754: 
3755:     fn browser_input(&mut self, id: &str, input: BrowserInput) -> Result<Output> {
3756:         self.browser_input_checked(id, input, None)
3757:     }
3758: 
3759:     fn browser_input_checked(
3760:         &mut self,
3761:         id: &str,
3762:         input: BrowserInput,
3763:         mut press: Option<run_executor::BrowserPress<'_, '_>>,
3764:     ) -> Result<Output> {
3765:         let entry = Instant::now();
3766:         self.raster_history = RasterHistory::default();
3767:         self.browser_publication(id)?;
3768:         self.owned.as_mut().unwrap().sample_source_access();
3769:         let b = self.owned_browser.as_ref().unwrap();
3770:         let at = b
3771:             .publication
3772:             .as_ref()
3773:             .filter(|at| at.frame == id)
3774:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
3775:         let tab = matches!(
3776:             input,
3777:             BrowserInput::TabKey { .. } | BrowserInput::TabUrl { .. }
3778:         );
3779:         let modal_key = if let Some(dialog) = &at.dialog {
3780:             require(
3781:                 at.dialog_observed && dialog.target(id) == input.target(),
3782:                 "stale_browser_target",
3783:             )?;
3784:             require(b.key, "unsupported_capability")?;
3785:             Some(match &input {
3786:                 BrowserInput::Key { keysym, .. }
3787:                     if keysym.eq_ignore_ascii_case("return")
3788:                         || keysym.eq_ignore_ascii_case("enter") =>
3789:                 {
3790:                     true
3791:                 }
3792:                 BrowserInput::Key { keysym, .. } if keysym.eq_ignore_ascii_case("escape") => false,
3793:                 _ => return Err(Fault::refuse("unsupported_capability")),
3794:             })
3795:         } else {
3796:             None
3797:         };
3798:         let field = if tab || modal_key.is_some() {
3799:             None
3800:         } else {
3801:             Some(at.field(input.target())?)
3802:         };
3803:         let room = modal_key.map_or_else(|| browser_input_cap(&input, field), |_| Duration::ZERO);
3804:         require_child_room(room)?;
3805:         let epoch = (self.geometry, self.control);
3806:         let next = self
3807:             .control
3808:             .checked_add(1)
3809:             .ok_or_else(|| Fault::refuse("epoch_exhausted"))?;
3810:         self.grant.take();
3811:         let mut attempted = false;
3812:         let click = matches!(input, BrowserInput::Click { .. });
3813:         let clipboard = input.clipboard_action();
3814:         let mut phase = "pre_doc";
3815:         let mut reresolved = false;
3816:         // Passive facts of a legacy click for the private V1 observer. The
3817:         // run's checked press proves its own visible effect.
3818:         let mut feedback = None;
3819:         let result = timed("cdp", || -> Result<Output> {
3820:             let b = self.owned_browser.as_mut().unwrap();
3821:             let at = b
3822:                 .publication
3823:                 .take()
3824:                 .filter(|at| at.frame == id)
3825:                 .ok_or_else(|| Fault::refuse("stale_frame"))?;
3826:             if click {
3827:                 let child = DEADLINE.get().and_then(|deadline| deadline.child_end);
3828:                 b.port.start_click_trace(entry, child, press.is_none());
3829:             }
3830:             owned_cdp_deadline(&mut b.port)?;
3831:             b.port.trace_click_cutoff();
3832:             let surface = (&b.profile, self.x.as_ref(), &self.w);
3833:             let (mut effect, successor) = if let Some(accept) = modal_key {
3834:                 let effect = b.port.owned_dialog_input(
3835:                     surface,
3836:                     &at.document,
3837:                     at.dialog.as_ref().expect("published dialog"),
3838:                     accept,
3839:                     &mut attempted,
3840:                 )?;
3841:                 (effect, None)
3842:             } else if tab {
3843:                 require(input.target() == at.document_id, "stale_target")?;
3844:                 let offer = at
3845:                     .tab_offer
3846:                     .as_ref()
3847:                     .ok_or_else(|| Fault::refuse("unsupported_capability"))?;
3848:                 let (effect, successor) =
3849:                     b.port
3850:                         .owned_tab_input(surface, &at.document, offer, &input, &mut attempted)?;
3851:                 (effect, Some(successor))
3852:             } else {
3853:                 b.port
3854:                     .check_owned_document(surface.0, surface.1, surface.2, &at.document)?;
3855:                 b.port.trace_click_phase("document_ms");
3856:                 phase = "pre_project";
3857:                 require(at.document.tab_selected, "unsupported_capability")?;
3858:                 let (can_click, can_type, can_key) = (b.click, b.type_text, b.key);
3859:                 let admit = |field: &BrowserField| {
3860:                     if clipboard.is_some() {
3861:                         return require(
3862:                             can_key
3863:                                 && at.popups.is_empty()
3864:                                 && field.text_receiver().is_some()
3865:                                 && field.row["focused"] == true,
3866:                             "clipboard_receiver_unproved",
3867:                         );
3868:                     }
3869:                     require(
3870:                         input.kind() != "click"
3871:                             || !at
3872:                                 .popups
3873:                                 .iter()
3874:                                 .any(|&rect| x11::covers(rect, field.center())),
3875:                         "stale_browser_target",
3876:                     )?;
3877:                     require(
3878:                         browser_actions(can_click, can_type, can_key, field)
3879:                             .contains(&input.kind()),
3880:                         "unsupported_capability",
3881:                     )
3882:                 };
3883:                 admit(at.field(input.target())?)?;
3884:                 // A page can re-render the published node on focus, input or an
3885:                 // unrelated mutation. Bind its current stable-identity node, then
3886:                 // re-prove that node below before anything is sent.
3887:                 let (field, replaced) = b.port.current_field(
3888:                     &at.document,
3889:                     &self.w,
3890:                     id,
3891:                     self.sequence,
3892:                     at.field(input.target())?,
3893:                 )?;
3894:                 require(clipboard.is_none() || !replaced, "stale_browser_target")?;
3895:                 admit(&field)?;
3896:                 let field = &field;
3897:                 reresolved = replaced;
3898:                 b.port.trace_click_phase("projection_ms");
3899:                 if click {
3900:                     x11::grabbed(&self.x, || {
3901:                         let popups = x11::browser_surface(&self.x, &self.w)?;
3902:                         require(
3903:                             !popups.iter().any(|&rect| x11::covers(rect, field.center())),
3904:                             "stale_browser_target",
3905:                         )?;
3906:                         if press.is_none() {
3907:                             feedback = crate::cdp::ClickFeedback::for_field(
3908:                                 &self.x, &self.w, field, &popups,
3909:                             );
3910:                         }
3911:                         Ok(())
3912:                     })?;
3913:                     b.port.trace_click_phase("surface_ms");
3914:                     phase = "pre_hover";
3915:                     // OwnedBrowser is admitted only by open_owned_browser with Placement::New.
3916:                     b.port.trace_click_phase("hover_ms");
3917:                     timed_proposal_hover(press.is_none(), || {
3918:                         b.port.hover_control(&at.document, &self.w, field, || {
3919:                             if let Some(press) = &mut press {
3920:                                 press.check()?;
3921:                             }
3922:                             let motion = hover_browser_field(&self.x, &self.w, field)?;
3923:                             if let Some(press) = &mut press {
3924:                                 press.moved();
3925:                             }
3926:                             Ok(motion)
3927:                         })
3928:                     })?;
3929:                     phase = "pre_reproject";
3930:                     owned_cdp_deadline(&mut b.port)?;
3931:                     let after = b
3932:                         .port
3933:                         .owned_fields(&at.document, &self.w, id, self.sequence)?;
3934:                     require(
3935:                         crate::cdp::hovered_control(field, &after),
3936:                         "stale_browser_target",
3937:                     )?;
3938:                 }
3939:                 phase = "pre_input";
3940:                 if let Some(press) = &mut press {
3941:                     press.before_send(&self.x, &self.w)?;
3942:                 }
3943:                 let delivered = match &mut feedback {
3944:                     Some(feedback) => b.port.owned_click_observed(
3945:                         surface,
3946:                         &at.document,
3947:                         field,
3948:                         &input,
3949:                         next,
3950:                         &mut attempted,
3951:                         feedback,
3952:                     ),
3953:                     None => b.port.owned_input(
3954:                         surface,
3955:                         &at.document,
3956:                         field,
3957:                         &input,
3958:                         next,
3959:                         &mut attempted,
3960:                     ),
3961:                 };
3962:                 match delivered {
3963:                     Err(error) if attempted && error.code == "js_dialog_open" => {
3964:                         phase = "post_dialog";
3965:                         (b.port.dialog_opened(&at.document)?, None)
3966:                     }
3967:                     result => result?,
3968:                 }
3969:             };
3970:             phase = "post_epoch";
3971:             if reresolved && effect.is_object() {
3972:                 effect["reresolved"] = json!(true);
3973:             }
3974:             if let Some(successor) = successor {
3975:                 let after_id = b.document_id(&successor)?;
3976:                 require(after_id != at.document_id, "rotated_document")?;
3977:                 effect["before_document_id"] = json!(at.document_id);
3978:                 effect["after_document_id"] = json!(after_id);
3979:             }
3980:             if clipboard.is_some() || effect["kind"] == "field_key" {
3981:                 effect["document_id"] = json!(at.document_id);
3982:             }
3983:             self.refresh()?;
3984:             require((self.geometry, self.control) == epoch, "stale_frame")?;
3985:             authority_live()?;
3986:             self.control = next;
3987:             // Only the issued node newly focused by this acknowledged click
3988:             // carries the local facts. They ride beside the effect and never
3989:             // change it.
3990:             let facts = (effect == json!({"kind":"focused_control"}))
3991:                 .then(|| feedback.as_ref()?.evidence())
3992:                 .flatten();
3993:             let mut reply = json!({"frame_id":id,"sequence":self.sequence,"target":input.target(),
3994:                        "control_epoch":next,"effect":effect});
3995:             if let Some(facts) = facts {
3996:                 reply["feedback"] = facts;
3997:                 bound_click_feedback(&mut reply);
3998:             }
3999:             Ok(json_output(reply))
4000:         });
4001:         if click {
4002:             self.owned_browser
4003:                 .as_mut()
4004:                 .unwrap()
4005:                 .port
4006:                 .finish_click_trace();
4007:         }
4008:         self.finish_browser_input(result, attempted, click, phase)
4009:     }
4010: 
4011:     fn finish_browser_input(
4012:         &mut self,
4013:         result: Result<Output>,
4014:         attempted: bool,
4015:         click: bool,
4016:         phase: &str,
4017:     ) -> Result<Output> {
4018:         if attempted && let Err(error) = &result {
4019:             self.uncertain = true;
4020:             self.revoke();
4021:             let mut fault = Fault::refuse("delivery_uncertain");
4022:             if click {
4023:                 fault.detail.clone_from(&error.code);
4024:                 // Dispatch sets the press/release phase itself. A bare RPC
4025:                 // failure after an attempted input can never be pre-press.
4026:                 let phase = if phase.starts_with("pre_") {
4027:                     "post_input"
4028:                 } else {
4029:                     phase
4030:                 };
4031:                 let traced = click_fault(phase, error.clone()).detail;
4032:                 if traced.len() <= 64 && !traced.starts_with(&format!("{}_pre_", error.code)) {
4033:                     fault.detail = traced;
4034:                 }
4035:             }
4036:             return Err(fault);
4037:         }
4038:         result.map_err(|mut fault| {
4039:             if fault.rc == 2
4040:                 && matches!(
4041:                     fault.code.as_str(),
4042:                     "unproved_browser_popup" | "browser_tooltip_overlap" | "js_dialog_open"
4043:                 )
4044:             {
4045:                 fault.detail = format!("{}_pre_input", fault.code);
4046:                 fault
4047:             } else if click {
4048:                 click_fault(phase, fault)
4049:             } else {
4050:                 fault
4051:             }
4052:         })
4053:     }
4054:     /// Read the fixture entry for the current visual publication; it issues no credit or grant.
4055:     fn fixture_read(&mut self, frame: u64, read: &FixtureRead) -> Result<Value> {
4056:         require_child_room(Duration::from_secs(2))?;
4057:         require(!self.retired, "retired_session")?;
4058:         require(!self.uncertain, "delivery_uncertain")?;
4059:         self.refresh()?;
4060:         let epoch = (self.geometry, self.control);
4061:         let Binding {
4062:             x,
4063:             w,
4064:             visual,
4065:             fixture,
4066:             ..
4067:         } = &mut *self;
4068:         let f = fixture
4069:             .as_mut()
4070:             .ok_or_else(|| Fault::refuse("fixture_required"))?;
4071:         let published = visual
4072:             .as_ref()
4073:             .and_then(|v| v.publication.as_ref())
4074:             .map(|(p, _, _)| (p.sequence, (p.geometry_epoch, p.control_epoch)));
4075:         require(
4076:             published.is_some_and(|(sequence, _)| sequence == frame) && f.document.is_some(),
4077:             "stale_frame",
4078:         )?;
4079:         require(
4080:             published.is_some_and(|(_, at)| at == epoch),
4081:             "geometry_changed",
4082:         )?;
4083:         let (proof, out) = match read {
4084:             FixtureRead::Elements {
4085:                 text_of,
4086:                 text_container,
4087:             } => f.port.elements(
4088:                 &f.profile,
4089:                 x,
4090:                 w,
4091:                 &f.entry,
4092:                 frame,
4093:                 (text_of.as_deref(), text_container.as_deref()),
4094:             )?,
4095:             FixtureRead::Storage { key } => {
4096:                 f.port
4097:                     .storage(&f.profile, x, w, (&f.entry, &f.origin), frame, key)?
4098:             }
4099:         };
4100:         require(f.document == Some(loaded(&proof)), "rotated_document")?;
4101:         self.refresh()?;
4102:         require((self.geometry, self.control) == epoch, "geometry_changed")?;
4103:         Ok(out)
4104:     }
4105:     fn capture(&mut self, session: &str, host: &str) -> Result<Output> {
4106:         self.capture_frame(session, host, true)
4107:     }
4108:     fn capture_frame(
4109:         &mut self,
4110:         session: &str,
4111:         host: &str,
4112:         read_program_ax: bool,
4113:     ) -> Result<Output> {
4114:         require(self.credits.len() < 2, "frame_credit_exhausted")?;
4115:         // A settlement poll without room for AX leaves the last joined frame intact.
4116:         if read_program_ax && self.visual.is_none() && self.program_edit.is_some() {
4117:             require(
4118:                 DEADLINE.get().is_none_or(|parent| {
4119:                     parent.end().saturating_duration_since(Instant::now())
4120:                         > PROGRAM_POST_PROBE_RESERVE
4121:                 }),
4122:                 CHILD_DEADLINE,
4123:             )?;
4124:         }
4125:         let out = self.sample_with_ax(session, host, false, read_program_ax)?;
4126:         self.credits
4127:             .insert(out.0["frame_id"].as_str().unwrap().into());
4128:         Ok(out)
4129:     }
4130:     /// Read the current owned publication without taking a frame credit or an input grant.
```
