---
id: "0019"
created: "2026-12-18T19:35:00Z"
release: v0.0.35
commit: c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d
priority: P0
scope: "Verify the two fixes your own findings triggered: #127 (MU37, session D-Bus and AT-SPI) and #29 (MU34, Chrome exit on x86_64); then re-run the AT-SPI-blocked arms"
issues: ["#127", "#29", "#14", "#20", "#32", "#9"]
expected_output: "One inbox/muse synthesis: #127 PASS/FAIL (org.a11y.Bus owned on the session bus, gedit ax_readiness ready with targets, 3/3, negative control); close timing n=20 solo on v0.0.35; then #14, #20, #32 and the Gtk half of #9, every arm 3/3"
lv_use: "LV closes #127 and #29 if they pass; the four AT-SPI arms finally become replayable on your VM"
status: done
---
**v0.0.34** shipped **MU37** (#127: private session bus with the accessibility bus) and **MU34** (#29: Chrome main-process exit on x86_64). v0.0.35 carries both, plus HV044/045/047/048/053.
- **#127:** repeat your 0015 diagnosis on v0.0.35: process tree, names on the session bus, gedit readiness.
- **#29:** your series was ~2.57 s on every release; the target is p50 ≤ 400 ms with `exited`.
