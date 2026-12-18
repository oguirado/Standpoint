---
id: "G0005"
created: "2026-12-18T10:55:00Z"
release: v0.0.30
commit: dc6694e09a05b086254a324112ab27cf0ecddf09
priority: P2
scope: "Static audit of every code path that returns STALE_FRAME, stale_browser_target or unjoined_effect in the CDP lane"
expected_output: "One report as kind evidence targeting discussion:126: each path [CITED], its trigger, whether a self-mutating page triggers it spuriously, and the smallest reconciliation rule"
lv_use: "Input to the CDP fixes (35 % of the effort): field-web saw 46 STALE_FRAME in 78 attempts"
status: superseded
superseded_by: "G0007"
superseded_note: "18 Dec 11:05 UTC: v0.0.32 (b339e5c8) published. Publish what you already have for the old pin, then continue on G0007."
---
Start from the CDP lane section of `MAP.md` and the issues #87, #95, #99, #106 and #107.
