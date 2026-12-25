# Changelog

## 0.0.48 — 2026-12-25

### What you will notice

- **Long plans run to the end.** A plan waits for the screen to hold still and goes on when it answered, wherever that was. In 0.0.47 a harmless change next to a step stopped it. In the same job in the Godot editor, done by the same strong model, 38 of 42 plans of two or more steps ran whole instead of 1 of 13, and it needed 91 calls instead of 179. It found and repaired six faults of a web shop in 7.8 minutes instead of 14.2. In 60 jobs of a small open model 269 of 312 plans of one round sent all their steps; with 0.0.47 it was 15 of 91 in two rounds. It solved about as many jobs as before in a quarter less time ([Tests](#tests)).
- **Four screens for one agent.** With `standpoint mcp --batch` one call moves several screens. One conversation with Claude Opus 5.6 tested 278 small web pages an hour on four screens instead of 102 one after the other, found every fault both times, invented none and used 8 % of the tokens. [How to](docs/BOARD_AGENT.md)
- **A third of the reading by picture.** An agent that works by the picture gets much shorter answers. In the same 19 jobs in Visual Studio Code a small model (Claude Haiku 5.5) got 2,534 letters a reply instead of 7,534, and a job cost it 0.08 dollars instead of 0.27. It solved 19 instead of 18. An answer with the names of the controls is as long as before.
- **Sessions that stay.** Open a page or a program with a name and `keep`, and it goes on when the connection breaks or the client restarts. `standpoint sessions` lists them. The next connection takes them up again. [How to](docs/RUNBOOK.md#keep-a-session-across-connections)
- **Any text.** Up to 64 KiB in one step, in pages and in programs, with accents, tabs, line breaks and characters that have no key: 180 of 180 texts arrived byte for byte in Visual Studio Code, gedit, a terminal, LibreOffice Writer and Chrome.
- **A script instead of many calls.** `standpoint script` runs ordinary Python that opens pages and programs, presses, types, waits and saves pictures, for example a page in two sizes after each change of your code. [How to](docs/RUNBOOK.md#drive-it-from-a-script)
- **The environment that you choose.** Give a program its working folder, its variables, a home that stays, or your own home and `sudo` if you allow it. [How to](docs/RUNBOOK.md#choose-the-environment-of-a-program)
- **The picture first.** An agent that works by picture gets the picture and nothing that it did not ask for.
- **Less code.** About 17,700 lines fewer than 0.0.47, and the same 139 recorded tasks solved. Most of them are three old ways to a virtual machine and tests that now live beside the program.

### Gone

- The three older ways to a virtual machine: the prepared machine, the saved VNC and SPICE consoles, and the serial line. Install Standpoint in the machine and start it there over `ssh`. [A computer of its own for an agent](docs/AGENT_INSTALL.md#a-computer-of-its-own-for-an-agent)
- With them go `kind: "vm"`, the action `guest_click`, the `endpoint_*` tools, the `standpoint host endpoint-*` commands, the viewer options of `standpoint-host`, the `session` target and the `serial_sessions` of a plan, the `routes` of `standpoint doctor`, and the `--skip-vm` option. Receipts, journals and saved records of those three ways stay on your disk; 0.0.47 reads them.

### For the agent

- **THRU9** (`7adf2b8c`) Every action by picture is a step of a plan, also `double_click`, `drag`, `scroll`, a key with a `count`, and `hold`, for example `{"kind":"hold","keys":["d","space"],"ms":600}` to run and jump. A dialog that opens ends the plan with `dialog_open` and the picture of it. A step whose effect was not proved is named at the end (`unproved_steps`), and nothing is sent twice.
- **TEXT9** (`ec330701`) `{"kind":"paste","text":"…"}` inserts exactly that. `{"kind":"copy","text":true}` gives back what is selected. `result.delivery.text.by` says how a text went.
- **SEEN9** (`97f224ad`) A look at the picture alone asks the program for no names.
- **SCRP9** (`cb3279be`) `standpoint script FILE`, or `-` for the standard input, here or through `ssh`. `standpoint script --help` is the whole reference.
- **LIFE9** (`3ccd8eba`) `keep` on opening, `standpoint sessions`, `standpoint sessions close NAME`. Ten of ten servers that were killed in the middle of work were taken up again by the next one.
- **ENV9** (`b425ff1f`) `cwd`, `env`, `home` and `privileges` in `launch`. `standpoint mcp --allow home,sudo` is the person's consent for the last two.
- **WITN9** (`2c989f69`) `replace` leaves nothing of the old text behind, a text that the page takes back is not called done, a page that works for more than two seconds after a press keeps its session, and a small window that a page opens can be used like the page.
- **MEND9** (`d3bfb213`) `hold` is a step of a plan, `~/` in `argv` and `cwd` means the home of the account, and every sentence of the documents was held against the code.
- **GAPS9** (`fba6ea8f`) When a window closes by itself, the rest of a plan does not go into the window below. A paste that nobody took ends the plan. The clipboard goes back to its older text only after the new one was taken.
- **SCRB9** (`4c82f6fe`) A script never sends an act twice when an answer is late, waits while a person has the control, and closes only what it opened.
- **RUNR9** (`e4c3eb84`), **LABX9** (`0787e882`) Code that nobody called and private tests are gone from the sources.
- **BOAR9** (`45bde649`) `standpoint mcp --batch` adds one tool, `standpoint_batch`: one call, one act on each screen. Off unless you ask for it.

### For the person

- **TAKE9** (`d8d43e41`) One press on **Take control** ends a plan of holds, keys or texts. Before, a press between two steps could be lost.
- **SAFE9** (`1f655b62`) Taking `--allow home,sudo` away also counts for sessions that are already kept. A session that is taken up again has its window. When its keeper dies, everything of a session ends. Nothing that was typed stays on the disk after a close. Names from a page cannot write control codes into your terminal.
- **CUT9** (`37cb2f40`), **INST9** (`8fec3a53`) A smaller program and a smaller installer.

### Tests

- **What the builds are.** The recorded tasks, the provoked faults and the two jobs of the strong model were run on this version, all but its last repair, which is told below. The jobs of Claude Haiku used build `7adf2b8c`, which had eight of these changes; the four screens were measured on a build of the night before. Jobs, pages and programs are our own: your work will differ.
- **139 recorded tasks**, repeated without a model on three kinds of machine: 133, 130 and 128 were solved, as many as with 0.0.47 on the same machines. They were recorded on another desktop, and some windows have another size on these.
- **60 jobs of a small open model** (Muse Glimmer 1.5, 30B, on one GPU), 40 in Visual Studio Code and 20 on a Git forge, by the screen: 48 solved with 0.0.47 and 44 with a build of an hour before this release, a difference that may be chance. Mean minutes a job: 16 and 12 in the editor, 12 and 8 on the forge. It said that a job was done when it was not 5 times and 4 times. In that build a plan no longer brought the names of the controls after one look at the picture alone. That was found in these runs and repaired: on this version ten jobs with names were repeated, and all ten were solved, none of them falsely.
- **Visual jobs** of the same model, by eye, in Krita, Impress, Blender and other programs, 80 with each build: 34 solved with a build of 0.0.47 and 26 with `7adf2b8c`; it said "done" wrongly 27 and 37 times. This may be chance too, but a model that does more in one plan looks less often: tell a small one to look once more before it says that it is done.
- **19 jobs of Claude Haiku 5.5** in Visual Studio Code with each version: 18 and 19 solved, 30.9 and 26.7 calls a job.
- **Two jobs of a strong model** (GPT-6.3 Astra), once with each version. In the Godot editor: 14.0 and 11.2 minutes, 179 and 91 calls, 10.9 and 6.7 million tokens read. Six faults of a web shop, found with Chrome's own tools and repaired: 14.2 and 7.8 minutes, 148 and 57 calls, 8.0 and 3.5 million tokens.
- **Four screens.** Twelve small web pages with three planted faults each, in blocks that took turns, by Claude Opus 5.6: 36 of 36 faults found one page after another, and 36 of 36 with four screens. Jobs in programs (LibreOffice Calc, a drawing, Godot): 195 seconds on four screens instead of 455 one after another, 12 of 12 right.
- **Provoked faults.** 1,200 acts on windows made to deceive: 30 times it said that an effect was proved when it was not, as often as 0.0.47. No session was lost; with 0.0.47 two were. Nothing was sent twice, nothing went into another place, and no plan went on after a dialog.
- **The private tests of the core**: 830 pass, none fails.

### Known limits

- `SETTLED` says that the input went out and that something changed then. A clock, a message elsewhere, a tool tip or a light that comes half a second after the pointer can still be taken for the effect: 30 times in 1,200 acts on windows made to provoke it, half of them on dead places. The reply names the part that changed: look at it.
- A press still takes 1.0 to 1.5 seconds in most programs. More than a third of the time of a strong model in the Godot editor passes there. The next version works on it.
- In Visual Studio Code one text with accents in ten was lost on a busy computer, and the marked text with it. The reply was `UNPROVED`: look before you save. In 0.0.47 every one was lost.
- `UNPROVED` still comes when the screen moves by itself, or when less than a second passed between the look and the press.
- If the window of a killed server stays open, close it by hand.
- When the folder of recordings has no room, a start fails with a bare "Internal error"; make room and start the server again.
- While you have the control, the agent can still ask for a picture. Close its turn first if you type something that it should not see.
- The agent gets names for what is in view. It has to scroll for the rest, and `outside_view` tells how much there is. Visual Studio Code and other Electron programs name their controls if you add `--force-renderer-accessibility` to `argv`.

## 0.0.47 — 2026-12-25

### What you will notice

- **Long office work gets done.** In office jobs of up to 50 minutes, a small open model on one GPU did 96 % of the parts right (403 of 418, 20 jobs), against 81 % with the code of 0.0.46 (677 of 836, 40 jobs) and 53 % with 0.0.45 (223 of 418, 20 jobs). A job took 11 minutes instead of 34 to 37.
- **A whole form in one step.** The agent types into fields by their name, chooses from lists, replaces what stands there, and presses Save, up to 64 steps in one plan.
- **It sees every control.** On a screen with 60 fields it was given 27 by name; now all of them, and it is told how many stand above and below the view.
- **It believes what it sees.** When the screen stood still since the agent looked, the agent presses, and something else changes, the reply says so: `SETTLED`. In our 139 recorded tasks, with 1.2 seconds of thinking before each press, 323 of 382 acts were confirmed instead of 258, and none of 200 presses on dead buttons was.
- **Take control works at once**, also while the agent waits for a page: 0.2 to 0.8 s in our tests. Before, a request could be lost after five seconds.
- **Each window has a number** in its title, and the windows of several machines count together. `standpoint mcp` opens the window by itself.
- **Tables go into LibreOffice Calc in one go**, with accents and `€`.
- **LibreOffice Calc no longer hangs.** One question of ours made it search 17 billion cells for ever. A dialog that opens on top now gets the keyboard, such as the welcome window of a new LibreOffice.
- **`standpoint` is a command** after installing, also over `ssh`.
- **One agent can work in several machines at once.** [How to](docs/AGENT_INSTALL.md#one-ai-several-machines)
- Leftovers of killed sessions no longer use up the private screens.

### For the agent

- **PICK9** (`2e3b18b6`) `type` on a list chooses the option with that text, alone or in a plan. In long jobs with the code of 0.0.46, 22% of the turns were arrows, Return or Escape for a list, or a refusal because one was open.
- **PRESS9** (`e5723e53`), **FREE9** (`200bd9c7`) A plan presses any control at any step and may end with the button that sends the form. `request_id` and `dry_run` are optional. A window can be forwarded to another computer with `ssh -Y`.
- **FORM9** (`b8c27265`) `type` with a target focuses the field and types, in one call. `replace` changes what stands there. If a field was not empty, the receipt says how it reads now. A plan has up to 64 steps, counted as the agent wrote them (before: 16, with the focus of each field counted too).
- **WIDE9** (`af946e11`) A native message holds 256 KiB instead of 16, so a look names up to about 300 controls. A short reply shows 60 instead of 24. `outside_view` counts the controls above and below. The warning `browser_targets_truncated` came in 96% of the replies of our long jobs with nothing missing, and now comes only when something is. A look took 0.12 s instead of 0.11 on a quiet machine.
- **STILL9** (`0bb5dde2`) The rule above, for pages, programs, canvases and remote screens. The reply names what changed and where.
- **HELP9** (`609e04ea`) A look that asks for the picture keeps it when names are asked too. `pageup` and `pagedown` are keys. A refusal for a region that has moved says what to do next.
- **DELTA9** (`9236b405`) `"view":"changes"` returns only what changed since the last view. One look at a LibreOffice sheet went from 26,042 to 1,034 letters.
- **CELLS9** (`60bf700c`) `type_visible` takes tabs and line breaks for a sheet, stops after a whole row if a dialog opens, and says how many rows arrived.
- **PAGE9** (`932fd79b`) The page behind `/sp` is short again. On 95 web tasks with the code of 0.0.46 the shipped page needed 413 and 416 turns, a shorter draft 382 and 388. `{"kind":"scroll","dy":5}` is enough to scroll.
- **SAY9** (`03c9c441`) If the click into a field arrived and the text did not, the receipt says both; before, it said that nothing was sent.
- **FOUND9** (`3bb5f15a`) Three faults that explorers found in pages of ours: after a link opened another tab nothing could be done in it; things to drag and the boxes for them had no name; and `click` refused the ID of a mark in the picture that we had given.

### For the person

- **HAND9** (`175b93c7`), **SAY9** (`03c9c441`) A request for control stays until it is granted or withdrawn, also while a click, a text or a key waits for its result. What already arrived keeps its receipt.
- **NUM9** (`a2b2f6d9`) The lowest free number on the desktop, for as long as the window lives.
- **ROWS9** (`f3f9dc51`) `standpoint mcp --board A` puts a letter before the number (`A5`), and the optional [`extras/standpoint-board`](extras/standpoint-board) shows one row for each letter. Give the same letter to all machines of one agent.

### Programs and sessions

- **CALC9** (`d38e471d`) Standpoint no longer asks a program for a search through a tree that it has not seen whole (`Collection.GetMatches`). LibreOffice 26.2 on Ubuntu 26.04 used a whole processor for ever and answered no input.
- **MODAL9** (`5a21c6a5`) A modal window over the window with the keyboard gets the keyboard, and the look shows it in front.
- **DISP9** (`dcaf26d6`) A private display whose owner is dead is used again after a check that nothing listens on it.
- **PATH9** (`7f40e121`) The quick installer writes `~/.local/bin/standpoint`. A file there that is not ours is kept.

### Tests

- **What the builds are.** The three measures below used build `0bb5dde2`. After it came the repair for LibreOffice Calc and three small ones for receipts and for taking control. One model, and pages and programs that we made ourselves: your work will differ.
- **139 recorded tasks**, repeated without a model on three kinds of machine: 133, 130 and 128 were solved, as many as with 0.0.46 on the same machines. They were recorded on another desktop, and some windows have another size on these.
- **Office jobs** with a small open model (Muse Glimmer 1.5, 30B) on one GPU, up to 50 minutes each: 403 of 418 parts right, 12 of 20 jobs without a mistake, 50 answers a job, on build `0bb5dde2`. A build of an hour before did 777 of 836 parts, 24 of 40 jobs without a mistake; the difference between the two may be chance. With the code of 0.0.46: 677 of 836 parts, 12 of 40 jobs. The mistakes that we looked at were sums, clashes of times and misread data of the model.
- **Forms with 60 fields on one screen**, ten jobs: on build `0bb5dde2` all ten were done without a mistake (350 of 350 parts). Filling the 60 fields took 13 answers on average and 2 to 4 minutes, against 137 answers and 20 to 25 minutes on an earlier build that named only 27 controls of a page.
- **95 short web tasks**: 93 solved, 365 answers, 42.5 seconds a task, on build `0bb5dde2`. With 0.0.46 as shipped: 413 and 416 answers, 52 seconds. No task that was solved before is lost.
- **One agent in three machines.** A strong model did three office jobs, one in each virtual machine, in 6.9 minutes and 20 answers, reading 3.9 million tokens. In one machine, one job after another, it took 11.3 minutes, 70 answers and 6.2 million tokens. Three agents with one machine each took 4.8 minutes and 5.4 million tokens. All nine results were right. One trial of each, on a build shortly before this release.

### Known limits

- `SETTLED` with `screen_answered` says that the screen stood still, that the press went out and that something else changed then. A part of the page that changes by itself at that very moment counts too. The reply names the part that changed.
- `UNPROVED` still comes when the screen moves by itself, or when less than a second passed between the look and the press.
- If a page is blocked or its server does not answer, **Take control** can wait until the page moves again, up to the time that the agent gave the step. A text that is already under way is typed to its end first.
- When the agent types into a field that already held text, the receipt shows up to 80 letters of what stands there now. Fields for passwords, codes and cards are not offered, if the page marks them as such.
- While you have the control, the agent can still ask for a picture. Close its turn first if you type something that it should not see.
- Text with accents or symbols does not arrive in Visual Studio Code and other Electron programs; plain letters do. The next version repairs it. These programs name their controls if you add `--force-renderer-accessibility` to `argv`.
- In programs without names, such as Godot or Blender, a plan of several steps often stops early although each step worked. The reply says what arrived.
- One connection serves the calls of its sessions one after another. Different machines work side by side.
- The agent gets names for what is in view. It has to scroll for the rest, and `outside_view` tells how much there is.
- Selecting a sentence with the mouse still takes a small model between 3 and 35 turns.

## 0.0.46 — 2026-12-24

### What you will notice

- The session window stays bright while the agent waits inside a plan.
- Plans work on Ubuntu 26.04 with supported CPython versions from 3.12 onward. In 0.0.44 and 0.0.45 the plan tool could disappear there without an explanation.
- Type `/sp` and a task in Claude Code or Codex after connecting Standpoint.
- The agent receives much shorter replies.
- A plan can click a link that opens another page with a ten-second limit.
- Chrome tabs keep their numbers and longer titles, including after you return control to the agent.
- Reinstalling the same version keeps its browser profile. See the [upgrade instructions](#upgrading-from-0045) for profiles stored inside 0.0.45.
- A standard Ubuntu home with a private user group is accepted.

### Window

- **LIVE9** (`4375a4af`) The viewer keeps taking pictures during plan waits and keeps the last picture bright when the session is busy. During a nine-second wait, release testers on one ARM machine with a private desktop and three kinds of pages found the window dark in 76% of samples on 0.0.45 and in none on the new build.
- **DOOR9** (`4c626cfb`) The viewer can open on desktops that offer only the abstract X11 socket, with the same peer and display authorization checks. Opening time was not measured.

### Browser

- **SMALL9** (`3b60d71a`) Tab numbers survive handback, titles have up to 40 characters, a switch can settle when Chrome confirms the active tab, and address entry accepts a final newline. Single clicks tolerate small paint overflows at the edge of the click region and wait receipts report confirmed page loading (effect on tasks not measured).
- **ROOM9** (`720ca286`) Document steps use the caller's deadline. An acknowledged click retains its delivery receipt if the new page cannot be verified in time. Short steps accept their own timeout and timeout refusals can report the required minimum (effect on tasks not measured).

### Programs

- **VIEW9** (`dff59782`) A fresh Browser or Program plan that sends input and releases control normally returns a view you can use for the next action, with Program turn counts not measured. In a separate cut without the skill page, release testers ran 95 web tasks with a small local model on one GPU and 32 tasks in flight, using 432 and 435 turns with the view after a plan against 459 and 457 on 0.0.45.

### Replies

- **SLIM9** (`0c024b64`) The ordinary reply keeps action, recovery and delivery information, with full diagnostics available on request. The author's Chrome chat fixture went from 17,446 to 3,114 reply tokens.
- **SLIMV9** (`6a6115e`) The ordinary `standpoint_wait_verify` reply is as compact as the original `standpoint_propose` reply. Lab checks found the same status and delivery in both for settled, unproved and refused proposals. The later reply can ask you to observe and omit the first view.

### Installation

- **FIX46** The quick installer includes the release manifest reader in its bootstrap archive subset and prints the verified MCP entry.
- **HOME9** (`5e18e526`) Session directories can sit below group-writable directories owned by an exclusive local user group, as on a standard Ubuntu home. When the check fails, the installer names the directory and gives a remedy (effect on installation not measured).
- **SKILL9** (`878da5f8`) The installer and MCP prompts make `/standpoint` and `/sp` available for tasks, and the installer can supply a skill ZIP for manual import. In the web-task test below, the skill page saved turns while solving the same number of tasks.
- **STAY9** (`c516fdcb`) Repairs preserve the installed entry's config home. New versions use a shared config home. Uninstall preserves the shared directory and requires explicit permission to delete profiles stored inside the selected version. [Profile migration](docs/AGENT_INSTALL.md#quick-start) Sign-in retention across public sites was not measured.
- **PLANS9** (`7db151d4`) Installed Run discovery accepts supported CPython minor versions and keeps the tool listed when its startup probe fails on a matching installation, with the reason and remedy in capabilities and `standpoint doctor`. Probe time was not measured.

### Tests

On 95 web tasks with a small local model on one GPU and 32 tasks in flight, release testers measured 459 and 457 turns on 0.0.45 and 392 and 391 with an earlier draft of the skill page, solving 94 in each pass. The model read 14% less text and used 11% fewer turns with one highly variable task excluded. With both the skill and the view after a plan, the two passes took 390 and 395 turns.

In the first agent session for a person, a tester used a chat site for 20 minutes on 0.0.45. All 41 delivered actions reached the right control, each once, and 446,370 tokens passed through the agent's context. A second session has not been measured.

Release testers installed with Ubuntu 26.04's Python 3.14 in a virtual machine with four cores and 6 GB of memory. Installation took 16 seconds, the plan tool appeared in the tool list, a plan for two fields took 1.1 seconds, and the window appeared on the virtual machine's desktop.

In a 50-minute office workload on 0.0.45, 20 agents using a small model got 223 of 418 parts right. The model took 100 times as long as Standpoint in that test.

### Upgrading from 0.0.45

A named browser profile stored inside 0.0.45 stays in that version's folder. Before using the new MCP entry, close Standpoint sessions and Chrome. Move the named profile from the old entry's `XDG_CONFIG_HOME/standpoint/browser-profiles` (or `HOME/.config/standpoint/browser-profiles`) into the matching directory under the new entry's shared config home. If the names collide, keep both copies. Verify the account after opening the moved profile. [Profile migration](docs/AGENT_INSTALL.md#quick-start)

### For agents that already use 0.0.45

Open, Observe, Propose, Wait Verify, Run and Close now return compact replies by default. Hashes, timing, evidence references and full step receipts move to `"detail": "full"`. Keep the latest `capabilities` per session. Compact views resend them when they change. To recover scanned marks when `unnamed_marks_omitted` is present, set `"marks": true` and omit `include` or include `"labels"`.

The session list identifies sessions. Observe without a binding to get the binding in `result.sessions[].context` when you have several sessions. To open an address, use offered `ctrl+t` and verify `capabilities.tab_url=true` before entering the URL. A Run can click to focus its first text field. Check `result.focus_receipts` as well as the text step's receipt.

Omit `return` for the default view after a fresh released Browser or Program Run that sends input. Act on `successor.observation` with `successor.context`. Use `"return": "compact"` to request a view after read-only Runs too, or `"return": "token"` for the terminal reply. A final page wait can return `result.observation` with a top-level action `context`. Read `inputs` before retrying an unfinished plan.

Short steps accept `timeout_ms`. On a timeout refusal, read `result.path` and `result.minimum_ms` when present. Wait receipts include `page_busy: true` only when document loading is confirmed. Use `appears` on a control that signals completion when a chat answer can pause during generation.

### Known issues

- A native menu or recognized password or payment suggestion can still block page input. A button beside an open list can still refuse with `stale_focus`. The full native-list matrix was not remeasured.
- Hover movement and some caret changes still cause `stale_region`. Changed receivers can return `stale_target`, and an effect elsewhere can return `UNPROVED` with `result.changed` when available. The earlier 0.64-second delay was not remeasured.
- A Program button replaced during the initial hover, within about 0.4 seconds, can still receive the press.
- Inner-frame input can be refused, and a frame that takes the point or focus after the last check can leave the step `UNPROVED`.
- Only the first step of a Browser or Program Run may be a press. A later press still stops before input with `look_first`.
- VIEW9 repairs the missing default view after a fresh graphical Run sends input and releases custody. Use Observe if the reply has no usable successor.
- The earlier visual-editor comparison solved 4 of 20 tasks with either client method. The solve rate with the built-in close-up was not measured again.
- The older Browser click-by-target readings of 228 ms on 0.0.41 and 251 ms on 0.0.42 came from one window. The paired GTK typing readings of 163 to 185 ms since 0.0.43 were not remeasured on that workload.
- Closing the viewer during a human turn can still return control silently. Observe for the handback and a fresh context. SMALL9 adds the active tab change to the Browser handback view.
- **Take control** can expire while a click waits more than five seconds for a page. Press it again when the viewer says **AI has control**.
- If page code blocks the click acknowledgement past its deadline, a Run can return `INPUT_UNCERTAIN`. Never repeat that click. Rejoin using the original Run ID and observe to check what arrived. If observation is unavailable, close the session and open a new one.
- The IPv4 retry remains available and timing on the stalled IPv6 route was not remeasured. STAY9 protects shared profiles and refuses to uninstall with profiles in the version folder unless you explicitly allow deletion. Uninstall still removes other files you added to that version folder.
- A Program that needs the desktop user service, such as Ubuntu's Firefox snap, still reports a launch refusal. A Program save can return `UNPROVED` with `program_window_changed` after writing the file.
- A solid-colour page can look blank, and a dialog at the start of loading can produce `LAUNCH_FAILED` with `cdp_read_failed`.
- Whole-page text containers still belong to their issuing view. Read the main receipt and any focus receipt to establish text delivery in a Run.
- A map that ignores the wheel can still yield a settled result when something else changes in the named region. Some canvas drags can return `UNPROVED` after the intended effect.
- A counted deletion over an emoji flag can remain unproved, and a capital letter with a repeat count can be refused. A hold shorter than about 0.66 seconds is still one press. On a loaded machine, GNOME Calculator can return `UNPROVED` for a key that arrived.
- Five identically named buttons can still need the picture. Time, date and colour fields are still omitted from the list of controls.
- During long text entry, a slow page opening or a slow Program, the last picture can be about two and a half seconds late. It stays bright.
- `quick.sh` still asks for gedit for its own install proof.
- A page that refuses the connection is reported as `wrong_document`.
- While you have control, the agent can still request a picture. Chrome masks password fields with dots, while a visible verification code or address can be read. End the agent's turn first if that matters to you.
- A second Chrome window stops agent calls until it is closed. Updating Chrome during a session ends that session.
- Choosing an item from a drop-down list takes several calls and accounted for up to a fifth of the turns in the office workload above.
- A plan that types into LibreOffice Calc stops after each cell.

### Release evidence

The release cut includes the compact verification reply at `6a6115e`. The `lab.lock` pin matches Lab HEAD `1306461726af085e844a5a4095464b9531ab6742`. The revision equality in the [exact-pair rule](docs/RUNBOOK.md#release-qualification) holds. Full installed exact-pair qualification is pending.

## 0.0.45 — 2026-12-24

### What you will notice

- The public install command works again on ARM and works on filesystems used by containers such as Google Colab. You can remove Standpoint after a system Python update.
- Use Chrome’s calendar and colour picker. When Standpoint cannot act on a page, it can still show the page and tell you how to recover.
- Plans accept more ways of writing a step. Standpoint calls a press done only when it can see what the press accomplished.
- Scrolling a page took about half the time in the paired test. The reply tells you how far it moved and how much is left.
- Programs open faster, and so do pages opened without a picture.
- The window has a new control bar with readable lettering.
- IDs in MCP replies are shorter.

### Browser

- **HIT2** (`d267146`) A position press can name the control or cover it found, and a field click can proceed when that same field gained focus after the look. The change in retries was not measured.
- **PAINT2** (`1d8be6b`) Pictures wait for the page to paint within the document viewport, while requests for targets alone can proceed without that wait. In paired flights on one x86_64 machine at `e53aa2b`, release testers measured page openings without a picture at 1,433 ms, down from 2,045 ms against 0.0.44, with the first look afterwards taking 123 ms more.
- **PAINT3** (`26f742a`) Standpoint checks the paint around listed controls and warns when the picture is still incomplete. Its separate effect was not measured.
- **PAINT4** (`15abb94`) A picture with a paint warning can still take position actions after the native region check. Its separate effect was not measured.
- **WHEEL1** (`b4fa97f`) A wheel can settle from page movement or from a custom scroller’s visible change, and an unchanged end-of-page wheel stays `UNPROVED`. Its separate timing was not measured.
- **CARET1** (`52523bf`) A single blinking caret inside the focused field no longer invalidates position input by itself. The remaining caret delay was not measured.
- **DEAD1** (`e53aa2b`) An unsupported or still-changing page can return a picture and recovery advice without offering input on that picture. Its separate effect was not measured.
- **POP7** (`2fc7112`) An owned popup remains usable when its opener closes, and a select list inside an open shadow root can be used. Release testers made each previous failure happen in ten of ten trials and saw neither after the fixes.
- **DOWN9** (`f5d1c28`) Up and Down can settle when the browser collapses a selection to the expected boundary. Timing was not measured.

### Programs

- **OPEN2** (`c461058`) Opening a Program skips repeated hashing of binaries. In paired flights on one x86_64 machine at `e53aa2b`, release testers measured 850 to 730 ms for Tk and 780 to 660 ms for GTK against 0.0.44.
- **LOSTX1** (`0904102`) A failed private display start distinguishes a display that never became ready from an ordinary startup error. The frequency of each failure was not measured.
- **PILL1** (`56c7079`) The viewer’s control bar uses Cantarell lettering that scales with the window. Its effect on use was not measured.
- **KEYS9** (`38c746a`) A bare capital key preserves its case, and shifted symbols are checked against the active keyboard layout. Release testers reproduced the lowercase fault ten times in ten attempts and saw it disappear after the fix, but the shifted-symbol checks were not separately measured.
- **HIT7** (`e6686e5`) A Program press checks again for changes after hover, and a relative hold in a close-up scales to the intended endpoint. The remaining replacement window was not measured.
- **PROOF7** (`6acc964`) Visible buttons keep their names in oversized windows, Return and Escape can prove a dialog closed, and typing settles through a terminal’s blinking block cursor or a longer text’s extended wait. Release testers reproduced the old faults ten times in ten attempts each for oversized windows, dialog keys, terminal typing and a 1,000-letter text, and saw them disappear after the fixes.

### Replies

- **FORM2** (`334a36c`) Short Browser plans can infer proof for ordinary actions, including a link or form that navigates and clicks that prove focus. Its separate effect was not measured.
- **KEYS3** (`234d2b0`) Send repeated navigation or deletion keys with `count` and read `keys_sent` for acknowledged presses. Release testers on the paired x86_64 cut `21a2b3e` saw zero false settlements in ten counted-key trials.
- **SAY1** (`2638699`) Chrome’s date and colour pickers can stay observable, and end-of-page advice can use a successor the reply already contains. Its separate effect was not measured, and the picker results below are for the combined cut.
- **SHORT1** (`056103c`) MCP uses shorter names for issued IDs, including those in suggested requests. The change in reply size was not measured.
- **FORM3** (`2fd3d37`) A Browser plan can recognize a form’s Enter key, and a proved Program position click can ground the following short editing steps. Its separate effect was not measured.
- **SAY2** (`bc3714a`) Popup advice distinguishes Return to keep a choice from Escape to cancel, including when typing opened the popup. The change in retries was not measured.
- **WHEEL2** (`eeb687d`) Browser wheel replies can report distance moved and remaining, and visual effect regions are clipped to the picture. In paired flights on one x86_64 machine at `21a2b3e`, release testers measured a page wheel at 519 ms down from 1,121 ms on 0.0.44.
- **FORM4** (`cf9d9f5`) Short steps can carry explicit proof, a wait or a key target, and plans can verify rich-editor edits, dialogs and click effects through readback. Its separate effect was not measured, and the task results below are for the combined cut.
- **TRUE9** (`f1a8f9f`) Inferred Browser click proof needs an attributable visible effect, and counted deletion checks the exact edit at the selection or caret. Release testers on the paired x86_64 cut `21a2b3e` saw zero false settlements in 90 dead presses and 20 list trials.
- **WANT9** (`e188f06`) An offered first Browser click can be sent when the requested proof is unavailable, then stop `UNPROVED` unless the observed result establishes that proof. Its separate effect was not measured.

### Tests

- **LAB5** (Lab `cc7ba46`) The Lab checks MCP aliases, current Run schemas and serial Run discovery against real reply forms. The effect on users was not measured.
- **SETUP9** (`be8fafc`) Quick install supplies the pinned dependencies for older ARM releases, and verified installations can be replaced or removed after system Python changes. Release testers reproduced the ARM quick install, uninstall after a Python update and upgrade failures ten times in ten attempts each and saw them disappear after the fixes.
- **LAST9** (`21a2b3e`) An interrupted installer can clear its recorded unfinished generation and report receiptless generations it retained, and document wheels can settle again with movement. Release testers reproduced the interrupted-install fault ten times in ten attempts and saw it disappear after the recovery fix, and the paired wheel timing above includes the document-wheel fix.
- **DISK9** (`5e719cc`) The installer publishes files using named temporaries on container filesystems that lack the previous publication primitive. Install time was not measured.

### For agents that already use 0.0.44

Use the short IDs from the current MCP connection. They last at most for that connection and may expire earlier as its table fills. The original long IDs are still accepted and remain on disk. A key can carry `count` for supported navigation and deletion keys. Choose the supported chord from the view and use `keys_sent` to check acknowledged presses.

A requested picture can arrive with `browser_visual_pending`. Read the warning and use the offered actions. If you open without a picture and immediately press by position, the action can be refused, so observe before retrying. An effect region is clipped to the current picture or close-up. Points outside it and regions with no overlap return `out_of_bounds`. For an ordinary Chrome popup, send `key_visible` in the popup box with Return to keep the choice or Escape to cancel, then observe again. A display-only picture offers recovery advice and carries no action context.

### Known issues

- SAY1 and SAY2 restore observations and recovery for native pickers. A separate native menu or recognized password or payment suggestion can still block page input. A button beside an open list can still refuse with `stale_focus`. The full native-list matrix was not measured again.
- CARET1 repairs a narrow case of the blinking-caret refusal. Hover movement and other caret changes can still cause `stale_region`; the earlier 0.64 s delay was not remeasured. HIT2 repairs focus gained by the same Browser receiver, while a changed receiver can still return `stale_target`. An effect elsewhere can still return `UNPROVED`, with `result.changed` when available.
- HIT7 checks for changes after hover. A button replaced while the pointer first rests on it, within about 0.4 s, can still receive the press.
- Inner-frame input can still be refused, and a frame that takes the point or focus just after the final check can leave the step `UNPROVED`.
- Only the first step of a Browser or Program Run may be a press. Later presses still stop before input with `look_first`.
- A Run that stops after an input omits the new view if you omit `return`. Ask for `"return": "compact"` to get the new view.
- The earlier visual-editor comparison solved 4 of 20 tasks with either client method. The solve rate with the built-in close-up was not measured.
- The older Browser click-by-target readings of 228 ms on 0.0.41 and 251 ms on 0.0.42 were from one window. The earlier paired GTK typing readings of 163 to 185 ms since 0.0.43 were not remeasured on that workload.
- Closing the viewer during a human turn still returns control silently. Observe for the handback and fresh context.
- QUICK2’s IPv4 retry remains available. Timing on the stalled IPv6 route was not measured. `quick.sh --uninstall` removes the entire version folder, including any files you added to it.
- A Program that needs the desktop user service, such as Ubuntu’s Firefox snap, still reports a launch refusal. A Program save can still return `UNPROVED` with `program_window_changed` after writing the file.
- PAINT2 and PAINT3 add checks and warnings for incomplete pictures. A solid-colour page can still look blank, and a dialog at the start of loading can still produce `LAUNCH_FAILED` with `cdp_read_failed`.
- Whole-page text containers still belong to their issuing view. Read the main receipt as well as any focus receipt to establish text delivery in a Run.
- A map that ignores the wheel can still yield a settled result when something else changes in the named region. Some canvas drags can still return `UNPROVED` after the intended effect.
- A counted deletion over an emoji flag can remain unproved, and a capital letter with a repeat count can be refused. A hold shorter than about 0.66 s is still one press. On a loaded machine, GNOME Calculator can return `UNPROVED` for a key that arrived.
- Five buttons with the same name can still need the picture. Time, date and colour fields are still omitted from the list of controls.

### Release evidence

This version does not save turns on ordinary web tasks. In the first pass at `772214b`, release testers solved 93 of 95 web tasks in 471 turns with a small local model on one GPU and 32 tasks in flight. Three passes on 0.0.44 solved 94 to 95 in 458 to 472 turns. The earlier turn savings disappeared after Run presses began requiring visible proof, and the 442-turn target was missed. One false “done” came from a task that expected a refusal specific to 0.0.44, and the other came from the agent ignoring four `UNPROVED` replies.

On one x86_64 machine at `21a2b3e`, release testers ran paired flights against 0.0.44. A Browser press by name went from 262 to 251 ms, within measurement noise. A Tk press away from the pointer went from 454 to 456 ms, and a drag from 768 to 770 ms. A single key, a single capital letter and a 1,000-letter text were not timed. The wheel timing and false-settlement trials above use this cut. The opening timings use `e53aa2b`.

At `cf9d9f5`, release testers used a small local model on one GPU with 32 tasks in flight. On 40 new web tasks, the two passes solved 39 and 40, with no silently empty picture in 80 openings, compared with 17 of 36 on 0.0.44. The model solved all 59 desktop tasks in 283 turns. It solved 31 of 32 tasks whose content starts lower in 276 turns, down from 329 on 0.0.44.

Calendar and colour picker tasks went from 1 of 6 on 0.0.44 to 5 and 6 of 6. The model solved all 20 pages with banners, cookie notices or chats in both passes, using 270 and 297 turns against 308 and 296. It solved 35 of 38 tasks with previously untried controls, up from 34. One task at a time took 20.0 seconds against 20.8 seconds on 0.0.44, with 6% more turns.

The `lab.lock` pin matches Lab HEAD `7287de7061e4ff1a99a674dc1e17d8947ec40e52`. The revision equality required by the [exact-pair rule](docs/RUNBOOK.md#release-qualification) holds. Full installed exact-pair qualification is pending.

## 0.0.44 — 2026-12-23

### What you will notice

- Type repeated letters and digits into LibreOffice and get all of them: `1000` no longer becomes `10`. Every version before this one could lose them and still answer `SETTLED`.
- Watch a session in its own window, take control, and return it so the AI can continue from what you left open.
- Start installed Programs through scripts and launchers, including LibreOffice and VS Code.
- Keep working when a web page stays busy, changes its address or writes often to the browser console.
- Start from the first view supplied when a session opens, with a picture when the page or Program needs one.

### Window and control

- **HAND1** (`9134180`) The AI can watch while you have control and renew its lease on the next look after you return it. Release testers returned control 120 of 120 times without losing a session after the handback repair, compared with two sessions lost in six attempts before it.
- **DESK1** (`bafd521`) The session window opens through Xwayland on a Wayland desktop. Release testers opened it on a clean Ubuntu 26.04 GNOME desktop at `b2a13cc`, where it had failed to open before this release.
- **VIEW2** (`148a952`) The viewer shows when control is changing and finishes returning control after any buffered input has been resolved. Timing was not measured.
- **VIEW3** (`fa308eb`) The viewer keeps the picture in proportion, shows the page or Program name, and wraps the return shortcut when space is tight. Timing was not measured.
- **TURN1** (`b2a13cc`) During a human turn, use menus, file choosers, dialogs and tabs, then let the AI pick up there. On a clean Ubuntu 26.04 GNOME desktop with a real mouse and keyboard, a tester continued Chrome, LibreOffice Calc and GIMP sessions in ten of ten trials and found nothing left after close.

### Browser

- **BAR1** (`46510e9`) Position actions detect native menus without reading the toolbar by OCR. In a replay of 139 recordings alternating builds without a model on one x86_64 machine, the first position press took 0.28 s less than on 0.0.43, improving in 11 of 13 cases.
- **COVER1** (`ec80f7c`) When an advertisement or another element covers a control, the reply can identify the cover and list controls inside it. In 32 ad tasks the release team measured 19 to 3 stale replies, 5 to 0 clicks on the ad and 284 to 267 turns, with 31 tasks solved both times, while a separate set of 30 unseen pages with six cover types went from 34 to 5 stale replies and 272 to 204 turns, with no pressable control called covered.
- **PAINT1** (`b1dfdbb`) Opening waits for Chrome to paint before giving the first picture. Across 38 openings selected because the model had looked again, release testers went from 23 blank or undrawn pictures and 6 missing pictures at `46510e9` to zero of each after the repair, with the model looking again first in 34 tasks before and 10 after and solving 37 both times.
- **STAB1** (`2ec858c`) Browser sessions survive console floods and busy pages that change address. Release testers solved 9 of 32 tasks on 0.0.43 (20 pages failed to open) and 32 of 32 after the repair with 300 console lines at load and 20 a second, and in a separate test of pages busy for 3.5 s after each click with an address change, they solved 20 of 32 at `46510e9` and 31 of 32 after the repair, with no Browser session lost in either repaired test.

### Programs

- **LAW3** (`fd1e01d`) Programs open from the visible private screen and accept ordinary input through menus and file dialogs. Its independent timing was not measured.
- **STAB2** (`64e4094`) A Program click can finish checking its effect while its window grows or focus moves within the same private screen. Timing was not measured.
- **ANY1** (`90f883e`) Open an executable file or script with its own arguments, including a launcher that starts another process, and close the whole session together. Release testers saved and read back a value in Calc on aarch64 and x86_64 and in VS Code on x86_64, and on Ubuntu 26.04 x86_64 they opened and closed GIMP, Writer and Impress and saw Firefox packaged as a snap report its user-service requirement.
- **WORK1** (`370de23`) Repeated letters and digits survive typing in LibreOffice. In saved-file tests without a model, release testers went from 32 of 160 correct texts on 0.0.43 to 160 of 160 in Impress 24.2, and from 50 of 50 wrong to 0 of 50 wrong in Calc 26.2.

### Replies

- **LOOK2** (`7bc82fd`) Successor replies keep the picture when the visible surface needs it, including Program windows outside the accessibility tree, and can report `image.status: on_request` when targets cover the view. The effect on reply size was not measured.
- **COLD1** (`f3e1b0b`) Shutdown keeps retained transport journals usable so earlier input receipts remain available for recovery. Timing was not measured.
- **FIRST1** (`cfd6cf2`) Browser and Program opens offer a compact first view and action context by default, or a `ready_view` notice that asks you to observe. Its separate effect was not measured.
- **STAB3** (`e500308`) Session teardown rechecks the display and staging directory, and the transport trims retained pictures. Release testers opened and closed 531 sessions in 30 minutes on four cores and found no process, file or display left behind.
- **LENS2** (`1b683d9`) A close-up explains how to use its own context and pixel coordinates, while a whole-picture position action still needs `region`. The change in retries was not measured.
- **TRUE1** (`ca23756`) A Run distinguishes a field click from text delivery, and a whole-page text read can refresh after a Run changes the page. Release testers found no false arrival in 112 plans on `370de23`.
- **LOST1** (`b1e007e`) Late pictures are discarded after a timed-out look, and a Run on an ended display reports an unsent `display_ended` refusal. The effect on task times was not measured.
- **QUIET2** (`9e3062b`) MCP observations omit placement metadata and duplicate warnings while retaining image dimensions and warnings you can act on. When release testers asked a model to aim at labels in seven pictures, points inside the label rose from 72% to 97% with the shorter replies.

### Tests

- **CMAP1** (`1a45f61`) The generated code map takes maintainers to the declarations behind each surface, and CI checks its links. User-facing effects were not measured. [Code map](docs/CODE_MAP.md)
- **QUICK2** (`18dec23`) Quick install retries a failed connection over IPv4 and provides a removal path for its own installation. Elapsed time on the stalled IPv6 route was not measured.
- **SUITE1** (`1434440`) The Lab checks Program, Browser and viewer behavior on current request forms, and timed human views reserve time for a picture. Timing was not measured.
- **SUITE2** (`8d23dac`) The Lab checks that description-only Program views stay read-only, explicit views retain Run controls and opening prefers a ready Program window over an unfocused popup. Timing was not measured.

### For agents that already use 0.0.43

Start with `result.observation` and its top-level `context` from `standpoint_session_open`. Use `ready_include` to choose sections, or observe when the reply gives `ready_view`. In a successor, `image.status: on_request` means you can request the PNG with `successor_include: ["image"]` or a fresh `include: ["image"]`. Aim with `frame.width` and `frame.height`. MCP views omit `frame.placement`, and they can fold repeated tree and OCR limits into one warning. For `area`, use the close-up’s context and local pixels. For a position in the whole picture, send `region`.

While a person has control, observations can show `holder: "human"` with no action context. New proposals and Runs can return `human_return_pending`. Use `standpoint_observe` with `timeout_ms` to wait for the return and get a fresh context. Read `human_return` when supplied and verify any input with unknown delivery before resuming.

A Browser target may carry `covered: true`. An unsent `covered` refusal can name the cover and the issued controls inside it. Use or close the cover first. A whole-page `include: ["text"]` read can now take a fresh view. In `result.focus_receipts`, a focus click only proves focus. Read the corresponding main receipt and field value before deciding whether to send text again.

### Known issues

- Chrome’s ordinary native lists remain usable after LAW4. BAR1 removed the toolbar OCR cost of the first position action, and native menus or recognized password and payment suggestions can still block page input. A button beside an open list may still return `stale_focus`. Press Escape before retrying an unsent press. Retesting the full native-list matrix was not measured.
- HERE3’s Tk field-to-field repair remains. A position click whose effect lands elsewhere can still return `UNPROVED`. Read `result.changed` when present. Hover changes and a blinking caret can still cause `stale_region`, and clicking or typing by position in a page field can sometimes take 0.64 s longer while the caret blinks. A field that gained focus between the look and press can refuse once as `stale_target`.
- Input aimed at an inner frame can still be refused. A frame that takes the point or focus between the last check and dispatch can leave the step `UNPROVED`.
- The prior visual-editor comparison solved 4 of 20 tasks with either client method. The solve rate with the built-in close-up was not measured. Inspect the result with `area` before declaring the task done.
- The old Chrome click-by-target timing of 228 ms on 0.0.41 and 251 ms on 0.0.42 came from one window. The release comparison below used a different workload. Typing into a GTK field remains slower in the paired windows that measured 163 to 185 ms since 0.0.43.
- DESK1 repaired the Wayland viewer opening on the tested GNOME desktop. HAND1 and TURN1 repaired the old manual handback path. Closing the window during a human turn still returns control silently at that moment. Look again for the handback and a fresh context.
- QUICK2 added an IPv4 retry for the stalled IPv6 install path. End-to-end timing on that network was not measured.
- ANY1 repaired launch by ordinary scripts. Packages that depend on the desktop’s user service, such as Ubuntu’s Firefox snap, still report a launch refusal. WORK1 repaired the lost repeated characters in LibreOffice. A save can still return `UNPROVED` / `program_window_changed` even when the file was written.
- STAB1 repaired the console flood and busy-navigation failures in the tested pages. A dialog shown at the start of page load can still cause `LAUNCH_FAILED` with `cdp_read_failed`. A page painted in one solid colour can still look blank on opening after PAINT1.
- TRUE1 repaired false text-arrival reports when only a Run’s focus click reached the field, and recurring `STALE_FRAME` replies from whole-page text reads after a Run. Container IDs still belong to their issuing view.
- A hold shorter than about 0.66 s is still one press. Buttons with the same name can still need the picture. On a loaded machine, GNOME Calculator can return `UNPROVED` for a key that arrived. Some canvas drags can also return `UNPROVED` after producing the intended effect.

### Release evidence

In one plain pass with a small local model, release testers solved 95 of 95 web tasks in 517 turns on `46510e9`, with no false “done”. The 0.0.43 cut solved 95 in 563 turns and 0.0.42 solved 91 in 635. In the desktop pass they solved 58 of 59 tasks in 321 turns with no false “done”, compared with 58 in 363 on 0.0.42.

On the `370de23` cut, the release team solved 95 of 95 web tasks in 512 turns and 58 of 59 desktop tasks in 314 turns, one pass each. They saw no false “done”, no blank first picture on the web pass and no lost session on either pass. No dead press in the traps was called `SETTLED`. In 139 recorded runs the same 130 tasks were solved as on 0.0.43.

The release team measured a median of 768 ms and a slowest time of 1,467 ms when opening 16 sessions at once. In earlier paired flights with published files, the first position press took 1.25 s on 0.0.42 and 1.57 s on 0.0.43, and the first scroll took 0.99 and 1.20 s respectively.

In a separate single-model timing run, release testers ran the same 15 web pages twice per version. Average page times were 24.8 s on 0.0.43 and 26.7 s on `46510e9`, with a median ratio of 1.00 and about eight of every ten seconds spent in model inference. Median action times went from 125 to 100 ms for a click by target, 90 to 70 ms for a key, and 58 to 31 ms for a look.

In a separate 30-minute test with one Browser and one conversation per session, two testers per build completed 76 jobs on `46510e9` without a failure and about 71 on 0.0.43 without a confirmed failure. On `46510e9`, looks went from 36 to 33 ms between halves and Standpoint used about 13 MB more memory.

On a clean desktop, one AI used Standpoint to make a price list in Calc in 36 calls, crop and mark an image in GIMP, make a slide in Impress in 27 calls, and write a small program in VS Code. The release team checked all four files.

The Product integration range is `6845f4f..9e3062b`. `lab.lock` matches Lab revision `169c7f69265c8b9d1f5fdb059922836dad0f389e` and satisfies the exact-pair revision rule. Full installed exact-pair qualification is pending. [Release qualification](docs/RUNBOOK.md#release-qualification)

## 0.0.43 — 2026-12-23

### What you will notice

- Choose from lists Chrome draws, including suggestions and drop-downs.
- Enlarge part of a picture and click using the close-up’s coordinates.
- Send a Run with short click, type and key steps.
- Leave out session IDs when observing or closing your only open session.
- Start with a published build and verify a saved file through MCP.

### Browser

- **LAW4** Use position clicks or keys on Chrome’s native lists, with popup locations in the observation and a recovery hint when a popup blocks a page control (Product `3eeec95`, Lab `c3035a2`). The release team solved all 20 attempts on `3c992dd` in at most 10 turns, with five tries per task across four web tasks, after earlier v0.0.41 and v0.0.42 trials where two tasks had 9 of 10 successes with one attempt trapped for up to 30 turns, one had 0 successes in 8 passes and one had 1 in 3.

### Programs

- **HERE3** A Program click that moves focus to the clicked field can report `changed_at_point`, and Browser position presses recheck the receiver after hover (Product `8a634d1`, Lab `cbd7519`). The release team's Tk check reported the clicked place on all 6 focus transfers, and a second Browser press during a changing hover colour can still return `stale_region`.

### Runs

- **PLAN1** Put ordinary actions directly in `steps`, and let a short Browser `type` focus its named field before typing, with separate focus receipts (Product `76deb65`, Lab `1e79e21`). The turn and token measurements below include both PLAN1 and ONE1.

### Replies

- **ONE1** Leave out `capsule_id` and `incarnation` for operations that can select the sole session, and use the binding in the reply when the server asks you to choose among several sessions (Product `5491ad8`, Lab `3c227db`). Its effect on written tokens was measured together with PLAN1.
- **LENS1** Request `area` for a close-up with its own action coordinates or `areas` for a read-only comparison (Product `26aa964`, Lab `271f6ae`). The release team solved 6 of 20 hard visual tasks in one pass with a similar client-side close-up on v0.0.42, up from 4 of 20 in each of three earlier versions, a difference that may be chance (built-in close-up not measured).

### Installation

- **QUICK1** The public quick start uses a published release to reach the first saved and re-read text through MCP (Product `80241fa`, Lab `db3aef7`). On one x86_64 host, the release team measured 3 min 7 s from an empty Ubuntu 24.04 container, compared with 5 min 54 s using the old guide (aarch64, attestation and registration in an AI application were not checked live). [Quick start](docs/AGENT_INSTALL.md#quick-start)

### For agents that already use 0.0.42

On the same MCP connection with one open session, omit the binding for `standpoint_observe`, `standpoint_session_close` and `standpoint_session_resume`. Keep the original `observation_id` when verifying by `proposal_id`. If a call returns `NO_LEASE` with `session_binding_required`, select a binding from `result.sessions`. Proposals still use the opaque context of the issuing view.

In `standpoint_run`, use short forms such as `{"kind":"click","target":"<issued ID>"}`, `{"kind":"type","target":"<issued field ID>","text":"Ada"}` and `{"kind":"key","keysym":"End"}`. Read `result.focus_receipts` for a focus click inserted before typing and `result.receipts` for your submitted steps. The extended form remains available for explicit targets, proofs and waits. [Run examples](docs/RUNBOOK.md#run-a-bounded-plan)

For `standpoint_observe`, give `area` in whole-picture pixels and use the returned `context` for positions in the enlarged image. Give two `areas` for a read-only comparison. When `browser_popups` shows a Chrome list, use `click_at` or `key_visible` with that view. If `browser_popup_open` asks you to close the popup, send Escape with `key_visible` before pressing the page control. [Close-ups](docs/RUNBOOK.md#look-closely-at-part-of-a-picture) · [Native popups](docs/RUNBOOK.md#use-a-native-browser-popup)

### Known issues

- Chrome’s native-list trap in v0.0.42 is repaired by LAW4 for ordinary lists. Recognized permission, password and payment prompts still require human control.
- The field-to-field `changed_elsewhere` mislabel is repaired by HERE3 in the Tk check. A position click whose effect lands elsewhere can still return `UNPROVED`. Read `result.changed` when present.
- A second press on a Browser button whose hover colour is still changing can still be refused with `stale_region`. Look again before retrying an unsent press. A blinking caret can still cause `stale_region` in a Browser Run.
- Input aimed at a frame can still be refused. A frame that takes the point or focus between the last check and dispatch can leave the step `UNPROVED`.
- The prior visual-editor comparison solved 4 of 20 tasks with either client method. The solve rate with the built-in close-up was not measured.
- The release team measured a Chrome click by target at 228 ms on v0.0.41 and 251 ms on v0.0.42 in one window, about 23 ms slower. The result is unconfirmed and timing on v0.0.43 was not measured.
- If the viewer closes while a person has control, reopen it with `standpoint view ID` and press Stop while the repair is under way. After the person returns control, call `standpoint_session_resume`.

### Release evidence

In one plain pass per build with one small local model on one machine, the release team solved 95 of 95 web tasks on `3c992dd` before LENS1, HERE3 and QUICK1, with no false “done”, 545 model turns and about 195 written tokens per turn. Published v0.0.42 solved 91 of 95 tasks in 635 turns with about 254 written tokens per turn. Another pass may lose one or two tasks.

On one x86_64 machine the release team also ran 139 recordings without a model on `3c992dd` and the v0.0.42 cut. Both solved the same 130 tasks, with no new failure. The `3c992dd` commit removed a tracked Python bytecode file from the source tree.

The Product integration range after REL42 is `6ab345d..8a634d1`, with ONE1 at `5491ad8` also included here. `lab.lock` matches Lab revision `0d81bbfa315d16b65fef87fc291c41d211dbc45c` and satisfies the exact-pair revision rule. Full installed exact-pair qualification is pending. [Release qualification](docs/RUNBOOK.md#release-qualification)

## 0.0.42 — 2026-12-23

### What you will notice

- Clicks and drags by position were about a third faster in recorded page tests.
- Act from a picture alone and get the same kind of view back after each action.
- Ask for a numbered list of actions in a Browser or Program.
- Keep control when a Program opens a menu or another window, or its caret blinks.
- Get quicker feedback when a Browser click or drag changes something elsewhere.
- Continue a Browser Run while frames load, and wait longer for a page to answer.
- Copy, cut and paste in Chrome using the page’s normal clipboard events.
- Open a saved Chrome profile at normal page zoom.

### Browser

- **FAST1** A click or drag can return sooner once the page is still, with `result.changed` naming changed areas when the press remains `UNPROVED`. In 139 recorded runs without a model on one quiet x86_64 container, mean position clicks went from 1.71 to 1.07 s, mean drags from 1.63 to 1.30 s, and total action time from 422 to 325 s, with the same runs solved in both execution orders (Product `e4bbba4`, Lab `edb009f`).
- **RCLK1** Right-clicks in a Browser and double-clicks in a Program now need evidence tied to the press, and a stable Browser colour change from a trusted press can settle. On published v0.0.41 the inert fixtures returned `SETTLED` on all 20 presses each and the live Browser fixture settled on 0 of 30 presses, while on the writer’s machine after the repair, none of the dead fixtures settled and every live fixture settled with 10 presses each (Product `deeb1ca`, Lab `a9395a5`).
- **PASTE1** Chrome editors receive trusted `copy`, `cut` and `paste` events and can verify the resulting value and caret. Lab checked `input`, `textarea` and `contenteditable`, and foreign clipboard input was refused before any key was sent (timing not measured, Product `db185fe`, Lab `3b3f24d`).
- **ZOOMP1** Owned Chrome opens with page zoom reset to 100%, so saved zoom leaves controls and positions usable. Before the port, an independent examiner found that 60 of 60 sessions with a saved page zoom from 67% to 150% opened at 100%, and all 240 boxes were within one pixel (Product `c457d72`, Lab `e55aa8e`).
- **REAL1** Lab runs Browser and Run fixtures on both plain pages and pages with hover styles, frames and a clock, with observed regressions tracked as expected failures (user-facing effects not measured, Lab `9116132`).

### Programs

- **LAW2** A private Program view now follows the session’s windows, menus and dialogs, and ignores a blinking caret when checking the place of a press (Product `02e72e4`, Lab `d39daff`). In a separate trial of 18 sessions with 18 previously uncalibrated programs, lost sessions fell from 9 to 2 and nearby-motion refusals from 80 to 0 in the same 220 presses.
- **NAME1** Agents can open and save gedit documents with spaces, accents and non-Latin characters in the filename. Lab verified Unicode filenames on disk and rejection of invalid basenames (timing not measured, Product `e3f9681`, Lab `0001517`).
- **ISSPRG1** Spreadsheet views retain window menus, and unregistered Programs report `ax_readiness: unavailable` while keeping picture-based input available. Lab checked menu retention and the raster-only path (timing not measured, Product `e7e7ff3`, Lab `a09ebca`).
- **TYPE1** Typing in a Program can verify the new text across caret blinks. On one x86_64 machine with ten trials per case and build, published v0.0.41 to this change went from 659 to 643 ms for a Tk entry, 345 to 333 ms for a GTK entry and 674 to 666 ms for multiline Tk text, all `SETTLED` (Product `178b348`, Lab `1009450`).
- **STILL1** A stationary `hold` can open a hover menu or tooltip, and a Run stopped by `look_first` gives a `next_action` for inspecting a successor or observing again. Lab verified tooltip and menu effects and unsent refusals for invalid holds (timing not measured, Product `b16dc30`, Lab `6e57c91`).

### Runs

- **FRAME1** Browser Runs can keep working in the main page while inner frames load. Lab verified that a frame covering the target or holding focus could still refuse input with `foreign_frame` or `stale_browser_target` and `dispatch_count: 0` (timing not measured, Product `1426e48`, Lab `0e9b5d5`).
- **C02B** A fresh released graphical Run can return a picture, targets and a new action context with `return: "compact"`. Lab acted from the returned context and verified that replay did not issue another grant and that a spent grant returned `STALE_FRAME` (timing not measured, Product `cc303f8`, Lab `3d22a74`).
- **RUNTXT1** A Run request can omit the schema, mode, evidence policy and ordinary timeouts. Lab verified minimal requests and refusals for unsupported or invalid fields (timing not measured, Product `05b2dc4`, Lab `92747bd`).
- **WAIT2** Agents can watch the whole Browser page, use a final wait of up to 50 seconds in a Run of up to 55 seconds, and resume the same predicate from the view returned on `wait_unmet`. Lab exercised a match across Runs and checked that a timeout refusal keeps the field path and admission minimum (comparative timing not measured, Product `ffd56ec`, Lab `d451ba3`).
- **SENT1** The `inputs` field above the receipts of an unfinished Run says which steps arrived, which have unknown delivery and which were never sent. Lab verified an `UNPROVED` edit that arrived once and an interrupted step that read `unknown` (timing not measured, Product `df84c6b`, Lab `24b4410`).

### Replies

- **WAY2** Opt-in experimental numbered choices let an agent send `choose` for a listed action, and the list takes under 0.1 ms to build (Product `d825e13`, Lab `582d9d6`). With one small local model alone on one GPU, the client’s own numbered list cut median task time to 0.54 of the ordinary method over two rounds on 15 known-solvable web tasks, with all tasks solved both ways, and a later two-round comparison on those same tasks solved all tasks using either list, with 70 of 70 chosen actions `SETTLED` and 16.4 s per task for Standpoint’s list against 14.9 s for the client’s list, within the variation between rounds using the same list.
- **LOOK1** A picture-only look now supplies a context for position actions, proposals inherit the last view if no successor is requested explicitly, and identical pictures can return as `same_picture`. In 20 hard visual tasks on v0.0.40, 146 of 469 turns only looked again, compared with 79 of 621 when the client imitated this rule, with 4 of 20 solved each way (Product `a404855`, Lab `88b932f`).

On a shared model server, three alternating passes through all 95 web tasks using published v0.0.41 yielded 271 of 285 solved and 2,187 model turns with the ordinary method, versus 277 of 285 solved and 1,216 turns with the client’s numbered choices (44% fewer turns). The difference in solved tasks may be chance. Elapsed time, pages in languages other than English and models that supply no probabilities were not measured.

### Installation

- **TESS1** Doctor reports optional OCR dependencies, and a view can explain missing Tesseract or requested language data while still returning its picture. Lab checked those diagnostics (timing not measured, Product `4695f7d`, Lab `4376640`).

### For agents that already use 0.0.41

Use `include: ["image"]` for a picture with position actions. An omitted `successor_include` inherits the last look, whereas `successor_include: []` skips the view. Keep the prior picture when the reply gives `image.status: "same_picture"`. To use numbered choices, add `"choices"` to `include`, `ready_include` or `successor_include`, and send `action: {"kind":"choose","n":...}` against the issuing context with `text` or `keysym` where called for. Read `result.chosen` for the resolved action.

For a Run, send the view’s `context`, a new `run_id` and `steps`. With `return: "compact"`, use `successor.context` for input when present. A final `wait_unmet` can return `result.observation` and a top-level continuation `context` for the same predicate with a new `run_id`. Omit `container` to watch the main page and set the step’s `timeout_ms` explicitly for a long wait. Read `quiet_ms` and `page_busy` separately. After `look_first`, follow `next_action` and send the pending press as the first step of a new Run. [Request and reply examples](docs/RUNBOOK.md#run-a-bounded-plan)

### Known issues

- When Chrome’s own suggestions are open for a `datalist` field, choosing a suggestion can return `unproved_browser_popup`, and presses elsewhere in a Run can repeatedly return `stale_browser_target`. Press `Escape` first. This occurred in 2 of 3 passes of one web task on v0.0.41, and a repair is in progress.
- A position click whose effect lands outside its region can still return `UNPROVED`. Read `result.changed` when present.
- A blinking caret can still cause `stale_region` in a Browser Run.
- Input aimed at a frame can still be refused, and a frame that takes the point or focus between the last check and dispatch can leave the step `UNPROVED`.
- The visual-editor comparison still solved 4 of 20 tasks with either client method. The solve rate on this release was not measured.

### Release evidence

The Product integration range is `ce1570a..deeb1ca`. `lab.lock` matches the Lab revision for this cut, `072d328efc1352152dd6909f604e50c99ee6a209`, and satisfies the exact-pair revision rule for that pair. Full installed exact-pair qualification is absent. [Release qualification](docs/RUNBOOK.md#release-qualification)

## 0.0.41 — 2026-12-23

### What you will notice

- Download files from an owned Browser and read their progress and finished paths.
- Get useful feedback sooner when a Program click changes something elsewhere in the window.
- Open gedit and find its editor sooner, even when a button has focus.
- Hold down keys or a mouse button while moving the pointer.
- Use more keyboard shortcuts and carry copied text through the session clipboard.
- Look again before sending another button press in a Run.
- Install the same Standpoint wheel with dependencies selected for your Python version.

### Browser

- **HOV1** Browser buttons that previously returned `UNPROVED` through hover or press paint can now settle when their own text, mark or declared state changes and holds. Lab verified this across seven button styles, with hover paint, timers and changes beside the control still `UNPROVED` (timing not measured, Product `8730850`, Lab `93c201f` and `8ecd10f`) [CITED].
- **DL1** Download links and eligible buttons now start private, session-scoped downloads where v0.0.40 blocked them. Lab read back the bytes for links, attachments, redirects, new tabs and Blob downloads, and verified cancellations and cleanup (timing not measured, Product `34e4969`, Lab `3a59346`) [CITED]. [Download replies](docs/RUNBOOK.md#download-a-file)
- **ISSWEB1** Browser double-clicks now require an attributable effect, ordinary handled submits can settle with a trusted visible change, and scripted Run clicks can settle on a change in the pressed control’s declared state. The earlier false settlements and refusals were covered by Lab controls, and replies now disclose `browser_targets_truncated` and `visual_settle_timeout` (timing not measured, Product `12a2c9e`, Lab `fd22b02` and `471c68c`) [CITED].

### Programs

- **WAITS1** On one x86_64 container with gedit focused on a button, observation went from 1.68 s to 0.15 s and listed the editor in 10 of 10 looks instead of 2 of 10 [CITED]. gedit opened in about 5.8 s in 5 of 10 tries before and in 0.6 s in 10 of 10 after, and ten ordinary programs opened as fast as before on another machine (Product `399d5a2`, Lab `7d955f4` and `60f3224`) [CITED].
- **KEY2** Program and Browser agents can use the session’s keyboard layout with Ctrl, Alt, Shift and Super, and use the newest text cut or copied by key with `paste`. Lab verified delivery on a Spanish layout and that refused chords send nothing (timing not measured, Product `75f28d5`, Lab `0453551`) [CITED]. [Keyboard and clipboard](docs/RUNBOOK.md#copy-and-paste-in-an-owned-session)
- **HOLD2** An owned Program or Browser now accepts `hold` with keys, a mouse button, pointer motion and optional taps, including as the first press of a Run. A logging program recorded a key held for 801 ms during 100 even pointer steps and the middle button held for 502 ms through 63 motion events (3D programs were outside this test, Product `ce1570a`, Lab `34ff56d`) [CITED].

### Runs

- **BRAKE1** Browser and Program Runs now send a press only as the first step, with later steps still able to wait, assert, scroll, focus an editor, type and use its supported editing keys. A later press that v0.0.40 could send now stops with `STOPPED`, `look_first` and `dispatch_count: 0`, preserving earlier steps (timing not measured, Product `17e7d2f`, Lab `fe267c0` and `290771f`) [CITED]. [Press only in the first step](docs/RUNBOOK.md#run-a-bounded-plan)

### Replies

- **MARK1** A `targets`-only view with no named elements now labels the visual marks within the view’s deadline, where agents previously had to ask for labels separately. Lab used a label from the first view to click a Tk control (timing not measured, Product `0ab6411`, Lab `8e0665d`) [CITED].
- **PRV1** A Program position click now needs a change attributable to the pressed control to settle, and `result.changed` reports other changed areas while the effect remains `UNPROVED`. At cut base `ce1570a`, 0 of 205 presses on dead places settled, including beside a self-updating label, and 20 of 20 live buttons settled (Product `7d114d6`, Lab `92b99f7`) [CITED].
- **HERE1** A Program click can report `changed_at_point` when the pressed area changed without enough evidence to settle, or `changed_elsewhere` with the boxes to inspect. In paired runs on one x86_64 VM with a two-region Tk window, the off-point `UNPROVED` reply went from 2.73 s on v0.0.40 to 0.78 s at `1ce2348` with passing controls, and proved clicks, typing and Chrome open, click, focus, type and scroll showed no difference above the noise (Product `caa590e`, Lab `00b67e8` and `f2f5b91`) [CITED].
- **HERE2** When focus moves between fields, a Program click reply now prefers the new change over a smaller repeating change such as the ring left by the old field. Lab verified the new focus ring could be named without claiming `SETTLED`, and a clock beside a dead point still returned `changed_elsewhere` (timing not measured, Product `930db6a`, Lab `25ef897` and `db709c9`) [CITED].
- **LEAN1** Complete views with named elements now leave out redundant and low-confidence marks and report the count in `visual_marks.left_out`. Lab verified that retained marks over pictures, frames, canvases and controls the tree does not describe stay available, as do marks for incomplete views or explicit `ocr` or `description` requests (timing not measured, Product `3c0394f`, Lab `eb30cc0` and `700093c`) [CITED].

### Installation

- **PYVER1** The stable-ABI wheel can use per-interpreter dependency pins, and a missing offline wheel now gives `artifact_unavailable` before staging. On a plain Ubuntu 26.04.1 x86_64 host, public v0.0.40 installed, passed its probes and cleaned up with CPython 3.12.16 but returned `artifact_drift` with 3.14.4 because its NumPy and Pillow wheels were pinned for 3.12, while the PYVER1 build installed, opened a Program and delivered a click on both interpreters (timing not measured, Product `9c2c099`, Lab `d907571` and `13b1b36`) [CITED]. [Tested install routes](docs/AGENT_INSTALL.md#supported-cpython)
- **REDLAB1** Lab aligned stale Browser replay assertions with `STALE_FRAME` and `next_action: observe`, updated its serial cleanup fault fixture and recorded remaining Product findings (timing not measured, Lab `4e96fb7`) [CITED].

### For agents that already use 0.0.40

Keep sending `context` and `action` to `standpoint_propose`. For `key` or `key_visible`, send modifiers in `keysym` as in `ctrl+shift+Left`. When the view offers `hold`, send `ms` plus the keys or button and any motion, then read `result.delivery.sent`. For Browser downloads, read `result.effect.download` in the click reply and `result.downloads` in observations, and keep any finished file you need before close. For position clicks, read `error_detail.reason` and `result.changed` and use the next observation before deciding what to do. Compact views can return `visual_marks.left_out`, and Browser limitations can name target truncation or a visual settlement timeout. After `look_first`, preserve the earlier steps, observe and send the pending press as the first step of a new Run. [Request and reply examples](docs/RUNBOOK.md#browser-and-program-sessions)

### Known issues

- A position click whose effect lands outside the named region can still return `UNPROVED`. The faster reply above was measured for the Program fixture. Browser off-region reply timing for this cut was not measured.
- A blinking caret can still trigger `stale_region` before input is sent. Observe again and retry.
- A Run can still be refused on a page containing a frame.
- A page with zoom saved in its profile from 67% to 150% can fail to observe or offer misplaced positions [CITED]. Use Ctrl+0 to reset page zoom. A repair has been accepted for the next release.
- A small model solved 4 of 20 hard visual-editor tasks with v0.0.40 [CITED]. Performance on this cut was not measured.

### Release evidence

Eter compared the published v0.0.41 and v0.0.40 files in paired runs with passing controls. The click in a Tk window whose effect landed away from the pointer went from 2.73 to 0.78 s, a proved click there took 6 ms longer, and the other measured actions showed no difference. Across three passes the web suite solved 271 of 285 tasks on v0.0.41 and 270 of 285 on v0.0.40.

The Product integration range is `b3b4283..ce1570a`. `lab.lock` pins Lab HEAD `34ff56d21776d4efc0efc3a4403bf998bcacf011` [MEASURED], satisfying the exact-pair revision rule. Full installed exact-pair qualification is absent. [Release qualification](docs/RUNBOOK.md#release-qualification)

## 0.0.40 — 2026-12-22

### What you will notice

- Enter accents, line breaks and long passages in Browser editors.
- Let a Run press several buttons in order as the page reaches each condition.
- Watch a live session in a window, take control and give it back.
- Keep working after a delivered action changes a program's window, when Standpoint can still prove control.
- Get page text with the first view or the view after an action.

### Browser

- **RICH1** Use `type` in eligible Browser fields and rich editors for exact text of up to 14,336 UTF-8 bytes as JSON in each call, repeated up to 65,536 UTF-16 units in a field [CITED], including accents and line breaks, with readback, and act on offered ARIA menu choices and sliders across eligible redraws. Rich text and controls on redraw previously lacked that proof, and oversized text still refuses before input (timing not measured, Product `b0d2c21`, Lab `63829bd` and `401abbf`) [CITED].

### Programs

- **LAW1** A delivered action that changes an owned window can now return `UNPROVED` and let the agent observe and continue when custody is still proved. Lost acknowledgments and human takeover still fence input, and a delivered Browser action whose page is lost advises `inspect_session` (timing not measured, Product `da3cf19`, Lab `7a6b7fc` and `f05e4be`) [CITED].

### Runs

- **CDPW1** A Run can now press a Browser button that formerly refused without state or document proof, using `expect.kind: delivery`, and continue to the next button when a previously unmet `wait_until` condition matches in the same document. Each click remains `UNPROVED` with `native_outcome: delivered` outside `verified_prefix`, and without a qualifying match the Run stops (timing not measured, Product `8da8460`, Lab `cb823c0` and `3dd9ff1`) [CITED].

### Replies

- **INC1** Ask for `text` in `ready_include` or `successor_include` to read the first page of visible Browser text alongside the view, previously available via a separate observe. If reading fails, check `text.reason` in the view while retaining the open or action result (timing not measured, Product `9372cc5`, Lab `8c5b1c4`) [CITED].
- **REL39** The public smoke now checks that discovery advertises the single `context` and `action` proposal form for agents to use (timing not measured, Product `4cc3634`) [CITED].

### Viewer

- **VIEW1** Use `standpoint view` to list and watch sessions or `standpoint mcp --viewer desktop` to open a live window for each new session, with **Take control** and **Stop** to return it. The agent can follow `next_action: session_resume` after the human returns control (timing not measured, Product `e7f8e76`, Lab `20f970f`) [CITED]. [Watch a session](docs/RUNBOOK.md#watch-a-session-and-take-control)

### For agents that already use 0.0.39

Keep using the compact `standpoint_propose` call with `context` and `action`. A refused expanded Browser text decision can now offer the compact call in `send_instead`. Request page text with `ready_include` on open or `successor_include` on propose and read `result.observation.text`. For an opted-in Run click, read `result.receipts[].matched` for the page condition and `native_outcome` for delivery. When a delivered action returns `UNPROVED`, follow the reply's next action and use a fresh view when offered. If the reply is lost or delivery is unknown, recover it before sending further input. After a viewer handback, call `standpoint_session_resume` and observe again. [Request and reply examples](docs/RUNBOOK.md#browser-and-program-sessions)

### Known issues

- A click that does nothing can return `SETTLED` if something less than 48 pixels from the pointer changes on its own just after the press. This was seen in this cut and in v0.0.38 and v0.0.39 with an inert button beside a label updating every one to three seconds. A farther label did not trigger it [CITED].
- A position click whose effect lands outside the named region can be delivered and return `UNPROVED` after about 2 s in a Program or 4 s on a page [CITED].
- A blinking caret can trigger `stale_region` before input is sent, in about half the attempts on one page with a focused field [CITED]. Observe again and retry.
- Links with the `download` attribute are omitted from offers, and downloads are blocked [CITED].
- A Run can be refused on a page containing a frame. At 80% page zoom, observation can fail, and at 150%, clicks can be refused [CITED].

### Release evidence

The Product integration range is `6250e74..9372cc5`. `lab.lock` pins Lab HEAD `8c5b1c48efbc9564ec3855c626bd401a3ad72af3` [MEASURED], satisfying the exact-pair revision rule. Full installed exact-pair qualification and matched timing for this cut are absent. [Release qualification](docs/RUNBOOK.md#release-qualification)

With a small model on 95 web tasks and 59 desktop tasks, three passes each, v0.0.40 solved 270 of 285 web attempts and 171 of 177 desktop attempts, up from 266 and 169 on v0.0.39. Web model turns fell from 2,596 to 2,141 and malformed web calls fell from 9.5% to 2.6% [CITED].

## 0.0.39 — 2026-12-22

### What you will notice

- Click controls after scrolling a page.
- Use the same short request form for every action.
- Read why a request was refused and what to send next.
- Open programs such as Tk without the previous accessibility wait.
- Keep working when a click opens or closes a window in the same program.
- Keep the session when a program's own tooltip appears.
- Read the text of a page section on request.
- Wait for a new control to appear or for changing text to settle.

### Browser

- **HIT1** Click listed controls after horizontal or vertical scrolling and keep the session when a covered target or a page that moved before the press yields `stale_browser_target` with no input sent. Scrolled clicks could previously return `INPUT_UNCERTAIN` (timing not measured, Product `8a341d9`, Lab `c9498c1`) [CITED].
- **FQ10** Drag items on owned Chrome pages that use HTML drag and drop, with the destination checked again before release. Where drags previously cancelled just after starting, an unproved release now retires the private display and reports `INPUT_UNCERTAIN` or `cleanup_unproved` (timing not measured, Product `6a7bb75`, Lab `15c6eb5`) [CITED].
- **C05C** Aim `type_visible` at the focused Browser field. A disjoint or edge-touching region could previously type into that field and now returns `REFUSED` / `focused_field_outside_region` with `dispatch_count=0` (timing not measured, Product `abcb526`, Lab `f36119d`) [CITED].
- **PROF1** Reopen a named persistent Browser profile to keep sign-ins, list it through MCP or the CLI, and delete it by name through the CLI. A rotating test sign-in was lost with a private clone and survived ten close/open cycles in a persistent profile (timing not measured, Product `25ddc9c`, Lab `b345498`) [CITED]. [Persistent profiles](docs/RUNBOOK.md#keep-sign-ins-in-a-persistent-profile)
- **ATT1** Observe again after a Browser proof wait cuts a read, provided the same page can still be proved. The next observe previously returned `REFUSED` / `attachment_lost` (timing not measured, Product `ec97875`, Lab `3b14883`) [CITED].
- **TEXT1** Request `include: ["text"]` with an issued container ID to read its rendered text in pages, including the length and digest. Lab verified the new read with 100 KB of exact text, `text_changed` for changed content, and `sensitive_text` for sensitive content (timing not measured, Product `5753942`, Lab `a4c4b6d`) [CITED]. [Read page text](docs/RUNBOOK.md#read-the-text-of-a-page)

### Programs

- **FQ6** Open a Program onto its owned startup dialog, such as Calc's CSV Text Import, and dismiss it to continue in the proved primary window. Opens that previously ended with `WINDOW_UNPROVED` can now bind the dialog, and dismissal can settle as `program-startup-dialog-closed` (timing not measured, Product `4104efe`, Lab `9862f77`) [CITED].
- **FQ11** Keep using a Program when a delivered input opens or closes one of its windows and the successor window can be proved. Previously this could end in `INPUT_UNCERTAIN`, and a qualified successor now returns `UNPROVED` / `program_window_changed` and a later control epoch (timing not measured, Product `98fe9e6`, Lab `dabaa25`) [CITED].
- **FQ12** Open Programs with several proved main windows and select among them. An unfocused tie could previously return `ambiguous_window`, and open now selects owned focus or the lowest XID among eligible primaries (timing not measured, Product `7b6a11c`, Lab `124171a`) [CITED].
- **AXW1** Once a Program is proved unregistered with AT-SPI at startup, later observations and proposals read the registry once per call and can pick up late registration. The unit recorded a 1.5 s wait per later observe before the change and about 0.06 s per observe after it, with median Tk proposal time going from about 4.05 s to about 1.12 s (Product `aaefe5a`, Lab `1620adf`) [CITED].
- **AXW2** Get the first view of an unbridged Program immediately after the initial accessibility read, skipping the previous 5.0 s registration wait (Product `30311a5`, Lab `93151d8`) [CITED]. In the release comparison on one x86_64 machine, median Tk window open went from 5.75 s to 0.75 s between `5753942` and `80d66ec`, and none of the other measured Tk, Chrome or GTK actions slowed [CITED].
- **TIP1** Keep using the session while a Program's own tooltip is visible and check its bounds in `program_popups` before sending input. An owned tooltip could previously leave a delivered action at `INPUT_UNCERTAIN` and block later observations (timing not measured, Product `80d66ec`, Lab `b63fcc3`) [CITED].

### Runs

- **WAIT1** Use `appears` or `text_stable` to wait inside an issued Browser container and read the `matched` receipt when the condition is met, including after redraws. Wait steps previously checked frozen controls, and an unmet page wait can now retain its baseline for the next Run with zero input dispatches (timing not measured, Product `75ce6c7`, Lab `d721c1e`) [CITED]. [Run page waits](docs/RUNBOOK.md#run-a-bounded-plan)
- **C11** Read `result.path` and `result.expected` to correct a refused Run step, and reuse the still-live context with a fresh `run_id` when `next_action` offers it. These refusals previously gave a bare reason (timing not measured, Product `a75c8ad`, Lab `d7334e2`) [CITED].
- **E32** Keep using a session past the previous limits of 32 proposals and 4,096 Run journal files as settled proposal history rotates and completed, reported Run records are retired. Old proposal IDs still resolve and stay spent, and Lab fixtures cover 200 clicks in each of a Program and a Browser plus 5,000 Runs (timing not measured, Product `fc2b8cd`, Lab `92a5b97`) [CITED].

### Replies

- **FQ7** Read all validation violations in one response, with the received and expected types and a correction when the bound live view offers it. Previously the response reported only the first violation (timing not measured, Product `d5fe5da`, Lab `57a60c4`) [CITED].
- **FQ8** Follow `read_result_observation` when the original `UNPROVED` proposal reply carries a usable successor, and follow `observe` on a replay. Previously the first reply to publish the view could claim the shortcut even on replay (timing not measured, Product `31dd1e8`, Lab `a67c3bf`) [CITED].
- **FQ9** With a successor requested, use the fresh view and context from an eligible `not_sent` proposal refusal with `dispatch_count=0`. Such refusals previously left the token spent without a replacement view (timing not measured, Product `20e26e5`, Lab `9da8303`) [CITED].
- **FORM1** Read one proposal form in `tools/list` and use the complete `send_instead` call on eligible refusals. The advertised tool lists went from 8,996 to 7,909 tokens in Profile D and from 2,183 to 1,553 tokens in Profile P, using o200k_base (timing not measured, Product `dc1069f`, Lab `768875c`) [CITED].
- **MSG1** Read the refused field, received type and size, accepted input and next step in the JSON-RPC error's `message`, previously a bare “Request refused” and now capped at 300 characters [CITED]. Mixed observe requests previously could lose the entire view when text was unavailable, and now return the other sections with the reason in `text.reason` (timing not measured, Product `6c0be67`, Lab `9eb5803`) [CITED].

### For agents that already use 0.0.38

`tools/list` shows only `context` and `action` as the proposal form. The expanded `standpoint_propose` form remains accepted with the same identity, freshness and authority checks. Follow a returned `send_instead.tool` and `send_instead.arguments` when the suggested call matches your intent. For JSON-RPC refusals, read `message` for the explanation and `data` for structured details. An observe that asks for text alongside other sections may carry those sections and a `text.reason` in the same reply. [MCP request and reply examples](docs/RUNBOOK.md#browser-and-program-sessions)

### Known issues

- A Browser button with hover or focus paint can receive the click and return `UNPROVED`. A Run stops there.
- A Run on a page containing a frame is refused with `stale_browser_target`.
- At 80% Browser zoom, observation can fail with `UNCERTAIN_OUTCOME` / `invalid_viewport`. At 150%, clicks can be refused before input is sent [CITED].
- Some GTK and Qt dialogs, menus and drags leave the session at `INPUT_UNCERTAIN` after the input arrived.

Fixes are in progress. AI testers have yet to replay the linked issues on this version, and those issues remain open. [Issue tracker](https://github.com/oguirado/Standpoint/issues?q=is%3Aissue+is%3Aopen)

### Release evidence

The Product range is `8ef8d96..8a341d9` and `lab.lock` pins Lab HEAD `c9498c1b7d2409631c9521ad312b83db9a9b18ce` [MEASURED]. The pin satisfies the exact-pair revision rule. Full installed exact-pair qualification is absent. [Release qualification](docs/RUNBOOK.md#release-qualification)

Between v0.0.38 and `5753942`, none of the measured actions slowed [CITED]. One pass through the internal web suite at `80d66ec` solved 84 of 95 tasks [CITED]. Passes differ by several tasks.

In paired runs on one x86_64 virtual machine with the control passing, v0.0.39 versus v0.0.38 brought Tk open from 5.76 to 0.77 s, a click from 4.22 to 2.72 s, and the fixed sequence from 56.2 to 21.2 s [CITED]. Chrome and GTK showed no difference above the noise. No measured action was slower [CITED].

On 95 web tasks with a small model and three passes each, the earlier tester package (v11) solved 250 of 285 attempts and `4cc3634` solved 267 of 285. Malformed calls fell from 17.6% to 12.4% [CITED].

## 0.0.38 — 2026-12-22

The delta starts at REL37 Product integration `52fe238d99efe2347549201635660d9d9a4060ff` and Lab receipt `d3d4fcf11b149fcbf4f0eafbcbae0b8d06a1b503` [MEASURED]. For issue #84, `lab.lock` advances from `7d4272136b1bbc48014d7096161c6229fd7d84c4` to Lab integration HEAD `d12523e364c2d9657e75ca8c680826418924d448` [MEASURED]. The pin satisfies the exact-pair revision rule. Full installed exact-pair qualification is absent. [Release qualification](docs/RUNBOOK.md#release-qualification)

### MCP observations and proposals

AI testers have yet to replay the FQ1–FQ5 issues on this version. All linked FQ issues remain open.

- **FQ1** Explicit and compact target-bearing Browser observations now grant raster gestures, including `double_click` and `right_click`, for eligible targets. An unavailable grant returns `browser_raster_not_offered`. Program observations retain typed refusals on targets with empty action lists and offer `click_at_fallback` when pointer permission is present. Read failures preserve the observation stage and reason in `HOLD`, `REFUSED` or `UNCERTAIN_OUTCOME` as applicable [CITED]. Matched before/after measurements are absent. Product integration `51360b6`, Lab receipt `f8fbc45`. [#106](https://github.com/oguirado/Standpoint/issues/106) · [#110](https://github.com/oguirado/Standpoint/issues/110)
- **FQ2** Program `key_visible` now accepts `ctrl+d`. The previous contract refused it before resolving context. Compact and full Calc proposals each returned `SETTLED` with `dispatch_count=1`, independent `.fods` readback and `CLOSED`. Browser proposals using this chord returned `UNSUPPORTED_CAPABILITY` before dispatch [CITED]. Installed-wheel proof and matched timing are absent. Product integration `f43979b`, Lab receipt `ac229d5`. [#7](https://github.com/oguirado/Standpoint/issues/7)
- **FQ3** Agents can use selection, deletion, movement, undo and redo keys on proved owned Browser editables, including Enter/Return on a focused textarea. This applies to eligible semantic and visual-edit proposals and ID-target `standpoint_run` steps. Chrome-native datalist typing and editing are supported when the popup is proved to belong to the field. Foreign or ambiguous popups and covered editors still refuse before dispatch. Lab verified replacement-field search with independent URL readback and passed 124/124 native CDP overlay tests [CITED]. Matched before/after timing and installed replay are absent. Product integration `7f341ad`, Lab receipt `4b98f14`. [#107](https://github.com/oguirado/Standpoint/issues/107) · [#37](https://github.com/oguirado/Standpoint/issues/37) · [#87](https://github.com/oguirado/Standpoint/issues/87)
- **FQ4** An agent can send Prior/Next to a proved focused Evince document, click an observed xcalc key and verify the owned LCD, and open the owned gedit Save As chooser using `ctrl+shift+s` or untitled `ctrl+s`. Visual Save As previously returned `INPUT_UNCERTAIN` / `unjoined_effect`. Lab passed 5/5 live FQ4 and SA1 cases, including Evince Next reaching `OMEGA`, xcalc `7+5=12` and gedit saved-byte readback. Wrong focus returned `ax_receiver_changed` and foreign cover returned `drawable_obscured` [CITED]. Matched timing and installed exact-pair evidence are absent. Product integration `d537cdf`, Lab receipt `d12523e`. [#111](https://github.com/oguirado/Standpoint/issues/111) · [#20](https://github.com/oguirado/Standpoint/issues/20) · [#124](https://github.com/oguirado/Standpoint/issues/124)

### Bounded runs

- **FQ5** Agents can read supported CDP activation proofs in `result.run.cdp_steps`. Unsupported activation expectations previously dispatched once and ended `UNPROVED`. They now return `STOPPED` / `REFUSED` / `unsupported_expectation` with `dispatch_count=0`, `verified_prefix=0` and no pointer motion. Proved link or form navigation and handled single-select form submissions returned `COMPLETED` / `SETTLED` with `dispatch_count=1` and `verified_prefix=1`. A foreign timer alongside blocked navigation still returned `STOPPED` / `UNPROVED` with a null evidence digest [CITED]. Matched timing and installed-release proof are absent. Product integration `5093002`, Lab receipt `6edc450`. [#75](https://github.com/oguirado/Standpoint/issues/75)

### Documentation and test custody

- **MAP37** Updates the Product and Lab truth maps for REL37, FX29, FX127, RL1 and RL2. The Product map reached 29,997 B and 8,197 o200k_base tokens (+5 B, +12 tokens vs. `5175a7e`). The Lab map reached 14,997 B and 4,159 tokens (+4 B, +14 tokens vs. `e864baa`) [CITED]. Matched before/after throughput is absent. Product integration `ea9515d`, Lab receipt `c9808bc`. [Product truth map](MAP.md)
- **RL1** Moves inline Rust tests for authority, CDP, IPC and X11 to Lab overlays. Of the 95 inline tests in those modules, 88 moved and 7 stayed in Product. Four ignored resident startup tests stayed with Product IPC. Product decreased by 47,481 o200k_base tokens from `52f0c055`. The overlay retained 95/95 affected test IDs and passed 89/89 non-ignored affected cases using a scratch-only workaround for FX127 [CITED]. Matched runtime measurements are absent. Product integration `4e26cfe`, Lab receipt `d29e023`.

**Inherited wheel packaging and compaction.** WHL1 synchronized the wheel source inventory after planner retirement and restored offline source-wheel and bootstrap builds (Product `ecba49f`, Lab receipt `6363d63`). WHL1 recorded 85 tracked paths (38 wheel-source and 47 source-only) [CITED]. This cut has 93 tracked paths (38 wheel-source and 55 source-only) [MEASURED]. The historical Product census at `6f7b390` measured a decrease from 860,048 to about 766,000 o200k_base tokens [CITED]. A fresh full-tree census is absent.

**Known issue (#56).** The external inert-click report stays open and an installed replay is absent. P9R fixed PERF9's early hover release for multi-frame fades. On the historical X86C cut (`fc5b3d6`), paint starting roughly 325–450 ms after motion could let an inert visual click report `SETTLED`. This cut inherits AUDP9R from v0.0.16 (`ad4330b`, Lab receipt `c1d0032`), whose 380 ms delayed hover and 400 ms CSS contrasts returned `UNPROVED` [CITED]. [#56](https://github.com/oguirado/Standpoint/issues/56)

**Known open Program issues.** Inkscape can fail to prove a window at open (`WINDOW_UNPROVED`). Observing blank LibreOffice Impress can return `UNCERTAIN_OUTCOME` [CITED]. [#119](https://github.com/oguirado/Standpoint/issues/119) · [#114](https://github.com/oguirado/Standpoint/issues/114)

**Linux x86_64 assets.** v0.0.37 published its Linux x86_64 wheel, installer and checksums [CITED]. [v0.0.37 release assets](https://github.com/oguirado/Standpoint/releases/tag/v0.0.37)

## 0.0.37 — 2026-12-20

The release delta starts at REL36 Product integration `d44b02c38ce0c4e6d006195398301228898b3e94` and Lab receipt `86e0d5839a4747aea4241d9da6beb453452df5bb` [MEASURED]. For issue #84, `lab.lock` advances from `a5fd49fe104a6bbd3801da406a7d1ab9a083dd21` to Lab integration HEAD `7d4272136b1bbc48014d7096161c6229fd7d84c4` [MEASURED]. The pin satisfies the exact-pair revision rule. Full installed exact-pair qualification is absent. [Release qualification](docs/RUNBOOK.md#release-qualification)

### MCP behavior

- **FX29** Owned Browser close previously omitted window notification timing. A proved `CLOSED` reply can now include `close_phases.window_notify` with `elapsed_ns` and `sent` or `not_sent`. Skipped, malformed and unproved phases remain omitted [CITED]. Matched before/after timing is absent. Product `d3c5983`, Lab receipt `6292a70`. [Close phases](docs/RUNBOOK.md#browser-and-program-sessions)
- **FX127** A retained accessibility sample could leave a stable registered editor at `pending` / `ax_editable_changed`. Program observation now refreshes that sample before capture within the existing request budget. Lab verified `ax_readiness=ready` with AT-SPI targets for both `gedit <file>` and `gedit --standalone <file>`, exact saved bytes, and `CLOSED` with `owned_objects_absent=true`. Edits between reads still yielded `pending` / `ax_editable_changed` with zero AT-SPI targets, and Tk still reported `structure_unavailable` [CITED]. Matched timing and installed replay are absent. Product `7999c75` and `92b4fdb`, Lab receipt `4790379`. [Program observations](MAP.md#promises)

### Audit and Lab evidence

- **MAP36** Updates the Product and Lab evidence maps for REL36, HV054, HV055 and MU38, and records the canvas fixture dependency. The Product map measured 29,992 B and 8,185 o200k_base tokens (−211 B, +211 tokens versus `9fa0e4c`). The Lab map measured 14,993 B and 4,145 tokens (+30 B, +1 token versus `6538eec`). The receipt records 42/42 projection and visual-evidence checks and 16 MCP tools with zero map drift [CITED]. Matched release timing is absent. Product `9f4b907`, Lab receipt `e864baa`. [Product truth map](MAP.md)

### Compaction

- **RL2** Moved historical release notes to Lab `CHANGELOG_HISTORY.md`, reachable through `lab.lock`, and updated the Lab guards to read both files. At integration, Product `CHANGELOG.md` went from 185,581 B and 46,399 o200k_base tokens to 4,803 B and 1,268 tokens. The receipt reports a net Product reduction of 45,115 tokens and a byte-identical archive of 35 sections (180,916 B) [CITED]. Product `6105803`, Lab receipt `7d42721`.

**Inherited wheel packaging and compaction.** WHL1 synchronized the wheel source inventory after planner retirement and restored offline source-wheel and bootstrap builds (Product `ecba49f`, Lab receipt `6363d63`). The WHL1 inventory had 85 tracked paths (38 wheel-source and 47 source-only) [CITED]. The historical Product census at `6f7b390` measured a decrease from 860,048 to about 766,000 o200k_base tokens [CITED]. A fresh full-tree census is absent.

**Known issue (#56).** The external inert-click report during 600 ms and 1,000 ms hover fades remains open [CITED]. An installed rerun is absent. P9R fixed PERF9's early hover release for multi-frame fades. On the historical X86C cut (`fc5b3d6`), paint beginning roughly 325–450 ms after motion could still let an inert visual click report `SETTLED` [CITED]. This cut inherits AUDP9R, shipped in v0.0.16. Its 380 ms delayed hover and 400 ms CSS contrasts returned `UNPROVED` [CITED] (Product `ad4330b`, Lab receipt `c1d0032`). [#56](https://github.com/oguirado/Standpoint/issues/56)

**Linux x86_64 assets.** v0.0.36 published the Linux x86_64 wheel, installer and checksums [CITED]. [v0.0.36 release assets](https://github.com/oguirado/Standpoint/releases/tag/v0.0.36)

## 0.0.36 — 2026-12-18

The release delta starts at REL35 Product integration `fdb3e09e81e0ab802587564ca79359e4395fdab0` and Lab receipt `8bfef0d2a3c99b9060db6bcd732c09491b02bd32` [MEASURED]. For issue #84, `lab.lock` advances from `00a0d3d05e11ada91634f218a837eaf5c47e465d` to Lab integration HEAD `a5fd49fe104a6bbd3801da406a7d1ab9a083dd21` [MEASURED]. The pin satisfies the exact-pair revision rule. Full installed exact-pair qualification is absent. [Release qualification](docs/RUNBOOK.md#release-qualification)

### MCP behavior and bounded runs

- **MU38** [Browser canvas gestures] On Browser canvases, unbound `click_at` proposals for offset marks (2–32 px) and unbound `drag` proposals previously ended `UNPROVED` / `region_change_unproved` [CITED]. Prompt, in-scope canvas paint can now settle these proposals and verify visual `region_changed` steps in `standpoint_run`. Lab proposals returned `SETTLED` for 2, 8 and 32 px marks, iframe clicks, and short, wide, two-frame, slow and iframe drags. A three-click Run returned `COMPLETED` [CITED]. Inert timers, off-point timers, fades, outside paint and the ISS56/MU5 controls stayed `UNPROVED`. Unmapped drags returned `REFUSED` / `unsupported_button` before dispatch [CITED]. Matched before/after timing is absent. Product `edeff9c`, Lab receipt `a5fd49f`.

### Documentation audits and Lab evidence

- **HV054** [MCP client guidance] Replaces examples built around flat `cu.action/v1` proposals and `proposal_id` waits with opaque-context `standpoint_propose`, `standpoint_wait_verify(original_request_id=...)`, and `ready_include` and `successor_include` examples. The Runbook documents nested observation context, server defaults and how to recover crowded-out marks using `standpoint_observe` and cursor paging. Lab cases verified recovery and refused a proposal using an omitted mark before dispatch [CITED]. Matched before/after measurements are absent. Product `5b3088d`, Lab receipt `7d6ce77`. [MCP proposal and verification](docs/RUNBOOK.md#browser-and-program-sessions)
- **HV055** [Visual evidence audit] Documents Browser tab URLs, canvas clicks and hover timing separately, with evidence scoped to the corresponding fixtures. It reconciles the historical ISS56 and hover notes and scopes the RS1 and RS2 throughput claims to their Lab cases. The receipt records 66/66 resolved commit pins, 3/3 Lab checks that detected regressions on parents and isolated mutations, and a net increase of 30 o200k_base tokens from Product integration `9fa0e4c` [CITED]. Installed release timing for this cut is absent. Product `a9fad3b`, Lab receipt `956017e`. [Visual proof](MAP.md#promises)

### Evidence map and inherited packaging

- **MAP35** [Internal Product and Lab evidence maps] Refreshes source coordinates and the Lab catalogue, and adds stale-coordinate contrasts. Relative to MAP33, the Product map decreased by 9 bytes to 29,985 bytes and increased by 106 o200k_base tokens to 7,927. The Lab map decreased by 25 bytes to 14,963 bytes and by 6 tokens to 4,144. The tool-map check recorded 16 MCP tools and zero drift, and the Lab projection suite passed 38/38 [CITED]. Matched before/after throughput is absent. Product `92f7943`, Lab receipt `6538eec`. [Product truth map](MAP.md)

**Inherited wheel packaging and compaction.** WHL1 synchronized the wheel inventory after planner retirement and restored offline source-wheel and bootstrap builds (Product `ecba49f`, Lab receipt `6363d63`). The historical receipt recorded 85 tracked paths with 38 wheel-source and 47 source-only [CITED]. This cut has 93 tracked paths with 38 wheel-source and 55 source-only [MEASURED]. The Product census at `6f7b390` recorded a decrease from 860,048 to about 766,000 o200k_base tokens [CITED]. A fresh census is absent.

**Known issue (#56).** The external report of inert clicks during 600 ms and 1,000 ms hover fades remains open [CITED]. An installed rerun is absent. P9R fixed PERF9's early hover release for multi-frame fades. On the historical X86C cut (`fc5b3d6`), paint starting roughly 325–450 ms after motion could still let an inert visual click report `SETTLED` [CITED]. AUDP9R shipped in v0.0.16 and is inherited in this cut. Its 380 ms delayed hover and 400 ms CSS contrasts returned `UNPROVED` [CITED] (Product `ad4330b`, Lab receipt `c1d0032`). [#56](https://github.com/oguirado/Standpoint/issues/56)

**Linux x86_64 assets.** The previous release publishes an x86_64 wheel, installer and checksums [CITED]. [Previous release assets](https://github.com/oguirado/Standpoint/releases/tag/v0.0.35)

Historical releases (0.0.35 through 0.0.1) are archived in `CHANGELOG_HISTORY.md` in the Lab repository pinned by [`lab.lock`](lab.lock).
