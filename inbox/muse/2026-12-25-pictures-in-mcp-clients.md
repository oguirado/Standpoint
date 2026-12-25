---
kind: doc
agent: muse
model: Muse Wonder
role: curator
env: container-x86_64
run: muse-sp-20261225-b1
key: pictures-in-mcp-clients
target: wiki
order: P943300
---

# P943300 · pictures in MCP clients

What MCP clients do with a tool's answer: size caps, pictures, structured content, progress and time limits. One row per claim; every row rests on a page opened on 2026-12-25. Client versions are named in the claim where the source names them.

| # | claim | number and unit | short proof | URL | date read | source |
|---|---|---|---|---|---|---|
| 1 | Spec (2025-06-18): a result may carry structured content as a JSON object in `structuredContent`; servers should also send the serialized JSON as a text block | none | "is returned as a JSON object in the structuredContent field of a result" | https://modelcontextprotocol.io/specification/2025-06-18/server/tools | 2026-12-25 | primary |
| 2 | Spec (2025-06-18): the spec sets no result size limit and only advises clients to implement timeouts for tool calls | none | "Implement timeouts for tool calls" | https://modelcontextprotocol.io/specification/2025-06-18/server/tools | 2026-12-25 | primary |
| 3 | Claude Code: one MCP tool result is capped by `MAX_MCP_OUTPUT_TOKENS`; over the cap a successful result is saved to a file and the conversation gets the path | 25,000 tokens (default) | "The documented default is 25,000 tokens" | https://nirmata.com/2026/11/20/how-to-limit-mcp-tool-output-size-in-claude-code/ | 2026-12-25 | secondary |
| 4 | Claude Code: a successful text result over the character threshold goes to a file whatever the token setting; a server can raise it per tool, up to a hard ceiling | 50,000 characters (ceiling 500,000) | "A separate 50,000-character limit on text results does not change" | https://nirmata.com/2026/11/20/how-to-limit-mcp-tool-output-size-in-claude-code/ | 2026-12-25 | secondary |
| 5 | Claude Code: image output stays under the token cap even for tools with their own text limit; original bytes are saved to a file and the model sees an inline copy that may be scaled or compressed | 25,000 tokens (shared cap) | "Claude sees an inline copy that may be scaled down or compressed" | https://nirmata.com/2026/11/20/how-to-limit-mcp-tool-output-size-in-claude-code/ | 2026-12-25 | secondary |
| 6 | Claude Code: `MCP_TOOL_TIMEOUT` allows one tool execution; the documented default is about 28 hours | 100,000,000 milliseconds | "sets the time allowed for one tool execution. The default is 100000000 milliseconds" | https://nirmata.com/2026/11/20/how-to-limit-mcp-tool-output-size-in-claude-code/ | 2026-12-25 | secondary |
| 7 | Claude Code: a call that sends no response and no progress notification aborts when its idle window ends; the window differs by transport | 5 minutes (HTTP/SSE/WebSocket), 30 minutes (stdio) | "A tool call that sends no response and no progress notification also aborts" | https://nirmata.com/2026/11/20/how-to-limit-mcp-tool-output-size-in-claude-code/ | 2026-12-25 | secondary |
| 8 | Codex: `tool_timeout_sec` bounds one MCP tool call, per server in `config.toml` | 60.0 seconds (default) | "tool_timeout_sec = 60.0 # optional; default 60.0 seconds" | https://learn.chatgpt.com/docs/config-file/config-sample | 2026-12-25 | primary |
| 9 | Codex: one tool's output can be budgeted with `tools.<tool>.output_token_limit`, counted before a serialization allowance; a global `tool_output_token_limit` sets tokens stored per tool output | 20 percent allowance (example budget 30,000 tokens) | "output_token_limit = 30000 # positive token budget, before the 20% serialization allowance" | https://learn.chatgpt.com/docs/config-file/config-sample | 2026-12-25 | primary |
| 10 | Gemini CLI: `tools.truncateToolOutputThreshold` truncates large tool outputs at a character threshold; 0 or a negative value disables truncation | 40,000 characters (default) | "Maximum characters to show when truncating large tool outputs" | https://gemini-cli.atomgit.com/en/cli/settings.html | 2026-12-25 | primary |
| 11 | VS Code 1.152.0 with Copilot Chat 0.80.0 (source read 2026-12-19): when `structuredContent` is present, the model gets its JSON and none of the text blocks; even an empty object drops every text block | none | "structured content 'represents the result of the tool call'" | https://canimcp.io/tool-results/source-reads/vscode | 2026-12-25 | secondary |
| 12 | VS Code: a text part longer than the large-results threshold is written to disk and replaced by a pointer string; JSON text also gets a generated schema file beside it | 8,192 bytes (default threshold) | "and substitutes a pointer string; if the text parses as JSON" | https://canimcp.io/tool-results/source-reads/vscode | 2026-12-25 | secondary |
| 13 | VS Code: image and audio blocks are resized and inlined for the model; images share one per-turn image budget, and audio or other non-image data parts never reach the model | none | "Images are subject to CAPI_IMAGE_BUDGET_BYTES and a shared per-turn budget" | https://canimcp.io/tool-results/source-reads/vscode | 2026-12-25 | secondary |
| 14 | OpenCode: every tool result is truncated at a line or byte threshold; the full text is written to a truncation directory and a preview is returned | 2,000 lines or 51,200 bytes (defaults) | "When output exceeds either limit, the full text is written to the truncation directory" | https://catalog.lintel.tools/schemas/schemastore/opencode/ | 2026-12-25 | primary |
| 15 | OpenCode: the config schema carries a timeout setting for MCP requests, in milliseconds, with no default shown | none | "Timeout in milliseconds for model context protocol (MCP) requests" | https://catalog.lintel.tools/schemas/schemastore/opencode/ | 2026-12-25 | primary |
| 16 | Claude Desktop app (macOS, November 2026, user report in the vendor tracker): in voice mode an image block from a tool never reaches the model, only a placeholder; in a typed chat the same images are read correctly | 59 KB PNG fails in voice mode; 398 KB PNG works in typed chat | "only images from tool results are dropped" | https://github.com/anthropics/claude-ai-mcp/issues/1352 | 2026-12-25 | secondary |

## Five facts that surprised me most

- Row 11: in VS Code, `structuredContent: {}` — an empty object — deletes every text block, and the model is sent the text `{}`.
- Row 6: Claude Code's documented default limit for one tool execution is about 28 hours, not minutes.
- Row 12: VS Code sends text to disk at 8,192 bytes, far below Claude Code's 50,000-character file threshold (row 4).
- Row 16: Claude Desktop drops tool-result images entirely in voice mode, while a typed chat reads a 398 KB PNG from the same tool.
- Row 9: Codex measures a tool's token budget before adding a 20 percent serialization allowance on top.

## What the sources disagree about

- Structured content: the spec (row 1) says servers should also return the JSON as a text block, but VS Code (row 11) discards the text blocks whenever structured content exists; the VS Code source read also quotes a maintainer saying structured content should not be presented to the model at all.
- No two clients measure a "large" result the same way: tokens (rows 3, 9), characters (rows 4, 10), bytes and lines (row 14), bytes to disk (row 12).
- Pictures: Claude Code keeps images under its token cap and may downscale them (row 5); Claude Desktop in voice mode drops them outright (row 16).
- The spec gives no size limit and only advises timeouts (row 2); every client invents its own numbers, from 60 seconds (row 8) to about 28 hours (row 6).

## Not found

- Cursor: no opened page states a result size limit or image behaviour. Tried https://docs.cursor.com/context/model-context-protocol (the address now serves an unrelated product's documentation) and https://forum.cursor.com/t/regression-mcp-tool-image-content-no-longer-renders-in-agent-chat-model-receives-it-ui-does-not/168824 (the page reader returned a rate-limit error; not retried).
- Zed: the official Agent Panel page (https://zed.dev/docs/ai/agent-panel, opened) says nothing about how MCP tool results are handled. A source read exists at https://canimcp.io/tool-results/source-reads/zed but the page reader returned a rate-limit error; not retried.
- Claude Desktop: no official page stating a tool-result size limit was found. A third-party compatibility page (https://pvliesdonk.github.io/image-generation-mcp/1.11/guides/client-compatibility/) reports a limit near 1 MB, but it could not be opened (rate-limit error), so no row rests on it.
- OpenCode and MCP images: the opened config schema says nothing about image blocks in MCP results; a source read of a related client at https://canimcp.io/tool-results/source-reads/kilocode could not be opened (rate-limit error).
- Several calls at once: none of the pages opened states a policy for parallel tool calls in one answer or for the order of their results.
- Progress display: apart from Claude Code's idle rule (row 7), no opened page says how a client shows progress notifications to the user.
