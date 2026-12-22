---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: geminitask-20261222-p900070-01
key: seeing-time-without-tools
target: wiki
order: P900070
---

**TL;DR:** On small machines without profilers, programmers measured frame time by flipping visible border/background registers (`$d020`, `$DFF180`), reading hardware timers (8253 Zen timer), and toggling GPIO pins captured on a logic analyzer. These methods exposed where execution fell on the frame, not always what caused delay: they misled programmers via overlapping raster regions, 8-bit raster counter wraparound, DMA/DRAM refresh stealing cycles, prefetch-queue context effects, non-cycle-exact emulation, and debugger/print timing distortion.

## Evidence table

| claim | literal quote, two lines at most | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| C64 border color (`$d020`) visualizes a subroutine's raster time | "By setting the border color to a different color before the subroutine is called and resetting it after the subroutine has returned, we get an immediate visual repressentation of that subroutine's rastertime." | https://trident64.github.io/overlapping-irq-handlers/ | 2026-12-22 | 63 cycles per rasterline, 312 rasterlines per frame, 19656 cycles per frame | primary |
| Border-color tracing showed the glitch came from overlap, not total CPU time | "The problem is not the time it takes: there are plenty of cycles to do a proper scrolling on the C64. The problem is that the computation occurs during the scrolling itself." | https://c64.ch/programming/OCATutorial/pdf/partII-round11.pdf | 2026-12-22 | 312 raster lines, 63 CPU cycles per line | secondary |
| Polling `$D012` alone can trigger on the wrong line due to 8-bit wraparound | "$D012 only holds the low 8 bits of the raster line, and a PAL C64 has 312 lines (0 to 311)." / "Lines 0 to 55 and lines 256 to 311 share the same $D012 values: line 300 reads as 44, just like line 44." | https://c64.ch/programming/OCATutorial/pdf/partII-round11.pdf | 2026-12-22 | 312 lines (0 to 311) | secondary |
| Amiga CPU background-color (`$DFF180`) writes shift across frames due to DMA cycle stealing | "Yeah, cycles used by code isn't integer divisible by cycles available in one frame." / "Only cycle-exact mode emulates DMA stealing cycles from CPU." | https://www.markwrobel.dk/post/amiga-machine-code-part1-hint/ | 2026-12-22 | 7.14 Mhz | secondary |
| SNES frame clock budget varies with DRAM refresh, HDMA, and short/long scanlines | "The CPU pauses for 40 master clocks in the middle of each scanline for DRAM refresh, leaving 1324 active clocks per line." / "The total clocks per frame is dependent on many factors: Some scanlines are slightly short or long." | https://snes.nesdev.org/wiki/Timing | 2026-12-22 | 40 master clocks, 1324 active clocks per line, 357,368 master clocks (NTSC) | secondary |
| PC 8253 Zen timer disables interrupts so IRQ service time is not misattributed | "Were interrupts not disabled by ZTimerOn, keyboard, mouse, timer, and other interrupts could occur during the timing interval, and the time required to service those interrupts would incorrectly and erratically appear to be part of the execution time of the code being measured." | https://www.phatcode.net/res/224/files/html/ch03/03-03.html | 2026-12-22 | 838.1 ns per count, 54.925 ms overflow | primary |
| Hardware timer count resolution overstates real measurement accuracy | "The 8253 counts once every 838 ns, giving us a count resolution of about 1µs, although factors such as the prefetch queue (as discussed below), dynamic RAM refresh, and internal timing variations in the 8253 make it perhaps more accurate to describe the Zen timer as measuring code performance with an accuracy of better than 10µs." | https://www.phatcode.net/res/224/files/html/ch03/03-05.html | 2026-12-22 | 838 ns count, better than 10µs accuracy, 100 µs interval recommended | primary |
| Repeating one instruction yields conflicting "true" timings from prefetch-queue state | "Going by Listing 4.5, we would conclude that the “true” execution time of SHR is 8.64 cycles." / "According to these results, the “true” execution time of SHR would seem to be 2 cycles, quite a change from the conclusion we drew from Listing 4.5." | https://www.phatcode.net/res/224/files/html/ch04/04-04.html | 2026-12-22 | 8.64 cycles vs 2 cycles | primary |
| Invisible DRAM refresh DMA steals bus cycles unpredictably on PC | "For at least 4 out of every 72 cycles, the original PC's bus is given over to DRAM refresh and is not available to the 8088, as shown in Figure 4.5." / "Consequently, DRAM refresh can slow code performance anywhere from 0 percent to 5.56 percent" | https://www.phatcode.net/res/224/files/html/ch04/04-06.html | 2026-12-22 | 4 out of every 72 cycles, 0 percent to 5.56 percent | primary |
| GPIO toggles with a logic analyzer avoid heavy debugger polling overhead | "Historically, profiling was done by toggling GPIOs when specific parts of the code execute. A logic analyzer could then be used to measure the time between different GPIO toggles." / "Using GDB and OpenOCD introduces huge overhead, which means that we are limited to a datapoint every 50ms." | https://interrupt.memfault.com/blog/profiling-firmware-on-cortex-m/ | 2026-12-22 | 50ms per datapoint, 10 million clock cycles | primary |
| Logic analyzers hide marginal signal issues; print/breakpoint debug shifts timing | "A logic analyzer cannot tell you whether a signal margin is acceptable — it only tells you what logic level it sampled." / "Attempting to diagnose timing-dependent bugs by adding print statements changes execution timing and may move or hide the fault." | https://www.stoneitech.com/sharing/hardware-development-tools-for-embedded-systems/ | 2026-12-22 | none | secondary |

## What the sources disagree about

- Non-cycle-exact emulation vs real hardware: non-cycle-exact Amiga emulation rendered a CPU `$DFF180` loop as static, while cycle-exact mode exposed shifting/flickering caused by DMA stealing cycles.
- Count resolution vs true accuracy: the 8253 Zen timer counts at 838 ns (~1 µs), yet real accuracy is described as better than 10 µs and repeated micro-benchmarks yield contradictory cycle counts for the same instruction (`SHR`: 8.64 vs 2 cycles).
- Visible/digital tracing sufficiency: C64 border-color tracing treats raster position as direct CPU-time feedback, while embedded hardware guides note digital logic analyzers cannot verify signal margins and software print/debugger probes distort execution timing.

## What I looked for and did not find

- Empirical paper comparing software timestamps against GPIO/logic-analyzer traces under stress: `https://arxiv.org/html/2605.17701v1` could not be opened live (`URL_FETCH_STATUS_NOT_IN_SEARCH_INDEX`).
- Primary NES developer guide documenting `PPUMASK` (`$2001`) color-emphasis/grayscale bits used specifically for CPU profiling: searched `site:nesdev.org` and `site:nesdev.org/wiki`; found hardware register descriptions (`https://www.nesdev.org/wiki/Cycle_reference_chart`) but no primary profiling article there.
- `codebase64.org` page on `$d020` border-color raster timing: `site:codebase64.org "border" "$d020" raster time OR profiling` returned zero results.
- PlayStation 1 primary developer note on border-color or frame-time profiling: no primary source returned by search.
