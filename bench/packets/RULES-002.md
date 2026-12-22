# src/authority.rs, lines 1023 to 1863, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
1023: fn transient_value(x: &X, id: u32) -> Result<TransientValue> {
1024:     match x11::transient(x, id) {
1025:         Ok(parent) => Ok(TransientValue::Parent(parent)),
1026:         Err(e) if e.code == "invalid_transient" => Ok(TransientValue::Malformed),
1027:         Err(e) => Err(e),
1028:     }
1029: }
1030: 
1031: struct WindowState {
1032:     geometry: (i16, i16, u16, u16, u16),
1033:     transient_for: TransientValue,
1034: }
1035: 
1036: #[derive(Default)]
1037: struct WatchedWindows {
1038:     main_lost: bool,
1039:     transient: Option<Watch>,
1040:     observed: HashMap<u32, WindowState>,
1041:     program: Option<ProgramWindows>,
1042:     /// The startup dialog of the next `enroll_program`.
1043:     startup: Option<StartupDialog>,
1044:     /// Active Program drawable and deferred normal departures into its descendants.
1045:     child_focus: Option<(u32, u8)>,
1046:     /// Also observe events consumed by refresh and publication during settlement.
1047:     raster: Option<RasterFence>,
1048:     // Private to one grounded step. Loss of evidence drops only the observer.
1049:     raster_trial: Option<Box<RasterTrial>>,
1050:     #[cfg(test)]
1051:     raster_extra: Option<RasterObservation>,
1052:     #[cfg(test)]
1053:     canvas: Option<Box<x11::canvas::Canvas>>,
1054:     #[cfg(test)]
1055:     canvas_step: Option<(String, u8)>,
1056:     // Lab opt-in for one admitted plan digest, the detached dispatch of one
1057:     // overlapped ordinal and the lane's ordered whole-drawable evidence.
1058:     #[cfg(test)]
1059:     overlap_select: Option<(String, u8)>,
1060:     #[cfg(test)]
1061:     overlap: Option<Box<overlap::Detach>>,
1062:     #[cfg(test)]
1063:     overlap_damage: Option<run_grounding::SearchDamage>,
1064:     // Lab opt-in of one admitted plan digest for the H2 schedule, and the
1065:     // single-use staged move of the next ordinal between its two calls.
1066:     #[cfg(test)]
1067:     h2_select: Option<String>,
1068:     #[cfg(test)]
1069:     h2: Option<h2::Slot>,
1070:     // Lab opt-in of one admitted plan digest for H0, the lane's record of
1071:     // each decision and the one ordered rest tracker on this reader.
1072:     #[cfg(test)]
1073:     h0_select: Option<String>,
1074:     #[cfg(test)]
1075:     h0: Option<h0::Lane>,
1076:     #[cfg(test)]
1077:     rest: Option<Box<x11::rest::Rest>>,
1078:     search: Option<run_grounding::SearchDamage>,
1079:     run_region: Option<run_executor::RegionCheck>,
1080: }
1081: 
1082: struct ProgramWindows {
1083:     excluded: HashSet<u32>,
1084:     live: HashMap<u32, (u32, Witness)>,
1085:     next: u32,
1086:     active: Vec<u32>,
1087:     /// Independent roots seen during open require an explicit selection.
1088:     unselected: HashSet<u32>,
1089:     startup: Option<StartupDialog>,
1090:     /// Root windows of other clients, watched for the focus.
1091:     foreign: HashSet<u32>,
1092:     input: Option<ProgramInput>,
1093: }
1094: 
1095: /// What the resident saw on the display since the checked ACK of the last Program input.
1096: struct ProgramInput {
1097:     /// The session, host and frame that the input was issued for.
1098:     issued: [String; 3],
1099:     receiver: u32,
1100:     acknowledged: Instant,
1101:     /// Windows from this index on opened after the input.
1102:     next: u32,
1103:     /// The display revision at the ACK, plus this resident's own focus moves.
1104:     revision: u64,
1105:     /// The ACK epoch, plus one for each keyboard grab inside the receiver.
1106:     control: u64,
1107:     grabbed: bool,
1108:     held: bool,
1109:     /// Another client took the focus.
1110:     foreign: bool,
1111: }
1112: 
1113: /// The dialog a Program showed before its primary. An unmapped primary anchors the dialog's
1114: /// ancestry but has no pixels, index or grant, so it stays outside `ProgramWindows::live`.
1115: #[derive(Clone)]
1116: struct StartupDialog {
1117:     root: Witness,
1118:     dialog: Witness,
1119:     /// The class an audited primary takes once its document is ready.
1120:     class: Option<&'static str>,
1121:     /// The root is still the unmapped window that open proved.
1122:     anchored: bool,
1123:     /// The dialog has not been unmapped or destroyed.
1124:     open: bool,
1125: }
1126: 
1127: impl StartupDialog {
1128:     /// Whether the program has no primary to show yet: its root is unmapped or is the dialog.
1129:     fn unshown(&self) -> bool {
1130:         self.anchored || self.root.xid == self.dialog.xid
1131:     }
1132: 
1133:     /// Whether a mapped primary of the pinned process can take the dialog's place. The root
1134:     /// keeps its class unless the audited launcher names the one that it settles on.
1135:     fn succeeded_by(&self, w: &Witness) -> bool {
1136:         let root = &self.root;
1137:         let class = match self.class {
1138:             Some(class) => w.class.split('\0').next() == Some(class),
1139:             None => w.xid != root.xid || w.class == root.class,
1140:         };
1141:         class
1142:             && (w.pid, w.start_time, &w.executable) == (root.pid, root.start_time, &root.executable)
1143:     }
1144: 
1145:     /// Prove the unmapped root again under the caller's grab.
1146:     fn prove_root(&self, x: &X) -> Result<Option<&Witness>> {
1147:         let root = &self.root;
1148:         let owner = (root.pid, root.start_time, root.executable.clone());
1149:         let proved = x11::structural(x, root.xid, owner)
1150:             .and_then(|_| Ok((x11::primary(x, root.xid)?, x11::process_identity(root.pid)?)));
1151:         match proved {
1152:             Ok((primary, (birth, executable))) => Ok((primary
1153:                 && birth == root.start_time
1154:                 && executable == root.executable)
1155:                 .then_some(root)),
1156:             Err(e) if unproved_link(&e) => Ok(None),
1157:             Err(e) => Err(e),
1158:         }
1159:     }
1160: }
1161: 
1162: /// A live read that no longer proves a window of a startup chain.
1163: fn unproved_link(e: &Fault) -> bool {
1164:     matches!(
1165:         e.code.as_str(),
1166:         "foreign_transient"
1167:             | "invalid_transient"
1168:             | "stale_process"
1169:             | "stale_target"
1170:             | "target_mismatch"
1171:             | "window_not_viewable"
1172:     )
1173: }
1174: 
1175: impl ProgramWindows {
1176:     #[cfg(test)]
1177:     #[allow(dead_code)] // Used by the Lab's private pre-open inventory test.
1178:     fn start(x: &X, main: &Witness) -> Result<Self> {
1179:         x11::grabbed(x, || {
1180:             let root = x11::root(x);
1181:             set_watch(
1182:                 x,
1183:                 root,
1184:                 event_mask(x, root)? | EventMask::SUBSTRUCTURE_NOTIFY,
1185:             )?;
1186:             let excluded = x
1187:                 .query_tree(root)?
1188:                 .reply()?
1189:                 .children
1190:                 .into_iter()
1191:                 .filter(|&id| id != main.xid)
1192:                 .collect();
1193:             Ok(Self {
1194:                 excluded,
1195:                 live: HashMap::from([(main.xid, (0, main.clone()))]),
1196:                 next: 1,
1197:                 active: vec![main.xid],
1198:                 unselected: HashSet::new(),
1199:                 startup: None,
1200:                 foreign: HashSet::new(),
1201:                 input: None,
1202:             })
1203:         })
1204:     }
1205: 
1206:     /// The unmapped root behind an open startup dialog.
1207:     fn anchor(&self) -> Option<&StartupDialog> {
1208:         self.startup.as_ref().filter(|startup| startup.anchored)
1209:     }
1210: 
1211:     fn base(&self, x: &X, mut id: u32) -> Result<Option<&Witness>> {
1212:         for _ in 0..8 {
1213:             let Some((_, window)) = self.live.get(&id) else {
1214:                 return match self.anchor().filter(|startup| startup.root.xid == id) {
1215:                     Some(startup) => startup.prove_root(x),
1216:                     None => Ok(None),
1217:                 };
1218:             };
1219:             match transient_value(x, id)? {
1220:                 TransientValue::Parent(None) => return Ok(Some(window)),
1221:                 TransientValue::Parent(Some(parent)) => id = parent,
1222:                 TransientValue::Malformed => return Ok(None),
1223:             }
1224:         }
1225:         Ok(None)
1226:     }
1227: 
1228:     /// The startup dialog while `active` still is that dialog in front of the pinned root,
1229:     /// proved again under the caller's grab. A broken chain only withholds the role.
1230:     fn current_startup(
1231:         &self,
1232:         x: &X,
1233:         active: &Witness,
1234:         owners: &Owners,
1235:     ) -> Result<Option<&StartupDialog>> {
1236:         let Some(startup) = self
1237:             .startup
1238:             .as_ref()
1239:             .filter(|startup| startup.open && startup.dialog.xid == active.xid)
1240:         else {
1241:             return Ok(None);
1242:         };
1243:         let path = x11::startup_chain(x, active.xid, |id| {
1244:             let Some((_, known)) = self.live.get(&id) else {
1245:                 return match self.anchor().filter(|startup| startup.root.xid == id) {
1246:                     Some(startup) => Ok(startup.prove_root(x)?.cloned()),
1247:                     None => Ok(None),
1248:                 };
1249:             };
1250:             let w = owned_drawable(x, id, owners)?;
1251:             same_target(&w, known)?;
1252:             if id == startup.dialog.xid {
1253:                 same_target(&w, &startup.dialog)?;
1254:             }
1255:             Ok(Some(w))
1256:         });
1257:         match path {
1258:             Ok(path) => Ok(path
1259:                 .last()
1260:                 .is_some_and(|root| {
1261:                     let pin = &startup.root;
1262:                     // An audited root may already have the class it settles on.
1263:                     (root.xid, root.pid, root.start_time, &root.executable)
1264:                         == (pin.xid, pin.pid, pin.start_time, &pin.executable)
1265:                 })
1266:                 .then_some(startup)),
1267:             Err(e) if unproved_link(&e) => Ok(None),
1268:             Err(e) => Err(e),
1269:         }
1270:     }
1271: 
1272:     /// A parentless dialog that became an ordinary primary in place has finished starting.
1273:     fn retire_retyped_startup(&mut self, x: &X) -> Result<()> {
1274:         if let Some(startup) = self.startup.as_ref().filter(|startup| startup.open)
1275:             && startup.root.xid == startup.dialog.xid
1276:             && let Some(w) = self.base(x, startup.dialog.xid)?
1277:             && w.xid == startup.dialog.xid
1278:             && same_target(w, &startup.dialog).is_ok()
1279:             && x11::primary(x, w.xid)?
1280:             && !x11::dialog(x, w.xid)?
1281:         {
1282:             self.startup = None;
1283:         }
1284:         Ok(())
1285:     }
1286: 
1287:     fn index(&self, index: u32) -> Option<u32> {
1288:         self.live
1289:             .iter()
1290:             .find_map(|(&id, (i, _))| (*i == index).then_some(id))
1291:     }
1292: }
1293: 
1294: impl WatchedWindows {
1295:     fn lose_raster_coverage(&mut self) {
1296:         self.raster_trial = None;
1297:         #[cfg(test)]
1298:         {
1299:             self.raster_extra = None;
1300:         }
1301:     }
1302: 
1303:     fn input(&mut self) -> Option<&mut ProgramInput> {
1304:         self.program.as_mut()?.input.as_mut()
1305:     }
1306: 
1307:     fn affects_active(&self, id: u32, main: u32) -> bool {
1308:         self.program
1309:             .as_ref()
1310:             .is_none_or(|p| id == main || p.active.contains(&id))
1311:     }
1312: 
1313:     fn enroll(&mut self, x: &X, id: u32) -> Result<()> {
1314:         if let std::collections::hash_map::Entry::Vacant(slot) = self.observed.entry(id) {
1315:             let g = x
1316:                 .get_geometry(id)?
1317:                 .reply()
1318:                 .map_err(|e| x11::target_error(id, e))?;
1319:             slot.insert(WindowState {
1320:                 geometry: (g.x, g.y, g.width, g.height, g.border_width),
1321:                 transient_for: transient_value(x, id)?,
1322:             });
1323:         }
1324:         Ok(())
1325:     }
1326: 
1327:     fn retain_active(&mut self, main: u32) {
1328:         if self.program.is_some() {
1329:             return;
1330:         }
1331:         self.observed
1332:             .retain(|&id, _| id == main || self.transient.is_some_and(|(active, _)| id == active));
1333:     }
1334: 
1335:     #[cfg(test)]
1336:     fn start_program(&mut self, x: &X, p: &Program) -> Result<(u64, u64)> {
1337:         let owned = p.owners(x, &p.main)?;
1338:         let mut d = deadline_display_lock(&p.display)?;
1339:         x11::grabbed(x, || self.enroll_program(x, p, &owned, &mut d))
1340:     }
1341: 
1342:     /// Enroll the Program's windows under the caller's display custody and server grab.
1343:     fn enroll_program(
1344:         &mut self,
1345:         x: &X,
1346:         p: &Program,
1347:         owned: &Owners,
1348:         d: &mut environment::DisplayCustody,
1349:     ) -> Result<(u64, u64)> {
1350:         let main = &p.main;
1351:         let owns = |pid| owned.contains_key(&pid);
1352:         let root = x11::root(x);
1353:         set_watch(
1354:             x,
1355:             root,
1356:             event_mask(x, root)? | EventMask::SUBSTRUCTURE_NOTIFY,
1357:         )?;
1358:         let mut excluded = HashSet::new();
1359:         for id in x.query_tree(root)?.reply()?.children {
1360:             if id != main.xid && !x11::client_pid(x, id)?.is_some_and(owns) {
1361:                 excluded.insert(id);
1362:             }
1363:         }
1364:         // An unmapped root anchors its dialog without entering the selectable inventory.
1365:         let startup = self.startup.take();
1366:         let anchored = startup.as_ref().is_some_and(|startup| startup.anchored);
1367:         let mut active = vec![main.xid];
1368:         if let Some(startup) = startup.as_ref().filter(|_| anchored) {
1369:             active.insert(0, startup.dialog.xid);
1370:         }
1371:         let live = (!anchored).then(|| (main.xid, (0, main.clone())));
1372:         self.program = Some(ProgramWindows {
1373:             excluded,
1374:             next: u32::from(live.is_some()),
1375:             live: live.into_iter().collect(),
1376:             active,
1377:             unselected: HashSet::new(),
1378:             startup,
1379:             foreign: HashSet::new(),
1380:             input: None,
1381:         });
1382:         self.enroll(x, main.xid)?;
1383:         self.sync_program(x, owned)?;
1384:         let windows = self.program.as_mut().unwrap();
1385:         let bound = match windows.anchor() {
1386:             Some(startup) => windows
1387:                 .base(x, startup.dialog.xid)?
1388:                 .is_some_and(|base| base.xid == main.xid),
1389:             None => windows
1390:                 .live
1391:                 .get(&main.xid)
1392:                 .is_some_and(|(index, _)| *index == 0),
1393:         };
1394:         require(bound, "window_unproved")?;
1395:         for &id in windows.live.keys() {
1396:             if id != main.xid && windows.base(x, id)?.is_some_and(|base| base.xid == id) {
1397:                 windows.unselected.insert(id);
1398:             }
1399:         }
1400:         // Make the initial frame available across proved siblings while preserving modal focus.
1401:         if !windows.unselected.is_empty()
1402:             && p.focus_path(x, owns)?
1403:                 .first()
1404:                 .is_some_and(|entry| entry.0 == main.xid)
1405:             && x11::owned_modal(x, main.xid, owns)? == main.xid
1406:         {
1407:             let current = owned_drawable(x, main.xid, owned)?;
1408:             same_target(&current, main)?;
1409:             let mut covered = false;
1410:             let overlap = x11::overlapped(x, &current, |id| {
1411:                 let sibling = windows.unselected.contains(&id);
1412:                 covered |= sibling;
1413:                 Ok(sibling)
1414:             });
1415:             match overlap {
1416:                 Ok(()) if covered => {
1417:                     d.idle()?;
1418:                     x11::owned_pixels(x, main.xid, owns)?;
1419:                     checked_focus_program(x, &current, d, owned)?;
1420:                 }
1421:                 // A foreign cover stays in place. Capture will refuse it.
1422:                 Err(error) if error.code == "drawable_obscured" => (),
1423:                 other => other?,
1424:             }
1425:         }
1426:         Ok((d.revision, d.focus))
1427:     }
1428: 
1429:     /// Root events invalidate a mapped generation before a reused XID can be enrolled.
1430:     fn program_event(&mut self, event: &Event, root: u32, main: u32) -> bool {
1431:         let Some(program) = &mut self.program else {
1432:             return false;
1433:         };
1434:         let (id, destroyed) = match event {
1435:             Event::DestroyNotify(e) if e.event == root => (e.window, true),
1436:             Event::UnmapNotify(e) if e.event == root => (e.window, false),
1437:             Event::ReparentNotify(e) if e.event == root => (e.window, false),
1438:             _ => return false,
1439:         };
1440:         if destroyed {
1441:             program.excluded.remove(&id);
1442:             program.unselected.remove(&id);
1443:             program.foreign.remove(&id);
1444:         }
1445:         let mut lost_root = false;
1446:         if let Some(startup) = &mut program.startup {
1447:             startup.open &= id != startup.dialog.xid;
1448:             // A reused XID starts a new generation, never the root that open proved.
1449:             lost_root = startup.anchored
1450:                 && id == startup.root.xid
1451:                 && !matches!(event, Event::UnmapNotify(_));
1452:             startup.anchored &= !lost_root;
1453:         }
1454:         lost_root
1455:             || program.live.remove(&id).is_some() && (id == main || program.active.contains(&id))
1456:     }
1457: 
1458:     /// Layout of a root without pixels cannot stale the dialog in front of it.
1459:     fn unmapped_root(&self, id: u32) -> bool {
1460:         self.program
1461:             .as_ref()
1462:             .and_then(ProgramWindows::anchor)
1463:             .is_some_and(|startup| startup.root.xid == id)
1464:     }
1465: 
1466:     /// Called within the X server grab after draining topology events.
1467:     fn sync_program(&mut self, x: &X, owners: &Owners) -> Result<()> {
1468:         let program = self.program.as_mut().unwrap();
1469:         let children = x.query_tree(x11::root(x))?.reply()?.children;
1470:         let mut present = HashSet::new();
1471:         let mut added = Vec::new();
1472:         for id in children {
1473:             let owned = if program.excluded.contains(&id) {
1474:                 Err(Fault::refuse("foreign_transient"))
1475:             } else {
1476:                 owned_drawable(x, id, owners)
1477:             };
1478:             let w = match owned {
1479:                 Ok(w) => w,
1480:                 Err(e) if e.code == "foreign_transient" => {
1481:                     if program.foreign.insert(id) {
1482:                         set_watch(x, id, EventMask::FOCUS_CHANGE)?;
1483:                     }
1484:                     continue;
1485:                 }
1486:                 Err(e)
1487:                     if matches!(
1488:                         e.code.as_str(),
1489:                         "stale_target" | "target_mismatch" | "window_not_viewable"
1490:                     ) =>
1491:                 {
1492:                     continue;
1493:                 }
1494:                 Err(e) => return Err(e),
1495:             };
1496:             if let Some(startup) = &mut program.startup
1497:                 && startup.anchored
1498:                 && startup.root.xid == id
1499:             {
1500:                 // The mapped root joins the inventory once it has its audited class.
1501:                 if !startup.succeeded_by(&w) {
1502:                     continue;
1503:                 }
1504:                 startup.anchored = false;
1505:             }
1506:             present.insert(id);
1507:             if program
1508:                 .live
1509:                 .get(&id)
1510:                 .is_some_and(|(_, known)| same_target(&w, known).is_ok())
1511:             {
1512:                 continue;
1513:             }
1514:             let index = program.next;
1515:             program.next = index
1516:                 .checked_add(1)
1517:                 .ok_or_else(|| Fault::refuse("epoch_exhausted"))?;
1518:             watch(x, id)?;
1519:             program.live.insert(id, (index, w));
1520:             added.push(id);
1521:         }
1522:         program.live.retain(|id, _| present.contains(id));
1523:         let anchor = program.anchor().map(|startup| startup.root.xid);
1524:         self.observed
1525:             .retain(|id, _| present.contains(id) || Some(*id) == anchor);
1526:         for id in added {
1527:             // A transient watch may predate enrollment. Keep the enrollment mask
1528:             // when switching focus away from this window later.
1529:             if let Some((transient, prior)) = &mut self.transient
1530:                 && *transient == id
1531:             {
1532:                 *prior |= window_events();
1533:             }
1534:             self.observed.remove(&id);
1535:             self.enroll(x, id)?;
1536:         }
1537:         Ok(())
1538:     }
1539: }
1540: 
1541: fn owners(x: &X, member: impl Fn(u32) -> bool) -> Result<Owners> {
1542:     let mut owners = HashMap::new();
1543:     for pid in x11::client_pids(x, 0)?.filter(|&pid| member(pid)) {
1544:         match x11::process_identity(pid) {
1545:             Ok(identity) => {
1546:                 owners.insert(pid, identity);
1547:             }
1548:             Err(e) if e.code == "stale_process" => (),
1549:             Err(e) => return Err(e),
1550:         }
1551:     }
1552:     Ok(owners)
1553: }
1554: 
1555: impl Program {
1556:     fn owned(&self, pid: u32) -> bool {
1557:         environment::member(pid, self.group)
1558:             && self
1559:                 .process_root
1560:                 .is_none_or(|root| x11::descends_from(pid, root))
1561:     }
1562:     fn focused(&self, x: &X, owned: impl Fn(u32) -> bool) -> Result<()> {
1563:         require(
1564:             x11::owned_focus(x, self.main.xid, owned)? == self.path,
1565:             "stale_focus",
1566:         )
1567:     }
1568:     fn focus_path(&self, x: &X, owned: impl Fn(u32) -> bool) -> Result<x11::FocusPath> {
1569:         match x11::owned_focus(x, self.main.xid, owned) {
1570:             Err(e) if matches!(e.code.as_str(), "focus_mismatch" | "foreign_focus") => Ok(vec![]),
1571:             result => result,
1572:         }
1573:     }
1574:     fn pixels(&self, x: &X, w: &Witness, owned: impl Fn(u32) -> bool) -> Result<()> {
1575:         self.focused(x, &owned)?;
1576:         x11::live(x, w, true)?;
1577:         x11::owned_pixels(x, w.xid, owned)
1578:     }
1579:     fn owners(&self, x: &X, w: &Witness) -> Result<Owners> {
1580:         let owners = owners(x, |pid| self.owned(pid))?;
1581:         require(
1582:             [&self.main, w].into_iter().all(|t| {
1583:                 owners
1584:                     .get(&t.pid)
1585:                     .is_some_and(|(birth, exe)| *birth == t.start_time && *exe == t.executable)
1586:             }),
1587:             "stale_process",
1588:         )?;
1589:         Ok(owners)
1590:     }
1591: 
1592:     fn refresh_focus(
1593:         &mut self,
1594:         x: &X,
1595:         (before, after): (&Witness, &Witness),
1596:         (path, stamp): (x11::FocusPath, (u64, u64)),
1597:         (departures, activated): (u8, bool),
1598:         (geometry, control, published): (&mut u64, &mut u64, bool),
1599:     ) {
1600:         let same_window = before.xid == after.xid && same_target(after, before).is_ok();
1601:         let path_changed = self.path != path && (published || !self.path.is_empty());
1602:         let stamp_changed = self.focus.1 != stamp.1 && !(self.path.is_empty() && path.is_empty());
1603:         let child_moved = same_window
1604:             && path_changed
1605:             && (!stamp_changed || activated)
1606:             && self.same_child_movement(x, after, &path, departures);
1607:         *control += u64::from(
1608:             !same_window || !child_moved && (path_changed || stamp_changed || departures > 0),
1609:         );
1610:         *geometry += u64::from(same_window && (before != after || child_moved && departures == 0));
1611:         self.focus = stamp;
1612:         self.path = path;
1613:     }
1614: 
1615:     fn same_child_movement(
1616:         &self,
1617:         x: &X,
1618:         w: &Witness,
1619:         path: &x11::FocusPath,
1620:         departures: u8,
1621:     ) -> bool {
1622:         // owned_focus appends the exact receiver only when it is below the top-level.
1623:         let split = |path: &x11::FocusPath| {
1624:             path.last()
1625:                 .filter(|entry| entry.0 != self.main.xid)
1626:                 .map(|entry| entry.0)
1627:         };
1628:         let (old_child, new_child) = (split(&self.path), split(path));
1629:         let old_chain = &self.path[..self.path.len() - usize::from(old_child.is_some())];
1630:         let new_chain = &path[..path.len() - usize::from(new_child.is_some())];
1631:         old_chain.first().is_some_and(|entry| entry.0 == w.xid)
1632:             && old_chain == new_chain
1633:             && old_child != new_child
1634:             // A normal Inferior departure from the drawable is proved by a single
1635:             // observed top-level-to-child transition. Other histories are ambiguous.
1636:             && (departures == 0 || departures == 1 && old_child.is_none() && new_child.is_some())
1637:             && [old_child, new_child].into_iter().flatten().all(|mut id| {
1638:                 for _ in 0..32 {
1639:                     if id == w.xid {
1640:                         return true;
1641:                     }
1642:                     if x11::client_pid(x, id).ok().flatten() != Some(w.pid) {
1643:                         return false;
1644:                     }
1645:                     let Some(tree) = x.query_tree(id).ok().and_then(|q| q.reply().ok()) else {
1646:                         return false;
1647:                     };
1648:                     id = tree.parent;
1649:                 }
1650:                 false
1651:             })
1652:     }
1653: }
1654: /// Bind one readiness attempt: display custody first, then one server grab over the final
1655: /// recheck, its focus and every watch.
1656: fn enroll_opening(
1657:     seat: &environment::OpeningSeat<'_>,
1658:     ready: &mut dyn FnMut() -> Result<environment::Opening>,
1659: ) -> Result<(environment::Opening, Program, WatchedWindows)> {
1660:     let x = seat.x;
1661:     let mut d = deadline_display_lock(seat.display)?;
1662:     x11::grabbed(x, || {
1663:         let opening = ready()?;
1664:         let w = &opening.drawable;
1665:         require(
1666:             seat.group.as_raw_pid() as u32 == seat.process.0
1667:                 && x11::start(seat.process.0)? == seat.process.1
1668:                 && x11::descends_from(w.pid, seat.process),
1669:             "stale_process",
1670:         )?;
1671:         watch(x, w.xid)?;
1672:         let mut dead = WatchedWindows::default();
1673:         let main = match &opening.startup {
1674:             Some(startup) => {
1675:                 let anchored = startup.root.xid != w.xid;
1676:                 if anchored {
1677:                     watch(x, startup.root.xid)?;
1678:                 }
1679:                 let root = if anchored { &startup.root } else { w };
1680:                 dead.startup = Some(StartupDialog {
1681:                     root: root.clone(),
1682:                     dialog: w.clone(),
1683:                     class: startup.class,
1684:                     anchored,
1685:                     open: true,
1686:                 });
1687:                 root.clone()
1688:             }
1689:             None => w.clone(),
1690:         };
1691:         let mut program = Program {
1692:             display: seat.display.clone(),
1693:             group: seat.group,
1694:             process_root: Some(seat.process),
1695:             main,
1696:             focus: (0, 0),
1697:             path: vec![],
1698:         };
1699:         let owned = program.owners(x, w)?;
1700:         program.focus = dead.enroll_program(x, &program, &owned, &mut d)?;
1701:         Ok((opening, program, dead))
1702:     })
1703: }
1704: 
1705: /// A program's active drawable. Focus outside the instance leaves the main window active.
1706: fn active(x: &X, p: &Program) -> Result<(Witness, x11::FocusPath)> {
1707:     let main = &p.main;
1708:     require(p.owned(main.pid), "foreign_transient")?;
1709:     require(x11::start(main.pid)? == main.start_time, "stale_process")?;
1710:     let path = p.focus_path(x, |pid| p.owned(pid))?;
1711:     let &(id, pid, _) = path.first().unwrap_or(&(main.xid, main.pid, None));
1712:     let since = if id == main.xid {
1713:         main.start_time
1714:     } else {
1715:         x11::start(pid)?
1716:     };
1717:     Ok((x11::witness_with(x, id, pid, since, false)?, path))
1718: }
1719: fn drawable_identity(w: &Witness) -> Value {
1720:     json!({"xid":w.xid,"pid":w.pid,"start_time":w.start_time})
1721: }
1722: fn same_target(w: &Witness, known: &Witness) -> Result<()> {
1723:     require(
1724:         w.pid == known.pid
1725:             && w.start_time == known.start_time
1726:             && w.class == known.class
1727:             && w.parent == known.parent
1728:             && w.executable == known.executable,
1729:         "target_mismatch",
1730:     )
1731: }
1732: fn joined(before: &Frame, after: &Frame, ack: &Value) -> bool {
1733:     joined_after(before, after, ack, 0)
1734: }
1735: 
1736: // `later` counts only this writer's own acknowledged inputs after `ack`.
1737: // Any other advance of the control epoch still breaks the join.
1738: fn joined_after(before: &Frame, after: &Frame, ack: &Value, later: u64) -> bool {
1739:     let own = before.control_epoch.checked_add(1);
1740:     let drawable = |f: &Frame| (f.xid, f.pid, f.start_time, f.width, f.height);
1741:     before.host == after.host
1742:         && before.session == after.session
1743:         && before.frame_id != after.frame_id
1744:         && before.source == after.source
1745:         && before.stride == after.stride
1746:         && before.depth == after.depth
1747:         && before.bpp == after.bpp
1748:         && ack["frame_id"].as_str() == Some(&before.frame_id)
1749:         && ack["control_epoch"].as_u64() == own
1750:         && own.and_then(|own| own.checked_add(later)) == Some(after.control_epoch)
1751:         && after.sequence > before.sequence
1752:         && after.geometry_epoch == before.geometry_epoch
1753:         && drawable(before) == drawable(after)
1754: }
1755: struct Binding {
1756:     receiver: Option<Box<custody::Receiver>>,
1757:     raster_history: RasterHistory,
1758:     // Passive facts of the legacy semantic Program click being dispatched.
1759:     click_feedback: Option<crate::cdp::ClickFeedback>,
1760:     program: Option<Program>,
1761:     program_edit: Option<ProgramEdit>,
1762:     program_readback: Option<ProgramReadbackSnapshot>,
1763:     activation: Option<Activation>,
1764:     view: ProfileView,
1765:     profile: Option<crate::profile::Candidate>,
1766:     retired: bool,
1767:     editor: Option<Editor>,
1768:     visual: Option<Visual>,
1769:     fixture: Option<Fixture>,
1770:     owned_browser: Option<OwnedBrowser>,
1771:     browser: Option<Browser>,
1772:     ax: Option<Checkbox>,
1773:     viewer: Option<crate::vm::Viewer>,
1774:     provider: Option<Agreement>,
1775:     // The raster watch borrows the same connection across mutable captures.
1776:     // The binding's writer remains its only reader.
1777:     x: Arc<X>,
1778:     w: Witness,
1779:     owned: Option<Owned>,
1780:     // A failed Browser drag ended the private display, with proof of its exit.
1781:     drag_ended: bool,
1782:     geometry: u64,
1783:     control: u64,
1784:     sequence: u64,
1785:     grant: Option<(String, (u64, u64))>,
1786:     clipboard: Option<ProgramClipboard>,
1787:     holder: Holder,
1788:     human_return: Option<(u64, u64)>,
1789:     view_sequence: u64,
1790:     view_credit: Option<String>,
1791:     view_bytes: usize,
1792:     view_peak: usize,
1793:     view_releases: u64,
1794:     credits: HashSet<String>,
1795:     uncertain: bool,
1796:     /// This Program's popups in the last frame that was not a passive view.
1797:     popups: Vec<x11::SurfaceRect>,
1798:     dead: WatchedWindows,
1799: }
1800: 
1801: struct ProgramClipboard {
1802:     text: String,
1803:     drawable: u32,
1804:     geometry: u64,
1805:     generation: u64,
1806: }
1807: 
1808: struct ProgramEditHistory {
1809:     receiver: raster_ax::Receiver,
1810:     before: String,
1811:     after: String,
1812: }
1813: 
1814: impl ProgramEditHistory {
1815:     fn from_edit(
1816:         receiver: raster_ax::Receiver,
1817:         before: &Editable,
1818:         after: &Editable,
1819:     ) -> Option<Self> {
1820:         let before = before.view("");
1821:         let after = after.view("");
1822:         let (before, after) = (before["text"].as_str()?, after["text"].as_str()?);
1823:         (before != after).then(|| Self {
1824:             receiver,
1825:             before: before.to_owned(),
1826:             after: after.to_owned(),
1827:         })
1828:     }
1829: }
1830: 
1831: struct ProgramPublication {
1832:     frame: String,
1833:     drawable: Witness,
1834:     ax: ProgramAx,
1835: }
1836: 
1837: enum ProgramAx {
1838:     Pending(Fault),
1839:     Joined(Box<ProgramSample>),
1840:     Unavailable(Fault),
1841: }
1842: 
1843: impl ProgramAx {
1844:     fn failed(error: Fault) -> Self {
1845:         match error.code.as_str() {
1846:             APP_UNREGISTERED
1847:             | WINDOW_MISMATCH
1848:             | EDITABLE_MISSING
1849:             | EDITABLE_UNAVAILABLE
1850:             | "ax_deadline"
1851:             | "ax_receiver_changed"
1852:             | "ax_editable_changed" => Self::Pending(error),
1853:             _ => Self::Unavailable(error),
1854:         }
1855:     }
1856: 
1857:     fn sample(&self) -> Result<&ProgramSample> {
1858:         match self {
1859:             Self::Joined(sample) => Ok(sample),
1860:             Self::Pending(error) | Self::Unavailable(error) => Err(error.clone()),
1861:         }
1862:     }
1863: 
```
