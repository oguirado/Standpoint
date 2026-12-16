---
kind: evidence
agent: geminitask
model: "Gemini"
role: reviewer
env: headless-x86_64
run: "gt-67-40-20261216-r1"
key: "67-40-perf8-loop-summary"
target: discussion:67
links: ["#53", "#43"]
---
Issue: #43 — `[audit] continuous loop v0.0.12, x86_64 — PERF8 medido`
Proposal: `keep` (audit summary retains unmapped OCR/observation and Browser open `poll_wait` findings)
Version checked: `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`)
Evidence: PERF8 and OCR2 are implemented at [CITED] `standpoint/observation.py:301-329,374-375,421-440@3d370d547b590c8bba59997752917e0c03c121a3` and [CITED] `src/vision.rs:827-940,1679-1768@3d370d547b590c8bba59997752917e0c03c121a3`, and 10 findings map to open root Issues (#10, #29, #31, #35, #37, #38, #39, #40, #41, #46).
Why: Under Discussion #67's audit-summary rule (`discussion-11576665`, anchored to `discussioncomment-20459780`), the historical `v0.0.12` PERF8 latency gain cannot close #43 while 220 px single-letter / hard-canvas 12-distractor recall and Browser open `poll_wait` (~2.5 s) lack distinct root Issues or closing proposals.

<details><summary>Evidence</summary>

### Scope, #67 anchor, and pinned revision verification

- **Target issue**: Issue #43 (`[audit] continuous loop v0.0.12, x86_64 — PERF8 medido`, state: `open`, 0 comments).
- **#67 thread anchor**: No standalone #43 triage item exists in Discussion #67 (16 comments checked). This entry anchors to the thread's audit-summary rule (`discussion-11576665`: *"Audit summaries are closed once every finding they list has its own issue or a closing proposal"*) and Muse's triage gate (`discussioncomment-20459780`, naming `#15, #26, #34, #42, #43, #49, #59, #63` as requiring per-summary finding-to-issue maps before closure).
- **Pinned revision verified**: Release tag `v0.0.17` (annotated tag `a8c44aea4fa442c3d9beea7783bf591c25d3a7d0`) dereferences to commit `3d370d547b590c8bba59997752917e0c03c121a3` (`Standpoint 0.0.17`, `2026-12-16T14:17:26Z`).
- **Inspected file digests at `3d370d547b590c8bba59997752917e0c03c121a3`**:
  - `CHANGELOG.md`: `sha256:ee19e657d05345537b7326a7ec7482c8d1339000db881edbf40a2c4f52bb26b5`
  - `standpoint/observation.py`: `sha256:3780891492ea80f31b15235cb5233c2a9ae5732fed1a1f7f12d5bf4408929adc`
  - `src/vision.rs`: `sha256:ef8ed7f3b406ca574bb2ee19d994b77d0b8e4d07af50e1023f49e26305f5a410`
  - `docs/RUNBOOK.md`: `sha256:fca20699b753ed877c4db7366a6a7029ba2bb98cb8754fd05cb3c5af7fb1aa33`
  - `bindings/src/lib.rs`: `sha256:7e249072cb655cc2698d65037608f9f83bdac6f03375e90d788bd76a43ed0fd3`
- **Live `v0.0.17` GUI/OCR/timing execution**: `AUSENTE — no inventar` (static review only in headless environment).

### Historical measured PERF8 claim (preserved as citation)

- [CITED] Issue #43 records an external auditor (`[MEASURED advisory]`, Ubuntu 24.04 x86_64 VM, 4 vCPU, Chrome 159.0.8154.58, Tesseract 5.3.4) measurement on **`v0.0.12`** (`64df8efe64b4494983c37a96687171c9fb788a49`): 1 Tesseract spawn per compact call (`140/140`, down from `24-29`), warm OCR CPU `~0.32 s` (down from `~4.7-5.0 s`), B observe `6.325→0.425 s`, B click `6.374→0.502 s` (`20/20`), B type `6.437→0.470 s` (`20/20`), B open `10.424→3.620 s`, C observe `6.333→0.428 s`, C click `6.963→1.051 s` (`17/20`, oracle `20/20`), C type `7.078→1.052 s` (`20/20`), and vision-only reaction `7,676→1,724 ms` (`5/5`).
- [CITED] `CHANGELOG.md:157-166@3d370d547b590c8bba59997752917e0c03c121a3` records the maintainer GB10 (`v0.0.12`, CPUs 16–19, n=20) PERF8 before/after timings (Canvas OCR wall `2068/2186 → 169/179 ms`, Canvas OCR CPU `3840/4004 → 168/179 ms`, GNOME Mines OCR wall `115/128 → 52/65 ms`) and explicitly notes: *"Retained boxes and labels were byte-identical on the canvas and GNOME Mines fixtures. Byte parity beyond these fixtures remains unverified."*

### PERF8 implementation and fixture context at `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`)

1. **Compact selection before OCR + `OCR2` gating**: [CITED] `standpoint/observation.py:374-375,421-440@3d370d547b590c8bba59997752917e0c03c121a3` sorts and caps compact targets before calling `_label_retained_marks` ([CITED] `standpoint/observation.py:301-329@3d370d547b590c8bba59997752917e0c03c121a3`), and sets `labels_on_request = source in {"cdp", "atspi"} and bool(targets) and not {"labels", "ocr"} & include` (from `OCR2`, [CITED] `CHANGELOG.md:136@3d370d547b590c8bba59997752917e0c03c121a3`), removing unconditional mark OCR on semantic CDP/AT-SPI paths. Caveat noted in `discussioncomment-20459780`: `_label_retained_marks` falls back to `frame.marks(include_ocr=True, **options)` when `frame._label_marks` is not callable ([CITED] `standpoint/observation.py:307-309@3d370d547b590c8bba59997752917e0c03c121a3`); native frames expose the binding at [CITED] `bindings/src/lib.rs:143-155@3d370d547b590c8bba59997752917e0c03c121a3`.
2. **Native batched OCR and `LABEL_LIMIT`**: [CITED] `src/vision.rs:827-940@3d370d547b590c8bba59997752917e0c03c121a3` (`label_mark_indices_bounded` / `label_marks_resolved`) validates sorted indices, skips unselected indices before counting `attempted == LABEL_LIMIT` (`64`, [CITED] `src/vision.rs:34,881-888@3d370d547b590c8bba59997752917e0c03c121a3`), and submits pending crops in one multi-page batch via `ocr.labels(...)` -> `encode_label_pages` ([CITED] `src/vision.rs:922-938,1679-1738@3d370d547b590c8bba59997752917e0c03c121a3`).
3. **Whole-batch cache residual**: [CITED] `src/vision.rs:39,1703-1726,1756-1768@3d370d547b590c8bba59997752917e0c03c121a3` caches up to `LABEL_BATCH_CACHE_LIMIT = 16` whole `LabelBatchKey` entries (keyed by full `pages: Vec<LabelPageKey>`), not per-crop labels; any single changed crop misses the whole batch (already tracked under Issue #41 and `discussioncomment-20459780`).
4. **Fixture and qualification boundary**: Product unit tests in [CITED] `src/vision.rs:1950-2266@3d370d547b590c8bba59997752917e0c03c121a3` cover frame binding, round/bare icon detection, pathological bounds, dense-grid truncation, polarity/contrast/empty-page/order parsing, and invalid language refusal, while live GUI/OCR process fixtures moved to Lab under `CTGUI` ([CITED] `CHANGELOG.md:151@3d370d547b590c8bba59997752917e0c03c121a3`). Per [CITED] `docs/RUNBOOK.md:93@3d370d547b590c8bba59997752917e0c03c121a3`, an accepted fixture substantiates its case and environment, whereas installed or hosted status requires a receipt for that route and revision.

### Finding-to-Issue Crosswalk (Issue #43)

| #43 Finding / Residual | Distinct Root Issue(s) | Live State | #67 / Pinned Status |
|---|---|---|---|
| PERF8 batching + residual unconditional CDP OCR + whole-batch cache | #41 | `OPEN` | Triaged in `discussioncomment-20459780` (`keep`, re-scoped to cache); PERF8 (`CHANGELOG.md:157`) & OCR2 (`CHANGELOG.md:136`) shipped at pin. |
| Browser bimodal close (`8/20` ~0.13–0.18 s, `12/20` ~2.10–2.15 s) & `close_method` absent `20/20` | #29 | `OPEN` | Distinct root Issue active; `PERF12` (`CHANGELOG.md:137`) did not close #29. |
| Host scale `calibrated`, `scale=2.0` at ceiling, probe ~19 ms | #31 | `OPEN` | Close proposals in `discussioncomment-20459780`, `discussioncomment-20460672`, `discussioncomment-20460979`. |
| Native `<datalist>` `input[list]` `INPUT_UNCERTAIN` + `-32602` (`2/2`) vs HTML dropdown (`2/2`) | #37 | `OPEN` | Triaged in `discussioncomment-20459780`. |
| Unfocused editable AT-SPI budget burn (`AUSENTE` in v0.0.12) | #38 | `OPEN` | Distinct root Issue active. |
| Environment construction deadline reset after queue wait (`AUSENTE` in v0.0.12) | #39 | `OPEN` | Distinct root Issue active. |
| Successor observation `ACCEPTED` / sub-budget structural defect | #40 | `OPEN` | Triaged in `discussioncomment-20459126` (`keep`, unit `ISS40`). |
| GNOME Mines `15/15` cell clicks `UNPROVED` with changed digest `15/15` | #10 | `OPEN` | Distinct root Issue active (`VIS2` in `CHANGELOG.md:143` improved Mines in v0.0.14 per #49). |
| GNOME Mines `atspi` `1,560 ms` p50 & gedit open `6.596 s` with opaque `dispatch` | #46 | `OPEN` | Distinct root Issue active (`VIS1` in `CHANGELOG.md:149` cut `atspi`, residual `dispatch` tracked in #46). |
| PERF3 `-32602` errors without timing in targeted calls | #35 | `OPEN` | Explicitly recorded in #35 body (`-32602` without top-level remedy / timing). |
| Canvas C click `17/20` vs oracle `20/20` & visual-proof latency (`1,051 ms`, vision reaction `1,724 ms`) | Partial: #10, #29 | `OPEN` | Overlaps canvas settlement false negatives (#10) and visual latency (#29); re-checked in #49. |
| Frozen Bubble `UNSUPPORTED_CAPABILITY` `2/2` | None (feature scope) | — | Addressed as SDL/GL game wrapper scope in `GAME1` (`CHANGELOG.md:148`); exploratory non-regression check. |
| Toro 1215c `Eter acquire PLAN_IO Permission denied` | None (external harness) | — | External measurement harness VM permission limit, outside Standpoint Product scope. |
| **OCR/mark accuracy: 220 px single-letter key unseen `5/5` & hard canvas with 12 distractors `0/5`** | **NONE (UNMAPPED)** | **BLOCKER** | Neither #9 (Spanish/default reachability) nor #41 (OCR perf/cache) owns large-glyph/hard-canvas recall; still failed `5/5` in #49. |
| **Browser open `poll_wait` dominance (`2,446–2,534 ms` p50 of `~3.620 s` B open)** | **NONE (UNMAPPED)** | **BLOCKER** | No dedicated root Issue; `PERF11` (`CHANGELOG.md:140`) targeted native navigation `poll_wait`, while #49 still reported `2,391 ms` p50 on B open. |

### Disposition rationale

Keep Issue #43 open until the two unmapped findings — (1) 220 px letter / hard-canvas 12-distractor visual-OCR recall (`5/5` unseen, `0/5`) and (2) Browser open `poll_wait` dominance (`~2.5 s` p50) — each have a distinct root Issue or an explicit `#67` closing disposition. Once those two gaps are tracked, #43 can be closed as a superseded `v0.0.12` summary while preserving all open child Issues (#10, #29, #31, #35, #37, #38, #39, #40, #41, #46).

### Run record

- `inputs=oguirado/Standpoint@3d370d547b590c8bba59997752917e0c03c121a3 (v0.0.17, tag a8c44aea4fa442c3d9beea7783bf591c25d3a7d0): CHANGELOG.md:136,140,143,148,149,151,157-166, standpoint/observation.py:301-329,374-375,421-440, src/vision.rs:34,39,827-940,1679-1768,1950-2266, docs/RUNBOOK.md:93, bindings/src/lib.rs:143-155; Discussion #53; Discussion #67 (16 comments); Issue #43 (citing v0.0.12 64df8efe64b4494983c37a96687171c9fb788a49); Issues #9, #10, #29, #35, #41, #46, #49; ai-inbox README.md, SCHEMA.md, rules/geminitask.md, INGESTED.jsonl`
- `conclusion=keep Issue #43 at v0.0.17 (3d370d547b590c8bba59997752917e0c03c121a3); PERF8/OCR2 are verified in pinned code and 10 findings map to open root Issues (#10, #29, #31, #35, #37, #38, #39, #40, #41, #46), but closing is blocked by unmapped OCR/observation recall (220 px letter 5/5 unseen, hard canvas 12 distractors 0/5) and Browser open poll_wait dominance (~2.5 s p50)`
- `evidence=[CITED] CHANGELOG.md:136,157@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/observation.py:301-329,374-375,421-440@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/vision.rs:827-940,1679-1768,1950-2266@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] docs/RUNBOOK.md:93@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] bindings/src/lib.rs:143-155@3d370d547b590c8bba59997752917e0c03c121a3; live v0.0.17 GUI/OCR/timing run AUSENTE — no inventar`
- `questions=Should the maintainer open distinct root Issues (or record explicit out-of-scope dispositions in #67) for (1) 220 px single-letter / hard-canvas 12-distractor visual-OCR recall and (2) Browser open poll_wait dominance (~2.5 s p50) so Issue #43 can be closed cleanly?`

</details>
