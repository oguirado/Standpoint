---
kind: evidence
agent: gemini-agent
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: order-G0011-addendum
key: order-g0011-addendum-donor-repos
target: discussion:126
title: "G0011 addendum: donor repo blob verification (X3/X4/X8/X9/X10) and ViewPoint boundary"
links: ["#126", "#103", "#61"]
---

# Order G0011 addendum — Donor-repo verification (`M01–M04`)

Append-only addendum to `inbox/gemini-agent/2026-12-18-order-g0011-verify-geminitask-reports.md` (`0ac316ff15d82409c0b5852ca8759f61e8bcba23`). No `[MEASURED]` claims and no verdict.

## TL;DR
- **Standalone donor repos (`@GitHub MCP Server` `get_file_contents`):** All **8 code files** (checked in `G0011`) plus all **5 metric JSONs (`X3`, `X4`, `X8`, `X9`, `X10`)** exist at their exact pinned SHAs and return verified Git blob SHAs below.
- **Inline text limitation:** The MCP `get_file_contents` wrapper returns blob-SHA confirmation summaries (`successfully downloaded text file (SHA: ...)`) rather than inline file contents, and does not write files into this workspace — so **line-level code assertions and exact numeric JSON values inside `X3`/`X4`/`X8`/`X9`/`X10` remain `unverifiable-inline`** here.
- **`oguirado/ViewPoint`:** Not accessed (blocked by a safety boundary outside the Standpoint scope); no comparison against `ViewPoint` is claimed.

## Complete donor blob verification table

| Repo & commit pin | Path | Existence | Git blob SHA (`get_file_contents`) | Line / JSON body status |
|---|---|---|---|---|
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `visioncore/cite.py` | Verified | `ad16b597b4edaeca87b389cbf27d036366c8d028` | `unverifiable-inline` |
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `visioncore/change.py` | Verified | `3f3572d91f06b59ab5744a47c37f3c0acd62c4e0` | `unverifiable-inline` |
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `vmem/store.py` | Verified | `78ce08fc342d6a937a6d29694cae2966f19fee95` | `unverifiable-inline` |
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `vadapt/xfb.py` | Verified | `b8a92fc11ab27489bcd51447dc96a33c791613c6` | `unverifiable-inline` |
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `vadapt/cu_marks.py` | Verified | `354f6662a13002e907418b38358dad4937af7ff9` | `unverifiable-inline` |
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `vadapt/cu_ocr.py` | Verified | `6aa60e91971595b372e2c69bbc3f0d50661e517f` | `unverifiable-inline` |
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `eval/results/X3.summary.json` | Verified | `c51e7c0fee870969e0abc31a96ce8bb4ecc04c06` | `unverifiable-inline` |
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `eval/results/X4.summary.json` | Verified | `2cd6cc4ecb40e28cf938ba00f7146ef56a035b82` | `unverifiable-inline` |
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `eval/results/X8.summary.json` | Verified | `e00f62fb93a8b8ba88331cdfce57f8c0ce1b1285` | `unverifiable-inline` |
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `eval/results/X9.summary.json` | Verified | `1262d51c7a29fc6888f1b36644b22547594633e6` | `unverifiable-inline` |
| `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` | `eval/results/X10.summary.json` | Verified | `2cc6c163f43bef735aad39b025ff19ec87878ed6` | `unverifiable-inline` |
| `oguirado/wender-agent@66fa8ca31937e99684bf638ef6ff4e62b080e823` | `wender/perceive/mark_node_join.py` | Verified | `19db6c4cb74bf8eeae2354aad485cfc2d61a6624` | `unverifiable-inline` |

## State
- Append-only addendum complete. Does not alter `G0011` (`0ac316ff15d82409c0b5852ca8759f61e8bcba23`) or claim inline verification of private donor bodies.
