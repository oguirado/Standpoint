---
kind: doc
agent: geminitask
model: Gemini
role: auditor
env: container-x86_64
run: gt-20261222-p700100-01
key: rules-authority-6695
target: wiki
order: P700100
---

# P700100 · The rules that refuse, `src/authority.rs` lines 6695 to 7365

**TL;DR:** Static audit of `src/authority.rs` lines 6695–7365 at commit `4b468c5291efde39b51033d6cfc61c14c48cd03c` via `bench/packets/RULES-010.md`. Lists 85 places where the code refuses, stops accepting input, maps/propagates a refusal or cleanup fault, or exposes an uncertain/rollback state. Records duplicate check pairs across lines 6695–7365. No code changes, opinions, or designs included.

Source packet: `bench/packets/RULES-010.md` (`src/authority.rs` lines 6695–7365 at `4b468c5291efde39b51033d6cfc61c14c48cd03c`).

## 1. Rules that refuse, stop accepting input, or mark uncertain/unproved

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `profile_open` | `require(!q.proof_page, "invalid_arguments")` | 6696 ([CITED] src/authority.rs:6696@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `q.proof_page` is true. | before input | not stated | no |
| `profile_open` | `require(q.viewer == "none", "viewer_unavailable")` | 6699 ([CITED] src/authority.rs:6699@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `q.viewer` is not `"none"`. | before input | not stated | no |
| `profile_open` | `require(cdp \|\| q.route == "observe", "route_unavailable")` | 6701 ([CITED] src/authority.rs:6701@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `q.route` is neither `"cdp"` nor `"observe"`. | before input | not stated | no |
| `profile_open` | `p.portable()?` | 6703 ([CITED] src/authority.rs:6703@4b468c5291efde39b51033d6cfc61c14c48cd03c) | CDP route requested and profile fails portability check. | before input | not stated | no |
| `profile_open` | `x11::display_number(&q.display)?` | 6706 ([CITED] src/authority.rs:6706@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `q.display` is not a valid display number. | before input | not stated | no |
| `profile_open` | `self.require_display_available(n)?` | 6707 ([CITED] src/authority.rs:6707@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Display `n` is not available. | before input | not stated | no |
| `profile_open` | `Err(Fault::refuse("placement_unavailable"))` | 6715 ([CITED] src/authority.rs:6715@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Placement and mode are not desktop (when not private), private, or `(None, "launch")`. | before input | not stated | no |
| `profile_open` | `require(self.live.len() < 8, "session_limit")` | 6717 ([CITED] src/authority.rs:6717@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `self.live` already has 8 or more entries. | before input | not stated | no |
| `profile_open` | `require(desktop \|\| private, "placement_unavailable")` | 6721 ([CITED] src/authority.rs:6721@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Mode is `"attach"` and neither `desktop` nor `private` is true. | before input | not stated | no |
| `profile_open` | `Err(Fault::refuse("missing_witness"))` | 6725 ([CITED] src/authority.rs:6725@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Mode is `"attach"` and any of `xauthority`, `xid`, `pid`, `start_time` is missing. | before input | not stated | no |
| `profile_open` | `self.admit_attachment(n, &w, false, false)?` | 6728 ([CITED] src/authority.rs:6728@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Attachment rejected by `admit_attachment`. | before input | not stated | no |
| `profile_open` | `entry.binding.try_lock().map_err(try_lock_fault)?` | 6734 ([CITED] src/authority.rs:6734@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Binding mutex cannot be acquired without blocking. | before input | not stated | no |
| `profile_open` | `candidate.recheck()?` | 6736 ([CITED] src/authority.rs:6736@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Existing owned entry profile fails `recheck`. | before input | not stated | no |
| `profile_open` | `require(candidate.same_profile(&p), "window_profile_unproved")` | 6737 ([CITED] src/authority.rs:6737@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Existing owned entry profile does not match requested profile `p`. | before input | not stated | no |
| `profile_open` | `require(clients.len() <= 1, "ambiguous_window")` | 6750 ([CITED] src/authority.rs:6750@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Unknown window process has more than one profile client window. | before input | not stated | no |
| `profile_open` | `require(clients.first() == Some(&w), "window_profile_unproved")` | 6751 ([CITED] src/authority.rs:6751@4b468c5291efde39b51033d6cfc61c14c48cd03c) | First profile client does not equal witness `w`. | before input | not stated | no |
| `profile_open` | `require_child_room(Duration::from_secs(2))?` | 6753 ([CITED] src/authority.rs:6753@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Fewer than 2 s remain before connecting `ProfilePort`. | before input | not stated | no |
| `profile_open` | `Fault::refuse("window_profile_unproved")` | 6761 ([CITED] src/authority.rs:6761@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Non-CDP `ProfilePort::connect` fails with `"missing_endpoint"` or `"chrome_debugging_policy"`. | before input | not stated | yes, Chrome (`"chrome_debugging_policy"`) |
| `profile_open` | `require_child_room(Duration::from_secs(2))?` | 6766 ([CITED] src/authority.rs:6766@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Fewer than 2 s remain before reading profile proof. | before input | not stated | no |
| `profile_open` | `authority_live()?` | 6777 ([CITED] src/authority.rs:6777@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Authority is no longer live after attach confirmation. | before input | not stated | no |
| `profile_open` | `require(..., "invalid_launch")` | 6786 ([CITED] src/authority.rs:6786@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Launch sets witness fields or `desktop` mismatches `q.xauthority.is_some()`. | before input | not stated | no |
| `profile_open` | `require(!private, "display_occupied")` | 6788 ([CITED] src/authority.rs:6788@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Mode is `"launch"` and display `n` already has a private entry. | before input | not stated | no |
| `profile_open` | `self.admit_owned()?` | 6789 ([CITED] src/authority.rs:6789@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Owned session admission fails. | before input | not stated | no |
| `profile_open` | `p.clone_allowed(&self.work)?` | 6793 ([CITED] src/authority.rs:6793@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Non-desktop launch profile is not allowed to clone. | before input | not stated | no |
| `profile_open` | `authority_live()` | 6821 ([CITED] src/authority.rs:6821@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Authority is no longer live after launch confirmation. | before input | not stated | no |
| `profile_open` | `if e.code == "deadline"` (`"rollback_proved": true`) | 6840 ([CITED] src/authority.rs:6840@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Launch or CDP attach fails on deadline with verified rollback. | before input | not stated | no |
| `profile_open` | `Err(Fault::cleanup(format!("{e}; {clean}")))` | 6853 ([CITED] src/authority.rs:6853@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Launch/attach fails and rollback also fails; custody kept. | before input | not stated | no |
| `profile_open` | `Err(Fault::refuse("invalid_mode"))` | 6857 ([CITED] src/authority.rs:6857@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `q.mode` is neither `"attach"` nor `"launch"`. | before input | not stated | no |
| `open_owned_browser` | `require(crate::action::valid_id(&q.run), "invalid_run")` | 6869 ([CITED] src/authority.rs:6869@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `q.run` is not a valid action ID. | before input | not stated | no |
| `open_owned_browser` | `require(q.browser_family == "chrome", "unsupported_browser_family")` | 6870 ([CITED] src/authority.rs:6870@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `q.browser_family` is not `"chrome"`. | before input | not stated | yes, Chrome (`"chrome"`) |
| `open_owned_browser` | `require(q.profile_mode == "fresh", "unsupported_browser_url")` | 6873 ([CITED] src/authority.rs:6873@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `q.initial_url` starts with `"file:"` and `q.profile_mode` is not `"fresh"`. | before input | not stated | no |
| `open_owned_browser` | `crate::cdp::browser_url(&q.initial_url)?` | 6875 ([CITED] src/authority.rs:6875@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Non-`file:` initial URL rejected by `cdp::browser_url`. | before input | not stated | no |
| `open_owned_browser` | `require(..., "executable_replaced")` | 6879 ([CITED] src/authority.rs:6879@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Installed `google-chrome` identity differs from `q.executable_identity`. | before input | not stated | yes, Chrome (`"google-chrome"`) |
| `open_owned_browser` | `require(..., "unsupported_capability")` | 6892 ([CITED] src/authority.rs:6892@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Duplicate capabilities, missing `"observe"`, or capability outside observe/click/type/key. | before input | not stated | no |
| `open_owned_browser` | `Err(Fault::refuse("placement_unavailable"))` | 6895 ([CITED] src/authority.rs:6895@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `q.placement` is not `Placement::New`. | before input | not stated | no |
| `open_owned_browser` | `x11::display_number(display)?` | 6897 ([CITED] src/authority.rs:6897@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `display` is not a valid display number. | before input | not stated | no |
| `open_owned_browser` | `require(n > 0, "invalid_display")` | 6899 ([CITED] src/authority.rs:6899@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Display number `n` is not greater than 0. | before input | not stated | no |
| `open_owned_browser` | `self.require_display_available(n)?` | 6900 ([CITED] src/authority.rs:6900@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Display `n` is not available. | before input | not stated | no |
| `open_owned_browser` | `require(!self.live.values().any(\|e\| e.display == n), "display_occupied")` | 6903 ([CITED] src/authority.rs:6903@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Any live entry already uses display `n`. | before input | not stated | no |
| `open_owned_browser` | `Err(Fault::refuse("invalid_arguments"))` | 6932 ([CITED] src/authority.rs:6932@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Profile mode, identity, root, or label does not match allowed arms. | before input | Comment (6914): path names the profile in Standpoint's own store; any other one is refused. | no |
| `open_owned_browser` | `self.admit_owned()?` | 6935 ([CITED] src/authority.rs:6935@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Owned session admission fails. | before input | not stated | no |
| `open_owned_browser` | `require(self.live.len() < 8, "session_limit")` | 6936 ([CITED] src/authority.rs:6936@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `self.live` already has 8 or more entries. | before input | not stated | no |
| `open_owned_browser` | `require_child_room(crate::cdp::OWNED_READY_ROOM)?` | 6979 ([CITED] src/authority.rs:6979@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Insufficient deadline room before `owned_ready` CDP check. | before input | not stated | no |
| `open_owned_browser` | `Fault::runtime("missing CDP pipe")` | 6982 ([CITED] src/authority.rs:6982@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Owned browser launch returned no CDP pipe. | before input | not stated | no |
| `open_owned_browser` | `authority_live()?` | 6990 ([CITED] src/authority.rs:6990@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Authority is no longer live after CDP readiness check. | before input | not stated | no |
| `open_owned_browser` | `authority_live()?` | 7013 ([CITED] src/authority.rs:7013@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Open deadline is set and authority is no longer live. | before input | not stated | no |
| `open_owned_browser` | `attempt["rollback_proved"] = json!(true)` | 7052 ([CITED] src/authority.rs:7052@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Launch/attach failed and rollback succeeded. | before input | not stated | no |
| `open_owned_browser` | `Fault::cleanup(format!("{e}; {clean}"))` | 7059 ([CITED] src/authority.rs:7059@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Launch/attach failed and cleanup also failed; custody kept. | before input | not stated | no |
| `open_program` | `require(crate::action::valid_id(&q.run), "invalid_run")` | 7080 ([CITED] src/authority.rs:7080@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `q.run` is not a valid action ID. | before input | not stated | no |
| `open_program` | `require(..., "invalid_arguments")` | 7084 ([CITED] src/authority.rs:7084@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `executable_identity` is set with non-`New` placement or with `seeds`. | before input | not stated | no |
| `open_program` | `x11::display_number(q.display())?` | 7086 ([CITED] src/authority.rs:7086@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `q.display()` is not a valid display number. | before input | not stated | no |
| `open_program` | `self.require_display_available(n)?` | 7087 ([CITED] src/authority.rs:7087@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Display `n` is not available. | before input | not stated | no |
| `open_program` | `require(!self.live.values().any(\|e\| e.display == n), "display_occupied")` | 7092 ([CITED] src/authority.rs:7092@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `Placement::New` and any live entry already uses display `n`. | before input | not stated | no |
| `open_program` | `require(host == &self.incarnation, "foreign_host")` | 7102 ([CITED] src/authority.rs:7102@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `Placement::Join` host does not equal `self.incarnation`. | before input | not stated | no |
| `open_program` | `Fault::refuse("not_program")` | 7107 ([CITED] src/authority.rs:7107@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `Placement::Join` session is missing, on wrong display, or not owned. | before input | not stated | no |
| `open_program` | `.try_lock().map_err(try_lock_fault)?` | 7110 ([CITED] src/authority.rs:7110@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Binding mutex cannot be acquired without blocking. | before input | not stated | no |
| `open_program` | `Fault::refuse("not_program")` | 7114 ([CITED] src/authority.rs:7114@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Joined session binding has no `program`. | before input | not stated | no |
| `open_program` | `self.admit_owned()?` | 7118 ([CITED] src/authority.rs:7118@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Owned session admission fails. | before input | not stated | no |
| `open_program` | `require(..., "stale_process")` | 7146 ([CITED] src/authority.rs:7146@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Enrolled `program.process_root` does not match `info["app"]` pid/start_time. | before input | not stated | no |
| `open_program` | `authority_live()?` | 7163 ([CITED] src/authority.rs:7163@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Authority is no longer live after program launch. | before input | not stated | no |
| `open_program` | `Err(Fault::cleanup(format!("{e}; {clean}")))` | 7176 ([CITED] src/authority.rs:7176@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Program launch failed and rollback also failed; custody kept. | before input | not stated | no |
| `open_program` | `Err(Fault::refuse(...unwrap_or("ax_bridge_unavailable")))` | 7188 ([CITED] src/authority.rs:7188@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `executable_identity` is set and program access service is missing. | before input | not stated | no |
| `open_program` | `authority_live().and_then(\|()\| self.start_run(&q.run, &id))` / `Fault::cleanup` | 7217 ([CITED] src/authority.rs:7217@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Authority not live or `start_run` fails after publish; closes instance. | before input | not stated | no |
| `admit_attachment` | `require(..., "target_already_bound")` | 7238 ([CITED] src/authority.rs:7238@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Same surface with provider, or owned entry with receiver. | before input | not stated | no |
| `admit_attachment` | `require(..., "target_already_bound")` | 7248 ([CITED] src/authority.rs:7248@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Receiver attaches to a pid belonging to an owned program group. | before input | Comment (7241): every window of an owned program, dialogs included, belongs to its instance. | yes, dialog windows (comment: `dialogs`) |
| `admit_attachment` | `e.binding.try_lock().map_err(try_lock_fault)?.holder.ai()?` | 7252 ([CITED] src/authority.rs:7252@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Binding lock fails or existing holder is not AI. | before input | not stated | no |
| `attach` | `require(browser.is_none() \|\| ax.is_none(), "ambiguous_receiver")` | 7272 ([CITED] src/authority.rs:7272@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Both `browser` and `ax` registrations are provided. | before input | not stated | no |
| `attach` | `self.ledger.check_unused(&registration.run)?` | 7274 ([CITED] src/authority.rs:7274@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Browser registration run ID was already used. | before input | not stated | no |
| `attach` | `require(self.live.len() < 8, "session_limit")` | 7276 ([CITED] src/authority.rs:7276@4b468c5291efde39b51033d6cfc61c14c48cd03c) | `self.live` already has 8 or more entries. | before input | not stated | no |
| `attach` | `x11::local_display(&display)?` | 7278 ([CITED] src/authority.rs:7278@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Browser attach display is not a valid local display. | before input | not stated | no |
| `attach` | `x11::display_number(&display)?` | 7280 ([CITED] src/authority.rs:7280@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Non-browser attach display is not a valid display number. | before input | not stated | no |
| `attach` | `r.validate_pin()?` | 7283 ([CITED] src/authority.rs:7283@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Remote viewer pin validation fails. | before input | not stated | no |
| `attach` | `self.admit_attachment(n, &w, provider.is_some(), receiver)?` | 7287 ([CITED] src/authority.rs:7287@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Attachment rejected by `admit_attachment`. | before input | not stated | no |
| `attach` | `require_child_room(Duration::from_secs(3))?` | 7291 ([CITED] src/authority.rs:7291@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Fewer than 3 s remain before creating `Checkbox` (`ax`). | before input | not stated | no |
| `attach` | `require_child_room(Duration::from_secs(3))?` | 7296 ([CITED] src/authority.rs:7296@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Fewer than 3 s remain before opening `Browser`. | before input | not stated | no |
| `attach` | `authority_live()?` | 7298 ([CITED] src/authority.rs:7298@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Authority is no longer live after `Browser::open`. | before input | not stated | no |
| `attach` | `require_child_room(viewer_observe_cap(&viewer))?` | 7317 ([CITED] src/authority.rs:7317@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Insufficient deadline room before creating `vm::Viewer`. | before input | not stated | no |
| `attach` | `same_publication(epoch, (b.geometry, b.control))?` | 7320 ([CITED] src/authority.rs:7320@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Geometry or control epoch changed during `vm::Viewer::new`. | before input | not stated | no |
| `attach` | `authority_live()?` | 7321 ([CITED] src/authority.rs:7321@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Authority is no longer live after viewer attach. | before input | not stated | no |
| `attach` | `require_child_room(Duration::from_secs(3))?` | 7330 ([CITED] src/authority.rs:7330@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Fewer than 3 s remain before `ax.observe`. | before input | not stated | no |
| `attach` | `same_publication(epoch, (b.geometry, b.control))?` | 7334 ([CITED] src/authority.rs:7334@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Geometry or control epoch changed during `ax.observe`. | before input | not stated | no |
| `attach` | `agreement.check_action(proof["node"]["action"].is_number())?` | 7335 ([CITED] src/authority.rs:7335@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Provider agreement rejects whether `proof["node"]["action"]` is numeric. | before input | not stated | no |
| `attach` | `authority_live()?` | 7337 ([CITED] src/authority.rs:7337@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Authority is no longer live after AX attach. | before input | not stated | no |
| `browser_fixture` | `.expect("owned browser fixture")` | 7361 ([CITED] src/authority.rs:7361@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Test fixture binding has no `owned_browser`. | no input at all | not stated | no |
| `browser_fixture` | `b.uncertain` | 7363 ([CITED] src/authority.rs:7363@4b468c5291efde39b51033d6cfc61c14c48cd03c) | Returns binding's `uncertain` flag in test fixture. | no input at all | not stated | no |

## 2. Duplicate checks (pairs of lines)

- `(6706, 6897)`, `(6706, 7086)`, `(6706, 7280)`, `(6897, 7086)`, `(6897, 7280)`, `(7086, 7280)`: `x11::display_number` validates the display string in `profile_open`, `open_owned_browser`, `open_program`, and `attach`.
- `(6707, 6900)`, `(6707, 7087)`, `(6900, 7087)`: `self.require_display_available(n)` checks display availability in `profile_open`, `open_owned_browser`, and `open_program`.
- `(6715, 6721)`: `Fault::refuse("placement_unavailable")` in `profile_open` (line 6715 checks placement/mode tuple before match; line 6721 re-checks `desktop || private` inside `"attach"`).
- `(6717, 6936)`, `(6717, 7276)`, `(6936, 7276)`: `require(self.live.len() < 8, "session_limit")` in `profile_open`, `open_owned_browser`, and `attach`.
- `(6728, 7287)`: `self.admit_attachment(...)` called in both `profile_open` and `attach`.
- `(6734, 7110)`: `try_lock().map_err(try_lock_fault)` in `profile_open` and `open_program` (and `7252` in `admit_attachment`).
- `(6753, 6766)`: `require_child_room(Duration::from_secs(2))` checked before `ProfilePort::connect` and again before `port.read` in `profile_open`.
- `(6777, 6821)`: `authority_live()` checked in both `"attach"` and `"launch"` arms of `profile_open`.
- `(6788, 6903)`, `(6903, 7092)`: `"display_occupied"` checked in `profile_open` (`!private`), `open_owned_browser`, and `open_program`.
- `(6789, 6935)`, `(6789, 7118)`, `(6935, 7118)`: `self.admit_owned()` checked in `profile_open`, `open_owned_browser`, and `open_program`.
- `(6869, 7080)`: `require(crate::action::valid_id(&q.run), "invalid_run")` in `open_owned_browser` and `open_program`.
- `(6990, 7013)`: `authority_live()` checked twice in `open_owned_browser` (unconditionally at 6990, and again at 7013 when `open_deadline().is_some()`).
- `(7107, 7114)`: `Fault::refuse("not_program")` checked twice in `open_program` (`Placement::Join`: live entry lookup/filter at 7107, then `b.program.as_ref()` at 7114).
- `(7163, 7217)`: `authority_live()` checked twice in `open_program` (before `self.publish` at 7163, and again after `self.publish` at 7217 before `self.start_run`).
- `(7238, 7248)`: `"target_already_bound"` checked twice in `admit_attachment` (same surface/owned entry at 7238, then owned program process group membership at 7248).
- `(7291, 7296)`, `(7291, 7330)`, `(7296, 7330)`: `require_child_room(Duration::from_secs(3))` in `attach`.
- `(7298, 7321)`, `(7298, 7337)`, `(7321, 7337)`: `authority_live()` checked across browser, viewer, and AX attach branches in `attach`.
- `(7320, 7334)`: `same_publication(epoch, (b.geometry, b.control))` in `attach` (once for `viewer`, once for `ax`+`provider`).

## 3. Count and range

- **Row count:** 85
- **First line read:** 6695
- **Last line read:** 7365
