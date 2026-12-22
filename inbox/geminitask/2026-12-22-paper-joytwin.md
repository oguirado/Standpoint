---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: run-20261222-p551400-7f3a
key: paper-joytwin
target: wiki
order: P551400
---

**TL;DR:** JoyTwin (`arXiv:2612.07498v1`, read in full including Appendix A on 2026-12-22) pairs a slow Planner (`GPT-6.2 Astra`, medium reasoning effort) with a fast single-pass Executor (`jev-1.14.0`, no chain-of-thought) via `delegate` / `check` / `pause` and a 4-field intent tuple $\mathcal{I}_k = (g_k, \mathcal{A}_k, \phi^{\text{done}}_k, \phi^{\text{help}}_k)$. A serialized input arbiter enforces atomic version checks ($e = e_t \land k = k_t$, Eq. 3), discarding 1.89% of Executor decisions; direct Planner control or `pause` increments $e$ and releases Executor-held inputs. Across 28 matchups (12 single-agent 75 s, 16 competitive 60 s across 8 two-leg series, shared deterministic seed), JoyTwin wins 20–6–2 (21.0/28.0 H2H points vs. 7.0/28.0 for VISTA) at 32.7% lower total API cost ($0.166 vs. $0.739 per H2H point). The paper includes no prompts, no linked code repository or licence, no ablation study, and no explicit specification of cold-start behavior before the first plan.

## 1. Primary-source claims

| claim | literal quote, two lines at most | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| Intent tuple handed from Planner to Executor (fields $g_k$, $\mathcal{A}_k$, $\phi^{\text{done}}_k$, $\phi^{\text{help}}_k$) | "Calling delegate activates or updates the Executor with a structured intent tuple $\mathcal{I}_k = (g_k, \mathcal{A}_k, \phi^{\text{done}}_k, \phi^{\text{help}}_k)$" / "a bounded set of up to six Planner-authorized auxiliary controls (each designated as a tap or hold key/mouse button with a short semantic label)" | https://arxiv.org/html/2612.07498v1 | 2026-12-22 | up to 6 auxiliary controls | primary |
| Executor inputs and motion cue interval ($\Delta$) | "the Executor receives the current frame $o_t$ paired with an optional prior frame $o_{t-\Delta}$ ($\Delta \geq 180$ ms, providing explicit visual motion cues), together with the active intent $\mathcal{I}_k$ and currently held inputs $H_t$" | https://arxiv.org/html/2612.07498v1 | 2026-12-22 | $\geq 180$ ms | primary |
| Executor movement and camera choice space | "The action space consists of 17 options, including stopping, movement in eight directions, moving forward while turning ($\Delta x = \pm 40$), horizontal camera rotation ($\Delta x = \pm 75$), vertical camera rotation ($\Delta y = \pm 55$), and jumping either in place or while moving forward." | https://arxiv.org/html/2612.07498v1 | 2026-12-22 | 17 options; $\Delta x = \pm 40, \pm 75$; $\Delta y = \pm 55$ | primary |
| Version check (Eq. 3) and atomic submission | "The resulting action $(m_t, a_t)$ is applied only if delegation remains active and $e = e_t \land k = k_t$." / "The check and action submission are performed atomically." | https://arxiv.org/html/2612.07498v1 | 2026-12-22 | none | primary |
| Input ownership / arbitration when both want control | "Updating the delegated intent increments $k$, while direct Planner control or suspension of the Executor increments $e$ and releases inputs held by the Executor." / "pause suspends the Executor and reclaims exclusive input control for 2D menus or direct input batches." | https://arxiv.org/html/2612.07498v1 | 2026-12-22 | none | primary |
| Stale action discard rate under Eq. 3 | "Our version-based action validation mechanism (Eq. 3) discards only 1.89% of Executor decisions across JoyBean Bench." | https://arxiv.org/html/2612.07498v1 | 2026-12-22 | 1.89% | primary |
| Two-step status confirmation (Eq. 4) | "JoyTwin notifies the Planner only after two consecutive identical status reports: $s_{t-1} = s_t \in \{\textsc{done}, \textsc{help}\}$." / "Each confirmed status triggers a single notification, while the Executor continues to operate." | https://arxiv.org/html/2612.07498v1 | 2026-12-22 | 2 consecutive reports | primary |
| Models and reasoning effort for each part | "the Deliberative Planner uses OpenAI’s GPT-6.2 Astra (medium reasoning effort)" / "and the Reactive Executor uses TypeSafe AI’s jev-1.14.0" / "without chain-of-thought generation (243.5 ms median API RTT in our 3D suite)." | https://arxiv.org/html/2612.07498v1 | 2026-12-22 | 243.5 ms median API RTT | primary |
| Evaluation measures, matchups, and run count | "Each win, draw, and loss earns 1, 0.5, and 0 points, respectively, across 28 matchups (12 single-agent comparisons and 16 competitive matches)" / "under strict real-time execution at a shared deterministic seed (75 s single-agent score-attack games and 60 s 1v1 arenas)." | https://arxiv.org/html/2612.07498v1 | 2026-12-22 | 28 matchups (40 episodes); 75 s / 60 s | primary |
| Concurrent execution overlap and cadence | "It executes 2,807 control steps at an average frequency of 2.56 Hz during active delegation, with a median inference latency of 243.5 ms compared to 5.98 s for the Planner." / "Notably, 90.7% of these steps are executed while the Planner is performing inference" | https://arxiv.org/html/2612.07498v1 | 2026-12-22 | 2,807 steps; 2.56 Hz; 243.5 ms; 5.98 s; 90.7% | primary |
| Cost reduction and visual context batch eviction | "reduces inference costs by 30.8% in single-agent games, 34.6% in competitive 1v1 matches, and 32.7% overall across JoyBean Bench." / "reducing the cost per H2H point from $0.739 to $0.166." / "the Planner retains up to nine frames before reducing the image history to six." | https://arxiv.org/html/2612.07498v1 | 2026-12-22 | -32.7%; $0.166 vs. $0.739/pt; 9→6 frames | primary |
| Admitted losses and limitations (§5, §6.3, Table 3) | "The current discrete action space could be extended to support more precise visuomotor control, particularly in tasks requiring accurate aiming." / "incorporating a longer visual history into the Executor could improve temporal and spatial awareness." | https://arxiv.org/html/2612.07498v1 | 2026-12-22 | 6/28 losses (0–2 in High-Noon Gallery Duel) | primary |

## 2. What the sources disagree about

- **Executor cadence across sections:** Fig. 1 / §1 / §3 state `~2.6 Hz` and §6.2 states `2.56 Hz` average during active delegation (median latency `243.5 ms`), whereas Table 5 (the 12 single-agent games only) reports `2.20 Hz` realized delegated cadence (`244.7 ms` median per-episode latency; `245 ms` in the aggregate row), and §6.1 reports `3.18 Hz` in Lagoon Armada Duel.
- **Planner latency range:** Fig. 1 gives `~4.6–7.6 s/turn`, §3 gives `4–8 s` in the problem formulation, §1 cites `4–7 s` for synchronous single-loop VLMs, and §6.2 / Table 5 report `5.98 s` median Planner latency.
- **Episode vs. matchup count:** §6.2 states "the Executor is activated by the Planner in all 28 episodes on JoyBean Bench", whereas Table 2 separates "Overall Suite (28 Matchups)" from "Overall Suite (All 40 Episodes)" (12 single-agent + 16 competitive = 28 matchups, or 40 per-agent episodes across both 1v1 seats).
- **Exact `e = e_t ∧ k = k_t` vs. `delegate` preservation:** §3.2 states updating the intent increments `k` and "Actions generated under outdated versions are discarded", while also noting "Intent updates may preserve existing movement inputs to avoid unnecessary interruptions" without specifying which conditions preserve vs. release them.

## 3. What was looked for and not found

- **Cold-start behavior while there is no plan yet:** Not stated in `https://arxiv.org/html/2612.07498v1` (the paper describes the Executor loop only "Whenever delegation is active" and does not specify what inputs are sent before the first `delegate` call or first Planner response).
- **Ablation study ("what is lost when each part is taken away"):** Not present in `https://arxiv.org/html/2612.07498v1` (no runs disabling Eq. 3 version guard, Eq. 4 two-step confirmation, prior frame $o_{t-\Delta}$, batch frame eviction 9→6, or authorized auxiliary action head $\mathcal{A}_k$; the only comparison is JoyTwin vs. VISTA).
- **Exact Planner and Executor prompts / tool schemas:** Not present in `https://arxiv.org/html/2612.07498v1` or its Appendix A (Appendix A contains only the JoyBean Bench game catalog, Table 4, Table 5, Fig. 5, and Fig. 6).
- **Linked public code repository and licence:** No repository URL or software licence is linked from `https://arxiv.org/html/2612.07498v1` or `https://arxiv.org/abs/2612.07498v1` (the only external URLs in the HTML paper are the API pricing/model doc links `https://developers.openai.com/api/docs/pricing` and `https://docs.typesafe.ai/models`, plus standard arXiv/LaTeXML boilerplate links).
- **Multi-seed repeated runs / variance:** Not found in `https://arxiv.org/html/2612.07498v1` (Table 2 caption specifies "a shared deterministic seed", with 1 run per single-agent game and 2 seat-swapped matches per competitive arena; no error bars or multi-seed trials are reported).
- **Detailed per-game 1v1 telemetry (Executor steps, overlap, discard rate per game):** Not found in `https://arxiv.org/html/2612.07498v1` (Table 5 reports per-game execution telemetry only for the 12 single-agent games, not the 16 competitive 1v1 matches).
