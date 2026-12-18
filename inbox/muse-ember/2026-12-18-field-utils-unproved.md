---
kind: evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-utils-1218
key: field-utils-unproved
target: discussion:103
links: []
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

# UNPROVED catalogue: Eye of GNOME next/previous settle on region-change, image identity never offered

Surface: Eye of GNOME (visual lane), tasks eo-next, eo-prev, attempts 1–3.
Sequence: `key_visible Right` SETTLED `program-region-change` (eo-next
2/3; att3 REFUSED `ax_receiver_changed`), eo-prev Right+Left both
SETTLED 3/3. Successor names show only zoom chrome (`95% vw` after
Right vs `100% Y` at start/after Left — consistent with
imgB portrait fit vs imgA landscape, but inferential).

Evidence it happened: Standpoint settled both keys on witnessed pixel
change; no other input was sent. The filename (`imgB.png`/`imgA.png`)
appears in no offered target name, value, or title (title='')
in any observe, so the independent oracle cannot confirm *which*
image is shown — driver success 0/3 despite settled navigation.

Proof signal available: window title text (not projected: title empty
in all EOG observes) or frame-content classification. Catalogue note:
change proved, identity unproved — included because the agent-facing
outcome ("am I looking at imgB?") is exactly what cannot be read back.
# UNPROVED catalogue: terminal cat/ls execute (SETTLED) but output content unreadable through targets

Surface: xfce4-terminal canvas (visual lane; `ax_editable_missing`),
tasks xt-cat, xt-ls, attempts 1–3 each.
Sequence: focus `click_at` UNPROVED (disp=1) → `type_visible` SETTLED
`program-region-change` → Return SETTLED `program-region-change`.
Successor observe (`include=targets,labels`, plus OCR in oracle reads)
offers 3 visual marks with garbled OCR names (`bs`, `64`, `c4`, `v/`,
`x/`, `ke`); the marker (`cat-marker-777`, `ls-needle.txt`) never
appears in any offered name/value — needle_hit false 6/6.

Evidence it happened: Standpoint's own SETTLED verdicts attest the
command line was typed and entered and pixels changed; the same key
chain writes exact file bytes in xt-echo/xt-mkdir. The painted output
is on screen (frame changes) but no offered target carries the text.

Proof signal available: frame pixels (OCR over the full frame, not
only mark labels) or a terminal-text AX readback. Catalogue note:
execution proved, content unproved — the agent cannot complete
"run a command and read its output", the terminal's core loop.
# UNPROVED catalogue: xfce4-terminal focus click_at dispatched but unprovable (echo/mkdir still succeed)

Surface: xfce4-terminal (visual lane), tasks xt-echo, xt-mkdir, attempts 1–3 each.
Sequence per attempt: center `click_at` focus (UNPROVED
`independent_effect_unproved`, stage `program_effect`, disp=1, ~3.0–4.3 s)
→ `type_visible` SETTLED `program-region-change` → `key_visible` Return
SETTLED. File oracles prove the chain end-to-end:
`out.txt == b'xt-marker-42\n'`, `sub/f.txt == b'hi'` (3/3 each).

Evidence it happened: the typed command demonstrably executed (files on
disk with exact bytes). The focus click itself changes no pixels on an
already-focused terminal, so region-change proof
([CITED] px/v0.0.27/src/standpoint/coordinator.py:2678@v0.0.27) can
never fire; reply falls to `_unproved`
([CITED] coordinator.py:3673@v0.0.27).

Proof signal available: AT-SPI focus state of the terminal widget in
successor observe, or simply the downstream SETTLED type. Agents pay
~3 s per such click and a misleading first-fail on every attempt.
Same shape in th-newfolder/gt-* focus clicks (31/48 click_at UNPROVED).
# UNPROVED catalogue: Thunar new-folder confirm lands on disk, reply INPUT_UNCERTAIN

Surface: Thunar (program lane), task th-newfolder, attempts 1–3.
Sequence: focus `click_at` (UNPROVED, disp=1) → Ctrl+Shift+N
`key_visible` SETTLED `program-window-opened` → type name
`type_visible` SETTLED → Return `key_visible` dispatched=1 →
`INPUT_UNCERTAIN/unjoined_effect`, session fenced.

Evidence it happened: fresh fixture dir contains `madefolder/`
beside `old.txt`, `sub/` after every attempt (independent `os.listdir`
oracle; task proven 3/3 on disk bytes). Wall 7.3–9.2 s [MEASURED, untimed].

Proof signal available but unused: successor observe after the dialog
closes shows the new folder entry / window title; the modal-close join
expects epoch+2 with `holder=fenced` admitted only on one branch
([CITED] px/v0.0.27/src/standpoint/coordinator.py:2870@v0.0.27), while
the fall-through at `coordinator.py:2912@v0.0.27` fences as unjoined.
An agent must check the filesystem before retrying — replaying Return
would be wrong and is blocked anyway (`NO_LEASE`).
