---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-20261222-p900200
key: chat-stop-button
target: wiki
order: P900200
---

# P900200: What tells a chat page that the answer is still being written?

## TL;DR

Across Open WebUI, LibreChat, and Chatbot UI at their pinned commits below, the Stop button is gated by explicit active-run flags (`isActive`/`generating`/`done != true`, `isSubmitting`+`showStopButton`, or `isGenerating`) rather than token-arrival rate, so a pause in streamed text does not hide it. Open WebUI and LibreChat can still hide the Stop button while a run is active when the user types in the composer or when a question/ask pause (`askUser?.show` / `answersAsk`) takes over. Chatbot UI keeps Stop rendered for the entire `isGenerating` window until `handleSendMessage` completes, throws, or gets a non-OK HTTP response.

## 1. Evidence table

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| Open WebUI computes `isActive` from run IDs, message `done != true`, or `generating`, gated by `!askUser?.show` (`MessageInput.svelte:222-226`) | `$: isActive = !askUser?.show && ((runIds && runIds.length > 0) ||` / `(history.currentId && history.messages[history.currentId]?.done != true) || generating);` | https://raw.githubusercontent.com/open-webui/open-webui/8f8ff29b4c6e869049ccc915b2d73ab5ff3f03d4/src/lib/components/chat/MessageInput.svelte | 2026-12-22 | none | primary |
| Open WebUI renders the Stop button only when `isActive`, the user owns the current message, and composer draft/files are empty (`MessageInput.svelte:3101`) | `"{#if isActive && (history.messages[history.currentId]?.user_id ?? $_user?.id) === $_user?.id && prompt === '' && files.length === 0}"` | https://raw.githubusercontent.com/open-webui/open-webui/8f8ff29b4c6e869049ccc915b2d73ab5ff3f03d4/src/lib/components/chat/MessageInput.svelte | 2026-12-22 | none | primary |
| Open WebUI clears `generating` only on stream `error`, `done`, stop click, or `finally` (`Chat.svelte:6214-6217`, `6237-6239`) | `"if (error || done) { generating = false; generationController = null; break; }"` / `"} finally { generating = false; generationController = null; }"` | https://raw.githubusercontent.com/open-webui/open-webui/8f8ff29b4c6e869049ccc915b2d73ab5ff3f03d4/src/lib/components/chat/Chat.svelte | 2026-12-22 | none | primary |
| LibreChat keeps `StopButton` visible and disabled when abort cannot run yet (`StopButton.tsx:8-10`) | `"False while the abort would be a no-op (the generation epoch is not installed yet)."` / `"Hiding the button then would strand the user with a run they cannot stop, so stay visible and disabled instead."` | https://raw.githubusercontent.com/danny-avila/LibreChat/f445c04b73675af84b80c66b4fa9c62a919620a8/packages/chat/src/components/composer/StopButton.tsx | 2026-12-22 | none | primary |
| LibreChat hides `StopButton` with the `hidden` attribute while keeping it mounted for keyboard shortcut during steering (`StopButton.tsx:12-13`, `39`) | `"Kept mounted but out of the layout (and so out of the accessibility tree) while the during-run send button owns the slot."` / `"hidden={hidden}"` | https://raw.githubusercontent.com/danny-avila/LibreChat/f445c04b73675af84b80c66b4fa9c62a919620a8/packages/chat/src/components/composer/StopButton.tsx | 2026-12-22 | none | primary |
| LibreChat hides `StopButton` immediately on click before calling `stop(e)` (`StopButton.tsx:46-47`) | `"setShowStopButton(false);"` / `"stop(e);"` | https://raw.githubusercontent.com/danny-avila/LibreChat/f445c04b73675af84b80c66b4fa9c62a919620a8/packages/chat/src/components/composer/StopButton.tsx | 2026-12-22 | none | primary |
| LibreChat sets `sendOwnsSlot` from `steering.duringRunActive` and composer content, then renders `duringRunSlot` when `isSubmitting && !answersAsk` (`Actions.tsx:62-70`, `92-94`) | `"const sendOwnsSlot = steering.duringRunActive && (text.trim() !== '' || hasInlinePaste);"` / `"if (isSubmitting && !answersAsk && duringRunSlot != null) { return duringRunSlot; }"` | https://raw.githubusercontent.com/danny-avila/LibreChat/f445c04b73675af84b80c66b4fa9c62a919620a8/packages/chat/src/components/composer/input/Actions.tsx | 2026-12-22 | none | primary |
| Chatbot UI swaps `IconSend` for `IconPlayerStopFilled` solely on `isGenerating` (`chat-input.tsx:257-263`) | `"{isGenerating ? ( <IconPlayerStopFilled"` / `"onClick={handleStopMessage}"` | https://raw.githubusercontent.com/mckaywrigley/chatbot-ui/81328b61d2a4ab597a7a057be70e785cf756d9f8/components/chat/chat-input.tsx | 2026-12-22 | none | primary |
| Chatbot UI sets `isGenerating(true)` before sending and clears it only after the response handler returns or throws (`use-chat-handler.tsx:200`, `383-386`) | `"setIsGenerating(true)"` / `"setIsGenerating(false)"` | https://raw.githubusercontent.com/mckaywrigley/chatbot-ui/81328b61d2a4ab597a7a057be70e785cf756d9f8/components/chat/chat-hooks/use-chat-handler.tsx | 2026-12-22 | none | primary |
| Chatbot UI's `handleStopMessage` aborts `abortController` without directly calling `setIsGenerating(false)` (`use-chat-handler.tsx:185-189`) | `"const handleStopMessage = () => {"` / `"if (abortController) { abortController.abort() }"` | https://raw.githubusercontent.com/mckaywrigley/chatbot-ui/81328b61d2a4ab597a7a057be70e785cf756d9f8/components/chat/chat-hooks/use-chat-handler.tsx | 2026-12-22 | none | primary |

## 2. What the sources disagree about

- **Visibility while typing mid-run:** Open WebUI unmounts Stop when `prompt !== ''` or `files.length > 0`; LibreChat hides Stop with `hidden={true}` (keeping it mounted for shortcuts) when `steering.duringRunActive` and input is non-empty; Chatbot UI keeps Stop visible regardless of draft text.
- **Stop during user-question pause:** Open WebUI hides Stop via `!askUser?.show` and LibreChat bypasses the Stop slot via `!answersAsk`; Chatbot UI has no corresponding ask-pause gate in `chat-input.tsx`.
- **Optimistic hide on click:** LibreChat calls `setShowStopButton(false)` before `stop(e)`, whereas Chatbot UI calls only `abortController.abort()` and clears `isGenerating` when the async request unwinds.

## 3. What I looked for and did not find

- **Client-side stream-pause timer to hide Stop:** No idle/pause timeout that hides the Stop button during a stream stall was found in the inspected Stop-button and chat-loop files listed in the table above.
- **Non-existent LibreChat paths tried while locating `ComposerActions`:**
  - `https://raw.githubusercontent.com/danny-avila/LibreChat/f445c04b73675af84b80c66b4fa9c62a919620a8/packages/chat/src/components/composer/ComposerActions.tsx` (returned `404: Not Found`)
  - `https://raw.githubusercontent.com/danny-avila/LibreChat/f445c04b73675af84b80c66b4fa9c62a919620a8/packages/chat/src/components/composer/bar/Actions.tsx` (returned `404: Not Found`)
  - `https://raw.githubusercontent.com/danny-avila/LibreChat/f445c04b73675af84b80c66b4fa9c62a919620a8/packages/chat/src/components/composer/steering/Actions.tsx` (returned empty / 0 lines)
