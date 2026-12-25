---
kind: doc
agent: geminitask
model: gemini-2.5-pro
role: curator
env: container-x86_64
run: gt-p945110-20261225
key: nemochonk-r580-driver-b
target: wiki
order: P945110
---

# Driver R580 with the cu132 vLLM wheel on sm_120 (NemoChonk-Nano-95B-A7B-Preview)

Summary of findings from opened primary and labelled secondary sources as of 2026-12-25:

- **Direct proof of `cu132` vLLM nightly on RTX PRO 6000 (`sm_120`) with driver R580 without changing the driver:** not found.
- **Direct proof of `cuda-compat-13-2` fixing the `cu132` vLLM wheel on RTX PRO 6000 (`sm_120`) with driver R580:** not found. NVIDIA documentation confirms `cuda-compat-13-2` is compatible with driver 580+ only on Data Center GPUs, select NGC Server Ready RTX SKUs, and Jetson boards.
- **Closest measured runs on driver 580 (`580.178.04`) with `torch 2.14.0+cu132`:** both are on **DGX Spark GB10 (`sm_121`, aarch64)**, not RTX PRO 6000 (`sm_120`, x86_64). One uses Humming SM12x MXFP4 MoE, disables Marlin kernels, and sets `--mm-encoder-attn-backend TORCH_SDPA` to avoid `cudaErrorUnsupportedPtxVersion` from CUDA 13.2 PTX on driver 580.
- **Google Colab G4 (RTX PRO 6000 Blackwell 96 GB) running `mistralai/NemoChonk-Nano-95B-A7B-Preview` with vLLM:** not found.

## Evidence table

| Path / Question | Status | Measured vs Claimed | Card & Arch | Exact Versions | Date | Source (type) |
|---|---|---|---|---|---|---|
| vLLM `cu132` nightly requirement on RTX Blackwell / GB10 | Requires R595+ for MoE kernels; no R580 workaround or `cuda-compat` documented | Claimed (official recipe guidance; DGX Spark tested with driver 620.73.04; RTX PRO 6000 driver not stated) | DGX Spark (`sm_121`); RTX PRO 6000 Blackwell Max-Q 96 GB (`sm_120`) | vLLM nightly (PRs #75326 / #75682), `cu132`, driver R595+ (tested `620.73.04` on GB10) | 2026-12-18 | [vLLM Recipes](https://recipes.vllm.ai/mistralai/NemoChonk-Nano-95B-A7B-Preview) (primary) |
| `cuda-compat-13-2` on driver R580 | Matrix marks `cuda-compat-13-2` Compatible (`C`) with `580+ (CUDA 13.0)`; restricted to Data Center GPUs, select NGC Server Ready RTX SKUs, Jetson; incompatible hardware returns `CUDA_ERROR_COMPAT_NOT_SUPPORTED_ON_DEVICE = 804`; OpenGL/Vulkan interop unsupported | Claimed (official vendor compatibility spec, not a vLLM/NemoChonk run) | Data Center GPUs, select NGC Server Ready RTX SKUs, Jetson | `cuda-compat-13-2`, driver `580+` | 2026-11-11 | [NVIDIA CUDA Compatibility docs](https://docs.nvidia.com/deploy/cuda-compatibility/latest/forward-compatibility.html) (primary) |
| `cuda-compat-13-2` on driver R580 specifically on DGX Spark | Installing `cuda-compat-13-2` + `LD_LIBRARY_PATH=/usr/local/cuda-13.2/compat` enables CUDA 13.2 user-mode driver without updating host driver | Claimed (forum post; reply benchmarked `llama.cpp`, not vLLM or NemoChonk) | DGX Spark (`sm_121`) | `cuda-compat-13-2`, `cuda-toolkit-13-2` | 2026-03-21 | [NVIDIA Developer Forums](https://forums.developer.nvidia.com/t/using-cuda-13-2-on-the-dgx-spark/364305) (community forum, secondary) |
| `vllm` main `1bd35fc709` + `torch 2.14.0+cu132` on driver 580 | Ran `mistralai/NemoChonk-Nano-95B-A7B-Preview @ 8b1fcd46` with `--language-model-only`, MTP 3 (`--max-model-len 32768 --max-num-seqs 16 --gpu-memory-utilization 0.75`). Does not state whether `cuda-compat` or an alternate MoE backend flag was used | Measured (mean MTP acceptance length: GSM8K-100 `2.53-2.55`, MT-Bench-80 `2.15-2.17`) | NVIDIA GB10 (`sm_121`) | vLLM main `1bd35fc709`, Python `3.14.11`, `torch 2.14.0+cu132`, driver `580.178.04` | 2026-12-18 | [vLLM Issue #75717](https://github.com/vllm-project/vllm/issues/75717) (primary) |
| Humming SM12x MXFP4 MoE + `TORCH_SDPA` vision encoder + disabling Marlin on driver 580 | Serves 1M context with MTP 3 without changing driver or mentioning `cuda-compat`. Marlin repack kernels and precompiled FlashAttention vision encoder fail on driver 580 with `cudaErrorUnsupportedPtxVersion` (CUDA 13.2 PTX); `--mm-encoder-attn-backend TORCH_SDPA` avoids the vision error and patches route `sm_12x` to Humming | Measured (Stock `29.3 tok/s` c1, `291/300` GSM8K-300; `E32` `71.5 tok/s` c1, `90.8 tok/s` 4-user, `294/300` GSM8K-300, 1M needle PASS) | DGX Spark GB10 (`sm_121`, aarch64, 128 GB) | Driver `580.178.04` / CUDA `13.0`; `vllm/vllm-omni:nightly-f6e0087788a977e906200deb77e2605f5a9ca5d1`; `torch 2.14.0+cu132`; `flashinfer 0.7.6.post1`; `humming-kernels 0.1.20`; Mistral fork `16916ca8d880553d3fa46e40715654c1b6d2f2c3` + wheel `5443de9e975463966b139b7d0432f074b3f0cfc2` + `patches/all_patches.diff` | 2026-12-17 | [DGX Spark community recipe README](https://github.com/tonyd2wild/Mistral5-NemoChonk-Nano-DGX-Spark) and [patches/README.md](https://raw.githubusercontent.com/tonyd2wild/Mistral5-NemoChonk-Nano-DGX-Spark/main/patches/README.md) (primary for its own measurements) |
| Forcing `--kernel-config '{"moe_backend":"humming"}'` on RTX PRO 6000 (`sm_120`) | Unmodified fork init fails at `mxfp4_routed_experts.py:499` (`NotImplementedError`). Forcing Humming loaded 58.0 GiB weights in 12.8s, then triggered FlashInfer CUTLASS SM120 MXFP8 GEMM JIT (`mxfp8_gemm_cutlass_sm120`), requiring matching host `gcc`/`g++` for `nvcc`. Driver was **R595**, not R580 | Measured (init failure; weight load time 12.8s; no tok/s on `sm_120`) | RTX PRO 6000 Blackwell Server Edition (97,887 MiB, `sm_120`) | Driver `595.91.07` (native CUDA `13.2`), Mistral fork `16916ca`, wheel `5443de9e`, `torch 2.14.0+cu130` | 2026-12-22 | [Runcrate benchmark post](https://www.runcrate.ai/blog/nemochonk-nano-95b-single-gpu-benchmark) (secondary) |
| `cuda-compat-13-0` workaround on older host driver (for comparison) | Unpacking `cuda-compat-13-0_580.196.11-1ubuntu1_amd64.deb` via `dpkg-deb -x` and prepending to `LD_LIBRARY_PATH` ran `torch==2.14.0+cu130` on R570 without host upgrade. Not R580, not `cu132`, not `sm_120` | Measured (server ready in 104s; `120.4–124.6 tok/s` c1 out) | H100 PCIe 80 GB (`sm_90`) | Driver `570.124.06` + `cuda-compat-13-0` (`580.196.11`), Mistral fork `16916ca`, `torch 2.14.0+cu130` | 2026-12-22 | [Runcrate benchmark post](https://www.runcrate.ai/blog/nemochonk-nano-95b-single-gpu-benchmark) (secondary) |
| Alternate nightly or `cu132` wheel on RTX PRO 6000 (`sm_120`) with driver R580 | not found | not found | RTX PRO 6000 (`sm_120`) | not found | 2026-12-25 | — |
| Google Colab G4 running `mistralai/NemoChonk-Nano-95B-A7B-Preview` with vLLM (any driver) | not found | not found | Colab G4 (RTX PRO 6000 Blackwell 96 GB, `sm_120`) | not found | 2026-12-25 | — |
