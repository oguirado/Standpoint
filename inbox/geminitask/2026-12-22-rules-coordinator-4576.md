---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: run-20261222-p700550-g1
key: rules-coordinator-4576
target: wiki
order: P700550
---

# P700550 · Rules that refuse, fence, or mark uncertain/unproved in `standpoint/coordinator.py` (lines 4576–5102)

Source: `bench/packets/RULES-055.md` (`standpoint/coordinator.py` lines 4576–5102 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c`). Static analysis only.

## 1. Complete table

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `_propose` | `"INPUT_UNCERTAIN"` | `[CITED] standpoint/coordinator.py:4578@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.input_fenced` is true at proposal entry. | before input | not stated | no |
| `_propose` | `"STALE_FRAME"` | `[CITED] standpoint/coordinator.py:4581@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Current observation is missing or its identity differs from request `observation_id`. | before input | not stated | no |
| `_propose` | `"STALE_FRAME"` | `[CITED] standpoint/coordinator.py:4584@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Observation remaining lifetime in nanoseconds is zero or less; retires observation. | before input | not stated | no |
| `_propose` | `"UNSUPPORTED_CAPABILITY"` | `[CITED] standpoint/coordinator.py:4588@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Kind is `browser` and `OwnedBrowser.blocks_visual_key` returns true for the action. | before input | not stated | yes (`browser`, `OwnedBrowser`) |
| `_propose` | `refused` | `[CITED] standpoint/coordinator.py:4592@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self._observation_refusal(observed, action, region)` returns a non-`None` refusal. | before input | not stated | no |
| `_propose` | `"UNSUPPORTED_CAPABILITY"` | `[CITED] standpoint/coordinator.py:4594@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self._observation_allows(...)` returns false for observation, action, region, and expectation kind. | before input | not stated | no |
| `_propose` | `"REFUSED"`, `"status": "refused"`, `"literal_tab_unsupported"` | `[CITED] standpoint/coordinator.py:4600@4b468c5291efde39b51033d6cfc61c14c48cd03c` (returned `4605–4606`) | `type_visible` on `program` or `browser` contains `\t` and `text_receiver` is not `"multiline"`. | before input | not stated | yes (`program`, `browser`) |
| `_propose` | `"REFUSED"`, `"status": "refused"`, `"multiline_text_unsupported"` | `[CITED] standpoint/coordinator.py:4602@4b468c5291efde39b51033d6cfc61c14c48cd03c` (returned `4605–4606`) | `type_visible` on `program` or `browser` contains `\n` and `text_receiver` is `"single_line"`. | before input | not stated | yes (`program`, `browser`) |
| `_propose` | `"STALE_FRAME"`, `"stale_frame"`, `"program_window_changed"` | `[CITED] standpoint/coordinator.py:4621@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self._current_observation(observed)` is false; retires observation and sets stage/reason detail. | before input | not stated | yes (`browser`, `program`) |
| `_propose` | `"UNSUPPORTED_CAPABILITY"` | `[CITED] standpoint/coordinator.py:4628@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Neither CDP lane nor callable `execute` handler is available. | before input | not stated | yes (`cdp`) |
| `_propose` | `"UNSUPPORTED_CAPABILITY"` | `[CITED] standpoint/coordinator.py:4635@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self._raster_point(...)` raises `InvalidRequest` for a raster action. | before input | not stated | no |
| `_propose` | `"UNSUPPORTED_CAPABILITY"` | `[CITED] standpoint/coordinator.py:4654@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `visual_text(...)` raises `InvalidRequest` for `type` in a `program` Save As window. | before input | not stated | yes (`program`, Save As window via `_save_as_window`) |
| `_propose` | `"STALE_FRAME"` | `[CITED] standpoint/coordinator.py:4662@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `observed.claim()` returns false; retires observation. | before input | not stated | no |
| `_propose` | `"STALE_FRAME"` | `[CITED] standpoint/coordinator.py:4681@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.requests.claim_observation(...)` returns `None`. | before input | not stated | no |
| `_propose` | `"CANCELLED"` | `[CITED] standpoint/coordinator.py:4691@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `cancellation.is_set()` is true before action dispatch. | before input | not stated | no |
| `_propose` | `"STALE_WINDOW"`, `"stale_window"` | `[CITED] standpoint/coordinator.py:4695@4b468c5291efde39b51033d6cfc61c14c48cd03c` | For `select_window`, target `index` is absent from observed `windows`. | before input | not stated | yes (`program` window) |
| `_propose` | `"CANCELLED"` | `[CITED] standpoint/coordinator.py:4700@4b468c5291efde39b51033d6cfc61c14c48cd03c` | For window `shortcut`, `cancellation.is_set()` is true after reading `program_windows`. | before input | not stated | yes (`program_windows`) |
| `_propose` | `"CANCELLED"` (`"session_closing"`) | `[CITED] standpoint/coordinator.py:4717@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `execute(...)` raises `ParentDeadline` with args `("session_closing",)`. | during input | not stated | no |
| `_propose` | `self.input_fenced = True`, `"HOLD"`, `"program-modal-closed"`, `"guest-serial-poweroff"` | `[CITED] standpoint/coordinator.py:4742–4743@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Settled effect kind is `"program-modal-closed"` or `"guest-serial-poweroff"`. | after input | not stated | yes (`program-modal-closed`, `guest-serial-poweroff`) |
| `_propose` | `"refused"`, `"CANCELLED"`, `"REFUSED"` | `[CITED] standpoint/coordinator.py:4757–4758@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Settlement status is `"refused"` on `browser_raster`; maps to `"CANCELLED"` on cancel reasons. | after input | not stated | yes (`browser`) |
| `_propose` | `"UNSUPPORTED_CAPABILITY"` | `[CITED] standpoint/coordinator.py:4761@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Settlement status is `"refused"` on `program` with `program_controls` set and no `filename`. | after input | not stated | yes (`program`) |
| `_propose` | `"REFUSED"` | `[CITED] standpoint/coordinator.py:4763@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Settlement status is `"refused"` and neither browser raster nor program-controls branch matched. | after input | not stated | no |
| `_propose` | `"focus_mismatch"` (`adapter_refusal = False`) | `[CITED] standpoint/coordinator.py:4768–4770@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `select` raised `ProgramActionRefused` with reason `"focus_mismatch"`; skips refusal branch. | after input | "Window selection can report a focus mismatch after setting focus." | yes (`program` window selection) |
| `_propose` | `"custody_unavailable"`, `"CANCELLED"`, `"REFUSED"`, `"delivery_uncertain"` (excluded) | `[CITED] standpoint/coordinator.py:4774–4796@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Adapter, custody, admission, or non-uncertain browser raster refusal raised before settlement. | during input | "Native proposal admission checks custody before creating a journal intent." | yes (`browser`) |
| `_propose` | `"unknown"`, `"delivery_uncertain"` | `[CITED] standpoint/coordinator.py:4809–4821@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Exception fallback on CDP action before settlement has delivery status `"unknown"`; records reason. | after input | not stated | yes (`cdp`) |
| `_propose` | `"refused"`, `"CANCELLED"`, `"REFUSED"` | `[CITED] standpoint/coordinator.py:4824–4830@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Exception-fallback settlement returns status `"refused"`; maps to `"CANCELLED"` if cancelled. | after input | not stated | yes (`browser`) |
| `_propose` | `self.input_fenced = True`, `"HOLD"`, `"INPUT_UNCERTAIN"`, `self.input_uncertain = True`, `"unproved"`, `"unknown"` | `[CITED] standpoint/coordinator.py:4843–4851@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Unsettled non-refused proposal did not advance via `_advance_unproved`; fences input. | after input | not stated | yes (`browser` for `browser_ack`) |
| `_propose` | `"unproved"`, `"inspect_session"` | `[CITED] standpoint/coordinator.py:4852–4855@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Delivered unproved browser action sets `"inspect_session"` if unadvanced or attachment lost. | after input | not stated | yes (`browser`) |
| `_propose` | `"unproved"` (`self._unproved(...)`) | `[CITED] standpoint/coordinator.py:4856–4857@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Outcome remains `unproved` after advance/browser check. | after input | not stated | no |
| `_propose` | `"INPUT_UNCERTAIN"` (`self._browser_input_failure`) | `[CITED] standpoint/coordinator.py:4864–4865@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-unproved browser raster or CDP proposal exited without settling or refusing. | after input | not stated | yes (`browser`, `cdp`) |
| `_propose` | `self._uncertain_input(result, evidence)` | `[CITED] standpoint/coordinator.py:4866–4867@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-browser, non-unproved proposal exited without settling or refusing. | after input | not stated | no |
| `_propose` | `"UNCERTAIN_OUTCOME"` | `[CITED] standpoint/coordinator.py:4869@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Exception path exited with `proposal is None` and was not treated as refusal. | after input | not stated | no |
| `_settle_program_window` | `"Program focus is unproved"` | `[CITED] standpoint/coordinator.py:4876–4880@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Receipt frame, index, focus, AI holder, revocation, epoch, or focused window check fails. | after input | not stated | yes (`Program`) |
| `_settle_window_shortcut` | `"Program window shortcut delivery is unproved"` | `[CITED] standpoint/coordinator.py:4887–4890@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Receipt frame, xid, incremented epoch, `checked_xtest`, or stroke count check fails. | after input | not stated | yes (`Program window`, `checked_xtest`) |
| `_settle_window_shortcut` | `"Program window shortcut custody changed"` | `[CITED] standpoint/coordinator.py:4895–4896@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Holder is not `"ai"`, authority is revoked, or epoch regressed while polling. | after input | not stated | yes (`Program window`) |
| `_settle_window_shortcut` | `effect=None` (published as `"unproved"` / `"UNPROVED"`) | `[CITED] standpoint/coordinator.py:4910–4911@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Multiple new windows, deadline expired, or actor closing/stopping before one new window opens. | after input | not stated | no |
| `_publish_program_window` | `"unproved"`, `"UNPROVED"`, `"observe"` | `[CITED] standpoint/coordinator.py:4921–4924@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `effect` is `None`. | after input | not stated | no |
| `_rejoin_lease_admits` | `False` | `[CITED] standpoint/coordinator.py:4935–4936@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Input is not fenced, lease is `None`, or proposal is `None`. | after input | not stated | no |
| `_rejoin_lease_admits` | `self._owns_fence(proposal)` | `[CITED] standpoint/coordinator.py:4937–4938@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Kind is not `"vm"` or `principal` is set; delegates fence ownership check. | after input | not stated | yes (`vm`) |
| `_rejoin_lease_admits` | `False` | `[CITED] standpoint/coordinator.py:4941–4950@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Proposal mismatch, missing outcome/context/`BOUND`, lease denial, observation mismatch, or epoch mismatch. | after input | not stated | no |
| `_rejoin_lease_admits` | `False` | `[CITED] standpoint/coordinator.py:4951–4955@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `proposal_id`, `observation_id`, or `decision_sha256` in outcome differs from proposal. | after input | not stated | no |
| `_rejoin` | `return` | `[CITED] standpoint/coordinator.py:4965–4966@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-detached rejoin fails `self._rejoin_lease_admits(proposal)`. | after input | not stated | no |
| `_rejoin` | `"unknown"` | `[CITED] standpoint/coordinator.py:4968–4969@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Original delivery record is not a mapping or status is not `"unknown"`. | after input | not stated | no |
| `_rejoin` | `return` | `[CITED] standpoint/coordinator.py:4982–4983@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Claimed SHA is invalid or differs from `self._native_digest(proposal, body)`. | after input | "Only query the native journal for the exact body admitted on this lease." | no |
| `_rejoin` | `return` | `[CITED] standpoint/coordinator.py:4992–4993@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Known dispatch count is not `int` or differs from terminal `dispatch_count`. | after input | "Recovery may fill a missing count, never erase a known attempt." | no |
| `_rejoin` | `"unknown"` | `[CITED] standpoint/coordinator.py:5005–5010@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Recovered delivery status is still `"unknown"`. | after input | not stated | no |
| `_rejoin` | `return` | `[CITED] standpoint/coordinator.py:5011–5012@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Rejoin raises `OSError`, `ValueError`, `KeyError`, or `TypeError`. | after input | not stated | no |
| `_rejoin` | `"REFUSED"`, `"INPUT_UNCERTAIN"` | `[CITED] standpoint/coordinator.py:5014@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Maps non-`"settled"` recovered status to `"REFUSED"` if `"refused"`, else `"INPUT_UNCERTAIN"`. | after input | not stated | no |
| `_rejoin` | `"unproved"`, `"inspect_session"`, `"unknown"` | `[CITED] standpoint/coordinator.py:5020–5029@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-detached non-settled recovery is delivered unproved; sets `"inspect_session"` or reverts to `"unknown"`. | after input | not stated | yes (`browser`) |
| `_rejoin` | `"REFUSED"`, `"not_sent"`, `"CANCELLED"` | `[CITED] standpoint/coordinator.py:5030–5032@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Recovered `"not_sent"` refusal on browser raster has a reason in `_NATIVE_CANCEL_REASONS`. | after input | not stated | yes (`browser`) |
| `_rejoin` | `"INPUT_UNCERTAIN"` (`_browser_input_failure`, `_uncertain_input`) | `[CITED] standpoint/coordinator.py:5043–5046@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Rejoined non-settled browser raster action or `"INPUT_UNCERTAIN"` code. | after input | not stated | yes (`browser`) |
| `verify` | `self.pending_verification(proposal)` | `[CITED] standpoint/coordinator.py:5052–5053@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Proposal outcome is `None`. | no input at all | not stated | no |
| `verify` | `"unknown"` | `[CITED] standpoint/coordinator.py:5054–5056@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Session exists and outcome delivery status is `"unknown"`; calls `_rejoin`. | after input | not stated | no |
| `verify` | `_past_result(outcome.result)` | `[CITED] standpoint/coordinator.py:5058–5060@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `next_context` differs from current lease context or `_live()` is false. | after input | not stated | no |
| `dispatch` | `self.lease_refusal(request)` | `[CITED] standpoint/coordinator.py:5065–5066@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.stopping.is_set()` is true or `self.admits(request)` is false. | no input at all | not stated | no |
| `dispatch` | `"INPUT_UNCERTAIN"` | `[CITED] standpoint/coordinator.py:5071–5072@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `op == PROPOSE` and `self.input_fenced` is true. | before input | not stated | no |
| `dispatch` | `self.lease_refusal(request, check_guest=True)` | `[CITED] standpoint/coordinator.py:5075–5076@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self._live(read_only=op == OBSERVE, follow_program_focus=op == OBSERVE)` is false. | no input at all | not stated | no |
| `matches_replay` | `False` | `[CITED] standpoint/coordinator.py:5084–5085@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.closing.is_set()` is true or `lease` is `None`. | no input at all | not stated | no |
| `matches_replay` | `False`, `"HOLD"`, `"INPUT_UNCERTAIN"` | `[CITED] standpoint/coordinator.py:5089–5092@4b468c5291efde39b51033d6cfc61c14c48cd03c` | While fenced, state not in `{"HOLD", "INPUT_UNCERTAIN"}`, op not `OBSERVE`, or `capabilities.input` not `False`. | no input at all | not stated | no |
| `matches_replay` | `False`, `"AGENT"` | `[CITED] standpoint/coordinator.py:5093–5094@4b468c5291efde39b51033d6cfc61c14c48cd03c` | While not fenced, `self.state != "AGENT"`. | no input at all | not stated | no |
| `matches_replay` | `False` | `[CITED] standpoint/coordinator.py:5097–5101@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Lease denies request, observation missing, identity/expiry mismatch, expired, or frame is `None`. | no input at all | not stated | no |

## 2. Pairs of lines that check the same thing twice

- `4577` and `5071`: both check `self.input_fenced` and return `Outcome(False, "INPUT_UNCERTAIN")` (`dispatch` for `op == PROPOSE` and top of `_propose`).
- `4580` and `5098`: both check `observation.identity` against the expected observation id (`request["context"]["observation_id"]` in `_propose`, `result.get("observation_id")` in `matches_replay`).
- `4582` and `5100`: both check `observation_remaining_ns(observation.expires_ns)` (`<= 0` in `_propose`, `> 0` in `matches_replay`).
- `4690` and `4699`: both check `cancellation.is_set()` and raise `ProgramActionRefused("CANCELLED")` inside `_propose`.
- `4756` and `4826–4827`: both check `browser_raster and result["delivery"].get("reason") in _NATIVE_CANCEL_REASONS` to map refusal to `"CANCELLED"` (also repeated at `5031` in `_rejoin`).
- `4849–4850` and `5029`: both revert `result["status"]` from `"unproved"` to `"unknown"` when unproved recovery cannot advance.
- `4852–4855` and `5022–5025`: both set `result["status"] = "unproved"` and `result["next_action"] = "inspect_session"` for an unadvanced browser unproved outcome.
- `4877–4878` and `4895`: both check `status.get("holder") == "ai" and not self.authority_revoked` (in `_settle_program_window` and `_settle_window_shortcut`).
- `4941–4942` and `4962–4963`: both check `(self.proposal is None or self.proposal is proposal)` and `self.proposals.get(proposal.identity) is proposal` (`_rejoin_lease_admits` and detached branch of `_rejoin`).
- `4965` and `5018`: `_rejoin` calls `self._rejoin_lease_admits(proposal)` both before and after native recovery.
- `4968` and `5055`: both check delivery status `== "unknown"` (`verify` before calling `_rejoin`, and `_rejoin` for non-detached proposals).
- `5065` and `5082` (and `5097`): request admission via `admits(request)` / `lease.admits(request, self.principal)` is checked in `dispatch` and again in `matches_replay`.

## 3. Count and line range

- Row count: 61
- First line read: 4576
- Last line read: 5102
