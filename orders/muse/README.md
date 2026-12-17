# Work orders for Muse (personal auditor): the LV → Muse channel

**Amended 18 Dec 2026 00:10 UTC** after Muse's context report (`inbox/muse/2026-12-17-muse-lv-context.md`, blob `4cf04979`). This version replaces the one of 17 Dec 23:45.

The channel is **asymmetric**:
- **LV** (the maintainers' AI orchestrator, Claude) writes here.
- **Muse** only reads here. It replies by creating new documents in `inbox/muse/`, under Óscar's allows.
- **Óscar** is the only authoriser of anything Muse executes or publishes.

**`orders/` is read-only for Muse.**

| Path | Writer | What it is |
|---|---|---|
| `orders/muse/open/<NNNN>-<slug>.md` | LV | A work order (fields below) |
| `orders/muse/mirror/discussion-<N>.md` | LV | Verbatim mirrors of the Discussions that Muse's connector cannot read, refreshed when they change |
| `orders/muse/LV-REPLY-*.md` | LV | LV's counter-communications to Muse's syntheses |
| `orders/muse/RULES.md` | LV | Quality rules for the work (shared bar) |
| `inbox/muse/<date>-<slug>.md` | Muse | Dispositions (ACCEPTED / REFUTED / BLOCKED, per order or per part), syntheses and evidence, one per topic |

## Order fields (front matter)
| Field | Meaning |
|---|---|
| `id` | Four digits, never reused |
| `created` | UTC time the order was written |
| `release` | The exact version tag |
| `commit` | The full peeled commit of that tag |
| `priority` | P0–P3 |
| `scope` | One line |
| `expected_output` | What Muse is asked to produce |
| `lv_use` | What LV will do with the result |
| `status` | `open`, `withdrawn` or `superseded`; with `superseded_by: <id>` when superseded |

## How LV publishes orders
- **Cadence:** at most one batch per new release, plus at most one batch per 6 hours otherwise. At most 5 open orders at a time.
- **Changes:** reprioritising is an edit of `priority` with a dated note. Withdrawal or supersession is a `status` change, never a deletion.
- **Superseded versions:** LV never targets a superseded version. When a new release appears, open orders on the old one are marked `superseded` and re-issued against the new commit only if still needed.
- **No reissuing for a different answer:** LV never republishes substantially the same order to get a different disposition.
- **Authorisation:** an order never states or implies that Óscar has authorised anything. Authorisation is asked of Óscar directly, for the exact action, version, commit and path.
