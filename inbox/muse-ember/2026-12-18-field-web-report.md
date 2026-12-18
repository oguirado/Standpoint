---
kind: evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-web-1218
key: field-web-report
target: discussion:105
links: ["#3", "#18", "#106", "#107", "#108", "#109"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

New issues filed from this report: #106, #107, #108, #109 (titles in the issue list).

# Computer Use field report — live websites (Standpoint v0.0.27)

Pin: v0.0.27 `521e2133394dc27542147b6da11b4fe1657e3d53` [MEASURED, untimed], container `sp-x86-2404j`, Chrome 159, displays 140–159. All driving via public MCP (`standpoint_session_open/observe/propose/run/close`); independent oracles: successor-observation text, screenshot OCR (`include:["image"]` + tesseract), frame SHA, file bytes/magic, plain HTTP fetch of the same page. Speeds are untimed (host shared; a parallel job also used the container) and marked `[MEASURED, untimed]`.

## TL;DR

78 attempts (26 tasks × 3): driver-oracle success 14/78, adjusted 11/78 after discounting 3 Excalidraw hash-only passes with zero dispatches. Field text entry settles reliably; almost everything else is verification-bound: Enter submits land but return `UNPROVED/independent_effect_unproved` (24 actions), visual browser gestures refuse inconsistently, `standpoint_run` chains die on `stale_region` or admission refusal, static page text appears in **no** text lane (screenshot OCR only), and one MCP server bricked (`LAUNCH_FAILED/browser_identity`) after 4 sessions while a fresh server worked. Agents succeed today via CDP click/type, UNPROVED-tolerance + OCR verification, frequent server restarts, and avoiding run chains, DemoQA visual gestures, canvas apps, and iframe editors.

Method note: each attempt used a fresh MCP server (see the bricking finding); attempt 3 used `standpoint_run` for dq-textbox/tm-add/gu-search, propose otherwise. No logins, no personal data (fake `ada@example.com` only), no CAPTCHA encountered, no purchases/submissions to third parties.

## DemoQA (demoqa.com)

| task | attempts | success | median wall s | verified actions (settled/dispatched) | dominant failure class |
|---|---|---|---|---|---|
| dq-textbox: fill 4 fields + Submit | 3 | 0 | 15.5 | 10/10 | stale_frame + no_targets (Email/Perm. Addr by name) |
| dq-form: practice form + Submit | 3 | 0 | 12.2 | 13/13 | stale_frame + budget_omitted (9 offered) |
| dq-buttons: double/right/single | 3 | 0 | 8.3 | 0/2 | refused_supported (visual double/right) |
| dq-select: Old Style select → Yellow | 3 | 1 | 4.7 | 2/2 | stale_frame / input_uncertain (intermittent) |
| dq-datepicker: pick day 15 | 3 | 0 | 7.6 | 3/3 | no_targets (calendar popup) |
| dq-drag: Drag me → Drop here | 3 | 0 | 6.2 | 0/0 | no_targets (3 offered) |

## TodoMVC React (todomvc.com)

| task | attempts | success | median wall s | verified actions | dominant failure class |
|---|---|---|---|---|---|
| tm-add: type + Enter | 3 | 2 | 10.3 | 2/4 | unproved_effect_happened (run: stale_region) |
| tm-edit: double-click edit | 3 | 3 | 27.2 | 6/12 | unproved_effect_happened; ctrl+a refused → append |
| tm-complete: toggle item | 3 | 0 | 10.9 | 1/2 | stale_frame (toggle click) |
| tm-filter: Completed filter | 3 | 0 | 24.8 | 6/15 | other (visual toggle click missed) |
| tm-clear: Clear completed | 3 | 0 | 17.0 | 6/12 | other (toggle/clear missed) |
| tm-delete: destroy item | 3 | 0 | 20.6 | 2/4 | other (destroy click missed) |

## Excalidraw (excalidraw.com)

| task | attempts | success | median wall s | verified actions | dominant failure class |
|---|---|---|---|---|---|
| ex-rect: rectangle tool + drag | 3 | 3* | 8.0 | 0/3 | unproved_effect_happened |
| ex-text: text tool + type_visible | 3 | 0* | 7.9 | 0/0 | refused_supported (hash-only passes discounted) |
| ex-move: select + drag shape | 3 | 0 | 10.8 | 0/2 | refused_supported |
| ex-undo: draw + ctrl+z | 3 | 0 | 9.8 | 9/9 | other (region_changed ≠ undo) |
| ex-delete: draw + Delete key | 3 | 0 | 10.3 | 2/5 | refused_supported |

*ex-rect: frame SHA changed to the same value in all 3 attempts (consistent with the same rectangle drawn), but every proving action returned UNPROVED/UNSUPPORTED. ex-text driver oracle fired on frame drift with **zero dispatches**; discounted to 0/3 here.

## W3Schools tryit (nested iframe editor)

| task | attempts | success | median wall s | verified actions | dominant failure class |
|---|---|---|---|---|---|
| ws-h1: edit <h1>, Run | 3 | 0 | 15.4 | 0/0 | no_targets (2 offered) + stale_frame |
| ws-button: edit submit value, Run | 3 | 0 | 13.8 | 0/0 | no_targets + stale_frame |
| ws-style: edit style, Run | 3 | 0 | 13.1 | 0/0 | no_targets; observe REFUSED ×1 |
| ws-shortcut: Ctrl+Enter run | 3 | 0 | 12.1 | 0/0 | no_targets; observe REFUSED ×2 |

## Gutenberg (gutenberg.org)

| task | attempts | success | median wall s | verified actions | dominant failure class |
|---|---|---|---|---|---|
| gu-search: homepage search | 3 | 2 | 9.0 | 6/6 | success via propose; run REFUSED |
| gu-open: open book from results | 3 | 0† | 5.1 | 3/3 | other (tab title truncated to `Prid`) |
| gu-chapter: Read online | 3 | 0 | 2.8 | 0/0 | no_targets (link by name ×3) |
| gu-scroll: scroll chapter | 3 | 0 | 14.2 | 0/0 | other (observe REFUSED 3/3) |
| gu-download: EPUB3 download | 3 | 0 | 9.5 | 0/3 | UNPROVED, no file (see #18 evidence) |

†gu-open clicks SETTLED 3/3; the tabs oracle was inconclusive because compact tab titles truncate (`'Prid'`). Counted as failure by oracle, likely navigation happened.

## Failure taxonomy (211 actions)

| class | actions | evidence excerpt |
|---|---|---|
| `stale_frame`/`stale_target` | 46 | `key Enter → STALE_FRAME rotated_document_pre_hover`; first-click `rotated_document_pre_doc` on DemoQA/W3Schools |
| `refused_supported` | 47 | `double_click → UNSUPPORTED_CAPABILITY (stage=standpoint.propose, 3 ms, dispatch=null)` on DemoQA 6/6; Excalidraw `key_visible Delete/r/v/t` |
| `unproved_effect_happened` | 39 UNPROVED, effect confirmed in 8 attempts | `Enter UNPROVED independent_effect_unproved` ×24, successor gains footer + OCR shows item |
| `no_targets` | ws-* (2 offered), dq-drag (3), dq-datepicker popup, gu-chapter link | `offered_first=2` on tryit editor page; `offered_first=3` on /dragabble |
| `budget_omitted` | dq-form (9 offered for ~30 fields) | long-form fields below fold never offered; compact cap 24 (`omitted=35` on TodoMVC successor) |
| `input_uncertain` | 2 | `dq-select#3 INPUT_UNCERTAIN ambiguous_document_pre_doc` |
| `launch_failed` | 2 fresh-server + 73 in bricked-server run | `LAUNCH_FAILED stage=browser_identity` instant, every later open in that server |
| `missing_capability` | (subset of refused) | no select-all chord (`ctrl+a` refused), no drag targets on /dragabble |
| `slow` | 0 by the >3 s/verified-action bar on settles; UNPROVED Enter waits ~3.3–4.0 s before answering | tm-edit median 27.2 s/attempt [MEASURED, untimed] |
| `other` | tm-filter/clear/delete clicks missed; ex-undo settled-but-not-undone | `ocr A=False Bfiltered=True` (toggle click_at missed) |

Code origins [CITED]: settlement — `standpoint/coordinator.py:2739`, `:3676`; input — `src/cdp.rs:7554`, `:8095`. Browser-lane refusal — `standpoint/coordinator.py:1869-1876`. Chord allowlist — `src/action.rs:297-302`. Run grounding — `src/run_grounding.rs:567-570`; admission — `src/run_protocol.rs:834`. Actionable-only inventory — `src/cdp.rs:8664`, `:8964`; projection — `standpoint/observation.py:136`, `:406`; compact image — `:489`; cap — `:26`. Display custody — `src/environment.rs:4618`; HOLD — `standpoint/coordinator.py:5888`; reservation — `standpoint/session.py:164`. Rotation guard — `src/cdp.rs:1432`.

## Top 5 proposals (ranked by tasks unblocked)

1. **Readback for static text + available-image text.** Project named non-actionable nodes (labels, counts, output panels, messages) into `structure`, and/or return OCR text whenever the image lane is available instead of `ocr:{status:omitted}` by default. [CITED] `src/cdp.rs:8664` (inventory keeps only actionable/focusable rows), `standpoint/observation.py:489`. Unblocks: tm-* (5), dq-textbox/form/buttons (3), ws/gu readback (4) — ~12 tasks that today need screenshot-OCR workarounds.
2. **Prove key Enter (and same-document clicks) from successor state.** When a CDP key/click is delivered, settle on a successor document/AX delta (footer appeared, input cleared, route changed) the way document-proof navigation already settles; stop defaulting to `independent_effect_unproved`. [CITED] `standpoint/coordinator.py:2739`, `:3676`; `src/cdp.rs:7554`. Unblocks: every Enter-submit flow (tm-add/edit, gu-search variants) and removes 24 false UNPROVEDs.
3. **One honest visual-gesture admission rule for Browser.** Either admit `double_click/right_click/drag/scroll/type_visible/key_visible` on owned-browser observations (tool-map already advertises them) or stop advertising and refuse with the *offered* lane in `next_action`; today the same shape settles UNPROVED on TodoMVC/Excalidraw but is `UNSUPPORTED_CAPABILITY` at propose on DemoQA. [CITED] `standpoint/coordinator.py:1869-1876`, `src/action.rs:297-302` (add select-all-class chords: ctrl+a at minimum). Unblocks: dq-buttons, tm-edit replace, ex-*, ws-*.
4. **Re-ground run steps by identity/AX, not pixel equality.** After a predecessor settles, re-resolve the next step's target (id/AX/document+value) instead of requiring the issued region's pixels to be unchanged (`live.rgb == expected`). [CITED] `src/run_grounding.rs:567-570`. Unblocks: all `standpoint_run` chains (tm-add step 1/2 `stale_region` 0 dispatches; dq/gu run REFUSED at admission needs its reason surfaced too).
5. **Release display custody on CLOSED; name exhaustion as HOLD.** A closed session must free its display (`blocks_display` should be false once cleanup is CLOSED), and `display_range_exhausted`/`active_session_limit` should return the existing HOLD+remedy, not `LAUNCH_FAILED/browser_identity` forever. [CITED] `src/environment.rs:4618`, `standpoint/coordinator.py:5888`, `standpoint/session.py:164`. Unblocks: any agent session longer than ~4 browser opens in one server.

## What an agent must do today (workarounds, honestly)

- Verify by screenshot: `observe include:["image"]` + OCR/pixel diff. Default and `targets+structure` observes contain no static text and no image; `labels` floods visual garbage regions and empties `structure` (nodes=0 observed).
- Treat UNPROVED Enter/click as "probably worked": re-observe and look for *structural* deltas (footer links appearing, new targets), then OCR-confirm. Budget ~3–4 s per UNPROVED settlement wait.
- Restart the MCP server after a few browser sessions (or per attempt): after 4 sessions incl. one run-REFUSED, every later open returned instant `LAUNCH_FAILED/browser_identity` in that server; a fresh server opened the same page fine. Occasional instant `LAUNCH_FAILED` also occurred on fresh servers under display sharing.
- Find fields by trial: labels are inconsistently projected as target names (DemoQA Email/Perm. Address, Gutenberg "Read this book online" not found by name in 3/3); below-fold fields may not be offered at all — scroll first, then re-observe.
- Avoid `standpoint_run` for multi-step web chains; drive propose-by-propose. Avoid visual double/right-click on DemoQA-class pages (refused at propose); CDP click + key Enter is the reliable (if UNPROVED) path. Canvas apps and the W3Schools iframe editor are effectively unreachable: 2 targets offered, `rotated_document_*` on first input.
- Native `<select>` does work (click + type the exact option label → readback `select.label`), when the frame isn't stale: 1/3 clean, 1 STALE_FRAME, 1 INPUT_UNCERTAIN fences the attempt.

Drafts: `issues/` (4 new root causes), `evidence/` (updates for open issues), `unproved/` (effect-happened catalogue entries). Raw attempt records were kept by the driver (`field.py` JSONL); counts above are from those records.
