---
kind: report
target: wiki
title: "Bake-off B — standpoint/coordinator.py (GeminiTask)"
role: reviewer
---

- **Module:** `standpoint/coordinator.py`
- **Repository:** `oguirado/Standpoint`
- **Commit SHA:** `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Start time (UTC):** `2026-12-16T11:23:05Z`
- **End time (UTC):** `2026-12-16T11:29:26Z`

## TL;DR

Eight concrete defects were verified in `standpoint/coordinator.py` at `80865eed7552de393e5fb2d4ee1224b9a18970d6`: **1 blocker**, **3 major**, and **4 minor**. The highest-severity defect is in `SessionActor.propose` combined with `SerialVmActor._settle_serial`, where any unhandled exception during serial VM execution (including after bytes are written to the guest console) is silently converted into a certified `ok: True`, `code: "REFUSED"`, `delivery: {"status": "not_sent", "dispatch_count": 0}` reply without fencing the session. Two additional major defects sit in `SessionActor._rejoin` (unconditionally advancing `control_epoch` on graphical prepared VM rejoin, and leaving sessions permanently fenced when rejoin proves `REFUSED` / `not_sent`), and a third major defect is an unbounded wait in `TransportCoordinator._shutdown`.

## Findings

### 1. Serial VM exceptions in `propose` turn into certified `REFUSED` (`not_sent`) and bypass input fencing

- **Severity:** `blocker`
- **Concrete trace:**
  - `[CITED] standpoint/coordinator.py:SessionActor.propose@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2344–2369)
  - `[CITED] standpoint/coordinator.py:SerialVmActor._settle_serial@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2647–2664)
  - `[CITED] standpoint/cli.py:_PreparedVmActor._settlement@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2697–2699)
  - `[CITED] standpoint/prepared_vm.py:_SerialConsole.perform@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 723–746)
- **Trigger:**
  1. Open and observe a prepared serial VM session (`_PreparedVmActor`, subclass of `SerialVmActor`, with `self._serial() is not None`).
  2. Call `standpoint.propose` with a valid serial action (e.g., `type` or `Ctrl+D`).
  3. During `execute_decision` (`cli.py:2554–2568`), an unexpected exception (not `ProgramActionRefused`) is raised—e.g., `OSError`/`ValueError` after `os.write(self.master, packet)` at `prepared_vm.py:724`, or from `observed.persist_native` at `cli.py:2562`.
  4. `SessionActor.propose` catches the exception at line 2310 and calls `self._settlement(proposal, Settlement(..., serial_delivery=None))` (line 2347). `SerialVmActor._settle_serial` hits `else: delivery = delivery_evidence(None, attempted=False)` and returns `Outcome(True, "REFUSED", result, evidence)`.
- **Expected vs. actual behaviour:**
  - **Expected:** An unhandled exception during serial execution must fail closed with `delivery.status == "unknown"`, fence the session (`self.input_fenced = True`, `self.state = "INPUT_UNCERTAIN"`), and return `INPUT_UNCERTAIN`.
  - **Actual:** `SerialVmActor._settle_serial` treats `serial_delivery=None` as `attempted=False`, causing `propose` to return `ok: True`, `code: "REFUSED"`, `delivery: {"status": "not_sent", "dispatch_count": 0}` and leaving `self.input_fenced = False` and `self.state = "AGENT"` even when input was already written to the guest serial console.

### 2. `SessionActor._rejoin` unconditionally increments `control_epoch` for graphical prepared VMs, breaking the lease

- **Severity:** `major`
- **Concrete trace:**
  - `[CITED] standpoint/coordinator.py:SessionActor._rejoin@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2475–2495)
  - `[CITED] standpoint/coordinator.py:SessionActor.verify@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2501–2507)
  - `[CITED] standpoint/cli.py:_PreparedVmAllocation.execute_decision@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 2597)
  - `[CITED] standpoint/cli.py:_PreparedVmActor._settlement@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2722–2735)
- **Trigger:**
  1. On a graphical prepared VM session (`_PreparedVmActor` with `_serial() is None`), submit a `guest_click` whose initial transport call fails with `INPUT_UNCERTAIN`.
  2. Call `standpoint.wait_verify`. `_PreparedVmAllocation.rejoin_proposal` retrieves the settled native reply verified at `original["control_epoch"]` (graphical VM endpoints do not increment `control_epoch` on `guest_click`).
- **Expected vs. actual behaviour:**
  - **Expected:** Rejoin keeps `self.lease.control_epoch` aligned with the VM endpoint's actual `control_epoch`, unfences the session, and returns a live `next_context`.
  - **Actual:** Lines 2488–2492 unconditionally advance `self.lease.control_epoch` to `epoch + 1`. `SessionActor.verify` (line 2506) then sees `status["control_epoch"] != self.lease.control_epoch`, strips `next_context`, sets `self.state = "HOLD"`, and breaks all subsequent operations with `NO_LEASE`.

### 3. `SessionActor._rejoin` leaves the session permanently fenced when rejoin proves `REFUSED` (`not_sent`)

- **Severity:** `major`
- **Concrete trace:**
  - `[CITED] standpoint/coordinator.py:SessionActor._rejoin@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2481–2495)
  - `[CITED] standpoint/coordinator.py:SessionActor.propose@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2301–2309, 2374–2379)
  - `[CITED] docs/RUNBOOK.md@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 32)
- **Trigger:**
  1. `standpoint.propose` encounters an unknown delivery error, setting `self.input_fenced = True` and `self.state = "INPUT_UNCERTAIN"`.
  2. `standpoint.wait_verify` recovers the native journal terminal proving `status == "refused"` and `dispatch_count == 0` (`delivery["status"] == "not_sent"`, `code == "REFUSED"`).
- **Expected vs. actual behaviour:**
  - **Expected:** Once rejoin proves `dispatch_count == 0`, the session unfences (`self.input_fenced = False`, `self.state = "AGENT"`).
  - **Actual:** `_rejoin` only clears `self.input_fenced` inside `if code == "SETTLED"` (line 2488), leaving the session permanently wedged in `INPUT_UNCERTAIN`.

### 4. `TransportCoordinator._shutdown` waits unboundedly on in-flight actor pools

- **Severity:** `major`
- **Concrete trace:**
  - `[CITED] standpoint/coordinator.py:TransportCoordinator._shutdown@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3412–3429)
  - `[CITED] standpoint/coordinator.py:SessionActor._observe@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 1909)
- **Trigger:**
  1. An actor's single-worker `actor.pool` is blocked in a native IPC call with no Python-side timeout (e.g., `self.session.capture()` when `deadline is None` at line 1909).
  2. Stdio EOF or `SIGTERM` invokes `coordinator.shutdown()`.
- **Expected vs. actual behaviour:**
  - **Expected:** Shutdown bounds waits on hung actor threads and returns within a finite deadline.
  - **Actual:** `futures[actor].result()` (line 3424) and `actor.pool.shutdown(wait=True)` (line 3428) block indefinitely, hanging process teardown and starving shutdown collection for all remaining actors.

### 5. `SessionActor.close` and `SessionActor.shutdown` leak `self.capture_pool` on `CLEANUP_UNPROVED`

- **Severity:** `minor`
- **Concrete trace:**
  - `[CITED] standpoint/coordinator.py:SessionActor.close@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1833–1841)
  - `[CITED] standpoint/coordinator.py:SessionActor.shutdown@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2575–2582)
- **Trigger:** A session that initialized `self.capture_pool` fails `allocation.close()` (`CLEANUP_UNPROVED`), returning early at line 1835; subsequent `SessionActor.shutdown()` never shuts down `self.capture_pool`.
- **Expected vs. actual behaviour:**
  - **Expected:** `self.capture_pool` is shut down on terminal teardown even on `CLEANUP_UNPROVED`.
  - **Actual:** `self.capture_pool` and its worker thread are never shut down.

### 6. Replaying a `Ctrl+C` / `Ctrl+D` proposal on a closed `SerialVmActor` fails with `-32602` instead of replaying

- **Severity:** `minor`
- **Concrete trace:**
  - `[CITED] standpoint/coordinator.py:TransportCoordinator._dispatch_request@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3279–3286)
  - `[CITED] standpoint/coordinator.py:SessionActor.close@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 1838)
- **Trigger:** Replay a settled `Ctrl+D` / `Ctrl+C` proposal after `SessionActor.close()` cleared `self.allocation = None`.
- **Expected vs. actual behaviour:**
  - **Expected:** `self.requests.lookup(request_id, sha)` runs first and returns the historical replay.
  - **Actual:** Line 3280 checks `actor._serial() is not None` before `requests.lookup`, raising `InvalidRequest(-32602, "/action/keysym", "unavailable", ...)`.

### 7. `SerialVmActor._observe` drops the `retained=None` parameter from `SessionActor._observe`

- **Severity:** `minor`
- **Concrete trace:**
  - `[CITED] standpoint/coordinator.py:SessionActor._observe@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 1900)
  - `[CITED] standpoint/coordinator.py:SessionActor.observe@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1858–1868)
  - `[CITED] standpoint/coordinator.py:SerialVmActor._observe@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2592–2595)
- **Trigger:** Call `SessionActor.observe(request)` on a `SerialVmActor` with a live `settlement_frame`.
- **Expected vs. actual behaviour:**
  - **Expected:** `SerialVmActor._observe` accepts `(self, request, retained=None)` and forwards `retained` when `serial is None`.
  - **Actual:** `self._observe(request, retained)` raises `TypeError`, swallowed at line 1867, silently discarding the retained frame and falling back to a fresh capture.

### 8. `_FacadeRegistry.from_mcp` dereferences `resolve_context=None` without raising `InvalidRequest(-32602)`

- **Severity:** `minor`
- **Concrete trace:**
  - `[CITED] standpoint/coordinator.py:_FacadeRegistry.from_mcp@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 261, 294)
  - `[CITED] standpoint/protocol.py:OperationRegistry.from_mcp@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 538, 556–558)
- **Trigger:** Call `_FacadeRegistry.from_mcp("standpoint_propose", params, identity)` with minimal proposal arguments and default `resolve_context=None`.
- **Expected vs. actual behaviour:**
  - **Expected:** Raise `InvalidRequest(-32602, "/context", "invalid_context", ...)` as `OperationRegistry.from_mcp` does.
  - **Actual:** Line 294 calls `resolve_context(...)` unconditionally, raising an unhandled `TypeError`.
