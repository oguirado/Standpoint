# standpoint/coordinator.py, lines 3092 to 3495, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/coordinator.py

```text
3092:     def _raster_effect(self, proposal, effect, epoch):
3093:         original = proposal.metadata
3094:         native_after = effect["after"]
3095:         region = proposal.supplied.decision["expectation"]["region"]
3096:         before, after = effect.get("before_region_sha256"), effect.get("after_region_sha256")
3097:         recapture = effect.get("recapture_region_sha256")
3098:         first = effect.get("after_region_frame_id")
3099:         kind = "browser-region-change" if self.browser is not None else "program-region-change"
3100:         action = proposal.supplied.decision["action"]
3101:         program_key = self.kind == "program" and action["kind"] == "key_visible"
3102:         browser_bound = (self.browser is not None and effect.get("semantic_readback") == "cdp"
3103:                          and proposal.document_id is not None
3104:                          and effect.get("before_document_id") == effect.get("after_document_id") == proposal.document_id)
3105:         browser_focus = browser_bound and action["kind"] == "click_at"
3106:         browser_text = (browser_bound and action["kind"] == "type_visible"
3107:                         and wire.sha256(effect.get("field_value_sha256")))
3108:         caret = effect.get("caret")
3109:         box = tuple(region[key] for key in _REGION_KEYS)
3110:         if not (effect.get("kind") == kind and effect.get("region_changed") is True
3111:                 and effect.get("region") == region and wire.sha256(before) and wire.sha256(after)
3112:                 and before == proposal.crop_sha256 and before != after and before != recapture
3113:                 and (after == recapture or caret is not None and wire.sha256(recapture))
3114:                 and isinstance(first, str) and first and first not in {original["frame_id"], native_after["frame_id"]}):
3115:             return None
3116:         joined = effect.get("receiver_successor")
3117:         if joined is not None:
3118:             # The native join reads the point actually dispatched (a mark_id resolves
3119:             # into native_decision) and exists only on the AT-SPI readback route.
3120:             dispatched = (getattr(proposal, "native_decision", None) or proposal.supplied.decision)["action"]
3121:             if not (effect.get("semantic_readback") == "atspi" and effect.get("ax_fallback") is None
3122:                     and self._receiver_successor(dispatched, box, original, joined)):
3123:                 return None
3124:         if caret is not None:
3125:             if not isinstance(caret, dict):
3126:                 return None
3127:             mask = caret.get("box")
3128:             if not ((program_key or browser_focus or browser_text) and box_in_bounds(mask, box[2], box[3])
3129:                     and mask[2] <= min(16, mask[3]) and mask[3] <= 40
3130:                     and wire.sha256(caret.get("content_sha256"))):
3131:                 return None
3132: 
3133:         # A caret may change phase after native settlement in a single phase.
3134:         retry_until = time.monotonic() + 0.9 if (program_key or browser_focus or browser_text) and caret is None else None
3135:         previous = native_after
3136:         while True:
3137:             with _dispatch_span("discarded_capture", enabled=self.kind == "program"):
3138:                 frame = self.session.capture()
3139:             meta = None
3140:             try:
3141:                 meta, rgb, _ = describe_native_frame(frame)
3142:                 if not self._follows(meta, original, previous, epoch):
3143:                     return None
3144:                 actual = crop_sha256(rgb, meta["width"], box)
3145:                 matches = actual != before and (actual == recapture or caret is not None
3146:                           and _caret_content_sha256(rgb, meta["width"], box, mask) == caret["content_sha256"])
3147:                 if self.browser is not None and (matches or retry_until is not None):
3148:                     document, _ = self.browser.observe(meta)
3149:                     if (effect.get("before_document_id"), effect.get("after_document_id")) != (
3150:                             proposal.document_id, document):
3151:                         return None
3152:                 if matches:
3153:                     if self.browser is None:
3154:                         read = (partial(program_window, project=_program_window)
3155:                                 if self.kind == "program" else _program_window)
3156:                         current = self._retry_program_read(
3157:                             partial(read, self.session, self.allocation.binding["binding"], meta))
3158:                         if proposal.window is None or not _same_drawable(proposal.window, current):
3159:                             return None
3160:                     return _EffectProof("program-region-change", action["kind"], str(original["xid"]),
3161:                                         original["frame_id"], meta["frame_id"], region=box,
3162:                                         value_sha256=effect["field_value_sha256"] if browser_text else None,
3163:                                         region_before_sha256=before, region_after_sha256=actual)
3164:                 previous = meta
3165:             finally:
3166:                 cancel_native_frame(self.session, frame, meta)
3167:                 del frame
3168:             if retry_until is None or time.monotonic() >= retry_until or not self._current_authority(epoch):
3169:                 return None
3170:             time.sleep(0.05)
3171: 
3172:     def _startup_dialog_effect(self, proposal, effect):
3173:         """Follow the resident's join of a closed startup dialog to the primary behind it."""
3174:         original, window, after = proposal.metadata, proposal.window, effect["after"]
3175:         keys = ("xid", "pid", "start_time")
3176:         dialog, root, successor = (tuple(effect[name][key] for key in keys)
3177:                                    for name in ("dialog", "root", "successor"))
3178:         epoch = after["control_epoch"]
3179:         if not (window is not None and dialog == window.drawable == tuple(original[key] for key in keys)
3180:                 and root[0] == window.main and successor[1:] == root[1:] and successor[0] != dialog[0]
3181:                 and successor == tuple(after[key] for key in keys)
3182:                 and all(after[key] == original[key] for key in ("host", "session"))
3183:                 and after["frame_id"] != original["frame_id"] and after["sequence"] > original["sequence"]
3184:                 # The input and the lost dialog each advance the native epoch.
3185:                 and wire.positive(epoch) and epoch > original["control_epoch"] + 1
3186:                 and self._current_authority(epoch)):
3187:             return None
3188:         with _dispatch_span("discarded_capture"):
3189:             frame = self.session.capture()
3190:         meta = None
3191:         try:
3192:             meta, _, _ = describe_native_frame(frame)
3193:             current = self._retry_program_read(
3194:                 partial(program_window, self.session, self.allocation.binding["binding"], meta, project=_program_window))
3195:             # The primary may still lay itself out. Its identity, order and epoch may not change.
3196:             layout = {key: meta[key] for key in ("geometry_epoch", "width", "height")}
3197:             if (self._follows(meta, after | layout, after, epoch)
3198:                     and current is not None and not current.dialog and current.drawable == successor
3199:                     and self._current_authority(epoch)):
3200:                 return _EffectProof("program-startup-dialog-closed", proposal.supplied.decision["action"]["kind"],
3201:                                     str(original["xid"]), original["frame_id"], meta["frame_id"])
3202:             return None
3203:         finally:
3204:             cancel_native_frame(self.session, frame, meta)
3205:             del frame
3206: 
3207:     def _browser_settlement(self, proposal, settled, wants_view):
3208:         original = proposal.metadata
3209:         epoch = original["control_epoch"] + 1
3210:         if not wire.positive(settled.control_epoch) or settled.control_epoch != epoch:
3211:             return self._verification(proposal, delivery_evidence(None)), None
3212:         delivery = {"status": "delivered", "dispatch_count": 1}
3213:         if settled.browser_input_diagnostic is not None:
3214:             delivery["reason"] = settled.browser_input_diagnostic
3215:         frame = after = retained = None
3216:         proof = None
3217:         try:
3218:             try:
3219:                 if settled.browser_effect is not None and self._current_authority(epoch):
3220:                     expires_ns = observation_expiry(proposal.scale or _request_scale())
3221:                     cutoff = time.monotonic() + observation_remaining_ns(expires_ns) / 1e9
3222:                     documents = settled.browser_documents
3223:                     # A live successor page can still be loading when the
3224:                     # resident proves the navigation. Recapture it within a
3225:                     # bounded window instead of losing the proved outcome.
3226:                     until = time.monotonic() + (_SUCCESSOR_RECAPTURE_S if documents is not None else 0)
3227:                     while True:
3228:                         try:
3229:                             begin_ns = _shadow_clock()
3230:                             frame = self.session.capture()
3231:                             after, rgb, description = describe_native_frame(frame)
3232:                             # Copy the private observer's crop from this same raw successor.
3233:                             _shadow_sample(proposal, after, rgb, begin_ns, cutoff=cutoff)
3234:                             del rgb
3235:                             if (documents is not None or settled.browser_dialog is not None
3236:                                     or settled.browser_value_sha256 is not None):
3237:                                 after_id, targets = self.browser.observe(after)
3238:                             break
3239:                         except ValueError as error:
3240:                             # A revoked, closing or stopping session ends the
3241:                             # window at once. The finally block retires the frame.
3242:                             if (getattr(error, "code", None) != "rotated_document" or time.monotonic() >= until
3243:                                     or not self._current_authority(epoch)):
3244:                                 raise
3245:                             if frame is not None:
3246:                                 cancel_native_frame(self.session, frame, after)
3247:                             frame = after = None
3248:                             time.sleep(0.05)
3249:                             if not self._current_authority(epoch):
3250:                                 raise
3251:                     if documents is not None:
3252:                         # The resident proved the navigation away from the
3253:                         # observed document. A live page can keep changing its
3254:                         # successor after load (a redirect rewriting its URL),
3255:                         # so a click or key reports the current successor page.
3256:                         later = settled.browser_tab_effect is None and after_id != documents[0]
3257:                         require(documents[0] == proposal.document_id and documents[0] != documents[1]
3258:                                 and (after_id == documents[1] or later), "foreign Chrome successor")
3259:                     if settled.browser_dialog is not None:
3260:                         require(after_id == proposal.document_id and self.browser.modal and len(targets) == 1
3261:                                 and targets[0]["name"] == settled.browser_dialog, "foreign Chrome dialog")
3262:                     if settled.browser_value_sha256 is not None:
3263:                         require(after_id == proposal.document_id, "foreign Chrome field document")
3264:                     if self._follows(after, original, original, epoch) and self._current_authority(epoch):
3265:                         kind, target = settled.browser_effect
3266:                         action = proposal.supplied.decision["action"]
3267:                         performed = ("key" if settled.browser_tab_effect else clipboard_action(action)
3268:                                      or action["kind"].removesuffix("_visible"))
3269:                         proof = _EffectProof(kind, performed, target, original["frame_id"], after["frame_id"],
3270:                                              value_sha256=settled.browser_value_sha256)
3271:             except (OSError, ValueError, KeyError, TypeError) as error:
3272:                 failure = _observe_failure(error)
3273:                 if failure.code in {"REFUSED", "STALE_FRAME"}:
3274:                     delivery.setdefault("reason", failure.error_detail["reason"])
3275:             result = self._verification(proposal, delivery, proof=proof)
3276:             if result["status"] == "settled":
3277:                 if settled.browser_tab_effect:
3278:                     result["effect"]["tab_change"] = settled.browser_tab_effect
3279:                 if wants_view and result["effect"]["kind"] in {"structured-field-focus", "structured-field-value"}:
3280:                     retained = BrowserSettlementFrame(self.session, frame, after, description,
3281:                                                       proposal.document_id, expires_ns)
3282:             return result, retained
3283:         finally:
3284:             if frame is not None and retained is None:
3285:                 cancel_native_frame(self.session, frame, after)
3286: 
3287:     def _raster_ack(self, action, ack):
3288:         kind = action["kind"]
3289:         native, strokes, events = (ack.get(key) for key in ("native", "strokes", "events"))
3290:         if type(strokes) is not int or type(events) is not int:
3291:             return False
3292:         if native == "checked_cdp":
3293:             return (self.browser is not None and kind == "type_visible"
3294:                     and (not action["text"].isascii() or "\t" in action["text"])
3295:                     and strokes == 0 and events == 1)
3296:         if native != "checked_xtest":
3297:             return False
3298:         if kind in POINTER_ACTIONS:
3299:             # Native XTEST moves once, emits press/release pairs and walks drag in 8 px steps.
3300:             expected = 3
3301:             if kind == "drag":
3302:                 start, end = action["from"], action["to"]
3303:                 distance = max(abs(start[axis] - end[axis]) for axis in ("x", "y"))
3304:                 expected += (distance + 7) // 8
3305:             elif kind == "scroll":
3306:                 expected = 1 + 2 * (abs(action["dx"]) + abs(action["dy"]))
3307:             elif kind == "double_click":
3308:                 expected = 5
3309:             return strokes == 0 and events == expected and ack.get("buttons_released") is True
3310:         if kind == "click_at":
3311:             return strokes == 0 and events == 3
3312:         if kind == "key_visible":
3313:             return strokes == 1 and events == 2 * len(action["keysym"].split("+"))
3314:         text = action["text"]
3315:         if (not text.isascii() or "\t" in text) and ack.get("selection_cleared") is True:
3316:             return strokes == 1 and events == 4
3317:         return strokes == len(text) and 2 * strokes <= events <= 4 * strokes and events % 2 == 0
3318: 
3319:     def _program_clipboard_settlement(self, proposal, settled, terminal, kind):
3320:         original = proposal.metadata
3321:         epoch = original["control_epoch"] + 1
3322:         before, ack = terminal.get("before"), terminal.get("ack")
3323:         joined = (terminal["dispatch_count"] == 1 and self._issued_frame(before, original)
3324:                   and isinstance(ack, dict) and ack.get("frame_id") == original["frame_id"]
3325:                   and wire.positive(ack.get("control_epoch")) and ack["control_epoch"] == epoch
3326:                   and type(ack.get("strokes")) is int and wire.sha256(ack.get("clipboard_sha256"))
3327:                   and wire.positive(ack.get("clipboard_generation")))
3328:         if joined and kind == "copy":
3329:             joined = (ack.get("native") == "checked_private_clipboard" and ack.get("strokes") == 0
3330:                       and ack["clipboard_generation"] == epoch)
3331:         if joined and kind == "paste":
3332:             joined = (ack.get("native") == "checked_xtest" and ack.get("strokes") == 1
3333:                       and ack.get("selection_cleared") is True and ack["clipboard_generation"] < epoch)
3334:         delivery = delivery_evidence(terminal, joined=joined)
3335:         proof = frame = after = value = None
3336:         effect = terminal.get("effect") or {}
3337:         effect_kind = CLIPBOARD_EFFECTS[kind]
3338:         try:
3339:             if (joined and terminal["status"] == "settled" and settled.control_epoch == epoch
3340:                     and effect.get("kind") == effect_kind and effect.get("sha256") == ack["clipboard_sha256"]
3341:                     and self._current_authority(epoch)):
3342:                 if kind == "copy":
3343:                     edit = settled.issued_editable or {}
3344:                     selection = edit.get("selection")
3345:                     if (edit.get("focused") is True and selection and effect.get("generation") == epoch
3346:                             and sha256(edit["text"][slice(*selection)].encode()).hexdigest() == effect["sha256"]):
3347:                         frame = self.session.capture()
3348:                         after, _, _ = describe_native_frame(frame)
3349:                         value = effect["sha256"]
3350:                 else:
3351:                     after = effect.get("after")
3352:                     value = effect.get("value_sha256")
3353:                 if (self._follows(after, original, original, epoch) and wire.sha256(value)
3354:                         and self._current_authority(epoch)):
3355:                     proof = _EffectProof(effect_kind, kind, str(original["xid"]), original["frame_id"],
3356:                                          after["frame_id"], value_sha256=value)
3357:         except (OSError, ValueError, KeyError, TypeError):
3358:             proof = None
3359:         finally:
3360:             if frame is not None:
3361:                 cancel_native_frame(self.session, frame, after)
3362:         result = self._verification(proposal, delivery, proof=proof)
3363:         if delivery["status"] == "delivered" and result["status"] != "settled":
3364:             result["status"] = "unproved"
3365:         return result
3366: 
3367:     def _settlement(self, proposal, settled, exit_wake=None):
3368:         require(isinstance(settled, Settlement), "invalid surface settlement")
3369:         original = proposal.metadata
3370:         terminal = self._terminal(proposal, settled)
3371:         epoch = original["control_epoch"]
3372:         action = proposal.supplied.decision["action"]
3373:         if self.kind == "program" and (clipboard := clipboard_action(action)):
3374:             return self._program_clipboard_settlement(proposal, settled, terminal, clipboard)
3375:         native_action = settled.native_body["decision"]["action"]
3376:         controls = settled.program_controls
3377:         filename_edit = (self.kind == "program" and action["kind"] == "type"
3378:                          and native_action["kind"] == "type_visible")
3379:         raster = native_action["kind"] in RASTER_ACTIONS and not filename_edit
3380:         keysym = (action["keysym"] or "").lower()
3381:         modal = self.kind == "program" and controls is not None and controls.dialog and keysym in {"return", "escape"}
3382:         edit_unproved = (self.kind == "program" and action["kind"] == "type"
3383:                          and terminal["status"] == "unknown" and terminal.get("reason") == "ax_edit_unproved")
3384:         check_ack = (terminal["status"] == "settled" or modal or edit_unproved
3385:                      or (raster or filename_edit) and terminal["status"] == "unproved"
3386:                      or self.kind == "program" and window_receipt(terminal, action))
3387:         if not check_ack or terminal["dispatch_count"] != 1:
3388:             return self._verification(proposal, delivery_evidence(terminal))
3389:         before, ack = terminal.get("before"), terminal.get("ack")
3390:         joined = (self._issued_frame(before, original) and isinstance(ack, dict)
3391:                   and ack.get("frame_id") == original["frame_id"]
3392:                   and wire.positive(ack.get("control_epoch")) and ack["control_epoch"] == epoch + 1
3393:                   and (self._raster_ack(native_action, ack) if raster or filename_edit else
3394:                        ack.get("native") == "checked_xtest" and type(ack.get("strokes")) is int
3395:                        and ack["strokes"] == _visual_strokes(native_action)))
3396:         delivery = delivery_evidence(terminal, joined=joined)
3397:         if edit_unproved:
3398:             # The checked input ACK precedes the AX poll. Its timeout proves
3399:             # neither an edit nor a fresh grant, even when delivery is known.
3400:             if joined:
3401:                 delivery["status"] = "delivered"
3402:             return self._verification(proposal, delivery)
3403:         if terminal["status"] == "unproved" and not filename_edit:
3404:             return self._verification(proposal, delivery)
3405:         if modal:
3406:             if joined and settled.control_epoch == epoch + 1:
3407:                 # The joined ACK proves input delivery even if the native terminal lost the drawable.
3408:                 delivery["status"] = "delivered"
3409:                 # The native epoch advances at delivery and again when the main drawable vanishes.
3410:                 closed_epoch = epoch + 2
3411:                 expected_exit = int(keysym == "escape")
3412:                 readback = self.allocation.program_readback
3413:                 deadline = time.monotonic() + 1
3414:                 while not (self.closing.is_set() or self.stopping.is_set() or self.authority_revoked):
3415:                     status = self._status()
3416:                     if status["control_epoch"] == closed_epoch:
3417:                         native_closed = (terminal["status"] == "settled" and status["holder"] == "ai"
3418:                                          or terminal.get("reason") in {"stale_process", "stale_target", "unjoined_effect"}
3419:                                          and status["holder"] == "fenced" and status.get("input_fenced") is True)
3420:                         if not native_closed:
3421:                             break
3422:                         exit_code = readback.exit_status(proposal.window)
3423:                         if exit_code is not None:
3424:                             if (exit_code == expected_exit and self._status() == status and not (
3425:                                     self.closing.is_set() or self.stopping.is_set() or self.authority_revoked)):
3426:                                 proof = _EffectProof("program-modal-closed", "key", controls.window,
3427:                                                      original["frame_id"], None, closed_epoch, expected_exit)
3428:                                 delivery.pop("reason", None)
3429:                                 return self._verification(proposal, delivery, proof=proof)
3430:                             break
3431:                     elif status["control_epoch"] != epoch + 1 or status["holder"] not in {"ai", "fenced"}:
3432:                         break
3433:                     remaining = deadline - time.monotonic()
3434:                     if remaining <= 0:
3435:                         break
3436:                     delay = min(0.025, remaining)
3437:                     if exit_wake is None:
3438:                         time.sleep(delay)
3439:                     elif exit_wake.poll(max(1, int(delay * 1000))):
3440:                         # A pidfd stays readable after exit. Probe once and resume the fallback cadence.
3441:                         exit_wake = None
3442:                     if time.monotonic() >= deadline:
3443:                         break
3444:             return self._verification(proposal, delivery)
3445:         native_effect = terminal.get("effect") or {}
3446:         native_after = native_effect.get("after")
3447:         if raster and self.kind == "program" and (successor := startup_successor(terminal)) is not None:
3448:             proof = None
3449:             if joined and settled.control_epoch == successor.get("control_epoch"):
3450:                 try:
3451:                     proof = self._startup_dialog_effect(proposal, native_effect)
3452:                 except (OSError, ValueError, KeyError, TypeError, ParentDeadline):
3453:                     proof = None
3454:             return self._verification(proposal, delivery, proof=proof)
3455:         bound_click = self.kind == "program" and settled.program_target is not None
3456:         if not joined or not (filename_edit or bound_click and native_after is None
3457:                               or self._follows(native_after, original, original, epoch + 1)):
3458:             return self._verification(proposal, delivery)
3459:         region_changed = (native_after is not None and native_effect.get("region_changed") is True
3460:                           and native_after["sha256"] != original["sha256"])
3461:         proof, goal, readback_reason = None, "not_evaluated", None
3462:         try:
3463:             if settled.control_epoch == epoch + 1 and self._current_authority(epoch + 1):
3464:                 if filename_edit:
3465:                     readback_reason = "independent_effect_unproved"
3466:                     if controls is not None:
3467:                         proof = self._save_as_insert_effect(proposal, settled, epoch + 1)
3468:                         if proof is not None:
3469:                             readback_reason = None
3470:                 elif raster:
3471:                     proof = self._raster_effect(proposal, native_effect, epoch + 1)
3472:                 elif self.kind == "program" and action["kind"] == "type":
3473:                     proof, readback_reason = self._program_insert_effect(proposal, settled, native_effect, epoch + 1)
3474:                 else:
3475:                     proof, goal = self._independent_effect(proposal, settled, native_effect, epoch + 1)
3476:                 if proof is not None and not self._current_authority(epoch + 1):
3477:                     proof, goal = None, "not_evaluated"
3478:         except (OSError, ValueError, KeyError, TypeError, AttributeError, ParentDeadline):
3479:             proof, goal = None, "not_evaluated"
3480:         result = self._verification(proposal, delivery, proof=proof, goal=goal,
3481:                                     region_changed=region_changed and not (raster or filename_edit))
3482:         if readback_reason is not None:
3483:             result["status"] = "unproved"
3484:             if readback_reason != "independent_effect_unproved":
3485:                 result["delivery"]["reason"] = readback_reason
3486:         if proof is not None and raster and self.kind == "program":
3487:             fallback = native_effect.get("ax_fallback")
3488:             if fallback in ("ax_deadline", "ax_tree_incomplete", "ax_spreadsheet_editor_unavailable",
3489:                             "ax_spreadsheet_focus_transition"):
3490:                 result["effect"]["ax_fallback"] = fallback
3491:         return result
3492: 
3493:     def _open_vm(self, request):
3494:         return self.allocation.open()
3495: 
```
