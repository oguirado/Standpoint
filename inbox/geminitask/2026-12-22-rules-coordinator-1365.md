---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: gt-20261222-p700490-r1
key: rules-coordinator-1365
target: wiki
order: P700490
---

**TL;DR**
- Static audit of `standpoint/coordinator.py` lines 1365–2022 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` from `bench/packets/RULES-049.md`.
- 45 places refuse, stop accepting input, fall back, or mark state uncertain or unproved.
- No opinions, designs, or code changes are included.

## 1. Refusal, input-stop, and uncertain/unproved sites

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `_browser_close_summary` | `{}` | [CITED] standpoint/coordinator.py:1367-1368@4b468c5291efde39b51033d6cfc61c14c48cd03c | `close_method` is neither `"graceful"` nor `"group_drain"`. | no input at all | not stated | no |
| `_browser_close_summary` | phase omitted from `phases` | [CITED] standpoint/coordinator.py:1380@4b468c5291efde39b51033d6cfc61c14c48cd03c | `elapsed_ns` is not a uint64 int or `outcome` is not in `outcomes`. | no input at all | not stated | no |
| `_program_close_residual` | `None` | [CITED] standpoint/coordinator.py:1401-1402@4b468c5291efde39b51033d6cfc61c14c48cd03c | `detail` is not a string or lacks `'{"cause":'`. | no input at all | Name what a failed native Program close left, from its typed residual only. | no |
| `_program_close_residual` | `None` | [CITED] standpoint/coordinator.py:1405-1406@4b468c5291efde39b51033d6cfc61c14c48cd03c | JSON decoding of `detail` from `'{"cause":'` raises `ValueError`. | no input at all | not stated | no |
| `_program_close_residual` | `None` | [CITED] standpoint/coordinator.py:1408-1409@4b468c5291efde39b51033d6cfc61c14c48cd03c | `report.get("residual")` is not a list or is empty. | no input at all | not stated | no |
| `_program_close_residual` | `None` | [CITED] standpoint/coordinator.py:1419-1420@4b468c5291efde39b51033d6cfc61c14c48cd03c | A residual row is not a recognized process, display, or staging entry. | no input at all | not stated | no |
| `_program_close_residual` | `"program_residual"` | [CITED] standpoint/coordinator.py:1424@4b468c5291efde39b51033d6cfc61c14c48cd03c | Failed native Program close returned one or more valid typed residual rows. | no input at all | Retry `standpoint_session_close` with a fresh `request_id` on the owning connection; names still-present items and display state. | no |
| `session_bus` | `None` | [CITED] standpoint/coordinator.py:1442-1443@4b468c5291efde39b51033d6cfc61c14c48cd03c | Bus address is not a string starting with `"unix:path=/"` or contains `"\0"`. | before input | Only the one form the native route accepts is worth naming to it. | no |
| `persistent_inventory` | `error.code` | [CITED] standpoint/coordinator.py:1462-1463@4b468c5291efde39b51033d6cfc61c14c48cd03c | `persistent_profiles(persistent_store())` raises `HostError`. | no input at all | Name the persistent profiles and their state; no profile content is read. | no |
| `persistent_inventory` | `"persistent_profile_unavailable"` | [CITED] standpoint/coordinator.py:1464-1465@4b468c5291efde39b51033d6cfc61c14c48cd03c | `persistent_profiles(persistent_store())` raises `OSError` or `RuntimeError`. | no input at all | not stated | no |
| `open_browser` | `"LAUNCH_FAILED"` (cause `"persistent_profile_unavailable"`) | [CITED] standpoint/coordinator.py:1487-1488@4b468c5291efde39b51033d6cfc61c14c48cd03c | `persistent` mode profile directory creation or resolution raises `OSError` or `RuntimeError`. | before input | not stated | no |
| `open_browser` | `_OPEN_REFUSALS.get(exc.code, "LAUNCH_FAILED")` | [CITED] standpoint/coordinator.py:1494-1495@4b468c5291efde39b51033d6cfc61c14c48cd03c | `runtime.module.browser_identity(executable)` raises `HostError`. | before input | not stated | no |
| `open_browser` | `"refused"` / `_OPEN_REFUSALS.get(exc.code, "LAUNCH_FAILED")` | [CITED] standpoint/coordinator.py:1542-1547@4b468c5291efde39b51033d6cfc61c14c48cd03c | `open_owned_browser` raises `HostError` with rollback proved or `exc.rc == cli.REFUSED` and known refusal. | before input | not stated | no |
| `open_browser` | `"LAUNCH_FAILED"` (replacing `"LAUNCHER_EXITED"`) | [CITED] standpoint/coordinator.py:1549-1550@4b468c5291efde39b51033d6cfc61c14c48cd03c | Mapped code is `"LAUNCHER_EXITED"` and native `exit_status` is a non-zero int. | before input | not stated | no |
| `open_browser` | `"unproved Chrome executable or profile"` | [CITED] standpoint/coordinator.py:1557-1558@4b468c5291efde39b51033d6cfc61c14c48cd03c | Binding profile mode, profile name, or Chrome image does not match request. | before input | not stated | yes, Chrome |
| `open_browser` | `"foreign Chrome display"` | [CITED] standpoint/coordinator.py:1561@4b468c5291efde39b51033d6cfc61c14c48cd03c | Binding `xauthority` is not named `"Xauthority"` or not two levels under `host["work"]["path"]`. | before input | not stated | yes, Chrome |
| `_native_open_attempt` | `{}` | [CITED] standpoint/coordinator.py:1576-1577@4b468c5291efde39b51033d6cfc61c14c48cd03c | `error.detail` string fails `json.loads`. | before input | not stated | no |
| `_native_open_attempt` | `{}` | [CITED] standpoint/coordinator.py:1578-1580@4b468c5291efde39b51033d6cfc61c14c48cd03c | Decoded `error.detail` is not a dict or `stage` is not in `stages`. | before input | not stated | no |
| `_launch_stderr_fields` | `{"child_stderr_tail": None, "launch_reason": reason}` | [CITED] standpoint/coordinator.py:1761-1763@4b468c5291efde39b51033d6cfc61c14c48cd03c | `child_stderr_tail` is not a string, has 3+ newlines, or exceeds 512 UTF-8 bytes. | before input | not stated | no |
| `_launch_reason` | `"not_captured"` | [CITED] standpoint/coordinator.py:1768-1769@4b468c5291efde39b51033d6cfc61c14c48cd03c | `native["reason"]` equals `"not_captured"`; substitutes `native.get("launch_reason")`. | before input | not stated | no |
| `_launch_reason` | `fallback` | [CITED] standpoint/coordinator.py:1770-1772@4b468c5291efde39b51033d6cfc61c14c48cd03c | `reason` is not a string present in `_LAUNCH_NATIVE_REASONS`. | before input | not stated | no |
| `_program_candidate` | `{}` | [CITED] standpoint/coordinator.py:1777-1779@4b468c5291efde39b51033d6cfc61c14c48cd03c | `candidate_stage` or `candidate_reason` is not a string or reason not allowed for stage. | before input | not stated | no |
| `_record_open_attempt` | `"UNCERTAIN_OUTCOME"` / `"refused"` | [CITED] standpoint/coordinator.py:1791-1792@4b468c5291efde39b51033d6cfc61c14c48cd03c | No previous outcome; marks `"UNCERTAIN_OUTCOME"` when `open_started` or `rollback_unproved`, else `"refused"`. | before input | not stated | no |
| `_resident_log_fields` | `"not_captured"` | [CITED] standpoint/coordinator.py:1800-1803@4b468c5291efde39b51033d6cfc61c14c48cd03c | `allocation.run_fd` is `None`. | before input | not stated | no |
| `_resident_log_fields` | `"not_captured"` | [CITED] standpoint/coordinator.py:1809-1810@4b468c5291efde39b51033d6cfc61c14c48cd03c | `standpoint-host.log` is not a regular file, not owned by caller uid, or `st_nlink != 1`. | before input | not stated | no |
| `_resident_log_fields` | `"not_captured"` | [CITED] standpoint/coordinator.py:1816-1817@4b468c5291efde39b51033d6cfc61c14c48cd03c | Opening or reading `standpoint-host.log` raises `OSError`. | before input | not stated | no |
| `_resident_log_fields` | `"not_captured"` | [CITED] standpoint/coordinator.py:1834@4b468c5291efde39b51033d6cfc61c14c48cd03c | No non-empty sanitized log lines remain after decoding and redaction. | before input | not stated | no |
| `_browser_open_failure` | `"launch_failed"` | [CITED] standpoint/coordinator.py:1841-1843@4b468c5291efde39b51033d6cfc61c14c48cd03c | Default fallback reason when cause code is missing or unrecognized. | before input | not stated | no |
| `_browser_open_failure` | `"display_unavailable"` | [CITED] standpoint/coordinator.py:1847-1848@4b468c5291efde39b51033d6cfc61c14c48cd03c | At `display_reservation`, `WireError` text equals `"no unused private display"`. | before input | not stated | no |
| `_browser_open_failure` | `"socket_path_too_long"` | [CITED] standpoint/coordinator.py:1866-1869@4b468c5291efde39b51033d6cfc61c14c48cd03c | At `browser_launch`, reason is `"socket_path_too_long"` and diagnostic matches `_CHROME_SOCKET_DIAGNOSTIC` without control chars. | before input | The native socket-length diagnostic names the roots the caller can shorten. | yes, Chrome |
| `_browser_open_failure` | `"runtime"`, `"staging_replaced"`, `"staging_parent_unproved"`, `"staging_cleanup_unproved"` | [CITED] standpoint/coordinator.py:1870@4b468c5291efde39b51033d6cfc61c14c48cd03c | At `browser_launch`, reason matches one of these four values and `diagnostic` is non-empty. | before input | not stated | no |
| `_browser_open_failure` | `"inspect_session"` | [CITED] standpoint/coordinator.py:1876@4b468c5291efde39b51033d6cfc61c14c48cd03c | Neither `reason` nor `category` maps to a `_launch_recovery` action. | before input | not stated | no |
| `_vm_open_failure` | `"vm_launch_unavailable"`, `"viewer_startup_unproved"`, `"vm_identity_unproved"` | [CITED] standpoint/coordinator.py:1890-1896@4b468c5291efde39b51033d6cfc61c14c48cd03c | Lowercased reason is not in `_VM_OPEN_REASONS`; selects stage fallback. | before input | not stated | yes, `remote-viewer` (line 1886 default) |
| `_vm_open_failure` | `"inspect_session"` | [CITED] standpoint/coordinator.py:1901@4b468c5291efde39b51033d6cfc61c14c48cd03c | Neither `reason` nor `code` yields a `_launch_recovery` action and `next_action` is unset. | before input | not stated | no |
| `OwnedBrowser.observe` | `"foreign Chrome publication"` | [CITED] standpoint/coordinator.py:1954-1956@4b468c5291efde39b51033d6cfc61c14c48cd03c | Projection `publication` or `sequence` mismatches frame, or `document_id` fails `wire.sha256`. | no input at all | not stated | yes, Chrome |
| `OwnedBrowser.observe` | `"download_unproved"` | [CITED] standpoint/coordinator.py:1958-1960@4b468c5291efde39b51033d6cfc61c14c48cd03c | Any observed target row has `blocked_reason == "download_unproved"`; sets `download_blocked`. | no input at all | not stated | no |
| `OwnedBrowser.observe` | `"invalid Chrome dialog publication"` | [CITED] standpoint/coordinator.py:1967-1970@4b468c5291efde39b51033d6cfc61c14c48cd03c | `modal` is true, but target is not one focused dialog in `_DIALOG_KINDS` with actions `<= {"key"}`. | no input at all | not stated | yes, Chrome |
| `OwnedBrowser.observe` | `self.handoff` | [CITED] standpoint/coordinator.py:1974@4b468c5291efde39b51033d6cfc61c14c48cd03c | Not modal and native projection sets `handoff` to `True`. | no input at all | not stated | no |
| `OwnedBrowser.observe` | `self.first_paint_pending` | [CITED] standpoint/coordinator.py:1975@4b468c5291efde39b51033d6cfc61c14c48cd03c | Not modal and native projection sets `first_paint_pending` to `True`. | no input at all | not stated | no |
| `OwnedBrowser.observe` | `self.paint_pending` | [CITED] standpoint/coordinator.py:1976@4b468c5291efde39b51033d6cfc61c14c48cd03c | Not modal and native projection sets `paint_pending` to `True`. | no input at all | not stated | no |
| `OwnedBrowser.blocks_visual_key` | `"ctrl+d"`, `"alt+f4"`, `"alt+up"` | [CITED] standpoint/coordinator.py:1984@4b468c5291efde39b51033d6cfc61c14c48cd03c | `action["kind"] == "key_visible"` and keysym is `ctrl+d`, or owned browser with `alt+f4`/`alt+up`. | before input | not stated | no |
| `OwnedBrowser.edit_target` | `False` | [CITED] standpoint/coordinator.py:2008-2009@4b468c5291efde39b51033d6cfc61c14c48cd03c | `observation.browser_modal` is true. | before input | not stated | no |
| `OwnedBrowser.edit_target` | `False` | [CITED] standpoint/coordinator.py:2012-2013@4b468c5291efde39b51033d6cfc61c14c48cd03c | Matching focused, enabled, editable, non-select targets supporting `kind` count is not 1. | before input | not stated | no |
| `OwnedBrowser.edit_target` | `False` (`"datalist-"`) | [CITED] standpoint/coordinator.py:2014-2015@4b468c5291efde39b51033d6cfc61c14c48cd03c | `kind == "type"` and the matching field `id` does not start with `"datalist-"`. | before input | not stated | no |
| `OwnedBrowser.edit_target` | `False` | [CITED] standpoint/coordinator.py:2020@4b468c5291efde39b51033d6cfc61c14c48cd03c | Target bounding box is not contained within `region`. | before input | not stated | no |

## 2. Duplicate checks (pairs of lines)

- `1464-1465` and `1487-1488`: both catch `(OSError, RuntimeError)` around `persistent_store` / `persistent_profiles` and produce `"persistent_profile_unavailable"`.
- `1494-1495` and `1547`: both map `exc.code` via `_OPEN_REFUSALS.get(exc.code, "LAUNCH_FAILED")`.
- `1540` and `1853`: both call `_native_open_attempt` on the same open failure exception to decode `error.detail` JSON and validate `stage`.
- `1754` and `1761`: both enforce a 512-byte cap on stderr/environment diagnostic text (and `1821-1827` applies a 512-byte cap to resident log tail lines).
- `1823` and `1871`: both strip ANSI escapes and control characters with `_LAUNCH_LOG_CONTROL.sub("", _strip_launch_log_escapes(...))`.
- `1844` and `1856`: both pass failure reasons through `_launch_reason(..., ...)` against `_LAUNCH_NATIVE_REASONS`.
- `1876` and `1901`: both fall back to `"inspect_session"` when `_launch_recovery` returns nothing.
- `1967` and `2008`: both gate on modal dialog state (`self.modal` set in `observe`, checked via `browser_modal` in `edit_target`).

## 3. Count and range

- Total rows: **45**
- First line read: **1365**
- Last line read: **2022**
