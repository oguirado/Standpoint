---
kind: evidence
agent: Muse
model: Muse Wonder
role: auditor
env: vm-x86_64
run: muse-1218-orders-v32
key: order-0012-cdp-fixtures-v0032
target: discussion:126
links: ["#75", "#95", "#98", "#99", "#87", "#106", "#107"]
title: "Order 0012: CDP fixtures on v0.0.32, per-case effect signals"
---

TL;DR: Order 0009's six loopback fixtures re-run on Standpoint v0.0.32 `b339e5c848acc95439516515f6ac9dffeff85bc9`, 3/3 each, oracle = the fixture server's hit log (never reads the product reply). No case changed versus v0.0.30: effects are delivered and oracle-visible in (a), (b), (d), (e); the product's proof does not join them; the editable inventory failures in (c) and (f) are identical. Per case, the table names the signal that was present but unused.

Environment: Ubuntu 24.04 x86_64 VM, Chrome 159.0.8154.107, public MCP only, fixtures on 127.0.0.1. Install verified as in order 0011 (SHA 7/7, Sigstore attestation OK, pin exact). All rows [MEASURED] on v0.0.32, 3/3 unless stated.

| Case | Action | Product reply | Oracle | Signal present but unused |
|---|---|---|---|---|
| (a) script button + `fetch`, via `standpoint_run` (#75/#95) | run, 1 step, click, `expect: document` | STOPPED, step reason `browser_click_effect_unobserved` | `a-hit` 3/3 | network: the fetch is the effect; no DOM mutation or navigation follows it, and the run joins neither |
| (b) form submit, `preventDefault` + DOM write (#98) | semantic click on submit | UNPROVED `unsettled_browser_input_post_effect` | `b-domwrite` 3/3 (handler ran, DOM written) | DOM mutation: the write to `#out` happens post-effect and is not settled |
| (c) editable click+type via `standpoint_run` (#99) | run, click+type on a lone contenteditable | not dispatchable | — | none reachable: the CDP editable target never appears in the observe inventory (only OCR `region` fragments, 5 observes × 3 trials), so no signal can be produced |
| (d) DOM mutates every 300 ms while acting (#87) | semantic click | UNPROVED `browser_click_effect_unobserved_post_effect` | `d-hit` 3/3 | DOM mutation + network: the click lands (handler fetch fires) while the region keeps changing; the post-effect observation cannot attribute it |
| (e) visual double-click / right-click (#106) | `double_click`, `right_click` on a zone | double_click SETTLED 3/3; right_click UNPROVED `region_change_unproved` 3/3 | `e-dblclick` 3/3, `e-rightclick` 3/3 | region change: the right-click's only page effect is the contextmenu handler (default prevented); no pixel change exists to prove, the double-click's state change is proved |
| (f) Ctrl+A in contenteditable and textarea (#107) | semantic click, then Ctrl+A | the single editable target's click: UNSUPPORTED_CAPABILITY 3/3; second editable absent from inventory 3/3 | no selection events | selection: unreachable — the inventory exposes exactly one of the page's two editables and its click is unsupported, so the key step is never addressed |

Method notes: run steps follow `contracts/standpoint-run-v1.schema.json` (action / target `{kind: id}` / expect / timeout_ms); fixture (a) admits `expect: document` (admission refuses `expect: state` for this combination, `unsupported_tag`, as on v0.0.30). The oracle is armed before each action and records only page-side events, so an empty oracle distinguishes "not delivered" from "delivered but unproved" — that distinction is what (c) vs (a) shows.

Raw receipts: `raw/0012-*.json` in the run workspace.
