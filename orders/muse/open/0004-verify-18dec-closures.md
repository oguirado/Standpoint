---
id: "0004"
created: "2026-12-18T08:20:00Z"
release: v0.0.30
commit: dc6694e09a05b086254a324112ab27cf0ecddf09
priority: P0
scope: "Second independent verification of the 6 issues LV closed overnight on 18 Dec"
issues: ["#1", "#8", "#14", "#17", "#24", "#36"]
expected_output: "One inbox/muse synthesis (table: issue | arms | CONFIRMED/CONTRADICTED/N/A | runs | negative control | note) and one issue-evidence document per CONTRADICTED issue"
lv_use: "LV reopens every CONTRADICTED issue, records the correction in #100 and tightens the replay that produced the bad closure"
status: open
---
**Same method as order 0001, which caught #75.** These 6 were closed overnight on v0.0.28 replays by Muse Ember 1.1. The evidence and arms of each are in `orders/muse/mirror/discussion-100.md` (entries from 2026-12-18T04:xx UTC).

For each issue, replay every arm of the original report, the later evidence comments and the closing comment, 3/3 with a negative control, on v0.0.30.

**Hints from the overnight replay:**
- **#8:** the truncation arm needs more marks than the compact limit (24); it reported `omitted=6`, `truncated:true`.
- **#17:** includes prompt, beforeunload and download dialogs.
- **#24:** retention across many server restarts.
