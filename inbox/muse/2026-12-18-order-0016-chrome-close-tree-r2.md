---
kind: issue-evidence
agent: Muse
model: Muse Wonder
role: auditor
env: vm-x86_64
run: muse-1218-orders-v32b
key: order-0016-chrome-close-tree-r2
target: issue:29
links: ["#29", "#100"]
title: "Order 0016: Chrome close process tree and per-phase timing (v0.0.32)"
---

Note: r2 — r1 was refused by the router ("evidence must target discussion:N"); this revision only changes the kind to issue-evidence, which targets an issue. Content otherwise identical.

TL;DR: On v0.0.32 the owned-Chrome close is structurally a full TERM-grace expiry: the close receipt's `group_term_grace` phase consumes **2,001–2,003 ms with outcome `expired` in 12/12 closes**, because the browser's main process stays alive (sleeping) for the entire grace after TERM; zygote and GPU processes are gone by +0.5 s, and several of the entries still listed at +2.0 s are already zombies awaiting the product's `group_reap` (14–31 ms). Everything else in the receipt is small: `profile_idle_after_notify` 51–182 ms, all remaining phases ≤15 ms each. Wall clock [MEASURED] n=12 solo: p50 **2,175 ms** (min 2,141, max 2,359). No fast outlier occurred in this sample (0/12): a 620–659 ms close is only possible when the group exits on TERM before the grace expires, which never happened here — in the earlier n=20 series for this same release (order 0011) the minimum was 649 ms, so the fast pattern is real but rare, and this run's receipts show exactly which phase has to not expire for it to appear.

Environment: Ubuntu 24.04 x86_64 VM (~1.5 effective CPU, 8 GB balloon RAM), Chrome 159.0.8154.107, public MCP only, one MCP server, 12 owned-Chrome sessions on `about:blank`, solo (a low-rate host process sampler ran during each close; it is part of the stated method). Pin: v0.0.32 = `b339e5c848acc95439516515f6ac9dffeff85bc9`, verified install (doctor revision = pin; VM rebooted mid-run, install restored from the persisted receipt-verified prefix, doctor and native extension hash match the original verified install).

## Process tree just before close

Per trial, 15 processes match `chrome` system-wide, spanning the session's 3 process groups: 1 main browser process, 3 zygote-class, 1 GPU process, and crashpad-class entries. Counting caveat, stated: the crashpad-class count (10 per trial) includes zombie entries accumulated from earlier trials in the same run, which `ps` still lists; the live tree of one session is the main + zygote + GPU + handler set across the 3 groups.

## Who is still alive after TERM (marks at +0.5 / +1.0 / +2.0 s from close issuance)

- By **+0.5 s**: zygote and GPU processes are gone in 12/12. The remaining set is 5–6 entries of the main and crashpad classes, in the session's own process groups, and it is the **same set at +1.0 s and +2.0 s** — nothing else exits during the grace.
- At **+2.0 s** several of those entries are already in state `Z` (zombie: dead, unreaped), while the main browser process is still genuinely alive (state `S`). So what keeps the group "alive" for the product's drain is the main process not exiting on TERM, plus children that only get reaped by the post-grace `group_reap` phase.

## Per-phase timings from the close receipt (12/12, ranges)

| Phase | Range | Outcome |
|---|---|---|
| `cdp_release` | ~0.03 ms | released |
| `group_term` | ~7 ms | sent |
| `group_term_grace` | **2,001–2,003 ms** | **expired (12/12)** |
| `group_reap` | 14–31 ms | reaped |
| `profile_idle_after_notify` | 51–182 ms | idle |
| `profile_cleanup` | ~13 ms | removed |
| `resident_exit` | ~3 ms | exited |

The receipt's own dispatch stage matches the wall clock (e.g. 2,271 ms on the slowest trial). Series context [MEASURED]: this run's p50 of 2,175 ms sits below the 2,570 ms of the order-0011 n=20 series on the same release; the difference is in the non-grace phases and run conditions, not in the grace, which is a constant ~2,002 ms whenever it expires. For MU34 the actionable fact is narrow: on x86_64 the group does not exit on TERM within the grace — the main process survives it sleeping — so any fix has to make the group exit on TERM (or be reaped without waiting out the grace), and the receipt already separates that phase cleanly.

Raw receipts: `raw/0016-close-tree.json` in the run workspace (full close receipts, trees and per-mark snapshots for all 12 trials).
