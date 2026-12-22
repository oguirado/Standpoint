---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: gt-20261222-p700040
key: rules-authority-2620
target: wiki
order: P700040
---

**TL;DR**
- Static audit of `src/authority.rs` lines 2620–3427 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (packet `bench/packets/RULES-004.md`).
- Catalogs every refusal, input stop, invalidation, revocation, disconnection, and uncertainty marker in code order (79 rows).
- Lists duplicate/repeated checks as pairs of line numbers below the table.
- Static analysis only; no opinions, designs, or code changes.

## 1. Refusal, invalidation, and uncertainty sites (`src/authority.rs:2620–3427`)

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `drain_pending` | `input.foreign |= taken` | [CITED] src/authority.rs:2652@4b468c5291efde39b51033d6cfc61c14c48cd03c | `FocusIn` arrives on a `program.foreign` window without `POINTER`, `POINTER_ROOT`, or `NONE` detail | during input | not stated | no |
| `drain_pending` | `"overflow"` (`canvas.invalidate`) | [CITED] src/authority.rs:2662@4b468c5291efde39b51033d6cfc61c14c48cd03c | `#[cfg(test)]` `drained >= RASTER_PENDING_LIMIT` while `windows.canvas` is `Some` | no input at all | exact-limit replay over an empty queue is complete; only a further event loses ordered coverage (2656–2657) | no |
| `drain_pending` | `"event_overflow"` | [CITED] src/authority.rs:2663@4b468c5291efde39b51033d6cfc61c14c48cd03c | `#[cfg(test)]` `drained >= RASTER_PENDING_LIMIT` while `windows.canvas` is `Some` | no input at all | exact-limit replay over an empty queue is complete; only a further event loses ordered coverage (2656–2657) | no |
| `drain_pending` | `"synthetic"` (`canvas.invalidate`) | [CITED] src/authority.rs:2671@4b468c5291efde39b51033d6cfc61c14c48cd03c | `#[cfg(test)]` event has high bit `0x80` set while `windows.canvas` is `Some` | no input at all | not stated | no |
| `drain_pending` | `"overflow"` (`rest.invalidate`) | [CITED] src/authority.rs:2677@4b468c5291efde39b51033d6cfc61c14c48cd03c | `#[cfg(test)]` `drained > RASTER_PENDING_LIMIT` while `windows.rest` is `Some` | no input at all | a flood or a synthetic event is not accounted for in one bounded, ordered drain (2674–2675) | no |
| `drain_pending` | `"synthetic"` (`rest.invalidate`) | [CITED] src/authority.rs:2680@4b468c5291efde39b51033d6cfc61c14c48cd03c | `#[cfg(test)]` event has high bit `0x80` set while `windows.rest` is `Some` | no input at all | a flood or a synthetic event is not accounted for in one bounded, ordered drain (2674–2675) | no |
| `drain_pending` | `event.raw_response_type() & 0x80 != 0 || !observe(&event)` | [CITED] src/authority.rs:2684@4b468c5291efde39b51033d6cfc61c14c48cd03c | event is synthetic (`0x80` bit set) or `observe(&event)` returns `false`; skipped | no input at all | not stated | no |
| `drain_pending` | `windows.lose_raster_coverage()` | [CITED] src/authority.rs:2701@4b468c5291efde39b51033d6cfc61c14c48cd03c | `raster_trial` is `Some` and extent is unknown or hit damage is not excluded by `trial.mask` | no input at all | not stated | no |
| `drain_pending` | `windows.main_lost` | [CITED] src/authority.rs:2718@4b468c5291efde39b51033d6cfc61c14c48cd03c | `DestroyNotify` removes observed `main` window while `windows.program` is `None` | no input at all | not stated | no |
| `drain_pending` | `return Err(e)` | [CITED] src/authority.rs:2751@4b468c5291efde39b51033d6cfc61c14c48cd03c | `PropertyNotify` for `WM_TRANSIENT_FOR` fails `transient_value` with code other than `"stale_target"` | no input at all | not stated | no |
| `drain_pending` | `*geometry += 1` (stale grants) | [CITED] src/authority.rs:2782@4b468c5291efde39b51033d6cfc61c14c48cd03c | `FocusOut` with `NotifyMode::NORMAL` and `NotifyDetail::INFERIOR` matches `windows.child_focus` | after input | stale grants immediately so refresh determines whether receiver stayed inside the same client-owned drawable (2780–2781) | no |
| `drain_pending` | `(input.grabbed, input.held) = (true, true)` | [CITED] src/authority.rs:2794@4b468c5291efde39b51033d6cfc61c14c48cd03c | `FocusOut` with `NotifyMode::GRAB` and `NotifyDetail::INFERIOR` matches unheld `input.receiver` | during input | not stated | no |
| `drain_pending` | `windows.main_lost` | [CITED] src/authority.rs:2811@4b468c5291efde39b51033d6cfc61c14c48cd03c | `ReparentNotify` or `UnmapNotify` affects observed `main` window while `windows.program` is `None` | no input at all | not stated | no |
| `drain_pending` | `"stale_target"` | [CITED] src/authority.rs:2815@4b468c5291efde39b51033d6cfc61c14c48cd03c | `windows.main_lost` is `true` at end of drain | no input at all | not stated | no |
| `same_publication` | `"late_frame"` | [CITED] src/authority.rs:2839@4b468c5291efde39b51033d6cfc61c14c48cd03c | `before != after` publication epochs | no input at all | not stated | no |
| `release` | `"already_released"` | [CITED] src/authority.rs:2842@4b468c5291efde39b51033d6cfc61c14c48cd03c | `credits.remove(frame)` returns `false` | no input at all | not stated | no |
| `restore_watch` | `"watch_restore_failed"` | [CITED] src/authority.rs:2858@4b468c5291efde39b51033d6cfc61c14c48cd03c | re-read `event_mask(x, xid)` does not equal `mask` after `set_watch` | no input at all | not stated | no |
| `WatchRollback::drop` | `x11::disconnect(self.x)` | [CITED] src/authority.rs:2890@4b468c5291efde39b51033d6cfc61c14c48cd03c | restoring `incoming` or `outgoing` watch mask returns an error on drop | no input at all | not stated | no |
| `switch_watch` | `x11::disconnect(x)` | [CITED] src/authority.rs:2907@4b468c5291efde39b51033d6cfc61c14c48cd03c | reading `event_mask(x, id)` for `previous` watch fails | no input at all | not stated | no |
| `switch_watch` | `x11::disconnect(x)` | [CITED] src/authority.rs:2918@4b468c5291efde39b51033d6cfc61c14c48cd03c | `#[cfg(test)]` `rollback.incoming` is `Some` and `LOSE_WATCH_CONNECTION` is `true` | no input at all | not stated | no |
| `switch_watch` | `"watch_restore_failed"` | [CITED] src/authority.rs:2925@4b468c5291efde39b51033d6cfc61c14c48cd03c | `x11::disconnected(x)` is `true` after restoring `previous` watch | no input at all | not stated | no |
| `owned_drawable` | `"foreign_transient"` | [CITED] src/authority.rs:2931@4b468c5291efde39b51033d6cfc61c14c48cd03c | `x11::client_pid(x, id)` returns `None` | no input at all | not stated | no |
| `owned_drawable` | `"foreign_transient"` | [CITED] src/authority.rs:2934@4b468c5291efde39b51033d6cfc61c14c48cd03c | `owners.get(&pid)` returns `None` | no input at all | not stated | no |
| `owned_drawable` | `x11::drawable(...)` | [CITED] src/authority.rs:2935@4b468c5291efde39b51033d6cfc61c14c48cd03c | target drawable fails `x11::drawable` validation | no input at all | not stated | no |
| `own_popups` | `x11::program_popups(...)` | [CITED] src/authority.rs:2941@4b468c5291efde39b51033d6cfc61c14c48cd03c | cover over `w` is not a popup whose process matches `owners` start time | no input at all | refuses any cover other than popups whose process still has the start time `owners` read (2938–2939) | no |
| `checked_focus_program` | `x11::overlapped(...)` | [CITED] src/authority.rs:2956@4b468c5291efde39b51033d6cfc61c14c48cd03c | a window not owned by `members` overlaps `w` | before input | not stated | no |
| `checked_focus_program` | `authority_live()?` | [CITED] src/authority.rs:2959@4b468c5291efde39b51033d6cfc61c14c48cd03c | authority is not live before activating display custody and raising window | before input | not stated | no |
| `checked_focus_program` | `d.activate()?` | [CITED] src/authority.rs:2960@4b468c5291efde39b51033d6cfc61c14c48cd03c | display custody activation fails | before input | not stated | no |
| `checked_focus_program` | `"stale_focus"` | [CITED] src/authority.rs:2966@4b468c5291efde39b51033d6cfc61c14c48cd03c | `#[cfg(test)]` `FAIL_PROGRAM_RAISE` flag is `true` | before input | not stated | no |
| `checked_focus_program` | `authority_live()?` | [CITED] src/authority.rs:2967@4b468c5291efde39b51033d6cfc61c14c48cd03c | authority is not live before `set_input_focus` | before input | not stated | no |
| `checked_focus_program` | `x11::live(x, w, true)?` | [CITED] src/authority.rs:2971@4b468c5291efde39b51033d6cfc61c14c48cd03c | window `w` is not live after `set_input_focus` | before input | not stated | no |
| `checked_focus_program` | `x11::unobscured(x, w)?` | [CITED] src/authority.rs:2972@4b468c5291efde39b51033d6cfc61c14c48cd03c | window `w` is obscured after `set_input_focus` | before input | not stated | no |
| `checked_focus_program` | `"stale_focus"` | [CITED] src/authority.rs:2974@4b468c5291efde39b51033d6cfc61c14c48cd03c | X input focus is not `w.xid` or `revert_to` is not `InputFocus::PARENT` | before input | not stated | no |
| `Binding::holder_name` | `"fenced"` | [CITED] src/authority.rs:2983@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.uncertain` is `true` | no input at all | not stated | no |
| `Binding::unobscured` | `own_popups(...)` | [CITED] src/authority.rs:3036@4b468c5291efde39b51033d6cfc61c14c48cd03c | `x11::unobscured` returned `"drawable_obscured"` and `self.program` is `Some`; non-popup cover refuses | no input at all | refuses every cover except this Program's own popups (3031) | no |
| `Binding::unobscured` | `result` (`x11::unobscured`) | [CITED] src/authority.rs:3038@4b468c5291efde39b51033d6cfc61c14c48cd03c | `x11::unobscured` failed and `self.program` is `None` or code is not `"drawable_obscured"` | no input at all | not stated | no |
| `Binding::retire` | `self.retired = true` | [CITED] src/authority.rs:3042@4b468c5291efde39b51033d6cfc61c14c48cd03c | retires session, invalidates `view` (3044) and `fixture.port` (3047), drops handles, revokes (3054) | no input at all | not stated | no |
| `Binding::revoke` | `self.clipboard = None` | [CITED] src/authority.rs:3057@4b468c5291efde39b51033d6cfc61c14c48cd03c | clears clipboard, browser clipboard (3059), owned world if `uncertain` (3061), revokes publication (3064) | no input at all | not stated | no |
| `Binding::revoke_publication` | `self.dead.raster_trial = None` | [CITED] src/authority.rs:3072@4b468c5291efde39b51033d6cfc61c14c48cd03c | clears `raster_history`, `raster_trial`, `grant`, `program_readback`, editor/viewer/receiver/ax/browser/visual publications | no input at all | final poll may expire after F/G/J; invalidates active collection and discards completed comparison on observation gap (3069–3071) | no |
| `Binding::drain` | `self.revoke()` | [CITED] src/authority.rs:3121@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.program` is `Some` and drain errored or `(geometry, control)` epoch changed | no input at all | not stated | no |
| `Binding::refresh` | `self.retire()` | [CITED] src/authority.rs:3136@4b468c5291efde39b51033d6cfc61c14c48cd03c | `before` is `Some` and `x11::disconnected(&self.x)` is `true` | no input at all | not stated | no |
| `Binding::refresh` | `self.revoke()` | [CITED] src/authority.rs:3138@4b468c5291efde39b51033d6cfc61c14c48cd03c | `before` is `Some` and either `before != after` or `refresh_target` returned an error | no input at all | not stated | no |
| `Binding::refresh_target` | `"retired_session"` | [CITED] src/authority.rs:3143@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.retired` is `true` | no input at all | not stated | no |
| `Binding::refresh_target` | `same_target(&w, &self.w)?` | [CITED] src/authority.rs:3153@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.program` is `None` and re-read witness differs from `self.w` | no input at all | not stated | no |
| `Binding::refresh_target` | `p.witness(...)` | [CITED] src/authority.rs:3157@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.profile` is `Some` and profile witness check fails | no input at all | not stated | no |
| `Binding::refresh_target` | `f.profile.witness(...)` | [CITED] src/authority.rs:3160@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.fixture` is `Some` and fixture profile witness check fails | no input at all | not stated | no |
| `Binding::refresh_target` | `b.profile.witness(...)` | [CITED] src/authority.rs:3163@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.owned_browser` is `Some` and browser profile witness check fails | no input at all | not stated | no |
| `Binding::refresh_target` | `"epoch_exhausted"` | [CITED] src/authority.rs:3172@4b468c5291efde39b51033d6cfc61c14c48cd03c | display revision `stamp.0 == u64::MAX` | no input at all | not stated | no |
| `Binding::refresh_target` | `same_target(&w, &p.main)?` | [CITED] src/authority.rs:3176@4b468c5291efde39b51033d6cfc61c14c48cd03c | `w.xid == main` and witness differs from `p.main` | no input at all | not stated | no |
| `Binding::refresh_target` | `same_target(&w, &self.w)?` | [CITED] src/authority.rs:3178@4b468c5291efde39b51033d6cfc61c14c48cd03c | `w.xid == self.w.xid` (not `main`) and witness differs from `self.w` | no input at all | not stated | no |
| `Binding::refresh_target` | `"stale_focus"` | [CITED] src/authority.rs:3182@4b468c5291efde39b51033d6cfc61c14c48cd03c | `(d.revision, d.focus) != stamp` after re-locking display | no input at all | not stated | no |
| `Binding::refresh_target` | `x11::live(x, &w, true)?` | [CITED] src/authority.rs:3193@4b468c5291efde39b51033d6cfc61c14c48cd03c | window `w` is not live under X server grab | no input at all | not stated | no |
| `Binding::refresh_target` | `"stale_focus"` | [CITED] src/authority.rs:3195@4b468c5291efde39b51033d6cfc61c14c48cd03c | `actual != path` or X input focus differs from `at` | no input at all | not stated | no |
| `Binding::refresh_program_windows` | `windows.retire_retyped_startup(x)?` | [CITED] src/authority.rs:3244@4b468c5291efde39b51033d6cfc61c14c48cd03c | retires startup dialog whose window type changed during startup | no input at all | not stated | no |
| `Binding::refresh_program_windows` | `input.foreign |= ...` | [CITED] src/authority.rs:3254@4b468c5291efde39b51033d6cfc61c14c48cd03c | `windows.input` is `Some`, `top` is `Some`, and focused window PID is not owned | during input | not stated | no |
| `Binding::refresh_program_windows` | `"stale_window"` | [CITED] src/authority.rs:3272@4b468c5291efde39b51033d6cfc61c14c48cd03c | `windows.index(index)` returns `None` for requested selection | before input | not stated | no |
| `Binding::refresh_program_windows` | `"stale_window"` | [CITED] src/authority.rs:3275@4b468c5291efde39b51033d6cfc61c14c48cd03c | `windows.base(x, target)` returns `None` for selected target | before input | not stated | no |
| `Binding::refresh_program_windows` | `"stale_frame"` | [CITED] src/authority.rs:3276@4b468c5291efde39b51033d6cfc61c14c48cd03c | supplied `frame` does not match `self.grant` and epochs, or `(d.revision, d.focus) != p.focus` | before input | not stated | no |
| `Binding::refresh_program_windows` | `"foreign_focus"` | [CITED] src/authority.rs:3284@4b468c5291efde39b51033d6cfc61c14c48cd03c | `top.is_some()` and `focused.is_none()` during window selection | before input | not stated | no |
| `Binding::refresh_program_windows` | `"stale_focus"` | [CITED] src/authority.rs:3285@4b468c5291efde39b51033d6cfc61c14c48cd03c | `p.focus_path(x, owns)? != p.path` during window selection | before input | not stated | no |
| `Binding::refresh_program_windows` | `d.idle()?` | [CITED] src/authority.rs:3286@4b468c5291efde39b51033d6cfc61c14c48cd03c | display custody is not idle during window selection | before input | not stated | no |
| `Binding::refresh_program_windows` | `"modal_blocks_window"` | [CITED] src/authority.rs:3287@4b468c5291efde39b51033d6cfc61c14c48cd03c | `x11::owned_modal(x, base.xid, owns)? != target` | before input | not stated | yes (modal window) |
| `Binding::refresh_program_windows` | `"stale_target"` | [CITED] src/authority.rs:3306@4b468c5291efde39b51033d6cfc61c14c48cd03c | no live root in `windows.live` resolves to a selected base | no input at all | not stated | no |
| `Binding::refresh_program_windows` | `"stale_window"` | [CITED] src/authority.rs:3318@4b468c5291efde39b51033d6cfc61c14c48cd03c | `windows.live.get(&target)` returns `None` | no input at all | not stated | no |
| `Binding::refresh_program_windows` | `same_target(&w, known)?` | [CITED] src/authority.rs:3319@4b468c5291efde39b51033d6cfc61c14c48cd03c | re-read drawable `w` differs from `known` in `windows.live` | no input at all | not stated | no |
| `Binding::refresh_program_windows` | `same_target(&base, known)?` | [CITED] src/authority.rs:3323@4b468c5291efde39b51033d6cfc61c14c48cd03c | re-read drawable `base` differs from `known` in `windows.live` | no input at all | not stated | no |
| `Binding::refresh_program_windows` | `"stale_focus"` | [CITED] src/authority.rs:3343@4b468c5291efde39b51033d6cfc61c14c48cd03c | startup `handoff` is `Some` and `with_focus` is `false` | no input at all | only one focused primary follows startup; refusal leaves binding on dialog so later reads prove next window again (3340–3342) | yes (primary / dialog) |
| `Binding::refresh_program_windows` | `"stale_target"` | [CITED] src/authority.rs:3344@4b468c5291efde39b51033d6cfc61c14c48cd03c | startup handoff target is not `base`, not succeeded by `w`, or not `x11::primary` | no input at all | only one focused primary follows startup; refusal leaves binding on dialog so later reads prove next window again (3340–3342) | yes (primary / dialog) |
| `Binding::refresh_program_windows` | `"ambiguous_window"` | [CITED] src/authority.rs:3353@4b468c5291efde39b51033d6cfc61c14c48cd03c | replacement startup root has another live non-unselected base window | no input at all | only the one focused primary of the pinned process follows startup (3340) | yes (primary) |
| `Binding::refresh_program_windows` | `d.idle()?` | [CITED] src/authority.rs:3358@4b468c5291efde39b51033d6cfc61c14c48cd03c | display custody is not idle before rehome or selection focus | before input | not stated | no |
| `Binding::refresh_program_windows` | `x11::owned_pixels(...)` | [CITED] src/authority.rs:3359@4b468c5291efde39b51033d6cfc61c14c48cd03c | target pixels are not owned by `owns` before rehome or selection focus | before input | not stated | no |
| `Binding::refresh_program_windows` | `x11::program_popups(...)` | [CITED] src/authority.rs:3363@4b468c5291efde39b51033d6cfc61c14c48cd03c | unproved cover blocks `w` (settlement allows tooltips/live windows; focusing still refuses foreign cover) | before input | tooltip can cover a window opened under the pointer; focusing below still refuses any foreign cover (3360–3361) | yes (tooltip) |
| `Binding::refresh_program_windows` | `moved?` (`checked_focus_program`) | [CITED] src/authority.rs:3371@4b468c5291efde39b51033d6cfc61c14c48cd03c | `checked_focus_program` returns an error when moving focus to `w` | before input | not stated | no |
| `Binding::refresh_program_windows` | `"stale_focus"` | [CITED] src/authority.rs:3375@4b468c5291efde39b51033d6cfc61c14c48cd03c | `with_focus` is `true` and `path.first()` is not `target` | before input | not stated | no |
| `Binding::select_program_window` | `"retired_session"` | [CITED] src/authority.rs:3413@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.retired` is `true` | before input | not stated | no |
| `Binding::select_program_window` | `"not_program"` | [CITED] src/authority.rs:3414@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.dead.program` is `None` | before input | not stated | no |
| `Binding::select_program_window` | `self.holder.ai()?` | [CITED] src/authority.rs:3415@4b468c5291efde39b51033d6cfc61c14c48cd03c | lease holder is not `Holder::Ai` | before input | not stated | no |
| `Binding::select_program_window` | `"delivery_uncertain"` | [CITED] src/authority.rs:3416@4b468c5291efde39b51033d6cfc61c14c48cd03c | `self.uncertain` is `true` | before input | not stated | no |
| `Binding::select_program_window` | `self.revoke()` | [CITED] src/authority.rs:3419@4b468c5291efde39b51033d6cfc61c14c48cd03c | unconditionally revokes after `refresh_program_windows` and `drain` | after input | not stated | no |

Note on helper predicate: `window_moved` (`[CITED] src/authority.rs:2823-2837@4b468c5291efde39b51033d6cfc61c14c48cd03c`) does not itself refuse or invalidate; it classifies ten literal fault codes (`"unjoined_effect"`, `"late_frame"`, `"window_not_viewable"`, `"stale_focus"`, `"focus_mismatch"`, `"stale_target"`, `"stale_window"`, `"stale_geometry"`, `"drawable_obscured"`, `"modal_blocks_window"`) as poll refusals that a window opening, closing, or taking focus can cause.

## 2. Places that check the same thing twice (pairs of lines)

- `2659` and `2676`: drain event count compared against `RASTER_PENDING_LIMIT` (once `>=` for `windows.canvas`, once `>` for `windows.rest`, both under `#[cfg(test)]`).
- `2668` and `2679`: synthetic event bit `event.raw_response_type() & 0x80 != 0` checked for `windows.canvas` and again for `windows.rest` (both under `#[cfg(test)]`).
- `2668` and `2684`: synthetic event bit `event.raw_response_type() & 0x80 != 0` checked for test invalidation and again to skip processing in the loop.
- `2718` and `2811`: `windows.main_lost |= windows.program.is_none() && ... == main` (once in `DestroyNotify`, once in `ReparentNotify`/`UnmapNotify`).
- `2959` and `2967`: `authority_live()?` called twice inside `checked_focus_program` (before `d.activate()`/`configure_window` and again before `set_input_focus`).
- `2956` and `2972`: overlap/obscuration checked before raising (`x11::overlapped` at `2956`) and again after `set_input_focus` (`x11::unobscured` at `2972`).
- `3143` and `3413`: `require(!self.retired, "retired_session")?` checked in `Binding::select_program_window` (`3413`) and in `Binding::refresh_target` (`3143`).
- `3275` and `3318`: selected `target` presence checked via `windows.base(x, target)` (`3275`, `"stale_window"`) and via `windows.live.get(&target)` (`3318`, `"stale_window"`).
- `3286` and `3358`: `d.idle()?` called twice in `Binding::refresh_program_windows` (once when `select.is_some()` at `3286`, and again when `rehome || select.is_some()` at `3358`).
- `3319` and `3323`: `same_target(&w, known)?` and `same_target(&base, known)?` both run in `Binding::refresh_program_windows` when `base` is in `windows.live` (the same check runs twice if `w.xid == base.xid`).
- `3363` and `2956`: `Binding::refresh_program_windows` calls `x11::program_popups` (`3363`) and then `checked_focus_program` (`3367`), which immediately calls `x11::overlapped` (`2956`).

## 3. Count and range

- **Row count:** 79
- **First line read:** `2620`
- **Last line read:** `3427`
