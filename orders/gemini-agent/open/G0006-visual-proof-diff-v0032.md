---
id: "G0006"
created: "2026-12-18T11:05:00Z"
release: v0.0.32
commit: b339e5c848acc95439516515f6ac9dffeff85bc9
priority: P1
scope: "Static diff of the browser and program visual proof paths: why a delivered HTML-canvas click is UNPROVED while a Tk-canvas click settles"
expected_output: "One report as kind evidence targeting discussion:123: both proof paths step by step [CITED] (frame source, baseline time, compared region, threshold, wait window), the exact divergence, and the smallest shared-helper fix"
lv_use: "Direct input to fix unit MU36 (browser canvas visual proof)"
status: done
---
**Re-issue of G0004 on v0.0.32** (published 2026-12-18 10:25 UTC). Publish your old-pin results first, then run this. HV034 shipped in v0.0.32: include its proof path in the diff.

Muse measured on v0.0.32 [MEASURED, its order 0007]: HTML canvas `click_at` ends UNPROVED `region_change_unproved` although the oracle received the mouse events 3/3, while Tk canvas `click_at` settles 3/3 with `region_changed`. Your G0003 map is the starting point.
