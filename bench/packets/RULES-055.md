# standpoint/coordinator.py, lines 4576 to 5102, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/coordinator.py

```text
4576:     def _propose(self, request):
4577:         if self.input_fenced:
4578:             return Outcome(False, "INPUT_UNCERTAIN")
4579:         observed = self.observation
4580:         if observed is None or observed.identity != request["context"]["observation_id"]:
4581:             return Outcome(False, "STALE_FRAME")
4582:         if observation_remaining_ns(observed.expires_ns) <= 0:
4583:             self._retire_observation()
4584:             return Outcome(False, "STALE_FRAME")
4585:         decision = request["args"]["decision"]
4586:         action = decision["action"]
4587:         if self.kind == "browser" and OwnedBrowser.blocks_visual_key(action, owned=self.browser is not None):
4588:             return Outcome(False, "UNSUPPORTED_CAPABILITY")
4589:         expectation = decision.get("expectation", {})
4590:         region = expectation.get("region")
4591:         if (refused := self._observation_refusal(observed, action, region)) is not None:
4592:             return refused
4593:         if not self._observation_allows(observed, action, region, expectation_kind=expectation.get("kind")):
4594:             return Outcome(False, "UNSUPPORTED_CAPABILITY")
4595:         if action["kind"] == "type_visible" and self.kind in ("program", "browser"):
4596:             receiver = getattr(observed, "text_receiver", None)
4597:             text = action["text"]
4598:             reason = None
4599:             if "\t" in text and receiver != "multiline":
4600:                 reason = "literal_tab_unsupported"
4601:             elif "\n" in text and receiver == "single_line":
4602:                 reason = "multiline_text_unsupported"
4603:             if reason:
4604:                 delivery = delivery_evidence({"reason": reason}, attempted=False)
4605:                 return Outcome(False, "REFUSED", {"status": "refused", "delivery": delivery},
4606:                                error_detail={"stage": f"{self.kind}_input", "reason": reason})
4607:         select = action["kind"] == "select_window"
4608:         shortcut = action["kind"] == "key_visible" and (action["keysym"] or "").lower() in _WINDOW_SHORTCUTS
4609:         windows = getattr(observed, "windows", None)
4610:         tab_command = OwnedBrowser.tab_command(observed, action) if self.browser is not None else None
4611:         visual_edit = self.browser is not None and OwnedBrowser.visual_edit(observed, action, region)
4612:         raster = action["kind"] in RASTER_ACTIONS and tab_command is None and not shortcut and not visual_edit
4613:         browser_raster = self.kind == "browser" and raster
4614:         if not self._current_observation(observed):
4615:             self._retire_observation()
4616:             detail = None
4617:             if browser_raster:
4618:                 detail = {"stage": "browser_input", "reason": "stale_frame"}
4619:             elif self.kind == "program" and program_interaction(action):
4620:                 detail = self._program_detail(action, "program_window_changed")
4621:             return Outcome(False, "STALE_FRAME", error_detail=detail)
4622:         cdp = self.browser is not None and not raster
4623:         execute = getattr(self.allocation, "execute_raster" if browser_raster else "execute_decision", None)
4624:         serial_run = isinstance(self.session, _NativeSerial)
4625:         if isinstance(self, SerialVmActor) and self._serial() is not None:
4626:             execute = partial(self._execute_serial, request)
4627:         if not cdp and not callable(execute):
4628:             return Outcome(False, "UNSUPPORTED_CAPABILITY")
4629:         native_decision = filename = None
4630:         if raster:
4631:             try:
4632:                 x, y = self._raster_point(observed, action["x"], action["y"], action["element_id"], region,
4633:                                           action=action)
4634:             except InvalidRequest:
4635:                 return Outcome(False, "UNSUPPORTED_CAPABILITY")
4636:             native_decision = dict(decision, action=dict(action, x=x, y=y, element_id=None))
4637:             if (self.kind == "program" and action["kind"] == "key_visible"
4638:                     and getattr(self.allocation, "program_documents", None) is not None
4639:                     and observed.window is not None and not observed.window.dialog):
4640:                 keysym = action["keysym"].lower()
4641:                 if keysym == "ctrl+shift+s" or (
4642:                         keysym == "ctrl+s" and getattr(self.allocation, "program_document", None) is None
4643:                         and observed.window.title
4644:                         and observed.window.title.lstrip("*").startswith("Untitled Document ")):
4645:                     native_decision["action"]["kind"] = "key"
4646:                     native_decision["expectation"] = {"kind": "state_change", "region": None}
4647:         elif (action["kind"] == "type" and self.kind == "program" and _save_as_window(observed.window)
4648:               and getattr(self.allocation, "program_documents", None) is not None):
4649:             filename = next((row for row in observed.targets if row["editable"] and "type" in row["actions"]), None)
4650:             if filename is not None:
4651:                 try:
4652:                     text = visual_text(action["text"], "/action/text")
4653:                 except InvalidRequest:
4654:                     return Outcome(False, "UNSUPPORTED_CAPABILITY")
4655:                 native_decision = dict(decision, action=dict(action, kind="type_visible", text=text),
4656:                                        expectation={"kind": "changed_region", "region": filename["box"]})
4657:         call = getattr(request, "mcp_call", None)
4658:         cancellation = DispatchCancellation(lambda: self._current_authority(observed.metadata["control_epoch"]),
4659:                                             call, request_scoped=(browser_raster or serial_run) and call is not None)
4660:         if not observed.claim():
4661:             self._retire_observation()
4662:             return Outcome(False, "STALE_FRAME")
4663:         proposal = settled = settlement_frame = None
4664:         modal_exit = (self.kind == "program" and observed.program_controls is not None
4665:                       and observed.program_controls.dialog and observed.window is not None
4666:                       and action["kind"] == "key" and (action["keysym"] or "").lower() in {"return", "escape"})
4667:         watches = ExitStack()
4668:         try:
4669:             exit_wake = watches.enter_context(_program_exit_wake(observed.window)) if modal_exit else None
4670:             try:
4671:                 if cancellation.request_scoped:
4672:                     call.bind_control(cancellation)
4673:                 self.observation = None
4674:                 crop_before = None
4675:                 if raster:
4676:                     crop_before = crop_sha256(bytes(observed.frame), observed.metadata["width"],
4677:                                               tuple(region[key] for key in _REGION_KEYS))
4678:                 identity = uuid4().hex
4679:                 supplied = self.requests.claim_observation(request, identity, observed.expires_ns)
4680:                 if supplied is None:
4681:                     return Outcome(False, "STALE_FRAME")
4682:                 proposal = self.proposal = Proposal(identity, dict(request["context"]), observed.identity,
4683:                                                     request["request_id"], supplied, observed.metadata,
4684:                                                     window=observed.window, document_id=observed.document_id,
4685:                                                     native_decision=native_decision, crop_sha256=crop_before,
4686:                                                     scale=getattr(request, "scale", None),
4687:                                                     deadline=getattr(request, "deadline", None))
4688:                 self.proposals[identity] = proposal
4689:                 observed.persist_native = supplied.persist
4690:                 if cancellation.is_set():
4691:                     raise ProgramActionRefused("CANCELLED")
4692:                 if select:
4693:                     index = action["index"]
4694:                     if not any(row["index"] == index for row in windows):
4695:                         raise ProgramActionRefused("STALE_WINDOW", "stale_window")
4696:                     receipt = select_program_window(self.session, observed.metadata["frame_id"], index)
4697:                 elif shortcut:
4698:                     prior = {row["index"] for row in self._status()["program_windows"]["windows"]}
4699:                     if cancellation.is_set():
4700:                         raise ProgramActionRefused("CANCELLED")
4701:                     receipt = program_window_key(self.session, observed.metadata["frame_id"],
4702:                                                  action["keysym"].lower())
4703:                 elif tab_command is not None:
4704:                     settled = self.browser.execute(observed, supplied.decision, self.images, cancellation, tab_command)
4705:                 elif cdp:
4706:                     settled = self.browser.execute(observed, supplied.decision, self.images, cancellation)
4707:                 else:
4708:                     raw_frame = observed.frame
4709:                     try:
4710:                         if self.kind == "program" and callable(getattr(raw_frame, "program_editable", None)):
4711:                             observed.frame = _BoundedProgramProjection(raw_frame, retry=self._retry_program_read)
4712:                         settled = execute(observed, deepcopy(native_decision or supplied.decision),
4713:                                           proposal.identity, cancellation)
4714:                     except ParentDeadline as error:
4715:                         if error.args != ("session_closing",):
4716:                             raise
4717:                         raise ProgramActionRefused("CANCELLED") from error
4718:                     finally:
4719:                         observed.frame = raw_frame
4720:                     if filename is not None:
4721:                         settled = replace(settled, program_controls=observed.program_controls)
4722:                 # Copy the private observer's cold crop while the original frame is held.
4723:                 proposal.feedback = self._click_feedback(observed, settled, action)
4724:             finally:
4725:                 observed.finish()
4726:             if select:
4727:                 return self._settle_program_window(request, proposal, receipt)
4728:             if shortcut:
4729:                 return self._settle_window_shortcut(request, proposal, receipt, prior)
4730:             successor = request["args"].get("successor_include")
4731:             wants_view = self._wants_successor(request)
4732:             if cdp:
4733:                 result, settlement_frame = self._browser_settlement(proposal, settled, wants_view)
4734:             else:
4735:                 result = self._settlement(proposal, settled, exit_wake)
4736:             # The default verification is terminal. Record the private V1 observation.
4737:             self._legacy_shadow(proposal, result, settled)
4738:             evidence = settled.evidence or self._native_evidence(settled.native_reply)
4739:             result.update(decision_sha256=supplied.sha256, planner_calls=[])
4740:             if result["status"] == "settled":
4741:                 if result["effect"].get("kind") in {"program-modal-closed", "guest-serial-poweroff"}:
4742:                     self.input_fenced = True
4743:                     self.state = "HOLD"
4744:                 elif self._current_authority(settled.control_epoch):
4745:                     self._advance_control_lease(settled.control_epoch)
4746:                     result["next_context"] = _context(self.lease)
4747:                 proposal.outcome = Outcome(True, "SETTLED", result, evidence)
4748:                 if "next_context" in result and wants_view:
4749:                     viewed = self._with_view(proposal.outcome, successor or (), request, settlement_frame)
4750:                     if "observation" not in viewed.result:
4751:                         proposal.outcome = viewed
4752:                     return viewed
4753:                 return proposal.outcome
4754:             if result["status"] == "refused":
4755:                 if browser_raster:
4756:                     cancelled = call is not None and result["delivery"].get("reason") in _NATIVE_CANCEL_REASONS
4757:                     code = "CANCELLED" if cancelled else "REFUSED"
4758:                     proposal.outcome = self._browser_input_failure(code, result, evidence)
4759:                 elif self.kind == "program" and settled.program_controls is not None and filename is None:
4760:                     detail = self._program_detail(supplied.decision["action"], result["delivery"]["reason"])
4761:                     proposal.outcome = Outcome(False, "UNSUPPORTED_CAPABILITY", result, evidence, detail)
4762:                 else:
4763:                     proposal.outcome = Outcome(True, "REFUSED", result, evidence)
4764:                 return proposal.outcome
4765:         except Exception as error:
4766:             adapter_refusal = isinstance(error, (BrowserActionRefused, ProgramActionRefused))
4767:             # Window selection can report a focus mismatch after setting focus.
4768:             if (select and isinstance(error, ProgramActionRefused)
4769:                     and (error.error_detail or {}).get("reason") == "focus_mismatch"):
4770:                 adapter_refusal = False
4771:             # Native proposal admission checks custody before creating a journal intent.
4772:             native_reason = (getattr(error, "code", None)
4773:                              if settled is None and not cdp and getattr(error, "rc", None) == 2 else None)
4774:             custody_refusal = native_reason == "custody_unavailable"
4775:             admission_refusal = native_reason in _NATIVE_ADMISSION_REFUSALS
4776:             raster_refusal = browser_raster and native_reason and native_reason != "delivery_uncertain"
4777:             if adapter_refusal or custody_refusal or admission_refusal or raster_refusal:
4778:                 code = error.code if adapter_refusal else "CANCELLED" if custody_refusal else "REFUSED"
4779:                 detail = None
4780:                 if isinstance(error, BrowserActionRefused):
4781:                     detail = error.error_detail
4782:                 elif isinstance(error, ProgramActionRefused) and error.error_detail and proposal is not None:
4783:                     detail = self._program_detail(proposal.supplied.decision["action"], error.error_detail["reason"])
4784:                 elif admission_refusal or raster_refusal:
4785:                     detail = {"stage": f"{self.kind}_input", "reason": native_reason}
4786:                 if code == "CANCELLED":
4787:                     self._native_custody()
4788:                 delivery = delivery_evidence(None, attempted=False)
4789:                 if proposal is None:
4790:                     result = {} if code == "CANCELLED" else {"status": "refused", "delivery": delivery}
4791:                     return Outcome(False, code, result, error_detail=detail)
4792:                 if isinstance(error, BrowserActionRefused) and error.delivery_reason:
4793:                     delivery["reason"] = error.delivery_reason
4794:                 result = self._verification(proposal, delivery)
4795:                 result.update(decision_sha256=proposal.supplied.sha256, planner_calls=[])
4796:                 proposal.outcome = Outcome(code == "CANCELLED", code, result, error_detail=detail)
4797:                 return proposal.outcome
4798:             result = {}
4799:             evidence = ()
4800:             if proposal is not None:
4801:                 trace = getattr(error, "trace", None) or {}
4802:                 try:
4803:                     result = self._settlement(proposal, Settlement(
4804:                         proposal.metadata["control_epoch"], native_reply=trace.get("reply"),
4805:                         native_body=trace.get("proposal")))
4806:                     evidence = self._native_evidence(trace.get("reply"))
4807:                 except (OSError, ValueError, KeyError, TypeError):
4808:                     delivery = delivery_evidence(None, attempted=not cancellation.cancelled)
4809:                     if cdp and settled is None and delivery["status"] == "unknown":
4810:                         click = action["kind"] == "click"
4811:                         reason = getattr(error, "code", None)
4812:                         if reason == "delivery_uncertain":
4813:                             detail = getattr(error, "detail", None)
4814:                             if isinstance(detail, str) and re.fullmatch(r"[a-z][a-z0-9_]{0,63}", detail):
4815:                                 reason = detail if click or detail != reason else None
4816:                             elif not click:
4817:                                 reason = None
4818:                         elif click:
4819:                             reason = _native_click_detail(error) or reason
4820:                         if isinstance(reason, str) and re.fullmatch(r"[a-z][a-z0-9_]{0,63}", reason):
4821:                             delivery["reason"] = reason
4822:                     result = self._verification(proposal, delivery)
4823:                 result.update(decision_sha256=proposal.supplied.sha256, planner_calls=[])
4824:                 if result["status"] == "refused":
4825:                     cancelled = cancellation.cancelled or (
4826:                         browser_raster and call is not None
4827:                         and result["delivery"].get("reason") in _NATIVE_CANCEL_REASONS)
4828:                     code = "CANCELLED" if cancelled else "REFUSED"
4829:                     proposal.outcome = (self._browser_input_failure(code, result, evidence) if browser_raster
4830:                                         else Outcome(True, code, result, evidence))
4831:                     return proposal.outcome
4832:         finally:
4833:             watches.close()
4834:             if settlement_frame is not None:
4835:                 settlement_frame.release()
4836:             if proposal is not None:
4837:                 # No path retains the private observer's crops.
4838:                 proposal.feedback = proposal.sample = None
4839:         if proposal is not None:
4840:             unproved = self._delivered_unproved(proposal, result)
4841:             browser_ack = unproved and self.kind == "browser"
4842:             advanced = unproved and self._advance_unproved(proposal, result)
4843:             if not advanced:
4844:                 self.input_fenced = True
4845:                 if not self.authority_revoked:
4846:                     self.state = "HOLD" if browser_ack else "INPUT_UNCERTAIN"
4847:                 if not browser_ack:
4848:                     self.input_uncertain = True
4849:                     if result["status"] == "unproved":
4850:                         result["status"] = "unknown"
4851:                         unproved = False
4852:             if browser_ack:
4853:                 result["status"] = "unproved"
4854:                 if not advanced or result["delivery"].get("reason") in _BROWSER_ATTACHMENT_LOST:
4855:                     result["next_action"] = "inspect_session"
4856:             if unproved:
4857:                 proposal.outcome = self._unproved(proposal, result, evidence)
4858:                 successor = request["args"].get("successor_include")
4859:                 if result.get("next_action") == "observe" and "next_context" in result and self._wants_successor(request):
4860:                     viewed = self._with_view(proposal.outcome, successor or (), request)
4861:                     if "observation" not in viewed.result:
4862:                         proposal.outcome = viewed
4863:                     return viewed
4864:             elif browser_raster or cdp:
4865:                 proposal.outcome = self._browser_input_failure("INPUT_UNCERTAIN", result, evidence)
4866:             else:
4867:                 proposal.outcome = self._uncertain_input(result, evidence)
4868:             return proposal.outcome
4869:         return Outcome(False, "UNCERTAIN_OUTCOME")
4870: 
4871:     def _settle_program_window(self, request, proposal, receipt):
4872:         index = proposal.supplied.decision["action"]["index"]
4873:         frame_id = proposal.metadata["frame_id"]
4874:         status = self._native_custody()
4875:         epoch = receipt["control_epoch"]
4876:         require(receipt["frame_id"] == frame_id and receipt["index"] == index
4877:                 and wire.positive(receipt["focus"]) and status.get("holder") == "ai"
4878:                 and not self.authority_revoked and status["control_epoch"] == epoch
4879:                 and any(row["index"] == index and row["focused"]
4880:                         for row in status["program_windows"]["windows"]), "Program focus is unproved")
4881:         return self._publish_program_window(request, proposal, receipt, epoch,
4882:                                             {"kind": "program-window-focus", "index": index,
4883:                                              "window_id": str(receipt["focus"])})
4884: 
4885:     def _settle_window_shortcut(self, request, proposal, receipt, prior):
4886:         meta = proposal.metadata
4887:         require(receipt["frame_id"] == meta["frame_id"] and receipt["xid"] == meta["xid"]
4888:                 and receipt["control_epoch"] == meta["control_epoch"] + 1
4889:                 and receipt["native"] == "checked_xtest" and receipt["strokes"] == 1,
4890:                 "Program window shortcut delivery is unproved")
4891:         deadline = min(request.deadline, time.monotonic() + 2)
4892:         while True:
4893:             status = self._native_custody()
4894:             epoch = status.get("control_epoch")
4895:             require(status.get("holder") == "ai" and not self.authority_revoked
4896:                     and epoch >= receipt["control_epoch"], "Program window shortcut custody changed")
4897:             new = [row for row in status["program_windows"]["windows"] if row["index"] not in prior]
4898:             if len(new) == 1:
4899:                 # On bare Xvfb a newly raised window can obscure the original while focus
4900:                 # stays there. Requalify the owned focus before publishing another frame.
4901:                 if not new[0]["focused"] and not (self.closing.is_set() or self.stopping.is_set()):
4902:                     try:
4903:                         focus = json.loads(self.session.focus_program(meta["host"], epoch))
4904:                         if self._current_authority(focus["control_epoch"]):
4905:                             epoch = focus["control_epoch"]
4906:                     except (OSError, ValueError):
4907:                         pass
4908:                 return self._publish_program_window(request, proposal, receipt, epoch,
4909:                                                     {"kind": "program-window-opened", "index": new[0]["index"]})
4910:             if new or time.monotonic() >= deadline or self.closing.is_set() or self.stopping.is_set():
4911:                 return self._publish_program_window(request, proposal, receipt, epoch, None)
4912:             time.sleep(0.02)
4913: 
4914:     def _publish_program_window(self, request, proposal, receipt, epoch, effect):
4915:         delivery = delivery_evidence({"status": "settled", "dispatch_count": 1}, joined=True)
4916:         result = self._verification(proposal, delivery)
4917:         self._advance_control_lease(epoch)
4918:         result.update(next_context=_context(self.lease),
4919:                       decision_sha256=proposal.supplied.sha256, planner_calls=[])
4920:         evidence = self._native_evidence(receipt)
4921:         if effect is None:
4922:             result.update(status="unproved", next_action="observe")
4923:             proposal.outcome = Outcome(False, "UNPROVED", result, evidence)
4924:             return proposal.outcome
4925:         result.update(status="settled", effect=dict(effect, status="verified",
4926:                                                    before_frame=proposal.metadata["frame_id"], control_epoch=epoch),
4927:                       evidence_levels=["delivered", "state_changed"])
4928:         proposal.outcome = Outcome(True, "SETTLED", result, evidence)
4929:         successor = request["args"].get("successor_include")
4930:         if self._wants_successor(request):
4931:             return self._with_view(proposal.outcome, successor or (), request)
4932:         return proposal.outcome
4933: 
4934:     def _rejoin_lease_admits(self, proposal):
4935:         if not self.input_fenced or self.lease is None or proposal is None:
4936:             return False
4937:         if self.kind != "vm" or self.principal is not None:
4938:             return self._owns_fence(proposal)
4939:         outcome = getattr(proposal, "outcome", None)
4940:         context = getattr(proposal, "context", None)
4941:         if ((self.proposal is not None and self.proposal is not proposal)
4942:                 or self.proposals.get(proposal.identity) is not proposal
4943:                 or outcome is None or not isinstance(outcome.result, Mapping)
4944:                 or not isinstance(context, Mapping) or not all(key in context for key in BOUND)
4945:                 or not self.lease.admits({"context": context},
4946:                                          LaneIdentity(self.lease.holder_kind, self.lease.holder))
4947:                 or ("observation_id" in context and context["observation_id"] != proposal.observation_id)
4948:                 or not isinstance(proposal.metadata, Mapping)
4949:                 or proposal.metadata.get("control_epoch") != self.lease.control_epoch):
4950:             return False
4951:         return all(key not in outcome.result or outcome.result[key] == expected for key, expected in (
4952:             ("proposal_id", proposal.identity),
4953:             ("observation_id", proposal.observation_id),
4954:             ("decision_sha256", proposal.supplied.sha256),
4955:         ))
4956: 
4957:     def _rejoin(self, proposal):
4958:         if proposal is None:
4959:             return
4960:         outcome = getattr(proposal, "outcome", None)
4961:         detached = (self.kind == "vm" and self.principal is None and self.lease is None
4962:                     and outcome is None and (self.proposal is None or self.proposal is proposal)
4963:                     and (not self.proposals or self.proposals.get(proposal.identity) is proposal))
4964:         if not detached:
4965:             if not self._rejoin_lease_admits(proposal):
4966:                 return
4967:             original = outcome.result.get("delivery")
4968:             if not isinstance(original, Mapping) or original.get("status") != "unknown":
4969:                 return
4970:         else:
4971:             original = None
4972:         initial_lease = self.lease
4973:         recover = getattr(self.allocation, "rejoin_proposal", None)
4974:         if recover is None:
4975:             return
4976:         try:
4977:             claim = self.requests.native_claim(proposal.request_id, proposal.identity)
4978:             if claim is None:
4979:                 return
4980:             body, sha = claim
4981:             # Only query the native journal for the exact body admitted on this lease.
4982:             if not wire.sha256(sha) or sha != self._native_digest(proposal, body):
4983:                 return
4984:             reply = recover(body)
4985:             terminal = self._validate_native_terminal(proposal, body, sha, reply)
4986:             raster = body["decision"]["action"]["kind"] in RASTER_ACTIONS
4987:             # Recovery may fill a missing count, never erase a known attempt.
4988:             known_counts = [count for count in (
4989:                 original.get("dispatch_count") if original is not None else None,
4990:                 getattr(proposal, "rejoined_dispatch_count", None),
4991:             ) if count is not None]
4992:             if any(type(count) is not int or terminal["dispatch_count"] != count for count in known_counts):
4993:                 return
4994:             original_epoch = proposal.metadata["control_epoch"]
4995:             # Graphical guest proposals keep the endpoint's control epoch.
4996:             epoch = original_epoch if self.kind == "vm" else original_epoch + 1
4997:             if self.kind == "program" and (successor := startup_successor(terminal)) is not None:
4998:                 epoch = successor["control_epoch"]
4999:             if detached:
5000:                 joined = (terminal["status"] == "settled" and terminal["dispatch_count"] == 1
5001:                           and self._issued_before(terminal.get("before"), proposal))
5002:                 result = self._verification(proposal, delivery_evidence(terminal, joined=joined))
5003:             else:
5004:                 result = self._settlement(proposal, Settlement(epoch, native_body=body, native_reply=reply))
5005:             if result["delivery"]["status"] == "unknown":
5006:                 count = result["delivery"].get("dispatch_count")
5007:                 if (type(count) is int and count == 1
5008:                         and ("before" not in terminal or self._issued_before(terminal["before"], proposal))):
5009:                     proposal.rejoined_dispatch_count = count
5010:                 return
5011:         except (OSError, ValueError, KeyError, TypeError):
5012:             return
5013:         result.update(decision_sha256=proposal.supplied.sha256, planner_calls=[])
5014:         code = {"refused": "REFUSED", "settled": "SETTLED"}.get(result["status"], "INPUT_UNCERTAIN")
5015:         evidence = self._native_evidence(reply)
5016:         browser_raster = self.kind == "browser" and raster
5017:         lease_live = (not detached and self.lease is initial_lease
5018:                       and self._rejoin_lease_admits(proposal)
5019:                       and self.lease.control_epoch == original_epoch)
5020:         if not detached and code != "SETTLED" and self._delivered_unproved(proposal, result):
5021:             advanced = lease_live and self._advance_unproved(proposal, result)
5022:             if browser_raster:
5023:                 result["status"] = "unproved"
5024:                 if not advanced:
5025:                     result["next_action"] = "inspect_session"
5026:             if browser_raster or advanced or result["status"] != "unproved":
5027:                 proposal.outcome = self._unproved(proposal, result, evidence)
5028:                 return
5029:             result["status"] = "unknown"
5030:         if code == "REFUSED" and result["delivery"]["status"] == "not_sent":
5031:             if browser_raster and result["delivery"].get("reason") in _NATIVE_CANCEL_REASONS:
5032:                 code = "CANCELLED"
5033:             if lease_live and self._current_authority(original_epoch):
5034:                 self._retire_observation()
5035:                 self.input_fenced = self.input_uncertain = False
5036:                 self.state = "AGENT"
5037:         if code == "SETTLED" and lease_live and self._current_authority(epoch):
5038:             self._retire_observation()
5039:             self.input_fenced = self.input_uncertain = False
5040:             self.state = "AGENT"
5041:             self._advance_control_lease(epoch)
5042:             result["next_context"] = _context(self.lease)
5043:         if browser_raster and code != "SETTLED":
5044:             proposal.outcome = self._browser_input_failure(code, result, evidence)
5045:         elif code == "INPUT_UNCERTAIN":
5046:             proposal.outcome = self._uncertain_input(result, evidence)
5047:         else:
5048:             proposal.outcome = Outcome(True, code, result, evidence)
5049: 
5050:     def verify(self, request):
5051:         proposal = self.proposals[request["args"]["proposal_id"]]
5052:         if proposal.outcome is None:
5053:             return self.pending_verification(proposal)
5054:         if (self.session is not None
5055:                 and proposal.outcome.result.get("delivery", {}).get("status") == "unknown"):
5056:             self._rejoin(proposal)
5057:         outcome = proposal.outcome
5058:         if ("next_context" in outcome.result
5059:                 and (outcome.result["next_context"] != _context(self.lease) or not self._live())):
5060:             return replace(outcome, result=_past_result(outcome.result))
5061:         return outcome
5062: 
5063:     def dispatch(self, request):
5064:         op = request["op"]
5065:         if self.stopping.is_set() or not self.admits(request):
5066:             return self.lease_refusal(request)
5067:         if op == WAIT_VERIFY:
5068:             return self.verify(request)
5069:         if op == SESSION_RESUME:
5070:             return self.resume()
5071:         if op == PROPOSE and self.input_fenced:
5072:             return Outcome(False, "INPUT_UNCERTAIN")
5073:         if op == OBSERVE and "cursor" in request["args"]:
5074:             return self.observe(request)
5075:         if not self._live(read_only=op == OBSERVE, follow_program_focus=op == OBSERVE):
5076:             return self.lease_refusal(request, check_guest=True)
5077:         return self.observe(request) if op == OBSERVE else self.propose(request)
5078: 
5079:     def matches_replay(self, request, saved):
5080:         op, result = request["op"], saved["result"]
5081:         if op == SESSION_CLOSE:
5082:             return self.state == "CLOSED" and self.admits(request)
5083:         lease, observation, proposal = self.lease, self.observation, self.proposal
5084:         if self.closing.is_set() or lease is None:
5085:             return False
5086:         if op in {PROPOSE, WAIT_VERIFY}:
5087:             return (proposal is not None and result.get("proposal_id") == proposal.identity
5088:                     and request["context"] == proposal.context and result.get("next_context") == _context(lease))
5089:         if self.input_fenced:
5090:             if (self.state not in {"HOLD", "INPUT_UNCERTAIN"} or op != OBSERVE
5091:                     or result.get("capabilities", {}).get("input") is not False):
5092:                 return False
5093:         elif self.state != "AGENT":
5094:             return False
5095:         if op in {SESSION_OPEN, SESSION_RESUME}:
5096:             return result["context"] == _context(lease)
5097:         return (lease.admits(request, self.principal) and observation is not None
5098:                 and observation.identity == result.get("observation_id")
5099:                 and observation.expires_ns == saved.get(_OBSERVATION_EXPIRY)
5100:                 and observation_remaining_ns(observation.expires_ns) > 0
5101:                 and observation.frame is not None)
5102: 
```
