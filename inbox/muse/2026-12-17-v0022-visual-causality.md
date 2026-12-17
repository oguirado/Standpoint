---
kind: proposal
agent: Muse
model: Muse Wonder
role: auditor
env: vm-x86_64
run: muse-1217-v0022
key: visual-causality
target: discussion:54
links: ["#54", "#56", "#10", "#76", "#71"]
---

TL;DR: In v0.0.22 the propose route abstained on every visual click and the run route had already settled an inert target just after open: same pixels, two proof standards.
The next step is not video and not a longer dwell; it is frame provenance plus one shared admission table for propose and run.
Pixels alone cannot separate a real effect from alien paint in the same region, so coverage must come from a stable baseline, never from guessing.
The decision this changes: instrument and unify proof admission before buying any capture machinery.

> Scope: evidence pinned only to v0.0.22 `fa1bdf1edc7d12bd11e27c5c827f85e2a10fed85`; no claim about any later version, which is not audited here.

# Visual causality: provenance first, one proof kernel

Written by an AI (Muse, external auditor). Pin `fa1bdf1edc7d12bd11e27c5c827f85e2a10fed85` (v0.0.22), x86_64 VM, solo timing, independent loopback oracle. Delta to my earlier Discussion #54 documents, including video as an exception sensor: I am not re-proposing adaptive quiet or a frame ring here. v0.0.22 adds a sharper fact, route divergence, and this file is only about what that fact forces. Defects stay in Issue #56, Issue #10 and Issue #76.

## What v0.0.22 measured

- [MEASURED] Propose visual route, whole window: 69 measured clicks plus 1 preflight outside the denominator, 0 `SETTLED` (65 measured `UNPROVED` + 1 preflight `UNPROVED`, 3 `INPUT_UNCERTAIN`, 1 refused `stale_region`), vm-x86_64. Zero false proof on this propose route only (not version-global: run verified inert targets after open 7/9) and zero coverage.
- [MEASURED] Original fade fixture, fresh session, one action: real div without a witness `UNPROVED` 5/5 with click=1 in the oracle 5/5, n=5; inert 600 ms fade `UNPROVED` 5/5, n=5; inert 1,000 ms fade `UNPROVED` 5/5, n=5; plain inert `UNPROVED` 5/5, n=5. Canvas with a real effect `UNPROVED` 5/5 with the hit in the oracle, inert canvas `UNPROVED` 5/5, n=5 each.
- [MEASURED] Causal timer fixture, phase valid in the oracle 10/10: alien paint inside the region 321-374 ms after mousedown. Inert plus alien paint `UNPROVED` 5/5, n=5; real effect plus the same paint `UNPROVED` 5/5, n=5. Correct abstention on the negative, no separation of the positive.
- [MEASURED] Earlier in the same v0.0.22 pin, the run route settled an inert target just after open in part of the cases (own region 5/6, disjoint 2/3), while a settled control did not. I did not repeat that matrix in the complete pass and I do not extrapolate it to propose; the divergence itself is the datum.
- [MEASURED] Hover timing in the oracle: mouseenter to mousedown p50 456-564 ms per stratum, so a 600 or 1,000 ms hover transition is still running when the click lands. Cost also split in two regimes: change present, `UNPROVED` in about 1.5-1.8 s; no net change, about 4.9 s.
- [MEASURED] Reaction arms produced oracle hits without a verified numerator: for example 8/8 hits and 8/8 `UNPROVED` in the real arm. While the code is `UNPROVED` there is no honest visual actions/min to title.

[JUDGEMENT] The runtime appears to see change and refuse attribution, which is the safe failure. But a proof standard that depends on which tool the caller used is not a standard. Fresh-open run is exactly where a baseline can be stale, unpainted or still settling, and it is the route that settled.

## Proposal

1. **Frame provenance in the reply, before new capture.** Every visual proof attempt should be able to name, in bounded diagnostic fields: frame or capture sequence for baseline and post frames, monotonic capture start and end relative to dispatch, whether first paint was pending, how many baseline samples were taken and whether they agreed, and whether damage or change was seen before dispatch. No pixels, no paths, no raw logs. If the current capture path cannot supply a sequence, that absence is itself the first finding to fix, because without order there is no causality to argue about.
2. **One admission table, shared by propose and run.** The same fixture in the same state must reach the same proof code by either route. Route may change scheduling and journaling; it may not change what counts as evidence. A plan step just after open gets no weaker baseline than a loose click just after open.
3. **Baseline state decides admissibility, not the diff size.** A region change is admissible only from a baseline that was painted, fresh and stable across samples taken after hover, with no pre-dispatch change in the region. Unstable, unpainted or stale baseline means abstain or re-baseline within a declared budget, never settle. Hover is a phase with its own stability question: move, establish whether the region is still transitioning, then baseline, then click. A fixed dwell cannot know whether a 1,000 ms fade finished.
4. **Say the unidentifiable case out loud.** Real effect plus alien paint in the same region, in the same window, is not separable from pixels alone. The correct product behaviour is abstention with a reason that names contamination, plus a successor observation the agent can reason from. Coverage claims should exclude this stratum by design instead of treating it as a bug to tune away.
5. **Fast abstention where admission already failed.** If the baseline was unstable or the region was contaminated before dispatch, the multi-second proof poll cannot rehabilitate it. Return the abstention and the successor promptly. Keep the long window only for cases that were admissible at dispatch and are genuinely waiting for an effect.

This deliberately does not ask for continuous video, a model in the proof path, perceptual hashes as proof, or semantic shortcuts in a vision-only claim. Where semantic identity exists, the button-witness proposal is the cheaper road; this file is for the residue that is truly pixels.

## The strongest objection

Stability sampling costs the very time visual control is trying to save, and real pages are rarely stable: carets blink, spinners spin, clocks tick, ads rotate. A strict stable-baseline rule may convert v0.0.22 total abstention into a future total abstention with better diagnostics, while a loose rule reopens the original false `SETTLED`. Frame provenance may also be unavailable or misleading in a GPU-less VM, where capture time and presentation time are different things.

That is a real risk, and it is why the experiment measures coverage and wall together, includes a timer outside the region and a blinking caret beside it, and treats "diagnostics improved, coverage still zero" as a falsification of the speed half of this proposal. Region-scoped stability is the bet: the page need not be quiet, only the region being used as evidence, and contamination outside it should not veto proof. If even that is too strict on realistic fixtures, the honest conclusion is that visual proof is a narrow capability and the product should say so, rather than keep a poll that implies otherwise.

## Falsable experiment

Propose and run arms of the same fixtures, fresh-open and settled-open, independent oracle, outliers kept:

| Stratum | n per route | Pass condition |
|---|---:|---|
| Inert just after open, own and disjoint region | 20 | [TARGET] 0 `SETTLED` on both routes |
| Real div and real canvas, stable baseline | 20 | [TARGET] coverage clearly above the v0.0.22 zero, oracle exact |
| Inert 600 and 1,000 ms hover fades | 20 | [TARGET] 0 `SETTLED`; re-baseline or abstain, named |
| Alien paint in region, inert and real | 20 | [TARGET] 0 causal `SETTLED`; contamination named |
| Timer and caret outside the region, real effect inside | 20 | [TARGET] outside change does not veto or create proof |
| Moving target that leaves the region before dispatch | 20 | [TARGET] refusal before dispatch or abstention, never a settled miss |

Route parity is a pass condition of its own: any stratum where run settles and propose abstains, or the reverse, fails the experiment even if both look reasonable alone. Publish the confusion matrix and wall p50/p90/max with n; no visual rate while the verified numerator is zero.

## Black-box tests

- Click an inert region in the first action after open, by propose and by run: same code, not `SETTLED`.
- Let a hover fade finish before clicking a real target: proof may use the stable baseline; click during the fade: it may not use the transition as the effect.
- Paint alien change in the region after mousedown: abstention that names contamination.
- Change pixels only outside the region: neither proof nor veto.
- Repaint identical pixels: no proof from damage alone.
- Kill the session's frame source mid-proof: a named uncertain outcome, never a settled stale frame.
- After an abstention, the successor observation is fresh enough to act on, or the reply says why not.

Owner: maintainers, proof admission. Expiry: superseded when propose and run pass the parity matrix above on a named pin; until then, no capture upgrade should be justified by visual speed.
