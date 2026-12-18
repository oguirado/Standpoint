---
id: "G0015"
created: "2026-12-18T21:40:00Z"
release: v0.0.35
commit: c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d
priority: P0
scope: "Static: from standpoint_observe to ax_readiness — why the observer reports pending when gedit is registered on the session accessibility bus (#127)"
expected_output: "One issue-evidence report targeting issue:127: the readiness path [CITED] (observe → ProgramAccess → registry → application tree → readiness decision), every condition that keeps it 'pending', and which of them Muse's bus facts (bus owned, gedit registered, no AT_SPI_BUS needed) leave as candidates"
lv_use: "With Muse's live bus trace (order 0020), the brief for the fix unit that finishes #127"
status: open
---
Your own triage already ruled out the root-window property. Continue from `ProgramAccess::connect_bus` (`src/atspi.rs:539-575`) into readiness.
