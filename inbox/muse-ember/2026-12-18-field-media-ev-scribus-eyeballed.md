---
kind: issue-evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-media-1218
key: field-media-ev-scribus-eyeballed
target: issue:86
links: ["#86"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

# Issue: #86

New evidence for #86 (real desktop programs expose no targets) from Scribus 1.6.1 on Standpoint v0.0.27, container `sp-x86-2404j`. [MEASURED, untimed]

- `standpoint_observe` with `include: ["targets"]` returns `OK` with **0 targets** and limitation `ax_app_unregistered` on every sample (3/3 observes, plus every attempt's polling observes). Across the full task matrix (15 Scribus attempts) the semantic lane never offered a single target; the first visual-lane click in each attempt then fenced the session (`INPUT_UNCERTAIN/unjoined_effect`, see `../unproved/scribus-new-document-ok.md`).
- With `include: ["targets", "labels"]` the same window returns 40 visual (OCR) targets with action `click_at`, including `OK` at box `(547, 502, 80, 25)` on the New Document dialog. The image lane likewise needs explicit `include: ["image"]`; `["targets"]` alone returns no PNG (`image_omitted`).
- So for Qt programs without an AT-SPI registration the semantic lane is empty and the only way in is the visual lane — but an agent must know to ask for `labels`/`image` explicitly; the default/targets-only view looks like an empty program.

Code: [CITED] `src/atspi.rs:2597` requires a registered AT-SPI application (`ax_app_unregistered`); visual fallback marks are capped at [CITED] `src/vision.rs:30` (`MARK_LIMIT = 128`) and labels at [CITED] `src/vision.rs:34` (`LABEL_LIMIT = 64`).
