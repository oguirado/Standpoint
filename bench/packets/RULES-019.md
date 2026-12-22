# src/authority.rs, lines 14087 to 14718, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
14087:                         program_caret || browser_caret,
14088:                         probe,
14089:                         || {
14090:                             let successor =
14091:                                 raster_readback(b, &f, proof, &gesture, editable.as_ref())?;
14092:                             validated = Some(Instant::now());
14093:                             validated.map(|at| (at, successor))
14094:                         },
14095:                     )?;
14096:                     if let Some(mut trial) = b.dead.raster_trial.take() {
14097:                         #[cfg(test)]
14098:                         let evaluation = Instant::now();
14099:                         if RasterSource::read(b, &f).as_ref() == Some(&trial.mask.source)
14100:                             && trial.observe(proof, &gesture, probe, validated).is_some()
14101:                         {
14102:                             #[cfg(test)]
14103:                             {
14104:                                 tests::RASTER_EVAL_NS
14105:                                     .set(tests::RASTER_EVAL_NS.get() + ns(evaluation));
14106:                                 trial.sample_extra(b, proof);
14107:                             }
14108:                             b.dead.raster_trial = Some(trial);
14109:                         } else {
14110:                             b.dead.lose_raster_coverage();
14111:                         }
14112:                     }
14113:                     // F is the first changed capture. The capture has joined
14114:                     // the events queued ahead of its pixels, so paint noted
14115:                     // from here on is later than F.
14116:                     #[cfg(test)]
14117:                     if let Some(canvas) = &mut b.dead.canvas
14118:                         && dwell.first.is_some()
14119:                     {
14120:                         canvas.anchored = true;
14121:                     }
14122:                     // H0: once this reader's own press is accounted for, give
14123:                     // the tracker a baseline of R. Later paint in R ends it
14124:                     // and the next pass takes another.
14125:                     #[cfg(test)]
14126:                     if let Some(rest) = b.dead.rest.as_mut()
14127:                         && rest.wants_anchor()
14128:                         && rest.anchor(&b.x).is_err()
14129:                     {
14130:                         rest.invalidate("capture");
14131:                     }
14132:                     #[cfg(test)]
14133:                     tests::RASTER_PROBE.with_borrow_mut(|observer| {
14134:                         if let Some(observer) = observer {
14135:                             let anchor = dwell
14136:                                 .first
14137:                                 .as_ref()
14138:                                 .filter(|first| first.image.frame_id == f.frame_id)
14139:                                 .map(|first| first.image.since);
14140:                             observer(&f.frame_id, capture_started, anchor);
14141:                         }
14142:                     });
14143:                     if let Some((sample, successor)) = mature {
14144:                         let readback = proof.browser_readback.borrow();
14145:                         let proved = readback.as_ref().map_or(Ok(true), |readback| {
14146:                             b.owned_browser
14147:                                 .as_mut()
14148:                                 .expect("browser readback")
14149:                                 .proves_raster(&b.x, &b.w, &f.frame_id, readback)
14150:                         })?;
14151:                         if download_triggered(b) {
14152:                             authority_live()?;
14153:                             return Ok(None);
14154:                         }
14155:                         if proved {
14156:                             // Fence through the last readback on the same connection.
14157:                             // Never promote G if a drain raced its pixels.
14158:                             b.x.get_input_focus()?.reply()?;
14159:                             wake.replay(b, Vec::new())?;
14160:                             if dwell.interrupted(&mut b.dead) {
14161:                                 continue;
14162:                             }
14163:                             if let Some(run) = hover {
14164:                                 run.window.check()?;
14165:                             }
14166:                             authority_live()?;
14167:                             if Instant::now() >= until {
14168:                                 break;
14169:                             }
14170:                             if unbound_browser_pointer && !prompt_browser_paint {
14171:                                 // Leave the probe armed across interrupted dwell retries.
14172:                                 // Only the ordinary, fenced F/G pair may cast a shadow vote.
14173:                                 #[cfg(test)]
14174:                                 if let Some(probe) = proof.canvas_probe.take() {
14175:                                     let browser = b.owned_browser.as_mut().expect("owned browser");
14176:                                     let vote = (|| {
14177:                                         let at = browser.publication.as_ref()?;
14178:                                         if proof.pre_input_rgb.borrow().as_ref()
14179:                                             != Some(&proof.before_rgb)
14180:                                             || before_document != after_document
14181:                                             || sample.rgb != rgb
14182:                                         {
14183:                                             return None;
14184:                                         }
14185:                                         owned_cdp_deadline(&mut browser.port).ok()?;
14186:                                         let vote = probe.finish(
14187:                                             &mut browser.port,
14188:                                             &at.document,
14189:                                             &b.w,
14190:                                             &rgb,
14191:                                         )?;
14192:                                         browser
14193:                                             .port
14194:                                             .check_owned_document(
14195:                                                 &browser.profile,
14196:                                                 &b.x,
14197:                                                 &b.w,
14198:                                                 &at.document,
14199:                                             )
14200:                                             .ok()?;
14201:                                         authority_live().ok()?;
14202:                                         (Instant::now() < until
14203:                                             && !browser.port.download_triggered())
14204:                                         .then_some(vote)
14205:                                     })();
14206:                                     if let Some(vote) = vote {
14207:                                         if let Some(report) = tests::CANVAS_VOTE.take() {
14208:                                             report(vote);
14209:                                         }
14210:                                     } else {
14211:                                         probe.stop(&mut browser.port);
14212:                                     }
14213:                                 }
14214:                                 break;
14215:                             }
14216:                             if let (Some(before), Some(after)) = (&before_document, after_document)
14217:                             {
14218:                                 record["effect"]["kind"] = json!("browser-region-change");
14219:                                 record["effect"]["before_document_id"] = json!(before);
14220:                                 record["effect"]["after_document_id"] = json!(after);
14221:                                 if let Some(paint) = &click_paint {
14222:                                     paint.record(
14223:                                         &mut record["effect"],
14224:                                         &after,
14225:                                         &proof.before_sha256,
14226:                                     );
14227:                                 }
14228:                                 if let Some(paint) = &dwell.scoped_paint {
14229:                                     record["effect"]["document_id"] = json!(after);
14230:                                     record["effect"]["pressed_region_sha256"] =
14231:                                         json!(proof.before_sha256);
14232:                                     record["effect"]["perimeter_sha256"] =
14233:                                         json!(paint.perimeter_sha256);
14234:                                     record["effect"]["pressed_mono_ns"] = json!(paint.pressed_ns);
14235:                                     record["effect"]["paint_mono_ns"] = json!(paint.paint_ns);
14236:                                 }
14237:                                 if readback
14238:                                     .as_ref()
14239:                                     .is_some_and(BrowserRasterReadback::reports_semantic)
14240:                                 {
14241:                                     record["effect"]["semantic_readback"] = json!("cdp");
14242:                                 }
14243:                                 if let Some(digest) = readback
14244:                                     .as_ref()
14245:                                     .and_then(BrowserRasterReadback::text_value_sha256)
14246:                                 {
14247:                                     record["effect"]["field_value_sha256"] = json!(digest);
14248:                                 }
14249:                             } else {
14250:                                 record["effect"]["kind"] = json!("program-region-change");
14251:                             }
14252:                             record["effect"]["region_changed"] = json!(true);
14253:                             record["effect"]["after_region_sha256"] = json!(sample.sha256);
14254:                             record["effect"]["after_region_frame_id"] = json!(sample.frame_id);
14255:                             record["effect"]["recapture_region_sha256"] = json!(sha256);
14256:                             if let Some(caret) = sample.caret {
14257:                                 record["effect"]["caret"] = caret.witness(&rgb, usize::from(w));
14258:                                 if let Some(guard) = guard {
14259:                                     guard.caret.set(Some(caret));
14260:                                 }
14261:                             }
14262:                             let receiver = proof.receiver.borrow();
14263:                             let receiver = receiver.as_ref().and_then(RasterReceiver::control);
14264:                             if !positioned_click && let Some(issued) = receiver {
14265:                                 record["effect"]["semantic_readback"] = json!("atspi");
14266:                                 // Only the successor the matured anchor and G both read.
14267:                                 if let Some(successor) = successor.as_ref() {
14268:                                     let view = |v: &RasterTargetView| json!({"role":v.role,"name":v.name,"bounds":v.bounds});
14269:                                     record["effect"]["receiver_successor"] = json!({
14270:                                         "issued": view(&issued.view),
14271:                                         "successor": view(&successor.view),
14272:                                     });
14273:                                 }
14274:                             }
14275:                             let undo_redo = matches!(&gesture, Gesture::Chord(keys)
14276:                                         if matches!(keys.as_slice(), [0xffe3, 0x79 | 0x7a]));
14277:                             if !undo_redo
14278:                                 && let Some(issued) = editable.as_ref()
14279:                                 && let Some(receiver) = receiver
14280:                                 && let Some(edit) = b.program_edit.as_mut()
14281:                                 && let Some(Ok(after)) = edit.published(&f.frame_id)
14282:                             {
14283:                                 let before = issued.view("")["text"]
14284:                                     .as_str()
14285:                                     .unwrap_or_default()
14286:                                     .to_owned();
14287:                                 let after = after.view("")["text"]
14288:                                     .as_str()
14289:                                     .unwrap_or_default()
14290:                                     .to_owned();
14291:                                 if before != after {
14292:                                     edit.history = Some(ProgramEditHistory {
14293:                                         receiver: receiver.clone(),
14294:                                         before,
14295:                                         after,
14296:                                     });
14297:                                 }
14298:                             }
14299:                             return Ok(None);
14300:                         }
14301:                     }
14302:                     if !wake.retry(b, &mut dwell, until)? {
14303:                         break;
14304:                     }
14305:                     continue;
14306:                 }
14307:                 popups.extend_from_slice(&b.popups);
14308:                 let changed = same_drawable
14309:                     && differs(
14310:                         crop(pixels, before.width, region),
14311:                         crop(&bytes, f.width, region),
14312:                         region,
14313:                         &popups,
14314:                     );
14315:                 record["effect"] = json!({"after":f});
14316:                 if same_drawable {
14317:                     record["effect"]["region_changed"] = json!(changed);
14318:                 }
14319:                 require(joined, "unjoined_effect")?;
14320:                 if let (Gesture::Paste(text), Some(issued), Some(receiver)) =
14321:                     (&gesture, editable.as_ref(), semantic_edit.as_ref())
14322:                 {
14323:                     if let Some(edit) = b.program_edit.as_mut()
14324:                         && let Some(view) = edit
14325:                             .publication
14326:                             .as_ref()
14327:                             .filter(|view| view.frame == f.frame_id)
14328:                         && let Ok(snapshot) = view.snapshot()
14329:                         && let Ok(after) = &snapshot.editable
14330:                         && after.focused
14331:                         && let Some(access) = &edit.raster_access
14332:                         && let Ok(target) =
14333:                             RasterTargetView::from(ProgramTarget::Editable(after), snapshot)
14334:                         && let Ok(current) = access.receiver(
14335:                             &b.w,
14336:                             &x11::title(&b.x, b.w.xid)?,
14337:                             &target,
14338:                             Some(after.object()),
14339:                             &gesture,
14340:                         )
14341:                         && receiver.same_object(&current)
14342:                         && let after_value =
14343:                             serde_json::from_value::<RasterEditable>(after.view(""))?
14344:                         && serde_json::from_value::<RasterEditable>(issued.view(""))?
14345:                             .proves_replacement(&after_value, text)
14346:                     {
14347:                         authority_live()?;
14348:                         edit.history = ProgramEditHistory::from_edit(current, issued, after);
14349:                         record["effect"]["kind"] = json!("private-clipboard-paste");
14350:                         record["effect"]["sha256"] = json!(frame::digest(text.as_bytes()));
14351:                         record["effect"]["value_sha256"] =
14352:                             json!(frame::digest(after_value.text.as_bytes()));
14353:                         return Ok(None);
14354:                     }
14355:                     require(settle_retry(until)?, "ax_edit_unproved")?;
14356:                     continue;
14357:                 }
14358:                 if let Some(issued) = editable.as_ref().filter(|_| !save) {
14359:                     let text = a.text.as_deref().unwrap_or_default();
14360:                     let epochs = (f.geometry_epoch, f.control_epoch);
14361:                     let mut proved = false;
14362:                     let mut insert_receiver = None;
14363:                     if gedit_insert {
14364:                         let title = x11::title(&b.x, b.w.xid)?;
14365:                         let readback = match (
14366:                             b.program_edit
14367:                                 .as_ref()
14368:                                 .and_then(|edit| edit.raster_access.as_ref()),
14369:                             semantic_edit.as_ref(),
14370:                         ) {
14371:                             (Some(access), Some(receiver)) => {
14372:                                 access.insert_readback(&b.w, &title, receiver)
14373:                             }
14374:                             _ => Err(Fault::refuse("ax_edit_readback_unavailable")),
14375:                         };
14376:                         b.recheck_program_insert(&source, epochs, revision)?;
14377:                         let readback = if x11::title(&b.x, b.w.xid)? == title {
14378:                             readback
14379:                         } else {
14380:                             Err(Fault::refuse("ax_edit_readback_unavailable"))
14381:                         };
14382:                         if let Err(error) = &readback
14383:                             && raster_ax::insert_receiver_changed(&error.code)
14384:                         {
14385:                             return Err(Fault::refuse("ax_edit_receiver_changed"));
14386:                         }
14387:                         if let (Ok(after), Some(receiver)) = (readback, semantic_edit.as_ref())
14388:                             && issued.insert_progress(
14389:                                 &after.editable.text,
14390:                                 after.editable.caret,
14391:                                 text,
14392:                             )?
14393:                         {
14394:                             record["effect"]["insert_readback"] =
14395:                                 raster_ax::insert_witness(&f.frame_id, Some(receiver), Ok(&after));
14396:                             record["effect"]["editable"] = after.editable_view(&f.frame_id);
14397:                             insert_receiver = Some(ProgramInsertReceiver {
14398:                                 drawable: b.w.clone(),
14399:                                 control_epoch: b.control,
14400:                                 receiver: receiver.clone(),
14401:                                 editable: after.editable,
14402:                             });
14403:                             proved = true;
14404:                         }
14405:                     }
14406:                     if let Some(edit) = b.program_edit.as_mut()
14407:                         && let Some(view) = edit
14408:                             .publication
14409:                             .as_ref()
14410:                             .filter(|view| view.frame == f.frame_id && view.drawable == b.w)
14411:                     {
14412:                         match view.ax.sample() {
14413:                             Ok(sample) => {
14414:                                 if let Some(after) = sample.insert_candidate(issued)?
14415:                                     && issued.check_insert(after, text)?
14416:                                     && (!gedit_insert || proved)
14417:                                 {
14418:                                     record["effect"]["editable"] = after.view(&f.frame_id);
14419:                                     edit.history = semantic_edit.as_ref().and_then(|prior| {
14420:                                         let access = edit.raster_access.as_ref()?;
14421:                                         let title = x11::title(&b.x, b.w.xid).ok()?;
14422:                                         let target = RasterTargetView::from(
14423:                                             ProgramTarget::Editable(after),
14424:                                             &sample.snapshot,
14425:                                         )
14426:                                         .ok()?;
14427:                                         let receiver = access
14428:                                             .receiver(
14429:                                                 &b.w,
14430:                                                 &title,
14431:                                                 &target,
14432:                                                 Some(after.object()),
14433:                                                 &gesture,
14434:                                             )
14435:                                             .ok()?;
14436:                                         if !prior.same_object(&receiver) {
14437:                                             return None;
14438:                                         }
14439:                                         ProgramEditHistory::from_edit(receiver, issued, after)
14440:                                     });
14441:                                     proved = true;
14442:                                 }
14443:                             }
14444:                             Err(error) if raster_ax::insert_receiver_changed(&error.code) => {
14445:                                 return Err(Fault::refuse("ax_edit_receiver_changed"));
14446:                             }
14447:                             _ => {}
14448:                         }
14449:                     }
14450:                     if proved {
14451:                         b.recheck_program_insert(&source, epochs, revision)?;
14452:                         authority_live()?;
14453:                         if let Some(receiver) = insert_receiver {
14454:                             b.program_edit.as_mut().unwrap().last_insert = Some(receiver);
14455:                         }
14456:                         record["effect"]["kind"] = json!("visible-buffer-insert");
14457:                         return Ok(None);
14458:                     }
14459:                     // This is the Program adapter's joined delivery with an
14460:                     // unverified effect. Preserve it across the child cutoff.
14461:                     record["effect"]["kind"] = json!("program-insert-readback");
14462:                     record["effect"]["insert_readback"] =
14463:                         json!({"frame_id":f.frame_id,"reason":"ax_edit_readback_unavailable"});
14464:                     insert_unproved = Some((epochs, record["effect"].clone()));
14465:                     require(settle_retry(until)?, CHILD_DEADLINE)?;
14466:                     continue;
14467:                 }
14468:                 if changed || expected.is_none() || !settle_retry(until)? {
14469:                     return Ok(None);
14470:                 }
14471:             }
14472:             record["status"] = json!("unproved");
14473:             record["reason"] = json!("region_change_unproved");
14474:             Ok(None)
14475:         };
14476:         let effect = timed("settle_probe", || with_child_deadline(drain, settle));
14477:         let effect = effect.map_err(|error| {
14478:             let cut = b.owned_browser.as_ref().is_some_and(|b| b.port.read_cut());
14479:             if cut && error.code == "cdp_read_failed" {
14480:                 Fault::refuse(CHILD_DEADLINE)
14481:             } else {
14482:                 error
14483:             }
14484:         });
14485:         b.dead.raster = None;
14486:         let effect = match &startup {
14487:             Some(startup) => timed("settle_probe", || {
14488:                 b.settle_startup(startup, p, record, until, effect)
14489:             }),
14490:             None => effect,
14491:         };
14492:         // The checked ACK proves delivery even when the input replaced the window it was
14493:         // issued for. The effect stays unproved. Without a joined window the refusal stands.
14494:         let moved = match &effect {
14495:             Err(e) => e.code == CHILD_DEADLINE || window_moved(e),
14496:             Ok(_) => covered.get() && record["status"] == "unproved",
14497:         };
14498:         let effect = if moved && !b.uncertain {
14499:             let end = until.max(Instant::now() + WINDOW_CHANGE_ROOM);
14500:             match timed("settle_probe", || b.changed_window(end)) {
14501:                 Ok(after) => {
14502:                     record["status"] = json!("unproved");
14503:                     record["reason"] = json!(if after.xid == source.xid {
14504:                         "region_change_unproved"
14505:                     } else {
14506:                         "program_window_changed"
14507:                     });
14508:                     record["effect"] = json!({"after":after});
14509:                     Ok(None)
14510:                 }
14511:                 Err(_) => effect,
14512:             }
14513:         } else {
14514:             effect
14515:         };
14516:         #[cfg(test)]
14517:         if let Some(proof) = &raster {
14518:             proof.stop_canvas(b);
14519:         }
14520:         let effect = match hover {
14521:             Some(run) => run.window.check().and(effect),
14522:             None => effect,
14523:         };
14524:         let effect = match effect {
14525:             Err(error)
14526:                 if matches!(gesture, Gesture::Paste(_))
14527:                     && raster.is_none()
14528:                     && !b.uncertain
14529:                     && b.w == source
14530:                     && (b.geometry, b.control)
14531:                         == (before.geometry_epoch, before.control_epoch + 1) =>
14532:             {
14533:                 record["status"] = json!("unproved");
14534:                 record["reason"] = json!(error.code);
14535:                 Ok(None)
14536:             }
14537:             Err(error) if error.code == CHILD_DEADLINE => {
14538:                 if let Some((epochs, abstention)) = insert_unproved {
14539:                     b.recheck_program_insert(&source, epochs, revision)?;
14540:                     record["effect"] = abstention;
14541:                     Ok(None)
14542:                 } else if raster.is_some() {
14543:                     record["status"] = json!("unproved");
14544:                     record["reason"] = json!("region_change_unproved");
14545:                     Ok(None)
14546:                 } else if focus.is_some() {
14547:                     Err(Fault::refuse("unjoined_effect"))
14548:                 } else if clipboard || editable.is_some() && !save {
14549:                     Err(Fault::refuse("ax_edit_unproved"))
14550:                 } else if record["effect"]["after"].is_object() {
14551:                     // The last joined frame is still the result of an ordinary change poll.
14552:                     Ok(None)
14553:                 } else {
14554:                     Err(Fault::refuse("unjoined_effect"))
14555:                 }
14556:             }
14557:             other => other,
14558:         };
14559:         if raster.is_some() && matches!(effect, Ok(None)) && download_triggered(b) {
14560:             record["status"] = json!("unproved");
14561:             record["reason"] = json!("download_unproved");
14562:         }
14563:         let effect = if focus.is_some() {
14564:             let receipt = b.finish_activation(effect.as_ref().ok().and_then(Option::as_ref));
14565:             effect.and_then(|frame| {
14566:                 let activation = receipt
14567:                     .map_err(|_| Fault::refuse("unjoined_effect"))?
14568:                     .ok_or_else(|| Fault::refuse("unjoined_effect"))?;
14569:                 record["effect"] = json!({"after":frame,"activation":activation});
14570:                 Ok(())
14571:             })
14572:         } else {
14573:             effect.map(drop)
14574:         };
14575:         record["effect_wait_ns"] = json!(ns(start));
14576:         record["settle_end_mono_ns"] = json!(crate::action::mono_ns());
14577:         record["polls"] = json!(polls);
14578:         effect
14579:     }
14580: }
14581: 
14582: /// How long a change that a click proved inside a startup dialog waits for it to close.
14583: const STARTUP_LINGER: Duration = Duration::from_secs(1);
14584: 
14585: /// The startup dialog one input was issued for, and the windows that existed before it.
14586: struct StartupJoin {
14587:     dialog: StartupDialog,
14588:     known: HashSet<u32>,
14589:     /// Return activates the dialog's default button.
14590:     confirmed: bool,
14591: }
14592: 
14593: impl Binding {
14594:     fn startup_join(
14595:         x: &X,
14596:         windows: &ProgramWindows,
14597:         active: &Witness,
14598:         owners: &Owners,
14599:         confirmed: bool,
14600:     ) -> Result<Option<StartupJoin>> {
14601:         let dialog = windows.current_startup(x, active, owners)?;
14602:         Ok(dialog.map(|dialog| StartupJoin {
14603:             known: windows
14604:                 .live
14605:                 .keys()
14606:                 .chain(&windows.excluded)
14607:                 .copied()
14608:                 .collect(),
14609:             dialog: dialog.clone(),
14610:             confirmed,
14611:         }))
14612:     }
14613: 
14614:     /// Join a closed startup dialog to its primary. The ordinary outcome stands while the
14615:     /// dialog stays, and a closed dialog without a proved successor stays unjoined.
14616:     fn settle_startup(
14617:         &mut self,
14618:         join: &StartupJoin,
14619:         p: &Proposal,
14620:         record: &mut Value,
14621:         until: Instant,
14622:         outcome: Result<Option<Frame>>,
14623:     ) -> Result<Option<Frame>> {
14624:         if outcome.as_ref().is_err_and(|e| {
14625:             e.rc != 2 || matches!(e.code.as_str(), "deadline" | CHILD_DEADLINE | "cancelled")
14626:         }) || record["status"] == "unproved"
14627:         {
14628:             return outcome;
14629:         }
14630:         let (dialog, root) = (join.dialog.dialog.xid, join.dialog.root.xid);
14631:         // A click may only change an option, so its joined change waits briefly. Return confirms,
14632:         // and a broken join is already the first sign of closing: both keep the whole bound.
14633:         let linger = if outcome.is_ok() && !join.confirmed {
14634:             until.min(Instant::now() + STARTUP_LINGER)
14635:         } else {
14636:             until
14637:         };
14638:         // Without a window manager the mapped primary covers the dialog that is closing.
14639:         while x11::viewable(&self.x, dialog)? && (root == dialog || !x11::viewable(&self.x, root)?)
14640:         {
14641:             if !settle_retry(linger)? {
14642:                 return outcome;
14643:             }
14644:         }
14645:         match with_child_deadline(until, || self.startup_successor(join, p, until)) {
14646:             Ok(after) => {
14647:                 record["effect"] = json!({
14648:                     "kind":"program-startup-dialog-closed","after":after,
14649:                     "dialog":drawable_identity(&join.dialog.dialog),
14650:                     "root":drawable_identity(&join.dialog.root),
14651:                     "successor":drawable_identity(&self.w),
14652:                 });
14653:                 Ok(None)
14654:             }
14655:             Err(e) if e.rc != 2 || e.code == "deadline" => Err(e),
14656:             Err(_) if x11::viewable(&self.x, dialog)? => outcome,
14657:             Err(_) => Err(Fault::refuse("unjoined_effect")),
14658:         }
14659:     }
14660: 
14661:     /// Capture the primary twice at one epoch. Its remapping and layout then have settled,
14662:     /// so the successor frame that the journal keeps can still be followed.
14663:     fn startup_successor(
14664:         &mut self,
14665:         join: &StartupJoin,
14666:         p: &Proposal,
14667:         until: Instant,
14668:     ) -> Result<Frame> {
14669:         let mut settled: Option<Frame> = None;
14670:         loop {
14671:             authority_live()?;
14672:             self.holder.ai()?;
14673:             require(!self.uncertain, "delivery_uncertain")?;
14674:             let frame = if x11::viewable(&self.x, join.dialog.dialog.xid)? {
14675:                 None
14676:             } else {
14677:                 let captured = self.capture_frame(&p.session, &p.host, false);
14678:                 // A settlement probe never exports an input grant.
14679:                 self.grant.take();
14680:                 match captured {
14681:                     Ok((meta, _)) => {
14682:                         release(&mut self.credits, meta["frame_id"].as_str().unwrap())?;
14683:                         let frame: Frame = serde_json::from_value(meta)?;
14684:                         self.startup_succeeded(join).then_some(frame)
14685:                     }
14686:                     Err(e)
14687:                         if e.rc == 2 && !matches!(e.code.as_str(), "deadline" | CHILD_DEADLINE) =>
14688:                     {
14689:                         None
14690:                     }
14691:                     Err(e) => return Err(e),
14692:                 }
14693:             };
14694:             settled = match (settled, frame) {
14695:                 (Some(first), Some(frame))
14696:                     if (first.xid, first.geometry_epoch, first.control_epoch)
14697:                         == (frame.xid, frame.geometry_epoch, frame.control_epoch) =>
14698:                 {
14699:                     return Ok(frame);
14700:                 }
14701:                 (_, frame) => frame,
14702:             };
14703:             require(settle_retry(until)?, "unjoined_effect")?;
14704:         }
14705:     }
14706: 
14707:     /// The focused drawable is the dialog's own root, or a primary mapped after the input.
14708:     fn startup_succeeded(&self, join: &StartupJoin) -> bool {
14709:         let (startup, w) = (&join.dialog, &self.w);
14710:         self.program.as_ref().is_some_and(|p| {
14711:             p.main.xid == w.xid && p.path.first().is_some_and(|entry| entry.0 == w.xid)
14712:         }) && w.xid != startup.dialog.xid
14713:             && (w.xid == startup.root.xid || !join.known.contains(&w.xid))
14714:             && startup.succeeded_by(w)
14715:             && x11::primary(&self.x, w.xid).unwrap_or(false)
14716:     }
14717: }
14718: 
```
