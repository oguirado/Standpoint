---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: gt-20261222-p700010-a1
key: rules-authority-1
target: wiki
order: P700010
---

Static audit of `src/authority.rs` lines 1 to 1022 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` from packet `bench/packets/RULES-001.md`.
35 places refuse, propagate a lock or runtime fault, return `None`, skip notification, reject unknown JSON fields, or represent a malformed state.
Most deadline checks delegate to `authority_live()` or `require_child_room()`, producing 8 duplicate-check pairs inside this range.
No designs, opinions, or code changes are included.

## 1. Refusal, cutoff, and uncertain/unproved state sites

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `open_fault` | `"deadline"` | `[CITED] src/authority.rs:311@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Error code `rc != 3` and `open_deadline()` has elapsed (`Instant::now() >= end`). | no input at all | not stated | no |
| `authority_live` | `"deadline"` | `[CITED] src/authority.rs:360@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Active deadline exists and `now >= deadline.work_end`. | no input at all | Keep time for restoring watches and recording a terminal after the last child (line 60). | no |
| `authority_live` | `CHILD_DEADLINE` (`"child_deadline"`) | `[CITED] src/authority.rs:361@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Active deadline exists and `now >= deadline.end()`. | no input at all | not stated | no |
| `require_child_room` | `"deadline"` | `[CITED] src/authority.rs:405@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Active deadline exists and `Instant::now() + duration > d.work_end`. | no input at all | not stated | no |
| `require_child_room` | `authority_live()` (`"deadline"`, `"child_deadline"`) | `[CITED] src/authority.rs:407@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Delegates to `authority_live()` after checking `work_end`. | no input at all | not stated | no |
| `authority_sleep` | `require_child_room(duration)` (`"deadline"`, `"child_deadline"`) | `[CITED] src/authority.rs:411@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Not enough room before `work_end` or deadline already elapsed before sleeping. | no input at all | not stated | no |
| `authority_sleep` | `CHILD_DEADLINE` (`"child_deadline"`) | `[CITED] src/authority.rs:416@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Active deadline exists and `Instant::now() + duration > d.end()`. | no input at all | not stated | no |
| `authority_sleep` | `authority_live()` (`"deadline"`, `"child_deadline"`) | `[CITED] src/authority.rs:419@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Active deadline elapsed after `settle_wait` sleep completes. | no input at all | not stated | no |
| `cleanup_failed_open_with` | `skip_notify` (`error.code == "deadline" \|\| authority_live().is_err()`) | `[CITED] src/authority.rs:438@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Failed open hit `"deadline"` or authority is no longer live; skips notify and calls `owned.rollback()`. | no input at all | not stated | no |
| `deadline_lock` | `Fault::runtime` | `[CITED] src/authority.rs:535@4b468c5291efde39b51033d6cfc61c14c48cd03c` | No active deadline and `lock.lock()` fails (poisoned mutex). | no input at all | not stated | no |
| `deadline_lock` | `authority_live()` (`"deadline"`, `"child_deadline"`) | `[CITED] src/authority.rs:537@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Active deadline already elapsed before trying to acquire lock. | no input at all | not stated | no |
| `deadline_lock` | `Fault::runtime` | `[CITED] src/authority.rs:540@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `lock.handoff.lock()` fails (poisoned mutex) when entering `queue_wait`. | no input at all | not stated | no |
| `deadline_lock` | `authority_live()` (`"deadline"`, `"child_deadline"`) | `[CITED] src/authority.rs:542@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Active deadline elapsed on entry or iteration of wait loop. | no input at all | not stated | no |
| `deadline_lock` | `Fault::runtime` | `[CITED] src/authority.rs:551@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `lock.released.wait_timeout(handoff, left)` fails (poisoned mutex). | no input at all | not stated | no |
| `deadline_lock` | `Fault::runtime` | `[CITED] src/authority.rs:561@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Lock attempt returned a poisoned guard error. | no input at all | not stated | no |
| `deadline_lock` | `authority_live()` (`"deadline"`, `"child_deadline"`) | `[CITED] src/authority.rs:562@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Active deadline elapsed after lock was acquired. | no input at all | not stated | no |
| `try_lock_fault` | `"session_busy"` | `[CITED] src/authority.rs:568@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `try_lock` returned `TryLockError::WouldBlock`. | no input at all | not stated | no |
| `try_lock_fault` | `Fault::runtime` | `[CITED] src/authority.rs:569@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `try_lock` returned `TryLockError::Poisoned`. | no input at all | not stated | no |
| `deadline_display_lock` | `Fault::runtime` | `[CITED] src/authority.rs:578@4b468c5291efde39b51033d6cfc61c14c48cd03c` | No active deadline and display custody `lock.lock()` fails (poisoned mutex). | no input at all | not stated | no |
| `deadline_display_lock` | `authority_live()` (`"deadline"`, `"child_deadline"`) | `[CITED] src/authority.rs:581@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Active deadline elapsed at top of display-lock retry loop. | no input at all | not stated | no |
| `deadline_display_lock` | `authority_live()` (`"deadline"`, `"child_deadline"`) | `[CITED] src/authority.rs:584@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Active deadline elapsed immediately after display lock `try_lock` succeeded. | no input at all | not stated | no |
| `deadline_display_lock` | `authority_live()` (`"deadline"`, `"child_deadline"`) | `[CITED] src/authority.rs:589@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `retry_named_poll(deadline.end(), "queue_wait")` returned `false`. | no input at all | not stated | no |
| `deadline_display_lock` | `Fault::runtime` | `[CITED] src/authority.rs:592@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Display custody `try_lock` returned a non-`WouldBlock` error (poisoned mutex). | no input at all | not stated | no |
| `Operation` | `deny_unknown_fields` | `[CITED] src/authority.rs:602@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serde rejects unknown fields when deserializing `Operation`. | before input | not stated | no |
| `Operation::observation_kind` | `None` (`strip_prefix(PROGRAM_READBACK_PREFIX)?`) | `[CITED] src/authority.rs:802@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `ProgramWindow` frame string does not start with `"readback:"`. | no input at all | not stated | no |
| `ProgramOpen` | `deny_unknown_fields` | `[CITED] src/authority.rs:838@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serde rejects unknown fields when deserializing `ProgramOpen`. | before input | not stated | no |
| `OwnedBrowserOpen` | `deny_unknown_fields` | `[CITED] src/authority.rs:849@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serde rejects unknown fields when deserializing `OwnedBrowserOpen`. | before input | not stated | no |
| `Placement` | `deny_unknown_fields` | `[CITED] src/authority.rs:879@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serde rejects unknown fields when deserializing `Placement`. | before input | not stated | no |
| `ProgramInputWindow` | `deny_unknown_fields` | `[CITED] src/authority.rs:916@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serde rejects unknown fields when deserializing `ProgramInputWindow`. | no input at all | not stated | no |
| `ProgramReadbackRequest` | `deny_unknown_fields` | `[CITED] src/authority.rs:922@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serde rejects unknown fields when deserializing `ProgramReadbackRequest`. | no input at all | not stated | no |
| `ProgramReadbackPage` | `deny_unknown_fields` | `[CITED] src/authority.rs:935@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serde rejects unknown fields when deserializing `ProgramReadbackPage`. | no input at all | not stated | no |
| `ProfileView::port` | `"missing_endpoint"` | `[CITED] src/authority.rs:989@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.reader` is `None` or the `Weak` reference cannot be upgraded. | no input at all | A borrowed session cannot keep its owner's connection alive (line 973). | no |
| `ProfileView::read` | `deadline_lock(&port)` | `[CITED] src/authority.rs:993@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Propagates `deadline_lock` deadline or mutex-poison failure on `ProfilePort`. | no input at all | not stated | no |
| `ProfileView::read` | `require_child_room(Duration::from_secs(2))` | `[CITED] src/authority.rs:994@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Less than 2 seconds remain before `work_end` or deadline already elapsed. | no input at all | not stated | no |
| `TransientValue` | `Malformed` | `[CITED] src/authority.rs:1020@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Enum variant representing a malformed transient-parent value; check logic is outside lines 1–1022. | no input at all | not stated | no |

## 2. Duplicate checks (pairs of lines)

- `(401, 407)` — `require_child_room` checks `Instant::now() + duration <= d.work_end` (`"deadline"`) at line 401 and immediately calls `authority_live()` at line 407, which checks `now < deadline.work_end` (`"deadline"`) at line 360.
- `(411, 412)` — `authority_sleep` calls `require_child_room(duration)?` at line 411 (which calls `authority_live()` checking `work_end` and `end()`), then checks `Instant::now() + duration <= d.end()` (`CHILD_DEADLINE`) at line 412.
- `(411, 419)` — `authority_sleep` runs `authority_live()` via `require_child_room` at line 411 before sleeping and calls `authority_live()` again at line 419 after sleeping.
- `(537, 542)` — `deadline_lock` calls `authority_live()?` at line 537 before the first `try_lock()`, then calls `authority_live()?` again at line 542 upon entering the wait loop.
- `(542, 562)` — `deadline_lock` calls `authority_live()?` inside the wait loop at line 542 and calls `authority_live()?` again at line 562 after acquiring the lock.
- `(581, 584)` — `deadline_display_lock` calls `authority_live()?` at line 581 at the top of the loop and calls `authority_live()?` again at line 584 immediately after `try_lock` returns `Ok`.
- `(581, 589)` — `deadline_display_lock` calls `authority_live()?` at line 589 when `retry_named_poll` returns `false`, and the loop immediately re-enters line 581 which calls `authority_live()?` again.
- `(993, 994)` — `ProfileView::read` calls `deadline_lock(&port)?` at line 993 (ending with `authority_live()?` at line 562) and immediately calls `require_child_room(Duration::from_secs(2))?` at line 994 (which calls `authority_live()?` again).

## 3. Coverage count

- Rows in table: 35
- First line read: 1
- Last line read: 1022
