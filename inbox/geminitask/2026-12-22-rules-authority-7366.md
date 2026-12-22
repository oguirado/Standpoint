---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: gt-8a470a3fdfa6
key: rules-authority-7366
target: wiki
order: P700110
---

Source: `src/authority.rs` lines 7366 to 8145 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (packet `bench/packets/RULES-011.md`).

All citations below are static analysis `[CITED] src/authority.rs:<line>@4b468c5291efde39b51033d6cfc61c14c48cd03c`.

## 1. Rules that refuse, stop accepting input, or mark uncertain/unproved

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `request` | `authority_live()?` | 7374 | Authority deadline is no longer live for non-Close/Detach operations | no input at all | not stated | no |
| `request` (`OpenAct`) | `"invalid_run"` | 7393 | `run` fails `crate::action::valid_id(&run)` | no input at all | not stated | no |
| `request` (`OpenAct`) | `"missing session"` | 7400 | `info["session"]` is not a string | no input at all | not stated | no |
| `request` (`OpenAct`) | `authority_live()?` | 7402 | Authority deadline is no longer live inside `OpenAct` setup closure | no input at all | not stated | no |
| `request` (`OpenAct`) | `"invalid_document"` | 7415 | `info["output_path"]` is not a string | no input at all | not stated | no |
| `request` (`OpenAct`) | `Fault::cleanup` | 7431 | `self.close(id, true, None)` fails while unwinding failed setup | no input at all | not stated | no |
| `request` (`OpenFixture`) | `"invalid_run"` | 7442 | `run` fails `crate::action::valid_id(&run)` | no input at all | not stated | no |
| `request` (`OpenFixture`) | `"invalid_arguments"` | 7444 | `title` is empty | no input at all | not stated | no |
| `request` (`OpenFixture`) | `self.require_display_available(n)?` | 7446 | Display number `n` is not available | no input at all | not stated | no |
| `request` (`OpenFixture`) | `self.admit_owned()?` | 7447 | Owned session admission fails (deadline or 8-session live+pending limit) | no input at all | not stated | no |
| `request` (`OpenFixture`) | `"session_limit"` | 7448 | `self.live.len() >= 8` | no input at all | not stated | no |
| `request` (`OpenFixture`) | `"missing CDP pipe"` | 7463 | `port` is `None` after `owned.open_fixture` succeeds | no input at all | not stated | yes (CDP) |
| `request` (`OpenFixture`) | `require_child_room(Duration::from_secs(3))?` | 7464 | Fewer than 3 seconds remain for child operation before `port.ready` | no input at all | not stated | no |
| `request` (`OpenFixture`) | `authority_live()?` | 7467 | Authority deadline is no longer live after `profile.confirm` | no input at all | not stated | no |
| `request` (`OpenFixture`) | `Fault::cleanup(format!("{e}; {clean}"))` | 7485 | Open failed and rollback/cleanup also failed | no input at all | not stated | no |
| `request` (`OpenFixture`) | `authority_live()` | 7501 | Authority deadline expired after publishing before `start_run` | no input at all | not stated | no |
| `request` (`OpenFixture`) | `Fault::cleanup` | 7502 | `self.close(&id, true, None)` fails after post-publish failure | no input at all | not stated | no |
| `request` (`FocusProgram`) | `"foreign_host"` | 7513 | `host != self.incarnation` | before input | not stated | no |
| `request` (`Propose \| Rejoin`) | `"proposal_requires_journal"` | 7519 | Operation is `Propose` or `Rejoin` | before input | not stated | no |
| `request` (`Open`) | `self.require_display_available(n)?` | 7522 | Display number `n` is not available | no input at all | not stated | no |
| `request` (`Open`) | `self.admit_owned()?` | 7523 | Owned session admission fails (deadline or 8-session live+pending limit) | no input at all | not stated | no |
| `request` (`Open`) | `"session_limit"` | 7524 | `self.live.len() >= 8` | no input at all | not stated | no |
| `request` (`Open`) | `"invalid_seed"` | 7525 | `seed.len() > 4096` | no input at all | not stated | no |
| `request` (`Open`) | `authority_live()?` | 7532 | Authority deadline is no longer live after `owned.open` and `watch` | no input at all | not stated | no |
| `request` (`Open`) | `Fault::cleanup(clean)` | 7549 | `owned.rollback()` failed after open error | no input at all | not stated | no |
| `request` (`ViewStatus`) | `b.uncertain = true` | 7624 | `b.receiver_status()` returns an error | no input at all | not stated | no |
| `request` (`ViewStatus`) | `status["input_fenced"] = json!(true)` | 7627 | `b.uncertain && matches!(b.holder, Holder::Ai)` | no input at all | not stated | no |
| `request` (`HumanControl \| HumanInput`) | `"invalid_control_channel"` | 7644 | Operation is `HumanControl` or `HumanInput` | before input | not stated | no |
| `request` (`Key`) | `"unsupported_chord"` | 7673 | Chord is `"Up"` or `"Down"` and `b.receiver.is_none()` | before input | not stated | no |
| `request` (`Key`) | `"invalid_window_index"` | 7680 | Suffix after `"select_window:"` fails to parse | before input | not stated | no |
| `request` (`Key`) | `"unsupported_chord"` | 7685 | Chord is `"ctrl+n"` or `"ctrl+shift+n"` and `b.dead.program.is_none()` | before input | not stated | no |
| `request` (`Key`) | `"unsupported_chord"` | 7695 | Chord did not match earlier branches and `chord != "ctrl+s"` | before input | not stated | no |
| `request` (`Cancel`) | `"already_terminal"` | 7706 | No active `b.grant` whose id matches `frame` | no input at all | not stated | no |
| `request` (`Cancel`) | `b.revoke_publication()` | 7709 | Cancels current observation publication (comment: does not revoke copied selection) | no input at all | copied selection is preserved per comment at line 7708; publication revocation reason not stated | no |
| `request` (`Release`) | `"invalid_credit_channel"` | 7712 | Operation is `Release` | no input at all | not stated | no |
| `observation` | `"retired_session"` | 7724 | `session` not found in `self.live` | no input at all | not stated | no |
| `observation` | `try_lock_fault` | 7733 | `binding.try_lock()` fails for `Observation::View` | no input at all | not stated | no |
| `observation` | `deadline_lock(&binding)?` | 7735 | Locking `binding` fails or hits deadline for non-View observation | no input at all | not stated | no |
| `observation` | `authority_live()?` | 7737 | Authority deadline is no longer live after locking binding | no input at all | not stated | no |
| `observation` | `"unsupported_capability"` | 7748 | Provider session requests observation kind not mapped to a capability | no input at all | not stated | no |
| `observation` | `"unsupported_capability"` | 7750 | Provider does not allow mapped capability | no input at all | not stated | no |
| `observation` | `b.revoke()` | 7751 | Unconditionally revokes when `b.provider.is_some()` | no input at all | not stated | no |
| `observation` | `"view_credit_exhausted"` | 7754 | `Observation::View` while `b.view_credit.is_some()` | no input at all | not stated | no |
| `observation` | `b.holder.ai()?` | 7761 | Current holder is not AI for non-View, non-ProgramReadback observation | no input at all | not stated | no |
| `observation` | `authority_live()?` | 7767 | Authority deadline is no longer live after `b.fixture_read` | no input at all | not stated | no |
| `observation` | `ax.revoke()` | 7780 | `Observation::Frame` when `b.ax` is `Some` | no input at all | not stated | no |
| `observation` | `"retired_session"` | 7788 | `b.retired` is true for `ViewerWidget` or `Guest` | no input at all | not stated | no |
| `observation` | `"delivery_uncertain"` | 7789 | `b.uncertain` is true for `ViewerWidget` or `Guest` | no input at all | not stated | no |
| `observation` | `"viewer_required"` | 7793 | `b.viewer` is `None` for `ViewerWidget` or `Guest` | no input at all | not stated | no |
| `observation` | `"frame_credit_exhausted"` | 7795 | `Observation::Guest` while `b.credits.len() >= 2` | no input at all | not stated | no |
| `observation` | `require_child_room(viewer_observe_cap(&viewer.registration))?` | 7797 | Not enough deadline room for viewer observe cap | no input at all | not stated | no |
| `observation` | `"viewer_required"` | 7810 | `b.viewer` is `None` inside closure after `viewer_guard` | no input at all | not stated | no |
| `observation` | `"sequence_exhausted"` | 7814 | `sequence.checked_add(1)` overflows for `Observation::Guest` | no input at all | not stated | no |
| `observation` | `require_child_room(Duration::from_secs(3))?` | 7815 | Fewer than 3 seconds remain before `viewer.publish` | no input at all | not stated | no |
| `observation` | `authority_live()?` | 7831 | Authority deadline is no longer live after `b.viewer_guard()` | no input at all | not stated | no |
| `observation` | `b.retire()` | 7840 | `ViewerWidget` or `Guest` fails with `e.code != "deadline"` | no input at all | not stated | no |
| `observation` | `b.viewer.as_mut().unwrap().revoke()` | 7842 | `Guest` fails with `e.code == "deadline"` after `published_sequence` was set | no input at all | not stated | no |
| `observation` | `"retired_session"` | 7847 | `b.retired` is true for `Profile`, `Checkbox`, or browser observe | no input at all | not stated | no |
| `observation` | `"delivery_uncertain"` | 7848 | `b.uncertain` is true for `Profile`, `Checkbox`, or browser observe | no input at all | not stated | no |
| `observation` | `same_publication(before, (b.geometry, b.control))?` | 7854 | Geometry or control changed during `Observation::Profile` projection | no input at all | not stated | no |
| `observation` | `authority_live()?` | 7855 | Authority deadline is no longer live at end of `Observation::Profile` | no input at all | not stated | no |
| `observation` | `require_child_room(Duration::from_secs(3))?` | 7861 | Fewer than 3 seconds remain before `ax.observe` | no input at all | not stated | no |
| `observation` | `"ax_required"` | 7865 | `b.ax` is `None` for `Observation::Checkbox` | no input at all | not stated | no |
| `observation` | `same_publication(epoch, (b.geometry, b.control))` | 7869 | Geometry or control changed during `Observation::Checkbox` | no input at all | not stated | no |
| `observation` | `authority_live()` | 7869 | Authority deadline expired during `Observation::Checkbox` | no input at all | not stated | no |
| `observation` | `b.revoke()` | 7871 | `same_publication` or `authority_live()` failed during `Observation::Checkbox` | no input at all | not stated | no |
| `observation` | `b.revoke()` | 7878 | Provider lacks `Capability::ToggleWithEffect`; also clears `target` and `element_id` | no input at all | not stated | no |
| `observation` | `"observation_only"` | 7887 | `b.profile.is_some()` on browser observe path | no input at all | not stated | no |
| `observation` | `"browser_required"` | 7891 | `b.browser` is `None` on browser observe path | no input at all | not stated | no |
| `observation` | `require_child_room(Duration::from_secs(2))?` | 7892 | Fewer than 2 seconds remain before `browser.observe` | no input at all | not stated | no |
| `observation` | `authority_live()?` | 7894 | Authority deadline is no longer live after `browser.observe` | no input at all | not stated | no |
| `release_credit` | `"retired_session"` | 7907 | `id` not found in `self.live` | no input at all | not stated | no |
| `release_credit` | `Fault::runtime` | 7909 | `binding.lock()` fails (poisoned) | no input at all | not stated | no |
| `release_credit` | `release(&mut b.credits, &frame)?` | 7915 | Frame credit not found in `b.credits` (and not `b.view_credit`) | no input at all | not stated | no |
| `release_credit` | `b.revoke()` | 7918 | Unconditionally revokes when `b.provider.is_some()` | no input at all | not stated | no |
| `binding` | `"retired_session"` | 7926 | `id` not found in `self.live` | no input at all | not stated | no |
| `binding` | `try_lock_fault` | 7929 | `binding.try_lock()` fails | no input at all | not stated | no |
| `input` | `"act_requires_proposal"` | 7943 | `b.editor.is_some()` or (`b.visual.is_some()` and `b.owned_browser.is_none()`) | before input | not stated | no |
| `uncertain` | `b.uncertain = true` | 7951 | Called for a live session whose binding lock succeeds | during input | not stated | no |
| `uncertain` | `b.revoke()` | 7952 | Called immediately after setting `b.uncertain = true` | during input | not stated | no |
| `close` | `"wrong_custody"` | 7964 | Retired session `retired.owned != owned` | no input at all | not stated | no |
| `close` | `"retired_session"` | 7976 | Retired session with `epoch` has neither `close_epoch` nor `control_epoch` | no input at all | not stated | no |
| `close` | `"stale_lease"` | 7977 | Retired session `epoch_at_close != epoch` | no input at all | not stated | no |
| `close` | `"wrong_custody"` | 7982 | Pending session closed with `owned == false` | no input at all | not stated | no |
| `close` | `"stale_lease"` | 7984 | Pending session `pending.close_epoch != epoch` | no input at all | not stated | no |
| `close` | `Fault::cleanup` | 7992 | Pending session `rollback()` or `close()` fails | no input at all | not stated | no |
| `close` | `"retired_session"` | 8008 | `s` not found in `self.live` (nor `retired`, nor `pending`) | no input at all | not stated | no |
| `close` | `"wrong_custody"` | 8009 | Live entry `entry.owned != owned` | no input at all | not stated | no |
| `close` | `"session_busy"` | 8014 | Live binding `try_lock()` returns `WouldBlock` | no input at all | not stated | no |
| `close` | `"wrong_custody"` | 8016 | Live binding `b.owned.is_some() != owned` | no input at all | not stated | no |
| `close` | `"stale_lease"` | 8021 | `epoch` given and not (`(holder == "ai" \|\| (!owned && holder == "fenced")) && b.control == epoch`) | no input at all | not stated | no |
| `close` | `b.retire()` | 8027 | Live session is retired during close | no input at all | not stated | no |
| `close` | `Fault::cleanup(e)` | 8055 | Live owned `rollback()` or `finish_with()` fails | no input at all | not stated | no |
| `admit_owned` | `authority_live()?` | 8105 | Authority deadline is no longer live before optional `retry_rollback()` | no input at all | not stated | no |
| `admit_owned` | `authority_live()?` | 8109 | Authority deadline is no longer live after optional `retry_rollback()` | no input at all | not stated | no |
| `admit_owned` | `"session_limit"` | 8110 | `self.live.len() + self.pending.len() >= 8` | no input at all | not stated | no |

## 2. Places that check the same thing twice (pairs of lines)

- `7374` and `7402`: `authority_live()?` checked at entry to `request` and again inside `OpenAct` setup closure (after `self.request(Open { ... })`).
- `7374` and `7467`: `authority_live()?` checked at entry to `request` and again inside `OpenFixture` check closure.
- `7467` and `7501`: `authority_live()?` checked at end of `OpenFixture` check closure and again after `self.publish(...)`.
- `7374` and `7532`: `authority_live()?` checked at entry to `request` and again inside `Open` after `owned.open` and `watch`.
- `7447` (`8110`) and `7448`: `self.admit_owned()?` checks `self.live.len() + self.pending.len() < 8` (`"session_limit"`), followed immediately by `require(self.live.len() < 8, "session_limit")?` in `OpenFixture`.
- `7523` (`8110`) and `7524`: `self.admit_owned()?` checks `self.live.len() + self.pending.len() < 8` (`"session_limit"`), followed immediately by `require(self.live.len() < 8, "session_limit")?` in `Open`.
- `8105` and `8109`: `authority_live()?` checked twice in `admit_owned` (before and after optional `retry_rollback()`).
- `7393` and `7442`: `require(crate::action::valid_id(&run), "invalid_run")?` in `OpenAct` and `OpenFixture`.
- `7737` and `7767`: `authority_live()?` checked after lock acquisition and again after `fixture_read` in `Observation::Fixture`.
- `7737` and `7831`: `authority_live()?` checked after lock acquisition and again after `viewer_guard` in `Observation::ViewerWidget | Guest`.
- `7737` and `7855`: `authority_live()?` checked after lock acquisition and again after `b.refresh()` / `same_publication` in `Observation::Profile`.
- `7737` and `7869`: `authority_live()?` checked after lock acquisition and again after `ax.observe` and `b.refresh()` in `Observation::Checkbox`.
- `7737` and `7894`: `authority_live()?` checked after lock acquisition and again after `browser.observe` in the remaining browser observation path.
- `7793` and `7810`: `b.viewer` checked for `None` (`"viewer_required"`) before the closure and again inside the closure.
- `7788` and `7847`: `require(!b.retired, "retired_session")?` in `Observation::ViewerWidget | Guest` and again on the fallback observation path.
- `7789` and `7848`: `require(!b.uncertain, "delivery_uncertain")?` in `Observation::ViewerWidget | Guest` and again on the fallback observation path.
- `7724` and `7788`: `"retired_session"` checked by `self.live.get(&session)` lookup and again via `!b.retired` for `ViewerWidget | Guest`.
- `7724` and `7847`: `"retired_session"` checked by `self.live.get(&session)` lookup and again via `!b.retired` on the fallback observation path.
- `7797` and `7815`: `require_child_room(...)` called twice in `Observation::Guest`.
- `8009` and `8016`: `"wrong_custody"` checked on `entry.owned == owned` and immediately again on `b.owned.is_some() == owned`.
- `7964` and `7982`: `"wrong_custody"` checked on retired and pending branches of `close`.
- `7977` and `7984`: `"stale_lease"` checked on retired and pending branches of `close`.
- `7984` and `8021`: `"stale_lease"` checked on pending and live branches of `close`.

## 3. Count and line range

- Row count: 96
- First line read: 7366
- Last line read: 8145
