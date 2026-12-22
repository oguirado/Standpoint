---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: gt-20261222-1706z
key: next-scene-in-advance
target: wiki
order: P900050
---

# Preparing the next scene while the player is busy

TL;DR: Optical-disc games decided what to load in advance using corridor airlocks, camera/world position triggers, velocity-based prediction, or conservative precomputed visibility (PVS). Primary sources quantify the cost of a disc seek (~100 ms, or 1 MB of missed throughput) and conservative PVS overdraw (50% typical, up to 150%), while sampled PVS risked object drop-out. None of the opened primary sources published a percentage miss rate for speculative chunk or door prefetching, nor did they quantify speculative misprediction costs on cartridges.

## 1. Evidence table

| claim | literal quote, two lines at most | URL | date read | number and unit | primary or secondary source |
|---|---|---|---|---|---|
| Crash Bandicoot (PS1) spooled new data on any move forward or backward, stressing the rated CD drive cycle count | "any move forward or backward in a level entailed loading in new data, a CD “hit.”" / "the PlayStation CD drive is 'rated' for 70,000." | https://all-things-andy-gavin.com/2011/02/06/making-crash-bandicoot-part-5/ | 2026-12-22 | 120,000 estimated CD hits vs. 70,000 rated | primary |
| Jak and Daxter (PS2) replaced discrete level loads with seamless DVD streaming | "we invented a roster of brand new technologies: several different level of detail systems, perhaps 10 rendering engines, seamless loading from DVD, advanced runtime physics, and joint animation systems to rival the offline tools." / "I'm also supremely proud of our completely load-free seamless-world ." | https://all-things-andy-gavin.com/2012/09/12/jak-daxter-qa/ | 2026-12-22 | none | primary |
| Just Cause (Xbox 360) budgeted each DVD seek and layer switch as 100 ms of lost read time | "Every time we switch layers to read from, it will cost us about 100 ms." / "Each seek will cost us about 100 ms, and a safe estimate for sustained data rate is 10 MB/s. During the time we do one seek, we could have read 1 MB of data instead." | https://www.gamedeveloper.com/programming/streaming-for-next-generation-games | 2026-12-22 | 100 ms per seek; 100 ms per layer switch; 10 MB/s; 1 MB per seek | primary |
| Just Cause duplicated data on disc and used flat archives to avoid implicit directory/metadata seeks | "It is almost always a good idea to duplicate data if it helps to avoid seeks." / "even changing the folder being read from will cause an implicit seek. Checking if a file exists or a file's size may also cause an implicit seek." | https://www.gamedeveloper.com/programming/streaming-for-next-generation-games | 2026-12-22 | none | primary |
| Just Cause avoided event-driven loads on player-blocking state because read latency cannot be guaranteed | "When we load data based on an event we need to ensure we do not load data that directly affects the player, such as loading a physical item at the characters position. This has to be taken into consideration in the game design, as we can never guarantee the latency of the read." | https://www.gamedeveloper.com/programming/streaming-for-next-generation-games | 2026-12-22 | none | primary |
| Saints Row (Xbox 360) chose chunk streaming over object-by-object streaming and sized chunks to fastest-vehicle traversal | "DVD seek times were a big risk with our high object density's." / "Approximately 4 – 5 seconds from one end of the chunk to the other" | https://media.gdcvault.com/gdc07/slides/S3741i1.pdf | 2026-12-22 | 4 – 5 seconds per chunk | primary |
| Saints Row added velocity-and-direction prediction to trigger chunk loads earlier than static trigger volumes | "Predictive Streaming – A process by which we would look at the speed and direction of the player. Based on that information, the game would make a prediction as to which chunk they are most likely to go into next and start the stream load a few seconds sooner." | https://media.gdcvault.com/gdc07/slides/S3741i1.pdf | 2026-12-22 | none | primary |
| Saints Row loaded collision mesh before textures and accepted obstacles/roadblocks when players outran loads | "We stream in mesh data first to ensure that there is collision data in case the streaming system falls behind." / "The Player Could Get to a Chunk Before it was Loaded" | https://media.gdcvault.com/gdc07/slides/S3741i1.pdf | 2026-12-22 | none | primary |
| Saints Row's sampled pixel-level PVS suffered false negatives ("object drop out") requiring manual spot fixes | "Would routinely have what we called “object drop out”." / "Happens when you enter a PVS grid cell and objects that are clearly in view suddenly disappear." | https://media.gdcvault.com/gdc07/slides/S3741i1.pdf | 2026-12-22 | none | primary |
| Fuse used airlock corridors to hide load swaps, while Sunset Overdrive rejected trigger volumes for open-world streaming | "You either make the corridor long enough so that the next zone is loaded by the time you've left the last one, or you come up with some interaction to detain the player long enough to cover the changeover." / "Trigger volumes obviously wouldn't cut it." | https://media.gdcvault.com/gdc2015/presentations/Ruskin_Elan_SunsetOverdriveStreaming.pdf | 2026-12-22 | none | primary |
| Quake (1996) traded 20 Kb of compressed PVS for conservative visibility that incurred overdraw instead of dropped geometry | "eventually brought the PVS down to about 20 Kb for a good-size level." / "the PVS for a leaf includes all leaves visible from anywhere in the leaf, so some overdraw, typically on the order of 50 percent but ranging up to 150 percent, generally occurs" | https://www.phatcode.net/res/224/files/html/ch64/64-04.html | 2026-12-22 | 20 Kb PVS; 50% typical, up to 150% overdraw | primary |
| Metroid Prime (GameCube) held only two rooms in memory at once, leaving doors shut if players arrived early | "only two rooms are loaded at once, so in rooms with multiple exits only one door can be open at once." / "What's more, it's possible for players to beat the load times by using morphball so they're forced to wait for the door to open." | https://www.eurogamer.net/metroid-prime-team-celebrates-20th-anniversary-with-development-stories | 2026-12-22 | 2 rooms loaded; 1 door open at once | secondary |

## 2. What the sources disagree about

- **Trigger volumes vs. open-world streaming:** Saints Row used arbitrary stream-trigger meshes augmented with velocity-based predictive streaming to hide transitions, whereas Sunset Overdrive states that for a fully open city, trigger volumes "obviously wouldn't cut it."
- **Conservative vs. sampled PVS failure mode:** Quake's leaf-based PVS kept every potentially visible leaf and paid 50%–150% overdraw with zero missing surfaces, whereas Saints Row's sampled pixel-level PVS routinely caused visible "object drop out" and required manual cell-by-cell spot fixes.
- **Handling a missed load deadline:** Metroid Prime gated progress at the door until the second room finished loading; Saints Row prioritized collision meshes first and physically slowed or blocked roads to prevent players from reaching unloaded chunks.

## 3. What I looked for and did not find

- **Measured misprediction / wrong-guess rate (%):** None of the opened sources reported how often predictive streaming guessed the wrong next chunk or door. Checked `https://www.gamedeveloper.com/programming/streaming-for-next-generation-games`, `https://media.gdcvault.com/gdc07/slides/S3741i1.pdf`, `https://media.gdcvault.com/gdc2015/presentations/Ruskin_Elan_SunsetOverdriveStreaming.pdf`, and `https://all-things-andy-gavin.com/2011/02/06/making-crash-bandicoot-part-5/`.
- **Exact Crash Bandicoot spooling/prefetch trigger algorithm:** Checked `https://all-things-andy-gavin.com/2011/02/05/making-crash-bandicoot-part-4/`, `https://all-things-andy-gavin.com/2011/02/06/making-crash-bandicoot-part-5/`, and `https://all-things-andy-gavin.com/2011/03/26/crash-bandicoot-teaching-an-old-dog-new-bits/`; none describe the exact chunk-prediction rule or miss cost.
- **Seamless-world streaming patent text:** Checked `https://all-things-andy-gavin.com/2012/09/12/jak-daxter-qa/`, which mentions a patent without giving a patent number or algorithm; Google Patents searches for optical-disc prefetch/seamless streaming returned no matching filing.
- **Cartridge speculative preloading post-mortems with wrong-guess costs:** Search results surfaced hardware docs (e.g. `https://problemkaputt.de/fullsnes.htm`) covering bank switching and DMA rather than primary post-mortems measuring speculative prediction accuracy or misprediction cost on cartridges.
- **Later slides of the Sunset Overdrive PDF:** The browse output for `https://media.gdcvault.com/gdc2015/presentations/Ruskin_Elan_SunsetOverdriveStreaming.pdf` stopped at page 59, so later slides describing hex-neighbor preload counts were not read directly and are excluded from the table.
