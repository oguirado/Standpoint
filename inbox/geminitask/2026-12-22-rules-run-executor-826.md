---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: gt-p700410-a9f3e2
key: rules-run-executor-826
target: wiki
order: P700410
---

Static audit of `src/run_executor.rs`, lines 826 to 1637, at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (from `bench/packets/RULES-041.md`). Note that lines 1096–1637 are `#[cfg(test)]` (Lab builds only).

## 1. Refusals, stops, and uncertain/unproved states

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `prepare` | `self.stop.take()` | `[CITED] src/run_executor.rs:832@4b468c5291efde39b51033d6cfc61c14c48cd03c` | A prior step stored a stop error on the executor. | before input | not stated | no |
| `prepare` | `"stale_target"` | `[CITED] src/run_executor.rs:852@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `run.binding.visual` is `None` after calling `run.visual` and `run.frame`. | before input | not stated | no |
| `prepare` | `"invalid_proposal"` | `[CITED] src/run_executor.rs:858@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Visual region step has `proposal` equal to `None`. | before input | not stated | no |
| `prepare` | `"multiline_text_use_one_key_visible_per_call"` | `[CITED] src/run_executor.rs:878@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Route is `Route::Atspi` and `Type` text contains `\n`. | before input | caret paint cannot change the refusal reason (comment lines 873–874) | yes: AT-SPI (`Route::Atspi`) |
| `execute` | `"invalid_step_index"` | `[CITED] src/run_executor.rs:904@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Step `index` is out of bounds in the admitted plan. | before input | not stated | no |
| `execute` | `"run_body_changed"` | `[CITED] src/run_executor.rs:907@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serialized `step` bytes differ from the admitted plan step bytes. | before input | not stated | no |
| `execute` | `stop(r, &fault, run.binding.uncertain \|\| r.dispatch_count.is_none())` | `[CITED] src/run_executor.rs:988@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Action execution returned `Err(fault)`; uncertain when binding uncertain or `dispatch_count` is `None`. | after input | not stated | no |
| `execute` | `Unproved \| Deviated \| InputUncertain` or `"ambiguous_target" \| "stale_target" \| "stale_browser_target" \| "rotated_document" \| "stale_region"` (`review.quarantine()`) | `[CITED] src/run_executor.rs:996@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Review exists and receipt status or reason matches listed failure states. | after input | not stated | yes: browser (`"stale_browser_target"`) |
| `execute` | `review.quarantine()` | `[CITED] src/run_executor.rs:1016@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Journal commit returned `Err` and a `review` handle exists. | after input | not stated | no |
| `execute` | `self.failed_barrier = true`; `self.fence()` | `[CITED] src/run_executor.rs:1024@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Journal commit returned `Err(error)`. | after input | not stated | no |
| `execute` | `InputUncertain` (`self.fence()`) | `[CITED] src/run_executor.rs:1031@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Committed receipt status equals `InputUncertain`. | after input | not stated | no |
| `execute` | `Unproved` / `"region_change_unproved"` | `[CITED] src/run_executor.rs:1041@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Test build only: inserts raster evidence for `Unproved` `"region_change_unproved"` without `wait_until`. | after input | not stated | no |
| `execute` | `"rotated_document"` | `[CITED] src/run_executor.rs:1047@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Step expected `Expect::Document {}` and receipt status is `Settled`. | after input | not stated | no |
| `execute` | `self.stop = Some(error)` | `[CITED] src/run_executor.rs:1081@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.grounding.committed(Ok(slot), window)` returned `Err(error)` on `Settled` or `Passed`. | after input | retires journal and stops next ordinal without touching its target (comment lines 1049–1050) | no |
| `admit` | `"overlap_closed"` | `[CITED] src/run_executor.rs:1179@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Lane non-empty, step not overlap-eligible, and `closed` is `Some`. | before input | not stated | no |
| `admit` | `"overlap_barrier"` | `[CITED] src/run_executor.rs:1181@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Lane non-empty, `closed` is `None`, and step is serial or fails `overlap_shape`. | before input | reads and dependent steps wait for an empty lane then run serial (comment lines 1156–1157) | no |
| `admit` | `"overlap_unanchored"` | `[CITED] src/run_executor.rs:1187@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Any open ordinal in `lane` has `anchored == false`. | before input | not stated | no |
| `admit` | `"overlap_occupancy"` | `[CITED] src/run_executor.rs:1190@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Number of open ordinals in `lane` is at least `max_in_flight`. | before input | not stated | no |
| `admit` | `"overlap_distance"` | `[CITED] src/run_executor.rs:1197@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `next - oldest.index >= max_in_flight` for the oldest open ordinal. | before input | a newer completed slot frees capacity, never distance (comment line 1192) | no |
| `admit` | `"overlap_barrier"` | `[CITED] src/run_executor.rs:1201@4b468c5291efde39b51033d6cfc61c14c48cd03c` | An open ordinal already in `lane` fails `overlap_shape`. | before input | not stated | no |
| `admit` | `"overlap_region"` | `[CITED] src/run_executor.rs:1208@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Candidate step region box overlaps an open ordinal's region box. | before input | not stated | no |
| `admit` | `"overlap_point_gap"` | `[CITED] src/run_executor.rs:1213@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Candidate point is within `overlap::POINT_GAP` on both axes of an open point. | before input | not stated | no |
| `h2_admit` | `"overlap_closed"` | `[CITED] src/run_executor.rs:1248@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `head` is `Some`, step not overlap-eligible, and `closed` is `Some`. | before input | not stated | no |
| `h2_admit` | `"overlap_barrier"` | `[CITED] src/run_executor.rs:1250@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `head` is `Some`, `closed` is `None`, and step is serial or fails `overlap_shape`. | before input | non-eligible steps wait for the predecessor's public terminal (comment lines 1226–1227) | no |
| `h2_admit` | `"h2_predecessor"` | `[CITED] src/run_executor.rs:1254@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `head` is not open or `next != head.index + 1`. | before input | staging allowed only next to one open predecessor (comment lines 1225–1227) | no |
| `h2_admit` | `"overlap_unanchored"` | `[CITED] src/run_executor.rs:1257@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Open `head` ordinal has `anchored == false`. | before input | staging allowed only once predecessor's validated F stands (comment lines 1225–1226) | no |
| `h2_admit` | `"overlap_barrier"` | `[CITED] src/run_executor.rs:1260@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Open `head` ordinal fails `overlap_shape`. | before input | not stated | no |
| `h2_admit` | `"overlap_region"` | `[CITED] src/run_executor.rs:1267@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Candidate step region box overlaps `head`'s region box. | before input | not stated | no |
| `h2_admit` | `"overlap_point_gap"` | `[CITED] src/run_executor.rs:1270@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Candidate point is within `overlap::POINT_GAP` on both axes of `head`'s point. | before input | not stated | no |
| `accept` | `"receipt_mismatch"` | `[CITED] src/run_executor.rs:1351@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Receipt index, `out.len()`, plan/action/expectation digests, or evidence policy mismatch. | after input | not stated | no |
| `accept` | `"receipt_mismatch"` | `[CITED] src/run_executor.rs:1367@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Successful receipt fails read-status, epoch/sequence, unique `proposal_id`, or `wait_outcome` checks. | after input | not stated | no |
| `run` | `"event_order"` | `[CITED] src/run_executor.rs:1428@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Polled lane slot returned `Overlapped::Terminal` when `at != 0`. | after input | only the front ordinal can reach the public record (comment lines 1401–1402) | no |
| `run` | `"event_order"` | `[CITED] src/run_executor.rs:1435@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Polled lane slot returned `Overlapped::Withdrawn` or `Overlapped::Staged`. | after input | not stated | no |
| `run` | `stopped` (closes admission) | `[CITED] src/run_executor.rs:1440@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `stopped` is true or `next == steps.len()`. | before input | a stop closes admission at once while sent steps drain (comment line 1439) | no |
| `run` | `"event_order"` | `[CITED] src/run_executor.rs:1485@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Dispatched step returned `Overlapped::Terminal` when `!public` or `lane` non-empty. | after input | not stated | no |
| `run` | `"event_order"` | `[CITED] src/run_executor.rs:1489@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Dispatched step returned `Overlapped::Withdrawn` for an ordinal already in `serial`. | no input at all | not stated | no |
| `run` | `"event_order"` | `[CITED] src/run_executor.rs:1490@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-H2 scheduler received `Overlapped::Staged` on dispatch. | before input | not stated | no |
| `run_h2` | `"event_order"` | `[CITED] src/run_executor.rs:1539@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Polling `head` returned a variant other than `Pending` or `Terminal`. | after input | not stated | no |
| `run_h2` | `"event_order"` | `[CITED] src/run_executor.rs:1554@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Polling `staged` returned `Overlapped::Pending` while `head` is `Some`. | after input | not stated | no |
| `run_h2` | `"event_order"` | `[CITED] src/run_executor.rs:1565@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Polling `staged` returned `Overlapped::Terminal` when `!public` or `head` is `Some`. | after input | not stated | no |
| `run_h2` | `"event_order"` | `[CITED] src/run_executor.rs:1570@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Polling `staged` returned `Overlapped::Withdrawn` for an ordinal already in `serial`. | no input at all | not stated | no |
| `run_h2` | `"event_order"` | `[CITED] src/run_executor.rs:1571@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Polling `staged` returned `Overlapped::Sealed`. | after input | not stated | no |
| `run_h2` | `stopped` (closes admission) | `[CITED] src/run_executor.rs:1576@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `stopped` is true or `next == steps.len()`. | before input | not stated | no |
| `run_h2` | `"event_order"` | `[CITED] src/run_executor.rs:1591@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Dispatched step returned `Overlapped::Staged` when `decision != Admit::Stage`. | during input | not stated | no |
| `run_h2` | `"event_order"` | `[CITED] src/run_executor.rs:1599@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Dispatched step returned `Overlapped::Pending` while `head` is `Some`. | after input | not stated | no |
| `run_h2` | `"event_order"` | `[CITED] src/run_executor.rs:1610@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Dispatched step returned `Overlapped::Terminal` when `!public` or `head` is `Some`. | after input | not stated | no |
| `run_h2` | `"event_order"` | `[CITED] src/run_executor.rs:1614@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Dispatched step returned `Overlapped::Withdrawn` for an ordinal already in `serial`. | no input at all | not stated | no |
| `run_h2` | `"event_order"` | `[CITED] src/run_executor.rs:1615@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Dispatched step returned `Overlapped::Sealed`. | after input | not stated | no |

## 2. Places that check the same thing twice (pairs of lines)

- `1179` and `1248`: both return `Admit::Wait("overlap_closed")` when `closed.is_some()` and the candidate step is not overlap-eligible while prior work is open (`admit` vs `h2_admit`).
- `1181` and `1250`: both return `Admit::Wait("overlap_barrier")` when `closed.is_none()` and the candidate step is serial or fails `overlap_shape` while prior work is open (`admit` vs `h2_admit`).
- `1187` and `1257`: both return `Admit::Wait("overlap_unanchored")` when an open predecessor has `anchored == false` (`admit` vs `h2_admit`).
- `1201` and `1260`: both return `Admit::Wait("overlap_barrier")` when `overlap_shape` returns `None` for an open predecessor step (`admit` vs `h2_admit`).
- `1208` and `1267`: both return `Admit::Wait("overlap_region")` when the candidate region box overlaps an open predecessor's region box (`admit` vs `h2_admit`).
- `1213` and `1270`: both return `Admit::Wait("overlap_point_gap")` when the candidate point is within `overlap::POINT_GAP` on both axes of an open predecessor's point (`admit` vs `h2_admit`).
- `1440` and `1576`: both stop admission on `if stopped || next == steps.len()` (`run` vs `run_h2`).
- `1485` and `1565` (and `1485` and `1610`): both enforce `public` and empty lane / `head.is_none()` with `"event_order"` on `Overlapped::Terminal`.
- `1489` and `1570` (and `1489` and `1614`, `1570` and `1614`): all enforce `serial.insert(...)` with `"event_order"` on `Overlapped::Withdrawn`.
- `1554` and `1599`: both call `require(head.is_none(), "event_order")?` on `Overlapped::Pending` (`run_h2` staged poll vs dispatch).
- `1565` and `1610`: both call `require(public && head.is_none(), "event_order")?` on `Overlapped::Terminal` (`run_h2` staged poll vs dispatch).
- `1571` and `1615`: both return `Err(Fault::refuse("event_order"))` on `Overlapped::Sealed` (`run_h2` staged poll vs dispatch).

## 3. Count and line range

- Row count: 48
- First line read: 826
- Last line read: 1637
