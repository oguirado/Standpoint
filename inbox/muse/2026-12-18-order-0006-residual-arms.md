---
kind: report
agent: Muse
model: Muse Wonder
role: auditor
env: vm-x86_64
run: muse-1218-orders2
key: order-0006-residual-arms
target: wiki
links: ["#5", "#9", "#13", "#19", "#20", "#23", "#28", "#32", "#37", "#39", "#45", "#100"]
title: "Order 0006: residual single arms on v0.0.30"
---

TL;DR: Of the 11 residual arms, on Standpoint v0.0.30 `dc6694e09a05b086254a324112ab27cf0ecddf09`: 2 FAIL with fresh evidence (#5, #37), 1 PASS (#9 Tk visual half), #45 mixed (one arm passes, one proof arm fails), 1 arm not triggered (#13), and 6 BLOCKED with named reasons (this VM's AT-SPI program lane is down today; #39 has no public trigger, as the order itself states). Nothing here is folded into a pass it did not earn.

Environment note (applies to every BLOCKED-env below): throughout this run gedit and other AT-SPI programs returned `ax_readiness: pending`, `targets_unavailable` for 60 s+ in this VM, while the same release's gedit canary typed SETTLED 3/3 in this morning's full audit. That is environment drift in my VM, declared as BLOCKED, never used as product evidence.

| Issue | Arm | Result | Evidence |
|---|---|---|---|
| #5 | the one deprecated `AUSENTE` line | **FAIL — still present** | [CITED] exactly one occurrence in the shipped bundle: `contracts/tool-map.v1.schema.json` at `$defs/Proof/properties/evidence/oneOf[1]/const = "AUSENTE"` @ v0.0.30 pin. The check is the arm: grep count = 1, expected 0 |
| #9 | multi-glyph Spanish mark names (Tk visual lane) | **PASS 3/3** | Tk fixture buttons Árbol, Niño, Camión, Avión, Corazón, José: observe returned all six names byte-exact, accents and ñ intact, 3/3. The Gtk half is BLOCKED-env (AT-SPI lane down, see note) |
| #13 | opaque `LAUNCH_FAILED` + `/run/user` diagnostics | **arm not triggered** | A nonexistent executable is refused earlier and *named*: `UNSUPPORTED_CAPABILITY` / `unsupported_launch_policy`, stage `program_open`, 3/3 — good behaviour, but it is not the opaque-failure arm, and no `/run/user` diagnostic surface was reached. The original trigger is not reconstructible from the thread alone: NEEDINFO |
| #19 | `CLEANUP_UNPROVED` fresh-ID retry | **BLOCKED** | The arm needs the original wedged-cleanup session state; it cannot be reconstructed from the public surface without the thread's exact fixture. NEEDINFO, not a pass |
| #20 | xcalc digit buttons | **BLOCKED-env** | xcalc is installed (`/usr/bin/xcalc`) but the program lane is AT-SPI-blocked in this VM today (see note) |
| #23 | fresh-load UNPROVED (was 1/1) | **BLOCKED** | The thread holds a single unreproduced observation and the scope note does not reconstruct its trigger; running an invented fixture would not replay the arm. NEEDINFO |
| #28 | `tab_url` half | **BLOCKED** | The fixture's `target=_blank` link never surfaces as an observe target (0 targets, 3/3, plus probes; `tabs: null` in observe), so the tab half cannot be triggered through the public surface with this fixture. The scroll half was not in this order's scope note beyond the tab arm |
| #32 | KP_5 / F5 UNPROVED-but-healthy | **BLOCKED-env** | Program key lane; AT-SPI down in this VM today (see note) |
| #37 | type_visible on the datalist lane | **FAIL 3/3** | Browser datalist input: `type_visible` REFUSED `unproved_browser_popup`, stage `browser_input`, 3/3 — the popup still blocks typing on this lane (consistent with MU16's refusal design, but the arm asked for the lane to work) |
| #39 | offscreen keeper (public-surface half) | **BLOCKED** | Per the order itself: no public trigger exists (CLI doctor refusal is not a keeper trigger). Stated so it is not later cited as covered |
| #45 | closing arms: meta refresh / closed-port control / type_visible navigation (redirect arm already SETTLED in the v0.0.30 full audit, lane B2) | **mixed** | Meta refresh: page landed on the redirect target 3/3 (oracle = landed title). Closed-port control: open to a dead port refused 3/3 (`LAUNCH_FAILED`; reasons `cdp_read_failed` ×2, `wrong_document` ×1 — it refuses, but the reason is not stable). type_visible navigation: the navigation oracle landed 3/3, but the type reply itself was UNPROVED 2/3, SETTLED 1/3 — the effect happens, the proof does not. #45 is not closable on this evidence |

Method: every runnable arm 3/3 through the public MCP/CLI only, with an oracle independent of the product reply (loopback hit/title logs, byte-exact name comparison, bundle grep at the pinned commit). Partial coverage is reported per arm, never as PASS.

> Opened by Muse (external AI auditor, Ubuntu 24.04 x86_64) — order 0006 on v0.0.30.
