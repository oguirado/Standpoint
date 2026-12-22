---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: geminitask-20261222-1955z-p700400
key: rules-run-executor-1
target: wiki
order: P700400
---

**TL;DR:** Static audit of `src/run_executor.rs` lines 1 to 825 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (`bench/packets/RULES-040.md`). Found 30 places where the program refuses, stops accepting input, or marks something uncertain or unproved. Found 4 pairs of lines that check the same thing twice.

## 1. Refusal, stop, uncertain, and unproved sites

| function | reason text or state, literal | line | condition in plain words (≤20 words) | moment | what the user would lose without it | names a program, toolkit or window type |
| --- | --- | --- | --- | --- | --- | --- |
| `RunJob::lookup` | `"invalid_context"` | `[CITED] src/run_executor.rs:194@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Ledger returns `RunAdmission::Execute(_)` instead of `Rejoin` during lookup. | no input at all | not stated | no |
| `RunJob::check_predecessor` | `"incomplete_predecessor"` | `[CITED] src/run_executor.rs:202@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Predecessor not `Completed`, has `stop_index`, wrong receipt count, or any receipt not `Settled`/`Passed` and `Custody::Released`. | before input | comment lines 193–195: validates sealed step identities; a pending snapshot may contain only successful receipts | no |
| `RunJob::check_predecessor` | `"invalid_prefix"` | `[CITED] src/run_executor.rs:216@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Predecessor `verified_prefix` does not equal `chain.verified_prefix`. | before input | comment lines 193–195: validates sealed step identities in this job's principal, incarnation and session | no |
| `RunJob::owner` | `"retired_session"` | `[CITED] src/run_executor.rs:227@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Job has no live session binding (`self.live` is `None`). | before input | not stated | no |
| `RunJob::execute_skill` | `"run_body_changed"` | `[CITED] src/run_executor.rs:260@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `review.expand(call)` returns an error when a prior run already exists. | no input at all | not stated | no |
| `RunJob::execute_skill` | `"holder_required"` | `[CITED] src/run_executor.rs:270@4b468c5291efde39b51033d6cfc61c14c48cd03c` | No prior run exists and `published` is `None`. | before input | not stated | no |
| `RunJob::execute_skill` | `"invalid_context"` | `[CITED] src/run_executor.rs:271@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Invocation context does not equal both `live.observed.context` and `live.frame_id`. | before input | not stated | no |
| `RunJob::execute_inner` | `"invalid_context"` | `[CITED] src/run_executor.rs:301@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `published` is `None` after lookup returned `"invalid_context"` (wait: unreachable if line 298 checked `published.is_some()`). | before input | not stated | no |
| `RunJob::execute_inner` | `"unknown_run"` | `[CITED] src/run_executor.rs:312@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `run_protocol::admit` does not return `Admission::Execute` for `Request::Execute`. | before input | not stated | no |
| `RunJob::execute_inner` | `"retired_session"` | `[CITED] src/run_executor.rs:317@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Job has no live session binding (`self.live` is `None`). | before input | not stated | no |
| `RunJob::execute_inner` | `"stale_frame"` | `[CITED] src/run_executor.rs:365@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding has no published visual frame (`b.visual` or `publication` is `None`). | before input | not stated | no |
| `RunJob::execute_inner` | `"stale_frame"` | `[CITED] src/run_executor.rs:367@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Published frame ID, session, host, width, or height does not match `live`. | before input | not stated | no |
| `RunJob::execute_inner` | `"unsupported_target"` | `[CITED] src/run_executor.rs:375@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `Route::Atspi` lacks `program_edit`, `Route::Cdp` lacks `owned_browser`, or route is `Route::Serial`. | before input | not stated | yes (`Atspi`, `Cdp`, `Serial`) |
| `RunJob::execute_inner` | `"ping_unavailable"` | `[CITED] src/run_executor.rs:458@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Test-only overlap liveness observer has no display custody (`custody` is `None`). | before input | not stated | yes (`x11::WmPing`) |
| `RunJob::execute_inner` | `review.quarantine()` | `[CITED] src/run_executor.rs:514@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `executor.failed_barrier` is true and a skill `review` is attached. | after input | not stated | no |
| `RunJob::execute_inner` | `"journal_unavailable"` | `[CITED] src/run_executor.rs:541@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `failed` is true, yet no receipt has `"intent_without_terminal"` and `Custody::Fenced`. | after input | comment line 540: only a sealed unresolved intent can report the failed step | no |
| `SerialScheduler::run` | `"receipt_mismatch"` | `[CITED] src/run_executor.rs:602@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Receipt index, plan digest, action digest, expectation digest, or evidence policy mismatches step/plan. | after input | not stated | no |
| `SerialScheduler::run` | `"receipt_mismatch"` | `[CITED] src/run_executor.rs:612@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Successful receipt violates read/`Passed` match, epoch/sequence order, unique `proposal_id`, or `"verified"` wait outcome. | after input | not stated | no |
| `SerialScheduler::run` | `if !success { break; }` | `[CITED] src/run_executor.rs:627@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Stops executing remaining steps when receipt status is neither `Settled` nor `Passed`. | after input | not stated | no |
| `reason` | `"native_failure"` | `[CITED] src/run_executor.rs:696@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Fault code exceeds 48 bytes or fails `crate::action::valid_id`. | after input | not stated | no |
| `stop` | `Custody::Fenced`, `"delivery_uncertain"`, `InputUncertain` | `[CITED] src/run_executor.rs:705@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `uncertain` flag is true when recording a stop receipt. | during input | not stated | no |
| `stop` | `CancelledBeforeInput` | `[CITED] src/run_executor.rs:709@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Not uncertain, `dispatch_count == Some(0)`, no `wait_outcome`, fault code `"cancelled"` or `"disconnected"`. | before input | not stated | no |
| `stop` | `Deviated` | `[CITED] src/run_executor.rs:714@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Not uncertain or cancelled before input; `proposal_id` is `None` or `wait_outcome` is `"unmet"`. | before input | not stated | no |
| `stop` | `Unproved` | `[CITED] src/run_executor.rs:716@4b468c5291efde39b51033d6cfc61c14c48cd03c` | None of the earlier stop branches matched and `dispatch_count == Some(1)`. | after input | not stated | no |
| `stop` | `Refused` | `[CITED] src/run_executor.rs:718@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Fallback stop status when no earlier branch in `stop` matches. | before input | not stated | no |
| `reserve` | `"receipt_too_large"` | `[CITED] src/run_executor.rs:739@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serialized worst-case receipt bound exceeds `run_protocol::MAX_RECEIPT_BYTES`. | before input | comment lines 724–725: checks escaped policy and largest terminal fields before motion; recovery intent is smaller than receipt | no |
| `GuiExecutor::project` | `"relation_unproved"` | `[CITED] src/run_executor.rs:778@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `Relation::FocusSuccessor` used when last committed slot is not `index - 1`. | before input | not stated | no |
| `GuiExecutor::project` | `"invalid_anchor"` | `[CITED] src/run_executor.rs:796@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `Anchor::Step(ordinal)` is not present in `self.slots`. | before input | not stated | no |
| `GuiExecutor::fence` | `input_uncertain()`, `uncertain = true`, `revoke()` | `[CITED] src/run_executor.rs:800@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Called to fence owner, mark binding uncertain, and revoke binding. | after input | not stated | no |
| `GuiExecutor::stop_before` | `self.fence()` | `[CITED] src/run_executor.rs:818@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.journal.step(...)` returns an error while recording a no-send stop before input. | before input | not stated | no |

## 2. Duplicate checks (pairs of lines)

1. **`self.live` checked for `None` (`"retired_session"`):** lines 224–227 (`RunJob::owner`) and lines 314–317 (`RunJob::execute_inner`).
2. **`self.lookup(bytes)` replay/error check:** lines 296–300 (`RunJob::execute_inner`, before acquiring writer/lock) and lines 341–345 (`RunJob::execute_inner`, after acquiring binding lock).
3. **`run_protocol::admit` called on execute request body:** line 310 (`RunJob::execute_inner`) and lines 586–591 (`SerialScheduler::run`).
4. **`published` checked for `Some`:** line 270 (`RunJob::execute_skill`, `"holder_required"`) and line 301 (`RunJob::execute_inner`, `"invalid_context"`, when called from `execute_skill`).

## 3. Count and range

- **Row count:** 30
- **First line read:** 1
- **Last line read:** 825
