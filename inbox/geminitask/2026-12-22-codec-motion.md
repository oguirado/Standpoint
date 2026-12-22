---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: gt-20261222-2111-p910900
key: codec-motion
target: wiki
order: P910900
---

**TL;DR:** x264 and x265 both default to hexagon search (`hex`) with sub-pixel refinement and SATD scoring (`subme` default 7 in x264, 2 in x265), while FFmpeg's `mestimate` filter defaults to exhaustive search (`esa`) using integer-pixel SAD only (`ff_me_cmp_sad`). To distinguish a moved block from a new one, x264 compares inter cost directly against intra SATD (`I_16x16`, `I_8x8`, `I_4x4`, `I_PCM`); FFmpeg's `mestimate` performs no intra classification. No primary source gave an isolated ME-only millisecond figure for 1920 x 1080 frames; one secondary benchmark reports full-encode x264 speed of 4.68 to ~4.75 fps per core (WebAssembly) and 7.85 fps single-threaded (native) at 1080p.

## 1. Evidence table

| claim | literal quote, two lines at most | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| x264 default ME method is `hex`, range is 16, and `subme` is 7 | `"param->analyse.i_me_method = X264_ME_HEX;"` / `"param->analyse.i_me_range = 16; param->analyse.i_subpel_refine = 7;"` | https://raw.githubusercontent.com/mirror/x264/master/common/base.c | 2026-12-22 | `i_me_range` = 16 px; `i_subpel_refine` = 7 | primary |
| x264 CLI `--me` lists five integer-pel methods: `dia`, `hex`, `umh`, `esa`, `tesa` | `"- dia: diamond search, radius 1 (fast)"` / `"- tesa: hadamard exhaustive search (slow)"` | https://raw.githubusercontent.com/mirror/x264/master/x264.c | 2026-12-22 | radius 1 px (`dia`), 5 methods | primary |
| x264 `--subme` moves from SAD (1) to SATD (2) to RD mode decision (6–7) | `"- 1: SAD mode decision, one qpel iteration"` / `"- 2: SATD mode decision"` | https://raw.githubusercontent.com/mirror/x264/master/x264.c | 2026-12-22 | `subme` 1 (SAD, 1 qpel iter), 2 (SATD), 6–7 (RD) | primary |
| x264 diamond search uses radius 1 and hexagon search uses radius 2 | `"/* diamond search, radius 1 */"` / `"/* hexagon search, radius 2 */"` | https://raw.githubusercontent.com/mirror/x264/master/encoder/me.c | 2026-12-22 | radius 1 (`dia`), radius 2 (`hex`) | primary |
| x264 sub-pixel table splits `refine_*` (winner only) from `me_*` (all candidates) and notes SATD offsets qpel-RD cost | `"subpel_iters[i_subpel_refine] = { refine_hpel, refine_qpel, me_hpel, me_qpel }"` / `"any amount of satd search makes up its time by reducing the number of qpel-rd iterations."` | https://raw.githubusercontent.com/mirror/x264/master/encoder/me.c | 2026-12-22 | `subme` 0–11; 4 counters per level | primary |
| x264 compares inter cost against intra SATD (`I_16x16`, `I_8x8`, `I_4x4`, `I_PCM`) to pick moved vs. new block | `"COPY2_IF_LT( i_cost, analysis.i_satd_i16x16, i_type, I_16x16 );"` / `"COPY2_IF_LT( i_cost, analysis.i_satd_pcm, i_type, I_PCM );"` | https://raw.githubusercontent.com/mirror/x264/master/encoder/analyse.c | 2026-12-22 | 4 intra fallback modes | primary |
| x265 `--me` defaults to `hex` (1) and adds `star` and `sea`; `full` is described as an order of magnitude slower | `"exhaustive search; an order of magnitude slower than all other searches but not much better than umh or star."` / `"1. hex **(default)**"` | https://raw.githubusercontent.com/videolan/x265/master/doc/reST/cli.rst | 2026-12-22 | 6 methods (0–5); `full` ~10x slower | primary |
| x265 `--subme` defaults to 2 (HPEL SATD enabled) and adds chroma residual above 2 | `"Amount of subpel refinement to perform. The higher the number the more subpel iterations and steps are performed. Default 2"` / `"At --subme values larger than 2, chroma residual cost is included in all subpel refinement steps"` | https://raw.githubusercontent.com/videolan/x265/master/doc/reST/cli.rst | 2026-12-22 | default 2; range 0–7; chroma at `> 2` | primary |
| x265 default `--merange` is 57, derived from CTU size 64 minus margins | `"Motion search range. Default 57"` / `"default CTU size (64) minus the luma interpolation half-length (4) minus maximum subpel distance (2) minus one extra pixel"` | https://raw.githubusercontent.com/videolan/x265/master/doc/reST/cli.rst | 2026-12-22 | 57 px (64 − 4 − 2 − 1) | primary |
| FFmpeg `mestimate` defaults to `esa` with `mb_size` 16 and `search_param` 7 (9 methods total) | `"{ \"method\", \"motion estimation method\", OFFSET(method), AV_OPT_TYPE_INT, {.i64 = AV_ME_METHOD_ESA}, AV_ME_METHOD_ESA, AV_ME_METHOD_UMH"` / `"{ \"mb_size\", \"macroblock size\", OFFSET(mb_size), AV_OPT_TYPE_INT, {.i64 = 16}, 8, INT_MAX"` | https://raw.githubusercontent.com/FFmpeg/FFmpeg/master/libavfilter/vf_mestimate.c | 2026-12-22 | `mb_size` 16 px; `search_param` 7 px; 9 methods | primary |
| FFmpeg `mestimate` computes cost solely with integer-pixel SAD (`ff_me_cmp_sad`) | `"me_ctx->get_cost = &ff_me_cmp_sad;"` / `"sad += FFABS(data_ref[x_mv + i + j * linesize_ref] - data_cur[x_mb + i + j * linesize_cur]);"` | https://raw.githubusercontent.com/FFmpeg/FFmpeg/master/libavfilter/motion_estimation.c | 2026-12-22 | none | primary |
| Published 1080p full-encode x264 throughput (not ME-only) | `"4.68 → ~4.75 fps per core at 1080p); the longer lookahead raises memory to ~400 MB per 1080p encoder"` / `"The single-thread WebAssembly build runs at 54% of native x264 with the same settings (4.25 vs. 7.85 fps on park)."` | https://raw.githubusercontent.com/x1xhlol/pare/main/research/RESEARCH.md | 2026-12-22 | 4.68–4.75 fps/core (1080p Wasm); 7.85 fps (native 1-thread); ~400 MB RAM | secondary |

## 2. What the sources disagree about

- **Default search algorithm:** x264 and x265 both default to `hex`, whereas FFmpeg's `mestimate` filter defaults to `esa` (exhaustive search).
- **Default search range:** x264 defaults `i_me_range` to 16, x265 defaults `--merange` to 57 (CTU 64 minus margins), and FFmpeg `mestimate` defaults `search_param` to 7.
- **Cost metric and precision:** x264 and x265 pair integer search with half-/quarter-pixel refinement, SATD (enabled at `subme >= 2`), and RD mode decisions; FFmpeg's `mestimate` runs integer-pixel SAD only.
- **Moved vs. new block:** x264 compares inter cost against intra SATD (`I_16x16`, `I_8x8`, `I_4x4`, `I_PCM`), whereas FFmpeg's `mestimate` exports motion vectors with no intra/new-block decision.

## 3. What I looked for and did not find

- **Isolated ME-only runtime (ms per 1920 x 1080 frame)** for x264, x265, and FFmpeg `mestimate` on identical hardware:
  - `https://raw.githubusercontent.com/mirror/x264/master/encoder/me.c` — no timing figures.
  - `https://raw.githubusercontent.com/videolan/x265/master/doc/reST/cli.rst` — gives only a qualitative note ("an order of magnitude slower") for `full`, no 1080p ms figure.
  - `https://raw.githubusercontent.com/FFmpeg/FFmpeg/master/doc/filters.texi` — describes `mestimate` options without runtime numbers.
  - `https://raw.githubusercontent.com/x1xhlol/pare/main/research/RESEARCH.md` — reports full-encode fps at 1080p, not isolated ME time.
- **Sub-pixel refinement, SATD cost, or intra/new-block detection in FFmpeg `mestimate`:**
  - `https://raw.githubusercontent.com/FFmpeg/FFmpeg/master/libavfilter/vf_mestimate.c` — zero matches for `intra`, `scene`, `subpel`, `qpel`, `hpel`, or `satd`.
  - `https://raw.githubusercontent.com/FFmpeg/FFmpeg/master/libavfilter/motion_estimation.c` — zero matches for `intra`, `scene`, `subpel`, `qpel`, `hpel`, or `satd`; only `ff_me_cmp_sad` is wired.
