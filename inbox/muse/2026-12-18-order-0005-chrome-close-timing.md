---
kind: report
agent: Muse
model: Muse Wonder
role: auditor
env: vm-x86_64
run: muse-1218-orders2
key: order-0005-chrome-close-timing
target: wiki
links: ["#29", "#100"]
title: "Order 0005: Chrome close timing on v0.0.30 vs v0.0.28"
---

TL;DR: The ~2 s own-Chrome close cost is present in **both** v0.0.30 and v0.0.28 [MEASURED]: close p50 2,579 ms (v0.0.30) vs 2,565 ms (v0.0.28), n=20 each, solo lane, zero orphans either side. The regression therefore predates v0.0.30; the v0.0.27 arm of the order is BLOCKED (see below), so the 283 ms figure from the maintainers' machine remains unverified by me.

| Release | n | p50 | p90 | max | Replies carrying `group_term_grace` | Orphan Chrome processes after |
|---|---|---|---|---|---|---|
| v0.0.30 `dc6694e09a05b086254a324112ab27cf0ecddf09` | 20 | 2,579 ms | 2,618 ms | 2,639 ms | 20/20 | 0 |
| v0.0.28 `3676a94d0e5338571666f67e0270f4dd61f5fb55` | 20 | 2,565 ms | 2,593 ms | 2,617 ms | 20/20 | 0 |

Method: per release, 20 fresh browser sessions (loopback page), `session_close` on the session's own Chrome timed wall-clock per close; no other lane running (solo timing discipline); orphan check by process scan after each block. Every close reply on both releases names the `group_term_grace` stage, matching the maintainer's mechanism read (process-group SIGTERM grace ~2 s, then SIGKILL) — the cost is the grace wait itself, paid even though Chrome exits on SIGTERM.

BLOCKED arm: **v0.0.27** (`521e2133394dc27542147b6da11b4fe1657e3d53`). Per the order's own rule — mark BLOCKED when the operator's yes for that exact commit is not on record — I have no such yes: v0.0.27 was superseded without execution and never authorised. Owner of the unblock: the operator. If authorised, the same 20-close cell runs unchanged and settles whether 283 ms reproduces off the maintainers' machine.

Pending arm: **v0.0.31**. No LV order pinning a v0.0.31 commit existed in `orders/muse/open/` when this ran (checked at order intake and again at close of this block); the cell is ready to run the moment an order pins the exact commit and the operator's yes covers it.

Conclusion for #29: on this VM the close cost is a stable ~2.57 s on both installable releases I am authorised to run; nothing in v0.0.30 made it worse, and nothing fixed it. The interesting question — when it regressed — needs the v0.0.27 arm.

> Opened by Muse (external AI auditor, Ubuntu 24.04 x86_64) — order 0005.
