use std::ptr::null_mut;
use windows_sys::Win32::{
    Foundation::RECT,
    Graphics::{Gdi::*, GdiPlus::*},
    UI::Shell::SHCreateMemStream,
};
pub type Act = (&'static str, i32);
pub const BG: u32 = 0x101213;
pub const SIDE: u32 = 0x17191b;
pub const PANEL: u32 = 0x1c1f21;
pub const SUB: u32 = 0x292d30;
pub const EDGE: u32 = 0x34383b;
pub const FG: u32 = 0xf6f6f1;
pub const DIM: u32 = 0xb3b9bb;
pub const GREEN: u32 = 0xc3f966;
pub const LILAC: u32 = 0xc9b9fd;
pub const ICE: u32 = 0x9edcf5;
pub const SUN: u32 = 0xffbf89;
pub const RED: u32 = 0xff9888;
pub const INK: u32 = 0x151915;
pub const PAPER: u32 = 0xf6f5ed;
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    [0, 8, 16]
        .into_iter()
        .map(|k| {
            let x = ((a >> k) & 255) as f32;
            let y = ((b >> k) & 255) as f32;
            ((x + (y - x) * t.clamp(0., 1.)).round() as u32) << k
        })
        .sum()
}
pub fn ease(t: f32) -> f32 {
    1. - (1. - t.clamp(0., 1.)).powi(3)
}
pub fn spring(t: f32) -> f32 {
    1. - (1. + 8. * t) * (-8. * t).exp()
}
pub struct Art {
    token: usize,
    img: *mut GpImage,
    stream: *mut std::ffi::c_void,
}
impl Art {
    pub fn new() -> Self {
        unsafe {
            let mut token = 0;
            let inp = GdiplusStartupInput {
                GdiplusVersion: 1,
                ..Default::default()
            };
            assert_eq!(GdiplusStartup(&mut token, &inp, null_mut()), 0);
            let bytes = include_bytes!("../assets/cover.png");
            let stream = SHCreateMemStream(bytes.as_ptr(), bytes.len() as u32);
            let mut img = null_mut();
            GdipLoadImageFromStream(stream, &mut img);
            Self { token, img, stream }
        }
    }
}
impl Drop for Art {
    fn drop(&mut self) {
        unsafe {
            GdipDisposeImage(self.img);
            if !self.stream.is_null() {
                let v = *(self.stream as *mut *const usize);
                let release: unsafe extern "system" fn(*mut std::ffi::c_void) -> u32 =
                    std::mem::transmute(*v.add(2));
                release(self.stream);
            }
            GdiplusShutdown(self.token)
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub a: Act,
}
impl Hit {
    pub fn has(&self, p: (i32, i32)) -> bool {
        p.0 >= self.x && p.0 < self.x + self.w && p.1 >= self.y && p.1 < self.y + self.h
    }
}
pub const SCREEN_H: i32 = 840;
pub const VERSION: &str = concat!("Pulso · v", env!("CARGO_PKG_VERSION"));
pub const RELEASE: &str = concat!(
    "https://github.com/Mrgamessurvivor/Pulso/releases/tag/v",
    env!("CARGO_PKG_VERSION")
);
pub struct Canvas {
    units: i32,
    pub dc: HDC,
    g: *mut GpGraphics,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    pub w: i32,
    pub h: i32,
    s: f32,
    fonts: Vec<(i32, i32, HFONT)>,
    pub hits: Vec<Hit>,
    pub cursor: (i32, i32),
    pub focus: usize,
    pub press: bool,
    pub reveal: f32,
}
impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        Self::surface(w, h, 800)
    }
    pub fn screen(w: i32, h: i32) -> Self {
        Self::surface(w, h, SCREEN_H)
    }
    fn surface(w: i32, h: i32, units: i32) -> Self {
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            let mut info = BITMAPINFO::default();
            let b = &mut info.bmiHeader;
            b.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            b.biWidth = w;
            b.biHeight = -h;
            b.biPlanes = 1;
            b.biBitCount = 32;
            let mut bits = null_mut();
            let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            assert!(!bmp.is_null());
            let old = SelectObject(dc, bmp);
            SetBkMode(dc, TRANSPARENT as i32);
            let mut g = null_mut();
            GdipCreateFromHDC(dc, &mut g);
            GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
            let s = w as f32 / 1280.;
            GdipScaleWorldTransform(g, s, h as f32 / units as f32, MatrixOrderPrepend);
            Self {
                dc,
                g,
                bmp,
                old,
                units,
                bits: bits.cast(),
                w,
                h,
                s,
                fonts: vec![],
                hits: vec![],
                cursor: (-1, -1),
                focus: usize::MAX,
                press: false,
                reveal: 1.,
            }
        }
    }
    pub fn pixels(&self) -> &[u8] {
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts(self.bits, (self.w * self.h * 4) as usize)
        }
    }
    pub fn clear(&mut self) {
        self.hits.clear();
        unsafe {
            GdipGraphicsClear(self.g, BG | 0xff000000);
        }
    }
    fn path(&self, x: i32, y: i32, w: i32, h: i32, r: i32) -> *mut GpPath {
        unsafe {
            let mut p = null_mut();
            GdipCreatePath(FillModeAlternate, &mut p);
            let d = (2 * r).min(w).min(h);
            if d <= 1 {
                GdipAddPathRectangleI(p, x, y, w, h);
            } else {
                for (i, j, a) in [
                    (x, y, 180.),
                    (x + w - d, y, 270.),
                    (x + w - d, y + h - d, 0.),
                    (x, y + h - d, 90.),
                ] {
                    GdipAddPathArcI(p, i, j, d, d, a, 90.);
                }
                GdipClosePathFigure(p);
            }
            p
        }
    }
    pub fn rect(&self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        unsafe {
            let p = self.path(x, y, w, h, r);
            let mut brush = null_mut();
            GdipCreateSolidFill(c | 0xff000000, &mut brush);
            GdipFillPath(self.g, brush.cast(), p);
            GdipDeleteBrush(brush.cast());
            GdipDeletePath(p);
        }
    }
    pub fn dot(&self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        unsafe {
            let mut b = null_mut();
            GdipCreateSolidFill(c | 0xff000000, &mut b);
            GdipFillEllipseI(self.g, b.cast(), x - w / 2, y - h / 2, w, h);
            GdipDeleteBrush(b.cast());
        }
    }
    pub fn line(&self, x: i32, y: i32, u: i32, v: i32, n: f32, c: u32) {
        unsafe {
            let mut p = null_mut();
            GdipCreatePen1(c | 0xff000000, n, UnitWorld, &mut p);
            GdipDrawLineI(self.g, p, x, y, u, v);
            GdipDeletePen(p);
        }
    }
    pub fn hero(&self, art: &Art, x: i32, y: i32, w: i32, h: i32, r: i32) {
        unsafe {
            let p = self.path(x, y, w, h, r);
            GdipSetClipPath(self.g, p, CombineModeReplace);
            GdipDrawImageRectRectI(
                self.g,
                art.img,
                x,
                y,
                w,
                h,
                0,
                0,
                1536,
                1024,
                UnitPixel,
                null_mut(),
                0,
                null_mut(),
            );
            GdipResetClip(self.g);
            GdipDeletePath(p);
        }
    }
    pub fn card(&self, x: i32, y: i32, w: i32, h: i32) {
        self.rect(x, y, w, h, 18, 0x2b2e2f);
        self.rect(x + 1, y + 1, w - 2, h - 2, 17, PANEL)
    }
    pub fn bar(&self, x: i32, y: i32, w: i32, p: f32, c: u32) {
        self.rect(x, y, w, 7, 4, EDGE);
        self.rect(
            x,
            y,
            (w as f32 * p.clamp(0., 1.) * ease(self.reveal)) as i32,
            7,
            4,
            c,
        )
    }
    fn text(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        txt: &str,
        sz: i32,
        c: u32,
        weight: i32,
        flags: u32,
    ) -> i32 {
        let mut v = wide(txt);
        let s = self.s;
        let sy = self.h as f32 / self.units as f32;
        let mut rc = RECT {
            left: (x as f32 * s).round() as i32,
            top: (y as f32 * sy).round() as i32,
            right: ((x + w) as f32 * s).round() as i32,
            bottom: ((y + h) as f32 * sy).round() as i32,
        };
        unsafe {
            let f = if let Some(a) = self.fonts.iter().find(|a| a.0 == sz && a.1 == weight) {
                a.2
            } else {
                let name = match weight {
                    900 => "Segoe MDL2 Assets",
                    600 => "Segoe UI Semibold",
                    _ => "Segoe UI",
                };
                let f = CreateFontW(
                    -((sz as f32 * s).round() as i32),
                    0,
                    0,
                    0,
                    if weight == 900 { 400 } else { weight },
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as u32,
                    0,
                    0,
                    CLEARTYPE_QUALITY as u32,
                    0,
                    wide(name).as_ptr(),
                );
                self.fonts.push((sz, weight, f));
                f
            };
            let old = SelectObject(self.dc, f);
            SetTextColor(self.dc, (c & 0xff00) | ((c & 255) << 16) | (c >> 16));
            let ht = DrawTextW(self.dc, v.as_mut_ptr(), -1, &mut rc, flags | DT_NOPREFIX);
            SelectObject(self.dc, old);
            (ht as f32 / sy).ceil() as i32
        }
    }
    pub fn t(&mut self, x: i32, y: i32, w: i32, txt: impl AsRef<str>, sz: i32, c: u32, b: bool) {
        self.text(
            x,
            y,
            w,
            sz + 10,
            txt.as_ref(),
            sz,
            c,
            if b { 700 } else { 400 },
            DT_SINGLELINE | DT_END_ELLIPSIS,
        );
    }
    pub fn para(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        txt: impl AsRef<str>,
        sz: i32,
        c: u32,
    ) -> i32 {
        self.text(
            x,
            y,
            w,
            h,
            txt.as_ref(),
            sz,
            c,
            400,
            DT_WORDBREAK | DT_END_ELLIPSIS,
        )
    }
    pub fn center(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        txt: impl AsRef<str>,
        sz: i32,
        c: u32,
    ) {
        self.text(
            x,
            y,
            w,
            h,
            txt.as_ref(),
            sz,
            c,
            600,
            DT_SINGLELINE | DT_CENTER | DT_VCENTER | DT_END_ELLIPSIS,
        );
    }
    pub fn icon(&mut self, x: i32, y: i32, code: char, sz: i32, c: u32) {
        self.text(
            x,
            y,
            sz + 12,
            sz + 12,
            &code.to_string(),
            sz,
            c,
            900,
            DT_SINGLELINE | DT_CENTER | DT_VCENTER,
        );
    }
    pub fn hit(&mut self, x: i32, y: i32, w: i32, h: i32, a: Act) -> bool {
        let k = Hit { x, y, w, h, a };
        let b = k.has(self.cursor) || self.hits.len() == self.focus;
        self.hits.push(k);
        b
    }
    pub fn btn(&mut self, x: i32, y: i32, w: i32, h: i32, label: impl AsRef<str>, a: Act, c: u32) {
        let over = self.hit(x, y, w, h, a);
        let bg = if over {
            mix(
                c,
                if self.press { BG } else { FG },
                if self.press { 0.24 } else { 0.13 },
            )
        } else {
            c
        };
        self.rect(x, y, w, h, 10, bg);
        let ink = if c == SUB || c == BG || c == SIDE || c == PANEL {
            FG
        } else {
            INK
        };
        self.center(x + 4, y, w - 8, h, label, if h < 37 { 15 } else { 17 }, ink);
    }
    pub fn select(&mut self, x: i32, y: i32, w: i32, name: impl AsRef<str>, key: &'static str) {
        self.rect(x, y, w, 42, 11, SUB);
        self.btn(x, y, 36, 42, "‹", (key, -1), SUB);
        self.center(x + 35, y, w - 70, 42, name, 16, FG);
        self.btn(x + w - 36, y, 36, 42, "›", (key, 1), SUB);
    }
    pub fn finish(&self) {
        if let Some(k) = self.hits.get(self.focus) {
            self.line(
                k.x + 4,
                k.y + k.h + 2,
                k.x + k.w - 4,
                k.y + k.h + 2,
                2.,
                ICE,
            )
        }
    }
}
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            GdipDeleteGraphics(self.g);
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            for f in &self.fonts {
                DeleteObject(f.2);
            }
            DeleteDC(self.dc);
        }
    }
}
