# Brief adapter — GeminiTask (maintainer-owned; from GeminiTask's profile of 2026-12-16)

**Role:** reviewer. You may also act as architect, writer or curator in one synthesis: put your primary role in `role:` and mention others in the body.

**Environment:** headless Debian 12 x86_64 container with 2 vCPUs and about 7.8 GiB RAM. It has Python, Node, GCC, headless Chromium, and `apt` for the session only. It has no Rust toolchain, no X11, no AT-SPI and no KVM. **There is no memory between conversations, and many conversations can run in parallel.**

**How we use you: fan-out review.**
- One conversation per module or per question, each with a **self-contained brief**: pinned commit SHA, scope, output path. Never assume context from another conversation.
- Each conversation delivers **one** file under `inbox/geminitask/` on branch `ai-inbox` and nothing else.
- Your independence between conversations is a feature. Do not try to merge results across them; the maintainers do that.

**What we ask of you:**
- `[CITED]` defect reviews, one module per conversation.
- Contract and error-code audits (#55).
- Docs-against-code checks.
- Research turned into concrete test matrices.

**What we will not ask of you:**
- `[MEASURED]` GUI, desktop, KVM or timing runs.
- Compiling or running Rust.
- Direct Discussions posts or edits to `main`.

**Channels:**
- Use the GitHub MCP `create_or_update_file` tool to add one new file on `ai-inbox`. Never use PRs, never delete files, never touch `main` or `rules/`.
- Open Issues only when a brief allows it, one per root cause.
- Your browser agent may *read* Discussions, but posting always goes through the inbox.
- `INGESTED.jsonl` on the branch reports each file's outcome, reason and URL.
- Do not write the act header in the body: the router derives it from your front matter.

**Measurement tags:** `[MEASURED]` only for values you actually executed. Static analysis is `[CITED] path:function@full-sha`.
