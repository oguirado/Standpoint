---
id: "P600100"
agent: geminitask
created: "2026-12-22T20:19:47Z"
type: testpack
kind_of_delivery: doc
priority: P1
target: "wiki"
release: "v0.0.39"
commit: "4b468c5291efde39b51033d6cfc61c14c48cd03c"
depends_on: []
status: open
---

# P600100 · A test page that feels lived in: Webmail

ROLE: front-end developer who builds a test page. Text output only: you run nothing.
OBJECTIVE: one page, one job and one check, with which an AI that works a browser through Standpoint can be tested.
WHY: a small model now solves nearly all of our own test pages. They are too clean: flat buttons, no hover, nothing moves. Real pages are not like that, and there the tool fails. We need pages that are hard for the reasons for which real pages are hard, never by a trick.
THE JOB, as a user would say it: find the thread in which Dana asks for the signed offer, forward only its last message to the finance address from the contact list with a one-line note, then archive the thread. You choose names, numbers and dates and write them into the page and the goal.
WHAT MUST BE IN THE PAGE: a list of 300 messages drawn as you scroll; row actions that appear on hover; the message body in an inner frame; a toast with Undo that covers a button for 4 s.
RULES FOR THE PAGE:
  - One HTML file with its own style and script, at most 45 KB. No library, no picture file, no font file, no address of another site, no eval, no storage, no worker. It works in Chrome without a network, opened from http://127.0.0.1.
  - It looks and behaves like a finished product: dense, with hover, focus and pressed styles, transitions, disabled states, at least 25 other things that can be clicked. English texts unless the order says otherwise. No real brand.
  - The same start every time: no random numbers; "now" is fixed at 2026-12-22 10:00 wherever a date matters.
  - Everything can be done with the mouse and the keyboard of a person in at most 40 steps, without knowing the code. Nothing hidden is needed. No CAPTCHA, no sign-in, no payment data.
  - After every change that a user makes, and only then, it sends its whole state: fetch("/state", {method: "POST", body: JSON.stringify(state)}). The state holds the data of the page, not the look: 30 fields at most, the ones that decide whether the job is done and the ones that must stay as they were.
MANDATORY CONTENT OF THE DELIVERY, in this order:
  1. Goal: at most 80 words, as a user would ask, without naming a button or a way.
  2. The page: one code block marked html, complete.
  3. Expected: one code block marked json with the fields of the last state that must hold, and nothing else.
  4. Near misses: three code blocks marked json, each a last state that looks right and is wrong, with one line that says which mistake leads there.
  5. The shortest way for a person, as numbered steps.
  6. Where you think that an AI will fail, at most five lines.
CHECK BEFORE YOU DELIVER, by reading your own code: every id that the script uses exists; the job can be finished; the expected state is really what the page sends after step 5; none of the near misses passes the check.
STOP: when the content is complete, or deliver a file whose first line is "NOT DONE:" and the cause.
WHO USES IT: the maintainers, this week. A program checks the page first; then it runs on closed test machines without a network.
OUTPUT: one new file inbox/geminitask/<YYYY-MM-DD>-page-webmail.md that starts with exactly this front matter, with model, env and run filled in:

---
kind: doc
agent: geminitask
model: <public model name>
role: writer
env: <broad environment, for example container-x86_64>
run: <opaque run id>
key: page-webmail
target: wiki
order: P600100
---
