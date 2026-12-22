---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: gt-p700150-r1
key: rules-authority-10281
target: wiki
order: P700150
---

**TL;DR:** Static audit of `src/authority.rs` lines 10281 to 10999 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (packet `bench/packets/RULES-015.md`). Found 60 refusal, stop, revoke, fallback, or unproved-state sites across `RasterFence::note`, `RasterWake`, `canvas` (`#[cfg(test)]`), `overlap::Verdict` (`#[cfg(test)]`), and `overlap::strayed` (`#[cfg(test)]`). One constant defined outside the packet was verified at the same commit: `CHILD_DEADLINE` = `"child_deadline"` (`src/authority.rs:64@4b468c5291efde39b51033d6cfc61c14c48cd03c`), and the impl enclosing line 10281 is `impl RasterFence` (`src/authority.rs:10211@4b468c5291efde39b51033d6cfc61c14c48cd03c`).

## 1. Refusal, stop, uncertainty, and veto sites

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `RasterFence::note` | `self.dirty \|= hit` | `[CITED] src/authority.rs:10283-10288@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Unmap, Map, Reparent, Destroy, Configure, or Visibility event targets `self.drawable` | after input | not stated | no |
| `RasterFence::note` | `self.dirty \|= hit` | `[CITED] src/authority.rs:10289-10303@4b468c5291efde39b51033d6cfc61c14c48cd03c` | DAMAGE event is from another drawable or rectangle intersects `self.region` | after input | comment lines 10292-10293: child coordinates cannot be excluded using parent's R | no |
| `RasterWake::replay` | `b.revoke(); replay?;` | `[CITED] src/authority.rs:10346-10348@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `drain_pending` returns an error | after input | not stated | no |
| `RasterWake::replay` | `"unjoined_effect"` | `[CITED] src/authority.rs:10346-10349@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `(b.geometry, b.control)` epoch changed during `drain_pending` replay | after input | not stated | no |
| `RasterWake::retry` | `covered = false` | `[CITED] src/authority.rs:10381-10386@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Fence missing or `!region`, so `watch.wait` runs instead of `wait_region` | after input | comment lines 10382-10383: `HoverDamage` consumes off-point paint without exposing extent | no |
| `RasterWake::retry` | `b.dead.lose_raster_coverage()` | `[CITED] src/authority.rs:10398-10400@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `!covered` or `signal == RasterSignal::Lost` | after input | not stated | no |
| `RasterWake::retry` | `canvas.invalidate("lost_coverage"); self.damage = None;` | `[CITED] src/authority.rs:10401-10407@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `signal == RasterSignal::Lost` | after input | not stated | no |
| `RasterWake::retry` | `CHILD_DEADLINE` (`"child_deadline"`) -> `Ok(false)` | `[CITED] src/authority.rs:10414-10416@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `authority_live()` fails with `CHILD_DEADLINE` | after input | not stated | no |
| `RasterWake::retry` | `authority_live()` error | `[CITED] src/authority.rs:10414-10416@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `authority_live()` fails with code other than `CHILD_DEADLINE` | after input | not stated | no |
| `canvas::probe_room` | `false` | `[CITED] src/authority.rs:10434-10436@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `Instant::now() + OBSERVE * (legs as u32)` is not before `end` | no input at all | comment lines 10430-10431: keeps full serial hover, stability windows, and final join | no |
| `canvas::disarmed` | `"canvas_coverage"` | `[CITED] src/authority.rs:10450-10451@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `state(b).audit.taint.is_some()` when canvas cannot arm | before input | comment lines 10447-10448: revoked canvas cannot arm | no |
| `canvas::disarmed` | `Ok(false)` | `[CITED] src/authority.rs:10452-10454@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `state(b).audit.taint` is `None` when canvas cannot arm | before input | comment lines 10447-10448: ordinary executor owes full serial dwell inside deadline | no |
| `canvas::calibrate` | `Ok(false)` | `[CITED] src/authority.rs:10469-10471@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `state(b).points(&x)?` returns `None` | before input | not stated | no |
| `canvas::calibrate` | `window.check()?` | `[CITED] src/authority.rs:10478@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Step window check fails before calibration leg | before input | not stated | no |
| `canvas::calibrate` | `disarmed(b)` | `[CITED] src/authority.rs:10480-10482@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `!probe_room(probe_end, legs)` before leg drain and lock | before input | not stated | no |
| `canvas::calibrate` | `CHILD_DEADLINE` (`"child_deadline"`) -> `disarmed(b)` | `[CITED] src/authority.rs:10487-10490@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `deadline_display_lock` fails with `CHILD_DEADLINE` | before input | not stated | no |
| `canvas::calibrate` | `d.idle()?` | `[CITED] src/authority.rs:10492@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Display is not idle under server grab | before input | not stated | no |
| `canvas::calibrate` | `b.holder.ai()?` | `[CITED] src/authority.rs:10493@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Holder AI check fails under server grab | before input | not stated | no |
| `canvas::calibrate` | `"not_program"` | `[CITED] src/authority.rs:10494-10497@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `b.program` is `None` | before input | not stated | no |
| `canvas::calibrate` | `"stale_focus"` | `[CITED] src/authority.rs:10498@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `(d.revision, d.focus)` differs from `program.focus` | before input | not stated | no |
| `canvas::calibrate` | `program.pixels(&x, &b.w, owned)?` | `[CITED] src/authority.rs:10501@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Program pixel ownership check fails | before input | not stated | no |
| `canvas::calibrate` | `x11::unobscured(&x, &b.w)?` | `[CITED] src/authority.rs:10502@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Target window is not unobscured | before input | not stated | no |
| `canvas::calibrate` | `x11::input_idle(&x, main)?` | `[CITED] src/authority.rs:10504@4b468c5291efde39b51033d6cfc61c14c48cd03c` | X11 input idle probe fails | before input | not stated | no |
| `canvas::calibrate` | `"input_state_changed"` | `[CITED] src/authority.rs:10516-10522@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Pointer off-screen, mask nonzero, unexpected `pointer.child`, or key pressed | before input | not stated | no |
| `canvas::calibrate` | `"canvas_coverage"` -> `Ok(false)` | `[CITED] src/authority.rs:10524-10527@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `canvas.identity` fails with `"canvas_coverage"` | before input | not stated | no |
| `canvas::calibrate` | `Ok(false)` | `[CITED] src/authority.rs:10529-10532@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `!canvas.available()` after sample | before input | comment line 10530: previous leg ended on paint or changed pixels | no |
| `canvas::calibrate` | `"invalid_grant"` | `[CITED] src/authority.rs:10533-10541@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Frame uncredited, grant missing/epoch mismatch, `b.retired`, or `b.uncertain` | before input | not stated | no |
| `canvas::calibrate` | `guard.recheck(..., GuardPhase::BeforeMotion)?` | `[CITED] src/authority.rs:10542@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Visual guard recheck fails before motion | before input | not stated | no |
| `canvas::calibrate` | `condition.check(&x, &b.w)?` | `[CITED] src/authority.rs:10543-10545@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `b.dead.run_region` condition check fails | before input | not stated | no |
| `canvas::calibrate` | `authority_live()?` | `[CITED] src/authority.rs:10546@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority is not live before probe motion | before input | not stated | no |
| `canvas::calibrate` | `Ok(false)` | `[CITED] src/authority.rs:10547-10549@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `!probe_room(probe_end, legs)` right before `canvas.probe` | before input | not stated | no |
| `canvas::calibrate` | `disarmed(b)` | `[CITED] src/authority.rs:10554-10556@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Grabbed arming closure returned `Ok(false)` | before input | not stated | no |
| `canvas::calibrate` | `disarmed(b)` | `[CITED] src/authority.rs:10559-10561@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `!probe_room(probe_end, legs)` after probe motion and drain | during input | not stated | no |
| `canvas::calibrate` | `disarmed(b)` | `[CITED] src/authority.rs:10564-10566@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `end + OBSERVE * (legs - 1) as u32 >= probe_end` | during input | not stated | no |
| `canvas::calibrate` | `window.check()?` | `[CITED] src/authority.rs:10568@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Step window check fails in observation loop | during input | not stated | no |
| `canvas::calibrate` | `authority_live()?` | `[CITED] src/authority.rs:10569@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority is not live in observation loop | during input | not stated | no |
| `canvas::calibrate` | `disarmed(b)` | `[CITED] src/authority.rs:10570-10572@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `!state(b).available()` in observation loop | during input | not stated | no |
| `canvas::calibrate` | `authority_sleep(...)?` | `[CITED] src/authority.rs:10577@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority sleep fails in observation loop | during input | not stated | no |
| `canvas::calibrate` | `window.check()?` | `[CITED] src/authority.rs:10581@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Step window check fails after observation loop | after input | not stated | no |
| `canvas::calibrate` | `disarmed(b)` | `[CITED] src/authority.rs:10585-10587@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `!state(b).available()` after leg-end sample and drain | after input | not stated | no |
| `canvas::calibrate` | `Ok(false)` | `[CITED] src/authority.rs:10590@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `!probe_room(probe_end, 0)` or `!state(b).seal()` | after input | not stated | no |
| `canvas::execute` | `run.execute_visual(...)` (skip canvas) | `[CITED] src/authority.rs:10607-10609@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `deadline.checked_sub(SERIAL_RESERVE)` returns `None` | before input | not stated | no |
| `canvas::execute` | `run.execute_visual(...)` (skip canvas) | `[CITED] src/authority.rs:10610-10621@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Not owned, browser/profile/edit active, wrong main window, point outside region, or no probe room | before input | not stated | yes: browser (`b.owned_browser`, `b.browser`) |
| `canvas::execute` | `window.check()?` | `[CITED] src/authority.rs:10622@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Step window check fails before refresh | before input | not stated | no |
| `canvas::execute` | `"stale_frame"` | `[CITED] src/authority.rs:10625-10632@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Frame id, epoch, sequence, action point, or kind (`"click_at"`) disagrees | before input | not stated | no |
| `canvas::execute` | `Ok(None)` -> `run.execute_visual(...)` | `[CITED] src/authority.rs:10643-10647@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Root children != `[b.w.xid]` or target window has children | before input | not stated | no |
| `canvas::execute` | `Ok(None)` -> `run.execute_visual(...)` | `[CITED] src/authority.rs:10650-10652@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `x11::HoverDamage::arm(&x, &hit)?` returns `None` | before input | not stated | no |
| `canvas::execute` | `"canvas_coverage"` -> `Ok(None)` | `[CITED] src/authority.rs:10662@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `Canvas::new` fails with `"canvas_coverage"` | before input | not stated | no |
| `canvas::execute` | `disarmed(b)` | `[CITED] src/authority.rs:10678-10681@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `!probe_room(probe_end, 0)` after `calibrate` returns `Ok(true)` | after input | not stated | no |
| `canvas::execute` | `terminal` returns `false` (or `step.check()?` err) | `[CITED] src/authority.rs:10688-10691@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `stamp != hover.motion` or `step.deadline() != window.deadline()` | after input | not stated | no |
| `canvas::execute` | `window.check()?` | `[CITED] src/authority.rs:10703@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Step window check fails inside post-execution grab | after input | not stated | no |
| `canvas::execute` | `canvas.identity(&b.x, &b.w, b.geometry)?` | `[CITED] src/authority.rs:10708-10713@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `audit.early` is true and canvas identity check fails | after input | comment lines 10705-10707: extra observer vetoes only an accelerated proof | no |
| `canvas::execute` | `"canvas_tainted"` | `[CITED] src/authority.rs:10715@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `audit.early` is true and `state(b).audit.taint.is_some()` | after input | comment lines 10705-10707: extra observer vetoes only an accelerated proof | no |
| `canvas::execute` | `canvas.revoke("uncalibrated")` | `[CITED] src/authority.rs:10721-10723@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `calibrate` returned `Ok(false)` | after input | not stated | no |
| `canvas::execute` | `"canvas_coverage"` | `[CITED] src/authority.rs:10728-10732@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `calibrate` returned `Ok(false)` and `canvas.audit.taint.is_some()` | after input | not stated | no |
| `canvas::execute` | `canvas.revoke("interrupted")` | `[CITED] src/authority.rs:10741-10743@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Execution `result.is_err()` | after input | not stated | no |
| `overlap::Verdict` | `Verdict::Unproved(&'static str)` | `[CITED] src/authority.rs:10883@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Enum variant representing an unproved ordinal (no branching logic in range) | no input at all | not stated | no |
| `overlap::strayed` | `true` | `[CITED] src/authority.rs:10966-10968@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `before.len() != after.len()`, `stride == 0`, or length not multiple of `stride` | no input at all | not stated | no |
| `overlap::strayed` | `true` | `[CITED] src/authority.rs:10988-10990@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Bytes differ before or between open region spans on a row | no input at all | doc lines 10962-10963: detects change outside every open region | no |
| `overlap::strayed` | `true` | `[CITED] src/authority.rs:10993-10995@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Bytes differ in row tail after last open region span | no input at all | doc lines 10962-10963: detects change outside every open region | no |

## 2. Places that check the same thing twice (pairs of lines)

- `10398` and `10401`: both check `signal == RasterSignal::Lost` in `RasterWake::retry`.
- `10450` and `10724`/`10730`: both check `canvas.audit.taint` to refuse with `"canvas_coverage"`.
- `10450` and `10715`: both check `canvas.audit.taint` (`10450` returns `"canvas_coverage"`, `10715` returns `"canvas_tainted"`).
- `10478` and `10568`: both call `window.check()?` in `canvas::calibrate`.
- `10568` and `10581`: both call `window.check()?` in `canvas::calibrate`.
- `10622` and `10703`: both call `window.check()?` in `canvas::execute`.
- `10480` and `10547`: both check `!probe_room(probe_end, legs)` in `canvas::calibrate`.
- `10547` and `10559`: both check `!probe_room(probe_end, legs)` in `canvas::calibrate`.
- `10559` and `10564`: both check remaining time against `OBSERVE` and `probe_end` in `canvas::calibrate`.
- `10618` and `10678`: both call `probe_room(probe_end, ...)` in `canvas::execute`.
- `10529` and `10570`: both check `!canvas.available()` / `!state(b).available()` in `canvas::calibrate`.
- `10570` and `10585`: both check `!state(b).available()` in `canvas::calibrate`.
- `10524` and `10713`: both call `canvas.identity(..., b.geometry)` (`10524` in `calibrate`, `10713` in `execute`).
- `10546` and `10569`: both call `authority_live()?` in `canvas::calibrate`.

## 3. Count and range

- **Row count:** 60 rows in section 1.
- **First line read:** `10281` (`src/authority.rs:10281@4b468c5291efde39b51033d6cfc61c14c48cd03c`).
- **Last line read:** `10999` (`src/authority.rs:10999@4b468c5291efde39b51033d6cfc61c14c48cd03c`).

*Note on non-branching declarations in range:* `h0::moved` (`src/authority.rs:10785-10787@4b468c5291efde39b51033d6cfc61c14c48cd03c`) classifies `x11::rest::MOTION | x11::rest::REQUESTS` without refusing; `overlap::UNQUALIFIED = "overlap_hover_unqualified"` (`src/authority.rs:10839@4b468c5291efde39b51033d6cfc61c14c48cd03c`) and `overlap::TAINTED = "overlap_tainted"` (`src/authority.rs:10840@4b468c5291efde39b51033d6cfc61c14c48cd03c`) are constant declarations with no branching in this slice.
