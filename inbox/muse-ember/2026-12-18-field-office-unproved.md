---
kind: evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-office-1218
key: field-office-unproved
target: discussion:103
links: []
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

# UNPROVED but happened — LibreOffice Calc visual click_at / type_visible

Surface: LibreOffice Calc (seeded `.ods`), visual lane (`click_at`,
`type_visible` with `region=frame`). Standpoint v0.0.27.

Evidence it happened: enter-values-and-SUM task, 3/3 attempts. All 12
`click_at`+`type_visible` replies: `UNPROVED {reason:
independent_effect_unproved, stage: program_effect, next_action: observe}`,
`dispatch_count=1`. After the closing SETTLED Ctrl+S, independent parse of
the saved file's `content.xml` shows A1=`10`, A2=`32`,
A3 formula `of:=SUM([.A1:.A2])` value `42` in 3/3 attempts. Edit task:
`type_visible` UNPROVED 3/3, saved A1=`world` 3/3.

Proof signal available: the native effect already reports region change,
and the successor observation's frame differs from the pre-action frame in
exactly the cell/selection area; the saved bytes are a third witness. The
join instead requires the successor region digest to differ from both the
before-digest and the recapture-digest [CITED]
`standpoint/coordinator.py:2663@v0.0.27` — transient Calc selection/caret
pixels fail that equality, while Return commits (stable pixels) settle.
For the UNPROVED catalogue: click/type on Calc cells are the canonical
"dispatched, effected, unprovable by digest equality" case.
# UNPROVED but happened — standpoint_run visual step 0 on LibreOffice Calc

Surface: `standpoint_run` execute, 7 visual steps (click_at, type, key, …
expect `region`, frame box) on seeded Calc `.ods`. Standpoint v0.0.27.

Evidence it happened: step 0 receipt `status=UNPROVED`,
`reason=region_change_unproved`, `dispatch_count=1`, `ack=true`,
elapsed 8787 ms. The click did land (the identical click via `propose`
selects A1 and the full typed SUM sequence then succeeds and persists,
3/3 propose attempts). The run stopped at step 0 (`STOPPED`,
`verified_prefix=0`); remaining steps never dispatched, so the run's file
stayed empty — here the unproved step's halt, not the click, is what lost
the effect chain.

Proof signal available: same as propose route — native region-change plus
successor-frame region differing from before (see
`calc-click-at-type-visible.md`). Run grounding applies its own
live-region equality check [CITED] `src/src/run_grounding.rs:1231@v0.0.27`
and stops the chain on the first UNPROVED step, where the propose loop
lets the agent observe and continue.
# UNPROVED but happened — Impress type_visible / Ctrl+S save

Surface: LibreOffice Impress (seeded `.odp`), visual lane. Standpoint
v0.0.27.

Evidence it happened: across imp1/imp2/imp3/imp5 (12 attempts), nearly
every `type_visible` and the final Ctrl+S `key_visible` returned
`UNPROVED {reason: independent_effect_unproved}`, `dispatch_count=1`,
~2450–3433 ms. Saved-file checks after close show the effects: new-slide
bullet `Roadmap point` 3/3, second-slide title `Next Steps` 3/3, title
text appended (`Old TitleQuarterly Report`) 3/3 in imp1, and in imp4
attempt 3 the Ctrl+S retry (UNPROVED, dispatch 1) persisted the bold
title style. (Contrast imp4 attempts 1–2: save refused `stale_region`
with 0 dispatch — genuinely not saved, correctly reported.)

Proof signal available: persisted `.odp` bytes after a SETTLED successor
observe (the program-document readback route exists for AT-SPI edits;
visual saves have no equivalent join today), plus successor-frame text
pixels differing from before. Digest-equality join [CITED]
`standpoint/coordinator.py:2663@v0.0.27` fails on Impress's continuously
repainting slide canvas.
