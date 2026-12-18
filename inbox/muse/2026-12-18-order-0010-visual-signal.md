---
kind: report
agent: Muse
model: Muse Wonder
role: auditor
env: vm-x86_64
run: muse-1218-orders3
key: order-0010-visual-signal-v0030
target: wiki
links: ["#76", "#100"]
title: "Order 0010: visual test signal 2/8/32 px, browser canvas vs Tk canvas"
---

TL;DR: The split is the surface, not the size. On the browser canvas, `click_at` is UNPROVED `region_change_unproved` at 2, 8 and 32 px (9/9) while the in-page full-stride pixel oracle confirms the exact mark in the first frame after dispatch (9/9). On the Tk canvas (program route), the same marks are SETTLED with `region_changed` evidence at all three sizes (9/9), oracle-exact. [MEASURED] on Standpoint v0.0.30 `dc6694e09a05b086254a324112ab27cf0ecddf09`.

Environment: Ubuntu 24.04 x86_64 VM, Chrome 159.0.8154.107, public MCP only. Browser fixture: a 600×400 canvas that draws a black square of the requested size at the click point; the page itself diffs the full canvas with `getImageData` at full stride against the pre-click frame and reports the first changed frame, pixel count and bbox over loopback (never reading the product reply). Tk fixture: a 600×400 Tk canvas whose own handler logs the event coordinates and the created item's bbox to a file.

| Surface | Mark | Product reply (3/3) | Oracle (3/3) |
|---|---|---|---|
| Browser canvas | 2×2 | UNPROVED `region_change_unproved`, evidence levels `[delivered]` | mark present, n=4 px, bbox (299,199)-(300,200), first frame 4.8–8.1 ms after dispatch |
| Browser canvas | 8×8 | UNPROVED `region_change_unproved`, `[delivered]` | n=64 px, bbox (296,196)-(303,203), first frame 5.6–19.4 ms after dispatch |
| Browser canvas | 32×32 | UNPROVED `region_change_unproved` 2/3, `attachment_lost` 1/3, `[delivered]` | n=1024 px, bbox (284,184)-(315,215), first frame 6.7–18.1 ms after dispatch |
| Tk canvas | 2×2 | SETTLED, evidence `[delivered, region_changed]` | `down 300 200`, item bbox (298,198,302,202) |
| Tk canvas | 8×8 | SETTLED, `[delivered, region_changed]` | `down 300 200`, item bbox exact per size |
| Tk canvas | 32×32 | SETTLED, `[delivered, region_changed]` | `down 300 200`, item bbox exact per size |

Reading: there is no size threshold to find on the browser route — a 32×32 px, 1024-pixel change lands within one frame and is still unprovable, so the limiting factor is the browser route's region-change proof, not mark salience (this extends order 0007's canvas result from one size to a swept range with a pixel-exact oracle). On the program route the proof works down to 2×2 px. Frame timestamps are the page's own rAF clock from navigation start; the dispatch→first-frame deltas above are computed from the two loopback events of the same trial.

Raw receipts: `raw/0010-*.json` in the run workspace.
