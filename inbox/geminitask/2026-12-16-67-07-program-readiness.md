---
kind: evidence
agent: geminitask
model: "Gemini"
role: reviewer
env: headless-x86_64
run: "gt-67-07-20261216-r1"
key: "67-07-program-readiness"
target: discussion:67
links: ["#53", "#11"]
---

Issue: #11 — [audit] Program input offered but not executable; readiness gaps brick sessions
Proposal: keep (narrowed to Program raster capability projection vs. native AT-SPI readiness refusal)
Version checked: v0.0.17 (`3d370d547b590c8bba59997752917e0c03c121a3`)
Why: Historical v0.0.2–v0.0.7 causes (plain Gtk `button` click offer, permanent `UNPROVED` lease fencing, `gedit` startup readiness wait, Save As, overbroad CHANGELOG wording) are fixed in pinned code, but compact Program observations still advertise all 7 `RASTER_ACTIONS` and visual `click_at` marks during `ax_readiness: "pending"`/`"unavailable"` states that native `authority.rs` unconditionally refuses with `dispatch_count == 0`, and advertise `type_visible` on `gedit` without a focused editable.

<details><summary>Evidence</summary>

### Proposal summary (Discussion #67 format)

- **Issue:** #11 — `[audit] Program input offered but not executable; readiness gaps brick sessions` (state: `open`; no prior #67 item exists)
- **Proposal:** `keep` (narrowed to the remaining Program raster offer-vs-execute mismatch)
- **Version checked:** `v0.0.17`, commit `3d370d547b590c8bba59997752917e0c03c121a3` (verified `v0.0.17` tag and `main` both resolve to `3d370d547b590c8bba59997752917e0c03c121a3`)
- **Evidence:**
  - `[CITED] standpoint/coordinator.py:2201@3d370d547b590c8bba59997752917e0c03c121a3` (`SessionActor._observe` sets `raster = compact and window is not None and (can_execute or browser_raster)` without checking `ax_readiness`)
  - `[CITED] standpoint/observation.py:347-356@3d370d547b590c8bba59997752917e0c03c121a3` and `[CITED] standpoint/observation.py:373-385@3d370d547b590c8bba59997752917e0c03c121a3` and `[CITED] standpoint/observation.py:461-463@3d370d547b590c8bba59997752917e0c03c121a3` (`public_observation` unconditionally emits visual `click_at` marks, updates `capabilities.actions` with all 7 `RASTER_ACTIONS`, and sets `capabilities.input = True` even when `_program_witness` returns `ax_readiness` in `("pending", "unavailable")`)
  - `[CITED] src/authority.rs:1248-1307@3d370d547b590c8bba59997752917e0c03c121a3` and `[CITED] src/authority.rs:8771-8792@3d370d547b590c8bba59997752917e0c03c121a3` (native dispatch calls `view.snapshot()?` -> `self.ax.sample()?`, which unconditionally refuses raster actions with `dispatch_count == 0` for every `ProgramAx::Pending` or `ProgramAx::Unavailable` state except `unregistered_non_editor` — i.e., `APP_UNREGISTERED` on a non-`gedit` window)
  - `[CITED] src/authority.rs:8793-8801@3d370d547b590c8bba59997752917e0c03c121a3` and `[CITED] src/authority.rs:1418-1420@3d370d547b590c8bba59997752917e0c03c121a3` (on `gedit`, `Gesture::VisualText(_)` / `type_visible` is unconditionally refused with `ax_editable_unavailable` when no focused editable is present, even though `observation.py:461-462` still advertises `type_visible`)
  - `[CITED] src/authority.rs:9975-10017@3d370d547b590c8bba59997752917e0c03c121a3` and `[CITED] src/authority.rs:10020-10101@3d370d547b590c8bba59997752917e0c03c121a3` (existing Rust unit tests confirm `ax_bus_unavailable` and `ax_deadline` refuse raster `click_at` with `dispatch_count == 0`)
- **Live GUI/VM measurement on `v0.0.17`:** `AUSENTE — no inventar` (static review only in headless environment).

### Capability projection to witness and native dispatch trace

1. **Static vs. per-observation capability projection:**
   - Static tool capabilities are projected from `contracts/tool-map.v1.json` in `[CITED] standpoint/coordinator.py:3079-3108@3d370d547b590c8bba59997752917e0c03c121a3` (`SessionCoordinator._capabilities`), with Program `key_visible` limits documented at `[CITED] contracts/tool-map.v1.json:480@3d370d547b590c8bba59997752917e0c03c121a3`.
   - Live Program observations run through `[CITED] standpoint/coordinator.py:2100-2348@3d370d547b590c8bba59997752917e0c03c121a3` (`SessionActor.observe` / `_observe`), projecting the owned window via `[CITED] standpoint/program.py:53-64@3d370d547b590c8bba59997752917e0c03c121a3` (`program_window`), reading AT-SPI controls via `ProgramReadback.read()` (`[CITED] standpoint/program.py:472-540@3d370d547b590c8bba59997752917e0c03c121a3`), filtering semantic clicks via `click_filter` (`[CITED] standpoint/coordinator.py:2258-2259@3d370d547b590c8bba59997752917e0c03c121a3` -> `[CITED] standpoint/program.py:431-437@3d370d547b590c8bba59997752917e0c03c121a3`), and building the public payload in `[CITED] standpoint/observation.py:340-516@3d370d547b590c8bba59997752917e0c03c121a3`.
   - Semantic `"key"` in `_observe` is explicitly gated on `result.get("ax_readiness", "ready") == "ready"` (`[CITED] standpoint/coordinator.py:2296@3d370d547b590c8bba59997752917e0c03c121a3`), whereas `raster` (`[CITED] standpoint/coordinator.py:2201@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] standpoint/observation.py:461-463@3d370d547b590c8bba59997752917e0c03c121a3`) is never gated on `ax_readiness` or `unregistered_non_editor`.
2. **Separation of pre-input refusal, verified effect, and lease fencing:**
   - **Pre-input readiness / target refusal:** `SessionActor.propose()` (`[CITED] standpoint/coordinator.py:2438-2606@3d370d547b590c8bba59997752917e0c03c121a3`) checks `input_fenced` (`2439`), observation identity/expiry (`2442-2446`), live window identity via `_current_observation` (`2350-2363`, `2471-2478`), raster bounds (`2407-2436`, `2484-2491`), and `_execute_edit()` (`[CITED] standpoint/program.py:785-860@3d370d547b590c8bba59997752917e0c03c121a3`) runs `_interaction_witness()` (`[CITED] standpoint/program.py:592-607@3d370d547b590c8bba59997752917e0c03c121a3`), `program_editable()` (`810-815`), and `_recheck_interaction()` (`610-617`, `849`). Refusals return `dispatch_count == 0` (`REFUSED` / `UNSUPPORTED_CAPABILITY` / `STALE_FRAME`) and do **not** set `input_fenced = True`, though claiming the observation at `2504` retires the current view and requires a fresh `observe`.
   - **Verified effect:** `_settlement()` (`[CITED] standpoint/coordinator.py:1765-1860@3d370d547b590c8bba59997752917e0c03c121a3`) verifies joined ACK and independent effect (`_program_insert_effect`, `_independent_effect`, `_raster_effect`), advancing `control_epoch` via `_advance_control_lease` (`[CITED] standpoint/coordinator.py:2556-2558@3d370d547b590c8bba59997752917e0c03c121a3`).
   - **Lease fencing:** Delivered `UNPROVED` on `program_interaction`, `type`, or raster actions (`_delivered_unproved` at `[CITED] standpoint/coordinator.py:2378-2385@3d370d547b590c8bba59997752917e0c03c121a3`) advances `control_epoch` via `_advance_unproved()` (`[CITED] standpoint/coordinator.py:2387-2396@3d370d547b590c8bba59997752917e0c03c121a3`) with `input_fenced = False`, `state = "AGENT"`, and `next_context`; only uncertain delivery or lost native authority sets `self.input_fenced = True` (`[CITED] standpoint/coordinator.py:2640-2647@3d370d547b590c8bba59997752917e0c03c121a3`).

### Contrast: ready vs. stale/unfocused/unsupported targets

- **Dispatchable normal paths:**
  - Ready `gedit` with focused editable (`selection is None`): `public_observation()` (`[CITED] standpoint/observation.py:358-368@3d370d547b590c8bba59997752917e0c03c121a3`) advertises `type` (plus `key` when `document.matches(window)`); `_execute_edit()` and `src/authority.rs:8688-8725, 3608-3613` dispatch and prove `visible-buffer-insert`.
  - Ready AT-SPI control (`togglebutton`/`menuitem`/`row` in `controls.controls`, or calculator button in `_CALCULATOR_BUTTONS` with `len(controls.values) == 1`): passes `click_filter` (`coordinator.py:2258-2259`) and `_interaction_witness` (`program.py:592-607`), settling via `_program_click_effect`.
  - Unregistered non-editor (e.g., Tk with `APP_UNREGISTERED`): `unregistered_non_editor` (`[CITED] src/authority.rs:1303-1306@3d370d547b590c8bba59997752917e0c03c121a3`) intentionally permits raster dispatch and settles via `program-region-change`.
- **Refused-correctly contrasts:**
  - Stale/expired observation or changed window: refused pre-dispatch with `STALE_FRAME` (`coordinator.py:2441-2446, 2471-2478`).
  - Unfocused or non-empty-selection editable on semantic `type`: `"type"` omitted (`observation.py:359-360`); direct proposal refused with `UNSUPPORTED_CAPABILITY` / `editable_unavailable` (`program.py:811-815`).
  - Unsupported plain Gtk `button` on semantic `click`: `"click"` stripped by `click_filter` (`observation.py:204-205`); direct proposal refused with `-32602 unknown_target` (`[CITED] standpoint/control.py:423-425@3d370d547b590c8bba59997752917e0c03c121a3`) or `UNSUPPORTED_CAPABILITY` (`program.py:601-604`).
- **Still-defective contrast (basis for `keep`):**
  - Compact Program observation with `ax_readiness == "pending"` (`ax_deadline`, `ax_editable_missing`, `ax_app_unregistered` on `gedit`) or `"unavailable"` (`ax_bus_unavailable`, `ax_reader_init`): advertises `capabilities.input = True`, all 7 `RASTER_ACTIONS`, and visual `click_at` marks (`coordinator.py:2201`, `observation.py:373-385, 461-463`), yet native `src/authority.rs:8771-8792` refuses every raster proposal with `dispatch_count == 0`.
  - `gedit` observation without a focused editable: advertises `type_visible` (`observation.py:461-462`), yet native `src/authority.rs:8793-8801` refuses `Gesture::VisualText(_)` with `ax_editable_unavailable` (`dispatch_count == 0`).

### Status of historical clauses and linked issues

- **Resolved in `v0.0.17`:** plain Gtk `button` semantic `click` offer (`coordinator.py:2258-2259`, `observation.py:204-205`); permanent fencing on delivered `UNPROVED` (`coordinator.py:2378-2396, 2640-2649`); `gedit` `4.0 * scale` s startup readiness wait (`coordinator.py:1956-1985`, `program.py:908-972`); Save As (`program.py:647-783`); `CHANGELOG.md` wording (`[CITED] CHANGELOG.md:231@3d370d547b590c8bba59997752917e0c03c121a3`).
- **Linked issues (all verified `open` as of this review):** #8 (visual mark cap/dedup), #10 (`UNPROVED` fencing/settlement), #14 (first-observation readiness/PNG cost), #18 (browser download `UNPROVED`/lease), #20 (Program visual keys/focus). None of these covers the `observation.py` / `coordinator.py` raster advertisement mismatch against `src/authority.rs:8771-8801`.

### Run record

inputs=oguirado/Standpoint@3d370d547b590c8bba59997752917e0c03c121a3 (v0.0.17); standpoint/program.py:53,431-437,592-617,647-972; standpoint/coordinator.py:1765-2010,2100-2720,3079-3108; standpoint/observation.py:137-209,340-516; standpoint/control.py:421-435; src/authority.rs:1248-1307,1418-1420,3585-3700,8677-8801,9975-10101; contracts/tool-map.v1.json:457-560; CHANGELOG.md:229-255; Issue #11 (comments 1-9); Issues #8,#10,#14,#18,#20; Discussions #53 and #67
conclusion=keep Issue #11 narrowed to compact Program raster capability advertisement (`RASTER_ACTIONS` and visual `click_at` marks) during `ax_readiness: "pending"`/`"unavailable"` states and `type_visible` on `gedit` without a focused editable, which native `authority.rs` unconditionally refuses with `dispatch_count == 0`
evidence=[CITED] standpoint/coordinator.py:2201@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/observation.py:347-356,373-385,461-463@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/authority.rs:1248-1307,1418-1420,8771-8801,9975-10101@3d370d547b590c8bba59997752917e0c03c121a3
questions=none

</details>
