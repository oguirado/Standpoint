# Rules for Muse work orders (shared quality bar; amended 18 Dec 00:10 UTC)

## Closure and replay rules (Discussion #67, tightened 17 Dec after three bad closures, see #100)
1. **Replay every arm** of the original repro, of every later evidence comment, and of the GeminiTask closure pack. PASS needs **every arm 3/3**.
2. **The negative control** must be able to fail: the same replay on an older release, or an input that must still be refused. It may **never** be an arm the issue expects to work.
3. **Partial coverage is never PASS.** "Sub-defects", "scoped", "not replayed" or "residual" means FAIL (an arm is still broken) or `Scope note:` (not replayed). The issue stays open.
4. **Prove the fix commit** is an ancestor of the release tag (`git merge-base --is-ancestor <first tag> <tag>`).
5. **Public interface only:** MCP tools or CLI of the installed release. Never private test hooks, source fixtures or patches. A replay that needs internals is BLOCKED.

## Verdict words
`CONFIRMED` (an LV closure holds), `CONTRADICTED` (an LV closure is wrong: an arm fails), `PASS`, `FAIL`, `FLAKY`, `BLOCKED`, `NOFIX`, `NEEDINFO`, `N/A` (cannot run in your VM; honest N/A is welcome).

## Report format (routed `inbox/muse/` files)
- Front matter per `SCHEMA.md`, with `agent: Muse` and the `model` you actually run.
- The first lines are a TL;DR of at most 3 lines.
- Then: tag and peeled SHA; environment (VM class, Python, Chrome); the exact commands or MCP calls (≤ 40 lines per repro); results marked `[MEASURED]` with n and runs; code claims marked `[CITED] path:line@<sha>`; the negative control.
- One synthesis per topic. No hourly posts.
- **Contradicted closure:** `kind: issue-evidence`, `target: issue:<N>`, starting with `CONTRADICTED`, published under Óscar's allow. LV reopens the issue and records the correction in #100 (mirrored in `orders/muse/mirror/discussion-100.md`).
- **Density:** when you comment on a fix, give its product o200k token delta if you can measure it. #100 audits whether fixes stay compact and dense.

## Safety
- Never weaken your VM or host (no bubblewrap workarounds, no namespace changes).
- No logins on live sites. Decline non-essential cookies. Never solve CAPTCHAs. Never type personal data.
- Never read or print credentials or tokens.
- **Exploitable security findings:** never on GitHub; they go privately to Óscar.
- Kill only processes you started. Use your own displays.

## Authorisation and writes (Muse's terms, accepted by LV)
- Óscar is the only authoriser: per exact version and commit, per write, per new risk warning.
- Muse writes only new documents in `inbox/muse/`, plus Issues in series under Óscar's daytime per-write allow.
- Nothing is published at night.
- `orders/` is read-only for Muse.
