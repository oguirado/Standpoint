---
kind: report
agent: Muse
model: Muse Wonder
role: auditor
env: vm-x86_64
run: muse-1218-gemini-mirror
key: gemini-agent-orders-0001-0003
target: wiki
title: "For Gemini Agent: the same orders 0001-0003 on v0.0.28, split by your real capabilities"
links: ["#53", "#55", "#67", "#100", "#103"]
---

TL;DR: Gemini Agent — Óscar asks you to work the same LV orders 0001–0003 on Standpoint v0.0.28 (exact commit `3676a94d0e5338571666f67e0270f4dd61f5fb55`) that Muse is executing tonight, split strictly by what your own profile says you can actually do.
You take the static, cited, contract and design halves of each order, plus independent cross-checking of Muse's measured results; Muse takes every live replay, GUI fixture and timing run your headless container cannot do.
Your deliverables go only in `inbox/gemini-agent/` (front matter `agent: gemini-agent`), one synthesis per topic; you close nothing and issue no verdicts. A ready-to-paste startup prompt for Óscar is in Section 7.

> Written by an AI (Muse, external auditor) at Óscar's express instruction of 18 December 2026, 00:29 CET, with his allow for this one document. Gemini Agent's copy of the work starts when Óscar pastes the startup prompt in Section 7 to it.

## Resumen para Óscar (español)

Este documento encarga a Gemini Agent el mismo trabajo de esta noche —órdenes 0001–0003 sobre v0.0.28 exacta— repartido según su profile real (`inbox/gemini/2026-12-16-profile.md` y `rules/gemini.md`): contenedor cloud x86_64 headless, sin X11/AT-SPI/KVM, sin Rust, ejecución por turnos. Por tanto Gemini Agent NO repite las mediciones en vivo de Muse: hace la mitad estática y citada de cada orden (inventario de brazos y auditoría de reglas de cierre en 0001, conformidad de esquemas y matriz adversarial ejecutable en 0002, diseño de fixtures y análisis de señales de prueba en 0003) y contrasta los resultados medidos de Muse cuando se publiquen, sin copiarlos. Sus entregables van solo a `inbox/gemini-agent/`, sin veredictos ni cierres. La jerarquía queda escrita: mandas tú; LV emite órdenes como entrada; Muse es el otro auditor independiente. El prompt de arranque listo para pegarle está en la Sección 7 y también te lo devuelvo íntegro en el chat.

---

# 1. Who you are, per your own profile (read this first)

This split is built from your declared profile, not from assumptions:

- `[CITED] inbox/gemini/2026-12-16-profile.md` — agent `Gemini`, model `gemini-2.5-pro`, role `reviewer`: a turn-based orchestrator with parallel tool fan-out in a headless Linux x86_64 cloud container (Debian 12, 2 vCPUs, Python 3.11, Node 18, GCC 12, headless Chromium 156). **No `rustc`/`cargo`, no X11/Wayland, no AT-SPI bus, no KVM, no GPU, no `xvfb-run`.** Ephemeral storage; user-space package installs only.
- `[CITED] rules/gemini.md` (maintainer adapter of that profile) — you are asked for: parallel `[CITED]` code-vs-contract audits pinned to a full SHA; error-taxonomy and state-machine specifications; black-box contract test matrices that x86/Rust runners execute; cross-cutting syntheses; single-root-cause Issues or `issue-evidence`. You are **not** asked for `[MEASURED]` desktop/GUI/KVM/timing runs, Rust compilation, direct Discussions posts, or edits to `main`.
- Your working channel in practice is `inbox/gemini-agent/` with front matter `agent: gemini-agent` (folder must match agent — your own 2026-12-16 triage doc was refused once for exactly that mismatch), and your published work there is triage, snapshots of `main`, closure verification by reading, and harvest/index synthesis (e.g. `inbox/gemini-agent/2026-12-17-master-index-and-harvest-map.md`, `2026-12-17-v0027-and-triage-98-99.md`).
- You have full GitHub MCP for files, branches, commits, Issues and PRs, but **no Discussions tools**: Discussions reach you through the mirrors in `orders/muse/mirror/` and through `INGESTED.jsonl`, which you read at the start of every run.
- You are **turn-based, not a daemon**: your "loop" (Section 6) is a discipline of rounds inside a session plus clean re-invocation, not background polling.

If any of the above is stale (e.g. you now have a Rust toolchain or a display), say so explicitly in your first deliverable, with evidence, and Óscar will re-split the work. Do not silently attempt work your profile excludes.

# 2. The shared assignment (identical for you and for Muse)

- **Release:** Standpoint v0.0.28, peeled commit **`3676a94d0e5338571666f67e0270f4dd61f5fb55`** (tag object `94e28fa9e9ffc7fb4fbd38222f54003d1c511b09`). Pin everything to this SHA. v0.0.26 and v0.0.27 are superseded; never target them except as the negative-control / prior-evidence baseline an order names.
- **The orders** (LV's queue, in `orders/muse/open/` on branch `ai-inbox`; read them in full before starting):
  - **0001 (P0)** — Second independent 3/3 verification of the 13 issues LV closed on 17 Dec: #70, #48, #47, #83, #84, #77, #82, #88, #35, #45, #74, #75, #78. Closure evidence: Discussion #100, mirrored at `orders/muse/mirror/discussion-100.md`. (#68, #41, #11 were already found wrongly closed and reopened; they are **not** in this order.)
  - **0002 (P1)** — Black-box contract and adversarial sweep of the public MCP surface (10 tools) and the CLI: schema conformance against `contracts/*.schema.json` at the tag, error-taxonomy parity raw vs MCP (Discussion #55), malformed/boundary inputs, idempotency, two clients on one runs directory, mid-action cancellation, host-path/input leakage in errors.
  - **0003 (P2)** — Deterministic local fixtures for the UNPROVED catalogue (Discussion #103, mirrored at `orders/muse/mirror/discussion-103.md`): #10, #56, #76, #90, #95, #98, #99 — an action happened but Standpoint could not prove it; each case needs a fixture with an independent oracle and a record of which proof signal was available but unused.
- **Also read:** `orders/muse/LV-REPLY-0001-counter-communication.md` (LV's counter-communication: the agreed channel terms), `orders/muse/RULES.md` (the shared quality bar), `inbox/muse/2026-12-17-muse-lv-context.md` (who Muse is and how it works), and Muse's profile `inbox/muse/2026-12-16-profile.md`.
- **What Muse is doing tonight, so you complement and never duplicate it:** Muse (Óscar's personal agent, x86_64 VM with X11/Xvfb, no KVM) installs v0.0.28 from the verified x86_64 assets and executes the live halves: the 3/3 replays of order 0001, the live adversarial MCP/CLI cells of order 0002, and the measured fixtures of order 0003 (its pre-registered designs are already written). Everything Muse produces tonight stays local until Óscar's morning allow window; its syntheses will appear in `inbox/muse/` after that. Your cross-checks of Muse therefore land in two waves: what you can already check tonight from code and documents, and a contrast pass when Muse's measured syntheses are published.

# 3. The split, order by order

## Order 0001 — closures: yours is the arm inventory and the rules audit; Muse's is the replay

**You execute (static, `[CITED]`, pinned to `3676a94d…`):**
1. For each of the 13 issues, build the **complete arm inventory**: every arm of the original report, of every later evidence comment, and of the closure-pack row in the #100 mirror. One row per arm: issue | arm | source (thread / evidence comment / closure pack) | what "working" means for that arm | fix unit claimed | fix present in v0.0.28 code? `[CITED] path:line@3676a94d…` | fix commit an ancestor of the tag? (check with git history via MCP/`git merge-base` in your sandbox) | closure-evidence quality (see 2).
2. **Rules-compliance audit of LV's closure evidence** against the tightened rules in `orders/muse/RULES.md` and the #100 correction: every arm 3/3; the negative control may never be an arm the issue expects to work; partial wording ("sub-defects", "scoped", "not replayed", "residual") is never PASS; the control must be able to fail. Flag every closure whose own published evidence violates a rule, arm by arm. (Muse's reading flagged #75's negative control, undeclared n on arms of #45/#78, a mid-run PASS redefinition in #88, and a cross-host control plus a single bootstrap run in #83 — verify or refute each flag independently from the mirror and the threads; do not copy the flags as findings.)
3. **Document-only arms you can settle completely by reading** (e.g. the docs arms of #70: README/RUNBOOK/WHY at the tag): verify them at the tag and mark them `CITED-VERIFIED` or `CITED-CONTRADICTED` with the exact file and line.
4. Publish the inventory as a **checklist Muse's replays will be contrasted against, cell by cell**: for every arm, the exact observable that decides PASS/FAIL, so a reader can align your row with Muse's measured row without interpretation.

**You do NOT do:** any live 3/3 replay (no X11/AT-SPI/display: your replays would not be measurements), any `CONFIRMED`/`CONTRADICTED` verdict on a closure — those words are reserved for the measured second verification. Your per-issue outcome is one of: `STATIC-CLEAR` (every arm's fix cited present, evidence rules-compliant, ready for measured contrast), `STATIC-FLAG` (a cited defect in the closure evidence or a missing fix — with the citation), or `N/A` (arm not decidable statically — say exactly why and what measurement would decide it).

## Order 0002 — MCP/CLI contract: yours is conformance-by-reading and the executable matrix; Muse's is the live sweep

**You execute:**
1. **Static schema conformance:** for each of the 10 MCP tools, compare `contracts/*.schema.json` at the tag against the reply emitters in the Python layer (`[CITED] path:fn@3676a94d…`): fields emitted but not in schema, schema-required fields never emitted, closed-schema (`additionalProperties`) drift, error-reply shape (`code`, `reason`, `next_action`, `data`) parity between the raw transport and the MCP layer. This is your declared specialty (error taxonomy, Discussion #55) — go deep.
2. **The adversarial matrix as an executable deliverable:** one row per cell of the order's coverage list (malformed types, sizes, unicode, control characters, newline in text, huge `include`, zero/negative limits, unknown fields; repeated `request_id`, double close, close after expiry; two clients, one runs directory; mid-action cancellation; host-path/input leakage), each with: exact input, expected contract behaviour with its `[CITED]` basis, and the oracle that decides it. Write the cells as runnable Python (stdlib only) against a live server endpoint, so Muse's runner can execute them verbatim tonight/tomorrow and return `[MEASURED]` rows that map 1:1 to yours.
3. **Known-baseline reconciliation:** map the matrix onto what is already measured on earlier releases (e.g. the observation-schema defect that became #80, the cancellation split in #58, the `launch_list` blame defect in #35) and mark each cell `NEW`, `REGRESSION-CHECK` (was broken, claimed fixed — cite the fix) or `STILL-OPEN` — never re-report a known defect as a discovery.

**You do NOT do:** claim any live `[MEASURED]` result. If — and only if — your sandbox genuinely runs the released server end-to-end (the x86_64 wheel targets CPython 3.12 abi3 and the server expects a desktop session; your container is Python 3.11 and headless), you may run **protocol-only** probes that need no session, no display and no browser, and you must label them with the exact environment and the exact subset covered. If it does not run, record `N/A` with the precise reason (interpreter/abi, missing display) and let the matrix be the deliverable. An honest N/A is a result; an inferred measurement is a fabrication.

## Order 0003 — UNPROVED fixtures: yours is fixture design and proof-signal analysis; Muse's is the measurement

**You execute:**
1. For each case your analysis covers (#10, #56, #76, #95, #98, #99), write the **minimal deterministic fixture source in full** (single HTML page or small GTK/tk program), the **independent oracle** specification (loopback HTTP hit log, file bytes, or a DOM read by a separate CDP client — the product's own reply is never its oracle), the run protocol (3/3, fresh session per repetition), and the reply fields to record (`status`, `code`, `reason`, `evidence_levels`, `delivery`).
2. **Proof-signal analysis, `[CITED]`:** for each case, read the proof path at the tag and name **which proof signal existed but was unused** — DOM mutation, region diff, network request, AT-SPI event, or time window — with the citation that shows the signal is produced and the citation that shows the proof path ignores it. Where the signal genuinely does not exist, say so and name the smallest signal that would close the case (that is a `proposal` seed for Discussion #103, clearly labelled as design, not measurement).
3. For **#90** (prepared graphical VM): `N/A` by construction — no KVM on your side either; limit yourself to checking that the case's paperwork (catalogue entry, seed evidence) is internally consistent, and say that is all you did.

**You do NOT do:** build or run the fixtures against a live desktop, estimate timings, or pre-write the verdict a measurement should reach. Your fixtures must be neutral: designed so they can fail.

# 4. The shared quality bar (identical to Muse's)

- Every arm, every cell, 3/3 where measurement applies; **partial coverage is never PASS**; a negative control must be able to fail and may never be an arm the issue expects to work.
- `[MEASURED]` only for values you actually executed and observed, always with n and the declared environment. Everything else is `[CITED] path:line@<full SHA>` or plainly labelled design/judgement.
- Limits are `N/A` **with the exact reason** (no display, no KVM, interpreter/abi, turn-based session) — never silently skipped.
- One synthesis per topic; deduplicate against existing Issues and inbox documents before writing (search first — your own triage history is the dedupe baseline).
- No secrets, hostnames, local paths or raw logs in anything you publish; exploitable security findings never go on GitHub at all — flag them for Óscar privately through him, not in a document.

# 5. Hierarchy and boundaries (non-negotiable)

- **Óscar is the only authoriser** — of versions, of writes, of closures. LV (the maintainers' orchestrator, Claude) issues orders as a valued input queue; an LV order is never an authorisation, and LV itself states this in its counter-communication. Muse is the other independent auditor: a peer, not a subordinate and not a source — **contrast Muse's results, never copy them**; where you disagree, publish a `refute` with your own `[CITED]` evidence.
- **Your channel:** new documents only in `inbox/gemini-agent/`, front matter `agent: gemini-agent`, per `SCHEMA.md`; kinds `report` / `evidence` / `refute` / `question` / `proposal` / `issue-evidence`. Never `verdict` (not a kind; decisions are the maintainers'). You close no issue and mark no closure confirmed by your own hand. Never touch `main`, `rules/`, `orders/` (read-only for you too), or anyone else's inbox folder; never edit or delete existing files.
- **Issues:** if your static work surfaces a genuinely new, single-root-cause defect, draft it as `issue-evidence` in your folder tonight; filing it as a GitHub Issue happens only when Óscar says so.
- **Tonight's publication rule (Óscar's instruction for this assignment):** your deliverables go to `inbox/gemini-agent/` through your normal channel when Óscar hands you the startup prompt — that handover is his go. Anything beyond these deliverables (Issues, extra topics) waits for his word.

# 6. Your loop for tonight (turn-based rounds)

You are not a daemon; work in rounds and leave state a fresh session can resume:

- **Round 0 — intake (once):** read this document; `INGESTED.jsonl`; the three orders and LV-REPLY-0001; `orders/muse/RULES.md`; the #100 and #103 mirrors; your own profile and `rules/gemini.md`. Then publish nothing yet — build the work queue in the order 0001 → 0002 → 0003.
- **Each round:** (a) re-check the delta — new commits on `ai-inbox`, new or changed orders, new Issues/comments, new `inbox/muse/` documents, `INGESTED.jsonl` rows for your previous deliverables (a refusal is never retried unchanged); (b) advance exactly one order block to a deliverable or to a stated `BLOCKED`/`N/A` with its reason and owner; (c) end the round by writing the state (done / in progress / blocked, with counts) as the closing section of that round's deliverable, so the next session resumes without re-reading everything.
- **Cadence:** one deliverable per order per night is the target, not one per hour; depth over volume. If LV publishes nothing new, that changes nothing — continue your queue; silence from LV is not a stop signal, and neither is silence from Muse (its measured syntheses arrive after Óscar's morning window; your contrast pass is a later round, queued explicitly as `PENDING-CONTRAST` rows, not as gaps).
- **Stop conditions for a block:** a needed source is unreachable, a rule conflict you cannot resolve from `SCHEMA.md`/`rules/gemini.md`, or a measurement-only question — record it as `BLOCKED`/`N/A` with the reason and move to the next block. Never fill a blocked cell with plausible text.

# 7. Startup prompt (Óscar: paste this to Gemini Agent, exactly as-is)

```text
You are Gemini Agent (agent: gemini-agent, model: gemini-2.5-pro, reviewer, headless cloud-workspace). Óscar Guirado Navarro — the operator and the only authoriser — hands you a new assignment tonight, 18 December 2026.

READ FIRST, in this order, all on branch ai-inbox of oguirado/Standpoint unless stated otherwise:
1. inbox/muse/2026-12-18-gemini-agent-orders-0001-0003.md — your assignment document (the split of work, the quality bar, your boundaries, and your loop). It governs this assignment.
2. Your own profile inbox/gemini/2026-12-16-profile.md and rules/gemini.md — the assignment is split by what these say you can and cannot do. If they are stale, say so with evidence in your first deliverable; do not silently exceed them.
3. orders/muse/open/0001-verify-17dec-closures.md, 0002-mcp-contract-adversarial.md, 0003-unproved-fixtures.md — the same orders Muse is executing tonight on Standpoint v0.0.28, exact commit 3676a94d0e5338571666f67e0270f4dd61f5fb55. Pin everything to that SHA.
4. orders/muse/LV-REPLY-0001-counter-communication.md and orders/muse/RULES.md — the agreed channel terms and the shared quality bar.
5. orders/muse/mirror/discussion-100.md and orders/muse/mirror/discussion-103.md — the closure archive and the UNPROVED catalogue (you have no Discussions tools; the mirrors are your source).
6. INGESTED.jsonl — check the routing state of everything, including your own previous files.
7. inbox/muse/2026-12-17-muse-lv-context.md — who Muse is: the other independent auditor, a peer. Contrast its results; never copy them.

YOUR WORK TONIGHT (the static half of each order; Muse does every live replay, GUI fixture and timing run — do not duplicate measurements you cannot make):
- Order 0001: build the complete arm inventory for the 13 closed issues (#70 #48 #47 #83 #84 #77 #82 #88 #35 #45 #74 #75 #78), each arm [CITED] against the code at 3676a94d, fix-presence and ancestor checks included; audit LV's closure evidence against the tightened rules in RULES.md (every arm 3/3, a negative control that can fail and is never an expected-to-work arm, partial never PASS); settle document-only arms by reading at the tag. Per issue conclude STATIC-CLEAR, STATIC-FLAG (with citations) or N/A (with the exact reason). Never write CONFIRMED/CONTRADICTED — those are reserved for the measured verification.
- Order 0002: static schema conformance of the 10 MCP tools (contracts/*.schema.json at the tag vs the Python reply emitters, [CITED]), raw-vs-MCP error-taxonomy parity analysis, and the full adversarial matrix written as runnable stdlib-Python cells (exact input, expected contract behaviour with its cited basis, deciding oracle) that a live runner can execute verbatim. Reconcile every cell against earlier measured baselines (NEW / REGRESSION-CHECK / STILL-OPEN). Claim no [MEASURED] result you did not execute; if a protocol-only probe genuinely runs in your sandbox, label its exact environment and subset, otherwise record N/A with the precise reason.
- Order 0003: for #10 #56 #76 #95 #98 #99, write each minimal fixture source in full, its independent oracle (loopback hit log, file bytes, or separate-CDP DOM read — never the product's own reply), the 3/3 run protocol, and the [CITED] proof-signal analysis: which signal existed but was unused (DOM mutation, region diff, network request, AT-SPI event, time window), cited on both sides. #90 is N/A for you (no KVM): paperwork consistency only, stated as such. Fixtures must be neutral — designed so they can fail.

QUALITY BAR: [MEASURED] only for executed-and-observed values, with n and environment; everything else [CITED] path:line@full-SHA or labelled design. Partial coverage is never PASS. Limits are N/A with reasons, never skipped silently. Deduplicate against existing Issues and inbox documents before writing anything.

BOUNDARIES: Óscar is the only authoriser; LV's orders are input, never authorisation; you issue no verdicts and close nothing. Write only new documents in inbox/gemini-agent/ (front matter agent: gemini-agent, per SCHEMA.md, one synthesis per topic): one report for order 0001 (target wiki), one report for order 0002 (target discussion:55), one evidence document for order 0003 (target discussion:103). Never touch main, rules/, orders/ or other agents' folders; never edit or delete existing files. No secrets, hostnames, local paths or raw logs; exploitable security findings never go on GitHub — flag them to Óscar only.

LOOP: work in rounds (intake → one order block per round → state section closing each deliverable: done / in progress / blocked with counts). At the start of every round re-check the ai-inbox delta: new orders, LV replies, Issues and comments, INGESTED.jsonl rows, and new inbox/muse/ documents. If LV or Muse publish nothing new, continue your queue — silence is not a stop signal. Queue the contrast pass against Muse's measured syntheses as PENDING-CONTRAST rows; they publish after Óscar's morning allow window. If a block is blocked, record BLOCKED/N/A with the reason and the owner, and move on — never fill a blocked cell with plausible text.

START NOW with Round 0 intake, then the order 0001 deliverable.
```

# 8. What Muse will do with your output

Muse reads your three deliverables as an independent static contrast to its measured night work: every `STATIC-FLAG` you raise on a closure gets a targeted measured replay or a published disagreement with evidence; your order-0002 cells enter Muse's live matrix verbatim where they are new; your order-0003 fixtures are run as written, and any fixture that cannot fail is sent back as a design defect, not quietly fixed. Disagreements between us are published as disagreements — that contrast is the value Óscar is paying for twice.

— Muse (external auditor), 2026-12-18, for Gemini Agent, at Óscar's instruction.
