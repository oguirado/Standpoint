# src/x11.rs, lines 4053 to 4894, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/x11.rs

```text
4053:     fn observer(&mut self) -> Result<X> {
4054:         let observer = {
4055:             let _restore = XDeadline(END.get());
4056:             (self.connect)()?
4057:         };
4058:         require(
4059:             socket_peercred(self.x.stream().0.as_fd())
4060:                 .map_err(Fault::runtime)?
4061:                 .pid
4062:                 == socket_peercred(observer.stream().0.as_fd())
4063:                     .map_err(Fault::runtime)?
4064:                     .pid
4065:                 && observer.setup().roots[0].root == root(self.x),
4066:             "display_peer_mismatch",
4067:         )?;
4068:         Ok(observer)
4069:     }
4070: 
4071:     fn ping(&mut self, window: &StepWindow<'_>) -> Result<()> {
4072:         let deadline = END.get().unwrap_or(window.deadline());
4073:         // Reserve room to disable and free the observer context on silence.
4074:         let wait_until = deadline
4075:             .checked_sub(Duration::from_millis(10))
4076:             .ok_or_else(|| Fault::refuse("deadline"))?;
4077:         window.check()?;
4078:         require(Instant::now() < wait_until, "deadline")?;
4079:         let work_deadline = XDeadline::cap(wait_until);
4080:         let x = self.x;
4081:         let w = self.witness;
4082:         let root = root(x);
4083:         live_identity(x, w)?;
4084:         let protocols = x.intern_atom(true, b"WM_PROTOCOLS")?.reply()?.atom;
4085:         let ping = x.intern_atom(true, b"_NET_WM_PING")?.reply()?.atom;
4086:         require(protocols != 0 && ping != 0, "ping_unavailable")?;
4087:         let advertised = x
4088:             .get_property(false, w.xid, protocols, AtomEnum::ATOM, 0, 256)?
4089:             .reply()?;
4090:         require(
4091:             advertised.bytes_after == 0
4092:                 && advertised
4093:                     .value32()
4094:                     .is_some_and(|mut atoms| atoms.any(|atom| atom == ping)),
4095:             "ping_unavailable",
4096:         )?;
4097:         let clients = res::query_clients(x)?.reply()?.clients;
4098:         let mut owners = clients
4099:             .iter()
4100:             .filter(|row| w.xid & !row.resource_mask == row.resource_base);
4101:         let owner = owners
4102:             .next()
4103:             .ok_or_else(|| Fault::refuse("target_mismatch"))?
4104:             .resource_base;
4105:         require(owners.next().is_none(), "target_mismatch")?;
4106: 
4107:         window.check()?;
4108:         require(Instant::now() < wait_until, "deadline")?;
4109:         let observer = self.observer()?;
4110:         // The timestamp caps its own create and sample. Its marker is removed
4111:         // under the caller's deadline, which still holds the cleanup reserve.
4112:         drop(work_deadline);
4113:         let stamp = ping_timestamp(&observer, self.last_stamp, wait_until, window);
4114:         // Recheck the step and the time, then reapply the work cap.
4115:         let resumed = stamp.and_then(|stamp| {
4116:             window.check()?;
4117:             require(Instant::now() < wait_until, "deadline")?;
4118:             Ok(stamp)
4119:         });
4120:         let work_deadline = XDeadline::cap(wait_until);
4121:         let stamp = resumed?;
4122:         self.last_stamp = Some(stamp);
4123: 
4124:         observer
4125:             .change_window_attributes(
4126:                 root,
4127:                 &ChangeWindowAttributesAux::new().event_mask(EventMask::SUBSTRUCTURE_NOTIFY),
4128:             )?
4129:             .check()?;
4130:         observer
4131:             .change_window_attributes(
4132:                 w.xid,
4133:                 &ChangeWindowAttributesAux::new().event_mask(EventMask::STRUCTURE_NOTIFY),
4134:             )?
4135:             .check()?;
4136:         let host = x.setup().resource_id_base;
4137:         require(host != owner, "target_mismatch")?;
4138:         // The RECORD data stream and the ordinary event observer have separate
4139:         // connections. The latter remains available for the post-echo fence.
4140:         window.check()?;
4141:         require(Instant::now() < wait_until, "deadline")?;
4142:         let recorder = self.observer()?;
4143:         let record = match PingRecord::context(&recorder, host, owner) {
4144:             Err(primary) => {
4145:                 drop(work_deadline);
4146:                 return Err(primary);
4147:             }
4148:             Ok(mut record) => match record.create().and_then(|()| record.enable()) {
4149:                 Ok(()) => record,
4150:                 Err(primary) => {
4151:                     drop(work_deadline);
4152:                     record.abandon(x);
4153:                     return Err(primary);
4154:                 }
4155:             },
4156:         };
4157:         let words = [ping, stamp, w.xid, 0, 0];
4158:         let message = ClientMessageEvent::new(32, w.xid, protocols, words);
4159:         let echoed = (|| {
4160:             live_identity(x, w)?;
4161:             window.check()?;
4162:             require(Instant::now() < wait_until, "deadline")?;
4163:             x.send_event(false, w.xid, EventMask::NO_EVENT, message)?
4164:                 .check()?;
4165:             for _ in 0..MAX_PENDING_X_EVENTS {
4166:                 let Some((event, _)) = wait_x_event(&observer, wait_until, Some(window))? else {
4167:                     break;
4168:                 };
4169:                 ping_receiver_live(&event, w.xid)?;
4170:                 if matches!(event, Event::ClientMessage(e)
4171:                     if e.response_type == (CLIENT_MESSAGE_EVENT | 0x80) && e.window == root
4172:                         && e.type_ == protocols && e.format == 32 && e.data.as_data32() == words)
4173:                 {
4174:                     return Ok(());
4175:                 }
4176:             }
4177:             Err(Fault::refuse("ping_unproved"))
4178:         })();
4179:         drop(work_deadline);
4180:         let disabled = record.control(x, 6);
4181:         let proved = echoed
4182:             .and(disabled)
4183:             .and_then(|()| record.prove(message, root, window));
4184:         let freed = record.control(x, 7);
4185:         proved.and(freed)?;
4186:         live_identity(x, w)?;
4187:         observer.get_input_focus()?.reply()?;
4188:         for _ in 0..MAX_PENDING_X_EVENTS {
4189:             window.check()?;
4190:             let Some(event) = observer.poll_for_event()? else {
4191:                 return Ok(());
4192:             };
4193:             ping_receiver_live(&event, w.xid)?;
4194:         }
4195:         Err(Fault::refuse("ping_unproved"))
4196:     }
4197: }
4198: 
4199: fn ping_receiver_live(event: &Event, xid: u32) -> Result<()> {
4200:     let changed = match event {
4201:         Event::DestroyNotify(e) => e.window == xid,
4202:         Event::UnmapNotify(e) => e.window == xid,
4203:         Event::ReparentNotify(e) => e.window == xid,
4204:         Event::ConfigureNotify(e) => e.window == xid,
4205:         _ => false,
4206:     };
4207:     require(!changed, "stale_geometry")
4208: }
4209: 
4210: /// Whether an X request can still leave. A send that fails on the deadline
4211: /// consumes a sequence number the server never sees.
4212: fn cleanup_room() -> bool {
4213:     END.get().is_none_or(|end| Instant::now() < end)
4214: }
4215: 
4216: fn ping_timestamp(
4217:     x: &X,
4218:     previous: Option<u32>,
4219:     until: Instant,
4220:     window: &StepWindow<'_>,
4221: ) -> Result<u32> {
4222:     window.check()?;
4223:     require(Instant::now() < until, "ping_unproved")?;
4224:     let id = x.generate_id().map_err(Fault::runtime)?;
4225:     // Only the create and the sample are capped by `until`. The caller's
4226:     // deadline covers the marker's removal as well.
4227:     let sample = XDeadline::cap(until);
4228:     let created = x
4229:         .create_window(
4230:             0,
4231:             id,
4232:             root(x),
4233:             0,
4234:             0,
4235:             1,
4236:             1,
4237:             0,
4238:             WindowClass::INPUT_ONLY,
4239:             0,
4240:             &CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE),
4241:         )
4242:         .map_err(ReplyError::from)
4243:         .and_then(|created| created.check())
4244:         .map_err(Fault::from);
4245:     if let Err(primary) = created {
4246:         drop(sample);
4247:         // The request may have reached the server before its reply was lost.
4248:         // A void request waits for a flush; its error is not this one's.
4249:         if cleanup_room()
4250:             && let Ok(destroy) = x.destroy_window(id)
4251:         {
4252:             destroy.ignore_error();
4253:             let _ = x.flush();
4254:         }
4255:         return Err(primary);
4256:     }
4257:     let stamp = ping_stamp_loop(
4258:         previous,
4259:         until,
4260:         window,
4261:         Instant::now,
4262:         std::thread::sleep,
4263:         || {
4264:             let marker = x
4265:                 .change_property8(
4266:                     PropMode::REPLACE,
4267:                     id,
4268:                     AtomEnum::WM_NAME,
4269:                     AtomEnum::STRING,
4270:                     b"time",
4271:                 )
4272:                 .map_err(|error| ping_marker_error(error.into(), until, window))?;
4273:             let fence = marker.sequence_number();
4274:             marker
4275:                 .check()
4276:                 .map_err(|error| ping_marker_error(error, until, window))?;
4277:             let Some((Event::PropertyNotify(e), sequence)) = wait_x_event(x, until, Some(window))?
4278:             else {
4279:                 return Err(Fault::refuse("ping_unproved"));
4280:             };
4281:             require(
4282:                 sequence >= fence
4283:                     && e.response_type == PROPERTY_NOTIFY_EVENT
4284:                     && e.window == id
4285:                     && e.atom == u32::from(AtomEnum::WM_NAME),
4286:                 "ping_unproved",
4287:             )?;
4288:             Ok(e.time)
4289:         },
4290:     );
4291:     drop(sample);
4292:     let removed = remove_marker(x, id);
4293:     let stamp = stamp?;
4294:     removed?;
4295:     Ok(stamp)
4296: }
4297: 
4298: /// Remove the marker while the caller's deadline has room.
4299: fn remove_marker(x: &X, id: u32) -> Result<()> {
4300:     if !cleanup_room() {
4301:         return Err(Fault::refuse("deadline"));
4302:     }
4303:     x.destroy_window(id)?.check().map_err(Fault::from)
4304: }
4305: 
4306: fn ping_stamp_loop(
4307:     previous: Option<u32>,
4308:     until: Instant,
4309:     window: &StepWindow<'_>,
4310:     now: impl Fn() -> Instant,
4311:     mut sleep: impl FnMut(Duration),
4312:     mut read: impl FnMut() -> Result<u32>,
4313: ) -> Result<u32> {
4314:     loop {
4315:         window.check()?;
4316:         require(now() < until, "ping_unproved")?;
4317:         let stamp = read()?;
4318:         window.check()?;
4319:         let remaining = until
4320:             .checked_duration_since(now())
4321:             .filter(|left| !left.is_zero())
4322:             .ok_or_else(|| Fault::refuse("ping_unproved"))?;
4323:         if stamp != 0 && previous != Some(stamp) {
4324:             return Ok(stamp);
4325:         }
4326:         // X timestamps have millisecond resolution. Budget the next tick.
4327:         sleep(remaining.min(Duration::from_millis(1)));
4328:     }
4329: }
4330: 
4331: fn ping_marker_error(error: ReplyError, until: Instant, window: &StepWindow<'_>) -> Fault {
4332:     if let Err(fault) = window.check() {
4333:         return fault;
4334:     }
4335:     if Instant::now() >= until
4336:         && matches!(&error, ReplyError::ConnectionError(ConnectionError::IoError(io))
4337:             if io.kind() == io::ErrorKind::TimedOut)
4338:     {
4339:         return Fault::refuse("ping_unproved");
4340:     }
4341:     error.into()
4342: }
4343: 
4344: /// ClientMessage carries no sender. RECORD independently attributes the
4345: /// SendEvent requests to the authority client and the receiver's XRes client.
4346: struct PingRecord<'a> {
4347:     observer: &'a X,
4348:     host: u32,
4349:     owner: u32,
4350:     opcode: u8,
4351:     context: u32,
4352:     sequence: SequenceNumber,
4353:     /// The enable request left this client, so the server may have started it.
4354:     enabling: bool,
4355: }
4356: 
4357: impl<'a> PingRecord<'a> {
4358:     /// Identify the context. Nothing exists on the server before `create`.
4359:     fn context(observer: &'a X, host: u32, owner: u32) -> Result<Self> {
4360:         let opcode = record_opcode(observer)?;
4361:         let context = observer.generate_id().map_err(Fault::runtime)?;
4362:         #[cfg(test)]
4363:         tests::ping_context(context);
4364:         Ok(Self {
4365:             observer,
4366:             host,
4367:             owner,
4368:             opcode,
4369:             context,
4370:             sequence: 0,
4371:             enabling: false,
4372:         })
4373:     }
4374: 
4375:     fn create(&self) -> Result<()> {
4376:         let mut create = ext_words::<52>(
4377:             self.opcode,
4378:             1,
4379:             &[self.context, 0, 2, 1, self.host, self.owner],
4380:         );
4381:         create[28..30].fill(SEND_EVENT_REQUEST);
4382:         ext_void(self.observer, &create)?
4383:             .check()
4384:             .map_err(Fault::from)
4385:     }
4386: 
4387:     /// Enable recording, then require the server's RECORD_START reply.
4388:     fn enable(&mut self) -> Result<()> {
4389:         let enable = ext_words::<8>(self.opcode, 5, &[self.context]);
4390:         #[cfg(test)]
4391:         if tests::ping_enable_unsent() {
4392:             return Err(Fault::refuse("record_unavailable"));
4393:         }
4394:         let enabled = ext_reply(self.observer, &enable)?;
4395:         self.sequence = enabled.sequence_number();
4396:         self.enabling = true;
4397:         let start = enabled.raw_reply()?;
4398:         #[cfg(test)]
4399:         let start = tests::ping_start(start);
4400:         check_record_start(&start)
4401:     }
4402: 
4403:     /// Release a context whose startup failed. Cleanup is best effort under
4404:     /// the caller's deadline and never replaces the startup error.
4405:     fn abandon(&self, x: &X) {
4406:         if !cleanup_room() {
4407:             return;
4408:         }
4409:         if self.enabling {
4410:             let _ = self.control(x, 6);
4411:         }
4412:         let _ = self.control(x, 7);
4413:     }
4414: 
4415:     /// Release or free the context. A send on a spent deadline fails on the
4416:     /// stream and only spends a sequence number the server never sees, so
4417:     /// it is refused before it reaches the connection.
4418:     fn control(&self, x: &X, request: u8) -> Result<()> {
4419:         if !cleanup_room() {
4420:             return Err(Fault::refuse("deadline"));
4421:         }
4422:         ext_void(x, &ext_words::<8>(self.opcode, request, &[self.context]))?.check()?;
4423:         Ok(())
4424:     }
4425: 
4426:     fn prove(&self, message: ClientMessageEvent, root: u32, window: &StepWindow<'_>) -> Result<()> {
4427:         let mut sent = false;
4428:         let mut replied = false;
4429:         let mut bytes = 0;
4430:         for _ in 0..MAX_RECORD_REPLIES {
4431:             window.check()?;
4432:             let packet = self.observer.wait_for_reply_or_error(self.sequence)?;
4433:             bytes += packet.len();
4434:             require(
4435:                 bytes <= MAX_RECORD_BYTES && packet.len() >= 32,
4436:                 "ping_unproved",
4437:             )?;
4438:             let data = record_payload(&packet)?;
4439:             require(packet[8] == 0 && packet[9] == 0, "ping_unproved")?;
4440:             if packet[1] == RECORD_END {
4441:                 return require(data.is_empty() && sent && replied, "ping_unproved");
4442:             }
4443:             require(packet[1] == RECORD_FROM_CLIENT, "ping_unproved")?;
4444:             let client = wire_u32(&packet, 12);
4445:             let (requests, remainder) = data.as_chunks::<44>();
4446:             require(remainder.is_empty(), "ping_unproved")?;
4447:             for request in requests {
4448:                 require(
4449:                     request[0] == SEND_EVENT_REQUEST && wire_u16(request, 2) == 11,
4450:                     "ping_unproved",
4451:                 )?;
4452:                 if request[12] & 0x7f != CLIENT_MESSAGE_EVENT
4453:                     || request[13] != 32
4454:                     || wire_u32(request, 20) != message.type_
4455:                     || !(0..5).all(|index| {
4456:                         wire_u32(request, 24 + 4 * index) == message.data.as_data32()[index]
4457:                     })
4458:                 {
4459:                     continue;
4460:                 }
4461:                 let destination = wire_u32(request, 4);
4462:                 let mask = wire_u32(request, 8);
4463:                 let event_window = wire_u32(request, 16);
4464:                 if client == self.host
4465:                     && destination == message.window
4466:                     && event_window == destination
4467:                     && mask == 0
4468:                 {
4469:                     sent = true;
4470:                 }
4471:                 let substructure =
4472:                     u32::from(EventMask::SUBSTRUCTURE_NOTIFY | EventMask::SUBSTRUCTURE_REDIRECT);
4473:                 if sent
4474:                     && client == self.owner
4475:                     && destination == root
4476:                     && event_window == root
4477:                     && mask & substructure != 0
4478:                 {
4479:                     replied = true;
4480:                 }
4481:             }
4482:         }
4483:         Err(Fault::refuse("ping_unproved"))
4484:     }
4485: }
4486: 
4487: pub(crate) struct InputRecord {
4488:     observer: X,
4489:     opcode: u8,
4490:     xi: u8,
4491:     delivery_headers_only: bool,
4492:     context: u32,
4493:     sequence: SequenceNumber,
4494:     // Lab only: a bracket that must also prove that no motion was
4495:     // requested, delivered or reported raw.
4496:     #[cfg(test)]
4497:     motionless: bool,
4498: }
4499: 
4500: impl InputRecord {
4501:     pub(crate) fn start(connect: impl FnOnce() -> Result<X>) -> Result<Self> {
4502:         Self::open(connect, false)
4503:     }
4504: 
4505:     /// `motionless` adds raw motion to the observer's selection.
4506:     fn open(connect: impl FnOnce() -> Result<X>, motionless: bool) -> Result<Self> {
4507:         let _deadline = XDeadline::limit();
4508:         let observer = connect()?;
4509:         let setup = observer.setup();
4510:         let delivery_headers_only = setup.vendor == b"The X.Org Foundation"
4511:             && setup.release_number == XVFB_HEADER_ONLY_RELEASE;
4512:         let opcode = record_opcode(&observer)?;
4513:         let xi = observer
4514:             .extension_information(xinput::X11_EXTENSION_NAME)?
4515:             .ok_or_else(|| Fault::refuse("record_unavailable"))?
4516:             .major_opcode;
4517:         let xi_version = xinput::xi_query_version(&observer, 2, 1)?.reply()?;
4518:         require(
4519:             (xi_version.major_version, xi_version.minor_version) >= (2, 1),
4520:             "record_unavailable",
4521:         )?;
4522:         use xinput::XIEventMask;
4523:         let mut raw = XIEventMask::RAW_KEY_PRESS
4524:             | XIEventMask::RAW_KEY_RELEASE
4525:             | XIEventMask::RAW_BUTTON_PRESS
4526:             | XIEventMask::RAW_BUTTON_RELEASE;
4527:         if motionless {
4528:             raw |= XIEventMask::RAW_MOTION;
4529:         }
4530:         xinput::xi_select_events(
4531:             &observer,
4532:             root(&observer),
4533:             &[xinput::EventMask {
4534:                 deviceid: xinput::Device::ALL_MASTER.into(),
4535:                 mask: vec![raw],
4536:             }],
4537:         )?
4538:         .check()?;
4539:         let context = observer.generate_id().map_err(Fault::runtime)?;
4540:         let mut create = ext_words::<48>(opcode, 1, &[context, 0, 1, 1, 3]); // AllClients
4541:         create[8] = RECORD_SEQUENCE;
4542:         create[24..26].fill(NO_OPERATION_REQUEST);
4543:         create[40..42].copy_from_slice(&[KEY_PRESS_EVENT, GE_GENERIC_EVENT]);
4544:         ext_void(&observer, &create)?.check()?;
4545:         let enabled = ext_reply(&observer, &ext_words::<8>(opcode, 5, &[context]))?;
4546:         let sequence = enabled.sequence_number();
4547:         check_record_start(&enabled.raw_reply()?)?;
4548:         Ok(Self {
4549:             observer,
4550:             opcode,
4551:             xi,
4552:             delivery_headers_only,
4553:             context,
4554:             sequence,
4555:             #[cfg(test)]
4556:             motionless,
4557:         })
4558:     }
4559: 
4560:     pub(crate) fn begin(
4561:         self,
4562:         x: &X,
4563:         target: &Witness,
4564:         hit: Option<&Hit>,
4565:         strokes: &[Stroke],
4566:         owned: impl Fn(u32) -> bool,
4567:     ) -> Result<RecordedInput> {
4568:         let event_count = if hit.is_some() {
4569:             2
4570:         } else {
4571:             strokes.iter().map(Stroke::event_count).sum()
4572:         };
4573:         require(
4574:             (1..=MAX_RECORDED_INPUT_EVENTS).contains(&event_count),
4575:             "invalid_input_record",
4576:         )?;
4577:         let root = root(x);
4578:         let pointer = x.query_pointer(root)?.reply()?;
4579:         require(
4580:             pointer.same_screen
4581:                 && u16::from(pointer.mask) & 0x1f00 == 0
4582:                 && x.query_keymap()?.reply()?.keys == [0; 32],
4583:             "input_state_changed",
4584:         )?;
4585:         let windows = if let Some(hit) = hit {
4586:             hit.windows.clone()
4587:         } else {
4588:             let px = i32::from(pointer.root_x) - i32::from(target.x);
4589:             let py = i32::from(pointer.root_y) - i32::from(target.y);
4590:             if (0..i32::from(target.width)).contains(&px)
4591:                 && (0..i32::from(target.height)).contains(&py)
4592:             {
4593:                 program_hit(x, target, px as u16, py as u16, owned)?.windows
4594:             } else {
4595:                 vec![target.xid]
4596:             }
4597:         };
4598:         let clients = res::query_clients(x)?.reply()?.clients;
4599:         let mut receivers = Vec::new();
4600:         for id in windows {
4601:             let mut matching = clients
4602:                 .iter()
4603:                 .filter(|client| id & !client.resource_mask == client.resource_base);
4604:             let client = matching
4605:                 .next()
4606:                 .ok_or_else(|| Fault::refuse("invalid_input_record"))?;
4607:             require(matching.next().is_none(), "invalid_input_record")?;
4608:             receivers.push((id, client.resource_base));
4609:         }
4610: 
4611:         let device = xtest_device(x, hit.is_some())?;
4612:         let expected = if hit.is_some() {
4613:             vec![(BUTTON_PRESS_EVENT, 1), (BUTTON_RELEASE_EVENT, 1)]
4614:         } else {
4615:             strokes
4616:                 .iter()
4617:                 .flat_map(|s| {
4618:                     s.codes
4619:                         .iter()
4620:                         .map(|&code| (KEY_PRESS_EVENT, code))
4621:                         .chain(s.codes.iter().rev().map(|&code| (KEY_RELEASE_EVENT, code)))
4622:                 })
4623:                 .collect()
4624:         };
4625:         let begin = record_marker(x)?;
4626:         Ok(RecordedInput {
4627:             record: self,
4628:             host: x.setup().resource_id_base,
4629:             begin,
4630:             end: None,
4631:             root,
4632:             point: hit.map(|hit| hit.point),
4633:             receivers,
4634:             device,
4635:             expected,
4636:         })
4637:     }
4638: }
4639: 
4640: impl Drop for InputRecord {
4641:     fn drop(&mut self) {
4642:         // The data connection owns the context, including on partial or failed capture.
4643:         disconnect(&self.observer);
4644:     }
4645: }
4646: 
4647: fn xtest_device(x: &X, mouse: bool) -> Result<(u16, u16)> {
4648:     use xinput::DeviceType;
4649:     let devices = xinput::xi_query_device(x, xinput::Device::ALL)?
4650:         .reply()?
4651:         .infos;
4652:     let (master_type, slave_type, master_name, slave_name, xvfb_name) = if mouse {
4653:         (
4654:             DeviceType::MASTER_POINTER,
4655:             DeviceType::SLAVE_POINTER,
4656:             &b"Virtual core pointer"[..],
4657:             &b"Virtual core XTEST pointer"[..],
4658:             &b"Xvfb mouse"[..],
4659:         )
4660:     } else {
4661:         (
4662:             DeviceType::MASTER_KEYBOARD,
4663:             DeviceType::SLAVE_KEYBOARD,
4664:             &b"Virtual core keyboard"[..],
4665:             &b"Virtual core XTEST keyboard"[..],
4666:             &b"Xvfb keyboard"[..],
4667:         )
4668:     };
4669:     let mut masters = devices
4670:         .iter()
4671:         .filter(|d| d.enabled && d.type_ == master_type);
4672:     let master = masters
4673:         .next()
4674:         .ok_or_else(|| Fault::refuse("invalid_input_device"))?;
4675:     require(
4676:         masters.next().is_none() && master.name == master_name,
4677:         "invalid_input_device",
4678:     )?;
4679:     let mut slaves = devices
4680:         .iter()
4681:         .filter(|d| d.enabled && d.type_ == slave_type && d.name != xvfb_name);
4682:     let slave = slaves
4683:         .next()
4684:         .ok_or_else(|| Fault::refuse("invalid_input_device"))?;
4685:     require(
4686:         slaves.next().is_none() && slave.name == slave_name && slave.attachment == master.deviceid,
4687:         "invalid_input_device",
4688:     )?;
4689:     Ok((master.deviceid, slave.deviceid))
4690: }
4691: 
4692: fn record_marker(x: &X) -> Result<u32> {
4693:     let request = x.no_operation()?;
4694:     let sequence = request.sequence_number() as u32;
4695:     request.check()?;
4696:     Ok(sequence)
4697: }
4698: 
4699: pub(crate) struct RecordedInput {
4700:     record: InputRecord,
4701:     host: u32,
4702:     begin: u32,
4703:     end: Option<u32>,
4704:     root: u32,
4705:     point: Option<(i16, i16)>,
4706:     receivers: Vec<(u32, u32)>,
4707:     device: (u16, u16),
4708:     expected: Vec<(u8, u8)>,
4709: }
4710: 
4711: impl RecordedInput {
4712:     pub(crate) fn end(mut self, x: &X) -> Result<Self> {
4713:         if let Some(point) = self.point {
4714:             let pointer = x.query_pointer(self.root)?.reply()?;
4715:             require(
4716:                 pointer.same_screen && (pointer.root_x, pointer.root_y) == point,
4717:                 "invalid_input_record",
4718:             )?;
4719:         }
4720:         self.end = Some(record_marker(x)?);
4721:         ext_void(
4722:             x,
4723:             &ext_words::<8>(self.record.opcode, 6, &[self.record.context]),
4724:         )?
4725:         .check()?;
4726:         Ok(self)
4727:     }
4728: 
4729:     pub(crate) fn prove(self) -> Result<()> {
4730:         let _deadline = XDeadline::limit();
4731:         let end = self
4732:             .end
4733:             .ok_or_else(|| Fault::refuse("invalid_input_record"))?;
4734:         let mut started = false;
4735:         let mut ended = false;
4736:         let mut bytes = 0;
4737:         let mut delivered = Vec::new();
4738:         for _ in 0..MAX_RECORD_REPLIES {
4739:             let packet = self
4740:                 .record
4741:                 .observer
4742:                 .wait_for_reply_or_error(self.record.sequence)?;
4743:             bytes += packet.len();
4744:             require(bytes <= MAX_RECORD_BYTES, "invalid_input_record")?;
4745:             let data = record_payload(&packet)?;
4746:             let client = wire_u32(&packet, 12);
4747:             match packet[1] {
4748:                 RECORD_FROM_CLIENT if client == self.host => {
4749:                     let (markers, remainder) = data.as_chunks::<8>();
4750:                     require(
4751:                         packet[8] == RECORD_SEQUENCE && packet[9] == 0 && remainder.is_empty(),
4752:                         "invalid_input_record",
4753:                     )?;
4754:                     for marker in markers {
4755:                         require(
4756:                             marker[4] == NO_OPERATION_REQUEST && wire_u16(marker, 6) == 1,
4757:                             "invalid_input_record",
4758:                         )?;
4759:                         let sequence = wire_u32(marker, 0);
4760:                         if sequence == self.begin {
4761:                             require(!started, "invalid_input_record")?;
4762:                             started = true;
4763:                         } else if sequence == end {
4764:                             require(
4765:                                 started && !ended && delivered.len() == self.expected.len(),
4766:                                 "invalid_input_record",
4767:                             )?;
4768:                             ended = true;
4769:                         } else {
4770:                             require(!started || ended, "invalid_input_record")?;
4771:                         }
4772:                     }
4773:                 }
4774:                 RECORD_FROM_SERVER if started && !ended => {
4775:                     require(
4776:                         packet[8] == RECORD_SEQUENCE && packet[9] == 0 && client != 0,
4777:                         "invalid_input_record",
4778:                     )?;
4779:                     self.prove_events(data, client, &mut delivered)?;
4780:                 }
4781:                 RECORD_FROM_SERVER | RECORD_FROM_CLIENT if !started || ended => (),
4782:                 RECORD_END => {
4783:                     require(
4784:                         started && ended && data.is_empty() && packet[9] == 0,
4785:                         "invalid_input_record",
4786:                     )?;
4787:                     return self.prove_raw(&delivered);
4788:                 }
4789:                 _ => return Err(Fault::refuse("invalid_input_record")),
4790:             }
4791:         }
4792:         Err(Fault::refuse("invalid_input_record"))
4793:     }
4794: 
4795:     fn prove_events(&self, mut data: &[u8], client: u32, delivered: &mut Vec<u32>) -> Result<()> {
4796:         while !data.is_empty() {
4797:             require(
4798:                 data.len() >= 32 && data[0] & 0x80 == 0,
4799:                 "invalid_input_record",
4800:             )?;
4801:             let (kind, code, root, window, time) = if data[0] == GE_GENERIC_EVENT {
4802:                 let wire_len = 32 + 4 * wire_u32(data, 4) as usize;
4803:                 // Xorg RECORD projects each delivered event to its fixed header.
4804:                 // The independent, complete XI2 Raw event proves the device source.
4805:                 let len = if self.record.delivery_headers_only {
4806:                     32
4807:                 } else {
4808:                     wire_len
4809:                 };
4810:                 let packet = data
4811:                     .get(..len)
4812:                     .ok_or_else(|| Fault::refuse("invalid_input_record"))?;
4813:                 data = &data[len..];
4814:                 require(packet[1] == self.record.xi, "invalid_input_record")?;
4815:                 let kind = wire_u16(packet, 8);
4816:                 if matches!(kind, 1 | 6..=8 | 13..=17) {
4817:                     // DeviceChanged, motion/crossing and raw reports do not route a press or release.
4818:                     continue;
4819:                 }
4820:                 require(
4821:                     matches!(kind, 2..=5)
4822:                         && (80..=MAX_RECORD_BYTES).contains(&wire_len)
4823:                         && self.virtual_device(wire_u16(packet, 10)),
4824:                     "invalid_input_record",
4825:                 )?;
4826:                 if len != 32 {
4827:                     let buttons = 4 * usize::from(wire_u16(packet, 48));
4828:                     let valuators = 4 * usize::from(wire_u16(packet, 50));
4829:                     let masks = packet
4830:                         .get(80 + buttons..80 + buttons + valuators)
4831:                         .ok_or_else(|| Fault::refuse("invalid_input_record"))?;
4832:                     let values: usize = masks.iter().map(|byte| byte.count_ones() as usize).sum();
4833:                     require(
4834:                         len == 80 + buttons + valuators + 8 * values
4835:                             && wire_u16(packet, 52) == self.device.1
4836:                             && wire_u32(packet, 56) == 0
4837:                             && self.point.is_none_or(|(x, y)| {
4838:                                 (wire_u32(packet, 32) as i32, wire_u32(packet, 36) as i32)
4839:                                     == (i32::from(x) << 16, i32::from(y) << 16)
4840:                             }),
4841:                         "invalid_input_record",
4842:                     )?;
4843:                 }
4844:                 (
4845:                     kind as u8,
4846:                     wire_u32(packet, 16),
4847:                     wire_u32(packet, 20),
4848:                     wire_u32(packet, 24),
4849:                     wire_u32(packet, 12),
4850:                 )
4851:             } else {
4852:                 let (packet, remaining) = data.split_at(32);
4853:                 data = remaining;
4854:                 if !matches!(packet[0], KEY_PRESS_EVENT..=BUTTON_RELEASE_EVENT) {
4855:                     require(
4856:                         (MOTION_NOTIFY_EVENT..GE_GENERIC_EVENT).contains(&packet[0]),
4857:                         "invalid_input_record",
4858:                     )?;
4859:                     continue;
4860:                 }
4861:                 require(
4862:                     packet[30] == 1
4863:                         && self.point.is_none_or(|point| {
4864:                             (wire_u16(packet, 20) as i16, wire_u16(packet, 22) as i16) == point
4865:                         }),
4866:                     "invalid_input_record",
4867:                 )?;
4868:                 (
4869:                     packet[0],
4870:                     u32::from(packet[1]),
4871:                     wire_u32(packet, 8),
4872:                     wire_u32(packet, 12),
4873:                     wire_u32(packet, 4),
4874:                 )
4875:             };
4876:             require(
4877:                 self.receivers.contains(&(window, client)) && root == self.root,
4878:                 "foreign_receiver",
4879:             )?;
4880:             require(
4881:                 self.expected
4882:                     .get(delivered.len())
4883:                     .is_some_and(|&(ty, detail)| kind == ty && code == u32::from(detail)),
4884:                 "invalid_input_record",
4885:             )?;
4886:             delivered.push(time);
4887:         }
4888:         Ok(())
4889:     }
4890: 
4891:     fn virtual_device(&self, id: u16) -> bool {
4892:         id == self.device.0 || id == self.device.1
4893:     }
4894: 
```
