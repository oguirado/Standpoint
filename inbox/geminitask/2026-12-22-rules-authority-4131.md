---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: gt-20261222-p700060-a1
key: rules-authority-4131
target: wiki
order: P700060
---

# Rules that refuse, stop input, or mark uncertain: `src/authority.rs` lines 4131–4606

Commit: `4b468c5291efde39b51033d6cfc61c14c48cd03c`  
Packet: `bench/packets/RULES-006.md` (`src/authority.rs`, lines 4131 to 4606)

## 1. Table of rules

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `ground_publication` | `"borrowed_read_only"` | `[CITED] src/authority.rs:4132@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.owned` is `None`. | no input at all | not stated | no |
| `ground_publication` | `"retired_session"` | `[CITED] src/authority.rs:4133@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.retired` is true. | no input at all | not stated | no |
| `ground_publication` | `"delivery_uncertain"` | `[CITED] src/authority.rs:4134@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.uncertain` is true. | no input at all | not stated | no |
| `ground_publication` | `"stale_frame"` | `[CITED] src/authority.rs:4145@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Neither `self.visual` nor `self.editor` holds a published frame. | no input at all | not stated | no |
| `ground_publication` | `"stale_frame"` | `[CITED] src/authority.rs:4155@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Frame id, sequence, xid, epochs, or grant do not match current state. | no input at all | not stated | no |
| `ground_publication` | `self.unobscured()?` | `[CITED] src/authority.rs:4157@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Target window fails `unobscured` check (literal defined outside slice). | no input at all | not stated | no |
| `ground_publication` | `"incomplete_ground_targets"` | `[CITED] src/authority.rs:4170@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Fixture element snapshot is truncated or has skipped frames. | no input at all | not stated | no |
| `ground_publication` | `"changed_ground_publication"` | `[CITED] src/authority.rs:4193@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Fixture elements changed between initial snapshot and combobox text readback. | no input at all | not stated | yes, CDP and combobox (`"The CDP text read"`, `src/authority.rs:4173`) |
| `ground_publication` | `"invalid_selector" \| "sensitive_text"` | `[CITED] src/authority.rs:4208@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Combobox text readback returns `invalid_selector` or `sensitive_text`; choice label is omitted. | no input at all | "The CDP text read checks editability and sensitivity before returning a label." (`src/authority.rs:4173-4174`) | yes, CDP and combobox (`"The CDP text read"`, `src/authority.rs:4173`) |
| `ground_publication` | `"ground_publication_limit"` | `[CITED] src/authority.rs:4216@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Serialized publication JSON exceeds `crate::ipc::result_room()`. | no input at all | not stated | no |
| `sample_with_ax` | `self.revoke_publication()` | `[CITED] src/authority.rs:4235@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `sample_frame` fails with `CHILD_DEADLINE` on a program or owned browser. | no input at all | not stated | no |
| `sample_with_ax` | `self.revoke()` | `[CITED] src/authority.rs:4237@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `sample_frame` fails with any error except `CHILD_DEADLINE` on program or owned browser. | no input at all | not stated | no |
| `sample_frame` | `authority_live()?` | `[CITED] src/authority.rs:4250@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails at start of frame sampling. | no input at all | not stated | no |
| `sample_frame` | `authority_live()?` | `[CITED] src/authority.rs:4274@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails after `editor.capture_probe`. | no input at all | not stated | no |
| `sample_frame` | `x11::unobscured(&self.x, &w)?` | `[CITED] src/authority.rs:4290@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Target X11 window fails unobscured check inside capture closure. | no input at all | not stated | yes, X11 |
| `sample_frame` | `"late_frame"` | `[CITED] src/authority.rs:4295@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Display lock revision differs from program focus revision before pixel capture. | no input at all | not stated | no |
| `sample_frame` | `d.idle()?` | `[CITED] src/authority.rs:4297@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Display lock is not idle on a non-passive program capture. | no input at all | not stated | no |
| `sample_frame` | `p.pixels(&self.x, &w, owned)?` | `[CITED] src/authority.rs:4301@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Program pixel ownership check fails while X11 server is grabbed. | no input at all | not stated | yes, X11 |
| `sample_frame` | `"unjoined_effect"` | `[CITED] src/authority.rs:4309@4b468c5291efde39b51033d6cfc61c14c48cd03c` | A modal popup from the same program sits above target window. | no input at all | not stated | yes, modal popup (`x11::modal_above` / `x11::program_popups`, `src/authority.rs:4304-4305`) |
| `sample_frame` | `x11::unobscured(&self.x, &w)?` | `[CITED] src/authority.rs:4326@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Target X11 window fails unobscured check immediately after capture. | no input at all | not stated | yes, X11 |
| `sample_frame` | `require_child_room(Duration::from_secs(2))?` | `[CITED] src/authority.rs:4338@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Remaining child deadline is under 2 seconds before view capture. | no input at all | not stated | no |
| `sample_frame` | `require_child_room(Duration::from_secs(2))?` | `[CITED] src/authority.rs:4344@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Remaining child deadline is under 2 seconds before fixture visual capture. | no input at all | "Settle polls inside `Visual::execute` run with `visual` taken and bind no document." (`src/authority.rs:4342`) | no |
| `sample_frame` | `b.publication = None` | `[CITED] src/authority.rs:4354@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Runs unconditionally at start of non-passive owned browser capture. | no input at all | not stated | no |
| `sample_frame` | `require_child_room(Duration::from_secs(2))?` | `[CITED] src/authority.rs:4358@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Remaining child deadline is under 2 seconds when `self.visual` is `None`. | no input at all | "Visual settlement has already spent the grant and retains its minimum budget for the successor proof." (`src/authority.rs:4356-4357`) | no |
| `sample_frame` | `"stale_browser_target"` | `[CITED] src/authority.rs:4389@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Open browser dialog after pixel capture differs from dialog before capture. | no input at all | not stated | yes, browser dialog (`check_owned_dialog`, `src/authority.rs:4387`) |
| `sample_frame` | `b.port.check_owned_document(surface.0, surface.1, surface.2, &before)?` | `[CITED] src/authority.rs:4404@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Owned browser document check fails after pixel capture. | no input at all | not stated | no |
| `sample_frame` | `same_publication((g, c), (self.geometry, self.control))?` | `[CITED] src/authority.rs:4424@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Geometry or control epoch changed during capture. | no input at all | not stated | no |
| `sample_frame` | `authority_live()?` | `[CITED] src/authority.rs:4438@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails after post-capture `program_edit.probe` and `join`. | no input at all | not stated | no |
| `sample_frame` | `ProgramAx::failed` | `[CITED] src/authority.rs:4439@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Pre-capture probe, post-capture probe, or `ProgramEdit::join` fails. | no input at all | not stated | no |
| `sample_frame` | `"late_frame"` | `[CITED] src/authority.rs:4464@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Display revision or focus differs from program focus at publication. | no input at all | not stated | no |
| `sample_frame` | `d.idle()?` | `[CITED] src/authority.rs:4466@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Display lock is not idle at non-passive program publication. | no input at all | not stated | no |
| `sample_frame` | `same_publication((g, c), (self.geometry, self.control))?` | `[CITED] src/authority.rs:4477@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Geometry or control epoch changed after draining events during publication. | no input at all | not stated | no |
| `sample_frame` | `a.valid()?` | `[CITED] src/authority.rs:4479@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Active focus activation record fails validity check during publication. | no input at all | not stated | no |
| `sample_frame` | `"unjoined_effect"` | `[CITED] src/authority.rs:4482@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Activation cut is not `Destination` or X11 focus differs from `w.xid`. | no input at all | not stated | no |
| `sample_frame` | `p.pixels(x, &w, owned)?` | `[CITED] src/authority.rs:4486@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Program pixel ownership check fails again during publication grab. | no input at all | not stated | no |
| `sample_frame` | `own_popups(x, &w, owners)?` | `[CITED] src/authority.rs:4487@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Popup ownership check fails during publication grab. | no input at all | not stated | yes, popup (`own_popups`) |
| `sample_frame` | `"late_frame"` | `[CITED] src/authority.rs:4493@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Window title changed since capture when `program_ax` is joined. | no input at all | not stated | yes, X11 |
| `sample_frame` | `"late_frame"` | `[CITED] src/authority.rs:4496@4b468c5291efde39b51033d6cfc61c14c48cd03c` | X11 input focus changed during the publication grab. | no input at all | not stated | yes, X11 |
| `sample_frame` | `authority_live()?` | `[CITED] src/authority.rs:4499@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Authority liveness check fails immediately before incrementing frame sequence. | no input at all | not stated | no |
| `sample_frame` | `"sequence_exhausted"` | `[CITED] src/authority.rs:4507@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Frame or view sequence counter overflows on increment. | no input at all | not stated | no |
| `sample_frame` | `self.grant = Some((id.clone(), (g, c)))` skipped | `[CITED] src/authority.rs:4512@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Passive, uncertain, activation active, profile present, or provider present withholds grant. | no input at all | not stated | no |
| `sample_frame` | `editor.targets = None` | `[CITED] src/authority.rs:4578@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-passive capture publishes a new editor frame. | no input at all | not stated | no |

## 2. Duplicate or repeated checks (pairs of lines)

- **`authority_live()?`**: `(4250, 4274)`, `(4250, 4438)`, `(4250, 4499)`, `(4274, 4438)`, `(4274, 4499)`, `(4438, 4499)` — repeated across `sample_frame` phases.
- **`x11::unobscured(&self.x, &w)?`**: `(4290, 4326)` — checked inside `capture` closure before `x11::captured` and immediately after `capture()` in the fallback branch.
- **Display focus/revision vs. `p.focus` (`"late_frame"`)**: `(4295, 4464)` — checks `d.revision == p.focus.0` before capture, then `(d.revision, d.focus) == p.focus` before publication.
- **`d.idle()?`**: `(4297, 4466)` — checks display lock idle before capture and again before publication (when `!passive`).
- **`p.pixels(&self.x, &w, owned)?`**: `(4301, 4486)` — checks program pixel ownership during capture grab and again during publication grab.
- **`same_publication((g, c), (self.geometry, self.control))?`**: `(4424, 4477)` — checks geometry/control epoch immediately after capture and again after draining events in publication grab.
- **`check_owned_dialog(surface, &before)?`**: `(4366, 4387)` — reads open browser dialog before pixel capture and re-checks equality after capture (`"stale_browser_target"` at line 4389).
- **X11 input focus in publication grab**: `(4470, 4496)` — reads X11 input focus at grab start and checks it is unchanged at grab end (`"late_frame"`).
- **Frame publication freshness (`"stale_frame"`)**: `(4145, 4155)` — checks publication presence and then id/sequence/xid/epoch/grant match, both emitting `"stale_frame"`.
- **`require_child_room(Duration::from_secs(2))?`**: `(4338, 4344)`, `(4338, 4358)`, `(4344, 4358)` — same 2-second deadline floor across three mutually exclusive capture arms.

## 3. Count and line range

- **Row count:** 42
- **First line read:** 4131
- **Last line read:** 4606
