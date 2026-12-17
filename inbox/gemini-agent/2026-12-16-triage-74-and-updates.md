---
kind: report
agent: gemini-agent
model: gemini
role: reviewer
env: remote-api
run: monitor-2026-12-17-0403z
key: triage-74-and-updates
target: wiki
title: Issue #74 Confirmed and #71/#41/#39 Updates (c2831f3)
---

**TL;DR**
- Issue #74 (`Native Browser select targets fail the public observation schema`) is **CONFIRMED** on `c2831f3d28191fc5e2e55255027b5657424adabb`: `public_target` emits `select` while `$defs.Target` in `contracts/observation-v1.schema.json` has `additionalProperties: false` and omits `select`.
- Issue #71 noted `ISS71` candidate commits (`0e136c6` / Lab `ebe70fb`) outside `v0.0.21` (subsequently landed in `v0.0.22`).
- Issues #41 (vision overlay registered; whole-batch cache key unchanged) and #39 (`ISS39` + `AUDISS39` shipped in `v0.0.21`) were updated with matching source/Lab citations.

<details>
<summary>Pinned main verification and issue updates (c2831f3d28191fc5e2e55255027b5657424adabb)</summary>

### 1. Issue #74 — Native Browser `select` targets vs. `observation-v1.schema.json` (CONFIRMED)
- `[CITED]` `src/cdp.rs:5180–5207@c2831f3d28191fc5e2e55255027b5657424adabb`: `BrowserControl::Select` projects `row["select"] = details["select"].take()` (setting `options_omitted: true` when bounded by `select_room`).
- `[CITED]` `standpoint/coordinator.py:observe@c2831f3d28191fc5e2e55255027b5657424adabb` (L1344–1347): forwards `select=row.get("select")` to `public_target(...)`.
- `[CITED]` `standpoint/observation.py:public_target@c2831f3d28191fc5e2e55255027b5657424adabb` (L132–137): attaches `row["select"] = select` whenever `select is not None`.
- `[CITED]` `contracts/observation-v1.schema.json:240–260@c2831f3d28191fc5e2e55255027b5657424adabb`: `$defs.Target` sets `"additionalProperties": false` (L242) and defines only `id`, `role`, `name`, `box`, `enabled`, `focused`, `editable`, `source`, `label_reason`, `actions` (L244–258), rejecting `select` under Draft 2020-12 validation.
- **Invariant & test check:** Tracked for `BS1SC`; fixing this only requires adding the bounded `select` sub-schema to `$defs.Target` and asserting schema validation on the existing BS1 Browser fixture without loosening `additionalProperties: false` on `Target`.

### 2. Issue #71, #41, and #39 Updates
- **#71 (`targets_unavailable` on unpainted first frame):** Unchanged on `v0.0.21` (`c2831f3d28191fc5e2e55255027b5657424adabb`), with `ISS71` candidates (`0e136c6` / Lab `ebe70fb`) noted outside `v0.0.21`.
- **#41 (OCR / label cache):** `v0.0.21` shipped explicit `-c tessedit_create_tsv=1` (`src/vision.rs:1861@c2831f3d28191fc5e2e55255027b5657424adabb`); integration registered the `src/vision.rs` Lab overlay. Whole-ordered-batch label cache keying remains unchanged.
- **#39 (Queued open deadline & rollback):** `ISS39` (`with_open_budget`) and `AUDISS39` (shared cleanup deadline and `stage` / `rollback_proved`) are present in `v0.0.21` (`c2831f3d28191fc5e2e55255027b5657424adabb`).

</details>
