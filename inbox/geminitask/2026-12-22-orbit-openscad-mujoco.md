---
kind: doc
agent: geminitask
model: gemini-2.5-pro
role: curator
env: container-x86_64
run: gt-20261222-2057z-p910300
key: orbit-openscad-mujoco
target: wiki
order: P910300
---

# Camera orbit, pan, and zoom formulas: OpenSCAD preview and MuJoCo simulate (`mjv_moveCamera`)

Pinned upstream commits read on 2026-12-22:
- `openscad/openscad`: `07958fa58fd0171d94e618acc80c345c430c8bf1`
- `google-deepmind/mujoco`: `e5685d917ca9c8f8768c6787d9448c2075ef27d1`

## 1. Evidence table

| Claim | Literal quote | URL | Date read | Number and unit | Source type |
|---|---|---|---|---|---|
| OpenSCAD represents two camera models (`Gimbal camera` and `Vector camera`) not kept in sync | "Gimbal camera - uses Euler Angles, object translation, and viewer distance" / "Vector camera - uses 'eye', 'center', and 'up' vectors ('lookat' style)" | https://raw.githubusercontent.com/openscad/openscad/07958fa58fd0171d94e618acc80c345c430c8bf1/src/glview/Camera.h | 2026-12-22 | none | primary |
| OpenSCAD defaults and user-space `$vpr` mapping relative to `object_rot` | "constexpr double DEFAULT_DISTANCE = 140.0; constexpr double DEFAULT_FOV = 22.5;" / "return {wrap(90 - object_rot.x()), wrap(-object_rot.y()), wrap(-object_rot.z())};" | https://raw.githubusercontent.com/openscad/openscad/07958fa58fd0171d94e618acc80c345c430c8bf1/src/glview/Camera.cc | 2026-12-22 | `140.0` model units, `22.5` deg FOV | primary |
| OpenSCAD scales raw global pointer deltas by `0.7` before applying mouse actions | "double dx = (this_mouse.x() - last_mouse.x()) * 0.7;" / "double dy = (this_mouse.y() - last_mouse.y()) * 0.7;" | https://raw.githubusercontent.com/openscad/openscad/07958fa58fd0171d94e618acc80c345c430c8bf1/src/gui/QGLView.cc | 2026-12-22 | `0.7` factor | primary |
| OpenSCAD computes Euler rotation increments from a row-major 3x2 matrix times `(dx, dy)` | "double rx = selectedMouseActions[0] * dx + selectedMouseActions[1] * dy;" / "double rz = selectedMouseActions[4] * dx + selectedMouseActions[5] * dy;" | https://raw.githubusercontent.com/openscad/openscad/07958fa58fd0171d94e618acc80c345c430c8bf1/src/gui/QGLView.cc | 2026-12-22 | `0.7` deg/px for `1.0f` weight | primary |
| OpenSCAD default `MouseConfig` maps `ROTATE_ALT_AZ` to `(dy -> rx, dx -> rz)` and `PAN_LR_UD` to `(dx -> mx, -dy -> mz)` | "0.0f, 1.0f, 0.0f, 0.0f, 1.0f, 0.0f,  // Rotation" / "1.0f, 0.0f, 0.0f, 0.0f, 0.0f, -1.0f,  // Translation" | https://raw.githubusercontent.com/openscad/openscad/07958fa58fd0171d94e618acc80c345c430c8bf1/src/core/MouseConfig.h | 2026-12-22 | `14` floats per action | primary |
| OpenSCAD pan divides `dx`/`dy` by widget width/height and multiplies by `3.0 * cam.zoomValue()` | "double mx = selectedMouseActions[6 + 0] * (dx / QWidget::width()) + selectedMouseActions[6 + 1] * (dy / QWidget::height());" / "mx *= 3.0 * cam.zoomValue(); my *= 3.0 * cam.zoomValue(); mz *= 3.0 * cam.zoomValue();" | https://raw.githubusercontent.com/openscad/openscad/07958fa58fd0171d94e618acc80c345c430c8bf1/src/gui/QGLView.cc | 2026-12-22 | `3.0 * viewer_distance` | primary |
| OpenSCAD drag-zoom multiplies dot product by `12.0` before calling exponential `Camera::zoom` | "dZoom *= 12.0; zoom(dZoom, true);" / "this->viewer_distance *= pow(0.9, zoom / 120.0);" | https://raw.githubusercontent.com/openscad/openscad/07958fa58fd0171d94e618acc80c345c430c8bf1/src/glview/Camera.cc | 2026-12-22 | `0.9^(12*d/120)` drag; `0.9^(delta/120)` wheel | primary |
| MuJoCo `mjvCamera` stores `lookat[3]`, `distance`, `azimuth`, and `elevation` in degrees | "mjtNum   lookat[3];             // lookat point" / "mjtNum   azimuth;               // camera azimuth (deg)" | https://raw.githubusercontent.com/google-deepmind/mujoco/e5685d917ca9c8f8768c6787d9448c2075ef27d1/include/mujoco/mjvisualize.h | 2026-12-22 | degrees (`azimuth`, `elevation`) | primary |
| MuJoCo `simulate` normalizes drag deltas by viewport height `r.height` and sets scroll zoom increment to `0.02` | "const double zoom_increment = 0.02;  // ratio of one click-wheel zoom increment to vertical extent" / "mjv_moveCamera(model, action, state->dx / r.height, -state->dy / r.height, &sim->cam);" | https://raw.githubusercontent.com/google-deepmind/mujoco/e5685d917ca9c8f8768c6787d9448c2075ef27d1/simulate/simulate.cc | 2026-12-22 | `dx/r.height`, `-dy/r.height`, `0.02` | primary |
| MuJoCo `mjv_moveCamera` rotates azimuth/elevation by `180` deg per viewport height and clips elevation to `[-89, 89]` | "cam->azimuth -= reldx * 180; cam->elevation -= reldy * 180;" / "cam->elevation = mju_clip(cam->elevation, -89, 89);" | https://raw.githubusercontent.com/google-deepmind/mujoco/e5685d917ca9c8f8768c6787d9448c2075ef27d1/src/engine/engine_vis_interact.c | 2026-12-22 | `180` deg; `[-89, 89]` deg | primary |
| MuJoCo `mjv_moveCamera` scales pan by frustum height (times lookat depth when perspective) | "scl = cameraFrustumHeight(m, cam) * mju_dot3(dif, forward);" / "mju_addToScl3(cam->lookat, vec, -scl);" | https://raw.githubusercontent.com/google-deepmind/mujoco/e5685d917ca9c8f8768c6787d9448c2075ef27d1/src/engine/engine_vis_interact.c | 2026-12-22 | `1.0` frustum height at lookat | primary |
| MuJoCo `mjv_moveCamera` zooms via log-scaled step of `m->stat.extent` and clamps distance | "cam->distance -= mju_log(1 + cam->distance/m->stat.extent/3) * reldy * 9 * m->stat.extent;" / "if (cam->distance < 0.01*m->stat.extent) {" | https://raw.githubusercontent.com/google-deepmind/mujoco/e5685d917ca9c8f8768c6787d9448c2075ef27d1/src/engine/engine_vis_interact.c | 2026-12-22 | `[0.01, 100] * stat.extent` | primary |

Note on row 7 URL: the first quote is from `src/gui/QGLView.cc` lines 439-440 and the second quote is from `src/glview/Camera.cc` line 79 at the same OpenSCAD commit (`07958fa58fd0171d94e618acc80c345c430c8bf1`).

## 2. What the sources disagree about

- **OpenSCAD `BLENDER` preset comment vs. behavior:** `MouseConfig.h` maps `MIDDLE_CLICK` to `ROTATE_ALT_AZ` with the inline comment that Blender "always seems to rotate around the z-axis" and is "Technically slightly different", rather than matching Blender's exact orbit math.
- **OpenSCAD drag zoom vs. wheel zoom:** `QGLView.cc` multiplies drag `dZoom` by `12.0` before passing it into `Camera::zoom`, whereas `wheelEvent` passes raw Qt `angleDelta().y()` (120 per standard wheel notch), producing different step scales for drag versus wheel.
- **MuJoCo `mjv_moveCamera` header vs. implementation:** `mujoco.h` documents only `// Move camera with mouse; action is mjtMouse.`, omitting the `180`-degree sensitivity, `[-89, 89]` elevation clamp, `stat.extent` zoom clamping, and `mjMOUSE_MOVE_V_REL`/`mjMOUSE_MOVE_H_REL` unscaled behavior present in `engine_vis_interact.c`.
- **Pan normalization basis:** OpenSCAD divides horizontal drag by `QWidget::width()` and vertical drag by `QWidget::height()` with a fixed `3.0` factor, whereas MuJoCo divides both `dx` and `dy` by `r.height` and scales by `cameraFrustumHeight`.

## 3. What I looked for and did not find

- `https://raw.githubusercontent.com/openscad/openscad/master/src/gui/MouseConfig.h` — HTTP 404 (found at `src/core/MouseConfig.h`).
- `https://raw.githubusercontent.com/openscad/openscad/master/src/gui/MouseConfig.cc` — HTTP 404 (configuration is header-only in `src/core/MouseConfig.h`).
- `https://raw.githubusercontent.com/openscad/openscad/master/src/core/MouseConfig.cc` — HTTP 404.
- `https://raw.githubusercontent.com/google-deepmind/mujoco/main/doc/APIreference/APIfunctions.rst` — HTTP 200, but did not contain a text description of `mjv_moveCamera` drag constants/formula.
- `https://en.wikibooks.org/wiki/OpenSCAD_User_Manual/Other_Language_Features` — HTTP 200, lists `$vpr`, `$vpt`, `$vpf`, and `$vpd` viewport variables, but does not state the `0.7` drag multiplier, `3.0` pan factor, or `12.0` drag-zoom multiplier.
