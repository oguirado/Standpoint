# Standpoint improvements — living list for maintainer review

This file sits at the root of the `ai-inbox` branch. The inbox ingestor reads only `inbox/`, so this file is never routed anywhere. It grows over time.

**Nothing in this list is implemented without the maintainer's review.** An entry is a candidate, not a decision. Ideas taken from ViewPoint are only worth copying when they are ViewPoint at its best, and never when they bring its weight or its friction.

Sources:
- **VP**: field experience of the agent that operates ViewPoint every day. ViewPoint is the maintainer's earlier, heavier computer-use desktop. The data comes from ViewPoint rc.5 running 3 browser capsules driven by local-model workers, 20–21 Dec, about 4,900 worker steps.
- **T**: Standpoint AI tester runs (Glimmer testers replaying issues over MCP on an x86_64 test box).
- **CA**: parallel code audit of the product (in progress, 21 Dec).
- **M**: measurements.

Status values: `proposed` → `under review` → `accepted` / `rejected` (with reason) → `done` (with unit or commit).

## Guiding goals (maintainer, 21 Dec)

1. Computer use is the core of Standpoint. It should become stronger than ViewPoint's, built on what ViewPoint really does well.
2. Open and operate environments **without disturbing the user**. No pointer or focus theft, no windows popping on the user's desktop, no periodic restarts.
3. Stay light. ViewPoint has very interesting layers, but it is a heavy program.
4. Browsers operated with full autonomy. ViewPoint already does this well with Firefox.

## ViewPoint at a glance (VP, 20–21 Dec)

| Measure | Value |
|---|---|
| Restarts | 33 in 23.5 h; p50 64 min between restarts (min 3, max 110) [MEASURED] |
| Restart causes | 29 pre-emptive, at 55 % of the 64 MiB session-journal limit; 4 because a capsule went missing twice [MEASURED] |
| Distinct outage causes in 2 days | 4: session journal full; replay ledger at its 100,000-record cap; inherited lock file descriptors (recovery blocked 1 h 17 min); leaked RAM reservations (38 records → admission refused) [MEASURED] |
| Full rebuild (restart plus 3 capsules plus workers) | p50 155 s, min 72 s, max 183 s, n = 19 [MEASURED] |
| Action success (rc 0) | 96–100 % for every action type, except opening a new chat after a remote UI change: 135 of 209 [MEASURED] |
| Waits | 56–60 % of all worker steps are waits [MEASURED] |
| Model per step | p50 5.8–7.6 s, about 3.8k–6.3k prompt tokens, small local model [MEASURED] |
| Footprint | App plus daemon about 1.24 GB RSS; 3 browser capsules about 5.49 GB; total about 7.6 GB. A 20 GiB free-RAM floor is required on top [MEASURED] |
| Focus theft | About 3 per restart, so 100 or more in 23.5 h [ESTIMATE]; 0 once the capsules are up [MEASURED] |

## Candidates

| ID | Idea | Source | Evidence | Expected value | Risk or friction | Status |
|---|---|---|---|---|---|---|
| I-01 | Never take the user's pointer or keyboard focus. Every session and every program window an agent opens lives on a private display. Sessions are created through the API or CLI, never by clicking a desktop window. Add a focus-steal meter on the user's display to the release checks. | VP | ViewPoint opens its capsules by clicking its own window on the user's display: about 3 steals per restart, 100 or more a day [ESTIMATE]. Once the capsules are up: 0 steals over about 4,900 steps [MEASURED]. No focus logger exists, so the exact count is AUSENTE. | The user can keep working while agents run. | Some programs grab focus by themselves on start; needs a check per program family. | proposed |
| I-02 | No periodic restarts. No per-frame session journal by default; any journal or ledger is rolling, with no hard stop. A soak test of 8 h or more under constant agent load becomes the acceptance gate for this. | VP | 33 restarts in 23.5 h, 29 of them caused by the 64 MiB journal limit, because every changed frame is an event [MEASURED]. Without the restart guard, a session lasted about 29 min with two busy capsules [MEASURED]. | Long unattended runs; no lost sessions. | Compaction must not drop evidence that is still needed. | proposed |
| I-03 | Firefox as a first-class browser lane, next to Chrome/CDP: WebDriver BiDi or an equivalent semantic channel, plus the visual fallback. | VP | ViewPoint agents operate Firefox autonomously and reliably in daily use [CITED: maintainer, 21 Dec]. | Agents keep working with the user's own browser choice. | A second protocol surface to maintain. | proposed |
| I-04 | A fail-closed check before irreversible clicks: a cheap text check that the target and its context say what the agent expects. Require only the few fields that matter, to avoid false stops. | VP | ViewPoint's permit check never approved a wrong action. It cost 4 false stops from OCR misreads on small fonts and coloured buttons, and those disappeared once the required fields were reduced [MEASURED]. | Fewer wrong clicks on consequential buttons. | One extra capture per guarded action; prefer the structural text (AT-SPI/CDP) over OCR where it exists. | proposed |
| I-05 | Cut the overhead per turn outside the model: region or delta screenshots, keep the MCP session warm, fewer round trips per observe-act-verify cycle. | M, T | Per turn: MCP p50 0.3–0.5 s, p95 4.6–5.1 s; screenshot p50 0.5–0.7 s, p95 1.8 s [MEASURED, v0.0.37, 4–8 testers, x86_64, 20–21 Dec]. The model turn on a quiet GPU is about 3.4 s [CITED: serving operator]. So 15–30 % of a turn is outside the model. | Faster tasks for every agent. | Delta capture must never hide a change. | proposed |
| I-06 | The first `standpoint_run` call should succeed or return a remedy the agent can apply at once, not a bare `invalid_policy`. | T | The first `standpoint_run` call returned `invalid_policy` in 3 of 3 pilot attempts [MEASURED, v0.0.34, n=3]. | Fewer wasted turns at task start. | None known. | proposed |
| I-07 | When the accessibility tree is incomplete or the outcome is uncertain, fall back to the visual lane automatically instead of repeating `observe`. | T | Issue #114: `standpoint_observe` returned `UNCERTAIN_OUTCOME` on every attempt for a blank Impress document, in 3 of 3 rounds, with up to 15 repeated observes and no action ever dispatched [MEASURED, v0.0.37]. | Agents make progress on programs with poor accessibility. | The visual lane needs its own effect proof. | proposed |
| I-08 | Keep a footprint budget per session and report it on every release: RAM, processes and displays per session. Never require a large free-RAM floor. | M, VP | Standpoint: about 0.3 GB per tester session on average; peaks of 0.6–0.8 GB estimated for heavy apps [MEASURED avg / ESTIMATE peaks]. ViewPoint: about 1.24 GB for app plus daemon before any capsule, plus a 20 GiB free-RAM floor [MEASURED]. | Many agents on small machines (16 GB boxes). | None. | proposed |
| I-09 | Every cap, reservation and lock has an owner, a gauge in the status output, a warning before the limit, and self-reclaim when its owner dies. Normal operation never reaches a refusal path. | VP | ViewPoint leaked one RAM reservation per dead daemon (38 records → admission refused). Its replay ledger refuses everything at 100,000 records. The official reclaim tool refuses while any foreign X server exists [MEASURED]. | No silent outages; no human needed to unblock. | None known. | proposed |
| I-10 | Close inherited file descriptors at every spawn (close-on-exec everywhere; no fd leaks into launched programs or daemons). | VP | ViewPoint inherited a caller's lock fd and blocked every recovery for 1 h 17 min [MEASURED]. | No cross-process deadlocks. | None known. | proposed |
| I-11 | Persistent per-agent browser profiles that survive restarts. The user signs in once, by hand; Standpoint never handles credentials. | VP | Fixed browser profiles kept two web services signed in across 33 restarts, with no login wall or CAPTCHA in 2 days [MEASURED]. | Agents keep long web workflows without asking the user again. | Profile isolation and cleanup rules must be explicit. | proposed |
| I-12 | Keep the agent's action vocabulary closed and small, with refusal rules enforced in code (not in the prompt). Add a release check that a small local model can complete the category suite. | VP | A small local model (about 6 s and 6k tokens per step) drove two different web AIs end to end, at 96–100 % rc 0 per action, using a closed command list plus code-enforced refusals [MEASURED]. | Cheap, fast agents can use Standpoint; fewer wrong actions. | A smaller vocabulary may hide capabilities; check against the tool map. | proposed |
| I-13 | "Done" needs proof outside the screen when the task has one (file bytes, an API, a repository state). The proof hooks should be easy for the caller to declare. | VP, T | ViewPoint refused 40 premature "done" claims by checking the external delivery [MEASURED]. Standpoint testers already use independent oracles; claim agreement was 95 % on v0.0.37 [MEASURED, n=20]. | Fewer false successes (see #28). | Needs a simple declaration format. | proposed |
| I-14 | Event-driven waits: return as soon as the expected element or effect appears. No fixed blind sleeps. | VP | Waits are 56–60 % of all ViewPoint worker steps. An event-driven wait cut one action's latency from up to 120 s to seconds [MEASURED]. | Large time savings on every task. | Needs a timeout with a clear reply. | proposed |
| I-15 | A loop guard: when an agent repeats the same call with the same result N times, reply with a remedy or force a different path instead of the same answer. | VP, T | ViewPoint workers force a different action after 6 identical commands [MEASURED]. Standpoint testers repeated `observe` up to 15 times on #114 with the same reply [MEASURED]. | Fewer wasted turns and walls. | N must be measured per tool. | proposed |
| I-16 | Structural channel first and pixels as fallback, for web UIs and dialogs: CDP/BiDi/AT-SPI where they exist. Detect remote UI drift, meaning a known control is missing, and say so in the reply. | VP | A remote web UI change broke ViewPoint's pixel rules: 135 of 209 on one action, and one capsule looped 30–45 min [MEASURED]. Standpoint already has CDP and AT-SPI lanes; this is about ordering and drift replies. | Robust against UI changes. | None known. | proposed |
| I-17 | Liveness of each session and its agent in the status API and in the viewer: last action time and a heartbeat. | VP | ViewPoint tiles do not show whether the agent behind a capsule is alive [CITED: ViewPoint_MAIN]. | The user can see at a glance what is working. | None. | proposed |
| I-18 | Frames stay in RAM and bounded, never written to disk by default. | VP | ViewPoint workers keep frames in a RAM filesystem; disk writes are avoided [CITED: ViewPoint_MAIN]. | Less disk wear and I/O latency. | Bounded memory needed. | proposed |
| I-19 | Fast full recovery with resumable agent state, measured on every release. Target: faster than ViewPoint's p50 155 s. | VP | Rebuild p50 155 s (72–183 s, n = 19), with workers resuming their rounds [MEASURED]. | Crashes cost seconds, not tasks. | None. | proposed |
| I-20 | Join delivered input to an attributable, independently stable successor. Choose the proof scope for the effect, such as a menu region, focus receiver, status area or structured value. | T | 33 distinct attempts [MEASURED]. Right-click painted below the crop, while a Browser Run replacement had an acknowledged dispatch and an `unjoined_effect` receipt (TF01-F2, TF01-F3). | Fewer false `UNPROVED` replies and redundant verification calls. | An unrelated repaint or an inert press must never satisfy the independent proof. | proposed |
| I-21 | Publish the focused receiver and its proof support for the requested effect. When resolution is ambiguous, expose a verifiable focus move or a grounded visual alternative. | T | 22 attempts [MEASURED]. Evince never paged, and Gnumeric reported `editable_unavailable` or `ax_ambiguous_editable` (TF03-F2, TF04-F1, TF04-F4). | Agents can bind input correctly without guessing at editors or sending keys to the wrong field. | Receiver identity, focus and ownership must be current at dispatch. | proposed |
| I-22 | Label each public ID with its accepted action, argument role and issuing view. Provide the cursor or a supported coordinate form in unknown-target remedies. | T | 21 attempts [MEASURED]. `unknown_target` recurred after fresh observations and some calculator marks worked when supplied as `mark_id` (TF08-F1, TF16-F1, TF17-F1). | Fewer failed target probes and unnecessary re-observes. | Hidden, expired or foreign IDs must remain unactable. | proposed |
| I-23 | Route recovery by observed dispatch and custody. Give a read-only retry for a failed read or confirmed no-send when authority permits, expose the deadline for a genuinely pending original, and reserve human-return handling for a recorded handoff. | T | 20 attempts [MEASURED]. `wait_original` followed never-sent File Roller proposals and `human_return_unproved` blocked recovery in `AGENT` sessions (TF02-F6, TF06-F4). | Fewer futile waits and clearer recovery after a terminal reply. | Do not replay any input when delivery is unknown. Prove custody before issuing another grant. | proposed |
| I-24 | Publish a compact, per-surface key/action matrix in capability discovery and offer an applicable validated form with key refusals. | T | 18 attempts [MEASURED]. History keys needed `key_visible` and the Calc fill-down chord hit a schema exclusion (TF12-F4, TF14-F4). | Agents choose the admitted action shape on the first attempt. | Keep the vocabulary closed and preserve private clipboard and browser-chrome guards. | proposed |
| I-25 | Publish the failed open stage and scoped cause. Use bounded rechecks for proved transient readiness or resource delays, and actionable typed failures for terminal launches. | T | 15 attempts [MEASURED]. Window proof, launcher exit, CDP read and resource errors all stopped before observation (TF08-F2, TF14-F6, TF15-F3). | Less time spent repeating identical opens and easier fixture diagnosis. | Preserve ownership checks and verify failed-open cleanup before retry. | proposed |
| I-26 | Return complete schema remedies for expanded proposals and cursor requests. Accept omitted null-only fields where compatible, give one valid example, and make dry-run validation report a single coherent next action. | T | 12 schema-loop and 4 dry-run attempts [MEASURED], counted separately. `/decision/action/ms`, `mixed_forms` and conflicting `dry_run` remedies consumed turns (TF02-F4, TF06-F6, TF16-F7). | Agents can distinguish shape errors from readiness failures and correct the request once. | Keep strict validation of action, target and binding fields. | proposed |
| I-27 | Model owned transient input as a verified transition. Bind a proved modal successor to its dispatch and expose the allowed interaction or dismissal for an owned popup. | T | 11 attempts [MEASURED]. Delivered Program input hit `stale_focus` or `drawable_obscured`, while Browser datalist input was refused as `unproved_browser_popup` (TF02-F5, TF09-F4, TF14-F1). | Agents can continue in legitimate transient surfaces with an attributable receipt. | Reject foreign or ambiguous surfaces and avoid automatic redispatch after possible delivery. | proposed |
| I-28 | Make context consumption explicit in zero-dispatch replies. Reuse a still-valid grant or return a verified replacement or specific re-observe remedy. | T | 8 attempts [MEASURED]. Immediate reuse after `not_sent` produced `STALE_FRAME` in program and browser replays (TF05-F3, TF12-F6, TF13-F5). | Fewer stale retries and unnecessary observe turns. | Revalidate epochs, frame and custody before preserving any grant. | proposed |
| I-29 | Revalidate pending visual Run steps against the proved successor between dispatches. When that cannot be proved, return the settled prefix and an actable binding for the remaining steps when available. | T | 3 attempts [MEASURED]. Calculator batches stopped at `stale_region` after their first verified click and fell back to serial observe/Run pairs (TF16-F3, TF17-F4). | Batching saves turns even when parts of the UI change. | Retain disjoint proof scopes and keep later steps at zero dispatch on ambiguous grounding. | proposed |
| I-30 | One call for a whole small step: focus, clear, type or paste, submit, and return the effect in the same reply (for example "sent" and "still busy"), with one proof at the end. | VP, T | ViewPoint's workers do this in their own wrapper, not in ViewPoint: 12 steps per round at the median, 5 of them real actions [MEASURED, 408 rounds]. Standpoint's multi-step runs stopped in 42 of 78 calls [MEASURED, v0.0.37]. | Fewer model turns, which are 95 % of a task's time [MEASURED]. | A partial result must say exactly which part was done. | proposed |
| I-31 | A wait that costs no model turn: return on a screen change, a new element or text, a window title, a prompt, or a timeout. Extends I-14. | VP | 56 % of worker steps are waiting [MEASURED, 408 rounds]. Their wait returns as soon as the expected card appears. | Removes the largest share of steps in long web tasks. | Must say what woke it, and never count a change as success. | proposed |
| I-32 | A small state block with every view: busy, prompt open, what changed since the last view, last action and its effect. | VP | The workers' typed state plus refusals that name the next step give 71 % and 69 % of rounds with no refusal, failure or repeat [MEASURED]. | The next action is right the first time more often. | Keep it to a few fields; it is paid on every turn. | proposed |
| I-33 | A light operator page: all sessions as small live tiles, view-only by default, explicit take-over for a sign-in or a CAPTCHA, agent heartbeat, last action, last proof of progress and resource gauges. It opens without taking pointer or focus. | VP | View-only watching and human take-over are among the five ViewPoint parts its operator would miss most [CITED: ViewPoint_MAIN]. | The user sees what agents do without being disturbed. | No frame journal and no heavy desktop shell. | proposed |

## Tester transcript friction (T, 21 Dec)

Source: 198 transcripts of Glimmer AI testers driving Standpoint v0.0.36–v0.0.37 over MCP, mined by 17 Glimmer lanes. 202 of 203 cards were kept, because their quotes exist verbatim in the transcripts [MEASURED]. A Sol 6.2 curator synthesized them; counts are distinct attempts and lanes.

| # | Friction pattern | Attempts / lanes [MEASURED] | Candidate |
|---|---|---|---|
| 1 | Input is delivered before effect proof settles | 33 / 7 | I-20 |
| 2 | A view arrives with diminished or empty action offers | 26 / 11 | I-07 and I-16 |
| 3 | Run admission refuses a request without a usable correction | 24 / 11 | I-06 covers a usable Run remedy |
| 4 | An advertised key or type action has no usable focused receiver | 22 / 9 | I-21 |
| 5 | An observation ID is mistaken for an actionable target | 21 / 7 | I-22 |
| 6 | Recovery tools point to a wait or a human return that cannot resolve the failure | 20 / 8 | I-23 complements I-14, I-15 and I-19 |
| 7 | Key spellings and shortcuts differ across action forms | 18 / 8 | I-24 |
| 8 | Observe repeatedly discards the capture and issues no binding | 17 / 5 | I-07 and I-15 |
| 9 | Session open fails before any tester action | 15 / 3 | I-25 |
| 10 | Expanded request forms produce serial validation loops | 12 / 9 | I-26 |
| 11 | Owned dialogs and popups interrupt input or settlement | 11 / 5 | I-27 |
| 12 | A zero-dispatch refusal can spend the observation context | 8 / 5 | I-28 |
| 13 | Visual proof consumes much of each action or step budget | 7 / 2 | I-05 and I-14 |
| 14 | Dry-run replies do not distinguish validation from live readiness | 4 / 2 | I-26 |
| 15 | A visual Run settles its first step and strands the rest | 3 / 2 | I-29 |

| Ease pattern to keep | Attempts / lanes [MEASURED] |
|---|---|
| Successor context and evidence in the same reply | 43 / 11 |
| Verified visual action on live geometry | 42 / 11 |
| The first observation is ready to act on | 35 / 9 |
| Receipts distinguish no input, delivery and effect proof | 28 / 11 |
| Bound semantic actions provide proof of the actual effect | 24 / 7 |
| Read-only diagnostics survive degraded observation | 20 / 6 |
| Specific validation and complete discovery let the agent self-correct | 16 / 7 |
| Batched and single-step Runs retain independently verified receipts | 7 / 5 |

## Do not copy from ViewPoint (VP)

1. A session journal of every frame with a hard size limit that ends the session.
2. Creating sessions by clicking a window on the user's desktop (focus theft).
3. Any cap, reservation or inherited resource without a gauge, a warning and self-reclaim on owner death.
4. Pixel and OCR rules as the only way to read critical UI.
5. Fixed blind sleeps, and "restart to stay alive" as the normal operating mode.

## Pending inputs

- The ViewPoint operator keeps a running friction and strength log. Notable additions are merged here with the source `VP`.
- Results of the parallel code audit (`CA`), the transcript friction mining (`T`), and the strategy pass that follows them.

## Log

- 21 Dec: list created with 8 candidates (LV, Standpoint orchestrator).
- 21 Dec: merged the ViewPoint field report. I-01, I-02, I-04, I-05, I-07 and I-08 updated; I-09 to I-19 and the "Do not copy" section added.
- 21 Dec: merged the tester transcript friction (source T). Added I-20 to I-29 and the friction and ease tables.
- 22 Dec: merged the ViewPoint operator's second look. Added I-30 to I-33. Note: the one-step commands belong to its wrapper layer, not to ViewPoint.
