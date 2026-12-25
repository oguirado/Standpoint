# Operate Standpoint over MCP

Start the installed entry point with `mcp` and no task argument. Keep the same stdio connection for the sessions it owns. The client initializes MCP and reads `tools/list`. Use the advertised argument schema. The first text content item from `tools/call` is a JSON reply with `ok`, `code` and `result`. An observation can also carry PNG content. Inspect `code` and the result's delivery and effect fields even when `ok` is true. [MCP and CLI rows](../MAP.md#promises) · [Wire schema](../contracts/control-v2.schema.json)

Open, Observe, Propose, Wait Verify, Run and Close return compact MCP replies by default. Pass `"detail": "full"` to include hashes, timing, evidence references and complete receipts. For diagnostics on a submitted request, keep the original request and ID, or use Run rejoin with the original `run_id`. For each session, keep the latest `capabilities` from its views on this MCP connection. A later compact view carries them again when they change. When a view has a named control, `unnamed_marks_omitted` counts visual marks left out of `targets`. Add `"marks": true` to Observe to include those marks within the requested view and its target limits. [Compact reply contract](../contracts/control-v2.schema.json#/$defs/McpCompactReply)

## Run a bounded plan

On a dynamic connection, check `tools/list` for `standpoint_run`. If the installed Run probe fails, the tool stays listed, the server logs the reason once when the connection initializes, and `standpoint_capabilities` reports `result.run.available=false` with the reason and a remedy. Calls to the tool return `REFUSED` without sending input. `standpoint doctor` reports the status under `plans`. Use `standpoint_propose` and `standpoint_wait_verify` for individual actions while Run is unavailable. [Run ownership](../MAP.md#bounded-runs-over-mcp)

A Run accepts up to 64 submitted steps. Standpoint budgets generated focus clicks and repeated presses separately. A Run can request up to 55000 ms. A short key step can include `count`. The folded receipt reports acknowledged presses in `keys_sent`. In a witnessed field, an arrow, Home, End, Page Up or Page Down can continue after an unchanged caret when the same field held focus. That step is `UNPROVED` with `reason: "caret_unchanged"` and ends the verified prefix.

A short Browser `type` can continue through the same field's suggestions when its focus click opens them. A different field's suggestions, a permission dialog or a password field stops the step.

Use the first view from session open or select targets from a fresh `standpoint_observe` reply. Send the view's opaque `context`, a new `run_id` and `steps`. The server fills in the execution mode, schema, evidence policy and any omitted timeouts within the existing Run and step limits. A timeout refusal can name the field in `result.path` and its admission minimum in `result.minimum_ms`. A Browser click that expects a new document reserves time for its input acknowledgment, then checks the document within the remaining time. If the click arrives but the document remains unproved at the deadline, use the receipt and observe before acting again. Omit the control fields `request_id` and `dry_run` in both modes.

Put ordinary actions directly in `steps`. Use `{"kind":"click","target":"<issued ID>"}`, `{"kind":"type","target":"<issued field ID>","text":"Ada"}` or `{"kind":"key","keysym":"End"}`. Omit a type's target to use the focused field. A step takes a text of up to 64 KiB, and `{"kind":"paste","text":"..."}` [inserts it exactly](#insert-exact-text). In a Browser proposal or short Run, type with an issued field ID focuses that field before typing. In a Program, press the field, then type. In a Browser, Standpoint rechecks the field after the focus click, including a replacement that retains its identity. If the field is not ready for the text then, for example because the page took the focus back, the proposal returns `UNPROVED` with `delivered`. The click into the field arrived, the text was not sent, and `next_action` says both. Runs journal Browser focus separately in `result.focus_receipts`. The main receipts use the indices of your submitted actions. The text counts as verified only after value readback. In a Browser, use `replace: true` to replace an editable field in a proposal or Run. Typing into a Browser field that already held text reports up to 80 characters of the verified value, in `result.value` for a proposal and `receipts[].value` for a Run. [Fields that name a secret](#what-a-receipt-can-hold) get no `value`. Short visual actions use the proposal point and optional region fields. A short step accepts `timeout_ms`, `expect` and `wait_until`. When its action and route cannot prove the requested expectation, it uses their default proof. A key can name its target. Use an issued ID string or an `id` locator. A duplicate `action` or `target_id` must match the short action or target. Use the extended `action`, `target` and `expect` form for relations. [Short actions](../contracts/standpoint-run-v1.schema.json#/$defs/ShortStep)

After a Program `click_at`, contiguous short `key` and `type` steps with no target go to the keyboard as `key_visible` and `type_visible`, under the rules of [plans by picture](#plans-by-picture).

For Browser Runs, the outcome depends on the receiver and proof.

| Step | Form with a focused single-line input and navigable submit | Focused native select | Plain page without an editable receiver or a navigating button |
|---|---|---|---|
| Short Enter | Settles on a verified document transition | `unsupported_capability` | `unknown_target` |
| Short Right | Reads back caret movement | `unsupported_capability` | `unknown_target` |
| Enter with `expect: state` | `unsupported_expectation` | `unsupported_capability` | `unsupported_capability` |
| Click with `expect: document` | Settles on a verified transition from the submit button | `unsupported_capability` | An offered first click can arrive and stop `UNPROVED` |
| Down with `expect: value` | `unsupported_expectation` | `unsupported_expectation` | `unsupported_expectation` |

Use `{"kind":"type","target":"<select ID>","text":"Blue"}` in Propose or as a Run step. To choose from a list, type the option's text into it. Standpoint matches the whole label or option text without case or outer space, then tries a unique prefix. On refusal, Propose offers nearby options in `error_detail.options`. It reports the read-back label in `result.chosen`, including the value remaining when a page reverts the change. Observe with the current context and the select ID as `target` to see up to 30 options and `option_count`. A multiple select adds the option by default. Pass `"replace":true` to select only that option. Chrome can use a real arrow key for an adjacent option in a focused select. A direct assignment sends one `input` and one `change` with `isTrusted=false`. Run receipts report `chosen`, nearby `options` on refusal, and `popup_closed` when Standpoint dismisses a list or a saved form suggestion. A choice that immediately submits the form and loads a new document reports `document_changed` in the Run receipt. In an already open native list, use Down, Up, Home, End, letters, Return or Escape. A Run step with an extra field reports `unknown_field` with its exact path, such as `/steps/2/action/extra`, and the fields accepted there.

Omit `return` for a continuation after a fresh Browser or Program Run sends input and releases custody. Use `"return": "compact"` to request a view explicitly, including for a read-only Run. Use `"return": "token"` for the terminal reply. When present, `successor.observation` includes the targets and indexes the PNG content item. Use `successor.context` with a new Run or Propose before `successor.context_ttl_ms` expires. Use any `successor.next_cursor` with Observe and the Run's top-level lease `context`. If the successor is absent, use Observe when custody permits. Rejoin returns the journaled result under the original Run ID.

An acknowledged raster click can end `UNPROVED` with `region_change_unproved` when click-bound readback is missing. Before typing into a retained native datalist target, check the top-level `limitations` in `standpoint_observe` for `unproved_browser_popup:datalist-<id>`. Use individual proposals for Browser selects and to prove a script button's change. A Run can only [press it without proof](#press-a-button-without-proof). Public Run reserves `skill`, `chain`, `settlement` and `max_in_flight`. [Route evidence](../MAP.md#bounded-runs-over-mcp)

Match each target to its actions and proof. Issued IDs take `click`, `type` or `key` with `state`, `value` or `document`. A `point` or `match` takes `click_at`, `right_click`, `double_click`, `drag`, `scroll`, `type`, `key`, `keys` or `hold` with `region`. For a form, click each field and type into the same ID. You can include the submit step in the same Run. In a Browser, observe again after a `point` step before using IDs. A plan that mismatches them returns `REFUSED` before input with `result.path`, such as `/steps/1/target`, and the admitted kinds in `result.expected`. If `next_action` offers the same context, correct that step and execute with a new `run_id` without observing again. Otherwise observe first. [Run proof routes](../MAP.md#bounded-runs-over-mcp)

To wait for a Browser answer, send a `wait` step with one of these `wait_until` predicates. Name the pane with the issued ID of any control inside it.

```json
{"kind": "appears", "container": {"kind": "id", "id": "<issued ID>"}, "role": "button", "name": "Copy"}
{"kind": "text_stable", "container": {"kind": "id", "id": "<issued ID>"}, "for_ms": 3000}
```

Omit `container` to watch the main page. An issued control selects the nearest log, feed, main, dialog, tabpanel, complementary, navigation or vertically scrolling pane around that control, or the page. `appears` needs one new visible match. `text_stable` needs text that differs from the start of the wait and then stays the same. `result.receipts[].matched` gives the match and its box, or the digest, length and stable time of the text. A wait receipt can also report `quiet_ms`, the sampled time since the text last changed. It includes `page_busy: true` while the document is loading and omits the field when activity cannot be established. For a chat answer, use `appears` to wait for a control shown only when generation finishes, since `text_stable` can match a pause.

A final Browser page wait can use `timeout_ms` up to 50000 ms with a Run timeout up to 55000 ms. Supply the step timeout explicitly for a long wait. An omitted step timeout uses the ordinary Run step default. Leave time in the Run for setup, earlier steps and the reply view. A fresh final page wait that stops with `wait_unmet` can include `result.observation`, a PNG and a top-level action `context` regardless of `return`. When the final wait completes, MCP can include the same view with `"return": "compact"` or when `return` is omitted after the Run sends input. A successful wait-only Run requires `"return": "compact"` to include the view. Use the returned context with a new `run_id` and the same predicate. Keep an existing container ID even when that control left the view. Observe again when the reply lacks a continuation context. The first baseline holds until input is sent, so an answer that arrives between two Runs still counts. Observe before starting because what is already there never matches. A request to take control stops the wait with `control_requested`. The wait also ends early on `ambiguous_target`, `container_lost` or `rotated_document`.

### Plans by picture

A program that gives no names takes whole plans too. Every action that `standpoint_propose` takes by picture is a step, in the same form: `click_at`, `right_click`, `double_click`, `drag`, `scroll`, `key_visible`, `type_visible`, `paste` with a `text` and [`hold`](#hold-keys-or-a-button-while-the-pointer-moves). Give the points of all steps in the pixels of the picture that you looked at.

```json
[{"kind": "key_visible", "keysym": "ctrl+g"}, {"kind": "type_visible", "text": "38\n"},
 {"kind": "type_visible", "text": "# here\n"}, {"kind": "key_visible", "keysym": "ctrl+s"}]
```

- **Before a press** the place under its point must look as in your picture. If an earlier step changed it, the Run stops with `stale_region` and does not press. Put such a press into the next plan.
- **Keys and text** go out while the keyboard is where it was or in a window that the plan opened. When a window that the plan opened closes, or a dialog, the window that it came from gets the keyboard back and the plan goes on. When any other window closes by itself, or the keyboard goes elsewhere, the Run stops with `stale_focus`: the next text was meant for that window.
- **`region` only says where you expect the change.** It never holds a step back. After a key that names one, the Run waits for a change there once anything else on the screen has changed, up to the step's `timeout_ms`.
- **Between steps** the Run waits until the screen has held still for a fifth of a second. A caret, a clock and other areas that repeat do not count.
- **The plan goes on** when anything on the screen answered: in the region, elsewhere, a menu, a new window. It also goes on after a key that changed nothing, after a press on the line of the caret in the field that has the keyboard already, and after a text that stands right before the caret. Any other press or text that changed nothing ends it, because it went to the wrong place.
- **A paste that nobody took ends the plan** with `clipboard_transfer_unproved`, and `inputs` lists it as `not taken`.
- **A dialog ends the plan** with `dialog_open` before the next step. Answer it from the picture in the reply.

Each receipt keeps its own word. An `UNPROVED` step names its `reason`, and `changed` gives up to three boxes in the picture after it, largest first. Its `native_outcome` is `answered` when the screen changed, and `unchanged` when the plan went on without a change. When all steps were sent and some of them have no proof, the code is `UNPROVED` with `reason: "unproved_steps"`, and `inputs` ends with their numbers, such as `unproved 1, 3`. `COMPLETED` means that every step is proved. In both cases look at the new picture and send none of the steps again.

To fill cells in an owned spreadsheet, focus the starting cell and send one `type_visible` in `standpoint_propose` or `standpoint_run`, with tabs between columns and a newline after each row. When the sheet has keyboard focus, the batch sends Tab and Return. A change of focus, window or custody stops the batch with `UNPROVED`. Propose and Wait Verify give the acknowledged row count as a string in `result.chosen`. Run step receipts use `chosen`. After an `UNPROVED` batch with reason `deadline`, take a fresh observation and send the rows after that count. Ask for `successor_include: ["image"]` in Propose or `"return": "compact"` in Run to get the picture. Verify the cell contents in the saved file.

Characters that need spare keys keep their mappings for the life of the private display. On the Lab host, the default Xvfb keymap had 19 spare non-modifier keys [MEASURED]. If there are too few spare keys for the new characters in a table, the batch refuses before sending input with `unicode_keymap_full`. Use `paste` with the table as its `text`. Send a table in actions of up to 1,024 bytes: a longer one is pasted, and a spreadsheet then asks how to split it.

A Browser click with an explicit `state` or `document` proof the receiver cannot supply can stop unsent with `unsupported_expectation`. As the first step, an offered click can fall back to the checks for a click without `expect`. If the result differs from the request or only arrival is known, the Run stops `UNPROVED` and the receipt gives the observed result. Look again before another input. [Delivery clicks](#press-a-button-without-proof)

### Run on a page with frames

A Browser Run follows the main page: its tab, main frame, load and address. Frames inside it may come, load and go while the Run types or waits, and a view stays current through their loads. A new load or address of the main page stops the Run with `rotated_document`.

Targets and matches are those of the main page. A `point` inside a frame, a `hold` whose way leads through one, a target that a frame covers, and text or keys while a frame has the focus stop the Run with `foreign_frame` or `stale_browser_target` and `dispatch_count: 0`. Standpoint looks once more just before each input. A frame that takes the point or the focus after that look can still get the input. Its step is `UNPROVED`, so observe before you repeat it. To press something inside a frame, send a single `click_at` proposal on its pixels.

### Press a button without proof

Use `expect: {"kind": "delivery"}` to send a first click without requiring proof of its effect. The Run can use `wait_until` or continue with only `wait` steps. With `state` or `document`, the Run stops `UNPROVED` if the requested proof route is unavailable and the ordinary click checks cannot establish the requested result.

```json
{"action": {"kind": "click"}, "target": {"kind": "id", "id": "<issued ID>"}, "expect": {"kind": "delivery"},
 "wait_until": {"kind": "appears", "container": {"kind": "id", "id": "<issued ID>"}, "role": "menuitem", "name": "Export"}, "timeout_ms": 10000}
```

The click goes once to any issued control that is not a text field or select, and needs the route's `min_room_ms`. Its step is always `UNPROVED` with `native_outcome: "delivered"`. Without `wait_until`, the Run can continue in the same document if every following step is a `wait`. The click then has `reason: "wait_only"` and stays outside the verified prefix. Otherwise the Run stops at the click. Its reason describes the observed outcome, such as `effect_unproved` when it changed during the click, `browser_click_effect_unobserved`, `browser_dom_changed_before_press`, `rotated_document` or `js_dialog_open`.

With `wait_until`, the Run goes on once `appears`, `text_stable` or a `node` property such as `expanded` is met in the same document. A `node` state that already holds returns `condition_already_met` and sends nothing. The condition proves the page state and may be met by independent page activity. After `wait_unmet`, observe and send the same predicate in a `wait` step. Its baseline is still the one from before the click, and a later click that is refused unsent keeps it. Observe again to use a control that the click added.

### Read the reply

When a Run did not finish, read `inputs` first, at the top of the reply: `arrived 0 type; not sent 1 click`. An `arrived` step reached the application, even with `verified_prefix: 0`, which counts proofs. An `unknown` step may have arrived. Use the returned view or observe before proceeding. Never send either step again. Only a `not sent` step may go into the next Run. Steps are named by number and action, never by their text. `not sent from 7 click` covers step 7 and all after it, and waits and asserts are left out because they send nothing. `next_action` says the same in one sentence. [Reply field](../contracts/standpoint-run-v1.schema.json#/$defs/Inputs)

Read the ordered `result.receipts` and `result.verified_prefix`. An `UNPROVED` effect stops prefix advancement, even when a met condition or a wait-only suffix let the Run go on. `result.stop_index` names the step that stopped. Never send an `UNPROVED` click again without observing its result. With `"detail": "full"`, the native clock is in `result.timing` and the enclosing reply carries MCP timing. [Run proof routes and evidence](../MAP.md#bounded-runs-over-mcp)

After reply loss, `PENDING` or `RUN_REPLY_UNCERTAIN`, keep the owning session and connection open. Send only `schema`, `mode: "rejoin"` and the original `run_id`. Rejoin reads the committed prefix without repeating input. A changed plan under that ID yields `run_body_changed`. A missing or foreign binding yields `unknown_run`. Inspect the application after a stop and keep input fenced while delivery remains uncertain. [Run contract](../contracts/standpoint-run-v1.schema.json)

## Browser and Program sessions

Compact views carry up to 60 targets [TARGET] in priority order. `targets_omitted` counts the retained targets beyond that limit. Request `{"include":["targets"]}` for the whole retained inventory. Native requests and replies allow 256 KiB [TARGET] of header data, giving Browser fields, gestures and select options and Program controls more room. Native inventory limits still apply and report when a view is cut.

Browser target replies include `outside_view` when the snapshot has controls entirely `above` or `below` the page viewport. The counts cover the main document and use viewport bounds. Clipping inside nested scroll areas is outside their scope.

MCP shortens issued target and container IDs, contexts, cursors, and session, observation, frame and Run IDs longer than 20 characters. Use the spelling from the current connection in the corresponding tool argument. Real IDs still work. The bounded table keeps up to 16,384 recently used names, enough for a 100-turn task that reads 60 compact targets per turn. If an alias expires or the connection closes, get a current view or session list. A Run alias ends in `~` so you can still choose any valid real `run_id`. Page text, labels, filenames, hashes and prose advice keep their original spelling. Structured `send_instead` arguments use the same aliases as ordinary calls.

Chrome singleton sockets and relocated private endpoints use the MCP process's `TMPDIR` (`/tmp` when unset or empty). When a trusted `TMPDIR` is too long for Chrome's singleton socket, Chrome uses a private directory under the MCP process's `XDG_RUNTIME_DIR` when set and trusted, or under trusted `/tmp`. The launch receipt records `chrome_tmpdir`, which is removed with the session. Missing or unusable temporary roots return `tmpdir_unusable` with the configured path. The temporary root and its ancestors can be group- or world-writable only if they are root-owned and sticky.

To open a page, call `standpoint_session_open` with `{"launch":{"kind":"browser","url":"https://example.org"}}`. This opens a fresh Chrome profile. The defaults are live execution, no pacing delay and no risk ceiling. Supply `dry_run`, `pace` or `risk_ceiling` to override them. The reply includes a generated `request_id` if you omit yours. Choose an ID before sending when you need to recover a lost reply.

Call `standpoint_capabilities` with `{}` for availability or `{"detail":true}` for the topic list. Ask for one topic with `{"topic":"standpoint.propose"}`.

1. **List.** Call `standpoint_launch_list` with `kind: "browser"` or `kind: "program"` to discover launch candidates. Browser discovery by name can enumerate account-profile metadata. Use an explicit authorized disposable profile root as the browser query when checking profiles, or open a known Chrome executable directly in fresh mode. Continue a cursor with the same query on the same connection. Call `standpoint_session_list` for current sessions and states.
2. **Open.** Call `standpoint_session_open` with `launch`. A Browser or Program opens with a compact first view and action context when the view is ready. The view includes targets, Browser page text and a picture when the targets cannot account for it. Supply `ready_include` to choose sections of the compact view. An empty list requests the compact view with no extra sections. [Launch schema](../contracts/launch-v1.schema.json)

   To open an existing gedit document, give its absolute path as a single argument after `gedit` in `argv`. The basename can include spaces, Unicode and punctuation, as in `Informe final 2026 (año).txt`. The same rule applies to Save As in the session's private `documents` folder. Use a basename of 1 to 255 UTF-8 bytes with no slash, control character, leading dot or hyphen, or whitespace at either end. `type_visible` takes every character, also those without a key. Check the filename field and confirm with `key` and `Return`.
3. **Find an action.** Start from `result.observation` and its reply's top-level `context`. If open returns a `ready_view` notice, call `standpoint_observe` for the first picture. With several sessions, pass the chosen session's `result.context`. Add `"structure"` or `"image"` to `include` when needed. A painted blank page can have an empty target list.
4. **Propose.** Call `standpoint_propose` with the live opaque `context` and the offered `action`. This example types an ASCII marker into the focused editor. For an owned Chrome field click, use `kind: "click"` with the live ID in `target`. Confirm focus and use the field’s current ID as the `target` of `type`. Under `capabilities.visual_input`, a click defaults to the smallest issued box at its point or the window. Supply `region` to narrow the area where you expect change. A hold with a motion and `button: "left"` drags. Use the offered `type_visible` when the focus is only visible in the picture.

   ```json
   {"request_id":"insert-1","context":"<view-context>","action":{"kind":"type","text":"<generated-marker>"}}
   ```

   The `message` of a refused call names the field, what arrived by type and size, what is accepted and the next step, in at most 300 characters. It never repeats submitted text. `data` has the same facts as fields.

   A refused proposal or run can return `send_instead`, the complete next call as `tool` and `arguments`: your corrected call, or an observe when the context is not live. Check that it does what you want and send it unchanged.

   Omit `successor_include` to get the sections of the last look in the same form. When the new view has named elements and covers the controls and places the picture would show, the successor reports `image: {"status": "on_request"}` and keeps its live context. A view that relies on pixels, such as a canvas or a picture-only look, still carries its picture. Include `"image"` in `successor_include` to get a PNG in that reply. A first view counts as a look. Before any look, the successor is the default compact view. Pass `"successor_include": ["targets"]` to lift the compact target cap or `"successor_include": []` to skip the view. The reply then still has the `context` for the next action, unless its look failed. Either one serves that call alone. `successor_include` and `ready_include` take the same words as `include` on observe, except `"output"`. In either list, `"text"` adds [page 1 of the page text](#read-the-text-of-a-page). Native discovery still has its own bounds.

5. **Verify.** Read the proposal reply first. After `SETTLED`, check the effect independently. If the reply is lost, delivery is pending or uncertain, or a short `timeout_ms` ends the wait, call `standpoint_wait_verify` on the same connection. Look up the original proposal without redispatching.

   ```json
   {"original_request_id":"insert-1"}
   ```

   To verify by `proposal_id`, pass the original `observation_id` instead of `original_request_id`. Include the original session binding when selecting among several sessions.

   Reuse a current successor `result.observation` with the top-level `context` of the reply that carries it. Open and proposal replies embed `NestedObservation`. Its raw session binding is in `result.context` on open or `result.next_context` after settlement. The standalone observation schema requires a `context` field in `standpoint_observe`'s `result`. [Observation schema](../contracts/observation-v1.schema.json#/$defs/NestedObservation)

6. **Close.** Call `standpoint_session_close` on the owning connection. Omit the binding for a sole session. To select a session, send its flat fields, nested `context` object, or caller-bound opaque `context` token. Require `result.state: "CLOSED"`. After EOF without `keep`, check process exit and any resident receipt for `status: "closed"` and `owned_objects_absent: true`. Retain custody on `CLEANUP_UNPROVED`. [Custody and evidence](../MAP.md#promises)

`standpoint_session_resume` also accepts an omitted binding for a sole session after viewer return. When a call needs a binding, `NO_LEASE` with `session_binding_required` lists the connection's choices in `result.sessions`, with the last published binding in each available `context`. An explicit typo such as `incarnation_mismatch` carries a corrected binding in `result.next_context`. The top-level observation `context` remains required for compact proposals.

For `HOLD`, follow the stated retry delay and remedy. A session-open `HOLD` with reason `active_session_limit` or `display_range_exhausted` is terminal for that request ID. For an active session limit, close a session and open with a fresh ID. For display exhaustion, check the reservations, X11 sockets and locks described in `error_detail.next_action` before opening with a fresh ID. [MCP transport interruption](#mcp-transport-interruption)

Owned X11 sessions reserve a private display before starting Xvfb. Set `STANDPOINT_DISPLAY_RANGE=FIRST-LAST` to prefer a range. When it is full, Standpoint searches above the range first and then checks eligible lower numbers. A leftover lock or socket without proof of ownership is bypassed.

The picture of a Program is its private screen, cut to the box around the Program's windows: menus, tool tips, dialogs and a second program are in it. Boxes and points use the picture's pixel coordinates. `frame.width` and `frame.height` give its extent. A click at a window gives it the keyboard, and keys then go to it. Mouse and keyboard actions are offered with or without an accessibility tree. A tree only adds named targets. While a click or key is settling, a newly opened window can receive the keyboard if it accepts focus and declares a window of the same session as its parent. You can give an unrelated window the keyboard by clicking it.

During AI control, a modal dialog that opens above its focused parent on a private Program screen gets the keyboard before the next view, including the view returned by a press. The dialog's row in `windows` shows `focused: true`, and the next keys or text go there.

Right before an input, the place under its point must look as in the picture. If it does not within a second, the reply is `REFUSED` with `stale_region`, nothing was sent, and the reply carries the new picture. Aim again from that one. `stale_focus` says the same of a key when another window has taken the keyboard. A place that never holds still, such as a spinner, appears in `limitations` as `moving_place:x,y,w,h`, and the next aim at it goes. A Browser view shows the browser window, and its actions keep their own checks.

A Browser target whose centre is covered carries `covered: true`, and an unsent proposal with reason `covered` identifies the covering element when named and lists any issued controls inside it. Close or use that element first, since another look alone leaves the point covered.

An `UNPROVED` Browser `click_at` or `double_click` can include `error_detail.position_hit` with the role and name of the covering element at the last qualified pre-press hit. Use it with the next observation. The hit describes the point before the gesture and cannot establish where a later press in a double-click landed. A click issued for an unfocused field can still press that same node if it gained focus after the observation.

When `standpoint_observe` with `find` returns no matches for a Browser or Program, use the picture and the reply’s context to act by position. To recover a visual mark crowded out of a compact view, call `standpoint_observe` with the latest verified session binding and `include: ["targets", "labels"]`. If open supplied `ready_include`, including an empty list, `include: ["targets"]` also lifts the compact cap and includes visual marks. Use the recovered mark ID with the fresh reply's top-level `context`. To keep the current frame, page the compact view by passing its `next_cursor` as `cursor` with the session binding. Each page gives the next `targets` and the rows that remain in `targets_omitted`. Use a paged ID with the original observation's top-level `context`. On `STALE_FRAME`, start with a fresh observe.

If the successor is absent, focus or the document changed, or a proposal returns `STALE_FRAME`, `invalid_context` or `mixed_forms`, call `standpoint_observe` with the latest verified session binding. Select the target again and use the fresh view's context in one proposal form. After a historical reply without current context or a `NO_LEASE` refusal, recover authority first. For `HOLD` with reason `session_busy` and next action `retry_original`, wait for `retry_after_ms` and retry the same proposal. On `INPUT_UNCERTAIN`, recover the original delivery before further input, then observe from current authority.

An owned Browser look can return `STALE_FRAME` with a PNG marked `display_only` when the address is unsupported or still changing after a retry. The picture carries no targets or action context. With `unsupported_browser_url`, go back if you have manual control or open the desired `http(s)` page in a new Browser session. With `rotated_document`, wait for the address to settle and observe again, or close the session if it keeps changing. With `drawable_obscured`, call `standpoint_session_close` and open the page in a new session. If a Browser type returns `no_focused_receiver`, pass the field's ID as `target` from the current view. A key uses the focused receiver.

`SETTLED` with `result.effect.kind = screen_answered` means the picture just before pointer motion matched the view you acted on, taken at least one second earlier [TARGET]. A blinking caret is allowed. Standpoint compares the picture after the pointer rests with what followed the input. A new change away from the pressed control or a Program window opening or closing counts. Read `still_ms` and the `changed` boxes in the effect alongside the new view. Check the result you wanted before going on. A slow animation that first moves just after the press can look like an answer. Known repeating areas, hover and a focus ring alone do not count. Standpoint adds no delay to reach the threshold. A Run reports `screen_answered` in the step receipt. There a small solid mark, such as a block caret or a lamp, does not count either.

`UNPROVED` with `delivered` means that the input arrived and its effect was not proved. The top-level `next_action` says so. MCP sets `isError` only for a failed call without a view, because a client can give its model just the text of an error. Read `ok` and `code` for the outcome. The session goes on, whatever the window did. Read the application independently before choosing the next action, and never repeat the input on this reply alone. Follow `result.next_action`: `read_result_observation` names a usable view in the same reply. Observe again for a late effect. With `changed_elsewhere`, `result.changed` names at most three boxes that differ from the picture before the input. `repeats` marks one that also moves by itself. For a Browser button, name its own box as the region. Another text or mark on the button proves the click. Its hover, focus and press colours alone do not. A change beside it can qualify under the still-screen rule above. [Canvas and hover evidence](../MAP.md#promises) · [Issue #56](https://github.com/oguirado/Standpoint/issues/56)

Browser `right_click` settles when a trusted `contextmenu` event produces a stable visible change in the requested region, such as a menu drawn by the page. On X11, the native receipt records `native_context_menu` when it joins a Chrome menu window to that press. A Program `double_click` compares the result with the picture taken after hover and before the first press.

A Browser press by position can also settle when the receiver changes its background during the trusted `mousedown` and that color holds in the stable picture. The pixel comparison uses the sample after hover and before the press. If hover is still changing at the press, the picture alone leaves the action `UNPROVED`. A post-press change at the pointer can be reported as `changed_at_point`.

After `CLEANUP_UNPROVED`, repeat `standpoint_session_close` on the same connection with the same opaque context and a fresh `request_id`. Replaying the original ID retrieves its recorded outcome. When `error_detail.reason` is `program_residual`, `error_detail.next_action` names remaining custody and reports the disposition of the private display. After `CLOSED`, the original ID can still recover a retained reply and cleanup authority is retired.

A proved Program or owned Browser close can report `close_method` as `graceful` or `group_drain`. Each of the optional `close_phases` carries `elapsed_ns` and `outcome`. A Program phase can include `survivors` naming processes that needed KILL. On incomplete EOF cleanup, the journal retains custody. Verify process exit and the on-disk custody receipt. [Close ownership](../MAP.md#promises)

For owned Browser selects, read `targets[].select` from the current observation, focus the target and use an offered `type` or navigation key on that focused control. Use an exact option label or value for `type`. On eligible private Chrome, Standpoint can park the pointer once and recheck the field before typing. Successful recovery can report `effect.pointer_park`. If overlap persists and yields `REFUSED` with `browser_tooltip_overlap` and `not_sent`, observe again after it clears before attempting a fresh proposal. [Browser proof and fixture scope](../MAP.md#promises)

For OCR, request `include: ["ocr"]` on observe. For the ready observation, use `ready_include: ["ocr"]` on open. Set `ocr_languages` on either call when needed. Use returned text and validated line boxes as observation data. On Ubuntu, `ocr_binary_unavailable` points to `tesseract-ocr`. For `ocr_data_unavailable`, install `tesseract-ocr-eng` for English or the package matching the requested language. Check `standpoint doctor` for host dependency hints. [Host prerequisites](AGENT_INSTALL.md#check-the-host-and-clone-the-source) · [Observation evidence](../MAP.md#promises)

An owned Browser opening or look can report `browser_visual_pending` with live CDP targets. Requests for a picture, OCR or labels give the page a short time to paint. When retries end, a requested picture shows the latest frame with a paint warning and the usual positional actions. The native receiver still checks the live region before sending input. If the document has yet to paint on the first opening view, that view omits the picture and positional actions. Pending views omit OCR and labels. Requests without picture, OCR or labels skip the paint retry. A canvas-only tab can report `tabs[].visual_status=visual_unpainted` after the paint watch expires. For a Program raster gesture, use compact observe or include `"image"` or `"targets"` in the explicit view and check its advertised action and current context. `include: ["image"]` alone gives the context and the actions by position without reading targets into the reply. For a Program, without `find` or `marks: true`, it brings no names, marks, popups or field type. Ask for `targets` when you need them. `copy`, `paste` and text with a tab or a newline check the focused field when you send them. A picture with the same bytes as the last one that the session sent comes as `image.status: "same_picture"`, with its digest and without the image block. [Readiness and observation evidence](../MAP.md#promises)

For Program structure, inspect `ax_coverage` when present. Its scope is `window` or `spreadsheet`. A `partial` walk carries reasons and `omitted_subtrees`. MCP reports a cut tree as `ax_tree_cut` in `limitations`. `ax_viewport_unproved` means the walk could not enclose a viewport and its controls may be unread. `ax_click_inventory_changed` reports a separate change to the click inventory. A label-bound click needs complete control readback, and the native receiver rechecks its extents before input. [Observation schema](../contracts/observation-v1.schema.json) · [Program evidence](../MAP.md#promises)

Program observations report focus from the nodes visited by the bounded accessibility walk. A cut walk can leave a focused control undiscovered. Use the picture to locate it.

Compact observations with named CDP or AT-SPI targets return visual mark geometry without labels by default. When retained marks are unlabeled for this reason, the reply includes `visual_marks.labels = "on_request"`. Request `include: ["labels"]` for mark labels or include `"ocr"` in a compact view for labels and a separate full-frame OCR read. Views without semantic targets label their visual marks by default. When no element of a Program or Browser view has a name, `include: ["targets"]` alone brings the visual marks with their labels. For such a Program, a compact MCP view with targets lists at most 40 marks, the clearest text first, and leaves out marks without text. A view that asks for other sections, such as `["structure"]`, lists none. `visual_marks.left_out` counts them. Add `"marks": true` to get them all. Labels that would pass the deadline of that view are left out with `ocr_timeout`. Each compact page batches the crops that need Tesseract, which reads each crop on its own OCR page. Labels describe the current frame. Action verification uses its own effect evidence.

Use the current observation's context with `{"kind":"click","target":"<mark ID>"}` to press a visual mark. For Browser targets named as `draggable`, `dropzone` or `pointer`, use the returned boxes with the visual gesture the view offers. The Browser view can report `opened tab 2: Purchasing desk` when a page opens a tab that comes to the front of the session window. Use the context from that view to act on the tab.

### Look closely at part of a picture

Use `standpoint_observe` with `include: ["image"]` to get the whole picture. To inspect a small mark or distinguish similar controls, call it again with `area: {"x": 40, "y": 30, "w": 80, "h": 60}` in whole-picture pixels. The server enlarges those same pixels by the returned integer `factor`, up to 12, using nearest-neighbour scaling. For multiple open sessions, send the session binding of the picture you want.

Use the close-up reply's `context` with `standpoint_propose`. Measure points, drag endpoints, paths and any explicit `region` from the close-up's top-left pixel. Omitting `region` uses the full crop. The original context still takes whole-picture coordinates. Once input is sent or a fresh picture replaces the old one, start from the whole successor view or observe again.

An input's effect region is clipped to the current picture or close-up. A point outside that picture or a region with no overlap returns `out_of_bounds` and the picture dimensions. A Run also clips the effect region of a `point` step. A short step with both `region` and `expect.box` requires the same box in both fields.

In a proposal or short plan step, `{"kind":"scroll","dy":5}` scrolls from the center of the window or the issued `target`, with any omitted delta defaulting to zero. A Browser wheel reply can include `result.scroll` with the distance moved and the distance remaining in that direction, in CSS pixels, once the same scrollable panes are stable. At the end an unchanged wheel stays `UNPROVED`. A canvas wheel that changes its own drawing can settle through stable visual evidence.

Send `areas` with two rectangles to compare the sample on the left with the candidate on the right. The comparison is read-only. To correct a mark, first give the two centres, then act on the close-up of the mark. Look closely at the result before you call the task done.

### Follow a page into another window

When a page opens a sign-in or chooser on the private display, look for the active row in `tabs`. Its `popup` gives the window's screen position (`x`, `y`) and size (`width`, `height`). Chrome chooses the actual size. The picture, targets and viewer follow the front window. Use the new context for its controls and for actions by position. When offered, `Ctrl+Tab` moves through the listed pages, including the opener, and `Ctrl+W` closes the active one. If the window closes itself, observe again.

A busy page can take time to answer the release of a button or the insertion of text. After `INPUT_UNCERTAIN` with `browser_busy`, observe again. Leave enough `timeout_ms` for the page to finish. A print preview waits for its user to finish or cancel it. Input stays fenced until Chrome answers the outstanding request and Standpoint captures a fresh view under the same control. Never repeat the original input to find out whether it arrived.

### Use a native browser popup

On a private display, `browser_popups` locates native popups in the current picture. Aim `click_at` at a visible choice or use `key_visible` with that view's context. Suggestion lists, native menus and select dropdowns use the same checked input path. Read the successor to verify a changed selection or closed menu. After the final X11 release is acknowledged, the result records `delivered` even if settlement remains `UNPROVED`.

Inspect prompts drawn inside the main browser window in the picture and choose the next action by position. Field-attached password and payment suggestions use the focused field's purpose and return `not_sent` with `browser_password_prompt` or `browser_payment_prompt`. If a separate browser popup blocks a press on a page control, `browser_popup_open` gives this advice. “Use key_visible in the popup box with Return to keep the choice or Escape to cancel it, then observe again.” If typing opened a date or time list, close it, click the first part and use `type` or `type_visible` without spaces (1030AM). Bounded Runs retain their step proof checks.

### Read the text of a page

Observe the page, then send the same tool `include: ["text"]` with the view's session binding and, as `container`, the ID of any target inside the pane. The pane is the one that the [page waits](#run-a-bounded-plan) use, and `sha256` equals the digest of a `text_stable` match on the same text. Omit `container` to read the whole page. A whole-page read of page 1 takes a fresh view when the current one is stale or missing.

You can also ask for `text` next to other sections. The new view then carries page 1 of the whole page as `result.text`. If that text cannot be read at once, or you name a `container`, `result.text` has `status: "unavailable"`, the reason and how to ask for it, and the other sections are served as usual.

```json
{"include": ["text"], "container": "<issued ID>", "page": 2}
```

The reply has the rendered text of one page, its `page` number, the number of `pages`, and the `chars` and `sha256` of the whole text. Joined in order, the pages are that text exactly. Page 1 starts a reading. Later pages can come in any order, so read the last ones for the newest answer in a long chat. Each page is checked against the text that page 1 had. If it changed, `text_changed` ends the reading and you start again at page 1. Reading reuses a current view and keeps its offers. A container ID belongs to its view. After a stale text read, send `include: ["text"]` alone with `page: 1`. Observe for a new target ID if you want to restart a pane reading.

Field values, hidden elements and frames are not in the text. `limitations` names frames and shadow roots that were left out, and transparent text that was not. Masked text, a credential editor or an invisible one with content inside the pane refuses with `sensitive_text`. The text is an observation. It proves no effect of an earlier input.

### Use numbered choices (experimental)

Add `"choices"` to `include`, `ready_include`, or `successor_include`. Each `choices` entry has a number and a kind. Presses show the control's role, name and centre, with `submits: true` for form submitters. `choices_omitted` counts presses beyond the first 24 [TARGET] in the observed tree. The type entry requires a focused text field whose projection identifies it as safe to offer. With the reply's top-level `context`, send `action: {"kind":"choose","n":<number>}` and add `text` for type or `keysym` for key. The receipt gives the resolved kind in `result.chosen` alongside ordinary delivery and verification.

### Download a file

Click the link or button as any other control, by name, by position or in a Run. When the click started a download, the reply is `SETTLED` and `result.effect.download` tells what Chrome reported.

```json
{"name": "invoice.pdf", "state": "finished", "bytes": 48213, "path": "/.../downloads/invoice.pdf"}
```

`state` is `started`, `finished` or `canceled`. The call waits half a second for a small file. A longer one is `started`, and `result.downloads` of the next observation has its final state. That list holds the newest eight files of the session, also those that the page saved by itself. `path` appears with `finished`.

The folder is private to the session, also with a copied or a persistent profile, and never the user's own. Closing the session cancels what still runs and removes the folder with its finished files, so copy what you need first. The files of one session may hold 2 GiB together. Standpoint cancels a file that would exceed that, with `reason: "size_limit"`. It opens and runs nothing.

A page suggests a name and no path. Separators and control characters become `_`, a leading dot is dropped and a name that exists gets a number.

A click is proved by a file only when the page asked for it with that click. `UNPROVED` with a new row in `downloads` means that the connection was not seen, for example when the page first fetched the data. The first file that a page saves by itself within 50 ms of the click cannot be told from one that the click asked for. In a Run, the click stops with reason `download_started` or, with `wait_until`, goes on when its own condition is met. A browser that the user lent keeps its own download settings.

### Insert exact text

Every text goes where the focus is, up to 64 KiB of UTF-8 for each action, in a page and in a program, with a proposal and as a step of a plan. Click the place first and look at it.

| Action | How the text goes in |
|---|---|
| `{"kind":"paste","text":"..."}` | Exactly as it is, through the clipboard of the session. An editor does not indent it or close its brackets. |
| `type_visible` up to 1,024 bytes | As keys. A line break is Return and a tab is Tab, whatever the field, so `390\n` confirms a value and `Ada\tLovelace` fills two fields. |
| `type_visible` over 1,024 bytes | As `paste`. |
| `type_visible` with a letter beyond ASCII | With line breaks or tabs, as keys, where a letter that has no key gets a spare one. Without them, inserted in a Browser, and in a Program as keys, or as `paste` when a letter has no key. |
| `type` into a Browser field | As it is, inserted into that field without any key. A line break sends no message there. A text over 14 KiB is pasted into the field instead. Up to 1,024 bytes with line breaks or tabs go as keys, as above, into a focused field of a single line, which keeps none. This needs neither `replace` nor `region`. |
| `type` into the named editor of a Program | As `type_visible`. |

For a Browser field or rich editor, `type` with `replace: true` selects the entire old value before writing, including when a long text goes in pieces. Standpoint compares the whole result again in the successor view. A field that corrects or clears the text before that read leaves the edit `UNPROVED`. A later change may first appear on the next look.

`result.delivery.text.by` says which way it was: `keys`, `insertion` or `clipboard`. With `keys`, `returns` and `tabs` count the line breaks and tabs that went as Return and Tab. In a proposal `type_visible` normalizes its text to NFC. The other actions and every Run send the text as it is. An explicit `region` that shares no area with the focused Browser field returns `REFUSED` with `focused_field_outside_region` and `dispatch_count=0`.

For a paste, Standpoint puts the text into the clipboard of the private display, presses Ctrl+V, or Shift+Insert in a terminal, and answers every request until the program asks no more. Once the program has taken the text, the clipboard holds again the text that it held before. A text that nobody has taken stays in the clipboard, and nothing waits for it: a program that was busy, or that asks a question first, gets that text and not an older one. It stays until a program takes it, something else is put in or the session ends. A copied picture and the formatting of a copied text are lost. An input that is refused changes neither the clipboard nor the keys of the display. The clipboard of the person is never touched.

In a step with `action` and `target`, a paste is `{"kind":"type","text":"...","paste":true}`, and a repeated key `{"kind":"keys","keysym":"Down","count":5}`.

That a program took the text does not settle the action. `SETTLED` means that the text was read again: in the Browser field, in the named field of the program, or in the picture, where the letters of the text, or the end of a long one, have to stand in what changed. When nobody asks for the text the reply is `UNPROVED` with `clipboard_transfer_unproved`. When a program took it and it cannot be read again, for example because it has no Latin letters or too few, the reply is `UNPROVED` with `text_unproved`. The text may be there, so look before you send it again. LibreOffice Writer leaves out a line break at the very end of a pasted text.

`exact-text-single-line` and `exact-text-multiline` in `capabilities.effects` name a focused field that can be read again. `text_receiver_unproved` in `limitations` says that there is none. Neither decides what you can send.

### Press any key or shortcut

`key`, `key_visible` and the `key` step of a visual run take the same form in every owned Browser and Program session: any of `ctrl+`, `alt+`, `shift+` and `super+`, in any order, then one key. A key is a character of the session's layout (`x`, `ñ`, `/`) or a name (`space`, `Return`, `F10`, `Page_Up`, `KP_Enter`). Any other key of the layout is written as its X keysym, such as `0x1008ff14` for play. Shift and the third level key are added when the layout needs them. All keys are up again after the call. Use `type` for text.

`key` and `key_visible` accept an optional integer `count` from 1 to 100 for arrows, Home, End, Page Up, Page Down, Tab, BackSpace and Delete with optional Ctrl or Shift. In a short Run step, send a repeated Tab as `key_visible`. For example, `{"kind":"key","keysym":"Left","count":26}` sends 26 complete presses as one proposal. Repeated Browser keys use the visual keyboard route and require the Chrome window to hold focus. A counted delivery reports `keys_sent` once the releases are acknowledged. Standpoint checks the effect after the last press. A counted BackSpace or Delete settles when readback confirms the deletion at the issued selection or caret, up to the field boundary.

A short Run can start with an untargeted navigation key or Ctrl chord when no field has focus. A bare letter still requires a focused field. `key` reads the effect back where the control allows it. Every other `key` is proved on the whole frame, so prefer `key_visible` with a region when something else on the screen moves. An unknown name returns `unsupported_chord` with the expected form, and a key that the layout lacks returns `unsupported_key`. Nothing is sent for the chords in this table:

| Reason | Where | Chords |
|---|---|---|
| `closes_browser_window` | Browser | `Alt+F4`, `Ctrl+W`, `Ctrl+F4`, `Ctrl+Shift+W`, `Ctrl+Shift+Q` |
| `opens_developer_tools` | Browser | `F12`, `Ctrl+Shift+C`, `Ctrl+Shift+I`, `Ctrl+Shift+J` |
| `opens_browser_window` | Browser | `Ctrl+N`, `Ctrl+Shift+N` |
| `locks_keyboard` | Everywhere | `Caps_Lock`, `Num_Lock` |

When offered, `Ctrl+Tab` switches to the next listed tab and settles when Chrome confirms it is active. Each tab keeps its index through human control and until it closes. Titles have up to 40 characters. An offered `tab_url` accepts a single line break at the end of the address. With several tabs open, `Ctrl+W` still closes the current tab when `capabilities.tab_shortcuts` offers it. A borrowed window takes only the keys that its grant names, with neither Super nor the clipboard.

### Hold keys or a button while the pointer moves

To open a hover menu or tooltip, propose `{"kind":"hold","x":200,"y":200,"ms":500}`. A zero `by` with no keys, button, path or taps does the same. The reply returns the requested `successor_include` after the dwell. Delivery alone is `UNPROVED`. A changed shape near the pointer must persist to prove an effect, and a colour change alone stays `UNPROVED`.

`hold` keeps up to four keys and one mouse button down for `ms`, at most 2,000, and moves the pointer meanwhile. Use it to walk and turn, to turn a 3D view with the middle button, to paint or to scrub. Everything is up again when the reply comes, also after an error.

```json
{"kind": "hold", "ms": 600, "keys": ["w", "shift"], "by": {"dx": 200, "dy": 0, "ms": 80},
 "taps": [{"button": "left", "at": 100, "ms": 200}], "region": {"x": 0, "y": 0, "w": 800, "h": 600}}
```

| Member | Meaning |
|---|---|
| `keys`, `button` | Held for the whole time. Keys take one name each, like `w`, `space`, `shift` or `f1`. Buttons are `left`, `middle` and `right`. |
| `by` | Moves by an amount, evenly in steps of 8 ms, over its own `ms` or the whole time. |
| `path` | Moves along up to 16 points at an even speed. One point stays there. Send `by` or `path`, not both. |
| `x`, `y` | Where the pointer goes before anything is pressed. Without them a path starts at its first point, and any other hold where the pointer is. |
| `taps` | At most two keys or buttons that go down at `at` and up after their `ms`, 40 by default. |

`result.delivery.sent` says what went out: the keys, the button, `moved`, the taps and the real `ms`. The view comes after the end, as after any action. A hold does not need the region to look as it did in the observation, because the scene can move by itself. A region that keeps moving stays `UNPROVED`.

A game or a fly mode takes the pointer for itself and reads only relative motion. Use `by` there. The reply then has `pointer: "taken_by_program"`, a point has no effect, and a path returns `pointer_grabbed` unsent. A page that locks the pointer first shows a browser bubble, and holds return `unproved_browser_popup` until it is gone. A Browser hold refuses Ctrl or Alt with another key, and F12.

A person who takes control, a cancelled call or a lost window ends the hold at once. `sent.stopped` names the reason, and `sent.rest` is `unknown`. `ms` and `moved` tell how much had gone out. Nothing is sent again. If the resident itself is killed, a separate process lets go of the keys. A hold needs the private display of its session, so a borrowed window takes none.

A plan of holds plays or steers. Each step takes the members above, and without `x` and `y` the pointer stays where it is:

```json
[{"kind": "hold", "keys": ["d"], "ms": 800}, {"kind": "hold", "keys": ["d", "space"], "ms": 600}, {"kind": "hold", "keys": ["d"], "ms": 400}]
```

All keys are up between two steps, while the Run waits for the screen. The holds count in `timeout_ms`. If they do not fit, the Run is refused with `deadline` and `result.minimum_ms` before the first. A hold with `button` that changed nothing ends the plan, as a press does. Any other goes on, as a key does.

### Copy and paste in an owned session

To put a text of your own somewhere, use [`paste` with `text`](#insert-exact-text). Without `text`, `paste` inserts what the clipboard of the session holds. Where a text cannot go in, `paste` with `text` is refused and nothing else is pasted.

On Profile D, use a compact observation or request `"targets"` and check `capabilities.effects` for `private-clipboard-copy` and `private-clipboard-paste`. Submit `{"kind":"copy"}` with the source observation context. Copy requires a nonempty selection in an eligible text control and replaces what a program of the session last put in the clipboard. The limit is 64 KiB of UTF-8 in a Program and 65,536 UTF-16 units in a Chrome field.

`{"kind":"copy","text":true}` gives the copied text back in `result.text`. In a Program it also works where no field has a name: the program copies its selection by its own key, Ctrl+C or Ctrl+Shift+C in a terminal, and Standpoint reads its clipboard. If nothing was selected, or the text is too long or has control characters other than tabs and line breaks, the reason is `clipboard_source_unproved`, `clipboard_selection_missing` or `invalid_clipboard_text`, and there is no `result.text`. After a copy by key the reply is `UNPROVED`. From a named field it is `REFUSED`. The session goes on.

Focus and observe the destination in the same Chrome document or on the screen of the Program. Submit `{"kind":"paste"}` with the new context. The receiver must still match at dispatch. When a program of the session has cut or copied text since, by a key or a menu, paste takes that text. Paste verifies the complete replacement value and caret, and returns its SHA-256 digest. A proved copy remains available if an acknowledged paste lacks readback. Password and other sensitive fields are excluded from the available receivers.

Chrome receives native shortcuts for `copy`, `paste`, and the clipboard keys sent as `key`, `key_visible`, or a visual Run step. The page sees Chrome's trusted `copy`, `cut`, and `paste` events. A semantic paste still requires the expected value and caret. If a page cancels the paste or handles it by distributing the text to other fields, the shortcut can be delivered with an `UNPROVED` effect. The `type` action continues to insert text directly.

In Programs, `key` actions `Ctrl+C` and `Ctrl+V` use the same operations as `copy` and `paste`. As `key_visible`, and `Ctrl+X` in both forms, the keys go to the application and the region supplies the proof. In a text field with focus, or where no accessibility tree can tell what has it, `Ctrl+V` also takes the text that `copy` holds.

The `paste` action and `key` `Ctrl+V` return `clipboard_source_unproved` with `dispatch_count=0` when they cannot read clipboard text. A foreign X11 clipboard owner is refused with `foreign_clipboard_owner` and `dispatch_count=0`. Replies carry a digest, and the content only for a `copy` that asks for its `text`. Rejoin an interrupted proposal with `standpoint_wait_verify` to recover its receipt and dispatch count.

### Keep sign-ins in a persistent profile

`fresh` profiles and `private_clone` copies are deleted on close, so a token that a site renews during the session is lost with them. To keep it, open the Browser with a named profile:

```json
{"kind":"browser","executable":"google-chrome","url":"https://example.org/","profile":{"mode":"persistent","name":"chat-work"}}
```

The first open creates `$XDG_CONFIG_HOME/standpoint/browser-profiles/<name>` with mode 0700, using the MCP process's variable or `~/.config` when it is unset. Later opens reuse it and return the same `profile_id`. A name has 1 to 64 ASCII letters, digits, dots, underscores or hyphens and starts with a letter or digit. The mode takes no path, so another user data directory, such as the account's own Chrome profile, cannot be selected. [Launch schema](../contracts/launch-v1.schema.json) · [Ownership](../MAP.md#promises)

A person signs in with their own hands. Standpoint has no sign-in step. It reads Chrome's `Preferences` to clear [saved zoom](#work-on-a-page-with-browser-zoom) and leaves sign-in data in the profile. Once the first session has created and closed the profile, the person can open it on their own desktop, sign in and close every window:

```bash
google-chrome --password-store=basic \
  --user-data-dir="${XDG_CONFIG_HOME:-$HOME/.config}/standpoint/browser-profiles/chat-work"
```

Keep `--password-store=basic`. Sessions use that store, and cookies saved under the desktop keyring would be unreadable to them. It encrypts with a fixed key, so the directory's mode is what protects the profile. Exclude it from shared backups.

Close with `standpoint_session_close`. Chrome gets five seconds to write its cookies and storage, and `close_phases.profile_cleanup` reports `kept`. If the MCP client is killed, its resident closes the browser the same way. If the resident is killed too, the next open waits for the orphaned browser, or ends it, before it starts. Chrome writes cookies in batches of up to 30 seconds, so a killed browser can lose the last ones.

| `error_detail.reason` | Meaning |
|---|---|
| `persistent_profile_in_use` | Another session holds the profile. One session can use it at a time. |
| `persistent_profile_locked` | Chrome's `SingletonLock` names a live Chrome that Standpoint did not start, another host or another PID namespace. The lock stays in place. |
| `persistent_profile_unsafe` | The directory is a link, belongs to another account, is not mode 0700, or holds content without Standpoint's record. |

`standpoint profile-list` names the kept profiles and reports each one as `available`, `in_use` or `unsafe`. Over MCP, `standpoint_launch_list` with `kind: "browser"` and `include_profiles: true` returns the same rows in `result.persistent.profiles`. `standpoint profile-delete <name>` deletes one profile and its sign-ins for good. It refuses a profile that is in use. There is no MCP tool for deletion.

### Choose the environment of a program

A Program opens in an empty home that goes with its session. Say in `launch` what it needs besides:

```json
{"kind":"program","argv":["code","."],"cwd":"/home/me/game","home":"game","env":{"GODOT":"/opt/godot","NO_COLOR":null}}
```

| Field | What it gives |
|---|---|
| `cwd` | The working folder, as an absolute path that exists. Without it a folder of the session. Here and at the beginning of an item of `argv`, `~/` is the home of the account that runs the server, also when `home` gives the program another one. |
| `env` | Variables to add. `null` takes one away. Up to 128 names and 64 KiB in all. A `PATH` given here also decides where the name in `argv` is looked up first. `DISPLAY`, `XAUTHORITY` and `AT_SPI_BUS_ADDRESS` are the session's and are refused. |
| `home` | `new` is the empty home (default). A name is a home of its own that stays for later sessions. `mine` is the home, the `PATH` and the variables of the person. |
| `privileges` | `true` lets `sudo` and other set-user-ID files work inside. |

By itself, a program gets the language, the time zone and the proxy of the person, as the MCP process has them. A language that the system lacks is left out. `TMPDIR` is a short private folder, so that a program such as Google Chrome can make its sockets there. The system bus is the real one. The keyring and the portals of the desktop stay away. SDL and OpenAL programs find a silent output (`SDL_AUDIODRIVER=dummy`, `ALSOFT_DRIVERS=null`), and other programs find no sound device. The first window can take up to 109.75 seconds, all of the 115 of an opening but the reserve to undo it.

`home: "mine"` and `privileges: true` work once the person allows them on this server. Otherwise the opening is `REFUSED` with `home_not_allowed` or `sudo_not_allowed`, and so is the resume of a [kept session](#keep-a-session-across-connections) that has them. Every server can close it. The person adds the switch to `args` in the client entry and starts the server again:

```json
"args": ["mcp", "--runs", "<absolute-path-to-private-runs>", "--allow", "home,sudo"]
```

- `--allow` decides which home a program *uses*. It is no fence: every program runs as this account and can reach each file of it.
- With `mine`, the display, its X authority and the bus with the accessibility tree are the session's. Variables that lead to another display, such as `WAYLAND_DISPLAY`, `GDK_BACKEND` and `QT_QPA_PLATFORM`, and those of Standpoint do not pass on. If the client entry gives the server a `HOME` of its own, its `XDG_*` folders stay behind too. That private bus is also the session bus of the program, so the keyring is not on it. To use the person's bus, name it in `env` as `DBUS_SESSION_BUS_ADDRESS`. The program works with the person's settings, sign-ins and speakers. When it is already open on the desktop, as Visual Studio Code or LibreOffice can be, it can hand the new window over to that copy. The opening then ends with `launcher_exited`. Close the copy first, or use a named home.
- With `privileges`, `no_new_privs` in `limitations` says that the server itself runs without the right to pass rights on, as in some sandboxes, so `sudo` cannot work. Otherwise a password question of `sudo` is for the person, who [takes control](#watch-a-session-and-take-control) and answers it. Standpoint cannot end a process of another account. End what `sudo` started before you close, or the close stays `CLEANUP_UNPROVED` until it has ended.
- A window of another account stays in the picture and takes clicks and keys by position. It is not listed among the windows of the program.

A named home is `$XDG_CONFIG_HOME/standpoint/homes/<name>`, beside the browser profiles. Several sessions can use one at once. `standpoint profile-list` names them under `homes` once there is one, and `standpoint profile-delete --home <name>` deletes one that no session uses.

A Browser takes `env` as well. Fresh profiles and clones get the language, the time zone and the proxy of the person. A `persistent` profile keeps what its sign-ins know, unless `env` says otherwise.

The launch receipt has the folder, the kind of home and the names in `env`. No receipt and no log has a value of `env`. [Launch schema](../contracts/launch-v1.schema.json)

### Work on a page with browser zoom

Before Chrome starts, Standpoint clears the default and per-site zoom in the closed `private_clone` copy or its own `persistent` profile so pages open at 100%. It preserves the other bytes in Chrome's `Preferences`. The source of a clone stays untouched.

If Standpoint cannot safely replace `Preferences`, it leaves the file as it found it. A regular file with a second name or malformed JSON can still open at its saved zoom. A person or a keyboard shortcut can also change the zoom during a session. While a page is zoomed away from 100%:

- Observations omit CDP targets and report `page_zoom:press_ctrl+0_and_observe_again`.
- An action on a target from an earlier observation can return `STALE_FRAME` with reason `page_zoom`, `dispatch_count=0` and remedy `press_ctrl+0_and_observe_again`.
- `key_visible`, ASCII `type_visible`, `click_at`, `double_click`, `right_click`, `drag` and `scroll` can still send input by pixel or focus. Their effect can end `UNPROVED`. Reset the zoom before clicking a download link.
- A Run step targeting a listed element stops with `page_zoom` and `dispatch_count=0`. A `wait` for a new control can still match with `box: null`.

Send `key_visible` with `ctrl+0` and observe again. Choose a region inside the page to avoid Chrome's zoom bubble under the toolbar. If Chrome has a saved default zoom, `ctrl+0` returns to that default. Use `ctrl+minus` or `ctrl+plus` to reach 100%.

### Watch a session and take control

After a [quick install](AGENT_INSTALL.md#quick-start), use `~/.local/bin/standpoint` in these commands if `~/.local/bin` is outside your `PATH`.

`standpoint view` lists your live Browser and Program sessions with their window or page title and who controls each one: `AI`, `human`, or `none` when a session takes no input. With an ID, or when there is only one session, it opens that session in a window of the current desktop:

```bash
standpoint view 5d6dc6
```

`standpoint mcp` opens a desktop window for each new Browser or Program. Give the server the desktop's `DISPLAY` and `XAUTHORITY`. The windows leave keyboard focus where it is and close with their session. If the desktop is unavailable, Open puts a one-line explanation in `result.viewer` and the session stays usable. `viewer.json` records the reason. Use `standpoint mcp --viewer none` for headless operation.

Each viewer takes the lowest free number on its X server, keeps it for its lifetime, and starts its title with it, for example `2 · AI has control · …`. Viewers forwarded to the same desktop over `ssh -Y` share its numbers. Open returns the server-managed viewer's number in `result.window`, and the session list returns `window` on the corresponding live row. Continue using the session ID or context in calls.

After the number, the title gives the control state, the file or page name and the short session ID. A Browser window uses the page title from the last observation. While the title says **AI has control** and the bar **Watching**, click **Take control**, or press Tab and then Enter or Space while the window has focus. The button stays while the AI works through a plan, and one click ends the plan before its next input. While the bar says **Taking control…**, the request stays pending. Click the button again, press Escape or close the window to withdraw it. An input already on its way keeps its time for acknowledgement. Once the input of a Run step is acknowledged, the request ends what the step still reads, whatever the action was: its proof and its own `wait_until`. The Run reports that input once as `UNPROVED`, `delivered`, `interrupted` and sends no other. When the bar says **You have control**, the session receives your mouse and keyboard. Click **Return to AI** or press Ctrl+Shift+Pause to give control back. The shortcut moves to its own line when it needs room. The bar says **Returning to AI…** until the native answer. Standpoint releases held inputs and restores the session's keyboard layout before handing back control. The bar and button follow changes to the desktop's Xft text scale and honor `GDK_SCALE` when the viewer inherits it. The picture keeps its proportions at any size.

While you have control, the AI can still use `standpoint_observe`. Those views carry `holder: "human"` and give no action context. A proposal or new Run gives `human_return_pending` and sends no input. To wait for the return, use `standpoint_observe` with `timeout_ms` and the view sections you want.

Closing or losing the window releases its held input and returns control once the resident verifies the receiver. The next observe verifies the handoff and renews the lease automatically. Request the image or targets for a fresh action context. The `human_return` notice gives the duration and says if the window closed. The first Browser view with tabs also reports a change in the active tab number. Any context from before the take has expired for input. `standpoint_session_resume` can still renew the lease explicitly. If a previous input has unknown delivery, verify that receipt before continuing.

A lost receiver leaves **Session ended · last picture** in the bar. A lost display leaves **Display lost · last picture**. The picture keeps updating during Browser page waits, stationary Browser holds, Browser input and navigation polls, and Program Runs waiting for accessibility events. When the resident reports a busy session, the last frame stays bright and the bar keeps its control state. An input or capture waiting on a single slow reply can hold the last picture until that reply arrives. After two seconds without a readable frame or a busy reply, the bar says **No live picture** until a fresh frame arrives. **Session ended · last picture**, **Display lost · last picture** and **No live picture** all dim the last frame and disable the button.

- One window at a time has control. Others can watch.
- Over `ssh -Y`, keep the SSH session's `DISPLAY` (for example `localhost:10.0`) and private X authority file. The viewer connects only to loopback with the cookie for that display. It scales the picture to the window and sends changed tiles at up to ten pictures per second. The controlled session keeps its private local display.
- For a local desktop, the window uses X11 or Xwayland. It tries the display's filesystem socket first and uses the matching abstract socket when the file is missing or no one listens on it. The file that `XAUTHORITY` names must be yours and private to you, and the process at the display's socket must run as you. GNOME gives that file a new name at each sign-in, so take both variables from the current desktop. It never opens on a display that Standpoint made for a session, where the AI's input could reach the button.
- Custody ends when a menu, popup or dialog covers the session's window during your turn. The session then accepts no more input. Close it and open another.
- The list shows a page title as the AI last observed it, and the program's name before that.
- The keys you press are not written to a receipt or a log. Text that you leave in a Browser field is part of the page. The AI can see it, and [a later receipt can hold it](#what-a-receipt-can-hold).

### What a receipt can hold

When the AI types into a Browser field that already held text, the receipt has up to 80 characters of the new value, so also of the old text, and the session's own files keep it. A field is not offered at all when its type is `password`, when its `autocomplete` names a password, a one-time code or a card, or when its name, ID or `aria-label` says so in English (`password`, `credit card`, `card number`, `OTP`, `CVV` and the like). Standpoint does not recognize a secret under any other label. A `copy` with `"text": true` returns whatever is selected. The private journal of an open session keeps it with the texts that were sent, and goes when the session closes or its processes end. The receipts of a connection, with those values, go when its server ends. What a killed server leaves counts as closed for the next one.

## Drive it from a script

`standpoint script FILE` runs ordinary Python that opens pages and programs, presses, types, waits, reads and saves pictures. With `-` it takes the script from the standard input, here or through `ssh MACHINE standpoint script - < file.py`. Use it when one script saves many calls: the same page in two sizes and two languages, a form to fill many times, a look after each change of your code. `standpoint script --help` lists every call, such as `s.hold`, `s.run`, `s.text`, `sessions` and `join`. `open_page` and `open_program` take no `cwd`, `env`, `home`, `privileges` or `keep`.

```python
for size in ("1440x900", "390x844"):
    s = open_page("http://127.0.0.1:8000/", screen=size)
    s.type("Boat", "Ondina"); s.choose("Status", "Ready"); s.click("Save")
    s.wait("Saved")
    s.picture(f"saved-{size}.png")
```

Each session has a server of its own, with the same receipts, window and **Take control** as over MCP, so sessions in threads do not wait for each other. All close when the script ends. `s.window` is the number of the window. While a person has the control, the script waits, and it closes the session only after they give it back.

- **Names.** The exact name comes first, then the only one that contains it. For a name that is not in view, a page that has a word of it in its text is scrolled to its end and back. `s.names()` gives the names in view, each with its `role` and `box`.
- **Answers.** Every act returns the receipt of the server. A look that got old is taken again, and an input goes out again only if the server proved that it was not sent. For an answer that takes long the script asks again and sends nothing. An error leaves the last picture, and the command ends with status 1.
- **Text.** `s.type(text)` sends the text whole, up to 64 KiB, to the field that has the keyboard. `s.type(place, text)`, and with a name in a program, sends the press and the text as one plan. If the press changes nothing, the text stays out and the script gets `Refused`. When the server cannot tell that the field had the keyboard already, `s.type(text)` is the way.
- **Size.** `screen` is the whole private screen, bars of Chrome included. `standpoint mcp --screen WxH` sets it for a server. Chrome opens no window narrower than 500 pixels, so Standpoint makes it narrower with `xdotool` once it is open. The page then has 390 pixels, while its `screen.width` says 500.
- **Files.** A program starts in a folder of its own. An argument that names a file or folder from where the script runs goes with its full path.
- **Log.** Each line of `STANDPOINT_SCRIPT_LOG`, or of `log=`, has `n`, `act`, `name` or `place`, `code`, `reason`, `ms`, and `changed`, which tells if the picture is another one. It has no typed text and no address after its `?` or `#`, but it has the words of `s.wait` and each key of `s.key`. The log and the numbered pictures are readable for this account alone. Without `STANDPOINT_PICTURES` those pictures are in a folder in `/tmp`, which goes when the script ends well.

A program that already has an MCP connection can hand it to a script. `call(tool, arguments)` sends one tool call and returns its JSON reply and a list with the PNG files in it. The script finds the session as `s`, and that session stays open. What the script opened itself closes at its end, and the sessions of other scripts on the same connection stay.

```python
from standpoint import script
script.play('s.type("Boat", "Ondina")', call=call, session=session_id)
```

## Move several screens in one call

`standpoint mcp --batch` adds the tool `standpoint_batch` to the ordinary ones. A call has one row for each screen, the rows run side by side, and each has its own answer. A row that is old, double or wrong refuses the whole call before anything is sent. [The page for the AI](BOARD_AGENT.md) has the form of a call and what was measured. Without the switch the list of tools stays as it is.

## Hand over an existing selection

Use this route only with a cooperating application on a private X11 display. The owner chooses a visible, focused window or a linked tab and stops other input until detach. Ordinary `host attach` stays read-only. The grant permits only `Up` and `Down` on a selection. The observation exposes its index, with no pixels, labels, text entry, clipboard, Run or tab switching.

1. Choose a fresh public `id` of 32 lowercase hexadecimal characters. For a Program, the focused top-level window must accept directed X11 arrow events and publish the STRING property `_STANDPOINT_SELECTION` as `id:index` after each change. Withdraw it on any sign-in, challenge or loss of readiness. For a Browser, use an already linked local Chrome instance and a single visible native `select` with `data-standpoint` equal to the id. The page must be free of forms, text fields, child frames and dialogs. The adapter holds that node in its original document and changes its selection with input and change events. Browser authentication stays in the renderer.
2. The operator supplies a private regular JSON file, mode `0600`, containing `id`, `display`, absolute `xauthority` path, numeric `xid`, `pid`, `start_time` (process birth in Linux clock ticks), `executable` (the resolved process executable path), and `expires_ns` (absolute CLOCK_MONOTONIC nanoseconds, at most 300 seconds ahead). For a linked tab include `tab` with the loopback CDP `port`, `browser_id`, page `target` and main frame `loader` ID. Never put passwords, cookies or profile data in this file. Keep the file and endpoint details outside client requests.
3. Start `standpoint mcp --receiver-grant FILE`. Pass only `{"kind":"receiver","id":"…"}` as the launch object of `standpoint_session_open`, with the usual pace and risk ceiling. The matching open consumes the grant on this transport, including on refusal. Only one linked receiver can hold a display. Inspect `result.receiver` and the session control epoch, then call `standpoint_observe`. The selection view uses `standpoint.receiver.observation/v1`. Send its opaque context and `{"kind":"key","keysym":"Down"}` to `standpoint_propose`. Require `SETTLED` and verify the new index before using the successor context. `Up` moves back.
4. Stop on any challenge, sign-in or uncertainty. Unlink the grant to revoke further input. Close with the latest session context using `standpoint_session_close` and require `CLOSED` before resuming manual input. Closing or EOF drops the private resident and its link. The application, renderer, other tabs and display remain with the owner. Never retry a possibly delivered key.

## MCP reply timing

The optional `timing` object in the first text item of a `tools/call` reply follows `standpoint.timing/v1`. `total_ms` is elapsed monotonic time from request decoding through encoding the reply content. Stages are exclusive, non-overlapping slices in order of first occurrence. Each entry combines the repeated slices for its name, including polling. The stage times sum to at most `total_ms`. Any difference is unattributed time. Consumers check that sum separately from JSON Schema validation. The timing member, final envelope assembly, and stdio write and flush follow this interval. [Timing contract](../contracts/timing-v1.schema.json)

`admit` covers request decoding and transport validation. `dispatch` covers registry and coordinator activity outside the joined native spans. When the current response joins to native records, stages can identify `launch`, `observe_capture`, `atspi`, `cdp`, `dispatch_input` and `settle_probe`. The stage name fixes its kind. Only `queue_wait`, `poll_wait` and `settle_wait` have kind `wait`. Other blocking activity falls within its enclosing work stage. `project` covers reply projection and `serialize` covers text and any image content. The public v1 stage inventory is fixed. Native proposal `pointer_park` is internal. Run parking stays within `cdp` in the native run timing record.

For `ACCEPTED`, `HOLD` and replayed replies, `total_ms` measures that individual call. Client-side polling and elapsed time from a prior call are outside its interval. Sort stages whose `kind` is `wait` by `ms` to compare observed waits across calls. Preserve the operation, terminal status and requested observation features with each sample. Browser proposals can report exclusive `dispatch_breakdown.hover` and `successor_projection`. Eligible Program replies account for requested full-frame OCR in `ocr`, with mark scanning and crop labeling in `marks`. Lab TIM2/TIM3 measurements join the install receipt, release build identity and MCP build revision before comparing samples. [Reply schema](../contracts/control-v2.schema.json) · [Timing ownership](../MAP.md#promises)

## MCP transport interruption

The JSON-RPC `id` is an integer or string. It identifies the call on this stream, while Standpoint's `request_id` identifies the logical operation. Match the value and type in `notifications/cancelled` at `params.requestId`. Reuse an `id` after both its reply flushes and its owner finishes. While the first `7` is live, Standpoint discards the second line without a reply and accepts `"7"` independently. [Ingress](../standpoint/mcp.py)

```jsonl
{"jsonrpc":"2.0","id":7,"method":"ping"}
{"jsonrpc":"2.0","id":7,"method":"ping"}
{"jsonrpc":"2.0","id":"7","method":"ping"}
```

Before admission, `-32000` reports `error.data.reason`, such as `cancelled` or `deadline`. A full queue returns `queue_overflow` for excess calls and applies backpressure to sustained bursts. Drain replies before resubmitting overflowed work. These refusals and raw framing or validation errors spend no context and dispatch no input. For `standpoint_launch_list` with `kind: "program"` and `limit: 0`, `-32602` identifies `/limit` in MCP and `/args/limit` in raw control. [Ingress](../standpoint/mcp.py) · [Validation](../standpoint/protocol.py)

After admission, read the tool reply's delivery evidence. `CANCELLED_BEFORE_INPUT` or `not_sent` records zero dispatches. A delivered `SETTLED` or `UNPROVED` retains its receipt, and `ACCEPTED` keeps the claim pollable. The active proposal wait is capped at the earlier of the request deadline and receipt of cancellation plus 100 ms [CITED]. [Proposal wait](../standpoint/mcp.py)

Live EOF lets queued discovery and status calls drain and signals disconnect to other tool calls. Broken stdout also signals disconnect. An admitted write can already have landed. After EOF, verify exit and cleanup before releasing custody. [Shutdown ownership](../MAP.md#promises)

On the owning connection, recover a pending `request_id` with `standpoint_wait_verify`. Pass that ID as `original_request_id`. Read `result.next_action` and any `result.retry_after_ms` or `error_detail.retry_after_ms`. Exact replay uses the original `request_id`, opaque token, field spellings and arguments. A changed body can yield `REQUEST_ID_CONFLICT`. An in-flight duplicate requesting a ready or successor view can wait through the original deadline. A completed replay can return the retained view while its frame, holder, epoch and unspent grant remain current. When the reply reports `next_action=observe`, take a fresh observation. Keep input fenced while delivery is unknown. [Recovery evidence](../MAP.md#promises)

A session has no fixed number of proposals or Runs. The oldest finished ones give up their records. A used ID is never accepted again: a retired one returns `proposal_retired` or `run_retired`. `REFUSED` with `proposal_limit` and `dispatch_count: 0` means that the full segment could not be closed. Nothing was sent, and the session stays usable. [Journal](../src/action.rs)

## Keep a session across connections

Pass `{"keep":"notes","launch":{"kind":"program","argv":["gedit","--standalone"]}}` to `standpoint_session_open`. The same `keep` field works with a Browser. Use a unique name for this user, which every account of the machine can read while the session lives, up to 64 ASCII letters, digits, dots, underscores or hyphens, beginning with a letter or digit. The resident keeps the application, private display and any viewer alive after a disconnect. A person can still take and return control. The host must stay running: when it ends in any way, its program and display end within five seconds. The Browser profile name is independent and its lock stays held.

On the next connection, call `standpoint_session_list` or run `standpoint sessions`. The command prints one JSON object in a line for each kept session. Both give the name, kind, title, UTC start time (`since`), `holder_pid`, `state` and `memory_bytes`, the summed resident memory of the host and its children, counting shared pages in each process. In the command, `state` is `AVAILABLE`, `BUSY` or `HUMAN`. The Browser title comes from the last observed active tab. A second controller gets `NO_LEASE` with the holding process ID. Wait for the first connection to end or for the person to return control. Opening another session under a live name returns `REFUSED` with `session_name_taken`.

Call `standpoint_session_resume` with `{"name":"notes"}`. The session keeps its desktop window. If the person closed it, a server that opens windows opens a new one, and `result.window` has its number. Use the new view and action context. Check the current application state before repeating an interrupted action, since it may already have arrived. Old contexts expire with the connection. For a kept Program, `standpoint_observe` with `{"include":["output"]}` reads up to 64 KiB of recent redacted stdout and stderr together from memory. It omits incomplete lines. A failed launch can include the first diagnostics in `error_detail.child_output` alongside `child_stderr_tail`, up to 4 KiB total. Only that tail, up to 512 bytes, is also in the private receipt of the failed run.

Close the last application window, send `{"name":"notes"}` to `standpoint_session_close`, or run `standpoint sessions close notes` when no other connection holds it. Closing discards unsaved work. A kept session ends when its program ends, and not while a program that closed one window opens the next. A look afterwards returns `NO_LEASE` with `program_exited` or `browser_exited`. An uninstall that finds a kept session still running from it removes nothing: `kept_session_running` names the session and the command that closes it. Omit `keep` for sessions that end with the connection.

## Refusals and stalled calls

Read `error_detail.stage` and `error_detail.reason` for launch and action failures. Fix invalid queries or cursors on the owning connection. For executable or window identity failures, refresh discovery and select an eligible owned process. Profile refusals require an authorized source root and separate runtime storage. A failed initialization calls for the installed identity and doctor checks. [Install checks](AGENT_INSTALL.md#check-the-wheel-installation-identity)

A private display probe that cannot establish availability returns `LAUNCH_FAILED` with `display_reservation_unavailable`. Use the launch remedy and sanitized `open_attempt`. If cleanup is unproved, preserve custody and follow the cleanup remedy. On an owned Browser, attachment loss, `stale_target` or `retired_session` can return `REFUSED` with `inspect_session`. Inspect the reported `browser_observe` or `browser_input` stage and read the delivery status before choosing another action. [Launch and Browser evidence](../MAP.md#promises)

A terminal refusal can still report delivery. Check the effect and application readback before retrying. Preserve request and proposal IDs, terminal status and redacted evidence in an issue report. [Report a problem](../README.md#report-a-problem)

The transport projects the top-level `next_action` and `retryable` pair for mapped reply codes. Read any operation-specific hints in `result` and `error_detail` as well. Verify the projection and inventory with `python3 -IB tools/tool_map.py --check`. The installed smoke checks transport profiles, native gesture disposition, clone removal and redacted artifact scans. [Tool map](../contracts/tool-map.v1.json) · [Reply projection](../standpoint/control.py)

<!-- BEGIN TOOL MAP REFUSALS -->
`tools/list` supplies self-contained input schemas. Resolve `$ref` within each tool's schema. For `-32602`, use the reply's field path and `next_action`.

**`standpoint_run`** A fresh released Browser or Program Run that sends input returns a picture, targets and successor.context when return is omitted. Request return compact explicitly for the same view, or return token for the terminal reply. When successor is present, the outer context is the session lease. Rejoin returns the journaled result. A final Browser page wait can use up to 50000 ms in a Run of up to 55000 ms. A fresh wait_unmet reply can include result.observation and a context for the same predicate in a new run_id. Receipts report quiet_ms and include page_busy only when loading is confirmed. For a chat answer, wait with appears for a control shown only when generation finishes, since text_stable can match a pause. CDP document proof requires an issued link or submit click (link_or_form) or Enter in a focused form field (form_enter), with a verified document transition. CDP activation state proof (handled_form_submit) requires a submit click on a form with an enabled single-select control, a trusted, default-prevented submit, a same-target focused postcondition and stable local feedback. A first Browser click on an issued control whose state or document proof is unavailable uses the same checks as a click without expect. It settles only if those checks prove the requested result. Otherwise it stops UNPROVED after delivery and says what was seen in the receipt reason. For a short Browser step with no explicit expectation, Standpoint can verify rich-editor focus, exact edits or selection changes through native readback. A trusted click can settle when it opens a JavaScript dialog or produces a witnessed DOM change, such as selecting a page tab. A click on a native single-select can prove focus and report inferred_focus. When no proof is available after delivery, the receipt reports UNPROVED with reason inferred_delivery and native_outcome delivered. The Run stops before any following step. Network requests alone supply no proof. A CDP click with expect delivery is sent without proof, on any control that takes a click and is not a text field. Its step is always UNPROVED, with native_outcome delivered, and never counts in verified_prefix. A bare delivery click can continue in the same document when every following step is a wait. An attached wait_until still allows continuation once its condition is met. A condition already met before the click can refuse it before input. A Run can press a control at any step. It rechecks each target before input and stops on a lost binding, an unexpected dialog or an unproved effect. Inspect the receipt before continuing. In a Browser a Run acts in the main page. Its inner frames may come, load and go meanwhile. A point inside a frame, a target under one, and text or keys while the focus is in one are not sent: foreign_frame or stale_browser_target, with dispatch_count 0. Another load or address of the main page stops the Run with rotated_document. The page waits appears and text_stable need a Browser and a wait step or a click that expects delivery. Omit container to watch the main page. A wait step sends no input and proves only its predicate. result.receipts[].matched returns what they matched. A match present when the wait began, or outside the container, never counts. They stop with wait_unmet, ambiguous_target, container_lost or rotated_document. A started Run that did not finish says in inputs, above the receipts, which steps arrived, which one is unknown and which were not sent. verified_prefix counts proofs, not arrivals. Use the returned view or observe before proceeding. Never send an arrived or unknown step again. The fields chain, skill, settlement and max_in_flight are reserved. Omit them from requests.

| Reply or symptom | Retryable | Next action |
|---|---|---|
| `-32602` | yes | Use the error path and expected input to repair the request. Refresh tools/list for the accepted forms. |
| `REQUEST_ID_CONFLICT` | yes | Look up the original with its exact arguments. Use a fresh ID only for new work. |
| `HOLD` | yes | Poll the original request within a deadline and inspect the owned session state. |
| `active_session_limit` | no | close_session_and_submit_new_request |
| `display_range_exhausted` | no | close_session_and_submit_new_request |
| `NO_LEASE` | no | Reestablish session authority on the owning connection. After a human return, resume with known delivery. |
| `STALE_FRAME` | yes | Observe again and select a current target, visual mark or point inside the frame. |
| `STALE_WINDOW` | yes | Observe again and select an index from the current Program windows. |
| `UNSUPPORTED_CAPABILITY` | no | Inspect current offers and choose a supported action and lane. |
| `INVALID_BROWSER_QUERY` | yes | Repair the browser query using the live schema. |
| `INVALID_CURSOR` | yes | Restart enumeration on the original connection with the requested scope. |
| `profile_account_unavailable` | no | Check the authorized profile root or open a fresh disposable profile. |
| `profile_busy` | yes | Check the authorized profile state and repeat discovery before cloning. |
| `profile_unavailable` | no | Verify that the authorized source profile still exists. |
| `profile_path_unproved` | no | Select an authorized root with a verifiable path. |
| `profile_replaced` | yes | Refresh the requested root and profile identity before cloning. |
| `profile_clone_overlap` | no | Separate the authorized source from the runtime storage. |
| `metadata_limit` | yes | Narrow profile discovery to an authorized root. |
| `LAUNCH_INVENTORY_UNAVAILABLE` | yes | Check the installed discovery runtime before listing again. |
| `LAUNCH_NOT_FOUND` | yes | Refresh discovery and select an available executable. |
| `program_not_executable` | yes | Restore the execute permission, the interpreter or the format of the file. When the start itself failed, child_stderr_tail has the reason of the system. |
| `EXECUTABLE_REPLACED` | yes | Refresh discovery and verify the replacement before a new launch. |
| `LAUNCHER_EXITED` | yes | Read exit_status and the last lines of the program in child_stderr_tail, then start it with what it needs. |
| `AMBIGUOUS_WINDOW` | yes | Use an isolated launch that yields a single eligible window. |
| `WINDOW_UNPROVED` | no | No window of the session came up in time. Check the arguments and child_stderr_tail before a new launch. |
| `LAUNCH_FAILED` | yes | Inspect startup details and confirm removal of allocated resources before retrying. |
| `retired_launch` | no | Install Standpoint in the machine and connect to it with ssh -Y MACHINE standpoint mcp, or open its screen with a remote-desktop program such as remmina. |
| `CANCELLED` | yes | Inspect delivery and use a fresh observation once cancellation and custody are settled. |
| `REFUSED` | no | Read the terminal reason and correct the cause before requesting new input. |
| `UNPROVED` | no | Check independent application state and recover any missing effect proof. |
| `stale_region` | yes | The screen changed there since your look. Use the view in this reply, or look again, and press once more. |
| `covered` | no | Close or use the covering element first, since another look alone leaves the point covered. |
| `input_arrived` | no | Look first. The input reached the application; do not send it again. |
| `read_result_observation` | no | Read result.observation, then act with this reply's context. The input reached the application; do not send it again. Its effect is unproved and can still appear later. |
| `changed_at_point` | no | The pressed control reacted and may have taken focus. Type if the new view shows an editable field with focus, or look again. Do not press again. |
| `changed_elsewhere` | no | The window or page changed after the action. Look at the result.changed boxes in the new picture, judge whether this is the effect you wanted and go on from there. Do not repeat the action. |
| `INPUT_UNCERTAIN` | no | Stop input and recover the original terminal before issuing another action. |
| `UNCERTAIN_OUTCOME` | no | Recover the original result and inspect application state without replaying input. |
| `RUN_REPLY_UNCERTAIN` | no | Call standpoint_run in rejoin mode with the original run_id on the owning connection. |
| `CLEANUP_UNPROVED` | yes | Retain custody. Check owned resources and retry close on the owning connection. |
| `retired_session` | no | Select a current owned session before sending a proposal. |
<!-- END TOOL MAP REFUSALS -->

## A computer of its own for an agent

Install Standpoint in the machine and let the client start it there over ssh. Named controls, plans, downloads, kept sign-ins and the window with its button then work as they do on your own computer. [Set up the machine](AGENT_INSTALL.md#a-computer-of-its-own-for-an-agent)

- The sessions belong to the ssh connection and close when it ends. Save first.
- Use `ssh MACHINE COMMAND` for work that needs no screen.
- To work on a serial line, open it in a terminal program on the machine that has the cable. For example, use `{"kind":"program","argv":["gnome-terminal","--wait","--","python3","-m","serial.tools.miniterm","--raw","/dev/ttyUSB0","115200"]}` with the Ubuntu package `python3-serial`.
- Start, stop and snapshot the machine with the program that runs it. Standpoint does not do it.

### A machine in which nothing can be installed

For Windows, or for an installer that runs before the system exists, open the machine's screen with an ordinary remote-desktop program and work by picture. For example, use `{"kind":"program","argv":["remmina","-c","vnc://HOST:PORT"]}`. In a trial on 24 December 2026 through Remmina, a file manager, a calendar, the grid of programs and Chrome all worked. Each act took 1.6 to 3.1 seconds. About half of the acts ended `UNPROVED` although all of them had worked, so look at the next picture before you repeat anything. Enter the password in the window. Never put it in `argv`.

## Release qualification

Verify the signed release tag or hosted asset attestation, checksums and runtime manifest before accepting installed evidence. The installed handshake and doctor must identify the tested revision. Use the same revision for the hosted report and smoke artifacts. [Install pins](AGENT_INSTALL.md#bootstrap-once)

Since v0.0.36, the hosted Linux `x86_64` workflow runs the installed offline smoke for each published release and attests the published files [CITED]. Full installed exact-pair qualification requires the paired Lab run below. [Hosted release workflow](../.github/workflows/release-x86_64.yml)

For paired qualification, compare `git show HEAD:lab.lock` in Product with `git rev-parse HEAD` in Lab. Exact-release mode requires equality. Run the Lab runner with `--mode exact-release --scope full` against those immutable revisions. Record both commits, lock digests, case IDs, terminal statuses and exact artifact digests. A later Lab log commit needs the integration pin update and a fresh qualification run.

For each issue, record the parent failure or an independently planted contrast, the candidate result and observable effect or refusal, and cleanup. An accepted fixture can substantiate its case and environment. Installed or hosted status requires a receipt for that route and revision. [Open issues](../README.md#how-well-it-works)

### Smoke test

Run the installed parity and task cases from a clean clone with the offline wheelhouse and a matching interpreter. The runner needs private Bubblewrap namespaces, Python's `jsonschema`, Tk for the X11 canvas and Tesseract with English data for OCR. It uses private displays, disposable browser profiles and a loopback page.

```bash
cd "$R"
"$PYTHON" -IB .github/standpoint_smoke.py \
  --expect-rev "$(git rev-parse HEAD)" --wheelhouse "$WHEELHOUSE"
```

Review the JSON case statuses for ordered MCP contracts, raw and MCP refusals, native gesture coverage, independent task readbacks and teardown. Each vision metric records its hits and sample count. A null count means the measurement is unavailable. The smoke scans retained run artifacts and release assets for credentials and profile stores.

### Release symbols

The hosted Linux release stages `build-identity-<arch>.json`, `standpoint-unstripped-<arch>.tar.zst` and `standpoint-debug-<arch>.tar.zst`. To produce the same assets offline, run `python3 -IB install/linux/release.py --symbols --out <directory> --wheelhouse <directory>` with Binutils and Zstandard available. The release manifest, wheel and installer remain usable on their own. Verify the optional downloads against the architecture's `SHA256SUMS` file or the attested `SHA256SUMS-x86_64`.

The identity manifest records the commit, architecture, GNU build IDs and SHA-256 digests for the installer, viewer, embedded host and CPython extension. It also records the exact DWARF-removal command and the reproduced digest. The unstripped archive retains the compiler's ELF symbol table. The debug archive pairs each `.debug` file with a copy of the runtime ELF carrying its GNU debug link. Keep those pairs together when opening the linked copy in a debugger. The detached links keep the shipped runtime bytes intact. Release verification replays the strip command, checks the debug-link CRCs and scans the symbol files for private build strings.
