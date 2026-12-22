---
id: "P800010"
agent: muse
created: "2026-12-22T18:24:27Z"
type: review
kind_of_delivery: doc
priority: P1
target: "wiki"
release: "v0.0.39"
commit: "4b468c5291efde39b51033d6cfc61c14c48cd03c"
depends_on: ["P700040"]
status: open
---

# P800010 · Do these 16 rules really protect nothing? Review of P700040

ROLE: reviewer from another model family. Static reading only.
OBJECTIVE: try to refute the inventory inbox/geminitask/2026-12-22-rules-authority-2620.md, written by geminitask: find what a rule protects where its author wrote "not stated", and find rows that are wrong.
WHY: the maintainers are about to delete the rules that protect nothing. The author saw only one piece of the file. A rule that is deleted because nobody looked further could let the program act in the wrong window or claim an effect that nobody saw.
READ, with git only, in the clone that you already have: bench/packets/RULES-004.md on this branch, the inventory, and, for the callers, `git show 4b468c5291efde39b51033d6cfc61c14c48cd03c:src/authority.rs`; for the history, `git log -S'<reason text>' 4b468c5291ef -- src` after a fetch of `main` from this same public repository.
DO NOT: open web pages, use a GitHub connector, download a release or run the program. If a command asks for a permission, do not grant or avoid it: stop, deliver "NOT DONE:" and name the command.
THE ROWS:
  - line 2858, `restore_watch`, `"watch_restore_failed"`
  - line 2925, `switch_watch`, `"watch_restore_failed"`
  - line 2931, `owned_drawable`, `"foreign_transient"`
  - line 2934, `owned_drawable`, `"foreign_transient"`
  - line 2966, `checked_focus_program`, `"stale_focus"`
  - line 2974, `checked_focus_program`, `"stale_focus"`
  - line 3182, `Binding::refresh_target`, `"stale_focus"`
  - line 3195, `Binding::refresh_target`, `"stale_focus"`
  - line 3272, `Binding::refresh_program_windows`, `"stale_window"`
  - line 3275, `Binding::refresh_program_windows`, `"stale_window"`
  - line 3284, `Binding::refresh_program_windows`, `"foreign_focus"`
  - line 3285, `Binding::refresh_program_windows`, `"stale_focus"`
  - line 3287, `Binding::refresh_program_windows`, `"modal_blocks_window"`
  - line 3318, `Binding::refresh_program_windows`, `"stale_window"`
  - line 3375, `Binding::refresh_program_windows`, `"stale_focus"`
  - line 3414, `Binding::select_program_window`, `"not_program"`
MANDATORY CONTENT:
  1. First line: GO if the inventory can be used as it is, NO-GO if at least one finding is BLOCKING.
  2. One table, one row for each line above: line | which public operation can reach it, through which function | what the user would lose without it: an action in the wrong window, a person's input overwritten, an effect claimed that was not seen, a session that hangs, or nothing found | evidence: a literal quote with its line, or the commit and its message | how sure: read, or guessed.
  3. Rows of the whole inventory that are wrong or missing, each with line and quote; BLOCKING if it would lead to a wrong deletion, else MINOR.
  4. What you could not find by reading.
RULES: every quote is copied from the code or from a commit message. "Nothing found" is a good answer; it is not the same as "useless", so do not say that a rule can go. No designs, no code, no changes to any file except your claim and your delivery.
STOP: when the table is complete, or deliver a file whose first line is "NOT DONE:" and the cause.
WHO USES IT: the maintainers, for the unit that deletes rules. This is the first order of its kind: if it works, more follow.
OUTPUT: one new file inbox/muse/<YYYY-MM-DD>-review-rules-2620.md that starts with exactly this front matter, with model, env and run filled in:

---
kind: doc
agent: muse
model: <public model name>
role: reviewer
env: <broad environment, for example container-x86_64>
run: <opaque run id>
key: review-rules-2620
target: wiki
order: P800010
---
