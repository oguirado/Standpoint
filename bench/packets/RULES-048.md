# standpoint/coordinator.py, lines 656 to 1364, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/coordinator.py

```text
656: class BrowserSettlementFrame:
657:     session: object
658:     frame: object | None
659:     metadata: dict
660:     description: dict
661:     document_id: str
662:     expires_ns: int
663: 
664:     def take(self):
665:         frame, self.frame = self.frame, None
666:         return frame
667: 
668:     def release(self):
669:         if (frame := self.take()) is not None:
670:             cancel_native_frame(self.session, frame, self.metadata)
671: 
672: 
673: class _ProposalReady(Event):
674:     """Keep the original response deadline across duplicate calls."""
675: 
676:     def __init__(self, deadline):
677:         super().__init__()
678:         self.deadline = deadline
679: 
680: 
681: @dataclass
682: class _SuccessorView:
683:     request_id: str
684:     deadline: float
685:     fallback: Outcome
686:     abandoned: bool = False
687: 
688: 
689: @dataclass(frozen=True)
690: class _ScopedProgramProjection:
691:     frame: object
692:     witness: str
693: 
694:     def program_editable(self):
695:         return self.witness
696: 
697:     def __getattr__(self, name):
698:         return getattr(self.frame, name)
699: 
700: 
701: @dataclass(frozen=True)
702: class _BoundedProgramProjection:
703:     """Route a Program frame's AX reads through the parent allowance."""
704: 
705:     frame: object
706:     deadline: float | None = None
707:     retry: object = None
708: 
709:     def program_editable(self):
710:         call = partial(bounded_child, self.frame.program_editable, self.deadline)
711:         if self.retry is None:
712:             return call()
713:         return self.retry(call, deadline=self.deadline)
714: 
715:     def __getattr__(self, name):
716:         return getattr(self.frame, name)
717: 
718: 
719: @dataclass
720: class Proposal:
721:     identity: str
722:     context: dict
723:     observation_id: str
724:     request_id: str
725:     supplied: SuppliedDecision
726:     metadata: dict
727:     outcome: Outcome | None = None
728:     window: object = None
729:     document_id: str | None = None
730:     native_decision: dict | None = None
731:     crop_sha256: str | None = None
732:     recovery: tuple | None = None
733:     scale: float | None = None
734:     deadline: float | None = None
735:     rejoined_dispatch_count: int | None = None
736:     # Private V1 shadow state. None of it reaches a reply or a closed proposal.
737:     feedback: object = None
738:     sample: _ShadowSample | None = None
739:     latched: bool | None = None
740:     shadow: dict | None = None
741: 
742: 
743: @dataclass(frozen=True)
744: class ClosedProposal:
745:     """Keep verification and replay data without retaining the native input claim."""
746: 
747:     context: dict
748:     observation_id: str
749:     request_id: str
750:     identity: str
751:     outcome: Outcome | None
752:     recovery: tuple | None = None
753: 
754: 
755: def _pending_verification(proposal):
756:     if proposal is None:
757:         return _hold("verification", "proposal_unavailable", "inspect_session")
758:     return _hold("verification", "proposal_pending", "wait_verify", retry_after_ms=50,
759:                  result=verification_result(proposal.identity, proposal.observation_id,
760:                                             delivery_evidence(None), pending=True))
761: 
762: 
763: @dataclass
764: class _ClosedSession:
765:     """Lease-free close and verification receipts retained for journal replay."""
766: 
767:     identity: str
768:     close_context: dict
769:     close_request_id: str
770:     proposals: dict
771: 
772:     state = "CLOSED"
773:     session = browser = None
774: 
775:     def admits(self, request):
776:         context = request["context"]
777:         if request["op"] == WAIT_VERIFY:
778:             proposal = self.proposals.get(request["args"]["proposal_id"])
779:             return proposal is not None and context == proposal.context
780:         return (request["op"] == SESSION_CLOSE
781:                 and all(context[key] == value for key, value in self.close_context.items()))
782: 
783:     def matches_replay(self, request, saved):
784:         return request["op"] == SESSION_CLOSE and self.admits(request)
785: 
786:     def close(self):
787:         return Outcome(True, "OK", {"session_id": self.identity, "state": self.state})
788: 
789:     def verify(self, request):
790:         proposal = self.proposals[request["args"]["proposal_id"]]
791:         outcome = proposal.outcome
792:         return (replace(outcome, result=_past_result(outcome.result)) if outcome is not None
793:                 else _pending_verification(proposal))
794: 
795: 
796: class _TransportJournal(RequestStore):
797:     def __init__(self, path, *, namespace):
798:         self.admissions = 0
799:         super().__init__(path, namespace=namespace)
800:         with self._transaction() as db:
801:             db.execute("CREATE TABLE transport_sessions (id TEXT PRIMARY KEY, input_uncertain INTEGER NOT NULL)")
802: 
803:     def _enable_wal(self, db):
804:         # This store is created in a new private directory. Release freed pages
805:         # on commit, including pages that held a large reply or native body.
806:         db.execute("PRAGMA auto_vacuum=FULL")
807:         super()._enable_wal(db)
808: 
809:     def claim(self, request_id, sha, *, opaque=None, opening=False):
810:         with self._transaction() as db:
811:             saved = self._claim(db, request_id, sha, opaque)
812:             if saved is None and opening:
813:                 # The durable open claim precedes allocation, including opens whose reply is lost.
814:                 db.execute("INSERT INTO transport_sessions VALUES (?, 0)", (request_id,))
815:         if saved is None:
816:             self.admissions += 1
817:         return saved
818: 
819:     def retire_session(self, request_id, input_uncertain):
820:         if request_id is None:
821:             return
822:         try:
823:             with self._transaction() as db:
824:                 if input_uncertain:
825:                     db.execute("UPDATE transport_sessions SET input_uncertain=1 WHERE id=?", (request_id,))
826:                 else:
827:                     db.execute("DELETE FROM transport_sessions WHERE id=?", (request_id,))
828:         except sqlite3.Error:
829:             # The original claim still prevents reclamation if the teardown write fails.
830:             pass
831: 
832:     def release_observations(self, session_id):
833:         with self._transaction() as db:
834:             rows = db.execute(
835:                 "SELECT c.request_id, r.reply FROM observation_claims c LEFT JOIN requests r "
836:                 "ON r.namespace=c.namespace AND r.id=c.request_id WHERE c.namespace=? AND c.session=?",
837:                 (self.namespace, session_id))
838:             retired = [(self.namespace, key) for key, body in rows
839:                        if body is not None and not self._uncertain(json.loads(body), claimed=True)]
840:             db.executemany("DELETE FROM observation_claims WHERE namespace=? AND request_id=?", retired)
841: 
842:     @staticmethod
843:     def _uncertain(reply, *, claimed=False):
844:         code, result, op = reply["code"], reply["result"], reply["op"]
845:         if code == "UNCERTAIN_OUTCOME":
846:             return op in {PROPOSE, SESSION_OPEN, SESSION_CLOSE, SESSION_RESUME}
847:         if result.get("status") == "pending":
848:             return claimed
849:         return (op in {PROPOSE, WAIT_VERIFY, RUN} and (code in {"INPUT_UNCERTAIN", "RUN_REPLY_UNCERTAIN"}
850:                 or result.get("delivery", {}).get("status") == "unknown"))
851: 
852:     @classmethod
853:     def retention(cls, directory_fd, *, wal_present):
854:         path = Path(f"/proc/self/fd/{directory_fd}/{_TRANSPORT_DATABASE}")
855:         # Without a WAL, an immutable read avoids creating SQLite sidecars.
856:         options = "?mode=ro" if wal_present else "?mode=ro&immutable=1"
857:         with closing(sqlite3.connect(path.as_uri() + options, uri=True, timeout=0)) as db:
858:             db.execute("BEGIN")
859:             sessions = {uncertain for (uncertain,) in db.execute("SELECT DISTINCT input_uncertain FROM transport_sessions")}
860:             if sessions - {1}:
861:                 return "teardown_unproved"
862:             if sessions:
863:                 return "input_uncertain"
864:             for (body,) in db.execute("SELECT reply FROM requests"):
865:                 if body is None or cls._uncertain(json.loads(body)):
866:                     return "input_uncertain"
867:             if db.execute("SELECT 1 FROM observation_claims LIMIT 1").fetchone() is not None:
868:                 return "input_uncertain"
869:         return None
870: 
871:     def trim(self, pinned):
872:         with self._transaction() as db:
873:             expired, replies = set(), []
874:             claimed = {key for (key,) in db.execute(
875:                 "SELECT request_id FROM observation_claims WHERE namespace=?", (self.namespace,))}
876:             rows = db.execute("SELECT id, reply FROM requests WHERE namespace=? ORDER BY rowid DESC", (self.namespace,))
877:             for ordinal, (key, body) in enumerate(rows):
878:                 if body is None:
879:                     continue
880:                 reply = json.loads(body)
881:                 if ordinal >= _REPLAY_REQUESTS and key not in pinned and not self._uncertain(reply, claimed=key in claimed):
882:                     expired.add(key)
883:                 else:
884:                     replies.append(reply)
885:             keys = [(self.namespace, key) for key in expired]
886:             db.executemany("DELETE FROM action_contexts WHERE namespace=? AND request_id=?", keys)
887:             db.executemany("DELETE FROM observation_claims WHERE namespace=? AND request_id=?", keys)
888:             db.executemany("DELETE FROM requests WHERE namespace=? AND id=?", keys)
889:         self.admissions = 0
890:         return expired, replies
891: 
892: 
893: class _TransportEvidence(ObservationEvidence):
894:     def __init__(self, *args, **kwargs):
895:         super().__init__(*args, **kwargs)
896:         self.lock = Lock()
897:         self.active = {}
898: 
899:     @contextmanager
900:     def track(self):
901:         worker = get_ident()
902:         with self.lock:
903:             self.active[worker] = set()
904:         try:
905:             yield
906:         finally:
907:             with self.lock:
908:                 del self.active[worker]
909: 
910:     def publish(self, data, extension, limit):
911:         with self.lock:
912:             ref = super().publish(data, extension, limit)
913:             if (refs := self.active.get(get_ident())) is not None:
914:                 refs.add(Path(ref["path"]).name)
915:             return ref
916: 
917:     def sweep(self, retained, *, shutdown=False):
918:         from standpoint.cli import _directory_fd, _reclaim_transport, _require_same_directory
919: 
920:         with self.lock, _directory_fd(self.directory) as fd:
921:             self._check_directory(fd)
922:             for refs in self.active.values():
923:                 retained.update(refs)
924:             if shutdown:
925:                 require(not self.active and not retained, "transport evidence still in use")
926:                 reason = _reclaim_transport(self.directory, owner=self.directory_identity)
927:                 require(reason in {None, "input_uncertain", "evidence_in_use", "owner_unproved",
928:                                    "reclamation_unavailable"}, reason)
929:                 return reason
930:             names = set(os.listdir(fd))
931:             artifacts = {name for name in names if _EVIDENCE_NAME.fullmatch(name)}
932:             for name in artifacts - retained:
933:                 os.unlink(name, dir_fd=fd)
934:             _require_same_directory(self.directory, fd)
935: 
936: 
937: def _evidence_names(result, evidence):
938:     for ref in evidence:
939:         yield Path(ref["path"]).name
940:     for observed in (result, result.get("observation", {})):
941:         if ref := observed.get("image", {}).get("evidence"):
942:             yield Path(ref["path"]).name
943: 
944: 
945: class DispatchCancellation:
946:     """Recheck custody and any request interrupt before dispatch."""
947: 
948:     def __init__(self, admitted, call=None, *, request_scoped=False):
949:         self.admitted = admitted
950:         self.request_scoped = request_scoped
951:         self.interrupted = Event()
952:         self.input_gate = call.bind_input() if call is not None and not request_scoped else None
953:         self.cancelled = False
954:         self._lock = Lock()
955:         self._reason = None
956:         self._native = None
957: 
958:     def attach_native(self, control):
959:         with self._lock:
960:             self._native = control
961:             reason = self._reason
962:         if reason is not None:
963:             getattr(control, reason)()
964: 
965:     def _interrupt(self, reason):
966:         with self._lock:
967:             if self._reason is not None:
968:                 return
969:             self._reason = reason
970:             self.interrupted.set()
971:             control = self._native
972:         if control is not None:
973:             getattr(control, reason)()
974: 
975:     def cancel(self):
976:         self._interrupt("cancel")
977: 
978:     def disconnect(self):
979:         self._interrupt("disconnect")
980: 
981:     def is_set(self):
982:         self.cancelled = (self.cancelled or self.interrupted.is_set() or not self.admitted()
983:                           or (self.input_gate is not None and self.input_gate.refusal() is not None))
984:         return self.cancelled
985: 
986:     def serial_gate(self):
987:         # The console checks once before writing, then polls for proof. Only
988:         # custody can stop that proof collection after the packet is sent.
989:         before_input = True
990: 
991:         def is_set():
992:             nonlocal before_input
993:             if before_input:
994:                 before_input = False
995:                 return self.is_set()
996:             return not self.admitted()
997: 
998:         return SimpleNamespace(is_set=is_set)
999: 
1000: 
1001: @dataclass(frozen=True)
1002: class Settlement:
1003:     """Native receipt and independent effect supplied by a trusted surface adapter."""
1004: 
1005:     control_epoch: int
1006:     evidence: tuple = ()
1007:     native_reply: dict | None = None
1008:     effect: str | None = None
1009:     after: dict | None = None
1010:     goal: str = "not_evaluated"
1011:     text_before: TextSample | None = None
1012:     text_after: TextSample | None = None
1013:     native_body: dict | None = None
1014:     issued_editable: dict | None = None
1015:     view_before: tuple[wire.Frame, SurfaceView] | None = None
1016:     view_after: tuple[wire.Frame, SurfaceView] | None = None
1017:     browser_effect: tuple[str, str] | None = None
1018:     browser_value_sha256: str | None = None
1019:     browser_documents: tuple[str, str] | None = None
1020:     browser_tab_effect: dict | None = None
1021:     browser_dialog: str | None = None
1022:     browser_input_diagnostic: str | None = None
1023:     expected_save: tuple[bytes, ...] = ()
1024:     program_controls: ProgramControls | None = None
1025:     program_target: dict | None = None
1026:     serial_delivery: str | None = None
1027:     serial_proof: dict | None = None
1028:     # Private local facts of a legacy click, kept out of the published proof.
1029:     click_facts: dict | None = None
1030: 
1031: 
1032: _OPEN_REFUSALS = {
1033:     "unsupported_capability": "UNSUPPORTED_CAPABILITY",
1034:     "unsupported_browser_family": "UNSUPPORTED_CAPABILITY",
1035:     "unsupported_browser_url": "UNSUPPORTED_CAPABILITY",
1036:     "executable_replaced": "EXECUTABLE_REPLACED",
1037:     "launcher_unqualified": "LAUNCH_NOT_FOUND",
1038:     "profile_replaced": "LAUNCH_FAILED",
1039:     "profile_source_changed": "LAUNCH_FAILED",
1040:     "profile_unavailable": "LAUNCH_FAILED",
1041:     "profile_path_unproved": "LAUNCH_FAILED",
1042:     "profile_clone_overlap": "LAUNCH_FAILED",
1043:     "profile_clone_entry": "LAUNCH_FAILED",
1044:     "profile_busy": "LAUNCH_FAILED",
1045:     "persistent_profile_in_use": "LAUNCH_FAILED",
1046:     "persistent_profile_locked": "LAUNCH_FAILED",
1047:     "persistent_profile_name": "LAUNCH_FAILED",
1048:     "persistent_profile_outside": "LAUNCH_FAILED",
1049:     "persistent_profile_unavailable": "LAUNCH_FAILED",
1050:     "persistent_profile_unsafe": "LAUNCH_FAILED",
1051:     "placement_unavailable": "UNSUPPORTED_CAPABILITY",
1052:     "ambiguous_window": "AMBIGUOUS_WINDOW",
1053:     "launcher_exited": "LAUNCHER_EXITED",
1054:     "wrong_document": "LAUNCH_FAILED",
1055:     "window_profile_unproved": "WINDOW_UNPROVED",
1056:     "window_unproved": "WINDOW_UNPROVED",
1057:     "browser_window_timeout": "WINDOW_UNPROVED",
1058: }
1059: _BROWSER_OPEN_STAGES = ("profile_source", "profile_clone", "profile_prepare", "browser_launch", "cdp_attach")
1060: 
1061: # The resident reports these before creation or after verified rollback. IPC
1062: # framing and delivery errors can also carry REFUSED, so the status alone is insufficient.
1063: _RESIDENT_OPEN_REFUSALS = {
1064:     "attachment_lost",
1065:     "cdp_event_limit",
1066:     "cdp_read_failed",
1067:     "cdp_send_failed",
1068:     "command_line_unavailable",
1069:     "display_not_ready",
1070:     "display_peer_mismatch",
1071:     "display_unproved",
1072:     "epoch_exhausted",
1073:     "foreign_frame",
1074:     "foreign_or_failed_reply",
1075:     "foreign_target",
1076:     "host_stopping",
1077:     "invalid_cdp_frame",
1078:     "invalid_cdp_reply",
1079:     "invalid_child_group",
1080:     "invalid_client_list",
1081:     "invalid_display_lock",
1082:     "invalid_target_list",
1083:     "metadata_limit",
1084:     "missing_window",
1085:     "profile_clone_depth",
1086:     "profile_clone_timeout",
1087:     "profile_uninitialized",
1088:     "rotated_document",
1089:     "singleton_forward",
1090:     "staging_exists",
1091:     "stale_process",
1092:     "stale_target",
1093:     "target_limit",
1094:     "target_mismatch",
1095:     "unexpected_cdp_frame",
1096:     "window_limit",
1097:     "window_not_viewable",
1098:     "xres_unavailable",
1099:     "xvfb_unavailable",
1100: }
1101: 
1102: _LAUNCH_RECOVERY = {
1103:     "cleanup_pending": "Finish cleanup of the prior session before submitting a new request.",
1104:     "display_busy": "Release the conflicting private display before submitting a new request.",
1105:     "display_occupied": "Release the conflicting private display before submitting a new request.",
1106:     "display_not_ready": "Check the private display startup and submit a new request.",
1107:     "display_peer_mismatch": "Check the private display ownership and submit a new request.",
1108:     "display_reservation_unavailable": (
1109:         "Check access to the private X11 sockets and reservation namespace before submitting a new request."
1110:     ),
1111:     "display_unproved": "Check the private display ownership and submit a new request.",
1112:     "endpoint_unavailable": "Restore the local endpoint and submit a new request.",
1113:     "profile_source_changed": "Repeat discovery for the authorized profile and submit a new clone request.",
1114:     "profile_clone_entry": "Verify the authorized source entries and submit a new clone request.",
1115:     "profile_clone_timeout": "Check access to the authorized source and submit a new clone request.",
1116:     "persistent_profile_in_use": (
1117:         "Another live session holds this persistent profile. Close that session or name another profile, "
1118:         "then submit a new request."
1119:     ),
1120:     "persistent_profile_locked": (
1121:         "Chrome's own lock names a browser that Standpoint cannot prove ended. Close that browser, or remove "
1122:         "SingletonLock from the profile directory once none runs on it, then submit a new request."
1123:     ),
1124:     "persistent_profile_name": (
1125:         "Name the profile with 1 to 64 ASCII letters, digits, dots, underscores or hyphens, starting with a "
1126:         "letter or digit."
1127:     ),
1128:     "persistent_profile_outside": "Name a persistent profile. A user data directory cannot be selected for this mode.",
1129:     "persistent_profile_unavailable": (
1130:         "Check that the account's configuration directory is writable and has free space, then submit a new request."
1131:     ),
1132:     "persistent_profile_unsafe": (
1133:         "Standpoint did not make this profile directory, or it is a link, belongs to another account or is not "
1134:         "mode 0700. Restore it or name another profile."
1135:     ),
1136:     "socket_path_too_long": "Choose a shorter private socket directory using TMPDIR or XDG_RUNTIME_DIR, then submit a new request.",
1137:     "tmpdir_unusable": "Choose an existing, writable and trusted TMPDIR, then submit a new request.",
1138:     "vm_launch_exited": "Check the prepared guest launcher and submit a new request once it stays running.",
1139:     "vm_launch_unavailable": "Check the prepared guest launcher and submit a new request.",
1140:     "vm_pin_mismatch": "Restore the registered VM pins or register a verified revision, then submit a new request.",
1141:     "vm_reserved": "Release the prepared guest reservation before submitting a new request.",
1142:     "kvm_unavailable": "Restore KVM access or select a prepared revision with a supported accelerator, then submit a new request.",
1143: }
1144: # The resident names the stage and the rule that refused a Program's last window candidate.
1145: _PROGRAM_CANDIDATES = {
1146:     "discovery": {"no_candidate", "window_not_viewable", "outside_group_or_no_owner", "invalid_transient",
1147:                   "foreign_transient"},
1148:     "selection": {"ambiguous_window"},
1149:     "readiness": {"candidate_lost", "focus_unproved"},
1150: }
1151: _LAUNCH_NATIVE_REASONS = (
1152:     _OPEN_REFUSALS.keys() | _RESIDENT_OPEN_REFUSALS | _PROGRAM_REFUSALS.keys() | _RESIDENT_PROGRAM_REFUSALS
1153:     | _LAUNCH_RECOVERY.keys() | {
1154:         "cleanup_unproved", "clone_owner_unproved", "deadline", "endpoint_handshake_failed",
1155:         "endpoint_owner_mismatch", "exchange_busy", "foreign_host", "geometry_unproved",
1156:         "invalid_bus_message", "invalid_display", "invalid_endpoint", "invalid_message", "invalid_metadata",
1157:         "invalid_registration", "invalid_run", "invalid_screen", "invalid_secrets_socket", "invalid_seed",
1158:         "launch_failed", "launcher_unavailable", "missing_endpoint", "missing_home", "not_program",
1159:         "profile_account_unavailable", "runtime", "secrets_bus_refused", "secrets_peer_mismatch",
1160:         "seed_mismatch", "session_busy", "session_limit", "staging_cleanup_unproved", "staging_parent_unproved",
1161:         "staging_replaced", "unknown_application",
1162:     }
1163: )
1164: _VM_OPEN_REASONS = {
1165:     "foreign_endpoint_binding", "invalid_ax_socket", "invalid_viewer_directory_mode", "invalid_viewer_runtime",
1166:     "stale_endpoint_revision", "unknown_endpoint", "viewer_bridge_required", "viewer_exited",
1167:     "viewer_generation_changed", "viewer_geometry_changed", "viewer_identity_mismatch", "viewer_missing",
1168:     "viewer_not_ready", "viewer_origin_pin_mismatch", "viewer_peer_mismatch", "viewer_pin_mismatch",
1169:     "viewer_protocol_mismatch", "viewer_unavailable", "viewer_unqualified", "viewer_widget_ambiguous",
1170:     "viewer_widget_bounds", "viewer_widget_missing", "viewer_widget_replaced", "viewer_window_ambiguous",
1171:     "viewer_window_mismatch",
1172:     "vm_console_in_use", "vm_console_unsafe", "vm_identity_unproved", "vm_launch_exited", "vm_launch_unavailable",
1173:     "vm_lock_unsafe", "vm_not_registered", "vm_path_invalid", "vm_pin_mismatch", "vm_pin_unavailable",
1174:     "vm_pin_unsafe", "vm_preparation_id_invalid", "vm_readiness_timeout", "vm_record_digest_mismatch",
1175:     "vm_record_invalid", "vm_record_unsafe", "vm_registry_unsafe", "vm_reserved", "vm_revision_mismatch",
1176:     "vm_viewer_origin_mismatch", "vm_viewer_runtime_unsafe", "kvm_unavailable", "serial_owner_watch_unavailable",
1177:     "viewer_startup_unproved",
1178: }
1179: # The legacy allocator used this cause for exhaustion before a typed exception
1180: # distinguished exhaustion from an unproved probe.
1181: _DISPLAY_OPEN_REASONS = {"display_unavailable": "display_range_exhausted"}
1182: 
1183: _STALE = {"stale_frame", "rotated_document", "foreign_target", "foreign_frame", "stale_browser_target",
1184:           "stale_focus", "focus_mismatch", "target_mismatch", "unsupported_browser_url"}
1185: _BROWSER_INPUT_STALE = _STALE | {"stale_target", "drawable_obscured", "drawable_clipped", "foreign_drawable",
1186:                                  "stale_geometry", "stale_process"}
1187: _BROWSER_SELECT_KEYS = {"down", "up", "home", "end"}
1188: _BROWSER_VALUE_KEYS = {"backspace", "delete", "ctrl+z", "ctrl+y"}
1189: _BROWSER_EDIT_KEYS = _BROWSER_VALUE_KEYS | {"ctrl+a", "ctrl+shift+home", "left", "right", "home", "end"}
1190: _BROWSER_OPTION_REFUSALS = {"browser_option_absent", "browser_option_ambiguous", "browser_option_disabled"}
1191: _CLICK_READ_REFUSAL = re.compile(
1192:     r"cdp_read_failed_pre_(?:doc|project|hover|reproject|input)"
1193:     r"_(?:mouse_move|wait|call|eval|group|hit|node|dom|ax|frames|history|layout|world|focus"
1194:     r"|targets|target|attach|detach|window|bounds|argv|contexts|other"
1195:     r"|page_enable|dom_enable|ax_enable|runtime_on|lifecycle)"
1196:     r"_ack_(?:timeout|io|eof)(?:_t[0-9]{1,4}_b[0-9]{1,4})?"
1197: )
1198: _UNSUPPORTED = {"unsupported_capability", "invalid_browser_text", "unproved_browser_field", "browser_edit_history_unproved",
1199:                 "browser_effect_already_present", "invalid_field_selection"}
1200: _BROWSER_RECAPTURE = {"rotated_document", "late_frame"}
1201: # A Browser document proved unpainted is recaptured inside the request deadline
1202: # and this scaled readiness window. Late paints were measured near 1.5 s.
1203: _VISUAL_READY_SECONDS = 3
1204: _VISUAL_READY_PAUSE = 0.1
1205: # A pending capture skips OCR and mark labels. A painted successor pays for
1206: # them before publication, so a recapture keeps this scaled headroom too. Its
1207: # OCR is also bounded to end before the deadline.
1208: _VISUAL_PAINTED_RESERVE = 0.5
1209: # A successor's OCR stops this scaled interval before the request deadline,
1210: # leaving room for projection, publication and the transport reply.
1211: _VISUAL_PUBLISH_ROOM = 0.25
1212: _VISUAL_PENDING = (BROWSER_FIRST_PAINT_PENDING, BROWSER_VISUAL_PENDING)
1213: _OBSERVE_REFUSALS = {"drawable_clipped", "drawable_obscured", "window_not_viewable", "stale_geometry",
1214:                      "ocr_invalid_lang"}
1215: _PROGRAM_OBSERVE_REFUSALS = _OBSERVE_REFUSALS | {"unjoined_effect", "foreign_focus", "foreign_drawable"}
1216: _BROWSER_OBSERVE_RETRY = {"cdp_read_failed", "child_deadline", "deadline"}
1217: _BROWSER_ATTACHMENT_LOST = {"attachment_lost", "retired_session", "stale_target"}
1218: _BROWSER_OBSERVE_STALE = _STALE | _BROWSER_RECAPTURE
1219: _NATIVE_CANCEL_REASONS = {"cancelled", "disconnected"}
1220: # Unjournaled native proposal refusals from decode or pre-dispatch validation.
1221: _NATIVE_ADMISSION_REFUSALS = frozenset({
1222:     "proposal_too_large", "unsupported_action", "invalid_expectation_region",
1223:     "guest_region_required", "invalid_decision", "unsupported_coordinates",
1224:     "invalid_pointer_gesture", "invalid_scroll_delta", "invalid_drag_path",
1225:     "invalid_guest_gesture", "invalid_browser_click", "invalid_visual_click",
1226:     "invalid_text", "invalid_clipboard_action", "unsupported_chord",
1227:     "invalid_control", "invalid_identifier", "proposal_limit",
1228: })
1229: _TAB_KEYS = {"ctrl+t": "open", "ctrl+w": "close", "ctrl+tab": "switch",
1230:              "alt+left": "back", "alt+right": "forward"}
1231: _DIALOG_KINDS = {"alert", "confirm", "prompt", "beforeunload"}
1232: 
1233: 
1234: class BrowserActionRefused(Exception):
1235:     def __init__(self, code, *, reason=None, delivery_reason=None, next_action=None):
1236:         super().__init__(code)
1237:         self.code = code
1238:         self.error_detail = {"stage": "browser_input", "reason": reason} if reason else None
1239:         if self.error_detail and next_action:
1240:             self.error_detail["next_action"] = next_action
1241:         self.delivery_reason = delivery_reason
1242: 
1243: 
1244: def _is_native_refusal(error):
1245:     if getattr(error, "rc", None) != 2:
1246:         return False
1247:     try:
1248:         from standpoint._native import HostError
1249:     except ImportError:
1250:         return False
1251:     return isinstance(error, HostError)
1252: 
1253: 
1254: def _native_click_detail(error):
1255:     detail = getattr(error, "detail", None)
1256:     code = getattr(error, "code", None)
1257:     if (not isinstance(detail, str) or not isinstance(code, str)
1258:             or not re.fullmatch(r"[a-z][a-z0-9_]{0,63}", code)
1259:             or (code != "delivery_uncertain" and not detail.startswith(f"{code}_"))
1260:             or not re.fullmatch(r"[a-z][a-z0-9_]{0,63}", detail)):
1261:         return None
1262:     return detail if _is_native_refusal(error) else None
1263: 
1264: 
1265: def _native_click_prepress(error):
1266:     detail = _native_click_detail(error)
1267:     if detail is None:
1268:         return None
1269:     code = error.code
1270:     if code == "cdp_read_failed" and _CLICK_READ_REFUSAL.fullmatch(detail):
1271:         return detail
1272:     if code in _BROWSER_INPUT_STALE and detail.startswith(f"{code}_pre_"):
1273:         return detail
1274:     return None
1275: 
1276: 
1277: def _browser_deadline_before_send(error):
1278:     try:
1279:         detail = json.loads(getattr(error, "detail", None))
1280:     except (TypeError, ValueError):
1281:         return False
1282:     # IPC reports where its budget expired. The resident wraps operation
1283:     # faults after a Browser input attempt as delivery_uncertain.
1284:     return (isinstance(detail, dict) and type(detail.get("version")) is int and detail["version"] == 1
1285:             and detail.get("exhausted_phase") in ("connect", "queue", "operation"))
1286: 
1287: 
1288: def _observe_failure(error):
1289:     reason = getattr(error, "code", None)
1290:     if getattr(error, "rc", None) == 2 and isinstance(reason, str):
1291:         detail = {"stage": "browser_observe", "reason": reason, "next_action": "observe"}
1292:         if reason in _BROWSER_OBSERVE_STALE:
1293:             return Outcome(False, "STALE_FRAME", error_detail=detail)
1294:         if reason in _BROWSER_OBSERVE_RETRY:
1295:             return Outcome(False, "REFUSED", error_detail=detail)
1296:         if reason in _BROWSER_ATTACHMENT_LOST:
1297:             return Outcome(False, "REFUSED", error_detail=detail | {"next_action": "inspect_session"})
1298:     if not isinstance(reason, str) or re.fullmatch(r"[a-z][a-z0-9_]{0,63}", reason) is None:
1299:         reason = type(error).__name__
1300:     return Outcome(False, "UNCERTAIN_OUTCOME", error_detail={"stage": "browser_observe", "reason": reason})
1301: 
1302: 
1303: def _observe_refusal(error):
1304:     code = getattr(error, "code", None)
1305:     if getattr(error, "rc", None) == 2 and code in _OBSERVE_REFUSALS:
1306:         return Outcome(False, "REFUSED", error_detail={"stage": "observe", "reason": code})
1307:     return None
1308: 
1309: 
1310: def _program_observe_failure(error):
1311:     reason = None
1312:     for fault in (error, error.__cause__):
1313:         code = _reason(getattr(fault, "code", None), None)
1314:         reason = reason or code
1315:         if getattr(fault, "rc", None) != 2:
1316:             continue
1317:         if code in {"session_busy", "deadline", "child_deadline", "late_frame"}:
1318:             return _hold("observe", code, "observe", retry_after_ms=50)
1319:         if code in _PROGRAM_OBSERVE_REFUSALS:
1320:             return Outcome(False, "REFUSED", error_detail={"stage": "observe", "reason": code})
1321:     return Outcome(False, "UNCERTAIN_OUTCOME",
1322:                    error_detail={"stage": "observe", "reason": reason or "program_observe_failed"})
1323: 
1324: 
1325: _SECRETS = ("secrets_grant", "session_bus", "scope", "route", "proxy_identity", "reason", "password_store_requested",
1326:              "service_owner", "scope_proved", "browser_calls", "keyring_reachability", "diagnosis", "site_decision")
1327: _SECRETS_REMOVAL = ("proxy", "proxy_lifecycle", "socket_absent", "removal_proved")
1328: 
1329: 
1330: _BROWSER_CLOSE_PHASES = (
1331:     ("window_notify", ("sent", "not_sent")),
1332:     ("cdp_release", ("released",)),
1333:     ("profile_idle_after_notify", ("idle", "expired")),
1334:     ("profile_idle_after_owner_term", ("idle", "expired")),
1335:     ("group_term", ("sent", "absent")),
1336:     ("group_term_grace", ("exited", "expired")),
1337:     ("group_reap", ("reaped",)),
1338:     ("profile_cleanup", ("removed", "kept")),
1339: )
1340: _PROGRAM_CLOSE_PHASES = (
1341:     ("program_exit_after_notify", ("exited", "expired")),
1342:     ("group_term_grace", ("exited", "expired")),
1343:     ("escapee_term_grace", ("exited", "expired")),
1344: )
1345: # A process name is the kernel comm the native route already reduced to simple characters.
1346: _PROCESS_NAME = re.compile(r"[A-Za-z0-9 ._-]{1,15}")
1347: _SURVIVOR_CLASSES = ("leader", "member", "escapee")
1348: 
1349: 
1350: def _process_named(pid, name):
1351:     return (type(pid) is int and 1 < pid < 2**31
1352:             and (name is None or (isinstance(name, str) and _PROCESS_NAME.fullmatch(name) is not None)))
1353: 
1354: 
1355: def _close_survivors(rows):
1356:     """Keep only well-formed killed or surviving processes, named by pid, class and comm."""
1357:     if not isinstance(rows, list) or not rows:
1358:         return None
1359:     kept = [{"pid": row["pid"], "class": row["class"], "name": row.get("name")} for row in rows
1360:             if isinstance(row, dict) and row.get("class") in _SURVIVOR_CLASSES
1361:             and _process_named(row.get("pid"), row.get("name"))]
1362:     return kept if len(kept) == len(rows) else None
1363: 
1364: 
```
