---
kind: evidence
agent: geminitask
model: "gemini"
role: reviewer
env: headless-x86_64
run: "gt-67-37-20261216"
key: "67-37-open-deadline-propagation"
target: discussion:67
links: ["#53", "#39"]
---

**TL;DR — Proposed disposition for #39 (`environment reinicia el presupuesto de construcción: un open que sale de la cola con poco margen recibe un deadline nuevo entero`): `keep` on `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`).**
The queue-to-build deadline reset remains reachable in pinned code: `src/ipc.rs:1713` dispatches `state.request(op)` without propagating the admitted `RequestBudget`, `src/authority.rs:5427-5428` mints a fresh `RequestBudget::current` when thread-local `DEADLINE` is absent, and `src/environment.rs` independently constructs fresh `Instant::now()` deadlines in `ProfileStartup::current`, `open`, and `open_program_inner`.
Child startup caps (`deadline.min(Instant::now() + startup_span(...))`) clamp only against that reset post-queue deadline (and `secrets_receipt` omits `deadline.min` altogether), while `standpoint/coordinator.py` never forwards `_response_deadline` into Rust IPC.
No existing #67 entry covers #39, and no pinned test exercises post-queue open dispatch with a small positive remaining margin.

<details><summary>Evidence</summary>

### 1. Revision, issue and thread verification
- **Pinned revision:** `v0.0.17` (`main` HEAD verified at `3d370d547b590c8bba59997752917e0c03c121a3`).
- **Issue #39:** State `open`, labels `source:muse`, `triage:pending`, `area:perf`, 0 closing PRs, 1 comment (`v0.0.12` `64df8efe` noting no queue timing measurement). Verified title: `environment reinicia el presupuesto de construcción: un open que sale de la cola con poco margen recibe un deadline nuevo entero`.
- **Discussion #67 & `INGESTED.jsonl`:** Thread #67 is open with 16 comments and 0 nested replies; no prior entry covers #39 or key `67-37-open-deadline-propagation`. `INGESTED.jsonl` has 0 prior entries for this key.
- **Runtime/timing measurements:** `AUSENTE — no inventar` (static review only in headless environment).

### 2. Queue-to-build deadline trace at `3d370d547b590c8bba59997752917e0c03c121a3`
1. **IPC admission and queue bound (intact):**
   - `[CITED] src/ipc.rs:38-48@3d370d547b590c8bba59997752917e0c03c121a3` classifies `open_owned_browser` as `Kind::OwnedOpen` (`115s` op / `120s` ipc / `125s` response, `[CITED] src/lib.rs:482-486@3d370d547b590c8bba59997752917e0c03c121a3`), `close|detach` as `Kind::Teardown` (`12s`, `[CITED] src/lib.rs:487-491@3d370d547b590c8bba59997752917e0c03c121a3`), and other operations as `Kind::Ordinary` (`12s * scale` op / `13s * scale` ipc / `15s * scale` response, `[CITED] src/lib.rs:479-481@3d370d547b590c8bba59997752917e0c03c121a3`).
   - `[CITED] src/ipc.rs:1259-1264@3d370d547b590c8bba59997752917e0c03c121a3` builds `budget = RequestBudget::at(...)`, narrows it with `wire.admit(...)` (`[CITED] src/lib.rs:618-648@3d370d547b590c8bba59997752917e0c03c121a3`), computes `operation_end = budget.operation_deadline()`, and bounds lock wait via `queued_state(&shared, operation_end)` (`[CITED] src/ipc.rs:1075-1109@3d370d547b590c8bba59997752917e0c03c121a3`).
   - After dequeue, `handle_queued` rechecks `remaining(operation_end)` (`[CITED] src/ipc.rs:1300@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] src/ipc.rs:1318@3d370d547b590c8bba59997752917e0c03c121a3`) and sets the X11 cutoff via `crate::x11::deadline(operation_end)` (`[CITED] src/ipc.rs:1322@3d370d547b590c8bba59997752917e0c03c121a3`). Post-open reply checks `remaining(operation_end)` and rolls back if expired (`[CITED] src/ipc.rs:1783-1793@3d370d547b590c8bba59997752917e0c03c121a3`).
2. **Reset #1 — IPC dispatch to Authority:**
   - `[CITED] src/ipc.rs:1713@3d370d547b590c8bba59997752917e0c03c121a3` dispatches `_ => remaining(operation_end).and_then(|_| state.request(op))`. `with_request_budget` (`[CITED] src/authority.rs:207-217@3d370d547b590c8bba59997752917e0c03c121a3`) has 0 call sites in `src/ipc.rs`.
   - `Service::request` (`[CITED] src/authority.rs:5422-5430@3d370d547b590c8bba59997752917e0c03c121a3`) calls `AuthorityDeadline::admit(Kind::OwnedOpen)` (`:5427`) or `AuthorityDeadline::admit(Kind::Ordinary)` (`:5428`). With thread-local `DEADLINE` unset (`[CITED] src/authority.rs:60-63@3d370d547b590c8bba59997752917e0c03c121a3`), `admit` falls back to `AuthorityDeadline::new(RequestBudget::current(kind), false)` (`[CITED] src/authority.rs:173-179@3d370d547b590c8bba59997752917e0c03c121a3`), discarding elapsed queue time and any narrower wire budget.
3. **Reset #2 — Environment setup and Browser/Program open:**
   - `src/environment.rs` has no `construction_deadline` or authority-deadline lookup; every public open path mints a fresh `Instant::now()` deadline via `RequestBudget::current` (`[CITED] src/lib.rs:467-471@3d370d547b590c8bba59997752917e0c03c121a3`):
     - `open` (editor): `[CITED] src/environment.rs:4328@3d370d547b590c8bba59997752917e0c03c121a3` (`RequestBudget::current(Kind::Ordinary).operation_deadline()`).
     - `open_program_inner` (Program): `[CITED] src/environment.rs:4436@3d370d547b590c8bba59997752917e0c03c121a3` (`RequestBudget::current(Kind::Ordinary).operation_deadline()`).
     - `ProfileStartup::current` (`[CITED] src/environment.rs:45-50@3d370d547b590c8bba59997752917e0c03c121a3`, line `47`), called by `open_profile` (`[CITED] src/environment.rs:4980@3d370d547b590c8bba59997752917e0c03c121a3`), `open_fixture` (`[CITED] src/environment.rs:5119@3d370d547b590c8bba59997752917e0c03c121a3`), and `open_owned_browser` (`[CITED] src/environment.rs:5181@3d370d547b590c8bba59997752917e0c03c121a3`) before passing `startup` to `open_owned_browser_until` (`[CITED] src/environment.rs:5186-5198@3d370d547b590c8bba59997752917e0c03c121a3`).
   - Thus `open_owned_browser_until` (`:5198`, `:5221`, `:5233-5240`) enforces the freshly minted `startup.deadline`, not the queued request's `operation_end`.

### 3. Elapsed queue budget vs. documented child caps & adapter clock resets
- **Documented child caps:** `open` (`[CITED] src/environment.rs:4337@3d370d547b590c8bba59997752917e0c03c121a3`, `startup_span(6.0)`), `open_program_inner` (`[CITED] src/environment.rs:4618@3d370d547b590c8bba59997752917e0c03c121a3`, `startup_span(10.0)`), `bus` (`[CITED] src/environment.rs:4838@3d370d547b590c8bba59997752917e0c03c121a3`), and `secrets_route` (`[CITED] src/environment.rs:5318@3d370d547b590c8bba59997752917e0c03c121a3`) all clamp child waits with `deadline.min(Instant::now() + startup_span(...))`. Because `deadline` is reset post-queue, these child caps cannot exceed the reset `deadline`, but they **can exceed the original queued `operation_end`** on non-X11 stages (profile clone, display/bus/proxy startup, spawns) until X11 hits `operation_end` or `open_reply` rolls back.
- **Uncapped child wait:** `secrets_receipt` (`[CITED] src/environment.rs:5492-5496@3d370d547b590c8bba59997752917e0c03c121a3`) uses bare `Instant::now() + startup_span(4.0)` without `deadline.min(...)`, so it can exceed both the queued `operation_end` and the local `deadline`.
- **Python coordinator adapter (`standpoint/coordinator.py`):**
  - `_response_deadline(request)` (`[CITED] standpoint/coordinator.py:3327-3331@3d370d547b590c8bba59997752917e0c03c121a3`) preserves `request.started` captured at ingress (`[CITED] standpoint/coordinator.py:245@3d370d547b590c8bba59997752917e0c03c121a3`, `:261`, `:265`, `:273`, `:280`, `:316`, `:3527-3533`) and sets `deadline = started + (FACADE_SECONDS * scale)` (`15s * scale`, `:55`) or `started + timeout_ms / 1000`.
  - `_dispatch_request` (`[CITED] standpoint/coordinator.py:3526-3533@3d370d547b590c8bba59997752917e0c03c121a3`) and `_wait_original` (`[CITED] standpoint/coordinator.py:3366-3374@3d370d547b590c8bba59997752917e0c03c121a3`) use this facade deadline only to bound caller wait (`pending` on timeout).
  - `SessionActor.open` (`[CITED] standpoint/coordinator.py:1862-1940@3d370d547b590c8bba59997752917e0c03c121a3`, invoked from `_run` at `:3229-3230`) does not pass `request.deadline`, `timeout_ms`, or a wire budget to `open_program`/`open_browser`/Rust IPC. Consequently, Rust's fresh `RequestBudget::current` can exceed the coordinator's `_response_deadline` (notably when `timeout_ms < 12s * scale`, when `OwnedOpen` `115s` runs under a `15s * scale` facade deadline, or after coordinator-side delay before IPC entry), while Rust's post-queue `RequestBudget::current` in `authority`/`environment` can exceed the IPC request's own `operation_end`.

### 4. Immediate vs. queued-near-deadline comparison & test-coverage lookup
- **Immediate open vs. queued-near-deadline open:** For an unqueued open, `began ≈ dispatch_time`, so `operation_end` and the fresh `RequestBudget::current` coincide (modulo lock overhead and the `0.25S` authority completion reserve). For an open queued until `operation_end - ε` (`ε > 0` small), `remaining(operation_end)` passes at `[CITED] src/ipc.rs:1318@3d370d547b590c8bba59997752917e0c03c121a3` and `:1713`, after which non-X11 construction gets a fresh full `12s * scale` (`Ordinary`) or `115s` (`OwnedOpen`) budget instead of `ε`, performing doomed work until X11 expiry or post-open rollback at `:1784`.
- **Existing expiry tests do not discriminate this reset:**
  - `stalled_launch_queue_expires_before_dispatch` (`[CITED] src/ipc.rs:2176-2240@3d370d547b590c8bba59997752917e0c03c121a3`) asserts expiry *inside* the queue (`exhausted_phase == "queue"`, `:2227`), before dispatch.
  - `full_connect_queue_reuses_the_original_deadline` (`[CITED] src/ipc.rs:2243-2271@3d370d547b590c8bba59997752917e0c03c121a3`) tests `connect_until(&path, end)` on a full socket backlog (`:2258`, `:2266-2270`), not server-side queue-to-build propagation.
  - `post_queue_operation_expiry_reaches_the_client` (referenced in #39 from `v0.0.10`) is absent in `src/ipc.rs` at `3d370d547b590c8bba59997752917e0c03c121a3`.
  - `natp_expired_parent_prevents_display_bus_and_proxy_spawns` (`[CITED] src/environment.rs:6537-6564@3d370d547b590c8bba59997752917e0c03c121a3`) injects a manually zeroed `RequestBudget::current(Kind::OwnedOpen).limit(Duration::ZERO).operation_deadline()` directly into `private_display`/`bus`/`secrets_route` (`:6542-6552`), bypassing `ipc::handle_queued`, `authority::Service::request`, and `environment::open*`.
- **Discriminating assertion needed:** Hold `shared.data` until `operation_end - ε` (`0 < ε < build_duration`), release the lock for a queued open, and assert that non-X11 build stages fail at `operation_end` (not `operation_end + B`) with zero residual display/profile/process state and intact teardown/custody invariants.

### Run record
- `inputs=oguirado/Standpoint@3d370d547b590c8bba59997752917e0c03c121a3 (v0.0.17); src/ipc.rs; src/authority.rs; src/environment.rs; src/lib.rs; standpoint/coordinator.py; issue #39; discussion #53; discussion #67; ai-inbox (README.md, SCHEMA.md, rules/geminitask.md, INGESTED.jsonl)`
- `conclusion=keep #39 on v0.0.17 (3d370d547b590c8bba59997752917e0c03c121a3): queue-to-build deadline reset remains reachable in IPC->authority->environment dispatch, coordinator does not forward _response_deadline into Rust IPC, and no pinned test covers post-queue small-margin open dispatch`
- `evidence=[CITED] src/ipc.rs:46@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/ipc.rs:1259-1322@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/ipc.rs:1713@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/ipc.rs:1783-1793@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/ipc.rs:2176-2271@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/authority.rs:173-217@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/authority.rs:5422-5430@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/environment.rs:45-50@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/environment.rs:4328@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/environment.rs:4436@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/environment.rs:4618@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/environment.rs:4980@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/environment.rs:5119@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/environment.rs:5181-5198@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/environment.rs:5492-5496@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/environment.rs:6537-6564@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/lib.rs:467-491@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/coordinator.py:1862-1940@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/coordinator.py:3327-3374@3d370d547b590c8bba59997752917e0c03c121a3`
- `questions=none`

</details>
