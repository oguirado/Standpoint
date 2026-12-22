---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: run-20261222-p700530-g1
key: rules-coordinator-3496
target: wiki
order: P700530
---

Static audit of `standpoint/coordinator.py` lines 3496 to 4039 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` from `bench/packets/RULES-053.md`.
Total refusal, input-stop, uncertain, or unproved sites listed: **40**.
First line read: **3496**. Last line read: **4039**.
No designs, opinions, or proposed edits are included.

## 1. Refusal, input-stop, uncertain, and unproved sites

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `open` | `"CANCELLED"` | `[CITED] standpoint/coordinator.py:3500@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3500-3504) | `self.stopping` is set before allocation begins. | no input at all | not stated | no |
| `open` | `"native custody is not held by the agent"` | `[CITED] standpoint/coordinator.py:3516@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Native status `holder` is not `"ai"` after session open. | no input at all | not stated | no |
| `open` | `"transport closed during open"` | `[CITED] standpoint/coordinator.py:3517@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.stopping` is set after session open and status check. | no input at all | not stated | no |
| `open` | `"transport closed during open"` | `[CITED] standpoint/coordinator.py:3526@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.stopping` is set after readiness check and viewer start. | no input at all | not stated | no |
| `open` | `"refused"` | `[CITED] standpoint/coordinator.py:3532@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3532-3537) | Open failed with `child_stderr_tail` in `native_program` for browser or program. | no input at all | Comment: resident returns structured fault after Program rollback; rollback failure replaces it with cleanup fault. | yes: `browser`, `program` |
| `open` | `"REFUSED"` | `[CITED] standpoint/coordinator.py:3538@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3538-3539) | Exception during open when `self.kind` is `"receiver"`. | no input at all | not stated | no |
| `open` | `prerequisite.code or code` (`"LAUNCH_FAILED"` fallback) | `[CITED] standpoint/coordinator.py:3540@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3540-3545) | Exception cause is `LaunchPrerequisiteError`. | no input at all | not stated | no |
| `open` | `_DISPLAY_OPEN_REASONS[prerequisite.code]` | `[CITED] standpoint/coordinator.py:3546@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3546-3549) | Exception cause is `DisplayRangeExhausted`. | no input at all | not stated | no |
| `open` | `"VM_IDENTITY_UNPROVED"` | `[CITED] standpoint/coordinator.py:3576@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3576-3577) | Exception during non-receiver/browser/program open when `error_detail` is `None`. | no input at all | not stated | yes: `vm` (else branch) |
| `open` | `replace(cleaned, error_detail=detail)` | `[CITED] standpoint/coordinator.py:3580@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3580-3581) | `self.close()` after open failure did not return ok. | no input at all | not stated | no |
| `open` | `"CANCELLED"` | `[CITED] standpoint/coordinator.py:3582@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3582-3583) | `self.stopping` is set after open failure and clean close. | no input at all | not stated | no |
| `open` | `_capacity_hold(detail["stage"], detail["reason"])` | `[CITED] standpoint/coordinator.py:3584@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3584-3585) | `DisplayRangeExhausted` during open after clean close. | no input at all | not stated | no |
| `open` | `code` (`"LAUNCH_FAILED"` fallback) | `[CITED] standpoint/coordinator.py:3586@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3528, 3550-3573, 3586) | Any other open exception after clean close, not stopping or exhausted. | no input at all | not stated | yes: `browser` (3550), `program` (3552) |
| `open` | `"VISUAL_ONLY"` | `[CITED] standpoint/coordinator.py:3601@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3595-3597, 3601) | `_program_open_readiness` returned a non-`None` `limitation`. | no input at all | not stated | no |
| `_program_open_readiness` | `"unavailable"` (returns `ax["reason"]`) | `[CITED] standpoint/coordinator.py:3625@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3625-3626) | `gedit` `ax_readiness` is `"unavailable"`. | no input at all | not stated | yes: `gedit` |
| `_program_open_readiness` | `_editor_startup_unready(None)` | `[CITED] standpoint/coordinator.py:3633@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3633-3634) | Monotonic clock already at or past editor startup deadline. | no input at all | Comment: open response deadline is parent allowance; readiness, capture, and AX reads inherit earlier of the two. | yes: `gedit` |
| `_program_open_readiness` | `_editor_startup_unready(progress.failure)` | `[CITED] standpoint/coordinator.py:3656@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3644-3656) | Readiness wait timed out without focus proved in budget. | no input at all | Comment: a known failure survives a timeout while capture or frame retirement drains. | yes: `gedit` |
| `_with_view` | `"REFUSED"`, `"UNCERTAIN_OUTCOME"`, `"UNPROVED"`, `"browser_observe"`, `"inspect_session"` | `[CITED] standpoint/coordinator.py:3692@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3692-3700) | Successor observe failed with `UNCERTAIN_OUTCOME` or browser attachment lost, not unsent refusal. | after input | not stated | yes: `browser_observe` |
| `close` | `"INPUT_UNCERTAIN"` | `[CITED] standpoint/coordinator.py:3779@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3779-3780, 3785-3786, 3788-3789) | `self.input_uncertain` is set or `self.state` is `"INPUT_UNCERTAIN"` during close. | no input at all | not stated | no |
| `close` | `"CLEANUP_UNPROVED"` | `[CITED] standpoint/coordinator.py:3792@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3792-3797) | `self.allocation.close()` did not return `True` or raised an exception. | no input at all | not stated | no |
| `_observe_target_page` | `"STALE_FRAME"` | `[CITED] standpoint/coordinator.py:3845@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3845-3847) | `_target_pages_current(observed)` is false or `pages` is `None`. | no input at all | not stated | no |
| `_observe_target_page` | `"STALE_FRAME"` | `[CITED] standpoint/coordinator.py:3850@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3850-3851) | Cursor `index` is `None`, authority changed, or observation is not current. | no input at all | not stated | no |
| `_observe_target_page` | `"STALE_FRAME"` | `[CITED] standpoint/coordinator.py:3855@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3855-3856) | Cached page missing and `observed.frame` is `None`. | no input at all | not stated | no |
| `_observe_target_page` | `_observe_refusal(error)` | `[CITED] standpoint/coordinator.py:3860@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3860-3862) | `pages.read` raised `ValueError` mapped to a refusal. | no input at all | not stated | no |
| `_observe_target_page` | `"STALE_FRAME"` | `[CITED] standpoint/coordinator.py:3864@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3864-3866) | `page` is `None`, authority changed, or view/observation ceased to be current. | no input at all | not stated | no |
| `_observe_text` | `"UNSUPPORTED_CAPABILITY"`, `"browser_required"` | `[CITED] standpoint/coordinator.py:3877@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3877-3879) | `self.browser` is `None`. | no input at all | not stated | yes: `browser` |
| `_observe_text` | `"STALE_FRAME"` | `[CITED] standpoint/coordinator.py:3880@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3880-3881) | `_view_current(observed)` is false before calling `browser_text`. | no input at all | not stated | no |
| `_observe_text` | `"UNCERTAIN_OUTCOME"` -> `"REFUSED"` | `[CITED] standpoint/coordinator.py:3888@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3885-3890) | `browser_text` raised `ValueError`; reclassified to `"REFUSED"` if `rc == 2`. | no input at all | Comment: a read sends nothing, so its native refusal leaves nothing uncertain. | yes: `browser_observe` |
| `_observe_text` | `"STALE_FRAME"` | `[CITED] standpoint/coordinator.py:3891@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3891-3892) | `_view_current(observed)` is false after calling `browser_text`. | no input at all | not stated | no |
| `_observe_text` | `"REFUSED"`, `"text_changed"` | `[CITED] standpoint/coordinator.py:3895@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3895-3897) | Returned text `sha256` differs from stored `self.text_sha256`. | no input at all | not stated | no |
| `_observe_text` | `"REFUSED"`, `"text_page_absent"` | `[CITED] standpoint/coordinator.py:3898@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3898-3899) | Requested `page` exceeds `read["pages"]`. | no input at all | not stated | no |
| `_with_text` | `"unavailable"`, `"browser_required"` | `[CITED] standpoint/coordinator.py:3908@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3908-3909) | `self.browser` is `None`. | no input at all | Message: only a Browser page has it; Program has ocr and serial VM has text_screen. | yes: `Browser`, `Program`, `serial VM` |
| `_with_text` | `"unavailable"`, `"container_of_earlier_view"` | `[CITED] standpoint/coordinator.py:3910@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3910-3912) | `"container"` is present in `request["args"]` on a new view. | no input at all | Comment: the new view retired the one that issued this ID. | no |
| `_with_text` | `"unavailable"`, `"deadline"` | `[CITED] standpoint/coordinator.py:3913@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3913-3914) | Remaining time before view deadline is below `_TEXT_ROOM_SECONDS`. | no input at all | Docstring: new view is worth its reply without the text. | no |
| `_with_text` | `"unavailable"` (reason from `_observe_text`) | `[CITED] standpoint/coordinator.py:3919@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3917-3921) | Nested `_observe_text(request)` returned not ok. | no input at all | Docstring: new view is worth its reply without the text. | no |
| `_observe_view` | `"drawable_obscured"` (or `_observe_refusal` reason) | `[CITED] standpoint/coordinator.py:3951@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3951-3959) | `_observe(request)` raised `ValueError` mapped to a refusal. | no input at all | not stated | yes: `program` (3952) |
| `_observe_view` | `_program_observe_failure(error)` | `[CITED] standpoint/coordinator.py:3961@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3961-3962) | Non-refusal `ValueError` with no browser and `self.kind == "program"`. | no input at all | not stated | yes: `program` |
| `_observe_view` | `_observe_failure(error)` | `[CITED] standpoint/coordinator.py:3964@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3964-3965) | Browser `ValueError` whose `code` is not in `_BROWSER_RECAPTURE`. | no input at all | not stated | yes: `_BROWSER_RECAPTURE` |
| `_observe_view` | `_observe_refusal(error) or _observe_failure(error)` | `[CITED] standpoint/coordinator.py:3973@4b468c5291efde39b51033d6cfc61c14c48cd03c` (3973-3974) | `ValueError` during the single fresh recapture `_observe(request)`. | no input at all | Comment: a rotated document can justify one fresh capture; successor must pass native join. | no |
| `_await_visual` | `_observe_refusal(error) or _observe_failure(error)` | `[CITED] standpoint/coordinator.py:4017@4b468c5291efde39b51033d6cfc61c14c48cd03c` (4017-4018) | `ValueError` during bounded visual-settlement recapture `_observe(request)`. | no input at all | not stated | no |

## 2. Pairs of lines that check the same thing twice

- `(3500, 3517)` and `(3517, 3526)` and `(3526, 3582)`: `self.stopping.is_set()` checked repeatedly during `open` (`3517` and `3526` use the exact same `require` message `"transport closed during open"`).
- `(3547, 3560)`: `_DISPLAY_OPEN_REASONS` membership/lookup checked both for `DisplayRangeExhausted` (`3546-3547`) and for `raw in _DISPLAY_OPEN_REASONS` inside the `program` branch (`3560-3561`).
- `(3846, 3865)`: `self._target_pages_current(observed)` checked before and after `pages.read(...)` in `_observe_target_page`.
- `(3850, 3864)`: `not self._current_authority(epoch) or not self._current_observation(observed)` checked before and after `pages.read(...)` in `_observe_target_page`.
- `(3846, 3850)`: `_target_pages_current` invokes `_view_current` (checking `observed is self.observation` and `control_epoch` equality at `3835`/`3839`), while `3850` checks `_current_authority(epoch)` and `_current_observation(observed)` (repeated together at `3864-3865`).
- `(3877, 3908)`: `self.browser is None` returning `"browser_required"` checked in both `_observe_text` and `_with_text`.
- `(3880, 3891)`: `not self._view_current(observed)` returning `"STALE_FRAME"` checked before and after `self.browser.session.browser_text(...)` in `_observe_text`.
- `(3974, 4018)`: `except ValueError as error: return _observe_refusal(error) or _observe_failure(error)` appears identically in `_observe_view` and `_await_visual`.
- `(4003, 4010)`: `now >= ready_by` / `deadline - now <= reserve` checked before and after `self.closing.wait(_VISUAL_READY_PAUSE)` (alongside `self.closing.is_set() or self.stopping.is_set()` in `settled` at `3987` and at `4009`).

## 3. Count and range read

- **Row count:** 40
- **First line read:** 3496
- **Last line read:** 4039
