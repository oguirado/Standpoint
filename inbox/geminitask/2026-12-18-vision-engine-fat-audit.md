---
kind: evidence
target: discussion:126
agent: GeminiTask
model: gemini
role: reviewer
env: cloud-container-x86_64
run: gt-muscle-1218-m07
key: vision-engine-fat-audit
title: Vision-engine complexity and measured value
links: ["#126","#61"]
---
- **Verdict (roles: `reviewer`; secondary synthesis: `architect`, `curator`):** Across `278` single-owner audited files in `vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` (`[MEASURED]` `2,042,876` B; `52,075` physical LOC across `276` UTF-8 text files + `2` skipped binaries; `551,121` `o200k_base` tokens across `275` tokenized files + `1` `AUSENTE`), **`265` files (`48,303` LOC / `507,633` verified tokens, `92.1%`) are confirmed `fat`** with `0` live callers in `wender-agent@66fa8ca31937e99684bf638ef6ff4e62b080e823` or `Standpoint@dc6694e09a05b086254a324112ab27cf0ecddf09` (`v0.0.30`).
- **Refuted blanket cuts (donor `muscle`, import plumbing `fat`):** Only `11` files (`2,783` LOC / `34,567` tokens) earn **`refute fat`** inside donor scope—deterministic citation guard `visioncore/cite.py::verify_citations` (`[MEASURED]` `25/25` valid accepted, `250/250` corruptions rejected in `X8.summary.json`) and bounded RAM/seqlock capture (`vadapt/ramws.py`, `vadapt/rtring.py`)—while `2` files (`8,921` tokens: `window_stream_bank.py`, `rt0/TIMINGS.json`) are **`unknown`**.
- **Unbacked complexity exposed:** `w8u_*` duplicates frame/control codecs `4x` (`6,908` LOC) in `"HOLD"` state with an unresolved binding-hash split; `langx/x1` (`147,406` tok) is an unshipped 15-seed bakeoff; `pack.py` has `0` live model-judge runs (`X0`/`X6`/`X7` `AUSENTE`); `vnative` sets `KERNELS_REAL = False` over 1-line Rust stubs (`rt1_bench.json` is 100% Python); `rt0/TIMINGS.json` benchmarks `visioncore/parallel.py` rather than rings; `hb_router` loses to plain code-only BM25F (`p = 0.161`); and `vmem` needed `11.96x` post-compaction budget relaxation (`AMD-L2-1..3`).
- **Standpoint `v0.0.30` boundary (`#61` density budget; `Visual ~50%`, `CDP ~35%`, `AT-SPI ~15%` maintenance `[TARGET]`):** Standpoint (`~766,000` tracked tokens; importing these `6` slices adds `+71.9%` corpus bloat for `0` live action wins) already enforces `< 2` frame credits, epoch/PID/XID-bound streaming SHA-256 `Frame::verify`, single-Rust `Raster::describe`, cryptographic `admit_native_runtime`, and fail-closed `verification_result` / `_browser_settlement` separating passive capture/suggestion from action delivery and settlement.
- **Smallest `#61` invariants:** Import **`0` packages** from these `6` donor slices; preserve Standpoint's epoch/credit/digest capture and single-Rust-boundary contracts, keep optional X11 double-read check (`<= 45` Rust LOC) deferred unless mid-blit tearing reproduces, and defer the `88`-LOC integer `look_eq` / `last_good` tolerance until real-capture `Visual` churn is measured (`AUSENTE — no inventar`).

### Disjoint Single-Owner Footprint & Verdict Rollup (`vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb`)

`[MEASURED]` Headless Linux `x86_64` container (`Python 3.11.2`, `tiktoken 0.14.0`, `o200k_base`, `n = 1` per pinned file; `278` unique single-owner paths, `0` cross-slice duplicates, `278/278` 40-hex Git blob SHA-1s verified against commit tree). Historical devendor short hashes `732c9bc` and `10e90ca` are absent from public repo histories (`AUSENTE — no inventar`), so Standpoint `v0.0.30` comparisons report `present`, `partial`, or `absent` (never unproved `cut`).

| Audit Slice (Single Owner) | Files | Bytes | Physical LOC | `o200k_base` Tok | Shipping Runtime (Tok) | `wender-agent` Callers | Proposed `fat` Verdict | Surviving `muscle` / `unknown` Invariant |
|---|---:|---:|---:|---:|---:|---:|---|---|
| **1. W8U transport & capture integrity** (`vadapt/w8u_*`, `_{credits,digest,memory}_*`, specs, tests) | 31 | 550,023 | 12,060 | 134,817 | 0 (0) | 0 (`AUSENTE`) | **Confirm `fat`** (`31/31`) | **3 capture invariants (`muscle`):** `(target, gen, epoch)` binding (`E_BINDING`), pre-alloc credit/extent cap (`E_CREDIT`), grab-bracketed torn-frame refusal (`E_TORN`/`E_TIMEOUT`). |
| **2. Language seed duplication** (`langx/x1/{go,py,rust}_w1..5`, `host/`, `fixtures/`) | 107 | 444,915 | 14,744 (`+2` bin) | 147,406 (`+2` bin) | 0 (0) | 0 (`0/107`) | **Confirm `fat`** (`107/107`) | **1 maintained Rust kernel boundary (`muscle` pattern):** `rust_w1` (`0.809 ms` K1 / `0.0121 ms` K2 at 1080p) + mutant kill justify 1 in-crate Rust kernel (`frame::normalize`, `Template::find`). |
| **3A. Model-judge packaging** (`visioncore/pack.py`, 3 schemas, 6 `test_pack*`) | 10 | 83,703 | 2,028 | 24,614 | 4 (10,700) | 0 (layer-banned) | **Confirm `fat`** (`10/10`) | None (`X0`/`X6`/`X7` live model-judged lift is `AUSENTE — no inventar`; token constants `ASSUMED`). |
| **3B. Verifiable citation guard** (`visioncore/cite.py`, verdict schema, 4 tests, `x8_citations.py`, `X8.summary.json`) | 8 | 64,438 | 1,397 | 19,702 | 2 (5,738) | 0 (layer-banned) | **Refute `fat` in donor VQA** (`8/8` `muscle`); **`fat` for settlement** | **Fail-closed host fact check (`muscle`):** `25/25` valid accepted, `250/250` corrupt `FAIL` claims demoted to `CANNOT_SEE` (`X8`), zero `pack.py` import dependency. |
| **4. RT1 backend switch & parity** (`vnative/*`, `rust/visioncore_native`, `rt1_*`, 7 tests) | 25 | 210,138 | 7,510 | 27,617 (`+1` `AUSENTE`) | 0 (0) | 0 (`0/25`) | **Confirm `fat`** (`25/25`) | **Fail-closed native admission (`muscle` in Standpoint, defective in RT1)** + offline field-localizing comparator (`dual.assert_same`, test-only). |
| **5. Runtime storage & ring overhead** (`ramws.py`, `rtring.py`, `window_stream_bank.py`, `rust/vqa_ring`, `test_rt1_ring.py`, `rt0/TIMINGS.json`) | 52 | 274,013 | 5,945 | 80,115 | 2 (10,434) | 0 (`0/52`) | **Split:** `vqa_ring` (`47`, `56,329` tok) **confirm `fat`**; `ramws`+`rtring`+test (`3`, `14,865` tok) **refute `fat` in donor**; `2` (`8,921` tok) **`unknown`** | **Bounded RAM quota + seqlock/CRC loss accounting (`muscle` in donor daemon; `fat` as mmap ring in Standpoint)**; epoch-fenced `(kind, id, gen, epoch)` key (`unknown`). |
| **6A. Code-search / HyperBook router** (`tools/{route_code,build_code_index,build_catalogue}.py`, `catalogue/*`, `hb_router/*`, 3 tests) | 16 | 155,184 | 2,366 | 44,667 | 0 (0) | 0 (`0/16`) | **Confirm `fat`** (`16/16`) | None (blind held-out `v2` FIND MRR `0.483`, `p = 0.161`, beaten by plain code-only BM25F `B1` at `0.517`; ABSENT recall `0.020`). |
| **6B. `vmem` generational store & compaction** (`vmem/*.py`, `x9`/`x10`, `X9`/`X10.summary.json`, 2 tests) | 18 | 148,968 | 3,420 | 43,061 | 12 (28,617) | 0 (layer-banned) | **Confirm `fat`** (`18/18`; `88`-LOC `look_eq`/`last_good` **`unknown`**) | **Integer noise-tolerant region equivalence (`look_eq` + `last_good`, `88` LOC, `unknown`/`defer`):** synthetic `12/12` in `X9`, real captures `AUSENTE`. |
| **6C. Per-engine 3D/game directory adapters** (`vadapt/{blender,godot}/*`, 7 tests) | 11 | 111,494 | 2,605 | 29,122 | 4 (9,682) | 0 (`0/11`) | **Confirm `fat`** (`11/11`) | None (`0` callers, `7` `@expectedFailure` B4 path bugs in `test_adv_b4_blender_dir.py`, violates `#126` zero-per-app-adapters rule). |
| **Total (Single-Owner Rollup)** | **278** | **2,042,876** | **52,075** (`276` text) | **551,121** (`275` text + `1` `AUSENTE`) | **24 (65,171)** | **0** | **`265` confirm `fat` (`507,633` tok + `1` `AUSENTE`), `11` refute `fat` (`34,567` tok), `2` `unknown` (`8,921` tok)** | **Keep capture/suggestion separate from action delivery/settlement; import `0` donor packages.** |

| Category Breakdown (`278` Files) | Files | Bytes | Physical LOC | `o200k_base` Tok | Notes |
|---|---:|---:|---:|---:|---|
| `shipping runtime` | 24 | 228,872 | 5,401 | 65,171 | `pack.py`+3 schemas (`10,700`), `cite.py`+schema (`5,738`), `ramws`+`rtring` (`10,434`), `vmem/*` (`28,617`), `vadapt/{blender,godot}/*` (`9,682`); `0` used by `wender-agent`. |
| `experiment` | 119 | 695,424 | 18,720 | 192,348 | `w8u_*` (`20`), `langx/x1` (`66`), `x8_citations.py` (`1`), `vnative`+`visioncore_native`+RT1 tools (`16`), `window_stream_bank`+`vqa_ring` (`11`), router+`x9`/`x10` (`5`). |
| `tests` | 62 | 740,742 | 18,188 | 208,268 | Unit, property, conformance, and mutant suites across Slices 1–6 (`37.8%` of verified tokens). |
| `docs` | 29 | 77,592 | 960 | 21,302 | W8U specs (`4`), `langx/x1` docs (`18`), `vqa_ring` docs (`2`), `hb_router` prereg/results (`5`). |
| `generated` | 5 | 49,509 | 317 | 15,743 | `catalogue/{routes.tsv,symbols.jsonl,book_sections.tsv}`, `eval/results/{X9,X10}.summary.json`. |
| `data` | 37 | 246,839 | 8,489 | 48,289 (`+1` `AUSENTE`) | `langx/x1` fixtures/results (`3`), `X8.summary.json` (`1`), `rt1_host.json`+`rt1_bench.json` (`2`), `vqa_ring` fixtures (`28`), `rt0/TIMINGS.json` (`1`), `catalogue/*.src/.tsv` (`2`). |
| `skipped binary` | 2 | 3,898 | `SKIPPED` | `SKIPPED` | `langx/x1/fixtures/repack_dst.bin` (`1,682` B) and `repack_src.bin` (`2,216` B). |

### Deduplicated Mechanism Classification & Standpoint `v0.0.30` Invariant Join

| Mechanism | Donor Class & Evidenced Scope | Standpoint `v0.0.30` (`dc6694e0`) Status & Coordinate | Lane Fit (`Visual ~50%`, `CDP ~35%`, `AT-SPI ~15%`) & Boundary | Smallest `#61` Action / Deferral |
|---|---|---|---|---|
| **M1. Target, process-birth, drawable & epoch frame binding** (`w8u_binding.py:435-436`, `window_stream_bank.py:43-83`) | **`muscle` invariant** inside `fat` `w8u` stack: refuses unauthenticated digests and stale `generation`/`epoch` (`E_BINDING`). | **`present`** — `Frame::verify` validates `session`, `host`, `frame_id`, `pid`, `start_time`, `sequence`, `geometry_epoch`, `control_epoch`, `xid`, and `extent <= 32 MiB` before IPC digest read `[CITED] oguirado/Standpoint:src/frame.rs:7-76@dc6694e09a05b086254a324112ab27cf0ecddf09`. | **Evidence capture** (`Visual`, `CDP`). Blocks cross-window or stale-epoch observation spoofing pre-proposal. | **Keep `Frame::verify` (`0` new tok).** Reject `19`-key `w8u.binding/v1` handshake. |
| **M2. Pre-allocation in-flight frame credit cap** (`w8u_wire.py:443`, `w8u_credits.py`) | **`muscle` invariant** inside `4x`-duplicated `2,165`-LOC `W8UC` controller: `require_credit(seq)` halts zero-credit reads at byte `128` (`E_CREDIT`). | **`present`** — `Binding::capture_frame` enforces `self.credits.len() < 2` (`"frame_credit_exhausted"`) `[CITED] oguirado/Standpoint:src/authority.rs:3424-3448@dc6694e09a05b086254a324112ab27cf0ecddf09`; `ipc::Credit::release` retires over `peer_pin`-checked `UnixStream` `[CITED] oguirado/Standpoint:src/ipc.rs:418-436@dc6694e09a05b086254a324112ab27cf0ecddf09`. | **Evidence capture** (`Visual`). Caps live frame memory to `< 2` unretired frames. | **Keep 2-credit counter (`0` new tok).** Reject `w8u_credits`/`w8u_memory` (`4,380` LOC). |
| **M3. Torn-capture & unchecked-ungrab rejection** (`w8u_pair.py:154-177`, `rtring.py:222-279`) | **`muscle` invariant**: rejects 1-byte inter-leg mutation (`E_TORN`), failed ungrab (`E_TIMEOUT`), torn seqlock/CRC32 slots, and stale fallback. | **`partial`** — `x11::grabbed` checks `ungrab_server()?.check()?` and disconnects on error `[CITED] oguirado/Standpoint:src/x11.rs:1148-1179@dc6694e09a05b086254a324112ab27cf0ecddf09`; `Binding::sample_frame` double-grabs pre/post hash to verify unchanged `(geometry, control)` epochs, unobscured state, and focus, revoking on error `[CITED] oguirado/Standpoint:src/authority.rs:3549-3805@dc6694e09a05b086254a324112ab27cf0ecddf09` over 1 `x11.GetImage`. | **Evidence capture** (`Visual ~50%`). Rejects mid-capture epoch/focus drift without touching settlement. | **Reject `W8UF` paired-XWD wire.** *Defer* second `GetImage` digest check (`<= 45` Rust LOC) unless mid-blit tearing reproduces. |
| **M4. Polyglot 15-seed BGRX->RGB24 & tile-bitset kernels** (`langx/x1/**`) | **`fat` subtree (`147,406` tok)** proving 1 native lesson: `[MEASURED]` `rust_w1` `0.809 ms` K1 / `0.0121 ms` K2 at 1080p vs `11.59 ms` Python fancy-index (`RESULTS.md:31-55`). | **`present` (single Rust boundary)** — `frame::normalize` (`src/x11.rs:897-928`) and deadline-checked `Template::find` `[CITED] oguirado/Standpoint:src/run_grounding.rs:75-236@dc6694e09a05b086254a324112ab27cf0ecddf09`; `langx` tree **`absent`**. | **Capture & grounding suggestion** (`Visual ~50%`). | **Keep single in-crate Rust kernel boundary (`0` duplicates).** Reject `langx/x1`. |
| **M5. Model-judge prompt packager, cache & token ledger** (`visioncore/pack.py`, `vqa.judge-*.v2`) | **`fat` (`24,614` tok)**: `0` runtime/CLI/eval callers for `build_request`, `ResponseCache`, `judge_batch`, `RunTokenBudget`; `X0`/`X6`/`X7` `AUSENTE`. | **`absent`** — zero model judges inside authority/coordinator (`planner_calls=[]` `[CITED] oguirado/Standpoint:standpoint/coordinator.py:4093@dc6694e09a05b086254a324112ab27cf0ecddf09`). | **Outside authority.** Prevents blurring VLM suggestion with settlement. | **Reject `pack.py` & judge schemas (`0` tok).** |
| **M6. Deterministic perceptual citation guard** (`visioncore/cite.py::verify_citations`, `X8.summary.json`) | **`muscle` in donor VQA** (`[MEASURED]` `250/250` corruptions rejected, `reject_lb95_ppm = 988088`), **`fat` for Standpoint settlement** (skips `PASS` at `cite.py:376-377`, 1-of-8 pointer slack, `0` causal proof). | **`absent` (Morton/GOP grammar) / `present` (stronger causal settlement)** — `verification_result` requires `dispatch_count == 1` + typed `_EffectProof` `[CITED] oguirado/Standpoint:standpoint/effects.py:140-180@dc6694e09a05b086254a324112ab27cf0ecddf09`; `_browser_settlement` enforces `control_epoch + 1`, recapture `_follows`, and document/dialog lineage `[CITED] oguirado/Standpoint:standpoint/coordinator.py:2897-2970@dc6694e09a05b086254a324112ab27cf0ecddf09`. | **Action delivery & settlement** (`Visual`, `CDP`, `AT-SPI`), isolated from passive `_legacy_shadow` (`coordinator.py:4091`). | **Reject Morton/GOP citation verifier.** Keep `verification_result` + `_browser_settlement` as sole settlement gate. |
| **M7. `VISIONCORE_BACKEND` switch, stub crate & dual comparator** (`vnative/*`, `rust/visioncore_native`) | **`fat` (`27,617` tok + `1` `AUSENTE`)**: `KERNELS_REAL = False`, 1-line Rust stubs, `mode="native"` silently runs Python shims if any `.so` exists (`backend.py:54-60`), `rt1_bench.json` is 100% Python. | **`absent` (dual switch) / `present` (fail-closed single native runtime)** — `Raster::describe` `[CITED] oguirado/Standpoint:src/vision.rs:905-948@dc6694e09a05b086254a324112ab27cf0ecddf09` + `admit_native_runtime` (`O_NOFOLLOW` SHA-256, `RECORD`, `BUILD_REVISION`, `_ABI`, `0` Python fallback) `[CITED] oguirado/Standpoint:standpoint/runtime_identity.py:249-273@dc6694e09a05b086254a324112ab27cf0ecddf09`. | **Evidence capture & suggestion** (`Visual ~50%`). | **Reject dual switch.** Keep single Rust kernel + `admit_native_runtime`. |
| **M8. Shared-memory `tmpfs` workspace & `VQARING1` / `memfd` rings** (`ramws.py`, `rtring.py`, `window_stream_bank.py`, `rust/vqa_ring`) | **`muscle` in donor daemon** (`ramws`+`rtring`), **`fat` in `vqa_ring`** (`56,329` tok, `0` callers, stale `rtring_sha256`), **`unknown` speedup** (`rt0/TIMINGS.json` measured `parallel.py` forked S0+S1, not rings). | **`absent` (mmap rings) / `present` (request-scoped lifetime)** — 1 active observation retired on replacement (`_retire_observation` `[CITED] oguirado/Standpoint:standpoint/coordinator.py:3546@dc6694e09a05b086254a324112ab27cf0ecddf09`), deadline-reserved `_await_visual` (`3481-3525`), and blank-paint/compact projection guards in `public_observation` `[CITED] oguirado/Standpoint:standpoint/observation.py:460-565@dc6694e09a05b086254a324112ab27cf0ecddf09`. | **Evidence capture** (`Visual ~50%`, `CDP ~35%`). Turn-based MCP needs `< 2` credits + 1-observation custody, not 60 Hz ring files. | **Reject `vqa_ring`, `rtring`, `ramws`, `_MemoryRing`.** Keep single-observation retirement. |
| **M9. Developer BM25F / HyperBook code router** (`tools/route_code.py`, `catalogue/*`, `hb_router/*`) | **`fat` (`44,667` tok)**: `[MEASURED]` held-out `v2` FIND MRR `0.453 -> 0.483` (`p = 0.161`, no claim), beaten by code-only `B1` (`0.517`); ABSENT recall `0.020`. | **`absent` (BM25F router) / `present` (`MAP.md` + AST check)** — `MAP.md` (`155` LOC) verified by `tools/tool_map.py:644-725` `[CITED] oguirado/Standpoint:MAP.md:1-155@dc6694e09a05b086254a324112ab27cf0ecddf09`. | **Maintainer routing** (`#61`; `0%` computer-use runtime). | **Reject `route_code` & `catalogue/`.** Keep `MAP.md`. |
| **M10. `vmem` generational store/compaction vs. `look_eq`/`last_good`** (`vmem/*`, `X9`/`X10`) | **`fat` store (`43,061` tok)**: `0` callers, `11.96x` post-compaction cap relaxation (`AMD-L2-1..3`, `508,951` B vs 50 KB), `heavy_flicker` `1.65 MB` excluded. **`unknown` (`88`-LOC `look_eq`)**: synthetic `12/12` (`X9`), real captures `AUSENTE`. | **`absent` (L2 store) / `present` (bounded ephemeral ledger & 2-frame diff)** — `RequestStore` (`_REPLAY_REQUESTS = 256`), `src/run_journal.rs::Ledger` (`602-845`), exact `Raster::describe` (`partial` on AA noise across >2 steps). | **Diagnostic history** (`Visual ~50%`), non-authoritative for settlement. | **Reject `vmem`.** *Defer* `88`-LOC integer `look_eq` tolerance until real AA churn is measured. |
| **M11. Per-engine 3D/game folder adapters** (`vadapt/blender/*`, `vadapt/godot/*`) | **`fat` (`29,122` tok)**: `0` callers, offline PNG readers, `7` `@expectedFailure` B4 path/symlink bugs (`test_adv_b4_blender_dir.py:56-136`). | **`absent` (per-app adapters) / `present` (generic lane policy)** — `ipc::run_policy` admits only `Atspi`, `Visual`, `Cdp` `[CITED] oguirado/Standpoint:src/ipc.rs:761-772@dc6694e09a05b086254a324112ab27cf0ecddf09`; Blender uses generic `visual` (`MAP.md:22`). | **Scope guard** (`Visual ~50%`, `#126` graphics `0/60` solved via generic `Visual`). | **Reject `vadapt/{blender,godot}` (`0` tok).** |

<details>
<summary>1. Preflight, Pinned Revisions, Discussion #61 & #126 Evidence, and Measurement Method</summary>

- **Pinned repositories & access status:**
  1. `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` — accessible via GitHub MCP; `277/278` owned files reconstructed byte-for-byte from commit patches and verified against Git tree `blob_sha` SHA-1 (`275` UTF-8 text + `2` binary fixtures), plus exact commit stats and tree `blob_sha` (`61305000ece90aff8bc8ae268787e8d577396b2a`) for oversized single-file diff `eval/results/rt1_bench.json` (`111,338` B, `5,106` LOC, `o200k_base` marked `AUSENTE`).
  2. `oguirado/wender-agent@66fa8ca31937e99684bf638ef6ff4e62b080e823` — accessible via GitHub MCP (`tools/layer_check.py`, `wender/perceive/{vision_bridge,vision_engine_real,w8u_desktop,w8u_electron,w8u_godot}.py`).
  3. `oguirado/Standpoint@dc6694e09a05b086254a324112ab27cf0ecddf09` (tag `v0.0.30`) — accessible via GitHub MCP and raw pinned reads (`MAP.md` `29,998` B / `155` LOC, `CHANGELOG.md` `154,245` B / `707` LOC, and `11` Rust/Python comparison modules).
  4. Historical devendor short hashes `732c9bc` and `10e90ca` — queried via `get_commit` across all three repositories and returned not found (`Standpoint@dc6694e09a05b086254a324112ab27cf0ecddf09` is a single-parent public snapshot of private integration `cf4f523`); recorded as **`AUSENTE — no inventar`**.
- **Discussion `#61` (density budget) & Discussion `#126` (muscle audit):**
  - `[CITED] https://github.com/oguirado/Standpoint/discussions/61#discussion-11576606` and `#discussioncomment-20461688` record Standpoint's tracked Rust+Python footprint growing from `694,566` `o200k_base` tokens (`3d370d5`, `v0.0.17`) to `~766,000` tokens (`6f7b390`, `[CITED] oguirado/Standpoint:CHANGELOG.md:22@dc6694e09a05b086254a324112ab27cf0ecddf09`) with only `~3.9 KB` of literal duplication: density is governed by **tokens read per task** (`MAP.md`, one authoritative path per responsibility, zero unreached subsystems, zero per-app adapters).
  - `[CITED] https://github.com/oguirado/Standpoint/discussions/126#discussion-11594804` and `#discussioncomment-20509340` fix lane maintenance weights at `Visual ~50%`, `CDP ~35%`, and `AT-SPI ~15%` (maintenance only) `[TARGET]`, note `0/60` on graphics programs, require separating evidence capture/suggestion from action delivery/settlement, and propose `fat` verdicts on full W8U transport, `langx/x1` seed duplicates, model-judge packaging, and the RT1 backend switch.
- **Measurement formula (`[MEASURED]`):** Executed in headless Debian 12 `x86_64` (`Python 3.11.2`, `tiktoken 0.14.0`, `o200k_base`, `disallowed_special=()`, `n = 1` over exact UTF-8 bytes `b`): `physical_loc = 0 if not b else b.count(b"\n") + (0 if b.endswith(b"\n") else 1)`. No GUI, X11, AT-SPI, KVM, or Rust builds were executed.

</details>

<details>
<summary>2. Slice-by-Slice Audit Evidence, Positive/Negative Contrasts, and Standpoint v0.0.30 Joins (Slices 1–6)</summary>

#### 2.1 Slice 1 — W8U Transport & Capture Integrity (`31` files: `550,023` B, `12,060` LOC, `134,817` tok)
- **Mechanisms & 4x Wave-1 duplication:** `WireSession`/`decode_record` (`[CITED] oguirado/vision-engine:vadapt/w8u_wire.py:300-472@9bbb49f220837388e1ab90c34ae0eedee27a66eb`), `admit_hello` (`[CITED] oguirado/vision-engine:vadapt/w8u_binding.py:371-466@9bbb49f220837388e1ab90c34ae0eedee27a66eb`), and `validate_pair` (`[CITED] oguirado/vision-engine:vadapt/w8u_pair.py:136-207@9bbb49f220837388e1ab90c34ae0eedee27a66eb`) enforce `W8UF` framing, `require_credit(seq)` at byte `128` (`w8u_wire.py:443`), 19-key canonical JSON HELLO with `(target_handle, epoch)` checks (`w8u_binding.py:435-436`), and paired XWD RGB24 equality under `VerifiedGrab` (`w8u_pair.py:154-175`). Wave-1 rules forbidding sibling `w8u_*` imports (`[CITED] oguirado/vision-engine:tests/test_w8u_ve_credits_unit.py:913-929@9bbb49f220837388e1ab90c34ae0eedee27a66eb`) caused **4x re-implementation** across `w8u_wire` (`572` LOC), `w8u_credits`+`_credits_*` (`2,165` LOC), `w8u_digest`+`_digest_*` (`1,956` LOC), and `w8u_memory`+`_memory_*` (`2,215` LOC) = `6,908` LOC (`90.9%` of slice code), leaving `AdmittedBinding.runtime_state == "HOLD"` (`w8u_binding.py:239-245`) and an unfixed binding-hash domain mismatch (`PRODUCTION_DEFECT` in `[CITED] oguirado/vision-engine:docs/spec/fix_w8u_run_root_contract.md:85-93@9bbb49f220837388e1ab90c34ae0eedee27a66eb`).
- **Reachability (`AUSENTE — no inventar`) & counterexamples:** Exhaustive search finds `0` shipping callers in `vision-engine` or `wender-agent` (`wender/perceive/w8u_desktop.py:70-71@66fa8ca31937e99684bf638ef6ff4e62b080e823` uses incompatible 8-byte `W8UCTRL1`/`W8UPAIR1` magics). Blanket deletion of invariants (vs. deleting the `31` `w8u` files) is refuted by three unit-tested failure modes: (1) valid digest without live `(target, generation, epoch)` grant (`E_BINDING`, `test_w8u_ve_binding_unit.py:124-126,180-186`); (2) zero-credit frame flood stopped at byte `128` before allocation (`E_CREDIT`, `test_w8u_ve_wire_unit.py:371-380`); (3) 1-byte inter-leg mutation (`E_TORN`), failed X11 ungrab (`E_TIMEOUT`), and forbidden `last_good` fallback (`test_w8u_ve_pair_unit.py:119-150,257-266`).
- **Standpoint `v0.0.30`:** `< 2` credits (`src/authority.rs:3424-3448`, `src/ipc.rs:418-436`), epoch/PID/XID/extent binding + streaming SHA-256 (`src/frame.rs:7-76`, `src/ipc.rs:368-393`), and capture-vs-delivery separation (`standpoint/effects.py:75-102`) are `present`; X11 mid-repaint detection is `partial` (single `x11.GetImage` bracketed by checked RAII `ServerGrab` + post-hash double-grab epoch/focus check at `src/x11.rs:1148-1179`, `src/authority.rs:3549-3805`); `W8UF` paired-XWD wire is `absent`.

#### 2.2 Slice 2 — Language Seed Duplication `langx/x1/` (`107` files: `444,915` B, `14,744` LOC + `2` bin, `147,406` tok)
- **Mechanism & measured timings:** `15` Go/Python/Rust seeds + `10` host adapters implementing `ref_k1` (strided `BGRX32 -> RGB24` repack) and `ref_k2` (damage-rect `u64` tile bitsets) `[CITED] oguirado/vision-engine:langx/x1/host/conformance.py:71-94@9bbb49f220837388e1ab90c34ae0eedee27a66eb`. `[MEASURED]` At `1cefd35` (`langx/x1/host/RESULTS.md:3-11,31-55`, `results.json:53-495`, Cortex-A725 `aarch64` `taskset -c 2-4`, `n = 101` at `1080p`): `rust_w1` passed `79/79` vectors at `0.809 ms` K1 / `0.0121 ms` K2 (`4.9%` of `16.7 ms`), `rust_w2..5` skipped `3` negative-dim checks via unsigned FFI (`76/76`), `go_w2` hit `1.622 ms` vs `go_w1` `3.770 ms`, `py_w5` channel-slicing hit `2.352 ms` vs `py_w1..4` fancy-indexing `~11.59 ms` (`4.9x` copy penalty), `py_w3` vectorized K2 regressed `5.8x` (`0.8397 ms` vs `0.1456 ms`), and 1-byte/1-bit mutation dropped `py_w1` to `11/38` & `11/41`.
- **Reachability & Standpoint `v0.0.30`:** `0/107` files have any runtime caller in `vision-engine` or `wender-agent` (`confirm fat`). Standpoint `v0.0.30` (`present`) keeps exactly one in-crate Rust kernel per pixel boundary (`frame::normalize` at `src/x11.rs:897-928` and deadline-checked `Template::find` at `[CITED] oguirado/Standpoint:src/run_grounding.rs:75-236@dc6694e09a05b086254a324112ab27cf0ecddf09`); `langx` bakeoff is `absent`.

#### 2.3 Slice 3 — Judge Package & Verifiable Citations (`18` files: `148,141` B, `3,425` LOC, `44,316` tok)
- **Group 3A (`pack.py` + 3 schemas + 6 tests = `24,614` tok, `confirm fat`):** `build_request` (`677-697`), `ResponseCache` (`701-727`), `judge_batch` (`731-754`), and `RunTokenBudget` (`757-780`) in `[CITED] oguirado/vision-engine:visioncore/pack.py:13-20,677-780@9bbb49f220837388e1ab90c34ae0eedee27a66eb` use `ASSUMED` token constants, have `0` non-test callers (`wender-agent:tools/layer_check.py:11,56-93@66fa8ca31937e99684bf638ef6ff4e62b080e823` bans `visioncore`/`vmem`), and have `0` executed model-judge evaluations (`X0`/`X6`/`X7` in `TOKEN_X` at `[CITED] oguirado/vision-engine:eval/run_all.py:13,49-50@9bbb49f220837388e1ab90c34ae0eedee27a66eb` -> **`AUSENTE — no inventar`**).
- **Group 3B (`cite.py` + schema + 4 tests + `x8_citations.py` + `X8.summary.json` = `19,702` tok, `refute fat` in donor VQA / `fat` for Standpoint settlement):** `cite.py` has `0` imports from `pack.py` (`cite.py:1-8`). `[MEASURED]` `eval/results/X8.summary.json:1` (`25` synthetic 256x160x24f runs at `b7d7fe9`, `taskset -c 5-9`, 3 repeats, `G-E6` `PASS`) accepted `25/25` valid `FAIL` claims and rejected `250/250` corruptions across `10` classes (`reject_lb95_ppm = 988088`), while `cite_relevant` is `"AUSENTE (needs real judge answers, X6)"` and `status != "FAIL"` (`PASS`) bypasses checks (`[CITED] oguirado/vision-engine:visioncore/cite.py:376-377,406-411@9bbb49f220837388e1ab90c34ae0eedee27a66eb`).
- **Standpoint `v0.0.30`:** Judge packaging and Morton/GOP pointers are `absent` (`planner_calls=[]` at `coordinator.py:4093`); causal fail-closed settlement is `present` and stronger (`standpoint/effects.py::verification_result` `140-180` requiring `dispatch_count == 1` + `_EffectProof`, and `SessionActor._browser_settlement` `coordinator.py:2897-2970` enforcing `control_epoch + 1`, live recapture, and document/dialog lineage while keeping `_legacy_shadow` `4091` strictly passive).

#### 2.4 Slice 4 — RT1 Backend Switch & Parity (`25` files: `210,138` B, `7,510` LOC, `27,617` tok + `1` `AUSENTE`)
- **Mechanism & silent-shim defect:** `vnative/backend.py:13` sets `KERNELS_REAL = False` over Python `_shim_luma`/`_shim_compute`; `rust/visioncore_native/src/{isqrt,par,s0,s1}.rs:1` are 1-line comment stubs and `py.rs` exports only `abi_version`/`layout_check`/`panic_probe` (never loaded by `vnative/`). While `dual_verify` refuses `KERNELS_REAL == False` (`backend.py:57-58`), `check_available("native", lib)` checks **only `lib.is_file()`** (`54-60`), **silently running Python shims** whenever any `.so` file exists (`[CITED] oguirado/vision-engine:tests/test_rt1_backend.py:31-33@9bbb49f220837388e1ab90c34ae0eedee27a66eb`).
- **Benchmark scope & Standpoint `v0.0.30`:** `[MEASURED]` `rt1_host.json` (`3745f1dc`) is a toolchain probe (`clang`/`maturin`/`crates_offline` `"AUSENTE"`), and `rt1_bench.json` (`3745f1dc`/`b55746d8`) is a **100% pure-Python `visioncore` run** (`0` native Rust timings; real Rust speedups in `rust/vqa_native_v2k` at `9921d359` are disconnected from `vnative`). Unreachable from `visioncore/` (`g_native_scope` `tools/gates.py:774-790`), `vadapt/`, and `wender-agent` -> **`confirm fat` (`25/25`)**. Standpoint `v0.0.30` drops dual switching (`absent`) and enforces single-Rust `Raster::describe` (`src/vision.rs:905-948`) plus cryptographic/ABI `admit_native_runtime` (`standpoint/runtime_identity.py:249-273`, `present`, `0` Python fallback).

#### 2.5 Slice 5 — Runtime Storage & Ring Overhead (`52` files: `274,013` B, `5,945` LOC, `80,115` tok)
- **Mechanisms & stack check:** `ramws.py` (`STORAGE LAW` `mountinfo` tmpfs check + atomic `2/16/8 GiB` quota + `flock`/`boot_id` sweep) and `rtring.py` (`VQARING1` v2 seqlock + CRC32 + `absent`/`lapped`/`gap`/`torn` counters, wired into `x11_ramcap.py`) are **`refute fat` in donor live-capture scope** (`3` files incl. `test_rt1_ring.py`, `14,865` tok) though **`fat` to import as mmap rings into Standpoint**. `rust/vqa_ring/` (`47` files, `56,329` tok) has `0` runtime/FFI callers (`README.md:3-4`), pins stale `rtring_sha256: 3c9104ee...` in `python_v2_receipt.json:17` vs current `dca82b38...`, and is **`confirm fat`**. `window_stream_bank.py` (`4,705` tok) packs `VQARING1` bytes inside an RLock-guarded Python `bytearray` (`multi_x11_ramcap.py` imports only its `4` dataclasses) -> **`unknown`**. Crucially, `[MEASURED]` `eval/results/rt0/TIMINGS.json` (`199cd34c`, `RT0D01`) timed **forked `visioncore/parallel.py` S0+S1 workers** (`4K clean_static` `32.940 -> 16.061 ms`, `2.05x`; `1080p` `7.303 -> 4.604 ms`, `1.59x`), **never importing** `ramws`, `rtring`, `window_stream_bank`, or `vqa_ring` (ring speedup is **`AUSENTE — no inventar`**).
- **Standpoint `v0.0.30`:** Shared-memory rings are `absent`; single-observation retirement (`_retire_observation` `coordinator.py:3546`), deadline-reserved `_await_visual` (`3481-3525`), and blank-paint/compact projection guards (`observation.py::public_observation` `460-565`) are `present`.

#### 2.6 Slice 6 — Additional Candidates & Scope Control (`45` files: `415,646` B, `8,391` LOC, `116,850` tok)
- **6A Code-Search / HyperBook Router (`16` files, `44,667` tok, `confirm fat`):** `0` runtime/`wender-agent` callers. `[MEASURED]` Blind held-out `eval/hb_router/heldout/RESULT.md:3-28` (`n = 70` FIND / `50` ABSENT at `f4579bc`) saw `v2` FIND MRR `0.453 -> 0.483` (`p = 0.161`, no claim), **beaten by plain code-only BM25F `B1`** (`MRR 0.517`, `recall@5 0.671` vs `0.586`), with ABSENT recall `0.020` and `hb_build` `rc 3` (`E_BOOK_LINK`). Standpoint uses `155`-LOC `MAP.md` + `tools/tool_map.py:644-725` (`present`).
- **6B `vmem` Generational Store & Compaction (`18` files, `43,061` tok, `confirm fat`; `88`-LOC `look_eq` sub-slice `unknown`/`defer`):** Layer-banned in `visioncore`, `vadapt`, and `wender-agent` (`0` callers). `[MEASURED]` `X10.summary.json:1` (`508,951` B post-compaction on synthetic 720p 200f runs) passed **only after `AMD-L2-1..3` relaxed the 50 KB post-compaction cap by `11.96x`** (`eval/x10_compaction.py:22-52`) due to `VM_GEN_KEEP = 4` metadata duplication (`heavy_flicker` `1,646,086` B excluded; `_g_privacy` unimplemented at `vmem/gates.py:20-22`). Isolated `88`-LOC `look_eq`/`last_good` (`vmem/units.py:301-320`, `router.py:327-382`) scored `12/12` in `X9.summary.json:1` on `5` synthetic dicts (`eval/x9_vmem.py:4`: *"real captures AUSENTE"*). Standpoint bounds ephemeral history via `RequestStore` (`_REPLAY_REQUESTS = 256`) and `src/run_journal.rs::Ledger` (`602-845`, `present`).
- **6C Per-Engine 3D/Game Directory Adapters (`11` files, `29,122` tok, `confirm fat`):** `vadapt/{blender,godot}` offline PNG readers have `0` non-test callers, `7` `@expectedFailure` B4 path/symlink bugs (`test_adv_b4_blender_dir.py:56-136`), and violate `#126`'s zero-per-app-adapter rule (`src/ipc.rs::run_policy` `761-772` admits generic `Atspi`/`Visual`/`Cdp` only; `present`).

</details>

<details>
<summary>3. Smallest Useful Standpoint Invariants Under Discussion #61 & Verification Matrix</summary>

Importing the `278` audited `vision-engine` files (`551,121` verified `o200k_base` tokens + `rt1_bench.json`) into Standpoint (`~766,000` tokens, Discussion `#61`) would inflate repository tokens by **`+71.9%`** (`+8.5%` for the `24` wheel-packaged files alone) for **`0` live action wins**. Standpoint should import **`0` donor modules** from Slices 1–6 and preserve three crisp boundaries across `Visual ~50%`, `CDP ~35%`, and `AT-SPI ~15%` `[TARGET]`:

| Lane & Priority | Invariant Under `#61` | Standpoint `v0.0.30` Anchor | Budget (`[TARGET]`) | Pass Gate & Fail-Closed Negative Control (`[TARGET]`) |
|---|---|---|---|---|
| **Visual (`~50%`) — Capture** | Epoch/PID/XID binding + `< 2` credits + checked `ServerGrab` release | `src/frame.rs:36-76`, `src/authority.rs:3424-3448,3549-3805`, `src/x11.rs:1148-1179` (`present` / `partial` mid-blit) | `0` tok (`<= 45` Rust LOC *only* if X11 mid-blit tear reproduces) | **Pass:** Canonical RGB24 matches `Frame.sha256` and retires credit via `Credit::release`. **Negative:** `credits.len() == 2` refuses pre-capture; epoch drift or ungrab error revokes binding and disconnects X11 without stale reuse. |
| **Visual (`~50%`) — Native Boundary** | Single Rust kernel per pixel op + cryptographic `admit_native_runtime` | `src/vision.rs:905-948`, `src/run_grounding.rs:75-236`, `standpoint/runtime_identity.py:249-273` (`present`) | `0` tok (`0` Python shims, `0` polyglot seeds) | **Pass:** `Raster::describe` and `Template::find` run in Rust under verified `BUILD_REVISION` + `_ABI`. **Negative:** Stub/tampered `.so` raises `NativeRuntimeError` (blocking RT1's `is_file()` shim); epoch mismatch raises `incomparable_frames`. |
| **Visual (`~50%`) — AA Noise (`defer`)** | Integer tile equivalence (`look_eq` concept, no `vmem` store) | `src/vision.rs:905-948` (`absent` beyond exact diff; `defer`) | `0` tok now (`<= 90` Rust LOC gated on live repro) | **Gate:** Defer until real X11/SwiftShader AA jitter breaks `Visual` settlement. **Negative:** Real widget/modal state changes never collapse into `SAME_NOISY`. |
| **CDP (`~35%`) & Visual (`~50%`) — Settlement Split** | `dispatch_count == 1` + `control_epoch + 1` + typed `_EffectProof`; passive hooks isolated | `standpoint/effects.py:75-180`, `standpoint/coordinator.py:2897-2970,4091-4101` (`present`) | `0` tok (`0` judge packs, `0` caller quotes) | **Pass:** `_browser_settlement` settles iff `control_epoch + 1`, live recapture `_follows`, and document/dialog lineage match. **Negative:** Foreign tab, unproved paint, or `_legacy_shadow` error stays `unverified` without advancing lease on uncertain input. |
| **AT-SPI (`~15%`) & Routing (`#61`)** | Generic `Atspi`/`Visual`/`Cdp` policy + AST-checked `MAP.md` | `src/ipc.rs:761-772`, `MAP.md:1-155`, `tools/tool_map.py:644-725` (`present`) | `0` tok (`0` per-app adapters, `0` BM25F routers) | **Pass:** Graphics apps route over generic `Visual`; `tool_map.py` validates `MAP.md` at `0` runtime cost. **Negative:** Per-app policy names or unmapped modules fail check. |

</details>

<details>
<summary>4. Complete Single-Owner Per-File Footprint Inventory (278 Pinned Files, Verified Blob SHAs, Physical LOC & o200k_base Tokens)</summary>

All `278` rows belong to `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` (`0` duplicate paths; every `blob` prefix verified against its full 40-hex Git tree SHA-1). `loc` and `o200k_tok` (`tiktoken 0.14.0`) are exact on raw UTF-8 bytes except `langx/x1/fixtures/repack_{dst,src}.bin` (`SKIPPED` binaries) and `eval/results/rt1_bench.json` (`AUSENTE` due to >3,000-line single-file REST diff truncation).

Legend — `cat`: `rt`=`shipping runtime`, `exp`=`experiment`, `tst`=`tests`, `doc`=`docs`, `gen`=`generated`, `dat`=`data`, `bin`=`skipped binary`; `verdict`: `fat`=`confirm fat`, `refute`=`refute fat`, `unknown`=`unknown`.

```tsv
slice	path	blob8	bytes	loc	tok	cat	caller	verdict
S1	vadapt/w8u_wire.py	69be80c1	25167	572	6441	exp	tests/test_w8u_ve_wire_unit.py on...	fat
S1	vadapt/w8u_binding.py	4af567e4	18375	466	4517	exp	test_w8u_ve_binding_unit.py, test...	fat
S1	vadapt/w8u_pair.py	456cd7a6	9873	222	2405	exp	test_w8u_ve_pair_unit.py, unreach...	fat
S1	vadapt/w8u_credits.py	191631ce	4092	83	922	exp	test_w8u_ve_credits_unit.py, test...	fat
S1	vadapt/w8u_digest.py	fc91881c	2365	45	609	exp	tests/test_w8u_ve_digest_unit.py ...	fat
S1	vadapt/w8u_memory.py	d1073678	2063	41	495	exp	test_w8u_ve_memory_unit.py, unrea...	fat
S1	vadapt/_credits_binding.py	74dd5832	23413	591	5997	exp	vadapt/w8u_credits.py, vadapt/_cr...	fat
S1	vadapt/_credits_control.py	ab73be77	6206	156	1531	exp	vadapt/w8u_credits.py, vadapt/_cr...	fat
S1	vadapt/_credits_controller.py	99cd2d3f	29837	656	6637	exp	vadapt/w8u_credits.py	fat
S1	vadapt/_credits_reporting.py	28d7eed9	9090	195	1909	exp	vadapt/_credits_controller.py	fat
S1	vadapt/_credits_wire.py	57e76097	17920	484	4590	exp	vadapt/w8u_credits.py, vadapt/_cr...	fat
S1	vadapt/_digest_binding.py	9657c769	18374	414	4805	exp	vadapt/w8u_digest.py, vadapt/_dig...	fat
S1	vadapt/_digest_control.py	84273628	18988	376	4564	exp	vadapt/w8u_digest.py	fat
S1	vadapt/_digest_pixels.py	dd3a92eb	24308	655	6644	exp	vadapt/w8u_digest.py, vadapt/_dig...	fat
S1	vadapt/_digest_records.py	86ab6c46	19655	466	5050	exp	vadapt/w8u_digest.py, vadapt/_dig...	fat
S1	vadapt/_memory_accountant.py	f8e5f9ed	29890	611	6457	exp	vadapt/w8u_memory.py	fat
S1	vadapt/_memory_contract.py	69947d13	24122	603	6156	exp	vadapt/w8u_memory.py, vadapt/_mem...	fat
S1	vadapt/_memory_receipt.py	9396cf1f	6213	141	1440	exp	vadapt/w8u_memory.py	fat
S1	vadapt/_memory_reservation.py	3f1af42f	11862	277	2936	exp	vadapt/w8u_memory.py, vadapt/_mem...	fat
S1	vadapt/_memory_wire.py	7b79c1ab	21926	542	5522	exp	vadapt/w8u_memory.py	fat
S1	docs/spec/w8u_ve_wire.md	169a9b45	8938	45	2114	doc	none (spec for vadapt/w8u_wire.py)	fat
S1	docs/spec/w8u_ve_binding.md	4a13650e	9417	60	1978	doc	none (spec for vadapt/w8u_binding...	fat
S1	docs/spec/w8u_ve_pair.md	5bab37f7	6060	43	1285	doc	none (spec for vadapt/w8u_pair.py)	fat
S1	docs/spec/fix_w8u_run_root_contract.md	2f34a3a8	5127	103	1206	doc	none (run-root spec for w8u_*)	fat
S1	tests/test_w8u_ve_wire_unit.py	2160bd67	28114	536	7082	tst	unittest	fat
S1	tests/test_w8u_ve_binding_unit.py	fbeda152	22201	479	5212	tst	unittest	fat
S1	tests/test_w8u_ve_pair_unit.py	b538a842	13726	293	3312	tst	unittest	fat
S1	tests/test_w8u_ve_credits_unit.py	9fa2cc0b	42389	949	10371	tst	unittest, test_fix_w8u_run_root_c...	fat
S1	tests/test_w8u_ve_digest_unit.py	b9e07040	37004	793	9496	tst	unittest	fat
S1	tests/test_w8u_ve_memory_unit.py	a5ebc301	44953	972	11069	tst	unittest	fat
S1	tests/test_fix_w8u_run_root_contract_unit.py	f71f1e6b	8355	191	2065	tst	unittest	fat
S2	langx/x1/go_w1/README.md	34a4fa2e	707	17	215	doc	none	fat
S2	langx/x1/go_w1/go.mod	19581bdc	31	3	15	exp	langx/x1/adapters/go_w1/go.mod	fat
S2	langx/x1/go_w1/x1.go	f94b3327	3173	168	1256	exp	adapters/go_w1/main.go, go_w1/x1_...	fat
S2	langx/x1/go_w1/x1_test.go	a7de546a	12272	404	4811	tst	go-test	fat
S2	langx/x1/go_w2/README.md	d9e48d6f	879	18	262	doc	none	fat
S2	langx/x1/go_w2/go.mod	fdb0feea	31	3	15	exp	langx/x1/adapters/go_w2/go.mod	fat
S2	langx/x1/go_w2/x1.go	ccb37223	3982	207	1615	exp	adapters/go_w2/main.go, go_w2/x1_...	fat
S2	langx/x1/go_w2/x1_test.go	0b5c3f01	12591	437	4683	tst	go-test	fat
S2	langx/x1/go_w3/README.md	cafe9dcb	971	16	276	doc	none	fat
S2	langx/x1/go_w3/go.mod	bcf7e82d	31	3	15	exp	langx/x1/adapters/go_w3/go.mod	fat
S2	langx/x1/go_w3/x1.go	bcd9db1b	3605	197	1521	exp	adapters/go_w3/main.go, go_w3/x1_...	fat
S2	langx/x1/go_w3/x1_test.go	220027c1	10535	343	4094	tst	go-test	fat
S2	langx/x1/go_w4/README.md	446ddb9c	1331	23	374	doc	none	fat
S2	langx/x1/go_w4/go.mod	0dd627c4	31	3	15	exp	langx/x1/adapters/go_w4/go.mod	fat
S2	langx/x1/go_w4/x1.go	c0cf5557	2197	121	916	exp	adapters/go_w4/main.go, go_w4/x1_...	fat
S2	langx/x1/go_w4/x1_test.go	f045fc3f	12575	438	4882	tst	go-test	fat
S2	langx/x1/go_w5/README.md	4ff8dad0	933	20	268	doc	none	fat
S2	langx/x1/go_w5/go.mod	5fe997b2	31	3	15	exp	langx/x1/adapters/go_w5/go.mod	fat
S2	langx/x1/go_w5/x1.go	2b7acfea	2199	118	931	exp	adapters/go_w5/main.go, go_w5/x1_...	fat
S2	langx/x1/go_w5/x1_test.go	bf62e8eb	10050	363	3743	tst	go-test	fat
S2	langx/x1/py_w1/README.md	b9ebda04	788	20	250	doc	none	fat
S2	langx/x1/py_w1/x1.py	c6dd2eb6	5134	168	1668	exp	host/conformance.py, py_w1/test_x...	fat
S2	langx/x1/py_w1/test_x1.py	8e10a41f	11680	311	3582	tst	pytest	fat
S2	langx/x1/py_w2/README.md	7f4d661d	742	20	213	doc	none	fat
S2	langx/x1/py_w2/x1.py	a7f1dac1	4641	173	1634	exp	host/conformance.py, py_w2/test_x...	fat
S2	langx/x1/py_w2/test_x1.py	5ad89499	9364	239	2936	tst	pytest	fat
S2	langx/x1/py_w3/README.md	b822bb06	618	19	188	doc	none	fat
S2	langx/x1/py_w3/x1.py	29ad1bf5	7167	233	2341	exp	host/conformance.py, py_w3/test_x...	fat
S2	langx/x1/py_w3/test_x1.py	e1444d3c	11588	303	3587	tst	pytest	fat
S2	langx/x1/py_w4/README.md	890fd52a	708	20	213	doc	none	fat
S2	langx/x1/py_w4/x1.py	310d385f	5209	183	1725	exp	host/conformance.py, py_w4/test_x...	fat
S2	langx/x1/py_w4/test_x1.py	88388841	11999	320	3647	tst	pytest	fat
S2	langx/x1/py_w5/README.md	f055e68c	1484	26	417	doc	none	fat
S2	langx/x1/py_w5/x1.py	9d73fb24	5412	188	1788	exp	host/conformance.py, py_w5/test_x...	fat
S2	langx/x1/py_w5/test_x1.py	c4301fdf	11460	308	3623	tst	pytest	fat
S2	langx/x1/rust_w1/.gitignore	e3e65ee2	15	2	5	exp	none	fat
S2	langx/x1/rust_w1/Cargo.lock	4d9c18b7	160	7	48	exp	adapters/rust_w1, rust_w1/tests	fat
S2	langx/x1/rust_w1/Cargo.toml	728a517a	126	9	48	exp	adapters/rust_w1, rust_w1/tests	fat
S2	langx/x1/rust_w1/README.md	bfe98314	933	18	272	doc	none	fat
S2	langx/x1/rust_w1/src/lib.rs	25b6c490	7622	295	2472	exp	adapters/rust_w1, rust_w1/tests	fat
S2	langx/x1/rust_w1/src/x1.h	78609fd1	836	52	277	exp	none	fat
S2	langx/x1/rust_w1/tests/conformance.rs	c18929b0	6505	198	2565	tst	cargo-test	fat
S2	langx/x1/rust_w2/.gitignore	eb5a316c	7	1	2	exp	none	fat
S2	langx/x1/rust_w2/Cargo.lock	a3d2e53f	160	7	48	exp	adapters/rust_w2, rust_w2/tests	fat
S2	langx/x1/rust_w2/Cargo.toml	c74b037a	126	9	48	exp	adapters/rust_w2, rust_w2/tests	fat
S2	langx/x1/rust_w2/README.md	a127bdb9	758	17	240	doc	none	fat
S2	langx/x1/rust_w2/src/lib.rs	a48660d4	7115	247	2230	exp	adapters/rust_w2, rust_w2/tests	fat
S2	langx/x1/rust_w2/src/x1.h	4b219330	698	45	227	exp	none	fat
S2	langx/x1/rust_w2/tests/conformance.rs	aae3ff5f	7103	221	2646	tst	cargo-test	fat
S2	langx/x1/rust_w3/.gitignore	eb5a316c	7	1	2	exp	none	fat
S2	langx/x1/rust_w3/Cargo.lock	2363b3f4	160	7	48	exp	adapters/rust_w3, rust_w3/tests	fat
S2	langx/x1/rust_w3/Cargo.toml	ec804b00	168	11	64	exp	adapters/rust_w3, rust_w3/tests	fat
S2	langx/x1/rust_w3/README.md	69236b0f	894	18	268	doc	none	fat
S2	langx/x1/rust_w3/src/lib.rs	36f6c9d4	6174	233	2005	exp	adapters/rust_w3, rust_w3/tests	fat
S2	langx/x1/rust_w3/src/x1.h	55322262	663	44	218	exp	none	fat
S2	langx/x1/rust_w3/tests/conformance.rs	e8795156	7901	278	3006	tst	cargo-test	fat
S2	langx/x1/rust_w4/.gitignore	2f7896d1	8	1	2	exp	none	fat
S2	langx/x1/rust_w4/Cargo.lock	3204b420	160	7	48	exp	adapters/rust_w4, rust_w4/tests	fat
S2	langx/x1/rust_w4/Cargo.toml	449827b6	152	10	60	exp	adapters/rust_w4, rust_w4/tests	fat
S2	langx/x1/rust_w4/README.md	e5122cf4	713	17	196	doc	none	fat
S2	langx/x1/rust_w4/src/lib.rs	c9f59d60	6936	273	2225	exp	adapters/rust_w4, rust_w4/tests	fat
S2	langx/x1/rust_w4/src/x1.h	47517984	1954	73	564	exp	none	fat
S2	langx/x1/rust_w4/tests/conformance.rs	f2202f10	15284	485	4743	tst	cargo-test	fat
S2	langx/x1/rust_w5/.gitignore	eb5a316c	7	1	2	exp	none	fat
S2	langx/x1/rust_w5/Cargo.lock	62776ae7	160	7	48	exp	adapters/rust_w5, rust_w5/tests	fat
S2	langx/x1/rust_w5/Cargo.toml	b6f2e85e	152	10	60	exp	adapters/rust_w5, rust_w5/tests	fat
S2	langx/x1/rust_w5/README.md	7d30fd2f	1537	27	442	doc	none	fat
S2	langx/x1/rust_w5/src/lib.rs	d1a07e19	8179	283	2546	exp	adapters/rust_w5, rust_w5/tests	fat
S2	langx/x1/rust_w5/src/x1.h	357346dc	963	49	294	exp	none	fat
S2	langx/x1/rust_w5/tests/conformance.rs	4d73f5fd	6167	231	2272	tst	cargo-test	fat
S2	langx/x1/host/README.md	e5c0c5bd	4401	44	1280	doc	none	fat
S2	langx/x1/host/RESULTS.md	039f9d95	6249	74	2245	doc	none	fat
S2	langx/x1/host/conformance.py	3e4604f9	21232	513	6303	tst	manual CLI harness	fat
S2	langx/x1/host/results.json	25a0debf	9909	496	3915	dat	conformance.py output	fat
S2	langx/x1/host/adapters/go_w1/go.mod	1f4fc8e6	118	7	48	exp	conformance.py	fat
S2	langx/x1/host/adapters/go_w1/main.go	5b2b8b36	3856	164	1437	exp	conformance.py	fat
S2	langx/x1/host/adapters/go_w2/go.mod	75b39c77	118	7	48	exp	conformance.py	fat
S2	langx/x1/host/adapters/go_w2/main.go	6270efee	3856	164	1437	exp	conformance.py	fat
S2	langx/x1/host/adapters/go_w3/go.mod	946cfaf4	118	7	48	exp	conformance.py	fat
S2	langx/x1/host/adapters/go_w3/main.go	64a26490	3856	164	1437	exp	conformance.py	fat
S2	langx/x1/host/adapters/go_w4/go.mod	ce7dc927	118	7	48	exp	conformance.py	fat
S2	langx/x1/host/adapters/go_w4/main.go	9d776f43	3856	164	1437	exp	conformance.py	fat
S2	langx/x1/host/adapters/go_w5/go.mod	a56ae376	118	7	48	exp	conformance.py	fat
S2	langx/x1/host/adapters/go_w5/main.go	feb50c9f	3856	164	1437	exp	conformance.py	fat
S2	langx/x1/host/adapters/rust_w1/Cargo.lock	a9ab6521	264	14	86	exp	conformance.py	fat
S2	langx/x1/host/adapters/rust_w1/Cargo.toml	49deb8f6	266	16	90	exp	conformance.py	fat
S2	langx/x1/host/adapters/rust_w1/src/main.rs	83ffe0e5	6463	159	2049	exp	conformance.py	fat
S2	langx/x1/host/adapters/rust_w2/Cargo.lock	5f1040bc	264	14	86	exp	conformance.py	fat
S2	langx/x1/host/adapters/rust_w2/Cargo.toml	364eed80	266	16	90	exp	conformance.py	fat
S2	langx/x1/host/adapters/rust_w2/src/main.rs	44d935cb	6464	159	2049	exp	conformance.py	fat
S2	langx/x1/host/adapters/rust_w3/Cargo.lock	531e8bde	264	14	86	exp	conformance.py	fat
S2	langx/x1/host/adapters/rust_w3/Cargo.toml	b88f5307	266	16	90	exp	conformance.py	fat
S2	langx/x1/host/adapters/rust_w3/src/main.rs	44d935cb	6464	159	2049	exp	conformance.py	fat
S2	langx/x1/host/adapters/rust_w4/Cargo.lock	81154558	264	14	86	exp	conformance.py	fat
S2	langx/x1/host/adapters/rust_w4/Cargo.toml	031c6901	266	16	90	exp	conformance.py	fat
S2	langx/x1/host/adapters/rust_w4/src/main.rs	44d935cb	6464	159	2049	exp	conformance.py	fat
S2	langx/x1/host/adapters/rust_w5/Cargo.lock	ff65b500	264	14	86	exp	conformance.py	fat
S2	langx/x1/host/adapters/rust_w5/Cargo.toml	4a2f1c77	266	16	90	exp	conformance.py	fat
S2	langx/x1/host/adapters/rust_w5/src/main.rs	44d935cb	6464	159	2049	exp	conformance.py	fat
S2	langx/x1/fixtures/README.md	91481adf	4498	54	1378	doc	none	fat
S2	langx/x1/fixtures/check_fixtures.py	dfbbdf87	11701	328	3116	tst	test_gen_fixtures.py	fat
S2	langx/x1/fixtures/damage_cases.json	4865ff87	40327	1751	12165	dat	conformance.py, check_fixtures.py	fat
S2	langx/x1/fixtures/gen_fixtures.py	56ae704d	16594	479	5852	exp	check_fixtures.py, test_gen_fixtu...	fat
S2	langx/x1/fixtures/repack_cases.json	8e294439	9643	453	3354	dat	conformance.py, check_fixtures.py	fat
S2	langx/x1/fixtures/test_gen_fixtures.py	fa791c91	4972	122	1273	tst	pytest	fat
S2	langx/x1/fixtures/repack_dst.bin	630648ef	1682	SKIPPED	SKIPPED	bin	conformance.py, check_fixtures.py	fat
S2	langx/x1/fixtures/repack_src.bin	78ad4456	2216	SKIPPED	SKIPPED	bin	conformance.py, check_fixtures.py	fat
S3	visioncore/pack.py	95cf6f14	33498	780	10366	rt	pack(): cli.py::cmd_pack, x8_cita...	fat
S3	visioncore/schemas/vqa.judge-input.v2.schema.json	f158c6d0	325	1	91	rt	test_registry.py, tools/gates.py	fat
S3	visioncore/schemas/vqa.judge-output.v2.schema.json	b90dde3e	478	1	137	rt	test_registry.py, tools/gates.py	fat
S3	visioncore/schemas/vqa.pack.v2.schema.json	ffbdedf5	376	1	106	rt	test_registry.py, tools/gates.py	fat
S3	tests/test_pack_judge.py	f7806c55	2680	65	684	tst	unittest	fat
S3	tests/test_pack.py	e7d793e3	15230	367	4692	tst	unittest	fat
S3	tests/test_pack_helpers_unit.py	e0ec0152	10246	297	3093	tst	unittest	fat
S3	tests/test_pack_placebo_props.py	c308c224	10949	285	2914	tst	unittest	fat
S3	tests/test_e2_pack_budget.py	7e85cba6	2217	64	584	tst	unittest	fat
S3	tests/test_e2_pack_regressions.py	24c42c3c	7704	167	1947	tst	unittest	fat
S3	visioncore/cite.py	ad16b597	19036	460	5651	rt	cli.py::cmd_cite_check/cmd_rejudg...	refute
S3	visioncore/schemas/vqa.cite-verdict.v1.schema.json	c000f913	315	1	87	rt	test_registry.py, tools/gates.py	refute
S3	tests/test_cite.py	8d99cb61	12410	242	4034	tst	unittest	refute
S3	tests/test_cite_rules_unit.py	a5c938a3	19544	440	6152	tst	unittest	refute
S3	tests/test_e2_cite_regressions.py	207b8eee	4314	76	1272	tst	unittest	refute
S3	tests/test_x8_int_fixture.py	57fb5a71	1229	25	311	tst	unittest	refute
S3	eval/x8_citations.py	730e87aa	7112	152	2047	exp	eval/run_all.py, test_eval_x8910....	refute
S3	eval/results/X8.summary.json	e00f62fb	478	1	148	dat	G-E6 verification receipt (x8_cit...	refute
S4	vnative/__init__.py	09f0d53e	113	1	25	exp	vnative/*, tests/test_rt1_* (0 sh...	fat
S4	vnative/backend.py	76db60f0	3873	105	1007	exp	vnative/{run,dual}.py, tests/test...	fat
S4	vnative/run.py	5d8e1826	3194	63	845	exp	vnative/adapters (mode=python onl...	fat
S4	vnative/dual.py	e79dec7e	1885	46	541	exp	vnative/run.py, tests/test_{rt1_d...	fat
S4	rust/visioncore_native/.cargo/config.toml	39450bb2	240	6	76	exp	tools/build_native.py, test_rt1_n...	fat
S4	rust/visioncore_native/Cargo.toml	9c10ee9f	358	21	122	exp	tools/build_native.py, test_rt1_n...	fat
S4	rust/visioncore_native/Cargo.lock	8fba61c2	6082	232	2246	exp	tools/build_native.py, test_rt1_n...	fat
S4	rust/visioncore_native/src/lib.rs	61ea7cd2	861	27	342	exp	rust/visioncore_native/src/py.rs,...	fat
S4	rust/visioncore_native/src/py.rs	6a61ef96	3150	74	823	exp	test_rt1_native_build.py (never i...	fat
S4	rust/visioncore_native/src/isqrt.rs	1e64f464	40	1	14	exp	rust/visioncore_native/src/lib.rs...	fat
S4	rust/visioncore_native/src/par.rs	f8c24c93	38	1	13	exp	rust/visioncore_native/src/lib.rs...	fat
S4	rust/visioncore_native/src/s0.rs	37559345	37	1	14	exp	rust/visioncore_native/src/lib.rs...	fat
S4	rust/visioncore_native/src/s1.rs	c2ed9275	37	1	14	exp	rust/visioncore_native/src/lib.rs...	fat
S4	tools/build_native.py	7e27a69c	4286	92	1182	exp	CLI, test_rt1_native_build.py	fat
S4	tools/rt_host.py	e2c10c56	5101	131	1378	exp	CLI, test_rt1_host.py	fat
S4	eval/rt_bench.py	41335412	14015	311	4217	exp	CLI, test_rt1_bench.py	fat
S4	eval/results/rt1_host.json	32402eaf	3078	137	1042	dat	committed toolchain probe receipt...	fat
S4	eval/results/rt1_bench.json	61305000	111338	5106	AUSENTE	dat	committed pure-Python baseline re...	fat
S4	tests/test_rt1_backend.py	28b262a1	3266	81	750	tst	unittest	fat
S4	tests/test_rt1_dual.py	3f29723a	10468	249	2646	tst	unittest	fat
S4	tests/test_rt1_native_build.py	06390be1	10257	230	2732	tst	unittest	fat
S4	tests/test_vnative_dual_unit.py	198b782d	11188	236	2809	tst	unittest	fat
S4	tests/test_rt1_host.py	7d1097ea	2936	68	805	tst	unittest	fat
S4	tests/test_rt1_bench.py	08e8dec5	9785	198	2735	tst	unittest	fat
S4	tests/test_rt1_gate_native_scope.py	e05e14be	4512	92	1239	tst	unittest	fat
S5	vadapt/ramws.py	fc04e3a9	25244	627	6936	rt	vadapt/{rtring,x11_ramcap,xfb}.py...	refute
S5	vadapt/rtring.py	1ab4c6f1	13369	327	3498	rt	vadapt/{x11_ramcap,window_stream_...	refute
S5	vadapt/window_stream_bank.py	09d1d002	21904	543	4705	exp	multi_x11_ramcap.py (4 dataclasse...	unknown
S5	rust/vqa_ring/Cargo.toml	54e48339	302	20	108	exp	standalone Cargo manifest	fat
S5	rust/vqa_ring/Cargo.lock	f849232d	4850	189	1816	exp	rust/vqa_ring lockfile	fat
S5	rust/vqa_ring/NOTICE	a031fa5b	1122	20	314	doc	none (attribution note)	fat
S5	rust/vqa_ring/README.md	dfcf6949	5878	96	1312	doc	none (crate doc)	fat
S5	rust/vqa_ring/src/error.rs	e8e1c706	897	36	253	exp	rust/vqa_ring/src/lib.rs	fat
S5	rust/vqa_ring/src/handover.rs	8faccf06	3368	92	981	exp	rust/vqa_ring/src/lib.rs, adv_han...	fat
S5	rust/vqa_ring/src/layout.rs	0f302c17	3916	125	1185	exp	rust/vqa_ring internal + vqa_ring...	fat
S5	rust/vqa_ring/src/lib.rs	029329f8	590	19	145	exp	rust/vqa_ring crate root	fat
S5	rust/vqa_ring/src/map.rs	dd8d5ab0	26563	806	6782	exp	vqa_ring	fat
S5	rust/vqa_ring/src/notify.rs	128acbb3	1463	52	409	exp	vqa_ring	fat
S5	rust/vqa_ring/src/reader.rs	b49fdea1	10021	309	2422	exp	vqa_ring	fat
S5	rust/vqa_ring/src/tests.rs	75313dec	18970	469	5028	tst	rust/vqa_ring cfg(test)	fat
S5	rust/vqa_ring/src/writer.rs	8e8baa79	4863	153	1239	exp	vqa_ring	fat
S5	rust/vqa_ring/tests/adv_fence.rs	0a5f74f9	10074	273	2358	tst	cargo-test	fat
S5	rust/vqa_ring/tests/adv_handover.rs	25fe6750	16354	486	4304	tst	cargo-test	fat
S5	rust/vqa_ring/tools/check_reader_barrier.py	c1a9d823	3401	62	911	tst	vqa_ring::tests	fat
S5	rust/vqa_ring/tools/generate_fixtures.py	9dfb0b70	5489	123	1646	tst	python_reference.py / manual CLI	fat
S5	rust/vqa_ring/tools/python_reference.py	6b3a1ddd	4378	108	1029	tst	vqa_ring::tests	fat
S5	rust/vqa_ring/tools/run_mutants.py	8fad9cfa	5098	87	1329	tst	manual mutant runner CLI	fat
S5	rust/vqa_ring/fixtures/python_v2_receipt.json	ff3e5034	1237	18	642	dat	vqa_ring::tests (stale rtring_sha...	fat
S5	rust/vqa_ring/fixtures/conformance/absent.json	0470495a	526	1	222	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/conformance/bgrx.json	96f8002b	566	1	245	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/conformance/crc_corrupt.json	a4b4ddf7	550	1	222	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/conformance/empty.json	e958d813	468	1	198	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/conformance/gap.json	acb2dc98	836	1	349	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/conformance/lap.json	5eb12485	547	1	236	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/conformance/latest.json	dda15257	663	1	287	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/conformance/odd.json	2e709aad	520	1	220	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/conformance/one.json	9c785954	604	1	255	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/conformance/poll_torn.json	7a582cb1	540	1	219	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/conformance/repeated_poll.json	9103f226	813	1	330	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/conformance/two.json	9edc01f8	747	1	312	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/conformance/wrap.json	7589aec9	893	1	386	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/conformance/wrap3.json	56683794	950	1	384	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/python_v2/absent.json	8f387016	1961	1	742	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/python_v2/crc_corrupt.json	327116d3	2559	1	964	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/python_v2/empty.json	d6464a97	1329	1	501	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/python_v2/gap.json	6d0330f3	4646	1	1720	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/python_v2/lap.json	22d0888d	2556	1	994	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/python_v2/latest.json	9b8aaf2d	4525	1	1678	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/python_v2/odd.json	e48e7311	1955	1	740	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/python_v2/one.json	ea40315b	2038	1	774	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/python_v2/poll_torn.json	9471897f	2525	1	964	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/python_v2/repeated_poll.json	1f21d909	3969	1	1515	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/python_v2/two.json	10a194b0	2635	1	1006	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/python_v2/wrap.json	b09e7d0f	6220	1	2400	dat	vqa_ring::tests	fat
S5	rust/vqa_ring/fixtures/python_v2/wrap3.json	9863e742	11192	1	4253	dat	vqa_ring::tests	fat
S5	tests/test_rt1_ring.py	966d729f	16258	432	4431	tst	unittest suite exercising rtring....	refute
S5	eval/results/rt0/TIMINGS.json	99962bca	11071	446	4216	dat	eval/results/rt0/{verify_equivale...	unknown
S6	tools/route_code.py	a5902c92	18736	396	5326	exp	tools/gate_checks.py::route_budge...	fat
S6	tools/build_code_index.py	a5ed398e	25388	534	6764	exp	tools/route_code.py, CLI, test_ro...	fat
S6	tools/build_catalogue.py	d5777a9e	10029	241	2786	exp	CLI, tools/gates.py::g_catalogue	fat
S6	catalogue/routes.src	3629f6b2	1638	34	460	dat	tools/build_catalogue.py::build	fat
S6	catalogue/routes.tsv	ba2d25f9	1638	34	460	gen	tools/route_code.py, tools/build_...	fat
S6	catalogue/route_queries.tsv	8ab0ae96	787	20	231	dat	tools/gate_checks.py::route_budge...	fat
S6	catalogue/symbols.jsonl	294707c4	36312	171	10704	gen	tools/route_code.py, tools/gates....	fat
S6	catalogue/book_sections.tsv	e44b587b	10350	110	4154	gen	tools/route_code.py	fat
S6	tests/test_route_code_unit.py	b31370b6	27053	466	6635	tst	unittest	fat
S6	tests/test_route_q20.py	b6b3bbb7	3495	79	904	tst	unittest	fat
S6	tests/test_hb_router_heldout.py	dd14f0a0	7852	156	2147	tst	unittest	fat
S6	eval/hb_router/RESULT.md	4c879531	1955	28	797	doc	evaluation report	fat
S6	eval/hb_router/PREREG.md	f3b76cfe	2195	25	636	doc	evaluation preregistration	fat
S6	eval/hb_router/heldout/RESULT.md	f650a334	2511	28	971	doc	held-out evaluation report	fat
S6	eval/hb_router/heldout/PREREG.md	0eed75d5	791	4	248	doc	held-out evaluation preregistration	fat
S6	eval/hb_router/heldout/AUTHOR_NOTES.md	7925acca	4454	40	1444	doc	held-out authoring notes	fat
S6	vmem/__init__.py	bfe4987c	192	2	64	rt	vmem/*, eval/x{9,10}_*.py, test_v...	fat
S6	vmem/blobs.py	801646e3	4287	137	1154	rt	vmem/{store,ingest,gates,router}....	fat
S6	vmem/cli.py	6715f01a	4096	112	1125	rt	CLI, test_vmem_* (0 live runtime)	fat
S6	vmem/compact.py	23c100fd	5821	130	1623	rt	vmem/{ingest,gates,store}.py, eva...	fat
S6	vmem/gates.py	bebf34c6	6740	185	2005	rt	vmem/{cli,ingest}.py, eval/x9_vme...	fat
S6	vmem/gen.py	0214509c	5753	165	1598	rt	vmem/{store,gates,ingest}.py, eva...	fat
S6	vmem/ingest.py	a8060aaf	19958	390	5597	rt	vmem/cli.py, eval/x10_compaction.py	fat
S6	vmem/receipts.py	b59a905b	7230	193	1960	rt	vmem/{store,gates}.py	fat
S6	vmem/router.py	66cba477	18173	453	5410	rt	vmem/cli.py, eval/x9_vmem.py (62-...	fat
S6	vmem/store.py	78ce08fc	12516	263	3189	rt	vmem/{ingest,router,gates,cli}.py...	fat
S6	vmem/tiers.py	94a19628	2562	75	775	rt	vmem/{compact,gates,store}.py, ev...	fat
S6	vmem/units.py	4a7c3859	13096	320	4117	rt	vmem/*, eval/x{9,10}_*.py (26-LOC...	fat
S6	eval/x10_compaction.py	ab8a0d63	21453	399	6495	exp	eval CLI, test_x10_compaction.py	fat
S6	eval/x9_vmem.py	067effc4	9905	211	2936	exp	eval CLI, test_x9_vmem.py	fat
S6	eval/results/X10.summary.json	2cc6c163	830	1	299	gen	recorded X10 synthetic receipt	fat
S6	eval/results/X9.summary.json	1262d51c	379	1	126	gen	recorded X9 synthetic receipt	fat
S6	tests/test_vmem_compact.py	b9a35a6a	5305	128	1517	tst	unittest	fat
S6	tests/test_vmem_store_compact_unit.py	cd67085b	10672	255	3071	tst	unittest	fat
S6	vadapt/blender/__init__.py	73b5d9da	153	2	39	rt	tests/test_*blender*.py only (0 r...	fat
S6	vadapt/blender/from_render_dir.py	9aa51581	8621	204	2487	rt	vadapt/blender/__init__.py, tests...	fat
S6	vadapt/godot/__init__.py	8e301b77	174	2	54	rt	tests/test_*godot*.py only (0 run...	fat
S6	vadapt/godot/from_capture_dir.py	c237d9c7	26859	570	7102	rt	vadapt/godot/__init__.py, tests o...	fat
S6	tests/test_vadapt_blender.py	965e7e13	5813	138	1663	tst	unittest	fat
S6	tests/test_vadapt_godot.py	38f80c57	9711	226	2780	tst	unittest	fat
S6	tests/test_vadapt_capture_render_helpers.py	bf24e435	14459	376	4131	tst	unittest	fat
S6	tests/test_adv_b4_blender_dir.py	9107e150	5679	150	1433	tst	unittest (7 @expectedFailure B4 b...	fat
S6	tests/test_adv_b4_godot_resolve.py	8e6bd2d0	13035	278	3128	tst	unittest	fat
S6	tests/test_b4_godot_legit_paths.py	6be3a010	10878	276	2493	tst	unittest	fat
S6	tests/test_jq1_a3_godot_still_probe_escape.py	d012bac9	16112	383	3812	tst	unittest	fat
```
</details>
