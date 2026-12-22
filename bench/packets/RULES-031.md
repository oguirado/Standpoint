# src/atspi.rs, lines 896 to 1704, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/atspi.rs

```text
896:     pub(crate) fn with_startup_budget(
897:         service: ProgramAccess,
898:         startup_budget: Duration,
899:     ) -> Result<Self> {
900:         let mut reader = Self::new(service)?;
901:         reader.startup_budget = startup_budget;
902:         Ok(reader)
903:     }
904: 
905:     #[cfg(test)]
906:     pub(crate) fn read(
907:         &mut self,
908:         w: &Witness,
909:         title: &str,
910:         modal: bool,
911:         click: Option<&ClickTarget>,
912:     ) -> Result<ProgramSnapshot> {
913:         let startup = if !modal && click.is_none() {
914:             std::mem::take(&mut self.startup_budget)
915:         } else {
916:             Duration::ZERO
917:         };
918:         let (mode, budget) = if startup.is_zero() {
919:             (ProgramRead::Recheck(click), PROGRAM_READ_BUDGET)
920:         } else {
921:             (
922:                 ProgramRead::Observe {
923:                     expects_editor: true,
924:                 },
925:                 startup,
926:             )
927:         };
928:         self.probe(w, title, modal, mode, budget)
929:             .map(|sample| sample.snapshot)
930:     }
931: 
932:     #[cfg(test)]
933:     pub(crate) fn probe(
934:         &mut self,
935:         w: &Witness,
936:         title: &str,
937:         modal: bool,
938:         mode: ProgramRead<'_>,
939:         budget: Duration,
940:     ) -> Result<ProgramSample> {
941:         self.probe_with_insert(w, title, modal, mode, budget, None)
942:     }
943: 
944:     pub(crate) fn probe_with_insert(
945:         &mut self,
946:         w: &Witness,
947:         title: &str,
948:         modal: bool,
949:         mode: ProgramRead<'_>,
950:         budget: Duration,
951:         insert: Option<InsertScope<'_>>,
952:     ) -> Result<ProgramSample> {
953:         let service = &self.service;
954:         let connection = &mut self.connection;
955:         let bus_id = &mut self.bus_id;
956:         let wake = &mut self.wake;
957:         let absent = &mut self.absent;
958:         let process = (w.pid, w.start_time);
959:         let observing = matches!(mode, ProgramRead::Observe { .. });
960:         let started = Instant::now();
961:         let end = started + budget;
962:         // A process already absent for the whole startup allowance is read once per
963:         // call. The registry reports a late registration to that read.
964:         let known_absent = absent
965:             .get(&process)
966:             .copied()
967:             .flatten()
968:             .is_some_and(|since| started - since >= PROGRAM_STARTUP_BUDGET);
969:         let (watch, initial) = match (mode, wake.take()) {
970:             (ProgramRead::Observe { .. }, Some(ControlWatch::Armed(watch))) => (Some(watch), true),
971:             (ProgramRead::Observe { .. }, Some(ControlWatch::Published(watch)))
972:             | (ProgramRead::Recheck(None), Some(ControlWatch::Capturing(watch))) => {
973:                 (watch.upgrade(), false)
974:             }
975:             _ => (None, false),
976:         };
977:         let mut watch = watch.filter(|watch| watch.drawable == *w && watch.expires > started);
978:         let mut pending = None;
979:         // A process that registered before can do it again.
980:         let mut can_register = absent.get(&process) == Some(&None);
981:         let result = bounded_for(&self.runtime, budget, async {
982:             // Reauthenticate the retained transport and rediscover the receiver on every probe.
983:             let (bus, id) = service.probe_connection(connection).await?;
984:             service.image.witness(
985:                 service.registry.0,
986:                 service.registry.1,
987:                 "ax_registry_mismatch",
988:             )?;
989:             require(bus_id.get_or_insert(id.clone()) == &id, "ax_bus_mismatch")?;
990:             let registry: String = call(&bus, DB, DB_PATH, DB, "GetNameOwner", &REGISTRY).await?;
991:             identity(&bus, &id, &registry, service.registry.0).await?;
992:             if let Some(active) = &watch {
993:                 require(registry == active.registry, "ax_registry_mismatch")?;
994:                 if bus.unique_name() != active.connection.as_ref() {
995:                     watch = None;
996:                 } else if observing {
997:                     active.wait(end, initial).await;
998:                 }
999:             }
1000:             let app = loop {
1001:                 require(x11::start(w.pid)? == w.start_time, "stale_process")?;
1002:                 match editor_application(&bus, &registry, w.pid).await {
1003:                     Ok(app) => break app,
1004:                     Err(error) if observing && error.code == APP_UNREGISTERED => {
1005:                         pending = Some((error, None));
1006:                         // Without a bridge only this call stops waiting. The next one reads again.
1007:                         can_register = can_register || maps_accessibility_bridge(w.pid);
1008:                         if known_absent || !can_register {
1009:                             return Err(Fault::refuse(AX_DEADLINE));
1010:                         }
1011:                         absent.entry(process).or_insert(Some(started));
1012:                         sleep(PROGRAM_POLL_INTERVAL).await;
1013:                         check_program_registry(&bus, &registry, service).await?;
1014:                     }
1015:                     Err(error) => return Err(error),
1016:                 }
1017:             };
1018:             identity(&bus, &id, &app, w.pid).await?;
1019:             // A lost registration can come back, so it keeps the bounded wait.
1020:             absent.insert(process, None);
1021:             pending = None;
1022:             loop {
1023:                 let mut window = match program_window(&bus, &app, w, title, modal, end).await {
1024:                     Ok(sample) => sample,
1025:                     Err(error) if observing && error.code == WINDOW_MISMATCH => {
1026:                         pending = Some((error, None));
1027:                         sleep(PROGRAM_POLL_INTERVAL).await;
1028:                         check_program_application(&bus, &id, &registry, service, &app, w).await?;
1029:                         continue;
1030:                     }
1031:                     Err(error) => return Err(error),
1032:                 };
1033:                 if let Ok(edit) = &mut window.snapshot.editable
1034:                     && edit.needs_insert_scope
1035:                 {
1036:                     if insert
1037:                         .as_ref()
1038:                         .is_some_and(|scope| scope.matches(&registry, edit))
1039:                     {
1040:                         edit.needs_insert_scope = false;
1041:                     } else {
1042:                         window.snapshot.editable = Err("ax_text_not_visible".into());
1043:                     }
1044:                 }
1045:                 if pending.as_ref().is_some_and(|(_, sample)| sample.is_some())
1046:                     && window
1047:                         .snapshot
1048:                         .editable
1049:                         .as_ref()
1050:                         .is_err_and(|reason| reason == AX_DEADLINE)
1051:                 {
1052:                     // Preserve the last complete startup read through the outer deadline.
1053:                     sleep(end.saturating_duration_since(Instant::now())).await;
1054:                     return Err(Fault::refuse(AX_DEADLINE));
1055:                 }
1056:                 watch = watch.filter(|watch| {
1057:                     app == watch.target.application
1058:                         && window.path == watch.target.window
1059:                         && window.snapshot.targets.iter().any(|target| {
1060:                             target.object == watch.target.object
1061:                                 && target.native_role == watch.target.native_role
1062:                         })
1063:                 });
1064:                 if let ProgramRead::Recheck(Some(target)) = mode {
1065:                     require(
1066:                         window.snapshot.targets.contains(target),
1067:                         "ax_target_changed",
1068:                     )?;
1069:                     let value = window
1070:                         .snapshot
1071:                         .editable
1072:                         .as_ref()
1073:                         .ok()
1074:                         .filter(|_| {
1075:                             w.executable
1076:                                 .file_name()
1077:                                 .is_some_and(|name| name == "gnome-calculator")
1078:                         })
1079:                         .map(|edit| edit.object.as_str());
1080:                     // Optional setup is bounded independently of the fall-back probe interval.
1081:                     let events = if let Some(retained) = connection.as_mut() {
1082:                         let setup = timeout(
1083:                             end.saturating_duration_since(Instant::now())
1084:                                 .saturating_sub(PROGRAM_POLL_INTERVAL)
1085:                                 .min(CONTROL_SUBSCRIBE_BUDGET),
1086:                             async {
1087:                                 ControlRegistration::ensure(
1088:                                     &bus,
1089:                                     &mut retained.events,
1090:                                     &registry,
1091:                                     &app,
1092:                                     value.is_some(),
1093:                                 )
1094:                                 .await?;
1095:                                 ControlEvents::subscribe(&bus, &app, &target.object, value).await
1096:                             },
1097:                         )
1098:                         .await;
1099:                         if setup.is_err() {
1100:                             // An interrupted AddMatch may have reached D-Bus without creating a stream.
1101:                             *connection = None;
1102:                         }
1103:                         setup.ok().and_then(Result::ok)
1104:                     } else {
1105:                         None
1106:                     };
1107:                     click_receiver(&bus, target).await?;
1108:                     *wake = Some(ControlWatch::Armed(Arc::new(ControlWake {
1109:                         registry: registry.clone(),
1110:                         connection: bus.unique_name().cloned(),
1111:                         drawable: w.clone(),
1112:                         target: target.clone(),
1113:                         expires: Instant::now() + PROGRAM_READ_BUDGET * 2,
1114:                         events,
1115:                     })));
1116:                 }
1117:                 check_program_application(&bus, &id, &registry, service, &app, w).await?;
1118:                 // Only the two halves of one capture can hand off a watch through a recheck.
1119:                 // A later probe can borrow it while the joined successor grant remains live.
1120:                 if let Some(watch) = &watch {
1121:                     *wake = Some(if observing {
1122:                         ControlWatch::Capturing(Arc::downgrade(watch))
1123:                     } else {
1124:                         ControlWatch::Published(Arc::downgrade(watch))
1125:                     });
1126:                 }
1127:                 let sample = ProgramSample {
1128:                     receiver: ProgramReceiver {
1129:                         registry: registry.clone(),
1130:                         app: app.clone(),
1131:                         window: window.path,
1132:                         focused: window.focused,
1133:                         spreadsheet: window.spreadsheet,
1134:                     },
1135:                     snapshot: window.snapshot,
1136:                     retained: false,
1137:                     _control_wake: watch.clone(),
1138:                 };
1139:                 if !matches!(
1140:                     mode,
1141:                     ProgramRead::Observe {
1142:                         expects_editor: true
1143:                     }
1144:                 ) {
1145:                     return Ok(sample);
1146:                 }
1147:                 let reason = match &sample.snapshot.editable {
1148:                     Ok(edit) if !edit.focused => EDITABLE_UNAVAILABLE,
1149:                     Err(reason) if reason == EDITABLE_MISSING || reason == EDITABLE_UNAVAILABLE => {
1150:                         reason
1151:                     }
1152:                     _ => return Ok(sample),
1153:                 };
1154:                 let error = Fault::refuse(reason);
1155:                 // A joined unfocused editable or click inventory remains observable.
1156:                 pending = Some((error, Some(sample)));
1157:                 sleep(PROGRAM_POLL_INTERVAL).await;
1158:             }
1159:         });
1160:         if connection
1161:             .as_ref()
1162:             .is_some_and(|cached| cached.bus.is_closed())
1163:         {
1164:             pending = None;
1165:             *connection = None;
1166:         }
1167:         if result.is_err() {
1168:             *wake = None;
1169:             *connection = None;
1170:         }
1171:         match result {
1172:             Err(error) if observing && error.code == AX_DEADLINE => {
1173:                 let (mut error, snapshot) = pending.unwrap_or((error, None));
1174:                 error.detail = format!(
1175:                     "{} (waited_ms={})",
1176:                     error.code,
1177:                     started.elapsed().as_millis()
1178:                 );
1179:                 let mut sample = snapshot.ok_or(error)?;
1180:                 sample.retained = true;
1181:                 Ok(sample)
1182:             }
1183:             result => result,
1184:         }
1185:     }
1186: }
1187: 
1188: fn check_program_bus(service: &ProgramAccess) -> Result<()> {
1189:     let start = x11::start(service.bus.0).map_err(|error| Fault {
1190:         code: "ax_bus_unavailable".into(),
1191:         ..error
1192:     })?;
1193:     require(start == service.bus.1, "ax_bus_mismatch")
1194: }
1195: 
1196: async fn check_program_registry(
1197:     bus: &Connection,
1198:     registry: &str,
1199:     service: &ProgramAccess,
1200: ) -> Result<()> {
1201:     check_program_bus(service)?;
1202:     let current: String = call(bus, DB, DB_PATH, DB, "GetNameOwner", &REGISTRY).await?;
1203:     require(current == registry, "ax_registry_mismatch")?;
1204:     service.image.witness(
1205:         service.registry.0,
1206:         service.registry.1,
1207:         "ax_registry_mismatch",
1208:     )
1209: }
1210: 
1211: async fn check_program_application(
1212:     bus: &Connection,
1213:     id: &str,
1214:     registry: &str,
1215:     service: &ProgramAccess,
1216:     app: &str,
1217:     w: &Witness,
1218: ) -> Result<()> {
1219:     require(
1220:         editor_application(bus, registry, w.pid).await? == app,
1221:         "ax_app_changed",
1222:     )?;
1223:     identity(bus, id, app, w.pid).await?;
1224:     require(x11::start(w.pid)? == w.start_time, "stale_process")?;
1225:     check_program_registry(bus, registry, service).await
1226: }
1227: 
1228: /// GTK 3, LibreOffice, Electron and Java register through the ATK bridge, GTK 4 through
1229: /// itself and up to seconds after its window. Qt 5 registers before its first window or
1230: /// never. Unreadable maps prove nothing, so they keep the wait.
1231: fn maps_accessibility_bridge(pid: u32) -> bool {
1232:     std::fs::read(format!("/proc/{pid}/maps")).map_or(true, |maps| {
1233:         let maps = String::from_utf8_lossy(&maps);
1234:         maps.contains("/libatk-bridge-2.0.so") || maps.contains("/libgtk-4.so")
1235:     })
1236: }
1237: 
1238: async fn editor_application(bus: &Connection, registry: &str, pid: u32) -> Result<String> {
1239:     let apps: Vec<ObjectRefOwned> = call(bus, registry, ROOT, ACC, "GetChildren", &()).await?;
1240:     require(apps.len() <= 128, "ax_tree_incomplete")?;
1241:     let mut matched = None;
1242:     for app in apps {
1243:         let name = app
1244:             .name_as_str()
1245:             .filter(|name| zbus::names::UniqueName::try_from(*name).is_ok())
1246:             .ok_or_else(|| Fault::refuse("ax_tree_incomplete"))?;
1247:         let owner: u32 = call(bus, DB, DB_PATH, DB, "GetConnectionUnixProcessID", &name).await?;
1248:         if owner == pid {
1249:             require(
1250:                 matched.is_none() && app.path_as_str() == ROOT,
1251:                 "ax_ambiguous_app",
1252:             )?;
1253:             matched = Some(name.to_owned());
1254:         }
1255:     }
1256:     matched.ok_or_else(|| Fault::refuse(APP_UNREGISTERED))
1257: }
1258: 
1259: async fn property(
1260:     bus: &Connection,
1261:     app: &str,
1262:     path: &str,
1263:     iface: &str,
1264:     key: &str,
1265: ) -> Result<OwnedValue> {
1266:     call(
1267:         bus,
1268:         app,
1269:         path,
1270:         "org.freedesktop.DBus.Properties",
1271:         "Get",
1272:         &(iface, key),
1273:     )
1274:     .await
1275: }
1276: 
1277: async fn extents(bus: &Connection, app: &str, path: &str) -> Result<Rect> {
1278:     component_extents(bus, app, path, CoordType::Screen).await
1279: }
1280: 
1281: pub(crate) async fn component_extents(
1282:     bus: &Connection,
1283:     app: &str,
1284:     path: &str,
1285:     coords: CoordType,
1286: ) -> Result<Rect> {
1287:     call(bus, app, path, COMPONENT, "GetExtents", &(coords as u32)).await
1288: }
1289: 
1290: fn showing(states: StateSet) -> bool {
1291:     states.contains(State::Showing) && states.contains(State::Visible)
1292: }
1293: 
1294: fn check_text_extent(text: &str, count: i32) -> Result<()> {
1295:     require(
1296:         text.chars().count() == count as usize
1297:             && serde_json::to_vec(text)?.len() <= EDITABLE_JSON_TEXT_LIMIT,
1298:         "ax_text_extent",
1299:     )
1300: }
1301: 
1302: fn click_role(role: u32) -> Option<&'static str> {
1303:     match Role::try_from(role).ok()? {
1304:         Role::Button | Role::PushButtonMenu => Some("button"),
1305:         Role::ToggleButton => Some("togglebutton"),
1306:         Role::MenuItem | Role::CheckMenuItem | Role::RadioMenuItem => Some("menuitem"),
1307:         Role::ListItem | Role::TreeItem | Role::TableRow => Some("row"),
1308:         _ => None,
1309:     }
1310: }
1311: 
1312: async fn gtk4_app(bus: &Connection, app: &str) -> bool {
1313:     let text = |name| async move {
1314:         String::try_from(property(bus, app, ROOT, APP, name).await?).map_err(Fault::runtime)
1315:     };
1316:     text("ToolkitName").await.is_ok_and(|name| name == "GTK")
1317:         && text("Version")
1318:             .await
1319:             .is_ok_and(|version| version.starts_with("4."))
1320: }
1321: 
1322: async fn click_receiver(bus: &Connection, target: &ClickTarget) -> Result<()> {
1323:     const CHANGED: &str = "ax_target_changed";
1324:     let app = target.application.as_str();
1325:     let (x, y) = target.point()?;
1326:     let point = (i32::from(x), i32::from(y), CoordType::Window as u32);
1327:     let mut path = target.window.clone();
1328:     // GTK3 can return one child at a time. GTK4 can return a nested label.
1329:     let mut converged = false;
1330:     for _ in 0..=PROGRAM_WALK_DEPTH {
1331:         let interfaces: Vec<String> = call(bus, app, &path, ACC, "GetInterfaces", &()).await?;
1332:         if !interfaces.iter().any(|name| name == COMPONENT) {
1333:             converged = true;
1334:             break;
1335:         }
1336:         let hit: ObjectRefOwned =
1337:             call(bus, app, &path, COMPONENT, "GetAccessibleAtPoint", &point).await?;
1338:         if hit.is_null() {
1339:             converged = true;
1340:             break;
1341:         }
1342:         require(hit.name_as_str() == Some(app), CHANGED)?;
1343:         if hit.path_as_str() == path {
1344:             converged = true;
1345:             break;
1346:         }
1347:         path = hit.path_as_str().into();
1348:     }
1349:     require(converged, CHANGED)?;
1350:     for _ in 0..PROGRAM_WALK_DEPTH {
1351:         require(path != target.window, CHANGED)?;
1352:         let role: u32 = call(bus, app, &path, ACC, "GetRole", &()).await?;
1353:         if click_role(role).is_some() {
1354:             require(path == target.object && role == target.native_role, CHANGED)?;
1355:             for frame in &target.frames {
1356:                 let edge = match frame.index {
1357:                     Some(index) => call::<ObjectRefOwned, _>(
1358:                         bus,
1359:                         app,
1360:                         &frame.parent,
1361:                         ACC,
1362:                         "GetChildAtIndex",
1363:                         &index,
1364:                     )
1365:                     .await
1366:                     .is_ok_and(|child| owned_path(&child, app, &frame.pane)),
1367:                     None => bounded_children(bus, app, &frame.parent)
1368:                         .await
1369:                         .iter()
1370:                         .any(|child| child.path_as_str() == frame.pane),
1371:                 };
1372:                 require(edge, CHANGED)?;
1373:                 require(
1374:                     pane_bounds(bus, app, &frame.parent, &frame.pane).await
1375:                         == Some((frame.parent_bounds, frame.bounds)),
1376:                     CHANGED,
1377:                 )?;
1378:             }
1379:             require(
1380:                 component_extents(bus, app, &path, CoordType::Window)
1381:                     .await
1382:                     .ok()
1383:                     == Some(target.bounds),
1384:                 CHANGED,
1385:             )?;
1386:             return Ok(());
1387:         }
1388:         let parent = ObjectRefOwned::try_from(property(bus, app, &path, ACC, "Parent").await?)
1389:             .map_err(Fault::runtime)?;
1390:         require(
1391:             !parent.is_null() && parent.name_as_str() == Some(app),
1392:             CHANGED,
1393:         )?;
1394:         path = parent.path_as_str().into();
1395:     }
1396:     Err(Fault::refuse(CHANGED))
1397: }
1398: 
1399: struct ProgramWindow {
1400:     path: String,
1401:     focused: Option<Vec<String>>,
1402:     spreadsheet: Option<String>,
1403:     snapshot: ProgramSnapshot,
1404: }
1405: 
1406: impl ProgramWindow {
1407:     fn limited(path: &str, reason: &'static str) -> Self {
1408:         Self {
1409:             path: path.into(),
1410:             focused: None,
1411:             spreadsheet: None,
1412:             snapshot: ProgramSnapshot {
1413:                 editable: Err(reason.into()),
1414:                 targets: Vec::new(),
1415:                 click_budget_omitted_count: 0,
1416:                 geometry_withheld: false,
1417:                 click_inventory_stable: false,
1418:                 cut: TreeCut::default(),
1419:                 walk_failure: Some(reason),
1420:             },
1421:         }
1422:     }
1423: }
1424: 
1425: async fn program_window(
1426:     bus: &Connection,
1427:     app: &str,
1428:     w: &Witness,
1429:     title: &str,
1430:     modal: bool,
1431:     end: Instant,
1432: ) -> Result<ProgramWindow> {
1433:     let windows = children(bus, app, ROOT).await?;
1434:     let gtk4 = gtk4_app(bus, app).await;
1435:     let drawable = (w.x.into(), w.y.into(), w.width.into(), w.height.into());
1436:     let surface = (0, 0, drawable.2, drawable.3);
1437:     let mut matched = None;
1438:     for window in &windows {
1439:         let path = window.path_as_str();
1440:         let role: u32 = call(bus, app, path, ACC, "GetRole", &()).await?;
1441:         match Role::try_from(role) {
1442:             Ok(Role::Frame | Role::Window | Role::Dialog) => (),
1443:             Ok(Role::FileChooser) if modal => (),
1444:             _ => continue,
1445:         }
1446:         let states: StateSet = call(bus, app, path, ACC, "GetState", &()).await?;
1447:         if !showing(states) || states.contains(State::Defunct) {
1448:             continue;
1449:         }
1450:         let name = String::try_from(property(bus, app, path, ACC, "Name").await?)
1451:             .map_err(Fault::runtime)?;
1452:         if name != title {
1453:             continue;
1454:         }
1455:         let screen = extents(bus, app, path).await?;
1456:         // GTK4 can report the window-local origin even when queried for
1457:         // screen coordinates. In that case require the active AX window.
1458:         if screen == drawable
1459:             || gtk4
1460:                 && screen == surface
1461:                 && states.contains(State::Active)
1462:                 && component_extents(bus, app, path, CoordType::Window).await? == surface
1463:         {
1464:             require(matched.is_none(), "ax_ambiguous_window")?;
1465:             matched = Some((window, role, screen == drawable));
1466:         }
1467:     }
1468:     let (window, window_role, screen_joined) =
1469:         matched.ok_or_else(|| Fault::refuse(WINDOW_MISMATCH))?;
1470:     let editable_window = match Role::try_from(window_role) {
1471:         _ if modal => Err("ax_modal_replacement"),
1472:         _ if windows.len() != 1 => Err("ax_ambiguous_window"),
1473:         Ok(Role::Dialog) => Err(WINDOW_MISMATCH),
1474:         _ if !screen_joined => Err(WINDOW_MISMATCH),
1475:         _ => Ok(drawable),
1476:     };
1477:     let path = window.path_as_str();
1478:     // Reserve time to recheck the application and registry after the tree read.
1479:     let tree_budget = end
1480:         .saturating_duration_since(Instant::now())
1481:         .saturating_sub(PROGRAM_POLL_INTERVAL)
1482:         .min(PROGRAM_TREE_BUDGET);
1483:     // The walk stops at three quarters of its budget and names what it left
1484:     // out. The rest reads the chosen editable and the cut subtree labels.
1485:     let walk_end = Instant::now() + tree_budget * 3 / 4;
1486:     match timeout(
1487:         tree_budget,
1488:         program_tree(bus, app, window, surface, editable_window, gtk4, walk_end),
1489:     )
1490:     .await
1491:     {
1492:         Ok(Err(error)) if error.code == TREE_INCOMPLETE => {
1493:             Ok(ProgramWindow::limited(path, TREE_INCOMPLETE))
1494:         }
1495:         Ok(sample) => sample,
1496:         Err(_) => Ok(ProgramWindow::limited(path, AX_DEADLINE)),
1497:     }
1498: }
1499: 
1500: /// A clickable node's window extents and name.
1501: type ClickRead = (Rect, String);
1502: 
1503: /// The state, role and child count read when a node's parent was listed,
1504: /// with the window extents and name of a sensitive clickable role. A node
1505: /// without a readable count has `children: None`.
1506: #[derive(Clone)]
1507: struct Probe {
1508:     states: StateSet,
1509:     role: u32,
1510:     children: Option<i32>,
1511:     click: Option<ClickRead>,
1512: }
1513: 
1514: /// One walk entry. The window carries no probe.
1515: struct Frontier {
1516:     node: ObjectRefOwned,
1517:     parent: Option<String>,
1518:     index: Option<i32>,
1519:     viewport: Rect,
1520:     /// An absent frame proof withholds pointer geometry throughout the branch.
1521:     frames: Option<Vec<EmbeddedFrame>>,
1522:     depth: usize,
1523:     probe: Option<Probe>,
1524:     /// On the focused path, which is walked ahead of chrome and content.
1525:     spine: bool,
1526: }
1527: 
1528: impl Frontier {
1529:     fn live(&self) -> bool {
1530:         self.probe
1531:             .as_ref()
1532:             .is_none_or(|p| showing(p.states) && !p.states.contains(State::Defunct))
1533:     }
1534: 
1535:     async fn prove_pane(&self, scope: &WalkScope<'_>) -> Option<EmbeddedFrame> {
1536:         let clip = self
1537:             .frames
1538:             .as_ref()?
1539:             .last()
1540:             .map_or(scope.surface, |frame| frame.bounds);
1541:         let parent = self.parent.as_ref()?;
1542:         let path = self.node.path_as_str();
1543:         let (parent_bounds, bounds) = pane_bounds(scope.bus, scope.app, parent, path).await?;
1544:         (embedded_pane(clip, parent_bounds, bounds) && contains(self.viewport, bounds)).then(|| {
1545:             EmbeddedFrame {
1546:                 parent: parent.clone(),
1547:                 pane: path.into(),
1548:                 parent_bounds,
1549:                 bounds,
1550:                 index: self.index,
1551:             }
1552:         })
1553:     }
1554: }
1555: 
1556: /// The answer to one AT-SPI Collection focus query. `answered` holds when the
1557: /// application answers the query at all, even with no focused node. The spine
1558: /// is the focused path keyed by parent path. It only orders the walk: each
1559: /// edge it names is joined to a child list or a child index read from the
1560: /// parent before the walk descends it.
1561: #[derive(Default)]
1562: struct FocusHint {
1563:     answered: bool,
1564:     spine: HashMap<String, ObjectRefOwned>,
1565: }
1566: 
1567: async fn focus_hint(bus: &Connection, app: &str, window: &str, walk_end: Instant) -> FocusHint {
1568:     const MATCH_ALL: i32 = 1;
1569:     const SORT_CANONICAL: u32 = 1;
1570:     let end = walk_end.min(Instant::now() + FOCUS_HINT_BUDGET);
1571:     if Instant::now() >= end {
1572:         return FocusHint::default();
1573:     }
1574:     let focused = StateSet::new(State::Focused).bits();
1575:     let rule = (
1576:         vec![focused as u32 as i32, (focused >> 32) as u32 as i32],
1577:         MATCH_ALL,
1578:         HashMap::<String, String>::new(),
1579:         MATCH_ALL,
1580:         vec![0i32; 4],
1581:         MATCH_ALL,
1582:         Vec::<String>::new(),
1583:         MATCH_ALL,
1584:         false,
1585:     );
1586:     let answered = std::cell::Cell::new(false);
1587:     let walk = async {
1588:         let found: Vec<ObjectRefOwned> = call(
1589:             bus,
1590:             app,
1591:             window,
1592:             COLLECTION,
1593:             "GetMatches",
1594:             &(rule, SORT_CANONICAL, 4i32, true),
1595:         )
1596:         .await
1597:         .ok()?;
1598:         if Instant::now() >= end {
1599:             return None;
1600:         }
1601:         answered.set(true);
1602:         // Some toolkits also mark an ancestor (LibreOffice: the root pane) as
1603:         // focused. Canonical order puts the deepest last; the others must lie
1604:         // on its path to the window.
1605:         let (focused, ancestors) = found.split_last()?;
1606:         if found.len() == 4 {
1607:             return None;
1608:         }
1609:         let mut child = focused.clone();
1610:         let mut spine = HashMap::new();
1611:         for _ in 0..PROGRAM_WALK_DEPTH {
1612:             if Instant::now() >= end || child.is_null() || child.name_as_str() != Some(app) {
1613:                 return None;
1614:             }
1615:             let value = property(bus, app, child.path_as_str(), ACC, "Parent").await;
1616:             let parent = ObjectRefOwned::try_from(value.ok()?).ok()?;
1617:             if parent.is_null() || parent.name_as_str() != Some(app) {
1618:                 return None;
1619:             }
1620:             let path = parent.path_as_str().to_owned();
1621:             let top = path == window;
1622:             spine.insert(path, child);
1623:             if top {
1624:                 let on_path = |node: &ObjectRefOwned| spine.contains_key(node.path_as_str());
1625:                 return ancestors.iter().all(on_path).then_some(spine);
1626:             }
1627:             child = parent;
1628:         }
1629:         None
1630:     };
1631:     let spine = tokio::time::timeout_at(end.into(), walk)
1632:         .await
1633:         .ok()
1634:         .flatten();
1635:     FocusHint {
1636:         answered: answered.get(),
1637:         spine: spine.unwrap_or_default(),
1638:     }
1639: }
1640: 
1641: fn chrome_role(role: u32) -> bool {
1642:     matches!(
1643:         Role::try_from(role),
1644:         Ok(Role::MenuBar | Role::ToolBar | Role::StatusBar)
1645:     )
1646: }
1647: 
1648: /// A node whose descendants a recursive Collection query cannot bound. Its
1649: /// child count is unreadable as a size or exceeds what a query may traverse.
1650: /// Managing descendants alone does not count: Writer's document text manages
1651: /// its paragraphs yet reports a single child.
1652: fn unbounded_probe(probe: &Probe) -> bool {
1653:     probe
1654:         .children
1655:         .is_some_and(|count| !(0..=PROGRAM_HINT_CHILDREN).contains(&count))
1656: }
1657: 
1658: /// The probes a node's listing costs: one for a cut or paged long list, none
1659: /// at the depth bound.
1660: fn listing_cost(entry: &Frontier, window_children: Option<i32>) -> (Option<usize>, usize) {
1661:     // A negative count is no bound: the list is cut like a long one. An
1662:     // unreadable count is listed and bounded once the list arrives.
1663:     let children = entry
1664:         .probe
1665:         .as_ref()
1666:         .map_or(window_children, |p| p.children)
1667:         .map(|count| usize::try_from(count).unwrap_or(usize::MAX));
1668:     let cost = match children {
1669:         _ if entry.depth >= PROGRAM_WALK_DEPTH => 0,
1670:         Some(count) if count > PROGRAM_TREE_CHILDREN => 1,
1671:         Some(count) => count,
1672:         None => 1,
1673:     };
1674:     (children, cost)
1675: }
1676: 
1677: /// AXP1 r2: the sensitivity an editable receiver needs. Office document
1678: /// paragraphs (LibreOffice Writer) report Enabled without Sensitive; any
1679: /// other editable still needs Sensitive. The raster hit and its recheck use
1680: /// the rule `read_editable` applies to an Enabled node.
1681: pub(crate) fn editable_sensitive(states: StateSet, role: u32) -> bool {
1682:     states.contains(State::Sensitive)
1683:         || (role == Role::Paragraph as u32 && states.contains(State::Enabled))
1684: }
1685: 
1686: async fn child_count(bus: &Connection, app: &str, path: &str) -> Result<i32> {
1687:     i32::try_from(property(bus, app, path, ACC, "ChildCount").await?).map_err(Fault::runtime)
1688: }
1689: 
1690: pub(crate) async fn bounded_children(
1691:     bus: &Connection,
1692:     app: &str,
1693:     path: &str,
1694: ) -> Vec<ObjectRefOwned> {
1695:     if child_count(bus, app, path)
1696:         .await
1697:         .is_ok_and(|count| (1..=PROGRAM_TREE_CHILDREN as i32).contains(&count))
1698:     {
1699:         children(bus, app, path).await.unwrap_or_default()
1700:     } else {
1701:         Vec::new()
1702:     }
1703: }
1704: 
```
