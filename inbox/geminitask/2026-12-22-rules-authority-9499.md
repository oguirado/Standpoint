---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: gt-p700140-r1
key: rules-authority-9499
target: wiki
order: P700140
---

**TL;DR:** Static audit of `src/authority.rs` lines 9499 to 10280 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (packet `bench/packets/RULES-014.md`). Found 61 refusal, stop, uncertainty, or veto sites across `Access`, `ScopedBrowserPress`, and `RasterFence`. Two constants defined outside the range were verified from the same commit: `CHANGED` = `"ax_target_changed"` (`src/authority.rs:9151@4b468c5291efde39b51033d6cfc61c14c48cd03c`) and `CHILD_DEADLINE` = `"child_deadline"` (`src/authority.rs:64@4b468c5291efde39b51033d6cfc61c14c48cd03c`).

## 1. Refusal, stop, uncertainty, and veto sites

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `Access::insert_readback` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9540@4b468c5291efde39b51033d6cfc61c14c48cd03c` | D-Bus id or AT-SPI registry differs from issued receiver | after input | not stated | yes: gedit (doc comment line 9523) |
| `Access::insert_readback` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9542-9545@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Resolved window path differs from issued window | after input | not stated | no |
| `Access::insert_readback` (`check_receiver`) | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9549-9552@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Editable role changed or object lacks `State::Focused` | after input | not stated | no |
| `Access::insert_readback` (`number`) | `Fault::runtime` | `[CITED] src/authority.rs:9572@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `CharacterCount` or `CaretOffset` property fails `i32::try_from` | after input | not stated | no |
| `Access::insert_readback` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9578@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Editable object has active selection (`selections != 0`) | after input | not stated | no |
| `Access::insert_readback` | `"ax_edit_readback_unavailable"` | `[CITED] src/authority.rs:9579-9582@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Character count outside `0..=4096` or caret outside `0..=count` | after input | not stated | no |
| `Access::insert_readback` | `"ax_edit_readback_unavailable"` | `[CITED] src/authority.rs:9584-9589@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Text byte/char length mismatch or position changed during `GetText` | after input | not stated | no |
| `Access::insert_readback` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9593-9595@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Subtracting window x from text screen x overflows `i32` | after input | not stated | no |
| `Access::insert_readback` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9596-9598@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Subtracting window y from text screen y overflows `i32` | after input | not stated | no |
| `Access::insert_readback` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9599-9607@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Text object bounds are empty or extend outside window | after input | not stated | no |
| `Access::insert_readback` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9611-9616@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Registry owner, window PID start time, or bus PID start time changed | after input | not stated | no |
| `Access::insert_readback` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9617-9618@4b468c5291efde39b51033d6cfc61c14c48cd03c` | AT-SPI registry process image no longer matches witnessed identity | after input | not stated | no |
| `Access::connection` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9632@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Accessibility bus PID start time changed | no input at all | not stated | no |
| `Access::connection` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9633-9634@4b468c5291efde39b51033d6cfc61c14c48cd03c` | AT-SPI registry process image no longer matches witnessed identity | no input at all | not stated | no |
| `Access::connection` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9638-9642@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Socket peer UID differs from current UID or PID differs from bus | no input at all | not stated | no |
| `Access::connection` | `Fault::runtime` | `[CITED] src/authority.rs:9647@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Building zbus connection over Unix stream fails | no input at all | not stated | no |
| `Access::run_edges` | `"deadline"` | `[CITED] src/authority.rs:9671@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Remaining time until caller deadline is zero | no input at all | not stated | no |
| `Access::run_edges` | `"ax_registry_mismatch"` | `[CITED] src/authority.rs:9674@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Current AT-SPI registry differs from walk registry | no input at all | not stated | no |
| `Access::run_edges` | `Fault::runtime` | `[CITED] src/authority.rs:9690@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Calling `GetRelationSet` on a control fails | no input at all | not stated | no |
| `Access::run_edges` | `"ax_sender_mismatch"` | `[CITED] src/authority.rs:9691-9694@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `GetRelationSet` reply sender missing or not `app` | no input at all | not stated | no |
| `Access::run_edges` | `Fault::runtime` | `[CITED] src/authority.rs:9696@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Deserializing `GetRelationSet` reply body fails | no input at all | not stated | no |
| `Access::run_edges` | `"ax_tree_incomplete"` | `[CITED] src/authority.rs:9697@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Control returns more than 128 relation entries | no input at all | not stated | no |
| `Access::run_edges` | `"ax_tree_incomplete"` | `[CITED] src/authority.rs:9705-9708@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Relation has over 128 targets or total edges exceed 4096 | no input at all | not stated | no |
| `Access::run_edges` | `"ax_app_changed"` | `[CITED] src/authority.rs:9710-9713@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Relation target is null or belongs to another app | no input at all | not stated | no |
| `Access::run_edges` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9724-9725@4b468c5291efde39b51033d6cfc61c14c48cd03c` | AT-SPI registry process image no longer matches after walk | no input at all | not stated | no |
| `Access::run_edges` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9726-9729@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Window PID or bus PID start time changed after walk | no input at all | not stated | no |
| `Access::successor` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9752@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Gesture is not `super::Gesture::Click` | before input | not stated | no |
| `Access::resolve` | `atspi::AX_DEADLINE` | `[CITED] src/authority.rs:9775@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Remaining time in 1.5s child deadline is zero | before input | not stated | no |
| `Access::resolve` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9780@4b468c5291efde39b51033d6cfc61c14c48cd03c` | AT-SPI root exposes more than 128 application children | before input | not stated | no |
| `Access::resolve` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9783@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Root child node lacks a D-Bus sender name string | before input | not stated | no |
| `Access::resolve` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9787-9792@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Duplicate app for PID, path not `ROOT`, or non-unique name | before input | not stated | no |
| `Access::resolve` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9796@4b468c5291efde39b51033d6cfc61c14c48cd03c` | No AT-SPI application matches witnessed window PID | before input | not stated | no |
| `Access::resolve` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9808@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Neither pointer point nor target view supplied | before input | not stated | no |
| `Access::resolve` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9830-9831@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Subtracting window x from editable screen x overflows `i32` | before input | not stated | no |
| `Access::resolve` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9832-9833@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Subtracting window y from editable screen y overflows `i32` | before input | not stated | no |
| `Access::resolve` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9850@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Resolved `RasterTargetView` differs from expected target | before input | not stated | no |
| `Access::resolve` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9852@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Window PID start time no longer matches witness | before input | not stated | no |
| `Access::resolve` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9855-9858@4b468c5291efde39b51033d6cfc61c14c48cd03c` | AT-SPI registry owner or bus PID start time changed | before input | not stated | no |
| `Access::resolve` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9859-9860@4b468c5291efde39b51033d6cfc61c14c48cd03c` | AT-SPI registry process image no longer matches witness | before input | not stated | no |
| `Access::resolve` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9874-9877@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Remaps any non-deadline, non-runtime error code to `CHANGED` | before input | not stated | no |
| `Access::window` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9923@4b468c5291efde39b51033d6cfc61c14c48cd03c` | More than one visible matching window found | no input at all | not stated | yes: `Role::Frame`, `Role::Window`, `Role::Dialog`, `Role::FileChooser` (line 9894) |
| `Access::window` | `CHANGED` (`"ax_target_changed"`) | `[CITED] src/authority.rs:9927@4b468c5291efde39b51033d6cfc61c14c48cd03c` | No visible matching window found | no input at all | not stated | yes: `Role::Frame`, `Role::Window`, `Role::Dialog`, `Role::FileChooser` (line 9894) |
| `ScopedBrowserPress::capture` | `"outside_frame"` | `[CITED] src/authority.rs:9985-9986@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Window origin plus offset overflows `i16` X11 coordinates | before input | not stated | yes: X11, Browser (comment line 9980) |
| `ScopedBrowserPress::capture` | `"visual_mismatch"` | `[CITED] src/authority.rs:9999-10002@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Image depth or visual differs from X11 root screen | before input | not stated | yes: X11, Browser (comment line 9980) |
| `ScopedBrowserPress::capture` | `"unsupported_layout"` | `[CITED] src/authority.rs:10007@4b468c5291efde39b51033d6cfc61c14c48cd03c` | No X11 pixmap format matches reply depth | before input | not stated | yes: X11, Browser (comment line 9980) |
| `ScopedBrowserPress::capture` | `"unsupported_visual"` | `[CITED] src/authority.rs:10014@4b468c5291efde39b51033d6cfc61c14c48cd03c` | No X11 visual entry matches reply visual ID | before input | not stated | yes: X11, Browser (comment line 9980) |
| `ScopedBrowserPress::arm` | `Ok(None)` | `[CITED] src/authority.rs:10034-10040@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Pixels mismatch baseline, hover not clean, or path outside region | before input | not stated | yes: Browser (struct `ScopedBrowserPress`) |
| `ScopedBrowserPress::arm` | `Ok(None)` | `[CITED] src/authority.rs:10049-10051@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Expanded outer box equals `proof.region` (no perimeter) | before input | not stated | yes: Browser (struct `ScopedBrowserPress`) |
| `ScopedBrowserPress::arm` | `Ok(None)` | `[CITED] src/authority.rs:10053-10058@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Cropped interior of outer capture differs from `pixels` | before input | not stated | yes: Browser (struct `ScopedBrowserPress`) |
| `ScopedBrowserPress::qualifies` | `None` | `[CITED] src/authority.rs:10109-10114@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Changed pixel falls outside scope box or drag corridor | after input | outer changes veto the witness (comment line 10082) | yes: Browser (struct `ScopedBrowserPress`) |
| `ScopedBrowserPress::qualifies` | `Some(false)` | `[CITED] src/authority.rs:10118@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Fewer than 4 changed pixels or none within 4 px of press/drag | after input | at least one changed pixel must lie adjacent to pressed pixel or swept drag segment (comment lines 10082-10083) | yes: Browser (struct `ScopedBrowserPress`) |
| `ScopedBrowserPress::paint` | `Ok(None)` | `[CITED] src/authority.rs:10144-10146@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Window, geometry token, or control token changed during polling | after input | not stated | yes: Browser (struct `ScopedBrowserPress`) |
| `ScopedBrowserPress::paint` | `Ok(None)` | `[CITED] src/authority.rs:10148-10150@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `x11::browser_surface` is no longer empty | after input | not stated | yes: X11, Browser (`x11::browser_surface`) |
| `ScopedBrowserPress::paint` | `Err(error)` on `"deadline" \| CHILD_DEADLINE`, else `Ok(None)` | `[CITED] src/authority.rs:10156-10159@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Deadline errors propagate; other capture errors drop witness to `Ok(None)` | after input | not stated | yes: Browser (struct `ScopedBrowserPress`) |
| `ScopedBrowserPress::paint` | `Ok(None)` | `[CITED] src/authority.rs:10162-10164@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `qualifies(&rgb)` returned `None` (outer change veto) | after input | not stated | yes: Browser (struct `ScopedBrowserPress`) |
| `ScopedBrowserPress::paint` | `break` | `[CITED] src/authority.rs:10165-10167@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Prompt window (75 ms click / 150 ms drag) expired | after input | not stated | yes: Browser (struct `ScopedBrowserPress`) |
| `ScopedBrowserPress::paint` | `Ok(None)` | `[CITED] src/authority.rs:10175-10177@4b468c5291efde39b51033d6cfc61c14c48cd03c` | No qualifying paint frame captured before cutoff | after input | not stated | yes: Browser (struct `ScopedBrowserPress`) |
| `ScopedBrowserPress::paint` | `Ok(None)` | `[CITED] src/authority.rs:10191@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Settlement window expired before returning `ScopedBrowserPaint` | after input | not stated | yes: Browser (struct `ScopedBrowserPress`) |
| `RasterFence::known_extent` | `false` | `[CITED] src/authority.rs:10218-10220@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Unknown X11 event buffer is empty | after input | cannot establish coverage of subscribing drawable (comment lines 10212-10213) | yes: X11 |
| `RasterFence::known_extent` | `false` | `[CITED] src/authority.rs:10228-10238@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Damage event length, level, drawable, id, size, or bounds invalid | after input | child damage coordinates, different report level, or short event cannot establish coverage of subscribing drawable (comment lines 10212-10213) | yes: X11 (DAMAGE event) |
| `RasterFence::wait_region` | `Ok(false)` | `[CITED] src/authority.rs:10255,10278@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `pending.len()` reached `RASTER_PENDING_LIMIT` or `until` expired | after input | not stated (comment line 10244 notes no X event here can qualify a hover or establish a settled frame) | yes: X11 (DAMAGE event, comment line 10260) |

## 2. Places that check the same thing twice (pairs of lines)

- `x11::start(self.bus.0)? == self.bus.1`: `(9632, 9614)` (`Access::connection` called from `insert_readback` at 9537, re-checked at 9614); `(9632, 9727)` (`run_edges` calls `connection` at 9673); `(9632, 9856)` (`resolve` calls `connection` at 9777).
- `self.image.witness(self.registry.0, self.registry.1, CHANGED)?`: `(9633-9634, 9617-9618)` (`insert_readback`); `(9633-9634, 9724-9725)` (`run_edges`); `(9633-9634, 9859-9860)` (`resolve`).
- AT-SPI registry `GetNameOwner`: `(9649, 9609-9612)` (`connection` and `insert_readback`); `(9649, 9674)` (`connection` and `run_edges`); `(9649, 9853-9856)` (`connection` and `resolve`).
- `atspi::identity(&bus, &id, app, w.pid)` (external helper called twice per method): `(9541, 9608)` (`insert_readback`); `(9676, 9723)` (`run_edges`); `(9797, 9851)` (`resolve`).
- `check_receiver()` editable role and `State::Focused` check (defined at 9546-9553): `(9576, 9590)` (`insert_readback`).
- `position()` character count, caret offset, and selection count: `(9577, 9587)` (`insert_readback`).
- Screen-to-window `i32::checked_sub` on `(x, y)`: `(9593-9598, 9830-9833)` (`insert_readback` and `resolve`).
- `check_window()` (`run.window.check()?` and `authority_live()?`, defined at 10133-10138): `(10141, 10161)` and `(10161, 10190)` (`ScopedBrowserPress::paint`).
- `cutoff` deadline check in `ScopedBrowserPress::paint`: `(10140, 10165)`.
- `self.dirty` latch check in `RasterFence::wait_region`: `(10252, 10263)` and `(10263, 10270)`.

## 3. Count and range

- **Row count:** 61
- **First line read:** 9499
- **Last line read:** 10280
