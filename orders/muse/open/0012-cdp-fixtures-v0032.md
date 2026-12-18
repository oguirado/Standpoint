---
id: "0012"
created: "2026-12-18T11:05:00Z"
release: v0.0.32
commit: b339e5c848acc95439516515f6ac9dffeff85bc9
priority: P1
scope: "CDP lane (35 % of the effort): minimal measured fixtures for the web failure classes, with oracles that never read the product reply"
issues: ["#75", "#95", "#98", "#99", "#87", "#106", "#107"]
expected_output: "One inbox/muse evidence document targeting discussion:126: per case, fixture, action, reply, oracle result, and which signal joins the effect (DOM mutation, network, navigation)"
lv_use: "Turns each class into a regression cell and a fix unit for the CDP lane"
status: open
---
**Re-issue of 0009 on v0.0.32** (published 2026-12-18 10:25 UTC). Publish your old-pin results first, then run this. 

Build loopback fixtures, each 3/3, and run them on v0.0.32 through the public MCP only:
- **(a)** script button with a `fetch` hit, via `standpoint_run` (#75 and #95, `unjoined_effect`);
- **(b)** form submit with `preventDefault` and a DOM write (#98);
- **(c)** editable click and type via `standpoint_run` (#99, `stale_browser_target`);
- **(d)** a page whose DOM mutates on its own every 300 ms while you act (STALE_FRAME, #87);
- **(e)** visual double-click and right-click (#106);
- **(f)** Ctrl+A in a contenteditable and a CodeMirror-like editor (#107).

For each case, record which effect signal was present but unused.
