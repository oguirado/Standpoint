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

- 1–502 [`SmokeError`](../.github/standpoint_smoke.py#L79) Validates inputs, tracks receipts and materializes the exact checkout for offline staging. **Keep** The wheel is built from the requested revision. [`tool_map.py::load_map_bytes`](../tools/tool_map.py#L168)
- 503–1067 [`retain_diagnostics`](../.github/standpoint_smoke.py#L503) Redacts logs, supervises child processes, installs the wheel and drives its MCP session and browser fixtures. [`release.py::main`](../install/linux/release.py#L1285)
- 1068–1586 [`browser_click_failure`](../.github/standpoint_smoke.py#L1068) Joins browser diagnostics, verifies editor saves and installed parity, and runs isolation and gate checks. [`tool_map.py::load_map_bytes`](../tools/tool_map.py#L168)

### `.github/workflows/release-x86_64.yml`

Stages, qualifies and promotes the exact x86_64 release revision.

### `.github/workflows/standpoint.yml`

Checks source projections and qualifies the installed Product on disposable pull request runners.

### `bindings/src/grounding.rs`

Converts Python and native grounding publications into pinned preparation and decision inputs.

### `bindings/src/lib.rs`

Exposes the native resident, discovery, session and Run interfaces to Python.

- 1–545 [`grounding`](../bindings/src/lib.rs#L1) Decodes native replies and exposes client calls, pending proposals and transport types. **Keep** The resident peer is pinned before an input-bearing connection is used. [`ipc.rs::checked_call`](../src/ipc.rs#L586)
- 546–1093 [`endpoint_frame`](../bindings/src/lib.rs#L546) Bridges endpoint frames, offers, proposal handles and held Run calls to Python. **Keep** A Run call retains its native peer and deadline. [`ipc.rs::read_run_offer`](../src/ipc.rs#L1799)
- 1094–1729 [`_native`](../bindings/src/lib.rs#L1094) Registers the extension and exercises native deadlines, render handoffs and Rust-backed Python compatibility. [`ipc.rs::RunCall::connect`](../src/ipc.rs#L2089)

### `contracts/wire.py`

Defines and checks the frame, observation, dispatch and settlement wire relationships.

### `install/linux/install.sh`

Bootstraps a local Standpoint installation from verified release artifacts.

### `install/linux/quick.sh`

Selects the supported published distribution and invokes the isolated local installer.

### `install/linux/release.py`

Stages and verifies release artifacts, provenance and promotion metadata.

- 1–666 [`row`](../install/linux/release.py#L36) Assembles wheel, resident and installer artifacts with platform metadata and digest rows. **Keep** Artifact metadata is derived from the exact binaries. [`wheel_backend.py::wheel_members`](../install/linux/wheel_backend.py#L339)
- 667–1339 [`api`](../install/linux/release.py#L667) Resolves release data, normalizes smoke evidence and verifies the staged archive before publication. [`standpoint_smoke.py::install`](../.github/standpoint_smoke.py#L580)

### `install/linux/wheel_backend.py`

Builds and validates the wheel, its native payload and the committed source inventory.

### `src/action.rs`

Normalizes native proposals and journals standalone input intent and terminal replies.

- 1–431 [`run_journal`](../src/action.rs#L19) Defines proposal identity, action fields, payload parsing and application-specific input names. **Keep** An action is admitted only after its bounded shape is validated. [`protocol.py::validate`](../standpoint/protocol.py#L619)
- 432–947 [`sendable`](../src/action.rs#L432) Qualifies key chords, points, exact text, holds and normalized visual gestures. [`run_journal.rs::spent_id`](../src/run_journal.rs#L614)
- 948–1407 [`admit`](../src/action.rs#L948) Recovers and appends the single-input journal and tests durable claims and terminal replay. **Keep** Intent precedes dispatch. [`authority.rs::Job::run`](../src/authority.rs#L8817)

### `src/atspi.rs`

Reads Program accessibility trees and validates editable, click and modal witnesses over AT-SPI.

- 1–548 [`DB`](../src/atspi.rs#L37) Defines bus interfaces, Program identity, editable snapshots and bounded access startup. [`authority.rs::child_deadline`](../src/authority.rs#L370)
- 549–1184 [`ProgramAccess::connect`](../src/atspi.rs#L549) Connects to the registered accessibility bus, reads controls and matches the focused receiver. [`authority.rs::timed`](../src/authority.rs#L156)
- 1185–1636 [`check_program_bus`](../src/atspi.rs#L1185) Checks bus and application ownership and follows editor and modal identity before reporting a receiver. [`authority.rs::child_deadline`](../src/authority.rs#L370)
- 1637–2314 [`chrome_role`](../src/atspi.rs#L1637) Classifies controls, avoids sensitive editables and bounds recursive accessibility traversal. [`run_ax.rs::pipelined`](../src/run_ax.rs#L398)
- 2315–2820 [`program_tree`](../src/atspi.rs#L2315) Projects Program nodes and readback and verifies edit and viewport joins against the issued target. **Keep** A stale owner or focus invalidates the editable. [`authority.rs::program_editable`](../src/authority.rs#L6940)
- 2821–3279 [`Registration`](../src/atspi.rs#L2821) Defines accessibility fixtures and the application, viewport and editable qualification contrasts. [`x11.rs::focus`](../src/x11.rs#L592)

### `src/authority.rs`

Owns native session bindings and qualifies physical input and independent effect evidence.

- 1–602 [`custody`](../src/authority.rs#L2) Sets admission and completion deadlines and authority-lock rules. **Keep** Reserve cleanup time inside the original request budget. [`run_reactor.rs::RunClock`](../src/run_reactor.rs#L23)
- 603–1273 [`Operation`](../src/authority.rs#L603) Defines native operations, launch inputs, profile and fixture readback, and frame projection. [`x11.rs::program_hit`](../src/x11.rs#L3479)
- 1274–1716 [`WatchedWindows`](../src/authority.rs#L1274) Enrolls Program windows and tracks the appearance, focus and origin of transient windows. **Keep** An unrelated window cannot take the Program's identity. [`x11.rs::program_transient`](../src/x11.rs#L624)
- 1717–2576 [`active`](../src/authority.rs#L1717) Defines drawable and binding state, watches capture and qualifies Program accessibility samples. **Keep** Geometry and control epochs identify the issued view. [`atspi.rs::program_tree`](../src/atspi.rs#L2315)
- 2577–3203 [`Binding::new`](../src/authority.rs#L2577) Constructs and refreshes the session binding, choosing screen or window capture and tracking Program place identity. **Keep** The capture surface is fixed when binding a session. [`x11.rs::screen_picture`](../src/x11.rs#L5994)
- 3204–4020 [`agent_kept`](../src/authority.rs#L3204) Checks custody, brings up owned windows and issues Browser observation, text and semantic input. **Keep** Input requires the original binding and a live Browser document. [`cdp.rs::owned_input`](../src/cdp.rs#L12533)
- 4021–4801 [`Binding::ours`](../src/authority.rs#L4021) Qualifies clipboard ownership, fixture readback, frame publication and the sampled Program and Browser surface. **Keep** Published pixels and geometry must describe the same frame. [`x11.rs::screen_picture`](../src/x11.rs#L5994)
- 4802–5383 [`dispatch_checked`](../src/authority.rs#L4802) Qualifies the issued frame, turns gestures into strokes and prepares clipboard, hold and hover evidence. **Keep** Check custody and receiver identity before attempting input. [`x11.rs::chord`](../src/x11.rs#L1507)
- 5384–5798 [`Binding::dispatch_checked::dispatch_grabbed`](../src/authority.rs#L5384) Rechecks the display and hit under the grab and prepares bounded pointer, text and key dispatch. **Keep** A stale hit cannot write the first input byte. [`x11.rs::give_keyboard`](../src/x11.rs#L6038)
- 5799–6396 [`Binding::dispatch_checked::rest_delivery`](../src/authority.rs#L5799) Dispatches pointer and keyboard input and joins device acknowledgements and readback before leaving the grab. [`x11.rs::inject`](../src/x11.rs#L1534)
- 6397–6807 [`Binding::dispatch_checked::aimed`](../src/authority.rs#L6397) Completes input delivery, handles consumed selections and records the acknowledgement before refreshing activation. [`x11.rs::owned_focus`](../src/x11.rs#L736)
- 6808–7528 [`program_window`](../src/authority.rs#L6808) Reads the current Program, manages the live service and opens Browser and fixture profiles. **Keep** A launch failure must return custody or retain its cleanup owner. [`environment.rs::Owned`](../src/environment.rs#L4293)
- 7529–8174 [`open_program`](../src/authority.rs#L7529) Opens a Program or attachment and routes native operations, including recovery and Run operations. **Keep** Bind only an attributable opening window. [`environment.rs::open_program_enrolled`](../src/environment.rs#L4814)
- 8175–8816 [`observation`](../src/authority.rs#L8175) Retrieves session views, returns lock credit, and hands over, closes or locates live sessions and proposal jobs. [`ipc.rs::result_room`](../src/ipc.rs#L322)
- 8817–9323 [`Job::run`](../src/authority.rs#L8817) Claims a proposal, selects the editor or visual executor, and records the terminal and settlement. **Keep** A failed terminal write revokes input authority. [`action.rs::admit`](../src/action.rs#L948)
- 9324–10149 [`BrowserPopupSample`](../src/authority.rs#L9324) Qualifies an observed Browser popup, tooltip and field before native input and sets up visual receiver checks. **Keep** An unproved popup cannot inherit the page receiver. [`cdp.rs::focused_popup_field`](../src/cdp.rs#L10536)
- 10150–10797 [`LISTS`](../src/authority.rs#L10150) Joins editable readback, identifies fresh receivers, and locates changed regions in the current capture. **Keep** A change must belong to the issued receiver. [`atspi.rs::program_tree`](../src/atspi.rs#L2315)
- 10798–11489 [`moved_by_itself`](../src/authority.rs#L10798) Tracks self-moving pixels and samples scoped Browser press paint, event timing and post-input wakeups. **Keep** Repeated ambient changes are independent of input. [`x11.rs::browser_surface`](../src/x11.rs#L5728)
- 11490–12145 [`canvas::execute`](../src/authority.rs#L11490) Runs test-only canvas timing and overlapping hover lanes with per-lane arming and cleanup. **Keep** The candidate remains fenced on an uncertain release. [`run_executor.rs::lane_dispatch`](../src/run_executor.rs#L1888)
- 12146–12888 [`ordered`](../src/authority.rs#L12146) Collects ordered marks and establishes the pre-press hover baseline and caret masks for raster input. **Keep** Hover-only paint cannot prove a press. [`ipc.rs::proposal_input`](../src/ipc.rs#L1337)
- 12889–13495 [`RasterHistory::published`](../src/authority.rs#L12889) Tracks the previous raster samples and seeks stable, attributable successor regions. [`frame.rs::extent`](../src/frame.rs#L11)
- 13496–14132 [`RasterHoverTail`](../src/authority.rs#L13496) Qualifies late hover, calculator readout, click footprint and Browser or Program raster proof. **Keep** A covered or changed receiver invalidates the proof. [`atspi.rs::contains`](../src/atspi.rs#L364)
- 14133–14589 [`raster_readback`](../src/authority.rs#L14133) Builds editable and pointer pre-input witnesses and converts the proposal into a native visual gesture. [`run_ax.rs::Target::from`](../src/run_ax.rs#L157)
- 14590–14857 [`Visual::execute_grounded::semantic_receiver`](../src/authority.rs#L14590) Resolves an issued semantic or raster receiver, sends the input and starts post-ACK window and activation joins. **Keep** A valid delivery acknowledgement does not prove an effect.
- 14858–15373 [`Visual::execute_grounded::settle`](../src/authority.rs#L14858) Polls fresh observations for popup, download, navigation and Program readback effects against the input baseline. **Keep** An unrelated window or event cannot settle the action. [`x11.rs::browser_surface`](../src/x11.rs#L5728)
- 15374–15859 [`Visual::execute_grounded::press_proved`](../src/authority.rs#L15374) Combines close Browser paint and control readback and records terminal evidence. **Keep** Keep delivery and effect evidence separate. [`x11.rs::covers`](../src/x11.rs#L5668)
- 15860–16333 [`tests`](../src/authority.rs#L15860) Defines test interposition and fixtures for the resident input and replay paths. [`x11.rs::witness_with`](../src/x11.rs#L520)
- 16334–17013 [`grounding::Observation`](../src/authority.rs#L16334) Defines grounding input and publication identity, retained frame targets and validation. **Keep** Decisions bind to the issued observation. [`frame.rs::extent`](../src/frame.rs#L11)
- 17014–17769 [`Inventory`](../src/authority.rs#L17014) Renders grounded targets and semantic choices, checks output boundaries and prepares the observation digest. [`frame.rs::digest`](../src/frame.rs#L8)
- 17770–18355 [`object`](../src/authority.rs#L17770) Parses and bounds structured values and handles prompt privacy and encoding utilities.
- 18356–18640 [`L_BASE`](../src/authority.rs#L18356) Implements rendering size limits, base64 and terminal text composition helpers.

### `src/bin/standpoint-host.rs`

Starts the resident host and supplies its process, socket and trace entry points.

### `src/bin/standpoint-install.rs`

Installs and removes versioned Standpoint distributions from verified local release artifacts.

- 1–531 [`RELEASE`](../src/bin/standpoint-install.rs#L29) Defines release and receipt identity, paths, lock handling and input verification before staging.
- 532–1353 [`verify_artifacts`](../src/bin/standpoint-install.rs#L532) Verifies release members, wheel inventory and launcher ownership and opens a verified installation root. **Keep** A file replacement invalidates the opened artifact identity.
- 1354–2035 [`check_python_for`](../src/bin/standpoint-install.rs#L1354) Qualifies the pinned interpreter, creates the offline environment and verifies the installed wheel RECORD.
- 2036–2725 [`install`](../src/bin/standpoint-install.rs#L2036) Publishes a versioned generation, reopens it for reuse and manages uninstall and rollback. **Keep** All published generations are tied to their receipts.
- 2726–3489 [`main`](../src/bin/standpoint-install.rs#L2726) Exercises interpreter, dependency, installed inventory and generation validation.

### `src/bin/standpoint-viewer.rs`

Displays live session frames and transfers human input custody over the native viewer connection.

- 1–935 [`BAR`](../src/bin/standpoint-viewer.rs#L44) Defines display controls, viewer configuration and endpoint startup, and validates frame geometry and paint. [`frame.rs::normalize`](../src/frame.rs#L87)
- 936–1840 [`Surface`](../src/bin/standpoint-viewer.rs#L936) Renders the live frame and toolbar, receives updates and tracks viewer input state. [`x11.rs::grabbed`](../src/x11.rs#L1271)
- 1841–2531 [`answered`](../src/bin/standpoint-viewer.rs#L1841) Joins dispatched input acknowledgement, refreshes the live picture and manages viewer custody on reconnect. **Keep** Input must use the picture shown to the viewer. [`ipc.rs::endpoint_dispatch`](../src/ipc.rs#L3070)
- 2532–3116 [`EndpointForm`](../src/bin/standpoint-viewer.rs#L2532) Collects endpoint configuration and runs the viewer and its persistent custody keeper. [`ipc.rs::endpoint_call`](../src/ipc.rs#L638)

### `src/cdp.rs`

Owns Chrome transport, document grounding, native UI checks and Browser input effect verification.

- 1–679 [`OWNED_READY_ROOM`](../src/cdp.rs#L36) Connects to Chrome, parses pipe replies and registers an owned tab and command scope. [`authority.rs::timed`](../src/authority.rs#L156)
- 680–1286 [`DOWNLOAD_ROOM`](../src/cdp.rs#L680) Tracks file-download identity, cancellation, path and byte-limit evidence. **Keep** Only downloads attributable to this input can settle it.
- 1287–1927 [`ClientChain`](../src/cdp.rs#L1287) Joins document lifecycle, request and canvas activity to the owned tab and starts CDP port framing. [`frame.rs::digest`](../src/frame.rs#L8)
- 1928–2494 [`full_ax_tree`](../src/cdp.rs#L1928) Requests accessibility and DOM snapshots, executes scoped RPC and routes modal and document events.
- 2495–3179 [`write_pipe_requests`](../src/cdp.rs#L2495) Writes and drains ordered CDP messages and captures a stable root-document snapshot. **Keep** An unrelated reply cannot acknowledge the input. [`authority.rs::timed`](../src/authority.rs#L156)
- 3180–3640 [`LocalDocument::open`](../src/cdp.rs#L3180) Qualifies bounded local files, scope identity, hold coordinates and field or option witness types.
- 3641–4505 [`FIELD_UNITS`](../src/cdp.rs#L3641) Projects editable, select, range and button witnesses and qualifies Browser control effects. [`x11.rs::browser_tooltips`](../src/x11.rs#L5789)
- 4506–4776 [`TypingContext`](../src/cdp.rs#L4506) Checks Browser text and Chrome clipboard receivers, including the bounded clipboard selection read. [`cdp.rs::browser_clipboard_text`](../src/cdp.rs#L4695)
- 4777–5134 [`guard_owned`](../src/cdp.rs#L4777) Checks the owned datalist, text receiver and tooltip before writing Browser input. **Keep** A popup may own the keyboard even when the page field still has focus. [`x11.rs::require_browser_page`](../src/x11.rs#L5847)
- 5135–5913 [`FeedbackRegion::for_field`](../src/cdp.rs#L5135) Captures and tests local paint, scoped press evidence and canvas changes with coordinate provenance. [`x11.rs::captured_region`](../src/x11.rs#L956)
- 5914–6605 [`readback`](../src/cdp.rs#L5914) Reads the Browser control or page scroll after X input and sets up ProfilePort navigation and input state.
- 6606–7252 [`command_line`](../src/cdp.rs#L6606) Starts owned Chrome, checks renderer arguments, captures the ready root document and arms downloads. [`authority.rs::open_owned_browser`](../src/authority.rs#L7311)
- 7253–7863 [`join_download`](../src/cdp.rs#L7253) Joins attributed download events, checks owned dialogs and holds the document until first paint.
- 7864–8567 [`join_identity`](../src/cdp.rs#L7864) Checks root document identity independently from inner frames and owns tab navigation and shortcut evidence. [`x11.rs::browser_surface`](../src/x11.rs#L5728)
- 8568–9102 [`owned_viewport`](../src/cdp.rs#L8568) Maps the Chrome viewport, rebinds eligible controls and projects editable fields with document identity. [`ipc.rs::result_room`](../src/ipc.rs#L322)
- 9103–10011 [`scoped_field`](../src/cdp.rs#L9103) Qualifies the same control and hit before hover and collects its post-hover state.
- 10012–10535 [`control_details`](../src/cdp.rs#L10012) Reads rendered control state and options and dispatches single-select and range steps with readback. **Keep** Selected value and relevant events must belong to the issued control. [`authority.rs::authority_live`](../src/authority.rs#L356)
- 10536–11138 [`focused_popup_field`](../src/cdp.rs#L10536) Binds a popup to its owning field and stages exact insertion with guarded readback and frame exclusions. [`authority.rs::before_browser_click_document_recheck`](../src/authority.rs#L390)
- 11139–12030 [`prepare_raster_readback`](../src/cdp.rs#L11139) Qualifies Browser raster input, local scroll and paint evidence and the issued editable or control. [`authority.rs::execute_grounded`](../src/authority.rs#L14359)
- 12031–12532 [`prove_raster_readback`](../src/cdp.rs#L12031) Combines raster witnesses, clipboard transfer, key readback and editable Run steps. [`action.rs::valid_visual_text`](../src/action.rs#L278)
- 12533–13231 [`owned_input`](../src/cdp.rs#L12533) Routes Browser actions, rechecks tooltip parking and requires the input acknowledgement. **Keep** The receiver is checked again after parking the pointer. [`authority.rs::browser_input_checked`](../src/authority.rs#L3656)
- 13232–13620 [`handled_submit`](../src/cdp.rs#L13232) Joins trusted handled submit and navigation and projects the post-input root document. **Keep** Navigation settlement requires the matching owned document. [`ipc.rs::result_room`](../src/ipc.rs#L322)
- 13621–14513 [`ProfilePort::project`](../src/cdp.rs#L13621) Projects safe visible controls, text and element geometry and records unsupported or sensitive pieces. [`frame.rs::digest`](../src/frame.rs#L8)
- 14514–14960 [`storage_key`](../src/cdp.rs#L14514) Checks Browser storage and linked tab ownership and binds linked keyboard and text operations to the active node. [`x11.rs::witness`](../src/x11.rs#L510)
- 14961–15644 [`preference_reload`](../src/cdp.rs#L14961) Requalifies Browser profile state and samples passive hover canaries without spending an input grant.
- 15645–16262 [`h1::Inspection::sample`](../src/cdp.rs#L15645) Samples passive hover evidence and begins the bounded page-wait machinery.
- 16263–16785 [`begin_wait`](../src/cdp.rs#L16263) Pins the matched page container and its baseline, joins new stable text and cuts safe rendered text pages. **Keep** A redraw of the same match is old evidence. [`run_executor.rs::arm_page`](../src/run_executor.rs#L4301)
- 16786–17540 [`Latch`](../src/cdp.rs#L16786) Implements passive click confirmation and its hover, target and acknowledgement probes.
- 17541–18043 [`golden`](../src/cdp.rs#L17541) Exercises Browser projection, privacy and trace tests and defines linked-tab selection readback. [`ipc.rs::result_room`](../src/ipc.rs#L322)

### `src/custody.rs`

Serializes native input custody, release, transfer and witness reconciliation.

- 1–603 [`Input`](../src/custody.rs#L7) Defines control holders, native input reservations and acquired deadlines and fences. **Keep** Only the current holder can reserve input. [`x11.rs::witness_with`](../src/x11.rs#L520)
- 604–1146 [`Selection`](../src/custody.rs#L604) Projects the lease and binding pin and reconciles handoff, replay and uncertain delivery. [`x11.rs::transient`](../src/x11.rs#L628)

### `src/effect.rs`

Qualifies effect evidence and records the frame identity needed for settlement.

### `src/environment.rs`

Launches and owns private displays, Programs, Browsers and supporting process groups through cleanup.

- 1–446 [`SYSTEM_BIN`](../src/environment.rs#L45) Discovers installed programs and browsers and qualifies launch references and argv. [`authority.rs::timed`](../src/authority.rs#L156)
- 447–880 [`ProgramExecutable`](../src/environment.rs#L447) Resolves the executable image, bounds startup and verifies the private launch inputs. **Keep** The executable and process start identity stay joined. [`profile.rs::chrome_dependency`](../src/profile.rs#L1346)
- 881–1574 [`SerialChild`](../src/environment.rs#L881) Starts managed subprocesses, pins group leaders and waits for process exit and cleanup evidence. [`x11.rs::witness`](../src/x11.rs#L510)
- 1575–2195 [`GroupTermGrace`](../src/environment.rs#L1575) Tracks group and escapee identity, bounded termination, display reservations and survivor evidence. [`x11.rs::witness`](../src/x11.rs#L510)
- 2196–2896 [`check_display_running`](../src/environment.rs#L2196) Qualifies private X displays, starts Xvfb and manages working directories, sockets and launcher files. **Keep** A display with an existing owner cannot be reused. [`x11.rs::cookie`](../src/x11.rs#L381)
- 2897–3652 [`rollback_private_directory`](../src/environment.rs#L2897) Rolls back private roots and sockets and publishes the session accessibility and environment setup. [`profile.rs::drain_directory`](../src/profile.rs#L801)
- 3653–4292 [`program_env`](../src/environment.rs#L3653) Constructs Program process environments, tracks adoptees and qualifies display and input readiness. [`ipc.rs::connect_local`](../src/ipc.rs#L73)
- 4293–4838 [`Owned`](../src/environment.rs#L4293) Carries ownership of the display, profile and groups, and launches new or persistent Browsers. **Keep** Custody remains with the owning object until cleanup is proved. [`profile.rs::PersistentOwner`](../src/profile.rs#L2272)
- 4839–5380 [`open_program`](../src/environment.rs#L4839) Opens a Program inside private display custody and verifies its opening window and accessibility route. **Keep** A failed open retains enough ownership to roll back. [`authority.rs::open_program`](../src/authority.rs#L7529)
- 5381–6068 [`close_instance`](../src/environment.rs#L5381) Retains escaped helpers, finalizes display state and opens sessions on qualified Browser profiles. [`profile.rs::track_staging`](../src/profile.rs#L3210)
- 6069–6701 [`retire_failed_proxy`](../src/environment.rs#L6069) Reaps proxy and secret-service groups, records removal and finishes or retries owned close. **Keep** A pending rollback retains its resource claims. [`profile.rs::NativeMarkers::witnessed_persistent`](../src/profile.rs#L1482)
- 6702–7337 [`work_at`](../src/environment.rs#L6702) Tests startup deadlines, private paths, bus rollback and occupied private display probes. [`authority.rs::with_open_budget`](../src/authority.rs#L277)
- 7338–7848 [`mu18_pinned_open_excludes_foreign_primaries`](../src/environment.rs#L7338) Tests Program launch enrollment, failure recovery and private subprocess handling. [`x11.rs::client_pid`](../src/x11.rs#L482)
- 7849–8576 [`lerr1_stderr_redacts_compound_token_values`](../src/environment.rs#L7849) Tests launch diagnostic redaction, Browser close deadlines and unproved cleanup. [`profile.rs::browser_identity`](../src/profile.rs#L1361)

### `src/frame.rs`

Validates captured RGB extents and supplies frame geometry and digest helpers.

### `src/ipc.rs`

Implements authenticated native client exchanges and the resident command, Run and endpoint loops.

- 1–585 [`HEADER`](../src/ipc.rs#L53) Defines socket framing, deadline setup and identity checks before the initial connection. [`x11.rs::local_display`](../src/x11.rs#L133)
- 586–1226 [`checked_call`](../src/ipc.rs#L586) Authenticates the resident reply and routes endpoint, view, action and descriptor exchanges. **Keep** A peer change invalidates the response. [`lib.rs::verify_peer`](../bindings/src/lib.rs#L593)
- 1227–1798 [`RunCommand`](../src/ipc.rs#L1227) Defines the bounded Run channel, client admission ticket, cancellation and scoped response parsing. [`authority.rs::native_timing`](../src/authority.rs#L178)
- 1799–2377 [`read_run_offer`](../src/ipc.rs#L1799) Reads the pinned offer, serves native Run commands and admits serial Runs. **Keep** The offer derives from the exact policy and executable identity. [`run_protocol.rs::admit`](../src/run_protocol.rs#L1076)
- 2378–3025 [`serial_read_step`](../src/ipc.rs#L2378) Reads and records serial step evidence, reserves prepared sessions and handles endpoint identity. [`run_reactor.rs::RunClock`](../src/run_reactor.rs#L23)
- 3026–3441 [`close_epoch`](../src/ipc.rs#L3026) Closes sessions and routes endpoint proposals, pinned rejoin and authenticated open and request replies. [`authority.rs::timed`](../src/authority.rs#L156)
- 3442–4257 [`handle_queued`](../src/ipc.rs#L3442) Resolves queued commands, ordinary session opens and resident wake/drain work. [`authority.rs::with_open_budget`](../src/authority.rs#L277)
- 4258–4974 [`Worker`](../src/ipc.rs#L4258) Runs the resident connection workers and dispatches input requests and fault replies. **Keep** Peer authentication precedes input dispatch. [`authority.rs::Service::request`](../src/authority.rs#L7819)
- 4975–5529 [`events`](../src/ipc.rs#L4975) Collects bounded trace and drain reports and tests native socket and input contracts.

### `src/lib.rs`

Defines engine modules, wire faults, deadline budgets and shared calibration.

- 1–601 [`action`](../src/lib.rs#L1) Exports engine surfaces and defines wire faults, calibration and budget policy.
- 602–1227 [`connect_deadline`](../src/lib.rs#L602) Projects deadline windows, budget normalization and host calibration tests. **Keep** Child windows cannot extend a parent deadline. [`frame.rs::extent`](../src/frame.rs#L11)

### `src/profile.rs`

Discovers and leases managed Chrome profiles and verifies launchers, private stores and profile copies.

- 1–460 [`CHROME_ROOT`](../src/profile.rs#L34) Defines Chrome roots, candidate metadata and bounded profile copy qualification. [`environment.rs::startup_span`](../src/environment.rs#L195)
- 461–1096 [`transfer`](../src/profile.rs#L461) Transfers validated profile files and checks store layouts, ownership and root identity. [`authority.rs::open_cleanup_end`](../src/authority.rs#L335)
- 1097–1717 [`private_child`](../src/profile.rs#L1097) Manages disposable managed-run roots, leases, stale clone cleanup and profile candidate custody. [`authority.rs::open_deadline`](../src/authority.rs#L301)
- 1718–2271 [`same_profile`](../src/profile.rs#L1718) Rechecks source profile identity, assembles clone launch state and decides the eligible fresh renderer. [`environment.rs::profile_clients`](../src/environment.rs#L1280)
- 2272–2819 [`PersistentOwner`](../src/profile.rs#L2272) Owns stable profile lease, Chrome locks and persistent-run lifecycle. **Keep** A live or foreign Chrome lock cannot be recovered as stale. [`environment.rs::Owned`](../src/environment.rs#L4293)
- 2820–3388 [`system_bins`](../src/profile.rs#L2820) Discovers audited launchers, package paths, profiles and installed desktop entries. [`environment.rs::effective_dependencies`](../src/environment.rs#L672)
- 3389–3979 [`chrome_wrapper_refuses_a_substitute_with_the_same_exec_line`](../src/profile.rs#L3389) Exercises executable substitution, orphan profiles, permissions and profile recovery. [`cdp.rs::ProfilePort::pipe`](../src/cdp.rs#L6462)

### `src/provider.rs`

Defines native planner decision and response boundaries.

### `src/run_ax.rs`

Qualifies native AT-SPI readback and chooser evidence for Program Runs.

- 1–562 [`Bounds`](../src/run_ax.rs#L49) Defines AT-SPI witnesses, bus claims and a bounded run reader.
- 563–1202 [`Session::subscribe`](../src/run_ax.rs#L563) Subscribes to the private accessibility bus and inspects application identity, focus and control properties.
- 1203–1698 [`check_walk`](../src/run_ax.rs#L1203) Bounds chooser and editable traversal and reads exact text, target identity and save evidence. **Keep** Readback must follow the issued receiver. [`run_grounding.rs::read_ax`](../src/run_grounding.rs#L2344)

### `src/run_executor.rs`

Executes bounded Run steps and publishes independently verified prefixes and state.

- 1–645 [`Published`](../src/run_executor.rs#L34) Owns Run admission, claims and scheduling and separates the report from step and timing evidence. **Keep** A replayed Run body cannot dispatch again. [`run_journal.rs::RunScope`](../src/run_journal.rs#L34)
- 646–1314 [`GuiExecutor`](../src/run_executor.rs#L646) Prepares qualified Browser, Program and raster steps, with the early-press rule and position checks. [`action.rs::valid_id`](../src/action.rs#L817)
- 1315–1887 [`admit`](../src/run_executor.rs#L1315) Qualifies test-only overlaps, handoffs and step windows and schedules main-lane work. [`run_protocol.rs::admit`](../src/run_protocol.rs#L1076)
- 1888–2500 [`lane_dispatch`](../src/run_executor.rs#L1888) Dispatches staged lane steps and reports attributed success, loss or refusal to the journal.
- 2501–3324 [`seal_written`](../src/run_executor.rs#L2501) Seals an admitted terminal and publishes the successor, and runs serial and verification lanes. **Keep** Publication requires a live reservation. [`run_journal.rs::step_with_next`](../src/run_journal.rs#L1005)
- 3325–3839 [`deliver`](../src/run_executor.rs#L3325) Sends requested Browser delivery, arms page waits and rebinds text and editable target evidence. **Keep** Acknowledgement alone cannot extend the verified prefix. [`cdp.rs::owned_input`](../src/cdp.rs#L12533)
- 3840–4467 [`enter`](../src/run_executor.rs#L3840) Holds pre-send probe and rest evidence and evaluates page and visible-region assertions. [`x11.rs::captured_region`](../src/x11.rs#L956)
- 4468–5019 [`Visible::verify`](../src/run_executor.rs#L4468) Verifies visible state and semantic Program or Browser input using fresh, attributable evidence. [`x11.rs::covers`](../src/x11.rs#L5668)
- 5020–5609 [`BrowserPress`](../src/run_executor.rs#L5020) Joins Browser press, navigation and paint evidence and reports failed and ambiguous effects. [`x11.rs::browser_surface`](../src/x11.rs#L5728)
- 5610–6112 [`ControlProbe`](../src/run_executor.rs#L5610) Defines probe contracts and test-only reviewed standing triggers, limits and revocation tests. [`frame.rs::digest`](../src/frame.rs#L8)

### `src/run_grounding.rs`

Binds Run locators to the current Program or Browser frame and checks observable effects.

- 1–608 [`Pixel`](../src/run_grounding.rs#L17) Samples display pixels and patch geometry, and resolves a bounded visual template relative to the issued frame. [`x11.rs::program_hit`](../src/x11.rs#L3479)
- 609–1163 [`VisualGuard`](../src/run_grounding.rs#L609) Prepares click paint and Browser region checks with hover and coverage qualification. [`x11.rs::covers`](../src/x11.rs#L5668)
- 1164–1752 [`Grounding`](../src/run_grounding.rs#L1164) Retains Run frame identity, rechecks issued locators and updates successor grounding. **Keep** Never reuse a prior receiver after the current view changes. [`authority.rs::ground_publication`](../src/authority.rs#L4215)
- 1753–2325 [`reground`](../src/run_grounding.rs#L1753) Dispatches raster and overlapped actions and transitions from frame to semantic AX evidence.
- 2326–2952 [`current_rows`](../src/run_grounding.rs#L2326) Resolves current AX candidates, checks editable selection and qualifies textual and other semantic effects. [`x11.rs::browser_surface`](../src/x11.rs#L5728)

### `src/run_journal.rs`

Persists bounded Run identity, intents, receipts and the durable verified prefix.

- 1–475 [`RunScope`](../src/run_journal.rs#L34) Defines run claims and journal state and recovers retained records. [`authority.rs::timed`](../src/authority.rs#L156)
- 476–1004 [`Segment::recover`](../src/run_journal.rs#L476) Recovers durable segments and appends serialized records, binding replay and predecessor state. **Keep** An in-flight intent does not constitute a terminal receipt. [`run_protocol.rs::admit`](../src/run_protocol.rs#L1076)
- 1005–1577 [`step_with_next`](../src/run_journal.rs#L1005) Records step intent and result, checks prefix and successor consistency and seals the terminal. **Keep** Unproved delivery cannot advance the verified prefix. [`run_protocol.rs::goes_on`](../src/run_protocol.rs#L1262)

### `src/run_protocol.rs`

Defines native Run requests, locators, admissions, completion and wire receipts.

- 1–477 [`skills`](../src/run_protocol.rs#L16) Defines Run limits, request fields, actions and route-qualified locators.
- 478–1075 [`Predicate`](../src/run_protocol.rs#L478) Binds wait predicates, expectations and validation to the declared action and time window.
- 1076–1620 [`admit`](../src/run_protocol.rs#L1076) Qualifies initial claim, emits per-step receipts and verifies termination and retained prefix. **Keep** Receipt progression requires proof or explicit delivery continuation. [`action.rs::mono_ns`](../src/action.rs#L551)

### `src/run_reactor.rs`

Coordinates Run reservations, cancellation, transport lifetimes and identity before input.

- 1–429 [`RunClock`](../src/run_reactor.rs#L23) Defines budget boundaries, owner queue, steps, handoff and request cancellation. [`ipc.rs::serial_clock`](../src/ipc.rs#L2367)
- 430–874 [`Transport`](../src/run_reactor.rs#L430) Prepares input and checks request topology, credit and deadlines before the first byte. **Keep** An expired or displaced reservation sends nothing.

### `src/run_serial.rs`

Runs scoped serial operations against prepared guests and joins input to nonce-bound proof.

- 1–413 [`IDENTITY`](../src/run_serial.rs#L44) Defines guest and console policy, prepared serial identity and bounded commands.
- 414–913 [`ConsoleState`](../src/run_serial.rs#L414) Parses and bounds console output and joins nonce, input and retained guest evidence. [`ipc.rs::serial_read_step`](../src/ipc.rs#L2378)
- 914–1408 [`wake`](../src/run_serial.rs#L914) Wakes or drains serial operations and confirms guest poweroff and recovery. **Keep** A proof from a different serial nonce cannot settle the action.

### `src/run_skills.rs`

Qualifies reviewed Run skill records, signatures and evidence for the native executor.

### `src/vision.rs`

Builds crop, OCR and visual-mark evidence from the captured raster.

- 1–582 [`BoxPx`](../src/vision.rs#L27) Defines raster geometry, text marks and candidate filtering for the captured image.
- 583–1109 [`LabelBatchStage`](../src/vision.rs#L583) Stages OCR crop encoding, bounded subprocess work and readback and parses candidate labels. [`frame.rs::digest`](../src/frame.rs#L8)
- 1110–1706 [`ocr_bounded`](../src/vision.rs#L1110) Qualifies dictionary and image identity for cached full-frame OCR and crop reuse. **Keep** Cache hits require the same pixels, extent and scale.
- 1707–2358 [`label_crops`](../src/vision.rs#L1707) Projects bounded crop labels and reads reusable OCR evidence and cache contrasts. **Keep** Only the retained crop can supply a mark label. [`observation.py::_label_retained_marks`](../standpoint/observation.py#L536)

### `src/vm.rs`

Binds prepared native VM registries and viewers to guest identity and effect readback.

- 1–450 [`run_serial`](../src/vm.rs#L26) Defines VM registration and backend identity and validates the VM viewer protocol. [`ipc.rs::endpoint`](../src/ipc.rs#L124)
- 451–1000 [`Viewer::prepare`](../src/vm.rs#L451) Checks the guest viewer connection, dispatches acknowledged input and inspects endpoints. [`ipc.rs::connect_local`](../src/ipc.rs#L73)
- 1001–1399 [`Store`](../src/vm.rs#L1001) Reads, publishes and retires protected native endpoint registrations and their leases. [`ipc.rs::result_room`](../src/ipc.rs#L322)
- 1400–1999 [`endpoint::ViewerRuntime::read`](../src/vm.rs#L1400) Pins the viewer runtime and prepared launcher, and opens and tears down its process. **Keep** An unproved runtime cannot provide guest effect evidence. [`x11.rs::cookie`](../src/x11.rs#L381)

### `src/x11.rs`

Captures X11 windows and delivers display input with geometry, receiver and acknowledgement checks.

- 1–640 [`X`](../src/x11.rs#L40) Opens timed display connections and qualifies window, process and screen identifiers. [`ipc.rs::connect_local`](../src/ipc.rs#L73)
- 641–1258 [`window_type`](../src/x11.rs#L641) Classifies windows, origin and ownership and inspects drawable and pointer geometry. [`frame.rs::normalize`](../src/frame.rs#L87)
- 1259–2005 [`ServerGrab::release`](../src/x11.rs#L1259) Manages server-grab lifetime, focus and input idleness, frame capture and low-level keyboard operations. [`action.rs::valid_text`](../src/action.rs#L270)
- 2006–2565 [`canvas`](../src/x11.rs#L2006) Implements test-only raw X11 canvas motion and staged acknowledgement fixtures.
- 2566–3229 [`canvas::Canvas::press`](../src/x11.rs#L2566) Runs canvas press and release measurements and begins the resting-pointer protocol.
- 3230–3885 [`rest::Rest::seal`](../src/x11.rs#L3230) Seals resting-pointer evidence and defines guarded keyboard, pointer, move and drag delivery. [`authority.rs::require_child_room`](../src/authority.rs#L399)
- 3886–4456 [`drag_browser`](../src/x11.rs#L3886) Dispatches Browser drags and held keys or buttons and releases remaining input on a backstop. **Keep** All held members must release after a failed or canceled sequence. [`authority.rs::retry_poll`](../src/authority.rs#L9026)
- 4457–5147 [`Selection::check`](../src/x11.rs#L4457) Checks selection ownership and bounded transfer, then defines XTEST reply and event evidence. [`authority.rs::retry_poll`](../src/authority.rs#L9026)
- 5148–5727 [`InputRecord`](../src/x11.rs#L5148) Records X11 delivery and acknowledgement, and prepares Browser surface and popup witnesses.
- 5728–6399 [`browser_surface`](../src/x11.rs#L5728) Classifies Browser popups and tooltip coverage, composes the Program screen and assigns keyboard focus. **Keep** A window outside the binding cannot receive input. [`authority.rs::dispatch_checked`](../src/authority.rs#L4802)

### `standpoint/__init__.py`

Declares the Standpoint Python package.

### `standpoint/__main__.py`

Routes Python module execution into the CLI.

### `standpoint/cli.py`

Runs the public Standpoint commands and allocates native sessions, transports and viewers.

- 1–596 [`_UnsafeDirectoryAncestor`](../standpoint/cli.py#L76) Defines CLI parsing, launch and outcome handling, and safe private path validation. [`session.py::private_directory`](../standpoint/session.py#L79)
- 597–1235 [`_Cancellation.check`](../standpoint/cli.py#L597) Tracks cancellation and process exit and prepares resident, endpoint and display setup. [`session.py::json_bytes`](../standpoint/session.py#L40)
- 1236–1891 [`_stop_viewer`](../standpoint/cli.py#L1236) Tears down viewer and display resources, and handles live session discovery, viewer control and handoff. [`session.py::_display_paths`](../standpoint/session.py#L112)
- 1892–2527 [`_attached_registration`](../standpoint/cli.py#L1892) Registers native attached sessions, projects native replies and starts the internal task runner. [`control.py::decode_message`](../standpoint/control.py#L1852)
- 2528–3063 [`RunRetired`](../standpoint/cli.py#L2528) Runs attached work and defines display surfaces and private control and endpoint transports. [`outcome.py::fixture_identity`](../standpoint/outcome.py#L18)
- 3064–3684 [`_check_transport_owner`](../standpoint/cli.py#L3064) Checks the resident journal and socket ownership and recovers stale transport state. **Keep** A live or uncertain claimant keeps the endpoint. [`control.py::RequestStore`](../standpoint/control.py#L251)
- 3685–4356 [`_PreparedVmAllocation`](../standpoint/cli.py#L3685) Allocates prepared VM, Browser and Program actors and serves the public CLI and MCP lifecycle. [`program.py::ProgramActionRefused`](../standpoint/program.py#L80)

### `standpoint/computer_use.py`

Drives the recorded editor and optional internal planner through the native proposal protocol.

- 1–611 [`ComputerUseError`](../standpoint/computer_use.py#L52) Loads the native adapter, validates evidence and prepares planner and exchange inputs. [`runtime_identity.py::check_native_runtime`](../standpoint/runtime_identity.py#L203)
- 612–1236 [`_prepare_external`](../standpoint/computer_use.py#L612) Prepares planner state and drives task decisions, native effects, terminal verification and replay. **Keep** A proposal is bound to the exact observation and planner scope. [`outcome.py::editor_evidence`](../standpoint/outcome.py#L51)

### `standpoint/control.py`

Normalizes and authorizes public control operations and durably tracks their claims and replies.

- 1–554 [`LaneIdentity`](../standpoint/control.py#L63) Defines outcomes, host calibration, canonical request identity and transactional claim storage. [`protocol.py::InvalidRequest`](../standpoint/protocol.py#L40)
- 555–1118 [`_refused_view`](../standpoint/control.py#L555) Checks view contexts, public remedies, operation binding and dispatch windows. [`observation.py::observation_remaining_ns`](../standpoint/observation.py#L68)
- 1119–1669 [`BoundControl._replay_observation`](../standpoint/control.py#L1119) Revalidates retained replies and tracks resident custody, lease and session launch outcomes. **Keep** A replayed reply does not mint a detached view. [`computer_use.py::native_status`](../standpoint/computer_use.py#L240)
- 1670–2190 [`_observe_fenced`](../standpoint/control.py#L1670) Publishes a current observation, checks proposal authority and starts resident lifecycle routing. [`protocol.py::remedy`](../standpoint/protocol.py#L677)
- 2191–2855 [`_program_open_pending`](../standpoint/control.py#L2191) Coordinates resident open and activation, outstanding proposals and session cleanup. **Keep** An uncertain input retains the corresponding custody fence. [`computer_use.py::describe_native_frame`](../standpoint/computer_use.py#L434)

### `standpoint/coordinator.py`

Owns direct-session actors, observation grants, action delivery and MCP reply projection.

- 1–476 [`_caret_content_sha256`](../standpoint/coordinator.py#L149) Defines reply and request conventions and shared input and delivery projection.
- 477–633 [`_FacadeRegistry.from_mcp`](../standpoint/coordinator.py#L477) Applies MCP schemas and validates close-up proposal geometry against the issued context. **Keep** A close-up grant cannot widen the authorized input region. [`protocol.py::OperationRegistry`](../standpoint/protocol.py#L1094)
- 634–1217 [`_hover_reshaped`](../standpoint/coordinator.py#L634) Joins click, hover and caret evidence and records observation and request identities. [`effects.py::box_in_bounds`](../standpoint/effects.py#L190)
- 1218–1813 [`Settlement`](../standpoint/coordinator.py#L1218) Defines delivery settlement, actor ownership, launch refusal evidence and close summaries. [`program.py::LaunchUnavailable`](../standpoint/program.py#L74)
- 1814–2487 [`_native_open_attempt`](../standpoint/coordinator.py#L1814) Runs owned launch and rollback, redacts launch diagnostics and prepares Browser action and observation adapters. [`protocol.py::remedy`](../standpoint/protocol.py#L677)
- 2488–3204 [`_SessionExecutor`](../standpoint/coordinator.py#L2488) Queues per-session work, owns session authorization and resumes or verifies pending requests. **Keep** Existing pending input keeps its original authority. [`program.py::ParentDeadline`](../standpoint/program.py#L39)
- 3205–3731 [`_program_insert_effect`](../standpoint/coordinator.py#L3205) Joins Program edit, save and independent raster readback and projects effects. **Keep** Only independent evidence can establish exact insertion or persistence. [`effects.py::verification_result`](../standpoint/effects.py#L147)
- 3732–4364 [`_program_clipboard_settlement`](../standpoint/coordinator.py#L3732) Checks clipboard effects and session opens and captures a matching fresh observation or successor. [`effects.py::delivery_evidence`](../standpoint/effects.py#L79)
- 4365–4974 [`_observe_lens`](../standpoint/coordinator.py#L4365) Captures a frame-bound close-up, projects Program and Browser views and retains cursor and text scope. [`effects.py::box_in_bounds`](../standpoint/effects.py#L190)
- 4975–5566 [`SessionActor._current_observation`](../standpoint/coordinator.py#L4975) Checks view authority, admits proposals and routes observed coordinates, text and key input. **Keep** Refused stale targets send nothing. [`authority.rs::Job::run`](../src/authority.rs#L8817)
- 5567–6185 [`_rejoin_lease_admits`](../standpoint/coordinator.py#L5567) Recovers proposal delivery and closes session actors, and handles retained receiver and serial VM verification. [`effects.py::delivery_evidence`](../standpoint/effects.py#L79)
- 6186–6803 [`_short_run_steps`](../standpoint/coordinator.py#L6186) Qualifies short-step Run budgets, probes native capabilities, admits a bound plan and publishes its optional successor. **Keep** A completed or released Run may publish only under the original reservation. [`ipc.rs::read_run_offer`](../src/ipc.rs#L1799)
- 6804–7403 [`_run_native`](../standpoint/coordinator.py#L6804) Joins native Run completion and replay, resolves choices, issues context and retires close-up grants. [`mcp.py::_observation_content`](../standpoint/mcp.py#L1240)
- 7404–8048 [`_serial_route`](../standpoint/coordinator.py#L7404) Projects Run routes, discovery and capabilities and tracks and revalidates in-flight actor requests. [`program.py::_dispatch_span`](../standpoint/program.py#L26)
- 8049–8269 [`_original_result`](../standpoint/coordinator.py#L8049) Recovers original MCP replies and revalidates the authority of replayed views.
- 8270–8751 [`_sole_session_context`](../standpoint/coordinator.py#L8270) Resolves a sole MCP session and drains its actor and transport on shutdown. **Keep** Ambiguous or foreign session authority cannot be inferred. [`mcp.py::_dispatch_bound_call`](../standpoint/mcp.py#L739)

### `standpoint/decision_source.py`

Defines the typed handoff for a planner decision and its provenance.

### `standpoint/discovery.py`

Projects installed Programs, Browser profiles and prepared VM launch inventory with scoped pagination.

### `standpoint/effects.py`

Projects native acknowledgement and independently verified input effects into control replies.

### `standpoint/goal_readback.py`

Reads browser and editor goal evidence from the owned surface.

### `standpoint/mcp.py`

Serves MCP tool discovery and calls and renders bounded replies, timing and cancellation.

- 1–462 [`serve`](../standpoint/mcp.py#L54) Starts the MCP transport and defines request identity, dispatch cancellation and reply lifetime. [`control.py::stdio_lines`](../standpoint/control.py#L1826)
- 463–900 [`wait_for_response`](../standpoint/mcp.py#L463) Coordinates the writer, dispatches admitted calls, shapes exposed tool schemas and rejoins cancelled proposals. [`control.py::_reply`](../standpoint/control.py#L235)
- 901–1363 [`_run_wait_view`](../standpoint/mcp.py#L901) Returns short Run steps with live replies and encodes observation image and timing. **Keep** A reply may only publish observations whose grant survives the request. [`coordinator.py::_dispatch_run`](../standpoint/coordinator.py#L6577)

### `standpoint/mcp_aliases.py`

Issues and resolves connection-scoped aliases for IDs in MCP requests and replies.

### `standpoint/measurement.py`

Joins timing and identity evidence for movement, live rendering and independent readback.

- 1–386 [`digest`](../standpoint/measurement.py#L28) Defines evidence validation, artifact identity and timing witness parameters.
- 387–809 [`movement_join`](../standpoint/measurement.py#L387) Joins capture, transport, paint and readback and computes measured movement attribution.

### `standpoint/observation.py`

Projects native captures into MCP views, scoped targets, visual marks and input offers.

- 1–500 [`observation_lifetime`](../standpoint/observation.py#L60) Defines observation lifetime, compact targets and Browser tab, text and cursor offers. [`cli.py::_require_same_directory`](../standpoint/cli.py#L406)
- 501–1127 [`_join_ocr_blocks`](../standpoint/observation.py#L501) Joins OCR and marks, projects numbered and semantic targets and builds the public observation. **Keep** Projection must retain binding and extent of the source frame. [`vision.rs::label_crops`](../src/vision.rs#L1707)

### `standpoint/outcome.py`

Derives final editor goal evidence from verified proposal and persistence records.

### `standpoint/planner_adapter.py`

Loads planner adapters and validates their configuration and decision boundaries.

### `standpoint/prepared_vm.py`

Validates prepared VM registrations and manages reserved serial execution and cleanup.

- 1–562 [`serial_action_allowed`](../standpoint/prepared_vm.py#L76) Qualifies VM registrations and pin, accelerator, asset and launcher evidence. [`session.py::identifier`](../standpoint/session.py#L48)
- 563–1226 [`_interpret`](../standpoint/prepared_vm.py#L563) Parses bounded serial traffic and manages the prepared VM registry and its session reservation. **Keep** A foreign guest, caller or socket invalidates the reservation. [`session.py::digest`](../standpoint/session.py#L36)

### `standpoint/program.py`

Adapts native owned Program sessions, semantic targets, edits and readback to control.

- 1–375 [`_dispatch_span`](../standpoint/program.py#L26) Sets Program deadlines, launch recovery, capture and private accessibility witness handling. [`computer_use.py::native_status`](../standpoint/computer_use.py#L240)
- 376–688 [`program_interaction`](../standpoint/program.py#L376) Projects the Program action reply, joins readback and dispatches semantic edits and gestures. **Keep** An unproved capture cannot authorize an edit. [`authority.rs::program_editable`](../src/authority.rs#L6940)

### `standpoint/protocol.py`

Loads public contracts and canonicalizes MCP requests, actions and effect bindings.

- 1–618 [`InvalidRequest`](../standpoint/protocol.py#L40) Resolves public schemas and checks Run fields, timing and proposal shapes. [`check_pins.py::digest`](../tools/check_pins.py#L23)
- 619–1214 [`validate`](../standpoint/protocol.py#L619) Validates and normalizes contracts, actions and operation arguments against authorized bindings. **Keep** Normalize before claiming or dispatching a request. [`control.py::RequestStore`](../standpoint/control.py#L251)

### `standpoint/runtime_identity.py`

Qualifies the installed wheel and its native runtime, ABI and revision identity.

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

- 1–375 [`unique_fields`](../tools/tool_map.py#L51) Reads the authored registry, expands variants and checks lane identity and supported operations.
- 376–801 [`run_capability_fixture`](../tools/tool_map.py#L376) Compares native capabilities, derives projections and validates the committed public inventory. [`coordinator.py::TransportCoordinator`](../standpoint/coordinator.py#L6434)

### `tools/viewer_labels.py`

Regenerates the viewer's text and icon coverage masks.
