# Standpoint code map

- Read the file purpose, then jump from a region’s starting symbol to its source. Related symbols lead to callers or callees.
- The inventory covers Python, Rust and shell source plus workflows. The first region includes each file’s preamble.
- For an action, follow `mcp.py` → `TransportCoordinator` → `SessionActor` → `ipc.rs` → `Binding` → CDP or X11 → `verification_result`.
- For an action fault, check request normalization first, then native receiver and ACK, then effect evidence and reply publication.
- For a Run, follow `_dispatch_run` → `RunJob` → `GuiExecutor` → `run_journal.rs`. Check admission, the first refused or unproved step, and the durable prefix.
- For a session, follow `SessionActor.open` → `Service` → `Owned` → `SessionActor.request_close`. Check launch and window enrollment on open and process custody on close.
- Edit `contracts/code_map.json` when the explanation or boundary changes. Run `python3 -IB tools/code_map.py --emit` to refresh coordinates and `--check` to verify them.

## Source inventory

### `.github/standpoint_smoke.py`

Qualifies an offline installed wheel through isolated browser, editor and CLI smoke cases.

- 1–489 [`SmokeError`](../.github/standpoint_smoke.py#L79) Validates inputs, tracks receipts and materializes the exact checkout for offline staging. **Keep** The wheel is built from the requested revision. [`tool_map.py::load_map_bytes`](../tools/tool_map.py#L158)
- 490–1049 [`retain_diagnostics`](../.github/standpoint_smoke.py#L490) Redacts logs, supervises child processes, installs the wheel and drives its MCP session and browser fixtures. [`release.py::main`](../install/linux/release.py#L1203)
- 1050–1492 [`browser_click_failure`](../.github/standpoint_smoke.py#L1050) Joins browser diagnostics, verifies editor saves and installed parity, and runs isolation checks. [`tool_map.py::load_map_bytes`](../tools/tool_map.py#L158)

### `.github/workflows/release-x86_64.yml`

Stages, qualifies and promotes the exact x86_64 release revision.

### `.github/workflows/standpoint.yml`

Checks source projections and qualifies the installed Product on disposable pull request runners.

### `bindings/src/grounding.rs`

Converts Python and native grounding publications into pinned preparation and decision inputs.

### `bindings/src/lib.rs`

Exposes the native resident, discovery, session and Run interfaces to Python.

- 1–928 [`grounding`](../bindings/src/lib.rs#L1) Decodes native replies and exposes client calls, frames, pending proposals and held Run calls to Python. **Keep** The resident peer is pinned before an input-bearing connection is used. [`ipc.rs::checked_call`](../src/ipc.rs#L590)
- 929–1563 [`_native`](../bindings/src/lib.rs#L929) Registers the extension and exercises native deadlines, render handoffs and Rust-backed Python compatibility. [`ipc.rs::RunCall::connect`](../src/ipc.rs#L1993)

### `contracts/wire.py`

Defines and checks the frame, observation, dispatch and settlement wire relationships.

### `install/linux/install.sh`

Bootstraps a local Standpoint installation from verified release artifacts.

### `install/linux/quick.sh`

Selects the supported published distribution and invokes the isolated local installer.

### `install/linux/release.py`

Stages and verifies release artifacts, provenance and promotion metadata.

- 1–650 [`row`](../install/linux/release.py#L37) Assembles wheel, resident and installer artifacts with platform metadata and digest rows. **Keep** Artifact metadata is derived from the exact binaries. [`wheel_backend.py::wheel_members`](../install/linux/wheel_backend.py#L334)
- 651–1253 [`api`](../install/linux/release.py#L651) Resolves release data, normalizes smoke evidence and verifies the staged archive before publication. [`standpoint_smoke.py::install`](../.github/standpoint_smoke.py#L567)

### `install/linux/wheel_backend.py`

Builds and validates the wheel, its native payload and the committed source inventory.

### `src/action.rs`

Normalizes native proposals and journals standalone input intent and terminal replies.

- 1–448 [`run_journal`](../src/action.rs#L19) Defines proposal identity, action fields, payload parsing and application-specific input names. **Keep** An action is admitted only after its bounded shape is validated. [`protocol.py::validate`](../standpoint/protocol.py#L661)
- 449–936 [`sendable`](../src/action.rs#L449) Qualifies key chords, points, exact text, holds and normalized visual gestures. [`run_journal.rs::spent_id`](../src/run_journal.rs#L618)
- 937–1312 [`admit`](../src/action.rs#L937) Recovers and appends the single-input journal and tests durable claims and terminal replay. **Keep** Intent precedes dispatch. [`authority.rs::Job::run`](../src/authority.rs#L8961)

### `src/atspi.rs`

Reads Program accessibility trees and validates editable, click and modal witnesses over AT-SPI.

- 1–556 [`DB`](../src/atspi.rs#L37) Defines bus interfaces, Program identity, editable snapshots and bounded access startup. [`authority.rs::child_deadline`](../src/authority.rs#L377)
- 557–1192 [`ProgramAccess::connect`](../src/atspi.rs#L557) Connects to the registered accessibility bus, reads controls and matches the focused receiver. [`authority.rs::timed`](../src/authority.rs#L150)
- 1193–1547 [`check_program_bus`](../src/atspi.rs#L1193) Checks bus and application ownership and follows editor and modal identity before reporting a receiver. [`authority.rs::child_deadline`](../src/authority.rs#L377)
- 1548–2059 [`chrome_role`](../src/atspi.rs#L1548) Classifies controls, avoids sensitive editables and bounds recursive accessibility traversal. [`run_ax.rs::pipelined`](../src/run_ax.rs#L398)
- 2060–2246 [`program_tree`](../src/atspi.rs#L2060) Projects Program nodes and readback and verifies edit and viewport joins against the issued target. **Keep** A stale owner or focus invalidates the editable. [`authority.rs::program_editable`](../src/authority.rs#L7166)
- 2247–2737 [`Registration`](../src/atspi.rs#L2247) Defines accessibility fixtures and the application, viewport and editable qualification contrasts. [`x11.rs::focus`](../src/x11.rs#L660)

### `src/authority.rs`

Owns native session bindings and qualifies physical input and independent effect evidence.

- 1–604 [`custody`](../src/authority.rs#L2) Sets admission and completion deadlines and authority-lock rules. **Keep** Reserve cleanup time inside the original request budget. [`run_reactor.rs::RunClock`](../src/run_reactor.rs#L23)
- 605–1279 [`Operation`](../src/authority.rs#L605) Defines native operations, launch inputs, profile and fixture readback, and frame projection. [`x11.rs::program_hit`](../src/x11.rs#L2165)
- 1280–1703 [`WatchedWindows`](../src/authority.rs#L1280) Enrolls Program windows and tracks the appearance, focus and origin of transient windows. **Keep** An unrelated window cannot take the Program's identity. [`x11.rs::program_transient`](../src/x11.rs#L692)
- 1704–2597 [`active`](../src/authority.rs#L1704) Defines drawable and binding state, watches capture and qualifies Program accessibility samples. **Keep** Geometry and control epochs identify the issued view. [`atspi.rs::program_tree`](../src/atspi.rs#L2060)
- 2598–3261 [`Binding::new`](../src/authority.rs#L2598) Constructs and refreshes the session binding, choosing screen or window capture and tracking Program place identity. **Keep** The capture surface is fixed when binding a session. [`x11.rs::screen_picture`](../src/x11.rs#L4425)
- 3262–4260 [`agent_kept`](../src/authority.rs#L3262) Checks custody, brings up owned windows and issues Browser observation, text and semantic input. **Keep** Input requires the original binding and a live Browser document. [`cdp.rs::owned_input`](../src/cdp.rs#L13259)
- 4261–5266 [`Binding::ours`](../src/authority.rs#L4261) Qualifies clipboard ownership, fixture readback, frame publication and the sampled Program and Browser surface. **Keep** Published pixels and geometry must describe the same frame. [`x11.rs::screen_picture`](../src/x11.rs#L4425)
- 5267–5840 [`dispatch_checked`](../src/authority.rs#L5267) Qualifies the issued frame, turns gestures into strokes and prepares clipboard, hold and hover evidence. **Keep** Check custody and receiver identity before attempting input. [`x11.rs::chord`](../src/x11.rs#L1673)
- 5841–6469 [`Binding::dispatch_checked::dispatch_grabbed`](../src/authority.rs#L5841) Rechecks the display and hit under the grab and prepares bounded pointer, text and key dispatch. **Keep** A stale hit cannot write the first input byte. [`x11.rs::give_keyboard`](../src/x11.rs#L4469)
- 6470–6647 [`Binding::dispatch_checked::dispatch`](../src/authority.rs#L6470) Waits for the staged hover and rechecks the Browser document and receiver before dispatch. [`x11.rs::inject`](../src/x11.rs#L1700)
- 6648–7002 [`Binding::dispatch_checked::aimed`](../src/authority.rs#L6648) Completes input delivery, notes whether an offered text was taken and records the acknowledgement before refreshing activation. [`x11.rs::owned_focus`](../src/x11.rs#L805)
- 7003–7760 [`program_window`](../src/authority.rs#L7003) Reads the current Program, manages the live service and opens Browser and fixture profiles. **Keep** A launch failure must return custody or retain its cleanup owner. [`environment.rs::Owned`](../src/environment.rs#L4329)
- 7761–8357 [`open_program`](../src/authority.rs#L7761) Opens a Program or attachment and routes native operations, including recovery and Run operations. **Keep** Bind only an attributable opening window. [`environment.rs::open_program_enrolled`](../src/environment.rs#L4913)
- 8358–8960 [`observation`](../src/authority.rs#L8358) Retrieves session views, returns lock credit, and hands over, closes or locates live sessions and proposal jobs. [`ipc.rs::result_room`](../src/ipc.rs#L300)
- 8961–9419 [`Job::run`](../src/authority.rs#L8961) Claims a proposal, selects the editor or visual executor, and records the terminal and settlement. **Keep** A failed terminal write revokes input authority. [`action.rs::admit`](../src/action.rs#L937)
- 9420–10251 [`BrowserPopupSample`](../src/authority.rs#L9420) Qualifies an observed Browser popup, tooltip and field before native input and sets up visual receiver checks. **Keep** An unproved popup cannot inherit the page receiver. [`cdp.rs::focused_popup_field`](../src/cdp.rs#L11218)
- 10252–10963 [`LISTS`](../src/authority.rs#L10252) Joins editable readback, identifies fresh receivers, and locates changed regions in the current capture. **Keep** A change must belong to the issued receiver. [`atspi.rs::program_tree`](../src/atspi.rs#L2060)
- 10964–10995 [`moved_by_itself`](../src/authority.rs#L10964) Tracks self-moving pixels and samples scoped Browser press paint, event timing and post-input wakeups. **Keep** Repeated ambient changes are independent of input. [`x11.rs::browser_surface`](../src/x11.rs#L4127)
- 10996–11815 [`REST`](../src/authority.rs#L10996) Tells for a plan by picture which windows and keyboard it admits, when the screen rests and what an input changed. **Keep** A plan that goes on past a step never calls it proved. [`run_grounding.rs::Place`](../src/run_grounding.rs#L1714)
- 11816–12015 [`StagedRasterClick`](../src/authority.rs#L11816) Stages a pointer motion and checks the hover receiver, geometry and paint before the press. **Keep** A changed receiver cannot inherit a qualified hover. [`x11.rs::HoverQualification`](../src/x11.rs#L1968)
- 12016–12186 [`CaretRegion`](../src/authority.rs#L12016) Masks caret paint and compares changes at the issued raster region. **Keep** Hover-only paint cannot prove a press. [`ipc.rs::proposal_input`](../src/ipc.rs#L1255)
- 12187–12420 [`RasterCandidate`](../src/authority.rs#L12187) Dwells on the changed region until two samples agree and names a stable, attributable successor. [`frame.rs::extent`](../src/frame.rs#L11)
- 12421–13093 [`RasterHoverTail`](../src/authority.rs#L12421) Qualifies late hover, calculator readout, click footprint and Browser or Program raster proof. **Keep** A covered or changed receiver invalidates the proof. [`atspi.rs::contains`](../src/atspi.rs#L373)
- 13094–13719 [`raster_readback`](../src/authority.rs#L13094) Builds editable and pointer pre-input witnesses and converts the proposal into a native visual gesture. [`run_ax.rs::Target::from`](../src/run_ax.rs#L157)
- 13720–14043 [`Visual::execute_checked::semantic_receiver`](../src/authority.rs#L13720) Resolves an issued semantic or raster receiver, sends the input and starts post-ACK window and activation joins. **Keep** A valid delivery acknowledgement does not prove an effect.
- 14044–14524 [`Visual::execute_checked::settle`](../src/authority.rs#L14044) Polls fresh observations for popup, download, navigation and Program readback effects against the input baseline. **Keep** An unrelated window or event cannot settle the action. [`x11.rs::browser_surface`](../src/x11.rs#L4127)
- 14525–15023 [`Visual::execute_checked::press_proved`](../src/authority.rs#L14525) Combines close Browser paint and control readback and records terminal evidence. **Keep** Keep delivery and effect evidence separate. [`x11.rs::covers`](../src/x11.rs#L4055)
- 15024–15534 [`tests`](../src/authority.rs#L15024) Defines test interposition and fixtures for the resident input and replay paths. [`x11.rs::witness_with`](../src/x11.rs#L588)
- 15535–16214 [`grounding::Observation`](../src/authority.rs#L15535) Defines grounding input and publication identity, retained frame targets and validation. **Keep** Decisions bind to the issued observation. [`frame.rs::extent`](../src/frame.rs#L11)
- 16215–16970 [`Inventory`](../src/authority.rs#L16215) Renders grounded targets and semantic choices, checks output boundaries and prepares the observation digest. [`frame.rs::digest`](../src/frame.rs#L8)
- 16971–17556 [`object`](../src/authority.rs#L16971) Parses and bounds structured values and handles prompt privacy and encoding utilities.
- 17557–17841 [`L_BASE`](../src/authority.rs#L17557) Implements rendering size limits, base64 and terminal text composition helpers.

### `src/bin/standpoint-host.rs`

Starts the resident host and supplies its process, socket and trace entry points.

### `src/bin/standpoint-install.rs`

Installs and removes versioned Standpoint distributions from verified local release artifacts.

- 1–463 [`RELEASE`](../src/bin/standpoint-install.rs#L29) Defines release and receipt identity, paths, lock handling and input verification before staging.
- 464–1141 [`verify_artifacts`](../src/bin/standpoint-install.rs#L464) Verifies release members, wheel inventory and launcher ownership and opens a verified installation root. **Keep** A file replacement invalidates the opened artifact identity.
- 1142–1787 [`check_python`](../src/bin/standpoint-install.rs#L1142) Qualifies the pinned interpreter, creates the offline environment and verifies the installed wheel RECORD.
- 1788–2484 [`install`](../src/bin/standpoint-install.rs#L1788) Publishes a versioned generation, reopens it for reuse and manages uninstall and rollback. **Keep** All published generations are tied to their receipts.
- 2485–2959 [`main`](../src/bin/standpoint-install.rs#L2485) Exercises interpreter admission and dependency selection.

### `src/bin/standpoint-viewer.rs`

Displays live session frames and transfers human input custody over the native viewer connection.

- 1–828 [`BAR`](../src/bin/standpoint-viewer.rs#L41) Defines display controls, viewer configuration and startup, and validates frame geometry and paint. [`frame.rs::normalize`](../src/frame.rs#L77)
- 829–1734 [`Surface`](../src/bin/standpoint-viewer.rs#L829) Renders the live frame and toolbar, receives updates and tracks viewer input state. [`x11.rs::grabbed`](../src/x11.rs#L1360)
- 1735–2627 [`answered`](../src/bin/standpoint-viewer.rs#L1735) Joins dispatched input acknowledgement, refreshes the live picture and runs the viewer and its persistent custody keeper. **Keep** Input must use the picture shown to the viewer. [`ipc.rs::settle_lease`](../src/ipc.rs#L3173)

### `src/cdp.rs`

Owns Chrome transport, document grounding, native UI checks and Browser input effect verification.

- 1–738 [`OWNED_READY_ROOM`](../src/cdp.rs#L36) Connects to Chrome, parses pipe replies and registers an owned tab and command scope. [`authority.rs::timed`](../src/authority.rs#L150)
- 739–1347 [`DOWNLOAD_ROOM`](../src/cdp.rs#L739) Tracks file-download identity, cancellation, path and byte-limit evidence. **Keep** Only downloads attributable to this input can settle it.
- 1348–1998 [`ClientChain`](../src/cdp.rs#L1348) Joins document lifecycle, request and canvas activity to the owned tab and starts CDP port framing. [`frame.rs::digest`](../src/frame.rs#L8)
- 1999–2570 [`full_ax_tree`](../src/cdp.rs#L1999) Requests accessibility and DOM snapshots, executes scoped RPC and routes modal and document events.
- 2571–3274 [`write_pipe_requests`](../src/cdp.rs#L2571) Writes and drains ordered CDP messages and captures a stable root-document snapshot. **Keep** An unrelated reply cannot acknowledge the input. [`authority.rs::timed`](../src/authority.rs#L150)
- 3275–3758 [`LocalDocument::open`](../src/cdp.rs#L3275) Qualifies bounded local files, scope identity, hold coordinates and field or option witness types.
- 3759–4657 [`FIELD_UNITS`](../src/cdp.rs#L3759) Projects editable, select, range and button witnesses and qualifies Browser control effects. [`x11.rs::browser_tooltips`](../src/x11.rs#L4188)
- 4658–5022 [`TypingContext`](../src/cdp.rs#L4658) Checks Browser text and Chrome clipboard receivers, including the bounded clipboard selection read. [`cdp.rs::browser_clipboard_text`](../src/cdp.rs#L4941)
- 5023–5382 [`guard_owned`](../src/cdp.rs#L5023) Checks the owned datalist, text receiver and tooltip before writing Browser input. **Keep** A popup may own the keyboard even when the page field still has focus. [`x11.rs::require_browser_page`](../src/x11.rs#L4246)
- 5383–5964 [`FeedbackRegion::for_field`](../src/cdp.rs#L5383) Captures and tests local paint, scoped press evidence and canvas changes with coordinate provenance. [`x11.rs::captured_region`](../src/x11.rs#L1045)
- 5965–6662 [`readback`](../src/cdp.rs#L5965) Reads the Browser control or page scroll after X input and sets up ProfilePort navigation and input state.
- 6663–7381 [`command_line`](../src/cdp.rs#L6663) Starts owned Chrome, checks renderer arguments, captures the ready root document and arms downloads. [`authority.rs::open_owned_browser`](../src/authority.rs#L7542)
- 7382–8004 [`join_download`](../src/cdp.rs#L7382) Joins attributed download events, checks owned dialogs and holds the document until first paint.
- 8005–8767 [`join_identity`](../src/cdp.rs#L8005) Checks root document identity independently from inner frames and owns tab navigation and shortcut evidence. [`x11.rs::browser_surface`](../src/x11.rs#L4127)
- 8768–9361 [`owned_viewport`](../src/cdp.rs#L8768) Maps the Chrome viewport, rebinds eligible controls and projects editable fields with document identity. [`ipc.rs::result_room`](../src/ipc.rs#L300)
- 9362–10299 [`scoped_field`](../src/cdp.rs#L9362) Qualifies the same control and hit before hover and collects its post-hover state.
- 10300–11217 [`control_details`](../src/cdp.rs#L10300) Reads rendered control state and options and dispatches single-select and range steps with readback. **Keep** Selected value and relevant events must belong to the issued control. [`authority.rs::authority_live`](../src/authority.rs#L363)
- 11218–11840 [`focused_popup_field`](../src/cdp.rs#L11218) Binds a popup to its owning field and stages exact insertion with guarded readback and frame exclusions. [`authority.rs::before_browser_click_document_recheck`](../src/authority.rs#L397)
- 11841–12729 [`prepare_raster_readback`](../src/cdp.rs#L11841) Qualifies Browser raster input, local scroll and paint evidence and the issued editable or control. [`authority.rs::execute_grounded`](../src/authority.rs#L13448)
- 12730–13258 [`prove_raster_readback`](../src/cdp.rs#L12730) Combines raster witnesses, clipboard transfer, key readback and editable Run steps. [`action.rs::valid_visual_text`](../src/action.rs#L295)
- 13259–14064 [`owned_input`](../src/cdp.rs#L13259) Routes Browser actions, rechecks tooltip parking and requires the input acknowledgement. **Keep** The receiver is checked again after parking the pointer. [`authority.rs::browser_input_checked`](../src/authority.rs#L3762)
- 14065–14459 [`handled_submit`](../src/cdp.rs#L14065) Joins trusted handled submit and navigation and projects the post-input root document. **Keep** Navigation settlement requires the matching owned document. [`ipc.rs::result_room`](../src/ipc.rs#L300)
- 14460–15492 [`ProfilePort::project`](../src/cdp.rs#L14460) Projects safe visible controls, text and element geometry and records unsupported or sensitive pieces. [`frame.rs::digest`](../src/frame.rs#L8)
- 15493–15939 [`storage_key`](../src/cdp.rs#L15493) Checks Browser storage and linked tab ownership and binds linked keyboard and text operations to the active node. [`x11.rs::witness`](../src/x11.rs#L578)
- 15940–16623 [`preference_reload`](../src/cdp.rs#L15940) Requalifies Browser profile state and samples passive hover canaries without spending an input grant.
- 16624–17239 [`h1::Inspection::sample`](../src/cdp.rs#L16624) Samples passive hover evidence and begins the bounded page-wait machinery.
- 17240–17762 [`begin_wait`](../src/cdp.rs#L17240) Pins the matched page container and its baseline, joins new stable text and cuts safe rendered text pages. **Keep** A redraw of the same match is old evidence. [`run_executor.rs::arm_page`](../src/run_executor.rs#L2489)
- 17763–18517 [`Latch`](../src/cdp.rs#L17763) Implements passive click confirmation and its hover, target and acknowledgement probes.
- 18518–19021 [`golden`](../src/cdp.rs#L18518) Exercises Browser projection, privacy and trace tests and defines linked-tab selection readback. [`ipc.rs::result_room`](../src/ipc.rs#L300)

### `src/custody.rs`

Serializes native input custody, release, transfer and witness reconciliation.

- 1–605 [`Input`](../src/custody.rs#L7) Defines control holders, native input reservations and acquired deadlines and fences. **Keep** Only the current holder can reserve input. [`x11.rs::witness_with`](../src/x11.rs#L588)
- 606–1147 [`Selection`](../src/custody.rs#L606) Projects the lease and binding pin and reconciles handoff, replay and uncertain delivery. [`x11.rs::transient`](../src/x11.rs#L696)

### `src/effect.rs`

Qualifies effect evidence and records the frame identity needed for settlement.

### `src/environment.rs`

Launches and owns private displays, Programs, Browsers and supporting process groups through cleanup.

- 1–447 [`SYSTEM_BIN`](../src/environment.rs#L46) Discovers installed programs and browsers and qualifies launch references and argv. [`authority.rs::timed`](../src/authority.rs#L150)
- 448–1175 [`ProgramExecutable`](../src/environment.rs#L448) Resolves the executable image, bounds startup and verifies the private launch inputs. **Keep** The executable and process start identity stay joined. [`profile.rs::chrome_dependency`](../src/profile.rs#L1346)
- 1176–1861 [`GroupTermGrace`](../src/environment.rs#L1176) Tracks group and escapee identity, bounded termination, display reservations and survivor evidence. [`x11.rs::witness`](../src/x11.rs#L578)
- 1862–2720 [`check_display_running`](../src/environment.rs#L1862) Qualifies private X displays, starts Xvfb and manages working directories, sockets and launcher files. **Keep** A display with an existing owner cannot be reused. [`x11.rs::cookie`](../src/x11.rs#L383)
- 2721–2809 [`rollback_private_directory`](../src/environment.rs#L2721) Rolls back private roots and sockets and publishes the session accessibility and environment setup. [`profile.rs::drain_directory`](../src/profile.rs#L801)
- 2810–3688 [`Surroundings`](../src/environment.rs#L2810) Holds the folder, home, variables and rights that an operator names and lays them over a session's environment. Starts the first process of a Program. **Keep** No receipt or log repeats a value of env. [`coordinator.py::surroundings`](../standpoint/coordinator.py#L1802)
- 3689–4328 [`program_env`](../src/environment.rs#L3689) Constructs Program process environments, tracks adoptees and qualifies display and input readiness. [`ipc.rs::connect_local`](../src/ipc.rs#L64)
- 4329–4937 [`Owned`](../src/environment.rs#L4329) Carries ownership of the display, profile and groups, puts the environment of a Program together and launches new or persistent Browsers. **Keep** Custody remains with the owning object until cleanup is proved. [`profile.rs::PersistentOwner`](../src/profile.rs#L2272)
- 4938–5491 [`open_program`](../src/environment.rs#L4938) Opens a Program inside private display custody and verifies its opening window and accessibility route. **Keep** A failed open retains enough ownership to roll back. [`authority.rs::open_program`](../src/authority.rs#L7761)
- 5492–6185 [`close_instance`](../src/environment.rs#L5492) Retains escaped helpers, finalizes display state and opens sessions on qualified Browser profiles. [`profile.rs::track_staging`](../src/profile.rs#L3210)
- 6186–6806 [`retire_failed_proxy`](../src/environment.rs#L6186) Reaps proxy and secret-service groups, records removal and finishes or retries owned close. **Keep** A pending rollback retains its resource claims. [`profile.rs::NativeMarkers::witnessed_persistent`](../src/profile.rs#L1482)
- 6807–6870 [`display_unused`](../src/environment.rs#L6807) Supplies private display fixtures and startup hooks for the Lab. [`authority.rs::with_open_budget`](../src/authority.rs#L284)

### `src/frame.rs`

Validates captured RGB extents and supplies frame geometry and digest helpers.

### `src/ipc.rs`

Implements authenticated native client exchanges and the resident command and Run loops.

- 1–589 [`HEADER`](../src/ipc.rs#L42) Defines socket framing, deadline setup and identity checks before the initial connection. [`x11.rs::local_display`](../src/x11.rs#L135)
- 590–1144 [`checked_call`](../src/ipc.rs#L590) Authenticates the resident reply and routes view, action and descriptor exchanges. **Keep** A peer change invalidates the response. [`lib.rs::verify_peer`](../bindings/src/lib.rs#L424)
- 1145–1714 [`RunCommand`](../src/ipc.rs#L1145) Defines the bounded Run channel, client admission ticket, cancellation and scoped response parsing. [`authority.rs::native_timing`](../src/authority.rs#L185)
- 1715–2154 [`read_run_offer`](../src/ipc.rs#L1715) Reads the pinned offer, serves native Run commands and checks the terminal seal. **Keep** The offer derives from the exact policy and executable identity. [`run_protocol.rs::admit`](../src/run_protocol.rs#L1142)
- 2155–2548 [`Flights`](../src/ipc.rs#L2155) Tracks pending opens and live bindings. A kept resident pins the controller by pidfd and excludes late work before another connection can claim it. [`environment.rs::KeptScreen`](../src/environment.rs#L1031), [`authority.rs::timed`](../src/authority.rs#L150)
- 2549–3289 [`handle_queued`](../src/ipc.rs#L2549) Resolves queued commands, ordinary session opens and resident wake/drain work. [`authority.rs::with_open_budget`](../src/authority.rs#L284)
- 3290–3485 [`Worker`](../src/ipc.rs#L3290) Runs the resident connection workers and dispatches input requests and fault replies. **Keep** Peer authentication precedes input dispatch. [`authority.rs::Service::request`](../src/authority.rs#L8036)
- 3486–4009 [`events`](../src/ipc.rs#L3486) Collects bounded trace and drain reports and tests native socket and input contracts.

### `src/lib.rs`

Defines engine modules, wire faults, deadline budgets and shared calibration.

- 1–600 [`action`](../src/lib.rs#L1) Exports engine surfaces and defines wire faults, calibration and budget policy.
- 601–921 [`connect_deadline`](../src/lib.rs#L601) Projects deadline windows, budget normalization and host calibration tests. **Keep** Child windows cannot extend a parent deadline. [`frame.rs::extent`](../src/frame.rs#L11)

### `src/profile.rs`

Discovers and leases managed Chrome profiles and verifies launchers, private stores and profile copies.

- 1–460 [`CHROME_ROOT`](../src/profile.rs#L34) Defines Chrome roots, candidate metadata and bounded profile copy qualification. [`environment.rs::startup_span`](../src/environment.rs#L196)
- 461–1096 [`transfer`](../src/profile.rs#L461) Transfers validated profile files and checks store layouts, ownership and root identity. [`authority.rs::open_cleanup_end`](../src/authority.rs#L342)
- 1097–1717 [`private_child`](../src/profile.rs#L1097) Manages disposable managed-run roots, leases, stale clone cleanup and profile candidate custody. [`authority.rs::open_deadline`](../src/authority.rs#L308)
- 1718–2271 [`same_profile`](../src/profile.rs#L1718) Rechecks source profile identity, assembles clone launch state and decides the eligible fresh renderer. [`environment.rs::profile_clients`](../src/environment.rs#L835)
- 2272–2819 [`PersistentOwner`](../src/profile.rs#L2272) Owns stable profile lease, Chrome locks and persistent-run lifecycle. **Keep** A live or foreign Chrome lock cannot be recovered as stale. [`environment.rs::Owned`](../src/environment.rs#L4329)
- 2820–3298 [`system_bins`](../src/profile.rs#L2820) Discovers audited launchers, package paths, profiles and installed desktop entries. [`environment.rs::effective_dependencies`](../src/environment.rs#L681)

### `src/provider.rs`

Defines native planner decision and response boundaries.

### `src/run_ax.rs`

Qualifies native AT-SPI readback and chooser evidence for Program Runs.

- 1–562 [`Bounds`](../src/run_ax.rs#L49) Defines AT-SPI witnesses, bus claims and a bounded run reader.
- 563–1202 [`Session::subscribe`](../src/run_ax.rs#L563) Subscribes to the private accessibility bus and inspects application identity, focus and control properties.
- 1203–1698 [`check_walk`](../src/run_ax.rs#L1203) Bounds chooser and editable traversal and reads exact text, target identity and save evidence. **Keep** Readback must follow the issued receiver. [`run_grounding.rs::read_ax`](../src/run_grounding.rs#L2549)

### `src/run_executor.rs`

Executes bounded Run steps and publishes independently verified prefixes and state.

- 1–501 [`Published`](../src/run_executor.rs#L32) Owns Run admission, claims and scheduling and separates the report from step and timing evidence. **Keep** A replayed Run body cannot dispatch again. [`run_journal.rs::RunScope`](../src/run_journal.rs#L34)
- 502–1075 [`GuiExecutor`](../src/run_executor.rs#L502) Prepares qualified Browser, Program and raster steps, with the early-press rule and position checks. [`action.rs::valid_id`](../src/action.rs#L806)
- 1076–1634 [`visual_proposal`](../src/run_executor.rs#L1076) Builds a proposal from the current visual grant and grounds the step's action. **Keep** The proposal names the frame and region issued for the step. [`run_journal.rs::step_with_next`](../src/run_journal.rs#L1009)
- 1635–2111 [`deliver`](../src/run_executor.rs#L1635) Sends requested Browser delivery, arms page waits and rebinds text and editable target evidence. **Keep** Acknowledgement alone cannot extend the verified prefix. [`cdp.rs::owned_input`](../src/cdp.rs#L13259)
- 2112–2655 [`sample`](../src/run_executor.rs#L2112) Reads qualified samples and evaluates page and visible-region assertions. [`x11.rs::captured_region`](../src/x11.rs#L1045)
- 2656–3223 [`Visible::verify`](../src/run_executor.rs#L2656) Verifies visible state and semantic Program or Browser input using fresh, attributable evidence. [`x11.rs::covers`](../src/x11.rs#L4055)
- 3224–3955 [`BrowserPress`](../src/run_executor.rs#L3224) Joins Browser press, navigation and paint evidence and reports failed and ambiguous effects. [`x11.rs::browser_surface`](../src/x11.rs#L4127)
- 3956–3979 [`ControlProbe`](../src/run_executor.rs#L3956) Joins the Program control's pre-input watermark with independently verified state. [`frame.rs::digest`](../src/frame.rs#L8)

### `src/run_grounding.rs`

Binds Run locators to the current Program or Browser frame and checks observable effects.

- 1–580 [`Pixel`](../src/run_grounding.rs#L17) Samples display pixels and patch geometry, and resolves a bounded visual template relative to the issued frame. [`x11.rs::program_hit`](../src/x11.rs#L2165)
- 581–1133 [`VisualGuard`](../src/run_grounding.rs#L581) Prepares click paint and Browser region checks with hover and coverage qualification. [`x11.rs::covers`](../src/x11.rs#L4055)
- 1134–1713 [`Grounding`](../src/run_grounding.rs#L1134) Retains Run frame identity, rechecks issued locators and updates successor grounding. **Keep** Never reuse a prior receiver after the current view changes. [`authority.rs::ground_publication`](../src/authority.rs#L4702)
- 1714–2066 [`Place`](../src/run_grounding.rs#L1714) Finds a step by picture on the present screen, sends it as a proposal and takes the picture that the next step starts from. [`authority.rs::PlanStep`](../src/authority.rs#L11034)
- 2067–2530 [`AxEdge`](../src/run_grounding.rs#L2067) Projects semantic relations and checks the identities of editable and focused Browser controls.
- 2531–3210 [`current_rows`](../src/run_grounding.rs#L2531) Resolves current AX candidates, checks editable selection and qualifies textual and other semantic effects. [`x11.rs::browser_surface`](../src/x11.rs#L4127)

### `src/run_journal.rs`

Persists bounded Run identity, intents, receipts and the durable verified prefix.

- 1–479 [`RunScope`](../src/run_journal.rs#L34) Defines run claims and journal state and recovers retained records. [`authority.rs::timed`](../src/authority.rs#L150)
- 480–1008 [`Segment::recover`](../src/run_journal.rs#L480) Recovers durable segments and appends serialized records, binding replay and predecessor state. **Keep** An in-flight intent does not constitute a terminal receipt. [`run_protocol.rs::admit`](../src/run_protocol.rs#L1142)
- 1009–1148 [`step_with_next`](../src/run_journal.rs#L1009) Records step intent and result, checks prefix and successor consistency and seals the terminal. **Keep** Unproved delivery cannot advance the verified prefix. [`run_protocol.rs::goes_on`](../src/run_protocol.rs#L1340)

### `src/run_protocol.rs`

Defines native Run requests, locators, admissions, completion and wire receipts.

- 1–502 [`skills`](../src/run_protocol.rs#L16) Defines Run limits, request fields, actions and route-qualified locators.
- 503–1141 [`Predicate`](../src/run_protocol.rs#L503) Binds wait predicates, expectations and validation to the declared action and time window.
- 1142–1653 [`admit`](../src/run_protocol.rs#L1142) Qualifies initial claim, emits per-step receipts and verifies termination and retained prefix. **Keep** Receipt progression requires proof or explicit delivery continuation. [`action.rs::mono_ns`](../src/action.rs#L568)

### `src/run_reactor.rs`

Coordinates Run reservations, cancellation, transport lifetimes and identity before input.

- 1–474 [`RunClock`](../src/run_reactor.rs#L23) Defines budget boundaries, owner queue, steps, handoff and request cancellation. [`ipc.rs::run_budget`](../src/ipc.rs#L943)
- 475–929 [`Transport`](../src/run_reactor.rs#L475) Prepares input and checks request topology, credit and deadlines before the first byte. **Keep** An expired or displaced reservation sends nothing.

### `src/run_skills.rs`

Qualifies reviewed Run skill records, signatures and evidence for the native executor.

### `src/vision.rs`

Builds crop, OCR and visual-mark evidence from the captured raster.

- 1–582 [`BoxPx`](../src/vision.rs#L27) Defines raster geometry, text marks and candidate filtering for the captured image.
- 583–1109 [`LabelBatchStage`](../src/vision.rs#L583) Stages OCR crop encoding, bounded subprocess work and readback and parses candidate labels. [`frame.rs::digest`](../src/frame.rs#L8)
- 1110–1706 [`ocr_bounded`](../src/vision.rs#L1110) Qualifies dictionary and image identity for cached full-frame OCR and crop reuse. **Keep** Cache hits require the same pixels, extent and scale.
- 1707–2036 [`label_crops`](../src/vision.rs#L1707) Projects bounded crop labels and reads reusable OCR evidence and cache contrasts. **Keep** Only the retained crop can supply a mark label. [`observation.py::_label_retained_marks`](../standpoint/observation.py#L546)

### `src/x11.rs`

Captures X11 windows and delivers display input with geometry, receiver and acknowledgement checks.

- 1–704 [`X`](../src/x11.rs#L42) Opens timed display connections and qualifies window, process and screen identifiers. [`ipc.rs::connect_local`](../src/ipc.rs#L64)
- 705–1347 [`window_type_normal`](../src/x11.rs#L705) Classifies windows, origin and ownership and inspects drawable and pointer geometry. [`frame.rs::normalize`](../src/frame.rs#L77)
- 1348–2156 [`ServerGrab::release`](../src/x11.rs#L1348) Manages server-grab lifetime, focus and input idleness, frame capture and low-level keyboard operations. [`action.rs::valid_text`](../src/action.rs#L287)
- 2157–2571 [`live_identity`](../src/x11.rs#L2157) Checks live window, process and hit identity and defines guarded keyboard, pointer, move and drag delivery. [`authority.rs::require_child_room`](../src/authority.rs#L406)
- 2572–3225 [`drag_browser`](../src/x11.rs#L2572) Dispatches Browser drags and held keys or buttons and releases remaining input on a backstop. **Keep** All held members must release after a failed or canceled sequence. [`authority.rs::retry_poll`](../src/authority.rs#L9122)
- 3226–4002 [`Offer::check`](../src/x11.rs#L3226) Offers a text in the private clipboard, answers every request and gives back what it held, then defines XTEST reply and event evidence. [`authority.rs::retry_poll`](../src/authority.rs#L9122)
- 4003–4126 [`sibling_reply`](../src/x11.rs#L4003) Classifies sibling replies and checks ownership and coverage of window pixels.
- 4127–4828 [`browser_surface`](../src/x11.rs#L4127) Classifies Browser popups and tooltip coverage, composes the Program screen and assigns keyboard focus. **Keep** A window outside the binding cannot receive input. [`authority.rs::dispatch_checked`](../src/authority.rs#L5267)

### `standpoint/__init__.py`

Declares the Standpoint Python package.

### `standpoint/__main__.py`

Routes Python module execution into the CLI.

### `standpoint/batch.py`

Moves several screens with one MCP call when the server starts with --batch.

- 1–154 [`compact`](../standpoint/batch.py#L46) Defines the tool, shortens a reply and makes the ordinary call behind one act of a screen. [`mcp.py::_tool_reply`](../standpoint/mcp.py#L981)
- 155–269 [`clicks`](../standpoint/batch.py#L155) Follows a path of button names or opens a tab, checks the rows of a call and runs them side by side. **Keep** A stale, double or malformed row refuses the whole call before anything is sent. [`coordinator.py::dispatch_mcp_call`](../standpoint/coordinator.py#L8316)

### `standpoint/cli.py`

Runs the public Standpoint commands and allocates native sessions, transports and viewers.

- 1–656 [`_UnsafeDirectoryAncestor`](../standpoint/cli.py#L78) Defines CLI parsing, launch and outcome handling, and safe private path validation. [`session.py::private_directory`](../standpoint/session.py#L79)
- 657–1280 [`_Cancellation.check`](../standpoint/cli.py#L657) Tracks cancellation and process exit and prepares resident and display setup. [`session.py::json_bytes`](../standpoint/session.py#L40)
- 1281–1555 [`_stop_viewer`](../standpoint/cli.py#L1281) Tears down viewer and display resources, and handles live session discovery, viewer control and handoff. [`session.py::_display_paths`](../standpoint/session.py#L112)
- 1556–2249 [`_attached_registration`](../standpoint/cli.py#L1556) Registers native attached sessions, projects native replies and starts the internal task runner. [`control.py::decode_message`](../standpoint/control.py#L1842)
- 2250–2810 [`RunRetired`](../standpoint/cli.py#L2250) Runs attached work and defines display surfaces and private control transports. [`outcome.py::fixture_identity`](../standpoint/outcome.py#L18)
- 2811–2984 [`_check_transport_owner`](../standpoint/cli.py#L2811) Checks the resident journal and socket ownership and recovers stale transport state. **Keep** A live or uncertain claimant keeps the transport. [`control.py::RequestStore`](../standpoint/control.py#L252)
- 2985–3473 [`_DynamicAllocation`](../standpoint/cli.py#L2985) Owns the display and resident. Reattaches by name after verifying the same user, socket, resident, run directory and session. [`ipc.rs::Kept`](../src/ipc.rs#L2166)
- 3474–3833 [`_ReceiverGrant`](../standpoint/cli.py#L3474) Allocates the operator-linked receiver and serves the public CLI and MCP lifecycle. [`program.py::ProgramActionRefused`](../standpoint/program.py#L81)

### `standpoint/computer_use.py`

Drives the recorded editor and optional internal planner through the native proposal protocol.

- 1–611 [`ComputerUseError`](../standpoint/computer_use.py#L52) Loads the native adapter, validates evidence and prepares planner and exchange inputs. [`runtime_identity.py::check_native_runtime`](../standpoint/runtime_identity.py#L203)
- 612–1236 [`_prepare_external`](../standpoint/computer_use.py#L612) Prepares planner state and drives task decisions, native effects, terminal verification and replay. **Keep** A proposal is bound to the exact observation and planner scope. [`outcome.py::editor_evidence`](../standpoint/outcome.py#L51)

### `standpoint/control.py`

Normalizes and authorizes public control operations and durably tracks their claims and replies.

- 1–545 [`LaneIdentity`](../standpoint/control.py#L64) Defines outcomes, host calibration, canonical request identity and transactional claim storage. [`protocol.py::InvalidRequest`](../standpoint/protocol.py#L39)
- 546–1108 [`_refused_view`](../standpoint/control.py#L546) Checks view contexts, public remedies, operation binding and dispatch windows. [`observation.py::observation_remaining_ns`](../standpoint/observation.py#L73)
- 1109–1659 [`BoundControl._replay_observation`](../standpoint/control.py#L1109) Revalidates retained replies and tracks resident custody, lease and session launch outcomes. **Keep** A replayed reply does not mint a detached view. [`computer_use.py::native_status`](../standpoint/computer_use.py#L240)
- 1660–2184 [`_observe_fenced`](../standpoint/control.py#L1660) Publishes a current observation, checks proposal authority and starts resident lifecycle routing. [`protocol.py::remedy`](../standpoint/protocol.py#L711)
- 2185–2849 [`_program_open_pending`](../standpoint/control.py#L2185) Coordinates resident open and activation, outstanding proposals and session cleanup. **Keep** An uncertain input retains the corresponding custody fence. [`computer_use.py::describe_native_frame`](../standpoint/computer_use.py#L434)

### `standpoint/coordinator.py`

Owns direct-session actors, observation grants, action delivery and MCP reply projection.

- 1–513 [`_caret_content_sha256`](../standpoint/coordinator.py#L149) Defines reply and request conventions and shared input and delivery projection.
- 514–650 [`_FacadeRegistry.from_mcp`](../standpoint/coordinator.py#L514) Applies MCP schemas and validates close-up proposal geometry against the issued context. **Keep** A close-up grant cannot widen the authorized input region. [`protocol.py::OperationRegistry`](../standpoint/protocol.py#L1154)
- 651–1233 [`_hover_reshaped`](../standpoint/coordinator.py#L651) Joins click, hover and caret evidence and records observation and request identities. [`effects.py::box_in_bounds`](../standpoint/effects.py#L174)
- 1234–1931 [`Settlement`](../standpoint/coordinator.py#L1234) Defines delivery settlement, actor ownership, launch refusal evidence and close summaries. [`program.py::LaunchUnavailable`](../standpoint/program.py#L75)
- 1932–2642 [`_native_open_attempt`](../standpoint/coordinator.py#L1932) Runs owned launch and rollback, redacts launch diagnostics and prepares Browser action and observation adapters. [`protocol.py::remedy`](../standpoint/protocol.py#L711)
- 2643–3411 [`_SessionExecutor`](../standpoint/coordinator.py#L2643) Queues per-session work, owns session authorization and resumes or verifies pending requests. **Keep** Existing pending input keeps its original authority. [`program.py::ParentDeadline`](../standpoint/program.py#L40)
- 3412–3948 [`_program_insert_effect`](../standpoint/coordinator.py#L3412) Joins Program edit, save and independent raster readback and projects effects. **Keep** Only independent evidence can establish exact insertion or persistence. [`effects.py::verification_result`](../standpoint/effects.py#L133)
- 3949–4653 [`_program_clipboard_settlement`](../standpoint/coordinator.py#L3949) Checks clipboard effects and session opens. Issues a fresh lease and observation when a new connection resumes a kept session. [`effects.py::delivery_evidence`](../standpoint/effects.py#L74)
- 4654–5341 [`_observe_lens`](../standpoint/coordinator.py#L4654) Captures a frame-bound close-up, projects Program and Browser views and retains cursor and text scope. [`effects.py::box_in_bounds`](../standpoint/effects.py#L174)
- 5342–5960 [`SessionActor._current_observation`](../standpoint/coordinator.py#L5342) Checks view authority, admits proposals and routes observed coordinates, text and key input. **Keep** Refused stale targets send nothing. [`authority.rs::Job::run`](../src/authority.rs#L8961)
- 5961–6353 [`_rejoin_lease_admits`](../standpoint/coordinator.py#L5961) Recovers proposal delivery and closes session actors, and handles retained receiver verification. [`effects.py::delivery_evidence`](../standpoint/effects.py#L74)
- 6354–7011 [`_short_run_steps`](../standpoint/coordinator.py#L6354) Qualifies short-step Run budgets, probes native capabilities, admits a bound plan and publishes its optional successor. **Keep** A completed or released Run may publish only under the original reservation. [`ipc.rs::read_run_offer`](../src/ipc.rs#L1715)
- 7012–7639 [`_run_native`](../standpoint/coordinator.py#L7012) Joins native Run completion and replay, resolves choices, issues context and retires close-up grants. [`mcp.py::_observation_content`](../standpoint/mcp.py#L1387)
- 7640–8195 [`_project_run_routes`](../standpoint/coordinator.py#L7640) Projects Run routes, discovery and capabilities and tracks and revalidates in-flight actor requests. [`program.py::_dispatch_span`](../standpoint/program.py#L27)
- 8196–8419 [`_original_result`](../standpoint/coordinator.py#L8196) Recovers original MCP replies and revalidates the authority of replayed views.
- 8420–8931 [`_sole_session_context`](../standpoint/coordinator.py#L8420) Resolves a sole MCP session and drains its actor and transport on shutdown. **Keep** Ambiguous or foreign session authority cannot be inferred. [`mcp.py::_dispatch_bound_call`](../standpoint/mcp.py#L822)

### `standpoint/decision_source.py`

Defines the typed handoff for a planner decision and its provenance.

### `standpoint/discovery.py`

Projects installed Programs and Browser profiles with scoped pagination.

### `standpoint/effects.py`

Projects native acknowledgement and independently verified input effects into control replies.

### `standpoint/goal_readback.py`

Reads browser and editor goal evidence from the owned surface.

### `standpoint/mcp.py`

Serves MCP tool discovery and calls and renders bounded replies, timing and cancellation.

- 1–504 [`serve`](../standpoint/mcp.py#L57) Starts the MCP transport and defines request identity, dispatch cancellation and reply lifetime. [`control.py::stdio_lines`](../standpoint/control.py#L1816)
- 505–987 [`wait_for_response`](../standpoint/mcp.py#L505) Coordinates the writer, dispatches admitted calls, shapes exposed tool schemas and rejoins cancelled proposals. [`control.py::_reply`](../standpoint/control.py#L236)
- 988–1402 [`_run_wait_view`](../standpoint/mcp.py#L988) Returns short Run steps with live replies and encodes observation image and timing. **Keep** A reply may only publish observations whose grant survives the request. [`coordinator.py::_dispatch_run`](../standpoint/coordinator.py#L6765)

### `standpoint/mcp_aliases.py`

Issues and resolves connection-scoped aliases for IDs in MCP requests and replies.

### `standpoint/measurement.py`

Joins timing and identity evidence for movement, live rendering and independent readback.

- 1–386 [`digest`](../standpoint/measurement.py#L28) Defines evidence validation, artifact identity and timing witness parameters.
- 387–807 [`movement_join`](../standpoint/measurement.py#L387) Joins capture, transport, paint and readback and computes measured movement attribution.

### `standpoint/observation.py`

Projects native captures into MCP views, scoped targets, visual marks and input offers.

- 1–510 [`observation_lifetime`](../standpoint/observation.py#L65) Defines observation lifetime, compact targets and Browser tab, text and cursor offers. [`cli.py::_require_same_directory`](../standpoint/cli.py#L466)
- 511–1184 [`_join_ocr_blocks`](../standpoint/observation.py#L511) Joins OCR and marks, projects numbered and semantic targets and builds the public observation. **Keep** Projection must retain binding and extent of the source frame. [`vision.rs::label_crops`](../src/vision.rs#L1707)

### `standpoint/outcome.py`

Derives final editor goal evidence from verified proposal and persistence records.

### `standpoint/planner_adapter.py`

Loads planner adapters and validates their configuration and decision boundaries.

### `standpoint/program.py`

Adapts native owned Program sessions, semantic targets, edits and readback to control.

- 1–379 [`_dispatch_span`](../standpoint/program.py#L27) Sets Program deadlines, launch recovery, capture and private accessibility witness handling. [`computer_use.py::native_status`](../standpoint/computer_use.py#L240)
- 380–704 [`program_interaction`](../standpoint/program.py#L380) Projects the Program action reply, joins readback and dispatches semantic edits and gestures. **Keep** An unproved capture cannot authorize an edit. [`authority.rs::program_editable`](../src/authority.rs#L7166)

### `standpoint/protocol.py`

Loads public contracts and canonicalizes MCP requests, actions and effect bindings.

- 1–660 [`InvalidRequest`](../standpoint/protocol.py#L39) Resolves public schemas and checks Run fields, timing and proposal shapes. [`check_pins.py::digest`](../tools/check_pins.py#L22)
- 661–1280 [`validate`](../standpoint/protocol.py#L661) Validates and normalizes contracts, actions and operation arguments against authorized bindings. **Keep** Normalize before claiming or dispatching a request. [`control.py::RequestStore`](../standpoint/control.py#L252)

### `standpoint/runtime_identity.py`

Qualifies the installed wheel and its native runtime, ABI and revision identity.

### `standpoint/script.py`

Runs Python scripts that drive sessions over MCP by the names of their controls.

- 1–229 [`Refused`](../standpoint/script.py#L52) Starts a server for each session, reads its answers and turns refusals into one sentence. [`mcp.py::serve`](../standpoint/mcp.py#L57)
- 230–488 [`Session._send`](../standpoint/script.py#L230) Sends each act once, keeps its receipt and log line and finds controls by name or place. **Keep** Only an input that was proved unsent is sent again. [`coordinator.py::_dispatch_run`](../standpoint/coordinator.py#L6765)
- 489–614 [`_open`](../standpoint/script.py#L489) Opens, lists and joins sessions, runs the script and closes what it opened. [`cli.py::main`](../standpoint/cli.py#L3741)

### `standpoint/session.py`

Allocates native display, workspace, transport and session resources with private ownership.

### `standpoint/task_profiles.py`

Exposes the Product task profile definitions and lookup.

### `tools/check_pins.py`

Validates checked-in planner schema and pinned Product data.

### `tools/code_map.py`

Checks the source inventory and generates the maintenance map with live symbol coordinates.

### `tools/secret_scan.py`

Scans source or release artifacts for configured sensitive patterns.

### `tools/tool_map.py`

Compiles and checks the public operation map, Run schema and generated inventory.

- 1–357 [`unique_fields`](../tools/tool_map.py#L41) Reads the authored registry, expands variants and checks lane identity and supported operations.
- 358–712 [`run_capability_fixture`](../tools/tool_map.py#L358) Compares native capabilities, derives projections and validates the committed public inventory. [`coordinator.py::TransportCoordinator`](../standpoint/coordinator.py#L6679)

### `tools/viewer_labels.py`

Regenerates the viewer's text and icon coverage masks.
