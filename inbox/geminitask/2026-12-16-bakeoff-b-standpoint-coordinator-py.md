---
kind: report
target: wiki
title: Bake-off B — standpoint/coordinator.py (GeminiTask)
role: reviewer
---

# Independent Defect & Contract-Drift Review — `standpoint/coordinator.py`

- **Pinned commit:** `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Start (UTC):** `2026-12-16T11:05:08Z`
- **End (UTC):** `2026-12-16T11:14:21Z`

## TL;DR

Review of `standpoint/coordinator.py` (3,429 lines) and its direct callers/contracts at `80865eed7552de393e5fb2d4ee1224b9a18970d6` identified **5 real findings** (**0 blocker**, **3 major**, **2 minor**):

1. **Major (Contract Drift):** `_reply`, `_with_error_detail`, and `_browser_open_failure` emit non-empty `result` objects on `ok: false` replies and `error_detail` payloads that violate `contracts/control-v2.schema.json#/$defs/Reply` (`Empty` result rule, `error_detail.oneOf`, `maxProperties: 2`, and `additionalProperties: false`).
2. **Major (Resource Leak on Failure Path):** `SessionActor.close()` returns early on `CLEANUP_UNPROVED` before shutting down `self.capture_pool`, and neither `SessionActor.shutdown()` nor `TransportCoordinator._shutdown()` shuts down `capture_pool`, leaking the non-daemon `standpoint-capture` worker thread on cleanup failure.
3. **Major (Unbounded Wait):** `TransportCoordinator._shutdown()` calls `futures[actor].result()` and `actor.pool.shutdown(wait=True)` with no timeout, so a single blocked in-flight actor job hangs shutdown sequentially across all remaining actors.
4. **Minor (Override Signature Drift / Swallowed `TypeError`):** `SerialVmActor._observe(self, request)` drops the `retained=None` parameter from `SessionActor._observe(self, request, retained=None)`, causing `SessionActor.observe()`'s retained-frame call path to raise `TypeError` (which is then silently swallowed by `except (..., TypeError): pass`).
5. **Minor (Override Contract Drift):** `_FacadeRegistry.from_mcp` omits the `resolve_context is None` guard from `OperationRegistry.from_mcp`, crashing with `TypeError` instead of raising `InvalidRequest(-32602)` when invoked with default `resolve_context=None` on minimal proposals.

---

## Findings

### 1. `Reply` contract drift: non-empty `result` when `ok: false` and schema-invalid `error_detail` shapes

- **Severity:** `major`
- **Citations:**
  - `[CITED] standpoint/coordinator.py:_reply@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 140–155)
  - `[CITED] standpoint/coordinator.py:_with_error_detail@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 124–137)
  - `[CITED] standpoint/coordinator.py:_browser_open_failure@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 822–855)
  - `[CITED] contracts/control-v2.schema.json:$defs/Reply@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 505–570)
- **Trigger:**
  1. Any `PROPOSE` or `WAIT_VERIFY` returning `Outcome(False, "UNPROVED", ...)` (e.g., `SessionActor._unproved` at line 2133 or `_browser_raster_failure` at line 2109), or any `_FacadeRequest` returning `Outcome(False, "HOLD", ...)` via `_hold(...)`.
  2. Any `BrowserActionRefused` (`stage: "browser_input"`), `_observe_failure` (`stage: "browser_observe"`), `_hold(...)` (attaching `retry_after_ms`), or `_browser_open_failure` / `SessionActor.open` failure carrying `child_stderr_tail`, `launch_reason`, or `cause`.
- **Expected behaviour:** Replies emitted by `TransportCoordinator` conform to `contracts/control-v2.schema.json#/$defs/Reply`, which requires:
  - `if {"ok": false} then {"result": {"$ref": "#/$defs/Empty"}}` (`additionalProperties: false`, lines 568–569);
  - `error_detail` with `additionalProperties: false`, matching one of the three `oneOf` branches (including `maxProperties: 2` for `stage` in `["browser_input", "browser_observe"]`) and only declared property names (lines 536–560).
- **Actual behaviour:**
  - `_reply` populates `reply["result"]` with up to 14 keys (`proposal_id`, `observation_id`, `status`, `delivery`, `effect`, `goal`, `evidence_levels`, `decision_sha256`, `planner_calls`, `original_request_id`, `next_action`, `next_context`, `windows`, `observation`) even when `outcome.ok` is `False`, and injects `reply["result"]["next_action"]` for facade requests, `original_request_id` lookups, and `UNPROVED` outcomes.
  - `_with_error_detail` unconditionally sets `detail.setdefault("next_action", ...)`, giving `stage: "browser_input"` / `"browser_observe"` 3 properties (`stage`, `reason`, `next_action`) in violation of `maxProperties: 2`, and emits arbitrary stages (`dispatch`, `verification`, `replay`, `observe`, `standpoint.*`, etc.) that match none of the three `oneOf` branches.
  - `_hold` places `retry_after_ms` in `error_detail`, and `_browser_open_failure` / `SessionActor.open` place `child_stderr_tail`, `launch_reason`, and `cause` in `error_detail`—all undeclared under `additionalProperties: false`.

---

### 2. `capture_pool` worker thread leak when `SessionActor.close()` fails with `CLEANUP_UNPROVED`

- **Severity:** `major`
- **Citations:**
  - `[CITED] standpoint/coordinator.py:SessionActor._capture_worker@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1792–1795)
  - `[CITED] standpoint/coordinator.py:SessionActor.close@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1821–1842)
  - `[CITED] standpoint/coordinator.py:SessionActor.shutdown@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2575–2582)
  - `[CITED] standpoint/coordinator.py:TransportCoordinator._shutdown@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3412–3429)
- **Trigger:**
  1. Open a session that invokes `_capture_worker()` (any `gedit` program open via `_program_open_readiness` at line 1750, or any open/propose with `ready_include`/`successor_include` via `_capture_view` at line 1807), creating `self.capture_pool = ThreadPoolExecutor(max_workers=1, thread_name_prefix="standpoint-capture")`.
  2. Trigger teardown (`SessionActor.close()`, `SessionActor.shutdown()`, or `TransportCoordinator.shutdown()`) while `self.allocation.close()` returns `False` or raises an exception.
- **Expected behaviour:** On terminal shutdown (`SessionActor.shutdown()` / `TransportCoordinator._shutdown()`), `self.capture_pool` is shut down even if `self.allocation.close()` could not prove removal (`CLEANUP_UNPROVED`), so no worker thread leaks after the actor is disposed.
- **Actual behaviour:** `SessionActor.close()` returns `Outcome(False, "CLEANUP_UNPROVED")` at line 1835 before reaching `self.capture_pool.shutdown(wait=False)` at lines 1839–1841. `SessionActor.shutdown()` calls `self.allocation.dispose()` and returns `outcome.ok` without shutting down `self.capture_pool`, and `TransportCoordinator._shutdown()` only shuts down `actor.pool` (line 3428), leaving `self.capture_pool` and its non-daemon `standpoint-capture` thread alive.

---

### 3. Unbounded wait in `TransportCoordinator._shutdown()`

- **Severity:** `major`
- **Citations:**
  - `[CITED] standpoint/coordinator.py:TransportCoordinator._shutdown@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3412–3429)
  - `[CITED] standpoint/coordinator.py:SessionActor._observe@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 1909)
- **Trigger:**
  1. An actor has an in-flight job on its single-worker `actor.pool` that stalls (e.g., a direct `OBSERVE` calling `self.session.capture()` at line 1909 with `view_deadline is None`, a stalled `open()`, or a blocked `execute_decision` / `allocation.close()`).
  2. `TransportCoordinator.shutdown()` is invoked (e.g., on client EOF).
- **Expected behaviour:** Shutdown bounds the wait per actor (or overall) so a single hung actor cannot indefinitely block shutdown of the coordinator and prevent clean process termination or status reporting for other actors.
- **Actual behaviour:** Line 3424 calls `futures[actor].result()` with no `timeout`, and line 3428 calls `actor.pool.shutdown(wait=True)` with no timeout, inside a sequential `for actor in actors:` loop. One blocked actor hangs `_shutdown()` indefinitely and prevents subsequent actors' futures and pools from being joined.

---

### 4. Override signature drift in `SerialVmActor._observe` and swallowed `TypeError` in `SessionActor.observe`

- **Severity:** `minor`
- **Citations:**
  - `[CITED] standpoint/coordinator.py:SessionActor._observe@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 1900)
  - `[CITED] standpoint/coordinator.py:SessionActor.observe@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1859–1868)
  - `[CITED] standpoint/coordinator.py:SerialVmActor._observe@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2592–2595)
- **Trigger:** Calling `SerialVmActor.observe(request)` when `request` carries a non-`None` `settlement_frame` attribute (or calling `SerialVmActor._observe(request, retained=None)` directly via the `SessionActor._observe` interface).
- **Expected behaviour:** `SerialVmActor._observe` accepts `(self, request, retained=None)` and forwards `retained` to `super()._observe(request, retained)` when `serial is None`, matching `SessionActor._observe(self, request, retained=None)`.
- **Actual behaviour:** `SerialVmActor._observe(self, request)` omits `retained=None`. Calling `self._observe(request, retained)` from `SessionActor.observe()` at line 1864 raises `TypeError`, which is silently swallowed by `except (OSError, ValueError, KeyError, TypeError): pass` at line 1867. (Rated `minor` because in current production wiring `settlement_frame` is only produced by `_browser_settlement` for CDP browsers.)

---

### 5. `_FacadeRegistry.from_mcp` omits `resolve_context is None` guard from `OperationRegistry.from_mcp`

- **Severity:** `minor`
- **Citations:**
  - `[CITED] standpoint/coordinator.py:_FacadeRegistry.from_mcp@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 261, 294)
  - `[CITED] standpoint/protocol.py:OperationRegistry.from_mcp@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 538, 556–558)
- **Trigger:** Calling `_FacadeRegistry.from_mcp("standpoint_propose", params, identity)` with a minimal `{context, action}` payload and default `resolve_context=None`.
- **Expected behaviour:** Raises `InvalidRequest(-32602, "/context", "invalid_context", "live observation context", "observe_again")`, matching `OperationRegistry.from_mcp` (lines 556–557).
- **Actual behaviour:** Line 294 invokes `resolve_context(params["context"], action, identity)` without checking `if resolve_context is None:`, raising an unhandled `TypeError: 'NoneType' object is not callable`.
