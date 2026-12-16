---
kind: report
agent: Gemini
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: gemini-1216-bakeoff-a
key: bakeoff-a-error-codes
target: wiki
title: Bake-off A — error codes vs contracts (Gemini)
links: ["#55"]
---

## TL;DR

- `timing-v1.schema.json` declares zero error or refusal codes; `control-v2.schema.json` leaves `Reply.code` and `error_detail.reason` as unconstrained strings while strictly constraining `error_detail` via `additionalProperties: false` + `oneOf` (`browser_input`/`browser_observe` `maxProperties: 2`; `allocation`/`program_open` `maxProperties: 5` with required `next_action`; or `executable`+`argv_class`+`exit_status`) and `RawError.error` (`[-32700..-32603]`).
- Across `src/cdp.rs`, `src/environment.rs`, `standpoint/coordinator.py`, `standpoint/mcp.py`, and `standpoint/session.py` at `80865eed7552de393e5fb2d4ee1224b9a18970d6`, **blocker/major drifts** break schema validation and caller distinguishability: `_with_error_detail` injects `next_action` onto `browser_input`/`browser_observe` (`maxProperties: 2` violation), `launch_stage_detail`/`with_launch_stderr`/`_browser_open_failure` emit undeclared `stage`/`cause`/`detail`/`child_stderr_tail`/`launch_reason` fields, and `SessionActor`/`_interrupted_reply` flip `ok` polarity on `REFUSED`, `INPUT_UNCERTAIN`, and `CANCELLED`.
- `standpoint/mcp.py` emits undocumented JSON-RPC `-32000` (`data.reason`), `src/lib.rs` formats `invalid_message: <e>` (collapsed to `launch_failed`), `open_browser` collapses 36 `_RESIDENT_OPEN_REFUSALS` into `LAUNCH_FAILED`, and unmapped `io::Error`/`WireError`/`ValueError` collapse into `"runtime"`, `LAUNCH_FAILED`, or `UNCERTAIN_OUTCOME` (or crash `host_request`).

## Execution Metadata

- **Initial start time:** `2026-12-16T10:49:14Z` (parallel retry started `2026-12-16T11:29:51Z`)
- **End time:** `2026-12-16T11:36:30Z`
- **User approvals needed:** `0`

## Error Codes & Reasons vs Contracts

| Code / Reason | Produced At ([CITED] ...@80865eed7552de393e5fb2d4ee1224b9a18970d6) | Contract Declared (control-v2 / timing-v1) | Caller Distinguishability | Drift |
| :--- | :--- | :--- | :--- | :--- |
| `cdp_send_failed`, `cdp_read_failed`, `invalid_cdp_frame`, `invalid_cdp_reply`, `unexpected_cdp_frame`, `foreign_or_failed_reply`, `cdp_event_limit`, `event_overflow`, `endpoint_handshake_failed`, `endpoint_owner_mismatch`, `endpoint_unavailable`, `missing_endpoint` | `[CITED] src/cdp.rs:transport_fault,session_rpc,trace_rpc@80865eed7552de393e5fb2d4ee1224b9a18970d6` | `Reply.code` / `error_detail.reason` free string (`control-v2`); `timing-v1` N/A | Mutated by `trace_rpc`/`click_fault` into `detail` (`<code >_<phase>_<rpc>`); collapsed to `LAUNCH_FAILED` on `open_browser` via `_RESIDENT_OPEN_REFUSALS` | **Major**: 36 resident open refusals lose specificity behind `LAUNCH_FAILED` |
| `owned_browser_required`, `missing_window`, `window_profile_unproved`, `command_line_unavailable`, `preference_unavailable`, `foreground_event_limit`, `foreground_transition`, `epoch_exhausted` | `[CITED] src/cdp.rs:Fault::refuse@80865eed7552de393e5fb2d4ee1224b9a18970d6` | `Reply.code` / `error_detail.reason` free string (`control-v2`) | Distinct in Rust `Fault.code`, but collapsed to `LAUNCH_FAILED` in `open_browser` or `UNCERTAIN_OUTCOME` in `_observe_failure` if omitted from `_OBSERVE_REFUSALS` | **Major**: Open-time vs runtime refusal boundaries drift across layers |
| `rotated_document`, `js_dialog_open`, `stale_browser_target`, `stale_focus`, `stale_probe`, `stale_target`, `target_not_issued`, `missing_ax_nodes`, `missing_node`, `invalid_criteria`, `invalid_field_selection`, `invalid_link_state`, `invalid_selector`, `invalid_snapshot`, `invalid_target_list` | `[CITED] src/cdp.rs:Fault::refuse@80865eed7552de393e5fb2d4ee1224b9a18970d6` | `Reply.code` / `error_detail.reason` free string (`control-v2`) | `click_fault` rewrites `detail` and truncates `_t<elapsed>_b<budget>` >64 chars; `{"kind":"unproved","reason":error.code}` surfaces in `effect` | **Minor/Major**: `effect.reason` is undeclared in `control-v2` `Reply.result` |
| `click_unconfirmed`, `delivery_uncertain`, `unsettled_browser_input`, `unproved_browser_field`, `unproved_browser_menu`, `unproved_browser_scroll`, `visible_effect_unproved`, `browser_edit_history_unproved`, `browser_key_unproved`, `clipboard_source_unproved`, `unsupported_capability` | `[CITED] src/cdp.rs:Fault::refuse,click_fault@80865eed7552de393e5fb2d4ee1224b9a18970d6` | `Reply.code` / `error_detail.reason` free string (`control-v2`) | `{"kind":"unproved","reason":error.code}` in `src/cdp.rs`; mapped to `UNPROVED` / `INPUT_UNCERTAIN` / `UNSUPPORTED_CAPABILITY` in `coordinator.py` | **Major**: `INPUT_UNCERTAIN` has inconsistent `ok` polarity (`True` vs `False`) |
| `runtime` (`Fault::runtime`) | `[CITED] src/cdp.rs:Fault::runtime@80865eed7552de393e5fb2d4ee1224b9a18970d6`, `[CITED] src/environment.rs:startup_io,system_io@80865eed7552de393e5fb2d4ee1224b9a18970d6` | Free string (`control-v2`) | Unmapped `io::Error` / `rustix::io::Errno` / `Event::Error` all collapse into `"runtime"` (`rc=1`) with JSON `OsCause` or raw `Display` | **Major**: Heterogeneous OS/CDP failures indistinguishable by `code` |
| `invalid_message: <e>` | `[CITED] src/lib.rs:From<serde_json::Error>@80865eed7552de393e5fb2d4ee1224b9a18970d6` | Free string (`control-v2`) | Non-snake-case string with space/colon; `launch_stage_detail` rejects it via `[a-z0-9_]+` check and overwrites `error.code` to `"launch_failed"` | **Major**: Dynamic exception text embedded in `code` and rewritten on launch |
| `refusal_detail` / `display_fault` / `FileIdentity::*` / `ProgramExecutable::*` / `pin_program` / `Group::*` / `Owned::*` | `[CITED] src/environment.rs:refusal_detail,display_fault,FileIdentity,ProgramExecutable,pin_program,Group,Owned@80865eed7552de393e5fb2d4ee1224b9a18970d6` | Free string (`control-v2`) | Emits `Fault::refuse` / `refusal_detail` codes; `Group`/`Owned` open-stage refusals wrapped by `browser_open_stage` | **Major**: `browser_open_stage` produces non-conforming `error_detail` |
| `browser_window_timeout` -> `window_profile_unproved` | `[CITED] src/environment.rs:launch_stage_detail,browser_open_stage@80865eed7552de393e5fb2d4ee1224b9a18970d6` | Free string (`control-v2`) | `error.code` is rewritten to `window_profile_unproved` while `detail["reason"]` remains `browser_window_timeout` | **Major**: `Fault.code` and `error_detail.reason` disagree |
| `not_captured` / `launch_reason` / `child_stderr_tail` / `cause` / `detail` | `[CITED] src/environment.rs:launch_stage_detail,with_launch_stderr,chrome_temporary_directory@80865eed7552de393e5fb2d4ee1224b9a18970d6` | `error_detail` `additionalProperties: false` + `oneOf` (`control-v2`) | `with_launch_stderr` moves `reason` to `launch_reason`, sets `reason: "not_captured"`, adds `child_stderr_tail`, omits `next_action`; `ChromeTempDiagnostic` adds `cause`/`detail` | **Blocker**: Violates `error_detail` `additionalProperties: false` and `oneOf` |
| `VM_IDENTITY_UNPROVED`, `VM_PIN_MISMATCH`, `VM_LAUNCH_EXITED` | `[CITED] src/environment.rs:SerialPty,SerialChild@80865eed7552de393e5fb2d4ee1224b9a18970d6` | Free string (`control-v2`) | Uppercase codes; if passed through `launch_stage_detail`, `[a-z0-9_]+` check overwrites them to `"launch_failed"` | **Major**: Case mismatch triggers silent rewrite to `launch_failed` |
| `_with_error_detail` (`next_action` on `browser_input`/`browser_observe`) | `[CITED] standpoint/coordinator.py:_with_error_detail@80865eed7552de393e5fb2d4ee1224b9a18970d6` | `error_detail.oneOf`: `browser_input`/`browser_observe` `maxProperties: 2` (`control-v2`) | Injects `next_action` into every non-OK reply, turning 2-property `browser_input`/`browser_observe` objects into 3-property objects | **Blocker**: Breaks `control-v2.schema.json` `error_detail` `oneOf` on all browser input/observe errors |
| `LAUNCH_FAILED` (36 `_RESIDENT_OPEN_REFUSALS` + `LaunchPrerequisiteError` `code=None`) | `[CITED] standpoint/coordinator.py:open_browser,_browser_open_failure@80865eed7552de393e5fb2d4ee1224b9a18970d6`, `[CITED] standpoint/session.py:LaunchPrerequisiteError@80865eed7552de393e5fb2d4ee1224b9a18970d6` | `Reply.code` free string; `error_detail` `oneOf` (`control-v2`) | 36 resident open refusals and `LaunchPrerequisiteError(code=None)` collapse to `LAUNCH_FAILED`; `_browser_open_failure` emits `cause`, `child_stderr_tail`, `launch_reason` | **Blocker**: Collapses distinct refusal causes and violates `error_detail` `additionalProperties: false` |
| `UNCERTAIN_OUTCOME` | `[CITED] standpoint/coordinator.py:_observe_failure,SessionActor,TransportCoordinator@80865eed7552de393e5fb2d4ee1224b9a18970d6` | `Reply.code` free string; `browser_observe` `maxProperties: 2` (`control-v2`) | Unmapped exceptions collapse to `UNCERTAIN_OUTCOME` with `stage: "browser_observe"` (then broken by `_with_error_detail` adding `next_action`) | **Blocker**: Lossy collapse + schema violation |
| `REFUSED` (`ok=True` vs `ok=False`) | `[CITED] standpoint/coordinator.py:_observe_refusal,SessionActor@80865eed7552de393e5fb2d4ee1224b9a18970d6` | `Reply.ok` boolean (`control-v2`) | `SessionActor` sets `Outcome(True, "REFUSED", ...)` at L2308 vs `Outcome(False, "REFUSED", ...)` in `_observe_refusal` and `_interrupted_reply` | **Blocker**: Callers checking `reply["ok"]` treat a refusal as success |
| `INPUT_UNCERTAIN` (`ok=True` vs `ok=False`) | `[CITED] standpoint/coordinator.py:SessionActor@80865eed7552de393e5fb2d4ee1224b9a18970d6` | `Reply.ok` boolean (`control-v2`) | `Outcome(True, "INPUT_UNCERTAIN", ...)` at L2114/L2394 vs `Outcome(False, "INPUT_UNCERTAIN")` at L1172/L2175 | **Blocker**: Opposite `ok` polarity for identical `Reply.code` |
| `CANCELLED` (`ok=True` vs `ok=False`) | `[CITED] standpoint/coordinator.py:SessionActor@80865eed7552de393e5fb2d4ee1224b9a18970d6`, `[CITED] standpoint/mcp.py:_interrupted_reply@80865eed7552de393e5fb2d4ee1224b9a18970d6` | `Reply.ok` boolean (`control-v2`) | `SessionActor.open` returns `Outcome(False, "CANCELLED")` (L1653/L1706); `SessionActor` propose/wait (L2114/L2340) and `_interrupted_reply` return `Outcome(True, "CANCELLED")` | **Blocker**: Opposite `ok` polarity across `open` vs `propose`/`mcp` |
| `HOLD` (undocumented stages / `next_action`) | `[CITED] standpoint/coordinator.py:_reply,SessionActor@80865eed7552de393e5fb2d4ee1224b9a18970d6` | `error_detail.stage` `oneOf` (`control-v2`) | `HOLD` bypasses `outcome.error_detail` in `_reply` and falls back to `stage = reply["op"]` (e.g., `standpoint.wait_verify`), which matches no `oneOf` branch | **Blocker**: `HOLD` replies emit undeclared `error_detail.stage` |
| `-32602` vs `UNSUPPORTED_CAPABILITY` | `[CITED] standpoint/coordinator.py:_FacadeRegistry.from_raw,from_mcp,OwnedBrowser,SerialVmActor,TransportCoordinator@80865eed7552de393e5fb2d4ee1224b9a18970d6` | `RawError.error: -32602` vs `Reply.code` (`control-v2`) | Some invalid capability/action combinations raise `InvalidRequest(-32602)` (raw JSON-RPC error) while others return `Outcome(False, "UNSUPPORTED_CAPABILITY")` (`Reply`) | **Major**: Callers must handle both raw JSON-RPC `-32602` and `Reply` for capability/action rejections |
| `-32000` (`data.reason`) | `[CITED] standpoint/mcp.py:_transport_error,_frame,_Ingress._read,_McpSession.response,dispatch,EndpointControl@80865eed7552de393e5fb2d4ee1224b9a18970d6` | `RawError.error` enum `[-32700, -32600, -32601, -32602, -32603]` (`control-v2`) | Emits `{"code": -32000, "message": "Request refused", "data": {"reason": reason}}` on transport/framing/dispatch refusal | **Blocker**: `-32000` is absent from `RawError.error` enum |
| `_journal_interruption` (missing `error_detail`) | `[CITED] standpoint/mcp.py:_journal_interruption,_interrupted_reply@80865eed7552de393e5fb2d4ee1224b9a18970d6` | `Reply.error_detail` optional, `ok: false` -> `result: Empty` (`control-v2`) | `_interrupted_reply` returns `result: {"reason": reason, ...}` (non-empty `result` even when `ok=False` for `REFUSED`) and omits `error_detail` | **Blocker**: `ok=False` with non-empty `result` violates `control-v2` `Reply` `if/then` (`Empty`) |
| `WireError`, `_LocalFault` (`invalid_seed`, `output_failed`, `cleanup_unproved`), unhandled `WireError` | `[CITED] standpoint/session.py:_fixture_snapshot,_host_seed,_host_capture,host_request@80865eed7552de393e5fb2d4ee1224b9a18970d6` | Free string (`control-v2`) | `_LocalFault` emits CLI JSON; `host_request` only catches `ImportError` (not `WireError` from `_fixture_snapshot` or `HostError`), causing unhandled crash | **Major**: Uncaught `WireError` in `host_request` breaks structured JSON fault contract |
| **Unused contract codes check** | `[CITED] contracts/timing-v1.schema.json@80865eed7552de393e5fb2d4ee1224b9a18970d6`, `[CITED] contracts/control-v2.schema.json@80865eed7552de393e5fb2d4ee1224b9a18970d6` | `timing-v1`: 0 codes; `control-v2` `RawError.error`: 5 codes; `error_detail.stage`: 4 enum values | All 5 `RawError.error` codes (`-32700..-32603`) are used in Python; all 4 `error_detail.stage` values (`browser_input`, `browser_observe`, `allocation`, `program_open`) are used in Python (`0` in `src/cdp.rs`) | **Info**: Zero unused contract error codes, but `src/cdp.rs` emits none of the 4 `error_detail.stage` values |

## Findings

1. **[Blocker] `_with_error_detail` breaks `control-v2` `error_detail` `oneOf` on `browser_input` and `browser_observe`**
   - **Location:** `[CITED] standpoint/coordinator.py:_with_error_detail@80865eed7552de393e5fb2d4ee1224b9a18970d6`
   - **Detail:** `_with_error_detail` unconditionally calls `detail.setdefault("next_action", ...)` for non-OK replies. `control-v2.schema.json` requires `stage in ["browser_input", "browser_observe"]` to have `maxProperties: 2`, so adding `next_action` produces 3 properties (`stage`, `reason`, `next_action`) and fails schema validation.
   - **Minimal external test:** Trigger `_observe_failure` (e.g., inject a native observation error) and validate the resulting `Reply` against `contracts/control-v2.schema.json#/$defs/Reply` using `jsonschema`; assert validation fails on `error_detail.oneOf`.

2. **[Blocker] `launch_stage_detail`, `with_launch_stderr`, and `_browser_open_failure` emit undeclared `error_detail` fields and invalid `oneOf` combinations**
   - **Location:** `[CITED] src/environment.rs:launch_stage_detail,with_launch_stderr@80865eed7552de393e5fb2d4ee1224b9a18970d6`, `[CITED] standpoint/coordinator.py:_browser_open_failure@80865eed7552de393e5fb2d4ee1224b9a18970d6`
   - **Detail:** `error_detail` sets `additionalProperties: false`, yet `launch_stage_detail` / `with_launch_stderr` / `_browser_open_failure` emit `cause`, `detail`, `child_stderr_tail`, and `launch_reason`, and emit `stage` values outside `oneOf` without `executable`/`argv_class`/`exit_status` or `next_action`.
   - **Minimal external test:** Fail `open_browser` with a non-zero child exit and captured stderr, then validate `reply["error_detail"]` against `control-v2.schema.json#/$defs/Reply/properties/error_detail`; assert `additionalProperties` rejection on `child_stderr_tail` / `cause`.

3. **[Blocker] `ok` polarity drift on `REFUSED`, `INPUT_UNCERTAIN`, and `CANCELLED`**
   - **Location:** `[CITED] standpoint/coordinator.py:SessionActor,_observe_refusal@80865eed7552de393e5fb2d4ee1224b9a18970d6`, `[CITED] standpoint/mcp.py:_interrupted_reply@80865eed7552de393e5fb2d4ee1224b9a18970d6`
   - **Detail:** `SessionActor` returns `Outcome(True, "REFUSED")` (L2308) vs `Outcome(False, "REFUSED")` in `_observe_refusal` (L620); `Outcome(True, "INPUT_UNCERTAIN")` (L2114/L2394) vs `Outcome(False, "INPUT_UNCERTAIN")` (L1172/L2175); and `Outcome(False, "CANCELLED")` in `SessionActor.open` (L1653/L1706) vs `Outcome(True, "CANCELLED")` in `SessionActor` propose/wait and `_interrupted_reply` (L422).
   - **Minimal external test:** Cancel an in-flight `standpoint.session.open` vs an in-flight `standpoint.propose` over MCP and assert `open_reply["ok"] != propose_reply["ok"]` despite both returning `code == "CANCELLED"`.

4. **[Blocker] Undocumented JSON-RPC `-32000` error code in `standpoint/mcp.py`**
   - **Location:** `[CITED] standpoint/mcp.py:_transport_error@80865eed7552de393e5fb2d4ee1224b9a18970d6`
   - **Detail:** `_transport_error` emits `{"code": -32000, "message": "Request refused", "data": {"reason": reason}}`, whereas `control-v2.schema.json#/$defs/RawError` restricts `error` to `[-32700, -32600, -32601, -32602, -32603]`.
   - **Minimal external test:** Send an invalid/oversized frame or unparseable transport request to `_McpSession` and assert the JSON-RPC error `code` is `-32000`, outside `RawError.error`.

5. **[Blocker] `_interrupted_reply` violates `ok: false` `result: Empty` contract when `code == "REFUSED"`**
   - **Location:** `[CITED] standpoint/mcp.py:_interrupted_reply,_journal_interruption@80865eed7552de393e5fb2d4ee1224b9a18970d6`
   - **Detail:** When `reason == "deadline"`, `_interrupted_reply` sets `ok=False, code="REFUSED"` while populating `result={"reason": "deadline", ...}`. `control-v2.schema.json` requires `result` to match `Empty` (`additionalProperties: false, properties: {}`) whenever `ok` is `false`.
   - **Minimal external test:** Trigger a `deadline` interruption on `standpoint.propose` and validate the reply against `control-v2.schema.json#/$defs/Reply`; assert failure on `if ok == false then result: Empty`.

6. **[Blocker] `HOLD` replies emit undeclared `error_detail.stage`**
   - **Location:** `[CITED] standpoint/coordinator.py:_reply@80865eed7552de393e5fb2d4ee1224b9a18970d6`
   - **Detail:** `_reply` passes `None` for `supplied` to `_with_error_detail` when `outcome.code == "HOLD"`, so `_with_error_detail` defaults `stage` to `reply["op"]` (e.g. `standpoint.wait_verify`), which matches none of the `error_detail.oneOf` branches.
   - **Minimal external test:** Trigger a `HOLD` reply on `standpoint.wait_verify` and validate `reply["error_detail"]` against `control-v2.schema.json`.

7. **[Major] 36 `_RESIDENT_OPEN_REFUSALS` and `LaunchPrerequisiteError(code=None)` collapse into `LAUNCH_FAILED`**
   - **Location:** `[CITED] standpoint/coordinator.py:open_browser@80865eed7552de393e5fb2d4ee1224b9a18970d6`, `[CITED] standpoint/session.py:LaunchPrerequisiteError@80865eed7552de393e5fb2d4ee1224b9a18970d6`
   - **Detail:** Distinct CDP, display, and prerequisite failures collapse to `Reply.code = "LAUNCH_FAILED"`, forcing callers to parse `error_detail.reason` (which itself can be overwritten to `"not_captured"` by `with_launch_stderr`).
   - **Minimal external test:** Invoke `standpoint.session.open` with a non-0700 private directory and compare `Reply.code` (`LAUNCH_FAILED`) against `error_detail.reason` (`private_prefix_required`).

8. **[Major] `browser_window_timeout` -> `window_profile_unproved` code/reason split & uppercase `VM_*` rewrite**
   - **Location:** `[CITED] src/environment.rs:launch_stage_detail,SerialPty,SerialChild@80865eed7552de393e5fb2d4ee1224b9a18970d6`
   - **Detail:** `launch_stage_detail` rewrites `error.code` from `browser_window_timeout` to `window_profile_unproved` after writing `detail["reason"] = "browser_window_timeout"`, and rewrites any non-`[a-z0-9_]+` code (including `VM_IDENTITY_UNPROVED`, `VM_PIN_MISMATCH`, `VM_LAUNCH_EXITED`, and `invalid_message: <e>`) to `launch_failed`.
   - **Minimal external test:** Pass a `Fault::refuse("VM_PIN_MISMATCH")` through `browser_open_stage` and assert `fault.code == "launch_failed"` while `detail["reason"] == "launch_failed"`.

9. **[Major] `-32602` vs `UNSUPPORTED_CAPABILITY` boundary drift**
   - **Location:** `[CITED] standpoint/coordinator.py:_FacadeRegistry,OwnedBrowser,SerialVmActor,TransportCoordinator@80865eed7552de393e5fb2d4ee1224b9a18970d6`
   - **Detail:** Unsupported or unavailable action/capability requests split unpredictably between raw JSON-RPC `InvalidRequest(-32602)` and structured `Reply` `Outcome(False, "UNSUPPORTED_CAPABILITY")`.
   - **Minimal external test:** Send an unavailable action kind to `SessionActor` vs `SerialVmActor` and assert one returns JSON-RPC `-32602` while another returns `Reply` `UNSUPPORTED_CAPABILITY`.

10. **[Major] Unmapped `io::Error` -> `"runtime"` and unhandled `WireError` in `host_request`**
    - **Location:** `[CITED] src/lib.rs:From<io::Error>,From<serde_json::Error>@80865eed7552de393e5fb2d4ee1224b9a18970d6`, `[CITED] src/environment.rs:startup_io,system_io@80865eed7552de393e5fb2d4ee1224b9a18970d6`, `[CITED] standpoint/session.py:host_request@80865eed7552de393e5fb2d4ee1224b9a18970d6`
    - **Detail:** Unmapped OS/JSON errors collapse to `"runtime"` or `"invalid_message: <e>"`, and `host_request` fails to catch `WireError` / `HostError`, crashing with an unhandled Python traceback instead of structured JSON on `stderr`.
    - **Minimal external test:** Run `host_request` against a missing or malformed fixture/socket and assert a non-JSON Python traceback on `stderr`.

11. **[Minor] `click_fault` timing truncation and undeclared `effect.reason`**
    - **Location:** `[CITED] src/cdp.rs:click_fault@80865eed7552de393e5fb2d4ee1224b9a18970d6`
    - **Detail:** `click_fault` strips `_t<elapsed>_b<budget>` suffixes only when `detail.len() > 64`, and `src/cdp.rs` emits `{"kind":"unproved","reason":error.code}` in `effect` without a schema declaration in `control-v2.schema.json`.
    - **Minimal external test:** Trigger a click failure with `detail` length 65 ending in `_t100_b50` and assert the suffix is stripped while length 64 preserves it.
