---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: gt-p700350-20261222-1946
key: rules-action-1
target: wiki
order: P700350
---

**TL;DR**
Static audit of `src/action.rs` lines 1–893 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (from `bench/packets/RULES-035.md`).
Found **59** places where the code refuses, stops accepting input, fences, or returns an unknown/unproved state (including 8 `#[serde(deny_unknown_fields)]` struct attributes, 48 explicit `require`/`Fault::refuse`/`Fault::runtime` exits, and 2 status/unknown/unproved markers).
Found **9** pairs of lines that check the same condition twice.
Static reading only; no Rust compilation or execution was performed.

## 1. Places that refuse, stop accepting input, or mark unknown/unproved

All line references are `[CITED] src/action.rs:<line>@4b468c5291efde39b51033d6cfc61c14c48cd03c`.

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `Decision` (struct) | `#[serde(deny_unknown_fields)]` | 39 | Rejects unknown JSON fields when deserializing `Decision`. | before input | not stated | no |
| `Expectation` (struct) | `#[serde(deny_unknown_fields)]` | 50 | Rejects unknown JSON fields when deserializing `Expectation`. | before input | not stated | no |
| `Region` (struct) | `#[serde(deny_unknown_fields)]` | 57 | Rejects unknown JSON fields when deserializing `Region`. | before input | not stated | no |
| `Action` (struct) | `#[serde(deny_unknown_fields)]` | 65 | Rejects unknown JSON fields when deserializing `Action`. | before input | not stated | no |
| `Point` (struct) | `#[serde(deny_unknown_fields)]` | 92 | Rejects unknown JSON fields when deserializing `Point`. | before input | not stated | no |
| `Action::pointer_action` | `"invalid_pointer_gesture"` | 262 | Non-pointer fields set, `dx`/`dy` set outside `scroll`, or `from`/`to` set outside `drag`. | before input | not stated | no |
| `Action::pointer_action` | `"invalid_pointer_gesture"` | 273 | In `scroll`, `x` or `y` missing or cannot convert to `u16`. | before input | not stated | no |
| `Action::pointer_action` | `"invalid_pointer_gesture"` | 274 | In `scroll`, `dx` or `dy` is `None`. | before input | not stated | no |
| `Action::pointer_action` | `"invalid_scroll_delta"` | 275 | In `scroll`, sum of `\|dx\|` and `\|dy\|` is outside `1..=16`. | before input | not stated | no |
| `Action::pointer_action` | `"invalid_pointer_gesture"` | 283 | In `drag`, `from` or `to` is `None`. | before input | not stated | no |
| `Action::pointer_action` | `"invalid_drag_path"` | 284 | In `drag`, max of `\|from.x - to.x\|` and `\|from.y - to.y\|` outside `1..=1024`. | before input | not stated | no |
| `Action::pointer_action` | `"invalid_pointer_gesture"` | 290 | In `double_click`, `x` or `y` missing or cannot convert to `u16`. | before input | not stated | no |
| `Action::pointer_action` | `"invalid_pointer_gesture"` | 291 | In `right_click`, `x` or `y` missing or cannot convert to `u16`. | before input | not stated | no |
| `Action::pointer_action` | `"invalid_pointer_gesture"` | 292 | Action `kind` is not `scroll`, `drag`, `double_click`, or `right_click`. | before input | not stated | no |
| `Action::chord` | `"unsupported_chord"` | 318 | Unknown keysym, invalid `visual_chord`, >8 keys, multi-key digit/symbol, or `c`/`v`/`y`/`z` without solo `ctrl`. | before input | not stated | yes (`X keysyms`, comment at line 133) |
| `Proposal` (struct) | `#[serde(deny_unknown_fields)]` | 350 | Rejects unknown JSON fields when deserializing `Proposal`. | before input | not stated | no |
| `Proposal::decode` | `"proposal_too_large"` | 372 | Proposal body length exceeds `16 * 1024` bytes. | before input | not stated | no |
| `Proposal::check_extent` | `"invalid_expectation_region"` | 376 | Region `x + w` overflows or exceeds `w`, or `y + h` overflows or exceeds `h`. | before input | not stated | no |
| `Proposal::guest_region` | `"guest_region_required"` | 390 | `decision.expectation.region` is `None`. | before input | not stated | no |
| `Proposal::raster_region` | `"invalid_expectation_region"` | 399 | Expectation `kind` is not `changed_region`, region is `None`, or `w == 0` or `h == 0`. | before input | not stated | no |
| `Proposal::normalize_browser_click` | `"unsupported_action"` | 426 | `decision.action.kind` is not `"click"`. | before input | not stated | yes (`browser` in function name) |
| `Proposal::normalize_for` | `"unsupported_action"` | 432 | Raster action used outside `Mode::Visual` or with `element_id` set. | before input | not stated | no |
| `Proposal::normalize_for` | `"unsupported_action"` | 438 | `focus_program` set outside `Mode::Visual`, without `expects_state_change()`, or not `key`/`click`. | before input | not stated | yes (`FocusProgram::Dialog`/`Main`, lines 339–340) |
| `Proposal::normalize_for` | `"invalid_decision"` | 446 | Bad schema, confidence outside `0.0..=1.0`, bad expectation kind, missing visual region, or zero/overflowing region. | before input | not stated | no |
| `Proposal::normalize_for` | `"unsupported_coordinates"` | 472 | `x` or `y` set on non-pointed action, or `mark_id` is set. | before input | not stated | no |
| `Proposal::normalize_for` | `"invalid_pointer_gesture"` | 476 | `dx`, `dy`, `from`, or `to` set when `kind` is not `scroll` or `drag`. | before input | not stated | no |
| `Proposal::normalize_for` | `"invalid_guest_gesture"` | 483 | Non-visual `guest_click`/`guest_key` violates region, extra fields, `x`/`y`, or single printable ASCII `keysym`. | before input | not stated | no |
| `Proposal::normalize_for` | `"invalid_browser_click"` | 499 | Browser `click` has `text`/`keysym`/`ms`, invalid `element_id`, or expectation not `state_change` without region. | before input | not stated | yes (`browser` in reason and `Mode::Browser`) |
| `Proposal::normalize_for` | `"invalid_visual_click"` | 518 | Visual `click`/`click_at` has `text`/`keysym`/`ms`, invalid `click-*` id or `focus_program`, or invalid point. | before input | not stated | no |
| `Proposal::normalize_for` | `"invalid_text"` | 523 | `type`/`type_visible` has `keysym`/`ms`, missing/empty text (trimmed outside `Visual`), >1024 bytes, or disallowed control chars. | before input | comment line 527: editor edit must be observable | yes (`editor`, comment at line 527) |
| `Proposal::normalize_for` | `"invalid_clipboard_action"` | 545 | Visual `copy`/`paste` lacks `state_change` without region, or has `keysym`/`text`/`ms`/`element_id`. | before input | not stated | no |
| `Proposal::normalize_for` | `"unsupported_chord"` | 555 | `key`/`key_visible` has `text`/`ms`, or non-visual `key` is not case-insensitive `"ctrl+s"`. | before input | not stated | no |
| `Proposal::normalize_for` | `"invalid_clipboard_action"` | 566 | `key_visible` chord equals `[0xffe3, 0x63]` (`ctrl+c`). | before input | not stated | no |
| `Proposal::normalize_for` | `"invalid_clipboard_action"` | 568 | `key` chord is `[0xffe3, 0x63 \| 0x76]` without `state_change` and no region. | before input | not stated | no |
| `Proposal::normalize_for` | `"invalid_control"` | 576 | `wait`/`done` has `text`/`keysym`/`element_id`, `wait` missing `ms` or `> 1000`, or `done` has `ms`. | before input | not stated | no |
| `Proposal::normalize_for` | `"unsupported_action"` | 587 | Action `kind` matches none of the earlier arms in `normalize_for`. | before input | not stated | no |
| `Proposal::normalize_for` | `"invalid_identifier"` | 589 | `self.run` or `self.proposal_id` fails `valid_id` (empty, >128 bytes, or disallowed byte). | before input | not stated | no |
| `Entry` (struct) | `#[serde(deny_unknown_fields)]` | 603 | Rejects unknown JSON fields when deserializing `Entry`. | no input at all | not stated | no |
| `Entry::answer` | `"proposal_body_changed"` | 615 | Stored `self.digest` does not equal requested `digest`. | no input at all | not stated | no |
| `Entry::answer` | `{"status":"unknown","reason":"intent_without_terminal","dispatch_count":null}` | 617 | `self.terminal` is `None`; reports unknown status with `dispatch_count: null`. | no input at all | not stated | no |
| `Closed::lookup` | `"run_fenced"` | 636 | `self.spent` mutex lock fails (poisoned). | no input at all | not stated | no |
| `Closed::lookup` | `"corrupt_journal"` | 651 | Closed segment `history.run != run` or `history.segment()? != segment`. | no input at all | not stated | no |
| `Closed::lookup` | `"proposal_retired"` | 659 | Proposal is marked spent but absent from scanned `CLOSED_SEGMENTS` window. | no input at all | comment lines 25–26: older identities stay spent | no |
| `History` (struct) | `#[serde(deny_unknown_fields)]` | 677 | Rejects unknown JSON fields when deserializing `History`. | no input at all | not stated | no |
| `History::segment` | `"corrupt_journal"` | 704 | Any entry's `segment` differs from the first entry's `segment`. | no input at all | comment line 701: every entry of one file belongs to same segment | no |
| `History::settled` | `"run_fenced"` | 715 | Any entry lacks a terminal or status is not `"settled"`, `"refused"`, or `"unproved"`. | before input | comment line 728: open or uncertain entry keeps its fence | no |
| `History::admit` | `"proposal_limit"` | 737 | Full segment rotation overflows `u32` (`segment.checked_add(1)` is `None`). | before input | not stated | no |
| `Ledger::new` | `Fault::runtime` | 786 | Opening work directory with `RDONLY \| DIRECTORY \| NOFOLLOW \| CLOEXEC` fails. | no input at all | not stated | no |
| `Ledger::new` | `"work_directory_busy"` | 789 | Non-blocking exclusive `flock` on work directory fails. | no input at all | comment line 763: excludes other residents | no |
| `Ledger::transaction` | `"run_fenced"` | 802 | `self.in_flight` mutex lock fails (poisoned). | no input at all | comment lines 763–764: excludes concurrent jobs in this resident | no |
| `Ledger::spent` | `"run_fenced"` | 805 | `self.spent` mutex lock fails (poisoned). | no input at all | not stated | no |
| `Ledger::check_dir` | `"ledger_directory_changed"` | 810 | Path not dir, `(dev, ino)` changed, mode `& 0o777 != 0o700`, or `uid != getuid()`. | no input at all | not stated | no |
| `Ledger::name` | `"invalid_run"` | 819 | `run` fails `valid_id`. | no input at all | not stated | no |
| `Ledger::require_absent` | `occupied` (`"run_exists"` passed from line 824) | 829 | `statat` with `SYMLINK_NOFOLLOW` succeeds, meaning entry already exists. | no input at all | not stated | no |
| `Ledger::require_absent` | `Fault::runtime` | 830 | `statat` returns an error other than `Errno::NOENT`. | no input at all | not stated | no |
| `Ledger::read` | `"journal_unavailable"` | 837 | `self.read_record(&name)?` returns `None`. | no input at all | not stated | no |
| `Ledger::read` | `"corrupt_journal"` | 838 | Loaded `history.run` does not equal requested `run`. | no input at all | not stated | no |
| `Ledger::reserve` | `"journal_capacity"` (re-returned `full`) | 868 | `self.retire_runs()?` returned `false` after `reserve_files` failed with `"journal_capacity"`. | no input at all | comment lines 861–862: reserve directory entries, retiring oldest finished runs under pressure | no |
| `Ledger::reserve_files` | `"journal_capacity"` | 879 | Directory entries reduce `available` from `MAX_FILES` (4096) to `<= count`. | no input at all | comment lines 861–862: reserve directory entries | no |

## 2. Places that check the same thing twice

- **Line 262 & line 476**: Both reject pointer fields (`dx`, `dy`, `from`, `to`) with `"invalid_pointer_gesture"` outside their allowed action kinds (`scroll`/`drag` at line 476; `scroll` for `dx`/`dy` and `drag` for `from`/`to` at line 262). `[CITED] src/action.rs:262@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/action.rs:476@4b468c5291efde39b51033d6cfc61c14c48cd03c`
- **Line 376 & line 446**: Both check `r.x.checked_add(r.w).is_some()` and `r.y.checked_add(r.h).is_some()` on `decision.expectation.region` (line 376 also bounds against `w` and `h`). `[CITED] src/action.rs:376@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/action.rs:446@4b468c5291efde39b51033d6cfc61c14c48cd03c`
- **Line 399 & line 446**: For raster actions (called from line 436), `raster_region` checks `expectation.kind == "changed_region"`, `region.is_some()`, `r.w > 0`, and `r.h > 0`; line 446 re-checks `region.is_some()` (when `Visual` and `changed_region`) and `r.w > 0 && r.h > 0`. `[CITED] src/action.rs:399@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/action.rs:446@4b468c5291efde39b51033d6cfc61c14c48cd03c`
- **Line 426 & line 587**: `normalize_browser_click` checks `self.decision.action.kind == "click"` (`"unsupported_action"`), and `normalize_for` re-dispatches on `a.kind.as_str()` with fallback `_ => return Err(Fault::refuse("unsupported_action"))`. `[CITED] src/action.rs:426@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/action.rs:587@4b468c5291efde39b51033d6cfc61c14c48cd03c`
- **Line 472 & line 511**: Line 472 requires `a.x.is_none() && a.y.is_none()` unless `pointed`; for `click`/`click_at` in `Mode::Visual` with `program_click_id()`, line 511 re-checks `a.x.is_none() && a.y.is_none()`. `[CITED] src/action.rs:472@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/action.rs:511@4b468c5291efde39b51033d6cfc61c14c48cd03c`
- **Line 589 & line 819**: Both check `valid_id(run)` (`"invalid_identifier"` at line 589, `"invalid_run"` at line 819). `[CITED] src/action.rs:589@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/action.rs:819@4b468c5291efde39b51033d6cfc61c14c48cd03c`
- **Line 636 & line 805**: Both lock `self.spent` and map mutex poisoning to `Fault::refuse("run_fenced")`. `[CITED] src/action.rs:636@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/action.rs:805@4b468c5291efde39b51033d6cfc61c14c48cd03c`
- **Line 651 & line 838**: Both verify `history.run == run` and call `history.segment()?` (line 704), returning `"corrupt_journal"`. `[CITED] src/action.rs:651@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/action.rs:838@4b468c5291efde39b51033d6cfc61c14c48cd03c`
- **Line 868 & line 879**: `reserve_files` emits `"journal_capacity"` at line 879; `reserve` catches it and returns the same error at line 868 when `retire_runs()?` returns `false`. `[CITED] src/action.rs:868@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/action.rs:879@4b468c5291efde39b51033d6cfc61c14c48cd03c`

## 3. Count and range read

- **Row count:** 59 rows.
- **First line read:** line 1 (`//! Resident-owned proposal identity, closed editor decisions and durable replay.`).
- **Last line read:** line 893 (`    }`).
- **Source commit:** `4b468c5291efde39b51033d6cfc61c14c48cd03c`.
