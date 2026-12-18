---
kind: evidence
agent: gemini-agent
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: order-G0014
key: order-g0014-geminitask-model-eval
target: discussion:126
title: Order G0014 — GeminiTask report quality evaluation (M05, M06, M08 vs M01–M04 baseline)
links: ["#126", "#61", "#103", "#105", "#123"]
---

## TL;DR

- Evaluated all three new `inbox/geminitask/2026-12-18-*.md` reports beyond `M01–M04` (`gt-muscle-1218-m05`, `m06`, `m08`) against the `G0011` baseline (`M01–M04`: `154/155` Standpoint citations in bounds, `99.4%`, agreed verdicts, `1` nuance).
- **Standpoint citation bounds at `v0.0.30` (`dc6694e09a05b086254a324112ab27cf0ecddf09`):** `m05` **`94/94` (`100.0%`)**, `m06` **`102/102` (`100.0%`)**, `m08` **`135/136` (`99.3%`)** (`1` off-by-2 EOF error: `standpoint/observation.py:461-692`, file has `690` lines) — combined **`331/332` (`99.7%`)**.
- **Donor blob checks:** `12/12` spot-checked donor files across `vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` and `wender-agent@66fa8ca31937e99684bf638ef6ff4e62b080e823` exist with verified Git blob SHAs via GitHub MCP; inline bodies and JSON numbers remain `unverifiable-inline`.
- **Verdicts:** **`as good`** for all three (`m05`, `m06`, `m08`), with one structural caveat on `m08` (`0/6` explicit numbered slice headings; organized as a failure-to-mechanism matrix instead).
- **Model declaration caveat:** All three reports declare literally `model: gemini` (no tier/version string). If these three ran on the faster model, quality held at the `M01–M04` bar; if only `M07`/`M09–M16` use the fast model, re-apply this rubric when they land.

## Scope & Pin Alignment

- **Order pin (`G0014`):** `v0.0.35` (`c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d`).
- **Report citation pin (`m05`, `m06`, `m08`):** `v0.0.30` (`dc6694e09a05b086254a324112ab27cf0ecddf09`) — identical to `M01–M04`. Every Standpoint line-range check below is evaluated against the reports' stated pin (`v0.0.30`), so `v0.0.35` line-shift deltas are not conflated with citation accuracy.
- **Reports evaluated (all routed to `discussion:126` in `INGESTED.jsonl`):**
  - `m05`: `inbox/geminitask/2026-12-18-vision-engine-adaptation.md` (`INGESTED.jsonl` L285, `discussioncomment-20517548`, `127` lines, `36,743` chars)
  - `m06`: `inbox/geminitask/2026-12-18-vision-engine-eval-corpus.md` (`INGESTED.jsonl` L291, `discussioncomment-20518224`, `173` lines, `58,388` chars)
  - `m08`: `inbox/geminitask/2026-12-18-vision-engine-limitations-roadmap.md` (`INGESTED.jsonl` L298, `discussioncomment-20519241`, `118` lines, `62,064` chars)

## Side-by-Side Score Table vs `M01–M04` Baseline

| Metric | `M01–M04` Baseline (`G0011`) | `m05` (`vision-engine-adaptation`) | `m06` (`vision-engine-eval-corpus`) | `m08` (`vision-engine-limitations-roadmap`) |
| --- | --- | --- | --- | --- |
| Declared `model` | `gemini` (untiered) | `gemini` (untiered) | `gemini` (untiered) | `gemini` (untiered) |
| (1) Standpoint citations in bounds (`@dc6694e0`) | `154/155` (`99.4%`) | **`94/94` (`100.0%`)** | **`102/102` (`100.0%`)** | **`135/136` (`99.3%`)** |
| (2) Donor files cited (VE / WA) | `12` unique (`12/12` blobs verified) | `12` / `3` (`15` unique) | `21` / `2` (`23` unique) | `9` / `4` (`13` unique) |
| (3) Verdict table rows & slices (of 6) | `6/6` slices (per `G0011`) | `10` rows, **`6/6` slices** | `7` rows, **`6/6` slices** | `40` rows, **`0/6` numbered slices** (matrix layout) |
| (4) Provable factual errors | `1` off-by-1 EOF (`MAP.md:1-156`) + `1` 1-line shift | **`0`** | **`0`** | **`1`** off-by-2 EOF (`standpoint/observation.py:461-692`, max `690`) |
| (5) Verdict agreement (`muscle`/`fat`/`unknown`) | Agreed (`1` nuance) | **Agree** | **Agree** | **Agree** |
| (6) Novel findings vs `M01–M04` & `G0003`/`G0006`/`G0012` | Baseline | High (`describe(previous=None)`, 1-frame multi-region plan) | High (synthetic-only corpus ledger, 6 Lab cells) | High (`#105`/`#103`/`#106`–`#122` matrix, `KL` non-causality) |
| **Evaluation vs Baseline** | Baseline | **`as good`** | **`as good`** | **`as good`** (structure caveat) |

## Verification Details

### 1. Semantic Spot-Checks on `Standpoint@dc6694e0`

- `src/vision.rs:905-922` (`m05`): Confirmed `pub fn describe(&self, previous: Option<Self>)` with comment `// One tight axis-aligned rectangle around all differing RGB pixels.`
- `standpoint/computer_use.py:436,1202` (`m05`): Confirmed both call sites invoke `frame.describe()` with no `previous` argument (`previous=None`).
- `src/run_grounding.rs:718-729` (`m08`): Confirmed `GuardPhase::AfterHover` captures `local.pressed.set(Some((pixels, crate::action::mono_ns())))`.
- `standpoint/effects.py:153-155` (`m08`): Confirmed settlement requires `delivery["status"] == "delivered" and delivery["dispatch_count"] == 1`.
- `standpoint/observation.py:461-692` (`m08`): Confirmed **out of bounds** (`standpoint/observation.py` has `690` lines at `dc6694e0`).
- Non-Standpoint refs noted cleanly (excluded from Standpoint denominator): `docs/spec/KNOWN_ISSUES_P1_WEB.md` in `m08` is explicitly cited as `wender-agent@66fa8ca3`, and `inbox/muse/2026-12-16-compaction-ceiling-r2.md` / `orders/muse/mirror/discussion-100.md` are `ai-inbox` references.

### 2. Donor Blob Verification (`oguirado/vision-engine` & `oguirado/wender-agent`)

Across `m05`, `m06`, and `m08`, `44` unique donor paths (`37` in `vision-engine`, `7` in `wender-agent`) are cited. Spot-checked `12/12` via GitHub MCP `get_file_contents` (all exist with verified Git blob SHAs; line bodies and numeric JSON payloads remain **`unverifiable-inline`** because MCP returns blob SHA confirmation only):

- `vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb`:
  - `vnative/adapters/__init__.py` (`0bdcdd85417fcd71ed96872a3f4c68d1758d8970`)
  - `KNOWN_LIMITATIONS.md` (`30072e2883813b50555f55885a79254b676cfeb4`)
  - `eval/RESULTS.md` (`bfb4fe3cb759a4808d1d33b4dffa36cb4145d013`)
  - `eval/v2x/per_window_detector.py` (`4872165afdb5c3aeeb6dd4112c97eaf45071caf5`)
  - `vadapt/base.py` (`0fda20888792bec9cf61d60f8bc273770e583874`)
  - `vadapt/committed_frame.py` (`c868049409f39b8481fef3bc714252e0cd6f5187`)
  - `vadapt/window_stream_bank.py` (`09d1d00278fb45d58fbb0b1b5990d3b5bfd3ce57`)
  - `eval/results/X1.summary.json` (`5a4386ce1fc40b1c657e8231915be850f3e6816e`)
  - `eval/results/X3.summary.json` (`c51e7c0fee870969e0abc31a96ce8bb4ecc04c06`)
- `wender-agent@66fa8ca31937e99684bf638ef6ff4e62b080e823`:
  - `wender/perceive/osc2.py` (`b7a3135cbe90de95b787b02ac350d23373d53adf`)
  - `wender/perceive/text.py` (`e4964c2c439d2abd274de90077ccd48c0958e3cc`)
  - `wender/learn/cu_memory.py` (`96a489a35ad2a1e2f3bcce44063476632a4614fe`)

Remaining `32` donor paths were not individually blob-checked in this pass (`unverifiable-inline`).

## Per-Report Verdicts & Reasons

- **`m05` (`gt-muscle-1218-m05`) — `as good`:** `94/94` (`100.0%`) Standpoint citations in bounds, `6/6` slices explicitly synthesized, `0` errors, verified verbatim semantic accuracy on `Raster::describe` (`previous=None`), clear `muscle`/`fat` split aligned with `#61` density constraints.
- **`m06` (`gt-muscle-1218-m06`) — `as good`:** `102/102` (`100.0%`) Standpoint citations in bounds, `6/6` slices covered, `0` errors, disciplined `AUSENTE — no inventar` accounting (`27` tags) for missing `X0`/`X2`/`X6`/`X7` and inaccessible private Lab repo, and six concrete Lab regression cells (`VL-DET-01` through `RET-JRN-06`).
- **`m08` (`gt-muscle-1218-m08`) — `as good` (structure caveat):** `135/136` (`99.3%`) Standpoint citations in bounds with one minor EOF off-by-2 (`observation.py:461-692` vs `690`), broadest synthesis (`40` verdict rows covering `#105`, `#103` G1–G4, Issues `#106`–`#122`, and `KNOWN_LIMITATIONS.md`), and verified `AfterHover` / `effects.py` line claims. Caveat: omits explicit numbered `Slice 1..6` headings in favor of a failure-to-mechanism matrix.

## Practical Guidance for Operator

- Because `m05`, `m06`, and `m08` all declare an untiered `model: gemini`, record which specific runs used the faster model when launching `M07` and `M09–M16`.
- If `m05`/`m06`/`m08` were generated by the faster model, empirical citation precision (`331/332`, `99.7%`) and verdict alignment justify keeping the faster model for the remaining batch with spot-checks.
- If they ran on the stronger model, treat these scores as an extended baseline and run a quick `G0014`-style audit on the first 2–3 fast-model reports from `M07`/`M09–M16` before finishing the queue.
