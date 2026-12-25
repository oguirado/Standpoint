---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: geminitask-p930100-20261225
key: horde-crowds
target: wiki
order: P930100
---

**TL;DR**
- Across these five games, smooth crowds come from capping active counts or bursts (100 in Brotato, 300 periodic in Vampire Survivors), simplifying pathfinding and collision (Burst Flow Field and custom 2D KD-tree in Deep Rock Galactic: Survivor), and moving hot loops out of high-level scripts (C++ and threads in Halls of Torment).
- Vampire Survivors kept Phaser dynamic body push-physics even after porting to Unity in v1.6.0, and online co-op syncs enemy positions at 1 Hz over a 60 Hz local simulation.
- Deep Rock Galactic: Survivor documents the largest measured rewrites: peak navigation CPU down 60%, peak physics time down 70%, and memory down 52% (2.35 GB to 1.12 GB).
- Megabonk's public technical details on enemy caps, avoidance, and culling were mostly unavailable in opened primary sources beyond Unity, a v1.0.17 opacity slider for rendering cost, and a wiki-assumed 600% spawn-rate cap.

## 1. Evidence Table

| claim | number and unit | short proof | URL | date read | source type |
|---|---|---|---|---|---|
| Vampire Survivors deprecated its old Phaser engine and moved all main branches to Unity in v1.6.0 (Aug 17, 2023) | v1.6.0 | "Deprecated old engine, it won't be updated anymore." | https://steamcommunity.com/app/1794680/eventcomments/3810661398179858692?snr=1_2108_9__2107 | 2026-12-25 | primary |
| Vampire Survivors kept Phaser dynamic physics bodies for enemies after moving to Unity | none | "They're still treated as Phaser dynamic physics bodies" | https://coherence.io/blog/tradecraft/vampire-survivors-online-coop-case-study | 2026-12-25 | primary |
| Vampire Survivors enemies avoid overlapping by colliding and pushing each other around | none | "Enemies push each other around when they collide" | https://coherence.io/blog/tradecraft/vampire-survivors-online-coop-case-study | 2026-12-25 | primary |
| Vampire Survivors online co-op runs locally at 60 Hz, syncs enemy positions at 1 Hz, and splits 400 enemies evenly across 4 players (100 owned per client) | 60 Hz; 1 Hz; 400 enemies | "Enemy positions are synced at 1Hz (once per second)." | https://coherence.io/blog/tradecraft/vampire-survivors-online-coop-case-study | 2026-12-25 | primary |
| Vampire Survivors halts periodic enemy spawning at 300 alive; bosses and map events bypass the cap | 300 enemies | "When 300 or more enemies are alive the game will not spawn more" | https://vampire-survivors.fandom.com/wiki/Enemies | 2026-12-25 | secondary |
| Vampire Survivors regular enemies can despawn when far off-screen, while bosses never despawn and teleport back to the screen | none | "Bosses do not despawn when the player moves away from them" | https://vampire-survivors.fandom.com/wiki/Enemies | 2026-12-25 | secondary |
| Vampire Survivors v1.16.100 reworked framework features for CPU, memory, and damage-number performance; v1.16.111 fixed late-game frame drops | v1.16.100; v1.16.111 | "Reworked several main framework features to improve CPU and memory usage" | https://steamcommunity.com/app/1794680/allnews/ | 2026-12-25 | primary |
| Brotato is built in Godot by Blobfish Games (later transferred to Evil Empire) | none | "Engine Godot" | https://en.wikipedia.org/wiki/Brotato | 2026-12-25 | secondary |
| Brotato caps enemies on screen at 100 per wave; "More Enemies" items raise spawn batch size, not the 100 cap | 100 enemies | "Waves have a maximum of 100 enemies that can be on screen" | https://brotato.wiki.spellsandguns.com/Enemies | 2026-12-25 | secondary |
| Brotato handles overflow past 100 by killing a random non-Elite/Boss enemy without loot (except Pacifist: 0.65 Materials), still triggering on-death items | 0.65 Materials | "a random non-Elite/Boss enemy on the map dies without dropping loot." | https://brotato.wiki.spellsandguns.com/Enemies | 2026-12-25 | secondary |
| Halls of Torment is built in open-source Godot using pre-rendered isometric 2D sprites | none | "Old school pre rendered artstyle" | https://godotengine.org/showcase/halls-of-torment/ | 2026-12-25 | primary |
| Halls of Torment hit a performance wall with thousands of moving sprites and rewrote heavy parts in C++ with separate threads | none | "moving the most calculation heavy parts of our game to C++" | https://fullcleared.com/features/inside-halls-of-torment-an-interview-with-chasing-carrots/ | 2026-12-25 | primary |
| Halls of Torment sizes hitboxes in the player's favor | none | "hit boxes are sized in the player's favor." | https://fullcleared.com/features/inside-halls-of-torment-an-interview-with-chasing-carrots/ | 2026-12-25 | primary |
| Halls of Torment patch 2026-10-29 capped unbounded bonus projectiles (Bloodcrystal Splinters / Blood Lightning) to fix exponential late-game slowdowns | 2026-10-29 | "could pile up without limit and heavily slow down the game." | https://store.steampowered.com/news/app/2218750/view/675136064593068865 | 2026-12-25 | primary |
| Deep Rock Galactic: Survivor runs on Unity 2022.3 with URP and targets steady 60 FPS on Android with hundreds of onscreen enemies | Unity 2022.3; 60 FPS | "Unity 2022.3 with the Universal Render Pipeline (URP)" | https://unity.com/resources/deep-rock-galactic-survivor-mobile-port-case-study | 2026-12-25 | primary |
| Deep Rock Galactic: Survivor replaced single-threaded NavMesh pathfinding with a custom Burst-compiled Flow Field on worker threads, cutting peak navigation CPU cost by 60% | 60% reduction | "replaced with a custom Burst-compiled Flow Field pathfinding solution" | https://unity.com/resources/deep-rock-galactic-survivor-mobile-port-case-study | 2026-12-25 | primary |
| Deep Rock Galactic: Survivor built a custom 2D spatial partitioning / KD-tree collision system and reordered checks (range before line of sight), cutting peak physics time by 70% | 70% reduction | "custom 2D spatial partitioning and collision detection system" | https://unity.com/resources/deep-rock-galactic-survivor-mobile-port-case-study | 2026-12-25 | primary |
| Deep Rock Galactic: Survivor converted VFX Graph effects to Shuriken, decimated environment meshes ~50%, and removed decal layers, cutting memory 52% | 52%; 2.35 GB to 1.12 GB | "VFX Graph effects were converted to Shuriken" | https://unity.com/resources/deep-rock-galactic-survivor-mobile-port-case-study | 2026-12-25 | primary |
| Megabonk is a 3D Vampire Survivors-like built in Unity (released Sep 18, 2025) | none | "Engine Unity" | https://en.wikipedia.org/wiki/Megabonk | 2026-12-25 | secondary |
| Megabonk v1.0.17 added a projectile/particle opacity slider after noting many large transparent projectiles slow rendering | v1.0.17 | "a lot of transparent projectiles is a bit harder for your PC to render" | https://store.steampowered.com/news/app/3405340/view/820342992929818450 | 2026-12-25 | primary |

## 2. Five Most Surprising Facts

1. Even after porting from Phaser to Unity, Vampire Survivors kept Phaser's dynamic physics body model so enemies still push each other the same way (row 2, row 3).
2. Vampire Survivors online co-op tolerates enough desync to send enemy position updates at only 1 Hz while simulating locally at 60 Hz (row 4).
3. In Brotato, exceeding the 100-enemy cap kills a random non-Elite/Boss enemy without dropping loot, yet still triggers on-death items (row 10).
4. Unity's own Physics team studied the custom KD-tree collision work built for Deep Rock Galactic: Survivor's Android port to inform improvements to Unity's native physics engine (row 17; same Unity case study page).
5. In Megabonk, large transparent late-game projectiles are explicitly called out by the developer as a rendering cost where setting opacity to 0 gives best FPS (row 20).

## 3. What the Sources Disagree About

- Vampire Survivors' move from Phaser to Unity: the v1.6.0 Steam patch notes simply say the old engine was deprecated, while the coherence.io engineering case study notes that much underlying logic (including Phaser dynamic physics bodies) stayed rooted in Phaser's architecture inside Unity.
- Megabonk's enemy spawn-rate cap: the Megabonk Fandom wiki states it is assumed to max out around 600%, and no opened primary source confirmed a hard alive-enemy count cap.
- Brotato's "More Enemies" items: the item label suggests higher total crowds, whereas the Brotato wiki clarifies they only increase batch spawn size while the total cap remains fixed at 100.

## 4. What I Looked For and Did Not Find

- **Vampire Survivors official wiki enemy page** — could not open (access blocked / opted out); fell back to the Fandom wiki for the 300-enemy cap and despawn/teleport rules: `https://vampire.survivors.wiki/w/Enemies`
- **Megabonk hard alive-enemy cap, off-screen behavior, avoidance mechanism, and drawing/animation rewrite** — checked the Difficulty wiki (`https://megabonk.fandom.com/wiki/Difficulty`), Wikipedia (`https://en.wikipedia.org/wiki/Megabonk`), and v1.0.17 Steam patch notes (`https://store.steampowered.com/news/app/3405340/view/820342992929818450`), none of which state a hard alive-enemy cap, off-screen despawn rule, or separation algorithm.
- **Brotato off-screen behavior, enemy-to-enemy avoidance, hit detection details, draw method, and any rewrite** — not covered in the opened Brotato wiki pages (`https://brotato.wiki.spellsandguns.com/Enemies`, `https://brotato.wiki.spellsandguns.com/More_Enemies`) or Wikipedia (`https://en.wikipedia.org/wiki/Brotato`).
- **Halls of Torment exact enemy cap, off-screen behavior, and enemy-to-enemy avoidance** — the GodotFest talk page (`https://godotfest.com/talks/a-peek-under-the-hood-technical-learnings-from-halls-of-torment/`) only links an embedded video without a text transcript, and neither the FullCleared interview (`https://fullcleared.com/features/inside-halls-of-torment-an-interview-with-chasing-carrots/`) nor the Godot showcase (`https://godotengine.org/showcase/halls-of-torment/`) gives a numeric enemy cap.
- **Deep Rock Galactic: Survivor exact enemy cap, off-screen enemy behavior, and how enemies separate from each other** — not stated in the Unity Android port case study (`https://unity.com/resources/deep-rock-galactic-survivor-mobile-port-case-study`).
