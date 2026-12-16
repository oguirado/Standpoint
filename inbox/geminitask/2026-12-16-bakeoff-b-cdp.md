---
kind: report
target: wiki
title: Bake-off B — src/cdp.rs (GeminiTask)
role: reviewer
---

- **Pinned commit:** `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module:** `src/cdp.rs`
- **Start (UTC):** `2026-12-16T10:48:57Z`
- **End (UTC):** `2026-12-16T10:55:18Z`

## TL;DR

Independent defect and contract-drift review of `src/cdp.rs` (and its callers in `src/authority.rs`, `src/environment.rs`, and `contracts/tool-map.v1.json`) at `80865eed7552de393e5fb2d4ee1224b9a18970d6`. Found **6 real defects** (**0 blocker, 2 major, 4 minor**):

- **2 major:** permanent observation deadlock when a JS modal dialog opens after any post-observation navigation or `pushState`; and leaked Chromium CDP sessions when `Target.detachFromTarget` hits `child_deadline` while leaving `Port.valid == true`.
- **4 minor:** swallowed transport/deadline/dialog errors via `.ok()` on `BrowserInput::Copy`; missing `"searchbox"` AX role in `element_projection`'s `text_of` gate despite explicitly admitting `<input type="search">`; leaked `Emulation.setFocusEmulationEnabled(false)` on failure paths in `sample_document`; and cleared `Port.root_frame` on failure paths in `owned_root`.

## Findings

### 1. Post-navigation / `pushState` JS modal dialog permanently wedges observation (`major`)

- **Trace:** `[CITED] src/cdp.rs:ProfilePort::capture_document@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3405–3433), with `[CITED] src/cdp.rs:Port::receive_event@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1266–1289), `[CITED] src/cdp.rs:ProfilePort::sample_document@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 3783), `[CITED] src/cdp.rs:ProfilePort::dialog_for@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3372–3396), and caller `[CITED] src/authority.rs:Binding::sample_frame@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3102–3106).
- **Trigger:**
  1. An owned browser completes a normal `observe` on Page A (`docA.world > 0`, `docA.root.generation == G`). `sample_document` clears `self.pending_doc = None` (line 3783), and `authority.rs` stores `b.current_document = Some(docA)`.
  2. Page A navigates to Page B (or calls `history.pushState`/`replaceState`) and opens a JS modal (`alert`/`confirm`/`prompt`) before the next `observe`.
  3. `Port::receive_event` handles `Page.frameNavigated` / `Page.navigatedWithinDocument` by incrementing `self.port.generation` to `G + 1` (line 1287), and then handles `Page.javascriptDialogOpening` by recording `self.port.dialog = Some(dialog)` with `dialog.generation == G + 1` (lines 1188, 1203).
  4. The next `observe` calls `b.port.capture_document(surface, Some(&docA))` followed by `b.port.check_owned_dialog(surface, &before)`.
  5. Inside `capture_document`, `self.port.dialog` is `Some(...)` (or `owned_document` returns `Err("js_dialog_open")`). Line 3416 (`if let Some((pending, Some(serial))) = &self.pending_doc`) does not run because `self.pending_doc` is `None`. Lines 3428–3431 return `previous.filter(|doc| doc.world != 0)` — i.e., stale `docA` (`generation == G`).
  6. `check_owned_dialog` → `dialog_for(&docA)` checks `dialog.generation == doc.root.generation && self.port.generation == doc.root.generation` (lines 3388–3389), which fails (`G + 1 != G`) with `Fault::refuse("stale_browser_target")`.
- **Expected:** `capture_document` detects that `previous` does not match the active dialog's generation/target/frame and re-samples a paused-renderer `OwnedDocument` via `sample_pending_dialog`, allowing `observe` to publish the modal so the caller can dismiss it with `owned_dialog_input`.
- **Actual:** `capture_document` repeatedly returns stale `docA`, `check_owned_dialog` fails with `stale_browser_target`, `b.current_document` is never updated, and `self.port.dialog` remains open while the renderer is paused — permanently deadlocking every subsequent `observe` on that session.

### 2. Leaked Chromium CDP sessions when `Target.detachFromTarget` hits `child_deadline` (`major`)

- **Trace:** `[CITED] src/cdp.rs:ProfilePort::bracket@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5758–5764), `[CITED] src/cdp.rs:ProfilePort::visible@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2987–2993), `[CITED] src/cdp.rs:ProfilePort::sample_document@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3709–3717), and `[CITED] src/cdp.rs:Port::session_rpc@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1112–1129).
- **Trigger:**
  1. `ProfilePort::bracket` (via `project` → `bind_target`), `ProfilePort::visible` (via `attach_page`), or `ProfilePort::sample_document` (switching targets) holds an attached flattened CDP session `sid`.
  2. The transport deadline expires (`Instant::now() >= self.port.transport.end()`) right before a CDP call or before the cleanup `Target.detachFromTarget`.
  3. In `Port::session_rpc`, `self.transport.live()?` (line 1116) returns `Err(Fault::refuse("child_deadline"))` **before** line 1129 (`self.valid = false`), leaving `self.port.valid == true`.
  4. `bracket` (line 5759) and `sample_document` (line 3709) call `self.port.session.take()` and invoke `self.port.rpc("Target.detachFromTarget", {"sessionId": sid}, false)?` (and `visible` does the same for its local `session` at line 2988). That call fails immediately at line 1116 with `child_deadline` without sending `Target.detachFromTarget` and without invalidating the port.
- **Expected:** If cleanup `Target.detachFromTarget` fails for any reason (including `child_deadline`), the port is invalidated (matching `ProfilePort::unemulated` at line 3564: `.inspect_err(|_| self.invalidate())?`) so orphaned sessions cannot accumulate on a reused connection.
- **Actual:** `self.port.valid` stays `true` while `sid` is dropped locally and remains attached in Chromium with `Page.enable` (and in `bracket`/`elements`, `Accessibility.enable`) still active. Subsequent calls on the same `ProfilePort` reset the deadline and reuse the connection while orphaned sessions keep emitting events over the pipe/WebSocket, consuming the 256-message `cdp_event_limit` of future `exchange`/`read_batch` calls.

### 3. `BrowserInput::Copy` swallows `field_value` faults via `.ok()` (`minor`)

- **Trace:** `[CITED] src/cdp.rs:ProfilePort::deliver_input@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5420–5425).
- **Trigger:**
  1. Caller executes `BrowserInput::Copy` or `BrowserInput::Key { keysym: "ctrl+c" }` on a focused editable field with a valid non-empty selection (`copied` is `Some(text)`).
  2. After `surface.guard(...)` (line 5419), `self.field_value(doc, field)` fails with `js_dialog_open`, `child_deadline`, `rotated_document`, `cdp_read_failed`, or `attachment_lost`.
  3. Line 5422 runs `require(self.field_value(doc, field).ok().as_ref() == before.as_ref(), "stale_browser_target")?;`.
- **Expected:** Faults from `self.field_value` propagate directly via `?` (consistent with `insert_raster_text` at line 5074: `require(self.field_value(&proof.document, field)? == *before, "stale_browser_target")?;`).
- **Actual:** `.ok()` silently converts `Err(fault)` into `None`, which compares unequal to `Some(before)` and returns `Fault::refuse("stale_browser_target")`, masking modal, deadline, rotation, and transport faults.

### 4. `element_projection` rejects `<input type="search">` on `text_of` queries due to missing `"searchbox"` AX role (`minor`)

- **Trace:** `[CITED] src/cdp.rs:element_projection@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 6330–6352), contrasted with `[CITED] src/cdp.rs:element_row@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5991–5994) and `[CITED] src/cdp.rs:element_projection@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 6248–6261).
- **Trigger:**
  1. A page contains a visible, enabled, non-readonly `<input type="search" value="query">`, which Chromium exposes in `Accessibility.getFullAXTree` with AX role `"searchbox"`.
  2. `ProfilePort::elements` is called with `select = (Some(id), None)` (`text_of = Some(id)`).
  3. Line 6334 explicitly includes `"search"` in the permitted `INPUT` types for `editable`, and both `element_row` (line 5992) and `owned_fields` (line 6248) accept `"searchbox"`, but line 6343 only checks `matches!(role(i), "textbox" | "combobox")`.
- **Expected:** `<input type="search">` (AX role `"searchbox"`) passes the `text_of` role check consistently with line 6334, `element_row`, and `owned_fields`.
- **Actual:** `require(..., "invalid_selector")` unconditionally rejects any `<input type="search">` exposed as `"searchbox"` with `Fault::refuse("invalid_selector")`.

### 5. `ProfilePort::sample_document` leaks `Emulation.setFocusEmulationEnabled(false)` on failure paths (`minor`)

- **Trace:** `[CITED] src/cdp.rs:ProfilePort::sample_document@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3690–3767), contrasted with `[CITED] src/cdp.rs:ProfilePort::unemulated@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3553–3565).
- **Trigger:**
  1. An owned browser has an active page session with `Emulation.setFocusEmulationEnabled(true)`.
  2. `sample_document` disables focus emulation at line 3691 (`Emulation.setFocusEmulationEnabled(false)`).
  3. A subsequent step before line 3764 fails with a recoverable error while keeping `self.port.valid == true` and the same `self.port.session` (e.g., `sample_owned_tabs` or `checked_frame_url` returns `rotated_document`, or `status["visible"] != true` returns `foreign_target`).
- **Expected:** Focus emulation is restored to `true` on error exit whenever `self.port.valid && self.port.session == session && self.port.dialog.is_none()` (as `ProfilePort::unemulated` does at lines 3558–3565).
- **Actual:** `sample_document` returns `Err(...)` leaving focus emulation disabled on the live session, so any subsequent call that does not first succeed in `sample_document` sees `document.hasFocus() == false` whenever Chrome's omnibox holds focus.

### 6. `ProfilePort::owned_root` clears `Port.root_frame` before validating the frame tree (`minor`)

- **Trace:** `[CITED] src/cdp.rs:ProfilePort::owned_root@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3661–3667), with `[CITED] src/cdp.rs:Port::receive_event@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1272–1289) and `[CITED] src/cdp.rs:ProfilePort::dialog_for@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 3390).
- **Trigger:**
  1. An owned browser has `self.port.root_frame == Some(frame_id)`.
  2. `owned_root` is called (from `visible` at line 2946 or `sample_document` at line 3741), sets `self.port.root_frame = None` at line 3663, and calls `self.port.document_from(&frames, false)?` at line 3664.
  3. `document_from` returns `Err("rotated_document")` (for example, `frame["url"]` is empty mid-navigation at line 1613) while `self.port.valid` remains `true`.
- **Expected:** `self.port.root_frame` is only updated after `document_from` succeeds (or restored on failure).
- **Actual:** `self.port.root_frame` is left `None` on a live session. Until another `owned_root` succeeds, `Port::receive_event` skips root-frame filtering (so subframe navigations bump `self.generation` and clear `self.dialog`), `can_fuse` is disabled, and `dialog_for` fails its `self.port.root_frame.as_deref() == root_frame` check.
