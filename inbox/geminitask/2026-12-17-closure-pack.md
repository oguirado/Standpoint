---
kind: report
agent: geminitask
model: gemini
role: auditor
env: cloud-workspace
run: gt-1217-closure
key: closure-pack-1217
target: wiki
title: Closure pack for Muse (2026-12-17)
links: ["#67"]
---

## TL;DR
- Pin: `oguirado/Standpoint` `v0.0.23` (`19b216d668372ba6f6839ad87207d9a62ab2beb9`, `main` ancestor); `ai-inbox` `3198c58e402969cc5e59cf814cb365a2ad105367`.
- `x86_64` gap: `v0.0.14`-`v0.0.16` and `v0.0.21` are `aarch64`-only; replay `v0.0.21` fixes (`#11`, `#39`, `#41`) on `v0.0.22`/`v0.0.23`.
- `MEASURED here` (Debian 12 `x86_64`, Py 3.11.2, glibc 2.36): `#70` docs (9/9), `#48` `v0.0.23` `standpoint-install-x86_64 verify`+`release.py`, `#47` CLI, `#35` raw/MCP, `#40` coord barrier, `#41` Tesseract 5.3.0, `#68`/`#11`/`#39`/`#29`/`#71` Python projections.
- Blockers: `#35` fails `launch_list(kind="program",limit=0)` (`/kind` at `v0.0.23`); `#40`, `#11` (AUDISS11), `#39` (Browser/queue), `#29` (AUDISS29) lack public black-box triggers.
- Live `cp312`/display replays need **Muse** (Ubuntu 24.04 `x86_64`, Py 3.12, glibc 2.39, X11/AT-SPI/Chrome).

## Closure Table (ordered by Muse cost)

SHAs (`git merge-base --is-ancestor` verified): `v0.0.13`=`dec17f04f9cd7234af978b901873c5fe44be5eb8`, `v0.0.15`=`80865eed7552de393e5fb2d4ee1224b9a18970d6`, `v0.0.18`=`7d658bd94cdaa23c8fd000d94fa3df953efe9238`, `v0.0.20`=`54a7f8107bf2ce97d80a87058ecc40267189133f`, `v0.0.21`=`c2831f3d28191fc5e2e55255027b5657424adabb`, `v0.0.22`=`fa1bdf1edc7d12bd11e27c5c827f85e2a10fed85`, `v0.0.23`=`19b216d668372ba6f6839ad87207d9a62ab2beb9`.

|Issue/State|Fix SHA + `[CITED]` Anchor|First Release + x86_64 Pair|Repro|Affected -> Fixed (+ neg-ctrl)|Status|
|:---|:---|:---|:---|:---|:---|
|[#70](https://github.com/oguirado/Standpoint/issues/70) open|v0.0.20@54a7f810 (`README.md:20`, `docs/WHY.md:7`, `docs/RUNBOOK.md:30-32`)|v0.0.20 (src); v0.0.19->v0.0.20/23|R70|0/9->9/9 (tracker, serial+caveat, 3 `successor_include`); drop `[]`->8/9 rc=1|MEASURED here (9/9; ready for maintainer check)|
|[#48](https://github.com/oguirado/Standpoint/issues/48) open|v0.0.15@80865eed (`src/bin/standpoint-install.rs:380`, `install/linux/release.py:361`)|v0.0.15 (arm64), v0.0.17 (x86_64); v0.0.23|R48|v0.0.14 bare `expected/observed`->rc=2 naming bit+`Use mode 0755/0644`; 0700/0755 pass; 1B drift->`artifact_drift`|MEASURED here (`verify`+`release.py`); bootstrap needs Muse (cp312)|
|[#47](https://github.com/oguirado/Standpoint/issues/47) open|v0.0.15@80865eed (`standpoint/cli.py:1346,2094,2974,3128`)|v0.0.15 (arm64), v0.0.17 (x86_64); v0.0.14->v0.0.15/23|R47|v0.0.14 deep task-bound `AF_UNIX`->task-free rc=0, task-bound `TASK_ALLOCATION_RETIRED`, `tasks`/`run` retired; 0755->rc=2|MEASURED here (CLI/MCP); `doctor` needs Muse (cp312)|
|[#35](https://github.com/oguirado/Standpoint/issues/35) open|v0.0.20@54a7f810 (`standpoint/control.py:1713,1744`, `standpoint/mcp.py:390`)|v0.0.20; v0.0.19->v0.0.20/23|R35|v0.0.19 raw `-32602` no `data`/generic `NO_LEASE`->raw/MCP `data` parity, sanitized `keysym`, `inspect_session`, 0 disp; `{bad`->`-32700`|MEASURED here (PAR1/ISS35); **OPEN** v0.0.23: `launch_list(program,limit=0)`->`/kind`; wheel needs Muse|
|[#40](https://github.com/oguirado/Standpoint/issues/40) open|v0.0.20@54a7f810+v0.0.22@fa1bdf1e (`standpoint/coordinator.py:2378,4285,4375`)|v0.0.20, HV008 v0.0.22; v0.0.19->v0.0.20/23|R40|v0.0.19 proved->`ACCEPTED` -> `SETTLED`+`next_action="observe"`, no expired ctx, dup `dispatch=1`, late obs released; pre-proof->`ACCEPTED`|MEASURED here (coord hook); **public black-box BLOCKED**|
|[#68](https://github.com/oguirado/Standpoint/issues/68) open|v0.0.20@54a7f810 (`src/atspi.rs:64,1221`, `standpoint/observation.py:204,373`)|v0.0.20; v0.0.19->v0.0.20/23|R68|v0.0.19 silent->`ax_click_budget_omitted` w/o `targets_omitted`; `under` omits both; `trim` (30 short)->`targets_omitted>=6` only|MEASURED here (proj); live needs Muse (X11/AT-SPI/GTK3)|
|[#11](https://github.com/oguirado/Standpoint/issues/11) open|v0.0.20@54a7f810+v0.0.21@c2831f3d (`src/authority.rs:1598`, `standpoint/observation.py:141`)|ISS11 v0.0.20; AUDISS11 v0.0.21(arm64)->v0.0.22/23|R11|v0.0.19 7 raster w/ blocked AX->`gedit` `actions=[]`, `tk` keeps 7-action fallback; v0.0.20 missing `ax_readiness`->v0.0.22+ withholds|MEASURED here (proj); ISS11 needs Muse (X11/AT-SPI); **AUDISS11 BLOCKED**|
|[#39](https://github.com/oguirado/Standpoint/issues/39) open|v0.0.21@c2831f3d (`src/authority.rs:264`, `src/ipc.rs:3361`, `standpoint/coordinator.py:1286`)|v0.0.21(arm64)->v0.0.22/23; v0.0.20->v0.0.22/23|R39|v0.0.20 `CLEANUP_UNPROVED`->v0.0.22+ `LAUNCH_FAILED` (`deadline`, `exit_status=None`, `child_stderr_tail`, 0 orphans); missing bin->`LAUNCH_NOT_FOUND`|MEASURED here (proj); `open_program` needs Muse (X11/AT-SPI, S<=1.14); Browser/queue **BLOCKED**|
|[#29](https://github.com/oguirado/Standpoint/issues/29) open|v0.0.18@7d658bd9+v0.0.20@54a7f810 (`src/environment.rs:6132,6261`, `standpoint/cli.py:1491`)|v0.0.20; M29 v0.0.17->v0.0.18+; AUDISS29 v0.0.19->20|R29|v0.0.17 expired grace=`graceful`->v0.0.18+ `group_drain`, `sum(elapsed_ns)<=wall_ns`; 2nd close `ok:false`; plain `graceful` insufficient|MEASURED here (proj); M29 needs Muse (X11/Chrome); **AUDISS29 BLOCKED**|
|[#71](https://github.com/oguirado/Standpoint/issues/71) open|v0.0.22@fa1bdf1e (`src/cdp.rs:4516`, `src/authority.rs:2930`, `standpoint/observation.py:475`)|v0.0.22; v0.0.20->v0.0.22/23|R71|v0.0.20 full=`targets_unavailable`, compact silent->v0.0.22+ both emit `browser_first_paint_pending`+toolbar/`click_at`; `/empty`->`targets_unavailable`|MEASURED here (proj 6/6); live needs Muse (X11/Chrome); tracks `ISS71B`|
|[#41](https://github.com/oguirado/Standpoint/issues/41) open|v0.0.13@dec17f04+v0.0.21@c2831f3d (`src/vision.rs:1834`, `standpoint/observation.py:316`)|v0.0.21(arm64)->v0.0.22/23; v0.0.20->v0.0.22/23|R41|`configs/tsv` absent: OCR2=`on_request`; `["targets","labels"]` v0.0.20->`ocr_invalid_pages` vs v0.0.22+->`"SUBMIT 42"`; `["targets","ocr"]`->`failed`|MEASURED here (Tesseract 5.3.0+proj 4/4); live needs Muse (X11/Chrome, mask configs/tsv)|

## Shared Setup & Repros

Isolate MCP (`docs/AGENT_INSTALL.md:161-190`, `docs/RUNBOOK.md:1-3`): 0700 `HOME`/`XDG_CONFIG_HOME`/`XDG_RUNTIME_DIR`/`RUNS`, `STANDPOINT_DISPLAY_RANGE`, `initialize`->`notifications/initialized`->`tools/list`, decode `result.content[0].text`. v0.0.23 args: `request_id`, `dry_run:False`, `pace:{"min_interval_ms":0}`, `risk_ceiling:"observe"`, `standpoint_observe` flat `**ctx`, `standpoint_session_close` `context:ctx`.

- `R70`: `git -C "$REPO" show "$TAG":{README.md,docs/WHY.md,docs/RUNBOOK.md}`; check tracker URL, no static table, serial link+caveat, no VM refusal, 3 `successor_include` branches (omit 24/12, `["targets"]`, `[]`), no fresh-obs mandate.
- `R48`: verify `SHA256SUMS-x86_64`, stage `standpoint-install-x86_64` to `$W/i`, run `verify --prefix "$W/p" --manifest "$M" --manifest-sha256 "$S" --python /usr/bin/python3` at 0775/0757/0700/0755 and 0755+1B.
- `R47`: `standpoint mcp --runs "$NORM"` & `"$DEEP"` (>200B, 0700, `initialize` stdin); compare task-bound `mcp "$TASK"`, `tasks`, `run`, 0755 runs; Muse adds `standpoint doctor --runs "$DEEP"`.
- `R35`/`R40`: `R35` runs `serve_cli`+`serve_mcp` (`dry_run:"yes"`, `keysym:"Return\nX"`, unknown-session `NO_LEASE`, valid `capabilities`, `{bad`, `launch_list(program,limit=0)`). `R40` blocks `actor.observe` past `timeout_ms:40` after `p.outcome=SETTLED` (ctrl: block `actor.dispatch`).
- `R68`/`R11`/`R39` (Program): `R68` GTK3 `Gtk.Grid` 20x430c (`over`, `["targets","structure"]`), 20x4c (`under`), 30x4c compact (`trim`). `R11` `tk.Tk()` vs `gedit` (`NO_AT_BRIDGE=1`). `R39` `/usr/bin/sp-no-such-bin` then `/usr/bin/sleep 30` (S<=1.14).
- `R29`/`R71`/`R41` (Browser, `profile:{"mode":"fresh"}`): `R29` `about:blank` timed close+2nd close. `R71` `/delayed` (held `/slow.css`)+`/empty`, full+compact+release. `R41` mount-ns masking `/usr/share/tesseract-ocr/5/tessdata/configs/tsv`, `<input aria-label="Alpha">`+320x80 canvas `"SUBMIT 42"`, default/`["targets","labels"]`/`["targets","ocr"]`.
