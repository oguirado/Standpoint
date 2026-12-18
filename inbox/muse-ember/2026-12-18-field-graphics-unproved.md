---
kind: evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-graphics-1218
key: field-graphics-unproved
target: discussion:103
links: []
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

# UNPROVED but happened: Dia Zoom In button (visual click_at on offered target box)

Surface: Dia 0.98.0, private Xvfb display, Standpoint v0.0.27 rev
`521e2133394dc27542147b6da11b4fe1657e3d53`. Task d4, 3/3 attempts [MEASURED, untimed].

Evidence the effect happened:
- Target `Zoom In` (button, atspi) is offered in every observe with
  `actions=[]`, so the semantic `click` is never offered; visual `click_at` on
  its box centre was used instead → UNPROVED `independent_effect_unproved`
  disp=1 3/3, session alive afterwards (re-observe OK, close OK/CLOSED).
- `standpoint_run` semantic click on the same target refused pre-dispatch:
  receipt `REFUSED ax_effect_unavailable disp=0` — the run lane agrees the
  target carries no executable effect, while a human clicking that button
  plainly zooms the canvas (the button is enabled and first in the toolbar).

Proof signal available but not joined: canvas region change after a disp=1
click on an enabled button; settlement requires the structured successor join
(`standpoint/coordinator.py:2641`, `_receiver_successor`) which the
actions-stripped target cannot supply (`standpoint/observation.py:240` via
`standpoint/coordinator.py:3512` click filter). Catalogue value: UNPROVED with
a live session — the agent can continue, but no graphics task in this job ever
reached a settled canvas action to build on it.
# UNPROVED but happened: GIMP New Image creation (Enter on Ctrl+N dialog)

Surface: GIMP 2.10.36, private Xvfb display, Standpoint v0.0.27 rev
`521e2133394dc27542147b6da11b4fe1657e3d53`. Task g4 (new image → brush drag →
Ctrl+S → save XCF), 3/3 attempts identical pattern [MEASURED, untimed].

Evidence the effect happened:
- `key_visible ctrl+n` → SETTLED disp=1 (dialog opened, 2.0–2.3 s).
- `key_visible Return` → UNPROVED `independent_effect_unproved` disp=1 (the
  dialog's default Create button; image creation is the visible outcome).
- Subsequent steps dispatched against the new image/canvas: brush `drag`
  UNPROVED disp=1, `ctrl+s` UNPROVED disp=1, dialog `ctrl+l` UNPROVED disp=1 —
  i.e. a Save dialog was reached and interacted with across all 3 attempts.
- Filename typing then fenced `INPUT_UNCERTAIN drawable_obscured` disp=1, so no
  XCF reached disk (independent check: file absent, 0 bytes). The fence, not the
  image creation, is what lost the artifact.

Proof signal available but not joined: the native visual witness observed a
changed full-frame region (dialog → canvas transition) with dispatch_count=1;
settlement still failed `independent_effect_unproved`
(`standpoint/coordinator.py:2678` recapture join; native stage `program_effect`).
A region-change + successor-frame join without recapture equality would have
proved it. Catalogue value: UNPROVED here is recoverable (session stayed alive
for 4 more dispatched steps) — the good variant of the fence family.
# UNPROVED but happened: Krita New Document confirmation (click_at on Create/OK)

Surface: Krita, private Xvfb display, Standpoint v0.0.27 rev
`521e2133394dc27542147b6da11b4fe1657e3d53`. Tasks k1–k5, 15/15 attempts
[MEASURED, untimed].

Evidence the effect happened:
- `key_visible ctrl+n` → SETTLED disp=1 15/15 (New Document dialog opened).
- Visual `click_at` on the dialog's confirm control → UNPROVED
  `independent_effect_unproved` disp=1 15/15.
- The next propose (brush drag) was answered `INPUT_UNCERTAIN
  reason=input_uncertain` with no dispatch — the session was fenced, consistent
  with the dialog having been dismissed (document created) and a successor that
  could not be joined. No .kra was saved (fence blocked Ctrl+S), so file-side
  proof was unreachable; evidence is dispatch + dialog-state transition +
  fencing signature, repeated 15/15.

Proof signal available but not joined: dialog-region change with disp=1 and a
live successor frame; the recapture-equality join
(`standpoint/coordinator.py:2678`) rejected it and the coordinator fenced input
(`standpoint/coordinator.py:3993`). Catalogue value: even a single button click
in a modal dialog is treated as attempt-terminal on Krita; agents must verify by
re-observe and expect fencing.
