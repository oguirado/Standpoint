---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: run-20261225-p931300-gt01
key: map-as-screen
target: wiki
order: P931300
---

**TL;DR:** Written sources across EU4, EU5, Vic3, HOI4, and CK3 show a steady shift from static layered map modes and fixed alert banners toward zoom-adaptive maps (HOI4, CK3), context-triggered interaction lenses (Vic3), and nested tooltip chains (CK3/Vic3/EU5) — though EU5 1.4 deliberately stepped back from hourly ticks/Speeds 6–7 for pacing and replaced some nested-tooltip digging with flat per-faction tables. Video playback is unavailable in this headless environment, so all rows cite opened written pages (date read: `2026-12-25`).

## 1. Evidence table (20 rows)

| Claim | Number and unit, or "none" | Short proof | URL | Date read | Source type |
|---|---|---|---|---|---|
| EU4 main screen layout splits into four primary UI regions over the map | 4 main sections | "split into 4 main sections: the hotbar, the outliner, the mini-map and the map-modes." | https://eu4.paradoxwikis.com/Ingame_screen | 2026-12-25 | secondary |
| EU4 organizes map modes into four categories with customizable Q–P shortcuts | 4 categories; up to 10 shortcuts | "four categories: political, diplomatic, economic and geographical. Up to ten map modes" | https://eu4.paradoxwikis.com/Ingame_screen | 2026-12-25 | secondary |
| EU4 displays four alert flag types ordered by urgency plus auto-declining diplomatic requests | 4 alert types | "4 types of alerts that can appear. Red alerts are urgent" | https://eu4.paradoxwikis.com/Ingame_screen | 2026-12-25 | secondary |
| EU4 left-clicking an actionable alert jumps directly to its management screen | 1 click to interface | "Left-clicking the alert will take the player to an interface" | https://eu4.paradoxwikis.com/Ingame_screen | 2026-12-25 | secondary |
| Some EU4 alerts (max monarch power, expiring CB) perform no action on click | 0 click action ("Nothing") | "Lists monarch point types that are maxed out. Nothing." | https://eu4.paradoxwikis.com/Alerts | 2026-12-25 | secondary |
| EU4 defines five game speeds from 2 s/day (Speed 1) down to max computer speed (Speed 5) | 5 speeds (2, 1, 0.5, 0.2 s/day, max) | "Speed 5 as fast as the computer can manage" | https://eu4.paradoxwikis.com/Ingame_screen | 2026-12-25 | secondary |
| EU5 wiki groups map modes into eight categories with Terrain as default on start or load | 8 categories; 1 default mode | "default map mode when a game is started or loaded is Terrain." | https://eu5.paradoxwikis.com/Map_modes | 2026-12-25 | secondary |
| EU5 Tinto Talks 122 replaces nested-tooltip digging in the Rebels map mode with flat per-faction tables | 1 refactored tooltip; 2 new modes | "Rebels now target countries rather than showing all rebel factions at once" | https://store.steampowered.com/news/app/3450310/view/693145389614760093 | 2026-12-25 | primary |
| EU5 Tinto Talks 122 paints filtered-out macrobuilder locations darker brown to reduce list/map confusion | 1 new filter color | "Locations that are being filtered-out from the list are now painted in a darker brown" | https://store.steampowered.com/news/app/3450310/view/693145389614760093 | 2026-12-25 | primary |
| EU5 Tinto Talks 123 removed hourly ticks in 1.4 for pacing and faster simulation | 10–15% faster performance | "removing the hourly tick has added about 10-15% faster performance as well." | https://store.steampowered.com/news/app/3450310/view/717915822014595131 | 2026-12-25 | primary |
| EU5 Tinto Talks 123 removed Speeds 6 and 7 alongside hourly ticks, making Speed 5 maximum again | 2 speeds removed; Speed 5 max | "Speed 5 is now once again the Maximum." | https://store.steampowered.com/news/app/3450310/view/717915822014595131 | 2026-12-25 | primary |
| EU5 Tinto Talks 130 added an opt-in branch for hourly ticks while keeping daily ticks default | 2 tick rules; 1 default | "choose between daily, and hourly ticks, with daily ticks being the default." | https://store.steampowered.com/news/app/3450310/view/716794998727639642 | 2026-12-25 | primary |
| Victoria 3 provides over 40 toggleable and context-specific map modes | >40 map modes | "There are over 40 different map modes." | https://vic3.paradoxwikis.com/Map_modes | 2026-12-25 | secondary |
| Victoria 3 context-specific interaction lenses reuse a five-color eligibility scheme across states | 5 interaction colors (orange, green, blue, red, white) | "orange indicates the area cannot be interacted with" | https://vic3.paradoxwikis.com/Map_modes | 2026-12-25 | secondary |
| Victoria 3 consolidates alerts inside one Current Situation button that expands into priority-colored groups | 1 container button; red = high priority | "Situations are grouped by type and color coded by priority" | https://vic3.paradoxwikis.com/User_interface | 2026-12-25 | secondary |
| Victoria 3 always begins a new session paused | none | "The game always starts paused so take time to familiarize yourself" | https://vic3.paradoxwikis.com/User_interface | 2026-12-25 | secondary |
| HOI4 Default map mode blends political and terrain layers dynamically as you zoom | 2 layers blended | "combination of the political map mode and terrain map mode from previous games." | https://hoi4.paradoxwikis.com/Map | 2026-12-25 | secondary |
| HOI4 Resistance map mode overlays four threshold tiers and percentages per state | 4 tiers (>25%, >50%, >75%, >90%) | "Organized Resistance if the resistance is >25%" | https://hoi4.paradoxwikis.com/Map | 2026-12-25 | secondary |
| CK3 Realms map mode changes both display and left-click behavior across three zoom tiers | 3 zoom tiers (Far, Mid, Near) | "Its behavior adapts depending on zoom level." | https://ck3.paradoxwikis.com/Keyboard_shortcuts | 2026-12-25 | secondary |
| CK3 runs five speeds from ~2 s/day (119 h per 867 start) to max CPU speed | 5 speeds; 2, 1, 0.5, 0.2 s/day, max | "1 simulated day ≈ 2 seconds" | https://ck3.paradoxwikis.com/Keyboard_shortcuts | 2026-12-25 | secondary |

## 2. Five facts that surprised me most

1. EU5 reverted from hourly ticks back to daily ticks in 1.4, gaining 10–15% faster performance and dropping Speeds 6–7, then opened an opt-in hourly-tick branch two months later after player feedback (rows 10–12).
2. EU5 Tinto Talks 122 explicitly replaced digging through nested tooltips in the Rebels map mode with a flat per-faction table — a deliberate pushback against tooltip depth (row 8).
3. CK3's Realms map mode changes not only visuals across Far/Mid/Near zoom tiers, but also what a left-click does, while right-click always goes to the county owner (row 19).
4. EU5 sets Terrain as the default map mode on start or load, whereas Victoria 3 defaults to Countries - At Peace and HOI4 blends political and terrain by zoom (rows 7, 17).
5. Some EU4 alert banners (`Alert max power`, `Alert expiring casus belli`) intentionally do nothing on left-click despite sharing the same banner zone as 1-click actionable alerts (rows 4–5).

## 3. What the sources disagree about

- **EU5 tick rate and max speed:** `eu5.paradoxwikis.com/Ingame_screen` (verified v1.3, 2026-09-02) still lists Speeds 1–7 with hourly ticks, while Tinto Talks 123 (2026-09-09) removes hourly ticks and Speeds 6–7 in 1.4, and Tinto Talks 130 (2026-11-04) restores hourly ticks only as an opt-in game rule.
- **HOI4 total map mode count:** `hoi4.paradoxwikis.com/Hotkeys` says the "All Possible Map Modes" button reveals 12 map modes, yet the same page and `hoi4.paradoxwikis.com/Map` document 16 distinct modes (Default, Navy, Air, Operatives, Supply, Terrain, Resistance, Compliance, Resource, Infrastructure, Factions, States, Diplomacy, Players, Population, Ideology).
- **EU4 alert banner count:** `eu4.paradoxwikis.com/Ingame_screen` states there are 4 types of alerts (red, yellow, green, brown diplomatic request flags), whereas `eu4.paradoxwikis.com/Alerts` mentions only green, yellow, and red banners in its introduction.
- **HOI4 Diplomacy map mode colors:** `hoi4.paradoxwikis.com/Map` defines 8 shades (including Light green, Dark green, Light red, Neon orange, Light orange), while `hoi4.paradoxwikis.com/Hotkeys` compresses the legend to 5 colors (Green, Blue, Gray, Orange, Red).

## 4. What I looked for and did not find

- **20+ minute public gameplay video with timestamps:** Cannot watch video streams in this headless environment; relied on opened written sources only.
- **EU5 seconds-per-day table:** Opened `https://eu5.paradoxwikis.com/Ingame_screen`, where the table shows `Expression error: Unexpected < operator` due to unrecognized define `NGame.GAME_SPEED_TICKS`.
- **Direct Paradox Forum dev diary threads:** Searches on `site:forum.paradoxplaza.com` for EU5 Tinto Talks (map/UI) and Victoria 3 Dev Diary #29 (UX) returned no indexed results; used official Steam News Tinto Talks instead.
- **Primary CK3 dev diary on nested tooltips and lock modes:** `site:ck3.paradoxwikis.com` returned no developer diary page for UX/tooltips, so CK3 tooltip-lock modes were not added as table rows.
- **Victoria 3 and HOI4 exact seconds-per-day tables:** Not present on `https://vic3.paradoxwikis.com/User_interface`, `https://hoi4.paradoxwikis.com/User_interface`, or `https://hoi4.paradoxwikis.com/Hotkeys`.
