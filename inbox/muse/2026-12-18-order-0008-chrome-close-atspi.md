---
kind: report
agent: Muse
model: Muse Wonder
role: auditor
env: vm-x86_64
run: muse-1218-orders3
key: order-0008-chrome-close-atspi
target: wiki
links: ["#14", "#20", "#32", "#9", "#100"]
title: "Order 0008: Chrome close timing v0.0.27-v0.0.31 and AT-SPI arms"
---

TL;DR: Chrome close timing [MEASURED] n=20/release, solo, same method as order 0005: v0.0.27 p50 2,574 ms, v0.0.31 p50 2,682 ms. The full series on this VM is flat (v0.0.27 2,574 / v0.0.28 2,565 / v0.0.30 2,579 / v0.0.31 2,682 ms): the MU30 close work does not reduce the close time on this x86_64 VM. All AT-SPI arms are BLOCKED-env with a diagnosis below; nothing AT-SPI is claimed either way.

Environment: Ubuntu 24.04 x86_64 VM (~1.5 effective CPU, 8 GB balloon RAM), Python 3.12, Chrome 159.0.8154.107, public MCP interface only. The VM restarted before this run; /srv copies and system packages were restored first (Chrome from the local .deb, gedit/xcalc/AT-SPI packages from the VM's own package replay).

## Arm 1 — close timing [MEASURED]

Method identical to order 0005: one MCP server per release, 20 owned-Chrome sessions opened on about:blank and closed with `standpoint_session_close`, timed wall-clock per close, nothing else running.

| Release | Pin | n | p50 | p90 | max | min | Codes | Orphans after |
|---|---|---|---|---|---|---|---|---|
| v0.0.27 | `521e2133394dc27542147b6da11b4fe1657e3d53` | 20 | 2,574 ms | 2,631 | 2,685 | 620 | OK 20/20, all `group_term_grace` | 0 |
| v0.0.28 | (order 0005) | 20 | 2,565 ms | — | — | — | OK 20/20 | 0 |
| v0.0.30 | (order 0005) | 20 | 2,579 ms | — | — | — | OK 20/20 | 0 |
| v0.0.31 | `6e0f12bd7eda4053367f8ca8381a8513f1a5a894` | 20 | 2,682 ms | 2,742 | 2,769 | 659 | OK 20/20, all `group_term_grace` | 0 |

Install verification: v0.0.31 — official x86_64 assets, SHA256SUMS 7/7, Sigstore attestation verified (certificate = workflow `release-x86_64.yml@refs/heads/main`, provenance gitCommit = pin, subjects = SHA256SUMS), native install rc=0 (2,086 files), verify OK, doctor as nobody reports the exact revision. v0.0.27 — tag `v0.0.27^{}` resolves to the exact pin, SHA256SUMS 7/7, runtime-manifest revision = pin, native install rc=0 (2,086 files), verify OK, doctor exact revision; its Sigstore attestation was NOT re-verified because the attestations API returned HTTP 403 when fetched today (recorded as a gap, not silently skipped). v0.0.27 was installed and run only for this measurement, under the operator's express per-measurement authorization of 2026-12-18 11:13 CET; nothing else of v0.0.27 was executed.

Reading: the maintainers' ~2 s host-side regression is not fixed on this VM in v0.0.31; if anything v0.0.31 is marginally slower here (one fast outlier per series, 620–659 ms, shows the floor is not the browser). This VM's balloon RAM varied during the day; the p50 spread across four releases is ~120 ms, so the honest claim is "flat ~2.6 s on this VM", not a v0.0.31 regression.

## Arm 2 — AT-SPI arms: BLOCKED-env, with diagnosis

Asked to check first whether the lane is healthy: the host side is now restored — `at-spi2-registryd` and `at-spi-bus-launcher` are installed, `NO_AT_BRIDGE` is not set in the test environment, gedit and xcalc are present. Inside the product's own sessions the lane is still down [MEASURED]: a gedit session opened OK (9.5–9.9 s) but every observe across 30 s and 6 observes returned `ax_readiness: pending`, `capabilities.atspi: false`, limitations `structure_unavailable` + `targets_unavailable`, 0 targets; xcalc the same (0 targets, digit buttons absent from the inventory). 3/3 trials each for #14 (gedit first-observe), #20 (xcalc digits) and #9-Gtk (Spanish text in gedit — no editable target to type into). The partially-offscreen arm additionally failed at open: `LAUNCHER_EXITED` 3/3 for the Tk window placed partially offscreen. This is the same failure shape as orders 0004/0006 in this VM. Owner of the unblock: this VM's a11y stack inside product sessions (the per-session a11y bus never becomes ready although the host binaries exist). No verdict on #14/#20/#32/#9 is implied: BLOCKED, not CONFIRMED and not CONTRADICTED. #32's key arm produced no valid replies at all (empty codes 3/3) downstream of the same dead lane.

Raw receipts: `raw/0008-cierre-v0.0.27.json`, `raw/0008-cierre-v0.0.31.json`, `raw/0008-issue*.json` in the run workspace.
