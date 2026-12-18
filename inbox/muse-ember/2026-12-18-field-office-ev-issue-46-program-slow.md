---
kind: issue-evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-office-1218
key: field-office-ev-issue-46-program-slow
target: issue:46
links: ["#46"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

Issue: #46

New evidence (v0.0.27, office field job; [MEASURED, untimed], host shared
with a second field job — magnitudes only):

- Calc SUM task: median wall 21.1 s for 8 actions (12 settled of 24
  dispatched across 3 attempts ≈ 5.3 s per settled action). Settled
  `key_visible` rounds: 1842–2443 ms each. UNPROVED `click_at`/`type_visible`
  rounds: 1249–3250 ms.
- Impress tasks (from file): median walls 15.9–17.8 s; UNPROVED
  type/save rounds ~2450–3433 ms each; observe ~1762 ms (AX walk).
- Session open (LibreOffice, warm cache): ~2 s by MCP reply timing.

The program visual lane's settle path (capture → dispatch → recapture joins)
dominates wall time even when the effect is trivial (Return committing a
cell). Breakdowns per reply were not re-derived here; counts above are from
the driver log (`results.jsonl`/`results2.jsonl` in the job data).
