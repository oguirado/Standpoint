---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-20261225-p941600
key: battles-worth-watching
target: wiki
order: P941600
---

# Battles worth watching: primary-source notes

Facts from opened official developer blogs, patch notes, FAQs, academic papers, and community wikis (used only when official pages lacked the detail). No video was watched; the source column states whether each row is primary (developer/author/paper) or secondary (wiki).

## 1. Evidence table

| claim | number and unit, or "none" | short proof | URL | date read | primary or secondary source |
| --- | --- | --- | --- | --- | --- |
| StarCraft II Patch 2.0.10 added two far-zoom observer camera levels (`Z`, `Shift + Z`) and disabled mouse-wheel zoom while active so observers do not accidentally leave the wide shot. | 2 zoom levels | "Two new zoom levels have been added to the observer camera" | https://liquipedia.net/starcraft2/Patch_2.0.10 | 2026-12-25 | secondary (Liquipedia wiki mirror of Blizzard patch notes) |
| StarCraft II Color Blind Mode replaces green/red placement textures with an `X` and darkens minimap terrain so units stand out more clearly. | none | "Minimap terrain is darkened to provide more visual contrast between units and terrain." | https://liquipedia.net/starcraft2/Patch_2.0.10 | 2026-12-25 | secondary (Liquipedia wiki mirror of Blizzard patch notes) |
| WCS GameHeart turned Stronger Team Colors from texture swaps into an official shader-based intensity slider in gameplay options. | none | "you can actually tell it how intense you want the colors" | https://tl.net/blogs/467658-gameheart-project-update-8-wcs-gameheart | 2026-12-25 | primary (GameHeart author dev blog) |
| WCS GameHeart deliberately limited team-colored spell effects to three critical abilities (Scanner Sweep, Time Warp, EMP) to prevent fights turning into solid color blobs. | 3 abilities | "Hopefully the reduction will make the game feel less like just a giant blob" | https://tl.net/blogs/467658-gameheart-project-update-8-wcs-gameheart | 2026-12-25 | primary (GameHeart author dev blog) |
| WCS 2.0 observer UI rotates parts of the HUD on a timer so spectators get full stats without cluttering the screen all at once. | 5 seconds | "cycles through some information on the interface every 5 seconds." | https://tl.net/blogs/467658-gameheart-project-update-8-wcs-gameheart | 2026-12-25 | primary (GameHeart author dev blog) |
| WCS 2.0 observer UI places all panels at the bottom edge for 16:9 and 16:10 broadcasts because top-edge space is judged more valuable. | 16:9 / 16:10 | "the screen real estate at the top of the screen is much more valuable" | https://tl.net/blogs/467658-gameheart-project-update-8-wcs-gameheart | 2026-12-25 | primary (GameHeart author dev blog) |
| StarCraft II replays allow 15-second backward jumps (`B`) and up to 8x fast-forward playback speed. | 15 s rewind; 8x speed | "Faster x8 (Speed) will help. You may also press B" | https://liquipedia.net/starcraft2/Replay_Features | 2026-12-25 | secondary (Liquipedia wiki) |
| StarCraft II replays let observers toggle player vs team unit colors (`Alt + F`), hide the UI (`Ctrl + W`), and lock the camera onto one unit (`Ctrl + F`). | none | "toggle between player unit colors and team unit colors" | https://liquipedia.net/starcraft2/Replay_Features | 2026-12-25 | secondary (Liquipedia wiki) |
| Totally Accurate Battle Simulator caps unit count per side on consoles for performance optimization. | 30 units/side (Xbox/PS); 20 (Switch) | "30 units per side for Xbox and PlayStation." | https://landfall.se/tabs-faq | 2026-12-25 | primary (Landfall official FAQ) |
| TABS gives spectators manual battle-time controls: hold slow motion (`LMB`), toggle super slow motion (`G`), freeze time (`T`), and hide victory/defeat bars (`F`). | 3 time modes | "Slow motion: LMB Toggle super slow motion: G Toggle freeze time: T" | https://landfall.se/tabs-faq | 2026-12-25 | primary (Landfall official FAQ) |
| TABS uses two team colors (red and blue) and scales hitpoints quadratically with unit size (`Base HP × Size²`). | 2 colors; HP × Size² | "Hitpoints scale quadratically with size, following the formula:" | https://totally-accurate-battle-simulator.fandom.com/wiki/Units | 2026-12-25 | secondary (TABS community wiki) |
| TABS communicates damage and death on individual units via eyes (`> <` damaged, `X` dead) and allows 1 to 23 randomized eyes per unit. | 1–23 eyes | "Units also get X's on their eyes (M M) when they are dead" | https://totally-accurate-battle-simulator.fandom.com/wiki/Units | 2026-12-25 | secondary (TABS community wiki) |
| Mechabellum Update 2.0.0.5 added three savable custom camera views alongside the default view, and changed white loading backgrounds to gray. | 3 custom views (+1 default) | "Players can now save up to 3 custom camera views." | https://store.steampowered.com/news/app/669330/view/707786527706453003 | 2026-12-25 | primary (Game River official patch notes) |
| Mechabellum enables spectator delay by default for both automatch and tournament matches. | none | "Both automatch and tournaments have spectator delay enabled by default." | https://store.steampowered.com/news/app/669330/view/3719456529721745095 | 2026-12-25 | primary (Game River official patch notes) |
| Super Auto Pets added customizable battle speed-up, audio controls, and a Versus timer that scales up across turns. | 60 s to 120 s timer | "Versus mode timer starts at 60 seconds and increases gradually up to 120 seconds." | https://store.steampowered.com/news/app/1714040/view/4435477595732606905 | 2026-12-25 | primary (Team Wood Games official patch notes) |
| Super Auto Pets altered its Random Roll entrance animation after photosensitive players reported discomfort from rapid flickering. | none | "Players with photosensitive eyes reported a great discomfort because of the quick flickering." | https://store.steampowered.com/news/app/1714040 | 2026-12-25 | primary (Team Wood Games official patch notes) |
| Total War: Three Kingdoms uses around 3,000 crowd/walla lines and deliberately toned down UI weapon hits to contrast calm scenes with hectic battles. | ~3,000 lines | "We have around 3000 lines of Walla (background vocalizations)" | https://www.gamedeveloper.com/audio/behind-the-audio-of-i-total-war-three-kingdoms-i- | 2026-12-25 | primary (Creative Assembly audio designers) |
| Total War Saga: TROY recorded 30+ staff for crowd vocals and made 6,000–7,000 melee impact sounds, adding brass/steel because real bronze sounded dull. | 30+ staff; 6,000–7,000 impacts | "Approximately 6,000 to 7,000 new impact sounds had to be created" | https://www.totalwar.com/news/the-audio-of-the-aegean-swords-shields-and-seas-in-a-total-war-saga-troy | 2026-12-25 | primary (Creative Assembly Sofia audio lead) |
| Cheung & Huang (CHI 2011) studied StarCraft spectators and concluded controlling how and when information is revealed matters more than maximizing displayed data. | 100+ stories; 9 personas | "rather than presenting as much information to the spectator as possible" | https://jeffhuang.com/papers/StarcraftSpectator_CHI11.pdf | 2026-12-25 | primary (peer-reviewed CHI 2011 paper) |
| Bulygin et al. (2020) analyzed TI7 Dota 2 Twitch chat and found inactivity triggers boredom-related memes while in-game events trigger burst reactions. | 3M+ messages; ~180k viewers; 7 s windows | "lack of action on screen leads to viewers frustration" | https://arxiv.org/pdf/1801.02862 | 2026-12-25 | primary (arXiv empirical study) |

## 2. Five most surprising facts

1. Team-coloring *every* spell effect made StarCraft II fights harder to read, so WCS GameHeart trimmed team colors down to just three abilities (Scanner Sweep, Time Warp, EMP) (row 4).
2. Authentic bronze swords sounded too dull on recordings, so Creative Assembly blended brass and steel to make Total War Saga: TROY melee impacts readable and exciting (row 18).
3. In TABS, unit hitpoints grow quadratically with visual scale (`Base HP × Size²`), tying visual figure size directly to combat survivability (row 11).
4. StarCraft II's official WCS 2.0 spectator UI rotates stats every 5 seconds specifically to avoid filling the screen with every number simultaneously (row 5).
5. Even in a tiny-roster 2D auto-battler like Super Auto Pets, rapid entrance-animation flickering caused discomfort severe enough that developers patched it for photosensitive viewers (row 16).

## 3. What the sources disagree about

- **How much information to show at once:** replay overlays expose resources, income, spending, units lost, production, and APM on demand (row 8), whereas WCS GameHeart cycles UI panels every 5 seconds (row 5) and Cheung & Huang argue stakeholders should withhold and reveal information selectively (row 19).
- **Color saturation vs restraint:** Stronger Team Colors pushes unit faction colors toward high intensity via a slider (row 3), while team-colored effects were intentionally reduced to three spells to stop fights from looking like a solid color blob (row 4).
- **Realism vs readability in audio:** Total War's audio team sought authentic field recordings and native-language crowd lines (row 17), yet deliberately abandoned strict bronze realism in TROY when real recordings lacked punch (row 18).
- **Manual vs automated camera/time control:** TABS gives the watcher direct time and free-camera controls (`LMB`, `G`, `T`, `F`) (row 10), while broadcast StarCraft II locks zoomed-out camera steps against accidental mouse-wheel changes (row 1).

## 4. What I looked for and did not find

- **Exact numeric camera height / pitch / FOV limits** for Total War, Mechabellum, and StarCraft II zoomed-out observer modes (`https://liquipedia.net/starcraft2/Patch_2.0.10`, `https://store.steampowered.com/news/app/669330/view/707786527706453003`).
- **Exact numeric time-scale factors** for TABS slow motion and super slow motion (e.g., whether `G` is `0.1x` or `0.2x`); Landfall's FAQ lists only the hotkeys (`https://landfall.se/tabs-faq`).
- **Exact numeric battle speed multipliers** (e.g., `1x`/`2x`/`3x`) in Super Auto Pets official patch notes or wiki; the Steam news hub confirms customizable speed-up and fast-forward bug fixes without giving multiplier numbers (`https://store.steampowered.com/news/app/1714040/view/4435477595732606905`, `https://store.steampowered.com/news/app/1714040/view/535482242423588579`).
- **Official "last kill" slow-motion or automatic camera director rules** in Total War, Mechabellum, or TABS developer docs, and **hard numeric caps on simultaneous VFX/particles or audio channels** per frame in opened developer pages (`https://www.gamedeveloper.com/audio/behind-the-audio-of-i-total-war-three-kingdoms-i-`, `https://www.totalwar.com/news/the-audio-of-the-aegean-swords-shields-and-seas-in-a-total-war-saga-troy`).
