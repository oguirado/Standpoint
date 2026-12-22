# src/authority.rs, lines 6007 to 6694, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
6007:             let dispatch_end = Instant::now();
6008:             let dispatch_end_mono_ns = crate::action::mono_ns();
6009:             // Prove after ungrabbing X, with display custody still held.
6010:             #[cfg(test)]
6011:             tests::interpose(&tests::BEFORE_DELIVERY_PROOF);
6012:             let proved = delivery.is_some_and(|delivery| delivery.prove().is_ok());
6013:             a.delivery = Some(DeliveryOutcome {
6014:                 dispatch_end,
6015:                 dispatch_end_mono_ns,
6016:                 proved,
6017:             });
6018:         }
6019:         Ok(json_output(ack))
6020:     }
6021: 
6022:     fn advance_activation(&mut self) -> Result<bool> {
6023:         self.holder.ai()?;
6024:         let p = self.program.as_mut().unwrap();
6025:         let a = self.activation.as_mut().unwrap();
6026:         let mut d = deadline_display_lock(&p.display)?;
6027:         d.idle()?;
6028:         require((d.revision, d.focus) == a.stamp, "unjoined_effect")?;
6029:         let x = &self.x;
6030:         let members = owners(x, |pid| p.owned(pid) || d.owns(pid))?;
6031:         let mut owned = members.clone();
6032:         owned.retain(|pid, _| p.owned(*pid));
6033:         require(
6034:             owned.get(&a.main.pid) == Some(&(a.main.start_time, a.main.executable.clone())),
6035:             "stale_process",
6036:         )?;
6037:         let mut drain = |a: &mut Activation, windows: &mut WatchedWindows| {
6038:             drain_events(
6039:                 x,
6040:                 p.main.xid,
6041:                 (&mut self.geometry, &mut self.control, windows),
6042:                 Some(a),
6043:             )
6044:         };
6045:         let next = x11::grabbed(x, || {
6046:             x.get_input_focus()?.reply()?;
6047:             drain(a, &mut self.dead)?;
6048:             let Some(w) = a.ready(x, &owned, &mut self.dead)? else {
6049:                 return Ok(None);
6050:             };
6051:             let from = a.source_focus();
6052:             require(
6053:                 x.get_input_focus()?.reply()?.focus == from,
6054:                 "unjoined_effect",
6055:             )?;
6056:             a.probing = true;
6057:             let idle = x11::input_idle(x, from);
6058:             let events = drain(a, &mut self.dead);
6059:             a.probing = false;
6060:             idle.and(events)?;
6061:             a.valid()?;
6062:             x11::owned_pixels(x, w.xid, |pid| owned.contains_key(&pid))?;
6063:             a.destination = Some(w.clone());
6064:             a.cut = FocusCut::Leaving;
6065:             a.restack = true;
6066:             checked_focus_program(x, &w, &mut d, &members)?;
6067:             drain(a, &mut self.dead)?;
6068:             a.restack = false;
6069:             a.valid()?;
6070:             require(a.cut == FocusCut::Destination, "unjoined_effect")?;
6071:             let path = x11::owned_focus(x, p.main.xid, |pid| owned.contains_key(&pid))?;
6072:             require(
6073:                 path.first().is_some_and(|entry| entry.0 == w.xid)
6074:                     && x.get_input_focus()?.reply()?.focus == w.xid,
6075:                 "unjoined_effect",
6076:             )?;
6077:             Ok(Some((w, path)))
6078:         })?;
6079:         let Some((w, path)) = next else {
6080:             return Ok(false);
6081:         };
6082:         self.control += 1 + u64::from(w.xid != self.w.xid || p.path != path);
6083:         p.focus = (d.revision, d.focus);
6084:         p.path = path;
6085:         self.dead.child_focus = Some((w.xid, 0));
6086:         self.w = w;
6087:         Ok(true)
6088:     }
6089: 
6090:     fn finish_activation(&mut self, after: Option<&Frame>) -> Result<Option<Value>> {
6091:         if self.activation.is_none() {
6092:             return Ok(None);
6093:         }
6094:         let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
6095:             self.restore_activation(after)
6096:         }));
6097:         let proof = match result {
6098:             Ok(Ok(proof)) => proof,
6099:             Ok(Err(e)) => {
6100:                 x11::disconnect(&self.x);
6101:                 self.retire();
6102:                 self.activation.take();
6103:                 return Err(e);
6104:             }
6105:             Err(panic) => {
6106:                 x11::disconnect(&self.x);
6107:                 self.retire();
6108:                 Err(panic)
6109:             }
6110:         };
6111:         self.activation.take();
6112:         match proof {
6113:             Ok(result) => result,
6114:             Err(panic) => {
6115:                 self.uncertain = true;
6116:                 self.revoke();
6117:                 std::panic::resume_unwind(panic);
6118:             }
6119:         }
6120:     }
6121: 
6122:     fn restore_activation(
6123:         &mut self,
6124:         after: Option<&Frame>,
6125:     ) -> Result<std::thread::Result<Result<Option<Value>>>> {
6126:         let a = self.activation.as_mut().unwrap();
6127:         let p = self.program.as_ref().unwrap();
6128:         let x = &self.x;
6129:         let w = &self.w;
6130:         let owned = after.map(|_| p.owners(x, w)).transpose();
6131:         let custody = p.display.lock().map_err(Fault::runtime)?;
6132:         x11::grabbed(x, || {
6133:             let focus = x.get_input_focus()?.reply()?;
6134:             let drained = match drain_events(
6135:                 x,
6136:                 p.main.xid,
6137:                 (&mut self.geometry, &mut self.control, &mut self.dead),
6138:                 Some(a),
6139:             ) {
6140:                 Err(e) if e.code != "stale_target" => return Err(e),
6141:                 result => result,
6142:             };
6143:             let proof = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
6144:                 let Some(f) = after else {
6145:                     return Ok(None);
6146:                 };
6147:                 #[cfg(test)]
6148:                 tests::interpose(&tests::BEFORE_ACTIVATION_RESTORE);
6149:                 drained?;
6150:                 a.valid()?;
6151:                 self.holder.ai()?;
6152:                 custody.idle()?;
6153:                 require(
6154:                     (custody.revision, custody.focus) == p.focus
6155:                         && custody.revision == a.stamp.0 + 1
6156:                         && a.cut == FocusCut::Destination
6157:                         && focus.focus == w.xid
6158:                         && focus.revert_to == InputFocus::PARENT
6159:                         && a.destination.as_ref() == Some(w)
6160:                         && f.xid == w.xid
6161:                         && (f.geometry_epoch, f.control_epoch) == (self.geometry, self.control),
6162:                     "unjoined_effect",
6163:                 )?;
6164:                 let owners = owned?.unwrap();
6165:                 let owned = |pid| owners.contains_key(&pid);
6166:                 p.pixels(x, w, owned)?;
6167:                 let expected_dialog = a.opening().then_some(w.xid);
6168:                 a.check_competitors(x, expected_dialog)?;
6169:                 require(
6170:                     x11::direct_modal(x, p.main.xid, owned)? == expected_dialog,
6171:                     "unjoined_effect",
6172:                 )?;
6173:                 own_popups(x, w, &owners)?;
6174:                 require(
6175:                     x.get_input_focus()?.reply()?.focus == focus.focus,
6176:                     "unjoined_effect",
6177:                 )?;
6178:                 Ok(Some(a.receipt(f)))
6179:             }));
6180: 
6181:             let dialog = match a.dialog_watch {
6182:                 Some(mask) if !a.dialog_destroyed => restore_watch(x, mask),
6183:                 _ => Ok(()),
6184:             };
6185:             let root = match a.root_watch {
6186:                 Some(mask) => restore_watch(x, mask),
6187:                 None => Ok(()),
6188:             };
6189:             dialog.and(root)?;
6190:             if matches!(proof, Ok(Ok(Some(_)))) {
6191:                 let next = (w.xid != p.main.xid).then_some(w.xid);
6192:                 match switch_watch(x, self.dead.transient, next, || Ok(())) {
6193:                     Ok((watch, ())) => self.dead.transient = watch,
6194:                     Err(e) if x11::disconnected(x) => return Err(e),
6195:                     Err(e) => {
6196:                         self.dead.retain_active(p.main.xid);
6197:                         return Ok(Ok(Err(e)));
6198:                     }
6199:                 }
6200:             }
6201:             self.dead.retain_active(p.main.xid);
6202:             Ok(proof)
6203:         })
6204:     }
6205:     /// Give display focus back to this program: its deepest live modal first, raised only
6206:     /// across windows of the display's members. Foreign focus or overlap refuses.
6207:     fn focus_program(&mut self, epoch: u64) -> Result<Output> {
6208:         require(self.program.is_some(), "not_program")?;
6209:         self.holder.ai()?;
6210:         require(!self.uncertain, "delivery_uncertain")?;
6211:         let result = self.focus_program_at(epoch);
6212:         if x11::disconnected(&self.x) {
6213:             self.retire();
6214:         } else {
6215:             self.revoke();
6216:         }
6217:         result
6218:     }
6219: 
6220:     fn focus_program_at(&mut self, epoch: u64) -> Result<Output> {
6221:         self.refresh()?;
6222:         require(self.control == epoch, "stale_focus")?;
6223:         let (x, p) = (&self.x, self.program.as_mut().unwrap());
6224:         let display = p.display.clone();
6225:         let mut d = deadline_display_lock(&display)?;
6226:         d.idle()?;
6227:         require((d.revision, d.focus) == p.focus, "stale_focus")?;
6228:         let root = x11::root(x);
6229:         let members = owners(x, |pid| p.owned(pid) || d.owns(pid))?;
6230:         let mut owned = members.clone();
6231:         owned.retain(|pid, _| p.owned(*pid));
6232:         let member = |id| -> Result<bool> {
6233:             Ok(x11::client_pid(x, id)?.is_some_and(|pid| members.contains_key(&pid)))
6234:         };
6235:         let main = p.main.xid;
6236:         let geometry = self.geometry;
6237:         let (stamp, settled) = x11::grabbed(x, || {
6238:             let focus = x.get_input_focus()?.reply()?.focus;
6239:             drain_events(
6240:                 x,
6241:                 main,
6242:                 (&mut self.geometry, &mut self.control, &mut self.dead),
6243:                 None,
6244:             )?;
6245:             require(
6246:                 (self.geometry, self.control) == (geometry, epoch),
6247:                 "stale_focus",
6248:             )?;
6249:             require(
6250:                 p.focus_path(x, |pid| owned.contains_key(&pid))? == p.path,
6251:                 "stale_focus",
6252:             )?;
6253:             let target = x11::owned_modal(x, main, |pid| owned.contains_key(&pid))?;
6254:             if let Some(windows) = &self.dead.program {
6255:                 require(windows.live.contains_key(&target), "stale_window")?;
6256:             }
6257:             let w = owned_drawable(x, target, &owned)?;
6258:             if target == main {
6259:                 same_target(&w, &p.main)?;
6260:             } else if target == self.w.xid {
6261:                 same_target(&w, &self.w)?;
6262:             }
6263:             // Focus may leave only the root or a window of the display's members.
6264:             require(
6265:                 focus <= 1 || focus == root || member(x11::top(x, focus)?)? && member(focus)?,
6266:                 "foreign_focus",
6267:             )?;
6268:             x11::owned_pixels(x, target, |pid| owned.contains_key(&pid))?;
6269:             let (watch, path) = switch_watch(
6270:                 x,
6271:                 self.dead.transient,
6272:                 (target != main).then_some(target),
6273:                 || {
6274:                     self.dead.enroll(x, target)?;
6275:                     let (raised, set) = checked_focus_program(x, &w, &mut d, &members)?;
6276:                     let mut expected = true;
6277:                     drain_observing(
6278:                         x,
6279:                         main,
6280:                         (&mut self.geometry, &mut self.control, &mut self.dead),
6281:                         |event| {
6282:                             expected &= match event {
6283:                                 Event::FocusIn(e) | Event::FocusOut(e) => {
6284:                                     e.mode == NotifyMode::NORMAL
6285:                                         && (e.sequence == set || e.sequence == raised)
6286:                                 }
6287:                                 Event::ConfigureNotify(e) => {
6288:                                     e.window == target
6289:                                         && e.sequence == raised
6290:                                         && e.width == w.width
6291:                                         && e.height == w.height
6292:                                         && i32::from(e.x) + i32::from(e.border_width)
6293:                                             == i32::from(w.x)
6294:                                         && i32::from(e.y) + i32::from(e.border_width)
6295:                                             == i32::from(w.y)
6296:                                 }
6297:                                 Event::PropertyNotify(e) => {
6298:                                     e.atom != u32::from(AtomEnum::WM_TRANSIENT_FOR)
6299:                                 }
6300:                                 Event::MapNotify(_)
6301:                                 | Event::UnmapNotify(_)
6302:                                 | Event::DestroyNotify(_)
6303:                                 | Event::ReparentNotify(_)
6304:                                 | Event::CirculateNotify(_) => false,
6305:                                 _ => true,
6306:                             };
6307:                             true
6308:                         },
6309:                     )?;
6310:                     require(expected, "stale_focus")?;
6311:                     let path = x11::owned_focus(x, main, |pid| owned.contains_key(&pid))?;
6312:                     require(
6313:                         path.first().is_some_and(|entry| entry.0 == target),
6314:                         "stale_focus",
6315:                     )?;
6316:                     Ok(path)
6317:                 },
6318:             )
6319:             .inspect_err(|_| self.dead.retain_active(main))?;
6320:             self.dead.transient = watch;
6321:             self.dead.retain_active(main);
6322:             let stamp = (d.revision, d.focus);
6323:             let departures = self
6324:                 .dead
6325:                 .child_focus
6326:                 .replace((w.xid, 0))
6327:                 .map_or(0, |(_, n)| n);
6328:             p.refresh_focus(
6329:                 x,
6330:                 (&self.w, &w),
6331:                 (path, stamp),
6332:                 (departures, true),
6333:                 (&mut self.geometry, &mut self.control, self.sequence != 0),
6334:             );
6335:             if let Some(windows) = &mut self.dead.program {
6336:                 windows.active = p.path.iter().map(|(id, _, _)| *id).collect();
6337:             }
6338:             self.w = w;
6339:             Ok((stamp, (self.geometry, self.control)))
6340:         })?;
6341:         drop(d);
6342:         #[cfg(test)]
6343:         tests::interpose(&tests::AFTER_PROGRAM_FOCUS);
6344:         let p = self.program.as_mut().unwrap();
6345:         let w = &self.w;
6346:         let after = p.owners(&self.x, w)?;
6347:         let d = deadline_display_lock(&display)?;
6348:         d.idle()?;
6349:         let x = &self.x;
6350:         x11::grabbed(x, || {
6351:             let focus = x.get_input_focus()?.reply()?;
6352:             drain_events(
6353:                 x,
6354:                 p.main.xid,
6355:                 (&mut self.geometry, &mut self.control, &mut self.dead),
6356:                 None,
6357:             )?;
6358:             require(
6359:                 focus.focus == w.xid
6360:                     && focus.revert_to == InputFocus::PARENT
6361:                     && p.focus == stamp
6362:                     && (d.revision, d.focus) == stamp
6363:                     && (self.geometry, self.control) == settled,
6364:                 "stale_focus",
6365:             )?;
6366:             let owned = |pid| {
6367:                 after
6368:                     .get(&pid)
6369:                     .is_some_and(|identity| members.get(&pid) == Some(identity))
6370:             };
6371:             p.pixels(x, w, owned)?;
6372:             own_popups(x, w, &after).map(drop)
6373:         })?;
6374:         Ok(json_output(
6375:             json!({"focus":w.xid,"control_epoch":self.control}),
6376:         ))
6377:     }
6378:     /// Describe the drawable this binding's latest frame shows.
6379:     fn program_window(&mut self, frame: &str) -> Result<Output> {
6380:         self.refresh()?;
6381:         let p = self
6382:             .program
6383:             .as_ref()
6384:             .ok_or_else(|| Fault::refuse("not_program"))?;
6385:         let d = deadline_display_lock(&p.display)?;
6386:         let at = (self.geometry, self.control, self.w.xid);
6387:         let (_, _, window) = self
6388:             .visual
6389:             .as_ref()
6390:             .and_then(|v| v.publication.as_ref())
6391:             .filter(|(f, _, _)| {
6392:                 f.frame_id == frame && (f.geometry_epoch, f.control_epoch, f.xid) == at
6393:             })
6394:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
6395:         let (_, projection) = window
6396:             .as_ref()
6397:             .filter(|(revision, _)| *revision == d.revision)
6398:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
6399:         Ok(json_output(projection.clone()))
6400:     }
6401: 
6402:     fn program_readback(&mut self, body: &str) -> Result<Output> {
6403:         require(
6404:             body.len() + PROGRAM_READBACK_PREFIX.len() <= crate::ipc::result_room(),
6405:             "invalid_program_readback",
6406:         )?;
6407:         let query = match serde_json::from_str(body)? {
6408:             ProgramReadbackQuery::Read(query) => query,
6409:             ProgramReadbackQuery::Page(page) => return self.program_readback_page(page),
6410:             ProgramReadbackQuery::Input(query) => return self.input_window(&query.input),
6411:         };
6412:         self.program_readback = None;
6413:         let now = Instant::now();
6414:         let remaining = query.deadline_ns.saturating_sub(crate::action::mono_ns());
6415:         require(remaining > 0, CHILD_DEADLINE)?;
6416:         let deadline = AuthorityDeadline::admit(Kind::Ordinary);
6417:         let end = deadline.end().min(
6418:             now + deadline
6419:                 .budget
6420:                 .scaled(5.0)
6421:                 .min(Duration::from_nanos(remaining)),
6422:         );
6423:         let _scope = deadline.limit_child(end).enter();
6424:         authority_live()?;
6425:         let frame = self
6426:             .visual
6427:             .as_ref()
6428:             .and_then(|v| v.publication.as_ref())
6429:             .map(|(f, _, _)| f.frame_id.clone())
6430:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
6431:         let (window, _) = self.program_window(&frame)?;
6432:         let w = &self.w;
6433:         require(
6434:             query.drawable == (w.xid, w.pid, w.start_time)
6435:                 && query.root_origin == (w.x, w.y)
6436:                 && query.size == (w.width, w.height)
6437:                 && window["main"] == query.main
6438:                 && window["parent"] == json!(query.parent)
6439:                 && window["title"] == query.title
6440:                 && x11::title(&self.x, w.xid)? == query.title,
6441:             "stale_window",
6442:         )?;
6443:         let scope = run_ax::Scope {
6444:             witness: w.clone(),
6445:             title: query.title,
6446:         };
6447:         let access = self
6448:             .program_edit
6449:             .as_mut()
6450:             .and_then(|edit| edit.raster_access.as_mut())
6451:             .ok_or_else(|| Fault::refuse("ax_bridge_unavailable"))?;
6452:         let readback = access.readback(&scope, query.kind, end)?;
6453:         authority_live()?;
6454:         require(
6455:             self.program_window(&frame)?.0 == window
6456:                 && x11::title(&self.x, scope.witness.xid)? == scope.title,
6457:             "stale_window",
6458:         )?;
6459:         let readback = serde_json::to_value(readback)?;
6460:         let payload = serde_json::to_string(&readback)?;
6461:         authority_live()?;
6462:         if payload.len() <= crate::ipc::result_room() {
6463:             return Ok(json_output(readback));
6464:         }
6465:         require(
6466:             payload.len() <= PROGRAM_READBACK_LIMIT,
6467:             "program_readback_extent",
6468:         )?;
6469:         let mut snapshot = ProgramReadbackSnapshot {
6470:             token: token()?,
6471:             window,
6472:             end,
6473:             payload,
6474:             next: 0,
6475:         };
6476:         let page = snapshot.page();
6477:         authority_live()?;
6478:         self.program_readback = Some(snapshot);
6479:         Ok(json_output(page))
6480:     }
6481: 
6482:     fn program_readback_page(&mut self, page: ProgramReadbackPage) -> Result<Output> {
6483:         require(
6484:             self.program_readback.as_ref().is_some_and(|snapshot| {
6485:                 (snapshot.token.as_str(), snapshot.next) == (page.token.as_str(), page.offset)
6486:             }),
6487:             "stale_program_readback",
6488:         )?;
6489:         let mut snapshot = self.program_readback.take().unwrap();
6490:         let deadline = AuthorityDeadline::admit(Kind::Ordinary).limit_child(snapshot.end);
6491:         let _scope = deadline.enter();
6492:         authority_live()?;
6493:         let frame = snapshot.window["frame_id"].as_str().unwrap();
6494:         let (window, _) = self.program_window(frame)?;
6495:         require(
6496:             window == snapshot.window && window["title"] == x11::title(&self.x, self.w.xid)?,
6497:             "stale_window",
6498:         )?;
6499:         let result = snapshot.page();
6500:         authority_live()?;
6501:         if snapshot.next < snapshot.payload.len() {
6502:             self.program_readback = Some(snapshot);
6503:         }
6504:         Ok(json_output(result))
6505:     }
6506: 
6507:     fn program_editable(&mut self, frame: &str) -> Result<Output> {
6508:         self.holder.ai()?;
6509:         let (window, _) = self.program_window(frame)?;
6510:         require(
6511:             self.grant.as_ref().is_some_and(|(id, _)| id == frame),
6512:             "stale_frame",
6513:         )?;
6514:         self.unobscured()?;
6515:         let mut view = self
6516:             .program_edit
6517:             .as_ref()
6518:             .and_then(|edit| edit.view(frame, &self.w, self.main()))
6519:             .unwrap_or_else(|| {
6520:                 let raster = self.program_edit.is_none();
6521:                 json!({"status":"unavailable","frame_id":frame,
6522:                 "ax_readiness":"unavailable","reason":"ax_bridge_unavailable",
6523:                 "raster_input":{"pointer":raster,"key":raster,"text":raster}})
6524:             });
6525:         if !self.popups.is_empty() {
6526:             let boxes = self
6527:                 .popups
6528:                 .iter()
6529:                 .map(|[l, t, r, b]| [*l, *t, r - l, b - t]);
6530:             view["popups"] = json!(boxes.collect::<Vec<_>>());
6531:         }
6532:         if view["raster_input"]["text"] == true
6533:             && let Some(edit) = &self.program_edit
6534:             && let Some((publication, access)) =
6535:                 edit.publication.as_ref().zip(edit.raster_access.as_ref())
6536:             && let Ok(snapshot) = publication.snapshot()
6537:             && let Ok(editable) = &snapshot.editable
6538:             && editable.focused
6539:         {
6540:             let gesture = Gesture::VisualText(String::new());
6541:             let target = RasterTargetView::from(ProgramTarget::Editable(editable), snapshot)?;
6542:             let title = x11::title(&self.x, self.w.xid)?;
6543:             if let Ok(receiver) =
6544:                 access.receiver(&self.w, &title, &target, Some(editable.object()), &gesture)
6545:                 && let Some(kind) = receiver.text_receiver()
6546:             {
6547:                 require(
6548:                     self.program_window(frame)?.0 == window
6549:                         && x11::title(&self.x, self.w.xid)? == title,
6550:                     "stale_frame",
6551:                 )?;
6552:                 view["text_receiver"] = json!(kind);
6553:             }
6554:         }
6555:         if let Some(edit) = &self.program_edit
6556:             && let Some(insert) = &edit.last_insert
6557:             && insert.drawable == self.w
6558:             && insert.control_epoch == self.control
6559:             && let Some(access) = &edit.raster_access
6560:         {
6561:             let title = x11::title(&self.x, self.w.xid)?;
6562:             let readback = access.insert_readback(&self.w, &title, &insert.receiver);
6563:             let witness =
6564:                 raster_ax::insert_witness(frame, Some(&insert.receiver), readback.as_ref());
6565:             require(
6566:                 self.program_window(frame)?.0 == window
6567:                     && self.grant.as_ref().is_some_and(|(id, _)| id == frame)
6568:                     && x11::title(&self.x, self.w.xid)? == title,
6569:                 "stale_frame",
6570:             )?;
6571:             self.unobscured()?;
6572:             authority_live()?;
6573:             view["insert_readback"] = witness;
6574:             if serde_json::to_vec(&view)?.len() > crate::ipc::result_room() {
6575:                 view.as_object_mut().unwrap().remove("insert_readback");
6576:             }
6577:         }
6578:         Ok(json_output(view))
6579:     }
6580: 
6581:     fn recheck_program_insert(
6582:         &mut self,
6583:         source: &Witness,
6584:         epochs: (u64, u64),
6585:         revision: Option<u64>,
6586:     ) -> Result<()> {
6587:         self.refresh()?;
6588:         self.holder.ai()?;
6589:         require(
6590:             &self.w == source
6591:                 && (self.geometry, self.control) == epochs
6592:                 && revision == self.program.as_ref().map(|p| p.focus.0),
6593:             "unjoined_effect",
6594:         )?;
6595:         self.unobscured()
6596:     }
6597: }
6598: struct Live {
6599:     run_owner: crate::run_reactor::Owner,
6600:     display: u16,
6601:     pid: u32,
6602:     start_time: u64,
6603:     xid: u32,
6604:     provider: bool,
6605:     owned: bool,
6606:     private_display: bool,
6607:     group: Option<rustix::process::Pid>,
6608:     binding: Arc<AuthorityLock<Binding>>,
6609: }
6610: 
6611: struct Pending {
6612:     close_epoch: Option<u64>,
6613:     env: Owned,
6614:     remove_staging: bool,
6615: }
6616: 
6617: struct Retired {
6618:     session: String,
6619:     owned: bool,
6620:     close_epoch: Option<u64>,
6621:     receipt: Result<Value>,
6622: }
6623: 
6624: pub struct Service {
6625:     work: PathBuf,
6626:     pub incarnation: String,
6627:     ledger: Arc<Ledger>,
6628:     live: HashMap<String, Live>,
6629:     retired: VecDeque<Retired>,
6630:     pending: HashMap<String, Pending>,
6631: }
6632: impl Service {
6633:     pub fn new(work: &Path) -> Result<Self> {
6634:         Ok(Self {
6635:             work: work.into(),
6636:             ledger: Arc::new(Ledger::new(work)?),
6637:             incarnation: token()?,
6638:             live: HashMap::new(),
6639:             retired: VecDeque::new(),
6640:             pending: HashMap::new(),
6641:         })
6642:     }
6643:     fn publish(&mut self, display: u16, b: Binding, mut info: Value, id: String) -> Output {
6644:         let mode = if b.owned.is_some() {
6645:             "owned"
6646:         } else {
6647:             "borrowed"
6648:         };
6649:         info["binding"] = json!(b.w);
6650:         info["mode"] = json!(mode);
6651:         info["session"] = json!(id);
6652:         info["host"] = json!(self.incarnation);
6653:         self.live.insert(
6654:             id,
6655:             Live {
6656:                 run_owner: crate::run_reactor::Owner::default(),
6657:                 display,
6658:                 pid: b.w.pid,
6659:                 start_time: b.w.start_time,
6660:                 xid: b.w.xid,
6661:                 provider: b.provider.is_some(),
6662:                 owned: b.owned.is_some(),
6663:                 private_display: b
6664:                     .owned
6665:                     .as_ref()
6666:                     .is_some_and(|env| env.owns_display(display)),
6667:                 group: b.program.as_ref().map(|p| p.group),
6668:                 binding: Arc::new(AuthorityLock::new(b)),
6669:             },
6670:         );
6671:         json_output(info)
6672:     }
6673:     fn start_run(&self, run: &str, id: &str) -> Result<()> {
6674:         require(crate::action::valid_id(run), "invalid_run")?;
6675:         self.ledger.write(
6676:             &History {
6677:                 run: run.into(),
6678:                 session: id.into(),
6679:                 host: self.incarnation.clone(),
6680:                 entries: vec![],
6681:             },
6682:             true,
6683:         )
6684:     }
6685:     fn require_display_available(&self, n: u16) -> Result<()> {
6686:         require(
6687:             !self
6688:                 .pending
6689:                 .values()
6690:                 .any(|p| p.env.blocks_display(n, p.remove_staging)),
6691:             "cleanup_pending",
6692:         )
6693:     }
6694: 
```
