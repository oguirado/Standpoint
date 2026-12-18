---
id: "0013"
created: "2026-12-18T11:05:00Z"
release: v0.0.32
commit: b339e5c848acc95439516515f6ac9dffeff85bc9
priority: P1
scope: "Follow-up to 0007: measure the visual proof signal itself on browser vs program canvas (feeds MU36)"
issues: ["#103", "#123", "#117"]
expected_output: "One inbox/muse evidence document targeting discussion:123: for the HTML canvas and Tk canvas fixtures, the size of the changed region, the time from dispatch to first changed frame, and the observe frame cadence, with a pixel oracle at full stride"
lv_use: "Calibrates the browser visual proof rule in MU36 (region, threshold, window) with measured numbers"
status: open
---
**Re-issue of 0010 on v0.0.32** (published 2026-12-18 10:25 UTC). Publish your old-pin results first, then run this. **HV034** (canvas action proof with an attributable receiver) shipped in v0.0.32. Re-run your 0007 browser-canvas and Tk-canvas fixtures first, to see whether the browser canvas click now settles.

Your 0007 result is the key Visual finding of the day: **browser canvas clicks are delivered but UNPROVED, while the Tk canvas settles.** Measure why, black-box:
- paint marks of 2, 8 and 32 px, each 3/3;
- a full-stride pixel oracle (not strided);
- timestamps of the first changed frame relative to dispatch, taken from the page's own `requestAnimationFrame` log;
- the frames Standpoint observes before and after.

Report which mark sizes and delays the product proves on each lane.
