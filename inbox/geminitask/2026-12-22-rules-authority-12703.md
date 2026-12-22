---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: gt-20261222-1859-7c4a
key: rules-authority-12703
target: wiki
order: P700170
---

**TL;DR:** Static audit of `src/authority.rs` lines 12703–13386 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (from `bench/packets/RULES-017.md`). Lists every refusal, input rejection, pixel-exclusion guard, unproved (`false`/`None`) return, and `uncertain`/`revoke` transition in code order (51 rows), plus duplicate-check line pairs. No recommendations, designs, or code changes.

## 1. Refusal, rejection, unproved, and uncertain sites

| function | reason text or state, literal | line | condition in plain words (≤20 words) | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `rows` | `"invalid_extent"` | `[CITED] src/authority.rs:12724@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Frame byte length, stride (`width * 3`), positive dimensions, or region bounds fail validation. | before input | not stated | no |
| `hover_clean` | `false` | `[CITED] src/authority.rs:12812@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `RasterHoverTail::Sample(rgb)` has no `pre_input` sample or differs from `pre_input`. | after input | not stated | no |
| `hover_clean` | `false` | `[CITED] src/authority.rs:12813@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Hover tail state is `RasterHoverTail::Unavailable`. | after input | not stated | no |
| `RasterComparator::changed` | `false` | `[CITED] src/authority.rs:12832@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `proof.dispatched` is `false`. | before input | not stated | no |
| `RasterComparator::changed` | `false` | `[CITED] src/authority.rs:12854@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Frame extent, comparator coverage, `before_rgb`, or `live_before` length disagrees with `after`. | after input | not stated | no |
| `RasterComparator::changed` | `continue` (pixel excluded) | `[CITED] src/authority.rs:12874@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Pixel matches `before` or `live_before`, or falls in comparator mask or hidden popups. | after input | not stated | no |
| `RasterComparator::changed` | `continue` (pixel excluded) | `[CITED] src/authority.rs:12881@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Pixel lies outside `effect_bounds` (`Xcalc` readout or `Document` bounds). | after input | not stated | yes: `Xcalc` |
| `RasterComparator::changed` | `continue` (pixel excluded) | `[CITED] src/authority.rs:12889@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Pixel lies at distance `>= RASTER_CLICK_RADIUS` from `positioned_click`. | after input | Action-local evidence within the caller's region (comment lines 12883–12884). | no |
| `RasterComparator::changed` | `continue` (pixel excluded) | `[CITED] src/authority.rs:12892@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Pixel lies inside `caret` region. | after input | not stated | no |
| `RasterComparator::changed` | `continue` (pixel excluded) | `[CITED] src/authority.rs:12900@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Pixel lies within 24 px of multi-event pointer gesture endpoints. | after input | Multi-event pointer gestures exclude their endpoints (comment line 12894). | no |
| `RasterComparator::changed` | `false` | `[CITED] src/authority.rs:12920@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Fewer than 9 changed pixels, or bounding box width or height under 3. | after input | not stated | no |
| `RasterComparator::changed` | `count + excluded != width * height` (`false`) | `[CITED] src/authority.rs:12930@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Small (≤16×40) non-click-dot solid changed rectangle has no visible hole. | after input | Small solid change is ambiguous without a visible gap or checked pointer dot (comment lines 12909–12910, 12925–12926). | no |
| `RasterEditable::selected_text` | `"clipboard_selection_missing"` | `[CITED] src/authority.rs:12959@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.selection` is `None`. | before input | not stated | no |
| `RasterEditable::selected_text` | `"clipboard_selection_missing"` | `[CITED] src/authority.rs:12962@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Selection fails `start < end && end <= self.text.chars().count()`. | before input | not stated | no |
| `RasterEditable::selected_text` | `"invalid_clipboard_text"` | `[CITED] src/authority.rs:12967@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Selected text fails `crate::action::valid_text(&text, false)`. | before input | not stated | no |
| `RasterEditable::proves_replacement` | `false` | `[CITED] src/authority.rs:12974@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Selection bounds invalid, `after.selection` present, caret wrong, unchanged, or spliced text mismatches. | after input | not stated | no |
| `RasterEditable::proves_key` | `false` | `[CITED] src/authority.rs:13011@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `start > end`, `end > length`, or `self.caret > length`. | after input | not stated | no |
| `RasterEditable::proves_key` | `false` | `[CITED] src/authority.rs:13063@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Key chord or editable transition does not match any supported arm. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13099@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `Document` receiver has no matching frame/drawable publication snapshot or document differs. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13102@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `XcalcReadout::read` does not equal `Some(*readout)`. | after input | not stated | yes: `Xcalc` |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13110@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `b.program_edit` is `None`. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13117@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `edit.publication` is `None` or frame/drawable mismatches. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13120@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `edit.raster_access` is `None`. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13123@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `x11::title` returns `Err`. | after input | not stated | yes: `X11` |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13126@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `publication.snapshot()` returns `Err`. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13130@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `snapshot.editable` returns `Err`. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13133@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `RasterTargetView::from` fails for editable target. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13139@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `snapshot.click_views()` is not a JSON array. | after input | not stated | no |
| `raster_readback_into` | `joined.is_some()` (`false`) | `[CITED] src/authority.rs:13147@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Issued widget is missing and `receiver_successor` returns `None`. | after input | Disappearance alone proves nothing without joining an owned successor (comment lines 13250–13251). | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13150@4b468c5291efde39b51033d6cfc61c14c48cd03c` | More than one snapshot row matches `issued.view.same_widget`. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13161@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `access.receiver(...)` returns `Err`. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13164@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `!issued.same_object(&after)`. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13190@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Tab/Shift-Tab does not move focus from `issued` to a unique different object. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13202@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-editable gesture is not Click, DoubleClick, or Enter (`[0xff0d]`), or lacks activation proof. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13206@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `!editable.focused`. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13212@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Deserializing `before` or `editable` as `RasterEditable` fails. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13215@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Ctrl+Y/Ctrl+Z lacks matching `edit.history`, receiver, text transition, or valid caret. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13234@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Click/DoubleClick on editable changes text or changes none of activation, caret, selection. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13240@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Drag on editable changes text, leaves selection `None`, or leaves selection unchanged. | after input | not stated | no |
| `raster_readback_into` | `false` | `[CITED] src/authority.rs:13244@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Editable gesture does not match any supported arm. | after input | not stated | no |
| `receiver_successor` | `None` | `[CITED] src/authority.rs:13264@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `proof.successor_basis` is `None`. | after input | not stated | no |
| `receiver_successor` | `None` | `[CITED] src/authority.rs:13266@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Gesture is not `Gesture::Click(x, y)`. | after input | not stated | no |
| `receiver_successor` | `None` | `[CITED] src/authority.rs:13284@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Issued name empty, basis or inventory incomplete, row count mismatches, or click outside region. | after input | Joins disappearing named click receiver only from complete inventories inside proof region (comment lines 13248–13251). | no |
| `receiver_successor` | `None` | `[CITED] src/authority.rs:13295@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Any published row fails `RasterTargetView::control(row)`. | after input | not stated | no |
| `receiver_successor` | `None` | `[CITED] src/authority.rs:13300@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Published inventory still holds `issued.path()` or same `role` and `name`. | after input | A receiver that moved or merely changed state did not disappear (comment line 13296). | no |
| `receiver_successor` | `None` | `[CITED] src/authority.rs:13302@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `access.successor(&b.w, title, gesture)` returns `Err`. | after input | not stated | no |
| `receiver_successor` | `None` | `[CITED] src/authority.rs:13312@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Successor fails `succeeds`, click outside bounds, not uniquely published, or existed in pre-click `basis`. | after input | Uncovering or reflowing a control that existed pre-click is not a successor (comment lines 13310–13311). | no |
| `visual_gesture` | `"invalid_visual_click"` | `[CITED] src/authority.rs:13333@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Action is `"click"` or `"click_at"` and `a.point()` is `None`. | before input | not stated | no |
| `visual_gesture` | `"invalid_clipboard_action"` | `[CITED] src/authority.rs:13338@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Action is `"key_visible"` with chord `[0xffe3, 0x63]` (Ctrl+C). | before input | not stated | no |
| `visual_gesture` | `"unsupported_action"` | `[CITED] src/authority.rs:13346@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `a.kind` is not a supported visual action name. | before input | not stated | no |
| `Visual::execute` | `b.uncertain = true; b.revoke();` | `[CITED] src/authority.rs:13368@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `execute_visual` panics while `focus.is_some()` (inside `catch_unwind`). | during input | not stated | no |

## 2. Duplicate checks (pairs of lines)

- `12718` and `12849`: both check `frame::extent(w, h) == <slice>.len()` (`rows` on `before`, `RasterComparator::changed` on `after`).
- `12772` and `12851`: both check `before.len() != after.len()` (`differs` and `RasterComparator::changed`).
- `12961` and `12975`: both check `end <= self.text.chars().count()` (`selected_text` and `proves_replacement`).
- `12961` and `13010`: both check selection ordering and `end <= text char count` (`selected_text` and `proves_key`).
- `12974` and `13010`: both check `start <= end && end <= length` (`proves_replacement` and `proves_key`).
- `12978` and `12994`: both reject no-op replacement (`proves_replacement` and `proves_key` `replace` closure).
- `12979` and `12995`: both check `after.selection.is_none()`, `after.caret == start + inserted_len`, and exact spliced text equality (`proves_replacement` lines 12979–12985 and `proves_key` lines 12995–13002).
- `13093` and `13109`: both check `b.program_edit`, `edit.publication`, `frame`/`drawable` match, and `publication.snapshot()` (`raster_readback_into` lines 13093–13099 `Document` branch and lines 13109–13127 `Control` branch).
- `13144` and `13305`: both match published targets via `.same_widget(view)` (`raster_readback_into` and `receiver_successor`).
- `13149` and `13306`: both check uniqueness in the published widget list via iterator `.next()` (`raster_readback_into` lines 13149–13151 and `receiver_successor` lines 13306–13309; also focused uniqueness at `13194`).
- `13282` and `13313`: both call `holds(...)` to verify the click point is inside bounds (`proof.region` at 13282, `successor.view.bounds` at 13313).
- `13297` and `13315`: both check that a path or widget view is absent from a target list (`published` for `issued` at 13297–13299, pre-click `basis` for `successor` at 13315–13319).

## 3. Scope and counts

- **Row count:** 51 rows
- **First line read:** `12703`
- **Last line read:** `13386`
