---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-20261225-p930600
key: horde-feel
target: wiki
order: P930600
---

## 1. Evidence table

| Claim | Number and unit | Short proof | URL | Date read | Source |
|---|---|---|---|---|---|
| Game feel answers a hit, jump, or pickup within the opening fraction of a second. | 200 ms | "answers the player in the first 200 milliseconds" | https://mekaigames.com/devlog/game-feel-juice-checklist | 2026-12-25 | secondary |
| Hit stop freezes both attacker and target on contact so the hit reads as heavy; take the longer freeze rather than stacking on multi-hits. | 4 ticks (67 ms) at 60 ticks/s; test range 2 to 8 ticks | "Freeze the world for about 4 ticks at 60 per second" | https://mekaigames.com/devlog/game-feel-juice-checklist | 2026-12-25 | secondary |
| Screen shake that starts large and decays linearly reads as one thump instead of an earthquake. | 6 px fading linearly over 14 ticks (233 ms) | "Start at 6 px and let it fall in a straight line" | https://mekaigames.com/devlog/game-feel-juice-checklist | 2026-12-25 | secondary |
| Solid white hit flash matches the hit-stop freeze so the player sees a held flash frame, though rapid repeats can strobe. | 4 ticks (67 ms) | "The flash paints the target solid white for 4 ticks" | https://mekaigames.com/devlog/game-feel-juice-checklist | 2026-12-25 | secondary |
| A layered hit sound pairs a noise click, a falling low thump, and a delayed ring with slight pitch randomization per play. | 12 ms click; 220 to 70 Hz over 100 ms; 640 Hz ring at +8 ms over 160 ms; pitch 0.94 to 1.06 | "The click is 12 ms of noise." | https://mekaigames.com/devlog/game-feel-juice-checklist | 2026-12-25 | secondary |
| Over-long hit stop breaks combo pacing, and oversized shake or knockback hides the floor or pushes targets off screen. | 14 ticks (233 ms) freeze; 28 px shake; 97 px knockback | "A 14-tick freeze is 233 ms." | https://mekaigames.com/devlog/game-feel-juice-checklist | 2026-12-25 | secondary |
| Musou-style crowd games use little hitstop because freezing on every enemy hit slows overall game speed. | none | "probably because you attack large groups of enemies at once." | https://sourcegaming.info/2015/11/11/thoughts-on-hitstop-sakurais-famitsu-column-vol-490-1/ | 2026-12-25 | secondary |
| Fighting-game hitstop caps maximum freeze frames, keeps hurtboxes static while sprites vibrate, and transitions flinch to hurt animation over multiple frames. | 4 frames transition | "take four frames to smoothly transition from the initial flinch to the hurt animation" | https://sourcegaming.info/2015/11/11/thoughts-on-hitstop-sakurais-famitsu-column-vol-490-1/ | 2026-12-25 | secondary |
| Slow motion drops time scale briefly on major events and eases back; overuse quickly makes it lose impact. | 0.2x scale, 0.6 s hold, 0.3 s recovery (clip example 0.18x) | "Drop time to a fraction for half a second on a big moment" | https://www.manuelsanchezdev.com/blog/game-feel-principles-animated-godot | 2026-12-25 | secondary |
| Full-screen white damage flash fades out just over one tenth of a second. | 0.8 to 0 alpha over 0.12 s (120 ms) | "its alpha tweened from 0.8 to 0 in about 0.12 seconds" | https://www.manuelsanchezdev.com/blog/game-feel-principles-animated-godot | 2026-12-25 | secondary |
| Two-note rising pickup chimes place the higher note quickly and end before the pattern repeats so the first note does not restart. | 83 ms first note; +7 semitones; 260 ms total (333 ms pattern pass) | "the second note arrives at 83 ms, and the recipe ends at 260 ms" | https://www.gamegeniuslab.com/retro-sound-effects/ | 2026-12-25 | secondary |
| Vampire Survivors pairs XP gem chimes, flashing combat effects, and slot-machine chest sequences with rare multi-item jackpots and an epilepsy warning. | 3-item and 5-item chest jackpots | "the game rewards them with a chime every time they pick one up." | https://mechanicsofmagic.com/2024/05/22/critical-play-vampire-survivors/ | 2026-12-25 | secondary |
| A large action-RPG study found both no juice and extreme juice significantly reduced play time, player experience, intrinsic motivation, and performance versus medium and high. | N = 3,018; 4 conditions (None, Medium, High, Extreme) | "both None and Extreme lead to significantly decreased player experience." | https://www.researchgate.net/publication/339467686_The_Effects_of_Juiciness_in_an_Action_RPG | 2026-12-25 | primary |
| Controlled studies in two research games and Quake 3 Arena found visual embellishments raised aesthetic appeal and immersion without improving objective performance. | N = 40 and N = 32; enjoyment M = 6.34 vs 5.03 (p <= .001) | "objective player performance remained unchanged." | https://scispace.com/pdf/juicy-game-design-understanding-the-impact-of-visual-2ifnjz7ar8.pdf | 2026-12-25 | primary |
| Xbox photosensitivity guidelines set luminance and saturated-red flash thresholds to avoid seizures, migraines, and sensory harm. | > 3 flashes/s; >= 20% screen; 10% luminance change; 1 in 4,000 affected | "Flashes occur too frequently (approximately more than three per second)." | https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/118 | 2026-12-25 | primary |
| Xbox motion guidelines advise avoiding or offering toggles and sliders for camera shake, head bob, and motion blur to prevent motion sickness and distraction. | 0% to 100% intensity slider examples | "Avoid the use of camera shake, camera bobbing effects, motion blur" | https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/117 | 2026-12-25 | primary |
| Players turn off Vampire Survivors damage numbers and flashing VFX for readability and frame rate, noting numbers cannot be read late in runs. | sub-20 fps vs 30 fps (player report) | "Pause, settings, turn off damage numbers and flashing vfx." | https://www.reddit.com/r/VampireSurvivors/comments/1io86eh/i_cant_see_and_i_dont_know_what_to_do/ | 2026-12-25 | primary |
| Halls of Torment players reported photosensitivity headaches and nausea from full-screen damage flashes even with enemy flash intensity lowered; a fix shipped in experimental beta. | 2024-09-24 report; 2024-10-09 beta fix | "severe photosensitivity and the flashing is giving me headaches and nausea." | https://steamcommunity.com/app/2218750/discussions/0/4847651959693133057/ | 2026-12-25 | primary |
| Players report Vampire Survivors caps ground XP gems and merges excess XP into a single red gem to reduce lag, producing sudden multi-level bursts when collected. | 400 XP gems cap | "more than 400 Experience Gems on the ground at a time" | https://www.reddit.com/r/VampireSurvivors/comments/yjz6dh/level_up_bursts/ | 2026-12-25 | secondary |
| Bullet-heaven developers cap concurrent SFX, use priority queues, and move routine XP/death sounds out of the 1 to 3 kHz range to avoid white noise and fatigue. | 400 to 700 Hz vs 1 to 3 kHz; 100+ kills/min | "Push your basic gameplay sounds out of the 1k-3k and down into 400-700hz range." | https://www.reddit.com/r/IndieDev/comments/1usr25j/how_do_you_handle_sound_effects_in_a_bullet/ | 2026-12-25 | primary |

## 2. Five most surprising facts

- Too much juice hurt player experience, intrinsic motivation, play time, and objective performance just as badly as having no juice at all (row 13).
- In a single-screen horde game, turning off damage numbers is reported to rescue frame rate from under 20 fps to a stable 30 fps on weaker systems while revealing chests (row 17).
- Lowering an enemy "Damage Flash Intensity" slider still left a full-screen hit flash active when the player took damage, triggering headaches and nausea until a beta fix landed two weeks later (row 18).
- Beyond 400 ground XP gems, excess XP reportedly stops spawning new gems and silently pools into a red gem, turning routine pickups into sudden multi-level bursts (row 19).
- Pushing everyday XP and death sounds down from 1 to 3 kHz into 400 to 700 Hz lets important level-up and danger cues cut through without turning into ear-fatiguing white noise (row 20).

## 3. Where the sources disagree

- Objective performance: the N = 3,018 action-RPG study found medium and high juice improved performance over none and extreme (row 13), whereas the N = 40 / N = 32 visual-embellishment studies found objective performance remained unchanged (row 14).
- Hitstop in crowd games: the 2D melee guide recommends 4 ticks (67 ms) of freeze on contact and says to take the longest freeze on multi-hits (row 2), while the Smash director notes crowd-heavy games avoid hitstop because freezing on each hit slows the whole game down (row 7).
- Flashing feedback: short white flashes on contact (4 ticks / 67 ms, row 4; 120 ms, row 10) are praised for instant legibility, yet rapid repeats and full-screen flashes violate photosensitivity guidance (> 3 flashes/s over >= 20% screen, row 15) and trigger nausea and headaches (row 18).
- Damage numbers: developers treat pop-up feedback as informative, yet late-run Vampire Survivors players call them unreadable clutter that wastes frames and hides chests (row 17).
- Sound presence: pickup chimes and layered hit audio are core to satisfaction (rows 5, 11, 12), yet bullet-heaven developers report silencing routine enemy deaths or pushing them down in frequency to prevent white noise at 100+ kills per minute (row 20).

## 4. What I looked for and did not find

- Exact millisecond or frame timings for Vampire Survivors XP gem pickup chimes, rising pitch steps, magnet pull acceleration, and chest-opening reel durations: not found in any opened page.
- Primary source URL for The Verge interview quoting Vampire Survivors' creator on slot-machine sequences: `site:theverge.com` search returned no results; only the secondary quote in `https://mechanicsofmagic.com/2024/05/22/critical-play-vampire-survivors/` was opened.
- Full-text fetch of `https://eastondev.com/blog/en/posts/dev/20260521-game-feedback-feel/` (blocked as not in search index).
- Exact Vampire Survivors options menu table inside `https://survivorslikes.com/control-modes/controller/` (page opened to the general taxonomy archive without the expanded per-game settings snippet).
