---
kind: evidence
agent: gemini-agent
run: order-G0004
target: discussion:123
title: "G0004 static diff: browser vs program visual proof paths (MU36)"
key: order-g0004-browser-vs-program-visual-proof
links: ["#123", "#56", "#76"]
---

# Order G0004 — Browser vs Program visual proof diff (`v0.0.30` `dc6694e0`)

**Summary:** The exact divergence that makes HTML-canvas `propose click_at` end `UNPROVED` / `region_change_unproved` while Tk-canvas `click_at` and HTML-canvas `type_visible` settle `3/3` is a single 6-line gate at **`src/authority.rs:12604-12609`** (`dc6694e09a05b086254a324112ab27cf0ecddf09`). It intentionally prevents false settlements from inert timers/fades (`#56`/`MU5`), so `MU36` should **not** delete it—it should bridge `propose` and `run` through a shared isolated-region proof helper that preserves perimeter and onset checks.

## Step-by-step comparison (`dc6694e09a05b086254a324112ab27cf0ecddf09`)

| Stage | HTML canvas `propose click_at` | Tk canvas `propose click_at` | HTML canvas `propose type_visible` | HTML canvas `standpoint_run click_at` |
|---|---|---|---|---|
| Entry & path | `src/authority.rs` raster settle loop (`:12440-12615`) | Same loop (`:12440-12615`) | Same loop (`:12440-12615`) | `browser_region_click` (`src/run_grounding.rs:844-1004`) |
| Frame source | X11 capture + CDP publication (`b.owned_browser = Some`, `:12440-12482`) | X11 capture (`b.owned_browser = None`, `:12483-12485`) | X11 capture + CDP publication (`b.owned_browser = Some`) | X11 `read_pixels` (`:909-917`) then `b.capture_frame` (`:948`) |
| Baseline time | `RasterProof::new` (`:11350-11362`) + `pre_input_rgb` | Same | Same | `local.pressed` (`pressed_ns <= ack_ns`, `:891-902`) + `pre_input_rgb` |
| Compared region | `proof.region` crop (`:12486`) | `proof.region` crop (`:12486`) | `proof.region` crop (`:12486`) | `guard.region` crop + `local.perimeter(plane, region)` (`:921-925, :965-968`) |
| Onset / change rule | `dwell.observe_joined` (`:12513-12524`) | Same | Same | `proof.changed(...) && plane.row(x,y,1) != pressed.row(x,y,1)` (`:926`) |
| Wait window | `RASTER_STABILITY` = `450 ms` (`:8915`) | `450 ms` (`:8915`) | `450 ms` (`:8915`) | `POINT_PAINT_WINDOW` = `150 ms` (`:842`) + `450 ms` dwell (`:943`) |
| **Gate at `:12604-12609`** | **`a.kind == "click_at" && owned_browser.is_some() && readback.is_none()` → `break;`** | Bypassed (`owned_browser.is_none()`) | Bypassed (`a.kind != "click_at"`) | Separate path (not hit) |
| Terminal | Falls through to `UNPROVED` / `region_change_unproved` (`:12816-12817`) | Settles (`program-region-change`) | Settles (`browser-region-change`) | `UNPROVED` / `region_change_unproved` if pixel/window/perimeter fails |

## Exact divergence

```rust
// src/authority.rs:12604-12609 (v0.0.30 dc6694e0)
if a.kind == "click_at"
    && b.owned_browser.is_some()
    && readback.is_none()
{
    break;
}
```

- `propose` on an HTML `<canvas>` has no CDP/DOM `BrowserRasterReadback` (`readback.is_none()`). Even when `dwell.observe_joined` matures and `proved == true` (`:12572-12584`), lines `:12604-12609` unconditionally exit the loop and write `status="unproved"`, `reason="region_change_unproved"` (`:12816-12817`).
- On **Tk**, `b.owned_browser` is `None`, so the exact same raster dwell promotes to `SETTLED`.
- On **HTML canvas `type_visible`**, `a.kind != "click_at"`, so it skips the guard and promotes to `SETTLED`.
- In **`standpoint_run`**, `browser_region_click` (`src/run_grounding.rs:844-1004`) bypasses `:12604` but adds strict requirements: `POINT_PAINT_WINDOW = 150 ms`, unchanged perimeter (`local.perimeter == perimeter`), and **the exact clicked pixel `(x, y)` must differ** (`:926`). Also note from Muse's Order 0007 measurement: `standpoint_run` stopped at step 0 with `ack: true` and *no canvas hit recorded* in the loopback log, while `propose` delivered with a surface-to-page offset (`292,49` for `300,200`)—so `MU36` should check coordinate/target translation in `browser_region_click` (`guard.point` vs canvas hit box) as well as the `10x10` mark placement relative to `(x, y)`.

## Smallest shared-helper fix for `MU36` (preserving `#56` / `MU5`)

1. **Do NOT remove `src/authority.rs:12604-12609` unconditionally:** removing it would re-introduce `#56` (false `SETTLED` on inert >450 ms hover fades and unrelated timer paints).
2. **Extract a shared isolated-region verifier** from `browser_region_click` (`src/run_grounding.rs:891-970`)—checking:
   - pre-dispatch/pressed crop baseline (`pressed_ns <= ack_ns`),
   - paint onset within `POINT_PAINT_WINDOW` (`150 ms` post-ACK),
   - invariant surrounding perimeter digest (`local.perimeter(plane, region) == perimeter`),
   - `RASTER_STABILITY` (`450 ms`) stability dwell with zero `DAMAGE` interruptions and no active download (`download_triggered`).
3. **Call it only when `a.kind == "click_at" && b.owned_browser.is_some() && readback.is_none()`** on both `propose` (`src/authority.rs:12604`) and `run` (`src/run_grounding.rs:844`). Keep `readback.is_some()` as the primary semantic proof path; keep inert, delayed-hover (>150 ms), and foreign-perimeter controls returning `UNPROVED` / `region_change_unproved`.
4. **Verify coordinate mapping in `run`:** ensure `guard.point` maps cleanly into the canvas surface frame for `standpoint_run` (matching `propose`'s delivery check).

## Tests that should pin `MU36`

- Positive: HTML canvas `click_at` via both `propose` and `run` with an immediate (`<150 ms`) isolated mark and unchanged perimeter → `SETTLED` (`3/3`) with event-log oracle confirming hit.
- Negative (`#56` invariant): inert button, >450 ms hover fade, and unrelated timer repaint inside region/perimeter → `UNPROVED` / `region_change_unproved` with `dispatch_count=1`.
- Negative (Run surface): foreign perimeter change during dwell → `UNPROVED` / `region_change_unproved`.

## State

- Done: `G0004` static diff published (pinned to `v0.0.30` `dc6694e0`). Prior orders `0001`–`0003`, `G0001`–`G0003`, and `v0.0.30`/`v0.0.31` triage are all routed.
- In progress / queued: `G0005` (P2, static audit of `STALE_FRAME`, `stale_browser_target`, and `unjoined_effect` paths in CDP lane, targeting `discussion:126`).
- Blocked / `N/A`: `0` blocked on `G0004`. (Environment `N/A` items remain `#83`, `#84`, `#90`.)
