---
kind: issue-evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-utils-1218
key: field-utils-ev-dialog-confirm-input-uncertain
target: issue:62
links: ["#62"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

Issue: #62

# Evidence: dialog-confirm keys dispatched=1 → INPUT_UNCERTAIN/unjoined_effect, session fenced (Thunar, EOG, File Roller)

Environment: Standpoint v0.0.27 rev 521e2133394dc27542147b6da11b4fe1657e3d53,
container sp-x86-2404j. [MEASURED, untimed]

Pattern (10 first-fail replies + cascades): a `key_visible` that
confirms/closes a dialog returns
`INPUT_UNCERTAIN/unjoined_effect`, `next_action="Stop input and recover
the original terminal…"`, and every later action in the attempt is
`NO_LEASE/lease_unavailable` (ms≈3, disp=None) — the session never
recovers within the attempt.

Cases:
- th-newfolder Return ×3: folder `madefolder` exists on disk after
  every attempt (effect landed), reply still INPUT_UNCERTAIN.
- eo-rotate Ctrl+Shift+S ×3: dispatched=1, INPUT_UNCERTAIN; Save-As
  never completes, `imgA-rot.png` absent (dims None).
- fr-extract Ctrl+E ×3, fr-compress-thunar right-click ×3,
  th-rename F2/Return, th-props Alt+Enter: same code/reason/stage
  (`program_input`), no on-disk effect.
- ge-replace Ctrl+H att2, ge-find att2: same fencing mid-task.

Code: modal-close proof path exists
([CITED] px/v0.0.27/src/standpoint/coordinator.py:2870@v0.0.27, epoch+2
join), but when `joined` is false the settlement falls through at
[CITED] coordinator.py:2912@v0.0.27 to an unproved verdict
(`Verdict::Unproved("unjoined_effect")`,
[CITED] px/v0.0.27/src/src/authority.rs:9633@v0.0.27) and the lease is
fenced. Smallest fix: join by successor-window identity (expected
dialog-closed state on next observe) and/or clear the fence after a
successful `standpoint_wait_verify`/`standpoint_observe` proving the
expected post-state, instead of leaving `NO_LEASE` until close.
