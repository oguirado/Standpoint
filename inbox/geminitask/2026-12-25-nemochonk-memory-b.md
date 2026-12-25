---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: gt-20261225-p940610
key: nemochonk-memory-b
target: wiki
order: P940610
---

# NemoChonk-Nano-95B-A7B-Preview memory and prefix caching on 1× RTX PRO 6000 Blackwell (96 GB, sm_120)

All facts below come only from pages opened in this run. Secondary/community sources are explicitly labeled. Where a value was not reported in any opened source, it is marked **not found**.

## Summary answers

| Question | Answer | Classification | Source, date, version/commit |
| --- | --- | --- | --- |
| KV cache per token (configuration calculation, DSA layers only, FP8) | **5,120 bytes/token (5 KiB/token)** across the 8 DSA sparse-attention layers (5 GiB at 1,048,576 tokens). Excludes the 32 GDP fixed-size recurrent states, the 1 MTP layer (`mtp.dsa.fp8_kv_cache: false`), and allocator overhead. | Primary config (`params.json`) + secondary derivation | `params.json`: https://huggingface.co/mistralai/NemoChonk-Nano-95B-A7B-Preview/resolve/main/params.json (2026-12-21, commit `001e8a39c5a0559a4da5683056bcc5547f0a2a18`); derivation (secondary): https://www.pondhouse-data.com/blog/mistral-5-nano-nemochonk-local-benchmark (published 2026-12-17, updated 2026-12-18) |
| KV cache per token (measured total runtime bytes/token on 1× RTX PRO 6000 96 GB in vLLM) | **not found** as a single published bytes/token figure in opened vLLM pages | — | — |
| Largest context really run on 1× RTX PRO 6000 Blackwell (96 GB, `sm_120`) | **1,048,576 tokens (`--max-model-len 1048576`)** configured and booted at 93,006 MiB VRAM with **4,934,475 KV tokens (4.71× concurrency at 1M)**; needle recall tested up to **256,051 prompt tokens**. | Secondary / community test referenced by official vLLM recipe | https://github.com/vllm-project/vllm/pull/75326#issuecomment-7825685047 (2026-12-18T00:24:37Z, pre-merge branch `57966bc23dac` overlaid on `vllm 0.36.0rc1.dev288+g8eae70037`); referenced by https://recipes.vllm.ai/mistralai/NemoChonk-Nano-95B-A7B-Preview?hardware=rtx_pro_6000 (updated 2026-12-18) |
| Largest context & concurrency with custom vLLM recipe on 1× RTX PRO 6000 (96 GB, `sm_120`) | **262,144 tokens (`--max-model-len 262144`)**, `--max-num-seqs 32`, **3.4M KV tokens** on one card; long prompts tested up to **163K tokens**. | Secondary / community recipe | https://huggingface.co/willyb23/NemoChonk-Nano-95B-RTX-PRO-6000-vLLM (measured 2026-12-18, model rev `734979ee6f2e51b194a223139ce58b00f7a6dde2`, vLLM nightly + patches for PRs 75326/75384/75378/63161) |
| Does prefix caching work with NemoChonk's GDP linear-attention state on 1× RTX PRO 6000? | **General vLLM hybrid Mamba support exists** (`--enable-mamba-shared-prefix-checkpoint` with `--prefix-match-unit`, off by default; block-grid aligned otherwise). **Direct verification for NemoChonk-Nano's GDP linear-attention state on 1× RTX PRO 6000: not found** in opened primary sources. | Primary docs (general mechanism) + gap noted | https://raw.githubusercontent.com/vllm-project/vllm/main/docs/features/automatic_prefix_caching.md (2026-12-25, commit `a29e776ce1705c3976f375441aec6cb2afed8f1f`) |

---

## 1. Architecture & KV cache per token

From the released `params.json` (`mistralai/NemoChonk-Nano-95B-A7B-Preview`, Hugging Face `main` commit `001e8a39c5a0559a4da5683056bcc5547f0a2a18`, `lastModified: 2026-12-21T09:41:08.000Z`, `createdAt: 2026-12-16T13:29:19.000Z`, initial release changelog 2026-12-17):

- `n_layers`: 72, `hybrid_layer_pattern`: `M-M-M*EMEMEM*EMEMEMEM*EMEMEMEM*EMEMEMEM*EMEMEMEM*EMEMEMEM*EMEMEM*EMEM-M-`
  - **32** Gated DeltaProduct linear-attention layers (`M`): fixed-size recurrent state (`n_qk_heads: 24`, `n_v_heads: 24`, `qk_head_dim: 128`, `v_head_dim: 64`, `conv_kernel_size: 4`, `num_householder: 3`). No per-token KV cache.
  - **8** DSA sparse-attention layers (`*`): `n_kv_heads: 1`, `head_dim: 256`, `dsa.topk: 2048`, `dsa.n_heads: 4`, `dsa.head_dim: 128`, `dsa.fp8_indexer: true`, `dsa.fp8_kv_cache: true`.
  - **28** MoE FFN layers (`E`) and **4** dense FFN layers (`-`).
  - **1** MTP layer (`mtp.depth: 3`, `mtp.dsa.fp8_kv_cache: false`).
- `max_position_embeddings`: `1048576` (1M tokens).

FP8 per-token cache calculation for the 8 DSA layers (secondary source: Pondhouse Data, published 2026-12-17, updated 2026-12-18; matches `params.json` fields above):

- Per DSA layer per token (FP8, 1 byte/element):
  - Attention K + V: `2 × 1 × 256 × 1 = 512 bytes`
  - Indexer key: `1 × 128 × 1 = 128 bytes`
  - Subtotal: `640 bytes/layer/token`
- Across 8 DSA layers: `8 × 640 = 5,120 bytes/token` (**5 KiB/token**), or **5 GiB** at 1,048,576 tokens (160 MiB at 32K, 640 MiB at 128K).
- **Not included** in that 5 KiB figure: recurrent GDP state, the MTP layer KV cache (where `mtp.dsa.fp8_kv_cache` is `false`), workspaces, and allocator overhead. Exact measured per-token allocation of those extras on 1× RTX PRO 6000 in vLLM: **not found**.

---

## 2. Largest context & concurrent sequences really run in 96 GB (`sm_120`)

Every row below identifies whether throughput numbers are **single-user** or **total throughput** (aggregate across concurrent requests).

| Source (type) | Hardware & Engine / Commit | Date | Context configured / tested | Concurrency & KV pool | Single-user throughput | Total throughput (aggregate) |
| --- | --- | --- | --- | --- | --- | --- |
| vLLM PR #75326 comment 7825685047 (secondary/community, linked from official vLLM recipe) | 1× RTX PRO 6000 Blackwell Max-Q (96 GB, 300 W, `sm_120`); pre-merge `57966bc23dac` on `vllm 0.36.0rc1.dev288+g8eae70037`, `torch 2.14.0+cu132`, `flashinfer-python 0.7.6.post1`, `humming-kernels 0.1.21.post1`, `mistral-common 2.0.0rc1` + 3-file SM120 patch | 2026-12-18T00:24:37Z | `--max-model-len 1048576`; needle recall exact at 64,049 / 128,050 / 256,051 prompt tokens | `--max-num-seqs 32` (default hits OOM on `finalize_extensible_kv_cache`); **93,006 MiB VRAM**, **4,934,475 KV tokens** (4.71× at 1M). Actual decode tested up to **c=16** | `c=1`: **97.7 tok/s** median decode (MTP-3, `max_tokens=600`, `temp=0.7`) | `c=8`: **413.1 tok/s** total (58.2 tok/s median/user); `c=16`: **581.1 tok/s** total (40.9 tok/s median/user) |
| Official vLLM recipe YAML / Markdown (primary) | 1× RTX PRO 6000 (`rtx_pro_6000`); `vllm/vllm-openai:nightly` (requires vLLM >= 0.37.0 nightly, PR #75326 merged 2026-12-18T17:29:55Z at `ca8a384c54e9f6dd680e9c79d8026667dd28de05`) | updated 2026-12-18 | Default recipe (`1048576` context) | Adds `--max-num-seqs 32` (status in YAML: `supported`, citing community test above) | not found (cites comment above) | not found (cites comment above) |
| `willyb23/NemoChonk-Nano-95B-RTX-PRO-6000-vLLM` (secondary/community) | 1× RTX PRO 6000 Max-Q (300 W) and Workstation (400 W / 500 W), `sm_120`; vLLM nightly + patches for PRs 75326/75384/75378/63161 + b12x FlashInfer fork PRs 591/592/593; model rev `734979ee6f2e51b194a223139ce58b00f7a6dde2`; `VLLM_ML5_GDP=mxfp8` | 2026-12-18 | `--max-model-len 262144`; long prompts tested up to **163K tokens** | `--max-num-seqs 32`, `--gpu-memory-utilization 0.90`, **3.4M KV tokens** on one card | Workstation (400 W), 1 coding req: **208–210 tok/s** (107–109 before patches); Max-Q, 1 coding req: **180–183 tok/s** (93–94 before patches) | Max-Q `c=8`: **659–666 tok/s** total (427–471 before); Max-Q `c=32`: **1,278–1,287 tok/s** total (906–935 before); Workstation 500 W `c=8`/`c=32` (2K prompts): **782 / 1,613 tok/s** total |
| `eidonix/NemoChonk-Nano-95B-A7B-Preview-FLARE` (secondary/community, non-vLLM custom FLARE engine) | 1× RTX PRO 6000 Blackwell Workstation (96 GB, SM120); stock FLARE `v0.7.6+`, revision `gb202` (`gb202-tp1`), MTP-7 mxfp8 draft | 2026-12 (exact day not found on card) | 1M context claimed; 50%-depth needle tested at **128K** on `tp1` (401K on `tp2`) | `--max-concurrency 32`, 65.53 GiB loaded VRAM, **4,620,288 KV tokens (28.83 GiB, 72,192 pages @ 64t, 648 snaps)** | 32K ctx, `temp=0.0`, `C=1`: **183.8 tok/s** | 32K ctx, `temp=0.0`: `C=4`: **471.0 tok/s** (117.7/req); `C=8`: **790.1 tok/s** (98.8/req); `C=16`: **1,182.7 tok/s** (73.9/req); `C=32`: **1,784.1 tok/s** (55.8/req) |
| Runcrate benchmark blog (secondary/community) | 1× RTX PRO 6000 Blackwell Server Edition (97,887 MiB, `sm_120`, Driver `595.91.07`, CUDA 13.2); unmodified `mistral/Mistral5-NemoChonk-Preview` commit `16916ca` | 2026-12-22 | Did not initialize (`NotImplementedError: ML5 MXFP4 CuTe experts: kernel does not support current device cuda`) | N/A (failed at init; forcing `moe_backend: humming` hit FlashInfer CUTLASS SM120 JIT requirement) | N/A | N/A |

Sources:
- https://github.com/vllm-project/vllm/pull/75326#issuecomment-7825685047
- https://github.com/vllm-project/vllm/pull/75326#issuecomment-7823604545
- https://recipes.vllm.ai/mistralai/NemoChonk-Nano-95B-A7B-Preview.md?hardware=rtx_pro_6000
- https://raw.githubusercontent.com/vllm-project/vllm/main/recipes/models/mistralai/NemoChonk-Nano-95B-A7B-Preview.yaml
- https://huggingface.co/willyb23/NemoChonk-Nano-95B-RTX-PRO-6000-vLLM
- https://huggingface.co/eidonix/NemoChonk-Nano-95B-A7B-Preview-FLARE
- https://www.runcrate.ai/blog/nemochonk-nano-95b-single-gpu-benchmark

### Additional note on `0xSero/NemoChonk-Nano-95B-A7B-Preview-Obliterated` (secondary)

This community abliterated derivative card (https://huggingface.co/0xSero/NemoChonk-Nano-95B-A7B-Preview-Obliterated, base revision `734979ee6f2e51b194a223139ce58b00f7a6dde2`) states `--tensor-parallel-size 1 --gpu-memory-utilization 0.89 --max-num-seqs 8` for 1× RTX PRO 6000 Blackwell (96 GB, `sm_120`) and mentions `249–268 tok/s` (`C=1`, single-user) and `1,161–1,235 tok/s` (`C=16`, total throughput) on 1× RTX PRO 6000. Its exact KV-pool token count and date of the 1× RTX PRO 6000 run were **not found** in the opened excerpt.

---

## 3. Does prefix caching work with the linear-attention state?

- **General vLLM hybrid Mamba / linear-attention documentation (primary):**
  - Source: https://raw.githubusercontent.com/vllm-project/vllm/main/docs/features/automatic_prefix_caching.md (`vllm-project/vllm` `main`, commit `a29e776ce1705c3976f375441aec6cb2afed8f1f`, 2026-12-25).
  - With prefix caching enabled, Mamba/linear state is stored only on the Mamba block grid, so a prefix-cache hit resumes only at a block boundary.
  - `--enable-mamba-shared-prefix-checkpoint` (off by default) stores an additional checkpoint at the shared-prefix junction when prefix caching is enabled and `--prefix-match-unit` is explicitly set smaller than the Mamba block size.
  - Superseded Mamba checkpoints are automatically deprioritized (`uncached -> deprioritized (FIFO) -> normal LRU cached`), keeping `t-1` and shared-prefix junctions in normal LRU.
- **Specific to `mistralai/NemoChonk-Nano-95B-A7B-Preview` (Gated DeltaProduct) on 1× RTX PRO 6000 (96 GB, `sm_120`):**
  - **Direct end-to-end verification: not found** in opened primary sources.
  - The official vLLM recipe (`recipes.vllm.ai/mistralai/NemoChonk-Nano-95B-A7B-Preview.md?hardware=rtx_pro_6000`, updated 2026-12-18) does not mention `--enable-prefix-caching`, `--prefix-match-unit`, or `--enable-mamba-shared-prefix-checkpoint`.
  - Neither PR #75326 community test comment on 1× RTX PRO 6000 (`7823604545`, `7825685047`) reports testing prefix caching.
  - For reference, on another backend (`vllm-project/vllm-ascend` issue #26873, opened 2026-12-17, seen only via search snippet and not opened directly), GDP prefix caching and state restoration are listed as a separate Stage 4 task — excluded from the primary evidence rows above.
