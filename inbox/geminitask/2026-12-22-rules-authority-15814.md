---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: gt-20261222-192025z-4b9e
key: rules-authority-15814
target: wiki
order: P700220
---

Static audit of `src/authority.rs` lines 15814 to 16599 (`mod inventory`) at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c`. Lists every place where the code refuses, drops, hides, blocks, truncates, clears, or marks a value uncertain or unproved. No designs or opinions on rule removal are included.

## 1. Complete table of rules

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `public_records` | `t.rect.is_some() && t.eligible() && counts[t.id.as_str()] == 1` | 15882 | omits target lacking rect, ineligible, or sharing an id with another target `[CITED] src/authority.rs:15882@4b468c5291efde39b51033d6cfc61c14c48cd03c` | no input at all | "Project the fitted lane to records with exactly one eligible, bounded target." (comment, line 15870) | no |
| `public_records` | `row.string("id").filter(\|id\| publishable.contains(id))?` | 15889 | drops element row whose id is missing or not in publishable set `[CITED] src/authority.rs:15889@4b468c5291efde39b51033d6cfc61c14c48cd03c` | no input at all | not stated | no |
| `public_records` | `ids.insert(id.to_owned()).then(\|\| row.clone())` | 15890 | drops duplicate element row with an already emitted id `[CITED] src/authority.rs:15890@4b468c5291efde39b51033d6cfc61c14c48cd03c` | no input at all | not stated | no |
| `Row::location` | `" absent"` | 15933 | target rect is missing `[CITED] src/authority.rs:15933@4b468c5291efde39b51033d6cfc61c14c48cd03c` | no input at all | not stated | no |
| `Row::render` | `"absent"` | 15945 | row name is empty `[CITED] src/authority.rs:15945@4b468c5291efde39b51033d6cfc61c14c48cd03c` | no input at all | not stated | no |
| `reject_blend` | `"blended_confidence_prohibited"` | 16034 | JSON object has floating-point `confidence` field outside `raw_ax` or `value` `[CITED] src/authority.rs:16034@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `richer_fields` | `"invalid_row_header"` | 16096 | non-null `row_col_header` is not a JSON object `[CITED] src/authority.rs:16096@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `richer_fields` | `"invalid_change_tag"` | 16122 | non-null `change_tag` contains any floating-point number `[CITED] src/authority.rs:16122@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `richer_fields` | `"invalid_change_tag"` | 16125 | non-null `change_tag` is not a JSON object `[CITED] src/authority.rs:16125@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `semantic_rows` | `reject_blend(source)?` | 16189 | propagates `"blended_confidence_prohibited"` for any element source `[CITED] src/authority.rs:16189@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `semantic_rows` | `hidden += 1; continue;` (`"sidebar_hidden"` at 16513) | 16202 | region is `navigation`, `sidebar`, or `nav`, and name is not new-thread label `[CITED] src/authority.rs:16202@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `semantic_rows` | `blocked += 1; continue;` (`"blocked_control_present"` at 16514) | 16208 | folded name contains a whole word from `BLOCKED` (upgrade, billing, account, settings, logout, etc.) `[CITED] src/authority.rs:16208@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `semantic_rows` | `continue;` | 16215 | target is ineligible or `privacy::project` changes `target.id` `[CITED] src/authority.rs:16215@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `semantic_rows` | `"visual_unknown"` | 16228 | source `role` is missing or empty `[CITED] src/authority.rs:16228@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `semantic_rows` | `"invalid_ordinal"` | 16237 | present `ordinal` field is not a `u64` `[CITED] src/authority.rs:16237@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `semantic_rows` | `.filter(\|k\| ACTIONS.contains(k))` | 16258 | drops `action_kind` strings outside `ACTIONS` list `[CITED] src/authority.rs:16258@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `semantic_rows` | `"invalid_value_len"` | 16271 | non-null `value_len` is not a `u64` fitting in `usize` `[CITED] src/authority.rs:16271@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `render_rows` | `unresolved \|= prefix_collision(rows, group);` (`"collision_unresolved"` at 16519) | 16414 | group still has duplicate 8-byte or 48-byte line head prefix after ordinal `[CITED] src/authority.rs:16414@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `lane` | `.filter(\|(k, _)\| k != "choice_label")` | 16449 | strips any incoming `choice_label` key from `states` `[CITED] src/authority.rs:16449@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `lane` | `"unverified"` | 16457 | `combobox` with `purpose == "form-choice"` has no matching choice label `[CITED] src/authority.rs:16457@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `build` | `.take(MAX_SEB_TARGETS)` (`MAX_SEB_TARGETS = 19`) | 16483 | more than 19 rows remain for `seb_options` `[CITED] src/authority.rs:16483@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `build` | `selected.clear();` | 16485 | `unresolved` collision flag is true; clears all `seb_options` targets `[CITED] src/authority.rs:16485@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `build` | `"No safely grounded visible option; hand off for reasoning."` (`ABSTAIN`) | 16495 | always appended as last option in `seb_options` `[CITED] src/authority.rs:16495@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `build` | `.take(MAX_RECENCY)` (`MAX_RECENCY = 15`) | 16533 | more than 15 priority-0 rows remain for `recency` `[CITED] src/authority.rs:16533@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `render_and_fit` | `rows.truncate(MAX_ROWS);` (`MAX_ROWS = 30`) | 16577 | more than 30 rows remain after sorting `[CITED] src/authority.rs:16577@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `render_and_fit` | `row.line.truncate(index);` (`"downgraded_count"` at 16518) | 16585 | `cost > MAX_BYTES` (`1200`) and row has optional tail `[CITED] src/authority.rs:16585@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |
| `render_and_fit` | `rows.pop()` (`"truncated"` at 16517) | 16589 | `cost > MAX_BYTES` (`1200`) after tail truncation `[CITED] src/authority.rs:16589@4b468c5291efde39b51033d6cfc61c14c48cd03c` | before input | not stated | no |

## 2. Places that check the same thing twice

- `15882` and `16215`: both check `target.eligible()` (once in `public_records` and once in `semantic_rows`).
- `15882` and `15890`: `public_records` requires unique target id via `counts[t.id.as_str()] == 1` at `15882` and also deduplicates emitted row ids via `ids.insert(id.to_owned())` at `15890`.
- `16032` and `16122`: both reject floating-point numbers (`is_f64()`): `reject_blend` for `confidence` outside `raw_ax`/`value`, and `no_float` inside `change_tag`.
- `16403` and `16414`: `render_rows` calls `prefix_collision(rows, group)` before and after prepending `[k-of-n] `.
- `16478` and `16550`: `build` calls `semantic_rows` twice (first on `observation.targets`, then on projected `lane_sources`), re-running `reject_blend`, `BLOCKED`, sidebar hiding, `target.eligible()`, `privacy::project(target.id)`, and `value_len` checks on retained targets.
- `16480` and `16557`: `build` calls `render_and_fit` twice (first for the legacy table, then for the stripped lane); the comment at `16537` names `Wender` for the second pass.

## 3. Count and lines read

- Row count: 27
- First line read: 15814
- Last line read: 16599
