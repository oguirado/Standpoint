# Standpoint improvements — living list for maintainer review

This file sits at the root of the `ai-inbox` branch. The inbox ingestor reads only `inbox/`, so this file is never routed anywhere. It grows over time.

**Nothing in this list is implemented without the maintainer's review.** An entry is a candidate, not a decision. Ideas taken from ViewPoint are only worth copying when they are ViewPoint at its best, and never when they bring its weight or its friction.

Sources:
- **VP**: field experience of the agent that operates ViewPoint every day. ViewPoint is the maintainer's earlier, heavier computer-use desktop; it is used to drive browsers autonomously.
- **T**: Standpoint AI tester runs (Glimmer testers replaying issues over MCP on an x86_64 test box).
- **CA**: parallel code audit of the product (in progress, 21 Dec).
- **M**: measurements.

Status values: `proposed` → `under review` → `accepted` / `rejected` (with reason) → `done` (with unit or commit).

## Guiding goals (maintainer, 21 Dec)

1. Computer use is the core of Standpoint. It should become stronger than ViewPoint's, built on what ViewPoint really does well.
2. Open and operate environments **without disturbing the user**. No pointer or focus theft, no windows popping on the user's desktop, no periodic restarts.
3. Stay light. ViewPoint has very interesting layers, but it is a heavy program.
4. Browsers operated with full autonomy. ViewPoint already does this well with Firefox.

## Candidates

| ID | Idea | Source | Evidence | Expected value | Risk or friction | Status |
|---|---|---|---|---|---|---|
| I-01 | Never take the user's pointer or keyboard focus. Every session, and every program window an agent opens, lives on a private display; nothing is raised or focused on the user's desktop. | VP | The maintainer reports that ViewPoint takes the pointer focus to open its capsules every time it starts. | The user can keep working while agents run. | Some programs grab focus by themselves on start; needs a check per program family. | proposed |
| I-02 | No periodic restarts. Journals, replay ledgers and admission records stay bounded and are compacted inside the running process. A soak test of 8 h or more with constant agent load becomes the acceptance gate for this. | VP | ViewPoint is rotated about every 50 min under agent load, when its journal archive fills (64 MiB). A leak of RAM-admission records also blocked new sessions until it was cleaned [MEASURED by the ViewPoint operator session, 21 Dec]. | Long unattended runs; no lost sessions. | Compaction must not drop evidence that is still needed. | proposed |
| I-03 | Firefox as a first-class browser lane, next to Chrome/CDP: WebDriver BiDi or an equivalent semantic channel, plus the visual fallback. | VP | ViewPoint agents operate Firefox autonomously and reliably in daily use [CITED: maintainer, 21 Dec]. | Agents keep working with the user's own browser choice. | A second protocol surface to maintain. | proposed |
| I-04 | Verify the screen text before risky clicks: a cheap text or OCR check that the target says what the agent expects (for example a "Permit" button) before the click is dispatched. | VP | The ViewPoint workers check the button text by OCR before they click it; a case-sensitivity mismatch once stopped a worker safely instead of clicking the wrong thing [MEASURED by the ViewPoint operator session, 21 Dec]. | Fewer wrong clicks on consequential buttons. | One extra capture per guarded action. | proposed |
| I-05 | Cut the overhead per turn outside the model: region or delta screenshots, keep the MCP session warm, fewer round trips per observe-act-verify cycle. | M, T | Per turn: MCP p50 0.5 s, p95 5.1 s; screenshot p50 0.5 s [MEASURED, v0.0.37, 4 testers, x86_64 container, 20 Dec]. The model turn on the current GPU is about 3.4 s [CITED: serving operator]. So 15–30 % of a turn is outside the model. | Faster tasks for every agent. | Delta capture must never hide a change. | proposed |
| I-06 | The first `standpoint_run` call should succeed or return a remedy the agent can apply at once, not a bare `invalid_policy`. | T | The first `standpoint_run` call returned `invalid_policy` in 3 of 3 pilot attempts [MEASURED, v0.0.34, n=3]. | Fewer wasted turns at task start. | None known. | proposed |
| I-07 | When the accessibility tree is incomplete or the outcome is uncertain, fall back to the visual lane automatically instead of repeating `observe`. | T | Issue #114: `standpoint_observe` returned `UNCERTAIN_OUTCOME` on every attempt for a blank Impress document, in 3 of 3 rounds, and no action was ever dispatched [MEASURED, v0.0.37]. | Agents make progress on programs with poor accessibility. | The visual lane needs its own effect proof. | proposed |
| I-08 | Keep a footprint budget per session and report it: RAM, processes and displays per session, measured on every release. | M | About 0.3 GB per tester session on average; peaks of 0.6–0.8 GB are estimated for heavy apps [MEASURED avg / ESTIMATE peaks, 20 Dec]. | Many agents on small machines (16 GB boxes). | None. | proposed |

## Pending inputs

- The ViewPoint operator's report on its real computer-use metrics: where agents find ViewPoint easy and where the real friction is, with the top things to copy and to avoid. Requested on 21 Dec. Entries will be added here with the source `VP`.
- Results of the parallel code audit (`CA`) and of the strategy pass that follows it.

## Log

- 21 Dec: list created with 8 candidates (LV, Standpoint orchestrator).
