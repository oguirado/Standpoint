---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: run-20261222-220945-p700540
key: rules-coordinator-4040
target: wiki
order: P700540
---

# Rules that refuse, stop accepting input, or mark uncertain/unproved — `standpoint/coordinator.py` lines 4040–4575

Source: `[CITED] standpoint/coordinator.py:4040@4b468c5291efde39b51033d6cfc61c14c48cd03c` to `[CITED] standpoint/coordinator.py:4575@4b468c5291efde39b51033d6cfc61c14c48cd03c` (read via `bench/packets/RULES-054.md`).

## 1. Table of refusal, stop, and uncertain/unproved places

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `_observe` | `_hold("observe", "capture_unavailable", "observe", retry_after_ms=50)` | 4044 | Startup capture exists and is not done yet. | no input at all | not stated | no |
| `_observe` | `ParentDeadline` | 4073 | Native capture stopped or refused at the parent allowance, leaving no frame. | no input at all | Traced span is attributed as a discarded capture (comment at line 4074–4075). | no |
| `_observe` | `_hold("observe", "capture_unavailable", "observe", retry_after_ms=50)` | 4081 | Frame is `None` after the capture attempt. | no input at all | not stated | no |
| `_observe` | `"foreign native frame"` | 4090 | Frame host, session, or unfenced control epoch mismatches lease and session. | no input at all | not stated | no |
| `_observe` | `browser_input` (`False`) | 4097 | Input is fenced, or neither compact nor `include is None` nor `"targets" in include`. | before input | not stated | no |
| `_observe` | `can_execute` (`False`) | 4099 | Allocation lacks callable `execute_decision` or input is fenced. | before input | not stated | no |
| `_observe` | `raster` (`False`) | 4119 | Not target-bearing/compact, window is `None`, or neither `can_execute` nor `browser_raster`. | before input | not stated | yes, `Program` (comment at line 4117) |
| `_observe.can_save` | `ProgramActionRefused` (`return False`) | 4135 | `_save_delta(document, text)` raises `ProgramActionRefused`. | before input | not stated | no |
| `_observe` | `"Chrome settlement frame cannot be reused"` | 4145 | Reused frame lacks `self.browser.handoff` or `document_id` changed. | no input at all | not stated | yes, `Chrome` |
| `_observe` | `"js_dialog_open"` | 4151 | `browser_modal` is truthy on the browser. | no input at all | not stated | no |
| `_observe` | `"download_unproved"` | 4153 | `self.browser.download_blocked` is `True`. | no input at all | not stated | no |
| `_observe` | `raise` (`ValueError`) | 4157 | Browser `observe()` raised `ValueError` while reusing a retained frame. | no input at all | not stated | no |
| `_observe` | `"snapshot_limit"`, `"invalid_snapshot"` | 4160 | Browser `observe()` raised `ValueError` with code in `{"snapshot_limit", "invalid_snapshot"}`. | no input at all | not stated | no |
| `_observe` | `raise` (`ValueError`) | 4162 | Browser `observe()` raised `ValueError` unless input is fenced and code is `"delivery_uncertain"`. | no input at all | not stated | no |
| `_observe` | `can_execute` (`False`) | 4163 | `browser_input` is false or no browser target has actions. | before input | not stated | no |
| `_observe` | `raster` (`False`) | 4165 | Browser modal open, no `document_id`, binding mismatch, or tab not selected. | before input | not stated | no |
| `_observe` | `can_type` (`actions=[]`) | 4203 | Save As chooser entry unfocused, wrong frame, AX not ready, or raster text false. | before input | not stated | yes, Save As chooser (`_save_as_window`) |
| `_observe.click_filter` | `"control_readback_unavailable"` | 4216 | `controls` is `None` when filtering a click target. | before input | not stated | no |
| `_observe.click_filter` | `controls.click_refusal(target, calculator=readback.calculator)` | 4217 | `controls.click_refusal` returns a refusal reason for the target. | before input | not stated | yes, `calculator` (`readback.calculator`) |
| `_observe` | `"description_unavailable"` | 4309 | Publishing JSON description to `self.images` raises `OSError` or `ValueError`. | no input at all | not stated | no |
| `_observe` | `self.lease_refusal(request, check_guest=True)` | 4312 | Lease not live, or fenced and frame `control_epoch` differs from status epoch. | no input at all | not stated | no |
| `_observe` | `Outcome(False, "STALE_FRAME")` | 4325 | Re-read window no longer equals the window read for this observation. | no input at all | not stated | no |
| `_observe` | `_hold("observe", "capture_deadline_exceeded", "observe")` | 4327 | Monotonic clock reached or passed `publish_deadline`. | no input at all | not stated | no |
| `_observe` | `Outcome(False, "STALE_FRAME")` | 4330 | Retained frame expired or `control_epoch` is no longer current authority. | no input at all | not stated | no |
| `_observe` | `self.lease_refusal(request)` | 4359 | `ParentDeadline` raised while `self.closing` or `self.stopping` is set. | no input at all | not stated | no |
| `_observe` | `_hold("observe", "capture_deadline_exceeded", "observe")` | 4361 | `ParentDeadline` raised while not closing or stopping. | no input at all | A Program read stopped at the parent allowance; frame is disposed (comment at line 4360). | yes, `Program` (comment at line 4360) |
| `_current_observation` | `False` | 4373 | Observation frame is `None` or observation expiry time has passed. | before input | not stated | no |
| `_current_observation` | `False` (equality check) | 4381 | Re-read window no longer equals `observation.window`. | before input | not stated | no |
| `_current_observation` | `False` (`ParentDeadline`) | 4383 | `ParentDeadline` raised while re-reading the window. | before input | not stated | no |
| `_current_observation` | `raise` / `False` (`OSError`, `ValueError`) | 4387 | Window read raised `OSError` or `ValueError` (re-raised if `retry_busy` and transient). | before input | not stated | no |
| `_browser_input_failure` | `Outcome(code in {"CANCELLED", "INPUT_UNCERTAIN"}, code, result, evidence, detail)` | 4398 | Browser input failed with `code` and delivery `reason` (default `code.lower()`). | after input | not stated | no |
| `_delivered_unproved` | `result["status"] == "unproved"` | 4405 | Delivered Program `type` or clipboard action has status `"unproved"`. | after input | not stated | no |
| `_delivered_unproved` | `True` (delivered unproved) | 4406 | Delivered action is browser, native decision, or Program interaction. | after input | not stated | no |
| `_input_window` | `"foreign Program input window"` | 4427 | Readback reply fails frame ID, host, session, sequence, epoch, or sha256 checks. | after input | Leaving window and keyboard grab both add to the ACK epoch (comment at line 4421). | yes, `Program` |
| `_input_window` | `"unsettled Program window"` | 4433 | Window moved again across all 3 readback attempts. | after input | The Program moved again; only another join can follow it (comment at line 4431). | yes, `Program` |
| `_advance_unproved` | `False` | 4439 | Lease `control_epoch` no longer equals proposal's original `control_epoch`. | after input | not stated | no |
| `_advance_unproved` | `False` | 4449 | `self._current_authority(epoch)` is false. | after input | not stated | no |
| `_advance_unproved` | `WINDOW_CHANGED` | 4451 | Active window `xid` after input differs from original `xid`. | after input | not stated | no |
| `_uncertain_input` | `Outcome(True, "INPUT_UNCERTAIN", result, evidence, detail)` | 4462 | Marks input outcome as `"INPUT_UNCERTAIN"` with stage and optional reason. | after input | not stated | no |
| `_unproved` | `Outcome(False, "UNPROVED", result, evidence, dict(stage=stage, reason=reason))` | 4470 | Browser action effect unproved; fallback reason `"independent_effect_unproved"`. | after input | not stated | no |
| `_unproved` | `Outcome(False, "UNPROVED", result, evidence, detail)` | 4477 | Non-browser action effect unproved; fallback reason `"independent_effect_unproved"`. | after input | not stated | no |
| `_raster_point` | `InvalidRequest(-32602, "/action/kind", "unavailable", "action offered by this observation")` | 4482 | Observation does not offer raster actions. | before input | not stated | no |
| `_raster_point` | `InvalidRequest(-32602, "/action/region", "out_of_bounds", "region inside the frame")` | 4485 | Action region is `None` or outside frame bounds. | before input | not stated | no |
| `_raster_point` | `InvalidRequest(-32602, "/action/mark_id", "unknown_target", "mark from this observation", "observe_again")` | 4488 | `mark_id` is not a visual target in `observed.targets`. | before input | not stated | no |
| `_raster_point` | `InvalidRequest(-32602, "/action/mark_id", "invalid_context", "live visual mark", "observe_again")` | 4493 | `observed.frame.resolve_mark(mark)` raises `OSError`, `ValueError`, or `AttributeError`. | before input | not stated | no |
| `_raster_point` | `InvalidRequest(-32602, f"{path}/{axis}", "out_of_bounds", "coordinate inside the frame")` | 4498 | Coordinate `x` or `y` (action or drag endpoints) is outside `[0, limit)`. | before input | not stated | no |
| `_observation_allows` | `False` | 4511 | Clipboard action has region, wrong expectation kind, or not in `clipboard_actions`. | before input | not stated | no |
| `_observation_allows` | `False` | 4514 | Modal is open and action kind is not `"key"`. | before input | not stated | no |
| `_observation_allows` | `False` | 4518 | Browser `"key"` not allowed for modal/non-modal, select key, or edit key. | before input | not stated | no |
| `_observation_allows` | `False` | 4521 | `select_window` requested when not a Program or `observed.windows` is `None`. | before input | not stated | no |
| `_observation_allows` | `False` | 4526 | Raster action missing width, height, or region. | before input | not stated | no |
| `_observation_allows` | `False` | 4528 | Raster action region is outside frame bounds. | before input | not stated | no |
| `_observation_allows` | `False` | 4533 | Raster action point (or drag endpoint) is outside `[0, limit)`. | before input | not stated | no |
| `_observation_allows` | `False` | 4535 | Window-shortcut `key_visible` when not a Program or `observed.windows` is `None`. | before input | not stated | no |
| `_observation_allows` | `False` | 4539 | Browser `tab_key` command uses keysym not in `tab_shortcuts`. | before input | not stated | no |
| `_observation_allows` | `False` | 4543 | Program raster action kind not in `observed.program_raster_actions`. | before input | not stated | no |
| `_observation_allows` | `False` | 4545 | `observed.raster` is false or allocation lacks callable execute method. | before input | not stated | no |
| `_observation_refusal` | `Outcome(False, "UNSUPPORTED_CAPABILITY", ... "browser_raster_not_offered")` | 4553 | Browser raster action when raster not offered, no modal, tab, or visual edit. | before input | not stated | no |
| `_observation_refusal` | `Outcome(False, "UNSUPPORTED_CAPABILITY", ... program_click_refusals.get(target))` | 4557 | Click target exists in `observed.targets` and has a recorded refusal reason. | before input | not stated | no |
| `propose` | `return outcome` (no successor view) | 4570 | Refusal was sent, frame unspent, no successor wanted, fenced, or authority changed. | before input | Refusal before frame claim leaves frame usable unless admission spent token (comment at line 4568). | no |

## 2. Places that check the same thing twice (pairs of lines)

- `4485` and `4528` (`[CITED] standpoint/coordinator.py:4485@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] standpoint/coordinator.py:4528@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both check `box_in_bounds(tuple(region[key] for key in _REGION_KEYS), width, height)`.
- `4498` and `4533` (`[CITED] standpoint/coordinator.py:4498@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] standpoint/coordinator.py:4533@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both check `0 <= value < limit` for `x`/`y` coordinates (action and drag `from`/`to` endpoints) against `width`/`height`.
- `4482` and `4545` (`[CITED] standpoint/coordinator.py:4482@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] standpoint/coordinator.py:4545@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both check `observed.raster`.
- `4482` and `4549` (`[CITED] standpoint/coordinator.py:4482@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] standpoint/coordinator.py:4549@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both check `observed.raster`.
- `4328` and `4372` (`[CITED] standpoint/coordinator.py:4328@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] standpoint/coordinator.py:4372@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both check `observation_remaining_ns(...) <= 0`.
- `4324` and `4381` (`[CITED] standpoint/coordinator.py:4324@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] standpoint/coordinator.py:4381@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both re-read the window and compare equality against the observation's window.
- `4442` and `4448` (`[CITED] standpoint/coordinator.py:4442@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] standpoint/coordinator.py:4448@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both check `self._current_authority(epoch)` inside `_advance_unproved`.
- `4329` and `4571` (`[CITED] standpoint/coordinator.py:4329@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] standpoint/coordinator.py:4571@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both check `self._current_authority(...)` on the control epoch.
- `4099` and `4545` (`[CITED] standpoint/coordinator.py:4099@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] standpoint/coordinator.py:4545@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both check `callable(getattr(self.allocation, execute, None))` (`execute_decision` at 4099, `execute_raster` at 4101, and either at 4544–4545).
- `4521` and `4535` (`[CITED] standpoint/coordinator.py:4521@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] standpoint/coordinator.py:4535@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both check `self.kind == "program" and observed.windows is not None`.
- `4536` and `4551` (`[CITED] standpoint/coordinator.py:4536@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] standpoint/coordinator.py:4551@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both call `OwnedBrowser.tab_command(observed, action)`.
- `4540` and `4552` (`[CITED] standpoint/coordinator.py:4540@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] standpoint/coordinator.py:4552@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both call `OwnedBrowser.visual_edit(observed, action, region)`.
- `4513` and `4550` (`[CITED] standpoint/coordinator.py:4513@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] standpoint/coordinator.py:4550@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both check `observed.browser_modal`.
- `4182` and `4203` (`[CITED] standpoint/coordinator.py:4182@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] standpoint/coordinator.py:4203@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both check `isinstance(native_ax, dict) and native_ax.get("frame_id") == metadata["frame_id"]` (`frame_id` local at 4199).
- `4044` and `4081` (`[CITED] standpoint/coordinator.py:4044@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] standpoint/coordinator.py:4081@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both return `_hold("observe", "capture_unavailable", "observe", retry_after_ms=50)`.
- `4327` and `4361` (`[CITED] standpoint/coordinator.py:4327@4b468c5291efde39b51033d6cfc61c14c48cd03c`, `[CITED] standpoint/coordinator.py:4361@4b468c5291efde39b51033d6cfc61c14c48cd03c`): both return `_hold("observe", "capture_deadline_exceeded", "observe")`.

## 3. Count and range

- **Row count:** 60
- **First line read:** 4040
- **Last line read:** 4575
