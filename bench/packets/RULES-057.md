# standpoint/coordinator.py, lines 5695 to 6205, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/coordinator.py

```text
5695:     def _run_grant_live(self, binding, context, reserved):
5696:         # Neither the token index nor the actor table may be locked during native I/O.
5697:         if self._dynamic_context_live(context, True, reserved=reserved) is not True:
5698:             return False
5699:         actor, observed, lease = reserved
5700:         with self._contexts_lock, self.lock:
5701:             return (self._contexts.get(binding.token) is context and not context.spent
5702:                     and self._session_tokens.get(binding.actor_id) == binding.token
5703:                     and self.sessions.get(binding.actor_id) is actor and binding.matches(actor)
5704:                     and actor.lease is lease and actor.observation is observed
5705:                     and (actor.kind != "vm" or self._serial_route(actor))
5706:                     and not actor.input_fenced and not actor.authority_revoked
5707:                     and observed.metadata["frame_id"] == binding.frame_id
5708:                     and observed.frame is not None and observation_remaining_ns(observed.expires_ns) > 0)
5709: 
5710:     def _run_native(self, actor, binding, run_id, body, call, context, reserved):
5711:         started = False
5712:         retained = False
5713:         try:
5714:             if (reason := call.admit()) is not None:
5715:                 return self._run_refusal(reason)
5716:             if context is not None and not self._run_grant_live(binding, context, reserved):
5717:                 raise self._invalid_context()
5718:             native = actor.session.negotiate_run(binding.host, body, ingress_ns=call.ingress_ns)
5719:             call.bind_control(native)
5720:             reason = call.admit()
5721:             if reason is None:
5722:                 if self.stopping.is_set() or not binding.matches(actor):
5723:                     native.disconnect()
5724:                     return self._run_refusal("disconnected")
5725:                 if context is not None and not self._run_grant_live(binding, context, reserved):
5726:                     native.disconnect()
5727:                     raise self._invalid_context()
5728:                 reason = call.admit()
5729:             if reason is not None:
5730:                 # Only clock expiry lacks a transport interrupt to wake the negotiated owner.
5731:                 if reason == "deadline":
5732:                     native.disconnect()
5733:                 return self._run_refusal(reason)
5734:             started = True
5735:             result = json.loads(native.execute())
5736:         except InvalidRequest:
5737:             raise
5738:         except (OSError, ValueError) as error:
5739:             from standpoint.outcome import native_fault
5740: 
5741:             fresh = context is not None and not started
5742:             reason, detail = native_fault(error, json.loads(body)["steps"] if fresh else None)
5743:             uncertain = started and (reason is None or reason == "run_reply_uncertain")
5744:             if uncertain and context is not None:
5745:                 retained = True
5746:                 self._retain_run(actor, binding, context, reserved[1])
5747:             reply = self._run_refusal("run_reply_uncertain" if uncertain else reason or "run_negotiation_failed",
5748:                                       uncertain=uncertain, detail=detail if not started else None)
5749:             # Only a named step of an unstarted plan can be corrected on its grant. Recheck
5750:             # the grant while this call still reserves it: a revoked one gets no such advice.
5751:             if (fresh and detail.get("path", "/") != "/" and call.admit() is None
5752:                     and self._run_grant_live(binding, context, reserved)):
5753:                 reply["next_action"] = _CORRECT_RUN_STEP
5754:             return reply
5755:         else:
5756:             pending = result["status"] == "PENDING"
5757:             fenced = pending or any(row["status"] == "INPUT_UNCERTAIN" or row.get("custody") == "fenced"
5758:                                     for row in result["receipts"])
5759:             if context is not None:
5760:                 retained = True
5761:                 self._retain_run(actor, binding, context, reserved[1])
5762:             reply = {"op": RUN, "ok": True, "code": result["status"], "result": result, "evidence": []}
5763:             with self.lock:
5764:                 binding.confirmed = True
5765:                 if binding.uncertain:
5766:                     binding.uncertain = actor.input_fenced = actor.input_uncertain = fenced
5767:                     if not fenced and actor.state == "INPUT_UNCERTAIN":
5768:                         actor.state = "AGENT"
5769:                     if (not fenced and isinstance(actor.session, _NativeSerial) and result["receipts"]
5770:                             and result["receipts"][-1]["status"] == "SETTLED"
5771:                             and result["receipts"][-1]["reason"] == "guest-serial-poweroff"):
5772:                         actor.input_fenced = True
5773:                         actor.state = "HOLD"
5774:             if not fenced and (lease := self._run_successor(actor, binding, result)) is not None:
5775:                 reply["context"] = _context(lease)
5776:             if native.measurements is not None:
5777:                 reply["_run_measurements"] = json.loads(native.measurements).get("_native_timing")
5778:             return reply
5779:         finally:
5780:             with self.lock:
5781:                 if context is not None and not retained:
5782:                     self.run_bindings.pop(run_id, None)
5783:                 actor.pending_jobs -= 1
5784: 
5785:     def _retain_run(self, actor, binding, context, observed):
5786:         # A native claim or possible Start retires the old grant. Keep only the
5787:         # coordinates needed for an authenticated read of the original journal.
5788:         with self._contexts_lock, self.lock:
5789:             context.spent = True
5790:             binding.uncertain = actor.input_fenced = actor.input_uncertain = True
5791:             actor.state = "INPUT_UNCERTAIN"
5792:             # A prior proposal's delivery says nothing about this run. Keep its
5793:             # journal and wait_verify entry, but retire it as the latest input.
5794:             actor.proposal = None
5795:             if actor.observation is observed:
5796:                 actor.observation = None
5797:         observed.release()
5798: 
5799:     def _run_successor(self, actor, binding, result):
5800:         receipts = [row for row in result["receipts"] if row["status"] != "NOT_ATTEMPTED"]
5801:         epoch = receipts[-1]["epoch"][1] if receipts else binding.initial_epoch
5802:         lease = actor.lease
5803:         if actor.input_fenced or actor.closing.is_set() or actor.stopping.is_set() or actor.authority_revoked:
5804:             return None
5805:         try:
5806:             status = actor._status()
5807:         except (OSError, ValueError):
5808:             return None
5809:         returned = status.get("human_return") or {}
5810:         with self.lock:
5811:             if (self.sessions.get(binding.actor_id) is actor and binding.matches(actor) and actor.lease is lease
5812:                     and not self.stopping.is_set() and not actor.authority_revoked and not actor.input_fenced
5813:                     and status.get("holder") == "ai" and not status.get("input_fenced")
5814:                     and status["control_epoch"] == epoch >= lease.control_epoch
5815:                     and returned.get("take_epoch", 0) <= binding.initial_epoch):
5816:                 actor._advance_control_lease(epoch)
5817:                 actor.published_lease = actor.lease
5818:                 return actor.lease
5819: 
5820:     def _check_action(self, context, action):
5821:         # The coordinator holds the actor table stable through fresh admission.
5822:         if context.binding["display_endpoint"].startswith("display:serial-"):
5823:             if not serial_action_allowed(action):
5824:                 return False
5825:         actor = self.sessions.get(context.binding["session_id"])
5826:         if self._session_key_denied(actor, action):
5827:             return False
5828:         observed = actor.observation if actor is not None else None
5829:         kind = action["kind"]
5830:         if observed is None or observed.identity != context.binding["observation_id"]:
5831:             if kind not in RASTER_ACTIONS and kind != "select_window" and clipboard_action(action) is None:
5832:                 return super()._check_action(context, action)
5833:             raise self._invalid_context()
5834:         region = action.get("region")
5835:         if (refused := actor._observation_refusal(observed, action, region)) is not None:
5836:             return refused
5837:         if not actor._observation_allows(observed, action, region):
5838:             return False
5839:         if kind == "click" and action["target"] in getattr(observed, "download_targets", ()):
5840:             # Let the actor record the refusal for this published target.
5841:             return
5842:         if (kind == "click" and observed.target_pages is not None
5843:                 and any(row["id"] == action["target"] and "click" in row["actions"] for row in observed.targets)):
5844:             return
5845:         if kind not in RASTER_ACTIONS:
5846:             return super()._check_action(context, action)
5847:         if kind == "key_visible" and action["keysym"].lower() in _WINDOW_SHORTCUTS:
5848:             return
5849:         if actor.browser is not None and OwnedBrowser.tab_command(observed, action) is not None:
5850:             return
5851:         if actor.browser is not None and OwnedBrowser.visual_edit(observed, action, region):
5852:             return
5853:         try:
5854:             actor._raster_point(observed, action.get("x"), action.get("y"), action.get("mark_id"),
5855:                                 region, action=action)
5856:         except InvalidRequest as error:
5857:             if error.data["reason"] in {"unavailable", "out_of_bounds"}:
5858:                 return False
5859:             raise
5860: 
5861:     def correct(self, tool, data, arguments, identity, *, tried=None):
5862:         with self._contexts_lock, self.lock:
5863:             return super().correct(tool, data, arguments, identity, tried=tried)
5864: 
5865:     def _follow_unsupported(self, tool, reply, arguments, identity):
5866:         """Follow an unoffered action with another spelling in the reply's view, or with an observe."""
5867:         action = self.registry.compact_action(arguments)
5868:         if token := reply.get("context"):
5869:             arguments = {key: arguments[key] for key in ("dry_run", "successor_include", "timeout_ms")
5870:                          if key in arguments} | {"context": token, "action": action}
5871:         data = {"path": "/action/kind", "reason": "unsupported", "next_action": "observe_again"}
5872:         data = self.correct(tool, data, arguments | {"request_id": uuid4().hex}, identity, tried=action)
5873:         return reply | {"send_instead": data["send_instead"]}
5874: 
5875:     def _view_live(self, context):
5876:         return isinstance(self._dynamic_context_snapshot(context), tuple)
5877: 
5878:     def _corrections(self, context, data, action):
5879:         """Name a refused ID, then spell the action in each way that this view may offer."""
5880:         actor = self.sessions[context.binding["session_id"]]
5881:         observed, kind = actor.observation, action.get("kind")
5882:         identifier = action.get("target", action.get("mark_id"))
5883:         x, y = action.get("x"), action.get("y")
5884:         row = next((row for row in observed.targets if row["id"] == identifier), None)
5885:         facts = {}
5886:         if data["reason"] == "unknown_target":
5887:             issuer, noun = self.issued.get(identifier, (None, None))
5888:             if row is not None:
5889:                 facts["received"] = f"{_target_noun(row)} ID of this view"
5890:             elif issuer:
5891:                 origin = "an earlier view of this session" if issuer == actor.identity else "another session"
5892:                 facts["received"] = f"{noun} ID from {origin}"
5893:         if not isinstance(kind, str):
5894:             return facts, ()
5895:         frame = dict(x=0, y=0, w=observed.metadata.get("width"), h=observed.metadata.get("height"))
5896:         # A caret elsewhere would make a whole-frame region stale.
5897:         around = [box for target in observed.targets if type(x) is type(y) is int
5898:                   and 0 <= x - (box := target["box"])["x"] < box["w"] and 0 <= y - box["y"] < box["h"]]
5899:         region = row["box"] if row else min(around, key=lambda box: box["w"] * box["h"], default=frame)
5900:         raster = {"region": region} | action | {
5901:             "kind": {"click": "click_at", "key": "key_visible", "type": "type_visible"}.get(kind, kind)}
5902:         if "target" in raster:
5903:             raster["mark_id"] = raster.pop("target")
5904:         actions = [action, raster]
5905:         if raster.keys() == {"kind", "keysym", "region"} and str(action["keysym"]).lower() == "space":
5906:             actions.append({"kind": "type_visible", "text": " ", "region": raster["region"]})
5907:         if kind == "click_at" and row:
5908:             actions.append({"kind": "click", "target": identifier})
5909:         actions.append({key: value for key, value in action.items() if key != "region"})
5910:         # Only the refusal of type says which receiver a tab needs.
5911:         actions = [each for each in actions if "\t" not in str(each.get("text"))]
5912:         return facts, sorted(actions, key=lambda each: each["kind"] not in context.offers)
5913: 
5914:     def _renewal(self, arguments, named, identity):
5915:         """Observe the live session that the request names, or list the sessions."""
5916:         live = {key: actor for key, actor in self.sessions.items()
5917:                 if identity == self.identity and actor.lease is not None and not actor.closing.is_set()}
5918:         session = named.get("session_id") or next(
5919:             (key for key, actor in live.items() if len(live) == 1 or actor.observation is not None
5920:              and actor.observation.identity == arguments.get("context")), None)
5921:         actor = live.get(session) if isinstance(session, str) else None
5922:         return (OBSERVE, _context(actor.lease)) if actor is not None else (SESSION_LIST, {})
5923: 
5924:     @staticmethod
5925:     def _session_key_denied(actor, action):
5926:         serial_only = action["kind"] == "key" and action["keysym"].lower() == "ctrl+d"
5927:         return ((serial_only and not (isinstance(actor, SerialVmActor) and actor._serial() is not None))
5928:                 or (actor is not None and actor.kind == "browser"
5929:                     and OwnedBrowser.blocks_visual_key(action, owned=actor.browser is not None)))
5930: 
5931:     def _finish_context(self, request, reply, identity, *, publish):
5932:         result = reply["result"]
5933:         observed = result.get("observation", result)
5934:         surface = observed.get("surface") if isinstance(observed, dict) else None
5935:         program = result.get("kind") == "program" or isinstance(surface, dict) and surface.get("kind") == "program"
5936:         with _dispatch_span("request_bookkeeping", enabled=program and request["op"] in {SESSION_OPEN, OBSERVE, PROPOSE}):
5937:             expires_ns = reply.get(_OBSERVATION_EXPIRY)
5938:             reply = self._publish_view(request, reply, identity, publish=publish)
5939:             reply = _nested_view(self._publish_target_cursor(request, reply, expires_ns))
5940:             view = reply["result"].get("observation", reply["result"])
5941:             if isinstance(view, dict) and view.get("targets") and request["op"] in {SESSION_OPEN, OBSERVE, PROPOSE}:
5942:                 self._note_targets(view["targets"], view.get("session_id") or request["context"]["session_id"])
5943:             return reply
5944: 
5945:     def _note_targets(self, targets, session_id):
5946:         with self.lock:
5947:             for row in targets:
5948:                 self.issued.pop(row["id"], None)
5949:                 self.issued[row["id"]] = session_id, _target_noun(row)
5950:             while len(self.issued) > 4096:
5951:                 del self.issued[next(iter(self.issued))]
5952: 
5953:     def _publish_target_cursor(self, request, reply, expires_ns):
5954:         if not reply["ok"]:
5955:             return reply
5956:         result = reply["result"]
5957:         view = result.get("observation", result)
5958:         cursor = request["args"].get("cursor") if request["op"] == OBSERVE else None
5959:         if cursor is None and (not isinstance(view, dict) or view.get("schema") != OBSERVATION_SCHEMA
5960:                                or not view.get("targets_omitted")):
5961:             return reply
5962:         with self.lock:
5963:             actor = self.sessions.get(request["context"].get("session_id") if cursor else view.get("session_id"))
5964:             observed = actor.observation if actor is not None else None
5965:             pages = observed.target_pages if observed is not None else None
5966:             live = (pages is not None and actor._target_pages_current(observed)
5967:                     and observed.identity == view.get("observation_id") and observed.expires_ns == expires_ns)
5968:             if cursor is None:
5969:                 if live and self._view_matches(actor, request, view, expires_ns):
5970:                     return reply | {"next_cursor": pages.cursors[0]}
5971:                 return reply
5972:             index = pages.index(cursor) if live else None
5973:             page = pages.rendered.get(index) if index is not None else None
5974:             if (page is None or view.get("frame_id") != observed.metadata["frame_id"]
5975:                     or not actor.admits(request)):
5976:                 return _reply(request, reply["effective_request_sha256"], Outcome(False, "STALE_FRAME"))
5977:             rows, _ = page
5978:             known = {row["id"] for row in observed.targets}
5979:             newly_offered = tuple(row for row in rows if row["id"] not in known)
5980:             observed.targets += newly_offered
5981:             if downloads := getattr(observed, "page_download_targets", None):
5982:                 observed.download_targets |= downloads.intersection(row["id"] for row in newly_offered)
5983:             if index + 1 < len(pages.cursors):
5984:                 return reply | {"next_cursor": pages.cursors[index + 1]}
5985:             return reply
5986: 
5987:     def _publish_view(self, request, reply, identity, *, publish):
5988:         if not (reply["ok"] or reply["code"] == "UNPROVED" or "observation" in reply["result"]):
5989:             return super()._finish_context(request, reply, identity, publish=publish)
5990:         result = reply["result"]
5991:         nested = result.get("observation")
5992:         observed = nested if nested is not None else result
5993:         if (not publish and nested is None) or observed.get("schema") not in OBSERVATION_SCHEMAS:
5994:             return super()._finish_context(request, reply, identity, publish=publish)
5995:         if nested is None and not isinstance(request, _FacadeRequest):
5996:             with self.lock:
5997:                 actor = self.sessions.get(observed["session_id"])
5998:                 compact = actor is not None and actor.ready_views
5999:             # A full-form view with raster offers keeps the image revocation below.
6000:             # The effect survives in the journaled reply after the live grant is revoked.
6001:             raster = "program-region-change" in observed["capabilities"]["effects"]
6002:             if not compact and not raster:
6003:                 return super()._finish_context(request, reply, identity, publish=publish)
6004:         image = None
6005:         if publish and observed.get("image", {}).get("evidence") is not None:
6006:             from standpoint.mcp import _observation_content
6007: 
6008:             projected, image = _observation_content({"result": observed}, self, identity)
6009:             observed = projected["result"]
6010:         with self._contexts_lock:
6011:             if nested is not None:
6012:                 # The frame or its one-shot token can be spent during image projection.
6013:                 # A cancelled RPC may also have left a live frame with no token issued yet.
6014:                 expires_ns = reply.get(_OBSERVATION_EXPIRY)
6015:                 reply = super()._finish_context(request, reply, identity, publish=publish)
6016:                 with self.lock:
6017:                     actor = self.sessions.get(observed["session_id"])
6018:                     if actor is None or actor.busy or not self._view_matches(actor, request, observed, expires_ns):
6019:                         return _without_view(reply)
6020:                     retained = actor.observation
6021:                 grant = retained.view_grant
6022:                 if grant is not None and (
6023:                         self._session_tokens.get(actor.identity) != grant.token or self._contexts.get(grant.token) is not grant
6024:                         or grant.spent or grant.identity != identity or grant.expires_ns != expires_ns
6025:                         or grant.binding != dict(observed["context"], observation_id=retained.identity)):
6026:                     return _without_view(reply)
6027:                 if not publish:
6028:                     return reply
6029:             if any(action in RASTER_ACTIONS for action in observed["capabilities"]["actions"]):
6030:                 with self.lock:
6031:                     actor = self.sessions.get(observed["session_id"])
6032:                     current = actor.observation if actor is not None else None
6033:                     revoked = (current is not None and current.identity == observed["observation_id"]
6034:                                and not current.raster)
6035:                 if revoked or (image is None and observed.get("image", {}).get("status") == "failed"):
6036:                     observed = self._revoke_raster_view(observed)
6037:                     if nested is None and not observed["capabilities"]["input"]:
6038:                         reply = super()._finish_context(request, reply | {"result": observed}, identity, publish=False)
6039:                         return reply | {"_endpoint_image": image}
6040:             if nested is not None:
6041:                 delivery = super()._finish_context(
6042:                     {"op": OBSERVE, "context": observed["context"], "args": {}, "request_id": request["request_id"]},
6043:                     {"ok": True, "result": observed, _OBSERVATION_EXPIRY: expires_ns}, identity, publish=True)
6044:                 if "context" in delivery:
6045:                     if reply["code"] == "UNPROVED" and getattr(request, "owns_claim", False):
6046:                         # Replays and joined duplicates keep the journaled observe.
6047:                         reply = _original_next_action(reply, "read_result_observation", {"observe"})
6048:                         result = reply["result"]
6049:                     retained.view_grant = self._contexts[delivery["context"]]
6050:                 elif observed["capabilities"]["input"]:
6051:                     return _without_view(reply)
6052:                 reply |= {key: delivery[key] for key in ("context", "context_ttl_ms") if key in delivery}
6053:                 result = result | {"observation": observed}
6054:             else:
6055:                 reply = super()._finish_context(request, reply | {"result": observed}, identity, publish=True)
6056:                 result = reply["result"]
6057:         # MCP already accepts an out-of-band image block from its dispatcher.
6058:         return reply | {"result": result, "_endpoint_image": image}
6059: 
6060:     def _revoke_raster_view(self, observed):
6061:         session_id, observation_id = observed["session_id"], observed["observation_id"]
6062:         with self.lock:
6063:             actor = self.sessions.get(session_id)
6064:             current = actor.observation if actor is not None else None
6065:             matches = current is not None and current.identity == observation_id
6066:             if matches:
6067:                 current.raster = False
6068:                 current.target_pages = None
6069:                 current.text_receiver = None
6070:                 if actor.kind == "program":
6071:                     current.program_raster_actions = frozenset()
6072:                     current.targets = tuple(row for row in current.targets if row["source"] != "visual")
6073:         caps = observed["capabilities"].copy()
6074:         independent_actions = ({"key_visible"} if caps.get("tab_shortcuts") or "select_window" in caps["actions"] else set()) | (
6075:             {"type_visible"} if caps.get("tab_url") else set())
6076:         caps["actions"] = [
6077:             action for action in caps["actions"] if action not in RASTER_ACTIONS or action in independent_actions
6078:         ]
6079:         caps["effects"] = [effect for effect in caps["effects"]
6080:                            if effect not in {"program-region-change", "program-startup-dialog-closed",
6081:                                              *TEXT_RECEIVER_EFFECTS.values()}]
6082:         caps["input"] = bool(caps["actions"])
6083:         if not caps["input"]:
6084:             prior = self._contexts.get(self._session_tokens.get(session_id))
6085:             if prior is not None and (matches or prior.binding["observation_id"] == observation_id):
6086:                 self._forget_context(session_id)
6087:         targets = [row for row in observed["targets"] if row["source"] != "visual"]
6088:         inventory_sha = digest(json_bytes(targets))
6089:         observed = observed | {"capabilities": caps, "targets": targets, "inventory_sha256": inventory_sha}
6090:         observed["limitations"] = [reason for reason in observed["limitations"]
6091:                                    if reason not in TEXT_RECEIVER_LIMITS and not reason.startswith(CLICK_AT_FALLBACK)]
6092:         if (observed.pop("visual_marks", None) or {}).get("labels") == "on_request":
6093:             observed["limitations"] = [reason for reason in observed["limitations"] if reason != "mark_labels_on_request"]
6094:         if "inventory_sha256" in observed.get("structure", {}):
6095:             observed["structure"] = observed["structure"] | {"inventory_sha256": inventory_sha}
6096:         return observed
6097: 
6098:     def _serial_route(self, actor):
6099:         if not isinstance(actor, SerialVmActor) or actor.kind != "vm" or actor.state != "AGENT":
6100:             return False
6101:         serial, allocation = actor.session, actor.allocation
6102:         if (not isinstance(serial, _NativeSerial) or type(serial.native) is not self.serial_factory
6103:                 or actor._serial() is not serial or actor.closing.is_set()
6104:                 or actor.authority_revoked or actor.input_fenced):
6105:             return False
6106:         handle, binding, lease = serial.handle, allocation.vm_binding, actor.lease
6107:         return (handle is not None and handle.serial is serial and allocation.handle is handle
6108:                 and actor.principal == self.identity and lease is not None and lease.session_id == actor.identity
6109:                 and (lease.holder_kind, lease.holder) == (self.identity.caller, self.identity.agent_instance)
6110:                 and lease.incarnation == allocation.incarnation == serial.generation == serial.id
6111:                 and isinstance(binding, dict) and binding.get("session") == serial.id
6112:                 and binding.get("preparation_id") == handle.preparation_id
6113:                 and binding.get("preparation_revision") == handle.revision
6114:                 and binding.get("registration_digest") == handle.record_digest
6115:                 and binding.get("guest") == {"pid": handle.launcher.pid, "birth": handle.launcher.birth}
6116:                 and binding.get("console") == {"kind": "serial", "generation": serial.generation})
6117: 
6118:     def _project_run_routes(self, result):
6119:         # Refresh even on request-id replay. Never hold the actor table lock
6120:         # during the native checks or replace an outstanding observation.
6121:         with self.lock:
6122:             candidates = [(a, a.session, a.lease) for a in self.sessions.values()
6123:                           if self._serial_route(a) and not a.busy]
6124:         verified = []
6125:         for actor, serial, lease in candidates:
6126:             try:
6127:                 if serial.native.status(serial.generation) == lease.control_epoch:
6128:                     verified.append((actor, serial, lease))
6129:             except (OSError, ValueError):
6130:                 continue
6131:         with self.lock:
6132:             result = dict(result)
6133:             result.pop("run", None)
6134:             if self.registry.run_capabilities is not None and self.registry.run_capabilities.get("available") is False:
6135:                 result["run"] = deepcopy(self.registry.run_capabilities)
6136:             elif self.registry.run_capabilities is not None:
6137:                 run = result["run"] = deepcopy(self.registry.run_capabilities)
6138:                 run.pop("serial_sessions", None)
6139:                 sessions = {a.identity: serial.room for a, serial, lease in verified
6140:                             if self.sessions.get(a.identity) is a and not a.busy and a.session is serial
6141:                             and a.lease is lease and self._serial_route(a)}
6142:                 if sessions and not self.stopping.is_set():
6143:                     run["min_room_ms"]["serial"] = max(sessions.values())
6144:                     run["serial_sessions"] = sorted(sessions)
6145:                     return result
6146:             result["blockers"] = [*result["blockers"], "serial_run_unavailable"]
6147:             return result
6148: 
6149:     def _capabilities(self, request):
6150:         from standpoint.control import _host_calibration
6151:         from standpoint.mcp import build_identity
6152: 
6153:         tool_map = _CONTRACTS.tool_map
6154:         prepared_vm = self.vm_actor is not None and self.vm_registry is not None
6155:         lanes = {}
6156:         for op in self.registry._operations:
6157:             for action in tool_map["operations"][op].get("actions", ()):
6158:                 if action["status"] != "active" or "D" not in action["profiles"]:
6159:                     continue
6160:                 for surface in action["surfaces"]:
6161:                     if surface != "VM" or prepared_vm:
6162:                         lanes.setdefault(surface, set()).add(action["lane"])
6163:         blockers = ["adapter_unsupported"]
6164:         if not prepared_vm:
6165:             blockers.append("prepared_vm_unavailable")
6166:         result = build_identity() | {
6167:             "active_lanes": {surface: sorted(names) for surface, names in lanes.items()},
6168:             "blockers": blockers,
6169:             "limitations": ["native_input_executor_required", "browser_semantic_input_requires_owned_chrome",
6170:                             "prepared_vm_requires_verified_assets"],
6171:             "async_sessions": True,
6172:             "host_calibration": _host_calibration(),
6173:             "tool_map_version": tool_map["version"],
6174:             "tool_map_sha256": _CONTRACTS.tool_map_sha256,
6175:         }
6176:         if request["args"].get("detail", False):
6177:             result["tool_map"] = tool_map
6178:         return Outcome(True, "OK", result)
6179: 
6180:     def _launch_list(self, request):
6181:         args = request["args"]
6182:         if args["kind"] == "vm" and self.vm_registry is not None:
6183:             return self._list_prepared_vms(args)
6184:         if args["kind"] == "browser":
6185:             inventory = self.browsers
6186:         elif args["kind"] == "program":
6187:             inventory = self.programs
6188:         else:
6189:             return Outcome(False, "UNSUPPORTED_CAPABILITY")
6190:         try:
6191:             from standpoint._native import HostError
6192:         except ImportError:
6193:             return Outcome(False, "LAUNCH_INVENTORY_UNAVAILABLE")
6194:         try:
6195:             result = inventory.list(**{key: value for key, value in args.items() if key != "kind"})
6196:             if args.get("include_profiles") is True:
6197:                 result["persistent"] = persistent_inventory()
6198:         except InvalidCursor:
6199:             return Outcome(False, "INVALID_CURSOR")
6200:         except LaunchUnavailable as error:
6201:             return Outcome(False, error.code)
6202:         except (HostError, ImportError, OSError, ValueError, TypeError, KeyError):
6203:             return Outcome(False, "LAUNCH_INVENTORY_UNAVAILABLE")
6204:         return Outcome(True, "OK", result)
6205: 
```
