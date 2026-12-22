---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: gt-20261222-p700070-b2
key: rules-authority-4607
target: wiki
order: P700070
---

Static audit of `src/authority.rs` lines 4607 to 5306 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` (packet `bench/packets/RULES-007.md`).
All 57 rows below lie inside `dispatch_checked` (including its inner closure `dispatch_grabbed` starting at line 5064).
57 places refuse, stop/defer input, revoke the grant, or record an uncertain/unproved fallback state.
Duplicate-check pairs are listed below the table; no opinions, designs, or code changes are included.

## Refusal, stop, revocation, and fallback sites

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `dispatch_checked` | `"display_peer_mismatch"` | `[CITED] src/authority.rs:4625@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Raster input wake X connection pointer differs from authority X connection pointer. | before input | not stated | no |
| `dispatch_checked` | `"borrowed_read_only"` | `[CITED] src/authority.rs:4640@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority does not own the target window (`self.owned` is `None`). | before input | not stated | no |
| `dispatch_checked` | `"observation_only"` | `[CITED] src/authority.rs:4641@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority is in observation-only profile mode (`self.profile` is `Some`). | before input | not stated | no |
| `dispatch_checked` | `"owned_browser_target_required"` | `[CITED] src/authority.rs:4644@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Owned browser target is set without a raster dispatch proof. | before input | not stated | yes: browser (`owned_browser`) |
| `dispatch_checked` | `"delivery_uncertain"` | `[CITED] src/authority.rs:4646@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Prior delivery state is marked uncertain (`self.uncertain` is true). | before input | not stated | no |
| `dispatch_checked` | `"invalid_grant"` | `[CITED] src/authority.rs:4652@4b468c5291efde39b51033d6cfc61c14c48cd03c` | No active grant exists or its frame id differs from `frame`. | before input | not stated | no |
| `dispatch_checked` | `"literal_tab_unsupported"` | `[CITED] src/authority.rs:4665@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `VisualText` contains tab character without raster proof (non-owned-browser path). | before input | not stated | no |
| `dispatch_checked` | `"unsupported_key"` | `[CITED] src/authority.rs:4671@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-`"unsupported_key"` or invalid/ASCII `x11::text` error is propagated at line 4679. | before input | not stated | yes: X11 (`x11::text`) |
| `dispatch_checked` | `"unsupported_key"` | `[CITED] src/authority.rs:4698@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Chord fails `x11::chord` and is not a mapped keypad fallback key. | before input | Comment: private X keymap can put operators on a shifted level and keypad digits on a Num Lock level. | yes: X11 (`x11::chord`, X keymap) |
| `dispatch_checked` | `self.revoke()` | `[CITED] src/authority.rs:4724@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Display lock revision or focus differs from `program.focus`. | before input | not stated | no |
| `dispatch_checked` | `"invalid_grant"` | `[CITED] src/authority.rs:4726@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Grant is `None` after the display lock revision/focus check. | before input | not stated | no |
| `dispatch_checked` | `"stale_geometry"` | `[CITED] src/authority.rs:4728@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority geometry epoch differs from grant's issued geometry epoch. | before input | not stated | no |
| `dispatch_checked` | `"stale_focus"` | `[CITED] src/authority.rs:4729@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority control epoch differs from grant's issued focus epoch. | before input | not stated | no |
| `dispatch_checked` | `"epoch_exhausted"` | `[CITED] src/authority.rs:4730@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Issued control epoch has reached `u64::MAX`. | before input | not stated | no |
| `dispatch_checked` | `"unsupported_capability"` | `[CITED] src/authority.rs:4740@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Owned browser lacks capability flag for requested gesture (`click`, `type_text`, `key`). | before input | not stated | yes: browser (`owned_browser`) |
| `dispatch_checked` | `"stale_frame"` | `[CITED] src/authority.rs:4746@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Browser publication is missing or its frame differs from `frame`. | before input | not stated | yes: browser (`owned_browser`) |
| `dispatch_checked` | `"unsupported_capability"` | `[CITED] src/authority.rs:4759@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Published owned browser document tab is not selected. | before input | not stated | yes: browser (`owned_browser`) |
| `dispatch_checked` | `"unproved_browser_field"` | `[CITED] src/authority.rs:4803@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Direct browser text insert requested without a proved browser readback. | before input | not stated | yes: browser (`owned_browser`) |
| `dispatch_checked` | `"ax_target_not_issued"` | `[CITED] src/authority.rs:4828@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Reader publication is missing or frame/drawable differs from current target. | before input | not stated | no |
| `dispatch_checked` | `"ax_receiver_changed"` | `[CITED] src/authority.rs:4837@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Previously unregistered non-editor raster target unexpectedly succeeded accessibility probe. | before input | not stated | no |
| `dispatch_checked` | `"ax_receiver_changed"` | `[CITED] src/authority.rs:4842@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Rechecked accessibility receiver differs from issued accessibility receiver. | before input | not stated | no |
| `dispatch_checked` | `"ax_editable_changed"` | `[CITED] src/authority.rs:4846@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Rechecked editable object differs from requested `ProgramTarget::Editable`. | before input | not stated | no |
| `dispatch_checked` | `"ax_receiver_changed"` | `[CITED] src/authority.rs:4852@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Incomplete accessibility tree has different editable snapshot than issued snapshot. | before input | not stated | no |
| `dispatch_checked` | `"ax_target_changed"` | `[CITED] src/authority.rs:4862@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Derived raster target from current snapshot differs from `program_target`. | before input | not stated | no |
| `dispatch_checked` | `"ax_receiver_changed"` | `[CITED] src/authority.rs:4870@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Cut-subtree document on Page Up/Down differs from issued snapshot document. | before input | not stated | no |
| `dispatch_checked` | `"ax_spreadsheet_focus_transition"` | `[CITED] src/authority.rs:4880@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Spreadsheet target receives Tab or Return chord; falls back to pixel settling. | before input | Comment: Calc commits the editor and transfers focus on Tab or Return; settle the transition on pixels. | yes: Calc (spreadsheet) |
| `dispatch_checked` | `"ax_target_changed"` | `[CITED] src/authority.rs:4890@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Reader lacks `raster_access` while verifying a `program_target`. | before input | not stated | no |
| `dispatch_checked` | `"multiline_text_unsupported"` | `[CITED] src/authority.rs:4897@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `VisualText` contains newline targeting a `"single_line"` text receiver. | before input | not stated | no |
| `dispatch_checked` | `"ax_edit_history_unproved"` | `[CITED] src/authority.rs:4904@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Ctrl+Z or Ctrl+Y chord targets a non-editable `ProgramTarget`. | before input | not stated | no |
| `dispatch_checked` | `"ax_edit_history_unproved"` | `[CITED] src/authority.rs:4910@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Edit history missing or bound to a different receiver on Ctrl+Z/Ctrl+Y. | before input | not stated | no |
| `dispatch_checked` | `"ax_edit_history_unproved"` | `[CITED] src/authority.rs:4918@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Editable text differs from expected undo (`after`) or redo (`before`) state. | before input | not stated | no |
| `dispatch_checked` | `"ax_ambiguous_target"` | `[CITED] src/authority.rs:4942@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `program_target` is `None` and current snapshot has ambiguous editable. | before input | not stated | no |
| `dispatch_checked` | `"ax_deadline"` | `[CITED] src/authority.rs:4945@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Current snapshot editable error string is `"ax_deadline"`; sets `ax_fallback`. | before input | not stated | no |
| `dispatch_checked` | `"ax_tree_incomplete"` | `[CITED] src/authority.rs:4946@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Current snapshot editable error string is `"ax_tree_incomplete"`; sets `ax_fallback`. | before input | not stated | no |
| `dispatch_checked` | `"ax_spreadsheet_editor_unavailable"` | `[CITED] src/authority.rs:4949@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Current snapshot editable is an error and receiver is spreadsheet; sets `ax_fallback`. | before input | not stated | yes: spreadsheet |
| `dispatch_checked` | `"ax_tree_incomplete"` | `[CITED] src/authority.rs:4952@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Current snapshot editable is another error and cut subtree list is non-empty. | before input | Comment: a bounded walk holds no AX witness for a cut subtree. | no |
| `dispatch_checked` | `"ax_tree_incomplete"` | `[CITED] src/authority.rs:4957@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Current snapshot editable is `Ok` and cut subtree list is non-empty. | before input | Comment (line 4950): a bounded walk holds no AX witness for a cut subtree. | no |
| `dispatch_checked` | `crate::atspi::AX_DEADLINE` | `[CITED] src/authority.rs:4963@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Accessibility recheck closure exceeds child deadline (`CHILD_DEADLINE`). | before input | not stated | yes: AT-SPI (`crate::atspi`) |
| `dispatch_checked` | `"ax_key_effect_unavailable"` | `[CITED] src/authority.rs:4973@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Program chord has no bound receiver and no prior `ax_fallback`. | before input | not stated | no |
| `dispatch_checked` | `"clipboard_source_unproved"` | `[CITED] src/authority.rs:4981@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `Gesture::Copy` requested without an editable `ProgramTarget`. | before input | not stated | no |
| `dispatch_checked` | `"multiline_text_receiver_unproved"` | `[CITED] src/authority.rs:5002@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `VisualText` transfer with newline or tab lacks proved `"multiline"` receiver. | before input | not stated | no |
| `dispatch_checked` | `"clipboard_receiver_unproved"` | `[CITED] src/authority.rs:5007@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Clipboard transfer requested without an editable `ProgramTarget`. | before input | not stated | no |
| `dispatch_checked` | `"clipboard_display_unproved"` | `[CITED] src/authority.rs:5011@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Clipboard transfer requested without an active display lock (`d` is `None`). | before input | not stated | no |
| `dispatch_checked` / `dispatch_grabbed` | `"drawable_obscured"` | `[CITED] src/authority.rs:5081@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Program has own popups while a guard or press is active. | before input | Comment: a Run still proves its steps on a view without popups. | no |
| `dispatch_checked` / `dispatch_grabbed` | `"stale_browser_target"` | `[CITED] src/authority.rs:5089@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Browser has popups while a guard is active. | before input | not stated | yes: browser |
| `dispatch_checked` / `dispatch_grabbed` | `"foreign_receiver"` | `[CITED] src/authority.rs:5135@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Focused X window client PID differs from owned browser window PID. | before input | not stated | yes: X11 / browser (`x11::client_pid`) |
| `dispatch_checked` / `dispatch_grabbed` | `"stale_focus"` | `[CITED] src/authority.rs:5148@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Focused X window changed while draining events after idle probe. | before input | not stated | yes: X11 (`x11::focus`) |
| `dispatch_checked` / `dispatch_grabbed` | `"input_state_changed"` | `[CITED] src/authority.rs:5167@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Pointer left screen, pointer button mask nonzero, or any key pressed. | before input | not stated | no |
| `dispatch_checked` / `dispatch_grabbed` | `"stale_process"` | `[CITED] src/authority.rs:5172@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Target PID start time or executable changed from recorded identity. | before input | not stated | yes: X11 (`x11::process_identity`) |
| `dispatch_checked` / `dispatch_grabbed` | `"input_state_changed"` | `[CITED] src/authority.rs:5194@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Staged click hit or pointer root coordinates differ from staged point. | during input | not stated | no |
| `dispatch_checked` / `dispatch_grabbed` | `"stale_hover_receiver"` | `[CITED] src/authority.rs:5196@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Window receiving click after hover differs from staged hover receiver. | during input | not stated | no |
| `dispatch_checked` / `dispatch_grabbed` | `"stale_geometry"` | `[CITED] src/authority.rs:5203@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Staged receiver X11 geometry differs from geometry recorded before hover. | during input | not stated | no |
| `dispatch_checked` / `dispatch_grabbed` | `stage.early = false; return Ok((None, staged))` | `[CITED] src/authority.rs:5228@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Early staged click saw changed pixels, baseline mismatch, canvas ineligible, or expiry. | during input | not stated | no |
| `dispatch_checked` / `dispatch_grabbed` | `overlap::UNQUALIFIED` | `[CITED] src/authority.rs:5239@4b468c5291efde39b51033d6cfc61c14c48cd03c` | (`#[cfg(test)]`) Strict overlap lane saw pre-button pixels differ from pre-hover baseline. | during input | Comment: Erratum 2, whole pre-button R against pre-hover baseline under this press's grab. | no |
| `dispatch_checked` / `dispatch_grabbed` | `overlap::UNQUALIFIED` | `[CITED] src/authority.rs:5250@4b468c5291efde39b51033d6cfc61c14c48cd03c` | (`#[cfg(test)]`) H2 resume slot saw pre-button pixels differ from bound baseline. | during input | Comment: Erratum 2 on the staged successor against baseline bound for its early motion. | no |
| `dispatch_checked` / `dispatch_grabbed` | `"stale_region"` | `[CITED] src/authority.rs:5286@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-staged, non-bound-text region pixels changed and not a program caret toggle. | before input | Comment on alternate branch: toggling back to original caret state cannot become visible effect. | no |
| `dispatch_checked` / `dispatch_grabbed` | `"not_program"` | `[CITED] src/authority.rs:5294@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Focus activation requested when `self.program` is `None`. | before input | not stated | no |

## Places that check the same thing twice (pairs of lines)

- `4652` and `4726`: both refuse with `"invalid_grant"` on `self.grant` (before display lock at 4652, after display lock / possible `self.revoke()` at 4726).
- `4728` and `5203`: both refuse with `"stale_geometry"` (authority geometry epoch at 4728, staged receiver X11 geometry after hover at 5203).
- `4729` and `5148`: both refuse with `"stale_focus"` (authority control epoch at 4729, live X11 focus across event drain at 5148).
- `4748` and `5097` (also `4797` and `5097`): `check_browser_raster_surface` called before grab (4748 for non-`VisualText`, 4797 for `VisualText` without text field) and again under grab with live `x11::browser_surface` popups (5097).
- `4758` and `4775`: identical call `browser.port.check_owned_document(&browser.profile, &self.x, &self.w, &at.document)?` before and after `owned_fields` / `prepare_raster_readback`.
- `4782` and `5095`: browser text surface check (`check_observed_browser_text_surface` before grab at 4782, `check_browser_text_surface` under grab at 5095).
- `4946` and `4952` (also `4952` and `4957`): `proof.ax_fallback.set(Some("ax_tree_incomplete"))` set on three branches (error string `"ax_tree_incomplete"` at 4946, other non-spreadsheet error with non-empty `cut` at 4952, `Ok` editable with non-empty `cut` at 4957).
- `4945` and `4963`: `"ax_deadline"` fallback from snapshot error at 4945 and `CHILD_DEADLINE` mapped to `crate::atspi::AX_DEADLINE` refusal at 4963.
- `5167` and `5194`: both refuse with `"input_state_changed"` (pointer screen/button/keymap idle check at 5167, staged hit and root pointer coordinate match at 5194).
- `5239` and `5250`: both (`#[cfg(test)]`) take `self.grant` and refuse with `overlap::UNQUALIFIED` when pre-button pixels differ from baseline (overlap lane at 5239, H2 resume slot at 5250).

## Counts and range

- **Row count:** 57
- **First line read:** 4607
- **Last line read:** 5306
