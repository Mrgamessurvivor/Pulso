//! A DPI-aware title bar in device pixels. Let Windows handle the resize
//! frame, drag, system menu, system commands and native Snap hit codes.
use super::*;
use std::{cell::Cell, collections::VecDeque, time::Duration};
use windows_sys::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};

const IDS: [u32; 3] = [HTMINBUTTON, HTMAXBUTTON, HTCLOSE];
#[derive(Copy, Clone, Default)]
pub struct Bar {
    width: i32,
    height: i32,
    dpi: u32,
    maximized: bool,
    pub buttons: [RECT; 3],
}
fn px(n: i32, dpi: u32) -> i32 {
    (n * dpi as i32 + 48) / 96
}
impl Bar {
    fn new(width: i32, height: i32, dpi: u32, maximized: bool, native: Option<[RECT; 3]>) -> Self {
        // WM_GETTITLEBARINFOEX can return legacy geometry before DWM has
        // composed a frame. Use the normal 46 DIP Windows slots in that case.
        let unit = px(46, dpi);
        let mut b = [RECT::default(); 3];
        let mut right = width;
        for i in (0..3).rev() {
            let w = unit + i32::from(i == 0 || (i == 2 && !maximized));
            b[i] = RECT {
                left: right - w,
                right,
                top: i32::from(!maximized),
                bottom: height,
            };
            right -= w;
        }
        if let Some(r) = native {
            let valid = r.iter().all(|z| {
                (px(35, dpi)..=px(62, dpi)).contains(&(z.right - z.left))
                    && z.top.abs() <= px(10, dpi)
                    && (z.bottom - height).abs() <= px(10, dpi)
            }) && (r[2].right - width).abs() <= px(10, dpi)
                && r[0].right == r[1].left
                && r[1].right == r[2].left;
            if valid {
                b = r;
                for z in &mut b {
                    z.top = if maximized { 0 } else { z.top.clamp(0, 1) };
                    z.bottom = height;
                }
                b[2].right = width;
            }
        }
        Self {
            width,
            height,
            dpi,
            maximized,
            buttons: b,
        }
    }
    fn hit(&self, x: i32, y: i32) -> Option<u32> {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            return None;
        }
        for (i, b) in self.buttons.iter().enumerate() {
            if x >= b.left && x < b.right && y >= b.top && y < b.bottom {
                return Some(IDS[i]);
            }
        }
        if !self.maximized && y < px(5, self.dpi) {
            return Some(if x < px(9, self.dpi) {
                HTTOPLEFT
            } else if x >= self.width - px(9, self.dpi) {
                HTTOPRIGHT
            } else {
                HTTOP
            });
        }
        Some(if x < px(32, self.dpi) {
            HTSYSMENU
        } else {
            HTCAPTION
        })
    }
    fn strip(self) -> RECT {
        RECT {
            right: self.width,
            bottom: self.height,
            ..Default::default()
        }
    }
}
#[derive(Default)]
struct Meter {
    enabled: bool,
    times: VecDeque<Instant>,
    fps: Option<f64>,
    idle: bool,
}
impl Meter {
    fn frame(&mut self, now: Instant) {
        if !self.enabled {
            return;
        }
        if self
            .times
            .back()
            .is_some_and(|t| now.duration_since(*t) > Duration::from_millis(250))
        {
            self.times.clear()
        }
        if self.times.is_empty() {
            self.fps = None;
        }
        self.idle = false;
        self.times.push_back(now);
        while self.times.len() > 2 && now.duration_since(self.times[0]) > Duration::from_millis(650)
        {
            self.times.pop_front();
        }
        if self.times.len() >= 4 {
            let sec = now.duration_since(self.times[0]).as_secs_f64();
            if sec > 0. {
                self.fps = Some((self.times.len() - 1) as f64 / sec)
            }
        }
    }
    fn rest(&mut self, now: Instant) -> bool {
        if self.enabled
            && !self.idle
            && self
                .times
                .back()
                .is_some_and(|t| now.duration_since(*t) > Duration::from_millis(250))
        {
            self.idle = true;
            self.times.clear();
            return true;
        }
        false
    }
    fn label(&self) -> String {
        match (self.fps, self.idle) {
            (Some(f), true) => format!("Última animación  {f:.0} FPS"),
            (Some(f), false) => format!("{f:.0} FPS"),
            _ => "FPS · en espera".into(),
        }
    }
}
#[derive(Default)]
struct Surface {
    image: Option<Canvas>,
    meter: Meter,
    key: Option<(usize, bool, u32, u32, bool, u32, String)>,
}
thread_local! {
    static OWNER:Cell<HWND>=const{Cell::new(null_mut())};
    static GEOM:Cell<Option<Bar>>=const{Cell::new(None)};
    static NATIVE_HEIGHT: Cell<i32>=const{Cell::new(0)};
    static HOT:Cell<u32>=const{Cell::new(0)};
    static DOWN:Cell<u32>=const{Cell::new(0)};
    static SURFACE:RefCell<Surface>=RefCell::new(Surface::default());
}
pub unsafe fn enable(h: HWND) {
    let mut contrast = HIGHCONTRASTW {
        cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    if SystemParametersInfoW(
        SPI_GETHIGHCONTRAST,
        contrast.cbSize,
        (&mut contrast as *mut HIGHCONTRASTW).cast(),
        0,
    ) != 0
        && contrast.dwFlags & HCF_HIGHCONTRASTON != 0
    {
        return;
    }
    OWNER.set(h);
    SetWindowPos(
        h,
        null_mut(),
        0,
        0,
        0,
        0,
        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER | SWP_FRAMECHANGED,
    );
}
pub unsafe fn geometry(h: HWND) -> Option<Bar> {
    if h.is_null() || OWNER.get() != h {
        return None;
    }
    if let Some(bar) = GEOM.get() {
        return Some(bar);
    }
    let dpi = GetDpiForWindow(h).max(96);
    let mut c = RECT::default();
    GetClientRect(h, &mut c);
    if c.right <= 0 || c.bottom <= 0 {
        return None;
    }
    let mut info = TITLEBARINFOEX {
        cbSize: std::mem::size_of::<TITLEBARINFOEX>() as u32,
        ..Default::default()
    };
    SendMessageW(h, WM_GETTITLEBARINFOEX, 0, &mut info as *mut _ as isize);
    let mut o = POINT::default();
    ClientToScreen(h, &mut o);
    let buttons = [2, 3, 5].map(|i| {
        let mut b = info.rgrect[i];
        OffsetRect(&mut b, -o.x, -o.y);
        b
    });
    let maximized = IsZoomed(h) != 0;
    let mut height = NATIVE_HEIGHT.get();
    if !(px(19, dpi)..=px(70, dpi)).contains(&height) {
        height =
            GetSystemMetricsForDpi(SM_CYCAPTION, dpi) + if maximized { 0 } else { border(dpi) };
    }
    let bar = Bar::new(c.right, height, dpi, maximized, Some(buttons));
    GEOM.set(Some(bar));
    Some(bar)
}
unsafe fn border(dpi: u32) -> i32 {
    GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi)
}
pub fn height(h: HWND) -> i32 {
    unsafe { geometry(h).map_or(0, |g| g.height) }
}
pub fn shift(h: HWND, mut r: RECT) -> RECT {
    let dy = height(h);
    r.top += dy;
    r.bottom += dy;
    r
}
unsafe fn invalidate(h: HWND) {
    if let Some(b) = geometry(h) {
        InvalidateRect(h, &b.strip(), 0);
    }
}
unsafe fn hover(h: HWND, button: u32) {
    if HOT.replace(button) != button {
        invalidate(h);
    }
}
pub unsafe fn command(h: HWND, code: u32) {
    let sc = match code {
        HTMINBUTTON => SC_MINIMIZE,
        HTMAXBUTTON if IsZoomed(h) != 0 => SC_RESTORE,
        HTMAXBUTTON => SC_MAXIMIZE,
        HTCLOSE => SC_CLOSE,
        _ => return,
    };
    // Defer dispatch until after the borrow of the application state. In
    // particular, SC_CLOSE must pass through the normal unsaved-takes prompt.
    PostMessageW(h, WM_SYSCOMMAND, sc as usize, 0);
}
fn release(down: u32, up: Option<u32>) -> Option<u32> {
    up.filter(|v| *v == down && IDS.contains(v))
}
pub unsafe fn message(h: HWND, m: u32, w: usize, l: isize) -> Option<isize> {
    if h != OWNER.get() || h.is_null() {
        return None;
    }
    let code = w as u32;
    match m {
        WM_NCCALCSIZE if l != 0 => {
            let p = l as *mut RECT;
            let top = (*p).top;
            DefWindowProcW(h, m, w, l);
            let zoom = IsZoomed(h) != 0;
            let client_top = (*p).top;
            (*p).top = top + if zoom { border(GetDpiForWindow(h)) } else { 0 };
            // A maximized window extends its resizing border past the screen.
            // Keep the original content origin and the visible button height.
            NATIVE_HEIGHT.set(client_top - (*p).top);
            // DWM includes the last visible border pixel in Close (restored).
            if !zoom {
                (*p).right += 1;
            }
            GEOM.set(None);
            return Some(0);
        }
        WM_SIZE | WM_DPICHANGED | WM_THEMECHANGED | WM_SETTINGCHANGE => {
            GEOM.set(None);
            HOT.set(0);
            SURFACE.with(|s| s.borrow_mut().key = None);
            InvalidateRect(h, null(), 0);
        }
        WM_NCHITTEST => {
            let mut pt = POINT {
                x: l as i16 as i32,
                y: (l >> 16) as i16 as i32,
            };
            ScreenToClient(h, &mut pt);
            if let Some(target) = geometry(h)?.hit(pt.x, pt.y) {
                return Some(target as isize);
            }
        }
        WM_NCMOUSEMOVE => {
            if IDS.contains(&code) {
                if HOT.get() == 0 {
                    let mut track = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE | TME_NONCLIENT,
                        hwndTrack: h,
                        dwHoverTime: 0,
                    };
                    TrackMouseEvent(&mut track);
                }
                hover(h, code);
                return Some(0);
            }
            hover(h, 0);
        }
        WM_NCMOUSELEAVE => hover(h, 0),
        WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if IDS.contains(&code) => {
            SetCapture(h);
            DOWN.set(code);
            hover(h, code);
            invalidate(h);
            return Some(0);
        }
        WM_MOUSEMOVE | WM_LBUTTONUP if DOWN.get() != 0 => {
            let target = geometry(h).and_then(|b| b.hit(l as i16 as i32, (l >> 16) as i16 as i32));
            let action = release(DOWN.get(), target);
            hover(h, action.unwrap_or(0));
            if m == WM_LBUTTONUP {
                DOWN.set(0);
                ReleaseCapture();
                hover(h, 0);
                invalidate(h);
                if let Some(code) = action {
                    command(h, code);
                }
            }
            return Some(0);
        }
        WM_CAPTURECHANGED | WM_CANCELMODE | WM_KILLFOCUS if DOWN.get() != 0 => {
            DOWN.set(0);
            HOT.set(0);
            invalidate(h);
            if GetCapture() == h {
                ReleaseCapture();
            }
        }
        WM_KEYDOWN if w == VK_ESCAPE as usize && DOWN.get() != 0 => {
            DOWN.set(0);
            HOT.set(0);
            ReleaseCapture();
            invalidate(h);
            return Some(0);
        }
        WM_KEYDOWN if w == VK_F8 as usize => {
            if l & (1 << 30) == 0 {
                SURFACE.with(|s| {
                    let mut s = s.borrow_mut();
                    s.meter = Meter {
                        enabled: !s.meter.enabled,
                        ..Default::default()
                    };
                });
                invalidate(h)
            }
            return Some(0);
        }
        WM_TIMER => {
            if SURFACE.with(|s| s.borrow_mut().meter.rest(Instant::now())) {
                invalidate(h)
            }
        }
        WM_DESTROY => {
            OWNER.set(null_mut());
            GEOM.set(None);
            SURFACE.with(|s| s.replace(Surface::default()));
        }
        _ => (),
    }
    None
}
pub unsafe fn frame(h: HWND) {
    if OWNER.get() != h {
        return;
    }
    if SURFACE.with(|s| {
        let mut s = s.borrow_mut();
        s.meter.frame(Instant::now());
        s.meter.enabled
    }) {
        invalidate(h)
    }
}
fn draw(d: &mut Canvas, g: Bar, page: usize, dark: bool, hot: u32, down: u32, stats: &str) {
    d.transform(1., 1., 0., 0.);
    let unit = |n| px(n, g.dpi);
    let h = g.height;
    let base = if dark { 0x141416 } else { 0xfafafa };
    let ink = if dark { 0xe9e9eb } else { 0x28282a };
    d.rect(0, 0, g.width, h, 0, base);
    d.rect(
        0,
        h - 1,
        g.width,
        1,
        0,
        if dark { 0x303032 } else { 0xdcdcdf },
    );
    let size = unit(16);
    d.window_icon(unit(9), (h - size) / 2, size);
    let end = g.buttons[0].left;
    d.label(
        unit(33),
        0,
        (end - unit(45)).max(1) / 2,
        h,
        &format!("Pulso  ·  {}", app::PAGES.get(page).unwrap_or(&"Estudio")),
        unit(12),
        ink,
        500,
    );
    if !stats.is_empty() {
        let w = unit(186).min((end - unit(45)) / 2);
        d.center(end - w, 0, w, h, stats, unit(12), ink);
    }
    let colors = [0xffbd2e, 0x28c840, 0xff5f57];
    for (i, b) in g.buttons.iter().enumerate() {
        let x = (b.left + b.right) / 2;
        let y = (b.top + b.bottom) / 2;
        let over = hot == IDS[i];
        let pressed = over && down == hot;
        let diameter = unit(if pressed { 12 } else { 14 });
        let icon = 0x282017;
        if !dark {
            d.dot(
                x,
                y,
                diameter + 2,
                diameter + 2,
                [0xd69a1b, 0x219d36, 0xdf4b46][i],
            );
        }
        d.dot(x, y, diameter, diameter, colors[i]);
        if over {
            let r = unit(3);
            let pen = 1.4 * g.dpi as f32 / 96.;
            let line = |a, b, c, e| d.line(x + a, y + b, x + c, y + e, pen, icon);
            match i {
                0 => line(-r, 0, r, 0),
                1 if g.maximized => {
                    line(-r, -r + 1, r - 1, -r + 1);
                    line(-r, -r + 1, -r, r);
                    line(-r, r, r - 1, r);
                    line(r - 1, r, r - 1, -r + 1);
                    line(-r + 1, -r, r, -r);
                    line(r, -r, r, r - 1);
                }
                1 => {
                    line(-r, 0, r, 0);
                    line(0, -r, 0, r);
                }
                _ => {
                    line(-r, -r, r, r);
                    line(-r, r, r, -r);
                }
            }
        }
    }
}
pub unsafe fn paint(h: HWND, dc: HDC, page: usize, dark: bool) {
    let Some(g) = geometry(h) else { return };
    SURFACE.with(|s| {
        let mut s = s.borrow_mut();
        let stats = if s.meter.enabled {
            s.meter.label()
        } else {
            String::new()
        };
        let key = (page, dark, HOT.get(), DOWN.get(), g.maximized, g.dpi, stats);
        if s.image
            .as_ref()
            .is_none_or(|v| v.w != g.width || v.h != g.height)
        {
            s.image = Some(Canvas::screen(g.width, g.height));
            s.key = None;
        }
        if s.key.as_ref() != Some(&key) {
            draw(
                s.image.as_mut().unwrap(),
                g,
                page,
                dark,
                key.2,
                key.3,
                &key.6,
            );
            s.key = Some(key);
        }
        paint::present(dc, s.image.as_ref().unwrap().dc, g.strip());
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_button_rectangles_are_full_targets() {
        for dpi in [96, 120, 144, 168, 192, 240] {
            for zoom in [false, true] {
                let w = px(1280, dpi);
                let bar = Bar::new(w, px(if zoom { 23 } else { 31 }, dpi), dpi, zoom, None);
                for (i, b) in bar.buttons.iter().enumerate() {
                    assert!(b.right - b.left >= px(46, dpi));
                    for x in b.left..b.right {
                        for y in b.top..b.bottom {
                            assert_eq!(bar.hit(x, y), Some(IDS[i]));
                        }
                    }
                    assert_eq!(bar.hit(b.right, b.top), IDS.get(i + 1).copied());
                    assert_eq!(bar.hit(b.left, b.bottom), None);
                }
                assert_eq!(
                    bar.hit(w - 1, 0),
                    Some(if zoom { HTCLOSE } else { HTTOPRIGHT })
                );
                assert_eq!(
                    bar.hit(w / 2, 0),
                    Some(if zoom { HTCAPTION } else { HTTOP })
                );
                assert_eq!(bar.hit(w / 2, bar.height - 1), Some(HTCAPTION));
                assert_eq!(bar.hit(2, bar.height / 2), Some(HTSYSMENU));
                assert_eq!(bar.hit(-1, 4), None);
            }
        }
    }
    #[test]
    fn native_slots_override_estimates_and_release_must_match() {
        let bar = Bar::new(
            1000,
            31,
            96,
            false,
            Some(
                [(850, 902), (902, 950), (950, 1000)].map(|(left, right)| RECT {
                    left,
                    right,
                    top: 1,
                    bottom: 31,
                }),
            ),
        );
        assert_eq!(bar.hit(850, 5), Some(HTMINBUTTON));
        assert_eq!(bar.hit(902, 5), Some(HTMAXBUTTON));
        assert_eq!(release(HTCLOSE, bar.hit(974, 15)), Some(HTCLOSE));
        assert_eq!(release(HTCLOSE, bar.hit(917, 15)), None);
        assert_eq!(release(HTCLOSE, bar.hit(974, 48)), None);
        assert_eq!(release(0, bar.hit(974, 15)), None);
    }
    #[test]
    fn meter_reports_real_intervals_without_counting_idle_time() {
        let mut m = Meter {
            enabled: true,
            ..Default::default()
        };
        let t = Instant::now();
        for i in 0..11 {
            m.frame(t + Duration::from_millis(20 * i));
        }
        assert_eq!(m.label(), "50 FPS");
        assert!(m.rest(t + Duration::from_secs(2)));
        assert!(m.label().contains("Última"));
        for i in 0..11 {
            m.frame(t + Duration::from_millis(3010 + 10 * i));
        }
        assert_eq!(m.label(), "100 FPS");
    }
    #[test]
    fn both_themes_draw_each_light_and_hover_symbol() {
        let _art = Art::new();
        for dark in [true, false] {
            for scale in [96, 144, 192] {
                let bar = Bar::new(1100, px(31, scale), scale, false, None);
                let mut d = Canvas::screen(bar.width, bar.height);
                for hot in [0, HTMINBUTTON, HTMAXBUTTON, HTCLOSE] {
                    draw(&mut d, bar, 0, dark, hot, 0, "60 FPS");
                    for (i, b) in bar.buttons.iter().enumerate() {
                        let k =
                            ((b.top + b.bottom) / 2 * d.w + (b.left + b.right) / 2) as usize * 4;
                        let pixel = &d.pixels()[k..k + 3];
                        let rgb = u32::from_le_bytes([pixel[0], pixel[1], pixel[2], 0]);
                        if hot == IDS[i] {
                            assert_ne!(rgb, [0xffbd2e, 0x28c840, 0xff5f57][i]);
                        } else {
                            assert_eq!(rgb, [0xffbd2e, 0x28c840, 0xff5f57][i]);
                        }
                    }
                }
            }
        }
    }
}
