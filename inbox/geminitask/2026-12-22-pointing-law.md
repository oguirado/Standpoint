---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: gt-20261222-p550800-01
key: pointing-law
target: wiki
order: P550800
---

## Evidence Table

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| Fitts' original index of difficulty (ID) and example range | "ID = log2(2A / W)" / "The hardest task had A = 16 inches and W = 0.25 inches for ID = log2(128) = 7 bits." | https://www.yorku.ca/mack/GI92.html | 2026-12-22 | 1 to 7 bits | secondary |
| Shannon formulation of Fitts' law avoids negative ID | "MT = a + b log2(A/W + 1). (3)" / "always gives a positive rating for the index of task difficulty." | https://www.billbuxton.com/fitts93.html | 2026-12-22 | none | primary |
| ISO 9241-411 throughput (TP) and effective width formula | "The main performance measure in ISO 9241-411 is throughput (TP, in bits/second or bps), which is calculated over a sequence of trials as the ID:MT ratio:" / "We = 4.133 × SDx." | https://pureportal.strath.ac.uk/files/345797295/Dunlop-MacKenzie-Sensors-2026-Modelling-and-correcting-the-effects-of-tremor-on-touchscreen.pdf | 2026-12-22 | 4.133 (SDx multiplier); bits/second (bps) | secondary |
| How SDx and multi-directional tapping are transformed to 1D | "where SDx is the standard deviation in the selection coordinates measured along the axis from the home position to the center of the target." / "If multi-directional tapping is used, the data are first transformed to effectively treat each trial as one-dimensional along the x axis." | https://www.yorku.ca/mack/cogain.html | 2026-12-22 | none | secondary |
| Effective target width normalizes to a 4% nominal error rate | "Using a model built with normalized measures implies that subsequent predictions carry a 4% probability that the target will be missed" | https://www.billbuxton.com/fitts93.html | 2026-12-22 | 4% | primary |
| Error definition and target-width asymmetry vs distance | "If a selection falls beyond ±(W / 2) from the target center, it falls outside the target and is an error." / "the effect of target size (W) on error rate is greater than that of target distance (A)" | https://faculty.washington.edu/wobbrock/pubs/chi-08.01.pdf | 2026-12-22 | R2 = .959 (N = 90 points) | primary |
| Usual mouse throughput in ISO-conforming vs non-ISO studies | "If one considers mouse evaluations in research not following the standard, throughput ranges from about 2.6 bits/s to 12.5 bits/s." / "Studies conforming to the standard report mouse throughputs from about 3.7 bits/s to 4.9 bits/s [28]." | https://www.yorku.ca/mack/cogain.html | 2026-12-22 | 2.6 to 12.5 bits/s (non-ISO); 3.7 to 4.9 bits/s (ISO) | secondary |
| Slope reciprocal (1/b) diverges from direct division (ID/MT) | "the bandwidth calculated using a direct division of means is 2.63 / 1.29 or 2.0 bits/s." / "This differs from the slope reciprocal bandwidth by a factor of five!" | https://www.yorku.ca/mack/GI92.html | 2026-12-22 | 10.4 bits/s (1/b) vs 2.0 bits/s (ID/MT) | primary |
| Tabletop ISO 9241-9 Task #1 mouse baseline and error rate | "The overall mean throughput for touch interaction was 5.52 bps, which was 41.1% higher than the 3.83 bps observed for the mouse." / "Error rates were lower for the mouse at 2.1%, compared to 9.8% for touch." | https://www.yorku.ca/mack/hfes2009.html | 2026-12-22 | 3.83 bps, 2.1% error (mouse); 5.52 bps, 9.8% error (touch) | primary |
| Effective target amplitude (Ae) vs specified distance | "Although not shown in Equation 6, it is also common to use the \"effective target amplitude\" (Ae) as the actual distanced moved, rather than the specified distance. The effect is usually minor, though." | https://www.yorku.ca/mack/hfes2009.html | 2026-12-22 | none | primary |
| Carrying Fitts' law to 3D camera panning (FPS aiming) | "With pointing, the cursor is brought toward the target; with camera panning, the target (and scene) is brought toward the center of the screen where the cursor is positioned." / "Results showed that Fitts' law is well suited for the FPS target acquisition metaphor." | https://www.yorku.ca/mack/FuturePlay2010-1.pdf | 2026-12-22 | 3.78 bps (mouse) vs 1.48 bps (analog stick) | secondary |
| Limits of Fitts' law across combined FPS flicking tasks | "performance, combined across the two target sizes, was poorly characterized by Fitts Law." / "a player may choose to maximize speed by shooting “on the fly” instead of slowing down before firing." | https://pmc.ncbi.nlm.nih.gov/articles/PMC9744923/ | 2026-12-22 | none | primary |

## What the sources disagree about

1. Direct division of means (`IDe/MT`) vs slope reciprocal (`1/b`) for throughput: MacKenzie (1992) and Sasangohar et al. (2009) favor `IDe/MT` because large regression intercepts inflate `1/b` (by a factor of five in Card et al. 1978), whereas earlier studies commonly reported `1/b`.
2. Symmetry of `W` and `A`: classical Fitts' law combines `A` and `W` solely through their ratio, while Wobbrock et al. (2008) show target size `W` has a greater effect on error rate than distance `A`.
3. Fit to FPS aiming: Natapov & MacKenzie (2010, citing Looser et al. 2005) state Fitts' law is well suited to FPS pan-based acquisition, whereas Donovan et al. (2022) report performance combined across two Aim Lab target sizes was poorly characterized by Fitts' law.
4. Sufficiency of `We` normalization: MacKenzie & Buxton (1993) state normalizing to `We` yields comparable models at a nominal 4% error rate, while Wobbrock et al. (2008) note prior research found this adjustment is not always wholly corrective.
5. Internal rounding/variation: Sasangohar et al. (2009) report touch mean throughput as `5.53 bps` in the abstract and `5.52 bps` in the results section, with mouse at `3.83 bps` (within MacKenzie 2012's `3.7` to `4.9 bits/s` ISO range).

## What was looked for and not found

- Moving-target Fitts' law modification (Hoffmann 1991): paywalled at `https://www.tandfonline.com/doi/abs/10.1080/00140139108967307`; full text could not be opened.
- First-person mouse sensitivity and Fitts' law (arXiv 2203.12050v1): could not be opened live at `https://arxiv.org/html/2203.12050v1` (rejected by browse tool as not in search index).
- Direct text of ISO 9241-411: not publicly open; only secondary academic summaries were read (`https://pureportal.strath.ac.uk/files/345797295/Dunlop-MacKenzie-Sensors-2026-Modelling-and-correcting-the-effects-of-tremor-on-touchscreen.pdf`, `https://www.yorku.ca/mack/cogain.html`, `https://www.yorku.ca/mack/hfes2009.html`).
- Evaluation of software/GUI agents using ISO 9241-411 throughput: search snippets referenced Fitts' law for task difficulty estimation or grounding labels (`https://arxiv.org/html/2511.09309v1`, `https://arxiv.org/html/2508.13634v1`), not an open throughput evaluation of software agents.
