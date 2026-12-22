# src/run_executor.rs, lines 3989 to 4719, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/run_executor.rs

```text
3989: fn capture(b: &Binding, area: Rect) -> Result<Vec<u8>> {
3990:     b.holder.ai()?;
3991:     require(!b.retired && !b.uncertain, "custody_unavailable")?;
3992:     let area = rect(area)?;
3993:     x11::grabbed(&b.x, || {
3994:         x11::live(&b.x, &b.w, true)?;
3995:         x11::focus(&b.x, b.w.xid)?;
3996:         if b.owned_browser.is_some() {
3997:             require(
3998:                 x11::browser_surface(&b.x, &b.w)?.is_empty(),
3999:                 "stale_browser_target",
4000:             )?;
4001:         } else {
4002:             x11::unobscured(&b.x, &b.w)?;
4003:         }
4004:         timed("observe_capture", || x11::captured_region(&b.x, &b.w, area))
4005:     })
4006: }
4007: 
4008: /// The last pre-press check is inside the existing receiver's X grab. Never
4009: /// call a semantic provider here. Its reply can itself require the X server.
4010: pub(super) struct ProgramPress<'a, 'w> {
4011:     window: &'a mut StepWindow<'w>,
4012:     area: Rect,
4013:     pixels: &'a [u8],
4014:     condition: Option<&'a Predicate>,
4015: }
4016: 
4017: impl ProgramPress<'_, '_> {
4018:     pub(super) fn check(&mut self, x: &X, w: &Witness) -> Result<()> {
4019:         require(
4020:             x11::captured_region(x, w, rect(self.area)?)? == self.pixels,
4021:             "stale_region",
4022:         )?;
4023:         if let Some(Predicate::Region {
4024:             r#box: area,
4025:             sha256,
4026:         }) = self.condition
4027:         {
4028:             require(
4029:                 frame::digest(&x11::captured_region(x, w, rect(*area)?)?) == *sha256,
4030:                 "precondition_failed",
4031:             )?;
4032:         }
4033:         self.window.prepare_input(Input::Direct)?;
4034:         Ok(())
4035:     }
4036: }
4037: 
4038: fn program_area(bounds: ax::Bounds) -> Result<Rect> {
4039:     let (x, y, w, h) = bounds;
4040:     let n = |v| u32::try_from(v).map_err(|_| Fault::refuse("outside_frame"));
4041:     require(w > 0 && h > 0, "outside_frame")?;
4042:     Ok(Rect {
4043:         x: n(x)?,
4044:         y: n(y)?,
4045:         w: n(w)?,
4046:         h: n(h)?,
4047:     })
4048: }
4049: 
4050: enum Witnessed {
4051:     Control {
4052:         target: ax::Target,
4053:         walk: Box<ax::Walk>,
4054:         signalled: bool,
4055:     },
4056:     Editor(Box<Editable>),
4057:     Browser(Box<BrowserRasterReadback>),
4058:     Form {
4059:         document: String,
4060:         frame: String,
4061:         target: String,
4062:         original: Box<Value>,
4063:         selection: Option<String>,
4064:     },
4065: }
4066: 
4067: enum Feedback {
4068:     Stable(Visible),
4069:     Navigation(Box<Navigation>),
4070:     JoinedSince(u64),
4071: }
4072: 
4073: struct Visible {
4074:     area: Rect,
4075:     digest: String,
4076:     witnessed: Witnessed,
4077:     stability: Duration,
4078: }
4079: 
4080: impl Visible {
4081:     /// Local feedback must be new at the receiver and survive a second
4082:     /// independent sample. A moved pointer or a window-wide delta is not a
4083:     /// control-state transition.
4084:     fn verify(
4085:         b: &Binding,
4086:         area: Rect,
4087:         cold: &[u8],
4088:         before: &[u8],
4089:         witnessed: Witnessed,
4090:         window: &StepWindow<'_>,
4091:     ) -> Result<Self> {
4092:         let (_, _, w, h) = rect(area)?;
4093:         require(
4094:             w > 0
4095:                 && h > 0
4096:                 && cold.len() == usize::from(w) * usize::from(h) * 3
4097:                 && cold.len() == before.len(),
4098:             "invalid_expectation_region",
4099:         )?;
4100:         let end = window
4101:             .deadline()
4102:             .min(Instant::now() + Duration::from_millis(450));
4103:         // Calculator can paint an intermediate button shade for a full
4104:         // poll interval after the value has changed. Require the same
4105:         // changed patch across three intervals before taking the successor.
4106:         let dwell = match &witnessed {
4107:             Witnessed::Control { walk, .. } if walk.calculator => Duration::from_millis(75),
4108:             _ => Duration::from_millis(17),
4109:         };
4110:         let mut candidate = None;
4111:         loop {
4112:             window.check()?;
4113:             let start = Instant::now();
4114:             let after = capture(b, area)?;
4115:             if start >= end || Instant::now() >= end {
4116:                 break;
4117:             }
4118:             require(
4119:                 after.len() == before.len() && !after.is_empty(),
4120:                 "invalid_expectation_region",
4121:             )?;
4122:             if after == before || after == cold {
4123:                 candidate = None;
4124:             } else {
4125:                 let digest = frame::digest(&after);
4126:                 match &candidate {
4127:                     Some((previous, since)) if *previous == digest => {
4128:                         let stability = start.saturating_duration_since(*since);
4129:                         if stability >= dwell {
4130:                             return Ok(Self {
4131:                                 area,
4132:                                 digest,
4133:                                 witnessed,
4134:                                 stability,
4135:                             });
4136:                         }
4137:                     }
4138:                     _ => {
4139:                         // Only pixels stable across motion count. As on the
4140:                         // CDP edit lane, exclude isolated noise and a caret.
4141:                         let width = usize::from(w);
4142:                         let mut bounds = (width, 0, usize::from(h), 0);
4143:                         let mut count = 0;
4144:                         for (i, ((a, b), c)) in cold
4145:                             .as_chunks::<3>()
4146:                             .0
4147:                             .iter()
4148:                             .zip(before.as_chunks::<3>().0)
4149:                             .zip(after.as_chunks::<3>().0)
4150:                             .enumerate()
4151:                         {
4152:                             if a == b && b != c {
4153:                                 bounds.0 = bounds.0.min(i % width);
4154:                                 bounds.1 = bounds.1.max(i % width);
4155:                                 bounds.2 = bounds.2.min(i / width);
4156:                                 bounds.3 = bounds.3.max(i / width);
4157:                                 count += 1;
4158:                             }
4159:                         }
4160:                         candidate =
4161:                             (count >= 6 && bounds.1 >= bounds.0 + 2 && bounds.3 >= bounds.2 + 2)
4162:                                 .then_some((digest, Instant::now()));
4163:                     }
4164:                 }
4165:             }
4166:             if !retry_poll(end) {
4167:                 break;
4168:             }
4169:         }
4170:         Err(Fault::refuse("visible_effect_unproved"))
4171:     }
4172: 
4173:     /// Rejoin the native transition after the independent successor J.
4174:     fn join(&self, b: &mut Binding, w: &StepWindow<'_>) -> Result<()> {
4175:         w.check()?;
4176:         let f = current(b)?;
4177:         let (_, pixels, _) = b
4178:             .visual
4179:             .as_ref()
4180:             .and_then(|v| v.publication.as_ref())
4181:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
4182:         let patch = RasterProof::crop(f, pixels, rect(self.area)?)?;
4183:         require(
4184:             frame::digest(&patch) == self.digest,
4185:             "visible_effect_unproved",
4186:         )?;
4187:         match &self.witnessed {
4188:             Witnessed::Control { target, walk, .. } => {
4189:                 let live = reader(b)?.read(&ax_scope(b)?, Some(target), w.deadline())?;
4190:                 let (prior, after) = (walk.control(target)?, live.control(target)?);
4191:                 require(
4192:                     live.registry == walk.registry
4193:                         && live.application == walk.application
4194:                         && live.window == walk.window
4195:                         && live.calculator == walk.calculator
4196:                         && live.values == walk.values
4197:                         && prior.parent == after.parent
4198:                         && prior.latched() == after.latched(),
4199:                     "ax_target_changed",
4200:                 )?;
4201:             }
4202:             Witnessed::Editor(after) => require(editable(b, w)? == **after, "ax_editable_changed")?,
4203:             Witnessed::Form {
4204:                 document,
4205:                 frame,
4206:                 target,
4207:                 original,
4208:                 selection,
4209:             } => {
4210:                 let browser = b
4211:                     .owned_browser
4212:                     .as_mut()
4213:                     .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
4214:                 let at = browser
4215:                     .publication
4216:                     .as_ref()
4217:                     .filter(|at| at.document_id == *document)
4218:                     .ok_or_else(|| Fault::refuse("rotated_document"))?;
4219:                 browser
4220:                     .port
4221:                     .check_owned_document(&browser.profile, &b.x, &b.w, &at.document)?;
4222:                 let rows = browser
4223:                     .port
4224:                     .owned_fields(&at.document, &b.w, frame, b.sequence)?;
4225:                 let row = &rows
4226:                     .iter()
4227:                     .find(|f| f.row["id"] == *target)
4228:                     .ok_or_else(|| Fault::refuse("stale_browser_target"))?
4229:                     .row;
4230:                 require(
4231:                     row["focused"] == true
4232:                         && ["name", "role", "editable", "box"]
4233:                             .iter()
4234:                             .all(|k| row[*k] == original[*k])
4235:                         && selection.as_ref().is_none_or(|value| {
4236:                             row["select"]["value"] == *value
4237:                                 && row["select"]["text_omitted"] == false
4238:                         }),
4239:                     "unjoined_effect",
4240:                 )?;
4241:                 browser
4242:                     .port
4243:                     .check_owned_document(&browser.profile, &b.x, &b.w, &at.document)?;
4244:             }
4245:             Witnessed::Browser(readback) => {
4246:                 let id = f.frame_id.clone();
4247:                 let browser = b
4248:                     .owned_browser
4249:                     .as_mut()
4250:                     .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
4251:                 let at = browser
4252:                     .publication
4253:                     .as_ref()
4254:                     .filter(|at| at.frame == id)
4255:                     .ok_or_else(|| Fault::refuse("stale_frame"))?;
4256:                 browser
4257:                     .port
4258:                     .check_owned_document(&browser.profile, &b.x, &b.w, &at.document)?;
4259:                 require(
4260:                     browser.proves_raster(&b.x, &b.w, &id, readback)?,
4261:                     "unjoined_effect",
4262:                 )?;
4263:             }
4264:         }
4265:         #[cfg(test)]
4266:         if let Some(interpose) = BEFORE_VISIBLE_RECAPTURE.take() {
4267:             interpose(b);
4268:         }
4269:         require(
4270:             frame::digest(&capture(b, self.area)?) == self.digest,
4271:             "visible_effect_unproved",
4272:         )?;
4273:         w.check()
4274:     }
4275: }
4276: 
4277: struct Delivery<'a, 'w> {
4278:     b: &'a mut Binding,
4279:     window: &'a mut StepWindow<'w>,
4280:     r: &'a mut Receipt,
4281:     trace: &'a mut StepTrace,
4282: }
4283: 
4284: // Before a click's press attempt, the only mouse RPC in run_edit is
4285: // mouseMoved. A read failure follows its send, even without a hover ACK.
4286: pub(super) fn browser_motion(click: bool, attempted: bool, result: &Result<Value>) -> bool {
4287:     if !click || attempted {
4288:         return click;
4289:     }
4290:     let Err(fault) = result else {
4291:         return false;
4292:     };
4293:     let phase = fault.detail.strip_prefix(&fault.code);
4294:     matches!(
4295:         phase,
4296:         Some("_pre_hover_motion_timeout" | "_pre_hover_point" | "_pre_hover_stability")
4297:     ) || (fault.code == "cdp_read_failed"
4298:         && (fault.detail == "Input.dispatchMouseEvent: cdp_read_failed"
4299:             || phase.is_some_and(|s| s.starts_with("_pre_hover_mouse_move_ack_timeout"))))
4300: }
4301: 
4302: impl Delivery<'_, '_> {
4303:     fn browser(&mut self, step: &Step, id: &str) -> Result<(Value, Feedback)> {
4304:         let input = match &step.action {
4305:             Command::Click {} => BrowserInput::Click {
4306:                 target: id.to_owned(),
4307:             },
4308:             Command::Type { text } => BrowserInput::Type {
4309:                 target: id.to_owned(),
4310:                 text: text.clone(),
4311:             },
4312:             Command::Key { keysym } => BrowserInput::Key {
4313:                 target: id.to_owned(),
4314:                 keysym: keysym.clone(),
4315:             },
4316:             _ => return Err(Fault::refuse("unsupported_action")),
4317:         };
4318:         // A click on a non-editable target takes the activation path that
4319:         // `standpoint_propose` uses. The edit path proves editable focus only.
4320:         let field = self
4321:             .b
4322:             .owned_browser
4323:             .as_ref()
4324:             .and_then(|b| b.publication.as_ref()?.field(id).ok());
4325:         let activation = matches!(input, BrowserInput::Click { .. })
4326:             && field.is_some_and(|field| !field.editable());
4327:         let select = field.is_some_and(|field| field.row.get("select").is_some());
4328:         let edit_key = matches!(&input, BrowserInput::Key { keysym, .. }
4329:             if field.is_some_and(|field| field.edit_key(keysym)));
4330:         if activation
4331:             || select
4332:             || matches!(input, BrowserInput::Key { .. }) && !edit_key
4333:             || matches!(step.expect, Some(Expect::Document {}))
4334:         {
4335:             return self.browser_transition(step, input);
4336:         }
4337:         let b = &mut *self.b;
4338:         let frame = current(b)?.frame_id.clone();
4339:         b.browser_publication(&frame)?;
4340:         b.owned
4341:             .as_mut()
4342:             .ok_or_else(|| Fault::refuse("owned_browser_required"))?
4343:             .sample_source_access();
4344:         let epoch = (b.geometry, b.control);
4345:         let next = b
4346:             .control
4347:             .checked_add(1)
4348:             .ok_or_else(|| Fault::refuse("invalid_epoch"))?;
4349:         let browser = b
4350:             .owned_browser
4351:             .as_mut()
4352:             .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
4353:         let at = browser
4354:             .publication
4355:             .take()
4356:             .filter(|at| at.frame == frame)
4357:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
4358:         let field = at.field(id)?;
4359:         require(
4360:             browser_actions(browser.click, browser.type_text, browser.key, field)
4361:                 .contains(&input.kind()),
4362:             "unsupported_capability",
4363:         )?;
4364:         let click = matches!(input, BrowserInput::Click { .. });
4365:         require(
4366:             !click || !at.popups.iter().any(|&p| x11::covers(p, field.center())),
4367:             "stale_browser_target",
4368:         )?;
4369:         let issued = RunField {
4370:             document: &at.document,
4371:             field,
4372:             frame_id: &frame,
4373:             sequence: b.sequence,
4374:         };
4375:         self.window.check()?;
4376:         b.grant.take();
4377:         self.trace.input_ns = Some(mono_ns());
4378:         let mut attempted = false;
4379:         let result = browser.port.run_edit(
4380:             (&browser.profile, &b.x, &b.w),
4381:             issued,
4382:             &input,
4383:             self.window,
4384:             &mut attempted,
4385:         );
4386:         self.r.motion = browser_motion(click, attempted, &result);
4387:         let effect = match result {
4388:             Err(_) if attempted => {
4389:                 b.uncertain = true;
4390:                 b.revoke();
4391:                 self.r.dispatch_count = None;
4392:                 return Err(Fault::refuse("delivery_uncertain"));
4393:             }
4394:             other => other?,
4395:         };
4396:         require(attempted, "unjoined_effect")?;
4397:         self.trace.acknowledged(self.r);
4398:         b.refresh()?;
4399:         require((b.geometry, b.control) == epoch, "stale_frame")?;
4400:         b.control = next;
4401:         if effect["kind"] == "unproved" {
4402:             return Err(Fault::refuse(
4403:                 effect["reason"].as_str().unwrap_or("unjoined_effect"),
4404:             ));
4405:         }
4406:         let expected = if click {
4407:             "focused_control"
4408:         } else if edit_key {
4409:             "field_key"
4410:         } else {
4411:             "field_value"
4412:         };
4413:         require(
4414:             effect["kind"] == expected && effect["visible_sha256"].is_string(),
4415:             "unjoined_effect",
4416:         )?;
4417:         let proved_ns = mono_ns();
4418:         #[cfg(test)]
4419:         if let Some(interpose) = AFTER_BROWSER_EDIT_PROOF.take() {
4420:             interpose();
4421:         }
4422:         Ok((effect, Feedback::JoinedSince(proved_ns)))
4423:     }
4424: 
4425:     fn send_program(
4426:         &mut self,
4427:         step: &Step,
4428:         gesture: &Gesture,
4429:         target: ProgramTarget<'_>,
4430:         area: Rect,
4431:     ) -> Result<Vec<u8>> {
4432:         let b = &mut *self.b;
4433:         let frame = current(b)?.frame_id.clone();
4434:         let baseline = capture(b, area)?;
4435:         let press = ProgramPress {
4436:             window: self.window,
4437:             area,
4438:             pixels: &baseline,
4439:             condition: step.precondition.as_ref(),
4440:         };
4441:         self.trace.input_ns = Some(mono_ns());
4442:         let result = timed("dispatch_input", || {
4443:             b.dispatch_checked(&frame, gesture, None, Some(target), None, Some(press))
4444:         });
4445:         if b.uncertain {
4446:             self.r.dispatch_count = None;
4447:         }
4448:         self.r.motion = matches!(gesture, Gesture::Click(..)) && (result.is_ok() || b.uncertain);
4449:         let (ack, _) = result?;
4450:         if ack["frame_id"] != frame
4451:             || ack["native"] != "checked_xtest"
4452:             || ack["control_epoch"].as_u64() != self.r.epoch[0].checked_add(1)
4453:         {
4454:             b.uncertain = true;
4455:             self.r.dispatch_count = None;
4456:             return Err(Fault::refuse("delivery_uncertain"));
4457:         }
4458:         self.trace.acknowledged(self.r);
4459:         // The checked write has acknowledged, but the delivery window may have closed.
4460:         if self.window.check().is_err() {
4461:             b.uncertain = true;
4462:             return Err(Fault::refuse("delivery_uncertain"));
4463:         }
4464:         Ok(baseline)
4465:     }
4466: 
4467:     fn program(&mut self, step: &Step, id: &str, owner: &Owner) -> Result<(Value, Feedback)> {
4468:         let frame = &current(self.b)?.frame_id;
4469:         let edit = self
4470:             .b
4471:             .program_edit
4472:             .as_ref()
4473:             .ok_or_else(|| Fault::refuse("ax_target_missing"))?;
4474:         let (area, baseline, proof, witnessed) = if let Some(control) =
4475:             edit.click(frame, &self.b.w, id).cloned()
4476:         {
4477:             let target = ax::Target::from(&control);
4478:             let area = program_area(target.bounds)?;
4479:             let mut independent = reader(self.b)?;
4480:             let scope = ax_scope(self.b)?;
4481:             let issued = independent.read(&scope, Some(&target), self.window.deadline())?;
4482:             issued.admit(&target)?;
4483:             let gesture = match &step.action {
4484:                 Command::Click {} => {
4485:                     let (x, y) = control.point()?;
4486:                     Gesture::Click(x, y)
4487:                 }
4488:                 Command::Key { keysym } => {
4489:                     let keys = key(keysym)?;
4490:                     require(
4491:                         issued.focus.as_slice() == [target.object.as_str()] && keys == [0xff0d],
4492:                         "ax_focus_changed",
4493:                     )?;
4494:                     Gesture::Chord(keys)
4495:                 }
4496:                 _ => return Err(Fault::refuse("unsupported_action")),
4497:             };
4498:             let mut watch = independent.watch(owner, scope, target.clone(), issued)?;
4499:             let mut observed = ControlProbe(&mut watch);
4500:             let (before, base) = self.window.observe(&mut observed)?;
4501:             require(before.effect.is_none(), "unjoined_effect")?;
4502:             let baseline =
4503:                 self.send_program(step, &gesture, ProgramTarget::Click(&control), area)?;
4504:             observed.0.round_trip(Instant::now(), self.window)?;
4505:             let (proof, post) = self.window.observe(&mut observed)?;
4506:             require(
4507:                 base.generation == post.generation && post.sequence >= base.sequence,
4508:                 "event_order",
4509:             )?;
4510:             let signalled = post.sequence > base.sequence || proof.wake == ax::Wake::Event;
4511:             let effect = proof
4512:                 .effect
4513:                 .ok_or_else(|| Fault::refuse("ax_effect_unavailable"))?;
4514:             (
4515:                 area,
4516:                 baseline,
4517:                 json!({"kind":"control_state","effect":effect,"signalled":signalled}),
4518:                 Witnessed::Control {
4519:                     target,
4520:                     walk: Box::new(proof.walk),
4521:                     signalled,
4522:                 },
4523:             )
4524:         } else {
4525:             let before = edit
4526:                 .published(frame)
4527:                 .and_then(|r| r.as_ref().ok())
4528:                 .filter(|_| id == Editable::element_id(frame))
4529:                 .ok_or_else(|| Fault::refuse("ax_target_missing"))?
4530:                 .clone();
4531:             let view = before.view("");
4532:             let area = program_area(serde_json::from_value(view["bounds"].clone())?)?;
4533:             let target = ProgramTarget::Editable(&before);
4534:             let gesture = match &step.action {
4535:                 Command::Type { text }
4536:                     if before.insertable() && crate::action::valid_text(text, false) =>
4537:                 {
4538:                     Gesture::VisualText(text.clone())
4539:                 }
4540:                 Command::Key { keysym } => {
4541:                     let keys = key(keysym)?;
4542:                     require(
4543:                         RasterEditable::has_key_readback(target, &keys),
4544:                         "ax_effect_unavailable",
4545:                     )?;
4546:                     Gesture::Chord(keys)
4547:                 }
4548:                 _ => return Err(Fault::refuse("unsupported_action")),
4549:             };
4550:             let baseline = self.send_program(step, &gesture, target, area)?;
4551:             let after = loop {
4552:                 self.window.check()?;
4553:                 let after = editable(self.b, self.window)?;
4554:                 require(before.object() == after.object(), "ax_editable_changed")?;
4555:                 let changed = match &gesture {
4556:                     Gesture::VisualText(text) => before.proves_insert(&after, text),
4557:                     Gesture::Chord(keys) => serde_json::from_value::<RasterEditable>(view.clone())?
4558:                         .proves_key(&serde_json::from_value(after.view(""))?, keys),
4559:                     _ => false,
4560:                 };
4561:                 if changed {
4562:                     break after;
4563:                 }
4564:                 require(retry_poll(self.window.deadline()), "ax_value_unavailable")?;
4565:             };
4566:             let proof = json!({"kind":"editable","value_sha256":frame::digest(&serde_json::to_vec(&after.view(""))?)});
4567:             (area, baseline, proof, Witnessed::Editor(Box::new(after)))
4568:         };
4569:         let local = Visible::verify(self.b, area, &baseline, &baseline, witnessed, self.window)?;
4570:         Ok((proof, Feedback::Stable(local)))
4571:     }
4572: }
4573: 
4574: fn key(keysym: &str) -> Result<Vec<u32>> {
4575:     serde_json::from_value::<Action>(json!({"kind":"key","keysym":keysym,"text":null,
4576:         "x":null,"y":null,"ms":null,"element_id":null,"mark_id":null}))?
4577:     .chord()
4578: }
4579: 
4580: /// Navigation and keys retain the existing owned-browser dispatch, including
4581: /// its hover checks and both button replies. The run imposes an additional
4582: /// absolute deadline and takes a fresh local baseline after that hover.
4583: pub(super) struct BrowserPress<'a, 'w> {
4584:     window: &'a mut StepWindow<'w>,
4585:     kind: Input,
4586:     area: Rect,
4587:     pressed: &'a mut Vec<u8>,
4588:     moved: &'a mut bool,
4589:     condition: Option<&'a Predicate>,
4590: }
4591: 
4592: impl BrowserPress<'_, '_> {
4593:     pub(super) fn check(&mut self) -> Result<()> {
4594:         self.window.prepare_input(self.kind)?;
4595:         Ok(())
4596:     }
4597: 
4598:     pub(super) fn moved(&mut self) {
4599:         *self.moved = true;
4600:     }
4601: 
4602:     pub(super) fn before_send(&mut self, x: &X, w: &Witness) -> Result<()> {
4603:         self.check()?;
4604:         *self.pressed = x11::grabbed(x, || {
4605:             require(
4606:                 x11::browser_surface(x, w)?.is_empty(),
4607:                 "stale_browser_target",
4608:             )?;
4609:             x11::focus(x, w.xid)?;
4610:             if let Some(Predicate::Region {
4611:                 r#box: area,
4612:                 sha256,
4613:             }) = self.condition
4614:             {
4615:                 require(
4616:                     frame::digest(&x11::captured_region(x, w, rect(*area)?)?) == *sha256,
4617:                     "precondition_failed",
4618:                 )?;
4619:             }
4620:             x11::captured_region(x, w, rect(self.area)?)
4621:         })?;
4622:         self.check()
4623:     }
4624: }
4625: 
4626: struct Navigation {
4627:     session: String,
4628:     host: String,
4629:     before: Witness,
4630:     geometry: u64,
4631:     effect: Value,
4632:     area: Rect,
4633:     cold: Vec<u8>,
4634:     pressed: Vec<u8>,
4635:     readback: BrowserRasterReadback,
4636: }
4637: 
4638: impl Navigation {
4639:     fn recapture(
4640:         self,
4641:         b: &mut Binding,
4642:         window: &StepWindow<'_>,
4643:         held: &mut Option<String>,
4644:     ) -> Result<(Value, Visible)> {
4645:         window.check()?;
4646:         b.holder.ai()?;
4647:         let expected = &self.effect["after_document_id"];
4648:         require(
4649:             b.grant.is_none() && !b.uncertain && b.w == self.before && b.geometry == self.geometry,
4650:             "rotated_document",
4651:         )?;
4652:         // The native ACK can precede the compositor's first new page.
4653:         // Start V1 only after grounding has actually seen the destination,
4654:         // and bracket the proof with a second full, independent publication.
4655:         let browser = b
4656:             .owned_browser
4657:             .as_mut()
4658:             .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
4659:         let at = browser
4660:             .publication
4661:             .as_ref()
4662:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
4663:         require(
4664:             at.document_id == *expected
4665:                 && at.dialog.is_none()
4666:                 && at.popups.is_empty()
4667:                 && at.document.handoff_eligible(),
4668:             "rotated_document",
4669:         )?;
4670:         owned_cdp_deadline(&mut browser.port)?;
4671:         browser
4672:             .port
4673:             .check_owned_document(&browser.profile, &b.x, &b.w, &at.document)?;
4674:         let local = Visible::verify(
4675:             b,
4676:             self.area,
4677:             &self.cold,
4678:             &self.pressed,
4679:             Witnessed::Browser(Box::new(self.readback)),
4680:             window,
4681:         )?;
4682:         let previous = b.sequence;
4683:         let (meta, rgb) = b.capture(&self.session, &self.host).inspect_err(|_| {
4684:             b.grant.take();
4685:         })?;
4686:         let id = meta["frame_id"]
4687:             .as_str()
4688:             .ok_or_else(|| Fault::refuse("invalid_frame"))?;
4689:         *held = Some(id.to_owned());
4690:         let f = current(b)?;
4691:         require(
4692:             f.session == self.session
4693:                 && f.host == self.host
4694:                 && f.frame_id == id
4695:                 && f.sequence > previous
4696:                 && b.w == self.before
4697:                 && b.geometry == self.geometry
4698:                 && f.sha256 == frame::digest(&rgb),
4699:             "unjoined_effect",
4700:         )?;
4701:         let at = b
4702:             .owned_browser
4703:             .as_ref()
4704:             .and_then(|v| v.publication.as_ref())
4705:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
4706:         require(
4707:             at.frame == id
4708:                 && at.document_id == *expected
4709:                 && at.dialog.is_none()
4710:                 && at.popups.is_empty()
4711:                 && at.document.handoff_eligible(),
4712:             "rotated_document",
4713:         )?;
4714:         window.check()?;
4715:         Ok((self.effect, local))
4716:     }
4717: }
4718: 
4719: impl Delivery<'_, '_> {
```
