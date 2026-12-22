# src/authority.rs, lines 8968 to 9498, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
8968: fn check_browser_text_surface(
8969:     x: &X,
8970:     w: &Witness,
8971:     popups: &[x11::SurfaceRect],
8972:     field: &BrowserField,
8973:     (x0, y0, width, height): (u16, u16, u16, u16),
8974: ) -> Result<()> {
8975:     let [x0, y0, width, height] = [x0, y0, width, height].map(i64::from);
8976:     crate::cdp::check_browser_text_surface(
8977:         x,
8978:         w,
8979:         popups,
8980:         &[field.bounds(), [x0, y0, x0 + width, y0 + height]],
8981:         None,
8982:     )
8983: }
8984: 
8985: fn browser_actions(
8986:     click: bool,
8987:     type_text: bool,
8988:     key: bool,
8989:     field: &BrowserField,
8990: ) -> Vec<&'static str> {
8991:     if field.editable() && field.row["focused"] == true {
8992:         [type_text.then_some("type"), key.then_some("key")]
8993:             .into_iter()
8994:             .flatten()
8995:             .collect()
8996:     } else {
8997:         click.then_some("click").into_iter().collect()
8998:     }
8999: }
9000: 
9001: fn loaded(proof: &Value) -> Value {
9002:     json!([proof["target_id"], proof["document"], proof["loader"]])
9003: }
9004: /// The loopback origin of an entry URL without userinfo, query or fragment.
9005: fn fixture_origin(url: &str) -> Result<String> {
9006:     let rest = url.strip_prefix("http://127.0.0.1:").unwrap_or_default();
9007:     let (port, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
9008:     require(
9009:         url.len() <= 2048
9010:             && (1..=5).contains(&port.len())
9011:             && port.bytes().all(|c| c.is_ascii_digit())
9012:             && !port.starts_with('0')
9013:             && port.parse::<u16>().is_ok()
9014:             && path.starts_with('/')
9015:             && path
9016:                 .bytes()
9017:                 .all(|c| c.is_ascii_alphanumeric() || b"/._-~".contains(&c)),
9018:         "invalid_arguments",
9019:     )?;
9020:     Ok(format!("http://127.0.0.1:{port}"))
9021: }
9022: type VisualPublication = (Frame, Vec<u8>, Option<(u64, Value)>);
9023: /// The owned visual executor: one gesture on the granted frame, joined by the next capture.
9024: struct Visual {
9025:     run: String,
9026:     publication: Option<VisualPublication>,
9027: }
9028: fn crop(rgb: &[u8], width: u16, (x, y, w, h): (u16, u16, u16, u16)) -> impl Iterator<Item = &[u8]> {
9029:     let stride = usize::from(width) * 3;
9030:     (usize::from(y)..usize::from(y) + usize::from(h)).map(move |row| {
9031:         let start = row * stride + usize::from(x) * 3;
9032:         &rgb[start..start + usize::from(w) * 3]
9033:     })
9034: }
9035: /// The issued publication's crop of one semantic click target's exact extent.
9036: /// An extent that is clipped, unbounded or no longer issued yields no facts.
9037: fn program_click_feedback(
9038:     b: &Binding,
9039:     target: ProgramTarget<'_>,
9040:     before: &Frame,
9041:     pixels: &[u8],
9042: ) -> Option<crate::cdp::ClickFeedback> {
9043:     let publication = b
9044:         .program_edit
9045:         .as_ref()?
9046:         .publication
9047:         .as_ref()
9048:         .filter(|view| view.frame == before.frame_id && view.drawable == b.w)?;
9049:     let (x, y, w, h) = RasterTargetView::from(target, publication.snapshot().ok()?)
9050:         .ok()?
9051:         .bounds;
9052:     let edge = |value: i32| u16::try_from(value).ok();
9053:     let region = (edge(x)?, edge(y)?, edge(w)?, edge(h)?);
9054:     let (width, height) = (usize::from(region.2), usize::from(region.3));
9055:     let inside = region.0.checked_add(region.2)? <= before.width
9056:         && region.1.checked_add(region.3)? <= before.height
9057:         && pixels.len() == usize::from(before.width) * usize::from(before.height) * 3;
9058:     if !inside || width * height == 0 || width * height > crate::cdp::ClickFeedback::PIXELS {
9059:         return None;
9060:     }
9061:     let cold = crop(pixels, before.width, region)
9062:         .flatten()
9063:         .copied()
9064:         .collect();
9065:     crate::cdp::ClickFeedback::new(region, cold, None)
9066: }
9067: #[derive(Clone, PartialEq, Eq)]
9068: struct RasterTargetView {
9069:     role: String,
9070:     name: Option<String>,
9071:     bounds: (i32, i32, i32, i32),
9072:     focused: bool,
9073: }
9074: 
9075: impl RasterTargetView {
9076:     fn covers(bounds: &Value, x: u16, y: u16) -> bool {
9077:         serde_json::from_value::<(i32, i32, i32, i32)>(bounds.clone()).is_ok_and(
9078:             |(left, top, w, h)| {
9079:                 let (left, top) = (i64::from(left), i64::from(top));
9080:                 x11::covers(
9081:                     [left, top, left + i64::from(w), top + i64::from(h)],
9082:                     [x.into(), y.into()],
9083:                 )
9084:             },
9085:         )
9086:     }
9087: 
9088:     fn from(target: ProgramTarget<'_>, snapshot: &ProgramSnapshot) -> Result<Self> {
9089:         match target {
9090:             ProgramTarget::Click(control) => {
9091:                 let index = snapshot
9092:                     .targets
9093:                     .iter()
9094:                     .position(|row| row == control)
9095:                     .ok_or_else(|| Fault::refuse("ax_target_changed"))?;
9096:                 Self::control(&snapshot.click_views()[index])
9097:             }
9098:             ProgramTarget::Editable(edit) => {
9099:                 let view = edit.view("");
9100:                 Ok(Self {
9101:                     role: "editable".into(),
9102:                     name: None,
9103:                     bounds: serde_json::from_value(view["bounds"].clone())?,
9104:                     focused: edit.focused,
9105:                 })
9106:             }
9107:         }
9108:     }
9109: 
9110:     fn control(row: &Value) -> Result<Self> {
9111:         let (role, name, bounds, focused) = serde_json::from_value(row.clone())?;
9112:         Ok(Self {
9113:             role,
9114:             name: Some(name),
9115:             bounds,
9116:             focused,
9117:         })
9118:     }
9119: 
9120:     fn same_widget(&self, after: &Self) -> bool {
9121:         self.role == after.role && self.name == after.name && self.bounds == after.bounds
9122:     }
9123: }
9124: 
9125: // Read the actual accessible receiver for the raster path. ProgramReader's
9126: // semantic-ID hit check uses the center of the issued control.
9127: mod raster_ax {
9128:     use super::{Fault, Instant, RasterTargetView, Result, Witness, require, x11};
9129:     use crate::{
9130:         atspi::{self, ProgramAccess, call},
9131:         ipc,
9132:     };
9133:     use atspi_common::{CoordType, ObjectRefOwned, Role, State, StateSet};
9134:     use serde_json::{Value, json};
9135:     use std::{
9136:         collections::{HashMap, VecDeque},
9137:         path::PathBuf,
9138:     };
9139:     use tokio::{
9140:         net::UnixStream,
9141:         runtime::{Builder, Runtime},
9142:     };
9143:     use zbus::{AuthMechanism, Connection, zvariant::OwnedValue};
9144: 
9145:     const DB: &str = "org.freedesktop.DBus";
9146:     const DB_PATH: &str = "/org/freedesktop/DBus";
9147:     const ROOT: &str = "/org/a11y/atspi/accessible/root";
9148:     const REGISTRY: &str = "org.a11y.atspi.Registry";
9149:     const ACC: &str = "org.a11y.atspi.Accessible";
9150:     const COMPONENT: &str = "org.a11y.atspi.Component";
9151:     const CHANGED: &str = "ax_target_changed";
9152:     const NULL: &str = "/org/a11y/atspi/null";
9153: 
9154:     pub(super) struct Access {
9155:         runtime: Runtime,
9156:         socket: PathBuf,
9157:         bus: (u32, u64),
9158:         registry: (u32, u64),
9159:         image: crate::environment::FileIdentity,
9160:         readback: Option<atspi::run_ax::Reader>,
9161:     }
9162: 
9163:     #[derive(PartialEq, Eq, Clone)]
9164:     struct Identity {
9165:         bus: String,
9166:         registry: String,
9167:         app: String,
9168:         window: String,
9169:         path: String,
9170:         role: Role,
9171:     }
9172: 
9173:     #[derive(Clone)]
9174:     pub(super) struct Receiver {
9175:         identity: Identity,
9176:         states: StateSet,
9177:         pub(super) view: RasterTargetView,
9178:     }
9179: 
9180:     pub(super) struct InsertReadback {
9181:         pub(super) editable: super::RasterEditable,
9182:         bounds: atspi::run_ax::Bounds,
9183:     }
9184: 
9185:     impl InsertReadback {
9186:         pub(super) fn editable_view(&self, frame: &str) -> Value {
9187:             json!({"status":"available","frame_id":frame,"element_id":super::Editable::element_id(frame),
9188:                 "bounds":self.bounds,"enabled":true,"visible":true,"focused":true,
9189:                 "text":self.editable.text,"caret":self.editable.caret,"selection":null})
9190:         }
9191:     }
9192: 
9193:     impl Receiver {
9194:         pub(super) fn text_receiver(&self) -> Option<&'static str> {
9195:             if !self.view.focused || !self.states.contains(State::Editable) {
9196:                 return None;
9197:             }
9198:             match (
9199:                 self.states.contains(State::SingleLine),
9200:                 self.states.contains(State::MultiLine),
9201:             ) {
9202:                 (true, false) => Some("single_line"),
9203:                 (false, true) => Some("multiline"),
9204:                 _ => None,
9205:             }
9206:         }
9207: 
9208:         pub(super) fn insert_scope<'a>(
9209:             &'a self,
9210:             edit: &'a super::RasterEditable,
9211:         ) -> atspi::InsertScope<'a> {
9212:             let id = &self.identity;
9213:             atspi::InsertScope {
9214:                 receiver: (&id.registry, &id.app, &id.window, &id.path),
9215:                 value: (&edit.text, edit.caret),
9216:             }
9217:         }
9218: 
9219:         pub(super) fn same_object(&self, after: &Self) -> bool {
9220:             self.identity == after.identity && self.view.same_widget(&after.view)
9221:         }
9222: 
9223:         /// A different live object in the same application window and bus.
9224:         pub(super) fn succeeds(&self, issued: &Self) -> bool {
9225:             let (a, b) = (&self.identity, &issued.identity);
9226:             (&a.bus, &a.registry, &a.app, &a.window) == (&b.bus, &b.registry, &b.app, &b.window)
9227:                 && a.path != b.path
9228:                 && !issued.view.same_widget(&self.view)
9229:         }
9230: 
9231:         pub(super) fn path(&self) -> &str {
9232:             &self.identity.path
9233:         }
9234: 
9235:         pub(super) fn proves_activation(&self, after: &Self) -> bool {
9236:             (!self.view.focused && after.view.focused)
9237:                 || [
9238:                     State::Checked,
9239:                     State::Pressed,
9240:                     State::Selected,
9241:                     State::Expanded,
9242:                 ]
9243:                 .into_iter()
9244:                 .any(|state| self.states.contains(state) != after.states.contains(state))
9245:         }
9246:     }
9247: 
9248:     pub(super) fn insert_receiver_changed(code: &str) -> bool {
9249:         matches!(
9250:             code,
9251:             CHANGED
9252:                 | "ax_bus_mismatch"
9253:                 | "ax_owner_mismatch"
9254:                 | "ax_peer_mismatch"
9255:                 | "ax_registry_mismatch"
9256:                 | "ax_ambiguous_window"
9257:                 | "stale_process"
9258:         )
9259:     }
9260: 
9261:     pub(super) fn insert_witness(
9262:         frame_id: &str,
9263:         receiver: Option<&Receiver>,
9264:         sample: std::result::Result<&InsertReadback, &Fault>,
9265:     ) -> Value {
9266:         match (receiver, sample) {
9267:             (Some(receiver), Ok(sample)) => {
9268:                 let id = &receiver.identity;
9269:                 let identity = json!([
9270:                     id.bus,
9271:                     id.registry,
9272:                     id.app,
9273:                     id.window,
9274:                     id.path,
9275:                     id.role as u32
9276:                 ]);
9277:                 json!({"frame_id":frame_id,
9278:                     "receiver_sha256":super::frame::digest(identity.to_string().as_bytes()),
9279:                     "value_sha256":super::frame::digest(sample.editable.text.as_bytes()),
9280:                     "caret":sample.editable.caret})
9281:             }
9282:             (_, Err(error)) if insert_receiver_changed(&error.code) => {
9283:                 json!({"frame_id":frame_id,"reason":"ax_edit_receiver_changed"})
9284:             }
9285:             _ => json!({"frame_id":frame_id,"reason":"ax_edit_readback_unavailable"}),
9286:         }
9287:     }
9288: 
9289:     async fn property(bus: &Connection, app: &str, path: &str, key: &str) -> Result<OwnedValue> {
9290:         call(
9291:             bus,
9292:             app,
9293:             path,
9294:             "org.freedesktop.DBus.Properties",
9295:             "Get",
9296:             &(ACC, key),
9297:         )
9298:         .await
9299:     }
9300: 
9301:     async fn title(bus: &Connection, app: &str, path: &str) -> Result<String> {
9302:         String::try_from(property(bus, app, path, "Name").await?).map_err(Fault::runtime)
9303:     }
9304: 
9305:     fn visible(states: StateSet) -> bool {
9306:         states.contains(State::Showing)
9307:             && states.contains(State::Visible)
9308:             && !states.contains(State::Defunct)
9309:     }
9310: 
9311:     pub(super) fn control_role(role: Role) -> Option<&'static str> {
9312:         match role {
9313:             Role::Button | Role::PushButtonMenu => Some("button"),
9314:             Role::ToggleButton => Some("togglebutton"),
9315:             Role::MenuItem | Role::CheckMenuItem | Role::RadioMenuItem => Some("menuitem"),
9316:             Role::ListItem | Role::TreeItem | Role::TableRow => Some("row"),
9317:             _ => None,
9318:         }
9319:     }
9320: 
9321:     // The first interactive ancestor wins. A descendant editable is never
9322:     // treated as part of its containing button or row.
9323:     async fn hit(
9324:         bus: &Connection,
9325:         app: &str,
9326:         window: &str,
9327:         point: (i32, i32),
9328:         surface: (i32, i32, i32, i32),
9329:     ) -> Result<(String, Role, StateSet, &'static str)> {
9330:         let coords = (point.0, point.1, CoordType::Window as u32);
9331:         let mut hits = vec![window.to_owned()];
9332:         loop {
9333:             let path = hits.last().unwrap();
9334:             let interfaces: Vec<String> = call(bus, app, path, ACC, "GetInterfaces", &()).await?;
9335:             if !interfaces.iter().any(|name| name == COMPONENT) {
9336:                 break;
9337:             }
9338:             let node: ObjectRefOwned =
9339:                 call(bus, app, path, COMPONENT, "GetAccessibleAtPoint", &coords).await?;
9340:             if node.is_null() || node.path_as_str() == NULL {
9341:                 break;
9342:             }
9343:             require(node.name_as_str() == Some(app), CHANGED)?;
9344:             if node.path_as_str() == path {
9345:                 break;
9346:             }
9347:             require(
9348:                 hits.len() <= atspi::PROGRAM_WALK_DEPTH
9349:                     && !hits.iter().any(|path| path == node.path_as_str()),
9350:                 CHANGED,
9351:             )?;
9352:             hits.push(node.path_as_str().into());
9353:         }
9354:         let route = in_window(bus, app, window, hits.last().unwrap())
9355:             .await
9356:             .ok_or_else(|| Fault::refuse(CHANGED))?;
9357:         // A provider can skip ancestors in a hit reply. The whole owned
9358:         // route must still contain the observed hits in order.
9359:         let mut ancestors = route.iter();
9360:         require(
9361:             hits.iter().all(|hit| ancestors.any(|path| path == hit)),
9362:             CHANGED,
9363:         )?;
9364:         let mut clip = surface;
9365:         let mut roles = Vec::new();
9366:         for pair in route.windows(2) {
9367:             let (parent, path) = (&pair[0], &pair[1]);
9368:             let raw: u32 = call(bus, app, path, ACC, "GetRole", &()).await?;
9369:             if raw == Role::RootPane as u32 {
9370:                 require(
9371:                     atspi::bounded_children(bus, app, parent)
9372:                         .await
9373:                         .iter()
9374:                         .any(|child| child.path_as_str() == path),
9375:                     CHANGED,
9376:                 )?;
9377:                 let parent = atspi::component_extents(bus, app, parent, CoordType::Window)
9378:                     .await
9379:                     .map_err(|_| Fault::refuse(CHANGED))?;
9380:                 let pane = atspi::component_extents(bus, app, path, CoordType::Window)
9381:                     .await
9382:                     .map_err(|_| Fault::refuse(CHANGED))?;
9383:                 require(atspi::embedded_pane(clip, parent, pane), CHANGED)?;
9384:                 require(atspi::contains(pane, (point.0, point.1, 1, 1)), CHANGED)?;
9385:                 clip = pane;
9386:             }
9387:             roles.push((path, raw));
9388:         }
9389:         for (path, raw) in roles.into_iter().rev() {
9390:             let role = Role::try_from(raw).map_err(Fault::runtime)?;
9391:             let states: StateSet = call(bus, app, path, ACC, "GetState", &()).await?;
9392:             require(visible(states), CHANGED)?;
9393:             let kind = if states.contains(State::Editable) {
9394:                 Some("editable")
9395:             } else {
9396:                 control_role(role)
9397:             };
9398:             if let Some(kind) = kind {
9399:                 // AXP1 r2: an editable follows the observation's rule; a
9400:                 // control still needs Sensitive.
9401:                 let sensitive = if kind == "editable" {
9402:                     atspi::editable_sensitive(states, raw)
9403:                 } else {
9404:                     states.contains(State::Sensitive)
9405:                 };
9406:                 require(sensitive, CHANGED)?;
9407:                 return Ok((path.clone(), role, states, kind));
9408:             }
9409:         }
9410:         Err(Fault::refuse(CHANGED))
9411:     }
9412: 
9413:     /// The Parent of `path` in the same application, if it names a live object.
9414:     async fn parent_of(bus: &Connection, app: &str, path: &str) -> Option<String> {
9415:         let parent =
9416:             ObjectRefOwned::try_from(property(bus, app, path, "Parent").await.ok()?).ok()?;
9417:         (!parent.is_null() && parent.path_as_str() != NULL && parent.name_as_str() == Some(app))
9418:             .then(|| parent.path_as_str().to_owned())
9419:     }
9420: 
9421:     /// The bounded route to `start`, even when a toolkit reports an orphaned
9422:     /// duplicate of an ancestor and only its forward edge joins the window.
9423:     async fn in_window(
9424:         bus: &Connection,
9425:         app: &str,
9426:         window: &str,
9427:         start: &str,
9428:     ) -> Option<Vec<String>> {
9429:         const LEVELS: usize = 4;
9430:         const LISTS: usize = 64;
9431:         let mut chain = vec![start.to_owned()];
9432:         for distance in 0..=atspi::PROGRAM_WALK_DEPTH {
9433:             let cursor = chain.last().unwrap();
9434:             if cursor == window {
9435:                 chain.reverse();
9436:                 return Some(chain);
9437:             }
9438:             if distance == atspi::PROGRAM_WALK_DEPTH {
9439:                 break;
9440:             }
9441:             match parent_of(bus, app, cursor).await {
9442:                 Some(parent) if !chain.contains(&parent) => chain.push(parent),
9443:                 _ => break,
9444:             }
9445:         }
9446:         let mut queue = VecDeque::from([(window.to_owned(), 0)]);
9447:         let mut parents = HashMap::from([(window.to_owned(), None)]);
9448:         for _ in 0..LISTS {
9449:             let (node, depth) = queue.pop_front()?;
9450:             for child in atspi::bounded_children(bus, app, &node).await {
9451:                 let child = child.path_as_str();
9452:                 if child == NULL || parents.contains_key(child) {
9453:                     continue;
9454:                 }
9455:                 parents.insert(child.to_owned(), Some(node.clone()));
9456:                 if let Some(up) = chain.iter().position(|ancestor| ancestor == child)
9457:                     && depth + 1 + up <= atspi::PROGRAM_WALK_DEPTH
9458:                 {
9459:                     let mut route = vec![child.to_owned()];
9460:                     let mut current = child;
9461:                     while let Some(parent) = parents[current].as_deref() {
9462:                         route.push(parent.to_owned());
9463:                         current = parent;
9464:                     }
9465:                     if route.iter().all(|prefix| !chain[..up].contains(prefix)) {
9466:                         route.reverse();
9467:                         route.extend(chain[..up].iter().rev().cloned());
9468:                         return Some(route);
9469:                     }
9470:                 }
9471:                 if depth + 1 < LEVELS {
9472:                     queue.push_back((child.to_owned(), depth + 1));
9473:                 }
9474:             }
9475:         }
9476:         None
9477:     }
9478: 
9479:     async fn verify_editable(
9480:         bus: &Connection,
9481:         app: &str,
9482:         window: &str,
9483:         path: &str,
9484:     ) -> Result<(String, Role, StateSet, &'static str)> {
9485:         require(path != window, CHANGED)?;
9486:         let raw: u32 = call(bus, app, path, ACC, "GetRole", &()).await?;
9487:         let role = Role::try_from(raw).map_err(Fault::runtime)?;
9488:         let states: StateSet = call(bus, app, path, ACC, "GetState", &()).await?;
9489:         require(
9490:             visible(states)
9491:                 && states.contains(State::Editable)
9492:                 && atspi::editable_sensitive(states, raw),
9493:             CHANGED,
9494:         )?;
9495:         require(in_window(bus, app, window, path).await.is_some(), CHANGED)?;
9496:         Ok((path.to_owned(), role, states, "editable"))
9497:     }
9498: 
```
