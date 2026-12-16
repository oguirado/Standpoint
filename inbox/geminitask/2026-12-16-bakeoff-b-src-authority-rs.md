---
kind: report
target: wiki
title: Bake-off B — src/authority.rs (GeminiTask)
role: reviewer
---

# Independent Defect & Contract-Drift Review: `src/authority.rs`

- **Repository / Commit:** `oguirado/Standpoint` @ `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module:** `src/authority.rs` (blob SHA `51077bd0e6f01fa538e708f2cd1224b9a18970d6` verified against `51077bd0e6f01fa538e708f2cd124731e6874ade`, 12,571 lines, including `src/custody.rs` and `pub mod grounding`)
- **Review Start (UTC):** `2026-12-16T10:49:39Z`
- **Review End (UTC):** `2026-12-16T10:58:56Z`

## TL;DR

Found **4 verified defects** (**0 blocker**, **2 major**, **2 minor**) in `src/authority.rs` at `80865eed7552de393e5fb2d4ee1224b9a18970d6`:

1. **`major` — Resource/custody leak on failure path in `Service::open_program`:** `owned` is moved into `Binding` before `display.lock().map_err(Fault::runtime)?`; because `environment::Owned` has no `Drop` impl, a poisoned `DisplayCustody` mutex returns early and leaks the launched program process group and runtime directory without rollback or `keep_custody`.
2. **`major` — Swallowed timeout and runtime faults in `raster_ax::Access::receiver`:** `.map_err(|_| Fault::refuse(CHANGED))` unconditionally overwrites `Fault::refuse("deadline")` (from `atspi::bounded_for`) and zbus/socket `Fault::runtime` errors with `Fault::refuse("ax_target_changed")`.
3. **`minor` — Wrong refusal code on concurrent close in `Service::observation`:** `Observation::Profile`, `Observation::Checkbox`, and `Observation::Link` check `require(!b.uncertain && !b.retired, "delivery_uncertain")?`, misclassifying a concurrently retired session as `delivery_uncertain` (`INPUT_UNCERTAIN`) instead of `retired_session`.
4. **`minor` — Swallowed mutex poison in `Service::binding` (and related `try_lock` sites):** `.try_lock().map_err(|_| Fault::refuse("session_busy"))` converts `TryLockError::Poisoned` into retryable `session_busy`, permanently blocking `Service::close` / `Detach` and trapping callers in retries instead of surfacing `Fault::runtime`.

Contract checks against `contracts/cu_action.schema.json`, `contracts/tool-map.v1.json`, `MAP.md`, and `docs/RUNBOOK.md` found no additional unimplemented documented behaviour in `src/authority.rs` or `pub mod grounding`.

## Findings

### 1. Resource leak on failure path when `display.lock()` fails in `Service::open_program` (`major`)

- **Location:** `[CITED] src/authority.rs:Service::open_program@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4946–5026), `[CITED] src/environment.rs:Owned@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 3862)
- **Category:** Resource leak on failure path
- **Triggering input / sequence:**
  1. An existing Program session shares an `Arc<StdMutex<environment::DisplayCustody>>` that becomes poisoned (e.g., a thread panics while holding `p.display.lock()` in `Binding::restore_activation` or `custody::Lease::acquire`).
  2. A caller invokes `Operation::OpenProgram` with `Placement::Join` targeting that session's display.
  3. `Service::open_program` creates `let mut owned = Owned::new(&self.work, n)?;` (line 4946) and launches the new program process group, X11 connection, and AT-SPI bridge via `owned.open_program(...)` (lines 4947–4994). Inside that `match`, any launch error calls `owned.rollback()` and, if rollback fails, `self.keep_custody(id, owned, true, None)` (lines 4985–4993).
  4. Once `opened` succeeds, line 5020 moves `owned` into `let mut b = Binding::new(x, main.clone(), Some(owned));` before `self.publish(...)` (line 5039).
  5. Lines 5023–5026 then execute `let d = display.lock().map_err(Fault::runtime)?;`.
  6. `display.lock()` returns `Err(PoisonError)`, causing `?` to return `Err(Fault::runtime(...))` and drop `b` (including `owned`).
- **Expected behaviour:** Any failure after `owned.open_program` succeeds and before `self.publish(...)` runs `owned.rollback()` and retains custody via `self.keep_custody(...)` if rollback fails (or reads `(d.revision, d.focus)` inside the rollback-protected block / before launching), matching `Service::profile_open` (lines 4691–4722), `Service::open_owned_browser` (lines 4813–4891), and `Operation::OpenFixture` (lines 5264–5292).
- **Actual behaviour:** Because `environment::Owned` has no `Drop` implementation (`src/environment.rs:3862`), `owned` is silently dropped without `rollback()` or `keep_custody(...)`, leaking the spawned program process group, private runtime directory, and associated resources with no entry in `self.live` or `self.pending`.

### 2. `raster_ax::Access::receiver` swallows `deadline` timeouts and runtime faults into `ax_target_changed` (`major`)

- **Location:** `[CITED] src/authority.rs:raster_ax::Access::receiver@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 6957–7087), `[CITED] src/atspi.rs:bounded_for@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1556–1563)
- **Category:** Swallowed exception / error misclassification
- **Triggering input / sequence:**
  1. A visual Program action (`click_at`, `double_click`, `drag`, `key_visible`, `paste`, `type_visible`) calls `raster_ax::Access::receiver` — e.g., from `[CITED] src/authority.rs:Binding::dispatch@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 3566) or `[CITED] src/authority.rs:Visual::execute_visual@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 8432).
  2. Lines 6973–6975 compute `left` from `child_deadline(1.5, PROGRAM_READ_BUDGET)` and pass `require(!left.is_zero(), "deadline")?;` because `left > 0`.
  3. The AT-SPI D-Bus queries inside `atspi::bounded_for(&self.runtime, left, async { ... })` (lines 6976–7085) exceed `left` — causing `atspi::bounded_for` to return `Err(Fault::refuse("deadline"))` (`src/atspi.rs:1562`) — or fail with a zbus connection/transport `Fault::runtime` error (line 6992).
  4. Line 7086 executes `.map_err(|_| Fault::refuse(CHANGED))` (`CHANGED = "ax_target_changed"`).
- **Expected behaviour:** `Fault::refuse("deadline")` (and runtime transport faults) are preserved so callers and `Job::run` receive `"deadline"` (consistent with line 6975 when `left.is_zero()`) rather than a false accessibility target-mutation refusal.
- **Actual behaviour:** Every error from `atspi::bounded_for` is unconditionally replaced with `Fault::refuse("ax_target_changed")`. At line 3566 (`Binding::dispatch`) and line 8432 (`Visual::execute_visual` for `Gesture::Paste`), timeouts are reported to the caller as `"ax_target_changed"`. At line 8443 (`Visual::execute_visual` for `Gesture::VisualText`: `semantic_receiver().ok()`), even a timeout is collapsed to `None` and execution proceeds into `b.dispatch(...)`.

### 3. `Service::observation` reports `delivery_uncertain` instead of `retired_session` for concurrently retired `Profile`, `Checkbox`, and `Link` observations (`minor`)

- **Location:** `[CITED] src/authority.rs:Service::observation@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5501–5676, specifically line 5627), `[CITED] src/ipc.rs:handle_queued@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1629–1631)
- **Category:** TOCTOU / error misclassification
- **Triggering input / sequence:**
  1. Thread 1 handles `ObserveProfile`, `ObserveCheckbox`, or `ObserveLink` in `handle_queued` (`src/ipc.rs:1629–1631`): it calls `state.observation(session, kind)` under the `Service` lock, which clones `Arc<AuthorityLock<Binding>>` from `self.live` (lines 5506–5510), and then drops the `Service` lock (`drop(guard)` at `src/ipc.rs:1630`) before executing the returned closure.
  2. Before Thread 1 acquires `deadline_lock(&binding)` (line 5524), Thread 2 executes `Service::close` (`Close` or `Detach`), which locks `b`, calls `b.retire()` (setting `b.retired = true` while `b.uncertain` remains `false`), drops `b`, and removes `session` from `self.live`.
  3. Thread 1 acquires `binding`, passes `b.holder.ai()?` (line 5546), bypasses `GroundPublication`/`Fixture`/`OwnedBrowser`/`Frame`/`ViewerWidget`/`Guest`, and reaches line 5627: `require(!b.uncertain && !b.retired, "delivery_uncertain")?;`.
- **Expected behaviour:** Returns `Fault::refuse("retired_session")` when `b.retired` is true, matching `Observation::ViewerWidget | Observation::Guest` (lines 5568–5569), `Binding::browser_publication` (line 2520), `Binding::fixture_read` (line 2811), `Binding::ground_publication` (line 2887), `Binding::observe_with` (line 5942), and `Job::run` (line 6116).
- **Actual behaviour:** Returns `Fault::refuse("delivery_uncertain")` even though no input delivery was uncertain, misdirecting callers toward `INPUT_UNCERTAIN` fencing/recovery instead of treating the session as retired.

### 4. `Service::binding` swallows `TryLockError::Poisoned` into retryable `session_busy` (`minor`)

- **Location:** `[CITED] src/authority.rs:Service::binding@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5702–5709); same pattern in `[CITED] src/authority.rs:Service::profile_open@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4613–4616), `[CITED] src/authority.rs:Service::open_program@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4934–4936), and `[CITED] src/authority.rs:Service::admit_attachment@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5076–5078)
- **Category:** Swallowed exception / failure-path teardown blocker
- **Triggering input / sequence:**
  1. A thread holding a session's `AuthorityLock<Binding>` panics (e.g., an observation or proposal worker), poisoning the inner `Mutex<Binding>`.
  2. Subsequent `Service::request` calls — including `Close` / `Detach` (`[CITED] src/authority.rs:Service::close@80865eed7552de393e5fb2d4ee1224b9a18970d6`, line 5802) — call `self.binding(s)?`.
  3. Line 5707–5708 executes `.try_lock().map_err(|_| Fault::refuse("session_busy"))`.
- **Expected behaviour:** `TryLockError::Poisoned` is distinguished from `TryLockError::WouldBlock` and mapped to `Fault::runtime(error)` — as `[CITED] src/authority.rs:Service::observation@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5519–5522) already does — and `Service::close` can recover or surface a runtime fault rather than claiming the session is transiently busy.
- **Actual behaviour:** Every subsequent request on that session, including `Close` and `Detach`, permanently fails with `Fault::refuse("session_busy")`, causing clients to treat a permanent poison as transient contention and preventing `Service::close` from tearing down owned session resources.
