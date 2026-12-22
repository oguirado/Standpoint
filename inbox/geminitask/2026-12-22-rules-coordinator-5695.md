---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: run-gt-20261222-2222-p700570
key: rules-coordinator-5695
target: wiki
order: P700570
---

**TL;DR:** Complete static inventory of every refusal, input stop, and uncertain/unproved state in `standpoint/coordinator.py` lines 5695–6205 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (read from `bench/packets/RULES-057.md`). Contains 54 rows across 15 functions and 11 duplicate-check line pairs. No recommendations, opinions, designs, or code changes are included.

Source: `[CITED] standpoint/coordinator.py:5695-6205@4b468c5291efde39b51033d6cfc61c14c48cd03c`

## 1. Refusal, input-stop, and uncertain/unproved rules

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `_run_grant_live` | `False` | `5697-5698` | `_dynamic_context_live(context, True, reserved=reserved)` is not `True`. | before input | Comment on 5696: "Neither the token index nor the actor table may be locked during native I/O." | no |
| `_run_grant_live` | `False` | `5701-5708` | Context, token index, session, binding, lease, observation, serial route, fence/revocation, frame ID, frame, or expiry check fails. | before input | not stated | no |
| `_run_native` | `self._run_refusal(reason)` | `5714-5715` | `call.admit()` returns a non-`None` reason before negotiating the run. | before input | not stated | no |
| `_run_native` | `self._invalid_context()` | `5716-5717` | `context` is not `None` and `_run_grant_live(...)` returns `False`. | before input | not stated | no |
| `_run_native` | `"disconnected"` | `5722-5724` | `self.stopping.is_set()` or `not binding.matches(actor)` after `negotiate_run`. | before input | not stated | no |
| `_run_native` | `self._invalid_context()` | `5725-5727` | `context` is not `None` and `_run_grant_live(...)` returns `False` after `negotiate_run`. | before input | not stated | no |
| `_run_native` | `"deadline"` | `5731-5732` | `call.admit()` returns `"deadline"`; disconnects the negotiated native owner. | before input | Comment on 5730: "Only clock expiry lacks a transport interrupt to wake the negotiated owner." | no |
| `_run_native` | `self._run_refusal(reason)` | `5733` | `call.admit()` returns any non-`None` reason after `negotiate_run`. | before input | not stated | no |
| `_run_native` | `self._retain_run(...)` | `5744-5746` | `started` is `True`, `reason` is `None` or `"run_reply_uncertain"`, and `context` is not `None`. | during input | not stated | no |
| `_run_native` | `"run_reply_uncertain"` | `5747-5748` | `OSError`/`ValueError` during `native.execute()` with `started` `True` and `reason` `None` or `"run_reply_uncertain"`. | during input | not stated | no |
| `_run_native` | `reason or "run_negotiation_failed"` | `5747-5748` | `OSError`/`ValueError` when `uncertain` is `False` (before start or with another fault reason). | before input | not stated | no |
| `_run_native` | `_CORRECT_RUN_STEP` (omitted when false) | `5751-5753` | Does not attach `_CORRECT_RUN_STEP` unless fresh, `detail.get("path", "/") != "/"`, `call.admit() is None`, and grant is live. | before input | Comment on 5749-5750: "Only a named step of an unstarted plan can be corrected on its grant. Recheck the grant while this call still reserves it: a revoked one gets no such advice." | no |
| `_run_native` | `"PENDING"`, `"INPUT_UNCERTAIN"`, `"fenced"` | `5756-5758` | `result["status"] == "PENDING"` or any receipt has `status == "INPUT_UNCERTAIN"` or `custody == "fenced"`. | after input | not stated | no |
| `_run_native` | `self._retain_run(...)` | `5759-5761` | `context` is not `None` after `native.execute()` returns a JSON result. | after input | not stated | no |
| `_run_native` | `binding.uncertain = actor.input_fenced = actor.input_uncertain = fenced` | `5766` | Keeps binding and actor fenced/uncertain when `binding.uncertain` and `fenced` are `True`. | after input | not stated | no |
| `_run_native` | `"HOLD"` (`actor.input_fenced = True`) | `5769-5773` | Not fenced, `_NativeSerial` session, last receipt is `"SETTLED"` with reason `"guest-serial-poweroff"`. | after input | not stated | no |
| `_retain_run` | `"INPUT_UNCERTAIN"` (`context.spent = True`, `binding.uncertain = True`, `actor.input_fenced = True`, `actor.input_uncertain = True`) | `5789-5791` | Always executed when `_retain_run` is called. | after input | Comment on 5786-5787: "A native claim or possible Start retires the old grant. Keep only the coordinates needed for an authenticated read of the original journal." | no |
| `_retain_run` | `actor.proposal = None`, `actor.observation = None` | `5794-5796` | Always clears `proposal`; clears `observation` if it matches `observed`. | after input | Comment on 5792-5793: "A prior proposal's delivery says nothing about this run. Keep its journal and wait_verify entry, but retire it as the latest input." | no |
| `_run_successor` | `None` | `5803-5804` | Actor is `input_fenced`, `closing`, `stopping`, or `authority_revoked`. | after input | not stated | no |
| `_run_successor` | `None` | `5807-5808` | `actor._status()` raises `OSError` or `ValueError`. | after input | not stated | no |
| `_run_successor` | `None` (implicit) | `5811-5815` | Session, binding, lease, stopping, revocation, fence, holder `"ai"`, `control_epoch`, or `take_epoch` check fails. | after input | not stated | no |
| `_check_action` | `False` | `5822-5824` | `display_endpoint` starts with `"display:serial-"` and `serial_action_allowed(action)` is `False`. | before input | not stated | no |
| `_check_action` | `False` | `5826-5827` | `_session_key_denied(actor, action)` returns `True`. | before input | not stated | no |
| `_check_action` | `self._invalid_context()` | `5830-5833` | Observation missing or ID mismatch, and action is raster, `"select_window"`, or clipboard. | before input | not stated | no |
| `_check_action` | `refused` | `5835-5836` | `actor._observation_refusal(observed, action, region)` returns a non-`None` value. | before input | not stated | no |
| `_check_action` | `False` | `5837-5838` | `actor._observation_allows(observed, action, region)` returns `False`. | before input | not stated | no |
| `_check_action` | `return` (defers refusal to actor) | `5839-5841` | `click` action whose target is in `observed.download_targets`. | before input | Comment on 5840: "Let the actor record the refusal for this published target." | no |
| `_check_action` | `False` (catches `"unavailable"`, `"out_of_bounds"`) | `5856-5858` | `actor._raster_point(...)` raises `InvalidRequest` with reason `"unavailable"` or `"out_of_bounds"`. | before input | not stated | no |
| `_follow_unsupported` | `"unsupported"` / `"observe_again"` | `5871` | Unoffered action follows with another spelling or an observe. | no input at all | Docstring on 5866: "Follow an unoffered action with another spelling in the reply's view, or with an observe." | no |
| `_corrections` | `facts, ()` | `5893-5894` | `action.get("kind")` is not a `str`. | no input at all | not stated | no |
| `_corrections` | `"\t"` filtered out | `5911` | Drops candidate correction actions whose `text` contains a tab character. | no input at all | Comment on 5910: "Only the refusal of type says which receiver a tab needs." | no |
| `_session_key_denied` | `True` (blocks `"ctrl+d"`) | `5926-5927` | `key` action `"ctrl+d"` when actor is not `SerialVmActor` with a live `_serial()`. | before input | not stated | no |
| `_session_key_denied` | `True` | `5928-5929` | Actor kind is `"browser"` and `OwnedBrowser.blocks_visual_key(action, owned=actor.browser is not None)` is `True`. | before input | not stated | yes (`browser` / `OwnedBrowser`) |
| `_publish_target_cursor` | `"STALE_FRAME"` | `5974-5976` | Target page is `None`, `frame_id` mismatches, or `actor.admits(request)` is `False`. | no input at all | not stated | no |
| `_publish_view` | `_without_view(reply)` | `6018-6019` | `actor` is `None`, `actor.busy`, or `_view_matches(...)` is `False`. | no input at all | Comment on 6012-6013: "The frame or its one-shot token can be spent during image projection. A cancelled RPC may also have left a live frame with no token issued yet." | no |
| `_publish_view` | `_without_view(reply)` | `6022-6026` | Retained `view_grant` fails token index, map lookup, `spent`, `identity`, `expires_ns`, or `binding` check. | no input at all | not stated | no |
| `_publish_view` | `"failed"` / `_revoke_raster_view(observed)` | `6035-6036` | Current observation has `raster` `False`, or image is `None` and `image.status` is `"failed"`. | no input at all | not stated | no |
| `_publish_view` | `_without_view(reply)` | `6050-6051` | Nested delivery omits `"context"` while `observed["capabilities"]["input"]` is truthy. | no input at all | not stated | no |
| `_revoke_raster_view` | `current.raster = False`, `current.target_pages = None`, `current.text_receiver = None` | `6067-6069` | Current observation ID matches `observation_id`. | no input at all | not stated | no |
| `_revoke_raster_view` | `frozenset()` / `row["source"] != "visual"` | `6070-6072` | Matches and `actor.kind == "program"`; clears `program_raster_actions` and removes visual targets. | no input at all | not stated | no |
| `_revoke_raster_view` | `caps["input"] = bool(caps["actions"])` | `6076-6082` | Strips non-independent `RASTER_ACTIONS`, raster/text-receiver effects, and recomputes `caps["input"]`. | no input at all | not stated | no |
| `_revoke_raster_view` | `self._forget_context(session_id)` | `6083-6086` | `not caps["input"]` and prior context matches observation or `matches` is `True`. | no input at all | not stated | no |
| `_serial_route` | `False` | `6099-6100` | Not `SerialVmActor`, `kind != "vm"`, or `state != "AGENT"`. | no input at all | not stated | no |
| `_serial_route` | `False` | `6102-6105` | Serial session not `_NativeSerial`, factory mismatch, `_serial()` mismatch, closing, revoked, or fenced. | no input at all | not stated | no |
| `_serial_route` | `False` (expression) | `6107-6116` | Handle, principal, lease, incarnation/generation, preparation ID/revision, digest, guest PID/birth, or console binding mismatch. | no input at all | not stated | no |
| `_project_run_routes` | `"serial_run_unavailable"` | `6145-6146` | `run_capabilities` unavailable or `None`, no verified live sessions, or `self.stopping.is_set()`. | no input at all | not stated | no |
| `_capabilities` | `"adapter_unsupported"` | `6163` | Always included in `blockers`. | no input at all | not stated | no |
| `_capabilities` | `"prepared_vm_unavailable"` | `6164-6165` | `self.vm_actor is None` or `self.vm_registry is None`. | no input at all | not stated | no |
| `_capabilities` | `"native_input_executor_required"`, `"browser_semantic_input_requires_owned_chrome"`, `"prepared_vm_requires_verified_assets"` | `6169-6170` | Always included in `limitations`. | no input at all | not stated | yes (`Chrome` / `browser`) |
| `_launch_list` | `"UNSUPPORTED_CAPABILITY"` | `6188-6189` | `args["kind"]` is not `"browser"`, `"program"`, or `"vm"` with `self.vm_registry`. | no input at all | not stated | no |
| `_launch_list` | `"LAUNCH_INVENTORY_UNAVAILABLE"` | `6192-6193` | `ImportError` importing `HostError` from `standpoint._native`. | no input at all | not stated | no |
| `_launch_list` | `"INVALID_CURSOR"` | `6198-6199` | `inventory.list(...)` or `persistent_inventory()` raises `InvalidCursor`. | no input at all | not stated | no |
| `_launch_list` | `error.code` | `6200-6201` | Raises `LaunchUnavailable`. | no input at all | not stated | no |
| `_launch_list` | `"LAUNCH_INVENTORY_UNAVAILABLE"` | `6202-6203` | Raises `HostError`, `ImportError`, `OSError`, `ValueError`, `TypeError`, or `KeyError`. | no input at all | not stated | no |

## 2. Places that check the same thing twice (pairs of lines)

1. `5714` and `5720` — `call.admit()` checked before `negotiate_run` and again immediately after `negotiate_run`.
2. `5720` and `5728` — `call.admit()` checked before and after the post-negotiation `_run_grant_live(...)` check.
3. `5716` and `5725` — `self._run_grant_live(binding, context, reserved)` checked before `negotiate_run` and again after `negotiate_run`.
4. `5725` and `5752` — `self._run_grant_live(binding, context, reserved)` checked before `native.execute()` and again after a failed unstarted call before setting `next_action`.
5. `5703` and `5722` — `binding.matches(actor)` checked in `_run_grant_live` and again directly in `_run_native`.
6. `5706` and `6104` — `actor.authority_revoked` and `actor.input_fenced` checked in `_run_grant_live` and again in `_serial_route` (called at `5705` for `vm`).
7. `5803` and `5812` — `actor.authority_revoked` and `actor.input_fenced` checked in `_run_successor` before `actor._status()` and again under `self.lock`.
8. `5702` and `6023` — `self._contexts.get(...)` and `self._session_tokens.get(...)` checked both in `_run_grant_live` and in `_publish_view`.
9. `6033` and `6065` — `current is not None and current.identity == observed["observation_id"]` checked in `_publish_view` and again in `_revoke_raster_view`.
10. `6123` and `6140-6141` — `self._serial_route(a)` and `not a.busy` checked in `_project_run_routes` before native status checks and again after re-acquiring `self.lock`.
11. `6193` and `6203` — `ImportError` mapped to `Outcome(False, "LAUNCH_INVENTORY_UNAVAILABLE")` both in the `HostError` import guard and in the `except` handler below it.

## 3. Count and range

- **Row count:** 54
- **First line read:** `5695`
- **Last line read:** `6205`
