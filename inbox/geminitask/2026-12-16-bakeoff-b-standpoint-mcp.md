---
kind: report
target: wiki
title: Bake-off B — standpoint/mcp.py (GeminiTask)
role: reviewer
---

# Bake-off B — `standpoint/mcp.py` (GeminiTask)

- **Pinned commit:** `oguirado/Standpoint@80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module:** `standpoint/mcp.py`
- **Start time (UTC):** 2026-12-16T10:49:58Z
- **End time (UTC):** 2026-12-16T10:57:02Z

## TL;DR

Three concrete defects / contract-drift issues were identified in `standpoint/mcp.py` at commit `80865eed7552de393e5fb2d4ee1224b9a18970d6`:

1. **Major — Unwired in-flight cancellation/disconnect contract (`request.mcp_call` / `_Call.bind_control`):** `standpoint/mcp.py` attaches `request.mcp_call = call`, follows `ACCEPTED` futures via `call.follow(response[1])`, and expects the admitted owner to bind a cancel/disconnect handle via `_Call.bind_control(control)`. No dispatcher or coordinator in the repository ever reads `request.mcp_call` or calls `bind_control`, leaving in-flight `notifications/cancelled` and failed-`ACCEPTED`-write disconnects as no-ops on the running actor.
2. **Major — `control-v2` schema contract violation in `_interrupted_reply` on deadline expiry:** When `reason == "deadline"`, `_interrupted_reply` returns `ok: false` (`code: "REFUSED"`) while overwriting `control_reply`'s empty `result` with a non-empty `result` dict (`{"reason": "deadline", ...}`), violating `contracts/control-v2.schema.json` (`Reply` requires `result` to match `$defs/Empty` whenever `ok` is `false`) and persisting that invalid reply in `dispatcher.requests` for `PROPOSE`.
3. **Minor — Premature `ActionContext` spend before keysym validation:** `_dispatch_bound_call` sets `resolved.spent = True` in `call.admit(resolved)` before `dispatcher._dispatch` validates session-specific key restrictions (`Ctrl+c`/`Ctrl+d` on non-serial sessions, browser-blocked visual keys), permanently burning a live observation token on a `-32602` parameter-validation error.

## Findings

### 1. Unwired in-flight cancellation and disconnect control (`request.mcp_call` / `_Call.bind_control`)

- **Trace:**
  - `[CITED] standpoint/mcp.py:_Call.bind_control@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 138–148)
  - `[CITED] standpoint/mcp.py:_Call.interrupt@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 150–159)
  - `[CITED] standpoint/mcp.py:_Call.follow@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 161–166)
  - `[CITED] standpoint/mcp.py:_serve@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 343–345)
  - `[CITED] standpoint/mcp.py:_dispatch_bound_call@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 518–529)
  - `[CITED] standpoint/coordinator.py:TransportCoordinator._dispatch_request@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3257–3395)
  - `[CITED] standpoint/coordinator.py:TransportCoordinator._run@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2955–3026)
- **Trigger sequence:**
  1. Client initializes MCP over stdio (`standpoint mcp`) and sends `tools/call` for `standpoint_propose` with `dry_run: false` and a fresh `request_id`.
  2. `_dispatch_bound_call` passes `call.admit(...)` (line 512), sets `request.mcp_call = call` (line 520), and invokes `dispatcher._dispatch(request, identity)` (line 523), which submits `self._run` to `actor.pool`.
  3. While the proposal is executing in `actor.pool` — either before `_dispatch` returns, or after `_dispatch` returns `ACCEPTED` and `_dispatch_bound_call` registers `call.follow(response[1])` (line 529) — the client sends `{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":<id>}}`, or `_write_reply` fails on `ACCEPTED` and `_serve`'s `finally` invokes `ingress.disconnect()` (line 345).
  4. `_Ingress._interrupt` (line 240) or `_Ingress.disconnect` (line 291) calls `call.interrupt("cancelled" | "disconnected", when)`, which records `self._reason` and checks `if self._control is not None: return self._wake(self._control, reason)`.
- **Expected vs. actual behaviour:**
  - **Expected:** As documented in `_Call.bind_control`, `_Call.follow`, `_tool_reply` (lines 534–535), and `_serve` (lines 343–345), the admitted owner binds a request-scoped cancel/disconnect handle so in-flight cancellation or a failed `ACCEPTED` write immediately signals `control.cancel()` or `control.disconnect()` before input is dispatched.
  - **Actual:** Neither `TransportCoordinator` (`standpoint/coordinator.py`), `Dispatcher` / `ResidentControl` (`standpoint/control.py`), nor `EndpointControl` (`standpoint/mcp.py`) ever reads `request.mcp_call` or calls `call.bind_control(...)`. `call._control` remains `None` for the entire lifetime of every production call. Once a `standpoint_propose` passes `call.admit()`, `notifications/cancelled` is a silent no-op on the running actor (input still dispatches to the target), and a failed `ACCEPTED` write does not wake the owner via `ingress.disconnect()`.
- **Severity:** `major`

### 2. `_interrupted_reply` violates `control-v2` `Reply` schema on deadline expiry (`ok: false` with non-empty `result`)

- **Trace:**
  - `[CITED] standpoint/mcp.py:_interrupted_reply@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 417–423)
  - `[CITED] standpoint/mcp.py:_journal_interruption@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 434–448)
  - `[CITED] standpoint/mcp.py:_dispatch_bound_call@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 513–522)
  - `[CITED] standpoint/control.py:_reply@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 168–178)
  - `[CITED] contracts/control-v2.schema.json:Reply@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 79, 507–570)
- **Trigger sequence:**
  1. Client sends a timed tool call (`standpoint_propose` or `standpoint_wait_verify`, both in `_TIMED_TOOLS`) with `0 < timeout_ms <= 30_000`.
  2. The call passes the initial `call.refusal(admitted)` check in `_tool_reply` (line 538), then its `deadline_ns` elapses before `call.admit(...)` in `_dispatch_bound_call` (line 505 or line 512, e.g., during the native `_facade_live(resolved, True)` check in `resolve()` at line 488).
  3. `call.admit(...)` returns `"deadline"`, invoking `_interrupted_reply(request, sha, "deadline")`.
  4. `_interrupted_reply` computes `code = "REFUSED"`, passes `Outcome(False, "REFUSED")` to `control_reply` (which sets `result = {}`), and then overwrites `"result"` via `return reply | {"result": result}` with `{"reason": "deadline", "status": "REFUSED", "dispatch_count": 0}` (for `PROPOSE`) or `{"reason": "deadline"}` (for `WAIT_VERIFY`).
  5. For `PROPOSE`, `_journal_interruption` persists this reply in `dispatcher.requests.complete(key, sha, reply)` (line 447), so all subsequent replays of `request_id` also return it.
- **Expected vs. actual behaviour:**
  - **Expected:** Every `standpoint.control.reply/v1` object conforms to `contracts/control-v2.schema.json` `$defs/Reply`, which enforces `"if": {"properties": {"ok": {"const": false}}}, "then": {"properties": {"result": {"$ref": "#/$defs/Empty"}}}` (`Empty` has `"additionalProperties": false, "properties": {}`). `control_reply` enforces this invariant (`result=outcome.result if outcome.ok else {}`).
  - **Actual:** `_interrupted_reply` bypasses `control_reply` and emits (and for `PROPOSE`, durably journals) a `standpoint.control.reply/v1` payload with `ok: false`, `code: "REFUSED"`, and a non-empty `result` object, failing validation against `contracts/control-v2.schema.json`.
- **Severity:** `major`

### 3. `_dispatch_bound_call` permanently spends the live `ActionContext` before keysym validation in `_dispatch`

- **Trace:**
  - `[CITED] standpoint/mcp.py:_dispatch_bound_call@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 476–495, 506–523)
  - `[CITED] standpoint/mcp.py:_Call.admit@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 126–132)
  - `[CITED] standpoint/control.py:Dispatcher._check_action@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 405–417)
  - `[CITED] standpoint/coordinator.py:TransportCoordinator._dispatch_request@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3279–3285)
- **Trigger sequence:**
  1. Agent obtains a live opaque `context` token `T` from `standpoint_observe` on an owned Browser session or a non-serial-VM Program session.
  2. Agent calls `standpoint_propose` with `context: T`, `dry_run: false`, and an unsupported key action (e.g., `action: {"kind": "key", "keysym": "Ctrl+c"}` on a non-serial session, or a browser-blocked visual key where `OwnedBrowser.blocks_visual_key(action)` is `True`).
  3. `resolve()` runs `dispatcher._check_action(resolved, action)`, which only validates `click` targets and `guest_click` bounds, so it returns `resolved.binding`.
  4. Line 512 calls `call.admit(resolved)`, setting `resolved.spent = True` (`standpoint/mcp.py:131`).
  5. Line 523 calls `dispatcher._dispatch(request, identity)`. `TransportCoordinator._dispatch_request` (lines 3279–3285) raises `InvalidRequest(-32602, "/action/keysym", "unavailable", "key offered by this observation")` before claiming `request_id` or dispatching any input.
  6. `_McpSession.response` catches `InvalidRequest` and returns JSON-RPC `-32602`, leaving `resolved.spent == True`.
- **Expected vs. actual behaviour:**
  - **Expected:** Pure `-32602` argument validation refusals (consistent with unknown `click` targets and out-of-bounds `guest_click` coordinates checked in `_check_action` prior to `call.admit`) do not consume the live observation context token when no request is claimed or dispatched.
  - **Actual:** `resolved.spent` remains permanently `True`. Any subsequent `standpoint_propose` using `T` fails `check_context` (`standpoint/mcp.py:472`) with `invalid_context` (`observe_again`), forcing an unnecessary re-observation.
- **Severity:** `minor`
