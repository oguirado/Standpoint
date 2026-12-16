---
kind: report
target: wiki
title: Bake-off B — standpoint/mcp.py (GeminiTask)
role: reviewer
---

# Bake-off B — `standpoint/mcp.py` (GeminiTask)

- **Repository / Pinned Commit:** `oguirado/Standpoint` @ `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module Reviewed:** `standpoint/mcp.py` (with callers/callees in `standpoint/control.py`, `standpoint/coordinator.py`, `standpoint/cli.py`, `standpoint/protocol.py`, `src/ipc.rs`, and contracts in `contracts/timing-v1.schema.json` and `contracts/tool-map.v1.json`)
- **Start Time (UTC):** `2026-12-16T10:49:10Z`
- **End Time (UTC):** `2026-12-16T10:56:53Z`

## TL;DR

Found **2 `major`** defects (0 `blocker`, 0 `minor`):

1. **Pre-dispatch cancellation/disconnect of non-`PROPOSE` tools turns into `ok: true` / `isError: false`** because `_interrupted_reply` unconditionally passes `ok = (code == "CANCELLED")` to `Outcome` for every operation rather than scoping `ok = True` to `PROPOSE`.
2. **In-flight and post-`ACCEPTED` MCP proposal cancellation/disconnect (`request.mcp_call` / `_Call.bind_control`) is unwired** in `TransportCoordinator` and all actors at `80865eed7552de393e5fb2d4ee1224b9a18970d6`, making `notifications/cancelled` and `_serve`'s immediate `ingress.disconnect()` no-ops once `dispatcher._dispatch` begins.

Framing, typed request-ID reservation, queue-overflow handling, `timing/v1` stage accounting, `_observation_content`, and `EndpointControl` binding/rejoin guards matched their contracts without defects.

## Findings

### 1. Pre-dispatch cancellation or disconnect of non-`PROPOSE` tools returns `ok: true` and `isError: false`

- **Severity:** `major`
- **Citations:**
  - `[CITED] standpoint/mcp.py:_interrupted_reply@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 417–423)
  - `[CITED] standpoint/mcp.py:_dispatch_bound_call@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 504–522)
  - `[CITED] standpoint/mcp.py:_tool_reply@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 568)
  - Contrast: `[CITED] standpoint/coordinator.py:SessionActor.open@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1651–1653, 1705–1706) and `[CITED] standpoint/mcp.py:EndpointControl.dispatch_mcp_call@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 790–794)
- **Trigger sequence:**
  1. A client sends any non-`PROPOSE` `tools/call` on a `Dispatcher`-backed lane (`TransportCoordinator` or `ResidentControl`), such as `standpoint_session_open`, `standpoint_observe`, `standpoint_session_close`, `standpoint_wait_verify`, `standpoint_session_resume`, `standpoint_capabilities`, `standpoint_launch_list`, or `standpoint_session_list`.
  2. `_tool_reply` checks `call.refusal(admitted)` (line 538) and gets `None`, then enters `_dispatch_bound_call`.
  3. While `dispatcher.registry.from_mcp(...)` runs (line 497, including schema validation or `resolve_context` for `standpoint_session_close` with an opaque `context` token), the reader thread processes `notifications/cancelled` for that request ID (or stdin EOF / output disconnect on any tool outside `_EOF_QUERIES`) and calls `call.interrupt("cancelled" | "disconnected", when)`.
  4. `call.admit()` (line 505 or 512) returns `"cancelled"` (or `"disconnected"`).
  5. Because `request["op"] != PROPOSE`, line 521–522 returns `_interrupted_reply(request, digest(canonical(request)), reason)`.
  6. `_interrupted_reply` computes `code = "CANCELLED"` and calls `control_reply(request, sha, Outcome(code == "CANCELLED", code))`, which sets `reply["ok"] = True`.
  7. `_tool_reply` (line 568) computes `is_error = json_bytes(not reply["ok"])`, emitting `"isError": false`.
- **Expected behaviour:** Only `PROPOSE` carries a structured `CANCELLED` proposal outcome with `ok: true` (`status: "CANCELLED_BEFORE_INPUT"`, `dispatch_count: 0`, matching `SessionActor.propose`). A non-`PROPOSE` call cancelled before dispatch did not open/close a session, capture an observation, or verify a proposal; it should return `ok: false` and MCP `isError: true`, matching `SessionActor.open` (`Outcome(False, "CANCELLED")` at `coordinator.py:1653, 1706`) and `EndpointControl.dispatch_mcp_call` (`{"ok": False, ...}` at `mcp.py:794`).
- **Actual behaviour:** The server returns `{"ok": true, "code": "CANCELLED", "result": {"reason": "cancelled"}}` with MCP `"isError": false`, turning a pre-dispatch cancellation error path into a success reply with missing operation result fields.

### 2. In-flight and post-`ACCEPTED` MCP proposal cancellation and disconnect hooks (`request.mcp_call` / `_Call.bind_control`) are unwired

- **Severity:** `major`
- **Citations:**
  - `[CITED] standpoint/mcp.py:_Call.bind_control@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 138–149)
  - `[CITED] standpoint/mcp.py:_Call.interrupt@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 150–159)
  - `[CITED] standpoint/mcp.py:_Call.follow@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 161–167)
  - `[CITED] standpoint/mcp.py:_dispatch_bound_call@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 518–529)
  - `[CITED] standpoint/mcp.py:_serve@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 343–345)
  - `[CITED] standpoint/coordinator.py:TransportCoordinator._dispatch_request@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3257–3399) and `[CITED] standpoint/coordinator.py:TransportCoordinator._run@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2955–2985)
  - Documented in `CHANGELOG.md` (`AUDR09`, line 40: "Keeps accepted MCP proposals interruptible and journals pre-input refusals for replay") and inline contract comments in `standpoint/mcp.py` (lines 162–163, 343–344, 519).
- **Trigger sequence:**
  1. A client submits `standpoint_propose` (`dry_run: false`) over `standpoint mcp` (`TransportCoordinator`).
  2. `_dispatch_bound_call` passes `call.admit(...)` (line 512), sets `request.mcp_call = call` (line 520), and calls `dispatcher._dispatch(request, identity)` (line 523).
  3. Either:
     - (a) while the proposal is executing inside `dispatcher._dispatch` (or after `ACCEPTED` is returned and `call.follow(response[1])` is registered at line 529), the client sends `notifications/cancelled` for that request ID; or
     - (b) `_write_reply(sink, encoded)` raises `BrokenPipeError` while writing `ACCEPTED`, and `_serve`'s `finally:` block immediately calls `ingress.disconnect()` (line 345).
  4. `_Ingress._interrupt` / `_Ingress.disconnect` invokes `call.interrupt("cancelled" | "disconnected", when)`.
  5. Across the entire repository at `80865eed7552de393e5fb2d4ee1224b9a18970d6`, no code outside `standpoint/mcp.py` reads `request.mcp_call` or calls `call.bind_control(...)`. `call._control` remains `None`, so `call.interrupt(...)` returns `None` without waking or cancelling the running actor.
- **Expected behaviour:** Once a `standpoint_propose` request is admitted (including after returning `ACCEPTED` or on a failed write of `ACCEPTED`), `notifications/cancelled` or stdio disconnect invokes the bound request-scoped `control.cancel()` / `control.disconnect()` handle so the live actor can abort pre-input work immediately.
- **Actual behaviour:** `request.mcp_call` is attached and followed on `ACCEPTED` in `standpoint/mcp.py`, but never consumed or bound by `TransportCoordinator`, `SessionActor`, `_PreparedVmActor`, or `Dispatcher`. Both `notifications/cancelled` and `_serve`'s immediate `ingress.disconnect()` silently no-op on in-flight and `ACCEPTED` proposals (on disconnect, the actor is only interrupted later when `cli.py` calls `coordinator.shutdown()` after `ingress.reader.join()`).
