# src/authority.rs, lines 8146 to 8967, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
8146: struct Editor {
8147:     run: String,
8148:     doc: Document,
8149:     disk: String,
8150:     publication: Option<Frame>,
8151:     projection: Option<Value>,
8152:     targets: Option<Value>,
8153: }
8154: impl Binding {
8155:     fn observe(&mut self, session: &str, host: &str) -> Result<Output> {
8156:         self.observe_with(session, host, Document::buffer)
8157:     }
8158:     fn observe_with(
8159:         &mut self,
8160:         session: &str,
8161:         host: &str,
8162:         mut buffer: impl FnMut(&Frame, &[u8], &str) -> Result<Value>,
8163:     ) -> Result<Output> {
8164:         require(!self.retired, "retired_session")?;
8165:         require(self.browser.is_none(), "structured_observation_required")?;
8166:         if self.editor.is_none() {
8167:             return self.capture(session, host);
8168:         }
8169:         let until = child_deadline(4.0, Duration::from_secs(2));
8170:         let out = with_child_deadline(until, || {
8171:             loop {
8172:                 authority_live()?;
8173:                 let out = self.capture(session, host)?;
8174:                 let editor = self.editor.as_mut().expect("owned editor");
8175:                 let f = editor
8176:                     .publication
8177:                     .as_ref()
8178:                     .expect("captured editor publication");
8179:                 if let Some(proof) = &mut editor.projection
8180:                     && proof["sha256"] == f.sha256
8181:                     && proof["geometry_epoch"] == f.geometry_epoch
8182:                     && proof["text"] == editor.doc.expected.trim_end_matches('\n')
8183:                 {
8184:                     proof["frame_id"] = json!(f.frame_id);
8185:                     proof["sequence"] = json!(f.sequence);
8186:                     return Ok(out);
8187:                 }
8188:                 match buffer(f, &out.1, &editor.doc.expected) {
8189:                     Ok(proof) => {
8190:                         editor.projection = Some(proof);
8191:                         return Ok(out);
8192:                     }
8193:                     Err(e) => {
8194:                         release(&mut self.credits, &f.frame_id)?;
8195:                         self.grant.take();
8196:                         if e.code != "buffer_mismatch" || !retry_poll(until) {
8197:                             return Err(e);
8198:                         }
8199:                     }
8200:                 }
8201:             }
8202:         });
8203:         out.map_err(|error| {
8204:             if error.code == CHILD_DEADLINE {
8205:                 Fault::refuse("buffer_mismatch")
8206:             } else {
8207:                 error
8208:             }
8209:         })
8210:     }
8211:     fn issue(&mut self, frame: &str) -> Result<Output> {
8212:         self.holder.ai()?;
8213:         require(self.editor.is_some(), "act_owned_only")?;
8214:         self.refresh()?;
8215:         x11::focus(&self.x, self.w.xid)?;
8216:         let editor = self
8217:             .editor
8218:             .as_mut()
8219:             .ok_or_else(|| Fault::refuse("act_owned_only"))?;
8220:         require(
8221:             self.grant.as_ref() == Some(&(frame.into(), (self.geometry, self.control)))
8222:                 && !self.uncertain,
8223:             "invalid_grant",
8224:         )?;
8225:         let proof = editor
8226:             .projection
8227:             .as_ref()
8228:             .filter(|v| v["frame_id"] == frame)
8229:             .ok_or_else(|| Fault::refuse("missing_projection"))?;
8230:         let mut table = json!({});
8231:         for kind in ["type", "key", "wait", "done"] {
8232:             table[kind] = json!({"target":token()?,"element_id":match kind {"type"=>Some("editor.text"),"key"=>Some("editor.save"),_=>None}});
8233:         }
8234:         editor.targets = Some(table.clone());
8235:         Ok(json_output(json!({"targets":table,"observation":proof})))
8236:     }
8237: }
8238: pub(crate) struct Job {
8239:     ledger: Arc<Ledger>,
8240:     binding: Option<Arc<AuthorityLock<Binding>>>,
8241:     host: String,
8242:     deadline: AuthorityDeadline,
8243: }
8244: 
8245: fn bound_click_feedback(reply: &mut Value) {
8246:     // IPC attaches Browser timing after the CDP stage finishes. Reserve space
8247:     // for the aggregated stages. Program timing is already in the terminal.
8248:     const BROWSER_TIMING_ROOM: usize = 4096;
8249:     let browser = reply.get("feedback").is_some();
8250:     if !browser && reply["terminal"].get("feedback").is_none() {
8251:         return;
8252:     }
8253:     let reserve = if browser { BROWSER_TIMING_ROOM } else { 0 };
8254:     let room = crate::ipc::result_room().saturating_sub(reserve);
8255:     if serde_json::to_vec(reply).is_ok_and(|bytes| bytes.len() <= room) {
8256:         return;
8257:     }
8258:     let record = if browser {
8259:         reply
8260:     } else {
8261:         &mut reply["terminal"]
8262:     };
8263:     record.as_object_mut().unwrap().remove("feedback");
8264: }
8265: 
8266: fn bound_editable_reply(reply: &mut Value) -> Result<()> {
8267:     if reply["terminal"]["effect"].get("editable").is_some()
8268:         && serde_json::to_vec(reply)?.len() > crate::ipc::result_room()
8269:     {
8270:         let effect = reply["terminal"]["effect"].as_object_mut().unwrap();
8271:         if effect.contains_key("insert_readback") {
8272:             effect.remove("editable");
8273:             if serde_json::to_vec(reply)?.len() <= crate::ipc::result_room() {
8274:                 return Ok(());
8275:             }
8276:         }
8277:         let count = reply["terminal"]["dispatch_count"].take();
8278:         reply["terminal"] =
8279:             json!({"status":"unknown","dispatch_count":count,"reason":"ax_text_extent"});
8280:     }
8281:     Ok(())
8282: }
8283: 
8284: impl Job {
8285:     fn proposal_history(
8286:         &self,
8287:         p: &Proposal,
8288:         browser: Option<bool>,
8289:         rejoin: bool,
8290:     ) -> Result<(History, bool)> {
8291:         if p.decision.action.raster() && browser != Some(false) {
8292:             // Browser callers can reuse a run ID across sessions. Include the
8293:             // session so rejoin can find the receipt even after close.
8294:             let key = format!(
8295:                 "browser-{}",
8296:                 frame::digest(format!("{}:{}", p.run, p.session).as_bytes())
8297:             );
8298:             match self.ledger.read(&key) {
8299:                 Ok(history) => return Ok((history, false)),
8300:                 Err(e) if e.code == "journal_unavailable" => {}
8301:                 Err(e) => return Err(e),
8302:             }
8303:             if browser == Some(true) {
8304:                 require(!rejoin, "unknown_proposal")?;
8305:                 self.ledger.check_unused(&key)?;
8306:                 return Ok((
8307:                     History {
8308:                         run: key,
8309:                         session: p.session.clone(),
8310:                         host: self.host.clone(),
8311:                         entries: vec![],
8312:                     },
8313:                     true,
8314:                 ));
8315:             }
8316:         }
8317:         Ok((self.ledger.read(&p.run)?, false))
8318:     }
8319: 
8320:     pub(crate) fn run(self, mut p: Proposal, rejoin: bool) -> Result<Output> {
8321:         let _scope = self.deadline.enter();
8322:         authority_live()?;
8323:         let click = p.decision.action.kind == "click";
8324:         let raster = p.decision.action.raster();
8325:         let mut guard = self.binding.as_deref().map(deadline_lock).transpose()?;
8326:         #[cfg(test)]
8327:         tests::interpose(&tests::AFTER_JOB_LOCK);
8328:         let browser = guard.as_ref().map(|b| b.owned_browser.is_some());
8329:         require(
8330:             raster || browser != Some(true),
8331:             "owned_browser_target_required",
8332:         )?;
8333:         let visual = guard.as_ref().map(|b| b.visual.is_some());
8334:         let digest = if p.focus_program.is_some() || visual == Some(true) {
8335:             p.normalize_visual()?
8336:         } else {
8337:             let normalized = if click {
8338:                 p.normalize_browser_click()
8339:             } else {
8340:                 p.normalize()
8341:             };
8342:             match normalized {
8343:                 // Without a binding only a replay can answer; every route canonicalizes alike.
8344:                 Err(e) if visual.is_none() => p.normalize_visual().map_err(|_| e)?,
8345:                 digest => digest?,
8346:             }
8347:         };
8348:         let (mut h, create) = self.proposal_history(&p, browser, rejoin)?;
8349:         let answer = |terminal: Value| -> Result<Value> {
8350:             let mut reply = json!({"run":p.run,"proposal_id":p.proposal_id,"body_sha256":digest,"original_host":p.host,"reply_host":self.host,"terminal":terminal});
8351:             bound_editable_reply(&mut reply)?;
8352:             Ok(reply)
8353:         };
8354:         if let Some(t) = h.lookup(&p.proposal_id, &digest)? {
8355:             return Ok(json_output(answer(t)?));
8356:         }
8357:         require(!rejoin, "unknown_proposal")?;
8358:         authority_live()?;
8359:         require(
8360:             h.host == p.host && p.host == self.host && h.session == p.session,
8361:             "foreign_proposal",
8362:         )?;
8363:         let binding = guard
8364:             .as_mut()
8365:             .ok_or_else(|| Fault::refuse("retired_session"))?;
8366:         if crate::ipc::has_proposal_control() {
8367:             require(raster, "unsupported_action")?;
8368:         }
8369:         require(!binding.retired, "retired_session")?;
8370:         require(binding.profile.is_none(), "observation_only")?;
8371:         require(
8372:             p.focus_program.is_none() || binding.program.is_some() && visual == Some(true),
8373:             "unsupported_action",
8374:         )?;
8375:         require(
8376:             !raster
8377:                 || (binding.program.is_some() || binding.owned_browser.is_some())
8378:                     && visual == Some(true),
8379:             "unsupported_action",
8380:         )?;
8381:         let guest = matches!(p.decision.action.kind.as_str(), "guest_click" | "guest_key");
8382:         if let Some(viewer) = &binding.viewer {
8383:             require(viewer.registration.run == p.run, "foreign_run")?;
8384:             require(guest, "unsupported_action")?;
8385:             require(
8386:                 binding
8387:                     .provider
8388:                     .as_ref()
8389:                     .is_some_and(|v| v.allows(Capability::GuestGesture)),
8390:                 "unsupported_capability",
8391:             )?;
8392:         } else {
8393:             require(!guest, "viewer_required")?;
8394:             require(
8395:                 binding.editor.as_ref().is_some_and(|e| e.run == p.run)
8396:                     || binding.visual.as_ref().is_some_and(|v| v.run == p.run)
8397:                     || binding.browser.as_ref().is_some_and(|b| b.run == p.run)
8398:                     || binding
8399:                         .ax
8400:                         .as_ref()
8401:                         .is_some_and(|a| a.registration.run == p.run),
8402:                 "foreign_run",
8403:             )?;
8404:             require(
8405:                 binding.visual.is_some()
8406:                     || click == (binding.browser.is_some() || binding.ax.is_some()),
8407:                 "unsupported_action",
8408:             )?;
8409:             if let Some(provider) = &binding.provider {
8410:                 require(
8411:                     provider.allows(Capability::ToggleWithEffect),
8412:                     "unsupported_capability",
8413:                 )?;
8414:             }
8415:         }
8416:         binding.holder.ai()?;
8417:         let guest_intent = if guest {
8418:             h.settled()?;
8419:             require(!binding.uncertain, "delivery_uncertain")?;
8420:             let result = binding.viewer_guard().and_then(|_| {
8421:                 require_child_room(Duration::from_secs(3))?;
8422:                 let w = binding.w.clone();
8423:                 binding.viewer.as_mut().unwrap().prepare(&p, &w)
8424:             });
8425:             if result.as_ref().is_err_and(|e| e.code != "deadline") {
8426:                 binding.retire();
8427:             }
8428:             Some(result?)
8429:         } else {
8430:             None
8431:         };
8432:         h.admit(&p, &digest)?;
8433:         require(!binding.uncertain, "delivery_uncertain")?;
8434:         authority_live()?;
8435:         let start = Instant::now();
8436:         self.ledger.write(&h, create)?;
8437:         let sync_ns = ns(start);
8438:         let mut observation = json!({"dispatch_count":0,"journal_sync_ns":sync_ns,"admitted_mono_ns":crate::action::mono_ns()});
8439:         let result = if let Err(expired) = authority_live() {
8440:             Err(expired)
8441:         } else if let Some(intent) = guest_intent {
8442:             let w = binding.w.clone();
8443:             let result = binding
8444:                 .viewer_guard()
8445:                 .and_then(|_| {
8446:                     // Gesture has three seconds, followed by a two-second poll
8447:                     // window whose last raster call can run for three seconds.
8448:                     require_child_room(Duration::from_secs(8))?;
8449:                     binding
8450:                         .viewer
8451:                         .as_ref()
8452:                         .unwrap()
8453:                         .deliver(&p, &w, intent, &mut observation)
8454:                 })
8455:                 .and_then(|_| binding.viewer_guard().map(drop));
8456:             if result.as_ref().is_err_and(|e| e.code != "deadline") {
8457:                 binding.retire();
8458:             }
8459:             result
8460:         } else if let Some(mut visual) = binding.visual.take() {
8461:             let result = visual.execute(binding, &p, &mut observation);
8462:             binding.visual = Some(visual);
8463:             result
8464:         } else if let Some(mut editor) = binding.editor.take() {
8465:             let result = editor.execute(binding, &p, &mut observation);
8466:             binding.editor = Some(editor);
8467:             result
8468:         } else if binding.ax.is_some() {
8469:             require_child_room(Duration::from_secs(3)).and_then(|()| {
8470:                 let mut ax = binding.ax.take().unwrap();
8471:                 binding.grant = None;
8472:                 let result = ax.execute(&p, &mut observation, binding.w.pid, |r| {
8473:                     binding.refresh()?;
8474:                     r.window(&binding.x, &binding.w)?;
8475:                     authority_live()?;
8476:                     Ok((binding.geometry, binding.control))
8477:                 });
8478:                 binding.ax = Some(ax);
8479:                 result
8480:             })
8481:         } else {
8482:             let Binding { x, w, browser, .. } = &mut **binding;
8483:             require_child_room(Duration::from_secs(3)).and_then(|()| {
8484:                 browser
8485:                     .as_mut()
8486:                     .ok_or_else(|| Fault::refuse("browser_required"))?
8487:                     .execute(x, w, &p, &mut observation)
8488:             })
8489:         };
8490:         match result.and_then(|()| authority_live()) {
8491:             Ok(()) if observation["status"] == "unproved" => {}
8492:             Ok(()) => observation["status"] = json!("settled"),
8493:             Err(e) => {
8494:                 observation["status"] = json!(if observation["dispatch_count"] == 0 {
8495:                     "refused"
8496:                 } else {
8497:                     "unknown"
8498:                 });
8499:                 observation["reason"] = json!(e.code);
8500:             }
8501:         }
8502:         let mut reply = answer(observation)?;
8503:         if let Some(timing) = native_timing() {
8504:             reply["terminal"]["_native_timing"] = timing;
8505:         }
8506:         bound_click_feedback(&mut reply);
8507:         if reply["terminal"].get("_native_timing").is_some()
8508:             && serde_json::to_vec(&reply)?.len() > crate::ipc::result_room()
8509:         {
8510:             reply["terminal"]
8511:                 .as_object_mut()
8512:                 .unwrap()
8513:                 .remove("_native_timing");
8514:         }
8515:         let terminal = &reply["terminal"];
8516:         if terminal["status"] == "unknown" {
8517:             binding.uncertain = true;
8518:             binding.revoke();
8519:         }
8520:         h.entries.last_mut().expect("admitted entry").terminal = Some(terminal.clone());
8521:         if let Err(e) = self.ledger.write(&h, false) {
8522:             binding.uncertain = true;
8523:             binding.revoke();
8524:             return Err(e);
8525:         }
8526:         Ok(json_output(reply))
8527:     }
8528: }
8529: pub(crate) fn retry_poll(until: Instant) -> bool {
8530:     retry_named_poll(until, "poll_wait")
8531: }
8532: 
8533: fn retry_named_poll(until: Instant, stage: &'static str) -> bool {
8534:     let until = DEADLINE.get().map_or(until, |d| until.min(d.end()));
8535:     let Some(remaining) = until.checked_duration_since(Instant::now()) else {
8536:         return false;
8537:     };
8538:     timed(stage, || {
8539:         std::thread::sleep(remaining.min(Duration::from_millis(25)))
8540:     });
8541:     Instant::now() < until
8542: }
8543: 
8544: fn settle_retry(until: Instant) -> Result<bool> {
8545:     let retry = retry_poll(until);
8546:     if !retry {
8547:         match authority_live() {
8548:             Err(error) if error.code != CHILD_DEADLINE => return Err(error),
8549:             _ => {}
8550:         }
8551:     }
8552:     Ok(retry)
8553: }
8554: 
8555: impl Editor {
8556:     fn execute(&mut self, b: &mut Binding, p: &Proposal, record: &mut Value) -> Result<()> {
8557:         let a = &p.decision.action;
8558:         let table = self
8559:             .targets
8560:             .as_ref()
8561:             .ok_or_else(|| Fault::refuse("target_not_issued"))?;
8562:         let grant = &table[&a.kind];
8563:         require(
8564:             grant["target"] == p.target && grant["element_id"].as_str() == a.element_id.as_deref(),
8565:             "invalid_target",
8566:         )?;
8567:         let before = self
8568:             .publication
8569:             .as_ref()
8570:             .ok_or_else(|| Fault::refuse("missing_publication"))?;
8571:         b.refresh()?;
8572:         x11::focus(&b.x, b.w.xid)?;
8573:         require(
8574:             b.grant.as_ref() == Some(&(p.frame.clone(), (b.geometry, b.control)))
8575:                 && before.host == p.host
8576:                 && before.session == p.session
8577:                 && before.frame_id == p.frame
8578:                 && before.sequence == b.sequence
8579:                 && before.geometry_epoch == b.geometry
8580:                 && before.control_epoch == b.control,
8581:             "stale_target",
8582:         )?;
8583:         p.check_extent(before.width, before.height)?;
8584:         record["before"] = json!(before);
8585:         match a.kind.as_str() {
8586:             "wait" | "done" => {
8587:                 if a.kind == "wait" {
8588:                     authority_sleep(Duration::from_millis(a.ms.unwrap_or(0).into()))?;
8589:                 } else {
8590:                     let (bytes, proof) = self.doc.read()?;
8591:                     require(
8592:                         bytes == self.doc.expected.as_bytes()
8593:                             && self.doc.saved.as_ref() == Some(&proof),
8594:                         "goal_unproved",
8595:                     )?;
8596:                     record["effect"] = proof;
8597:                 }
8598:                 b.grant.take();
8599:                 self.targets = None;
8600:                 return Ok(());
8601:             }
8602:             _ => (),
8603:         }
8604:         let old = self.doc.expected.clone();
8605:         let wanted = if let Some(text) = &a.text {
8606:             let expected = format!("{old}{text}");
8607:             require(
8608:                 expected.len() <= 8192
8609:                     && expected.trim_end_matches('\n') != old.trim_end_matches('\n'),
8610:                 "unobservable_edit",
8611:             )?;
8612:             record["prior_effect"] = self
8613:                 .projection
8614:                 .as_ref()
8615:                 .filter(|v| v["frame_id"] == before.frame_id)
8616:                 .ok_or_else(|| Fault::refuse("missing_projection"))?
8617:                 .clone();
8618:             expected
8619:         } else {
8620:             let (bytes, proof) = self.doc.read()?;
8621:             require(
8622:                 bytes == self.disk.as_bytes() && bytes != old.as_bytes(),
8623:                 "save_precondition",
8624:             )?;
8625:             record["prior_effect"] = proof;
8626:             old.clone()
8627:         };
8628:         let dispatch = Instant::now();
8629:         let ack = b.act(
8630:             &p.frame,
8631:             &a.text.clone().map_or(Gesture::Save, Gesture::Text),
8632:         );
8633:         if b.grant.is_none() {
8634:             self.targets = None;
8635:         }
8636:         record["dispatch_ns"] = json!(ns(dispatch));
8637:         record["dispatch_end_mono_ns"] = json!(crate::action::mono_ns());
8638:         if ack.is_ok() || b.uncertain {
8639:             record["dispatch_count"] = json!(1);
8640:         }
8641:         record["ack"] = ack?.0;
8642:         let start = Instant::now();
8643:         let until = child_deadline(4.0, Duration::from_secs(2));
8644:         let mut polls = 0;
8645:         let mut last_probe_failure = None;
8646:         let effect = with_child_deadline(until, || -> Result<Value> {
8647:             loop {
8648:                 authority_live()?;
8649:                 polls += 1;
8650:                 let (meta, bytes) = b.capture(&p.session, &p.host)?;
8651:                 b.grant.take();
8652:                 let f: Frame = serde_json::from_value(meta)?;
8653:                 release(&mut b.credits, &f.frame_id)?;
8654:                 require(
8655:                     f.sequence > before.sequence
8656:                         && f.geometry_epoch == before.geometry_epoch
8657:                         && f.control_epoch == before.control_epoch + 1
8658:                         && f.xid == before.xid
8659:                         && f.pid == before.pid
8660:                         && f.start_time == before.start_time,
8661:                     "unjoined_effect",
8662:                 )?;
8663:                 let probe = if a.kind == "type" {
8664:                     Document::buffer(&f, &bytes, &wanted)
8665:                 } else {
8666:                     self.doc.read().and_then(|(disk, proof)| {
8667:                         require(disk == wanted.as_bytes(), "saved_bytes_missing")?;
8668:                         Ok(proof)
8669:                     })
8670:                 };
8671:                 match probe {
8672:                     Ok(v) => {
8673:                         b.refresh()?;
8674:                         x11::focus(&b.x, b.w.xid)?;
8675:                         authority_live()?;
8676:                         require(
8677:                             b.geometry == f.geometry_epoch && b.control == f.control_epoch,
8678:                             "unjoined_effect",
8679:                         )?;
8680:                         record["after"] = json!(f);
8681:                         break Ok(v);
8682:                     }
8683:                     Err(e)
8684:                         if matches!(
8685:                             e.code.as_str(),
8686:                             "buffer_mismatch" | "saved_bytes_missing" | "unstable_document"
8687:                         ) && settle_retry(until)? =>
8688:                     {
8689:                         last_probe_failure = Some(e);
8690:                     }
8691:                     Err(e) => break Err(e),
8692:                 }
8693:             }
8694:         });
8695:         record["effect_wait_ns"] = json!(ns(start));
8696:         record["settle_end_mono_ns"] = json!(crate::action::mono_ns());
8697:         record["polls"] = json!(polls);
8698:         let proof = effect.map_err(|error| {
8699:             if error.code == CHILD_DEADLINE {
8700:                 last_probe_failure.unwrap_or_else(|| Fault::refuse("deadline"))
8701:             } else {
8702:                 error
8703:             }
8704:         })?;
8705:         self.doc.expected = wanted;
8706:         self.doc.saved = if a.kind == "key" {
8707:             self.disk = self.doc.expected.clone();
8708:             Some(proof.clone())
8709:         } else {
8710:             None
8711:         };
8712:         record["effect"] = proof;
8713:         Ok(())
8714:     }
8715: }
8716: /// Native target producers supply a stable per-surface id, a rectangle in full-frame
8717: /// pixels (top-left origin), explicit booleans for actionability, visibility and
8718: /// enabled state, and bounded display text. A CDP box exists only for a visible node.
8719: fn fixture_targets(snapshot: &Value) -> Result<Vec<Value>> {
8720:     let rows = snapshot["elements"]
8721:         .as_array()
8722:         .ok_or_else(|| Fault::refuse("invalid_ground_targets"))?;
8723:     rows.iter()
8724:         .map(|row| {
8725:             let invalid = || Fault::refuse("invalid_ground_targets");
8726:             let id = row["id"].as_str().ok_or_else(invalid)?;
8727:             let role = row["role"].as_str().ok_or_else(invalid)?;
8728:             let name = row["name"].as_str().ok_or_else(invalid)?;
8729:             let states = row["states"].as_object().ok_or_else(invalid)?;
8730:             // In CDP an absent disabled property reports null.
8731:             Ok(json!({
8732:                 "id": id, "role": role, "name": name.trim(), "bbox": row["box"],
8733:                 "actionable": row["actionable"] == true || role == "switch",
8734:                 "states": {
8735:                     "enabled": states.get("enabled") != Some(&Value::Bool(false)),
8736:                     "visible": true, "focused": row["focused"] == true,
8737:                     "checked": states.get("checked"), "expanded": states.get("expanded"),
8738:                     "selected": states.get("selected"),
8739:                 },
8740:                 "value_len": row["value_len"],
8741:                 "purpose": (role == "combobox").then_some("form-choice"),
8742:             }))
8743:         })
8744:         .collect()
8745: }
8746: 
8747: /// The owned Chrome fixture: its admitted origin and entry, launch candidate and CDP pipe.
8748: struct Fixture {
8749:     origin: String,
8750:     entry: String,
8751:     profile: crate::profile::Candidate,
8752:     port: ProfilePort,
8753:     // The entry document the current visual publication was captured on.
8754:     document: Option<Value>,
8755: }
8756: struct OwnedBrowser {
8757:     profile: crate::profile::Candidate,
8758:     port: ProfilePort,
8759:     publication: Option<BrowserPublication>,
8760:     _clone_receipt: Option<Value>,
8761:     click: bool,
8762:     type_text: bool,
8763:     key: bool,
8764:     identity: String,
8765:     serial: u64,
8766:     current_document: Option<OwnedDocument>,
8767: }
8768: 
8769: fn owned_cdp_deadline(port: &mut ProfilePort) -> Result<()> {
8770:     authority_live()?;
8771:     port.owned_deadline();
8772:     Ok(())
8773: }
8774: 
8775: impl OwnedBrowser {
8776:     fn proves_raster(
8777:         &mut self,
8778:         x: &X,
8779:         w: &Witness,
8780:         frame: &str,
8781:         proof: &BrowserRasterReadback,
8782:     ) -> Result<bool> {
8783:         let at = self
8784:             .publication
8785:             .as_ref()
8786:             .filter(|at| at.frame == frame)
8787:             .ok_or_else(|| Fault::refuse("unjoined_effect"))?;
8788:         self.port
8789:             .prove_raster_readback((&self.profile, x, w), &at.document, proof)
8790:     }
8791: 
8792:     fn document_id(&mut self, document: &OwnedDocument) -> Result<String> {
8793:         if self.current_document.as_ref() != Some(document) {
8794:             self.port.clear_clipboard();
8795:             self.serial = self
8796:                 .serial
8797:                 .checked_add(1)
8798:                 .ok_or_else(|| Fault::refuse("epoch_exhausted"))?;
8799:             self.current_document = Some(document.clone());
8800:         }
8801:         Ok(frame::digest(
8802:             format!("{}:{}", self.identity, self.serial).as_bytes(),
8803:         ))
8804:     }
8805: }
8806: 
8807: struct BrowserPublication {
8808:     frame: String,
8809:     document: OwnedDocument,
8810:     dialog: Option<JavaScriptDialog>,
8811:     dialog_observed: bool,
8812:     document_id: String,
8813:     world_revision: u64,
8814:     // Held before and after the pixel capture.
8815:     first_paint_pending: bool,
8816:     // Held before or after the pixel capture.
8817:     paint_pending: bool,
8818:     popups: Vec<x11::SurfaceRect>,
8819:     fields: Option<Vec<BrowserField>>,
8820:     tab_offer: Option<crate::cdp::TabOffer>,
8821: }
8822: 
8823: impl BrowserPublication {
8824:     fn field(&self, id: &str) -> Result<&BrowserField> {
8825:         self.fields
8826:             .as_ref()
8827:             .and_then(|fields| fields.iter().find(|field| field.row["id"] == id))
8828:             .ok_or_else(|| Fault::refuse("stale_browser_target"))
8829:     }
8830: }
8831: 
8832: fn hover_browser_field(x: &X, w: &Witness, field: &BrowserField) -> Result<x11::HoverMotion> {
8833:     let center = field.center();
8834:     let motion = x11::owned_hover_motion(x, w, center, authority_live)?;
8835:     if motion == x11::HoverMotion::X11
8836:         || x.extension_information(x11rb::protocol::xtest::X11_EXTENSION_NAME)?
8837:             .is_none()
8838:     {
8839:         return Ok(motion);
8840:     }
8841: 
8842:     // XTEST needs a position change to wake the armed pointer listener.
8843:     // Stay inside the field and clear of any owned popup on the way back.
8844:     let [cx, cy] = center;
8845:     let adjacent = x11::grabbed(x, || {
8846:         let popups = x11::browser_surface(x, w)?;
8847:         Ok([[cx + 1, cy], [cx - 1, cy], [cx, cy + 1], [cx, cy - 1]]
8848:             .into_iter()
8849:             .find(|&point| {
8850:                 x11::covers(field.bounds(), point)
8851:                     && !popups.iter().any(|&popup| x11::covers(popup, point))
8852:             }))
8853:     })?;
8854:     if let Some(point) = adjacent {
8855:         x11::owned_hover_motion(x, w, point, authority_live)?;
8856:         x11::owned_hover_motion(x, w, center, authority_live)
8857:     } else {
8858:         Ok(motion)
8859:     }
8860: }
8861: 
8862: fn browser_input_cap(input: &BrowserInput, field: Option<&BrowserField>) -> Duration {
8863:     // Reserve room for the dispatch and its successor proof before spending
8864:     // the publication. Each phase separately clamps its CDP calls.
8865:     let seconds = match input {
8866:         BrowserInput::TabKey { .. } | BrowserInput::TabUrl { .. } => 6,
8867:         BrowserInput::Click { .. } if field.is_some_and(|field| !field.editable()) => 9,
8868:         BrowserInput::Key { keysym, .. }
8869:             if field.is_some_and(BrowserField::enters)
8870:                 && (keysym.eq_ignore_ascii_case("enter")
8871:                     || keysym.eq_ignore_ascii_case("return")) =>
8872:         {
8873:             9
8874:         }
8875:         _ => 4,
8876:     };
8877:     Duration::from_secs(seconds)
8878: }
8879: 
8880: /// Refuse an input whose point or path a popup of its own Program covers.
8881: fn check_program_popups(popups: &[x11::SurfaceRect], gesture: &Gesture) -> Result<()> {
8882:     let (from, to) = match *gesture {
8883:         Gesture::Click(x, y) => ((x, y), (x, y)),
8884:         Gesture::Pointer(PointerAction::Drag(from, to)) => (from, to),
8885:         Gesture::Pointer(action) => (action.destination(), action.destination()),
8886:         _ => return Ok(()),
8887:     };
8888:     let [x, y, right, bottom] = [from.0, from.1, to.0, to.1].map(i64::from);
8889:     let (dx, dy) = (right - x, bottom - y);
8890:     // The same points that PointerInput certifies.
8891:     let steps = dx.abs().max(dy.abs()).max(1);
8892:     let covered = (0..=steps).any(|i| {
8893:         let point = [
8894:             x + (i * dx).div_euclid(steps),
8895:             y + (i * dy).div_euclid(steps),
8896:         ];
8897:         popups.iter().any(|&rect| x11::covers(rect, point))
8898:     });
8899:     require(
8900:         !covered,
8901:         "program_popup_covers_input_move_pointer_then_observe",
8902:     )
8903: }
8904: 
8905: /// Whether two samples of a region differ outside every popup.
8906: fn differs<'a>(
8907:     before: impl Iterator<Item = &'a [u8]>,
8908:     after: impl Iterator<Item = &'a [u8]>,
8909:     (x, y, _, _): RasterBox,
8910:     popups: &[x11::SurfaceRect],
8911: ) -> bool {
8912:     before.zip(after).enumerate().any(|(row, (before, after))| {
8913:         before != after
8914:             && before
8915:                 .as_chunks::<3>()
8916:                 .0
8917:                 .iter()
8918:                 .zip(after.as_chunks::<3>().0)
8919:                 .enumerate()
8920:                 .any(|(col, (before, after))| {
8921:                     let point = [i64::from(x) + col as i64, i64::from(y) + row as i64];
8922:                     before != after && !popups.iter().any(|&rect| x11::covers(rect, point))
8923:                 })
8924:     })
8925: }
8926: 
8927: fn check_browser_raster_surface(
8928:     popups: &[x11::SurfaceRect],
8929:     gesture: &Gesture,
8930:     (x, y, w, h): (u16, u16, u16, u16),
8931: ) -> Result<()> {
8932:     let (left, top, right, bottom) = (
8933:         i64::from(x),
8934:         i64::from(y),
8935:         i64::from(x) + i64::from(w),
8936:         i64::from(y) + i64::from(h),
8937:     );
8938:     require(
8939:         !popups.iter().any(|&rect| match *gesture {
8940:             Gesture::Click(x, y) | Gesture::Pointer(PointerAction::DoubleClick((x, y))) => {
8941:                 let [l, t, r, b] = rect;
8942:                 x11::covers(rect, [x.into(), y.into()])
8943:                     || (l < right && r > left && t < bottom && b > top)
8944:             }
8945:             _ => true,
8946:         }),
8947:         "unproved_browser_popup",
8948:     )
8949: }
8950: 
8951: fn check_observed_browser_text_surface(
8952:     popups: &[x11::SurfaceRect],
8953:     field: &BrowserField,
8954:     (x, y, w, h): (u16, u16, u16, u16),
8955: ) -> Result<()> {
8956:     let [x, y, w, h] = [x, y, w, h].map(i64::from);
8957:     let protected = [field.bounds(), [x, y, x + w, y + h]];
8958:     require(
8959:         !popups.iter().any(|&[l, t, r, b]| {
8960:             protected
8961:                 .iter()
8962:                 .any(|&[left, top, right, bottom]| l < right && r > left && t < bottom && b > top)
8963:         }),
8964:         "unproved_browser_popup",
8965:     )
8966: }
8967: 
```
