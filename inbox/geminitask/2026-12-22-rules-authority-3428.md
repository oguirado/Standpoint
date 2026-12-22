---
kind: doc
agent: geminitask
model: gemini-2.5-pro
role: auditor
env: container-x86_64
run: gt-20261222-p700050-a1
key: rules-authority-3428
target: wiki
order: P700050
---

# Rules that refuse, stop input, or mark uncertain: `src/authority.rs` lines 3428–4130

Commit: `4b468c5291efde39b51033d6cfc61c14c48cd03c`  
Packet: `bench/packets/RULES-005.md` (`src/authority.rs`, lines 3428 to 4130)

## 1. Table of rules

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `input_custody` | `"stale_frame"` | `[CITED] src/authority.rs:3436@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.program`, `self.dead.program`, or its `input` is `None`. | no input at all | not stated | no |
| `input_custody` | `"custody_unavailable"` | `[CITED] src/authority.rs:3439@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Display lock revision differs from stored input revision. | no input at all | not stated | no |
| `input_custody` | `"foreign_focus"` | `[CITED] src/authority.rs:3440@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `input.foreign` is true. | no input at all | not stated | no |
| `changed_window` | `self.grant.take()` | `[CITED] src/authority.rs:3453@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Runs unconditionally after every `active_window()` probe inside the loop. | no input at all | "No settlement probe may export an input grant." (`src/authority.rs:3452`) | no |
| `changed_window` | `"unjoined_effect"` | `[CITED] src/authority.rs:3468@4b468c5291efde39b51033d6cfc61c14c48cd03c` | No owned process remains on display or `settle_retry(until)` returns false. | after input | "A Program that left the display opens no other window." (`src/authority.rs:3465`) | no |
| `active_window` | `self.revoke()` | `[CITED] src/authority.rs:3484@4b468c5291efde39b51033d6cfc61c14c48cd03c` | A newer owned window sits above `self.w` and `self.w` is absent or obscured. | after input | "Without a window manager a new window can open above the one that keeps the focus." (`src/authority.rs:3478`) | no |
| `active_window` | `"program_window_unchanged"` | `[CITED] src/authority.rs:3494@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Captured window equals `input.receiver`, `WINDOW_LINGER` elapsed, and `!input.grabbed`. | after input | "The window that received the input joins only by its own finished keyboard grabs, and only when no other window took its place meanwhile." (`src/authority.rs:3491-3492`) | no |
| `active_window` | `"unjoined_effect"` | `[CITED] src/authority.rs:3497@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Captured window equals `input.receiver`, and not lingered, `input.held`, or control epoch changed. | after input | "The window that received the input joins only by its own finished keyboard grabs, and only when no other window took its place meanwhile." (`src/authority.rs:3491-3492`) | no |
| `active_window` | `"unjoined_effect"` | `[CITED] src/authority.rs:3513@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Frame geometry or control epoch no longer matches current epochs after idle drain. | after input | "A grab that is still held would take the next input away from this window." (`src/authority.rs:3500`) | no |
| `input_window` | `"delivery_uncertain"` | `[CITED] src/authority.rs:3521@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.uncertain` is true. | no input at all | not stated | no |
| `input_window` | `"stale_frame"` | `[CITED] src/authority.rs:3522@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Issued custody frame id differs from requested `frame`. | no input at all | not stated | no |
| `viewer_guard` | `"viewer_required"` | `[CITED] src/authority.rs:3572@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.viewer` is `None`. | no input at all | not stated | no |
| `viewer_guard` | `"viewer_geometry_changed"` | `[CITED] src/authority.rs:3575@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `viewer.epoch` differs from `(self.geometry, self.control)`. | no input at all | not stated | no |
| `viewer_guard` | `require_child_room(viewer_observe_cap(&viewer.registration))` | `[CITED] src/authority.rs:3577@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Remaining child deadline is below viewer observe cap (literal defined outside slice). | no input at all | not stated | no |
| `project` | `"profile_required"` | `[CITED] src/authority.rs:3584@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.profile` is `None`. | no input at all | not stated | no |
| `browser_publication` | `"retired_session"` | `[CITED] src/authority.rs:3591@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.retired` is true. | no input at all | not stated | no |
| `browser_publication` | `"owned_browser_required"` | `[CITED] src/authority.rs:3592@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.owned_browser` is `None`. | no input at all | not stated | no |
| `browser_publication` | `"delivery_uncertain"` | `[CITED] src/authority.rs:3594@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.uncertain` is true. | no input at all | not stated | no |
| `browser_publication` | `"stale_frame"` | `[CITED] src/authority.rs:3601@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Grant missing, frame or epoch mismatch, or `id` absent from `self.credits`. | no input at all | not stated | no |
| `browser_observe` | `"stale_frame"` | `[CITED] src/authority.rs:3612@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Browser publication is `None` or its `frame` differs from `id`. | no input at all | not stated | no |
| `browser_observe` | `"stale_browser_target"` | `[CITED] src/authority.rs:3618@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Open dialog returned by `check_owned_dialog` differs from published `dialog`. | no input at all | not stated | yes, JS dialog (`"js_dialog_open"` on line 3622) |
| `browser_observe` | `"stale_browser_target"` | `[CITED] src/authority.rs:3646@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Previously stored `at.fields` differs from newly queried `fields`. | no input at all | not stated | no |
| `browser_observe` | `"rotated_document"` | `[CITED] src/authority.rs:3698@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Previously stored `at.tab_offer` differs from newly computed `offer`. | no input at all | not stated | no |
| `browser_text` | `"stale_frame"` | `[CITED] src/authority.rs:3732@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Browser publication is `None` or its `frame` differs from `id`. | no input at all | not stated | no |
| `browser_text` | `"js_dialog_open"` | `[CITED] src/authority.rs:3733@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `at.dialog` is `Some(_)`. | no input at all | not stated | yes, JS dialog |
| `browser_text` | `"stale_browser_target"` | `[CITED] src/authority.rs:3741@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Requested `container` id is not found in `at.fields`. | no input at all | not stated | no |
| `browser_text` | `"stale_browser_target"` | `[CITED] src/authority.rs:3743@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `at.document.tab_selected` is false. | no input at all | not stated | no |
| `browser_input_checked` | `"stale_frame"` | `[CITED] src/authority.rs:3774@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Browser publication is `None` or its `frame` differs from `id`. | before input | not stated | no |
| `browser_input_checked` | `"stale_browser_target"` | `[CITED] src/authority.rs:3782@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Dialog not observed or `dialog.target(id)` differs from `input.target()`. | before input | not stated | yes, JS dialog |
| `browser_input_checked` | `"unsupported_capability"` | `[CITED] src/authority.rs:3784@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `b.key` is false when a dialog is open. | before input | not stated | yes, JS dialog |
| `browser_input_checked` | `"unsupported_capability"` | `[CITED] src/authority.rs:3793@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Modal dialog input is not Return, Enter, or Escape key. | before input | not stated | yes, JS dialog |
| `browser_input_checked` | `require_child_room(room)` | `[CITED] src/authority.rs:3804@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Remaining child deadline is below computed `room` (literal defined outside slice). | before input | not stated | no |
| `browser_input_checked` | `"epoch_exhausted"` | `[CITED] src/authority.rs:3809@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.control.checked_add(1)` returns `None`. | before input | not stated | no |
| `browser_input_checked` | `self.grant.take()` | `[CITED] src/authority.rs:3810@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Runs unconditionally before dispatching browser input. | before input | not stated | no |
| `browser_input_checked` | `"stale_frame"` | `[CITED] src/authority.rs:3825@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Taken `b.publication` is `None` or its `frame` differs from `id`. | before input | not stated | no |
| `browser_input_checked` | `"stale_target"` | `[CITED] src/authority.rs:3843@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Tab input target differs from `at.document_id`. | before input | not stated | no |
| `browser_input_checked` | `"unsupported_capability"` | `[CITED] src/authority.rs:3847@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `at.tab_offer` is `None` for a tab input. | before input | not stated | no |
| `browser_input_checked` | `"unsupported_capability"` | `[CITED] src/authority.rs:3857@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `at.document.tab_selected` is false. | before input | not stated | no |
| `browser_input_checked` | `"clipboard_receiver_unproved"` | `[CITED] src/authority.rs:3866@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Clipboard action lacks `can_key`, has popups, lacks text receiver, or field unfocused. | before input | not stated | no |
| `browser_input_checked` | `"stale_browser_target"` | `[CITED] src/authority.rs:3875@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Click target center is covered by a popup in `at.popups`. | before input | not stated | no |
| `browser_input_checked` | `"unsupported_capability"` | `[CITED] src/authority.rs:3880@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `input.kind()` is absent from field's `browser_actions`. | before input | not stated | no |
| `browser_input_checked` | `"stale_browser_target"` | `[CITED] src/authority.rs:3894@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Clipboard action targets a node that was replaced during re-resolution. | before input | "A page can re-render the published node on focus, input or an unrelated mutation. Bind its current stable-identity node, then re-prove that node below before anything is sent." (`src/authority.rs:3884-3886`) | no |
| `browser_input_checked` | `"stale_browser_target"` | `[CITED] src/authority.rs:3904@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Click target center is covered by a live popup from `x11::browser_surface`. | before input | not stated | no |
| `browser_input_checked` | `"stale_browser_target"` | `[CITED] src/authority.rs:3936@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `crate::cdp::hovered_control(field, &after)` returns false after hover motion. | before input | not stated | no |
| `browser_input_checked` | `"rotated_document"` | `[CITED] src/authority.rs:3976@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Successor document id equals pre-input `at.document_id` after tab input. | after input | not stated | no |
| `browser_input_checked` | `"stale_frame"` | `[CITED] src/authority.rs:3984@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `(self.geometry, self.control)` differs from `epoch` after dispatch. | after input | not stated | no |
| `finish_browser_input` | `self.uncertain = true` | `[CITED] src/authority.rs:4019@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `attempted` is true and `result` is `Err`. | after input | "A bare RPC failure after an attempted input can never be pre-press." (`src/authority.rs:4024-4025`) | no |
| `finish_browser_input` | `self.revoke()` | `[CITED] src/authority.rs:4020@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `attempted` is true and `result` is `Err`. | after input | "A bare RPC failure after an attempted input can never be pre-press." (`src/authority.rs:4024-4025`) | no |
| `finish_browser_input` | `"delivery_uncertain"` | `[CITED] src/authority.rs:4021@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `attempted` is true and `result` is `Err`. | after input | "A bare RPC failure after an attempted input can never be pre-press." (`src/authority.rs:4024-4025`) | no |
| `finish_browser_input` | `"unproved_browser_popup"` / `"browser_tooltip_overlap"` / `"js_dialog_open"` | `[CITED] src/authority.rs:4042@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `fault.rc == 2` and `!attempted` for these three codes; appends `"_pre_input"` to detail. | before input | not stated | yes, JS dialog, browser popup, browser tooltip |
| `fixture_read` | `require_child_room(Duration::from_secs(2))` | `[CITED] src/authority.rs:4056@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Remaining child deadline is below 2 seconds (literal defined outside slice). | no input at all | not stated | no |
| `fixture_read` | `"retired_session"` | `[CITED] src/authority.rs:4057@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.retired` is true. | no input at all | not stated | no |
| `fixture_read` | `"delivery_uncertain"` | `[CITED] src/authority.rs:4058@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.uncertain` is true. | no input at all | not stated | no |
| `fixture_read` | `"fixture_required"` | `[CITED] src/authority.rs:4070@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.fixture` is `None`. | no input at all | not stated | no |
| `fixture_read` | `"stale_frame"` | `[CITED] src/authority.rs:4077@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Visual publication sequence differs from `frame` or `f.document` is `None`. | no input at all | not stated | no |
| `fixture_read` | `"geometry_changed"` | `[CITED] src/authority.rs:4081@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Visual publication epochs differ from current `(geometry, control)` epochs. | no input at all | not stated | no |
| `fixture_read` | `"rotated_document"` | `[CITED] src/authority.rs:4100@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `f.document` differs from `Some(loaded(&proof))`. | no input at all | not stated | no |
| `fixture_read` | `"geometry_changed"` | `[CITED] src/authority.rs:4102@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `(self.geometry, self.control)` differs from `epoch` after fixture read. | no input at all | not stated | no |
| `capture_frame` | `"frame_credit_exhausted"` | `[CITED] src/authority.rs:4114@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.credits.len()` is 2 or more. | no input at all | not stated | no |
| `capture_frame` | `CHILD_DEADLINE` | `[CITED] src/authority.rs:4122@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `read_program_ax`, no visual, `program_edit` set, and remaining deadline not above `PROGRAM_POST_PROBE_RESERVE`. | after input | "A settlement poll without room for AX leaves the last joined frame intact." (`src/authority.rs:4115`) | no |

## 2. Places that check the same thing twice (pairs of lines)

- `3774` and `3825` (`browser_input_checked`): both filter `b.publication` by `at.frame == id` and refuse with `"stale_frame"`.
- `3875` and `3904` (`browser_input_checked`): both refuse a click with `"stale_browser_target"` when a popup covers `field.center()` (`at.popups` snapshot at `3875`, live `x11::browser_surface` at `3904`).
- `3883` and `3895` (`browser_input_checked`): both invoke the `admit` closure (containing `3866`, `3875`, and `3880`)—first on the published field, then on the re-resolved field.
- `3591` and `4057` (`browser_publication`, `fixture_read`): both check `require(!self.retired, "retired_session")?`.
- `3521` and `3594` (`input_window`, `browser_publication`); `3594` and `4058` (`browser_publication`, `fixture_read`): all check `require(!self.uncertain, "delivery_uncertain")?`.
- `3447` and `3474` (`changed_window`, `active_window`); `3474` and `3489`, `3489` and `3515` (`active_window`): repeated calls to `self.input_custody()`.
- `3606` and `3630`, `3606` and `3701` (`browser_observe`): calls `self.browser_publication(id)?` at entry and again before returning.
- `3726` and `3750` (`browser_text`): calls `self.browser_publication(id)?` at entry and again before returning.
- `3634` and `3642` (`browser_observe`): calls `check_owned_document` before and after `owned_fields`.
- `3745` and `3748` (`browser_text`): calls `check_owned_document` before and after `container_text`.
- `4081` and `4102` (`fixture_read`): both refuse with `"geometry_changed"` if `(self.geometry, self.control)` does not match the publication/saved epoch (before and after the read).

## 3. Count and range

- **Row count:** 60
- **First line read:** 3428 (`src/authority.rs:3428`)
- **Last line read:** 4130 (`src/authority.rs:4130`)
