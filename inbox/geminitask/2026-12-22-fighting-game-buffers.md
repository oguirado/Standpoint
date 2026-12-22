---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-20261222-p900150-a1
key: fighting-game-buffers
target: wiki
order: P900150
---

## Findings

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| Tekken 8 stores early inputs during recovery or blockstun for 8 frames, giving a 9-frame effective window for frame-perfect links. | "The input buffer is 8 frames long. This gives an effective 9 frame window to input a frame perfect link." | https://wavu.wiki/t/Input_buffer | 2026-12-22 | 8 frames (9 frames effective) | secondary |
| Tekken 8 uses a shorter buffer at round start and prioritizes attack buffering over movement buffering (as of Season 3). | "At round start, the input buffer is 6 frames long. This makes for an effective 7 frame window to start acting as soon as the round begins." / "Attack buffering is prioritized over movement buffering as of Season 3." | https://wavu.wiki/t/Input_buffer | 2026-12-22 | 6 frames (7 frames effective) | secondary |
| In Tekken 8, stance-dependent moves and immediate cancel inputs cannot be fully buffered; the second `f` of a dash attack also cannot be buffered. | "As a general rule, moves that aren't bufferable are those which come out of a stance." / "Moves with one input immediately after the other, e.g. Yoshimitsu's 3~4, usually can't be fully buffered as they're technically a cancel. You can't cancel a move you haven't started yet." | https://wavu.wiki/t/Input_buffer | 2026-12-22 | none | secondary |
| Killer Instinct Season 3 Patch 3.0 unified the input buffer across all characters to 5 frames. | "A 5 frame buffer window is on all characters, rather than just some, so that your next move is easier to time. Normalized pre-jump frames to 4 across the cast." | https://ki.infil.net/patchnotess3.html | 2026-12-22 | 5 frames | primary |
| Street Fighter 6 Battle Change List (202405 Ver.) shifted Jamie's Freeflow Strikes input buffer start period for the third attack later, and suppressed follow-ups when Medium/Heavy Kick are pressed simultaneously on Classic controls. | "Input buffer start period when going to the third attack changed from frame 2 to frame 7." / "While using Classic controls, attack will not be performed after the second attack if Medium or Heavy Kick are pressed at the same time." | https://www.streetfighter.com/6/buckler/battle_change/202405/jamie | 2026-12-22 | frame 2 to frame 7 | primary |
| In Virtua Fighter, pressing guard (`G`) clears the game's memory of a buffered string so the next press starts a new string instead of continuing `PP`. | "simply press G any time you're attacking to \"clear\" the game's memory of your current string" / "the large input buffer in Virtua Fighter will always try to give you your character's unique 2-hit PP string instead." | https://glossary.infil.net/?t=G-Cancel | 2026-12-22 | none | secondary |
| Super Smash Bros. Brawl introduced a 10-frame universal buffer at the end of most animations, with exceptions such as dropping shield during the window. | "there is a window of 10 frames at the end of most moves and animations where the player can buffer any action, including attacks, jumps, and dodges." / "Shield after dropping the input during the 10 frame period." | https://www.ssbwiki.com/Buffer | 2026-12-22 | 10 frames | secondary |
| Super Smash Bros. Ultimate reduced the standard buffer window to 9 frames and added a universal hold buffer that only persists if the input stays held until the 9-frame window starts. | "the buffer window is now 9 frames, down from 10." / "The input can be made as early as desired, but must be held until the beginning of the standard 9 frame buffer window." | https://www.ssbwiki.com/Buffer | 2026-12-22 | 9 frames | secondary |
| Buffered inputs in Super Smash Bros. can fire after the fighter's state or position has changed, turning an intended grounded move into a laggy aerial. | "a player may input a move that does not activate until their fighter is in a different spot, such as a jab near the ledge becoming a neutral aerial if they leave the stage before it can activate." | https://www.ssbwiki.com/Buffer | 2026-12-22 | none | secondary |
| StepMania 5.1-new (`src/Player.cpp`) defines fixed default timing windows in seconds from `TW_W1` (`0.0225f`) to `TW_W5` (`0.180f`), with `TW_Mine` at `0.090f`. | "defaultValueOut = 0.0225f;" / "defaultValueOut = 0.180f;" | https://raw.githubusercontent.com/stepmania/stepmania/5_1-new/src/Player.cpp | 2026-12-22 | 0.0225 s (W1) to 0.180 s (W5); 0.090 s (Mine) | primary |
| In StepMania 5, holding before a mine window failed to trigger a mine when `REQUIRE_STEP_ON_MINES` was false, and `GetMaxStepDistanceSeconds` excluded `TW_Mine` from the future look-ahead window. | "So if REQUIRE_STEP_ON_MINES is set to false (like in an ITG-esque situation) then the player can never be judged for a mine that they press before the window occurs." / "in UpdateJudgedRows the engine would look forward a certain amount of time into the future based on the current music seconds and the maximum judgement window from GetMaxStepDistanceSeconds ." | https://github.com/stepmania/stepmania/issues/1896 | 2026-12-22 | none | primary |
| In osu! stable, clicking a note just before the earliest 50 hit-window registers a miss instead of being buffered or ignored; the developer confirmed this is intended. | "there are 2 stages before an object is clickable, notelock, and then the time just before the 50 hit-window where a click will result in a miss, then the hit-window where you can click the note safely." / "This is intended behaviour." | https://github.com/ppy/osu-stable-issues/issues/386 | 2026-12-22 | none | primary |

## Where sources disagree

- Fighting games queue an early press to execute on the first actionable frame, whereas osu! stable intentionally records an early click just before the 50 hit-window as a miss rather than buffering it (`osu-stable-issues#386`).
- Smash Brawl/4 store tapped inputs during the 10-frame buffer window, whereas Smash Ultimate requires inputs made earlier than its 9-frame window to remain held until that window begins (`ssbwiki.com/Buffer`).
- In `ppy/osu#8099`, a contributor and the maintainer disagreed over whether a proposed notelock rule was stricter or more lenient than osu! stable.
- In `stepmania/stepmania#1896`, fixing `REQUIRE_STEP_ON_MINES` would make mines trigger when held early (harder), the opposite direction of the reported issue that mines felt easier to activate in SM5 than SM3.95.
- Search snippets for Street Fighter 6 disagreed on the global input buffer length (3, 4, or 5 frames); no official Capcom page stating a single global SF6 buffer length was opened.

## Not found

- Official or wiki details on Street Fighter 6 Drive Rush freeze overlapping the wakeup input buffer: `https://srk.shib.live/w/Street_Fighter_6/Version/2.0202` could not be fetched (`URL_FETCH_STATUS_GOOGLE_EXTENDED_OPT_OUT`).
- Primary Smashboards measurement thread cited by SmashWiki for Ultimate's hold buffer: `https://smashboards.com/threads/ultimate-buffering-system.465269/` returned no search results.
- Primary developer talks or engine source code giving exact input-buffer frame counts for Street Fighter V, Guilty Gear Strive, or Celeste (searches returned secondary forums/summaries only, so they were excluded from the table).
