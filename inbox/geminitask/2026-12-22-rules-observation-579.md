---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: run-20261222-2236-p700630
key: rules-observation-579
target: wiki
order: P700630
---

Source audited: `[CITED] standpoint/observation.py:579-884@4b468c5291efde39b51033d6cfc61c14c48cd03c` (packet `bench/packets/RULES-063.md`).

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/observation.py

Note on constant literals (verified in `standpoint/observation.py@4b468c5291efde39b51033d6cfc61c14c48cd03c`):
- `CLICK_AT_FALLBACK = "click_at_fallback:"` (line 25)
- `TEXT_RECEIVER_EFFECTS = {"single_line": "exact-text-single-line", "multiline": "exact-text-multiline"}` (line 26)
- `BROWSER_FIRST_PAINT_PENDING = "browser_first_paint_pending"` (line 30)
- `BROWSER_VISUAL_PENDING = "browser_visual_pending"` (line 33)
- `COMPACT_TARGET_LIMIT = 24`, `_COMPACT_CALCULATOR_LIMIT = 12`, `_COMPACT_EDITABLE_PROGRAM_LIMIT = 12` (lines 34–36)

## 1. Refusal, input-stop, and uncertainty rules (`standpoint/observation.py:579-884`)

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `public_observation` | `visual_pending = False` | 590–591 | Not an unmodal CDP browser with `visual_pending` or `first_paint_pending` set to `True` | before input | Comment: only positive native witness on owned, unmodal CDP document counts; painted-empty/unknown keep ordinary visual path | yes: `browser`, `cdp` |
| `public_observation` | `clipboard_ready = False` | 599 | `clipboard` false, not browser, `modal` true, or `visual_pending` true | before input | not stated | yes: `browser` |
| `public_observation` | `raster_actions = set()` | 600–601 | Not (`raster` and `kind != "program"` and (`compact` or browser `visual_lane` with `"targets"` in `include`)) | before input | not stated | yes: `browser`, `program` |
| `public_observation` | `program_raster = False` | 604 | Not (`kind == "program"` and `raster` and (`compact` or `visual_lane` with `"targets"` in `include`)) | before input | Comment: partial view without targets stays reviewer-side | yes: `program` |
| `public_observation` | `"ax_witness_unavailable"` / `{"ax_readiness": "unavailable", "reason": reason}` / `semantic_witness = None` | 608–610 | `reason == "ax_witness_unavailable"` after `_read_program_witness` and `_edit_witness` | before input | not stated | yes: `ax` |
| `public_observation` | `clipboard_ready = witness.get("text_receiver") in TEXT_RECEIVER_EFFECTS` | 615–616 | Program surface with `clipboard`, not `modal`, focused `edit`, and receiver not `"single_line"` or `"multiline"` | before input | not stated | yes: `program` |
| `public_observation` | `"ax_click_budget_omitted"` | 625–626 | `click_budget_omitted` is truthy from `_program_click_targets` | before input | not stated | yes: `ax` |
| `public_observation` | `"ax_click_inventory_changed"` | 627–628 | `semantic_witness` exists and `click_inventory_changed` is `True` | before input | not stated | yes: `ax` |
| `public_observation` | `cut_limitations` | 629–630 | `semantic_witness` is not `None` (extends limitations returned by `_program_tree_cut`) | before input | not stated | no |
| `public_observation` | `reason` | 631–632 | `edit is None` after `_edit_witness` | before input | not stated | no |
| `public_observation` | `"type"` omitted from `actions` | 635–636 | Program textbox lacks `input_available`, `edit["focused"]`, or `edit["selection"] is None` | before input | not stated | yes: `program`, `textbox` |
| `public_observation` | `"key"` omitted from `actions` | 637–638 | Program textbox lacks `input_available`, `edit["focused"]`, `program_save`, or `program_save(edit["text"])` | before input | not stated | yes: `program`, `textbox` |
| `public_observation` | `input_available = any(target["actions"] for target in targets)` | 648 | No program target in `targets` has any allowed action | before input | not stated | yes: `program` |
| `public_observation` | `"no_actionable_target"` | 666–667 | Compact mode with `raster_actions`, no `visual`, and no target with actions | before input | not stated | no |
| `public_observation` | `{"status": "omitted"}` | 668 | `image_reason` is `None` (`"image"` not in `include` and no fallback image reason) | no input at all | not stated | no |
| `public_observation` | `raster_actions.clear()`, `visual = []`, `mark_limits = None` | 669–672 | `image_reason` is set and `"sha256"` is missing from `image` | before input | not stated | no |
| `public_observation` | `f"{CLICK_AT_FALLBACK}{target['id']}:{midpoint['x']},{midpoint['y']}"` (`"click_at_fallback:"`) | 680–682 | `"click_at"` in `raster_actions`, target in `click_refusals`, midpoint does not intersect another `atspi` row | before input | not stated | yes: `atspi` |
| `public_observation` | `inventory = inventory[:limit]` / `omitted = max(0, len(inventory) - limit)` | 698–706 | Compact mode without `"targets"` in `include` exceeds 24 (or 12 for calculator / editable program) | before input | Comment: leave room for the editor value and its focus and readiness fields | yes: `calculator`, `program` |
| `public_observation` | `label_marks = False` | 711 | `retained_marks <= 0`, `labels_on_request` is true, or `visual_pending` is true | no input at all | Comment: labels and OCR read the frame; neither spawns on a frame proved blank | no |
| `public_observation` | `read_ocr = False` | 712 | `"ocr"` not in `include`, or `visual_pending` is true with `ocr_text is None` | no input at all | Comment: labels and OCR read the frame; neither spawns on a frame proved blank | no |
| `public_observation` | `{"status": "omitted"}` | 717 | Neither `read_ocr` nor `read_label_blocks` runs | no input at all | not stated | no |
| `public_observation` | `"image_" + image["status"]` | 721–722 | `"status"` in `image` and not (compact and `image["status"] == "omitted"`) | no input at all | not stated | no |
| `public_observation` | `"ocr_" + ocr["status"]` | 723–724 | `ocr["status"] != "available"` and (not compact or `"ocr"` in `include`) | no input at all | not stated | no |
| `public_observation` | `f"unproved_browser_popup:{target['id']}"` | 725–730 | `kind == "browser"`, target `source == "cdp"`, and `id` starts with `"datalist-"` | before input | not stated | yes: `browser`, `cdp`, `datalist-` |
| `public_observation` | `"ocr_failed"` | 735–738 | `label_marks`, not `read_ocr`, `ocr["status"] == "failed"`, and unnamed visual row in `inventory` | no input at all | not stated | no |
| `click_limits` | `f"{click_refusals[target]}:{target}"` and `point_hints[target]` | 741–743 | Target id in `rows` is present in `click_refusals` or `point_hints` | before input | not stated | no |
| `label_page` | `return click_limits(rows)` | 751–752 | `visual_pending` is true or `rows` has no `"visual"` row | no input at all | not stated | no |
| `label_page` | `"mark_labels_on_request"` | 753–754 | `labels_on_request` is true on a paginated target page | no input at all | not stated | no |
| `label_page` | `return None` | 762–763 | `_label_targets(..., require_inventory=True)` returns `None` | no input at all | not stated | no |
| `label_page` | `reason` | 764–765 | `reason in _OCR_LIMITATIONS` on a paginated target page | no input at all | not stated | no |
| `label_page` | `"ocr_failed"` | 766–769 | Not `read_ocr`, `ocr["status"] == "failed"`, and unnamed visual row in `rows` | no input at all | not stated | no |
| `public_observation` | `mark_limits["labels"] = "on_request"` / `"mark_labels_on_request"` | 774–776 | `mark_limits` exists, `labels_on_request` is true, and `retained_marks` is non-zero | no input at all | not stated | no |
| `public_observation` | `mark_limits["truncated"]` set to `True` | 778 | `not mark_limits["scan_complete"]` or `mark_limits["omitted"] > 0` | no input at all | not stated | no |
| `public_observation` | `reason` | 779–780 | `reason in _OCR_LIMITATIONS` after main-page labeling/OCR | no input at all | not stated | no |
| `public_observation` | `"structure_omitted"` | 782–783 | `"structure"` not in `include` | no input at all | not stated | no |
| `public_observation` | `"structure_unavailable"` | 784–785 | `"structure"` in `include` and `source == "none"` | no input at all | not stated | no |
| `public_observation` | `pending` | 795 | `kind == "browser"`, `source == "cdp"`, not `modal`, `first_paint_pending is True`, and `not targets` | before input | not stated | yes: `browser`, `cdp` |
| `public_observation` | `"targets_omitted"` | 796–797 | `"targets"` not in `include` and not `compact` | no input at all | not stated | no |
| `public_observation` | `BROWSER_FIRST_PAINT_PENDING` (`"browser_first_paint_pending"`) | 798–799 | `pending` is true (and not `targets_omitted` branch) | before input | not stated | yes: `browser` |
| `public_observation` | `"targets_unavailable"` | 800–801 | Neither `targets_omitted` nor `pending`, and `inventory` is empty | before input | not stated | no |
| `public_observation` | `BROWSER_VISUAL_PENDING` (`"browser_visual_pending"`) | 802–803 | `visual_pending` is true | before input | not stated | yes: `browser` |
| `public_observation` | `"input_unavailable"` | 812–814 | After merging `raster_actions`, `"select_window"`, and `clipboard_ready`, `input_available` is false | before input | not stated | no |
| `public_observation` | `"text_keymap_only"` | 834–835 | `"type_visible"` in `raster_actions`, `kind == "program"`, unproved `text_receiver`, and not `focused_edit` | before input | not stated | yes: `program` |
| `public_observation` | `"text_receiver_unproved"` | 836–837 | `"type_visible"` in `raster_actions`, unproved `text_receiver`, and browser or focused program edit | before input | not stated | yes: `browser`, `program` |
| `public_observation` | `"literal_tab_unsupported"` | 838–839 | `"type_visible"` in `raster_actions` and `text_receiver != "multiline"` | before input | not stated | no |
| `public_observation` | `"multiline_text_unsupported"` | 840–841 | `"type_visible"` in `raster_actions` and `text_receiver == "single_line"` | before input | not stated | no |

## 2. Pairs of lines that check the same thing twice

- **590–591 and 795**: both check `kind == "browser" and source == "cdp" and not modal` and `first_paint_pending is True` (line 590–591 computes `visual_pending`; line 795 checks the same prefix plus `not targets` for `pending`).
- **600 and 604**: both check `raster and (compact or ... visual_lane and "targets" in include)` (split between `kind != "program"` and `kind == "program"`).
- **616 and 832**: both check whether `text_receiver` is in `TEXT_RECEIVER_EFFECTS` (line 616 on `witness.get("text_receiver")`, line 832 on `text_receiver`).
- **648 and 666**: both evaluate `any(target["actions"] for target in targets)`.
- **648 and 812**: `input_available` is recomputed from target actions at line 648 and recomputed again with `raster_actions`, `"select_window"`, and `clipboard_ready` at line 812.
- **711 and 751**: both check `visual_pending` and presence of visual rows before labeling (`retained_marks > 0` vs `any(row["source"] == "visual" for row in rows)`).
- **711 and 753**: both check `labels_on_request` to skip mark labeling (main page vs `label_page`).
- **753 and 774**: both check `labels_on_request` to emit `"mark_labels_on_request"` (`label_page` vs main page).
- **735–738 and 766–769**: identical check `not read_ocr and ocr["status"] == "failed" and any(row["source"] == "visual" and not row["name"] for row in ...)` to add `"ocr_failed"` (main page vs `label_page`).
- **764–765 and 779–780**: identical check `if reason in _OCR_LIMITATIONS:` (`label_page` vs main page).
- **745 and 747**: `click_limits` is invoked twice when non-compact `"structure"` is included without `"targets"` (once on `inventory`, once on `targets`).

## 3. Count and range

- Rows in table: **46**
- First line read: **579** (`def public_observation(...)`)
- Last line read: **884** (`return result`)
