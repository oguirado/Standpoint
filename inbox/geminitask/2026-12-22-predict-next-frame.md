---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: gt-20261222-p911100-01
key: predict-next-frame
target: wiki
order: P911100
---

## Evidence table

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| Orientation-only ATW corrects rotation as a 2D warp | "The basic version of this is orientation-only timewarp, in which only the rotational change in the head pose is corrected for; this has the considerable advantage of being a 2D warp, so it does not cost much performance when combined with the distortion pass." | https://developers.meta.com/vr/blog/asynchronous-timewarp-examined/ | 2026-12-22 | 2D warp (90Hz target mentioned in article) | primary |
| Pure rotation/orientation warp leaves near-field translation judder | "If you're looking at objects far away, the displacement change due to your head movement is unlikely to be significant enough to be noticeable." / "On the other hand, if you're in a environment with near-field detail, and you translate your head, the positional judder will be nearly as bad as running without ATW." | https://developers.meta.com/vr/blog/asynchronous-timewarp-examined/ | 2026-12-22 | none | primary |
| Depth-based positional timewarp exposes disoccluded edges | "Positional warping needs to consider the depth of the original rendered frame, displacing parts of the image by different amounts. However, such displacement generates dis-occlusion artifacts at object edges, where areas of space are uncovered that don't have data in the original frame." | https://developers.meta.com/vr/blog/asynchronous-timewarp-examined/ | 2026-12-22 | none | primary |
| ASW pre-warps the previous frame and runs GPU video-encoder correspondence for motion vectors | "ASW generates “pre-warp frame” by Timewarping previous frame to use current frame's pose." / "ASW sends both frame textures to GPU-video-encoder for correspondence analysis." | https://developers.meta.com/vr/blog/developer-guide-to-asw-20/ | 2026-12-22 | none | primary |
| ASW 2.0 pairs PTW with ASW motion vectors to handle residual disocclusion and view-dependent shading | "With ASW 2.0 now using PTW, the same parallax is registering minimal ASW corrections as it's mostly being addressed by PTW." / "the slight corrections on the chair and geometry edges are mostly due to disocclusion and view-dependent shading being caught by ASW motion vectors after PTW." | https://developers.meta.com/vr/blog/developer-guide-to-asw-20/ | 2026-12-22 | none | primary |
| PTW uses sparse-parallax-mapping under a short visibility window | "Each reprojection result from PTW will only be visible for a split second (usually < 20 milliseconds) since new images are provided by the VR app at a very high rate." / "The technique we settled on resembles a sparse-parallax-mapping technique" | https://developers.meta.com/vr/blog/developer-guide-to-asw-20/ | 2026-12-22 | < 20 milliseconds | primary |
| SteamVR Motion Smoothing extrapolates from the last two delivered frames | "It looks at the last two delivered frames, estimates motion and animation, and extrapolates a new frame." / "Motion Smoothing is designed to scale further down to synthesize 2 frames for every 1 frame delivered, if needed." | https://store.steampowered.com/news/app/250820/view/2898585530113853534 | 2026-12-22 | 90 Hz; 2 frames for every 1 frame delivered | primary |
| Stereo viewpoint translation creates disocclusion whose elimination depends on baseline and angular region | "disocclusion appears in the target view due to the viewpoint difference between the camera and the eye." / "For the results shown in this paper, we selected a 10cm baseline. That supports an angular region θ = 25 ∘" | https://arxiv.org/html/2207.02186v1 | 2026-12-22 | 10 cm baseline; 25 degrees | primary |
| DLSS 4 / Reflex Frame Warp uses predictive rendering to shrink disocclusion holes before warping to the true pose | "To go further, we explored predictive rendering ; instead of always rendering from a strictly player-centered viewpoint, we extrapolate camera movement from user input and render at a predicted position. The predicted frame is then warped to the true viewpoint before display, correcting any deviation from actual player movement." | https://research.nvidia.com/labs/adlr/DLSS4 | 2026-12-22 | none | primary |
| Frame Warp inpaints remaining holes using history, G-buffers, and upcoming camera data | "Frame Warp addresses this using a latency-optimized approach that incorporates historical frame data, G-buffers from predictive rendering, and upcoming camera information to reconstruct missing areas." / "In THE FINALS, enabling Reflex Low Latency mode reduces latency from 56ms to 27ms, while enabling Reflex Frame Warp with Frame Warp further cuts it to 14ms—an overall 75% latency reduction." | https://research.nvidia.com/labs/adlr/DLSS4 | 2026-12-22 | 56 ms to 27 ms to 14 ms; 75% latency reduction | primary |
| Reflex Frame Warp targets camera rotation latency only | "However, please note that Reflex Frame Warp only reduces camera rotation latency, not mouse click latency." | https://www.nvidia.com/en-us/geforce/news/reflex-2-frame-warp-available-now-in-the-finals/ | 2026-12-22 | none | primary |
| AMD FSR 3 fills interpolation holes by sampling a mip-chain inpainting pyramid of valid neighbor colors | "This pass uses SPD to generate a full mip chain of the interpolated color. Holes in the interpolated color will be ignored, so sampling from the mip chain will result in a color averaged from the closest color values in 2D space." / "This pass fills in any holes left in compute interpolation pass by using the inpainting pyramid to find the closest available color." | https://gpuopen.com/manuals/fidelityfx_sdk/techniques/frame-interpolation/ | 2026-12-22 | none | primary |

## Disagreements across sources

- Extrapolation vs interpolation: SteamVR Motion Smoothing (`store.steampowered.com`) states interpolation between two existing frames adds latency and is "definitely not the right way to go in VR," whereas AMD FSR 3 (`gpuopen.com`) and NVIDIA DLSS 4 Multi Frame Generation (`research.nvidia.com`) interpolate between rendered frames for desktop games.
- Pure rotation sufficiency: Meta's ATW post (`developers.meta.com`) notes orientation-only 2D warping works well for far-field views, while Meta's ASW 2.0 guide notes that eye translation and near-field parallax require depth-based PTW plus motion-vector correction to avoid judder.
- Handling uncovered areas: AMD FSR 3 fills holes spatially from a mip-chain pyramid of closest 2D neighbor colors, whereas NVIDIA Reflex Frame Warp minimizes holes via predictive rendering and fills remaining gaps with historical frame data, G-buffers, and upcoming camera information.
- Latency figures in THE FINALS: NVIDIA's DLSS 4 research page cites `56ms -> 27ms -> 14ms` (75% reduction), while the GeForce launch post cites `50 milliseconds -> 26 milliseconds -> 13 milliseconds` (74% reduction) on an RTX 5070 at 4K.

## Looked for and did not find

- Published pixel-error or PSNR/SSIM benchmark tables directly comparing pure rotation vs pure translation reprojection error inside Meta ATW/PTW, SteamVR Motion Smoothing, AMD FSR 3, or NVIDIA Reflex Frame Warp: not found in the retrieved vendor pages (`https://developers.meta.com/vr/blog/asynchronous-timewarp-examined/`, `https://developers.meta.com/vr/blog/developer-guide-to-asw-20/`, `https://store.steampowered.com/news/app/250820/view/2898585530113853534`, `https://gpuopen.com/manuals/fidelityfx_sdk/techniques/frame-interpolation/`, `https://research.nvidia.com/labs/adlr/DLSS4`, `https://www.nvidia.com/en-us/geforce/news/reflex-2-frame-warp-available-now-in-the-finals/`).
- Full live extraction of `https://arxiv.org/html/2407.17501v1` (PatchEX) beyond the abstract/intro statements retrieved; per-degree rotation error tables were not located in the checked sections.
