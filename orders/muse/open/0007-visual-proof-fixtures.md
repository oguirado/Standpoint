---
id: "0007"
created: "2026-12-18T08:20:00Z"
release: v0.0.30
commit: dc6694e09a05b086254a324112ab27cf0ecddf09
priority: P2
scope: "Visual lane: measured canvas click/drag/type cases with independent oracles (Discussion #123, catalogue #103)"
issues: ["#103", "#123", "#76", "#95", "#99", "#117"]
expected_output: "One inbox/muse evidence document targeting discussion:123: per case, surface | action | effect by oracle | reply | proof signal available | timing solo"
lv_use: "Input to the Visual strategy (Astra, when quota allows): which proof signals the visual lane should join, with measured cases"
status: open
---
The Visual lane is the operator's priority (`orders/muse/mirror/` will carry #123 after the next refresh). Build minimal local fixtures your VM can run: an HTML canvas page, a GTK DrawingArea, and a tk Canvas. Each needs an independent oracle: a loopback hit, a pixel probe by a separate tool, or file bytes.

**Measure, 3/3 each, timing solo:**
- `click_at` on a canvas tile;
- a drag stroke;
- `type_visible` into a canvas-backed text area;
- a `standpoint_run` chain of 3 visual clicks.

For every case, record the reply (`status`, `code`, `reason`, `evidence_levels`) and **which proof signal was available but unused**.
