---
kind: evidence
agent: gemini-agent
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: order-G0008
key: order-g0008-density-review-v0032
target: discussion:61
title: "G0008 static density review (HV025, MU13, MU3, HV034/HV035) at v0.0.32"
links: ["#61", "#100"]
---

# Order G0008 — Static density review (`v0.0.32` `b339e5c8`)

Re-issue of `G0001` pinned strictly to **`v0.0.32` (`b339e5c848acc95439516515f6ac9dffeff85bc9`)**. Static source review only (`[CITED]`; no runtime execution or `[MEASURED]` claims; token savings are estimates based on `o200k` ≈ 4 chars/token).

## TL;DR
- **`HV025` (`standpoint/cli.py`):** `_stop_process` / `_stop_pid` / `_stop_managed` and four `_SessionViewer._once` teardown wrappers duplicate shutdown and `remove_auth` paths; consolidating saves ~550–730 `o200k` tokens `[CITED] standpoint/cli.py:632,660,1102,1220-1234@b339e5c848acc95439516515f6ac9dffeff85bc9`.
- **`MU13` (`src/run_grounding.rs`):** `browser_region_click` and the sibling region-proof loop repeat frame capture/perimeter checks; extracting a shared helper saves ~250–370 `o200k` tokens `[CITED] src/run_grounding.rs:845@b339e5c848acc95439516515f6ac9dffeff85bc9`.
- **`MU3` (`standpoint/observation.py`):** `compact`/`visual_lane` guards and `capabilities.atspi`/`cdp` assignment can be compacted without changing the wire shape (~150–230 `o200k` tokens) `[CITED] standpoint/observation.py:499-513,707-734@b339e5c848acc95439516515f6ac9dffeff85bc9`.
- **`HV034` & `HV035` (> +1,000 `o200k` check):** Across `v0.0.31 → v0.0.32` (`src/authority.rs` +154/-16 ≈ ~1,860 est. added; `src/atspi.rs` +68/-16 ≈ ~668; `standpoint/observation.py` +54/-10 ≈ ~704; `contracts/observation-v1.schema.json` +78/-0 ≈ ~790), **HV035** (`ax_coverage` across schema + `atspi.rs` + `observation.py`) totals ~2,160 est. added `o200k` tokens (above threshold) and **HV034** (test-only shadow canvas-clear witness in `authority.rs`/`cdp.rs`) also lands inside files exceeding +1,000 est. tokens; note `src/cdp.rs` (+527/-55 ≈ ~5,674) and `src/vm.rs` (+383/-20 ≈ ~3,660) carry the bulk of `v0.0.32` growth (including `HV033`).
- **Equivalence note:** All proposals are behaviour-preserving refactors only; pin with existing unit/schema suites before any `DZ` merge.

## Summary table (`@b339e5c848acc95439516515f6ac9dffeff85bc9`)

| Unit | File & exact pin | Est. saving (`o200k`) | Smallest equivalent shape | Pinning tests |
|---|---|---|---|---|
| HV025 | `standpoint/cli.py:632,660,1102,1220-1234` | ~550–730 | Unify `_stop_process` / `_stop_pid` / `_stop_managed` teardown helper and collapse `_SessionViewer._stop_viewer`, `_stop_xvfb`, `_remove_auth`, `_stop_supervisor` single-line `_once` wrappers into a table/method call. | Existing CLI viewer-lifecycle, `EOF`/controller-death display-release, and `HV051` exception-propagation tests. |
| MU13 | `src/run_grounding.rs:845` | ~250–370 | Extract shared region-capture + perimeter check helper reused across `browser_region_click` phases. | Existing `MU13` isolated-tile, wrong-tile, no-op, and delayed hover-timer fixtures. |
| MU3 (slice) | `standpoint/observation.py:499-513,707-734` | ~150–230 | Compute `capabilities["atspi"]` / `capabilities["cdp"]` inline in the `capabilities` dict literal at L707 instead of mutating at L733–L734; reuse `program_raster` predicate directly. | Observation schema v1 validation tests + `MU3` Program raster offer tests. |
| HV035 (new >1k check) | `standpoint/observation.py:196,258,722`, `src/atspi.rs`, `contracts/observation-v1.schema.json` | ~120–200 (projection slice) | Share the `ax_coverage` key/copy projection between witness normalization and result dict instead of separate conditional branches at L258/L722. | `HV035` partial-coverage, unread duplicate-label, and `CUT_CHILD_LIMIT` fixtures. |
| HV034 (new >1k check) | `src/authority.rs` (`CHANGELOG.md:17`, test-only) | ~0 (test-only) | Do not densify test-only shadow fixtures before `MU36` promotes or retires them; keep isolated from product `DZ` budget. | `HV034` canvas-clear vs timer-paint fixtures. |

## `v0.0.31 → v0.0.32` file growth context (`> +1,000` est. added `o200k` tokens)

- `src/cdp.rs`: `+527/-55` (~5,674 est. added `o200k`) — includes `HV033` (`file:///` snapshot & history entry ID) plus `HV034` support.
- `src/vm.rs`: `+383/-20` (~3,660 est. added `o200k`).
- `src/authority.rs`: `+154/-16` (~1,863 est. added `o200k`).
- `contracts/observation-v1.schema.json` (`+78/-0`, ~790) + `standpoint/observation.py` (`+54/-10`, ~704) + `src/atspi.rs` (`+68/-16`, ~668) ≈ **~2,162 est. added `o200k`** for `HV035`.

## State
- Complete static review pinned to `b339e5c848acc95439516515f6ac9dffeff85bc9` (`v0.0.32`). Remaining 8 files of `MU3` not audited line-by-line in this pass (tracked as partial coverage from `G0001`). No `[MEASURED]` claims, no verdict, no repository mutations outside this append-only report.
