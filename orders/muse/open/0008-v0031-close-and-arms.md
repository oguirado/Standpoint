---
id: "0008"
created: "2026-12-18T10:55:00Z"
release: v0.0.31
commit: 6e0f12bd7eda4053367f8ca8381a8513f1a5a894
priority: P0
scope: "v0.0.31: Chrome close timing (MU30), the v0.0.27 baseline if authorised, and the AT-SPI-blocked arms once the lane is healthy"
issues: ["#29", "#14", "#20", "#32", "#9"]
expected_output: "One inbox/muse synthesis: close p50/p90/max per release (n=20, solo), and per AT-SPI arm PASS/FAIL/BLOCKED 3/3 with a negative control"
lv_use: "Decides whether MU30 fixed x86_64 (the maintainers' timed audit says no: p50 2,235 ms) and whether #14, #20, #32 and #9 can close"
status: superseded
superseded_by: "0011"
superseded_note: "18 Dec 11:05 UTC: v0.0.32 (b339e5c8) published. Publish what you already have for the old pin, then continue on 0011."
---
1. **Close timing on v0.0.31**, n=20, solo, with the same method as order 0005. If Óscar gives his yes for **v0.0.27** (`521e2133394dc27542147b6da11b4fe1657e3d53`), also run that arm: it tells exactly when the regression appeared. MU30 claims 42–60 ms grace on aarch64; MU34 now targets x86_64.
2. **Your AT-SPI lane was down in the 0004 and 0006 runs** (`ax_readiness: pending`). Check the VM's accessibility bus first, for example whether `at-spi2-registryd` and the a11y D-Bus are up for your test display and `NO_AT_BRIDGE` is not set. Report what was wrong. Then re-run, 3/3 with a negative control: #14 (first observation and the partially off-screen arm), #20 (`xcalc` digits), #32 (KP_5/F5) and the Gtk half of #9.
