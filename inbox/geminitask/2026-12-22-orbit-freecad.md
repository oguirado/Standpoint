---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-p910200-8e3b1f09
key: orbit-freecad
target: wiki
order: P910200
---

Pinned commits read on 2026-12-22: `FreeCAD/FreeCAD@8936841b0603c5b58cc1fbcd91d598d8ab68f82f` and `coin3d/coin@4aed145f7c3b1b5d1b39fb625695b53e3dfa9720`.

## 1. Evidence table

| claim | literal quote | URL | date read | number and unit | source |
| --- | --- | --- | --- | --- | --- |
| Default spin projector sphere radius is `0.8F`, mapped into an orthographic `[-1, 1]` view volume | "static constexpr float defaultSphereRadius = 0.8F;" / "volume.ortho(-1, 1, -1, 1, -1, 1);" | https://github.com/FreeCAD/FreeCAD/blob/8936841b0603c5b58cc1fbcd91d598d8ab68f82f/src/Gui/Navigation/NavigationStyle.cpp#L185 | 2026-12-22 | 0.8 (radius), -1 to 1 (ortho bounds) | primary |
| `FCSphereSheetProjector` defines five `OrbitStyle` values and defaults to `RoundedArcball` | "enum OrbitStyle { Turntable, Trackball, FreeTurntable, TrackballClassic, RoundedArcball };" / "OrbitStyle orbit {RoundedArcball};" | https://github.com/FreeCAD/FreeCAD/blob/8936841b0603c5b58cc1fbcd91d598d8ab68f82f/src/Gui/Navigation/NavigationStyle.cpp#L176 | 2026-12-22 | 5 enum values | primary |
| Coin3D `SbSphereSheetProjector::project` joins the sphere and hyperbolic sheet at 45 degrees (`r * cos(pi/4)`), using `y = (r^2 * 0.5) / planardist` outside | "meetdist = this->sphere.getRadius() * (float) cos(M_PI / 4.0);" / "float v = (this->sphere.getRadius() * this->sphere.getRadius()) * 0.5f; float hyperbval = (1.0f / planardist) * v;" | https://github.com/coin3d/coin/blob/4aed145f7c3b1b5d1b39fb625695b53e3dfa9720/src/projectors/SbSphereSheetProjector.cpp#L194 | 2026-12-22 | pi/4 radians, 0.5 factor | primary |
| Coin3D `SbSphereSheetProjector::getRotation` returns the rotation between projected vectors from `planePoint` | "return SbRotation(point1-this->planePoint, point2-this->planePoint);" | https://github.com/coin3d/coin/blob/4aed145f7c3b1b5d1b39fb625695b53e3dfa9720/src/projectors/SbSphereSheetProjector.cpp#L230 | 2026-12-22 | none | primary |
| FreeCAD `RoundedArcball` replaces the Coin3D sheet with a filleted surface using `border = 0.5`, `r_a = 1.0F + border`, `r_i = 2.0 / (r_a + 1.0 / r_a)` | "float border = 0.5;" / "float r_a = 1.0F + border; float r_i = 2.0 / (r_a + 1.0 / r_a);" | https://github.com/FreeCAD/FreeCAD/blob/8936841b0603c5b58cc1fbcd91d598d8ab68f82f/src/Gui/Navigation/NavigationStyle.cpp#L257 | 2026-12-22 | 0.5 (border), 1.5 (r_a) | primary |
| `getTurntable` rotates around X `(1,0,0)` when `fabs(dif[1]) > fabs(dif[0])`, else around world Z `(0,0,1)` transformed into screen space | "if (fabs(dif[1]) > fabs(dif[0])) { SbVec3f xaxis(1, 0, 0);" / "SbVec3f zaxis(0, 0, 1); this->worldToScreen.multDirMatrix(zaxis, zaxis);" | https://github.com/FreeCAD/FreeCAD/blob/8936841b0603c5b58cc1fbcd91d598d8ab68f82f/src/Gui/Navigation/NavigationStyle.cpp#L343 | 2026-12-22 | none | primary |
| `getTrackballClassic` computes `zrot * yrot` directly from `dif = point1 - point2` around `(1,0,0)` and `(0,1,0)` | "zrot.setValue(zaxis, dif[1]);" / "yrot.setValue(yaxis, -dif[0]); return zrot * yrot;" | https://github.com/FreeCAD/FreeCAD/blob/8936841b0603c5b58cc1fbcd91d598d8ab68f82f/src/Gui/Navigation/NavigationStyle.cpp#L377 | 2026-12-22 | none | primary |
| `NavigationStyle` defaults `sensitivity` to `2.0f`; `spinInternal` scales `radians` when `sensitivity > 1.0f` and calls `r.invert()` | "this->sensitivity = 2.0f;" / "if (sensitivity > 1.0f) { SbVec3f axis; float radians {}; r.getValue(axis, radians); radians = sensitivity * radians; r.setValue(axis, radians); } r.invert();" | https://github.com/FreeCAD/FreeCAD/blob/8936841b0603c5b58cc1fbcd91d598d8ab68f82f/src/Gui/Navigation/NavigationStyle.cpp#L448 | 2026-12-22 | 2.0f (sensitivity) | primary |
| `spin` normalizes `lastpos` by `std::max((int)(glsize[0] - 1), 1)` and splits `FreeTurntable` into two `spinInternal` calls through `(lastpos[0], pointerpos[1])` | "lastpos[0] = float(this->log.position[1][0]) / float(std::max((int)(glsize[0] - 1), 1));" / "if (getOrbitStyle() == FreeTurntable) { SbVec2f midpos(lastpos[0], pointerpos[1]); spinInternal(pointerpos, midpos); spinInternal(midpos, lastpos); }" | https://github.com/FreeCAD/FreeCAD/blob/8936841b0603c5b58cc1fbcd91d598d8ab68f82f/src/Gui/Navigation/NavigationStyle.cpp#L1238 | 2026-12-22 | 1 pixel (viewport denominator) | primary |
| `panCamera` intersects `currpos` and `prevpos` rays with `panplane` and subtracts `(current_planept - old_planept)` from camera position | "cam->position = cam->position.getValue() - (current_planept - old_planept);" | https://github.com/FreeCAD/FreeCAD/blob/8936841b0603c5b58cc1fbcd91d598d8ab68f82f/src/Gui/Navigation/NavigationStyle.cpp#L948 | 2026-12-22 | none | primary |
| `zoom` multiplies ortho height or focal distance by `exp(diffvalue)`; wheel `doZoom` uses `zoomStep * wheeldelta / float(getDelta())` with default `zoomStep = 0.2f` and `getDelta() = 120` | "auto multiplicator = float(exp(diffvalue));" / "float value = this->zoomStep * wheeldelta / float(getDelta());" | https://github.com/FreeCAD/FreeCAD/blob/8936841b0603c5b58cc1fbcd91d598d8ab68f82f/src/Gui/Navigation/NavigationStyle.cpp#L993 | 2026-12-22 | 0.2f (zoomStep), 120 (getDelta) | primary |
| Rotate/pan/zoom combos differ by style: CAD rotates on `SHIFTDOWN \| BUTTON2DOWN` (pans on `BUTTON3DOWN`), Blender rotates on `BUTTON3DOWN` (pans on `SHIFTDOWN \| BUTTON3DOWN`), Inventor rotates on `BUTTON1DOWN` (pans on `BUTTON3DOWN`) | "case SHIFTDOWN \| BUTTON2DOWN: if (newmode != NavigationStyle::DRAGGING) { saveCursorPosition(ev); } newmode = NavigationStyle::DRAGGING;" / "case BUTTON3DOWN: if (newmode != NavigationStyle::DRAGGING) { saveCursorPosition(ev); } newmode = NavigationStyle::DRAGGING;" | https://github.com/FreeCAD/FreeCAD/blob/8936841b0603c5b58cc1fbcd91d598d8ab68f82f/src/Gui/Navigation/CADNavigationStyle.cpp#L306 | 2026-12-22 | none | primary |

## 2. What the sources disagree about

- FreeCAD's `FCSphereSheetProjector::project` defaults to `RoundedArcball` with a filleted surface (`border = 0.5`), overriding Coin3D's `SbSphereSheetProjector::project` hyperbolic sheet that meets the sphere at 45 degrees (`radius * cos(M_PI / 4.0)`).
- In `NavigationStyle::zoomByCursor` (`NavigationStyle.cpp#L1069-L1071`), the comment states `20 just seems to give about the right "feel"`, while the active code multiplies by `10.0f` with `/*20.0f*/` commented out.
- `NavigationStyle::CADNavigationStyle` binds `BUTTON3DOWN` to `PANNING` and `SHIFTDOWN | BUTTON2DOWN` to `DRAGGING`, whereas `BlenderNavigationStyle` binds `BUTTON3DOWN` to `DRAGGING` and `SHIFTDOWN | BUTTON3DOWN` to `PANNING`, and `InventorNavigationStyle` binds `BUTTON1DOWN` to `DRAGGING`.

## 3. What was looked for and not found

- `https://raw.githubusercontent.com/FreeCAD/FreeCAD/8936841b0603c5b58cc1fbcd91d598d8ab68f82f/src/Gui/NavigationStyle.cpp` returned empty/404; the file resides at `src/Gui/Navigation/NavigationStyle.cpp`.
- Remaining navigation style source files under `src/Gui/Navigation/` (`GestureNavigationStyle.cpp`, `MayaGestureNavigationStyle.cpp`, `OpenCascadeNavigationStyle.cpp`, `OpenSCADNavigationStyle.cpp`, `RevitNavigationStyle.cpp`, `SiemensNXNavigationStyle.cpp`, `SolidWorksNavigationStyle.cpp`, `TinkerCADNavigationStyle.cpp`, `TouchpadNavigationStyle.cpp`) were not read in full; only `CADNavigationStyle.cpp`, `BlenderNavigationStyle.cpp`, and `InventorNavigationStyle.cpp` were read.
- `NavigationStyle::reorientCamera` and `SoMouseButtonEvent` button-number enum definitions in Coin3D were not opened in this run.
