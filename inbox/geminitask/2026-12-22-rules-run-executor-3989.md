---
kind: doc
agent: geminitask
model: gemini-2.5-pro
role: auditor
env: container-x86_64
run: gt-20261222-p700450-r1
key: rules-run-executor-3989
target: wiki
order: P700450
---

# P700450 — Rules that refuse, stop accepting input, or mark state uncertain/unproved (`src/run_executor.rs` lines 3989–4719)

Source: `src/run_executor.rs` lines 3989 to 4719 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (packet `bench/packets/RULES-045.md`).

Note: `browser_motion` (lines 4286–4300) only classifies pre-hover errors into a `motion` boolean and does not itself refuse, stop input, or mark state uncertain; its result is assigned at line 4386.

## 1. Complete table

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `capture` | `b.holder.ai()?` | [CITED] src/run_executor.rs:3990@4b468c5291efde39b51033d6cfc61c14c48cd03c | binding holder is not AI | no input at all | not stated | no |
| `capture` | `"custody_unavailable"` | [CITED] src/run_executor.rs:3991@4b468c5291efde39b51033d6cfc61c14c48cd03c | binding is retired or uncertain | no input at all | not stated | no |
| `capture` | `rect(area)?` | [CITED] src/run_executor.rs:3992@4b468c5291efde39b51033d6cfc61c14c48cd03c | capture rectangle fails validation | no input at all | not stated | no |
| `capture` | `x11::live(&b.x, &b.w, true)?` | [CITED] src/run_executor.rs:3994@4b468c5291efde39b51033d6cfc61c14c48cd03c | target X11 window is not live | no input at all | not stated | yes: X11 |
| `capture` | `x11::focus(&b.x, b.w.xid)?` | [CITED] src/run_executor.rs:3995@4b468c5291efde39b51033d6cfc61c14c48cd03c | target X11 window lacks focus | no input at all | not stated | yes: X11 |
| `capture` | `"stale_browser_target"` | [CITED] src/run_executor.rs:3999@4b468c5291efde39b51033d6cfc61c14c48cd03c | owned browser window has non-empty browser surface | no input at all | not stated | yes: X11, owned browser |
| `capture` | `x11::unobscured(&b.x, &b.w)?` | [CITED] src/run_executor.rs:4002@4b468c5291efde39b51033d6cfc61c14c48cd03c | non-browser X11 window is obscured | no input at all | not stated | yes: X11 |
| `ProgramPress::check` | `"stale_region"` | [CITED] src/run_executor.rs:4021@4b468c5291efde39b51033d6cfc61c14c48cd03c | captured target region pixels differ from baseline pixels | before input | last pre-press check inside the existing receiver's X grab (comment lines 4008-4009) | yes: X11 |
| `ProgramPress::check` | `"precondition_failed"` | [CITED] src/run_executor.rs:4030@4b468c5291efde39b51033d6cfc61c14c48cd03c | precondition region digest differs from expected sha256 | before input | not stated | yes: X11 |
| `ProgramPress::check` | `self.window.prepare_input(Input::Direct)?` | [CITED] src/run_executor.rs:4033@4b468c5291efde39b51033d6cfc61c14c48cd03c | step window rejects direct input preparation | before input | not stated | no |
| `program_area` | `"outside_frame"` | [CITED] src/run_executor.rs:4040@4b468c5291efde39b51033d6cfc61c14c48cd03c | bounds coordinate x, y, w, or h does not fit u32 | before input | not stated | no |
| `program_area` | `"outside_frame"` | [CITED] src/run_executor.rs:4041@4b468c5291efde39b51033d6cfc61c14c48cd03c | bounds width or height is zero or negative | before input | not stated | no |
| `Visible::verify` | `"invalid_expectation_region"` | [CITED] src/run_executor.rs:4098@4b468c5291efde39b51033d6cfc61c14c48cd03c | zero size region or cold and before buffer lengths mismatch | after input | not stated | no |
| `Visible::verify` | `window.check()?` | [CITED] src/run_executor.rs:4112@4b468c5291efde39b51033d6cfc61c14c48cd03c | step window check or deadline fails while polling | after input | not stated | no |
| `Visible::verify` | `"invalid_expectation_region"` | [CITED] src/run_executor.rs:4120@4b468c5291efde39b51033d6cfc61c14c48cd03c | recaptured region is empty or length differs from before | after input | not stated | no |
| `Visible::verify` | `"visible_effect_unproved"` | [CITED] src/run_executor.rs:4170@4b468c5291efde39b51033d6cfc61c14c48cd03c | no changed patch of at least 6 pixels and 3x3 stayed stable for dwell before deadline | after input | excludes moved pointer, window-wide delta, intermediate Calculator button shade, isolated noise, and caret (comments lines 4081-4083, 4103-4105, 4139-4140) | yes: Calculator (line 4107); CDP edit lane (comment line 4140) |
| `Visible::join` | `w.check()?` | [CITED] src/run_executor.rs:4175@4b468c5291efde39b51033d6cfc61c14c48cd03c | step window check fails at join entry | after input | not stated | no |
| `Visible::join` | `"stale_frame"` | [CITED] src/run_executor.rs:4181@4b468c5291efde39b51033d6cfc61c14c48cd03c | binding has no visual publication | after input | not stated | no |
| `Visible::join` | `"visible_effect_unproved"` | [CITED] src/run_executor.rs:4185@4b468c5291efde39b51033d6cfc61c14c48cd03c | cropped published frame patch digest differs from verified digest | after input | not stated | no |
| `Visible::join` | `"ax_target_changed"` | [CITED] src/run_executor.rs:4199@4b468c5291efde39b51033d6cfc61c14c48cd03c | control registry, app, window, calculator flag, values, parent, or latched state changed | after input | not stated | yes: AT-SPI (ax), calculator field (line 4195) |
| `Visible::join` | `"ax_editable_changed"` | [CITED] src/run_executor.rs:4202@4b468c5291efde39b51033d6cfc61c14c48cd03c | live editable state differs from witnessed editable state | after input | not stated | yes: AT-SPI (ax) |
| `Visible::join` | `"stale_browser_target"` | [CITED] src/run_executor.rs:4213@4b468c5291efde39b51033d6cfc61c14c48cd03c | binding has no owned browser for Form witness | after input | not stated | yes: owned browser |
| `Visible::join` | `"rotated_document"` | [CITED] src/run_executor.rs:4218@4b468c5291efde39b51033d6cfc61c14c48cd03c | owned browser publication missing or document_id changed | after input | not stated | yes: owned browser |
| `Visible::join` | `check_owned_document` | [CITED] src/run_executor.rs:4221@4b468c5291efde39b51033d6cfc61c14c48cd03c | owned document check fails before reading fields | after input | not stated | yes: owned browser |
| `Visible::join` | `"stale_browser_target"` | [CITED] src/run_executor.rs:4228@4b468c5291efde39b51033d6cfc61c14c48cd03c | target form field id missing from owned_fields rows | after input | not stated | yes: owned browser |
| `Visible::join` | `"unjoined_effect"` | [CITED] src/run_executor.rs:4239@4b468c5291efde39b51033d6cfc61c14c48cd03c | form field unfocused, metadata changed, or select value/text_omitted mismatch | after input | not stated | yes: owned browser |
| `Visible::join` | `check_owned_document` | [CITED] src/run_executor.rs:4243@4b468c5291efde39b51033d6cfc61c14c48cd03c | owned document check fails after reading fields | after input | not stated | yes: owned browser |
| `Visible::join` | `"stale_browser_target"` | [CITED] src/run_executor.rs:4250@4b468c5291efde39b51033d6cfc61c14c48cd03c | binding has no owned browser for Browser witness | after input | not stated | yes: owned browser |
| `Visible::join` | `"stale_frame"` | [CITED] src/run_executor.rs:4255@4b468c5291efde39b51033d6cfc61c14c48cd03c | owned browser publication missing or frame id differs | after input | not stated | yes: owned browser |
| `Visible::join` | `check_owned_document` | [CITED] src/run_executor.rs:4258@4b468c5291efde39b51033d6cfc61c14c48cd03c | owned document check fails before raster proof | after input | not stated | yes: owned browser |
| `Visible::join` | `"unjoined_effect"` | [CITED] src/run_executor.rs:4261@4b468c5291efde39b51033d6cfc61c14c48cd03c | owned browser does not prove raster readback for frame | after input | not stated | yes: owned browser |
| `Visible::join` | `"visible_effect_unproved"` | [CITED] src/run_executor.rs:4271@4b468c5291efde39b51033d6cfc61c14c48cd03c | recaptured region digest differs from verified digest | after input | not stated | no |
| `Visible::join` | `w.check()` | [CITED] src/run_executor.rs:4273@4b468c5291efde39b51033d6cfc61c14c48cd03c | step window check fails at join exit | after input | not stated | no |
| `Delivery::browser` | `"unsupported_action"` | [CITED] src/run_executor.rs:4316@4b468c5291efde39b51033d6cfc61c14c48cd03c | step action is not Click, Type, or Key | before input | not stated | yes: owned browser |
| `Delivery::browser` | `"owned_browser_required"` | [CITED] src/run_executor.rs:4342@4b468c5291efde39b51033d6cfc61c14c48cd03c | binding has no owned session handle | before input | not stated | yes: owned browser |
| `Delivery::browser` | `"invalid_epoch"` | [CITED] src/run_executor.rs:4348@4b468c5291efde39b51033d6cfc61c14c48cd03c | control epoch counter overflows u64 | before input | not stated | no |
| `Delivery::browser` | `"stale_browser_target"` | [CITED] src/run_executor.rs:4352@4b468c5291efde39b51033d6cfc61c14c48cd03c | binding has no owned browser | before input | not stated | yes: owned browser |
| `Delivery::browser` | `"stale_frame"` | [CITED] src/run_executor.rs:4357@4b468c5291efde39b51033d6cfc61c14c48cd03c | owned browser publication missing or frame id changed | before input | not stated | yes: owned browser |
| `Delivery::browser` | `"unsupported_capability"` | [CITED] src/run_executor.rs:4362@4b468c5291efde39b51033d6cfc61c14c48cd03c | input kind not permitted by browser capabilities for field | before input | not stated | yes: owned browser |
| `Delivery::browser` | `"stale_browser_target"` | [CITED] src/run_executor.rs:4367@4b468c5291efde39b51033d6cfc61c14c48cd03c | click target field center is covered by a popup | before input | not stated | yes: X11, owned browser |
| `Delivery::browser` | `self.window.check()?` | [CITED] src/run_executor.rs:4375@4b468c5291efde39b51033d6cfc61c14c48cd03c | step window check fails before browser edit | before input | not stated | no |
| `Delivery::browser` | `b.grant.take()` | [CITED] src/run_executor.rs:4376@4b468c5291efde39b51033d6cfc61c14c48cd03c | unconditionally consumes grant immediately before run_edit | before input | not stated | no |
| `Delivery::browser` | `b.uncertain = true; b.revoke(); self.r.dispatch_count = None; "delivery_uncertain"` | [CITED] src/run_executor.rs:4392@4b468c5291efde39b51033d6cfc61c14c48cd03c | run_edit returns Err after input was attempted | during input | not stated | yes: owned browser |
| `Delivery::browser` | `"unjoined_effect"` | [CITED] src/run_executor.rs:4396@4b468c5291efde39b51033d6cfc61c14c48cd03c | run_edit returned Ok without setting attempted true | after input | not stated | yes: owned browser |
| `Delivery::browser` | `"stale_frame"` | [CITED] src/run_executor.rs:4399@4b468c5291efde39b51033d6cfc61c14c48cd03c | geometry or control epoch changed after binding refresh | after input | not stated | no |
| `Delivery::browser` | `effect["reason"].as_str().unwrap_or("unjoined_effect")` | [CITED] src/run_executor.rs:4403@4b468c5291efde39b51033d6cfc61c14c48cd03c | run_edit returned effect with kind equal to unproved | after input | not stated | yes: owned browser |
| `Delivery::browser` | `"unjoined_effect"` | [CITED] src/run_executor.rs:4415@4b468c5291efde39b51033d6cfc61c14c48cd03c | effect kind differs from expected or visible_sha256 is not a string | after input | not stated | yes: owned browser |
| `Delivery::send_program` | `self.r.dispatch_count = None` | [CITED] src/run_executor.rs:4446@4b468c5291efde39b51033d6cfc61c14c48cd03c | binding uncertain flag is set after dispatch_checked | after input | not stated | no |
| `Delivery::send_program` | `b.uncertain = true; self.r.dispatch_count = None; "delivery_uncertain"` | [CITED] src/run_executor.rs:4456@4b468c5291efde39b51033d6cfc61c14c48cd03c | ack frame_id, checked_xtest tag, or incremented control_epoch mismatch | after input | not stated | yes: XTEST (checked_xtest) |
| `Delivery::send_program` | `b.uncertain = true; "delivery_uncertain"` | [CITED] src/run_executor.rs:4462@4b468c5291efde39b51033d6cfc61c14c48cd03c | delivery window check fails after checked write acknowledged | after input | checked write has acknowledged, but the delivery window may have closed (comment line 4459) | no |
| `Delivery::program` | `"ax_target_missing"` | [CITED] src/run_executor.rs:4473@4b468c5291efde39b51033d6cfc61c14c48cd03c | binding has no program_edit state | before input | not stated | yes: AT-SPI (ax) |
| `Delivery::program` | `issued.admit(&target)?` | [CITED] src/run_executor.rs:4482@4b468c5291efde39b51033d6cfc61c14c48cd03c | independent AT-SPI read does not admit target | before input | not stated | yes: AT-SPI (ax) |
| `Delivery::program` | `"ax_focus_changed"` | [CITED] src/run_executor.rs:4492@4b468c5291efde39b51033d6cfc61c14c48cd03c | Key on control when focus is not solely target or key is not Return | before input | not stated | yes: AT-SPI (ax) |
| `Delivery::program` | `"unsupported_action"` | [CITED] src/run_executor.rs:4496@4b468c5291efde39b51033d6cfc61c14c48cd03c | step action on control is not Click or Key | before input | not stated | no |
| `Delivery::program` | `"unjoined_effect"` | [CITED] src/run_executor.rs:4501@4b468c5291efde39b51033d6cfc61c14c48cd03c | control probe already reports an effect before input | before input | not stated | yes: AT-SPI (ax) |
| `Delivery::program` | `"event_order"` | [CITED] src/run_executor.rs:4508@4b468c5291efde39b51033d6cfc61c14c48cd03c | post-input observation generation changed or sequence went backwards | after input | not stated | no |
| `Delivery::program` | `"ax_effect_unavailable"` | [CITED] src/run_executor.rs:4513@4b468c5291efde39b51033d6cfc61c14c48cd03c | post-input control observation contains no effect | after input | not stated | yes: AT-SPI (ax) |
| `Delivery::program` | `"ax_target_missing"` | [CITED] src/run_executor.rs:4529@4b468c5291efde39b51033d6cfc61c14c48cd03c | editable publication missing or element id does not match | before input | not stated | yes: AT-SPI (ax) |
| `Delivery::program` | `"ax_effect_unavailable"` | [CITED] src/run_executor.rs:4544@4b468c5291efde39b51033d6cfc61c14c48cd03c | editable target lacks key readback support for requested keys | before input | not stated | yes: AT-SPI (ax) |
| `Delivery::program` | `"unsupported_action"` | [CITED] src/run_executor.rs:4548@4b468c5291efde39b51033d6cfc61c14c48cd03c | step action on editable is not valid insertable Type or Key | before input | not stated | no |
| `Delivery::program` | `self.window.check()?` | [CITED] src/run_executor.rs:4552@4b468c5291efde39b51033d6cfc61c14c48cd03c | step window check fails while polling editable | after input | not stated | no |
| `Delivery::program` | `"ax_editable_changed"` | [CITED] src/run_executor.rs:4554@4b468c5291efde39b51033d6cfc61c14c48cd03c | editable object identity changed during post-input polling | after input | not stated | yes: AT-SPI (ax) |
| `Delivery::program` | `"ax_value_unavailable"` | [CITED] src/run_executor.rs:4564@4b468c5291efde39b51033d6cfc61c14c48cd03c | editable change unproved and retry deadline elapsed | after input | not stated | yes: AT-SPI (ax) |
| `BrowserPress::check` | `self.window.prepare_input(self.kind)?` | [CITED] src/run_executor.rs:4594@4b468c5291efde39b51033d6cfc61c14c48cd03c | step window rejects input preparation for browser press | before input | not stated | yes: owned browser |
| `BrowserPress::before_send` | `self.check()?` | [CITED] src/run_executor.rs:4603@4b468c5291efde39b51033d6cfc61c14c48cd03c | step window rejects input preparation before X grab | before input | not stated | yes: owned browser |
| `BrowserPress::before_send` | `"stale_browser_target"` | [CITED] src/run_executor.rs:4607@4b468c5291efde39b51033d6cfc61c14c48cd03c | owned browser window has non-empty browser surface | before input | not stated | yes: X11, owned browser |
| `BrowserPress::before_send` | `x11::focus(x, w.xid)?` | [CITED] src/run_executor.rs:4609@4b468c5291efde39b51033d6cfc61c14c48cd03c | target X11 window lacks focus inside grab | before input | not stated | yes: X11 |
| `BrowserPress::before_send` | `"precondition_failed"` | [CITED] src/run_executor.rs:4617@4b468c5291efde39b51033d6cfc61c14c48cd03c | precondition region digest differs from expected sha256 | before input | not stated | yes: X11 |
| `BrowserPress::before_send` | `self.check()` | [CITED] src/run_executor.rs:4622@4b468c5291efde39b51033d6cfc61c14c48cd03c | step window rejects input preparation after X grab | before input | not stated | yes: owned browser |
| `Navigation::recapture` | `window.check()?` | [CITED] src/run_executor.rs:4645@4b468c5291efde39b51033d6cfc61c14c48cd03c | step window check fails at recapture entry | after input | not stated | no |
| `Navigation::recapture` | `b.holder.ai()?` | [CITED] src/run_executor.rs:4646@4b468c5291efde39b51033d6cfc61c14c48cd03c | binding holder is not AI | after input | not stated | no |
| `Navigation::recapture` | `"rotated_document"` | [CITED] src/run_executor.rs:4650@4b468c5291efde39b51033d6cfc61c14c48cd03c | grant present, binding uncertain, witness changed, or geometry changed | after input | not stated | no |
| `Navigation::recapture` | `"stale_browser_target"` | [CITED] src/run_executor.rs:4658@4b468c5291efde39b51033d6cfc61c14c48cd03c | binding has no owned browser | after input | not stated | yes: owned browser |
| `Navigation::recapture` | `"stale_frame"` | [CITED] src/run_executor.rs:4662@4b468c5291efde39b51033d6cfc61c14c48cd03c | owned browser publication missing | after input | not stated | yes: owned browser |
| `Navigation::recapture` | `"rotated_document"` | [CITED] src/run_executor.rs:4668@4b468c5291efde39b51033d6cfc61c14c48cd03c | document_id mismatch, dialog present, popups non-empty, or not handoff-eligible | after input | start V1 only after grounding has seen destination (comment lines 4652-4654) | yes: owned browser |
| `Navigation::recapture` | `owned_cdp_deadline(&mut browser.port)?` | [CITED] src/run_executor.rs:4670@4b468c5291efde39b51033d6cfc61c14c48cd03c | setting owned CDP deadline fails | after input | not stated | yes: CDP, owned browser |
| `Navigation::recapture` | `check_owned_document` | [CITED] src/run_executor.rs:4673@4b468c5291efde39b51033d6cfc61c14c48cd03c | owned document check fails before Visible::verify | after input | not stated | yes: owned browser |
| `Navigation::recapture` | `b.grant.take()` | [CITED] src/run_executor.rs:4684@4b468c5291efde39b51033d6cfc61c14c48cd03c | capture fails during navigation recapture | after input | not stated | no |
| `Navigation::recapture` | `"invalid_frame"` | [CITED] src/run_executor.rs:4688@4b468c5291efde39b51033d6cfc61c14c48cd03c | captured frame metadata lacks string frame_id | after input | not stated | no |
| `Navigation::recapture` | `"unjoined_effect"` | [CITED] src/run_executor.rs:4699@4b468c5291efde39b51033d6cfc61c14c48cd03c | frame session, host, id, sequence, witness, geometry, or digest mismatch | after input | bracket proof with a second full, independent publication (comment lines 4652-4654) | no |
| `Navigation::recapture` | `"stale_frame"` | [CITED] src/run_executor.rs:4705@4b468c5291efde39b51033d6cfc61c14c48cd03c | owned browser publication missing after recapture | after input | not stated | yes: owned browser |
| `Navigation::recapture` | `"rotated_document"` | [CITED] src/run_executor.rs:4712@4b468c5291efde39b51033d6cfc61c14c48cd03c | publication frame, document_id, dialog, popups, or handoff eligibility mismatch | after input | bracket proof with a second full, independent publication (comment lines 4652-4654) | yes: owned browser |
| `Navigation::recapture` | `window.check()?` | [CITED] src/run_executor.rs:4714@4b468c5291efde39b51033d6cfc61c14c48cd03c | step window check fails at recapture exit | after input | not stated | no |

## 2. Places that check the same thing twice (pairs of lines)

- `3999` & `4607`: both check `x11::browser_surface(..., ...)?.is_empty()` and refuse `"stale_browser_target"` (`capture` and `BrowserPress::before_send`). [CITED] src/run_executor.rs:3999@4b468c5291efde39b51033d6cfc61c14c48cd03c [CITED] src/run_executor.rs:4607@4b468c5291efde39b51033d6cfc61c14c48cd03c
- `4030` & `4617`: both check `frame::digest(&x11::captured_region(x, w, rect(*area)?)?) == *sha256` and refuse `"precondition_failed"` (`ProgramPress::check` and `BrowserPress::before_send`). [CITED] src/run_executor.rs:4030@4b468c5291efde39b51033d6cfc61c14c48cd03c [CITED] src/run_executor.rs:4617@4b468c5291efde39b51033d6cfc61c14c48cd03c
- `4033` & `4594`: both call `self.window.prepare_input(...)` (`ProgramPress::check` and `BrowserPress::check`). [CITED] src/run_executor.rs:4033@4b468c5291efde39b51033d6cfc61c14c48cd03c [CITED] src/run_executor.rs:4594@4b468c5291efde39b51033d6cfc61c14c48cd03c
- `4603` & `4622`: `BrowserPress::before_send` calls `self.check()` (`prepare_input`) twice, once before and once after the X grab. [CITED] src/run_executor.rs:4603@4b468c5291efde39b51033d6cfc61c14c48cd03c [CITED] src/run_executor.rs:4622@4b468c5291efde39b51033d6cfc61c14c48cd03c
- `4098` & `4120`: both refuse `"invalid_expectation_region"` checking `before.len()` equality in `Visible::verify` (before and inside the poll loop). [CITED] src/run_executor.rs:4098@4b468c5291efde39b51033d6cfc61c14c48cd03c [CITED] src/run_executor.rs:4120@4b468c5291efde39b51033d6cfc61c14c48cd03c
- `4175` & `4273`: `Visible::join` calls `w.check()` at both entry and exit. [CITED] src/run_executor.rs:4175@4b468c5291efde39b51033d6cfc61c14c48cd03c [CITED] src/run_executor.rs:4273@4b468c5291efde39b51033d6cfc61c14c48cd03c
- `4185` & `4271`: `Visible::join` checks `frame::digest(...) == self.digest` and refuses `"visible_effect_unproved"` twice (cropped publication frame and live `capture`). [CITED] src/run_executor.rs:4185@4b468c5291efde39b51033d6cfc61c14c48cd03c [CITED] src/run_executor.rs:4271@4b468c5291efde39b51033d6cfc61c14c48cd03c
- `4213` & `4250`: `Visible::join` checks `b.owned_browser.as_mut()` is `Some` and refuses `"stale_browser_target"` (Form branch and Browser branch). [CITED] src/run_executor.rs:4213@4b468c5291efde39b51033d6cfc61c14c48cd03c [CITED] src/run_executor.rs:4250@4b468c5291efde39b51033d6cfc61c14c48cd03c
- `4221` & `4243`: `Visible::join` (`Witnessed::Form`) calls `browser.port.check_owned_document(...)` before and after `owned_fields`. [CITED] src/run_executor.rs:4221@4b468c5291efde39b51033d6cfc61c14c48cd03c [CITED] src/run_executor.rs:4243@4b468c5291efde39b51033d6cfc61c14c48cd03c
- `4645` & `4714`: `Navigation::recapture` calls `window.check()?` at both entry and exit. [CITED] src/run_executor.rs:4645@4b468c5291efde39b51033d6cfc61c14c48cd03c [CITED] src/run_executor.rs:4714@4b468c5291efde39b51033d6cfc61c14c48cd03c
- `4650` & `4699`: `Navigation::recapture` checks `b.w == self.before && b.geometry == self.geometry` twice (`"rotated_document"` then `"unjoined_effect"`). [CITED] src/run_executor.rs:4650@4b468c5291efde39b51033d6cfc61c14c48cd03c [CITED] src/run_executor.rs:4699@4b468c5291efde39b51033d6cfc61c14c48cd03c
- `4662` & `4705`: `Navigation::recapture` checks `owned_browser.publication.as_ref()` is `Some` and refuses `"stale_frame"` before and after recapture. [CITED] src/run_executor.rs:4662@4b468c5291efde39b51033d6cfc61c14c48cd03c [CITED] src/run_executor.rs:4705@4b468c5291efde39b51033d6cfc61c14c48cd03c
- `4668` & `4712`: `Navigation::recapture` checks `at.document_id == *expected && at.dialog.is_none() && at.popups.is_empty() && at.document.handoff_eligible()` and refuses `"rotated_document"` before and after recapture. [CITED] src/run_executor.rs:4668@4b468c5291efde39b51033d6cfc61c14c48cd03c [CITED] src/run_executor.rs:4712@4b468c5291efde39b51033d6cfc61c14c48cd03c

## 3. Count and lines read

- **Row count:** 83
- **First line read:** 3989
- **Last line read:** 4719
