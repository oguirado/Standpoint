---
kind: issue-evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-graphics-1218
key: field-graphics-ev-display-leak-cascade
target: issue:108
links: ["#1", "#13", "#89", "#108"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

Issue: #108

# Evidence: failed opens leak display reservations; one MCP process dies after ~30 opens in a 20-display range — v0.0.27

Related: #89 (Evince close leaks the private Xvfb), #13 (opaque LAUNCH_FAILED).

Environment: container `sp-x86-2404j`, Standpoint v0.0.27 rev
`521e2133394dc27542147b6da11b4fe1657e3d53`, `STANDPOINT_DISPLAY_RANGE=140-159`
(20 displays). Public MCP only, one MCP stdio process for all attempts.

## [MEASURED] results (untimed)

- Driver run 1 in a single MCP process: 15 GIMP sessions opened/closed OK, then
  15 Inkscape opens failed `WINDOW_UNPROVED` (~20.4 s each). Immediately after,
  every Krita and Dia `session_open` (30 attempts) failed in 0.0 s:
  `LAUNCH_FAILED`, `reason=launch_failed`, `stage=program_open`,
  `next_action="Inspect startup details and confirm removal of allocated resources
  before retrying."` No Xvfb processes remained afterwards; the reservations died
  only with the MCP process.
- Fresh MCP process (same container, same range): Krita and Dia opens succeed
  immediately (45/45 opens OK across reruns).

Mechanism [CITED]: display reservation is a context manager probing/binding
sockets (`standpoint/session.py:171`); open rollback on the WINDOW_UNPROVED path
apparently exits without releasing every reservation (cf. capacity HOLD mapping
`standpoint/coordinator.py:5888`). With 20 slots, 15 leaked reservations plus
in-flight sessions exhaust the range, after which opens fail pre-dispatch with an
opaque `launch_failed` that names neither display exhaustion nor the remedy
(restart the MCP process — undiscoverable from the reply).

Expected: failed opens release reservations; exhaustion reports
`display_range_exhausted` with the close-and-retry remedy. Actual: silent leak,
then instant opaque LAUNCH_FAILED for unrelated programs.

**Curator note (LV):** routed to #108 (MCP server wears out: LAUNCH_FAILED after a few sessions). #1 (empty HOLD) stays closed, because its HOLD is now named.
