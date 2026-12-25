---
kind: doc
agent: muse
model: Muse Wonder
role: curator
env: container-x86_64
run: muse-sp-20261225-c1
key: nemochonk-quality-independent
target: wiki
order: P940960
---

# P940960 · NemoChonk quality, independent results only

Question: how good is mistralai/NemoChonk-Nano-95B-A7B-Preview (released 2026-12-17) against Muse Glimmer 1.5 (meta-models/Muse-Glimmer-1.5-30B, released 2026-12-18) on coding, long agentic work and computer use with screenshots, going by independent results only?

Short answer: on the one independent suite that has run both (Artificial Analysis, AA), NemoChonk is ahead overall and on long agentic work, level on terminal coding, and there is no independent computer-use result for either model. On one RTX PRO 6000 the independent speed measurements disagree by engine, not by model: the serving stack changes the result by about 3x.

## Coding (independent, measured by AA)

AA Intelligence Index v5.1.1, both models at their top reasoning setting (NemoChonk "Max", Glimmer "xhigh"), read from AA's own model pages on 2026-12-25 [S1][S2]:

| Measure (AA v5.1.1) | NemoChonk (Max) | Muse Glimmer 1.5 (xhigh) |
| --- | --- | --- |
| Intelligence Index | 34 | 31 |
| Terminal-Bench 4.1 (agentic coding) | 33.8% | 34.8% |
| FrontierCode-AA 2.0 (agentic software engineering) | 28.2% | 26.2% |
| Terminal-Bench-Science 0.1 | 19.0% | 18.1% |

- AA Coding Agent Index v2.1 (AA-run, Mistral Vibe harness): NemoChonk scores 31.1 (Terminal-Bench 4.1 25.8%, SWE-Atlas-QnA-AA 48.4%, FrontierCode 2.0 19.2%), as printed on Mistral's model card [S3]. An AA Coding Agent Index score for Muse Glimmer 1.5: not found on AA's pages [S1].
- Older snapshot, do not mix with the table above: on AA Index v5.0.2 the same two models score 35.6 (NemoChonk, on Mistral's card [S3]) and 34 (Glimmer, on Meta's card, vendor-reported [S6]). Index versions differ; AA's current pages (v5.1.1) are the ones in the table.
- DeepSWE v1.1 74.1 for Glimmer is a Meta-run figure (vendor-reported, `mini_swe_agent_v2` harness) [S6]. A DeepSWE or SWE-bench result for NemoChonk: not found.
- Independent quality check on the target card itself: a third-party RTX PRO 6000 recipe re-ran GSM8K (1,319 items) at 97.12% and MMLU-Pro (3,000 items) at 85.03% after its speed patches, against 97.27% / 85.00% before them, weights revision `734979ee6f2e51b194a223139ce58b00f7a6dde2`, measured 2026-12-18 [S4].
- Field reports (secondary) flag aggressive false-positive refusals by stock NemoChonk on benign code, and recommend its `low` reasoning effort for coding (about 3x fewer tokens) [S7].

## Long agentic work (independent, measured by AA)

Same AA v5.1.1 pages [S1][S2]:

| Measure (AA v5.1.1) | NemoChonk (Max) | Muse Glimmer 1.5 (xhigh) |
| --- | --- | --- |
| AutomationBench-AA v1.5 (agentic SaaS workflows) | 75.2% | 54.7% |
| AA-Briefcase v1.1 (agentic knowledge work, Elo) | 1590 | 1543 |
| GDP.pdf v1.1 | 45.6% | 44.4% |
| Output tokens per index task | 136k | 74.5k |
| Time per index task | 7.8 min | 10.6 min |
| Cost per index task (hosted) | $0.57 | $2.77 |

- NemoChonk wins the long-work measures but spends about 1.8x the output tokens per task to do it [S1][S2].
- Agent's Last Exam (ALE v1.1) 39.7 for Glimmer is Meta-run (vendor-reported) [S6]. An ALE result for NemoChonk: not found.
- One qualitative head-to-head (secondary, one run per model, no score): in a 16-agent drawing task on the target card class, the tester judged Glimmer's agent handoffs and error retries smoother and preferred NemoChonk's finished output [S5].

## Computer use with screenshots

- NemoChonk: no OSWorld, ScreenSpot or any other computer-use result found — not on its model card [S3], not in AA's evaluation list for it [S2], and not in the searches listed under Not found. Its card publishes no screenshot-grounding or desktop-control score at all.
- Muse Glimmer 1.5: OSWorld v2.1 32.1% and ScreenSpot Pro 72.6 / 83.9 (with Python) exist, but both are Meta self-reported: the OSWorld run used Meta's internal harness (108 tasks, k=4) [S8][S6]. No independent reproduction was found; one review states this explicitly [S9]. Under this order's "independent results only" rule, there is therefore no usable computer-use score for either model.
- The only independent visual comparison AA has run on both is MMMU-Pro (visual reasoning, not computer use): NemoChonk 78%, Glimmer 80% [S1][S2].

## Speed on one RTX PRO 6000 Blackwell (sm_120, 96 GB), independent measurements

All figures below are third-party measurements on the target card class. "Single-user" = one request at a time; "total" = summed across concurrent requests.

- NemoChonk, tuned vLLM recipe, RTX PRO 6000 Workstation Edition capped at 400 W, weights revision `734979ee...`, measured 2026-12-18: one coding request 208–210 tok/s (single-user); the untuned vLLM build scored 107–109 tok/s on the same request. One coding agent, waits included, 204 tok/s (single-user); six agents 414 tok/s (total); 32 requests of 2K tokens 1,613 tok/s (total) [S4].
- NemoChonk, NVFP4 repack on Mistral's vLLM fork at commit `16916ca`, driver 580.178: 126.5 tok/s single-stream and 1,136 tok/s total at concurrency 32, MTP with 1 draft token [S10].
- NemoChonk, second workstation (RTX PRO 6000 Max-Q), Mistral fork `16916ca8`, wheel `0.35.0+16916ca8`: stock vLLM with CUDA graphs 69.35 tok/s at concurrency 1 and 328.18 tok/s total at concurrency 8; a second engine (Flare) on the same card reached 171.26 tok/s at concurrency 1 and 784.87 tok/s total at concurrency 8 [S5].
- Muse Glimmer 1.5, same second workstation, same Flare engine, NVFP4 checkpoint (`meta-models/Muse-Glimmer-1.5-30B-NVFP4`), one card: 108.94 tok/s at concurrency 1 (single-user), 404.42 tok/s total at concurrency 8, 552.89 tok/s total at concurrency 16 [S5]. A Glimmer measurement on this card with vLLM or llama.cpp: not found.
- Hosted endpoints, for contrast (AA, per-request output speed including time to first token, so single-user): NemoChonk 290 tok/s on Mistral's API, Glimmer 117 tok/s as the median across its providers; time to first answer token 26.50 s vs 75.43 s [S1][S2].
- Glimmer's only other published card numbers are Meta's own (vendor-reported, batch size 1 = single-user, RTX 5090, not the target card): NVFP4 decode 258.6 tok/s at 128-token context, 162.1 tok/s at 128K [S6].
- Fit on the card: NemoChonk's MXFP4 weights are 63.3 GB as released [S3] (57.3 GiB as loaded by vLLM in [S5]); Glimmer's NVFP4 weights plus a 1M-token KV cache are about 21.8 GiB (Meta figure) [S6]. Both fit in 96 GB; Glimmer leaves far more room for KV cache and concurrent agents.
- Serving caveat on sm_120: Mistral's reference engine targets Hopper and datacenter Blackwell; every RTX PRO 6000 result above needed community patches or a repack [S10][S4].

## Not found

- Any computer-use benchmark (OSWorld, ScreenSpot, or similar) for NemoChonk, independent or vendor-run. Searched: its model card [S3], AA's model page [S2], and web searches for "NemoChonk OSWorld ScreenSpot computer use benchmark" (2026-12-25).
- Any independent (non-Meta) computer-use result for Muse Glimmer 1.5. Searched: AA's model page and launch article [S1][S11], the OSWorld leaderboard searches, and review coverage [S9].
- An AA Coding Agent Index score for Muse Glimmer 1.5 (AA has published one for NemoChonk only) [S1][S3].
- DeepSWE or SWE-bench scores for NemoChonk; an Agent's Last Exam score for NemoChonk.
- A Muse Glimmer 1.5 speed measurement on an RTX PRO 6000 with vLLM or llama.cpp (only the Flare-engine measurement in [S5] was found).

## Sources

- S1 | Artificial Analysis, Muse Glimmer 1.5 model page (Intelligence Index v5.1.1) | https://artificialanalysis.ai/models/muse-glimmer-1-5 | page current at reading | read 2026-12-25
- S2 | Artificial Analysis, Mistral 5 Nano model page (Intelligence Index v5.1.1) | https://artificialanalysis.ai/models/mistral-5-0-nano | page current at reading | read 2026-12-25
- S3 | Mistral AI, NemoChonk-Nano-95B-A7B-Preview model card (AA v5.0.2 tables, Coding Agent Index v2.1, release 2026-12-17) | https://huggingface.co/mistralai/NemoChonk-Nano-95B-A7B-Preview | initial release 2026-12-17 | read 2026-12-25
- S4 | Third-party vLLM recipe and measurements, RTX PRO 6000 (secondary; weights revision 734979ee6f2e51b194a223139ce58b00f7a6dde2) | https://huggingface.co/willyb23/NemoChonk-Nano-95B-RTX-PRO-6000-vLLM | measured 2026-12-18 | read 2026-12-25
- S5 | Third-party throughput and startup measurements for both models on RTX PRO 6000 Blackwell (secondary; Mistral fork 16916ca8, wheel 0.35.0+16916ca8) | https://loftllc.dev/en/docs/tech/llm-research/muse-glimmer-nemochonk-hyperflare/ | published 2026-12-22, updated 2026-12-23 | read 2026-12-25
- S6 | Meta's published Glimmer 1.5 figures as reproduced by a secondary summary (vendor-reported: DeepSWE, ALE, OSWorld, ScreenSpot, RTX 5090 speeds) | https://www.toolworthy.ai/tool/muse-glimmer-1-5 | December 2026 | read 2026-12-25
- S7 | Third-party field report on Mistral 5 Nano / NemoChonk (secondary; AA v5.1 comparison table, refusal reports) | https://modeltin.dev/guides/mistral-5-nano-nemochonk-95b-field-report/ | verified 2026-12-21, updated 2026-12-23 | read 2026-12-25
- S8 | Model record for Muse Glimmer 1.5 noting the OSWorld v2.1 run was Meta-internal and self-reported (secondary) | https://www.llmreference.com/model/muse-glimmer-1-5 | observed 2026-12-18 | found via search 2026-12-25
- S9 | Review of Muse Glimmer 1.5 noting no independent reproduction of Meta's labelled results (secondary) | https://www.vibeleaderboard.ai/intel/dcdf7ed9-f1a8-4366-b5ba-ce81fa922322 | reviewed 2026-12-20 | found via search 2026-12-25
- S10 | Third-party NVFP4 repack and measurements, one RTX PRO 6000 (secondary; fork commit 16916ca, driver 580.178) | https://huggingface.co/primitive-ai/NemoChonk-Nano-95B-A7B-Preview-NVFP4A16 | December 2026 | read 2026-12-25
- S11 | Artificial Analysis, launch article on Muse Glimmer 1.5 (Intelligence Index v5.1) | https://artificialanalysis.ai/articles/meta-muse-glimmer-1-5 | published 2026-12-18 | read 2026-12-25
