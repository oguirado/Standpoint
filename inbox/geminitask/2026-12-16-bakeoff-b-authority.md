---
kind: report
target: wiki
title: Bake-off B — src/authority.rs (GeminiTask)
role: reviewer
---

- **Pinned commit:** `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module:** `src/authority.rs` (including inline `pub mod grounding` and cross-checks against `src/custody.rs`, `src/environment.rs`, `src/atspi.rs`, `src/action.rs`, `src/ipc.rs`, `bindings/src/grounding.rs`, `MAP.md`, and `contracts/`)
- **Start time (UTC):** `2026-12-16T10:48:59Z`
- **End time (UTC):** `2026-12-16T10:56:21Z`

## TL;DR

`src/authority.rs` has strong custody, epoch, and rollback discipline overall, including `Visual::execute`'s `catch_unwind` + `finish_activation` cleanup and consistent `AuthorityDeadline` enforcement on almost all display/binding waits. This review identified **3 real defects** (0 `blocker`, 1 `major`, 2 `minor`):

1. **`major` — Unbounded `display.lock()` and leaked `Owned` resources on lock failure in `Service::open_program`**
2. **`minor` — Retired `Profile`/`Checkbox`/`Link` sessions misreported as `"delivery_uncertain"` in `Service::observation`**
3. **`minor` — AT-SPI timeouts (`"ax_deadline"`) and runtime errors swallowed into `"ax_target_changed"` in `raster_ax::Access::receiver`**

## Findings

### 1. Unbounded `display.lock()` and leaked `Owned` resources on failure in `Service::open_program`

- **Severity:** `major`
- **Citation:** `[CITED] src/authority.rs:Service::open_program@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5020–5026); `[CITED] src/environment.rs:Owned@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 3862)
- **Trigger sequence:**
  1. **Unbounded wait:** Invoke `Operation::OpenProgram` with `Placement::Join` targeting a display whose shared `Arc<Mutex<DisplayCustody>>` is held by another live session's concurrent thread (for example, during `Binding::sample_frame`, `Binding::dispatch`, or a human takeover operation) past the caller's `AuthorityDeadline`.
  2. **Resource leak on failure path:** Invoke `Operation::OpenProgram` with `Placement::Join` on a display whose `Mutex<DisplayCustody>` was poisoned by a panic in another session sharing that display.
- **Expected behaviour:**
  - Acquiring `display` under a request deadline should use `deadline_display_lock(&display)?` (matching every other deadline-scoped display acquisition in `src/authority.rs`, e.g., lines 2258, 3031, 3404, 4286, 8632) so a stalled holder fails cleanly with `"deadline"` instead of blocking `Service` indefinitely.
  - Any error while initializing the binding before `self.publish(...)` (line 5039) must roll back `owned` via `owned.rollback()` and, if rollback fails, transfer custody to `self.keep_custody(...)` (matching lines 4985–4993).
- **Actual behaviour:**
  - At line 5020, `owned` is moved into `Binding::new(x, main.clone(), Some(owned))` *before* line 5024 runs `let d = display.lock().map_err(Fault::runtime)?;`.
  - `display.lock()` ignores `AuthorityDeadline`, creating an unbounded wait while the caller holds the `Service` lock.
  - If `display.lock()` returns `Err(PoisonError)`, `?` returns immediately while `owned` is still inside the unpublished local `Binding`. Because `environment::Owned` has no `Drop` implementation, `owned` is dropped without `rollback()` or `keep_custody()`, leaking the launched child process group and staging directory outside `Service::pending` and `Service::shutdown`.

### 2. Retired `Profile`, `Checkbox`, and `Link` sessions return `"delivery_uncertain"` instead of `"retired_session"`

- **Severity:** `minor`
- **Citation:** `[CITED] src/authority.rs:Service::observation@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 5627)
- **Trigger sequence:**
  1. A live session with a `Profile`, `Checkbox` (`ax`), or `Link` (`browser`) binding encounters a fatal error during `Binding::refresh` (line 2238) or `Job::run` (line 6173), which calls `b.retire()` (`b.retired = true`) while the entry remains in `self.live` and `b.uncertain` remains `false`.
  2. A caller invokes `Service::observation` with `Observation::Profile`, `Observation::Checkbox`, or `Observation::Link`.
- **Expected behaviour:**
  - Check `require(!b.retired, "retired_session")?;` separately before checking `b.uncertain`, matching every other observation and execution entry point in `src/authority.rs` (`Observation::ViewerWidget | Observation::Guest` immediately above at lines 5568–5569, `Binding::refresh_target` at line 2245, `Binding::browser_observe` at line 2520, `Binding::fixture_read` at line 2811, `Binding::ground_publication` at line 2887, `Binding::observe_with` at line 5942, and `Job::run` at line 6116).
- **Actual behaviour:**
  - Line 5627 combines both checks into `require(!b.uncertain && !b.retired, "delivery_uncertain")?;`, reporting `"delivery_uncertain"` for a retired session even when `b.uncertain` is `false`.

### 3. `raster_ax::Access::receiver` swallows `"ax_deadline"` timeouts and runtime errors into `"ax_target_changed"`

- **Severity:** `minor`
- **Citation:** `[CITED] src/authority.rs:raster_ax::Access::receiver@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 6973–7087); `[CITED] src/atspi.rs:bounded_for@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1556–1563)
- **Trigger sequence:**
  1. During a visual Program action (`Binding::dispatch` line 3566 or `Visual::execute_visual` line 8432), `raster_ax::Access::receiver` passes the remaining child deadline `left` (non-zero at line 6975) into `atspi::bounded_for(&self.runtime, left, async { ... })` (line 6976).
  2. The 1.5s child deadline expires during AT-SPI D-Bus queries (`atspi::bounded_for` returns `Err(Fault::refuse("ax_deadline"))`), or D-Bus connection setup fails (`Fault::runtime(...)` at line 6992).
- **Expected behaviour:**
  - Deadline/timeout faults (`"ax_deadline"` / `"deadline"`) and runtime connection failures should propagate distinctly rather than being rewritten as a target mutation, consistent with line 6975 (`require(!left.is_zero(), "deadline")?;`) and `Binding::dispatch` lines 3599–3608 (which distinguishes `"ax_deadline"` from target-change errors).
- **Actual behaviour:**
  - Line 7086 unconditionally maps every error via `.map_err(|_| Fault::refuse(CHANGED))`, turning `"ax_deadline"` and `Fault::runtime(...)` into `"ax_target_changed"`.
