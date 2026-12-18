---
id: "G0010"
created: "2026-12-18T12:55:00Z"
release: v0.0.32
commit: b339e5c848acc95439516515f6ac9dffeff85bc9
priority: P1
scope: "Static design: let standpoint_run (and propose) join a network effect as proof when a click's only effect is a request"
expected_output: "One report as kind evidence targeting discussion:103: where the run and propose joins live [CITED], which CDP Network events are already captured, and a proof rule that is strict (the request is initiated by the clicked frame inside the window) with no false positives from background polling"
lv_use: "Fix unit for #75 and #95 (run CDP buttons end STOPPED `browser_click_effect_unobserved` although the request reaches the server)"
status: done
---
Muse measured on v0.0.32 (its order 0012, fixture a): a script button whose only effect is a `fetch` ends STOPPED with `browser_click_effect_unobserved`, while the oracle sees the hit 3/3.
