---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: 414b6b65
key: rules-authority-13387
target: wiki
order: P700180
---

**TL;DR:** Static audit of `src/authority.rs` lines 13387–14086 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (entirely inside `execute_grounded`, including its `semantic_receiver` and `settle` closures). Catalogs 46 places where the program refuses, stops accepting input, revokes/drops grants or coverage, exits settlement early, or marks delivery/proof uncertain or unproved. Duplicate and repeated check pairs are listed below.

## 1. Refusal, Input-Stop, and Uncertainty Rules (`src/authority.rs`, lines 13387–14086)

All entries are `[CITED] src/authority.rs:<line>@4b468c5291efde39b51033d6cfc61c14c48cd03c`. Reason text is copied literally from the source when present in this slice.

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `execute_grounded` | `run.window.check()` (no literal in slice) | 13397 | `hover` is present and window check fails | before input | not stated | no |
| `execute_grounded` | `"stale_frame"` | 13398 | `hover` is present and `b.credits` lacks `p.frame` | before input | not stated | no |
| `execute_grounded` | `"missing_publication"` | 13404 | `self.publication` is `None` | before input | not stated | no |
| `execute_grounded` | `"stale_target"` | 13416 | proposal target, grant, host, session, frame, sequence, or epochs mismatch | before input | not stated | no |
| `execute_grounded` | `"stale_frame"` | 13436 | `owned_browser` publication missing or does not match `before.frame_id` | before input | not stated | yes (`owned_browser`) |
| `execute_grounded` | `"invalid_editable_target"` | 13450 | non-type, non-save action targets `edit-` id while `program_edit` exists | before input | not stated | no |
| `execute_grounded` | `"multiline_text_use_one_key_visible_per_call"` | 13463 | `program_edit` type action text contains a newline character | before input | not stated | no |
| `execute_grounded` | `"invalid_editable_target"` | 13467 | `program_edit` type/save `element_id` mismatches frame editable id, or `focus` set | before input | not stated | no |
| `execute_grounded` | `"ax_target_not_issued"` | 13473 | `editor.publication` missing, or frame or drawable differs from proposal/source | before input | not stated | yes (`ax`) |
| `execute_grounded` | `"ax_editable_unavailable"` | 13487 | snapshot editable missing, or unfocused for save, or not insertable | before input | not stated | yes (`ax`) |
| `execute_grounded` | `"ax_target_not_issued"` | 13499 | `program_click_id` set, but `program_edit` or click target is absent | before input | not stated | yes (`ax`) |
| `execute_grounded` | `b.grant.take()` (no literal) | 13513 | action kind is `"wait"` or `"done"` | no input at all | not stated | no |
| `execute_grounded` | `"clipboard_display_unproved"` | 13522 | gesture is `Copy` or `Paste` and `b.program` is `None` | before input | not stated | no |
| `execute_grounded` | `"clipboard_source_unproved"` | 13532 | `Paste` clipboard missing, wrong drawable/geometry, or `generation > b.control` | before input | not stated | no |
| `execute_grounded` | `"ax_target_not_issued"` | 13544 | raster/clipboard `program_edit` publication frame or drawable mismatches proposal/source | before input | not stated | yes (`ax`) |
| `execute_grounded` | `"ax_editable_unavailable"` | 13558 | `VisualText` gesture with `program_edit`, but `raster_text_receiver` is false | before input | not stated | yes (`ax`) |
| `execute_grounded` (`semantic_receiver`) | `"clipboard_receiver_unproved"` | 13570 | `b.program_edit` is `None` while resolving semantic receiver | before input | not stated | no |
| `execute_grounded` (`semantic_receiver`) | `"clipboard_receiver_unproved"` | 13572 | `program_target` is `None` while resolving semantic receiver | before input | not stated | no |
| `execute_grounded` (`semantic_receiver`) | `"ax_target_not_issued"` | 13577 | `edit.publication` missing, or frame or drawable mismatches `p.frame`/`b.w` | before input | not stated | yes (`ax`) |
| `execute_grounded` (`semantic_receiver`) | `"clipboard_receiver_unproved"` | 13586 | `edit.raster_access` is `None` while resolving semantic receiver | before input | not stated | no |
| `execute_grounded` | `b.uncertain = true`, `b.revoke()`, `"delivery_uncertain"` | 13709–13711 | `focus` is present and delivery proof is missing or unproved | after input | not stated | no |
| `execute_grounded` (`#[cfg(test)]`) | `"unjoined_effect"` | 13720 | test overlap lane active at `BEFORE_SETTLE`, but `raster` is `None` | after input | not stated | no |
| `execute_grounded` (`settle`) | `run.window.check()` (no literal in slice) | 13791 | `hover` is present at start of `settle` and window check fails | after input | not stated | no |
| `execute_grounded` (`settle`) | `run.window.check()` (no literal in slice) | 13827 | `hover` is present on settle loop iteration and check fails | after input | not stated | no |
| `execute_grounded` (`settle`) | `authority_live()` (no literal in slice) | 13829 | liveness check fails on settle loop iteration | after input | not stated | no |
| `execute_grounded` (`settle`) | `"unjoined_effect"` | 13839 | modal not yet active and `advance_activation` fails with non-deadline error | after input | not stated | no |
| `execute_grounded` (`settle`) | `"unjoined_effect"` | 13843 | modal not yet active and `settle_retry(until)` returns false | after input | not stated | no |
| `execute_grounded` (`settle`) | `break` (no literal) | 13858 | unbound browser pointer has joined frame, no dwell room left | after input | keeps the joined frame when another capture has no room to dwell (comment line 13857) | yes (browser, `unbound_browser_pointer`) |
| `execute_grounded` (`settle`, `#[cfg(test)]`) | `"window_not_viewable"` | 13864 | test flag `DROP_SETTLE_FRAME` is true during settle capture | after input | not stated | no |
| `execute_grounded` (`settle`) | `b.grant.take()` (no literal) | 13870 | after every settlement `capture_frame` call, whether ok or error | after input | prevents a settlement probe from exporting a minted input grant after publication fails (comment lines 13868–13869) | no |
| `execute_grounded` (`settle`) | `"deadline"` / `CHILD_DEADLINE` (passthrough `Err(e)`) | 13874 | settle capture fails with deadline or `CHILD_DEADLINE` error | after input | not stated | no |
| `execute_grounded` (`settle`) | `b.dead.lose_raster_coverage()` / `"lost_capture"` (`#[cfg(test)]`) | 13878–13881 | non-deadline error returned from settle `capture_frame` | after input | not stated | no |
| `execute_grounded` (`settle`) | `b.dead.main_lost = true` | 13892 | `stale_target` capture error and `x11::sibling_reply` for main returns `Ok(None)` | after input | not stated | yes (`x11`) |
| `execute_grounded` (`settle`) | `return Err(e)` (no literal) | 13906 | `b.program` is present and capture error is not pending | after input | not stated | yes (`owned_browser` for transition allowlist) |
| `execute_grounded` (`settle`) | `authority_live()` (no literal in slice) | 13933 | unbound browser pointer hits CDP send/read failure with joined frame | after input | not stated | yes (browser, `cdp`) |
| `execute_grounded` (`settle`) | `"unjoined_effect"` (or `e` at 13951) | 13949 | retry stopped and program present, main lost, incoherent, or custody lost | after input | not stated | no |
| `execute_grounded` (`settle`) | `"unjoined_effect"` | 13974 | raster frame unjoined, wrong `ack.native`, or `dispatch_count != 1` | after input | not stated | yes (`xtest`, `cdp`, `owned_browser`) |
| `execute_grounded` (`settle`) | `b.dead.lose_raster_coverage()` (no literal) | 13987 | dwell interrupted and `raster_trial` source changed or interrupted returned `None` | after input | not stated | no |
| `execute_grounded` (`settle`) | `"unjoined_effect"` | 13997 | `owned_browser` publication missing or does not match `f.frame_id` | after input | not stated | yes (`owned_browser`) |
| `execute_grounded` (`settle`) | `check_observed_browser_text_surface` (no literal in slice) | 14004 | `owned_browser` text-field readback exists and `at.popups` is non-empty | after input | not stated | yes (`owned_browser`) |
| `execute_grounded` (`settle`) | `check_browser_text_surface` (no literal in slice) | 14013 | live grabbed browser surface check when text field and popups exist | after input | not stated | yes (`x11`, browser) |
| `execute_grounded` (`settle`) | `b.dead.lose_raster_coverage()`, `dwell.reset()`, `break` | 14023–14026 | live popups differ from `at.popups` (breaks if `!wake.retry`) | after input | not stated | yes (browser) |
| `execute_grounded` (`settle`) | `check_browser_raster_surface` (no literal in slice) | 14032 | `owned_browser` exists and readback has no `text_field()` | after input | not stated | yes (`owned_browser`) |
| `execute_grounded` (`settle`) | `authority_live()`, `return Ok(None)` (no literal) | 14047–14048 | `download_triggered(b)` is true after raster crop | after input | not stated | yes (`owned_browser`) |
| `execute_grounded` (`settle`) | `break` (no literal) | 14054 | `click_paint` present and document changed or paint confirmation fails | after input | not stated | yes (browser) |
| `execute_grounded` (`settle`) | `break` (no literal) | 14062 | `dwell.scoped_paint` present and document changed or outer pixels differ | after input | not stated | yes (browser) |

*Note:* Helper calls inside this slice that may also refuse internally without a literal shown here include `x11::focus` (13406), `p.check_extent` (13418), `RasterProof::new` (13421), `publication.snapshot` (13475, 13578), `visual_gesture` (13516), `x11::clipboard_vacant` (13521), `view.raster_snapshot` (13547), `ProgramEdit::raster_target` (13548), `RasterTargetView::from` (13578), `x11::title` (13589), `access.receiver` (13587), `release` (13956), and `RasterProof::crop` (14038).

## 2. Pairs Checking the Same Thing Twice

- **(13397, 13791)**, **(13397, 13827)**, **(13791, 13827)**: `run.window.check()?` when `hover` is `Some`.
- **(13412, 13434)**: frame match on `before` publication (`before.frame_id == p.frame` at 13412; `at.frame == before.frame_id` for `owned_browser` at 13434).
- **(13434, 13995)**: `owned_browser` publication frame match (`before.frame_id` before input, `f.frame_id` after input).
- **(13473, 13544)**, **(13473, 13577)**, **(13544, 13577)**: `view.frame == p.frame && view.drawable == source` (or `b.w` at 13576), all refusing with `"ax_target_not_issued"`.
- **(13450, 13467)**: both refuse with `"invalid_editable_target"` for `program_edit` editable target checks.
- **(13487, 13558)**: both refuse with `"ax_editable_unavailable"` for editable target availability.
- **(13513, 13870)**: both call `b.grant.take()`.
- **(13570, 13572)**, **(13570, 13586)**, **(13572, 13586)**: all three refuse with `"clipboard_receiver_unproved"` inside `semantic_receiver`.
- **(13829, 13933)**, **(13829, 14047)**, **(13933, 14047)**: `authority_live()?` called repeatedly in the `settle` loop.
- **(13878, 13987)**, **(13878, 14023)**, **(13987, 14023)**: all three call `b.dead.lose_raster_coverage()`.
- **(13913, 13961)**: both check `b.w == source` (in `coherent` on capture error, in `same_drawable` on capture success).
- **(13920, 13963)**: both compare saved `revision` against `q.focus.0` / `d.revision`.
- **(14004, 14013)**: both verify the browser text surface (`check_observed_browser_text_surface` on `at.popups`, then `check_browser_text_surface` on live grabbed `browser_surface`).
- **(14051, 14057)**: both check `after_document != before_document` before breaking out of `settle`.

## 3. Count and Range

- **Row count:** 46 rows.
- **First line read:** 13387 (`src/authority.rs`).
- **Last line read:** 14086 (`src/authority.rs`).
