---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: geminitask-20261222T2126Z-p920200
key: viewpoint-asset-factory
target: wiki
order: P920200
---

**TL;DR:** Of the five inspected folders in `oguirado/ViewPoint` at `8d97a756e2ccd17672c45b7a3a65fdc15ddab76c`, `tools/render/metrics.py` has the most directly usable pure-image frame-comparison math (`luma`, `rgb_mse_ppm`, `reference_delta`, `gradient`, `detail`, `downsample`). `tools/blender/assembly/` holds pure orthographic camera and quaternion/polygon math (`world_matrix`, `frame`, `_clip`, `_denoise`). `tools/blender/uv_projection.py`, `uv_quality.py`, `tools/mesh/raw_admission.py`, `certificate_fast.py`, and `tools/cad/mesh.py` hold pure 2D/3D geometry helpers usable only if geometry is already known outside the app. `tools/physics/` holds nothing usable from outside (MJCF/MuJoCo only). No pointer-movement, keystroke, or 2D handle/gizmo detection functions exist in these five folders.

## Candidate functions (most useful first)

All paths are relative to `components/asset-factory/` at commit `8d97a756e2ccd17672c45b7a3a65fdc15ddab76c`.

| function | path:line | what goes in and out | needs the program's inside (bpy, files) or not | what it would be used for |
|---|---|---|---|---|
| `luma` | `tools/render/metrics.py:33` | in: `H×W×3` integer RGB array (0–255); out: `H×W` `int32` luma array | No (NumPy only) | Deterministic integer grayscale conversion before frame diffing |
| `rgb_mse_ppm` | `tools/render/metrics.py:56` | in: two `H×W×3` integer RGB arrays; out: integer ceiling of `MSE / 255²` in ppm | No (NumPy only) | Quantifying how much two frames differ (`<=1000` ppm implies PSNR >= 30 dB) |
| `reference_delta` | `tools/render/metrics.py:71` | in: four `H×W` integer luma arrays (`c0, c1, r0, r1`); out: integer ppm L1 residual of `(c1-c0) - (r1-r0)` | No (NumPy only) | Comparing an observed frame change against a reference frame change |
| `gradient` | `tools/render/metrics.py:78` | in: `H×W` integer luma array; out: integer sum of absolute horizontal/vertical neighbor diffs | No (NumPy only) | Measuring visual detail/edge density (or detecting blank/unloaded views) |
| `detail` | `tools/render/metrics.py:84` | in: candidate and reference luma arrays, `tile=32`; out: dict with global/min-tile gradient ratios and `worst_tile_error_ppm` | No (NumPy only) | Tiled frame comparison that catches local changes without averaging away featureless tiles |
| `downsample` | `tools/render/metrics.py:136` | in: 2D or 3D integer array, `factor`; out: box-averaged integer array | No (NumPy only) | Multi-scale coarse-to-fine frame comparison |
| `motion_residual` | `tools/render/metrics.py:146` | in: `previous`, `current` luma arrays + `previous_guide`, `current_guide` integer arrays (`factor`, `tile`, `radius`, `max_error`); out: dict with residual ppm, worst tile ppm, coverage ppm, `motion_offsets` | Partial: algorithm is pure NumPy, but its intended `guide` input comes from `albedo.pfm` and `normal.pfm` files rendered inside Blender | Deterministic coarse-to-fine block matching with forward-backward consistency check (needs adaptation if given image-only guide channels) |
| `_denoise` | `tools/blender/assembly/pilot.py:502` | in: PIL RGBA image, median filter `window`; out: RGBA image with median-filtered opaque interior and preserved alpha silhouette | No (PIL `ImageFilter` only) | Smoothing interior viewport noise while keeping object silhouettes crisp |
| `world_matrix` | `tools/blender/assembly/camera.py:5` | in: 2D `direction`, 3D `center`, `radius`; out: 4×4 tuple camera world matrix | No (stdlib `math` only) | Computing an orthographic orbit camera matrix at fixed horizontal azimuth around a target |
| `_check_camera` | `tools/blender/assembly/pilot.py:464` | in: observed camera dict, `direction`, `rig`, `rgba` path; out: verified camera metadata dict with `radius_error_nm` | Partial: math is pure, but expects serialized Blender binary32 hex camera dict and PNG file path | Comparing an observed camera transform against an expected orthographic orbit rig using ppm integer rounding |
| `frame` | `tools/blender/assembly/geometry.py:106` | in: transform dict (`uniform_scale_ppm`, `rotation_xyzw_ppm`, `translation_um`); out: `(Fraction 3×3 matrix, translation tuple)` | No (stdlib `Fraction` only) | Exact rational quaternion-to-rotation-matrix conversion without floating-point drift |
| `transform_point` | `tools/blender/assembly/geometry.py:102` | in: 3×3 `matrix`, `translation`, 3D `point`; out: transformed 3D tuple | No (pure Python) | Rigid point transforms for camera/scene prediction |
| `compose` | `tools/blender/assembly/geometry.py:120` | in: two `(matrix, translation)` rigid frames; out: composed `(matrix, translation)` frame | No (pure Python) | Chaining camera or object transforms |
| `bounds` | `tools/blender/assembly/geometry.py:125` | in: iterable of 3D vertices; out: `(min_xyz, max_xyz)` tuples | No (pure Python) | Axis-aligned bounding boxes of known points |
| `_clip` | `tools/blender/assembly/geometry.py:138` | in: convex 2D `poly`, convex `clipper`; out: clipped polygon list | No (pure Python) | Exact Sutherland-Hodgman 2D convex polygon intersection |
| `_patch_area` | `tools/blender/assembly/geometry.py:154` | in: `vertices`, `faces`, `socket` frame, `dims`; out: exact clipped coplanar patch area | No (pure Python, needs mesh input) | Exact planar contact/overlap area measurement when geometry is known |
| `weights` | `tools/blender/uv_quality.py:194` | in: 2D triangle `uv`, 2D `position`; out: barycentric `(u, v, w)` tuple | No (pure Python) | Checking point-in-triangle and computing barycentric coordinates in 2D image/screen space |
| `overlaps` | `tools/blender/uv_quality.py:233` | in: two 2D polygons `a`, `b`; out: bool (strict SAT intersection) | No (pure Python) | Checking whether two 2D screen/UV triangles strictly overlap |
| `check_nonoverlap` | `tools/blender/uv_quality.py:246` | in: list of `(meta, 2D triangle)` faces, `charge` callback; out: raises on overlap | No (pure Python) | Sweep-and-prune 2D triangle overlap detection |
| `_box_intersects` | `tools/blender/uv_projection.py:122` | in: AABB `_RayNode`, ray `direction`, `maximum` depth; out: bool | No (pure Python, `Fraction`) | Exact camera-origin ray vs. axis-aligned bounding box slab test |
| `_ray_tree` / `_nearest` | `tools/blender/uv_projection.py:105`, `:138` | in: `_CameraFace` list (plus BVH tree and ray `direction`); out: BVH node / `(nearest depth, hit face list)` | No (pure Python, needs mesh input) | Exact ray casting against known triangle geometry from a camera origin |
| `_footprint_squared` | `tools/blender/uv_projection.py:60` | in: 3D camera-space triangle `vertices`, `uv`, `(fx, fy, cx, cy)`; out: `Fraction` lower-bound squared pixel stretch | No (pure Python, `Fraction`) | Bounding how many source pixels a projected 3D triangle spans |
| `_overlap` | `tools/mesh/raw_admission.py:40` | in: 3D `triangle`, AABB `box`; out: bool | No (pure Python) | Exact 3D triangle-vs-AABB Separating Axis Theorem test |
| `_triangle_interval` | `tools/mesh/certificate_fast.py:59` | in: 3D `point`, `triangle`, `pad`, `exact_coordinates`; out: `(lower_d2, upper_d2)` float interval | No (NumPy; module also imports `@njit` from Numba) | Rigorous lower/upper squared-distance bounds between a query point and a triangle |
| `topology` | `tools/cad/mesh.py:46` | in: `vertices`, `faces`; out: dict (`vertices`, `triangles`, `boundary_edges`, `non_manifold_edges`, `components`, `genus`) | No (stdlib only, needs mesh input) | Verifying whether a triangle mesh is closed, manifold, oriented, and single-component |

## 1. Cited claims

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| `luma` converts RGB integers to integer luminance using fixed 77/150/29/256 weights. | "return ((77 * a[:, :, 0] + 150 * a[:, :, 1] + 29 * a[:, :, 2] + 128) // 256).astype(np.int32)" | https://github.com/oguirado/ViewPoint/blob/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/render/metrics.py#L38 | 2026-12-22 | none | primary |
| `rgb_mse_ppm` returns a display-referred ceiling MSE ratio in ppm and explicitly disclaims perceptual/calibration claims. | "Ceiling of RGB MSE / 255**2 in ppm; <=1000 implies PSNR >=30 dB." / "This is display-referred fidelity, not a perceptual or calibration claim." | https://github.com/oguirado/ViewPoint/blob/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/render/metrics.py#L57-L59 | 2026-12-22 | 1000 ppm (<=1000 implies >=30 dB) | primary |
| `detail` skips featureless reference tiles whose gradient is below 255 instead of synthesizing a ratio. | "# TARGET: ignore featureless reference tiles; never synthesize a ratio." / "if g >= 255:" | https://github.com/oguirado/ViewPoint/blob/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/render/metrics.py#L96-L97 | 2026-12-22 | 255 gradient units | primary |
| `motion_residual` uses deterministic block search with worst-accepted-tile reporting to catch local flicker. | "Independent deterministic block search, tie-break: least motion then dy/dx." / "Reports a worst accepted tile, so a local flicker cannot be averaged away." | https://github.com/oguirado/ViewPoint/blob/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/render/metrics.py#L147-L149 | 2026-12-22 | none | primary |
| `world_matrix` computes an orthographic horizontal-orbit camera world matrix from direction, center, and radius. | "def world_matrix(direction, center, radius):" / "return ((-y, 0.0, x, center[0] + radius*x)," | https://github.com/oguirado/ViewPoint/blob/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/blender/assembly/camera.py#L5-L8 | 2026-12-22 | none | primary |
| `_denoise` median-filters only the wholly opaque interior so alpha silhouettes are preserved. | "# Preserve RGBA coverage and silhouettes. Filter the wholly opaque" / "# interior only. The original render is retained verbatim." | https://github.com/oguirado/ViewPoint/blob/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/blender/assembly/pilot.py#L503-L504 | 2026-12-22 | none | primary |
| `frame` produces an exact proper rotation matrix as rational fractions by dividing by the squared quaternion norm. | "# Division by the squared norm gives an exact proper rotation for the encoded quaternion." | https://github.com/oguirado/ViewPoint/blob/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/blender/assembly/geometry.py#L113 | 2026-12-22 | none | primary |
| `_clip` intersects convex 2D polygons against every clip edge's left half-plane. | "Intersect convex polygons against the left half-plane of every clip edge." | https://github.com/oguirado/ViewPoint/blob/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/blender/assembly/geometry.py#L139 | 2026-12-22 | none | primary |
| `_footprint_squared` bounds minimum source-pixel stretch across a UV face using camera intrinsics. | "Lower-bound squared minimum source-pixel stretch across the UV face." | https://github.com/oguirado/ViewPoint/blob/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/blender/uv_projection.py#L61 | 2026-12-22 | none | primary |
| `overlaps` performs a strict 2D Separating Axis Theorem intersection check allowing shared boundaries. | "Strict SAT intersection. Boundaries shared by UV triangles are allowed." | https://github.com/oguirado/ViewPoint/blob/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/blender/uv_quality.py#L234 | 2026-12-22 | none | primary |
| `topology` checks vertex link cycles in addition to edge counts to detect pinches. | "# Every vertex link must be a single cycle (edge counts alone miss pinches)." | https://github.com/oguirado/ViewPoint/blob/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/cad/mesh.py#L63 | 2026-12-22 | none | primary |
| `_triangle_interval` uses the closest-point arithmetic only to pick a witness so rounding cannot shrink the enclosure. | "# The closest-point arithmetic below only chooses a feasible witness." / "# Even a mistaken inside/outside sign cannot shrink the enclosure." | https://github.com/oguirado/ViewPoint/blob/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/mesh/certificate_fast.py#L60-L61 | 2026-12-22 | none | primary |

## 2. What the sources disagree about

- No direct contradiction was found between the inspected files. One practical tension exists in `tools/render/metrics.py`: `rgb_mse_ppm` operates on display-referred RGB PNGs alone, whereas `motion_residual` explicitly refuses to consult candidate luminance for matching and expects rendered linear `albedo.pfm` and `normal.pfm` guide buffers from inside Blender.
- `tools/blender/assembly/pilot.py:_check_camera` checks exact binary32 round-tripped hex values from Blender (`float.fromhex`), while `tools/blender/assembly/geometry.py:frame` operates in exact `Fraction` arithmetic over integer ppm quaternions.

## 3. What was looked for and not found

- **Pointer-movement / keystroke helpers** (none in any of the five inspected folders):
  - `https://github.com/oguirado/ViewPoint/tree/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/render`
  - `https://github.com/oguirado/ViewPoint/tree/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/blender`
  - `https://github.com/oguirado/ViewPoint/tree/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/cad`
  - `https://github.com/oguirado/ViewPoint/tree/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/physics`
  - `https://github.com/oguirado/ViewPoint/tree/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/mesh`
- **2D image shape / handle / gizmo detectors** (no OpenCV/contour/template matching in the five inspected folders; same URLs as above).
- **External-only helpers in `tools/physics/`**: `mjcf.py` synthesizes MJCF XML from internal scene records and `worker.py` runs headless `mujoco` (`importlib.import_module("mujoco")`). Nothing in `https://github.com/oguirado/ViewPoint/tree/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/physics` helps from outside without internal simulation state.
- **External-only helpers in `tools/cad/brep.py`**: `properties` requires `build123d` / OCCT B-Rep solids (`from build123d import CenterOf`). Checked at `https://github.com/oguirado/ViewPoint/blob/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/cad/brep.py`.
- **External-only helpers in `tools/blender/glb_capture.py`**: `compare_visuals` spawns Blender (`shutil.which('blender', path='/usr/bin:/bin')`) to capture and compare GLB files. Checked at `https://github.com/oguirado/ViewPoint/blob/8d97a756e2ccd17672c45b7a3a65fdc15ddab76c/components/asset-factory/tools/blender/glb_capture.py`.
- Excluded as out of scope per order: `contracts.py`, `*.schema.json`, receipts, gates, policies, pipelines, and tests.
