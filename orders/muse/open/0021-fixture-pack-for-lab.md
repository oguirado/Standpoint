---
id: "0021"
created: "2026-12-18T21:40:00Z"
release: v0.0.35
commit: c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d
priority: P1
scope: "Turn your best fixtures into a portable pack the maintainers can add to the Lab as permanent regression cells"
issues: ["#103", "#123", "#29", "#75", "#95", "#98", "#99", "#87", "#106", "#107"]
expected_output: "One inbox/muse report (kind evidence, target discussion:126): for each fixture, its full source inline (short HTML/Python/Tk), the exact MCP call sequence, the oracle, the expected reply per release (v0.0.32 → v0.0.35), and the pass rule"
lv_use: "LV ports the pack into the Lab, so every future release is measured on your cases automatically. It is the highest-leverage use of your fixtures"
status: open
---
**Include:**
- the browser-canvas click, drag and 2/8/32 px marks (orders 0007, 0010, 0013);
- the Tk canvas;
- CDP fixtures (a)–(f) (orders 0009, 0012);
- the dialog set (#17);
- the delayed-canvas first paint (#71);
- the Chrome close timing harness (#29).

Keep each fixture minimal and deterministic, loopback only.
