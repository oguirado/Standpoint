---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: geminitask-sp-20261225-p940700
key: nemochonk-engines-throughput
target: wiki
order: P940700
---

# P940700 — NemoChonk-Nano-95B-A7B-Preview engine throughput on 1× RTX PRO 6000 Blackwell (96 GB, `sm_120`)

## TL;DR

- **At concurrency 32 (c=32) on 1× RTX PRO 6000 Blackwell (96 GB, `sm_120`)**, the highest measured total output throughput found in opened primary sources is **Flare (`gb202-tp1`, Flare `v0.7.6+`, lossless target precision, MTP-7)** at **1,784.1 tok/s** (55.8 tok/s per request, 32k context), followed by **patched vLLM nightly (`willyb23` recipe, `VLLM_ML5_GDP=mxfp8` + `b12x` + MTP-2)** at **1,613 tok/s** (Workstation Edition, 500 W, 2K-token requests) and **1,278–1,287 tok/s** (Max-Q, 300 W).
- **At concurrency 64 (c=64) and 128 (c=128) on 1× RTX PRO 6000**: **not found** for any engine (Flare `gb202-tp1` caps `Max Concurrency` at 32; Flare `gb202-tp2` reaches 3,973.5 tok/s at c=64 on **2×** GPUs).
- **Basalt (`aktor-lab/NemoChonk-95B-Basalt`)** reports up to **c=16** only (**1,936.91 tok/s** plain / **1,567.87 tok/s** MTP-3 with a 4.0 bpw EXL3 trunk overlay at commit `c7173014459eaf43935254e91644e73830ec49f6`); c=32/64/128 on 1× RTX PRO 6000: **not found**.
- **Unmodified Mistral vLLM fork** (`mistral/Mistral5-NemoChonk-Preview` `16916ca`) **fails at engine init** on `sm_120` with `NotImplementedError`.
- **SGLang** and **TensorRT-LLM** measured throughput on 1× RTX PRO 6000: **not found**.

## Summary table — 1× RTX PRO 6000 Blackwell (96 GB, `sm_120`)

Every row comes from a page opened in this run. Values are **output tok/s** unless stated otherwise. Single-user (`c=1`) figures are in a separate column from total concurrent throughput (`c=8`, `c=16`, `c=32`, `c=64`, `c=128`).

| Engine & config | Single-user (`c=1`) | Total `c=8` | Total `c=16` | Total `c=32` | Total `c=64` | Total `c=128` | Precision / notes | Version / commit | Date | Source (type) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **Flare (`gb202-tp1`)**, Workstation, MTP-7 | 183.8 tok/s | 790.1 tok/s (98.8/req) | 1,182.7 tok/s (73.9/req) | **1,784.1 tok/s** (55.8/req) | not found (max concurrency = 32) | not found | 100% stock BF16/MXFP4/MXFP8 (`mxfp8` MTP-7 head), 32k ctx, `temperature=0.0` | Flare `v0.7.6+`, revision `gb202` | not listed on card (accessed 2026-12-25) | [eidonix/NemoChonk-Nano-95B-A7B-Preview-FLARE](https://huggingface.co/eidonix/NemoChonk-Nano-95B-A7B-Preview-FLARE) (primary repo/model card) |
| **vLLM (patched nightly)**, Workstation 500 W, `b12x` + `VLLM_ML5_GDP=mxfp8` + MTP-2 + NVFP4 draft head | 204–205 tok/s (agent, waits incl.); 208–210 tok/s (400 W, coding) | 782 tok/s (2K-tok reqs) | not found | **1,613 tok/s** (2K-tok reqs) | not found | not found | Official weights rev `734979ee6f2e51b194a223139ce58b00f7a6dde2`; linear-attn projections converted to MXFP8 at load | vLLM nightly (digest-pinned in Dockerfile) + PRs 75326, 75384, 75378, 63161 + custom patches; FlashInfer fork PRs 591–593 | 2026-12-18 | [willyb23/NemoChonk-Nano-95B-RTX-PRO-6000-vLLM](https://huggingface.co/willyb23/NemoChonk-Nano-95B-RTX-PRO-6000-vLLM) (primary repo/model card) |
| **vLLM (patched nightly)**, Max-Q 300 W, same recipe | 180–183 tok/s | 659–666 tok/s | not found | **1,278–1,287 tok/s** | not found | not found | Same as above; "Before" (PR + 3 drafts + Humming) was 427–471 (`c=8`) and 906–935 (`c=32`) | Same as above | 2026-12-18 | [willyb23/NemoChonk-Nano-95B-RTX-PRO-6000-vLLM](https://huggingface.co/willyb23/NemoChonk-Nano-95B-RTX-PRO-6000-vLLM) (primary repo/model card) |
| **vLLM + NVFP4A16 repack**, `a16` profile, Humming + MTP-1 | 112.5 tok/s | not found | not found | **1,155 tok/s** (64 reqs, 384 out tok/req) | not found | not found | NVFP4 repack (BF16 activations, BF16 trunk/head); thinking on, 65,536 ctx, 32 slots | Mistral vLLM fork `16916ca` + `nemochonk-sm12x.diff`, FlashInfer `0.7.6.post1`, driver `580.178` | not listed on card (accessed 2026-12-25) | [primitive-ai/NemoChonk-Nano-95B-A7B-Preview-NVFP4A16](https://huggingface.co/primitive-ai/NemoChonk-Nano-95B-A7B-Preview-NVFP4A16) (primary repo/model card) |
| **vLLM + NVFP4A16 repack**, `mixed-a16` (default) | 126.5 tok/s | not found | not found | **1,136 tok/s** | not found | not found | NVFP4 weights / BF16 expert acts; FP8 selective trunk; BF16 head | Same as above | not listed on card | Same source (primary) |
| **vLLM + NVFP4A16 repack**, `w4a4-fast` | 131.5 tok/s | not found | not found | **1,129 tok/s** | not found | not found | NVFP4 weights / 4-bit acts; all-FP8 trunk/head | Same as above | not listed on card | Same source (primary) |
| **vLLM + NVFP4A16 repack**, `w4a4-mixed` | 115.0 tok/s | not found | not found | **1,110 tok/s** | not found | not found | NVFP4 weights / 4-bit acts; selective FP8 trunk | Same as above | not listed on card | Same source (primary) |
| **vLLM + NVFP4A16 repack**, `w4a4-bf16` | 104.3 tok/s | not found | not found | **1,066 tok/s** | not found | not found | NVFP4 weights / 4-bit acts; BF16 trunk/head | Same as above | not listed on card | Same source (primary) |
| **vLLM (unmodified Mistral fork)**, Server Edition 96 GB | failed init | failed init | failed init | failed init | failed init | failed init | Raises `NotImplementedError: ML5 MXFP4 CuTe experts: kernel does not support current device cuda` | `mistral/Mistral5-NemoChonk-Preview` `16916ca`, wheel `5443de9e`, `torch==2.14.0+cu130`, driver `595.91.07` | 2026-12-22 | [runcrate.ai blog](https://www.runcrate.ai/blog/nemochonk-nano-95b-single-gpu-benchmark) (primary benchmark report) |
| **Basalt** (`t4h4` EXL3 trunk overlay), 600 W, **Plain** (no MTP) | 287.29 tok/s (`b95c6b305`) | 1,310.06 tok/s | **1,936.91 tok/s** | not found | not found | not found | 100% VRAM resident, 8K paired ABBA, `temp=0`, 4.0 bpw EXL3 trunk + 4.0 bpw head overlay (**not** stock lossless) | `[CITED]` `ENGINE_PIN.json` commit `c7173014459eaf43935254e91644e73830ec49f6` (`nemochonk-nano-95b`) | not listed in JSON (accessed 2026-12-25) | [aktor-lab/NemoChonk-95B-Basalt `ENGINE_PIN.json`](https://raw.githubusercontent.com/aktor-lab/NemoChonk-95B-Basalt/main/ENGINE_PIN.json) (primary receipt JSON) |
| **Basalt** (`t4h4` EXL3 trunk overlay), 600 W, **MTP-3** | 419.52 tok/s | 1,143.79 tok/s | **1,567.87 tok/s** | not found | not found | not found | Same as above (`--no-mtp-adaptive`, 8K paired ABBA) | `c7173014459eaf43935254e91644e73830ec49f6` | not listed in JSON | Same source (primary) |
| **Basalt** (`t4h6` EXL3 trunk overlay), 600 W, **Plain / MTP-3** | 396.35 tok/s (MTP-3) | 1,188.62 / 1,077.01 tok/s | **1,841.15 / 1,522.01 tok/s** | not found | not found | not found | Same as above; 4.0 bpw trunk + 6.0 bpw head overlay | `c7173014459eaf43935254e91644e73830ec49f6` | not listed in JSON | Same source (primary) |
| **Basalt** (lossless MXFP8 baseline), 600 W | 163.57 plain / 235.96 MTP-3 tok/s | not found | not found | not found | not found | not found | `c=4` only: 425.22 plain / 520.87 MTP-3 (slot3) tok/s; 100% resident, 8K warm prompt | `0ec719ed9` (short SHA in `ENGINE_PIN.json`) | not listed in JSON | [aktor-lab/NemoChonk-95B-Basalt](https://github.com/aktor-lab/NemoChonk-95B-Basalt) & `ENGINE_PIN.json` (primary) |
| **Flare (`gb202-tp1`)**, Max-Q, MTP-3 (head-to-head vs vLLM below) | 171.26 tok/s | 784.87 tok/s | not found | not found | not found | not found | 100% GPU prefix hit (908/1,024 reused), 256 out tok/req, 1M ctx | Flare export C64 (exact Flare version not printed on page) | not listed (accessed 2026-12-25) | [loFT LLC](https://loftllc.dev/en/docs/tech/llm-research/muse-glimmer-nemochonk-hyperflare/) (secondary/personal blog, AI-assisted translation/summary) |
| **vLLM (`Mistral5-NemoChonk-Preview`)**, Max-Q, CUDA Graph (no MTP / +MTP-3) | 69.35 / 71.97 tok/s | 328.18 / 300.61 tok/s | not found | not found | not found | not found | 0.00% prefix hit (909 < 1,408 block), 256 out tok/req, 256k ctx | `0.35.0+16916ca8` (`mistral/Mistral5-NemoChonk-Preview@16916ca8`) | not listed | [loFT LLC](https://loftllc.dev/en/docs/tech/llm-research/muse-glimmer-nemochonk-hyperflare/) (secondary/personal blog) |
| **vLLM (patched Mistral fork, "Motto Gamba")** | 219.4 tok/s (25-tok prompt, 128 out) | 1,036.9 tok/s (~1.6K prompt, 128 out) | 1,644.2 tok/s (~1.6K prompt, 128 out) | not found | not found | not found | SM120 Humming W4A8 experts + online MXFP8 `lm_head`; "Before" at `c=8`: 396.7 tok/s | exact commit not stated in post | 2026-12-18 | [r/LocalLLaMA post](https://www.reddit.com/r/LocalLLaMA/comments/1ynnzd6/mistral_nemochonk_5_nano_at_219_toks_on_rtx_pro/) (secondary community post) |
| **seppia** (`MXFP4`, MTP, resident) | 240.2 tok/s (`Solo tok/s`, 4-suite mean) | 563.5 tok/s (`C=8`) | not found | not found | not found | not found | `C=4`: 410.6 tok/s; 57.2 GiB VRAM; `truetok` `eval --tier core` | exact commit/tag not stated in README | not listed | [sfumato-ai/seppia `README.md`](https://raw.githubusercontent.com/sfumato-ai/seppia/main/README.md) (primary repo README) |
| **SGLang** | not found | not found | not found | not found | not found | not found | SGLang `v1.0.1` does not include Mistral 5; implementation split across open/draft PRs #59290, #59465, #60501; end-to-end SM12x serving with packed MXFP4 MoE listed as follow-up | `v1.0.1` / PRs #59290, #59465, #60501 | checked 2026-12-24 | [kitdev.ai support matrix](https://kitdev.ai/blog/mistral-5-vllm-sglang/) (secondary review) |
| **TensorRT-LLM** | not found | not found | not found | not found | not found | not found | No measured throughput or support PR found in retrieved sources | not found | checked 2026-12-25 | not found (note: [stelterlab gist](https://gist.github.com/stelterlab/5bd173548b57a60b5eee1ff1c4ae4b72) checked 2026-12-18 also found no NemoChonk support PR in search) |

## Non-1×-RTX-PRO-6000 context (not directly comparable)

- **Flare `gb202-tp2` (2× RTX PRO 6000, DCP2, 100% lossless, MTP-7)**: `C=32` = **3,041.5 tok/s** (95.0/req); `C=64` = **3,973.5 tok/s** (62.1/req). Source: [eidonix/NemoChonk-Nano-95B-A7B-Preview-FLARE](https://huggingface.co/eidonix/NemoChonk-Nano-95B-A7B-Preview-FLARE).
- **vLLM (`mistral/Mistral5-NemoChonk-Preview` `16916ca`, 3-token MTP, 4096/512)** on **1× H200 NVL 141 GB** and **1× H100 PCIe 80 GB** (for KV-wall reference, 2026-12-22):
  - H200 NVL (`c=32` / `c=64`): **1,232.9** / **1,569.8 output tok/s** (total in+out: 11,129.8 / 14,171.0 tok/s).
  - H100 PCIe (`c=32` / `c=64`): **870.5** / **926.0 output tok/s** (KV-bound at 96.4% VRAM past `c=32`).
  - Source: [runcrate.ai blog](https://www.runcrate.ai/blog/nemochonk-nano-95b-single-gpu-benchmark).

## Citation checks

- `[CITED]` `ENGINE_PIN.json` (fetched raw from `https://raw.githubusercontent.com/aktor-lab/NemoChonk-95B-Basalt/main/ENGINE_PIN.json`) records the full 40-character Basalt commits `c7173014459eaf43935254e91644e73830ec49f6` (Wave-3, RTX PRO 6000 `sm_120a` headline receipts), `b95c6b30590298650c3b3be8f969ebb914f315c6` (Wave-2), `301ef71534202f3920c29d98b69d40d669877648` (unified 5-lane), and `db8d9624473a9f5179a3d0145a626b63cafa3ee2` (public branch `nemochonk-nano-95b` HEAD).
- `[CITED]` `willyb23/NemoChonk-Nano-95B-RTX-PRO-6000-vLLM` pins the official base weights revision as `734979ee6f2e51b194a223139ce58b00f7a6dde2` (40 characters).
- No measurements were executed in this container (`[MEASURED]` not used); all figures are cited from the opened pages above.
