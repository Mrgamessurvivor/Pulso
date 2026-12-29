use std::ptr::null_mut;
use windows_sys::Win32::{
    Foundation::RECT,
    Graphics::{Gdi::*, GdiPlus::*},
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Shell::SHCreateMemStream,
        WindowsAndMessaging::{DestroyIcon, DrawIconEx, LoadImageW, DI_NORMAL, HICON, IMAGE_ICON},
    },
};
pub type Act = (&'static str, i32);
pub const BG: u32 = 0x10121c;
pub const SIDE: u32 = 0x1b1f2c;
pub const PANEL: u32 = 0x202533;
pub const SUB: u32 = 0x333949;
pub const EDGE: u32 = 0x404657;
pub const FG: u32 = 0xf6f8fc;
pub const DIM: u32 = 0xbbc3d4;
pub const GREEN: u32 = 0xc3f977;
pub const LILAC: u32 = 0xc9b9fd;
pub const ICE: u32 = 0x9edcf5;
pub const SUN: u32 = 0xffbf89;
pub const RED: u32 = 0xff9888;
pub const INK: u32 = 0x151915;
pub const PAPER: u32 = 0xf6f5ed;
// Theme lookup happens before blending so hover, disabled and selected states
// always use the same endpoints as a fully repainted window.
thread_local! { static LIGHT: std::cell::Cell<bool> = const {std::cell::Cell::new(false)}; }
pub fn appearance(light: bool) {
    LIGHT.set(light);
}
fn color(c: u32) -> u32 {
    let light = LIGHT.get();
    let pair = match c {
        BG => (0xf5f5f7, 0x1e1e1e),
        SIDE => (0xfbfbfd, 0x242426),
        PANEL => (0xffffff, 0x2c2c2e),
        SUB => (0xececf1, 0x3a3a3c),
        EDGE => (0xdadade, 0x49494c),
        FG | 0xd8e9e6 => (0x1d1d1f, 0xf5f5f7),
        DIM | 0xc3cada => (0x55555d, 0xbcbcc3),
        GREEN => (0x0064c6, 0x72baff),
        LILAC => (0x6e40b8, 0xc7abff),
        ICE => (0x006f79, 0x68e2e0),
        SUN => (0x994600, 0xffb16b),
        RED => (0xb82526, 0xff8984),
        0x263322 | 0x1b3036 | 0x243940 | 0x303838 | 0x202326 | 0x474a4d => (0xe0edff, 0x263647),
        0x57716c => (0xb1c8e5, 0x48617e),
        _ => return c,
    };
    if light {
        pair.0
    } else {
        pair.1
    }
}
pub fn inverse() -> u32 {
    if LIGHT.get() {
        0xffffff
    } else {
        INK
    }
}
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let (a, b) = (color(a), color(b));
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
#[cfg(feature = "preview")]
pub const RELEASE: &str = "https://github.com/Mrgamessurvivor/Pulso/releases";
#[cfg(not(feature = "preview"))]
pub const RELEASE: &str = concat!(
    "https://github.com/Mrgamessurvivor/Pulso/releases/tag/v",
    env!("CARGO_PKG_VERSION")
);
pub struct Canvas {
    pub frames: std::collections::VecDeque<u32>,
    // One crop per theme. Never cache text or controls from the current lesson.
    covers: [Option<Box<Canvas>>; 2],
    pub motion: crate::paint::Motion,
    pub layout: crate::paint::Layout,
    pub dc: HDC,
    g: *mut GpGraphics,
    bmp: HBITMAP,
    logo: HICON,
    old: HGDIOBJ,
    bits: *mut u8,
    pub w: i32,
    pub h: i32,
    s: f32,
    sy: f32,
    ox: f32,
    oy: f32,
    local: bool,
    fonts: Vec<(i32, i32, HFONT)>,
    pub hits: Vec<Hit>,
    pub labels: Vec<String>,
    pub spoken: String,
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
            let layout = crate::paint::Layout::new(w, h);
            // Use the same icon as the Windows shell, once per surface, even on hover.
            let size = (28. * layout.chrome()).round() as i32;
            let logo = LoadImageW(
                GetModuleHandleW(std::ptr::null()),
                1usize as *const u16,
                IMAGE_ICON,
                size,
                size,
                0,
            );
            GdipScaleWorldTransform(g, s, h as f32 / units as f32, MatrixOrderPrepend);
            Self {
                dc,
                g,
                bmp,
                old,
                layout,
                logo,
                bits: bits.cast(),
                w,
                h,
                s,
                sy: h as f32 / units as f32,
                ox: 0.,
                oy: 0.,
                local: false,
                fonts: vec![],
                hits: vec![],
                labels: vec![],
                frames: Default::default(),
                covers: Default::default(),
                motion: Default::default(),
                spoken: String::new(),
                cursor: (-1, -1),
                focus: usize::MAX,
                press: false,
                reveal: 1.,
            }
        }
    }
    pub fn lesson(&mut self) {
        let layout = self.layout;
        self.transform(
            layout.sx(),
            layout.sy(),
            layout.origin(),
            layout.header as f32 - 80. * layout.sy(),
        );
    }
    // Anchor compact controls in the same coordinate system as each lesson.
    // Local hits are mapped back to logical coordinates, as for musical diagrams.
    pub fn chrome(&mut self, x: i32, y: i32, draw: impl FnOnce(&mut Self)) {
        let (sx, sy, ox, oy, local) = (self.s, self.sy, self.ox, self.oy, self.local);
        let l = self.layout;
        self.transform(l.chrome(), l.chrome(), l.x(x) as f32, l.y(y) as f32);
        self.local = true;
        draw(self);
        self.local = local;
        self.transform(sx, sy, ox, oy);
    }
    pub(crate) fn transform(&mut self, s: f32, sy: f32, ox: f32, oy: f32) {
        self.s = s;
        self.sy = sy;
        self.ox = ox;
        self.oy = oy;
        unsafe {
            GdipResetWorldTransform(self.g);
            GdipScaleWorldTransform(self.g, s, sy, MatrixOrderAppend);
            GdipTranslateWorldTransform(self.g, ox, oy, MatrixOrderAppend);
        }
    }
    /// Fit a musical symbol or diagram around its anchor without stretching it.
    pub fn fit(&mut self, x: i32, y: i32, render: impl FnOnce(&mut Self)) {
        let (sx, sy, ox, oy, local) = (self.s, self.sy, self.ox, self.oy, self.local);
        let u = sx.min(sy);
        self.transform(u, u, ox + x as f32 * (sx - u), oy + y as f32 * (sy - u));
        self.local = true;
        render(self);
        self.local = local;
        self.transform(sx, sy, ox, oy);
    }
    /// Maintain line spacing, clef and note positions as a unit on tall windows.
    pub fn notation(&mut self, x: i32, y: i32, w: i32, h: i32, draw: impl FnOnce(&mut Self)) {
        if self.sy > self.s {
            self.rect(x, y, w, h, 14, PAPER);
            self.fit(x + w / 2, y + h / 2, draw);
        } else {
            draw(self);
        }
    }
    pub fn zoom_notation(&mut self, x: i32, y: i32, zoom: f32, draw: impl FnOnce(&mut Self)) {
        let (sx, sy, ox, oy, local) = (self.s, self.sy, self.ox, self.oy, self.local);
        self.transform(sx * zoom, sy * zoom, ox + sx * x as f32, oy + sy * y as f32);
        self.local = true;
        draw(self);
        self.local = local;
        self.transform(sx, sy, ox, oy)
    }
    pub fn portrait(&self) -> bool {
        self.w * 5 < self.h * 6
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
            GdipGraphicsClear(self.g, color(BG) | 0xff000000);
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
                let diameter = (d as f32 * self.s.min(self.sy))
                    .min(w as f32 * self.s)
                    .min(h as f32 * self.sy);
                let dx = (diameter / self.s).round() as i32;
                let dy = (diameter / self.sy).round() as i32;
                for (i, j, a) in [
                    (x, y, 180.),
                    (x + w - dx, y, 270.),
                    (x + w - dx, y + h - dy, 0.),
                    (x, y + h - dy, 90.),
                ] {
                    GdipAddPathArcI(p, i, j, dx.max(1), dy.max(1), a, 90.);
                }
                GdipClosePathFigure(p);
            }
            p
        }
    }
    pub fn rect(&self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32) {
        self.overlay([x, y, w, h], r, c | 0xff000000);
    }
    fn overlay(&self, [x, y, w, h]: [i32; 4], r: i32, c: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        unsafe {
            let p = self.path(x, y, w, h, r);
            let mut brush = null_mut();
            GdipCreateSolidFill((c & 0xff000000) | color(c & 0xffffff), &mut brush);
            GdipFillPath(self.g, brush.cast(), p);
            GdipDeleteBrush(brush.cast());
            GdipDeletePath(p);
        }
    }
    // GDI+ gradients use ARGB. Keep solid RGB drawing (including export) separate.
    fn gradient(
        &self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        r: i32,
        colors: &[u32],
        stops: &[f32],
        horizontal: bool,
    ) {
        if w < 1 || h < 1 || colors.len() != stops.len() || colors.len() < 2 {
            return;
        }
        unsafe {
            let start = Point { X: x, Y: y };
            let end = Point {
                X: if horizontal { x + w } else { x },
                Y: if horizontal { y } else { y + h },
            };
            let mut brush = null_mut();
            if GdipCreateLineBrushI(
                &start,
                &end,
                colors[0],
                colors[colors.len() - 1],
                WrapModeTileFlipXY,
                &mut brush,
            ) != 0
            {
                return;
            }
            if stops.len() > 2 {
                GdipSetLinePresetBlend(brush, colors.as_ptr(), stops.as_ptr(), stops.len() as i32);
            }
            let p = self.path(x, y, w, h, r);
            GdipFillPath(self.g, brush.cast(), p);
            GdipDeletePath(p);
            GdipDeleteBrush(brush.cast());
        }
    }
    pub fn backdrop(&self) {
        self.rect(221, 0, 1060, SCREEN_H, 0, BG);
    }
    pub fn sidebar(&self, height: i32) {
        self.rect(0, 0, 194, height, 0, SIDE);
        self.rect(193, 0, 1, height, 0, EDGE);
    }
    pub fn glass(&self, x: i32, y: i32, w: i32, h: i32, r: i32, tint: u32) {
        self.rect(x, y, w, h, r, EDGE);
        self.rect(x + 1, y + 1, w - 2, h - 2, r - 1, tint);
    }
    pub fn control(&self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        // One flat surface for a primary action or a grouped selector.
        self.rect(x, y, w, h, if h >= 42 { 11 } else { 9 }, c);
    }
    pub fn arc(&self, x: i32, y: i32, r: i32, width: f32, start: f32, angle: f32, color: u32) {
        if angle <= 0. {
            return;
        }
        unsafe {
            let mut pen = null_mut();
            if GdipCreatePen1(0xff000000 | self::color(color), width, UnitWorld, &mut pen) != 0 {
                return;
            }
            GdipDrawArcI(self.g, pen, x - r, y - r, r * 2, r * 2, start, angle);
            GdipDeletePen(pen);
        }
    }
    pub fn dot(&self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        unsafe {
            let mut b = null_mut();
            GdipCreateSolidFill(color(c) | 0xff000000, &mut b);
            if w == h && !self.local {
                let size = w as f32 * self.s.min(self.sy);
                let rx = size / self.s;
                let ry = size / self.sy;
                GdipFillEllipse(
                    self.g,
                    b.cast(),
                    x as f32 - rx / 2.,
                    y as f32 - ry / 2.,
                    rx,
                    ry,
                );
            } else {
                GdipFillEllipseI(self.g, b.cast(), x - w / 2, y - h / 2, w, h);
            }
            GdipDeleteBrush(b.cast());
        }
    }
    pub fn line(&self, x: i32, y: i32, u: i32, v: i32, n: f32, c: u32) {
        unsafe {
            let mut p = null_mut();
            GdipCreatePen1(color(c) | 0xff000000, n, UnitWorld, &mut p);
            GdipDrawLineI(self.g, p, x, y, u, v);
            GdipDeletePen(p);
        }
    }
    pub fn logo(&self, x: i32, y: i32) {
        if !self.logo.is_null() {
            unsafe {
                DrawIconEx(
                    self.dc,
                    (self.ox + x as f32 * self.s).round() as i32,
                    (self.oy + y as f32 * self.sy).round() as i32,
                    self.logo,
                    0,
                    0,
                    0,
                    null_mut(),
                    DI_NORMAL,
                );
            }
        }
    }
    pub fn window_icon(&self, x: i32, y: i32, size: i32) {
        unsafe {
            let ico = LoadImageW(
                GetModuleHandleW(std::ptr::null()),
                1usize as *const u16,
                IMAGE_ICON,
                size,
                size,
                0,
            );
            if !ico.is_null() {
                DrawIconEx(self.dc, x, y, ico, size, size, 0, null_mut(), DI_NORMAL);
                DestroyIcon(ico);
            }
        }
    }
    pub fn hero(&mut self, art: &Art) {
        // The native canvas is replaced on resize or a DPI change. Cache the
        // clipped artwork at its exact pixel scale, including antialiased edges.
        let l = self.layout;
        let x = (l.x(257) - 2).max(0);
        let y = (l.y(107) - 2).max(0);
        let w = (l.x(1242) + 3).min(self.w) - x;
        let h = (l.y(409) + 3).min(self.h) - y;
        if w < 1 || h < 1 || i64::from(w) * i64::from(h) > 4_000_000 {
            self.paint_cover(art);
            return;
        }
        let i = LIGHT.get() as usize;
        if let Some(saved) = &self.covers[i] {
            if unsafe { BitBlt(self.dc, x, y, w, h, saved.dc, 0, 0, SRCCOPY) } != 0 {
                return;
            }
        }
        self.paint_cover(art);
        let saved = Box::new(Self::screen(w, h));
        if unsafe { BitBlt(saved.dc, 0, 0, w, h, self.dc, x, y, SRCCOPY) } != 0 {
            self.covers[i] = Some(saved)
        }
    }
    fn paint_cover(&self, art: &Art) {
        let (x, y, w, h, r) = (257, 107, 985, 302, 24);
        let light = LIGHT.get();
        let paper = if light { 0xd2e6fe } else { 0x223c5b };
        let image_tint = if light {
            [0.82, 0.90, 1.00]
        } else {
            [0.56, 0.74, 0.95]
        };

        unsafe {
            let p = self.path(x, y, w, h, r);
            GdipSetClipPath(self.g, p, CombineModeReplace);
            self.rect(x - 1, y - 1, w + 2, h + 2, 0, paper);
            // Anchor the illustration at the right, leaving space for the text.
            let image_w = ((h as f32 * self.sy * 1.5 / self.s).round() as i32).clamp(1, 688);
            let image_h = ((image_w as f32 * self.s / (1.5 * self.sy)).round() as i32).clamp(1, h);
            let image_x = x + w - image_w;
            let mut attrs = null_mut();
            let [r0, g0, b0] = image_tint;
            let matrix = ColorMatrix {
                m: [
                    0.25 * r0,
                    0.25 * g0,
                    0.25 * b0,
                    0.,
                    0.,
                    0.83 * r0,
                    0.83 * g0,
                    0.83 * b0,
                    0.,
                    0.,
                    0.08 * r0,
                    0.08 * g0,
                    0.08 * b0,
                    0.,
                    0.,
                    0.,
                    0.,
                    0.,
                    1.,
                    0.,
                    -0.04,
                    -0.04,
                    -0.04,
                    0.,
                    1.,
                ],
            };
            if GdipCreateImageAttributes(&mut attrs) == 0 {
                GdipSetImageAttributesColorMatrix(
                    attrs,
                    ColorAdjustTypeBitmap,
                    1,
                    &matrix,
                    null_mut(),
                    ColorMatrixFlagsDefault,
                );
            }
            GdipDrawImageRectRectI(
                self.g,
                art.img,
                image_x,
                y + h - image_h,
                image_w,
                image_h,
                0,
                0,
                1536,
                1024,
                UnitPixel,
                attrs,
                0,
                null_mut(),
            );
            if !attrs.is_null() {
                GdipDisposeImageAttributes(attrs);
            }
            // Fade the edge of the artwork into the lesson area at any aspect ratio.
            // One continuous fill avoids a seam between adjoining antialiased edges.
            let start = ((image_x - x) as f32 / w as f32).clamp(0.48, 0.65);
            let end = (1. - 0.59 * image_w as f32 / w as f32)
                .max(start + 0.11)
                .min(0.99);
            let span = end - start;
            self.gradient(
                x - 1,
                y - 1,
                w + 2,
                h + 2,
                0,
                &[0xff, 0xff, 0xff, 0xdd, 0x78, 0x15, 0, 0].map(|a| (a << 24) | paper),
                &[
                    0.,
                    0.36,
                    start,
                    start + span * 0.28,
                    start + span * 0.6,
                    start + span * 0.86,
                    end,
                    1.,
                ],
                true,
            );
            GdipResetClip(self.g);
            GdipDeletePath(p);
        }
    }
    pub fn card(&self, x: i32, y: i32, w: i32, h: i32) {
        self.glass(x, y, w, h, 18, PANEL)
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
        let sy = self.sy;
        let scale = if flags & DT_WORDBREAK != 0 && sy > s {
            (s * 1.14).min(sy)
        } else {
            s.min(sy * 1.04)
        };
        let flags = if sy > s * 1.18 && flags & DT_SINGLELINE != 0 {
            flags | DT_VCENTER
        } else {
            flags
        };
        let px = (sz as f32 * scale).round().max(1.) as i32;
        let mut rc = RECT {
            left: (self.ox + x as f32 * s).round() as i32,
            top: (self.oy + y as f32 * sy).round() as i32,
            right: (self.ox + (x + w) as f32 * s).round() as i32,
            bottom: (self.oy + (y + h) as f32 * sy).round() as i32,
        };
        unsafe {
            let f = if let Some(a) = self.fonts.iter().find(|a| a.0 == px && a.1 == weight) {
                a.2
            } else {
                let name = match weight {
                    900 => "Segoe MDL2 Assets",
                    600 => "Segoe UI Semibold",
                    _ => "Segoe UI",
                };
                let f = CreateFontW(
                    -px,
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
                self.fonts.push((px, weight, f));
                f
            };
            let old = SelectObject(self.dc, f);
            let c = color(c);
            SetTextColor(self.dc, (c & 0xff00) | ((c & 255) << 16) | (c >> 16));
            let ht = DrawTextW(self.dc, v.as_mut_ptr(), -1, &mut rc, flags | DT_NOPREFIX);
            SelectObject(self.dc, old);
            if flags & DT_CALCRECT != 0 {
                ((rc.right - rc.left) as f32 / s).ceil() as i32
            } else {
                (ht as f32 / sy).ceil() as i32
            }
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
    pub fn label(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        txt: &str,
        sz: i32,
        c: u32,
        weight: i32,
    ) {
        self.text(
            x,
            y,
            w,
            h,
            txt,
            sz,
            c,
            weight,
            DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
        );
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
        let k = if self.local {
            let layout = self.layout;
            let convert = |x: i32, y: i32| {
                layout.logical(
                    (self.ox + x as f32 * self.s).round() as i32,
                    (self.oy + y as f32 * self.sy).round() as i32,
                )
            };
            let (x0, y0) = convert(x, y);
            let (x1, y1) = convert(x + w, y + h);
            Hit {
                x: x0,
                y: y0,
                w: x1 - x0,
                h: y1 - y0,
                a,
            }
        } else {
            Hit { x, y, w, h, a }
        };
        let b = k.has(self.cursor) || self.hits.len() == self.focus;
        self.labels.truncate(self.hits.len());
        self.labels.push(String::new());
        self.hits.push(k);
        b
    }
    pub fn hover_level(&self, over: bool, hit: Hit) -> f32 {
        if self.press || self.focus != usize::MAX {
            return u8::from(over) as f32;
        }
        self.motion.hover_level(hit, over)
    }
    /// Secondary actions keep the full pointer target and an accessible name.
    /// Only the focused or hovered action needs its own surface.
    pub fn action(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        icon: char,
        label: &str,
        a: Act,
        tint: u32,
    ) {
        let over = self.hit(x, y, w, h, a);
        *self.labels.last_mut().unwrap() = label.into();
        let glow = self.hover_level(over, *self.hits.last().unwrap());
        if glow > 0. {
            let alpha = (255. * glow).round() as u32;
            self.overlay(
                [x, y, w, h],
                9,
                (alpha << 24) | if self.press { EDGE } else { SUB },
            );
        }
        let sz = if h < 37 { 14 } else { 15 };
        let ink = mix(tint, FG, glow);
        if icon == '\0' {
            self.center(x + 3, y, w - 6, h, label, sz, ink);
            return;
        }
        let len = self.text(0, 0, w, h, label, sz, ink, 600, DT_CALCRECT | DT_SINGLELINE);
        let left = x + ((w - len - 25) / 2).max(3);
        self.icon(left - 5, y + (h - 28) / 2, icon, 16, ink);
        self.label(
            left + 25,
            y,
            (x + w - left - 28).max(1),
            h,
            label,
            sz,
            ink,
            600,
        );
    }
    /// Compact state indicator, with a check as well as color.
    pub fn toggle(&mut self, x: i32, y: i32, w: i32, h: i32, txt: &str, a: Act, selected: bool) {
        if selected {
            self.rect(x, y, w, h, 9, mix(PANEL, GREEN, 0.11));
        }
        self.action(
            x,
            y,
            w,
            h,
            if selected { '\u{e73e}' } else { '\u{e739}' },
            txt,
            a,
            if selected { GREEN } else { DIM },
        );
        *self.labels.last_mut().unwrap() = format!(
            "{txt}, {}",
            if selected { "activado" } else { "desactivado" }
        );
    }
    pub fn btn(&mut self, x: i32, y: i32, w: i32, h: i32, label: impl AsRef<str>, a: Act, c: u32) {
        let over = self.hit(x, y, w, h, a);
        let checked = matches!(a.0, "click" | "repeat" | "tabs" | "mask") && c != SUB;
        let label = if checked {
            format!("✓ {}", label.as_ref())
        } else {
            label.as_ref().to_owned()
        };
        *self.labels.last_mut().unwrap() = match label.as_str() {
            "‹" => "Anterior".into(),
            "›" => "Siguiente".into(),
            "+" => "Aumentar".into(),
            "−" | "-" => "Disminuir".into(),
            s => s.into(),
        };
        let glow = self.hover_level(over, *self.hits.last().unwrap());
        let bg = if glow > 0. {
            mix(
                c,
                if self.press { BG } else { FG },
                if self.press { 0.24 } else { 0.13 * glow },
            )
        } else {
            c
        };
        // Small stepper arrows share the background of the segmented control.
        let arrow = w <= 36 && matches!(label.as_str(), "‹" | "›");
        if !arrow || c != SUB || glow > 0. {
            self.control(x, y, w, h, bg);
        }
        let ink = if c == SUB || c == BG || c == SIDE || c == PANEL {
            FG
        } else {
            inverse()
        };
        self.center(x + 4, y, w - 8, h, label, if h < 37 { 14 } else { 16 }, ink);
    }
    pub fn select(&mut self, x: i32, y: i32, w: i32, name: impl AsRef<str>, key: &'static str) {
        self.rect(x, y, w, 42, 9, mix(PANEL, SUB, 0.33));
        self.stepper(x, y, w, name, key);
    }
    pub fn stepper(&mut self, x: i32, y: i32, w: i32, name: impl AsRef<str>, key: &'static str) {
        self.btn(x, y, 36, 42, "‹", (key, -1), SUB);
        *self.labels.last_mut().unwrap() = format!("Anterior. Actual {}", name.as_ref());
        self.center(x + 35, y, w - 70, 42, name.as_ref(), 16, FG);
        self.btn(x + w - 36, y, 36, 42, "›", (key, 1), SUB);
        *self.labels.last_mut().unwrap() = format!("Siguiente. Actual {}", name.as_ref());
    }
    pub fn finish(&mut self) {
        if let Some(k) = self.hits.get(self.focus).copied() {
            let l = self.layout;
            let p = |d: &mut Self| {
                let scale = l.chrome();
                let w = ((l.x(k.x + k.w) - l.x(k.x)) as f32 / scale).round() as i32;
                d.line(3, 2, w - 3, 2, 2., ICE);
            };
            self.chrome(k.x, k.y + k.h, p);
        }
    }
}
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            if !self.logo.is_null() {
                DestroyIcon(self.logo);
            }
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
