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
        "go" if hit.x < SIDE_END => 3,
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
    dirty.left >= l.x(4) && dirty.right <= l.x(217) && dirty.top >= l.header && dirty.bottom <= l.h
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
