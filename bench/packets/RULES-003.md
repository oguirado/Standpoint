# src/authority.rs, lines 1864 to 2619, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
1864:     fn project(&self, reply: &mut Value) {
1865:         let readiness = match self {
1866:             Self::Pending(error) => {
1867:                 reply["reason"] = json!(error.code);
1868:                 reply["next_action"] = json!("observe");
1869:                 "pending"
1870:             }
1871:             Self::Unavailable(error) => {
1872:                 reply["reason"] = json!(error.code);
1873:                 "unavailable"
1874:             }
1875:             Self::Joined(sample)
1876:                 if sample.receiver.tree_complete()
1877:                     && (!sample.receiver.spreadsheet() || sample.snapshot.editable.is_ok()) =>
1878:             {
1879:                 "ready"
1880:             }
1881:             Self::Joined(_) => "unavailable",
1882:         };
1883:         reply["ax_readiness"] = json!(readiness);
1884:     }
1885: }
1886: 
1887: impl ProgramPublication {
1888:     fn snapshot(&self) -> Result<&ProgramSnapshot> {
1889:         Ok(&self.ax.sample()?.snapshot)
1890:     }
1891: 
1892:     fn unregistered_non_editor(&self, main: u32) -> bool {
1893:         !ProgramEdit::expects_editor(&self.drawable, main)
1894:             && matches!(&self.ax, ProgramAx::Pending(error) if error.code == APP_UNREGISTERED)
1895:     }
1896: 
1897:     fn raster_snapshot(
1898:         &self,
1899:         main: u32,
1900:         allow_unregistered: bool,
1901:     ) -> Result<Option<&ProgramSnapshot>> {
1902:         if allow_unregistered && self.unregistered_non_editor(main) {
1903:             return Ok(None);
1904:         }
1905:         self.snapshot().map(Some)
1906:     }
1907: 
1908:     fn raster_input(&self, main: u32) -> Value {
1909:         let (pointer, key, text) = match self.raster_snapshot(main, true) {
1910:             Ok(None) => (true, true, true),
1911:             Ok(Some(snapshot)) => ProgramEdit::joined_raster_input(snapshot, &self.drawable, main),
1912:             Err(_) => (false, false, false),
1913:         };
1914:         json!({"pointer": pointer, "key": key, "text": text})
1915:     }
1916: }
1917: 
1918: #[derive(Clone, Copy, PartialEq, Eq)]
1919: enum ProgramTarget<'a> {
1920:     Editable(&'a Editable),
1921:     Click(&'a ClickTarget),
1922: }
1923: 
1924: struct ProgramInsertReceiver {
1925:     drawable: Witness,
1926:     control_epoch: u64,
1927:     receiver: raster_ax::Receiver,
1928:     editable: RasterEditable,
1929: }
1930: 
1931: struct ProgramEdit {
1932:     reader: Result<ProgramReader>,
1933:     startup_read: bool,
1934:     raster_access: Option<raster_ax::Access>,
1935:     publication: Option<ProgramPublication>,
1936:     history: Option<ProgramEditHistory>,
1937:     last_insert: Option<ProgramInsertReceiver>,
1938: }
1939: 
1940: impl ProgramEdit {
1941:     fn opening(&self) -> ProgramAx {
1942:         match &self.reader {
1943:             Ok(_) => ProgramAx::Pending(Fault::refuse("ax_registration_pending")),
1944:             Err(error) => ProgramAx::Unavailable(error.clone()),
1945:         }
1946:     }
1947: 
1948:     fn raster_target<'a>(
1949:         snapshot: &'a ProgramSnapshot,
1950:         gesture: &Gesture,
1951:     ) -> Result<Option<ProgramTarget<'a>>> {
1952:         let hits = |bounds: &Value, focused: bool| match *gesture {
1953:             Gesture::Click(x, y) | Gesture::Pointer(PointerAction::DoubleClick((x, y))) => {
1954:                 RasterTargetView::covers(bounds, x, y)
1955:             }
1956:             Gesture::Pointer(_) => false,
1957:             _ => focused,
1958:         };
1959:         let views = snapshot.click_views();
1960:         let controls = snapshot
1961:             .targets
1962:             .iter()
1963:             .enumerate()
1964:             .filter_map(|(index, target)| {
1965:                 let row = &views[index];
1966:                 hits(&row[2], row[3] == true).then_some(ProgramTarget::Click(target))
1967:             });
1968:         let editable = snapshot
1969:             .editable
1970:             .as_ref()
1971:             .ok()
1972:             .filter(|edit| {
1973:                 let view = edit.view("");
1974:                 let bounds = &view["bounds"];
1975:                 match *gesture {
1976:                     Gesture::Pointer(PointerAction::Drag((x, y), (a, b))) => {
1977:                         RasterTargetView::covers(bounds, x, y)
1978:                             && RasterTargetView::covers(bounds, a, b)
1979:                     }
1980:                     _ => hits(bounds, edit.focused),
1981:                 }
1982:             })
1983:             .map(ProgramTarget::Editable);
1984:         let mut receivers = controls.chain(editable);
1985:         let receiver = receivers.next();
1986:         require(receivers.next().is_none(), "ax_ambiguous_target")?;
1987:         Ok(receiver)
1988:     }
1989: 
1990:     fn probe(
1991:         &mut self,
1992:         w: &Witness,
1993:         title: Option<&str>,
1994:         main: u32,
1995:         multiple: bool,
1996:         mode: ProgramRead<'_>,
1997:     ) -> Result<ProgramSample> {
1998:         let modal = w.xid != main;
1999:         let reader = self.reader.as_mut().map_err(|error| error.clone())?;
2000:         let title = title.ok_or_else(|| Fault::refuse(WINDOW_MISMATCH))?;
2001:         let startup = !modal && matches!(mode, ProgramRead::Observe { .. }) && self.startup_read;
2002:         let mut end = if startup {
2003:             child_deadline(5.0, PROGRAM_STARTUP_BUDGET)
2004:         } else {
2005:             child_deadline(1.5, PROGRAM_READ_BUDGET)
2006:         };
2007:         if let Some(parent) = DEADLINE.get() {
2008:             // Leave room to capture pixels, publish a pending result or refuse input.
2009:             let parent_end = parent.end();
2010:             let reserved = parent_end
2011:                 .checked_sub(PROGRAM_POST_PROBE_RESERVE)
2012:                 .unwrap_or_else(|| parent_end.min(Instant::now()));
2013:             end = end.min(reserved);
2014:         }
2015:         let budget = end.saturating_duration_since(Instant::now());
2016:         require(!budget.is_zero(), "ax_deadline")?;
2017:         if startup {
2018:             self.startup_read = false;
2019:         }
2020:         // A clipped buffer is publishable only if the live read repeats the
2021:         // exact focused value and caret from the acknowledged insert.
2022:         let insert = self
2023:             .last_insert
2024:             .as_ref()
2025:             .filter(|insert| &insert.drawable == w)
2026:             .map(|insert| insert.receiver.insert_scope(&insert.editable));
2027:         let mut sample = timed("atspi", || {
2028:             reader.probe_with_insert(w, title, modal, mode, budget, insert)
2029:         })?;
2030:         // A successful window join can still lack a single-document editable witness.
2031:         if multiple
2032:             && !modal
2033:             && sample
2034:                 .snapshot
2035:                 .editable
2036:                 .as_ref()
2037:                 .is_err_and(|reason| reason == "ax_ambiguous_window")
2038:         {
2039:             sample.snapshot.editable = Err("ax_multiple_program_windows".into());
2040:         }
2041:         Ok(sample)
2042:     }
2043: 
2044:     fn capture_probe(
2045:         &mut self,
2046:         w: &Witness,
2047:         title: &str,
2048:         main: u32,
2049:         multiple: bool,
2050:         mode: ProgramRead<'_>,
2051:     ) -> Result<ProgramSample> {
2052:         let sample = self.probe(w, Some(title), main, multiple, mode)?;
2053:         #[cfg(test)]
2054:         if let Some(after) = tests::AFTER_PROGRAM_PRE_PROBE.take() {
2055:             after(&sample);
2056:         }
2057:         if sample.retained {
2058:             // A poll's retained sample predates this capture. Pair two live reads.
2059:             self.probe(w, Some(title), main, multiple, ProgramRead::Recheck(None))
2060:         } else {
2061:             Ok(sample)
2062:         }
2063:     }
2064: 
2065:     fn expects_editor(w: &Witness, main: u32) -> bool {
2066:         w.xid == main && w.executable.file_name().is_some_and(|name| name == "gedit")
2067:     }
2068: 
2069:     fn raster_text_receiver(w: &Witness, main: u32, editable: Option<&Editable>) -> bool {
2070:         !Self::expects_editor(w, main) || editable.is_some_and(|edit| edit.focused)
2071:     }
2072: 
2073:     fn joined_raster_input(
2074:         snapshot: &ProgramSnapshot,
2075:         drawable: &Witness,
2076:         main: u32,
2077:     ) -> (bool, bool, bool) {
2078:         let pointer = !Self::ambiguous_editable(snapshot);
2079:         // Key and text gestures both resolve the focused target.
2080:         let target = Self::raster_target(snapshot, &Gesture::VisualText(String::new()));
2081:         let key = target
2082:             .as_ref()
2083:             .is_ok_and(|target| target.is_some() || pointer);
2084:         let document_key =
2085:             target.as_ref().is_ok_and(Option::is_none) && snapshot.cut.document.is_some();
2086:         let editable = match target {
2087:             Ok(Some(ProgramTarget::Editable(edit))) => Some(edit),
2088:             _ => None,
2089:         };
2090:         let text = key && Self::raster_text_receiver(drawable, main, editable);
2091:         (pointer, key || document_key, text)
2092:     }
2093: 
2094:     fn ambiguous_editable(snapshot: &ProgramSnapshot) -> bool {
2095:         snapshot
2096:             .editable
2097:             .as_ref()
2098:             .is_err_and(|reason| reason.starts_with("ax_ambiguous"))
2099:     }
2100: 
2101:     fn join(
2102:         before: ProgramSample,
2103:         after: ProgramSample,
2104:         expects_editor: bool,
2105:     ) -> Result<ProgramSample> {
2106:         ProgramSample::join(before, after, expects_editor)
2107:     }
2108: 
2109:     fn published(&self, frame: &str) -> Option<&EditSnapshot> {
2110:         let view = self
2111:             .publication
2112:             .as_ref()
2113:             .filter(|view| view.frame == frame)?;
2114:         Some(&view.snapshot().ok()?.editable)
2115:     }
2116: 
2117:     fn click(&self, frame: &str, w: &Witness, id: &str) -> Option<&ClickTarget> {
2118:         let view = self.publication.as_ref()?;
2119:         if view.frame != frame || &view.drawable != w {
2120:             return None;
2121:         }
2122:         let (issued, index) = id.strip_prefix("click-")?.rsplit_once('-')?;
2123:         let target = index.parse::<usize>().ok()?;
2124:         if issued != frame || index != target.to_string() {
2125:             return None;
2126:         }
2127:         view.snapshot().ok()?.targets.get(target)
2128:     }
2129: 
2130:     fn view(&self, frame: &str, drawable: &Witness, main: u32) -> Option<Value> {
2131:         let view = self
2132:             .publication
2133:             .as_ref()
2134:             .filter(|view| view.frame == frame && &view.drawable == drawable)?;
2135:         let mut reply = json!({"status":"unavailable","frame_id":frame});
2136:         if let Ok(snapshot) = view.snapshot() {
2137:             match &snapshot.editable {
2138:                 Ok(edit) => reply = edit.view(frame),
2139:                 Err(reason) => reply["reason"] = json!(reason),
2140:             }
2141:             if !snapshot.targets.is_empty() {
2142:                 reply["click_targets"] = snapshot.click_views();
2143:             }
2144:             if snapshot.click_budget_omitted_count > 0 {
2145:                 reply["click_budget_omitted"] = json!(true);
2146:                 reply["click_budget_omitted_count"] = json!(snapshot.click_budget_omitted_count);
2147:             }
2148:             if snapshot.walk_failure.is_none() && !snapshot.click_inventory_stable {
2149:                 reply["click_inventory_changed"] = json!(true);
2150:             }
2151:             if !snapshot.cut.is_empty() {
2152:                 reply["ax_tree_cut"] = snapshot.cut.view();
2153:             }
2154:         }
2155:         if let ProgramAx::Joined(sample) = &view.ax {
2156:             reply["ax_coverage"] = sample.coverage_view();
2157:             if sample.receiver.spreadsheet() {
2158:                 reply["ax_scope"] = json!("spreadsheet");
2159:             } else if !sample.receiver.tree_complete() {
2160:                 reply["ax_scope"] = json!("window");
2161:             }
2162:         }
2163:         view.ax.project(&mut reply);
2164:         reply["raster_input"] = view.raster_input(main);
2165:         Some(reply)
2166:     }
2167: }
2168: 
2169: #[derive(Clone, Copy, PartialEq, Eq)]
2170: enum FocusCut {
2171:     Source,
2172:     Unmapped,
2173:     Reverting,
2174:     Root,
2175:     Leaving,
2176:     Entering,
2177:     Destination,
2178: }
2179: 
2180: struct DeliveryOutcome {
2181:     dispatch_end: Instant,
2182:     dispatch_end_mono_ns: u64,
2183:     proved: bool,
2184: }
2185: 
2186: struct Activation {
2187:     direction: FocusProgram,
2188:     main: Witness,
2189:     source: Witness,
2190:     root: u32,
2191:     stamp: (u64, u64),
2192:     revert: InputFocus,
2193:     cut: FocusCut,
2194:     root_watch: Option<Watch>,
2195:     dialog_watch: Option<Watch>,
2196:     delivery: Option<DeliveryOutcome>,
2197:     dialog_owner: Option<(u32, u64, PathBuf)>,
2198:     dialog_destroyed: bool,
2199:     created: HashSet<u32>,
2200:     mapped: HashSet<u32>,
2201:     input_only: HashSet<u32>,
2202:     destination: Option<Witness>,
2203:     restack: bool,
2204:     pointer_in: bool,
2205:     pointer_out: bool,
2206:     probing: bool,
2207:     invalid: bool,
2208: }
2209: 
2210: impl Activation {
2211:     fn new(
2212:         x: &X,
2213:         p: &Program,
2214:         source: &Witness,
2215:         direction: FocusProgram,
2216:         owners: &Owners,
2217:     ) -> Result<Self> {
2218:         let root = x11::root(x);
2219:         let focus = x.get_input_focus()?.reply()?;
2220:         let opening = direction == FocusProgram::Dialog;
2221:         require(focus.focus == source.xid, "stale_focus")?;
2222:         let main = x11::drawable(
2223:             x,
2224:             p.main.xid,
2225:             (p.main.pid, p.main.start_time, p.main.executable.clone()),
2226:             !p.main.class.is_empty(),
2227:             true,
2228:         )?;
2229:         same_target(&main, &p.main)?;
2230:         let dialog = x11::direct_modal(x, p.main.xid, |pid| owners.contains_key(&pid))?;
2231:         require(
2232:             if opening {
2233:                 source.xid == p.main.xid && dialog.is_none()
2234:             } else {
2235:                 dialog == Some(source.xid)
2236:                     && source.parent == root
2237:                     && focus.revert_to == InputFocus::PARENT
2238:             },
2239:             "unjoined_effect",
2240:         )?;
2241:         Ok(Self {
2242:             direction,
2243:             main,
2244:             source: source.clone(),
2245:             root,
2246:             stamp: p.focus,
2247:             revert: focus.revert_to,
2248:             cut: FocusCut::Source,
2249:             root_watch: None,
2250:             dialog_watch: None,
2251:             delivery: None,
2252:             dialog_owner: None,
2253:             dialog_destroyed: false,
2254:             created: HashSet::new(),
2255:             mapped: HashSet::new(),
2256:             input_only: HashSet::new(),
2257:             destination: None,
2258:             restack: false,
2259:             pointer_in: false,
2260:             pointer_out: false,
2261:             probing: false,
2262:             invalid: false,
2263:         })
2264:     }
2265: 
2266:     fn arm(&mut self, x: &X) -> Result<()> {
2267:         add_watch(
2268:             x,
2269:             self.root,
2270:             EventMask::SUBSTRUCTURE_NOTIFY | EventMask::FOCUS_CHANGE,
2271:             &mut self.root_watch,
2272:         )?;
2273:         if !self.opening() {
2274:             add_watch(x, self.source.xid, window_events(), &mut self.dialog_watch)?;
2275:         }
2276:         Ok(())
2277:     }
2278: 
2279:     fn opening(&self) -> bool {
2280:         self.direction == FocusProgram::Dialog
2281:     }
2282: 
2283:     fn dialog(&self) -> Option<u32> {
2284:         if self.opening() {
2285:             self.dialog_watch.map(|(id, _)| id)
2286:         } else {
2287:             Some(self.source.xid)
2288:         }
2289:     }
2290: 
2291:     fn source_focus(&self) -> u32 {
2292:         if self.opening() {
2293:             self.main.xid
2294:         } else {
2295:             self.root
2296:         }
2297:     }
2298: 
2299:     fn focus_event(&mut self, enter: bool, id: u32, mode: NotifyMode, detail: NotifyDetail) {
2300:         use FocusCut::*;
2301:         if mode != NotifyMode::NORMAL {
2302:             self.invalid = true;
2303:             return;
2304:         }
2305:         let main = self.main.xid;
2306:         let next = match (self.cut, enter, detail) {
2307:             (Unmapped, false, NotifyDetail::ANCESTOR) if self.dialog() == Some(id) => Reverting,
2308:             (Reverting, true, NotifyDetail::INFERIOR) if id == self.root => Root,
2309:             (Leaving, false, NotifyDetail::NONLINEAR) if self.opening() && id == main => Entering,
2310:             (Leaving, false, NotifyDetail::INFERIOR) if !self.opening() && id == self.root => {
2311:                 Entering
2312:             }
2313:             (Entering, true, NotifyDetail::NONLINEAR)
2314:                 if self.opening() && self.dialog() == Some(id) =>
2315:             {
2316:                 Destination
2317:             }
2318:             (Entering, true, NotifyDetail::ANCESTOR) if !self.opening() && id == main => {
2319:                 Destination
2320:             }
2321:             (Root, true, NotifyDetail::POINTER)
2322:                 if !self.opening() && id == main && !self.pointer_in =>
2323:             {
2324:                 self.pointer_in = true;
2325:                 Root
2326:             }
2327:             (Leaving, false, NotifyDetail::POINTER)
2328:                 if !self.opening() && id == main && !self.pointer_out =>
2329:             {
2330:                 self.pointer_out = true;
2331:                 Leaving
2332:             }
2333:             _ => {
2334:                 self.invalid = true;
2335:                 return;
2336:             }
2337:         };
2338:         self.cut = next;
2339:     }
2340: 
2341:     fn observe(&mut self, event: &Event) {
2342:         let dialog = self.dialog();
2343:         let main = self.main.xid;
2344:         let protected = |id| id == main || dialog == Some(id);
2345:         match event {
2346:             Event::FocusIn(e) => self.focus_event(true, e.event, e.mode, e.detail),
2347:             Event::FocusOut(e) => self.focus_event(false, e.event, e.mode, e.detail),
2348:             Event::CreateNotify(e) if e.parent == self.root => {
2349:                 self.invalid |= protected(e.window) || self.mapped.contains(&e.window);
2350:                 if self.opening() && !e.override_redirect {
2351:                     self.invalid |= !self.created.insert(e.window);
2352:                 }
2353:             }
2354:             Event::MapNotify(e) if e.event == self.root => {
2355:                 if e.override_redirect {
2356:                     self.created.remove(&e.window);
2357:                 }
2358:                 self.invalid |= !self.mapped.insert(e.window)
2359:                     || e.window == main
2360:                     || dialog == Some(e.window)
2361:                         && (e.override_redirect || !self.opening() || self.cut != FocusCut::Source);
2362:             }
2363:             Event::UnmapNotify(e) if e.event == self.root => {
2364:                 self.created.remove(&e.window);
2365:                 self.mapped.remove(&e.window);
2366:                 let input_only = self.input_only.remove(&e.window);
2367:                 if dialog == Some(e.window)
2368:                     && !self.opening()
2369:                     && self.cut == FocusCut::Source
2370:                     && !e.from_configure
2371:                 {
2372:                     self.cut = FocusCut::Unmapped;
2373:                 } else {
2374:                     self.invalid |= protected(e.window) || !input_only;
2375:                 }
2376:             }
2377:             Event::DestroyNotify(e) if e.event == self.root || e.event == e.window => {
2378:                 if dialog == Some(e.window) {
2379:                     self.dialog_destroyed = true;
2380:                     self.invalid |= self.opening()
2381:                         || matches!(
2382:                             self.cut,
2383:                             FocusCut::Source | FocusCut::Unmapped | FocusCut::Reverting
2384:                         );
2385:                 } else {
2386:                     self.created.remove(&e.window);
2387:                     self.input_only.remove(&e.window);
2388:                     self.invalid |= e.window == main || self.mapped.remove(&e.window);
2389:                 }
2390:             }
2391:             Event::ReparentNotify(e) if e.event == self.root || e.event == e.window => {
2392:                 self.created.remove(&e.window);
2393:                 self.input_only.remove(&e.window);
2394:                 self.invalid |= protected(e.window) || self.mapped.remove(&e.window);
2395:             }
2396:             Event::PropertyNotify(e)
2397:                 if protected(e.window) && e.atom == u32::from(AtomEnum::WM_TRANSIENT_FOR) =>
2398:             {
2399:                 self.invalid = true;
2400:             }
2401:             Event::CirculateNotify(e) if protected(e.window) => self.invalid = true,
2402:             Event::ConfigureNotify(e) if e.event == e.window && protected(e.window) => {
2403:                 if self.opening() && dialog == Some(e.window) && !self.mapped.contains(&e.window) {
2404:                     // The client may finish laying out its unmapped window before the map cut.
2405:                     return;
2406:                 }
2407:                 let expected = self.restack
2408:                     && self.destination.as_ref().is_some_and(|w| {
2409:                         w.xid == e.window
2410:                             && w.width == e.width
2411:                             && w.height == e.height
2412:                             && i32::from(w.x) == i32::from(e.x) + i32::from(e.border_width)
2413:                             && i32::from(w.y) == i32::from(e.y) + i32::from(e.border_width)
2414:                     });
2415:                 self.restack = false;
2416:                 self.invalid |= !expected;
2417:             }
2418:             _ => (),
2419:         }
2420:     }
2421: 
2422:     fn valid(&self) -> Result<()> {
2423:         require(!self.invalid, "unjoined_effect")
2424:     }
2425: 
2426:     fn check_competitors(&mut self, x: &X, expected: Option<u32>) -> Result<()> {
2427:         for &id in &self.mapped {
2428:             if Some(id) != expected {
2429:                 let a = x
2430:                     .get_window_attributes(id)?
2431:                     .reply()
2432:                     .map_err(|e| x11::target_error(id, e))?;
2433:                 // Window class cannot change during a generation. A vanished mapping
2434:                 // or a mutable transient hint cannot prove this exclusion.
2435:                 require(a.class == WindowClass::INPUT_ONLY, "unjoined_effect")?;
2436:                 self.input_only.insert(id);
2437:             }
2438:         }
2439:         self.mapped.retain(|&id| Some(id) == expected);
2440:         Ok(())
2441:     }
2442: 
2443:     fn ready(
2444:         &mut self,
2445:         x: &X,
2446:         owners: &Owners,
2447:         windows: &mut WatchedWindows,
2448:     ) -> Result<Option<Witness>> {
2449:         self.valid()?;
2450:         x11::live(x, &self.main, true)?;
2451:         let focus = x.get_input_focus()?.reply()?;
2452:         let owned = |pid| owners.contains_key(&pid);
2453:         let modal = x11::direct_modal(x, self.main.xid, owned)?;
2454:         self.check_competitors(x, if self.opening() { modal } else { None })?;
2455:         if !self.opening() {
2456:             if self.cut == FocusCut::Source {
2457:                 require(
2458:                     focus.focus == self.source.xid
2459:                         && focus.revert_to == self.revert
2460:                         && modal == Some(self.source.xid)
2461:                         && owners.get(&self.source.pid).is_some_and(|(birth, exe)| {
2462:                             *birth == self.source.start_time && *exe == self.source.executable
2463:                         }),
2464:                     "unjoined_effect",
2465:                 )?;
2466:                 x11::live(x, &self.source, true)?;
2467:                 return Ok(None);
2468:             }
2469:             require(
2470:                 self.cut == FocusCut::Root
2471:                     && focus.focus == self.root
2472:                     && focus.revert_to == InputFocus::NONE
2473:                     && modal.is_none(),
2474:                 "unjoined_effect",
2475:             )?;
2476:             let id = self.source.xid;
2477:             let a = x11::sibling_reply(id, x.get_window_attributes(id)?.reply())?;
2478:             require(
2479:                 if self.dialog_destroyed {
2480:                     a.is_none()
2481:                 } else {
2482:                     a.is_some_and(|a| a.map_state == MapState::UNMAPPED)
2483:                         && x11::transient(x, id)? == Some(self.main.xid)
2484:                 },
2485:                 "unjoined_effect",
2486:             )?;
2487:             return Ok(Some(self.main.clone()));
2488:         }
2489: 
2490:         require(
2491:             focus.focus == self.main.xid && focus.revert_to == self.revert,
2492:             "unjoined_effect",
2493:         )?;
2494:         if self.dialog_watch.is_none() {
2495:             let mut candidate = modal;
2496:             for &id in &self.created {
2497:                 if self.mapped.contains(&id) {
2498:                     continue;
2499:                 }
2500:                 let Some(a) = x11::sibling_reply(id, x.get_window_attributes(id)?.reply())? else {
2501:                     continue;
2502:                 };
2503:                 if a.class == WindowClass::INPUT_OUTPUT
2504:                     && !a.override_redirect
2505:                     && x11::client_pid(x, id)?.is_some_and(owned)
2506:                     && x11::transient(x, id)? == Some(self.main.xid)
2507:                 {
2508:                     require(candidate.replace(id).is_none(), "unjoined_effect")?;
2509:                 }
2510:             }
2511:             if let Some(id) = candidate {
2512:                 require(
2513:                     self.created.contains(&id) && x11::top(x, id)? == id,
2514:                     "unjoined_effect",
2515:                 )?;
2516:                 let pid =
2517:                     x11::client_pid(x, id)?.ok_or_else(|| Fault::refuse("foreign_transient"))?;
2518:                 let (birth, executable) = owners
2519:                     .get(&pid)
2520:                     .ok_or_else(|| Fault::refuse("foreign_transient"))?;
2521:                 self.dialog_owner = Some((pid, *birth, executable.clone()));
2522:                 windows.enroll(x, id)?;
2523:                 add_watch(x, id, window_events(), &mut self.dialog_watch)?;
2524:             }
2525:         }
2526:         let Some((id, _)) = self.dialog_watch else {
2527:             return Ok(None);
2528:         };
2529:         let (pid, birth, exe) = self.dialog_owner.as_ref().unwrap();
2530:         require(
2531:             owners
2532:                 .get(pid)
2533:                 .is_some_and(|(since, path)| since == birth && path == exe),
2534:             "stale_process",
2535:         )?;
2536:         require(
2537:             x11::client_pid(x, id)? == Some(*pid) && x11::transient(x, id)? == Some(self.main.xid),
2538:             "unjoined_effect",
2539:         )?;
2540:         if modal.is_none() {
2541:             require(
2542:                 self.created.contains(&id) && !self.mapped.contains(&id),
2543:                 "unjoined_effect",
2544:             )?;
2545:             return Ok(None);
2546:         }
2547:         require(
2548:             modal == Some(id) && self.mapped.contains(&id),
2549:             "unjoined_effect",
2550:         )?;
2551:         Ok(Some(x11::drawable(
2552:             x,
2553:             id,
2554:             (*pid, *birth, exe.clone()),
2555:             false,
2556:             true,
2557:         )?))
2558:     }
2559: 
2560:     fn receipt(&self, after: &Frame) -> Value {
2561:         let endpoint =
2562:             |w: &Witness| json!({"xid":w.xid,"rect":[w.x,w.y,w.width,w.height],"parent":w.parent});
2563:         let target = self.destination.as_ref().unwrap();
2564:         json!({
2565:             "operation":"FocusProgram","trigger":if self.opening() {"map"} else {"unmap"},
2566:             "root":self.root,"main":self.main.xid,"from_focus":self.source_focus(),"to_focus":target.xid,
2567:             "before":endpoint(&self.source),"after":endpoint(target),"revision_before":self.stamp.0,
2568:             "revision_after":self.stamp.0 + 1,"control_epoch":after.control_epoch
2569:         })
2570:     }
2571: }
2572: 
2573: /// Drain watched events. Structure changes of `main` keep their meaning; those of another
2574: /// watched window (a program transient) only advance control.
2575: fn drain(
2576:     x: &X,
2577:     main: u32,
2578:     geometry: &mut u64,
2579:     control: &mut u64,
2580:     windows: &mut WatchedWindows,
2581: ) -> Result<()> {
2582:     drain_events(x, main, (geometry, control, windows), None)
2583: }
2584: 
2585: fn drain_events(
2586:     x: &X,
2587:     main: u32,
2588:     epochs: (&mut u64, &mut u64, &mut WatchedWindows),
2589:     mut activation: Option<&mut Activation>,
2590: ) -> Result<()> {
2591:     drain_observing(x, main, epochs, |event| {
2592:         if let Some(a) = activation.as_deref_mut() {
2593:             // The input availability probes run under our server grab, between drains.
2594:             if a.probing
2595:                 && match event {
2596:                     Event::FocusIn(e) | Event::FocusOut(e) => {
2597:                         matches!(e.mode, NotifyMode::GRAB | NotifyMode::UNGRAB)
2598:                             && matches!(e.detail, NotifyDetail::NONLINEAR | NotifyDetail::POINTER)
2599:                     }
2600:                     _ => false,
2601:                 }
2602:             {
2603:                 return false;
2604:             }
2605:             a.observe(event);
2606:         }
2607:         true
2608:     })
2609: }
2610: 
2611: fn drain_observing(
2612:     x: &X,
2613:     main: u32,
2614:     epochs: (&mut u64, &mut u64, &mut WatchedWindows),
2615:     observe: impl FnMut(&Event) -> bool,
2616: ) -> Result<()> {
2617:     drain_pending(x, main, epochs, Vec::new(), observe)
2618: }
2619: 
```
