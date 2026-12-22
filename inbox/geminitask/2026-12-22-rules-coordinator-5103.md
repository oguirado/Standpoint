---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: gt-20261222-2213-p700560
key: rules-coordinator-5103
target: wiki
order: P700560
---

Static audit of every refusal, input-stopping gate, and uncertain/unproved state assignment in `standpoint/coordinator.py` lines 5103 to 5694 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c`.

## 1. Table of rules

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `SessionActor.replay_status` | `False` | `[CITED] standpoint/coordinator.py:5110@4b468c5291efde39b51033d6cfc61c14c48cd03c` | State is `AGENT` or `INPUT_UNCERTAIN` and fence flag mismatches or session is not live. | no input at all | not stated | no |
| `SessionActor.replay_status` | `self._retire_observation()` | `[CITED] standpoint/coordinator.py:5116@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `view_request` matches current observation id and observation is no longer current. | no input at all | "A stale optional view does not invalidate the original effect or its live session lease. Never retire a newer request's frame." | no |
| `SessionActor.replay_status` | `False` / `self._retire_observation()` | `[CITED] standpoint/coordinator.py:5120@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `observation` is true and current observation is missing or no longer current. | no input at all | not stated | no |
| `SessionActor.replay_status` | `False` / `self._retire_observation()` | `[CITED] standpoint/coordinator.py:5126@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Fenced observation replay fails because `self._status()` raises `ValueError` or `OSError`. | no input at all | not stated | no |
| `SessionActor.replay_status` | `False` / `self._retire_observation()` | `[CITED] standpoint/coordinator.py:5131@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Fenced observation replay has non-AI unfenced holder or mismatched `control_epoch`. | no input at all | not stated | no |
| `SessionActor.replay_status` | `False` | `[CITED] standpoint/coordinator.py:5136@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Fallback human-holder check raises `ValueError` or `OSError`. | no input at all | not stated | no |
| `_ReceiverActor._status` | `"receiver unavailable"` | `[CITED] standpoint/coordinator.py:5161@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Receiver status is not a dict, id mismatches launch id, or lease expired. | no input at all | not stated | no |
| `_ReceiverActor._observe` | `self.lease_refusal(request)` | `[CITED] standpoint/coordinator.py:5168@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority is revoked or native `control_epoch` differs from lease epoch. | before input | not stated | no |
| `_ReceiverActor._current_observation` | `False` | `[CITED] standpoint/coordinator.py:5188@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Base class observation currency check returns false. | before input | not stated | no |
| `_ReceiverActor._current_observation` | `False` | `[CITED] standpoint/coordinator.py:5190@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority revoked, `control_epoch` changed, or receiver `frame_id` changed. | before input | not stated | no |
| `_ReceiverActor._observation_allows` | `False` | `[CITED] standpoint/coordinator.py:5194@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Region is set, action is not `key`, or keysym is not `up`/`down`. | before input | "Only selection indices cross the owner boundary." | no |
| `_ReceiverActor._settlement` | `delivery_evidence(None)` | `[CITED] standpoint/coordinator.py:5200@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Settled native reply receipt is missing or empty. | after input | not stated | no |
| `_ReceiverActor._uncertain_input` | `"INPUT_UNCERTAIN"` | `[CITED] standpoint/coordinator.py:5208@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Wraps result and evidence into uncertain input outcome. | after input | not stated | no |
| `_ReceiverActor._rejoin` | `None` | `[CITED] standpoint/coordinator.py:5212@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Always declines to rejoin a receiver proposal. | after input | "Lost delivery stays fenced. Never replay a key on a new link." | no |
| `SerialVmActor._observe` | `"INPUT_UNCERTAIN"` | `[CITED] standpoint/coordinator.py:5270@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serial console is already fenced when observing. | before input | not stated | no |
| `SerialVmActor._observe` | `self.lease_refusal(request, check_guest=True)` | `[CITED] standpoint/coordinator.py:5272@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Session is not live under read-only check. | before input | not stated | no |
| `SerialVmActor._observe` | `input: ready` / `actions: []` | `[CITED] standpoint/coordinator.py:5273@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Disables input, actions, and effects when `not ready` or `self.input_fenced`. | before input | not stated | no |
| `SerialVmActor._observe` | `"capture_deadline_exceeded"` | `[CITED] standpoint/coordinator.py:5276@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Request `view_deadline` is set and monotonic clock reached or passed it. | before input | not stated | no |
| `SerialVmActor._current_observation` | `False` | `[CITED] standpoint/coordinator.py:5305@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Base class observation currency check returns false. | before input | not stated | no |
| `SerialVmActor._current_observation` | `False` | `[CITED] standpoint/coordinator.py:5312@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Native serial object, generation, sequence, or context differs from observation metadata. | before input | "Only the executor drains again, under its original step cutoff. A second snapshot here would silently replace the live grant." | no |
| `SerialVmActor._current_observation` | `False` | `[CITED] standpoint/coordinator.py:5316@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-native serial snapshot sequence or generation differs from observation metadata. | before input | not stated | no |
| `SerialVmActor._observation_allows` | `False` | `[CITED] standpoint/coordinator.py:5323@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Region is set, expectation is `changed_region`, or action fails `serial_action_allowed`. | before input | "The store persists full observation claims. Reject input outside the fixture grammar before that store ever sees a decision body." | no |
| `SerialVmActor._execute_serial` | `"CANCELLED"` | `[CITED] standpoint/coordinator.py:5354@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Cancellation flag is already set after attaching native call. | before input | not stated | no |
| `SerialVmActor._execute_serial` | re-raise `ValueError` | `[CITED] standpoint/coordinator.py:5359@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `ValueError` from native serial call does not have `rc == 2`. | before input | "Only typed, definite pre-input refusals can leave the actor live." | no |
| `SerialVmActor._execute_serial` | `"CANCELLED"` | `[CITED] standpoint/coordinator.py:5362@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `rc == 2` error code is `cancelled`, `disconnected`, `deadline`, `host_stopping`, or `closed`. | before input | "Only typed, definite pre-input refusals can leave the actor live." | no |
| `SerialVmActor._execute_serial` | `"STALE_FRAME"` | `[CITED] standpoint/coordinator.py:5364@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `rc == 2` error code is `stale_frame` or `invalid_context`. | before input | "Only typed, definite pre-input refusals can leave the actor live." | no |
| `SerialVmActor._execute_serial` | `"REFUSED"` | `[CITED] standpoint/coordinator.py:5366@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `rc == 2` error code is `session_busy` or `queue_overflow`. | before input | "Only typed, definite pre-input refusals can leave the actor live." | no |
| `SerialVmActor._execute_serial` | re-raise `ValueError` | `[CITED] standpoint/coordinator.py:5367@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `rc == 2` error code is not one of the mapped codes. | before input | not stated | no |
| `SerialVmActor._execute_serial` | `"INPUT_UNCERTAIN"` | `[CITED] standpoint/coordinator.py:5373@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Receipt has `dispatch_count == 0` and `custody == "fenced"`. | before input | "Known non-delivery does not restore a lost guest or asset pin." | no |
| `SerialVmActor._execute_serial` | `"STALE_FRAME"` / `"UNSUPPORTED_CAPABILITY"` / `"CANCELLED"` / `"REFUSED"` | `[CITED] standpoint/coordinator.py:5376@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Receipt has `dispatch_count == 0`; maps `stale_probe`, `serial_line`, `cancelled`, `disconnected`, else `REFUSED`. | before input | not stated | no |
| `SerialVmActor._execute_serial` | `"foreign serial proof"` | `[CITED] standpoint/coordinator.py:5380@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Settled effect proof mismatches generation, sequence, kind, or proposal nonce digest. | after input | not stated | no |
| `SerialVmActor._execute_serial` | `"uncertain"` | `[CITED] standpoint/coordinator.py:5386@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Receipt `dispatch_count` is not equal to `1` (and not `0`). | after input | not stated | no |
| `SerialVmActor._settle_serial` | `"unproved"` | `[CITED] standpoint/coordinator.py:5391@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `serial_delivery` is `"delivered"` with `dispatch_count: 1`. | after input | not stated | no |
| `SerialVmActor._settle_serial` | `"serial_write_unproved"` | `[CITED] standpoint/coordinator.py:5393@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `serial_delivery` is `"uncertain"`. | after input | not stated | no |
| `SerialVmActor._settle_serial` | `delivery_evidence(None)` | `[CITED] standpoint/coordinator.py:5396@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `serial_delivery` is neither `"delivered"` nor `"uncertain"`. | after input | "The serial adapter reports proved pre-dispatch refusals separately." | no |
| `_RunBinding.matches` | `False` | `[CITED] standpoint/coordinator.py:5425@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Actor missing, wrong id, closing, missing session/allocation/lease, or incarnation/session mismatch. | no input at all | not stated | no |
| `_RunUnavailable.from_error` | `"run_socket_path_too_long"` | `[CITED] standpoint/coordinator.py:5458@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Error detail `reason` is `"socket_path_too_long"`. | no input at all | not stated | no |
| `_RunUnavailable.from_error` | `"run_socket_unavailable"` | `[CITED] standpoint/coordinator.py:5460@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Error detail `reason` is `"tmpdir_unusable"` or `OSError` with no reason. | no input at all | not stated | no |
| `_RunUnavailable.from_error` | `"run_host_unavailable"` | `[CITED] standpoint/coordinator.py:5462@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Any other probe resident startup error. | no input at all | not stated | no |
| `_unavailable_run` | `None` | `[CITED] standpoint/coordinator.py:5474@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Unavailable record, revision digest, build revision, tool-map sha256, or reason invalid. | no input at all | "The same build identity predicate as negotiated_run; anything else withdraws the tool." | no |
| `_unavailable_run` | `None` | `[CITED] standpoint/coordinator.py:5479@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Tool-map `RUN` row mismatches `RUN_TOOL`, profile `D`, or single dict variant. | no input at all | not stated | no |
| `_unavailable_run` | `None` | `[CITED] standpoint/coordinator.py:5484@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Variant profile, description, or input schema sha256 mismatches contract. | no input at all | not stated | no |
| `_unavailable_run` | `"available": False` | `[CITED] standpoint/coordinator.py:5486@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Returns unavailable `RunOperation` carrying reason and remedy. | no input at all | "Keep the listed D tool for the installed build and map, with no native capabilities." | no |
| `_refuse_unavailable_run` | `"REFUSED"` | `[CITED] standpoint/coordinator.py:5491@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Unconditionally refuses every `RUN` call while route is unavailable. | before input | "Nothing is admitted or dispatched while the run route is unavailable." | no |
| `TransportCoordinator.enable_mcp_run` | `self.handlers.pop(RUN, None)` | `[CITED] standpoint/coordinator.py:5561@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Witness is `_RunUnavailable` and `_unavailable_run` returns `None`. | no input at all | not stated | no |
| `TransportCoordinator.enable_mcp_run` | `partial(_refuse_unavailable_run, operation.capabilities)` | `[CITED] standpoint/coordinator.py:5564@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Witness is `_RunUnavailable` and `_unavailable_run` returns a valid operation. | no input at all | "A matching build whose run probe could not start keeps the tool and names the cause." | no |
| `TransportCoordinator.enable_mcp_run` | `self.handlers.pop(RUN, None)` | `[CITED] standpoint/coordinator.py:5569@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `negotiated_run` returns `None` or `self._dispatch_run` is not callable. | no input at all | not stated | no |
| `TransportCoordinator._probe_mcp_run` | `None` | `[CITED] standpoint/coordinator.py:5596@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Native runtime lacks `run_capabilities`, `negotiate_run`, `RunCall`, `measurements`, or lifecycle methods. | no input at all | not stated | no |
| `TransportCoordinator._probe_mcp_run` | `None` | `[CITED] standpoint/coordinator.py:5600@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Selected tool-map sha256 or file digest mismatches contract sha256. | no input at all | not stated | no |
| `TransportCoordinator._probe_mcp_run` | `None` | `[CITED] standpoint/coordinator.py:5620@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `_owned_host` raises `NativeRuntimeError`. | no input at all | "A replaced or foreign host is an identity mismatch, never a named unavailability." | no |
| `TransportCoordinator._probe_mcp_run` | `_RunUnavailable.from_error(...)` | `[CITED] standpoint/coordinator.py:5622@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `_owned_host` raises `OSError`, `ValueError`, or `RuntimeError`. | no input at all | not stated | no |
| `TransportCoordinator._probe_mcp_run` | `None` | `[CITED] standpoint/coordinator.py:5627@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Outer probe fails with `OSError`, `ValueError`, `ImportError`, `RuntimeError`, `KeyError`, or `TypeError`. | no input at all | not stated | no |
| `TransportCoordinator._run_refusal` | `"RUN_REPLY_UNCERTAIN"` / `"REFUSED"` | `[CITED] standpoint/coordinator.py:5631@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Formats refusal response dict; uses `RUN_REPLY_UNCERTAIN` when `uncertain` is true. | no input at all | not stated | no |
| `TransportCoordinator._dispatch_run` | `self._invalid_context()` | `[CITED] standpoint/coordinator.py:5640@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Caller `identity` mismatches transport identity in `execute` mode. | before input | not stated | no |
| `TransportCoordinator._dispatch_run` | `"unknown_run"` | `[CITED] standpoint/coordinator.py:5641@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Caller `identity` mismatches transport identity outside `execute` mode. | no input at all | not stated | no |
| `TransportCoordinator._dispatch_run` | `"unknown_run"` | `[CITED] standpoint/coordinator.py:5647@4b468c5291efde39b51033d6cfc61c14c48cd03c` | No binding exists for `run_id` outside `execute` mode. | no input at all | not stated | no |
| `TransportCoordinator._dispatch_run` | `self._invalid_context()` | `[CITED] standpoint/coordinator.py:5651@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Context missing, token mismatch, spent, wrong identity, or not current session token. | before input | not stated | no |
| `TransportCoordinator._dispatch_run` | `self._invalid_context()` | `[CITED] standpoint/coordinator.py:5657@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Actor missing, busy, unsupported kind, missing session/allocation/observation, or `admits` is false. | before input | not stated | no |
| `TransportCoordinator._dispatch_run` | `"unknown_run"` | `[CITED] standpoint/coordinator.py:5664@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Existing `run_id` binding does not match current actor state. | before input | not stated | no |
| `TransportCoordinator._dispatch_run` | `"run_body_changed"` | `[CITED] standpoint/coordinator.py:5666@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `execute` mode retries an existing `run_id` with a different context token. | before input | not stated | no |
| `TransportCoordinator._dispatch_run` | `"session_busy"` | `[CITED] standpoint/coordinator.py:5668@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Existing `run_id` targets an actor whose `busy` flag is true. | before input | not stated | no |
| `TransportCoordinator._dispatch_run` | `"run_reply_uncertain"` | `[CITED] standpoint/coordinator.py:5670@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `execute` mode retries an existing `run_id` whose binding is not `confirmed`. | before input | not stated | no |
| `TransportCoordinator._dispatch_run` | `"disconnected"` / `call.admit()` | `[CITED] standpoint/coordinator.py:5673@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Coordinator is stopping or `call.admit()` returns a refusal reason. | before input | not stated | no |
| `TransportCoordinator._dispatch_run` | `"invalid_json"` | `[CITED] standpoint/coordinator.py:5678@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serializing `params` as strict UTF-8 JSON raises `UnicodeError`, `ValueError`, or `RecursionError`. | before input | not stated | no |
| `TransportCoordinator._dispatch_run` | `"request_too_large"` | `[CITED] standpoint/coordinator.py:5680@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serialized request body exceeds `max_request_bytes`. | before input | not stated | no |
| `TransportCoordinator._dispatch_run` | `"disconnected"` | `[CITED] standpoint/coordinator.py:5692@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Submitting `_run_native` to `actor.pool` raises `RuntimeError`. | before input | not stated | no |

## 2. Duplicate checks (pairs of lines)

- `(5114, 5118)` — Both call `not self._current_observation(current)` and `self._retire_observation()` in `replay_status` when `view_request` matches `current.request_id` and `observation` is true.
- `(5109, 5128)` — `replay_status` checks `self.input_fenced != fenced` / `self._live(read_only=fenced)` (line 5109) and then checks `holder_is_ai` / `self._native_input_fence(status)` and `control_epoch` again for fenced observations (lines 5127–5129).
- `(5167, 5190)` — Both `_ReceiverActor._observe` and `_ReceiverActor._current_observation` check `self.authority_revoked` and `status.get("control_epoch")`.
- `(5268, 5273)` — `SerialVmActor._observe` checks `serial.fenced` (setting `self.input_fenced = True`) and then checks `not self.input_fenced` to gate `ready`.
- `(5312, 5316)` — `SerialVmActor._current_observation` checks `serial.generation` and `serial.sequence` against `observation.metadata` in both the `_NativeSerial` branch and the non-native branch.
- `(5361, 5375)` — `SerialVmActor._execute_serial` maps `"cancelled"` and `"disconnected"` to `"CANCELLED"` in both the `ValueError` handler and the `dispatch_count == 0` receipt handler.
- `(5363, 5374)` — `SerialVmActor._execute_serial` maps stale-frame conditions (`"stale_frame"`/`"invalid_context"` and `"stale_probe"`) to `"STALE_FRAME"` in both handlers.
- `(5472, 5599)` — Tool-map sha256 equality with `_CONTRACTS.tool_map_sha256` is checked in both `_unavailable_run` and `_probe_mcp_run`.
- `(5561, 5569)` — `TransportCoordinator.enable_mcp_run` withdraws `RUN` (`self.handlers.pop(RUN, None); self.registry.set_run(None)`) in both the `_RunUnavailable` branch and the `negotiated_run` branch.
- `(5638, 5649)` — `TransportCoordinator._dispatch_run` checks `identity != self.identity` and then checks `context.identity != identity`.
- `(5641, 5647)` and `(5647, 5664)` — `TransportCoordinator._dispatch_run` returns `self._run_refusal("unknown_run")` at three places (wrong identity non-execute, missing binding non-execute, and `not binding.matches(actor)`).
- `(5653, 5667)` — `TransportCoordinator._dispatch_run` checks `actor.busy` in both the new-binding branch (`_invalid_context()`) and the existing-binding branch (`"session_busy"`).
- `(5671, 5692)` — `TransportCoordinator._dispatch_run` returns `self._run_refusal("disconnected")` both when `self.stopping.is_set()` and when `actor.pool.submit(...)` raises `RuntimeError`.

## 3. Count and range

- **Row count:** 66
- **First line read:** 5103
- **Last line read:** 5694
