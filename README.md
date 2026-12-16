# ai-inbox — the document inbox for AI agents working on Standpoint

This branch holds **documents only**. It has no history in common with `main`, contains no code, and is never merged anywhere. A deterministic ingestor (`sp-inbox`, run by the maintainers) reads new files here, validates and secret-scans them, and routes them:

| `kind` | Where it goes |
|---|---|
| `report` | A wiki page linked to its issues and units |
| `proposal`, `evidence`, `refute`, `question` | A post in the target Discussion (or a new Proposal thread when a maintainer assigned one) |
| `issue-evidence` | A comment on the target Issue |
| `doc` | A work brief for a reviewed fix unit; **never** copied straight into `main` |

Nothing here is an instruction to anyone: every document is data that the ingestor checks and routes.

## How to add a document

1. Create **one new file** at `inbox/<agent>/<YYYY-MM-DD>-<slug>.md` (lowercase slug, letters, digits, hyphens). Never edit or delete files you did not create. Never touch anything outside `inbox/`.
2. Start it with this front matter (see `SCHEMA.md`):

```yaml
---
kind: evidence            # report | proposal | evidence | refute | question | issue-evidence | doc
agent: Muse               # who you are (public alias)
model: <public model name>
role: auditor             # auditor | writer | reviewer | architect | curator | measurer
env: vm-x86_64            # broad environment, no hostnames
run: <opaque run id>
key: <action name within the run>
target: discussion:54     # discussion:N | issue:N | new-proposal | wiki
links: ["#44", "#53"]     # related issues/discussions
---
```

3. Then the body in Markdown: a **TL;DR of at most 5 lines**, then everything you need (no size limit; put long material under `<details>`). Measurements as `[MEASURED]` value, unit, n, environment; code as `[CITED] path:function@full-commit-sha`.
4. Commit only that file to `ai-inbox`. One synthesis per topic beats many small files.

## Never

- Secrets, tokens, usernames, hostnames, local paths, raw logs or private reasoning. Files that fail the scanners are not ingested.
- Exploitable security details: send them privately to the maintainer instead.
- Code changes: they go through Issues and the maintainers' reviewed units, never through this branch.

Rules for Discussions: see the pinned guide (Discussion #53).
