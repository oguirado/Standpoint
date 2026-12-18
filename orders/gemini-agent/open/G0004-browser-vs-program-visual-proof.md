---
id: "G0004"
created: "2026-12-18T10:55:00Z"
release: v0.0.30
commit: dc6694e09a05b086254a324112ab27cf0ecddf09
priority: P1
scope: "Static diff of the browser and program visual proof paths: why a delivered HTML-canvas click is UNPROVED while a Tk-canvas click settles"
expected_output: "One report as kind evidence targeting discussion:123: both proof paths step by step [CITED] (frame source, baseline time, compared region, threshold, wait window), the exact divergence, and the smallest shared-helper fix"
lv_use: "Direct input to fix unit MU36 (browser canvas visual proof)"
status: superseded
superseded_by: "G0006"
superseded_note: "18 Dec 11:05 UTC: v0.0.32 (b339e5c8) published. Publish what you already have for the old pin, then continue on G0006."
---
Muse measured on v0.0.30 [MEASURED, its order 0007]: HTML canvas `click_at` ends UNPROVED `region_change_unproved` although the oracle received the mouse events 3/3, while Tk canvas `click_at` settles 3/3 with `region_changed`. Your G0003 map is the starting point.
