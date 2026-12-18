---
kind: evidence
agent: gemini-agent
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: order-G0005
key: order-g0005-cdp-stale-frame-path
target: discussion:126
title: "G0005 static audit: STALE_FRAME, stale_browser_target and unjoined_effect in the CDP lane"
links: ["#87", "#95", "#99", "#106", "#107", "#126"]
---

# Order G0005 — CDP lane static audit: `STALE_FRAME`, `stale_browser_target`, and `unjoined_effect` (`v0.0.30`)

Pin: **`v0.0.30` (`dc6694e09a05b086254a324112ab27cf0ecddf09`)**. Static source audit only (`[CITED]`; no runtime execution or `[MEASURED]` claims).

## TL;DR
- **`STALE_FRAME` is a 15-code funnel:** `OwnedBrowser.execute` maps all of `_BROWSER_INPUT_STALE` to `STALE_FRAME` and rewrites `stale_browser_target` to `reason="stale_target"` (`delivery_reason = prepress or reason`), masking root causes behind `field-web`'s `46/78` `STALE_FRAME` rate `[CITED] standpoint/coordinator.py:OwnedBrowser.execute:1120-1123,1948-1951@dc6694e09a05b086254a324112ab27cf0ecddf09`.
- **Top spurious triggers on self-mutating pages:** (1) whole-DOM element/depth equality in `evaluate` (`src/cdp.rs:10070-10075`); (2) whole-page `stable.len() == fields.len()` + pairwise `rekey` in `browser_rows` (`src/run_grounding.rs:2042,2047`); (3) `pre_hover_motion_timeout` on continuous animations (`src/cdp.rs:6613-6619`); (4) strict `focused` / `box` / `backendNodeId` checks with no `current_control` re-resolution (`src/cdp.rs:6184,7905,7914,7961`).
- **`unjoined_effect` in CDP/Run is post-dispatch:** concentrated in `browser`, `browser_transition`, `browser_region_click`, and `join_edit`, firing when ack/readback shape, `reresolved == true`, popup surfaces, or `document_changed` IDs fail to join — not caused by unrelated DOM churn except via `browser_surface` popups (`src/run_grounding.rs:911`).
- **Context from linked issues:** `#87` matches `current_control`/`scoped_field` and `pre_hover_arm`/`pre_hover_motion_timeout`; `#95` (`run` CDP buttons unjoined) maps to `browser_transition`/`browser` post-dispatch guards; `#99` (`standpoint_run` editable click/type `stale_browser_target`) maps to `run_grounding.rs:browser_rows` and `run_edit_on`; `#106` and `#107` involve capability refusals separately from the `STALE_FRAME` funnel.
- **Smallest reconciliation rule:** Preserve fail-closed custody (document, frame, origin, popup/modal absence, `dispatch_count`), scope pre-send equality checks to the **target control** (unique `(role, name, frame, position-band)` re-resolution with `reresolved` audit bit) rather than whole-DOM counts/full `BrowserField`, and preserve the exact native code in `reason`/`delivery_reason`.

---

## 1. `STALE_FRAME` projection layer (Python CDP lane)

| Path `[CITED]` (`@dc6694e0...`) | Trigger | Spurious on self-mutating page? | Smallest reconciliation rule |
|---|---|---|---|
| `standpoint/coordinator.py:1120-1123` (`_STALE` / `_BROWSER_INPUT_STALE`) | Defines 15 native codes (`stale_frame`, `rotated_document`, `foreign_target`, `foreign_frame`, `stale_browser_target`, `stale_focus`, `focus_mismatch`, `target_mismatch`, `unsupported_browser_url`, `stale_target`, `drawable_obscured`, `drawable_clipped`, `foreign_drawable`, `stale_geometry`, `stale_process`) mapped to `STALE_FRAME`. | **Amplifier** (does not trigger by itself, collapses distinct causes). | Keep public `STALE_FRAME` status for compatibility, but stop erasing `stale_browser_target` into `stale_target` so telemetry separates DOM churn from custody/rotation faults. |
| `standpoint/coordinator.py:OwnedBrowser.execute:1905` | `len(targets) != 1` after filtering observation targets for the proposal action. | **Yes** — transient duplicate or replaced target row in the observation snapshot fails pre-send. | If `len(targets) > 1`, disambiguate only by exact `element_id`; otherwise keep fail-closed. |
| `standpoint/coordinator.py:OwnedBrowser.execute:1948-1951` | Any native `code in _BROWSER_INPUT_STALE` raises `BrowserActionRefused("STALE_FRAME", reason=..., delivery_reason=prepress or reason)`. Rewrites `stale_browser_target` → `"stale_target"`. | **Masking** — merges `pre_hover_arm`, `pre_hover_motion_timeout`, focus flips, and node replacement. | Emit `reason = code` verbatim (e.g. `stale_browser_target`) and preserve `prepress` sub-stage in `delivery_reason`. |
| `standpoint/coordinator.py:TransportCoordinator._settlement:3050` | Checks `terminal.get("reason") in {"stale_process", "stale_target", "unjoined_effect"}` with `holder == "fenced"`. | **No** (post-terminal fence check). | If `reason` stops rewriting `stale_browser_target` → `stale_target`, add `"stale_browser_target"` to this allowlist in the same patch. |

Other `STALE_FRAME` emitters in `standpoint/control.py` (`598,601,638,645,653,917,936,1607-1705,2509-2560`), `standpoint/coordinator.py` (`1227,3802-4044,4644,4654,6129-6133`), `standpoint/cli.py` (`3019,3048`), and `standpoint/mcp.py` (`656`) are context/epoch/session-fencing guards shared across Program and Browser lanes rather than CDP target-identity checks.

---

## 2. `stale_browser_target` paths (`src/cdp.rs`, `src/run_grounding.rs`, `src/run_executor.rs`, `src/authority.rs`, `src/x11.rs`)

<details>
<summary>Complete table of CDP-lane <code>stale_browser_target</code> production paths (pinned to <code>dc6694e09a05b086254a324112ab27cf0ecddf09</code>)</summary>

| Path `[CITED]` (`@dc6694e0...`) | Trigger | Spurious on self-mutating page? | Smallest reconciliation rule |
|---|---|---|---|
| `src/cdp.rs:session_rpc:1603` | `session` mismatch or missing active CDP session. | No (custody/attach fault). | Keep fail-closed. |
| `src/cdp.rs:current_control:2833` | No exact `BrowserField` match AND not a unique `same_control` match with equal `row["focused"]`. | **Yes** — focus-changing re-render or transient duplicate node during reconciliation fails immediately. | Allow 1 bounded retry when a replacement node is unique by `same_control` (even if `focused` flipped only on pre-focus click), still refusing ambiguity (`>= 2`). |
| `src/cdp.rs:guard_owned:3200` | An X11 popup covers `field.center()`. | Possible (transient tooltip/autofill popup). | Keep fail-closed; reuse tooltip-park path only for owned inert tooltips. |
| `src/cdp.rs:sample_pending_dialog:4889,4905,4909,4922` | Missing `owned_target`, wrong `browserContextId`/subtype, missing `windowId`, or missing `root_frame`/`startup_url`. | No (dialog/target custody). | Keep fail-closed. |
| `src/cdp.rs:pending_dialog_document:4950,4955,4961` | Dialog target/generation/frame/URL/origin mismatch. | No (modal custody). | Keep fail-closed. |
| `src/cdp.rs:dialog_for:5015` | Tab not selected or frame unproved for pending dialog. | No (modal custody). | Keep fail-closed. |
| `src/cdp.rs:capture_document:5055` | `sample_pending_dialog` returned `None`. | No (dialog state transition). | Keep fail-closed. |
| `src/cdp.rs:check_owned_dialog:5086` | Frame URL no longer matches dialog URL. | No (navigation/modal race). | Keep fail-closed. |
| `src/cdp.rs:owned_dialog_input:5277` | Dialog check result does not equal `expected`. | No (modal identity). | Keep fail-closed. |
| `src/cdp.rs:read_identity:5441` | `Hit(control.point)` `backendNodeId != control.node.backend`. | **Yes** — node replaced at same coordinates (e.g. `#87` Wikipedia search box on focus). | Fall back to `current_control` unique identity check inside the same document/frame before refusing. |
| `src/cdp.rs:current_field:5947` | Retries `owned_fields` once if `scoped && error.code == "stale_browser_target"`, then delegates to `current_control`. | Partial — already mitigates one transient race, only when `self.scope.is_some()`. | Extend the single retry (without expanding authority) to non-scoped `owned_fields` when `same_document` holds. |
| `src/cdp.rs:scoped_field:6184,6192` | `Hit(issued.point)` `backendNodeId != backend` or `elementFromPoint` JS check returns `same != true` / exception. | **Yes** — element swap or 1 px layout shift breaks strict `backendNodeId` identity. | On `same != true` or `backendNodeId` mismatch within same `frameId`, re-resolve via `current_control` instead of refusing directly. |
| `src/cdp.rs:hover_promise:6536` | Hover arm reply is not a JS promise (`pre_hover_arm` wrapper). | **Yes** — correlates with `#87` `stale_browser_target_pre_hover_arm` after Enter/link clicks when page swaps/navigates mid-arm. | Check `document` rotation first so post-navigation swaps classify accurately instead of `pre_hover_arm`, and re-arm once only if same document still owns the target. |
| `src/cdp.rs:finish_hover:6610,6617` | Malformed reply (`pre_hover_stability`) or `sample["timeout"] == "motion"` (`pre_hover_motion_timeout`). | **Yes** — continuous CSS animations, tickers, carousels, or live layout jitter outside target hit-test exhaust the motion wait. | Gate motion stability on the **target's own rect + hit-test backend** rather than waiting for page-wide quietness. |
| `src/cdp.rs:control_details:6764,6802,6806,6811,6816` | JS evaluation exception, `!ready || !document.hasFocus()`, `!this.contains(hit)`, `!focused`, or `<select>` option mutated/disabled. | Partial — `!document.hasFocus()` and option DOM swap can fire on background re-renders; `select` option mismatch is genuine. | Keep `<select>` option checks strict; for `focus`, allow single re-check after unique `current_control` re-resolution. |
| `src/cdp.rs:select_rpc:6896` | `exceptionDetails` present in select RPC reply. | No (script/DOM error). | Keep fail-closed. |
| `src/cdp.rs:fused_field:7086,7090` | `proof["same"] != true`, or (for click) `landed != true || hit != true`. | **Yes** — same-frame node replacement or brief hover overlay trips `same != true`. | On `same != true` with matching document/origin, re-resolve once via `current_control`. |
| `src/cdp.rs:refuse_raster_download:7224` | Download probe JS reply missing boolean. | No (probe error). | Keep fail-closed. |
| `src/cdp.rs:prepare_raster_readback:7321,7345,7358,7367,7372,7393,7402` | Observed candidate list changed, duplicate target, `release_controls` activation mismatch, or `!before.focused` for text/chord. | **Yes** — `observed.eq(candidates.clone())` compares the whole candidate set even for unrelated DOM changes. | Restrict equality check to the target control (and activation target) rather than the full `candidates` iterator. |
| `src/cdp.rs:insert_raster_text:7614` | `field_value(&proof.document, field) != *before`. | **Yes** — page JS normalizing/trimming/placeholder-mutating value before input. | Keep fail-closed for value mismatch (prevents clobbering user input), but distinguish from `stale_browser_target` if desired. |
| `src/cdp.rs:run_edit_on:7699,7731,7735` | `matches_run_target` false, `qualify_hover` false, or `hovered_control` false after `owned_fields`. | **Yes** — transient hover/layout shift on live pages (`#99`). | Keep target/hover proof; allow one `current_control` rebind before `qualify_hover` if same document. |
| `src/cdp.rs:recheck_after_tooltip:7906,7910,7916` | `hit["backendNodeId"] != field.node.backend`, `FieldValue` parse fail, `current != before`, or exact `json!(bounds) != field.row["box"]` / center mismatch. | **Yes** — 1 px reflow, font swap, or caret/DOM replacement during tooltip parking triggers refusal. | Allow sub-threshold/same-center box tolerance and unique `same_control` identity when tooltip park did not navigate or steal focus. |
| `src/cdp.rs:deliver_input:7962,8026,8028,8059,8107` | `before.focused != (field.row["focused"] == true)` (7962), hit-mismatch on editable (8026) or non-releasing node (8028), unfocused value (8059), or value changed during copy (8107). | **Yes** at 7962 (auto-focus/blur scripts flip `focused` between observe and input); 8026/8028/8059/8107 are genuine safety checks. | At 7962, allow re-focusing only on non-destructive click/focus actions when the target is otherwise uniquely matched. |
| `src/cdp.rs:select_refusal:8775` | Default arm for unrecognized `<select>` refusal status strings. | No (unexpected status fallback). | Keep fail-closed. |
| `src/cdp.rs:evaluate:10074` | `before.backend == after.backend && before.elements == after.elements && before.depth == after.depth`. | **Yes (high)** — **whole-DOM** element count and depth equality! Any added/removed node anywhere on a self-mutating page fails. | Scope stability check to the target subtree/node identity rather than global `elements` and `depth`. |
| `src/cdp.rs:read:10476` | `backend != path.backend`. | No (explicit path check). | Keep fail-closed. |
| `src/cdp.rs:resolve:11156,11168` | `contentDocument` present or parent not a node. | No (frame/node boundary). | Keep fail-closed. |
| `src/cdp.rs:read:11228` | `hit["backendNodeId"] != control.backend`. | **Yes** — node swap at coordinates. | Same `current_control` rule if inside same document/frame. |
| `src/cdp.rs:read:11310` | `!sample.same_control(&self.initial)`. | No (true identity change). | Keep fail-closed. |
| `src/run_grounding.rs:field_id:1814` | Missing field ID encoding. | No. | Keep fail-closed. |
| `src/run_grounding.rs:by_key:1868` | Key not found in current rows. | Yes if target row transiently re-keyed. | Re-resolve once via unique `same_control` before returning `stale_browser_target`. |
| `src/run_grounding.rs:browser_rows:1997,2006,2042,2047` | Missing `owned_browser`/`fields` (1997, 2006); fallback requires **`stable.len() == fields.len()`** (2042) and **every zipped pair** to satisfy `rekey(f, old)` (2047). | **Yes (high)** — adding/removing *any* unrelated DOM control (toast, banner, live widget) trips `2042`/`2047` for the whole Run step. | Match rows by target key/identity for the **active step target** instead of requiring equal cardinality and order across the entire page. |
| `src/run_grounding.rs:choose:2157,2210`, `check_cell:2292` | Missing field key or cell mismatch. | Partial (when page mutates unrelated attributes). | Scope cell check to step-relevant fields. |
| `src/run_grounding.rs:join_edit:2357,2371` | Target row not a `Field` (2357); post-input `current.row == expected.row && (first_focus || current == &expected)` (2371). | **Yes** — unrelated attribute jitter (e.g. `aria-*`, `placeholder`, `box`) on the edited field fails post-input join. | Compare only proof-bearing fields (`focused`, `value_len`/value hash, `frame`, `role`, `name`). |
| `src/run_grounding.rs:read:480,816` | Target read failed/absent. | Partial (transient detach). | One bounded re-read on same document. |
| `src/run_executor.rs:execute:991`, `arm_value_wait:3273,3283,3296`, `sample:3604,3619,3624`, `capture:3821`, `join:4035,4050,4072`, `browser:4174,4189`, `key:4427`, `recapture:4478`, `browser_transition:4558,4683,4696` | Missing `owned_browser`/`fields`, popup covers `field.center()`, `proof.text_field() != Some(field)`, or `field.navigates()` on non-navigation readback. | Partial — popup/nav checks are genuine; `4174`/`4558`/`4683` are custody guards; `4696` fires if a button/link unexpectedly gains navigation semantics. | Keep custody and popup guards; classify `field.navigates()` as a distinct reason when appropriate. |
| `src/authority.rs:browser_observe:3005,3033`, `browser_input_checked:3109,3196,3228,3258`, `sample_frame:3696`, `dispatch_checked:4323,4978`, `field:7893` | Missing browser/fields, popup non-empty (`guard.is_none() || popups.is_empty()`), or `at.fields.as_ref() == Some(&fields)` full-list equality (4978). | **Yes** at `4978` (full `fields` vector equality) and `4323` (any popup anywhere when guard is set). | At `4978`, check target field identity rather than full vector equality; at `4323`, check popup intersection with target point/rect (matching `guard_owned`). |
| `src/x11.rs:owned_hover_motion:3349` | `browser_surface` popup covers hover `center`. | Possible (transient tooltip). | Keep fail-closed (genuine occlusion). |
| `src/ipc.rs:terminal_error:1892` | Maps `stale_browser_target` through terminal error classification. | No (pass-through). | Keep aligned with Python `_BROWSER_INPUT_STALE`. |

</details>

---

## 3. `unjoined_effect` paths in CDP / Run browser execution (`v0.0.30`)

| Path `[CITED]` (`@dc6694e0...`) | Trigger | Spurious on self-mutating page? | Smallest reconciliation rule |
|---|---|---|---|
| `src/run_grounding.rs:browser_region_click:912,956` | `x11::browser_surface` non-empty during region grab (912), or `joined(before, &after, &record["ack"])` false (956). | Possible at `912` if an unrelated browser popup appears off-region. | Scope popup check to the region/click point (plus modal custody) instead of any non-empty `browser_surface`. |
| `src/run_grounding.rs:await_match:1471,1483,1496,1504,1654,1658,1659` | Missing detached/ack record or `record["dispatch_count"] != 1`. | No (post-dispatch proof integrity). | Keep fail-closed. |
| `src/run_executor.rs:browser:4218,4225,4235` | `!attempted` (4218), native `effect["kind"] == "unproved"` (4225), or `effect["kind"]` / `visible_sha256` mismatch (4235). | No (post-dispatch witness check; explains `#95` when CDP button click lacks witness). | Keep fail-closed; preserve specific native `effect["reason"]` when present. |
| `src/run_executor.rs:browser_transition:4736,4754,4760,4761,4768,4785` | `effect["kind"] == "unproved"` (4736), `form_witness` failed OR `effect["reresolved"] == true` (4754), `unproved` flag (4760), missing `readback` (4761), `document_changed` ID mismatch (4768), or `effect["kind"]` not `field_key`/`modal_closed` (4785). | Partial at `4754` — rejects even a verified form/select witness if `reresolved == true` (which happens on self-mutating pages that replace a node on focus!). | Keep `verified` strict; allow `reresolved == true` only when the re-resolution stayed unique (`same_control`), same document, and independently verified the post-input state/events. |
| `src/run_executor.rs:perform:2873,2877,2943,2966,2989`, `sample:3644`, `join:4061,4083`, `recapture:4519`, `run_grounding.rs:finish_semantic:2400`, `probe:2518` | Shared step/frame join and semantic completion guards. | No (shared post-dispatch invariants). | Keep fail-closed. |

`src/authority.rs` holds 27 additional `unjoined_effect` sites (lines `1880-12858`), primarily governing X11/focus/window/raster proof joins outside CDP identity matching; none are triggered solely by unrelated DOM mutations.

---

## 4. Separate drift note: `v0.0.30` (`dc6694e0`) → `v0.0.31` (`6e0f12bd7eda4053367f8ca8381a8513f1a5a894`)

- Compared `dc6694e09a05b086254a324112ab27cf0ecddf09...6e0f12bd7eda4053367f8ca8381a8513f1a5a894` (`ahead=1, behind=0`, 29 files).
- **Unchanged:** `src/run_executor.rs`, `src/x11.rs`.
- **Changed (line numbers above are strictly `v0.0.30`, not mixed with `v0.0.31`):** `src/cdp.rs` (+156/-3), `src/authority.rs` (+147/-53), `src/ipc.rs` (+9/-3), `src/run_grounding.rs` (+183/-63 — patch adds `require(at.popups.is_empty(), "stale_browser_target")?` in two places and a `const STALE: &str = "stale_browser_target"` helper), `standpoint/coordinator.py` (+237/-41 — patch context touches one `STALE_FRAME` return in `click_filter`), and `MAP.md` (+33/-17).
- **Follow-up recommendation:** Before patching `browser_rows`, `browser_region_click`, or `OwnedBrowser.execute` on top of `v0.0.31`, re-check line offsets for the two new `at.popups.is_empty()` guards in `src/run_grounding.rs` so they stay scoped to target occlusion rather than unrelated popups.

## State
- Static audit complete (`[CITED]`, pinned to `dc6694e09a05b086254a324112ab27cf0ecddf09`). No `[MEASURED]` claims, no verdict, no repository mutations outside this append-only report.
