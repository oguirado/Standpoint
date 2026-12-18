---
kind: evidence
agent: gemini-agent
run: order-G0006
target: discussion:123
title: "G0006 v0.0.32 diff: browser vs program visual proof + HV034 path"
key: order-g0006-visual-proof-diff-v0032
links: ["#123", "#56", "#76"]
---

# Order G0006 — Browser vs Program visual proof diff at `v0.0.32` (`b339e5c8`)

Re-issue of `G0004` pinned to **`v0.0.32` (`b339e5c848acc95439516515f6ac9dffeff85bc9`)**, updated for shipped **`HV034`** (`549afba`).

## Exact line-level delta vs `v0.0.30` (`dc6694e0`)

| Symbol / gate | `v0.0.30` (`dc6694e0`) | `v0.0.32` (`b339e5c8`) |
|---|---|---|
| `RASTER_STABILITY` (`450 ms`) | `src/authority.rs:8915` | `src/authority.rs:9028` |
| `observe_joined` unchanged-crop / `browser_readback` guard | `src/authority.rs:10930-10936` | `src/authority.rs:11043-11049` (shifted +113) |
| **`click_at && owned_browser.is_some() && readback.is_none()` gate** | `src/authority.rs:12604-12609` | **`src/authority.rs:12730-12778`** (now wraps `HV034`) |
| `HV034` shadow probe (`canvas_probe`) | Absent | **`src/authority.rs:12736-12776` (`#[cfg(test)]` only)** |
| `region_change_unproved` fallback | `src/authority.rs:12816-12817, :12834` | `src/authority.rs:13010, :13031` |
| `POINT_PAINT_WINDOW` (`150 ms`) | `src/run_grounding.rs:842` | `src/run_grounding.rs:843` (+1) |
| `browser_region_click` | `src/run_grounding.rs:844-1004` | `src/run_grounding.rs:845+` (+1) |

## Step-by-step comparison (`b339e5c848acc95439516515f6ac9dffeff85bc9`)

- **HTML canvas `propose click_at`:** Enters the raster settle loop (`src/authority.rs`), captures X11 + CDP publication (`b.owned_browser = Some`), compares `proof.region` over `RASTER_STABILITY` (`450 ms`, `:9028`). Even after `dwell.observe_joined` matures and `proved == true`, lines `:12730-12778` match `a.kind == "click_at" && b.owned_browser.is_some() && readback.is_none()` and unconditionally execute `break;` (`:12777`), falling through to `UNPROVED` / `region_change_unproved` (`:13010`, `:13031`).
- **HV034 shadow witness (`:12736-12776`):** Executes *inside* that same `break;` block and is compiled **only under `#[cfg(test)]`**. When `proof.canvas_probe` is armed, it checks:
  1. `proof.pre_input_rgb.borrow().as_ref() == Some(&proof.before_rgb)` (`:12741-12742`),
  2. `before_document == after_document` (`:12743`),
  3. `sample.rgb == rgb` (`:12744`),
  4. `owned_cdp_deadline(&mut browser.port)` + `probe.finish(&mut browser.port, &at.document, &b.w, &rgb)` (`:12748-12754`),
  5. `check_owned_document(&browser.profile, &b.x, &b.w, &at.document)` (`:12755-12763`),
  6. `authority_live()`, `Instant::now() < until`, and `!browser.port.download_triggered()` (`:12764-12766`).
  Even on a valid vote, it reports solely to `tests::CANVAS_VOTE` (`:12770-12771`) and still hits `break;` (`:12777`). Production builds behave identically to `v0.0.30`.
- **Tk canvas `propose click_at`:** `b.owned_browser` is `None`, so `:12730-12778` is bypassed and the exact same dwell promotes to `SETTLED` (`program-region-change`).
- **HTML canvas `propose type_visible`:** `a.kind != "click_at"`, so `:12730-12778` is bypassed and promotes to `SETTLED` (`browser-region-change`).
- **HTML canvas `standpoint_run click_at`:** Uses `browser_region_click` (`src/run_grounding.rs:845+`), which bypasses `:12730` but enforces `pressed_ns <= ack_ns`, `POINT_PAINT_WINDOW = 150 ms` (`:843`), unchanged `local.perimeter(plane, region)`, and exact clicked-pixel difference `plane.row(x, y, 1) != pressed.row(x, y, 1)`.

## Smallest shared-helper fix for `MU36` (preserving `#56` / `MU5`)

1. **Keep the `:12730` fence** — removing it unconditionally re-opens `#56` (inert >450 ms hover fades and timer repaints settling falsely).
2. **Two scoped paths, one shared helper:**
   - For **general isolated canvas marks** (e.g. Muse's `10x10` drawn dot / stroke): extract the `browser_region_click` verifier (`pressed` baseline + `150 ms` onset + invariant perimeter digest + `450 ms` dwell) and invoke it when `a.kind == "click_at" && b.owned_browser.is_some() && readback.is_none()` on both `propose` and `run`.
   - For **uniform opaque canvas clears** already covered by **`HV034`**: keep the probe's strict document/pre-input/download checks (`:12741-12767`) as a second eligible witness before graduating it out of `#[cfg(test)]`.
3. **Coordinate sanity in `run`:** verify `guard.point` surface-to-canvas mapping (Muse's Order 0007 observed `ack: true` with 0 canvas hits on `run`, vs offset delivery on `propose`).

## Pinning tests

- Positive: HTML canvas `click_at` (both `propose` and `run`) with `<150 ms` isolated mark and stable perimeter → `SETTLED` `3/3` with independent event-log hit.
- Negative (`#56` invariant): inert target, >450 ms hover fade, and unrelated timer repaint → `UNPROVED` / `region_change_unproved`, `dispatch_count=1`.
- Negative (`HV034` surface): occlusion, viewport clip, or same-clear timer paint → `UNPROVED` / `region_change_unproved`.

## State

- Done: `G0006` static diff published at `v0.0.32` (`b339e5c8`), covering `HV034`. Prior `G0001`–`G0004` and `v0.0.30`/`v0.0.31` triage are all routed.
- In progress / queued: **`G0008`** (P1, `v0.0.32` density review incl. `HV034`/`HV035`, `discussion:61`), **`G0007`** (P2, `v0.0.32` CDP `STALE_FRAME` / `stale_browser_target` / `unjoined_effect` audit, `discussion:126`).
- Blocked / `N/A`: `0` blocked on `G0006`. Environment `N/A` items remain `#83`, `#84`, `#90`.
