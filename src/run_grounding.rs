//! Run-local grounding. Only the binding's writer can issue or spend a private
//! publication. The issued observation anchors templates and the first input.
//! A settled input hands its independently confirmed publication to the next.
use super::*;
use crate::{
    atspi::run_ax as ax,
    cdp::current_control,
    run_protocol::{
        Action as RunAction, Anchor, Expect, Locator, Predicate, Receipt, Rect, Relation, Step,
        StepStatus,
    },
    run_reactor::{Probe, Source, Watermark},
};
use atspi_common::{RelationType, Role};
use std::io::IoSlice;

type Pixel = (u16, u16);

fn contains(outer: Rect, inner: Rect) -> bool {
    inner.w > 0
        && inner.h > 0
        && inner
            .x
            .checked_sub(outer.x)
            .is_some_and(|x| x.checked_add(inner.w).is_some_and(|r| r <= outer.w))
        && inner
            .y
            .checked_sub(outer.y)
            .is_some_and(|y| y.checked_add(inner.h).is_some_and(|b| b <= outer.h))
}

fn extent(w: u16, h: u16) -> Rect {
    Rect {
        x: 0,
        y: 0,
        w: w.into(),
        h: h.into(),
    }
}

/// A checked, tightly packed RGB rectangle, in observation coordinates. A
/// narrow read may only answer a question wholly inside its actual extent.
#[derive(Clone, Copy)]
pub(super) struct Plane<'a> {
    area: Rect,
    rgb: &'a [u8],
}

impl<'a> Plane<'a> {
    pub(super) fn new(area: Rect, rgb: &'a [u8]) -> Result<Self> {
        require(
            contains(extent(u16::MAX, u16::MAX), area)
                && frame::extent(area.w as u16, area.h as u16)? == rgb.len(),
            "invalid_extent",
        )?;
        Ok(Self { area, rgb })
    }

    fn row(self, x: u32, y: u32, w: u32) -> &'a [u8] {
        let start = ((y - self.area.y) * self.area.w + (x - self.area.x)) as usize * 3;
        &self.rgb[start..start + w as usize * 3]
    }

    fn copy(self, area: Rect) -> Result<Vec<u8>> {
        require(contains(self.area, area), "outside_frame")?;
        let mut bytes = Vec::with_capacity(area.w as usize * area.h as usize * 3);
        for y in area.y..area.y + area.h {
            bytes.extend_from_slice(self.row(area.x, y, area.w));
        }
        Ok(bytes)
    }
}

/// Horspool on one discriminating RGB row. The jump table is just a filter:
/// collisions shorten a jump, and only complete byte equality can produce a hit.
pub(super) struct Template {
    frame: Rect,
    source: Rect,
    search: Rect,
    offset: (u32, u32),
    bytes: Vec<u8>,
    probe: u32,
    prefix: usize,
    background: [u8; 3],
    skip: [u16; 257],
    wait: Duration,
}

fn bucket(pixel: &[u8], background: [u8; 3]) -> usize {
    // Keep an unrelated colour from shortening every jump on a flat
    // background. All other collisions still take the shorter safe jump.
    if pixel == background {
        256
    } else {
        (pixel[0] ^ pixel[1].rotate_left(3) ^ pixel[2].rotate_left(5)) as usize
    }
}

impl Template {
    pub(super) fn new(frame: Plane<'_>, locator: &Locator) -> Result<Self> {
        let Locator::Match {
            r#ref,
            search,
            offset,
            await_ms,
        } = locator
        else {
            return Err(Fault::refuse("invalid_match"));
        };
        let source = r#ref.r#box;
        require(
            contains(frame.area, source)
                && contains(frame.area, *search)
                && source.w <= search.w
                && source.h <= search.h
                && offset.x < source.w
                && offset.y < source.h
                && *await_ms > 0,
            "invalid_match",
        )?;
        let bytes = frame.copy(source)?;
        let stride = source.w as usize * 3;
        // A rounded corner can end in several background pixels. Using
        // that row verbatim makes the search advance one pixel at a time
        // over every blank line. Sample only to choose a useful row and
        // prefix. The skip distances below use its actual RGB bytes.
        let mut samples = Vec::with_capacity(32 * 32);
        for y in (search.y..search.y + search.h).step_by(search.h.div_ceil(32) as usize) {
            let row = frame.row(search.x, y, search.w);
            samples.extend(
                row.as_chunks::<3>()
                    .0
                    .iter()
                    .step_by(search.w.div_ceil(32) as usize)
                    .copied(),
            );
        }
        samples.sort_unstable();
        let background = samples
            .chunk_by(|a, b| a == b)
            .max_by_key(|run| run.len())
            .ok_or_else(|| Fault::refuse("invalid_match"))?[0];
        let (probe, len, _) = bytes
            .chunks_exact(stride)
            .enumerate()
            .map(|(i, row)| {
                let pixels = row.as_chunks::<3>().0;
                let len = pixels
                    .iter()
                    .rposition(|p| *p != background)
                    .map_or(pixels.len(), |last| last + 1);
                let run = pixels[..len]
                    .iter()
                    .rev()
                    .take_while(|p| **p != background)
                    .count();
                let transitions = pixels.windows(2).filter(|pair| pair[0] != pair[1]).count();
                (i, len, (run, transitions))
            })
            .max_by_key(|&(_, _, score)| score)
            .ok_or_else(|| Fault::refuse("invalid_match"))?;
        let prefix = len * 3;
        let mut skip = [len as u16; 257];
        let anchor = &bytes[probe * stride..probe * stride + prefix];
        for (i, pixel) in anchor[..prefix - 3].as_chunks::<3>().0.iter().enumerate() {
            skip[bucket(pixel, background)] = (len - 1 - i) as u16;
        }
        Ok(Self {
            frame: frame.area,
            source,
            search: *search,
            offset: (offset.x, offset.y),
            bytes,
            probe: probe as u32,
            prefix,
            background,
            skip,
            wait: Duration::from_millis((*await_ms).into()),
        })
    }

    fn exact_at(&self, image: Plane<'_>, area: Rect) -> Result<bool> {
        require(
            contains(image.area, area) && (area.w, area.h) == (self.source.w, self.source.h),
            "incomplete_search",
        )?;
        Ok(self
            .bytes
            .chunks_exact(area.w as usize * 3)
            .enumerate()
            .all(|(dy, expected)| image.row(area.x, area.y + dy as u32, area.w) == expected))
    }

    /// The dirty rectangle only selects the first scan line. In particular
    /// the wraparound pass still tests placements outside and straddling it.
    pub(super) fn find(
        &self,
        image: Plane<'_>,
        dirty: Option<Rect>,
        end: Instant,
    ) -> Result<Option<Rect>> {
        let search = self.search;
        require(contains(image.area, search), "incomplete_search")?;
        let Rect { w, h, .. } = self.source;
        let x_end = search.x + search.w - w;
        let y_end = search.y + search.h - h;
        let first = dirty
            .filter(|d| contains(self.frame, *d))
            .map_or(search.y, |d| d.y.clamp(search.y, y_end));
        let stride = w as usize * 3;
        let start = self.probe as usize * stride;
        let probe = &self.bytes[start..start + self.prefix];
        let tail = &probe[self.prefix - 3..];
        let mut hit = None;
        for y in (first..=y_end).chain(search.y..first) {
            require(Instant::now() < end, "match_timeout")?;
            let row = image.row(search.x, y + self.probe, search.w);
            let mut x = search.x;
            while x <= x_end {
                let left = (x - search.x) as usize * 3;
                let right = left + self.prefix;
                let last = &row[right - 3..right];
                if last == tail && &row[left..right] == probe {
                    let at = Rect { x, y, w, h };
                    let matched = self.exact_at(image, at)?;
                    require(Instant::now() < end, "match_timeout")?;
                    if matched {
                        require(hit.is_none(), "ambiguous_target")?;
                        hit = Some(at);
                    }
                }
                x += u32::from(self.skip[bucket(last, self.background)]);
            }
        }
        require(Instant::now() < end, "match_timeout")?;
        Ok(hit)
    }

    /// Translate the issued expectation once, preserving its displacement
    /// from ref.box. This is independent of the click offset inside the box.
    pub(super) fn resolve(&self, hit: Rect, effect: Rect) -> Result<(Pixel, Rect)> {
        require(
            contains(self.search, hit)
                && (hit.w, hit.h) == (self.source.w, self.source.h)
                && contains(self.frame, effect),
            "outside_frame",
        )?;
        let translate = |v, from, to| {
            u32::try_from(i64::from(v) - i64::from(from) + i64::from(to))
                .map_err(|_| Fault::refuse("outside_frame"))
        };
        let region = Rect {
            x: translate(effect.x, self.source.x, hit.x)?,
            y: translate(effect.y, self.source.y, hit.y)?,
            ..effect
        };
        require(contains(self.frame, region), "outside_frame")?;
        Ok((
            (
                (hit.x + self.offset.0) as u16,
                (hit.y + self.offset.1) as u16,
            ),
            region,
        ))
    }
}

// A whole-drawable RawRectangles subscription. Use the existing X reader,
// including drains done inside capture, so structural events stay ordered.
// Missing, stale, synthetic or dropped hints cannot remove any placement.
pub(super) struct SearchDamage {
    x: Arc<X>,
    opcode: u8,
    event: u8,
    drawable: u32,
    id: u32,
    dirty: Option<Rect>,
}
impl SearchDamage {
    fn request<const N: usize>(opcode: u8, minor: u8, word: u32) -> [u8; N] {
        let mut bytes = [0; N];
        bytes[..2].copy_from_slice(&[opcode, minor]);
        bytes[2..4].copy_from_slice(&((N / 4) as u16).to_ne_bytes());
        bytes[4..8].copy_from_slice(&word.to_ne_bytes());
        bytes
    }

    fn arm(x: &Arc<X>, drawable: u32) -> Result<Option<Self>> {
        let Some(info) = x.extension_information("DAMAGE")? else {
            return Ok(None);
        };
        let opcode = info.major_opcode;
        let version = Self::request::<12>(opcode, 0, 1);
        let reply = x
            .send_request_with_reply::<u8>(&[IoSlice::new(&version)], vec![])?
            .raw_reply()?;
        if reply.len() != 32 || reply[8..12] != 1u32.to_ne_bytes() {
            return Ok(None);
        }
        let id = x.generate_id().map_err(Fault::runtime)?;
        let mut create = Self::request::<16>(opcode, 1, id);
        create[8..12].copy_from_slice(&drawable.to_ne_bytes());
        x.send_request_without_reply(&[IoSlice::new(&create)], vec![])?
            .check()?;
        Ok(Some(Self {
            x: Arc::clone(x),
            opcode,
            event: info.first_event,
            drawable,
            id,
            dirty: None,
        }))
    }

    pub(super) fn note(&mut self, event: &Event) {
        if let Event::Unknown(bytes) = event
            && bytes.len() == 32
            && bytes[0] == self.event
            && bytes[1] & 0x7f == 0
            && bytes[4..8] == self.drawable.to_ne_bytes()
            && bytes[8..12] == self.id.to_ne_bytes()
        {
            let at = |i| u32::from(u16::from_ne_bytes([bytes[i], bytes[i + 1]]));
            self.dirty = Some(Rect {
                x: at(16),
                y: at(18),
                w: at(20),
                h: at(22),
            });
        }
    }
}

impl Drop for SearchDamage {
    fn drop(&mut self) {
        let destroy = Self::request::<8>(self.opcode, 2, self.id);
        if let Ok(cookie) = self
            .x
            .send_request_without_reply(&[IoSlice::new(&destroy)], vec![])
        {
            cookie.ignore_error();
        }
    }
}

fn tuple(r: Rect) -> (u16, u16, u16, u16) {
    (r.x as u16, r.y as u16, r.w as u16, r.h as u16)
}

fn union(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    Rect {
        x,
        y,
        w: (a.x + a.w).max(b.x + b.w) - x,
        h: (a.y + a.h).max(b.y + b.h) - y,
    }
}

fn padded(r: Rect, frame: Rect, pad: u32) -> Rect {
    let (x, y) = (r.x.saturating_sub(pad), r.y.saturating_sub(pad));
    Rect {
        x,
        y,
        w: (r.x + r.w + pad).min(frame.w) - x,
        h: (r.y + r.h + pad).min(frame.h) - y,
    }
}

/// Called with the server already grabbed. `picture` is the drawable of the publication.
fn read_pixels(x: &X, picture: &Witness, area: Rect) -> Result<Vec<u8>> {
    require(
        contains(extent(picture.width, picture.height), area),
        "outside_frame",
    )?;
    x11::captured_region(x, picture, tuple(area))
}

#[derive(Default, Debug, Clone, Copy)]
pub(super) struct Trace {
    pub full: u32,
    pub narrow: u32,
    pub field_reads: u32,
    pub walks: u32,
    pub reused: u32,
    pub damage_hints: u32,
    pub successor_ns: u64,
}

struct Receiver {
    hit: x11::Hit,
    geometry: Vec<[i32; 5]>,
    focus: u32,
}

impl Receiver {
    fn read(b: &Binding, point: Pixel) -> Result<Self> {
        x11::grabbed(&b.x, || {
            if b.owned_browser.is_some() {
                require(
                    x11::browser_surface(&b.x, &b.w)?.is_empty(),
                    "stale_browser_target",
                )?;
            } else {
                x11::unobscured(&b.x, &b.w)?;
            }
            let hit = x11::program_hit(&b.x, &b.seen.picture, point.0, point.1, |pid| {
                b.program.as_ref().map_or(pid == b.w.pid, |p| p.owned(pid))
            })?;
            Ok(Self {
                geometry: hit.geometry(&b.x)?,
                hit,
                focus: x11::focus(&b.x, b.w.xid)?,
            })
        })
    }

    fn check(
        &self,
        x: &X,
        w: &Witness,
        point: Pixel,
        focus: u32,
        owned: impl Fn(u32) -> bool,
    ) -> Result<()> {
        require(focus == self.focus, "stale_focus")?;
        let hit = x11::program_hit(x, w, point.0, point.1, owned)?;
        require(hit == self.hit, "stale_hover_receiver")?;
        require(hit.geometry(x)? == self.geometry, "stale_geometry")
    }
}

struct Pin {
    frame: String,
    sequence: u64,
    epoch: u64,
    action: String,
    expectation: String,
    end: Instant,
}

impl Pin {
    fn new(frame: &Frame, step: &Step, window: &StepWindow<'_>) -> Result<Self> {
        Ok(Self {
            frame: frame.frame_id.clone(),
            sequence: frame.sequence,
            epoch: frame.control_epoch,
            action: step.action_digest()?,
            expectation: step.expectation_digest()?,
            end: window.deadline(),
        })
    }

    fn check(&self, frame: &Frame, window: &StepWindow<'_>) -> Result<()> {
        window.check()?;
        require(
            self.frame == frame.frame_id
                && self.sequence == frame.sequence
                && self.epoch == frame.control_epoch
                && window.deadline() == self.end,
            "stale_frame",
        )
    }
}

#[cfg(test)]
pub(super) enum GuardPhase {
    BeforeMotion,
    AfterHover,
    Text,
}

#[cfg(test)]
pub(super) struct GuardCell {
    pub(super) area: Rect,
    expected: Vec<u8>,
}

#[cfg(test)]
impl GuardCell {
    fn new(frame: Plane<'_>, area: Rect) -> Result<Self> {
        Ok(Self {
            area,
            expected: frame.copy(area)?,
        })
    }

    pub(super) fn check_with_caret(
        &self,
        live: Plane<'_>,
        caret: Option<x11::SurfaceRect>,
    ) -> Result<()> {
        let cropped;
        let pixels = if live.area == self.area {
            live.rgb
        } else {
            cropped = live.copy(self.area)?;
            &cropped
        };
        require(
            CaretRegion::holds(&self.expected, pixels, tuple(self.area), caret),
            "stale_region",
        )
    }

    #[allow(dead_code)] // Private Lab overlay.
    pub(super) fn check(&self, live: Plane<'_>) -> Result<()> {
        self.check_with_caret(live, None)
    }
}

#[cfg(test)]
#[allow(dead_code)] // Private Lab overlay.
pub(super) fn visual_cells(
    issued: &VisualPublication,
    current: &VisualPublication,
    effects: &[Rect],
    step: &Step,
    point: Pixel,
    region: Rect,
) -> Result<(GuardCell, Option<GuardCell>)> {
    visual_cells_with_caret(issued, current, effects, step, point, region, None)
}

#[cfg(test)]
fn visual_cells_with_caret(
    issued: &VisualPublication,
    current: &VisualPublication,
    effects: &[Rect],
    step: &Step,
    point: Pixel,
    region: Rect,
    caret: Option<x11::SurfaceRect>,
) -> Result<(GuardCell, Option<GuardCell>)> {
    let area = extent(issued.0.width, issued.0.height);
    let pixels = Plane::new(area, &current.1)?;
    let target = Rect {
        x: point.0.into(),
        y: point.1.into(),
        w: 1,
        h: 1,
    };
    let fixed = matches!(step.target, Some(Locator::Point { .. }));
    // A read alone cannot rebase a point. Only committed() reopens the
    // writer after an input advances the epoch, retaining its final J.
    if fixed && current.0.control_epoch > issued.0.control_epoch {
        // A dependent point cannot claim an earlier effect, by its proof box
        // or by its click point alone. Adjacent half-open boxes are disjoint,
        // even if their old padding intersected.
        let claims = |probe: Rect| {
            effects.iter().any(|r| {
                r.x < probe.x + probe.w
                    && probe.x < r.x + r.w
                    && r.y < probe.y + probe.h
                    && probe.y < r.y + r.h
            })
        };
        require(
            step.independent == Some(true)
                || matches!(step.expect, Some(Expect::InferredRegion { .. }))
                || !(claims(region) || claims(target)),
            "stale_region",
        )?;
        // Never guard the intervening pixels when a point is outside its
        // proof box. Both reads still happen under the same X server grab.
        let anchor = (!contains(region, target))
            .then(|| GuardCell::new(pixels, target))
            .transpose()?;
        return Ok((GuardCell::new(pixels, region)?, anchor));
    }
    let cell = GuardCell::new(pixels, padded(union(region, target), area, 1))?;
    if fixed {
        cell.check_with_caret(Plane::new(area, &issued.1)?, caret)?;
    }
    Ok((cell, None))
}

/// A non-cloneable placement of a Lab lane, bound to one publication and deadline. It is
/// checked in both grabs, including when a hover witness falls back to dwell.
#[cfg(test)]
pub(super) struct VisualGuard<'s> {
    pin: Pin,
    pub point: Pixel,
    pub region: Rect,
    action: &'s RunAction,
    receiver: Receiver,
    cell: GuardCell,
    anchor: Option<GuardCell>,
    matched: Option<(Template, Rect)>,
    text_bounds: Option<x11::SurfaceRect>,
    pub(super) caret: Cell<Option<CaretRegion>>,
    full: Cell<u32>,
    narrow: Cell<u32>,
}

const POINT_PAINT_WINDOW: Duration = Duration::from_millis(150);

/// How far a control paints its outline inside its box.
const INSET: i64 = 8;

/// The box of the smallest listed control under a point.
pub(super) fn clicked_control(listed: &[BrowserField], (x, y): Pixel) -> Option<x11::SurfaceRect> {
    let boxes = listed.iter().map(BrowserField::bounds);
    boxes
        .filter(|&c| x11::covers(c, [x.into(), y.into()]))
        .min_by_key(|[l, t, r, b]| (r - l) * (b - t))
}

/// How much of its top and bottom edge a control shows. A cover hides it.
fn edge(plane: Plane<'_>, [l, t, r, b]: x11::SurfaceRect) -> usize {
    let Rect { x, y, w, h } = plane.area;
    let area = [x, y, x + w, y + h].map(i64::from);
    // From the pixel outside to the third one inside.
    let sides = [[t - 1, t, t + 1, t + 2], [b, b - 1, b - 2, b - 3]];
    let across = |x: i64, side: [i64; 4]| {
        side.map(|y| x11::covers(area, [x, y]).then(|| plane.row(x as u32, y as u32, 1)))
    };
    let places = (l..r).flat_map(|x| sides.map(|side| (x, side)));
    places
        .filter(|&(x, side)| {
            let line = across(x, side);
            // An edge goes on along the side. The strokes of a text do not.
            line == across(x + 1, side) && line.iter().any(|at| at.is_some() && *at != line[1])
        })
        .count()
}

/// Whether an area of a region shows another text or mark between two pictures.
/// Hover, press and focus outline a control, and give each colour a new one.
pub(super) fn reshaped(
    (x, y, w, _): (u16, u16, u16, u16),
    inner: x11::SurfaceRect,
    from: &[u8],
    to: &[u8],
) -> bool {
    let w = usize::from(w);
    let pixels = || {
        let pairs = from.as_chunks::<3>().0.iter().zip(to.as_chunks::<3>().0);
        pairs.enumerate().filter_map(move |(i, (&a, &b))| {
            let at = [i64::from(x) + (i % w) as i64, i64::from(y) + (i / w) as i64];
            x11::covers(inner, at).then_some((at, a, b))
        })
    };
    let mut pairs = HashMap::new();
    for (_, a, b) in pixels() {
        *pairs.entry((a, b)).or_insert(0) += 1;
    }
    // What most pixels of one colour became, and what they were.
    let mut most = HashMap::new();
    for ((a, b), count) in pairs {
        for (key, other) in [((true, a), b), ((false, b), a)] {
            let known = most.entry(key).or_insert((count, other));
            *known = (*known).max((count, other));
        }
    }
    // Chrome can draw the edge of a letter a little differently.
    let alike = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 16);
    let (mut count, mut l, mut t, mut r, mut b) = (0, i64::MAX, i64::MAX, 0, 0);
    for ([x, y], from, to) in pixels() {
        let paint = alike(most[&(true, from)].1, to) && alike(most[&(false, to)].1, from);
        if from != to && !paint {
            (l, t, r, b) = (l.min(x), t.min(y), r.max(x), b.max(y));
            count += 1;
        }
    }
    count >= 9 && r - l > 1 && b - t > 1
}

/// An unbound Browser click needs a prompt answer that holds. A listed control
/// must itself show a new shape. Elsewhere the page must repaint under the
/// pressed point, inside surrounding pixels that never change.
pub(super) struct BrowserRegion {
    region: Rect,
    outer: Rect,
    point: Pixel,
    control: Option<x11::SurfaceRect>,
    /// The region right before the press, after the hover.
    pressed: Vec<u8>,
    /// How much of its edge the control showed then.
    edge: usize,
    perimeter: String,
    pressed_ns: u64,
}

impl BrowserRegion {
    pub(super) fn press(
        x: &X,
        w: &Witness,
        proof: &RasterProof,
        control: Option<x11::SurfaceRect>,
        point: Pixel,
        pixels: &[u8],
        caret: Option<x11::SurfaceRect>,
    ) -> Result<Option<Self>> {
        let (left, top, width, height) = proof.region;
        let region = Rect {
            x: left.into(),
            y: top.into(),
            w: width.into(),
            h: height.into(),
        };
        let point_box = Rect {
            x: point.0.into(),
            y: point.1.into(),
            w: 1,
            h: 1,
        };
        if control.is_none() && !CaretRegion::holds(&proof.before_rgb, pixels, proof.region, caret)
            || !contains(region, point_box)
        {
            return Ok(None);
        }
        let window = extent(w.width, w.height);
        let outer = padded(region, window, 1);
        if outer == region {
            return Ok(None);
        }
        let seen = control.map_or(outer, |edges| {
            let [x, y, right, bottom] = edges.map(|at| at.max(0) as u32);
            let (w, h) = (right - x, bottom - y);
            union(outer, padded(Rect { x, y, w, h }, window, 1))
        });
        let bytes = timed("observe_capture", || read_pixels(x, w, seen))?;
        let plane = Plane::new(seen, &bytes)?;
        let press = Self {
            region,
            outer,
            point,
            control,
            pressed: pixels.to_vec(),
            edge: control.map_or(0, |control| edge(plane, control)),
            perimeter: perimeter(plane, outer, region),
            pressed_ns: crate::action::mono_ns(),
        };
        let still = match (control, &*proof.hover_tail.borrow()) {
            // The colours of a hover can still fade here.
            (Some(control), RasterHoverTail::Sample(tail)) => {
                !press.reshaped(control, tail, pixels)
                    || CaretRegion::holds(tail, pixels, proof.region, caret)
            }
            (None, RasterHoverTail::Sample(tail)) => {
                proof.hover_clean(Some(pixels))
                    || CaretRegion::holds(tail, pixels, proof.region, caret)
            }
            _ => proof.hover_clean(Some(pixels)),
        };
        Ok(
            (still && CaretRegion::holds(pixels, &plane.copy(region)?, proof.region, caret))
                .then_some(press),
        )
    }

    /// Whether a control shows another text or mark between two pictures.
    fn reshaped(&self, [l, t, r, b]: x11::SurfaceRect, from: &[u8], to: &[u8]) -> bool {
        let inset = INSET.min((r - l).min(b - t) / 4);
        let inner = [l + inset, t + inset, r - inset, b - inset];
        reshaped(tuple(self.region), inner, from, to)
    }

    pub(super) fn paint(
        self,
        b: &mut Binding,
        proof: &RasterProof,
        gesture: &Gesture,
        window: std::ops::Range<Instant>,
        witness: (&Witness, u64, u64),
        step: Option<&StepWindow<'_>>,
    ) -> Result<Option<BrowserPaint>> {
        let cutoff = (window.start + POINT_PAINT_WINDOW).min(window.end);
        let (source, geometry, control) = witness;
        let check_window = || {
            step.map_or(Ok(()), StepWindow::check)?;
            authority_live()
        };
        let (x, y) = (u32::from(self.point.0), u32::from(self.point.1));
        let offset = ((y - self.region.y) as usize * self.region.w as usize
            + (x - self.region.x) as usize)
            * 3;
        while Instant::now() < cutoff {
            check_window()?;
            let capture = (|| {
                b.refresh()?;
                if b.w != *source || (b.geometry, b.control) != (geometry, control) {
                    return Ok(None);
                }
                let Some(bytes) = x11::grabbed(&b.x, || {
                    if !x11::browser_surface(&b.x, &b.w)?.is_empty() {
                        return Ok(None);
                    }
                    timed("observe_capture", || {
                        read_pixels(&b.x, &b.seen.picture, self.outer)
                    })
                    .map(Some)
                })?
                else {
                    return Ok(None);
                };
                let plane = Plane::new(self.outer, &bytes)?;
                if Instant::now() >= cutoff
                    || self.control.is_none()
                        && perimeter(plane, self.outer, self.region) != self.perimeter
                {
                    return Ok(None);
                }
                plane.copy(self.region).map(Some)
            })();
            let rgb = match capture {
                Ok(Some(rgb)) => rgb,
                Err(error) if matches!(error.code.as_str(), "deadline" | CHILD_DEADLINE) => {
                    return Err(error);
                }
                _ => break,
            };
            let answered = if let Some(control) = self.control {
                self.reshaped(control, &self.pressed, &rgb)
            } else {
                proof.changed(&rgb, gesture, None)
                    && rgb[offset..offset + 3] != proof.before_rgb[offset..offset + 3]
            };
            if answered {
                check_window()?;
                if Instant::now() >= cutoff {
                    break;
                }
                return Ok(Some(BrowserPaint {
                    press: self,
                    rgb,
                    paint_ns: crate::action::mono_ns(),
                }));
            }
            if !settle_retry(cutoff)? {
                break;
            }
        }
        Ok(None)
    }
}

fn perimeter(plane: Plane<'_>, outer: Rect, region: Rect) -> String {
    let left = ((region.x - outer.x) * 3) as usize;
    let right = left + (region.w * 3) as usize;
    let mut border = Vec::new();
    for y in outer.y..outer.y + outer.h {
        let row = plane.row(outer.x, y, outer.w);
        if (region.y..region.y + region.h).contains(&y) {
            border.extend_from_slice(&row[..left]);
            border.extend_from_slice(&row[right..]);
        } else {
            border.extend_from_slice(row);
        }
    }
    frame::digest(&border)
}

pub(super) struct BrowserPaint {
    press: BrowserRegion,
    rgb: Vec<u8>,
    paint_ns: u64,
}

impl BrowserPaint {
    pub(super) fn confirms(&self, frame: &Frame, pixels: &[u8], crop: &[u8]) -> Result<bool> {
        if let Some(control) = self.press.control {
            // Its press paint can still fade, and its focus ring grow.
            let plane = Plane::new(extent(frame.width, frame.height), pixels)?;
            return Ok(!self.press.reshaped(control, &self.rgb, crop)
                && 2 * edge(plane, control) >= self.press.edge);
        }
        Ok(crop == self.rgb && self.perimeter(frame, pixels)? == self.press.perimeter)
    }

    fn perimeter(&self, frame: &Frame, pixels: &[u8]) -> Result<String> {
        let plane = Plane::new(extent(frame.width, frame.height), pixels)?;
        Ok(perimeter(plane, self.press.outer, self.press.region))
    }

    pub(super) fn record(
        &self,
        effect: &mut Value,
        document: &str,
        settled: (&Frame, &[u8]),
    ) -> Result<()> {
        effect["document_id"] = json!(document);
        effect["pressed_region_sha256"] = json!(frame::digest(&self.press.pressed));
        effect["perimeter_sha256"] = json!(self.perimeter(settled.0, settled.1)?);
        effect["pressed_mono_ns"] = json!(self.press.pressed_ns);
        effect["paint_mono_ns"] = json!(self.paint_ns);
        Ok(())
    }
}

#[cfg(test)]
impl VisualGuard<'_> {
    // Only the native dwell can authorize this exception, after observing
    // a bounded blink and independent content change on a Program chord.
    // J cannot discover a new mask or enlarge the one proved by F and G.
    fn confirms(&self, effect: &Value, crop: &[u8]) -> bool {
        let actual = frame::digest(crop);
        effect["before_region_sha256"] != actual
            && (effect["recapture_region_sha256"] == actual
                || self.caret.get().is_some_and(|caret| {
                    matches!(self.action, RunAction::Key { .. })
                        && caret.witness(crop, self.region.w as usize) == effect["caret"]
                }))
    }

    fn admits(&self, p: &Proposal) -> Result<()> {
        let action = &p.decision.action;
        let matches = match self.action {
            RunAction::ClickAt {} => {
                action.kind == "click_at" && action.point() == Some(self.point)
            }
            RunAction::RightClick {} => {
                action.kind == "right_click" && action.point() == Some(self.point)
            }
            RunAction::Scroll { dx, dy } => {
                action.kind == "scroll"
                    && matches!(
                        action.pointer_action()?,
                        PointerAction::Scroll(at, x, y) if at == self.point && (x,y) == (*dx,*dy)
                    )
            }
            RunAction::Hold(hold) => {
                action.kind == "hold"
                    && action.point() == Some(self.point)
                    && action.hold.as_ref() == Some(hold)
            }
            RunAction::Type { text, .. } => {
                action.kind == "type_visible" && action.text.as_ref() == Some(text)
            }
            RunAction::Key { keysym } => {
                action.kind == "key_visible" && action.chord()? == crate::action::chord(keysym)?.0
            }
            _ => false,
        };
        require(
            matches
                && p.focus_program.is_none()
                && p.frame == self.pin.frame
                && p.target == p.frame
                && p.raster_region()? == tuple(self.region),
            "stale_target",
        )
    }

    pub(super) fn recheck(
        &self,
        x: &X,
        w: &Witness,
        focus: u32,
        owned: impl Fn(u32) -> bool,
        phase: GuardPhase,
    ) -> Result<()> {
        self.receiver.check(x, w, self.point, focus, owned)?;
        // After motion the receiver may have painted its highlight. Dispatch
        // samples the full pre-button region under this same grab for the
        // remaining hover wait and the second effect baseline.
        let area = match (&self.matched, &phase) {
            (None, GuardPhase::AfterHover) => return Ok(()),
            (Some((t, _)), GuardPhase::AfterHover) => t.search,
            (None, _) => self.cell.area,
            (Some((t, _)), _) => union(self.cell.area, t.search),
        };
        if let Some(anchor) = &self.anchor {
            self.narrow.set(self.narrow.get() + 1);
            let bytes = timed("observe_capture", || read_pixels(x, w, anchor.area))?;
            anchor.check_with_caret(Plane::new(anchor.area, &bytes)?, None)?;
        }
        let counter = if area == extent(w.width, w.height) {
            &self.full
        } else {
            &self.narrow
        };
        counter.set(counter.get() + 1);
        let bytes = timed("observe_capture", || read_pixels(x, w, area))?;
        let live = Plane::new(area, &bytes)?;
        if let Some((template, hit)) = &self.matched {
            require(
                template.find(live, None, self.pin.end)? == Some(*hit),
                "stale_target",
            )?;
        }
        match phase {
            GuardPhase::AfterHover => Ok(()),
            GuardPhase::BeforeMotion => self.cell.check_with_caret(live, self.text_bounds),
            GuardPhase::Text => self.check_text_guard(live),
        }
    }

    // Only the proof region is subject to dispatch's bound-field or caret
    // check. Keep the rest byte-exact, including a point outside the region.
    fn check_text_guard(&self, live: Plane<'_>) -> Result<()> {
        let (cell, region) = (self.cell.area, self.region);
        require(
            contains(live.area, cell) && contains(cell, region),
            "outside_frame",
        )?;
        let expected = Plane::new(cell, &self.cell.expected)?;
        let left = (region.x - cell.x) as usize * 3;
        let right = left + region.w as usize * 3;
        for y in cell.y..cell.y + cell.h {
            let before = expected.row(cell.x, y, cell.w);
            let now = live.row(cell.x, y, cell.w);
            let same = if (region.y..region.y + region.h).contains(&y) {
                before[..left] == now[..left] && before[right..] == now[right..]
            } else {
                before == now
            };
            require(same, "stale_region")?;
        }
        Ok(())
    }
}

/// Do a pixel step. A page is held out of its inner frames until it is sent.
fn in_main_page(
    b: &mut Binding,
    p: &Proposal,
    step: impl FnOnce(&mut Binding) -> Result<()>,
) -> Result<()> {
    if let Some(browser) = &mut b.owned_browser {
        let gesture = visual_gesture(&p.decision.action)?;
        browser.port.hold_to_main_page(Some(&gesture));
    }
    let result = step(b);
    if let Some(browser) = &mut b.owned_browser {
        browser.port.hold_to_main_page(None);
    }
    result
}

struct Scope {
    drawable: Witness,
    focus: u32,
    program: Option<(u64, u64)>,
    document: Option<(OwnedDocument, u64)>,
}

impl Scope {
    fn read(b: &Binding, id: &str) -> Result<Self> {
        let document = b
            .owned_browser
            .as_ref()
            .map(|browser| {
                let at = browser
                    .publication
                    .as_ref()
                    .filter(|at| at.frame == id)
                    .ok_or_else(|| Fault::refuse("stale_frame"))?;
                require(
                    at.world_revision == browser.port.owned_world_revision(),
                    "rotated_document",
                )?;
                require(
                    at.dialog.is_none() && at.document.handoff_eligible(),
                    "stale_browser_target",
                )?;
                Ok::<_, Fault>((at.document.clone(), at.world_revision))
            })
            .transpose()?;
        Ok(Self {
            drawable: b.w.clone(),
            // On our own screen the keyboard can be with nobody. A press does not ask.
            focus: match x11::focus(&b.x, b.w.xid) {
                Err(_) if b.on_screen() => 0,
                focus => focus?,
            },
            program: b.program.as_ref().map(|p| p.focus),
            document,
        })
    }

    fn check(&self, b: &Binding, id: &str) -> Result<()> {
        let live = Self::read(b, id)?;
        require(live.drawable == self.drawable, "stale_geometry")?;
        require(
            live.focus == self.focus && live.program == self.program,
            "stale_focus",
        )?;
        require(live.document == self.document, "rotated_document")
    }
}

// Anchor a pixel-only click near the checked release, before paint first seen
// later in the dwell could supply the effect.
fn publication<'a>(b: &'a Binding, id: &str) -> Result<&'a VisualPublication> {
    b.holder.ai()?;
    require(!b.uncertain, "delivery_uncertain")?;
    require(
        b.owned.is_some()
            && !b.retired
            && b.activation.is_none()
            && b.profile.is_none()
            && b.provider.is_none()
            && (b.program.is_some() || b.owned_browser.is_some()),
        "stale_target",
    )?;
    let value = b
        .visual
        .as_ref()
        .and_then(|v| v.publication.as_ref())
        .ok_or_else(|| Fault::refuse("stale_frame"))?;
    let f = &value.0;
    require(
        b.credits.contains(id)
            && b.credits.len() <= 2
            && b.grant
                .as_ref()
                .is_some_and(|(issued, at)| issued == id && b.holds(*at).is_ok())
            && f.frame_id == id
            && f.sequence == b.sequence
            && b.holds((f.geometry_epoch, f.control_epoch)).is_ok()
            && (b.on_screen()
                || (f.pid, f.start_time, f.xid) == (b.w.pid, b.w.start_time, b.w.xid))
            && (f.width, f.height) == (b.seen.picture.width, b.seen.picture.height),
        "stale_frame",
    )?;
    f.verify(&f.session, value.1.len())?;
    Ok(value)
}

struct Pending {
    pin: Pin,
    proposal: Option<String>,
    #[cfg(test)]
    visual_effect: Option<Rect>,
    stimulus: Option<(Rect, Rect)>,
    semantic: Option<Transition>,
}

/// One writer, one current credit. A successfully rejoined J is held pending
/// the journal's terminal barrier. Only committed() can authorize another step.
/// Dropping the writer also retires a capture on cancellation or unwind.
pub(super) struct Grounding<'b> {
    pub(super) binding: &'b mut Binding,
    original: Option<VisualPublication>,
    /// Where the picture that the agent saw lies on its screen.
    placement: Witness,
    scope: Scope,
    held: Option<String>,
    last: (String, u64),
    control: u64,
    ready: bool,
    pending: Option<Pending>,
    targets: Targets,
    plan: Option<(String, String)>,
    stimuli: Vec<(Rect, Rect)>,
    #[cfg(test)]
    visual_effects: Vec<Rect>,
    index: u8,
    trace: Trace,
}

impl Drop for Grounding<'_> {
    fn drop(&mut self) {
        if let Some(browser) = &mut self.binding.owned_browser {
            browser.port.end_run_cover();
        }
        self.binding.dead.search.take();
        self.binding.dead.plan.take();
        self.retire();
    }
}

impl Grounding<'_> {
    // Keep an unused observation entirely in place. The first valid
    // locator moves it out just before replacing its grant and credit.
    fn reference(&self) -> Result<&VisualPublication> {
        match &self.original {
            Some(p) => Ok(p),
            None => publication(self.binding, &self.last.0),
        }
    }

    fn retire(&mut self) {
        if let Some(id) = self.held.take() {
            let b = &mut self.binding;
            if b.grant.as_ref().is_some_and(|(frame, _)| frame == &id) {
                b.grant.take();
            }
            // A successful private press already returned its credit.
            if b.credits.contains(&id) {
                b.credits.remove(&id);
            }
            if let Some(v) = b.visual.as_mut()
                && v.publication.as_ref().is_some_and(|p| p.0.frame_id == id)
            {
                v.publication.take();
            }
        }
    }

    fn live(&self) -> Result<&VisualPublication> {
        let id = self
            .held
            .as_deref()
            .ok_or_else(|| Fault::refuse("stale_frame"))?;
        let current = publication(self.binding, id)?;
        let f = &current.0;
        let original = &self.reference()?.0;
        require(
            f.session == original.session
                && f.host == original.host
                && (self.binding.on_screen() || f.geometry_epoch == original.geometry_epoch)
                && f.control_epoch == self.control
                && (f.depth, f.bpp, f.stride) == (original.depth, original.bpp, original.stride)
                && f.frame_id == self.last.0
                && f.sequence == self.last.1,
            "stale_frame",
        )?;
        Ok(current)
    }

    fn visual_live(&self) -> Result<&VisualPublication> {
        let current = self.live()?;
        if let Some(browser) = &self.binding.owned_browser {
            let at = browser
                .publication
                .as_ref()
                .filter(|at| at.frame == current.0.frame_id)
                .ok_or_else(|| Fault::refuse("stale_frame"))?;
            require(at.popups.is_empty(), "stale_browser_target")?;
        }
        Ok(current)
    }

    fn validate(&mut self, window: &StepWindow<'_>) -> Result<()> {
        window.check()?;
        self.binding.refresh()?;
        let (f, _, _) = self.live()?;
        // The windows of our own screen come and go with the plan.
        if !self.binding.on_screen() {
            self.scope.check(self.binding, &f.frame_id)?;
        }
        window.check()
    }

    fn capture(&mut self, window: &StepWindow<'_>) -> Result<()> {
        self.retire();
        window.check()?;
        let b = &mut self.binding;
        b.holder.ai()?;
        require(!b.uncertain, "delivery_uncertain")?;
        self.trace.full += 1;
        let original = self
            .original
            .as_ref()
            .ok_or_else(|| Fault::refuse("stale_frame"))?;
        let result = b.capture(&original.0.session, &original.0.host);
        if result.is_err() {
            // A failed sample may have minted a grant before publication.
            b.grant.take();
        }
        let (meta, _) = result?;
        let id = meta["frame_id"]
            .as_str()
            .ok_or_else(|| Fault::refuse("invalid_frame"))?;
        self.held = Some(id.to_owned());
        let next = publication(b, id)?;
        require(
            id != self.last.0 && next.0.sequence > self.last.1,
            "stale_frame",
        )?;
        self.last = (id.to_owned(), next.0.sequence);
        self.validate(window)
    }

    fn start(&mut self, window: &StepWindow<'_>, fresh: bool) -> Result<()> {
        require(std::mem::take(&mut self.ready), "run_stopped")?;
        if self.original.is_none() {
            window.check()?;
            let b = &mut self.binding;
            b.refresh()?;
            let id = &self.last.0;
            let frame = &publication(b, id)?.0;
            require(
                frame.sequence == self.last.1 && frame.control_epoch == self.control,
                "stale_frame",
            )?;
            self.scope.check(b, id)?;
            window.check()?;
            release(&mut b.credits, id)?;
            b.grant.take();
            self.original = b.visual.as_mut().and_then(|v| v.publication.take());
        }
        if self.held.is_some() {
            self.validate(window)?;
            if !fresh {
                self.trace.reused += 1;
                return Ok(());
            }
        }
        self.capture(window)
    }
}

// Entry points for the private step executor, before its public transport is wired.
#[allow(dead_code, reason = "private run executor seam")]
impl<'b> Grounding<'b> {
    pub(super) fn begin(
        binding: &'b mut Binding,
        id: &str,
        window: &StepWindow<'_>,
    ) -> Result<Self> {
        window.check()?;
        binding.holder.ai()?;
        binding.refresh()?;
        binding.keep_keyboard()?;
        let (f, pixels, _) = publication(binding, id)?;
        require(frame::digest(pixels) == f.sha256, "invalid_frame")?;
        let scope = Scope::read(binding, id)?;
        let targets = Targets::issued(binding, id)?;
        window.check()?;
        let (sequence, control) = (f.sequence, f.control_epoch);
        binding.dead.plan = binding.on_screen().then(|| Plan {
            shown: binding.seen.windows.iter().map(|w| w.id).collect(),
            parents: (binding.seen.windows.iter())
                .filter_map(|w| Some((w.id, x11::program_transient(&binding.x, w.id).ok()??)))
                .collect(),
            keyboards: binding.seen.keyboard.into_iter().collect(),
        });
        if let Some(browser) = &mut binding.owned_browser {
            browser.port.begin_run_cover(
                id,
                targets
                    .issued
                    .iter()
                    .filter_map(Row::browser_field)
                    .cloned()
                    .collect(),
            );
        }
        Ok(Self {
            placement: binding.seen.picture.clone(),
            binding,
            last: (id.to_owned(), sequence),
            control,
            original: None,
            scope,
            held: None,
            ready: true,
            pending: None,
            targets,
            plan: None,
            stimuli: Vec::new(),
            #[cfg(test)]
            visual_effects: Vec::new(),
            index: 0,
            trace: Trace::default(),
        })
    }

    pub(super) fn frame(&self) -> Result<&Frame> {
        Ok(&self.live()?.0)
    }

    pub(super) fn trace(&self) -> Trace {
        self.trace
    }

    #[cfg(test)]
    pub(super) fn visual<'s>(
        &mut self,
        step: &'s Step,
        window: &StepWindow<'_>,
    ) -> Result<VisualGuard<'s>> {
        let start = Instant::now();
        let result = with_child_deadline(window.deadline(), || {
            window.check()?;
            self.resolve_visual(step, window, start)
        });
        self.binding.dead.search.take();
        self.trace.successor_ns = ns(start);
        if result.is_err() {
            self.ready = false;
            self.retire();
        }
        result
    }

    #[cfg(test)]
    fn resolve_visual<'s>(
        &mut self,
        step: &'s Step,
        window: &StepWindow<'_>,
        start: Instant,
    ) -> Result<VisualGuard<'s>> {
        require(self.ready, "run_stopped")?;
        let (
            Some(locator),
            Some(Expect::Region { r#box: effect } | Expect::InferredRegion { r#box: effect }),
        ) = (&step.target, &step.expect)
        else {
            return Err(Fault::refuse("invalid_input_step"));
        };
        if self.held.is_some() {
            self.live()?;
        }
        let original = self.reference()?;
        let area = extent(original.0.width, original.0.height);
        require(contains(area, *effect), "outside_frame")?;
        let (point, region, matched, receiver) = match locator {
            Locator::Point { x, y } => {
                require(*x < area.w && *y < area.h, "outside_frame")?;
                let point = (*x as u16, *y as u16);
                // Refuse an already covered point before replacing the
                // original publication. Pin the path across capture too:
                // an input-only child need not change any guard pixels.
                let receiver = Receiver::read(self.binding, point)?;
                self.start(window, false)?;
                (point, *effect, None, receiver)
            }
            Locator::Match { await_ms, .. } => {
                require(*await_ms <= step.timeout_ms, "invalid_match")?;
                let template = Template::new(Plane::new(area, &original.1)?, locator)?;
                let cutoff = window.deadline().min(start + template.wait);
                let found =
                    with_child_deadline(cutoff, || self.await_match(&template, window, cutoff))?;
                let (point, region) = template.resolve(found, *effect)?;
                let receiver = Receiver::read(self.binding, point)?;
                (point, region, Some((template, found)), receiver)
            }
            _ => return Err(Fault::refuse("unsupported_target")),
        };
        let original = self.reference()?;
        let current = self.visual_live()?;
        let same_control_epoch = current.0.control_epoch == original.0.control_epoch;
        let mut editors = self.targets.expected().iter().filter_map(|row| {
            let editor = match &row.native {
                Native::Editor(edit) => edit.focused,
                Native::Field(field) => {
                    field.text_receiver().is_some() && field.row["focused"] == true
                }
                _ => false,
            };
            if !editor
                || !matches!(
                    step.action,
                    RunAction::ClickAt {} | RunAction::Type { .. } | RunAction::Key { .. }
                )
            {
                return None;
            }
            let bounds = box_edges(tuple(row.framed(self.binding).ok()?));
            x11::covers(bounds, [point.0.into(), point.1.into()]).then_some(bounds)
        });
        let text_bounds = editors.next().filter(|_| editors.next().is_none());
        let (cell, anchor) = visual_cells_with_caret(
            original,
            current,
            &self.visual_effects,
            step,
            point,
            region,
            text_bounds,
        )
        .map_err(|error| {
            if error.code != "stale_region"
                || !matches!(step.action, RunAction::ClickAt {})
                || !same_control_epoch
            {
                return error;
            }
            self.covered(point, error)
        })?;
        let current = self.visual_live()?;
        let pin = Pin::new(&current.0, step, window)?;
        if self.binding.owned_browser.is_some() {
            self.binding.browser_observe(&pin.frame)?;
            self.trace.field_reads += 1;
        }
        let guard = VisualGuard {
            pin,
            point,
            region,
            action: &step.action,
            receiver,
            cell,
            anchor,
            matched,
            text_bounds,
            caret: Cell::new(None),
            full: Cell::new(0),
            narrow: Cell::new(0),
        };
        self.validate(window)?;
        Ok(guard)
    }

    fn await_match(
        &mut self,
        template: &Template,
        window: &StepWindow<'_>,
        cutoff: Instant,
    ) -> Result<Rect> {
        // Two different reference rectangles can describe the same stimulus.
        // Its identity is the exact crop, independent of the requested offset.
        let original = Plane::new(template.frame, &self.reference()?.1)?;
        let mut previous = None;
        for &(source, hit) in self.stimuli.iter().rev() {
            if (source.w, source.h) == (template.source.w, template.source.h)
                && template.exact_at(original, source)?
            {
                previous = Some(hit);
                break;
            }
        }
        // A committed J can witness disappearance before the next await.
        // It cannot itself select a match: always scan a new capture below.
        if let Some(hit) = previous
            && !template.exact_at(Plane::new(template.frame, &self.visual_live()?.1)?, hit)?
        {
            previous = None;
        }
        self.binding.dead.search = SearchDamage::arm(&self.binding.x, self.binding.w.xid)?;
        let mut pause = Duration::from_millis(1);
        self.start(window, true)?;
        loop {
            let dirty = self
                .binding
                .dead
                .search
                .as_mut()
                .and_then(|d| d.dirty.take());
            self.trace.damage_hints += u32::from(dirty.is_some());
            let pixels = Plane::new(template.frame, &self.visual_live()?.1)?;
            let found = template.find(pixels, dirty, cutoff)?;
            // A new search can exclude the old position while including
            // a stationary copy. Check the original hit on the full frame.
            if let Some(old) = previous
                && !template.exact_at(pixels, old)?
            {
                previous = None;
            }
            window.check()?;
            require(Instant::now() < cutoff, "match_timeout")?;
            if let Some(hit) = found
                && previous.is_none()
            {
                return Ok(hit);
            }
            self.retire();
            let remaining = cutoff.saturating_duration_since(Instant::now());
            require(!remaining.is_zero(), "match_timeout")?;
            timed("settle_wait", || std::thread::sleep(pause.min(remaining)));
            window.check()?;
            require(Instant::now() < cutoff, "match_timeout")?;
            pause = (pause * 2).min(Duration::from_millis(8));
            self.capture(window)?;
        }
    }

    /// Use inside Run::step, after intent. Keep the existing staged motion,
    /// native ACK, two baselines, dwell and provider checks. The independent
    /// final capture is taken with Visual restored, not from F or G metadata.
    #[cfg(test)]
    pub(super) fn execute_visual(
        &mut self,
        guard: VisualGuard<'_>,
        p: &Proposal,
        record: &mut Value,
        hover: RunHover<'_>,
    ) -> Result<()> {
        let result = with_child_deadline(hover.window.deadline(), || {
            self.validate(hover.window)?;
            require(
                record["dispatch_count"] == 0
                    && record["effect"].is_null()
                    && record["ack"].is_null(),
                "stale_record",
            )?;
            guard.pin.check(self.frame()?, hover.window)?;
            guard.admits(p)?;
            require(
                self.binding.visual.as_ref().is_some_and(|v| v.run == p.run),
                "stale_target",
            )?;
            let mut visual = self
                .binding
                .visual
                .take()
                .ok_or_else(|| Fault::refuse("stale_frame"))?;
            let result = in_main_page(self.binding, p, |b| {
                let guard = Some(&guard);
                visual.execute_grounded(b, p, record, None, Some(Strict { hover, guard }))
            });
            self.binding.visual = Some(visual);
            self.trace.full += guard.full.get();
            self.trace.narrow += guard.narrow.get();
            result?;
            let effect = &record["effect"];
            require(
                record["dispatch_count"] == 1
                    && effect["region_changed"] == true
                    && record["status"] != "unproved",
                record["reason"]
                    .as_str()
                    .unwrap_or("region_change_unproved"),
            )?;
            let mature: Frame = serde_json::from_value(effect["after"].clone())?;
            let anchor = effect["after_region_frame_id"]
                .as_str()
                .ok_or_else(|| Fault::refuse("unjoined_effect"))?;
            let before = &self
                .binding
                .visual
                .as_ref()
                .and_then(|v| v.publication.as_ref())
                .ok_or_else(|| Fault::refuse("stale_frame"))?
                .0;
            require(
                joined(before, &mature, &record["ack"])
                    && anchor != before.frame_id
                    && anchor != mature.frame_id,
                "unjoined_effect",
            )?;
            self.control = mature.control_epoch;
            self.last = (mature.frame_id.clone(), mature.sequence);
            #[cfg(test)]
            tests::interpose(&tests::BEFORE_RUN_FINAL);
            self.capture(hover.window)?;
            let (j, rgb, _) = self.visual_live()?;
            let crop = RasterProof::crop(j, rgb, tuple(guard.region))?;
            if let Some(expected) = effect["perimeter_sha256"].as_str() {
                let area = extent(j.width, j.height);
                require(
                    expected
                        == perimeter(
                            Plane::new(area, rgb)?,
                            padded(guard.region, area, 1),
                            guard.region,
                        ),
                    "unjoined_effect",
                )?;
            }
            require(
                j.frame_id != anchor
                    && j.frame_id != guard.pin.frame
                    && guard.confirms(effect, &crop)
                    && effect["region"] == serde_json::to_value(guard.region)?,
                "unjoined_effect",
            )?;
            self.validate(hover.window)?;
            self.pending = Some(Pending {
                pin: guard.pin,
                proposal: Some(p.proposal_id.clone()),
                visual_effect: Some(guard.region),
                semantic: None,
                stimulus: guard.matched.map(|(t, at)| (t.source, at)),
            });
            Ok(())
        });
        if result.is_err() {
            self.retire();
        }
        result
    }

    /// Pass the result of the terminal barrier directly. A failure cannot
    /// re-issue either the input frame or the pending final publication.
    pub(super) fn committed(
        &mut self,
        result: Result<&Receipt>,
        window: &StepWindow<'_>,
    ) -> Result<()> {
        let pending = self.pending.take();
        let checked = (|| {
            let r = result?;
            let pending = pending.ok_or_else(|| Fault::refuse("run_stopped"))?;
            let pin = pending.pin;
            window.check()?;
            r.encode()?;
            let f = self.frame()?;
            require(
                r.goes_on()
                    && (r.status == StepStatus::Passed) == pending.proposal.is_none()
                    && r.index == self.index
                    && self.plan.as_ref().is_none_or(|(digest, policy)| {
                        *digest == r.plan_digest && *policy == r.evidence_policy
                    })
                    && r.proposal_id == pending.proposal
                    && r.action_digest == pin.action
                    && r.expectation_digest == pin.expectation
                    && r.epoch == [pin.epoch, f.control_epoch]
                    && r.sequence == [pin.sequence, f.sequence]
                    && window.deadline() == pin.end,
                "receipt_mismatch",
            )?;
            self.validate(window)?;
            self.plan
                .get_or_insert_with(|| (r.plan_digest.clone(), r.evidence_policy.clone()));
            if let Some(stimulus) = pending.stimulus {
                self.stimuli.push(stimulus);
            }
            #[cfg(test)]
            self.visual_effects.extend(pending.visual_effect);
            self.targets.commit(self.index, pending.semantic);
            self.index = self
                .index
                .checked_add(1)
                .ok_or_else(|| Fault::refuse("invalid_step_index"))?;
            self.ready = true;
            Ok(())
        })();
        if checked.is_err() {
            self.ready = false;
            self.retire();
        }
        checked
    }
}

/// Where a step by picture goes in the picture that it is sent from.
pub(super) struct Place {
    pin: Pin,
    pub(super) point: Pixel,
    pub(super) region: Rect,
    /// From the picture that the agent saw into this one.
    pub(super) shift: (i32, i32),
    aim: Option<Aim>,
    named: bool,
    stimulus: Option<(Rect, Rect)>,
}

/// What a step of a plan left on the screen.
#[derive(Default)]
pub(super) struct Answer {
    pub(super) boxes: Vec<Rect>,
    pub(super) answered: bool,
    /// Nothing changed, and the input is where the keyboard is.
    pub(super) there: bool,
    /// A dialog waits for an answer.
    pub(super) dialog: bool,
}

/// The time that a step keeps for its last look.
const LOOK: Duration = Duration::from_millis(500);

/// A window came or went under a look. The next one can hold.
fn passing(error: &Fault) -> bool {
    matches!(
        error.code.as_str(),
        "focus_mismatch"
            | "late_frame"
            | "runtime"
            | "stale_focus"
            | "stale_frame"
            | "stale_geometry"
            | "stale_target"
            | "stale_window"
            | "unjoined_effect"
            | "window_not_viewable"
    )
}

/// A plan by picture: look, send, rest, look.
impl Grounding<'_> {
    fn look_again(&mut self, window: &StepWindow<'_>) -> Result<()> {
        let end = window.deadline().min(Instant::now() + 4 * LOOK);
        let mut slow = false;
        loop {
            match self.capture(window) {
                Err(e) if self.binding.on_screen() && passing(&e) && retry_poll(end) => {}
                // A page on a busy computer can take longer than one look has. It gets another.
                Err(e)
                    if matches!(e.code.as_str(), "child_deadline" | "cdp_read_failed")
                        && !std::mem::replace(&mut slow, true)
                        && retry_poll(window.deadline()) => {}
                result => return result,
            }
        }
    }

    /// Start from the picture that the agent saw, or from the one after the step before.
    fn look(&mut self, window: &StepWindow<'_>) -> Result<()> {
        require(std::mem::take(&mut self.ready), "run_stopped")?;
        if self.original.is_none() {
            window.check()?;
            self.binding.refresh()?;
            let (f, rgb, view) = publication(self.binding, &self.last.0)?;
            require(
                f.sequence == self.last.1 && f.control_epoch == self.control,
                "stale_frame",
            )?;
            let f = serde_json::from_value(json!(f))?;
            self.original = Some((f, rgb.clone(), view.clone()));
            self.held = Some(self.last.0.clone());
        }
        match self.validate(window) {
            Err(e) if self.index > 0 && self.binding.on_screen() && passing(&e) => {
                self.look_again(window)
            }
            result => result,
        }
    }

    pub(super) fn place(&mut self, step: &Step, window: &StepWindow<'_>) -> Result<Place> {
        let start = Instant::now();
        let result = with_child_deadline(window.deadline(), || self.place_at(step, window, start));
        self.binding.dead.search.take();
        self.trace.successor_ns = ns(start);
        if result.is_err() {
            self.ready = false;
            self.retire();
        }
        result
    }

    fn place_at(&mut self, step: &Step, window: &StepWindow<'_>, start: Instant) -> Result<Place> {
        let (named, effect) = match step.expect {
            Some(Expect::Region { r#box }) => (true, r#box),
            Some(Expect::InferredRegion { r#box }) => (false, r#box),
            _ => return Err(Fault::refuse("invalid_input_step")),
        };
        let first = self.original.is_none();
        self.look(window)?;
        let original = self.reference()?;
        let area = extent(original.0.width, original.0.height);
        require(contains(area, effect), "outside_frame")?;
        let picture = &self.binding.seen.picture;
        let mut shift = (
            i32::from(self.placement.x) - i32::from(picture.x),
            i32::from(self.placement.y) - i32::from(picture.y),
        );
        let (at, region, matched) = match step.target.as_ref() {
            Some(Locator::Point { x, y }) => {
                require(*x < area.w && *y < area.h, "outside_frame")?;
                ((*x as u16, *y as u16), effect, None)
            }
            Some(locator @ Locator::Match { await_ms, .. }) => {
                require(*await_ms <= step.timeout_ms, "invalid_match")?;
                let template = Template::new(Plane::new(area, &original.1)?, locator)?;
                let cutoff = window.deadline().min(start + template.wait);
                self.ready = true;
                let found =
                    with_child_deadline(cutoff, || self.await_match(&template, window, cutoff))?;
                let (at, region) = template.resolve(found, effect)?;
                shift = (0, 0);
                (at, region, Some((template.source, found)))
            }
            _ => return Err(Fault::refuse("unsupported_target")),
        };
        let f = self.frame()?;
        let size = (f.width, f.height);
        let near = |(x, y): Pixel| {
            let place = shifted((x, y, 1, 1), shift, size);
            place.map(|(x, y, ..)| (x, y))
        };
        // The place of a press must look as the agent saw it. A scroll, a match and a step that
        // is independent of the ones before it only ask that it holds still.
        let pressed = match &step.action {
            RunAction::ClickAt {} | RunAction::RightClick {} | RunAction::DoubleClick {} => {
                vec![at]
            }
            RunAction::Drag { to } => vec![at, (to.x as u16, to.y as u16)],
            _ => vec![],
        };
        let known = first || matched.is_some() || step.independent == Some(true);
        let original = self.reference()?;
        let aim = (!known && !pressed.is_empty())
            .then(|| {
                let old = (original.0.width, original.0.height);
                let patches = pressed.iter().map(|&point| {
                    let area = patch(point, old);
                    Ok(Patch {
                        area: shifted(area, shift, size)
                            .ok_or_else(|| Fault::refuse("stale_region"))?,
                        before: crop(&original.1, old.0, area).flatten().copied().collect(),
                        last: RefCell::default(),
                        changes: Cell::default(),
                    })
                });
                patches.collect::<Result<_>>().map(Aim)
            })
            .transpose()?;
        let aimed = !pressed.is_empty() || matches!(step.action, RunAction::Scroll { .. });
        let point = near(at)
            .or((!aimed).then_some((0, 0)))
            .ok_or_else(|| Fault::refuse("stale_region"))?;
        // The box only says where the change is expected. What left the picture is expected
        // anywhere in it.
        let frame = extent(size.0, size.1);
        let edge = |from: u32, by: i32, end: u32| {
            (i64::from(from) + i64::from(by)).clamp(0, end.into()) as u32
        };
        let (x, y) = (
            edge(region.x, shift.0, frame.w),
            edge(region.y, shift.1, frame.h),
        );
        let (right, bottom) = (
            edge(region.x + region.w, shift.0, frame.w),
            edge(region.y + region.h, shift.1, frame.h),
        );
        let region = if x < right && y < bottom {
            Rect {
                x,
                y,
                w: right - x,
                h: bottom - y,
            }
        } else {
            frame
        };
        Ok(Place {
            pin: Pin::new(f, step, window)?,
            point,
            named: named && effect != area,
            region,
            shift,
            aim,
            stimulus: matched,
        })
    }

    /// Send a step as a proposal is sent, let the screen come to rest and look again. `goes_on`
    /// tells whether the plan does.
    pub(super) fn act(
        &mut self,
        place: Place,
        p: &Proposal,
        record: &mut Value,
        window: &StepWindow<'_>,
        goes_on: impl FnOnce(&Value, &Answer) -> bool,
    ) -> Result<Answer> {
        let room = window.deadline().saturating_duration_since(Instant::now());
        let step = PlanStep {
            window,
            end: window.deadline() - LOOK.min(room / 4),
            aim: Cell::new(place.aim),
            named: place.named,
            first: self.index == 0,
            rest: RefCell::default(),
        };
        let result = with_child_deadline(window.deadline(), || {
            place.pin.check(self.frame()?, window)?;
            let mut visual = self
                .binding
                .visual
                .take()
                .ok_or_else(|| Fault::refuse("stale_frame"))?;
            let sent = in_main_page(self.binding, p, |b| {
                visual.execute_grounded(
                    b,
                    p,
                    record,
                    Some(&step),
                    #[cfg(test)]
                    None,
                )
            });
            self.binding.visual = Some(visual);
            if self.binding.uncertain || record["dispatch_count"] != 1 {
                let error = sent
                    .err()
                    .unwrap_or_else(|| Fault::refuse("unjoined_effect"));
                let first = place.pin.epoch == self.reference()?.0.control_epoch;
                return Err(if error.code == "stale_region" && first {
                    self.covered(place.point, error)
                } else {
                    error
                });
            }
            // The input is out. What could not be proved about it does not end the plan.
            if let Err(error) = sent {
                record["status"] = json!("unproved");
                record["reason"] = json!(error.code);
            }
            let answer = self.rest(step.rest.take(), step.end, window)?;
            if goes_on(record, &answer) {
                self.pending = Some(Pending {
                    pin: place.pin,
                    proposal: Some(p.proposal_id.clone()),
                    #[cfg(test)]
                    visual_effect: Some(place.region),
                    stimulus: place.stimulus,
                    semantic: None,
                });
            }
            Ok(answer)
        });
        if result.is_err() {
            self.retire();
        }
        result
    }

    /// Name what covers the control that a page showed at this point.
    fn covered(&mut self, point: Pixel, error: Fault) -> Fault {
        let at = [i64::from(point.0), i64::from(point.1)];
        let fields = self.targets.expected().iter();
        let mut candidates = fields
            .filter_map(Row::browser_field)
            .filter(|field| x11::covers(field.bounds(), at));
        let (Some(field), None, Some((doc, _)), Some(browser)) = (
            candidates.next(),
            candidates.next(),
            &self.scope.document,
            &mut self.binding.owned_browser,
        ) else {
            return error;
        };
        let w = &self.binding.w;
        browser.port.covered_at_position(doc, w, field, at, error)
    }

    /// Whether the last input left the plan a next step.
    pub(super) fn goes_on(&self) -> bool {
        self.pending.is_some()
    }

    /// Wait until the screen holds still and take the picture that the next step starts from.
    fn rest(
        &mut self,
        mut rest: Option<Rest>,
        end: Instant,
        window: &StepWindow<'_>,
    ) -> Result<Answer> {
        let f = &self.reference()?.0;
        let (session, host) = (f.session.clone(), f.host.clone());
        let b = &mut *self.binding;
        while let Some(rest) = rest.as_mut().filter(|rest| !rest.still())
            && retry_named_poll(end, "settle_wait")
        {
            window.check()?;
            match b.capture_frame(&session, &host, false) {
                Ok((meta, rgb)) => {
                    b.grant.take();
                    release(
                        &mut b.credits,
                        meta["frame_id"].as_str().unwrap_or_default(),
                    )?;
                    rest.see(b, &rgb);
                }
                Err(e) if passing(&e) => {}
                Err(e) => return Err(e),
            }
        }
        b.keep_keyboard()?;
        self.control = b.control;
        self.look_again(window)?;
        let Some(mut rest) = rest else {
            return Ok(Answer::default());
        };
        let (frame, rgb, _) = self.live()?;
        rest.see(self.binding, rgb);
        let there = rest.changes().is_empty() && rest.at_keyboard(frame, end);
        let b = &mut *self.binding;
        let plan = b.dead.plan.as_ref();
        let dialog = plan.is_some_and(|plan| plan.admits(&b.x, &b.seen.windows, None).is_err());
        let (boxes, answered) = rest.answer(b);
        Ok(Answer {
            boxes,
            answered,
            there,
            dialog,
        })
    }
}

// Isolated Lab builds only. The lane splits execute_visual after its checked
// ACK. Nothing here hands a frame to a successor: every later input still
// grounds on a fresh publication taken after the previous ACK.
// AT-SPI relations are scoped to one complete, authenticated walk. A parent
// edge is a child-list edge (reproved by Reader::read with the chosen target).
// Label/controller links are explicit GetRelationSet edges in either direction.
#[derive(Clone, Debug)]
pub(super) struct AxEdge {
    pub object: String,
    pub kind: RelationType,
    pub application: String,
    pub other: String,
}

pub(super) fn ax_target(c: &ax::Control) -> ax::Target {
    ax::Target {
        object: c.object.clone(),
        role: c.role,
        name: c.name.clone(),
        bounds: c.bounds,
    }
}

fn same_window(a: &ax::Walk, b: &ax::Walk) -> bool {
    a.registry == b.registry && a.application == b.application && a.window == b.window
}

fn unique<T>(mut rows: impl Iterator<Item = T>, missing: &str) -> Result<T> {
    let first = rows.next().ok_or_else(|| Fault::refuse(missing))?;
    require(rows.next().is_none(), "ambiguous_target")?;
    Ok(first)
}

pub(super) fn ax_relation(
    walk: &ax::Walk,
    anchor: &ax::Target,
    relation: &Relation,
    edges: &[AxEdge],
    transition: Option<&(ax::Walk, ax::Walk)>,
) -> Result<ax::Target> {
    const ABSENT: &str = "relation_unproved";
    let source = walk.control(anchor)?;
    let candidate = match relation {
        Relation::Child { role, name, .. } => unique(
            walk.controls.iter().filter(|c| {
                c.parent == source.object
                    && c.name == *name
                    && Role::try_from(c.role)
                        .ok()
                        .and_then(raster_ax::control_role)
                        == Some(role.as_str())
            }),
            ABSENT,
        )?,
        Relation::ControlledBy { .. } | Relation::LabelledBy { .. } => {
            let (incoming, outgoing) = if matches!(relation, Relation::ControlledBy { .. }) {
                (RelationType::ControlledBy, RelationType::ControllerFor)
            } else {
                (RelationType::LabelledBy, RelationType::LabelFor)
            };
            let mut candidates = HashSet::new();
            for e in edges {
                require(e.application == walk.application, "ax_app_changed")?;
                if e.kind == incoming && e.other == source.object {
                    candidates.insert(e.object.as_str());
                } else if e.kind == outgoing && e.object == source.object {
                    candidates.insert(e.other.as_str());
                }
            }
            let object = unique(candidates.into_iter(), ABSENT)?;
            unique(walk.controls.iter().filter(|c| c.object == object), ABSENT)?
        }
        Relation::FocusSuccessor { .. } => {
            let (before, after) = transition.ok_or_else(|| Fault::refuse(ABSENT))?;
            let ([from], [to]) = (before.focus.as_slice(), walk.focus.as_slice()) else {
                return Err(Fault::refuse(ABSENT));
            };
            require(
                same_window(walk, before)
                    && same_window(walk, after)
                    && from == &source.object
                    && before.focus != after.focus
                    && after.focus == walk.focus
                    && before
                        .control(anchor)
                        .is_ok_and(|c| c.parent == source.parent)
                    && after
                        .control(anchor)
                        .is_ok_and(|c| c.parent == source.parent),
                ABSENT,
            )?;
            let child = unique(walk.controls.iter().filter(|c| &c.object == to), ABSENT)?;
            require(
                after
                    .control(&ax_target(child))
                    .is_ok_and(|c| c.parent == child.parent),
                ABSENT,
            )?;
            child
        }
    };
    require(source.object != candidate.object, ABSENT)?;
    let target = ax_target(candidate);
    walk.control(&target)?;
    Ok(target)
}

// Context names are distinct from the freshly issued transport IDs. Browser
// names are the original publication's salted backend IDs. AX names resolve
// to the actual object, role, name and box, never to a later list index.
#[derive(Clone, PartialEq)]
enum Key {
    Field(String),
    Control(ax::Target),
    Editor(String),
}

#[derive(Clone, PartialEq)]
enum Native {
    Field(BrowserField),
    Control(ClickTarget),
    Editor(Editable),
}

#[derive(Clone, PartialEq)]
struct Row {
    key: Key,
    id: String,
    native: Native,
}

fn field_id(field: &BrowserField) -> Result<String> {
    field.row["id"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| Fault::refuse("stale_browser_target"))
}

impl Row {
    fn field(f: &BrowserField, id: String) -> Result<Self> {
        Ok(Self {
            key: Key::Field(field_id(f)?),
            id,
            native: Native::Field(f.clone()),
        })
    }

    fn bounds(&self) -> Result<Rect> {
        let bounds = match &self.native {
            Native::Field(field) => field.row["box"].clone(),
            Native::Control(_) => {
                let Key::Control(t) = &self.key else {
                    return Err(Fault::refuse("stale_target"));
                };
                json!(t.bounds)
            }
            Native::Editor(e) => e.view("")["bounds"].clone(),
        };
        let [x, y, w, h] =
            serde_json::from_value(bounds).map_err(|_| Fault::refuse("outside_frame"))?;
        Ok(Rect { x, y, w, h })
    }

    /// The bounds in the pixels of the last picture. A program names its controls inside their
    /// window.
    fn framed(&self, b: &Binding) -> Result<Rect> {
        let area = self.bounds()?;
        match &self.native {
            Native::Field(_) => Ok(area),
            _ => b.framed(area),
        }
    }

    fn browser_field(&self) -> Option<&BrowserField> {
        match &self.native {
            Native::Field(field) => Some(field),
            _ => None,
        }
    }
}

fn program_rows(snapshot: &ProgramSnapshot, id: &str) -> Vec<Row> {
    let mut rows: Vec<_> = snapshot
        .targets
        .iter()
        .enumerate()
        .map(|(i, c)| Row {
            key: Key::Control(c.into()),
            id: format!("click-{id}-{i}"),
            native: Native::Control(c.clone()),
        })
        .collect();
    if let Ok(e) = &snapshot.editable {
        rows.push(Row {
            key: Key::Editor(e.object().into()),
            id: Editable::element_id(id),
            native: Native::Editor(e.clone()),
        });
    }
    rows
}

fn by_key<'a>(rows: &'a [Row], key: &Key) -> Result<&'a Row> {
    unique(
        rows.iter().filter(|r| &r.key == key),
        match key {
            Key::Field(_) => "stale_browser_target",
            _ => "ax_target_changed",
        },
    )
}

fn edited_browser_row<'a>(
    after: &'a [Row],
    key: &Key,
    field: &BrowserField,
    proof: &Value,
    typing: bool,
) -> Result<&'a Row> {
    const STALE: &str = "stale_browser_target";
    let next = if let Some(backend) = proof["backend"].as_i64() {
        unique(
            after.iter().filter(|row| {
                row.browser_field()
                    .is_some_and(|field| field.backend() == backend)
            }),
            STALE,
        )?
    } else {
        // The select focus transition proves the original receiver by key.
        require(
            proof["backend"].is_null() && !typing && field.row.get("select").is_some(),
            STALE,
        )?;
        by_key(after, key)?
    };
    let current = next.browser_field().ok_or_else(|| Fault::refuse(STALE))?;
    if current.backend() == field.backend() {
        let mut expected = field.clone();
        expected.row["focused"] = json!(true);
        if typing {
            expected.row["value_len"] = current.row["value_len"].clone();
        }
        // A single-line field first acquires its Enter policy on focus.
        let first_focus = !typing && field.row["focused"] == false;
        require(
            current.row == expected.row && (first_focus || current == &expected),
            STALE,
        )?;
    } else {
        require(
            field.same_control(current)
                && current.editable()
                && current.row["focused"] == true
                && current.bounds() == field.bounds(),
            STALE,
        )?;
    }
    Ok(next)
}

struct Transition {
    previous: Key,
    key: Key,
    after: Vec<Row>,
    popups: Option<Vec<x11::SurfaceRect>>,
    evidence: FocusTransition,
}

struct FocusTransition {
    walks: Option<(ax::Walk, ax::Walk)>,
    focus: Option<(Key, Key)>,
}

struct Targets {
    issued: Vec<Row>,
    steps: HashMap<u8, Key>,
    committed_rows: Option<Vec<Row>>,
    offer_popups: Option<Vec<x11::SurfaceRect>>,
    last: Option<FocusTransition>,
    reader: Option<ax::Reader>,
}

impl Targets {
    fn issued(b: &Binding, id: &str) -> Result<Self> {
        let mut offer_popups = None;
        let issued = if let Some(browser) = &b.owned_browser {
            let at = browser
                .publication
                .as_ref()
                .filter(|at| at.frame == id)
                .ok_or_else(|| Fault::refuse("stale_frame"))?;
            offer_popups = Some(at.popups.clone());
            at.fields
                .as_deref()
                .unwrap_or_default()
                .iter()
                .map(|field| Row::field(field, field_id(field)?))
                .collect::<Result<_>>()?
        } else if let Some(at) = b
            .program_edit
            .as_ref()
            .and_then(|edit| edit.publication.as_ref())
            && at.frame == id
            && at.drawable == b.w
            && let Ok(sample) = at.ax.sample()
            && sample.receiver.tree_complete()
        {
            program_rows(&sample.snapshot, id)
        } else {
            // A raster-only publication confers no semantic names.
            Vec::new()
        };
        Ok(Self {
            issued,
            steps: HashMap::new(),
            committed_rows: None,
            offer_popups,
            last: None,
            reader: None,
        })
    }

    fn lookup<'a>(&self, locator: &'a Locator) -> Result<(&Key, Option<&'a Relation>)> {
        let issued = |id: &str| {
            unique(self.issued.iter().filter(|r| r.id == id), "invalid_anchor").map(|r| &r.key)
        };
        match locator {
            Locator::Id { id } => Ok((issued(id)?, None)),
            Locator::Relation { relation } => {
                let anchor = match relation {
                    Relation::Child { anchor, .. }
                    | Relation::ControlledBy { anchor }
                    | Relation::LabelledBy { anchor }
                    | Relation::FocusSuccessor { anchor } => anchor,
                };
                let key = match anchor {
                    Anchor::Id(id) => issued(id)?,
                    Anchor::Step(step) => self
                        .steps
                        .get(step)
                        .ok_or_else(|| Fault::refuse("invalid_anchor"))?,
                };
                Ok((key, Some(relation)))
            }
            _ => Err(Fault::refuse("unsupported_target")),
        }
    }

    fn expected(&self) -> &[Row] {
        self.committed_rows.as_deref().unwrap_or(&self.issued)
    }

    fn commit(&mut self, step: u8, transition: Option<Transition>) {
        // A visual step breaks the immediate focus transition, but the next
        // semantic lookup must still compare against the last committed rows.
        self.last = transition.map(|t| {
            if t.previous != t.key {
                for key in self
                    .issued
                    .iter_mut()
                    .map(|row| &mut row.key)
                    .chain(self.steps.values_mut())
                {
                    if *key == t.previous {
                        *key = t.key.clone();
                    }
                }
            }
            self.steps.insert(step, t.key);
            // A browser read preserves the rows and cover of the last offer.
            if t.popups.is_some() || self.offer_popups.is_none() {
                self.committed_rows = Some(t.after);
                self.offer_popups = t.popups;
            }
            t.evidence
        });
    }
}

fn field_focus(rows: &[Row]) -> Result<Option<Key>> {
    let mut focused = rows
        .iter()
        .filter(|r| matches!(&r.native,Native::Field(f) if f.row["focused"]==true));
    let first = focused.next().map(|r| r.key.clone());
    require(focused.next().is_none(), "ambiguous_target")?;
    Ok(first)
}

fn rekey(live: &BrowserField, stable: &BrowserField) -> bool {
    let mut canonical = live.clone();
    canonical.row["id"] = stable.row["id"].clone();
    if canonical.row["container"]["id"].is_string() && stable.row["container"]["id"].is_string() {
        canonical.row["container"]["id"] = stable.row["container"]["id"].clone();
    }
    // Includes private backend, activation policy, hit point and all row data.
    canonical == *stable
}

impl Grounding<'_> {
    fn browser_rows(
        &mut self,
        id: &str,
        after_input: bool,
        edit: Option<&str>,
    ) -> Result<Vec<Row>> {
        let b = &mut self.binding;
        let view = b.browser_observe(id)?;
        require(view["page_zoom"] != true, "page_zoom")?;
        if let Some(expected) = edit {
            require(view["edited_sha256"] == expected, "browser_text_rewritten")?;
        }
        let browser = b
            .owned_browser
            .as_mut()
            .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
        let at = browser
            .publication
            .as_ref()
            .filter(|at| at.frame == id)
            .ok_or_else(|| Fault::refuse("stale_frame"))?;
        let fields = at
            .fields
            .as_ref()
            .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
        self.trace.field_reads += 1;
        let expected = self.targets.expected();
        if !after_input
            && fields.len() == expected.len()
            && fields.iter().zip(expected).all(|(f, r)| {
                f.row["container"].is_null()
                    && matches!(&r.native,Native::Field(prev) if rekey(f,prev))
            })
        {
            return fields
                .iter()
                .zip(expected)
                .map(|(f, old)| {
                    Ok(Row {
                        id: field_id(f)?,
                        ..old.clone()
                    })
                })
                .collect();
        }
        // Recompute the original names after changes. Never dispatch with
        // these names. Join the new publication to this whole projection.
        let original = &self
            .original
            .as_ref()
            .ok_or_else(|| Fault::refuse("stale_frame"))?
            .0
            .frame_id;
        self.trace.field_reads += 1;
        let stable = browser
            .port
            .owned_fields(&at.document, &b.w, original, b.sequence)?;
        browser
            .port
            .check_owned_document(&browser.profile, &b.x, &b.w, &at.document)?;
        require(stable.len() == fields.len(), "stale_browser_target")?;
        stable
            .iter()
            .zip(fields)
            .map(|(old, f)| {
                require(rekey(f, old), "stale_browser_target")?;
                Row::field(old, field_id(f)?)
            })
            .collect()
    }

    fn current_rows(&mut self, after_input: bool, edit: Option<&str>) -> Result<Vec<Row>> {
        let id = self.frame()?.frame_id.clone();
        if self.binding.owned_browser.is_some() {
            return timed("cdp", || self.browser_rows(&id, after_input, edit));
        }
        let b = &self.binding;
        let sample = b
            .program_edit
            .as_ref()
            .and_then(|e| e.publication.as_ref())
            .filter(|at| at.drawable == b.w && at.frame == id)
            .ok_or_else(|| Fault::refuse("stale_frame"))?
            .ax
            .sample()?;
        require(sample.receiver.tree_complete(), "ax_tree_incomplete")?;
        Ok(program_rows(&sample.snapshot, &id))
    }

    fn read_ax(
        &mut self,
        target: Option<&ax::Target>,
        window: &StepWindow<'_>,
    ) -> Result<ax::Walk> {
        let b = &self.binding;
        let reader = &mut self.targets.reader;
        if reader.is_none() {
            let access = b
                .program_edit
                .as_ref()
                .and_then(|p| p.raster_access.as_ref())
                .ok_or_else(|| Fault::refuse("ax_target_missing"))?;
            *reader = Some(access.run_reader()?);
        }
        let scope = ax::Scope {
            witness: b.w.clone(),
            title: x11::title(&b.x, b.w.xid)?,
        };
        window.check()?;
        self.trace.walks += 1;
        let walk = timed("atspi", || {
            reader
                .as_mut()
                .unwrap()
                .read(&scope, target, window.deadline())
        })?;
        if let Some((_, previous)) = self
            .targets
            .last
            .as_ref()
            .and_then(|last| last.walks.as_ref())
        {
            require(same_window(previous, &walk), "ax_app_changed")?;
        }
        window.check()?;
        Ok(walk)
    }
}

fn semantic_locator(step: &Step) -> Result<&Locator> {
    if step.is_read() {
        let mut state = step.wait_until.as_ref();
        if let Some(Predicate::Event { state: proof, .. }) = state {
            state = Some(proof);
        }
        if let Some(Predicate::Node { target, .. } | Predicate::Text { target, .. }) = state {
            return Ok(target);
        }
    }
    step.target
        .as_ref()
        .ok_or_else(|| Fault::refuse("unsupported_target"))
}

struct Selection {
    previous: Key,
    row: Row,
    rows: Vec<Row>,
    walk: Option<ax::Walk>,
}

pub(super) struct SemanticGuard<'s> {
    step: &'s Step,
    pin: Pin,
    selected: Selection,
    surface: Option<(Receiver, Rect, Vec<u8>)>,
}

impl SemanticGuard<'_> {
    pub(super) fn id(&self) -> &str {
        &self.selected.row.id
    }
}

impl Grounding<'_> {
    fn choose(&mut self, step: &Step, window: &StepWindow<'_>) -> Result<Selection> {
        let (key, relation) = self.targets.lookup(semantic_locator(step)?)?;
        let key = key.clone();
        let rows = self.current_rows(false, None)?;
        let previous = by_key(self.targets.expected(), &key)?;
        let anchor = if relation.is_none()
            && let Some(field) = previous.browser_field()
            && field.editable()
            && matches!(step.action, RunAction::Click {} | RunAction::Type { .. })
        {
            let (live, _) = current_control(field, rows.iter().filter_map(Row::browser_field))?;
            by_key(&rows, &Key::Field(field_id(live)?))?
        } else {
            let row = by_key(&rows, &key)?;
            require(
                previous.native == row.native,
                match key {
                    Key::Field(_) => "stale_browser_target",
                    _ => "ax_target_changed",
                },
            )?;
            row
        };
        let (row, walk) = match &key {
            Key::Control(t) => {
                let walk = self.read_ax(Some(t), window)?;
                let target = if let Some(rel) = relation {
                    let edges = if matches!(
                        rel,
                        Relation::ControlledBy { .. } | Relation::LabelledBy { .. }
                    ) {
                        let access = self
                            .binding
                            .program_edit
                            .as_ref()
                            .and_then(|p| p.raster_access.as_ref())
                            .ok_or_else(|| Fault::refuse("ax_target_missing"))?;
                        timed("atspi", || {
                            access.run_edges(&self.binding.w, &walk, window.deadline())
                        })?
                    } else {
                        Vec::new()
                    };
                    let transition = self.targets.last.as_ref().and_then(|t| t.walks.as_ref());
                    let child = ax_relation(&walk, t, rel, &edges, transition)?;
                    require(
                        self.read_ax(Some(&child), window)? == walk,
                        "ax_target_changed",
                    )?;
                    by_key(&rows, &Key::Control(child))?
                } else {
                    anchor
                };
                (target, Some(walk))
            }
            Key::Field(_) => {
                let r = match relation {
                    None => anchor,
                    Some(Relation::Child {
                        anchor: Anchor::Step(_),
                        role,
                        name,
                    }) if !name.trim().is_empty() => {
                        let parent = anchor
                            .browser_field()
                            .ok_or_else(|| Fault::refuse("look_first"))?
                            .backend();
                        let child = unique(
                            rows.iter().filter(|row| {
                                row.browser_field().is_some_and(|field| {
                                    field.popup_parent() == Some(parent)
                                        && field.popup_child(role, name)
                                })
                            }),
                            "look_first",
                        )
                        .map_err(|_| Fault::refuse("look_first"))?;
                        require(
                            by_key(self.targets.expected(), &child.key)?.native == child.native,
                            "look_first",
                        )?;
                        child
                    }
                    Some(Relation::FocusSuccessor { .. }) => {
                        let (from, to) = self
                            .targets
                            .last
                            .as_ref()
                            .and_then(|t| t.focus.as_ref())
                            .ok_or_else(|| Fault::refuse("relation_unproved"))?;
                        require(
                            *from == key && field_focus(&rows)?.as_ref() == Some(to),
                            "relation_unproved",
                        )?;
                        let r = by_key(&rows, to)?;
                        require(
                            by_key(self.targets.expected(), to)?.native == r.native,
                            "stale_browser_target",
                        )?;
                        r
                    }
                    // A projected container is not a direct parent, label
                    // or controller. The field transport proves no such edge.
                    Some(_) => return Err(Fault::refuse("relation_unproved")),
                };
                (r, None)
            }
            Key::Editor(_) => {
                require(relation.is_none(), "relation_unproved")?;
                (anchor, None)
            }
        };
        if let Native::Control(_) | Native::Editor(_) = &row.native {
            let b = &mut self.binding;
            let main = b.main();
            let multiple = b.dead.program.as_ref().is_some_and(|p| p.live.len() > 1);
            let title = x11::title(&b.x, b.w.xid)?;
            let target = match &row.native {
                Native::Control(c) => Some(c),
                _ => None,
            };
            let edit = b
                .program_edit
                .as_mut()
                .ok_or_else(|| Fault::refuse("ax_target_missing"))?;
            let current = edit.probe(
                &b.w,
                Some(&title),
                main,
                multiple,
                ProgramRead::Recheck(target),
            )?;
            let published = edit
                .publication
                .as_ref()
                .ok_or_else(|| Fault::refuse("stale_frame"))?
                .ax
                .sample()?;
            require(
                current.receiver == published.receiver,
                "ax_receiver_changed",
            )?;
            require(
                current.snapshot.targets == published.snapshot.targets
                    && current.snapshot.editable == published.snapshot.editable,
                "ax_target_changed",
            )?;
        }
        Ok(Selection {
            previous: if relation.is_none() {
                key
            } else {
                row.key.clone()
            },
            row: row.clone(),
            rows,
            walk,
        })
    }

    fn check_cell(&mut self, guard: &SemanticGuard<'_>, window: &StepWindow<'_>) -> Result<()> {
        self.validate(window)?;
        guard.pin.check(self.frame()?, window)?;
        let Some((receiver, cell, baseline)) = &guard.surface else {
            return Ok(());
        };
        let b = &self.binding;
        let point = guard.selected.row.framed(b)?;
        let center = (
            (point.x + point.w / 2) as u16,
            (point.y + point.h / 2) as u16,
        );
        let browser = b.owned_browser.is_some();
        let picture = &b.seen.picture;
        if *cell == extent(picture.width, picture.height) {
            self.trace.full += 1;
        } else {
            self.trace.narrow += 1;
        }
        x11::grabbed(&b.x, || {
            if browser {
                require(
                    x11::browser_surface(&b.x, &b.w)?.is_empty(),
                    "stale_browser_target",
                )?;
            } else {
                x11::unobscured(&b.x, &b.w)?;
            }
            receiver.check(&b.x, picture, center, x11::focus(&b.x, b.w.xid)?, |pid| {
                b.program.as_ref().map_or(pid == b.w.pid, |p| p.owned(pid))
            })?;
            let pixels = timed("observe_capture", || read_pixels(&b.x, picture, *cell))?;
            let blink = matches!(&guard.selected.row.native, Native::Editor(edit) if edit.focused)
                && (matches!(&guard.step.action, RunAction::Type { .. })
                    || matches!(&guard.step.action, RunAction::Key { keysym }
                        if crate::action::chord(keysym).is_ok_and(|(keys, _)| crate::action::caret_chord(&keys, false))));
            require(
                CaretRegion::holds(
                    baseline,
                    &pixels,
                    tuple(*cell),
                    blink.then(|| box_edges(tuple(point))),
                ),
                "stale_region",
            )
        })?;
        window.check()
    }

    fn resolve_semantic<'s>(
        &mut self,
        step: &'s Step,
        window: &StepWindow<'_>,
    ) -> Result<SemanticGuard<'s>> {
        require(self.ready, "run_stopped")?;
        window.check()?;
        self.targets.lookup(semantic_locator(step)?)?;
        self.start(window, false)?;
        let selected = self.choose(step, window)?;
        let area = selected.row.framed(self.binding)?;
        let (f, bytes, _) = self.live()?;
        let frame = extent(f.width, f.height);
        require(contains(frame, area), "outside_frame")?;
        let checked = if !step.is_read()
            && let Some(browser) = &self.binding.owned_browser
        {
            let field = by_key(self.targets.expected(), &selected.previous)?
                .browser_field()
                .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
            let action = match step.action {
                RunAction::Click {} => "click",
                RunAction::Type { .. } => "type",
                RunAction::Key { .. } => "key",
                _ => return Err(Fault::refuse("unsupported_action")),
            };
            let popups = self
                .targets
                .offer_popups
                .as_deref()
                .ok_or_else(|| Fault::refuse("stale_frame"))?;
            let at = browser
                .publication
                .as_ref()
                .filter(|at| at.frame == f.frame_id)
                .ok_or_else(|| Fault::refuse("stale_frame"))?;
            let dismissible = !at.popups.is_empty()
                && at.fields.as_deref().is_some_and(|fields| {
                    fields.iter().any(|row| {
                        row.row["focused"] == true
                            && row.row.get("select").is_some()
                            && row.backend() != field.backend()
                    })
                });
            let covered = popups.iter().any(|&p| x11::covers(p, field.center()));
            let select = field.row.get("select").is_some();
            let requested = matches!(step.expect, Some(Expect::Delivery {}));
            require(
                (!select
                    || action == "type"
                        && matches!(step.expect, Some(Expect::Value {} | Expect::Inferred {}))
                    || step.wait_until.is_some() && !requested)
                    && browser_actions(
                        browser.click && (!covered || dismissible),
                        browser.type_text,
                        browser.key,
                        field,
                    )
                    .contains(&action),
                "unsupported_capability",
            )?;
            let edit_key = matches!(&step.action, RunAction::Key { keysym }
                if field.edit_key(keysym));
            let edit = field.editable() && !select && (action != "key" || edit_key);
            require(
                !edit || !requested && !matches!(step.expect, Some(Expect::Document {})),
                "unsupported_expectation",
            )?;
            if action == "click" {
                let live = at.field(&selected.row.id)?;
                require(
                    dismissible || !at.popups.iter().any(|&p| x11::covers(p, live.center())),
                    "stale_browser_target",
                )?;
            }
            edit || select && action != "click" || dismissible && action == "click"
        } else {
            false
        };
        let surface = if checked {
            // The CDP edit path qualifies the hit, focus and crop before input.
            None
        } else {
            let point = ((area.x + area.w / 2) as u16, (area.y + area.h / 2) as u16);
            let cell = padded(area, frame, 1);
            Some((
                Receiver::read(self.binding, point)?,
                cell,
                Plane::new(frame, bytes)?.copy(cell)?,
            ))
        };
        let guard = SemanticGuard {
            step,
            pin: Pin::new(f, step, window)?,
            selected,
            surface,
        };
        self.check_cell(&guard, window)?;
        Ok(guard)
    }

    // Rejoin the CDP-proved receiver and its paint in the new publication.
    fn join_edit(
        &self,
        guard: &SemanticGuard<'_>,
        after: &[Row],
        proof: &Value,
    ) -> Result<Option<Key>> {
        let row = &guard.selected.row;
        let Some(field) = row.browser_field().filter(|field| field.editable()) else {
            return Ok(None);
        };
        if field.row.get("select").is_some() && proof["kind"] == "select_value" {
            return Ok(None);
        }
        let (kind, pad) = match &guard.step.action {
            RunAction::Click {} => ("focused_control", 8),
            RunAction::Type { .. } => ("field_value", 0),
            RunAction::Key { keysym } if field.edit_key(keysym) => ("field_key", 0),
            _ => return Ok(None),
        };
        if field.rich_editor() && matches!(guard.step.expect, Some(Expect::Inferred {})) {
            require(
                proof["kind"] == kind && proof["backend"] == field.backend(),
                "unjoined_effect",
            )?;
            let next = if proof["reresolved"] == true {
                unique(
                    after.iter().filter(|row| {
                        row.browser_field().is_some_and(|next| {
                            next.rich_editor()
                                && next.row["focused"] == true
                                && field.same_control(next)
                                && next.bounds() == field.bounds()
                        })
                    }),
                    "stale_browser_target",
                )?
            } else {
                edited_browser_row(after, &row.key, field, proof, kind != "focused_control")?
            };
            return Ok(Some(next.key.clone()));
        }
        let next = edited_browser_row(after, &row.key, field, proof, kind != "focused_control")?;
        if kind == "field_key" && proof["kind"] == kind && proof["caret_readback"] == true {
            return Ok(Some(next.key.clone()));
        }
        let (f, pixels, _) = self.live()?;
        let frame = extent(f.width, f.height);
        let crop =
            Plane::new(frame, pixels)?.copy(padded(row.framed(self.binding)?, frame, pad))?;
        require(
            proof["kind"] == kind && proof["visible_sha256"] == frame::digest(&crop),
            "visible_effect_unproved",
        )?;
        Ok(Some(next.key.clone()))
    }

    fn finish_semantic(
        &mut self,
        guard: SemanticGuard<'_>,
        proposal: Option<&str>,
        proof: &Value,
        window: &StepWindow<'_>,
    ) -> Result<()> {
        if proposal.is_some() {
            self.succeed(&guard, window)?;
        } else {
            self.validate(window)?;
            guard.pin.check(self.frame()?, window)?;
        }
        let edit = if proof["kind"] == "field_value" {
            Some(
                proof["sha256"]
                    .as_str()
                    .ok_or_else(|| Fault::refuse("unjoined_effect"))?,
            )
        } else {
            None
        };
        let after = self.current_rows(proposal.is_some(), edit)?;
        self.hand_over(guard, after, proposal, proof, window)
    }

    /// The provider owns delivery and proof. Accept a successor only after
    /// exactly one spent grant and one known control advance.
    pub(super) fn succeed(
        &mut self,
        guard: &SemanticGuard<'_>,
        window: &StepWindow<'_>,
    ) -> Result<()> {
        let (b, pin) = (&self.binding, &guard.pin);
        require(
            !b.uncertain
                && b.grant.is_none()
                && b.credits.contains(&pin.frame)
                && pin.epoch.checked_add(1) == Some(b.control)
                && pin.sequence == b.sequence,
            "unjoined_effect",
        )?;
        self.control = b.control;
        self.capture(window)
    }

    /// The next step starts from the page that a delivery's condition left,
    /// not from the one that its click did.
    pub(super) fn finish_delivery(
        &mut self,
        guard: SemanticGuard<'_>,
        proposal: &str,
        window: &StepWindow<'_>,
    ) -> Result<()> {
        let end = window
            .deadline()
            .min(Instant::now() + Duration::from_secs(1));
        let after = loop {
            self.capture(window)?;
            match self.current_rows(true, None) {
                // The condition can be met while its controls still move.
                Err(e) if e.code == "stale_browser_target" && retry_poll(end) => {}
                rows => break rows?,
            }
        };
        self.hand_over(guard, after, Some(proposal), &Value::Null, window)
    }

    fn hand_over(
        &mut self,
        guard: SemanticGuard<'_>,
        after: Vec<Row>,
        proposal: Option<&str>,
        proof: &Value,
        window: &StepWindow<'_>,
    ) -> Result<()> {
        let popups = proposal
            .and(self.binding.owned_browser.as_ref())
            .and_then(|b| b.publication.as_ref())
            .map(|at| at.popups.clone());
        let joined = if proposal.is_some() {
            self.join_edit(&guard, &after, proof)?
        } else {
            require(after == guard.selected.rows, "stale_target")?;
            None
        };
        let SemanticGuard { pin, selected, .. } = guard;
        // A committed input repaints its own control. A later dependent point
        // cannot claim that box, but a read-only step repaints nothing.
        #[cfg(test)]
        let visual_effect = proposal
            .is_some()
            .then(|| selected.row.framed(self.binding))
            .transpose()?;
        let key = joined.unwrap_or(selected.row.key);
        let focus = field_focus(&selected.rows)?
            .zip(field_focus(&after)?)
            .filter(|(old, new)| old != new && proposal.is_some());
        let walks = if let Some(before) = selected.walk {
            let walk = self.read_ax(None, window)?;
            require(same_window(&before, &walk), "ax_app_changed")?;
            require(proposal.is_some() || before == walk, "ax_target_changed")?;
            Some((before, walk))
        } else {
            None
        };
        self.validate(window)?;
        self.pending = Some(Pending {
            pin,
            proposal: proposal.map(str::to_owned),
            #[cfg(test)]
            visual_effect,
            stimulus: None,
            semantic: Some(Transition {
                previous: selected.previous,
                key,
                after,
                popups,
                evidence: FocusTransition { walks, focus },
            }),
        });
        Ok(())
    }
}

struct Reprobe<'a, 'b, 's> {
    run: &'a mut Grounding<'b>,
    guard: &'a SemanticGuard<'s>,
}

// No event can certify a target. Each reactor probe rejoins the provider
// and samples the actual receiver's pixels under a fresh server grab.
impl Source for Reprobe<'_, '_, '_> {
    type Output = ();
    fn arm(&mut self, window: &StepWindow<'_>) -> Result<()> {
        window.check()
    }
    fn drain(&mut self, window: &StepWindow<'_>) -> Result<()> {
        self.run.validate(window)
    }
    fn fence(&mut self, window: &StepWindow<'_>) -> Result<()> {
        window.check()
    }
    fn probe(&mut self, _: &Watermark, window: &StepWindow<'_>) -> Result<Probe<()>> {
        let live = self.run.choose(self.guard.step, window)?;
        let issued = &self.guard.selected;
        require(
            live.row == issued.row && live.rows == issued.rows && live.walk == issued.walk,
            "stale_target",
        )?;
        self.run.check_cell(self.guard, window)?;
        Ok(Probe::Ready(()))
    }
}

#[allow(dead_code, reason = "private run executor seam")]
impl Grounding<'_> {
    pub(super) fn semantic<'s>(
        &mut self,
        step: &'s Step,
        window: &StepWindow<'_>,
    ) -> Result<SemanticGuard<'s>> {
        let start = Instant::now();
        let result = with_child_deadline(window.deadline(), || self.resolve_semantic(step, window));
        self.trace.successor_ns = ns(start);
        if result.is_err() {
            self.ready = false;
            self.retire();
        }
        result
    }

    /// The issued target must still be live, in place and unchanged.
    pub(super) fn admit(
        &mut self,
        guard: &SemanticGuard<'_>,
        window: &mut StepWindow<'_>,
    ) -> Result<()> {
        guard.pin.check(self.frame()?, window)?;
        window.observe(&mut Reprobe { run: self, guard })
    }

    /// The caller supplies its existing provider executor, or a read-only
    /// predicate verifier for a PASSED step. Only a fresh ID crosses this seam.
    pub(super) fn execute_semantic(
        &mut self,
        guard: SemanticGuard<'_>,
        proposal: Option<&str>,
        window: &mut StepWindow<'_>,
        execute: impl FnOnce(&mut Binding, &str, &mut StepWindow<'_>) -> Result<Value>,
    ) -> Result<Value> {
        let result = with_child_deadline(window.deadline(), || {
            require(
                guard.step.is_read() == proposal.is_none(),
                "invalid_input_step",
            )?;
            self.admit(&guard, window)?;
            let proof = execute(self.binding, guard.id(), window)?;
            require(
                !proof.is_null() && proof["kind"] != "unproved",
                "unjoined_effect",
            )?;
            if proof["kind"] == "modal_opened"
                || matches!(guard.step.action, RunAction::Type { .. })
                    && proof["kind"] == "document_changed"
            {
                // No target set survives a dialog or a document replacement.
                self.retire();
                return Ok(proof);
            }
            self.finish_semantic(guard, proposal, &proof, window)?;
            Ok(proof)
        });
        if result.is_err() {
            self.retire();
        }
        result
    }
}
