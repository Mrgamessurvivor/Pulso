//! Window layout shared by painting, hit testing and dirty regions.
use crate::draw::{Hit, SCREEN_H};
use windows_sys::Win32::{Foundation::RECT, Graphics::Gdi::*};

pub const SIDE_END: i32 = 221;
const MAIN_W: i32 = 1280 - SIDE_END;
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub side: i32,
    pub header: i32,
    pub dpi: u32,
    pub w: i32,
    pub h: i32,
}
impl Layout {
    pub fn new(w: i32, h: i32) -> Self {
        Self::at_dpi(w, h, 96)
    }
    pub fn at_dpi(w: i32, h: i32, dpi: u32) -> Self {
        // Size navigation in device-independent pixels. A wider lesson should
        // not make a button grow indefinitely on a desktop or ultrawide.
        let density = dpi.max(96) as f32 / 96.;
        let preferred = (166. * density + h as f32 / 30.).min(224. * density);
        let side = (preferred.round() as i32)
            .min(w * 18 / 100)
            .min(h * 29 / 100)
            .max(1);
        let header = (side * 68 / 194).min(h / 9).max(1);
        Self {
            side,
            header,
            dpi,
            w,
            h,
        }
    }
    pub fn chrome(self) -> f32 {
        self.side as f32 / 194.
    }
    pub fn sy(self) -> f32 {
        (self.h - self.header).max(1) as f32 / (SCREEN_H - 80) as f32
    }
    pub fn y(self, y: i32) -> i32 {
        if y < 80 {
            y * self.header / 80
        } else {
            self.header + (y - 80) * (self.h - self.header) / (SCREEN_H - 80)
        }
    }
    pub fn sx(self) -> f32 {
        (self.w - self.side) as f32 / MAIN_W as f32
    }
    pub fn origin(self) -> f32 {
        self.side as f32 - SIDE_END as f32 * self.sx()
    }
    pub fn x(self, x: i32) -> i32 {
        if x <= SIDE_END {
            x * self.side / SIDE_END
        } else {
            self.side + (x - SIDE_END) * (self.w - self.side) / MAIN_W
        }
    }
    pub fn logical(self, x: i32, y: i32) -> (i32, i32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return (-1, -1);
        }
        let u = if x < self.side {
            x * SIDE_END / self.side
        } else {
            SIDE_END + (x - self.side) * MAIN_W / (self.w - self.side).max(1)
        };
        let v = if y < self.header {
            y * 80 / self.header
        } else {
            80 + (y - self.header) * (SCREEN_H - 80) / (self.h - self.header).max(1)
        };
        (u, v)
    }
}

pub fn damage(l: Layout, hit: Hit) -> RECT {
    // Include the floating version label on both entry and exit.
    if hit.a == ("updates", 0) {
        return RECT {
            left: (l.x(1242) - (180. * l.chrome()).ceil() as i32).max(0),
            top: 0,
            right: l.w,
            bottom: (l.header + (36. * l.chrome()).ceil() as i32).min(l.h),
        };
    }
    let pad = match hit.a.0 {
        "go" | "explore" | "find" | "theme" if hit.x < SIDE_END => 3,
        "note" => 30,
        _ => 10,
    };
    RECT {
        left: l.x((hit.x - pad).max(0)),
        top: l.y((hit.y - pad).max(0)),
        right: (l.x((hit.x + hit.w + pad).min(1280)) + 1).min(l.w),
        bottom: (l.y((hit.y + hit.h + pad).min(SCREEN_H)) + 1).min(l.h),
    }
}

pub fn nav_only(l: Layout, dirty: RECT) -> bool {
    dirty.left >= l.x(4) && dirty.right <= l.x(217) && dirty.top >= 0 && dirty.bottom <= l.h
}

// BeginPaint clips the blit to the union of invalidated controls. The entire
// client is backed by the DIB, so there's no intermediate background fill.
pub unsafe fn present(dc: HDC, src: HDC, r: RECT) {
    BitBlt(
        dc,
        r.left,
        r.top,
        r.right - r.left,
        r.bottom - r.top,
        src,
        r.left,
        r.top,
        SRCCOPY,
    );
}

use crate::draw::{ease, Canvas};
use std::time::Instant;

/// A highlight starts at its current strength, even if the mouse reverses
/// direction partway through the transition.
struct Highlight {
    hit: Hit,
    since: Instant,
    from: f32,
    inside: bool,
}
impl Highlight {
    fn at(&self, now: Instant) -> f32 {
        let t = ease(now.saturating_duration_since(self.since).as_secs_f32() / Motion::HOVER);
        self.from + (u8::from(self.inside) as f32 - self.from) * t
    }
}

/// The next screen is live immediately. Only the pixels of the old view fade,
/// and the scratch DIB is reused until the window is resized.
#[derive(Default)]
pub struct Motion {
    previous: Option<Box<Canvas>>,
    fade: Option<Instant>,
    highlights: Vec<Highlight>,
}
impl Motion {
    const FADE: f32 = 0.155;
    const HOVER: f32 = 0.105;
    pub fn start(&mut self, src: HDC, w: i32, h: i32) {
        if w <= 0 || h <= 0 || i64::from(w) * i64::from(h) > 9_000_000 {
            return;
        }
        let back = self
            .previous
            .get_or_insert_with(|| Box::new(Canvas::screen(w, h)));
        if unsafe { BitBlt(back.dc, 0, 0, w, h, src, 0, 0, SRCCOPY) } != 0 {
            self.fade = Some(Instant::now());
        }
    }
    pub fn active(&self) -> bool {
        self.blending() || !self.highlights.is_empty()
    }
    pub fn blending(&self) -> bool {
        self.fade.is_some()
    }
    pub fn stop(&mut self) {
        self.fade = None;
        self.highlights.clear();
    }
    pub fn blend(&mut self, dest: HDC) {
        if let Some(start) = self.fade {
            self.blend_at(dest, start.elapsed().as_secs_f32())
        }
    }
    pub(super) fn blend_at(&mut self, dest: HDC, elapsed: f32) {
        let Some(prev) = self.previous.as_ref() else {
            return;
        };
        // Smoothstep has zero velocity at both ends. Keep the last frame
        // scheduled even if the 8-bit opacity has already rounded to zero.
        let t = (elapsed / Self::FADE).clamp(0., 1.);
        let alpha = ((1. - t * t * (3. - 2. * t)) * 255.).round() as u8;
        if t >= 1. {
            self.fade = None;
            return;
        }
        let op = BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: alpha,
            AlphaFormat: 0,
        };
        unsafe {
            GdiAlphaBlend(
                dest, 0, 0, prev.w, prev.h, prev.dc, 0, 0, prev.w, prev.h, op,
            );
        }
    }
    pub fn hover(&mut self, hit: Hit, inside: bool) {
        self.hover_at(hit, inside, Instant::now());
    }
    fn hover_at(&mut self, hit: Hit, inside: bool, now: Instant) {
        if let Some(h) = self.highlights.iter_mut().find(|h| h.hit == hit) {
            h.from = h.at(now);
            h.since = now;
            h.inside = inside;
        } else {
            self.highlights.push(Highlight {
                hit,
                inside,
                since: now,
                from: u8::from(!inside) as f32,
            });
        }
    }
    pub fn hover_level(&self, hit: Hit, over: bool) -> f32 {
        self.highlights
            .iter()
            .find(|h| h.hit == hit && h.inside == over)
            .map(|h| h.at(Instant::now()))
            .unwrap_or(u8::from(over) as f32)
    }
    pub fn hover_damage(&mut self, mut invalidate: impl FnMut(Hit)) {
        let now = Instant::now();
        self.highlights.retain(|h| {
            // Include the last repaint to clear the old highlight completely.
            invalidate(h.hit);
            now.saturating_duration_since(h.since).as_secs_f32() < Self::HOVER
        });
    }
}

#[test]
fn fade_is_monotone_and_ends_on_the_exact_target() {
    let mut canvas = Canvas::screen(320, 210);

    unsafe {
        PatBlt(canvas.dc, 0, 0, 320, 210, BLACKNESS);
    }
    canvas.motion.start(canvas.dc, 320, 210);
    assert!(canvas.motion.blending());
    let mut last = 0;
    for ms in [0, 20, 50, 90, 155] {
        unsafe {
            PatBlt(canvas.dc, 0, 0, 320, 210, WHITENESS);
        }
        canvas.motion.blend_at(canvas.dc, ms as f32 / 1000.);
        let value = canvas.pixels()[100];
        if ms == 0 {
            assert_eq!(value, 0);
        } else {
            assert!(value > last, "fade at {ms} ms was {value} after {last}");
        }
        last = value;
    }
    assert!(!canvas.motion.blending());
    assert!(canvas.pixels().chunks_exact(4).all(|p| p[..3] == [255; 3]));
}

#[test]
fn hover_reverses_from_the_current_intensity_and_clears() {
    let mut m = Motion::default();
    let h = Hit {
        x: 20,
        y: 30,
        w: 170,
        h: 42,
        a: ("go", 1),
    };
    let now = Instant::now();
    let mid = now - std::time::Duration::from_millis(180);
    m.hover_at(h, true, mid - std::time::Duration::from_millis(35));
    let level = m.highlights[0].at(mid);
    assert!(level > 0. && level < 1.);
    m.hover_at(h, false, mid);
    assert_eq!(m.highlights.len(), 1);
    assert_eq!(m.highlights[0].at(mid), level);
    assert_eq!(m.highlights[0].at(now), 0.);
    let mut hits = vec![];
    m.hover_damage(|h| hits.push(h));
    m.hover_damage(|h| hits.push(h));
    assert_eq!(hits, [h]);
    assert_eq!(m.hover_level(h, false), 0.);
}
