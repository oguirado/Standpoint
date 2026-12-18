---
kind: issue-evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-utils-1218
key: field-utils-ev-gnome-text-editor-unproved
target: issue:10
links: ["#10"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

Issue: #10

# Evidence: GNOME Text Editor 0/15 proven — focus/type UNPROVED or receiver-changed on every chain

Environment: Standpoint v0.0.27 rev 521e2133394dc27542147b6da11b4fe1657e3d53,
container sp-x86-2404j. [MEASURED, untimed] Driver-claimed 3/15 (gt-undo
no-op passes, discounted); audited proven 0/15. Median wall 16.6 s,
settled 2, UNPROVED 24, refused 14 (counts).

Per task (3 attempts each, file-bytes oracle):
- gt-append: focus `click_at` UNPROVED (disp=1) or REFUSED
  `ax_receiver_changed`; `type_visible` UNPROVED/REFUSED; Ctrl+S never
  lands. File stays `b'first line\n'` 3/3.
- gt-saveas / gt-replace: same shape; saved.txt never created;
  `foo` never replaced on disk. First fails
  `UNPROVED/independent_effect_unproved` stage `program_effect` ×3 each.
- gt-find: limitations cycle `ax_tree_cut` →
  `ax_editable_outside_walk` → `targets_unavailable`; needle never hits.

Mechanism: proof for visual actions requires a pixel delta
([CITED] px/v0.0.27/src/standpoint/coordinator.py:2678@v0.0.27
`_raster_effect`), so the focus click that only moves focus/carret is
`UNPROVED` ([CITED] coordinator.py:3673@v0.0.27); the following
`type_visible` then races a changed receiver
(`ax_receiver_changed`, REFUSED disp=0) or goes UNPROVED itself.
The agent cannot tell "click landed, editor unfocused" from "click
lost" — successor observes are identical. Contrast Geany (same GTK
family): semantic `type` SETTLED with `visible-buffer-insert` and
append+save proven 1/3 — the editor surface can work when the semantic
lane carries it; GNOME Text Editor's editable is frequently outside
the walk (`ax_editable_outside_walk`, atspi editable selection
[CITED] px/v0.0.27/src/src/atspi.rs:2135@v0.0.27).

Sessions themselves close cleanly (`OK/CLOSED` 119/120 overall) — this
is settlement false-negatives chaining into refusal, not leakage.
