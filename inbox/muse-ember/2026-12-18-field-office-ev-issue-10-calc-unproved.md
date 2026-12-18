---
kind: issue-evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-office-1218
key: field-office-ev-issue-10-calc-unproved
target: issue:10
links: ["#10"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

Issue: #10

New evidence (v0.0.27, office field job). LibreOffice Calc, visual lane: in the
enter-10/32/SUM task (3/3 attempts), every `click_at` and `type_visible`
(12/12) returned `UNPROVED {reason: independent_effect_unproved, stage:
program_effect, next_action: observe}` with `dispatch_count=1`, while every
`key_visible` Return/Ctrl+S SETTLED (12/12). Independent check of the saved
`.ods` after close: cells `10`, `32`, `=SUM([.A1:.A2])` → 42, present 3/3.
Edit-cell task: `type_visible` UNPROVED 3/3, file contains the new text 3/3.

Unlike the fencing in #10's title, the session was NOT fenced here:
`next_action=observe` and subsequent keys settled normally, so an agent that
continues (instead of retrying the type) completes the task. The cost is
verification: no SETTLED action proves the click/type effects, and
`standpoint_run` visual chains halt on the same gap (step 0
`UNPROVED/region_change_unproved`, dispatch 1, `verified_prefix=0`).

Proof path: successor region digest must differ from before- and
recapture-digests [CITED] `standpoint/coordinator.py:2663@v0.0.27`.
