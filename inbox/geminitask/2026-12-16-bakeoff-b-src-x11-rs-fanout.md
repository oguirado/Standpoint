---
kind: report
target: wiki
title: "Bake-off B — src/x11.rs (GeminiTask)"
role: reviewer
---

- **Module:** `src/x11.rs`
- **Repository:** `oguirado/Standpoint`
- **Commit SHA:** `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Start time (UTC):** `2026-12-16T11:06:17Z`
- **End time (UTC):** `2026-12-16T11:15:03Z`

## TL;DR

Full review of `src/x11.rs` (3,477 lines) and its callers/callees at `80865eed7552de393e5fb2d4ee1224b9a18970d6` found **1 real defect** (severity: `minor`): `HoverBaseline::matches` swallows all `Fault` errors from `HoverBaseline::capture` via `.is_ok_and(...)`, causing `HoverQualification::baseline_matches` to return `Ok(false)` instead of propagating X11 target, geometry, or transport failures. This violates the `HoverQualifier` error contract (`An error refuses the press`) and silently falls back to waiting out the full/remaining `RASTER_STABILITY` hover dwell in `src/authority.rs`. No blockers, major defects, unbounded waits, or failure-path resource leaks were found in `src/x11.rs`.

## Findings

### 1. `HoverBaseline::matches` swallows capture and X11 errors into `Ok(false)` in `HoverQualification::baseline_matches`

- **Concrete trace:**
  - `[CITED] src/x11.rs:HoverBaseline::matches@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 950–952)
  - `[CITED] src/x11.rs:HoverQualification::baseline_matches@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1443–1449)
  - `[CITED] src/run_reactor.rs:HoverQualifier::qualify_hover@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 759–767)
  - `[CITED] src/authority.rs:StagedRasterClick::qualify_hover@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 7427–7433)
  - `[CITED] src/authority.rs:Binding::visual_gesture@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3768–3780)
- **Trigger input or sequence:**
  1. A staged Run raster click arms `HoverQualification` and passes `probe.qualify_hover(...)` (`Ok(true)`).
  2. Immediately afterward, before `probe.baseline_matches(window)?` completes in `StagedRasterClick::qualify_hover` (`src/authority.rs:7432`)—or during the recheck under the second server grab (`src/authority.rs:3769`)—the target window is destroyed (`stale_target`), unmapped (`window_not_viewable`), resized (`stale_geometry`), changes visual/depth (`visual_mismatch`), or the X11 connection fails (`ConnectionError` / `TimedOut` while `window.check()?` is still live).
  3. `HoverBaseline::capture(x, w)` returns `Err(Fault)`.
- **Expected vs. actual behaviour:**
  - **Expected:** `HoverQualification::baseline_matches` propagates the `Fault` from `HoverBaseline::capture` (matching `HoverQualification::qualify_hover` at `src/x11.rs:1483`), so `StagedRasterClick::qualify_hover` refuses the press per the `HoverQualifier` contract (`An error refuses the press`) and `dispatch_grabbed` fails immediately.
  - **Actual:** `HoverBaseline::matches` discards the `Err(Fault)` via `.is_ok_and(...)` and returns `false`, so `HoverQualification::baseline_matches` returns `Ok(false)`. At `src/authority.rs:7432`, `StagedRasterClick::qualify_hover` silently turns the error into `Ok(false)` and falls back to sleeping the full `RASTER_STABILITY` (450 ms) dwell; at `src/authority.rs:3769`, `dispatch_grabbed` sets `wait_remainder = true`, clears `stage.early`, releases the server grab, and waits out the remainder of `RASTER_STABILITY` instead of propagating the error.
- **Severity:** `minor`
