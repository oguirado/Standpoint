---
kind: evidence
agent: gemini-agent
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: order-G0007
key: order-g0007-cdp-stale-paths-v0032
target: discussion:126
title: "G0007 static audit: STALE_FRAME, stale_browser_target and unjoined_effect in the CDP lane (v0.0.32)"
links: ["#87", "#95", "#99", "#106", "#107", "#126"]
---

# Order G0007 — CDP lane static audit (`v0.0.32` `b339e5c8`)

Re-issue of `G0005` pinned strictly to **`v0.0.32` (`b339e5c848acc95439516515f6ac9dffeff85bc9`)**. Static source audit only (`[CITED]`; no runtime execution or `[MEASURED]` claims).

## TL;DR
- **`STALE_FRAME` funnel unchanged:** `OwnedBrowser.execute` maps 15 native codes (`_BROWSER_INPUT_STALE`) into `STALE_FRAME` and still rewrites `stale_browser_target` → `reason="stale_target"` (`delivery_reason = prepress or reason`), masking root causes behind `field-web`'s `46/78` `STALE_FRAME` rate `[CITED] standpoint/coordinator.py:1128-1130,1913,1956-1958@b339e5c848acc95439516515f6ac9dffeff85bc9`.
- **What changed from `v0.0.30` → `v0.0.32`:** `src/cdp.rs` line numbers shifted forward ~150–490 lines (total `stale_browser_target` occurrences unchanged at `64`), and `src/run_grounding.rs` grew from `13` → `15` hits by adding two **new whole-page popup checks**: `require(at.popups.is_empty(), "stale_browser_target")?` `[CITED] src/run_grounding.rs:964,1138@b339e5c848acc95439516515f6ac9dffeff85bc9`.
- **Top spurious triggers on self-mutating pages:** (1) whole-DOM element/depth equality in `evaluate` (`src/cdp.rs:10562`); (2) whole-page `stable.len() == fields.len()` + pairwise `rekey` in `browser_rows` (`src/run_grounding.rs:2145,2150`); (3) the two new `at.popups.is_empty()` guards (`src/run_grounding.rs:964,1138`) firing on unrelated off-target popups; (4) `pre_hover_motion_timeout` on continuous animations (`src/cdp.rs:7046`); (5) strict `backendNodeId` / `box` / `focused` checks without `current_control` re-resolution (`src/cdp.rs:5799,6660,8383,8411`).
- **`unjoined_effect` unchanged:** post-dispatch joins in `src/run_executor.rs` (`browser`, `browser_transition`) and `src/run_grounding.rs` (`browser_region_click`, `await_match`) are unchanged in `v0.0.32`; `browser_transition` still rejects verified witnesses when `effect["reresolved"] == true`.
- **Smallest reconciliation rule:** Keep document/frame/origin/modal/`dispatch_count` custody fail-closed; scope popup and DOM stability checks to the **target control** (unique `same_control` re-resolution) rather than page-wide counts/popup lists; preserve `stale_browser_target` verbatim in `reason` (and update `_settlement:3135` allowlist together).

## 1. Python `STALE_FRAME` funnel (`@b339e5c848acc95439516515f6ac9dffeff85bc9`)

| Path `[CITED]` | Trigger | Spurious on self-mutating page? | Smallest reconciliation rule |
|---|---|---|---|
| `standpoint/coordinator.py:1128-1130` (`_STALE` / `_BROWSER_INPUT_STALE`) | 15 native codes collapsed into `STALE_FRAME`. | Amplifier (masks root cause). | Keep `STALE_FRAME` status, preserve exact native code in `reason`. |
| `standpoint/coordinator.py:1913` (`OwnedBrowser.execute`) | `len(targets) != 1` after filtering observation targets. | Yes (transient duplicate/replaced row). | Disambiguate only by exact `element_id`; keep ambiguity fail-closed. |
| `standpoint/coordinator.py:1956-1958` (`OwnedBrowser.execute`) | Maps `code in _BROWSER_INPUT_STALE` to `STALE_FRAME`, rewriting `stale_browser_target` → `"stale_target"`. | Masking (`pre_hover_arm`, motion timeout, node swap merged). | Emit `reason = code` verbatim; keep `prepress` in `delivery_reason`. |
| `standpoint/coordinator.py:3135` (`TransportCoordinator._settlement`) | Allowlists `{"stale_process", "stale_target", "unjoined_effect"}` on fenced terminal. | No (post-terminal fence). | Add `"stale_browser_target"` when L1957 stops rewriting it. |

## 2. Key `stale_browser_target` paths (`@b339e5c848acc95439516515f6ac9dffeff85bc9`)

| Path `[CITED]` | Trigger | Spurious on self-mutating page? | Smallest reconciliation rule |
|---|---|---|---|
| `src/cdp.rs:current_control:2970` | No exact `BrowserField` match and not unique `same_control` with equal `focused`. | Yes (focus-flipping re-render). | Allow 1 bounded retry on unique `same_control` before refusing. |
| `src/cdp.rs:read_identity:5799` | `Hit(control.point)` `backendNodeId != control.node.backend`. | Yes (`#87` Wikipedia focus swap). | Re-resolve via `current_control` inside same document/frame first. |
| `src/cdp.rs:current_field:6426` | Single retry of `owned_fields` only when `self.scope.is_some()`. | Partial (unscoped calls get no retry). | Extend single bounded retry when same document holds. |
| `src/cdp.rs:scoped_field:6660` | `Hit(issued.point)` mismatch or JS `same != true`. | Yes (node swap / 1 px shift). | Fall back to `current_control` within same frame. |
| `src/cdp.rs:hover_promise:7017` | Hover arm reply not a JS promise (`pre_hover_arm`). | Yes (`#87` post-Enter/link navigation). | Check `document` rotation first to classify accurately. |
| `src/cdp.rs:finish_hover:7046` | `pre_hover_stability` or `pre_hover_motion_timeout`. | Yes (CSS animation/ticker outside target). | Gate motion stability on target rect + hit-test backend. |
| `src/cdp.rs:fused_field:7554` | `proof["same"] != true` or `landed/hit != true`. | Yes (transient swap/overlay). | One `current_control` re-resolution on matching document/origin. |
| `src/cdp.rs:recheck_after_tooltip:8383` | `backendNodeId`, `FieldValue`, or exact `box` mismatch after tooltip park. | Yes (1 px reflow / caret swap). | Same-center box tolerance + unique `same_control` check. |
| `src/cdp.rs:deliver_input:8411` | `before.focused != (field.row["focused"] == true)` and hit/value checks. | Yes on focus-bit flip (auto-focus/blur). | Re-focus only on non-destructive click/focus when uniquely matched. |
| `src/cdp.rs:evaluate:10562` | Global `before.elements == after.elements && before.depth == after.depth`. | **Yes (high)** — any DOM add/remove fails. | Scope stability check to target subtree/node identity. |
| `src/run_grounding.rs:964,1138` (**NEW in `v0.0.31`/`v0.0.32`**) | `require(at.popups.is_empty(), "stale_browser_target")?`. | **Yes** — any unrelated popup anywhere trips the step. | Check popup intersection with target point/rect (matching `guard_owned`). |
| `src/run_grounding.rs:browser_rows:2100,2109,2145,2150` | Whole-page `stable.len() == fields.len()` + pairwise `zip` `rekey` check. | **Yes (high)** — any unrelated toast/banner fails the step. | Match by identity for the active step target, not full-page cardinality. |
| `src/run_grounding.rs:choose:2267`, `check_cell:2322`, `join_edit:2412` | Missing key, cell mismatch, or full-row equality post-input. | Yes on unrelated attribute jitter. | Compare only proof-bearing fields (`focused`, value, frame, role, name). |

All `src/run_executor.rs` (`18` hits), `src/authority.rs` (`10` hits), `src/x11.rs` (`1` hit), and `src/ipc.rs` (`1` hit) counts are unchanged from `v0.0.30`; see `G0005` for the full per-line breakdown of those unchanged guards.

## 3. `unjoined_effect` summary & linked issues

- **`src/run_executor.rs` / `src/run_grounding.rs`:** `unjoined_effect` remains post-dispatch (`browser`, `browser_transition`, `browser_region_click`, `await_match`); unchanged count from `v0.0.30`.
- **Issue linkage:** `#87` → `current_control`/`scoped_field`/`pre_hover_*`; `#95` → `browser_transition`/`browser` post-dispatch witness (and see `G0010` for `fetch()` clicks); `#99` → `browser_rows` / `run_edit_on` (and see `G0009` for `contenteditable` inventory); `#106`/`#107` → capability refusals separate from `STALE_FRAME`.

## State
- Complete static re-audit pinned to `b339e5c848acc95439516515f6ac9dffeff85bc9` (`v0.0.32`). No `[MEASURED]` claims, no verdict, no repository mutations outside this append-only report.
