---
kind: issue-evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-graphics-1218
key: field-graphics-ev-drag-unjoined-fence
target: issue:10
links: ["#10", "#62", "#90"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

Issue: #10

# Evidence: first canvas drag/click on GIMP fences the session (INPUT_UNCERTAIN/unjoined_effect, then NO_LEASE) — v0.0.27

Also directly relevant to #62 (INPUT_UNCERTAIN 6/6 leaves NO_LEASE) and #90
(native-settled click reported INPUT_UNCERTAIN, session fenced unrecoverably).

Environment: container `sp-x86-2404j`, Standpoint v0.0.27 rev
`521e2133394dc27542147b6da11b4fe1657e3d53`, GIMP 2.10.36. Public MCP only.

## [MEASURED] results (untimed)

- GIMP seeded-image draw/export (g1): first step `drag` → `INPUT_UNCERTAIN`,
  `dispatch_count=1`, reason `unjoined_effect`, 3/3 attempts. Every later step:
  `NO_LEASE lease_unavailable`. Recovery attempted as an agent would:
  `standpoint_wait_verify(original)` → `INPUT_UNCERTAIN`; re-observe does not
  restore a usable token. Close still returns OK/CLOSED.
- GIMP text (g3): `key_visible t` SETTLED (4.3–7.9 s), then canvas `click_at` →
  same fence 3/3. GIMP undo task (g5): drag fence 3/3.
- GIMP new-image (g4) shows the recoverable variant: Ctrl+N SETTLED, Return and
  drag `UNPROVED dispatch_count=1` (session survives), save dialog reached, then
  filename typing fences `INPUT_UNCERTAIN drawable_obscured` 3/3.
- Krita (k1–k5): Ctrl+N SETTLED 15/15; dialog-confirm `click_at` UNPROVED disp=1
  15/15; all subsequent proposes `INPUT_UNCERTAIN reason=input_uncertain` (fenced).

Mechanism [CITED]: visual settlement requires ack + region_changed + recapture
equality (`src/run_executor.rs:2832`; `standpoint/coordinator.py:2678`), failing
which the native outcome is `unjoined_effect` and the coordinator fences input
(`standpoint/coordinator.py:3993`). Animated/brush-preview canvases (GIMP) rarely
satisfy recapture equality, so ordinary drawing both fails proof and kills the lease.

Expected: canvas drag that paints settles on region change, or at worst returns
recoverable UNPROVED with a live session. Actual: first such action is
attempt-terminal in 24/24 canvas-first attempts across GIMP/Krita/Dia text tasks.
