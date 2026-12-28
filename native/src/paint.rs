//! Window layout shared by painting, hit testing and dirty regions.
use crate::draw::{Hit, SCREEN_H};
use windows_sys::Win32::{Foundation::RECT, Graphics::Gdi::*};

pub const SIDE_END: i32 = 221;
const MAIN_W: i32 = 1280 - SIDE_END;
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub side: i32,
    pub w: i32,
    pub h: i32,
}
impl Layout {
    pub fn new(w: i32, h: i32) -> Self {
        // Keep the menu readable but put extra width into the lesson.
        let side = (w * SIDE_END / 1280).min(h * 235 / SCREEN_H).max(1);
        Self { side, w, h }
    }
    pub fn sx(self, nav: bool) -> f32 {
        if nav {
            self.side as f32 / SIDE_END as f32
        } else {
            (self.w - self.side) as f32 / MAIN_W as f32
        }
    }
    pub fn origin(self, nav: bool) -> f32 {
        if nav {
            0.
        } else {
            self.side as f32 - SIDE_END as f32 * self.sx(false)
        }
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
        (u, y * SCREEN_H / self.h)
    }
}

pub fn damage(frame: RECT, hit: Hit) -> RECT {
    let l = Layout::new(frame.right, frame.bottom);
    // Include the label below the update button, also when the pointer leaves.
    let hit = if hit.a == ("updates", 0) {
        Hit {
            x: 1041,
            y: 13,
            w: 210,
            h: 97,
            ..hit
        }
    } else {
        hit
    };
    let pad = match hit.a.0 {
        "go" if hit.x == 13 => 3,
        "note" => 30,
        _ => 10,
    };
    RECT {
        left: l.x((hit.x - pad).max(0)),
        top: (hit.y - pad).max(0) * l.h / SCREEN_H,
        right: (l.x((hit.x + hit.w + pad).min(1280)) + 1).min(l.w),
        bottom: ((hit.y + hit.h + pad).min(SCREEN_H) * l.h + SCREEN_H - 1) / SCREEN_H,
    }
}

pub fn nav_only(frame: RECT, dirty: RECT) -> bool {
    let l = Layout::new(frame.right, frame.bottom);
    dirty.left >= l.x(6)
        && dirty.right <= l.x(215)
        && dirty.top >= 86 * l.h / SCREEN_H
        && dirty.bottom <= 760 * l.h / SCREEN_H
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
