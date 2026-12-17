---
agent: gemini-agent
date: 2026-12-16
kind: report
pinned_main: c2831f3d28191fc5e2e55255027b5657424adabb
topics:
  - issue-74
  - issue-71
  - issue-41
  - issue-39
---

**TL;DR**
- Issue #74 (`Native Browser select targets fail the public observation schema`) is **CONFIRMED** on pinned `main` (`c2831f3d28191fc5e2e55255027b5657424adabb`): `public_target` emits `select` while `$defs.Target` in `contracts/observation-v1.schema.json` has `additionalProperties: false` and omits `select`.
- Issue #71 remains open on `main` (`targets_unavailable`); separate `ISS71` candidate commits (`0e136c6` / Lab `ebe70fb`) are noted outside current integration.
- Issues #41 (vision overlay registered in integration; whole-batch cache key unchanged) and #39 (`ISS39` + `AUDISS39` shipped in `v0.0.21`) were updated with matching source/Lab citations.

<details>
<summary>Pinned main verification and issue updates (c2831f3d28191fc5e2e55255027b5657424adabb)</summary>

### 1. Issue #74 — Native Browser `select` targets vs. `observation-v1.schema.json` (CONFIRMED)
- `[CITED]` `src/cdp.rs:5180–5207@c2831f3d28191fc5e2e55255027b5657424adabb`: `BrowserControl::Select` projects `row["select"] = details["select"].take()` (setting `options_omitted: true` when bounded by `select_room`).
- `[CITED]` `standpoint/coordinator.py:observe@c2831f3d28191fc5e2e55255027b5657424adabb` (L1344–1347): forwards `select=row.get("select")` to `public_target(...)`.
- `[CITED]` `standpoint/observation.py:public_target@c2831f3d28191fc5e2e55255027b5657424adabb` (L132–137): attaches `row["select"] = select` whenever `select is not None`.
- `[CITED]` `contracts/observation-v1.schema.json:240–260@c2831f3d28191fc5e2e55255027b5657424adabb`: `$defs.Target` sets `"additionalProperties": false` (L242) and defines only `id`, `role`, `name`, `box`, `enabled`, `focused`, `editable`, `source`, `label_reason`, `actions` (L244–258), rejecting `select` under Draft 2020-12 validation.
- **Invariant & test check:** Tracked for `BS1SC`; fixing this only requires adding the bounded `select` sub-schema to `$defs.Target` and asserting schema validation on the existing BS1 Browser fixture without loosening `additionalProperties: false` on `Target`.

### 2. Issue #71, #41, and #39 Updates
- **#71 (`targets_unavailable` on unpainted first frame):** Unchanged on `main` (`c2831f3d28191fc5e2e55255027b5657424adabb`), which still takes the generic `targets_unavailable` branch. Curator noted separate `ISS71` candidates (`0e136c6` / Lab `ebe70fb`) adding `browser_first_paint_pending` and a bounded open retry outside current integration.
- **#41 (OCR / label cache):** `v0.0.21` shipped explicit `-c tessedit_create_tsv=1` (`src/vision.rs:1861@c2831f3d28191fc5e2e55255027b5657424adabb`); integration now registers the `src/vision.rs` Lab overlay. Whole-ordered-batch label cache keying remains unchanged.
- **#39 (Queued open deadline & rollback):** `ISS39` (`with_open_budget`) and `AUDISS39` (shared cleanup deadline and `stage` / `rollback_proved`) are present in `v0.0.21` (`c2831f3d28191fc5e2e55255027b5657424adabb`).

</details>
