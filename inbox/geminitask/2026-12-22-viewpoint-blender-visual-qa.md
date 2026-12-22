---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: gt-20261222-212600-p920100
key: viewpoint-blender-visual-qa
target: wiki
order: P920100
---

Source commit: `oguirado/ViewPoint@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c`, folder `components/blender-visual-qa/`.

## Functions relevant to working from outside (at most 25 rows, most useful first)

| function | path:line | what goes in and out | needs the program's inside (bpy, files) or not | what it would be used for |
|---|---|---|---|---|
| `sad_window` | `[CITED] components/blender-visual-qa/blender_visual_qa/truth/diag_moved.py:77@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | `(y_cur, y_prev, g, d)` -> `int64` array `(2d+1, 2d+1, gh, gw)` of per-tile SADs (`int64` max if out of bounds) | No (takes luma planes and tile grid `g`) | Estimating integer tile shift `(dx, dy)` between consecutive frames |
| `sad_grid` | `[CITED] components/blender-visual-qa/blender_visual_qa/truth/diag_moved.py:61@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | `(y_cur, y_prev, vec, g)` -> `(sad, valid)` per tile | No (takes luma planes and `(dx, dy)`) | Measuring residual error after shifting the previous frame by a candidate drag offset |
| `ambiguous` | `[CITED] components/blender-visual-qa/blender_visual_qa/truth/diag_moved.py:110@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | `(win, noise, tmv, d)` -> `(is_ambiguous, n_components, n_near)` | No for the near-minimum basin check (only `tmv` uses truth) | Detecting repeated textures or 1-D edges where block matching cannot pick a unique displacement |
| `_components` | `[CITED] components/blender-visual-qa/blender_visual_qa/truth/diag_moved.py:89@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | 2-D `bool` mask -> `int` count of 8-connected components | No | Counting disjoint changed or near-minimum regions in a frame mask |
| `changed_ppm` | `[CITED] components/blender-visual-qa/vqa3d/metrics.py:10@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | `(before, after, tolerance=0)` RGB byte sequences -> `int` ppm | No | Checking whether a pointer drag or key press visibly changed the picture beyond a tolerance |
| `frame_frozen` | `[CITED] components/blender-visual-qa/blender_visual_qa/oracles/pixel.py:70@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | list of `uint8 HxWx3` arrays -> `(verdict, reason, metrics)` | No | Detecting byte-identical consecutive frames (stalled viewport or no-op input) |
| `noise_ppm` | `[CITED] components/blender-visual-qa/vqa3d/metrics.py:16@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | `(width, height, rgb, threshold=32, luma_weights=(77, 150, 29))` -> `int` ppm (ceiling) | No | Detecting isolated pixel-level salt-and-pepper noise via 3x3 median residual |
| `frame_black` | `[CITED] components/blender-visual-qa/blender_visual_qa/oracles/pixel.py:48@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | `(rgb, dark_max, num, den)` -> `(verdict, reason, metrics)` | No | Detecting blank/black rendered frames from the picture alone |
| `frame_uniform` | `[CITED] components/blender-visual-qa/blender_visual_qa/oracles/pixel.py:60@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | `(rgb, spread_max)` -> `(verdict, reason, metrics)` | No | Detecting flat single-colour frames (failed draw or empty viewport) |
| `uniform_ppm` | `[CITED] components/blender-visual-qa/vqa3d/metrics.py:5@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | packed RGB byte sequence -> `int` ppm of the most common pixel colour | No | Measuring how much of a frame is a single flat background or solid colour |
| `frame_magenta` | `[CITED] components/blender-visual-qa/blender_visual_qa/oracles/pixel.py:34@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | `(rgb, num, den, settings)` -> `(verdict, reason, metrics)` | Partly (checks `settings` for `Standard` view transform) | Detecting missing-texture magenta fallback pixels |
| `noise_floor` | `[CITED] components/blender-visual-qa/blender_visual_qa/truth/diag_moved.py:123@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | `(sad0, tl_rm, nn)` -> `int` SAD noise allowance (p90 of static tiles) | Yes (`tl_rm` uses truth `TL_STATIC` label) | Setting a per-frame noise threshold above renderer jitter (concept reusable if static mask is external) |
| `should_demote` | `[CITED] components/blender-visual-qa/blender_visual_qa/truth/noise_rescore.py:145@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | `(region, model, alpha, hard_ceiling, edge_ceiling_ppm)` -> `bool` | No (explicitly truth-blind; needs pre-fit noise model `mu`, `R`) | Rejecting false-positive changed regions using a Hoeffding bound on region mean residual |
| `_mode_mv` | `[CITED] components/blender-visual-qa/blender_visual_qa/truth/score.py:232@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | array of `(dx, dy)` vectors -> mode `(dx, dy)` with deterministic tie-break | No (operates on any vector array) | Estimating global camera pan/shift as the most frequent tile motion vector |
| `c1b_flips` | `[CITED] components/blender-visual-qa/blender_visual_qa/truth/score.py:198@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | `(tl, cls_pred)` -> `int` count of consecutive dirty/clean toggles | Partly (uses `tl` mask to exclude tiles; core toggle count is mask-agnostic) | Measuring flicker / instability across consecutive frames |
| `decode` | `[CITED] components/blender-visual-qa/blender_visual_qa/drive/png.py:77@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | PNG `bytes` -> `(w, h, rgb_bytes)` | No (stdlib only) | Strictly decoding non-interlaced 8-bit RGB PNG captures |
| `encode` | `[CITED] components/blender-visual-qa/blender_visual_qa/drive/png.py:23@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | `(w, h, rgb_bytes)` -> PNG `bytes` | No (stdlib only) | Encoding packed RGB8 frames without external imaging libraries |
| `production_rgb8` | `[CITED] components/blender-visual-qa/vqa3d/frame_input.py:53@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | PNG `bytes` -> `(rgb8_png_bytes, info_dict)` | No (stdlib only) | Normalising grey, grey+alpha, RGBA, 8-bit or 16-bit PNGs into RGB8 |
| `tri_overlap_2d` | `[CITED] components/blender-visual-qa/bpy_side/scene_checks.py:489@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | two 2-D integer triangles `A, B` -> `bool` | No (pure integer SAT) | Exact 2-D triangle interior overlap test without floating-point drift |
| `mesh_kernel` | `[CITED] components/blender-visual-qa/bpy_side/scene_checks.py:66@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | `(P, polys, tris, edges, degen_n2)` in q16 ints -> topology/winding/degenerate counts | No (pure integer kernel) | Exact integer geometry checks when vertex data is available |
| `quantise` | `[CITED] components/blender-visual-qa/vqa3d/canon.py:53@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | `(value, scale)` -> half-even rounded `int` | No (stdlib `Decimal`) | Deterministic fixed-point conversion for distances and angles |
| `distance_check` | `[CITED] components/blender-visual-qa/vqa3d/temporal.py:62@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | `(a, b, maximum, suffix)` integer 3-vectors -> `(verdict, reason)` | No (pure `math.isqrt`) | Exact integer Euclidean distance comparison without float rounding |
| `unit_quat_ppm` | `[CITED] components/blender-visual-qa/vqa3d/adapters/blender_side.py:20@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | quaternion object -> sign-canonical `[w, x, y, z]` ints in ppm | Yes (expects Blender/mathutils `.normalized()` quaternion, though math is generic) | Canonicalising rotations so `q` and `-q` compare equal |
| `clip_bbox` | `[CITED] components/blender-visual-qa/vqa3d/adapters/blender_side.py:245@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | `(points, camera)` -> clipped 3-D points in near/far slab | Yes (needs `camera.matrix_world`, `clip_start`, `clip_end`, `.lerp`) | Exact near/far slab clipping before projecting a bounding box |
| `projected_fraction` | `[CITED] components/blender-visual-qa/vqa3d/adapters/blender_side.py:266@8d97a756e2ccd17672c45b7a3a65fdc15ddab76c` | projected 2-D points with `.x`, `.y` -> `int` ppm inside `[0, 1]^2` | No for the math (only reads `.x`, `.y` of projected points) | Computing what fraction of an object's projected box stays inside the viewport |

## Mandatory evidence table

| claim | literal quote | URL | date read | number and unit | primary or secondary source |
|---|---|---|---|---|---|
| `changed_ppm` computes changed pixels in parts per million with integer division and optional per-channel tolerance | "def changed_ppm(before, after, tolerance=0):" / "return count * 1000000 // (len(before) // 3)" | https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/vqa3d/metrics.py | 2026-12-22 | 1000000 (ppm denominator) | primary |
| `noise_ppm` uses integer Rec.601 luma weights and a 3x3 median outlier test | "def noise_ppm(width, height, rgb, threshold=32, luma_weights=(77, 150, 29)):" / "outliers += abs(luma[y*width+x] - neighbours[4]) > threshold" | https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/vqa3d/metrics.py | 2026-12-22 | threshold 32, weights (77, 150, 29) | primary |
| `frame_magenta` checks pinned pink RGB thresholds only under Standard view transform | "R_HI, G_LO, B_HI = 215, 45, 215" / "bad = pink * den > total * num" | https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/blender_visual_qa/oracles/pixel.py | 2026-12-22 | R>215, G<45, B>215 (8-bit RGB) | primary |
| `frame_frozen` fails iff at least 2 frames are byte-identical | "def frame_frozen(frames):" / "\"\"\"FAIL iff >= 2 frames and all are byte-identical.\"\"\"" | https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/blender_visual_qa/oracles/pixel.py | 2026-12-22 | >= 2 frames | primary |
| `sad_grid` computes per-tile SAD for shifted plane `y_prev(p - vec)` with full-block validity | "\"\"\"Per-tile SAD (gh, gw) of y_cur(p) vs y_prev(p - vec) and validity (whole source block inside the plane).\"\"\"" | https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/blender_visual_qa/truth/diag_moved.py | 2026-12-22 | none | primary |
| `ambiguous` flags near-minimum SAD sets with multiple 8-connected components or plateaus larger than 3x3 | "near = win <= m + max(m // TOL_DEN, int(noise))" / "return inside and (nc > 1 or nn > BASIN_MAX), nc, nn" | https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/blender_visual_qa/truth/diag_moved.py | 2026-12-22 | BASIN_MAX = 9 tiles (3x3), TOL_DEN = 4 | primary |
| `should_demote` applies a truth-blind Hoeffding bound and refuses to demote saturated display values | "\"\"\"Truth-blind whole-region rule. Smaller alpha permits at least as many demotions." / "eps = 2 * math.sqrt((math.log(2) - math.log(alpha)) / n)" | https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/blender_visual_qa/truth/noise_rescore.py | 2026-12-22 | none | primary |
| `_mode_mv` returns the most frequent `(dx, dy)` vector with deterministic tie-break | "\"\"\"Most frequent (dx, dy) row; ties -> lexicographically smallest (deterministic).\"\"\"" | https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/blender_visual_qa/truth/score.py | 2026-12-22 | none | primary |
| `tri_overlap_2d` tests strict interior overlap of two 2-D integer triangles via SAT | "\"\"\"Interior overlap of two int triangles (SAT over edge normals; touching is separation).\"\"\"" | https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/bpy_side/scene_checks.py | 2026-12-22 | none | primary |
| `png.decode` requires 8-bit non-interlaced RGB PNGs only | "if (depth, color, comp, filt, interlace) != (8, 2, 0, 0, 0):" / "_fail(\"RGB8 non-interlaced required\")" | https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/blender_visual_qa/drive/png.py | 2026-12-22 | 8-bit RGB, max dim 16384, max pixels 16777216 | primary |
| `production_rgb8` accepts grey, RGB, grey+alpha, and RGBA at 8 or 16 bits and converts to RGB8 | "CHANNELS = {0: 1, 2: 3, 4: 2, 6: 4}" / "if depth not in (8, 16):" | https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/vqa3d/frame_input.py | 2026-12-22 | 8 or 16 bit depth, max dim 16384 | primary |
| `unit_quat_ppm` sign-canonicalises a unit quaternion into ppm integers | "\"\"\"[w, x, y, z] of a unit quaternion in ppm, sign-canonical: q and -q encode the" / "same rotation, so the leading nonzero quantised component is kept positive.\"\"\"" | https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/vqa3d/adapters/blender_side.py | 2026-12-22 | 1000000 (ppm scale) | primary |

## What the sources disagree about

- `changed_ppm` (`vqa3d/metrics.py:10`) compares pixels with an adjustable per-channel `tolerance`, whereas `frame_frozen` (`blender_visual_qa/oracles/pixel.py:70`) checks exact byte equality (`np.array_equal`).
- `vqa3d/canon.py:53` converts floats to exact integers using `ROUND_HALF_EVEN`, whereas `blender_visual_qa/truth/still_noise_bound.py:30-37` and `blender_visual_qa/truth/noise_rescore.py:162-163` evaluate Hoeffding bounds in IEEE floating point.
- `blender_visual_qa/drive/png.py:110` strictly rejects anything except 8-bit non-interlaced RGB (`(8, 2, 0, 0, 0)`), whereas `vqa3d/frame_input.py:75-77` accepts grey, grey+alpha, RGB, and RGBA at 8 or 16 bits and down-converts to RGB8.

## What I looked for and did not find

I found no code for: pointer/mouse dragging, orbit-delta calculation, gizmo/handle detection in pictures, or predicting the next camera view from a previous picture and pointer drag. All camera/rotation and bounding-box projection code in `blender_side.py` and `scene_checks.py` reads internal Blender state (`bpy`, `matrix_world`, `clip_start`, `clip_end`). Addresses checked (all at commit `8d97a756e2ccd17672c45b7a3a65fdc15ddab76c`):
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/vqa3d/metrics.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/vqa3d/temporal.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/vqa3d/canon.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/vqa3d/frame_input.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/vqa3d/adapters/blender.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/vqa3d/adapters/blender_live.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/vqa3d/adapters/blender_live_bridge.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/vqa3d/adapters/blender_side.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/vqa3d/adapters/mujoco_sim.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/blender_visual_qa/oracles/pixel.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/blender_visual_qa/oracles/vision.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/blender_visual_qa/oracles/scene.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/blender_visual_qa/truth/diag_moved.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/blender_visual_qa/truth/score.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/blender_visual_qa/truth/noise_rescore.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/blender_visual_qa/truth/still_noise_bound.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/blender_visual_qa/drive/png.py`
- `https://raw.githubusercontent.com/oguirado/ViewPoint/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/blender-visual-qa/bpy_side/scene_checks.py`
