---
kind: report
target: wiki
title: Bake-off B — src/cdp.rs (GeminiTask)
role: reviewer
---

# Independent Defect & Contract-Drift Review: `src/cdp.rs`

- **Pinned commit:** `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`, `src/cdp.rs` blob `ca22184feabe36825a619d273280c24db24cb786`)
- **Start (UTC):** `2026-12-16T10:49:35Z`
- **End (UTC):** `2026-12-16T10:56:25Z`

## TL;DR

Found **6** verified defects (**0 blocker**, **2 major**, **4 minor**) across `src/cdp.rs`:

- **2 major:** `element_projection` rejects `<input type="search">` and `<input type="number">` in `text_of` despite explicitly admitting them in `editable`; `ProfilePort::run_edit_on` still hardcodes `HoverMotion::Cdp` for pre-hover, drifting from the v0.0.15 X86C X11 hover contract.
- **4 minor:** `LifecycleWatch::event` unconditionally rejects `Page.frameNavigated` when `url` is `None` (breaking event-driven wakeup for script activations); `ProfilePort::deliver_input` swallows non-stale faults with `.ok()` in the copy recheck path; several input dispatch paths set `*attempted = true` before pre-send `session_rpc` checks; `ProfilePort::qualify_hover` drops `pending_hover` without releasing `"standpoint-owned-control"` when `self.bounded` expires before entering `finish_hover`.

Core transport framing (`Timed<S>`, `Transport::pipe_message`), connection ownership (`owns_connection`), RPC/batch `valid` transitions, and JS dialog interruption accounting (`Port::exchange`, `Port::read_batch`) held up cleanly under inspection.

## Findings

### 1. `element_projection` rejects `<input type="search">` and `<input type="number">` in `text_of` despite explicitly admitting them in `editable`

- **Severity:** `major`
- **Trace:** `[CITED] src/cdp.rs:element_projection@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 6321–6352); cross-ref `[CITED] src/cdp.rs:element_row@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 5992) and `[CITED] src/cdp.rs:element_projection@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 6248–6261).
- **Trigger:** Calling `ProfilePort::elements` with `select = (Some(id), None)` (`text_of`) targeting a visible, enabled, non-sensitive `<input type="search">` (Chromium AX role `"searchbox"`) or `<input type="number">` (Chromium AX role `"spinbutton"`).
- **Expected:** Because `element_projection` explicitly whitelists `"search"` and `"number"` at lines 6332–6335 (`"INPUT" => matches!(attr("type").unwrap_or("text"), "text" | "search" | "email" | "url" | "tel" | "number")`), and both `element_row` (line 5992) and `owned_fields` (line 6248) recognize `"searchbox"`, `text_of` should return `editable_text` for those controls.
- **Actual:** Line 6343 enforces `matches!(role(i), "textbox" | "combobox")`. Standard Chromium AX trees assign role `"searchbox"` to `<input type="search">` (unless promoted to `"combobox"` by a datalist) and `"spinbutton"` to `<input type="number">`, so `require(...)` unconditionally refuses them with `invalid_selector`.

### 2. `ProfilePort::run_edit_on` hardcodes `HoverMotion::Cdp` for pre-hover, drifting from the v0.0.15 X86C X11 hover contract

- **Severity:** `major`
- **Trace:** `[CITED] src/cdp.rs:ProfilePort::run_edit_on@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5177–5179) vs `[CITED] src/authority.rs:Binding::browser_input@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2730–2733) and `[CITED] CHANGELOG.md@80865eed7552de393e5fb2d4ee1224b9a18970d6` (`## 0.0.15 — 2026-12-16`, X86C).
- **Trigger:** Invoking `ProfilePort::run_edit` -> `ProfilePort::run_edit_on` with `BrowserInput::Click { .. }` on hosted Linux `x86_64` Xvfb.
- **Expected:** Per `CHANGELOG.md` (0.0.15 X86C), owned Browser pre-hover uses custody-checked X11 motion (`x11::owned_hover_motion`) to avoid the ~1992 ms hosted Xvfb stall on CDP `Input.dispatchMouseEvent(type="mouseMoved")` acknowledgment, matching `Binding::browser_input`.
- **Actual:** `run_edit_on` passes `|| Ok(x11::HoverMotion::Cdp)` to `begin_hover`, causing `begin_hover` (lines 4400–4405) to dispatch `Input.dispatchMouseEvent` (`mouseMoved`) over CDP. (`run_edit` is currently `#[allow(dead_code)]` pending run-executor wiring, so this is latent contract drift that will reintroduce the X86C stall once invoked.)

### 3. `LifecycleWatch::event` unconditionally rejects `Page.frameNavigated` when `url` is `None`, breaking event-driven wakeup for script activations

- **Severity:** `minor`
- **Trace:** `[CITED] src/cdp.rs:LifecycleWatch::event@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 717–735), called from `[CITED] src/cdp.rs:ProfilePort::deliver_input@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5435–5439) and `[CITED] src/cdp.rs:ProfilePort::navigation_lifecycle@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3242–3256).
- **Trigger:** Clicking a script-activated button (`control_details` line 4512 returns `{"kind":"script","type":...}` with no `"url"` key) or pressing `Enter` on a script-handled single-line input (`field.enters() == true` via `safe_activation` line 2098). `deliver_input` calls `self.navigation_lifecycle(doc, field.node.activation["url"].as_str())`, passing `url = None`.
- **Expected:** When `url` is `None`, `LifecycleWatch::event` should accept any root-frame `Page.frameNavigated` with a new non-empty `loaderId` (`url.as_ref().is_none_or(...)`), setting `committed` and `pending = true` so `Port::wait_lifecycle` wakes immediately on navigation and `DOMContentLoaded`/`load`.
- **Actual:** Line 725 uses `url.as_ref().is_some_and(...)`. When `url` is `None`, `is_some_and` always returns `false`, leaving `committed = None` and `pending = false`. All `Page.frameNavigated` and `Page.lifecycleEvent` messages are silently ignored, degrading `navigation_successor` to backoff-tick timer polling.

### 4. `ProfilePort::deliver_input` swallows non-stale faults with `.ok()` during the copy recheck

- **Severity:** `minor`
- **Trace:** `[CITED] src/cdp.rs:ProfilePort::deliver_input@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5420–5425).
- **Trigger:** Executing `BrowserInput::Copy` (or `BrowserInput::Key { keysym: "ctrl+c" }`) when a JS dialog opens, the deadline expires, or the CDP pipe errors during the `self.field_value(doc, field)` recheck at line 5422.
- **Expected:** Propagate the `Fault` from `self.field_value(doc, field)?` (`js_dialog_open`, `cdp_read_failed`, `attachment_lost`, `child_deadline`, `rotated_document`) before comparing the value to `before`.
- **Actual:** `self.field_value(doc, field).ok().as_ref() == before.as_ref()` converts any `Err(Fault)` to `None` and reports `Fault::refuse("stale_browser_target")`, misclassifying transport, dialog, and deadline faults as a stale target.

### 5. Premature `*attempted = true` before pre-send `session_rpc` checks can fence the session when zero bytes were sent

- **Severity:** `minor`
- **Trace:**
  - `[CITED] src/cdp.rs:ProfilePort::dispatch_tab_input@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3884, 3902, 3916, 3934, 3945)
  - `[CITED] src/cdp.rs:ProfilePort::deliver_input@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5472, 5491)
  - `[CITED] src/cdp.rs:ProfilePort::insert_raster_text@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 5078)
  - Contrast with `[CITED] src/cdp.rs:Port::dispatch_click@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1031, 1051), `[CITED] src/cdp.rs:ProfilePort::owned_dialog_input@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3483–3485), and `[CITED] src/cdp.rs:ProfilePort::deliver_input@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5482–5486).
- **Trigger:** The transport deadline expires (or `self.port.valid` is false / `js_dialog_open`) between the preceding check and `Port::session_rpc` (lines 1115–1128), causing `session_rpc` to return `Err` before `Port::exchange` increments `self.seq` or writes to the pipe.
- **Expected:** Set `*attempted = self.port.seq != before` after the call (matching `dispatch_click`, `owned_dialog_input`, and `Input.insertText` in `deliver_input`) so pre-send refusals leave `*attempted == false`.
- **Actual:** `*attempted = true` is set unconditionally before the RPC. When `session_rpc` refuses before sending, `Binding::finish_browser_input` (`src/authority.rs:2782–2785`) observes `attempted == true && result.is_err()`, revokes authority, sets `self.uncertain = true`, and returns `delivery_uncertain` despite zero bytes written.

### 6. `ProfilePort::qualify_hover` drops `pending_hover` without releasing `"standpoint-owned-control"` when `self.bounded` fails on deadline

- **Severity:** `minor`
- **Trace:** `[CITED] src/cdp.rs:ProfilePort::qualify_hover@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2722–2727), `[CITED] src/cdp.rs:ProfilePort::bounded@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 3273), `[CITED] src/cdp.rs:ProfilePort::begin_hover@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4328, 4406–4413).
- **Trigger:** `begin_hover` resolves the target and arms a Promise in object group `"standpoint-owned-control"`, then `window.deadline()` expires before `qualify_hover` enters `self.bounded`.
- **Expected:** Release `"standpoint-owned-control"` on failure paths (matching `finish_hover` line 4460 and `clear_owned_world` line 2866) so the remote Promise and DOM handles are not retained in the renderer.
- **Actual:** `self.bounded` returns `Err(Fault::refuse("deadline"))` at line 3273 without calling `finish_hover`; `qualify_hover` then sets `self.pending_hover = None` at line 2726 without calling `release_controls` (and subsequent `clear_owned_world` skips releasing because `pending_hover` is already `None`). The remote objects remain retained until an unrelated future `release_controls` call or navigation.
