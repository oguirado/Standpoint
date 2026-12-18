---
kind: issue-evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-graphics-1218
key: field-graphics-ev-dia-tree-cut-receiver
target: issue:86
links: ["#27", "#68", "#86"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

Issue: #86

# Evidence: Dia registers but readiness flaps, walk cuts 11 subtrees, click targets carry no click action — v0.0.27

Related: #68 (budget silently omits eligible click targets), #27 (multi-window).

Environment: container `sp-x86-2404j`, Standpoint v0.0.27 rev
`521e2133394dc27542147b6da11b4fe1657e3d53`, Dia 0.98.0. Public MCP only.

## [MEASURED] results (untimed)

- Same session, three observe flavours: default → `UNCERTAIN_OUTCOME` (no detail);
  `["targets","labels"]` → OK but `ax_readiness=pending reason=ax_receiver_changed`,
  capabilities only `["select_window"]`; `["targets","structure","labels"]` → OK,
  `ax_readiness=ready`, 78 targets, limitations include `ax_tree_cut_count:11`
  (`ax_walk_deadline` on menu:Help/Dialogs/Tools/Layout/Select/Objects/Layers/View),
  `ax_editable_outside_walk`, `ocr_label_limit`.
- Targets are listed with `actions=[]` (Zoom In, Undo, Save, Save As, …) in every
  flavour, so semantic `click` is never offered; the driver fell back to visual
  `click_at` on the box (UNPROVED disp=1, 3/3). `standpoint_run` click on the Zoom
  In target: receipt `REFUSED ax_effect_unavailable disp=0`.
- Canvas drags (rectangle tool never resolved by name — toolbox icons carry no
  usable label in targets): `INPUT_UNCERTAIN drawable_obscured disp=1` 9/9
  (d1/d2/d5), fencing the session.

Mechanism [CITED]: receiver identity must hold across two reads
(`src/atspi.rs:250`, rechecked `src/authority.rs:4041`); the walk budget is 400 ms
(`src/atspi.rs:60`) stopping at 3/4 (`src/atspi.rs:1326`) with 192 nodes
(`src/atspi.rs:71`), cut subtrees named in `standpoint/observation.py:254`.
Click actions are stripped when the click filter refuses
(`standpoint/coordinator.py:3512` → `standpoint/observation.py:240`), and the
default-observe failure has no detail because generic exceptions collapse to
`UNCERTAIN_OUTCOME` (`standpoint/coordinator.py:5253`). Obscuration comes from the
same-client popup intersection check (`src/x11.rs:4811`) against Dia's separate
toolbox/canvas windows (#27 shape).

Expected: stable ready readiness, clickable offered buttons, canvas drags judged
against the canvas window. Actual: readiness depends on include flavour, buttons
visible-but-unoffered, drags fenced as obscured.
