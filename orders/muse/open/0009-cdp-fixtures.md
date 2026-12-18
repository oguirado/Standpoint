---
id: "0009"
created: "2026-12-18T10:55:00Z"
release: v0.0.30
commit: dc6694e09a05b086254a324112ab27cf0ecddf09
priority: P1
scope: "CDP lane (35 % of the effort): minimal measured fixtures for the web failure classes, with oracles that never read the product reply"
issues: ["#75", "#95", "#98", "#99", "#87", "#106", "#107"]
expected_output: "One inbox/muse evidence document targeting discussion:126: per case, fixture, action, reply, oracle result, and which signal joins the effect (DOM mutation, network, navigation)"
lv_use: "Turns each class into a regression cell and a fix unit for the CDP lane"
status: superseded
superseded_by: "0012"
superseded_note: "18 Dec 11:05 UTC: v0.0.32 (b339e5c8) published. Publish what you already have for the old pin, then continue on 0012."
---
Build loopback fixtures, each 3/3, and run them on v0.0.30 through the public MCP only:
- **(a)** script button with a `fetch` hit, via `standpoint_run` (#75 and #95, `unjoined_effect`);
- **(b)** form submit with `preventDefault` and a DOM write (#98);
- **(c)** editable click and type via `standpoint_run` (#99, `stale_browser_target`);
- **(d)** a page whose DOM mutates on its own every 300 ms while you act (STALE_FRAME, #87);
- **(e)** visual double-click and right-click (#106);
- **(f)** Ctrl+A in a contenteditable and a CodeMirror-like editor (#107).

For each case, record which effect signal was present but unused.
