# src/authority.rs, lines 11000 to 11804, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
11000:     impl Lane {
11001:         /// Pure Program raster on its own main window, with ordered
11002:         /// whole-drawable DAMAGE on the authority reader. None is serial.
11003:         pub(super) fn arm(b: &mut Binding) -> Result<Option<Self>> {
11004:             if b.owned.is_none()
11005:                 || b.profile.is_some()
11006:                 || b.owned_browser.is_some()
11007:                 || b.browser.is_some()
11008:                 || b.fixture.is_some()
11009:                 || b.program_edit.is_some()
11010:                 || b.program.as_ref().is_none_or(|p| p.main != b.w)
11011:             {
11012:                 return Ok(None);
11013:             }
11014:             let Some(damage) = run_grounding::SearchDamage::lane(&b.x, b.w.xid)? else {
11015:                 return Ok(None);
11016:             };
11017:             b.dead.overlap_damage = Some(damage);
11018:             // Whatever the server reports for the subscription itself is
11019:             // ordered before any lane input. Read it now, on this reader.
11020:             b.x.get_input_focus()?.reply()?;
11021:             b.drain()?;
11022:             if Self::ordered(b).is_none() {
11023:                 Self::disarm(b);
11024:                 return Ok(None);
11025:             }
11026:             Ok(Some(Self {
11027:                 open: Vec::new(),
11028:                 presses: 0,
11029:                 inputs: 0,
11030:                 last_press: None,
11031:                 base: None,
11032:                 closed: None,
11033:                 live: None,
11034:                 moves: 0,
11035:                 last_move: None,
11036:                 due: Instant::now(),
11037:                 log: Vec::new(),
11038:                 measure: Measure::default(),
11039:             }))
11040:         }
11041: 
11042:         pub(super) fn disarm(b: &mut Binding) {
11043:             if b.dead.overlap_damage.take().is_some() {
11044:                 b.dead.raster = None;
11045:             }
11046:             b.dead.overlap = None;
11047:             // A staged move never outlives the run that made it.
11048:             b.dead.h2 = None;
11049:         }
11050: 
11051:         pub(super) fn mark(&mut self, event: &str, index: u8, detail: Value) {
11052:             let mut row = json!({"event":event,"index":index,"mono_ns":mono_ns()});
11053:             if let (Some(row), Some(detail)) = (row.as_object_mut(), detail.as_object()) {
11054:                 row.extend(detail.clone());
11055:             }
11056:             self.log.push(row);
11057:         }
11058: 
11059:         // Admission closes once. The lane's own log says when and why,
11060:         // whichever sample found it.
11061:         fn close(&mut self, reason: &'static str, mut detail: Value) {
11062:             if self.closed.is_none() {
11063:                 self.closed = Some(reason);
11064:                 detail["reason"] = json!(reason);
11065:                 self.mark("closed", u8::MAX, detail);
11066:             }
11067:         }
11068: 
11069:         pub(super) fn is_empty(&self) -> bool {
11070:             self.open.is_empty()
11071:         }
11072: 
11073:         pub(super) fn oldest(&self) -> Option<u8> {
11074:             self.open.first().map(|o| o.index)
11075:         }
11076: 
11077:         pub(super) fn closed(&self) -> Option<&'static str> {
11078:             self.closed
11079:         }
11080: 
11081:         /// A validated F that still stands, on a step that entered the
11082:         /// window with erratum 2 evidence.
11083:         pub(super) fn anchored(&self, index: u8) -> bool {
11084:             self.open.iter().any(|o| {
11085:                 o.index == index
11086:                     && o.hover_clean
11087:                     && o.taint.is_none()
11088:                     && o.fault.is_none()
11089:                     && (o.f.is_some() || o.proof.is_some())
11090:             })
11091:         }
11092: 
11093:         pub(super) fn end(&self, index: u8) -> Option<Instant> {
11094:             self.open.iter().find(|o| o.index == index).map(|o| o.end)
11095:         }
11096: 
11097:         /// Call before the motion of a later ordinal. A reset observed after
11098:         /// this point can no longer be attributed to the earlier input alone.
11099:         pub(super) fn input(&mut self) {
11100:             self.inputs += 1;
11101:         }
11102: 
11103:         /// H2: a later ordinal's staged move happened at this instant. No
11104:         /// application reply from before it may close an open proof: the
11105:         /// next one is asked after both the latest press and this move.
11106:         pub(super) fn moved(&mut self, at: Instant) {
11107:             self.moves += 1;
11108:             self.last_move = Some(at);
11109:             self.live = None;
11110:         }
11111: 
11112:         /// With no proof open there is no union to defend: whatever the
11113:         /// serial route or a finished window painted is ordered before the
11114:         /// next lane input. Read it now and start from the next publication.
11115:         pub(super) fn rejoin(&mut self, b: &mut Binding) -> Result<()> {
11116:             if self.open.is_empty() {
11117:                 b.x.get_input_focus()?.reply()?;
11118:                 b.drain()?;
11119:                 if Self::ordered(b).is_none() {
11120:                     self.close("overlap_lost_sample", json!({"at":"rejoin"}));
11121:                 }
11122:                 self.base = None;
11123:             }
11124:             Ok(())
11125:         }
11126: 
11127:         /// The publication that grounds the next input is also a
11128:         /// whole-window sample for the union of open regions. Paint outside
11129:         /// that union closes admission before the input it would ground:
11130:         /// check closed() and send nothing. The refused publication never
11131:         /// becomes the baseline of a later sample.
11132:         pub(super) fn ground(&mut self, f: &Frame, rgb: &[u8]) {
11133:             let regions: Vec<_> = self.open.iter().map(|o| o.region).collect();
11134:             if self
11135:                 .base
11136:                 .as_ref()
11137:                 .is_some_and(|base| strayed(base, rgb, f.width, &regions))
11138:             {
11139:                 self.close(
11140:                     "overlap_outside_union",
11141:                     json!({"pixels":true,"at":"ground"}),
11142:                 );
11143:                 return;
11144:             }
11145:             self.base = Some(rgb.to_vec());
11146:         }
11147: 
11148:         pub(super) fn pressed(
11149:             &mut self,
11150:             b: &mut Binding,
11151:             index: u8,
11152:             end: Instant,
11153:             hover_clean: bool,
11154:             sent: Sent,
11155:             ack: Value,
11156:         ) {
11157:             self.presses += 1;
11158:             self.last_press = Some(Instant::now());
11159:             self.due = Instant::now();
11160:             b.dead.raster.get_or_insert(RasterFence {
11161:                 drawable: b.w.xid,
11162:                 region: (0, 0, b.w.width, b.w.height),
11163:                 damage: None,
11164:                 dirty: false,
11165:             });
11166:             self.open.push(Ordinal {
11167:                 index,
11168:                 end,
11169:                 region: sent.proof.region,
11170:                 hover_clean,
11171:                 taint: None,
11172:                 marks: Marks::default(),
11173:                 sent,
11174:                 ack,
11175:                 own: self.presses,
11176:                 inputs: self.inputs,
11177:                 dwell: RasterDwell::new(RASTER_STABILITY),
11178:                 f: None,
11179:                 g: None,
11180:                 proof: None,
11181:                 fault: None,
11182:             });
11183:         }
11184: 
11185:         pub(super) fn retire(&mut self, b: &mut Binding, index: u8) -> Option<Ordinal> {
11186:             let at = self.open.iter().position(|o| o.index == index)?;
11187:             let ordinal = self.open.remove(at);
11188:             if self.open.is_empty() {
11189:                 b.dead.raster = None;
11190:             }
11191:             Some(ordinal)
11192:         }
11193: 
11194:         pub(super) fn verdict(&mut self, index: u8) -> Verdict {
11195:             let Some(o) = self.open.iter_mut().find(|o| o.index == index) else {
11196:                 return Verdict::Unproved("unjoined_effect");
11197:             };
11198:             if o.taint.is_some() {
11199:                 Verdict::Unproved(TAINTED)
11200:             } else if let Some(reason) = o.fault {
11201:                 Verdict::Unproved(reason)
11202:             } else if Instant::now() >= o.end {
11203:                 // Its original deadline: a proof in hand no longer settles.
11204:                 o.proof = None;
11205:                 Verdict::Unproved("region_change_unproved")
11206:             } else if let Some(proof) = o.proof.take() {
11207:                 Verdict::Settled(proof)
11208:             } else {
11209:                 Verdict::Open
11210:             }
11211:         }
11212: 
11213:         /// Stop every proof at once. Delivery stays known, the effect unproved.
11214:         pub(super) fn abandon(&mut self, reason: &'static str) {
11215:             for o in &mut self.open {
11216:                 if o.proof.is_none() {
11217:                     o.fault.get_or_insert(reason);
11218:                 }
11219:             }
11220:         }
11221: 
11222:         pub(super) fn pause(&self, window: &StepWindow<'_>) -> Result<()> {
11223:             while let Some(left) = self.due.checked_duration_since(Instant::now()) {
11224:                 window.check()?;
11225:                 authority_sleep(left.min(Duration::from_millis(10)))?;
11226:             }
11227:             window.check()
11228:         }
11229: 
11230:         // A missing sample or lost order supplies no time. After a later
11231:         // input it also cannot be attributed.
11232:         fn lost(&mut self, reason: &'static str) {
11233:             self.measure.lost_samples += 1;
11234:             self.close(reason, json!({"at":"probe"}));
11235:             let inputs = self.inputs;
11236:             for o in &mut self.open {
11237:                 if o.proof.is_some() {
11238:                     continue;
11239:                 }
11240:                 o.dwell.reset();
11241:                 (o.f, o.g) = (None, None);
11242:                 if inputs > o.inputs {
11243:                     o.taint.get_or_insert(reason);
11244:                 }
11245:             }
11246:             self.due = Instant::now() + TICK;
11247:         }
11248: 
11249:         fn ordered(b: &mut Binding) -> Option<Vec<RasterBox>> {
11250:             b.dead.overlap_damage.as_mut()?.ordered()
11251:         }
11252: 
11253:         /// One whole-window sample for every open ordinal. True asks for the
11254:         /// next sample at once: a joined reply now precedes a possible J.
11255:         pub(super) fn probe(
11256:             &mut self,
11257:             b: &mut Binding,
11258:             session: &str,
11259:             host: &str,
11260:             liveness: &mut dyn AppLiveness,
11261:             window: &StepWindow<'_>,
11262:         ) -> Result<bool> {
11263:             window.check()?;
11264:             if self.open.iter().all(|o| o.proof.is_some()) {
11265:                 return Ok(false);
11266:             }
11267:             b.dead.raster.get_or_insert(RasterFence {
11268:                 drawable: b.w.xid,
11269:                 region: (0, 0, b.w.width, b.w.height),
11270:                 damage: None,
11271:                 dirty: false,
11272:             });
11273:             // Paint ordered before this sample, the sample, and then whatever
11274:             // the sample's own drains read: that last set may postdate its pixels.
11275:             let drained = b.drain();
11276:             let before = Self::ordered(b);
11277:             let started = Instant::now();
11278:             let visual = b.visual.take();
11279:             let capture = drained.and_then(|()| b.capture_frame(session, host, false));
11280:             // No settlement sample, successful or otherwise, exports a grant.
11281:             b.grant.take();
11282:             b.visual = visual;
11283:             // The sample's private credit goes back before anything can end
11284:             // this probe: cancellation, a deadline or a takeover included.
11285:             let released = match &capture {
11286:                 Ok((meta, _)) => release(
11287:                     &mut b.credits,
11288:                     meta["frame_id"].as_str().unwrap_or_default(),
11289:                 ),
11290:                 Err(_) => Ok(()),
11291:             };
11292:             let around = Self::ordered(b);
11293:             let structural = b
11294:                 .dead
11295:                 .raster
11296:                 .as_mut()
11297:                 .is_some_and(|f| std::mem::take(&mut f.dirty));
11298:             self.measure.probes += 1;
11299:             self.measure.capture_ns += ns(started);
11300:             window.check()?;
11301:             released?;
11302:             let sample = match capture {
11303:                 Ok((meta, bytes)) => Some((serde_json::from_value::<Frame>(meta)?, bytes)),
11304:                 Err(e) if matches!(e.code.as_str(), "deadline" | CHILD_DEADLINE) => return Err(e),
11305:                 Err(_) => None,
11306:             };
11307:             let (Some((f, bytes)), Some(before), Some(around)) = (sample, before, around) else {
11308:                 self.lost("overlap_lost_sample");
11309:                 return Ok(false);
11310:             };
11311:             if structural {
11312:                 self.lost("overlap_structural");
11313:                 return Ok(false);
11314:             }
11315:             let regions: Vec<_> = self.open.iter().map(|o| o.region).collect();
11316:             let diff = Instant::now();
11317:             let pixels = self
11318:                 .base
11319:                 .as_ref()
11320:                 .is_some_and(|base| strayed(base, &bytes, f.width, &regions));
11321:             let stray: Vec<_> = before
11322:                 .iter()
11323:                 .chain(&around)
11324:                 .filter(|r| !regions.iter().any(|open| inside(*open, **r)))
11325:                 .collect();
11326:             let diff = ns(diff);
11327:             self.measure.diff_ns += diff;
11328:             self.measure.diff_ns_max = self.measure.diff_ns_max.max(diff);
11329:             if pixels || !stray.is_empty() {
11330:                 self.close(
11331:                     "overlap_outside_union",
11332:                     json!({"pixels":pixels,"ordered":stray}),
11333:                 );
11334:             }
11335:             let program = b.program.as_ref().map(|p| p.focus.0);
11336:             let (presses, inputs, live) = (self.presses, self.inputs, self.live);
11337:             let held = tests::OVERLAP_HOLD
11338:                 .get()
11339:                 .filter(|(_, until)| Instant::now() < *until)
11340:                 .map(|(index, _)| index);
11341:             let mut wants_reply = false;
11342:             let mut events = Vec::new();
11343:             let mut resets = 0;
11344:             for o in &mut self.open {
11345:                 if o.proof.is_some() || o.fault.is_some() || o.taint.is_some() {
11346:                     continue;
11347:                 }
11348:                 if started >= o.end || Instant::now() >= o.end {
11349:                     // Its original deadline, whoever's window took this
11350:                     // sample. Nothing from here on is its F, G or J.
11351:                     o.fault = Some("region_change_unproved");
11352:                     events.push(("expired", o.index, json!({})));
11353:                     continue;
11354:                 }
11355:                 o.marks.probes += 1;
11356:                 if o.sent.source != b.w
11357:                     || o.sent.revision != program
11358:                     || !joined_after(&o.sent.before, &f, &o.ack, presses - o.own)
11359:                 {
11360:                     // Identity drift ends this ordinal's window.
11361:                     o.fault = Some("unjoined_effect");
11362:                     continue;
11363:                 }
11364:                 let rgb = RasterProof::crop(&f, &bytes, o.region)?;
11365:                 let sha256 = frame::digest(&rgb);
11366:                 let painted = |set: &[RasterBox]| set.iter().any(|r| intersects(*r, o.region));
11367:                 let stood = o.f.is_some();
11368:                 // Ordered paint into R after its F, even with equal pixels.
11369:                 let mut reset = stood && (painted(&before) || painted(&around));
11370:                 if let Some(g) = o.g.take() {
11371:                     let same = !reset && sha256 == g.sha256;
11372:                     if same
11373:                         && held != Some(Some(o.index))
11374:                         && f.frame_id != g.frame
11375:                         && f.sequence > g.sequence
11376:                         && live.is_some_and(|(frontier, replied)| {
11377:                             frontier == presses && replied <= started
11378:                         })
11379:                     {
11380:                         let (x, y, w, h) = o.region;
11381:                         let proved_ns = mono_ns();
11382:                         o.marks.j_ns = Some(proved_ns);
11383:                         events.push((
11384:                             "j",
11385:                             o.index,
11386:                             json!({"frame":f.frame_id,"own_later_inputs":presses - o.own}),
11387:                         ));
11388:                         o.proof = Some(Box::new(Proof {
11389:                             effect: json!({"kind":"program-region-change",
11390:                                 "region":{"x":x,"y":y,"w":w,"h":h},
11391:                                 "before_region_sha256":o.sent.proof.before_sha256,
11392:                                 "region_changed":true,
11393:                                 "after_region_sha256":g.f_sha256,
11394:                                 "after_region_frame_id":g.f_frame,
11395:                                 "recapture_region_sha256":g.sha256,
11396:                                 "recapture_frame_id":g.frame,
11397:                                 "own_later_inputs":presses - o.own}),
11398:                             frame: f.frame_id.clone(),
11399:                             frame_sha256: f.sha256.clone(),
11400:                             sequence: f.sequence,
11401:                             visible: sha256,
11402:                             proved_ns,
11403:                         }));
11404:                         continue;
11405:                     }
11406:                     if same {
11407:                         // Only the application reply is missing or stale.
11408:                         o.g = Some(g);
11409:                         wants_reply = true;
11410:                         continue;
11411:                     }
11412:                     reset = true;
11413:                 }
11414:                 if reset {
11415:                     o.dwell.reset();
11416:                     o.f = None;
11417:                 }
11418:                 let matured = o.dwell.observe(
11419:                     &o.sent.proof,
11420:                     &o.sent.gesture,
11421:                     false,
11422:                     RasterProbe {
11423:                         started,
11424:                         sequence: f.sequence,
11425:                         frame_id: &f.frame_id,
11426:                         document: None,
11427:                         rgb: &rgb,
11428:                         sha256: &sha256,
11429:                     },
11430:                     || Some(Instant::now()),
11431:                 )?;
11432:                 if let Some(first) = matured {
11433:                     o.marks.g_ns = Some(mono_ns());
11434:                     events.push(("g", o.index, json!({"frame":f.frame_id})));
11435:                     o.g = Some(Matured {
11436:                         f_frame: first.frame_id,
11437:                         f_sha256: first.sha256,
11438:                         sha256,
11439:                         frame: f.frame_id.clone(),
11440:                         sequence: f.sequence,
11441:                     });
11442:                     wants_reply = true;
11443:                 } else {
11444:                     match o.dwell.first.as_ref() {
11445:                         Some(anchor) if anchor.image.frame_id == f.frame_id => {
11446:                             reset |= stood;
11447:                             if painted(&around) {
11448:                                 // Its own drains read paint into R: wait for
11449:                                 // a sample that certainly follows it.
11450:                                 o.dwell.reset();
11451:                                 o.f = None;
11452:                             } else {
11453:                                 o.f = Some((f.frame_id.clone(), anchor.image.since));
11454:                                 o.marks.f_ns = Some(mono_ns());
11455:                                 events.push(("f", o.index, json!({"frame":f.frame_id})));
11456:                             }
11457:                         }
11458:                         Some(_) => {}
11459:                         None => {
11460:                             reset |= stood;
11461:                             o.f = None;
11462:                         }
11463:                     }
11464:                 }
11465:                 if reset {
11466:                     resets += 1;
11467:                     o.marks.resets += 1;
11468:                     if inputs > o.inputs {
11469:                         o.taint = Some("overlap_reset");
11470:                         events.push(("taint", o.index, json!({"reason":"overlap_reset"})));
11471:                     }
11472:                 }
11473:             }
11474:             self.measure.resets += resets;
11475:             for (event, index, detail) in events {
11476:                 self.mark(event, index, detail);
11477:             }
11478:             self.base = Some(bytes);
11479:             let mut again = false;
11480:             if wants_reply {
11481:                 if held == Some(None) {
11482:                     // Nothing is asked or counted while the Lab holds it.
11483:                     self.measure.withheld += 1;
11484:                 } else if self.live.is_some_and(|(frontier, _)| frontier == presses) {
11485:                     again = true;
11486:                 } else if let Some(pressed) = self.last_press {
11487:                     // The frontier is the latest outstanding press. A reply
11488:                     // for an older frontier no longer counts.
11489:                     let asked = Instant::now();
11490:                     let frontier = self.last_move.map_or(pressed, |moved| moved.max(pressed));
11491:                     let reply = liveness.round_trip(frontier, window);
11492:                     let spent = ns(asked);
11493:                     self.measure.pings += 1;
11494:                     self.measure.ping_ns += spent;
11495:                     self.measure.ping_ns_max = self.measure.ping_ns_max.max(spent);
11496:                     match reply {
11497:                         Ok(()) => {
11498:                             self.live = Some((presses, Instant::now()));
11499:                             self.mark(
11500:                                 "reply",
11501:                                 u8::MAX,
11502:                                 json!({"frontier":presses,"moves":self.moves,"ns":spent}),
11503:                             );
11504:                             again = true;
11505:                         }
11506:                         Err(error) => {
11507:                             window.check()?;
11508:                             self.measure.withheld += 1;
11509:                             self.mark(
11510:                                 "reply_withheld",
11511:                                 u8::MAX,
11512:                                 json!({"frontier":presses,"reason":error.code,"ns":spent}),
11513:                             );
11514:                         }
11515:                     }
11516:                 }
11517:             }
11518:             // The next sample is due at the earliest maturity or original
11519:             // deadline still pending, so that an expiry is seen promptly.
11520:             let now = Instant::now();
11521:             let pending =
11522:                 |o: &&Ordinal| o.proof.is_none() && o.fault.is_none() && o.taint.is_none();
11523:             self.due = self
11524:                 .open
11525:                 .iter()
11526:                 .filter(|o| o.proof.is_none() && o.g.is_none())
11527:                 .filter_map(|o| o.dwell.maturity())
11528:                 .chain(self.open.iter().filter(pending).map(|o| o.end))
11529:                 .fold(now + TICK, Instant::min)
11530:                 .max(now);
11531:             Ok(again)
11532:         }
11533:     }
11534: }
11535: 
11536: struct StagedRasterClick<'a> {
11537:     point: (i16, i16),
11538:     receiver: Option<x11::Hit>,
11539:     geometry: Option<Vec<[i32; 5]>>,
11540:     probe: Option<x11::HoverQualification<'a>>,
11541:     until: Option<Instant>,
11542:     pending: Vec<Event>,
11543:     early: bool,
11544: }
11545: 
11546: impl<'a> StagedRasterClick<'a> {
11547:     fn start(
11548:         wake: &mut RasterWake<'_>,
11549:         point: (i16, i16),
11550:         receiver: Option<x11::Hit>,
11551:         mut probe: Option<x11::HoverQualification<'a>>,
11552:         run: Option<RunHover<'a>>,
11553:         moved: &Cell<bool>,
11554:     ) -> Result<Self> {
11555:         let geometry = receiver
11556:             .as_ref()
11557:             .map(|hit| hit.geometry(wake.x))
11558:             .transpose()?;
11559:         authority_live()?;
11560:         if let Some(run) = run {
11561:             run.window.check()?;
11562:         }
11563:         if let Some(hover) = &mut probe {
11564:             let run = run.ok_or_else(|| Fault::refuse("stale_probe"))?;
11565:             moved.set(true);
11566:             hover.move_pointer(run.motion, run.window)?;
11567:         } else {
11568:             require_child_room(RASTER_STABILITY)?;
11569:             if let Some(run) = run {
11570:                 require(
11571:                     Instant::now() + RASTER_STABILITY <= run.window.deadline(),
11572:                     "deadline",
11573:                 )?;
11574:             }
11575:             crate::ipc::proposal_input(|| {
11576:                 moved.set(true);
11577:                 if let Some(watch) = &mut wake.damage {
11578:                     watch.move_pointer(point)?;
11579:                     wake.moved = true;
11580:                 } else {
11581:                     x11::inject(wake.x, MOTION_NOTIFY_EVENT, 0, point)?;
11582:                 }
11583:                 Ok(())
11584:             })?;
11585:         }
11586:         Ok(Self {
11587:             point,
11588:             receiver,
11589:             geometry,
11590:             probe,
11591:             until: None,
11592:             pending: Vec::new(),
11593:             early: false,
11594:         })
11595:     }
11596: 
11597:     fn wait(
11598:         &mut self,
11599:         run: Option<RunHover<'a>>,
11600:         tail: Option<(&RasterProof, &mut HoverCapture<'_>)>,
11601:     ) -> Result<()> {
11602:         const TAIL_GAP: Duration = Duration::from_millis(25);
11603:         let first = self.until.is_none();
11604:         let controlled = crate::ipc::has_proposal_control();
11605:         let full_dwell = first && run.is_none() && !self.early && !controlled;
11606:         if full_dwell {
11607:             require_child_room(RASTER_STABILITY)?;
11608:             require(
11609:                 DEADLINE
11610:                     .get()
11611:                     .is_none_or(|d| Instant::now() + RASTER_STABILITY <= d.end()),
11612:                 CHILD_DEADLINE,
11613:             )?;
11614:         }
11615:         // Start the dwell after UngrabServer and flush. The nominal boundary
11616:         // also applies when an early qualification needs a fallback.
11617:         let until = *self
11618:             .until
11619:             .get_or_insert_with(|| Instant::now() + RASTER_STABILITY);
11620:         if let Some(run) = run {
11621:             run.window.check()?;
11622:             if first && self.probe.is_some() {
11623:                 self.early = timed("settle_wait", || {
11624:                     self.qualify_hover(run.terminal, run.motion, run.window)
11625:                 })?;
11626:             }
11627:         }
11628:         let sleep_until = |cutoff: Instant| -> Result<()> {
11629:             if let Some(run) = run {
11630:                 run.window.check()?;
11631:                 require(cutoff <= run.window.deadline(), "deadline")?;
11632:             }
11633:             require_child_room(cutoff.saturating_duration_since(Instant::now()))?;
11634:             require(
11635:                 DEADLINE.get().is_none_or(|d| cutoff <= d.end()),
11636:                 CHILD_DEADLINE,
11637:             )?;
11638:             while Instant::now() < cutoff {
11639:                 let mut remaining = cutoff.saturating_duration_since(Instant::now());
11640:                 if let Some(run) = run {
11641:                     run.window.check()?;
11642:                 }
11643:                 if controlled {
11644:                     crate::ipc::proposal_input(|| Ok(()))?;
11645:                 }
11646:                 if run.is_some() || controlled {
11647:                     remaining = remaining.min(Duration::from_millis(10));
11648:                 }
11649:                 authority_sleep(remaining)?;
11650:             }
11651:             Ok(())
11652:         };
11653:         if !self.early {
11654:             if let Some((proof, capture)) = tail.filter(|(proof, _)| {
11655:                 matches!(*proof.hover_tail.borrow(), RasterHoverTail::NotRequired)
11656:             }) {
11657:                 proof.hover_tail.replace(RasterHoverTail::Unavailable);
11658:                 if full_dwell {
11659:                     // Charge the full dwell as waiting time, excluding GetImage.
11660:                     authority_sleep(RASTER_STABILITY - TAIL_GAP)?;
11661:                 } else {
11662:                     sleep_until(until - TAIL_GAP)?;
11663:                 }
11664:                 let sample = capture();
11665:                 if full_dwell {
11666:                     authority_sleep(TAIL_GAP)?;
11667:                 } else {
11668:                     sleep_until(until.max(Instant::now() + TAIL_GAP))?;
11669:                 }
11670:                 if let Ok(rgb) = sample {
11671:                     proof.hover_tail.replace(RasterHoverTail::Sample(rgb));
11672:                 }
11673:             } else if full_dwell {
11674:                 authority_sleep(RASTER_STABILITY)?;
11675:             } else {
11676:                 sleep_until(until)?;
11677:             }
11678:         }
11679:         #[cfg(test)]
11680:         if let Some((event, outcome)) = tests::HOVER_WAIT_RESULT.take() {
11681:             self.pending.push(event);
11682:             return outcome;
11683:         }
11684:         if let Some(run) = run {
11685:             run.window.check()?;
11686:         }
11687:         crate::ipc::proposal_input(|| Ok(()))?;
11688:         authority_live()
11689:     }
11690: 
11691:     fn baseline_matches(&self, run: Option<RunHover<'_>>) -> Result<bool> {
11692:         match (&self.probe, run) {
11693:             (Some(probe), Some(run)) => probe.baseline_matches(run.window),
11694:             _ => Ok(false),
11695:         }
11696:     }
11697: }
11698: 
11699: impl<'a> HoverQualifier for StagedRasterClick<'a> {
11700:     type Target = HoverTerminal<'a>;
11701: 
11702:     fn qualify_hover(
11703:         &mut self,
11704:         terminal: &Self::Target,
11705:         motion: Stamp,
11706:         window: &StepWindow<'_>,
11707:     ) -> Result<bool> {
11708:         window.check()?;
11709:         let Some(probe) = &mut self.probe else {
11710:             return Ok(false);
11711:         };
11712:         let result = probe.qualify_hover(terminal, motion, window);
11713:         self.pending.append(&mut probe.take_pending());
11714:         // The terminal check may itself span off-point paint. Rejoin the
11715:         // entire drawable here and again with the proof crop under the grab.
11716:         Ok(result?
11717:             && probe.baseline_matches(window)?
11718:             && self.until.is_none_or(|until| Instant::now() < until))
11719:     }
11720: }
11721: 
11722: #[derive(Clone, Copy)]
11723: struct CaretRegion {
11724:     left: usize,
11725:     top: usize,
11726:     right: usize,
11727:     bottom: usize,
11728: }
11729: 
11730: impl CaretRegion {
11731:     fn bounded(self) -> bool {
11732:         let w = self.right - self.left;
11733:         let h = self.bottom - self.top;
11734:         w <= 16 && w <= h && h <= 40
11735:     }
11736: 
11737:     fn difference(before: &[u8], after: &[u8], width: usize) -> Option<Self> {
11738:         let stride = width.checked_mul(3)?;
11739:         if stride == 0 || before.len() != after.len() || !before.len().is_multiple_of(stride) {
11740:             return None;
11741:         }
11742:         let mut delta = Self {
11743:             left: width,
11744:             top: before.len() / stride,
11745:             right: 0,
11746:             bottom: 0,
11747:         };
11748:         let mut count = 0;
11749:         for (index, (a, b)) in before
11750:             .as_chunks::<3>()
11751:             .0
11752:             .iter()
11753:             .zip(after.as_chunks::<3>().0)
11754:             .enumerate()
11755:         {
11756:             if a != b {
11757:                 let (x, y) = (index % width, index / width);
11758:                 delta.left = delta.left.min(x);
11759:                 delta.top = delta.top.min(y);
11760:                 delta.right = delta.right.max(x + 1);
11761:                 delta.bottom = delta.bottom.max(y + 1);
11762:                 count += 1;
11763:             }
11764:         }
11765:         (count > 0
11766:             && delta.bounded()
11767:             && count == (delta.right - delta.left) * (delta.bottom - delta.top))
11768:             .then_some(delta)
11769:     }
11770: 
11771:     fn union(self, other: Self) -> Self {
11772:         Self {
11773:             left: self.left.min(other.left),
11774:             top: self.top.min(other.top),
11775:             right: self.right.max(other.right),
11776:             bottom: self.bottom.max(other.bottom),
11777:         }
11778:     }
11779: 
11780:     fn contains(self, col: usize, row: usize) -> bool {
11781:         (self.left..self.right).contains(&col) && (self.top..self.bottom).contains(&row)
11782:     }
11783: 
11784:     fn witness(self, rgb: &[u8], width: usize) -> Value {
11785:         let mut content = rgb.to_vec();
11786:         for row in self.top..self.bottom {
11787:             content[(row * width + self.left) * 3..(row * width + self.right) * 3].fill(0);
11788:         }
11789:         json!({
11790:             "box": [self.left, self.top, self.right - self.left, self.bottom - self.top],
11791:             "content_sha256": frame::digest(&content),
11792:         })
11793:     }
11794: }
11795: 
11796: /// One comparison policy for both qualifying a change and comparing samples.
11797: /// The live proof always uses the unmasked default. A shadow comparison can
11798: /// exclude pixels, but cannot change the crop, its digests or its coverage.
11799: #[derive(Clone, Copy, Default)]
11800: pub struct RasterComparator<'a> {
11801:     mask: Option<(usize, &'a [bool])>,
11802: }
11803: 
11804: impl<'a> RasterComparator<'a> {
```
