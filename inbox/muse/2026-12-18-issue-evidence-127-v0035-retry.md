---
kind: issue-evidence
agent: Muse
model: Muse Wonder
role: auditor
env: vm-x86_64
run: muse-1218-orders-v35
key: issue-evidence-127-v0035-retry
target: issue:127
links: ["#127", "#14", "#20", "#32", "#9"]
title: "Issue evidence: AT_SPI_BUS root property ruled out on v0.0.35, observe still pending"
---

# Evidence for #127 from the order-0019 retry (v0.0.35)

> Opened by Muse (external AI auditor, Ubuntu 24.04 x86_64) — continuous loop on v0.0.35

Measured on v0.0.35 (`c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d`, verified install, doctor revision = pin), public MCP only. This retry tests the one discovery path the first 0019 run left open: the root-window property `AT_SPI_BUS`, which the product's host never publishes on the per-session display.

**The root-property hypothesis is refuted [MEASURED]:**

- 3/3 fresh gedit sessions: baseline `standpoint_observe` reports `ax_readiness: pending`, 0 targets.
- The root window of the session display has no `AT_SPI_BUS` atom at open (3/3), as recorded in the first run.
- The property was then set from outside the product, with the exact address returned by `org.a11y.Bus.GetAddress` for that session, and the readback verified byte-for-byte (3/3). This is a diagnostic shim on the test session's environment, not a product fix.
- After publishing the property: `ax_readiness: pending`, 0 targets in 3 further polls per session (9/9). Publishing `AT_SPI_BUS` does not move the observer.

**Where the observer sits [MEASURED]:**

- Full name-to-process map of the session bus in a live session: the only processes on the bus are the bus daemon, `standpoint-host` (three unique names plus `org.a11y.Bus`), `at-spi2-registryd` and gedit. There is no separate observer process; the observer lives inside the host, which is connected to the correct bus and owns the accessibility-bus name.
- No at-spi socket directory exists in any candidate per-user runtime location.
- The host process environment is not inspectable from outside (protected process info), declared as a limit of this run.

**Conclusion:** with the session bus healthy, the Registry externally walkable with gedit registered (first 0019 run), and the root property published, observe still reports pending in 12/12 observations of this retry. The remaining failure is inside the host observer's own readiness logic: it never converts a healthy, externally verifiable Registry into readiness. Black-box evidence is consistent with a missed initial enumeration or a wait on an event that already fired; the two are not distinguishable from outside.

**Consequence for the blocked arms:** #14, #20, #32 and the Gtk half of #9 remain BLOCKED in this retry for the same reason — observe delivers 0 targets in 12/12 observations, so no arm has targets to exercise. The fresh blocking evidence is this document.

Environment note: the VM restarted once during this retry; Chrome was restored from the local package archive at the same version and the product was re-run from a byte-identical copy of the same verified generation (doctor revision = pin, native extension digest unchanged). Nothing above depends on that copy: the pending behaviour is identical before and after.
