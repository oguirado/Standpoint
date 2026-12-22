---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: gt-20261222-p700210
key: rules-authority-15369
target: wiki
order: P700210
---

**TL;DR:** Static audit of `src/authority.rs` lines 15369–15813 (`mod targets` and `mod decision`) at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` from `bench/packets/RULES-021.md`. Found 27 places that refuse input, disqualify a click target, or force a conservative target state flag. All 27 occur before input. No code comments in this range state what the user would lose, and no rule names a specific program, toolkit, or window type.

## 1. Complete table of refusal, disqualification, and state-forcing rules

Source: `[CITED] src/authority.rs:15369-15813@4b468c5291efde39b51033d6cfc61c14c48cd03c`

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `targets::Rect::parse` | `"invalid_bounds"` | 15401, 15404 | Any of `x`, `y`, `w`, `h` is missing or not a signed 64-bit integer. | before input | not stated | no |
| `targets::Rect::checked` | `"invalid_bounds"` | 15426–15436 | Bounds fall outside `(0..width, 0..height)`, have non-positive size, or extend past the frame edge. | before input | not stated | no |
| `targets::Target::eligible` | `false` (used as `"ineligible_element"` at 15805) | 15474–15479 | Target is not actionable, not visibly true, marked disabled, or marked hidden. | before input | not stated | no |
| `targets::state` | `"invalid_target_states"` | 15508–15511 (called at 15514, 15515, 15516) | `states`, `state_flags`, or `props` is present, non-null, and not a JSON object. | before input | not stated | no |
| `targets::state` | `"invalid_state_word"` | 15524–15527 | `state_word` is not an unsigned integer or exceeds the 12-bit or 13-bit flag width. | before input | not stated | no |
| `targets::state` | `projected[DISABLED] = Some(true)` | 15558–15562 | Any state source or bit reports `enabled` false or `disabled` true. | before input | not stated | no |
| `targets::state` | `projected[HIDDEN] = Some(true)` | 15563–15565 | Any state source or bit reports `hidden` true. | before input | not stated | no |
| `targets::state` | `projected[VISIBLE] = Some(false)` | 15566–15568 | Any state source or bit reports `visible` false. | before input | not stated | no |
| `targets::targets` | `"invalid_target"` | 15589 | `id` is missing, not a string, or fails `valid_id`. | before input | not stated | no |
| `targets::targets` | `"inconsistent_target_bounds"` | 15594–15597 | Two non-null rectangles among `bbox_px`, `bbox`, and `box` do not match. | before input | not stated | no |
| `targets::targets` | `"inconsistent_target_bounds"` | 15606–15609 | Top-level `x`/`y`/`w`/`h` rectangle differs from an earlier `bbox_px`, `bbox`, or `box` rectangle. | before input | not stated | no |
| `targets::targets` | `"invalid_target"` | 15615 | `actionable` is present and is neither `true` nor `false`. | before input | not stated | no |
| `decision::check` | `"invalid_c3_schema"` | 15706 | Value fails a JSON schema keyword check or encounters an unknown keyword. | before input | not stated | no |
| `decision::decode` | `"reply_limit"` | 15721 | Reply byte slice length exceeds `MAX_REPLY`. | before input | not stated | no |
| `decision::decode` | `"unbound_observation"` | 15723–15726 | Reply `observation` string is missing or does not match `prepared.identity.observation_id`. | before input | not stated | no |
| `decision::decode` | `"invalid_c3_kind"` | 15733 | `action.kind` is not `click`, `key`, `type`, `wait`, or `done`. | before input | not stated | no |
| `decision::decode` | `"action_outside_capabilities"` | 15753 | `action.kind` is `wait`. | before input | not stated | no |
| `decision::decode` | `"missing_c3_payload"` | 15754–15757 | For `key`, `type`, or `wait`, the first allowed payload field is missing or null. | before input | not stated | no |
| `decision::decode` | `"unrelated_c3_payload"` | 15766–15771 | After dropping nulls, `action` has a field other than `kind` and its allowed keys. | before input | not stated | no |
| `decision::decode` | `"missing_changed_region"` | 15780 | `expectation.kind` is `changed_region` while `region` is missing or null. | before input | not stated | no |
| `decision::resolve_click` | `"invalid_click_grounding"` | 15793–15796 | `x`/`y` presence mismatches, or non-null count among `x`, `element_id`, and `mark_id` is not 1. | before input | not stated | no |
| `decision::resolve_click` | `"live_click_requires_element"` | 15799 | `element_id` is missing, null, or not a string. | before input | not stated | no |
| `decision::resolve_click` | `"unknown_element"` | 15803 | No target in `prepared.targets` has matching `id`. | before input | not stated | no |
| `decision::resolve_click` | `"ambiguous_element"` | 15804 | More than one target in `prepared.targets` has matching `id`. | before input | not stated | no |
| `decision::resolve_click` | `"ineligible_element"` | 15805 | Matched target fails `Target::eligible()`. | before input | not stated | no |
| `decision::resolve_click` | `"unbound_element"` | 15808 | Matched target has no rectangle (`rect` is `None`). | before input | not stated | no |
| `decision::resolve_click` | `"unpublished_element"` | 15809 | `element_id` is not present in `prepared.published_ids`. | before input | not stated | no |

## 2. Places that check the same thing twice (pairs of lines)

- **`15594–15597` and `15606–15609`** (`[CITED] src/authority.rs:15594-15609@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both enforce `require(rect.is_none_or(|previous| previous == found), "inconsistent_target_bounds")?` — the first across `bbox_px`/`bbox`/`box` via `Rect::from_box`, the second for top-level `x`/`y`/`w`/`h` via `Rect::parse` against the earlier rectangle.
- **`15540–15557` and `15558–15568`** (`[CITED] src/authority.rs:15540-15568@4b468c5291efde39b51033d6cfc61c14c48cd03c`): `state` first projects `disabled`, `hidden`, and `visible` across `source`, `state_flags`, `states`, `bit`, and `props`, then scans the same five sources again via `reports(...)` to force `DISABLED = Some(true)`, `HIDDEN = Some(true)`, and `VISIBLE = Some(false)`.
- **`15731` and `15753`** (`[CITED] src/authority.rs:15731,15753@4b468c5291efde39b51033d6cfc61c14c48cd03c`): `decode` accepts `"wait"` at line 15731 with allowed field `["ms"]`, then unconditionally refuses `"wait"` at line 15753 with `"action_outside_capabilities"` before line 15754 can check `"missing_c3_payload"`.
- **`15727–15734` and `15735`** (`[CITED] src/authority.rs:15727-15735@4b468c5291efde39b51033d6cfc61c14c48cd03c`): `decode` validates `action.kind` against `["click", "key", "type", "wait", "done"]` (`"invalid_c3_kind"`) before calling `check(&reply, schema())` against `../contracts/cu_action.schema.json`. (The external schema file was not opened in this packet.)

## 3. Count and range read

- **Row count:** 27 rows
- **First line read:** 15369
- **Last line read:** 15813
