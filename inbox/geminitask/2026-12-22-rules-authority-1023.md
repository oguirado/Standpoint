---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: run-20261222-180033-p700020
key: rules-authority-1023
target: wiki
order: P700020
---

# P700020 · The rules that refuse, `src/authority.rs` lines 1023 to 1863

**TL;DR:** Static audit of `src/authority.rs` lines 1023–1863 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` via `bench/packets/RULES-002.md`. Lists 76 places where the code refuses, stops accepting input, invalidates state, or marks a value uncertain or unproved. Records duplicate check pairs across lines 1023–1863. No code changes, opinions, or designs included.

Source packet: `bench/packets/RULES-002.md` (`src/authority.rs` lines 1023–1863 at `4b468c5291efde39b51033d6cfc61c14c48cd03c`).

## 1. Rules that refuse, stop accepting input, or mark uncertain/unproved

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `transient_value` | `Err(e) if e.code == "invalid_transient" => Ok(TransientValue::Malformed)` | 1026 ([CITED] src/authority.rs:1026@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `x11::transient(x, id)` fails with `invalid_transient`. | no input at all | not stated | no |
| `StartupDialog::succeeded_by` | `Some(class) => w.class.split('\0').next() == Some(class)` | 1138 ([CITED] src/authority.rs:1138@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Window class prefix does not match audited `self.class`. | no input at all | The root keeps its class unless the audited launcher names the one that it settles on. | no |
| `StartupDialog::succeeded_by` | `None => w.xid != root.xid \|\| w.class == root.class` | 1139 ([CITED] src/authority.rs:1139@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Same XID as root and class changed without audited class. | no input at all | The root keeps its class unless the audited launcher names the one that it settles on. | no |
| `StartupDialog::succeeded_by` | `(w.pid, w.start_time, &w.executable) == (root.pid, root.start_time, &root.executable)` | 1142 ([CITED] src/authority.rs:1142@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Mapped primary process tuple differs from pinned root. | no input at all | Mapped primary must belong to the pinned process. | no |
| `StartupDialog::prove_root` | `Ok((primary && birth == root.start_time && executable == root.executable).then_some(root))` | 1152 ([CITED] src/authority.rs:1152@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Unmapped root is not primary or birth/executable changed. | no input at all | Prove the unmapped root again under the caller's grab. | no |
| `StartupDialog::prove_root` | `Err(e) if unproved_link(&e) => Ok(None)` | 1156 ([CITED] src/authority.rs:1156@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Root proof call returns an `unproved_link` fault code. | no input at all | Prove the unmapped root again under the caller's grab. | no |
| `unproved_link` | `"foreign_transient"` | 1166 ([CITED] src/authority.rs:1166@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Fault code matches `foreign_transient` for startup chain read. | no input at all | A live read that no longer proves a window of a startup chain. | no |
| `unproved_link` | `"invalid_transient"` | 1167 ([CITED] src/authority.rs:1167@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Fault code matches `invalid_transient` for startup chain read. | no input at all | A live read that no longer proves a window of a startup chain. | no |
| `unproved_link` | `"stale_process"` | 1168 ([CITED] src/authority.rs:1168@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Fault code matches `stale_process` for startup chain read. | no input at all | A live read that no longer proves a window of a startup chain. | no |
| `unproved_link` | `"stale_target"` | 1169 ([CITED] src/authority.rs:1169@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Fault code matches `stale_target` for startup chain read. | no input at all | A live read that no longer proves a window of a startup chain. | no |
| `unproved_link` | `"target_mismatch"` | 1170 ([CITED] src/authority.rs:1170@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Fault code matches `target_mismatch` for startup chain read. | no input at all | A live read that no longer proves a window of a startup chain. | no |
| `unproved_link` | `"window_not_viewable"` | 1171 ([CITED] src/authority.rs:1171@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Fault code matches `window_not_viewable` for startup chain read. | no input at all | A live read that no longer proves a window of a startup chain. | no |
| `ProgramWindows::base` | `None => Ok(None)` | 1219 ([CITED] src/authority.rs:1219@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Window ID not in `live` and not the anchored root. | no input at all | not stated | no |
| `ProgramWindows::base` | `TransientValue::Malformed => return Ok(None)` | 1222 ([CITED] src/authority.rs:1222@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `transient_value` reports malformed transient property. | no input at all | not stated | no |
| `ProgramWindows::base` | `Ok(None)` | 1225 ([CITED] src/authority.rs:1225@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Transient parent chain exceeds 8 hops without a base. | no input at all | not stated | no |
| `ProgramWindows::current_startup` | `return Ok(None)` | 1241 ([CITED] src/authority.rs:1241@4b468c5291efde39b51033d6cfc61c14c48cd03c) | No open startup dialog matches `active.xid`. | no input at all | not stated | no |
| `ProgramWindows::current_startup` | `None => Ok(None)` | 1247 ([CITED] src/authority.rs:1247@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Startup chain ID not in `live` and not anchored root. | no input at all | not stated | no |
| `ProgramWindows::current_startup` | `same_target(&w, known)?;` | 1251 ([CITED] src/authority.rs:1251@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Live drawable differs from its entry in `self.live`. | no input at all | The startup dialog while `active` still is that dialog in front of the pinned root. | no |
| `ProgramWindows::current_startup` | `same_target(&w, &startup.dialog)?;` | 1253 ([CITED] src/authority.rs:1253@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Live dialog drawable differs from pinned `startup.dialog`. | no input at all | The startup dialog while `active` still is that dialog in front of the pinned root. | no |
| `ProgramWindows::current_startup` | `.then_some(startup)` | 1264 ([CITED] src/authority.rs:1264@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Startup chain empty or root tuple differs from pinned root. | no input at all | An audited root may already have the class it settles on. | no |
| `ProgramWindows::current_startup` | `Err(e) if unproved_link(&e) => Ok(None)` | 1267 ([CITED] src/authority.rs:1267@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `x11::startup_chain` fails with an `unproved_link` code. | no input at all | A broken chain only withholds the role. | no |
| `WatchedWindows::enroll` | `.map_err(\|e\| x11::target_error(id, e))?` | 1318 ([CITED] src/authority.rs:1318@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `get_geometry` reply fails for enrolled window ID. | no input at all | not stated | no |
| `WatchedWindows::enroll_program` | `require(bound, "window_unproved")?;` | 1394 ([CITED] src/authority.rs:1394@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Anchored dialog base is not `main`, or unanchored `main` index is not 0. | before input | not stated | no |
| `WatchedWindows::enroll_program` | `d.idle()?;` | 1417 ([CITED] src/authority.rs:1417@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Display custody is not idle before raising `main`. | before input | Make the initial frame available across proved siblings while preserving modal focus. | no |
| `WatchedWindows::enroll_program` | `x11::owned_pixels(x, main.xid, owns)?;` | 1418 ([CITED] src/authority.rs:1418@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `main` does not have owned pixels before focusing. | before input | Make the initial frame available across proved siblings while preserving modal focus. | no |
| `WatchedWindows::enroll_program` | `Err(error) if error.code == "drawable_obscured" => ()` | 1422 ([CITED] src/authority.rs:1422@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Overlap check reports `drawable_obscured` by a foreign cover. | before input | A foreign cover stays in place. Capture will refuse it. | no |
| `WatchedWindows::program_event` | `lost_root = startup.anchored && id == startup.root.xid && !matches!(event, Event::UnmapNotify(_));` | 1449 ([CITED] src/authority.rs:1449@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Anchored root received `DestroyNotify` or `ReparentNotify` on root. | no input at all | A reused XID starts a new generation, never the root that open proved. | no |
| `WatchedWindows::program_event` | `program.live.remove(&id).is_some() && (id == main \|\| program.active.contains(&id))` | 1455 ([CITED] src/authority.rs:1455@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `main` or active window received destroy, unmap, or reparent. | no input at all | Root events invalidate a mapped generation before a reused XID can be enrolled. | no |
| `WatchedWindows::sync_program` | `Err(Fault::refuse("foreign_transient"))` | 1474 ([CITED] src/authority.rs:1474@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Child window ID is in `program.excluded`. | no input at all | not stated | no |
| `WatchedWindows::sync_program` | `Err(e) if e.code == "foreign_transient" =>` | 1480 ([CITED] src/authority.rs:1480@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Child is excluded or `owned_drawable` returns `foreign_transient`. | no input at all | not stated | no |
| `WatchedWindows::sync_program` | `"stale_target"` | 1489 ([CITED] src/authority.rs:1489@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `owned_drawable` fails with `stale_target`; child skipped. | no input at all | not stated | no |
| `WatchedWindows::sync_program` | `"target_mismatch"` | 1489 ([CITED] src/authority.rs:1489@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `owned_drawable` fails with `target_mismatch`; child skipped. | no input at all | not stated | no |
| `WatchedWindows::sync_program` | `"window_not_viewable"` | 1489 ([CITED] src/authority.rs:1489@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `owned_drawable` fails with `window_not_viewable`; child skipped. | no input at all | not stated | no |
| `WatchedWindows::sync_program` | `if !startup.succeeded_by(&w) { continue; }` | 1501 ([CITED] src/authority.rs:1501@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Anchored root mapped but `succeeded_by(&w)` is false. | no input at all | The mapped root joins the inventory once it has its audited class. | no |
| `WatchedWindows::sync_program` | `.ok_or_else(\|\| Fault::refuse("epoch_exhausted"))?;` | 1517 ([CITED] src/authority.rs:1517@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `program.next` overflows `u32` on `checked_add(1)`. | no input at all | not stated | no |
| `owners` | `Err(e) if e.code == "stale_process" => ()` | 1548 ([CITED] src/authority.rs:1548@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `x11::process_identity(pid)` fails with `stale_process`; PID skipped. | no input at all | not stated | no |
| `Program::focused` | `require(x11::owned_focus(x, self.main.xid, owned)? == self.path, "stale_focus")` | 1565 ([CITED] src/authority.rs:1565@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Live owned focus path differs from saved `self.path`. | before input | not stated | no |
| `Program::focus_path` | `"focus_mismatch"` | 1570 ([CITED] src/authority.rs:1570@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `x11::owned_focus` fails with `focus_mismatch`; returns empty path. | no input at all | not stated | no |
| `Program::focus_path` | `"foreign_focus"` | 1570 ([CITED] src/authority.rs:1570@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `x11::owned_focus` fails with `foreign_focus`; returns empty path. | no input at all | not stated | no |
| `Program::owners` | `require([...].into_iter().all(...), "stale_process")?;` | 1587 ([CITED] src/authority.rs:1587@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `self.main` or `w` missing from `owners` or identity changed. | before input | not stated | no |
| `Program::refresh_focus` | `*control += u64::from(!same_window \|\| !child_moved && (path_changed \|\| stamp_changed \|\| departures > 0));` | 1608 ([CITED] src/authority.rs:1608@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Window changed, or unproved movement with path, stamp, or departure change. | during input | not stated | no |
| `Program::same_child_movement` | `old_chain.first().is_some_and(\|entry\| entry.0 == w.xid)` | 1631 ([CITED] src/authority.rs:1631@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Old focus chain does not start at `w.xid`. | during input | not stated | no |
| `Program::same_child_movement` | `old_chain == new_chain` | 1632 ([CITED] src/authority.rs:1632@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Top-level focus chain changed around the child. | during input | not stated | no |
| `Program::same_child_movement` | `old_child != new_child` | 1633 ([CITED] src/authority.rs:1633@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Focus child did not change between old and new paths. | during input | not stated | no |
| `Program::same_child_movement` | `(departures == 0 \|\| departures == 1 && old_child.is_none() && new_child.is_some())` | 1636 ([CITED] src/authority.rs:1636@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Departure history is not zero or one top-level-to-child move. | during input | Other histories are ambiguous. | no |
| `Program::same_child_movement` | `if x11::client_pid(x, id).ok().flatten() != Some(w.pid) { return false; }` | 1642 ([CITED] src/authority.rs:1642@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Ancestor window PID does not match `w.pid`. | during input | not stated | no |
| `Program::same_child_movement` | `let Some(tree) = x.query_tree(id).ok().and_then(\|q\| q.reply().ok()) else { return false; };` | 1645 ([CITED] src/authority.rs:1645@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `query_tree` fails while walking child ancestors. | during input | not stated | no |
| `Program::same_child_movement` | `false` | 1650 ([CITED] src/authority.rs:1650@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Ancestor walk exceeds 32 hops without reaching `w.xid`. | during input | not stated | no |
| `enroll_opening` | `require(..., "stale_process")?;` | 1669 ([CITED] src/authority.rs:1669@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Seat group PID, start time, or descendant check fails. | before input | not stated | no |
| `active` | `require(p.owned(main.pid), "foreign_transient")?;` | 1708 ([CITED] src/authority.rs:1708@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `main.pid` is not owned by the program. | no input at all | not stated | no |
| `active` | `require(x11::start(main.pid)? == main.start_time, "stale_process")?;` | 1709 ([CITED] src/authority.rs:1709@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `main.pid` start time differs from pinned `main.start_time`. | no input at all | not stated | no |
| `same_target` | `require(..., "target_mismatch")` | 1729 ([CITED] src/authority.rs:1729@4b468c5291efde39b51033d6cfc61c14c48cd03c) | PID, start time, class, parent, or executable differs from `known`. | no input at all | not stated | no |
| `joined_after` | `before.host == after.host` | 1741 ([CITED] src/authority.rs:1741@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Frame host differs before and after input. | after input | Breaks the join. | no |
| `joined_after` | `before.session == after.session` | 1742 ([CITED] src/authority.rs:1742@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Frame session differs before and after input. | after input | Breaks the join. | no |
| `joined_after` | `before.frame_id != after.frame_id` | 1743 ([CITED] src/authority.rs:1743@4b468c5291efde39b51033d6cfc61c14c48cd03c) | After frame has the same `frame_id` as before frame. | after input | Breaks the join. | no |
| `joined_after` | `before.source == after.source` | 1744 ([CITED] src/authority.rs:1744@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Frame source differs before and after input. | after input | Breaks the join. | no |
| `joined_after` | `before.stride == after.stride` | 1745 ([CITED] src/authority.rs:1745@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Frame stride differs before and after input. | after input | Breaks the join. | no |
| `joined_after` | `before.depth == after.depth` | 1746 ([CITED] src/authority.rs:1746@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Frame depth differs before and after input. | after input | Breaks the join. | no |
| `joined_after` | `before.bpp == after.bpp` | 1747 ([CITED] src/authority.rs:1747@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Frame bytes-per-pixel differs before and after input. | after input | Breaks the join. | no |
| `joined_after` | `ack["frame_id"].as_str() == Some(&before.frame_id)` | 1748 ([CITED] src/authority.rs:1748@4b468c5291efde39b51033d6cfc61c14c48cd03c) | ACK `frame_id` does not match `before.frame_id`. | after input | Breaks the join. | no |
| `joined_after` | `ack["control_epoch"].as_u64() == own` | 1749 ([CITED] src/authority.rs:1749@4b468c5291efde39b51033d6cfc61c14c48cd03c) | ACK `control_epoch` is not `before.control_epoch + 1`. | after input | Breaks the join. | no |
| `joined_after` | `own.and_then(\|own\| own.checked_add(later)) == Some(after.control_epoch)` | 1750 ([CITED] src/authority.rs:1750@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `after.control_epoch` does not equal `own + later`. | after input | Any other advance of the control epoch still breaks the join. | no |
| `joined_after` | `after.sequence > before.sequence` | 1751 ([CITED] src/authority.rs:1751@4b468c5291efde39b51033d6cfc61c14c48cd03c) | After frame sequence is not greater than before sequence. | after input | Breaks the join. | no |
| `joined_after` | `after.geometry_epoch == before.geometry_epoch` | 1752 ([CITED] src/authority.rs:1752@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Geometry epoch changed between before and after frames. | after input | Breaks the join. | no |
| `joined_after` | `drawable(before) == drawable(after)` | 1753 ([CITED] src/authority.rs:1753@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Drawable `(xid, pid, start_time, width, height)` changed. | after input | Breaks the join. | no |
| `ProgramEditHistory::from_edit` | `let (before, after) = (before["text"].as_str()?, after["text"].as_str()?);` | 1822 ([CITED] src/authority.rs:1822@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Before or after editable view lacks string `text`. | after input | not stated | no |
| `ProgramEditHistory::from_edit` | `(before != after).then(...)` | 1823 ([CITED] src/authority.rs:1823@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Editable text did not change across edit. | after input | not stated | no |
| `ProgramAx::failed` | `APP_UNREGISTERED => Self::Pending(error)` | 1846 ([CITED] src/authority.rs:1846@4b468c5291efde39b51033d6cfc61c14c48cd03c) | AX error code matches `APP_UNREGISTERED`. | after input | not stated | no |
| `ProgramAx::failed` | `WINDOW_MISMATCH => Self::Pending(error)` | 1847 ([CITED] src/authority.rs:1847@4b468c5291efde39b51033d6cfc61c14c48cd03c) | AX error code matches `WINDOW_MISMATCH`. | after input | not stated | no |
| `ProgramAx::failed` | `EDITABLE_MISSING => Self::Pending(error)` | 1848 ([CITED] src/authority.rs:1848@4b468c5291efde39b51033d6cfc61c14c48cd03c) | AX error code matches `EDITABLE_MISSING`. | after input | not stated | no |
| `ProgramAx::failed` | `EDITABLE_UNAVAILABLE => Self::Pending(error)` | 1849 ([CITED] src/authority.rs:1849@4b468c5291efde39b51033d6cfc61c14c48cd03c) | AX error code matches `EDITABLE_UNAVAILABLE`. | after input | not stated | no |
| `ProgramAx::failed` | `"ax_deadline" => Self::Pending(error)` | 1850 ([CITED] src/authority.rs:1850@4b468c5291efde39b51033d6cfc61c14c48cd03c) | AX error code matches `ax_deadline`. | after input | not stated | no |
| `ProgramAx::failed` | `"ax_receiver_changed" => Self::Pending(error)` | 1851 ([CITED] src/authority.rs:1851@4b468c5291efde39b51033d6cfc61c14c48cd03c) | AX error code matches `ax_receiver_changed`. | after input | not stated | no |
| `ProgramAx::failed` | `"ax_editable_changed" => Self::Pending(error)` | 1852 ([CITED] src/authority.rs:1852@4b468c5291efde39b51033d6cfc61c14c48cd03c) | AX error code matches `ax_editable_changed`. | after input | not stated | no |
| `ProgramAx::failed` | `_ => Self::Unavailable(error)` | 1853 ([CITED] src/authority.rs:1853@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Any other AX error code marks state unavailable. | after input | not stated | no |
| `ProgramAx::sample` | `Self::Pending(error) \| Self::Unavailable(error) => Err(error.clone())` | 1860 ([CITED] src/authority.rs:1860@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `ProgramAx` is `Pending` or `Unavailable` instead of `Joined`. | after input | not stated | no |

## 2. Places that check the same thing twice (pairs of lines)

- Lines **1142 and 1263–1264**: `StartupDialog::succeeded_by` and `ProgramWindows::current_startup` both compare `(pid, start_time, executable)` against `startup.root`.
- Lines **1152–1154 and 1581–1586**: `StartupDialog::prove_root` and `Program::owners` both check that live `(birth, executable)` matches pinned `(start_time, executable)`.
- Lines **1166 and 1480**: `unproved_link` and `sync_program` both match `"foreign_transient"`.
- Lines **1169 and 1489**: `unproved_link` and `sync_program` both match `"stale_target"`.
- Lines **1170 and 1489**: `unproved_link` and `sync_program` both match `"target_mismatch"`.
- Lines **1171 and 1489**: `unproved_link` and `sync_program` both match `"window_not_viewable"`.
- Lines **1251 and 1253**: `ProgramWindows::current_startup` calls `same_target(&w, known)?` and, when `id == startup.dialog.xid`, immediately calls `same_target(&w, &startup.dialog)?` on the same `w`.
- Lines **1253 and 1278**: `ProgramWindows::current_startup` and `ProgramWindows::retire_retyped_startup` both call `same_target` against `startup.dialog`.
- Lines **1408 and 1510**: `WatchedWindows::enroll_program` calls `same_target(&current, main)?` after `sync_program` checks `same_target(&w, known)` for `live` entries.
- Lines **1474 and 1480**: `WatchedWindows::sync_program` synthesizes `Err(Fault::refuse("foreign_transient"))` for excluded IDs and matches `"foreign_transient"` on line 1480.
- Lines **1560 and 1668**: `Program::owned` and `enroll_opening` both check `x11::descends_from` against the root process.
- Lines **1585 and 1667**: `Program::owners` and `enroll_opening` both compare live `start_time` against the pinned start time.
- Lines **1667 and 1709**: `enroll_opening` and `active` both compare `x11::start(pid)?` against the pinned `start_time`.
- Lines **1418 and 1577**: `WatchedWindows::enroll_program` and `Program::pixels` both call `x11::owned_pixels`.

## 3. Count and line range

- **Row count:** 76
- **First line read:** 1023
- **Last line read:** 1863
