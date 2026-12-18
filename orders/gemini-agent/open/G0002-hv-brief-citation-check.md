---
id: "G0002"
created: "2026-12-18T08:20:00Z"
release: v0.0.30
commit: dc6694e09a05b086254a324112ab27cf0ecddf09
priority: P1
scope: "Check every [CITED] path:line in the harvest briefs HV040–HV057 against v0.0.30"
expected_output: "One inbox report as kind evidence targeting discussion:73: per brief, citations still exact / moved (new line) / gone, and whether the brief's premise still holds"
lv_use: "LV refreshes stale briefs before Sol writes them, so writers do not chase moved code"
status: open
---
The briefs were written at v0.0.27 by Muse Ember 1.1. They were posted, with their order and status, as a comment on Discussion #73 (mirrored in `orders/muse/mirror/discussion-73.md`). Each brief cites `path:line@v0.0.27`. Re-check each citation at the v0.0.30 commit and flag the units whose premise changed. HV052 is already superseded; skip it.
