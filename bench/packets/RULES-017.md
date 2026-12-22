# src/authority.rs, lines 12703 to 13386, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
12703:     fn stop_canvas(&self, b: &mut Binding) {
12704:         if let Some(probe) = self.canvas_probe.take()
12705:             && let Some(browser) = b.owned_browser.as_mut()
12706:         {
12707:             probe.stop(&mut browser.port);
12708:         }
12709:     }
12710: 
12711:     fn rows<'a>(
12712:         frame: &Frame,
12713:         pixels: &'a [u8],
12714:         region: RasterBox,
12715:     ) -> Result<impl Iterator<Item = &'a [u8]> + use<'a>> {
12716:         let (x, y, w, h) = region;
12717:         require(
12718:             frame::extent(frame.width, frame.height)? == pixels.len()
12719:                 && frame.stride == usize::from(frame.width) * 3
12720:                 && w > 0
12721:                 && h > 0
12722:                 && x.checked_add(w).is_some_and(|r| r <= frame.width)
12723:                 && y.checked_add(h).is_some_and(|b| b <= frame.height),
12724:             "invalid_extent",
12725:         )?;
12726:         Ok(crop(pixels, frame.width, region))
12727:     }
12728: 
12729:     fn crop(frame: &Frame, pixels: &[u8], region: RasterBox) -> Result<Vec<u8>> {
12730:         Ok(Self::rows(frame, pixels, region)?
12731:             .flatten()
12732:             .copied()
12733:             .collect())
12734:     }
12735: 
12736:     fn new(p: &Proposal, before: &Frame, pixels: &[u8]) -> Result<Self> {
12737:         let region = p.raster_region()?;
12738:         let before_rgb = Self::crop(before, pixels, region)?;
12739:         let before_sha256 = frame::digest(&before_rgb);
12740:         Ok(Self {
12741:             region,
12742:             before_rgb,
12743:             before_sha256,
12744:             dispatched: std::cell::Cell::new(false),
12745:             popups: RefCell::default(),
12746:             gesture_endpoints: std::cell::Cell::new(None),
12747:             positioned_program_click: std::cell::Cell::new(None),
12748:             pre_input_rgb: std::cell::RefCell::new(None),
12749:             hover_tail: std::cell::RefCell::new(RasterHoverTail::NotRequired),
12750:             receiver: std::cell::RefCell::new(None),
12751:             successor_basis: std::cell::RefCell::new(None),
12752:             ax_fallback: std::cell::Cell::new(None),
12753:             browser_readback: std::cell::RefCell::new(None),
12754:             #[cfg(test)]
12755:             canvas_probe: std::cell::RefCell::new(None),
12756:         })
12757:     }
12758: 
12759:     fn hide(&self, popups: &[x11::SurfaceRect]) {
12760:         let mut hidden = self.popups.borrow_mut();
12761:         for &rect in popups {
12762:             if !hidden.contains(&rect) {
12763:                 hidden.push(rect);
12764:             }
12765:         }
12766:     }
12767: 
12768:     /// Whether two samples of the region differ outside the popups.
12769:     fn differs(&self, before: &[u8], after: &[u8]) -> bool {
12770:         let rows = |rgb| <[u8]>::chunks_exact(rgb, usize::from(self.region.2) * 3);
12771:         let popups = self.popups.borrow();
12772:         before.len() != after.len() || differs(rows(before), rows(after), self.region, &popups)
12773:     }
12774: 
12775:     fn caret_changed(&self, pixels: &[u8]) -> bool {
12776:         CaretRegion::difference(&self.before_rgb, pixels, usize::from(self.region.2)).is_some()
12777:     }
12778: 
12779:     fn unbound_click(&self, gesture: &Gesture) -> bool {
12780:         matches!(gesture, Gesture::Click(..)) && self.unbound_pointer_path(gesture).is_some()
12781:     }
12782: 
12783:     fn unbound_pointer_path(&self, gesture: &Gesture) -> Option<[(u16, u16); 2]> {
12784:         if self.receiver.borrow().is_some() || self.browser_readback.borrow().is_some() {
12785:             return None;
12786:         }
12787:         match *gesture {
12788:             Gesture::Click(x, y) => Some([(x, y); 2]),
12789:             Gesture::Pointer(PointerAction::Drag(from, to)) => Some([from, to]),
12790:             _ => None,
12791:         }
12792:     }
12793: 
12794:     fn program_click(&self, gesture: &Gesture) -> Option<(u16, u16)> {
12795:         let point = match *gesture {
12796:             Gesture::Click(x, y) | Gesture::Pointer(PointerAction::RightClick((x, y))) => (x, y),
12797:             _ => return None,
12798:         };
12799:         // An unnamed button can identify the receiver at dispatch, while exposing
12800:         // no semantic readback for the value painted by a canvas or game tile.
12801:         self.receiver
12802:             .borrow()
12803:             .as_ref()
12804:             .and_then(RasterReceiver::control)
12805:             .is_none_or(|r| r.view.role == "button" && r.view.name.as_deref() == Some(""))
12806:             .then_some(point)
12807:     }
12808: 
12809:     fn hover_clean(&self, pre_input: Option<&[u8]>) -> bool {
12810:         match &*self.hover_tail.borrow() {
12811:             RasterHoverTail::NotRequired => true,
12812:             RasterHoverTail::Sample(rgb) => pre_input.is_some_and(|pre| !self.differs(rgb, pre)),
12813:             RasterHoverTail::Unavailable => false,
12814:         }
12815:     }
12816: 
12817:     fn changed(&self, after: &[u8], gesture: &Gesture, caret: Option<CaretRegion>) -> bool {
12818:         self.hover_clean(self.pre_input_rgb.borrow().as_deref())
12819:             && RasterComparator::default().changed(self, after, gesture, caret)
12820:     }
12821: }
12822: 
12823: impl RasterComparator<'_> {
12824:     fn changed(
12825:         self,
12826:         proof: &RasterProof,
12827:         after: &[u8],
12828:         gesture: &Gesture,
12829:         caret: Option<CaretRegion>,
12830:     ) -> bool {
12831:         if !proof.dispatched.get() {
12832:             return false;
12833:         }
12834:         let (x, y, w, h) = proof.region;
12835:         let width = usize::from(w);
12836:         let endpoints = proof.gesture_endpoints.get();
12837:         let receiver = proof.receiver.borrow();
12838:         let positioned_click = proof
12839:             .positioned_program_click
12840:             .get()
12841:             .filter(|_| !matches!(receiver.as_ref(), Some(RasterReceiver::Xcalc(_))));
12842:         let effect_bounds = match receiver.as_ref() {
12843:             Some(RasterReceiver::Xcalc(readout)) => Some(readout.bounds),
12844:             Some(RasterReceiver::Document(document)) => Some(document.bounds),
12845:             _ => None,
12846:         };
12847:         let pre_input = proof.pre_input_rgb.borrow();
12848:         let live_before = pre_input.as_deref().unwrap_or(&proof.before_rgb);
12849:         if frame::extent(w, h).ok() != Some(after.len())
12850:             || !self.covers(width, after.len())
12851:             || proof.before_rgb.len() != after.len()
12852:             || live_before.len() != after.len()
12853:         {
12854:             return false;
12855:         }
12856:         let popups = proof.popups.borrow();
12857:         let excluded = |col: usize, row: usize| {
12858:             let point = [i64::from(x) + col as i64, i64::from(y) + row as i64];
12859:             self.mask.is_some_and(|(_, mask)| mask[row * width + col])
12860:                 || popups.iter().any(|&rect| x11::covers(rect, point))
12861:         };
12862:         let (mut left, mut top, mut right, mut bottom) = (width, usize::from(h), 0, 0);
12863:         let mut count = 0;
12864:         for (index, ((before, live_before), after)) in proof
12865:             .before_rgb
12866:             .as_chunks::<3>()
12867:             .0
12868:             .iter()
12869:             .zip(live_before.as_chunks::<3>().0)
12870:             .zip(after.as_chunks::<3>().0)
12871:             .enumerate()
12872:         {
12873:             let (col, row) = (index % width, index / width);
12874:             if before == after || live_before == after || excluded(col, row) {
12875:                 continue;
12876:             }
12877:             let (px, py) = (usize::from(x) + col, usize::from(y) + row);
12878:             if effect_bounds
12879:                 .is_some_and(|bounds| !crate::atspi::contains(bounds, (px as i32, py as i32, 1, 1)))
12880:             {
12881:                 continue;
12882:             }
12883:             // Require action-local evidence within the caller's region. The
12884:             // full region still has to stabilize and match the recapture.
12885:             if positioned_click.is_some_and(|(x, y)| {
12886:                 px.abs_diff(usize::from(x)) >= RASTER_CLICK_RADIUS
12887:                     || py.abs_diff(usize::from(y)) >= RASTER_CLICK_RADIUS
12888:             }) {
12889:                 continue;
12890:             }
12891:             if caret.is_some_and(|caret| caret.contains(col, row)) {
12892:                 continue;
12893:             }
12894:             // Multi-event pointer gestures still exclude their endpoints.
12895:             if endpoints.is_some_and(|endpoints| {
12896:                 endpoints
12897:                     .iter()
12898:                     .any(|&(x, y)| (px as i32).abs_diff(x) < 24 && (py as i32).abs_diff(y) < 24)
12899:             }) {
12900:                 continue;
12901:             }
12902:             left = left.min(col);
12903:             top = top.min(row);
12904:             right = right.max(col + 1);
12905:             bottom = bottom.max(row + 1);
12906:             count += 1;
12907:         }
12908:         let (width, height) = (right.saturating_sub(left), bottom.saturating_sub(top));
12909:         // A small solid change is ambiguous unless it is painted under the
12910:         // checked pointer and differs from the pre-button sample.
12911:         let painted_at = |px, py| {
12912:             (usize::from(x) + left..usize::from(x) + right).contains(&usize::from(px))
12913:                 && (usize::from(y) + top..usize::from(y) + bottom).contains(&usize::from(py))
12914:         };
12915:         let click_dot = pre_input.is_some()
12916:             && (positioned_click.is_some_and(|(px, py)| painted_at(px, py))
12917:                 || width == height
12918:                     && matches!(*gesture, Gesture::Click(px, py) if painted_at(px, py)));
12919:         if count < 9 || width < 3 || height < 3 {
12920:             return false;
12921:         }
12922:         if click_dot || width > 16 || height > 40 {
12923:             return true;
12924:         }
12925:         // Excluding pixels cannot supply the hole that disambiguates a
12926:         // small solid rectangle. Only a visible gap counts.
12927:         let excluded = (top..bottom)
12928:             .map(|row| (left..right).filter(|&col| excluded(col, row)).count())
12929:             .sum::<usize>();
12930:         count + excluded != width * height
12931:     }
12932: }
12933: 
12934: #[derive(Deserialize)]
12935: struct RasterEditable {
12936:     text: String,
12937:     caret: usize,
12938:     selection: Option<(usize, usize)>,
12939: }
12940: 
12941: impl RasterEditable {
12942:     fn has_key_readback(target: ProgramTarget<'_>, keys: &[u32]) -> bool {
12943:         let traversal = matches!(keys, [0xff09] | [0xffe1, 0xff09]);
12944:         traversal
12945:             || match target {
12946:                 ProgramTarget::Click(_) => keys == [0xff0d],
12947:                 ProgramTarget::Editable(_) => matches!(
12948:                     keys,
12949:                     [0xff08 | 0xffff | 0xff0d | 0x61 | 0x6f | 0x73 | 0xff50..=0xff54 | 0xff57]
12950:                         | [0xffe3, 0x61 | 0x79 | 0x7a]
12951:                         | [0xffe3, 0xffe1, 0xff50]
12952:                 ),
12953:             }
12954:     }
12955: 
12956:     fn selected_text(&self) -> Result<String> {
12957:         let (start, end) = self
12958:             .selection
12959:             .ok_or_else(|| Fault::refuse("clipboard_selection_missing"))?;
12960:         require(
12961:             start < end && end <= self.text.chars().count(),
12962:             "clipboard_selection_missing",
12963:         )?;
12964:         let text: String = self.text.chars().skip(start).take(end - start).collect();
12965:         require(
12966:             crate::action::valid_text(&text, false),
12967:             "invalid_clipboard_text",
12968:         )?;
12969:         Ok(text)
12970:     }
12971: 
12972:     fn proves_replacement(&self, after: &Self, text: &str) -> bool {
12973:         let (start, end) = self.selection.unwrap_or((self.caret, self.caret));
12974:         start <= end
12975:             && end <= self.text.chars().count()
12976:             && after.selection.is_none()
12977:             && after.caret == start + text.chars().count()
12978:             && (self.text != after.text || self.selection != after.selection)
12979:             && self
12980:                 .text
12981:                 .chars()
12982:                 .take(start)
12983:                 .chain(text.chars())
12984:                 .chain(self.text.chars().skip(end))
12985:                 .eq(after.text.chars())
12986:     }
12987: 
12988:     fn proves_key(&self, after: &Self, keys: &[u32]) -> bool {
12989:         let chars: Vec<_> = self.text.chars().collect();
12990:         let length = chars.len();
12991:         let selection = self.selection;
12992:         let (start, end) = selection.unwrap_or((self.caret, self.caret));
12993:         let replace = |start: usize, end: usize, inserted: &str| {
12994:             (start != end || !inserted.is_empty())
12995:                 && after.selection.is_none()
12996:                 && after.caret == start + inserted.chars().count()
12997:                 && chars[..start]
12998:                     .iter()
12999:                     .copied()
13000:                     .chain(inserted.chars())
13001:                     .chain(chars[end..].iter().copied())
13002:                     .eq(after.text.chars())
13003:         };
13004:         let move_to = |offset| {
13005:             self.text == after.text
13006:                 && after.selection.is_none()
13007:                 && after.caret == offset
13008:                 && (self.caret != offset || selection.is_some())
13009:         };
13010:         if start > end || end > length || self.caret > length {
13011:             return false;
13012:         }
13013:         match keys {
13014:             [0xff08] if start != end => replace(start, end, ""),
13015:             [0xff08] if start > 0 => replace(start - 1, end, ""),
13016:             [0xffff] if start != end => replace(start, end, ""),
13017:             [0xffff] if end < length => replace(start, end + 1, ""),
13018:             [0xff0d] => replace(start, end, "\n"),
13019:             [0x61 | 0x6f | 0x73] => {
13020:                 replace(start, end, &char::from_u32(keys[0]).unwrap().to_string())
13021:             }
13022:             [0xff50] => move_to(
13023:                 chars[..self.caret]
13024:                     .iter()
13025:                     .rposition(|&c| c == '\n')
13026:                     .map_or(0, |i| i + 1),
13027:             ),
13028:             [0xff57] => move_to(
13029:                 chars[self.caret..]
13030:                     .iter()
13031:                     .position(|&c| c == '\n')
13032:                     .map_or(length, |i| self.caret + i),
13033:             ),
13034:             [0xff51] => move_to(if selection.is_some() {
13035:                 start
13036:             } else {
13037:                 start.saturating_sub(1)
13038:             }),
13039:             [0xff53] => move_to(if selection.is_some() {
13040:                 end
13041:             } else {
13042:                 (end + 1).min(length)
13043:             }),
13044:             [0xffe3, 0x61] => {
13045:                 self.text == after.text
13046:                     && after.selection == Some((0, length))
13047:                     && selection != after.selection
13048:             }
13049:             [0xff52 | 0xff54] if after.caret <= length && after.selection.is_none() => {
13050:                 let line = |caret| chars[..caret].iter().filter(|&&c| c == '\n').count();
13051:                 self.text == after.text
13052:                     && if keys == [0xff52] {
13053:                         line(after.caret) < line(self.caret)
13054:                     } else {
13055:                         line(after.caret) > line(self.caret)
13056:                     }
13057:             }
13058:             [0xffe3, 0xffe1, 0xff50] => {
13059:                 self.text == after.text
13060:                     && after.selection == Some((0, self.caret))
13061:                     && after.selection != self.selection
13062:             }
13063:             _ => false,
13064:         }
13065:     }
13066: }
13067: 
13068: /// `None` when the sample fails readback. `Some(None)` when the issued
13069: /// receiver (if any) proved its own effect, `Some(Some(successor))` when a
13070: /// disappearing named receiver joined its owned successor (HV016).
13071: fn raster_readback(
13072:     b: &Binding,
13073:     frame: &Frame,
13074:     proof: &RasterProof,
13075:     gesture: &Gesture,
13076:     before: Option<&Editable>,
13077: ) -> Option<Option<ReceiverSuccessor>> {
13078:     let mut successor = None;
13079:     raster_readback_into(b, frame, proof, gesture, before, &mut successor).then_some(successor)
13080: }
13081: 
13082: fn raster_readback_into(
13083:     b: &Binding,
13084:     frame: &Frame,
13085:     proof: &RasterProof,
13086:     gesture: &Gesture,
13087:     before: Option<&Editable>,
13088:     joined: &mut Option<ReceiverSuccessor>,
13089: ) -> bool {
13090:     let receiver = proof.receiver.borrow();
13091:     let issued = match receiver.as_ref() {
13092:         Some(RasterReceiver::Document(document)) => {
13093:             return b
13094:                 .program_edit
13095:                 .as_ref()
13096:                 .and_then(|edit| edit.publication.as_ref())
13097:                 .filter(|view| view.frame == frame.frame_id && view.drawable == b.w)
13098:                 .and_then(|view| view.snapshot().ok())
13099:                 .is_some_and(|snapshot| snapshot.cut.document.as_ref() == Some(document));
13100:         }
13101:         Some(RasterReceiver::Xcalc(readout)) => {
13102:             return XcalcReadout::read(&b.x, &b.w, readout.point) == Some(*readout);
13103:         }
13104:         Some(RasterReceiver::Control(issued)) if proof.positioned_program_click.get().is_none() => {
13105:             issued
13106:         }
13107:         _ => return true,
13108:     };
13109:     let Some(edit) = &b.program_edit else {
13110:         return false;
13111:     };
13112:     let Some(publication) = edit
13113:         .publication
13114:         .as_ref()
13115:         .filter(|v| v.frame == frame.frame_id && v.drawable == b.w)
13116:     else {
13117:         return false;
13118:     };
13119:     let Some(access) = &edit.raster_access else {
13120:         return false;
13121:     };
13122:     let Ok(title) = x11::title(&b.x, b.w.xid) else {
13123:         return false;
13124:     };
13125:     let Ok(snapshot) = publication.snapshot() else {
13126:         return false;
13127:     };
13128:     let (observed, after_edit) = if let Some(before) = before {
13129:         let Ok(after) = &snapshot.editable else {
13130:             return false;
13131:         };
13132:         let Ok(view) = RasterTargetView::from(ProgramTarget::Editable(after), snapshot) else {
13133:             return false;
13134:         };
13135:         (view, Some((before, after)))
13136:     } else {
13137:         let views = snapshot.click_views();
13138:         let Some(rows) = views.as_array() else {
13139:             return false;
13140:         };
13141:         let mut matching = rows
13142:             .iter()
13143:             .filter_map(|row| RasterTargetView::control(row).ok())
13144:             .filter(|view| issued.view.same_widget(view));
13145:         let Some(view) = matching.next() else {
13146:             *joined = receiver_successor(b, proof, issued, access, &title, snapshot, rows, gesture);
13147:             return joined.is_some();
13148:         };
13149:         if matching.next().is_some() {
13150:             return false;
13151:         }
13152:         (view, None)
13153:     };
13154:     let Ok(after) = access.receiver(
13155:         &b.w,
13156:         &title,
13157:         &observed,
13158:         after_edit.map(|(_, edit)| edit.object()),
13159:         gesture,
13160:     ) else {
13161:         return false;
13162:     };
13163:     if !issued.same_object(&after) {
13164:         return false;
13165:     }
13166:     if matches!(gesture, Gesture::Chord(keys) if matches!(keys.as_slice(), [0xff09] | [0xffe1, 0xff09]))
13167:     {
13168:         let next = snapshot.click_views();
13169:         let focused_controls = next
13170:             .as_array()
13171:             .into_iter()
13172:             .flatten()
13173:             .filter_map(|row| RasterTargetView::control(row).ok())
13174:             .filter(|view| view.focused)
13175:             .map(|view| (view, None));
13176:         let focused_edit = snapshot
13177:             .editable
13178:             .as_ref()
13179:             .ok()
13180:             .filter(|edit| edit.focused)
13181:             .and_then(|edit| {
13182:                 RasterTargetView::from(ProgramTarget::Editable(edit), snapshot)
13183:                     .ok()
13184:                     .map(|view| (view, Some(edit.object())))
13185:             });
13186:         let mut focused = focused_controls.chain(focused_edit);
13187:         return issued.view.focused
13188:             && !after.view.focused
13189:             && focused.next().is_some_and(|(view, editable_path)| {
13190:                 access
13191:                     .receiver(&b.w, &title, &view, editable_path, gesture)
13192:                     .is_ok_and(|receiver| !issued.same_object(&receiver))
13193:             })
13194:             && focused.next().is_none();
13195:     }
13196:     let Some((before, editable)) = after_edit else {
13197:         return match gesture {
13198:             Gesture::Click(..) | Gesture::Pointer(PointerAction::DoubleClick(_)) => {
13199:                 issued.proves_activation(&after)
13200:             }
13201:             Gesture::Chord(keys) if keys.as_slice() == [0xff0d] => issued.proves_activation(&after),
13202:             _ => false,
13203:         };
13204:     };
13205:     if !editable.focused {
13206:         return false;
13207:     }
13208:     let (Ok(before), Ok(editable)) = (
13209:         serde_json::from_value::<RasterEditable>(before.view("")),
13210:         serde_json::from_value::<RasterEditable>(editable.view("")),
13211:     ) else {
13212:         return false;
13213:     };
13214:     match gesture {
13215:         Gesture::Chord(keys) if let [0xffe3, key @ (0x79 | 0x7a)] = keys.as_slice() => edit
13216:             .history
13217:             .as_ref()
13218:             .filter(|h| h.receiver.same_object(issued))
13219:             .is_some_and(|h| {
13220:                 let (current, wanted) = if *key == 0x7a {
13221:                     (&h.after, &h.before)
13222:                 } else {
13223:                     (&h.before, &h.after)
13224:                 };
13225:                 before.text == *current
13226:                     && editable.text == *wanted
13227:                     && editable.caret <= editable.text.chars().count()
13228:             }),
13229:         Gesture::Chord(keys) => before.proves_key(&editable, keys),
13230:         Gesture::VisualText(text) | Gesture::Paste(text) => {
13231:             before.proves_replacement(&editable, text)
13232:         }
13233:         Gesture::Click(..) | Gesture::Pointer(PointerAction::DoubleClick(_)) => {
13234:             before.text == editable.text
13235:                 && (issued.proves_activation(&after)
13236:                     || before.caret != editable.caret
13237:                     || before.selection != editable.selection)
13238:         }
13239:         Gesture::Pointer(PointerAction::Drag(..)) => {
13240:             before.text == editable.text
13241:                 && editable.selection.is_some()
13242:                 && before.selection != editable.selection
13243:         }
13244:         _ => false,
13245:     }
13246: }
13247: 
13248: /// HV016: a named click receiver left the published inventory. Join it only
13249: /// to an owned control that is new since dispatch and now receives the same
13250: /// point in the same application window. Disappearance alone proves nothing.
13251: /// The dwell anchor carries the result, so the join must also be stable.
13252: #[allow(clippy::too_many_arguments)]
13253: fn receiver_successor(
13254:     b: &Binding,
13255:     proof: &RasterProof,
13256:     issued: &raster_ax::Receiver,
13257:     access: &raster_ax::Access,
13258:     title: &str,
13259:     snapshot: &ProgramSnapshot,
13260:     rows: &[Value],
13261:     gesture: &Gesture,
13262: ) -> Option<ReceiverSuccessor> {
13263:     let basis = proof.successor_basis.borrow();
13264:     let basis = basis.as_ref()?;
13265:     let Gesture::Click(x, y) = *gesture else {
13266:         return None;
13267:     };
13268:     let holds = |(left, top, width, height): (i64, i64, i64, i64)| {
13269:         left <= i64::from(x)
13270:             && i64::from(x) < left + width
13271:             && top <= i64::from(y)
13272:             && i64::from(y) < top + height
13273:     };
13274:     let widen = |(left, top, width, height): (i32, i32, i32, i32)| {
13275:         (left.into(), top.into(), width.into(), height.into())
13276:     };
13277:     let (rx, ry, rw, rh) = proof.region;
13278:     if issued.view.name.as_deref().is_none_or(str::is_empty)
13279:         || !basis.complete
13280:         || !snapshot.inventory_complete()
13281:         || rows.len() != snapshot.targets.len()
13282:         || !holds((rx.into(), ry.into(), rw.into(), rh.into()))
13283:     {
13284:         return None;
13285:     }
13286:     let published = snapshot
13287:         .targets
13288:         .iter()
13289:         .zip(rows)
13290:         .map(|(target, row)| {
13291:             RasterTargetView::control(row)
13292:                 .ok()
13293:                 .map(|view| (run_ax::Target::from(target).object, view))
13294:         })
13295:         .collect::<Option<Vec<_>>>()?;
13296:     // A receiver that moved, or merely changed state, did not disappear.
13297:     if published.iter().any(|(object, view)| {
13298:         object == issued.path() || (view.role == issued.view.role && view.name == issued.view.name)
13299:     }) {
13300:         return None;
13301:     }
13302:     let successor = access.successor(&b.w, title, gesture).ok()?;
13303:     let mut same = published
13304:         .iter()
13305:         .filter(|(_, view)| successor.view.same_widget(view));
13306:     let published_once = same
13307:         .next()
13308:         .is_some_and(|(object, _)| object == successor.path())
13309:         && same.next().is_none();
13310:     // Uncovering, or reflowing, a control either pre-click inventory already
13311:     // held is not a successor: its object or its view was there before.
13312:     (successor.succeeds(issued)
13313:         && holds(widen(successor.view.bounds))
13314:         && published_once
13315:         && !basis.objects.contains(successor.path())
13316:         && !basis
13317:             .views
13318:             .iter()
13319:             .any(|view| successor.view.same_widget(view)))
13320:     .then(|| ReceiverSuccessor {
13321:         path: successor.path().to_owned(),
13322:         view: successor.view.clone(),
13323:         inventory: rows.to_vec(),
13324:     })
13325: }
13326: 
13327: /// The one input a visual click, key or type delivers; typing lands at the caret.
13328: fn visual_gesture(a: &Action) -> Result<Gesture> {
13329:     Ok(match a.kind.as_str() {
13330:         "click" | "click_at" => {
13331:             let (x, y) = a
13332:                 .point()
13333:                 .ok_or_else(|| Fault::refuse("invalid_visual_click"))?;
13334:             Gesture::Click(x, y)
13335:         }
13336:         "key" | "key_visible" => match a.chord()?.as_slice() {
13337:             [0xffe3, 0x63] if a.kind == "key" => Gesture::Copy,
13338:             [0xffe3, 0x63] => return Err(Fault::refuse("invalid_clipboard_action")),
13339:             [0xffe3, 0x76] => Gesture::Paste(String::new()),
13340:             keys => Gesture::Chord(keys.to_vec()),
13341:         },
13342:         "type" | "type_visible" => Gesture::VisualText(a.text.clone().unwrap_or_default()),
13343:         "scroll" | "drag" | "right_click" | "double_click" => Gesture::Pointer(a.pointer_action()?),
13344:         "copy" => Gesture::Copy,
13345:         "paste" => Gesture::Paste(String::new()),
13346:         _ => return Err(Fault::refuse("unsupported_action")),
13347:     })
13348: }
13349: impl Visual {
13350:     fn execute(&mut self, b: &mut Binding, p: &Proposal, record: &mut Value) -> Result<()> {
13351:         let focus = p.focus_program.or_else(|| save_as_focus(b, p));
13352:         if focus.is_none() {
13353:             let result = self.execute_visual(b, p, record, focus, None);
13354:             if p.decision.action.program_click_id().is_some()
13355:                 && let Err(error) = &result
13356:             {
13357:                 record["error_detail"] = json!({"stage":"program_input","reason":error.code});
13358:             }
13359:             return result;
13360:         }
13361:         let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
13362:             self.execute_visual(b, p, record, focus, None)
13363:         }));
13364:         let cleanup = b.finish_activation(None);
13365:         match result {
13366:             Ok(result) => result.and(cleanup.map(drop)),
13367:             Err(panic) => {
13368:                 b.uncertain = true;
13369:                 b.revoke();
13370:                 std::panic::resume_unwind(panic);
13371:             }
13372:         }
13373:     }
13374: 
13375:     fn execute_visual(
13376:         &mut self,
13377:         b: &mut Binding,
13378:         p: &Proposal,
13379:         record: &mut Value,
13380:         focus: Option<FocusProgram>,
13381:         // Ordinary proposals have no eligible terminal witness.
13382:         hover: Option<RunHover<'_>>,
13383:     ) -> Result<()> {
13384:         self.execute_grounded(b, p, record, focus, hover, None)
13385:     }
13386: 
```
