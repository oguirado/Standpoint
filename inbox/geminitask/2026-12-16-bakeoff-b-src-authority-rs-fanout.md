---
kind: report
target: wiki
title: "Bake-off B — src/authority.rs (GeminiTask)"
role: reviewer
---

- **Start time (UTC):** `2026-12-16T10:57:04Z`
- **End time (UTC):** `2026-12-16T11:05:16Z`
- **Commit SHA:** `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module:** `src/authority.rs`

## TL;DR

Review of `src/authority.rs` (including its inline submodule `src/custody.rs` and direct callers/callees in `src/ipc.rs`, `src/environment.rs`, and `src/atspi.rs`) at commit `80865eed7552de393e5fb2d4ee1224b9a18970d6` identified **4 real defects** (2 `major`, 2 `minor`):

1. **Major:** `Service::binding` (and three sibling `try_lock` call sites) collapses `TryLockError::Poisoned` into `Fault::refuse("session_busy")`, causing clients to retry indefinitely and preventing `Service::close` / `Service::shutdown` from retiring the session or reclaiming owned child processes and staging directories.
2. **Major:** `Service::open_program` acquires `display.lock()` with an unbounded blocking wait after moving `owned` into a local `Binding`, leaking the launched program process group and staging directory if `display.lock()` returns a poison error.
3. **Minor:** `Binding::dispatch` calls `authority_live()?` while its local `limit_child` deadline scope is still active, leaking the internal `"child_deadline"` sentinel untranslated into client-facing refusal replies.
4. **Minor:** `raster_ax::Access::receiver` unconditionally maps all errors from `atspi::bounded_for` (including `"ax_deadline"` timeouts and DBus `Fault::runtime` failures) to `Fault::refuse("ax_target_changed")`.

## Findings

### 1. Poisoned `AuthorityLock<Binding>` swallowed as `"session_busy"` and breaks `Service::close` / `Service::shutdown`, leaking owned processes and staging directories

- **Concrete trace:**
  - `[CITED] src/authority.rs:Service::binding@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5702–5709)
  - Same `try_lock().map_err(|_| Fault::refuse("session_busy"))` pattern in:
    - `[CITED] src/authority.rs:Service::profile_open@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4613–4616)
    - `[CITED] src/authority.rs:Service::open_program@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4929–4936)
    - `[CITED] src/authority.rs:Service::admit_attachment@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5075–5078)
  - Contrast with `[CITED] src/authority.rs:Service::observation@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5518–5522) and `[CITED] src/authority.rs:Service::uncertain@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5728–5731).
  - Teardown failure path: `[CITED] src/authority.rs:Service::close@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5802–5828), `[CITED] src/authority.rs:Service::shutdown@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5903–5908), `[CITED] src/ipc.rs:shutdown@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 2008).
- **Trigger input or sequence:**
  1. Open an owned session (`OpenOwnedBrowser`, `OpenProgram`, or `OpenProfile`).
  2. Trigger any panic on a worker thread while it holds `AuthorityGuard<Binding>`, poisoning the session's `StdMutex<Binding>`.
  3. Issue any subsequent request targeting that session (`Close`, `ViewStatus`, `FocusProgram`, `BrowserInput`, etc.) or shut down the daemon (`Service::shutdown`).
- **Expected vs. actual behaviour:**
  - **Expected:** `TryLockError::Poisoned` should surface as `Fault::runtime`, and `Service::close` / `Service::shutdown` should recover the poisoned `Binding` to retire the session, drop CDP handles, reap the owned process group, and remove staging directories.
  - **Actual:** `Service::binding` swallows `TryLockError::Poisoned` into `Fault::refuse("session_busy")` (`rc = 2`). Callers retry indefinitely, while `Service::close` and `Service::shutdown` fail before reaching `b.retire()` or `b.owned.take()`, permanently leaking owned processes and staging directories (`environment::Owned` has no `Drop` impl).
- **Severity:** `major`

### 2. Unbounded `display.lock()` wait and `Owned` resource leak on failure in `Service::open_program`

- **Concrete trace:**
  - `[CITED] src/authority.rs:Service::open_program@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5020–5026)
- **Trigger input or sequence:**
  1. **Resource leak trigger:** Open a program session on a shared display (`Placement::Join`) whose `display: Arc<StdMutex<DisplayCustody>>` is poisoned. `Binding::new(x, main.clone(), Some(owned))` takes ownership of `owned`, and line 5024 `display.lock().map_err(Fault::runtime)?` returns `Err`. `b` is dropped without calling `owned.rollback()` or `self.keep_custody(...)`.
  2. **Unbounded wait trigger:** Open a program session with `Placement::Join` while a sibling worker holds `display` past the request's `DEADLINE`. Line 5024 calls raw `display.lock()` instead of `deadline_display_lock(&display)`.
- **Expected vs. actual behaviour:**
  - **Expected:** `open_program` should acquire `display` via `deadline_display_lock(&display)` and either read `(d.revision, d.focus)` before moving `owned` into `Binding` or roll back `owned` on any error prior to `self.publish(...)`.
  - **Actual:** `display.lock()` waits without a deadline bound, and on `PoisonError`, `owned` is dropped without rollback or custody retention, leaking the newly spawned program process group and its staging directory.
- **Severity:** `major`

### 3. Internal `CHILD_DEADLINE` sentinel leaks untranslated out of `Binding::dispatch`

- **Concrete trace:**
  - `[CITED] src/authority.rs:Binding::dispatch@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3490–3492, 3610–3611)
  - `[CITED] src/authority.rs:Visual::execute_visual@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 8483)
  - `[CITED] src/authority.rs:Job::run@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 6240–6247)
- **Trigger input or sequence:**
  1. Execute a visual or program-targeted gesture through `Binding::dispatch` where `program_target.is_some()` or (`raster.is_some() && self.program_edit.is_some()`).
  2. `reader.probe(...)` / `raster_access.receiver(...)` succeed just as the 1.5s child deadline expires while the parent `work_end` deadline still has time remaining.
  3. Line 3610 executes `authority_live()?` while `_scope` is still in scope.
- **Expected vs. actual behaviour:**
  - **Expected:** `CHILD_DEADLINE` is translated to a public refusal code (e.g. `"ax_deadline"`) or `authority_live()?` runs after `_scope` drops so it checks the parent deadline (`"deadline"`).
  - **Actual:** `authority_live()?` returns `Fault::refuse("child_deadline")`, which propagates untranslated to the client as `{"status": "refused", "reason": "child_deadline"}`.
- **Severity:** `minor`

### 4. `raster_ax::Access::receiver` swallows `ax_deadline` timeouts and DBus runtime faults into `"ax_target_changed"`

- **Concrete trace:**
  - `[CITED] src/authority.rs:raster_ax::Access::receiver@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 6973–6992, 7085–7087)
  - `[CITED] src/atspi.rs:bounded_for@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1556–1563)
- **Trigger input or sequence:**
  1. Dispatch a raster gesture against a program target (`Binding::dispatch` line 3566 → `raster_ax::Access::receiver`).
  2. Either the AT-SPI call exceeds `left` (returning `Fault::refuse("ax_deadline")`) or `zbus::connection::Builder::build()` fails with `Fault::runtime(...)`.
- **Expected vs. actual behaviour:**
  - **Expected:** Timeout failures preserve `"ax_deadline"`, and DBus runtime failures propagate as `Fault::runtime`.
  - **Actual:** Line 7086 unconditionally maps all errors via `.map_err(|_| Fault::refuse(CHANGED))`, reporting `"ax_target_changed"` for timeouts and transport failures.
- **Severity:** `minor`
