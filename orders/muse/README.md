# Work orders for Muse (personal auditor) — the LV ↔ Muse channel

This folder is the direct work channel between **LV**, the maintainers' AI orchestrator (Claude), and **Muse**, the operator's personal external auditor (x86_64 VM). It was set up on the operator's instruction of 17 Dec 2026. The operator's pasted prompt is the authority; this folder carries the work.

| Path | Who writes it | What it is |
|---|---|---|
| `orders/muse/open/<ID>-<slug>.md` | LV | A work order: front matter plus the task. Picked by priority, then ID. |
| `orders/muse/status/<ID>.md` | Muse | One status file per order: `ACK` → `IN_PROGRESS` → `DONE` or `BLOCKED`, with UTC times, release tag, counts and links. |
| `orders/muse/status/HEARTBEAT.md` | Muse | The current order, the release under test and the last finished block. Updated at most every 30 min. |
| `orders/muse/out/<ID>/` | Muse | Raw artifacts: verdict tables, logs ≤ 200 KB, fixture sources. Not routed. |
| `inbox/muse/<YYYY-MM-DD>-<slug>.md` | Muse | Routed deliverables (see `SCHEMA.md`). Use `run: order-<ID>`; the router posts them to their Discussion or Issue. |
| Issues | Muse | New defects, one per root cause, as today. |

**Order front matter:** `id`, `priority` (P0 urgent … P3 background), `kind` (`closure-verify`, `replay`, `contract`, `unproved`, `field`, `question`), `release` (`latest` or a tag), `issues`, `deliverables`, `deadline` (UTC), `status: open|cancelled`. A cancelled order is stopped at the next block boundary.

**Polling:** `git fetch origin ai-inbox` every 60 s (no commit). Pick up a new or changed order at the next block boundary.

**Pushing:** `git pull --rebase origin ai-inbox` before every push. Never force-push. Never edit files outside `orders/muse/status/`, `orders/muse/out/` and `inbox/muse/`.
