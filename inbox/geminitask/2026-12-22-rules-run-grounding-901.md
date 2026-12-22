---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: gt-20261222-1951-p700380
key: rules-run-grounding-901
target: wiki
order: P700380
---

Static audit of `src/run_grounding.rs`, lines 901–1747, at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (from `bench/packets/RULES-038.md`).

TL;DR: 63 sites refuse, stop accepting input, or mark something uncertain/unproved across lines 901–1747.
- Includes both production code and `#[cfg(test)]` lane helpers (`reground`, `dispatch_visual`, `overlapped_commit`).
- Reason literals are copied verbatim; `"relation_unproved"` is stored in `const ABSENT` at line 1670.
- 11 repeated-check groups appear as pairs (or triples) of lines below.
- First line read: 901; last line read: 1747.

## 1. Complete table

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `check_text_guard` | `"outside_frame"` | [CITED] src/run_grounding.rs:903@4b468c5291efde39b51033d6cfc61c14c48cd03c | `live.area` does not contain `cell`, or `cell` does not contain `region`. | no input at all | not stated | no |
| `check_text_guard` | `"stale_region"` | [CITED] src/run_grounding.rs:918@4b468c5291efde39b51033d6cfc61c14c48cd03c | Expected and live RGB row bytes differ outside `region` inside `cell`. | no input at all | not stated | no |
| `Scope::read` | `"stale_frame"` | [CITED] src/run_grounding.rs:941@4b468c5291efde39b51033d6cfc61c14c48cd03c | Owned browser has no publication matching frame `id`. | before input | not stated | yes (`owned_browser`) |
| `Scope::read` | `"rotated_document"` | [CITED] src/run_grounding.rs:944@4b468c5291efde39b51033d6cfc61c14c48cd03c | Browser publication `world_revision` differs from live `owned_world_revision()`. | before input | not stated | yes (`owned_browser`) |
| `Scope::read` | `"stale_browser_target"` | [CITED] src/run_grounding.rs:948@4b468c5291efde39b51033d6cfc61c14c48cd03c | Browser publication has a dialog or document is not handoff-eligible. | before input | not stated | yes (`owned_browser`) |
| `Scope::check` | `"stale_geometry"` | [CITED] src/run_grounding.rs:963@4b468c5291efde39b51033d6cfc61c14c48cd03c | Live `drawable` differs from saved `self.drawable`. | before input | not stated | no |
| `Scope::check` | `"stale_focus"` | [CITED] src/run_grounding.rs:964@4b468c5291efde39b51033d6cfc61c14c48cd03c | Live `focus` or `program` focus differs from saved values. | before input | not stated | no |
| `Scope::check` | `"rotated_document"` | [CITED] src/run_grounding.rs:968@4b468c5291efde39b51033d6cfc61c14c48cd03c | Live `document` differs from saved `self.document`. | before input | not stated | yes (`owned_browser`) |
| `publication` | `"delivery_uncertain"` | [CITED] src/run_grounding.rs:976@4b468c5291efde39b51033d6cfc61c14c48cd03c | `b.uncertain` is true. | before input | not stated | no |
| `publication` | `"stale_target"` | [CITED] src/run_grounding.rs:977@4b468c5291efde39b51033d6cfc61c14c48cd03c | Binding unowned, retired, has activation/profile/provider, or lacks program and owned browser. | before input | not stated | yes (`owned_browser`) |
| `publication` | `"stale_frame"` | [CITED] src/run_grounding.rs:990@4b468c5291efde39b51033d6cfc61c14c48cd03c | Binding has no `visual` or no `visual.publication`. | before input | not stated | no |
| `publication` | `"stale_frame"` | [CITED] src/run_grounding.rs:992@4b468c5291efde39b51033d6cfc61c14c48cd03c | Credits, grant, frame id, sequence, epochs, window metadata mismatch, or `guest.is_some()`. | before input | not stated | no |
| `Grounding::live` | `"stale_frame"` | [CITED] src/run_grounding.rs:1079@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.held` is `None`. | before input | not stated | no |
| `Grounding::live` | `"stale_frame"` | [CITED] src/run_grounding.rs:1083@4b468c5291efde39b51033d6cfc61c14c48cd03c | Session, host, geometry/control epoch, depth/bpp/stride, frame id, or sequence mismatch. | before input | not stated | no |
| `Grounding::visual_live` | `"stale_frame"` | [CITED] src/run_grounding.rs:1103@4b468c5291efde39b51033d6cfc61c14c48cd03c | Owned browser has no publication matching current `frame_id`. | before input | not stated | yes (`owned_browser`) |
| `Grounding::visual_live` | `"stale_browser_target"` | [CITED] src/run_grounding.rs:1104@4b468c5291efde39b51033d6cfc61c14c48cd03c | Owned browser publication `popups` is not empty. | before input | not stated | yes (`owned_browser`) |
| `Grounding::capture` | `"delivery_uncertain"` | [CITED] src/run_grounding.rs:1122@4b468c5291efde39b51033d6cfc61c14c48cd03c | `b.uncertain` is true. | before input | not stated | no |
| `Grounding::capture` | `"stale_frame"` | [CITED] src/run_grounding.rs:1127@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.original` is `None`. | before input | not stated | no |
| `Grounding::capture` | `"invalid_frame"` | [CITED] src/run_grounding.rs:1136@4b468c5291efde39b51033d6cfc61c14c48cd03c | Captured metadata `frame_id` is missing or not a string. | before input | not stated | no |
| `Grounding::capture` | `"stale_frame"` | [CITED] src/run_grounding.rs:1139@4b468c5291efde39b51033d6cfc61c14c48cd03c | Captured frame id equals `self.last.0` or sequence is not newer. | before input | not stated | no |
| `Grounding::start` | `"run_stopped"` | [CITED] src/run_grounding.rs:1148@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.ready` is false when taken. | before input | not stated | no |
| `Grounding::start` | `"stale_frame"` | [CITED] src/run_grounding.rs:1155@4b468c5291efde39b51033d6cfc61c14c48cd03c | Initial frame sequence or control epoch differs from `self.last.1` or `self.control`. | before input | not stated | no |
| `Grounding::begin` | `"invalid_frame"` | [CITED] src/run_grounding.rs:1188@4b468c5291efde39b51033d6cfc61c14c48cd03c | `frame::digest(pixels)` differs from `f.sha256`. | before input | not stated | no |
| `Grounding::visual` | `self.ready = false` | [CITED] src/run_grounding.rs:1232@4b468c5291efde39b51033d6cfc61c14c48cd03c | `resolve_visual` or window check returns `Err`. | before input | not stated | no |
| `Grounding::resolve_visual` | `"run_stopped"` | [CITED] src/run_grounding.rs:1244@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.ready` is false. | before input | not stated | no |
| `Grounding::resolve_visual` | `"invalid_input_step"` | [CITED] src/run_grounding.rs:1247@4b468c5291efde39b51033d6cfc61c14c48cd03c | `step.target` is missing or `step.expect` is not `Expect::Region`. | before input | not stated | no |
| `Grounding::resolve_visual` | `"outside_frame"` | [CITED] src/run_grounding.rs:1254@4b468c5291efde39b51033d6cfc61c14c48cd03c | Expected `effect` box is not contained in frame `area`. | before input | not stated | no |
| `Grounding::resolve_visual` | `"outside_frame"` | [CITED] src/run_grounding.rs:1257@4b468c5291efde39b51033d6cfc61c14c48cd03c | `Locator::Point` coordinates are not strictly inside `area`. | before input | not stated | no |
| `Grounding::resolve_visual` | `"invalid_match"` | [CITED] src/run_grounding.rs:1267@4b468c5291efde39b51033d6cfc61c14c48cd03c | `Locator::Match` has `await_ms > step.timeout_ms`. | before input | not stated | no |
| `Grounding::resolve_visual` | `"unsupported_target"` | [CITED] src/run_grounding.rs:1276@4b468c5291efde39b51033d6cfc61c14c48cd03c | `step.target` is neither `Locator::Point` nor `Locator::Match`. | before input | not stated | no |
| `Grounding::await_match` | `"match_timeout"` | [CITED] src/run_grounding.rs:1355@4b468c5291efde39b51033d6cfc61c14c48cd03c | Current time is not before `cutoff`. | before input | not stated | no |
| `Grounding::await_match` | `"match_timeout"` | [CITED] src/run_grounding.rs:1363@4b468c5291efde39b51033d6cfc61c14c48cd03c | Remaining duration until `cutoff` is zero. | before input | not stated | no |
| `Grounding::await_match` | `"match_timeout"` | [CITED] src/run_grounding.rs:1366@4b468c5291efde39b51033d6cfc61c14c48cd03c | Current time is not before `cutoff` after sleep. | before input | not stated | no |
| `Grounding::execute_visual` | `"stale_record"` | [CITED] src/run_grounding.rs:1384@4b468c5291efde39b51033d6cfc61c14c48cd03c | `dispatch_count != 0`, or `effect`/`ack` is not null. | before input | not stated | no |
| `Grounding::execute_visual` | `"stale_target"` | [CITED] src/run_grounding.rs:1392@4b468c5291efde39b51033d6cfc61c14c48cd03c | `binding.visual` is missing or its `run` differs from `p.run`. | before input | not stated | no |
| `Grounding::execute_visual` | `"stale_frame"` | [CITED] src/run_grounding.rs:1400@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.binding.visual.take()` returns `None`. | before input | not stated | no |
| `Grounding::execute_visual` | `"region_change_unproved"` | [CITED] src/run_grounding.rs:1408@4b468c5291efde39b51033d6cfc61c14c48cd03c | `dispatch_count != 1`, `region_changed != true`, or `status == "unproved"`. | after input | not stated | no |
| `Grounding::execute_visual` | `"unjoined_effect"` | [CITED] src/run_grounding.rs:1417@4b468c5291efde39b51033d6cfc61c14c48cd03c | `effect["after_region_frame_id"]` is missing or not a string. | after input | not stated | no |
| `Grounding::execute_visual` | `"stale_frame"` | [CITED] src/run_grounding.rs:1423@4b468c5291efde39b51033d6cfc61c14c48cd03c | `binding.visual` has no `publication`. | after input | not stated | no |
| `Grounding::execute_visual` | `"unjoined_effect"` | [CITED] src/run_grounding.rs:1425@4b468c5291efde39b51033d6cfc61c14c48cd03c | Frames and ACK not joined, or `anchor` equals `before`/`mature`. | after input | not stated | no |
| `Grounding::execute_visual` | `"unjoined_effect"` | [CITED] src/run_grounding.rs:1440@4b468c5291efde39b51033d6cfc61c14c48cd03c | `effect["perimeter_sha256"]` differs from live padded perimeter hash. | after input | not stated | no |
| `Grounding::execute_visual` | `"unjoined_effect"` | [CITED] src/run_grounding.rs:1450@4b468c5291efde39b51033d6cfc61c14c48cd03c | Final frame matches `anchor`/`pin.frame`, fails `confirms`, or region differs. | after input | not stated | no |
| `Grounding::committed` | `"run_stopped"` | [CITED] src/run_grounding.rs:1483@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.pending` is `None`. | after input | not stated | no |
| `Grounding::committed` | `"receipt_mismatch"` | [CITED] src/run_grounding.rs:1493@4b468c5291efde39b51033d6cfc61c14c48cd03c | Receipt status, index, plan/policy, proposal, digests, epochs, sequences, or deadline mismatch. | after input | not stated | no |
| `Grounding::committed` | `"invalid_step_index"` | [CITED] src/run_grounding.rs:1520@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.index.checked_add(1)` overflows `u8`. | after input | not stated | no |
| `Grounding::committed` | `self.ready = false` | [CITED] src/run_grounding.rs:1525@4b468c5291efde39b51033d6cfc61c14c48cd03c | Any check inside `committed` returns `Err`. | after input | A failure cannot re-issue either the input frame or the pending final publication. | no |
| `Grounding::reground` | `self.ready = false` | [CITED] src/run_grounding.rs:1551@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.capture(window)` returns `Err` (test-only lane helper). | before input | not stated | no |
| `Grounding::dispatch_visual` | `"stale_record"` | [CITED] src/run_grounding.rs:1577@4b468c5291efde39b51033d6cfc61c14c48cd03c | `dispatch_count != 0`, or `effect`/`ack` is not null (test-only). | before input | not stated | no |
| `Grounding::dispatch_visual` | `"stale_target"` | [CITED] src/run_grounding.rs:1585@4b468c5291efde39b51033d6cfc61c14c48cd03c | `binding.visual` is missing or its `run` differs from `p.run` (test-only). | before input | not stated | no |
| `Grounding::dispatch_visual` | `"stale_frame"` | [CITED] src/run_grounding.rs:1593@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.binding.visual.take()` returns `None` (test-only). | before input | not stated | no |
| `Grounding::dispatch_visual` | `"unjoined_effect"` | [CITED] src/run_grounding.rs:1605@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.binding.dead.overlap.take()` returns `None` (test-only). | after input | not stated | no |
| `Grounding::dispatch_visual` | `"unjoined_effect"` | [CITED] src/run_grounding.rs:1609@4b468c5291efde39b51033d6cfc61c14c48cd03c | `detached.sent` is `None` (test-only). | after input | not stated | no |
| `Grounding::dispatch_visual` | `"unjoined_effect"` | [CITED] src/run_grounding.rs:1610@4b468c5291efde39b51033d6cfc61c14c48cd03c | `record["dispatch_count"] != 1` (test-only). | after input | not stated | no |
| `Grounding::dispatch_visual` | `self.ready = false` | [CITED] src/run_grounding.rs:1616@4b468c5291efde39b51033d6cfc61c14c48cd03c | Always runs after dispatch attempt (test-only). | after input | Whether this publication was spent or refused, it grounds nothing else. | no |
| `Grounding::overlapped_commit` | `"invalid_step_index"` | [CITED] src/run_grounding.rs:1628@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.index.checked_add(1)` overflows `u8` (test-only). | after input | not stated | no |
| `unique` | `missing` (caller-supplied) | [CITED] src/run_grounding.rs:1658@4b468c5291efde39b51033d6cfc61c14c48cd03c | Iterator `rows` is empty. | no input at all | not stated | no |
| `unique` | `"ambiguous_target"` | [CITED] src/run_grounding.rs:1659@4b468c5291efde39b51033d6cfc61c14c48cd03c | Iterator `rows` yields more than one item. | no input at all | not stated | no |
| `ax_relation` | `"ax_app_changed"` | [CITED] src/run_grounding.rs:1692@4b468c5291efde39b51033d6cfc61c14c48cd03c | AT-SPI edge `application` differs from `walk.application`. | no input at all | AT-SPI relations are scoped to one complete, authenticated walk. | yes (AT-SPI) |
| `ax_relation` | `"relation_unproved"` (`ABSENT`) | [CITED] src/run_grounding.rs:1703@4b468c5291efde39b51033d6cfc61c14c48cd03c | `FocusSuccessor` has `transition` equal to `None`. | no input at all | not stated | yes (AT-SPI) |
| `ax_relation` | `"relation_unproved"` (`ABSENT`) | [CITED] src/run_grounding.rs:1705@4b468c5291efde39b51033d6cfc61c14c48cd03c | `before.focus` or `walk.focus` does not have exactly one element. | no input at all | not stated | yes (AT-SPI) |
| `ax_relation` | `"relation_unproved"` (`ABSENT`) | [CITED] src/run_grounding.rs:1707@4b468c5291efde39b51033d6cfc61c14c48cd03c | Windows differ, focus did not leave source, or anchor parent changed. | no input at all | not stated | yes (AT-SPI) |
| `ax_relation` | `"relation_unproved"` (`ABSENT`) | [CITED] src/run_grounding.rs:1722@4b468c5291efde39b51033d6cfc61c14c48cd03c | Candidate `child` missing from `after` walk or parent changed. | no input at all | not stated | yes (AT-SPI) |
| `ax_relation` | `"relation_unproved"` (`ABSENT`) | [CITED] src/run_grounding.rs:1731@4b468c5291efde39b51033d6cfc61c14c48cd03c | Resolved `candidate.object` equals `source.object`. | no input at all | not stated | yes (AT-SPI) |

Note: `ax_relation` also passes `ABSENT` (`"relation_unproved"`, defined at line 1670) as the `missing` argument to `unique` at lines 1682, 1699, 1700, and 1721.

## 2. Places that check the same thing twice

- `(976, 1122)`: `b.uncertain` (`"delivery_uncertain"`).
- `(941, 1103)`: owned browser `publication` matching current frame id (`"stale_frame"`).
- `(990, 1423)`: `binding.visual` has `publication` (`"stale_frame"`).
- `(1083, 1155)`: `sequence == self.last.1` and `control_epoch == self.control` (`"stale_frame"`).
- `(1148, 1244)`: `self.ready` is true (`"run_stopped"`).
- `(1355, 1363)` and `(1363, 1366)`: remaining time before `cutoff` (`"match_timeout"`).
- `(1384, 1577)`: `record["dispatch_count"] == 0 && record["effect"].is_null() && record["ack"].is_null()` (`"stale_record"`).
- `(1392, 1585)`: `self.binding.visual.as_ref().is_some_and(|v| v.run == p.run)` (`"stale_target"`).
- `(1400, 1593)`: `self.binding.visual.take()` is `Some` (`"stale_frame"`).
- `(1408, 1610)`: `record["dispatch_count"] == 1`.
- `(1520, 1628)`: `self.index.checked_add(1)` overflow (`"invalid_step_index"`).

## 3. Count and range

- **Row count:** 63
- **First line read:** 901
- **Last line read:** 1747
