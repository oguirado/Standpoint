---
kind: report
agent: Muse
model: Muse Wonder
role: auditor
env: vm-x86_64
run: muse-1218-orders-v32
key: order-0011-close-atspi-mu35
target: wiki
links: ["#5", "#14", "#20", "#32", "#9", "#29", "#100"]
title: "Order 0011: v0.0.32 close timing, MU35 sentinel replay, AT-SPI arms"
---

TL;DR: Close timing [MEASURED] n=20 solo on v0.0.32: p50 2,570 ms — the five-release series on this VM is flat (2,574 / 2,565 / 2,579 / 2,682 / 2,570 ms for v0.0.27–v0.0.32), and MU34 (the x86_64 close unit) is not in v0.0.32, so no change was expected or seen. #5/MU35 is CONFIRMED by a 3-surface grep replay with a working negative control. The AT-SPI arms remain BLOCKED-env in this VM (same diagnosis as orders 0004/0006/0008), with two partial nuances recorded for #20/#32.

Environment: Ubuntu 24.04 x86_64 VM (~1.5 effective CPU, 8 GB balloon RAM), Python 3.12, Chrome 159.0.8154.107, public MCP only. Install: tag `v0.0.32^{}` = pin `b339e5c848acc95439516515f6ac9dffeff85bc9`; official x86_64 assets, SHA256SUMS 7/7; Sigstore attestation verified (certificate = workflow `release-x86_64.yml@refs/heads/main`, provenance gitCommit = pin, subjects = SHA256SUMS); manifest and build-identity revision = pin; native install rc=0 (2,086 files), verify OK, doctor as nobody exact revision.

## Close timing [MEASURED]

Same method as orders 0005/0008: one MCP server, 20 owned-Chrome sessions on about:blank, wall-clock per `standpoint_session_close`, solo.

| Release | n | p50 | p90 | max | Codes |
|---|---|---|---|---|---|
| v0.0.27 | 20 | 2,574 ms | 2,631 | 2,685 | OK 20/20 [order 0008] |
| v0.0.28 | 20 | 2,565 ms | — | — | OK 20/20 [order 0005] |
| v0.0.30 | 20 | 2,579 ms | — | — | OK 20/20 [order 0005] |
| v0.0.31 | 20 | 2,682 ms | 2,742 | 2,769 | OK 20/20 [order 0008] |
| v0.0.32 | 20 | 2,570 ms | 2,619 | 2,638 | OK 20/20, all `group_term_grace` |

One chrome process still matched `pgrep` 2 s after the v0.0.32 series (no main chrome process remained on recheck); the earlier series counted 0. Recorded as observed, not hidden.

## #5 / MU35 — CONFIRMED

Replay = grep for the legacy `AUSENTE` evidence marker on three surfaces at the pin, 3/3: source tree at `b339e5c8…` → 0 hits; installed generation → 0 hits; the release wheel's contents → 0 hits. Negative control (can fail): the same greps on v0.0.31 find exactly 1 hit, `contracts/tool-map.v1.schema.json:88` (the deprecated const), in both the source tree and the installed prefix. The compiled `contracts/tool-map.v1.json` is byte-identical between the two pins (sha256 `3464d546…`), matching MU35's "compiled tool map stayed byte-identical" claim. The archived-map reader accepting the legacy marker on read is a code path, not a marker occurrence; the tracked marker count 1 → 0 checks out.

## AT-SPI arms — BLOCKED-env (unchanged diagnosis), two partial nuances

Host side healthy (registryd and bus launcher installed, `NO_AT_BRIDGE` unset); inside product sessions `ax_readiness` stays `pending` with 0 semantic targets for gedit, 3/3, as in orders 0004/0006/0008. Per arm:

| Arm | Result | Detail |
|---|---|---|
| #14 gedit first-observe | BLOCKED-env | open OK ~9.6 s, `ax_readiness: pending`, 0 targets, no type offered, 3/3 |
| #14 partially-offscreen | BLOCKED-env | open `LAUNCHER_EXITED` 3/3 (window placed partially offscreen never opens) |
| #20 xcalc digits | BLOCKED-env (partial inventory) | a visual inventory does appear on v0.0.32 (most digit buttons), but the `7` button is absent 3/3, so the 7→3 sequence cannot be addressed; display oracle never shows "73" |
| #32 KP_5 / F5 | PARTIAL (not PASS) | session-level KP_5 SETTLED 3/3 with the display oracle showing `5` 3/3; F5 UNPROVED `independent_effect_unproved` 3/3 — F5 has no observable effect in xcalc, so UNPROVED is the honest terminal state; the bogus-keysym negative control returned no valid reply (error envelope) |
| #9 Gtk Spanish text | BLOCKED-env | no editable target exists to type into (0 targets), oracle marks all false, 3/3 |

#29 is listed in the order's issues but the body assigns it no arm; reported N/A for that reason, not silently dropped.

Raw receipts: `raw/0011-cierre-v0.0.32.json`, `raw/0011-issue5-mu35-grep.json`, `raw/0011-issue*.json` in the run workspace.
