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
- 503–1068 [`retain_diagnostics`](../.github/standpoint_smoke.py#L503) Redacts logs, supervises child processes, installs the wheel and drives its MCP session and browser fixtures. [`release.py::main`](../install/linux/release.py#L1284)
- 1069–1587 [`browser_click_failure`](../.github/standpoint_smoke.py#L1069) Joins browser diagnostics, verifies editor saves and installed parity, and runs isolation and gate checks. [`tool_map.py::load_map_bytes`](../tools/tool_map.py#L168)

### `.github/workflows/release-x86_64.yml`

Stages, qualifies and promotes the exact x86_64 release revision.

### `.github/workflows/standpoint.yml`

Checks source projections and qualifies the installed Product on disposable pull request runners.

### `bindings/src/grounding.rs`

Converts Python and native grounding publications into pinned preparation and decision inputs.

### `bindings/src/lib.rs`

Exposes the native resident, discovery, session and Run interfaces to Python.

- 1–545 [`grounding`](../bindings/src/lib.rs#L1) Decodes native replies and exposes client calls, pending proposals and transport types. **Keep** The resident peer is pinned before an input-bearing connection is used. [`ipc.rs::checked_call`](../src/ipc.rs#L611)
- 546–1093 [`endpoint_frame`](../bindings/src/lib.rs#L546) Bridges endpoint frames, offers, proposal handles and held Run calls to Python. **Keep** A Run call retains its native peer and deadline. [`ipc.rs::read_run_offer`](../src/ipc.rs#L1824)
- 1094–1729 [`_native`](../bindings/src/lib.rs#L1094) Registers the extension and exercises native deadlines, render handoffs and Rust-backed Python compatibility. [`ipc.rs::RunCall::connect`](../src/ipc.rs#L2114)

### `contracts/wire.py`

Defines and checks the frame, observation, dispatch and settlement wire relationships.

### `install/linux/install.sh`

Bootstraps a local Standpoint installation from verified release artifacts.

### `install/linux/quick.sh`

Selects the supported published distribution and invokes the isolated local installer.

### `install/linux/release.py`

Stages and verifies release artifacts, provenance and promotion metadata.

- 1–666 [`row`](../install/linux/release.py#L37) Assembles wheel, resident and installer artifacts with platform metadata and digest rows. **Keep** Artifact metadata is derived from the exact binaries. [`wheel_backend.py::wheel_members`](../install/linux/wheel_backend.py#L341)
- 667–1338 [`api`](../install/linux/release.py#L667) Resolves release data, normalizes smoke evidence and verifies the staged archive before publication. [`standpoint_smoke.py::install`](../.github/standpoint_smoke.py#L580)

### `install/linux/wheel_backend.py`

Builds and validates the wheel, its native payload and the committed source inventory.

### `src/action.rs`

Normalizes native proposals and journals standalone input intent and terminal replies.

- 1–432 [`run_journal`](../src/action.rs#L19) Defines proposal identity, action fields, payload parsing and application-specific input names. **Keep** An action is admitted only after its bounded shape is validated. [`protocol.py::validate`](../standpoint/protocol.py#L637)
- 433–948 [`sendable`](../src/action.rs#L433) Qualifies key chords, points, exact text, holds and normalized visual gestures. [`run_journal.rs::spent_id`](../src/run_journal.rs#L618)
- 949–1408 [`admit`](../src/action.rs#L949) Recovers and appends the single-input journal and tests durable claims and terminal replay. **Keep** Intent precedes dispatch. [`authority.rs::Job::run`](../src/authority.rs#L9391)

### `src/atspi.rs`

Reads Program accessibility trees and validates editable, click and modal witnesses over AT-SPI.

- 1–555 [`DB`](../src/atspi.rs#L37) Defines bus interfaces, Program identity, editable snapshots and bounded access startup. [`authority.rs::child_deadline`](../src/authority.rs#L385)
- 556–1191 [`ProgramAccess::connect`](../src/atspi.rs#L556) Connects to the registered accessibility bus, reads controls and matches the focused receiver. [`authority.rs::timed`](../src/authority.rs#L158)
- 1192–1546 [`check_program_bus`](../src/atspi.rs#L1192) Checks bus and application ownership and follows editor and modal identity before reporting a receiver. [`authority.rs::child_deadline`](../src/authority.rs#L385)
- 1547–2058 [`chrome_role`](../src/atspi.rs#L1547) Classifies controls, avoids sensitive editables and bounds recursive accessibility traversal. [`run_ax.rs::pipelined`](../src/run_ax.rs#L398)
- 2059–2543 [`program_tree`](../src/atspi.rs#L2059) Projects Program nodes and readback and verifies edit and viewport joins against the issued target. **Keep** A stale owner or focus invalidates the editable. [`authority.rs::program_editable`](../src/authority.rs#L7510)
- 2544–3034 [`Registration`](../src/atspi.rs#L2544) Defines accessibility fixtures and the application, viewport and editable qualification contrasts. [`x11.rs::focus`](../src/x11.rs#L658)

### `src/authority.rs`

Owns native session bindings and qualifies physical input and independent effect evidence.

- 1–617 [`custody`](../src/authority.rs#L2) Sets admission and completion deadlines and authority-lock rules. **Keep** Reserve cleanup time inside the original request budget. [`run_reactor.rs::RunClock`](../src/run_reactor.rs#L23)
- 618–1288 [`Operation`](../src/authority.rs#L618) Defines native operations, launch inputs, profile and fixture readback, and frame projection. [`x11.rs::program_hit`](../src/x11.rs#L3584)
- 1289–1736 [`WatchedWindows`](../src/authority.rs#L1289) Enrolls Program windows and tracks the appearance, focus and origin of transient windows. **Keep** An unrelated window cannot take the Program's identity. [`x11.rs::program_transient`](../src/x11.rs#L690)
- 1737–2649 [`active`](../src/authority.rs#L1737) Defines drawable and binding state, watches capture and qualifies Program accessibility samples. **Keep** Geometry and control epochs identify the issued view. [`atspi.rs::program_tree`](../src/atspi.rs#L2059)
- 2650–3283 [`Binding::new`](../src/authority.rs#L2650) Constructs and refreshes the session binding, choosing screen or window capture and tracking Program place identity. **Keep** The capture surface is fixed when binding a session. [`x11.rs::screen_picture`](../src/x11.rs#L6099)
- 3284–4236 [`agent_kept`](../src/authority.rs#L3284) Checks custody, brings up owned windows and issues Browser observation, text and semantic input. **Keep** Input requires the original binding and a live Browser document. [`cdp.rs::owned_input`](../src/cdp.rs#L13244)
- 4237–5210 [`Binding::ours`](../src/authority.rs#L4237) Qualifies clipboard ownership, fixture readback, frame publication and the sampled Program and Browser surface. **Keep** Published pixels and geometry must describe the same frame. [`x11.rs::screen_picture`](../src/x11.rs#L6099)
- 5211–5815 [`dispatch_checked`](../src/authority.rs#L5211) Qualifies the issued frame, turns gestures into strokes and prepares clipboard, hold and hover evidence. **Keep** Check custody and receiver identity before attempting input. [`x11.rs::chord`](../src/x11.rs#L1612)
- 5816–6234 [`Binding::dispatch_checked::dispatch_grabbed`](../src/authority.rs#L5816) Rechecks the display and hit under the grab and prepares bounded pointer, text and key dispatch. **Keep** A stale hit cannot write the first input byte. [`x11.rs::give_keyboard`](../src/x11.rs#L6143)
- 6235–6957 [`Binding::dispatch_checked::rest_delivery`](../src/authority.rs#L6235) Dispatches pointer and keyboard input and joins device acknowledgements and readback before leaving the grab. [`x11.rs::inject`](../src/x11.rs#L1639)
- 6958–7377 [`Binding::dispatch_checked::aimed`](../src/authority.rs#L6958) Completes input delivery, handles consumed selections and records the acknowledgement before refreshing activation. [`x11.rs::owned_focus`](../src/x11.rs#L803)
- 7378–8102 [`program_window`](../src/authority.rs#L7378) Reads the current Program, manages the live service and opens Browser and fixture profiles. **Keep** A launch failure must return custody or retain its cleanup owner. [`environment.rs::Owned`](../src/environment.rs#L4448)
- 8103–8734 [`open_program`](../src/authority.rs#L8103) Opens a Program or attachment and routes native operations, including recovery and Run operations. **Keep** Bind only an attributable opening window. [`environment.rs::open_program_enrolled`](../src/environment.rs#L4952)
- 8735–9390 [`observation`](../src/authority.rs#L8735) Retrieves session views, returns lock credit, and hands over, closes or locates live sessions and proposal jobs. [`ipc.rs::result_room`](../src/ipc.rs#L322)
- 9391–9897 [`Job::run`](../src/authority.rs#L9391) Claims a proposal, selects the editor or visual executor, and records the terminal and settlement. **Keep** A failed terminal write revokes input authority. [`action.rs::admit`](../src/action.rs#L949)
- 9898–10729 [`BrowserPopupSample`](../src/authority.rs#L9898) Qualifies an observed Browser popup, tooltip and field before native input and sets up visual receiver checks. **Keep** An unproved popup cannot inherit the page receiver. [`cdp.rs::focused_popup_field`](../src/cdp.rs#L11206)
- 10730–11418 [`LISTS`](../src/authority.rs#L10730) Joins editable readback, identifies fresh receivers, and locates changed regions in the current capture. **Keep** A change must belong to the issued receiver. [`atspi.rs::program_tree`](../src/atspi.rs#L2059)
- 11419–12128 [`moved_by_itself`](../src/authority.rs#L11419) Tracks self-moving pixels and samples scoped Browser press paint, event timing and post-input wakeups. **Keep** Repeated ambient changes are independent of input. [`x11.rs::browser_surface`](../src/x11.rs#L5833)
- 12129–12784 [`canvas::execute`](../src/authority.rs#L12129) Runs test-only canvas timing and overlapping hover lanes with per-lane arming and cleanup. **Keep** The candidate remains fenced on an uncertain release. [`run_executor.rs::lane_dispatch`](../src/run_executor.rs#L1992)
- 12785–13527 [`ordered`](../src/authority.rs#L12785) Collects ordered marks and establishes the pre-press hover baseline and caret masks for raster input. **Keep** Hover-only paint cannot prove a press. [`ipc.rs::proposal_input`](../src/ipc.rs#L1362)
- 13528–14134 [`RasterHistory::published`](../src/authority.rs#L13528) Tracks the previous raster samples and seeks stable, attributable successor regions. [`frame.rs::extent`](../src/frame.rs#L11)
- 14135–14771 [`RasterHoverTail`](../src/authority.rs#L14135) Qualifies late hover, calculator readout, click footprint and Browser or Program raster proof. **Keep** A covered or changed receiver invalidates the proof. [`atspi.rs::contains`](../src/atspi.rs#L372)
- 14772–15232 [`raster_readback`](../src/authority.rs#L14772) Builds editable and pointer pre-input witnesses and converts the proposal into a native visual gesture. [`run_ax.rs::Target::from`](../src/run_ax.rs#L157)
- 15233–15512 [`Visual::execute_grounded::semantic_receiver`](../src/authority.rs#L15233) Resolves an issued semantic or raster receiver, sends the input and starts post-ACK window and activation joins. **Keep** A valid delivery acknowledgement does not prove an effect.
- 15513–16043 [`Visual::execute_grounded::settle`](../src/authority.rs#L15513) Polls fresh observations for popup, download, navigation and Program readback effects against the input baseline. **Keep** An unrelated window or event cannot settle the action. [`x11.rs::browser_surface`](../src/x11.rs#L5833)
- 16044–16581 [`Visual::execute_grounded::press_proved`](../src/authority.rs#L16044) Combines close Browser paint and control readback and records terminal evidence. **Keep** Keep delivery and effect evidence separate. [`x11.rs::covers`](../src/x11.rs#L5773)
- 16582–17055 [`tests`](../src/authority.rs#L16582) Defines test interposition and fixtures for the resident input and replay paths. [`x11.rs::witness_with`](../src/x11.rs#L586)
- 17056–17735 [`grounding::Observation`](../src/authority.rs#L17056) Defines grounding input and publication identity, retained frame targets and validation. **Keep** Decisions bind to the issued observation. [`frame.rs::extent`](../src/frame.rs#L11)
- 17736–18491 [`Inventory`](../src/authority.rs#L17736) Renders grounded targets and semantic choices, checks output boundaries and prepares the observation digest. [`frame.rs::digest`](../src/frame.rs#L8)
- 18492–19077 [`object`](../src/authority.rs#L18492) Parses and bounds structured values and handles prompt privacy and encoding utilities.
- 19078–19362 [`L_BASE`](../src/authority.rs#L19078) Implements rendering size limits, base64 and terminal text composition helpers.

### `src/bin/standpoint-host.rs`

Starts the resident host and supplies its process, socket and trace entry points.

### `src/bin/standpoint-install.rs`

Installs and removes versioned Standpoint distributions from verified local release artifacts.

- 1–532 [`RELEASE`](../src/bin/standpoint-install.rs#L29) Defines release and receipt identity, paths, lock handling and input verification before staging.
- 533–1354 [`verify_artifacts`](../src/bin/standpoint-install.rs#L533) Verifies release members, wheel inventory and launcher ownership and opens a verified installation root. **Keep** A file replacement invalidates the opened artifact identity.
- 1355–2036 [`check_python_for`](../src/bin/standpoint-install.rs#L1355) Qualifies the pinned interpreter, creates the offline environment and verifies the installed wheel RECORD.
- 2037–2726 [`install`](../src/bin/standpoint-install.rs#L2037) Publishes a versioned generation, reopens it for reuse and manages uninstall and rollback. **Keep** All published generations are tied to their receipts.
- 2727–3490 [`main`](../src/bin/standpoint-install.rs#L2727) Exercises interpreter, dependency, installed inventory and generation validation.

### `src/bin/standpoint-viewer.rs`

Displays live session frames and transfers human input custody over the native viewer connection.

- 1–933 [`BAR`](../src/bin/standpoint-viewer.rs#L43) Defines display controls, viewer configuration and endpoint startup, and validates frame geometry and paint. [`frame.rs::normalize`](../src/frame.rs#L87)
- 934–1893 [`Surface`](../src/bin/standpoint-viewer.rs#L934) Renders the live frame and toolbar, receives updates and tracks viewer input state. [`x11.rs::grabbed`](../src/x11.rs#L1358)
- 1894–2608 [`answered`](../src/bin/standpoint-viewer.rs#L1894) Joins dispatched input acknowledgement, refreshes the live picture and manages viewer custody on reconnect. **Keep** Input must use the picture shown to the viewer. [`ipc.rs::endpoint_dispatch`](../src/ipc.rs#L3095)
- 2609–3195 [`EndpointForm`](../src/bin/standpoint-viewer.rs#L2609) Collects endpoint configuration and runs the viewer and its persistent custody keeper. [`ipc.rs::endpoint_call`](../src/ipc.rs#L663)

### `src/cdp.rs`

Owns Chrome transport, document grounding, native UI checks and Browser input effect verification.

- 1–733 [`OWNED_READY_ROOM`](../src/cdp.rs#L36) Connects to Chrome, parses pipe replies and registers an owned tab and command scope. [`authority.rs::timed`](../src/authority.rs#L158)
- 734–1341 [`DOWNLOAD_ROOM`](../src/cdp.rs#L734) Tracks file-download identity, cancellation, path and byte-limit evidence. **Keep** Only downloads attributable to this input can settle it.
- 1342–1991 [`ClientChain`](../src/cdp.rs#L1342) Joins document lifecycle, request and canvas activity to the owned tab and starts CDP port framing. [`frame.rs::digest`](../src/frame.rs#L8)
- 1992–2559 [`full_ax_tree`](../src/cdp.rs#L1992) Requests accessibility and DOM snapshots, executes scoped RPC and routes modal and document events.
- 2560–3244 [`write_pipe_requests`](../src/cdp.rs#L2560) Writes and drains ordered CDP messages and captures a stable root-document snapshot. **Keep** An unrelated reply cannot acknowledge the input. [`authority.rs::timed`](../src/authority.rs#L158)
- 3245–3725 [`LocalDocument::open`](../src/cdp.rs#L3245) Qualifies bounded local files, scope identity, hold coordinates and field or option witness types.
- 3726–4623 [`FIELD_UNITS`](../src/cdp.rs#L3726) Projects editable, select, range and button witnesses and qualifies Browser control effects. [`x11.rs::browser_tooltips`](../src/x11.rs#L5894)
- 4624–4934 [`TypingContext`](../src/cdp.rs#L4624) Checks Browser text and Chrome clipboard receivers, including the bounded clipboard selection read. [`cdp.rs::browser_clipboard_text`](../src/cdp.rs#L4853)
- 4935–5294 [`guard_owned`](../src/cdp.rs#L4935) Checks the owned datalist, text receiver and tooltip before writing Browser input. **Keep** A popup may own the keyboard even when the page field still has focus. [`x11.rs::require_browser_page`](../src/x11.rs#L5952)
- 5295–6073 [`FeedbackRegion::for_field`](../src/cdp.rs#L5295) Captures and tests local paint, scoped press evidence and canvas changes with coordinate provenance. [`x11.rs::captured_region`](../src/x11.rs#L1043)
- 6074–6765 [`readback`](../src/cdp.rs#L6074) Reads the Browser control or page scroll after X input and sets up ProfilePort navigation and input state.
- 6766–7424 [`command_line`](../src/cdp.rs#L6766) Starts owned Chrome, checks renderer arguments, captures the ready root document and arms downloads. [`authority.rs::open_owned_browser`](../src/authority.rs#L7885)
- 7425–8035 [`join_download`](../src/cdp.rs#L7425) Joins attributed download events, checks owned dialogs and holds the document until first paint.
- 8036–8767 [`join_identity`](../src/cdp.rs#L8036) Checks root document identity independently from inner frames and owns tab navigation and shortcut evidence. [`x11.rs::browser_surface`](../src/x11.rs#L5833)
- 8768–9361 [`owned_viewport`](../src/cdp.rs#L8768) Maps the Chrome viewport, rebinds eligible controls and projects editable fields with document identity. [`ipc.rs::result_room`](../src/ipc.rs#L322)
- 9362–10287 [`scoped_field`](../src/cdp.rs#L9362) Qualifies the same control and hit before hover and collects its post-hover state.
- 10288–11205 [`control_details`](../src/cdp.rs#L10288) Reads rendered control state and options and dispatches single-select and range steps with readback. **Keep** Selected value and relevant events must belong to the issued control. [`authority.rs::authority_live`](../src/authority.rs#L371)
- 11206–11821 [`focused_popup_field`](../src/cdp.rs#L11206) Binds a popup to its owning field and stages exact insertion with guarded readback and frame exclusions. [`authority.rs::before_browser_click_document_recheck`](../src/authority.rs#L405)
- 11822–12713 [`prepare_raster_readback`](../src/cdp.rs#L11822) Qualifies Browser raster input, local scroll and paint evidence and the issued editable or control. [`authority.rs::execute_grounded`](../src/authority.rs#L14998)
- 12714–13243 [`prove_raster_readback`](../src/cdp.rs#L12714) Combines raster witnesses, clipboard transfer, key readback and editable Run steps. [`action.rs::valid_visual_text`](../src/action.rs#L279)
- 13244–14013 [`owned_input`](../src/cdp.rs#L13244) Routes Browser actions, rechecks tooltip parking and requires the input acknowledgement. **Keep** The receiver is checked again after parking the pointer. [`authority.rs::browser_input_checked`](../src/authority.rs#L3761)
- 14014–14408 [`handled_submit`](../src/cdp.rs#L14014) Joins trusted handled submit and navigation and projects the post-input root document. **Keep** Navigation settlement requires the matching owned document. [`ipc.rs::result_room`](../src/ipc.rs#L322)
- 14409–15441 [`ProfilePort::project`](../src/cdp.rs#L14409) Projects safe visible controls, text and element geometry and records unsupported or sensitive pieces. [`frame.rs::digest`](../src/frame.rs#L8)
- 15442–15888 [`storage_key`](../src/cdp.rs#L15442) Checks Browser storage and linked tab ownership and binds linked keyboard and text operations to the active node. [`x11.rs::witness`](../src/x11.rs#L576)
- 15889–16572 [`preference_reload`](../src/cdp.rs#L15889) Requalifies Browser profile state and samples passive hover canaries without spending an input grant.
- 16573–17188 [`h1::Inspection::sample`](../src/cdp.rs#L16573) Samples passive hover evidence and begins the bounded page-wait machinery.
- 17189–17711 [`begin_wait`](../src/cdp.rs#L17189) Pins the matched page container and its baseline, joins new stable text and cuts safe rendered text pages. **Keep** A redraw of the same match is old evidence. [`run_executor.rs::arm_page`](../src/run_executor.rs#L4438)
- 17712–18466 [`Latch`](../src/cdp.rs#L17712) Implements passive click confirmation and its hover, target and acknowledgement probes.
- 18467–18970 [`golden`](../src/cdp.rs#L18467) Exercises Browser projection, privacy and trace tests and defines linked-tab selection readback. [`ipc.rs::result_room`](../src/ipc.rs#L322)

### `src/custody.rs`

Serializes native input custody, release, transfer and witness reconciliation.

- 1–605 [`Input`](../src/custody.rs#L7) Defines control holders, native input reservations and acquired deadlines and fences. **Keep** Only the current holder can reserve input. [`x11.rs::witness_with`](../src/x11.rs#L586)
- 606–1148 [`Selection`](../src/custody.rs#L606) Projects the lease and binding pin and reconciles handoff, replay and uncertain delivery. [`x11.rs::transient`](../src/x11.rs#L694)

### `src/effect.rs`

Qualifies effect evidence and records the frame identity needed for settlement.

### `src/environment.rs`

Launches and owns private displays, Programs, Browsers and supporting process groups through cleanup.

- 1–446 [`SYSTEM_BIN`](../src/environment.rs#L45) Discovers installed programs and browsers and qualifies launch references and argv. [`authority.rs::timed`](../src/authority.rs#L158)
- 447–880 [`ProgramExecutable`](../src/environment.rs#L447) Resolves the executable image, bounds startup and verifies the private launch inputs. **Keep** The executable and process start identity stay joined. [`profile.rs::chrome_dependency`](../src/profile.rs#L1346)
- 881–1574 [`SerialChild`](../src/environment.rs#L881) Starts managed subprocesses, pins group leaders and waits for process exit and cleanup evidence. [`x11.rs::witness`](../src/x11.rs#L576)
- 1575–2195 [`GroupTermGrace`](../src/environment.rs#L1575) Tracks group and escapee identity, bounded termination, display reservations and survivor evidence. [`x11.rs::witness`](../src/x11.rs#L576)
- 2196–3051 [`check_display_running`](../src/environment.rs#L2196) Qualifies private X displays, starts Xvfb and manages working directories, sockets and launcher files. **Keep** A display with an existing owner cannot be reused. [`x11.rs::cookie`](../src/x11.rs#L381)
- 3052–3807 [`rollback_private_directory`](../src/environment.rs#L3052) Rolls back private roots and sockets and publishes the session accessibility and environment setup. [`profile.rs::drain_directory`](../src/profile.rs#L801)
- 3808–4447 [`program_env`](../src/environment.rs#L3808) Constructs Program process environments, tracks adoptees and qualifies display and input readiness. [`ipc.rs::connect_local`](../src/ipc.rs#L73)
- 4448–4976 [`Owned`](../src/environment.rs#L4448) Carries ownership of the display, profile and groups, and launches new or persistent Browsers. **Keep** Custody remains with the owning object until cleanup is proved. [`profile.rs::PersistentOwner`](../src/profile.rs#L2272)
- 4977–5518 [`open_program`](../src/environment.rs#L4977) Opens a Program inside private display custody and verifies its opening window and accessibility route. **Keep** A failed open retains enough ownership to roll back. [`authority.rs::open_program`](../src/authority.rs#L8103)
- 5519–6209 [`close_instance`](../src/environment.rs#L5519) Retains escaped helpers, finalizes display state and opens sessions on qualified Browser profiles. [`profile.rs::track_staging`](../src/profile.rs#L3210)
- 6210–6842 [`retire_failed_proxy`](../src/environment.rs#L6210) Reaps proxy and secret-service groups, records removal and finishes or retries owned close. **Keep** A pending rollback retains its resource claims. [`profile.rs::NativeMarkers::witnessed_persistent`](../src/profile.rs#L1482)
- 6843–7495 [`work_at`](../src/environment.rs#L6843) Tests startup deadlines, private paths, bus rollback and occupied private display probes. [`authority.rs::with_open_budget`](../src/authority.rs#L292)
- 7496–8006 [`mu18_pinned_open_excludes_foreign_primaries`](../src/environment.rs#L7496) Tests Program launch enrollment, failure recovery and private subprocess handling. [`x11.rs::client_pid`](../src/x11.rs#L548)
- 8007–8734 [`lerr1_stderr_redacts_compound_token_values`](../src/environment.rs#L8007) Tests launch diagnostic redaction, Browser close deadlines and unproved cleanup. [`profile.rs::browser_identity`](../src/profile.rs#L1361)

### `src/frame.rs`

Validates captured RGB extents and supplies frame geometry and digest helpers.

### `src/ipc.rs`

Implements authenticated native client exchanges and the resident command, Run and endpoint loops.

- 1–610 [`HEADER`](../src/ipc.rs#L53) Defines socket framing, deadline setup and identity checks before the initial connection. [`x11.rs::local_display`](../src/x11.rs#L133)
- 611–1251 [`checked_call`](../src/ipc.rs#L611) Authenticates the resident reply and routes endpoint, view, action and descriptor exchanges. **Keep** A peer change invalidates the response. [`lib.rs::verify_peer`](../bindings/src/lib.rs#L593)
- 1252–1823 [`RunCommand`](../src/ipc.rs#L1252) Defines the bounded Run channel, client admission ticket, cancellation and scoped response parsing. [`authority.rs::native_timing`](../src/authority.rs#L193)
- 1824–2402 [`read_run_offer`](../src/ipc.rs#L1824) Reads the pinned offer, serves native Run commands and admits serial Runs. **Keep** The offer derives from the exact policy and executable identity. [`run_protocol.rs::admit`](../src/run_protocol.rs#L1111)
- 2403–3050 [`serial_read_step`](../src/ipc.rs#L2403) Reads and records serial step evidence, reserves prepared sessions and handles endpoint identity. [`run_reactor.rs::RunClock`](../src/run_reactor.rs#L23)
- 3051–3480 [`close_epoch`](../src/ipc.rs#L3051) Closes sessions and routes endpoint proposals, pinned rejoin and authenticated open and request replies. [`authority.rs::timed`](../src/authority.rs#L158)
- 3481–4337 [`handle_queued`](../src/ipc.rs#L3481) Resolves queued commands, ordinary session opens and resident wake/drain work. [`authority.rs::with_open_budget`](../src/authority.rs#L292)
- 4338–5044 [`Worker`](../src/ipc.rs#L4338) Runs the resident connection workers and dispatches input requests and fault replies. **Keep** Peer authentication precedes input dispatch. [`authority.rs::Service::request`](../src/authority.rs#L8393)
- 5045–5599 [`events`](../src/ipc.rs#L5045) Collects bounded trace and drain reports and tests native socket and input contracts.

### `src/lib.rs`

Defines engine modules, wire faults, deadline budgets and shared calibration.

- 1–601 [`action`](../src/lib.rs#L1) Exports engine surfaces and defines wire faults, calibration and budget policy.
- 602–1227 [`connect_deadline`](../src/lib.rs#L602) Projects deadline windows, budget normalization and host calibration tests. **Keep** Child windows cannot extend a parent deadline. [`frame.rs::extent`](../src/frame.rs#L11)

### `src/profile.rs`

Discovers and leases managed Chrome profiles and verifies launchers, private stores and profile copies.

- 1–460 [`CHROME_ROOT`](../src/profile.rs#L34) Defines Chrome roots, candidate metadata and bounded profile copy qualification. [`environment.rs::startup_span`](../src/environment.rs#L195)
- 461–1096 [`transfer`](../src/profile.rs#L461) Transfers validated profile files and checks store layouts, ownership and root identity. [`authority.rs::open_cleanup_end`](../src/authority.rs#L350)
- 1097–1717 [`private_child`](../src/profile.rs#L1097) Manages disposable managed-run roots, leases, stale clone cleanup and profile candidate custody. [`authority.rs::open_deadline`](../src/authority.rs#L316)
- 1718–2271 [`same_profile`](../src/profile.rs#L1718) Rechecks source profile identity, assembles clone launch state and decides the eligible fresh renderer. [`environment.rs::profile_clients`](../src/environment.rs#L1280)
- 2272–2819 [`PersistentOwner`](../src/profile.rs#L2272) Owns stable profile lease, Chrome locks and persistent-run lifecycle. **Keep** A live or foreign Chrome lock cannot be recovered as stale. [`environment.rs::Owned`](../src/environment.rs#L4448)
- 2820–3388 [`system_bins`](../src/profile.rs#L2820) Discovers audited launchers, package paths, profiles and installed desktop entries. [`environment.rs::effective_dependencies`](../src/environment.rs#L672)
- 3389–3979 [`chrome_wrapper_refuses_a_substitute_with_the_same_exec_line`](../src/profile.rs#L3389) Exercises executable substitution, orphan profiles, permissions and profile recovery. [`cdp.rs::ProfilePort::pipe`](../src/cdp.rs#L6622)

### `src/provider.rs`

Defines native planner decision and response boundaries.

### `src/run_ax.rs`

Qualifies native AT-SPI readback and chooser evidence for Program Runs.

- 1–562 [`Bounds`](../src/run_ax.rs#L49) Defines AT-SPI witnesses, bus claims and a bounded run reader.
- 563–1202 [`Session::subscribe`](../src/run_ax.rs#L563) Subscribes to the private accessibility bus and inspects application identity, focus and control properties.
- 1203–1698 [`check_walk`](../src/run_ax.rs#L1203) Bounds chooser and editable traversal and reads exact text, target identity and save evidence. **Keep** Readback must follow the issued receiver. [`run_grounding.rs::read_ax`](../src/run_grounding.rs#L2344)

### `src/run_executor.rs`

Executes bounded Run steps and publishes independently verified prefixes and state.

- 1–644 [`Published`](../src/run_executor.rs#L34) Owns Run admission, claims and scheduling and separates the report from step and timing evidence. **Keep** A replayed Run body cannot dispatch again. [`run_journal.rs::RunScope`](../src/run_journal.rs#L34)
- 645–1418 [`GuiExecutor`](../src/run_executor.rs#L645) Prepares qualified Browser, Program and raster steps, with the early-press rule and position checks. [`action.rs::valid_id`](../src/action.rs#L818)
- 1419–1991 [`admit`](../src/run_executor.rs#L1419) Qualifies test-only overlaps, handoffs and step windows and schedules main-lane work. [`run_protocol.rs::admit`](../src/run_protocol.rs#L1111)
- 1992–2604 [`lane_dispatch`](../src/run_executor.rs#L1992) Dispatches staged lane steps and reports attributed success, loss or refusal to the journal.
- 2605–3455 [`seal_written`](../src/run_executor.rs#L2605) Seals an admitted terminal and publishes the successor, and runs serial and verification lanes. **Keep** Publication requires a live reservation. [`run_journal.rs::step_with_next`](../src/run_journal.rs#L1009)
- 3456–3967 [`deliver`](../src/run_executor.rs#L3456) Sends requested Browser delivery, arms page waits and rebinds text and editable target evidence. **Keep** Acknowledgement alone cannot extend the verified prefix. [`cdp.rs::owned_input`](../src/cdp.rs#L13244)
- 3968–4604 [`enter`](../src/run_executor.rs#L3968) Holds pre-send probe and rest evidence and evaluates page and visible-region assertions. [`x11.rs::captured_region`](../src/x11.rs#L1043)
- 4605–5171 [`Visible::verify`](../src/run_executor.rs#L4605) Verifies visible state and semantic Program or Browser input using fresh, attributable evidence. [`x11.rs::covers`](../src/x11.rs#L5773)
- 5172–5903 [`BrowserPress`](../src/run_executor.rs#L5172) Joins Browser press, navigation and paint evidence and reports failed and ambiguous effects. [`x11.rs::browser_surface`](../src/x11.rs#L5833)
- 5904–6406 [`ControlProbe`](../src/run_executor.rs#L5904) Defines probe contracts and test-only reviewed standing triggers, limits and revocation tests. [`frame.rs::digest`](../src/frame.rs#L8)

### `src/run_grounding.rs`

Binds Run locators to the current Program or Browser frame and checks observable effects.

- 1–608 [`Pixel`](../src/run_grounding.rs#L17) Samples display pixels and patch geometry, and resolves a bounded visual template relative to the issued frame. [`x11.rs::program_hit`](../src/x11.rs#L3584)
- 609–1163 [`VisualGuard`](../src/run_grounding.rs#L609) Prepares click paint and Browser region checks with hover and coverage qualification. [`x11.rs::covers`](../src/x11.rs#L5773)
- 1164–1752 [`Grounding`](../src/run_grounding.rs#L1164) Retains Run frame identity, rechecks issued locators and updates successor grounding. **Keep** Never reuse a prior receiver after the current view changes. [`authority.rs::ground_publication`](../src/authority.rs#L4579)
- 1753–2325 [`reground`](../src/run_grounding.rs#L1753) Dispatches raster and overlapped actions and transitions from frame to semantic AX evidence.
- 2326–2994 [`current_rows`](../src/run_grounding.rs#L2326) Resolves current AX candidates, checks editable selection and qualifies textual and other semantic effects. [`x11.rs::browser_surface`](../src/x11.rs#L5833)

### `src/run_journal.rs`

Persists bounded Run identity, intents, receipts and the durable verified prefix.

- 1–479 [`RunScope`](../src/run_journal.rs#L34) Defines run claims and journal state and recovers retained records. [`authority.rs::timed`](../src/authority.rs#L158)
- 480–1008 [`Segment::recover`](../src/run_journal.rs#L480) Recovers durable segments and appends serialized records, binding replay and predecessor state. **Keep** An in-flight intent does not constitute a terminal receipt. [`run_protocol.rs::admit`](../src/run_protocol.rs#L1111)
- 1009–1585 [`step_with_next`](../src/run_journal.rs#L1009) Records step intent and result, checks prefix and successor consistency and seals the terminal. **Keep** Unproved delivery cannot advance the verified prefix. [`run_protocol.rs::goes_on`](../src/run_protocol.rs#L1305)

### `src/run_protocol.rs`

Defines native Run requests, locators, admissions, completion and wire receipts.

- 1–485 [`skills`](../src/run_protocol.rs#L16) Defines Run limits, request fields, actions and route-qualified locators.
- 486–1110 [`Predicate`](../src/run_protocol.rs#L486) Binds wait predicates, expectations and validation to the declared action and time window.
- 1111–1678 [`admit`](../src/run_protocol.rs#L1111) Qualifies initial claim, emits per-step receipts and verifies termination and retained prefix. **Keep** Receipt progression requires proof or explicit delivery continuation. [`action.rs::mono_ns`](../src/action.rs#L552)

### `src/run_reactor.rs`

Coordinates Run reservations, cancellation, transport lifetimes and identity before input.

- 1–479 [`RunClock`](../src/run_reactor.rs#L23) Defines budget boundaries, owner queue, steps, handoff and request cancellation. [`ipc.rs::serial_clock`](../src/ipc.rs#L2392)
- 480–935 [`Transport`](../src/run_reactor.rs#L480) Prepares input and checks request topology, credit and deadlines before the first byte. **Keep** An expired or displaced reservation sends nothing.

### `src/run_serial.rs`

Runs scoped serial operations against prepared guests and joins input to nonce-bound proof.

- 1–413 [`IDENTITY`](../src/run_serial.rs#L44) Defines guest and console policy, prepared serial identity and bounded commands.
- 414–913 [`ConsoleState`](../src/run_serial.rs#L414) Parses and bounds console output and joins nonce, input and retained guest evidence. [`ipc.rs::serial_read_step`](../src/ipc.rs#L2403)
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

- 1–707 [`X`](../src/x11.rs#L40) Opens timed display connections and qualifies window, process and screen identifiers. [`ipc.rs::connect_local`](../src/ipc.rs#L73)
- 708–1345 [`window_atom`](../src/x11.rs#L708) Classifies windows, origin and ownership and inspects drawable and pointer geometry. [`frame.rs::normalize`](../src/frame.rs#L87)
- 1346–2110 [`ServerGrab::release`](../src/x11.rs#L1346) Manages server-grab lifetime, focus and input idleness, frame capture and low-level keyboard operations. [`action.rs::valid_text`](../src/action.rs#L271)
- 2111–2670 [`canvas`](../src/x11.rs#L2111) Implements test-only raw X11 canvas motion and staged acknowledgement fixtures.
- 2671–3334 [`canvas::Canvas::press`](../src/x11.rs#L2671) Runs canvas press and release measurements and begins the resting-pointer protocol.
- 3335–3990 [`rest::Rest::seal`](../src/x11.rs#L3335) Seals resting-pointer evidence and defines guarded keyboard, pointer, move and drag delivery. [`authority.rs::require_child_room`](../src/authority.rs#L414)
- 3991–4561 [`drag_browser`](../src/x11.rs#L3991) Dispatches Browser drags and held keys or buttons and releases remaining input on a backstop. **Keep** All held members must release after a failed or canceled sequence. [`authority.rs::retry_poll`](../src/authority.rs#L9600)
- 4562–5252 [`Selection::check`](../src/x11.rs#L4562) Checks selection ownership and bounded transfer, then defines XTEST reply and event evidence. [`authority.rs::retry_poll`](../src/authority.rs#L9600)
- 5253–5832 [`InputRecord`](../src/x11.rs#L5253) Records X11 delivery and acknowledgement, and prepares Browser surface and popup witnesses.
- 5833–6504 [`browser_surface`](../src/x11.rs#L5833) Classifies Browser popups and tooltip coverage, composes the Program screen and assigns keyboard focus. **Keep** A window outside the binding cannot receive input. [`authority.rs::dispatch_checked`](../src/authority.rs#L5211)

### `standpoint/__init__.py`

Declares the Standpoint Python package.

### `standpoint/__main__.py`

Routes Python module execution into the CLI.

### `standpoint/cli.py`

Runs the public Standpoint commands and allocates native sessions, transports and viewers.

- 1–665 [`_UnsafeDirectoryAncestor`](../standpoint/cli.py#L82) Defines CLI parsing, launch and outcome handling, and safe private path validation. [`session.py::private_directory`](../standpoint/session.py#L79)
- 666–1311 [`_Cancellation.check`](../standpoint/cli.py#L666) Tracks cancellation and process exit and prepares resident, endpoint and display setup. [`session.py::json_bytes`](../standpoint/session.py#L40)
- 1312–1985 [`_stop_viewer`](../standpoint/cli.py#L1312) Tears down viewer and display resources, and handles live session discovery, viewer control and handoff. [`session.py::_display_paths`](../standpoint/session.py#L112)
- 1986–2677 [`_attached_registration`](../standpoint/cli.py#L1986) Registers native attached sessions, projects native replies and starts the internal task runner. [`control.py::decode_message`](../standpoint/control.py#L1853)
- 2678–3214 [`RunRetired`](../standpoint/cli.py#L2678) Runs attached work and defines display surfaces and private control and endpoint transports. [`outcome.py::fixture_identity`](../standpoint/outcome.py#L18)
- 3215–3842 [`_check_transport_owner`](../standpoint/cli.py#L3215) Checks the resident journal and socket ownership and recovers stale transport state. **Keep** A live or uncertain claimant keeps the endpoint. [`control.py::RequestStore`](../standpoint/control.py#L252)
- 3843–4515 [`_PreparedVmAllocation`](../standpoint/cli.py#L3843) Allocates prepared VM, Browser and Program actors and serves the public CLI and MCP lifecycle. [`program.py::ProgramActionRefused`](../standpoint/program.py#L80)

### `standpoint/computer_use.py`

Drives the recorded editor and optional internal planner through the native proposal protocol.

- 1–611 [`ComputerUseError`](../standpoint/computer_use.py#L52) Loads the native adapter, validates evidence and prepares planner and exchange inputs. [`runtime_identity.py::check_native_runtime`](../standpoint/runtime_identity.py#L203)
- 612–1236 [`_prepare_external`](../standpoint/computer_use.py#L612) Prepares planner state and drives task decisions, native effects, terminal verification and replay. **Keep** A proposal is bound to the exact observation and planner scope. [`outcome.py::editor_evidence`](../standpoint/outcome.py#L51)

### `standpoint/control.py`

Normalizes and authorizes public control operations and durably tracks their claims and replies.

- 1–555 [`LaneIdentity`](../standpoint/control.py#L64) Defines outcomes, host calibration, canonical request identity and transactional claim storage. [`protocol.py::InvalidRequest`](../standpoint/protocol.py#L41)
- 556–1119 [`_refused_view`](../standpoint/control.py#L556) Checks view contexts, public remedies, operation binding and dispatch windows. [`observation.py::observation_remaining_ns`](../standpoint/observation.py#L70)
- 1120–1670 [`BoundControl._replay_observation`](../standpoint/control.py#L1120) Revalidates retained replies and tracks resident custody, lease and session launch outcomes. **Keep** A replayed reply does not mint a detached view. [`computer_use.py::native_status`](../standpoint/computer_use.py#L240)
- 1671–2191 [`_observe_fenced`](../standpoint/control.py#L1671) Publishes a current observation, checks proposal authority and starts resident lifecycle routing. [`protocol.py::remedy`](../standpoint/protocol.py#L695)
- 2192–2856 [`_program_open_pending`](../standpoint/control.py#L2192) Coordinates resident open and activation, outstanding proposals and session cleanup. **Keep** An uncertain input retains the corresponding custody fence. [`computer_use.py::describe_native_frame`](../standpoint/computer_use.py#L434)

### `standpoint/coordinator.py`

Owns direct-session actors, observation grants, action delivery and MCP reply projection.

- 1–489 [`_caret_content_sha256`](../standpoint/coordinator.py#L150) Defines reply and request conventions and shared input and delivery projection.
- 490–621 [`_FacadeRegistry.from_mcp`](../standpoint/coordinator.py#L490) Applies MCP schemas and validates close-up proposal geometry against the issued context. **Keep** A close-up grant cannot widen the authorized input region. [`protocol.py::OperationRegistry`](../standpoint/protocol.py#L1111)
- 622–1207 [`_hover_reshaped`](../standpoint/coordinator.py#L622) Joins click, hover and caret evidence and records observation and request identities. [`effects.py::box_in_bounds`](../standpoint/effects.py#L190)
- 1208–1820 [`Settlement`](../standpoint/coordinator.py#L1208) Defines delivery settlement, actor ownership, launch refusal evidence and close summaries. [`program.py::LaunchUnavailable`](../standpoint/program.py#L74)
- 1821–2536 [`_native_open_attempt`](../standpoint/coordinator.py#L1821) Runs owned launch and rollback, redacts launch diagnostics and prepares Browser action and observation adapters. [`protocol.py::remedy`](../standpoint/protocol.py#L695)
- 2537–3316 [`_SessionExecutor`](../standpoint/coordinator.py#L2537) Queues per-session work, owns session authorization and resumes or verifies pending requests. **Keep** Existing pending input keeps its original authority. [`program.py::ParentDeadline`](../standpoint/program.py#L39)
- 3317–3860 [`_program_insert_effect`](../standpoint/coordinator.py#L3317) Joins Program edit, save and independent raster readback and projects effects. **Keep** Only independent evidence can establish exact insertion or persistence. [`effects.py::verification_result`](../standpoint/effects.py#L147)
- 3861–4501 [`_program_clipboard_settlement`](../standpoint/coordinator.py#L3861) Checks clipboard effects and session opens and captures a matching fresh observation or successor. [`effects.py::delivery_evidence`](../standpoint/effects.py#L79)
- 4502–5156 [`_observe_lens`](../standpoint/coordinator.py#L4502) Captures a frame-bound close-up, projects Program and Browser views and retains cursor and text scope. [`effects.py::box_in_bounds`](../standpoint/effects.py#L190)
- 5157–5761 [`SessionActor._current_observation`](../standpoint/coordinator.py#L5157) Checks view authority, admits proposals and routes observed coordinates, text and key input. **Keep** Refused stale targets send nothing. [`authority.rs::Job::run`](../src/authority.rs#L9391)
- 5762–6382 [`_rejoin_lease_admits`](../standpoint/coordinator.py#L5762) Recovers proposal delivery and closes session actors, and handles retained receiver and serial VM verification. [`effects.py::delivery_evidence`](../standpoint/effects.py#L79)
- 6383–7038 [`_short_run_steps`](../standpoint/coordinator.py#L6383) Qualifies short-step Run budgets, probes native capabilities, admits a bound plan and publishes its optional successor. **Keep** A completed or released Run may publish only under the original reservation. [`ipc.rs::read_run_offer`](../src/ipc.rs#L1824)
- 7039–7663 [`_run_native`](../standpoint/coordinator.py#L7039) Joins native Run completion and replay, resolves choices, issues context and retires close-up grants. [`mcp.py::_observation_content`](../standpoint/mcp.py#L1372)
- 7664–8312 [`_serial_route`](../standpoint/coordinator.py#L7664) Projects Run routes, discovery and capabilities and tracks and revalidates in-flight actor requests. [`program.py::_dispatch_span`](../standpoint/program.py#L26)
- 8313–8536 [`_original_result`](../standpoint/coordinator.py#L8313) Recovers original MCP replies and revalidates the authority of replayed views.
- 8537–9022 [`_sole_session_context`](../standpoint/coordinator.py#L8537) Resolves a sole MCP session and drains its actor and transport on shutdown. **Keep** Ambiguous or foreign session authority cannot be inferred. [`mcp.py::_dispatch_bound_call`](../standpoint/mcp.py#L807)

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

- 1–504 [`serve`](../standpoint/mcp.py#L59) Starts the MCP transport and defines request identity, dispatch cancellation and reply lifetime. [`control.py::stdio_lines`](../standpoint/control.py#L1827)
- 505–972 [`wait_for_response`](../standpoint/mcp.py#L505) Coordinates the writer, dispatches admitted calls, shapes exposed tool schemas and rejoins cancelled proposals. [`control.py::_reply`](../standpoint/control.py#L236)
- 973–1495 [`_run_wait_view`](../standpoint/mcp.py#L973) Returns short Run steps with live replies and encodes observation image and timing. **Keep** A reply may only publish observations whose grant survives the request. [`coordinator.py::_dispatch_run`](../standpoint/coordinator.py#L6802)

### `standpoint/mcp_aliases.py`

Issues and resolves connection-scoped aliases for IDs in MCP requests and replies.

### `standpoint/measurement.py`

Joins timing and identity evidence for movement, live rendering and independent readback.

- 1–386 [`digest`](../standpoint/measurement.py#L28) Defines evidence validation, artifact identity and timing witness parameters.
- 387–809 [`movement_join`](../standpoint/measurement.py#L387) Joins capture, transport, paint and readback and computes measured movement attribution.

### `standpoint/observation.py`

Projects native captures into MCP views, scoped targets, visual marks and input offers.

- 1–500 [`observation_lifetime`](../standpoint/observation.py#L62) Defines observation lifetime, compact targets and Browser tab, text and cursor offers. [`cli.py::_require_same_directory`](../standpoint/cli.py#L475)
- 501–1151 [`_join_ocr_blocks`](../standpoint/observation.py#L501) Joins OCR and marks, projects numbered and semantic targets and builds the public observation. **Keep** Projection must retain binding and extent of the source frame. [`vision.rs::label_crops`](../src/vision.rs#L1707)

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
- 376–688 [`program_interaction`](../standpoint/program.py#L376) Projects the Program action reply, joins readback and dispatches semantic edits and gestures. **Keep** An unproved capture cannot authorize an edit. [`authority.rs::program_editable`](../src/authority.rs#L7510)

### `standpoint/protocol.py`

Loads public contracts and canonicalizes MCP requests, actions and effect bindings.

- 1–636 [`InvalidRequest`](../standpoint/protocol.py#L41) Resolves public schemas and checks Run fields, timing and proposal shapes. [`check_pins.py::digest`](../tools/check_pins.py#L23)
- 637–1240 [`validate`](../standpoint/protocol.py#L637) Validates and normalizes contracts, actions and operation arguments against authorized bindings. **Keep** Normalize before claiming or dispatching a request. [`control.py::RequestStore`](../standpoint/control.py#L252)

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
- 376–803 [`run_capability_fixture`](../tools/tool_map.py#L376) Compares native capabilities, derives projections and validates the committed public inventory. [`coordinator.py::TransportCoordinator`](../standpoint/coordinator.py#L6704)

### `tools/viewer_labels.py`

Regenerates the viewer's text and icon coverage masks.
