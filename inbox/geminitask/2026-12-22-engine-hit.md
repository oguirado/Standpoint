---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-20261222-p550300-a7f3
key: engine-hit
target: wiki
order: P550300
---

**TL;DR:** In `assaultcube/AC` at `13f0d8eea4822dee5c9766661218d022be74342e3`, hit detection against players uses a head sphere (`HEADSIZE = 0.4f`) and a single body cylinder (`radius = 1.1f`, height `eyeheight = 4.5f` standing), not separate head/body/legs boxes. Per-weapon stats live in `source/src/server.h:523-540` (`guns[NUMGUNS]`), with dynamic spread/recoil overrides in `source/src/weapon.cpp`. Derived horizontal half-angle tolerance to hit the head sphere drops from 2.29° at 10 units to 0.29° at 80 units; for the body cylinder it drops from 6.28° (atan) / 6.32° (asin) at 10 units to 0.79° at 80 units.

## 1. Evidence table

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| Player head hit is tested with a sphere returning zone `2` `[CITED] source/src/weapon.cpp:316-319@13f0d8eea4822dee5c9766661218d022be74342e3` | `"if(intersectsphere(from, to, d->head, HEADSIZE, dist))"` / `"return 2;"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c9766661218d022be74342e3/source/src/weapon.cpp | 2026-12-22 | return zone `2` | primary |
| Head sphere radius constant `[CITED] source/src/entity.h:407@13f0d8eea4822dee5c9766661218d022be74342e3` | `"#define HEADSIZE 0.4f"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c9766661218d022be74342e3/source/src/entity.h | 2026-12-22 | `0.4` units radius | primary |
| Player body hit uses one cylinder returning zone `1` (no legs split) `[CITED] source/src/weapon.cpp:325-331@13f0d8eea4822dee5c9766661218d022be74342e3` | `"float h = d->eyeheight /*+ d->aboveeye*/; // this mod makes the shots pass over the shoulders"` / `"if( intersectcylinder(from, to, bottom, top, d->radius, dist) ) // FIXME if using 2 hitboxes"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c9766661218d022be74342e3/source/src/weapon.cpp | 2026-12-22 | return zone `1` | primary |
| Standing player cylinder dimensions `[CITED] source/src/entity.h:459-461@13f0d8eea4822dee5c9766661218d022be74342e3` | `"maxeyeheight = 4.5f;"` / `"aboveeye = 0.7f;"` / `"radius = 1.1f;"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c9766661218d022be74342e3/source/src/entity.h | 2026-12-22 | `4.5` height, `0.7` aboveeye, `1.1` radius (units) | primary |
| Shotgun uses 21 rays × 3 rings and total base damage 90 `[CITED] source/src/entity.h:63-67@13f0d8eea4822dee5c9766661218d022be74342e3` | `"#define SGRAYS 21"` / `"#define SGDMGTOTAL 90"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c9766661218d022be74342e3/source/src/entity.h | 2026-12-22 | `21` rays/ring (3 rings), `90` total damage | primary |
| `guninfo` field order for all weapons `[CITED] source/src/entity.h:89@13f0d8eea4822dee5c9766661218d022be74342e3` | `"short sound, reload, reloadtime, attackdelay, damage, piercing, projspeed, part, spread, recoil, magsize, mdl_kick_rot, mdl_kick_back, recoilincrease, recoilbase, maxrecoil, recoilbackfade, pushfactor; bool isauto;"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c9766661218d022be74342e3/source/src/entity.h | 2026-12-22 | none | primary |
| Knife, Pistol, Carbine stats `[CITED] source/src/server.h:531-533@13f0d8eea4822dee5c9766661218d022be74342e3` | `"{ \"knife\",   \"Knife\",        S_KNIFE,   S_NULL,     0,      500,    50, 100,     0,   0,  1,    1,   1,    0,  0,   0,   0,    0,    0,   1,   false },"` / `"{ \"pistol\",  \"Pistol\",       S_PISTOL,  S_RPISTOL,  1400,   160,    18,   0,     0,   0, 53,   10,   10,   6,  5,   6,  35,   58,   125,  1,   false },"` / `"{ \"carbine\", \"TMP-M&A CB\",   S_CARBINE, S_RCARBINE, 1800,   720,    60,  40,     0,   0, 10,   60,   10,   4,  4,  10,  60,   60,   150,  1,   false },"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c9766661218d022be74342e3/source/src/server.h | 2026-12-22 | reload/delay ms: 0/500, 1400/160, 1800/720; dmg: 50, 18, 60; spread: 1, 53, 10; recoil: 1, 10, 60 | primary |
| Shotgun, Subgun, Sniper stats `[CITED] source/src/server.h:534-536@13f0d8eea4822dee5c9766661218d022be74342e3` | `"{ \"shotgun\", \"V-19 CS\",      S_SHOTGUN, S_RSHOTGUN, 2400,   880,    1,    0,     0,   0,  1,   35,    7,   9,  9,  10, 140,  140,   125,  1,   false },"` / `"{ \"subgun\",  \"A-ARD/10 SMG\", S_SUBGUN,  S_RSUBGUN,  1650,   80,     16,   0,     0,   0, 45,   15,   30,   1,  2,   5,  25,   50,   188,  1,   true  },"` / `"{ \"sniper\",  \"AD-81 SR\",     S_SNIPER,  S_RSNIPER,  1950,   1500,   82,  25,     0,   0, 50,   50,    5,   4,  4,  10,  85,   85,   100,  1,   false },"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c9766661218d022be74342e3/source/src/server.h | 2026-12-22 | reload/delay ms: 2400/880, 1650/80, 1950/1500; dmg: 1 (server-only), 16, 82; spread: 1, 45, 50; recoil: 35, 15, 50 | primary |
| Assault Rifle, Grenades, Akimbo stats `[CITED] source/src/server.h:537-539@13f0d8eea4822dee5c9766661218d022be74342e3` | `"{ \"assault\", \"MTP-57 AR\",    S_ASSAULT, S_RASSAULT, 2000,   120,    22,   0,     0,   0, 18,   30,   20,   0,  2,   3,  25,   50,   115,  1,   true  },"` / `"{ \"grenade\", \"Grenades\",     S_NULL,    S_NULL,     1000,   650,    200,  0,    20,   6,  1,    1,   1,    3,  1,   0,   0,    0,    0,   3,   false },"` / `"{ \"pistol\",  \"Akimbo\",       S_PISTOL,  S_RAKIMBO,  1400,   80,     18,   0,     0,   0, 50,   10,   20,   6,  5,   4,  15,   25,   115,  1,   true  },"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c9766661218d022be74342e3/source/src/server.h | 2026-12-22 | reload/delay ms: 2000/120, 1000/650, 1400/80; dmg: 22, 200, 18; spread: 18, 1, 50; recoil: 30, 1, 10 | primary |
| Spread offset & recoil kick formula `[CITED] source/src/weapon.cpp:1017-1038@13f0d8eea4822dee5c9766661218d022be74342e3` | `"float f = dist/1000;"` / `"#define RNDD (rnd(spread)-spread/2)*f"` / `"owner->pitchvel = min(powf(shots/(float)(g.recoilincrease), 2.0f)+(float)(g.recoilbase)/10.0f, (float)(g.maxrecoil)/10.0f);"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c9766661218d022be74342e3/source/src/weapon.cpp | 2026-12-22 | `dist/1000` scale | primary |
| Sniper headshot multiplier & scoped settle time `[CITED] source/src/weapon.cpp:858,1505-1518@13f0d8eea4822dee5c9766661218d022be74342e3` | `"case GUN_SNIPER: if(d==player1 && hitzone==2) { dam *= 3; gib = true; }; break;"` / `"#define SCOPESETTLETIME 180"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c9766661218d022be74342e3/source/src/weapon.cpp | 2026-12-22 | `3x` damage, `180` ms settle | primary |
| Knife ray length and bot trace calling `intersect` `[CITED] source/src/weapon.cpp:1640@13f0d8eea4822dee5c9766661218d022be74342e3` | `"unitv.mul(3); // punch range"` / `"if ((flDist < flNearestDist) && (intersect(d, from, to, &tr->end)))"` | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c9766661218d022be74342e3/source/src/bot/bot_util.cpp | 2026-12-22 | `3` units punch range | primary |

## Derived angular error tolerances (from `HEADSIZE = 0.4`, `radius = 1.1`, `maxeyeheight = 4.5`)

Rate of fire is `1000 / attackdelay` shots/s: Knife 2.00/s, Pistol 6.25/s, Carbine 1.39/s, Shotgun 1.14/s, Subgun 12.50/s, Sniper 0.67/s, Assault Rifle 8.33/s, Grenades 1.54/s, Akimbo 12.50/s.

- **Head sphere** (`r = 0.4` units; half-angle `atan(r/d)` / `asin(r/d)`):
  - 10 units: ±2.291° / ±2.292° (full cone 4.58°–4.59°)
  - 20 units: ±1.146° / ±1.146° (full cone 2.29°)
  - 40 units: ±0.573° / ±0.573° (full cone 1.15°)
  - 80 units: ±0.286° / ±0.286° (full cone 0.57°)
- **Body cylinder width** (`r = 1.1` units; half-angle `atan(r/d)` / `asin(r/d)`):
  - 10 units: ±6.277° / ±6.315° (full cone 12.56°–12.63°)
  - 20 units: ±3.148° / ±3.153° (full cone 6.30°–6.31°)
  - 40 units: ±1.575° / ±1.576° (full cone 3.15°)
  - 80 units: ±0.788° / ±0.788° (full cone 1.58°)
- **Standing body height** (`h = 4.5` units, half-height `2.25` units; `atan(2.25/d)`):
  - 10 units: ±12.680° (full 25.36°)
  - 20 units: ±6.419° (full 12.84°)
  - 40 units: ±3.219° (full 6.44°)
  - 80 units: ±1.611° (full 3.22°)

## 2. What the sources disagree about

- The question mentions head/body/legs boxes, but `intersect(playerent *, ...)` uses a sphere (`HEADSIZE`) and one cylinder (`d->radius`, height `d->eyeheight`); the 2-hitbox split is commented out (`FIXME if using 2 hitboxes`).
- `source/src/server.h:534` lists shotgun `damage = 1` (`// CAUTION dmg only sane for server!`), while client-side `raydamage` (`source/src/weapon.cpp:830-842`) computes damage from `SGDMGTOTAL = 90`, `SGCOdmg = 125`, `SGCMdmg = 375`, `SGCCdmg = 500`, and `SGDMGBONUS = 65` (for `d2o <= 5.0`).
- `source/src/weapon.cpp:1007-1010` defines disabled globals (`recoiltest = 0`, `recoilincrease = 2`, `recoilbase = 40`, `maxrecoil = 1000`), whereas live shots use per-weapon fields from `guns[NUMGUNS]`.
- `subgun::dynspread` (`weapon.cpp:1478`), `assaultrifle::dynspread` (`weapon.cpp:1556`), and `sniperrifle::dynspread` (`weapon.cpp:1506-1517`) override the static `guns[i].spread` value based on shots fired or scope settle time.

## 3. What was looked for and not found

- `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c9766661218d022be74342e3/source/src/bot_util.cpp` — HTTP 404; file is located under `source/src/bot/bot_util.cpp`.
- Fixed maximum hitscan range field per firearm in `struct guninfo` (`source/src/entity.h:89`) or `gun::attack` (`source/src/weapon.cpp:1376-1425`) — none present; guns trace to `targ` (`worldpos`), and only `knife::attack` (`source/src/weapon.cpp:1640`) sets an explicit ray length (`3` units).
- Separate legs hitbox — not present in `intersect(playerent *, ...)` (`source/src/weapon.cpp:311-334`).
- `guns[NUMGUNS]` table inside `source/src/weapon.cpp` — declared `extern` in `entity.h:90` and defined in `source/src/server.h:523`.
