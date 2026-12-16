---
kind: report
target: wiki
title: "Bake-off B — src/cdp.rs (GeminiTask)"
role: reviewer
---

- **Start time (UTC):** `2026-12-16T10:49:57Z`
- **End time (UTC):** `2026-12-16T10:56:12Z`
- **Commit SHA:** `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module:** `src/cdp.rs`

## TL;DR

`src/cdp.rs` is tightly engineered around bounded deadlines, explicit document/world identity bracketing, and fail-closed CDP transport validation, with no blockers found. Three concrete defects were verified at `80865eed7552de393e5fb2d4ee1224b9a18970d6`:

1. **Major:** `Port::exchange` stalls until transport timeout and permanently poisons `Port.valid = false` when `Page.handleJavaScriptDialog` triggers `Target.detachedFromTarget` (after the RPC reply) or `Page.frameNavigated` / `Page.frameDetached` (before `Page.javascriptDialogClosed`).
2. **Minor:** `ProfilePort::sample_document` disables `Emulation.setFocusEmulationEnabled` on the active session and fails to restore it on early `?` error paths, leaking focus-emulation state unlike `ProfilePort::unemulated`.
3. **Minor:** `ProfilePort::sample_owned_tabs` swallows a fatal transport error (`self.port.valid == false`) from `ReadQuery::Window` when `Target.targetDestroyed` arrived in the same exchange, downgrading it to retryable `rotated_document` (or `Ok(false)` in `prove_raster_readback`).

## Findings

### 1. `Port::exchange` stalls until timeout and poisons `self.valid` when handling a JS dialog triggers detachment or navigation

- **Concrete trace:**
  - `[CITED] src/cdp.rs:Port::exchange@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1488–1588)
  - `[CITED] src/cdp.rs:Port::receive_event@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1232–1243, 1266–1289)
  - `[CITED] src/cdp.rs:Port::dialog_event@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1163–1170, 1206–1215)
- **Trigger input or sequence:**
  - **Sequence A (detachment after RPC reply):** A page opens a `beforeunload` dialog (or a dialog whose handler closes the tab). The caller invokes `ProfilePort::owned_dialog_input` → `Port::call("Page.handleJavaScriptDialog", {"accept": true})`. `Port::exchange` sets `handling = Some(dialog.serial)` (lines 1488–1492). Chrome sends the RPC reply `{"id": seq, "sessionId": s, "result": {}}` before `Page.javascriptDialogClosed`, so lines 1581–1583 store `acknowledged = Some(res["result"].take())` and `continue`. Chrome then closes the target and sends `Target.detachedFromTarget` for `sessionId: s` (with no subsequent `Page.javascriptDialogClosed`).
  - **Sequence B (navigation before `Page.javascriptDialogClosed`):** Accepting a `beforeunload` or navigation-triggering dialog causes Chrome to emit `Page.frameNavigated` (or `Page.frameDetached`) for the root/dialog frame before `Page.javascriptDialogClosed`. `Port::receive_event` (lines 1266–1289) sets `self.generation += 1; self.dialog = None;`. When `Page.javascriptDialogClosed` arrives afterwards, `Port::dialog_event` (lines 1207–1214) checks `if self.dialog.as_ref().is_some_and(...)`, which is now `false`, and returns `Ok(None)`, so `closed` (line 1524) never becomes `true`.
- **Expected vs. actual behaviour:**
  - **Expected:** In Sequence A, once `Target.detachedFromTarget` arrives for `session` after `acknowledged` is already `Some`, `Port::exchange` should set `self.valid = true` and return `Err(Fault::refuse("stale_target"))`, matching the behaviour when `Target.detachedFromTarget` arrives before the RPC reply (lines 1585–1586). In Sequence B, `Page.javascriptDialogClosed` matching the dialog being handled (or a navigation clearing it after acknowledgement) should complete or return `rotated_document` without stalling or poisoning the healthy pipe.
  - **Actual:** In both sequences, `Port::exchange` has no exit path from the event branch (`if detached && acknowledged.is_some()` is missing, and `self.dialog = None` prevents `closed` from ever turning `true`). Because no second RPC reply for `self.seq` will arrive, the loop blocks in `self.transport.receive(self.owned)?` (line 1499) until `transport.end()` expires (or 256 unrelated events arrive), returning `Err("cdp_read_failed")` (or `cdp_event_limit`) while leaving `self.valid = false` (set at `src/cdp.rs:1129`). This permanently poisons the entire `ProfilePort` pipe (`attachment_lost` on every subsequent call) even though the browser pipe is healthy.
- **Severity:** `major`

### 2. `ProfilePort::sample_document` leaks disabled focus emulation on early error returns

- **Concrete trace:**
  - `[CITED] src/cdp.rs:ProfilePort::sample_document@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3689–3767)
  - `[CITED] src/cdp.rs:ProfilePort::unemulated@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3545–3572)
  - `[CITED] src/cdp.rs:ProfilePort::prove_raster_readback@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5029–5032)
- **Trigger input or sequence:**
  - An owned browser session has an active attached tab (`self.port.session.is_some()`) with `Emulation.setFocusEmulationEnabled(true)` and either multiple tabs or an iframe so `can_fuse(doc)` (`src/cdp.rs:3516`) is `false`.
  - A caller invokes `check_owned_document` → `owned_document` → `sample_document` (e.g., from `prove_raster_readback` at line 5029, which catches `Err("rotated_document")` as `Ok(false)`, or from `deliver_input` at line 5456, which converts post-click errors into `Ok(unproved)`).
  - `sample_document` disables focus emulation at lines 3690–3698 (`Emulation.setFocusEmulationEnabled(false)`), and then exits early via `?` on a recoverable error (such as `rotated_document` from `sample_owned_tabs` at line 3087 or `checked_frame_url` at line 1875, or `foreign_target` at line 3761) while `self.port.valid` remains `true` and `self.port.session` remains attached to the same session.
- **Expected vs. actual behaviour:**
  - **Expected:** Just as `ProfilePort::unemulated` (lines 3558–3565) unconditionally restores `Emulation.setFocusEmulationEnabled(true)` whenever `self.port.valid && self.port.session == session && self.port.dialog.is_none()`, `sample_document` should restore focus emulation on early error exits when the same session remains live.
  - **Actual:** `Emulation.setFocusEmulationEnabled(true)` is only called at line 3764 on the success path. Any early `?` return between lines 3699 and 3762 leaks focus emulation in the disabled state on the live session. Subsequent probes that do not first run `sample_document` to completion (such as the next `field_value` / `field_sample` poll in `prove_raster_readback`, which checks `!document.hasFocus()` at line 4563) fail with `unproved_browser_field` whenever Chrome's omnibox holds focus.
- **Severity:** `minor`

### 3. `ProfilePort::sample_owned_tabs` swallows fatal transport errors from `ReadQuery::Window` when a target is destroyed mid-exchange

- **Concrete trace:**
  - `[CITED] src/cdp.rs:ProfilePort::sample_owned_tabs@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3050–3088)
  - `[CITED] src/cdp.rs:ProfilePort::prove_raster_readback@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5029–5032)
- **Trigger input or sequence:**
  - `sample_owned_tabs` iterates `tabs.candidates()` with one remaining tab `id` and calls `self.port.read_query(ReadQuery::Window(&id))` (line 3050).
  - During `Port::exchange`, Chrome sends `Target.targetDestroyed` for `id` (`receive_event` → `tabs.remove(id)`, so `tabs.eligible(&id)` becomes `false`), and then the pipe hits EOF or times out before replying, causing `read_query` to return `Err("cdp_read_failed")` with `self.port.valid == false`.
  - Line 3052 checks `if result.is_err() && !tabs.eligible(&id) { continue; }` without checking `self.port.valid` (unlike line 3068 sixteen lines below, which explicitly guards with `if self.port.valid && !self.port.tabs.as_ref().unwrap().contains(&id)`).
- **Expected vs. actual behaviour:**
  - **Expected:** When `self.port.valid` is `false`, `sample_owned_tabs` should immediately propagate the transport error (`cdp_read_failed` / `invalid_cdp_frame`) via `result?` without mutating `self.tab_view`.
  - **Actual:** Line 3052 swallows the fatal transport error via `continue`, exits the loop with `pages` empty, overwrites `self.tab_view = []` (line 3086), and returns `Err(Fault::refuse("rotated_document"))` (line 3087). Callers that treat `rotated_document` as non-fatal—such as `prove_raster_readback` (line 5030, returning `Ok(false)`)—mask the fatal pipe failure instead of aborting immediately.
- **Severity:** `minor`
