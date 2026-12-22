---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: gt-20261222-p550500
key: engine-motion
target: wiki
order: P550500
---

In `assaultcube/AC` at commit `13f0d8eea4822dee5c976661218d022be74342e3`, player motion runs on a fixed 200 Hz (`5 ms`) physics step (`PHYSFRAMETIME`), with `playerent::maxspeed = 16.0f` cubes/s (contradicting the `entity.h:129` comment saying `24`). Velocity blends toward the input vector via `fpsfric = max(friction/curtime*20.0f, 1.0f)` rather than a separate acceleration constant in cubes/s². Remote players are extrapolated with `moveplayer(d, 1, false)` and linearly blended from `deltapos` over `smoothmove` (default `75 ms`) when within `smoothdist` (default `8`).

## Findings

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| Player base `maxspeed` in constructor | `"maxspeed = 16.0f;"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/entity.h#L462 | 2026-12-22 | `16.0` cubes/s | primary |
| Per-step speed scaling (land, water, crouch, fly) | `"const float speed = curtime/(water ? 2000.0f : 1000.0f)*pl->maxspeed*(crouching && pl->state != CS_EDITING ? chspeed : 1.0f)*(pl==player1 && isfly ? flyspeed : 1.0f);"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/physics.cpp#L449 | 2026-12-22 | `1000.0` ms/s land, `2000.0` ms/s water | primary |
| Crouch speed factor and eye-height resize velocity | `"float chspeed = (pl->onfloor || pl->onladder || !pl->crouchedinair) ? 0.4f : 1.0f;"` / `"const float crouchspeed = 0.6f;"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/physics.cpp#L446 | 2026-12-22 | `0.4` factor, `0.6` eyeheightvel | primary |
| Strafe input adds perpendicular unit vector to move direction | `"d.x += (float)(pl->strafe*cosf(RAD*(pl->yaw-180)));"` / `"d.y += (float)(pl->strafe*sinf(RAD*(pl->yaw-180)));"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/physics.cpp#L464 | 2026-12-22 | none | primary |
| Friction constants and `fpsfric` per-step blending | `"const float friction = water ? 20.0f : (pl->onfloor || isfly ? 6.0f : (pl->onladder ? 1.5f : 30.0f));"` / `"const float fpsfric = max(friction/curtime*20.0f, 1.0f);"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/physics.cpp#L450 | 2026-12-22 | `6.0` floor/fly, `20.0` water, `1.5` ladder, `30.0` air | primary |
| Velocity update (acceleration + friction combined) | `"pl->vel.mul(fpsfric-1.0f);"` / `"pl->vel.add(d); pl->vel.div(fpsfric);"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/physics.cpp#L469 | 2026-12-22 | none | primary |
| Jump upward impulse and double-jump velocity boost | `"pl->vel.z = 2.0f; // physics impulse upwards"` / `"pl->vel.mul(1.25f / max(pl->vel.magnitudexy() / curfullspeed, 1.0f));"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/physics.cpp#L522 | 2026-12-22 | `2.0` vel.z, `1.25` multiplier (`< 250` ms) | primary |
| Gravity drop formula (separate from `vel.z`) | `"const float gravity = 20.0f;"` / `"float dropf = (gravity-1)+pl->timeinair/15.0f;"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/physics.cpp#L558 | 2026-12-22 | `20.0` gravity (`5` water, `0` ladder) | primary |
| Fixed physics tick rate and frame time | `"const int PHYSFPS = 200;"` / `"const int PHYSFRAMETIME = 1000 / PHYSFPS;"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/physics.cpp#L775 | 2026-12-22 | `200` Hz, `5` ms | primary |
| Physics step scheduling and offline cap | `"physframetime = clamp((PHYSFRAMETIME*gamespeed)/100, 1, PHYSFRAMETIME);"` / `"if(!multiplayer(NULL) && physsteps > 1000) physsteps = 1000;"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/physics.cpp#L786 | 2026-12-22 | `1`–`5` ms, `1000` steps cap | primary |
| Smoothing window and distance threshold defaults | `"VARP(smoothmove, 0, 75, 100);"` / `"VARP(smoothdist, 0, 8, 16);"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/clientgame.cpp#L536 | 2026-12-22 | `75` ms (`0`–`100`), `8` units (`0`–`16`) | primary |
| Remote player extrapolation and linear delta blend | `"moveplayer(d, 1, false);"` / `"float k = 1.0f - float(lastmillis - d->smoothmillis)/smoothmove;"` | https://github.com/assaultcube/AC/blob/13f0d8eea4822dee5c976661218d022be74342e3/source/src/clientgame.cpp#L547 | 2026-12-22 | `1` substep (vs `10` local) | primary |

## What the sources disagree about

- `entity.h:129` comment states `float maxspeed; // cubes per second, 24 for player`, whereas `entity.h:462` assigns `maxspeed = 16.0f;` in `playerent` and `physics.cpp:565` guards `if(pl->maxspeed-16.0f>0.5f) pl += 0xF0F0;`.
- `physics.cpp:446` applies `chspeed = 0.4f` on floor/ladder or when not crouched in air, while `physics.cpp:541-542` adds `pl->vel.z += 0.3f` on air crouch and `physics.cpp:733` scales recoil pitch velocity by `0.75f` when crouching.
- `physics.cpp:425-427` computes physical gravity (`9.81f / 4`) only for `ENT_BOUNCE`, while player entities use `"fake physics"` (`physics.cpp:440`) with `gravity = 20.0f` and `dropf = (gravity-1)+pl->timeinair/15.0f` (`physics.cpp:558-559`).

## What was looked for and not found

- A separate acceleration constant in units/s² or explicit normalization of combined forward + strafe input vectors: not present in `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/physics.cpp` (only `fpsfric` blending at lines 450–451 and 469–471).
- Separate strafe speed distinct from forward `maxspeed`: not present in `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/physics.cpp` (both multiply by the same `speed` at lines 449 and 473).
- Server-side lag compensation or Hermite/spline interpolation between network messages: not present in `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/clients2c.cpp` or `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/clientgame.cpp` (only `deltapos` linear fade over `smoothmove` ms in `predictplayer` and `parsepositions`).
