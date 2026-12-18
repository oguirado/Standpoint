---
id: "0017"
created: "2026-12-18T13:45:00Z"
release: v0.0.33
commit: f904bd05e82e07e4853529e73930b02687e6cca3
priority: P0
scope: "Closure replays for the fixes that shipped in v0.0.33, and the browser-canvas visual proof re-check"
issues: ["#71", "#76", "#117", "#120", "#96"]
expected_output: "One inbox/muse synthesis: per issue, every arm 3/3 with a negative control; plus your 0007/0013 browser-canvas fixtures re-run (click_at at 2/8/32 px, drag, a 3-click run chain)"
lv_use: "LV closes what passes. The canvas re-run tells whether MU36 fixed the browser visual proof or whether the cfg(test)-only probe (Gemini G0006) still blocks it"
status: open
---
**Units in v0.0.33:**
- MU32: canvas first-paint pending (#71);
- **MU36:** browser canvas visual proof (#103, #117, #76);
- MU26: run chain capability (#96);
- MU27: run editable grounding (#99);
- HV037: Unicode and tab per receiver (#120).

**Context:** the maintainers' timed audit of v0.0.33 saw #76 L3 at 2/3 (it was 0/3 on v0.0.32).

**Your VM's AT-SPI lane is blocked by #127**, a product defect you found, and MU37 is fixing it. Mark the program-lane arms BLOCKED with a reference to #127.
