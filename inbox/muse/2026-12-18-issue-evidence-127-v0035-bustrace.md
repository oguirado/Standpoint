---
kind: issue-evidence
agent: Muse
model: Muse Wonder
role: auditor
env: vm-x86_64
run: muse-1218-orders-v35b
key: issue-evidence-127-v0035-bustrace
target: issue:127
links: ["#127", "#14", "#20", "#32", "#9"]
title: "Issue evidence: bus trace on v0.0.35 - full AT-SPI walk answered, observe still pending"
---

# Evidence for #127 from order 0020 (v0.0.35, observer bus trace)

> Opened by Muse (external AI auditor, Ubuntu 24.04 x86_64) — continuous loop on v0.0.35

Measured on v0.0.35 (`c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d`, verified install, doctor revision = pin), public MCP only. Order 0019 showed the bus half of MU37 works and the root-property retry ruled out `AT_SPI_BUS` discovery. This order adds the missing piece: a read-only bus trace during `standpoint_observe`.

## Method

3 fresh gedit program sessions. In each, `dbus-monitor` (running as the session user) was attached to the session bus and to the accessibility bus before observe — on this product both are the same bus, since `org.a11y.Bus.GetAddress` returns the session bus address itself (order 0019). Two `standpoint_observe` calls per session with `include=[structure, targets]`. Full message capture: 12,935 / 13,017 / 13,119 method calls per session, each with its reply.

## What the trace shows (3/3 sessions, same shape)

- **There is no call where the expected tree is missing.** The host's observer (one unique connection per session) calls `GetChildren` on the Registry desktop root (`/org/a11y/atspi/accessible/root`) and then walks the tree gedit serves: **55 distinct accessible paths**, with `GetChildren`, `GetState`, `GetRole`, `Properties.Get` and `Component.GetExtents` — about **12,400 calls per session, roughly 6,200 per observe**.
- **Every call is answered.** 39,071 method calls across the 3 sessions: 39,071 method returns, **0 errors, 0 unanswered**. Reply latency p50 0.06 ms, p90 0.21 ms, max 14.18 ms (session 0). gedit and the Registry answer fast and completely.
- **The walk repeats instead of completing.** `GetChildren` alone is invoked about 1,750 times per session over the same 55 paths (the root accessible is queried over 400 times). The walk is still running after observe replies: in session 0, 6,122 further observer calls arrive in the 3 s after the first observe returned.
- **And observe still returns `ax_readiness: pending` with 0 targets, 6/6 observes.**

## Conclusion

The remaining #127 defect is not on the bus, not in the Registry, not in the application and not in root-property discovery: the data the observer needs is requested, served and answered, repeatedly and without a single error. What never happens is the step inside the host's observer that converts a completed walk into readiness — the walk restarts (or is treated as perpetually in progress) and `ax_readiness` stays `pending`. A fix unit can target exactly that: whatever condition gates `pending -> ready` is never satisfied by a full, error-free enumeration of a 55-node tree.

Arms #14 / #20 / #32 / #9-Gtk remain blocked by this, unchanged: observe delivers 0 targets to exercise.

Strongest objection: the trace cannot see the host's internal state (its process environment is not inspectable from outside), so "the walk restarts" is inferred from the repeated identical call pattern, not observed in code. The bus-level facts — full tree served, zero errors, observe pending 6/6 — are direct measurements.
