---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: gt-20261222-1816z-p700090
key: rules-authority-6007
target: wiki
order: P700090
---

Source audited: `[CITED] src/authority.rs:6007-6694@4b468c5291efde39b51033d6cfc61c14c48cd03c` (packet `bench/packets/RULES-009.md`).
Enclosing function for lines 6007–6020 checked at `[CITED] src/authority.rs:4607@4b468c5291efde39b51033d6cfc61c14c48cd03c` (`fn dispatch_checked`).
Constant `CHILD_DEADLINE` literal checked at `[CITED] src/authority.rs:64@4b468c5291efde39b51033d6cfc61c14c48cd03c` (`"child_deadline"`).
Constants `PROGRAM_READBACK_PREFIX` (`"readback:"`) and `PROGRAM_READBACK_LIMIT` (`64 * 1024 * 1024`) checked at `[CITED] src/authority.rs:902@4b468c5291efde39b51033d6cfc61c14c48cd03c` and `[CITED] src/authority.rs:904@4b468c5291efde39b51033d6cfc61c14c48cd03c`.
Call sites of `recheck_program_insert` checked at `[CITED] src/authority.rs:14376@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] src/authority.rs:14451@4b468c5291efde39b51033d6cfc61c14c48cd03c`, and `[CITED] src/authority.rs:14539@4b468c5291efde39b51033d6cfc61c14c48cd03c`.

## 1. Refusal, stop-accepting-input, and uncertain/unproved sites

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `dispatch_checked` | `let proved = delivery.is_some_and(\|delivery\| delivery.prove().is_ok());` | `[CITED] src/authority.rs:6012@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Delivery handle is absent or `prove()` fails after X ungrab. | after input | Comment line 6009: "Prove after ungrabbing X, with display custody still held." | no |
| `advance_activation` | `self.holder.ai()?;` | `[CITED] src/authority.rs:6023@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority holder check fails for AI caller. | after input | not stated | no |
| `advance_activation` | `d.idle()?;` | `[CITED] src/authority.rs:6027@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Display lock is not idle. | after input | not stated | no |
| `advance_activation` | `"unjoined_effect"` | `[CITED] src/authority.rs:6028@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Display revision or focus no longer equals activation stamp. | after input | not stated | no |
| `advance_activation` | `"stale_process"` | `[CITED] src/authority.rs:6033@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Main pid missing or start time or executable changed. | after input | not stated | no |
| `advance_activation` | `"unjoined_effect"` | `[CITED] src/authority.rs:6052@4b468c5291efde39b51033d6cfc61c14c48cd03c` | X input focus does not equal activation source focus. | after input | not stated | no |
| `advance_activation` | `x11::input_idle(x, from)` | `[CITED] src/authority.rs:6057@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Input not idle on `from` or event drain fails. | after input | not stated | no |
| `advance_activation` | `a.valid()?;` | `[CITED] src/authority.rs:6061@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Activation fails validity check after input idle probe. | after input | not stated | no |
| `advance_activation` | `x11::owned_pixels(x, w.xid, \|pid\| owned.contains_key(&pid))?;` | `[CITED] src/authority.rs:6062@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Destination window pixels are not owned by `owned` processes. | after input | not stated | no |
| `advance_activation` | `a.valid()?;` | `[CITED] src/authority.rs:6069@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Activation fails validity check after focusing and draining events. | after input | not stated | no |
| `advance_activation` | `"unjoined_effect"` | `[CITED] src/authority.rs:6070@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Focus cut did not reach `FocusCut::Destination`. | after input | not stated | no |
| `advance_activation` | `x11::owned_focus(x, p.main.xid, \|pid\| owned.contains_key(&pid))?;` | `[CITED] src/authority.rs:6071@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Current X focus path not owned by `owned` processes. | after input | not stated | no |
| `advance_activation` | `"unjoined_effect"` | `[CITED] src/authority.rs:6072@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Focus path head or X focus is not `w.xid`. | after input | not stated | no |
| `finish_activation` | `x11::disconnect(&self.x); self.retire();` | `[CITED] src/authority.rs:6099@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `restore_activation` returns an error; disconnects X and retires binding. | after input | not stated | no |
| `finish_activation` | `x11::disconnect(&self.x); self.retire();` | `[CITED] src/authority.rs:6105@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `restore_activation` panics; disconnects X and retires binding. | after input | not stated | no |
| `finish_activation` | `self.uncertain = true; self.revoke();` | `[CITED] src/authority.rs:6114@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Proof closure panicked; marks uncertain, revokes, resumes unwind. | after input | not stated | no |
| `restore_activation` | `drained?;` | `[CITED] src/authority.rs:6149@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Draining events failed, including deferred `stale_target` error. | after input | not stated | no |
| `restore_activation` | `a.valid()?;` | `[CITED] src/authority.rs:6150@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Activation fails validity check during restore proof. | after input | not stated | no |
| `restore_activation` | `self.holder.ai()?;` | `[CITED] src/authority.rs:6151@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority holder check fails during restore proof. | after input | not stated | no |
| `restore_activation` | `custody.idle()?;` | `[CITED] src/authority.rs:6152@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Display custody lock is not idle during restore proof. | after input | not stated | no |
| `restore_activation` | `"unjoined_effect"` | `[CITED] src/authority.rs:6153@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Custody stamp, cut, focus, revert, destination, or epochs mismatch. | after input | not stated | no |
| `restore_activation` | `p.pixels(x, w, owned)?;` | `[CITED] src/authority.rs:6166@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Window pixels fail ownership check in `restore_activation`. | after input | not stated | no |
| `restore_activation` | `a.check_competitors(x, expected_dialog)?;` | `[CITED] src/authority.rs:6168@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Competing windows disagree with `expected_dialog`. | after input | not stated | yes (`expected_dialog`) |
| `restore_activation` | `"unjoined_effect"` | `[CITED] src/authority.rs:6169@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Direct modal window does not equal `expected_dialog`. | after input | not stated | yes (`direct_modal`, `expected_dialog`) |
| `restore_activation` | `own_popups(x, w, &owners)?;` | `[CITED] src/authority.rs:6173@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Popup ownership check fails for `w`. | after input | not stated | yes (`own_popups`) |
| `restore_activation` | `"unjoined_effect"` | `[CITED] src/authority.rs:6174@4b468c5291efde39b51033d6cfc61c14c48cd03c` | X input focus changed during restore proof. | after input | not stated | no |
| `focus_program` | `"not_program"` | `[CITED] src/authority.rs:6208@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding has no associated program. | before input | Doc comment line 6205: "Give display focus back to this program" | no |
| `focus_program` | `self.holder.ai()?;` | `[CITED] src/authority.rs:6209@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority holder check fails before focusing program. | before input | not stated | no |
| `focus_program` | `"delivery_uncertain"` | `[CITED] src/authority.rs:6210@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding is already marked `self.uncertain`. | before input | not stated | no |
| `focus_program` | `self.retire();` / `self.revoke();` | `[CITED] src/authority.rs:6212@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Retires if X disconnected, else revokes grant after focus attempt. | after input | not stated | no |
| `focus_program_at` | `"stale_focus"` | `[CITED] src/authority.rs:6222@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Control epoch does not equal requested `epoch`. | before input | not stated | no |
| `focus_program_at` | `d.idle()?;` | `[CITED] src/authority.rs:6226@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Display lock is not idle before focusing program. | before input | not stated | no |
| `focus_program_at` | `"stale_focus"` | `[CITED] src/authority.rs:6227@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Display revision or focus no longer equals `p.focus`. | before input | not stated | no |
| `focus_program_at` | `"stale_focus"` | `[CITED] src/authority.rs:6245@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Geometry or control epoch changed while draining events. | before input | not stated | no |
| `focus_program_at` | `"stale_focus"` | `[CITED] src/authority.rs:6249@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Current program focus path differs from `p.path`. | before input | not stated | no |
| `focus_program_at` | `"stale_window"` | `[CITED] src/authority.rs:6254@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Chosen modal target is absent from `windows.live`. | before input | not stated | yes (`owned_modal`) |
| `focus_program_at` | `same_target(&w, &p.main)?;` / `same_target(&w, &self.w)?;` | `[CITED] src/authority.rs:6257@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Target drawable disagrees with stored `p.main` or `self.w`. | before input | not stated | no |
| `focus_program_at` | `"foreign_focus"` | `[CITED] src/authority.rs:6264@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Focus is on non-root window outside display members. | before input | Comment line 6206: "Foreign focus or overlap refuses." Comment line 6263: "Focus may leave only the root or a window of the display's members." | no |
| `focus_program_at` | `x11::owned_pixels(x, target, \|pid\| owned.contains_key(&pid))?;` | `[CITED] src/authority.rs:6268@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Target pixels overlapped or not owned by `owned` processes. | before input | Comment line 6206: "Foreign focus or overlap refuses." | no |
| `focus_program_at` | `"stale_focus"` | `[CITED] src/authority.rs:6310@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Unexpected focus, configure, transient property, or topology event arrived. | during input | not stated | yes (`WM_TRANSIENT_FOR`) |
| `focus_program_at` | `x11::owned_focus(x, main, \|pid\| owned.contains_key(&pid))?;` | `[CITED] src/authority.rs:6311@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Resulting X focus path not owned by `owned` processes. | after input | not stated | no |
| `focus_program_at` | `"stale_focus"` | `[CITED] src/authority.rs:6312@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Resulting focus path head is not `target`. | after input | not stated | no |
| `focus_program_at` | `d.idle()?;` | `[CITED] src/authority.rs:6348@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Display lock is not idle on post-focus re-verification. | after input | not stated | no |
| `focus_program_at` | `"stale_focus"` | `[CITED] src/authority.rs:6358@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Focus, revert mode, stamp, or epochs changed after focus. | after input | not stated | no |
| `focus_program_at` | `p.pixels(x, w, owned)?;` | `[CITED] src/authority.rs:6371@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Window pixels fail ownership check against prior members. | after input | not stated | no |
| `focus_program_at` | `own_popups(x, w, &after).map(drop)` | `[CITED] src/authority.rs:6372@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Popup ownership check fails for `w` after focus. | after input | not stated | yes (`own_popups`) |
| `program_window` | `"not_program"` | `[CITED] src/authority.rs:6384@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding has no associated program. | no input at all | Doc comment line 6378: "Describe the drawable this binding's latest frame shows." | no |
| `program_window` | `"stale_frame"` | `[CITED] src/authority.rs:6393@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Published frame id, epochs, or xid do not match binding. | no input at all | Doc comment line 6378: "Describe the drawable this binding's latest frame shows." | no |
| `program_window` | `"stale_frame"` | `[CITED] src/authority.rs:6397@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Window projection revision does not match display revision. | no input at all | Doc comment line 6378: "Describe the drawable this binding's latest frame shows." | no |
| `program_readback` | `"invalid_program_readback"` | `[CITED] src/authority.rs:6403@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Body length plus `PROGRAM_READBACK_PREFIX` exceeds IPC result room. | no input at all | not stated | no |
| `program_readback` | `CHILD_DEADLINE` (`"child_deadline"`) | `[CITED] src/authority.rs:6415@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Remaining time until `query.deadline_ns` is zero. | no input at all | not stated | no |
| `program_readback` | `authority_live()?;` | `[CITED] src/authority.rs:6424@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails before frame lookup. | no input at all | not stated | no |
| `program_readback` | `"stale_frame"` | `[CITED] src/authority.rs:6429@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding has no published visual frame. | no input at all | not stated | no |
| `program_readback` | `"stale_window"` | `[CITED] src/authority.rs:6433@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Query drawable, origin, size, main, parent, or title mismatches. | no input at all | not stated | no |
| `program_readback` | `"ax_bridge_unavailable"` | `[CITED] src/authority.rs:6450@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding lacks `program_edit` or `raster_access`. | no input at all | not stated | yes (`ax_bridge`) |
| `program_readback` | `authority_live()?;` | `[CITED] src/authority.rs:6453@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails after readback. | no input at all | not stated | no |
| `program_readback` | `"stale_window"` | `[CITED] src/authority.rs:6454@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Window projection or X11 title changed during readback. | no input at all | not stated | no |
| `program_readback` | `authority_live()?;` | `[CITED] src/authority.rs:6461@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails after JSON serialization. | no input at all | not stated | no |
| `program_readback` | `"program_readback_extent"` | `[CITED] src/authority.rs:6465@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serialized readback payload exceeds `PROGRAM_READBACK_LIMIT`. | no input at all | not stated | no |
| `program_readback` | `authority_live()?;` | `[CITED] src/authority.rs:6477@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails before storing snapshot. | no input at all | not stated | no |
| `program_readback_page` | `"stale_program_readback"` | `[CITED] src/authority.rs:6483@4b468c5291efde39b51033d6cfc61c14c48cd03c` | No snapshot exists, or token or offset mismatches. | no input at all | not stated | no |
| `program_readback_page` | `authority_live()?;` | `[CITED] src/authority.rs:6492@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails at start of paging. | no input at all | not stated | no |
| `program_readback_page` | `"stale_window"` | `[CITED] src/authority.rs:6495@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Window projection or X11 title differs from snapshot. | no input at all | not stated | no |
| `program_readback_page` | `authority_live()?;` | `[CITED] src/authority.rs:6500@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails after slicing page. | no input at all | not stated | no |
| `program_editable` | `self.holder.ai()?;` | `[CITED] src/authority.rs:6508@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority holder check fails before querying editable state. | no input at all | not stated | no |
| `program_editable` | `"stale_frame"` | `[CITED] src/authority.rs:6510@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Grant is absent or not bound to `frame`. | no input at all | not stated | no |
| `program_editable` | `self.unobscured()?;` | `[CITED] src/authority.rs:6514@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Target window fails unobscured check before editable view. | no input at all | not stated | no |
| `program_editable` | `"status":"unavailable"`, `"ax_readiness":"unavailable"`, `"reason":"ax_bridge_unavailable"` | `[CITED] src/authority.rs:6521@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `program_edit` or `edit.view(...)` returns `None`. | no input at all | not stated | yes (`ax_readiness`, `ax_bridge`) |
| `program_editable` | `"stale_frame"` | `[CITED] src/authority.rs:6547@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Window projection or X11 title changed resolving receiver. | no input at all | not stated | no |
| `program_editable` | `"stale_frame"` | `[CITED] src/authority.rs:6565@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Window projection, grant frame, or title changed after readback. | no input at all | not stated | no |
| `program_editable` | `self.unobscured()?;` | `[CITED] src/authority.rs:6571@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Target window fails unobscured check after insert readback. | no input at all | not stated | no |
| `program_editable` | `authority_live()?;` | `[CITED] src/authority.rs:6572@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails after insert readback. | no input at all | not stated | no |
| `program_editable` | `view.as_object_mut().unwrap().remove("insert_readback");` | `[CITED] src/authority.rs:6574@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serialized editable view exceeds IPC result room; drops field. | no input at all | not stated | no |
| `recheck_program_insert` | `self.holder.ai()?;` | `[CITED] src/authority.rs:6588@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority holder check fails during insert recheck. | after input | not stated | no |
| `recheck_program_insert` | `"unjoined_effect"` | `[CITED] src/authority.rs:6589@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Witness, epochs, or program focus revision changed. | after input | not stated | no |
| `recheck_program_insert` | `self.unobscured()` | `[CITED] src/authority.rs:6595@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Target window fails unobscured check during insert recheck. | after input | not stated | no |
| `Service::start_run` | `"invalid_run"` | `[CITED] src/authority.rs:6674@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Run id fails `crate::action::valid_id`. | no input at all | not stated | no |
| `Service::require_display_available` | `"cleanup_pending"` | `[CITED] src/authority.rs:6686@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Pending retired environment still blocks display `n`. | no input at all | not stated | no |

## 2. Places that check the same thing twice (pairs of lines)

- `6023` and `6151`: `self.holder.ai()?` in `advance_activation` and `restore_activation`.
- `6027` and `6152`: `d.idle()?` / `custody.idle()?` in `advance_activation` and `restore_activation`.
- `6028` and `6153`: display `(revision, focus)` compared against activation stamp in `advance_activation` and `restore_activation`.
- `6052` and `6072`: `x.get_input_focus()?.reply()?.focus` checked against source focus before move and against `w.xid` after move in `advance_activation`.
- `6061` and `6069`: `a.valid()?` checked twice in `advance_activation`.
- `6061` and `6150` (and `6069` and `6150`): `a.valid()?` checked in `advance_activation` and again in `restore_activation`.
- `6062` and `6166`: window pixel ownership checked via `x11::owned_pixels` in `advance_activation` and `p.pixels` in `restore_activation`.
- `6070` and `6156`: `a.cut == FocusCut::Destination` checked in `advance_activation` and `restore_activation`.
- `6072` and `6157` (and `6157` and `6174`): `x.get_input_focus()?.reply()?.focus` checked at end of `advance_activation`, start of `restore_activation` proof, and end of `restore_activation` proof.
- `6222` and `6245`: `self.control == epoch` checked before X grab and again after draining events in `focus_program_at`.
- `6226` and `6348`: `d.idle()?` checked before focus change and again after reacquiring display lock in `focus_program_at`.
- `6227` and `6361`: `(d.revision, d.focus)` checked against `p.focus` before focus change and against `stamp` after focus change in `focus_program_at`.
- `6268` and `6371`: window pixel ownership checked via `x11::owned_pixels` before focus change and `p.pixels` after focus change in `focus_program_at`.
- `6312` and `6358`: focused window matches `target`/`w.xid` checked immediately after focus change and again after reacquiring lock and grab in `focus_program_at`.
- `6424`, `6453`, `6461`, and `6477`: `authority_live()?` called four times in `program_readback` (pairs: `6424`/`6453`, `6453`/`6461`, `6461`/`6477`).
- `6433` and `6454`: window projection and `x11::title` checked before and after `access.readback` in `program_readback`.
- `6492` and `6500`: `authority_live()?` called twice in `program_readback_page`.
- `6510` and `6565`: `self.grant.as_ref().is_some_and(|(id, _)| id == frame)` checked at start and after `insert_readback` in `program_editable`.
- `6514` and `6571`: `self.unobscured()?` checked at start and after `insert_readback` in `program_editable`.
- `6547` and `6565`: `self.program_window(frame)?.0 == window && x11::title(&self.x, self.w.xid)? == title` checked after `text_receiver` resolution and after `insert_readback` in `program_editable`.

## 3. Count and range

- **Row count:** 78
- **First line read:** 6007
- **Last line read:** 6694
