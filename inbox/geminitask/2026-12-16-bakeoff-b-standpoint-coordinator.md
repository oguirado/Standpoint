---
kind: report
target: wiki
title: Bake-off B — standpoint/coordinator.py (GeminiTask)
role: reviewer
---

# Bake-off B — `standpoint/coordinator.py` (GeminiTask)

- **Pinned commit:** `oguirado/Standpoint@80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module:** `standpoint/coordinator.py`
- **Start time (UTC):** 2026-12-16T10:49:57Z
- **End time (UTC):** 2026-12-16T10:58:47Z

## TL;DR

Independent review of `standpoint/coordinator.py` at `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`) identified **5 real defects** (0 blocker, 2 major, 3 minor):

1. **Major:** `SessionActor._rejoin` unconditionally increments `control_epoch` by `+1` on a settled rejoin, desynchronizing `self.lease` from graphical prepared VMs (whose native `control_epoch` does not increment on `guest_click`) and permanently bricking the session into `HOLD`/`NO_LEASE`.
2. **Major:** `SessionActor._rejoin` never clears `self.input_fenced` or restores `self.state = "AGENT"` when native rejoin proves a proposal was `REFUSED` (`delivery.status == "not_sent"`), leaving the session permanently fenced in `INPUT_UNCERTAIN`.
3. **Minor:** `SessionActor.close` and `SessionActor.shutdown` leak `self.capture_pool` (and its worker thread / pending futures) whenever teardown fails with `CLEANUP_UNPROVED`.
4. **Minor:** `SerialVmActor._observe(self, request)` drops the `retained=None` parameter from `SessionActor._observe(self, request, retained=None)`, causing a `TypeError` (silently swallowed by `SessionActor.observe`) if called through the base contract with a retained frame.
5. **Minor:** `_FacadeRegistry.from_mcp` omits the `resolve_context is None` guard present in `OperationRegistry.from_mcp`, raising an unhandled `TypeError` instead of `InvalidRequest(-32602)` when called with its default `resolve_context=None`.

## Findings

### 1. Graphical VM rejoin fabricates `control_epoch + 1` and permanently breaks the session lease

- **Severity:** `major`
- **Trace:** `[CITED] standpoint/coordinator.py:SessionActor._rejoin@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2461–2495), called from `[CITED] standpoint/coordinator.py:SessionActor.verify@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2501–2508) and `[CITED] standpoint/coordinator.py:TransportCoordinator._recover_proposal@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 3066); interacting with `[CITED] standpoint/cli.py:_PreparedVmAllocation.execute_decision@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 2597) and `[CITED] standpoint/cli.py:_PreparedVmActor._settlement@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2722–2732).
- **Trigger sequence:**
  1. Open a graphical prepared VM session (`_PreparedVmActor`, which inherits `SessionActor._rejoin` via `SerialVmActor._rejoin` when `self._serial() is None`).
  2. Submit a `standpoint.propose` with `guest_click`. `_PreparedVmAllocation.execute_decision` persists the native proposal (`observed.persist_native(body, sha)` at `standpoint/cli.py:2585`), then `self._submit(body, False)` fails transiently (e.g., IPC disconnect/timeout) after the resident accepted it.
  3. `SessionActor.propose` records `INPUT_UNCERTAIN` with `delivery.status == "unknown"` and sets `self.input_fenced = True`.
  4. Call `standpoint.wait_verify` (or `wait_original`) to recover the proposal. `SessionActor._rejoin` invokes `recover(body)` (`_PreparedVmAllocation.rejoin_proposal`) and passes the reply to `_PreparedVmActor._settlement`, which verifies `guest-region-readback` at `original["control_epoch"]` and returns `status == "settled"`.
  5. `SessionActor._rejoin` lines 2488–2492 execute:
     ```python
     if code == "SETTLED" and self.lease.control_epoch == proposal.metadata["control_epoch"]:
         self.input_fenced = False
         self.state = "AGENT"
         self._advance_control_lease(proposal.metadata["control_epoch"] + 1)
         result["next_context"] = _context(self.lease)
     ```
- **Expected vs. actual behaviour:**
  - **Expected:** On a graphical prepared VM, `guest_click` does not increment the native endpoint's `control_epoch` (`_PreparedVmAllocation.execute_decision` returns `Settlement(original["control_epoch"], ...)` and `_PreparedVmActor._settlement` verifies `self._current_authority(original["control_epoch"])`). Rejoin should preserve the actual native `control_epoch` (matching `original["control_epoch"]`) and publish a valid `next_context` so the session returns to `AGENT`.
  - **Actual:** `_rejoin` unconditionally advances `self.lease.control_epoch` to `original["control_epoch"] + 1` and writes that mismatched epoch into `result["next_context"]`. Immediately afterward, `SessionActor.verify` (line 2506) calls `self._live()`, which compares `status["control_epoch"] == self.lease.control_epoch` (`N != N + 1` at line 1150), transitions `self.state = "HOLD"` (line 1157), and strips `next_context` via `_past_result` (line 2507). All subsequent `OBSERVE` and `PROPOSE` calls on the session fail permanently with `NO_LEASE`, and `SESSION_RESUME` cannot recover because no human takeover occurred.

### 2. Rejoining a verified `REFUSED` (`not_sent`) proposal leaves the session permanently fenced in `INPUT_UNCERTAIN`

- **Severity:** `major`
- **Trace:** `[CITED] standpoint/coordinator.py:SessionActor._rejoin@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2461–2495), interacting with `[CITED] standpoint/coordinator.py:SessionActor.propose@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2174–2175, 2376–2379) and `[CITED] standpoint/coordinator.py:SessionActor.dispatch@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2518–2519).
- **Trigger sequence:**
  1. Submit a `standpoint.propose` on any session whose allocation supports `rejoin_proposal` (Program, Browser raster, or graphical prepared VM).
  2. The proposal is persisted in `observation_claims`, then the initial IPC call fails before returning a terminal reply. `SessionActor.propose` fences the actor (`self.input_fenced = True`, `self.state = "INPUT_UNCERTAIN"`, lines 2377–2379) and records `delivery.status == "unknown"`.
  3. Call `standpoint.wait_verify` (or `wait_original`). `SessionActor._rejoin` retrieves a verified native terminal with `status == "refused"` and `dispatch_count == 0`, so `delivery["status"] == "not_sent"` and `result["status"] == "refused"`.
  4. `_rejoin` computes `code = "REFUSED"` (line 2482). Line 2484 (`self._delivered_unproved`) is `False` because `delivery["status"] != "delivered"`. Line 2488 (`code == "SETTLED"`) is also `False`. `_rejoin` writes `proposal.outcome` with `code="REFUSED"` (lines 2493–2495) and returns without modifying `self.input_fenced` or `self.state`.
- **Expected vs. actual behaviour:**
  - **Expected:** Once native rejoin proves `delivery["status"] == "not_sent"` (`code == "REFUSED"`) and current custody is still held by the agent at `proposal.metadata["control_epoch"]`, the uncertainty that caused fencing is resolved—just like a direct `REFUSED` in `propose` (lines 2301–2309, 2365–2369), which does not fence the session. `self.input_fenced` should be cleared and `self.state` restored to `"AGENT"`.
  - **Actual:** `self.input_fenced` remains `True` and `self.state` remains `"INPUT_UNCERTAIN"` indefinitely. Every subsequent `PROPOSE` is rejected with `INPUT_UNCERTAIN` (lines 2174, 2518), `OBSERVE` disables input (`capabilities.input = False`, lines 1927–1930), and `SESSION_RESUME` refuses with `NO_LEASE` because no human takeover/return occurred (lines 1163–1168).

### 3. `self.capture_pool` thread pool leaks on `CLEANUP_UNPROVED` teardown failures

- **Severity:** `minor`
- **Trace:** `[CITED] standpoint/coordinator.py:SessionActor.close@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1821–1841) and `[CITED] standpoint/coordinator.py:SessionActor.shutdown@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2575–2582), allocating via `[CITED] standpoint/coordinator.py:SessionActor._capture_worker@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1792–1795).
- **Trigger sequence:**
  1. Open a session that initializes `self.capture_pool` (either a `gedit` Program session entering `_program_open_readiness` at line 1750, or any session using `_with_view`/`_capture_view` at line 1807).
  2. Close the session (via `standpoint.session.close`, failed `open()` cleanup at line 1702, or `TransportCoordinator.shutdown()` -> `SessionActor.shutdown()` at line 2576) when `self.allocation.close()` returns `False` or raises an exception.
  3. `SessionActor.close()` sets `self.state = "CLEANUP_UNPROVED"` and returns early at line 1835, bypassing `self.capture_pool.shutdown(wait=False)` at lines 1839–1841.
  4. Even on transport teardown, `SessionActor.shutdown()` calls `self.allocation.dispose()` (line 2581) without shutting down `self.capture_pool`.
- **Expected vs. actual behaviour:**
  - **Expected:** `self.capture_pool` is shut down with `wait=False` (and `capture_flight`/`startup_capture` references cleared) even when `allocation.close()` fails, or at minimum during `SessionActor.shutdown()`.
  - **Actual:** `self.capture_pool` and its `standpoint-capture` worker thread remain active and registered with `concurrent.futures.thread._threads_queues`; if a capture is still blocked on shutdown, Python's `_python_exit` atexit handler will wait on the unclosed pool thread at process exit.

### 4. `SerialVmActor._observe` narrows the overridden `SessionActor._observe` signature

- **Severity:** `minor`
- **Trace:** `[CITED] standpoint/coordinator.py:SerialVmActor._observe@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 2592) overriding `[CITED] standpoint/coordinator.py:SessionActor._observe@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 1900), called by `[CITED] standpoint/coordinator.py:SessionActor.observe@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1858–1870).
- **Trigger sequence:**
  1. Instantiate `SerialVmActor` (or its subclass `_PreparedVmActor` in `standpoint/cli.py:2662`, which carries the same narrowed signature).
  2. Call `actor._observe(request, retained)` directly via the `SessionActor` contract, or call `actor.observe(request)` when `request.settlement_frame` is non-`None`.
- **Expected vs. actual behaviour:**
  - **Expected:** `SerialVmActor._observe` accepts `(self, request, retained=None)` and forwards `retained` when delegating to `super()._observe(request, retained)` for non-serial VMs (or ignores it explicitly on the serial path).
  - **Actual:** Calling `self._observe(request, retained)` raises `TypeError: SerialVmActor._observe() takes 2 positional arguments but 3 were given`. When reached through `SessionActor.observe` (line 1864), the `TypeError` is silently swallowed by `except (OSError, ValueError, KeyError, TypeError): pass` (lines 1867–1868), discarding the retained frame and falling back to a fresh capture. (Currently latent in production because only `_browser_settlement` sets `settlement_frame`.)

### 5. `_FacadeRegistry.from_mcp` raises unhandled `TypeError` instead of `InvalidRequest(-32602)` when `resolve_context` is omitted

- **Severity:** `minor`
- **Trace:** `[CITED] standpoint/coordinator.py:_FacadeRegistry.from_mcp@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 261, 294) overriding `[CITED] standpoint/protocol.py:OperationRegistry.from_mcp@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 538, 556–558).
- **Trigger sequence:**
  1. Construct `_FacadeRegistry(handlers)` and call `registry.from_mcp("standpoint_propose", {"request_id": "req-1", "dry_run": False, "context": "A" * 43, "action": {"kind": "key", "keysym": "Return"}}, identity)` omitting the optional `resolve_context` keyword argument (default `None`).
- **Expected vs. actual behaviour:**
  - **Expected:** Matching the base contract in `OperationRegistry.from_mcp` (`standpoint/protocol.py:556–557`), calling `from_mcp` with minimal `{context, action}` parameters and `resolve_context=None` should raise `InvalidRequest(-32602, "/context", "invalid_context", "live observation context", "observe_again")`.
  - **Actual:** Line 294 invokes `resolve_context(params["context"], action, identity)` without checking `if resolve_context is None:`, raising an unhandled `TypeError: 'NoneType' object is not callable`. (`Dispatcher.dispatch_mcp` always supplies `resolve_context`, so this affects direct/test callers of `_FacadeRegistry.from_mcp`.)
