---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: vm-x86_64
run: gt-20261222-p700120-a
key: rules-authority-8146
target: wiki
order: P700120
---

**TL;DR**
Static audit of `src/authority.rs` lines 8146–8967 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (from `bench/packets/RULES-012.md`).
Found **86** places where the code refuses, stops accepting input, drops grants/targets, or marks an outcome uncertain or unproved.
Also listed **12** duplicate-check pairs/groups within this slice.

## 1. Complete table of refusal, stop, and uncertain/unproved sites

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `Binding::observe_with` | `"retired_session"` | 8164 `[CITED] src/authority.rs:8164@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Session binding is already retired (`self.retired` is true). | no input at all | not stated | no |
| `Binding::observe_with` | `"structured_observation_required"` | 8165 `[CITED] src/authority.rs:8165@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding has an attached browser (`self.browser.is_some()`). | no input at all | not stated | yes: browser |
| `Binding::observe_with` | `authority_live()?` | 8172 `[CITED] src/authority.rs:8172@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness or deadline check fails in observe loop. | no input at all | not stated | no |
| `Binding::observe_with` | `self.grant.take()` | 8195 `[CITED] src/authority.rs:8195@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Buffer check returned an error; drops active grant. | no input at all | not stated | no |
| `Binding::observe_with` | `return Err(e)` | 8197 `[CITED] src/authority.rs:8197@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Error code is not `"buffer_mismatch"` or poll retry expired. | no input at all | not stated | no |
| `Binding::observe_with` | `"buffer_mismatch"` | 8205 `[CITED] src/authority.rs:8205@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Observe loop hit `CHILD_DEADLINE`. | no input at all | not stated | no |
| `Binding::issue` | `self.holder.ai()?` | 8212 `[CITED] src/authority.rs:8212@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Current holder is not authorized as AI. | before input | not stated | no |
| `Binding::issue` | `"act_owned_only"` | 8213 `[CITED] src/authority.rs:8213@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding has no owned editor (`self.editor.is_none()`). | before input | not stated | yes: editor |
| `Binding::issue` | `"act_owned_only"` | 8219 `[CITED] src/authority.rs:8219@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Mutable editor borrow is `None` after refresh and focus. | before input | not stated | yes: editor |
| `Binding::issue` | `"invalid_grant"` | 8223 `[CITED] src/authority.rs:8223@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Grant mismatches `(frame, (geometry, control))` or `self.uncertain` is true. | before input | not stated | no |
| `Binding::issue` | `"missing_projection"` | 8229 `[CITED] src/authority.rs:8229@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Editor has no projection matching requested `frame`. | before input | not stated | yes: editor |
| `bound_editable_reply` | `"unknown"` / `"ax_text_extent"` | 8279 `[CITED] src/authority.rs:8279@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serialized reply exceeds `result_room()` even after dropping `editable`. | after input | not stated | yes: AX |
| `Job::proposal_history` | `return Err(e)` | 8301 `[CITED] src/authority.rs:8301@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Reading browser ledger key fails with non-`"journal_unavailable"` error. | before input | not stated | yes: browser |
| `Job::proposal_history` | `"unknown_proposal"` | 8304 `[CITED] src/authority.rs:8304@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Rejoin requested when browser ledger key was unavailable. | before input | not stated | yes: browser |
| `Job::proposal_history` | `self.ledger.check_unused(&key)?` | 8305 `[CITED] src/authority.rs:8305@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Checks new browser ledger key has not been used. | before input | not stated | yes: browser |
| `Job::run` | `authority_live()?` | 8322 `[CITED] src/authority.rs:8322@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness or deadline check fails at job entry. | before input | not stated | no |
| `Job::run` | `"owned_browser_target_required"` | 8331 `[CITED] src/authority.rs:8331@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Action is not raster and binding has `owned_browser`. | before input | not stated | yes: owned browser |
| `Job::run` | `"unknown_proposal"` | 8357 `[CITED] src/authority.rs:8357@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Rejoin requested for a proposal absent from history. | before input | not stated | no |
| `Job::run` | `authority_live()?` | 8358 `[CITED] src/authority.rs:8358@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness or deadline check fails after history lookup. | before input | not stated | no |
| `Job::run` | `"foreign_proposal"` | 8361 `[CITED] src/authority.rs:8361@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Host or session mismatches history host, job host, or history session. | before input | not stated | no |
| `Job::run` | `"retired_session"` | 8365 `[CITED] src/authority.rs:8365@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Job has no binding (`self.binding` is `None`). | before input | not stated | no |
| `Job::run` | `"unsupported_action"` | 8367 `[CITED] src/authority.rs:8367@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Proposal control is present and action is not raster. | before input | not stated | no |
| `Job::run` | `"retired_session"` | 8369 `[CITED] src/authority.rs:8369@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding is already retired (`binding.retired` is true). | before input | not stated | no |
| `Job::run` | `"observation_only"` | 8370 `[CITED] src/authority.rs:8370@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding is a profile binding (`binding.profile.is_some()`). | before input | not stated | yes: profile |
| `Job::run` | `"unsupported_action"` | 8373 `[CITED] src/authority.rs:8373@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `focus_program` set without both `binding.program` and `visual`. | before input | not stated | yes: program |
| `Job::run` | `"unsupported_action"` | 8379 `[CITED] src/authority.rs:8379@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Raster action without `visual` and either `program` or `owned_browser`. | before input | not stated | yes: program, owned browser |
| `Job::run` | `"foreign_run"` | 8383 `[CITED] src/authority.rs:8383@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Viewer registration run mismatches proposal run. | before input | not stated | yes: viewer |
| `Job::run` | `"unsupported_action"` | 8384 `[CITED] src/authority.rs:8384@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Viewer binding receives action other than `guest_click` or `guest_key`. | before input | not stated | yes: viewer |
| `Job::run` | `"unsupported_capability"` | 8390 `[CITED] src/authority.rs:8390@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Viewer provider does not allow `Capability::GuestGesture`. | before input | not stated | yes: viewer |
| `Job::run` | `"viewer_required"` | 8393 `[CITED] src/authority.rs:8393@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-viewer binding receives `guest_click` or `guest_key`. | before input | not stated | yes: viewer |
| `Job::run` | `"foreign_run"` | 8402 `[CITED] src/authority.rs:8402@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Proposal run mismatches editor, visual, browser, or ax run. | before input | not stated | yes: editor, browser, ax |
| `Job::run` | `"unsupported_action"` | 8407 `[CITED] src/authority.rs:8407@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-visual binding where `click` disagrees with `browser`/`ax` presence. | before input | not stated | yes: browser, ax |
| `Job::run` | `"unsupported_capability"` | 8412 `[CITED] src/authority.rs:8412@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-viewer provider does not allow `Capability::ToggleWithEffect`. | before input | not stated | no |
| `Job::run` | `binding.holder.ai()?` | 8416 `[CITED] src/authority.rs:8416@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding holder is not authorized as AI. | before input | not stated | no |
| `Job::run` | `h.settled()?` | 8418 `[CITED] src/authority.rs:8418@4b468c5291efde39b51033d6cfc61c14c48cd03c` | History is not settled before guest prepare. | before input | not stated | yes: viewer |
| `Job::run` | `"delivery_uncertain"` | 8419 `[CITED] src/authority.rs:8419@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `binding.uncertain` is true before guest prepare. | before input | not stated | yes: viewer |
| `Job::run` | `binding.viewer_guard()` | 8420 `[CITED] src/authority.rs:8420@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Viewer guard check fails before guest prepare. | before input | not stated | yes: viewer |
| `Job::run` | `require_child_room(Duration::from_secs(3))?` | 8421 `[CITED] src/authority.rs:8421@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Less than 3 seconds remain before guest prepare. | before input | not stated | yes: viewer |
| `Job::run` | `binding.retire()` | 8426 `[CITED] src/authority.rs:8426@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Guest prepare failed with error other than `"deadline"`. | before input | not stated | yes: viewer |
| `Job::run` | `h.admit(&p, &digest)?` | 8432 `[CITED] src/authority.rs:8432@4b468c5291efde39b51033d6cfc61c14c48cd03c` | History refuses to admit proposal with digest. | before input | not stated | no |
| `Job::run` | `"delivery_uncertain"` | 8433 `[CITED] src/authority.rs:8433@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `binding.uncertain` is true after `h.admit`. | before input | not stated | no |
| `Job::run` | `authority_live()?` | 8434 `[CITED] src/authority.rs:8434@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness or deadline check fails before ledger write. | before input | not stated | no |
| `Job::run` | `Err(expired)` | 8439 `[CITED] src/authority.rs:8439@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `authority_live()` fails after ledger write; skips execution. | before input | not stated | no |
| `Job::run` | `binding.viewer_guard()` | 8444 `[CITED] src/authority.rs:8444@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Viewer guard check fails before delivering guest gesture. | before input | not stated | yes: viewer |
| `Job::run` | `require_child_room(Duration::from_secs(8))?` | 8448 `[CITED] src/authority.rs:8448@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Less than 8 seconds remain before guest delivery. | before input | Comment: "Gesture has three seconds, followed by a two-second poll window whose last raster call can run for three seconds." | yes: viewer |
| `Job::run` | `binding.viewer_guard()` | 8455 `[CITED] src/authority.rs:8455@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Viewer guard check fails after delivering guest gesture. | after input | not stated | yes: viewer |
| `Job::run` | `binding.retire()` | 8457 `[CITED] src/authority.rs:8457@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Guest delivery or post-guard failed with error other than `"deadline"`. | after input | not stated | yes: viewer |
| `Job::run` | `require_child_room(Duration::from_secs(3))` | 8469 `[CITED] src/authority.rs:8469@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Less than 3 seconds remain for AX execution. | before input | not stated | yes: ax |
| `Job::run` | `binding.grant = None` | 8471 `[CITED] src/authority.rs:8471@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Clears active grant before executing AX action. | during input | not stated | yes: ax |
| `Job::run` | `authority_live()?` | 8475 `[CITED] src/authority.rs:8475@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails inside AX callback. | during input | not stated | yes: ax |
| `Job::run` | `require_child_room(Duration::from_secs(3))` | 8483 `[CITED] src/authority.rs:8483@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Less than 3 seconds remain for browser execution. | before input | not stated | yes: browser |
| `Job::run` | `"browser_required"` | 8486 `[CITED] src/authority.rs:8486@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Fallback arm when `binding.browser` is `None`. | before input | not stated | yes: browser |
| `Job::run` | `authority_live()` | 8490 `[CITED] src/authority.rs:8490@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails after execution finishes. | after input | not stated | no |
| `Job::run` | `"unproved"` | 8491 `[CITED] src/authority.rs:8491@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Preserves `observation["status"] == "unproved"` when no error occurred. | after input | not stated | no |
| `Job::run` | `"refused"` / `"unknown"` | 8494–8497 `[CITED] src/authority.rs:8494@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Sets `"refused"` if `dispatch_count == 0`, else `"unknown"` on error. | after input | not stated | no |
| `Job::run` | `binding.uncertain = true; binding.revoke();` | 8517–8518 `[CITED] src/authority.rs:8517@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Terminal status is `"unknown"`. | after input | not stated | no |
| `Job::run` | `binding.uncertain = true; binding.revoke();` | 8522–8523 `[CITED] src/authority.rs:8522@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Final ledger write fails. | after input | not stated | no |
| `settle_retry` | `return Err(error)` | 8548 `[CITED] src/authority.rs:8548@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `authority_live()` fails after poll with error other than `CHILD_DEADLINE`. | after input | not stated | no |
| `Editor::execute` | `"target_not_issued"` | 8561 `[CITED] src/authority.rs:8561@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Editor has no issued targets table (`self.targets` is `None`). | before input | not stated | yes: editor |
| `Editor::execute` | `"invalid_target"` | 8565 `[CITED] src/authority.rs:8565@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Target or `element_id` mismatches granted table entry. | before input | not stated | yes: editor |
| `Editor::execute` | `"missing_publication"` | 8570 `[CITED] src/authority.rs:8570@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Editor has no prior publication (`self.publication` is `None`). | before input | not stated | yes: editor |
| `Editor::execute` | `"stale_target"` | 8581 `[CITED] src/authority.rs:8581@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Grant, host, session, frame, sequence, or epochs mismatch `before`. | before input | not stated | yes: editor |
| `Editor::execute` | `p.check_extent(before.width, before.height)?` | 8583 `[CITED] src/authority.rs:8583@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Proposal extent fails bounds check against frame size. | before input | not stated | yes: editor |
| `Editor::execute` | `"goal_unproved"` | 8594 `[CITED] src/authority.rs:8594@4b468c5291efde39b51033d6cfc61c14c48cd03c` | On `"done"`, file bytes or saved proof mismatch expected state. | no input at all | not stated | yes: editor |
| `Editor::execute` | `b.grant.take(); self.targets = None;` | 8598–8599 `[CITED] src/authority.rs:8598@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Clears grant and targets after `"wait"` or `"done"`. | no input at all | not stated | yes: editor |
| `Editor::execute` | `"unobservable_edit"` | 8610 `[CITED] src/authority.rs:8610@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Text exceeds 8192 bytes or equals old text ignoring trailing newlines. | before input | not stated | yes: editor |
| `Editor::execute` | `"missing_projection"` | 8616 `[CITED] src/authority.rs:8616@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Editor lacks projection matching `before.frame_id` before typing. | before input | not stated | yes: editor |
| `Editor::execute` | `"save_precondition"` | 8623 `[CITED] src/authority.rs:8623@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Disk bytes differ from `self.disk` or equal expected text. | before input | not stated | yes: editor |
| `Editor::execute` | `self.targets = None` | 8634 `[CITED] src/authority.rs:8634@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding grant is `None` after `b.act`; clears targets. | after input | not stated | yes: editor |
| `Editor::execute` | `authority_live()?` | 8648 `[CITED] src/authority.rs:8648@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails in post-action settle loop. | after input | not stated | yes: editor |
| `Editor::execute` | `b.grant.take()` | 8651 `[CITED] src/authority.rs:8651@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Drops binding grant after capturing frame in settle loop. | after input | not stated | yes: editor |
| `Editor::execute` | `"unjoined_effect"` | 8661 `[CITED] src/authority.rs:8661@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Captured frame sequence, epochs, xid, pid, or start_time mismatch expected advance. | after input | not stated | yes: editor |
| `Editor::execute` | `"saved_bytes_missing"` | 8667 `[CITED] src/authority.rs:8667@4b468c5291efde39b51033d6cfc61c14c48cd03c` | On save action, disk bytes do not equal wanted bytes. | after input | not stated | yes: editor |
| `Editor::execute` | `authority_live()?` | 8675 `[CITED] src/authority.rs:8675@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails after probe success and refocus. | after input | not stated | yes: editor |
| `Editor::execute` | `"unjoined_effect"` | 8678 `[CITED] src/authority.rs:8678@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding geometry or control epoch changed from frame `f`. | after input | not stated | yes: editor |
| `Editor::execute` | `break Err(e)` | 8691 `[CITED] src/authority.rs:8691@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-retryable probe error or `settle_retry` returned false. | after input | not stated | yes: editor |
| `Editor::execute` | `"deadline"` | 8700 `[CITED] src/authority.rs:8700@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Settle loop hit `CHILD_DEADLINE` with no prior probe failure. | after input | not stated | yes: editor |
| `fixture_targets` | `"invalid_ground_targets"` | 8722 `[CITED] src/authority.rs:8722@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `snapshot["elements"]` is not a JSON array. | no input at all | not stated | no |
| `fixture_targets` | `"invalid_ground_targets"` | 8725 `[CITED] src/authority.rs:8725@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Row lacks string `id`/`role`/`name` or object `states` (lines 8726–8729). | no input at all | not stated | no |
| `owned_cdp_deadline` | `authority_live()?` | 8770 `[CITED] src/authority.rs:8770@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails before setting owned CDP deadline. | no input at all | not stated | yes: CDP |
| `OwnedBrowser::proves_raster` | `"unjoined_effect"` | 8787 `[CITED] src/authority.rs:8787@4b468c5291efde39b51033d6cfc61c14c48cd03c` | No browser publication matches the requested `frame`. | after input | not stated | yes: browser |
| `OwnedBrowser::document_id` | `"epoch_exhausted"` | 8798 `[CITED] src/authority.rs:8798@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.serial.checked_add(1)` overflows `u64` on document change. | no input at all | not stated | yes: browser |
| `BrowserPublication::field` | `"stale_browser_target"` | 8828 `[CITED] src/authority.rs:8828@4b468c5291efde39b51033d6cfc61c14c48cd03c` | No field in `self.fields` has `row["id"] == id`. | before input | not stated | yes: browser |
| `check_program_popups` | `"program_popup_covers_input_move_pointer_then_observe"` | 8901 `[CITED] src/authority.rs:8901@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Any point along gesture path is covered by a program popup. | before input | Doc comment: "Refuse an input whose point or path a popup of its own Program covers." | yes: Program popup |
| `check_browser_raster_surface` | `"unproved_browser_popup"` | 8947 `[CITED] src/authority.rs:8947@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Popup covers click/double-click or overlaps region, or non-click gesture with popup. | before input | not stated | yes: browser popup |
| `check_observed_browser_text_surface` | `"unproved_browser_popup"` | 8964 `[CITED] src/authority.rs:8964@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Any popup overlaps field bounds or observed text rectangle. | no input at all | not stated | yes: browser popup |

## 2. Places that check the same thing twice

- Lines **8164** and **8369**: both check `!retired` and refuse with `"retired_session"`.
- Lines **8213** and **8219**: both check that `self.editor` is `Some` and refuse with `"act_owned_only"`.
- Lines **8212** and **8416**: both call `holder.ai()?` to verify AI authority.
- Lines **8304** and **8357**: both check `!rejoin` and refuse with `"unknown_proposal"`.
- Lines **8322**, **8358**, **8434**, and **8439**: repeated `authority_live()` checks in `Job::run` before dispatching execution.
- Lines **8419** and **8433**: both check `!binding.uncertain` and refuse with `"delivery_uncertain"`.
- Lines **8420** and **8444**: both call `binding.viewer_guard()` before guest delivery (line **8455** calls it again after delivery).
- Lines **8426** and **8457**: both call `binding.retire()` when a guest operation fails with error code other than `"deadline"`.
- Lines **8517–8518** and **8522–8523**: both execute `binding.uncertain = true; binding.revoke();`.
- Lines **8648** and **8675**: both call `authority_live()?` inside the post-action settle loop in `Editor::execute`.
- Lines **8661** and **8678**: both refuse with `"unjoined_effect"` when epochs fail to match inside the settle loop.
- Lines **8947** and **8964**: both check popup overlap against a rectangle and refuse with `"unproved_browser_popup"`.

## 3. Count and line range

- **Row count:** 86
- **First line read:** 8146
- **Last line read:** 8967
