---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: gt-20261222-1703z
key: predict-before-hardware
target: wiki
order: P900040
---

# Predicting console engine performance before final hardware (P900040)

## 1. Sources and quotes

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| GameCube API-level PC emulator ran early builds slowly, and developers doubted emulator optimizations would transfer to retail hardware. | "In six weeks, we had a pseudo-GameCube version of our title running, albeit at 5fps." / "We applied some optimizations to get the game running up to a slightly less painful 10fps, but there was always a nagging suspicion that time spent optimizing with emulator wouldn't result in anything useful on the real hardware." | https://www.gamedeveloper.com/game-platforms/classic-postmortem-taking-a-whirl-tour-on-the-nintendo-gamecube | 2026-12-22 | 5 fps, 10 fps, 6 weeks | primary |
| GameCube devkits shipped with double retail RAM, so the team capped devkits at retail memory size to catch overflows early. | "while we waited for devkits (programmer version of GameCube hardware that contains twice the usual memory and loads data from the developer's PC instead of disc)" / "We configured all of the devkits to use only 24MB, so the programmers would know immediately if any level didn't fit." | https://www.gamedeveloper.com/game-platforms/classic-postmortem-taking-a-whirl-tour-on-the-nintendo-gamecube | 2026-12-22 | twice usual memory; 24 MB | primary |
| Moving from the GameCube PC emulator and Visual C++ to real hardware and ProDG surfaced subtle differences beyond endianness. | "Aside from the endian issue, there were a number of subtle differences between the emulator and actual hardware that had to be resolved, including differences between the Visual C++ and ProDG compilers." | https://www.gamedeveloper.com/game-platforms/classic-postmortem-taking-a-whirl-tour-on-the-nintendo-gamecube | 2026-12-22 | none | primary |
| Prototyping an early PS3 launch title on PC produced performance assumptions that did not match final PS3 hardware. | "Some of the lessons we learned were if you prototype on a PC and expect the same sort of performance from the final hardware, you're crazy. It wasn't that the PC was more or less powerful, it was just different." | https://gameinformer.com/games/resistance_3/b/ps3/archive/2010/10/25/interview-ted-price-talks-resistance-3-juggling-genres-and-going-multiplatform | 2026-12-22 | none | primary |
| Before real-level budgets existed on PS3, a studio built a frame-by-frame camera fly-through that ignored memory and frame-rate limits. | "We built our test city using the Resistance engine, stitched together a frame by frame camera fly through, and added audio effects to simulate the experience of being in Metropolis." / "We were pleased with the outcome, but we knew that this was a guess at best and revealed more about our hopes for the game without the memory, frame rate, and game design constraints of a real level." | https://www.gamedeveloper.com/business/postmortem-insomniac-s-i-ratchet-clank-future-tools-of-destruction-i- | 2026-12-22 | none | primary |
| For Crash Bandicoot on PS1, developers ran the game and offline tools on far larger SGI workstations rather than typical PCs. | "In fact the game itself even ran on the SGI (with terrible keyboard control)." / "our 250mhz 64 bit SGIs with 256 or 512 megs of RAM opened up totally different computational possibilities." | https://all-things-andy-gavin.com/2011/02/04/making-crash-bandicoot-part-3/ | 2026-12-22 | 250 MHz; 256 or 512 MB RAM | primary |
| Crash Bandicoot enforced a hard visible-polygon budget computed offline on SGI workstations so occlusion had no runtime cost. | "As long as you could never SEE more than a set number of polygons (800 for Crash 1, 1300 for Crash 2 or 3) from any given position we could have perfect occlusion and sort, with no runtime cost." | https://all-things-andy-gavin.com/2011/02/04/making-crash-bandicoot-part-3/ | 2026-12-22 | 800 polygons (Crash 1); 1300 polygons (Crash 2 or 3) | primary |
| Exceeding the PS1 polygon draw limit caused hitching, so artists balanced levels against overnight hardware builds. | "We were up against the polygon draw limit at every twist and turn in the game. We wanted to have as much distance and detail visible as possible, but the minute we went over that limit the game started getting “hitchy.”" | https://all-things-andy-gavin.com/2011/02/04/making-crash-bandicoot-part-3/ | 2026-12-22 | none | primary |
| At E3 2005, PS3 developers held different hardware variants with different performance, and game clips were pre-recorded video. | "It varies between developers, because we've got different variants of the hardware with different performance characteristics." / "none of it was real-time because it was all running off video." | https://www.eurogamer.net/i-philharrisonps3-may2005 | 2026-12-22 | none | primary |
| Sony declined to state what percentage of final PS3 performance early demos achieved, citing hardware variants and engine limits. | "There's no concept of the perfect game engine that uses everything. So it's hard to say." / "as you get closer and closer, you're using more and more like the final silicon, which will be more and more like the final clock speed." | https://www.eurogamer.net/i-philharrisonps3-may2005 | 2026-12-22 | none | primary |
| Contemporary E3 2005 press hands-on reported an Xbox 360 demo running on an alpha kit described as 30% of final power. | "this is running on an alpha kit with 30% the power of the final hardware." | https://games.kikizo.com/news/200506/067.asp | 2026-12-22 | 30% | secondary |
| An archival overview states early Xbox 360 alpha kits preceded final hardware and were considerably weaker than retail units. | "The first development kits for the 360 available were created before the final Xbox retail hardware had been finalised as as such it has a few differences and is considerably weaker than what became the retail unit." | https://www.retroreversing.com/microsoft-xbox-360-development-kit | 2026-12-22 | none | secondary |

## 2. What the sources disagree about

- **Value of PC stand-ins:** The GameCube *Whirl Tour* postmortem treats starting on a PC API emulator (5–10 fps) as a net win, while Insomniac's CEO says expecting PC prototype performance to match final PS3 hardware means "you're crazy."
- **Meaning of "% of final hardware":** Kikizo's E3 2005 report gives a flat figure ("30% the power of the final hardware") for the Xbox 360 alpha kit, whereas Sony's Europe executive refuses to quote a percentage for PS3 prototypes.
- **Reliability of "to spec" pre-launch videos:** Sony's executive says E3 2005 PS3 video clips were "done to PS3 spec," while Insomniac's postmortem calls its own PS3 city fly-through "a guess at best" without real memory or frame-rate limits.
- **Direction of stand-in bias:** The GameCube PC emulator and Xbox 360 alpha kits were slower than final retail units, whereas Naughty Dog's Crash Bandicoot pipeline ran on 250 MHz / 256–512 MB SGI workstations far larger than the PS1.

## 3. What I looked for and did not find

- **Quantified error margins (predicted vs. final cycle counts or frame times) from console devkit manuals or GDC postmortems:** searched `google:search` with `"cycle budget" OR "memory map" "console" "before" "hardware" postmortem developer`, `"PlayStation 2" "cycle" OR "frame" "budget" "VU" OR "Emotion Engine" postmortem OR GDC`, `"Rogue Squadron" "GameCube" "devkit" OR "Dolphin" "final hardware" performance interview` (0 results), and `"console" "devkit" "more RAM" OR "twice the memory" "retail" postmortem` (0 results).
- **Digital Foundry's Xbox 360 alpha-kit vs. retail analysis:** tried `https://www.gamesindustry.biz/digitalfoundry-in-theory-mapping-the-next-gen-xbox` (fetch returned `URL_FETCH_STATUS_NOT_IN_SEARCH_INDEX`).
- **PlayStation 2 "fooled by the specs" quote in full:** opened `https://www.designroom.site/shadow-of-the-colossus-oral-history/`, but the fetched text truncated before that section.
- **TimeSplitters (PS2 launch title) devkit/performance section:** opened `https://www.gamedeveloper.com/design/time-to-split-the-life-and-death-of-the-free-radicals`, but the fetched text truncated before PS2 hardware work.
- **Uncharted: Golden Abyss (PS Vita) Hardware Prototyping section:** opened `https://www.gamedeveloper.com/design/postmortem-sony-bend-studio-s-i-uncharted-golden-abyss-i-`, but the fetched text truncated after Section 2 ("Outsourcing").
- **RetroReversing Alpha 2 dual-core 2 GHz vs. retail 3-core 3.2 GHz details:** opened `https://www.retroreversing.com/microsoft-xbox-360-development-kit`, but the fetched text truncated before the Alpha 2 specification section.
