---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: gt700200a
key: rules-authority-14719
target: wiki
order: P700200
---

Source audited: `src/authority.rs` lines 14719–15368 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (from `bench/packets/RULES-020.md`). Lines 14744–15108 are `#[cfg(test)] mod tests` (test hooks, helpers, and an ignored timing fixture); they contain no production refusal rules and are omitted from the table.

## 1. Refusal, stop, and unproved/uncertain rules

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `save_as_focus` | `return None` | `[CITED] src/authority.rs:14721@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `b.program_edit` is `None`. | before input | not stated | no |
| `save_as_focus` | `return None` | `[CITED] src/authority.rs:14722@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `b.program` is `None`. | before input | not stated | no |
| `save_as_focus` | `return None` | `[CITED] src/authority.rs:14723@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Window executable filename is missing, non-UTF-8, or not `"gedit"`. | before input | not stated | yes (`gedit`) |
| `save_as_focus` | `return None` | `[CITED] src/authority.rs:14724@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Action kind is not `"key"`. | before input | not stated | no |
| `save_as_focus` | `return None` | `[CITED] src/authority.rs:14725@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Action specifies an `element_id`. | before input | not stated | no |
| `save_as_focus` | `return None` | `[CITED] src/authority.rs:14726@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Proposal does not expect a state change. | before input | not stated | no |
| `save_as_focus` | `.ok()?` | `[CITED] src/authority.rs:14730@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Reading the X11 window title fails. | before input | not stated | no |
| `save_as_focus` | `_ => None` | `[CITED] src/authority.rs:14741@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Keysym, main-window flag, and title match no Save As transition arm. | before input | not stated | no |
| `Binding` | `#[serde(deny_unknown_fields)]` | `[CITED] src/authority.rs:15122@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Deserializing `Binding` encounters an unknown JSON field. | no input at all | not stated | no |
| `Binding::admits` | `false` | `[CITED] src/authority.rs:15134@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding generation is zero. | no input at all | not stated | no |
| `Binding::admits` | `false` | `[CITED] src/authority.rs:15135@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding generation exceeds publication generation. | no input at all | not stated | no |
| `Binding::admits` | `false` | `[CITED] src/authority.rs:15136@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Control epoch is zero. | no input at all | not stated | no |
| `Binding::admits` | `false` | `[CITED] src/authority.rs:15137@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Control epoch differs from publication control epoch. | no input at all | not stated | no |
| `Binding::admits` | `false` | `[CITED] src/authority.rs:15138@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding `run_id` differs from publication `run_id`. | no input at all | not stated | no |
| `Binding::admits` | `false` | `[CITED] src/authority.rs:15139@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding `surface_id` differs from publication `surface_id`. | no input at all | not stated | no |
| `Binding::admits` | `false` | `[CITED] src/authority.rs:15140@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding `window_id` differs from publication `window_id`. | no input at all | not stated | no |
| `Binding::admits` | `false` | `[CITED] src/authority.rs:15141@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding `capsule_generation` differs from publication `capsule_generation`. | no input at all | not stated | no |
| `Binding::admits` | `false` | `[CITED] src/authority.rs:15149@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Any of the four binding IDs fails `valid_id`. | no input at all | not stated | no |
| `FrameIdentity` | `#[serde(deny_unknown_fields)]` | `[CITED] src/authority.rs:15154@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Deserializing `FrameIdentity` encounters an unknown JSON field. | no input at all | not stated | no |
| `Identity` | `#[serde(deny_unknown_fields)]` | `[CITED] src/authority.rs:15166@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Deserializing `Identity` encounters an unknown JSON field. | no input at all | not stated | no |
| `Choice` | `#[serde(deny_unknown_fields)]` | `[CITED] src/authority.rs:15176@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Deserializing `Choice` encounters an unknown JSON field. | no input at all | not stated | no |
| `Observation` | `#[serde(deny_unknown_fields)]` | `[CITED] src/authority.rs:15183@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Deserializing `Observation` encounters an unknown JSON field. | no input at all | not stated | no |
| `valid_id` | `false` | `[CITED] src/authority.rs:15204@4b468c5291efde39b51033d6cfc61c14c48cd03c` | ID string is empty. | no input at all | not stated | no |
| `valid_id` | `false` | `[CITED] src/authority.rs:15205@4b468c5291efde39b51033d6cfc61c14c48cd03c` | ID string length exceeds 256 bytes. | no input at all | not stated | no |
| `valid_id` | `false` | `[CITED] src/authority.rs:15206@4b468c5291efde39b51033d6cfc61c14c48cd03c` | ID string contains any Unicode control character. | no input at all | not stated | no |
| `valid_id` | `false` | `[CITED] src/authority.rs:15207@4b468c5291efde39b51033d6cfc61c14c48cd03c` | ID string is empty after trimming whitespace. | no input at all | not stated | no |
| `prepare_retained` | `"metadata_limit"` | `[CITED] src/authority.rs:15230@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serialized observation metadata exceeds 4 MiB (`MAX_METADATA`). | no input at all | not stated | no |
| `prepare_retained` | `"invalid_observation"` | `[CITED] src/authority.rs:15232@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Deserializing serialized observation metadata fails. | no input at all | not stated | no |
| `prepare_retained` | `"unbound_observation"` | `[CITED] src/authority.rs:15236@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Round-tripped `id` differs from input `identity`. | no input at all | not stated | no |
| `prepare_retained` | `"unbound_observation"` | `[CITED] src/authority.rs:15244@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `attempt_id`, `observation_id`, `lease_id`, or `frame_id` fails `valid_id`. | no input at all | not stated | no |
| `prepare_retained` | `"unbound_observation"` | `[CITED] src/authority.rs:15245@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Frame sequence number `f.seq` is zero. | no input at all | not stated | no |
| `prepare_retained` | `"unbound_observation"` | `[CITED] src/authority.rs:15246@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `f.binding.admits(&id.publication)` returns `false`. | no input at all | not stated | no |
| `prepare_retained` | `"unbound_observation"` | `[CITED] src/authority.rs:15247@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `observation.view_publication` differs from `id.publication`. | no input at all | not stated | no |
| `prepare_retained` | `"unbound_rgb_extent"` | `[CITED] src/authority.rs:15251@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Stride is not `width * 3`, or RGB extent differs from `rgb.len()`. | no input at all | not stated | no |
| `prepare_retained` | `"unbound_rgb_digest"` | `[CITED] src/authority.rs:15254@4b468c5291efde39b51033d6cfc61c14c48cd03c` | SHA-256 digest of `rgb` differs from `f.sha256_rgb24`. | no input at all | not stated | no |
| `prepare_retained` | `"unbound_describe"` | `[CITED] src/authority.rs:15256@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `describe.schema` is not `"ve.cu_describe/v1"`. | no input at all | not stated | no |
| `prepare_retained` | `"unbound_describe"` | `[CITED] src/authority.rs:15257@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `describe.width` does not equal `f.width`. | no input at all | not stated | no |
| `prepare_retained` | `"unbound_describe"` | `[CITED] src/authority.rs:15259@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `describe.height` does not equal `f.height`. | no input at all | not stated | no |
| `prepare_retained` | `"unbound_describe"` | `[CITED] src/authority.rs:15261@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `describe.frame_sha256` does not equal `f.sha256_rgb24`. | no input at all | not stated | no |
| `prepare_retained` | `"unbound_describe"` | `[CITED] src/authority.rs:15264@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Optional `describe.sha256_rgb24` is present and differs from `f.sha256_rgb24`. | no input at all | not stated | no |
| `prepare_retained` | `"invalid_verified_choices"` | `[CITED] src/authority.rs:15272@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Any choice `element_id` fails `valid_id` or duplicates an earlier choice ID. | no input at all | not stated | no |
| `prepare_retained` | `?` (delegated) | `[CITED] src/authority.rs:15276@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `targets::targets` returns an error for observation targets. | no input at all | not stated | no |
| `prepare_retained` | `?` (delegated) | `[CITED] src/authority.rs:15277@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `inventory::build` returns an error while building fitted inventory. | no input at all | not stated | no |
| `prepare_retained` | `?` (delegated) | `[CITED] src/authority.rs:15278@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `check_output_size` returns an error. | no input at all | not stated | no |
| `prepare_retained` | `?` (delegated) | `[CITED] src/authority.rs:15279@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `inventory::public_records` returns an error. | no input at all | not stated | no |
| `check_output_size` | `"prompt_limit"` | `[CITED] src/authority.rs:15301@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Running escaped byte count (plus `FRAMING_BYTES` 2255) exceeds 2 MiB (`MAX_OUTPUT`). | no input at all | keeps the former text lane's 2 MiB encoded request cap (comment lines 15291–15293) | no |
| `check_output_size` | `"prompt_limit"` | `[CITED] src/authority.rs:15339@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Any `json::dump` or `Size::write` error maps to `Fault::refuse("prompt_limit")`. | no input at all | keeps the former text lane's 2 MiB encoded request cap (comment lines 15291–15293) | no |

## 2. Places that check the same thing twice

- Lines 15204 and 15207 (`valid_id`): `!id.is_empty()` and `!id.trim().is_empty()` both reject the empty string `""`.
- Lines 15236 and 15247 (`prepare_retained`): `id == &identity` and `observation.view_publication == id.publication` re-verify fields that lines 15220–15221 populated via `clone()` from `identity` immediately before the JSON round-trip.
- Lines 15261 and 15264 (`prepare_retained`): `describe.string("frame_sha256") == Some(f.sha256_rgb24.as_str())` and `describe.get("sha256_rgb24").is_none_or(|v| v.text() == Some(&f.sha256_rgb24))` both check frame SHA-256 fields inside `describe` against `f.sha256_rgb24`.
- Lines 15301 and 15339 (`check_output_size`): `Size::write` returns `std::io::Error::other("prompt_limit")` when `self.0 > MAX_OUTPUT`, and line 15339 maps any error from `json::dump` (including that error) to `Fault::refuse("prompt_limit")`.

## 3. Count and line range

- Row count: 47
- First line read: 14719
- Last line read: 15368
