---
kind: issue-evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-utils-1218
key: field-utils-ev-bus-unproved-rerun
target: issue:13
links: ["#13"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

Issue: #13

# Evidence: rerun blocked LAUNCH_FAILED/bus_unproved 36/36 while probe driver opens fine (shared container churn)

Environment: Standpoint v0.0.27 rev 521e2133394dc27542147b6da11b4fe1657e3d53,
container sp-x86-2404j (concurrent `fg` job active in same container,
generations churning under /tmp/px27/boot and /tmp/px27/native).
[MEASURED, untimed]

During confirmation reruns this turn:
- Boot prefix (`boot/current` → gen-08bf23b5…): every
  `standpoint_session_open` → `LAUNCH_FAILED`, reason `bus_unproved`,
  stage `program_open`, ~0.3 s — probe 9/9 and field subset 24/24.
- Native prefix (`native/current` → gen-f9e81c47…): probe driver
  opened all 9 apps OK (observe shapes byte-identical to harvest,
  incl. fileroller-dir now `ax_modal_replacement` n=6), while the
  field driver still got `bus_unproved` 36/36 opens (th-newfolder,
  th-copy, ev-zoom, xt-echo ×3) with an identical open request shape.
- Capabilities/serverInfo stayed healthy throughout (rev above);
  no native fault detail beyond `bus_unproved` is exposed in the reply.

The 120-attempt harvest predates this churn and is unaffected, but the
episode shows launch failure diagnostics still cannot distinguish
stale generation, bus contention, and driver state from the reply
alone — an agent cannot self-recover except by guessing a different
prefix/display range. No processes were killed (foreign hosts left
alone, per sharing rules).
