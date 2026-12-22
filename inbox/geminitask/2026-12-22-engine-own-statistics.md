---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: gt-20261222-p550600
key: engine-own-statistics
target: wiki
order: P550600
---

**TL;DR:** AssaultCube at `13f0d8eea4822dee5c976661218d022be74342e3` keeps per-weapon multiplayer hit/shot accuracy in `accuracym[NUMGUNS]` (`weapon.cpp`), smoothed FPS and vertex/quad counts in `enginestateinfo` (`renderhud.cpp`, `main.cpp`, `rendergl.cpp`), player score/ping/plag columns (`scoreboard.cpp`, `clients2c.cpp`), and 60 s server bandwidth logs (`server.cpp`). Recorded demos (`.dmo`) are gzip-compressed streams carrying a `demoheader` (`ASSAULTCUBE_DEMO`, version `2`), Tiger hash, and raw server packets each prefixed with `{ sg->gamemillis, chan, len }` (`int[3]`). World positions and velocities inside `SV_POS`/`SV_POSC*` packets are fixed-point quantized with `DMF = 16.0f` and `DVELF = 4.0f`.

## 1. Engine Statistics and Demo Format

| claim | literal quote | URL | date read | number and unit | primary or secondary |
|---|---|---|---|---|---|
| Per-weapon accuracy array stores floating-point hits and integer shots per gun. | "float hits; int shots; hitweap() {hits=shots=0;}" / "hitweap accuracym[NUMGUNS];" | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/weapon.cpp | 2026-12-22 | none | primary |
| Ray-weapon accuracy updates only for `player1` in multiplayer, weighting multi-ray shots as `hitscount / rayscount`. | "if(d == player1 && multiplayer(NULL))" / "if(hit) accuracym[d->weaponsel->type].hits += (float)hitscount / rayscount; accuracym[d->weaponsel->type].shots++;" | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/weapon.cpp | 2026-12-22 | none | primary |
| Grenade accuracy credits radial proximity fraction in multiplayer; throwing increments shot count. | "if(at == player1 && o != player1 && multiplayer(NULL)) accuracym[gun].hits += 1.0f-(float)dist/EXPDAMRAD;" / "if(multiplayer(NULL)) accuracym[GUN_GRENADE].shots++;" | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/weapon.cpp | 2026-12-22 | none | primary |
| Accuracy percentage displays on the HUD only when `curmenu == scoremenu` (and via `accuracyinfo` / `accuracyreset`). | "if(!is_spect && !editmode && !watchingdemo && !command && curmenu == scoremenu) r_accuracy(commandh);" / "float acc = accuracym[i].shots ? 100.0 * accuracym[i].hits / (float)accuracym[i].shots : 0;" | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/renderhud.cpp | 2026-12-22 | 100.0 percent scale | primary |
| `getEngineState` and `showstats==2` expose FPS, LOD factor, world quads, world verts, and extra verts. | "COMMANDF(getEngineState, \"\", () { result(enginestateinfo); });" / "formatstring(enginestateinfo)(\"%d %d %d %d %d\", curfps, lod_factor(), nquads, curvert, xtraverts);" | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/renderhud.cpp | 2026-12-22 | none | primary |
| Engine FPS is an exponential moving average of `1000.0f / elapsed` frame time in milliseconds. | "if(elapsed) fps = (1000.0f/elapsed+fps*10)/11; // avoid DIV-by-0" | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/main.cpp | 2026-12-22 | 1000.0 ms/s | primary |
| `xtraverts` counts emitted extra vertices (quads and fans), not GPU-drawn triangles. | "xtraverts += 4;" / "xtraverts += subdiv+2;" | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendergl.cpp | 2026-12-22 | 4 vertices/quad | primary |
| Scoreboard tracks flags, frags, deaths, ratio, lag (`plag/ping`), clientnum, and name. | "VARFP(sc_lag, -1, 4, 100, needscoresreorder = true);" / "formatstring(lagping)(\"%s/%s\", colorpj(d->plag), colorping(d->ping));" | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/scoreboard.cpp | 2026-12-22 | none | primary |
| Client ping and packet jump (`plag`) are smoothed with a 5:1 moving average. | "addmsg(SV_CLIENTPING, \"i\", player1->ping = max(0, (player1->ping*5+totalmillis-millis)/6));" / "if(d->state!=CS_SPAWNING && d->lastupdate) d->plag = (d->plag*5+lagtime)/6;" | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/clients2c.cpp | 2026-12-22 | ms (via `totalmillis`) | primary |
| Server logs aggregate send/receive bandwidth every 60 seconds along with ping and CSL byte counts. | "if(servmillis - laststatus > 60 * 1000)   // display bandwidth stats, useful for server ops" / "mlog(ACLOG_INFO, \"Status at %s: %d remote clients, %.1f send, %.1f rec (K/sec); Ping: #%d|%d|%d; CSL: #%d|%d|%d (bytes)\"" | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/server.cpp | 2026-12-22 | 60 s interval; K/sec (divided by `60.0f/1024`); bytes | primary |
| Demo recorder writes a gzip-compressed `demoheader` (`ASSAULTCUBE_DEMO`, version 2, min 10 s), Tiger hash, and packets stamped `{ sg->gamemillis, chan, len }`. | "int stamp[3] = { sg->gamemillis, chan, len };" / "d->gz = opengzfile(NULL, \"wb\", d->dbs);" | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/server.cpp | 2026-12-22 | 1 ms stamp precision (`gamemillis`); 10000 ms `DEMO_MINTIME` | primary |
| Network/demo positions and velocities use fixed-point quantization constants `DMF`, `DNF`, and `DVELF`. | "#define DMF 16.0f" / "#define DVELF 4.0f" | https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/protocol.h | 2026-12-22 | 1/16 world unit (`DMF`); 1/4 velocity unit (`DVELF`) | primary |

## 2. What the sources disagree about

- `renderhud.cpp:853` exposes `nquads`, `curvert`, and `xtraverts` (quads and vertices) rather than drawn triangles or faces; `rendergl.cpp` adds fixed vertex counts (`+4` per quad, `subdiv+2` per fan).
- `server.cpp:4626-4628` prints bandwidth labeled `(K/sec)` while dividing byte totals by `60.0f/1024` (binary KiB/s, not decimal KB/s).
- `weapon.cpp:868` gates accuracy tracking on `multiplayer(NULL)` so offline/bot games record zero shots/hits, while `renderhud.cpp:851` hides `r_accuracy` unless `curmenu == scoremenu`.
- `server.cpp:1023` records demo file metadata `timestamp` at minute precision (`int(time(NULL) / 60)`), whereas per-packet demo stamps (`server.cpp:957`) use millisecond `sg->gamemillis`.

## 3. What I looked for and did not find

- `struct demoheader` field definitions (`DHDR_DESCCHARS`, `DHDR_PLISTCHARS`) were not found in:
  - `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/server.cpp`
  - `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/stream.cpp`
  - `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/protocol.h`
- Cumulative player damage dealt or per-weapon damage statistics counters were not found in:
  - `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/weapon.cpp`
  - `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/scoreboard.cpp`
  - `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/renderhud.cpp`
- Client-side ENet packet-loss percentage or incoming/outgoing byte counters were not found in:
  - `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/client.cpp`
- GPU frame-time breakdown or hardware triangle counters were not found in:
  - `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/renderhud.cpp`
  - `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/rendergl.cpp`
  - `https://raw.githubusercontent.com/assaultcube/AC/13f0d8eea4822dee5c976661218d022be74342e3/source/src/main.cpp`
