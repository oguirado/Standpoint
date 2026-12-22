# standpoint/program.py, lines 752 to 1184, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/program.py

```text
752:     def admit(self, observed, action, document):
753:         window = observed.window
754:         key = (action.get("keysym") or "").lower()
755:         kind = action["kind"]
756:         if window is None:
757:             return None, None, None
758:         if not window.dialog:
759:             self.pending = None
760:             if kind == "key" and (key == "ctrl+shift+s" or (
761:                     key == "ctrl+s" and document is None and window.title
762:                     and window.title.lstrip("*").startswith("Untitled Document "))):
763:                 return "open", None, None
764:             return None, None, None
765:         if not _save_as_window(window):
766:             return None, None, None
767:         if kind == "key" and key == "escape":
768:             return "cancel", None, None
769:         if self.pending is None or self.pending[0] != window.drawable:
770:             raise ProgramActionRefused("UNPROVED", "save_as_dialog_unproved")
771:         controls = observed.program_controls
772:         if controls is None:
773:             raise ProgramActionRefused("STALE_FRAME", "save_as_chooser_readback_unproved")
774:         if kind == "double_click" and controls.folder == self.documents.path.parent:
775:             if self._hit(action, controls.documents_box):
776:                 return "edit", None, controls
777:         if kind == "click_at" and self._hit(action, controls.entry_box):
778:             return "edit", None, controls
779:         filename = _focused_filename(controls)
780:         if filename is None:
781:             raise ProgramActionRefused("UNPROVED", "save_as_filename_focus_unproved")
782:         if kind == "key" and key in {"return", "enter"}:
783:             try:
784:                 return "save", self.documents.destination(controls.folder, filename), controls
785:             except SaveAsUnproved as error:
786:                 raise ProgramActionRefused("UNPROVED", str(error)) from error
787:         if (kind == "type_visible" and "\n" not in action["text"]
788:                 or kind == "key_visible" and key in {"ctrl+a", "backspace", "delete", "home", "end", "left", "right"}):
789:             return "edit", None, controls
790:         raise ProgramActionRefused("UNPROVED", "save_as_use_filename_and_return")
791: 
792:     @staticmethod
793:     def _hit(action, box):
794:         if box is None:
795:             return False
796:         x, y, w, h = box
797:         return x <= action["x"] < x + w and y <= action["y"] < y + h
798: 
799:     def recheck(self, observed, controls):
800:         try:
801:             current = self.readback.read(observed.window)
802:             if (current is not None and current.chooser() == controls.chooser()
803:                     and self.readback.window(observed.metadata) == observed.window):
804:                 return
805:         except (OSError, ValueError):
806:             pass
807:         raise ProgramActionRefused("STALE_FRAME", "save_as_chooser_changed")
808: 
809:     def settle(self, command, observed, terminal, edit, watch):
810:         from standpoint.observation import program_editable
811: 
812:         original = observed.metadata
813:         source = observed.window
814:         native = terminal.get("effect", {})
815:         after, transition = native.get("after", {}), native.get("activation", {})
816:         opening = command == "open"
817:         if not (terminal["status"] == "settled" and terminal["dispatch_count"] == 1
818:                 and transition.get("operation") == "FocusProgram"
819:                 and transition.get("trigger") == ("map" if opening else "unmap")
820:                 and transition.get("main") == source.main and transition.get("to_focus") == after.get("xid")
821:                 and transition.get("before", {}).get("xid") == source.drawable[0]
822:                 and transition.get("control_epoch") == after.get("control_epoch")
823:                 and after["control_epoch"] > original["control_epoch"] + 1):
824:             raise SaveAsUnproved("save_as_dialog_transition_unproved")
825: 
826:         if command == "save":
827:             _, buffer = self.pending
828:             self.pending = None
829:             expected = _save_bytes(buffer)
830:             relative = self.documents.path.relative_to(self.allocation.resources["home"]["path"])
831:             titles = {f"{watch.name} ({parent}) - gedit"
832:                       for parent in (self.documents.path, Path("~") / relative)}
833: 
834:             def saved_editor():
835:                 saved = watch.verify(expected)
836:                 with self._modal_readback(source, after, opening) as (frame, meta, current):
837:                     current_edit, _ = program_editable(frame, meta)
838:                     if (current.title not in titles or current_edit is None or not current_edit["focused"]
839:                             or current_edit["text"] != buffer):
840:                         raise _SaveAsPending("save_as_editor_readback_unproved")
841:                 if watch.verify(expected) != saved:
842:                     raise SaveAsUnproved("save_as_file_replaced")
843:                 return saved, meta, current
844: 
845:             (identity, data), meta, current = _wait_for_save(saved_editor, self.readback.session, after["control_epoch"])
846:             self.allocation.program_document = ProgramDocument(self.documents.path / watch.name, current.title,
847:                                                                self.documents.identity, identity[:2])
848:             return {"kind": "persisted-program-copy", "target": str(current.drawable[0]),
849:                     "after_frame": meta["frame_id"], "value_sha256": sha256(data).hexdigest()}
850: 
851:         with self._modal_readback(source, after, opening) as (_, meta, current):
852:             proof = {"target": str(current.drawable[0]), "after_frame": meta["frame_id"]}
853:             if opening:
854:                 if current.title != "Save As" or current.parent != source.main:
855:                     raise SaveAsUnproved("save_as_dialog_transition_unproved")
856:                 self.pending = current.drawable, edit["text"]
857:                 proof["kind"] = "save-as-dialog-open"
858:             else:
859:                 self.pending = None
860:                 proof["kind"] = "save-as-dialog-cancelled"
861:             return proof
862: 
863:     @contextmanager
864:     def _modal_readback(self, source, after, opening):
865:         from standpoint.computer_use import cancel_native_frame, describe_native_frame
866: 
867:         with _dispatch_span("discarded_capture"):
868:             frame = self.readback.session.capture()
869:         meta = None
870:         try:
871:             meta, _, _ = describe_native_frame(frame)
872:             current = self.readback.window(meta)
873:             if not (current is not None and current.dialog == opening and current.main == source.main
874:                     and current.drawable[1:] == source.drawable[1:]
875:                     and all(meta[key] == after[key] for key in ("xid", "pid", "start_time", "control_epoch",
876:                                                                "geometry_epoch", "host", "session"))
877:                     and meta["sequence"] > after["sequence"] and meta["frame_id"] != after["frame_id"]):
878:                 raise SaveAsUnproved("save_as_dialog_transition_unproved")
879:             yield frame, meta, current
880:         finally:
881:             cancel_native_frame(self.readback.session, frame, meta)
882: 
883: 
884: def _execute_edit(client, run, observed, decision, identity, cancellation, *, document=None, readback=None,
885:                   save_as=None):
886:     from standpoint import computer_use as cu
887:     from standpoint.coordinator import Settlement
888:     from standpoint.observation import RASTER_ACTIONS, program_editable
889:     from standpoint.protocol import clipboard_action
890:     from standpoint.session import json_bytes, require
891: 
892:     meta = observed.metadata
893:     frame_id = meta["frame_id"]
894:     action = decision["action"]
895:     if cancellation.is_set():
896:         raise ProgramActionRefused("CANCELLED")
897:     require(decision["observation"] == observed.identity, "foreign Program decision")
898:     command = name = chooser = None
899:     if save_as is not None:
900:         document = save_as.allocation.program_document
901:         command, name, chooser = save_as.admit(observed, action, document)
902:     interaction = program_interaction(action)
903:     raster = action["kind"] in RASTER_ACTIONS
904:     clipboard = clipboard_action(action)
905:     save_key = action["kind"] == "key" and (action["keysym"] or "").lower() == "ctrl+s"
906:     save = save_key and command is None
907:     controls = target = edit = None
908:     if clipboard is not None:
909:         edit, _ = program_editable(observed.frame, meta)
910:     elif interaction and command is None:
911:         controls, target = _interaction_witness(observed, action, readback)
912:     elif not raster and (command in (None, "open")):
913:         edit, _ = program_editable(observed.frame, meta)
914:         if (action["kind"] != "type" and not (save or command == "open") or edit is None or not edit["focused"]
915:                 or action["kind"] == "type" and edit["selection"] is not None
916:                 or command == "open" and action["element_id"] is not None
917:                 or action["element_id"] not in (None, edit["element_id"])):
918:             raise ProgramActionRefused("UNSUPPORTED_CAPABILITY", "editable_unavailable")
919:     expected_save = ()
920:     save_identity = None
921:     if save:
922:         if document is None or not document.matches(observed.window):
923:             raise ProgramActionRefused("UNSUPPORTED_CAPABILITY")
924:         save_identity, before, expected_save = _save_delta(
925:             document, edit["text"], sample_identity=save_as is not None and document.file_identity is not None)
926:     native_action = (action if interaction or raster or command or clipboard is not None
927:                      else dict(action, element_id=edit["element_id"]))
928:     body = {"run": run, "proposal_id": identity, "host": meta["host"], "session": meta["session"],
929:             "frame": frame_id, "target": frame_id,
930:             "decision": dict(decision, observation=frame_id, action=native_action)}
931:     if command == "save" and _save_as_enter_focus(observed.window, decision):
932:         # The resident arms its unmap witness implicitly for Return.
933:         body["focus_program"] = "main"
934:     expected = cu._proposal_digest(json_bytes(body).decode(), "visual")
935:     trace = {}
936: 
937:     def persist(submitted):
938:         if cancellation.is_set():
939:             raise ProgramActionRefused("CANCELLED")
940:         if observed.persist_native is not None:
941:             observed.persist_native(submitted, expected)
942:         if chooser is not None:
943:             save_as.recheck(observed, chooser)
944:         elif interaction and command is None:
945:             _recheck_interaction(observed, readback, controls)
946:         if watch is not None and watch._events():
947:             raise ProgramActionRefused("UNPROVED", "save_as_directory_changed_before_dispatch")
948:         if save:
949:             try:
950:                 if document.read() != before:
951:                     raise ValueError("Program document changed")
952:             except (OSError, ValueError) as error:
953:                 raise ProgramActionRefused("UNSUPPORTED_CAPABILITY", "save_parent_unproved") from error
954:         if not raster and cancellation.is_set():
955:             raise ProgramActionRefused("CANCELLED")
956: 
957:     original_reply = None
958: 
959:     def program_proposal(raw, rejoin):
960:         nonlocal original_reply
961:         if raster and not rejoin and cancellation.is_set():
962:             raise ProgramActionRefused("CANCELLED")
963:         if raster and not rejoin and getattr(cancellation, "request_scoped", False):
964:             control = client.proposal_control(raw)
965:             cancellation.attach_native(control)
966:             try:
967:                 reply = control.execute()
968:             except ValueError as error:
969:                 if getattr(error, "rc", None) == 2 and getattr(error, "code", None) in {"cancelled", "disconnected"}:
970:                     raise ProgramActionRefused("CANCELLED") from error
971:                 raise
972:         else:
973:             reply = client.proposal(raw, rejoin)
974:         original_reply = json.loads(reply, object_pairs_hook=cu.check_pins.unique_object)
975:         return json.dumps(program_reply(original_reply, action))
976: 
977:     verified_save = expected_save if save_identity is None else ()
978:     watch = None
979:     try:
980:         port = SimpleNamespace(proposal=program_proposal) if raster or interaction and command is None else client
981:         if save_identity is not None:
982:             name = document.path.name
983:         files = save_as.documents.watch(name, original=save_identity) if name is not None else nullcontext()
984:         with files as watch:
985:             terminal = cu.exchange_proposal(port, body, trace, persist, expected_digest=expected,
986:                                             compare_journal=False)
987:             if command in {"open", "save", "cancel"} and terminal["status"] == "settled":
988:                 try:
989:                     proof = save_as.settle(command, observed, terminal, edit, watch)
990:                     terminal["program_document_effect"] = proof
991:                 except (SaveAsUnproved, OSError, ValueError) as error:
992:                     terminal["reason"] = str(error) if isinstance(error, SaveAsUnproved) else "save_as_readback_unproved"
993:             if save_identity is not None and terminal["status"] == "settled":
994:                 try:
995:                     saved, _ = _wait_for_save(lambda: watch.verify(expected_save), save_as.readback.session,
996:                                               meta["control_epoch"] + 1)
997:                 except SaveAsUnproved as error:
998:                     terminal["reason"] = str(error)
999:                 else:
1000:                     # GIO can replace the existing inode atomically. The checked
1001:                     # write is the only point where the bound handle may rotate.
1002:                     save_as.allocation.program_document = replace(document, file_identity=saved[:2])
1003:                     verified_save = expected_save
1004:     except SaveAsUnproved as error:
1005:         raise ProgramActionRefused("UNPROVED", str(error)) from error
1006:     except cu.UnsettledAction as error:
1007:         error.trace = trace
1008:         raise
1009:     delivered = terminal["dispatch_count"] == 1 and (interaction or clipboard is not None and
1010:                                                       terminal["status"] == "unproved")
1011:     epoch = meta["control_epoch"] + int(terminal["status"] == "settled" or delivered)
1012:     if command in {"open", "save", "cancel"} and terminal.get("program_document_effect"):
1013:         epoch = terminal["effect"]["after"]["control_epoch"]
1014:     elif (successor := startup_successor(terminal)) is not None:
1015:         epoch = successor["control_epoch"]
1016:     return Settlement(epoch, native_reply=original_reply or trace["reply"], native_body=body,
1017:                       issued_editable=edit, expected_save=verified_save, program_controls=controls,
1018:                       program_target=target)
1019: 
1020: 
1021: _EDITOR_STARTUP_SECONDS = 4.0
1022: 
1023: 
1024: def _editor_startup_unready(failure):
1025:     if failure is not None:
1026:         return {"ax_readiness": "unavailable", "reason": failure}, failure
1027:     return {"ax_readiness": "pending", "reason": "ax_deadline", "next_action": "observe"}, "ax_deadline"
1028: 
1029: 
1030: @contextmanager
1031: def _startup_capture_span(progress):
1032:     captures = getattr(progress, "captures", None)
1033:     if captures is None:
1034:         with _dispatch_span("discarded_capture"):
1035:             yield
1036:         return
1037:     # Publish the start before calling capture. The waiter can snapshot this
1038:     # interval at its deadline while the worker still owns the frame.
1039:     interval = [time.monotonic_ns(), None]
1040:     captures.append(interval)
1041:     try:
1042:         yield
1043:     finally:
1044:         interval[1] = time.monotonic_ns()
1045: 
1046: 
1047: def _editor_startup_limitation(session, binding, deadline, stopping, progress):
1048:     from standpoint.computer_use import cancel_native_frame
1049:     from standpoint.observation import _edit_witness, _program_witness
1050: 
1051:     # The parent's absolute deadline bounds every child. The worker never
1052:     # starts a fresh allowance, even when it was queued behind other work.
1053:     last = None
1054:     while not stopping() and time.monotonic() < deadline:
1055:         frame = meta = None
1056:         try:
1057:             with _startup_capture_span(progress):
1058:                 frame = bounded_child(session.capture, deadline)
1059:             meta = json.loads(frame.metadata)
1060:             if (meta["host"] != binding["host"] or meta["session"] != session.id
1061:                     or any(meta[key] != binding["binding"][key] for key in ("xid", "pid", "start_time"))):
1062:                 progress.failure = "ax_witness_unavailable"
1063:                 return _editor_startup_unready(progress.failure)
1064:             if stopping() or time.monotonic() >= deadline:
1065:                 break
1066:             witness_frame = frame
1067:             if callable(read := getattr(frame, "program_editable", None)):
1068:                 witness_frame = SimpleNamespace(program_editable=partial(bounded_child, read, deadline))
1069:             witness, witness_reason, ax = _program_witness(witness_frame, meta)
1070:             edit, reason = _edit_witness(witness, witness_reason, meta)
1071:             if ax.get("ax_readiness") == "unavailable" or reason == "ax_witness_unavailable":
1072:                 progress.failure = reason
1073:                 return _editor_startup_unready(reason)
1074:             if stopping():
1075:                 break
1076:             progress.failure = None
1077:             # The bounded read returned inside the allowance. Its focus proof
1078:             # survives a clock tick and the frame disposal that follow it, so
1079:             # record it before either can reach the waiter.
1080:             if edit is not None and edit["focused"] and edit["selection"] is None:
1081:                 progress.ready = ax, None
1082:                 return progress.ready
1083:             if time.monotonic() >= deadline:
1084:                 break
1085:             last = ax, reason or "editable_unavailable"
1086:         except ParentDeadline:
1087:             break
1088:         except (OSError, ValueError, KeyError, TypeError):
1089:             if last is None:
1090:                 progress.failure = "ax_witness_unavailable"
1091:         finally:
1092:             if frame is not None:
1093:                 cancel_native_frame(session, frame, meta)
1094:                 del frame
1095:         time.sleep(max(0, min(0.05, deadline - time.monotonic())))
1096:     if last is not None and last[0].get("ax_readiness") != "pending":
1097:         return last
1098:     return _editor_startup_unready(progress.failure)
1099: 
1100: 
1101: def open_program(allocation, argv):
1102:     from standpoint import cli
1103: 
1104:     # The transport allocator also serves browser and existing test adapters. Its
1105:     # native Program route uses the same custody and teardown methods as those callers.
1106:     if not isinstance(allocation, cli._DynamicAllocation):
1107:         return allocation.open(), None
1108: 
1109:     runtime = cli.admit_native_runtime(cli.ROOT, cli._host_binary(), selected_release=allocation.selected_release)
1110:     try:
1111:         image = json.loads(runtime.module.resolve_program(argv))
1112:     except runtime.module.HostError as error:
1113:         raise LaunchUnavailable(_PROGRAM_REFUSALS.get(error.code, "LAUNCH_FAILED")) from error
1114: 
1115:     allocation._claim()
1116:     display, reservation = allocation.paths.enter_context(cli._reserve_display())
1117:     allocation.display = display
1118:     allocation.display_endpoint = f"display:{display[1:]}"
1119:     info = os.fstat(reservation.fileno())
1120:     allocation.resources["reservation"] = {"display": display, "dev": info.st_dev, "ino": info.st_ino}
1121:     allocation._record("reservation.json", status="starting")
1122:     allocation._check_paths()
1123:     allocation.resources["host"] = host = {}
1124:     client, _, allocation.incarnation = allocation.host.enter_context(
1125:         cli._owned_host(allocation.run, runtime=runtime, display_reservation=(display, reservation),
1126:                         evidence=host, temp_root=allocation.temp_root))
1127:     allocation._record("resident.json", status="starting")
1128:     allocation._check_paths()
1129:     allocation._check_reservation(reservation)
1130: 
1131:     request = {
1132:         "run": allocation.run_id,
1133:         "placement": {"kind": "new", "display": display, "screen": "1280x900x24"},
1134:         "launch": {"kind": "argv", "argv": argv},
1135:         "executable_identity": image,
1136:     }
1137:     try:
1138:         session = cli._attempt_open(allocation.receipt, client.open_program, request, program=request)
1139:     except runtime.module.HostError as error:
1140:         if error.rc == cli.REFUSED and (
1141:             cli._open_refused(error, program=request)
1142:             or error.code in _PROGRAM_REFUSALS
1143:             or error.code in _RESIDENT_PROGRAM_REFUSALS
1144:         ):
1145:             allocation.receipt["open_attempt"]["outcome"] = "refused"
1146:             raise LaunchUnavailable(_PROGRAM_REFUSALS.get(error.code, "LAUNCH_FAILED")) from error
1147:         raise
1148:     allocation.session = session
1149:     binding = cli._visual_session(session, allocation.incarnation, display, False, program=request)
1150:     allocation.receipt["session"] = binding
1151:     allocation.binding = binding
1152:     window = binding["binding"]
1153:     cli.require(binding.get("program_image") == {
1154:         "image": image, "status": "witnessed", "pid": window["pid"], "start_time": window["start_time"],
1155:     } and window["executable"] == image["path"], "unproved Program executable")
1156:     allocation._check_reservation(reservation)
1157:     allocation._surface_resources(binding)
1158:     allocation._check_paths()
1159:     document = None
1160:     editor = Path(image["path"]).name == "gedit"
1161:     if editor and len(argv) == 2:
1162:         path = Path(argv[1])
1163:         if path.is_absolute():
1164:             try:
1165:                 if path.resolve(strict=True) == path and path.is_file():
1166:                     info = path.parent.stat()
1167:                     # The title at launch may still be Untitled Document. Each
1168:                     # publication must prove the requested file including its directory.
1169:                     title = f"{path.name} ({path.parent}) - gedit"
1170:                     document = ProgramDocument(path, title, (info.st_dev, info.st_ino))
1171:             except OSError:
1172:                 pass
1173:     allocation.program_document = document
1174:     readback = ProgramReadback(allocation, session, argv) if "bus" in binding else None
1175:     allocation.program_readback = readback
1176:     save_as = None
1177:     if editor and readback is not None:
1178:         allocation.program_documents = ProgramDocuments.create(Path(allocation.resources["home"]["path"]) / "documents")
1179:         save_as = _GeditSaveAs(allocation, readback)
1180:         session = _ProgramSession(session, allocation)
1181:     allocation._record("allocation.json", status="open")
1182:     allocation.execute_decision = partial(_execute_edit, client, allocation.run_id, document=document,
1183:                                           readback=readback, save_as=save_as)
1184:     return session, image
```
