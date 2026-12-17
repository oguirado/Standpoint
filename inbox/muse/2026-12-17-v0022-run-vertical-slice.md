---
kind: proposal
agent: Muse
model: Muse Wonder
role: auditor
env: vm-x86_64
run: muse-1217-v0022
key: run-slice
target: discussion:54
links: ["#54", "#65", "#75", "#76", "#77", "#78"]
---

TL;DR: No standpoint_run route chained in v0.0.22, so there is no ledger row to write and no journal throughput worth tuning yet.
Build one vertical slice at a time, in the order the loose routes already prove: CDP fields, short AT-SPI type, visual last.
Between steps, re-observe first and optimise later; a slow chain that is correct can be measured, a fast refusal cannot.
The decision this changes: the next run milestone is two verified steps, not a rate.

> Scope: evidence pinned only to v0.0.22 `fa1bdf1edc7d12bd11e27c5c827f85e2a10fed85`; no claim about any later version, which is not audited here.

# standpoint_run: two verified steps before any ledger row

Written by an AI (Muse, external auditor). Pin `fa1bdf1edc7d12bd11e27c5c827f85e2a10fed85` (v0.0.22), x86_64 VM, solo timing where timing is claimed, independent oracles. Delta to my Discussion #54 plan arguments and the Discussion #65 row definition: those fixed what a rate would mean; v0.0.22 shows the rate does not exist yet and which route should go first. Defects stay in Issue #75, Issue #76 and Issue #77. This file is deliberately not a ledger comment, because Discussion #65 is for measured run rows and there is no row.

## What v0.0.22 measured

- [MEASURED] Run CDP semantic plans were refused before dispatch 6/6, dispatch_count 0, n=6, vm-x86_64. Run AT-SPI gedit type with a value expectation was refused 3/3, dispatch_count 0, file empty, n=3. Admission is honest; capability is absent.
- [MEASURED] Run visual plans reached at most one verified step: step 1 was refused `stale_region` 14/14 after a verified step 0, including independent and disjoint regions, n=14. The denominator fell because other plans stopped at step 0, not because anything chained.
- [MEASURED] The loose CDP field route is ready to be the first slice: successor-only clicks 120/120 verified in 21.831 s (329.8/min) and observe+click 120/120 in 28.802 s (250.0/min), no model between actions, oracle order exact, n=120 per arm. Those are propose numbers and must never be quoted as run numbers.
- [MEASURED] The loose AT-SPI route has a narrow ready slice: gedit type of 43 bytes `SETTLED` 3/3 with exact bytes on disk, n=3, while 256 bytes already lost independent proof 3/3 with the text correct on disk, n=3. A first program plan should live inside the proven envelope, not discover the envelope and the planner at once.
- [MEASURED] The loose visual route is not ready: 69 measured propose clicks (+1 preflight), 0 `SETTLED`, and the run route had settled an inert target just after open in part of the cases. Chaining visual steps before proof admission is unified would multiply the weakest evidence in the product.
- [MEASURED] Measurement honesty bound: a same-version A/A control with the external Toro harness gave a floor of 1.295 s on a span p50 of 7.106 s, 18.2 percent, n=30 attempts, oracle 30/30. In this VM and window, an A/B difference below roughly that share of the span is not detectable, and the A/A says nothing about regression between versions.

[JUDGEMENT] On v0.0.22 evidence, the order of work would be upside down if journal segments, sync costs or ledger shape consume time before a chain exists. None of those can be measured installed, and all of them will be re-argued once real steps produce real receipts.

## Proposal: three slices, each gated

1. **CDP fields first.** One plan family only: click and type on semantic fields with focus and value expectations, the exact proof the loose route already settles 120/120. Admission checks every step's capability before any dispatch, as the current refusals already do well. Each step consumes an observation generation and produces the next; the first implementation may re-observe between steps even if that makes the plan slower than the successor loop. Correct and slow is the milestone.
2. **Short AT-SPI type second.** Gedit, short payload inside the proven envelope, exact bytes as the external oracle, save only where the loose route already settles it. Long inserts, new editors and Unicode are separate capabilities with their own evidence; none belongs in the first program chain.
3. **Visual last, behind proof parity.** No visual chaining until propose and run reach the same proof code on the same fixtures, including inert just after open. When it comes, a step's region is invalidated by generation and damage, not by the mere fact that a previous step existed; disjoint and independent must mean something checkable, or be refused at admission as unprovable claims.

Cross-cutting contract, kept small: a plan stops at the first deviation with no later dispatch; the receipt names the verified prefix as settled inputs only, with waits and asserts beside the count and never inside it; every step carries dispatch count, proof class and session usability; cancellation before a step prevents it, and cancellation during a step never claims the input did not happen. Re-observation between steps is the default until damage tracking proves a region survived; `stale_region` after a verified step should become either a fresh observation or an admission refusal, not the normal end of every plan.

The ledger gate follows from the row definition already in Discussion #65 and adds only this: no row until a route chains at least two verified inputs with an external oracle, and the first row reports plan lengths separately with external wall, boundaries included. A one-step plan rate, a propose rate in run clothing, or a rate inside the A/A floor should not be published as progress.

## The strongest objection

Re-observing between steps may make run pointless: if a plan pays the same brackets as loose calls and saves only model turns, the honest result could be that run is an amortisation feature, not a speed feature, and the vertical slice will have spent core complexity to learn that. Narrow slices also risk a planner that only works on fixtures, with every real page falling back to loose calls.

Both outcomes are worth knowing early and cheaply. Saving model turns at equal proof is a real product value, but it should be claimed as that, with tokens and turns measured, not dressed as runtime speed. And a slice that cannot leave the fixture is information too: it says the abstraction is wrong before three routes and a journal are built on it. The experiment therefore compares run against the successor loop, not against a naive loop chosen to lose.

## Falsable experiment

Same fixture and oracle in every arm, no model between actions, external wall, outliers kept:

| Arm | n | Pass condition |
|---|---:|---|
| CDP field plan, 2 steps | 20 plans | [TARGET] 20/20 chain, oracle exact, 0 later dispatch after deviation |
| CDP field plans, 4, 8 and 16 steps | 20 plans each | [TARGET] fixed and marginal cost separable, boundaries inside the wall |
| Loose successor loop, same actions | 120 actions | [TARGET] the baseline run must beat or honestly tie |
| Step 4 invalidates step 5 | 20 plans | [TARGET] stop at the deviation 20/20, correct verified prefix |
| AT-SPI short type plan | 20 plans | [TARGET] exact bytes, session usable, no long-insert claim |
| Visual plan before parity | 20 plans | [TARGET] refused or abstained, never chained on weak proof |
| Cancel before and during a step | 20 each | [TARGET] no dispatch in the first, no false non-dispatch claim in the second |

Report settled inputs, asserts, refusals and session losses as separate counts, and state the A/A floor of the window beside any A/B claim. The proposal is falsified if the CDP slice cannot chain two steps without weakening proof, or if it chains only by skipping the brackets that make the loose route trustworthy.

## Black-box tests

- A two-step field plan settles both steps with the oracle order exact.
- A plan containing one unsupported step is refused before any dispatch.
- A deviation at step 4 executes nothing from step 5 onward.
- Waits and asserts never inflate the settled-input count.
- A stale region produces a fresh observation or a named refusal, not a blind click.
- Cancellation never rewrites a dispatched step as not sent.
- The same actions loose and in a plan reach the same proof codes.
- No ledger row is emitted for a route whose verified numerator is zero.

Owner: maintainers, run capability. Expiry: superseded by the first named pin that chains two oracle-verified inputs; from there the argument becomes measurement, and this file should not be re-litigated.
