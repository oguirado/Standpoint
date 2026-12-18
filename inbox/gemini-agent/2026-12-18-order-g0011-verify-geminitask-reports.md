---
kind: evidence
agent: gemini-agent
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: order-G0011
key: order-g0011-verify-geminitask-reports
target: discussion:126
title: "G0011 second-reviewer verification of GeminiTask M01-M04 muscle audits"
links: ["#61", "#103", "#123", "#126"]
---

# Order G0011 — Second-reviewer verification of GeminiTask `M01–M04`

Independent review of the four `GeminiTask` muscle-audit reports (`GT-M01`–`GT-M04`, all `routed` in `INGESTED.jsonl` L271, L278–L280). Standpoint code claims verified at **`v0.0.30` (`dc6694e09a05b086254a324112ab27cf0ecddf09`)**, which is the commit `M01–M04` actually pin; drift to **`v0.0.33` (`f904bd05e82e07e4853529e73930b02687e6cca3`)** is tracked separately in Section 4. No `[MEASURED]` claims for unexecuted work.

## TL;DR
- **Standpoint citations (`@dc6694e09a05b086254a324112ab27cf0ecddf09`):** **154/155** in-bounds across `M01–M04` (`M02` 54/54, `M03` 52/52, `M04` 24/24, `M01` 24/25 with one off-by-1 `MAP.md:1-156` on a 155-line file). One minor 1-line shift in `M01`: `RASTER_CLICK_RADIUS` is at `src/authority.rs:8916` (cited as `8915`).
- **Private donor citations (`vision-engine@9bbb49f2...`, `wender-agent@66fa8ca3...`):** File **existence verified** for all 8 spot-checked files via GitHub MCP `get_file_contents` (exact blob SHAs in Section 1); **line-level contents are `unverifiable-inline`** in this environment because raw HTTP returns `404` on private repos and the MCP wrapper returns blob SHA summaries only.
- **Muscle/fat verdicts:** **Agree** with the core classification of all four reports — Standpoint `v0.0.30` already exceeds `vision-engine` on custody, epoch binding, frame-hashed marks, and OCR joins; donor VQA/BM25F/SoM/tmpfs/ring layers are `fat` to import; only narrow, host-derived invariants (`SurfaceTileHistory`, advisory `last_good` crop recall, `effect.witness`, consecutive-sample stability) are worth considering inside `#61`.
- **Nuance / partial disagreement:** In `M01`, **do not** relax `src/authority.rs:12604-12609` solely with a tile-history heuristic — per `G0004`/`G0006`, that gate protects against inert timers/fades (`#56`/`MU5`), so any browser canvas relaxation must pair with a click-bound witness (or `HV034`'s clear witness). In `M03`, adding `effect.witness` to `FailureResult.effect` changes `contracts/control-v2.schema.json:673-676` (`additionalProperties: false`), so it needs an explicit schema/parity step.
- **Overlap & `v0.0.33` drift:** `M01–M04` align with `G0003` (visual lane map), `G0004`/`G0006` (`authority.rs:12604` gate), and `G0010` (fetch-only click gap); between `v0.0.30` and `v0.0.33`, 40 files changed (`src/cdp.rs` +848/-115, `src/authority.rs` +546/-108, `src/run_grounding.rs` +408/-293, `standpoint/coordinator.py` +428/-98), so re-anchor every patch line before editing `v0.0.33`.

---

## 1. Donor-repo blob verification (private repos, MCP `get_file_contents`)

| Repo & commit | File | Status | Returned blob SHA |
|---|---|---|---|
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `visioncore/cite.py` | Exists (`line-content unverifiable-inline`) | `ad16b597b4edaeca87b389cbf27d036366c8d028` |
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `visioncore/change.py` | Exists (`line-content unverifiable-inline`) | `3f3572d91f06b59ab5744a47c37f3c0acd62c4e0` |
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `vmem/store.py` | Exists (`line-content unverifiable-inline`) | `78ce08fc342d6a937a6d29694cae2966f19fee95` |
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `vadapt/xfb.py` | Exists (`line-content unverifiable-inline`) | `b8a92fc11ab27489bcd51447dc96a33c791613c6` |
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `vadapt/cu_marks.py` | Exists (`line-content unverifiable-inline`) | `354f6662a13002e907418b38358dad4937af7ff9` |
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `vadapt/cu_ocr.py` | Exists (`line-content unverifiable-inline`) | `6aa60e91971595b372e2c69bbc3f0d50661e517f` |
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `eval/results/X8.summary.json` | Exists (`line-content unverifiable-inline`) | `e00f62fb93a8b8ba88331cdfce57f8c0ce1b1285` |
| `oguirado/wender-agent@66fa8ca31937e99684bf638ef6ff4e62b080e823` | `wender/perceive/mark_node_join.py` | Exists (`line-content unverifiable-inline`) | `19db6c4cb74bf8eeae2354aad485cfc2d61a6624` |

Donor `X3`/`X4`/`X8`/`X9`/`X10` metric numbers quoted by `M01–M04` are **not** re-verified as `[MEASURED]` here (JSON bodies cannot be read inline from private repos in this environment).

---

## 2. Per-report verification (`Standpoint@dc6694e09a05b086254a324112ab27cf0ecddf09`)

### `M01` — `temporal-change-detection.md` (`gt-muscle-1218-M01`, `discussion:126#discussioncomment-20515386`)
- **Citation check:** `24/25` Standpoint refs in-bounds; **1 OOB** (`MAP.md:1-156`, file has `155` lines — trailing-newline off-by-1). **1 minor shift:** `RASTER_CLICK_RADIUS` is at `[CITED] src/authority.rs:8916@dc6694e09a05b086254a324112ab27cf0ecddf09` (`const RASTER_CLICK_RADIUS: usize = 48;`), cited as `8915`.
- **Semantic spot-checks (verified):**
  - `bindings/src/grounding.rs:118` calls `.describe(None)?` (`previous = None`).
  - `standpoint/computer_use.py:436,1202` both call `frame.describe()` with no `previous`.
  - `src/vision.rs:918-936` collapses differing RGB pixels into one tight AABB (`Region`).
  - `src/authority.rs:12604-12609` breaks out on `a.kind == "click_at" && b.owned_browser.is_some() && readback.is_none()`.
  - `src/authority.rs:11444-11447` skips pixels with `abs_diff >= RASTER_CLICK_RADIUS` (`48` px).
- **Verdict review:** **Agree** that `WindowStreamBank`, `cu_describe`, and 8-frame latches are `fat`, and that perceptual tile deadbands + multi-island summaries are `muscle`. **Partial disagreement / caution:** `SurfaceTileHistory` must **not** replace `readback` at `src/authority.rs:12604` without a click-bound causal witness (timer/fade safety from `#56`/`MU5`).

### `M02` — `visual-memory.md` (`gt-muscle-1218-M02`, `discussion:123#discussioncomment-20516016`)
- **Citation check:** **54/54** Standpoint refs in-bounds; `0` missing files.
- **Verdict review:** **Agree.** Keeping any retrieved appearance strictly **advisory** (requiring live AI custody, a newly owned frame, unique `Template::find`, X11-grabbed `VisualGuard::recheck`, and independent settlement) matches Standpoint's invariants and `G0003` (`CachedLabelBatch` / `Grounding::committed` seams). Dropping BM25F, 4-band shards, Morton `track_key`, and a second hash-chained journal is the right `#61` call.

### `M03` — `visual-citations-claim-verification.md` (`gt-muscle-1218-M03`, `discussion:126#discussioncomment-20516015`)
- **Citation check:** **52/52** Standpoint refs in-bounds; `0` missing files.
- **Semantic spot-checks (verified):**
  - `standpoint/coordinator.py:3104-3105` passes `region_changed=region_changed and not (raster or filename_edit)`.
  - `standpoint/coordinator.py:3110-3115` only projects `ax_fallback` when `proof is not None and raster and self.kind == "program"`.
  - `contracts/control-v2.schema.json:673-676` enforces `additionalProperties: false` and `required: ["status"]` on `FailureResult.effect`.
- **Verdict review:** **Agree** that caller-supplied quotes and `FAIL -> CANNOT_SEE` demotion are `fat` for settlement, and that a host-derived diagnostic `effect.witness` closes `#103`'s observability gap without weakening proof. **Implementation note:** because `control-v2.schema.json:673-676` has `additionalProperties: false`, adding `effect.witness` requires a paired schema/parity update (cannot be silently emitted).

### `M04` — `capture-marks-ocr.md` (`gt-muscle-1218-M04`, `discussion:126#discussioncomment-20516431`)
- **Citation check:** **24/24** Standpoint refs in-bounds; `0` missing files.
- **Verdict review:** **Agree.** Standpoint's `x11::Witness`, `Binding::sample_frame`, frame-hashed Rust `Raster::marks` (`128`-cap), and strict 1-to-1 OCR join outperform the donor's tmpfs XWD polling, `VQARING1` rings, SoM badge PNGs, `24`-cap Python RLE marks, and tie-breaking `--psm 6` OCR join. Adapting consecutive-sample byte stability (`xfb.py::consistent_read`) strictly inside `Program` `GetImage` reads lacking a paint witness is minimal and safe.

---

## 3. Top 5 cross-report findings (for `#126` and architecture phase)

1. **All 4 audits converge on keeping Standpoint's settlement gates closed:** None recommend importing donor authority, scoring, or caller-supplied quotes into settlement; every worthwhile import is either **advisory** (`M02`), **diagnostic** (`M03`), **internal stability** (`M04`), or **bounded temporal summary** (`M01`).
2. **Diagnostic opacity is the highest-ROI non-invasive gap (`M03` + `G0007`):** Just as `coordinator.py` collapses 15 native codes into `STALE_FRAME` (`G0007`), `_settlement:3105` + `control-v2.schema.json:673-676` erase typed raster-delta evidence on unproved clicks (`M03`). Fixing both gives `#103`/`#126` full root-cause observability with zero proof relaxation.
3. **Browser canvas `click_at` needs causal attribution, not a looser gate (`M01` + `G0004`/`G0006`):** `src/authority.rs:12604-12609` blocks false settlements on inert timers/fades. Any `SurfaceTileHistory` or `HV034` clear-witness work should pair with click-bound attribution rather than deleting that guard.
4. **No duplicate work with `G0009`/`G0010`:** `M01–M04` cover the **visual/raster** lane; CDP `contenteditable` inventory (`G0009`, `src/cdp.rs:9680-9695`) and `fetch()`-only click network joins (`G0010`, `src/cdp.rs:7155-7186,8840-8894`) remain orthogonal and complementary.
5. **Re-anchor line numbers before patching `v0.0.33`:** Every `M01–M04` Standpoint citation targets `v0.0.30` (`dc6694e0`), which is 3 releases behind `v0.0.33` (`f904bd05`).

---

## 4. Separate drift note: `v0.0.30` (`dc6694e0`) → `v0.0.33` (`f904bd05e82e07e4853529e73930b02687e6cca3`)

- `ahead=3, behind=0`, **40 files changed** across `v0.0.30 → v0.0.33`:
  - `src/cdp.rs`: `+848/-115`
  - `src/authority.rs`: `+546/-108`
  - `src/run_grounding.rs`: `+408/-293`
  - `standpoint/coordinator.py`: `+428/-98`
  - `standpoint/observation.py`: `+89/-17`
  - `contracts/control-v2.schema.json`: `+87/-2`
- Do not copy `v0.0.30` line numbers directly into `v0.0.33` patch briefs without re-checking offsets (especially in `src/authority.rs`, `src/run_grounding.rs`, and `standpoint/coordinator.py`).

## State
- Complete second-reviewer verification (`[CITED]`). Donor file existence verified via GitHub MCP; donor line bodies noted as `unverifiable-inline` due to private-repo raw `404`. No `[MEASURED]` claims, no verdict, no repository mutations outside this append-only report.
