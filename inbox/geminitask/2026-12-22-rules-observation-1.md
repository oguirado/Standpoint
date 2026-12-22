---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: gt-20261222-2235-obs1
key: rules-observation-1
target: wiki
order: P700620
---

Source: `standpoint/observation.py`, lines 1 to 578, at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (from `bench/packets/RULES-062.md`).

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/observation.py

## 1. Rules that refuse, stop accepting input, or mark state uncertain/unproved

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `compact_browser_tabs` | `"visual_unpainted"` | 80 `[CITED] standpoint/observation.py:80@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Active tab keeps unpainted status when `visual_status` equals `"visual_unpainted"`. | no input at all | not stated | no |
| `ObservationEvidence._check_directory` | `"observation evidence directory changed"` | 96 `[CITED] standpoint/observation.py:96@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Open directory fd identity is unset or differs from pinned identity. | no input at all | not stated | no |
| `ObservationEvidence._read` | `"unsafe observation evidence"` | 104 `[CITED] standpoint/observation.py:104@4b468c5291efde39b51033d6cfc61c14c48cd03c` | File not regular, wrong uid, mode not `0o600`, hardlinked, empty, or over limit. | no input at all | not stated | no |
| `ObservationEvidence._read` | `"observation evidence digest mismatch"` | 108 `[CITED] standpoint/observation.py:108@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Read byte length differs from stat size or SHA-256 differs from `sha256`. | no input at all | not stated | no |
| `ObservationEvidence.publish` | `"observation evidence outside size bound"` | 114 `[CITED] standpoint/observation.py:114@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Data length is zero or exceeds `limit`. | no input at all | not stated | no |
| `ObservationEvidence.read_image` | `None` | 130 `[CITED] standpoint/observation.py:130@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Wrong owner, reference not a dict, or keys differ from path and sha256. | no input at all | not stated | no |
| `ObservationEvidence.read_image` | `None` | 133 `[CITED] standpoint/observation.py:133@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `sha256` is not a 64-character lowercase hex string. | no input at all | not stated | no |
| `ObservationEvidence.read_image` | `None` | 136 `[CITED] standpoint/observation.py:136@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Reference path differs from `self.prefix` plus `<sha256>.png`. | no input at all | not stated | no |
| `ObservationEvidence.read_image` | `None` | 143 `[CITED] standpoint/observation.py:143@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Read image bytes do not start with `PNG_MAGIC`. | no input at all | not stated | no |
| `ObservationEvidence.read_image` | `None` | 144 `[CITED] standpoint/observation.py:144@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `OSError` or `ValueError` raised opening, verifying, or reading image evidence. | no input at all | not stated | no |
| `_read_program_witness` | `"ax_bridge_unavailable"` | 160 `[CITED] standpoint/observation.py:160@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `frame.program_editable` attribute is missing or not callable. | before input | not stated | no |
| `_read_program_witness` | `"foreign Program witness"` | 164 `[CITED] standpoint/observation.py:164@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Witness `frame_id` mismatches meta or any popup box lies outside frame. | before input | not stated | no |
| `_read_program_witness` | `"missing Program raster readiness"` | 167 `[CITED] standpoint/observation.py:167@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `raster_input` is present in witness while `program_ax_state(witness)` is empty. | before input | not stated | no |
| `_read_program_witness` | `ax["reason"]` | 168 `[CITED] standpoint/observation.py:168@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `ax_readiness` is `"pending"` or `"unavailable"`; semantic witness returned as `None`. | before input | not stated | no |
| `_read_program_witness` | `"ax_witness_unavailable"` | 171 `[CITED] standpoint/observation.py:171@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `OSError`, `ValueError`, `KeyError`, or `TypeError` raised reading witness. | before input | not stated | no |
| `_edit_witness` | `reason` | 188 `[CITED] standpoint/observation.py:188@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Passed `edit` witness is `None`; passes through prior `reason`. | before input | not stated | no |
| `_edit_witness` | `"unavailable"` / `edit["reason"]` | 191 `[CITED] standpoint/observation.py:191@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `edit["status"]` equals `"unavailable"`; returns `None` and witness reason. | before input | not stated | no |
| `_edit_witness` | `"invalid editable reason"` | 193 `[CITED] standpoint/observation.py:193@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Unavailable reason is not a 1–64 char lowercase letter/underscore string. | before input | not stated | no |
| `_edit_witness` | `"invalid editable geometry or state"` | 196 `[CITED] standpoint/observation.py:196@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Status, `element_id`, bounds, `enabled`, `visible`, or `focused` type is invalid. | before input | not stated | no |
| `_edit_witness` | `"invalid editable text"` | 201 `[CITED] standpoint/observation.py:201@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Text not str or over 4096 chars, or caret/selection out of range. | before input | not stated | no |
| `_edit_witness` | `"ax_witness_unavailable"` | 209 `[CITED] standpoint/observation.py:209@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `OSError`, `ValueError`, `KeyError`, or `TypeError` raised validating edit witness. | before input | not stated | no |
| `_program_raster_actions` | `set()` | 227 `[CITED] standpoint/observation.py:227@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Readiness not `"ready"`, not scoped unavailable, and not eligible non-editor fallback. | before input | not stated | yes (`"window"`, `"spreadsheet"`, non-editor) |
| `_program_raster_actions` | `set()` | 230 `[CITED] standpoint/observation.py:230@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Witness `raster_input` field is missing or not a dict. | before input | not stated | no |
| `_program_raster_actions` | `set()` (omits `"click_at"`, `POINTER_ACTIONS`) | 232 `[CITED] standpoint/observation.py:232@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `raster_input["pointer"]` is not strictly `True`. | before input | not stated | no |
| `_program_raster_actions` | omits `"key_visible"` | 233 `[CITED] standpoint/observation.py:233@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `raster_input["key"]` is not strictly `True`. | before input | not stated | no |
| `_program_raster_actions` | omits `"type_visible"` | 235 `[CITED] standpoint/observation.py:235@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `raster_input["text"]` is not `True`, or editor lacks focused editable witness. | before input | not stated | no |
| `_program_click_targets` | `[], False, None` | 241 `[CITED] standpoint/observation.py:241@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Passed `witness` is `None`. | before input | not stated | no |
| `_program_click_targets` | `"invalid Program target inventory"` | 248 `[CITED] standpoint/observation.py:248@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `click_targets` is not a list or `click_budget_omitted` is not bool. | before input | not stated | no |
| `_program_click_targets` | `"invalid Program click target"` | 250 `[CITED] standpoint/observation.py:250@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Role not in allowed four, name not str, bad bounds, or non-bool focused. | before input | not stated | no |
| `_program_click_targets` | `[]` (omits `"click"`) | 255 `[CITED] standpoint/observation.py:255@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `input_available` is falsy. | before input | not stated | no |
| `_program_click_targets` | `verdict` / `[]` | 256 `[CITED] standpoint/observation.py:256@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `click_filter(target)` returns falsy or a non-empty refusal string. | before input | not stated | no |
| `_program_click_targets` | `None` | 264 `[CITED] standpoint/observation.py:264@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Omitted flag false, AX not ready, or omitted count not positive int. | no input at all | not stated | no |
| `_program_click_targets` | `[], False, None` | 267 `[CITED] standpoint/observation.py:267@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `ValueError`, `KeyError`, or `TypeError` raised validating click targets. | before input | not stated | no |
| `_program_coverage` | `None` | 276 `[CITED] standpoint/observation.py:276@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `ax_coverage` is missing or not a dict. | no input at all | not stated | no |
| `_program_coverage` | `None` | 279 `[CITED] standpoint/observation.py:279@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Coverage `scope` differs from expected `"spreadsheet"` or `"window"`. | no input at all | not stated | yes (`"spreadsheet"`, `"window"`) |
| `_program_coverage` | `None` | 285 `[CITED] standpoint/observation.py:285@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `"unavailable"` coverage has bad keys, scope, reason, or non-null cut. | no input at all | not stated | yes (`"window"`) |
| `_program_coverage` | `None` | 291 `[CITED] standpoint/observation.py:291@4b468c5291efde39b51033d6cfc61c14c48cd03c` | AX not ready, except spreadsheet unavailable with matching allowed reason. | no input at all | not stated | yes (`"spreadsheet"`) |
| `_program_coverage` | `None` | 304 `[CITED] standpoint/observation.py:304@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Coverage does not match valid `"complete"` or `"partial"` schema. | no input at all | not stated | no |
| `_program_tree_cut` | `"invalid AX tree cut"` | 314 `[CITED] standpoint/observation.py:314@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `count` not positive int, `rows` invalid or too long, or bad `request`. | no input at all | not stated | yes (AT-SPI, docstring line 308) |
| `_program_tree_cut` | `"invalid AX tree cut"` | 318 `[CITED] standpoint/observation.py:318@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Cut reason, role regex, name over 64 chars, or bounds format invalid. | no input at all | not stated | yes (AT-SPI, docstring line 308) |
| `_program_tree_cut` | omits `@bounds` suffix | 323 `[CITED] standpoint/observation.py:323@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Subtree cut bounds are `None` or outside frame dimensions. | no input at all | not stated | no |
| `_program_tree_cut` | `["ax_tree_cut"]` | 327 `[CITED] standpoint/observation.py:327@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `KeyError`, `TypeError`, or `ValueError` raised parsing `ax_tree_cut`. | no input at all | not stated | no |
| `_image` | `"invalid observation PNG"` | 334 `[CITED] standpoint/observation.py:334@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Encoded PNG is not `bytes` or lacks `PNG_MAGIC`. | no input at all | not stated | no |
| `_image` | `"failed"` | 337 `[CITED] standpoint/observation.py:337@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `OSError` or `ValueError` raised encoding or publishing PNG. | no input at all | not stated | no |
| `_ocr_failure` | `"ocr_invalid_lang"` | 343 `[CITED] standpoint/observation.py:343@4b468c5291efde39b51033d6cfc61c14c48cd03c` | OCR error `code` equals `"ocr_invalid_lang"`; re-raises error. | no input at all | not stated | no |
| `_ocr` | `"invalid OCR blocks"` | 357 `[CITED] standpoint/observation.py:357@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `raw_blocks` is not a list/tuple or exceeds 256 items. | no input at all | not stated | no |
| `_ocr` | `"invalid OCR block"` | 359 `[CITED] standpoint/observation.py:359@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Block entry is not a 2-element list/tuple. | no input at all | not stated | no |
| `_ocr` | `"invalid OCR block"` | 361 `[CITED] standpoint/observation.py:361@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Block text empty/non-str/over 64 KiB, or bounds invalid/outside frame. | no input at all | not stated | no |
| `_ocr` | `"invalid OCR output"` | 368 `[CITED] standpoint/observation.py:368@4b468c5291efde39b51033d6cfc61c14c48cd03c` | OCR text is not str or exceeds 64 KiB UTF-8. | no input at all | not stated | no |
| `_ocr` | `"unavailable"` / `"failed"` | 370 `[CITED] standpoint/observation.py:370@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `OSError`, `TypeError`, or `ValueError` raised during OCR or validation. | no input at all | not stated | no |
| `_visual_inventory` | `"foreign visual inventory"` | 388 `[CITED] standpoint/observation.py:388@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Source, coordinate space, `frame_id`, digest, or size mismatches meta. | no input at all | not stated | no |
| `_visual_inventory` | `"invalid visual mark"` | 396 `[CITED] standpoint/observation.py:396@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Mark id empty/non-str/duplicate or box outside frame. | no input at all | not stated | no |
| `_visual_targets` | `[], None, ()` | 416 `[CITED] standpoint/observation.py:416@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `AttributeError`, `OSError`, `ValueError`, `KeyError`, or `TypeError` reading marks. | no input at all | not stated | no |
| `_join_ocr_blocks` | `"ocr_block_ambiguous"` | 450 `[CITED] standpoint/observation.py:450@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Mark matches multiple OCR blocks or block matches multiple marks. | no input at all | not stated | no |
| `_join_ocr_blocks` | leaves `name` empty | 454 `[CITED] standpoint/observation.py:454@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Mark covers under 3/4 of block area or text exceeds 128 chars. | no input at all | Match the native crop label bound (line 41). | no |
| `_label_retained_marks` | `same_inventory = False` | 472 `[CITED] standpoint/observation.py:472@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `ValueError`, `KeyError`, or `TypeError` validating re-fetched inventory. | no input at all | not stated | no |
| `_label_retained_marks` | `None` (if `require_inventory`) | 474 `[CITED] standpoint/observation.py:474@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Re-fetched visual inventory differs from initial `(geometry, limits)`. | no input at all | not stated | no |
| `_label_retained_marks` | `""` | 480 `[CITED] standpoint/observation.py:480@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Mark label `trusted` flag is not strictly `False`. | no input at all | not stated | no |
| `_label_retained_marks` | `"ocr_unavailable"` | 485 `[CITED] standpoint/observation.py:485@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Inventory OCR status is `"unavailable"` or crop reason in `_OCR_UNAVAILABLE`. | no input at all | not stated | no |
| `_label_retained_marks` | `"ocr_label_limit:cap={cap},skipped={skipped}"` | 497 `[CITED] standpoint/observation.py:497@4b468c5291efde39b51033d6cfc61c14c48cd03c` | One or more marks skipped with `label_reason == "ocr_label_limit"`. | no input at all | not stated | no |
| `_label_retained_marks` | `"ocr_unavailable"` / `reason` | 504 `[CITED] standpoint/observation.py:504@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Error raised while labeling retained marks via crop OCR. | no input at all | not stated | no |
| `_label_targets` | `"ocr_unavailable"`, `reason` | 516 `[CITED] standpoint/observation.py:516@4b468c5291efde39b51033d6cfc61c14c48cd03c` | OCR error reason is in `_OCR_UNAVAILABLE`; skips block/crop labeling. | no input at all | not stated | no |
| `_label_targets` | `None` | 529 `[CITED] standpoint/observation.py:529@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `_label_retained_marks` returned `None`. | no input at all | not stated | no |
| `CompactTargetPages.index` | `None` | 556 `[CITED] standpoint/observation.py:556@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Requested cursor is not in `self.cursors`. | no input at all | not stated | no |
| `CompactTargetPages.read` | `None` | 563 `[CITED] standpoint/observation.py:563@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.label` returned `None`. | no input at all | not stated | no |

## 2. Places that check the same thing twice

- Lines 104–106 and line 114: `ObservationEvidence.publish` checks `0 < len(data) <= limit` (line 114), and on `FileExistsError` calls `_read`, which checks `0 < info.st_size <= limit` (line 106).
- Lines 123–124 and lines 140–142 (via line 96): both `publish` and `read_image` check directory identity via `_check_directory(fd)` and again via `_require_same_directory(self.directory, fd)`.
- Line 143 and line 334: both `_image` (line 334) and `ObservationEvidence.read_image` (line 143) check `startswith(PNG_MAGIC)`.
- Line 164 and line 196 / line 389: `frame_id` match against `meta["frame_id"]` is checked in `_read_program_witness` (line 164), in `_edit_witness` via `edit["element_id"] == "edit-" + meta["frame_id"]` (line 196), and in `_visual_inventory` (line 389).
- Line 168 and lines 224–227: `_read_program_witness` checks `ax.get("ax_readiness") in ("pending", "unavailable")` (line 168), and `_program_raster_actions` checks `readiness != "ready"` (line 227) and the `("pending", "ax_app_unregistered")` / `("unavailable", "ax_bridge_unavailable")` pairs (lines 224–225).
- Lines 299–302 and lines 314, 318: `_program_coverage` checks `omitted_subtrees == cut_count` and validates `reasons` against `_AX_CUT_REASONS` (lines 299–302), while `_program_tree_cut` checks `count > 0` and `reason in _AX_CUT_REASONS` (lines 314 and 318).
- Line 415 and line 471: `_visual_inventory` validates the visual inventory during `_visual_targets` (line 415) and again in `_label_retained_marks` (line 471) to compare `(geometry, limits)`.
- Lines 485–490 / 506–507 and line 516: `_OCR_UNAVAILABLE` and `"ocr_unavailable"` handling is checked in `_label_targets` (line 516) and again in `_label_retained_marks` (lines 485–490 and 506–507).

## 3. Count and range

- Rows: 65
- First line read: 1
- Last line read: 578
