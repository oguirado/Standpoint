# src/run_grounding.rs, lines 1748 to 2614, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/run_grounding.rs

```text
1748: enum Native {
1749:     Field(BrowserField),
1750:     Control(ClickTarget),
1751:     Editor(Editable),
1752: }
1753: 
1754: #[derive(Clone, PartialEq)]
1755: struct Row {
1756:     key: Key,
1757:     id: String,
1758:     native: Native,
1759: }
1760: 
1761: fn field_id(field: &BrowserField) -> Result<String> {
1762:     field.row["id"]
1763:         .as_str()
1764:         .map(str::to_owned)
1765:         .ok_or_else(|| Fault::refuse("stale_browser_target"))
1766: }
1767: 
1768: impl Row {
1769:     fn field(f: &BrowserField, id: String) -> Result<Self> {
1770:         Ok(Self {
1771:             key: Key::Field(field_id(f)?),
1772:             id,
1773:             native: Native::Field(f.clone()),
1774:         })
1775:     }
1776: 
1777:     fn bounds(&self) -> Result<Rect> {
1778:         let bounds = match &self.native {
1779:             Native::Field(field) => field.row["box"].clone(),
1780:             Native::Control(_) => {
1781:                 let Key::Control(t) = &self.key else {
1782:                     return Err(Fault::refuse("stale_target"));
1783:                 };
1784:                 json!(t.bounds)
1785:             }
1786:             Native::Editor(e) => e.view("")["bounds"].clone(),
1787:         };
1788:         let [x, y, w, h] =
1789:             serde_json::from_value(bounds).map_err(|_| Fault::refuse("outside_frame"))?;
1790:         Ok(Rect { x, y, w, h })
1791:     }
1792: 
1793:     fn browser_field(&self) -> Option<&BrowserField> {
1794:         match &self.native {
1795:             Native::Field(field) => Some(field),
1796:             _ => None,
1797:         }
1798:     }
1799: }
1800: 
1801: fn program_rows(snapshot: &ProgramSnapshot, id: &str) -> Vec<Row> {
1802:     let mut rows: Vec<_> = snapshot
1803:         .targets
1804:         .iter()
1805:         .enumerate()
1806:         .map(|(i, c)| Row {
1807:             key: Key::Control(c.into()),
1808:             id: format!("click-{id}-{i}"),
1809:             native: Native::Control(c.clone()),
1810:         })
1811:         .collect();
1812:     if let Ok(e) = &snapshot.editable {
1813:         rows.push(Row {
1814:             key: Key::Editor(e.object().into()),
1815:             id: Editable::element_id(id),
1816:             native: Native::Editor(e.clone()),
1817:         });
1818:     }
1819:     rows
1820: }
1821: 
1822: fn by_key<'a>(rows: &'a [Row], key: &Key) -> Result<&'a Row> {
1823:     unique(
1824:         rows.iter().filter(|r| &r.key == key),
1825:         match key {
1826:             Key::Field(_) => "stale_browser_target",
1827:             _ => "ax_target_changed",
1828:         },
1829:     )
1830: }
1831: 
1832: fn edited_browser_row<'a>(
1833:     after: &'a [Row],
1834:     key: &Key,
1835:     field: &BrowserField,
1836:     proof: &Value,
1837:     typing: bool,
1838: ) -> Result<&'a Row> {
1839:     const STALE: &str = "stale_browser_target";
1840:     let next = if let Some(backend) = proof["backend"].as_i64() {
1841:         unique(
1842:             after.iter().filter(|row| {
1843:                 row.browser_field()
1844:                     .is_some_and(|field| field.backend() == backend)
1845:             }),
1846:             STALE,
1847:         )?
1848:     } else {
1849:         // The select focus transition proves the original receiver by key.
1850:         require(
1851:             proof["backend"].is_null() && !typing && field.row.get("select").is_some(),
1852:             STALE,
1853:         )?;
1854:         by_key(after, key)?
1855:     };
1856:     let current = next.browser_field().ok_or_else(|| Fault::refuse(STALE))?;
1857:     if current.backend() == field.backend() {
1858:         let mut expected = field.clone();
1859:         expected.row["focused"] = json!(true);
1860:         if typing {
1861:             expected.row["value_len"] = current.row["value_len"].clone();
1862:         }
1863:         // A single-line field first acquires its Enter policy on focus.
1864:         let first_focus = !typing && field.row["focused"] == false;
1865:         require(
1866:             current.row == expected.row && (first_focus || current == &expected),
1867:             STALE,
1868:         )?;
1869:     } else {
1870:         require(
1871:             field.same_control(current)
1872:                 && current.editable()
1873:                 && current.row["focused"] == true
1874:                 && current.bounds() == field.bounds(),
1875:             STALE,
1876:         )?;
1877:     }
1878:     Ok(next)
1879: }
1880: 
1881: #[test]
1882: fn mu28_select_focus_joins_without_a_backend() {
1883:     let field = BrowserField::test_select();
1884:     let key = Key::Field(field_id(&field).unwrap());
1885:     let proof = json!({"kind": "focused_control"});
1886:     let mut focused = field.clone();
1887:     focused.row["focused"] = json!(true);
1888:     let after = [Row::field(&focused, "successor".into()).unwrap()];
1889:     let next = edited_browser_row(&after, &key, &field, &proof, false).unwrap();
1890:     assert!(next.key == key && next.id == "successor");
1891: 
1892:     focused.row["select"]["value"] = json!("afternoon");
1893:     let after = [Row::field(&focused, "successor".into()).unwrap()];
1894:     assert!(
1895:         matches!(edited_browser_row(&after, &key, &field, &proof, false),
1896:                      Err(error) if error.code == "stale_browser_target")
1897:     );
1898: }
1899: 
1900: struct Transition {
1901:     previous: Key,
1902:     key: Key,
1903:     after: Vec<Row>,
1904:     popups: Option<Vec<x11::SurfaceRect>>,
1905:     evidence: FocusTransition,
1906: }
1907: 
1908: struct FocusTransition {
1909:     walks: Option<(ax::Walk, ax::Walk)>,
1910:     focus: Option<(Key, Key)>,
1911: }
1912: 
1913: struct Targets {
1914:     issued: Vec<Row>,
1915:     steps: HashMap<u8, Key>,
1916:     committed_rows: Option<Vec<Row>>,
1917:     offer_popups: Option<Vec<x11::SurfaceRect>>,
1918:     last: Option<FocusTransition>,
1919:     reader: Option<ax::Reader>,
1920: }
1921: 
1922: impl Targets {
1923:     fn issued(b: &Binding, id: &str) -> Result<Self> {
1924:         let mut offer_popups = None;
1925:         let issued = if let Some(browser) = &b.owned_browser {
1926:             let at = browser
1927:                 .publication
1928:                 .as_ref()
1929:                 .filter(|at| at.frame == id)
1930:                 .ok_or_else(|| Fault::refuse("stale_frame"))?;
1931:             offer_popups = Some(at.popups.clone());
1932:             at.fields
1933:                 .as_deref()
1934:                 .unwrap_or_default()
1935:                 .iter()
1936:                 .map(|field| Row::field(field, field_id(field)?))
1937:                 .collect::<Result<_>>()?
1938:         } else if let Some(at) = b
1939:             .program_edit
1940:             .as_ref()
1941:             .and_then(|edit| edit.publication.as_ref())
1942:             && at.frame == id
1943:             && at.drawable == b.w
1944:             && let Ok(sample) = at.ax.sample()
1945:             && sample.receiver.tree_complete()
1946:         {
1947:             program_rows(&sample.snapshot, id)
1948:         } else {
1949:             // A raster-only publication confers no semantic names.
1950:             Vec::new()
1951:         };
1952:         Ok(Self {
1953:             issued,
1954:             steps: HashMap::new(),
1955:             committed_rows: None,
1956:             offer_popups,
1957:             last: None,
1958:             reader: None,
1959:         })
1960:     }
1961: 
1962:     fn lookup<'a>(&self, locator: &'a Locator) -> Result<(&Key, Option<&'a Relation>)> {
1963:         let issued = |id: &str| {
1964:             unique(self.issued.iter().filter(|r| r.id == id), "invalid_anchor").map(|r| &r.key)
1965:         };
1966:         match locator {
1967:             Locator::Id { id } => Ok((issued(id)?, None)),
1968:             Locator::Relation { relation } => {
1969:                 let anchor = match relation {
1970:                     Relation::Child { anchor, .. }
1971:                     | Relation::ControlledBy { anchor }
1972:                     | Relation::LabelledBy { anchor }
1973:                     | Relation::FocusSuccessor { anchor } => anchor,
1974:                 };
1975:                 let key = match anchor {
1976:                     Anchor::Id(id) => issued(id)?,
1977:                     Anchor::Step(step) => self
1978:                         .steps
1979:                         .get(step)
1980:                         .ok_or_else(|| Fault::refuse("invalid_anchor"))?,
1981:                 };
1982:                 Ok((key, Some(relation)))
1983:             }
1984:             _ => Err(Fault::refuse("unsupported_target")),
1985:         }
1986:     }
1987: 
1988:     fn expected(&self) -> &[Row] {
1989:         self.committed_rows.as_deref().unwrap_or(&self.issued)
1990:     }
1991: 
1992:     fn commit(&mut self, step: u8, transition: Option<Transition>) {
1993:         // A visual step breaks the immediate focus transition, but the next
1994:         // semantic lookup must still compare against the last committed rows.
1995:         self.last = transition.map(|t| {
1996:             if t.previous != t.key {
1997:                 for key in self
1998:                     .issued
1999:                     .iter_mut()
2000:                     .map(|row| &mut row.key)
2001:                     .chain(self.steps.values_mut())
2002:                 {
2003:                     if *key == t.previous {
2004:                         *key = t.key.clone();
2005:                     }
2006:                 }
2007:             }
2008:             self.steps.insert(step, t.key);
2009:             // A browser read preserves the rows and cover of the last offer.
2010:             if t.popups.is_some() || self.offer_popups.is_none() {
2011:                 self.committed_rows = Some(t.after);
2012:                 self.offer_popups = t.popups;
2013:             }
2014:             t.evidence
2015:         });
2016:     }
2017: }
2018: 
2019: fn field_focus(rows: &[Row]) -> Result<Option<Key>> {
2020:     let mut focused = rows
2021:         .iter()
2022:         .filter(|r| matches!(&r.native,Native::Field(f) if f.row["focused"]==true));
2023:     let first = focused.next().map(|r| r.key.clone());
2024:     require(focused.next().is_none(), "ambiguous_target")?;
2025:     Ok(first)
2026: }
2027: 
2028: fn rekey(live: &BrowserField, stable: &BrowserField) -> bool {
2029:     let mut canonical = live.clone();
2030:     canonical.row["id"] = stable.row["id"].clone();
2031:     if canonical.row["container"]["id"].is_string() && stable.row["container"]["id"].is_string() {
2032:         canonical.row["container"]["id"] = stable.row["container"]["id"].clone();
2033:     }
2034:     // Includes private backend, activation policy, hit point and all row data.
2035:     canonical == *stable
2036: }
2037: 
2038: impl Grounding<'_> {
2039:     fn browser_rows(&mut self, id: &str, after_input: bool) -> Result<Vec<Row>> {
2040:         let b = &mut self.binding;
2041:         b.browser_observe(id)?;
2042:         let browser = b
2043:             .owned_browser
2044:             .as_mut()
2045:             .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
2046:         let at = browser
2047:             .publication
2048:             .as_ref()
2049:             .filter(|at| at.frame == id)
2050:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
2051:         let fields = at
2052:             .fields
2053:             .as_ref()
2054:             .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
2055:         self.trace.field_reads += 1;
2056:         let expected = self.targets.expected();
2057:         if !after_input
2058:             && fields.len() == expected.len()
2059:             && fields.iter().zip(expected).all(|(f, r)| {
2060:                 f.row["container"].is_null()
2061:                     && matches!(&r.native,Native::Field(prev) if rekey(f,prev))
2062:             })
2063:         {
2064:             return fields
2065:                 .iter()
2066:                 .zip(expected)
2067:                 .map(|(f, old)| {
2068:                     Ok(Row {
2069:                         id: field_id(f)?,
2070:                         ..old.clone()
2071:                     })
2072:                 })
2073:                 .collect();
2074:         }
2075:         // Recompute the original names after changes. Never dispatch with
2076:         // these names. Join the new publication to this whole projection.
2077:         let original = &self
2078:             .original
2079:             .as_ref()
2080:             .ok_or_else(|| Fault::refuse("stale_frame"))?
2081:             .0
2082:             .frame_id;
2083:         self.trace.field_reads += 1;
2084:         let stable = browser
2085:             .port
2086:             .owned_fields(&at.document, &b.w, original, b.sequence)?;
2087:         browser
2088:             .port
2089:             .check_owned_document(&browser.profile, &b.x, &b.w, &at.document)?;
2090:         require(stable.len() == fields.len(), "stale_browser_target")?;
2091:         stable
2092:             .iter()
2093:             .zip(fields)
2094:             .map(|(old, f)| {
2095:                 require(rekey(f, old), "stale_browser_target")?;
2096:                 Row::field(old, field_id(f)?)
2097:             })
2098:             .collect()
2099:     }
2100: 
2101:     fn current_rows(&mut self, after_input: bool) -> Result<Vec<Row>> {
2102:         let id = self.frame()?.frame_id.clone();
2103:         if self.binding.owned_browser.is_some() {
2104:             return timed("cdp", || self.browser_rows(&id, after_input));
2105:         }
2106:         let b = &self.binding;
2107:         let sample = b
2108:             .program_edit
2109:             .as_ref()
2110:             .and_then(|e| e.publication.as_ref())
2111:             .filter(|at| at.drawable == b.w && at.frame == id)
2112:             .ok_or_else(|| Fault::refuse("stale_frame"))?
2113:             .ax
2114:             .sample()?;
2115:         require(sample.receiver.tree_complete(), "ax_tree_incomplete")?;
2116:         Ok(program_rows(&sample.snapshot, &id))
2117:     }
2118: 
2119:     fn read_ax(
2120:         &mut self,
2121:         target: Option<&ax::Target>,
2122:         window: &StepWindow<'_>,
2123:     ) -> Result<ax::Walk> {
2124:         let b = &self.binding;
2125:         let reader = &mut self.targets.reader;
2126:         if reader.is_none() {
2127:             let access = b
2128:                 .program_edit
2129:                 .as_ref()
2130:                 .and_then(|p| p.raster_access.as_ref())
2131:                 .ok_or_else(|| Fault::refuse("ax_target_missing"))?;
2132:             *reader = Some(access.run_reader()?);
2133:         }
2134:         let scope = ax::Scope {
2135:             witness: b.w.clone(),
2136:             title: x11::title(&b.x, b.w.xid)?,
2137:         };
2138:         window.check()?;
2139:         self.trace.walks += 1;
2140:         let walk = timed("atspi", || {
2141:             reader
2142:                 .as_mut()
2143:                 .unwrap()
2144:                 .read(&scope, target, window.deadline())
2145:         })?;
2146:         if let Some((_, previous)) = self
2147:             .targets
2148:             .last
2149:             .as_ref()
2150:             .and_then(|last| last.walks.as_ref())
2151:         {
2152:             require(same_window(previous, &walk), "ax_app_changed")?;
2153:         }
2154:         window.check()?;
2155:         Ok(walk)
2156:     }
2157: }
2158: 
2159: fn semantic_locator(step: &Step) -> Result<&Locator> {
2160:     if step.is_read() {
2161:         let mut state = step.wait_until.as_ref();
2162:         if let Some(Predicate::Event { state: proof, .. }) = state {
2163:             state = Some(proof);
2164:         }
2165:         if let Some(Predicate::Node { target, .. } | Predicate::Text { target, .. }) = state {
2166:             return Ok(target);
2167:         }
2168:     }
2169:     step.target
2170:         .as_ref()
2171:         .ok_or_else(|| Fault::refuse("unsupported_target"))
2172: }
2173: 
2174: struct Selection {
2175:     previous: Key,
2176:     row: Row,
2177:     rows: Vec<Row>,
2178:     walk: Option<ax::Walk>,
2179: }
2180: 
2181: pub(super) struct SemanticGuard<'s> {
2182:     step: &'s Step,
2183:     pin: Pin,
2184:     selected: Selection,
2185:     surface: Option<(Receiver, Rect, Vec<u8>)>,
2186: }
2187: 
2188: impl SemanticGuard<'_> {
2189:     pub(super) fn id(&self) -> &str {
2190:         &self.selected.row.id
2191:     }
2192: }
2193: 
2194: impl Grounding<'_> {
2195:     fn choose(&mut self, step: &Step, window: &StepWindow<'_>) -> Result<Selection> {
2196:         let (key, relation) = self.targets.lookup(semantic_locator(step)?)?;
2197:         let key = key.clone();
2198:         let rows = self.current_rows(false)?;
2199:         let previous = by_key(self.targets.expected(), &key)?;
2200:         let anchor = if relation.is_none()
2201:             && let Some(field) = previous.browser_field()
2202:             && field.editable()
2203:             && matches!(step.action, RunAction::Click {} | RunAction::Type { .. })
2204:         {
2205:             let (live, _) = current_control(field, rows.iter().filter_map(Row::browser_field))?;
2206:             by_key(&rows, &Key::Field(field_id(live)?))?
2207:         } else {
2208:             let row = by_key(&rows, &key)?;
2209:             require(
2210:                 previous.native == row.native,
2211:                 match key {
2212:                     Key::Field(_) => "stale_browser_target",
2213:                     _ => "ax_target_changed",
2214:                 },
2215:             )?;
2216:             row
2217:         };
2218:         let (row, walk) = match &key {
2219:             Key::Control(t) => {
2220:                 let walk = self.read_ax(Some(t), window)?;
2221:                 let target = if let Some(rel) = relation {
2222:                     let edges = if matches!(
2223:                         rel,
2224:                         Relation::ControlledBy { .. } | Relation::LabelledBy { .. }
2225:                     ) {
2226:                         let access = self
2227:                             .binding
2228:                             .program_edit
2229:                             .as_ref()
2230:                             .and_then(|p| p.raster_access.as_ref())
2231:                             .ok_or_else(|| Fault::refuse("ax_target_missing"))?;
2232:                         timed("atspi", || {
2233:                             access.run_edges(&self.binding.w, &walk, window.deadline())
2234:                         })?
2235:                     } else {
2236:                         Vec::new()
2237:                     };
2238:                     let transition = self.targets.last.as_ref().and_then(|t| t.walks.as_ref());
2239:                     let child = ax_relation(&walk, t, rel, &edges, transition)?;
2240:                     require(
2241:                         self.read_ax(Some(&child), window)? == walk,
2242:                         "ax_target_changed",
2243:                     )?;
2244:                     by_key(&rows, &Key::Control(child))?
2245:                 } else {
2246:                     anchor
2247:                 };
2248:                 (target, Some(walk))
2249:             }
2250:             Key::Field(_) => {
2251:                 let r = match relation {
2252:                     None => anchor,
2253:                     Some(Relation::FocusSuccessor { .. }) => {
2254:                         let (from, to) = self
2255:                             .targets
2256:                             .last
2257:                             .as_ref()
2258:                             .and_then(|t| t.focus.as_ref())
2259:                             .ok_or_else(|| Fault::refuse("relation_unproved"))?;
2260:                         require(
2261:                             *from == key && field_focus(&rows)?.as_ref() == Some(to),
2262:                             "relation_unproved",
2263:                         )?;
2264:                         let r = by_key(&rows, to)?;
2265:                         require(
2266:                             by_key(self.targets.expected(), to)?.native == r.native,
2267:                             "stale_browser_target",
2268:                         )?;
2269:                         r
2270:                     }
2271:                     // A projected container is not a direct parent, label
2272:                     // or controller. The field transport proves no such edge.
2273:                     Some(_) => return Err(Fault::refuse("relation_unproved")),
2274:                 };
2275:                 (r, None)
2276:             }
2277:             Key::Editor(_) => {
2278:                 require(relation.is_none(), "relation_unproved")?;
2279:                 (anchor, None)
2280:             }
2281:         };
2282:         if let Native::Control(_) | Native::Editor(_) = &row.native {
2283:             let b = &mut self.binding;
2284:             let main = b.main();
2285:             let multiple = b.dead.program.as_ref().is_some_and(|p| p.live.len() > 1);
2286:             let title = x11::title(&b.x, b.w.xid)?;
2287:             let target = match &row.native {
2288:                 Native::Control(c) => Some(c),
2289:                 _ => None,
2290:             };
2291:             let edit = b
2292:                 .program_edit
2293:                 .as_mut()
2294:                 .ok_or_else(|| Fault::refuse("ax_target_missing"))?;
2295:             let current = edit.probe(
2296:                 &b.w,
2297:                 Some(&title),
2298:                 main,
2299:                 multiple,
2300:                 ProgramRead::Recheck(target),
2301:             )?;
2302:             let published = edit
2303:                 .publication
2304:                 .as_ref()
2305:                 .ok_or_else(|| Fault::refuse("stale_frame"))?
2306:                 .ax
2307:                 .sample()?;
2308:             require(
2309:                 current.receiver == published.receiver,
2310:                 "ax_receiver_changed",
2311:             )?;
2312:             require(
2313:                 current.snapshot.targets == published.snapshot.targets
2314:                     && current.snapshot.editable == published.snapshot.editable,
2315:                 "ax_target_changed",
2316:             )?;
2317:         }
2318:         Ok(Selection {
2319:             previous: if relation.is_none() {
2320:                 key
2321:             } else {
2322:                 row.key.clone()
2323:             },
2324:             row: row.clone(),
2325:             rows,
2326:             walk,
2327:         })
2328:     }
2329: 
2330:     fn check_cell(&mut self, guard: &SemanticGuard<'_>, window: &StepWindow<'_>) -> Result<()> {
2331:         self.validate(window)?;
2332:         guard.pin.check(self.frame()?, window)?;
2333:         let Some((receiver, cell, baseline)) = &guard.surface else {
2334:             return Ok(());
2335:         };
2336:         let b = &self.binding;
2337:         let owners = b
2338:             .program
2339:             .as_ref()
2340:             .map(|p| p.owners(&b.x, &b.w))
2341:             .transpose()?;
2342:         let point = guard.selected.row.bounds()?;
2343:         let center = (
2344:             (point.x + point.w / 2) as u16,
2345:             (point.y + point.h / 2) as u16,
2346:         );
2347:         let browser = b.owned_browser.is_some();
2348:         if *cell == extent(b.w.width, b.w.height) {
2349:             self.trace.full += 1;
2350:         } else {
2351:             self.trace.narrow += 1;
2352:         }
2353:         x11::grabbed(&b.x, || {
2354:             if browser {
2355:                 require(
2356:                     x11::browser_surface(&b.x, &b.w)?.is_empty(),
2357:                     "stale_browser_target",
2358:                 )?;
2359:             } else {
2360:                 x11::unobscured(&b.x, &b.w)?;
2361:             }
2362:             receiver.check(&b.x, &b.w, center, x11::focus(&b.x, b.w.xid)?, |pid| {
2363:                 owners
2364:                     .as_ref()
2365:                     .map_or(pid == b.w.pid, |set| set.contains_key(&pid))
2366:             })?;
2367:             let pixels = timed("observe_capture", || {
2368:                 read_pixels(&b.x, &b.w, browser, *cell)
2369:             })?;
2370:             require(pixels == *baseline, "stale_region")
2371:         })?;
2372:         window.check()
2373:     }
2374: 
2375:     fn resolve_semantic<'s>(
2376:         &mut self,
2377:         step: &'s Step,
2378:         window: &StepWindow<'_>,
2379:     ) -> Result<SemanticGuard<'s>> {
2380:         require(self.ready, "run_stopped")?;
2381:         window.check()?;
2382:         self.targets.lookup(semantic_locator(step)?)?;
2383:         self.start(window, false)?;
2384:         let selected = self.choose(step, window)?;
2385:         let area = selected.row.bounds()?;
2386:         let (f, bytes, _) = self.live()?;
2387:         let frame = extent(f.width, f.height);
2388:         require(contains(frame, area), "outside_frame")?;
2389:         let edit = if !step.is_read()
2390:             && let Some(browser) = &self.binding.owned_browser
2391:         {
2392:             let field = by_key(self.targets.expected(), &selected.previous)?
2393:                 .browser_field()
2394:                 .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
2395:             let action = match step.action {
2396:                 RunAction::Click {} => "click",
2397:                 RunAction::Type { .. } => "type",
2398:                 RunAction::Key { .. } => "key",
2399:                 _ => return Err(Fault::refuse("unsupported_action")),
2400:             };
2401:             let popups = self
2402:                 .targets
2403:                 .offer_popups
2404:                 .as_deref()
2405:                 .ok_or_else(|| Fault::refuse("stale_frame"))?;
2406:             let covered = popups.iter().any(|&p| x11::covers(p, field.center()));
2407:             let select = field.row.get("select").is_some();
2408:             require(
2409:                 (!select || step.wait_until.is_some())
2410:                     && browser_actions(
2411:                         browser.click && !covered,
2412:                         browser.type_text,
2413:                         browser.key,
2414:                         field,
2415:                     )
2416:                     .contains(&action),
2417:                 "unsupported_capability",
2418:             )?;
2419:             let edit_key = matches!(&step.action, RunAction::Key { keysym }
2420:                 if field.edit_key(keysym));
2421:             let edit = field.editable() && !select && (action != "key" || edit_key);
2422:             require(
2423:                 !edit || !matches!(step.expect, Some(Expect::Document {})),
2424:                 "unsupported_expectation",
2425:             )?;
2426:             if action == "click" {
2427:                 let at = browser
2428:                     .publication
2429:                     .as_ref()
2430:                     .filter(|at| at.frame == f.frame_id)
2431:                     .ok_or_else(|| Fault::refuse("stale_frame"))?;
2432:                 let live = at.field(&selected.row.id)?;
2433:                 require(
2434:                     !at.popups.iter().any(|&p| x11::covers(p, live.center())),
2435:                     "stale_browser_target",
2436:                 )?;
2437:             }
2438:             edit
2439:         } else {
2440:             false
2441:         };
2442:         let surface = if edit {
2443:             // The CDP edit path qualifies the hit, focus and crop before input.
2444:             None
2445:         } else {
2446:             let point = ((area.x + area.w / 2) as u16, (area.y + area.h / 2) as u16);
2447:             let cell = padded(area, frame, 1);
2448:             Some((
2449:                 Receiver::read(self.binding, point)?,
2450:                 cell,
2451:                 Plane::new(frame, bytes)?.copy(cell)?,
2452:             ))
2453:         };
2454:         let guard = SemanticGuard {
2455:             step,
2456:             pin: Pin::new(f, step, window)?,
2457:             selected,
2458:             surface,
2459:         };
2460:         self.check_cell(&guard, window)?;
2461:         Ok(guard)
2462:     }
2463: 
2464:     // Rejoin the CDP-proved receiver and its paint in the new publication.
2465:     fn join_edit(
2466:         &self,
2467:         guard: &SemanticGuard<'_>,
2468:         after: &[Row],
2469:         proof: &Value,
2470:     ) -> Result<Option<Key>> {
2471:         let row = &guard.selected.row;
2472:         let Some(field) = row.browser_field().filter(|field| field.editable()) else {
2473:             return Ok(None);
2474:         };
2475:         let (kind, pad) = match &guard.step.action {
2476:             RunAction::Click {} => ("focused_control", 8),
2477:             RunAction::Type { .. } => ("field_value", 0),
2478:             RunAction::Key { keysym } if field.edit_key(keysym) => ("field_key", 0),
2479:             _ => return Ok(None),
2480:         };
2481:         let next = edited_browser_row(after, &row.key, field, proof, kind != "focused_control")?;
2482:         let (f, pixels, _) = self.live()?;
2483:         let frame = extent(f.width, f.height);
2484:         let crop = Plane::new(frame, pixels)?.copy(padded(row.bounds()?, frame, pad))?;
2485:         require(
2486:             proof["kind"] == kind && proof["visible_sha256"] == frame::digest(&crop),
2487:             "visible_effect_unproved",
2488:         )?;
2489:         Ok(Some(next.key.clone()))
2490:     }
2491: 
2492:     fn finish_semantic(
2493:         &mut self,
2494:         guard: SemanticGuard<'_>,
2495:         proposal: Option<&str>,
2496:         proof: &Value,
2497:         window: &StepWindow<'_>,
2498:     ) -> Result<()> {
2499:         let pin = &guard.pin;
2500:         if proposal.is_some() {
2501:             // The provider owns delivery and proof. Accept a successor only
2502:             // after exactly one spent grant and one known control advance.
2503:             let b = &self.binding;
2504:             require(
2505:                 !b.uncertain
2506:                     && b.grant.is_none()
2507:                     && b.credits.contains(&pin.frame)
2508:                     && pin.epoch.checked_add(1) == Some(b.control)
2509:                     && pin.sequence == b.sequence,
2510:                 "unjoined_effect",
2511:             )?;
2512:             self.control = b.control;
2513:             self.capture(window)?;
2514:         } else {
2515:             self.validate(window)?;
2516:             pin.check(self.frame()?, window)?;
2517:         }
2518:         let after = self.current_rows(proposal.is_some())?;
2519:         let popups = proposal
2520:             .and(self.binding.owned_browser.as_ref())
2521:             .and_then(|b| b.publication.as_ref())
2522:             .map(|at| at.popups.clone());
2523:         let joined = if proposal.is_some() {
2524:             self.join_edit(&guard, &after, proof)?
2525:         } else {
2526:             require(after == guard.selected.rows, "stale_target")?;
2527:             None
2528:         };
2529:         let SemanticGuard { pin, selected, .. } = guard;
2530:         // A committed input repaints its own control. A later dependent point
2531:         // cannot claim that box, but a read-only step repaints nothing.
2532:         let visual_effect = proposal
2533:             .is_some()
2534:             .then(|| selected.row.bounds())
2535:             .transpose()?;
2536:         let key = joined.unwrap_or(selected.row.key);
2537:         let focus = field_focus(&selected.rows)?
2538:             .zip(field_focus(&after)?)
2539:             .filter(|(old, new)| old != new && proposal.is_some());
2540:         let walks = if let Some(before) = selected.walk {
2541:             let walk = self.read_ax(None, window)?;
2542:             require(same_window(&before, &walk), "ax_app_changed")?;
2543:             require(proposal.is_some() || before == walk, "ax_target_changed")?;
2544:             Some((before, walk))
2545:         } else {
2546:             None
2547:         };
2548:         self.validate(window)?;
2549:         self.pending = Some(Pending {
2550:             pin,
2551:             proposal: proposal.map(str::to_owned),
2552:             visual_effect,
2553:             stimulus: None,
2554:             semantic: Some(Transition {
2555:                 previous: selected.previous,
2556:                 key,
2557:                 after,
2558:                 popups,
2559:                 evidence: FocusTransition { walks, focus },
2560:             }),
2561:         });
2562:         Ok(())
2563:     }
2564: }
2565: 
2566: struct Reprobe<'a, 'b, 's> {
2567:     run: &'a mut Grounding<'b>,
2568:     guard: &'a SemanticGuard<'s>,
2569: }
2570: 
2571: // No event can certify a target. Each reactor probe rejoins the provider
2572: // and samples the actual receiver's pixels under a fresh server grab.
2573: impl Source for Reprobe<'_, '_, '_> {
2574:     type Output = ();
2575:     fn arm(&mut self, window: &StepWindow<'_>) -> Result<()> {
2576:         window.check()
2577:     }
2578:     fn drain(&mut self, window: &StepWindow<'_>) -> Result<()> {
2579:         self.run.validate(window)
2580:     }
2581:     fn fence(&mut self, window: &StepWindow<'_>) -> Result<()> {
2582:         window.check()
2583:     }
2584:     fn probe(&mut self, _: &Watermark, window: &StepWindow<'_>) -> Result<Probe<()>> {
2585:         let live = self.run.choose(self.guard.step, window)?;
2586:         let issued = &self.guard.selected;
2587:         require(
2588:             live.row == issued.row && live.rows == issued.rows && live.walk == issued.walk,
2589:             "stale_target",
2590:         )?;
2591:         self.run.check_cell(self.guard, window)?;
2592:         Ok(Probe::Ready(()))
2593:     }
2594: }
2595: 
2596: #[allow(dead_code, reason = "private run executor seam")]
2597: impl Grounding<'_> {
2598:     pub(super) fn semantic<'s>(
2599:         &mut self,
2600:         step: &'s Step,
2601:         window: &StepWindow<'_>,
2602:     ) -> Result<SemanticGuard<'s>> {
2603:         let start = Instant::now();
2604:         let result = with_child_deadline(window.deadline(), || self.resolve_semantic(step, window));
2605:         self.trace.successor_ns = ns(start);
2606:         if result.is_err() {
2607:             self.ready = false;
2608:             self.retire();
2609:         }
2610:         result
2611:     }
2612: 
2613:     /// The caller supplies its existing provider executor, or a read-only
2614:     /// predicate verifier for a PASSED step. Only a fresh ID crosses this seam.
```
