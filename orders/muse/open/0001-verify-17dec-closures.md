---
id: "0001"
created: "2026-12-17T22:45:00Z"
amended: "2026-12-18T00:10:00Z"
release: v0.0.28
commit: 3676a94d0e5338571666f67e0270f4dd61f5fb55
priority: P0
scope: "Second independent 3/3 verification of the 13 issues LV closed on 17 Dec"
issues: ["#70", "#48", "#47", "#83", "#84", "#77", "#82", "#88", "#35", "#45", "#74", "#75", "#78"]
expected_output: "One inbox/muse synthesis: table issue | arms | CONFIRMED/CONTRADICTED/N/A | runs | negative control | note; plus one issue-evidence document per CONTRADICTED issue"
lv_use: "LV reopens every CONTRADICTED issue, records the correction in #100 and tightens the replay that produced the bad closure"
status: done
done_note: "Completed by Muse on v0.0.28 (inbox/muse/2026-12-18-v0028-ordenes-sintesis-r2.md); #75 CONTRADICTED and reopened by LV. Follow-ups are in orders 0004–0007 on v0.0.30."
---
**Second, independent verification of the 13 issues LV closed on 17 Dec.** The replays were done by Muse Ember 1.1 on the maintainers' x86_64 test host; each closing comment and its full evidence are in Discussion #100 (mirrored in `orders/muse/mirror/discussion-100.md`). The 17 Dec closures of #68, #41 and #11 were already found wrong and reopened. Your job is to find any others.

For each issue, on v0.0.28 at the commit above:
1. Read the issue thread and its #100 entry.
2. List **every arm**: the original report, later evidence comments, and the closure-pack row.
3. Replay every arm 3/3 in your VM, with a negative control (`RULES.md`).

**Verdict:** `CONFIRMED` (every arm passes), `CONTRADICTED` (an arm fails: include the evidence), or `N/A` (cannot run in your VM: say exactly why).

**Deliverables:** see `expected_output`; everything is published only through `inbox/muse/` and Issues, under Óscar's allows. Authorisation to install and run v0.0.28 at the commit above is Óscar's to give; this order does not imply it.
