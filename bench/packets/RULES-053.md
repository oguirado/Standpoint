# standpoint/coordinator.py, lines 3496 to 4039, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/coordinator.py

```text
3496:     def open(self, request):
3497:         args = request["args"]
3498:         self.kind = args["launch"]["kind"]
3499:         self.ready_views = "ready_include" in args
3500:         if self.stopping.is_set():
3501:             self.state = "CLOSED"
3502:             if isinstance(self.requests, _TransportJournal):
3503:                 self.requests.retire_session(self.open_request_id, input_uncertain=False)
3504:             return Outcome(False, "CANCELLED")
3505:         try:
3506:             self.allocation = self.allocate(args["launch"])
3507:             if self.kind == "receiver":
3508:                 self.session = self.allocation.open()
3509:             elif self.kind == "program":
3510:                 self.session, self.program_image = open_program(self.allocation, args["launch"]["argv"])
3511:             elif self.kind == "browser":
3512:                 self.session, self.browser = open_browser(self.allocation, args["launch"])
3513:             else:
3514:                 self.session = self._open_vm(request)
3515:             status = self._status()
3516:             require(status["holder"] == "ai", "native custody is not held by the agent")
3517:             require(not self.stopping.is_set(), "transport closed during open")
3518:             self.lease = ControlLease(self.identity, status["host"], self.allocation.display_endpoint,
3519:                                       status["control_epoch"], self.principal.agent_instance, self.principal.caller,
3520:                                       1, status["host"])
3521:             with _dispatch_span("open_readiness", enabled=self.kind == "program"):
3522:                 ax, limitation = self._program_open_readiness(request)
3523:             start_viewer = getattr(self.allocation, "start_viewer", None)
3524:             if self.kind in {"program", "browser"} and start_viewer is not None:
3525:                 start_viewer()
3526:             require(not self.stopping.is_set(), "transport closed during open")
3527:         except Exception as error:
3528:             code = error.code if isinstance(error, LaunchUnavailable) else "LAUNCH_FAILED"
3529:             prerequisite = error.__cause__ if isinstance(error, LaunchUnavailable) and error.__cause__ else error
3530:             exhausted = isinstance(prerequisite, DisplayRangeExhausted)
3531:             native_program = _native_open_attempt(prerequisite, "program_open")
3532:             if "child_stderr_tail" in native_program and self.kind in {"browser", "program"}:
3533:                 # The resident returns this structured fault after Program rollback.
3534:                 # A rollback failure replaces it with a cleanup fault.
3535:                 attempt = getattr(self.allocation, "receipt", {}).get("open_attempt")
3536:                 if attempt:
3537:                     attempt["outcome"] = "refused"
3538:             if self.kind == "receiver":
3539:                 code, detail = "REFUSED", None
3540:             elif isinstance(prerequisite, LaunchPrerequisiteError):
3541:                 code = prerequisite.code or code
3542:                 detail = dict(prerequisite.error_detail)
3543:                 if not detail.get("next_action"):
3544:                     detail["next_action"] = _launch_recovery(detail["reason"]) or _launch_recovery(code) or "inspect_session"
3545:                 _record_open_attempt(self.allocation, prerequisite, detail, {})
3546:             elif exhausted:
3547:                 reason = _DISPLAY_OPEN_REASONS[prerequisite.code]
3548:                 detail = {"stage": "display_reservation", "reason": reason, "next_action": _launch_recovery(reason)}
3549:                 _record_open_attempt(self.allocation, prerequisite, detail, {})
3550:             elif self.kind == "browser":
3551:                 detail = _browser_open_failure(self.allocation, args["launch"], error)
3552:             elif self.kind == "program":
3553:                 raw = getattr(prerequisite, "code", None)
3554:                 fallback = code.lower()
3555:                 if isinstance(prerequisite, NativeRuntimeError) and isinstance(raw, str):
3556:                     raw = raw.lower()
3557:                     fallback = _reason(raw, fallback)
3558:                 reason = _launch_reason(native_program, _launch_reason({"reason": raw}, fallback))
3559:                 stage = "program_open"
3560:                 if not native_program and isinstance(raw, str) and raw in _DISPLAY_OPEN_REASONS:
3561:                     stage, reason = "display_reservation", _DISPLAY_OPEN_REASONS[raw]
3562:                 detail = {"stage": stage, "reason": reason,
3563:                           "next_action": _launch_recovery(reason) or _launch_recovery(code) or "inspect_session"}
3564:                 host = getattr(self.allocation, "resources", {}).get("host")
3565:                 if host is not None and "incarnation" not in host:
3566:                     detail.update(stage="resident_start", exit_status=host.get("returncode"))
3567:                     detail.update(_resident_log_fields(self.allocation))
3568:                 if native_program:
3569:                     exit_status = native_program.get("exit_status")
3570:                     detail["exit_status"] = exit_status if type(exit_status) is int else None
3571:                     detail.update(_launch_stderr_fields(native_program, reason))
3572:                     detail.update(_program_candidate(native_program))
3573:                 _record_open_attempt(self.allocation, prerequisite, detail, native_program)
3574:             else:
3575:                 detail = getattr(error, "error_detail", None)
3576:                 if detail is None:
3577:                     code = "VM_IDENTITY_UNPROVED"
3578:                 detail = _vm_open_failure(self.allocation, prerequisite, detail, code)
3579:             cleaned = self.close()
3580:             if not cleaned.ok:
3581:                 return replace(cleaned, error_detail=detail)
3582:             if self.stopping.is_set():
3583:                 return Outcome(False, "CANCELLED", error_detail=detail)
3584:             if exhausted:
3585:                 return _capacity_hold(detail["stage"], detail["reason"])
3586:             return Outcome(False, code, error_detail=detail)
3587:         self.state = "AGENT"
3588:         context = _context(self.lease)
3589:         profile = self.browser.profile if self.browser else {}
3590:         if self.kind == "receiver":
3591:             profile = {"receiver": self.public_receiver(status)}
3592:         if self.kind == "program":
3593:             native_windows = status.get("program_windows")
3594:             profile = ax if native_windows is None else ax | {"windows": native_windows["windows"]}
3595:         if limitation is not None:
3596:             self.ready_views = True
3597:             profile = profile | {"limitations": [limitation]}
3598:         if self.kind == "vm":
3599:             profile = {"vm_binding": self.allocation.vm_binding}
3600:         opened = Outcome(True, "OK", {"schema": SESSION, **context, "context": context,
3601:                                       "state": "VISUAL_ONLY" if limitation else self.state, "kind": self.kind,
3602:                                       "pace": args["pace"], "risk_ceiling": args["risk_ceiling"], **profile})
3603:         if "ready_include" not in args:
3604:             return opened
3605:         viewed = self._with_view(opened, args["ready_include"], request)
3606:         observation = viewed.result.get("observation")
3607:         if self.kind != "program" or observation is None:
3608:             return viewed
3609:         result = {key: value for key, value in viewed.result.items() if key not in ax}
3610:         result.update(program_ax_state(observation))
3611:         if "windows" in observation:
3612:             result["windows"] = observation["windows"]
3613:         if limitation and "type" in observation["capabilities"]["actions"]:
3614:             result["state"] = self.state
3615:             result.pop("limitations")
3616:         return replace(viewed, result=result)
3617: 
3618:     def _program_open_readiness(self, request):
3619:         if self.kind != "program" or self.program_image is None:
3620:             return {}, None
3621:         binding = self.allocation.binding
3622:         ax = program_ax_state(binding)
3623:         if Path(self.program_image["path"]).name != "gedit":
3624:             return ax, None
3625:         if ax.get("ax_readiness") == "unavailable":
3626:             return ax, ax["reason"]
3627:         scale = getattr(request, "scale", None) or 1
3628:         deadline = time.monotonic() + _EDITOR_STARTUP_SECONDS * scale
3629:         # The open request's response deadline is the parent allowance. Readiness
3630:         # fan-in, capture and AX reads all inherit the earlier of the two.
3631:         if (parent := getattr(request, "deadline", None)) is not None:
3632:             deadline = min(deadline, parent)
3633:         if time.monotonic() >= deadline:
3634:             return _editor_startup_unready(None)
3635:         # A known failure survives a timeout while capture or frame retirement drains.
3636:         trace = _dispatch_trace.get()
3637:         progress = SimpleNamespace(failure=None, ready=None, captures=[] if trace is not None else None)
3638:         future = self._capture_worker().submit(
3639:             copy_context().run, _editor_startup_limitation, self.session, binding, deadline,
3640:             lambda: self.stopping.is_set() or self.closing.is_set(), progress)
3641:         timeout_ns = None
3642:         try:
3643:             return future.result(timeout=max(0, deadline - time.monotonic()))
3644:         except TimeoutError:
3645:             timeout_ns = time.monotonic_ns()
3646:             if future.done() and not future.cancelled() and future.exception() is None:
3647:                 # Focus proved inside the budget can complete as the waiter times out.
3648:                 timeout_ns = None
3649:                 return future.result()
3650:             if not future.cancel():
3651:                 # The worker owns its frame until it drains. Observe holds the slot.
3652:                 self.startup_capture = future
3653:             if progress.ready is not None:
3654:                 # Focus proved inside the budget while the worker still disposes of its frame.
3655:                 return progress.ready
3656:             return _editor_startup_unready(progress.failure)
3657:         finally:
3658:             if trace is not None:
3659:                 cutoff = time.monotonic_ns() if timeout_ns is None else timeout_ns
3660:                 trace.extend(("discarded_capture", begin, cutoff if end is None else min(end, cutoff))
3661:                              for begin, end in tuple(progress.captures) if begin < cutoff)
3662: 
3663:     def _wants_successor(self, request):
3664:         include = request["args"].get("successor_include")
3665:         return include != [] and (include is not None or isinstance(request, _FacadeRequest) or self.ready_views)
3666: 
3667:     def _with_view(self, outcome, include, request, settlement_frame=None):
3668:         refused = _unsent_refusal(outcome.code, outcome.result)
3669:         fallback = replace(outcome, result=_past_result(outcome.result) if refused
3670:                            else outcome.result | {"next_action": "observe"})
3671:         with self.view_lock:
3672:             self.successor_view = _SuccessorView(request["request_id"], request.deadline, fallback)
3673:         if self.kind == "vm":
3674:             include = list(dict.fromkeys((*include, "image", "targets")))
3675:         view_args = {"include": include}
3676:         if "ocr_languages" in request["args"]:
3677:             view_args["ocr_languages"] = request["args"]["ocr_languages"]
3678:         view = _FacadeRequest(args=view_args, request_id=request["request_id"])
3679:         view.view_deadline = request.deadline
3680:         view.scale = getattr(request, "scale", None)
3681:         view.settlement_frame = settlement_frame
3682:         timed = self.kind == "program" or (self.kind == "browser" and request.get("op") == PROPOSE)
3683:         with _dispatch_span("successor_projection", enabled=timed):
3684:             try:
3685:                 observed = self.observe(view)
3686:             except Exception as error:
3687:                 if self.browser is None:
3688:                     return fallback
3689:                 observed = _observe_failure(error)
3690:             if not observed.ok:
3691:                 detail = observed.error_detail or {}
3692:                 lost = (observed.code == "REFUSED" and detail.get("stage") == "browser_observe"
3693:                         and detail.get("reason") in _BROWSER_ATTACHMENT_LOST)
3694:                 if refused or observed.code != "UNCERTAIN_OUTCOME" and not lost:
3695:                     return fallback
3696:                 result = fallback.result | {"next_action": "inspect_session"}
3697:                 if lost and outcome.code == "UNPROVED":
3698:                     fallback = replace(fallback, result=result, error_detail=detail)
3699:                 else:
3700:                     fallback = replace(fallback, result=result)
3701:                 with self.view_lock:
3702:                     view = self.successor_view
3703:                     if view is not None and view.request_id == request["request_id"] and not view.abandoned:
3704:                         view.fallback = fallback
3705:                 return fallback
3706:             result, observation = outcome.result, observed.result
3707:             binding = observation.get("next_context")
3708:             if binding is not None and binding == result.get("next_context", result.get("context")):
3709:                 observation = {key: value for key, value in observation.items() if key != "next_context"}
3710:             return replace(outcome, result=result | {"observation": observation},
3711:                            evidence=(*outcome.evidence, *observed.evidence), expires_ns=observed.expires_ns)
3712: 
3713:     @staticmethod
3714:     def _discard_capture(session, capture):
3715:         try:
3716:             frame = capture.result()
3717:         except Exception:
3718:             return
3719:         cancel_native_frame(session, frame)
3720: 
3721:     def _capture_worker(self):
3722:         if self.capture_pool is None:
3723:             self.capture_pool = _SessionExecutor("standpoint-capture")
3724:         return self.capture_pool
3725: 
3726:     def _stop_capture_worker(self):
3727:         if self.capture_pool is not None:
3728:             self.capture_pool.shutdown(wait=False)
3729:             self.capture_pool = self.capture_flight = self.startup_capture = None
3730: 
3731:     def _view_deadline(self, request):
3732:         deadline = getattr(request, "view_deadline", None)
3733:         if deadline is None and self.browser is not None:
3734:             return getattr(request, "deadline", None)
3735:         return deadline
3736: 
3737:     def _capture_view(self, request, capture_frame=None, *, capture_spans=()):
3738:         # A native capture can outlive the response. Only the actor can adopt
3739:         # its frame. Expired captures are drained by frame ID off the actor.
3740:         deadline = self._view_deadline(request)
3741:         if (deadline is None or time.monotonic() >= deadline or self.closing.is_set() or self.stopping.is_set()
3742:                 or (self.capture_flight is not None and not self.capture_flight.done())):
3743:             return None
3744:         session = self.session
3745:         worker = self._capture_worker()
3746:         trace = _dispatch_trace.get() if self.kind == "program" else None
3747:         submitted_ns = time.monotonic_ns() if trace is not None else None
3748:         if capture_frame is None:
3749:             capture_frame = session.capture
3750:             if self.kind == "program":
3751:                 capture_frame = partial(bounded_child, session.capture, deadline)
3752:         capture = worker.submit(capture_frame)
3753:         discarded = True
3754:         try:
3755:             try:
3756:                 frame = capture.result(timeout=max(0, deadline - time.monotonic()))
3757:             except TimeoutError:
3758:                 if trace is not None:
3759:                     capture_spans = (("discarded_capture", submitted_ns, time.monotonic_ns()),)
3760:             except ParentDeadline:
3761:                 # The child stopped at the view deadline. It left no frame to retire.
3762:                 if trace is not None and not capture_spans:
3763:                     capture_spans = (("discarded_capture", submitted_ns, time.monotonic_ns()),)
3764:                 return None
3765:             else:
3766:                 if time.monotonic() < deadline:
3767:                     discarded = frame is None
3768:                     return frame
3769:             if not capture.cancel():
3770:                 self.capture_flight = self.capture_pool.submit(self._discard_capture, session, capture)
3771:             return None
3772:         finally:
3773:             if discarded and trace is not None:
3774:                 trace.extend(capture_spans)
3775: 
3776:     def close(self):
3777:         if self.state == "CLOSED":
3778:             return Outcome(True, "OK", self.snapshot())
3779:         input_uncertain = self.input_uncertain or self.state == "INPUT_UNCERTAIN"
3780:         self.input_uncertain = input_uncertain
3781:         self.closing.set()
3782:         self.state = "CLOSING"
3783:         self._retire_observation()
3784:         try:
3785:             if input_uncertain and isinstance(receipt := getattr(self.allocation, "receipt", None), dict):
3786:                 receipt["input_uncertain"] = True
3787:             removed = self.allocation is None or self.allocation.close() is True
3788:             if removed and self.lease is not None and not input_uncertain:
3789:                 self.requests.release_observations(self.identity)
3790:         except Exception:
3791:             removed = False
3792:         if not removed:
3793:             self.state = "CLEANUP_UNPROVED"
3794:             stop = getattr(self.allocation, "receipt", {}).get("stop")
3795:             detail = (_program_close_residual(stop.get("native"))
3796:                       if getattr(self, "kind", None) == "program" and isinstance(stop, dict) else None)
3797:             return Outcome(False, "CLEANUP_UNPROVED", error_detail=detail)
3798:         allocation, browser, self.browser = self.allocation, self.browser, None
3799:         self.state = "CLOSED"
3800:         self.session = self.allocation = None
3801:         self._stop_capture_worker()
3802:         self.proposals = {
3803:             key: ClosedProposal(proposal.context, proposal.observation_id, proposal.request_id,
3804:                                 proposal.identity, proposal.outcome)
3805:             for key, proposal in self.proposals.items()
3806:         }
3807:         self.proposal = self.replay_check = self.program_image = None
3808:         closed = self.snapshot()
3809:         if browser is not None:
3810:             receipt = getattr(allocation, "receipt", {})
3811:             stop = receipt.get("stop", {})
3812:             native = stop.get("native") if isinstance(stop, dict) else None
3813:             if isinstance(native, dict):
3814:                 if stop.get("removed_verified") is True and native.get("outcome") == "closed":
3815:                     closed.update(_browser_close_summary(native, receipt.get("resources", {}).get("host", {})))
3816:                 if browser.removal is not None:
3817:                     name, keys = browser.removal
3818:                     if isinstance(native.get(name), dict):
3819:                         closed[name] = {key: deepcopy(native[name][key]) for key in keys if key in native[name]}
3820:         elif getattr(self, "kind", None) == "program":
3821:             receipt = getattr(allocation, "receipt", {})
3822:             stop = receipt.get("stop", {})
3823:             native = stop.get("native") if isinstance(stop, dict) else None
3824:             if (isinstance(native, dict) and stop.get("removed_verified") is True
3825:                     and native.get("outcome") == "closed"):
3826:                 closed.update(_program_close_summary(native, receipt.get("resources", {}).get("host", {})))
3827:         if isinstance(self.requests, _TransportJournal):
3828:             self.requests.retire_session(self.open_request_id, input_uncertain)
3829:         return Outcome(True, "OK", closed)
3830: 
3831:     def _target_pages_current(self, observed):
3832:         return self._view_current(observed) and observed.target_pages is not None
3833: 
3834:     def _view_current(self, observed):
3835:         return (observed is not None and observed is self.observation
3836:                 and observed.session is self.session and observed.timer is not None and observed.frame is not None
3837:                 and self.state == "AGENT" and not self.authority_revoked and not self.input_fenced
3838:                 and not self.closing.is_set() and not self.stopping.is_set() and self.lease is not None
3839:                 and observed.metadata["control_epoch"] == self.lease.control_epoch
3840:                 and observation_remaining_ns(observed.expires_ns) > 0)
3841: 
3842:     def _observe_target_page(self, request):
3843:         observed = self.observation
3844:         pages = observed.target_pages if observed is not None else None
3845:         stale = Outcome(False, "STALE_FRAME")
3846:         if not self._target_pages_current(observed) or pages is None:
3847:             return stale
3848:         index = pages.index(request["args"]["cursor"])
3849:         epoch = observed.metadata["control_epoch"]
3850:         if index is None or not self._current_authority(epoch) or not self._current_observation(observed):
3851:             return stale
3852:         page = pages.rendered.get(index)
3853:         if page is None:
3854:             frame = observed.frame
3855:             if frame is None:
3856:                 return stale
3857:             deadline_ns = min(observed.expires_ns, int(request.deadline * 1e9))
3858:             try:
3859:                 page = pages.read(index, frame, deadline_ns)
3860:             except ValueError as error:
3861:                 if (refused := _observe_refusal(error)) is not None:
3862:                     return refused
3863:                 raise
3864:             if (page is None or not self._current_authority(epoch) or not self._current_observation(observed)
3865:                     or not self._target_pages_current(observed)):
3866:                 return stale
3867:             pages.rendered[index] = page
3868:         _, result = page
3869:         return Outcome(True, "OK", result | {
3870:             "schema": TARGET_PAGE_SCHEMA, "observation_id": observed.identity, "frame_id": observed.metadata["frame_id"],
3871:         }, expires_ns=observed.expires_ns)
3872: 
3873:     def _observe_text(self, request):
3874:         """Read one page of Browser text against the current view, which keeps its grant."""
3875:         observed, args = self.observation, request["args"]
3876:         detail = {"stage": "browser_observe", "next_action": "observe"}
3877:         if self.browser is None:
3878:             return Outcome(False, "UNSUPPORTED_CAPABILITY",
3879:                            error_detail=detail | {"reason": "browser_required", "next_action": "inspect_session"})
3880:         if not self._view_current(observed):
3881:             return Outcome(False, "STALE_FRAME")
3882:         page, frame_id = args.get("page", 1), observed.metadata["frame_id"]
3883:         try:
3884:             read = json.loads(self.browser.session.browser_text(frame_id, args.get("container"), page))
3885:         except ValueError as error:
3886:             failed = _observe_failure(error)
3887:             # A read sends nothing, so its native refusal leaves nothing uncertain.
3888:             if failed.code == "UNCERTAIN_OUTCOME" and getattr(error, "rc", None) == 2:
3889:                 return replace(failed, code="REFUSED", error_detail=failed.error_detail | detail)
3890:             return failed
3891:         if not self._view_current(observed):
3892:             return Outcome(False, "STALE_FRAME")
3893:         if page == 1:
3894:             self.text_sha256 = read["sha256"]
3895:         if read["sha256"] != self.text_sha256:
3896:             self.text_sha256 = None
3897:             return Outcome(False, "REFUSED", error_detail=detail | {"reason": "text_changed"})
3898:         if page > read["pages"]:
3899:             return Outcome(False, "REFUSED", error_detail=detail | {"reason": "text_page_absent"})
3900:         return Outcome(True, "OK", read | {"schema": TEXT_PAGE_SCHEMA, "observation_id": observed.identity,
3901:                                            "frame_id": frame_id}, expires_ns=observed.expires_ns)
3902: 
3903:     def _with_text(self, request, observed):
3904:         """Add the page text to a new view, which is worth its reply without the text."""
3905:         deadline = self._view_deadline(request)
3906:         ask = ('To read it, send include ["text"] alone with page 1. For one pane, add a target ID of this view as '
3907:                'container.')
3908:         if self.browser is None:
3909:             reason, ask = "browser_required", "Only a Browser page has it. A Program has ocr and a serial VM text_screen."
3910:         elif "container" in request["args"]:
3911:             # The new view retired the one that issued this ID.
3912:             reason = "container_of_earlier_view"
3913:         elif deadline is not None and deadline - time.monotonic() < _TEXT_ROOM_SECONDS:
3914:             reason = "deadline"
3915:         else:
3916:             read = self._observe_text(request)
3917:             if read.ok:
3918:                 return replace(observed, result=observed.result | {"text": read.result})
3919:             reason = _reason((read.error_detail or {}).get("reason"), read.code.lower())
3920:         return replace(observed, result=observed.result | {
3921:             "text": {"status": "unavailable", "reason": reason, "how_to_ask": ask}})
3922: 
3923:     def observe(self, request):
3924:         if "cursor" in request["args"]:
3925:             return self._observe_target_page(request)
3926:         include = request["args"].get("include") or ()
3927:         if list(include) == ["text"]:
3928:             return self._observe_text(request)
3929:         observed = self._observe_view(request)
3930:         return self._with_text(request, observed) if "text" in include and observed.ok else observed
3931: 
3932:     def _observe_view(self, request):
3933:         deadline = self._view_deadline(request)
3934:         retained = getattr(request, "settlement_frame", None)
3935:         if retained is not None:
3936:             try:
3937:                 if (deadline is not None and time.monotonic() < deadline
3938:                         and observation_remaining_ns(retained.expires_ns) > 0
3939:                         and not self.input_fenced and self._current_authority(retained.metadata["control_epoch"])):
3940:                     observed = self._observe(request, retained)
3941:                     if observed.ok:
3942:                         return observed
3943:             except (OSError, ValueError, KeyError, TypeError):
3944:                 pass
3945:             finally:
3946:                 retained.release()
3947:         try:
3948:             started = time.monotonic()
3949:             observed = self._observe(request)
3950:         except ValueError as error:
3951:             if (refused := _observe_refusal(error)) is not None:
3952:                 if self.kind == "program" and refused.error_detail["reason"] == "drawable_obscured":
3953:                     try:
3954:                         program_windows = self._status().get("program_windows")
3955:                     except Exception:
3956:                         return refused
3957:                     if isinstance(program_windows, dict) and isinstance(windows := program_windows.get("windows"), list):
3958:                         return replace(refused, result={"windows": windows})
3959:                 return refused
3960:             if self.browser is None:
3961:                 if self.kind == "program":
3962:                     return _program_observe_failure(error)
3963:                 raise
3964:             if getattr(error, "code", None) not in _BROWSER_RECAPTURE:
3965:                 return _observe_failure(error)
3966:         else:
3967:             return self._await_visual(request, deadline, started, observed)
3968:         # A rotated document can justify one fresh capture. The successor must
3969:         # pass the complete native join.
3970:         try:
3971:             started = time.monotonic()
3972:             observed = self._observe(request)
3973:         except ValueError as error:
3974:             return _observe_refusal(error) or _observe_failure(error)
3975:         return self._await_visual(request, deadline, started, observed)
3976: 
3977:     def _await_visual(self, request, deadline, started, observed):
3978:         """Replace a view proved before first paint while the bounded window allows.
3979: 
3980:         Each successor is a complete capture and native join. The last view is
3981:         returned whether pending or painted, so a page that never paints still
3982:         replies inside the request deadline.
3983:         """
3984:         def settled(observed):
3985:             return (self.browser is None or not observed.ok or deadline is None
3986:                     or not any(code in observed.result.get("limitations", ()) for code in _VISUAL_PENDING)
3987:                     or self.closing.is_set() or self.stopping.is_set())
3988: 
3989:         if settled(observed):
3990:             return observed
3991:         scale = getattr(request, "scale", None) or _request_scale()
3992:         ready_by = started + _VISUAL_READY_SECONDS * scale
3993:         include = request["args"].get("include")
3994:         paid = (include is None or isinstance(request, _FacadeRequest) or self.ready_views
3995:                 or bool({"labels", "ocr"} & set(include)))
3996:         while not settled(observed):
3997:             now = time.monotonic()
3998:             # Recapture retires the previous grant. Reserve time for a second
3999:             # capture and projection, plus the labels or OCR a painted
4000:             # successor pays for before publication.
4001:             reserve = max(0.5, 2 * (now - started)) + (_VISUAL_PAINTED_RESERVE * scale if paid else 0)
4002:             resume = now + _VISUAL_READY_PAUSE
4003:             if resume >= ready_by or deadline - resume <= reserve:
4004:                 return observed
4005:             if self.closing.wait(_VISUAL_READY_PAUSE):
4006:                 return observed
4007:             # The pending view stays valid until a successor is admitted.
4008:             now = time.monotonic()
4009:             if (self.closing.is_set() or self.stopping.is_set()
4010:                     or now >= ready_by or deadline - now <= reserve):
4011:                 return observed
4012:             prior = getattr(self, "_visual_ocr_by", None)
4013:             self._visual_ocr_by = deadline - _VISUAL_PUBLISH_ROOM * scale
4014:             try:
4015:                 started = time.monotonic()
4016:                 observed = self._observe(request)
4017:             except ValueError as error:
4018:                 return _observe_refusal(error) or _observe_failure(error)
4019:             finally:
4020:                 self._visual_ocr_by = prior
4021:         return observed
4022: 
4023:     @staticmethod
4024:     def _program_allowance(request, view_deadline):
4025:         """Return the absolute deadline that bounds a Program observe's children.
4026: 
4027:         A view is discarded at its own deadline. An ordinary observe is not
4028:         discarded at its response deadline: the transport replies ACCEPTED and the
4029:         original request ID resolves it later. Its children inherit the longer of
4030:         that deadline and the default response budget from admission.
4031:         """
4032:         if view_deadline is not None:
4033:             return view_deadline
4034:         deadline = getattr(request, "deadline", None)
4035:         started = getattr(request, "started", None)
4036:         if deadline is None or started is None:
4037:             return deadline
4038:         return max(deadline, started + FACADE_SECONDS * (getattr(request, "scale", None) or _request_scale()))
4039: 
```
