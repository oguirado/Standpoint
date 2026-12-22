---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: gt-20261222-p700430-f7c2
key: rules-run-executor-2362
target: wiki
order: P700430
---

# Rules that refuse, stop input, or mark uncertain/unproved — `src/run_executor.rs` lines 2362–3126

TL;DR: Static audit of `src/run_executor.rs` lines 2362–3126 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c`. Found 38 places that refuse, stop accepting input, or mark a result uncertain or unproved. Most are post-input proof/uncertainty guards and repeated checks on `self.lab`, `b.uncertain`, `r.ack`, `dispatch_count`, epoch, `wait_until`, and `current(b)`. Only one row names backend implementations (`checked_xtest`, `checked_cdp`).

## 1. Places that refuse, stop input, or mark uncertain or unproved

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `seal` | `Fault::refuse("unsupported")` | `[CITED] src/run_executor.rs:2366@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.lab` is `None` when sealing a lane ordinal | after input | not stated | no |
| `seal` | `stop(r, &Fault::refuse("delivery_uncertain"), true)` | `[CITED] src/run_executor.rs:2419@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Verdict is `Settled`, but `b.uncertain` is true | after input | not stated | no |
| `seal` | `stop(r, &Fault::refuse(why), b.uncertain)` | `[CITED] src/run_executor.rs:2423@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Verdict is `overlap::Verdict::Unproved(why)` | after input | not stated | no |
| `seal` | `Fault::refuse("event_order")` | `[CITED] src/run_executor.rs:2425@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Verdict passed to `seal` is `overlap::Verdict::Open` | after input | not stated | no |
| `publish` | `Fault::refuse("unsupported")` | `[CITED] src/run_executor.rs:2440@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.lab` is `None` when publishing the front ordinal | after input | not stated | no |
| `publish` | `"event_order"` | `[CITED] src/run_executor.rs:2441@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Front entry in `lab.sent` is missing or not sealed | after input | not stated | no |
| `publish` | `self.barrier_failed(error)` | `[CITED] src/run_executor.rs:2478@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `journal.begin` or `journal.finish` returns an error | after input | not stated | no |
| `publish` | `lab.stopped = !success` | `[CITED] src/run_executor.rs:2481@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Published receipt status is not `Settled` | after input | comment: beyond a stop the public reply cannot carry it; the Lab record does | no |
| `publish` | `self.fence()` (when `receipt.status == InputUncertain`) | `[CITED] src/run_executor.rs:2497@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Published receipt status equals `InputUncertain` | after input | not stated | no |
| `lane_poll` | `Fault::refuse("unsupported")` | `[CITED] src/run_executor.rs:2509@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.lab` is `None` when polling a lane ordinal | after input | not stated | no |
| `lane_poll` | `Fault::refuse("invalid_step_index")` | `[CITED] src/run_executor.rs:2514@4b468c5291efde39b51033d6cfc61c14c48cd03c` | No entry in `lab.sent` has `s.index == index` | after input | not stated | no |
| `lane_poll` | `lab.lane.abandon("delivery_uncertain")` | `[CITED] src/run_executor.rs:2554@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `b.uncertain` is true while polling an unsealed ordinal | after input | not stated | no |
| `lane_serial` | `"overlap_barrier"` | `[CITED] src/run_executor.rs:2589@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `lab.sent` is not empty before the serial route | before input | comment: ordinary guarded serial route runs on fresh grounding after a complete drain | no |
| `lane_serial` | `self.stop.get_or_insert(error)` | `[CITED] src/run_executor.rs:2594@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `lab.stale` is true and `grounding.reground(window)` errors | before input | not stated | no |
| `lane_serial` | `lab.stopped = !matches!(receipt.status, Settled \| Passed)` | `[CITED] src/run_executor.rs:2602@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serial receipt status is neither `Settled` nor `Passed` | after input | not stated | no |
| `abort_lane` | `self.lab()?.lane.abandon(why)` (`"cancelled"`, `"disconnected"`, `"deadline"`, `"takeover"`, `"closed"`, `"input_uncertain"`, `"run_stopped"`) | `[CITED] src/run_executor.rs:2625@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Scheduler lost its writer and aborts lane with `fault` | after input | comment: every lane ordinal already sent still gets its own terminal | no |
| `abort_lane` | `self.retire_staged(why)` | `[CITED] src/run_executor.rs:2640@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `lab.staged` is `Some` and `lab.stopped` is true | before input | comment: staged move never pressed; beyond a public stop the Lab record carries it | no |
| `abort_lane` | `self.staged_stop(fault)` | `[CITED] src/run_executor.rs:2642@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `lab.staged` is `Some` and `lab.stopped` is false | before input | comment: staged move never pressed; otherwise it is the next public ordinal | no |
| `visual_proposal` | `Fault::refuse("unsupported_action")` | `[CITED] src/run_executor.rs:2726@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Action is not `ClickAt`, `RightClick`, `Scroll`, `Type`, or `Key` | before input | not stated | no |
| `Attempt::perform` | `Fault::refuse("invalid_read_step")` | `[CITED] src/run_executor.rs:2771@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `Ready::Region` step has `wait_until` equal to `None` | no input at all | not stated | no |
| `Attempt::perform` | `Fault::refuse("invalid_anchor")` | `[CITED] src/run_executor.rs:2775@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `page_wait(step)` ID is not a `Subject::Container` in `subjects` | no input at all | not stated | no |
| `Attempt::perform` | `Fault::refuse("delivery_uncertain")` (`#[cfg(test)]`) | `[CITED] src/run_executor.rs:2861@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Click with 2 events or non-null `rest` ACK lacks valid H0 rest witness | after input | comment: count alone never proves absence of a motion; known delivery only when witness joins proposal | no |
| `Attempt::perform` | `Fault::refuse("delivery_uncertain")` | `[CITED] src/run_executor.rs:2881@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Visual ACK fails frame, epoch, `events > 0`, or native backend check | after input | not stated | yes (`checked_xtest`, `checked_cdp`) |
| `Attempt::perform` | `record["status"] == "unproved" && record["reason"] == "region_change_unproved"` (`#[cfg(test)]`) | `[CITED] src/run_executor.rs:2888@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Record reports `unproved` with reason `region_change_unproved` in test build | after input | not stated | no |
| `Attempt::perform` | `"unjoined_effect"` | `[CITED] src/run_executor.rs:2895@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `r.ack` is not `Some(true)` or `effect["region_changed"]` is not `true` | after input | not stated | no |
| `Attempt::perform` | `Fault::refuse("unjoined_effect")` | `[CITED] src/run_executor.rs:2899@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `record["settle_end_mono_ns"]` is missing or not a `u64` | after input | not stated | no |
| `Attempt::perform` | `"stale_target"` | `[CITED] src/run_executor.rs:2914@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Semantic guard target `id` differs from `current` inside `execute_semantic` | before input | not stated | no |
| `Attempt::perform` | `Fault::refuse("invalid_read_step")` | `[CITED] src/run_executor.rs:2920@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `Ready::Semantic` read step has `wait_until` equal to `None` | no input at all | not stated | no |
| `Attempt::perform` | `Fault::refuse("unjoined_effect")` | `[CITED] src/run_executor.rs:2965@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `execute_semantic` returned `Ok` while feedback was `Feedback::Navigation` | after input | comment: refuses to transfer any target across a document change; only declared acknowledged navigation takes a new observation | no |
| `Attempt::perform` | `Fault::refuse("unjoined_effect")` | `[CITED] src/run_executor.rs:2988@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-read semantic feedback is neither `Stable` nor `JoinedSince` | after input | not stated | no |
| `Attempt::perform` | `"visible_effect_unproved"` | `[CITED] src/run_executor.rs:2990@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-read semantic action has `trace.visible_sha256` equal to `None` | after input | not stated | no |
| `Attempt::perform` | `"delivery_uncertain"` | `[CITED] src/run_executor.rs:3001@4b468c5291efde39b51033d6cfc61c14c48cd03c` | After refresh, `b.uncertain` is true or `b.activation` is `Some` | after input | not stated | no |
| `Attempt::perform` | `"unjoined_effect"` | `[CITED] src/run_executor.rs:3011@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-read step lacks single dispatch, ACK, next epoch, newer sequence, or new frame | after input | not stated | no |
| `Attempt::perform` | `r.wait_outcome = Some("unmet".into())` (`"wait_unmet"` \| `"assertion_failed"`) | `[CITED] src/run_executor.rs:3064@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Post-input `wait_until` fails with `wait_unmet` or `assertion_failed` | after input | not stated | no |
| `Attempt::perform` | `"stale_frame"` | `[CITED] src/run_executor.rs:3074@4b468c5291efde39b51033d6cfc61c14c48cd03c` | After final refresh, current frame ID differs from `trace.successor_id` | after input | not stated | no |
| `current` | `Fault::refuse("stale_frame")` | `[CITED] src/run_executor.rs:3090@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `b.visual` or its `publication` is `None` | after input | not stated | no |
| `current` | `"stale_frame"` | `[CITED] src/run_executor.rs:3102@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding is retired, uncertain, unowned, missing credit/grant, or mismatched with frame epochs | after input | not stated | no |
| `rect` | `Fault::refuse("outside_frame")` | `[CITED] src/run_executor.rs:3108@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Any of `r.x`, `r.y`, `r.w`, `r.h` fails `u16::try_from` | no input at all | not stated | no |

## 2. Places that check the same thing twice (pairs of lines)

- `(2366, 2440)`, `(2366, 2509)`, `(2440, 2509)`: `self.lab.as_deref_mut().ok_or_else(|| Fault::refuse("unsupported"))` in `seal`, `publish`, and `lane_poll`.
- `(2419, 2554)`: `b.uncertain` triggers `"delivery_uncertain"` in `seal` (via guard at line 2384) and `lab.lane.abandon("delivery_uncertain")` in `lane_poll` (line 2553).
- `(2425, 2441)`: `"event_order"` checked in both `seal` (rejecting `Verdict::Open`) and `publish` (requiring front `lab.sent` entry to be sealed).
- `(2481, 2602)`: `lab.stopped` updated from receipt status in both `publish` (`!= Settled`) and `lane_serial` (`!matches!(..., Settled | Passed)`).
- `(2771, 2920)`: `step.wait_until.as_ref().ok_or_else(|| Fault::refuse("invalid_read_step"))` in both `Ready::Region` and `Ready::Semantic` read paths.
- `(2866, 3006)`: `dispatch_count == 1` checked in `Ready::Visual` (`record["dispatch_count"] == 1`, setting `r.dispatch_count = Some(1)`) and again in the shared post-match check (`r.dispatch_count == Some(1)`).
- `(2870, 3008)`: `r.epoch[0].checked_add(1)` checked against `ack["control_epoch"]` in `Ready::Visual` and again against `frame.control_epoch` in the shared post-match check.
- `(2881, 3001)`: `b.uncertain` set and refused as `"delivery_uncertain"` in `Ready::Visual` (lines 2880–2881), then checked again as `!b.uncertain` in the shared post-match check (line 3001).
- `(2894, 3007)`: `r.ack == Some(true)` required in `Ready::Visual` (`"unjoined_effect"`) and again in the shared post-match check (`"unjoined_effect"`).
- `(3001, 3094)`: `!b.uncertain` checked at line 3001 (`"delivery_uncertain"`) and immediately again inside `current(b)` called at line 3002 (`"stale_frame"` at line 3094).
- `(3002, 3073)`: `current(b)` called after the first `b.refresh()` (line 3002) and again after the final `b.refresh()` (line 3073), along with `b.holder.ai()?` at line 2999 and inside `current` at line 3085.

## 3. Count and line range

- Row count: 38
- First line read: 2362
- Last line read: 3126
- Source: `src/run_executor.rs` at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (packet `bench/packets/RULES-043.md`)
