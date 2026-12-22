---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-20261222-2215z-p551300
key: paper-autopilot
target: wiki
order: P551300
---

**TL;DR:** AutoPILOT (`arXiv:2611.28202v1`) has the model write a Python `run(api)` controller (with NumPy, up to 120 s in Docker) or an open-loop `run_macro` (up to 200 actions) at run time, reading only `720×1280×3` RGB frames plus clock, budgets, and `reset_epoch`. It stops or wakes on six events (polled every 0.25 s), including a screen-watch scene-change check (≥50% change vs ~1 s earlier held 3 frames). On AFK-Bench (120 games; 3 seeds for GPT-6.1 Sol, 1 seed for other models), GPT-6.1 Sol reaches 68.6% real-time SR vs 38.3% for VISTA, though an open-loop `run(api)` ablation without `api.observe()` still wins 78/120 vs 83/120 (`p = 0.30`).

## 1. Evidence table

| Claim | Literal quote | URL | Date read | Number / unit | Source |
|---|---|---|---|---|---|
| Language, runtime, and sandbox limits for controllers | "A controller is a function run(api) that a background worker executes for up to 120 s. It runs in a Docker sandbox with one CPU, 1 GB of memory, 60 s of CPU time, no network and no access to the game or host files. Python, NumPy and a run_macro helper are available." | https://arxiv.org/html/2611.28202v1 | 2026-12-22 | 120 s; 1 CPU; 1 GB memory; 60 s CPU time | primary |
| Controller API functions and frame format | "api.observe() returns the latest frame as a 720 × 1280 × 3 RGB array together with the public state: the game clock, the remaining budgets and reset_epoch." / "api.act(action) sends one action in the format above, which counts as one step toward the step budget." | https://arxiv.org/html/2611.28202v1 | 2026-12-22 | 720 × 1280 × 3 RGB | primary |
| How controllers find objects without a model | "a controller in the hostile real-time game Praxis Fighter X, verbatim: it locates the ship and nearby bullets by color, dodges while firing, and hands control back when its loop ends." / "the model sees rendered frames together with the game clock and its remaining budgets, but never the game state or the DOM, from which only restart and decision-screen events are derived (App. B)." | https://arxiv.org/html/2611.28202v1 | 2026-12-22 | none | primary |
| Control rate, model latency, and overlap | "A model call takes 6.1 s at the median, 10.7 s at the 75th percentile and 18.1 s at the 90th. A controller acts every 0.41 s, measured as the median interval between its actions." / "In the direct-API runs, a controller plays alone for 55.5% of game time, the model thinks while no controller runs for 40.3%, and both happen at once for 1.5%, which is 3.5% of inference time." | https://arxiv.org/html/2611.28202v1 | 2026-12-22 | 6.1 s / 10.7 s / 18.1 s; 0.41 s; 55.5% / 40.3% / 1.5% / 3.5% | primary |
| Wake polling and screen-watch stop rule | "It polls every 0.25 s for one of the wake events of Sec. 3.3." / "A scene change fires when at least half of the screen differs from the frame about one second earlier and the new screen then holds for three frames, so a flash or continuous motion does not trigger it." | https://arxiv.org/html/2611.28202v1 | 2026-12-22 | 0.25 s poll; ≥50% screen; ~1 s; 3 frames; 10 s optional static check | primary |
| Who may act and when a controller is replaced or stopped | "A new controller replaces the running one, and act stops it." / "After waking, the model can keep, replace or stop (with act) the running controller." | https://arxiv.org/html/2611.28202v1 | 2026-12-22 | none | primary |
| Benchmark size, runs, seeds, and budgets | "The main results with GPT-6.1 Sol consist of three runs over all 120 tasks with random seeds 42, 43 and 44, which Tab. 11 reports separately. All other configurations are run once per task, with seed 42." / "100 model calls, 2000 s of game time or 2000 environment steps." | https://arxiv.org/html/2611.28202v1 | 2026-12-22 | 120 tasks; 3 seeds (360 eps) GPT-6.1 Sol; 1 seed others; 100 calls / 2000 s / 2000 steps | primary |
| Main real-time results and API cost | "AutoPILOT nearly doubles the real-time success rate of existing harnesses: 68.6% against 38.3% for VISTA and 38.9% for Codex with GPT-6.1 Sol, and 53.3% against 30.0% and 32.5% for VISTA and Claude Code with Claude Opus 5.5, while costing $0.89 per episode against $1.50 for VISTA with GPT-6.1 Sol (Tab. 4)." | https://arxiv.org/html/2611.28202v1 | 2026-12-22 | 68.6% vs 38.3% vs 38.9% SR; $0.89 vs $1.50/ep | primary |
| Component ablations (GPT-6.1 Sol, real time) | "Without controllers, which reduces AutoPILOT to batching actions into macros, success in hostile real-time environments drops from 62.5% to 50.8%, with fewer steps and more model calls." / "Removing both drops AutoPILOT to 45.8% overall and 22.5% in hostile real-time environments." | https://arxiv.org/html/2611.28202v1 | 2026-12-22 | 62.5% to 50.8% hostile (no ctrl); 45.8% overall / 22.5% hostile (neither) | primary |
| Open-loop vs closed-loop controller ablation | "Programs that cannot read the screen at run time still win 78 of 120 tasks, against 83 for the full harness and 80 without controllers. Exact McNemar tests give p = 0.30 and p = 0.79." / "Reading the screen at run time adds five wins, a difference that is not significant." | https://arxiv.org/html/2611.28202v1 | 2026-12-22 | 78/120 vs 83/120 vs 80/120; p = 0.30, p = 0.79 | primary |
| How failed real-time episodes end | "In real time, all 113 failed episodes of AutoPILOT end with a used-up budget: game time in 44, steps in 42 and model calls in 27. Of VISTA’s 222 failed episodes, 208 end by exhausting its 100 model calls and 14 end earlier, before any budget is used up." | https://arxiv.org/html/2611.28202v1 | 2026-12-22 | 113 AutoPILOT fails (44/42/27); 222 VISTA fails (208/14) | primary |
| Author-admitted limitations | "AutoPILOT relies on model-written perception and control code, which is easier in 2D browser games than in cluttered 3D scenes. In hostile real-time environments most of its wins come after a restart, so winning an unseen real-time game at the first attempt remains open." / "Models also rarely let a controller keep playing after a handoff, and doing so by default did not add wins, as Sec. F.3 reports." | https://arxiv.org/html/2611.28202v1 | 2026-12-22 | none | primary |

## 2. What the sources disagree about

Only one primary source (`https://arxiv.org/html/2611.28202v1`) was read, so these are internal tensions in the paper itself:
- **Closed-loop vs open-loop value:** Sec. 3 frames `run(api)` reading frames at run time as the core mechanism, while App. F.3 reports that blocking `api.observe()` still wins 78/120 vs 83/120 (`p = 0.30`, not significant).
- **Thinking/acting overlap:** Sec. 3.3 supports keeping a controller running after a handoff, but App. F.3 shows it stops within 1 s in 83% of handoffs (2.3% Codex app server / 3.5% direct-API inference-time overlap) and forcing overlap gave no extra wins (7/36 vs 8/36).
- **Game-state isolation:** Sec. 3 states the agent "never" sees the game state or DOM, whereas App. B details two signals derived from game state (automatic restart notices / `reset_epoch`, and decision-screen notices polled every 0.25 s on 4 of 120 hostile real-time tasks).
- **First-attempt SR scope:** Sec. 5.3 cites 11.7% (AutoPILOT) vs 8.3% (VISTA) without restarts on hostile real-time games, whereas App. F.4 cites 45.3% vs 35.0% overall across 360 episodes.

## 3. What I looked for and did not find

- **AutoPILOT source-code repository and licence:** Searched the full HTML text and external links of `https://arxiv.org/html/2611.28202v1` for `github`, `gitlab`, `huggingface`, `repo`, `licence`, and `license`. The only GitHub/Hugging Face URLs in the paper are for external model/post references (`https://github.com/Tencent-Hunyuan/Hy4-flash`, `https://huggingface.co/zai-org/GLM-5.3-Flash`, `https://lilianweng.github.io/posts/2026-07-04-harness/`). No repository URL or software licence for AutoPILOT itself was found in the paper.
- **Median/max length of generated controllers (lines of code or tokens):** Searched `https://arxiv.org/html/2611.28202v1` for `lines of code`, `short Python`, and controller-length distributions; the paper describes `run(api)` only as "a short Python function" (Sec. 3.2) and gives a single verbatim example in Fig. 2b, with no length statistics.
- **Explicit rewrite-trigger policy beyond wake events:** Searched App. B and App. C of `https://arxiv.org/html/2611.28202v1` for `rewrite` and `replace`; no fixed automatic rewrite threshold is stated beyond wake events returning control so the model may "keep, replace or stop (with act)" the controller.
