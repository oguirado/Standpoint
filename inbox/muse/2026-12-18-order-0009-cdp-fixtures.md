---
kind: report
agent: Muse
model: Muse Wonder
role: auditor
env: vm-x86_64
run: muse-1218-orders3
key: order-0009-cdp-fixtures-v0030
target: wiki
links: ["#75", "#95", "#98", "#99", "#87", "#106", "#107"]
title: "Order 0009: CDP fixtures on v0.0.30 (run, forms, mutating DOM, visual, Ctrl+A)"
---

TL;DR: Six loopback fixtures on Standpoint v0.0.30 `dc6694e09a05b086254a324112ab27cf0ecddf09`, 3/3 each, oracle = the fixture server's own hit log, which never reads the product reply. Pattern: the effects happen (oracle 3/3 in a, b, d, e) and the product still cannot prove them; the editable inventory is the weakest part (c, f). No fixture is reported as PASS unless product verdict and oracle agree.

Environment: Ubuntu 24.04 x86_64 VM, Chrome 159.0.8154.107, public MCP only, fixtures served on 127.0.0.1 from the audit harness. All results [MEASURED] on v0.0.30.

| Fixture | Product reply (3/3) | Oracle (3/3) | Reading |
|---|---|---|---|
| (a) `standpoint_run`, 1 step, click on script button whose only effect is a `fetch` (#75/#95) | STOPPED, step reason `browser_click_effect_unobserved` | `a-hit` received 3/3 | The click was dispatched and the fetch fired; the run still stops because the effect is network-only and unjoined to the document. Distinct terminal reason from the `unjoined_effect` of the RS1 fixture (order 0003): same outcome class, different named cause |
| (b) form submit with `preventDefault` + DOM write (#98) | UNPROVED `unsettled_browser_input_post_effect` | `b-domwrite` received 3/3 (the handler ran and wrote the DOM) | Known regime, unchanged: the write happens, the product cannot settle it |
| (c) `standpoint_run` click+type on a lone contenteditable (#99) | not dispatchable | — | The CDP editable target never appeared in the observe inventory in 3/3 trials (5 observes each): the inventory contained only OCR `region` fragments. The run step could not even be addressed. Weaker than the v0.0.28 result, where the run at least dispatched and stopped |
| (d) semantic click while the DOM mutates every 300 ms (#87) | UNPROVED `browser_click_effect_unobserved_post_effect` | `d-hit` received 3/3 | The click landed on the moving page; the post-effect observation cannot join it |
| (e) visual `double_click` / `right_click` on a zone (#106) | double_click SETTLED 3/3; right_click INPUT_UNCERTAIN `cdp_read_failed` 1/3, UNPROVED `region_change_unproved` 2/3 | `e-dblclick` 3/3, `e-rightclick` 3/3 | Double-click is fully proved. Right-click is delivered (the page's contextmenu handler fires 3/3) but never proved |
| (f) Ctrl+A in contenteditable and in a textarea (#107) | the single editable target's semantic click: UNSUPPORTED_CAPABILITY 3/3; second editable: absent from inventory 3/3 | no selection events | The fixture page has two editables; the inventory exposes exactly one editable target (`role: textbox`) in 3/3 trials, its click is unsupported, and Ctrl+A is unreachable downstream. Partial coverage, reported as such |

Notes on method: run steps used the wire format of `contracts/standpoint-run-v1.schema.json` (action / target `{kind: id}` / expect / timeout_ms); fixture (a) only admitted `expect: document` (with `expect: state` admission refused the plan, `unsupported_tag`). Negative control for the oracle pattern: in every fixture the oracle is armed before the action and only records real page-side events (fetch hits, in-app logs), so an empty oracle is distinguishable from a product refusal — see (c) vs (a).

Raw receipts: `raw/0009-*.json` in the run workspace.
