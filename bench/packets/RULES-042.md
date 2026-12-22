# src/run_executor.rs, lines 1638 to 2361, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/run_executor.rs

```text
1638: struct Lab<'a> {
1639:     lane: overlap::Lane,
1640:     record: Overlap<'a>,
1641:     liveness: Box<dyn AppLiveness + 'a>,
1642:     session: String,
1643:     host: String,
1644:     sent: Vec<Sent<'a>>,
1645:     serial: HashSet<u8>,
1646:     // Receipts in the public record, and whether one of them is its stop.
1647:     public: usize,
1648:     stopped: bool,
1649:     outside: Vec<Value>,
1650:     // A lane input spent the grounding publication.
1651:     stale: bool,
1652:     // The H2-only schedule, and its one staged successor.
1653:     h2: bool,
1654:     staged: Option<Staged<'a>>,
1655: }
1656: 
1657: /// H2: an ordinal whose single checked motion is real and whose press has
1658: /// not been attempted. `entry` holds its exact issued intent and the
1659: /// provisional receipt of the Lab record. `held` is spent by one resume.
1660: #[cfg(test)]
1661: struct Staged<'a> {
1662:     entry: Sent<'a>,
1663:     /// The deadline of the window that authorized the motion.
1664:     end: Instant,
1665:     held: Box<h2::Move>,
1666: }
1667: 
1668: #[cfg(test)]
1669: impl<'a> Lab<'a> {
1670:     #[allow(clippy::too_many_arguments)]
1671:     fn open(
1672:         ledger: &'a Ledger,
1673:         scope: RunScope<'_>,
1674:         plan: &Plan,
1675:         plan_digest: &str,
1676:         depth: u8,
1677:         b: &mut Binding,
1678:         liveness: Box<dyn AppLiveness + 'a>,
1679:     ) -> Result<Option<Box<Self>>> {
1680:         // None of these refusals is a fault: the plan stays on the serial
1681:         // schedule, as it does without any opt-in.
1682:         if !overlap_depths().contains(&depth) {
1683:             return Ok(None);
1684:         }
1685:         let Some(lane) = overlap::Lane::arm(b)? else {
1686:             return Ok(None);
1687:         };
1688:         let Some(record) = ledger.admit_overlap(scope, plan, plan_digest, depth)? else {
1689:             overlap::Lane::disarm(b);
1690:             return Ok(None);
1691:         };
1692:         Ok(Some(Box::new(Self {
1693:             lane,
1694:             record,
1695:             liveness,
1696:             session: scope.session.to_owned(),
1697:             host: scope.incarnation.to_owned(),
1698:             sent: Vec::new(),
1699:             serial: HashSet::new(),
1700:             public: 0,
1701:             stopped: false,
1702:             outside: Vec::new(),
1703:             stale: false,
1704:             h2: false,
1705:             staged: None,
1706:         })))
1707:     }
1708: }
1709: 
1710: #[cfg(test)]
1711: fn overlap_depths() -> std::ops::RangeInclusive<u8> {
1712:     crate::action::run_journal::overlap::DEPTHS
1713: }
1714: 
1715: #[cfg(test)]
1716: impl<'a> GuiExecutor<'a, '_> {
1717:     fn lab(&mut self) -> Result<&mut Lab<'a>> {
1718:         self.lab
1719:             .as_deref_mut()
1720:             .ok_or_else(|| Fault::refuse("unsupported"))
1721:     }
1722: 
1723:     fn barrier_failed(&mut self, error: Fault) -> Fault {
1724:         self.failed_barrier = true;
1725:         self.fence();
1726:         error
1727:     }
1728: 
1729:     /// Dispatch one lane ordinal: fresh grounding after the previous ACK,
1730:     /// both intents synced before any motion, the same guards under the
1731:     /// grab, then the checked ACK. Its proof stays open in the window.
1732:     fn lane_dispatch(
1733:         &mut self,
1734:         index: u8,
1735:         step: &Step,
1736:         window: &mut StepWindow<'_>,
1737:     ) -> Result<Overlapped> {
1738:         let start = Instant::now();
1739:         let admitted = self
1740:             .journal
1741:             .plan()
1742:             .steps
1743:             .get(usize::from(index))
1744:             .ok_or_else(|| Fault::refuse("invalid_step_index"))?;
1745:         require(
1746:             serde_json::to_vec(step)? == serde_json::to_vec(admitted)?,
1747:             "run_body_changed",
1748:         )?;
1749:         overlap_cut("ground", index);
1750:         if self.lab()?.stale {
1751:             if self.grounding.reground(window).is_err() {
1752:                 // Nothing was journaled or sent. The serial route grounds
1753:                 // again and reports whatever it then finds.
1754:                 window.check()?;
1755:                 self.lab()?.serial.insert(index);
1756:                 return Ok(Overlapped::Withdrawn);
1757:             }
1758:             self.lab()?.stale = false;
1759:         }
1760:         let proposal = token()?;
1761:         let ready = with_child_deadline(window.deadline(), || {
1762:             self.prepare(step, Some(&proposal), window)
1763:         });
1764:         let Ok(Ready::Visual(guard, p, _)) = ready else {
1765:             // Nothing was journaled or sent. Stale grounding is not a stop.
1766:             window.check()?;
1767:             let lab = self.lab()?;
1768:             lab.stale = true;
1769:             lab.serial.insert(index);
1770:             return Ok(Overlapped::Withdrawn);
1771:         };
1772:         let Some((_, region)) = overlap_shape(step) else {
1773:             return Err(Fault::refuse("unsupported_action"));
1774:         };
1775:         // With no proof open the lane starts over from this publication,
1776:         // before anything is journaled. A lane that lost its ordered
1777:         // evidence takes no input at all: the serial route runs this step.
1778:         let lab = self
1779:             .lab
1780:             .as_deref_mut()
1781:             .ok_or_else(|| Fault::refuse("unsupported"))?;
1782:         let rejoined = with_child_deadline(window.deadline(), || {
1783:             lab.lane.rejoin(self.grounding.binding)
1784:         });
1785:         if rejoined.is_err() || lab.lane.closed().is_some() {
1786:             window.check()?;
1787:             lab.stale = true;
1788:             lab.serial.insert(index);
1789:             return Ok(Overlapped::Withdrawn);
1790:         }
1791:         let b = &*self.grounding.binding;
1792:         let (epoch, sequence) = (b.control, b.sequence);
1793:         let frame_id = b.grant.as_ref().map(|g| g.0.clone());
1794:         let head = self.lab()?.sent.is_empty();
1795:         // The public record stays single-intent: only the head opens it
1796:         // before input. A later ordinal's durable intent is the Lab's.
1797:         let flight = if head {
1798:             match self.journal.begin(index, Some(&proposal), epoch, sequence) {
1799:                 Ok((_, flight)) => Some(flight),
1800:                 Err(error) => return Err(self.barrier_failed(error)),
1801:             }
1802:         } else {
1803:             None
1804:         };
1805:         if let Err(error) = self.lab()?.record.intent(index, &proposal, epoch, sequence) {
1806:             return Err(self.barrier_failed(error));
1807:         }
1808:         let lab = self
1809:             .lab
1810:             .as_deref_mut()
1811:             .ok_or_else(|| Fault::refuse("unsupported"))?;
1812:         let mut r = lab.record.provisional(index)?;
1813:         r.dispatch_count = Some(0);
1814:         let run = &mut self.grounding;
1815:         let mut trace = StepTrace::new(index, Route::Visual);
1816:         trace.frame_id = frame_id;
1817:         let strict = !lab.lane.is_empty();
1818:         let mut record = json!({"dispatch_count":0});
1819:         lab.lane.mark(
1820:             "intent",
1821:             index,
1822:             json!({"proposal_id":proposal,"strict":strict}),
1823:         );
1824:         overlap_cut("intent", index);
1825:         let sent = with_child_deadline(window.deadline(), || {
1826:             reserve(&r)?;
1827:             window.check()?;
1828:             let (f, rgb) = run.sample()?;
1829:             lab.lane.ground(f, rgb);
1830:             if let Some(reason) = lab.lane.closed() {
1831:                 // This very publication shows paint outside the union of
1832:                 // open regions. No motion or press enters a closed window:
1833:                 // the step is withdrawn unsent and runs after the drain.
1834:                 return Err(Fault::refuse(reason));
1835:             }
1836:             lab.lane.input();
1837:             trace.input_ns = Some(mono_ns());
1838:             let hover = RunHover {
1839:                 motion: Stamp {
1840:                     generation: epoch,
1841:                     sequence,
1842:                 },
1843:                 window,
1844:                 // No hover witness shortens this wait in the lane.
1845:                 terminal: &|_, _| Ok(false),
1846:             };
1847:             run.dispatch_visual(&guard, &p, &mut record, hover, strict)
1848:         });
1849:         let end = window.deadline();
1850:         let entry = Sent {
1851:             index,
1852:             proposal,
1853:             region,
1854:             receipt: r,
1855:             trace,
1856:             start,
1857:             flight,
1858:             sealed: false,
1859:         };
1860:         self.lane_outcome(entry, record, &p.frame, epoch, false, sent, end)
1861:     }
1862: 
1863:     /// Account for one press attempt. A checked ACK opens this ordinal's
1864:     /// proof in the lane. Anything else is a proved no-send left to the
1865:     /// serial route, or this ordinal's own factual terminal. `moved` is a
1866:     /// real motion this attempt had already made before the call.
1867:     #[allow(clippy::too_many_arguments)]
1868:     fn lane_outcome(
1869:         &mut self,
1870:         mut entry: Sent<'a>,
1871:         mut record: Value,
1872:         frame: &str,
1873:         epoch: u64,
1874:         moved: bool,
1875:         sent: Result<(overlap::Sent, bool)>,
1876:         end: Instant,
1877:     ) -> Result<Overlapped> {
1878:         let lab = self
1879:             .lab
1880:             .as_deref_mut()
1881:             .ok_or_else(|| Fault::refuse("unsupported"))?;
1882:         let (index, start, head) = (entry.index, entry.start, entry.flight.is_some());
1883:         lab.stale = true;
1884:         let r = &mut entry.receipt;
1885:         r.motion = moved || record["motion"] == true;
1886:         let b = &mut *self.grounding.binding;
1887:         if b.uncertain {
1888:             r.dispatch_count = None;
1889:         } else if record["dispatch_count"] == 1 {
1890:             r.dispatch_count = Some(1);
1891:             let ack = &record["ack"];
1892:             if ack["frame_id"] == frame
1893:                 && ack["control_epoch"].as_u64() == epoch.checked_add(1)
1894:                 && ack["events"].as_u64().is_some_and(|n| n > 0)
1895:                 && ack["native"] == "checked_xtest"
1896:             {
1897:                 entry.trace.ack_ns = record["dispatch_end_mono_ns"].as_u64();
1898:                 r.ack = Some(true);
1899:             } else {
1900:                 b.uncertain = true;
1901:                 r.dispatch_count = None;
1902:             }
1903:         }
1904:         if r.dispatch_count == Some(0) && !r.motion {
1905:             entry.trace.input_ns = None;
1906:         }
1907:         match sent {
1908:             Ok((sent, clean)) if entry.receipt.ack == Some(true) => {
1909:                 lab.lane.mark(
1910:                     "ack",
1911:                     index,
1912:                     json!({"ack_ns":entry.trace.ack_ns,"input_ns":entry.trace.input_ns,
1913:                         "hover_clean":clean,"proposal_id":entry.proposal}),
1914:                 );
1915:                 lab.lane
1916:                     .pressed(b, index, end, clean, sent, record["ack"].take());
1917:                 lab.sent.push(entry);
1918:                 Ok(Overlapped::Pending {
1919:                     anchored: false,
1920:                     closed: lab.lane.closed(),
1921:                     end,
1922:                 })
1923:             }
1924:             outcome => {
1925:                 let fault = outcome
1926:                     .err()
1927:                     .unwrap_or_else(|| Fault::refuse("delivery_uncertain"));
1928:                 let sent = entry.receipt.dispatch_count != Some(0);
1929:                 if !sent && !head {
1930:                     // A proved no-send with predecessors open. Record it and
1931:                     // leave this ordinal to the serial route after the drain.
1932:                     let withdrawn = lab.record.withdraw(
1933:                         index,
1934:                         &entry.proposal,
1935:                         entry.receipt.motion,
1936:                         &reason(&fault),
1937:                     );
1938:                     // The public trace has one row per public receipt. This
1939:                     // attempt's own milestones stay with the Lab's.
1940:                     lab.lane.mark(
1941:                         "withdrawn",
1942:                         index,
1943:                         json!({"reason":reason(&fault),"motion":entry.receipt.motion,
1944:                             "trace":entry.trace}),
1945:                     );
1946:                     lab.serial.insert(index);
1947:                     return match withdrawn {
1948:                         Ok(()) => Ok(Overlapped::Withdrawn),
1949:                         Err(error) => Err(self.barrier_failed(error)),
1950:                     };
1951:                 }
1952:                 // Its own factual terminal: a known refusal for the head, or
1953:                 // possible delivery under the binding's fence.
1954:                 let uncertain = b.uncertain || entry.receipt.dispatch_count.is_none();
1955:                 stamp(b, &mut entry.receipt);
1956:                 entry.receipt.elapsed_ms = duration_ms(start.elapsed());
1957:                 stop(&mut entry.receipt, &fault, uncertain);
1958:                 if uncertain {
1959:                     lab.lane.abandon("delivery_uncertain");
1960:                 }
1961:                 lab.sent.push(entry);
1962:                 let at = lab.sent.len() - 1;
1963:                 self.seal_written(at, None)?;
1964:                 if at == 0 {
1965:                     self.publish()
1966:                 } else {
1967:                     Ok(Overlapped::Sealed)
1968:                 }
1969:             }
1970:         }
1971:     }
1972: 
1973:     /// H2: one checked motion for the next ordinal while the validated F of
1974:     /// its predecessor stands and that proof is still open. It grounds on a
1975:     /// fresh publication after the predecessor's ACK and syncs the Lab's
1976:     /// intent first. The same guards run under the grab, and the move is
1977:     /// then recorded instead of waited on. Nothing is pressed here.
1978:     fn lane_stage(
1979:         &mut self,
1980:         index: u8,
1981:         step: &Step,
1982:         window: &mut StepWindow<'_>,
1983:     ) -> Result<Overlapped> {
1984:         let start = Instant::now();
1985:         let admitted = self
1986:             .journal
1987:             .plan()
1988:             .steps
1989:             .get(usize::from(index))
1990:             .ok_or_else(|| Fault::refuse("invalid_step_index"))?;
1991:         require(
1992:             serde_json::to_vec(step)? == serde_json::to_vec(admitted)?,
1993:             "run_body_changed",
1994:         )?;
1995:         overlap_cut("ground", index);
1996:         let lab = self.lab()?;
1997:         // Exactly one open predecessor, anchored now, and room in this
1998:         // step's own window for the whole hover window from the motion.
1999:         let eligible = index
2000:             .checked_sub(1)
2001:             .is_some_and(|before| lab.lane.oldest() == Some(before) && lab.lane.anchored(before))
2002:             && lab.sent.len() == 1
2003:             && lab.staged.is_none()
2004:             && window.deadline().saturating_duration_since(start) >= RASTER_STABILITY + h2::ROOM;
2005:         if !eligible {
2006:             // Nothing was journaled or sent. It runs after the drain.
2007:             window.check()?;
2008:             lab.lane.mark("unstaged", index, json!({}));
2009:             lab.serial.insert(index);
2010:             return Ok(Overlapped::Withdrawn);
2011:         }
2012:         if lab.stale {
2013:             if self.grounding.reground(window).is_err() {
2014:                 window.check()?;
2015:                 self.lab()?.serial.insert(index);
2016:                 return Ok(Overlapped::Withdrawn);
2017:             }
2018:             self.lab()?.stale = false;
2019:         }
2020:         let proposal = token()?;
2021:         let ready = with_child_deadline(window.deadline(), || {
2022:             self.prepare(step, Some(&proposal), window)
2023:         });
2024:         let Ok(Ready::Visual(guard, p, _)) = ready else {
2025:             window.check()?;
2026:             let lab = self.lab()?;
2027:             lab.stale = true;
2028:             lab.serial.insert(index);
2029:             return Ok(Overlapped::Withdrawn);
2030:         };
2031:         let Some((_, region)) = overlap_shape(step) else {
2032:             return Err(Fault::refuse("unsupported_action"));
2033:         };
2034:         if self.lab()?.lane.closed().is_some() {
2035:             window.check()?;
2036:             let lab = self.lab()?;
2037:             lab.stale = true;
2038:             lab.serial.insert(index);
2039:             return Ok(Overlapped::Withdrawn);
2040:         }
2041:         let b = &*self.grounding.binding;
2042:         let (epoch, sequence) = (b.control, b.sequence);
2043:         let frame_id = b.grant.as_ref().map(|g| g.0.clone());
2044:         // The durable intent of this ordinal, before its motion. The public
2045:         // record still holds the predecessor's open intent.
2046:         if let Err(error) = self.lab()?.record.intent(index, &proposal, epoch, sequence) {
2047:             return Err(self.barrier_failed(error));
2048:         }
2049:         let lab = self
2050:             .lab
2051:             .as_deref_mut()
2052:             .ok_or_else(|| Fault::refuse("unsupported"))?;
2053:         let mut r = lab.record.provisional(index)?;
2054:         r.dispatch_count = Some(0);
2055:         let run = &mut self.grounding;
2056:         let mut trace = StepTrace::new(index, Route::Visual);
2057:         trace.frame_id = frame_id;
2058:         let mut record = json!({"dispatch_count":0});
2059:         lab.lane.mark(
2060:             "intent",
2061:             index,
2062:             json!({"proposal_id":proposal,"strict":true,"h2":true}),
2063:         );
2064:         overlap_cut("intent", index);
2065:         let sent = with_child_deadline(window.deadline(), || {
2066:             reserve(&r)?;
2067:             window.check()?;
2068:             let (f, rgb) = run.sample()?;
2069:             lab.lane.ground(f, rgb);
2070:             if let Some(reason) = lab.lane.closed() {
2071:                 return Err(Fault::refuse(reason));
2072:             }
2073:             // From here a reset of the open proof is no longer its own.
2074:             lab.lane.input();
2075:             trace.input_ns = Some(mono_ns());
2076:             run.binding.dead.h2 = Some(h2::Slot::Stage);
2077:             let hover = RunHover {
2078:                 motion: Stamp {
2079:                     generation: epoch,
2080:                     sequence,
2081:                 },
2082:                 window,
2083:                 terminal: &|_, _| Ok(false),
2084:             };
2085:             let moved = run.dispatch_visual(&guard, &p, &mut record, hover, true);
2086:             if matches!(&moved, Err(fault) if fault.code == h2::STAGED) {
2087:                 // The move is staged only in a window that outlived its motion.
2088:                 overlap_cut("staging", index);
2089:                 window.check()?;
2090:             }
2091:             moved
2092:         });
2093:         let slot = run.binding.dead.h2.take();
2094:         let end = window.deadline();
2095:         let mut entry = Sent {
2096:             index,
2097:             proposal,
2098:             region,
2099:             receipt: r,
2100:             trace,
2101:             start,
2102:             flight: None,
2103:             sealed: false,
2104:         };
2105:         match (sent, slot) {
2106:             (Err(fault), Some(h2::Slot::Staged(held)))
2107:                 if fault.code == h2::STAGED
2108:                     && record["motion"] == true
2109:                     && record["dispatch_count"] == 0
2110:                     && !run.binding.uncertain =>
2111:             {
2112:                 lab.stale = true;
2113:                 entry.receipt.motion = true;
2114:                 lab.lane.moved(held.at);
2115:                 lab.lane.mark(
2116:                     "motion",
2117:                     index,
2118:                     json!({"proposal_id":entry.proposal,"at_ns":held.at_ns}),
2119:                 );
2120:                 lab.staged = Some(Staged { entry, end, held });
2121:                 overlap_cut("motion", index);
2122:                 Ok(Overlapped::Staged { end })
2123:             }
2124:             // No recorded move: a proved no-send beside the open predecessor.
2125:             (sent, _) => {
2126:                 if record["motion"] == true {
2127:                     // The pointer may still have moved before the fault. As
2128:                     // after a staged move, no application reply from before
2129:                     // it may close the open proof.
2130:                     lab.lane.moved(Instant::now());
2131:                 }
2132:                 self.lane_outcome(entry, record, &p.frame, epoch, false, sent, end)
2133:             }
2134:         }
2135:     }
2136: 
2137:     /// H2: retire the staged move unsent. The Lab record keeps the real
2138:     /// motion with a known zero dispatch on its own proposal. The move
2139:     /// itself is dropped here and can ground nothing afterwards.
2140:     fn retire_staged(&mut self, why: &str) -> Result<Overlapped> {
2141:         let lab = self.lab()?;
2142:         let Some(Staged { entry, .. }) = lab.staged.take() else {
2143:             return Err(Fault::refuse("event_order"));
2144:         };
2145:         let withdrawn = lab.record.withdraw(entry.index, &entry.proposal, true, why);
2146:         lab.lane.mark(
2147:             "withdrawn",
2148:             entry.index,
2149:             json!({"reason":why,"motion":true,"h2":true,"proposal_id":entry.proposal,
2150:                 "trace":entry.trace}),
2151:         );
2152:         lab.serial.insert(entry.index);
2153:         lab.stale = true;
2154:         match withdrawn {
2155:             Ok(()) => Ok(Overlapped::Withdrawn),
2156:             Err(error) => Err(self.barrier_failed(error)),
2157:         }
2158:     }
2159: 
2160:     /// H2: the writer is gone after the predecessor's verified public
2161:     /// terminal and before any press. The staged ordinal is the next public
2162:     /// one: seal its own factual no-send, on the proposal its motion had.
2163:     fn staged_stop(&mut self, fault: &Fault) -> Result<()> {
2164:         let lab = self.lab()?;
2165:         require(lab.sent.is_empty() && !lab.stopped, "event_order")?;
2166:         let Some(Staged { mut entry, .. }) = lab.staged.take() else {
2167:             return Err(Fault::refuse("event_order"));
2168:         };
2169:         let (epoch, sequence) = (entry.receipt.epoch[0], entry.receipt.sequence[0]);
2170:         match self
2171:             .journal
2172:             .begin(entry.index, Some(&entry.proposal), epoch, sequence)
2173:         {
2174:             Ok((_, flight)) => entry.flight = Some(flight),
2175:             Err(error) => return Err(self.barrier_failed(error)),
2176:         }
2177:         stamp(self.grounding.binding, &mut entry.receipt);
2178:         entry.receipt.elapsed_ms = duration_ms(entry.start.elapsed());
2179:         stop(&mut entry.receipt, fault, false);
2180:         let lab = self.lab()?;
2181:         lab.lane.mark(
2182:             "unpressed",
2183:             entry.index,
2184:             json!({"reason":entry.receipt.reason,"proposal_id":entry.proposal}),
2185:         );
2186:         lab.sent.push(entry);
2187:         self.seal_written(0, None)?;
2188:         self.publish().map(drop)
2189:     }
2190: 
2191:     /// H2: the press half of a staged ordinal. While its predecessor is in
2192:     /// the lane it only waits, or retires the move. After the predecessor's
2193:     /// verified public terminal it grounds again on a fresh publication,
2194:     /// checks erratum 2 against the baseline bound before the motion, opens
2195:     /// its own public intent and re-enters the ordinary wait and final
2196:     /// guard with the recorded move. That move is spent by this one call.
2197:     fn lane_press(
2198:         &mut self,
2199:         index: u8,
2200:         step: &Step,
2201:         window: &mut StepWindow<'_>,
2202:     ) -> Result<Overlapped> {
2203:         let lab = self.lab()?;
2204:         let Some(staged) = lab.staged.as_ref() else {
2205:             return Err(Fault::refuse("invalid_step_index"));
2206:         };
2207:         let end = staged.end;
2208:         let (proposal, epoch, sequence) = (
2209:             staged.entry.proposal.clone(),
2210:             staged.entry.receipt.epoch[0],
2211:             staged.entry.receipt.sequence[0],
2212:         );
2213:         // Its original deadline, never a later window's.
2214:         let expired = Instant::now() >= end || window.deadline() > end;
2215:         let waiting = !lab.sent.is_empty();
2216:         let retire = if let Some(reason) = lab.lane.closed() {
2217:             Some(reason)
2218:         } else if expired {
2219:             Some("deadline")
2220:         } else if !waiting && lab.stopped {
2221:             Some("predecessor_unproved")
2222:         } else {
2223:             None
2224:         };
2225:         if let Some(reason) = retire {
2226:             return self.retire_staged(reason);
2227:         }
2228:         if waiting {
2229:             return Ok(Overlapped::Staged { end });
2230:         }
2231:         let admitted = self
2232:             .journal
2233:             .plan()
2234:             .steps
2235:             .get(usize::from(index))
2236:             .ok_or_else(|| Fault::refuse("invalid_step_index"))?;
2237:         require(
2238:             serde_json::to_vec(step)? == serde_json::to_vec(admitted)?,
2239:             "run_body_changed",
2240:         )?;
2241:         overlap_cut("resume", index);
2242:         // A fresh observation and grant after the predecessor's terminal.
2243:         // A cancelled or expired run leaves the move to abort_lane.
2244:         if self.grounding.reground(window).is_err() {
2245:             window.check()?;
2246:             return self.retire_staged("stale_frame");
2247:         }
2248:         self.lab()?.stale = false;
2249:         let ready = with_child_deadline(window.deadline(), || {
2250:             self.prepare(step, Some(&proposal), window)
2251:         });
2252:         let (guard, p) = match ready {
2253:             Ok(Ready::Visual(guard, p, _)) => (guard, p),
2254:             Ok(_) => return self.retire_staged("unsupported_action"),
2255:             Err(fault) => {
2256:                 window.check()?;
2257:                 return self.retire_staged(&reason(&fault));
2258:             }
2259:         };
2260:         let lab = self
2261:             .lab
2262:             .as_deref_mut()
2263:             .ok_or_else(|| Fault::refuse("unsupported"))?;
2264:         let run = &mut self.grounding;
2265:         // Everything checked before the public record names this proposal
2266:         // can still be retired to the serial route.
2267:         let checked = with_child_deadline(window.deadline(), || {
2268:             lab.lane.rejoin(run.binding)?;
2269:             if let Some(reason) = lab.lane.closed() {
2270:                 return Err(Fault::refuse(reason));
2271:             }
2272:             let held = &lab
2273:                 .staged
2274:                 .as_ref()
2275:                 .ok_or_else(|| Fault::refuse("event_order"))?
2276:                 .held;
2277:             let b = &*run.binding;
2278:             require(
2279:                 b.control == epoch && (b.geometry, b.control) == held.issued,
2280:                 "stale_frame",
2281:             )?;
2282:             // The pointer still rests where the recorded move left it.
2283:             let pointer = b.x.query_pointer(x11::root(&b.x))?.reply()?;
2284:             require(
2285:                 pointer.same_screen && (pointer.root_x, pointer.root_y) == held.point,
2286:                 "input_state_changed",
2287:             )?;
2288:             let (f, rgb) = run.sample()?;
2289:             require(
2290:                 RasterProof::crop(f, rgb, held.region)? == held.baseline,
2291:                 overlap::UNQUALIFIED,
2292:             )?;
2293:             lab.lane.ground(f, rgb);
2294:             match lab.lane.closed() {
2295:                 Some(reason) => Err(Fault::refuse(reason)),
2296:                 None => window.check(),
2297:             }
2298:         });
2299:         if let Err(fault) = checked {
2300:             window.check()?;
2301:             return self.retire_staged(&reason(&fault));
2302:         }
2303:         let frame_id = run.binding.grant.as_ref().map(|g| g.0.clone());
2304:         // The public record's own intent, on the stamps the Lab intent named.
2305:         let flight = match self.journal.begin(index, Some(&proposal), epoch, sequence) {
2306:             Ok((_, flight)) => flight,
2307:             Err(error) => return Err(self.barrier_failed(error)),
2308:         };
2309:         let lab = self
2310:             .lab
2311:             .as_deref_mut()
2312:             .ok_or_else(|| Fault::refuse("unsupported"))?;
2313:         let Some(Staged {
2314:             mut entry, held, ..
2315:         }) = lab.staged.take()
2316:         else {
2317:             return Err(Fault::refuse("event_order"));
2318:         };
2319:         entry.flight = Some(flight);
2320:         entry.trace.frame_id = frame_id;
2321:         lab.lane
2322:             .mark("resume", index, json!({"proposal_id":entry.proposal}));
2323:         overlap_cut("press", index);
2324:         let run = &mut self.grounding;
2325:         let mut record = json!({"dispatch_count":0});
2326:         let motion = held.motion;
2327:         let mut held = Some(held);
2328:         let sent = with_child_deadline(window.deadline(), || {
2329:             window.check()?;
2330:             run.binding.dead.h2 = held.take().map(h2::Slot::Resume);
2331:             let hover = RunHover {
2332:                 motion,
2333:                 window,
2334:                 // No hover witness shortens the window from the real motion.
2335:                 terminal: &|_, _| Ok(false),
2336:             };
2337:             run.dispatch_visual(&guard, &p, &mut record, hover, true)
2338:         });
2339:         // The recorded move is spent, whatever the final guard found.
2340:         run.binding.dead.h2 = None;
2341:         self.lane_outcome(entry, record, &p.frame, epoch, true, sent, end)
2342:     }
2343: 
2344:     // The Lab terminal for a receipt that is already complete.
2345:     fn seal_written(&mut self, at: usize, taint: Option<&'static str>) -> Result<()> {
2346:         let lab = self.lab()?;
2347:         let entry = &mut lab.sent[at];
2348:         overlap_cut("terminal", entry.index);
2349:         let written = lab.record.terminal(&entry.receipt, taint);
2350:         entry.trace.commit_ns = Some(mono_ns());
2351:         entry.sealed = true;
2352:         lab.lane.mark(
2353:             "terminal",
2354:             entry.index,
2355:             json!({"status":entry.receipt.status,"reason":entry.receipt.reason,"taint":taint,
2356:                 "proposal_id":entry.proposal,"dispatch_count":entry.receipt.dispatch_count}),
2357:         );
2358:         written.map_err(|error| self.barrier_failed(error))
2359:     }
2360: 
2361:     /// This ordinal's own factual outcome, after its ACK, proof and custody.
```
