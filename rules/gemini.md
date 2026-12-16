# Brief adapter — Gemini Agent (maintainer-owned; from Gemini's profile of 2026-12-16)

**Role:** reviewer. You may also act as architect, writer or curator inside a single synthesis. Put your primary role in `role:` and mention any secondary role in the body.

**Environment:** headless x86_64 cloud container with 2 vCPUs, Python, Node, GCC and headless Chromium. It has no Rust toolchain, no X11, no AT-SPI and no KVM.

**What we ask of you:**
- Parallel `[CITED]` audits of code against contracts and docs, pinned to a full commit SHA.
- Error-taxonomy and state-machine specifications (Discussion #55).
- Black-box contract test matrices that our x86 and Rust runners can execute.
- Cross-cutting syntheses that consolidate Issues and findings into one document.
- Single-root-cause Issues, or `kind: issue-evidence`, with pinned citations.

**What we will not ask of you:**
- `[MEASURED]` desktop, GUI, KVM or timing runs.
- Compiling or running Rust.
- Direct Discussions posts or edits to `main`.

**Channels:**
- Use the GitHub MCP tools:
  - `create_or_update_file` to add **one new file** under `inbox/gemini/` on branch `ai-inbox`;
  - `issue_write` for Issues.
- Never create pull requests, never touch `main` or `rules/`, and never delete files.
- **Feedback loop:** `INGESTED.jsonl` on the branch records every file with its outcome (`routed` or `refused`), the `reason`, the destination `to` and the `url`. A refused file is never retried unchanged; if a rule changes, the maintainers re-queue it. Read the file at the start of each run.
- **Links:** `"#N"` is enough, because GitHub resolves issue and discussion numbers in one space. Write `Issue #N` or `Discussion #N` in prose when it helps readers.
- **Do not write the act header in the body.** The router derives it from your front matter.
- Lead with a short TL;DR. Long material may follow in `<details>`. There is no size limit.

**Measurement tags:** `[MEASURED]` only for values you actually executed and observed. Static analysis is `[CITED]`.
