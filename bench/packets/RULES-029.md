# src/x11.rs, lines 4895 to 5544, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/x11.rs

```text
4895:     fn prove_raw(&self, delivered: &[u32]) -> Result<()> {
4896:         require(
4897:             delivered.len() == self.expected.len()
4898:                 && (1..=MAX_RECORDED_INPUT_EVENTS).contains(&delivered.len()),
4899:             "invalid_raw_input",
4900:         )?;
4901:         let mut events = self.expected.iter().zip(delivered);
4902:         let mut notifications = 0;
4903:         for _ in 0..MAX_RECORD_REPLIES {
4904:             let Some(packet) = self.record.observer.poll_for_raw_event()? else {
4905:                 return require(events.next().is_none(), "missing_raw_input");
4906:             };
4907:             if packet.len() == 32 && packet[0] == MAPPING_NOTIFY_EVENT {
4908:                 notifications += 1;
4909:                 require(notifications <= MAX_RAW_NOTIFICATIONS, "invalid_raw_input")?;
4910:                 continue;
4911:             }
4912:             #[cfg(test)]
4913:             require(
4914:                 !self.record.motionless
4915:                     || packet.len() < 32
4916:                     || packet[0] != GE_GENERIC_EVENT
4917:                     || packet[1] != self.record.xi
4918:                     || wire_u16(&packet, 8) != xinput::RAW_MOTION_EVENT,
4919:                 rest::MOTION,
4920:             )?;
4921:             let (&(kind, code), &time) = events
4922:                 .next()
4923:                 .ok_or_else(|| Fault::refuse("invalid_raw_input"))?;
4924:             require(
4925:                 (32..=MAX_RECORD_BYTES).contains(&packet.len())
4926:                     && packet[0] == GE_GENERIC_EVENT
4927:                     && packet[1] == self.record.xi
4928:                     && packet.len() == 32 + 4 * wire_u32(&packet, 4) as usize
4929:                     && wire_u16(&packet, 8)
4930:                         == xinput::RAW_KEY_PRESS_EVENT + u16::from(kind - KEY_PRESS_EVENT)
4931:                     && self.virtual_device(wire_u16(&packet, 10))
4932:                     && wire_u32(&packet, 12) == time
4933:                     && wire_u32(&packet, 16) == u32::from(code)
4934:                     && wire_u16(&packet, 20) == self.device.1
4935:                     && wire_u32(&packet, 24) == 0,
4936:                 "invalid_raw_input",
4937:             )?;
4938:             let masks_end = 32 + 4 * usize::from(wire_u16(&packet, 22));
4939:             let masks = packet
4940:                 .get(32..masks_end)
4941:                 .ok_or_else(|| Fault::refuse("invalid_raw_input"))?;
4942:             let values: usize = masks.iter().map(|byte| byte.count_ones() as usize).sum();
4943:             require(packet.len() == masks_end + 16 * values, "invalid_raw_input")?;
4944:         }
4945:         Err(Fault::refuse("invalid_raw_input"))
4946:     }
4947: }
4948: 
4949: pub(crate) fn sibling_reply<T>(
4950:     id: u32,
4951:     reply: std::result::Result<T, x11rb::errors::ReplyError>,
4952: ) -> Result<Option<T>> {
4953:     match reply.map_err(|e| target_error(id, e)) {
4954:         Ok(value) => Ok(Some(value)),
4955:         Err(e) if e.code == "stale_target" => Ok(None),
4956:         Err(e) => Err(e),
4957:     }
4958: }
4959: pub fn unobscured(x: &X, w: &Witness) -> Result<()> {
4960:     overlapped(x, w, |_| Ok(false))
4961: }
4962: pub(crate) fn owned_pixels(x: &X, id: u32, owned: impl Fn(u32) -> bool) -> Result<()> {
4963:     checked_pixels(x, id, |child| Ok(client_pid(x, child)?.is_some_and(&owned)))
4964: }
4965: 
4966: fn checked_pixels(x: &X, id: u32, owned: impl Fn(u32) -> Result<bool>) -> Result<()> {
4967:     let mut todo = vec![id];
4968:     let mut visited = 0;
4969:     while let Some(id) = todo.pop() {
4970:         let tree = x.query_tree(id)?.reply().map_err(|e| target_error(id, e))?;
4971:         for child in tree.children {
4972:             let Some(a) = sibling_reply(child, x.get_window_attributes(child)?.reply())? else {
4973:                 continue;
4974:             };
4975:             if a.map_state == MapState::VIEWABLE && a.class == WindowClass::INPUT_OUTPUT {
4976:                 match owned(child) {
4977:                     Ok(owned) => require(owned, "foreign_drawable")?,
4978:                     Err(e) if e.code == "stale_target" => continue,
4979:                     Err(e) => return Err(e),
4980:                 }
4981:                 todo.push(child);
4982:             }
4983:             visited += 1;
4984:             require(visited <= 4096, "window_limit")?;
4985:         }
4986:     }
4987:     Ok(())
4988: }
4989: /// Refuse clipping and every viewable sibling above `w` or an ancestor that overlaps it,
4990: /// unless `allowed` admits that sibling.
4991: pub(crate) fn overlapped(
4992:     x: &X,
4993:     w: &Witness,
4994:     mut allowed: impl FnMut(u32) -> Result<bool>,
4995: ) -> Result<()> {
4996:     intersections(x, w, |id, _| allowed(id))
4997: }
4998: 
4999: pub(crate) type SurfaceRect = [i64; 4];
5000: 
5001: pub(crate) fn covers([left, top, right, bottom]: SurfaceRect, [x, y]: [i64; 2]) -> bool {
5002:     (left..right).contains(&x) && (top..bottom).contains(&y)
5003: }
5004: 
5005: /// A popup with a foreign child is an obstacle.
5006: fn cover_fault(e: Fault) -> Fault {
5007:     if e.code == "foreign_drawable" {
5008:         Fault::refuse("drawable_obscured")
5009:     } else {
5010:         e
5011:     }
5012: }
5013: 
5014: /// The popups of a Program over its window `w`, under a server grab. `owned` proves the process
5015: /// of the client that XRes names, for each popup and its children. `other` judges any other cover.
5016: /// While a client holds an input grab, a popup is a menu or a list and still refuses.
5017: pub(crate) fn program_popups(
5018:     x: &X,
5019:     w: &Witness,
5020:     owned: impl Fn(u32) -> bool,
5021:     mut other: impl FnMut(u32) -> Result<bool>,
5022: ) -> Result<Vec<SurfaceRect>> {
5023:     let mut popups = Vec::new();
5024:     intersections(x, w, |id, rect| {
5025:         let attributes = x
5026:             .get_window_attributes(id)?
5027:             .reply()
5028:             .map_err(|e| target_error(id, e))?;
5029:         if !attributes.override_redirect || !client_pid(x, id)?.is_some_and(&owned) {
5030:             return other(id);
5031:         }
5032:         owned_pixels(x, id, &owned).map_err(cover_fault)?;
5033:         popups.push(rect);
5034:         Ok(popups.len() <= 16)
5035:     })?;
5036:     if !popups.is_empty() {
5037:         // A grab on an unmapped window never activates, so no client sees an event. The server
5038:         // answers AlreadyGrabbed first if another client holds the device.
5039:         let (probe, mode) = (x.generate_id().map_err(Fault::runtime)?, GrabMode::ASYNC);
5040:         let (events, now) = (EventMask::NO_EVENT, x11rb::CURRENT_TIME);
5041:         let (class, aux) = (WindowClass::INPUT_ONLY, CreateWindowAux::new());
5042:         x.create_window(0, probe, root(x), 0, 0, 1, 1, 0, class, 0, &aux)?
5043:             .check()?;
5044:         let keyboard = x.grab_keyboard(false, probe, now, mode, mode)?.reply()?;
5045:         let pointer = x
5046:             .grab_pointer(false, probe, events, mode, mode, 0u32, 0u32, now)?
5047:             .reply()?;
5048:         x.destroy_window(probe)?.check()?;
5049:         require(
5050:             [keyboard.status, pointer.status] == [GrabStatus::NOT_VIEWABLE; 2],
5051:             "drawable_obscured",
5052:         )?;
5053:     }
5054:     Ok(popups)
5055: }
5056: 
5057: /// Validate the browser rectangle under a server grab. Resource ownership comes from
5058: /// XRes, including for popups and their viewable children.
5059: pub(crate) fn browser_surface(x: &X, w: &Witness) -> Result<Vec<SurfaceRect>> {
5060:     require(w.parent == root(x), "stale_geometry")?;
5061:     require(start(w.pid)? == w.start_time, "stale_process")?;
5062:     live(x, w, false)?;
5063:     let clients = res::query_clients(x)?.reply()?.clients;
5064:     let client = |id| {
5065:         let mut matches = clients
5066:             .iter()
5067:             .filter(|row| id & !row.resource_mask == row.resource_base);
5068:         matches.next().filter(|_| matches.next().is_none())
5069:     };
5070:     let owner = client(w.xid).ok_or_else(|| Fault::refuse("target_mismatch"))?;
5071:     let same_client = |id| {
5072:         Ok(client(id).is_some_and(|row| {
5073:             row.resource_base == owner.resource_base && row.resource_mask == owner.resource_mask
5074:         }) && client_pid(x, id)? == Some(w.pid))
5075:     };
5076:     let mut popups = Vec::new();
5077:     intersections(x, w, |id, rect| {
5078:         let attrs = x
5079:             .get_window_attributes(id)?
5080:             .reply()
5081:             .map_err(|e| target_error(id, e))?;
5082:         if !attrs.override_redirect || !same_client(id)? {
5083:             return Ok(false);
5084:         }
5085:         checked_pixels(x, id, same_client).map_err(cover_fault)?;
5086:         popups.push(rect);
5087:         Ok(true)
5088:     })?;
5089:     checked_pixels(x, w.xid, same_client).map_err(cover_fault)?;
5090:     require(start(w.pid)? == w.start_time, "stale_process")?;
5091:     focus(x, w.xid)?;
5092:     Ok(popups)
5093: }
5094: 
5095: // browser_surface has already checked override-redirect, XRes client and
5096: // PID (including children), and focus in the browser tree under this grab.
5097: pub(crate) fn browser_tooltips(
5098:     x: &X,
5099:     w: &Witness,
5100:     mut suggestion: Option<SurfaceRect>,
5101:     mut visit: impl FnMut(u32, SurfaceRect),
5102: ) -> Result<()> {
5103:     let kind = x.intern_atom(true, b"_NET_WM_WINDOW_TYPE")?.reply()?.atom;
5104:     let tooltip = x
5105:         .intern_atom(true, b"_NET_WM_WINDOW_TYPE_TOOLTIP")?
5106:         .reply()?
5107:         .atom;
5108:     let notification = if suggestion.is_some() {
5109:         x.intern_atom(true, b"_NET_WM_WINDOW_TYPE_NOTIFICATION")?
5110:             .reply()?
5111:             .atom
5112:     } else {
5113:         0
5114:     };
5115:     require(kind != 0, "unproved_browser_popup")?;
5116:     intersections(x, w, |id, rect| {
5117:         let property = x
5118:             .get_property(false, id, kind, AtomEnum::ATOM, 0, 1)?
5119:             .reply()?;
5120:         let is_type = |atom| {
5121:             atom != 0
5122:                 && property.bytes_after == 0
5123:                 && property.value32().is_some_and(|atoms| atoms.eq([atom]))
5124:         };
5125:         if is_type(tooltip) {
5126:             visit(id, rect);
5127:         } else {
5128:             require(is_type(notification), "unproved_browser_popup")?;
5129:             let [left, top, right, bottom] = suggestion
5130:                 .take()
5131:                 .ok_or_else(|| Fault::refuse("unproved_browser_popup"))?;
5132:             let [l, t, r, b] = rect;
5133:             // A native suggestion window is attached above or below the
5134:             // focused field, with its midpoint inside the field's width.
5135:             require(
5136:                 (left..right).contains(&((l + r) / 2))
5137:                     && ((0..=2).contains(&(t - bottom)) || (0..=2).contains(&(top - b))),
5138:                 "unproved_browser_popup",
5139:             )?;
5140:             let role = x.intern_atom(true, b"WM_WINDOW_ROLE")?.reply()?.atom;
5141:             require(role != 0, "unproved_browser_popup")?;
5142:             let role = x
5143:                 .get_property(false, id, role, AtomEnum::STRING, 0, 2)?
5144:                 .reply()?;
5145:             require(
5146:                 role.bytes_after == 0 && role.value == b"popup",
5147:                 "unproved_browser_popup",
5148:             )?;
5149:         }
5150:         Ok(true)
5151:     })
5152: }
5153: 
5154: /// Called under the same grab as browser_surface and browser_tooltips, only
5155: /// for an owned Chrome pipe. Never move a pointer that has left the field.
5156: pub(crate) fn park_owned_pointer(
5157:     x: &X,
5158:     w: &Witness,
5159:     field: SurfaceRect,
5160:     popups: &[SurfaceRect],
5161:     candidates: &[[i64; 2]],
5162:     stage: Option<&'static str>,
5163:     admit: impl FnOnce() -> Result<()>,
5164: ) -> Result<bool> {
5165:     let Some(&[px, py]) = candidates
5166:         .iter()
5167:         .find(|&&point| !covers(field, point) && !popups.iter().any(|&rect| covers(rect, point)))
5168:     else {
5169:         return Ok(false);
5170:     };
5171:     let pointer = x.query_pointer(w.xid)?.reply()?;
5172:     if !pointer.same_screen
5173:         || !covers(field, [pointer.win_x.into(), pointer.win_y.into()])
5174:         || u16::from(pointer.mask) != 0
5175:         || x.query_keymap()?.reply()?.keys != [0; 32]
5176:         || x.extension_information(xtest::X11_EXTENSION_NAME)?
5177:             .is_none()
5178:     {
5179:         return Ok(false);
5180:     }
5181:     let point = hit(
5182:         x,
5183:         w,
5184:         px.try_into().map_err(Fault::runtime)?,
5185:         py.try_into().map_err(Fault::runtime)?,
5186:         |pid| pid == w.pid,
5187:     )?;
5188:     pointer_idle(x, w.xid)?;
5189:     admit()?;
5190:     let park = || {
5191:         inject(x, MOTION_NOTIFY_EVENT, 0, point)?;
5192:         let after = x.query_pointer(root(x))?.reply()?;
5193:         require(
5194:             after.same_screen
5195:                 && (after.root_x, after.root_y) == point
5196:                 && u16::from(after.mask) == 0,
5197:             "stale_geometry",
5198:         )?;
5199:         Ok(true)
5200:     };
5201:     // A run seal admits only the timing-v1 stages, so its caller passes None
5202:     // and the motion stays inside the enclosing stage.
5203:     match stage {
5204:         Some(stage) => crate::authority::timed(stage, park),
5205:         None => park(),
5206:     }
5207: }
5208: 
5209: pub(crate) fn capture_browser(
5210:     x: &X,
5211:     w: &Witness,
5212:     popups: &mut Vec<SurfaceRect>,
5213: ) -> Result<(Vec<u8>, u8, u64, u64)> {
5214:     grabbed(x, || {
5215:         *popups = browser_surface(x, w)?;
5216:         captured_screen(x, w)
5217:     })
5218: }
5219: 
5220: /// The screen where `w` is, with the popups above it.
5221: pub(crate) fn captured_screen(x: &X, w: &Witness) -> Result<(Vec<u8>, u8, u64, u64)> {
5222:     let screen = &x.setup().roots[0];
5223:     capture_rectangle(
5224:         x,
5225:         w,
5226:         screen.root,
5227:         (w.x, w.y),
5228:         (w.width, w.height),
5229:         (screen.root_depth, screen.root_visual),
5230:     )
5231: }
5232: 
5233: fn intersections(
5234:     x: &X,
5235:     w: &Witness,
5236:     allowed: impl FnMut(u32, SurfaceRect) -> Result<bool>,
5237: ) -> Result<()> {
5238:     overlaps(x, w, false, allowed)
5239: }
5240: 
5241: /// `input_only` also visits windows that take input without painting.
5242: fn overlaps(
5243:     x: &X,
5244:     w: &Witness,
5245:     input_only: bool,
5246:     mut allowed: impl FnMut(u32, SurfaceRect) -> Result<bool>,
5247: ) -> Result<()> {
5248:     let screen = &x.setup().roots[0];
5249:     let (left, top) = (i32::from(w.x), i32::from(w.y));
5250:     let right = left + i32::from(w.width);
5251:     let bottom = top + i32::from(w.height);
5252:     require(
5253:         left >= 0
5254:             && top >= 0
5255:             && right <= i32::from(screen.width_in_pixels)
5256:             && bottom <= i32::from(screen.height_in_pixels),
5257:         "drawable_clipped",
5258:     )?;
5259:     let mut id = w.xid;
5260:     while id != screen.root {
5261:         let parent = parent(x, id)?;
5262:         let siblings = x
5263:             .query_tree(parent)?
5264:             .reply()
5265:             .map_err(|e| target_error(parent, e))?
5266:             .children;
5267:         let pos = siblings
5268:             .iter()
5269:             .position(|&s| s == id)
5270:             .ok_or_else(|| Fault::refuse("stale_target"))?;
5271:         for &above in &siblings[pos + 1..] {
5272:             let Some(a) = sibling_reply(above, x.get_window_attributes(above)?.reply())? else {
5273:                 continue;
5274:             };
5275:             if a.map_state != MapState::VIEWABLE
5276:                 || (a.class == WindowClass::INPUT_ONLY && !input_only)
5277:             {
5278:                 continue;
5279:             }
5280:             let Some(g) = sibling_reply(above, x.get_geometry(above)?.reply())? else {
5281:                 continue;
5282:             };
5283:             let Some(p) = sibling_reply(
5284:                 above,
5285:                 x.translate_coordinates(above, screen.root, 0, 0)?.reply(),
5286:             )?
5287:             else {
5288:                 continue;
5289:             };
5290:             let (px, py, b) = (
5291:                 i32::from(p.dst_x),
5292:                 i32::from(p.dst_y),
5293:                 i32::from(g.border_width),
5294:             );
5295:             let l = (px - b).max(left);
5296:             let t = (py - b).max(top);
5297:             let r = (px + i32::from(g.width) + b).min(right);
5298:             let b = (py + i32::from(g.height) + b).min(bottom);
5299:             if l < r && t < b {
5300:                 let rect = [l - left, t - top, r - left, b - top].map(i64::from);
5301:                 require(allowed(above, rect)?, "drawable_obscured")?;
5302:             }
5303:         }
5304:         id = parent;
5305:     }
5306:     Ok(())
5307: }
5308: #[cfg(test)]
5309: #[allow(unused_macros)]
5310: macro_rules! x11_unit_tests {
5311:     () => {};
5312: }
5313: 
5314: #[cfg(test)]
5315: pub(crate) mod tests {
5316:     use super::*;
5317:     use std::{
5318:         io::{BufRead, BufReader},
5319:         os::{
5320:             linux::net::SocketAddrExt,
5321:             unix::net::{SocketAddr, UnixListener},
5322:         },
5323:         process::{Child, Command, Stdio},
5324:         sync::{Mutex, MutexGuard, mpsc},
5325:         time::Duration,
5326:     };
5327: 
5328:     static XVFB: Mutex<()> = Mutex::new(());
5329: 
5330:     pub(crate) const XMESSAGE: &str = "/usr/bin/xmessage";
5331: 
5332:     pub(crate) fn require_xmessage(test: &str) -> bool {
5333:         use rustix::fs::{Access, access};
5334:         use std::io::Write;
5335: 
5336:         let strict = std::env::var_os("STANDPOINT_REQUIRE_ENV_TESTS").is_some();
5337:         let installed = Path::new(XMESSAGE).is_file() && access(XMESSAGE, Access::EXEC_OK).is_ok();
5338:         // The fixture launches the pinned binary. Qualification also respects PATH omissions.
5339:         let visible_on_path = || {
5340:             std::env::var_os("PATH").is_some_and(|path| {
5341:                 std::env::split_paths(&path).any(|dir| {
5342:                     let candidate = dir.join("xmessage");
5343:                     candidate.is_file() && access(candidate, Access::EXEC_OK).is_ok()
5344:                 })
5345:             })
5346:         };
5347:         if installed && (!strict || visible_on_path()) {
5348:             return true;
5349:         }
5350:         assert!(
5351:             !strict,
5352:             "{test}: {XMESSAGE} is required when STANDPOINT_REQUIRE_ENV_TESTS is set"
5353:         );
5354:         // Write directly to stderr so libtest exposes the skip on successful tests.
5355:         writeln!(std::io::stderr(), "SKIP {test}: {XMESSAGE} unavailable")
5356:             .expect("could not report the xmessage prerequisite skip");
5357:         false
5358:     }
5359: 
5360:     thread_local! {
5361:         pub(super) static FAIL_DRAG_MOVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
5362:         static HOVER_AFTER_DRAIN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
5363:         static PING_CONTEXT: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
5364:         static PING_BAD_START: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
5365:         static PING_ENABLE_UNSENT: std::cell::Cell<bool> =
5366:             const { std::cell::Cell::new(false) };
5367:     }
5368: 
5369:     pub(crate) fn fail_next_drag_move() {
5370:         FAIL_DRAG_MOVE.set(true);
5371:     }
5372: 
5373:     pub(crate) fn fail_next_hover_after_drain() {
5374:         HOVER_AFTER_DRAIN.set(true);
5375:     }
5376: 
5377:     pub(crate) fn fail_next_ping_start() {
5378:         PING_BAD_START.set(true);
5379:     }
5380: 
5381:     pub(crate) fn fail_next_ping_enable() {
5382:         PING_ENABLE_UNSENT.set(true);
5383:     }
5384: 
5385:     pub(crate) fn ping_context_id() -> u32 {
5386:         PING_CONTEXT.with(|id| id.get())
5387:     }
5388: 
5389:     /// Move the pointer off the receiver after a clean drain.
5390:     pub(super) fn hover_after_drain(x: &X) -> Result<()> {
5391:         if HOVER_AFTER_DRAIN.replace(false) {
5392:             inject(x, MOTION_NOTIFY_EVENT, 0, (210, 210))?;
5393:         }
5394:         Ok(())
5395:     }
5396: 
5397:     pub(super) fn ping_context(context: u32) {
5398:         PING_CONTEXT.with(|id| id.set(context));
5399:     }
5400: 
5401:     /// Refuse the enable before it leaves this client.
5402:     pub(super) fn ping_enable_unsent() -> bool {
5403:         PING_ENABLE_UNSENT.replace(false)
5404:     }
5405: 
5406:     /// Corrupt a real RECORD_START reply so that its validation refuses.
5407:     pub(super) fn ping_start(mut start: Vec<u8>) -> Vec<u8> {
5408:         if PING_BAD_START.replace(false) && !start.is_empty() {
5409:             start[1] = 0;
5410:         }
5411:         start
5412:     }
5413: 
5414:     pub(crate) struct TestDisplay {
5415:         pub(crate) work: PathBuf,
5416:         n: u16,
5417:         auth: [u8; 16],
5418:         server: Child,
5419:         _reservation: UnixListener,
5420:         _serial: MutexGuard<'static, ()>,
5421:     }
5422: 
5423:     impl TestDisplay {
5424:         pub(crate) fn new() -> Self {
5425:             Self::with_args(&[])
5426:         }
5427:         pub(crate) fn raster() -> Self {
5428:             Self::new()
5429:         }
5430:         pub(crate) fn without_record() -> Self {
5431:             Self::with_args(&["-extension", "RECORD"])
5432:         }
5433:         fn with_args(args: &[&str]) -> Self {
5434:             use std::os::unix::fs::DirBuilderExt;
5435:             let _serial = XVFB.lock().unwrap_or_else(|e| e.into_inner());
5436:             let (n, reservation) = Self::reserve();
5437:             let work = std::env::temp_dir().join(format!("sp-modal-{}", crate::token().unwrap()));
5438:             fs::DirBuilder::new().mode(0o700).create(&work).unwrap();
5439:             let auth: [u8; 16] = crate::token().unwrap().as_bytes()[..16].try_into().unwrap();
5440:             write_auth(&work.join("auth"), n, &auth).unwrap();
5441:             let server = Command::new("/usr/bin/Xvfb")
5442:                 .env_clear()
5443:                 .args([
5444:                     &format!(":{n}"),
5445:                     "-displayfd",
5446:                     "1",
5447:                     "-nolisten",
5448:                     "tcp",
5449:                     "-auth",
5450:                 ])
5451:                 .arg(work.join("auth"))
5452:                 .args(["-screen", "0", "640x480x24"])
5453:                 .args(args)
5454:                 .stdout(Stdio::piped())
5455:                 .spawn()
5456:                 .unwrap();
5457:             let mut display = Self {
5458:                 work,
5459:                 n,
5460:                 auth,
5461:                 server,
5462:                 _reservation: reservation,
5463:                 _serial,
5464:             };
5465:             let stdout = display.server.stdout.take().unwrap();
5466:             let (ready, wait) = mpsc::channel();
5467:             std::thread::spawn(move || {
5468:                 let mut line = String::new();
5469:                 let result = BufReader::new(stdout).read_line(&mut line).map(|_| line);
5470:                 let _ = ready.send(result);
5471:             });
5472:             let line = wait
5473:                 .recv_timeout(Duration::from_secs(8))
5474:                 .expect("Xvfb readiness deadline")
5475:                 .expect("Xvfb displayfd read");
5476:             assert_eq!(line.trim(), n.to_string(), "Xvfb readiness on :{n}");
5477:             display
5478:         }
5479: 
5480:         fn reserve() -> (u16, UnixListener) {
5481:             let until = Instant::now() + Duration::from_secs(8);
5482:             loop {
5483:                 for n in 150..=155 {
5484:                     // Use the same abstract address as standpoint.session._reserve_display.
5485:                     let address =
5486:                         SocketAddr::from_abstract_name(format!("standpoint-display-{n}")).unwrap();
5487:                     let reservation = match UnixListener::bind_addr(&address) {
5488:                         Ok(reservation) => reservation,
5489:                         Err(e) if e.kind() == io::ErrorKind::AddrInUse => continue,
5490:                         Err(e) => panic!("Xvfb reservation on :{n}: {e}"),
5491:                     };
5492:                     if crate::environment::tests::display_unused(n) {
5493:                         return (n, reservation);
5494:                     }
5495:                 }
5496:                 assert!(
5497:                     crate::authority::retry_poll(until),
5498:                     "no free Xvfb display in :150–:155"
5499:                 );
5500:             }
5501:         }
5502:         pub(crate) fn connect(&self) -> X {
5503:             deadline(Instant::now() + Duration::from_secs(8));
5504:             connect(self.n, &self.auth, Some(self.server.id())).unwrap()
5505:         }
5506:         pub(crate) fn identity(&self) -> (u16, [u8; 16], (u32, u64)) {
5507:             let pid = self.server.id();
5508:             (self.n, self.auth, (pid, start(pid).unwrap()))
5509:         }
5510:     }
5511: 
5512:     impl Drop for TestDisplay {
5513:         fn drop(&mut self) {
5514:             if self.server.try_wait().unwrap().is_none() {
5515:                 let pid = rustix::process::Pid::from_raw(self.server.id() as i32).unwrap();
5516:                 let _ = rustix::process::kill_process(pid, rustix::process::Signal::TERM);
5517:             }
5518:             let _ = self.server.wait();
5519:             fs::remove_dir_all(&self.work).unwrap();
5520:         }
5521:     }
5522: 
5523:     pub(crate) fn key_for(x: &X, symbol: impl Into<u32>) -> u8 {
5524:         keycode(x).unwrap()(symbol.into()).unwrap().0
5525:     }
5526: 
5527:     pub(crate) fn window(x: &X, parent: u32, at: i16, class: WindowClass) -> u32 {
5528:         let w = x.generate_id().unwrap();
5529:         let options = CreateWindowAux::new();
5530:         let options = if class == WindowClass::INPUT_OUTPUT {
5531:             options.background_pixel(0x224466)
5532:         } else {
5533:             options
5534:         };
5535:         x.create_window(0, w, parent, at, at, 120, 120, 0, class, 0, &options)
5536:             .unwrap()
5537:             .check()
5538:             .unwrap();
5539:         x.map_window(w).unwrap().check().unwrap();
5540:         w
5541:     }
5542: 
5543:     x11_unit_tests!();
5544: }
```
