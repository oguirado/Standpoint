# src/run_grounding.rs, lines 901 to 1747, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/run_grounding.rs

```text
901:     fn check_text_guard(&self, live: Plane<'_>) -> Result<()> {
902:         let (cell, region) = (self.cell.area, self.region);
903:         require(
904:             contains(live.area, cell) && contains(cell, region),
905:             "outside_frame",
906:         )?;
907:         let expected = Plane::new(cell, &self.cell.expected)?;
908:         let left = (region.x - cell.x) as usize * 3;
909:         let right = left + region.w as usize * 3;
910:         for y in cell.y..cell.y + cell.h {
911:             let before = expected.row(cell.x, y, cell.w);
912:             let now = live.row(cell.x, y, cell.w);
913:             let same = if (region.y..region.y + region.h).contains(&y) {
914:                 before[..left] == now[..left] && before[right..] == now[right..]
915:             } else {
916:                 before == now
917:             };
918:             require(same, "stale_region")?;
919:         }
920:         Ok(())
921:     }
922: }
923: 
924: struct Scope {
925:     drawable: Witness,
926:     focus: u32,
927:     program: Option<(u64, u64)>,
928:     document: Option<(OwnedDocument, u64)>,
929: }
930: 
931: impl Scope {
932:     fn read(b: &Binding, id: &str) -> Result<Self> {
933:         let document = b
934:             .owned_browser
935:             .as_ref()
936:             .map(|browser| {
937:                 let at = browser
938:                     .publication
939:                     .as_ref()
940:                     .filter(|at| at.frame == id)
941:                     .ok_or_else(|| Fault::refuse("stale_frame"))?;
942:                 require(
943:                     at.world_revision == browser.port.owned_world_revision(),
944:                     "rotated_document",
945:                 )?;
946:                 require(
947:                     at.dialog.is_none() && at.document.handoff_eligible(),
948:                     "stale_browser_target",
949:                 )?;
950:                 Ok::<_, Fault>((at.document.clone(), at.world_revision))
951:             })
952:             .transpose()?;
953:         Ok(Self {
954:             drawable: b.w.clone(),
955:             focus: x11::focus(&b.x, b.w.xid)?,
956:             program: b.program.as_ref().map(|p| p.focus),
957:             document,
958:         })
959:     }
960: 
961:     fn check(&self, b: &Binding, id: &str) -> Result<()> {
962:         let live = Self::read(b, id)?;
963:         require(live.drawable == self.drawable, "stale_geometry")?;
964:         require(
965:             live.focus == self.focus && live.program == self.program,
966:             "stale_focus",
967:         )?;
968:         require(live.document == self.document, "rotated_document")
969:     }
970: }
971: 
972: // Anchor a pixel-only click near the checked release, before paint first seen
973: // later in the dwell could supply the effect.
974: fn publication<'a>(b: &'a Binding, id: &str) -> Result<&'a VisualPublication> {
975:     b.holder.ai()?;
976:     require(!b.uncertain, "delivery_uncertain")?;
977:     require(
978:         b.owned.is_some()
979:             && !b.retired
980:             && b.activation.is_none()
981:             && b.profile.is_none()
982:             && b.provider.is_none()
983:             && (b.program.is_some() || b.owned_browser.is_some()),
984:         "stale_target",
985:     )?;
986:     let value = b
987:         .visual
988:         .as_ref()
989:         .and_then(|v| v.publication.as_ref())
990:         .ok_or_else(|| Fault::refuse("stale_frame"))?;
991:     let f = &value.0;
992:     require(
993:         b.credits.contains(id)
994:             && b.credits.len() <= 2
995:             && b.grant
996:                 .as_ref()
997:                 .is_some_and(|(issued, at)| issued == id && *at == (b.geometry, b.control))
998:             && f.frame_id == id
999:             && f.sequence == b.sequence
1000:             && (f.geometry_epoch, f.control_epoch) == (b.geometry, b.control)
1001:             && (f.pid, f.start_time, f.xid, f.width, f.height)
1002:                 == (b.w.pid, b.w.start_time, b.w.xid, b.w.width, b.w.height)
1003:             && f.guest.is_none(),
1004:         "stale_frame",
1005:     )?;
1006:     f.verify(&f.session, value.1.len())?;
1007:     Ok(value)
1008: }
1009: 
1010: struct Pending {
1011:     pin: Pin,
1012:     proposal: Option<String>,
1013:     visual_effect: Option<Rect>,
1014:     stimulus: Option<(Rect, Rect)>,
1015:     semantic: Option<Transition>,
1016: }
1017: 
1018: /// One writer, one current credit. A successfully rejoined J is held pending
1019: /// the journal's terminal barrier. Only committed() can authorize another step.
1020: /// Dropping the writer also retires a capture on cancellation or unwind.
1021: pub(super) struct Grounding<'b> {
1022:     pub(super) binding: &'b mut Binding,
1023:     original: Option<VisualPublication>,
1024:     scope: Scope,
1025:     held: Option<String>,
1026:     last: (String, u64),
1027:     control: u64,
1028:     ready: bool,
1029:     pending: Option<Pending>,
1030:     targets: Targets,
1031:     plan: Option<(String, String)>,
1032:     stimuli: Vec<(Rect, Rect)>,
1033:     visual_effects: Vec<Rect>,
1034:     index: u8,
1035:     trace: Trace,
1036: }
1037: 
1038: impl Drop for Grounding<'_> {
1039:     fn drop(&mut self) {
1040:         self.binding.dead.search.take();
1041:         #[cfg(test)]
1042:         overlap::Lane::disarm(self.binding);
1043:         self.retire();
1044:     }
1045: }
1046: 
1047: impl Grounding<'_> {
1048:     // Keep an unused observation entirely in place. The first valid
1049:     // locator moves it out just before replacing its grant and credit.
1050:     fn reference(&self) -> Result<&VisualPublication> {
1051:         match &self.original {
1052:             Some(p) => Ok(p),
1053:             None => publication(self.binding, &self.last.0),
1054:         }
1055:     }
1056: 
1057:     fn retire(&mut self) {
1058:         if let Some(id) = self.held.take() {
1059:             let b = &mut self.binding;
1060:             if b.grant.as_ref().is_some_and(|(frame, _)| frame == &id) {
1061:                 b.grant.take();
1062:             }
1063:             // A successful private press already returned its credit.
1064:             if b.credits.contains(&id) {
1065:                 b.credits.remove(&id);
1066:             }
1067:             if let Some(v) = b.visual.as_mut()
1068:                 && v.publication.as_ref().is_some_and(|p| p.0.frame_id == id)
1069:             {
1070:                 v.publication.take();
1071:             }
1072:         }
1073:     }
1074: 
1075:     fn live(&self) -> Result<&VisualPublication> {
1076:         let id = self
1077:             .held
1078:             .as_deref()
1079:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
1080:         let current = publication(self.binding, id)?;
1081:         let f = &current.0;
1082:         let original = &self.reference()?.0;
1083:         require(
1084:             f.session == original.session
1085:                 && f.host == original.host
1086:                 && f.geometry_epoch == original.geometry_epoch
1087:                 && f.control_epoch == self.control
1088:                 && (f.depth, f.bpp, f.stride) == (original.depth, original.bpp, original.stride)
1089:                 && f.frame_id == self.last.0
1090:                 && f.sequence == self.last.1,
1091:             "stale_frame",
1092:         )?;
1093:         Ok(current)
1094:     }
1095: 
1096:     fn visual_live(&self) -> Result<&VisualPublication> {
1097:         let current = self.live()?;
1098:         if let Some(browser) = &self.binding.owned_browser {
1099:             let at = browser
1100:                 .publication
1101:                 .as_ref()
1102:                 .filter(|at| at.frame == current.0.frame_id)
1103:                 .ok_or_else(|| Fault::refuse("stale_frame"))?;
1104:             require(at.popups.is_empty(), "stale_browser_target")?;
1105:         }
1106:         Ok(current)
1107:     }
1108: 
1109:     fn validate(&mut self, window: &StepWindow<'_>) -> Result<()> {
1110:         window.check()?;
1111:         self.binding.refresh()?;
1112:         let (f, _, _) = self.live()?;
1113:         self.scope.check(self.binding, &f.frame_id)?;
1114:         window.check()
1115:     }
1116: 
1117:     fn capture(&mut self, window: &StepWindow<'_>) -> Result<()> {
1118:         self.retire();
1119:         window.check()?;
1120:         let b = &mut self.binding;
1121:         b.holder.ai()?;
1122:         require(!b.uncertain, "delivery_uncertain")?;
1123:         self.trace.full += 1;
1124:         let original = self
1125:             .original
1126:             .as_ref()
1127:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
1128:         let result = b.capture(&original.0.session, &original.0.host);
1129:         if result.is_err() {
1130:             // A failed sample may have minted a grant before publication.
1131:             b.grant.take();
1132:         }
1133:         let (meta, _) = result?;
1134:         let id = meta["frame_id"]
1135:             .as_str()
1136:             .ok_or_else(|| Fault::refuse("invalid_frame"))?;
1137:         self.held = Some(id.to_owned());
1138:         let next = publication(b, id)?;
1139:         require(
1140:             id != self.last.0 && next.0.sequence > self.last.1,
1141:             "stale_frame",
1142:         )?;
1143:         self.last = (id.to_owned(), next.0.sequence);
1144:         self.validate(window)
1145:     }
1146: 
1147:     fn start(&mut self, window: &StepWindow<'_>, fresh: bool) -> Result<()> {
1148:         require(std::mem::take(&mut self.ready), "run_stopped")?;
1149:         if self.original.is_none() {
1150:             window.check()?;
1151:             let b = &mut self.binding;
1152:             b.refresh()?;
1153:             let id = &self.last.0;
1154:             let frame = &publication(b, id)?.0;
1155:             require(
1156:                 frame.sequence == self.last.1 && frame.control_epoch == self.control,
1157:                 "stale_frame",
1158:             )?;
1159:             self.scope.check(b, id)?;
1160:             window.check()?;
1161:             release(&mut b.credits, id)?;
1162:             b.grant.take();
1163:             self.original = b.visual.as_mut().and_then(|v| v.publication.take());
1164:         }
1165:         if self.held.is_some() {
1166:             self.validate(window)?;
1167:             if !fresh {
1168:                 self.trace.reused += 1;
1169:                 return Ok(());
1170:             }
1171:         }
1172:         self.capture(window)
1173:     }
1174: }
1175: 
1176: // Entry points for the private step executor, before its public transport is wired.
1177: #[allow(dead_code, reason = "private run executor seam")]
1178: impl<'b> Grounding<'b> {
1179:     pub(super) fn begin(
1180:         binding: &'b mut Binding,
1181:         id: &str,
1182:         window: &StepWindow<'_>,
1183:     ) -> Result<Self> {
1184:         window.check()?;
1185:         binding.holder.ai()?;
1186:         binding.refresh()?;
1187:         let (f, pixels, _) = publication(binding, id)?;
1188:         require(frame::digest(pixels) == f.sha256, "invalid_frame")?;
1189:         let scope = Scope::read(binding, id)?;
1190:         let targets = Targets::issued(binding, id)?;
1191:         window.check()?;
1192:         let (sequence, control) = (f.sequence, f.control_epoch);
1193:         Ok(Self {
1194:             binding,
1195:             last: (id.to_owned(), sequence),
1196:             control,
1197:             original: None,
1198:             scope,
1199:             held: None,
1200:             ready: true,
1201:             pending: None,
1202:             targets,
1203:             plan: None,
1204:             stimuli: Vec::new(),
1205:             visual_effects: Vec::new(),
1206:             index: 0,
1207:             trace: Trace::default(),
1208:         })
1209:     }
1210: 
1211:     pub(super) fn frame(&self) -> Result<&Frame> {
1212:         Ok(&self.live()?.0)
1213:     }
1214: 
1215:     pub(super) fn trace(&self) -> Trace {
1216:         self.trace
1217:     }
1218: 
1219:     pub(super) fn visual<'s>(
1220:         &mut self,
1221:         step: &'s Step,
1222:         window: &StepWindow<'_>,
1223:     ) -> Result<VisualGuard<'s>> {
1224:         let start = Instant::now();
1225:         let result = with_child_deadline(window.deadline(), || {
1226:             window.check()?;
1227:             self.resolve_visual(step, window, start)
1228:         });
1229:         self.binding.dead.search.take();
1230:         self.trace.successor_ns = ns(start);
1231:         if result.is_err() {
1232:             self.ready = false;
1233:             self.retire();
1234:         }
1235:         result
1236:     }
1237: 
1238:     fn resolve_visual<'s>(
1239:         &mut self,
1240:         step: &'s Step,
1241:         window: &StepWindow<'_>,
1242:         start: Instant,
1243:     ) -> Result<VisualGuard<'s>> {
1244:         require(self.ready, "run_stopped")?;
1245:         let (Some(locator), Some(Expect::Region { r#box: effect })) = (&step.target, &step.expect)
1246:         else {
1247:             return Err(Fault::refuse("invalid_input_step"));
1248:         };
1249:         if self.held.is_some() {
1250:             self.live()?;
1251:         }
1252:         let original = self.reference()?;
1253:         let area = extent(original.0.width, original.0.height);
1254:         require(contains(area, *effect), "outside_frame")?;
1255:         let (point, region, matched, receiver) = match locator {
1256:             Locator::Point { x, y } => {
1257:                 require(*x < area.w && *y < area.h, "outside_frame")?;
1258:                 let point = (*x as u16, *y as u16);
1259:                 // Refuse an already covered point before replacing the
1260:                 // original publication. Pin the path across capture too:
1261:                 // an input-only child need not change any guard pixels.
1262:                 let receiver = Receiver::read(self.binding, point)?;
1263:                 self.start(window, false)?;
1264:                 (point, *effect, None, receiver)
1265:             }
1266:             Locator::Match { await_ms, .. } => {
1267:                 require(*await_ms <= step.timeout_ms, "invalid_match")?;
1268:                 let template = Template::new(Plane::new(area, &original.1)?, locator)?;
1269:                 let cutoff = window.deadline().min(start + template.wait);
1270:                 let found =
1271:                     with_child_deadline(cutoff, || self.await_match(&template, window, cutoff))?;
1272:                 let (point, region) = template.resolve(found, *effect)?;
1273:                 let receiver = Receiver::read(self.binding, point)?;
1274:                 (point, region, Some((template, found)), receiver)
1275:             }
1276:             _ => return Err(Fault::refuse("unsupported_target")),
1277:         };
1278:         let current = self.visual_live()?;
1279:         let (cell, anchor) = visual_cells(
1280:             self.reference()?,
1281:             current,
1282:             &self.visual_effects,
1283:             step,
1284:             point,
1285:             region,
1286:         )?;
1287:         let pin = Pin::new(&current.0, step, window)?;
1288:         if self.binding.owned_browser.is_some() {
1289:             self.binding.browser_observe(&pin.frame)?;
1290:             self.trace.field_reads += 1;
1291:         }
1292:         let guard = VisualGuard {
1293:             pin,
1294:             point,
1295:             region,
1296:             action: &step.action,
1297:             receiver,
1298:             cell,
1299:             anchor,
1300:             matched,
1301:             caret: Cell::new(None),
1302:             full: Cell::new(0),
1303:             narrow: Cell::new(0),
1304:         };
1305:         self.validate(window)?;
1306:         Ok(guard)
1307:     }
1308: 
1309:     fn await_match(
1310:         &mut self,
1311:         template: &Template,
1312:         window: &StepWindow<'_>,
1313:         cutoff: Instant,
1314:     ) -> Result<Rect> {
1315:         // Two different reference rectangles can describe the same stimulus.
1316:         // Its identity is the exact crop, independent of the requested offset.
1317:         let original = Plane::new(template.frame, &self.reference()?.1)?;
1318:         let mut previous = None;
1319:         for &(source, hit) in self.stimuli.iter().rev() {
1320:             if (source.w, source.h) == (template.source.w, template.source.h)
1321:                 && template.exact_at(original, source)?
1322:             {
1323:                 previous = Some(hit);
1324:                 break;
1325:             }
1326:         }
1327:         // A committed J can witness disappearance before the next await.
1328:         // It cannot itself select a match: always scan a new capture below.
1329:         if let Some(hit) = previous
1330:             && !template.exact_at(Plane::new(template.frame, &self.visual_live()?.1)?, hit)?
1331:         {
1332:             previous = None;
1333:         }
1334:         self.binding.dead.search = SearchDamage::arm(&self.binding.x, self.binding.w.xid)?;
1335:         let mut pause = Duration::from_millis(1);
1336:         self.start(window, true)?;
1337:         loop {
1338:             let dirty = self
1339:                 .binding
1340:                 .dead
1341:                 .search
1342:                 .as_mut()
1343:                 .and_then(|d| d.dirty.take());
1344:             self.trace.damage_hints += u32::from(dirty.is_some());
1345:             let pixels = Plane::new(template.frame, &self.visual_live()?.1)?;
1346:             let found = template.find(pixels, dirty, cutoff)?;
1347:             // A new search can exclude the old position while including
1348:             // a stationary copy. Check the original hit on the full frame.
1349:             if let Some(old) = previous
1350:                 && !template.exact_at(pixels, old)?
1351:             {
1352:                 previous = None;
1353:             }
1354:             window.check()?;
1355:             require(Instant::now() < cutoff, "match_timeout")?;
1356:             if let Some(hit) = found
1357:                 && previous.is_none()
1358:             {
1359:                 return Ok(hit);
1360:             }
1361:             self.retire();
1362:             let remaining = cutoff.saturating_duration_since(Instant::now());
1363:             require(!remaining.is_zero(), "match_timeout")?;
1364:             timed("settle_wait", || std::thread::sleep(pause.min(remaining)));
1365:             window.check()?;
1366:             require(Instant::now() < cutoff, "match_timeout")?;
1367:             pause = (pause * 2).min(Duration::from_millis(8));
1368:             self.capture(window)?;
1369:         }
1370:     }
1371: 
1372:     /// Use inside Run::step, after intent. Keep the existing staged motion,
1373:     /// native ACK, two baselines, dwell and provider checks. The independent
1374:     /// final capture is taken with Visual restored, not from F or G metadata.
1375:     pub(super) fn execute_visual(
1376:         &mut self,
1377:         guard: VisualGuard<'_>,
1378:         p: &Proposal,
1379:         record: &mut Value,
1380:         hover: RunHover<'_>,
1381:     ) -> Result<()> {
1382:         let result = with_child_deadline(hover.window.deadline(), || {
1383:             self.validate(hover.window)?;
1384:             require(
1385:                 record["dispatch_count"] == 0
1386:                     && record["effect"].is_null()
1387:                     && record["ack"].is_null(),
1388:                 "stale_record",
1389:             )?;
1390:             guard.pin.check(self.frame()?, hover.window)?;
1391:             guard.admits(p)?;
1392:             require(
1393:                 self.binding.visual.as_ref().is_some_and(|v| v.run == p.run),
1394:                 "stale_target",
1395:             )?;
1396:             let mut visual = self
1397:                 .binding
1398:                 .visual
1399:                 .take()
1400:                 .ok_or_else(|| Fault::refuse("stale_frame"))?;
1401:             let result =
1402:                 visual.execute_grounded(self.binding, p, record, None, Some(hover), Some(&guard));
1403:             self.binding.visual = Some(visual);
1404:             self.trace.full += guard.full.get();
1405:             self.trace.narrow += guard.narrow.get();
1406:             result?;
1407:             let effect = &record["effect"];
1408:             require(
1409:                 record["dispatch_count"] == 1
1410:                     && effect["region_changed"] == true
1411:                     && record["status"] != "unproved",
1412:                 "region_change_unproved",
1413:             )?;
1414:             let mature: Frame = serde_json::from_value(effect["after"].clone())?;
1415:             let anchor = effect["after_region_frame_id"]
1416:                 .as_str()
1417:                 .ok_or_else(|| Fault::refuse("unjoined_effect"))?;
1418:             let before = &self
1419:                 .binding
1420:                 .visual
1421:                 .as_ref()
1422:                 .and_then(|v| v.publication.as_ref())
1423:                 .ok_or_else(|| Fault::refuse("stale_frame"))?
1424:                 .0;
1425:             require(
1426:                 joined(before, &mature, &record["ack"])
1427:                     && anchor != before.frame_id
1428:                     && anchor != mature.frame_id,
1429:                 "unjoined_effect",
1430:             )?;
1431:             self.control = mature.control_epoch;
1432:             self.last = (mature.frame_id.clone(), mature.sequence);
1433:             #[cfg(test)]
1434:             tests::interpose(&tests::BEFORE_RUN_FINAL);
1435:             self.capture(hover.window)?;
1436:             let (j, rgb, _) = self.visual_live()?;
1437:             let crop = RasterProof::crop(j, rgb, tuple(guard.region))?;
1438:             if let Some(expected) = effect["perimeter_sha256"].as_str() {
1439:                 let area = extent(j.width, j.height);
1440:                 require(
1441:                     expected
1442:                         == perimeter(
1443:                             Plane::new(area, rgb)?,
1444:                             padded(guard.region, area, 1),
1445:                             guard.region,
1446:                         ),
1447:                     "unjoined_effect",
1448:                 )?;
1449:             }
1450:             require(
1451:                 j.frame_id != anchor
1452:                     && j.frame_id != guard.pin.frame
1453:                     && guard.confirms(effect, &crop)
1454:                     && effect["region"] == serde_json::to_value(guard.region)?,
1455:                 "unjoined_effect",
1456:             )?;
1457:             self.validate(hover.window)?;
1458:             self.pending = Some(Pending {
1459:                 pin: guard.pin,
1460:                 proposal: Some(p.proposal_id.clone()),
1461:                 visual_effect: Some(guard.region),
1462:                 semantic: None,
1463:                 stimulus: guard.matched.map(|(t, at)| (t.source, at)),
1464:             });
1465:             Ok(())
1466:         });
1467:         if result.is_err() {
1468:             self.retire();
1469:         }
1470:         result
1471:     }
1472: 
1473:     /// Pass the result of the terminal barrier directly. A failure cannot
1474:     /// re-issue either the input frame or the pending final publication.
1475:     pub(super) fn committed(
1476:         &mut self,
1477:         result: Result<&Receipt>,
1478:         window: &StepWindow<'_>,
1479:     ) -> Result<()> {
1480:         let pending = self.pending.take();
1481:         let checked = (|| {
1482:             let r = result?;
1483:             let pending = pending.ok_or_else(|| Fault::refuse("run_stopped"))?;
1484:             let pin = pending.pin;
1485:             window.check()?;
1486:             r.encode()?;
1487:             let f = self.frame()?;
1488:             let expected = if pending.proposal.is_some() {
1489:                 StepStatus::Settled
1490:             } else {
1491:                 StepStatus::Passed
1492:             };
1493:             require(
1494:                 r.status == expected
1495:                     && r.index == self.index
1496:                     && self.plan.as_ref().is_none_or(|(digest, policy)| {
1497:                         *digest == r.plan_digest && *policy == r.evidence_policy
1498:                     })
1499:                     && r.proposal_id == pending.proposal
1500:                     && r.action_digest == pin.action
1501:                     && r.expectation_digest == pin.expectation
1502:                     && r.epoch == [pin.epoch, f.control_epoch]
1503:                     && r.sequence == [pin.sequence, f.sequence]
1504:                     && window.deadline() == pin.end,
1505:                 "receipt_mismatch",
1506:             )?;
1507:             self.validate(window)?;
1508:             self.plan
1509:                 .get_or_insert_with(|| (r.plan_digest.clone(), r.evidence_policy.clone()));
1510:             if let Some(stimulus) = pending.stimulus {
1511:                 self.stimuli.push(stimulus);
1512:             }
1513:             if let Some(region) = pending.visual_effect {
1514:                 self.visual_effects.push(region);
1515:             }
1516:             self.targets.commit(self.index, pending.semantic);
1517:             self.index = self
1518:                 .index
1519:                 .checked_add(1)
1520:                 .ok_or_else(|| Fault::refuse("invalid_step_index"))?;
1521:             self.ready = true;
1522:             Ok(())
1523:         })();
1524:         if checked.is_err() {
1525:             self.ready = false;
1526:             self.retire();
1527:         }
1528:         checked
1529:     }
1530: }
1531: 
1532: // Isolated Lab builds only. The lane splits execute_visual after its checked
1533: // ACK. Nothing here hands a frame to a successor: every later input still
1534: // grounds on a fresh publication taken after the previous ACK.
1535: #[cfg(test)]
1536: impl Grounding<'_> {
1537:     /// A fresh publication and grant after the previous ACK. Use it before
1538:     /// each lane input and before returning to the serial route.
1539:     pub(super) fn reground(&mut self, window: &StepWindow<'_>) -> Result<()> {
1540:         self.pending = None;
1541:         self.ready = true;
1542:         if self.original.is_none() {
1543:             // No locator has displaced the initial publication: a first step
1544:             // refused before start() left it in place with its grant and
1545:             // credit. It still grounds the first input, and the serial
1546:             // route reports that step's own refusal.
1547:             return Ok(());
1548:         }
1549:         let result = with_child_deadline(window.deadline(), || self.capture(window));
1550:         if result.is_err() {
1551:             self.ready = false;
1552:             self.retire();
1553:         }
1554:         result
1555:     }
1556: 
1557:     /// The whole-window bytes of the publication the next input will use.
1558:     pub(super) fn sample(&self) -> Result<(&Frame, &[u8])> {
1559:         let (f, rgb, _) = self.live()?;
1560:         Ok((f, rgb))
1561:     }
1562: 
1563:     /// The dispatch half of execute_visual: the same pin, admission, staged
1564:     /// motion and final guards under the grab, ending at the checked ACK.
1565:     /// `strict` also requires erratum 2 before the press. The spent
1566:     /// publication is retired whatever the outcome.
1567:     pub(super) fn dispatch_visual(
1568:         &mut self,
1569:         guard: &VisualGuard<'_>,
1570:         p: &Proposal,
1571:         record: &mut Value,
1572:         hover: RunHover<'_>,
1573:         strict: bool,
1574:     ) -> Result<(overlap::Sent, bool)> {
1575:         let result = with_child_deadline(hover.window.deadline(), || {
1576:             self.validate(hover.window)?;
1577:             require(
1578:                 record["dispatch_count"] == 0
1579:                     && record["effect"].is_null()
1580:                     && record["ack"].is_null(),
1581:                 "stale_record",
1582:             )?;
1583:             guard.pin.check(self.frame()?, hover.window)?;
1584:             guard.admits(p)?;
1585:             require(
1586:                 self.binding.visual.as_ref().is_some_and(|v| v.run == p.run),
1587:                 "stale_target",
1588:             )?;
1589:             let mut visual = self
1590:                 .binding
1591:                 .visual
1592:                 .take()
1593:                 .ok_or_else(|| Fault::refuse("stale_frame"))?;
1594:             self.binding.dead.overlap = Some(Box::new(overlap::Detach {
1595:                 strict,
1596:                 ..Default::default()
1597:             }));
1598:             let result =
1599:                 visual.execute_grounded(self.binding, p, record, None, Some(hover), Some(guard));
1600:             self.binding.visual = Some(visual);
1601:             let detached = self.binding.dead.overlap.take();
1602:             self.trace.full += guard.full.get();
1603:             self.trace.narrow += guard.narrow.get();
1604:             result?;
1605:             let detached = detached.ok_or_else(|| Fault::refuse("unjoined_effect"))?;
1606:             let clean = detached.hover_clean == Some(true);
1607:             let sent = detached
1608:                 .sent
1609:                 .ok_or_else(|| Fault::refuse("unjoined_effect"))?;
1610:             require(record["dispatch_count"] == 1, "unjoined_effect")?;
1611:             Ok((sent, clean))
1612:         });
1613:         // Whether this publication was spent or refused, it grounds nothing
1614:         // else. The writer's own acknowledged input is the only epoch change.
1615:         self.control = self.binding.control;
1616:         self.ready = false;
1617:         self.retire();
1618:         result
1619:     }
1620: 
1621:     /// Bookkeeping of a published lane ordinal, as committed() does it.
1622:     pub(super) fn overlapped_commit(&mut self, region: Rect) -> Result<()> {
1623:         self.visual_effects.push(region);
1624:         self.targets.commit(self.index, None);
1625:         self.index = self
1626:             .index
1627:             .checked_add(1)
1628:             .ok_or_else(|| Fault::refuse("invalid_step_index"))?;
1629:         Ok(())
1630:     }
1631: }
1632: 
1633: // AT-SPI relations are scoped to one complete, authenticated walk. A parent
1634: // edge is a child-list edge (reproved by Reader::read with the chosen target).
1635: // Label/controller links are explicit GetRelationSet edges in either direction.
1636: #[derive(Clone, Debug)]
1637: pub(super) struct AxEdge {
1638:     pub object: String,
1639:     pub kind: RelationType,
1640:     pub application: String,
1641:     pub other: String,
1642: }
1643: 
1644: pub(super) fn ax_target(c: &ax::Control) -> ax::Target {
1645:     ax::Target {
1646:         object: c.object.clone(),
1647:         role: c.role,
1648:         name: c.name.clone(),
1649:         bounds: c.bounds,
1650:     }
1651: }
1652: 
1653: fn same_window(a: &ax::Walk, b: &ax::Walk) -> bool {
1654:     a.registry == b.registry && a.application == b.application && a.window == b.window
1655: }
1656: 
1657: fn unique<T>(mut rows: impl Iterator<Item = T>, missing: &str) -> Result<T> {
1658:     let first = rows.next().ok_or_else(|| Fault::refuse(missing))?;
1659:     require(rows.next().is_none(), "ambiguous_target")?;
1660:     Ok(first)
1661: }
1662: 
1663: pub(super) fn ax_relation(
1664:     walk: &ax::Walk,
1665:     anchor: &ax::Target,
1666:     relation: &Relation,
1667:     edges: &[AxEdge],
1668:     transition: Option<&(ax::Walk, ax::Walk)>,
1669: ) -> Result<ax::Target> {
1670:     const ABSENT: &str = "relation_unproved";
1671:     let source = walk.control(anchor)?;
1672:     let candidate = match relation {
1673:         Relation::Child { role, name, .. } => unique(
1674:             walk.controls.iter().filter(|c| {
1675:                 c.parent == source.object
1676:                     && c.name == *name
1677:                     && Role::try_from(c.role)
1678:                         .ok()
1679:                         .and_then(raster_ax::control_role)
1680:                         == Some(role.as_str())
1681:             }),
1682:             ABSENT,
1683:         )?,
1684:         Relation::ControlledBy { .. } | Relation::LabelledBy { .. } => {
1685:             let (incoming, outgoing) = if matches!(relation, Relation::ControlledBy { .. }) {
1686:                 (RelationType::ControlledBy, RelationType::ControllerFor)
1687:             } else {
1688:                 (RelationType::LabelledBy, RelationType::LabelFor)
1689:             };
1690:             let mut candidates = HashSet::new();
1691:             for e in edges {
1692:                 require(e.application == walk.application, "ax_app_changed")?;
1693:                 if e.kind == incoming && e.other == source.object {
1694:                     candidates.insert(e.object.as_str());
1695:                 } else if e.kind == outgoing && e.object == source.object {
1696:                     candidates.insert(e.other.as_str());
1697:                 }
1698:             }
1699:             let object = unique(candidates.into_iter(), ABSENT)?;
1700:             unique(walk.controls.iter().filter(|c| c.object == object), ABSENT)?
1701:         }
1702:         Relation::FocusSuccessor { .. } => {
1703:             let (before, after) = transition.ok_or_else(|| Fault::refuse(ABSENT))?;
1704:             let ([from], [to]) = (before.focus.as_slice(), walk.focus.as_slice()) else {
1705:                 return Err(Fault::refuse(ABSENT));
1706:             };
1707:             require(
1708:                 same_window(walk, before)
1709:                     && same_window(walk, after)
1710:                     && from == &source.object
1711:                     && before.focus != after.focus
1712:                     && after.focus == walk.focus
1713:                     && before
1714:                         .control(anchor)
1715:                         .is_ok_and(|c| c.parent == source.parent)
1716:                     && after
1717:                         .control(anchor)
1718:                         .is_ok_and(|c| c.parent == source.parent),
1719:                 ABSENT,
1720:             )?;
1721:             let child = unique(walk.controls.iter().filter(|c| &c.object == to), ABSENT)?;
1722:             require(
1723:                 after
1724:                     .control(&ax_target(child))
1725:                     .is_ok_and(|c| c.parent == child.parent),
1726:                 ABSENT,
1727:             )?;
1728:             child
1729:         }
1730:     };
1731:     require(source.object != candidate.object, ABSENT)?;
1732:     let target = ax_target(candidate);
1733:     walk.control(&target)?;
1734:     Ok(target)
1735: }
1736: 
1737: // Context names are distinct from the freshly issued transport IDs. Browser
1738: // names are the original publication's salted backend IDs. AX names resolve
1739: // to the actual object, role, name and box, never to a later list index.
1740: #[derive(Clone, PartialEq)]
1741: enum Key {
1742:     Field(String),
1743:     Control(ax::Target),
1744:     Editor(String),
1745: }
1746: 
1747: #[derive(Clone, PartialEq)]
```
