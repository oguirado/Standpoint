---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: run-20261222-p550200-a1
key: engine-camera
target: wiki
order: P550200
---

**TL;DR:** In `assaultcube/AC` at commit `13f0d8eea4822dee5c976661218d022be74342e3`, the camera builds an OpenGL modelview matrix via `glRotatef(roll,0,0,1) · glRotatef(pitch,-1,0,0) · glRotatef(yaw,0,1,0) · glRotatef(-90,1,0,0) · glScalef(1,-1,1) · glTranslatef(-o.x,-o.y,-o.z)` and a symmetric `glFrustum` projection with `nearplane = 0.15f`, `farplane = fog*5/2` (`DEFAULT_FOG = 180`), `aspect = float(w)/h`, and vertical FOV derived from horizontal `dynfov()`. Angle convention: `yaw` in `[0, 360)` degrees (`0` looks along `-Y`, `90` along `+X`), `pitch` in `[-90, 90]` degrees (positive tilts up, `+Z`), `roll` in degrees. Both forward projection (`mvpmatrix = projmatrix * mvmatrix`) and reverse unprojection (`invmvpmatrix`) are stored explicitly every frame; HUD guns use a separate projection (`fovy = 75.0f`, `near = 0.3f`, Z scaled by `0.5f`).

## 1. Evidence table

| Claim | Literal quote | URL | Date read | Number / unit | Source type |
|---|---|---|---|---|---|
| Horizontal FOV (`fov`), scope FOV (`scopefov`), and spectator FOV (`spectfov`) bounds and defaults | `"FVARFP(fov, 75, 90, 120, fovchanged());"` / `"VARFP(scopefov, 5, 50, 60, fovchanged());"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendergl.cpp | 2026-12-22 | `fov`: 75–120 deg (default 90); `scopefov`: 5–60 deg (default 50) | primary |
| `aspect` and vertical FOV (`fovy`) derived from horizontal `dynfov()` | `"aspect = float(w)/h;"` / `"fovy = 2*atan2(tan(float(dynfov())/2*RAD), aspect)/RAD;"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendergl.cpp | 2026-12-22 | degrees (`RAD` conversion); ratio `w/h` | primary |
| Underwater camera wobble modifies `fovy` and `aspect` | `"fovy += sinf(lastmillis/1000.0f)*2.0f;"` / `"aspect += sinf(lastmillis/1000.0f+PI)*0.1f;"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendergl.cpp | 2026-12-22 | ±2.0 deg (`fovy`), ±0.1 (`aspect`) | primary |
| Main world near plane and far plane formula (`DEFAULT_FOG` = 180) | `"farplane = fog*5/2;"` / `"setperspective(fovy, aspect, 0.15f, farplane);"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendergl.cpp | 2026-12-22 | near `0.15f` world units; far `fog*5/2` (450 at default fog 180) | primary |
| Perspective frustum calculation (with orthographic override in `SM_OVERVIEW`) | `"GLdouble ydist = nearplane * tan(fovy/2*RAD), xdist = ydist * aspect;"` / `"glFrustum(-xdist, xdist, -ydist, ydist, nearplane, farplane);"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendergl.cpp | 2026-12-22 | world units | primary |
| Modelview transform stack order in `transplayer()` (last call applied first to world vertices) | `"glRotatef(camera1->roll, 0, 0, 1); glRotatef(camera1->pitch, -1, 0, 0); glRotatef(camera1->yaw, 0, 1, 0);"` / `"glRotatef(-90, 1, 0, 0); glScalef(1, -1, 1); glTranslatef(-camera1->o.x, -camera1->o.y, -camera1->o.z);"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendergl.cpp | 2026-12-22 | degrees; `-90` deg X-axis | primary |
| Camera basis extraction and combined/inverse matrices in `readmatrices()` | `"camright = vec(mvmatrix[0], mvmatrix[4], mvmatrix[8]); camup = vec(mvmatrix[1], mvmatrix[5], mvmatrix[9]);"` / `"camdir = vec(-mvmatrix[2], -mvmatrix[6], -mvmatrix[10]); mvpmatrix.mul(projmatrix, mvmatrix);"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendergl.cpp | 2026-12-22 | none | primary |
| Reverse pixel-to-world unprojection used for the center crosshair | `"vec screen(0, 0, depthcorrect(cursordepth)*2 - 1);"` / `"invmvpmatrix.transform(screen, world); pos = vec(world.x, world.y, world.z).div(world.w);"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendergl.cpp | 2026-12-22 | NDC `[-1, 1]` | primary |
| Full-window OpenGL viewport | `"glViewport(0, 0, screenw, screenh);"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/main.cpp | 2026-12-22 | pixels (`0,0` to `screenw,screenh`) | primary |
| Forward direction convention matching `yaw`/`pitch` | `"d.x = (float)(move*cosf(RAD*(pl->yaw-90))); d.y = (float)(move*sinf(RAD*(pl->yaw-90)));"` / `"d.x *= (float)cosf(RAD*(pl->pitch)); d.y *= (float)cosf(RAD*(pl->pitch)); d.z = (float)(move*sinf(RAD*(pl->pitch)));"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/physics.cpp | 2026-12-22 | degrees | primary |
| Pitch clamp (`MAXPITCH`) and yaw wrap range | `"if(cam->pitch>MAXPITCH) cam->pitch = MAXPITCH; if(cam->pitch<-MAXPITCH) cam->pitch = -MAXPITCH;"` / `"#define MAXPITCH 90.0f"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/physics.cpp | 2026-12-22 | pitch `[-90.0f, 90.0f]` deg; yaw `[0.0f, 360.0f)` deg | primary |
| Degree-to-radian constant `RAD` and roll limits | `"#define RAD   (0.01745329252f) /* PI / 180 */"` / `"#define ROLLMOVMAX 20"` / `"#define ROLLEFFMAX 30"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/tools.h | 2026-12-22 | `RAD = 0.01745329252f`; roll defaults `0`, max `20`/`30` deg | primary |

## Transform pipeline and formulas

### Constants & angle conventions
- `PI = 3.141592654f`, `RAD = 0.01745329252f` (`PI / 180`) `[CITED] source/src/tools.h:82@13f0d8eea4822dee5c976661218d022be74342e3`, `[CITED] source/src/tools.h:86@13f0d8eea4822dee5c976661218d022be74342e3`
- `DEFAULT_FOG = 180` (`farplane = fog * 5 / 2`, integer division; `450` at default fog; `fog` range `64..1024`) `[CITED] source/src/cube.h:81@13f0d8eea4822dee5c976661218d022be74342e3`, `[CITED] source/src/rendergl.cpp:491@13f0d8eea4822dee5c976661218d022be74342e3`, `[CITED] source/src/rendergl.cpp:1055@13f0d8eea4822dee5c976661218d022be74342e3`
- `nearplane = 0.15f` for the world pass; HUD guns override with `glScalef(1, 1, 0.5f)`, `fovy = 75.0f`, `nearplane = 0.3f` `[CITED] source/src/rendergl.cpp:944@13f0d8eea4822dee5c976661218d022be74342e3`, `[CITED] source/src/rendergl.cpp:945@13f0d8eea4822dee5c976661218d022be74342e3`, `[CITED] source/src/rendergl.cpp:1056@13f0d8eea4822dee5c976661218d022be74342e3`
- `fov` horizontal default `90` (range `75..120`), `scopefov` default `50` (range `5..60`), `spectfov` default `110` (range `5..120`) `[CITED] source/src/rendergl.cpp:469@13f0d8eea4822dee5c976661218d022be74342e3`, `[CITED] source/src/rendergl.cpp:470@13f0d8eea4822dee5c976661218d022be74342e3`, `[CITED] source/src/rendergl.cpp:471@13f0d8eea4822dee5c976661218d022be74342e3`
- Angle ranges: `yaw ∈ [0.0f, 360.0f)`, `pitch ∈ [-90.0f, 90.0f]` (`MAXPITCH = 90.0f`), `ROLLMOVDEF = 0` (`ROLLMOVMAX = 20`), `ROLLEFFDEF = 0` (`ROLLEFFMAX = 30`) `[CITED] source/src/protocol.h:80@13f0d8eea4822dee5c976661218d022be74342e3`, `[CITED] source/src/entity.h:409@13f0d8eea4822dee5c976661218d022be74342e3`, `[CITED] source/src/entity.h:410@13f0d8eea4822dee5c976661218d022be74342e3`, `[CITED] source/src/entity.h:411@13f0d8eea4822dee5c976661218d022be74342e3`, `[CITED] source/src/entity.h:412@13f0d8eea4822dee5c976661218d022be74342e3`, `[CITED] source/src/physics.cpp:895@13f0d8eea4822dee5c976661218d022be74342e3`
- Mouse input mapping: `yaw += dx * cursens`, `pitch -= dy * cursens * (invmouse ? -1 : 1)` with `cursens /= 33.0f * sensitivityscale` (`sensitivity` default `3.0f`) `[CITED] source/src/physics.cpp:901@13f0d8eea4822dee5c976661218d022be74342e3`, `[CITED] source/src/physics.cpp:932@13f0d8eea4822dee5c976661218d022be74342e3`, `[CITED] source/src/physics.cpp:934@13f0d8eea4822dee5c976661218d022be74342e3`, `[CITED] source/src/physics.cpp:935@13f0d8eea4822dee5c976661218d022be74342e3`
- World space is Z-up left-handed (Quake-style). At `yaw = 0, pitch = 0, roll = 0`: `camdir = (0, -1, 0)`, `camright = (1, 0, 0)`, `camup = (0, 0, 1)`. At `yaw = 90, pitch = 0`: `camdir = (1, 0, 0)`. Verified algebraically against `transplayer()` + `readmatrices()` and `physics.cpp:453-461` (`[MEASURED]` residual `<= 1.67e-16` in Python double precision, 4 test poses, headless container).

### Matrix order
In OpenGL column-vector convention, `transplayer()` `[CITED] source/src/rendergl.cpp:595@13f0d8eea4822dee5c976661218d022be74342e3` post-multiplies the current matrix, so a world point $P_w = (x, y, z, 1)^T$ is transformed into camera space by:

$$P_c = M_{\text{view}} P_w = R_z(\text{roll}) \, R_x(-\text{pitch}) \, R_y(\text{yaw}) \, R_x(-90^\circ) \, S(1, -1, 1) \, T(-o_x, -o_y, -o_z) \, P_w$$

In camera space, the camera looks down $-Z_c$, with $+X_c$ right and $+Y_c$ up.
`projmatrix` is created by `glFrustum(-xdist, xdist, -ydist, ydist, nearplane, farplane)` `[CITED] source/src/rendergl.cpp:934@13f0d8eea4822dee5c976661218d022be74342e3` where:
- $a = \text{aspect} = \text{float}(w)/h$ (plus underwater wobble if $o_z < \text{waterlevel} - 0.3$)
- $\text{fovy} = 2 \cdot \operatorname{atan2}(\tan(\text{dynfov}() / 2 \cdot \text{RAD}), a) / \text{RAD}$ (plus underwater wobble if underwater)
- $y_{\text{dist}} = n \tan(\text{fovy}/2 \cdot \text{RAD})$, $x_{\text{dist}} = y_{\text{dist}} \cdot a$, with $n = 0.15$, $f = \lfloor 5 \cdot \text{fog} / 2 \rfloor$.

### Pixel of a world point (forward projection)
1. Transform to clip space: $(x_{\text{clip}}, y_{\text{clip}}, z_{\text{clip}}, w_{\text{clip}})^T = M_{\text{proj}} M_{\text{view}} P_w$ (`mvpmatrix` at `source/src/rendergl.cpp:986`).
2. Perspective divide (valid in front of camera when $w_{\text{clip}} > 0$): $(x_{\text{ndc}}, y_{\text{ndc}}, z_{\text{ndc}}) = (x_{\text{clip}}/w_{\text{clip}}, y_{\text{clip}}/w_{\text{clip}}, z_{\text{clip}}/w_{\text{clip}}) \in [-1, 1]^3$.
3. Viewport map (`glViewport(0, 0, w, h)` at `source/src/main.cpp:494`, OpenGL bottom-left origin):
   - $p_x = \frac{x_{\text{ndc}} + 1}{2} \cdot w$
   - $p_{y,\text{GL}} = \frac{y_{\text{ndc}} + 1}{2} \cdot h$ (top-left image coordinates: $p_{y,\text{img}} = h - p_{y,\text{GL}} = \frac{1 - y_{\text{ndc}}}{2} \cdot h$)
   - Depth buffer value: $d = \frac{z_{\text{ndc}} + 1}{2} \in [0, 1]$.

### Ray through a pixel (reverse / unprojection)
Given pixel $(p_x, p_{y,\text{img}})$ (top-left origin) in a $w \times h$ viewport:
1. Convert to NDC:
   - $x_{\text{ndc}} = \frac{2 p_x}{w} - 1$
   - $y_{\text{ndc}} = 1 - \frac{2 p_{y,\text{img}}}{h}$ (or $\frac{2 p_{y,\text{GL}}}{h} - 1$ if bottom-left origin).
2. Either via `invmvpmatrix` (as `readdepth()` does at `source/src/rendergl.cpp:1007-1010`): unproject $(x_{\text{ndc}}, y_{\text{ndc}}, -1)$ and $(x_{\text{ndc}}, y_{\text{ndc}}, 1)$, divide each by its $w$, and take ray origin $O = \text{camera1->o}$ and normalized direction $D = \widehat{P_{\text{far}} - P_{\text{near}}}$.
3. Or directly from the `readmatrices()` camera basis (`source/src/rendergl.cpp:982-984`) and frustum half-extents:
   - Origin: $O = \text{camera1->o}$
   - Unnormalized direction: $\tilde{D} = \text{camdir} + \bigl(x_{\text{ndc}} \cdot \frac{x_{\text{dist}}}{n}\bigr) \text{camright} + \bigl(y_{\text{ndc}} \cdot \frac{y_{\text{dist}}}{n}\bigr) \text{camup}$
   - Since $\frac{x_{\text{dist}}}{n} = a \tan(\text{fovy}/2 \cdot \text{RAD}) = \tan(\text{dynfov}()/2 \cdot \text{RAD})$ and $\frac{y_{\text{dist}}}{n} = \tan(\text{fovy}/2 \cdot \text{RAD})$, the ray direction is:
     $$D = \operatorname{normalize}\!\Bigl(\text{camdir} + x_{\text{ndc}} \tan\!\bigl(\tfrac{\text{dynfov}()}{2}\,\text{RAD}\bigr)\,\text{camright} + y_{\text{ndc}} \tan\!\bigl(\tfrac{\text{fovy}}{2}\,\text{RAD}\bigr)\,\text{camup}\Bigr)$$

## 2. What the sources disagree about

- `source/src/rendergl.cpp:1055-1056` uses `nearplane = 0.15f`, `farplane = fog*5/2` and horizontal `dynfov()` for the world, while `sethudgunperspective(true)` (`source/src/rendergl.cpp:944-945`) uses `glScalef(1, 1, 0.5f)`, `fovy = 75.0f`, and `nearplane = 0.3f`.
- `source/src/rendergl.cpp:925-930` switches from `glFrustum` to `glOrtho` when `player1->spectatemode == SM_OVERVIEW`.
- `source/src/rendergl.cpp:1048-1049` mutates `fovy` and `aspect` underwater, so the effective camera projection differs from `dynfov()` and `float(w)/h` while `camera1->o.z < waterlevel - 0.3f`.
- `source/src/rendergl.cpp:604` comments `// move from RH to Z-up LH quake style worldspace`; the reflection `glScalef(1, -1, 1)` maps LH Z-up world coordinates into RH OpenGL camera space (`-Z` forward).

## 3. What I looked for and did not find

- A general arbitrary-pixel `worldtoscreen()` or `screentoworld()` helper function in `rendergl.cpp`, `main.cpp`, or `physics.cpp`: only center-crosshair unprojection (`readdepth`) exists. URLs checked:
  - https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendergl.cpp
  - https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/main.cpp
  - https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/physics.cpp
- Note on extra primary headers read to resolve constants cited in the three files above: `source/src/geom.h`, `source/src/tools.h`, `source/src/cube.h`, `source/src/entity.h`, and `source/src/protocol.h` at the same commit `13f0d8eea4822dee5c976661218d022be74342e3`.
