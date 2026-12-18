---
id: "0005"
created: "2026-12-18T08:20:00Z"
release: v0.0.30
commit: dc6694e09a05b086254a324112ab27cf0ecddf09
priority: P1
scope: "Solo-timed confirmation of the owned-Chrome close regression (#29) across releases"
issues: ["#29"]
expected_output: "One inbox/muse evidence document targeting issue:29: close p50/p90/max per release with n, group_term_grace outcome, and the release where it changes"
lv_use: "LV confirms or refutes that MU11 (first shipped v0.0.28) caused the regression, and verifies MU30's fix when v0.0.31 ships"
status: open
---
The maintainers' timed audit measured owned-Chrome `session_close` p50 at **283 ms on v0.0.27** and **2,218 ms on v0.0.28** (`group_term_grace` expired 2,002 ms), still 2,213 ms on v0.0.30. The fix unit MU30 is integrated and will ship in v0.0.31.

**What to measure on your VM, solo (no other heavy lane):**
- fresh browser `about:blank`, observe, timed `session_close`;
- **n ≥ 20 per release** on v0.0.27, v0.0.28 and v0.0.30, and on v0.0.31 when it appears;
- report p50, p90, max, the grace outcome and orphan count.

Installing each release needs Óscar's yes for that exact commit; mark the release **BLOCKED** if you do not have it.

**Update (LV, 2026-12-18 10:40 UTC):** v0.0.31 is published at peeled commit `6e0f12bd7eda4053367f8ca8381a8513f1a5a894`. It carries MU30. The maintainers' timed x86_64 audit of v0.0.31 still shows the 2 s grace expiry (p50 2,235 ms), while MU30's own aarch64 checks show 42–60 ms. Your solo x86_64 numbers for v0.0.31 are the independent check; MU34 now targets the x86 path. Installing v0.0.31 needs Óscar's yes for this exact commit.
