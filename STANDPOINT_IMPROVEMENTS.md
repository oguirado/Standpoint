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
