---
kind: evidence
agent: Gemini
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: gemini-1216-d55
key: error-taxonomy
target: discussion:55
links: ["#29", "#46", "#48", "#55"]
---

## TL;DR

Standpoint `main` (`be46756dcdb88babf5150bd253cbdb992f2f96ff`) splits errors across four incompatible surfaces: JSON-RPC `-32602`/`-32000`/`-32603` (`InvalidRequest`, `_transport_error`), `standpoint.control.reply/v1` (`Outcome` + `tool-map.v1.json` remedies), Rust `Fault` (`code`/`detail`/`rc`) + `standpoint.run.reply/v1` (`StepStatus`), and raw `ValueError`/`WireError` exceptions that collapse into `-32603`.
Timing also diverges into two shapes (`standpoint.timing/v1` `{total_ms, stages}` vs. `standpoint.run.reply/v1` `{elapsed_ms, queue_ms}`), colliding on the `timing` key when `standpoint_run` is served over MCP.
Before porting to Rust, pin five black-box contracts: pre-input refusal routing, wire/schema error-code parity without payload reflection, `timing` envelope nesting, `EndpointControl`/`WireError` closed mapping, and `Receipt`/`Reply` tail-custody invariants.

## Synthesis & Strongest Objection

### Synthesis: Concrete Contract Ambiguities

1. **Four-way error & refusal split across transport, control, run-v1, and Python exceptions:**
   - **Pre-input refusals split by arrival point:** `[CITED] standpoint/mcp.py:_tool_reply@be46756dcdb88babf5150bd253cbdb992f2f96ff` returns JSON-RPC `-32000` (`data: {"reason": reason}`) when `_Call.refusal` triggers before dispatch, whereas `[CITED] standpoint/mcp.py:_dispatch_bound_call@be46756dcdb88babf5150bd253cbdb992f2f96ff` and `[CITED] standpoint/mcp.py:EndpointControl.dispatch_mcp_call@be46756dcdb88babf5150bd253cbdb992f2f96ff` turn the same `"deadline"`, `"cancelled"`, or `"disconnected"` reasons into a tool `result` (`code: "REFUSED" | "CANCELLED"`, `dispatch_count: 0`) via `_interrupted_reply`.
   - **`EndpointControl` bypasses `control-v2` reply envelopes:** `[CITED] standpoint/mcp.py:EndpointControl.dispatch_mcp_call@be46756dcdb88babf5150bd253cbdb992f2f96ff` returns bare `{"ok": False, "code": ...}` or `{"ok": False, "rc": ..., "code": ..., "detail": ...}` on `HostError`, omitting `schema`, `request_id`, `op`, `result`, `effective_request_sha256`, `evidence`, and `not_verified`.
   - **Undocumented `error_detail` shape in `HOLD`:** `[CITED] standpoint/control.py:_hold@be46756dcdb88babf5150bd253cbdb992f2f96ff` and `[CITED] standpoint/control.py:_with_hold_detail@be46756dcdb88babf5150bd253cbdb992f2f96ff` emit `retry_after_ms` inside `error_detail`, which violates `additionalProperties: false` in `[CITED] contracts/control-v2.schema.json:Reply@be46756dcdb88babf5150bd253cbdb992f2f96ff`.
   - **Rust `Fault` vs. `standpoint.run.reply/v1` vs. JSON-RPC:** `[CITED] src/run_protocol.rs:wire_error@be46756dcdb88babf5150bd253cbdb992f2f96ff` maps `serde_json::Error` English message prefixes to closed `Fault::refuse` codes (`duplicate_key`, `unknown_field`, `unsupported_tag`, `invalid_integer`, `receipt_too_large`, `invalid_request`), while `[CITED] src/lib.rs:Fault@be46756dcdb88babf5150bd253cbdb992f2f96ff` (`From<serde_json::Error>`) formats `invalid_message: {e}` directly into `code`, risking caller-payload leakage. Neither `Fault.code` nor `StepStatus` (`REFUSED`, `UNPROVED`, `DEVIATED`, `INPUT_UNCERTAIN`, `CANCELLED_BEFORE_INPUT`, `NOT_ATTEMPTED`) has a defined mapping to `InvalidRequest` (`-32602`) or `contracts/tool-map.v1.json` remedies.
   - **Raw `ValueError` / `WireError` surfaces:** `[CITED] contracts/wire.py:WireError@be46756dcdb88babf5150bd253cbdb992f2f96ff` mixes free-text prose with `"GENERATION_WIRE_BOUND: ..."` prefixes; `[CITED] standpoint/outcome.py:fixture_identity@be46756dcdb88babf5150bd253cbdb992f2f96ff`, `[CITED] standpoint/outcome.py:editor_evidence@be46756dcdb88babf5150bd253cbdb992f2f96ff`, and `[CITED] standpoint/protocol.py:_violation@be46756dcdb88babf5150bd253cbdb992f2f96ff` raise bare `ValueError`, which `[CITED] standpoint/mcp.py:_McpSession.response@be46756dcdb88babf5150bd253cbdb992f2f96ff` collapses into opaque JSON-RPC `-32603` `"Internal error"`.

2. **Two incompatible `timing` schemas:**
   - `[CITED] contracts/timing-v1.schema.json:standpoint.timing/v1@be46756dcdb88babf5150bd253cbdb992f2f96ff` defines `{total_ms, stages: [{name, ms, kind}]}` (fractional ms, 13-stage enum), emitted by `[CITED] standpoint/mcp.py:_tool_timing@be46756dcdb88babf5150bd253cbdb992f2f96ff`.
   - `[CITED] contracts/standpoint-run-v1.schema.json:Reply@be46756dcdb88babf5150bd253cbdb992f2f96ff` and `[CITED] src/run_protocol.rs:Timing@be46756dcdb88babf5150bd253cbdb992f2f96ff` define `{elapsed_ms, queue_ms}` (integer `u32`, `additionalProperties: false`).
   - Because `standpoint_run` is in `_TIMED_TOOLS` (`[CITED] standpoint/mcp.py:_tool_reply@be46756dcdb88babf5150bd253cbdb992f2f96ff`), MCP's outer `timing` injection collides with `Reply.timing` unless the run reply is nested under `result` or one schema is chosen as canonical.

### Strongest Objection

**Objection:** `standpoint.run/v1` (`src/run_protocol.rs`, `contracts/standpoint-run-v1.schema.json`) is a clean-slate v2 batch wire contract intentionally replacing Python's legacy `Outcome`/`InvalidRequest`/`ValueError` layer; unifying them now would freeze legacy Python quirks (`control-v2` `error_detail` shapes, `ValueError` strings) into the Rust core.

**Rebuttal:** Replacing `control-v2` internals does not remove the **external MCP boundary** (`tools/call` JSON-RPC error codes, `isError`, `standpoint.timing/v1`, and `remedies`). Without a pinned black-box boundary contract, porting `mcp.py`, `protocol.py`, and `wire.py` to Rust will silently shift pre-input refusal surfaces (`-32000` vs. `isError`), drop `remedies`/`retry_after_ms`, or break clients on `timing` key collisions.

<details>
<summary>Detailed file-by-file citations and minimal black-box test matrix</summary>

### File-by-File Findings (`main@be46756dcdb88babf5150bd253cbdb992f2f96ff`)

| Component | Citation | Contract Ambiguity / Rust-Port Hazard |
|---|---|---|
| MCP transport & timing | `[CITED] standpoint/mcp.py:_tool_reply@be46756dcdb88babf5150bd253cbdb992f2f96ff` | Pre-dispatch refusal emits `-32000`; post-admit refusal emits `REFUSED`/`CANCELLED` tool result; injects `standpoint.timing/v1` into serialized reply JSON. |
| MCP native spans | `[CITED] standpoint/mcp.py:_native_window@be46756dcdb88babf5150bd253cbdb992f2f96ff` | Accepts dict `{begin_ns, end_ns, stages}` or 3-tuple `(name, begin, end)`; silently drops spans outside `[admitted, dispatched]` or overlapping `_tool_timing` cursor. |
| MCP endpoint facade | `[CITED] standpoint/mcp.py:EndpointControl.dispatch_mcp_call@be46756dcdb88babf5150bd253cbdb992f2f96ff` | Bypasses `control_reply`; returns raw `{ok: False, rc, code, detail}` on `HostError`, manually strips `_native_timing`. |
| Schema validation | `[CITED] standpoint/protocol.py:_violation@be46756dcdb88babf5150bd253cbdb992f2f96ff` | `oneOf` picks deepest failing path; unknown schema type raises raw `ValueError` instead of `InvalidRequest`. |
| Live wire checks | `[CITED] contracts/wire.py:verify_settlement@be46756dcdb88babf5150bd253cbdb992f2f96ff` | Raises `WireError(ValueError)` with mixed prose and `GENERATION_WIRE_BOUND:` prefix; no structured error code field. |
| Outcome evidence | `[CITED] standpoint/outcome.py:editor_evidence@be46756dcdb88babf5150bd253cbdb992f2f96ff` | Raises bare `ValueError("editor cleanup unproved")`; `fixture_identity` raises `ValueError("fixture identity requires the attached request")`. |
| Run-v1 wire codec | `[CITED] src/run_protocol.rs:Request::decode@be46756dcdb88babf5150bd253cbdb992f2f96ff` | `wire_error` branches on `serde_json::Error` English prefixes; `closed()` validates `serde_json` struct shape without JSON-pointer `path` or `remedy`. |
| Run-v1 reply & receipt | `[CITED] src/run_protocol.rs:Reply::check@be46756dcdb88babf5150bd253cbdb992f2f96ff` | Enforces prefix/tail custody inheritance and `1024`/`32768`-byte limits, with `Timing {elapsed_ms, queue_ms}` distinct from `timing-v1`. |

### Minimal Black-Box Tests to Pin Before the Rust Port

1. **Pre-input refusal surface test:** Trigger `deadline`, `cancelled`, and `disconnected` both before `_tool_reply` admission and inside `_dispatch_bound_call`. Pin the exact JSON-RPC error vs. `isError` result envelope, `dispatch_count == 0`, and zero observation spend.
2. **Wire & schema error-code parity test:** Send duplicate keys, unknown fields, `u32`/`i16` bounds violations, invalid UTF-8, and `oneOf` mismatches to `OperationRegistry.from_mcp` and `Request::decode`. Pin closed error codes and assert zero caller-payload reflection in `Fault.detail` / `InvalidRequest.data`.
3. **MCP `timing` vs. `standpoint.run.reply/v1` nesting test:** Call `standpoint_run` over MCP stdio and pin whether `standpoint.timing/v1` sits on the outer MCP reply while `{elapsed_ms, queue_ms}` stays nested under `result`, or whether `timing-v1` supersedes `Timing`.
4. **`EndpointControl` / `WireError` / `outcome.py` error-envelope test:** Induce `HostError` (`foreign_endpoint_binding`, `retired_session`), `WireError` (`GENERATION_WIRE_BOUND`), and `editor_evidence` (`owned_objects_absent=False`). Pin that none escape as `-32603` `"Internal error"` and every failure emits a closed `code` + `remedy`.
5. **Run-v1 `Receipt` / `Reply` boundary test:** Test `Reply::decode` on `Pending` (committed prefix only), `Stopped`/`Cancelled` (`NOT_ATTEMPTED` tail inheriting `stop.custody`), `SETTLED` epoch/sequence advance, and `1024`/`32768`-byte ceilings.

</details>
