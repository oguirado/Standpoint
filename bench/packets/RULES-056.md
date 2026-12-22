# standpoint/coordinator.py, lines 5103 to 5694, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/coordinator.py

```text
5103:     def replay_status(self, state, *, observation=False, view_request=None):
5104:         if state == "HOLD":
5105:             self._live(read_only=True)
5106:             return self.state == "HOLD"
5107:         if state in {"AGENT", "INPUT_UNCERTAIN"}:
5108:             fenced = state == "INPUT_UNCERTAIN"
5109:             if self.input_fenced != fenced or not self._live(read_only=fenced):
5110:                 return False
5111:             # A stale optional view does not invalidate the original effect or
5112:             # its live session lease. Never retire a newer request's frame.
5113:             current = self.observation
5114:             if (view_request is not None and current is not None and current.request_id == view_request
5115:                     and not self._current_observation(current)):
5116:                 self._retire_observation()
5117:             if observation:
5118:                 if current is None or not self._current_observation(current):
5119:                     self._retire_observation()
5120:                     return False
5121:                 if fenced:
5122:                     try:
5123:                         status = self._status()
5124:                     except (ValueError, OSError):
5125:                         self._retire_observation()
5126:                         return False
5127:                     holder_is_ai = status.get("holder") == "ai" and status.get("input_fenced", False) is False
5128:                     if ((not holder_is_ai and not self._native_input_fence(status))
5129:                             or status["control_epoch"] != current.metadata["control_epoch"]):
5130:                         self._retire_observation()
5131:                         return False
5132:             return True
5133:         try:
5134:             return self._native_custody().get("holder") == "human"
5135:         except (ValueError, OSError):
5136:             return False
5137: 
5138:     def shutdown(self):
5139:         try:
5140:             return self.close().ok
5141:         finally:
5142:             self._stop_capture_worker()
5143:             # Transport shutdown can retry with the allocator's pinned custody still held.
5144:             if not self._defer_disposal:
5145:                 dispose = getattr(self.allocation, "dispose", None)
5146:                 if dispose is not None:
5147:                     dispose()
5148: 
5149: 
5150: class _ReceiverActor(SessionActor):
5151:     """Only selection indices cross the owner boundary. Never offer raster or Run."""
5152: 
5153:     @staticmethod
5154:     def public_receiver(status):
5155:         return {k: status["receiver"][k] for k in ("id", "kind", "xid", "index", "expires_ns")}
5156: 
5157:     def _status(self):
5158:         status = super()._status()
5159:         receiver = status.get("receiver")
5160:         require(isinstance(receiver, dict) and receiver.get("id") == self.allocation.launch["id"]
5161:                 and receiver.get("expires_ns", 0) > time.monotonic_ns(), "receiver unavailable")
5162:         return status
5163: 
5164:     def _observe(self, request, retained=None):
5165:         self._retire_observation()
5166:         status = self._native_custody()
5167:         if self.authority_revoked or status.get("control_epoch") != self.lease.control_epoch:
5168:             return self.lease_refusal(request)
5169:         receiver = self.public_receiver(status)
5170:         identity = status["receiver"]["frame_id"]
5171:         context = _context(self.lease)
5172:         meta = dict(status["receiver"], control_epoch=context["control_epoch"])
5173:         self.observation = Observation(identity, self.session, receiver, meta, None,
5174:                                        request_id=request.get("request_id"), expires_ns=meta["expires_ns"])
5175:         return Outcome(True, "OK", {
5176:             "schema": RECEIVER_OBSERVATION, "session_id": self.identity, "context": context,
5177:             "observation_id": identity, "receiver": receiver,
5178:             "surface": {"kind": receiver["kind"], "mode": "linked", "window_id": str(receiver["xid"])},
5179:             "capabilities": {"image": False, "ocr": False, "cdp": receiver["kind"] == "browser",
5180:                              "atspi": False, "input": True, "actions": ["key"], "effects": ["selection_changed"]},
5181:             "image": {"status": "unavailable"}, "ocr": {"status": "unavailable"},
5182:             "structure": {"source": "none"}, "targets": [], "inventory_sha256": digest(b"[]"),
5183:             "limitations": ["selection_only:Up,Down"],
5184:         }, expires_ns=self.observation.expires_ns)
5185: 
5186:     def _current_observation(self, observation, *, retry_busy=False):
5187:         if not super()._current_observation(observation, retry_busy=retry_busy):
5188:             return False
5189:         status = self._native_custody()
5190:         return (not self.authority_revoked and status.get("control_epoch") == observation.metadata["control_epoch"]
5191:                 and status.get("receiver", {}).get("frame_id") == observation.metadata["frame_id"])
5192: 
5193:     def _observation_allows(self, observed, action, region, *, expectation_kind=None):
5194:         return (region is None and action["kind"] == "key"
5195:                 and (action.get("keysym") or "").lower() in {"up", "down"})
5196: 
5197:     def _settlement(self, proposal, settled, exit_wake=None):
5198:         receipt = settled.native_reply
5199:         if not receipt:
5200:             return self._verification(proposal, delivery_evidence(None))
5201:         result = self._verification(proposal, delivery_evidence({"status": "settled", "dispatch_count": 1},
5202:                                                                joined=True))
5203:         result.update(status="settled", effect={"status": "verified", "kind": "selection_changed", **receipt})
5204:         result["evidence_levels"].append("state_changed")
5205:         return result
5206: 
5207:     def _uncertain_input(self, result, evidence):
5208:         return Outcome(True, "INPUT_UNCERTAIN", result, evidence)
5209: 
5210:     def _rejoin(self, proposal):
5211:         # Lost delivery stays fenced. Never replay a key on a new link.
5212:         return None
5213: 
5214: 
5215: class SerialVmActor(SessionActor):
5216:     """Prepared VM text projection using the shared lease and claim lifecycle."""
5217: 
5218:     serial_factory = None
5219: 
5220:     @staticmethod
5221:     def _serial_ingress_ns(request):
5222:         call = getattr(request, "mcp_call", None)
5223:         if call is not None:
5224:             return call.ingress_ns
5225:         # A long-running host can round float seconds past the current tick.
5226:         return min(int(request.started * 1_000_000_000), time.monotonic_ns())
5227: 
5228:     def _open_vm(self, request):
5229:         if self.serial_factory is None:
5230:             return super()._open_vm(request)
5231:         with serial_provider(self.serial_factory, self._serial_ingress_ns(request)):
5232:             session = self.allocation.open()
5233:         serial = self._serial()
5234:         if isinstance(serial, _NativeSerial):
5235:             self.allocation._check_paths()
5236:             serial.bind(self.allocation.run)
5237:             self.allocation._check_paths()
5238:             return serial
5239:         return session
5240: 
5241:     def request_close(self, request):
5242:         super().request_close(request)
5243:         # A concurrent close clears the session attribute on its pool.
5244:         session = self.session
5245:         if isinstance(session, _NativeSerial):
5246:             session.native.stop()
5247: 
5248:     def close(self):
5249:         allocation = self.allocation
5250:         if getattr(allocation, "rollback_unproved", False) is True:
5251:             try:
5252:                 if allocation.registry.retry_native_cleanup(allocation.launch["preparation_id"]):
5253:                     allocation.rollback_unproved = False
5254:             except PreparedVmError:
5255:                 pass
5256:         return super().close()
5257: 
5258:     def _serial(self):
5259:         serial = getattr(self.allocation, "serial", None)
5260:         return serial if isinstance(serial, (_SerialConsole, _NativeSerial)) else None
5261: 
5262:     def _observe(self, request, retained=None):
5263:         serial = self._serial()
5264:         if serial is None:
5265:             return super()._observe(request, retained)
5266:         self._retire_observation()
5267:         sequence, text, ready = serial.snapshot()
5268:         if serial.fenced:
5269:             self.input_fenced = self.input_uncertain = True
5270:             self.state = "INPUT_UNCERTAIN"
5271:         if not self._live(read_only=True):
5272:             return self.lease_refusal(request, check_guest=True)
5273:         ready = ready and not self.input_fenced
5274:         deadline = getattr(request, "view_deadline", None)
5275:         if deadline is not None and time.monotonic() >= deadline:
5276:             return _hold("observe", "capture_deadline_exceeded", "observe")
5277:         identity = uuid4().hex
5278:         generation = serial.generation
5279:         context = _context(self.lease)
5280:         frame_id = serial.context if isinstance(serial, _NativeSerial) else identity
5281:         metadata = dict(frame_id=frame_id, sequence=sequence, generation=generation,
5282:                         control_epoch=context["control_epoch"])
5283:         request_id = request.get("request_id") if isinstance(request, Mapping) else getattr(request, "request_id", None)
5284:         self.observation = Observation(identity, self.session, text, metadata, None,
5285:                                        scale=getattr(request, "scale", None) or _request_scale(),
5286:                                        request_id=request_id)
5287:         if isinstance(serial, _NativeSerial):
5288:             self.observation.expires_ns = min(self.observation.expires_ns, serial.expires_ns)
5289:         return Outcome(True, "OK", {
5290:             "schema": OBSERVATION_SCHEMA, "session_id": self.identity, "context": context,
5291:             "observation_id": identity,
5292:             "surface": {"kind": "vm", "mode": "guest_serial"},
5293:             "text_screen": {"text": text, "generation": generation, "sequence": sequence},
5294:             "capabilities": {"image": False, "ocr": False, "cdp": False, "atspi": False, "input": ready,
5295:                              "actions": ["type", "key"] if ready else [],
5296:                              "effects": ["guest-serial-echo", "guest-serial-exit", "guest-serial-clear",
5297:                                          "guest-serial-poweroff"] if ready else []},
5298:             "image": {"status": "unavailable"}, "ocr": {"status": "unavailable"},
5299:             "structure": {"source": "none"}, "targets": [], "inventory_sha256": digest(b"[]"),
5300:             "limitations": ["fixture_text_projection", "serial_grammar:echo_<16-64hex>|count|true|false"],
5301:         }, expires_ns=self.observation.expires_ns)
5302: 
5303:     def _current_observation(self, observation, *, retry_busy=False):
5304:         if not super()._current_observation(observation, retry_busy=retry_busy):
5305:             return False
5306:         serial = self._serial()
5307:         if serial is None:
5308:             return True
5309:         if isinstance(serial, _NativeSerial):
5310:             # Only the executor drains again, under its original step cutoff.
5311:             # A second snapshot here would silently replace the live grant.
5312:             return (serial is self.session and serial.generation == observation.metadata["generation"]
5313:                     and serial.sequence == observation.metadata["sequence"]
5314:                     and serial.context == observation.metadata["frame_id"])
5315:         sequence, _, _ = serial.snapshot()
5316:         return (sequence == observation.metadata["sequence"]
5317:                 and serial.generation == observation.metadata["generation"])
5318: 
5319:     def _observation_allows(self, observed, action, region, *, expectation_kind=None):
5320:         # The store persists full observation claims. Reject input outside
5321:         # the fixture grammar before that store ever sees a decision body.
5322:         if self._serial() is not None:
5323:             return region is None and expectation_kind != "changed_region" and serial_action_allowed(action)
5324:         return super()._observation_allows(observed, action, region, expectation_kind=expectation_kind)
5325: 
5326:     def _settlement(self, proposal, settled, exit_wake=None):
5327:         if self._serial() is not None:
5328:             return self._settle_serial(proposal, settled)
5329:         return super()._settlement(proposal, settled, exit_wake)
5330: 
5331:     def _execute_serial(self, request, observed, decision, identity, cancellation):
5332:         """A single proposal uses the same owner selected at open."""
5333:         serial = self.session
5334:         if not isinstance(serial, _NativeSerial):
5335:             return self.allocation.execute_decision(observed, decision, identity, cancellation)
5336:         meta = observed.metadata
5337:         action = decision["action"]
5338:         typing = action["kind"] == "type"
5339:         field = "text" if typing else "keysym"
5340:         step = dict(action={"kind": action["kind"], field: action[field]},
5341:                     target={"kind": "session"}, expect={"kind": "value" if typing else "state"},
5342:                     timeout_ms=3000)
5343:         plan = dict(schema="standpoint.run.req/v1", mode="execute", run_id=identity,
5344:                     context=meta["frame_id"], evidence_policy="v1", timeout_ms=5000, steps=[step])
5345:         body = dict(proposal_id=identity, generation=meta["generation"], sequence=meta["sequence"],
5346:                     control_epoch=meta["control_epoch"], action_sha256=digest(json_bytes(action)))
5347:         observed.persist_native(body, digest(json_bytes(body)))
5348:         try:
5349:             call = serial.negotiate_run(meta["generation"], json_bytes(plan).decode(),
5350:                                         ingress_ns=self._serial_ingress_ns(request))
5351:             cancellation.attach_native(call)
5352:             if cancellation.is_set():
5353:                 call.cancel()
5354:                 raise ProgramActionRefused("CANCELLED")
5355:             reply = call.execute()
5356:         except ValueError as exc:
5357:             # Only typed, definite pre-input refusals can leave the actor live.
5358:             if getattr(exc, "rc", None) != 2:
5359:                 raise
5360:             code = getattr(exc, "code", None)
5361:             if code in {"cancelled", "disconnected", "deadline", "host_stopping", "closed"}:
5362:                 raise ProgramActionRefused("CANCELLED") from exc
5363:             if code in {"stale_frame", "invalid_context"}:
5364:                 raise ProgramActionRefused("STALE_FRAME") from exc
5365:             if code in {"session_busy", "queue_overflow"}:
5366:                 raise ProgramActionRefused("REFUSED") from exc
5367:             raise
5368:         receipt, = json.loads(reply)["receipts"]
5369:         if receipt["dispatch_count"] == 0:
5370:             # Known non-delivery does not restore a lost guest or asset pin.
5371:             if receipt.get("custody") == "fenced":
5372:                 self.input_fenced = self.input_uncertain = serial.fenced = True
5373:                 self.state = "INPUT_UNCERTAIN"
5374:             reason = {"stale_probe": "STALE_FRAME", "serial_line": "UNSUPPORTED_CAPABILITY",
5375:                       "cancelled": "CANCELLED", "disconnected": "CANCELLED"}.get(receipt["reason"], "REFUSED")
5376:             raise ProgramActionRefused(reason)
5377:         proof = None
5378:         if receipt["status"] == "SETTLED":
5379:             proof = json.loads(serial.native.effect())
5380:             require(proof["generation"] == meta["generation"] and proof["before_sequence"] == meta["sequence"]
5381:                     and proof["sequence"] == receipt["sequence"][1] and proof["kind"] == receipt["reason"]
5382:                     and digest(proof["nonce"].encode()) == receipt["proposal_id"], "foreign serial proof")
5383:             proof = {key: proof[key] for key in ("nonce", "kind", "sequence", "value_sha256", "exit_status")
5384:                      if proof[key] is not None}
5385:         return Settlement(receipt["epoch"][1], serial_proof=proof,
5386:                           serial_delivery="delivered" if receipt["dispatch_count"] == 1 else "uncertain")
5387: 
5388:     def _settle_serial(self, proposal, settled):
5389:         status = settled.serial_delivery
5390:         if status == "delivered":
5391:             delivery = delivery_evidence({"status": "unproved", "dispatch_count": 1}, joined=True)
5392:         elif status == "uncertain":
5393:             delivery = delivery_evidence({"status": "unknown", "reason": "serial_write_unproved"})
5394:         else:
5395:             # The serial adapter reports proved pre-dispatch refusals separately.
5396:             delivery = delivery_evidence(None)
5397:         result = self._verification(proposal, delivery)
5398:         proof = settled.serial_proof
5399:         if status == "delivered" and proof and proof["sequence"] > proposal.metadata["sequence"]:
5400:             result.update(status="settled", effect={"status": "verified", **proof,
5401:                           "generation": proposal.metadata["generation"],
5402:                           "before_sequence": proposal.metadata["sequence"],
5403:                           "control_epoch": settled.control_epoch})
5404:             result["evidence_levels"].append("edit_verified" if proof["kind"] == "guest-serial-echo"
5405:                                              else "state_changed")
5406:         return result
5407: 
5408:     def _rejoin(self, proposal):
5409:         if self._serial() is None:
5410:             super()._rejoin(proposal)
5411: 
5412: 
5413: @dataclass
5414: class _RunBinding:
5415:     actor_id: str
5416:     host: str
5417:     session: str
5418:     token: str
5419:     frame_id: str
5420:     initial_epoch: int
5421:     confirmed: bool = False
5422:     uncertain: bool = False
5423: 
5424:     def matches(self, actor):
5425:         return (actor is not None and actor.identity == self.actor_id and not actor.closing.is_set()
5426:                 and actor.session is not None and actor.allocation is not None
5427:                 and actor.lease is not None and actor.lease.incarnation == self.host
5428:                 and (actor.allocation.incarnation, actor.session.id) == (self.host, self.session))
5429: 
5430: 
5431: _RUN_UNAVAILABLE_REMEDIES = {
5432:     "run_socket_path_too_long": "Set TMPDIR or XDG_RUNTIME_DIR to a shorter private directory, or choose a "
5433:                                 "shorter --runs directory, then restart standpoint mcp.",
5434:     "run_socket_unavailable": "Make TMPDIR, XDG_RUNTIME_DIR or /tmp an existing, writable and trusted directory, "
5435:                               "then restart standpoint mcp.",
5436:     "run_host_unavailable": "Run standpoint doctor with the same --runs directory, resolve the reported "
5437:                             "prerequisite, then restart standpoint mcp.",
5438: }
5439: 
5440: 
5441: _CORRECT_RUN_STEP = ("No input was sent. Correct the step at result.path and execute with a new run_id on the same "
5442:                      "context while it stays live, without observing again.")
5443: 
5444: 
5445: @dataclass(frozen=True)
5446: class _RunUnavailable:
5447:     """A matching installed run branch whose probe resident could not start."""
5448: 
5449:     reason: str
5450:     build_revision: str
5451:     tool_map_sha256: str
5452: 
5453:     @classmethod
5454:     def from_error(cls, error, build_revision, tool_map_sha256):
5455:         detail = getattr(error, "error_detail", None)
5456:         cause = detail.get("reason") if isinstance(detail, dict) else None
5457:         if cause == "socket_path_too_long":
5458:             reason = "run_socket_path_too_long"
5459:         elif cause == "tmpdir_unusable" or (isinstance(error, OSError) and cause is None):
5460:             reason = "run_socket_unavailable"
5461:         else:
5462:             reason = "run_host_unavailable"
5463:         return cls(reason, build_revision, tool_map_sha256)
5464: 
5465: 
5466: def _unavailable_run(unavailable, revision):
5467:     """Keep the listed D tool for the installed build and map, with no native capabilities."""
5468:     from tools.check_pins import digest
5469: 
5470:     # The same build identity predicate as negotiated_run; anything else withdraws the tool.
5471:     if (not isinstance(unavailable, _RunUnavailable) or not digest(revision, 40)
5472:             or unavailable.build_revision != revision or unavailable.tool_map_sha256 != _CONTRACTS.tool_map_sha256
5473:             or unavailable.reason not in _RUN_UNAVAILABLE_REMEDIES):
5474:         return None
5475:     row = _CONTRACTS.tool_map["operations"].get(RUN)
5476:     variants = row.get("variants") if isinstance(row, dict) else None
5477:     if (not isinstance(row, dict) or row.get("mcp_name") != RUN_TOOL or row.get("lane_profiles") != ["D"]
5478:             or not isinstance(variants, list) or len(variants) != 1 or not isinstance(variants[0], dict)):
5479:         return None
5480:     variant = variants[0]
5481:     if (variant.get("profiles") != ["D"] or not isinstance(variant.get("description"), str)
5482:             or not variant["description"]
5483:             or sha256(_schema_key(RUN_INPUT).encode()).hexdigest() != variant.get("input_sha256")):
5484:         return None
5485:     return RunOperation(variant["description"], RUN_INPUT, {
5486:         "available": False, "reason": unavailable.reason, "remedy": _RUN_UNAVAILABLE_REMEDIES[unavailable.reason]})
5487: 
5488: 
5489: def _refuse_unavailable_run(capabilities, _params, _identity, _call):
5490:     # Nothing is admitted or dispatched while the run route is unavailable.
5491:     return {"op": RUN, "ok": False, "code": "REFUSED",
5492:             "result": {"reason": capabilities["reason"], "remedy": capabilities["remedy"]}, "evidence": []}
5493: 
5494: 
5495: class TransportCoordinator(Dispatcher):
5496:     """One random principal, private actor table and durable journal per transport."""
5497: 
5498:     def __init__(self, state, *, allocate, vm_actor=None, vm_registry=None):
5499:         from standpoint.cli import _record_transport_owner
5500: 
5501:         self.identity = LaneIdentity("agent", f"transport-{uuid4().hex}")
5502:         self.state = Path(state) / self.identity.agent_instance
5503:         self.state.mkdir(mode=0o700)
5504:         self.images = _TransportEvidence(self.state, self.identity, directory_identity=self.state.stat(),
5505:                                          prefix=self.state.name + "/")
5506:         self.allocate = allocate
5507:         self.programs = ProgramInventory()
5508:         self.browsers = BrowserInventory(state)
5509:         self.vm_actor = vm_actor
5510:         self.vm_registry = vm_registry
5511:         self.vm_cursor = uuid4().hex
5512:         self.lock = Lock()
5513:         self.calls_finished = Event()
5514:         self.calls_finished.set()
5515:         self.active_requests = Counter()
5516:         try:
5517:             configured_limit = int(os.environ.get("STANDPOINT_MAX_SESSIONS", ""))
5518:         except ValueError:
5519:             configured_limit = MAX_OPEN_SESSIONS
5520:         self.max_open_sessions = configured_limit if configured_limit > 0 else MAX_OPEN_SESSIONS
5521:         self.shutdown_lock = Lock()
5522:         self._shutdown_jobs = {}
5523:         self._shutdown_disposals = {}
5524:         self.stopping = Event()
5525:         # An opening actor becomes listable after publication or a cleanup failure.
5526:         self.sessions, self.closed_sessions, self.flights = {}, {}, {}
5527:         self.responses = {}
5528:         # A proposal can have a durable reply while its actor still owns a provisional frame.
5529:         self.proposal_ready = {}
5530:         self.listing = set()
5531:         self.closed = None
5532:         self.retained_state = None
5533:         # Recently published target IDs, by session and kind. Refusals cite them. Admission never reads them.
5534:         self.issued = {}
5535:         # Dispatcher provides the common raw/MCP registry and normalization. The coordinator
5536:         # handles journal replay and asynchronous completion across its actor boundaries.
5537:         handlers = {CAPABILITIES: self._capabilities, LAUNCH_LIST: self._launch_list,
5538:                     SESSION_LIST: self._list, SESSION_OPEN: SessionActor.open,
5539:                     SESSION_CLOSE: SessionActor.close, SESSION_RESUME: SessionActor.resume, OBSERVE: SessionActor.observe,
5540:                     PROPOSE: SessionActor.propose, WAIT_VERIFY: SessionActor.verify}
5541:         requests = _TransportJournal(self.state / _TRANSPORT_DATABASE, namespace=self.identity.agent_instance)
5542:         _record_transport_owner(self.state, self.images.directory_identity)
5543:         super().__init__(requests, authority=None, handlers=handlers, observation_image=self.images.read_image)
5544:         # Publish the context and check raster revocation in the same critical section.
5545:         self._contexts_lock = RLock()
5546:         self.registry = _FacadeRegistry(handlers)
5547:         self.run_bindings = {}
5548:         self.serial_factory = None
5549:         self.dispatcher = self
5550: 
5551:     def enable_mcp_run(self):
5552:         from standpoint.mcp import build_identity
5553: 
5554:         witness = self._probe_mcp_run()
5555:         revision = build_identity()["build_revision"]
5556:         self.serial_factory = None
5557:         if isinstance(witness, _RunUnavailable):
5558:             # A matching build whose run probe could not start keeps the tool and names the cause.
5559:             operation = _unavailable_run(witness, revision)
5560:             if operation is None:
5561:                 self.handlers.pop(RUN, None)
5562:                 self.registry.set_run(None)
5563:             else:
5564:                 self.handlers[RUN] = partial(_refuse_unavailable_run, operation.capabilities)
5565:                 self.registry.set_run(operation)
5566:             return
5567:         operation = negotiated_run(witness, revision)
5568:         if operation is None or not callable(self._dispatch_run):
5569:             self.handlers.pop(RUN, None)
5570:             self.registry.set_run(None)
5571:         else:
5572:             self.handlers[RUN] = self._dispatch_run
5573:             self.registry.set_run(operation)
5574:             serial = witness.get("serial")
5575:             methods = ("start", "bind", "status", "snapshot", "cancel", "negotiate_run", "effect", "stop", "close")
5576:             if (isinstance(serial, type) and operation.capabilities["evidence_policy"] == "v1"
5577:                     and all(callable(getattr(serial, method, None)) for method in methods)):
5578:                 self.serial_factory = serial
5579: 
5580:     def _probe_mcp_run(self):
5581:         from standpoint.cli import ROOT, _host_binary, _owned_host, _process_identity, _process_start
5582:         from standpoint.runtime_identity import NativeRuntimeError, _readable_field, _release_row, admit_native_runtime
5583:         from tools.check_pins import contained_file, file_digest, read_json
5584: 
5585:         try:
5586:             host = _host_binary()
5587:             app = host.parent.parent.resolve()
5588:             release = read_json(contained_file(app.parent, "runtime/runtime-manifest.json"))
5589:             runtime = admit_native_runtime(ROOT, host, selected_release=release)
5590:             module = runtime.module
5591:             handle = getattr(module, "RunCall", None)
5592:             if (not callable(getattr(module.Client, "run_capabilities", None))
5593:                     or not callable(getattr(module.Session, "negotiate_run", None))
5594:                     or not isinstance(handle, type) or not _readable_field(handle, "measurements")
5595:                     or not all(callable(getattr(handle, name, None)) for name in ("execute", "cancel", "disconnect"))):
5596:                 return None
5597:             path = contained_file(ROOT, "contracts/tool-map.v1.json")
5598:             selected_map = _release_row(release, path.relative_to(app).as_posix())
5599:             if selected_map["sha256"] != _CONTRACTS.tool_map_sha256 or file_digest(path) != selected_map["sha256"]:
5600:                 return None
5601:             with ExitStack() as stack:
5602:                 try:
5603:                     probe = Path(mkdtemp(prefix="run-probe-", dir=self.state))
5604:                     host_exit = {}
5605: 
5606:                     def retire_probe():
5607:                         pid, birth = host_exit.get("pid"), host_exit.get("start_time")
5608:                         returncode = host_exit.get("returncode")
5609:                         if ("pid" not in host_exit or returncode == 0
5610:                                 or (type(returncode) is int and "incarnation" not in host_exit
5611:                                     and host_exit.get("exit_wait", {}).get("outcome") != "expired"
5612:                                     and _process_identity(pid, birth) and _process_start(pid, include_zombie=True) != birth
5613:                                     and not os.path.lexists(host_exit["socket_path"]))):
5614:                             shutil.rmtree(probe)
5615: 
5616:                     stack.callback(retire_probe)
5617:                     client, _, incarnation = stack.enter_context(_owned_host(probe, runtime=runtime, evidence=host_exit))
5618:                 except NativeRuntimeError:
5619:                     # A replaced or foreign host is an identity mismatch, never a named unavailability.
5620:                     return None
5621:                 except (OSError, ValueError, RuntimeError) as error:
5622:                     return _RunUnavailable.from_error(error, runtime.extension["revision"], selected_map["sha256"])
5623:                 capabilities = json.loads(client.run_capabilities(incarnation))
5624:             return dict(build_revision=runtime.extension["revision"], tool_map_sha256=selected_map["sha256"],
5625:                         capabilities=capabilities, serial=getattr(module, "SerialSession", None))
5626:         except (OSError, ValueError, ImportError, RuntimeError, KeyError, TypeError):
5627:             return None
5628: 
5629:     @staticmethod
5630:     def _run_refusal(reason, *, uncertain=False, detail=None):
5631:         return {"op": RUN, "ok": False, "code": "RUN_REPLY_UNCERTAIN" if uncertain else "REFUSED",
5632:                 "result": {"reason": reason, **(detail or {})}, "evidence": []}
5633: 
5634:     def _dispatch_run(self, params, identity, call):
5635:         run_id = params["run_id"]
5636:         execute = params["mode"] == "execute"
5637:         token = params.get("context")
5638:         if identity != self.identity:
5639:             if execute:
5640:                 raise self._invalid_context()
5641:             return self._run_refusal("unknown_run")
5642:         context = reserved = None
5643:         with self._contexts_lock, self.lock:
5644:             binding = self.run_bindings.get(run_id)
5645:             if binding is None:
5646:                 if not execute:
5647:                     return self._run_refusal("unknown_run")
5648:                 context = self._contexts.get(token)
5649:                 if (context is None or context.token != token or context.spent or context.identity != identity
5650:                         or self._session_tokens.get(context.binding["session_id"]) != token):
5651:                     raise self._invalid_context()
5652:                 actor = self.sessions.get(context.binding["session_id"])
5653:                 if (actor is None or actor.busy
5654:                         or (actor.kind not in {"program", "browser"} and not self._serial_route(actor))
5655:                         or actor.session is None or actor.allocation is None or actor.observation is None
5656:                         or not actor.admits({"op": RUN, "context": context.binding})):
5657:                     raise self._invalid_context()
5658:                 reserved = actor, actor.observation, actor.lease
5659:                 binding = _RunBinding(actor.identity, actor.lease.incarnation, actor.session.id,
5660:                                       token, actor.observation.metadata["frame_id"], actor.lease.control_epoch)
5661:             else:
5662:                 actor = self.sessions.get(binding.actor_id)
5663:                 if not binding.matches(actor):
5664:                     return self._run_refusal("unknown_run")
5665:                 if execute and token != binding.token:
5666:                     return self._run_refusal("run_body_changed")
5667:                 if actor.busy:
5668:                     return self._run_refusal("session_busy")
5669:                 if execute and not binding.confirmed:
5670:                     return self._run_refusal("run_reply_uncertain", uncertain=True)
5671:             reason = "disconnected" if self.stopping.is_set() else call.admit()
5672:             if reason is not None:
5673:                 return self._run_refusal(reason)
5674:             try:
5675:                 public_body = json_bytes(params, allow_nan=False)
5676:                 body = json_bytes(params | {"context": binding.frame_id}, allow_nan=False) if execute else public_body
5677:             except (UnicodeError, ValueError, RecursionError):
5678:                 raise InvalidRequest(-32602, "/", "invalid_json", "UTF-8 plan") from None
5679:             if max(len(body), len(public_body)) > self.registry.run_capabilities["max_request_bytes"]:
5680:                 raise InvalidRequest(-32602, "/", "request_too_large", "bounded UTF-8 plan", accepts=
5681:                                      f"at most {self.registry.run_capabilities['max_request_bytes']} bytes of JSON")
5682:             if context is not None:
5683:                 self.run_bindings[run_id] = binding
5684:             actor.pending_jobs += 1
5685:             try:
5686:                 future = actor.pool.submit(copy_context().run, self._run_native, actor, binding, run_id, body.decode(),
5687:                                            call, context, reserved)
5688:             except RuntimeError:
5689:                 actor.pending_jobs -= 1
5690:                 if context is not None:
5691:                     self.run_bindings.pop(run_id, None)
5692:                 return self._run_refusal("disconnected")
5693:         return future.result()
5694: 
```
