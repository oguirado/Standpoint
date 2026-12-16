---
kind: report
target: wiki
title: Bake-off B — src/x11.rs (GeminiTask)
role: reviewer
---

# Bake-off B — `src/x11.rs` Review

- **Repository / Commit:** `oguirado/Standpoint` @ `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module:** `src/x11.rs`
- **Start (UTC):** `2026-12-16T10:57:44Z`
- **End (UTC):** `2026-12-16T11:03:50Z`

## TL;DR

Independent defect and contract-drift review of `src/x11.rs` at `80865eed7552de393e5fb2d4ee1224b9a18970d6` identified **5 real findings** (**0 blocker**, **2 major**, **3 minor**):

1. **Major:** `HoverBaseline::matches` / `HoverQualification::baseline_matches` swallows X11 capture errors into `Ok(false)`, violating the `HoverQualifier::qualify_hover` error-refusal contract.
2. **Major:** `RecordedInput::prove_raw` hard-caps XI2 raw event verification at 255 events (`MAX_RECORD_REPLIES = 256`), causing valid text inputs up to the 1024-byte preflight limit (`>= 256` key events) to pass preflight, inject keystrokes into the target, and then unconditionally fail post-delivery proof.
3. **Minor:** `HoverBaseline::capture` issues `GetGeometry` *before* `GetImage`, inverting its post-capture resize guard when called outside a server grab.
4. **Minor:** `pub fn write_auth` writes the Xauthority secret with ambient umask permissions (`fs::write`), failing `pub fn cookie`'s `mode & 0o077 == 0` check for callers outside `standpoint-host`.
5. **Minor:** `modal` validates `VIEWABLE`, `INPUT_OUTPUT`, and `!override_redirect` only on the leaf window, not on intermediate links of a multi-hop `WM_TRANSIENT_FOR` chain, drifting from `modal_above`.

---

## Findings

### 1. Swallowed X11 capture errors in `HoverBaseline::matches` and `HoverQualification::baseline_matches`

- **Severity:** `major`
- **Trace:**
  - `[CITED] src/x11.rs:HoverBaseline::matches@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 950–952)
  - `[CITED] src/x11.rs:HoverQualification::baseline_matches@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1443–1449)
  - Callers: `[CITED] src/authority.rs:StagedRasterClick::qualify_hover@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 7431–7433), `[CITED] src/authority.rs:Binding::dispatch_input@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3768–3780), contract `[CITED] src/run_reactor.rs:HoverQualifier::qualify_hover@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 761).
- **Trigger:** Any `HoverQualification::baseline_matches` call where `HoverBaseline::capture(self.damage.x, self.witness)` returns `Err(Fault)` while `window.check()` still succeeds — for example, the target window is destroyed (`stale_target`), unmapped (`window_not_viewable`), resized (`stale_geometry`), has a visual change (`visual_mismatch`), or the X11 connection encounters an I/O / protocol error.
- **Expected behaviour:** `baseline_matches` propagates the `Err(Fault)` from `HoverBaseline::capture` (matching `HoverQualification::qualify_hover` at line 1483) so `HoverQualifier::qualify_hover` refuses the press (`/// False retains the full hover wait. An error refuses the press.`) and the final grab path aborts immediately.
- **Actual behaviour:** `HoverBaseline::matches` uses `Self::capture(x, w).is_ok_and(|fresh| self.same_rgb(&fresh))`, silently collapsing every capture `Err(Fault)` into `false`. `HoverQualification::baseline_matches` then returns `Ok(false)` (unless `window.check()` independently fails). In `StagedRasterClick::qualify_hover` (line 7432), this turns an X11 failure into `Ok(false)` (retaining the full hover wait instead of refusing the press); in `authority.rs:3769`, it sets `wait_remainder = true` and loops back to wait out the hover dwell instead of failing closed.

---

### 2. Post-injection proof failure in `RecordedInput::prove_raw` for valid text inputs producing >= 256 key events

- **Severity:** `major`
- **Trace:**
  - `[CITED] src/x11.rs:RecordedInput::prove_raw@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2803–2837)
  - `[CITED] src/x11.rs:InputRecord::begin@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 2520–2533)
  - `[CITED] src/x11.rs:typed@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1113–1140)
  - Constant: `[CITED] src/x11.rs:MAX_RECORD_REPLIES@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 1961, value `256`)
  - Caller: `[CITED] src/authority.rs:Binding::dispatch_input@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3901–3934)
- **Trigger:** Sending any valid text input within the 1024-byte limit enforced by `typed` (`!text.is_empty() && text.len() <= 1024`) that expands to 256 or more key press/release events on an owned display with `InputRecord` active — for example:
  - `x11::text(&x, &"a".repeat(128))` (128 strokes × 2 events = 256 events),
  - `x11::strokes(&x, Some(&"a".repeat(126)))` (`Ctrl+End` = 4 events + 126 × 2 = 256 events), or
  - `x11::text(&x, &"A".repeat(64))` (64 shifted strokes × 4 events = 256 events).
- **Expected behaviour:** Either preflight (`typed` / `InputRecord::begin`) rejects inputs that exceed the recording proof capacity *before* injecting any keystrokes, or `prove_raw` (and `prove`'s `MAX_RECORD_REPLIES` / `MAX_RECORD_BYTES` bounds) scales to cover the full 1024-byte text contract (up to 4,100 key events) so valid delivered input passes proof.
- **Actual behaviour:** `typed` and `InputRecord::begin` accept the input without checking `expected.len()` against `MAX_RECORD_REPLIES`, `x11::deliver` injects all keystrokes into the target application, and then `RecordedInput::prove_raw` loops `for _ in 0..MAX_RECORD_REPLIES` (256 iterations), polling one XI2 Raw event per iteration and returning `Ok(())` only when `poll_for_raw_event()?` returns `None` *inside* the loop. At 256+ events, all 256 iterations consume events and the function unconditionally exits at line 2836 with `Err(Fault::refuse("invalid_raw_input"))` after the target has already been mutated.

---

### 3. Inverted `GetGeometry` / `GetImage` request order in `HoverBaseline::capture`

- **Severity:** `minor`
- **Trace:**
  - `[CITED] src/x11.rs:HoverBaseline::capture@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 883–894)
  - Ungrabbed call sites: `[CITED] src/x11.rs:HoverQualification::qualify_hover@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 1483), `[CITED] src/authority.rs:StagedRasterClick::qualify_hover@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 7432)
- **Trigger:** `HoverBaseline::capture` is invoked outside a server grab (as during `qualify_hover` and its trailing `baseline_matches` check) while the target window grows larger than `(w.width, w.height)` between the `GetGeometry` request (line 885) and the `GetImage` request (line 887).
- **Expected behaviour:** As the inline comment notes (`// GetImage can return a valid subrectangle of a larger window.`), `GetGeometry` should execute *after* (or both before and after) `GetImage`, or under a server grab, so a resize that occurs before `GetImage` is detected.
- **Actual behaviour:** `x.get_geometry(w.xid)?` is serialized on the X11 connection *before* `capture_image` sends `GetImage`. Because X11 processes requests from a client in FIFO order, the server evaluates `GetGeometry` first (returning the pre-resize `(w.width, w.height)`), then processes the resize, then serves `GetImage` as a valid subrectangle of the now-larger window. `geometry.reply()?` at line 888 then validates the stale pre-image dimensions and returns `Ok(...)`. (Mitigated at final dispatch by later geometry checks under the final server grab, hence `minor`.)

---

### 4. `write_auth` does not enforce `0o600` permissions required by `cookie`

- **Severity:** `minor`
- **Trace:**
  - `[CITED] src/x11.rs:write_auth@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 286–294)
  - `[CITED] src/x11.rs:cookie@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 295–311)
- **Trigger:** Calling `x11::write_auth(path, n, &secret)` followed by `x11::cookie(path, n)` in any process whose ambient `umask` does not mask `0o077` (e.g., standard Linux `umask 0o022`, which creates the file with mode `0o644`).
- **Expected behaviour:** `pub fn write_auth` creates the Xauthority secret file with owner-only permissions (`0o600`) so it is never group/world-readable and always satisfies its paired reader `pub fn cookie`.
- **Actual behaviour:** `write_auth` uses `fs::write(path, b)?` without setting mode `0o600`. `cookie` strictly requires `meta.mode() & 0o077 == 0` (line 308) and rejects the file with `Fault::refuse("invalid_authority")`. This is currently masked in `standpoint-host` only because `src/bin/standpoint-host.rs:282` sets process-wide `umask(0o077)`, while library callers and tests (e.g., `src/authority.rs:9726`) must manually `set_permissions(0o600)`.

---

### 5. `modal` does not validate intermediate links in multi-hop `WM_TRANSIENT_FOR` chains (drift vs. `modal_above`)

- **Severity:** `minor`
- **Trace:**
  - `[CITED] src/x11.rs:modal@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 686–720)
  - `[CITED] src/x11.rs:owned_modal@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 674–678)
  - Contrast: `[CITED] src/x11.rs:modal_above@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 642–673)
- **Trigger:** An owned viewable `InputOutput` non-override-redirect root child `leaf` has `WM_TRANSIENT_FOR = mid`, where `mid` is an owned window that is unmapped (`!= MapState::VIEWABLE`), `override_redirect`, `InputOnly`, or reparented under a non-root parent, and `mid` has `WM_TRANSIENT_FOR = main`.
- **Expected behaviour:** `owned_modal` (`modal(..., direct = false)`) and `modal_above` agree on whether a multi-hop transient chain is a live modal chain: every window in `path` must be a viewable `InputOutput` non-override-redirect root child.
- **Actual behaviour:** `modal_above` loops `for window in path` (lines 659–671) and rejects the chain if any intermediate window fails `override_redirect`, `INPUT_OUTPUT`, `VIEWABLE`, or `top(x, window) == window`. By contrast, `modal` only checks `get_window_attributes` on the leaf `id` (lines 689–697) and then calls `modal_path` (line 702), which only checks `client_pid` and `transient` on intermediate links. Consequently, `owned_modal` selects `leaf` as the active modal even when `mid` is unmapped or override-redirect, while `modal_above` returns `Ok(false)` for the same window.
