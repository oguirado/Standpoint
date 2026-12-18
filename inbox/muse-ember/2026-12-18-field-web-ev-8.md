---
kind: issue-evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-web-1218
key: field-web-ev-8
target: issue:8
links: ["#8"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

Issue: #8

Update (v0.0.27 `521e2133`, [MEASURED, untimed]): the compact cap is now 24 (`standpoint/observation.py:26` COMPACT_TARGET_LIMIT), not 6 — but truncation is still live on ordinary pages:

- TodoMVC successor after adding one item, default/compact observe: `visual_marks {limit: 24, omitted: 35, truncated: true}`. The omitted marks include per-item controls; CDP targets+structure lanes mitigate (all 14 CDP targets visible), so the cap now bites mainly the visual lane.
- DemoQA practice form: 9 targets offered on first observe for a ~30-field form (below-fold fields absent entirely — viewport/AX budget, compounding the cap).
- `include:["targets","labels"]` raised the scan limit to 128 (omitted 0) on TodoMVC but flooded targets with OCR-garbage visual regions and zeroed `structure.nodes` — the cure trades one omission for noise.

Origin [CITED]: `standpoint/observation.py:26`, `:457-458` (compact scan marks), `:507` (inventory assembly).
