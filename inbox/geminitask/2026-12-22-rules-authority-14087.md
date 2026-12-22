---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: c4a12663
key: rules-authority-14087
target: wiki
order: P700190
---

**TL;DR:** Static audit of `src/authority.rs` lines `14087`–`14718` at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (packet `bench/packets/RULES-019.md`), covering `Visual::execute_grounded` (tail), `Binding::startup_join`, `Binding::settle_startup`, `Binding::startup_successor`, and `Binding::startup_succeeded`. Found 40 places where the code refuses, stops/breaks/invalidates, or marks an outcome uncertain or unproved. Duplicate checks are listed as line pairs below.

## 1. Rules that refuse, stop, or mark uncertain/unproved

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `Visual::execute_grounded` | `b.dead.lose_raster_coverage()` | `[CITED] src/authority.rs:14110@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Raster source changed or `trial.observe` returned `None` | after input | not stated | no |
| `Visual::execute_grounded` | `rest.invalidate("capture")` | `[CITED] src/authority.rs:14130@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Under `#[cfg(test)]`, `rest.wants_anchor()` is true and `rest.anchor` fails | after input | not stated | no |
| `Visual::execute_grounded` | `authority_live()?;` / `return Ok(None);` | `[CITED] src/authority.rs:14151-14153@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Mature raster sample proved and `download_triggered(b)` is true | after input | not stated | no |
| `Visual::execute_grounded` | `dwell.interrupted(&mut b.dead)` -> `continue` | `[CITED] src/authority.rs:14160-14161@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Drain raced pixels after fencing mature sample | after input | "Never promote G if a drain raced its pixels." (comment, line 14157) | no |
| `Visual::execute_grounded` | `run.window.check()?` | `[CITED] src/authority.rs:14164@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Active hover run window check returns error | after input | not stated | no |
| `Visual::execute_grounded` | `authority_live()?` | `[CITED] src/authority.rs:14166@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails after mature raster fence | after input | not stated | no |
| `Visual::execute_grounded` | `break` | `[CITED] src/authority.rs:14167-14168@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `Instant::now() >= until` after mature sample checks | after input | not stated | no |
| `Visual::execute_grounded` | `probe.stop(&mut browser.port)` / `break` | `[CITED] src/authority.rs:14170-14214@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Unbound browser pointer without prompt paint; test probe stopped if vote is `None` | after input | "Only the ordinary, fenced F/G pair may cast a shadow vote." (comment, line 14172) | yes (browser, canvas) |
| `Visual::execute_grounded` | `break` | `[CITED] src/authority.rs:14302-14304@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `wake.retry(b, &mut dwell, until)` returns `false` | after input | not stated | no |
| `Visual::execute_grounded` | `"unjoined_effect"` | `[CITED] src/authority.rs:14319@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `joined` is `false` after frame capture | after input | not stated | no |
| `Visual::execute_grounded` | `authority_live()?` | `[CITED] src/authority.rs:14347@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails before accepting private clipboard paste | after input | not stated | no |
| `Visual::execute_grounded` | `"ax_edit_unproved"` | `[CITED] src/authority.rs:14355@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Private clipboard paste not proved and `settle_retry(until)` returns `false` | after input | not stated | no |
| `Visual::execute_grounded` | `"ax_edit_readback_unavailable"` | `[CITED] src/authority.rs:14374@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `gedit_insert` active, `raster_access` or `semantic_edit` is `None` | after input | not stated | yes (`gedit_insert` local) |
| `Visual::execute_grounded` | `"ax_edit_readback_unavailable"` | `[CITED] src/authority.rs:14380@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `gedit_insert` active and window title changed during recheck | after input | not stated | yes (`gedit_insert` local) |
| `Visual::execute_grounded` | `"ax_edit_receiver_changed"` | `[CITED] src/authority.rs:14385@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `gedit_insert` readback error matches `raster_ax::insert_receiver_changed` | after input | not stated | yes (`gedit_insert` local) |
| `Visual::execute_grounded` | `"ax_edit_receiver_changed"` | `[CITED] src/authority.rs:14445@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `view.ax.sample()` error matches `raster_ax::insert_receiver_changed` | after input | not stated | no |
| `Visual::execute_grounded` | `authority_live()?` | `[CITED] src/authority.rs:14452@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails after insert proof | after input | not stated | no |
| `Visual::execute_grounded` | `"ax_edit_readback_unavailable"` / `insert_unproved` | `[CITED] src/authority.rs:14463-14464@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Insert not proved; stores unverified readback for child cutoff | after input | "Preserve it across the child cutoff." (comment, line 14460) | yes (Program adapter, comment line 14459) |
| `Visual::execute_grounded` | `CHILD_DEADLINE` (`"child_deadline"`) | `[CITED] src/authority.rs:14465@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Insert unproved and `settle_retry(until)` returns `false` | after input | not stated | no |
| `Visual::execute_grounded` | `status: "unproved"`, `reason: "region_change_unproved"` | `[CITED] src/authority.rs:14472-14473@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Settle loop ended without returning a proved effect | after input | not stated | no |
| `Visual::execute_grounded` | `CHILD_DEADLINE` (`"child_deadline"`) | `[CITED] src/authority.rs:14479-14480@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Browser port read was cut and error code is `"cdp_read_failed"` | after input | not stated | yes (browser, cdp) |
| `Visual::execute_grounded` | `status: "unproved"`, `reason: "region_change_unproved"` / `"program_window_changed"` | `[CITED] src/authority.rs:14502-14507@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `moved && !b.uncertain` and `changed_window` returns `Ok(after)` | after input | "The effect stays unproved. Without a joined window the refusal stands." (comment, line 14493) | yes (program window) |
| `Visual::execute_grounded` | `run.window.check().and(effect)` | `[CITED] src/authority.rs:14521@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Active hover run window check fails after settle | after input | not stated | no |
| `Visual::execute_grounded` | `status: "unproved"`, `reason: error.code` | `[CITED] src/authority.rs:14533-14534@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Paste gesture errored with `raster.is_none()`, `!b.uncertain`, same window, control+1 | after input | not stated | no |
| `Visual::execute_grounded` | `status: "unproved"`, `reason: "region_change_unproved"` | `[CITED] src/authority.rs:14543-14544@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `CHILD_DEADLINE` error when `insert_unproved` is `None` and `raster.is_some()` | after input | not stated | no |
| `Visual::execute_grounded` | `"unjoined_effect"` | `[CITED] src/authority.rs:14547@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `CHILD_DEADLINE` error when `focus.is_some()` | after input | not stated | no |
| `Visual::execute_grounded` | `"ax_edit_unproved"` | `[CITED] src/authority.rs:14549@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `CHILD_DEADLINE` error when `clipboard || editable.is_some() && !save` | after input | not stated | no |
| `Visual::execute_grounded` | `"unjoined_effect"` | `[CITED] src/authority.rs:14554@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `CHILD_DEADLINE` error when `record["effect"]["after"]` is not an object | after input | not stated | no |
| `Visual::execute_grounded` | `status: "unproved"`, `reason: "download_unproved"` | `[CITED] src/authority.rs:14560-14561@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `raster.is_some()`, `effect` is `Ok(None)`, and `download_triggered(b)` is true | after input | not stated | no |
| `Visual::execute_grounded` | `"unjoined_effect"` | `[CITED] src/authority.rs:14567@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `focus.is_some()` and `b.finish_activation` returns `Err(_)` | after input | not stated | no |
| `Visual::execute_grounded` | `"unjoined_effect"` | `[CITED] src/authority.rs:14568@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `focus.is_some()` and `b.finish_activation` returns `Ok(None)` | after input | not stated | no |
| `Binding::settle_startup` | returns `outcome` unchanged (`"deadline" \| CHILD_DEADLINE \| "cancelled"` or `status == "unproved"`) | `[CITED] src/authority.rs:14624-14628@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Outcome error is non-rc-2 or deadline/cancelled, or status is `"unproved"` | after input | "The ordinary outcome stands while the dialog stays, and a closed dialog without a proved successor stays unjoined." (comment, lines 14614–14615) | yes (startup dialog) |
| `Binding::settle_startup` | `Err(e)` | `[CITED] src/authority.rs:14655@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `startup_successor` returned error with `rc != 2` or code `"deadline"` | after input | not stated | yes (startup dialog) |
| `Binding::settle_startup` | `"unjoined_effect"` | `[CITED] src/authority.rs:14657@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `startup_successor` failed and dialog XID is not viewable | after input | "a closed dialog without a proved successor stays unjoined" (comment, line 14615) | yes (startup dialog) |
| `Binding::startup_successor` | `authority_live()?` | `[CITED] src/authority.rs:14671@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails in successor loop | after input | not stated | no |
| `Binding::startup_successor` | `self.holder.ai()?` | `[CITED] src/authority.rs:14672@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Holder AI check fails in successor loop | after input | not stated | no |
| `Binding::startup_successor` | `"delivery_uncertain"` | `[CITED] src/authority.rs:14673@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.uncertain` is `true` in successor loop | after input | not stated | no |
| `Binding::startup_successor` | `return Err(e)` | `[CITED] src/authority.rs:14686-14691@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `capture_frame` failed with non-rc-2 error, `"deadline"`, or `CHILD_DEADLINE` | after input | not stated | no |
| `Binding::startup_successor` | `"unjoined_effect"` | `[CITED] src/authority.rs:14703@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `settle_retry(until)` returns `false` before two matching-epoch captures | after input | "Its remapping and layout then have settled, so the successor frame that the journal keeps can still be followed." (comment, lines 14661–14662) | no |
| `Binding::startup_succeeded` | returns `false` (no reason literal) | `[CITED] src/authority.rs:14708-14716@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Focused drawable fails main/first-path, non-dialog, root-or-new, `succeeded_by`, or `x11::primary` | after input | "The focused drawable is the dialog's own root, or a primary mapped after the input." (comment, line 14707) | yes (dialog, primary, x11) |

## 2. Pairs of lines checking the same thing twice

- `14151` and `14559`: `download_triggered(b)` (and `14203`: `!browser.port.download_triggered()` under `#[cfg(test)]`).
- `14164` and `14521`: `run.window.check()` for `hover`.
- `14166` and `14347` (also `14152`, `14201`, `14452`, `14671`): `authority_live()`.
- `14374` and `14380` (also `14463`): `"ax_edit_readback_unavailable"`.
- `14385` and `14445`: `raster_ax::insert_receiver_changed(&error.code)` returning `Fault::refuse("ax_edit_receiver_changed")`.
- `14355` and `14549`: `"ax_edit_unproved"`.
- `14465` and `14480`: `CHILD_DEADLINE` (`"child_deadline"`).
- `14472-14473` and `14502-14504` (also `14543-14544`): `status: "unproved"`, `reason: "region_change_unproved"`.
- `14567` and `14568`: both `Err(_)` and `Ok(None)` from `b.finish_activation` map to `Fault::refuse("unjoined_effect")`.
- `14319` and `14547`, `14554`, `14567`, `14568`, `14657`, `14703`: `"unjoined_effect"`.
- `14639` and `14656` (also `14674`): `x11::viewable(&self.x, dialog)`.

## 3. Count and range

- **Row count:** 40
- **First line read:** 14087
- **Last line read:** 14718
- **Extra context opened from full file (`4b468c5291efde39b51033d6cfc61c14c48cd03c`):** line 64 (`const CHILD_DEADLINE: &str = "child_deadline";`), line 13349 (`impl Visual`), line 13387 (`fn execute_grounded`), line 13604 (`let gedit_insert = ...`).
