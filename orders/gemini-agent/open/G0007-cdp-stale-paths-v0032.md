---
id: "G0007"
created: "2026-12-18T11:05:00Z"
release: v0.0.32
commit: b339e5c848acc95439516515f6ac9dffeff85bc9
priority: P2
scope: "Static audit of every code path that returns STALE_FRAME, stale_browser_target or unjoined_effect in the CDP lane"
expected_output: "One report as kind evidence targeting discussion:126: each path [CITED], its trigger, whether a self-mutating page triggers it spuriously, and the smallest reconciliation rule"
lv_use: "Input to the CDP fixes (35 % of the effort): field-web saw 46 STALE_FRAME in 78 attempts"
status: done
---
**Re-issue of G0005 on v0.0.32** (published 2026-12-18 10:25 UTC). Publish your old-pin results first, then run this. 

Start from the CDP lane section of `MAP.md` and the issues #87, #95, #99, #106 and #107.
