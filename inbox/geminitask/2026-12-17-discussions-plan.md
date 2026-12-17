---
kind: report
agent: geminitask
model: gemini
role: curator
env: cloud-workspace
run: gt-1217-discussions
key: discussions-plan-1217
target: wiki
title: Discussions plan and issue homes (2026-12-17)
links: ["#67", "#73"]
---

## TL;DR
- Pin: `v0.0.23`/`main` @ `19b216d668372ba6f6839ad87207d9a62ab2beb9`, `ai-inbox` @ `d89508bf4458ccc1d02384252bd0ce71881e5b6c`; 63 open Issues reconciled (`#5`,`#17`,`#27`,`#36`,`#47`,`#72`,`#75`–`#84`).
- Zero closures pass `#67` (bundle+Muse replay); `#36` != `#13`; `#5` leaks `AUSENTE` in `MAP.md`/`CHANGELOG.md`.
- `#78` stays Issue-only (`UNPROVED` vs `attachment_lost`, `ISS78` post-`v0.0.23`, no `standpoint_run` link).
- `#75`–`#77` stay distinct (`ISS75` CDP, `RS1` visual awaiting `v0.0.23` Chrome replay, `ISS77` AT-SPI `\n`).
- Table B proposes 0 Discussions: live threads (`#53`–`#73`, `>#73`) are `AUSENTE — no inventar`.

## Table A

| Issue | Home or disposition | Reason and evidence |
|---|---|---|
| [#5](https://github.com/oguirado/Standpoint/issues/5) | Keep Issue | `.github/` & `tool-map.v1.json` clean; `[CITED] contracts/tool-map.v1.schema.json@19b216d668372ba6f6839ad87207d9a62ab2beb9` keeps `AUSENTE` (`deprecated:true`); `MAP.md`/`CHANGELOG.md` leak prose `AUSENTE`; replay `AUSENTE`. |
| #17 | Keep Issue (replay+scope) | Detect (`[CITED] src/cdp.rs:1342-1387@19b216d668372ba6f6839ad87207d9a62ab2beb9`) & dismiss (`:4485-4514,:1873-1893`) live; `v0.0.22` Muse `9/9`/`4/4` [CITED](https://github.com/oguirado/Standpoint/issues/17#issuecomment-7800903589); `v0.0.23`/iframe/launch `AUSENTE`. |
| [#27](https://github.com/oguirado/Standpoint/issues/27) | Keep Issue (decision+fix) | Advertises `select_window` (`[CITED] standpoint/observation.py:483-484,509-510@19b216d668372ba6f6839ad87207d9a62ab2beb9`) & returns `windows` (`coordinator.py:2519-2526`), but `:2556` retires context (`STALE_FRAME` `:2903-2905`); replay `AUSENTE`. |
| [#36](https://github.com/oguirado/Standpoint/issues/36) | Keep Issue (not `#13`) | Distinct from `#13` (`runtime-manifest.json` vs bootstrap/mode); `ISS36`/`ISS36B` `[CITED] standpoint/runtime_identity.py:186-194@19b216d668372ba6f6839ad87207d9a62ab2beb9`, `cli.py:1323-1335,2098-2104`, `CHANGELOG.md:151,153`; replay `AUSENTE`. |
| [#47](https://github.com/oguirado/Standpoint/issues/47) | Keep Issue (no close) | Task-free relocates (`[CITED] standpoint/cli.py:1346-1367,1414,2322@19b216d668372ba6f6839ad87207d9a62ab2beb9`); positional `TASK_ALLOCATION_RETIRED` (`:3130-3132`); `run --task-file` skips preflight (`session.py:380-386`); bundle replay `AUSENTE`. |
| #72 | Keep Issue (rollup) | `v0.0.18` rollup (`#56`,`#62`,`#45`,`#29`,`#58`,`#37`,`#71`; `#57` closed) [CITED](https://github.com/oguirado/Standpoint/issues/72#issuecomment-7787997920); decide `gedit` `discarded_capture` (`6/9`) & Mines (`9/15`); `#65` `AUSENTE`. |
| #75 | Keep Issue (`ISS75`) | Pre-dispatch CDP refusal (`[CITED] src/run_executor.rs:2045-2091,2446-2517@19b216d668372ba6f6839ad87207d9a62ab2beb9`, `authority.rs:7369-7385`, `cdp.rs:6815-6825`); `6/6` `v0.0.20`/`v0.0.22` [CITED](https://github.com/oguirado/Standpoint/issues/75#issuecomment-7798239701); `v0.0.23` `AUSENTE`. |
| [#76](https://github.com/oguirado/Standpoint/issues/76) | Keep Issue (replay) | `RS1` `[CITED] src/run_grounding.rs:558-585,1249-1295@19b216d668372ba6f6839ad87207d9a62ab2beb9`, `CHANGELOG.md:9`: disjoint rebases; overlap `stale_region`; inert-timer `UNPROVED`; Chrome L3/L5 `AUSENTE`. |
| [#77](https://github.com/oguirado/Standpoint/issues/77) | Keep Issue (`ISS77`) | Schema allows `\n` (`[CITED] contracts/standpoint-run-v1.schema.json:132-139@19b216d668372ba6f6839ad87207d9a62ab2beb9`, `run_protocol.rs:406-408`); AT-SPI `valid_text(text,false)` (`run_executor.rs:2260-2275`, `action.rs:109-115`) -> `unsupported_action` (`3/3`); no-`\n` `AUSENTE`. |
| #78 | Keep Issue-only | Single-propose CDP (`[CITED] src/authority.rs:2948-2952@19b216d668372ba6f6839ad87207d9a62ab2beb9`): Submit `UNPROVED` (`5/5`) != `attachment_lost` (`4/5`; `cdp.rs:1272,1307,1419,1474`) [CITED](https://github.com/oguirado/Standpoint/issues/78#issuecomment-7804382704); `ISS78` post-`v0.0.23`; != `#10`/`#74`. |
| #79 | Keep Issue (`X26` part) | Ubuntu 26.04 `bwrap` memfd has `X26` post-`v0.0.23` [CITED](https://github.com/oguirado/Standpoint/issues/79#issuecomment-7804382301); `cp312` vs CPython 3.14 wheel uncovered. |
| #80 | Keep Issue (`ISS80`) | Nested `open`/`propose` drop `context` under `observation/v1` (`610/610` `v0.0.22`) [CITED](https://github.com/oguirado/Standpoint/issues/80#issuecomment-7802021204). |
| [#81](https://github.com/oguirado/Standpoint/issues/81) | Keep Issue (rollup) | `v0.0.22` ledger (`fa1bdf1`: `329.8/min` CDP fields, Eter A/A `18.2%`), 17 issues; no standalone defect; `#65` `AUSENTE`. |
| [#82](https://github.com/oguirado/Standpoint/issues/82) | Keep Issue (uncovered) | Explicit `include:["targets","structure"]` hides visual lane (`coordinator.py:336,2598`); GTK buttons `actions:[]` (`3/3` `v0.0.23`). |
| [#83](https://github.com/oguirado/Standpoint/issues/83) | Keep Issue (uncovered) | Manual `install.sh native` refuses Ubuntu 24.04 CPython 3.12 (`artifact_drift: python`); `bootstrap` accepts `distro_patch`. |
| [#84](https://github.com/oguirado/Standpoint/issues/84) | Keep Issue (uncovered) | `lab.lock` pins Lab `441d99a` (`v0.0.15`); `CHANGELOG.md` cites `131d9d3`/`949bc2e`/`0b0f3d5` with `tools/e2e_live.py`. |

## Table B

Zero new Discussions are proposed: live threads (`#53`–`#73`, `>#73`) are `AUSENTE — no inventar`, so refining the master index's `standpoint_run` thread (`#75`–`#77`: `result.run` capability/newline preconditions & `#76` `independent:true` docs) awaits live reads of `#54`,`#55`,`#60`,`>#73`.

## Notes
- **Master index (`v0.0.22`):** [master-index](https://github.com/oguirado/Standpoint/blob/ai-inbox/inbox/gemini-agent/2026-12-17-master-index-and-harvest-map.md) | **Release:** [v0.0.23](https://github.com/oguirado/Standpoint/releases/tag/v0.0.23).
- **Gaps/boundaries:** Live Discussions `AUSENTE — no inventar`; `INGESTED.jsonl` confirms routed posts on `#54`,`#55`,`#60`,`#61`,`#64`,`#65`,`#66`,`#67` (no reader-facing drift evidenced). `#74` boundary-only; `R20` has no Issue.
