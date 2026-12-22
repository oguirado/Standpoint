# src/x11.rs, lines 815 to 1715, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/x11.rs

```text
815:     struct Link {
816:         pid: Option<u32>,
817:         member: bool,
818:         hint: Hint,
819:     }
820: 
821:     let read_hint = |id, pid: Option<u32>, member: bool| match transient(x, id) {
822:         Ok(Some(parent)) => Ok(Hint::Parent(parent)),
823:         Ok(None) => Ok(Hint::Absent),
824:         // A proven foreign window cannot belong to an owned modal chain.
825:         // Keep malformed hints distinct from absence for exclusion and revalidation.
826:         Err(e)
827:             if !direct
828:                 && id != main
829:                 && pid.is_some()
830:                 && !member
831:                 && e.code == "invalid_transient" =>
832:         {
833:             Ok(Hint::MalformedForeign)
834:         }
835:         Err(e) => Err(e),
836:     };
837: 
838:     // The active top-level, the stacking order and the evidence below share one grab.
839:     let focus = x.get_input_focus()?.reply()?.focus;
840:     let active = if focus > 1 && focus != root(x) {
841:         top(x, focus)?
842:     } else {
843:         focus
844:     };
845:     let children = x.query_tree(root(x))?.reply()?.children;
846:     // Read every sibling before classifying any: until then a window that
847:     // fails a read could still be a link of a later candidate.
848:     let mut inventory = HashMap::new();
849:     let mut parents = HashSet::new();
850:     for &id in &children {
851:         let a = x
852:             .get_window_attributes(id)?
853:             .reply()
854:             .map_err(|e| target_error(id, e))?;
855:         if viewable_modal(&a) {
856:             let pid = client_pid(x, id)?;
857:             let member = pid.is_some_and(&owned);
858:             let hint = read_hint(id, pid, member)?;
859:             if let Hint::Parent(parent) = hint {
860:                 parents.insert(parent);
861:             }
862:             inventory.insert(id, Link { pid, member, hint });
863:         }
864:     }
865:     // Each later read must repeat the inventory: a window that disappears
866:     // must not mask a changed owner.
867:     let link = |id| -> Result<_> {
868:         let pid = client_pid(x, id)?;
869:         let member = pid.is_some_and(&owned);
870:         if let Some(prior) = inventory.get(&id) {
871:             require(
872:                 (pid, member) == (prior.pid, prior.member),
873:                 "target_mismatch",
874:             )?;
875:         }
876:         let hint = read_hint(id, pid, member)?;
877:         if let Some(prior) = inventory.get(&id) {
878:             require(hint == prior.hint, "target_mismatch")?;
879:         }
880:         let parent = match hint {
881:             Hint::Parent(parent) => Some(parent),
882:             Hint::Absent | Hint::MalformedForeign => None,
883:         };
884:         Ok((member, parent))
885:     };
886:     let mut deepest = (0, main);
887:     for id in children {
888:         let Some(prior) = inventory.get(&id) else {
889:             continue;
890:         };
891:         // The inventory proved this sibling is neither `main`, the active
892:         // window, a modal owner nor the link of one. Only its own failed read,
893:         // bound to its XID, is retired; a fault from walking an ancestry is not.
894:         if id != main
895:             && id != active
896:             && prior.pid.is_some()
897:             && prior.hint == Hint::Absent
898:             && !parents.contains(&id)
899:         {
900:             match link(id) {
901:                 Ok(_) => (),
902:                 Err(e) if e.code == "stale_target" && xres_vanished(x, id)? => (),
903:                 Err(e) => return Err(e),
904:             }
905:             continue;
906:         }
907:         if direct && id != main && !prior.member {
908:             link(id)?;
909:             require(prior.hint != Hint::Parent(main), "foreign_transient")?;
910:             continue;
911:         }
912:         match modal_path(x, main, id, link) {
913:             Ok(path) if !path.is_empty() => {
914:                 require(
915:                     !direct || path.len() == 1 && deepest.0 == 0,
916:                     "unjoined_effect",
917:                 )?;
918:                 if path.len() >= deepest.0 {
919:                     deepest = (path.len(), id);
920:                 }
921:             }
922:             Ok(_) => (),
923:             Err(e) if ["focus_mismatch", "foreign_transient"].contains(&e.code.as_str()) => {}
924:             Err(e) => return Err(e),
925:         }
926:     }
927:     require(x.get_input_focus()?.reply()?.focus == focus, "stale_focus")?;
928:     Ok(deepest.1)
929: }
930: pub fn captured(x: &X, w: &Witness) -> Result<(Vec<u8>, u8, u64, u64)> {
931:     capture_rectangle(
932:         x,
933:         w,
934:         w.xid,
935:         (0, 0),
936:         (w.width, w.height),
937:         (w.depth, w.visual),
938:     )
939: }
940: 
941: pub(crate) fn captured_region(
942:     x: &X,
943:     w: &Witness,
944:     (left, top, width, height): (u16, u16, u16, u16),
945: ) -> Result<Vec<u8>> {
946:     require(
947:         left.checked_add(width)
948:             .is_some_and(|right| right <= w.width)
949:             && top
950:                 .checked_add(height)
951:                 .is_some_and(|bottom| bottom <= w.height),
952:         "invalid_expectation_region",
953:     )?;
954:     let coordinate =
955:         |value| i16::try_from(value).map_err(|_| Fault::refuse("invalid_expectation_region"));
956:     let origin = (coordinate(left)?, coordinate(top)?);
957:     // GetImage samples the drawable without the X server cursor sprite.
958:     Ok(capture_rectangle(x, w, w.xid, origin, (width, height), (w.depth, w.visual))?.0)
959: }
960: 
961: fn capture_rectangle(
962:     x: &X,
963:     w: &Witness,
964:     drawable: u32,
965:     (left, top): (i16, i16),
966:     (width, height): (u16, u16),
967:     (depth, visual): (u8, u32),
968: ) -> Result<(Vec<u8>, u8, u64, u64)> {
969:     let raw = capture_image(
970:         x,
971:         w,
972:         drawable,
973:         (left, top),
974:         (width, height),
975:         (depth, visual),
976:     )?;
977:     let now = Instant::now();
978:     let rgb = frame::normalize(
979:         width,
980:         height,
981:         raw.format,
982:         raw.visual,
983:         raw.order,
984:         &raw.reply.data,
985:     )?;
986:     Ok((
987:         rgb,
988:         raw.format.bits_per_pixel,
989:         raw.capture_ns,
990:         frame::ns(now),
991:     ))
992: }
993: 
994: struct DrawableImage {
995:     reply: GetImageReply,
996:     format: Format,
997:     visual: Visualtype,
998:     order: ImageOrder,
999:     capture_ns: u64,
1000: }
1001: 
1002: fn capture_image(
1003:     x: &X,
1004:     w: &Witness,
1005:     drawable: u32,
1006:     (left, top): (i16, i16),
1007:     (width, height): (u16, u16),
1008:     (depth, visual): (u8, u32),
1009: ) -> Result<DrawableImage> {
1010:     frame::extent(width, height)?;
1011:     let now = Instant::now();
1012:     let image = x
1013:         .get_image(
1014:             ImageFormat::Z_PIXMAP,
1015:             drawable,
1016:             left,
1017:             top,
1018:             width,
1019:             height,
1020:             u32::MAX,
1021:         )?
1022:         .reply()
1023:         .map_err(|e| image_error_with(w.xid, e, || probe_image_match(x, w)))?;
1024:     let capture = frame::ns(now);
1025:     require(
1026:         image.depth == depth && image.visual == visual,
1027:         "visual_mismatch",
1028:     )?;
1029:     let setup = x.setup();
1030:     let fmt = setup
1031:         .pixmap_formats
1032:         .iter()
1033:         .find(|f| f.depth == image.depth)
1034:         .ok_or_else(|| Fault::refuse("unsupported_layout"))?;
1035:     let screen = &setup.roots[0];
1036:     let v = screen
1037:         .allowed_depths
1038:         .iter()
1039:         .filter(|d| d.depth == depth)
1040:         .flat_map(|d| &d.visuals)
1041:         .find(|v| v.visual_id == visual)
1042:         .ok_or_else(|| Fault::refuse("unsupported_visual"))?;
1043:     let v = if v.class == VisualClass::DIRECT_COLOR {
1044:         // Mesa GLX can choose DirectColor on bare Xvfb. With only the
1045:         // default TrueColor colormap installed, its masks describe the
1046:         // screen colors if they match the drawable's pixel layout.
1047:         let display = screen
1048:             .allowed_depths
1049:             .iter()
1050:             .filter(|d| d.depth == screen.root_depth)
1051:             .flat_map(|d| &d.visuals)
1052:             .find(|v| v.visual_id == screen.root_visual)
1053:             .ok_or_else(|| Fault::refuse("unsupported_visual"))?;
1054:         require(
1055:             display.class == VisualClass::TRUE_COLOR
1056:                 && (v.red_mask, v.green_mask, v.blue_mask)
1057:                     == (display.red_mask, display.green_mask, display.blue_mask)
1058:                 && x.list_installed_colormaps(drawable)?.reply()?.cmaps
1059:                     == [screen.default_colormap],
1060:             "unsupported_layout",
1061:         )?;
1062:         display
1063:     } else {
1064:         v
1065:     };
1066:     Ok(DrawableImage {
1067:         reply: image,
1068:         format: *fmt,
1069:         visual: *v,
1070:         order: setup.image_byte_order,
1071:         capture_ns: capture,
1072:     })
1073: }
1074: 
1075: #[derive(PartialEq, Eq)]
1076: struct HoverImageLayout {
1077:     extent: (u16, u16),
1078:     depth: u8,
1079:     visual: u32,
1080:     order: ImageOrder,
1081:     masks: [u32; 3],
1082:     pixel_bytes: usize,
1083:     stride: usize,
1084: }
1085: 
1086: pub(crate) struct HoverBaseline {
1087:     layout: HoverImageLayout,
1088:     data: Vec<u8>,
1089: }
1090: 
1091: impl HoverBaseline {
1092:     pub(crate) fn capture(x: &X, w: &Witness) -> Result<Self> {
1093:         // GetImage can return a valid subrectangle of a larger window.
1094:         let extent = (w.width, w.height);
1095:         let raw = capture_image(x, w, w.xid, (0, 0), extent, (w.depth, w.visual))?;
1096:         let geometry = x
1097:             .get_geometry(w.xid)?
1098:             .reply()
1099:             .map_err(|e| target_error(w.xid, e))?;
1100:         require(
1101:             (geometry.width, geometry.height) == extent && geometry.depth == w.depth,
1102:             "stale_geometry",
1103:         )?;
1104:         Self::from_image(extent, raw)
1105:     }
1106: 
1107:     fn from_image(extent: (u16, u16), raw: DrawableImage) -> Result<Self> {
1108:         let Format {
1109:             depth,
1110:             bits_per_pixel,
1111:             scanline_pad,
1112:         } = raw.format;
1113:         require(
1114:             raw.visual.class == VisualClass::TRUE_COLOR
1115:                 && matches!(raw.order, ImageOrder::LSB_FIRST | ImageOrder::MSB_FIRST)
1116:                 && matches!(bits_per_pixel, 16 | 24 | 32)
1117:                 && matches!(scanline_pad, 8 | 16 | 32)
1118:                 && depth > 0
1119:                 && depth <= bits_per_pixel
1120:                 && raw.reply.depth == depth,
1121:             "unsupported_layout",
1122:         )?;
1123:         let masks = [
1124:             raw.visual.red_mask,
1125:             raw.visual.green_mask,
1126:             raw.visual.blue_mask,
1127:         ];
1128:         for (i, &mask) in masks.iter().enumerate() {
1129:             require(
1130:                 mask != 0
1131:                     && mask.leading_zeros() >= 32 - u32::from(bits_per_pixel)
1132:                     && (mask >> mask.trailing_zeros())
1133:                         .checked_add(1)
1134:                         .is_some_and(|bits| bits.is_power_of_two())
1135:                     && masks[..i].iter().all(|other| mask & other == 0),
1136:                 "unsupported_visual",
1137:             )?;
1138:         }
1139:         let pixel_bytes = usize::from(bits_per_pixel / 8);
1140:         let stride =
1141:             (usize::from(extent.0) * pixel_bytes).next_multiple_of(usize::from(scanline_pad / 8));
1142:         let len = stride * usize::from(extent.1);
1143:         require(
1144:             raw.reply.data.len() == len.next_multiple_of(4),
1145:             "invalid_stride",
1146:         )?;
1147:         Ok(Self {
1148:             layout: HoverImageLayout {
1149:                 extent,
1150:                 depth,
1151:                 visual: raw.reply.visual,
1152:                 order: raw.order,
1153:                 masks,
1154:                 pixel_bytes,
1155:                 stride,
1156:             },
1157:             data: raw.reply.data,
1158:         })
1159:     }
1160: 
1161:     pub(crate) fn matches(&self, x: &X, w: &Witness) -> Result<bool> {
1162:         Ok(self.same_rgb(&Self::capture(x, w)?))
1163:     }
1164: 
1165:     fn same_rgb(&self, fresh: &Self) -> bool {
1166:         let layout = &self.layout;
1167:         if *layout != fresh.layout {
1168:             return false;
1169:         }
1170:         // Identical replies can use a byte comparison. If unused bits or padding
1171:         // differ, compare only the bits that belong to a pixel's RGB channels.
1172:         if self.data == fresh.data {
1173:             return true;
1174:         }
1175:         let bytes = layout.pixel_bytes;
1176:         let word_mask = layout.masks[0] | layout.masks[1] | layout.masks[2];
1177:         let mask = if layout.order == ImageOrder::LSB_FIRST {
1178:             word_mask.to_le_bytes()
1179:         } else {
1180:             (word_mask << (8 * (4 - bytes))).to_be_bytes()
1181:         };
1182:         let row_bytes = usize::from(layout.extent.0) * bytes;
1183:         let len = layout.stride * usize::from(layout.extent.1);
1184:         self.data[..len]
1185:             .chunks_exact(layout.stride)
1186:             .zip(fresh.data[..len].chunks_exact(layout.stride))
1187:             .all(|(before, after)| {
1188:                 let before = &before[..row_bytes];
1189:                 let after = &after[..row_bytes];
1190:                 before == after
1191:                     || before
1192:                         .chunks_exact(bytes)
1193:                         .zip(after.chunks_exact(bytes))
1194:                         .all(|(a, b)| {
1195:                             a.iter()
1196:                                 .zip(b)
1197:                                 .zip(mask)
1198:                                 .all(|((&a, &b), m)| (a ^ b) & m == 0)
1199:                         })
1200:             })
1201:     }
1202: }
1203: pub(crate) fn disconnect(x: &X) {
1204:     x.stream().1.store(true, Ordering::Relaxed);
1205:     let _ = rustix::net::shutdown(x.stream().0.as_fd(), rustix::net::Shutdown::Both);
1206: }
1207: 
1208: pub(crate) fn disconnected(x: &X) -> bool {
1209:     x.stream().1.load(Ordering::Relaxed)
1210: }
1211: 
1212: struct ServerGrab<'a>(Option<&'a X>);
1213: impl ServerGrab<'_> {
1214:     fn release(&mut self) -> Result<()> {
1215:         let Some(x) = self.0.take() else {
1216:             return Ok(());
1217:         };
1218:         let result = (|| -> Result<()> {
1219:             x.ungrab_server()?.check()?;
1220:             Ok(())
1221:         })();
1222:         if result.is_err() {
1223:             disconnect(x);
1224:         }
1225:         result
1226:     }
1227: }
1228: impl Drop for ServerGrab<'_> {
1229:     fn drop(&mut self) {
1230:         let _ = self.release();
1231:     }
1232: }
1233: pub fn grabbed<T>(x: &X, work: impl FnOnce() -> Result<T>) -> Result<T> {
1234:     let mut grab = ServerGrab(Some(x));
1235:     (|| -> Result<()> {
1236:         x.grab_server()?.check()?;
1237:         Ok(())
1238:     })()
1239:     .inspect_err(|_| disconnect(x))?;
1240:     let result = work();
1241:     grab.release()?;
1242:     result
1243: }
1244: 
1245: /// Probe current grab availability under the server grab.
1246: pub(crate) fn input_idle(x: &X, id: u32) -> Result<[u16; 4]> {
1247:     let mode = GrabMode::ASYNC;
1248:     let time = x11rb::CURRENT_TIME;
1249:     let k = x.grab_keyboard(false, id, time, mode, mode)?;
1250:     let keyboard = k.sequence_number() as u16;
1251:     require(k.reply()?.status == GrabStatus::SUCCESS, "stale_focus")?;
1252:     let k = x.ungrab_keyboard(time)?;
1253:     let ungrab_keyboard = k.sequence_number() as u16;
1254:     k.check().inspect_err(|_| disconnect(x))?;
1255:     let [pointer, ungrab_pointer] = pointer_idle(x, id)?;
1256:     Ok([keyboard, ungrab_keyboard, pointer, ungrab_pointer])
1257: }
1258: 
1259: fn pointer_idle(x: &X, id: u32) -> Result<[u16; 2]> {
1260:     let mode = GrabMode::ASYNC;
1261:     let time = x11rb::CURRENT_TIME;
1262:     let p = x.grab_pointer(false, id, EventMask::NO_EVENT, mode, mode, 0u32, 0u32, time)?;
1263:     let pointer = p.sequence_number() as u16;
1264:     require(p.reply()?.status == GrabStatus::SUCCESS, "stale_focus")?;
1265:     let p = x.ungrab_pointer(time)?;
1266:     let ungrab_pointer = p.sequence_number() as u16;
1267:     p.check().inspect_err(|_| disconnect(x))?;
1268:     Ok([pointer, ungrab_pointer])
1269: }
1270: pub struct Stroke {
1271:     codes: Vec<u8>,
1272: }
1273: impl Stroke {
1274:     pub(crate) fn event_count(&self) -> usize {
1275:         self.codes.len() * 2
1276:     }
1277: }
1278: /// Look up keysyms on keymap levels 0-1 once Shift and Control are proved modifiers.
1279: fn keycode(x: &X) -> Result<impl Fn(u32) -> Result<(u8, usize)>> {
1280:     let setup = x.setup();
1281:     let first = setup.min_keycode;
1282:     let map = x
1283:         .get_keyboard_mapping(first, setup.max_keycode - first + 1)?
1284:         .reply()?;
1285:     let mods = x.get_modifier_mapping()?.reply()?;
1286:     let per = mods.keycodes.len() / 8;
1287:     let find = move |sym: u32| {
1288:         map.keysyms
1289:             .chunks(usize::from(map.keysyms_per_keycode))
1290:             .enumerate()
1291:             .find_map(|(i, row)| {
1292:                 row.iter()
1293:                     .take(2)
1294:                     .position(|k| *k == sym)
1295:                     .map(|p| (first + i as u8, p))
1296:             })
1297:             .ok_or_else(|| Fault::refuse("unsupported_key"))
1298:     };
1299:     let shift = find(0xffe1)?.0;
1300:     let ctrl = find(0xffe3)?.0;
1301:     require(
1302:         per > 0
1303:             && mods.keycodes[..per].contains(&shift)
1304:             && mods.keycodes[2 * per..3 * per].contains(&ctrl),
1305:         "unsupported_modifier",
1306:     )?;
1307:     Ok(find)
1308: }
1309: /// Editor input: append `text` after Ctrl+End, or save with Ctrl+S when `text` is None.
1310: pub fn strokes(x: &X, text: Option<&str>) -> Result<Vec<Stroke>> {
1311:     let find = keycode(x)?;
1312:     match text {
1313:         Some(text) => typed(&find, text, true),
1314:         None => Ok(vec![Stroke {
1315:             codes: vec![find(0xffe3)?.0, find(b's'.into())?.0],
1316:         }]),
1317:     }
1318: }
1319: /// Visual input: type `text` at the caret, leaving caret and selection where the guest has them.
1320: pub fn text(x: &X, text: &str) -> Result<Vec<Stroke>> {
1321:     typed(&keycode(x)?, text, false)
1322: }
1323: /// Preflight level 0/1 strokes for the entire string before sending input.
1324: fn typed(
1325:     find: &impl Fn(u32) -> Result<(u8, usize)>,
1326:     text: &str,
1327:     append: bool,
1328: ) -> Result<Vec<Stroke>> {
1329:     let shift = find(0xffe1)?.0;
1330:     let ctrl = find(0xffe3)?.0;
1331:     let mut result = Vec::new();
1332:     require(!text.is_empty() && text.len() <= 1024, "invalid_text")?;
1333:     require(crate::action::valid_text(text, true), "unsupported_key")?;
1334:     if append {
1335:         result.push(Stroke {
1336:             codes: vec![ctrl, find(0xff57)?.0],
1337:         });
1338:     }
1339:     for c in text.chars() {
1340:         let sym = match c {
1341:             '\n' => 0xff0d,
1342:             c if u32::from(c) <= 0xff => u32::from(c),
1343:             c => 0x01000000 | u32::from(c),
1344:         };
1345:         let (k, level) = find(sym)?;
1346:         result.push(Stroke {
1347:             codes: if level == 1 { vec![shift, k] } else { vec![k] },
1348:         });
1349:     }
1350:     Ok(result)
1351: }
1352: /// One chord pressed in order and released in reverse; each key must sit on level 0.
1353: pub fn chord(x: &X, keysyms: &[u32]) -> Result<Stroke> {
1354:     let find = keycode(x)?;
1355:     let codes = keysyms.iter().map(|&sym| {
1356:         let (code, level) = find(sym)?;
1357:         require(level == 0, "unsupported_key")?;
1358:         Ok(code)
1359:     });
1360:     Ok(Stroke {
1361:         codes: codes.collect::<Result<_>>()?,
1362:     })
1363: }
1364: pub(crate) fn inject(x: &X, ty: u8, detail: u8, pos: (i16, i16)) -> Result<()> {
1365:     xtest::fake_input(x, ty, detail, 0, root(x), pos.0, pos.1, 0)?.check()?;
1366:     Ok(())
1367: }
1368: pub(crate) fn hit(
1369:     x: &X,
1370:     w: &Witness,
1371:     px: u16,
1372:     py: u16,
1373:     owned: impl Fn(u32) -> bool,
1374: ) -> Result<(i16, i16)> {
1375:     let hit = hit_path(x, w, px, py)?;
1376:     require(
1377:         client_pid(x, *hit.windows.last().unwrap())?.is_some_and(owned),
1378:         "foreign_receiver",
1379:     )?;
1380:     Ok(hit.point)
1381: }
1382: 
1383: #[derive(PartialEq, Eq)]
1384: pub(crate) struct Hit {
1385:     pub(crate) point: (i16, i16),
1386:     windows: Vec<u32>,
1387: }
1388: 
1389: impl Hit {
1390:     pub(crate) fn geometry(&self, x: &X) -> Result<Vec<[i32; 5]>> {
1391:         self.windows
1392:             .iter()
1393:             .map(|&id| {
1394:                 let g = x
1395:                     .get_geometry(id)?
1396:                     .reply()
1397:                     .map_err(|error| target_error(id, error))?;
1398:                 Ok([
1399:                     i32::from(g.x),
1400:                     i32::from(g.y),
1401:                     i32::from(g.width),
1402:                     i32::from(g.height),
1403:                     i32::from(g.border_width),
1404:                 ])
1405:             })
1406:             .collect()
1407:     }
1408: }
1409: 
1410: const MAX_PENDING_X_EVENTS: usize = 128;
1411: /// How long a page may take to start an HTML drag after the last motion.
1412: const DRAG_START: Duration = Duration::from_millis(250);
1413: /// Chrome repeats a resting drag position after about 350 ms. It drops only
1414: /// once the page has answered with an operation it accepts.
1415: const DRAG_ACCEPT: Duration = Duration::from_millis(600);
1416: /// Work time kept to return to the source and release after an expired hold.
1417: const DRAG_RELEASE: Duration = Duration::from_millis(100);
1418: const HOVER_DWELL: Duration = Duration::from_millis(450);
1419: const HOVER_DAMAGE_TEARDOWN: Duration = Duration::from_millis(100);
1420: 
1421: fn wait_x_event(
1422:     x: &X,
1423:     until: Instant,
1424:     window: Option<&StepWindow<'_>>,
1425: ) -> Result<Option<(Event, SequenceNumber)>> {
1426:     let until = END.get().map_or(until, |end| end.min(until));
1427:     let mut fds = [PollFd::from_borrowed_fd(
1428:         x.stream().0.as_fd(),
1429:         PollFlags::IN,
1430:     )];
1431:     while let Some(remaining) = until.checked_duration_since(Instant::now()) {
1432:         if let Some(window) = window {
1433:             window.check()?;
1434:         }
1435:         if let Some(event) = x.poll_for_event_with_sequence()? {
1436:             return Ok(Some(event));
1437:         }
1438:         let slice = window.map_or(remaining, |_| remaining.min(Duration::from_millis(10)));
1439:         let timeout = slice.try_into().map_err(Fault::runtime)?;
1440:         match poll(&mut fds, Some(&timeout)) {
1441:             Ok(_) | Err(rustix::io::Errno::INTR) => (),
1442:             Err(error) => return Err(Fault::runtime(error)),
1443:         }
1444:     }
1445:     if let Some(window) = window {
1446:         window.check()?;
1447:     }
1448:     Ok(None)
1449: }
1450: 
1451: /// One pre-motion DAMAGE subscription on the deepest paintable window of an
1452: /// already owner-checked hit. Only server events for this subscription count.
1453: pub(crate) struct HoverDamage<'a> {
1454:     x: &'a X,
1455:     opcode: u8,
1456:     event_type: u8,
1457:     bad_damage: u8,
1458:     drawable: u32,
1459:     id: u32,
1460:     local: (i16, i16),
1461:     motion: SequenceNumber,
1462: }
1463: 
1464: impl<'a> HoverDamage<'a> {
1465:     pub(crate) fn arm(x: &'a X, hit: &Hit) -> Result<Option<Self>> {
1466:         let Some(extension) = x.extension_information("DAMAGE")? else {
1467:             return Ok(None);
1468:         };
1469:         let opcode = extension.major_opcode;
1470:         // DAMAGE 1.0 suffices for RawRectangles. Use the existing raw extension
1471:         // transport because this build of x11rb has no generated DAMAGE binding.
1472:         let version = ext_reply(x, &ext_words::<12>(opcode, 0, &[1]))?.raw_reply()?;
1473:         if version.len() != 32 || wire_u32(&version, 8) != 1 {
1474:             return Ok(None);
1475:         }
1476:         for &drawable in hit.windows.iter().rev() {
1477:             if x.get_geometry(drawable)?.reply()?.depth == 0 {
1478:                 continue;
1479:             }
1480:             let translated = x
1481:                 .translate_coordinates(root(x), drawable, hit.point.0, hit.point.1)?
1482:                 .reply()?;
1483:             if !translated.same_screen {
1484:                 return Ok(None);
1485:             }
1486:             let id = x.generate_id().map_err(Fault::runtime)?;
1487:             let create = ext_words::<16>(opcode, 1, &[id, drawable]);
1488:             require(cleanup_room(), "deadline")?;
1489:             let request = ext_void(x, &create).inspect_err(|_| disconnect(x))?;
1490:             request.check().inspect_err(|error| {
1491:                 if !matches!(error, ReplyError::X11Error(_)) {
1492:                     // The server may have created the watch before the check failed.
1493:                     disconnect(x);
1494:                 }
1495:             })?;
1496:             return Ok(Some(Self {
1497:                 x,
1498:                 opcode,
1499:                 event_type: extension.first_event,
1500:                 bad_damage: extension.first_error,
1501:                 drawable,
1502:                 id,
1503:                 local: (translated.dst_x, translated.dst_y),
1504:                 motion: 0,
1505:             }));
1506:         }
1507:         Ok(None)
1508:     }
1509: 
1510:     pub(crate) fn move_pointer(&mut self, (x, y): (i16, i16)) -> Result<()> {
1511:         let motion = xtest::fake_input(self.x, MOTION_NOTIFY_EVENT, 0, 0, root(self.x), x, y, 0)?;
1512:         self.motion = motion.sequence_number();
1513:         motion.check()?;
1514:         Ok(())
1515:     }
1516: 
1517:     pub(crate) fn wait(&self, until: Instant, pending: &mut Vec<Event>) -> Result<bool> {
1518:         self.wait_checked(until, pending, None)
1519:     }
1520: 
1521:     fn wait_checked(
1522:         &self,
1523:         until: Instant,
1524:         pending: &mut Vec<Event>,
1525:         window: Option<&StepWindow<'_>>,
1526:     ) -> Result<bool> {
1527:         loop {
1528:             if pending.len() >= MAX_PENDING_X_EVENTS {
1529:                 // PERF9 always replays the prefix and treats the cap as the
1530:                 // end of its bounded wait. Run needs explicit loss of coverage.
1531:                 if let Some(window) = window {
1532:                     window.check()?;
1533:                     return Err(Fault::refuse("event_overflow"));
1534:                 }
1535:                 return Ok(false);
1536:             }
1537:             let Some((event, sequence)) = wait_x_event(self.x, until, window)? else {
1538:                 return Ok(false);
1539:             };
1540:             if self.retain_or_wake(event, sequence, pending) {
1541:                 return Ok(true);
1542:             }
1543:         }
1544:     }
1545: 
1546:     fn own_damage<'e>(&self, event: &'e Event) -> Option<&'e [u8]> {
1547:         match event {
1548:             Event::Unknown(bytes)
1549:                 if bytes.len() == 32
1550:                     && bytes[0] == self.event_type
1551:                     && bytes[1] & 0x7f == 0
1552:                     && wire_u32(bytes, 4) == self.drawable
1553:                     && wire_u32(bytes, 8) == self.id =>
1554:             {
1555:                 Some(bytes)
1556:             }
1557:             _ => None,
1558:         }
1559:     }
1560: 
1561:     fn retain_or_wake(
1562:         &self,
1563:         event: Event,
1564:         sequence: SequenceNumber,
1565:         pending: &mut Vec<Event>,
1566:     ) -> bool {
1567:         if let Some(bytes) = self.own_damage(&event) {
1568:             let left = i32::from(wire_u16(bytes, 16) as i16);
1569:             let top = i32::from(wire_u16(bytes, 18) as i16);
1570:             let right = left + i32::from(wire_u16(bytes, 20));
1571:             let bottom = top + i32::from(wire_u16(bytes, 22));
1572:             return self.motion != 0
1573:                 && sequence >= self.motion
1574:                 && (left..right).contains(&i32::from(self.local.0))
1575:                 && (top..bottom).contains(&i32::from(self.local.1));
1576:         }
1577:         pending.push(event);
1578:         false
1579:     }
1580: }
1581: 
1582: impl Drop for HoverDamage<'_> {
1583:     fn drop(&mut self) {
1584:         if disconnected(self.x) {
1585:             return;
1586:         }
1587:         {
1588:             // x11rb flushes immediately when its output buffer is empty.
1589:             // With I/O disabled, a failed flush marks queued work that teardown
1590:             // cannot send under a new deadline.
1591:             let _no_io = XDeadline(END.replace(None));
1592:             if self.x.flush().is_err() {
1593:                 disconnect(self.x);
1594:                 return;
1595:             }
1596:         }
1597: 
1598:         // Only this destroy and its acknowledgement get a teardown budget.
1599:         // Restore the action cutoff before returning to the caller.
1600:         let _teardown = XDeadline(END.replace(Some(Instant::now() + HOVER_DAMAGE_TEARDOWN)));
1601:         let result = ext_void(self.x, &ext_words::<8>(self.opcode, 2, &[self.id]))
1602:             .map_err(ReplyError::from)
1603:             .and_then(|request| request.check());
1604:         match result {
1605:             Ok(()) => {}
1606:             Err(ReplyError::X11Error(error))
1607:                 if error.error_code == self.bad_damage
1608:                     && error.major_opcode == self.opcode
1609:                     && error.minor_opcode == 2
1610:                     && error.bad_value == self.id => {}
1611:             // Closing the X client retires its resources. The binding keeps
1612:             // its display custody and the disconnected reader cannot be reused.
1613:             Err(_) => disconnect(self.x),
1614:         }
1615:     }
1616: }
1617: 
1618: /// One Run hover attempt on the authority reader. Arm and move under the
1619: /// caller's input grab, then qualify after ungrabbing. Replay pending events
1620: /// even on error. Recheck the full baseline and the proof crop under the final grab.
1621: pub struct HoverQualification<'a> {
1622:     damage: HoverDamage<'a>,
1623:     witness: &'a Witness,
1624:     pixel: (u16, u16),
1625:     hit: Hit,
1626:     geometry: Vec<[i32; 5]>,
1627:     baseline: HoverBaseline,
1628:     pending: &'a mut Vec<Event>,
1629:     motion: Option<(Stamp, Instant)>,
1630:     #[cfg(test)]
1631:     sample: Option<Duration>,
1632:     #[cfg(test)]
1633:     canvas: Option<canvas::Calibration>,
1634: }
1635: 
1636: impl<'a> HoverQualification<'a> {
1637:     /// Arm and capture before the one checked motion. Unsupported DAMAGE
1638:     /// leaves the full hover dwell to the caller.
1639:     pub fn arm(
1640:         x: &'a X,
1641:         witness: &'a Witness,
1642:         pixel: (u16, u16),
1643:         owned: impl Fn(u32) -> bool,
1644:         pending: &'a mut Vec<Event>,
1645:         window: &StepWindow<'_>,
1646:     ) -> Result<Option<Self>> {
1647:         window.check()?;
1648:         let _deadline = XDeadline::cap(window.deadline());
1649:         live_identity(x, witness)?;
1650:         let hit = program_hit(x, witness, pixel.0, pixel.1, owned)?;
1651:         let geometry = hit.geometry(x)?;
1652:         let Some(damage) = HoverDamage::arm(x, &hit)? else {
1653:             window.check()?;
1654:             return Ok(None);
1655:         };
1656:         let baseline = HoverBaseline::capture(x, witness)?;
1657:         window.check()?;
1658:         Ok(Some(Self {
1659:             damage,
1660:             witness,
1661:             pixel,
1662:             hit,
1663:             geometry,
1664:             baseline,
1665:             pending,
1666:             motion: None,
1667:             #[cfg(test)]
1668:             sample: None,
1669:             #[cfg(test)]
1670:             canvas: None,
1671:         }))
1672:     }
1673: 
1674:     /// Bind the reader's local motion stamp to the checked XTEST wire sequence.
1675:     pub fn move_pointer(&mut self, stamp: Stamp, window: &StepWindow<'_>) -> Result<Instant> {
1676:         window.check()?;
1677:         let _deadline = XDeadline::cap(window.deadline());
1678:         require(self.damage.motion == 0, "already_dispatched")?;
1679:         self.damage.move_pointer(self.hit.point)?;
1680:         let moved = Instant::now();
1681:         self.motion = Some((stamp, moved));
1682:         window.check()?;
1683:         Ok(moved)
1684:     }
1685: 
1686:     pub fn take_pending(&mut self) -> Vec<Event> {
1687:         std::mem::take(self.pending)
1688:     }
1689: 
1690:     /// The caller also rechecks the receiver and proof crop before dispatch.
1691:     pub fn baseline_matches(&self, window: &StepWindow<'_>) -> Result<bool> {
1692:         window.check()?;
1693:         let _deadline = XDeadline::cap(window.deadline());
1694:         let matches = self.baseline.matches(self.damage.x, self.witness)?;
1695:         window.check()?;
1696:         Ok(matches)
1697:     }
1698: 
1699:     /// The receiver, its stacking and the pointer are those of the armed hit.
1700:     fn validate_hit(&self) -> Result<()> {
1701:         let x = self.damage.x;
1702:         live_identity(x, self.witness)?;
1703:         let hit = hit_path(x, self.witness, self.pixel.0, self.pixel.1)?;
1704:         let pointer = x.query_pointer(root(x))?.reply()?;
1705:         require(
1706:             hit == self.hit
1707:                 && hit.geometry(x)? == self.geometry
1708:                 && pointer.same_screen
1709:                 && (pointer.root_x, pointer.root_y) == self.hit.point,
1710:             "stale_geometry",
1711:         )
1712:     }
1713: 
1714:     /// Keep the receiver's ordered events in the same queue. True when a later
1715:     /// paint on the hit drawable or interference calls for the full dwell.
```
