---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: gt-20261222-1841z-p700130
key: rules-authority-8968
target: wiki
order: P700130
---

**TL;DR**
Static audit of `src/authority.rs` lines 8968 to 9498 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (read from `bench/packets/RULES-013.md`).
Found **34** places where the code refuses, stops accepting input, returns `None`, or records an unavailable/changed readback state.
`CHANGED` is defined at `[CITED] src/authority.rs:9151@4b468c5291efde39b51033d6cfc61c14c48cd03c` as `"ax_target_changed"`.
Identified 7 pairs of duplicate checks inside this slice (mostly between `raster_ax::hit` and `raster_ax::verify_editable`, plus `raster_ax::parent_of` and `raster_ax::in_window`).

## 1. Refusals, input stops, and uncertain/unproved states

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `browser_actions` | `"click"` only (omits `"type"`, `"key"`) | `[CITED] src/authority.rs:8991@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Field is not editable or `field.row["focused"]` is not `true` | before input | not stated | no |
| `fixture_origin` | `"invalid_arguments"` | `[CITED] src/authority.rs:9008@4b468c5291efde39b51033d6cfc61c14c48cd03c` | URL lacks `http://127.0.0.1:` prefix, exceeds 2048 bytes, bad port, or invalid path chars | no input at all | Loopback origin of an entry URL without userinfo, query or fragment | no |
| `program_click_feedback` | `None` | `[CITED] src/authority.rs:9043@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `b.program_edit` is `None` | before input | An extent that is clipped, unbounded or no longer issued yields no facts | no |
| `program_click_feedback` | `None` | `[CITED] src/authority.rs:9048@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Issued publication missing or does not match `before.frame_id` and `b.w` | before input | An extent that is clipped, unbounded or no longer issued yields no facts | no |
| `program_click_feedback` | `None` | `[CITED] src/authority.rs:9049@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Publication snapshot fails or target cannot be resolved in snapshot | before input | not stated | no |
| `program_click_feedback` | `None` | `[CITED] src/authority.rs:9053@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Any target bound `x`, `y`, `w`, or `h` cannot convert to `u16` | before input | An extent that is clipped, unbounded or no longer issued yields no facts | no |
| `program_click_feedback` | `None` | `[CITED] src/authority.rs:9058@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Region overflows `u16`, exceeds frame bounds, pixel length mismatch, zero area, or exceeds `PIXELS` | before input | An extent that is clipped, unbounded or no longer issued yields no facts | no |
| `RasterTargetView::from` | `"ax_target_changed"` | `[CITED] src/authority.rs:9095@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Clicked control row is absent from `snapshot.targets` | before input | not stated | no |
| `RasterTargetView::from` | `serde_json::Error` (`?`) | `[CITED] src/authority.rs:9103@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Editable view `"bounds"` JSON does not deserialize into `(i32, i32, i32, i32)` | before input | not stated | no |
| `RasterTargetView::control` | `serde_json::Error` (`?`) | `[CITED] src/authority.rs:9111@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Control JSON row does not deserialize into `(role, name, bounds, focused)` | before input | not stated | no |
| `raster_ax::Receiver::text_receiver` | `None` | `[CITED] src/authority.rs:9196@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Receiver is not focused or lacks `State::Editable` | before input | not stated | no |
| `raster_ax::Receiver::text_receiver` | `None` | `[CITED] src/authority.rs:9204@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Editable has neither or both of `State::SingleLine` and `State::MultiLine` | before input | not stated | no |
| `raster_ax::insert_witness` | `"ax_edit_receiver_changed"` | `[CITED] src/authority.rs:9283@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Readback error code matches `insert_receiver_changed` (7 listed codes) | after input | not stated | no |
| `raster_ax::insert_witness` | `"ax_edit_readback_unavailable"` | `[CITED] src/authority.rs:9285@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Receiver is `None` or readback failed with any non-receiver-changed error | after input | not stated | no |
| `raster_ax::title` | `Fault::runtime` | `[CITED] src/authority.rs:9302@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Accessible `Name` property cannot convert to `String` | no input at all | not stated | no |
| `raster_ax::hit` | `"ax_target_changed"` (`CHANGED`) | `[CITED] src/authority.rs:9343@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Node returned by `GetAccessibleAtPoint` does not belong to `app` | before input | not stated | no |
| `raster_ax::hit` | `"ax_target_changed"` (`CHANGED`) | `[CITED] src/authority.rs:9347@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Hit descent exceeds `atspi::PROGRAM_WALK_DEPTH` or repeats a visited path | before input | not stated | no |
| `raster_ax::hit` | `"ax_target_changed"` (`CHANGED`) | `[CITED] src/authority.rs:9356@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `in_window` finds no bounded route from deepest hit to `window` | before input | not stated | no |
| `raster_ax::hit` | `"ax_target_changed"` (`CHANGED`) | `[CITED] src/authority.rs:9360@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Owned route does not contain all observed hits in order | before input | A provider can skip ancestors; the whole owned route must still contain observed hits in order | no |
| `raster_ax::hit` | `"ax_target_changed"` (`CHANGED`) | `[CITED] src/authority.rs:9370@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `Role::RootPane` node is absent from its parent's `bounded_children` | before input | not stated | yes (`Role::RootPane`) |
| `raster_ax::hit` | `"ax_target_changed"` (`CHANGED`) | `[CITED] src/authority.rs:9379@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `component_extents` fails for `Role::RootPane`'s parent | before input | not stated | yes (`Role::RootPane`) |
| `raster_ax::hit` | `"ax_target_changed"` (`CHANGED`) | `[CITED] src/authority.rs:9382@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `component_extents` fails for `Role::RootPane` node | before input | not stated | yes (`Role::RootPane`) |
| `raster_ax::hit` | `"ax_target_changed"` (`CHANGED`) | `[CITED] src/authority.rs:9383@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `atspi::embedded_pane(clip, parent, pane)` returns `false` | before input | not stated | yes (`Role::RootPane`) |
| `raster_ax::hit` | `"ax_target_changed"` (`CHANGED`) | `[CITED] src/authority.rs:9384@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Hit point is outside the `Role::RootPane` bounds | before input | not stated | yes (`Role::RootPane`) |
| `raster_ax::hit` | `Fault::runtime` | `[CITED] src/authority.rs:9390@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Raw `u32` role value fails `Role::try_from` | before input | not stated | no |
| `raster_ax::hit` | `"ax_target_changed"` (`CHANGED`) | `[CITED] src/authority.rs:9392@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Node fails `visible(states)` (`Showing`, `Visible`, not `Defunct`) | before input | not stated | no |
| `raster_ax::hit` | `"ax_target_changed"` (`CHANGED`) | `[CITED] src/authority.rs:9406@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Editable fails `atspi::editable_sensitive`, or control lacks `State::Sensitive` | before input | An editable follows the observation's rule; a control still needs Sensitive | no |
| `raster_ax::hit` | `"ax_target_changed"` (`CHANGED`) | `[CITED] src/authority.rs:9410@4b468c5291efde39b51033d6cfc61c14c48cd03c` | No node on reversed route is editable or a recognized `control_role` | before input | not stated | no |
| `raster_ax::in_window` | `None` | `[CITED] src/authority.rs:9449@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Forward BFS queue empties before reaching the ancestor chain | no input at all | Bounded route when a toolkit reports an orphaned duplicate of an ancestor | no |
| `raster_ax::in_window` | `None` | `[CITED] src/authority.rs:9476@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `LISTS` (64) BFS expansions finish without connecting to `window` | no input at all | Bounded route when a toolkit reports an orphaned duplicate of an ancestor | no |
| `raster_ax::verify_editable` | `"ax_target_changed"` (`CHANGED`) | `[CITED] src/authority.rs:9485@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Editable object path equals the `window` path | no input at all | not stated | no |
| `raster_ax::verify_editable` | `Fault::runtime` | `[CITED] src/authority.rs:9487@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Raw `u32` role value fails `Role::try_from` | no input at all | not stated | no |
| `raster_ax::verify_editable` | `"ax_target_changed"` (`CHANGED`) | `[CITED] src/authority.rs:9489@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Node fails `visible(states)`, lacks `State::Editable`, or fails `atspi::editable_sensitive` | no input at all | not stated | no |
| `raster_ax::verify_editable` | `"ax_target_changed"` (`CHANGED`) | `[CITED] src/authority.rs:9495@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `in_window` finds no bounded route from `path` to `window` | no input at all | not stated | no |

Note: `check_browser_text_surface` at `[CITED] src/authority.rs:8976@4b468c5291efde39b51033d6cfc61c14c48cd03c` delegates directly to `crate::cdp::check_browser_text_surface` (outside this slice). `raster_ax::parent_of` at `[CITED] src/authority.rs:9414@4b468c5291efde39b51033d6cfc61c14c48cd03c` returns `Option<String>` (`None` on property/parse failure, null path, or mismatched `app`). `raster_ax::insert_receiver_changed` at `[CITED] src/authority.rs:9248@4b468c5291efde39b51033d6cfc61c14c48cd03c` matches `"ax_target_changed"`, `"ax_bus_mismatch"`, `"ax_owner_mismatch"`, `"ax_peer_mismatch"`, `"ax_registry_mismatch"`, `"ax_ambiguous_window"`, and `"stale_process"`.

## 2. Duplicate checks (pairs of lines)

1. **Bounded window-membership check (`in_window`)**: `9354–9356` (`raster_ax::hit`) and `9495` (`raster_ax::verify_editable`).
2. **Visibility check (`visible(states)`)**: `9392` (`raster_ax::hit`) and `9490` (`raster_ax::verify_editable`).
3. **Editable state and sensitivity check (`State::Editable` and `atspi::editable_sensitive`)**: `9393`/`9401–9406` (`raster_ax::hit`) and `9491–9492` (`raster_ax::verify_editable`).
4. **Role conversion (`Role::try_from(raw).map_err(Fault::runtime)`)**: `9390` (`raster_ax::hit`) and `9487` (`raster_ax::verify_editable`).
5. **Same-app `ObjectRefOwned` check (`name_as_str() == Some(app)`)**: `9343` (`raster_ax::hit`) and `9417` (`raster_ax::parent_of`).
6. **Null AT-SPI path check (`is_null()` / `NULL`)**: `9340` (`raster_ax::hit`) and `9417` (`raster_ax::parent_of`) (also `child == NULL` at `9452` in `raster_ax::in_window`).
7. **Walk-depth and cycle guard**: `9348–9349` (`raster_ax::hit`) and `9432`/`9442` (`raster_ax::in_window`).

## 3. Count and range

- **Row count:** 34
- **First line read:** 8968
- **Last line read:** 9498
