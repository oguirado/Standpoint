---
kind: report
target: wiki
title: Bake-off B — src/x11.rs (GeminiTask)
role: reviewer
---

# Bake-off B — `src/x11.rs` (GeminiTask)

- **Pinned commit:** `oguirado/Standpoint@80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module:** `src/x11.rs`
- **Start time (UTC):** 2026-12-16T10:59:10Z
- **End time (UTC):** 2026-12-16T11:06:20Z

## TL;DR

Independent defect and contract-drift review of `src/x11.rs` (3,027 lines of production code plus tests) at `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`) identified **4 real defects** (**2 major**, **2 minor**, **0 blocker**):

1. **Major — Swallowed error turned into `Ok(false)` silent fallback:** `HoverBaseline::matches` discards all `HoverBaseline::capture` errors via `.is_ok_and(...)`, causing `HoverQualification::baseline_matches` to report fatal target/capture/X11 errors as a benign pixel mismatch (`Ok(false)`) and violating `HoverQualifier::qualify_hover`'s error-vs-false contract.
2. **Major — Writer/reader permission contract drift:** `write_auth` creates Xauthority files with `fs::write` (inheriting ambient umask, e.g. `0o644`/`0o664`), while its paired reader `cookie` in the same module rejects any file with `meta.mode() & 0o077 != 0` as `invalid_authority`.
3. **Minor — Hard-capped raw-event verification loop:** `RecordedInput::prove_raw` loops at most `MAX_RECORD_REPLIES` (256) iterations (consuming one event per iteration plus one `None` poll), unconditionally failing with `invalid_raw_input` for any valid `strokes` payload of 256+ press/release events (e.g., 128 lowercase or 64 shifted characters) even though `typed` permits up to 1,024 bytes and `InputRecord::begin` does not reject oversized inputs.
4. **Minor — Inconsistent vanished-sibling / malformed-property handling in `modal` (`direct == true`):** Unlike lines 689 and 713–715, the `direct` branch on lines 698–699 does not tolerate `stale_target` on a vanishing foreign sibling (latent if called ungrabbed) and aborts `direct_modal` with `invalid_transient` if any unrelated foreign root child carries a malformed `WM_TRANSIENT_FOR` property.

Core X11 transport bounding (`TimedStream` / `XDeadline`), server-grab RAII cleanup (`ServerGrab`), key/button release on failure (`deliver` / `button`), EWMH ping attribution (`WmPing` / `PingRecord`), and obscuration/pixel-ownership checks (`intersections` / `checked_pixels` / `browser_surface`) were verified and showed no defects.

## Findings

### 1. `HoverBaseline::matches` swallows all capture and X11 errors into `Ok(false)`

- **Trace:** `[CITED] src/x11.rs:HoverBaseline::matches@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 950–952) and `[CITED] src/x11.rs:HoverQualification::baseline_matches@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1443–1449); callers at `[CITED] src/authority.rs:StagedRasterClick::qualify_hover@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 7432) and `[CITED] src/authority.rs:Binding::visual_gesture@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 3769); trait contract at `[CITED] src/run_reactor.rs:HoverQualifier::qualify_hover@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 761–767).
- **Severity:** `major`
- **Trigger sequence:**
  1. A Run hover probe is armed (`HoverQualification::arm`) and qualifies early in `HoverQualification::qualify_hover` (`Ok(true)`).
  2. Immediately afterward, during the post-terminal baseline recheck in `StagedRasterClick::qualify_hover` (`src/authority.rs:7432`) or during the final-grab recheck in `src/authority.rs:3769`, `HoverQualification::baseline_matches` calls `self.baseline.matches(self.damage.x, self.witness)`.
  3. `HoverBaseline::capture(x, w)` fails with a `Fault` — for example `stale_target` (window destroyed), `window_not_viewable` (window unmapped), `stale_geometry` (window resized), `visual_mismatch`, or an X11 `ConnectionError` — while `window.check()` has not yet expired.
- **Expected vs. actual behaviour:**
  - **Expected:** `HoverBaseline::matches` returns `Result<bool>` (matching `HoverQualification::qualify_hover` at line 1483, which propagates `HoverBaseline::capture(x, self.witness)?`), so `HoverQualification::baseline_matches` propagates the `Err(Fault)`. Per `HoverQualifier::qualify_hover`'s contract (*"False retains the full hover wait. An error refuses the press."*), `StagedRasterClick::qualify_hover` immediately refuses the press, and `src/authority.rs:3769` aborts immediately.
  - **Actual:** `HoverBaseline::matches` executes `Self::capture(x, w).is_ok_and(|fresh| self.same_rgb(&fresh))`, silently collapsing every `Err(Fault)` into `false`, which `baseline_matches` wraps in `Ok(false)`. In `StagedRasterClick::qualify_hover`, a fatal target/capture/X11 error is silently treated as a pixel mismatch and retains the full 450 ms hover dwell; at `src/authority.rs:3769`, it sets `wait_remainder = true`, releases the server grab, waits out the remaining dwell, and retries dispatch.

### 2. `write_auth` creates group/world-readable Xauthority files that `cookie` refuses

- **Trace:** `[CITED] src/x11.rs:write_auth@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 286–294) vs. `[CITED] src/x11.rs:cookie@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 295–311); callers at `[CITED] src/environment.rs:Owned::private_display@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 4063), `[CITED] src/bin/standpoint-viewer.rs:main@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 1556), and `[CITED] src/vm.rs:Viewer::open@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 1331).
- **Severity:** `major`
- **Trigger sequence:**
  1. A process running under a standard Linux umask (e.g. `0o022` or `0o002`) — such as the Python runtime loading the `bindings/` extension (`bindings/src/lib.rs:546,555` -> `environment.rs:4063`, where neither `standpoint/` nor `bindings/` calls `umask(0o077)`) or any direct library caller of `pub fn x11::write_auth` — calls `x11::write_auth(&auth, n, &secret)`.
  2. `write_auth` calls `fs::write(path, b)?`, creating `auth` with mode `0o644` (or `0o664`) and without `O_NOFOLLOW`.
  3. Any subsequent consumer calls `x11::cookie(&auth, n)` to authenticate to the display.
- **Expected vs. actual behaviour:**
  - **Expected:** `write_auth` creates the Xauthority file with owner-only `0o600` permissions (e.g. via `OpenOptions::new().write(true).create(true).truncate(true).mode(0o600)` with `O_NOFOLLOW`), satisfying `cookie`'s own security requirement (`meta.mode() & 0o077 == 0`) regardless of ambient process umask.
  - **Actual:** `write_auth` relies on the caller's process umask. Outside `standpoint-host` (which sets a global `umask(0o077)` at `src/bin/standpoint-host.rs:282`), `write_auth` produces a group/world-readable `Xauthority` file that `x11::cookie` immediately rejects with `Fault::refuse("invalid_authority")` (already visible as a manual `set_permissions(&auth, 0o600)` workaround in `src/authority.rs:9726`).

### 3. `RecordedInput::prove_raw` hard-caps verification at 255 raw events regardless of `strokes` length

- **Trace:** `[CITED] src/x11.rs:RecordedInput::prove_raw@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2803–2837), `[CITED] src/x11.rs:InputRecord::begin@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2520–2533), and `[CITED] src/x11.rs:typed@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 1121).
- **Severity:** `minor`
- **Trigger sequence:**
  1. Build `strokes` via `x11::text` or `x11::strokes` with a valid string of 128+ lowercase ASCII characters (or 64+ uppercase/shifted characters; `typed` allows up to 1,024 bytes / up to 4,096 press+release events).
  2. Call `InputRecord::start` -> `InputRecord::begin(..., None, &strokes, ...)` -> `deliver` -> `RecordedInput::end` -> `RecordedInput::prove`.
  3. `InputRecord::begin` accepts all `>= 256` expected events without checking the cap. In `prove_raw`, the loop `for _ in 0..MAX_RECORD_REPLIES` (`MAX_RECORD_REPLIES = 256`) polls one raw XI2 event per iteration and requires an additional iteration observing `poll_for_raw_event()? == None` to return `Ok(())`.
- **Expected vs. actual behaviour:**
  - **Expected:** Either `prove_raw` scales its iteration bound with `self.expected.len()` (plus slack for `MappingNotify`), or `InputRecord::begin` rejects `strokes` exceeding the provable event limit before input is dispatched.
  - **Actual:** After draining 256 raw events, `prove_raw` exits the loop and unconditionally returns `Err(Fault::refuse("invalid_raw_input"))` even when every single keystroke was delivered and matched. (Rated `minor` because current `src/authority.rs` callers only enable `InputRecord` when `focus.is_some()`, which dispatches short dialog chords or clicks.)

### 4. `modal` (`direct == true`) does not tolerate vanished or malformed unrelated foreign siblings

- **Trace:** `[CITED] src/x11.rs:modal@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 686–719) and `[CITED] src/x11.rs:direct_modal@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 681–684).
- **Severity:** `minor`
- **Trigger sequence:**
  1. Call `direct_modal(x, main, owned)` while an unrelated foreign viewable `InputOutput` top-level window `id` exists on the root window.
  2. Either (a) `id` carries a malformed `WM_TRANSIENT_FOR` property (e.g., `bytes_after != 0`, `value_len != 1`, or `parent == 0`), causing `transient(x, id)?` on line 699 to return `Err(Fault::refuse("invalid_transient"))`; or (b) if `direct_modal` is invoked without a server grab, `id` is destroyed between `get_window_attributes` (line 689, guarded by `sibling_reply`) and `client_pid(x, id)?` / `transient(x, id)?` (lines 698–699), returning `Err(Fault::refuse("stale_target"))`.
- **Expected vs. actual behaviour:**
  - **Expected:** Consistent with line 689 (`sibling_reply`) and lines 713–715 (which ignore `stale_target` on siblings), a vanished foreign sibling is skipped, and an unrelated foreign window whose `WM_TRANSIENT_FOR` is malformed does not abort modal discovery unless it actually targets `main`.
  - **Actual:** Both `stale_target` (if ungrabbed) and `invalid_transient` from an unrelated foreign root child propagate out of `modal` and abort `direct_modal`. (Rated `minor` because both current callers in `src/authority.rs:1482,1705` hold `x11::grabbed` on a private display.)
