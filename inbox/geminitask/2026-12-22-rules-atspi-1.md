---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: gt-20261222-193620-p700300
key: rules-atspi-1
target: wiki
order: P700300
---

Source: `bench/packets/RULES-030.md` (`src/atspi.rs`, lines 1 to 895, commit `4b468c5291efde39b51033d6cfc61c14c48cd03c`).

## Rules that refuse, stop accepting input, or mark something uncertain/unproved

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `ClickTarget::point` | `Fault::runtime` | `[CITED] src/atspi.rs:123@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `x + w / 2` or `y + h / 2` does not fit in `u16`. | no input at all | not stated | no |
| `ProgramSnapshot::inventory_complete` | `false` | `[CITED] src/atspi.rs:152@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Walk failed, inventory unstable, omitted count nonzero, geometry withheld, or cut nonempty. | no input at all | Whether the click inventory covers the whole joined window. (`src/atspi.rs:151`) | no |
| `TreeCut::view` | `"unavailable"` | `[CITED] src/atspi.rs:217@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.focus_first` is false when rendering the cut view `request` field. | no input at all | the walk descends the focused path first when the application answers an AT-SPI Collection focus query (`src/atspi.rs:206-207`) | no |
| `ProgramReceiver::tree_complete` | `false` | `[CITED] src/atspi.rs:237@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.focused` is `None`. | no input at all | The window walk produced a focus sample, possibly with cut branches. (`src/atspi.rs:235`) | no |
| `ProgramSample::refused_tree` | `TREE_INCOMPLETE` (`"ax_tree_incomplete"`) | `[CITED] src/atspi.rs:258@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Test helper marks a sample as malformed with no focus proof, editable, or targets. | no input at all | The sample of a walk that refused the tree as malformed: no focus proof, no editable and no targets (`src/atspi.rs:254-255`) | no |
| `ProgramSample::coverage_view` | `"unavailable"` | `[CITED] src/atspi.rs:272@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.snapshot.walk_failure` is `Some(reason)`. | no input at all | not stated | no |
| `ProgramSample::coverage_view` | `"partial"` | `[CITED] src/atspi.rs:278@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `walk_failure` is `None` and `cut` is nonempty. | no input at all | not stated | no |
| `ProgramSample::insert_candidate` | `"ax_edit_receiver_changed"` | `[CITED] src/atspi.rs:293@4b468c5291efde39b51033d6cfc61c14c48cd03c` | App, window, or proved focus set does not match `issued` (allowing empty focus when cut). | before input | not stated | no |
| `ProgramSample::join` | `AX_DEADLINE` (`"ax_deadline"`) | `[CITED] src/atspi.rs:313@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Receiver or editable changed in same window and either editable error is `AX_DEADLINE`. | no input at all | not stated | no |
| `ProgramSample::join` | `"ax_receiver_changed"` | `[CITED] src/atspi.rs:315@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `before.receiver != after.receiver` or `cut.document` changed without `AX_DEADLINE` in same window. | no input at all | The receiver identity and the editable must hold across both reads. (`src/atspi.rs:298-299`) | no |
| `ProgramSample::join` | `"ax_editable_changed"` | `[CITED] src/atspi.rs:317@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `before.snapshot.editable != after.snapshot.editable` while receiver matched and no `AX_DEADLINE`. | no input at all | The receiver identity and the editable must hold across both reads. (`src/atspi.rs:298-299`) | no |
| `ProgramSample::join` | `EDITABLE_MISSING \| EDITABLE_UNAVAILABLE` (`"ax_editable_missing"` / `"ax_editable_unavailable"`) | `[CITED] src/atspi.rs:325@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `expects_editor` is true and `after.snapshot.editable` failed with missing or unavailable. | no input at all | not stated | no |
| `ProgramSample::join` | `click_inventory_stable = false` | `[CITED] src/atspi.rs:338@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Omission presence differs between reads, or complete reads have different `targets`. | no input at all | A changed inventory cannot prove a control absent. (`src/atspi.rs:336`) | no |
| `ProgramSample::join` | `targets.retain(...)` | `[CITED] src/atspi.rs:345@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Drops any target absent from `before.snapshot.targets` when not cleared above. | no input at all | A control proved by only one read lay in the other read's cut. (`src/atspi.rs:340`) | no |
| `contains` | `false` | `[CITED] src/atspi.rs:364@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `inner` has nonpositive width or height, or extends outside `outer` bounds. | no input at all | not stated | no |
| `embedded_pane` | `false` | `[CITED] src/atspi.rs:374@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `parent` is not contained in `clip`, or `pane` is not contained in `parent`. | no input at all | An embedded pane must use its forward parent's window coordinate frame. (`src/atspi.rs:372`) | no |
| `pane_bounds` | `None` | `[CITED] src/atspi.rs:394@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `component_extents` for `parent` returns an error. | no input at all | not stated | no |
| `pane_bounds` | `None` | `[CITED] src/atspi.rs:397@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `component_extents` for `pane` returns an error. | no input at all | not stated | no |
| `endpoint_in_view` | `false` | `[CITED] src/atspi.rs:403@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `height <= 0`, `y + height / 2` overflows, or midpoint scanline exits `bounds`. | no input at all | At a wrapped line the caret can be visible while the glyph's bottom is clipped. (`src/atspi.rs:402`) | no |
| `InsertScope::matches` | `false` | `[CITED] src/atspi.rs:429@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Receiver tuple, `(text, caret)`, or `edit.insertable()` does not match. | before input | not stated | no |
| `Editable::insertable` | `false` | `[CITED] src/atspi.rs:451@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Editable is not focused or has an active selection. | before input | not stated | no |
| `Editable::proves_insert` | `false` | `[CITED] src/atspi.rs:455@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `check_insert` returns `Err` or `Ok(false)`. | after input | not stated | no |
| `Editable::check_insert` | `"ax_edit_receiver_changed"` | `[CITED] src/atspi.rs:466@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Either snapshot is not `insertable()`, or `application`, `window`, or `object` differs. | after input | not stated | no |
| `Editable::insert_progress` | `"ax_edit_caret_mismatch"` | `[CITED] src/atspi.rs:474@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.caret` is negative and cannot convert to `usize`. | after input | not stated | no |
| `Editable::insert_progress` | `"ax_edit_value_mismatch"` | `[CITED] src/atspi.rs:482@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `after` char count decreased or grew by more than `text` length. | after input | The application can consume a checked XTEST burst across multiple polls. (`src/atspi.rs:476`) | no |
| `Editable::insert_progress` | `"ax_edit_value_mismatch"` | `[CITED] src/atspi.rs:490@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `after` text does not equal `self.text` with prefix of `text` inserted at `at`. | after input | not stated | no |
| `Editable::insert_progress` | `"ax_edit_caret_mismatch"` | `[CITED] src/atspi.rs:492@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `caret` does not equal `at + inserted`. | after input | not stated | no |
| `Editable::insert_progress` | `Ok(false)` | `[CITED] src/atspi.rs:493@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `inserted == 0` or `inserted != requested`. | after input | The application can consume a checked XTEST burst across multiple polls. (`src/atspi.rs:476`) | no |
| `ProgramAccess::wait_ready` | `UNAVAILABLE` (`"ax_registry_unavailable"`) | `[CITED] src/atspi.rs:514@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Remaining startup budget from `child_deadline(5.0, PROGRAM_STARTUP_BUDGET)` is zero. | no input at all | not stated | no |
| `ProgramAccess::wait_ready` | `UNAVAILABLE` (`"ax_registry_unavailable"`) | `[CITED] src/atspi.rs:524@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.image.witness(self.registry.0, self.registry.1, UNAVAILABLE)` fails inside poll loop. | no input at all | not stated | no |
| `ProgramAccess::wait_ready` | `Fault::runtime` | `[CITED] src/atspi.rs:532@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `names.get_name_owner` returns a D-Bus error other than `NameHasNoOwner`. | no input at all | not stated | no |
| `ProgramAccess::wait_ready` | `UNAVAILABLE` (`"ax_registry_unavailable"`) | `[CITED] src/atspi.rs:541@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `bounded_for` fails with any code outside `ax_bus_unavailable`, `ax_bus_mismatch`, `ax_peer_mismatch`, `invalid_ax_socket`. | no input at all | not stated | no |
| `ProgramAccess::probe_connection` | `"ax_bus_mismatch"` | `[CITED] src/atspi.rs:561@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Current socket identity differs from retained `connection.socket`. | no input at all | not stated | no |
| `ProgramAccess::probe_connection` | `"ax_bus_mismatch"` | `[CITED] src/atspi.rs:574@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Socket identity after connecting differs from socket identity before connecting. | no input at all | not stated | no |
| `program_bus_connect_error` | `"ax_bus_unavailable"` | `[CITED] src/atspi.rs:588@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Input `Fault` has code `"runtime"`. | no input at all | not stated | no |
| `program_reader_init` | `"ax_reader_init"` | `[CITED] src/atspi.rs:599@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `std::io::Error` when building the single-threaded Tokio runtime. | no input at all | not stated | no |
| `control_event` | `false` | `[CITED] src/atspi.rs:719@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Signal sender, interface, or message type does not match expected AT-SPI object signal. | after input | not stated | no |
| `control_event` | `false` | `[CITED] src/atspi.rs:723@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `StateChanged` path mismatches `node`, body fails, kind disallowed, or `detail1` not `0`/`1`. | after input | not stated | no |
| `control_event` | `false` | `[CITED] src/atspi.rs:730@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `TextChanged` has no `value` path, path mismatches, body fails, or kind disallowed. | after input | not stated | no |
| `control_event` | `false` | `[CITED] src/atspi.rs:739@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Signal member is neither `StateChanged` nor `TextChanged`. | after input | not stated | no |
| `ControlEvents::subscribe_after` | `message.recv_position() > barrier` | `[CITED] src/atspi.rs:806@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Drops signals received at or before the `GetId` barrier message. | after input | A retained connection can still have messages from a previous subscription. (`src/atspi.rs:757`) | no |
| `wait_for_control` | `false` | `[CITED] src/atspi.rs:840@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `events.ready.notified()` times out at `end`, or `events` is `None`. | after input | not stated | no |

## Places that check the same thing twice

- `(153, 271)`: `ProgramSnapshot::inventory_complete` and `ProgramSample::coverage_view` both check whether `walk_failure` is present.
- `(157, 273)`: `ProgramSnapshot::inventory_complete` and `ProgramSample::coverage_view` both check `cut.is_empty()`.
- `(287-288, 463-465)`: `ProgramSample::insert_candidate` and `Editable::check_insert` both compare `application` and `window` and refuse with `"ax_edit_receiver_changed"`.
- `(431, 461-462)`: `InsertScope::matches` and `Editable::check_insert` both check `insertable()`.
- `(548, 558)`: `ProgramAccess::probe_connection` calls `check_program_bus(self)?` at line 558 and then calls `self.connect().await?` at line 570, which calls `check_program_bus(self)?` again at line 548.
- `(561, 573)`: `ProgramAccess::probe_connection` checks `ax_socket_identity(&self.socket)` against `socket` with `"ax_bus_mismatch"` before reusing a retained connection and again after opening a new connection.
- `(715-739, 781-790)`: `control_event` and `ControlEvents::subscribe_after` both filter signals on `Type::Signal`, `sender == app`, `interface == OBJECT_EVENT`, `member` in `("StateChanged", "TextChanged")`, and `path` matching `node` or `value`.

## Count and coverage

- Row count: 42
- First line read: 1
- Last line read: 895
