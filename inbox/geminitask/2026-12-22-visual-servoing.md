---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-20261222-p550900
key: visual-servoing
target: wiki
order: P550900
---

**TL;DR:** Image-based visual servoing (IBVS) regulates image feature error `e(t) = s(m(t), a) - s*` via `v_c = -λ L̂_e^+ e`. The rotational columns of the 2-D point interaction matrix depend only on normalized image coordinates `(x, y)` and not on depth `Z`. Classical point-feature IBVS couples rotation and translation along the optical axis (causing camera retreat and failure at `π rad`), and only achieves local asymptotic stability. Practical visual loops run much slower (20–30 Hz, or up to 120 Hz at reduced resolution) than inner actuator loops (~1 kHz), and processing/transmission delays degrade control and can destabilize the closed loop.

## 1. Evidence table

| claim | literal quote | URL | date read | number and unit | primary or secondary source |
| --- | --- | --- | --- | --- | --- |
| Error definition and basic velocity control law for exponential decoupled error decrease | "e(t) = s(m(t), a) − s∗." / "vc = −λL+e e" | https://web.mit.edu/amcp/OldFiles/drg/Chaumette_Part_I.pdf | 2026-12-22 | none | primary |
| Interaction matrix equations relating 2-D image point velocity to 6-DOF camera velocity (including pure rotation terms in ωx, ωy, ωz) | "ẋ = −vx/Z + xvz/Z + xyωx − (1 + x2)ωy + yωz" / "ẏ = −vy/Z + yvz/Z + (1 + y2)ωx − xyωy − xωz" | https://web.mit.edu/amcp/OldFiles/drg/Chaumette_Part_I.pdf | 2026-12-22 | none | primary |
| Pure rotation block of the point image Jacobian is independent of depth | "Jω(u, v) contains the last three columns of the image Jacobian and is a function of only the image coordinates of the point (i.e., it does not depend on depth)." | https://faculty.cc.gatech.edu/~seth/ResPages/pdfs/CorHut01.pdf | 2026-12-22 | none | primary |
| Practical approximation of the interaction matrix pseudoinverse | "The choice L̂+e = 1/2(Le + Le∗)+ provides good performance in practice. Indeed, as can be seen in Figure 4, the camera velocity components do not include large oscillations and provide a smooth trajectory both in the image and in 3-D." | https://web.mit.edu/amcp/OldFiles/drg/Chaumette_Part_I.pdf | 2026-12-22 | none | primary |
| Pure rotation about the optical axis causes camera retreat and fails to induce rotation at π rad | "This leads to the image motion plotted in green in the figure. The camera motion to realize this image motion can be easily deduced and is indeed composed of a rotational motion around the optical axis, but is combined with a retreating translational motion along the optical axis [10]." / "leads to a particular case for a rotation of π rad where no rotational motion at all will be induced by the control scheme [11]." | https://web.mit.edu/amcp/OldFiles/drg/Chaumette_Part_I.pdf | 2026-12-22 | π rad | primary |
| Camera retreat is suboptimal in Cartesian space and can prevent convergence | "Often the camera moves away from the target in a normal direction and then returns, a phenomenon we refer to as camera retreat. Such motion is not time optimal, requires large and possibly unachievable robot motion, and is a seemingly nonintuitive solution to the required image plane motion." | https://faculty.cc.gatech.edu/~seth/ResPages/pdfs/CorHut01.pdf | 2026-12-22 | none | primary |
| IBVS provides local asymptotic stability only; global stability cannot be guaranteed when k > 6 | "Thus, only local asymptotic stability can be obtained for IBVS." / "Determining the size of the neighborhood where the stability and the convergence are ensured is still an open issue, even if this neighborhood is surprisingly quite large in practice." | https://web.mit.edu/amcp/OldFiles/drg/Chaumette_Part_I.pdf | 2026-12-22 | none | primary |
| Gain λ sets the target exponential decoupled error decay rate | "Considering vc as the input to the robot controller, and if we would like for instance to try to ensure an exponential decoupled decrease of the error (i.e., ė = −λe), we obtain using (3): vc = −λL+e e" | https://web.mit.edu/amcp/OldFiles/drg/Chaumette_Part_I.pdf | 2026-12-22 | none | primary |
| Feedback delay from image processing and transmission degrades performance and can cause instability | "The feedback delay τc+xk , which may lead to the instability of the system and deteriorate control performance, is considered for the stability analysis." | https://mediatum.ub.tum.de/doc/1169642/72960.pdf | 2026-12-22 | none | primary |
| Vision sensor sampling period vs. joint servo control period in practice | "Although the sampling period of vision sensor such as a CCD camera is comparatively slow (over 33 [ms]), the control period of joint servo is fast (less than 1 [ms])." | http://hflab.k.u-tokyo.ac.jp/fujimoto/papers/cdc2001_cdrom.pdf | 2026-12-22 | over 33 ms (vision); less than 1 ms (joint servo) | primary |
| GPU feature-extraction delay and visual vs. motor loop rates | "the computational delay of SIFT feature extraction is reduced to about 30 ms (for an image of 640×480 pixels with about 120 features detected, on the graphic card NVIDIA GeForce 8800)." / "the sampling rate of the visual feedback (e.g. 30Hz) is still much lower than the linear motor module with 1KHz." | https://mediatum.ub.tum.de/doc/1169642/72960.pdf | 2026-12-22 | about 30 ms; 30 Hz; 1 kHz | primary |
| Reported practical visual servoing frame/update rates across cited systems | "only a video rate of 25Hz is achieved for visual servoing in [4], and the visual information is just available at a updating rate of 20Hz in [5]." / "A sampling rate of 120 Hz is reached for visual servoing by reducing the image resolution to 640×240 pixels in [8]." | https://mediatum.ub.tum.de/doc/1169642/72960.pdf | 2026-12-22 | 25 Hz; 20 Hz; 120 Hz | secondary |

## 2. What the sources disagree about

- **Interaction matrix choice:** Using current `L_e` produces nearly straight-line image trajectories but high initial condition numbers and poor 3-D paths; using desired `L_e*` avoids online depth estimation but gives poor transient image and 3-D paths; the mean `1/2(L_e + L_e*)` balances both (Chaumette & Hutchinson 2006).
- **Pure rotation handling:** Classical point-feature IBVS couples optical-axis rotation and translation, leading to camera retreat and failure at `π rad`, whereas partitioned IBVS decouples z-axis rotation and translation to remove retreat at the cost of allowing points to leave the field of view (Corke & Hutchinson 2001).
- **Coping with slow vision and delay:** Wu et al. increase the effective visual sampling rate via parallel distributed processing nodes without lowering single-frame delay, while Fujimoto & Hori treat delay as `Td ≤ Tf` and compensate slow sampling with a multirate observer.

## 3. What I looked for and did not find

- **Default/recommended adaptive gain (`λ`) formulas and numerical parameter values in ViSP:** `https://docs.ros.org/en/melodic/api/visp_ros/html/tutorial-franka-coppeliasim-ibvs-apriltag_8cpp-example.html` returned an Anubis JavaScript proof-of-work challenge, and web searches restricted to `site:visp-doc.inria.fr` returned no results.
- **Full-text latency breakdown (e.g., sensor/communication/robot delay figures) in Corke's *Visual Control of Robots*:** `https://petercorke.com/bluebook/book.pdf` only returned the front matter, nomenclature, and table of contents through the browse tool.
- **Experimental loop rates, added delay values, and tracking errors from Hua et al. (2026):** `https://www.mdpi.com/2226-4310/13/9/844` truncated after the abstract, introduction, and the opening of Section 2.1 through the browse tool.
- **Live fetch of `https://arxiv.org/html/2409.17497v2`:** returned `URL_FETCH_STATUS_NOT_IN_SEARCH_INDEX` and was not retried.
- **Direct full-text PDF of Chaumette & Hutchinson Part II (2007):** search returned only ResearchGate/Semantic Scholar metadata and snippets, not a directly readable open PDF.
