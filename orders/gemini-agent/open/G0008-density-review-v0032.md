---
id: "G0008"
created: "2026-12-18T11:05:00Z"
release: v0.0.32
commit: b339e5c848acc95439516515f6ac9dffeff85bc9
priority: P1
scope: "Static density review of the largest recent integrations, with concrete compaction proposals"
expected_output: "One inbox report as kind evidence targeting discussion:61: per hunk, what duplicates existing code, the smallest equivalent shape, and the estimated o200k saving, all [CITED] at the commit"
lv_use: "LV turns each proposal with a clear saving and no behaviour change into a densify (DZ) unit; Muse Ember audits equivalence"
status: open
---
**Re-issue of G0001 on v0.0.32** (published 2026-12-18 10:25 UTC). Publish your old-pin results first, then run this. Also include HV034 and HV035 if their product growth is above +1,000 o200k.

**The largest product growth of the last 36 hours** (o200k tokens of the unit's own diff, from the closure archive #100 and DV-9 receipts):

| Unit | Growth | Where |
|---|---|---|
| HV025 | +3,837 (r7 after one compaction; +6,091 at r6) | `standpoint/cli.py`: viewer supervisor, seat IPC, return retry |
| MU13 | +2,102 | one product file (`src/run_grounding.rs` region proof) |
| MU3 | +7,253 | 9 files (explicit-include visual lane) |

Find duplicated branches, repeated retry and teardown loops, near-identical handlers, and dead parameters. Propose the smallest equivalent code, behaviour-preserving, with the tests that pin it.
