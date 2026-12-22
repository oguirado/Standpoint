# standpoint/coordinator.py, lines 6733 to 7294, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/coordinator.py

```text
6733:     def _original_result(self, request, sha, terminal, deadline, pending):
6734:         result = _past_result(terminal["result"])
6735:         evidence = terminal["evidence"]
6736:         code, ok = terminal["code"], terminal["ok"]
6737:         detail = terminal.get("error_detail")
6738:         if code == "REFUSED" and not result and (detail or {}).get("reason") == "deadline":
6739:             result.update(status="REFUSED", dispatch_count=0, reason="deadline")
6740:         if terminal["op"] == PROPOSE and result.get("delivery", {}).get("status") == "unknown":
6741:             proposal_id = result.get("proposal_id")
6742:             with self.lock:
6743:                 pair = next(((actor, actor.proposals[proposal_id])
6744:                              for actor in (*self.sessions.values(), *getattr(self, "closed_sessions", {}).values())
6745:                              if proposal_id in actor.proposals), None)
6746:                 if pair is not None:
6747:                     actor, proposal = pair
6748:                     if proposal.request_id != terminal["request_id"]:
6749:                         return _reply(request, sha, Outcome(False, "UNCERTAIN_OUTCOME"))
6750:                     future = None
6751:                     recovery = proposal.recovery
6752:                     if recovery is not None and (request["request_id"] == recovery[0] or not recovery[1].done()):
6753:                         future = recovery[1]
6754:                     elif (actor.session is not None and actor.state != "CLOSED" and not self.stopping.is_set()
6755:                           and proposal.outcome is not None
6756:                           and proposal.outcome.result.get("delivery", {}).get("status") == "unknown"):
6757:                         if actor.busy:
6758:                             return pending
6759:                         actor.pending_jobs += 1
6760:                         future = actor.pool.submit(copy_context().run, self._recover_proposal, actor, proposal)
6761:                         proposal.recovery = (request["request_id"], future)
6762:             if pair is not None:
6763:                 if future is not None:
6764:                     try:
6765:                         future.result(timeout=max(0, deadline - time.monotonic()))
6766:                     except TimeoutError:
6767:                         return pending
6768:                 recovered = proposal.outcome
6769:                 if recovered is not None:
6770:                     result, evidence = _past_result(recovered.result), recovered.evidence
6771:                     code, ok, detail = recovered.code, recovered.ok, recovered.error_detail
6772:         if terminal["op"] in {SESSION_OPEN, SESSION_RESUME}:
6773:             result = {key: value for key, value in result.items() if key != "context" and key not in BOUND}
6774:         elif terminal["op"] == OBSERVE:
6775:             result = {key: result[key] for key in ("session_id", "observation_id") if key in result}
6776:             evidence = ()
6777:         result.update(original_request_id=terminal["request_id"])
6778:         action = "observe" if code == "OK" and terminal["op"] == OBSERVE else _NEXT_ACTION.get(code, "inspect_session")
6779:         contextual = terminal["op"] in {SESSION_OPEN, SESSION_RESUME, PROPOSE} and code in {"OK", "SETTLED", "UNPROVED"}
6780:         if (contextual or code == "HOLD") and detail:
6781:             action = detail.get("next_action", action)
6782:         result.setdefault("next_action", action)
6783:         reply = _reply(request, sha, Outcome(ok, code, result, evidence, detail))
6784:         return _original_next_action(reply, "inspect_session", {"observe"}) if contextual else reply
6785: 
6786:     def _replay_targets(self, request, saved, actor):
6787:         op = request["op"]
6788:         if op in {CAPABILITIES, LAUNCH_LIST}:
6789:             return {}
6790:         if op == SESSION_LIST:
6791:             targets = {}
6792:             for entry in saved["result"]["sessions"]:
6793:                 listed = self.sessions.get(entry["session_id"])
6794:                 state = entry["state"]
6795:                 if listed is None or state not in {"AGENT", "BUSY", "HUMAN", "HOLD", "CLOSED", "INPUT_UNCERTAIN"}:
6796:                     return None
6797:                 current = listed.snapshot()["state"]
6798:                 if current != state and (state, current) != ("AGENT", "BUSY"):
6799:                     return None
6800:                 if state in {"AGENT", "BUSY"} and listed.input_fenced:
6801:                     return None
6802:                 if state != "CLOSED":
6803:                     targets[listed] = "AGENT" if state == "BUSY" else state
6804:             return targets
6805:         if op == SESSION_OPEN:
6806:             actor = self.sessions.get(saved["result"]["session_id"])
6807:         if actor is None or not actor.matches_replay(request, saved):
6808:             return None
6809:         return {} if op == SESSION_CLOSE else {actor: "INPUT_UNCERTAIN" if actor.input_fenced else "AGENT"}
6810: 
6811:     def _check_replay(self, request, sha, saved, actor, targets, checks, historical, deadline):
6812:         done, pending = wait(checks, timeout=max(0, deadline - time.monotonic()))
6813:         with self.lock:
6814:             if (self.stopping.is_set() or self._replay_targets(request, saved, actor) != targets
6815:                     or any(not check.result() for check in done)):
6816:                 return historical
6817:             if pending or any(target.busy for target in targets):
6818:                 if getattr(request, "opaque_claim", None) is not None:
6819:                     return historical
6820:                 return _reply(request, sha, _hold("replay", "session_status_pending", "wait_original", retry_after_ms=50))
6821:             if request["op"] == SESSION_OPEN:
6822:                 actor = self.sessions.get(saved["result"]["session_id"])
6823:             if "observation" in saved["result"] and time.monotonic() >= deadline:
6824:                 saved = _without_view(saved)
6825:             return self._publish_context(actor, request, sha, saved)
6826: 
6827:     def _dispatch(self, request, identity):
6828:         keys = {request["request_id"]}
6829:         if original := request["args"].get("original_request_id"):
6830:             keys.add(original)
6831:         with self._track_requests(keys, request=request):
6832:             # Durable replies can predate structured error details.
6833:             reply = _with_error_detail(self._dispatch_request(request, identity))
6834:             if request["op"] == CAPABILITIES and reply["code"] == "OK":
6835:                 reply = dict(reply, result=self._project_run_routes(reply["result"]))
6836:             return reply
6837: 
6838:     def dispatch_mcp(self, tool, params, identity):
6839:         if tool == RUN_TOOL:
6840:             from standpoint.mcp import _Call
6841: 
6842:             call = _Call(time.monotonic_ns(), {"name": tool, "arguments": params})
6843:             try:
6844:                 reply = self.dispatch_mcp_call(tool, params, identity, call)
6845:                 reply.pop("_run_measurements", None)
6846:                 return reply
6847:             finally:
6848:                 call.finish()
6849:         return self.dispatch_mcp_call(tool, params, identity, None)
6850: 
6851:     def dispatch_mcp_call(self, tool, params, identity, call):
6852:         from standpoint.mcp import _dispatch_bound_call
6853: 
6854:         if tool == RUN_TOOL:
6855:             params = self.registry.from_mcp(tool, params, identity)
6856:             return self.handlers[RUN](params, identity, call)
6857:         with self._mcp_reply_scope(params) as admitted:
6858:             if admitted:
6859:                 reply = _dispatch_bound_call(self, tool, params, identity, call)
6860:                 return (self._follow_unsupported(tool, reply, params, identity)
6861:                         if (reply["op"], reply["code"]) == (PROPOSE, "UNSUPPORTED_CAPABILITY") else reply)
6862:             # A late call must not resolve an opaque token or look up a replay in SQLite.
6863:             request = self.registry.from_mcp(tool, params, identity)
6864:             return _with_error_detail(self._dispatch_request(request, identity))
6865: 
6866:     def _mcp_reply_scope(self, params):
6867:         request_id = params.get("request_id") if isinstance(params, dict) else None
6868:         return (self._track_requests({request_id}) if isinstance(request_id, str)
6869:                 else nullcontext(not self.stopping.is_set()))
6870: 
6871:     def _opaque_cleanup_grant(self, scope, token, identity):
6872:         with self.lock:
6873:             for actor in self.sessions.values():
6874:                 if actor.cleanup_grant is None or actor.state == "CLOSED":
6875:                     continue
6876:                 owner, grant = actor.cleanup_grant
6877:                 if owner == scope and grant.token == token and grant.identity == identity:
6878:                     return grant
6879:         return None
6880: 
6881:     @contextmanager
6882:     def _track_requests(self, keys, *, request=None):
6883:         with self.lock:
6884:             registered = not self.stopping.is_set()
6885:             if registered:
6886:                 # A verification can be admitted before it has a reply to retain its proposal.
6887:                 if request is not None and request["op"] == WAIT_VERIFY:
6888:                     session = request["context"].get("session_id")
6889:                     actor = self.sessions.get(session) or self.closed_sessions.get(session)
6890:                     if actor is not None:
6891:                         proposal = actor.proposals.get(request["args"].get("proposal_id"))
6892:                         if proposal is not None and proposal.context == request["context"]:
6893:                             keys.add(proposal.request_id)
6894:                 self.active_requests.update(keys)
6895:                 if self.active_requests:
6896:                     self.calls_finished.clear()
6897:         try:
6898:             yield registered
6899:         finally:
6900:             if registered:
6901:                 with self.lock:
6902:                     for key in keys:
6903:                         self.active_requests[key] -= 1
6904:                         if self.active_requests[key] == 0:
6905:                             del self.active_requests[key]
6906:                     if not self.stopping.is_set() and self.requests.admissions >= _JOURNAL_BATCH:
6907:                         try:
6908:                             self._trim_journal()
6909:                         except (OSError, sqlite3.Error, ValueError):
6910:                             # The next sweep can retry a transient storage failure.
6911:                             pass
6912:                     if not self.active_requests:
6913:                         self.calls_finished.set()
6914: 
6915:     def _dispatch_request(self, request, identity):
6916:         started = getattr(request, "started", time.monotonic())
6917:         # Live admission compares the actual published entry under the context lock.
6918:         opaque = getattr(request, "opaque_claim", None)
6919:         caller = request if isinstance(request, _TimedRequest) else _TimedRequest(request)
6920:         request = deepcopy(caller)
6921:         request.started = started
6922:         request_id, op = request["request_id"], request["op"]
6923:         program = op == SESSION_OPEN and request["args"]["launch"]["kind"] == "program"
6924:         if "timeout_ms" not in request["args"]:
6925:             with _dispatch_span("request_bookkeeping", enabled=program):
6926:                 request.scale = _request_scale()
6927:         deadline = self._response_deadline(request)
6928:         request.deadline = deadline
6929:         try:
6930:             sha = digest(canonical(request))
6931:         except ValueError:
6932:             raise InvalidRequest(-32602) from None
6933:         if op == WAIT_VERIFY and "original_request_id" in request["args"]:
6934:             return self._wait_original(request, identity, sha, deadline)
6935:         call = getattr(request, "mcp_call", None)
6936:         with (self._contexts_lock if opaque is not None else nullcontext()), self.lock:
6937:             if identity != self.identity:
6938:                 return _reply(request, sha, _no_lease("session_not_on_connection"))
6939:             if self.stopping.is_set():
6940:                 return _reply(request, sha, _no_lease("connection_closing"))
6941:             if opaque is not None and opaque.scope != self._context_scope:
6942:                 raise self._invalid_context()
6943:             session_id = request["context"].get("session_id")
6944:             actor = self.sessions.get(session_id)
6945:             program = program or (op in {OBSERVE, PROPOSE} and getattr(actor, "kind", None) == "program")
6946:             saved = None
6947:             if opaque is not None:
6948:                 with _dispatch_span("request_bookkeeping", enabled=program):
6949:                     saved = self.requests.lookup(request_id, sha, opaque=opaque)
6950:             if saved == "REQUEST_ID_CONFLICT":
6951:                 return _reply(request, sha, Outcome(False, saved))
6952:             if actor is None:
6953:                 closed = self.closed_sessions.get(session_id)
6954:                 if closed is not None:
6955:                     if op not in {SESSION_CLOSE, PROPOSE, WAIT_VERIFY}:
6956:                         return _reply(request, sha, _no_lease("session_closed"))
6957:                     actor = closed
6958:                 elif not _unbound(request) and not (opaque is not None and isinstance(saved, dict)):
6959:                     return _reply(request, sha, _no_lease("session_not_on_connection"))
6960:             denial = (actor.lease_refusal(request) if isinstance(actor, SessionActor) else
6961:                       _no_lease("session_closed" if isinstance(actor, _ClosedSession) else "lease_unavailable"))
6962:             denied = _reply(request, sha, denial)
6963:             if opaque is None:
6964:                 with _dispatch_span("request_bookkeeping", enabled=program):
6965:                     saved = self.requests.lookup(request_id, sha)
6966:                 if saved == "REQUEST_ID_CONFLICT":
6967:                     return _reply(request, sha, Outcome(False, saved))
6968:             polling = (op == WAIT_VERIFY and isinstance(saved, dict) and saved["result"].get("status") == "pending")
6969:             if saved == "UNCERTAIN_OUTCOME" and request_id in self.listing:
6970:                 stage = "session_list" if op == SESSION_LIST else op
6971:                 return _reply(request, sha, _hold(stage, "original_request_pending", "retry_original",
6972:                                                  retry_after_ms=50))
6973:             if request_id in self.flights:
6974:                 running = self.flights[request_id]
6975:                 if op == WAIT_VERIFY and (actor is not running or not running.admits(request)):
6976:                     return denied
6977:                 # Only a duplicate of the admitted operation can join its work.
6978:                 # Neither a retry nor a later view registration extends its budget.
6979:                 if op == SESSION_OPEN and "ready_include" in request["args"]:
6980:                     deadline = min(deadline, running.open_deadline)
6981:                 elif (op == PROPOSE and running.proposal is not None and running.proposal.request_id == request_id
6982:                       and running._wants_successor(request) and not self.proposal_ready[request_id].is_set()):
6983:                     deadline = min(deadline, self.proposal_ready[request_id].deadline)
6984:                 else:
6985:                     return self._accepted(request, sha, running)
6986:                 if time.monotonic() >= deadline:
6987:                     return self._accepted(request, sha, running)
6988:                 actor, future = running, self.responses[request_id][1]
6989:             elif polling:
6990:                 if not actor.admits(request):
6991:                     return denied
6992:                 if actor.state == "CLOSED":
6993:                     reply = _reply(request, sha, actor.verify(request))
6994:                     self.requests.finish_wait(request_id, sha, saved, reply)
6995:                     return reply
6996:                 if actor.busy:
6997:                     proposal = actor.proposals[request["args"]["proposal_id"]]
6998:                     if (outcome := self._draining_outcome(proposal)) is not None:
6999:                         reply = _reply(request, sha, outcome)
7000:                         self.requests.finish_wait(request_id, sha, saved, reply)
7001:                         actor.expired_proposals.discard(proposal.identity)
7002:                         return reply
7003:                     return saved if proposal.outcome is None else _reply(
7004:                         request, sha, _hold("verification", "session_busy", "wait_verify", retry_after_ms=50))
7005:                 actor.pending_jobs += 1
7006:                 self.flights[request_id] = actor
7007:                 future = actor.pool.submit(copy_context().run, self._run, actor, request, sha, pending=saved)
7008:                 self.responses[request_id] = (op, future)
7009:             elif isinstance(saved, dict):
7010:                 if op == PROPOSE and _unsent_refusal(saved["code"], saved["result"]):
7011:                     saved = _without_view(saved)
7012:                 if opaque is not None:
7013:                     if op == SESSION_CLOSE:
7014:                         return saved
7015:                     historical = dict(saved, result=_past_result(saved["result"]))
7016:                 else:
7017:                     historical = (_reply(request, sha, Outcome(False, "STALE_FRAME"))
7018:                                   if op == OBSERVE and "cursor" in request["args"] and saved["ok"] else denied)
7019:                 if not saved["ok"] and not (op in {PROPOSE, WAIT_VERIFY} and saved["code"] == "UNPROVED"):
7020:                     if opaque is not None:
7021:                         return historical
7022:                     return saved if actor is None or actor.admits(request) else denied
7023:                 if op in {PROPOSE, WAIT_VERIFY}:
7024:                     proposal = actor.proposals.get(saved["result"].get("proposal_id")) if actor is not None else None
7025:                     if proposal is not None and request["context"] == proposal.context:
7026:                         historical = dict(saved, result=_past_result(saved["result"]))
7027:                 targets = self._replay_targets(request, saved, actor)
7028:                 if targets is None:
7029:                     return historical
7030:                 if not targets:
7031:                     return saved
7032:                 if any(target.busy or (target.replay_check is not None and not target.replay_check.done())
7033:                        for target in targets):
7034:                     if opaque is not None:
7035:                         return historical
7036:                     return _reply(request, sha, _hold("replay", "session_busy", "wait_original", retry_after_ms=50))
7037:                 checks = []
7038:                 view_request = request_id if "observation" in saved["result"] else None
7039:                 for target, state in targets.items():
7040:                     target.replay_check = target.pool.submit(target.replay_status, state, observation=op == OBSERVE,
7041:                                                              view_request=view_request)
7042:                     checks.append(target.replay_check)
7043:             else:
7044:                 if saved is not None:
7045:                     if (saved == "UNCERTAIN_OUTCOME" and op == SESSION_CLOSE and not request["dry_run"]
7046:                             and actor.state == "CLOSED" and actor.admits(request)):
7047:                         return self._record(request, sha, actor.close())
7048:                     return _reply(request, sha, Outcome(False, saved))
7049:                 if opaque is not None:
7050:                     current = self._contexts.get(opaque.context.token)
7051:                     if op == SESSION_CLOSE:
7052:                         cleanup = getattr(actor, "cleanup_grant", None)
7053:                         retained = cleanup is not None and (cleanup[0], cleanup[1].token) == (
7054:                             opaque.scope, opaque.context.token)
7055:                         if (isinstance(actor, _ClosedSession)
7056:                                 or (current is None and not retained)):
7057:                             return denied
7058:                     else:
7059:                         status = self._dynamic_context_snapshot(current if current is not None else opaque.context)
7060:                         # The unlocked native check belongs only to its original publication.
7061:                         if current is not opaque.context:
7062:                             if isinstance(status, tuple) or status == "HOLD":
7063:                                 status = "STALE_FRAME"
7064:                         else:
7065:                             native = getattr(request, "opaque_status", "STALE_FRAME")
7066:                             if isinstance(status, tuple) or (
7067:                                     status in {"STALE_FRAME", "HOLD"} and native in {"NO_LEASE", "INPUT_UNCERTAIN"}):
7068:                                 status = native
7069:                         if status == "NO_LEASE":
7070:                             return denied
7071:                         if status is not True:
7072:                             return _reply(request, sha, _opaque_proposal_refusal(status))
7073:                         allowed = self._check_action(current, request.opaque_action)
7074:                         if isinstance(allowed, Outcome):
7075:                             return _reply(request, sha, allowed)
7076:                         if allowed is False:
7077:                             return _reply(request, sha, Outcome(False, "UNSUPPORTED_CAPABILITY"))
7078:                 if actor is not None and not actor.admits(request):
7079:                     return denied
7080:                 if op == PROPOSE and not (isinstance(actor, SessionActor) and actor.input_fenced):
7081:                     decision = request["args"]["decision"]
7082:                     action = decision["action"]
7083:                     expectation = decision.get("expectation", {})
7084:                     observed = actor.observation if isinstance(actor, SessionActor) else None
7085:                     if getattr(request, "capability_denied", False) or self._session_key_denied(actor, action):
7086:                         return _reply(request, sha, Outcome(False, "UNSUPPORTED_CAPABILITY"))
7087:                     if (observed is not None and observed.identity == request["context"]["observation_id"]
7088:                             and observation_remaining_ns(observed.expires_ns) > 0):
7089:                         region = expectation.get("region")
7090:                         if (refused := actor._observation_refusal(observed, action, region)) is not None:
7091:                             return _reply(request, sha, refused)
7092:                         if not actor._observation_allows(observed, action, region,
7093:                                                          expectation_kind=expectation.get("kind")):
7094:                             return _reply(request, sha, Outcome(False, "UNSUPPORTED_CAPABILITY"))
7095:                 opening = (op == SESSION_OPEN and not request["dry_run"]
7096:                            and len(set(self.flights.values()) | set(self.sessions.values())) < self.max_open_sessions)
7097:                 with _dispatch_span("request_bookkeeping", enabled=program):
7098:                     claim = self.requests.claim(request_id, sha, opaque=opaque, opening=opening)
7099:                 if claim is not None:
7100:                     return _reply(request, sha, Outcome(False, "UNCERTAIN_OUTCOME"))
7101:                 caller.owns_claim = True
7102:                 if opaque is not None and op == PROPOSE:
7103:                     spend = current if not request["dry_run"] else None
7104:                     if call is not None and (reason := call.admit(spend)) is not None:
7105:                         from standpoint.mcp import _interrupted_reply
7106: 
7107:                         reply = _interrupted_reply(request, sha, reason)
7108:                         self.requests.complete(request_id, sha, reply)
7109:                         return reply
7110:                     if call is None and spend is not None:
7111:                         spend.spent = True
7112:                 if op == SESSION_CLOSE and isinstance(actor, _ClosedSession):
7113:                     # A dry-run reply has no session ID for the journal sweep to read.
7114:                     actor.close_request_id = request_id
7115:                 if request["dry_run"]:
7116:                     return self._record(request, sha, _hold(op, "dry_run", "submit_new_request"))
7117:                 if op == CAPABILITIES:
7118:                     return self._record(request, sha, self.handlers[op](request))
7119:                 if op in {SESSION_LIST, LAUNCH_LIST}:
7120:                     self.listing.add(request_id)
7121:                 else:
7122:                     if op == SESSION_OPEN:
7123:                         if not opening:
7124:                             return self._record(request, sha, _capacity_hold("session_open", "active_session_limit"))
7125:                         actor_type = (self.vm_actor if request["args"]["launch"]["kind"] == "vm" and self.vm_actor
7126:                                       else SessionActor)
7127:                         if request["args"]["launch"]["kind"] == "receiver":
7128:                             actor_type = _ReceiverActor
7129:                         actor = actor_type(self.identity, self.allocate, self.stopping, self.images, self.requests)
7130:                         actor.open_deadline = deadline
7131:                         if isinstance(actor, SerialVmActor):
7132:                             actor.serial_factory = self.serial_factory
7133:                         actor.open_request_id = request_id
7134:                     elif actor.state == "CLOSED":
7135:                         outcome = actor.close() if op == SESSION_CLOSE else actor.verify(request)
7136:                         return self._record(request, sha, outcome)
7137:                     elif op == SESSION_CLOSE and not actor.closing.is_set():
7138:                         lease = actor.lease
7139:                         if lease.admits(request, actor.principal) or actor._published_admits(request, lease):
7140:                             actor.request_close(request)
7141:                     elif actor.busy and not (op == OBSERVE and actor.pending_jobs == 1
7142:                                              and (view := actor.successor_view) is not None and view.abandoned):
7143:                         if op == WAIT_VERIFY:
7144:                             proposal = actor.proposals[request["args"]["proposal_id"]]
7145:                             if (outcome := self._draining_outcome(proposal)) is not None:
7146:                                 return self._record(request, sha, outcome)
7147:                             if proposal.outcome is None:
7148:                                 return self._record(request, sha, actor.pending_verification(proposal))
7149:                         return self._record(request, sha, _hold("dispatch", "session_busy", "submit_new_request",
7150:                                                                retry_after_ms=50))
7151:                     actor.pending_jobs += 1
7152:                     self.flights[request_id] = actor
7153:                     if op == PROPOSE:
7154:                         self.proposal_ready[request_id] = _ProposalReady(deadline)
7155:                     future = actor.pool.submit(copy_context().run, self._run, actor, request, sha)
7156:                     self.responses[request_id] = (op, future)
7157:                     if call is not None:
7158:                         # The durable claim's owner outlives the RPC response budget.
7159:                         call.follow(future)
7160:         if isinstance(saved, dict) and not polling:
7161:             return self._check_replay(request, sha, saved, actor, targets, checks, historical, deadline)
7162:         if op in {SESSION_LIST, LAUNCH_LIST}:
7163:             try:
7164:                 outcome = self._list(request) if op == SESSION_LIST else self.handlers[op](request)
7165:                 with self.lock:
7166:                     if self.stopping.is_set():
7167:                         outcome = _no_lease("connection_closing")
7168:                     return self._record(request, sha, outcome)
7169:             finally:
7170:                 with self.lock:
7171:                     self.listing.remove(request_id)
7172:         try:
7173:             reply = future.result(timeout=max(0, deadline - time.monotonic()))
7174:             with _dispatch_span("request_bookkeeping", enabled=program), self.lock:
7175:                 return self._publish_context(actor, request, sha, reply)
7176:         except TimeoutError:
7177:             with self.lock:
7178:                 if request_id in self.flights:
7179:                     return self._accepted(request, sha, actor)
7180:                 # The terminal is durable before the executor marks its future done.
7181:                 return self._publish_context(actor, request, sha, self._recorded_reply(request, sha))
7182: 
7183:     def shutdown(self):
7184:         deadline = time.monotonic() + _SHUTDOWN_SECONDS
7185:         if not self.shutdown_lock.acquire(timeout=_SHUTDOWN_SECONDS):
7186:             return False
7187:         try:
7188:             if not self.closed:
7189:                 self.closed = self._shutdown(deadline)
7190:             return self.closed
7191:         finally:
7192:             self.shutdown_lock.release()
7193: 
7194:     @staticmethod
7195:     def _shutdown_proved(actor, future):
7196:         try:
7197:             return future.result() is True and actor.state == "CLOSED" and not actor.busy
7198:         except Exception:
7199:             return False
7200: 
7201:     def _finish_shutdown(self, deadline):
7202:         outstanding = {future: actor for actor, future in self._shutdown_jobs.items()}
7203:         disposals = self._shutdown_disposals
7204:         proved = True
7205:         while outstanding:
7206:             done, _ = wait(outstanding, timeout=max(0, deadline - time.monotonic()), return_when=FIRST_COMPLETED)
7207:             if not done:
7208:                 for actor in outstanding.values():
7209:                     actor.cleanup_timed_out = True
7210:                 proved = False
7211:                 break
7212:             for future in done:
7213:                 actor = outstanding.pop(future)
7214:                 if self._shutdown_proved(actor, future):
7215:                     continue
7216:                 proved = False
7217:                 dispose = getattr(actor.allocation, "dispose", None)
7218:                 if dispose is not None and actor not in disposals:
7219:                     finalizer = _SessionExecutor("standpoint-dispose")
7220:                     disposals[actor] = finalizer.submit(dispose)
7221:                     finalizer.shutdown(wait=False)
7222:         wait(disposals.values(), timeout=max(0, deadline - time.monotonic()))
7223:         return proved
7224: 
7225:     def _shutdown(self, deadline):
7226:         from standpoint.cli import _record_transport_shutdown
7227: 
7228:         self.stopping.set()
7229:         _record_transport_shutdown(self.state, self.images.directory_identity)
7230:         jobs = self._shutdown_jobs
7231:         # Leave time for resident termination and reaping when removal stays unproved.
7232:         retry_deadline = deadline - _SHUTDOWN_SECONDS / 2
7233:         # EOF calls shutdown once. Give completed failures one retry in the same budget.
7234:         for attempt in range(2):
7235:             lock_deadline = retry_deadline if attempt else deadline
7236:             if not self.lock.acquire(timeout=max(0, lock_deadline - time.monotonic())):
7237:                 if attempt:
7238:                     self._finish_shutdown(deadline)
7239:                 return False
7240:             try:
7241:                 actors = set(self.sessions.values()) | set(self.flights.values()) | jobs.keys()
7242:                 for actor in actors:
7243:                     actor.closing.set()
7244:                     # An earlier cleanup retry may clear the attribute meanwhile.
7245:                     session = actor.session
7246:                     if isinstance(session, _NativeSerial):
7247:                         session.native.stop()
7248:                     previous = jobs.get(actor)
7249:                     if previous is None:
7250:                         # Serialize the first cleanup behind all admitted operations.
7251:                         if actor.state != "CLOSED" or actor.busy:
7252:                             actor._defer_disposal = True
7253:                             jobs[actor] = actor.pool.submit(actor.shutdown)
7254:                         actor.pool.shutdown(wait=False)
7255:                     elif (previous.done() and actor not in self._shutdown_disposals
7256:                           and not self._shutdown_proved(actor, previous) and time.monotonic() < retry_deadline):
7257:                         # Never reopen the input queue or duplicate a still-running cleanup.
7258:                         retry = _SessionExecutor("standpoint-cleanup")
7259:                         jobs[actor] = retry.submit(actor.shutdown)
7260:                         retry.shutdown(wait=False)
7261:             finally:
7262:                 self.lock.release()
7263: 
7264:             _, pending = wait(jobs.values(), timeout=max(0, retry_deadline - time.monotonic()))
7265:             if pending or all(self._shutdown_proved(actor, future) for actor, future in jobs.items()):
7266:                 break
7267:             if time.monotonic() >= retry_deadline:
7268:                 break
7269:         if not self._finish_shutdown(deadline):
7270:             return False
7271:         if not self.calls_finished.wait(timeout=max(0, deadline - time.monotonic())):
7272:             return False
7273:         with ExitStack() as locks:
7274:             for lock in (self._contexts_lock, self.lock):
7275:                 if not lock.acquire(timeout=max(0, deadline - time.monotonic())):
7276:                     return False
7277:                 locks.callback(lock.release)
7278:             if self.active_requests or not all(self._shutdown_proved(actor, future) for actor, future in jobs.items()):
7279:                 return False
7280:             if not self.requests.lock.acquire(timeout=max(0, deadline - time.monotonic())):
7281:                 return False
7282:             try:
7283:                 self.retained_state = self.images.sweep(set(), shutdown=True)
7284:             except (OSError, ValueError):
7285:                 return False
7286:             finally:
7287:                 self.requests.lock.release()
7288:             self.clear_action_contexts()
7289:             self.sessions.clear()
7290:             self.closed_sessions.clear()
7291:             self.run_bindings.clear()
7292:             jobs.clear()
7293:             RequestStore._locks.pop(self.requests.path.resolve(), None)
7294:             return True
```
