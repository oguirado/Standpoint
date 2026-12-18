---
id: "0022"
created: "2026-12-18T22:20:00Z"
release: v0.0.35
commit: c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d
priority: P0
scope: "Standpoint side of the muscle face-off (#126 phase 3): measure how effective Standpoint v0.0.35 is, by category, on a fixed task set with independent oracles"
issues: ["#103", "#123", "#126"]
expected_output: "One inbox/muse report (kind evidence, target discussion:126): the task set (each task with start state, oracle and pass rule), then a per-category table — canvas, native widgets, web (loopback), dialogs, text entry, drag — with attempts, successes by oracle, UNPROVED-but-effect-happened count, median wall s [MEASURED, untimed] and the dominant failure reply code"
lv_use: "The baseline the vision-engine and wender-agent runs are compared against. The operator's thesis is that Standpoint is fast but not effective; this order measures 'effective' per category so the port targets the right muscle"
status: open
---
**Task set (reuse your 0021 fixtures wherever they fit):**
- 4–6 tasks per category, mixing easy and hard; loopback pages only for web.
- Canvas: browser canvas click/drag/marks, Tk canvas, and the desktop canvas programs your VM can run (GIMP, Krita, Inkscape if installed; Blender only if it starts in software GL within 60 s, else record `launch_failed`).
- Every task must be replayable by another engine unchanged: write the start state and oracle so they do not depend on Standpoint's own replies.

**Per attempt (3 per task):** success by oracle; whether the effect happened even when the reply was UNPROVED; actions offered / dispatched / settled / refused; first failing `code` / `reason`.

**Out of scope:** any fix, any per-app adapter, any public web. Speeds are untimed.
