---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: gt-20261222-2233z-p700610
key: rules-program-752
target: wiki
order: P700610
---

# P700610 · The rules that refuse, standpoint/program.py lines 752 to 1184

TL;DR: Static audit of `standpoint/program.py` lines 752–1184 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (read from `bench/packets/RULES-061.md`). Found 37 refusal, input-stopping, or unproved/uncertain sites and 7 duplicate/repeated check pairs. No designs or recommendations are included.

Source packet: `bench/packets/RULES-061.md` (`https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/program.py`).

## 1. Refusal, input-stop, and unproved/uncertain sites

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `admit` | `None, None, None` | 756–757 `[CITED] standpoint/program.py:756@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Observed window is None. | before input | not stated | no |
| `admit` | `None, None, None` | 758–764 `[CITED] standpoint/program.py:758@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Window is not a dialog and key is not Save As or Untitled Ctrl+S. | before input | not stated | yes (`Untitled Document ` title prefix) |
| `admit` | `None, None, None` | 765–766 `[CITED] standpoint/program.py:765@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Dialog window fails `_save_as_window(window)`. | before input | not stated | no |
| `admit` | `ProgramActionRefused("UNPROVED", "save_as_dialog_unproved")` | 769–770 `[CITED] standpoint/program.py:769@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Pending Save As state is missing or its drawable differs from window drawable. | before input | not stated | no |
| `admit` | `ProgramActionRefused("STALE_FRAME", "save_as_chooser_readback_unproved")` | 772–773 `[CITED] standpoint/program.py:772@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `observed.program_controls` is None on Save As dialog. | before input | not stated | no |
| `admit` | `ProgramActionRefused("UNPROVED", "save_as_filename_focus_unproved")` | 779–781 `[CITED] standpoint/program.py:779@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `_focused_filename(controls)` returns None. | before input | not stated | no |
| `admit` | `ProgramActionRefused("UNPROVED", str(error))` | 783–786 `[CITED] standpoint/program.py:783@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.documents.destination(controls.folder, filename)` raises `SaveAsUnproved` on Return/Enter. | before input | not stated | no |
| `admit` | `ProgramActionRefused("UNPROVED", "save_as_use_filename_and_return")` | 790 `[CITED] standpoint/program.py:790@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Dialog action is not escape, documents double-click, entry click, Return/Enter, or allowed edit input. | before input | not stated | no |
| `recheck` | `ProgramActionRefused("STALE_FRAME", "save_as_chooser_changed")` | 799–807 `[CITED] standpoint/program.py:799@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Readback chooser differs, window metadata changed, or `OSError`/`ValueError` during recheck. | before input | not stated | no |
| `settle` | `SaveAsUnproved("save_as_dialog_transition_unproved")` | 817–824 `[CITED] standpoint/program.py:817@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Terminal status, dispatch count, activation operation/trigger/main/focus/before xid, or `control_epoch` checks fail. | after input | not stated | no |
| `settle` (`saved_editor`) | `_SaveAsPending("save_as_editor_readback_unproved")` | 838–840 `[CITED] standpoint/program.py:838@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Editor title not in expected gedit titles, editable missing/unfocused, or text differs from buffer. | after input | not stated | yes (`gedit`) |
| `settle` (`saved_editor`) | `SaveAsUnproved("save_as_file_replaced")` | 841–842 `[CITED] standpoint/program.py:841@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Second `watch.verify(expected)` result differs from first `saved` tuple. | after input | not stated | no |
| `settle` | `SaveAsUnproved("save_as_dialog_transition_unproved")` | 854–855 `[CITED] standpoint/program.py:854@4b468c5291efde39b51033d6cfc61c14c48cd03c` | On dialog open, readback title is not `"Save As"` or parent differs from `source.main`. | after input | not stated | yes (`Save As` dialog title) |
| `_modal_readback` | `SaveAsUnproved("save_as_dialog_transition_unproved")` | 873–878 `[CITED] standpoint/program.py:873@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Readback window missing, dialog/main/drawable/metadata fields mismatch, sequence not newer, or same `frame_id`. | after input | not stated | no |
| `_execute_edit` | `ProgramActionRefused("CANCELLED")` | 895–896 `[CITED] standpoint/program.py:895@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `cancellation.is_set()` is true at start of `_execute_edit`. | before input | not stated | no |
| `_execute_edit` | `require(..., "foreign Program decision")` | 897 `[CITED] standpoint/program.py:897@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `decision["observation"]` does not equal `observed.identity`. | before input | not stated | no |
| `_execute_edit` | `ProgramActionRefused("UNSUPPORTED_CAPABILITY", "editable_unavailable")` | 914–918 `[CITED] standpoint/program.py:914@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-raster/clipboard/interaction action has wrong kind, missing/unfocused editable, selection on type, or `element_id` mismatch. | before input | not stated | no |
| `_execute_edit` | `ProgramActionRefused("UNSUPPORTED_CAPABILITY")` | 922–923 `[CITED] standpoint/program.py:922@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Save shortcut requested when `document` is None or does not match `observed.window`. | before input | not stated | no |
| `_execute_edit` (`persist`) | `ProgramActionRefused("CANCELLED")` | 938–939 `[CITED] standpoint/program.py:938@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `cancellation.is_set()` is true at start of `persist`. | before input | not stated | no |
| `_execute_edit` (`persist`) | `ProgramActionRefused("UNPROVED", "save_as_directory_changed_before_dispatch")` | 946–947 `[CITED] standpoint/program.py:946@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `watch` is not None and `watch._events()` is truthy before dispatch. | before input | not stated | no |
| `_execute_edit` (`persist`) | `ProgramActionRefused("UNSUPPORTED_CAPABILITY", "save_parent_unproved")` | 949–953 `[CITED] standpoint/program.py:949@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `document.read() != before`, or `OSError`/`ValueError` while re-reading saved document. | before input | not stated | no |
| `_execute_edit` (`persist`) | `ProgramActionRefused("CANCELLED")` | 954–955 `[CITED] standpoint/program.py:954@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Action is not raster and `cancellation.is_set()` is true at end of `persist`. | before input | not stated | no |
| `_execute_edit` (`program_proposal`) | `ProgramActionRefused("CANCELLED")` | 961–962 `[CITED] standpoint/program.py:961@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Action is raster, not a rejoin, and `cancellation.is_set()` is true. | before input | not stated | no |
| `_execute_edit` (`program_proposal`) | `ProgramActionRefused("CANCELLED")` | 968–970 `[CITED] standpoint/program.py:968@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `control.execute()` raises `ValueError` with `rc == 2` and `code` in `{"cancelled", "disconnected"}`. | during input | not stated | no |
| `_execute_edit` | `terminal["reason"] = str(error)` / `"save_as_readback_unproved"` | 991–992 `[CITED] standpoint/program.py:991@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `save_as.settle(...)` raises `SaveAsUnproved`, `OSError`, or `ValueError`. | after input | not stated | no |
| `_execute_edit` | `terminal["reason"] = str(error)` | 997–998 `[CITED] standpoint/program.py:997@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `_wait_for_save` for in-place save raises `SaveAsUnproved`. | after input | not stated | no |
| `_execute_edit` | `ProgramActionRefused("UNPROVED", str(error))` | 1004–1005 `[CITED] standpoint/program.py:1004@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `SaveAsUnproved` escapes the `try` block around `files` and `exchange_proposal`. | after input | not stated | no |
| `_editor_startup_unready` | `{"ax_readiness": "unavailable", "reason": failure}, failure` | 1025–1026 `[CITED] standpoint/program.py:1025@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `failure` is not None. | no input at all | not stated | yes (AX readiness) |
| `_editor_startup_unready` | `{"ax_readiness": "pending", "reason": "ax_deadline", "next_action": "observe"}, "ax_deadline"` | 1027 `[CITED] standpoint/program.py:1027@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `failure` is None (startup readiness deadline elapsed). | no input at all | not stated | yes (AX readiness) |
| `_editor_startup_limitation` | `"ax_witness_unavailable"` | 1060–1063 `[CITED] standpoint/program.py:1060@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Captured frame metadata `host`, `session`, `xid`, `pid`, or `start_time` mismatches binding. | no input at all | not stated | yes (AX witness) |
| `_editor_startup_limitation` | `progress.failure = reason` / `_editor_startup_unready(reason)` | 1071–1073 `[CITED] standpoint/program.py:1071@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `ax.get("ax_readiness") == "unavailable"` or `reason == "ax_witness_unavailable"`. | no input at all | not stated | yes (AX readiness) |
| `_editor_startup_limitation` | `last = ax, reason or "editable_unavailable"` | 1085 `[CITED] standpoint/program.py:1085@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Editable is None, unfocused, or has a selection before deadline. | no input at all | not stated | no |
| `_editor_startup_limitation` | `progress.failure = "ax_witness_unavailable"` | 1088–1090 `[CITED] standpoint/program.py:1088@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `OSError`, `ValueError`, `KeyError`, or `TypeError` on capture/witness read when `last is None`. | no input at all | not stated | yes (AX witness) |
| `open_program` | `LaunchUnavailable(_PROGRAM_REFUSALS.get(error.code, "LAUNCH_FAILED"))` | 1112–1113 `[CITED] standpoint/program.py:1112@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `runtime.module.resolve_program(argv)` raises `HostError`. | no input at all | not stated | no |
| `open_program` | `LaunchUnavailable(_PROGRAM_REFUSALS.get(error.code, "LAUNCH_FAILED"))` | 1139–1146 `[CITED] standpoint/program.py:1139@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `cli._attempt_open` raises `HostError` with `rc == cli.REFUSED` and recognized refusal code. | no input at all | not stated | no |
| `open_program` | `cli.require(..., "unproved Program executable")` | 1153–1155 `[CITED] standpoint/program.py:1153@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `binding.get("program_image")` or `window["executable"]` mismatches resolved image and PID/start_time. | no input at all | not stated | no |
| `open_program` | `document = None` (`except OSError: pass`) | 1161–1172 `[CITED] standpoint/program.py:1161@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `argv[1]` is not absolute, fails strict resolve, is not a file, or raises `OSError`. | no input at all | comment: "Each publication must prove the requested file including its directory." | yes (`gedit`) |

## 2. Places that check the same thing twice (pairs of lines)

- `895–896` and `938–939`: `cancellation.is_set()` raises `ProgramActionRefused("CANCELLED")` at the start of `_execute_edit` and again at the start of `persist`.
- `938–939` and `954–955`: `cancellation.is_set()` raises `ProgramActionRefused("CANCELLED")` at the start and end of `persist` (for non-raster actions).
- `938–939` and `961–962`: `cancellation.is_set()` raises `ProgramActionRefused("CANCELLED")` at the start of `persist` and again at the start of `program_proposal` (for raster, non-rejoin actions).
- `835` and `841`: `watch.verify(expected)` is called before and after `_modal_readback` inside `saved_editor` to detect file replacement (`"save_as_file_replaced"`).
- `817–824` and `873–878`: both `settle` and `_modal_readback` verify transition continuity against `source.main` and `after["control_epoch"]`, raising `"save_as_dialog_transition_unproved"`.
- `756–757` and `803`: window existence/equality is checked in `admit` (`window is None`) and again in `recheck` (`self.readback.window(observed.metadata) == observed.window`).
- `1054` and `1064` (and `1083`): `stopping()` and `time.monotonic()` against `deadline` are checked at loop entry, after capture, and before recording `last`.

## 3. Count and line range

- Row count: 37
- First line read: 752
- Last line read: 1184
