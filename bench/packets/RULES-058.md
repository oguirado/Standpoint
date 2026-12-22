# standpoint/coordinator.py, lines 6206 to 6732, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/coordinator.py

```text
6206:     def _list_prepared_vms(self, args):
6207:         query = args.get("query", "").casefold()
6208:         try:
6209:             registry = self.vm_registry()
6210:         except PreparedVmError as error:
6211:             return Outcome(True, "OK", {"candidates": [], "next_cursor": None,
6212:                                        "invalid": [{"preparation_id": None, "code": error.code}]})
6213:         result = PreparedVmInventory(registry).list(query=query)
6214:         candidates = []
6215:         if result["candidates"]:
6216:             try:
6217:                 with registry._registry() as directory:
6218:                     for listed in result["candidates"]:
6219:                         preparation = listed["preparation_id"]
6220:                         try:
6221:                             row, _ = _registration(directory, preparation)
6222:                             if row["digest"] != listed["digest"]:
6223:                                 raise PreparedVmError("VM_RECORD_DIGEST_MISMATCH")
6224:                         except PreparedVmError as error:
6225:                             result["invalid"].append({"preparation_id": preparation, "code": error.code})
6226:                             continue
6227:                         candidate = dict(listed, console_kind=row["console"]["kind"])
6228:                         if candidate["console_kind"] == "serial":
6229:                             candidate["protocol"] = row["console"]["protocol"]
6230:                         else:
6231:                             candidate["viewer"] = {name: row["viewer"][name]
6232:                                                    for name in ("kind", "path", "sha256", "origin_sha256")}
6233:                         candidates.append(candidate)
6234:             except PreparedVmError as error:
6235:                 result["invalid"].append({"preparation_id": None, "code": error.code})
6236:         inventory = digest(json_bytes(candidates))
6237: 
6238:         def cursor(row):
6239:             return digest(json_bytes([self.vm_cursor, query, inventory, row["preparation_id"]]))
6240: 
6241:         if "cursor" in args:
6242:             for index, row in enumerate(candidates):
6243:                 if cursor(row) == args["cursor"]:
6244:                     candidates = candidates[index + 1:]
6245:                     break
6246:             else:
6247:                 return Outcome(False, "INVALID_CURSOR")
6248:         limit = args.get("limit", 25)
6249:         return Outcome(True, "OK", dict(result, candidates=candidates[:limit],
6250:                                        next_cursor=cursor(candidates[limit - 1]) if len(candidates) > limit else None))
6251: 
6252:     def _list(self, request):
6253:         with self.lock:
6254:             checks = []
6255:             if not self.stopping.is_set():
6256:                 for actor in self.sessions.values():
6257:                     if actor.lease is None or actor.busy or actor.closing.is_set():
6258:                         continue
6259:                     if actor.replay_check is None or actor.replay_check.done():
6260:                         actor.replay_check = actor.pool.submit(actor._live, read_only=True)
6261:                     checks.append(actor.replay_check)
6262:         if checks:
6263:             done, pending = wait(checks, timeout=max(0, request.deadline - time.monotonic()))
6264:             if any(check.exception() is not None for check in done):
6265:                 return _hold("session_list", "session_status_unavailable", "retry_session_list", retry_after_ms=50)
6266:             if pending:
6267:                 return _hold("session_list", "session_status_pending", "retry_session_list", retry_after_ms=50)
6268:         with self.lock:
6269:             return Outcome(True, "OK", {"sessions": [actor.snapshot() for actor in self.sessions.values()
6270:                                                       if actor.state != "CLOSED"]})
6271: 
6272:     def _trim_journal(self):
6273:         pinned = set(self.active_requests) | self.flights.keys()
6274:         for actor in self.sessions.values():
6275:             pinned.add(actor.open_request_id)
6276:             if (proposal := actor.proposal) is not None:
6277:                 pinned.add(proposal.request_id)
6278:             observed = actor.observation
6279:             if (getattr(observed, "request_id", None) is not None and observed.frame is not None
6280:                     and observation_remaining_ns(observed.expires_ns) > 0):
6281:                 pinned.add(observed.request_id)
6282:         _, replies = self.requests.trim(pinned)
6283:         # A claim can still be replayable after a failed terminal write.
6284:         with self.requests._transaction() as db:
6285:             incomplete = {key for (key,) in db.execute(
6286:                 "SELECT id FROM requests WHERE namespace=? AND reply IS NULL", (self.requests.namespace,))}
6287:         retained_requests = pinned | incomplete | {reply["request_id"] for reply in replies}
6288:         retained_proposals = {reply["result"].get("proposal_id") for reply in replies
6289:                               if reply["op"] in {PROPOSE, WAIT_VERIFY}}
6290:         retained_closes = {reply["result"].get("session_id") for reply in replies if reply["op"] == SESSION_CLOSE}
6291: 
6292:         def replayable(proposal):
6293:             return proposal.request_id in retained_requests or proposal.identity in retained_proposals
6294: 
6295:         for key, closed in tuple(self.closed_sessions.items()):
6296:             closed.proposals = {key: proposal for key, proposal in closed.proposals.items() if replayable(proposal)}
6297:             if closed.close_request_id not in retained_requests and key not in retained_closes and not closed.proposals:
6298:                 del self.closed_sessions[key]
6299:         retained = {name for reply in replies for name in _evidence_names(reply["result"], reply["evidence"])}
6300:         for actor in self.sessions.values():
6301:             proposals = actor.proposals.copy()
6302:             actor.expired_proposals = {key for key, proposal in proposals.items() if not replayable(proposal)}
6303:             self._prune_proposals(actor)
6304:         for actor in (*self.sessions.values(), *self.closed_sessions.values()):
6305:             for proposal in actor.proposals.copy().values():
6306:                 outcome = proposal.outcome
6307:                 if outcome is not None:
6308:                     retained.update(_evidence_names(outcome.result, outcome.evidence))
6309:         if not incomplete and not any(self.requests._uncertain(reply) for reply in replies):
6310:             self.images.sweep(retained)
6311: 
6312:     @staticmethod
6313:     def _prune_proposals(actor):
6314:         # A queued verifier may still hold a proposal from before the trim.
6315:         if not actor.busy and (expired := getattr(actor, "expired_proposals", None)):
6316:             for key in expired:
6317:                 actor.proposals.pop(key, None)
6318:             expired.clear()
6319: 
6320:     def _record(self, request, sha, outcome):
6321:         reply = _reply(request, sha, outcome)
6322:         proposal_id = request["args"].get("proposal_id") if request["op"] == WAIT_VERIFY else None
6323:         if proposal_id is not None:
6324:             reply["result"].setdefault("proposal_id", proposal_id)
6325:         self.requests.complete(request["request_id"], sha, reply)
6326:         if proposal_id is not None and (actor := self.sessions.get(request["context"]["session_id"])) is not None:
6327:             # A busy actor may already have deferred reclamation for this proposal.
6328:             actor.expired_proposals.discard(proposal_id)
6329:         return reply
6330: 
6331:     def _recorded_reply(self, request, sha):
6332:         # A timeout can publish before the owner finishes retiring a provisional view.
6333:         # Use the same binding check on every read of that terminal.
6334:         saved = self.requests.lookup(request["request_id"], sha, opaque=getattr(request, "opaque_claim", None))
6335:         if isinstance(saved, dict):
6336:             return saved
6337:         return _reply(request, sha, Outcome(False, "UNCERTAIN_OUTCOME"))
6338: 
6339:     def _publish_context(self, actor, request, sha, reply):
6340:         op, result = request["op"], reply["result"]
6341:         context = result.get("context" if op in {SESSION_OPEN, SESSION_RESUME} else "next_context")
6342:         if context is None:
6343:             return reply
6344:         lease = actor.lease
6345:         if (actor.closing.is_set() or self.stopping.is_set() or actor.authority_revoked or actor.input_fenced
6346:                 or actor.state != "AGENT" or lease is None or context != _context(lease)):
6347:             if op in {PROPOSE, WAIT_VERIFY}:
6348:                 return dict(reply, result=_past_result(result))
6349:             refusal = _no_lease("connection_closing") if self.stopping.is_set() else actor.lease_refusal(request)
6350:             return _reply(request, sha, refusal)
6351:         actor.published_lease = lease
6352:         view = result.get("observation")
6353:         if view is not None and not self._view_matches(actor, request, view, reply.get(_OBSERVATION_EXPIRY)):
6354:             return _without_view(reply)
6355:         return reply
6356: 
6357:     @staticmethod
6358:     def _view_matches(actor, request, view, expires_ns):
6359:         observed, lease = actor.observation, actor.lease
6360:         if (actor.state != "AGENT" or actor.input_fenced or actor.authority_revoked
6361:                 or actor.closing.is_set() or actor.stopping.is_set()
6362:                 or observed is None or lease is None or observed.frame is None or observed.timer is None
6363:                 or observed.session is not actor.session or observed.request_id != request["request_id"]
6364:                 or view.get("session_id") != actor.identity or view.get("observation_id") != observed.identity
6365:                 or view.get("context") != _context(lease) or not lease.admits(view, actor.principal)
6366:                 or observed.metadata["control_epoch"] != lease.control_epoch
6367:                 or observed.expires_ns != expires_ns or observation_remaining_ns(expires_ns) <= 0):
6368:             return False
6369:         meta, frame = observed.metadata, view.get("frame")
6370:         if frame is None:
6371:             return observed.identity == meta["frame_id"]
6372:         return (meta.get("host") == lease.incarnation and meta.get("session") == actor.session.id
6373:                 and frame.get("id") == meta["frame_id"] and frame.get("generation") == meta["sequence"]
6374:                 and all(frame.get(key) == meta[key] for key in ("sequence", "geometry_epoch", "width", "height", "sha256")))
6375: 
6376:     def _run(self, actor, request, sha, *, pending=None):
6377:         with self.images.track():
6378:             return self._run_tracked(actor, request, sha, pending=pending)
6379: 
6380:     def _close_actor(self, actor, request):
6381:         with self.lock:
6382:             if not actor.admits(request):
6383:                 return actor.lease_refusal(request)
6384:             lease = actor.lease
6385:             current = (actor.state in {"CLOSED", "CLEANUP_UNPROVED"} or lease.admits(request, actor.principal)
6386:                        or actor._published_admits(request, lease))
6387:             if not current:
6388:                 if self.stopping.is_set() or (actor.closing.is_set() and actor.close_context is None):
6389:                     return actor.lease_refusal(request)
6390:                 if actor.closing.is_set():
6391:                     actor.close_context = None
6392:                     actor.cleanup_grant = None
6393:                     actor.closing.clear()
6394:                 if not actor._prior_close_admits(request, lease):
6395:                     return actor.lease_refusal(request)
6396:             if current and actor.close_context is None and not self.stopping.is_set():
6397:                 actor.request_close(request)
6398:         if current:
6399:             return actor.close()
6400: 
6401:         try:
6402:             status = actor._status()
6403:         except (OSError, ValueError):
6404:             status = {}
6405:         holder = status.get("holder")
6406:         returned = status.get("human_return")
6407:         take_epoch = returned.get("take_epoch") if isinstance(returned, dict) else None
6408:         retired = None
6409:         with self.lock:
6410:             if actor.closing.is_set() or self.stopping.is_set():
6411:                 return actor.lease_refusal(request)
6412:             live_lease = actor.lease
6413:             if (holder in {"human", "fenced"} and not actor._native_input_fence(status)
6414:                     or wire.positive(take_epoch) and take_epoch > live_lease.control_epoch):
6415:                 actor.authority_revoked = True
6416:                 actor.state = "HUMAN" if holder == "human" else "HOLD"
6417:                 retired, actor.observation = actor.observation, None
6418:                 refusal = actor.lease_refusal(request)
6419:             elif holder != "ai" or status.get("control_epoch") != live_lease.control_epoch:
6420:                 return _no_lease("lease_unavailable")
6421:             elif (live_lease is not lease or not actor._prior_close_admits(request, lease)
6422:                   or wire.positive(take_epoch) and take_epoch > lease.control_epoch - 1):
6423:                 return actor.lease_refusal(request)
6424:             else:
6425:                 actor.request_close(request)
6426:                 refusal = None
6427:         if retired is not None:
6428:             retired.release()
6429:         if refusal is not None:
6430:             return refusal
6431:         return actor.close()
6432: 
6433:     def _run_tracked(self, actor, request, sha, *, pending):
6434:         op = request["op"]
6435:         kind = request["args"]["launch"]["kind"] if op == SESSION_OPEN else getattr(actor, "kind", None)
6436:         program = op in {SESSION_OPEN, OBSERVE, PROPOSE} and kind == "program"
6437:         try:
6438:             if op in {SESSION_OPEN, OBSERVE, PROPOSE} and getattr(request, "scale", None) is None:
6439:                 with _dispatch_span("request_bookkeeping", enabled=program):
6440:                     request.scale = _request_scale()
6441:             if op == SESSION_OPEN:
6442:                 with _dispatch_span("program_open", enabled=program):
6443:                     outcome = actor.open(request)
6444:             elif op == SESSION_CLOSE:
6445:                 outcome = self._close_actor(actor, request)
6446:             else:
6447:                 with _dispatch_span("program_observe", enabled=program and op == OBSERVE):
6448:                     outcome = actor.dispatch(request)
6449:         except Exception as error:
6450:             if op == OBSERVE and actor.browser is not None:
6451:                 outcome = _observe_failure(error)
6452:             elif op == OBSERVE and kind == "program":
6453:                 outcome = _program_observe_failure(error)
6454:             else:
6455:                 outcome = Outcome(False, "UNCERTAIN_OUTCOME")
6456:         retired = None
6457:         closed = False
6458:         try:
6459:             with self.lock, actor.view_lock:
6460:                 view = actor.successor_view
6461:                 owns_view = view is not None and view.request_id == request["request_id"]
6462:                 try:
6463:                     proposal_published = op == PROPOSE and self.proposal_ready[request["request_id"]].is_set()
6464:                     if owns_view:
6465:                         observation = outcome.result.get("observation")
6466:                         lease = actor.lease
6467:                         context = outcome.result.get("context" if op == SESSION_OPEN else "next_context")
6468:                         # Commit the reply under the same lock as the timeout/duplicate decision.
6469:                         # A frame adopted inside the actor is still provisional here.
6470:                         if (proposal_published or view.abandoned or time.monotonic() >= view.deadline
6471:                                 or observation is None or lease is None or context != _context(lease)
6472:                                 or not self._view_matches(actor, request, observation, outcome.expires_ns)):
6473:                             current = actor.observation
6474:                             if current is not None and current.request_id == view.request_id:
6475:                                 retired, actor.observation = current, None
6476:                             outcome = view.fallback
6477:                             proposal = actor.proposal
6478:                             if proposal is not None and proposal.request_id == view.request_id:
6479:                                 proposal.outcome = outcome
6480:                     if actor.closing.is_set() or self.stopping.is_set():
6481:                         if op == OBSERVE:
6482:                             retired, actor.observation = actor.observation, None
6483:                         if op in {OBSERVE, SESSION_RESUME}:
6484:                             outcome = (_no_lease("connection_closing") if self.stopping.is_set()
6485:                                        else actor.lease_refusal(request))
6486:                         elif "next_context" in outcome.result:
6487:                             outcome = replace(outcome, result=_past_result(outcome.result))
6488:                     if op == SESSION_OPEN and actor.state != "CLOSED":
6489:                         self.sessions[actor.identity] = actor
6490:                         if outcome.ok and actor.program_image is not None:
6491:                             self.programs.witness(actor.program_image)
6492:                     if pending is not None:
6493:                         reply = _reply(request, sha, outcome)
6494:                         proposal_id = request["args"]["proposal_id"]
6495:                         reply["result"].setdefault("proposal_id", proposal_id)
6496:                         self.requests.finish_wait(request["request_id"], sha, pending, reply)
6497:                         actor.expired_proposals.discard(proposal_id)
6498:                         return reply
6499:                     if proposal_published:
6500:                         # The timeout won publication. Only the actor retires the late frame.
6501:                         return self._recorded_reply(request, sha)
6502:                     with _dispatch_span("request_bookkeeping", enabled=program):
6503:                         return self._record(request, sha, outcome)
6504:                 except Exception:
6505:                     current = actor.observation
6506:                     if retired is None and (op == OBSERVE or (owns_view and current is not None
6507:                                                              and current.request_id == view.request_id)):
6508:                         retired, actor.observation = current, None
6509:                     if op == SESSION_CLOSE:
6510:                         return _reply(request, sha, Outcome(False, "UNCERTAIN_OUTCOME"))
6511:                     raise
6512:                 finally:
6513:                     if owns_view:
6514:                         actor.successor_view = None
6515:                     self.flights.pop(request["request_id"], None)
6516:                     self.responses.pop(request["request_id"], None)
6517:                     if op == PROPOSE:
6518:                         self.proposal_ready.pop(request["request_id"]).set()
6519:                     actor.pending_jobs -= 1
6520:                     self._prune_proposals(actor)
6521:                     if actor.state == "CLOSED":
6522:                         closed = True
6523:                         self.sessions.pop(actor.identity, None)
6524:                         self.run_bindings = {key: route for key, route in self.run_bindings.items()
6525:                                              if route.actor_id != actor.identity}
6526:                         if op == SESSION_CLOSE and actor.close_context is not None:
6527:                             self.closed_sessions[actor.identity] = _ClosedSession(
6528:                                 actor.identity, actor.close_context, request["request_id"], actor.proposals)
6529:                         if not actor.busy:
6530:                             actor.pool.shutdown(wait=False)
6531:         finally:
6532:             if closed:
6533:                 with self._contexts_lock:
6534:                     self._forget_context(actor.identity)
6535:             if retired is not None:
6536:                 retired.release()
6537: 
6538:     def _draining_outcome(self, proposal):
6539:         # A bound wait already passed the proposal-context check. It can read
6540:         # proof while the actor drains, but cannot revalidate a lease there.
6541:         ready = self.proposal_ready.get(proposal.request_id)
6542:         if ready is None or not ready.is_set():
6543:             return None
6544:         saved = self.requests.lookup(proposal.request_id, proposal.supplied.request_sha256)
6545:         if not isinstance(saved, dict) or saved["result"].get("proposal_id") != proposal.identity:
6546:             return None
6547:         historical = _original_next_action(saved, "inspect_session", {"observe"})
6548:         return Outcome(saved["ok"], saved["code"], _past_result(historical["result"]),
6549:                        saved["evidence"], historical.get("error_detail"))
6550: 
6551:     def _accepted(self, request, sha, actor):
6552:         if request["op"] == WAIT_VERIFY:
6553:             proposal = actor.proposals[request["args"]["proposal_id"]]
6554:             if proposal.outcome is None:
6555:                 return _reply(request, sha, actor.pending_verification(proposal))
6556:             return _reply(request, sha, _hold("verification", "verification_pending", "wait_verify",
6557:                                               retry_after_ms=50, result={"status": "pending"}))
6558:         if request["op"] == SESSION_OPEN:
6559:             self.sessions[actor.identity] = actor
6560:         with actor.view_lock:
6561:             view = actor.successor_view
6562:             owns_view = view is not None and view.request_id == request["request_id"]
6563:             proposal = actor.proposal
6564:             owns_proposal = proposal is not None and proposal.request_id == request["request_id"]
6565:             if request["op"] == PROPOSE and (owns_view or owns_proposal):
6566:                 ready = self.proposal_ready[request["request_id"]]
6567:                 if ready.is_set():
6568:                     return self._publish_context(actor, request, sha, self._recorded_reply(request, sha))
6569:                 # Settlement precedes optional view registration. Never turn its known
6570:                 # delivery back into a pending proposal when the response expires.
6571:                 # An unsent refusal can own a view without ever owning a proposal.
6572:                 outcome = proposal.outcome if owns_proposal else view.fallback
6573:                 if (outcome is not None and (
6574:                         outcome.code in {"SETTLED", "UNPROVED"}
6575:                         and outcome.result.get("delivery", {}).get("status") == "delivered"
6576:                         or owns_view and _unsent_refusal(outcome.code, outcome.result))
6577:                         and time.monotonic() >= (view.deadline if owns_view else ready.deadline)):
6578:                     if owns_view:
6579:                         view.abandoned = True
6580:                         outcome = view.fallback
6581:                     elif "next_context" in outcome.result:
6582:                         outcome = replace(outcome, result=outcome.result | {"next_action": "observe"})
6583:                     if (actor.closing.is_set() or self.stopping.is_set()) and "next_context" in outcome.result:
6584:                         outcome = replace(outcome, result=_past_result(outcome.result))
6585:                     reply = self._record(request, sha, outcome)
6586:                     ready.set()
6587:                     return self._publish_context(actor, request, sha, reply)
6588:             if owns_view and request["op"] == SESSION_OPEN and time.monotonic() >= view.deadline:
6589:                 view.abandoned = True
6590:                 return self._publish_context(actor, request, sha, _reply(request, sha, view.fallback))
6591:         result = actor.snapshot()
6592:         result.update(status="pending", retry_after_ms=50, original_request_id=request["request_id"])
6593:         proposal = actor.proposal
6594:         if proposal is not None and request["request_id"] == proposal.request_id:
6595:             result.update(actor.pending_verification(proposal).result)
6596:         return _reply(request, sha, Outcome(True, "ACCEPTED", result))
6597: 
6598:     @staticmethod
6599:     def _response_deadline(request):
6600:         started = getattr(request, "started", time.monotonic())
6601:         budget = request["args"].get("timeout_ms")
6602:         scale = getattr(request, "scale", None)
6603:         return started + (FACADE_SECONDS * (scale or _request_scale()) if budget is None else budget / 1000)
6604: 
6605:     def _recover_proposal(self, actor, proposal):
6606:         try:
6607:             with self.images.track() if hasattr(self, "images") else nullcontext():
6608:                 actor._rejoin(proposal)
6609:         finally:
6610:             with self.lock:
6611:                 actor.pending_jobs -= 1
6612:                 self._prune_proposals(actor)
6613: 
6614:     def _wait_original(self, request, identity, sha, deadline):
6615:         key, original = request["request_id"], request["args"]["original_request_id"]
6616:         pending = _reply(request, sha, _hold("verification", "original_request_pending", "wait_original",
6617:                                             retry_after_ms=50, result={
6618:                                                 "status": "pending", "original_request_id": original,
6619:                                                 "retry_after_ms": 50}))
6620:         with self.lock:
6621:             if identity != self.identity:
6622:                 return _reply(request, sha, _no_lease("session_not_on_connection"))
6623:             if self.stopping.is_set():
6624:                 return _reply(request, sha, _no_lease("connection_closing"))
6625:             if key == original:
6626:                 return _reply(request, sha, Outcome(False, "REQUEST_ID_CONFLICT"))
6627:             saved = self.requests.claim(key, sha)
6628:             if saved is None:
6629:                 self.requests.complete(key, sha, pending)
6630:             elif isinstance(saved, str):
6631:                 return _reply(request, sha, Outcome(False, saved))
6632:             response = self.responses.get(original)
6633:             proposal_ready = self.proposal_ready.get(original)
6634:         if isinstance(saved, dict):
6635:             if saved["result"].get("status") != "pending":
6636:                 return self._revalidate_original(saved, original, deadline)
6637:             # Replace the actual stored pending reply, including replies recorded before HOLD details.
6638:             pending = saved
6639:         if request["dry_run"]:
6640:             reply = _reply(request, sha, _hold("verification", "dry_run", "submit_new_request"))
6641:         else:
6642:             # Leave room to recheck a returned lease within the original response budget.
6643:             rejoin_deadline = deadline
6644:             if deadline - time.monotonic() > 2 * _REVALIDATION_RESERVE:
6645:                 rejoin_deadline -= _REVALIDATION_RESERVE
6646:             if proposal_ready is not None:
6647:                 if not proposal_ready.wait(timeout=max(0, rejoin_deadline - time.monotonic())):
6648:                     return pending
6649:             elif response is not None and response[0] in _ORIGINAL_OPERATIONS:
6650:                 wait_until = rejoin_deadline if response[0] in {SESSION_OPEN, SESSION_RESUME, PROPOSE} else deadline
6651:                 try:
6652:                     response[1].result(timeout=max(0, wait_until - time.monotonic()))
6653:                 except TimeoutError:
6654:                     return pending
6655:             with self.requests._transaction() as db:
6656:                 row = self.requests._find(db, original)
6657:             terminal = json.loads(row[1]) if row is not None and row[1] is not None else None
6658:             if (terminal is not None and terminal["op"] in _ORIGINAL_OPERATIONS
6659:                     and terminal["request_id"] == original and terminal["effective_request_sha256"] == row[0]):
6660:                 reply = self._original_result(request, sha, terminal, rejoin_deadline, pending)
6661:             else:
6662:                 reply = _reply(request, sha, Outcome(False, "UNCERTAIN_OUTCOME",
6663:                                                      {"original_request_id": original}))
6664:         self.requests.finish_wait(key, sha, pending, reply)
6665:         return self._revalidate_original(reply, original, deadline)
6666: 
6667:     def _revalidate_original(self, reply, original, deadline):
6668:         if reply["code"] not in {"OK", "SETTLED", "UNPROVED"}:
6669:             return reply
6670:         with self.requests._transaction() as db:
6671:             row = self.requests._find(db, original)
6672:         if row is None or row[1] is None:
6673:             return reply
6674:         original_reply = json.loads(row[1])
6675:         op = original_reply["op"]
6676:         if op not in {SESSION_OPEN, SESSION_RESUME, PROPOSE}:
6677:             return reply
6678:         # A saved original lookup can predate the contextual remedy check.
6679:         reply = _original_next_action(reply, "inspect_session", {"observe"})
6680:         key = "next_context" if op == PROPOSE else "context"
6681:         binding = original_reply["result"].get(key)
6682:         with self.lock:
6683:             if binding is None and op == PROPOSE:
6684:                 # A rejoin may have proved delivery after the original reply was recorded.
6685:                 for actor in self.sessions.values():
6686:                     proposal = actor.proposals.get(reply["result"].get("proposal_id"))
6687:                     if proposal is not None and proposal.request_id == original and proposal.outcome is not None:
6688:                         binding = proposal.outcome.result.get(key)
6689:                         break
6690:             if binding is None:
6691:                 return reply
6692:             actor = self.sessions.get(binding["session_id"])
6693:             if (actor is None or actor.lease is None or actor.closing.is_set()
6694:                     or actor.authority_revoked or self.stopping.is_set() or binding != _context(actor.lease)):
6695:                 return reply
6696:             if (op == PROPOSE and getattr(actor, "kind", None) == "browser"
6697:                     and original_reply["result"].get("next_action") == "inspect_session"):
6698:                 return reply
6699:             fallback = reply
6700:             if op == PROPOSE:
6701:                 proposal = actor.proposal
6702:                 if (proposal is None or proposal.request_id != original
6703:                         or proposal.identity != reply["result"].get("proposal_id")):
6704:                     return reply
6705:                 # With no time to prove a fresh lease, the caller can still try
6706:                 # closing with its preceding lease. _close_actor checks native custody.
6707:                 if (not actor.input_fenced and actor.state == "AGENT"
6708:                         and actor._prior_close_admits({"context": proposal.context}, actor.lease)):
6709:                     fallback = _original_next_action(reply, "session_close", {"inspect_session"})
6710:             if (actor.busy or (actor.replay_check is not None and not actor.replay_check.done())
6711:                     or time.monotonic() >= deadline):
6712:                 return fallback
6713:             lease = actor.lease
6714:             check = actor.replay_check = actor.pool.submit(actor.replay_status, "AGENT")
6715:         try:
6716:             checked = check.result(timeout=max(0, deadline - time.monotonic()))
6717:         except TimeoutError:
6718:             return fallback
6719:         except (OSError, ValueError):
6720:             return reply
6721:         with self.lock:
6722:             if (checked and actor.replay_check is check and not actor.busy and actor.lease is lease
6723:                     and (op != PROPOSE or actor.proposal is proposal)
6724:                     and actor.state == "AGENT" and not actor.input_fenced and not actor.closing.is_set()
6725:                     and not actor.authority_revoked and not self.stopping.is_set()):
6726:                 if op == PROPOSE and time.monotonic() >= deadline:
6727:                     return fallback
6728:                 actor.published_lease = lease
6729:                 current = dict(reply, result=reply["result"] | {key: binding})
6730:                 return _original_next_action(current, "observe", {None, "inspect_session"})
6731:         return reply
6732: 
```
