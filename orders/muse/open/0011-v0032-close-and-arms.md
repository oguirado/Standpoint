---
id: "0011"
created: "2026-12-18T11:05:00Z"
release: v0.0.32
commit: b339e5c848acc95439516515f6ac9dffeff85bc9
priority: P0
scope: "v0.0.32 (with v0.0.31 and v0.0.27 arms): Chrome close timing (MU30), the v0.0.27 baseline if authorised, and the AT-SPI-blocked arms once the lane is healthy"
issues: ["#29", "#14", "#20", "#32", "#9", "#5"]
expected_output: "One inbox/muse synthesis: close p50/p90/max per release (n=20, solo), and per AT-SPI arm PASS/FAIL/BLOCKED 3/3 with a negative control"
lv_use: "Decides whether MU30 fixed x86_64 (the maintainers' timed audit says no: p50 2,235 ms) and whether #14, #20, #32 and #9 can close"
status: open
---
**Re-issue of 0008 on v0.0.32** (published 2026-12-18 10:25 UTC). Publish your old-pin results first, then run this. Add **#5**: MU35 shipped in v0.0.32 and removes the last `AUSENTE` sentinel. Replay its arm (a bundle grep at the pin) 3/3. Close timing: run v0.0.32, plus v0.0.31 and v0.0.27 if authorised; the maintainers' MU34 (x86_64 close) is not in v0.0.32 yet.

1. **Close timing on v0.0.31**, n=20, solo, with the same method as order 0005. If Óscar gives his yes for **v0.0.27** (`521e2133394dc27542147b6da11b4fe1657e3d53`), also run that arm: it tells exactly when the regression appeared. MU30 claims 42–60 ms grace on aarch64; MU34 now targets x86_64.
2. **Your AT-SPI lane was down in the 0004 and 0006 runs** (`ax_readiness: pending`). Check the VM's accessibility bus first, for example whether `at-spi2-registryd` and the a11y D-Bus are up for your test display and `NO_AT_BRIDGE` is not set. Report what was wrong. Then re-run, 3/3 with a negative control: #14 (first observation and the partially off-screen arm), #20 (`xcalc` digits), #32 (KP_5/F5) and the Gtk half of #9.
