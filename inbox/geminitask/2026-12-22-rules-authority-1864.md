---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: gt-20261222-p700030-a1
key: rules-authority-1864
target: wiki
order: P700030
---

Static audit of `[CITED] src/authority.rs:1864-2619@4b468c5291efde39b51033d6cfc61c14c48cd03c` (`bench/packets/RULES-003.md`).

## 1. Refusal, input-stop, and uncertainty rules

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `ProgramAx::project` | `"pending"` / `error.code` | 1869 | `ProgramAx` is `Pending(error)` | no input at all | not stated | no |
| `ProgramAx::project` | `"unavailable"` / `error.code` | 1873 | `ProgramAx` is `Unavailable(error)` | no input at all | not stated | no |
| `ProgramAx::project` | `"unavailable"` | 1881 | Joined sample has incomplete tree or spreadsheet editable is not `Ok` | no input at all | not stated | yes: `spreadsheet` |
| `ProgramPublication::raster_input` | `(false, false, false)` | 1912 | `raster_snapshot(main, true)` returns `Err(_)` | before input | not stated | no |
| `ProgramEdit::opening` | `"ax_registration_pending"` | 1943 | `self.reader` is `Ok(_)` while opening publication | before input | not stated | no |
| `ProgramEdit::opening` | `error.clone()` | 1944 | `self.reader` holds `Err(error)` | before input | not stated | no |
| `ProgramEdit::raster_target` | `"ax_ambiguous_target"` | 1986 | More than one click control or editable matches gesture | before input | not stated | no |
| `ProgramEdit::probe` | `error.clone()` | 1999 | `self.reader` holds an error | before input | not stated | no |
| `ProgramEdit::probe` | `WINDOW_MISMATCH` | 2000 | `title` is `None` | before input | not stated | no |
| `ProgramEdit::probe` | `"ax_deadline"` | 2016 | Remaining probe budget after post-probe reserve is zero | before input | Room to capture pixels, publish pending result, or refuse input (comment line 2008) | no |
| `ProgramEdit::probe` | `"ax_multiple_program_windows"` | 2039 | `multiple`, not `modal`, and editable error is `"ax_ambiguous_window"` | before input | Marks lack of single-document editable witness across multiple windows (comment line 2030) | no |
| `ProgramEdit::raster_text_receiver` | `false` | 2070 | Main window is `gedit` and no editable target is focused | before input | not stated | yes: `gedit` |
| `ProgramEdit::joined_raster_input` | `pointer = false` | 2078 | `snapshot.editable` error starts with `"ax_ambiguous"` (helper line 2098) | before input | not stated | no |
| `ProgramEdit::joined_raster_input` | `key = false` | 2083 | `raster_target` fails or returns `None` while `pointer` is false | before input | not stated | no |
| `ProgramEdit::joined_raster_input` | `text = false` | 2090 | `key` is false or `raster_text_receiver` returns false | before input | not stated | no |
| `ProgramEdit::click` | `None` | 2120 | Publication frame or drawable differs from requested `frame` or `w` | before input | not stated | no |
| `ProgramEdit::click` | `None` | 2125 | Target id prefix differs from `frame` or index is non-canonical | before input | not stated | no |
| `ProgramEdit::view` | `"unavailable"` | 2135 | Default status before snapshot editable `Ok` branch runs | no input at all | not stated | no |
| `ProgramEdit::view` | `reason` (from `snapshot.editable`) | 2139 | Published snapshot `editable` is `Err(reason)` | no input at all | not stated | no |
| `ProgramEdit::view` | `"click_budget_omitted"` | 2145 | `snapshot.click_budget_omitted_count > 0` | no input at all | not stated | no |
| `ProgramEdit::view` | `"click_inventory_changed"` | 2149 | No walk failure and `click_inventory_stable` is false | no input at all | not stated | no |
| `ProgramEdit::view` | `"ax_tree_cut"` | 2152 | `snapshot.cut` is not empty | no input at all | not stated | no |
| `Activation::new` | `"stale_focus"` | 2221 | Current X11 input focus differs from `source.xid` | before input | not stated | no |
| `Activation::new` | `"unjoined_effect"` | 2231 | Opening lacks main source or has dialog; closing mismatches dialog, root parent, or `PARENT` revert | before input | not stated | yes: `dialog` |
| `Activation::focus_event` | `self.invalid = true` | 2302 | Focus event `mode` is not `NotifyMode::NORMAL` | during input | not stated | no |
| `Activation::focus_event` | `self.invalid = true` | 2334 | Focus event `(cut, enter, detail)` is not an allowed transition | during input | not stated | no |
| `Activation::observe` | `self.invalid` | 2349 | `CreateNotify` under root for protected window or already-mapped window | during input | not stated | no |
| `Activation::observe` | `self.invalid` | 2351 | Opening observes duplicate non-override-redirect `CreateNotify` under root | during input | not stated | no |
| `Activation::observe` | `self.invalid` | 2358 | `MapNotify` on root duplicates map, maps main, or maps dialog unexpectedly | during input | not stated | yes: `dialog`, `override_redirect` |
| `Activation::observe` | `self.invalid` | 2374 | Unexpected `UnmapNotify` on root for protected or non-`input_only` window | during input | not stated | yes: `input_only` |
| `Activation::observe` | `self.invalid` | 2380 | `DestroyNotify` for dialog while opening or in `Source`, `Unmapped`, or `Reverting` | during input | not stated | yes: `dialog` |
| `Activation::observe` | `self.invalid` | 2388 | `DestroyNotify` for main window or tracked mapped competitor | during input | not stated | no |
| `Activation::observe` | `self.invalid` | 2394 | `ReparentNotify` for protected window or tracked mapped competitor | during input | not stated | no |
| `Activation::observe` | `self.invalid = true` | 2399 | `PropertyNotify` changes `WM_TRANSIENT_FOR` on main or dialog | during input | not stated | yes: `WM_TRANSIENT_FOR` |
| `Activation::observe` | `self.invalid = true` | 2401 | `CirculateNotify` observed for main or dialog | during input | not stated | no |
| `Activation::observe` | `self.invalid` | 2416 | `ConfigureNotify` on protected window differs from expected restack geometry | during input | not stated | no |
| `Activation::valid` | `"unjoined_effect"` | 2423 | `self.invalid` is true (called by `ready` at line 2449) | after input | not stated | no |
| `Activation::check_competitors` | `"unjoined_effect"` | 2435 | Mapped competitor window class is not `WindowClass::INPUT_ONLY` | after input | Excludes non-`INPUT_ONLY` competitors because vanished mappings or transient hints cannot prove exclusion (comment lines 2433–2434) | yes: `WindowClass::INPUT_ONLY` |
| `Activation::ready` | `"unjoined_effect"` | 2457 | Closing at `Source`: focus, revert, modal, or owner birth/exe changed | after input | not stated | yes: `modal` |
| `Activation::ready` | `"unjoined_effect"` | 2469 | Closing past `Source`: cut not `Root`, focus not root, revert not `NONE`, or modal present | after input | not stated | yes: `modal` |
| `Activation::ready` | `"unjoined_effect"` | 2478 | Closing dialog is neither destroyed-absent nor unmapped transient of main | after input | not stated | yes: `dialog`, `transient` |
| `Activation::ready` | `"unjoined_effect"` | 2490 | Opening: focus is not `main` or revert mode changed | after input | not stated | no |
| `Activation::ready` | `"unjoined_effect"` | 2508 | Opening finds more than one candidate transient `INPUT_OUTPUT` window | after input | not stated | yes: `WindowClass::INPUT_OUTPUT`, `transient` |
| `Activation::ready` | `"unjoined_effect"` | 2512 | Candidate dialog not in `created` or `x11::top` differs from `id` | after input | not stated | yes: `dialog` |
| `Activation::ready` | `"foreign_transient"` | 2517 | Candidate dialog has no client PID | after input | not stated | yes: `transient` |
| `Activation::ready` | `"foreign_transient"` | 2520 | Candidate dialog PID is not present in `owners` | after input | not stated | yes: `transient` |
| `Activation::ready` | `"stale_process"` | 2530 | Watched dialog owner PID missing or birth/executable changed | after input | not stated | yes: `dialog` |
| `Activation::ready` | `"unjoined_effect"` | 2536 | Watched dialog client PID or `transient` parent no longer matches | after input | not stated | yes: `transient` |
| `Activation::ready` | `"unjoined_effect"` | 2541 | With `modal == None`, watched dialog not in `created` or already in `mapped` | after input | not stated | yes: `modal`, `dialog` |
| `Activation::ready` | `"unjoined_effect"` | 2547 | With `modal == Some`, modal differs from watched dialog or dialog not in `mapped` | after input | not stated | yes: `modal`, `dialog` |

## 2. Pairs of lines that check the same thing twice

- `1944` and `1999`: `self.reader` error checked in `ProgramEdit::opening` and again in `ProgramEdit::probe` `[CITED] src/authority.rs:1944@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/authority.rs:1999@4b468c5291efde39b51033d6cfc61c14c48cd03c`.
- `2221` and `2458` / `2491`: `focus.focus` equality checked in `Activation::new` and again in `Activation::ready` `[CITED] src/authority.rs:2221@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/authority.rs:2458@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/authority.rs:2491@4b468c5291efde39b51033d6cfc61c14c48cd03c`.
- `2230` and `2460` / `2473` / `2548`: `direct_modal` checked in `Activation::new` and again in `Activation::ready` `[CITED] src/authority.rs:2230@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/authority.rs:2460@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/authority.rs:2473@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/authority.rs:2548@4b468c5291efde39b51033d6cfc61c14c48cd03c`.
- `2505` and `2517` / `2520`: `x11::client_pid(x, id)` ownership checked in candidate loop and again immediately after for `foreign_transient` `[CITED] src/authority.rs:2505@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/authority.rs:2517@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/authority.rs:2520@4b468c5291efde39b51033d6cfc61c14c48cd03c`.
- `2505` and `2537`: `x11::client_pid(x, id)` checked in candidate loop and again for the watched dialog `[CITED] src/authority.rs:2505@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/authority.rs:2537@4b468c5291efde39b51033d6cfc61c14c48cd03c`.
- `2506` and `2537`: `x11::transient(x, id)? == Some(self.main.xid)` checked in candidate loop and again for the watched dialog `[CITED] src/authority.rs:2506@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/authority.rs:2537@4b468c5291efde39b51033d6cfc61c14c48cd03c`.
- `2513` and `2542`: `self.created.contains(&id)` checked when enrolling `candidate` and again when `modal.is_none()` `[CITED] src/authority.rs:2513@4b468c5291efde39b51033d6cfc61c14c48cd03c` `[CITED] src/authority.rs:2542@4b468c5291efde39b51033d6cfc61c14c48cd03c`.

## 3. Summary counts

- Rows: **50**
- First line read: **1864**
- Last line read: **2619**
