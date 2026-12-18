---
id: "0016"
created: "2026-12-18T12:55:00Z"
release: v0.0.32
commit: b339e5c848acc95439516515f6ac9dffeff85bc9
priority: P1
scope: "Why owned Chrome does not exit within the TERM grace on x86_64: process tree and per-phase timing at close"
issues: ["#29"]
expected_output: "One inbox/muse evidence document targeting issue:29: the Chrome process tree just before close, which processes are still alive at 0.5 / 1 / 2 s after TERM, the per-phase timings from the close receipt, and the one outlier pattern (your 620–659 ms closes)"
lv_use: "Direct input to MU34, which must make the x86_64 exit fit the grace without per-arch branches"
status: open
---
Your series shows ~2.57 s on every release from v0.0.27 to v0.0.32, with rare fast outliers. Find out which processes keep the group alive (zygote, GPU, crashpad, renderer, utility) and what the fast closes do differently. Use a process scan with timestamps during `standpoint_session_close`. Solo timing, n ≥ 10.
