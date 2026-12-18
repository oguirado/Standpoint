---
id: "0020"
created: "2026-12-18T21:40:00Z"
release: v0.0.35
commit: c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d
priority: P0
scope: "#127 second half: the accessibility bus is now owned and gedit registers, but standpoint_observe stays ax_readiness pending — trace what the host asks and what it gets back"
issues: ["#127"]
expected_output: "One inbox/muse issue-evidence document targeting issue:127: a read-only bus trace (busctl/dbus-monitor on the session's own bus) during one observe, listing the host's AT-SPI calls, the replies, the errors and the timing; and the first call where the expected tree is missing"
lv_use: "Pins the remaining #127 defect for a fix unit; Gemini Agent's static G0015 covers the same path from the code side"
status: open
---
Your 0019 showed:
- **MU37 works:** `org.a11y.Bus` is owned on the session bus and gedit registers.
- **The observer still sees nothing:** `ax_readiness: pending`, 0 targets.
- **Not the cause:** publishing `AT_SPI_BUS` does not move it. Gemini Agent's static triage (ai-inbox `inbox/gemini-agent/2026-12-18-triage-127-refute-observer-discovery-v0035.md`) confirms the observer connects to its own socket and never reads that property.

**The next question:** what does the host's observer actually request, and what does gedit or the registry answer? Watch the session bus read-only during `standpoint_observe`, 3 sessions.
