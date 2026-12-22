---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: run-20261222-200930-gt
key: rules-coordinator-1
target: wiki
order: P700470
---

Source audited: `[CITED] standpoint/coordinator.py:1-655@4b468c5291efde39b51033d6cfc61c14c48cd03c` (read via `bench/packets/RULES-047.md`). Static analysis only.

## 1. Refusal, input-stop, and uncertainty rules

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `_TIMEOUT` (module schema) | `"minimum": 0, "maximum": 30000` | 88 | Timeout integer is outside 0 to 30000 ms. | before input | not stated | no |
| `_OCR_LANGUAGES` (module schema) | `"minItems": 1, "maxItems": 4, "uniqueItems": True`, pattern `^(?!(?:osd\|equ)(?![\s\S]))[a-z]{3}(?:_[a-z]{2,5}){0,2}(?![\s\S])` | 89-93 | OCR language list is empty, over 4 items, duplicated, or uses `osd`/`equ`/invalid ID. | before input | not stated | yes: Tesseract |
| `_TEXT_FIELDS["page"]` (module schema) | `"minimum": 1, "maximum": 4096` | 108-110 | Text page number is outside 1 to 4096. | before input | not stated | no |
| `_FacadeRegistry.__init__` | `"not": {"required": ["cursor"], "anyOf": [{"required": [field]} for field in _VIEW_FIELDS]}` | 274-276 | `OBSERVE` legacy request supplies `cursor` together with any view field. | before input | not stated | no |
| `_FacadeRegistry.__init__` | `"minimum": 0, "maximum": (1 << 32) - 1` | 285-286 | `select_window` index is outside 0 to 2^32 - 1. | before input | not stated | no |
| `_FacadeRegistry._validate_gesture` | `"out_of_bounds"` / `"drag distance of 1 to 1024 pixels"` | 351-352 | `drag` max axis distance between `from` and `to` is not 1 to 1024 pixels. | before input | not stated | no |
| `_FacadeRegistry._validate_gesture` | `"out_of_bounds"` / `"sum of absolute deltas from 1 to 16"` | 353-354 | `scroll` sum of absolute `dx` and `dy` is not 1 to 16. | before input | not stated | no |
| `_FacadeRegistry.from_raw` | `InvalidRequest(-32601)` | 357-358 | Raw request verb equals `RUN`. | before input | not stated | no |
| `_FacadeRegistry.from_raw` | `InvalidRequest(-32601)` | 363-365 | Args include `original_request_id` while verb or envelope `op` is not `WAIT_VERIFY`. | before input | not stated | no |
| `_FacadeRegistry.from_mcp` | `"tab_in_text"` / `"Use type_visible with an observed exact-text-multiline receiver for literal tabs"` | 400-403 | Compact `type` action text contains a literal tab character (`\t`). | before input | not stated | no |
| `_FacadeRegistry.from_mcp` | `"required"` / `"region where the change is expected"` | 408-409 | `PROPOSE` action is in `RASTER_ACTIONS` and `expectation.region` is `None`. | before input | not stated | no |
| `_FacadeRegistry._normalize` | `"mixed_forms"` / `"projection from the issuing view"` | 420-421, 426-429 | `OBSERVE` args include `cursor` and any field in `_VIEW_FIELDS`. | before input | not stated | no |
| `_FacadeRegistry._normalize` | `"mixed_forms"` / `'include ["text"] alone'` | 422-423, 426-429 | `OBSERVE` args have `include` equal to `["text"]` and also specify `ocr_languages`. | before input | not stated | yes: Browser (from comment on line 103) |
| `_FacadeRegistry._normalize` | `"mixed_forms"` / `'include ["text"]'` | 424-425, 426-429 | `OBSERVE` args include `container` or `page` without `"text"` in `include`. | before input | not stated | no |
| `_shadow_sample` | `proposal.sample = None` | 511-512 | Private observer click region falls outside the successor frame dimensions. | after input | not stated | no |
| `_shadow_sample` | `proposal.sample = None` | 515-516 | Any exception is raised while copying the private observer crop. | after input | keeps `_shadow_sample` non-raising (`"This never raises."`) | no |
| `_latched_transition` | `False` | 521-522 | `before`/`after` are not ints or only non-`CHECKED` bits changed on a `menuitem`. | after input | `"Pointer motion alone can set SELECTED on a menu item."` (line 131) | yes: AT-SPI / `menuitem` (Program control) |
| `_join_click_facts` | `"native_facts_absent"` | 530-531 | Native click `facts` value is `None`. | after input | `"this action has no usable baseline."` (line 528) | no |
| `_join_click_facts` | `"native_facts_invalid"` | 532-533 | `facts` is not a dict or its keys do not equal `_SHADOW_FACTS`. | after input | `"this action has no usable baseline."` (line 528) | no |
| `_join_click_facts` | `"native_facts_invalid"` | 536-541 | Region out of bounds or over `_SHADOW_PIXELS`, bad SHA-256, bad/misordered timestamps, or `hover` null mismatch. | after input | `"this action has no usable baseline."` (line 528) | no |
| `_join_click_facts` | `"native_facts_invalid"` | 544-545 | `hover` is not a list, is empty, or exceeds `_SHADOW_RUNS` (1024). | after input | `"this action has no usable baseline."` (line 528) | no |
| `_join_click_facts` | `"native_facts_invalid"` | 548-551 | A `hover` run is not 3 ints, out of crop bounds, or unsorted/overlapping. | after input | `"Each run is [row, left, right) inside the crop, in row order and disjoint."` (line 547) | no |
| `_join_click_facts` | `"foreign_extent"` | 554-555 | `facts["region"]` tuple does not equal the expected `box` tuple. | after input | `"this action has no usable baseline."` (line 528) | no |
| `_join_click_facts` | `"cold_baseline_changed"` | 557-559 | SHA-256 digest of the observation crop differs from `facts["cold_sha256"]`. | after input | `"The surface changed between the observation and this click's first sample."` (line 558) | no |
| `_local_delta` | `False` | 572-573 | Successor crop byte length differs from `cold` or crops are identical. | after input | not stated | no |
| `_local_delta` | `False` | 595-597 | Fewer than 6 non-hover changed pixels or changed span is smaller than 3 by 3. | after input | excludes hover highlights/fades and carets (lines 568-569) | no |
| `Observation.claim` | `False` | 632-633 | Frame is `None`, observation expiry has elapsed, or `timer` is `None`. | before input | not stated | no |
| `Observation.release` | skips `finish()` | 641-644 | `self.timer` is `None` when the release timer runs. | no input at all | `"A timer that began before cancellation must leave a claimed frame alone."` (line 640) | no |

## 2. Pairs of lines that check the same thing twice

- Lines `274-276` and `420-421, 426-429`: both reject `OBSERVE` requests that pass `cursor` together with any field in `_VIEW_FIELDS` (`legacy_schema["not"]` and `_normalize`).
- Lines `572` and `578`: `_local_delta` checks `after == cold` on the full crop buffer and then checks `before == row` on each row.
- Lines `632` and `641`: `Observation.claim` checks `self.timer is None` and `Observation.release` checks `self.timer is not None` under the same lock.

## 3. Count and range

- Row count: `28`
- First line read: `1`
- Last line read: `655`
