---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-20261222-p910100-01
key: orbit-blender
target: wiki
order: P910100
---

**TL;DR:** In Blender `v5.3.1` (`6dba84d904e6d8ed72ba6c96396bd0417bf821b5`), **turntable** rotation is incremental per mouse event at `DEG2RAD(0.4) / UI_SCALE_FAC` rad/px (window size unused): first around the gimbal-blended local X axis by `-dy`, then around global Z by `reverse * dx`. **Trackball** rotation is anchored to drag start (`vod->init.quat` and `init.trackvec`), projects `(x, y)` onto a sphere/hyperbola of radius `1.1f` normalized by `min(width, height) / 2`, and left-multiplies `q1 * init.quat` with angle `(len(dvec) / (2 * 1.1f)) * pi * sensitivity` (default sensitivity `1.0f`). By default, **Shift+MMB** runs `view3d.move` (pan scaled by `2 * zfac / winx`, `2 * zfac / winy`), and the **mouse wheel** runs `view3d.zoom` with `delta = ±1`, multiplying `rv3d->dist` by `1.0 / 1.2` (in) or `1.2` (out).

## 1. Evidence table (pinned Blender `v5.3.1`, commit `6dba84d904e6d8ed72ba6c96396bd0417bf821b5`)

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| Trackball sphere radius constant | `#define V3D_OP_TRACKBALLSIZE (1.1f)` | https://raw.githubusercontent.com/blender/blender/6dba84d904e6d8ed72ba6c96396bd0417bf821b5/source/blender/editors/space_view3d/view3d_navigate.hh | 2026-12-22 | `1.1f` (dimensionless normalized radius) | primary |
| Trackball projection uses `min(width, height)` for aspect correction and switches from sphere to hyperbola at `d = radius / sqrt(2)` | `"const float t = radius / float(M_SQRT2); const float size_min = min_ff(size[0], size[1]);"` / `"r_dir[2] = (d < t) ? sqrtf(square_f(radius) - square_f(d)) : square_f(t) / d;"` (lines 715–733; actual source uses `if (d < t) ... else ...`) | https://raw.githubusercontent.com/blender/blender/6dba84d904e6d8ed72ba6c96396bd0417bf821b5/source/blender/editors/space_view3d/view3d_navigate.cc | 2026-12-22 | `t = 1.1 / sqrt(2)` (normalized radius) | primary |
| Trackball angle is linear in `len_v3(dvec)`, scaled by `view_rotate_sensitivity_trackball`, wrapped to `[-pi, pi]`, and left-multiplied onto `vod->init.quat` | `"angle = (len_v3(dvec) / (2.0f * V3D_OP_TRACKBALLSIZE)) * float(M_PI); angle *= U.view_rotate_sensitivity_trackball;"` / `"cross_v3_v3v3(axis, vod->init.trackvec, newvec); axis_angle_to_quat(q1, axis, angle); mul_qt_qtqt(vod->curr.viewquat, q1, vod->init.quat);"` | https://raw.githubusercontent.com/blender/blender/6dba84d904e6d8ed72ba6c96396bd0417bf821b5/source/blender/editors/space_view3d/view3d_navigate_view_rotate.cc | 2026-12-22 | `2.0f * 1.1f`, `M_PI` rad | primary |
| Default trackball sensitivity factor and range | `"float view_rotate_sensitivity_trackball = 1.0f;"` | https://raw.githubusercontent.com/blender/blender/6dba84d904e6d8ed72ba6c96396bd0417bf821b5/source/blender/makesdna/DNA_userdef_types.h | 2026-12-22 | `1.0f` (factor; RNA range `0.1f`–`10.0f`) | primary |
| Turntable radians per pixel divides preference by `UI_SCALE_FAC` (no window-size dependence) | `"const float sensitivity = U.view_rotate_sensitivity_turntable / UI_SCALE_FAC;"` | https://raw.githubusercontent.com/blender/blender/6dba84d904e6d8ed72ba6c96396bd0417bf821b5/source/blender/editors/space_view3d/view3d_navigate_view_rotate.cc | 2026-12-22 | none (radians per pixel) | primary |
| Default turntable sensitivity | `"float view_rotate_sensitivity_turntable = DEG2RAD(0.4);"` | https://raw.githubusercontent.com/blender/blender/6dba84d904e6d8ed72ba6c96396bd0417bf821b5/source/blender/makesdna/DNA_userdef_types.h | 2026-12-22 | `DEG2RAD(0.4)` rad/pixel (RNA range `0.001`–`15.0` deg) | primary |
| Turntable applies pitch around blended `xaxis` using `-(y - prev_y)`, then orbital yaw around global `'Z'` using `reverse * (x - prev_x)` | `"axis_angle_to_quat(quat_local_x, xaxis, sensitivity * -(event_xy[1] - vod->prev.event_xy[1])); mul_qt_qtqt(quat_local_x, vod->curr.viewquat, quat_local_x);"` / `"axis_angle_to_quat_single(quat_global_z, 'Z', sensitivity * vod->reverse * (event_xy[0] - vod->prev.event_xy[0])); mul_qt_qtqt(vod->curr.viewquat, quat_local_x, quat_global_z);"` | https://raw.githubusercontent.com/blender/blender/6dba84d904e6d8ed72ba6c96396bd0417bf821b5/source/blender/editors/space_view3d/view3d_navigate_view_rotate.cc | 2026-12-22 | none (incremental rad) | primary |
| Turntable flips horizontal sign when `rv3d->persmat[2][1] < 0.0f` or camera has `RV3D_FLIP_X` | `"this->reverse = 1.0f; if (rv3d->persmat[2][1] < 0.0f) { this->reverse = -1.0f; }"` / `"if (rv3d->persp == RV3D_CAMOB && (rv3d->rflag & RV3D_FLIP_X) != 0) { this->reverse *= -1.0f; }"` | https://raw.githubusercontent.com/blender/blender/6dba84d904e6d8ed72ba6c96396bd0417bf821b5/source/blender/editors/space_view3d/view3d_navigate.cc | 2026-12-22 | `±1.0f` (sign multiplier) | primary |
| Default keymap: MMB rotates, Shift+MMB pans (swapped if `params.use_v3d_mmb_pan` is true); wheel in/out zoom with `delta = ±1` | `"(\"view3d.rotate\", {\"type\": 'MIDDLEMOUSE', \"value\": 'PRESS'}, None), (\"view3d.move\", {\"type\": 'MIDDLEMOUSE', \"value\": 'PRESS', \"shift\": True}, None),"` / `"('WHEELINMOUSE', 1, {}), ('WHEELOUTMOUSE', -1, {}),"` | https://raw.githubusercontent.com/blender/blender/6dba84d904e6d8ed72ba6c96396bd0417bf821b5/scripts/presets/keyconfig/keymap_data/blender_default.py | 2026-12-22 | `delta = 1` / `-1` (steps) | primary |
| Wheel zoom step multiplier in `view_zoom_apply_step` | `"if (delta < 0) { const float step = 1.2f;"` / `"else { const float step = 1.0f / 1.2f;"` | https://raw.githubusercontent.com/blender/blender/6dba84d904e6d8ed72ba6c96396bd0417bf821b5/source/blender/editors/space_view3d/view3d_navigate_view_zoom.cc | 2026-12-22 | `1.2f` (out), `1.0f / 1.2f` (in) | primary |
| Wheel zoom applies `step` multiplicatively to view distance `rv3d->dist` | `"const float dist_new = rv3d->dist * dfac;"` | https://raw.githubusercontent.com/blender/blender/6dba84d904e6d8ed72ba6c96396bd0417bf821b5/source/blender/editors/space_view3d/view3d_navigate_view_zoom.cc | 2026-12-22 | none (multiplicative factor) | primary |
| Pan (`view3d.move`) converts pixel delta to world delta via `ED_view3d_win_to_delta` using `region->winx`, `region->winy`, and `zfac` | `"dx = 2.0f * xy_delta[0] * zfac / region->winx; dy = 2.0f * xy_delta[1] * zfac / region->winy;"` | https://raw.githubusercontent.com/blender/blender/6dba84d904e6d8ed72ba6c96396bd0417bf821b5/source/blender/editors/space_view3d/view3d_project.cc | 2026-12-22 | `2.0f` (NDC span per axis) | primary |

*Note on row 2 quote formatting:* In `view3d_navigate.cc:726-733`, the sphere/hyperbola branch is written as an `if (d < t) { ... } else { ... }` block; exact lines are `r_dir[2] = sqrtf(square_f(radius) - square_f(d));` and `r_dir[2] = square_f(t) / d;`.

## 2. What the sources disagree about

No disagreement was found among the pinned Blender `v5.3.1` source files read here. Note one internal naming nuance: `DNA_userdef_types.h:1259` says turntable sensitivity is "Scaled with DPI" while `view3d_navigate_view_rotate.cc:214` specifically divides by `UI_SCALE_FAC`; also `view3d_navigate_view_rotate.cc:195-197` comments that trackball uses `len_v3(dvec)` instead of the actual angle between vectors so rotation is linear in drag distance, which means the cursor does not stay pinned to the sphere surface at large drags.

## 3. What I looked for and did not find

- Old C user-preference default files returned HTTP 404 at commit `6dba84d904e6d8ed72ba6c96396bd0417bf821b5` (defaults now live as C++ member initializers in `DNA_userdef_types.h`):
  - `https://raw.githubusercontent.com/blender/blender/6dba84d904e6d8ed72ba6c96396bd0417bf821b5/source/blender/makesdna/intern/DNA_userdef_defaults.h` (404)
  - `https://raw.githubusercontent.com/blender/blender/6dba84d904e6d8ed72ba6c96396bd0417bf821b5/release/datafiles/userdef/userdef_default.c` (404)
  - `https://raw.githubusercontent.com/blender/blender/6dba84d904e6d8ed72ba6c96396bd0417bf821b5/release/datafiles/userdef/userdef_default.cc` (404)
  - `https://raw.githubusercontent.com/blender/blender/6dba84d904e6d8ed72ba6c96396bd0417bf821b5/source/blender/blenkernel/intern/userdef_default.cc` (404)
- I did not expand `ED_view3d_win_to_delta`'s caller `view_zoom_to_window_xy_camera` or the exact value of `UI_SCALE_FAC` (which depends on runtime display DPI / UI scale).
