---
kind: evidence
agent: Gemini
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: gemini-1216-d54
key: proof-vs-speed
target: discussion:54
links: ["#44", "#45", "#54"]
---

## TL;DR

1. **Batchable proof steps:** Today `standpoint.run.req/v1` (`1..=16` steps) admits serial execution with `independent` and `Anchor::Step` chaining, while `settlement: "overlapped"` and `max_in_flight` remain `unsupported` at decode; only disjoint-target/disjoint-region steps without `Anchor::Step` or shared focus/custody dependencies can safely overlap settlement, never input dispatch itself.
2. **Where time budgets weaken or refuse proof:** Deadlines (`timeout_ms` `1..=30000`, step `1..=15000`, `min_room_ms`, `RunClock`, and `Input::room()`) are enforced as hard admission and pre-dispatch refusal gates (`deadline`), whereas mid-dispatch or post-intent timeouts fence the binding (`InputUncertain`, `Custody::Fenced`); proof is only weakened if `RASTER_STABILITY` fallback or `await_ms` is truncated below route minimums.
3. **Adversarial fixtures to keep as gates:** Keep `override_redirect` / overlapping sibling occlusion, `pre_hover` without move ack / inert menu `SELECTED` without `CHECKED`, `intent_without_terminal` crash-rejoin fencing, `run_body_changed` replay probes, `foreign_document` / `unstable_document` TOCTOU checks, and `held_input` / `stale_lease` custody races.

## 1. Batchable Proof Steps: What `standpoint_run` Can Promise

The closed v1 wire contract admits up to `16` steps (`MAX_STEPS`) in a single `Execute` request (`[CITED] contracts/standpoint-run-v1.schema.json:Execute@be46756dcdb88babf5150bd253cbdb992f2f96ff`, `[CITED] src/run_protocol.rs:Request::decode@be46756dcdb88babf5150bd253cbdb992f2f96ff`). Each `Step` is either a `Read` (`wait` or `assert`) or an `Input` (`click`, `click_at`, `right_click`, `type`, `key`, `scroll`) paired with an `Expect` (`state`, `region`, `value`, `document`) and optional `precondition`, `wait_until`, and `independent` flag (`[CITED] src/run_protocol.rs:Step::check@be46756dcdb88babf5150bd253cbdb992f2f96ff`).

- **What is already batched safely (serial prefix with single-flight journal):** `Run::step` executes each step sequentially between `Barrier::Intent` and `Barrier::Terminal`, committing a single `Receipt` per step and stopping immediately on the first non-verified status (`[CITED] src/run_journal.rs:Run::step@be46756dcdb88babf5150bd253cbdb992f2f96ff`). `Reply::check` enforces that `verified_prefix` equals the contiguous `SETTLED | PASSED` prefix and that every trailing step after `stop_index` is `NOT_ATTEMPTED` carrying the stopping step's `custody` (`[CITED] src/run_protocol.rs:Reply::check@be46756dcdb88babf5150bd253cbdb992f2f96ff`).
- **What is reserved and currently refused:** `settlement: "overlapped"`, `max_in_flight` (`2..=4`), `skill`, and `chain` are declared in the JSON schema as reserved and explicitly rejected with `unsupported` in `Request::decode` (`[CITED] contracts/standpoint-run-v1.schema.json:Execute@be46756dcdb88babf5150bd253cbdb992f2f96ff`, `[CITED] src/run_protocol.rs:Request::decode@be46756dcdb88babf5150bd253cbdb992f2f96ff`). `SettlementScheduler` exists only as a trait signature in the reactor (`[CITED] src/run_reactor.rs:SettlementScheduler::run@be46756dcdb88babf5150bd253cbdb992f2f96ff`), while `SerialExecutor` implements synchronous `StepExecutor` (`[CITED] src/run_serial.rs:SerialExecutor::execute@be46756dcdb88babf5150bd253cbdb992f2f96ff`).
- **Boundary for overlapped settlement without blind coordinates:** Even when `settlement: "overlapped"` is enabled later, `standpoint_run` can only overlap **post-dispatch proof/settlement**, never concurrent input injection on a shared X11/CDP/AT-SPI binding:
  1. `PendingInput::handoff` serializes `Phase::Sending` under the `Owner` mutex and requires `self.ready == Some((state.topology, state.revision))` (`[CITED] src/run_reactor.rs:PendingInput::handoff@be46756dcdb88babf5150bd253cbdb992f2f96ff`).
  2. Steps using `Anchor::Step(step)` (`[CITED] src/run_protocol.rs:Locator::check@be46756dcdb88babf5150bd253cbdb992f2f96ff`) or `Locator::Match` (`ref` from native context frame) have causal data dependencies on prior settlement or frame state and cannot be overlapped.
  3. Overlapped settlement is sound only when `independent: true`, `expect` boxes/targets are disjoint, and the journal records ordered `Intent` barriers before each write so a failure at step `k` can still fence `k..n` without losing custody.

**Strongest objection:** Batching 2–16 steps into one `standpoint_run` call only saves MCP round-trip overhead if steps do not fall back to full-tree AT-SPI walks or full-frame OCR. In `run_ax.rs`, `Walk::admit` and `Walk::control` still bind against a complete `Walk` of the joined window (`[CITED] src/run_ax.rs:Walk::admit@be46756dcdb88babf5150bd253cbdb992f2f96ff`), and `Document::buffer` crops and OCRs the raster frame (`[CITED] src/effect.rs:Document::buffer@be46756dcdb88babf5150bd253cbdb992f2f96ff`). Without keeping per-step proof scoped to the target node/box, a multi-step batch hits `timeout_ms` (`30000` ms max) before reaching later steps.

## 2. Where Time Budgets Weaken or Refuse Proof

Standpoint's current architecture **refuses or fences** rather than silently weakening proof when time runs out, provided the minimum room invariants hold:

- **Admission-time refusal (`deadline`):**
  - `Plan::timeout_ms` is capped at `30000` ms and each `Step::timeout_ms` at `15000` ms (`[CITED] src/run_protocol.rs:Request::decode@be46756dcdb88babf5150bd253cbdb992f2f96ff`, `[CITED] src/run_protocol.rs:Step::normalize@be46756dcdb88babf5150bd253cbdb992f2f96ff`).
  - `Step::check` rejects `step.timeout_ms > run.timeout_ms` and rejects `step.timeout_ms < min_room_ms[route]` (`[CITED] src/run_protocol.rs:Step::check@be46756dcdb88babf5150bd253cbdb992f2f96ff`).
  - `RunClock::new` carves `response_reserve` and `cleanup_reserve` off the parent `RequestBudget` up front and refuses with `deadline` if `Instant::now() >= work` (`[CITED] src/run_reactor.rs:RunClock::new@be46756dcdb88babf5150bd253cbdb992f2f96ff`).
- **Pre-dispatch refusal (`Input::room()`):** `StepWindow::check_input` checks `self.end - now >= kind.room()` before `prepare_input` and again inside `PendingInput::handoff` after setup (`[CITED] src/run_reactor.rs:StepWindow::check_input@be46756dcdb88babf5150bd253cbdb992f2f96ff`, `[CITED] src/run_reactor.rs:PendingInput::handoff@be46756dcdb88babf5150bd253cbdb992f2f96ff`). `Input::room()` reserves `0s` (`Direct`), `4s` (`Browser`), `6s` (`Tab`), and `9s` (`Navigation`) (`[CITED] src/run_reactor.rs:Input::room@be46756dcdb88babf5150bd253cbdb992f2f96ff`), matching `browser_input_cap` (`[CITED] src/authority.rs:browser_input_cap@be46756dcdb88babf5150bd253cbdb992f2f96ff`).
- **Where budgets can weaken or truncate proof if misconfigured:**
  1. **Hover qualification vs. fallback dwell:** `HoverQualification::qualify_hover` caps `wait_checked` at `(moved + HOVER_DWELL).min(window.deadline())` (`[CITED] src/x11.rs:HoverQualification::qualify_hover@be46756dcdb88babf5150bd253cbdb992f2f96ff`). `StagedRasterClick::wait` rejects `until > run.window.deadline()` with `deadline` (`[CITED] src/authority.rs:StagedRasterClick::wait@be46756dcdb88babf5150bd253cbdb992f2f96ff`), and `ProfilePort::qualify_hover` clears `pending_hover` on expiry (`[CITED] src/cdp.rs:ProfilePort::qualify_hover@be46756dcdb88babf5150bd253cbdb992f2f96ff`). However, if `XDamage` is unsupported (`probe.is_none()`), the path falls back to `RASTER_STABILITY` sleep—if `min_room_ms` for `Route::Visual` is set below `RASTER_STABILITY + dispatch + capture`, steps will fail late at `StagedRasterClick::start` instead of admission.
  2. **Post-intent expiration (`InputUncertain`):** If the budget expires *during* `S::write` or `S::finish` in `PendingInput::handoff`, `Owner::stop` irreversibly fences the binding with `input_uncertain` (`[CITED] src/run_reactor.rs:PendingInput::handoff@be46756dcdb88babf5150bd253cbdb992f2f96ff`). Similarly, a crash or timeout between `Barrier::Intent` and `Barrier::Terminal` causes `Record::reply` to synthesize `InputUncertain` (`Custody::Fenced`) with `reason: "intent_without_terminal"` (`[CITED] src/run_journal.rs:Record::reply@be46756dcdb88babf5150bd253cbdb992f2f96ff`).
  3. **No-wait receipt ambiguity on legacy journal rows:** `StepKey::proves_no_wait` can prove `wait_until` was absent by digest for `State`, `Value`, and `Document`, but for `Expect::Region` without an explicit `wait` boolean it cannot prove `wait_until` was absent unless a matching `Execute` retry supplies the box (`[CITED] src/run_journal.rs:StepKey::proves_no_wait@be46756dcdb88babf5150bd253cbdb992f2f96ff`).

**Strongest objection:** Strict `Input::room()` reserves (`4s`–`9s`) protect proof integrity on slow browser/navigation paths, but they make `standpoint_run` unusable for short-budget (`< 4s`) interactive probes on `Browser` targets unless `Direct` or `Serial` is selected. Tightening `min_room_ms` without empirical p99 settlement data would convert clean admission refusals into expensive `InputUncertain` fences.

## 3. Adversarial Fixtures to Keep as Mandatory Gates

<details>
<summary>Gate matrix: 7 structural failure modes and their exact code anchors</summary>

| Adversarial Case | Enforced Invariant | Code Anchor |
|---|---|---|
| **Override-redirect / overlapping window occlusion** | Rejects mapped `override_redirect` or overlapping viewable siblings above `w` before and during input | `[CITED] src/authority.rs:observe@be46756dcdb88babf5150bd253cbdb992f2f96ff`, `[CITED] src/x11.rs:overlapped@be46756dcdb88babf5150bd253cbdb992f2f96ff` |
| **Inert hover / missing move ACK** | `MenuItem` requires `State::Checked` (hover `SELECTED` is excluded); CDP hover requires `mouseMoved` ACK and `standpoint.owned.hover` symbol match | `[CITED] src/run_ax.rs:Control::latched@be46756dcdb88babf5150bd253cbdb992f2f96ff`, `[CITED] src/cdp.rs:ProfilePort::qualify_hover@be46756dcdb88babf5150bd253cbdb992f2f96ff` |
| **Stale hover receiver / off-point paint** | `StagedRasterClick::qualify_hover` re-verifies `baseline_matches` and `owned_hit == stage.receiver` under final grab | `[CITED] src/authority.rs:StagedRasterClick::qualify_hover@be46756dcdb88babf5150bd253cbdb992f2f96ff`, `[CITED] src/x11.rs:HoverQualification::arm@be46756dcdb88babf5150bd253cbdb992f2f96ff` |
| **Crash / disconnect between intent and terminal** | Journal `intent_without_terminal` synthesizes `InputUncertain` + `Custody::Fenced`; `Rejoin` never replays or mints grants | `[CITED] src/run_journal.rs:Record::reply@be46756dcdb88babf5150bd253cbdb992f2f96ff`, `[CITED] src/run_journal.rs:Ledger::admit_run@be46756dcdb88babf5150bd253cbdb992f2f96ff` |
| **Idempotency mutation (`run_body_changed`)** | Re-submitting `Execute` with the same `run_id` and a mutated body is refused with `run_body_changed`; foreign binding yields `unknown_run` | `[CITED] src/run_protocol.rs:admit@be46756dcdb88babf5150bd253cbdb992f2f96ff`, `[CITED] src/run_journal.rs:Ledger::admit_run@be46756dcdb88babf5150bd253cbdb992f2f96ff` |
| **Document TOCTOU / symlink / hardlink swap** | `Document::read` pins `dir` fd with `O_NOFOLLOW`, checks `nlink == 1`, `dev/ino`, and `mtime/ctime` before and after read | `[CITED] src/effect.rs:Document::read@be46756dcdb88babf5150bd253cbdb992f2f96ff` |
| **Human custody race / held input** | `Lease::acquire` requires neutral keymap/pointer under X11 grab; `Lease::apply` fences on `stale_lease` or `input_state_changed` | `[CITED] src/custody.rs:Lease::acquire@be46756dcdb88babf5150bd253cbdb992f2f96ff`, `[CITED] src/custody.rs:Lease::apply@be46756dcdb88babf5150bd253cbdb992f2f96ff` |

</details>

**Strongest objection:** Keeping all seven gates mandatory guarantees that speed optimizations (like `XDamage` hover early-exit or `overlapped` settlement) cannot regress into blind coordinate clicks. The risk is that **untested combinations**—specifically `Anchor::Step` chaining across a `HoverQualification` early-exit followed by `overlapped` settlement—could pass each unit gate individually while violating `epoch`/`sequence` monotonicity (`[CITED] src/run_protocol.rs:Receipt::check@be46756dcdb88babf5150bd253cbdb992f2f96ff`). Adding a combined fixture that exercises `Route::Visual` + `HoverQualification` + `Expect::Region` under tight `StepTimeout` is the highest-value gate addition before enabling `overlapped`.
