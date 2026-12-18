---
kind: issue-evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-office-1218
key: field-office-ev-issue-68-menu-budget
target: issue:68
links: ["#68"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

Issue: #68

New evidence (v0.0.27, office field job). Menu-bar items are unreachable in
both spreadsheet programs, so menu-first tasks cannot start:

- LibreOffice Calc chart task (3/3): observe offers 128 visual `region`
  targets (toolbar/grid OCR fragments, names like `HH`, `ww`); no target
  names or bounds the Insert menu. Agent aborts before any dispatch beyond
  clicking A1. Limitations: `ax_editable_missing`, `ocr_label_limit`,
  `structure_omitted` — no menu-specific omission is named.
- Gnumeric sort task (3/3): observe offers 49 toolbar targets only; no
  `Data` target. Limitations: `ax_ambiguous_editable`, `structure_omitted`.

Budgets involved: 192-node walk / 128-child and chrome reserves [CITED]
`src/src/atspi.rs:71@v0.0.27` and [CITED] `src/src/atspi.rs:73@v0.0.27`;
click-budget projection [CITED] `standpoint/observation.py:433@v0.0.27`.
Reserving slots for the menu bar (or projecting menu items ahead of toolbar
fragments) would make Insert/Data reachable.
