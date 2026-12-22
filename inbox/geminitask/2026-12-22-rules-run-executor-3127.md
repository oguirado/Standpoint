---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: gt-p700440-20261222t2003z
key: rules-run-executor-3127
target: wiki
order: P700440
---

**TL;DR:** Static audit of `src/run_executor.rs` lines 3127–3988 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (packet `bench/packets/RULES-044.md`). Found 45 places where code refuses, rewrites a refusal, defers probing near a deadline, or returns `false`/`Ok(false)`. Seven categories of duplicate checks are listed below. No designs or recommendations included.

## 1. Refusal, stop, and unproved/uncertain rules

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `check` | `"precondition_failed"` | `[CITED] src/run_executor.rs:3130@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Captured region SHA-256 digest does not equal expected digest | before input | not stated | yes (`x11::captured_region`) |
| `predicate_target` | `"unsupported_target"` | `[CITED] src/run_executor.rs:3188@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Text or Node target matches neither step target nor an issued ID | before input | not stated | no |
| `predicate_target` | `"invalid_event"` | `[CITED] src/run_executor.rs:3190@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Predicate state is not Region, Text, or Node | before input | not stated | no |
| `precondition` | `"precondition_failed"` | `[CITED] src/run_executor.rs:3203@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Sampling the step precondition predicate returns false | before input | not stated | no |
| `Subject::from_binding` | `"stale_frame"` | `[CITED] src/run_executor.rs:3275@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Browser publication is missing or its frame differs from current frame | no input at all | comment line 3236: a foreign ID cannot be rebound to a later row | no |
| `Subject::from_binding` | `"ax_target_missing"` | `[CITED] src/run_executor.rs:3287@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Binding has neither `owned_browser` nor `program_edit` | no input at all | not stated | no |
| `Subject::from_binding` | `"ax_target_missing"` | `[CITED] src/run_executor.rs:3295@4b468c5291efde39b51033d6cfc61c14c48cd03c` | ID is neither a published control nor the published editable element ID | no input at all | not stated | no |
| `Subject::arm_value_wait` | `"stale_browser_target"` | `[CITED] src/run_executor.rs:3323@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `owned_browser` is `None` when arming a field value wait | before input | comment lines 3299–3301: keeps native replacement oracle for requested comparisons | yes (`CDP` in comment) |
| `Subject::arm_value_wait` | `"stale_frame"` | `[CITED] src/run_executor.rs:3328@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Browser publication is missing or its frame differs from the field frame | before input | not stated | no |
| `Subject::arm_value_wait` | `"stale_browser_target"` | `[CITED] src/run_executor.rs:3333@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Browser publication has no `fields` slice | before input | not stated | no |
| `Subject::arm_value_wait` | `"unsupported_expectation"` | `[CITED] src/run_executor.rs:3345@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `prepare_raster_readback` returns `None` for the `Type` step | before input | comment lines 3299–3301: native replacement oracle needed since rows omit value | yes (`CDP` in comment) |
| `Subject::arm_value_wait` | `"stale_browser_target"` | `[CITED] src/run_executor.rs:3346@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Prepared proof `text_field()` does not match the bound field | before input | not stated | no |
| `reader` | `"ax_target_missing"` | `[CITED] src/run_executor.rs:3368@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `program_edit` or its `raster_access` is `None` | no input at all | not stated | no |
| `editable` | `WINDOW_MISMATCH` (replaces `"deadline"`) | `[CITED] src/run_executor.rs:3384@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Step window returns `"deadline"` after a prior `WINDOW_MISMATCH` | no input at all | comment line 3382: a lapsed window keeps the mismatch | no |
| `editable` | `"ax_target_missing"` | `[CITED] src/run_executor.rs:3391@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `program_edit` is `None` while probing the editable | no input at all | not stated | no |
| `editable` | `"ax_deadline"` (or prior `WINDOW_MISMATCH`) | `[CITED] src/run_executor.rs:3403@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Probe returns `"ax_deadline"`, returning saved mismatch if present | no input at all | comment lines 3399–3402: waits for X and AT-SPI titles to join; keeps mismatch | yes (`gedit`, `X`, `AT-SPI` in comment) |
| `editable` | `reason` (from `sample?.snapshot.editable`) | `[CITED] src/run_executor.rs:3408@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Probed snapshot editable field is an `Err(reason)` | no input at all | not stated | no |
| `check_document` | `"stale_frame"` | `[CITED] src/run_executor.rs:3425@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Browser publication is missing or its frame differs from current frame | no input at all | comment lines 3414–3415: catches byte-identical region across navigation | yes (`X` in comment) |
| `rest_ack` (`#[cfg(test)]`) | `false` | `[CITED] src/run_executor.rs:3549@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Action lacks point or raster region fails (lines 3554–3580 check full ACK) | after input | comment lines 3533–3538: attests no-motion path, rest interval, and press/release record | yes (`checked_xtest`) |
| `sample` | `Ok(false)` | `[CITED] src/run_executor.rs:3622@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Predicate is `Event`, `Appears`, or `TextStable` inside `sample` | no input at all | not stated | no |
| `sample` | `"unsupported_target"` | `[CITED] src/run_executor.rs:3625@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Selected `Subject` is `None` for a non-Region predicate | no input at all | not stated | no |
| `sample` | `"unsupported_target"` | `[CITED] src/run_executor.rs:3626@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Selected `Subject` is `Container` inside `sample` | no input at all | not stated | no |
| `sample` | `"ax_target_changed"` | `[CITED] src/run_executor.rs:3645@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Re-probed editable object differs from bound `object` | no input at all | not stated | no |
| `sample` | `"stale_browser_target"` | `[CITED] src/run_executor.rs:3657@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `owned_browser` is `None` when sampling a `Subject::Field` | no input at all | not stated | no |
| `sample` | `"stale_frame"` | `[CITED] src/run_executor.rs:3661@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Owned browser has no `publication` when sampling a `Subject::Field` | no input at all | not stated | no |
| `sample` | `"stale_browser_target"` | `[CITED] src/run_executor.rs:3672@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Bound field ID is absent from `owned_fields` output | no input at all | not stated | no |
| `sample` | `"stale_browser_target"` | `[CITED] src/run_executor.rs:3677@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Any of `name`, `role`, `editable`, or `box` changed on field | no input at all | not stated | no |
| `sample` | `"invalid_property"` | `[CITED] src/run_executor.rs:3691@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Editable field text/value predicate has no armed raster readback proof | no input at all | not stated | no |
| `sample` | `"invalid_property"` | `[CITED] src/run_executor.rs:3694@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Expected value for editable field text/value predicate is not a string | no input at all | not stated | no |
| `sample` | `"unjoined_effect"` | `[CITED] src/run_executor.rs:3697@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Raster readback proof returns `None` from `text_value_sha256()` | no input at all | not stated | no |
| `sample` | `"invalid_property"` | `[CITED] src/run_executor.rs:3711@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Sampled value is null or string/non-string type mismatches `expected` | no input at all | not stated | no |
| `PredicateProbe::probe` | `Probe::At(w.deadline())` | `[CITED] src/run_executor.rs:3743@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Owned browser remaining time is at most twice `last_read` | after input | comment lines 3736–3738: prevents timed-out partial CDP batch from losing attachment | yes (`CDP` in comment) |
| `PredicateProbe::probe` | `"assertion_failed"` | `[CITED] src/run_executor.rs:3752@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `sample` returns false and `once` is true | no input at all | not stated | no |
| `EventMark::probe` | `"event_order"` | `[CITED] src/run_executor.rs:3785@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Baseline watermark has no AT-SPI stamp | no input at all | comment lines 3759–3760: observes authenticated reader sequence without press | yes (`Transport::Atspi`) |
| `changed` | `"event_order"` | `[CITED] src/run_executor.rs:3813@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Stamp generation changed or sequence decreased between observations | no input at all | not stated | no |
| `changed` | `"assertion_failed"` | `[CITED] src/run_executor.rs:3818@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Event sequence did not advance and `once` is true | no input at all | not stated | no |
| `changed` | `"wait_unmet"` | `[CITED] src/run_executor.rs:3819@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Poll retry deadline expired before event sequence advanced | no input at all | not stated | no |
| `wait` | `"wait_unmet"` | `[CITED] src/run_executor.rs:3857@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Maps `"deadline"`, `"child_deadline"`, or `"ax_deadline"` to `"wait_unmet"` | no input at all | not stated | no |
| `PageProbe::document` | `"stale_frame"` | `[CITED] src/run_executor.rs:3880@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Owned browser or its publication is `None` | no input at all | comment line 3872: checks custody, window, and document as `sample` does | no |
| `PageProbe::read` | `"stale_browser_target"` | `[CITED] src/run_executor.rs:3892@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `owned_browser` is `None` while polling a page wait | no input at all | not stated | no |
| `PageProbe::probe` | `Probe::At(w.deadline())` | `[CITED] src/run_executor.rs:3920@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Remaining deadline is at most `max(3 * progress.cost, 100ms)` | no input at all | comment line 3917: a read cut by the deadline would lose the attachment | no |
| `wait_page` | `"invalid_read_step"` | `[CITED] src/run_executor.rs:3942@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Predicate is neither `Appears` nor `TextStable` | no input at all | not stated | no |
| `wait_page` | `"stale_browser_target"` | `[CITED] src/run_executor.rs:3952@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `owned_browser` is `None` inside `port` closure | no input at all | not stated | no |
| `wait_page` | `"wait_unmet"` | `[CITED] src/run_executor.rs:3969@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Maps `"deadline"` or `"child_deadline"` to `"wait_unmet"` | no input at all | not stated | no |
| `wait_page` | `"rotated_document"` | `[CITED] src/run_executor.rs:3975@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `"foreign_or_failed_reply"` or `"stale_target"` while `check_document` fails | no input at all | comment lines 3970–3971: renderer drops isolated world before navigation event | no |

## 2. Pairs of lines that check the same thing twice

- **Publication presence / frame match (`"stale_frame"`):**
  - `3275` (`Subject::from_binding`) and `3328` (`Subject::arm_value_wait`)
  - `3275` (`Subject::from_binding`) and `3425` (`check_document`)
  - `3425` (`check_document`) and `3661` (`sample`, without frame equality filter)
  - `3425` (`check_document`) and `3880` (`PageProbe::document`, which calls `check_document` at `3875` first)
- **`owned_browser` presence (`"stale_browser_target"`):**
  - `3323` (`Subject::arm_value_wait`) and `3657` (`sample`)
  - `3657` (`sample`) and `3892` (`PageProbe::read`)
  - `3892` (`PageProbe::read`) and `3952` (`wait_page`)
- **`program_edit` presence (`"ax_target_missing"`):**
  - `3287` (`Subject::from_binding`) and `3368` (`reader`)
  - `3287` (`Subject::from_binding`) and `3391` (`editable`)
  - `3368` (`reader`) and `3391` (`editable`)
- **Document pin bracketing a read:**
  - `3601` and `3607` (`check_document` before and after `capture` in `sample` for `Predicate::Region`)
  - `3665` and `3681` (`check_owned_document` before and after `owned_fields` in `sample` for `Subject::Field`)
- **Missing selected `Subject` (`"unsupported_target"`):**
  - `3188` (`predicate_target`) and `3625` (`sample`)
- **Remaining-time guard returning `Probe::At(w.deadline())`:**
  - `3743` (`PredicateProbe::probe`) and `3920` (`PageProbe::probe`)
- **Deadline mapped to `"wait_unmet"`:**
  - `3857` (`wait`) and `3969` (`wait_page`)

## 3. Count and line range

- **Row count:** 45
- **First line read:** 3127
- **Last line read:** 3988
