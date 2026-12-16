---
kind: report
target: wiki
title: "Bake-off B — standpoint/mcp.py (GeminiTask)"
role: reviewer
---

- **Start time (UTC):** `2026-12-16T11:30:57Z`
- **End time (UTC):** `2026-12-16T11:34:20Z`
- **Repository:** `oguirado/Standpoint`
- **Commit SHA:** `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module:** `standpoint/mcp.py` (cross-checked against `standpoint/control.py`, `standpoint/protocol.py`, `standpoint/coordinator.py`, `standpoint/cli.py`, `contracts/control-v2.schema.json`, and `contracts/tool-map.v1.json`)

## TL;DR

`standpoint/mcp.py` has clean stdio framing, bounded pending-queue backpressure, careful RPC-ID reservation across async `ACCEPTED` owners, and strict native timing validation. Two real defects were verified at `80865eed7552de393e5fb2d4ee1224b9a18970d6` (1 `major`, 1 `minor`, 0 `blocker`):

1. **Major — `_interrupted_reply` turns cancelled/disconnected non-`PROPOSE` calls into `ok: True` (`isError: false`):** when a non-`PROPOSE` MCP call (`standpoint_session_open`, `standpoint_observe`, `standpoint_wait_verify`, `standpoint_session_close`, `standpoint_session_resume`, etc.) is cancelled or disconnected between `_tool_reply`'s admission check and `call.admit()`, `_dispatch_bound_call` returns `_interrupted_reply(...)` with `Outcome(True, "CANCELLED")`, producing a successful MCP tool result (`isError: false`, `ok: true`) with none of the operation's result payload.
2. **Minor — `_TIMED_TOOLS` contract drift:** `_TIMED_TOOLS` lists `{"standpoint_propose", "standpoint_wait_verify", "standpoint_run"}` (`standpoint_run` does not exist in the MCP tool map), while omitting four MCP tools that accept `timeout_ms` in `_FacadeRegistry` (`standpoint_session_open`, `standpoint_observe`, `standpoint_session_close`, `standpoint_session_resume`). As a result, expired queued calls for those four tools bypass pre-admission deadline enforcement in `_Call.deadline_ns`.

## Findings

### 1. `_interrupted_reply` returns `ok: True` (`isError: false`) for cancelled/disconnected non-`PROPOSE` operations

- **Severity:** `major`
- **Concrete trace:**
  - `[CITED] standpoint/mcp.py:_interrupted_reply@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 417–423)
  - `[CITED] standpoint/mcp.py:_dispatch_bound_call@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 521–522)
  - `[CITED] standpoint/mcp.py:_tool_reply@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 568)
  - Compare with `[CITED] standpoint/coordinator.py:SessionActor.open@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1653, 1706), which returns `Outcome(False, "CANCELLED")`.
- **Trigger input or sequence:**
  1. Client sends a non-`PROPOSE` `tools/call` (e.g., `standpoint_session_open`, `standpoint_observe`, `standpoint_session_close`, `standpoint_wait_verify`).
  2. `_tool_reply` passes line 538 (`call.refusal(admitted)` is `None`) and enters `_dispatch_bound_call`.
  3. While `from_mcp` / `resolve` is executing (e.g., during `_facade_live` status check), `notifications/cancelled` arrives for the RPC id (or stdin EOF arrives on a non-`_EOF_QUERIES` tool), setting `call._reason = "cancelled"` (or `"disconnected"`).
  4. Line 505 (`call.admit()`) returns `"cancelled"` (or `"disconnected"`), and line 522 returns `_interrupted_reply(request, digest(canonical(request)), reason)`.
- **Expected vs. actual behaviour:**
  - **Expected:** Only `PROPOSE` treats `CANCELLED` as `ok: True` (to carry certified `dispatch_count: 0` delivery evidence); non-`PROPOSE` operations cancelled before dispatch should return `ok: False` (`isError: true`), matching `SessionActor.open` (`Outcome(False, "CANCELLED")`) and `_tool_reply:538` (which refuses the exact same cancellation 1ms earlier as JSON-RPC error `-32000`).
  - **Actual:** `_interrupted_reply` unconditionally constructs `Outcome(code == "CANCELLED", code)`, returning `ok: True`, `code: "CANCELLED"`, `result: {"reason": "cancelled"}`, and MCP `isError: false` for all non-`PROPOSE` tools.

### 2. `_TIMED_TOOLS` omits four `timeout_ms`-bearing MCP tools and names nonexistent `standpoint_run`

- **Severity:** `minor`
- **Concrete trace:**
  - `[CITED] standpoint/mcp.py:_TIMED_TOOLS@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 32: `_TIMED_TOOLS = {"standpoint_propose", "standpoint_wait_verify", "standpoint_run"}`)
  - `[CITED] standpoint/mcp.py:_Call.__init__@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 99–102)
  - `[CITED] standpoint/coordinator.py:_FacadeRegistry.__init__@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 173–183)
- **Trigger input or sequence:**
  1. Client pipelines a `standpoint_session_open` (or `standpoint_observe`, `standpoint_session_close`, `standpoint_session_resume`) request with `arguments: {..., "timeout_ms": 50}` behind a slower preceding RPC on the stdio lane.
  2. The preceding RPC takes >50 ms, so the queued call's `timeout_ms` budget has already expired before `_tool_reply` dequeues it.
  3. Because the tool name is not in `_TIMED_TOOLS`, `_Call.__init__` sets `self.deadline_ns = None`.
- **Expected vs. actual behaviour:**
  - **Expected:** `_TIMED_TOOLS` matches the MCP tools whose schemas accept `timeout_ms`, so `_Call.deadline_ns` is populated and `_tool_reply:538` / `call.admit()` refuse already-expired queued calls with `"deadline"` before dispatching them to the coordinator.
  - **Actual:** `_Call.deadline_ns` is `None` for `standpoint_session_open`, `standpoint_observe`, `standpoint_session_close`, and `standpoint_session_resume` (while `_TIMED_TOOLS` contains the nonexistent tool name `"standpoint_run"`). Expired queued calls are not refused at the MCP transport boundary and are still submitted to `TransportCoordinator._dispatch_request` (e.g., spawning a background `SessionActor.open` launch for an already-expired open request).
