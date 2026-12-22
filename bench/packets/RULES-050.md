# standpoint/coordinator.py, lines 2023 to 2565, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/coordinator.py

```text
2023:     def visual_edit(cls, observation, action, region):
2024:         return region is not None and (
2025:             action["kind"] == "key_visible" and action["keysym"].lower() in _BROWSER_EDIT_KEYS
2026:             and cls.edit_target(observation, "key", region)
2027:             or action["kind"] == "type_visible" and cls.edit_target(observation, "type", region))
2028: 
2029:     def execute(self, observation, decision, images, cancellation, tab_command=None):
2030:         action = decision["action"]
2031:         clipboard = clipboard_action(action)
2032:         kind = clipboard or action["kind"]
2033:         modal = getattr(observation, "browser_modal", False)
2034:         keysym = (action.get("keysym") or "").lower()
2035:         select_key = False
2036:         native_select = False
2037:         if tab_command is not None:
2038:             operation, native_action = tab_command
2039:             tabs = getattr(observation, "browser_tabs", None) or {}
2040:             if native_action["kind"] == "tab_key" and native_action["keysym"] not in tabs.get("tab_shortcuts", ()):
2041:                 raise BrowserActionRefused("UNSUPPORTED_CAPABILITY", reason="unsupported_capability")
2042:         else:
2043:             visual_edit = self.visual_edit(observation, action, decision["expectation"].get("region"))
2044:             if visual_edit:
2045:                 kind = kind.removesuffix("_visible")
2046:             edit_key = kind == "key" and keysym in _BROWSER_EDIT_KEYS and self.edit_target(observation, "key")
2047:             if (decision["expectation"]["kind"] != ("changed_region" if visual_edit else "state_change")
2048:                     or kind not in {"click", "type", "key", *CLIPBOARD_EFFECTS}):
2049:                 raise BrowserActionRefused("UNSUPPORTED_CAPABILITY", reason="unsupported_capability")
2050:             allowed_keys = {"return", "enter", "escape"} if modal else {"return", "enter"}
2051:             select_key = not modal and kind == "key" and self.select_key(observation, keysym)
2052:             if (modal and kind != "key") or (kind == "key" and keysym not in allowed_keys and not (select_key or edit_key)):
2053:                 raise BrowserActionRefused("UNSUPPORTED_CAPABILITY", reason="unsupported_capability")
2054:             if kind == "click" and action["element_id"] in getattr(observation, "download_targets", ()):
2055:                 raise BrowserActionRefused("REFUSED", reason="download_unproved", delivery_reason="download_unproved")
2056:             if clipboard:
2057:                 targets = [row for row in observation.targets if row["focused"] and row["enabled"]
2058:                            and row["editable"] and "select" not in row]
2059:             else:
2060:                 targets = [row for row in observation.targets if kind in row["actions"] and
2061:                            (row["id"] == action["element_id"] if kind == "click" else row["focused"])
2062:                            and (kind != "key" or ("select" in row) == select_key)
2063:                            and (not edit_key or row["enabled"] and row["editable"])
2064:                            and (not modal or row["role"] == "dialog"
2065:                                 and action.get("element_id") in (None, row["id"]))]
2066:             if len(targets) != 1:
2067:                 raise BrowserActionRefused("STALE_FRAME")
2068:             native_select = "select" in targets[0]
2069:             native_action = {"kind": kind, "target": targets[0]["id"]}
2070:             if kind == "type":
2071:                 native_action["text"] = action["text"]
2072:             elif kind == "key":
2073:                 native_action["keysym"] = keysym if select_key or edit_key else "Escape" if keysym == "escape" else "Enter"
2074:         frame_id = observation.metadata["frame_id"]
2075:         if cancellation.is_set():
2076:             raise BrowserActionRefused("CANCELLED")
2077:         try:
2078:             proof = json.loads(self.session.browser_input(frame_id, native_action))
2079:         except ValueError as exc:
2080:             code = getattr(exc, "code", None)
2081:             if not isinstance(code, str) or not _is_native_refusal(exc):
2082:                 raise
2083:             prepress = _native_click_prepress(exc) if kind == "click" else None
2084:             if code == "custody_unavailable":
2085:                 raise BrowserActionRefused("CANCELLED") from exc
2086:             if code == "download_unproved":
2087:                 raise BrowserActionRefused("REFUSED", reason=code, delivery_reason=code) from exc
2088:             if code == "deadline" and _browser_deadline_before_send(exc):
2089:                 raise BrowserActionRefused("REFUSED", reason=code, delivery_reason=code,
2090:                                            next_action="observe") from exc
2091:             if code == "retired_session":
2092:                 raise BrowserActionRefused("REFUSED", reason=code, delivery_reason=code,
2093:                                            next_action="inspect_session") from exc
2094:             if (code in {"unproved_browser_popup", "browser_tooltip_overlap", "js_dialog_open"}
2095:                     and (exc.detail == f"{code}_pre_input" or
2096:                          kind == "type" and code == exc.detail == "unproved_browser_popup")):
2097:                 # The current resident labels these only before its input RPC.
2098:                 # Older residents also prove the typing popup refusal by code.
2099:                 # Nothing was typed. The resident parks the pointer on an inert
2100:                 # margin when it proves one, so a fresh observation can retry.
2101:                 retry = "observe_then_retry_action" if code == "browser_tooltip_overlap" else None
2102:                 raise BrowserActionRefused("REFUSED", reason=code, delivery_reason=code,
2103:                                            next_action=retry) from exc
2104:             if code == "cdp_read_failed" and prepress:
2105:                 raise BrowserActionRefused("REFUSED", reason=prepress, delivery_reason=prepress) from exc
2106:             if native_select and (code in _BROWSER_OPTION_REFUSALS or code == "browser_effect_already_present"):
2107:                 option = action.get("text")
2108:                 reason = f"{code} {json.dumps(option[:120])}" if option else code
2109:                 raise BrowserActionRefused("REFUSED", reason=reason, delivery_reason=code) from exc
2110:             if code in _BROWSER_INPUT_STALE:
2111:                 reason = "stale_target" if code == "stale_browser_target" else prepress or code
2112:                 raise BrowserActionRefused("STALE_FRAME", reason=reason,
2113:                                            delivery_reason=prepress or reason) from exc
2114:             if clipboard and code != "delivery_uncertain":
2115:                 raise BrowserActionRefused("REFUSED", reason=code, delivery_reason=code) from exc
2116:             if code in _UNSUPPORTED:
2117:                 raise BrowserActionRefused("UNSUPPORTED_CAPABILITY", reason=code) from exc
2118:             raise
2119:         require(proof["frame_id"] == frame_id and wire.positive(proof["sequence"])
2120:                 and proof["sequence"] == observation.metadata["sequence"]
2121:                 and proof["target"] == native_action["target"],
2122:                 "foreign Chrome settlement")
2123:         # The passive V1 facts are private. They leave the proof before it is published.
2124:         click_facts = proof.pop("feedback", None)
2125:         # The resident samples the same CDP field before and after input. For
2126:         # typing it checks the exact bounded edit before returning the value hash.
2127:         effect = proof.get("effect")
2128:         browser_effect = None
2129:         value_sha256 = None
2130:         browser_documents = None
2131:         tab_effect = None
2132:         browser_dialog = None
2133:         diagnostic = None
2134:         if isinstance(effect, dict):
2135:             if clipboard:
2136:                 copy = (effect.get("kind") == "private-clipboard-copy" and clipboard == "copy"
2137:                         and effect.get("generation") == proof["control_epoch"])
2138:                 paste = (effect.get("kind") == "field_value" and clipboard == "paste"
2139:                          and wire.sha256(effect.get("clipboard_sha256")))
2140:                 if ((copy or paste) and wire.sha256(effect.get("sha256"))
2141:                         and wire.sha256(observation.document_id) and effect.get("document_id") == observation.document_id):
2142:                     value_sha256 = effect["sha256"]
2143:                     browser_effect = (CLIPBOARD_EFFECTS[clipboard], native_action["target"])
2144:                 elif effect.get("kind") == "unproved":
2145:                     reason = effect.get("reason")
2146:                     if isinstance(reason, str) and re.fullmatch(r"[a-z][a-z0-9_]{0,63}", reason):
2147:                         diagnostic = reason
2148:             elif tab_command is not None and (effect.get("kind"), effect.get("operation")) == ("tab_changed", operation):
2149:                 before, after = effect.get("before_document_id"), effect.get("after_document_id")
2150:                 count, successor_count = effect.get("before_count"), effect.get("after_count")
2151:                 delta = {"open": 1, "close": -1, "switch": 0, "navigate": 0, "back": 0, "forward": 0}[operation]
2152:                 url_digest = effect.get("url_sha256")
2153:                 local_url = native_action["url"] if operation == "navigate" else None
2154:                 local_proved = (local_url is None or not local_url.startswith("file:") or
2155:                                 url_digest == sha256(local_url.encode()).hexdigest())
2156:                 if (wire.sha256(before) and wire.sha256(after) and before == observation.document_id and before != after
2157:                         and wire.positive(count) and wire.positive(successor_count) and successor_count == count + delta
2158:                         and (operation not in {"navigate", "back", "forward"} or wire.sha256(url_digest))
2159:                         and local_proved):
2160:                     browser_documents = (before, after)
2161:                     browser_effect = ("structured-document-change", after)
2162:                     tab_effect = {key: effect[key] for key in ("operation", "before_count", "after_count", "url_sha256")
2163:                                   if key in effect}
2164:             elif (modal and kind == "key" and effect.get("kind") == "modal_closed"
2165:                   and effect.get("dialog") == targets[0]["name"]
2166:                   and effect.get("accepted") is (keysym != "escape")):
2167:                 browser_effect = ("structured-modal-closed", native_action["target"])
2168:             elif (not modal and tab_command is None and kind in {"click", "type", "key"}
2169:                   and effect.get("kind") == "modal_opened" and isinstance(effect.get("dialog"), str)
2170:                   and effect["dialog"] in _DIALOG_KINDS):
2171:                 browser_dialog = effect["dialog"]
2172:                 browser_effect = ("structured-modal-opened", native_action["target"])
2173:             elif (not modal and not native_select and kind == "type" and effect.get("kind") == "field_value"
2174:                   and wire.sha256(effect.get("sha256"))):
2175:                 if action["kind"] == "type_visible":
2176:                     value_sha256 = effect["sha256"]
2177:                 browser_effect = ("structured-field-value", native_action["target"])
2178:             elif (kind == "key" and not modal and not native_select and effect.get("kind") == "field_key"
2179:                   and effect.get("focused") is True and wire.sha256(effect.get("sha256"))
2180:                   and effect.get("document_id") == observation.document_id
2181:                   and isinstance(selection := effect.get("selection"), list) and len(selection) == 2
2182:                   and all(type(offset) is int and 0 <= offset <= 8192 for offset in selection)
2183:                   and selection[0] <= selection[1]):
2184:                 value_sha256 = effect["sha256"]
2185:                 proof_kind = ("structured-field-value" if keysym in _BROWSER_VALUE_KEYS | {"enter", "return"}
2186:                               else "caret-position")
2187:                 browser_effect = (proof_kind, native_action["target"])
2188:             elif (native_select and (kind == "type" or select_key)
2189:                   and effect.get("kind") == "select_value" and isinstance(selected := effect.get("selected"), dict)
2190:                   and selected.get("events") == ["input", "change"]
2191:                   and isinstance(selected.get("value"), str) and isinstance(selected.get("label"), str)):
2192:                 browser_effect = ("structured-field-value", native_action["target"])
2193:             elif kind == "click" and effect.get("kind") == "focused_control":
2194:                 browser_effect = ("structured-field-focus", native_action["target"])
2195:             elif not modal and kind == "click" and effect.get("kind") == "dom_changed":
2196:                 browser_effect = ("structured-dom-change", native_action["target"])
2197:             elif (kind == "click" and effect.get("kind") == "form_submitted"
2198:                   and effect.get("trusted") is True and effect.get("default_prevented") is True):
2199:                 browser_effect = ("form-submitted", native_action["target"])
2200:             elif kind in {"click", "key"} and effect.get("kind") == "unproved":
2201:                 reason = effect.get("diagnostic" if kind == "click" else "reason")
2202:                 if isinstance(reason, str) and re.fullmatch(r"[a-z][a-z0-9_]{0,63}", reason):
2203:                     diagnostic = reason
2204:             elif not modal and kind in {"click", "key"} and effect.get("kind") == "document_changed":
2205:                 before, after = effect.get("before_document_id"), effect.get("after_document_id")
2206:                 if wire.sha256(before) and wire.sha256(after) and before == observation.document_id and before != after:
2207:                     browser_documents = (before, after)
2208:                     browser_effect = ("structured-document-change", native_action["target"])
2209:         try:
2210:             evidence = (images.publish(json_bytes(proof), "json", DESCRIPTION_LIMIT),)
2211:         except (OSError, ValueError):
2212:             evidence = ()
2213:         return Settlement(proof["control_epoch"], evidence, browser_effect=browser_effect,
2214:                           browser_value_sha256=value_sha256,
2215:                           browser_documents=browser_documents, browser_tab_effect=tab_effect,
2216:                           browser_dialog=browser_dialog, browser_input_diagnostic=diagnostic,
2217:                           click_facts=click_facts)
2218: 
2219: 
2220: class _SessionExecutor:
2221:     """Serialize session work without making a stalled adapter an interpreter exit dependency."""
2222: 
2223:     def __init__(self, name):
2224:         self._jobs = SimpleQueue()
2225:         self._lock = Lock()
2226:         self._closed = False
2227:         self._started = False
2228:         self._thread = Thread(target=self._run, name=name, daemon=True)
2229: 
2230:     def submit(self, fn, /, *args, **kwargs):
2231:         with self._lock:
2232:             if self._closed:
2233:                 raise RuntimeError("session executor is shut down")
2234:             if not self._started:
2235:                 self._thread.start()
2236:                 self._started = True
2237:             future = Future()
2238:             self._jobs.put((future, partial(fn, *args, **kwargs)))
2239:             return future
2240: 
2241:     def _run(self):
2242:         while (job := self._jobs.get()) is not None:
2243:             future, call = job
2244:             if future.set_running_or_notify_cancel():
2245:                 try:
2246:                     result = call()
2247:                 except BaseException as error:
2248:                     future.set_exception(error)
2249:                 else:
2250:                     future.set_result(result)
2251:                     del result
2252:             del job, future, call
2253: 
2254:     def shutdown(self, wait=True):
2255:         with self._lock:
2256:             if not self._closed:
2257:                 self._closed = True
2258:                 self._jobs.put(None)
2259:         if wait and self._started:
2260:             self._thread.join(timeout=_SHUTDOWN_SECONDS)
2261: 
2262: 
2263: class SessionActor:
2264:     def __init__(self, principal, allocate, stopping, images, requests):
2265:         self.identity = uuid4().hex
2266:         self.principal, self.allocate, self.stopping = principal, allocate, stopping
2267:         self.images, self.requests = images, requests
2268:         self.pool = _SessionExecutor("standpoint-session")
2269:         self.capture_pool = None
2270:         self.capture_flight = None
2271:         self.startup_capture = None
2272:         # The actor registers the view. The coordinator decides abandonment and completion.
2273:         self.view_lock = Lock()
2274:         self.successor_view = None
2275:         self.pending_jobs = 0
2276:         self.replay_check = None
2277:         self.allocation = self.session = self.lease = self.observation = self.proposal = None
2278:         self.published_lease = None
2279:         self.prior_close_lease = None
2280:         self.proposals = {}
2281:         self.expired_proposals = set()
2282:         self.open_request_id = None
2283:         self.open_deadline = None
2284:         self.program_image = None
2285:         self.browser = None
2286:         self.text_sha256 = None
2287:         self.ready_views = False
2288:         # A bounded visual successor's OCR cutoff, scoped to that capture.
2289:         self._visual_ocr_by = None
2290:         self.closing = Event()
2291:         self.close_context = None
2292:         self.cleanup_grant = None
2293:         self.state = "OPENING"
2294:         self.cleanup_timed_out = False
2295:         self._defer_disposal = False
2296:         self.input_fenced = False
2297:         self.input_uncertain = False
2298:         self.authority_revoked = False
2299: 
2300:     def _retire_observation(self):
2301:         observed, self.observation = self.observation, None
2302:         if observed is not None:
2303:             observed.release()
2304: 
2305:     def snapshot(self):
2306:         # Session lists are status snapshots. Only a joined operation publishes a lease.
2307:         state = self.state
2308:         if self.cleanup_timed_out and state != "CLOSED":
2309:             state = "CLEANUP_UNPROVED"
2310:         elif self.closing.is_set() and state in {"AGENT", "HUMAN", "HOLD", "INPUT_UNCERTAIN"}:
2311:             state = "CLOSING"
2312:         elif state == "AGENT" and self.busy:
2313:             state = "BUSY"
2314:         return {"session_id": self.identity, "state": state}
2315: 
2316:     @property
2317:     def busy(self):
2318:         return self.pending_jobs != 0
2319: 
2320:     def admits(self, request):
2321:         lease = self.lease
2322:         op, context = request["op"], request["context"]
2323:         if op == WAIT_VERIFY:
2324:             proposal = self.proposals.get(request["args"]["proposal_id"])
2325:             return proposal is not None and context == proposal.context
2326:         if op == SESSION_CLOSE and self.close_context is not None:
2327:             return all(context[key] == value for key, value in self.close_context.items())
2328:         if op != SESSION_CLOSE and (self.closing.is_set() or self.state in {"CLOSED", "CLEANUP_UNPROVED"}):
2329:             return False
2330:         if lease is None:
2331:             return False
2332:         if lease.admits(request, self.principal):
2333:             return True
2334:         if op in {SESSION_RESUME, SESSION_CLOSE} and self._published_admits(request, lease):
2335:             return True
2336:         return op == SESSION_CLOSE and self._prior_close_admits(request, lease)
2337: 
2338:     def lease_refusal(self, request, *, check_guest=False):
2339:         if self.state == "CLOSED":
2340:             return _no_lease("session_closed")
2341:         if self.closing.is_set() or self.stopping.is_set() or self.state == "CLEANUP_UNPROVED":
2342:             return _no_lease("session_closing")
2343:         if self.state == "HUMAN":
2344:             return _no_lease("human_return_pending", "await_return")
2345:         if check_guest:
2346:             handle = getattr(self.allocation, "handle", None)
2347:             if isinstance(handle, PreparedVmHandle):
2348:                 guest = handle.launcher
2349:                 try:
2350:                     exited = _process_stat(guest.pid, guest.birth)[0] in {"Z", "X", "x"}
2351:                 except (FileNotFoundError, ProcessLookupError, ValueError):
2352:                     exited = True
2353:                 except OSError:
2354:                     exited = False
2355:                 if exited:
2356:                     return _no_lease("guest_vmm_exited")
2357:         lease = self.lease
2358:         epoch = request["context"].get("control_epoch")
2359:         if (lease is not None and lease == self.published_lease and self.state == "AGENT"
2360:                 and not (self.authority_revoked or self.input_fenced) and request["op"] != WAIT_VERIFY
2361:                 and wire.positive(epoch) and epoch < lease.control_epoch
2362:                 and replace(lease, control_epoch=epoch).admits(request, self.principal)):
2363:             return _no_lease("superseded_context", "observe", next_context=_context(lease))
2364:         return _no_lease("lease_unavailable")
2365: 
2366:     def _published_admits(self, request, lease):
2367:         # A settled async proposal can advance native custody before its new context is returned.
2368:         published = self.published_lease
2369:         return (published is not None and published.authority_epoch == lease.authority_epoch
2370:                 and published.admits(request, self.principal))
2371: 
2372:     def _prior_close_admits(self, request, lease):
2373:         prior = self.prior_close_lease
2374:         return (not self.authority_revoked and prior is not None and prior.control_epoch + 1 == lease.control_epoch
2375:                 and replace(prior, control_epoch=lease.control_epoch) == lease
2376:                 and prior.admits(request, self.principal))
2377: 
2378:     def _advance_control_lease(self, epoch):
2379:         if epoch != self.lease.control_epoch:
2380:             self.prior_close_lease = self.lease
2381:             self.lease = replace(self.lease, control_epoch=epoch)
2382: 
2383:     def request_close(self, request):
2384:         context = request["context"]
2385:         self.close_context = {key: context[key] for key in (*BOUND, "session_id")}
2386:         opaque = getattr(request, "opaque_claim", None)
2387:         if opaque is not None:
2388:             self.cleanup_grant = (opaque.scope, replace(opaque.context, targets=frozenset(), guest_extent=None,
2389:                                                         expires_ns=None, spent=True))
2390:         self.closing.set()
2391: 
2392:     def _status(self):
2393:         status = native_status(self.session)
2394:         require(isinstance(status, dict) and status.get("session") == self.session.id
2395:                 and status.get("host") == self.allocation.incarnation
2396:                 and wire.positive(status.get("control_epoch")), "foreign native status")
2397:         return status
2398: 
2399:     def _native_input_fence(self, status):
2400:         # ViewStatus supplies this witness only for an underlying AI holder.
2401:         # A bare "fenced" can instead mean takeover or lost custody.
2402:         return (self.input_fenced and (self.browser is not None or self.kind == "program")
2403:                 and status.get("holder") == "fenced" and status.get("input_fenced") is True)
2404: 
2405:     def _native_custody(self):
2406:         try:
2407:             status = self._status()
2408:         except (ValueError, OSError):
2409:             status = {}
2410:         holder = status.get("holder")
2411:         input_fence = self._native_input_fence(status)
2412:         transition = status.get("human_return")
2413:         if (holder in {"human", "fenced"} and not input_fence or isinstance(transition, dict)
2414:                 and wire.positive(transition.get("take_epoch"))
2415:                 and transition["take_epoch"] > self.lease.control_epoch):
2416:             self.authority_revoked = True
2417:         if self.authority_revoked or (holder != "ai" and not input_fence):
2418:             self._retire_observation()
2419:             self.state = "HUMAN" if holder == "human" else "HOLD"
2420:         return status
2421: 
2422:     def _live(self, *, read_only=False, follow_program_focus=False):
2423:         if self.closing.is_set() or self.stopping.is_set() or self.lease is None:
2424:             return False
2425:         status = self._native_custody()
2426:         holder_is_ai = status.get("holder") == "ai" and status.get("input_fenced", False) is False
2427:         if (follow_program_focus and self.kind == "program" and "program_windows" in status
2428:                 and holder_is_ai and not self.authority_revoked and not self.input_fenced
2429:                 and status["control_epoch"] > self.lease.control_epoch):
2430:             self._advance_control_lease(status["control_epoch"])
2431:         current_lease = holder_is_ai and status["control_epoch"] == self.lease.control_epoch
2432:         fenced_read = read_only and self.input_fenced and (holder_is_ai or self._native_input_fence(status))
2433:         if not self.authority_revoked and (current_lease or fenced_read):
2434:             if not self.input_fenced:
2435:                 self.state = "AGENT"
2436:             elif self.input_uncertain:
2437:                 self.state = "INPUT_UNCERTAIN"
2438:             return True
2439:         self._retire_observation()
2440:         if holder_is_ai:
2441:             self.state = "HOLD"
2442:         return False
2443: 
2444:     def _owns_fence(self, proposal):
2445:         return (self.input_fenced and self.lease is not None and proposal is not None and self.proposal is proposal
2446:                 and self.proposals.get(proposal.identity) is proposal and proposal.outcome is not None
2447:                 and self.lease.admits({"context": proposal.context}, self.principal)
2448:                 and proposal.metadata["control_epoch"] == self.lease.control_epoch
2449:                 and proposal.outcome.result.get("proposal_id") == proposal.identity
2450:                 and proposal.outcome.result.get("observation_id") == proposal.observation_id
2451:                 and proposal.outcome.result.get("decision_sha256") == proposal.supplied.sha256)
2452: 
2453:     def resume(self):
2454:         status = self._native_custody()
2455:         returned = status.get("human_return")
2456:         if (self.closing.is_set() or self.stopping.is_set() or status.get("holder") != "ai"
2457:                 or status.get("input_fenced", False) is not False or not isinstance(returned, dict)
2458:                 or not wire.positive(returned.get("take_epoch")) or not wire.positive(returned.get("control_epoch"))
2459:                 or returned["take_epoch"] <= self.lease.control_epoch
2460:                 or returned["take_epoch"] + 1 != returned["control_epoch"]
2461:                 or returned["control_epoch"] != status["control_epoch"]):
2462:             return _no_lease("human_return_unproved", "await_return")
2463:         if self.input_fenced:
2464:             if not self._owns_fence(self.proposal):
2465:                 return Outcome(False, "INPUT_UNCERTAIN")
2466:             delivery = self.proposal.outcome.result.get("delivery", {})
2467:             count = delivery.get("dispatch_count")
2468:             if type(count) is not int or (delivery.get("status"), count) not in (("delivered", 1), ("not_sent", 0)):
2469:                 return Outcome(False, "INPUT_UNCERTAIN")
2470:             # A take cannot occupy the epoch consumed by the original dispatch.
2471:             if (delivery["status"] == "delivered" and self.kind != "vm"
2472:                     and returned["take_epoch"] <= self.lease.control_epoch + 1):
2473:                 return _no_lease("human_return_unproved", "await_return")
2474:         verify_receiver = getattr(self.allocation, "verify_human_return", None)
2475:         if self.kind in {"program", "browser"} and verify_receiver is not None:
2476:             try:
2477:                 verify_receiver(status)
2478:             except (OSError, ValueError, KeyError, TypeError):
2479:                 return _no_lease("human_return_unproved", "await_return")
2480:             current = self._native_custody()
2481:             if (self.closing.is_set() or self.stopping.is_set() or current.get("holder") != "ai"
2482:                     or current.get("input_fenced", False) is not False or current.get("human_return") != returned
2483:                     or current.get("control_epoch") != returned["control_epoch"]):
2484:                 return _no_lease("human_return_unproved", "await_return")
2485:         self._retire_observation()
2486:         self.prior_close_lease = None
2487:         self.lease = replace(self.lease, control_epoch=status["control_epoch"],
2488:                              authority_epoch=self.lease.authority_epoch + 1)
2489:         self.authority_revoked = self.input_fenced = self.input_uncertain = False
2490:         self.state = "AGENT"
2491:         return Outcome(True, "OK", {**self.snapshot(), "state": self.state, "context": _context(self.lease)})
2492: 
2493:     def _verification(self, proposal, delivery, *, pending=False, **effect):
2494:         return verification_result(proposal.identity, proposal.observation_id, delivery, pending=pending, **effect)
2495: 
2496:     def _native_evidence(self, reply):
2497:         if reply is not None:
2498:             try:
2499:                 terminal = reply.get("terminal") if isinstance(reply, dict) else None
2500:                 if isinstance(terminal, dict) and "feedback" in terminal:
2501:                     # The passive V1 facts are private. Publish the receipt without them.
2502:                     reply = dict(reply, terminal={key: value for key, value in terminal.items()
2503:                                                   if key != "feedback"})
2504:                 return (self.images.publish(json_bytes(reply), "json", DESCRIPTION_LIMIT),)
2505:             except (OSError, ValueError):
2506:                 pass
2507:         return ()
2508: 
2509:     pending_verification = staticmethod(_pending_verification)
2510: 
2511:     def _native_digest(self, proposal, body):
2512:         original = proposal.metadata
2513:         frame = original["frame_id"]
2514:         if self.kind == "vm":
2515:             run = getattr(self.allocation, "run_id_native", None)
2516:             require(isinstance(run, str) and bool(run.strip()), "missing native VM run")
2517:             decision = proposal.supplied.decision
2518:             expected = {"run": run, "proposal_id": proposal.identity,
2519:                         "host": original["host"], "session": original["session"], "frame": frame,
2520:                         "target": original["guest"]["target"],
2521:                         "decision": dict(decision, observation=frame)}
2522:             require(body == expected, "foreign native VM proposal")
2523:             proposal_digest = getattr(sys.modules.get("standpoint.cli"), "_proposal_digest", _proposal_digest)
2524:             return proposal_digest(json_bytes(expected).decode(), "editor")
2525:         run = getattr(self.allocation, "run_id", None)
2526:         require(isinstance(run, str) and bool(run.strip()), "missing native run")
2527:         decision = proposal.native_decision or proposal.supplied.decision
2528:         action = decision["action"]
2529:         bound_save = (action["kind"] == "key" and (action["keysym"] or "").lower() == "ctrl+s"
2530:                       and getattr(self.allocation, "program_document", None) is not None)
2531:         if self.kind == "program" and (action["kind"] == "type" or bound_save):
2532:             target = "edit-" + original["frame_id"]
2533:             require(action["element_id"] in (None, target), "foreign issued editable")
2534:             action = dict(action, element_id=target)
2535:         expected = {"run": run, "proposal_id": proposal.identity,
2536:                     "host": original["host"], "session": original["session"], "frame": frame, "target": frame,
2537:                     "decision": dict(decision, observation=frame, action=action)}
2538:         if (self.kind == "program" and getattr(self.allocation, "program_documents", None) is not None
2539:                 and _save_as_enter_focus(proposal.window, decision)):
2540:             expected["focus_program"] = "main"
2541:         require(body == expected, "foreign native proposal")
2542:         return _proposal_digest(json_bytes(expected).decode(), "visual")
2543: 
2544:     @staticmethod
2545:     def _issued_frame(before, original):
2546:         return (isinstance(before, dict)
2547:                 and all(type(before.get(key)) is type(original[key]) and before[key] == original[key]
2548:                         for key in _FRAME_KEYS))
2549: 
2550:     def _issued_before(self, before, proposal):
2551:         original = proposal.metadata
2552:         if self.kind != "vm":
2553:             return self._issued_frame(before, original)
2554:         if not isinstance(before, dict):
2555:             return False
2556:         region = proposal.supplied.decision["expectation"]["region"]
2557:         box = [region[key] for key in ("x", "y", "w", "h")]
2558:         generation = original["guest"]["layout"]["generation"]
2559:         got_region = before.get("region")
2560:         return (isinstance(got_region, list) and len(got_region) == 4
2561:                 and all(type(a) is int and a == b for a, b in zip(got_region, box, strict=True))
2562:                 and type(before.get("generation")) is type(generation) and before["generation"] == generation
2563:                 and isinstance(before.get("sha256"), str) and wire.sha256(before["sha256"])
2564:                 and before["sha256"] == original.get("guest_prior_sha256"))
2565: 
```
