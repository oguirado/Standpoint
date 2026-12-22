---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-20261222-p550101
key: engine-visibility-2
target: wiki
order: P550101
---

**TL;DR**
- AssaultCube (`13f0d8eea4822dee5c976661218d022be74342e3`) builds a 2D 512-bucket raytable once per frame before `gl_drawframe`, then culls cubes top-down from `32x32` mips to `1x1` and culls models/players with the same 2D `isoccluded` test.
- Distance culling uses `odist = fog * 1.5f` (Manhattan/axis test in `isoccluded`), while `glFrustum` clips at `0.15` to `fog * 2.5f` and linear fog ends at `fog`.
- There is no CPU 3D frustum-plane AABB cull or mesh LOD in the inspected files; OpenGL clips to `glFrustum` and does `GL_CULL_FACE` (`GL_FRONT` in the main pass).
- With only camera pose and bounding boxes, an external observer can repeat `glFrustum` clipping, `odist = fog * 1.5f` rejection, pitch-based floor/ceil gates, and wall-facing checks, but cannot repeat `computeraytable`/`isoccluded` or `render_seg_new` LOD without the solid-cube grid, `defer` flags, and frame-time `changelod`.

## 1. Evidence table (12 rows)

| Claim | Literal quote (<= 2 lines) | URL | Date read | Number and unit | Source type |
|---|---|---|---|---|---|
| 2D raytable uses 512 buckets (`2048` interleaved rays) and distance limit `odist = fog * 1.5f`. | `"#define NUMRAYS (1 << NUMRAYBITS)" / "odist = fog * 1.5f;"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/worldocull.cpp | 2026-12-22 | 512 buckets (`NUMRAYBITS=9`), 2048 rays (`NUMRAYS4`), `1.5 * fog` units | primary |
| `computeraytable` skips rays outside horizontal yaw cone (unless `\|pitch\| > 45`), caps edge skip at `100`, sets skipped buckets to `rdist[k] = 2`. | `"float af = fov/2+max(apitch/1.5f,4.2f);" / "if(m > 100) m = 100;"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/worldocull.cpp | 2026-12-22 | 45 deg pitch threshold, 4.2 deg margin, 100 cubes max skip, `rdist=2` units | primary |
| `isoccluded` returns `2` when axis distance exceeds `odist`, `0` if any ray bucket is farther than `dist`, and `1` if fully occluded. | `"if((xdist = vx-(cx+csize)) > odist) return 2;" / "if(dist<rdist[i&(NUMRAYS-1)]) return 0;"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/worldocull.cpp | 2026-12-22 | none | primary |
| Main view volume uses `glFrustum` with near plane `0.15` and `farplane = fog*5/2` (or `glOrtho` in `SM_OVERVIEW`). | `"farplane = fog*5/2;" / "setperspective(fovy, aspect, 0.15f, farplane);"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendergl.cpp | 2026-12-22 | `0.15` units near, `fog*5/2` units far | primary |
| Linear OpenGL fog fades from `(fog+64)/8` to `fog` (`0` to `(fog+96)/8` underwater); `fog` var is clamped to `64..1024`. | `"glFogi(GL_FOG_START, (fog+64)/8);" / "glFogi(GL_FOG_END, fog);"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendergl.cpp | 2026-12-22 | `(fog+64)/8` to `fog` units; `fog` range 64..1024 | primary |
| Hardware face culling is enabled with `GL_FRONT` in `gl_init` (flipped to `GL_BACK` for reflections and minimap). | `"glCullFace(GL_FRONT);" / "glEnable(GL_CULL_FACE);"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendergl.cpp | 2026-12-22 | none | primary |
| `render_world` sets asymmetric LOD box from `yaw`, `fov/75.0f`, `pitch`, and gates floors/ceilings against `0.5f * fovy`. | `"render_floor = pitch<0.5f*fovy;" / "render_ceil  = -pitch<0.5f*fovy;"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/worldrender.cpp | 2026-12-22 | `MAX_MIP=5` (`32x32`), `MIN_LOD=2`, `LOW_LOD=25`, `MAX_LOD=250`, `minlod=60` | primary |
| `render_seg_new` calls `isoccluded` on every cube per mip block and forces the viewer cell unoccluded before looping. | `"for(int ox = x; ox<xs; ox++, s++) s->occluded = isoccluded(camera1->o.x, camera1->o.y, (float)(ox<<mip), (float)(oy<<mip), fsize);" / "SWS(w, pvx, pvy, mfactor)->occluded = 0;  // player cell never occluded"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/worldrender.cpp | 2026-12-22 | `32x32` down to `1x1` cubes | primary |
| Floors/ceilings check viewer height `vh` and pitch flags; normal walls check viewer side (`xx>=vxx`, etc.) and solid neighbours. | `"if(s->floor<=vh && render_floor)" / "if(xx>=vxx && xx!=0    && !SOLID(z) && (!SOLID(s) || z->type!=CORNER)"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/worldrender.cpp | 2026-12-22 | none | primary |
| `rendermodel` culls mapmodels, items, and players in 2D via `isoccluded` on square `[o.x-rad, o.y-rad]` of width `rad*2` when `rad >= 0`. | `"if(isoccluded(camera1->o.x, camera1->o.y, o.x-rad, o.y-rad, rad*2)) return;"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendermodel.cpp | 2026-12-22 | `1.5` units radius for players in `renderclient` | primary |
| `renderclient` drops dead players after `20000` ms; during `stenciling`, `rendermodel` tests `raycubelos` on feet and head. | `"if(t<0 || t>20000) return;" / "if(stenciling && d && !raycubelos(camera1->o, o, d->radius))"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendermodel.cpp | 2026-12-22 | `20000` ms dead player timeout | primary |
| Per-frame order runs `computeraytable` immediately before `gl_drawframe`, which draws world, sky, strips, mapmodels, shadows, clients, entities, hudgun, water, particles. | `"computeraytable(camera1->o.x, camera1->o.y, dynfov());" / "gl_drawframe(screenw, screenh, fps<lowfps ? fps/lowfps : (fps>highfps ? fps/highfps : 1.0f), fps, elapsed);"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/main.cpp | 2026-12-22 | `frames > 3` before first `gl_drawframe` | primary |

## 2. Order, cost, and repeatability from camera + boxes only

1. **Order per frame:** `computeraytable` `[CITED] source/src/main.cpp:1569@13f0d8eea4822dee5c976661218d022be74342e3` -> `gl_drawframe` (`dodynlights`, `drawminimap`, `recomputecamera`, `setperspective` with `farplane = fog*5/2`, optional `drawreflection`) `[CITED] source/src/rendergl.cpp:1025-1071@13f0d8eea4822dee5c976661218d022be74342e3` -> `render_world` -> `render_seg_new` (mip `5` down to `0`, running `isoccluded` per block) `[CITED] source/src/worldrender.cpp:107-158@13f0d8eea4822dee5c976661218d022be74342e3` -> `renderstripssky` -> `draw_envbox(fog*4/3)` -> `renderstrips` -> `rendermapmodels` -> `drawstencilshadows` -> `rendereditentities` -> `readdepth` -> `renderclients` -> `renderentities` -> `renderbounceents` -> `drawhudgun` -> decals -> `renderwater` -> particles -> `gl_drawhud` `[CITED] source/src/rendergl.cpp:1080-1161@13f0d8eea4822dee5c976661218d022be74342e3`.
2. **Stated cost hotspots in source comments:** `worldocull.cpp:71` notes `90% of time spend in this function is on this line` (`SOLID(S(int(sx), int(sy)))` inside `computeraytable`); `worldocull.cpp:88-89` notes `isoccluded` is `one of the most computationally expensive functions in the engine as its done for every cube and entity`.
3. **Repeatable with only camera pose and object boxes:** `glFrustum` view-volume clipping (`0.15` to `fog*5/2`), `odist = fog * 1.5f` axis-distance rejection, `render_floor`/`render_ceil` pitch gates (`±pitch < 0.5f * fovy`), wall-facing signs (`xx>=vxx`, etc.), and `GL_FRONT` backface culling.
4. **Not repeatable without engine/world internals:** `computeraytable`/`isoccluded` (needs the 2D `SOLID(S(x,y))` grid), `render_seg_new` LOD recursion (needs `sqr.defer` and frame-time `changelod`), `renderclient`/`rendermodel` state culls (`CS_SPAWNING`, `CS_SPECTATE`, `20000` ms, `nocorpse`, `popdeadplayers`), stencil `raycubelos` (needs world geometry), and GPU Z-buffer occlusion.

## 3. What the sources disagree about

- `worldocull.cpp:18-19` says the occlusion map is built once per frame, but `rendergl.cpp:539` (`SM_OVERVIEW`) and `rendergl.cpp:821` (`drawminimap`) call `disableraytable()`, overwriting `odist` and `rdist` to `1e16f`.
- `worldocull.cpp:31` culls at `odist = fog * 1.5f`, whereas `rendergl.cpp:1055` sets `farplane = fog*5/2` (`2.5 * fog`) and `rendergl.cpp:1094` draws the sky envbox at `fog*4/3`.
- `worldocull.cpp:100` comments that `isoccluded` runs for every cube and entity, yet `worldrender.cpp:123` runs it hierarchically per mip block and `rendermodel.cpp:765` skips it when `rad < 0`.
- `rendercubes.cpp:144` formats mipstats as `1x1/2x2/4x4/8x8`, omitting mips `4` and `5` even though `worldrender.cpp:60` defines `MAX_MIP = 5` (`32x32`).

## 4. What I looked for and did not find

- Numeric definition of `DEFAULT_FOG`: checked `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/world.h` and `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/entity.h` (`rendergl.cpp:491` uses `DEFAULT_FOG` without defining it there).
- Explicit CPU 3D frustum-plane AABB culling for cubes or models: checked `worldocull.cpp`, `worldrender.cpp`, `rendercubes.cpp`, `rendergl.cpp`, and `rendermodel.cpp` at commit `13f0d8eea4822dee5c976661218d022be74342e3` (only 2D yaw ray-gating and `glFrustum` exist there).
- Distance-based mesh LOD (vertex reduction) for MD2/MD3 models: checked `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendermodel.cpp`.
