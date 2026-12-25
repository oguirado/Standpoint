---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: run-p940510-20261225
key: nemochonk-vllm-sm120-b
target: wiki
order: P940510
---

# NemoChonk-Nano-95B-A7B-Preview on 1× RTX PRO 6000 Blackwell (sm_120) with Official vLLM

Checked on 2026-12-25 against primary GitHub, vLLM Recipes, and Hugging Face discussion API pages. No designs or recommendations are added.

## 1. Does official vLLM (`0.37.0` or `nightly`, x86_64) run MXFP4 routed experts on 1× RTX PRO 6000 (96 GB, `sm_120`) without a source build?

| Target | Runs without source build? | Exact version / commit | Date | Source |
|---|---|---|---|---|
| Official vLLM `0.37.0` release | **Not found / not released yet** (latest release is `v0.36.0`, which does not contain PR #75326: compare status `diverged`, ahead by 386, behind by 18) | `v0.36.0` (latest release as of check) | `2026-12-25T10:21:27Z` | [vLLM releases API](https://api.github.com/repos/vllm-project/vllm/releases?per_page=5) and [compare v0.36.0...PR #75326](https://api.github.com/repos/vllm-project/vllm/compare/v0.36.0...ca8a384c54e9f6dd680e9c79d8026667dd28de05) |
| Official vLLM `nightly` (CUDA 13.2 wheel or Docker image) | **Yes, per official recipe and merged PR #75682**, with NVIDIA driver `R595` or newer (tested on `620.73.04`). Declared `supported` (not `verified` by maintainers; RTX PRO 6000 testing was community-only on a pre-merge PR #75326 build). | PR #75326 merged as `ca8a384c54e9f6dd680e9c79d8026667dd28de05`; PR #75682 merged as `a6768a2ac6de2f22e2f4e48140feda967ecb6cac` | PR #75326 merged `2026-12-18T17:29:55Z`; PR #75682 merged `2026-12-19T14:15:19Z` | [PR #75326](https://github.com/vllm-project/vllm/pull/75326), [PR #75682](https://github.com/vllm-project/vllm/pull/75682), [vLLM recipe (rtx_pro_6000)](https://recipes.vllm.ai/mistralai/NemoChonk-Nano-95B-A7B-Preview.md?hardware=rtx_pro_6000) |

### Key technical details from PR #75682 and the official recipe

- **Why a newer driver is required:** vLLM's CUDA 13.2 (`cu132`) wheel ships Marlin MoE kernels as `sm_80` PTX only (checked with `cuobjdump` in PR #75682). An `R580` driver fails to JIT them with `cudaErrorUnsupportedPtxVersion` (`CUDA error: the provided PTX was compiled with an unsupported toolchain`). Update to `R595` or newer (tested on `620.73.04`).
- **Why no code patch is needed after PR #75682:** `MistralSparseMQABackend.supports_compute_capability` (which returned `True` only for SM9x/SM10x) was unused because the model passes the backend to `Attention` directly; PR #75682 removed that override. The real floor is `MistralLarge5QuantConfig.get_min_capability() == 90`.
- **Official nightly wheel install command** (`recipes.vllm.ai`, checked `2026-12-25`):

  ```bash
  uv venv
  source .venv/bin/activate
  uv pip install -U vllm --torch-backend=auto \
    --extra-index-url https://wheels.vllm.ai/nightly
  ```

- **Official Docker image:** `vllm/vllm-openai:nightly`
- **Official `rtx_pro_6000` serve command** (adds `--max-num-seqs 32` to fit 1M context in 96 GB):

  ```bash
  vllm serve mistralai/NemoChonk-Nano-95B-A7B-Preview \
    --tokenizer-mode mistral \
    --config-format mistral \
    --tensor-parallel-size 1 \
    --max-num-seqs 32 \
    --enable-auto-tool-choice \
    --tool-call-parser mistral \
    --reasoning-parser mistral \
    --speculative-config '{"method":"mtp","num_speculative_tokens":3}'
  ```

- **Official Docker equivalent** (`rtx_pro_6000`):

  ```bash
  docker run --gpus all \
    --privileged --ipc=host -p 8000:8000 \
    -v ~/.cache/huggingface:/root/.cache/huggingface \
    vllm/vllm-openai:nightly mistralai/NemoChonk-Nano-95B-A7B-Preview \
    --tokenizer-mode mistral \
    --config-format mistral \
    --tensor-parallel-size 1 \
    --max-num-seqs 32 \
    --enable-auto-tool-choice \
    --tool-call-parser mistral \
    --reasoning-parser mistral \
    --speculative-config '{"method":"mtp","num_speculative_tokens":3}'
  ```

### Community-reported RTX PRO 6000 Blackwell Max-Q (96 GB, 300 W, `sm_120`) measurements cited by the official recipe

Both comments are on PR #75326 by `nkuhn-vmw` using a pre-merge PR #75326 branch (`57966bc23dac`) overlaid on `vllm 0.36.0rc1.dev288+g8eae70037`, `torch 2.14.0+cu132`, `flashinfer-python 0.7.6.post1`, `humming-kernels 0.1.21.post1`, `mistral-common 2.0.0rc1`, plus a 3-file SM120 patch extending SM90 routing to `is_device_capability_family(120)` and `capability.major in (9, 10, 12)`.

| Source / Date | Context / Workload | Single-user (`c1`) tok/s | Aggregate total throughput (`c8` / `c16`) | Notes |
|---|---|---|---|---|
| [PR #75326 comment 7823604545](https://github.com/vllm-project/vllm/pull/75326#issuecomment-7823604545) (`2026-12-17T22:46:03Z`) | `--max-model-len 262144`, Code (`max_tokens=600`, `temp=0.7`) | `106.4 tok/s` med (`101.8` pass 2) | `c8 = 466.1 tok/s` agg (`62.8` med); `c16 = 648.8 tok/s` agg (`46.7` med) | `28× HummingIndexedExperts [w=float4e2m1, a=none]`, `59.05 GiB` weights, `3,721,938` KV tokens |
| [PR #75326 comment 7823604545](https://github.com/vllm-project/vllm/pull/75326#issuecomment-7823604545) (`2026-12-17T22:46:03Z`) | `--max-model-len 262144`, Prose (`max_tokens=600`, `temp=0.7`) | `87.4 tok/s` med | `c8 = 391.5 tok/s` agg (`53.7` med); `c16 = 566.6 tok/s` agg (`38.6` med) | 0 errors across 144 requests |
| [PR #75326 comment 7825685047](https://github.com/vllm-project/vllm/pull/75326#issuecomment-7825685047) (`2026-12-18T00:24:37Z`) | `--max-model-len 1048576 --max-num-seqs 32`, Code (`max_tokens=600`, `temp=0.7`) | `97.7 tok/s` med | `c8 = 413.1 tok/s` agg (`58.2` med); `c16 = 581.1 tok/s` agg (`40.9` med) | `93,006 MiB` VRAM, `4,934,475` KV tokens; true MTP-3 acceptance `1.19/3` (`40%`) |
| [PR #75326 comment 7825685047](https://github.com/vllm-project/vllm/pull/75326#issuecomment-7825685047) (`2026-12-18T00:24:37Z`) | 1M ctx needle-in-a-haystack prefill (`temp=0.0`, `reasoning_effort="low"`) | `5,396` ptok/s (64,049 tok); `8,120` ptok/s (128,050 tok); `9,650` ptok/s (256,051 tok) | not applicable (single-prompt prefill) | 3/3 exact recall |

Command from comment `7823604545`:

```bash
vllm serve mistralai/NemoChonk-Nano-95B-A7B-Preview \
  --tokenizer-mode mistral --config-format mistral --load-format mistral \
  --reasoning-parser mistral --tool-call-parser mistral --enable-auto-tool-choice \
  --speculative-config '{"method": "mtp", "num_speculative_tokens": 3}' \
  --max-model-len 262144
```

---

## 2. Hugging Face Discussion #32 (`sm120_patch`)

- **URL:** [mistralai/NemoChonk-Nano-95B-A7B-Preview · discussions/32](https://huggingface.co/mistralai/NemoChonk-Nano-95B-A7B-Preview/discussions/32)
- **Status:** `open`
- **Author & date:** `cleyesode`, `2026-12-18T05:58:13.000Z` (1 reply by `Furious-Industries`, `2026-12-18T13:44:03.000Z`)
- **Hardware stated:** Validated on 6 and 8 RTX 5060 Ti 16 GB (`sm_120`) GPUs (not RTX PRO 6000).
- **Target repo & commit:** `Mistral5-NemoChonk-Preview` vLLM fork commit `16916ca8d880553d3fa46e40715654c1b6d2f2c3` (unofficial, not validated by Mistral or NVIDIA).
- **What the patch does:** Posts a bash script (`sm120_patch.sh`) that routes SM120-family GPUs (`current_platform.is_device_capability_family(120)`) down the fork's existing Hopper route (Humming MXFP4 kernels) instead of the SM100/SM103-only CuTe-DSL kernel. It edits exactly two files:
  1. `vllm/models/mistral/mistral_large5/nvidia/moe.py` (sets `moe_config.moe_backend = "humming"` for capability family `120` in addition to `90`).
  2. `vllm/models/mistral/mistral_large5/nvidia/mxfp4_routed_experts.py` (routes capability family `120` into the `is_device_capability(90)` packed/online Hopper branch).
- **Commands given in the script:**
  - `rm -rf build && TORCH_CUDA_ARCH_LIST="12.0" pip install -e .`
  - `pip install 'humming-kernels[cu13]==0.1.20'`
  - `$0 [REPO_DIR]`, `$0 --status [REPO_DIR]`, `$0 --revert [REPO_DIR]`
- **Reply (`Furious-Industries`, `2026-12-18T13:44:03.000Z`):** "I ran humming as the patched backend for my 5060ti setup and working on vllm"
- **Tokens per second in discussion #32:** **not found**.

---

## 3. Hugging Face Discussion #39 (`vLLM Blackwell patch and multi 5060ti Setup vllm/llama benchmarks including repo`)

- **URL:** [mistralai/NemoChonk-Nano-95B-A7B-Preview · discussions/39](https://huggingface.co/mistralai/NemoChonk-Nano-95B-A7B-Preview/discussions/39)
- **Status:** `open`
- **Author & date:** `Furious-Industries`, `2026-12-18T13:25:45.000Z` (0 replies)
- **What the post says:**
  - Patched the llama MTP loader so it could sit on a separate card (crediting `https://github.com/ggml-org/llama.cpp/pull/35025`).
  - Patched vLLM to run with the Humming backend for SM120/Blackwell.
  - Notes still to try: "Forced Peer to Peer Activation on Patched 620 Nvidia driver."
  - Links unmaintained benchmark repo `https://github.com/Furious-Industries/Nemochonk-Nano-SM120-Blackwell-Bench` and telemetry URL `https://stews.world/demos/nemochonk-nano/`.
- **Commands inline in discussion #39:** **not found**.
- **Tokens per second inline in discussion #39 text:** **not found** (the post embeds two screenshot PNGs; numeric results are in the linked repository below).
- **Results from the linked repository README** ([Furious-Industries/Nemochonk-Nano-SM120-Blackwell-Bench](https://github.com/Furious-Industries/Nemochonk-Nano-SM120-Blackwell-Bench), commit `7526744b7d34d682d581cc148a11fabb18d85e35`, `2026-12-18T10:48:11Z`, targeting Mistral fork `16916ca8d880553d3fa46e40715654c1b6d2f2c3` and model revision `9cd610c3f4de49ebdaed5ca745acee74757713d6`):
  - **Hardware:** 6× RTX 5060 Ti 16 GB, peer access disabled, Ubuntu 24.04.5 LTS, NVIDIA `620.73.04`, CUDA 13.0, AMD Ryzen 9 9950X3D2, 128 GB DDR5.
  - **Throughput type:** **single-user (batch-one)** accepted output tok/s, pooled across replies (decode only, prompt processing excluded).
  - **vLLM row (Setup 24: `vLLM · MXFP8 dense · two-way tensor split across three pipeline stages`, MTP-3):** Extraction `93.8 tok/s`, Generation `86.8 tok/s`, Editing `114.1 tok/s`, Review `80.8 tok/s` (fastest complete 35-request battery: `676.6 s` including prompt processing and reloads).
  - Verification command in README: `python3 scripts/verify.py`.

---

## 4. Hugging Face Discussion #48 (`Support for RTX PRO 6000 Blackwell (sm_120) in the vLLM fork?`)

- **URL:** [mistralai/NemoChonk-Nano-95B-A7B-Preview · discussions/48](https://huggingface.co/mistralai/NemoChonk-Nano-95B-A7B-Preview/discussions/48)
- **Status:** `open`
- **Author & date:** `j4ys0n`, `2026-12-18T21:27:12.000Z` (2 replies, no Mistral team reply found as of `2026-12-25`)
- **What the post asks:** Seeking to run `mistralai/NemoChonk-Nano-95B-A7B-Preview` on a single NVIDIA RTX PRO 6000 Blackwell (96 GB) using the `Mistral5-NemoChonk-Preview` vLLM fork, notes that `mxfp4_routed_experts.py`, `moe.py`, and `sparse_mqa.py` only whitelist `sm_90` and `sm_100`/`sm_103`, and asks (1) whether `sm_120` will be officially enabled via the `sm_90` Humming + Triton fallback or dedicated `sm_120` kernels, and (2) whether there are known accuracy or stability caveats with patching the device-capability checks.
- **Replies:**
  - `cleyesode` (`2026-12-18T21:43:17.000Z`): "Dedicated kernels would be nice, but no issues with the patch so far: https://huggingface.co/mistralai/NemoChonk-Nano-95B-A7B-Preview/discussions/32"
  - `lemassykoi` (`2026-12-19T06:08:56.000Z`): "I'm using Basalt for RTX6000, work very well : https://github.com/jesdga95/basalt"
- **Commands in discussion #48:** **not found**.
- **Tokens per second in discussion #48:** **not found**.
