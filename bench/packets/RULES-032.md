# src/atspi.rs, lines 1705 to 2572, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/atspi.rs

```text
1705: fn owned_path(node: &ObjectRefOwned, app: &str, path: &str) -> bool {
1706:     !node.is_null() && node.name_as_str() == Some(app) && node.path_as_str() == path
1707: }
1708: 
1709: /// Read each node's state, then the role and child count of each live node,
1710: /// in pipelined batches. A large child list is known before it is listed, and
1711: /// a sensitive clickable role's extents and name are read in the same batch.
1712: async fn probe_nodes(bus: &Connection, app: &str, nodes: &[ObjectRefOwned]) -> Result<Vec<Probe>> {
1713:     let states: Vec<StateSet> = run_ax::pipelined(
1714:         nodes
1715:             .iter()
1716:             .map(|node| call(bus, app, node.path_as_str(), ACC, "GetState", &())),
1717:     )
1718:     .await?;
1719:     let live: Vec<usize> = (0..nodes.len())
1720:         .filter(|&i| showing(states[i]) && !states[i].contains(State::Defunct))
1721:         .collect();
1722:     let states = &states;
1723:     let rows: Vec<(u32, Option<i32>, Option<ClickRead>)> =
1724:         run_ax::pipelined(live.iter().map(|&i| async move {
1725:             let path = nodes[i].path_as_str();
1726:             let role: u32 = call(bus, app, path, ACC, "GetRole", &()).await?;
1727:             let children = child_count(bus, app, path).await.ok();
1728:             let click = if click_role(role).is_some() && states[i].contains(State::Sensitive) {
1729:                 let bounds = component_extents(bus, app, path, CoordType::Window).await;
1730:                 let name = property(bus, app, path, ACC, "Name").await;
1731:                 match (bounds, name.map(String::try_from)) {
1732:                     (Ok(bounds), Ok(Ok(name))) => Some((bounds, name)),
1733:                     _ => None,
1734:                 }
1735:             } else {
1736:                 None
1737:             };
1738:             Ok((role, children, click))
1739:         }))
1740:         .await?;
1741:     let mut probed: Vec<_> = states
1742:         .iter()
1743:         .map(|&states| Probe {
1744:             states,
1745:             role: 0,
1746:             children: Some(0),
1747:             click: None,
1748:         })
1749:         .collect();
1750:     for (index, (role, children, click)) in live.into_iter().zip(rows) {
1751:         probed[index].role = role;
1752:         probed[index].children = children;
1753:         probed[index].click = click;
1754:     }
1755:     Ok(probed)
1756: }
1757: 
1758: /// Page an over-limit node to its focused child. The parent must return the
1759: /// same object at the index the child reports.
1760: async fn paged_child(
1761:     bus: &Connection,
1762:     app: &str,
1763:     parent: &str,
1764:     child: &ObjectRefOwned,
1765: ) -> Option<(i32, Probe)> {
1766:     let index: i32 = call(bus, app, child.path_as_str(), ACC, "GetIndexInParent", &())
1767:         .await
1768:         .ok()?;
1769:     if index < 0 || !owned_path(child, app, child.path_as_str()) {
1770:         return None;
1771:     }
1772:     let at: ObjectRefOwned = call(bus, app, parent, ACC, "GetChildAtIndex", &index)
1773:         .await
1774:         .ok()?;
1775:     if &at != child {
1776:         return None;
1777:     }
1778:     let probe = probe_nodes(bus, app, std::slice::from_ref(child))
1779:         .await
1780:         .ok()?
1781:         .pop()?;
1782:     Some((index, probe))
1783: }
1784: 
1785: async fn cut_view(scope: &WalkScope<'_>, (entry, reason): &(Frontier, &'static str)) -> CutSubtree {
1786:     let (bus, app) = (scope.bus, scope.app);
1787:     let path = entry.node.path_as_str();
1788:     let role = entry
1789:         .probe
1790:         .as_ref()
1791:         .and_then(|p| Role::try_from(p.role).ok());
1792:     let name = match property(bus, app, path, ACC, "Name")
1793:         .await
1794:         .map(String::try_from)
1795:     {
1796:         Ok(Ok(name)) => name.chars().take(PROGRAM_CUT_NAME).collect(),
1797:         _ => String::new(),
1798:     };
1799:     let mut bounds = None;
1800:     if let Some(frames) = &entry.frames {
1801:         let pane = frames.last();
1802:         bounds = if role == Some(Role::RootPane) && pane.is_none_or(|frame| frame.pane != path) {
1803:             entry.prove_pane(scope).await.map(|frame| frame.bounds)
1804:         } else {
1805:             component_extents(bus, app, path, CoordType::Window)
1806:                 .await
1807:                 .ok()
1808:                 .filter(|bounds| {
1809:                     contains(entry.viewport, *bounds)
1810:                         && pane.is_none_or(|frame| contains(frame.bounds, *bounds))
1811:                 })
1812:         };
1813:     }
1814:     CutSubtree {
1815:         reason,
1816:         role: role.map_or("window", |role| role.name()),
1817:         name,
1818:         bounds,
1819:     }
1820: }
1821: 
1822: /// One window read: the borrowed bus, the window and its outer bounds.
1823: struct WalkScope<'a> {
1824:     bus: &'a Connection,
1825:     app: &'a str,
1826:     window: &'a ObjectRefOwned,
1827:     surface: Rect,
1828:     gtk4: bool,
1829:     walk_end: Instant,
1830:     window_children: Option<i32>,
1831: }
1832: 
1833: /// What one bounded walk of a window read, before its cut is named.
1834: struct Walk {
1835:     focused: Vec<String>,
1836:     documents: Vec<FocusedDocument>,
1837:     candidates: Vec<(ObjectRefOwned, StateSet, Rect, u32)>,
1838:     spreadsheet: Option<String>,
1839:     targets: Vec<ClickTarget>,
1840:     click_budget_omitted_count: usize,
1841:     geometry_withheld: bool,
1842:     cut: Vec<(Frontier, &'static str)>,
1843:     seen: HashSet<ObjectRefOwned>,
1844:     /// The walk met a node a recursive Collection query cannot bound.
1845:     unbounded: bool,
1846:     click_bytes: usize,
1847: }
1848: 
1849: impl Walk {
1850:     /// Join the focused path read after this cut walk. Each of its edges was
1851:     /// paged from the parent, and what the cut walk left out stays named.
1852:     fn join_spine(&mut self, spine: Self) -> Result<()> {
1853:         self.geometry_withheld |= spine.geometry_withheld;
1854:         if spine.spreadsheet.is_some() {
1855:             let geometry_withheld = self.geometry_withheld;
1856:             *self = spine;
1857:             self.geometry_withheld = geometry_withheld;
1858:             return Ok(());
1859:         }
1860:         for target in spine.targets {
1861:             if self.targets.iter().any(|t| t.object == target.object) {
1862:                 continue;
1863:             }
1864:             let next_bytes = self.click_bytes
1865:                 + serde_json::to_vec(&target.view())?.len()
1866:                 + usize::from(!self.targets.is_empty());
1867:             if next_bytes <= CLICK_JSON_LIMIT {
1868:                 self.click_bytes = next_bytes;
1869:                 self.targets.push(target);
1870:             } else {
1871:                 self.click_budget_omitted_count += 1;
1872:             }
1873:         }
1874:         for path in spine.focused {
1875:             if !self.focused.contains(&path) {
1876:                 self.focused.push(path);
1877:             }
1878:         }
1879:         for document in spine.documents {
1880:             if !self.documents.contains(&document) {
1881:                 self.documents.push(document);
1882:             }
1883:         }
1884:         for candidate in spine.candidates {
1885:             if !self.candidates.iter().any(|c| c.0 == candidate.0) {
1886:                 self.candidates.push(candidate);
1887:             }
1888:         }
1889:         self.cut.extend(spine.cut);
1890:         let mut cut_nodes = HashSet::new();
1891:         self.cut
1892:             .retain(|(entry, _)| cut_nodes.insert(entry.node.clone()));
1893:         self.seen.extend(spine.seen);
1894:         self.unbounded |= spine.unbounded;
1895:         Ok(())
1896:     }
1897: }
1898: 
1899: /// With `spine_only`, read the focused path alone: each node pages its
1900: /// focused child by index and lists nothing else.
1901: async fn walk_window(scope: &WalkScope<'_>, hint: &FocusHint, spine_only: bool) -> Result<Walk> {
1902:     let &WalkScope {
1903:         bus,
1904:         app,
1905:         window,
1906:         surface,
1907:         gtk4,
1908:         walk_end,
1909:         window_children,
1910:     } = scope;
1911:     let path = window.path_as_str();
1912:     let mut stack = vec![Frontier {
1913:         node: window.clone(),
1914:         parent: None,
1915:         index: None,
1916:         viewport: surface,
1917:         frames: Some(Vec::new()),
1918:         depth: 0,
1919:         probe: None,
1920:         spine: true,
1921:     }];
1922:     let mut deferred: Vec<Frontier> = Vec::new();
1923:     let mut seen = HashSet::new();
1924:     let mut focused = Vec::new();
1925:     let mut documents = Vec::new();
1926:     let mut candidates = Vec::new();
1927:     let mut spreadsheet = None;
1928:     let mut targets = Vec::new();
1929:     let mut click_bytes = 2;
1930:     let mut click_budget_omitted_count = 0;
1931:     let mut geometry_withheld = false;
1932:     let mut cut: Vec<(Frontier, &'static str)> = Vec::new();
1933:     let (mut visited, mut chrome_visited, mut probes, mut chrome_probes) = (0, 0, 0, 0);
1934:     // Chrome goes first until its node or probe share would be passed; after
1935:     // that the content goes first for the rest of the walk.
1936:     let mut chrome_open = true;
1937:     let mut unbounded =
1938:         window_children.is_some_and(|count| !(0..=PROGRAM_HINT_CHILDREN).contains(&count));
1939:     let mut exhausted = None;
1940:     loop {
1941:         if chrome_open && !deferred.is_empty() && !stack.last().is_some_and(|entry| entry.spine) {
1942:             let next = deferred.last().unwrap();
1943:             let cost = if next.live() {
1944:                 listing_cost(next, window_children).1
1945:             } else {
1946:                 0
1947:             };
1948:             chrome_open = chrome_visited < PROGRAM_CHROME_RESERVE
1949:                 && chrome_probes + cost <= PROGRAM_CHROME_PROBES;
1950:         }
1951:         let chrome_turn =
1952:             chrome_open && !deferred.is_empty() && !stack.last().is_some_and(|entry| entry.spine);
1953:         let (entry, chrome) = if chrome_turn {
1954:             (deferred.pop(), true)
1955:         } else if let Some(entry) = stack.pop() {
1956:             (Some(entry), false)
1957:         } else {
1958:             (deferred.pop(), true)
1959:         };
1960:         let Some(mut entry) = entry else {
1961:             break;
1962:         };
1963:         if let Some(probe) = &entry.probe {
1964:             require(!probe.states.contains(State::Defunct), "ax_defunct")?;
1965:         }
1966:         if !entry.live() {
1967:             continue;
1968:         }
1969:         let (children, mut listing) = listing_cost(&entry, window_children);
1970:         if spine_only {
1971:             listing = listing.min(1);
1972:         }
1973:         let over_limit = children.is_some_and(|count| count > PROGRAM_TREE_CHILDREN);
1974:         // The budgets are checked before a node is read, so a node is either
1975:         // read in full or named in the cut, never both.
1976:         if visited >= PROGRAM_TREE_NODES || probes + listing > PROGRAM_TREE_PROBES {
1977:             exhausted = Some(CUT_NODE_BUDGET);
1978:         } else if Instant::now() >= walk_end {
1979:             exhausted = Some(CUT_DEADLINE);
1980:         }
1981:         if let Some(reason) = exhausted {
1982:             cut.push((entry, reason));
1983:             break;
1984:         }
1985:         visited += 1;
1986:         chrome_visited += usize::from(chrome);
1987:         unbounded |= entry.probe.as_ref().is_some_and(unbounded_probe);
1988:         if entry
1989:             .probe
1990:             .as_ref()
1991:             .is_some_and(|probe| probe.role == Role::RootPane as u32)
1992:         {
1993:             if let Some(frame) = entry.prove_pane(scope).await {
1994:                 entry.frames.as_mut().unwrap().push(frame);
1995:             } else {
1996:                 entry.frames = None;
1997:                 geometry_withheld = true;
1998:             }
1999:         }
2000:         let Frontier {
2001:             node,
2002:             parent,
2003:             index,
2004:             mut viewport,
2005:             frames,
2006:             depth,
2007:             probe,
2008:             spine,
2009:         } = entry;
2010:         require(seen.insert(node.clone()), TREE_INCOMPLETE)?;
2011:         let node_path = node.path_as_str();
2012:         let mut chrome_root = false;
2013:         if let Some(Probe {
2014:             states,
2015:             role,
2016:             ref click,
2017:             ..
2018:         }) = probe
2019:         {
2020:             if states.contains(State::Focused) {
2021:                 focused.push(node_path.to_owned());
2022:                 if role == Role::DocumentFrame as u32
2023:                     && !states.contains(State::Editable)
2024:                     && states.contains(State::Sensitive)
2025:                     && let Ok(bounds) =
2026:                         component_extents(bus, app, node_path, CoordType::Window).await
2027:                     && contains(viewport, bounds)
2028:                     && frames.as_ref().is_some_and(|frames| {
2029:                         frames
2030:                             .last()
2031:                             .is_none_or(|frame| contains(frame.bounds, bounds))
2032:                     })
2033:                 {
2034:                     documents.push(FocusedDocument {
2035:                         object: node.clone(),
2036:                         bounds,
2037:                     });
2038:                 }
2039:             }
2040:             if role == Role::DocumentSpreadsheet as u32 && spreadsheet.is_none() {
2041:                 // The in-cell editor is a child of the document. Its virtual
2042:                 // sheet is a sibling and can contain billions of cells.
2043:                 spreadsheet = Some(node_path.to_owned());
2044:                 stack.clear();
2045:                 deferred.clear();
2046:                 focused.clear();
2047:                 documents.clear();
2048:                 candidates.clear();
2049:                 targets.clear();
2050:                 click_bytes = 2;
2051:                 click_budget_omitted_count = 0;
2052:                 cut.clear();
2053:             }
2054:             if spreadsheet.is_some()
2055:                 && matches!(Role::try_from(role), Ok(Role::Table | Role::TreeTable))
2056:             {
2057:                 continue;
2058:             }
2059:             chrome_root = chrome_role(role);
2060:             if [Role::ScrollPane, Role::Viewport]
2061:                 .iter()
2062:                 .any(|r| *r as u32 == role)
2063:             {
2064:                 if children == Some(0) {
2065:                     continue;
2066:                 }
2067:                 if let Ok(clip) = component_extents(bus, app, node_path, CoordType::Window).await
2068:                     && contains(viewport, clip)
2069:                 {
2070:                     viewport = clip;
2071:                 } else {
2072:                     cut.push((
2073:                         Frontier {
2074:                             node,
2075:                             parent,
2076:                             index,
2077:                             viewport,
2078:                             frames,
2079:                             depth,
2080:                             probe,
2081:                             spine,
2082:                         },
2083:                         CUT_VIEWPORT,
2084:                     ));
2085:                     continue;
2086:                 }
2087:             }
2088:             if states.contains(State::Editable)
2089:                 && (spreadsheet.is_none() || states.contains(State::Focused))
2090:                 && [Role::Text, Role::Entry, Role::DocumentText, Role::Paragraph]
2091:                     .iter()
2092:                     .any(|r| *r as u32 == role)
2093:             {
2094:                 candidates.push((node.clone(), states, viewport, role));
2095:             }
2096:             // GTK4 reports the effective enabled state as Sensitive alone.
2097:             if spreadsheet.is_none()
2098:                 && let Some(public_role) = click_role(role)
2099:                 && states.contains(State::Sensitive)
2100:                 && (gtk4 || states.contains(State::Enabled))
2101:                 && let Some((bounds, name)) = click.clone()
2102:                 && contains(viewport, bounds)
2103:             {
2104:                 if let Some(frames) = &frames
2105:                     && frames
2106:                         .last()
2107:                         .is_none_or(|frame| contains(frame.bounds, bounds))
2108:                 {
2109:                     let target = ClickTarget {
2110:                         application: app.into(),
2111:                         window: path.into(),
2112:                         object: node_path.into(),
2113:                         role: public_role,
2114:                         native_role: role,
2115:                         name,
2116:                         bounds,
2117:                         viewport,
2118:                         frames: frames.clone(),
2119:                         focused: states.contains(State::Focused),
2120:                     };
2121:                     let next_bytes = click_bytes
2122:                         + serde_json::to_vec(&target.view())?.len()
2123:                         + usize::from(!targets.is_empty());
2124:                     if next_bytes <= CLICK_JSON_LIMIT {
2125:                         click_bytes = next_bytes;
2126:                         targets.push(target);
2127:                     } else {
2128:                         click_budget_omitted_count += 1;
2129:                     }
2130:                 } else {
2131:                     geometry_withheld = true;
2132:                 }
2133:             }
2134:         }
2135:         if children == Some(0) {
2136:             continue;
2137:         }
2138:         let frontier = Frontier {
2139:             node: node.clone(),
2140:             parent,
2141:             index,
2142:             viewport,
2143:             frames: frames.clone(),
2144:             depth,
2145:             probe,
2146:             spine,
2147:         };
2148:         if depth >= PROGRAM_WALK_DEPTH {
2149:             cut.push((frontier, CUT_DEPTH_LIMIT));
2150:             continue;
2151:         }
2152:         if spine_only {
2153:             probes += 1;
2154:             if let Some(child) = hint.spine.get(node_path)
2155:                 && let Some((index, probe)) = paged_child(bus, app, node_path, child).await
2156:             {
2157:                 unbounded |= unbounded_probe(&probe);
2158:                 stack.push(Frontier {
2159:                     node: child.clone(),
2160:                     parent: (probe.role == Role::RootPane as u32).then(|| node_path.into()),
2161:                     index: Some(index),
2162:                     viewport,
2163:                     frames,
2164:                     depth: depth + 1,
2165:                     probe: Some(probe),
2166:                     spine: true,
2167:                 });
2168:             }
2169:             continue;
2170:         }
2171:         if over_limit {
2172:             // A long list is cut before it is transferred. The focus spine
2173:             // can read the omitted path by index in its own pass.
2174:             probes += 1;
2175:             chrome_probes += usize::from(chrome);
2176:             cut.push((frontier, CUT_CHILD_LIMIT));
2177:             continue;
2178:         }
2179:         let listed: Vec<ObjectRefOwned> =
2180:             call(bus, app, node_path, ACC, "GetChildren", &()).await?;
2181:         require(
2182:             listed
2183:                 .iter()
2184:                 .all(|n| n.name_as_str() == Some(app) && !n.is_null()),
2185:             TREE_INCOMPLETE,
2186:         )?;
2187:         if listed.len() > PROGRAM_TREE_CHILDREN {
2188:             // The list grew after its count was read, or had no readable
2189:             // count. The focus spine still requires a proved child index.
2190:             cut.push((frontier, CUT_CHILD_LIMIT));
2191:             continue;
2192:         }
2193:         if probes + listed.len() > PROGRAM_TREE_PROBES {
2194:             // A list within the child limit that the probe budget cannot
2195:             // read ends the walk like any other exhausted budget.
2196:             exhausted = Some(CUT_NODE_BUDGET);
2197:             cut.push((frontier, CUT_NODE_BUDGET));
2198:             break;
2199:         }
2200:         probes += listed.len();
2201:         chrome_probes += usize::from(chrome) * listed.len();
2202:         let probed = probe_nodes(bus, app, &listed).await?;
2203:         unbounded |= probed.iter().any(unbounded_probe);
2204:         for (node, probe) in listed.into_iter().zip(probed) {
2205:             let entry = Frontier {
2206:                 node,
2207:                 parent: (probe.role == Role::RootPane as u32).then(|| node_path.into()),
2208:                 index: None,
2209:                 viewport,
2210:                 frames: frames.clone(),
2211:                 depth: depth + 1,
2212:                 probe: Some(probe),
2213:                 spine: false,
2214:             };
2215:             if chrome || chrome_root || entry.probe.as_ref().is_some_and(|p| chrome_role(p.role)) {
2216:                 deferred.push(entry);
2217:             } else {
2218:                 stack.push(entry);
2219:             }
2220:         }
2221:     }
2222:     if let Some(reason) = exhausted {
2223:         // Name the unvisited frontier in the order the walk would have taken it.
2224:         let rest = if chrome_open && chrome_visited < PROGRAM_CHROME_RESERVE {
2225:             deferred
2226:                 .drain(..)
2227:                 .rev()
2228:                 .chain(stack.drain(..).rev())
2229:                 .collect::<Vec<_>>()
2230:         } else {
2231:             stack
2232:                 .drain(..)
2233:                 .rev()
2234:                 .chain(deferred.drain(..).rev())
2235:                 .collect()
2236:         };
2237:         cut.extend(
2238:             rest.into_iter()
2239:                 .filter(|entry| entry.live() && !seen.contains(&entry.node))
2240:                 .map(|entry| (entry, reason)),
2241:         );
2242:     }
2243:     Ok(Walk {
2244:         focused,
2245:         documents,
2246:         candidates,
2247:         spreadsheet,
2248:         targets,
2249:         click_budget_omitted_count,
2250:         geometry_withheld,
2251:         cut,
2252:         seen,
2253:         unbounded,
2254:         click_bytes,
2255:     })
2256: }
2257: 
2258: /// Walk one window best first within count budgets, with `walk_end` as the
2259: /// outer safety bound. The order depends only on the tree: the focused path
2260: /// first, then menu, tool and status bars up to their reserved node and probe
2261: /// shares, then the content, then any chrome left. Two reads of an unchanged
2262: /// window that stop on a count stop at the same node.
2263: ///
2264: /// AXP1 r2: the focus query is asked only after a walk without it was cut,
2265: /// found no spreadsheet and met no virtual container. LibreOffice answers it
2266: /// by traversing the whole window in its main loop, and a Calc sheet holds
2267: /// 2^31 - 1 cells, so the query is never sent where that can happen. When the
2268: /// first walk missed the focused path, that path alone is read and joined.
2269: async fn program_tree(
2270:     bus: &Connection,
2271:     app: &str,
2272:     window: &ObjectRefOwned,
2273:     surface: Rect,
2274:     editable_window: std::result::Result<Rect, &str>,
2275:     gtk4: bool,
2276:     walk_end: Instant,
2277: ) -> Result<ProgramWindow> {
2278:     let path = window.path_as_str();
2279:     let window_children = child_count(bus, app, path).await.ok();
2280:     let scope = WalkScope {
2281:         bus,
2282:         app,
2283:         window,
2284:         surface,
2285:         gtk4,
2286:         walk_end,
2287:         window_children,
2288:     };
2289:     let mut walk = walk_window(&scope, &FocusHint::default(), false).await?;
2290:     let mut focus_first = false;
2291:     if !walk.cut.is_empty()
2292:         && walk.spreadsheet.is_none()
2293:         && !walk.unbounded
2294:         && Instant::now() < walk_end
2295:         && !walk.cut.iter().any(|(_, reason)| *reason == CUT_DEADLINE)
2296:     {
2297:         let hint = focus_hint(bus, app, path, walk_end).await;
2298:         focus_first = hint.answered;
2299:         if Instant::now() < walk_end && hint.spine.values().any(|child| !walk.seen.contains(child))
2300:         {
2301:             let spine = walk_window(&scope, &hint, true).await?;
2302:             walk.join_spine(spine)?;
2303:         }
2304:     }
2305:     let Walk {
2306:         mut focused,
2307:         mut documents,
2308:         candidates,
2309:         spreadsheet,
2310:         targets,
2311:         click_budget_omitted_count,
2312:         geometry_withheld,
2313:         cut,
2314:         ..
2315:     } = walk;
2316:     let mut subtrees = Vec::new();
2317:     for entry in cut.iter().take(PROGRAM_CUT_VIEWS) {
2318:         subtrees.push(cut_view(&scope, entry).await);
2319:     }
2320:     let mut cut = TreeCut {
2321:         count: cut.len(),
2322:         reasons: cut.iter().map(|(_, reason)| *reason).collect(),
2323:         subtrees,
2324:         focus_first,
2325:         document: None,
2326:     };
2327:     // The focused editable owns typed input. Without one, a single editable stands.
2328:     let focused_edits: Vec<_> = candidates
2329:         .iter()
2330:         .filter(|(_, states, ..)| states.contains(State::Focused))
2331:         .collect();
2332:     // A cut walk can hide the focused editable or a second one, so only a
2333:     // focused editable stands there.
2334:     let chosen = match (focused_edits.as_slice(), candidates.as_slice()) {
2335:         ([one], _) => Ok(Some(*one)),
2336:         ([], _) if !cut.is_empty() => Ok(None),
2337:         ([], [one]) => Ok(Some(one)),
2338:         ([], []) => Ok(None),
2339:         _ => Err("ax_ambiguous_editable"),
2340:     };
2341:     if focused_edits.is_empty() && documents.len() == 1 {
2342:         cut.document = documents.pop();
2343:     }
2344:     let editable = match (editable_window, chosen) {
2345:         (Err(reason), _) | (_, Err(reason)) => Err(reason.into()),
2346:         (_, Ok(None)) if !cut.is_empty() => Err(EDITABLE_OUTSIDE_WALK.into()),
2347:         (_, Ok(None)) => Err(EDITABLE_MISSING.into()),
2348:         (Ok(drawable), Ok(Some((node, states, viewport, role)))) => read_editable(
2349:             bus,
2350:             app,
2351:             path,
2352:             node.path_as_str(),
2353:             (*states, *role, gtk4),
2354:             (drawable, *viewport),
2355:         )
2356:         .await
2357:         .map_err(|error| error.code),
2358:     };
2359:     focused.sort_unstable();
2360:     Ok(ProgramWindow {
2361:         path: path.into(),
2362:         focused: Some(focused),
2363:         spreadsheet,
2364:         snapshot: ProgramSnapshot {
2365:             editable,
2366:             targets,
2367:             click_budget_omitted_count,
2368:             geometry_withheld,
2369:             click_inventory_stable: true,
2370:             cut,
2371:             walk_failure: None,
2372:         },
2373:     })
2374: }
2375: 
2376: async fn read_editable(
2377:     bus: &Connection,
2378:     app: &str,
2379:     window: &str,
2380:     object: &str,
2381:     (states, role, gtk4): (StateSet, u32, bool),
2382:     (drawable, viewport): (Rect, Rect),
2383: ) -> Result<Editable> {
2384:     let interfaces: Vec<String> = call(bus, app, object, ACC, "GetInterfaces", &()).await?;
2385:     // GTK4 reports the effective enabled state as Sensitive alone, and office
2386:     // document paragraphs (LibreOffice) report Enabled without Sensitive. The
2387:     // Text interface still carries the readback that proves an insertion.
2388:     require(
2389:         (states.contains(State::Enabled) || gtk4)
2390:             && editable_sensitive(states, role)
2391:             && states.contains(State::Focusable)
2392:             && interfaces.iter().any(|i| i == TEXT),
2393:         EDITABLE_UNAVAILABLE,
2394:     )?;
2395:     let bounds = extents(bus, app, object).await?;
2396:     require(
2397:         contains(drawable, bounds) && contains(viewport, relative(bounds, drawable)),
2398:         "ax_editable_geometry",
2399:     )?;
2400:     let number = |name| async move {
2401:         i32::try_from(property(bus, app, object, TEXT, name).await?).map_err(Fault::runtime)
2402:     };
2403:     let count = number("CharacterCount").await?;
2404:     let caret = number("CaretOffset").await?;
2405:     require(
2406:         (0..=LIMIT).contains(&count) && (0..=count).contains(&caret),
2407:         "ax_text_extent",
2408:     )?;
2409:     // The last inserted character can stay in view when the rest of the buffer scrolls.
2410:     let visible_endpoint = if caret > 0 {
2411:         let extent: Result<Rect> = call(
2412:             bus,
2413:             app,
2414:             object,
2415:             TEXT,
2416:             "GetCharacterExtents",
2417:             &(caret - 1, CoordType::Screen as u32),
2418:         )
2419:         .await;
2420:         extent.is_ok_and(|extent| endpoint_in_view(bounds, extent))
2421:     } else {
2422:         false
2423:     };
2424:     let text_visible = if count == 0 || visible_endpoint {
2425:         true
2426:     } else {
2427:         let extent: Rect = call(
2428:             bus,
2429:             app,
2430:             object,
2431:             TEXT,
2432:             "GetRangeExtents",
2433:             &(0, count, CoordType::Screen as u32),
2434:         )
2435:         .await
2436:         .map_err(|_| Fault::refuse("ax_text_extents_unavailable"))?;
2437:         contains(bounds, extent)
2438:     };
2439:     let text: String = call(bus, app, object, TEXT, "GetText", &(0, count)).await?;
2440:     check_text_extent(&text, count)?;
2441:     let selections: i32 = call(bus, app, object, TEXT, "GetNSelections", &()).await?;
2442:     let selection = match selections {
2443:         0 => None,
2444:         1 => {
2445:             let (start, end): (i32, i32) =
2446:                 call(bus, app, object, TEXT, "GetSelection", &0i32).await?;
2447:             require(
2448:                 0 <= start && start < end && end <= count,
2449:                 "ax_selection_extent",
2450:             )?;
2451:             Some((start, end))
2452:         }
2453:         _ => return Err(Fault::refuse("ax_selection_extent")),
2454:     };
2455:     Ok(Editable {
2456:         application: app.into(),
2457:         window: window.into(),
2458:         object: object.into(),
2459:         bounds: relative(bounds, drawable),
2460:         viewport,
2461:         focused: states.contains(State::Focused),
2462:         text,
2463:         caret,
2464:         needs_insert_scope: !text_visible,
2465:         selection,
2466:     })
2467: }
2468: 
2469: #[cfg(test)]
2470: mod editable_tests {
2471:     use super::*;
2472: 
2473:     #[test]
2474:     fn control_event_accepts_system_text_only_from_the_issued_value() {
2475:         let (app, control, value) = (":1.2", "/button", "/value");
2476:         let event = |sender, path, kind: &str| {
2477:             let mut body = EventBodyOwned::default();
2478:             body.kind = kind.into();
2479:             Message::signal(path, OBJECT_EVENT, "TextChanged")
2480:                 .unwrap()
2481:                 .sender(sender)
2482:                 .unwrap()
2483:                 .build(&body)
2484:                 .unwrap()
2485:         };
2486:         for kind in ["insert", "delete", "insert:system", "delete:system"] {
2487:             assert!(control_event(
2488:                 &event(app, value, kind),
2489:                 app,
2490:                 control,
2491:                 Some(value)
2492:             ));
2493:         }
2494:         for (sender, path, kind) in [
2495:             (":1.3", value, "insert:system"),
2496:             (app, control, "delete:system"),
2497:             (app, value, "insert:foreign"),
2498:         ] {
2499:             assert!(!control_event(
2500:                 &event(sender, path, kind),
2501:                 app,
2502:                 control,
2503:                 Some(value)
2504:             ));
2505:         }
2506:         assert!(!control_event(
2507:             &event(app, value, "insert:system"),
2508:             app,
2509:             control,
2510:             None
2511:         ));
2512:     }
2513: 
2514:     #[test]
2515:     fn program_editable_text_bounds_serialized_utf8_and_escapes() {
2516:         for text in [String::new(), "Quartz 742".into(), "\"".repeat(2047)] {
2517:             check_text_extent(&text, text.chars().count() as i32).unwrap();
2518:         }
2519:         for text in ["é".repeat(2048), "\"".repeat(2048), "\u{1}".repeat(683)] {
2520:             assert!(text.chars().count() <= LIMIT as usize);
2521:             assert_eq!(
2522:                 check_text_extent(&text, text.chars().count() as i32)
2523:                     .unwrap_err()
2524:                     .code,
2525:                 "ax_text_extent"
2526:             );
2527:         }
2528:         assert_eq!(check_text_extent("", 1).unwrap_err().code, "ax_text_extent");
2529:     }
2530: 
2531:     #[test]
2532:     fn program_edit_settles_when_horizontal_scroll_resizes_editable() {
2533:         let mut before = Editable {
2534:             application: ":1.2".into(),
2535:             window: "/window".into(),
2536:             object: "/edit".into(),
2537:             bounds: (5, 51, 900, 674),
2538:             viewport: (0, 51, 910, 674),
2539:             focused: true,
2540:             text: String::new(),
2541:             caret: 0,
2542:             needs_insert_scope: false,
2543:             selection: None,
2544:         };
2545:         let text = "abcdefghijkl";
2546:         for insert in 1..=50 {
2547:             let mut after = before.clone();
2548:             after.text.push_str(text);
2549:             after.caret += 12;
2550:             if insert == 8 {
2551:                 after.bounds.3 = 661;
2552:                 after.viewport.3 = 661;
2553:                 let full_text_extent = (-56, 51, 960, 22);
2554:                 assert!(!contains(after.bounds, full_text_extent));
2555:                 assert!(
2556:                     endpoint_in_view(after.bounds, (894, 51, 10, 22)),
2557:                     "the resized viewport still shows the endpoint"
2558:                 );
2559:             } else if insert == 9 {
2560:                 after.needs_insert_scope = true;
2561:             }
2562:             assert!(
2563:                 before.proves_insert(&after, text),
2564:                 "insert {insert}: viewport_changed={}, clipped={}",
2565:                 before.viewport != after.viewport,
2566:                 after.needs_insert_scope
2567:             );
2568:             before = after;
2569:         }
2570:     }
2571: 
2572:     #[test]
```
