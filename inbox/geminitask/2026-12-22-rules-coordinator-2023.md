---
kind: doc
agent: geminitask
model: gemini-2.5-pro
role: auditor
env: container-x86_64
run: gt-p700500-20261222-f82b
key: rules-coordinator-2023
target: wiki
order: P700500
---

Static audit of `standpoint/coordinator.py` lines 2023 to 2565 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c`, listing every place the code refuses, stops accepting input, or marks something uncertain or unproved.

## 1. Complete table

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `execute` | `UNSUPPORTED_CAPABILITY`, `reason="unsupported_capability"` | [CITED] `standpoint/coordinator.py:2041@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Tab key shortcut is absent from observed browser tab shortcuts. | before input | not stated | no |
| `execute` | `UNSUPPORTED_CAPABILITY`, `reason="unsupported_capability"` | [CITED] `standpoint/coordinator.py:2049@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Expectation kind mismatches expected kind, or action kind is unsupported. | before input | not stated | no |
| `execute` | `UNSUPPORTED_CAPABILITY`, `reason="unsupported_capability"` | [CITED] `standpoint/coordinator.py:2053@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Modal blocks non-key action, or key is not allowed, select, or edit. | before input | not stated | yes (`modal`) |
| `execute` | `REFUSED`, `reason="download_unproved"`, `delivery_reason="download_unproved"` | [CITED] `standpoint/coordinator.py:2055@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Click targets an element id listed in `observation.download_targets`. | before input | not stated | no |
| `execute` | `STALE_FRAME` | [CITED] `standpoint/coordinator.py:2067@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Matching target count in `observation.targets` is not exactly one. | before input | not stated | yes (`select`, `dialog`) |
| `execute` | `CANCELLED` | [CITED] `standpoint/coordinator.py:2076@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `cancellation.is_set()` is true before sending `browser_input`. | before input | not stated | no |
| `execute` | `raise` | [CITED] `standpoint/coordinator.py:2082@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `ValueError` from `browser_input` lacks string code or is not a native refusal. | during input | not stated | no |
| `execute` | `CANCELLED` | [CITED] `standpoint/coordinator.py:2085@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Native refusal code from `browser_input` is `custody_unavailable`. | during input | not stated | no |
| `execute` | `REFUSED`, `reason=code`, `delivery_reason=code` (`code == "download_unproved"`) | [CITED] `standpoint/coordinator.py:2087@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Native refusal code from `browser_input` is `download_unproved`. | during input | not stated | no |
| `execute` | `REFUSED`, `reason=code`, `delivery_reason=code`, `next_action="observe"` (`code == "deadline"`) | [CITED] `standpoint/coordinator.py:2089@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Native refusal code is `deadline` and deadline expired before send. | before input | not stated | no |
| `execute` | `REFUSED`, `reason=code`, `delivery_reason=code`, `next_action="inspect_session"` (`code == "retired_session"`) | [CITED] `standpoint/coordinator.py:2092@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Native refusal code from `browser_input` is `retired_session`. | during input | not stated | no |
| `execute` | `REFUSED`, `reason=code`, `delivery_reason=code`, `next_action=retry` (`code in {"unproved_browser_popup", "browser_tooltip_overlap", "js_dialog_open"}`) | [CITED] `standpoint/coordinator.py:2102@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Native refusal is popup, tooltip overlap, or JS dialog open pre-input. | before input | Nothing was typed; resident parks pointer on inert margin when proved so fresh observation can retry. | yes (`popup`, `tooltip`, `js_dialog`) |
| `execute` | `REFUSED`, `reason=prepress`, `delivery_reason=prepress` (`code == "cdp_read_failed"`) | [CITED] `standpoint/coordinator.py:2105@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Native click refusal code is `cdp_read_failed` with a `prepress` value. | before input | not stated | yes (`CDP`) |
| `execute` | `REFUSED`, `reason=reason`, `delivery_reason=code` (`code in _BROWSER_OPTION_REFUSALS or code == "browser_effect_already_present"`) | [CITED] `standpoint/coordinator.py:2109@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Native select target receives option refusal or `browser_effect_already_present`. | during input | not stated | yes (`select`) |
| `execute` | `STALE_FRAME`, `reason=reason`, `delivery_reason=prepress or reason` (`code in _BROWSER_INPUT_STALE`) | [CITED] `standpoint/coordinator.py:2112@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Native refusal code is in `_BROWSER_INPUT_STALE`. | during input | not stated | no |
| `execute` | `REFUSED`, `reason=code`, `delivery_reason=code` (`clipboard and code != "delivery_uncertain"`) | [CITED] `standpoint/coordinator.py:2115@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Clipboard action hits a native refusal other than `delivery_uncertain`. | during input | not stated | no |
| `execute` | `UNSUPPORTED_CAPABILITY`, `reason=code` (`code in _UNSUPPORTED`) | [CITED] `standpoint/coordinator.py:2117@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Native refusal code from `browser_input` is in `_UNSUPPORTED`. | during input | not stated | no |
| `execute` | `raise` | [CITED] `standpoint/coordinator.py:2118@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Remaining unmapped native refusal `ValueError` is re-raised. | during input | not stated | no |
| `execute` | `"foreign Chrome settlement"` | [CITED] `standpoint/coordinator.py:2122@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Settlement proof mismatches frame id, positive sequence, or action target. | after input | not stated | yes (`Chrome`) |
| `execute` | `effect.get("kind") == "unproved"` (`diagnostic = reason`) | [CITED] `standpoint/coordinator.py:2144@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Clipboard effect is `unproved`; valid diagnostic reason is recorded. | after input | not stated | no |
| `execute` | `effect.get("kind") == "unproved"` (`diagnostic = reason`) | [CITED] `standpoint/coordinator.py:2200@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Click or key effect is `unproved`; valid diagnostic reason is recorded. | after input | not stated | no |
| `_SessionExecutor.submit` | `"session executor is shut down"` | [CITED] `standpoint/coordinator.py:2233@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `submit` is called after `shutdown` set `self._closed`. | no input at all | Serialize session work without making a stalled adapter an interpreter exit dependency. | no |
| `SessionActor.snapshot` | `"CLEANUP_UNPROVED"` | [CITED] `standpoint/coordinator.py:2309@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.cleanup_timed_out` is true and state is not `CLOSED`. | no input at all | not stated | no |
| `SessionActor.snapshot` | `"CLOSING"` | [CITED] `standpoint/coordinator.py:2311@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.closing` is set and state is `AGENT`, `HUMAN`, `HOLD`, or `INPUT_UNCERTAIN`. | no input at all | not stated | no |
| `SessionActor.snapshot` | `"BUSY"` | [CITED] `standpoint/coordinator.py:2313@4b468c5291efde39b51033d6cfc61c14c48cd03c` | State is `AGENT` and `self.pending_jobs` is nonzero. | no input at all | not stated | no |
| `SessionActor.admits` | `return False` | [CITED] `standpoint/coordinator.py:2329@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-close op arrives while closing, `CLOSED`, or `CLEANUP_UNPROVED`. | no input at all | not stated | no |
| `SessionActor.admits` | `return False` | [CITED] `standpoint/coordinator.py:2331@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.lease` is `None`. | no input at all | not stated | no |
| `SessionActor.lease_refusal` | `"session_closed"` | [CITED] `standpoint/coordinator.py:2340@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.state` equals `CLOSED`. | no input at all | not stated | no |
| `SessionActor.lease_refusal` | `"session_closing"` | [CITED] `standpoint/coordinator.py:2342@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Session is closing, stopping, or in `CLEANUP_UNPROVED`. | no input at all | not stated | no |
| `SessionActor.lease_refusal` | `"human_return_pending"`, `"await_return"` | [CITED] `standpoint/coordinator.py:2344@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.state` equals `HUMAN`. | no input at all | not stated | no |
| `SessionActor.lease_refusal` | `"guest_vmm_exited"` | [CITED] `standpoint/coordinator.py:2356@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `check_guest` sees `PreparedVmHandle` launcher process exited or missing. | no input at all | not stated | yes (`PreparedVmHandle` / guest VMM) |
| `SessionActor.lease_refusal` | `"superseded_context"`, `"observe"` | [CITED] `standpoint/coordinator.py:2363@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Positive request `control_epoch` is older than current published `AGENT` lease epoch. | no input at all | not stated | no |
| `SessionActor.lease_refusal` | `"lease_unavailable"` | [CITED] `standpoint/coordinator.py:2364@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Fallback when no earlier lease refusal condition matches. | no input at all | not stated | no |
| `SessionActor._status` | `"foreign native status"` | [CITED] `standpoint/coordinator.py:2396@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Native status is not a dict, mismatches session/host, or lacks positive epoch. | no input at all | not stated | no |
| `SessionActor._native_custody` | `self.authority_revoked = True` | [CITED] `standpoint/coordinator.py:2416@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Holder is `human` or un-fenced `fenced`, or `take_epoch` exceeds lease epoch. | no input at all | not stated | no |
| `SessionActor._native_custody` | `"HUMAN"` / `"HOLD"` | [CITED] `standpoint/coordinator.py:2419@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority is revoked, or holder is not `ai` without active native input fence. | no input at all | not stated | no |
| `SessionActor._live` | `return False` | [CITED] `standpoint/coordinator.py:2424@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Session is closing, stopping, or `self.lease` is `None`. | no input at all | not stated | no |
| `SessionActor._live` | `"INPUT_UNCERTAIN"` | [CITED] `standpoint/coordinator.py:2437@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Lease or fenced read holds while `input_fenced` and `input_uncertain` are true. | after input | not stated | no |
| `SessionActor._live` | `"HOLD"` | [CITED] `standpoint/coordinator.py:2441@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority revoked or lease/fenced read fails; sets `HOLD` when `holder_is_ai`. | no input at all | not stated | no |
| `SessionActor.resume` | `"human_return_unproved"`, `"await_return"` | [CITED] `standpoint/coordinator.py:2462@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Closing/stopping, non-AI holder, fenced input, or invalid/mismatched `human_return` epochs. | no input at all | not stated | no |
| `SessionActor.resume` | `"INPUT_UNCERTAIN"` | [CITED] `standpoint/coordinator.py:2465@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.input_fenced` is true and `self._owns_fence(self.proposal)` is false. | after input | not stated | no |
| `SessionActor.resume` | `"INPUT_UNCERTAIN"` | [CITED] `standpoint/coordinator.py:2469@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `dispatch_count` is non-int or `(status, count)` not delivered/1 or not_sent/0. | after input | not stated | no |
| `SessionActor.resume` | `"human_return_unproved"`, `"await_return"` | [CITED] `standpoint/coordinator.py:2473@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Delivered non-VM proposal has `take_epoch <= lease.control_epoch + 1`. | after input | A take cannot occupy the epoch consumed by the original dispatch. | yes (`vm`) |
| `SessionActor.resume` | `"human_return_unproved"`, `"await_return"` | [CITED] `standpoint/coordinator.py:2479@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `verify_human_return(status)` raises `OSError`, `ValueError`, `KeyError`, or `TypeError`. | no input at all | not stated | no |
| `SessionActor.resume` | `"human_return_unproved"`, `"await_return"` | [CITED] `standpoint/coordinator.py:2484@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Post-verify status is closing/stopping, non-AI, fenced, or changed return/epoch. | no input at all | not stated | no |
| `SessionActor._native_digest` | `"missing native VM run"` | [CITED] `standpoint/coordinator.py:2516@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.kind == "vm"` and `run_id_native` is missing or blank. | before input | not stated | yes (`VM`) |
| `SessionActor._native_digest` | `"foreign native VM proposal"` | [CITED] `standpoint/coordinator.py:2522@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.kind == "vm"` and proposal body differs from expected VM proposal dict. | before input | not stated | yes (`VM`) |
| `SessionActor._native_digest` | `"missing native run"` | [CITED] `standpoint/coordinator.py:2526@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-VM session and `allocation.run_id` is missing or blank. | before input | not stated | no |
| `SessionActor._native_digest` | `"foreign issued editable"` | [CITED] `standpoint/coordinator.py:2533@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Program type or bound `ctrl+s` targets an `element_id` other than `None` or `edit-<frame_id>`. | before input | not stated | no |
| `SessionActor._native_digest` | `"foreign native proposal"` | [CITED] `standpoint/coordinator.py:2541@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-VM proposal body differs from expected native proposal dict. | before input | not stated | no |

## 2. Places that check the same thing twice

- `(2054, 2086)` — `download_unproved` refusal checked against `observation.download_targets` before input (line 2054) and again when `browser_input` returns `code == "download_unproved"` (line 2086).
- `(2146, 2202)` — `re.fullmatch(r"[a-z][a-z0-9_]{0,63}", reason)` for `effect.get("kind") == "unproved"` repeated in the clipboard branch (lines 2144–2147) and click/key branch (lines 2200–2203).
- `(2156, 2206)` — `wire.sha256(before) and wire.sha256(after) and before == observation.document_id and before != after` repeated in `tab_command` (line 2156) and `document_changed` (line 2206).
- `(2308, 2328)` — `CLEANUP_UNPROVED` checked in `snapshot` (line 2308) and `admits` (line 2328).
- `(2310, 2328)` — `self.closing.is_set()` checked in `snapshot` (line 2310) and `admits` (line 2328).
- `(2328, 2341)` — `self.closing.is_set()` and `self.state == "CLEANUP_UNPROVED"` checked in `admits` (line 2328) and `lease_refusal` (line 2341).
- `(2328, 2339)` — `self.state == "CLOSED"` checked in `admits` (line 2328) and `lease_refusal` (line 2339).
- `(2341, 2423)` — `self.closing.is_set() or self.stopping.is_set()` checked in `lease_refusal` (line 2341) and `_live` (line 2423).
- `(2456, 2481)` — `closing`, `stopping`, `holder != "ai"`, `input_fenced is not False`, and `control_epoch` equality with `returned["control_epoch"]` checked before `verify_receiver` (lines 2456–2462) and again after `verify_receiver` (lines 2481–2484).
- `(2516, 2526)` — `require(isinstance(run, str) and bool(run.strip()), ...)` checked separately for VM (`run_id_native`, line 2516) and non-VM (`run_id`, line 2526).
- `(2522, 2541)` — `require(body == expected, ...)` checked separately for VM (line 2522) and non-VM (line 2541).

## 3. Count and range

- **Row count:** 50
- **First line read:** 2023
- **Last line read:** 2565
