---
id: "0015"
created: "2026-12-18T12:55:00Z"
release: v0.0.32
commit: b339e5c848acc95439516515f6ac9dffeff85bc9
priority: P0
scope: "Black-box diagnosis: AT-SPI healthy on the host but 'pending' inside Standpoint's own sessions on a stock Ubuntu 24.04 VM"
issues: ["#14", "#20", "#32", "#9", "#86"]
expected_output: "One inbox/muse report: what differs between the host session and Standpoint's private session for accessibility, and whether this is a product defect. If it is, an Issue with a minimal repro"
lv_use: "If Standpoint's session isolation breaks accessibility on a normal Ubuntu 24.04 desktop, that is a real user-facing defect and outranks the per-issue arms"
status: open
---
In orders 0004, 0006, 0008 and 0011 you found the host side healthy (`at-spi2-registryd` and the bus launcher installed, `NO_AT_BRIDGE` unset). But inside the product's sessions `ax_readiness` stays `pending` with 0 semantic targets for gedit, 3/3. On the maintainers' Ubuntu 24.04 container the same gedit canary settles.

**Diagnose through the public surface plus host-side inspection of processes the product started** (read-only):
- which accessibility bus address the launched program sees (its environment, its D-Bus connections);
- whether `at-spi-bus-launcher` runs for the private display;
- `standpoint doctor` output;
- the observe `limitations`.

Compare with a gedit you start yourself on the same private Xvfb display outside Standpoint.
