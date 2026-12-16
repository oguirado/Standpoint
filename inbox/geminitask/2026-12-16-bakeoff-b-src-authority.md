---
kind: report
target: wiki
title: Bake-off B — src/authority.rs (GeminiTask)
role: reviewer
---

# Bake-off B — `src/authority.rs` (GeminiTask)

- **Pinned commit:** `oguirado/Standpoint@80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module:** `src/authority.rs` (including inline submodule `src/custody.rs` declared at line 1)
- **Start time (UTC):** 2026-12-16T10:49:47Z
- **End time (UTC):** 2026-12-16T10:58:08Z

## TL;DR

Review of `src/authority.rs` (12,572 lines, plus `src/custody.rs` at 444 lines) at `v0.0.15` found **4 real defects** (0 `blocker`, 1 `major`, 3 `minor`) and no error-to-success conversions:

1. **Major:** In multi-window `ProgramWindows` mode, `Binding::focus_program_at` and `Binding::restore_activation` populate `self.dead.transient`, which `WatchedWindows::sync_program` and `drain_pending` fail to clear when a modal dialog unmaps before being destroyed. The next `FocusProgram` or activation restore calls `event_mask` on the destroyed XID, disconnects the X11 connection, and permanently retires a live session.
2. **Minor:** `raster_ax::Access::receiver` unconditionally collapses all `atspi::bounded_for` errors—including `ax_deadline` timeouts and `rc = 1` runtime/D-Bus faults—into `Fault::refuse("ax_target_changed")` (`rc = 2`).
3. **Minor:** `Service::request` arms `Open` and `OpenFixture` omit the `cleanup_pending` display-custody guard enforced by `profile_open`, `open_owned_browser`, and `open_program`.
4. **Minor:** `Service::open_program` and `custody::Service::reserve` acquire `DisplayCustody` with unbounded `StdMutex::lock()` while holding the global `Service` lock, bypassing `deadline_display_lock` / `try_lock`.

## Findings

### 1. Dangling `dead.transient` XID in `ProgramWindows` mode disconnects X11 and permanently retires a live session

- **Severity:** `major`
- **Traces:**
  - `[CITED] src/authority.rs:Service::open_program@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4966–4978)
  - `[CITED] src/authority.rs:Binding::focus_program_at@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4334–4386)
  - `[CITED] src/authority.rs:Binding::restore_activation@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4255–4266)
  - `[CITED] src/authority.rs:WatchedWindows::retain_active@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 880–886)
  - `[CITED] src/authority.rs:WatchedWindows::sync_program@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 906–953)
  - `[CITED] src/authority.rs:drain_pending@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1899–1908)
  - `[CITED] src/authority.rs:switch_watch@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2041–2053)
  - `[CITED] src/authority.rs:Binding::focus_program@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4272–4283)
  - `[CITED] src/authority.rs:Binding::finish_activation@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4164–4168)

- **Triggering sequence:**
  1. Launch a program with `OpenProgram` and `executable_identity: Some(...)`, which enables multi-window `ProgramWindows` mode (`dead.program = Some(ProgramWindows::start(x, main)?)` at line 4976). In this mode `Binding::refresh_target` (lines 2250–2252) routes to `refresh_program_windows` -> `WatchedWindows::sync_program` and never uses `self.dead.transient`.
  2. The program opens a viewable modal dialog `D` (`D != main`), which `sync_program` watches and enrolls in `dead.program.live` and `dead.observed`.
  3. Either `FocusProgram` (`focus_program_at`, lines 4334–4385) or a completed modal-opening activation (`restore_activation`, lines 4255–4265) runs while `D` is active. Both unconditionally call `switch_watch(x, self.dead.transient, Some(D), ...)` and assign `self.dead.transient = Some((D, prior_mask))` despite `self.dead.program.is_some()`.
  4. `D` unmaps (standard close/hide before destroy). Any subsequent `refresh()` (for example `Observe`, `ViewStatus`, or `SelectProgramWindow`) runs `WatchedWindows::sync_program`: `owned_drawable(x, D, owners)` returns `window_not_viewable` (skipped at lines 923–926), so `D` is excluded from `present`, and line 947 runs `self.observed.retain(|id, _| present.contains(id))`. This removes `D` from `self.observed` without clearing `self.transient`.
  5. `D` is destroyed. When `drain_pending` processes `Event::DestroyNotify(e)` (lines 1899–1908), clearing `windows.transient = None` is nested inside `if windows.observed.remove(&e.window).is_some()` (line 1900). Because `D` was already pruned from `windows.observed` in step 4, `windows.transient` is not cleared and retains the destroyed XID `D`.
  6. The next `FocusProgram` (targeting `main`, so `next == None`) or `restore_activation` passes `previous = Some((D, ...))` to `switch_watch`. Line 2050–2053 executes `event_mask(x, D).inspect_err(|_| x11::disconnect(x))?`. `GetWindowAttributes` fails with `BadWindow`, disconnecting `self.x`, and `Binding::focus_program` (lines 4277–4278) or `Binding::finish_activation` (lines 4164–4166) calls `self.retire()`.

- **Expected vs. actual behaviour:**
  - **Expected:** In `ProgramWindows` mode, closing and destroying a modal dialog should cleanly return focus to `main` on subsequent `FocusProgram` or activation transitions (either by not tracking `dead.transient` when `dead.program.is_some()`, or by clearing `dead.transient` independently of `observed` membership).
  - **Actual:** `self.dead.transient` becomes a dangling XID, causing the next `FocusProgram` or activation restore to disconnect the X11 connection and permanently retire the live program session.

---

### 2. `raster_ax::Access::receiver` swallows `ax_deadline` timeouts and runtime/D-Bus errors into `ax_target_changed`

- **Severity:** `minor`
- **Traces:**
  - `[CITED] src/authority.rs:raster_ax::Access::receiver@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 6973–7087)
  - `[CITED] src/atspi.rs:bounded_for@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1556–1563)
  - `[CITED] src/authority.rs:Binding::dispatch@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3562–3566)
  - `[CITED] src/authority.rs:Visual::execute_visual@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 8432–8443)

- **Triggering sequence:**
  1. During a raster-verified program action (`Binding::dispatch` at line 3566) or a private-clipboard paste (`Visual::execute_visual` at line 8432), `raster_ax::Access::receiver` computes `left` from `child_deadline(1.5, PROGRAM_READ_BUDGET)` (lines 6973–6974) with `left > 0` so `require(!left.is_zero(), "deadline")?` (line 6975) passes.
  2. Inside `atspi::bounded_for(&self.runtime, left, async { ... })`, either the AT-SPI D-Bus queries exceed `left` (returning `Fault::refuse("ax_deadline")` from `src/atspi.rs:1562`), or D-Bus/socket I/O fails with a `Fault::runtime(...)` (`rc = 1`, e.g., `zbus::connection::Builder::build()` at line 6992).

- **Expected vs. actual behaviour:**
  - **Expected:** Timeout inside `bounded_for` should preserve `"ax_deadline"` / `"deadline"` (consistent with line 6975 immediately above it and `ProgramAx::failed` at line 1190), and `rc = 1` runtime/transport faults should remain runtime faults rather than being rewritten as client target-drift refusals.
  - **Actual:** Line 7086 chains `.map_err(|_| Fault::refuse(CHANGED))`, unconditionally swallowing `ax_deadline` and all runtime/D-Bus errors into `Fault::refuse("ax_target_changed")` (`rc = 2`). (It still fails closed, so it does not turn failure into success, but it misreports budget exhaustion and transport errors as target change.)

---

### 3. `Open` and `OpenFixture` omit the `cleanup_pending` display-custody guard enforced by other owned-display openers

- **Severity:** `minor`
- **Traces:**
  - `[CITED] src/authority.rs:Service::request@80865eed7552de393e5fb2d4ee1224b9a18970d6` (`OpenFixture`, lines 5246–5261; `Open`, lines 5326–5333)
  - `[CITED] src/authority.rs:Service::profile_open@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4583–4586)
  - `[CITED] src/authority.rs:Service::open_owned_browser@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4763–4766)
  - `[CITED] src/authority.rs:Service::open_program@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4910–4913)
  - `[CITED] src/environment.rs:Owned::owns_display@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4231–4234)

- **Triggering sequence:**
  1. An owned session on display `:N` fails rollback/close and is retained in `self.pending` via `Service::keep_custody` (lines 5842–5861) with `p.env.owns_display(N) == true`.
  2. A client issues `Operation::Open` (directly or via `OpenAct`) or `Operation::OpenFixture` for the same display `:N`.

- **Expected vs. actual behaviour:**
  - **Expected:** Consistent with `profile_open`, `open_owned_browser`, and `open_program`, refuse immediately with `"cleanup_pending"` while `self.pending` still holds custody of display `:N`.
  - **Actual:** Neither `Open` nor `OpenFixture` checks `self.pending.values().any(|p| p.env.owns_display(n))`. If the prior Xvfb is still running, `Owned::open` / `Owned::open_fixture` later fails in `environment::private_display` with `"display_occupied"` instead of `"cleanup_pending"`. If the prior Xvfb already exited while orphan child processes or staging custody kept the entry in `self.pending`, `Open` / `OpenFixture` proceeds to launch a new Xvfb on display `:N` concurrently with pending cleanup custody on `:N`.

---

### 4. Unbounded `DisplayCustody::lock()` in `Service::open_program` and `custody::Service::reserve` while holding the global `Service` lock

- **Severity:** `minor`
- **Traces:**
  - `[CITED] src/authority.rs:Service::open_program@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 5024)
  - `[CITED] src/custody.rs:Service::reserve@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 131; invoked under the global `StateCell` lock at `[CITED] src/ipc.rs:handle_at@80865eed7552de393e5fb2d4ee1224b9a18970d6`, line 1583)
  - Contrast with `[CITED] src/authority.rs:deadline_display_lock@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 418–439) and `[CITED] src/custody.rs:Service::reserve@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 105–120)

- **Triggering sequence:**
  1. Two programs share a joined display (`Placement::Join`) and therefore share an `Arc<StdMutex<environment::DisplayCustody>>`.
  2. One sibling holds `p.display` (e.g., during a slow `checked_focus_program`, `refresh_program_windows`, or `environment` teardown).
  3. Concurrently, another client calls `OpenProgram` (`Placement::Join` on that display, reaching `display.lock()` at `src/authority.rs:5024`) or `HumanControl` (`Service::reserve` at `src/custody.rs:131`, which uses `try_lock()` for `handle` and `other.binding` at lines 105 and 119 but raw blocking `p.display.lock()` at line 131).

- **Expected vs. actual behaviour:**
  - **Expected:** `Service::open_program` should use `deadline_display_lock(&display)?` like the other 11 `DisplayCustody` lock sites in `src/authority.rs`, and `custody::Service::reserve` should use non-blocking `try_lock()` (returning `"session_busy"`) to match lines 105 and 119 so the global `Service` lock is never held across an unbounded mutex wait.
  - **Actual:** Both sites call blocking `StdMutex::lock()` without checking `DEADLINE` while holding the global `StateCell` (`Service`) lock, stalling unrelated IPC requests on the server until the sibling releases `DisplayCustody`.
