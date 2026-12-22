---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: geminitask-20261222-1953z-p700390
key: rules-run-grounding-1748
target: wiki
order: P700390
---

# P700390 · Rules that refuse, `src/run_grounding.rs` lines 1748 to 2614

## TL;DR

- Static audit of `src/run_grounding.rs` lines 1748 to 2614 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` from `bench/packets/RULES-039.md`.
- 55 places refuse, stop accepting input, or mark something uncertain/unproved.
- Duplicate-check pairs are listed below by line number.
- No designs, opinions, or code changes are included.

## 1. Refusal, stop, and uncertainty rules

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `field_id` | `"stale_browser_target"` | [CITED] src/run_grounding.rs:1765@4b468c5291efde39b51033d6cfc61c14c48cd03c | Browser field row has no string `"id"` field. | no input at all | not stated | no |
| `Row::bounds` | `"stale_target"` | [CITED] src/run_grounding.rs:1782@4b468c5291efde39b51033d6cfc61c14c48cd03c | `Native::Control` row does not hold a `Key::Control` key. | no input at all | not stated | no |
| `Row::bounds` | `"outside_frame"` | [CITED] src/run_grounding.rs:1789@4b468c5291efde39b51033d6cfc61c14c48cd03c | Row bounds JSON cannot deserialize as `[x, y, w, h]`. | no input at all | not stated | no |
| `by_key` | `"stale_browser_target"` / `"ax_target_changed"` | [CITED] src/run_grounding.rs:1823@4b468c5291efde39b51033d6cfc61c14c48cd03c | Zero or multiple rows match the given `Key`. | no input at all | not stated | no |
| `edited_browser_row` | `"stale_browser_target"` (`STALE`) | [CITED] src/run_grounding.rs:1841@4b468c5291efde39b51033d6cfc61c14c48cd03c | With integer `backend`, zero or multiple after-rows share that backend id. | after input | not stated | no |
| `edited_browser_row` | `"stale_browser_target"` (`STALE`) | [CITED] src/run_grounding.rs:1850@4b468c5291efde39b51033d6cfc61c14c48cd03c | Without integer `backend`, backend is non-null, typing is true, or row lacks `"select"`. | after input | Comment: "The select focus transition proves the original receiver by key." Test: `mu28_select_focus_joins_without_a_backend`. | no |
| `edited_browser_row` | `"stale_browser_target"` (`STALE`) | [CITED] src/run_grounding.rs:1856@4b468c5291efde39b51033d6cfc61c14c48cd03c | Selected after-row is not a `Native::Field` browser field. | after input | not stated | no |
| `edited_browser_row` | `"stale_browser_target"` (`STALE`) | [CITED] src/run_grounding.rs:1865@4b468c5291efde39b51033d6cfc61c14c48cd03c | Same backend id, but row differs from expected focused row or non-first-focus value differs. | after input | Comment: "A single-line field first acquires its Enter policy on focus." Test: `mu28_select_focus_joins_without_a_backend`. | no |
| `edited_browser_row` | `"stale_browser_target"` (`STALE`) | [CITED] src/run_grounding.rs:1870@4b468c5291efde39b51033d6cfc61c14c48cd03c | Different backend id, and identity, editability, focus, or bounds do not match original field. | after input | not stated | no |
| `Targets::issued` | `"stale_frame"` | [CITED] src/run_grounding.rs:1930@4b468c5291efde39b51033d6cfc61c14c48cd03c | Owned browser has no publication matching the requested frame id. | no input at all | not stated | no |
| `Targets::lookup` | `"invalid_anchor"` | [CITED] src/run_grounding.rs:1964@4b468c5291efde39b51033d6cfc61c14c48cd03c | Zero or multiple issued rows have the requested string id. | before input | not stated | no |
| `Targets::lookup` | `"invalid_anchor"` | [CITED] src/run_grounding.rs:1980@4b468c5291efde39b51033d6cfc61c14c48cd03c | Relation anchor step index is missing from `self.steps`. | before input | not stated | no |
| `Targets::lookup` | `"unsupported_target"` | [CITED] src/run_grounding.rs:1984@4b468c5291efde39b51033d6cfc61c14c48cd03c | Locator is neither `Locator::Id` nor `Locator::Relation`. | before input | not stated | no |
| `field_focus` | `"ambiguous_target"` | [CITED] src/run_grounding.rs:2024@4b468c5291efde39b51033d6cfc61c14c48cd03c | More than one `Native::Field` row reports `focused == true`. | no input at all | not stated | no |
| `Grounding::browser_rows` | `"stale_browser_target"` | [CITED] src/run_grounding.rs:2045@4b468c5291efde39b51033d6cfc61c14c48cd03c | `binding.owned_browser` is `None`. | no input at all | not stated | no |
| `Grounding::browser_rows` | `"stale_frame"` | [CITED] src/run_grounding.rs:2050@4b468c5291efde39b51033d6cfc61c14c48cd03c | Browser has no publication matching frame id `id`. | no input at all | not stated | no |
| `Grounding::browser_rows` | `"stale_browser_target"` | [CITED] src/run_grounding.rs:2054@4b468c5291efde39b51033d6cfc61c14c48cd03c | Browser publication has no `fields` snapshot. | no input at all | not stated | no |
| `Grounding::browser_rows` | `"stale_frame"` | [CITED] src/run_grounding.rs:2080@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.original` is `None` when recomputing original browser field names. | after input | Comment: "Recompute the original names after changes... Join the new publication to this whole projection." | no |
| `Grounding::browser_rows` | `"stale_browser_target"` | [CITED] src/run_grounding.rs:2090@4b468c5291efde39b51033d6cfc61c14c48cd03c | Recomputed stable field count differs from live publication field count. | after input | Comment: "Join the new publication to this whole projection." | no |
| `Grounding::browser_rows` | `"stale_browser_target"` | [CITED] src/run_grounding.rs:2095@4b468c5291efde39b51033d6cfc61c14c48cd03c | Live field differs from recomputed stable field outside id fields (`rekey`). | after input | Comment in `rekey`: "Includes private backend, activation policy, hit point and all row data." | no |
| `Grounding::current_rows` | `"stale_frame"` | [CITED] src/run_grounding.rs:2112@4b468c5291efde39b51033d6cfc61c14c48cd03c | Program publication is missing or mismatches drawable and frame id. | no input at all | not stated | no |
| `Grounding::current_rows` | `"ax_tree_incomplete"` | [CITED] src/run_grounding.rs:2115@4b468c5291efde39b51033d6cfc61c14c48cd03c | `sample.receiver.tree_complete()` is false. | no input at all | not stated | no |
| `Grounding::read_ax` | `"ax_target_missing"` | [CITED] src/run_grounding.rs:2131@4b468c5291efde39b51033d6cfc61c14c48cd03c | `program_edit` or `raster_access` is missing when initializing the AX reader. | before input | not stated | no |
| `Grounding::read_ax` | `"ax_app_changed"` | [CITED] src/run_grounding.rs:2152@4b468c5291efde39b51033d6cfc61c14c48cd03c | Current AX walk does not match previous transition's window (`same_window`). | no input at all | not stated | no |
| `semantic_locator` | `"unsupported_target"` | [CITED] src/run_grounding.rs:2171@4b468c5291efde39b51033d6cfc61c14c48cd03c | Step has no target locator (and read step lacks `Node`/`Text` predicate target). | before input | not stated | no |
| `Grounding::choose` | `"stale_browser_target"` / `"ax_target_changed"` | [CITED] src/run_grounding.rs:2209@4b468c5291efde39b51033d6cfc61c14c48cd03c | Live row `native` value differs from previous expected row. | before input | not stated | no |
| `Grounding::choose` | `"ax_target_missing"` | [CITED] src/run_grounding.rs:2231@4b468c5291efde39b51033d6cfc61c14c48cd03c | `program_edit` or `raster_access` is missing when reading relation edges. | before input | not stated | no |
| `Grounding::choose` | `"ax_target_changed"` | [CITED] src/run_grounding.rs:2240@4b468c5291efde39b51033d6cfc61c14c48cd03c | Second AX walk for resolved relation child differs from first walk. | before input | not stated | no |
| `Grounding::choose` | `"relation_unproved"` | [CITED] src/run_grounding.rs:2259@4b468c5291efde39b51033d6cfc61c14c48cd03c | `FocusSuccessor` on browser field has no prior recorded focus transition. | before input | not stated | no |
| `Grounding::choose` | `"relation_unproved"` | [CITED] src/run_grounding.rs:2260@4b468c5291efde39b51033d6cfc61c14c48cd03c | Prior focus source mismatches anchor key, or current focus mismatches recorded target. | before input | not stated | no |
| `Grounding::choose` | `"stale_browser_target"` | [CITED] src/run_grounding.rs:2265@4b468c5291efde39b51033d6cfc61c14c48cd03c | `FocusSuccessor` target row's `native` value differs from expected row. | before input | not stated | no |
| `Grounding::choose` | `"relation_unproved"` | [CITED] src/run_grounding.rs:2273@4b468c5291efde39b51033d6cfc61c14c48cd03c | Browser field relation is any variant other than `FocusSuccessor`. | before input | Comment: "A projected container is not a direct parent, label or controller. The field transport proves no such edge." | no |
| `Grounding::choose` | `"relation_unproved"` | [CITED] src/run_grounding.rs:2278@4b468c5291efde39b51033d6cfc61c14c48cd03c | `Key::Editor` lookup specifies any relation. | before input | not stated | no |
| `Grounding::choose` | `"ax_target_missing"` | [CITED] src/run_grounding.rs:2294@4b468c5291efde39b51033d6cfc61c14c48cd03c | `binding.program_edit` is `None` when re-probing a `Control` or `Editor` row. | before input | not stated | no |
| `Grounding::choose` | `"stale_frame"` | [CITED] src/run_grounding.rs:2305@4b468c5291efde39b51033d6cfc61c14c48cd03c | `program_edit.publication` is `None` when re-probing a `Control` or `Editor` row. | before input | not stated | no |
| `Grounding::choose` | `"ax_receiver_changed"` | [CITED] src/run_grounding.rs:2308@4b468c5291efde39b51033d6cfc61c14c48cd03c | Re-probed receiver differs from published AX sample receiver. | before input | not stated | no |
| `Grounding::choose` | `"ax_target_changed"` | [CITED] src/run_grounding.rs:2312@4b468c5291efde39b51033d6cfc61c14c48cd03c | Re-probed snapshot targets or editable differ from published AX sample. | before input | not stated | no |
| `Grounding::check_cell` | `"stale_browser_target"` | [CITED] src/run_grounding.rs:2355@4b468c5291efde39b51033d6cfc61c14c48cd03c | Owned browser has non-empty `x11::browser_surface` overlay list under grab. | before input | not stated | yes, X11 (`x11::browser_surface`) |
| `Grounding::check_cell` | `"stale_region"` | [CITED] src/run_grounding.rs:2370@4b468c5291efde39b51033d6cfc61c14c48cd03c | Captured cell pixels under grab differ from baseline pixels. | before input | not stated | no |
| `Grounding::resolve_semantic` | `"run_stopped"` | [CITED] src/run_grounding.rs:2380@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.ready` is false. | before input | not stated | no |
| `Grounding::resolve_semantic` | `"outside_frame"` | [CITED] src/run_grounding.rs:2388@4b468c5291efde39b51033d6cfc61c14c48cd03c | Selected target bounds are not contained within live frame extent. | before input | not stated | no |
| `Grounding::resolve_semantic` | `"stale_browser_target"` | [CITED] src/run_grounding.rs:2394@4b468c5291efde39b51033d6cfc61c14c48cd03c | Expected row for selected browser action key is not a `Native::Field`. | before input | not stated | no |
| `Grounding::resolve_semantic` | `"unsupported_action"` | [CITED] src/run_grounding.rs:2399@4b468c5291efde39b51033d6cfc61c14c48cd03c | Non-read browser step action is not `Click`, `Type`, or `Key`. | before input | not stated | no |
| `Grounding::resolve_semantic` | `"stale_frame"` | [CITED] src/run_grounding.rs:2405@4b468c5291efde39b51033d6cfc61c14c48cd03c | `targets.offer_popups` is `None` for non-read browser step. | before input | not stated | no |
| `Grounding::resolve_semantic` | `"unsupported_capability"` | [CITED] src/run_grounding.rs:2408@4b468c5291efde39b51033d6cfc61c14c48cd03c | Select lacks `wait_until`, or action is absent from allowed `browser_actions`. | before input | not stated | no |
| `Grounding::resolve_semantic` | `"unsupported_expectation"` | [CITED] src/run_grounding.rs:2422@4b468c5291efde39b51033d6cfc61c14c48cd03c | Editable non-select browser edit specifies `Expect::Document`. | before input | not stated | no |
| `Grounding::resolve_semantic` | `"stale_frame"` | [CITED] src/run_grounding.rs:2431@4b468c5291efde39b51033d6cfc61c14c48cd03c | For browser click, publication is missing or mismatches live frame id. | before input | not stated | no |
| `Grounding::resolve_semantic` | `"stale_browser_target"` | [CITED] src/run_grounding.rs:2433@4b468c5291efde39b51033d6cfc61c14c48cd03c | For browser click, any publication popup covers the live field center. | before input | not stated | no |
| `Grounding::join_edit` | `"visible_effect_unproved"` | [CITED] src/run_grounding.rs:2485@4b468c5291efde39b51033d6cfc61c14c48cd03c | Proof `"kind"` mismatches expected kind or `"visible_sha256"` mismatches crop digest. | after input | Comment: "Rejoin the CDP-proved receiver and its paint in the new publication." | yes, CDP |
| `Grounding::finish_semantic` | `"unjoined_effect"` | [CITED] src/run_grounding.rs:2504@4b468c5291efde39b51033d6cfc61c14c48cd03c | Binding uncertain, grant remains, frame lacks credit, control advance not 1, or sequence changed. | after input | Comment: "Accept a successor only after exactly one spent grant and one known control advance." | no |
| `Grounding::finish_semantic` | `"stale_target"` | [CITED] src/run_grounding.rs:2526@4b468c5291efde39b51033d6cfc61c14c48cd03c | On read-only step, post-step rows differ from selected rows. | after input | not stated | no |
| `Grounding::finish_semantic` | `"ax_app_changed"` | [CITED] src/run_grounding.rs:2542@4b468c5291efde39b51033d6cfc61c14c48cd03c | Post-step AX walk window differs from pre-step AX walk window. | after input | not stated | no |
| `Grounding::finish_semantic` | `"ax_target_changed"` | [CITED] src/run_grounding.rs:2543@4b468c5291efde39b51033d6cfc61c14c48cd03c | On read-only step, post-step AX walk differs from pre-step walk. | after input | not stated | no |
| `Reprobe::probe` | `"stale_target"` | [CITED] src/run_grounding.rs:2587@4b468c5291efde39b51033d6cfc61c14c48cd03c | Re-chosen row, row list, or AX walk differs from issued selection. | before input | Comment: "No event can certify a target. Each reactor probe rejoins the provider and samples the actual receiver's pixels under a fresh server grab." | no |
| `Grounding::semantic` | `self.ready = false; self.retire();` | [CITED] src/run_grounding.rs:2606@4b468c5291efde39b51033d6cfc61c14c48cd03c | `resolve_semantic` returns an error (or child deadline expires). | before input | not stated | no |

## 2. Places that check the same thing twice (pairs of lines)

- Lines 1930 and 2050: both check `browser.publication` is present and matches frame id `id`, refusing `"stale_frame"`.
- Lines 2050 and 2431: both check `browser.publication` is present and matches the current frame id, refusing `"stale_frame"`.
- Lines 2131 and 2231: both check `program_edit` and `raster_access` are present, refusing `"ax_target_missing"`.
- Lines 2152 and 2542: both check `same_window` between prior and current AX walks, refusing `"ax_app_changed"`.
- Lines 2209 and 2265: both compare `expected` row's `native` against live row's `native` for browser fields, refusing `"stale_browser_target"`.
- Lines 2408 and 2433: line 2408 checks `offer_popups` cover against `field.center()` (refusing `"unsupported_capability"`), and line 2433 checks `at.popups` cover against `live.center()` on `"click"` (refusing `"stale_browser_target"`).
- Lines 2382 and 2196: `resolve_semantic` calls `self.targets.lookup(semantic_locator(step)?)?` at line 2382, then `choose` runs the same call again at line 2196 (covering lines 1964, 1980, 1984, 2171).
- Lines 2460 and 2591: both call `self.check_cell(&guard, window)` (checks at lines 2355 and 2370), once in `resolve_semantic` and again in `Reprobe::probe`.

## 3. Count and range

- **Row count:** 55
- **First line read:** 1748
- **Last line read:** 2614
