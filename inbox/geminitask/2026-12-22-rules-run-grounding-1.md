---
kind: doc
agent: geminitask
model: gemini
role: auditor
env: container-x86_64
run: gt-20261222-p700370-1951
key: rules-run-grounding-1
target: wiki
order: P700370
---

# P700370 — Refusals and unproved/uncertain states in `src/run_grounding.rs` (lines 1–900)

Source commit: `4b468c5291efde39b51033d6cfc61c14c48cd03c` (read via `bench/packets/RULES-037.md`).

## 1. Table of rules

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `Plane::new` | `"invalid_extent"` | `[CITED] src/run_grounding.rs:51-55@4b468c5291efde39b51033d6cfc61c14c48cd03c` | area outside `u16::MAX` bounds or expected byte length differs from `rgb.len()` | no input at all | "A narrow read may only answer a question wholly inside its actual extent." | no |
| `Plane::copy` | `"outside_frame"` | `[CITED] src/run_grounding.rs:65@4b468c5291efde39b51033d6cfc61c14c48cd03c` | requested copy rectangle is not wholly inside `self.area` | no input at all | "A narrow read may only answer a question wholly inside its actual extent." | no |
| `Template::new` | `"invalid_match"` | `[CITED] src/run_grounding.rs:108@4b468c5291efde39b51033d6cfc61c14c48cd03c` | locator variant is not `Locator::Match` | before input | not stated | no |
| `Template::new` | `"invalid_match"` | `[CITED] src/run_grounding.rs:111-120@4b468c5291efde39b51033d6cfc61c14c48cd03c` | source/search outside frame, source larger than search, offset outside source, or `await_ms == 0` | before input | not stated | no |
| `Template::new` | `"invalid_match"` | `[CITED] src/run_grounding.rs:142@4b468c5291efde39b51033d6cfc61c14c48cd03c` | no background color run exists in sampled pixels | before input | not stated | no |
| `Template::new` | `"invalid_match"` | `[CITED] src/run_grounding.rs:161@4b468c5291efde39b51033d6cfc61c14c48cd03c` | no probe row found in template bytes | before input | not stated | no |
| `Template::exact_at` | `"incomplete_search"` | `[CITED] src/run_grounding.rs:183-186@4b468c5291efde39b51033d6cfc61c14c48cd03c` | candidate area outside `image.area` or size differs from template source | before input | not stated | no |
| `Template::find` | `"incomplete_search"` | `[CITED] src/run_grounding.rs:203@4b468c5291efde39b51033d6cfc61c14c48cd03c` | search rectangle is not wholly inside `image.area` | before input | not stated | no |
| `Template::find` | `"match_timeout"` | `[CITED] src/run_grounding.rs:216@4b468c5291efde39b51033d6cfc61c14c48cd03c` | current time reached or passed `end` at start of row scan | before input | not stated | no |
| `Template::find` | `"match_timeout"` | `[CITED] src/run_grounding.rs:226@4b468c5291efde39b51033d6cfc61c14c48cd03c` | current time reached or passed `end` after `exact_at` comparison | before input | not stated | no |
| `Template::find` | `"ambiguous_target"` | `[CITED] src/run_grounding.rs:228@4b468c5291efde39b51033d6cfc61c14c48cd03c` | a second exact match is found after `hit` is already `Some` | before input | not stated | no |
| `Template::find` | `"match_timeout"` | `[CITED] src/run_grounding.rs:235@4b468c5291efde39b51033d6cfc61c14c48cd03c` | current time reached or passed `end` after scanning all rows | before input | not stated | no |
| `Template::resolve` | `"outside_frame"` | `[CITED] src/run_grounding.rs:242-247@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `hit` outside search, wrong `hit` size, or `effect` outside frame | before input | not stated | no |
| `Template::resolve` | `"outside_frame"` | `[CITED] src/run_grounding.rs:250@4b468c5291efde39b51033d6cfc61c14c48cd03c` | translated coordinate overflows or is negative for `u32` | before input | not stated | no |
| `Template::resolve` | `"outside_frame"` | `[CITED] src/run_grounding.rs:257@4b468c5291efde39b51033d6cfc61c14c48cd03c` | translated `region` is not wholly inside `self.frame` | before input | not stated | no |
| `SearchDamage::arm` | `Ok(None)` | `[CITED] src/run_grounding.rs:311-313@4b468c5291efde39b51033d6cfc61c14c48cd03c` | X server does not report the `DAMAGE` extension | no input at all | "Missing, stale, synthetic or dropped hints cannot remove any placement." | yes: `DAMAGE` X extension |
| `SearchDamage::arm` | `Ok(None)` | `[CITED] src/run_grounding.rs:319-321@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `DAMAGE` version reply length != 32 or major version != 1 | no input at all | "Missing, stale, synthetic or dropped hints cannot remove any placement." | yes: `DAMAGE` X extension |
| `SearchDamage::note` | `self.ordered = None` | `[CITED] src/run_grounding.rs:353@4b468c5291efde39b51033d6cfc61c14c48cd03c` | test-only ordered buffer reaches `ORDERED_LIMIT` (256) | no input at all | "ordered coverage is then lost, never assumed." | no |
| `read_pixels` | `"outside_frame"` | `[CITED] src/run_grounding.rs:405@4b468c5291efde39b51033d6cfc61c14c48cd03c` | requested capture `area` not wholly inside witness `(width, height)` | no input at all | not stated | no |
| `read_pixels` | `"outside_frame"` | `[CITED] src/run_grounding.rs:413@4b468c5291efde39b51033d6cfc61c14c48cd03c` | root-relative screen coordinate `base + delta` overflows `i16` | no input at all | "Browser publications are screen composites. A drawable read (or another grab) would change that contract." | yes: Browser |
| `read_pixels` | `"visual_mismatch"` | `[CITED] src/run_grounding.rs:427-430@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `get_image` reply depth or visual differs from screen root | no input at all | not stated | yes: Browser / X11 screen root |
| `read_pixels` | `"unsupported_layout"` | `[CITED] src/run_grounding.rs:435@4b468c5291efde39b51033d6cfc61c14c48cd03c` | no `pixmap_formats` entry matches `reply.depth` | no input at all | not stated | yes: Browser |
| `read_pixels` | `"unsupported_visual"` | `[CITED] src/run_grounding.rs:442@4b468c5291efde39b51033d6cfc61c14c48cd03c` | no visual entry in `allowed_depths` matches depth and visual id | no input at all | not stated | yes: Browser |
| `Receiver::read` | `"stale_browser_target"` | `[CITED] src/run_grounding.rs:479-482@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `b.owned_browser` is `Some` and `x11::browser_surface` is non-empty | before input | not stated | yes: browser (`owned_browser`) |
| `Receiver::read` | `x11::unobscured(&b.x, &b.w)?` | `[CITED] src/run_grounding.rs:484@4b468c5291efde39b51033d6cfc61c14c48cd03c` | non-browser window fails `x11::unobscured` check | before input | not stated | no |
| `Receiver::check` | `"stale_focus"` | `[CITED] src/run_grounding.rs:507@4b468c5291efde39b51033d6cfc61c14c48cd03c` | current focus window differs from recorded `self.focus` | before input | not stated | no |
| `Receiver::check` | `"stale_hover_receiver"` | `[CITED] src/run_grounding.rs:509@4b468c5291efde39b51033d6cfc61c14c48cd03c` | hit-test window at `point` differs from recorded `self.hit` | before input | not stated | no |
| `Receiver::check` | `"stale_geometry"` | `[CITED] src/run_grounding.rs:510@4b468c5291efde39b51033d6cfc61c14c48cd03c` | hit window geometry differs from recorded `self.geometry` | before input | not stated | no |
| `Pin::check` | `window.check()?` | `[CITED] src/run_grounding.rs:536@4b468c5291efde39b51033d6cfc61c14c48cd03c` | step window check fails (delegated) | before input | not stated | no |
| `Pin::check` | `"stale_frame"` | `[CITED] src/run_grounding.rs:537-543@4b468c5291efde39b51033d6cfc61c14c48cd03c` | frame id, sequence, control epoch, or deadline differs from pin | before input | not stated | no |
| `GuardCell::check` | `"stale_region"` | `[CITED] src/run_grounding.rs:568@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `live.area == self.area` and `live.rgb != self.expected` | before input | not stated | no |
| `GuardCell::check` | `"stale_region"` | `[CITED] src/run_grounding.rs:570@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `live.area != self.area` and copied region differs from `self.expected` | before input | not stated | no |
| `visual_cells` | `"stale_region"` | `[CITED] src/run_grounding.rs:605-608@4b468c5291efde39b51033d6cfc61c14c48cd03c` | fixed point after epoch advance not independent and overlaps prior effects | before input | "A dependent point cannot claim an earlier effect, by its proof box or by its click point alone." | no |
| `BrowserRegion::press` | `Ok(None)` | `[CITED] src/run_grounding.rs:672-674@4b468c5291efde39b51033d6cfc61c14c48cd03c` | pixels differ from `proof.before_rgb` or pressed point outside `region` | before input | "An unbound Browser click needs a prompt repaint under the pressed point, with the same surrounding pixels before the press and through settlement." | yes: Browser |
| `BrowserRegion::press` | `Ok(None)` | `[CITED] src/run_grounding.rs:676-678@4b468c5291efde39b51033d6cfc61c14c48cd03c` | padded `outer` equals `region`, leaving no perimeter border | before input | "with the same surrounding pixels before the press and through settlement." | yes: Browser |
| `BrowserRegion::press` | `Ok(None)` | `[CITED] src/run_grounding.rs:681@4b468c5291efde39b51033d6cfc61c14c48cd03c` | re-captured `outer` cropped to `region` differs from `pixels` | before input | "with the same surrounding pixels before the press and through settlement." | yes: Browser |
| `BrowserRegion::paint` | `Ok(None)` | `[CITED] src/run_grounding.rs:715-717@4b468c5291efde39b51033d6cfc61c14c48cd03c` | witness window, geometry counter, or control counter changed | after input | "An unbound Browser click needs a prompt repaint under the pressed point, with the same surrounding pixels before the press and through settlement." | yes: Browser |
| `BrowserRegion::paint` | `Ok(None)` | `[CITED] src/run_grounding.rs:719-721@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `x11::browser_surface` returns non-empty during repaint poll | after input | not stated | yes: Browser |
| `BrowserRegion::paint` | `Ok(None)` | `[CITED] src/run_grounding.rs:731-734@4b468c5291efde39b51033d6cfc61c14c48cd03c` | reached `cutoff` or surrounding perimeter digest changed | after input | "with the same surrounding pixels before the press and through settlement." | yes: Browser |
| `BrowserRegion::paint` | `"deadline" | CHILD_DEADLINE` | `[CITED] src/run_grounding.rs:740-742@4b468c5291efde39b51033d6cfc61c14c48cd03c` | capture returned `deadline` or `CHILD_DEADLINE` error | after input | not stated | yes: Browser |
| `BrowserRegion::paint` | `Ok(None)` (`_ => break`) | `[CITED] src/run_grounding.rs:743@4b468c5291efde39b51033d6cfc61c14c48cd03c` | capture returned any non-deadline error or `Ok(None)` | after input | not stated | yes: Browser |
| `BrowserRegion::paint` | `Ok(None)` (`break`) | `[CITED] src/run_grounding.rs:749-751@4b468c5291efde39b51033d6cfc61c14c48cd03c` | reached `cutoff` after change detected and `check_window` | after input | not stated | yes: Browser |
| `BrowserRegion::paint` | `Ok(None)` (`break`) | `[CITED] src/run_grounding.rs:758-760@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `settle_retry(cutoff)` returned false | after input | not stated | yes: Browser |
| `BrowserPaint::confirms` | `false` | `[CITED] src/run_grounding.rs:791-792@4b468c5291efde39b51033d6cfc61c14c48cd03c` | settled crop differs from `self.rgb` or perimeter digest changed | after input | "with the same surrounding pixels before the press and through settlement." | yes: Browser |
| `VisualGuard::confirms` | `false` | `[CITED] src/run_grounding.rs:810-815@4b468c5291efde39b51033d6cfc61c14c48cd03c` | crop equals before digest, or differs from recapture without key caret match | after input | "Only the native dwell can authorize this exception, after observing a bounded blink and independent content change on a Program chord. J cannot discover a new mask or enlarge the one proved by F and G." | yes: Program |
| `VisualGuard::admits` | `"stale_target"` | `[CITED] src/run_grounding.rs:842-849@4b468c5291efde39b51033d6cfc61c14c48cd03c` | proposal action, `focus_program`, frame, target, or region mismatches pin | before input | not stated | no |
| `VisualGuard::recheck` | `"stale_target"` | `[CITED] src/run_grounding.rs:887-890@4b468c5291efde39b51033d6cfc61c14c48cd03c` | template match in live frame no longer equals `Some(*hit)` | before input | not stated | no |

## 2. Pairs of lines that check the same thing twice

- `src/run_grounding.rs:216` and `src/run_grounding.rs:226` — `Template::find` checks `Instant::now() < end` (`"match_timeout"`).
- `src/run_grounding.rs:226` and `src/run_grounding.rs:235` — `Template::find` checks `Instant::now() < end` (`"match_timeout"`).
- `src/run_grounding.rs:183-186` and `src/run_grounding.rs:203` — `Template::exact_at` re-checks `contains(image.area, area)` inside `Template::find`, which already checked `contains(image.area, search)`.
- `src/run_grounding.rs:479-482` and `src/run_grounding.rs:719-721` — `Receiver::read` and `BrowserRegion::paint` both check `x11::browser_surface(&b.x, &b.w)?.is_empty()`.
- `src/run_grounding.rs:568` and `src/run_grounding.rs:570` — `GuardCell::check` checks byte equality against `self.expected` (`"stale_region"`) in both the exact-area fast path and the copy path.
- `src/run_grounding.rs:672` and `src/run_grounding.rs:681` — `BrowserRegion::press` compares `pixels` against `proof.before_rgb` and then re-captures `outer` to check `plane.copy(region)? == pixels`.
- `src/run_grounding.rs:731` and `src/run_grounding.rs:749` — `BrowserRegion::paint` checks `Instant::now() >= cutoff` twice in the same loop iteration (in addition to `Instant::now() < cutoff` at line 711).
- `src/run_grounding.rs:732` and `src/run_grounding.rs:792` — `BrowserRegion::paint` and `BrowserPaint::confirms` both compare `perimeter(plane, self.outer, self.region)` against `self.perimeter`.

## 3. Count and range

- **Row count:** 47
- **First line read:** 1
- **Last line read:** 900
