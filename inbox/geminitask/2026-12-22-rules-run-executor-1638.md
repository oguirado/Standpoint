---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: gt-p700420-20261222
key: rules-run-executor-1638
target: wiki
order: P700420
---

Static audit of `src/run_executor.rs` lines 1638 to 2361 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` from `bench/packets/RULES-042.md`.
Catalogs 60 refusal, input-stop/fence, and uncertain/unproved sites in code order, plus duplicate checks as line pairs.
No opinions, designs, or code changes are included.

## 1. Refusal, stop, and uncertain/unproved rules

All lines are `[CITED] src/run_executor.rs:<line>@4b468c5291efde39b51033d6cfc61c14c48cd03c`.

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `Lab::open` | `Ok(None)` | 1683 | `depth` is outside `overlap_depths()` range | before input | plan stays on the serial schedule without opt-in (comment, 1680–1681) | no |
| `Lab::open` | `Ok(None)` | 1686 | `overlap::Lane::arm(b)` returns `None` | before input | plan stays on the serial schedule without opt-in (comment, 1680–1681) | no |
| `Lab::open` | `Ok(None)` | 1690 | `ledger.admit_overlap(...)` returns `None`; calls `overlap::Lane::disarm(b)` | before input | plan stays on the serial schedule without opt-in (comment, 1680–1681) | no |
| `GuiExecutor::lab` | `"unsupported"` | 1720 | `self.lab` is `None` | no input at all | not stated | no |
| `GuiExecutor::barrier_failed` | `self.failed_barrier = true` / `self.fence()` | 1724 | barrier write failed; sets flag and fences executor | no input at all | not stated | no |
| `GuiExecutor::lane_dispatch` | `"invalid_step_index"` | 1744 | `index` is out of bounds for `self.journal.plan().steps` | before input | not stated | no |
| `GuiExecutor::lane_dispatch` | `"run_body_changed"` | 1747 | serialized `step` differs from admitted plan step | before input | not stated | no |
| `GuiExecutor::lane_dispatch` | `Overlapped::Withdrawn` | 1756 | `lab.stale` is true and `reground(window)` returns `Err` | before input | serial route grounds again and reports what it finds (comment, 1752–1753) | no |
| `GuiExecutor::lane_dispatch` | `Overlapped::Withdrawn` | 1770 | `self.prepare` does not return `Ok(Ready::Visual(..))` | before input | nothing journaled or sent; stale grounding is not a stop (comment, 1765) | no |
| `GuiExecutor::lane_dispatch` | `"unsupported_action"` | 1773 | `overlap_shape(step)` returns `None` | before input | not stated | no |
| `GuiExecutor::lane_dispatch` | `"unsupported"` | 1781 | `self.lab` is `None` | before input | not stated | no |
| `GuiExecutor::lane_dispatch` | `Overlapped::Withdrawn` | 1789 | `lab.lane.rejoin` fails or `lab.lane.closed()` is `Some` | before input | lane that lost ordered evidence takes no input; serial route runs step (comment, 1776–1777) | no |
| `GuiExecutor::lane_dispatch` | `self.barrier_failed(error)` | 1800 | `self.journal.begin` returns `Err` for head ordinal | before input | public record stays single-intent before input (comment, 1795–1796) | no |
| `GuiExecutor::lane_dispatch` | `self.barrier_failed(error)` | 1806 | `lab.record.intent` returns `Err` | before input | durable intent synced before motion (comment, 1730, 1796) | no |
| `GuiExecutor::lane_dispatch` | `"unsupported"` | 1811 | `self.lab` is `None` | before input | not stated | no |
| `GuiExecutor::lane_dispatch` | `reason` (from `lab.lane.closed()`) | 1834 | `lab.lane.closed()` is `Some` after `lab.lane.ground` | before input | no motion or press enters a closed window with paint outside open regions (comment, 1831–1833) | no |
| `GuiExecutor::lane_outcome` | `"unsupported"` | 1881 | `self.lab` is `None` | after input | not stated | no |
| `GuiExecutor::lane_outcome` | `r.dispatch_count = None` | 1888 | `b.uncertain` is already true | after input | not stated | no |
| `GuiExecutor::lane_outcome` | `b.uncertain = true` | 1900 | ACK fails `frame_id`, `control_epoch`, `events > 0`, or `native` check | after input | not stated | yes (`checked_xtest`) |
| `GuiExecutor::lane_outcome` | `"delivery_uncertain"` | 1927 | `sent` is `Ok` without `entry.receipt.ack == Some(true)` | after input | not stated | no |
| `GuiExecutor::lane_outcome` | `Overlapped::Withdrawn` / `"withdrawn"` | 1948 | `dispatch_count == Some(0)` and not head ordinal | no input at all | proved no-send recorded and left to serial route after drain (comment, 1930–1931) | no |
| `GuiExecutor::lane_outcome` | `self.barrier_failed(error)` | 1949 | `lab.record.withdraw` returns `Err` for proved no-send | no input at all | not stated | no |
| `GuiExecutor::lane_outcome` | `"delivery_uncertain"` | 1959 | `b.uncertain` or `entry.receipt.dispatch_count.is_none()`; calls `lab.lane.abandon` | after input | factual terminal for known refusal or possible delivery under fence (comment, 1952–1953) | no |
| `GuiExecutor::lane_stage` | `"invalid_step_index"` | 1990 | `index` is out of bounds for `self.journal.plan().steps` | before input | not stated | no |
| `GuiExecutor::lane_stage` | `"run_body_changed"` | 1993 | serialized `step` differs from admitted plan step | before input | not stated | no |
| `GuiExecutor::lane_stage` | `"unstaged"` / `Overlapped::Withdrawn` | 2010 | not single anchored predecessor, `sent.len() != 1`, `staged.is_some()`, or insufficient deadline room | before input | requires one anchored predecessor and room for full hover window (comment, 1997–1998) | no |
| `GuiExecutor::lane_stage` | `Overlapped::Withdrawn` | 2016 | `lab.stale` is true and `reground(window)` returns `Err` | before input | not stated | no |
| `GuiExecutor::lane_stage` | `Overlapped::Withdrawn` | 2029 | `self.prepare` does not return `Ok(Ready::Visual(..))` | before input | not stated | no |
| `GuiExecutor::lane_stage` | `"unsupported_action"` | 2032 | `overlap_shape(step)` returns `None` | before input | not stated | no |
| `GuiExecutor::lane_stage` | `Overlapped::Withdrawn` | 2039 | `lab.lane.closed()` is `Some` before journaling intent | before input | not stated | no |
| `GuiExecutor::lane_stage` | `self.barrier_failed(error)` | 2047 | `lab.record.intent` returns `Err` | before input | durable intent recorded before motion (comment, 2044–2045) | no |
| `GuiExecutor::lane_stage` | `"unsupported"` | 2052 | `self.lab` is `None` | before input | not stated | no |
| `GuiExecutor::lane_stage` | `reason` (from `lab.lane.closed()`) | 2071 | `lab.lane.closed()` is `Some` after `lab.lane.ground` | before input | not stated | no |
| `GuiExecutor::lane_stage` | `window.check()?` | 2089 | motion returned `h2::STAGED` and window check fails | during input | move is staged only in a window that outlived its motion (comment, 2087) | no |
| `GuiExecutor::lane_stage` | `lab.lane.moved(Instant::now())` | 2130 | staging did not record move but `record["motion"] == true` | during input | prevents prior application replies from closing open proof if pointer moved (comment, 2127–2129) | no |
| `GuiExecutor::retire_staged` | `"event_order"` | 2143 | `lab.staged` is `None` when retiring staged move | after input | not stated | no |
| `GuiExecutor::retire_staged` | `Overlapped::Withdrawn` / `"withdrawn"` | 2155 | retires staged move unsent with `motion: true` | after input | move is dropped and can ground nothing afterwards (comment, 2138–2139) | no |
| `GuiExecutor::retire_staged` | `self.barrier_failed(error)` | 2156 | `lab.record.withdraw` returns `Err` | after input | not stated | no |
| `GuiExecutor::staged_stop` | `"event_order"` | 2165 | `lab.sent` is not empty or `lab.stopped` is true | before input | not stated | no |
| `GuiExecutor::staged_stop` | `"event_order"` | 2167 | `lab.staged` is `None` | before input | not stated | no |
| `GuiExecutor::staged_stop` | `self.barrier_failed(error)` | 2175 | `self.journal.begin` returns `Err` for staged ordinal | before input | not stated | no |
| `GuiExecutor::lane_press` | `"invalid_step_index"` | 2205 | `lab.staged` is `None` | before input | not stated | no |
| `GuiExecutor::lane_press` | `reason` (from `lab.lane.closed()`) | 2217 | `lab.lane.closed()` is `Some`; calls `retire_staged` | before input | not stated | no |
| `GuiExecutor::lane_press` | `"deadline"` | 2219 | `Instant::now() >= end \|\| window.deadline() > end`; calls `retire_staged` | before input | enforces original deadline, never a later window's (comment, 2213) | no |
| `GuiExecutor::lane_press` | `"predecessor_unproved"` | 2221 | `!waiting && lab.stopped`; calls `retire_staged` | before input | not stated | no |
| `GuiExecutor::lane_press` | `"invalid_step_index"` | 2236 | `index` is out of bounds for `self.journal.plan().steps` | before input | not stated | no |
| `GuiExecutor::lane_press` | `"run_body_changed"` | 2239 | serialized `step` differs from admitted plan step | before input | not stated | no |
| `GuiExecutor::lane_press` | `"stale_frame"` | 2246 | `reground(window)` returns `Err`; calls `retire_staged` | before input | fresh observation and grant after predecessor terminal (comment, 2242–2243) | no |
| `GuiExecutor::lane_press` | `"unsupported_action"` | 2254 | `self.prepare` returns `Ok` variant other than `Ready::Visual` | before input | not stated | no |
| `GuiExecutor::lane_press` | `reason(&fault)` | 2257 | `self.prepare` returns `Err(fault)`; calls `retire_staged` | before input | not stated | no |
| `GuiExecutor::lane_press` | `"unsupported"` | 2263 | `self.lab` is `None` | before input | not stated | no |
| `GuiExecutor::lane_press` | `reason` (from `lab.lane.closed()`) | 2270 | `lab.lane.closed()` is `Some` after `lab.lane.rejoin` | before input | not stated | no |
| `GuiExecutor::lane_press` | `"event_order"` | 2275 | `lab.staged` is `None` inside check closure | before input | not stated | no |
| `GuiExecutor::lane_press` | `"stale_frame"` | 2280 | `b.control != epoch` or `(b.geometry, b.control) != held.issued` | before input | not stated | no |
| `GuiExecutor::lane_press` | `"input_state_changed"` | 2286 | pointer not on `same_screen` or moved from `held.point` | before input | ensures pointer still rests where recorded move left it (comment, 2282) | yes (`x11::root`) |
| `GuiExecutor::lane_press` | `overlap::UNQUALIFIED` | 2291 | cropped raster region differs from `held.baseline` | before input | checks erratum 2 against baseline bound before motion (comment, 2194) | no |
| `GuiExecutor::lane_press` | `reason` (from `lab.lane.closed()`) or `window.check()` | 2295 | `lab.lane.closed()` is `Some` after `lab.lane.ground`, or window check fails | before input | not stated | no |
| `GuiExecutor::lane_press` | `self.barrier_failed(error)` | 2307 | `self.journal.begin` returns `Err` for resumed ordinal | before input | not stated | no |
| `GuiExecutor::lane_press` | `"unsupported"` | 2312 | `self.lab` is `None` | before input | not stated | no |
| `GuiExecutor::lane_press` | `"event_order"` | 2317 | `lab.staged.take()` is `None` | before input | not stated | no |
| `GuiExecutor::seal_written` | `self.barrier_failed(error)` | 2358 | `lab.record.terminal` returns `Err` | after input | not stated | no |

## 2. Duplicate checks (pairs of lines)

- `self.lab` is `None` (`"unsupported"`): `(1720, 1781)`, `(1720, 1811)`, `(1720, 1881)`, `(1720, 2052)`, `(1720, 2263)`, `(1720, 2312)`, `(1781, 1811)`, `(2263, 2312)`.
- `lab.staged` is `None` in `lane_press`: `(2205, 2275)`, `(2205, 2317)`, `(2275, 2317)`.
- `lab.lane.closed()` within the same function: `(1789, 1834)` in `lane_dispatch`; `(2039, 2071)` in `lane_stage`; `(2217, 2270)`, `(2217, 2295)`, `(2270, 2295)` in `lane_press`.
- Plan step index bounds (`"invalid_step_index"`): `(1744, 1990)`, `(1744, 2236)`, `(1990, 2236)`.
- Plan step body equality (`"run_body_changed"`): `(1747, 1993)`, `(1747, 2239)`, `(1993, 2239)`.
- `b.uncertain` in `lane_outcome`: `(1888, 1959)`.

## 3. Count and range

- Rows: 61
- First line read: 1638
- Last line read: 2361
