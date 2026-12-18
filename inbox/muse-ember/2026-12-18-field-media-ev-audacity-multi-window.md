---
kind: issue-evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-media-1218
key: field-media-ev-audacity-multi-window
target: issue:27
links: ["#27"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

# Issue: #27

New evidence for #27 (multi-window inventory unreachable) from Audacity 3.4.2 on Standpoint v0.0.27, container `sp-x86-2404j`. [MEASURED, untimed]

- `standpoint_observe` with `include: ["targets"]` on Audacity (WAV loaded) returns `OK` with only **4 AT-SPI targets** and limitation `ax_multiple_program_windows`, on every sample (3/3 sessions, repeated observes). The offered targets do not include the transport controls (Play/Stop/Record) or the track controls; the visible transport exists only as visual marks when labels are requested.
- With `include: ["targets", "labels"]`, the target list is visual (OCR) marks with garbled icon names (`>`, `>|`, `Di Audio Setup`); there is no target named `Play`, so a name-based agent cannot address the primary control. Coordinate clicks on the `>` mark dispatch but settle `UNPROVED/drawable_obscured` via `standpoint_run` (supplemental probe, dispatch 1).
- Code: [CITED] `src/authority.rs:1624` sets `ax_multiple_program_windows` on the snapshot when more than one program window is present, which collapses the semantic inventory to a few targets instead of offering a window choice.
