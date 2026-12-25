//! Native passive X11 presentation. Only an acknowledged take opens an input channel. A small process
//! keeps that channel and releases the human's input if the window closes.
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use serde_json::{Value, json};
use signal_hook::consts::{SIGINT, SIGTERM};
use standpoint_engine::{
    Fault, Result,
    action::mono_ns,
    authority::{Operation, custody::Input},
    frame::{self, Frame},
    ipc::{self, Control},
    require, token,
    vm::endpoint,
    x11::{self, X},
};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::{BufRead, BufReader, Write},
    os::{
        fd::{AsFd, AsRawFd, OwnedFd},
        unix::{fs::FileExt, net::UnixStream, process::CommandExt},
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc, LazyLock,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
use x11rb::{
    connection::Connection,
    errors::{ConnectionError, ReplyError},
    protocol::{ErrorKind, Event, xkb, xproto::*},
    rust_connection::{PollMode, Stream},
    wrapper::ConnectionExt as _,
};

const BAR: u32 = 32;
const FOOTER: u16 = 60;
/// X11 budget of one paint observation, and of releasing the server after it.
const OBSERVE: Duration = Duration::from_secs(3);
/// Receipt lines that may wait behind a stalled stdout reader.
const RECEIPT_QUEUE: usize = 1024;
const FORWARDED: Duration = Duration::from_millis(100);
const POLL: Duration = Duration::from_millis(80);
/// Pace of a desktop window that is hidden, or whose picture stopped changing.
const STILL: Duration = Duration::from_millis(250);
const LIVE: Duration = Duration::from_secs(2);
const OWNER_REFRESH: Duration = Duration::from_millis(500);
const WINDOW_CLOSED: &str = "\"window_closed\"\n";
const RETURN_HINT: &str = "Ctrl+Shift+Pause";
const BACKGROUND: [u8; 3] = [20; 3];
const HUMAN_ICON: [u8; 3] = [255, 150, 60];
const EVENT_BATCH: usize = 128;
type PendingPaint = (serde_json::Value, u16, u16, bool);

struct Viewer {
    peer: ipc::PeerPin,
    session: String,
    place: Place,
    seat: Seat,
    x: X,
    /// The observation's own connection to the seat, opened on first use and again after a
    /// runtime fault; `x` restores focus and never carries an observation.
    observer: Option<X>,
    surface: Option<Surface>,
    frame: Option<Frame>,
    pixels: Vec<u8>,
    uploaded: Vec<u8>,
    /// The human's turn.
    control: Option<Hold>,
    returning: bool,
    keyboard_button: bool,
    owner: Option<(u64, Bar)>,
    owner_since: u64,
    last_live: Instant,
    /// Why no other picture will come.
    ended: Option<Bar>,
    bar: Bar,
    bar_height: u16,
    title: String,
    /// A click on the button that has no answer yet.
    asked: Option<Hold>,
    prior_focus: Option<u32>,
    /// The left button went down on the bar's button.
    pressed: bool,
    pointer: Option<(i16, i16)>,
    /// Where the window shows its last complete presentation, and the size of that frame. Input
    /// has no meaning while there is none.
    presented: Option<(Layout, (u16, u16))>,
    /// Where the pointer last was on the picture.
    at: (u16, u16),
    hidden: bool,
    ready: bool,
    dirty: bool,
    repaired: bool,
    picture_dirty: bool,
    try_early: bool,
    invalidated: Option<&'static str>,
    paints: u64,
    coalesced: u64,
    /// Samples since the picture last changed.
    still: u32,
    steals: u64,
    /// Last submitted presentation awaiting observation: its paint event, content size and
    /// whether the window could still be showing its content from an earlier presentation.
    pending: Option<PendingPaint>,
    shown: Shown,
    trace: bool,
    measurement: Option<ipc::events::Sink>,
    stop: Arc<AtomicBool>,
    poll: Instant,
}
/// An X display and the authority file that opens it.
struct Seat {
    number: u16,
    authority: PathBuf,
    /// The person's own display, which only this window uses.
    desktop: bool,
    forwarded: bool,
}
/// What a window is for.
enum Place {
    Endpoints,
    /// The picture at its own size on a private seat, where every paint is witnessed.
    Fixed((i16, i16)),
    /// A window of the user's desktop with this title. It asks for no focus when `quiet`.
    Desktop {
        quiet: bool,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bar {
    Ai,
    Taking,
    Human,
    Returning,
    OtherHuman,
    Unavailable,
    Exited,
    Lost,
    NoPicture,
}

fn surface(width: u32, height: u32, bar: u32) -> (u32, u32) {
    let minimum = (300 * bar).div_ceil(FOOTER.into()).max(300);
    (width.max(minimum), height + bar)
}

impl Bar {
    fn text(self) -> &'static str {
        match self {
            Self::Ai => "Watching",
            Self::Taking => "Taking control…",
            Self::Human => "You have control",
            Self::Returning => "Returning to AI…",
            Self::OtherHuman => "Human has control",
            Self::Unavailable => "Control unavailable",
            Self::Exited => "Session ended · last picture",
            Self::Lost => "Display lost · last picture",
            Self::NoPicture => "No live picture",
        }
    }

    fn button(self) -> Option<&'static str> {
        match self {
            Self::Ai | Self::Taking => Some("Take control"),
            Self::Human | Self::Returning => Some("Return to AI"),
            _ => None,
        }
    }

    fn dim(self) -> bool {
        matches!(self, Self::Exited | Self::Lost | Self::NoPicture)
    }
}
/// Where a window shows the picture, `[left, top, width, height]`, above its bar.
#[derive(Clone, Copy)]
struct Layout {
    picture: [u16; 4],
    footer: [u16; 4],
    pill: Pill,
}
impl Layout {
    /// Fit the whole picture above the footer without changing its aspect ratio.
    fn fit(
        size: (u16, u16),
        (width, height): (u16, u16),
        scale: u16,
        bar: u16,
        state: Bar,
    ) -> Self {
        let (pill, strip, bar) = Pill::fit(size.0, bar.min(size.1), state);
        let room = size.1 - bar;
        let k = f32::from(scale)
            .min(f32::from(size.0) / f32::from(width))
            .min(f32::from(room) / f32::from(height));
        let [w, h] = [width, height].map(|n| (f32::from(n) * k).round() as u16);
        let top = (room - h) / 2;
        Self {
            picture: [(size.0 - w) / 2, top, w, h],
            footer: [(size.0 - strip) / 2, top + h, strip, bar],
            pill,
        }
    }
    /// The session's pixel under a point of the window.
    fn point(&self, (x, y): (i16, i16), (width, height): (u16, u16)) -> Option<(u16, u16)> {
        let [left, top, w, h] = self.picture;
        let axis = |at: i16, from: u16, shown: u16, real: u16| {
            let at = u32::try_from(i32::from(at) - i32::from(from)).ok()?;
            (at < u32::from(shown))
                .then(|| ((2 * at + 1) * u32::from(real) / (2 * u32::from(shown))) as u16)
        };
        Some((axis(x, left, w, width)?, axis(y, top, h, height)?))
    }
    fn on_button(&self, (x, y): (i16, i16)) -> bool {
        let Some((left, right)) = self.pill.button else {
            return false;
        };
        let [ox, oy, _, h] = self.footer;
        let (x, y) = (i32::from(x) - i32::from(ox), i32::from(y) - i32::from(oy));
        let radius = f32::from(self.pill.px(26)) / 2.0;
        let dy = y as f32 + 0.5 - f32::from(self.pill.middle);
        let dx = (f32::from(left) - x as f32 - 0.5 + radius)
            .max(x as f32 + 0.5 - f32::from(right) + radius)
            .max(0.0);
        (0..i32::from(h)).contains(&y) && dx * dx + dy * dy < radius * radius
    }
}
/// `rgb` at another size. Each pixel is the mean of the source pixels that it touches.
fn resize(rgb: &[u8], (width, height): (u16, u16), (w, h): (u16, u16)) -> Vec<u8> {
    let span = |i: u16, from: u16, to: u16| {
        let (i, from, to) = (usize::from(i), usize::from(from), usize::from(to));
        i * from / to..((i + 1) * from).div_ceil(to)
    };
    let pixels = rgb.as_chunks::<3>().0;
    let mut out = Vec::with_capacity(3 * usize::from(w) * usize::from(h));
    for y in 0..h {
        for x in 0..w {
            let (mut sum, mut count) = ([0; 3], 0);
            for row in span(y, height, h) {
                for pixel in &pixels[row * usize::from(width)..][span(x, width, w)] {
                    for (sum, &value) in sum.iter_mut().zip(pixel) {
                        *sum += u32::from(value);
                    }
                    count += 1;
                }
            }
            out.extend(sum.map(|sum| (sum / count) as u8));
        }
    }
    out
}

/// Widths include the side bearings. tools/viewer_labels.py bakes this small,
/// closed vocabulary at the common desktop scales. No font lookup on the seat.
const MASKS: &[(&str, u16)] = &[
    ("Watching", 64),
    ("You have control", 112),
    ("Take control", 84),
    ("Return to AI", 84),
    ("Ctrl+Shift+Pause", 96),
    ("Taking control…", 108),
    ("Returning to AI…", 116),
    ("Human has control", 128),
    ("Control unavailable", 132),
    ("Session ended · last picture", 184),
    ("Display lost · last picture", 168),
    ("No live picture", 100),
    ("@eye", 16),
    ("@pointer", 16),
];
const ROW_HEIGHTS: [usize; 4] = [16, 20, 32, 64];
static MASK_PIXELS: LazyLock<(usize, Vec<u8>)> = LazyLock::new(|| {
    let decoder = png::Decoder::new(std::io::Cursor::new(include_bytes!("viewer-labels.png")));
    let mut reader = decoder.read_info().expect("viewer label header");
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).expect("viewer label masks");
    assert_eq!(info.color_type, png::ColorType::Grayscale);
    assert_eq!(
        info.height as usize,
        MASKS.len() * ROW_HEIGHTS.iter().sum::<usize>()
    );
    (info.width as usize, pixels)
});

fn mask(label: &str) -> (usize, u16) {
    let row = MASKS
        .iter()
        .position(|&(name, _)| name == label)
        .expect("viewer label");
    (row, MASKS[row].1)
}

/// Same window coordinates for input and paint. The face is 26 logical
/// pixels high and wholly outside the picture.
#[derive(Clone, Copy)]
struct Pill {
    scale: f32,
    middle: u16,
    width: u16,
    height: u16,
    button: Option<(u16, u16)>,
}

impl Pill {
    /// The widest state fits in 280 units. Step down in quarter scales
    /// on resize so the minimum window uses the native 1x masks.
    fn fit(width: u16, bar: u16, state: Bar) -> (Self, u16, u16) {
        let room = f32::from(width) / 280.0;
        let limit = if room < 1.0 {
            room
        } else {
            (room * 4.0).floor() / 4.0
        };
        let scale = (f32::from(bar) / f32::from(FOOTER)).max(1.0).min(limit);
        let px = |n: u16| (f32::from(n) * scale).round() as u16;
        let bar = bar.min(px(FOOTER).max(BAR as u16));
        let strip = width.min(px(312).max(1));
        let action = state.button().map(|_| px(100));
        let content = mask(state.text()).1;
        let width_px = if let Some(button) = action {
            px(12 + 16 + 6 + content + 10 + 6) + button
        } else {
            px(32 + content)
        };
        let height = px(38).min(bar);
        // Leave more space below for the shadow. A fixed seat has no spare margin.
        let middle = (bar / 2).saturating_sub(px(3).min(bar.saturating_sub(px(32)) / 2));
        let width_px = width_px.min(strip);
        let right = ((strip + width_px) / 2).saturating_sub(px(6));
        let pill = Self {
            scale,
            middle,
            width: width_px,
            height,
            button: action.map(|w| (right.saturating_sub(w), right)),
        };
        (pill, strip, bar)
    }

    fn px(self, n: u16) -> u16 {
        (f32::from(n) * self.scale).round() as u16
    }
}

/// Blend coverage before converting to the surface's native pixel format.
struct Footer {
    width: usize,
    pixels: Vec<[u8; 3]>,
}

impl Footer {
    fn blend(&mut self, x: usize, y: usize, color: [u8; 3], alpha: u8) {
        let p = &mut self.pixels[y * self.width + x];
        let a = u16::from(alpha);
        for (channel, value) in p.iter_mut().zip(color) {
            *channel = ((u16::from(*channel) * (255 - a) + u16::from(value) * a + 127) / 255) as u8;
        }
    }

    fn label(&mut self, label: &str, center: u16, middle: u16, pill: Pill, color: [u8; 3]) {
        let (row, width) = mask(label);
        let (stride, atlas) = &*MASK_PIXELS;
        let (w, h) = (usize::from(pill.px(width)), usize::from(pill.px(16)));
        // Use native coverage where available. Downsample the largest layer elsewhere.
        let layer = ROW_HEIGHTS
            .iter()
            .position(|&n| n == h && usize::from(width) * n / 16 == w)
            .unwrap_or(ROW_HEIGHTS.len() - 1);
        let top = ROW_HEIGHTS[..layer].iter().sum::<usize>() * MASKS.len();
        let src_h = ROW_HEIGHTS[layer];
        let src_w = usize::from(width) * src_h / 16;
        let start = (top + row * src_h) * stride;
        let left = usize::from(center).saturating_sub(w / 2);
        let y0 = usize::from(middle).saturating_sub(h / 2);
        let height = self.pixels.len() / self.width;
        for y in 0..h.min(height.saturating_sub(y0)) {
            for x in 0..w.min(self.width.saturating_sub(left)) {
                let alpha = if (w, h) == (src_w, src_h) {
                    atlas[start + y * stride + x]
                } else {
                    // Area average for other DPI values and very narrow windows.
                    let mut sum = 0u32;
                    let mut count = 0;
                    for v in y * src_h / h..((y + 1) * src_h).div_ceil(h) {
                        let line = start + v * stride;
                        for u in x * src_w / w..((x + 1) * src_w).div_ceil(w) {
                            sum += u32::from(atlas[line + u]);
                            count += 1;
                        }
                    }
                    (sum / count) as u8
                };
                self.blend(left + x, y0 + y, color, alpha);
            }
        }
    }

    /// Distance from a pixel centre to a horizontal capsule. One physical
    /// pixel of partial coverage keeps the curves smooth at fractional DPI.
    fn capsule(&mut self, center: (f32, f32), size: (u16, u16), shade: u8, blur: f32) {
        let (cx, cy) = center;
        let r = f32::from(size.1) / 2.0;
        let half = f32::from(size.0) / 2.0;
        let pad = 3.0 * blur + 1.0;
        let x0 = (cx - half - pad) as usize;
        let x1 = self.width.min((cx + half + pad).ceil() as usize);
        let y0 = (cy - r - pad) as usize;
        let y1 = (self.pixels.len() / self.width).min((cy + r + pad).ceil() as usize);
        for y in y0..y1 {
            let dy = y as f32 + 0.5 - cy;
            for x in x0..x1 {
                let dx = ((x as f32 + 0.5 - cx).abs() - (half - r)).max(0.0);
                let d = (dx * dx + dy * dy).sqrt() - r;
                let coverage = if blur > 0.0 {
                    0.55 * (-0.5 * (d.max(0.0) / blur).powi(2)).exp()
                } else {
                    (0.5 - d).clamp(0.0, 1.0)
                };
                self.blend(x, y, [shade; 3], (255.0 * coverage).round() as u8);
            }
        }
    }

    fn render(layout: &Layout, state: Bar, hover: bool, pressed: bool, focused: bool) -> Vec<u8> {
        let [_, _, w, h] = layout.footer;
        if w == 0 || h == 0 {
            return Vec::new();
        }
        let p = layout.pill;
        let mut canvas = Self {
            width: w.into(),
            pixels: vec![BACKGROUND; usize::from(w) * usize::from(h)],
        };
        let cy = p.middle;
        let center = (f32::from(w) / 2.0, f32::from(cy));
        let size = (p.width, p.height);
        let edge = p.px(1).max(1) * 2;
        canvas.capsule((center.0, center.1 + 4.0 * p.scale), size, 0, 4.0 * p.scale);
        canvas.capsule(center, size, 49, 0.0);
        canvas.capsule(
            center,
            (p.width.saturating_sub(edge), p.height.saturating_sub(edge)),
            31,
            0.0,
        );

        if let (Some((left, right)), Some(action)) = (p.button, state.button()) {
            let human = state == Bar::Human;
            let watching = state == Bar::Ai;
            let status = if human { 245 } else { 183 };
            let x = (w - p.width) / 2 + p.px(20);
            let (icon, color) = if matches!(state, Bar::Human | Bar::Returning) {
                ("@pointer", HUMAN_ICON)
            } else {
                ("@eye", [status; 3])
            };
            canvas.label(icon, x, cy, p, color);
            let text_x = x + p.px(14 + mask(state.text()).1 / 2);
            if human {
                canvas.label(
                    state.text(),
                    text_x,
                    cy.saturating_sub(p.px(6)),
                    p,
                    [status; 3],
                );
                canvas.label(RETURN_HINT, text_x, cy + p.px(7), p, [166; 3]);
            } else {
                canvas.label(state.text(), text_x, cy, p, [status; 3]);
            }

            let button = (f32::from(left + right) / 2.0, center.1);
            let (bw, bh) = (right - left, p.px(26));
            if focused && watching {
                canvas.capsule(button, (bw + 3 * edge, bh + 3 * edge), 245, 0.0);
                canvas.capsule(button, (bw + edge, bh + edge), 31, 0.0);
            }
            let (face, ink) = match (watching, human, pressed, hover) {
                (true, _, true, _) => (196, 24),
                (true, _, _, true) => (255, 24),
                (true, _, _, _) => (245, 24),
                (_, true, true, _) => (66, 245),
                (_, true, _, true) => (52, 245),
                (_, true, _, _) => (39, 245),
                _ => (39, 166),
            };
            canvas.capsule(button, (bw, bh), face, 0.0);
            canvas.label(action, (left + right) / 2, cy, p, [ink; 3]);
        } else {
            canvas.label(state.text(), w / 2, cy, p, [183; 3]);
        }
        canvas.pixels.into_flattened()
    }
}

#[test]
fn footer_fits_and_never_targets_picture() {
    for bar in [32, 60, 75, 120, 240] {
        for width in [180, 300, 360, 540, 960, 1920] {
            let picture = Layout::fit((width, 800), (960, 540), 1, bar, Bar::Ai).picture;
            for state in [
                Bar::Ai,
                Bar::Human,
                Bar::Taking,
                Bar::Returning,
                Bar::Unavailable,
                Bar::OtherHuman,
                Bar::NoPicture,
                Bar::Lost,
                Bar::Exited,
            ] {
                let shown = Layout::fit((width, 800), (960, 540), 1, bar, state);
                let [x, y, w, h] = shown.footer;
                let p = shown.pill;
                assert_eq!(shown.picture, picture);
                if width >= 300 && bar >= 60 {
                    assert_eq!(p.height, p.px(38));
                    assert!(
                        p.middle - p.height / 2 >= 8 && h - p.middle - p.height.div_ceil(2) >= 8
                    );
                }
                assert!(x + w <= width && y + h <= 800 && p.width <= w);
                assert_eq!(y, shown.picture[1] + shown.picture[3]);
                assert_eq!(p.button.is_some(), state.button().is_some());
                if let Some((l, r)) = p.button {
                    let mid = (y + p.middle) as i16;
                    let first = (x + l) as i16;
                    assert!(shown.on_button((first, mid)));
                    assert!(!shown.on_button((first, mid - p.px(13) as i16)));
                    assert!(!shown.on_button((first - 1, mid)));
                    assert!(!shown.on_button(((x + r) as i16, mid)));
                    assert!(!shown.on_button((first, y as i16 - 1)));
                    let pill_left = (x + (w - p.width) / 2) as i16;
                    for offset in [20, 34 + mask(state.text()).1 / 2] {
                        assert!(!shown.on_button((pill_left + p.px(offset) as i16, mid)));
                    }
                    assert!(shown.point((first, mid), (960, 540)).is_none());
                    assert!(p.px(mask(state.text()).1) + p.px(34) <= l - (w - p.width) / 2 + 1);
                    assert!(p.px(mask(state.button().unwrap()).1) < r - l);
                } else {
                    assert!(p.px(mask(state.text()).1) < p.width);
                }
            }
        }
    }
    let minimum = Layout::fit((300, FOOTER), (960, 540), 1, FOOTER, Bar::Human);
    assert_eq!(minimum.picture[3], 0);
    assert_eq!(minimum.footer[3], FOOTER);
    assert_eq!(minimum.pill.height, 38);
}

#[test]
fn footer_masks_have_ink_and_clear_side_bearings() {
    let (stride, atlas) = &*MASK_PIXELS;
    let mut start = 0;
    for h in ROW_HEIGHTS {
        for &(name, width) in MASKS {
            let w = usize::from(width) * h / 16;
            let pixels = &atlas[start..start + stride * h];
            assert!(
                pixels
                    .chunks_exact(*stride)
                    .any(|row| row[..w].iter().any(|&v| v > 150)),
                "{name}"
            );
            assert!(
                pixels[..w]
                    .iter()
                    .chain(&pixels[(h - 1) * stride..][..w])
                    .all(|&v| v < 128),
                "{name}"
            );
            assert!(
                pixels
                    .chunks_exact(*stride)
                    .all(|row| row[0] < 128 && row[w - 1] < 128),
                "{name}"
            );
            start += stride * h;
        }
    }
}

#[test]
fn footer_masks_and_button_feedback() {
    for bar in [60, 75, 120] {
        for state in [Bar::Ai, Bar::Human] {
            let shown = Layout::fit((900, 600), (800, 400), 1, bar, state);
            let idle = Footer::render(&shown, state, false, false, false);
            let hover = Footer::render(&shown, state, true, false, false);
            let pressed = Footer::render(&shown, state, true, true, false);
            assert!(idle != hover && hover != pressed && pressed != idle);
            assert_eq!(
                idle.chunks_exact(3).any(|p| p == HUMAN_ICON),
                state == Bar::Human
            );
        }
    }
}

/// Digests presented since the last proven paint: the window could still show any of them. A fixed
/// Bloom filter bounds the memory; a false hit only withholds a receipt, a presented digest always hits.
struct Shown(Box<[u64]>);
impl Shown {
    fn new() -> Self {
        Self(vec![0; 1 << 16].into_boxed_slice())
    }
    /// Four positions taken from a hex SHA-256; any other string has none and always hits.
    fn bits(sha: &str) -> Option<[usize; 4]> {
        let mut bits = [0; 4];
        for (i, bit) in bits.iter_mut().enumerate() {
            let hex = sha
                .get(6 * i..6 * i + 6)
                .filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit()))?;
            *bit = usize::from_str_radix(hex, 16).ok()? % (64 << 16);
        }
        Some(bits)
    }
    fn contains(&self, sha: &str) -> bool {
        Self::bits(sha)
            .is_none_or(|bits| bits.iter().all(|&i| self.0[i / 64] & (1 << (i % 64)) != 0))
    }
    fn insert(&mut self, sha: &str) {
        for i in Self::bits(sha).into_iter().flatten() {
            self.0[i / 64] |= 1 << (i % 64);
        }
    }
}
/// Receipt lines leave through one writer thread, so a stalled reader costs evidence, never input
/// or cleanup. Lines stay whole and in order; once `RECEIPT_QUEUE` wait, later ones are dropped.
struct Receipts {
    queue: mpsc::SyncSender<String>,
    writer: thread::JoinHandle<()>,
    dropped: Cell<u64>,
}
thread_local! { static RECEIPTS: RefCell<Option<Receipts>> = const { RefCell::new(None) }; }
impl Receipts {
    fn open(mut out: impl Write + Send + 'static) {
        let (queue, lines) = mpsc::sync_channel::<String>(RECEIPT_QUEUE);
        let writer = thread::spawn(move || {
            for line in lines {
                // A closed stdout loses evidence, never the viewer.
                if out
                    .write_all(line.as_bytes())
                    .and_then(|()| out.flush())
                    .is_err()
                {
                    return;
                }
            }
        });
        RECEIPTS.set(Some(Self {
            queue,
            writer,
            dropped: Cell::new(0),
        }));
    }
    /// End the queue and give the writer up to `wait` to deliver it: the lines dropped, and whether
    /// every other line left.
    fn close(wait: Duration) -> (u64, bool) {
        let Some(Self {
            queue,
            writer,
            dropped,
        }) = RECEIPTS.take()
        else {
            return (0, true);
        };
        drop(queue);
        let end = Instant::now() + wait;
        while !writer.is_finished() && Instant::now() < end {
            thread::sleep(Duration::from_millis(2));
        }
        (dropped.get(), writer.is_finished())
    }
}
/// One receipt event per stdout line, queued without waiting for the reader.
fn emit(event: serde_json::Value) {
    RECEIPTS.with_borrow(|receipts| {
        if let Some(r) = receipts
            && r.queue.try_send(format!("{event}\n")).is_err()
        {
            r.dropped.set(r.dropped.get() + 1);
        }
    });
}
/// RGB of the `width`×`height` rectangle at `at` in `drawable`, with the image's depth and visual.
fn read_rgb(
    x: &X,
    drawable: u32,
    at: (i16, i16),
    width: u16,
    height: u16,
) -> Result<(Vec<u8>, u8, u32)> {
    let image = x
        .get_image(
            ImageFormat::Z_PIXMAP,
            drawable,
            at.0,
            at.1,
            width,
            height,
            u32::MAX,
        )?
        .reply()?;
    let setup = x.setup();
    let format = setup.pixmap_formats.iter().find(|f| f.depth == image.depth);
    let visual = setup.roots[0]
        .allowed_depths
        .iter()
        .filter(|d| d.depth == image.depth)
        .flat_map(|d| &d.visuals)
        .find(|v| v.visual_id == image.visual);
    let (Some(format), Some(visual)) = (format, visual) else {
        return Err(Fault::refuse("unsupported_visual"));
    };
    let rgb = frame::normalize(
        width,
        height,
        *format,
        *visual,
        setup.image_byte_order,
        &image.data,
    )?;
    Ok((rgb, image.depth, image.visual))
}
/// The observed window must be exactly the submitted surface, gutter and bar included, on a display
/// whose X11 pixels are what it shows. Returns the content extent: the only pixels sampled.
fn qualify(
    w: &x11::Witness,
    width: u16,
    height: u16,
    xwayland: bool,
    compositor: u32,
) -> Result<usize> {
    require(
        (u32::from(w.width), u32::from(w.height)) == surface(width.into(), height.into(), BAR),
        "presentation_geometry_changed",
    )?;
    // Xwayland or a compositing manager can cover the window with pixels X11 never sees; the
    // legacy observer held both unproved too.
    require(!xwayland, "coverage_xwayland")?;
    require(compositor == 0, "coverage_compositor")?;
    frame::extent(width, height)
}
/// One observation under a server grab on the observer's connection, so identity, geometry,
/// stacking, coverage and both pixel samples describe the same moment.
fn observe(x: &X, xid: u32, sha: &str, width: u16, height: u16) -> Result<()> {
    let pid = std::process::id();
    let since = x11::start(pid)?;
    x11::grabbed(x, || {
        let seen = (|| -> Result<()> {
            let w = x11::witness(x, xid, pid, since)?;
            let xwayland = x.query_extension(b"XWAYLAND")?.reply()?.present;
            let compositor = match x.intern_atom(true, b"_NET_WM_CM_S0")?.reply()?.atom {
                0 => 0,
                cm => x.get_selection_owner(cm)?.reply()?.owner,
            };
            qualify(&w, width, height, xwayland, compositor)?;
            x11::unobscured(x, &w)?;
            let (content, depth, visual) = read_rgb(x, xid, (0, 0), width, height)?;
            require((depth, visual) == (w.depth, w.visual), "visual_mismatch")?;
            require(frame::digest(&content) == sha, "digest_mismatch")?;
            let (root, ..) = read_rgb(x, x11::root(x), (w.x, w.y), width, height)?;
            require(frame::digest(&root) == sha, "root_mismatch")
        })();
        // A spent observation budget must still release the server.
        x11::deadline(Instant::now() + OBSERVE);
        Ok(seen)
    })?
}
/// Close a paint with its observation, which runs only when no earlier presentation the window
/// could still show has the same pixels. A runtime fault once `end`, the X11 deadline armed for
/// it, has passed is a timeout. A proof leaves this digest the only one the window can show; any
/// other outcome adds it to them. On redraw, a failed early probe leaves the submission pending
/// for the normal poll, which may see pixels that had not reached the root yet.
fn settle(
    pending: &mut Option<PendingPaint>,
    end: Instant,
    shown: &mut Shown,
    early: bool,
    observe: impl FnOnce(&str, u16, u16) -> Result<()>,
) -> Option<serde_json::Value> {
    let (paint, width, height, repeated) = pending.as_ref()?;
    let sha = paint["sha256"].as_str().unwrap_or_default();
    let seen = if *repeated {
        Err(Fault::refuse("repeated_pixels"))
    } else {
        observe(sha, *width, *height)
    };
    if early && (seen.is_err() || Instant::now() >= end) {
        return None;
    }
    let seen = seen
        .and_then(|()| require(Instant::now() < end, "observation_timeout"))
        .map_err(|e| {
            if e.rc == 1 && Instant::now() >= end {
                "observation_timeout".into()
            } else {
                e.code
            }
        });
    if seen.is_ok() {
        shown.0.fill(0);
    }
    shown.insert(sha);
    let mut paint = pending.take()?.0;
    paint["observed_ns"] = mono_ns().into();
    paint["visible"] = seen.is_ok().into();
    paint["reason"] = seen.err().into();
    Some(paint)
}
/// The paint receipt for one submitted sample. `sampled_ns` precedes the view request, so the
/// coordinator can prove a paint shows the surface as it stood after a capture it holds.
fn paint_event(f: &Frame, sampled_ns: u64, submitted_ns: u64) -> serde_json::Value {
    json!({
        "event": "paint",
        "session": f.session,
        "host": f.host,
        "geometry_epoch": f.geometry_epoch,
        "control_epoch": f.control_epoch,
        "frame_id": f.frame_id,
        "sequence": f.sequence,
        "sha256": f.sha256,
        "width": f.width,
        "height": f.height,
        "sampled_ns": sampled_ns,
        "submitted_ns": submitted_ns,
    })
}
/// Run `work` on the observer's connection, opening it first when there is none. `x11::grabbed`
/// shuts a connection down when it cannot grab or release the server, and a timed-out request can
/// leave one mid-reply, so a runtime fault drops it and the next observation connects afresh.
fn on_observer<C, T>(
    observer: &mut Option<C>,
    connect: impl FnOnce() -> Result<C>,
    work: impl FnOnce(&C) -> Result<T>,
) -> Result<T> {
    let conn = match observer.take() {
        Some(conn) => conn,
        None => connect()?,
    };
    let result = work(&conn);
    if !result.as_ref().is_err_and(|e| e.rc == 1) {
        *observer = Some(conn);
    }
    result
}

struct ImageLayout {
    depth: u8,
    bytes: usize,
    pad: usize,
    masks: [u32; 3],
    order: ImageOrder,
}

impl ImageLayout {
    fn new(format: Format, visual: Visualtype, order: ImageOrder) -> Result<Self> {
        let masks = [visual.red_mask, visual.green_mask, visual.blue_mask];
        require(
            visual.class == VisualClass::TRUE_COLOR
                && matches!(format.bits_per_pixel, 16 | 24 | 32)
                && matches!(format.scanline_pad, 8 | 16 | 32)
                && matches!(order, ImageOrder::LSB_FIRST | ImageOrder::MSB_FIRST),
            "unsupported_layout",
        )?;
        for (i, &mask) in masks.iter().enumerate() {
            require(
                mask != 0
                    && mask.leading_zeros() >= 32 - u32::from(format.bits_per_pixel)
                    && (mask >> mask.trailing_zeros())
                        .checked_add(1)
                        .is_some_and(u32::is_power_of_two)
                    && masks[..i].iter().all(|other| mask & other == 0),
                "unsupported_visual",
            )?;
        }
        Ok(Self {
            depth: format.depth,
            bytes: usize::from(format.bits_per_pixel / 8),
            pad: usize::from(format.scanline_pad / 8),
            masks,
            order,
        })
    }

    fn stride(&self, width: usize) -> usize {
        (width * self.bytes).next_multiple_of(self.pad)
    }

    fn pixel(&self, rgb: [u8; 3]) -> u32 {
        rgb.into_iter()
            .zip(self.masks)
            .fold(0, |pixel, (channel, mask)| {
                let shift = mask.trailing_zeros();
                let max = u64::from(mask >> shift);
                pixel | ((((u64::from(channel) * max + 127) / 255) as u32) << shift)
            })
    }

    fn row(&self, rgb: &[u8], dst: &mut [u8], dim: bool) {
        let rgb = rgb.as_chunks::<3>().0;
        let shift = u8::from(dim);
        if self.bytes == 4
            && self.order == ImageOrder::LSB_FIRST
            && self.masks == [0xff0000, 0xff00, 0xff]
        {
            for (pixel, &[r, g, b]) in dst.as_chunks_mut::<4>().0.iter_mut().zip(rgb) {
                *pixel = [b >> shift, g >> shift, r >> shift, 0];
            }
            return;
        }
        let little = self.order == ImageOrder::LSB_FIRST;
        for (pixel, &channels) in dst.chunks_exact_mut(self.bytes).zip(rgb) {
            let word = self.pixel(channels.map(|channel| channel >> shift));
            if little {
                pixel.copy_from_slice(&word.to_le_bytes()[..self.bytes]);
            } else {
                pixel.copy_from_slice(&word.to_be_bytes()[4 - self.bytes..]);
            }
        }
    }
}

struct Surface {
    xid: Window,
    gc: Gcontext,
    width: u16,
    height: u16,
    layout: ImageLayout,
    protocols: Atom,
    delete: Atom,
    title_atoms: (Atom, Atom),
    number: Option<(u32, Atom)>,
    board: String,
}

impl Surface {
    fn new(
        x: &X,
        width: u16,
        height: u16,
        place: &Place,
        position: Option<(i16, i16)>,
    ) -> Result<Self> {
        let screen = &x.setup().roots[0];
        let depth = screen.root_depth;
        let format = x.setup().pixmap_formats.iter().find(|f| f.depth == depth);
        let visual = screen
            .allowed_depths
            .iter()
            .filter(|d| d.depth == depth)
            .flat_map(|d| &d.visuals)
            .find(|v| v.visual_id == screen.root_visual);
        let (Some(format), Some(visual)) = (format, visual) else {
            return Err(Fault::refuse("unsupported_visual"));
        };
        let layout = ImageLayout::new(*format, *visual, x.setup().image_byte_order)?;
        let xid = x.generate_id().map_err(Fault::runtime)?;
        let gc = x.generate_id().map_err(Fault::runtime)?;
        let font = x.generate_id().map_err(Fault::runtime)?;
        let form = matches!(place, Place::Endpoints);
        let origin = match place {
            Place::Fixed(origin) => Some(*origin),
            _ => None,
        };
        let (left, top) = origin.or(position).unwrap_or_default();
        let mut events = EventMask::EXPOSURE
            | EventMask::STRUCTURE_NOTIFY
            | EventMask::KEY_PRESS
            | EventMask::KEY_RELEASE;
        if !form {
            events |= EventMask::VISIBILITY_CHANGE
                | EventMask::FOCUS_CHANGE
                | EventMask::BUTTON_PRESS
                | EventMask::BUTTON_RELEASE
                | EventMask::ENTER_WINDOW
                | EventMask::LEAVE_WINDOW
                | EventMask::POINTER_MOTION;
        }
        let background = layout.pixel(if form { FORM_BG } else { BACKGROUND });
        x.create_window(
            depth,
            xid,
            screen.root,
            left,
            top,
            width,
            height,
            0,
            WindowClass::INPUT_OUTPUT,
            screen.root_visual,
            &CreateWindowAux::new()
                .override_redirect(u32::from(origin.is_some()))
                .background_pixel(background)
                .event_mask(events),
        )?
        .check()?;
        let title = if form {
            "Standpoint endpoints"
        } else {
            "Standpoint"
        };
        x.change_property8(
            PropMode::REPLACE,
            xid,
            AtomEnum::WM_NAME,
            AtomEnum::STRING,
            title.as_bytes(),
        )?
        .check()?;
        x.change_property8(
            PropMode::REPLACE,
            xid,
            AtomEnum::WM_CLASS,
            AtomEnum::STRING,
            b"standpoint-viewer\0Standpoint\0",
        )?
        .check()?;
        let protocols = x.intern_atom(false, b"WM_PROTOCOLS")?.reply()?.atom;
        let delete = x.intern_atom(false, b"WM_DELETE_WINDOW")?.reply()?.atom;
        x.change_property32(PropMode::REPLACE, xid, protocols, AtomEnum::ATOM, &[delete])?
            .check()?;
        if origin.is_none() {
            let (w, h) = (u32::from(width), u32::from(height));
            let mut hints = [0; 18];
            if form {
                // Fixed size, with the same minimum and maximum size hints as the original form.
                hints[0] = (1 << 4) | (1 << 5);
                hints[5..9].copy_from_slice(&[w, h, w, h]);
            } else {
                hints[0] = (1 << 4) | (1 << 7);
                hints[5..7].copy_from_slice(&[w.min(300), h.min(u32::from(FOOTER))]);
                hints[11..15].copy_from_slice(&[w, h, w, h]);
                if position.is_some() {
                    hints[0] |= (1 << 2) | (1 << 9); // PPosition | PWinGravity
                    hints[1..3].copy_from_slice(&[left as u32, top as u32]);
                    hints[17] = Gravity::STATIC.into(); // Position the client area.
                }
            }
            if matches!(place, Place::Desktop { quiet: true, .. }) {
                let time = x.intern_atom(false, b"_NET_WM_USER_TIME")?.reply()?.atom;
                x.change_property32(PropMode::REPLACE, xid, time, AtomEnum::CARDINAL, &[0])?
                    .check()?;
            }
            x.change_property32(
                PropMode::REPLACE,
                xid,
                AtomEnum::WM_NORMAL_HINTS,
                AtomEnum::WM_SIZE_HINTS,
                &hints,
            )?
            .check()?;
        }
        let mut options = CreateGCAux::new()
            .background(background)
            .foreground(layout.pixel([244, 247, 250]))
            .cap_style(CapStyle::ROUND)
            .join_style(JoinStyle::ROUND)
            .graphics_exposures(0);
        let fixed = match x.open_font(font, b"fixed")?.check() {
            Ok(()) => true,
            Err(ReplyError::X11Error(error)) if error.error_kind == ErrorKind::Name => false,
            Err(error) => return Err(error.into()),
        };
        if fixed {
            options = options.font(font);
        }
        x.create_gc(gc, xid, &options)?.check()?;
        if fixed {
            x.close_font(font)?.check()?;
        }
        Ok(Self {
            xid,
            gc,
            width,
            height,
            layout,
            protocols,
            delete,
            title_atoms: (atom(x, b"_NET_WM_NAME")?, atom(x, b"UTF8_STRING")?),
            number: None,
            board: if matches!(place, Place::Desktop { .. }) {
                std::env::var("STANDPOINT_BOARD")
                    .ok()
                    .filter(|value| matches!(value.as_bytes(), [b'A'..=b'Z']))
                    .unwrap_or_default()
            } else {
                String::new()
            },
        })
    }

    fn title(&self, x: &X, name: &str) -> Result<()> {
        let (net, utf8) = self.title_atoms;
        let name = self.number.map_or_else(
            || name.to_owned(),
            |(n, _)| format!("{}{n} · {name}", self.board),
        );
        x.change_property8(PropMode::REPLACE, self.xid, net, utf8, name.as_bytes())?;
        x.change_property8(
            PropMode::REPLACE,
            self.xid,
            AtomEnum::WM_NAME,
            utf8,
            name.as_bytes(),
        )?;
        Ok(())
    }

    fn closes(&self, event: &Event) -> bool {
        matches!(event, Event::DestroyNotify(e) if e.window == self.xid)
            || matches!(event, Event::SelectionClear(e) if e.response_type & 0x80 == 0
                && e.owner == self.xid && self.number.is_some_and(|(_, atom)| atom == e.selection))
            || matches!(event, Event::ClientMessage(e) if e.window == self.xid
                && e.type_ == self.protocols && e.format == 32 && e.data.as_data32()[0] == self.delete)
    }

    fn put_rgb(
        &self,
        x: &X,
        (at_x, at_y): (u16, u16),
        (width, height): (u16, u16),
        rgb: &[u8],
        (limit, dim): (usize, bool),
        previous: Option<&[u8]>,
    ) -> Result<()> {
        let (w, h) = (usize::from(width), usize::from(height));
        let limit = limit / 4 * 4;
        // Core request length includes the 24-byte PutImage header and final protocol padding.
        let tile = if previous.is_some() { 64 } else { usize::MAX };
        let columns = w
            .min(tile)
            .min((limit / self.layout.pad * self.layout.pad) / self.layout.bytes);
        require(columns > 0, "image_request_too_small")?;
        let rows = h.min(tile).min(limit / self.layout.stride(columns));
        require(rows > 0, "image_request_too_small")?;
        // Tile origins are signed. At the far edge a full tile may overlap its predecessor.
        let (last_x, last_y) = (w - columns, h - rows);
        require(
            (last_x + usize::from(at_x)).max(last_y + usize::from(at_y)) <= i16::MAX as usize,
            "presentation_geometry_changed",
        )?;
        let stride = self.layout.stride(columns);
        let mut packed = vec![0; rows * stride];
        let mut uploads = Vec::new();
        let mut y = 0;
        loop {
            let mut left = 0;
            loop {
                let unchanged = previous.is_some_and(|old| {
                    (y..y + rows).all(|row| {
                        let start = 3 * (row * w + left);
                        let range = start..start + 3 * columns;
                        old[range.clone()] == rgb[range]
                    })
                });
                if !unchanged {
                    for (line, dst) in packed.chunks_exact_mut(stride).enumerate() {
                        let start = 3 * ((y + line) * w + left);
                        self.layout.row(&rgb[start..start + 3 * columns], dst, dim);
                    }
                    uploads.push(x.put_image(
                        ImageFormat::Z_PIXMAP,
                        self.xid,
                        self.gc,
                        columns as u16,
                        rows as u16,
                        left as i16 + at_x as i16,
                        y as i16 + at_y as i16,
                        0,
                        self.layout.depth,
                        &packed,
                    )?);
                }
                if left == last_x {
                    break;
                }
                left = (left + columns).min(last_x);
            }
            if y == last_y {
                break;
            }
            y = (y + rows).min(last_y);
        }
        // One barrier covers all tiles, including their protocol errors.
        x.sync()?;
        for upload in uploads {
            upload.check()?;
        }
        Ok(())
    }
}

fn wait_events(x: &X, end: Instant) -> Result<()> {
    x11::deadline(end);
    match x.stream().poll(PollMode::Readable) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::TimedOut => Ok(()),
        Err(e) => Err(e.into()),
    }
}

fn detectable_repeat(x: &X) -> Result<()> {
    use xkb::ConnectionExt as _;
    let version = match x.xkb_use_extension(1, 0) {
        Ok(version) => version.reply()?,
        Err(ConnectionError::UnsupportedExtension) => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    if version.supported {
        let flag = xkb::PerClientFlag::DETECTABLE_AUTO_REPEAT;
        x.xkb_per_client_flags(
            xkb::ID::USE_CORE_KBD.into(),
            flag,
            flag,
            xkb::BoolCtrl::default(),
            xkb::BoolCtrl::default(),
            xkb::BoolCtrl::default(),
        )?
        .reply()?;
    }
    Ok(())
}

/// Scale of a desktop window's bar, and of its picture at most: 2 on a 4K desktop. Monitors side by
/// side share one X screen, so the tighter direction decides.
fn scale(x: &X) -> u16 {
    let screen = &x.setup().roots[0];
    let scale = (screen.width_in_pixels / 1920).min(screen.height_in_pixels / 1080);
    scale.max(1)
}

fn atom(x: &X, name: &[u8]) -> Result<Atom> {
    Ok(x.intern_atom(false, name)?.reply()?.atom)
}

fn bar_height(x: &X, fallback: u16) -> Result<u16> {
    let resources = x
        .get_property(
            false,
            x11::root(x),
            AtomEnum::RESOURCE_MANAGER,
            AtomEnum::STRING,
            0,
            16384,
        )?
        .reply()?;
    let dpi = String::from_utf8_lossy(&resources.value)
        .lines()
        .find_map(|line| {
            let (key, value) = line.split_once(':')?;
            (key.trim() == "Xft.dpi")
                .then(|| value.trim().parse::<f32>().ok())
                .flatten()
        });
    let gdk = env::var("GDK_SCALE")
        .ok()
        .and_then(|value| value.parse::<f32>().ok());
    let scale = [dpi.map(|dpi| dpi / 96.0), gdk]
        .into_iter()
        .flatten()
        .filter(|value| value.is_finite() && *value > 0.0)
        .reduce(f32::max);
    Ok((f32::from(FOOTER) * scale.unwrap_or(f32::from(fallback)).clamp(1.0, 4.0)).round() as u16)
}

struct Sample {
    sampled_ns: u64,
    frame: Frame,
    pixels: Vec<u8>,
    owner: Option<Result<Bar>>,
    title: Option<String>,
}

/// One outstanding read at a time. A stalled resident cannot stop window events or repainting.
struct Reader {
    request: mpsc::Sender<Option<u64>>,
    reply: mpsc::Receiver<Result<Sample>>,
    reading: bool,
}

impl Reader {
    fn start(socket: PathBuf, peer: ipc::PeerPin, session: String, target: Option<Seat>) -> Self {
        let (request, work) = mpsc::channel::<Option<u64>>();
        let (done, reply) = mpsc::channel();
        thread::spawn(move || {
            let mut names = None;
            let mut page_title = None;
            let mut last_status = None::<Instant>;
            while let Ok(known) = work.recv() {
                let sampled_ns = mono_ns();
                let end = sampled_ns
                    + if known.is_none() {
                        800_000_000
                    } else {
                        220_000_000
                    };
                let sample = view(&socket, peer, &session, end).map(|(frame, pixels)| {
                    let refresh = known != Some(frame.control_epoch)
                        || last_status.is_none_or(|last| last.elapsed() >= OWNER_REFRESH);
                    let owner = refresh.then(|| {
                        last_status = Some(Instant::now());
                        let op = Operation::ViewStatus {
                            session: session.clone(),
                        };
                        let status = ipc::call_pinned_within(
                            &socket,
                            op,
                            Some(peer),
                            mono_ns() + 150_000_000,
                        )?
                        .result;
                        require(
                            status["control_epoch"] == frame.control_epoch,
                            "stale_lease",
                        )?;
                        Ok(match status["holder"].as_str() {
                            Some("ai") if status["input_fenced"] != true => Bar::Ai,
                            Some("human") => Bar::OtherHuman,
                            _ => Bar::Unavailable,
                        })
                    });
                    let title = target
                        .as_ref()
                        .and_then(|seat| {
                            x11::deadline(Instant::now() + POLL);
                            on_observer(
                                &mut names,
                                || seat.connect(),
                                |x| receiver_title(x, frame.xid),
                            )
                            .ok()
                        })
                        .and_then(|name| {
                            // Chrome keeps the launch-time window name for its X11 binding.
                            if !name.strip_prefix("Standpoint-").is_some_and(|id| {
                                id.len() == 48 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
                            }) {
                                return Some(name);
                            }
                            if !refresh {
                                return None;
                            }
                            if page_title.is_none() {
                                page_title = browser_title_file(peer, &session);
                            }
                            let mut bytes = [0; 512];
                            let len = page_title
                                .as_ref()
                                .and_then(|file| file.read_at(&mut bytes, 0).ok())
                                .unwrap_or(0);
                            let title = display_title(&bytes[..len]);
                            Some(if title.is_empty() {
                                "Browser".into()
                            } else {
                                title
                            })
                        });
                    Sample {
                        sampled_ns,
                        frame,
                        pixels,
                        owner,
                        title,
                    }
                });
                if done.send(sample).is_err() {
                    break;
                }
            }
        });
        Self {
            request,
            reply,
            reading: false,
        }
    }
}

/// Open the same per-session title publication that `standpoint view` uses for its list.
fn browser_title_file(peer: ipc::PeerPin, session: &str) -> Option<fs::File> {
    use rustix::fs::{Mode, OFlags, open};

    let status = fs::read_to_string(format!("/proc/{}/status", peer.pid)).ok()?;
    let parent: u32 = status
        .lines()
        .find_map(|line| line.strip_prefix("PPid:"))?
        .trim()
        .parse()
        .ok()?;
    if x11::start(peer.pid).ok()? != peer.start {
        return None;
    }
    let expected = PathBuf::from(format!("/memfd:standpoint-{session} (deleted)"));
    fs::read_dir(format!("/proc/{parent}/fd"))
        .ok()?
        .flatten()
        .find_map(|entry| {
            let path = entry.path();
            if fs::read_link(&path).ok()? != expected {
                return None;
            }
            // Check the opened descriptor as well in case the publisher closed and reused its fd.
            let pin = open(path, OFlags::PATH | OFlags::CLOEXEC, Mode::empty()).ok()?;
            let path = format!("/proc/self/fd/{}", pin.as_raw_fd());
            (fs::read_link(&path).ok()? == expected)
                .then(|| fs::File::open(path).ok())
                .flatten()
        })
}

fn display_title(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let title = text.split('\0').next().unwrap_or_default();
    // gedit appends the document's parent directory in parentheses.
    let title = title
        .rmatch_indices(" (")
        .find_map(|(start, marker)| {
            let suffix = &title[start + marker.len()..];
            ((suffix.starts_with('/') || suffix.starts_with("~/") || suffix.starts_with("~)"))
                && (suffix.ends_with(')') || suffix.contains(") - ")))
            .then_some(&title[..start])
        })
        .unwrap_or(title);
    let title = if title.starts_with('/') {
        title
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or(title)
    } else {
        title
    };
    title
        .chars()
        .filter(|c| !c.is_control())
        .take(120)
        .collect()
}

#[test]
fn display_title_removes_parent_directories() {
    for (title, expected) in [
        ("note.txt (/dir) - gedit", "note.txt"),
        ("note.txt (~) - gedit", "note.txt"),
        ("note.txt (~/dir) - gedit", "note.txt"),
        ("note.txt (~/dir (drafts))", "note.txt"),
        ("/a/b/file.txt", "file.txt"),
        ("Browser page (preview)", "Browser page (preview)"),
        ("Browser page (~draft)", "Browser page (~draft)"),
    ] {
        assert_eq!(display_title(title.as_bytes()), expected, "{title}");
    }
}

fn receiver_title(x: &X, xid: Window) -> Result<String> {
    for property in [
        atom(x, b"_NET_WM_NAME")?,
        AtomEnum::WM_NAME.into(),
        AtomEnum::WM_CLASS.into(),
    ] {
        let property = x
            .get_property(false, xid, property, AtomEnum::ANY, 0, 256)?
            .reply()?;
        if property.format == 8 && !property.value.is_empty() {
            return Ok(display_title(&property.value));
        }
    }
    Ok(String::new())
}

impl Viewer {
    fn desktop(&self) -> bool {
        matches!(self.place, Place::Desktop { .. })
    }
    fn scale(&self) -> u16 {
        if self.desktop() { scale(&self.x) } else { 1 }
    }
    fn state(&self) -> Bar {
        if let Some(ended) = self.ended {
            ended
        } else if self.asked.is_some() {
            Bar::Taking
        } else if self.last_live.elapsed() >= LIVE {
            Bar::NoPicture
        } else if self.returning {
            Bar::Returning
        } else if self.control.is_some() {
            Bar::Human
        } else {
            self.owner.map_or(Bar::Unavailable, |(_, state)| state)
        }
    }
    fn update(
        &mut self,
        Sample {
            sampled_ns,
            frame: f,
            pixels,
            owner,
            title,
        }: Sample,
    ) -> Result<()> {
        self.last_live = Instant::now();
        self.ended = None;
        if sampled_ns >= self.owner_since {
            if let Some(Ok(owner)) = owner {
                self.owner = Some((f.control_epoch, owner));
                self.returning &= self.control.is_some();
            } else if self
                .owner
                .is_some_and(|(epoch, _)| epoch != f.control_epoch)
            {
                self.owner = None;
            }
        }
        if let Some(title) = title.filter(|title| !title.is_empty() && *title != self.title) {
            self.title = title;
            self.dirty = true;
        }
        self.dirty |= self.bar != self.state();
        if self.trace {
            eprintln!(
                "view_received frame={} sha256={} ns={}",
                f.frame_id,
                f.sha256,
                mono_ns()
            );
        }
        // The session refuses all input of a turn once its window has moved, so the turn is over.
        if self
            .control
            .as_ref()
            .is_some_and(|hold| hold.geometry != f.geometry_epoch)
            && !self.returning
        {
            self.begin_return();
        }
        if self.surface.is_none() {
            self.open(&f)?;
        }
        let old = self.frame.as_ref();
        if old.is_some_and(|old| {
            old.geometry_epoch != f.geometry_epoch || (old.width, old.height) != (f.width, f.height)
        }) {
            self.pressed = false;
            self.dirty = true;
        }
        self.still += 1;
        if old.is_none_or(|old| old.sha256 != f.sha256) {
            self.still = 0;
        }
        let repaired = std::mem::take(&mut self.repaired);
        if !self.dirty && !repaired && self.still > 0 {
            self.coalesced += 1;
            if let Some(sink) = &mut self.measurement {
                sink.view("viewer.coalesced", self.coalesced, &f);
            }
            self.frame = Some(f);
            return Ok(());
        }
        self.pixels = pixels;
        self.frame = Some(f);
        self.present(Some(sampled_ns))
    }
    fn open(&mut self, f: &Frame) -> Result<()> {
        let (width, height) = if self.desktop() {
            // Up to six tenths of the screen, so the window leaves the user's own work in sight.
            let (screen, scale) = (&self.x.setup().roots[0], self.scale());
            let k = f32::from(scale)
                .min(f32::from(screen.width_in_pixels) * 0.6 / f32::from(f.width))
                .min(f32::from(screen.height_in_pixels) * 0.6 / f32::from(f.height));
            let [width, height] = [f.width, f.height].map(|n| (f32::from(n) * k) as u32);
            (width, height)
        } else {
            (u32::from(f.width), u32::from(f.height))
        };
        let (width, height) = surface(width, height, self.bar_height.into());
        require(
            width.max(height) <= i16::MAX as u32,
            "presentation_geometry_changed",
        )?;
        let x = &self.x;
        let open = |position| -> Result<_> {
            let mut surface = Surface::new(x, width as u16, height as u16, &self.place, position)?;
            surface.number = Some(x11::claim_window_number(x, surface.xid)?);
            surface.title(x, "Standpoint")?;
            x.map_window(surface.xid)?.check()?;
            Ok(surface)
        };
        self.surface = Some(if self.desktop() {
            x11::grabbed(x, || {
                // X11 clears the selection when its window is destroyed.
                let last = atom(x, b"_STANDPOINT_LAST_VIEWER")?;
                let owner = x.get_selection_owner(last)?.reply()?.owner;
                let position = if owner == x11rb::NONE {
                    None
                } else {
                    let at = x
                        .translate_coordinates(owner, x11::root(x), 0, 0)?
                        .reply()?;
                    at.same_screen.then(|| {
                        let screen = &x.setup().roots[0];
                        let bottom = screen.height_in_pixels.saturating_sub(height as u16);
                        let right = screen.width_in_pixels.saturating_sub(width as u16);
                        let y = i32::from(at.dst_y);
                        let step = 2 * i32::from(self.bar_height);
                        let [up, down] = [y - step, y + step]
                            .map(|top| top.clamp(0, i32::from(bottom.min(i16::MAX as u16))));
                        let top = if (up - y).abs() >= (down - y).abs() {
                            up
                        } else {
                            down
                        };
                        (
                            at.dst_x.clamp(0, right.min(i16::MAX as u16) as i16),
                            top as i16,
                        )
                    })
                };
                let window = open(position)?;
                x.set_selection_owner(window.xid, last, x11rb::CURRENT_TIME)?
                    .check()?;
                Ok(window)
            })?
        } else {
            x11::grabbed(x, || open(None))?
        });
        Ok(())
    }
    /// Keep a private window at the size of its picture, and visible.
    fn settle_size(&mut self, size: (u16, u16)) -> Result<()> {
        let s = self.surface.as_mut().unwrap();
        let old = self.x.get_geometry(s.xid)?.reply()?;
        if size != (old.width, old.height) {
            self.x
                .configure_window(
                    s.xid,
                    &ConfigureWindowAux::new()
                        .width(u32::from(size.0))
                        .height(u32::from(size.1)),
                )?
                .check()?;
            let actual = self.x.get_geometry(s.xid)?.reply()?;
            require(
                (actual.width, actual.height) == size,
                "presentation_geometry_changed",
            )?;
        }
        (s.width, s.height) = size;
        if self.x.get_window_attributes(s.xid)?.reply()?.map_state == MapState::UNMAPPED {
            self.x.map_window(s.xid)?.check()?;
        }
        Ok(())
    }
    /// Show a fresh frame, taken at `sampled_ns`, or repair the last one. Only a private window
    /// leaves a paint receipt: proving a paint reads the screen back under a server grab.
    fn present(&mut self, sampled_ns: Option<u64>) -> Result<()> {
        let Some(f) = self
            .frame
            .as_ref()
            .filter(|_| self.dirty || sampled_ns.is_some())
        else {
            return Ok(());
        };
        let extent = (f.width, f.height);
        if !self.desktop() {
            let (width, height) = surface(f.width.into(), f.height.into(), BAR);
            self.settle_size((width as u16, height as u16))?;
        }
        let (s, f) = (self.surface.as_ref().unwrap(), self.frame.as_ref().unwrap());
        let state = self.state();
        let mut shown = Layout::fit(
            (s.width, s.height),
            extent,
            self.scale(),
            self.bar_height,
            state,
        );
        if !self.desktop() {
            // The paint witness reads the picture from the corner.
            shown.picture[0] = 0;
        }
        let submitted_ns = mono_ns();
        let limit = (usize::from(self.x.setup().maximum_request_length) * 4).saturating_sub(24);
        let [left, top, width, height] = shown.picture;
        let clear = self
            .presented
            .is_none_or(|(old, _)| old.picture != shown.picture || old.footer != shown.footer);
        // A button or title change leaves the desktop picture in place.
        let picture = !self.desktop()
            || clear
            || self.picture_dirty
            || self.bar.dim() != state.dim()
            || sampled_ns.is_some() && self.still == 0;
        let resized = (picture && width > 0 && height > 0 && (width, height) != extent)
            .then(|| resize(&self.pixels, extent, (width, height)));
        // Rasterize before grabbing the X server, only on UI changes.
        let footer = (self.dirty
            || self
                .presented
                .is_none_or(|(old, _)| old.footer != shown.footer))
        .then(|| {
            let hover = self.pointer.is_some_and(|point| shown.on_button(point));
            Footer::render(&shown, state, hover, self.pressed, self.keyboard_button)
        });
        let rgb = resized.as_deref().unwrap_or(&self.pixels);
        let paint = || -> Result<()> {
            if clear {
                self.x.clear_area(false, s.xid, 0, 0, 0, 0)?;
            }
            if picture && width > 0 && height > 0 {
                s.put_rgb(
                    &self.x,
                    (left, top),
                    (width, height),
                    rgb,
                    (limit, state.dim()),
                    (!clear && self.bar.dim() == state.dim() && self.uploaded.len() == rgb.len())
                        .then_some(self.uploaded.as_slice()),
                )?;
            }
            if let Some(rgb) = &footer {
                let [x, y, w, h] = shown.footer;
                if !rgb.is_empty() {
                    s.put_rgb(&self.x, (x, y), (w, h), rgb, (limit, false), None)?;
                }
                let title = if state == Bar::Ai {
                    "AI has control"
                } else {
                    state.text()
                };
                s.title(
                    &self.x,
                    &if self.desktop() {
                        format!("{} · {} · {:.6}", title, self.title, self.session)
                    } else {
                        format!("{} · {:.6} · {}", self.title, self.session, title)
                    },
                )?;
            }
            Ok(())
        };
        if self.dirty && !self.seat.forwarded {
            x11::grabbed(&self.x, paint)?;
        } else {
            paint()?;
        }
        if picture && self.seat.forwarded {
            self.uploaded.clear();
            self.uploaded.extend_from_slice(rgb);
            self.poll = self.poll.max(Instant::now() + FORWARDED);
        }
        self.picture_dirty = false;
        self.bar = state;
        self.dirty = false;
        self.presented = Some((shown, extent));
        if !self.hidden && !std::mem::replace(&mut self.ready, true) {
            emit(
                json!({"event": "ready", "xid": s.xid, "pid": std::process::id(), "window": s.number.map(|(n, _)| n)}),
            );
        }
        let Some(sampled_ns) = sampled_ns else {
            self.repaired = !self.desktop();
            return Ok(());
        };
        self.paints += 1;
        if let Some(sink) = &mut self.measurement {
            sink.view("viewer.paint_frame", self.paints, f);
        }
        if !self.desktop() {
            self.pending = Some((
                paint_event(f, sampled_ns, submitted_ns),
                f.width,
                f.height,
                self.shown.contains(&f.sha256),
            ));
            self.invalidated = None;
            self.try_early = true;
        }
        Ok(())
    }
    /// Report whether the pending presentation is the viewer's own unobscured window showing the
    /// submitted content in both its drawable and the root, by the X11 deadline `end` armed for it.
    /// A failed proof is a reason, never an exit.
    fn witness(&mut self, end: Instant, early: bool) {
        let Some(surface) = self.surface.as_ref() else {
            return;
        };
        let xid = surface.xid;
        let (observer, seat) = (&mut self.observer, &self.seat);
        let invalidated = self.invalidated;
        if let Some(paint) = settle(
            &mut self.pending,
            end,
            &mut self.shown,
            early,
            |sha, width, height| {
                if let Some(reason) = invalidated {
                    return Err(Fault::refuse(reason));
                }
                on_observer(
                    observer,
                    || seat.connect(),
                    |x| observe(x, xid, sha, width, height),
                )
            },
        ) {
            emit(paint);
        }
    }
    /// Let go of the control channel and give the focus of a private seat back.
    fn teardown(&mut self) -> Result<()> {
        self.control = None;
        self.recheck_owner();
        self.dirty = true;
        let (Some(prior), Some(s)) = (self.prior_focus, &self.surface) else {
            return Ok(());
        };
        let gone = |err: &ReplyError| matches!(err, ReplyError::X11Error(e) if matches!(e.error_kind, ErrorKind::Window | ErrorKind::Match));
        x11::grabbed(&self.x, || {
            if self.x.get_input_focus()?.reply()?.focus != s.xid {
                return Ok(());
            }
            let root = x11::root(&self.x);
            let mut dest = if prior <= 1 { prior } else { root };
            if prior > 1 && prior != s.xid {
                match self.x.get_window_attributes(prior)?.reply() {
                    Ok(attr) if attr.map_state == MapState::VIEWABLE => dest = prior,
                    Ok(_) => (),
                    Err(e) if gone(&e) => (),
                    Err(e) => return Err(e.into()),
                }
            }
            if let Err(e) = self
                .x
                .set_input_focus(InputFocus::PARENT, dest, 0u32)?
                .check()
            {
                if dest == root || !gone(&e) {
                    return Err(e.into());
                }
                self.x
                    .set_input_focus(InputFocus::PARENT, root, 0u32)?
                    .check()?;
            }
            require(
                self.x.get_input_focus()?.reply()?.focus != s.xid,
                "focus_restore_failed",
            )
        })
        .map_err(Fault::cleanup)?;
        self.prior_focus = None;
        Ok(())
    }
    fn recheck_owner(&mut self) {
        self.owner = None;
        self.owner_since = mono_ns();
        if !self.seat.forwarded {
            self.poll = Instant::now();
        }
    }
    /// Codes only: a detail could carry what the human typed.
    fn report(&mut self, e: &Fault) {
        self.dirty = true;
        eprintln!("control {}", e.code);
    }
    /// Give this window the keyboard. A window manager has usually done so already.
    fn focus(&mut self) -> Result<()> {
        let xid = self.surface.as_ref().unwrap().xid;
        let prior = self.x.get_input_focus()?.reply()?.focus;
        if prior != xid {
            if !self.desktop() {
                self.prior_focus = Some(prior);
            }
            self.x
                .set_input_focus(InputFocus::PARENT, xid, 0u32)?
                .check()?;
        }
        Ok(())
    }
    /// Read the keeper's answer to a click on the button, once there is one. Later it speaks unasked
    /// only to leave, once the turn is over.
    fn answered(&mut self) -> Result<()> {
        let left = |hold: &Hold| readable(hold.channel.get_ref(), 0);
        if let Some(hold) = self.control.as_mut().filter(|hold| left(hold))
            && let Err(e) = hold.receive()
        {
            if hold.ended {
                return self.teardown();
            }
            self.returning = false;
            self.report(&e);
        }
        if let Some(mut hold) = self.asked.take_if(|hold| left(hold)) {
            self.dirty = true;
            if let Err(e) = hold.receive() {
                self.recheck_owner();
                return Err(e);
            }
            self.control = Some(hold);
            self.focus()?;
        }
        Ok(())
    }
    fn begin_return(&mut self) {
        // A closed channel is reported by the same receive path as a refused return.
        let _ = self.control.as_mut().unwrap().send(Some(Input::Return));
        self.returning = true;
        self.dirty = true;
    }

    fn button(&mut self) -> Result<()> {
        self.dirty |= std::mem::take(&mut self.keyboard_button);
        match self.state() {
            Bar::Human => self.begin_return(),
            Bar::Taking => {
                let mut hold = self.asked.take().unwrap();
                // If the grant crossed the withdrawal, return it immediately.
                let _ = hold.send(Some(Input::Return));
                thread::spawn(move || {
                    let _ = hold.keeper.wait();
                    drop(hold);
                });
                self.recheck_owner();
                self.dirty = true;
            }
            Bar::Ai => {
                self.asked = Some(Hold::ask()?);
                self.dirty = true;
            }
            _ => {}
        }
        Ok(())
    }
    fn invalidate(&mut self, reason: &'static str) {
        self.dirty = true;
        self.picture_dirty = true;
        self.pressed = false;
        if self.pending.is_some() {
            self.invalidated = Some(reason);
        }
    }

    fn input(&mut self, event: Event) -> Result<()> {
        let desktop = self.desktop();
        if desktop
            && let Event::PropertyNotify(e) = &event
            && e.window == x11::root(&self.x)
            && e.atom == u32::from(AtomEnum::RESOURCE_MANAGER)
        {
            let height = bar_height(&self.x, self.scale())?;
            if self.bar_height != height {
                self.bar_height = height;
                self.presented = None;
                self.invalidate("presentation_geometry_changed");
            }
        }
        let Some(s) = &mut self.surface else {
            return Ok(());
        };
        let xid = s.xid;
        match event {
            Event::Expose(e) if e.window == xid && e.count == 0 => {
                self.uploaded.clear();
                self.picture_dirty = true;
                self.dirty = true;
            }
            Event::ConfigureNotify(e)
                if e.window == xid && (e.width, e.height) != (s.width, s.height) =>
            {
                if desktop {
                    (s.width, s.height) = (e.width, e.height);
                }
                self.presented = None;
                self.invalidate("presentation_geometry_changed");
            }
            Event::MapNotify(e) if e.window == xid => {
                self.dirty |= std::mem::replace(&mut self.hidden, false);
            }
            Event::UnmapNotify(e) if e.window == xid => {
                self.hidden = desktop;
                self.invalidate("window_not_viewable");
            }
            Event::VisibilityNotify(e) if e.window == xid => {
                if e.state == Visibility::UNOBSCURED {
                    self.picture_dirty = true;
                    self.dirty = true;
                } else {
                    self.invalidate("drawable_obscured");
                }
            }
            Event::FocusIn(e)
                if e.event == xid
                    && !desktop
                    && self.control.is_none()
                    && e.detail != NotifyDetail::POINTER
                    && matches!(e.mode, NotifyMode::NORMAL | NotifyMode::WHILE_GRABBED) =>
            {
                self.steals += 1;
                emit(json!({"event": "steal", "ns": mono_ns()}));
            }
            // No release arrives for a key that goes up elsewhere. Control stays with the human.
            Event::FocusOut(e) if e.event == xid && e.detail != NotifyDetail::POINTER => {
                self.dirty |= std::mem::take(&mut self.keyboard_button);
                if let Some(hold) = &mut self.control
                    && !self.returning
                {
                    hold.call(None)?;
                }
            }
            _ => {}
        }
        let pointer = match &event {
            Event::EnterNotify(e) if e.event == xid => Some((e.event_x, e.event_y)),
            Event::LeaveNotify(e) if e.event == xid => None,
            Event::MotionNotify(e) if e.event == xid => Some((e.event_x, e.event_y)),
            _ => self.pointer,
        };
        if pointer != self.pointer {
            if let Some((shown, _)) = self.presented {
                let over = |point| shown.on_button(point);
                self.dirty |= self.pointer.is_some_and(over) != pointer.is_some_and(over);
            }
            self.pointer = pointer;
        }
        let point = |x, y| {
            self.presented
                .and_then(|(shown, extent)| shown.point((x, y), extent))
        };
        let state = self.state();
        match event {
            Event::MotionNotify(e) if e.event == xid && e.response_type & 0x80 == 0 => {
                if state == Bar::Human
                    && let (Some((x, y)), Some(hold)) =
                        (point(e.event_x, e.event_y), &mut self.control)
                {
                    self.at = (x, y);
                    hold.call(Some(Input::Motion { x, y }))?;
                }
            }
            Event::ButtonPress(e) | Event::ButtonRelease(e)
                if e.event == xid && e.response_type & 0x80 == 0 && (1..=5).contains(&e.detail) =>
            {
                let down = e.response_type == BUTTON_PRESS_EVENT;
                let point = point(e.event_x, e.event_y);
                if e.detail == 1 {
                    let on = matches!(state, Bar::Human | Bar::Ai | Bar::Taking)
                        && self
                            .presented
                            .is_some_and(|(shown, _)| shown.on_button((e.event_x, e.event_y)));
                    if down && !on && state == Bar::Ai {
                        self.dirty |= std::mem::take(&mut self.keyboard_button);
                    }
                    let pressed = std::mem::replace(&mut self.pressed, down && on);
                    self.dirty |= pressed != self.pressed;
                    if pressed && !down && on {
                        return self.button();
                    }
                }
                if state != Bar::Human || (down && point.is_none()) {
                    return Ok(());
                }
                if down {
                    self.focus()?;
                }
                // A release outside the picture ends the drag where it last was.
                self.at = point.unwrap_or(self.at);
                let (x, y) = self.at;
                self.control.as_mut().unwrap().call(Some(Input::Button {
                    button: e.detail,
                    down,
                    x,
                    y,
                }))?;
            }
            Event::KeyPress(e) | Event::KeyRelease(e)
                if e.event == xid
                    && e.response_type & 0x80 == 0
                    && matches!(state, Bar::Human | Bar::Ai | Bar::Taking) =>
            {
                let code = e.detail;
                let symbols = self.x.get_keyboard_mapping(code, 1)?.reply()?.keysyms;
                let down = e.response_type == KEY_PRESS_EVENT;
                if state == Bar::Human {
                    let shortcut = e.state.contains(KeyButMask::CONTROL | KeyButMask::SHIFT)
                        && symbols.iter().any(|key| matches!(key, 0xff13 | 0xff6b));
                    if shortcut {
                        if down {
                            self.button()?;
                        }
                    } else {
                        self.control.as_mut().unwrap().call(Some(Input::Key {
                            code,
                            symbols,
                            down,
                        }))?;
                    }
                } else if down {
                    match symbols.first() {
                        Some(0xff1b) if state == Bar::Taking => self.button()?,
                        Some(0xff09) => {
                            self.keyboard_button = true;
                            self.dirty = true;
                        }
                        Some(0xff0d | 0xff8d | 0x20) if self.keyboard_button => self.button()?,
                        _ => {}
                    }
                }
            }
            _ => (),
        }
        Ok(())
    }

    fn events(&mut self) -> Result<(bool, bool)> {
        for _ in 0..EVENT_BATCH {
            if self.stop.load(Ordering::Acquire) {
                return Ok((false, true));
            }
            x11::deadline(Instant::now() + OBSERVE);
            let Some(event) = self.x.poll_for_event()? else {
                return Ok((true, false));
            };
            if self.surface.as_ref().is_some_and(|s| s.closes(&event)) {
                return Ok((false, true));
            }
            if let Event::Error(e) = event {
                return Err(Fault::runtime(format!("{e:?}")));
            }
            if let Err(e) = self.input(event) {
                if e.rc == 3 {
                    return Err(e);
                }
                self.report(&e);
                if self.control.as_ref().is_some_and(|hold| hold.ended) {
                    x11::deadline(Instant::now() + OBSERVE);
                    self.teardown()?;
                }
            }
        }
        Ok((false, false))
    }

    fn redraw(&mut self) -> Result<()> {
        self.dirty |= self.bar != self.state();
        if !self.hidden && self.dirty {
            x11::deadline(Instant::now() + OBSERVE);
            self.present(None)?;
        }
        Ok(())
    }

    fn run(&mut self, mut reader: Reader) -> Result<()> {
        loop {
            let (drained, closing) = self.events()?;
            if closing {
                return Ok(());
            }
            if let Err(e) = self.answered() {
                self.report(&e);
            }
            if let Ok(sample) = reader.reply.try_recv() {
                reader.reading = false;
                x11::deadline(Instant::now() + OBSERVE);
                match sample {
                    Ok(sample) => self.update(sample)?,
                    Err(e) if self.desktop() && self.frame.is_some() => {
                        if lost(&e) {
                            self.ended = Some(Bar::Lost);
                        } else if e.code == "retired_session" {
                            return Ok(());
                        } else if over(self.peer, &e) {
                            self.ended = Some(Bar::NoPicture);
                        } else if matches!(e.code.as_str(), "stale_process" | "stale_target") {
                            self.ended = Some(Bar::Exited);
                        } else if matches!(
                            e.code.as_str(),
                            "session_busy" | "view_credit_exhausted"
                        ) || (e.code == "deadline"
                            && serde_json::from_str::<Value>(&e.detail)
                                .is_ok_and(|budget| budget["exhausted_phase"] == "queue"))
                        {
                            self.last_live = Instant::now();
                        }
                    }
                    Err(e) if !busy(&e) => return Err(e),
                    Err(_) => {}
                }
            }
            self.redraw()?;
            if Instant::now() >= self.poll && !reader.reading {
                let end = Instant::now() + OBSERVE;
                x11::deadline(end);
                self.witness(end, false);
                let known = self.owner.map(|(epoch, _)| epoch);
                reader.request.send(known).map_err(Fault::runtime)?;
                reader.reading = true;
                let still = self.still > 12 && self.control.is_none() && self.asked.is_none();
                let slow = self.desktop() && (still || self.hidden || self.ended.is_some());
                self.poll = Instant::now()
                    + if slow {
                        STILL
                    } else if self.seat.forwarded {
                        FORWARDED
                    } else {
                        POLL
                    };
            } else if drained {
                // Keep a slow expose probe within the idle time before the next capture.
                if std::mem::take(&mut self.try_early) && self.invalidated.is_none() {
                    let end = self.poll.min(Instant::now() + Duration::from_millis(25));
                    x11::deadline(end);
                    self.witness(end, true);
                }
                let end = if reader.reading || self.asked.is_some() || self.returning {
                    Instant::now() + Duration::from_millis(10)
                } else {
                    self.poll
                };
                wait_events(&self.x, end)?;
            }
        }
    }

    fn finish(&mut self) -> Result<()> {
        if let Some(hold) = &mut self.control
            && !self.returning
        {
            let _ = hold.channel.get_mut().write_all(WINDOW_CLOSED.as_bytes());
        }
        eprintln!(
            "standpoint.viewer paints={} coalesced={}",
            self.paints, self.coalesced
        );
        x11::deadline(Instant::now() + OBSERVE);
        let cleanup = self.teardown();
        let end = Instant::now() + OBSERVE;
        x11::deadline(end);
        self.witness(end, false);
        emit(json!({
            "event": "exit",
            "paints": self.paints,
            "coalesced": self.coalesced,
            "steals": self.steals,
        }));
        cleanup
    }
}

/// One view of the session, with its credit given back.
fn view(
    socket: &Path,
    peer: ipc::PeerPin,
    session: &str,
    deadline: u64,
) -> Result<(Frame, Vec<u8>)> {
    let capture = Operation::ViewCapture {
        session: session.into(),
    };
    let mut view = ipc::call_pinned_within(socket, capture, Some(peer), deadline)?;
    let (frame, credit) = (view.frame.take(), view.credit.take());
    credit
        .ok_or_else(|| Fault::refuse("missing_credit"))?
        .release()?;
    Ok((
        frame.ok_or_else(|| Fault::refuse("missing_frame"))?,
        view.bytes,
    ))
}
/// Whether another request keeps the session from answering now.
fn busy(e: &Fault) -> bool {
    matches!(
        e.code.as_str(),
        "session_busy" | "late_frame" | "view_credit_exhausted"
    )
}
/// Whether the session answers that its display is gone. It stays until somebody closes it.
fn lost(e: &Fault) -> bool {
    e.code == "display_ended" || e.detail == "display_connection_lost"
}
/// Whether a failed read means that the session is over.
fn over(peer: ipc::PeerPin, e: &Fault) -> bool {
    e.code == "retired_session" || x11::start(peer.pid).ok() != Some(peer.start)
}
/// Whether `fd` has something to read, or has closed, within `ms` milliseconds.
fn readable(fd: impl AsFd, ms: u64) -> bool {
    let wait = Timespec::try_from(Duration::from_millis(ms)).ok();
    poll(&mut [PollFd::new(&fd, PollFlags::IN)], wait.as_ref()).is_ok_and(|ready| ready > 0)
}

/// A window's end of the channel to the process that keeps the human's turn.
struct Hold {
    channel: BufReader<UnixStream>,
    keeper: Child,
    /// Where the session's window was when the turn began.
    geometry: u64,
    /// The turn is over, or never came.
    ended: bool,
}
impl Hold {
    fn new(stream: UnixStream, keeper: Child) -> Self {
        Self {
            channel: BufReader::new(stream),
            keeper,
            geometry: 0,
            ended: false,
        }
    }
    fn ask() -> Result<Self> {
        let (ours, theirs) = UnixStream::pair()?;
        let keeper = Command::new("/proc/self/exe")
            .arg0("standpoint-viewer")
            .args(env::args_os().skip(1))
            .args(["--hold", "take"])
            .stdin(OwnedFd::from(theirs))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(Self::new(ours, keeper))
    }
    fn receive(&mut self) -> Result<()> {
        let mut line = String::new();
        self.ended = self.channel.read_line(&mut line).unwrap_or(0) == 0;
        if self.ended {
            let _ = self.keeper.wait();
            return Err(Fault::refuse("custody_lost"));
        }
        let reply: std::result::Result<u64, String> = serde_json::from_str(&line)?;
        self.geometry = reply.map_err(|code| Fault::refuse(&code))?;
        Ok(())
    }
    /// Deliver one input, or let go of every held key and button.
    fn call(&mut self, input: Option<Input>) -> Result<()> {
        // A keeper that is gone shows in the answer.
        let _ = self.send(input);
        self.receive()
    }

    fn send(&mut self, input: Option<Input>) -> Result<()> {
        writeln!(self.channel.get_mut(), "{}", json!(input))?;
        Ok(())
    }
}

impl Seat {
    fn new(display: &str, authority: &str, desktop: bool) -> Result<Self> {
        let authority = PathBuf::from(authority);
        require(authority.is_absolute(), "invalid_authority")?;
        let forwarded = desktop && display.starts_with("localhost:");
        Ok(Self {
            number: local_display(if forwarded {
                &display["localhost".len()..]
            } else {
                display
            })?,
            authority,
            desktop,
            forwarded,
        })
    }
    fn connect(&self) -> Result<X> {
        if self.forwarded {
            return x11::connect_forwarded(self.number, &self.authority);
        }
        let cookie = x11::cookie(&self.authority, self.number)?;
        if self.desktop {
            return x11::connect_desktop(self.number, &cookie);
        }
        x11::connect(self.number, &cookie, None)
    }
    /// Read this display's keyboard layout, or replace it, with the compiler of its X server.
    fn keyboard(&self, layout: Option<&[u8]>) -> Result<Vec<u8>> {
        let display = format!(
            "{}:{}",
            if self.forwarded { "localhost" } else { "" },
            self.number
        );
        let mut child = Command::new("xkbcomp")
            .env("XAUTHORITY", &self.authority)
            .args(match layout {
                Some(_) => ["-w0", "-", &display],
                None => ["-xkb", &display, "-"],
            })
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all(layout.unwrap_or_default())?;
        drop(stdin);
        let output = child.wait_with_output()?;
        require(output.status.success(), "keyboard_layout_unavailable")?;
        Ok(output.stdout)
    }
}

/// The human's turn and the input to release when it ends.
struct Kept {
    control: Control,
    /// The release of every key and button that the session holds down.
    held: Vec<serde_json::Value>,
    /// The session's X connection and seat, and the human's seat.
    keyboard: Option<(X, Seat, Seat)>,
    /// The session's own layout, while it borrows the human's.
    own: Option<Vec<u8>>,
}
impl Kept {
    /// A key or button counts as held, or as released, only once the session has said so.
    fn deliver(&mut self, mut input: serde_json::Value) -> Result<()> {
        let down = input["down"] == true;
        let held = self
            .held
            .iter()
            .position(|held| ["code", "button"].iter().all(|id| held[id] == input[id]));
        if input["down"].is_boolean() && held.is_some() == down {
            return Ok(());
        }
        if let (Some(code), Some((x, session, human))) = (input["code"].as_u64(), &self.keyboard) {
            let symbols = || -> Result<_> {
                Ok(json!(
                    x.get_keyboard_mapping(code as u8, 1)?.reply()?.keysyms
                ))
            };
            // Native custody ends on a key whose symbols differ from those that the human pressed.
            if down && symbols()? != input["symbols"] {
                let layout = human.keyboard(None)?;
                if self.own.is_none() {
                    self.own = Some(session.keyboard(None)?);
                }
                session.keyboard(Some(&layout))?;
                require(symbols()? == input["symbols"], "unsupported_key")?;
            }
            input["symbols"] = symbols()?;
        }
        self.control.input(serde_json::from_value(input.clone())?)?;
        // A held button goes up where the pointer last was.
        for held in self.held.iter_mut().filter(|held| held["x"].is_u64()) {
            if input["x"].is_u64() {
                (held["x"], held["y"]) = (input["x"].clone(), input["y"].clone());
            }
        }
        if let Some(held) = held {
            self.held.remove(held);
        } else if down {
            input["down"] = false.into();
            self.held.push(input);
        }
        Ok(())
    }
    fn restore_layout(&mut self) -> Result<()> {
        if let (Some((_, session, _)), Some(own)) = (&self.keyboard, &self.own) {
            session.keyboard(Some(own))?;
            self.own = None;
        }
        Ok(())
    }
    /// Deliver one input. A return, or none, first lets go of everything.
    fn input(&mut self, input: serde_json::Value) -> Result<()> {
        let returning = input["kind"] == "return";
        if returning || input.is_null() {
            while let Some(held) = self.held.first() {
                self.deliver(held.clone())?;
            }
        }
        if returning {
            // The AI types with the session's own layout as soon as control is back.
            self.restore_layout()?;
        }
        if input.is_null() {
            return Ok(());
        }
        self.deliver(input)
    }

    fn window_closed(&mut self, live: impl Fn(Option<u64>) -> bool) -> Result<()> {
        let deadline_ns = mono_ns() + OBSERVE.as_nanos() as u64;
        let end = Instant::now() + OBSERVE;
        loop {
            x11::deadline(end);
            match self
                .input(serde_json::Value::Null)
                .and_then(|()| self.restore_layout())
            {
                Err(error) if Instant::now() >= end => return Err(error),
                // Release immediately. Give the resident time to see the window exit so it can
                // record the reason for the return. The native Return still verifies custody.
                Ok(()) if Instant::now() >= end || !live(Some(deadline_ns)) => {
                    return self.control.input(Input::Return).map(|_| ());
                }
                _ => thread::sleep(POLL.min(end.saturating_duration_since(Instant::now()))),
            }
        }
    }
}
/// Take control for the window at the other end of stdin, and return it when it closes.
fn run_keeper(socket: PathBuf, session: String, keyboard: Option<(X, Seat, Seat)>) -> Result<()> {
    let _ = rustix::process::setsid();
    let stdin = std::io::stdin().as_fd().try_clone_to_owned()?;
    let mut window = BufReader::new(UnixStream::from(stdin));
    let peer = ipc::pin_peer(&socket)?;
    let identity = loop {
        match ipc::identity(&socket, Some(peer)) {
            Err(e) if e.code == "deadline" && !readable(window.get_ref(), 0) => continue,
            result => break result?,
        }
    };
    let host = identity["host"]
        .as_str()
        .ok_or_else(|| Fault::refuse("invalid_reply"))?;
    let (control, geometry) = loop {
        if readable(window.get_ref(), 0) {
            return Ok(());
        }
        match Control::take_viewer(&socket, peer, &session, host) {
            Ok(taken) => break taken,
            Err(e)
                if (busy(&e)
                    || matches!(e.code.as_str(), "stale_view" | "held_input" | "deadline"))
                    && !readable(window.get_ref(), 20) => {}
            Err(e) => return Err(e),
        }
    };
    let epoch = control.epoch;
    let mut kept = Kept {
        control,
        held: Vec::new(),
        keyboard,
        own: None,
    };
    let answer = |window: &mut BufReader<UnixStream>, reply: std::result::Result<u64, &str>| {
        writeln!(window.get_mut(), "{}", json!(reply)).is_ok()
    };
    let live = |deadline| {
        let status = Operation::ViewStatus {
            session: session.clone(),
        };
        let result = match deadline {
            Some(end) => ipc::call_pinned_within(&socket, status, Some(peer), end),
            None => ipc::call_pinned(&socket, status, Some(peer)),
        };
        match result {
            Ok(ipc::Received { result, .. }) => {
                result["holder"] == "human" && result["control_epoch"] == epoch
            }
            Err(e) => !over(peer, &e),
        }
    };
    if !answer(&mut window, Ok(geometry)) {
        return kept.window_closed(live);
    }
    loop {
        let ready = readable(window.get_ref(), 1000);
        x11::deadline(Instant::now() + OBSERVE);
        if !ready {
            if !live(None) {
                return kept.restore_layout();
            }
            continue;
        }
        let mut line = String::new();
        if window.read_line(&mut line).unwrap_or(0) == 0 || line == WINDOW_CLOSED {
            return kept.window_closed(live);
        }
        let input: serde_json::Value = serde_json::from_str(&line)?;
        let returning = input["kind"] == "return";
        let result = kept.input(input);
        if result.as_ref().is_err_and(|e| e.code == "viewer_closed") {
            return kept.window_closed(live);
        }
        if result.is_err() && !live(None) {
            return kept.restore_layout();
        }
        let reply = result.as_ref().map(|()| geometry);
        let answered = answer(&mut window, reply.map_err(|e| e.code.as_str()));
        if returning && result.is_ok() {
            return kept.restore_layout();
        }
        if !answered {
            return kept.window_closed(live);
        }
    }
}

/// Whether Standpoint reserved this X display for a session or a private seat. The AI's own input
/// reaches such a display, so a window with the take button never opens there.
fn reserved(display: u16) -> Result<bool> {
    let name = format!("@standpoint-display-{display}");
    let sockets = std::fs::read("/proc/net/unix")?;
    Ok(String::from_utf8_lossy(&sockets)
        .lines()
        .any(|line| line.ends_with(&name)))
}

const FORM_WIDTH: u16 = 720;
const FORM_HEIGHT: u16 = 394;
const FORM_BG: [u8; 3] = [0x15, 0x1c, 0x22];

struct EndpointForm {
    socket: PathBuf,
    pin: ipc::PeerPin,
    host: String,
    x: X,
    surface: Surface,
    records: Vec<endpoint::Record>,
    choice: usize,
    target_field: bool,
    label: String,
    target: String,
    key: Option<String>,
    message: String,
}

impl EndpointForm {
    fn request(&self, command: endpoint::Operation) -> Result<serde_json::Value> {
        Ok(ipc::endpoint_call(
            &self.socket,
            self.pin,
            &endpoint::Request {
                host: self.host.clone(),
                command,
            },
        )?
        .result)
    }

    fn refresh(&mut self) -> Result<()> {
        self.records =
            serde_json::from_value(self.request(endpoint::Operation::List)?["records"].take())?;
        self.choice = self.choice.min(self.records.len().saturating_sub(1));
        Ok(())
    }

    fn key(&mut self, symbol: u32, text: Option<char>) -> Result<bool> {
        use endpoint::Operation::*;
        let input = if self.target_field {
            &mut self.target
        } else {
            &mut self.label
        };
        match symbol {
            0xff09 | 0xfe20 => self.target_field = !self.target_field,
            0xff08 => {
                if input.pop().is_some() {
                    self.key = None;
                }
            }
            0xff52 | 0xff97 => self.choice = self.choice.saturating_sub(1),
            0xff54 | 0xff99 => {
                self.choice = (self.choice + 1).min(self.records.len().saturating_sub(1))
            }
            0xffc2 => self.refresh()?,
            0xff0d | 0xff8d => {
                let key = match &self.key {
                    Some(key) => key.clone(),
                    None => {
                        let key = token()?;
                        self.key = Some(key.clone());
                        key
                    }
                };
                let saved = self.request(Add {
                    key,
                    label: self.label.clone(),
                    target: self.target.clone(),
                })?;
                let record: endpoint::Record = serde_json::from_value(saved["record"].clone())?;
                self.key = None;
                self.label.clear();
                self.target.clear();
                self.refresh()?;
                if let Some(position) = self
                    .records
                    .iter()
                    .position(|row| row.handle == record.handle)
                {
                    self.choice = position;
                }
                self.message = format!("Saved {}", record.label);
                emit(saved);
            }
            0xffbf | 0xffc0 => {
                let record = self
                    .records
                    .get(self.choice)
                    .ok_or_else(|| Fault::refuse("select_endpoint"))?;
                let selector = endpoint::Selector {
                    handle: record.handle.clone(),
                    revision: record.revision,
                };
                if symbol == 0xffbf {
                    x11::deadline(Instant::now() + OBSERVE);
                    self.x.unmap_window(self.surface.xid)?.check()?;
                    let opened = self.request(Open { selector });
                    if opened.is_err() {
                        x11::deadline(Instant::now() + OBSERVE);
                        self.x.map_window(self.surface.xid)?.check()?;
                    }
                    emit(opened?);
                    return Ok(true);
                } else {
                    emit(self.request(Retire { selector })?);
                    self.refresh()?;
                    self.message = "Endpoint retired".into();
                }
            }
            _ => {
                let limit = if self.target_field {
                    endpoint::TARGET_LIMIT
                } else {
                    endpoint::LABEL_LIMIT
                };
                if let Some(c) = text
                    && input.len() < limit
                {
                    input.push(c);
                    self.key = None;
                }
            }
        }
        Ok(false)
    }

    fn paint(&self) -> Result<()> {
        let Surface { xid, gc, .. } = self.surface;
        x11::deadline(Instant::now() + OBSERVE);
        self.x.clear_area(false, xid, 0, 0, 0, 0)?;
        let text = |y, label: &str| -> Result<()> {
            let bytes = label.as_bytes();
            self.x
                .image_text8(xid, gc, 18, y, &bytes[..bytes.len().min(110)])?;
            Ok(())
        };
        let cursor = |target| {
            if self.target_field == target {
                ">"
            } else {
                " "
            }
        };
        text(25, "Saved VNC and SPICE endpoints")?;
        text(57, &format!("{} Label: {}", cursor(false), self.label))?;
        let suffix = &self.target[self.target.len().saturating_sub(96)..];
        text(77, &format!("{} Target: {suffix}", cursor(true)))?;
        text(105, "Tab: change field    Enter: save    F5: refresh")?;
        text(130, "Up/Down: select    F2: open console    F3: retire")?;
        let from = self.choice.saturating_sub(8);
        for (i, record) in self.records.iter().enumerate().skip(from).take(9) {
            text(
                162 + (i - from) as i16 * 22,
                &format!(
                    "{} {}  {}",
                    if i == self.choice { ">" } else { " " },
                    record.label,
                    record.target
                ),
            )?;
        }
        text(374, &self.message)?;
        self.x.flush()?;
        Ok(())
    }
}

// Core key events carry the XKB group in bits 13–14. The core map has the first
// two levels of groups one and two first, then the remaining levels and groups.
fn form_key(x: &X, event: KeyPressEvent) -> Result<(u32, Option<char>)> {
    let keys = x.get_keyboard_mapping(event.detail, 1)?.reply()?.keysyms;
    let state = u16::from(event.state);
    let group = usize::from((state >> 13) & 3);
    let pair = |i| keys.get(i).copied().unwrap_or(0);
    let base = group * 2;
    let first = pair(base);
    let (first, second) = if first != 0 {
        (first, pair(base + 1))
    } else {
        (pair(0), pair(1))
    };
    let ascii = |symbol| char::from_u32(symbol).filter(char::is_ascii);
    let shift = event.state.contains(KeyButMask::SHIFT);
    let caps = event.state.contains(KeyButMask::LOCK);
    let alpha = ascii(first).is_some_and(|c| c.is_ascii_alphabetic());
    let mut symbol = if shift ^ (caps && alpha) && second != 0 {
        second
    } else {
        first
    };
    let mut text = ascii(symbol);
    if (0xffb0..=0xffb9).contains(&second) || matches!(second, 0xffae | 0xffac) {
        let modifiers = x.get_modifier_mapping()?.reply()?;
        let width = modifiers.keycodes.len() / 8;
        if width != 0 {
            for (i, codes) in modifiers.keycodes.chunks_exact(width).enumerate() {
                if state & (1 << i) == 0 {
                    continue;
                }
                for &code in codes.iter().filter(|&&c| c != 0) {
                    if x.get_keyboard_mapping(code, 1)?
                        .reply()?
                        .keysyms
                        .contains(&0xff7f)
                    {
                        symbol = if shift { first } else { second };
                    }
                }
            }
        }
        text = match symbol {
            0xffb0..=0xffb9 => char::from_u32(symbol - 0xffb0 + u32::from(b'0')),
            0xffae => Some('.'),
            0xffac => Some(','),
            _ => None,
        };
    } else if let Some(c) = text
        && alpha
        && second == 0
        && shift ^ caps
    {
        text = Some(c.to_ascii_uppercase());
    } else {
        text = text.or(match symbol {
            0xff80 => Some(' '),
            0xffaa => Some('*'),
            0xffab => Some('+'),
            0xffad => Some('-'),
            0xffaf => Some('/'),
            0xffbd => Some('='),
            _ => None,
        });
    }
    Ok((
        symbol,
        text.filter(|c| !event.state.contains(KeyButMask::CONTROL) && matches!(c, ' '..='~')),
    ))
}

fn run_endpoints(x: X, socket: PathBuf, stop: &AtomicBool) -> Result<()> {
    let pin = ipc::pin_peer(&socket)?;
    let host = ipc::identify(&socket, Some(pin))?;
    x11::deadline(Instant::now() + OBSERVE);
    let surface = Surface::new(&x, FORM_WIDTH, FORM_HEIGHT, &Place::Endpoints, None)?;
    x.change_window_attributes(
        surface.xid,
        &ChangeWindowAttributesAux::new().event_mask(
            EventMask::EXPOSURE
                | EventMask::STRUCTURE_NOTIFY
                | EventMask::KEY_PRESS
                | EventMask::KEY_RELEASE
                | EventMask::FOCUS_CHANGE,
        ),
    )?
    .check()?;
    let xid = surface.xid;
    let mut form = EndpointForm {
        socket,
        pin,
        host,
        x,
        surface,
        records: vec![],
        choice: 0,
        target_field: false,
        label: String::new(),
        target: String::new(),
        key: None,
        message: String::new(),
    };
    form.refresh()?;
    x11::deadline(Instant::now() + OBSERVE);
    form.x.map_window(xid)?.check()?;
    let mut pressed = BTreeSet::new();
    while !stop.load(Ordering::Acquire) {
        x11::deadline(Instant::now() + OBSERVE);
        let Some(event) = form.x.poll_for_event()? else {
            wait_events(&form.x, Instant::now() + POLL)?;
            continue;
        };
        if form.surface.closes(&event) {
            break;
        }
        match event {
            Event::Error(e) => return Err(Fault::runtime(format!("{e:?}"))),
            Event::Expose(e) if e.window == xid && e.count == 0 => form.paint()?,
            Event::ConfigureNotify(e) if e.window == xid => form.paint()?,
            Event::FocusOut(e) if e.event == xid => pressed.clear(),
            Event::KeyRelease(e) if e.event == xid && e.response_type & 0x80 == 0 => {
                pressed.remove(&e.detail);
            }
            Event::KeyPress(e)
                if e.event == xid && e.response_type & 0x80 == 0 && pressed.insert(e.detail) =>
            {
                let (symbol, text) = form_key(&form.x, e)?;
                match form.key(symbol, text) {
                    Ok(true) => break,
                    Ok(false) => (),
                    Err(error) => {
                        form.message = error.code.clone();
                        eprintln!("{error}");
                    }
                }
                form.paint()?;
            }
            _ => (),
        }
    }
    Ok(())
}

/// Root coordinates `X,Y` of the passive window, each in 0..=32767.
fn origin(v: &str) -> Result<(i16, i16)> {
    let coordinate = |s: &str| {
        s.parse::<i16>()
            .ok()
            .filter(|_| s.bytes().all(|b| b.is_ascii_digit()))
    };
    match v
        .split_once(',')
        .map(|(x, y)| (coordinate(x), coordinate(y)))
    {
        Some((Some(x), Some(y))) => Ok((x, y)),
        _ => Err(Fault::refuse("invalid_origin")),
    }
}

fn local_display(display: &str) -> Result<u16> {
    let display = display.strip_prefix("unix").unwrap_or(display);
    let display = display.strip_suffix(".0").unwrap_or(display);
    display
        .strip_prefix(':')
        .filter(|number| number.bytes().all(|digit| digit.is_ascii_digit()))
        .and_then(|number| number.parse().ok())
        .ok_or_else(|| Fault::refuse("invalid_display"))
}

fn run() -> Result<()> {
    let mut args = env::args().skip(1).peekable();
    let endpoints = args.next_if(|argument| argument == "--endpoints").is_some();

    let mut opts = BTreeMap::new();
    while let Some(k) = args.next() {
        require(
            matches!(
                k.as_str(),
                "--socket" | "--session" | "--display" | "--xauthority"
            ) || (!endpoints
                && matches!(k.as_str(), "--origin" | "--window" | "--target" | "--hold")),
            "invalid_option",
        )?;
        require(
            opts.insert(
                k,
                args.next().ok_or_else(|| Fault::refuse("missing_value"))?,
            )
            .is_none(),
            "duplicate_option",
        )?;
    }
    require(
        opts.contains_key("--socket")
            && opts.contains_key("--display")
            && opts.contains_key("--xauthority")
            && (opts.contains_key("--session") != endpoints),
        "missing_option",
    )?;
    let place = match opts.get("--window") {
        Some(focus) => Place::Desktop {
            quiet: focus == "quiet",
        },
        None => Place::Fixed(opts.get("--origin").map_or(Ok((0, 0)), |v| origin(v))?),
    };
    let seat = Seat::new(
        &opts["--display"],
        &opts["--xauthority"],
        matches!(place, Place::Desktop { .. }),
    )?;
    let socket = PathBuf::from(&opts["--socket"]);
    x11::deadline(Instant::now() + Duration::from_secs(12));
    let target = opts
        .get("--target")
        .and_then(|v| v.split_once(','))
        .map(|(display, authority)| Seat::new(display, authority, false))
        .transpose()?;
    if opts.contains_key("--hold") {
        let keyboard = target
            .map(|session| Ok::<_, Fault>((session.connect()?, session, seat)))
            .transpose()?;
        return run_keeper(socket, opts["--session"].clone(), keyboard);
    }
    require(
        matches!(place, Place::Fixed(_)) || seat.forwarded || !reserved(seat.number)?,
        "standpoint_display",
    )?;
    let x = seat.connect()?;
    let stop = Arc::new(AtomicBool::new(false));
    signal_hook::flag::register(SIGTERM, stop.clone())?;
    signal_hook::flag::register(SIGINT, stop.clone())?;
    detectable_repeat(&x)?;
    Receipts::open(std::io::stdout());
    let result = if endpoints {
        run_endpoints(x, socket, &stop)
    } else {
        let session = opts["--session"].clone();
        let peer = ipc::pin_peer(&socket)?;
        let reader = Reader::start(socket, peer, session.clone(), target);
        run_viewer(x, peer, session, place, seat, stop, reader)
    };
    let (dropped, delivered) = Receipts::close(Duration::from_secs(1));
    if dropped > 0 || !delivered {
        eprintln!("standpoint.viewer receipts_dropped={dropped} receipts_delivered={delivered}");
    }
    result
}

fn run_viewer(
    x: X,
    peer: ipc::PeerPin,
    session: String,
    place: Place,
    seat: Seat,
    stop: Arc<AtomicBool>,
    reader: Reader,
) -> Result<()> {
    let bar_height = if matches!(place, Place::Desktop { .. }) {
        x.change_window_attributes(
            x11::root(&x),
            &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE),
        )?
        .check()?;
        bar_height(&x, scale(&x))?
    } else {
        BAR as u16
    };
    let mut viewer = Viewer {
        stop,
        dirty: true,
        repaired: false,
        picture_dirty: true,
        try_early: false,
        invalidated: None,
        paints: 0,
        coalesced: 0,
        still: 0,
        steals: 0,
        pending: None,
        shown: Shown::new(),
        measurement: env::var_os("STANDPOINT_MEAS_GRANTS").and_then(|grant| {
            let run = env::var("VP_MEAS_RUN").ok()?;
            ipc::events::Sink::enroll(
                &PathBuf::from(grant),
                &run,
                "standpoint.viewer",
                &session,
                None,
            )
            .ok()
        }),
        trace: env::var_os("STANDPOINT_VIEWER_TRACE").is_some(),
        peer,
        asked: None,
        control: None,
        returning: false,
        keyboard_button: false,
        owner: None,
        owner_since: 0,
        last_live: Instant::now(),
        ended: None,
        bar: Bar::Unavailable,
        bar_height,
        title: "Standpoint".to_string(),
        session,
        seat,
        x,
        observer: None,
        surface: None,
        frame: None,
        pixels: Vec::new(),
        uploaded: Vec::new(),
        prior_focus: None,
        pressed: false,
        pointer: None,
        presented: None,
        at: (0, 0),
        hidden: matches!(place, Place::Desktop { .. }),
        ready: false,
        poll: Instant::now(),
        place,
    };
    let result = viewer.run(reader);
    let cleanup = viewer
        .finish()
        .inspect_err(|e| eprintln!("focus cleanup {e}"));
    let result = cleanup.and(result);
    if let Some(sink) = viewer.measurement.take() {
        let outcome = sink.finish(result.is_ok());
        if outcome != "sealed" {
            eprintln!("standpoint.viewer measurement_close={outcome}");
        }
    }
    result
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(i32::from(e.rc));
    }
}

#[test]
fn redraw_witness_keeps_pending_until_pixels_match() {
    let paint = json!({"sequence": 1, "sha256": frame::digest(b"saved"), "submitted_ns": 10});
    let mut pending = Some((paint.clone(), 32, 24, false));
    let mut shown = Shown::new();
    let end = Instant::now() + OBSERVE;
    for reason in ["digest_mismatch", "root_mismatch", "drawable_obscured"] {
        assert!(
            settle(&mut pending, end, &mut shown, true, |_, _, _| {
                Err(Fault::refuse(reason))
            })
            .is_none()
        );
        assert_eq!(pending.as_ref().unwrap().0, paint);
        assert!(!shown.contains(paint["sha256"].as_str().unwrap()));
    }
    let witnessed = settle(&mut pending, end, &mut shown, true, |sha, width, height| {
        assert_eq!(
            (sha, width, height),
            (paint["sha256"].as_str().unwrap(), 32, 24)
        );
        Ok(())
    })
    .unwrap();
    assert_eq!(witnessed["visible"], true);
    assert_eq!(witnessed["submitted_ns"], paint["submitted_ns"]);
    assert!(
        settle(
            &mut pending,
            end,
            &mut shown,
            false,
            |_, _, _| unreachable!()
        )
        .is_none()
    );

    pending = Some((paint, 32, 24, true));
    assert!(
        settle(
            &mut pending,
            end,
            &mut shown,
            true,
            |_, _, _| unreachable!()
        )
        .is_none()
    );
    let repeat = settle(
        &mut pending,
        end,
        &mut shown,
        false,
        |_, _, _| unreachable!(),
    )
    .unwrap();
    assert_eq!(repeat["reason"], "repeated_pixels");
}

#[test]
fn origin_accepts_only_screen_coordinates() {
    assert_eq!(origin("245,20").unwrap(), (245, 20));
    for bad in ["-1,0", "1,", "x,y", "40000,0"] {
        assert_eq!(origin(bad).unwrap_err().code, "invalid_origin");
    }
    for (local, number) in [
        (":0", 0),
        (":0.0", 0),
        ("unix:0", 0),
        ("unix:00000.0", 0),
        (":65535", u16::MAX),
    ] {
        assert_eq!(local_display(local).unwrap(), number, "{local}");
    }
    for bad in ["remote:0", ":65536", ":+0", ":0.1", ":", ":０"] {
        assert_eq!(local_display(bad).unwrap_err().code, "invalid_display");
    }
}
