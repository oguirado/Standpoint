---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: gt-20261222-p700480
key: rules-coordinator-656
target: wiki
order: P700480
---

Static audit of `standpoint/coordinator.py`, lines 656 to 1364, at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (packet `bench/packets/RULES-048.md`).

- **Row count:** 278
- **Lines read:** 656 to 1364 (inclusive, complete packet `RULES-048.md`)
- **Reference:** `[CITED] standpoint/coordinator.py:656-1364@4b468c5291efde39b51033d6cfc61c14c48cd03c`

## 1. Refusal, input-stop, uncertain, and unproved rules

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `_pending_verification` | `"proposal_unavailable"` / `"inspect_session"` | 757 | proposal is None during verification lookup | after input | not stated | no |
| `_pending_verification` | `"proposal_pending"` / `"wait_verify"` | 758 | proposal exists but verification result is still pending | after input | not stated | no |
| `_ClosedSession.admits` | `False` | 779 | op is WAIT_VERIFY and proposal is missing or context differs | after input | keep verification receipts bound to closed session context (docstring 765) | no |
| `_ClosedSession.admits` | `False` | 780 | op is not SESSION_CLOSE or context differs from close_context | no input at all | keep close receipts bound to closed session context (docstring 765) | no |
| `_ClosedSession.matches_replay` | `False` | 784 | op is not SESSION_CLOSE or admits(request) is false | no input at all | journal replay matching for closed sessions (docstring 765) | no |
| `_TransportJournal._uncertain` | `"UNCERTAIN_OUTCOME"` | 845 | code is UNCERTAIN_OUTCOME for PROPOSE, SESSION_OPEN, SESSION_CLOSE or SESSION_RESUME | after input | prevents retiring observation claims or trimming replay rows (lines 839, 881) | no |
| `_TransportJournal._uncertain` | `"pending"` | 847 | result status is pending (returns claimed boolean) | after input | prevents retiring observation claims or trimming replay rows while claimed (lines 839, 881) | no |
| `_TransportJournal._uncertain` | `"INPUT_UNCERTAIN"`, `"RUN_REPLY_UNCERTAIN"`, `"unknown"` | 849 | PROPOSE/WAIT_VERIFY/RUN has uncertain code or delivery status unknown | after input | prevents retiring observation claims or trimming replay rows (lines 839, 881) | no |
| `_TransportJournal.retention` | `"teardown_unproved"` | 861 | transport_sessions contains any row with input_uncertain != 1 | no input at all | not stated | no |
| `_TransportJournal.retention` | `"input_uncertain"` | 863 | transport_sessions contains any row (input_uncertain == 1) | after input | not stated | no |
| `_TransportJournal.retention` | `"input_uncertain"` | 866 | any requests row has reply None or _uncertain(reply) is true | after input | not stated | no |
| `_TransportJournal.retention` | `"input_uncertain"` | 868 | observation_claims table is non-empty | after input | not stated | no |
| `_TransportEvidence.sweep` | `"transport evidence still in use"` | 925 | shutdown is true while active or retained evidence refs remain | no input at all | not stated | no |
| `_TransportEvidence.sweep` | `{None, "input_uncertain", "evidence_in_use", "owner_unproved", "reclamation_unavailable"}` | 927 | shutdown is true and _reclaim_transport returns an unexpected reason | no input at all | not stated | no |
| `DispatchCancellation.is_set` | `self.cancelled = True` | 982 | already cancelled, interrupted, not admitted, or input_gate.refusal() is non-None | before input | recheck custody and any request interrupt before dispatch (docstring 946) | no |
| `DispatchCancellation.serial_gate` | `self.is_set()` | 995 | first call before serial console write checks full cancellation state | before input | console checks once before writing (comment 987) | no |
| `DispatchCancellation.serial_gate` | `not self.admitted()` | 996 | subsequent calls after write check only custody admission | after input | only custody can stop proof collection after packet is sent (comment 987-988) | no |
| `_OPEN_REFUSALS` | `"unsupported_capability": "UNSUPPORTED_CAPABILITY"` | 1033 | open refusal -> UNSUPPORTED_CAPABILITY | before input | not stated | no |
| `_OPEN_REFUSALS` | `"unsupported_browser_family": "UNSUPPORTED_CAPABILITY"` | 1034 | open refusal -> UNSUPPORTED_CAPABILITY | before input | not stated | yes (browser) |
| `_OPEN_REFUSALS` | `"unsupported_browser_url": "UNSUPPORTED_CAPABILITY"` | 1035 | open refusal -> UNSUPPORTED_CAPABILITY | before input | not stated | yes (browser) |
| `_OPEN_REFUSALS` | `"executable_replaced": "EXECUTABLE_REPLACED"` | 1036 | open refusal -> EXECUTABLE_REPLACED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"launcher_unqualified": "LAUNCH_NOT_FOUND"` | 1037 | open refusal -> LAUNCH_NOT_FOUND | before input | not stated | no |
| `_OPEN_REFUSALS` | `"profile_replaced": "LAUNCH_FAILED"` | 1038 | open refusal -> LAUNCH_FAILED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"profile_source_changed": "LAUNCH_FAILED"` | 1039 | open refusal -> LAUNCH_FAILED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"profile_unavailable": "LAUNCH_FAILED"` | 1040 | open refusal -> LAUNCH_FAILED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"profile_path_unproved": "LAUNCH_FAILED"` | 1041 | open refusal -> LAUNCH_FAILED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"profile_clone_overlap": "LAUNCH_FAILED"` | 1042 | open refusal -> LAUNCH_FAILED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"profile_clone_entry": "LAUNCH_FAILED"` | 1043 | open refusal -> LAUNCH_FAILED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"profile_busy": "LAUNCH_FAILED"` | 1044 | open refusal -> LAUNCH_FAILED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"persistent_profile_in_use": "LAUNCH_FAILED"` | 1045 | open refusal -> LAUNCH_FAILED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"persistent_profile_locked": "LAUNCH_FAILED"` | 1046 | open refusal -> LAUNCH_FAILED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"persistent_profile_name": "LAUNCH_FAILED"` | 1047 | open refusal -> LAUNCH_FAILED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"persistent_profile_outside": "LAUNCH_FAILED"` | 1048 | open refusal -> LAUNCH_FAILED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"persistent_profile_unavailable": "LAUNCH_FAILED"` | 1049 | open refusal -> LAUNCH_FAILED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"persistent_profile_unsafe": "LAUNCH_FAILED"` | 1050 | open refusal -> LAUNCH_FAILED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"placement_unavailable": "UNSUPPORTED_CAPABILITY"` | 1051 | open refusal -> UNSUPPORTED_CAPABILITY | before input | not stated | no |
| `_OPEN_REFUSALS` | `"ambiguous_window": "AMBIGUOUS_WINDOW"` | 1052 | open refusal -> AMBIGUOUS_WINDOW | before input | not stated | no |
| `_OPEN_REFUSALS` | `"launcher_exited": "LAUNCHER_EXITED"` | 1053 | open refusal -> LAUNCHER_EXITED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"wrong_document": "LAUNCH_FAILED"` | 1054 | open refusal -> LAUNCH_FAILED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"window_profile_unproved": "WINDOW_UNPROVED"` | 1055 | open refusal -> WINDOW_UNPROVED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"window_unproved": "WINDOW_UNPROVED"` | 1056 | open refusal -> WINDOW_UNPROVED | before input | not stated | no |
| `_OPEN_REFUSALS` | `"browser_window_timeout": "WINDOW_UNPROVED"` | 1057 | open refusal -> WINDOW_UNPROVED | before input | not stated | yes (browser) |
| `_RESIDENT_OPEN_REFUSALS` | `"attachment_lost"` | 1064 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"cdp_event_limit"` | 1065 | resident open refusal | before input | before creation or after rollback (1061-1062) | yes (CDP) |
| `_RESIDENT_OPEN_REFUSALS` | `"cdp_read_failed"` | 1066 | resident open refusal | before input | before creation or after rollback (1061-1062) | yes (CDP) |
| `_RESIDENT_OPEN_REFUSALS` | `"cdp_send_failed"` | 1067 | resident open refusal | before input | before creation or after rollback (1061-1062) | yes (CDP) |
| `_RESIDENT_OPEN_REFUSALS` | `"command_line_unavailable"` | 1068 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"display_not_ready"` | 1069 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"display_peer_mismatch"` | 1070 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"display_unproved"` | 1071 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"epoch_exhausted"` | 1072 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"foreign_frame"` | 1073 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"foreign_or_failed_reply"` | 1074 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"foreign_target"` | 1075 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"host_stopping"` | 1076 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"invalid_cdp_frame"` | 1077 | resident open refusal | before input | before creation or after rollback (1061-1062) | yes (CDP) |
| `_RESIDENT_OPEN_REFUSALS` | `"invalid_cdp_reply"` | 1078 | resident open refusal | before input | before creation or after rollback (1061-1062) | yes (CDP) |
| `_RESIDENT_OPEN_REFUSALS` | `"invalid_child_group"` | 1079 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"invalid_client_list"` | 1080 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"invalid_display_lock"` | 1081 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"invalid_target_list"` | 1082 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"metadata_limit"` | 1083 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"missing_window"` | 1084 | resident open refusal | before input | before creation or after rollback (1061-1062) | yes (window) |
| `_RESIDENT_OPEN_REFUSALS` | `"profile_clone_depth"` | 1085 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"profile_clone_timeout"` | 1086 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"profile_uninitialized"` | 1087 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"rotated_document"` | 1088 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"singleton_forward"` | 1089 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"staging_exists"` | 1090 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"stale_process"` | 1091 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"stale_target"` | 1092 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"target_limit"` | 1093 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"target_mismatch"` | 1094 | resident open refusal | before input | before creation or after rollback (1061-1062) | no |
| `_RESIDENT_OPEN_REFUSALS` | `"unexpected_cdp_frame"` | 1095 | resident open refusal | before input | before creation or after rollback (1061-1062) | yes (CDP) |
| `_RESIDENT_OPEN_REFUSALS` | `"window_limit"` | 1096 | resident open refusal | before input | before creation or after rollback (1061-1062) | yes (window) |
| `_RESIDENT_OPEN_REFUSALS` | `"window_not_viewable"` | 1097 | resident open refusal | before input | before creation or after rollback (1061-1062) | yes (window) |
| `_RESIDENT_OPEN_REFUSALS` | `"xres_unavailable"` | 1098 | resident open refusal | before input | before creation or after rollback (1061-1062) | yes (XRes) |
| `_RESIDENT_OPEN_REFUSALS` | `"xvfb_unavailable"` | 1099 | resident open refusal | before input | before creation or after rollback (1061-1062) | yes (Xvfb) |
| `_LAUNCH_RECOVERY` | `"cleanup_pending"` | 1103 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"display_busy"` | 1104 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"display_occupied"` | 1105 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"display_not_ready"` | 1106 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"display_peer_mismatch"` | 1107 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"display_reservation_unavailable"` | 1108 | launch refusal with recovery text | before input | recovery text for launch failure | yes (X11) |
| `_LAUNCH_RECOVERY` | `"display_unproved"` | 1111 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"endpoint_unavailable"` | 1112 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"profile_source_changed"` | 1113 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"profile_clone_entry"` | 1114 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"profile_clone_timeout"` | 1115 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"persistent_profile_in_use"` | 1116 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"persistent_profile_locked"` | 1120 | launch refusal with recovery text | before input | recovery text for launch failure | yes (Chrome) |
| `_LAUNCH_RECOVERY` | `"persistent_profile_name"` | 1124 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"persistent_profile_outside"` | 1128 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"persistent_profile_unavailable"` | 1129 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"persistent_profile_unsafe"` | 1132 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"socket_path_too_long"` | 1136 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"tmpdir_unusable"` | 1137 | launch refusal with recovery text | before input | recovery text for launch failure | no |
| `_LAUNCH_RECOVERY` | `"vm_launch_exited"` | 1138 | launch refusal with recovery text | before input | recovery text for launch failure | yes (VM) |
| `_LAUNCH_RECOVERY` | `"vm_launch_unavailable"` | 1139 | launch refusal with recovery text | before input | recovery text for launch failure | yes (VM) |
| `_LAUNCH_RECOVERY` | `"vm_pin_mismatch"` | 1140 | launch refusal with recovery text | before input | recovery text for launch failure | yes (VM) |
| `_LAUNCH_RECOVERY` | `"vm_reserved"` | 1141 | launch refusal with recovery text | before input | recovery text for launch failure | yes (VM) |
| `_LAUNCH_RECOVERY` | `"kvm_unavailable"` | 1142 | launch refusal with recovery text | before input | recovery text for launch failure | yes (KVM) |
| `_PROGRAM_CANDIDATES` | `"no_candidate"` | 1146 | discovery stage: no window candidate | before input | names stage and rule that refused a Program's last window candidate (comment 1144) | yes (Program window) |
| `_PROGRAM_CANDIDATES` | `"window_not_viewable"` | 1146 | discovery stage: window candidate is not viewable | before input | names stage and rule that refused a Program's last window candidate (comment 1144) | yes (Program window) |
| `_PROGRAM_CANDIDATES` | `"outside_group_or_no_owner"` | 1146 | discovery stage: candidate outside group or has no owner | before input | names stage and rule that refused a Program's last window candidate (comment 1144) | yes (Program window) |
| `_PROGRAM_CANDIDATES` | `"invalid_transient"` | 1146 | discovery stage: candidate has invalid transient | before input | names stage and rule that refused a Program's last window candidate (comment 1144) | yes (Program window) |
| `_PROGRAM_CANDIDATES` | `"foreign_transient"` | 1147 | discovery stage: candidate has foreign transient | before input | names stage and rule that refused a Program's last window candidate (comment 1144) | yes (Program window) |
| `_PROGRAM_CANDIDATES` | `"ambiguous_window"` | 1148 | selection stage: window candidate is ambiguous | before input | names stage and rule that refused a Program's last window candidate (comment 1144) | yes (Program window) |
| `_PROGRAM_CANDIDATES` | `"candidate_lost"` | 1149 | readiness stage: window candidate was lost | before input | names stage and rule that refused a Program's last window candidate (comment 1144) | yes (Program window) |
| `_PROGRAM_CANDIDATES` | `"focus_unproved"` | 1149 | readiness stage: window candidate focus unproved | before input | names stage and rule that refused a Program's last window candidate (comment 1144) | yes (Program window) |
| `_LAUNCH_NATIVE_REASONS` | `"cleanup_unproved"` | 1154 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"clone_owner_unproved"` | 1154 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"deadline"` | 1154 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"endpoint_handshake_failed"` | 1154 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"endpoint_owner_mismatch"` | 1155 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"exchange_busy"` | 1155 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"foreign_host"` | 1155 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"geometry_unproved"` | 1155 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"invalid_bus_message"` | 1156 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"invalid_display"` | 1156 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"invalid_endpoint"` | 1156 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"invalid_message"` | 1156 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"invalid_metadata"` | 1156 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"invalid_registration"` | 1157 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"invalid_run"` | 1157 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"invalid_screen"` | 1157 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"invalid_secrets_socket"` | 1157 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"invalid_seed"` | 1157 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"launch_failed"` | 1158 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"launcher_unavailable"` | 1158 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"missing_endpoint"` | 1158 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"missing_home"` | 1158 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"not_program"` | 1158 | native launch refusal reason | before input | not stated | yes (Program) |
| `_LAUNCH_NATIVE_REASONS` | `"profile_account_unavailable"` | 1159 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"runtime"` | 1159 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"secrets_bus_refused"` | 1159 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"secrets_peer_mismatch"` | 1159 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"seed_mismatch"` | 1160 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"session_busy"` | 1160 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"session_limit"` | 1160 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"staging_cleanup_unproved"` | 1160 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"staging_parent_unproved"` | 1160 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"staging_replaced"` | 1161 | native launch refusal reason | before input | not stated | no |
| `_LAUNCH_NATIVE_REASONS` | `"unknown_application"` | 1161 | native launch refusal reason | before input | not stated | no |
| `_VM_OPEN_REASONS` | `"foreign_endpoint_binding"` | 1165 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"invalid_ax_socket"` | 1165 | VM/viewer open refusal reason | before input | not stated | yes (AX) |
| `_VM_OPEN_REASONS` | `"invalid_viewer_directory_mode"` | 1165 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"invalid_viewer_runtime"` | 1165 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"stale_endpoint_revision"` | 1166 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"unknown_endpoint"` | 1166 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"viewer_bridge_required"` | 1166 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_exited"` | 1166 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_generation_changed"` | 1167 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_geometry_changed"` | 1167 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_identity_mismatch"` | 1167 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_missing"` | 1167 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_not_ready"` | 1168 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_origin_pin_mismatch"` | 1168 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_peer_mismatch"` | 1168 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_pin_mismatch"` | 1168 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_protocol_mismatch"` | 1169 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_unavailable"` | 1169 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_unqualified"` | 1169 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_widget_ambiguous"` | 1169 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_widget_bounds"` | 1170 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_widget_missing"` | 1170 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_widget_replaced"` | 1170 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_window_ambiguous"` | 1170 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"viewer_window_mismatch"` | 1171 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"vm_console_in_use"` | 1172 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_console_unsafe"` | 1172 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_identity_unproved"` | 1172 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_launch_exited"` | 1172 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_launch_unavailable"` | 1172 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_lock_unsafe"` | 1173 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_not_registered"` | 1173 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_path_invalid"` | 1173 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_pin_mismatch"` | 1173 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_pin_unavailable"` | 1173 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_pin_unsafe"` | 1174 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_preparation_id_invalid"` | 1174 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_readiness_timeout"` | 1174 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_record_digest_mismatch"` | 1174 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_record_invalid"` | 1175 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_record_unsafe"` | 1175 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_registry_unsafe"` | 1175 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_reserved"` | 1175 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_revision_mismatch"` | 1175 | VM/viewer open refusal reason | before input | not stated | yes (VM) |
| `_VM_OPEN_REASONS` | `"vm_viewer_origin_mismatch"` | 1176 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"vm_viewer_runtime_unsafe"` | 1176 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_VM_OPEN_REASONS` | `"kvm_unavailable"` | 1176 | VM/viewer open refusal reason | before input | not stated | yes (KVM) |
| `_VM_OPEN_REASONS` | `"serial_owner_watch_unavailable"` | 1176 | VM/viewer open refusal reason | before input | not stated | yes (serial) |
| `_VM_OPEN_REASONS` | `"viewer_startup_unproved"` | 1177 | VM/viewer open refusal reason | before input | not stated | yes (viewer) |
| `_DISPLAY_OPEN_REASONS` | `"display_unavailable": "display_range_exhausted"` | 1181 | legacy allocator display exhaustion reason mapping | before input | distinguished exhaustion from an unproved probe (comment 1179-1180) | no |
| `_STALE` | `"stale_frame"` | 1183 | stale state refusal reason | before input | not stated | no |
| `_STALE` | `"rotated_document"` | 1183 | stale state refusal reason | before input | not stated | no |
| `_STALE` | `"foreign_target"` | 1183 | stale state refusal reason | before input | not stated | no |
| `_STALE` | `"foreign_frame"` | 1183 | stale state refusal reason | before input | not stated | no |
| `_STALE` | `"stale_browser_target"` | 1183 | stale state refusal reason | before input | not stated | yes (browser) |
| `_STALE` | `"stale_focus"` | 1184 | stale state refusal reason | before input | not stated | no |
| `_STALE` | `"focus_mismatch"` | 1184 | stale state refusal reason | before input | not stated | no |
| `_STALE` | `"target_mismatch"` | 1184 | stale state refusal reason | before input | not stated | no |
| `_STALE` | `"unsupported_browser_url"` | 1184 | stale state refusal reason | before input | not stated | yes (browser) |
| `_BROWSER_INPUT_STALE` | `"stale_target"` | 1185 | additional browser input stale refusal reason | before input | not stated | yes (browser) |
| `_BROWSER_INPUT_STALE` | `"drawable_obscured"` | 1185 | additional browser input stale refusal reason | before input | not stated | yes (browser) |
| `_BROWSER_INPUT_STALE` | `"drawable_clipped"` | 1185 | additional browser input stale refusal reason | before input | not stated | yes (browser) |
| `_BROWSER_INPUT_STALE` | `"foreign_drawable"` | 1185 | additional browser input stale refusal reason | before input | not stated | yes (browser) |
| `_BROWSER_INPUT_STALE` | `"stale_geometry"` | 1186 | additional browser input stale refusal reason | before input | not stated | yes (browser) |
| `_BROWSER_INPUT_STALE` | `"stale_process"` | 1186 | additional browser input stale refusal reason | before input | not stated | yes (browser) |
| `_BROWSER_OPTION_REFUSALS` | `"browser_option_absent"` | 1190 | browser select option refusal reason | before input | not stated | yes (browser) |
| `_BROWSER_OPTION_REFUSALS` | `"browser_option_ambiguous"` | 1190 | browser select option refusal reason | before input | not stated | yes (browser) |
| `_BROWSER_OPTION_REFUSALS` | `"browser_option_disabled"` | 1190 | browser select option refusal reason | before input | not stated | yes (browser) |
| `_CLICK_READ_REFUSAL` | `r"cdp_read_failed_pre_(?:doc|project|hover|reproject|input)..."` | 1191 | compiled regex matching pre-press CDP read refusal details | before input | not stated | yes (CDP) |
| `_UNSUPPORTED` | `"unsupported_capability"` | 1198 | unsupported capability or field refusal reason | before input | not stated | no |
| `_UNSUPPORTED` | `"invalid_browser_text"` | 1198 | unsupported capability or field refusal reason | before input | not stated | yes (browser) |
| `_UNSUPPORTED` | `"unproved_browser_field"` | 1198 | unsupported capability or field refusal reason | before input | not stated | yes (browser) |
| `_UNSUPPORTED` | `"browser_edit_history_unproved"` | 1198 | unsupported capability or field refusal reason | before input | not stated | yes (browser) |
| `_UNSUPPORTED` | `"browser_effect_already_present"` | 1199 | unsupported capability or field refusal reason | before input | not stated | yes (browser) |
| `_UNSUPPORTED` | `"invalid_field_selection"` | 1199 | unsupported capability or field refusal reason | before input | not stated | no |
| `_BROWSER_RECAPTURE` | `"rotated_document"` | 1200 | browser frame reason triggering recapture | after input | not stated | yes (browser) |
| `_BROWSER_RECAPTURE` | `"late_frame"` | 1200 | browser frame reason triggering recapture | after input | not stated | yes (browser) |
| `_OBSERVE_REFUSALS` | `"drawable_clipped"` | 1213 | observation refusal reason | no input at all | not stated | no |
| `_OBSERVE_REFUSALS` | `"drawable_obscured"` | 1213 | observation refusal reason | no input at all | not stated | no |
| `_OBSERVE_REFUSALS` | `"window_not_viewable"` | 1213 | observation refusal reason | no input at all | not stated | yes (window) |
| `_OBSERVE_REFUSALS` | `"stale_geometry"` | 1213 | observation refusal reason | no input at all | not stated | no |
| `_OBSERVE_REFUSALS` | `"ocr_invalid_lang"` | 1214 | observation refusal reason | no input at all | not stated | no |
| `_PROGRAM_OBSERVE_REFUSALS` | `"unjoined_effect"` | 1215 | additional Program observation refusal reason | no input at all | not stated | yes (Program) |
| `_PROGRAM_OBSERVE_REFUSALS` | `"foreign_focus"` | 1215 | additional Program observation refusal reason | no input at all | not stated | yes (Program) |
| `_PROGRAM_OBSERVE_REFUSALS` | `"foreign_drawable"` | 1215 | additional Program observation refusal reason | no input at all | not stated | yes (Program) |
| `_BROWSER_OBSERVE_RETRY` | `"cdp_read_failed"` | 1216 | browser observe reason mapped to retryable REFUSED | no input at all | not stated | yes (CDP) |
| `_BROWSER_OBSERVE_RETRY` | `"child_deadline"` | 1216 | browser observe reason mapped to retryable REFUSED | no input at all | not stated | no |
| `_BROWSER_OBSERVE_RETRY` | `"deadline"` | 1216 | browser observe reason mapped to retryable REFUSED | no input at all | not stated | no |
| `_BROWSER_ATTACHMENT_LOST` | `"attachment_lost"` | 1217 | browser observe reason mapped to REFUSED inspect_session | no input at all | not stated | yes (browser) |
| `_BROWSER_ATTACHMENT_LOST` | `"retired_session"` | 1217 | browser observe reason mapped to REFUSED inspect_session | no input at all | not stated | yes (browser) |
| `_BROWSER_ATTACHMENT_LOST` | `"stale_target"` | 1217 | browser observe reason mapped to REFUSED inspect_session | no input at all | not stated | yes (browser) |
| `_NATIVE_CANCEL_REASONS` | `"cancelled"` | 1219 | native cancellation reason | before input | not stated | no |
| `_NATIVE_CANCEL_REASONS` | `"disconnected"` | 1219 | native cancellation reason | before input | not stated | no |
| `_NATIVE_ADMISSION_REFUSALS` | `"proposal_too_large"` | 1222 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | no |
| `_NATIVE_ADMISSION_REFUSALS` | `"unsupported_action"` | 1222 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | no |
| `_NATIVE_ADMISSION_REFUSALS` | `"invalid_expectation_region"` | 1222 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | no |
| `_NATIVE_ADMISSION_REFUSALS` | `"guest_region_required"` | 1223 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | yes (guest) |
| `_NATIVE_ADMISSION_REFUSALS` | `"invalid_decision"` | 1223 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | no |
| `_NATIVE_ADMISSION_REFUSALS` | `"unsupported_coordinates"` | 1223 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | no |
| `_NATIVE_ADMISSION_REFUSALS` | `"invalid_pointer_gesture"` | 1224 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | no |
| `_NATIVE_ADMISSION_REFUSALS` | `"invalid_scroll_delta"` | 1224 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | no |
| `_NATIVE_ADMISSION_REFUSALS` | `"invalid_drag_path"` | 1224 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | no |
| `_NATIVE_ADMISSION_REFUSALS` | `"invalid_guest_gesture"` | 1225 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | yes (guest) |
| `_NATIVE_ADMISSION_REFUSALS` | `"invalid_browser_click"` | 1225 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | yes (browser) |
| `_NATIVE_ADMISSION_REFUSALS` | `"invalid_visual_click"` | 1225 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | no |
| `_NATIVE_ADMISSION_REFUSALS` | `"invalid_text"` | 1226 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | no |
| `_NATIVE_ADMISSION_REFUSALS` | `"invalid_clipboard_action"` | 1226 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | no |
| `_NATIVE_ADMISSION_REFUSALS` | `"unsupported_chord"` | 1226 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | no |
| `_NATIVE_ADMISSION_REFUSALS` | `"invalid_control"` | 1227 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | no |
| `_NATIVE_ADMISSION_REFUSALS` | `"invalid_identifier"` | 1227 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | no |
| `_NATIVE_ADMISSION_REFUSALS` | `"proposal_limit"` | 1227 | unjournaled decode/pre-dispatch refusal | before input | unjournaled pre-dispatch check (1220) | no |
| `_is_native_refusal` | `False` | 1245 | error.rc is not 2 | no input at all | not stated | no |
| `_is_native_refusal` | `False` | 1249 | ImportError importing standpoint._native.HostError | no input at all | not stated | no |
| `_is_native_refusal` | `False` | 1251 | error is not an instance of HostError | no input at all | not stated | no |
| `_native_click_detail` | `None` | 1257 | detail or code fails type, regex, or prefix check (except delivery_uncertain) | after input | not stated | no |
| `_native_click_detail` | `None` | 1262 | _is_native_refusal(error) is false | after input | not stated | no |
| `_native_click_prepress` | `None` | 1268 | _native_click_detail(error) is None | before input | not stated | no |
| `_native_click_prepress` | `"cdp_read_failed"` / `_CLICK_READ_REFUSAL` | 1270 | code is cdp_read_failed and detail matches pre-press regex | before input | not stated | yes (CDP) |
| `_native_click_prepress` | `code in _BROWSER_INPUT_STALE` / `f"{code}_pre_"` | 1272 | code is in _BROWSER_INPUT_STALE and detail starts with code_pre_ | before input | not stated | yes (browser) |
| `_native_click_prepress` | `None` | 1274 | error does not match any pre-press refusal pattern | after input | not stated | no |
| `_browser_deadline_before_send` | `False` | 1280 | error.detail is not valid JSON (TypeError or ValueError) | before input | not stated | yes (browser) |
| `_browser_deadline_before_send` | `False` | 1284 | detail dict lacks int version==1 or exhausted_phase in connect/queue/operation | before input | resident wraps post-attempt faults as delivery_uncertain (comment 1282-1283) | yes (browser) |
| `_observe_failure` | `"STALE_FRAME"` | 1293 | rc==2, reason is str and in _BROWSER_OBSERVE_STALE | no input at all | not stated | yes (browser) |
| `_observe_failure` | `"REFUSED"` (`next_action: "observe"`) | 1295 | rc==2, reason is str and in _BROWSER_OBSERVE_RETRY | no input at all | not stated | yes (browser) |
| `_observe_failure` | `"REFUSED"` (`next_action: "inspect_session"`) | 1297 | rc==2, reason is str and in _BROWSER_ATTACHMENT_LOST | no input at all | not stated | yes (browser) |
| `_observe_failure` | `"UNCERTAIN_OUTCOME"` | 1300 | any other browser observe error (falls back to exception class name) | no input at all | not stated | yes (browser) |
| `_observe_refusal` | `"REFUSED"` | 1306 | rc==2 and code in _OBSERVE_REFUSALS | no input at all | not stated | no |
| `_observe_refusal` | `None` | 1307 | error is not a recognized observe refusal | no input at all | not stated | no |
| `_program_observe_failure` | `_hold("observe", code, "observe", retry_after_ms=50)` | 1318 | rc==2 and code in {session_busy, deadline, child_deadline, late_frame} | no input at all | not stated | yes (Program) |
| `_program_observe_failure` | `"REFUSED"` | 1320 | rc==2 and code in _PROGRAM_OBSERVE_REFUSALS | no input at all | not stated | yes (Program) |
| `_program_observe_failure` | `"UNCERTAIN_OUTCOME"` (`"program_observe_failed"`) | 1321 | neither error nor __cause__ matched hold or refusal rules | no input at all | not stated | yes (Program) |
| `_process_named` | `False` | 1351 | pid not int in (1, 2**31) or name fails _PROCESS_NAME regex | no input at all | kernel comm reduced to simple characters (comment 1345) | no |
| `_close_survivors` | `None` | 1358 | rows is not a non-empty list | no input at all | keep only well-formed killed or surviving processes (docstring 1356) | no |
| `_close_survivors` | `None` | 1362 | any row is not a valid dict with allowed class and _process_named | no input at all | keep only well-formed killed or surviving processes (docstring 1356) | no |

## 2. Places that check the same thing twice (pairs of lines)

### Executable / logic duplicate checks
- `780` & `784`: `_ClosedSession.admits` checks `request["op"] == SESSION_CLOSE` (line 780) and `_ClosedSession.matches_replay` checks `request["op"] == SESSION_CLOSE` before calling `self.admits(request)` (line 784).
- `982` & `995`: `DispatchCancellation.serial_gate` calls `self.is_set()` on the first check (line 995), which repeats `self.admitted()` (line 982); subsequent calls check `not self.admitted()` directly (line 996).
- `1245` & `1290`: `getattr(error, "rc", None) != 2` in `_is_native_refusal` (line 1245) and `getattr(error, "rc", None) == 2` in `_observe_failure` (line 1290).
- `1245` & `1305`: `getattr(error, "rc", None) != 2` in `_is_native_refusal` (line 1245) and `getattr(error, "rc", None) == 2` in `_observe_refusal` (line 1305).
- `1245` & `1315`: `getattr(error, "rc", None) != 2` in `_is_native_refusal` (line 1245) and `getattr(fault, "rc", None) != 2` in `_program_observe_failure` (line 1315).
- `1258` & `1298`: identifier regex `r"[a-z][a-z0-9_]{0,63}"` checked in `_native_click_detail` (line 1258) and again in `_observe_failure` (line 1298).
- `1295` & `1317`: `_observe_failure` handles `deadline` and `child_deadline` via `_BROWSER_OBSERVE_RETRY` (line 1295), and `_program_observe_failure` checks `"deadline"` and `"child_deadline"` separately in a literal set (line 1317).
- `1292` & `1317`: `_observe_failure` checks `late_frame` via `_BROWSER_OBSERVE_STALE` (line 1292), and `_program_observe_failure` checks `"late_frame"` separately in a literal set (line 1317).
- `1305` & `1319`: `_observe_refusal` checks `code in _OBSERVE_REFUSALS` (line 1305) and `_program_observe_failure` checks `code in _PROGRAM_OBSERVE_REFUSALS` (line 1319), which unions `_OBSERVE_REFUSALS`.

### Duplicate refusal literals across sets and dicts
- `1033` & `1198`: `"unsupported_capability"` in `_OPEN_REFUSALS` and `_UNSUPPORTED`.
- `1035` & `1184`: `"unsupported_browser_url"` in `_OPEN_REFUSALS` and `_STALE`.
- `1039` & `1113`: `"profile_source_changed"` in `_OPEN_REFUSALS` and `_LAUNCH_RECOVERY`.
- `1043` & `1114`: `"profile_clone_entry"` in `_OPEN_REFUSALS` and `_LAUNCH_RECOVERY`.
- `1045` & `1116`: `"persistent_profile_in_use"` in `_OPEN_REFUSALS` and `_LAUNCH_RECOVERY`.
- `1046` & `1120`: `"persistent_profile_locked"` in `_OPEN_REFUSALS` and `_LAUNCH_RECOVERY`.
- `1047` & `1124`: `"persistent_profile_name"` in `_OPEN_REFUSALS` and `_LAUNCH_RECOVERY`.
- `1048` & `1128`: `"persistent_profile_outside"` in `_OPEN_REFUSALS` and `_LAUNCH_RECOVERY`.
- `1049` & `1129`: `"persistent_profile_unavailable"` in `_OPEN_REFUSALS` and `_LAUNCH_RECOVERY`.
- `1050` & `1132`: `"persistent_profile_unsafe"` in `_OPEN_REFUSALS` and `_LAUNCH_RECOVERY`.
- `1052` & `1148`: `"ambiguous_window"` in `_OPEN_REFUSALS` and `_PROGRAM_CANDIDATES`.
- `1064` & `1217`: `"attachment_lost"` in `_RESIDENT_OPEN_REFUSALS` and `_BROWSER_ATTACHMENT_LOST`.
- `1066` & `1216`: `"cdp_read_failed"` in `_RESIDENT_OPEN_REFUSALS` and `_BROWSER_OBSERVE_RETRY`.
- `1069` & `1106`: `"display_not_ready"` in `_RESIDENT_OPEN_REFUSALS` and `_LAUNCH_RECOVERY`.
- `1070` & `1107`: `"display_peer_mismatch"` in `_RESIDENT_OPEN_REFUSALS` and `_LAUNCH_RECOVERY`.
- `1071` & `1111`: `"display_unproved"` in `_RESIDENT_OPEN_REFUSALS` and `_LAUNCH_RECOVERY`.
- `1073` & `1183`: `"foreign_frame"` in `_RESIDENT_OPEN_REFUSALS` and `_STALE`.
- `1075` & `1183`: `"foreign_target"` in `_RESIDENT_OPEN_REFUSALS` and `_STALE`.
- `1086` & `1115`: `"profile_clone_timeout"` in `_RESIDENT_OPEN_REFUSALS` and `_LAUNCH_RECOVERY`.
- `1088` & `1183`: `"rotated_document"` in `_RESIDENT_OPEN_REFUSALS` and `_STALE` (also `1088` & `1200`, `1183` & `1200` with `_BROWSER_RECAPTURE`).
- `1091` & `1186`: `"stale_process"` in `_RESIDENT_OPEN_REFUSALS` and `_BROWSER_INPUT_STALE`.
- `1092` & `1185`: `"stale_target"` in `_RESIDENT_OPEN_REFUSALS` and `_BROWSER_INPUT_STALE` (also `1092` & `1217`, `1185` & `1217` with `_BROWSER_ATTACHMENT_LOST`).
- `1094` & `1184`: `"target_mismatch"` in `_RESIDENT_OPEN_REFUSALS` and `_STALE`.
- `1097` & `1146`: `"window_not_viewable"` in `_RESIDENT_OPEN_REFUSALS` and `_PROGRAM_CANDIDATES` (also `1097` & `1213`, `1146` & `1213` with `_OBSERVE_REFUSALS`).
- `1138` & `1172`: `"vm_launch_exited"` in `_LAUNCH_RECOVERY` and `_VM_OPEN_REASONS`.
- `1139` & `1172`: `"vm_launch_unavailable"` in `_LAUNCH_RECOVERY` and `_VM_OPEN_REASONS`.
- `1140` & `1173`: `"vm_pin_mismatch"` in `_LAUNCH_RECOVERY` and `_VM_OPEN_REASONS`.
- `1141` & `1175`: `"vm_reserved"` in `_LAUNCH_RECOVERY` and `_VM_OPEN_REASONS`.
- `1142` & `1176`: `"kvm_unavailable"` in `_LAUNCH_RECOVERY` and `_VM_OPEN_REASONS`.
- `1154` & `1216`: `"deadline"` in `_LAUNCH_NATIVE_REASONS` and `_BROWSER_OBSERVE_RETRY`.
- `1185` & `1213`: `"drawable_clipped"` and `"drawable_obscured"` in `_BROWSER_INPUT_STALE` and `_OBSERVE_REFUSALS`.
- `1185` & `1215`: `"foreign_drawable"` in `_BROWSER_INPUT_STALE` and `_PROGRAM_OBSERVE_REFUSALS`.
- `1186` & `1213`: `"stale_geometry"` in `_BROWSER_INPUT_STALE` and `_OBSERVE_REFUSALS`.

## 3. Count and range

- Total rows in Section 1: 278
- First line read: 656 (`class BrowserSettlementFrame:`)
- Last line read: 1364 (blank line after `_close_survivors`, last code line 1362 `return kept if len(kept) == len(rows) else None`)
