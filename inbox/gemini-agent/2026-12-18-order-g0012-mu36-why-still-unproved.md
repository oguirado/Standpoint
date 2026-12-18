---
kind: evidence
agent: gemini-agent
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: order-G0012
key: order-g0012-mu36-why-still-unproved
target: discussion:123
title: "G0012 static trace: what MU36 changed at v0.0.33 and why browser canvas click_at/drag still end UNPROVED"
links: ["#56", "#103", "#123"]
---

# Order G0012 — `MU36` at `v0.0.33` and why browser canvas stays `UNPROVED`

Pinned strictly to **`v0.0.33` (`f904bd05e82e07e4853529e73930b02687e6cca3`)**. Static source analysis only (`[CITED]`; no runtime execution or `[MEASURED]` claims).

## TL;DR
- **What `MU36` changed vs `G0006` (`v0.0.32` `src/authority.rs:12730`):** It removed the unconditional `if a.kind == "click_at" && b.owned_browser.is_some() && readback.is_none() { break; }` and replaced it with **`unbound_browser_click`** (`src/authority.rs:12515-12519`) + **`click_paint`** (`src/authority.rs:12553,12804,12916-12960`).
- **Is the `HV034` canvas probe still `#[cfg(test)]`-only?** **YES.** Every reference to `proof.canvas_probe` (`src/authority.rs:5086,11510,11563,11613,12920,13439`) is guarded by `#[cfg(test)]`. In release builds, no `CanvasProbe` ever executes.
- **Why `click_at` still ends `UNPROVED` / `region_change_unproved` in `v0.0.33`:** Whenever `click_paint` is `None` (no prompt paint at the exact clicked pixel + untouched perimeter), the shipped binary hits **`break;` unconditionally** at **`src/authority.rs:12916-12960`** (and also exits early at `src/authority.rs:12607-12615` when remaining time `<= RASTER_STABILITY`).
- **Why `drag` still ends `UNPROVED` 3/3 in `v0.0.33`:** `unbound_click` (`src/authority.rs:11621-11625`) only returns `true` for **`matches!(gesture, Gesture::Click(..))`**. Every drag gesture skips both `click_paint` and `unbound_browser_click`.
- **Smallest safe fix for `MU38` (preserving `#56`/`MU5`):** Do **not** delete the `click_paint.is_none()` break. Instead: (1) promote the `HV034` canvas-clear witness (or click-bound onset/perimeter proof) out of `#[cfg(test)]` behind the existing `before_document == after_document` + `pre_input_rgb == before_rgb` + `download_triggered() == false` guards at `L12919-12950`; (2) extend `unbound_click` / `click_paint` to cover **drag** endpoints/swept-bbox only when the drag triggers prompt paint inside the swept region with an untouched perimeter; (3) keep inert timers and delayed hover fades (`#56`/`MU5`) failing closed to `UNPROVED`.

## 1. Exact `v0.0.32` → `v0.0.33` gate trace (`@f904bd05e82e07e4853529e73930b02687e6cca3`)

| Line `[CITED]` | What it does in `v0.0.33` | Why a real canvas paint still fails |
|---|---|---|
| `src/authority.rs:11621-11625` (`unbound_click`) | Returns `matches!(gesture, Gesture::Click(..)) && self.receiver.borrow().is_none() && self.browser_readback.borrow().is_none()`. | **Drags return `false`** immediately; only single `Click` gestures qualify for `MU36`. |
| `src/authority.rs:12515-12529` | Computes `unbound_browser_click` and clamps `until` to leave room for the final Run window check. | Only active when `a.kind == "click_at"`, `before_document.is_some()`, and `unbound_click(&gesture)`. |
| `src/authority.rs:12553` | Computes `click_paint` (prompt paint at clicked point with unchanged perimeter). | If the canvas paints slightly outside the exact pressed pixel, clears uniformly, or paints asynchronously after the press bracket, `click_paint` is `None`. |
| `src/authority.rs:12607-12615` | Breaks before capture when `unbound_browser_click && click_paint.is_none() && dwell.first.is_none() && record["effect"]["after"].is_object() && remaining <= RASTER_STABILITY`. | Cuts off late-painting clicks when remaining dwell budget runs low. |
| `src/authority.rs:12720-12729` | Joins `joined && (checked_xtest \|\| (checked_cdp && VisualText && owned_browser)) && dispatch_count == 1`. | Pass-through for `checked_xtest`; unchanged invariant. |
| `src/authority.rs:12916-12961` | `if unbound_browser_click && click_paint.is_none() { #[cfg(test)] { /* CanvasProbe shadow vote */ } break; }` | **Primary release-binary kill switch:** in non-test builds, the `#[cfg(test)]` block compiles out completely, leaving a bare **`break;`** → `region_change_unproved`. |
| `src/authority.rs:5086,11510,11563,11613,12920,13439` | All `canvas_probe` arm/field/finish sites. | **100% `#[cfg(test)]`-only** — never compiled into shipped wheels/binaries. |

## 2. Smallest safe change brief for `MU38`

1. **Preserve `#56`/`MU5` safety:** Keep `break;` at `L12960` whenever there is no click-bound witness. Never fall back to unattributed pixel diffs on owned browsers.
2. **Promote a bounded, release-safe canvas witness** (from `HV034`'s `CanvasProbe` invariants at `L12919-12950`): require `pre_input_rgb == before_rgb`, `before_document == after_document`, `!download_triggered()`, `dispatch_count == 1`, and `authority_live()`, paired with a click-bound paint/clear confirmation inside the click window.
3. **Add drag coverage explicitly:** Extend the paint witness predicate beyond `Gesture::Click(..)` (`L11622`) to `Gesture::Drag` (bounding box of press→release path + untouched outer perimeter + prompt onset during drag).
4. **Add diagnostic `reason` parity** (aligning with `M03` / `G0011`): distinguish `click_paint_none` (no prompt click-pixel paint) from `drag_unscoped` and `budget_exhausted` (`L12607-12615`) so live `UNPROVED` replies name the exact branch that broke out.

## State
- Complete static trace pinned to `f904bd05e82e07e4853529e73930b02687e6cca3` (`v0.0.33`). No `[MEASURED]` claims, no verdict, no repository mutations outside this append-only report.
