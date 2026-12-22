---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: gt-20261222-1658z
key: answer-before-result
target: wiki
order: P900030
---

## 1. Evidence table

| claim | literal quote | URL | date read | number and unit | source |
| --- | --- | --- | --- | --- | --- |
| Arcade fighting games measured around 2.6 frames average game-engine lag | "Super Street Fighter II X CPS2 / 2.6f average,82% stable" and "Street Fighter III 3rd Strike CPS3 / 2.6f average,94% stable" | https://inputlag.science/engine/results | 2026-12-22 | 2.6 f (82% and 94% stable) | primary |
| PS4 fighting games spanned 1.7 to 8.0 frames average; SFV dropped from 5.5 f to 4.5 f after patch 3.091 | "Street Fighter V [< 3.091] / 5.5f average,38% stable" and "Street Fighter V 3.091 / 4.5f average,77% stable" | https://inputlag.science/engine/results | 2026-12-22 | 1.7 f to 8.0 f; SFV 5.5 f (38% stable) vs 4.5 f (77% stable) | primary |
| Video-interruption hardware measurement requires a circuit interrupting analog video on button press and at least 300 samples | "By experience, a set of 300 points is the minimum for a decent measure. This usually corresponds to 5min of button presses." | https://inputlag.science/engine/methodology | 2026-12-22 | 300 points; 5 min | primary |
| Camera-based tests measure displayed lag (including screen lag) and 240 fps cameras sample only 4x a 60 Hz refresh | "Low-cost high speed camera are 240fps which is only 4x the screen refresh rate" / "This method can only measure the displayed input lag" | https://inputlag.science/engine/methodology | 2026-12-22 | 240 fps; 4x | primary |
| Cheap digital camera frame-counting measured the PS3 system menu at 3/60ths of a second (50 ms) and 60 fps PS3 games at 4/60ths | "This means that the PS3 system menu has a response time of 3/60ths of a second, or 50 ms (milliseconds)" / "Why do all the 60fps games run at 4/60ths?" | https://cowboyprogramming.com/2008/05/30/measuring-responsiveness-in-video-games/ | 2026-12-22 | 3/60 s (50 ms); 4/60 s | primary |
| Measured 30 fps console games ranged from 6/60ths (Genji) up to 7–18/60ths (Heavenly Sword) | "Genji: days of the Blade: 6/60ths" / "Harry Potter: 10-14/60ths Heavenly Sword: 7-18/60ths" | https://cowboyprogramming.com/2008/05/30/measuring-responsiveness-in-video-games/ | 2026-12-22 | 6/60 s to 18/60 s | primary |
| Ground-truth latency is measured with high-speed video of controller-wired LEDs next to the display or a closed-loop photodiode | "You instrument the controller with a device that lights up LEDs whenever a button gets pressed, and record high-speed video of the LEDs next to the display showing the game." | https://www.activision.com/cdn/research/Hogge_Akimitsu_Controller_to_display.pdf | 2026-12-22 | none | primary |
| Software in-engine latency timestamps the input sample and the start of video scan-out with frame indices | "The engine just has to timestamp the input sample and the start of the video scan-out along with frame indices, the correspond the two to get accurate per-frame in-engine latency measurements." | https://www.activision.com/cdn/research/Hogge_Akimitsu_Controller_to_display.pdf | 2026-12-22 | none | primary |
| NVIDIA PC Latency Stats sums I2FS, FS2P, and P2D latencies in software without external hardware (excluding USB SW and display scanout) | "PCL sums the average input-to-frame-start latency, frame-start-to-present latency, and present-to-displayed latency, excluding USB software latency." | https://developer.nvidia.com/blog/understanding-and-measuring-pc-latency/ | 2026-12-22 | none | primary |
| High-speed camera measurement of keypress-to-screen latency is used instead of human perception | "I don't trust this kind of feeling because human perception has been shown to be unreliable in empirical studies, so I carried around a high-speed camera and measured the response latency of devices" | https://danluu.com/input-lag/ | 2026-12-22 | 30 ms (Apple IIe) | primary |
| GGPO hides latency with configurable frame delay plus speculative execution; fighting games tolerate at most 1 frame of added delay | "For this type of game, any frame delay larger than 1 can be noticed by most intermediate players, and expert players may even notice a single frame of delay." | https://raw.githubusercontent.com/pond3r/ggpo/master/doc/DeveloperGuide.md | 2026-12-22 | 1 frame (fighting games); 4 or 5 frames (board/puzzle games) | primary |
| GGPO defers effects/sounds during rollback and warns short visual cues inside a rollback window can be discarded unseen | "Any effects or sounds which are genearted during the rollback need to be deferred until after the rollback is finished." | https://raw.githubusercontent.com/pond3r/ggpo/master/doc/DeveloperGuide.md | 2026-12-22 | 2-frame flash; 3-frame rollback (4 - 1 = 3) | primary |

## 2. What the sources disagree about

- **What counts as "latency":** `inputlag.science` defines engine lag as input to the *beginning* of the reaction frame (before display), Activision's "in-engine latency" spans input query to video scan-out start, NVIDIA PCL sums I2FS + FS2P + P2D (excluding USB software and display scanout), and camera/photodiode tests measure end-to-end displayed pixels.
- **Measurement instrument:** `inputlag.science` argues low-cost 240 fps cameras are too coarse and include monitor lag (preferring analog video interruption with 300+ samples); Activision, Dan Luu, and Mick West all endorse camera frame-counting (or LED + photodiode) as ground truth.
- **Acceptable added delay vs. real titles:** GGPO advises keeping added delay at or below 1 frame for fighting games, while measured offline PS4 fighting games already carry 1.7 f to 8.0 f of base engine lag.
- **Speculative output:** GGPO executes predicted frames immediately to answer local input without waiting, whereas it explicitly warns that visual effects (such as a 2-frame flash) generated during speculative rollback frames must be deferred or risk being erased unseen.

## 3. What I looked for and did not find

- Exact numeric value of GGPO's internal prediction frame limit in `https://raw.githubusercontent.com/pond3r/ggpo/master/doc/DeveloperGuide.md` — mentions `"reached its internal prediction limit"` but does not give the integer frame cap.
- Server-rendered percentage stability value (`38%`) on `https://inputlag.science/engine/results/sfv-ps4` — the 5,392-byte HTML shell contains `5.5` but not `38%` (the `5.5f average,38% stable` summary was read from `https://inputlag.science/engine/results` instead).
- Camera frame rate (`fps`) or fighting-game measurements in `https://danluu.com/input-lag/` — neither keyword appeared in the downloaded page text.
