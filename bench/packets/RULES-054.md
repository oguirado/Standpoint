# standpoint/coordinator.py, lines 4040 to 4575, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/coordinator.py

```text
4040:     def _observe(self, request, retained=None):
4041:         # Release the previous ordinary credit before capture, leaving room for native readers.
4042:         self._retire_observation()
4043:         if self.startup_capture is not None and not self.startup_capture.done():
4044:             return _hold("observe", "capture_unavailable", "observe", retry_after_ms=50)
4045:         deadline = getattr(request, "view_deadline", None)
4046:         if deadline is None and self.browser is not None:
4047:             deadline = getattr(request, "deadline", None)
4048:         # The view deadline selects the capture route. A Program's children inherit
4049:         # the parent allowance on either route.
4050:         program_deadline = self._program_allowance(request, deadline) if self.kind == "program" else None
4051:         publish_deadline = deadline if program_deadline is None else program_deadline
4052:         trace = _dispatch_trace.get() if self.kind == "program" and retained is None else None
4053:         capture_spans = []
4054:         if retained is not None:
4055:             frame = retained.take()
4056:         else:
4057:             native_capture = self.session.capture
4058:             if self.kind == "program":
4059:                 native_capture = partial(bounded_child, native_capture, program_deadline)
4060: 
4061:             def capture():
4062:                 if trace is None:
4063:                     return native_capture()
4064:                 with _dispatch_span("discarded_capture", spans=capture_spans):
4065:                     return native_capture()
4066: 
4067:             if deadline is not None:
4068:                 frame = self._capture_view(request, capture, capture_spans=capture_spans)
4069:             else:
4070:                 frame = None
4071:                 try:
4072:                     frame = capture()
4073:                 except ParentDeadline:
4074:                     # The child refused or stopped at the parent allowance. It left no
4075:                     # frame, and the traced span is attributed as a discarded capture.
4076:                     pass
4077:                 finally:
4078:                     if frame is None and trace is not None:
4079:                         trace.extend(capture_spans)
4080:         if frame is None:
4081:             return _hold("observe", "capture_unavailable", "observe", retry_after_ms=50)
4082:         metadata = None
4083:         try:
4084:             if retained is None:
4085:                 metadata, _, description = describe_native_frame(frame)
4086:             else:
4087:                 metadata, description = retained.metadata, retained.description
4088:             require((metadata["host"], metadata["session"]) == (self.lease.incarnation, self.session.id)
4089:                     and (self.input_fenced or metadata["control_epoch"] == self.lease.control_epoch),
4090:                     "foreign native frame")
4091:             window = None
4092:             binding = getattr(self.allocation, "binding", None)
4093:             include = request["args"].get("include")
4094:             compact = isinstance(request, _FacadeRequest) or self.ready_views
4095:             if compact and include is None:
4096:                 include = ()
4097:             browser_input = not self.input_fenced and (compact or include is None or "targets" in include)
4098:             identity = uuid4().hex
4099:             can_execute = callable(getattr(self.allocation, "execute_decision", None)) and not self.input_fenced
4100:             browser_raster = (browser_input and self.kind == "browser"
4101:                               and binding is not None and callable(getattr(self.allocation, "execute_raster", None)))
4102:             windows = None
4103:             if binding is not None and self.kind == "program":
4104:                 status = self._status()
4105:                 window = self._retry_program_read(
4106:                     lambda: program_window(self.session, binding["binding"], metadata, status,
4107:                                            project=_program_window),
4108:                     deadline=publish_deadline,
4109:                 )
4110:                 if "program_windows" in status:
4111:                     windows = status["program_windows"]["windows"]
4112:             elif binding is not None and browser_raster and self.browser is None:
4113:                 window = self._retry_program_read(
4114:                     lambda: _program_window(self.session, binding["binding"], metadata),
4115:                     deadline=publish_deadline,
4116:                 )
4117:             # A Program's raster grant follows its frame witness on every target-bearing include.
4118:             program_input = compact or include is None or "targets" in include
4119:             raster = ((compact or self.kind == "program" and program_input) and window is not None
4120:                       and (can_execute or browser_raster))
4121:             targets = ()
4122:             document_id = None
4123:             source = "none"
4124:             limitations = []
4125:             browser_tabs = None
4126:             browser_modal = False
4127:             first_paint_pending = False
4128:             paint_pending = False
4129:             document = getattr(self.allocation, "program_document", None)
4130:             readback = getattr(self.allocation, "program_readback", None)
4131: 
4132:             def can_save(text):
4133:                 try:
4134:                     _save_delta(document, text)
4135:                 except ProgramActionRefused:
4136:                     return False
4137:                 return True
4138: 
4139:             save_offer = can_save if can_execute and document is not None and document.matches(window) else None
4140:             if self.browser is not None:
4141:                 try:
4142:                     document_id, targets = self.browser.observe(metadata)
4143:                     if retained is not None:
4144:                         require(self.browser.handoff and document_id == retained.document_id,
4145:                                 "Chrome settlement frame cannot be reused")
4146:                     browser_tabs = getattr(self.browser, "tabs", None)
4147:                     browser_modal = getattr(self.browser, "modal", False)
4148:                     first_paint_pending = getattr(self.browser, "first_paint_pending", False)
4149:                     paint_pending = getattr(self.browser, "paint_pending", False)
4150:                     if browser_modal:
4151:                         limitations.append("js_dialog_open")
4152:                     if getattr(self.browser, "download_blocked", False) is True:
4153:                         limitations.append("download_unproved")
4154:                     source = "cdp"
4155:                 except ValueError as error:
4156:                     if retained is not None:
4157:                         raise
4158:                     code = getattr(error, "code", None)
4159:                     if code in {"snapshot_limit", "invalid_snapshot"}:
4160:                         limitations.append(code)
4161:                     elif not self.input_fenced or code != "delivery_uncertain":
4162:                         raise
4163:                 can_execute = browser_input and any(target["actions"] for target in targets)
4164:                 if browser_raster:
4165:                     raster = (not browser_modal and document_id is not None and all(
4166:                         binding["binding"][key] == metadata[key] for key in ("xid", "pid", "start_time")))
4167:                     raster = raster and (browser_tabs is None or browser_tabs["tab_selected"])
4168:             controls = None
4169:             projection_frame = frame
4170:             if self.kind == "program" and callable(getattr(frame, "program_editable", None)):
4171:                 # Projection reads AX through the parent allowance and retries transient viewer contention.
4172:                 projection_frame = _BoundedProgramProjection(frame, program_deadline, retry=self._retry_program_read)
4173:             if readback is not None and window is not None and can_execute:
4174:                 read_ax = getattr(projection_frame, "program_editable", None)
4175:                 try:
4176:                     witness = read_ax() if callable(read_ax) else None
4177:                     native_ax = json.loads(witness) if witness is not None else {}
4178:                 except (OSError, ValueError, TypeError):
4179:                     native_ax = {}
4180:                 # The native frame has already scoped this read. A second tree walk can
4181:                 # make Calc enumerate the virtual sheet and block the following proposal.
4182:                 scoped_ax = (isinstance(native_ax, dict) and native_ax.get("frame_id") == metadata["frame_id"]
4183:                              and native_ax.get("ax_scope") in ("spreadsheet", "window"))
4184:                 documents = getattr(self.allocation, "program_documents", None)
4185:                 chooser = documents is not None and _save_as_window(window)
4186:                 if scoped_ax:
4187:                     # Projection immediately follows the scoped read on this publication.
4188:                     projection_frame = _ScopedProgramProjection(frame, witness)
4189:                 if not scoped_ax or chooser:
4190:                     scale = getattr(request, "scale", None)
4191:                     if scale is None and program_deadline is None:
4192:                         controls = readback.read(window)
4193:                     else:
4194:                         read_deadline = time.monotonic() + (3 if scale is None else 5 * scale)
4195:                         if program_deadline is not None:
4196:                             read_deadline = min(program_deadline, read_deadline)
4197:                         controls = readback.read(window, deadline=read_deadline)
4198:                 if chooser and controls is not None and program_input:
4199:                     width, height, frame_id = (metadata[k] for k in ("width", "height", "frame_id"))
4200:                     if controls.entry is not None and box_in_bounds(controls.entry_box, width, height):
4201:                         focused = _focused_filename(controls) is not None
4202:                         raster_input = native_ax.get("raster_input") if isinstance(native_ax, dict) else None
4203:                         can_type = (focused and isinstance(native_ax, dict) and native_ax.get("frame_id") == frame_id
4204:                                     and program_ax_state(native_ax).get("ax_readiness") == "ready"
4205:                                     and isinstance(raster_input, dict) and raster_input.get("text") is True)
4206:                         targets = (public_target("edit-" + frame_id, "textbox", controls.entry[1], controls.entry_box,
4207:                                                  enabled=True, focused=focused, editable=True, source="atspi",
4208:                                                  actions=["type"] if can_type else []),)
4209:                     if controls.folder == documents.path.parent and box_in_bounds(controls.documents_box, width, height):
4210:                         targets += (public_target("documents-" + frame_id, "row", documents.path.name,
4211:                                                   controls.documents_box, enabled=True, focused=False,
4212:                                                   editable=False, source="atspi", actions=[]),)
4213: 
4214:             def click_filter(target):
4215:                 if controls is None:
4216:                     return "control_readback_unavailable"
4217:                 return controls.click_refusal(target, calculator=readback.calculator) or True
4218: 
4219:             retained_targets = []
4220:             click_refusals = {}
4221:             target_pages = [] if self.kind in {"browser", "program"} and not self.input_fenced else None
4222:             raster_actions = set()
4223:             ocr_deadline = getattr(request, "deadline", deadline)
4224:             ocr_by = getattr(self, "_visual_ocr_by", None)
4225:             if ocr_by is not None:
4226:                 ocr_deadline = ocr_by if ocr_deadline is None else min(ocr_deadline, ocr_by)
4227:             program_image = getattr(self, "program_image", None)
4228:             program_editor = (
4229:                 self.kind == "program" and window is not None and not window.dialog
4230:                 and program_image is not None and Path(program_image["path"]).name == "gedit"
4231:             )
4232:             clipboard = ((self.kind == "program" and can_execute and program_input)
4233:                          or (browser_input and getattr(self.browser, "clipboard_receiver", False)
4234:                              and (compact or include is None or "targets" in include)))
4235:             result = public_observation(_context(self.lease), identity, metadata, projection_frame, self.images,
4236:                                         kind=self.kind, modal=browser_modal or (window is not None and window.dialog),
4237:                                         include=include, input_available=can_execute,
4238:                                         targets=targets, source=source, limitations=limitations,
4239:                                         first_paint_pending=first_paint_pending, visual_pending=paint_pending,
4240:                                         program_editor=program_editor,
4241:                                         program_save=save_offer, compact=compact,
4242:                                         calculator=readback is not None and readback.calculator,
4243:                                         raster=raster and callable(getattr(frame, "resolve_mark", None)),
4244:                                         retained_targets=retained_targets, retained_raster_actions=raster_actions,
4245:                                         click_filter=click_filter, windows=windows,
4246:                                         window_input=can_execute and window is not None,
4247:                                         ocr_languages=request["args"].get("ocr_languages"),
4248:                                         ocr_expires_ns=None if ocr_deadline is None else int(ocr_deadline * 1e9),
4249:                                         visual_lane=True,
4250:                                         text_receiver=getattr(self.browser, "text_receiver", None),
4251:                                         clipboard=clipboard, target_pages=target_pages,
4252:                                         retained_click_refusals=click_refusals)
4253:             if browser_modal and "key" in result["capabilities"]["actions"]:
4254:                 result["capabilities"]["effects"] = ["structured-modal-closed"]
4255:             if browser_tabs is not None:
4256:                 result["tabs"] = compact_browser_tabs(browser_tabs["tabs"])
4257:                 if browser_input:
4258:                     caps = result["capabilities"]
4259:                     shortcuts = browser_tabs["tab_shortcuts"]
4260:                     caps["tab_shortcuts"] = shortcuts
4261:                     caps["tab_url"] = browser_tabs["tab_url"]
4262:                     actions = set(caps["actions"])
4263:                     if shortcuts:
4264:                         actions.add("key_visible")
4265:                     if caps["tab_url"]:
4266:                         actions.add("type_visible")
4267:                     if shortcuts or caps["tab_url"]:
4268:                         caps["input"] = True
4269:                         caps["actions"] = sorted(actions)
4270:                         if "structured-document-change" not in caps["effects"]:
4271:                             caps["effects"].append("structured-document-change")
4272:                         if "input_unavailable" in result["limitations"]:
4273:                             result["limitations"].remove("input_unavailable")
4274:             if (self.kind == "program" and window is not None and raster_actions & {"click_at", "key_visible"}
4275:                     and (startup := status.get("program_windows", {}).get("startup_dialog"))
4276:                     and startup == dict(zip(("xid", "pid", "start_time"), window.drawable, strict=True))):
4277:                 result["capabilities"]["effects"].append("program-startup-dialog-closed")
4278:             if controls is not None:
4279:                 caps = result["capabilities"]
4280:                 if chooser and targets:
4281:                     # The native AX projection has already included its click targets.
4282:                     caps["atspi"] = True
4283:                     if "type" in caps["actions"] and "visible-buffer-insert" not in caps["effects"]:
4284:                         caps["effects"].insert(0, "visible-buffer-insert")
4285:                     if "structure_unavailable" in result["limitations"]:
4286:                         structure = {"source": "atspi"}
4287:                         structure.update({"inventory_sha256": result["inventory_sha256"]} if compact
4288:                                          else {"nodes": list(targets)})
4289:                         result["structure"] = structure
4290:                         result["limitations"].remove("structure_unavailable")
4291:                 if controls.focus is not None and result.get("ax_readiness", "ready") == "ready":
4292:                     caps["input"] = True
4293:                     caps["actions"] = sorted(set(caps["actions"]) | {"key"})
4294:                     caps["effects"].append("structured-focus")
4295:                     if controls.dialog:
4296:                         caps["effects"].append("program-modal-closed")
4297:                     if "input_unavailable" in result["limitations"]:
4298:                         result["limitations"].remove("input_unavailable")
4299:                 if "click" in caps["actions"]:
4300:                     if readback.calculator and len(controls.values) == 1:
4301:                         caps["effects"].append("program-control-value")
4302:                     elif controls.controls:
4303:                         caps["effects"].append("program-control-state")
4304:             evidence = ()
4305:             if include is None or "description" in include:
4306:                 try:
4307:                     evidence = (self.images.publish(json_bytes(description), "json", DESCRIPTION_LIMIT),)
4308:                 except (OSError, ValueError):
4309:                     result["limitations"].append("description_unavailable")
4310:             if not self._live(read_only=True) or (self.input_fenced and
4311:                     metadata["control_epoch"] != self._status()["control_epoch"]):
4312:                 return self.lease_refusal(request, check_guest=True)
4313:             if window is not None:
4314:                 if windows is not None:
4315:                     current = self._retry_program_read(
4316:                         lambda: program_window(self.session, binding["binding"], metadata, project=_program_window),
4317:                         deadline=publish_deadline,
4318:                     )
4319:                 else:
4320:                     current = self._retry_program_read(
4321:                         lambda: _program_window(self.session, binding["binding"], metadata),
4322:                         deadline=publish_deadline,
4323:                     )
4324:                 if current != window:
4325:                     return Outcome(False, "STALE_FRAME")
4326:             if publish_deadline is not None and time.monotonic() >= publish_deadline:
4327:                 return _hold("observe", "capture_deadline_exceeded", "observe")
4328:             if retained is not None and (observation_remaining_ns(retained.expires_ns) <= 0
4329:                                          or not self._current_authority(metadata["control_epoch"])):
4330:                 return Outcome(False, "STALE_FRAME")
4331:             self.observation = Observation(identity, self.session, frame, metadata, window, tuple(retained_targets),
4332:                                            document_id=document_id,
4333:                                            scale=getattr(request, "scale", None) or _request_scale(),
4334:                                            request_id=request.get("request_id"))
4335:             self.observation.program_controls = controls
4336:             self.observation.program_click_refusals = click_refusals
4337:             if target_pages:
4338:                 self.observation.target_pages = target_pages[0]
4339:             self.observation.windows = windows
4340:             self.observation.raster = bool(raster_actions)
4341:             if self.kind == "program":
4342:                 self.observation.program_raster_actions = frozenset(raster_actions)
4343:             self.observation.browser_tabs = browser_tabs if browser_input else None
4344:             self.observation.browser_modal = browser_modal
4345:             self.observation.clipboard_actions = frozenset(
4346:                 kind for kind, effect in CLIPBOARD_EFFECTS.items() if effect in result["capabilities"]["effects"])
4347:             self.observation.text_receiver = next(
4348:                 (receiver for receiver, effect in TEXT_RECEIVER_EFFECTS.items()
4349:                  if effect in result["capabilities"]["effects"]), None)
4350:             if source == "cdp" and (download_targets := getattr(self.browser, "download_targets", None)):
4351:                 self.observation.download_targets = download_targets.intersection(row["id"] for row in retained_targets)
4352:                 if target_pages:
4353:                     self.observation.page_download_targets = download_targets
4354:             if windows is not None and self.lease != self.published_lease:
4355:                 result["next_context"] = _context(self.lease)
4356:             return Outcome(True, "OK", result, evidence, expires_ns=self.observation.expires_ns)
4357:         except ParentDeadline:
4358:             if self.closing.is_set() or self.stopping.is_set():
4359:                 return self.lease_refusal(request)
4360:             # A Program read stopped at the parent allowance. The frame is disposed below.
4361:             return _hold("observe", "capture_deadline_exceeded", "observe")
4362:         finally:
4363:             try:
4364:                 if self.observation is None:
4365:                     if trace is not None:
4366:                         trace.extend(capture_spans)
4367:                     cancel_native_frame(self.session, frame, metadata)
4368:             finally:
4369:                 del frame
4370: 
4371:     def _current_observation(self, observation, *, retry_busy=False):
4372:         if observation.frame is None or observation_remaining_ns(observation.expires_ns) <= 0:
4373:             return False
4374:         if observation.window is None:
4375:             return True
4376:         try:
4377:             args = self.session, self.allocation.binding["binding"], observation.metadata
4378:             read = (partial(program_window, project=_program_window)
4379:                     if getattr(observation, "windows", None) is not None else _program_window)
4380:             deadline = time.monotonic() + observation_remaining_ns(observation.expires_ns) / 1e9
4381:             return self._retry_program_read(partial(read, *args), deadline=deadline) == observation.window
4382:         except ParentDeadline:
4383:             return False
4384:         except (OSError, ValueError) as error:
4385:             if retry_busy and _transient_context_read(error):
4386:                 raise
4387:             return False
4388: 
4389:     def _program_detail(self, action, reason, *, stage="program_input"):
4390:         image = self.program_image or {}
4391:         return {"stage": stage, "reason": reason, "executable": Path(image.get("path", "program")).name,
4392:                 "argv_class": action["kind"], "exit_status": None}
4393: 
4394:     @staticmethod
4395:     def _browser_input_failure(code, result, evidence):
4396:         reason = result["delivery"].get("reason", code.lower())
4397:         detail = {"stage": "browser_input", "reason": reason}
4398:         return Outcome(code in {"CANCELLED", "INPUT_UNCERTAIN"}, code, result, evidence, detail)
4399: 
4400:     def _delivered_unproved(self, proposal, result):
4401:         if result["delivery"]["status"] != "delivered":
4402:             return False
4403:         action = proposal.supplied.decision["action"]
4404:         if self.kind == "program" and (action["kind"] == "type" or clipboard_action(action)):
4405:             return result["status"] == "unproved"
4406:         return (self.browser is not None or proposal.native_decision is not None
4407:                 or self.kind == "program" and program_interaction(action))
4408: 
4409:     def _input_window(self, proposal):
4410:         """Join the Program window that a delivered input left active to its checked ACK. Nothing is sent.
4411: 
4412:         The resident proves the custody since that ACK and captures the window. Return its frame
4413:         only while it is the current publication of this Program.
4414:         """
4415:         original, binding = proposal.metadata, self.allocation.binding["binding"]
4416:         query = "readback:" + json.dumps({"input": original["frame_id"]})
4417:         for _ in range(3):
4418:             with _dispatch_span("discarded_capture"):
4419:                 reply = json.loads(self.session.program_window(query))
4420:             after = reply["after"]
4421:             # Leaving the window and a keyboard grab inside it both add to the epoch of the ACK.
4422:             require(reply["frame_id"] == original["frame_id"] != after["frame_id"]
4423:                     and all(after[key] == original[key] for key in ("host", "session"))
4424:                     and wire.positive(after["sequence"]) and after["sequence"] > original["sequence"]
4425:                     and wire.positive(after["control_epoch"])
4426:                     and after["control_epoch"] > original["control_epoch"] + 1
4427:                     and wire.sha256(after["sha256"]), "foreign Program input window")
4428:             try:
4429:                 self._retry_program_read(partial(program_window, self.session, binding, after, project=_program_window))
4430:             except ValueError:
4431:                 continue  # The Program moved again. Only another join can follow it.
4432:             return after
4433:         raise ValueError("unsettled Program window")
4434: 
4435:     def _advance_unproved(self, proposal, result):
4436:         original = proposal.metadata
4437:         epoch, after = original["control_epoch"] + 1, None
4438:         if self.lease.control_epoch != original["control_epoch"]:
4439:             return False
4440:         # A semantic click returns at its ACK, before the window that it opens can take the focus.
4441:         if self.kind == "program" and (proposal.supplied.decision["action"]["kind"] == "click"
4442:                                        or not self._current_authority(epoch)):
4443:             try:
4444:                 after = self._input_window(proposal)
4445:                 epoch = after["control_epoch"]
4446:             except (OSError, ValueError, KeyError, TypeError, AttributeError, ParentDeadline):
4447:                 pass
4448:         if not self._current_authority(epoch):
4449:             return False
4450:         if after is not None and after["xid"] != original["xid"]:
4451:             result["delivery"]["reason"] = WINDOW_CHANGED
4452:         self._retire_observation()
4453:         self._advance_control_lease(epoch)
4454:         self.input_fenced = self.input_uncertain = False
4455:         self.state = "AGENT"
4456:         result.update(next_context=_context(self.lease), next_action="observe")
4457:         return True
4458: 
4459:     def _uncertain_input(self, result, evidence):
4460:         reason = result["delivery"].get("reason")
4461:         detail = {"stage": f"{self.kind}_input", "reason": reason} if reason else None
4462:         return Outcome(True, "INPUT_UNCERTAIN", result, evidence, detail)
4463: 
4464:     def _unproved(self, proposal, result, evidence):
4465:         action = proposal.supplied.decision["action"]
4466:         if self.kind == "browser":
4467:             reason = result["delivery"].get("reason") or "independent_effect_unproved"
4468:             observe = reason in _BROWSER_OBSERVE_RETRY | _BROWSER_ATTACHMENT_LOST | _BROWSER_OBSERVE_STALE
4469:             stage = "browser_observe" if observe and proposal.native_decision is None else "browser_input"
4470:             return Outcome(False, "UNPROVED", result, evidence, dict(stage=stage, reason=reason))
4471:         native = result["delivery"].get("native_terminal") == "unproved"
4472:         reason = result["delivery"].get("reason")
4473:         if not (native or reason == WINDOW_CHANGED or action["kind"] == "type" or clipboard_action(action)):
4474:             reason = None
4475:         detail = (self._program_detail(action, _reason(reason, "independent_effect_unproved"), stage="program_effect")
4476:                   if self.kind == "program" else None)
4477:         return Outcome(False, "UNPROVED", result, evidence, detail)
4478: 
4479:     @staticmethod
4480:     def _raster_point(observed, x, y, mark, region, *, action):
4481:         if not observed.raster:
4482:             raise InvalidRequest(-32602, "/action/kind", "unavailable", "action offered by this observation")
4483:         width, height = observed.metadata["width"], observed.metadata["height"]
4484:         if region is None or not box_in_bounds(tuple(region[key] for key in _REGION_KEYS), width, height):
4485:             raise InvalidRequest(-32602, "/action/region", "out_of_bounds", "region inside the frame")
4486:         if mark is not None:
4487:             if not any(row["id"] == mark and row["source"] == "visual" for row in observed.targets):
4488:                 raise InvalidRequest(-32602, "/action/mark_id", "unknown_target", "mark from this observation",
4489:                                      "observe_again")
4490:             try:
4491:                 x, y = observed.frame.resolve_mark(mark)
4492:             except (OSError, ValueError, AttributeError):
4493:                 raise InvalidRequest(-32602, "/action/mark_id", "invalid_context", "live visual mark",
4494:                                      "observe_again") from None
4495:         def check_point(px, py, path):
4496:             for axis, value, limit in (("x", px, width), ("y", py, height)):
4497:                 if value is not None and not 0 <= value < limit:
4498:                     raise InvalidRequest(-32602, f"{path}/{axis}", "out_of_bounds", "coordinate inside the frame")
4499: 
4500:         check_point(x, y, "/action")
4501:         if action["kind"] == "drag":
4502:             start, end = action["from"], action["to"]
4503:             check_point(start["x"], start["y"], "/action/from")
4504:             check_point(end["x"], end["y"], "/action/to")
4505:         return x, y
4506: 
4507:     def _observation_allows(self, observed, action, region, *, expectation_kind=None):
4508:         kind = action["kind"]
4509:         modal = getattr(observed, "browser_modal", False)
4510:         if clipboard := clipboard_action(action):
4511:             return (region is None and expectation_kind in (None, "state_change")
4512:                     and clipboard in getattr(observed, "clipboard_actions", ()))
4513:         if modal and kind != "key":
4514:             return False
4515:         if self.browser is not None and kind == "key":
4516:             allowed = {"return", "enter", "escape"} if modal else {"return", "enter"}
4517:             keysym = (action["keysym"] or "").lower()
4518:             return (keysym in allowed or not modal and OwnedBrowser.select_key(observed, keysym)
4519:                     or keysym in _BROWSER_EDIT_KEYS and OwnedBrowser.edit_target(observed, "key"))
4520:         if kind == "select_window":
4521:             return self.kind == "program" and observed.windows is not None
4522:         if kind not in RASTER_ACTIONS:
4523:             return True
4524:         width, height = observed.metadata.get("width"), observed.metadata.get("height")
4525:         if width is None or height is None or not region:
4526:             return False
4527:         if not box_in_bounds(tuple(region[key] for key in _REGION_KEYS), width, height):
4528:             return False
4529:         points = (action["from"], action["to"]) if kind == "drag" else (action,)
4530:         if any(not 0 <= value < limit
4531:                for point in points for axis, limit in (("x", width), ("y", height))
4532:                if (value := point.get(axis)) is not None):
4533:             return False
4534:         if kind == "key_visible" and (action["keysym"] or "").lower() in _WINDOW_SHORTCUTS:
4535:             return self.kind == "program" and observed.windows is not None
4536:         if self.browser is not None and (tab := OwnedBrowser.tab_command(observed, action)) is not None:
4537:             _, native_action = tab
4538:             tabs = observed.browser_tabs or {}
4539:             return native_action["kind"] != "tab_key" or native_action["keysym"] in tabs.get("tab_shortcuts", ())
4540:         if self.browser is not None and OwnedBrowser.visual_edit(observed, action, region):
4541:             return True
4542:         if self.kind == "program" and kind not in observed.program_raster_actions:
4543:             return False
4544:         execute = "execute_raster" if self.kind == "browser" else "execute_decision"
4545:         return observed.raster and callable(getattr(self.allocation, execute, None))
4546: 
4547:     def _observation_refusal(self, observed, action, region):
4548:         kind = action["kind"]
4549:         if (kind in RASTER_ACTIONS and self.browser is not None and not observed.raster
4550:                 and not getattr(observed, "browser_modal", False)
4551:                 and OwnedBrowser.tab_command(observed, action) is None
4552:                 and not OwnedBrowser.visual_edit(observed, action, region)):
4553:             reason = "browser_raster_not_offered"
4554:             detail = {"stage": "browser_input", "reason": reason, "next_action": "observe_then_retry_action"}
4555:         elif kind == "click" and getattr(observed, "program_click_refusals", None):
4556:             target = action.get("target", action.get("element_id"))
4557:             reason = observed.program_click_refusals.get(target)
4558:             if reason is None or not any(row["id"] == target for row in observed.targets):
4559:                 return None
4560:             detail = self._program_detail(action, reason)
4561:         else:
4562:             return None
4563:         return Outcome(False, "UNSUPPORTED_CAPABILITY",
4564:                        {"delivery": delivery_evidence({"reason": reason}, attempted=False)}, error_detail=detail)
4565: 
4566:     def propose(self, request):
4567:         outcome = self._propose(request)
4568:         # A refusal before the frame claim leaves the frame usable unless admission spent its token.
4569:         spent = self.observation is None or getattr(request, "opaque_claim", None) is not None
4570:         if (not _unsent_refusal(outcome.code, outcome.result) or not spent or not self._wants_successor(request)
4571:                 or self.input_fenced or not self._current_authority(self.lease.control_epoch)):
4572:             return outcome
4573:         return self._with_view(replace(outcome, result=outcome.result | {"next_context": _context(self.lease)}),
4574:                                request["args"].get("successor_include") or (), request)
4575: 
```
