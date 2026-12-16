---
kind: report
target: wiki
title: Bake-off B — src/cdp.rs (GeminiTask)
role: reviewer
---

# Bake-off B — `src/cdp.rs` (GeminiTask)

- **Pinned commit:** `oguirado/Standpoint@80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module:** `src/cdp.rs`
- **Start time (UTC):** `2026-12-16T10:58:01Z`
- **End time (UTC):** `2026-12-16T11:04:23Z`

## TL;DR

`src/cdp.rs` is tightly defensive overall (bounded deadlines, explicit transport invalidation, isolated-world ownership checks, and X11 surface bracketing), with no `blocker` defects found. The review identified **3 `major`** and **3 `minor`** real defects concentrated in CDP dialog/detach state-machine edges, post-click error precedence, and failure-path state cleanup:

1. **Major:** `Port::exchange` stalls until deadline and permanently poisons `self.valid = false` if a target detaches or navigates after `Page.handleJavaScriptDialog` is acknowledged but before `Page.javascriptDialogClosed` arrives.
2. **Major:** `Port::dialog_event` silently drops `Page.javascriptDialogOpening` when `frameId` is missing or empty, causing the in-flight page RPC to hang until timeout and poison the transport.
3. **Major:** `ProfilePort::fused_field` and `ProfilePort::editable_click_effect` check the focus/replacement deadline before propagating the read error, masking `js_dialog_open` (or transport failure) as `unsettled_browser_input` and letting `deliver_input` turn a live modal dialog into `Ok({"kind":"unproved",...})`.
4. **Minor:** `ProfilePort::dispatch_tab_input` leaks opener-less `OwnedTabs.births` entries on `Target.createTarget` failure, permanently disabling `can_fuse` until `Target.targetDestroyed`.
5. **Minor:** `ProfilePort::sample_document` suspends `Emulation.setFocusEmulationEnabled` on entry and does not restore it on intermediate error paths, leaving focus emulation disabled for subsequent calls on the same target.
6. **Minor:** `Port::read_batch` does not handle mid-flight `Target.detachedFromTarget` for the attached session, stalling until timeout or failing with `foreign_or_failed_reply` and poisoning `self.valid = false` instead of recovering with `stale_target`.

## Findings

### 1. `Page.handleJavaScriptDialog` stalls until timeout and poisons the CDP pipe if the target detaches or navigates after RPC acknowledgement

- **Trace:** `[CITED] src/cdp.rs:Port::exchange@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1488–1588; event handling in `[CITED] src/cdp.rs:Port::receive_event@80865eed7552de393e5fb2d4ee1224b9a18970d6`, lines 1232–1243, 1266–1289, and `[CITED] src/cdp.rs:Port::dialog_event@80865eed7552de393e5fb2d4ee1224b9a18970d6`, lines 1206–1215)
- **Severity:** `major`
- **Triggering input / sequence:**
  1. `ProfilePort::owned_dialog_input` calls `self.port.call("Page.handleJavaScriptDialog", params)`. `session_rpc` sets `self.valid = false` (line 1129) and enters `Port::exchange` with `handling = Some(dialog.serial)` (lines 1488–1492).
  2. Chromium sends the RPC result `{"id": seq, "sessionId": session, "result": {}}` before `Page.javascriptDialogClosed`. Lines 1581–1584 store `acknowledged = Some(result)` and `continue` waiting for `Page.javascriptDialogClosed`.
  3. Either:
     - **Detach path:** Accepting a `beforeunload` dialog or closing/crashing the tab causes Chromium to emit `Target.detachedFromTarget` for `session` without `Page.javascriptDialogClosed`. Line 1510 sets `detached = true`; `receive_event` sets `self.session = None` and `self.dialog = None` (lines 1236–1239) and returns `Ok(None)`; line 1539 `continue`s.
     - **Navigation path:** `Page.frameNavigated` or `Page.frameDetached` for the root/dialog frame arrives before `Page.javascriptDialogClosed`. `receive_event` clears `self.dialog = None` (line 1288). Any subsequent `Page.javascriptDialogClosed` then hits `self.dialog.as_ref().is_some_and(...)` == `false` in `dialog_event` (line 1207) and returns `Ok(None)`.
- **Expected vs. actual behaviour:**
  - **Expected:** When `Target.detachedFromTarget` arrives for `session` after `acknowledged.is_some()`, `exchange` should behave symmetrically with the pre-acknowledgement detach path (lines 1585–1586): restore `self.valid = true` and immediately return `Err(Fault::refuse("stale_target"))` so the browser-level pipe stays usable for remaining tabs. When `self.dialog` is cleared by a frame navigation/detach while `acknowledged.is_some()`, `exchange` should exit with `self.valid = true` and `Err(Fault::refuse("rotated_document"))` or `stale_target`.
  - **Actual:** `exchange` never re-checks `detached` or `self.dialog.is_none()` once `acknowledged.is_some()`. Because `closed` can never become `true` and no second RPC reply for `self.seq` will arrive, the loop blocks until the transport deadline expires (`cdp_read_failed` / timeout) or 256 unrelated events arrive (`cdp_event_limit`), returning an error while leaving `self.valid = false` and permanently bricking the entire `ProfilePort` pipe.

---

### 2. `Port::dialog_event` silently swallows `Page.javascriptDialogOpening` when `frameId` is missing or empty

- **Trace:** `[CITED] src/cdp.rs:Port::dialog_event@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1171–1176)
- **Severity:** `major`
- **Triggering input / sequence:**
  1. An owned page session has an in-flight RPC in `Port::exchange` or `Port::read_batch`.
  2. Chromium emits `Page.javascriptDialogOpening` on the active `sessionId` with `params.frameId` omitted or `""`.
  3. `dialog_event` executes `let Some(frame) = params["frameId"].as_str().filter(|id| !id.is_empty()) else { return Ok(None); };`.
- **Expected vs. actual behaviour:**
  - **Expected:** A `Page.javascriptDialogOpening` event on the active owned session that violates the expected schema must fail closed (e.g., `Err(invalid_cdp_reply())` or `js_dialog_open`), never silently return `Ok(None)`.
  - **Actual:** The event is silently dropped without incrementing `self.dialog_serial` or populating `self.dialog`. Both `Port::exchange` (line 1530, checking `self.dialog_serial != serial`) and `Port::read_batch` (line 1365, checking `self.dialog.is_some()`) continue waiting on the paused renderer until the transport deadline expires (`cdp_read_failed`), which also leaves `self.valid = false` and permanently invalidates the attachment.

---

### 3. Post-read deadline check masks `js_dialog_open` and transport errors, turning a live modal dialog into `Ok(unproved)` on click

- **Trace:** `[CITED] src/cdp.rs:ProfilePort::fused_field@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4623–4627), `[CITED] src/cdp.rs:ProfilePort::editable_click_effect@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5606–5608), and `[CITED] src/cdp.rs:ProfilePort::deliver_input@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5455–5468)
- **Severity:** `major`
- **Triggering input / sequence:**
  1. `ProfilePort::owned_input` dispatches `BrowserInput::Click` on an editable field whose `focus`/`click` handler opens a JavaScript dialog (e.g., `alert`/`confirm`/`prompt`), and `editable_click_effect` enters either `fused_field(..., EditRead::Focus(end), ...)` or the fallback `self.bound_field(doc, field, FieldBinding::Recheck)`.
  2. `field_sample` / `bound_field` receives `Page.javascriptDialogOpening`, sets `self.port.dialog = Some(...)`, records the interrupted RPC, and returns `Err(Fault::refuse("js_dialog_open"))` (or hits a transport fault such as `cdp_read_failed` / `attachment_lost`).
  3. `Instant::now() >= end` holds when that call returns.
- **Expected vs. actual behaviour:**
  - **Expected:** `result?` / `sample` errors—especially `js_dialog_open` and fatal transport errors—should be propagated before checking `Instant::now() < end` (matching `deliver_input` lines 5533–5538, which calls `self.bound_field(...)?` before checking `Instant::now() < end`). `deliver_input` lines 5455–5468 explicitly exempt `js_dialog_open` so `src/authority.rs:2746` can report `modal_opened`.
  - **Actual:** Both `fused_field` (line 4625) and `editable_click_effect` (line 5607) execute `require(Instant::now() < end, "unsettled_browser_input")?` **before** propagating `result` / `sample`, discarding `Err("js_dialog_open")` (or `Err("cdp_read_failed")`). `deliver_input` line 5456 then matches `error.code != "js_dialog_open"` and converts the masked error into `Ok(({"kind":"unproved","reason":"unsettled_browser_input"}, None))`, returning success with an unproved reason while `self.port.dialog` is actively open.

---

### 4. Failed `ctrl+t` (`Target.createTarget`) leaks opener-less entries in `OwnedTabs.births` and permanently disables `can_fuse`

- **Trace:** `[CITED] src/cdp.rs:ProfilePort::dispatch_tab_input@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3881–3896), `[CITED] src/cdp.rs:OwnedTabs::event@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 466–483), `[CITED] src/cdp.rs:ProfilePort::sample_owned_tabs@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3038–3042), and `[CITED] src/cdp.rs:ProfilePort::can_fuse@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3535–3542)
- **Severity:** `minor`
- **Triggering input / sequence:**
  1. `dispatch_tab_input` handles `BrowserInput::TabKey` with `keysym = "ctrl+t"`, sets `tabs.creating = true` (line 3883), and sends `Target.createTarget`.
  2. While `Target.createTarget` is in flight, a `Target.targetCreated` event with `openerId` absent arrives in the same `browserContextId`; `OwnedTabs::event` pushes `(target_id, None)` into `tabs.births` (line 481).
  3. `Target.createTarget` returns an error (or an invalid/duplicate `targetId`), causing an early return at line 3890 (`reply?`) or line 3891 (`require(!before.contains(&id), "foreign_target")?`) before line 3892 (`tabs.births.retain(...)`).
- **Expected vs. actual behaviour:**
  - **Expected:** On any failure of `Target.createTarget`, opener-less entries recorded while `tabs.creating` was `true` should be purged from `tabs.births`.
  - **Actual:** `tabs.created` remains `None`, so `OwnedTabs::eligible` (lines 519–528) returns `false` for the orphaned `(target_id, None)` entry. `sample_owned_tabs` (line 3040) skips ineligible entries via `continue` without calling `remove(&id)`. Unless a matching `Target.targetDestroyed` event arrives, the entry remains in `tabs.births` indefinitely, consuming capacity toward `4 * MAX_OWNED_TABS` and keeping `tabs.births.is_empty()` false—permanently disabling the `can_fuse` fast path (line 3540).

---

### 5. `ProfilePort::sample_document` leaves focus emulation disabled on intermediate failure paths

- **Trace:** `[CITED] src/cdp.rs:ProfilePort::sample_document@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3689–3767; contrast with `[CITED] src/cdp.rs:ProfilePort::unemulated@80865eed7552de393e5fb2d4ee1224b9a18970d6`, lines 3545–3572)
- **Severity:** `minor`
- **Triggering input / sequence:**
  1. An owned browser session is already attached to `owned_target` with `Emulation.setFocusEmulationEnabled(true)` active and `owned_world` populated.
  2. `sample_document` runs and disables focus emulation at lines 3691–3694 (`Emulation.setFocusEmulationEnabled({"enabled": false})`).
  3. Before reaching line 3764 (`Emulation.setFocusEmulationEnabled({"enabled": true})`), an intermediate check fails on the same target without detaching—for example, `sample_owned_tabs` returns `Err("rotated_document")` (line 3700), `checked_frame_url` returns `Err("rotated_document")` (line 3742), or `status["visible"] == true` fails with `Err("foreign_target")` (line 3761).
- **Expected vs. actual behaviour:**
  - **Expected:** As in `ProfilePort::unemulated` (lines 3558–3565), focus emulation should be restored on exit whenever the session is still valid and attached without an open dialog, or the cached state should be invalidated.
  - **Actual:** `sample_document` returns `Err(...)` leaving focus emulation disabled while `self.port.valid`, `self.port.session`, `self.owned_domains_ready`, and `self.port.owned_world` remain intact. Subsequent calls that do not run `sample_document` or `unemulated` first (such as `owned_fields`, `field_value`, or `prepare_raster_readback`) then observe `document.hasFocus() == false` whenever Chrome's omnibox holds focus, causing spurious `unproved_browser_field` / `stale_browser_target` failures until a later full `sample_document` completes.

---

### 6. `Port::read_batch` does not handle mid-flight `Target.detachedFromTarget`, stalling or poisoning the pipe instead of returning `stale_target`

- **Trace:** `[CITED] src/cdp.rs:Port::read_batch@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1317–1425)
- **Severity:** `minor`
- **Triggering input / sequence:**
  1. `ProfilePort::join_identity` or `ProfilePort::scoped_field` calls `Port::read_batch` with a mix of browser-level and page-bound `ReadQuery` commands (e.g., `[Contexts, Targets, Window, Frames, History]`). `read_batch` sets `self.valid = false` (line 1334) and writes all `N` commands to the pipe.
  2. Before Chromium answers the page-bound commands, the target detaches and Chromium emits `Target.detachedFromTarget` for `session`.
  3. Line 1364 calls `self.receive_event(...)`, which sets `self.session = None` (line 1236) and returns `Ok(None)`, and line 1378 `continue`s waiting for all `remaining` replies.
- **Expected vs. actual behaviour:**
  - **Expected:** Once `Target.detachedFromTarget` detaches the batch's `session`, `read_batch` should account for the detach (matching `Port::exchange`'s `detached` handling) rather than requiring session-scoped replies that may arrive without `sessionId` (e.g., Chromium's `-32001` `"Session with given id not found."`) or never arrive if the renderer died.
  - **Actual:** Line 1392 strictly requires `reply.get("sessionId").map(Value::as_str) == Some(Some(&session))` for every page-bound entry, and `self.valid = true` is only reached when `remaining == 0` (line 1415). A missing reply blocks until the transport deadline (`cdp_read_failed`), and a session-less `-32001` error fails with `foreign_or_failed_reply`; both leave `self.valid = false`, permanently breaking the browser's CDP pipe instead of recovering with `stale_target`.
