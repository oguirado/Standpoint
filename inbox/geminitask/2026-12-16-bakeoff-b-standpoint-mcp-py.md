---
kind: report
target: wiki
title: Bake-off B — standpoint/mcp.py (GeminiTask)
role: reviewer
---

# Independent Defect & Contract-Drift Review: `standpoint/mcp.py`

- **Pinned source:** `oguirado/Standpoint` @ `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Review started (UTC):** `2026-12-16T11:08:13Z`
- **Review finished (UTC):** `2026-12-16T11:14:34Z`

## TL;DR

Five concrete defects were identified in `standpoint/mcp.py` at commit `80865eed7552de393e5fb2d4ee1224b9a18970d6` (**0 blocker, 3 major, 2 minor**):

1. **Major:** In-flight cancellation (`notifications/cancelled`) and disconnect/failed-`ACCEPTED`-write propagation (`_Call.bind_control`, `request.mcp_call`, `_Call.follow`) are completely unwired in every production dispatcher (`TransportCoordinator`, `Dispatcher`, and `EndpointControl`), leaving `call._control` permanently `None`.
2. **Major:** `_interrupted_reply` unconditionally sets `Outcome(code == "CANCELLED", code)`, turning cancelled/disconnected non-`PROPOSE` operations (such as `standpoint_session_open`, `standpoint_observe`, `standpoint_session_close`, `standpoint_wait_verify`) into `ok: true` / MCP `isError: false`.
3. **Major:** `_TIMED_TOOLS` omits four MCP tools whose facade schema accepts `timeout_ms` (`standpoint_session_open`, `standpoint_observe`, `standpoint_session_close`, `standpoint_session_resume`) while listing non-existent `standpoint_run`, so expired queued calls for those four tools are not refused before dispatch.
4. **Minor:** `EndpointControl` does not implement `clear_action_contexts` (or otherwise release `self.frame` when `serve()` exits), drifting from `contracts/tool-map.v1.json` profile `E` (`"EndpointControl releases frame credit on EOF"`) and leaking native frame credit for any direct caller of `serve(EndpointControl(...), ...)`.
5. **Minor:** `EndpointControl.dispatch_mcp_call` bypasses nested schema validation on `proposal` without guarding UTF-8 encoding in `json_bytes(proposal)`, turning lone-surrogate client input into `-32603 Internal error` instead of a `-32602` validation refusal.

---

## Findings

### 1. In-flight cancellation and `ACCEPTED` disconnect propagation are unwired in all production dispatchers (`major`)

- **Citations:**
  - `[CITED] standpoint/mcp.py:_Call.bind_control@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 138–148)
  - `[CITED] standpoint/mcp.py:_Call.interrupt@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 150–159)
  - `[CITED] standpoint/mcp.py:_Call.follow@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 161–166)
  - `[CITED] standpoint/mcp.py:_serve@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 341–346)
  - `[CITED] standpoint/mcp.py:_dispatch_bound_call@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 518–529)
  - `[CITED] standpoint/mcp.py:EndpointControl.dispatch_mcp_call@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 764–800)
  - `[CITED] standpoint/coordinator.py:SessionActor.propose@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2235–2271)
- **Trigger:**
  1. Client sends a `tools/call` for `standpoint_propose` (or `endpoint_propose`).
  2. The request passes `call.admit(...)` (`standpoint/mcp.py:505, 512` or `790`), `_dispatch_bound_call` attaches `request.mcp_call = call` (line 520), and dispatch enters `dispatcher._dispatch(request, identity)` (line 523) or `self.client.endpoint_proposal(...)` (line 795).
  3. While the operation is executing — or after `TransportCoordinator._dispatch` returns `ACCEPTED` and `_write_reply(sink, encoded)` fails with `BrokenPipeError` — the client sends `notifications/cancelled` for that `requestId` or disconnects stdio.
- **Expected behaviour:** As documented in `_Call.bind_control`, `_Call.follow` (`"ACCEPTED ends the RPC, but the actor can still be waiting to bind control or send input"`), and `_serve` lines 343–345 (`"In particular, a failed write of ACCEPTED disconnects the still-live owner immediately, without waiting for the reader's next poll"`), `call.interrupt("cancelled" | "disconnected", when)` should return and invoke the owner's `cancel`/`disconnect` wake handle so the in-flight actor halts before delivering input.
- **Actual behaviour:** Nowhere in the repository does any production code read `request.mcp_call` or call `call.bind_control(...)`. `TransportCoordinator` / `SessionActor.propose` builds `DispatchCancellation` solely from `self._current_authority(...)` (`standpoint/coordinator.py:2235`), and `EndpointControl.dispatch_mcp_call` never binds a control handle. Consequently, `call._control` is always `None`, `call.interrupt(...)` always returns `None`, and neither `notifications/cancelled` nor a broken-pipe disconnect after `ACCEPTED` can interrupt an in-flight call.

---

### 2. `_interrupted_reply` reports `ok: true` / MCP `isError: false` for cancelled non-`PROPOSE` operations (`major`)

- **Citations:**
  - `[CITED] standpoint/mcp.py:_interrupted_reply@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 417–423)
  - `[CITED] standpoint/mcp.py:_dispatch_bound_call@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 521–522)
  - `[CITED] standpoint/mcp.py:_tool_reply@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 568)
  - `[CITED] standpoint/coordinator.py:SessionActor.open@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1651–1653, 1705–1706)
- **Trigger:**
  1. Client calls a non-`PROPOSE` MCP tool (e.g., `standpoint_session_open`, `standpoint_observe`, `standpoint_session_close`, or `standpoint_wait_verify`).
  2. The call passes the initial `call.refusal(admitted)` check at `_tool_reply:538` and enters `_dispatch_bound_call`.
  3. Before `call.admit()` executes at line 505 (e.g., during `dispatcher.registry.from_mcp(...)`), `notifications/cancelled` arrives for that `requestId` (or the input stream disconnects).
  4. `call.admit()` returns `"cancelled"` (or `"disconnected"`), and lines 521–522 return `_interrupted_reply(request, digest(canonical(request)), reason)`.
- **Expected behaviour:** A cancelled non-`PROPOSE` operation should return `ok: false` and MCP `isError: true`, consistent with `SessionActor.open` returning `Outcome(False, "CANCELLED")` (`standpoint/coordinator.py:1653, 1706`).
- **Actual behaviour:** `_interrupted_reply` unconditionally constructs `Outcome(code == "CANCELLED", code)` at line 422 regardless of `request["op"]`. For `"cancelled"` and `"disconnected"`, `code == "CANCELLED"` evaluates to `True`, producing `{"ok": true, "code": "CANCELLED", "result": {"reason": "cancelled"}}` and causing `_tool_reply:568` (`is_error = json_bytes(not reply["ok"])`) to emit MCP `"isError": false`.

---

### 3. `_TIMED_TOOLS` omits four facade tools that accept `timeout_ms` and lists non-existent `standpoint_run` (`major`)

- **Citations:**
  - `[CITED] standpoint/mcp.py:_TIMED_TOOLS@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 32)
  - `[CITED] standpoint/mcp.py:_Call.__init__@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 99–102)
  - `[CITED] standpoint/coordinator.py:_FacadeRegistry.__init__@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 173–183)
  - `[CITED] contracts/tool-map.v1.json@80865eed7552de393e5fb2d4ee1224b9a18970d6` (`standpoint.cli.run` has `"mcp_name": null`)
- **Trigger:**
  1. Client sends a `tools/call` for `standpoint_session_open`, `standpoint_observe`, `standpoint_session_close`, or `standpoint_session_resume` with a positive `timeout_ms` (e.g., `timeout_ms: 50`) while an earlier request holds the single-threaded consumer loop for >50 ms.
  2. `_Call.__init__` checks `name in _TIMED_TOOLS` (`{"standpoint_propose", "standpoint_wait_verify", "standpoint_run"}`), which evaluates to `False`.
- **Expected behaviour:** All MCP tools whose schema accepts `timeout_ms` (`standpoint_session_open`, `standpoint_observe`, `standpoint_propose`, `standpoint_session_close`, `standpoint_session_resume`, `standpoint_wait_verify`) should populate `self.deadline_ns` at ingress so calls whose deadline already elapsed while queued are refused pre-dispatch (`_tool_reply:538` / `_dispatch_bound_call:505`) rather than starting new side effects.
- **Actual behaviour:** `self.deadline_ns` remains `None` for `standpoint_session_open`, `standpoint_observe`, `standpoint_session_close`, and `standpoint_session_resume`. An expired queued call is still admitted and dispatched to `TransportCoordinator`, which launches the actor job (e.g., opening or closing a session) and immediately times out waiting for the future, returning `ACCEPTED` for work that should have been refused pre-dispatch. Meanwhile, `_TIMED_TOOLS` includes `"standpoint_run"`, which is not an MCP tool in `contracts/tool-map.v1.json`.

---

### 4. `EndpointControl` does not release its native frame credit on EOF/shutdown inside `serve()` (`minor`)

- **Citations:**
  - `[CITED] standpoint/mcp.py:serve@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 36–48)
  - `[CITED] standpoint/mcp.py:EndpointControl@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 720–814)
  - `[CITED] contracts/tool-map.v1.json@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 45: `"cleanup_owner": "EndpointControl releases frame credit on EOF. The endpoint owner detaches the viewer."`)
  - `[CITED] standpoint/cli.py:_endpoint_request@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2855–2857)
- **Trigger:**
  1. A caller instantiates `control = EndpointControl(client, host, selector)` and invokes `serve(control, source, sink)` directly (without `cli.py`'s external `finally: control.frame = None` wrapper).
  2. Client calls `endpoint_observe` (setting `control.frame` to the native frame handle) and then closes `source` (EOF) or breaks `sink`.
- **Expected behaviour:** Per `contracts/tool-map.v1.json` profile `E`, `EndpointControl` itself should release `self.frame` when `serve()` exits on EOF or transport error (e.g., by implementing `clear_action_contexts`, which `serve()` already invokes in its `finally` block at lines 46–48).
- **Actual behaviour:** `EndpointControl` does not define `clear_action_contexts`, and `serve()` does not clear `control.frame`. `control.frame` remains bound after `serve()` returns or raises, leaking the native frame credit until the caller manually clears it or drops `control`.

---

### 5. `EndpointControl.dispatch_mcp_call` turns lone-surrogate strings in `proposal` into `-32603 Internal error` (`minor`)

- **Citations:**
  - `[CITED] standpoint/mcp.py:EndpointControl.dispatch_mcp_call@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 770, 788–789)
  - `[CITED] standpoint/mcp.py:_McpSession.response@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 373–380)
  - `[CITED] standpoint/protocol.py:_violation@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 138–142)
- **Trigger:**
  1. Client sends `tools/call` for `endpoint_propose` or `endpoint_rejoin` containing an unpaired UTF-16 surrogate inside `arguments.proposal` (for example, raw JSON `{"proposal":{"frame":"\uD800"}}`).
  2. `decode_message` parses `\uD800` into a Python `str` containing `'\ud800'`.
  3. Line 770 overrides the schema for `proposal` to `{"type": "object"}`, so `validate()` does not traverse nested strings or check UTF-8 encodability.
  4. Line 789 calls `json_bytes(proposal).decode()`, which raises `UnicodeEncodeError: 'utf-8' codec can't encode character '\ud800' ... surrogates not allowed`.
- **Expected behaviour:** Malformed client input containing non-UTF-8 surrogates should be refused with JSON-RPC `-32602` (`InvalidRequest`, `"invalid_utf8"`), matching `standpoint/protocol.py:_violation`.
- **Actual behaviour:** `UnicodeEncodeError` is not caught by `except self.error` at line 803; it propagates to `_McpSession.response:379` (`except Exception:`) and returns JSON-RPC `-32603 Internal error`.
