# src/x11.rs, lines 1716 to 2530, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/x11.rs

```text
1716:     fn drain(&mut self, window: &StepWindow<'_>) -> Result<bool> {
1717:         let mut more_paint = false;
1718:         loop {
1719:             window.check()?;
1720:             require(self.pending.len() < MAX_PENDING_X_EVENTS, "event_overflow")?;
1721:             let Some((event, _)) = self.damage.x.poll_for_event_with_sequence()? else {
1722:                 break;
1723:             };
1724:             if self.damage.own_damage(&event).is_some() {
1725:                 // Any own Damage after the capture is more paint, on or off
1726:                 // the point. A recapture alone would miss paint that reverted.
1727:                 more_paint = true;
1728:             } else {
1729:                 self.pending.push(event);
1730:             }
1731:         }
1732:         let interference = self.pending.iter().any(|event| match event {
1733:             Event::Unknown(bytes) => bytes
1734:                 .first()
1735:                 .is_some_and(|ty| ty & 0x7f == self.damage.event_type),
1736:             Event::CirculateNotify(_)
1737:             | Event::ConfigureNotify(_)
1738:             | Event::CreateNotify(_)
1739:             | Event::DestroyNotify(_)
1740:             | Event::GravityNotify(_)
1741:             | Event::MapNotify(_)
1742:             | Event::ReparentNotify(_)
1743:             | Event::UnmapNotify(_)
1744:             | Event::FocusIn(_)
1745:             | Event::FocusOut(_) => true,
1746:             _ => false,
1747:         });
1748:         Ok(more_paint || interference)
1749:     }
1750: }
1751: 
1752: impl<'a> HoverQualifier for HoverQualification<'a> {
1753:     // The caller's terminal witness must owe its authority to the eligible
1754:     // profile for this receiver and motion. X11 silence and PING cannot supply it.
1755:     type Target = dyn Fn(Stamp, &StepWindow<'_>) -> Result<bool> + 'a;
1756: 
1757:     fn qualify_hover(
1758:         &mut self,
1759:         terminal: &Self::Target,
1760:         motion: Stamp,
1761:         window: &StepWindow<'_>,
1762:     ) -> Result<bool> {
1763:         window.check()?;
1764:         let (stamp, moved) = self
1765:             .motion
1766:             .take()
1767:             .ok_or_else(|| Fault::refuse("stale_probe"))?;
1768:         require(stamp == motion, "stale_probe")?;
1769:         let cutoff = moved + HOVER_DWELL;
1770:         let _deadline = XDeadline::cap(window.deadline());
1771:         #[cfg(test)]
1772:         if let Some(calibration) = self.canvas.take() {
1773:             return Ok(matches!(calibration, canvas::Calibration::Armed)
1774:                 && canvas::approach(self, window)?
1775:                 && terminal(motion, window)?
1776:                 && Instant::now() < cutoff);
1777:         }
1778:         let until = cutoff.min(window.deadline());
1779:         if !self
1780:             .damage
1781:             .wait_checked(until, self.pending, Some(window))?
1782:         {
1783:             window.check()?;
1784:             return Ok(false);
1785:         }
1786: 
1787:         let x = self.damage.x;
1788:         #[cfg(test)]
1789:         let woke = Instant::now();
1790:         let fresh = HoverBaseline::capture(x, self.witness)?;
1791:         #[cfg(test)]
1792:         {
1793:             self.sample = Some(woke.elapsed());
1794:         }
1795:         window.check()?;
1796:         if !self.baseline.same_rgb(&fresh) || !terminal(motion, window)? {
1797:             window.check()?;
1798:             return Ok(false);
1799:         }
1800: 
1801:         // The capture is one sample. A probe can buffer a later paint on the
1802:         // hit drawable, and the validation replies can buffer a restacking of
1803:         // the receiver. Revalidate after each drain: the second pass covers the
1804:         // events buffered by the first pass's replies. The terminal is not
1805:         // repeated, and only both clean passes release the hover early.
1806:         for _ in 0..2 {
1807:             window.check()?;
1808:             self.validate_hit()?;
1809:             if self.drain(window)? {
1810:                 window.check()?;
1811:                 return Ok(false);
1812:             }
1813:             #[cfg(test)]
1814:             tests::hover_after_drain(x)?;
1815:         }
1816:         window.check()?;
1817:         Ok(Instant::now() < cutoff)
1818:     }
1819: }
1820: 
1821: /// Evidence for the isolated Lab canvas. A subscription belongs to a single
1822: /// binding and spans calibration, the actual hover, the button and J. It never
1823: /// survives a gap in coverage or transfers to another publication.
1824: #[cfg(test)]
1825: pub(crate) mod canvas {
1826:     use super::*;
1827:     use crate::action::mono_ns;
1828: 
1829:     thread_local! {
1830:         pub(crate) static DROP_DAMAGE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
1831:         pub(crate) static DROP_WAIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
1832:     }
1833: 
1834:     type Point = (i16, i16);
1835:     pub(crate) const PAIRS: usize = 4;
1836:     pub(crate) const OBSERVE: Duration = HOVER_DWELL;
1837: 
1838:     pub(super) enum Calibration {
1839:         Armed,
1840:         Revoked,
1841:     }
1842: 
1843:     pub(crate) fn root_mask() -> EventMask {
1844:         EventMask::SUBSTRUCTURE_NOTIFY | EventMask::POINTER_MOTION
1845:     }
1846: 
1847:     pub(crate) fn mask() -> EventMask {
1848:         EventMask::ENTER_WINDOW
1849:             | EventMask::LEAVE_WINDOW
1850:             | EventMask::POINTER_MOTION
1851:             | EventMask::SUBSTRUCTURE_NOTIFY
1852:             | EventMask::STRUCTURE_NOTIFY
1853:             | EventMask::FOCUS_CHANGE
1854:             | EventMask::VISIBILITY_CHANGE
1855:     }
1856: 
1857:     #[derive(Debug, Serialize)]
1858:     pub(crate) struct Leg {
1859:         pub enter: bool,
1860:         pub point: Point,
1861:         pub wire: SequenceNumber,
1862:         pub motion_ns: u64,
1863:         pub start_ns: Option<u64>,
1864:         pub end_ns: Option<u64>,
1865:     }
1866: 
1867:     #[derive(Default, Debug, Serialize)]
1868:     pub(crate) struct Audit {
1869:         // The DAMAGE id is scoped to this reader and run, never a global id.
1870:         pub generation: u32,
1871:         pub drawable: u32,
1872:         pub geometry_epoch: u64,
1873:         pub control_epoch: u64,
1874:         pub frame_sequence: u64,
1875:         pub legs: Vec<Leg>,
1876:         pub armed_ns: Option<u64>,
1877:         pub motion_ns: Option<u64>,
1878:         pub qualified_ns: Option<u64>,
1879:         pub button_ns: Option<u64>,
1880:         pub early: bool,
1881:         pub revoked: Option<&'static str>,
1882:         pub revoked_ns: Option<u64>,
1883:         pub taint: Option<&'static str>,
1884:         pub taint_ns: Option<u64>,
1885:         pub events: usize,
1886:         pub samples: usize,
1887:     }
1888: 
1889:     // One expected server crossing, then one checked motion. A pointer
1890:     // snapshot at the endpoint cannot distinguish leaving and coming back.
1891:     struct Edge {
1892:         wire: u16,
1893:         point: Point,
1894:         enter: bool,
1895:         crossed: bool,
1896:         landed: bool,
1897:     }
1898: 
1899:     impl Edge {
1900:         fn new(wire: SequenceNumber, point: Point, enter: bool) -> Self {
1901:             Self {
1902:                 wire: wire as u16,
1903:                 point,
1904:                 enter,
1905:                 crossed: false,
1906:                 landed: false,
1907:             }
1908:         }
1909: 
1910:         fn accept(&mut self, e: &Event, xid: u32, root: u32) -> bool {
1911:             match e {
1912:                 Event::EnterNotify(c) | Event::LeaveNotify(c)
1913:                     if !self.crossed
1914:                         && matches!(e, Event::EnterNotify(_)) == self.enter
1915:                         && c.event == xid
1916:                         && c.root == root
1917:                         && c.mode == NotifyMode::NORMAL
1918:                         && c.sequence == self.wire
1919:                         && (c.root_x, c.root_y) == self.point =>
1920:                 {
1921:                     self.crossed = true;
1922:                     true
1923:                 }
1924:                 Event::MotionNotify(m)
1925:                     if self.crossed
1926:                         && !self.landed
1927:                         && m.sequence == self.wire
1928:                         && (m.root_x, m.root_y) == self.point
1929:                         && m.event == if self.enter { xid } else { root }
1930:                         && m.root == root
1931:                         && m.same_screen
1932:                         && m.child == 0
1933:                         && u16::from(m.state) == 0 =>
1934:                 {
1935:                     self.landed = true;
1936:                     true
1937:                 }
1938:                 _ => false,
1939:             }
1940:         }
1941:     }
1942: 
1943:     pub(crate) struct Canvas {
1944:         pub audit: Audit,
1945:         reader: std::sync::Weak<X>,
1946:         witness: Witness,
1947:         root: u32,
1948:         geometry: u64,
1949:         map: Vec<u8>,
1950:         baseline: HoverBaseline,
1951:         damage: u8,
1952:         auxiliary: Option<u32>,
1953:         opcode: u8,
1954:         initialized: bool,
1955:         stamp: Stamp,
1956:         edge: Option<Edge>,
1957:         region: (u16, u16, u16, u16),
1958:         click: Point,
1959:         pub moved: bool,
1960:         // F is the first changed capture after the button and its queue is joined.
1961:         pub anchored: bool,
1962:     }
1963: 
1964:     impl Canvas {
1965:         pub(crate) fn new(
1966:             reader: &std::sync::Arc<X>,
1967:             watch: &HoverDamage<'_>,
1968:             w: &Witness,
1969:             geometry: u64,
1970:             stamp: Stamp,
1971:             region: (u16, u16, u16, u16),
1972:             click: Point,
1973:         ) -> Result<Self> {
1974:             let x = watch.x;
1975:             require(watch.drawable == w.xid, "stale_hover_receiver")?;
1976:             let mut canvas = Self {
1977:                 audit: Audit {
1978:                     generation: watch.id,
1979:                     drawable: w.xid,
1980:                     geometry_epoch: geometry,
1981:                     control_epoch: stamp.generation,
1982:                     frame_sequence: stamp.sequence,
1983:                     ..Audit::default()
1984:                 },
1985:                 reader: std::sync::Arc::downgrade(reader),
1986:                 witness: w.clone(),
1987:                 root: root(x),
1988:                 geometry,
1989:                 map: x.get_pointer_mapping()?.reply()?.map,
1990:                 baseline: HoverBaseline::capture(x, w)?,
1991:                 damage: watch.event_type,
1992:                 auxiliary: None,
1993:                 opcode: watch.opcode,
1994:                 stamp,
1995:                 initialized: false,
1996:                 edge: None,
1997:                 region,
1998:                 click,
1999:                 moved: false,
2000:                 anchored: false,
2001:             };
2002:             canvas.identity(x, w, geometry)?;
2003:             Ok(canvas)
2004:         }
2005: 
2006:         pub(crate) fn identity(&mut self, x: &X, w: &Witness, geometry: u64) -> Result<()> {
2007:             require(
2008:                 std::ptr::eq(self.reader.as_ptr(), x),
2009:                 "display_peer_mismatch",
2010:             )?;
2011:             require(
2012:                 self.witness == *w && self.geometry == geometry,
2013:                 "stale_geometry",
2014:             )?;
2015:             live_identity(x, w)?;
2016:             require(
2017:                 root(x) == self.root
2018:                     && w.parent == self.root
2019:                     && focus(x, w.xid)? == w.xid
2020:                     && x.query_tree(self.root)?.reply()?.children == [w.xid]
2021:                     && x.query_tree(w.xid)?.reply()?.children.is_empty(),
2022:                 "stale_hover_receiver",
2023:             )?;
2024:             require(
2025:                 self.map.first() == Some(&1) && x.get_pointer_mapping()?.reply()?.map == self.map,
2026:                 "unsupported_button",
2027:             )?;
2028:             if DROP_DAMAGE.take() {
2029:                 ext_void(x, &ext_words::<8>(self.opcode, 2, &[self.audit.generation]))?.check()?;
2030:             }
2031:             // A checked DamageSubtract on our RawRectangles object proves
2032:             // the subscription is still live. It cannot certify inertness.
2033:             match ext_void(
2034:                 x,
2035:                 &ext_words::<16>(self.opcode, 3, &[self.audit.generation]),
2036:             )?
2037:             .check()
2038:             {
2039:                 Ok(()) => (),
2040:                 Err(ReplyError::X11Error(_)) => return Err(self.lost_coverage("lost_damage")),
2041:                 Err(error) => return Err(error.into()),
2042:             }
2043:             if x.get_window_attributes(w.xid)?.reply()?.your_event_mask & mask() != mask()
2044:                 || x.get_window_attributes(self.root)?.reply()?.your_event_mask & root_mask()
2045:                     != root_mask()
2046:             {
2047:                 return Err(self.lost_coverage("lost_mask"));
2048:             }
2049:             Ok(())
2050:         }
2051: 
2052:         fn lost_coverage(&mut self, reason: &'static str) -> Fault {
2053:             if self.audit.armed_ns.is_some() {
2054:                 self.invalidate(reason);
2055:             } else {
2056:                 self.revoke(reason);
2057:             }
2058:             Fault::refuse("canvas_coverage")
2059:         }
2060: 
2061:         pub(crate) fn revoke(&mut self, why: &'static str) {
2062:             self.audit.revoked.get_or_insert(why);
2063:             self.audit.revoked_ns.get_or_insert_with(mono_ns);
2064:         }
2065: 
2066:         pub(crate) fn invalidate(&mut self, why: &'static str) {
2067:             self.revoke(why);
2068:             self.audit.taint.get_or_insert(why);
2069:             self.audit.taint_ns.get_or_insert_with(mono_ns);
2070:         }
2071: 
2072:         pub(crate) fn sample(&mut self, x: &X) -> Result<()> {
2073:             if !self.baseline.matches(x, &self.witness)? {
2074:                 self.revoke("pixels");
2075:             }
2076:             self.audit.samples += 1;
2077:             Ok(())
2078:         }
2079: 
2080:         pub(crate) fn note(&mut self, e: &Event) {
2081:             self.audit.events += 1;
2082:             if e.raw_response_type() & 0x80 != 0 {
2083:                 self.invalidate("synthetic");
2084:                 return;
2085:             }
2086:             match e {
2087:                 Event::Unknown(raw) if raw.first() == Some(&self.damage) => {
2088:                     if raw.len() != 32
2089:                         || raw[1] & 0x7f != 0
2090:                         || wire_u32(raw, 4) != self.witness.xid
2091:                         || wire_u32(raw, 8) == 0
2092:                         || (wire_u16(raw, 28), wire_u16(raw, 30))
2093:                             != (self.witness.width, self.witness.height)
2094:                     {
2095:                         self.invalidate("damage_extent");
2096:                         return;
2097:                     }
2098:                     let (x, y, w, h) = (
2099:                         wire_u16(raw, 16),
2100:                         wire_u16(raw, 18),
2101:                         wire_u16(raw, 20),
2102:                         wire_u16(raw, 22),
2103:                     );
2104:                     if w == 0
2105:                         || h == 0
2106:                         || x.checked_add(w)
2107:                             .is_none_or(|right| right > self.witness.width)
2108:                         || y.checked_add(h)
2109:                             .is_none_or(|bottom| bottom > self.witness.height)
2110:                     {
2111:                         self.invalidate("damage_extent");
2112:                         return;
2113:                     }
2114:                     // Only the staged probe or its checked-in replacement may
2115:                     // share the reader with the uninterrupted canvas watcher.
2116:                     if wire_u32(raw, 8) != self.audit.generation {
2117:                         if self.auxiliary != Some(wire_u32(raw, 8)) {
2118:                             self.invalidate("foreign_damage");
2119:                         }
2120:                         return;
2121:                     }
2122:                     if !self.initialized
2123:                         && !self.moved
2124:                         && (x, y, w, h) == (0, 0, self.witness.width, self.witness.height)
2125:                     {
2126:                         self.initialized = true;
2127:                         return;
2128:                     }
2129:                     // Before the button every paint ends the calibration. After
2130:                     // an accelerated press the first paint inside R_j is the
2131:                     // click's own effect establishing F. Later paint, and any
2132:                     // paint reaching past R_j, cannot belong to that proof.
2133:                     if self.audit.button_ns.is_none() {
2134:                         self.revoke("damage");
2135:                     } else if self.audit.early {
2136:                         let (rx, ry, rw, rh) = self.region;
2137:                         if self.anchored
2138:                             || x < rx
2139:                             || y < ry
2140:                             || x + w > rx.saturating_add(rw)
2141:                             || y + h > ry.saturating_add(rh)
2142:                         {
2143:                             self.invalidate("late_or_neighbour_paint");
2144:                         }
2145:                     }
2146:                 }
2147:                 Event::MotionNotify(_) | Event::EnterNotify(_) | Event::LeaveNotify(_) => {
2148:                     if !self
2149:                         .edge
2150:                         .as_mut()
2151:                         .is_some_and(|edge| edge.accept(e, self.witness.xid, self.root))
2152:                     {
2153:                         self.invalidate("crossing");
2154:                     }
2155:                 }
2156:                 Event::MappingNotify(_) => self.invalidate("mapping"),
2157:                 Event::Error(_)
2158:                 | Event::Unknown(_)
2159:                 | Event::VisibilityNotify(_)
2160:                 | Event::CirculateNotify(_)
2161:                 | Event::ConfigureNotify(_)
2162:                 | Event::CreateNotify(_)
2163:                 | Event::DestroyNotify(_)
2164:                 | Event::GravityNotify(_)
2165:                 | Event::MapNotify(_)
2166:                 | Event::ReparentNotify(_)
2167:                 | Event::UnmapNotify(_)
2168:                 | Event::FocusIn(_)
2169:                 | Event::FocusOut(_)
2170:                 | Event::PropertyNotify(_) => self.invalidate("interference"),
2171:                 _ => {}
2172:             }
2173:         }
2174: 
2175:         pub(crate) fn available(&self) -> bool {
2176:             self.initialized && self.audit.revoked.is_none()
2177:         }
2178: 
2179:         // All coordinates are derived from the live, isolated surface. Exit
2180:         // only onto bare root pixels. Never probe a sibling or a descendant.
2181:         pub(crate) fn points(&self, x: &X) -> Result<Option<[(Point, Point); PAIRS]>> {
2182:             let w = &self.witness;
2183:             let p = x.query_pointer(self.root)?.reply()?;
2184:             if !self.available() || !p.same_screen || p.child != 0 || w.width < 4 || w.height < 4 {
2185:                 return Ok(None);
2186:             }
2187:             let screen = &x.setup().roots[0];
2188:             let mut out = [((0, 0), (0, 0)); PAIRS];
2189:             let (left, top) = (w.width / 4, w.height / 4);
2190:             let (right, bottom) = (w.width - 1 - left, w.height - 1 - top);
2191:             let click = (
2192:                 i32::from(self.click.0) - i32::from(w.x),
2193:                 i32::from(self.click.1) - i32::from(w.y),
2194:             );
2195:             let mut quadrants = [(left, top), (right, top), (left, bottom), (right, bottom)]
2196:                 .into_iter()
2197:                 .filter(|&(px, py)| (i32::from(px), i32::from(py)) != click);
2198:             for (i, pair) in out.iter_mut().enumerate() {
2199:                 let landing = if i == 0 {
2200:                     self.click
2201:                 } else {
2202:                     let Some((px, py)) = quadrants.next() else {
2203:                         return Ok(None);
2204:                     };
2205:                     let hit = program_hit(x, w, px, py, |pid| pid == w.pid)?;
2206:                     require(hit.windows == [w.xid], "stale_hover_receiver")?;
2207:                     hit.point
2208:                 };
2209:                 let away = (
2210:                     if i & 1 == 0 {
2211:                         0
2212:                     } else {
2213:                         i16::try_from(screen.width_in_pixels - 1).map_err(Fault::runtime)?
2214:                     },
2215:                     if i & 2 == 0 {
2216:                         0
2217:                     } else {
2218:                         i16::try_from(screen.height_in_pixels - 1).map_err(Fault::runtime)?
2219:                     },
2220:                 );
2221:                 if x.translate_coordinates(self.root, self.root, away.0, away.1)?
2222:                     .reply()?
2223:                     .child
2224:                     != 0
2225:                 {
2226:                     return Ok(None);
2227:                 }
2228:                 *pair = (landing, away);
2229:             }
2230:             Ok(Some(out))
2231:         }
2232: 
2233:         pub(crate) fn probe(
2234:             &mut self,
2235:             watch: &mut HoverDamage<'_>,
2236:             point: Point,
2237:             enter: bool,
2238:             window: &StepWindow<'_>,
2239:         ) -> Result<()> {
2240:             let _deadline = XDeadline::cap(window.deadline());
2241:             require(
2242:                 self.available()
2243:                     && self.edge.is_none()
2244:                     && self.audit.armed_ns.is_none()
2245:                     && self.audit.legs.len() < PAIRS * 2
2246:                     && std::ptr::eq(self.reader.as_ptr(), watch.x)
2247:                     && watch.id == self.audit.generation,
2248:                 "canvas_coverage",
2249:             )?;
2250:             window.check()?;
2251:             let motion_ns = mono_ns();
2252:             self.moved = true;
2253:             watch.move_pointer(point)?;
2254:             self.edge = Some(Edge::new(watch.motion, point, enter));
2255:             self.audit.legs.push(Leg {
2256:                 enter,
2257:                 point,
2258:                 wire: watch.motion,
2259:                 motion_ns,
2260:                 start_ns: None,
2261:                 end_ns: None,
2262:             });
2263:             Ok(())
2264:         }
2265: 
2266:         pub(crate) fn landed(&self, x: &X) -> Result<()> {
2267:             let p = x.query_pointer(self.root)?.reply()?;
2268:             require(
2269:                 self.edge.as_ref().is_some_and(|edge| {
2270:                     edge.landed
2271:                         && edge.point == (p.root_x, p.root_y)
2272:                         && p.same_screen
2273:                         && u16::from(p.mask) == 0
2274:                         && p.child == if edge.enter { self.witness.xid } else { 0 }
2275:                 }),
2276:                 "canvas_crossing",
2277:             )
2278:         }
2279: 
2280:         pub(crate) fn start_leg(&mut self, x: &X) -> Result<()> {
2281:             self.landed(x)?;
2282:             self.sample(x)?;
2283:             let leg = self
2284:                 .audit
2285:                 .legs
2286:                 .last_mut()
2287:                 .ok_or_else(|| Fault::refuse("stale_probe"))?;
2288:             require(leg.start_ns.is_none(), "stale_probe")?;
2289:             leg.start_ns = Some(mono_ns());
2290:             Ok(())
2291:         }
2292: 
2293:         pub(crate) fn end_leg(&mut self, x: &X) -> Result<()> {
2294:             self.landed(x)?;
2295:             self.edge = None;
2296:             let leg = self
2297:                 .audit
2298:                 .legs
2299:                 .last_mut()
2300:                 .ok_or_else(|| Fault::refuse("stale_probe"))?;
2301:             require(leg.start_ns.is_some(), "stale_probe")?;
2302:             leg.end_ns = Some(mono_ns());
2303:             Ok(())
2304:         }
2305: 
2306:         pub(crate) fn seal(&mut self) -> bool {
2307:             let legs = &self.audit.legs;
2308:             if !self.available()
2309:                 || self.edge.is_some()
2310:                 || self.audit.armed_ns.is_some()
2311:                 || legs.len() != PAIRS * 2
2312:                 || !legs.iter().any(|leg| leg.enter && leg.point == self.click)
2313:                 || legs.iter().enumerate().any(|(i, l)| {
2314:                     let (Some(start), Some(end)) = (l.start_ns, l.end_ns) else {
2315:                         return true;
2316:                     };
2317:                     l.enter != (i % 2 == 0)
2318:                         || start < l.motion_ns
2319:                         || end.saturating_sub(start) < OBSERVE.as_nanos() as u64
2320:                         || legs[..i].iter().any(|prior| {
2321:                             prior.point == l.point
2322:                                 || prior.wire >= l.wire
2323:                                 || prior.end_ns.is_none_or(|t| t > l.motion_ns)
2324:                         })
2325:                 })
2326:             {
2327:                 return false;
2328:             }
2329:             self.audit.armed_ns = Some(mono_ns());
2330:             true
2331:         }
2332: 
2333:         pub(crate) fn bind(
2334:             &mut self,
2335:             probe: &mut HoverQualification<'_>,
2336:             stamp: Stamp,
2337:             geometry: u64,
2338:         ) -> Result<()> {
2339:             self.identity(probe.damage.x, probe.witness, geometry)?;
2340:             require(
2341:                 self.audit.armed_ns.is_some()
2342:                     && self.audit.motion_ns.is_none()
2343:                     && self.stamp == stamp
2344:                     && probe.hit.point == self.click
2345:                     && probe.hit.windows == [self.witness.xid]
2346:                     && probe.damage.drawable == self.witness.xid,
2347:                 "stale_probe",
2348:             )?;
2349:             if !self.baseline.same_rgb(&probe.baseline) {
2350:                 self.revoke("pixels");
2351:             }
2352:             require(self.audit.taint.is_none(), "canvas_coverage")?;
2353:             self.auxiliary = Some(probe.damage.id);
2354:             probe.canvas = Some(if self.available() {
2355:                 Calibration::Armed
2356:             } else {
2357:                 Calibration::Revoked
2358:             });
2359:             Ok(())
2360:         }
2361: 
2362:         pub(crate) fn replace_probe(&mut self, wake: Option<&HoverDamage<'_>>) {
2363:             self.auxiliary = wake.map(|watch| watch.id);
2364:         }
2365: 
2366:         pub(crate) fn actual(&mut self, probe: &HoverQualification<'_>) {
2367:             self.audit.motion_ns = Some(mono_ns());
2368:             self.edge = Some(Edge::new(probe.damage.motion, probe.hit.point, true));
2369:         }
2370: 
2371:         pub(crate) fn qualified(&mut self) {
2372:             // This records a provisional decision. Replay and the final grab
2373:             // can still require the remainder of the dwell or refuse input.
2374:             self.audit.qualified_ns = Some(mono_ns());
2375:         }
2376: 
2377:         pub(crate) fn final_check(&mut self, x: &X, w: &Witness, geometry: u64) -> Result<bool> {
2378:             self.identity(x, w, geometry)?;
2379:             self.landed(x)?;
2380:             require(self.audit.taint.is_none(), "canvas_coverage")?;
2381:             self.sample(x)?;
2382:             Ok(self.available())
2383:         }
2384: 
2385:         pub(crate) fn press(&mut self, early: bool) -> Result<()> {
2386:             require(
2387:                 self.audit.taint.is_none() && (!early || self.available()),
2388:                 "canvas_coverage",
2389:             )?;
2390:             self.edge = None;
2391:             self.audit.early = early;
2392:             self.audit.button_ns = Some(mono_ns());
2393:             Ok(())
2394:         }
2395:     }
2396: 
2397:     // The usual wake path consumes a matching DAMAGE. Preserve the event
2398:     // itself for the independent, ordered departure guard.
2399:     pub(crate) fn wait(x: &X, until: Instant, pending: &mut Vec<Event>) -> Result<bool> {
2400:         if DROP_WAIT.take() {
2401:             return Ok(false);
2402:         }
2403:         let Some((event, _)) = wait_x_event(x, until, None)? else {
2404:             return Ok(false);
2405:         };
2406:         pending.push(event);
2407:         Ok(true)
2408:     }
2409: 
2410:     pub(super) fn approach(
2411:         probe: &mut HoverQualification<'_>,
2412:         window: &StepWindow<'_>,
2413:     ) -> Result<bool> {
2414:         let x = probe.damage.x;
2415:         probe.validate_hit()?;
2416:         let mut edge = Edge::new(probe.damage.motion, probe.hit.point, true);
2417:         let mut clean = true;
2418:         for _ in 0..MAX_PENDING_X_EVENTS {
2419:             window.check()?;
2420:             require(probe.pending.len() < MAX_PENDING_X_EVENTS, "event_overflow")?;
2421:             let Some((event, sequence)) = x.poll_for_event_with_sequence()? else {
2422:                 return Ok(clean && edge.landed && probe.baseline_matches(window)?);
2423:             };
2424:             // Synthetic input and interference already queued behind the motion
2425:             // owe this hover the full dwell. Only the initial DamageCreate
2426:             // notification may precede the checked wire sequence.
2427:             if event.raw_response_type() & 0x80 != 0 {
2428:                 clean = false;
2429:             } else if probe.damage.own_damage(&event).is_some() {
2430:                 clean &= sequence < probe.damage.motion;
2431:             } else {
2432:                 match &event {
2433:                     Event::EnterNotify(_) | Event::LeaveNotify(_) | Event::MotionNotify(_) => {
2434:                         clean &= sequence == probe.damage.motion
2435:                             && edge.accept(&event, probe.witness.xid, root(x));
2436:                     }
2437:                     Event::Error(_)
2438:                     | Event::Unknown(_)
2439:                     | Event::MappingNotify(_)
2440:                     | Event::VisibilityNotify(_)
2441:                     | Event::CirculateNotify(_)
2442:                     | Event::ConfigureNotify(_)
2443:                     | Event::CreateNotify(_)
2444:                     | Event::DestroyNotify(_)
2445:                     | Event::GravityNotify(_)
2446:                     | Event::MapNotify(_)
2447:                     | Event::ReparentNotify(_)
2448:                     | Event::UnmapNotify(_)
2449:                     | Event::FocusIn(_)
2450:                     | Event::FocusOut(_)
2451:                     | Event::PropertyNotify(_) => clean = false,
2452:                     _ => {}
2453:                 }
2454:             }
2455:             probe.pending.push(event);
2456:         }
2457:         Err(Fault::refuse("event_overflow"))
2458:     }
2459: }
2460: 
2461: /// Isolated Lab builds only: H0 stays off in release. One bounded, ordered
2462: /// tracker on the authority reader follows a pointer that already rests on an
2463: /// owned hit after a checked press. It is armed under the grab of that press,
2464: /// before any baseline, and lives until the first unaccounted event. A sealed
2465: /// certificate lets one later click at the same point skip its motion and
2466: /// hover wait. It never presses, settles or stands in for F, G or J.
2467: #[cfg(test)]
2468: pub(crate) mod rest {
2469:     use super::*;
2470:     use crate::action::mono_ns;
2471:     use std::cell::Cell;
2472: 
2473:     /// Immobility, idle input and an unchanged R before the press.
2474:     pub(crate) const REST: Duration = HOVER_DWELL;
2475:     /// No baseline older than this is credited.
2476:     pub(crate) const EXPIRY: Duration = Duration::from_secs(10);
2477:     /// Ordered events one tracker accounts for before it gives up.
2478:     pub(crate) const MAX_EVENTS: usize = 4096;
2479:     /// A motion was requested, delivered or reported inside the bracket.
2480:     pub(crate) const MOTION: &str = "rest_motion_observed";
2481:     /// The bracket did not hold exactly the checked press and release.
2482:     pub(crate) const REQUESTS: &str = "rest_request_count";
2483: 
2484:     thread_local! {
2485:         /// End part of the observer's lifetime before the next coverage check.
2486:         pub(crate) static LOSE: Cell<Option<&'static str>> = const { Cell::new(None) };
2487:         /// Change what the next no-motion delivery really sends.
2488:         pub(crate) static MUTANT: Cell<Option<&'static str>> = const { Cell::new(None) };
2489:     }
2490: 
2491:     /// On every window of the hit path. The deepest reports each motion
2492:     /// inside it and every path window reports the pointer leaving.
2493:     pub(crate) fn mask() -> EventMask {
2494:         EventMask::ENTER_WINDOW
2495:             | EventMask::LEAVE_WINDOW
2496:             | EventMask::POINTER_MOTION
2497:             | EventMask::STRUCTURE_NOTIFY
2498:             | EventMask::FOCUS_CHANGE
2499:     }
2500: 
2501:     pub(crate) fn root_mask() -> EventMask {
2502:         EventMask::SUBSTRUCTURE_NOTIFY
2503:     }
2504: 
2505:     fn raw_masks() -> [xinput::EventMask; 2] {
2506:         use xinput::XIEventMask as M;
2507:         [
2508:             xinput::EventMask {
2509:                 deviceid: xinput::Device::ALL.into(),
2510:                 mask: vec![M::HIERARCHY],
2511:             },
2512:             xinput::EventMask {
2513:                 deviceid: xinput::Device::ALL_MASTER.into(),
2514:                 mask: vec![
2515:                     M::DEVICE_CHANGED
2516:                         | M::RAW_KEY_PRESS
2517:                         | M::RAW_KEY_RELEASE
2518:                         | M::RAW_BUTTON_PRESS
2519:                         | M::RAW_BUTTON_RELEASE
2520:                         | M::RAW_MOTION,
2521:                 ],
2522:             },
2523:         ]
2524:     }
2525: 
2526:     type Region = (u16, u16, u16, u16);
2527: 
2528:     /// What one sealed interval attests. The ACK of the no-motion press
2529:     /// carries it unchanged.
2530:     #[derive(Clone, Debug, Serialize)]
```
