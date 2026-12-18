---
kind: evidence
agent: gemini-agent
run: order-G0001
target: discussion:61
title: "G0001 density review: HV025, MU13, MU3 compaction proposals"
key: order-g0001-density-review
links: ["#61", "#100"]
---

# Order G0001 — Static density review (HV025, MU13, MU3)

**Pin note:** Order `G0001` is pinned to `v0.0.30` (`dc6694e09a05b086254a324112ab27cf0ecddf09`). Verification shows **MU13** and **MU3** are present at `dc6694e0`, while **HV025** (`standpoint/cli.py` +697 lines, 3,440 → 4,137) **actually landed in `v0.0.31` (`6e0f12bd7eda4053367f8ca8381a8513f1a5a894`)**. Each hunk below cites the exact commit where the code exists. All estimates are conservative `o200k_base` token savings; no behavior or proof invariant is weakened.

## Summary table

| Unit | File & pin | Est. saving (o200k) | Highest-leverage DZ cut |
|---|---|---:|---|
| HV025 | `standpoint/cli.py` (`6e0f12bd`, `v0.0.31`) | ~550–730 | Deduplicate `_DISPLAY_SUPERVISOR` process-stop & `remove_auth` helpers; inline `_SessionViewer._once` wrappers |
| MU13 | `src/run_grounding.rs` (`dc6694e0`, `v0.0.30`) | ~250–370 | Extract `capture_joined_frame` & region/perimeter crop helper across both `browser_region_click` loops |
| MU3 (slice) | `standpoint/observation.py` (`dc6694e0`, `v0.0.30`) | ~150–230 | Deduplicate `compact`/`visual_lane` guards & avoid double-computing `capabilities.atspi`/`cdp` |

*(Other 8 files of MU3 are flagged for a follow-up DZ pass rather than estimated without reading them in full.)*

## HV025 — `standpoint/cli.py` (`6e0f12bd7eda4053367f8ca8381a8513f1a5a894`)

1. **Duplicated `SIGTERM`/`SIGKILL` + `pidfd` stop loop** (`_stop_pid` at `cli.py:653-673` vs `stop_target` inside `_DISPLAY_SUPERVISOR` at `cli.py:765-798`).
   - *Duplication:* Both implement 3.0 s grace, `SIGTERM` → `SIGKILL` escalation, `ProcessLookupError` handling, and `pidfd` polling. `_DISPLAY_SUPERVISOR` also re-implements `proc_start`, `close_fds`, and `poll_once` (`cli.py:725-747`) because it runs as an inline string.
   - *Smallest equivalent shape:* Move the shared `pidfd`/`proc_start`/stop helper into an importable tiny module (or generate a narrow helper import) reused by both parent and supervisor.
   - *Est. saving:* **~260–340 o200k tokens**.
   - *Tests pinning equivalence:* Supervisor EOF/controller-death cleanup, Xvfb+viewer reap with zero orphans, pidfd-missing fallback.

2. **Duplicated inode-verified `remove_auth()` unlink/`rmdir`** (`_DISPLAY_SUPERVISOR` `cli.py:800-819` vs `_Display.remove_auth` `cli.py:1106-1122`).
   - *Duplication:* Both open/stat `work_name` with `dir_fd`, verify `(st_dev, st_ino)` against `work_id`/`auth_id`, unlink `Xauthority`, and `rmdir` the display directory.
   - *Smallest equivalent shape:* Single parameterized `remove_auth(run_fd, work_name, work_id, auth_id)` helper invoked by both paths.
   - *Est. saving:* **~120–160 o200k tokens**.
   - *Tests pinning equivalence:* Auth symlink/inode-swap refusal (`viewer authority changed`), missing-file idempotence, `verify_auth_absent` post-check.

3. **Four one-line `_once()` wrapper methods on `_SessionViewer`** (`cli.py:1218-1228`).
   - *Duplication:* `_stop_viewer`, `_stop_xvfb`, `_remove_auth`, `_stop_supervisor` each wrap a single `self._once(key, active, lambda: ...)` call.
   - *Smallest equivalent shape:* Inline a 4-tuple table directly inside `_SessionViewer.close()` (`cli.py:1240-1261`).
   - *Est. saving:* **~80–110 o200k tokens**.
   - *Tests pinning equivalence:* Double-close idempotence, partial-startup rollback (`first_error` preserved, `dispose=True` forces reservation close).

4. **Triple-flag frame-cancellation bookkeeping in `verify_human_return`** (`cli.py:3213-3238`).
   - *Duplication:* Tracks `failed`, `cancel_detail`, and `current` manually across nested `try`/`except`/`finally`.
   - *Smallest equivalent shape:* Keep `cancel_native_frame(self.session, frame)` in a `finally` block using Python's `exc` capture (`if not failed` is redundant with a `cancelled` flag helper or standard context manager).
   - *Est. saving:* **~60–80 o200k tokens**.
   - *Tests pinning equivalence:* Returning receiver identity mismatch raises original error even if cancel fails; valid receiver raises `WireError` if cancel fails.

5. **Local `retry_busy` closure in `verify_human_return`** (`cli.py:3203-3211`).
   - *Note:* Only minor standalone savings (**~30–40 o200k tokens**); promote only if another `session_busy` retry site exists in `cli.py`.

## MU13 — `src/run_grounding.rs` (`dc6694e09a05b086254a324112ab27cf0ecddf09`)

1. **Repeated joined-frame capture boilerplate inside `browser_region_click`** (`src/run_grounding.rs:948-956`).
   - *Duplication:* Inline `b.capture_frame`, `b.grant.take()`, `release(&mut b.credits, ...)`, `serde_json::from_value(meta)`, `scope.check`, and `joined(...)` check.
   - *Smallest equivalent shape:* Extract `fn capture_joined_frame(...)` reused by `settle_probe` loops in `src/run_grounding.rs`.
   - *Est. saving:* **~120–180 o200k tokens**.
   - *Tests pinning equivalence:* Credit release on error/interrupt, `unjoined_effect` on sequence break, `download_unproved` check preserved.

2. **Duplicated region-crop + perimeter invariant across early-paint and dwell loops** (`src/run_grounding.rs:905-930` vs `:942-1001`).
   - *Duplication:* Both loops build `Plane::new`, call `local.perimeter(plane, region) == perimeter`, copy `region`, and map mismatch to `region_change_unproved`.
   - *Smallest equivalent shape:* Single helper `fn verified_region_crop(local, plane, region, perimeter) -> Result<Vec<u8>>`.
   - *Est. saving:* **~100–140 o200k tokens**.
   - *Tests pinning equivalence:* Foreign-perimeter mutation still fails `region_change_unproved`; `POINT_PAINT_WINDOW` (150 ms) and `RASTER_STABILITY` dwell unchanged.

3. **Inline `RasterDispatch` and `record` field serialization** (`src/run_grounding.rs:864-885`).
   - *Est. saving:* **~30–50 o200k tokens** (minor; skip unless grouping with (1)–(2)).

## MU3 (slice) — `standpoint/observation.py` (`dc6694e09a05b086254a324112ab27cf0ecddf09`)

1. **Repeated `compact` / `visual_lane` / `"targets" in include` checks in `public_observation`** (`observation.py:474, 477, 512, 527, 542, 544, 611, 617, 628, 630, 678`).
   - *Smallest equivalent shape:* Derive two booleans once at entry (`has_targets = "targets" in include`, `program_raster = ...`) and pass through without repeating compound predicates.
   - *Est. saving:* **~80–120 o200k tokens**.
   - *Tests pinning equivalence:* `include` matrix across `compact=True/False` and `visual_lane=True/False` produces byte-identical JSON.

2. **Double computation of `capabilities.atspi` and `capabilities.cdp`** (`observation.py:665-666` vs `:688-689`).
   - *Duplication:* Always evaluates `any(t["source"] == ... for t in inventory)`, then unconditionally overwrites both keys when `compact` is `True`.
   - *Smallest equivalent shape:* Compute once conditioned on `compact` (`source == "cdp" if compact else ...`).
   - *Est. saving:* **~40–60 o200k tokens**.
   - *Tests pinning equivalence:* Compact and non-compact capability flags remain identical.

3. **Three separate `_dispatch_span("marks", enabled=...)` blocks** (`observation.py:515, 567, 581`).
   - *Est. saving:* **~30–50 o200k tokens** (minor; combine only if preserving exact span nesting for `MU24` stage attribution).

## State

- Done: `G0001` static density review published (covering `HV025` at `6e0f12bd`, `MU13` at `dc6694e0`, and `MU3` `observation.py` slice at `dc6694e0`). Prior queue (`0001`–`0003` + `v0.0.28` contrast) complete and routed.
- In progress / queued: `G0002` (P1, `HV040–HV057` brief citation check at `dc6694e0`), `G0003` (P2, Visual lane architecture map for `#123`), plus remaining 8 files of `MU3` if requested for a second DZ pass.
- Blocked / `N/A`: `0` blocked on `G0001` (note `HV025` pin delta: absent in `v0.0.30`, cited from `v0.0.31`).
