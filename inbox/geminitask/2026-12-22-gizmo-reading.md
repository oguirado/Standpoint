---
kind: doc
agent: geminitask
model: gemini-2.5-pro
role: curator
env: container-x86_64
run: run-20261222-p910400-g7a9
key: gizmo-reading
target: wiki
order: P910400
---

# P910400 · Reading the camera from the little axis cross

| Claim | Literal quote | URL | Date read | Number and unit | Source type |
|---|---|---|---|---|---|
| Blender gizmo radius and axis handle size ratio | `#define WIDGET_RADIUS ((U.gizmo_size_navigate_v3d / 2.0f) * UI_SCALE_FAC)` / `#define AXIS_HANDLE_SIZE 0.20f` | https://raw.githubusercontent.com/blender/blender/main/source/blender/editors/space_view3d/view3d_gizmo_navigate_type.cc | 2026-12-22 | `0.20` (ratio to `WIDGET_RADIUS`) | primary |
| Blender navigation gizmo edge offset and mini-button width | `#define GIZMO_OFFSET 10.0f` / `#define GIZMO_MINI_SIZE 28.0f` | https://raw.githubusercontent.com/blender/blender/main/source/blender/editors/space_view3d/view3d_gizmo_navigate.cc | 2026-12-22 | `10.0` unscaled px; `28.0` unscaled px | primary |
| Blender places the rotate gizmo at the top-right visible region corner | `const float co_rotate[2] = { rect_visible->xmax - icon_offset, rect_visible->ymax - icon_offset, };` | https://raw.githubusercontent.com/blender/blender/main/source/blender/editors/space_view3d/view3d_gizmo_navigate.cc | 2026-12-22 | none | primary |
| Blender copies the first 3 rows of `rv3d->viewmat` into the gizmo offset matrix | `copy_v3_v3(navgroup->gz_array[GZ_INDEX_ROTATE]->matrix_offset[i], rv3d->viewmat[i]);` | https://raw.githubusercontent.com/blender/blender/main/source/blender/editors/space_view3d/view3d_gizmo_navigate.cc | 2026-12-22 | `3` rows (`i = 0..2`) | primary |
| Blender sorts the 6 axis ends by depth before drawing (painter's order) | `{-gz->matrix_offset[0][2], 0, 0, 1, false}, {+gz->matrix_offset[0][2], 1, 0, 0, true},` / `qsort(&axis_order, ARRAY_SIZE(axis_order), sizeof(axis_order[0]), BLI_sortutil_cmp_float);` | https://raw.githubusercontent.com/blender/blender/main/source/blender/editors/space_view3d/view3d_gizmo_navigate_type.cc | 2026-12-22 | `6` axis ends | primary |
| Blender takes axis colors from theme keys and mixes them with view background by depth | `ui::theme::get_color_3fv(TH_AXIS_X + axis, axis_color[axis]);` / `interp_v4_v4v4(fading_color, view_color, axis_color[axis], ((depth + 1) * 0.25) + 0.5);` | https://raw.githubusercontent.com/blender/blender/main/source/blender/editors/space_view3d/view3d_gizmo_navigate_type.cc | 2026-12-22 | `0.5` to `1.0` (mix factor) | primary |
| Blender scales axis ball radius slightly from back to front | `/* Size change from back to front: 0.92f - 1.08f. */` / `float scale = ((depth + 1) * 0.08f) + 0.92f;` | https://raw.githubusercontent.com/blender/blender/main/source/blender/editors/space_view3d/view3d_gizmo_navigate_type.cc | 2026-12-22 | `0.92` to `1.08` (scale factor) | primary |
| FreeCAD NaviCube default widget size and top-right placement option | `int NaviCubeImplementation::cubeWidgetSize = 132;` / `else if (c == NaviCube::TopRightCorner) { relPos = SbVec2f(1.0f, 1.0f); }` | https://raw.githubusercontent.com/FreeCAD/FreeCAD/main/src/Gui/NaviCube.cpp | 2026-12-22 | `132` (widget size) | primary |
| FreeCAD NaviCube default RGB axis colors (pure red, green, blue) | `Base::Color xColor {1.0F, 0.0F, 0.0F};` / `Base::Color yColor {0.0F, 1.0F, 0.0F}; Base::Color zColor {0.0F, 0.0F, 1.0F};` | https://raw.githubusercontent.com/FreeCAD/FreeCAD/main/src/Gui/NaviCube.cpp | 2026-12-22 | none | primary |
| FreeCAD SoNaviCube draws 3 offset axis line segments next to the cube | `constexpr float a = -1.1F; constexpr float b = -1.05F; constexpr float c = 0.5F;` / `nodes.drawStyle->lineWidth = params.bw * 2.0F;` | https://raw.githubusercontent.com/FreeCAD/FreeCAD/main/src/Gui/Inventor/SoNaviCube.cpp | 2026-12-22 | `-1.1` to `0.5` (local units) | primary |
| FreeCAD SoNaviCube uses OpenGL depth testing (`LEQUAL`) and inverse camera rotation | `depth->function = SoDepthBuffer::LEQUAL;` / `rootTransform->rotation = cam.inverse();` | https://raw.githubusercontent.com/FreeCAD/FreeCAD/main/src/Gui/Inventor/SoNaviCube.cpp | 2026-12-22 | none | primary |
| Closest orthogonal matrix recovery from a noisy matrix via SVD | `Alternatively, one can apply singular value decomposition (SVD) R=UΣV^⊤ and reconstruct: R_proj=UV^⊤, (15) which yields the closest orthogonal matrix in the Frobenius norm sense.` | https://arxiv.org/html/2605.08086v1 | 2026-12-22 | none | primary |

## What the sources disagree about

- **Axis depth ordering:** Blender sorts the 6 axis ends in CPU memory with `qsort` and draws them back-to-front with an orthographic Z range, while FreeCAD clears the local depth buffer and relies on hardware OpenGL `SoDepthBuffer::LEQUAL` testing.
- **Axis origin and geometry:** Blender draws 6 radial arms from the center `(0,0,0)` out to spheres (`AXIS_HANDLE_SIZE = 0.20f`) with subtle back-to-front scaling (`0.92f` to `1.08f`), whereas FreeCAD draws 3 positive-only segments starting at a corner offset `(-1.1, -1.1, -1.1)` with `-1.05` to `0.5` extent.
- **Axis color:** Blender reads `TH_AXIS_X + axis` from the active theme and blends toward `view_color` by depth, whereas FreeCAD defaults to pure `(1,0,0)`, `(0,1,0)`, `(0,0,1)` RGB.
- **Projection:** Blender uses an explicit orthographic projection for the gizmo (`GPU_matrix_ortho_set_z`), whereas FreeCAD switches between `SoOrthographicCamera` and `SoPerspectiveCamera` based on `cameraIsOrthographic`.

## What I looked for and did not find

- **Default numeric value of `U.gizmo_size_navigate_v3d` in Blender:** tried `https://raw.githubusercontent.com/blender/blender/main/source/blender/blenkernel/intern/userdef_default.cc` (404) and `https://raw.githubusercontent.com/blender/blender/main/source/blender/makesdna/DNA_userdef_defaults.h` (404).
- **Published accuracy figure (in degrees or quaternion error) specifically for recovering a unit quaternion from three projected orthogonal axes of an 80-pixel cross:** not found in `https://arxiv.org/html/2605.08086v1`, `https://arxiv.org/html/2404.11735v1`, or `https://arxiv.org/html/1812.07035v4`.
