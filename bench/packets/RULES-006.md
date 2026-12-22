# src/authority.rs, lines 4131 to 4606, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
4131:     fn ground_publication(&mut self, id: &str) -> Result<Value> {
4132:         require(self.owned.is_some(), "borrowed_read_only")?;
4133:         require(!self.retired, "retired_session")?;
4134:         require(!self.uncertain, "delivery_uncertain")?;
4135:         self.refresh()?;
4136:         let epoch = (self.geometry, self.control);
4137:         let (run, frame) = self
4138:             .visual
4139:             .as_ref()
4140:             .and_then(|v| v.publication.as_ref().map(|(f, _, _)| (&v.run, f)))
4141:             .or_else(|| {
4142:                 let e = self.editor.as_ref()?;
4143:                 Some((&e.run, e.publication.as_ref()?))
4144:             })
4145:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
4146:         require(
4147:             id == frame.frame_id
4148:                 && frame.sequence == self.sequence
4149:                 && frame.xid == self.w.xid
4150:                 && (frame.geometry_epoch, frame.control_epoch) == epoch
4151:                 && self
4152:                     .grant
4153:                     .as_ref()
4154:                     .is_some_and(|(f, at)| f == id && *at == epoch),
4155:             "stale_frame",
4156:         )?;
4157:         self.unobscured()?;
4158:         let seq = frame.sequence;
4159:         let mut publication = json!({"run":run,"frame":frame,"targets":[],"choices":[]});
4160:         if self.fixture.is_some() {
4161:             let snapshot = self.fixture_read(
4162:                 seq,
4163:                 &FixtureRead::Elements {
4164:                     text_of: None,
4165:                     text_container: None,
4166:                 },
4167:             )?;
4168:             require(
4169:                 snapshot["truncated"] == false && snapshot["skipped_frames"] == 0,
4170:                 "incomplete_ground_targets",
4171:             )?;
4172:             let rows = fixture_targets(&snapshot)?;
4173:             // Read a unique combobox in the bounded fixture path. The CDP text read
4174:             // checks editability and sensitivity before returning a label.
4175:             let mut choices = rows.iter().filter(|row| {
4176:                 row["purpose"] == "form-choice"
4177:                     && row["states"]["expanded"] != true
4178:                     && row["states"]["enabled"] == true
4179:                     && row["actionable"] == true
4180:             });
4181:             if let (Some(target), None) = (choices.next(), choices.next()) {
4182:                 let choice_id = target["id"].as_str().expect("projected element id");
4183:                 match self.fixture_read(
4184:                     seq,
4185:                     &FixtureRead::Elements {
4186:                         text_of: Some(choice_id.into()),
4187:                         text_container: None,
4188:                     },
4189:                 ) {
4190:                     Ok(readback) => {
4191:                         require(
4192:                             readback["elements"] == snapshot["elements"],
4193:                             "changed_ground_publication",
4194:                         )?;
4195:                         let text = &readback["editable_text"];
4196:                         if let Some(label) = text["text"].as_str().filter(|s| !s.trim().is_empty())
4197:                             && text["id"] == choice_id
4198:                             && text["truncated"] == false
4199:                             && text["length_unit"] == "unicode_code_points"
4200:                             && text["bytes"].as_u64() == Some(label.len() as u64)
4201:                             && text["value_len"].as_u64() == Some(label.chars().count() as u64)
4202:                             && text["value_len"] == target["value_len"]
4203:                         {
4204:                             publication["choices"] =
4205:                                 json!([{"element_id":choice_id,"label":label}]);
4206:                         }
4207:                     }
4208:                     Err(e) if matches!(e.code.as_str(), "invalid_selector" | "sensitive_text") => {}
4209:                     Err(e) => return Err(e),
4210:                 }
4211:             }
4212:             publication["targets"] = Value::Array(rows);
4213:         }
4214:         require(
4215:             serde_json::to_vec(&publication)?.len() <= crate::ipc::result_room(),
4216:             "ground_publication_limit",
4217:         )?;
4218:         Ok(publication)
4219:     }
4220:     fn sample(&mut self, session: &str, host: &str, passive: bool) -> Result<Output> {
4221:         self.sample_with_ax(session, host, passive, !passive)
4222:     }
4223:     fn sample_with_ax(
4224:         &mut self,
4225:         session: &str,
4226:         host: &str,
4227:         passive: bool,
4228:         read_program_ax: bool,
4229:     ) -> Result<Output> {
4230:         let result = self.sample_frame(session, host, passive, read_program_ax);
4231:         if (self.program.is_some() || self.owned_browser.is_some())
4232:             && let Err(error) = &result
4233:         {
4234:             if error.code == CHILD_DEADLINE {
4235:                 self.revoke_publication();
4236:             } else {
4237:                 self.revoke();
4238:             }
4239:         }
4240:         result
4241:     }
4242:     fn sample_frame(
4243:         &mut self,
4244:         session: &str,
4245:         host: &str,
4246:         passive: bool,
4247:         read_program_ax: bool,
4248:     ) -> Result<Output> {
4249:         let started = Instant::now();
4250:         authority_live()?;
4251:         if self.owned_browser.is_some()
4252:             && let Some(owned) = &mut self.owned
4253:         {
4254:             owned.sample_source_access();
4255:         }
4256:         if self.activation.is_none() {
4257:             self.refresh()?;
4258:             #[cfg(test)]
4259:             tests::interpose(&tests::AFTER_CAPTURE_REFRESH);
4260:         }
4261:         let w = self.w.clone();
4262:         let main = self.main();
4263:         let multiple = self.dead.program.as_ref().is_some_and(|p| p.live.len() > 1);
4264:         let expects_editor = ProgramEdit::expects_editor(&w, main);
4265:         let edit_before = if read_program_ax && let Some(editor) = &mut self.program_edit {
4266:             let title = x11::title(&self.x, w.xid)?;
4267:             // Settlement already polls for a successor frame with Visual taken.
4268:             let mode = if self.visual.is_some() {
4269:                 ProgramRead::Observe { expects_editor }
4270:             } else {
4271:                 ProgramRead::Recheck(None)
4272:             };
4273:             let result = editor.capture_probe(&w, &title, main, multiple, mode);
4274:             authority_live()?;
4275:             Some(result)
4276:         } else {
4277:             None
4278:         };
4279:         let (g, c) = (self.geometry, self.control);
4280:         let owners = self
4281:             .program
4282:             .as_ref()
4283:             .map(|p| p.owners(&self.x, &w))
4284:             .transpose()?;
4285:         let display = self.program.as_ref().map(|p| p.display.clone());
4286:         let d = display.as_deref().map(deadline_display_lock).transpose()?;
4287:         let mut window = None;
4288:         let mut popups = Vec::new();
4289:         let capture = || {
4290:             x11::unobscured(&self.x, &w)?;
4291:             x11::captured(&self.x, &w)
4292:         };
4293:         let pixels = || {
4294:             if let (Some(p), Some(d), Some(owners)) = (&self.program, &d, &owners) {
4295:                 require(d.revision == p.focus.0, "late_frame")?;
4296:                 if !passive {
4297:                     d.idle()?;
4298:                 }
4299:                 x11::grabbed(&self.x, || {
4300:                     let owned = |pid| owners.contains_key(&pid);
4301:                     p.pixels(&self.x, &w, owned)?;
4302:                     let mut covered = false;
4303:                     let proved = |pid| same_process(owners, pid);
4304:                     popups = x11::program_popups(&self.x, &w, proved, |id| {
4305:                         let modal = x11::modal_above(&self.x, p.main.xid, w.xid, id, owned)?;
4306:                         covered |= modal;
4307:                         Ok(modal)
4308:                     })?;
4309:                     require(!covered, "unjoined_effect")?;
4310:                     let result = if popups.is_empty() {
4311:                         x11::captured(&self.x, &w)?
4312:                     } else {
4313:                         x11::captured_screen(&self.x, &w)?
4314:                     };
4315:                     let title = x11::title(&self.x, w.xid)?;
4316:                     window = Some((p.focus.0, p.main.xid, title, p.path[0].2));
4317:                     Ok(result)
4318:                 })
4319:             } else if self.owned.is_some() && self.profile.is_none() {
4320:                 x11::grabbed(&self.x, || {
4321:                     x11::focus(&self.x, w.xid)?;
4322:                     capture()
4323:                 })
4324:             } else {
4325:                 let result = capture()?;
4326:                 x11::unobscured(&self.x, &w)?;
4327:                 Ok(result)
4328:             }
4329:         };
4330:         let mut document = None;
4331:         let mut owned_document = None;
4332:         let mut browser_dialog = None;
4333:         let mut browser_popups = Vec::new();
4334:         let result = match (&self.profile, &mut self.fixture) {
4335:             (Some(p), _) if self.view.reader.is_some() => {
4336:                 let port = self.view.port()?;
4337:                 let mut port = deadline_lock(&port)?;
4338:                 require_child_room(Duration::from_secs(2))?;
4339:                 port.during_capture(p, &self.x, &w, pixels)
4340:                     .map(|(_, frame)| frame)
4341:             }
4342:             // Settle polls inside `Visual::execute` run with `visual` taken and bind no document.
4343:             (None, Some(f)) if !passive && self.visual.is_some() => {
4344:                 require_child_room(Duration::from_secs(2))?;
4345:                 f.port
4346:                     .during_capture(&f.profile, &self.x, &w, pixels)
4347:                     .map(|(proof, frame)| {
4348:                         document = Some(loaded(&proof));
4349:                         frame
4350:                     })
4351:             }
4352:             _ => match &mut self.owned_browser {
4353:                 Some(b) if !passive => {
4354:                     b.publication = None;
4355:                     if self.visual.is_none() {
4356:                         // Visual settlement has already spent the grant and
4357:                         // retains its minimum budget for the successor proof.
4358:                         require_child_room(Duration::from_secs(2))?;
4359:                     }
4360:                     owned_cdp_deadline(&mut b.port)?;
4361:                     let surface = (&b.profile, self.x.as_ref(), &w);
4362:                     let (before, dialog) = timed("cdp", || {
4363:                         let before = b
4364:                             .port
4365:                             .capture_document(surface, b.current_document.as_ref())?;
4366:                         let dialog = b.port.check_owned_dialog(surface, &before)?;
4367:                         Ok::<_, Fault>((before, dialog))
4368:                     })?;
4369:                     let world_revision = b.port.owned_world_revision();
4370:                     let paint_before = if dialog.is_none() {
4371:                         timed("cdp", || b.port.first_paint_pending(&before, &w))
4372:                     } else {
4373:                         PaintReadiness::default()
4374:                     };
4375:                     let mut paint = (false, false);
4376:                     let result = timed("observe_capture", || {
4377:                         x11::capture_browser(&self.x, &w, &mut browser_popups)
4378:                     })?;
4379:                     #[cfg(test)]
4380:                     if tests::ROTATE_BROWSER_AFTER_PIXELS.replace(false) {
4381:                         b.port
4382:                             .evaluate_browser_fixture("history.pushState(null, '', '/rotated')")?;
4383:                     }
4384:                     timed("cdp", || {
4385:                         if let Some(dialog) = dialog {
4386:                             require(
4387:                                 b.port.check_owned_dialog(surface, &before)?.as_ref()
4388:                                     == Some(&dialog),
4389:                                 "stale_browser_target",
4390:                             )?;
4391:                             browser_dialog = Some(dialog);
4392:                         } else {
4393:                             let paint_after = b.port.first_paint_pending(&before, &w);
4394:                             let (before_held, after_held) =
4395:                                 (paint_before.document_pending, paint_after.document_pending);
4396:                             paint = (
4397:                                 before_held && after_held,
4398:                                 before_held
4399:                                     || after_held
4400:                                     || paint_before.canvas_pending(&result.0, w.width)
4401:                                     || paint_after.canvas_pending(&result.0, w.width),
4402:                             );
4403:                             b.port
4404:                                 .check_owned_document(surface.0, surface.1, surface.2, &before)?;
4405:                         }
4406:                         Ok::<_, Fault>(())
4407:                     })?;
4408:                     owned_document = Some((before, world_revision, paint));
4409:                     Ok(result)
4410:                 }
4411:                 Some(_) => timed("observe_capture", || {
4412:                     x11::capture_browser(&self.x, &w, &mut browser_popups)
4413:                 }),
4414:                 _ => timed("observe_capture", pixels),
4415:             },
4416:         };
4417:         if d.is_some() {
4418:             self.x.get_input_focus()?.reply()?;
4419:             self.drain()?;
4420:         } else if result.is_ok() {
4421:             self.refresh()?;
4422:         }
4423:         let (rgb, bpp, capture_ns, normalize_ns) = result?;
4424:         same_publication((g, c), (self.geometry, self.control))?;
4425:         drop(d);
4426:         let program_ax = if let Some(before) = edit_before {
4427:             let joined = before.and_then(|before| {
4428:                 let title = window.as_ref().map(|(_, _, title, _)| title.as_str());
4429:                 let after = self.program_edit.as_mut().unwrap().probe(
4430:                     &w,
4431:                     title,
4432:                     main,
4433:                     multiple,
4434:                     ProgramRead::Recheck(None),
4435:                 )?;
4436:                 ProgramEdit::join(before, after, expects_editor)
4437:             });
4438:             authority_live()?;
4439:             Some(joined.map_or_else(ProgramAx::failed, |sample| {
4440:                 ProgramAx::Joined(Box::new(sample))
4441:             }))
4442:         } else {
4443:             None
4444:         };
4445:         let t = Instant::now();
4446:         let sha256 = frame::digest(&rgb);
4447:         let hash_ns = ns(t);
4448:         let visual_rgb = (!passive
4449:             && self.visual.is_some()
4450:             && browser_dialog.is_none()
4451:             && (self.owned_browser.is_none() || owned_document.is_some()))
4452:         .then(|| rgb.clone());
4453:         #[cfg(test)]
4454:         tests::interpose(&tests::BEFORE_PROGRAM_PUBLICATION);
4455:         let t = Instant::now();
4456:         let id = token()?;
4457:         let mut owners = owners;
4458:         if let (Some(p), Some(owners)) = (&self.program, &mut owners) {
4459:             let current = p.owners(&self.x, &w)?;
4460:             owners.retain(|pid, birth| current.get(pid) == Some(birth));
4461:         }
4462:         let d = display.as_deref().map(deadline_display_lock).transpose()?;
4463:         if let (Some(p), Some(d), Some(owners)) = (&mut self.program, &d, &owners) {
4464:             require((d.revision, d.focus) == p.focus, "late_frame")?;
4465:             if !passive {
4466:                 d.idle()?;
4467:             }
4468:             let x = &self.x;
4469:             x11::grabbed(x, || {
4470:                 let focus = x.get_input_focus()?.reply()?.focus;
4471:                 drain_events(
4472:                     x,
4473:                     p.main.xid,
4474:                     (&mut self.geometry, &mut self.control, &mut self.dead),
4475:                     self.activation.as_mut(),
4476:                 )?;
4477:                 same_publication((g, c), (self.geometry, self.control))?;
4478:                 if let Some(a) = &self.activation {
4479:                     a.valid()?;
4480:                     require(
4481:                         a.cut == FocusCut::Destination && focus == w.xid,
4482:                         "unjoined_effect",
4483:                     )?;
4484:                 }
4485:                 let owned = |pid| owners.contains_key(&pid);
4486:                 p.pixels(x, &w, owned)?;
4487:                 own_popups(x, &w, owners)?;
4488:                 if matches!(program_ax, Some(ProgramAx::Joined(_))) {
4489:                     require(
4490:                         window.as_ref().is_some_and(|(_, _, title, _)| {
4491:                             x11::title(x, w.xid).is_ok_and(|current| current == *title)
4492:                         }),
4493:                         "late_frame",
4494:                     )?;
4495:                 }
4496:                 require(x.get_input_focus()?.reply()?.focus == focus, "late_frame")
4497:             })?;
4498:         }
4499:         authority_live()?;
4500:         let sequence = if passive {
4501:             &mut self.view_sequence
4502:         } else {
4503:             &mut self.sequence
4504:         };
4505:         *sequence = sequence
4506:             .checked_add(1)
4507:             .ok_or_else(|| Fault::refuse("sequence_exhausted"))?;
4508:         if !passive {
4509:             self.popups = popups;
4510:         }
4511:         if !passive
4512:             && !self.uncertain
4513:             && self.activation.is_none()
4514:             && self.profile.is_none()
4515:             && self.provider.is_none()
4516:         {
4517:             self.grant = Some((id.clone(), (g, c)));
4518:         }
4519: 
4520:         let f = Frame {
4521:             session: session.into(),
4522:             host: host.into(),
4523:             pid: w.pid,
4524:             start_time: w.start_time,
4525:             frame_id: id,
4526:             sequence: *sequence,
4527:             geometry_epoch: g,
4528:             control_epoch: c,
4529:             xid: w.xid,
4530:             width: w.width,
4531:             height: w.height,
4532:             stride: usize::from(w.width) * 3,
4533:             depth: if self.owned_browser.is_some() {
4534:                 self.x.setup().roots[0].root_depth
4535:             } else {
4536:                 w.depth
4537:             },
4538:             bpp,
4539:             source: "x11.GetImage".into(),
4540:             guest: None,
4541:             sha256,
4542:             capture_ns,
4543:             normalize_ns,
4544:             hash_ns,
4545:             publish_ns: ns(t),
4546:         };
4547:         let metadata = serde_json::to_value(&f)?;
4548:         if let (Some(b), Some((document, world_revision, (first_paint_pending, paint_pending)))) =
4549:             (&mut self.owned_browser, owned_document)
4550:         {
4551:             let document_id = b.document_id(&document)?;
4552:             b.publication = Some(BrowserPublication {
4553:                 frame: f.frame_id.clone(),
4554:                 document,
4555:                 dialog: browser_dialog,
4556:                 dialog_observed: false,
4557:                 document_id,
4558:                 world_revision,
4559:                 first_paint_pending,
4560:                 paint_pending,
4561:                 popups: browser_popups,
4562:                 fields: None,
4563:                 tab_offer: None,
4564:             });
4565:         }
4566:         if let Some(ax) = program_ax {
4567:             self.program_edit.as_mut().unwrap().publication = Some(ProgramPublication {
4568:                 frame: f.frame_id.clone(),
4569:                 drawable: w.clone(),
4570:                 ax,
4571:             });
4572:         }
4573:         let source = visual_rgb
4574:             .as_ref()
4575:             .and_then(|_| RasterSource::read(self, &f));
4576:         if !passive && let Some(editor) = &mut self.editor {
4577:             editor.publication = Some(f);
4578:             editor.targets = None;
4579:         } else if let (Some(visual), Some(rgb)) = (&mut self.visual, visual_rgb) {
4580:             let window = window.map(|(revision, main, title, parent)| (revision, json!({
4581:                 "frame_id":f.frame_id,"active":w.xid,"main":main,"title":title,"parent":parent,
4582:                 "root_origin":[w.x,w.y],"size":[w.width,w.height],"dialog":w.xid != main
4583:             })));
4584:             self.raster_history
4585:                 .published(visual.publication.take(), &f, source, started);
4586:             visual.publication = Some((f, rgb, window));
4587:             if let Some(fixture) = &mut self.fixture {
4588:                 fixture.document = document;
4589:             }
4590:         }
4591:         Ok((metadata, rgb))
4592:     }
4593:     fn act(&mut self, frame: &str, g: &Gesture) -> Result<Output> {
4594:         self.dispatch(frame, g, None, None, None)
4595:     }
4596:     fn dispatch(
4597:         &mut self,
4598:         frame: &str,
4599:         g: &Gesture,
4600:         focus: Option<FocusProgram>,
4601:         program_target: Option<ProgramTarget<'_>>,
4602:         input: Option<RasterDispatch<'_, '_>>,
4603:     ) -> Result<Output> {
4604:         self.dispatch_checked(frame, g, focus, program_target, input, None)
4605:     }
4606: 
```
