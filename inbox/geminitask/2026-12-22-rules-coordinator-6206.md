---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: gt-20261222-222724-p700580
key: rules-coordinator-6206
target: wiki
order: P700580
---

Static audit of `standpoint/coordinator.py` lines 6206–6732 at `4b468c5291efde39b51033d6cfc61c14c48cd03c` (`bench/packets/RULES-058.md`). Every place where the code refuses, stops accepting input, or marks a result uncertain or unproved is listed below. No designs, opinions, or code changes are included.

## 1. Rules Table

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `_list_prepared_vms` | `error.code` (in `invalid`) | `[CITED] standpoint/coordinator.py:6210-6212@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.vm_registry()` raises `PreparedVmError`. | no input at all | not stated | no |
| `_list_prepared_vms` | `"VM_RECORD_DIGEST_MISMATCH"` | `[CITED] standpoint/coordinator.py:6222-6223@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Registration row digest does not match listed candidate digest. | no input at all | not stated | no |
| `_list_prepared_vms` | `error.code` (in `invalid`) | `[CITED] standpoint/coordinator.py:6224-6226@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Reading or checking a prepared VM registration raises `PreparedVmError`. | no input at all | not stated | no |
| `_list_prepared_vms` | `error.code` (in `invalid`) | `[CITED] standpoint/coordinator.py:6234-6235@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Opening the VM registry directory raises `PreparedVmError`. | no input at all | not stated | no |
| `_list_prepared_vms` | `"INVALID_CURSOR"` | `[CITED] standpoint/coordinator.py:6246-6247@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Supplied cursor matches no candidate in the current inventory. | no input at all | not stated | no |
| `_list` | `"session_status_unavailable"` | `[CITED] standpoint/coordinator.py:6264-6265@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Any finished read-only live check raised an exception. | no input at all | not stated | no |
| `_list` | `"session_status_pending"` | `[CITED] standpoint/coordinator.py:6266-6267@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Read-only live checks did not finish before request deadline. | no input at all | not stated | no |
| `_trim_journal` | `self.requests._uncertain(reply)` (skips `self.images.sweep`) | `[CITED] standpoint/coordinator.py:6309-6310@4b468c5291efde39b51033d6cfc61c14c48cd03c` | An incomplete request or uncertain reply exists in the journal. | no input at all | Comment at line 6283: a claim can still be replayable after a failed terminal write. | no |
| `_recorded_reply` | `"UNCERTAIN_OUTCOME"` | `[CITED] standpoint/coordinator.py:6335-6337@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.requests.lookup(...)` does not return a `dict`. | after input | Comment at lines 6332–6333: a timeout can publish before the owner retires a provisional view; uses same binding check on every read. | no |
| `_publish_context` | `_past_result(result)` | `[CITED] standpoint/coordinator.py:6345-6348@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `PROPOSE`/`WAIT_VERIFY` while closing, stopping, revoked, fenced, non-AGENT, no lease, or context mismatch. | after input | not stated | no |
| `_publish_context` | `"connection_closing"` / `actor.lease_refusal(request)` | `[CITED] standpoint/coordinator.py:6349-6350@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-propose/wait op while closing, stopping, revoked, fenced, non-AGENT, no lease, or context mismatch. | before input | not stated | no |
| `_publish_context` | `_without_view(reply)` | `[CITED] standpoint/coordinator.py:6353-6354@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Observation view is present and fails `_view_matches`. | after input | not stated | no |
| `_view_matches` | `False` | `[CITED] standpoint/coordinator.py:6360-6368@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Actor state/flags invalid, missing observation/lease/frame/timer, session/request/context/epoch/expiry mismatch, or lease denies view. | before input | not stated | no |
| `_view_matches` | `False` | `[CITED] standpoint/coordinator.py:6370-6374@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Frame missing with id mismatch, or host/session/id/generation/sequence/geometry/size/sha256 disagrees with metadata. | before input | not stated | no |
| `_close_actor` | `actor.lease_refusal(request)` | `[CITED] standpoint/coordinator.py:6382-6383@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `actor.admits(request)` is false. | no input at all | not stated | no |
| `_close_actor` | `actor.lease_refusal(request)` | `[CITED] standpoint/coordinator.py:6388-6389@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Not current, and server stopping or actor closing without `close_context`. | no input at all | not stated | no |
| `_close_actor` | `actor.lease_refusal(request)` | `[CITED] standpoint/coordinator.py:6394-6395@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Not current, and `actor._prior_close_admits(request, lease)` is false. | no input at all | not stated | no |
| `_close_actor` | `actor.lease_refusal(request)` | `[CITED] standpoint/coordinator.py:6410-6411@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Actor is closing or server is stopping after reading native status. | no input at all | not stated | no |
| `_close_actor` | `authority_revoked = True`, `"HUMAN"` / `"HOLD"`, `actor.lease_refusal(request)` | `[CITED] standpoint/coordinator.py:6413-6418@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Holder is human/fenced without native input fence, or `take_epoch` exceeds lease `control_epoch`. | no input at all | not stated | no |
| `_close_actor` | `"lease_unavailable"` | `[CITED] standpoint/coordinator.py:6419-6420@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Holder is not `"ai"` or status `control_epoch` differs from live lease epoch. | no input at all | not stated | no |
| `_close_actor` | `actor.lease_refusal(request)` | `[CITED] standpoint/coordinator.py:6421-6423@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Lease changed, prior close denies request, or `take_epoch` exceeds `control_epoch - 1`. | no input at all | not stated | no |
| `_run_tracked` | `_observe_failure(error)` / `_program_observe_failure(error)` / `"UNCERTAIN_OUTCOME"` | `[CITED] standpoint/coordinator.py:6449-6455@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Exception raised during `open`, `_close_actor`, or `dispatch`. | during input | not stated | yes (`"browser"`, `"program"`) |
| `_run_tracked` | `view.fallback` (retires `actor.observation`) | `[CITED] standpoint/coordinator.py:6470-6479@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Owned view abandoned, past deadline, proposal published, missing obs/lease, context mismatch, or `_view_matches` false. | after input | Comment at lines 6468–6469: commits reply under same lock as timeout/duplicate decision; frame adopted inside actor is still provisional. | no |
| `_run_tracked` | `"connection_closing"` / `actor.lease_refusal(request)` / `_past_result(outcome.result)` | `[CITED] standpoint/coordinator.py:6480-6487@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Actor closing or server stopping when committing reply. | after input | not stated | no |
| `_run_tracked` | `"UNCERTAIN_OUTCOME"` | `[CITED] standpoint/coordinator.py:6504-6510@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Exception raised during commit block when `op == SESSION_CLOSE` (also retires observation on observe/owned view). | after input | not stated | no |
| `_draining_outcome` | `None` | `[CITED] standpoint/coordinator.py:6542-6543@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `proposal_ready` entry is missing or not set. | after input | Comment at lines 6539–6540: bound wait can read proof while actor drains, but cannot revalidate a lease there. | no |
| `_draining_outcome` | `None` | `[CITED] standpoint/coordinator.py:6545-6546@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Saved reply is not a `dict` or its `proposal_id` mismatches `proposal.identity`. | after input | Comment at lines 6539–6540: bound wait can read proof while actor drains, but cannot revalidate a lease there. | no |
| `_draining_outcome` | `"inspect_session"` / `_past_result(historical["result"])` | `[CITED] standpoint/coordinator.py:6547-6549@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Converts saved draining proposal reply to past result with `"inspect_session"`. | after input | Comment at lines 6539–6540: cannot revalidate a lease while the actor drains. | no |
| `_accepted` | `"verification_pending"` | `[CITED] standpoint/coordinator.py:6556-6557@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `WAIT_VERIFY` called when `proposal.outcome` is already not `None`. | after input | not stated | no |
| `_accepted` | `view.abandoned = True`, `view.fallback` / `_past_result` (`"SETTLED"`, `"UNPROVED"`, `"delivered"`, `_unsent_refusal`) | `[CITED] standpoint/coordinator.py:6573-6587@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Response deadline reached after delivered settled/unproved outcome or unsent refusal on owned view. | after input | Comment at lines 6569–6571: never turn known delivery back into a pending proposal when response expires. | no |
| `_accepted` | `view.abandoned = True`, `view.fallback` | `[CITED] standpoint/coordinator.py:6588-6590@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `SESSION_OPEN` owns a view and `time.monotonic() >= view.deadline`. | before input | not stated | no |
| `_wait_original` | `"session_not_on_connection"` | `[CITED] standpoint/coordinator.py:6621-6622@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Requested connection `identity` differs from `self.identity`. | no input at all | not stated | no |
| `_wait_original` | `"connection_closing"` | `[CITED] standpoint/coordinator.py:6623-6624@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.stopping.is_set()` is true. | no input at all | not stated | no |
| `_wait_original` | `"REQUEST_ID_CONFLICT"` | `[CITED] standpoint/coordinator.py:6625-6626@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Wait `request_id` equals `original_request_id`. | no input at all | not stated | no |
| `_wait_original` | `saved` (claim error code string) | `[CITED] standpoint/coordinator.py:6630-6631@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.requests.claim(key, sha)` returns an error code string. | no input at all | not stated | no |
| `_wait_original` | `"dry_run"` | `[CITED] standpoint/coordinator.py:6639-6640@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `request["dry_run"]` is true. | no input at all | not stated | no |
| `_wait_original` | `"original_request_pending"` | `[CITED] standpoint/coordinator.py:6647-6648@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `proposal_ready.wait(...)` times out before `rejoin_deadline`. | after input | Comment at line 6642: leaves room to recheck a returned lease within the original response budget. | no |
| `_wait_original` | `"original_request_pending"` | `[CITED] standpoint/coordinator.py:6653-6654@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Waiting on original response future raises `TimeoutError`. | after input | Comment at line 6642: leaves room to recheck a returned lease within the original response budget. | no |
| `_wait_original` | `"UNCERTAIN_OUTCOME"` | `[CITED] standpoint/coordinator.py:6661-6663@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Terminal row missing, wrong op, wrong `request_id`, or wrong `effective_request_sha256`. | after input | not stated | no |
| `_revalidate_original` | `"inspect_session"` | `[CITED] standpoint/coordinator.py:6679@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Original op is `SESSION_OPEN`, `SESSION_RESUME`, or `PROPOSE` (replaces `"observe"` before live lease check). | after input | Comment at line 6678: saved original lookup can predate the contextual remedy check. | no |
| `_revalidate_original` | `reply` (keeps `"inspect_session"`) | `[CITED] standpoint/coordinator.py:6690-6695@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding missing, actor/lease missing, closing, revoked, stopping, or binding differs from current lease context. | after input | not stated | no |
| `_revalidate_original` | `reply` (keeps `"inspect_session"`) | `[CITED] standpoint/coordinator.py:6696-6698@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Browser `PROPOSE` whose original reply already had `next_action == "inspect_session"`. | after input | not stated | yes (`"browser"`) |
| `_revalidate_original` | `"session_close"` | `[CITED] standpoint/coordinator.py:6700-6709@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Matching `PROPOSE` where not fenced, state is AGENT, and prior close admits preceding lease context. | after input | Comment at lines 6705–6706: with no time to prove a fresh lease, caller can try closing with preceding lease. | no |
| `_revalidate_original` | `fallback` (`"inspect_session"` or `"session_close"`) | `[CITED] standpoint/coordinator.py:6710-6712@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Actor busy, replay check still running, or deadline reached before submitting replay check. | after input | not stated | no |
| `_revalidate_original` | `fallback` / `reply` (`"inspect_session"` or `"session_close"`) | `[CITED] standpoint/coordinator.py:6717-6720@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `actor.replay_status("AGENT")` check raises `TimeoutError`, `OSError`, or `ValueError`. | after input | not stated | no |
| `_revalidate_original` | `reply` (keeps `"inspect_session"`) | `[CITED] standpoint/coordinator.py:6722-6731@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Post-check guard fails (`checked` false, check/lease/proposal changed, busy, not AGENT, fenced, closing, revoked, stopping, or past deadline). | after input | not stated | no |

## 2. Duplicate Checks (Pairs of Lines)

- `6345` & `6360-6362`: `_publish_context` and `_view_matches` both check `actor.closing.is_set()`, `stopping.is_set()`, `actor.authority_revoked`, `actor.input_fenced`, `actor.state != "AGENT"`, and `lease is None`.
- `6346` & `6365`: `_publish_context` and `_view_matches` both compare context against `_context(lease)`.
- `6345` & `6480`: `_publish_context` and `_run_tracked` both check `actor.closing.is_set() or self.stopping.is_set()` to apply `_past_result` or refuse with `"connection_closing"` / `actor.lease_refusal(request)`.
- `6471` & `6362,6365`: `_run_tracked` checks `lease is None` and `context != _context(lease)` immediately before calling `_view_matches`, which checks both again.
- `6470` & `6577,6588`: `_run_tracked` and `_accepted` both check `time.monotonic() >= view.deadline`.
- `6480` & `6583`: `_run_tracked` and `_accepted` both check `actor.closing.is_set() or self.stopping.is_set()` to convert `"next_context"` results via `_past_result`.
- `6388` & `6410`: `_close_actor` checks `self.stopping.is_set()` and `actor.closing.is_set()` both before and after reading native status.
- `6394` & `6421`: `_close_actor` checks `not actor._prior_close_admits(request, lease)` both before and after reading native status.
- `6693-6694` & `6724-6725`: `_revalidate_original` checks `actor.closing.is_set()`, `actor.authority_revoked`, and `self.stopping.is_set()` both before and after `replay_status("AGENT")`.
- `6707` & `6724`: `_revalidate_original` checks `not actor.input_fenced` and `actor.state == "AGENT"` both when building `fallback` and after `replay_status("AGENT")`.
- `6711` & `6726`: `_revalidate_original` checks `time.monotonic() >= deadline` both before submitting `replay_status("AGENT")` and after it completes (for `PROPOSE`).
- `6655-6657` & `6670-6674`: `_wait_original` and `_revalidate_original` both query `self.requests._find(db, original)` and decode `row[1]` with `json.loads`.
- `6463,6499-6501` & `6567-6568`: `_run_tracked` and `_accepted` both check `proposal_ready[request["request_id"]].is_set()` and return `self._recorded_reply(request, sha)`.

## 3. Count and Range

- **Rows in rules table:** 46
- **First line read:** 6206
- **Last line read:** 6732
