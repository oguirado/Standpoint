---
kind: report
target: wiki
title: Bake-off B — standpoint/coordinator.py (GeminiTask)
role: reviewer
---

# Bake-off B — `standpoint/coordinator.py` (GeminiTask)

- **Repository:** `oguirado/Standpoint`
- **Pinned commit:** `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module under review:** `standpoint/coordinator.py`
- **Start (UTC):** `2026-12-16T10:49:10Z`
- **End (UTC):** `2026-12-16T10:58:46Z`

## TL;DR

Independent defect and contract-drift review of `standpoint/coordinator.py` at `80865eed7552de393e5fb2d4ee1224b9a18970d6` found **8 defects** (**0 blocker, 2 major, 6 minor**):

- **Major (2):** Both are in `SessionActor._rejoin`: (1) recovering a proved `REFUSED` (`delivery.status == "not_sent"`) terminal never clears `self.input_fenced` or restores `self.state = "AGENT"`, leaving the session permanently fenced; (2) recovering a `SETTLED` terminal clears `self.input_fenced`, sets `self.state = "AGENT"`, and advances `self.lease.control_epoch` without checking `self._current_authority(epoch + 1)` (reachable via `program_document_effect` fallback).
- **Minor (6):** `SerialVmActor` signature drift (`_observe` omits `retained=None`) and unhooked `_settle_serial`; `SessionActor.capture_pool` thread-pool leak on `CLEANUP_UNPROVED` failure/shutdown paths; unbounded waits in `TransportCoordinator._shutdown`; missing `resolve_context is None` guard in `_FacadeRegistry.from_mcp`; TOCTOU between speculative `actor.request_close()` and deferred `prior_close_lease` validation in `TransportCoordinator._run`; and overbroad `except ValueError` misclassification as `INVALID_CURSOR` in `TransportCoordinator._launch_list`.

---

## Findings

### 1. `SessionActor._rejoin` leaves session permanently input-fenced after proving `REFUSED` (`not_sent`)
- **Severity:** `major`
- **Citations:**
  - `[CITED] standpoint/coordinator.py:SessionActor._rejoin@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2461–2495)
  - `[CITED] standpoint/coordinator.py:SessionActor.propose@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2301–2309, 2374–2380)
  - `[CITED] standpoint/coordinator.py:SessionActor.dispatch@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2518–2519)
  - `[CITED] standpoint/coordinator.py:SessionActor.resume@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1160–1179)
  - `[CITED] standpoint/control.py:ResidentControl._settled_outcome@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2575–2579)
  - `[CITED] docs/RUNBOOK.md@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 32)
- **Trigger sequence:**
  1. A `PROPOSE` call hits a transient native IPC/read error, leaving `delivery["status"] == "unknown"`. `SessionActor.propose` sets `self.input_fenced = True` and `self.state = "INPUT_UNCERTAIN"` (lines 2377–2379).
  2. The caller polls `WAIT_VERIFY` (by `proposal_id` or `original_request_id`), invoking `SessionActor._rejoin(proposal)` (lines 2503 / 3066).
  3. `recover(body)` returns a verified native terminal with `status == "refused"` and `dispatch_count == 0`, so `_settlement` produces `result["status"] == "refused"` and `result["delivery"]["status"] == "not_sent"`.
  4. In `_rejoin`, `code` is `"REFUSED"` (line 2482). Neither `self._delivered_unproved(proposal, result)` (line 2484, requires `delivery["status"] == "delivered"`) nor `code == "SETTLED"` (line 2488) is entered.
- **Expected behaviour:** Once `_rejoin` proves `delivery["status"] == "not_sent"` (`REFUSED`) and live custody is still held at `proposal.metadata["control_epoch"]`, the input fence is cleared (`self.input_fenced = False`) and `self.state` returns to `"AGENT"`—matching synchronous `REFUSED` (lines 2301–2309), rejoined `SETTLED`/`UNPROVED` (lines 2485, 2489), `ResidentControl._settled_outcome` (`control.py:2577-2578`), and `docs/RUNBOOK.md:32` ("keep the session fenced while delivery remains uncertain").
- **Actual behaviour:** `proposal.outcome` is updated to `REFUSED`, but `self.input_fenced` stays `True` and `self.state` stays `"INPUT_UNCERTAIN"`. Every subsequent `PROPOSE` is permanently rejected with `INPUT_UNCERTAIN` (`dispatch`, lines 2518–2519), and task-free launches have no viewer to produce a `human_return` event for `SESSION_RESUME`.

### 2. `SessionActor._rejoin` unfences and advances `self.lease` on `SETTLED` without verifying current authority
- **Severity:** `major`
- **Citations:**
  - `[CITED] standpoint/coordinator.py:SessionActor._rejoin@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2475–2492)
  - `[CITED] standpoint/coordinator.py:SessionActor._settlement@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1628–1639)
  - `[CITED] standpoint/coordinator.py:SessionActor.propose@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2291–2293)
  - `[CITED] standpoint/coordinator.py:SessionActor._advance_unproved@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2122–2131)
  - `[CITED] standpoint/coordinator.py:SessionActor.resume@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1163–1168)
  - `[CITED] standpoint/effects.py:delivery_evidence@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 88–94)
  - `[CITED] standpoint/effects.py:verification_result@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 147–154)
- **Trigger sequence:**
  1. A Program `PROPOSE` whose native terminal includes a valid `program_document_effect` (`save-as-dialog-open`, `save-as-dialog-cancelled`, or `persisted-program-copy`) fails with unknown delivery, fencing the session with `self.lease.control_epoch == epoch`.
  2. Before `WAIT_VERIFY` triggers `_rejoin`, custody is revoked (`self.authority_revoked = True`, human takeover at `take_epoch = epoch + 1`, or `self.closing`/`self.stopping` is set).
  3. `_rejoin` calls `_settlement` (line 2475). At line 1629, `self._current_authority(epoch + 1)` returns `False`, leaving `proof = None`. However, `self._verification(proposal, delivery, proof=None)` (line 1638) falls back to `delivery.document_effect` (`effects.py:147-148`) and returns `result["status"] == "settled"`.
  4. `_rejoin` lines 2488–2492 check only `code == "SETTLED" and self.lease.control_epoch == proposal.metadata["control_epoch"]`, without calling `self._current_authority(epoch + 1)`.
- **Expected behaviour:** Like `SessionActor.propose` (line 2291) and `SessionActor._advance_unproved` (line 2124), `_rejoin` must check `self._current_authority(proposal.metadata["control_epoch"] + 1)` before clearing `self.input_fenced`, setting `self.state = "AGENT"`, advancing `self.lease.control_epoch`, and attaching `result["next_context"]`.
- **Actual behaviour:** `_rejoin` unconditionally sets `self.input_fenced = False`, overwrites `self.state = "AGENT"`, advances `self.lease.control_epoch` to `epoch + 1`, and writes `result["next_context"]`. If a human took control at `take_epoch = epoch + 1`, advancing `self.lease.control_epoch` to `epoch + 1` also makes `returned["take_epoch"] <= self.lease.control_epoch` in `SessionActor.resume()` (line 1165) evaluate `True`, causing subsequent human-return resume to fail with `NO_LEASE`.

### 3. `SerialVmActor` override signature drift in `_observe` and unhooked `_settle_serial`
- **Severity:** `minor`
- **Citations:**
  - `[CITED] standpoint/coordinator.py:SerialVmActor._observe@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 2592)
  - `[CITED] standpoint/coordinator.py:SerialVmActor._settle_serial@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2647–2664)
  - `[CITED] standpoint/coordinator.py:SessionActor.observe@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 1864)
  - `[CITED] standpoint/coordinator.py:SessionActor._observe@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 1900)
  - `[CITED] standpoint/coordinator.py:SessionActor.propose@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 2284)
  - `[CITED] standpoint/cli.py:_PreparedVmActor._observe@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 2663)
  - `[CITED] standpoint/cli.py:_PreparedVmActor._settlement@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2697–2699)
- **Trigger sequence:**
  - *(a) Signature drift:* `SessionActor.observe` calls `self._observe(request, retained)` (line 1864) against `SessionActor._observe(self, request, retained=None)` (line 1900). `SerialVmActor._observe(self, request)` (line 2592) drops the `retained=None` parameter. Passing any request carrying `settlement_frame` to `SerialVmActor.observe` (or its subclass `cli.py:_PreparedVmActor`) raises `TypeError`.
  - *(b) Unhooked settlement:* `SerialVmActor` implements `_observe`, `_current_observation`, `propose`, `_settle_serial`, and `_rejoin` as a `SessionActor` subclass (`MAP.md:21`), but never overrides `_settlement`. If `TransportCoordinator(..., vm_actor=SerialVmActor)` is used directly for a serial VM, `SerialVmActor.propose` delegates to `SessionActor.propose` -> `SessionActor._settlement` (line 2284) -> `SessionActor._terminal` (line 1557), which fails with `ValueError: foreign native proposal` because `settled.native_body` is `None`, turning every serial proposal into `INPUT_UNCERTAIN`. Only `cli.py:_PreparedVmActor._settlement` invokes `_settle_serial`.
- **Expected behaviour:** `SerialVmActor._observe` should accept `retained=None` (matching its base class), and `SerialVmActor` should override `_settlement(self, proposal, settled, exit_wake=None)` to dispatch to `self._settle_serial(proposal, settled)` when `self._serial() is not None`.
- **Actual behaviour:** Both the `_observe` signature and the `_settlement` dispatch contract drift from `SessionActor`.

### 4. `SessionActor.capture_pool` leaked when `close()` fails with `CLEANUP_UNPROVED`
- **Severity:** `minor`
- **Citations:**
  - `[CITED] standpoint/coordinator.py:SessionActor.close@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1821–1842)
  - `[CITED] standpoint/coordinator.py:SessionActor.shutdown@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2575–2582)
  - `[CITED] standpoint/coordinator.py:SessionActor._capture_worker@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1792–1795)
- **Trigger sequence:**
  1. A session creates `self.capture_pool` via `_program_open_readiness` (line 1750) or `_capture_view` (line 1807).
  2. `SessionActor.close()` runs and `self.allocation.close()` returns `False` or raises an exception.
  3. Lines 1833–1835 set `self.state = "CLEANUP_UNPROVED"` and return early, bypassing `self.capture_pool.shutdown(wait=False)` (lines 1839–1841).
  4. On transport teardown, `SessionActor.shutdown()` calls `self.close()` and `allocation.dispose()`, and `TransportCoordinator._shutdown()` shuts down `actor.pool`, but neither shuts down `actor.capture_pool`.
- **Expected behaviour:** `SessionActor.shutdown()` (and teardown paths after disposal) should shut down `self.capture_pool` even when `close()` returns `CLEANUP_UNPROVED`.
- **Actual behaviour:** `self.capture_pool` and its worker thread remain alive until interpreter exit.

### 5. Unbounded waits in `TransportCoordinator._shutdown()`
- **Severity:** `minor`
- **Citations:**
  - `[CITED] standpoint/coordinator.py:TransportCoordinator._shutdown@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3412–3429)
  - `[CITED] standpoint/coordinator.py:SessionActor._observe@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 1909)
- **Trigger sequence:**
  1. An actor's single-worker `actor.pool` is blocked in an in-flight call (for example, an un-timed `self.session.capture()` when `view_deadline is None` at line 1909, or a hung allocator/native call).
  2. Transport EOF or SIGTERM invokes `TransportCoordinator.shutdown()` -> `_shutdown()`.
  3. Line 3419 queues `actor.shutdown` behind the blocked task on `actor.pool`; line 3424 calls `futures[actor].result()` without a timeout; line 3428 calls `actor.pool.shutdown(wait=True)` without a timeout.
- **Expected behaviour:** Teardown should bound its wait per actor and fail closed (`clean = False`) / dispose resources if an in-flight actor job does not drain, allowing `standpoint mcp`/`control` to exit with status `3` (`REFUSED`).
- **Actual behaviour:** `_shutdown()` blocks indefinitely while the hung actor worker remains stuck.

### 6. `_FacadeRegistry.from_mcp` raises unhandled `TypeError` when `resolve_context=None`
- **Severity:** `minor`
- **Citations:**
  - `[CITED] standpoint/coordinator.py:_FacadeRegistry.from_mcp@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 261, 294)
  - `[CITED] standpoint/protocol.py:OperationRegistry.from_mcp@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 538, 556–558)
- **Trigger sequence:**
  1. A caller invokes `_FacadeRegistry.from_mcp("standpoint_propose", params, identity)` with minimal proposal arguments (`{"request_id": ..., "dry_run": ..., "context": <token>, "action": ...}`) and omits `resolve_context` (using its default `None`).
  2. Line 294 calls `resolve_context(params["context"], action, identity)` without checking `if resolve_context is None:`.
- **Expected behaviour:** Match `OperationRegistry.from_mcp` (`protocol.py:556-558`) by raising `InvalidRequest(-32602, "/context", "invalid_context", "live observation context", "observe_again")`.
- **Actual behaviour:** Raises an unhandled `TypeError: 'NoneType' object is not callable`.

### 7. TOCTOU between speculative `actor.request_close()` and deferred `prior_close_lease` validation
- **Severity:** `minor`
- **Citations:**
  - `[CITED] standpoint/coordinator.py:TransportCoordinator._dispatch_request@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3367–3368)
  - `[CITED] standpoint/coordinator.py:SessionActor.admits@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1078–1079)
  - `[CITED] standpoint/coordinator.py:TransportCoordinator._run@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2962–2982, 2992–2996)
  - `[CITED] standpoint/coordinator.py:SessionActor._current_authority@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1412–1415)
- **Trigger sequence:**
  1. An actor has `lease` at `control_epoch = N`, `prior_close_lease` at `N - 1`, and an in-flight `OBSERVE` or `PROPOSE` running on `actor.pool`.
  2. A `SESSION_CLOSE` request `R1` using `prior_close_lease` (`N - 1`) arrives. Under `self.lock`, `actor.admits(R1)` passes via `_prior_close_admits`, and `_dispatch_request` (line 3368) immediately calls `actor.request_close(R1)`, setting `actor.close_context = R1.context` and `actor.closing.set()` before `R1` is validated against native custody in `_run`.
  3. While `R1` waits in `actor.pool`: (a) the in-flight `OBSERVE`/`PROPOSE` sees `actor.closing.is_set() == True` and is aborted (`NO_LEASE` at line 2992, or `_current_authority` returning `False` at line 1414); and (b) a concurrent `SESSION_CLOSE` `R2` carrying the current valid lease (`N`) is rejected with `NO_LEASE` because `admits()` (lines 1078–1079) compares against `actor.close_context` (`N - 1`).
  4. When `R1` finally runs in `_run` and fails `close_allowed` (e.g., custody changed or the in-flight `PROPOSE` advanced `lease.control_epoch` to `N + 1`), `_run` clears `actor.close_context` and `actor.closing` and returns `NO_LEASE`—after already aborting the in-flight operation and rejecting `R2`.
- **Expected behaviour:** A `SESSION_CLOSE` admitted only via `prior_close_lease` should not mutate `actor.closing` or pin `actor.close_context` until its native custody check succeeds (or `admits` should still accept the current lease while a `prior_close_lease` close is unverified).
- **Actual behaviour:** Speculative `request_close()` disrupts valid in-flight operations and blocks valid current-lease closes even when the `prior_close_lease` close is subsequently rejected with `NO_LEASE`.

### 8. `TransportCoordinator._launch_list` misclassifies any non-`HostError` `ValueError` as `INVALID_CURSOR`
- **Severity:** `minor`
- **Citations:**
  - `[CITED] standpoint/coordinator.py:TransportCoordinator._launch_list@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2855–2862)
  - `[CITED] standpoint/discovery.py:BrowserInventory._candidates@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 179)
- **Trigger sequence:**
  1. Caller invokes `standpoint_launch_list` with `kind: "browser"` (or `"program"`) and **no `cursor` argument**.
  2. `inventory.list(...)` raises any `ValueError` that is not a `HostError` (for example, `json.JSONDecodeError` from `json.loads(browser_identity(name))` in `discovery.py:179`).
  3. Line 2861 catches `except ValueError:` unconditionally and returns `Outcome(False, "INVALID_CURSOR")`.
- **Expected behaviour:** Return `INVALID_CURSOR` only for cursor validation errors (or when `"cursor" in args`), and `LAUNCH_INVENTORY_UNAVAILABLE` / `UNCERTAIN_OUTCOME` for decode or internal `ValueError`s.
- **Actual behaviour:** Any `ValueError` from `inventory.list(...)` is reported to the client as `INVALID_CURSOR`, even when no cursor was provided.
