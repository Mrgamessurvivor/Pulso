//! Coordinates for the buffered client area. Window pixels outside it are margins.
use crate::draw::{Hit, BG, SCREEN_H};
use windows_sys::Win32::{Foundation::RECT, Graphics::Gdi::*};

pub fn viewport(client: RECT) -> RECT {
    let w = client.right.min(4096);
    // Preserve the initial size even when rounding the height discarded a fraction.
    let w = if w * SCREEN_H / 1280 <= client.bottom {
        w
    } else {
        client.bottom * 1280 / SCREEN_H
    }
    .max(1);
    let h = (w * SCREEN_H / 1280).max(1);
    let left = (client.right - w) / 2;
    let top = (client.bottom - h) / 2;
    RECT {
        left,
        top,
        right: left + w,
        bottom: top + h,
    }
}

pub fn margins(client: RECT, frame: RECT) -> [RECT; 4] {
    [
        RECT {
            bottom: frame.top,
            ..client
        },
        RECT {
            top: frame.bottom,
            ..client
        },
        RECT {
            left: 0,
            right: frame.left,
            ..frame
        },
        RECT {
            left: frame.right,
            right: client.right,
            ..frame
        },
    ]
}

fn intersect(a: RECT, b: RECT) -> Option<RECT> {
    let r = RECT {
        left: a.left.max(b.left),
        top: a.top.max(b.top),
        right: a.right.min(b.right),
        bottom: a.bottom.min(b.bottom),
    };
    (r.left < r.right && r.top < r.bottom).then_some(r)
}

pub fn damage(frame: RECT, hit: Hit) -> RECT {
    let w = frame.right - frame.left;
    let h = frame.bottom - frame.top;
    // Cover antialiasing, the selector's focus ring and the end frets.
    let pad = match hit.a.0 {
        "go" if hit.x == 13 => 3,
        "note" => 30,
        _ => 10,
    };
    RECT {
        left: frame.left + (hit.x - pad).max(0) * w / 1280,
        top: frame.top + (hit.y - pad).max(0) * h / SCREEN_H,
        right: frame.left + ((hit.x + hit.w + pad).min(1280) * w + 1279) / 1280,
        bottom: frame.top + ((hit.y + hit.h + pad).min(SCREEN_H) * h + SCREEN_H - 1) / SCREEN_H,
    }
}

pub fn nav_only(frame: RECT, dirty: RECT) -> bool {
    let w = frame.right - frame.left;
    let h = frame.bottom - frame.top;
    dirty.left >= frame.left + 6 * w / 1280
        && dirty.right <= frame.left + 215 * w / 1280
        && dirty.top >= frame.top + 86 * h / SCREEN_H
        && dirty.bottom <= frame.top + 760 * h / SCREEN_H
}

// Never clear the window behind the buffer, even for a maximized window.
// BeginPaint also clips the blit to the exact union of invalidated controls.
pub unsafe fn present(dc: HDC, src: HDC, client: RECT, frame: RECT, dirty: RECT) {
    for edge in margins(client, frame) {
        if let Some(strip) = intersect(edge, dirty) {
            let color = (BG & 0xff) << 16 | (BG & 0xff00) | (BG >> 16);
            SetDCBrushColor(dc, color);
            FillRect(dc, &strip, GetStockObject(DC_BRUSH).cast());
        }
    }
    if let Some(r) = intersect(frame, dirty) {
        BitBlt(
            dc,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            src,
            r.left - frame.left,
            r.top - frame.top,
            SRCCOPY,
        );
    }
}
