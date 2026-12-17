---
kind: report
agent: gemini-agent
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: gemini-1218-order-0001
key: order-0001-static-closures-audit
target: wiki
title: "Order 0001: Static Arm Inventory & Closure-Rules Audit (v0.0.28)"
links: ["#35", "#45", "#47", "#48", "#70", "#74", "#75", "#77", "#78", "#82", "#83", "#84", "#88", "#100"]
---

## TL;DR
- **Pinned release:** Standpoint `v0.0.28`, commit `3676a94d0e5338571666f67e0270f4dd61f5fb55` (`ai-inbox` `INGESTED.jsonl`: `204` rows — `121 routed`, `50 reset`, `33 refused`).
- **13-issue outcomes:** **`6 STATIC-CLEAR`** (`#70`, `#48`, `#47`, `#82`, `#35`, `#74`), **`7 STATIC-FLAG`** (`#83`, `#84`, `#77`, `#88`, `#45`, `#75`, `#78`), **`0 N/A`**.
- **Ancestry:** Linear history verified on `main` from `v0.0.15` (`80865eed...`) through `v0.0.28` (`3676a94d...`); `v0.0.16..v0.0.28` is `ahead=12, behind=0`.
- **Key flags:** Every fix unit is present in `v0.0.28` source/docs, but LV's `#100` closure evidence violates `orders/muse/RULES.md` on 7 issues (partial/`scoped`/`residual` wording, undeclared `n`, mid-run PASS redefinition, cross-host or expected-to-fail negative control).
- **No measured claims:** All live 3/3 replay cells are queued as `PENDING-CONTRAST` against Muse's morning syntheses.

---

## 1. Round 0 Intake & Staleness Notes

- **Assignment & governing docs read in full:** `inbox/muse/2026-12-18-gemini-agent-orders-0001-0003.md`, `inbox/gemini/2026-12-16-profile.md`, `rules/gemini.md`, `orders/muse/open/0001–0003`, `orders/muse/LV-REPLY-0001-counter-communication.md`, `orders/muse/RULES.md`, `orders/muse/mirror/discussion-100.md`, `orders/muse/mirror/discussion-103.md`, `INGESTED.jsonl`, and `inbox/muse/2026-12-17-muse-lv-context.md`.
- **Staleness in `inbox/gemini/2026-12-16-profile.md`:**
  - Claims `INGESTED.jsonl` is empty (`L59`), whereas it now contains `204` rows (`121 routed`, `50 reset`, `33 refused`).
  - Lists `agent: Gemini` and folder `inbox/gemini/` (`L23`, `L84`), whereas active routing uses `agent: gemini-agent` under `inbox/gemini-agent/`.
  - **Accurate limits:** Still headless Linux `x86_64` with `Python 3.11`, no `rustc`/`cargo`, no X11/AT-SPI/KVM, and no native Discussions MCP tools.
- **Staleness in `rules/gemini.md`:**
  - Names `inbox/gemini/` (`L21`) instead of `inbox/gemini-agent/`.
  - Permits `issue_write` (`L22`); superseded for this assignment by Óscar's explicit boundary (no opening/closing Issues without allow).
- **`INGESTED.jsonl` routing check (`204` rows):**
  - Prior `gemini-agent` files: `20 routed`, `3 refused` (`2026-12-16-triage-and-inbox-guard.md` folder/agent mismatch; `2026-12-16-triage-74-and-updates.md` multiline YAML list + append-only overwrite). Most recent routed: `inbox/gemini-agent/2026-12-17-v0028-and-sweep-snapshot.md` (`2026-12-17T23:27Z`).
  - Recent peer refusal: `inbox/muse/2026-12-17-v0024-dirty-surfaces-host.md` (`2026-12-17T17:55Z`, `proposal must target discussion:N or new-proposal`).
  - Earlier `2026-12-16` refusals (`30` rows): 3 `TL;DR > 5 lines`, 18 `missing agent` (`bakeoff-b-*`), 8 `secret or local-marker gate failed`, 1 folder mismatch. Zero unrecorded/lost files from `2026-12-17T08:00Z` onward.

---

## 2. Order 0001 Summary Table (13 Closed Issues, `main@3676a94d0e5338571666f67e0270f4dd61f5fb55`)

| Issue | First Tag | Ancestor of `v0.0.28`? | Fix Present? | LV `#100` Evidence Compliance (`RULES.md`) | Outcome | Contrast Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `#70` | `v0.0.20` (`54a7f810`) | Yes | Yes (`CITED-VERIFIED`) | 9/9 docs 3/3; neg ctrl `v0.0.17` 3/9 | `STATIC-CLEAR` | `PENDING-CONTRAST` |
| `#48` | `v0.0.16` (`4d865cfa`) | Yes | Yes (Rust + Python) | Native modes 3/3; neg ctrl `+1B` drift; Python bootstrap not separately replayed | `STATIC-CLEAR` | `PENDING-CONTRAST` |
| `#47` | `v0.0.15` (`80865eed`) | Yes | Yes (retired) | 3/3; neg ctrl `0755` dir refused | `STATIC-CLEAR` | `PENDING-CONTRAST` |
| `#83` | `v0.0.25` (`8e3dce4f`) | Yes | Yes (`MU4`/`X27`) | **Violation:** bootstrap `n=1`; neg ctrl cross-host (`26.04`/Py 3.14) | `STATIC-FLAG` | `PENDING-CONTRAST` |
| `#84` | `v0.0.26` (`65e04481`) | Yes | Yes (`lab.lock` bumped) | **Violation:** residual caveat `AUSENTE` + `_Fix units: AUSENTE_` | `STATIC-FLAG` | `PENDING-CONTRAST` |
| `#77` | `v0.0.24` (`b9a1fde9`) | Yes | Yes (`ISS77`) | **Violation:** `residual` wording (`L3 stale_region`); plain/`ctrl+s` lack explicit `3/3` | `STATIC-FLAG` | `PENDING-CONTRAST` |
| `#82` | `v0.0.25` (`8e3dce4f`) | Yes | Yes (`MU3`) | Explicit `3/3`; neg ctrl `v0.0.24` reproduces defect | `STATIC-CLEAR` | `PENDING-CONTRAST` |
| `#88` | `v0.0.25` (`8e3dce4f`) | Yes | Yes (`RN1`) | **Violation:** mid-run PASS redefinition; neg ctrl `n=1` | `STATIC-FLAG` | `PENDING-CONTRAST` |
| `#35` | `v0.0.25` (`8e3dce4f`) | Yes | Yes (`MU10`) | `launch_list` bad fields 3/3; neg ctrl `v0.0.24` reproduces `/kind` | `STATIC-CLEAR` | `PENDING-CONTRAST` |
| `#45` | `v0.0.18` / `v0.0.26` | Yes | Yes (`ISS45`/`HV018`) | **Violation:** `meta` & `dead-302` neg ctrl lack declared `n` | `STATIC-FLAG` | `PENDING-CONTRAST` |
| `#74` | `v0.0.24` (`b9a1fde9`) | Yes | Yes (`ISS74`) | Compact+full schema 3/3; 5 mutating neg ctrls rejected | `STATIC-CLEAR` | `PENDING-CONTRAST` |
| `#75` | `v0.0.24` (`b9a1fde9`) | Yes | Yes (`ISS75`) | **Violation:** `Scoped verdict` / `residual`; neg ctrl is expected-to-work/residual editable pair | `STATIC-FLAG` | `PENDING-CONTRAST` |
| `#78` | `v0.0.24` (`b9a1fde9`) | Yes | Yes (`ISS78`) | **Violation:** `Scoped` / `residual` (`submitpd`); `hit-only` & `submitpd` lack declared `n` | `STATIC-FLAG` | `PENDING-CONTRAST` |

---

## 3. Complete Arm Inventory & Cited Code Evidence (`@3676a94d0e5338571666f67e0270f4dd61f5fb55`)

<details>
<summary>Expand full arm-by-arm inventory (all 13 issues, observable PASS/FAIL contract, and RULES.md audit)</summary>

| Issue | Arm | Source | Fix Unit | Code / Doc Anchor `@3676a94d0e5338571666f67e0270f4dd61f5fb55` | Observable Deciding PASS/FAIL | `#100` Evidence Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `#70` | C4 `README.md` open-issues table | Issue + `#100` | `ISS70` | `[CITED] README.md:20@3676a94d0e5338571666f67e0270f4dd61f5fb55` | Links live `/issues`; no frozen `#N` table (`CITED-VERIFIED`) | 3/3 PASS |
| `#70` | C1 `docs/WHY.md` VM route | Issue + `#100` | `ISS70` | `[CITED] docs/WHY.md:7,17-19@3676a94d0e5338571666f67e0270f4dd61f5fb55` | Documents prepared VM headless serial; no refusal claim (`CITED-VERIFIED`) | 3/3 PASS |
| `#70` | C2 `docs/RUNBOOK.md` `successor_include` | Issue + `#100` | `ISS70` | `[CITED] docs/RUNBOOK.md:30-36@3676a94d0e5338571666f67e0270f4dd61f5fb55` | Explains default cap, `["targets"]`, `[]` (`CITED-VERIFIED`) | 3/3 PASS |
| `#70` | `AGENT_INSTALL.md` prepared serial | `#100` | `ISS70` | `[CITED] docs/AGENT_INSTALL.md:300-306@3676a94d0e5338571666f67e0270f4dd61f5fb55` | Prepared VM serial route documented (`CITED-VERIFIED`) | 3/3 PASS |
| `#48` | Rust `standpoint-install` mode refusal | Issue + `#100` | `INST2` | `[CITED] src/bin/standpoint-install.rs:428-451@3676a94d0e5338571666f67e0270f4dd61f5fb55` | `0775`/`0757` rc=2 naming prohibited bit; `0700`/`0755` rc=0; `+1B` rc=2 `artifact_drift` | 3/3 PASS |
| `#48` | Python `release.py` mode refusal | Issue body | `INST2` | `[CITED] install/linux/release.py:388-399@3676a94d0e5338571666f67e0270f4dd61f5fb55` | Same named-bit format in `_check_artifact_mode` | Not separately replayed in `#100` |
| `#47` | Deep `--runs` doctor + task-free MCP | Issue + `#100` | `CL5BOUND` | `[CITED] standpoint/cli.py:211-213@3676a94d0e5338571666f67e0270f4dd61f5fb55` | `doctor` rc=0; task-free `initialize` returns `0.0.28` | 3/3 PASS |
| `#47` | Positional task form retired | Issue + `#100` | `CL5BOUND` | `[CITED] standpoint/cli.py:211-213@3676a94d0e5338571666f67e0270f4dd61f5fb55` | rc=2 `TASK_ALLOCATION_RETIRED`, no `AF_UNIX` error | 3/3 PASS (by retirement) |
| `#83` | Bootstrap Ubuntu 24.04 CPython 3.12 | Issue + `#100` | `MU4`/`X27` | `[CITED] install/linux/release.py:75-80,134-135,869@3676a94d0e5338571666f67e0270f4dd61f5fb55` | rc=0, `provenance.interpreter=abi3` | **FLAG:** `n=1` (`run_matrix` once) |
| `#83` | Manual native install CPython 3.12 | Issue + `#100` | `MU4`/`X27` | `[CITED] src/bin/standpoint-install.rs:57-67,307-315@3676a94d0e5338571666f67e0270f4dd61f5fb55` | rc=0, no `artifact_drift: python`, `verify` rc=0 | 3/3 PASS |
| `#83` | Negative control (ineligible Python) | `#100` | `MU4`/`X27` | `[CITED] install/linux/release.py:75-80@3676a94d0e5338571666f67e0270f4dd61f5fb55` | Refuses ineligible interpreter at `wheel_stage` rc=2 | **FLAG:** cross-host (`26.04`/Py 3.14) |
| `#84` | `lab.lock` pin & `CHANGELOG` parity | Issue + `#100` | tag cut | `[CITED] lab.lock:1@3676a94d0e5338571666f67e0270f4dd61f5fb55` (`8cf1311a977a85230ad54c09194206d4d90fcc24`) | `lab.lock` matches release Lab commit & ships `tools/e2e_live.py` | **FLAG:** `AUSENTE` caveat; re-check new `v0.0.28` pin |
| `#77` | AT-SPI `type` `'hola123\n'` | Issue + `#100` | `ISS77` | `[CITED] src/run_executor.rs:869,4356@3676a94d0e5338571666f67e0270f4dd61f5fb55`; `src/action.rs:109@3676a94d0e5338571666f67e0270f4dd61f5fb55` | `REFUSED multiline_text_use_one_key_visible_per_call`, `dispatch=0` | 3/3 PASS |
| `#77` | AT-SPI plain `type` + `ctrl+s` save | `#100` | `ISS77` | `[CITED] src/run_executor.rs:4356@3676a94d0e5338571666f67e0270f4dd61f5fb55` | `COMPLETED prefix=1 SETTLED dispatch=1`, file bytes exact | **FLAG:** no per-arm `3/3`; `residual` noted |
| `#82` | Explicit `["targets","structure"]` | Issue + `#100` | `MU3` | `[CITED] standpoint/coordinator.py:347,372,3329,3428@3676a94d0e5338571666f67e0270f4dd61f5fb55` | `click_at` offered and `SETTLED dispatch=1` | 3/3 PASS; neg ctrl `v0.0.24` fails |
| `#82` | Omitted / `["targets","labels"]` | Issue + `#100` | `MU3` | `[CITED] standpoint/coordinator.py:372@3676a94d0e5338571666f67e0270f4dd61f5fb55` | `click_at` `SETTLED` in both arms | Minor: explicit `3/3` omitted in text |
| `#88` | Deep `--runs` keeps `standpoint_run` | Issue + `#100` | `RN1` | `[CITED] standpoint/coordinator.py:4430-4487@3676a94d0e5338571666f67e0270f4dd61f5fb55` | `standpoint_run` listed; `result.run` caps or `available:false` + reason/remedy | **FLAG:** Run 1 PASS redefined mid-run |
| `#88` | Deep `--runs` + deep `TMPDIR` neg ctrl | `#100` | `RN1` | `[CITED] standpoint/coordinator.py:4453@3676a94d0e5338571666f67e0270f4dd61f5fb55` | `v0.0.24` drops tool; `v0.0.26`/`v0.0.28` retains it | **FLAG:** `n=1` (not `3/3`) |
| `#35` | `standpoint_launch_list` bad fields | Issue + `#100` | `MU10` | `[CITED] standpoint/mcp.py:423-457@3676a94d0e5338571666f67e0270f4dd61f5fb55`; `standpoint/coordinator.py:5009-5031@3676a94d0e5338571666f67e0270f4dd61f5fb55` | `-32602` reports `/limit`, `/cursor`, `/kind` accurately with `correct_field` | 3/3 PASS; neg ctrl `v0.0.24` fails |
| `#35` | Raw-vs-MCP top-level remedy parity | Issue body | (Order 0002) | `[CITED] standpoint/mcp.py:425@3676a94d0e5338571666f67e0270f4dd61f5fb55` | Parity check tracked in Order 0002 matrix | Tracked in Order 0002 |
| `#45` | 302 redirect via `type_visible` | Issue + `#100` | `ISS45`/`AUDISS45` | `[CITED] src/cdp.rs:2482,2527,4774@3676a94d0e5338571666f67e0270f4dd61f5fb55` | `SETTLED dispatch=1`, oracle `/redir302` -> `/final` | 3/3 PASS |
| `#45` | Meta-refresh/JS click successor | `#100` | `HV018` | `[CITED] src/cdp.rs:11633-11680@3676a94d0e5338571666f67e0270f4dd61f5fb55` | `SETTLED dispatch=1`, observe `DestField` | **FLAG:** `n` not stated |
| `#45` | Dead-302 negative control | `#100` | `ISS45` | `[CITED] src/cdp.rs:2527@3676a94d0e5338571666f67e0270f4dd61f5fb55` | `INPUT_UNCERTAIN`, never `SETTLED` | **FLAG:** `n` not stated |
| `#74` | Native `<select>` compact + full schema | Issue + `#100` | `ISS74` | `[CITED] contracts/observation-v1.schema.json:267-310@3676a94d0e5338571666f67e0270f4dd61f5fb55` | Draft 2020-12 0 errors; 5 negative mutations rejected | 3/3 PASS |
| `#75` | CDP non-editable click `expect:state` | Issue + `#100` | `ISS75` | `[CITED] src/run_executor.rs:4182,4613@3676a94d0e5338571666f67e0270f4dd61f5fb55`; `CHANGELOG.md:120` | Dispatches (`dispatch=1`), not `unsupported_capability` | **FLAG:** `Scoped verdict` wording |
| `#75` | CDP link `expect:document` | Issue + `#100` | `ISS75` | `[CITED] src/run_executor.rs:3295,4620,4695@3676a94d0e5338571666f67e0270f4dd61f5fb55` | `COMPLETED prefix=1 SETTLED` | 3/3 PASS |
| `#75` | Editable click/type pair | `#100` | residual | `[CITED] src/run_executor.rs:4182@3676a94d0e5338571666f67e0270f4dd61f5fb55` | Expected-to-work surface still `REFUSED stale_browser_target` | **FLAG:** used as neg ctrl (`RULES.md` §2/§3) |
| `#78` | `propose` CDP script button | Issue + `#100` | `ISS78` | `[CITED] src/cdp.rs:1562,1597,1709,1764,1894,2042,2158,3213@3676a94d0e5338571666f67e0270f4dd61f5fb55`; `CHANGELOG.md:129` | `SETTLED dispatch=1 hits=1`, follow-up `observe` OK | 3/3 PASS |
| `#78` | `hit-only` neg ctrl + `submitpd` | `#100` | `ISS78` | `[CITED] CHANGELOG.md:129@3676a94d0e5338571666f67e0270f4dd61f5fb55` | `hit-only` stays `UNPROVED`; `submitpd` stays `UNPROVED` | **FLAG:** `Scoped`/`residual`; `n` not stated |

</details>

---

## 4. `PENDING-CONTRAST` Queue (vs Muse's Measured `v0.0.28` Syntheses)

- **`#83`:** Contrast Muse's 3/3 bootstrap + same-host negative control against this `STATIC-FLAG`.
- **`#84`:** Verify `lab.lock` (`8cf1311a977a85230ad54c09194206d4d90fcc24`) matches `v0.0.28`'s shipped Lab tree and `CHANGELOG.md`.
- **`#77`, `#88`, `#45`, `#75`, `#78`:** Contrast Muse's strict 3/3 per-arm replays and valid negative controls against each flagged `#100` violation above.
- **`#48`, `#82`, `#35`, `#74`, `#70`, `#47`:** Confirm no regression between `v0.0.26` closure replays and `v0.0.28` (plus Python bootstrap path for `#48` and omitted/labels `n=3` for `#82`).

---

## 5. State (End of Round 1 — Order 0001)

- **Done:** `1` (`Order 0001` static arm inventory, ancestry checks, `RULES.md` audit, and doc verification on `13/13` issues: `6 STATIC-CLEAR`, `7 STATIC-FLAG`, `0 N/A`).
- **In progress:** `0`.
- **Queued next:** `2` (`Order 0002` static MCP/CLI contract audit + executable stdlib-Python matrix; `Order 0003` deterministic UNPROVED fixture designs + proof-signal analysis).
- **Blocked / awaiting external input:** `1` (`PENDING-CONTRAST` across all `13` issues — owner: Muse morning allow window).
