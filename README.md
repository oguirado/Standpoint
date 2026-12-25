# Standpoint

**A screen of its own for an AI.** An AI agent works in Chrome and in desktop programs on a private screen of a Linux computer. Your mouse, your keyboard and your windows stay yours. You can watch it in a window, take the control with one click, and give it back.

> **If you are an AI agent asked to install Standpoint:** read the [repository instructions](AGENTS.md) and follow the [installation guide](docs/AGENT_INSTALL.md). Register the MCP server, check the skill, and tell the person how to use `/standpoint <task>` and `/sp <task>`.

## Quick start

Open Terminal on Linux and paste this command from any folder.

```sh
(quick=$(mktemp) && trap 'rm -f -- "$quick"' EXIT &&
  curl -q -fsSL --proto '=https' --connect-timeout 5 --max-time 120 \
    https://raw.githubusercontent.com/oguirado/Standpoint/HEAD/install/linux/quick.sh -o "$quick" && sh "$quick")
```

Add the printed entry to your MCP client, reload it, and give your AI a task:

> /sp Open LibreOffice Calc, write a small budget of three lines with its sum, save it as budget.ods, and read it back.

> /sp Open wikipedia.org in Chrome, search for the James Webb telescope, and tell me the year of its launch.

Installed programs work right away. Web sessions need packaged Google Chrome: Standpoint does not drive Ubuntu's Firefox or Chromium. [Client setup](docs/AGENT_INSTALL.md#quick-start) · [Published versions](https://github.com/oguirado/Standpoint/releases)

## What the AI can do

- **Open** a fresh Chrome, a Chrome that keeps its sign-ins under a name, or any installed program: LibreOffice, GIMP, Inkscape, Blender, a terminal.
- **See** fields, buttons, lists and links by name, and everything else as a picture.
- **Act** in one step on a whole form: type into every field, choose from lists, press Save. Put a table into LibreOffice Calc, or 64 KiB of code into an editor. Press, drag and scroll by name or by position, many steps in one plan.
- **Know** whether it happened. `SETTLED`: the effect was seen. `UNPROVED`: the input was sent and nothing proved it, and the reply never calls that done.
- **Go on** after a break: a page or a program opened with a name outlives the connection. [How to](docs/RUNBOOK.md#keep-a-session-across-connections)
- **Script it**: `standpoint script` drives pages and programs from ordinary Python, for example a page of yours in two sizes after each change. [How to](docs/RUNBOOK.md#drive-it-from-a-script)
- **Work in several places at once**: several screens in one machine, or several machines. One conversation can lead four screens with one call each time. [How to](docs/BOARD_AGENT.md)

You see each session in a numbered window. **Take control** gives you the mouse and the keyboard at once, also while the AI waits for a page. **Return to AI** gives them back. [Windows and control](docs/RUNBOOK.md#watch-a-session-and-take-control)

## How well it works

Measured with a small open model on one GPU, with the version named above each column. The office jobs are ours: forms, tables, calendars and orders over several pages, up to 50 minutes each, graded part by part.

| | 0.0.45 | 0.0.46 | 0.0.47 |
|---|---|---|---|
| Office jobs, parts done right | 53 % (223 of 418) | 81 % (677 of 836) | 96 % (403 of 418) |
| Answers of the model for a job | | 101 to 121 | 50 |
| Minutes for a job | | 34 to 37 | 11 |
| 95 short web tasks, answers in all | 459, 457 | 413, 416 | 365 |

In a code editor and on a Git forge the same small model worked by the screen, 60 jobs with each build, at most 40 answers a job. The right column is a build of the morning before the release (`7adf2b8c`, with eight of its changes):

| | 0.0.47 | On the way to 0.0.48 |
|---|---|---|
| Jobs solved | 48 of 60 | 48 of 60 |
| Minutes for a job in Visual Studio Code | 16.1 | 13.6 |
| Minutes for a job on the forge | 12.4 | 8.3 |
| Plans that sent all their steps | 15 of 91 | 743 of 888 |

A later build, an hour before the release, solved 44 of 60: after one look at the picture alone its plans came without the names of the controls. That was repaired, and ten of the jobs were repeated on 0.0.48 itself: all ten solved. The whole 60 were not.

One small open model did these tasks, on pages and programs that we made ourselves: your work will differ. What is still wrong in the office jobs is mostly the model's arithmetic. [What changed](CHANGELOG.md)

## One AI, several screens

An answer of a model takes 15 to 20 seconds, an act on the screen one or two. So one AI can keep several screens busy: in each answer it sends the next step to all of them. `standpoint mcp --batch` does it with one call. A strong model tested small web pages as a customer:

| | One screen | Four screens |
|---|---|---|
| Claude Opus 5.6, pages an hour | 102 | 278 |
| Faults found, of 36 | 36 | 36 |
| Tokens | 100 % | 8 % |

More than four brought nothing more, and a small model gained nothing from a second screen. [How to](docs/BOARD_AGENT.md)

The screens can also be in several machines. Install Standpoint in each and give your client one entry for each. [How to](docs/AGENT_INSTALL.md#one-ai-several-machines)

Three office jobs, a strong model, one trial of each, all results right:

| | Minutes | Tokens read |
|---|---|---|
| One AI, three machines at the same time | 6.9 | 3.9 million |
| One AI, one machine, one job after another | 11.3 | 6.2 million |
| Three AIs, one machine each | 4.8 | 5.4 million |

The windows of all machines come to your desktop. [`extras/standpoint-board`](extras/standpoint-board) puts them side by side, one row for each AI.

## What it does not do

- It does not drive Firefox, Chromium, Windows or macOS. A machine in which nothing can be installed can be worked from outside, through a remote-desktop program such as Remmina, by picture only.
- It does not solve human checks, and it types no password: you do that in the window, once for each named profile.
- It is young. Before a release we repeat 139 recorded tasks on three kinds of machine (128 to 133 of them pass there; they were recorded on another desktop) and install from the published files on ARM and x86_64. Few people have used it yet. [Open issues](https://github.com/oguirado/Standpoint/issues?q=is%3Aissue+is%3Aopen)

## For those who look inside

Python owns the sessions and the MCP side. Rust sends the input to Chrome, to accessible programs and to X11, and checks the effect. [Map of the code and its evidence](MAP.md) · [Operate it](docs/RUNBOOK.md) · [Install from source or signed files](docs/AGENT_INSTALL.md#build-from-source-or-install-from-verified-assets) · [Why Standpoint](docs/WHY.md) · [A computer of its own for an agent](docs/AGENT_INSTALL.md#a-computer-of-its-own-for-an-agent)

Private displays come from `STANDPOINT_DISPLAY_RANGE`, two numbers such as `140-159` within `1` to `32767`; the default is `121-32767`.

## Report a problem

Use the [bug report template](.github/ISSUE_TEMPLATE/bug_report.md), with the version, what your AI sent and what came back. Report vulnerabilities privately: [SECURITY.md](SECURITY.md).

## License

`AGPL-3.0-only`, see [LICENSE](LICENSE). The locked Rust dependencies have permissive terms, including the Unicode terms required by `unicode-ident`. NumPy uses BSD-3-Clause and Pillow HPND or MIT-CMU terms. Their wheels bundle libraries with terms of their own: review the GCC Runtime Library Exception in the NumPy wheel and the FreeType options in the Pillow wheel when you redistribute them. The viewer's labels use Cantarell Regular (SIL Open Font License 1.1).
