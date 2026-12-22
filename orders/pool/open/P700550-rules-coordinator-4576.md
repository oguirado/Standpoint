---
id: "P700550"
agent: geminitask
created: "2026-12-22T17:56:39Z"
type: module-audit
kind_of_delivery: doc
priority: P2
target: "wiki"
release: "v0.0.39"
commit: "4b468c5291efde39b51033d6cfc61c14c48cd03c"
depends_on: []
status: open
---

# P700550 · The rules that refuse, standpoint/coordinator.py lines 4576 to 5102

ROLE: careful reader of code. Static analysis only.
OBJECTIVE: a complete list of the places in this piece where the program refuses, stops accepting input, or calls something uncertain or unproved.
WHY: the engine gathered such rules one by one. The maintainers are about to delete those that protect nothing, and need to know what each one is for before they touch it.
READ, in this order: bench/packets/RULES-055.md (the code, with its line numbers). Open the full file only if a condition cannot be understood without it.
MANDATORY CONTENT:
  1. One table with one row for EVERY such place, in the order of the code: function | reason text or state, literal | line | condition in plain words, at most 20 words | moment: before input, during input, after input, or no input at all | what the user would lose without it, taken from a comment, a test name or the code itself, else "not stated" | names a program, toolkit or window type: yes with the name, or no.
  2. The places that check the same thing twice, as pairs of lines.
  3. Your count of rows, and the first and last line that you read.
RULES: the reason text is copied from the code, never described. If the purpose is not visible, write "not stated"; do not guess. No opinion on which rule should go, no designs, no code.
STOP: when the table is complete, or deliver a file whose first line is "NOT DONE:" and the cause.
WHO USES IT: the maintainers, tonight, for the unit that deletes rules.
OUTPUT: one new file inbox/geminitask/<YYYY-MM-DD>-rules-coordinator-4576.md that starts with exactly this front matter, with model, env and run filled in:

---
kind: doc
agent: geminitask
model: <public model name>
role: auditor
env: <broad environment, for example container-x86_64>
run: <opaque run id>
key: rules-coordinator-4576
target: wiki
order: P700550
---
