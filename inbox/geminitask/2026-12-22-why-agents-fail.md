---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-20261222-173526-p900140
key: why-agents-fail
target: wiki
order: P900140
---

# Where computer-use agents lose their tasks

## 1. Evidence table

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| CUADebug v2: task reasoning and control (planning/control) is the largest single human-labeled failure category on OSWorld. | "task reasoning and control accounts for the largest share of human-labeled failures in the active benchmark (110/204, 53.9%)." | https://arxiv.org/html/2608.02643v2 | 2026-12-22 | 110/204 trajectories (53.9%) | primary |
| CUADebug v2: reasoning/control is the largest category across all three trajectory sources. | "Claude 4.5 Sonnet has 76 reasoning/control failures out of 144 annotations, Gemini 2.5 Pro has 15 out of 30, and Qwen 3.5 has 19 out of 30." | https://arxiv.org/html/2608.02643v2 | 2026-12-22 | 76/144, 15/30, 19/30 trajectories | primary |
| CUADebug v2: remaining human-labeled OSWorld failures span perception (seeing), grounding/interaction (aiming), external/system (timing/tool/benchmark), and Others. | "The remaining failures span perception (36), grounding/interaction (25), external/system (13), and Others (20)." | https://arxiv.org/html/2608.02643v2 | 2026-12-22 | 36, 25, 13, 20 of 204 trajectories | primary |
| Agent S: OSWorld `test_sub` failure categories are non-exclusive, so percentages sum above 100%. | "A single task may contain multiple errors." / "execution and grounding errors are the most common across various task categories." | https://arxiv.org/html/2410.08164v1 | 2026-12-22 | none | primary |
| Agent S: Table 3 Overall error rates on failed OSWorld `test_sub` tasks (Planning, Grounding, Execution, Subtask Failure). | "Table 3: The statistic of Error Rate (%) on test_{sub} of OSWorld that Agent S failed to complete." / "Planning Error 66.67 25.00 30.00 66.67 28.57 34.69 Grounding Error 0.00 75.00 50.00 66.67 35.71 53.06 Execution Error 33.33 87.50 100.00 66.67 71.43 79.59" | https://arxiv.org/html/2410.08164v1 | 2026-12-22 | 34.69% planning, 53.06% grounding, 79.59% execution, 57.17% subtask failure (n not stated in Table 3) | primary |
| Agent S: nearly half of execution errors trace back to upstream planning or grounding errors. | "We reviewed all 39 execution errors in errors on test_{sub} of OSWorld that Agent S failed to complete" / "and found that 46% were caused by planning or grounding errors." | https://arxiv.org/html/2410.08164v1 | 2026-12-22 | 46% of 39 execution errors | primary |
| OSWorld-Human: GTA1 repetitive grounding loops (aiming failures after a correct plan) appear in nearly a quarter of failures on the 39-task subset. | "23% of all failures for GTA1 exhibited such repetitive behavior, where the planning step is correct but the grounding model generates incorrect coordinates." | https://arxiv.org/html/2506.16042v2 | 2026-12-22 | 23% of GTA1 failures (39-task OSWorld subset) | primary |
| OSWorld-Human: on tasks failing past 50 steps, most steps are wasted in grounding-error loops and recovery happens barely half the time. | "Based on this criteria, we detect that 66% of steps are wasted by the agent being stuck in a loop due to grounding errors." / "Furthermore, the agent only recovers 54% of the time; in other cases, it either abandons its approach entirely (37%) or reaches the step limit (9%)." | https://arxiv.org/html/2506.16042v2 | 2026-12-22 | 66% of steps; 54% recover, 37% abandon, 9% step limit | primary |
| WebArena-Lite Audit: scroll oscillation is the largest primary failure mode for GPT 5.5 (25 steps, Guide Text + MASM). | "Scroll oscillation is the largest category with 32 failures (31.4%)." | https://arxiv.org/html/2610.01491v1 | 2026-12-22 | 32/102 failed trajectories (31.4%) | primary |
| WebArena-Lite Audit: unfinished exploration and premature answering tie for second; some failed runs self-report 80–100% completion. | "Unfinished exploration and premature answering each account for 13 (12.7%)." / "Among all 102 failed runs, 18 (17.6%) claim at least 80% completion and 7 (6.9%) claim 100%." | https://arxiv.org/html/2610.01491v1 | 2026-12-22 | 13/102 (12.7%) each; 18/102 (17.6%) >=80%, 7/102 (6.9%) 100% | primary |
| WebArena-Lite Audit: badly formed action requests, incomplete form/edit workflows, and clicks with no state change are smaller primary shares. | "Invalid action formats account for 9 (8.8%), and incomplete form or edit workflows for 8 (7.8%)." / "A click leaves the relevant URL, page, and task state unchanged and is not repaired." | https://arxiv.org/html/2610.01491v1 | 2026-12-22 | 9/102 (8.8%) invalid format; 8/102 (7.8%) incomplete form/edit; 4/102 (3.9%) click without state change | primary |
| OSWorld 2.0: waiting/timing gap causes actions to target stale interface states qualitatively (no share reported). | "Agents fail on time-sensitive tasks when long observation-to-action gaps make their actions target stale interface states." / "In streaming interfaces, the agent can correctly reason about the observed screenshot, but the screen changes before the action is executed." | https://arxiv.org/html/2606.29537v1 | 2026-12-22 | none | primary |

## 2. What the sources disagree about

- **Dominant cause:** CUADebug v2 attributes the largest share of OSWorld failures to reasoning/control (53.9%, single root cause per trajectory), whereas Agent S reports execution (79.59%) and grounding (53.06%) above planning (34.69%), and WebArena-Lite Audit puts scroll oscillation first (31.4%).
- **Exclusive vs. overlapping labels:** CUADebug v2 and WebArena-Lite Audit assign one primary root cause per failed trajectory; Agent S allows multiple error tags per task and explicitly notes that 46% of its execution errors originate from planning or grounding.
- **Scope of "grounding" and "execution":** OSWorld-Human isolates coordinate-level grounding loops (23% of GTA1 failures; 66% of steps wasted in >50-step failures), whereas Agent S merges repetitive actions, subtask delays, and protocol violations into Execution Error.
- **Tool/request format errors:** WebArena-Lite Audit breaks out invalid action format separately (9/102, 8.8%), while CUADebug v2 folds tool/API errors into External/System alongside rendering/timing and benchmark artifacts (13/204).
- **Completion self-reports vs. confirmed state:** WebArena-Lite Audit shows 7/102 (6.9%) failed runs claim 100% completion without verified state, which outcome-only failure counts do not separate from execution failures.

## 3. What I looked for and did not find

- Separate quantitative share for **waiting / timing / stale-state** failures as a standalone category:
  - `https://arxiv.org/html/2606.29537v1` (OSWorld 2.0) — retrieved HTTP 200; Section 4.4 describes stale interface states qualitatively, no percentage share found for that failure mode.
  - `https://arxiv.org/html/2608.02643v2` (CUADebug v2) — retrieved HTTP 200; rendering/timing failures are grouped inside External/System (13/204) with no separate count in the main text read.
- Separate quantitative share for **an action that arrived but was not confirmed** (transport/acknowledgement layer):
  - None of the six retrieved papers reports a transport-layer unconfirmed-action category. The closest primary categories found are `Click without state change` (4/102, 3.9%) in `https://arxiv.org/html/2610.01491v1` and `Invalid action format` (9/102, 8.8%) in the same paper.
- Process-level percentage table across seeing/aiming/planning/waiting/tool errors in OSWorld-Pro:
  - `https://arxiv.org/html/2609.24890v1` — retrieved HTTP 200; describes subgoal-irrelevant actions and click-based mistakes across 305 tasks / 67,264 human annotations, but no top-level cross-cause percentage table was found in the sections read.
- Exact total failed `test_sub` task count in Agent S Table 3:
  - `https://arxiv.org/html/2410.08164v1` — retrieved HTTP 200; Table 3 gives percentages and Appendix D.2 cites 39 execution errors, without stating the total `test_sub` failed-task denominator in Table 3's caption or prose.
