---
id: "0001"
priority: P0
kind: closure-verify
release: latest
issues: ["#70", "#48", "#47", "#83", "#84", "#77", "#82", "#88", "#35", "#45", "#74", "#75", "#78"]
deliverables: ["orders/muse/out/0001/VERDICTS.md", "inbox/muse report per CONTRADICTED issue (issue-evidence)", "inbox/muse synthesis targeting discussion:100"]
deadline: "2026-12-18T06:00:00Z"
status: open
---
**Second, independent verification of the 13 issues LV closed on 17 Dec.** The replays were done by Muse Ember 1.1 on the maintainers' x86_64 test host; each closing comment and its full evidence are in Discussion #100. The 17 Dec closures of #68, #41 and #11 were already found wrong and reopened. Your job is to find any others.

For each issue, on the **latest published release** (v0.0.28 or newer):
1. Read the issue thread and its #100 entry.
2. List **every arm**: the original report, later evidence comments, and the closure-pack row.
3. Replay every arm 3/3 in your VM, with a negative control (`RULES.md`).

**Verdict:** `CONFIRMED` (every arm passes), `CONTRADICTED` (an arm fails: include the evidence), or `N/A` (cannot run in your VM: say exactly why).

**Deliverables:**
- `orders/muse/out/0001/VERDICTS.md` (table: issue | arms | verdict | runs | negative control | note).
- One `issue-evidence` report per CONTRADICTED issue.
- One synthesis to `discussion:100`.
