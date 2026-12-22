---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: gt-p700340-20261222-1943
key: rules-custody-1
target: wiki
order: P700340
---

**TL;DR:** Static audit of `src/custody.rs` lines 1–816 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` from `bench/packets/RULES-034.md`. Found 79 refusal, fencing, or uncertainty sites across `Holder`, `Service`, `Lease`, `validate_target`, `Editor`, `Pin`, `Receiver`, and `Binding`. Repeated checks are listed as pairs of line numbers below.

## 1. Refusal, fencing, and uncertainty sites

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `Holder::ai` | `"custody_unavailable"` | [CITED] src/custody.rs:52@4b468c5291efde39b51033d6cfc61c14c48cd03c | holder is not Holder::Ai | before input | not stated | no |
| `Service::reserve` | `"foreign_host"` | [CITED] src/custody.rs:99@4b468c5291efde39b51033d6cfc61c14c48cd03c | requested host does not match self.incarnation | before input | not stated | no |
| `Service::reserve` | `"retired_session"` | [CITED] src/custody.rs:104@4b468c5291efde39b51033d6cfc61c14c48cd03c | session is missing from self.live | before input | not stated | no |
| `Service::reserve` | `try_lock_fault` | [CITED] src/custody.rs:105@4b468c5291efde39b51033d6cfc61c14c48cd03c | target binding mutex cannot be locked immediately | before input | not stated | no |
| `Service::reserve` | `"private_target_required"` | [CITED] src/custody.rs:108@4b468c5291efde39b51033d6cfc61c14c48cd03c | b.owned is None or b.profile is Some | before input | module comment (line 1): a control stream owns exactly one private target | no |
| `Service::reserve` | `try_lock_fault` | [CITED] src/custody.rs:115@4b468c5291efde39b51033d6cfc61c14c48cd03c | sibling binding with same pid cannot be locked immediately | before input | not stated | no |
| `Service::reserve` | `"shared_input_receiver"` | [CITED] src/custody.rs:118@4b468c5291efde39b51033d6cfc61c14c48cd03c | another live binding shares pid and has browser or ax attached | before input | not stated | no |
| `Service::reserve` | `"custody_unavailable"` | [CITED] src/custody.rs:121@4b468c5291efde39b51033d6cfc61c14c48cd03c | b.holder.ai() fails because holder is not Holder::Ai | before input | not stated | no |
| `Service::reserve` | `"delivery_uncertain"` | [CITED] src/custody.rs:122@4b468c5291efde39b51033d6cfc61c14c48cd03c | b.uncertain is true | before input | not stated | no |
| `Service::reserve` | `try_lock_fault / take(&id)?` | [CITED] src/custody.rs:126@4b468c5291efde39b51033d6cfc61c14c48cd03c | program display lock cannot be acquired or take fails | before input | comment (line 124): human custody holds input for the whole display, blocking siblings | no |
| `Lease::acquire` | `Fault::runtime` | [CITED] src/custody.rs:140@4b468c5291efde39b51033d6cfc61c14c48cd03c | self.binding mutex lock fails (poisoned) | before input | not stated | no |
| `Lease::acquire` | `"invalid_lease"` | [CITED] src/custody.rs:143@4b468c5291efde39b51033d6cfc61c14c48cd03c | holder is not Holder::Taking matching self.id | before input | not stated | no |
| `Lease::acquire` | `self.ledger.read(&editor.run)?.settled()?` | [CITED] src/custody.rs:146@4b468c5291efde39b51033d6cfc61c14c48cd03c | editor run ledger cannot be read or is not settled | before input | not stated | no |
| `Lease::acquire` | `"stale_view"` | [CITED] src/custody.rs:149@4b468c5291efde39b51033d6cfc61c14c48cd03c | live control epoch or geometry differs from requested pair | before input | not stated | no |
| `Lease::acquire` | `"epoch_exhausted"` | [CITED] src/custody.rs:152@4b468c5291efde39b51033d6cfc61c14c48cd03c | epoch.checked_add(1) overflows u64 | before input | not stated | no |
| `Lease::acquire` | `"held_input"` | [CITED] src/custody.rs:155@4b468c5291efde39b51033d6cfc61c14c48cd03c | X11 reports a key or pointer button currently held | before input | not stated | no |
| `Lease::acquire` | `"stale_view"` | [CITED] src/custody.rs:158@4b468c5291efde39b51033d6cfc61c14c48cd03c | control epoch or geometry changed during grabbed validation | before input | not stated | no |
| `validate_target` | `"stale_geometry"` | [CITED] src/custody.rs:177@4b468c5291efde39b51033d6cfc61c14c48cd03c | live X11 witness differs from saved witness w | before input | comment (line 35): input and releases go only to the drawable proved at take | yes: x11 |
| `validate_target` | `x11::unobscured(x, w)?` | [CITED] src/custody.rs:179@4b468c5291efde39b51033d6cfc61c14c48cd03c | target drawable fails X11 unobscured check | before input | not stated | yes: x11 |
| `validate_target` | `x11::focus(x, w.xid)?` | [CITED] src/custody.rs:180@4b468c5291efde39b51033d6cfc61c14c48cd03c | target drawable fails X11 focus check | before input | not stated | yes: x11 |
| `Lease::reply` | `Fault::runtime` | [CITED] src/custody.rs:191@4b468c5291efde39b51033d6cfc61c14c48cd03c | self.binding mutex lock fails (poisoned) | before input | not stated | no |
| `Lease::reply` | `Holder::Fenced` | [CITED] src/custody.rs:197@4b468c5291efde39b51033d6cfc61c14c48cd03c | send(result) fails after Input::Return succeeded | after input | not stated | no |
| `Lease::apply` | `self.fence(b)` | [CITED] src/custody.rs:209@4b468c5291efde39b51033d6cfc61c14c48cd03c | b.refresh() returns an error | before input | not stated | no |
| `Lease::apply` | `"invalid_lease"` | [CITED] src/custody.rs:220@4b468c5291efde39b51033d6cfc61c14c48cd03c | holder is not Holder::Human matching self.id | before input | not stated | no |
| `Lease::apply` | `"stale_lease" (with self.fence(b))` | [CITED] src/custody.rs:225@4b468c5291efde39b51033d6cfc61c14c48cd03c | b.control, b.geometry, or b.w differs from lease snapshot | before input | comment (line 222): a dialog opening or closing moves the active drawable off the pinned target | yes: dialog |
| `Lease::apply` | `"stale_lease"` | [CITED] src/custody.rs:227@4b468c5291efde39b51033d6cfc61c14c48cd03c | caller epoch differs from lease expected epoch | before input | not stated | no |
| `Lease::apply` | `Holder::Fenced` | [CITED] src/custody.rs:230@4b468c5291efde39b51033d6cfc61c14c48cd03c | unconditionally fences holder while running grabbed requests | during input | comment (line 229): keep receiver fenced through every checked request, including partial delivery | no |
| `Lease::apply` | `"stale_lease"` | [CITED] src/custody.rs:240@4b468c5291efde39b51033d6cfc61c14c48cd03c | epoch or geometry changed after draining X11 events | during input | not stated | no |
| `Lease::apply` | `"input_state_changed"` | [CITED] src/custody.rs:243@4b468c5291efde39b51033d6cfc61c14c48cd03c | server keys or buttons differ from tracked sets | during input | not stated | no |
| `Lease::apply` | `"held_input"` | [CITED] src/custody.rs:248@4b468c5291efde39b51033d6cfc61c14c48cd03c | on Return, tracked keys/buttons non-empty or server not neutral | after input | not stated | no |
| `Lease::apply` | `"keyboard_layout_mismatch"` | [CITED] src/custody.rs:259@4b468c5291efde39b51033d6cfc61c14c48cd03c | X11 keysyms for keycode differ from supplied symbols | during input | not stated | no |
| `Lease::apply` | `"invalid_key_transition"` | [CITED] src/custody.rs:264@4b468c5291efde39b51033d6cfc61c14c48cd03c | keycode out of range or key already in target state | during input | not stated | no |
| `Lease::apply` | `"invalid_button_transition"` | [CITED] src/custody.rs:287@4b468c5291efde39b51033d6cfc61c14c48cd03c | button outside 1..=5 or button already in target state | during input | not stated | no |
| `Lease::apply` | `self.fence(b)` | [CITED] src/custody.rs:313@4b468c5291efde39b51033d6cfc61c14c48cd03c | delivery failed and error is not retryable_delivery | during input | not stated | no |
| `Lease::apply` | `self.fence(b)` | [CITED] src/custody.rs:322@4b468c5291efde39b51033d6cfc61c14c48cd03c | b.sample(...) failed during Input::Return | after input | not stated | no |
| `Lease::apply` | `"stale_lease"` | [CITED] src/custody.rs:338@4b468c5291efde39b51033d6cfc61c14c48cd03c | after OCR/document I/O, epoch, geometry, or target changed | after input | comment (lines 330-331): OCR and document I/O ran without the server grab | no |
| `Lease::apply` | `"input_state_changed"` | [CITED] src/custody.rs:341@4b468c5291efde39b51033d6cfc61c14c48cd03c | after OCR/document I/O, server input state is not neutral | after input | comment (lines 330-331): OCR and document I/O ran without the server grab | no |
| `Lease::apply` | `self.fence(b)` | [CITED] src/custody.rs:345@4b468c5291efde39b51033d6cfc61c14c48cd03c | post-reconcile refresh, drain, lease, target, or neutral check failed | after input | comment (lines 330-331): recheck before allowing another human input | no |
| `Lease::apply` | `self.fence(b)` | [CITED] src/custody.rs:350@4b468c5291efde39b51033d6cfc61c14c48cd03c | document reconciliation failed and is not retryable_reconciliation | after input | not stated | no |
| `Lease::apply` | `"epoch_exhausted" (with self.fence(b))` | [CITED] src/custody.rs:355@4b468c5291efde39b51033d6cfc61c14c48cd03c | epoch.checked_add(1) overflows u64 on return | after input | not stated | no |
| `Lease::fence` | `Holder::Fenced` | [CITED] src/custody.rs:384@4b468c5291efde39b51033d6cfc61c14c48cd03c | holder is Holder::Human matching self.id when fenced | after input | not stated | no |
| `Lease::fence` | `if !b.retired` | [CITED] src/custody.rs:392@4b468c5291efde39b51033d6cfc61c14c48cd03c | b.retired is true so release events are skipped | after input | comment (line 391): never send releases to a different or already retired target | no |
| `Lease::fence` | `"drain_unproved"` | [CITED] src/custody.rs:401@4b468c5291efde39b51033d6cfc61c14c48cd03c | server not neutral after releases (error ignored by let _ =) | after input | not stated | no |
| `Drop::drop (Lease)` | `self.fence(&mut b)` | [CITED] src/custody.rs:422@4b468c5291efde39b51033d6cfc61c14c48cd03c | lease dropped while not in Holder::Taking matching self.id | after input | comment (lines 417-418): poisoned binding cannot prove a receiver for X11 input releases | yes: x11 |
| `Editor::reconcile` | `"invalid_document"` | [CITED] src/custody.rs:430@4b468c5291efde39b51033d6cfc61c14c48cd03c | document bytes read from disk are not valid UTF-8 | after input | not stated | no |
| `Editor::reconcile` | `"human_edit_unreconciled"` | [CITED] src/custody.rs:434@4b468c5291efde39b51033d6cfc61c14c48cd03c | Document::buffer returned buffer_mismatch and saved != self.disk | after input | not stated | no |
| `Editor::reconcile` | `"buffer_mismatch"` | [CITED] src/custody.rs:436@4b468c5291efde39b51033d6cfc61c14c48cd03c | buffer_mismatch and saved == self.doc.expected | after input | not stated | no |
| `Editor::reconcile` | `"unstable_document"` | [CITED] src/custody.rs:443@4b468c5291efde39b51033d6cfc61c14c48cd03c | second self.doc.read() proof differs from first proof | after input | not stated | no |
| `Pin::check` | `"receiver_revoked"` | [CITED] src/custody.rs:481@4b468c5291efde39b51033d6cfc61c14c48cd03c | self.path is not absolute | no input at all | not stated | no |
| `Pin::check` | `"receiver_revoked"` | [CITED] src/custody.rs:488@4b468c5291efde39b51033d6cfc61c14c48cd03c | opening self.path with NOFOLLOW and NONBLOCK fails | no input at all | not stated | no |
| `Pin::check` | `"receiver_revoked"` | [CITED] src/custody.rs:499@4b468c5291efde39b51033d6cfc61c14c48cd03c | file type, nlink, mode 0o077, uid, dev, ino, or ctime_ns mismatch | no input at all | not stated | no |
| `Pin::check` | `"receiver_revoked"` | [CITED] src/custody.rs:505@4b468c5291efde39b51033d6cfc61c14c48cd03c | file exceeds 4096 bytes or SHA-256 differs from self.sha256 | no input at all | not stated | no |
| `Receiver::take` | `Ok(None)` | [CITED] src/custody.rs:534@4b468c5291efde39b51033d6cfc61c14c48cd03c | /proc/self/fd/0 is not /memfd:standpoint-receiver (deleted) | no input at all | comment (lines 529-530): never consult a file in a borrowed application's directory | no |
| `Receiver::take` | `"invalid_receiver"` | [CITED] src/custody.rs:541@4b468c5291efde39b51033d6cfc61c14c48cd03c | stdin payload exceeds 16384 bytes | no input at all | not stated | no |
| `Receiver::take` | `"invalid_receiver"` | [CITED] src/custody.rs:559@4b468c5291efde39b51033d6cfc61c14c48cd03c | selection fields mismatch target, non-absolute paths, bad id, or expired/over-300s TTL | no input at all | not stated | no |
| `Receiver::take` | `"shared_input_receiver"` | [CITED] src/custody.rs:564@4b468c5291efde39b51033d6cfc61c14c48cd03c | binding abstract Unix socket standpoint.receiver.{display} fails | no input at all | comment (line 518): drop releases the seat and serializes across transports | no |
| `Receiver::live` | `"receiver_expired"` | [CITED] src/custody.rs:582@4b468c5291efde39b51033d6cfc61c14c48cd03c | monotonic clock is at or past self.expires | before input | not stated | no |
| `Receiver::live` | `authority_live()` | [CITED] src/custody.rs:583@4b468c5291efde39b51033d6cfc61c14c48cd03c | authority_live() returns an error | before input | not stated | no |
| `Receiver::check_title` | `"receiver_unavailable"` | [CITED] src/custody.rs:614@4b468c5291efde39b51033d6cfc61c14c48cd03c | lowercased title contains auth, password, captcha, 2fa, or security marker | before input | not stated | no |
| `Receiver::window` | `"receiver_busy"` | [CITED] src/custody.rs:622@4b468c5291efde39b51033d6cfc61c14c48cd03c | window has a transient or server input state is not neutral | before input | not stated | no |
| `Receiver::window` | `"receiver_unavailable"` | [CITED] src/custody.rs:626@4b468c5291efde39b51033d6cfc61c14c48cd03c | _STANDPOINT_SELECTION atom does not exist (0) | before input | not stated | no |
| `Receiver::window` | `"receiver_unavailable"` | [CITED] src/custody.rs:632@4b468c5291efde39b51033d6cfc61c14c48cd03c | property format is not 8 or bytes_after is non-zero | before input | not stated | no |
| `Receiver::window` | `"receiver_unavailable"` | [CITED] src/custody.rs:637@4b468c5291efde39b51033d6cfc61c14c48cd03c | property is not UTF-8 or does not parse as <id>:<u32> | before input | not stated | no |
| `Receiver::index` | `"receiver_busy"` | [CITED] src/custody.rs:646@4b468c5291efde39b51033d6cfc61c14c48cd03c | for linked tab, server not neutral or window has transient | before input | not stated | no |
| `Receiver::send` | `"unsupported_key"` | [CITED] src/custody.rs:683@4b468c5291efde39b51033d6cfc61c14c48cd03c | map.keysyms_per_keycode is 0 | before input | not stated | no |
| `Receiver::send` | `"unsupported_key"` | [CITED] src/custody.rs:688@4b468c5291efde39b51033d6cfc61c14c48cd03c | Down (0xff54) or Up (0xff52) keysym missing from column 0 | before input | not stated | no |
| `Receiver::send` | `"stale_frame"` | [CITED] src/custody.rs:690@4b468c5291efde39b51033d6cfc61c14c48cd03c | self.window(x) does not equal before | before input | not stated | no |
| `Receiver::send` | `"focus_mismatch"` | [CITED] src/custody.rs:692@4b468c5291efde39b51033d6cfc61c14c48cd03c | x11::focus(x, id) does not return id | before input | comment (line 675): XTEST could be redirected by a focus or grab change | yes: x11 / XTEST |
| `Receiver::step` | `"invalid_grant"` | [CITED] src/custody.rs:736@4b468c5291efde39b51033d6cfc61c14c48cd03c | self.issued is None (no active frame grant) | before input | not stated | no |
| `Receiver::step` | `"stale_frame"` | [CITED] src/custody.rs:739@4b468c5291efde39b51033d6cfc61c14c48cd03c | grant id != frame, at != epoch, or index != before | before input | not stated | no |
| `Receiver::step` | `"selection_limit"` | [CITED] src/custody.rs:743@4b468c5291efde39b51033d6cfc61c14c48cd03c | before +1 or -1 overflows or underflows u32 | before input | not stated | no |
| `Receiver::step` | `"receiver_unproved"` | [CITED] src/custody.rs:758@4b468c5291efde39b51033d6cfc61c14c48cd03c | index is neither before nor after, or 500 ms deadline elapsed | after input | not stated | no |
| `Binding::receiver_status` | `"receiver_revoked"` | [CITED] src/custody.rs:769@4b468c5291efde39b51033d6cfc61c14c48cd03c | self.uncertain is true or self.geometry != 1 | no input at all | not stated | no |
| `Binding::receiver_status` | `"borrowed_read_only"` | [CITED] src/custody.rs:772@4b468c5291efde39b51033d6cfc61c14c48cd03c | self.receiver is None | no input at all | not stated | no |
| `Binding::receiver_key` | `"receiver_revoked"` | [CITED] src/custody.rs:779@4b468c5291efde39b51033d6cfc61c14c48cd03c | self.uncertain is true or self.geometry != 1 | before input | not stated | no |
| `Binding::receiver_key` | `"borrowed_read_only"` | [CITED] src/custody.rs:783@4b468c5291efde39b51033d6cfc61c14c48cd03c | self.receiver is None | before input | not stated | no |
| `Binding::receiver_key` | `self.uncertain = true` | [CITED] src/custody.rs:795@4b468c5291efde39b51033d6cfc61c14c48cd03c | receiver.step failed after attempted became true | after input | not stated | no |
| `Binding::receiver_key` | `"delivery_uncertain"` | [CITED] src/custody.rs:796@4b468c5291efde39b51033d6cfc61c14c48cd03c | receiver.step failed after attempted became true | after input | not stated | no |
| `Receiver::cancel` | `"already_terminal"` | [CITED] src/custody.rs:811@4b468c5291efde39b51033d6cfc61c14c48cd03c | self.issued is None or its id differs from frame | no input at all | not stated | no |

## 2. Duplicate checks (pairs of lines)

- `(149, 158)` — `Lease::acquire` checks `(b.control, b.geometry) == (epoch, geometry)` (`"stale_view"`) before and after the grabbed target check.
- `(155, 248)` — `neutral(&b.x)?` (`"held_input"`) checked in `Lease::acquire` and on `Input::Return` in `Lease::apply`.
- `(155, 341)` — `neutral(&b.x)?` checked in `Lease::acquire` (`"held_input"`) and after OCR/document I/O on return (`"input_state_changed"`).
- `(248, 341)` — `neutral(&b.x)?` checked inside the grabbed `Input::Return` branch (`"held_input"`) and again after OCR/document I/O (`"input_state_changed"`).
- `(225, 240)` — `Lease::apply` checks `control` and `geometry` match the lease snapshot (`"stale_lease"`) before the grab and after `drain`.
- `(225, 338)` — `Lease::apply` checks `(control, geometry, target)` match the lease snapshot (`"stale_lease"`) before the grab and after OCR/document I/O.
- `(227, 240)` — `epoch == expected` (`"stale_lease"`) checked before the grab and `epoch == b.control` checked after `drain`.
- `(154, 238)` — `validate_target` called in `Lease::acquire` and in `Lease::apply`.
- `(238, 340)` — `validate_target` called in `Lease::apply` before input dispatch and again after OCR/document I/O on return.
- `(154, 394)` — `validate_target` called in `Lease::acquire` and in `Lease::fence`.
- `(154, 565)` — `validate_target` called in `Lease::acquire` and in `Receiver::take`.
- `(619, 643)` — `validate_target` called in `Receiver::window` and in the `tab` branch of `Receiver::index`.
- `(152, 355)` — `epoch.checked_add(1)` (`"epoch_exhausted"`) checked in `Lease::acquire` and on return in `Lease::apply`.
- `(121, 767)` — `holder.ai()?` (`"custody_unavailable"`) checked in `Service::reserve` and `Binding::receiver_status`.
- `(767, 777)` — `self.holder.ai()?` (`"custody_unavailable"`) checked in `Binding::receiver_status` and `Binding::receiver_key`.
- `(122, 769)` — `!uncertain` checked in `Service::reserve` (`"delivery_uncertain"`) and `Binding::receiver_status` (`"receiver_revoked"`).
- `(122, 779)` — `!uncertain` checked in `Service::reserve` (`"delivery_uncertain"`) and `Binding::receiver_key` (`"receiver_revoked"`).
- `(769, 779)` — `!self.uncertain && self.geometry == 1` (`"receiver_revoked"`) duplicated in `Binding::receiver_status` and `Binding::receiver_key`.
- `(772, 783)` — `self.receiver.as_mut().ok_or_else(|| Fault::refuse("borrowed_read_only"))?` duplicated in `Binding::receiver_status` and `Binding::receiver_key`.
- `(622, 646)` — `x11::transient(x, self.target.xid)?.is_none() && neutral(x)?` (`"receiver_busy"`) duplicated in `Receiver::window` and the `tab` branch of `Receiver::index`.
- `(624, 648)` — `Self::check_title(x, self.target.xid)?` duplicated in `Receiver::window` and the `tab` branch of `Receiver::index`.
- `(739, 690)` — `Receiver::step` checks `self.index(x)? == before` (`"stale_frame"`) and `Receiver::send` checks `self.window(x)? == before` (`"stale_frame"`) under `x11::grabbed`.
- `(543, 581)` — `pin.check()` called in `Receiver::take` and again in `Receiver::live`.
- `(744, 693)` — `self.live()?` called in `Receiver::step` and again in `Receiver::send` under `x11::grabbed`.
- `(180, 692)` — `x11::focus(x, w.xid)` called in `validate_target` and `x11::focus(x, id)? == id` (`"focus_mismatch"`) checked again in `Receiver::send`.
- `(429, 443)` — `self.doc.read()` called at the start and end of `Editor::reconcile` (`"unstable_document"`).
- `(197, 384)` — `b.holder = Holder::Fenced` set directly in `Lease::reply` on send error after return and in `Lease::fence`.

## 3. Count and range

- **Row count:** 79
- **First line read:** 1
- **Last line read:** 816
- **Source packet:** `bench/packets/RULES-034.md` (`src/custody.rs` at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c`)
