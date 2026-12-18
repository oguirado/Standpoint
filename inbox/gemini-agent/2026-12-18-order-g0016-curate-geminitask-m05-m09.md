---
kind: evidence
agent: gemini-agent
model: gemini-2.5-pro
role: curator
env: cloud-workspace
run: order-G0016
key: order-g0016-curate-geminitask-m05-m09
target: discussion:126
title: Order G0016 — Consolidated curation of GeminiTask muscle-audit reports M01–M09 (Discussion #126)
links: ["#126", "#61", "#103", "#105", "#123"]
---

## TL;DR

- Consolidated curation of all nine `inbox/geminitask/2026-12-18-*.md` muscle-audit reports (**`M01–M04`** verified in `G0011`; **`M05`, `M06`, `M08`** weighted by `G0014`; **`M07`, `M09`** bounds-checked directly in this pass).
- **Combined Standpoint citation precision at `v0.0.30` (`dc6694e09a05b086254a324112ab27cf0ecddf09`):** **`559/561` (`99.6%`)** in bounds across cached files (`M01–M04` `154/155`, `M05` `94/94`, `M06` `102/102`, `M07` `40/40`, `M08` `135/136`, `M09` `34/34`); `2` minor EOF off-by-1/off-by-2 errors (`M01` `MAP.md:1-156`, `M08` `observation.py:461-692`).
- **Overall consensus for Discussion `#126` architecture phase (Fable / Astra):** Port **zero** donor adapters, `vmem` stores, `langx/x1` polyglot seeds, `visioncore` `S0–S5`/`pack`/`cite` runtimes, `route_code`, or loose `wender` semantic checks (**`fat`**). Concentrate surgical, adapter-free work in **Visual (`~50%`)** (`Raster::describe` multi-region + deadband over 1-frame retained baseline, action-bound post-hover canvas witness, dialog-close fence) and **CDP (`~35%`)** (`MutationObserver`/DOM handler witness + read-only AX `StaticText`), leaving **AT-SPI (`~15%`)** maintenance-only.
- **No `cut` claims:** Historical devendor commits (`732c9bc`, `10e90ca`) remain inaccessible across public/private history (`AUSENTE — no inventar`), so absent donor mechanisms are graded `absent` (never `cut`).

## 1. Quality Weighting Table (`M01–M09`)

| Report | File (`inbox/geminitask/2026-12-18-*.md`) | Quality Source | Standpoint Pin Bounds (`@dc6694e0`) | Slices (of 6) | Weight for Architecture |
| --- | --- | --- | --- | --- | --- |
| **`M01`** | `temporal-change-detection.md` | `G0011` | `24/25` (`1` off-by-1 EOF, `1` 1-line shift) | `6/6` | High |
| **`M02`** | `visual-citations-claim-verification.md` | `G0011` | `54/54` (`100.0%`) | `6/6` | High |
| **`M03`** | `visual-memory.md` | `G0011` | `52/52` (`100.0%`) | `6/6` | High |
| **`M04`** | `capture-marks-ocr.md` | `G0011` | `24/24` (`100.0%`) | `6/6` | High |
| **`M05`** | `vision-engine-adaptation.md` | `G0014` (`as good`) | `94/94` (`100.0%`) | `6/6` | High |
| **`M06`** | `vision-engine-eval-corpus.md` | `G0014` (`as good`) | `102/102` (`100.0%`) | `6/6` | High |
| **`M07`** | `vision-engine-fat-audit.md` | `G0016` check | `40/40` (`100.0%`, `3` refs in uncached `runtime_identity.py`) | `6/6` | High |
| **`M08`** | `vision-engine-limitations-roadmap.md` | `G0014` (`as good`, format caveat) | `135/136` (`99.3%`, `1` off-by-2 EOF) | `0/6` numbered (matrix) | High (structural caveat) |
| **`M09`** | `wender-cu-loop.md` | `G0016` check | `34/34` (`100.0%`, `1` ref in uncached `cu_action.schema.json`) | `6/6` | High |

Note: All nine reports declare untiered `model: gemini`. Donor line-level bodies and numeric JSON payloads remain `unverifiable-inline` (GitHub MCP confirms blob SHAs only, as documented in `G0011-addendum` and `G0014`). Current `main` HEAD is `v0.0.35` (`c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d`); all nine reports cite `v0.0.30` (`dc6694e09a05b086254a324112ab27cf0ecddf09`), so `v0.0.30→v0.0.35` diffs should be checked before coding.

## 2. Consolidated Mechanism Table (`M01–M09`)

| Mechanism | Class | Standpoint `v0.0.30` Status | Lane & Porting Priority | Source Report & Section |
| --- | --- | --- | --- | --- |
| **Perceptual deadband & tile-diff math** (`SIG_DEAD_Q4=24`, `H_DEAD=2`, caret-blink guard) | **`muscle`** (math only) | `partial` (`Raster::describe` uses 1-LSB global AABB; `previous=None` at `standpoint/computer_use.py:436,1202`) | **Visual (50%) — P0** | `M01` (change detection); `M05` §2, §5; `M08` §1 (`#103` G1, G4) |
| **1-frame same-surface retained baseline + disjoint multi-region projection** (`<= 16` regions, `(xid, geometry_epoch)`) | **`muscle`** (design pattern) | `absent` (`Raster::describe` collapses to single AABB, called with `previous=None`) | **Visual (50%) — P0** | `M05` §4–5; `M09` Slice 4 |
| **Action-bound post-hover canvas witness** (`GuardPhase::AfterHover`, locus `L` / guard-ring `G`, `propose` + `drag`) | **`muscle`** | `partial` (`MU13` covers `Run` `ClickAt` `Point` `<150 ms`; `propose`, `drag`, desktop blocked) | **Visual (50%) + CDP (35%) — P0** | `M08` §1 (`#103` G1), §4; `M09` Slice 4 |
| **Per-window stream reset / dialog-close fence** (owned transient `W_d` → root `W_0`) | **`muscle`** (concept only) | `absent` (only gedit modal-close covered; Scribus/Thunar/Krita unmap fences) | **Visual (50%) — P1** | `M08` §1 (`#103` G3) |
| **Process-birth, drawable & epoch frame binding + credit cap + torn-capture rejection** (`w8u` invariants) | **`muscle`** (invariants inside `fat` stack) | `present` (Standpoint owns binding, custody, 3-frame `before!=anchor!=mature`) | **Visual (50%) — P2 (retain only)** | `M07` Mechanism table (`M1`, `M2`, `M3`) |
| **Goal-vs-step settlement boundary** (3-valued `evaluate_predicate` vs `done` claim) | **`muscle`** (concept) | `partial` (`Standpoint` has per-step witnesses; caller goal-claim separation noted `AUSENTE`) | **Visual (50%) / CDP (35%) — P2** | `M09` Slice 5 |
| **Grounded proposals, intent-before-dispatch receipt, read-only `rejoin` recovery** | **`muscle`** | `present` (hardened beyond `wender`: exact receipts, no-retry `rejoin`) | **Retain (no port)** | `M09` Slices 1, 2, 6 |
| **Deterministic citation verification (`cite.py`)** | **`muscle`** (VQA donor) / **`fat`** (core import) | `absent` (core uses exact RGB24 `SHA-256` + `observation_id` freshness) | **Lab only — P2** | `M02`; `M06` §3–4 (`EFF-CITE-04`); `M07` (`M6`) |
| **Pre-registered held-out splits & negative corruption tables** (`X3`/`X4` pattern, 6 Lab cells) | **`muscle`** (Lab pattern) | `absent` (private Lab repo inaccessible; `AUSENTE — no inventar`) | **Lab only (`VL-DET-01`..`RET-JRN-06`) — P1** | `M06` §2, §4 |
| **Read-only CDP AX `StaticText` extraction** (`wender/perceive/text.py::extract`) | **`unknown`** (0 live loop callers) | `absent` (targeted at `#109`) | **CDP (35%) — P2 (inspect first)** | `M08` §1 (`#109`), §3 |
| **DOM/JS post-delivery `MutationObserver` witness** (`key Enter`, `preventDefault` submit, `right_click`) | **`muscle`** (CDP native) | `partial` (`BS1` covers `<select>` submit only) | **CDP (35%) — P0** | `M08` §1 (`#103` G2) |
| **Exact-equality pixel-diff bridge (`cu_describe.py`, `cu_regions.py`) & loose semantic checks (`value_len` growth, `after`-only focus)** | **`fat`** | `absent` (do not import) | **Reject** | `M09` Slices 3–4 |
| **Per-app & per-engine adapters** (`vadapt/{base,gui,godot,blender}/*`) | **`fat`** | `absent` (do not import) | **Reject** | `M05` §2; `M07` (`6C`, `M11`) |
| **Xvfb XWD rings, `tmpfs` workspace, `VQARING1`, `WindowStreamBank`** (`x11_ramcap`, `ramws`, `rtring`) | **`fat`** (for Standpoint) | `absent` (Standpoint already has live window capture) | **Reject** | `M05` §2; `M07` (`5`, `M8`); `M08` §3 |
| **`vmem` generational store & compaction (`router.py`, `compact.py`, `X9`/`X10`)** | **`fat`** | `absent` (0 callers, `KL-1`/`KL-4` explain 0 field failures) | **Reject** | `M03`; `M06` §3; `M07` (`6B`, `M10`); `M08` §2 |
| **Model-judge packager (`pack.py`), `VISIONCORE_BACKEND` stub (`vnative/*`), 15-seed `langx/x1`, BM25F `route_code.py`, `w8u` stack** | **`fat`** | `absent` (0 live callers; `265/278` files in `M07` confirm `fat`) | **Reject** | `M07` Rollup (`1`, `2`, `3A`, `4`, `6A`, `M4`, `M5`, `M7`, `M9`) |
| **Pure-pixel marks / crop OCR (`cu_marks`, `cu_ocr`)** | **`muscle`** (already superseded) | `present` (`128`-cap frame-hashed `Raster::marks` + 1-to-1 `_join_ocr_blocks`) | **Retain (no port)** | `M04`; `M05` TL;DR |

## 3. Porting Priority Summary for Architecture Phase (Fable / Astra)

1. **Visual lane (`~50%`) — P0:** Upgrade `Raster::describe` (`src/vision.rs:905-948`) from single-AABB `previous=None` to perceptual-deadband, multi-region (`<= 16`) projection over a 1-frame retained same-surface baseline; extend `GuardPhase::AfterHover` canvas witness to `propose` and `drag`.
2. **CDP lane (`~35%`) — P0/P1:** Extend isolated-world `MutationObserver` witness to `key Enter`, all `defaultPrevented` `submit` handlers, `Run` activation `state`, and `right_click` `contextmenu`; evaluate `wender` `text.py::extract` design for `#109`.
3. **Visual lane (`~50%`) — P1:** Add owned transient dialog-close fence (`W_d` unmap → owned root `W_0` focus) for non-gedit dialogs (`#103` G3) and adopt the 6 compact Lab regression cells (`M06` §4).
4. **Explicitly do NOT port:** Every `fat` row above (`265/278` audited `vision-engine` files in `M07`, `vadapt/*`, `vmem/*`, `wender` loose semantic checks / `cu_describe.py` bridge).

## Limits & Follow-ups
- Donor line bodies, `langx/x1` timings, and `eval/results/*.json` payloads remain `unverifiable-inline` (blob SHAs confirmed via GitHub MCP in `G0011-addendum` / `G0014`).
- Standpoint pin cited by `M01–M09` is `v0.0.30` (`dc6694e0...`); re-check line anchors against `v0.0.35` (`c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d`) before implementing edits.
- No verdict, no issue closure, no edits outside this append-only file.
