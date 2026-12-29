#![windows_subsystem = "windows"]
#[cfg(test)]
mod acceptance;
mod accessible;
mod app;
mod audio;
mod automation;
mod caption;
mod clock;
mod coach;
mod data;
mod draw;
mod files;
mod finder;
mod game_ui;
mod games;
mod guide;
mod install;
mod learning;
mod monitor;
mod music;
mod paint;
mod practice;
mod studio;
mod takes;
mod trio;
mod ui;
mod update;
mod visual;
use app::App;
use draw::*;
use std::{
    cell::RefCell,
    ptr::{null, null_mut},
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    Media::MM_MIM_DATA,
    System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
    UI::{Controls::WM_MOUSELEAVE, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
struct State {
    app: App,
    c: Canvas,
    art: Art,
    down: Option<Act>,
    tracking: bool,
}
thread_local! {static STATE:RefCell<Option<State>>=const{RefCell::new(None)};}
impl State {
    fn target(&self, point: (i32, i32)) -> Option<Hit> {
        self.c.hits.iter().rev().find(|b| b.has(point)).copied()
    }
    fn hit(&self) -> Option<Act> {
        self.target(self.c.cursor).map(|b| b.a)
    }
    fn point(&self, x: i32, y: i32) -> (i32, i32) {
        self.c
            .layout
            .logical(x, y - caption::height(self.app.window))
    }
    fn track(&mut self, l: isize) {
        self.c.cursor = self.point(l as i16 as i32, (l >> 16) as i16 as i32)
    }
    fn hover_damage(&mut self, old: Option<Hit>) -> [Option<Hit>; 2] {
        let now = self.target(self.c.cursor);
        if now == old {
            return [None, None];
        }
        if let Some(prev) = self.app.menu {
            // The previous row may have been highlighted with the keyboard.
            if let Some(Hit {
                a: ("choose", v), ..
            }) = now
            {
                if v >= 0 && v as usize != prev {
                    self.app.menu = Some(v as usize);
                    let prior = self
                        .c
                        .hits
                        .iter()
                        .find(|b| b.a == ("choose", prev as i32))
                        .copied();
                    return [prior, now];
                }
            }
            return [None, None];
        }
        [old, now]
    }
    unsafe fn repaint_hover(&mut self, h: HWND, old: Option<Hit>) {
        let dirty = self.hover_damage(old);
        if self.can_blend() && !self.c.press {
            for (i, hit) in dirty.iter().enumerate() {
                if let Some(h) = hit {
                    if !matches!(
                        h.a.0,
                        "choose"
                            | "shield"
                            | "dismiss"
                            | "updates"
                            | "note"
                            | "score_note"
                            | "tap"
                            | "rail"
                    ) {
                        self.c.motion.hover(*h, i == 1);
                    }
                }
            }
        }
        for hit in dirty.into_iter().flatten() {
            if !matches!(hit.a, ("shield", _) | ("dismiss", -1)) {
                InvalidateRect(h, &caption::shift(h, paint::damage(self.c.layout, hit)), 0);
            }
        }
    }
    fn render_frame(&mut self, frame: RECT, dirty: RECT) {
        let begin = Instant::now();
        let width = frame.right - frame.left;
        let height = frame.bottom - frame.top;
        let dpi = if self.app.window.is_null() {
            self.c.layout.dpi
        } else {
            unsafe { GetDpiForWindow(self.app.window) }
        };
        if width != self.c.w || height != self.c.h || dpi != self.c.layout.dpi {
            let mut next = Canvas::screen(width, height);
            next.layout = paint::Layout::at_dpi(width, height, dpi);
            next.focus = self.c.focus;
            next.press = self.c.press;
            if self.tracking && !self.app.window.is_null() {
                unsafe {
                    let mut p = POINT::default();
                    if GetCursorPos(&mut p) != 0 && ScreenToClient(self.app.window, &mut p) != 0 {
                        next.cursor = next
                            .layout
                            .logical(p.x, p.y - caption::height(self.app.window));
                    }
                }
            }
            self.c = next;
        } else if self.app.large.is_none()
            && !self.c.motion.blending()
            && paint::nav_only(self.c.layout, dirty)
            && self.app.refresh_navigation(&mut self.c)
        {
            return;
        }
        if let Some(a) = self.app.focus_return.take() {
            self.app.render(&mut self.c, &self.art);
            self.c.focus = self
                .c
                .hits
                .iter()
                .position(|h| h.a == a)
                .unwrap_or(usize::MAX);
        }
        self.app.render(&mut self.c, &self.art);
        self.expanded();
        if self.can_blend() {
            self.c.motion.blend(self.c.dc)
        } else if self.c.motion.blending() {
            self.c.motion.stop();
        }
        self.c.frames.push_back(begin.elapsed().as_micros() as u32);
        if self.c.frames.len() > 180 {
            self.c.frames.pop_front();
        }
    }
    fn can_blend(&self) -> bool {
        let a = &self.app;
        !a.p["reduce"].yes()
            && a.large.is_none()
            && !a.update.busy
            && !a.update.panel
            && !a.update.notice
            && a.menu.is_none()
            && a.quiz.is_none()
            && a.game.is_none()
            && !a.live
            && a.mic.is_none()
            && a.coach.follow.is_none()
            && a.play.is_none()
    }
    fn act(&mut self, a: Act) {
        self.c.motion.stop();
        let transition = matches!(
            a.0,
            "go" | "theme"
                | "find"
                | "find_exit"
                | "find_open"
                | "find_top"
                | "continue"
                | "explore"
                | "extra"
                | "options"
                | "tools"
                | "stand"
                | "details"
                | "return_course"
                | "lesson"
                | "chapter"
                | "school"
                | "piece"
                | "block"
                | "guide"
                | "reason"
                | "route_page"
        ) && self.can_blend()
            && !self.c.hits.is_empty();
        let focus = self.c.hits.get(self.c.focus).map(|h| h.a);
        match a.0 {
            "expand" => {
                self.app.large = Some(0);
                self.c.focus = usize::MAX;
                self.c.hits.clear();
                return;
            }
            "more" => {
                if let Some(i) = self.app.large {
                    self.app.large = Some(i.saturating_add_signed(a.1 as isize));
                }
                self.c.hits.clear();
                return;
            }
            "collapse" => {
                self.app.large = None;
                self.app.focus_return = Some(("expand", 0));
                self.c.focus = usize::MAX;
                self.c.hits.clear();
                return;
            }
            _ => self.app.large = None,
        }
        if matches!(a.0, "dismiss" | "updates") && self.app.update.panel {
            self.app.focus_return = Some(("updates", 0));
        }
        if a.0 == "back" || a.0 == "stand" {
            if let Some(q) = &self.app.quiz {
                self.app.focus_return = Some(("begin", q.kind))
            } else if self.app.study.stand {
                self.app.focus_return = Some(("stand", 0))
            }
        }
        if focus == Some(a)
            && matches!(
                a.0,
                "click"
                    | "mask"
                    | "tabs"
                    | "step"
                    | "slot"
                    | "reading_range"
                    | "repeat"
                    | "lesson"
                    | "route_page"
                    | "tools"
                    | "coach_toggle"
                    | "tempo"
                    | "hint_once"
                    | "score_note"
                    | "details"
            )
        {
            self.app.focus_return = focus;
        }
        self.app.act(a);
        if transition && self.can_blend() {
            self.c.motion.start(self.c.dc, self.c.w, self.c.h);
        }
        if focus == Some(a) && matches!(a.0, "explore" | "extra") {
            self.app.focus_return = focus;
        }
        if a.0 == "options" {
            self.app.focus_return = if self.app.study.options {
                focus.filter(|v| v.0 == "options").map(|_| ("click", 0))
            } else {
                focus.map(|_| ("options", 0))
            };
        }
        self.c.focus = if a.0 == "choose" {
            self.c
                .hits
                .iter()
                .position(|h| h.a.0 == "menu")
                .unwrap_or(usize::MAX)
        } else {
            usize::MAX
        };
        self.c.hits.clear()
    }
    unsafe fn key(&mut self, code: u16) -> bool {
        if self.app.update.busy {
            return true;
        }
        if !self.app.update.panel && self.app.finder.open {
            let n = self.c.hits.len();
            match code {
                VK_ESCAPE => self.act(("find_exit", 0)),
                VK_PRIOR => self.act(("find_page", -1)),
                VK_NEXT => self.act(("find_page", 1)),
                VK_F6 => self.controls_menu(),
                VK_TAB if n > 0 => self.tab(GetKeyState(VK_SHIFT as i32) < 0),
                VK_RETURN if self.c.focus < n => self.act(self.c.hits[self.c.focus].a),
                VK_RETURN => self.act(("find_top", 0)),
                _ => (),
            }
            return true;
        }
        if code == 0x4b
            && GetKeyState(VK_CONTROL as i32) < 0
            && !self.app.update.panel
            && self.app.large.is_none()
        {
            self.act(("find", 0));
            return true;
        }
        if code == VK_ESCAPE && self.app.large.is_some() {
            self.act(("collapse", 0));
            return true;
        }
        if code == VK_F7 && !self.app.update.panel && self.app.menu.is_none() {
            self.act(if self.app.large.is_some() {
                ("collapse", 0)
            } else {
                ("expand", 0)
            });
            return true;
        }
        if code == VK_F6 && !self.app.window.is_null() {
            self.controls_menu();
            return true;
        }
        if self.app.update.notice {
            match code {
                VK_ESCAPE => {
                    self.act(("dismiss", 0));
                    return true;
                }
                VK_TAB => {
                    // Enter the prompt deliberately. Start on the safe choice.
                    self.app.update.notice = false;
                    self.app.update.panel = true;
                    self.c.focus = 4;
                    self.c.hits.clear();
                    return true;
                }
                _ => {}
            }
        }
        if self.app.update.panel {
            // Slots 0 and 1 are pointer shields, not keyboard controls.
            let n = self.c.hits.len();
            match code {
                VK_ESCAPE => self.act(("dismiss", 0)),
                VK_TAB if n > 2 => {
                    let reverse = GetKeyState(VK_SHIFT as i32) < 0;
                    let i = self.c.focus;
                    self.c.focus = if i < 2 || i >= n {
                        if reverse {
                            n - 1
                        } else {
                            2
                        }
                    } else {
                        2 + app::wrap(i - 2, if reverse { -1 } else { 1 }, n - 2)
                    };
                }
                VK_RETURN | VK_SPACE if (2..n).contains(&self.c.focus) => {
                    self.act(self.c.hits[self.c.focus].a)
                }
                _ => {}
            }
            return true;
        }
        if matches!(code, VK_SPACE | VK_RETURN)
            && self
                .c
                .hits
                .get(self.c.focus)
                .is_some_and(|h| h.a == ("updates", 0))
        {
            self.act(("updates", 0));
            return true;
        }
        if self.app.is_list() {
            let delta = match code {
                VK_UP => -1,
                VK_DOWN => 1,
                VK_PRIOR | VK_HOME => -6,
                VK_NEXT | VK_END => 6,
                _ => 0,
            };
            if delta != 0 {
                self.act(("scroll", delta));
                return true;
            }
        }
        if let Some(i) = self.app.menu {
            let next = match code {
                VK_UP => app::wrap(i, -1, 7),
                VK_DOWN => app::wrap(i, 1, 7),
                VK_HOME => 0,
                VK_END => 6,
                VK_ESCAPE | VK_TAB => {
                    self.act(("choose", 0));
                    return true;
                }
                VK_RETURN | VK_SPACE => {
                    self.act(("choose", i as i32));
                    return true;
                }
                49..=54 => {
                    self.act(("choose", code as i32 - 48));
                    return true;
                }
                _ => return true,
            };
            self.app.menu = Some(next);
            return true;
        }
        if self
            .c
            .hits
            .get(self.c.focus)
            .is_some_and(|h| h.a.0 == "menu")
            && matches!(code, VK_SPACE | VK_DOWN | VK_UP)
        {
            self.act(("menu", 0));
            return true;
        }
        if code == VK_ESCAPE && self.app.explore {
            self.act(("explore", 0));
            self.app.focus_return = Some(("explore", 0));
            return true;
        }
        if code == VK_ESCAPE && self.app.extra {
            self.act(("extra", 0));
            self.app.focus_return = Some(("extra", 0));
            return true;
        }
        if code == VK_ESCAPE && self.app.study.options && self.app.large.is_none() {
            self.act(("options", 0));
            self.app.focus_return = Some(("options", 0));
            return true;
        }
        if code == VK_ESCAPE
            && self.app.study.stand
            && self.app.page == 1
            && self.app.quiz.is_none()
        {
            self.act(("stand", 0));
            return true;
        }
        if code == VK_ESCAPE && self.app.monitor.active() && self.app.journal.is_none() {
            self.act(("monitor", 0));
            return true;
        }
        if code == VK_ESCAPE {
            self.act(("back", 0));
            return true;
        }
        if let Some(t) = &mut self.app.journal {
            if code == VK_BACK {
                t.pop();
            } else if code == VK_RETURN {
                self.act(("commit", 0))
            }
            return true;
        }
        let n = self.c.hits.len();
        if code == VK_TAB && n > 0 {
            self.tab(GetKeyState(VK_SHIFT as i32) < 0);
            return true;
        }
        if matches!(code, VK_RETURN | VK_SPACE) && self.c.focus < n {
            self.act(self.c.hits[self.c.focus].a);
            return true;
        }
        if self.app.large.is_some() {
            return true;
        }
        if self.app.game.is_some() {
            if let Some(action) = self.app.game_key(code) {
                self.act(action);
            }
            return true;
        }
        if self.app.quiz.is_some() {
            match code {
                49..=52 => self.act(("ans", code as i32 - 49)),
                97..=100 => self.act(("ans", code as i32 - 97)),
                VK_RETURN => self.act(("next", 0)),
                VK_SPACE => self.act(("replay", 0)),
                _ => {}
            }
        } else if code == VK_SPACE
            && self.app.page == 8
            && self.app.study.band_training
            && self.app.playing("band")
        {
            self.act(("close_band", 0))
        } else if code == VK_SPACE && self.app.page == 8 {
            self.act(("band", 0))
        } else if code == VK_SPACE && self.app.page == 10 {
            self.app.tap()
        } else if code == VK_SPACE {
            self.act(("line", 0))
        } else if code == VK_LEFT || code == VK_RIGHT {
            let id = match self.app.page {
                1 => "lesson",
                2 => "school",
                3 | 6 | 7 | 8 => "key",
                5 => "piece",
                9 => "ear",
                10 => "rhythmkind",
                15 => "guidetab",
                _ => return false,
            };
            self.act((id, if code == VK_LEFT { -1 } else { 1 }))
        } else {
            return false;
        }
        true
    }
    unsafe fn msg(&mut self, h: HWND, m: u32, w: usize, l: isize) -> Option<isize> {
        match m {
            automation::ACT | automation::FOCUS => {
                automation::dispatch(self, w, l, m == automation::ACT)
            }
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                // Windows may clip rcPaint to an empty rectangle on the off-screen
                // QA window. Still exercise the full rendering path in that test.
                #[cfg(test)]
                let mut requested = RECT::default();
                #[cfg(test)]
                GetUpdateRect(h, &mut requested, 0);
                let dc = BeginPaint(h, &mut ps);
                #[cfg(test)]
                if ps.rcPaint.bottom <= ps.rcPaint.top || ps.rcPaint.right <= ps.rcPaint.left {
                    ps.rcPaint = requested;
                }
                let fading = self.c.motion.blending();
                let mut client = RECT::default();
                GetClientRect(h, &mut client);
                let offset = caption::height(h);
                if offset > 0 && ps.rcPaint.top < offset {
                    caption::paint(h, dc, self.app.page, self.app.p["dark"].yes())
                }
                let mut dirty = ps.rcPaint;
                client.bottom -= offset;
                dirty.top = (dirty.top - offset).max(0);
                dirty.bottom -= offset;
                if client.right > 0
                    && client.bottom > 0
                    && dirty.right > dirty.left
                    && dirty.bottom > dirty.top
                {
                    self.render_frame(client, dirty);
                    SetViewportOrgEx(dc, 0, offset, null_mut());
                    paint::present(dc, self.c.dc, dirty);
                    SetViewportOrgEx(dc, 0, 0, null_mut());
                } else {
                    EndPaint(h, &ps);
                    return Some(0);
                }
                EndPaint(h, &ps);
                caption::frame(h);
                // A hover can invalidate just one button on the last frame.
                // Present the final scene across the entire window in that case.
                if fading
                    && !self.c.motion.blending()
                    && (dirty.left > 0
                        || dirty.top > 0
                        || dirty.right < client.right
                        || dirty.bottom < client.bottom)
                {
                    InvalidateRect(h, std::ptr::null(), 0);
                }
                self.announce(h);
                automation::update(self);
                return Some(0);
            }
            WM_MOUSEWHEEL if self.app.update.panel => return Some(0),
            WM_MOUSEWHEEL if self.app.finder.open && !self.app.update.panel => {
                self.act(("find_page", if (w >> 16) as i16 > 0 { -1 } else { 1 }));
            }
            WM_MOUSEWHEEL if self.app.is_list() => {
                self.app.wheel_guide((w >> 16) as i16 as i32);
                self.c.focus = usize::MAX;
                self.c.hits.clear();
            }
            WM_MOUSEMOVE => {
                if !self.tracking {
                    let mut track = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: h,
                        dwHoverTime: 0,
                    };
                    self.tracking = TrackMouseEvent(&mut track) != 0;
                }
                let old = self.target(self.c.cursor);
                self.track(l);
                if let Some(("drag", dy)) = self.down {
                    self.app.move_thumb(self.c.cursor.1 - dy);
                    InvalidateRect(h, null(), 0);
                } else {
                    self.repaint_hover(h, old);
                }
                return Some(0);
            }
            WM_MOUSELEAVE => {
                self.tracking = false;
                let old = self.target(self.c.cursor);
                self.c.cursor = (-1, -1);
                self.repaint_hover(h, old);
                return Some(0);
            }
            WM_SETCURSOR if l as u16 == HTCLIENT as u16 => {
                // WM_SETCURSOR arrives before WM_MOUSEMOVE for the current position.
                let mut p = POINT::default();
                let hot = GetCursorPos(&mut p) != 0
                    && ScreenToClient(h, &mut p) != 0
                    && self.target(self.point(p.x, p.y)).is_some_and(|b| {
                        !matches!(b.a, ("choose", -1) | ("dismiss", -1) | ("shield", _))
                    });
                SetCursor(LoadCursorW(
                    null_mut(),
                    if hot { IDC_HAND } else { IDC_ARROW },
                ));
                return Some(1);
            }
            WM_LBUTTONDOWN => {
                self.app.study.touch();
                self.track(l);
                self.down = self.hit();
                if self.down == Some(("rail", 0)) {
                    let mut dy = self.c.cursor.1 - self.app.thumb();
                    if !(0..302).contains(&dy) {
                        dy = 151;
                        self.app.move_thumb(self.c.cursor.1 - dy)
                    }
                    self.down = Some(("drag", dy));
                    self.c.focus = usize::MAX;
                }
                self.c.press = true;
                SetCapture(h);
                if self.down == Some(("g_tap", 0)) {
                    self.app.act(("g_tap", 0));
                }
                if self.down == Some(("tap", 0)) {
                    self.app.tap()
                }
            }
            WM_LBUTTONUP => {
                self.track(l);
                self.c.press = false;
                ReleaseCapture();
                if let Some(a) = self.down.take() {
                    if a.0 == "drag" {
                        self.app.move_thumb(self.c.cursor.1 - a.1)
                    }
                    if Some(a) == self.hit() && !matches!(a.0, "tap" | "g_tap") {
                        self.act(a)
                    }
                }
            }
            WM_SETFOCUS => {
                self.app.study.touch();
            }
            WM_KILLFOCUS => {
                self.app.study.focused = false;
                self.app.pause_game();
                self.app.end_follow();
                if self.app.update.panel {
                    self.app.update.panel = false;
                    self.c.focus = usize::MAX;
                    self.c.hits.clear();
                }
                self.app.menu = None;
                self.down = None;
                self.c.press = false;
            }
            WM_KEYDOWN => {
                self.app.study.touch();
                if l & (1 << 30) != 0
                    && w != VK_BACK as usize
                    && !(self.app.is_list() && matches!(w as u16, VK_UP | VK_DOWN))
                {
                    return Some(0);
                }
                if !self.key(w as u16) {
                    return None;
                }
            }
            WM_CHAR if self.app.update.panel => return Some(0),
            WM_CHAR if self.app.finder.open => {
                if let Some(c) =
                    char::from_u32(w as u32).filter(|c| !c.is_control() || *c == '\u{8}')
                {
                    self.app.finder.input(c, &self.app.p);
                    self.c.focus = usize::MAX;
                    self.c.hits.clear()
                }
            }
            WM_CHAR => {
                if let Some(t) = &mut self.app.journal {
                    if let Some(ch) = char::from_u32(w as u32).filter(|c| !c.is_control()) {
                        if t.chars().count() < 255 {
                            t.push(ch)
                        }
                    }
                }
            }
            MM_MIM_DATA => self.app.cc(l as usize),
            WM_TIMER => {
                let mut dirty = self.app.tick() || self.c.motion.blending();
                let layout = self.c.layout;
                self.c.motion.hover_damage(|hit| {
                    if !dirty && IsIconic(h) == 0 {
                        InvalidateRect(h, &caption::shift(h, paint::damage(layout, hit)), 0);
                    }
                });
                if self.app.update.ready().is_some()
                    && self.down.is_none()
                    && self.c.focus == usize::MAX
                    && !self.c.press
                    && !self.app.update.restart
                    && IsIconic(h) == 0
                {
                    dirty |= self.app.announce_update();
                }
                if self.app.update.restart {
                    self.app.monitor.stop();
                    self.app.stop();
                    self.app.halt_mic();
                    DestroyWindow(h);
                    return Some(0);
                }
                if !dirty || IsIconic(h) != 0 {
                    return Some(0);
                }
            }
            WM_CLOSE => {
                if self.app.update.busy {
                    if !files::confirm(
                        h,
                        "Hay una actualización en curso. ¿Cancelar la descarga y cerrar Pulso?",
                    ) {
                        return Some(0);
                    }
                    self.app.update.cancel();
                }
                if self.app.live
                    && !files::confirm(
                        h,
                        "Hay una captura en curso. ¿Detenerla para revisar el cierre?",
                    )
                {
                    return Some(0);
                }
                self.app.halt_mic();
                if self.app.pending() {
                    match MessageBoxW(h,wide("¿Guardar todas las tomas pendientes por lección antes de salir? Sí guarda en WAV. No descarta las pendientes. Cancelar vuelve a Pulso.").as_ptr(),wide("Pulso · Mis tomas").as_ptr(),MB_YESNOCANCEL|MB_DEFBUTTON3|MB_ICONQUESTION){
                        IDYES if self.app.save_all()=>(),
                        IDNO=>(),
                        _=>return Some(0)
                    }
                }
                self.app.monitor.stop();
                self.app.persist();
                if self.app.disk_error && !files::confirm(h,"No se pudo guardar el progreso. ¿Salir de todos modos? Cancela para exportar una copia."){return Some(0)}
                self.app.stop();
                self.app.halt_mic();
                DestroyWindow(h);
                return Some(0);
            }
            _ => return None,
        }
        InvalidateRect(h, null(), 0);
        Some(0)
    }
}
unsafe extern "system" fn window(h: HWND, m: u32, w: usize, l: isize) -> isize {
    if let Some(v) = caption::message(h, m, w, l) {
        return v;
    }
    if m == WM_ERASEBKGND {
        return 1;
    }
    if m == WM_GETOBJECT {
        if let Some(result) = automation::request(h as usize, w, l) {
            return result;
        }
    }
    if m == WM_DESTROY {
        automation::clear();
        PostQuitMessage(0);
        return 0;
    }
    if m == WM_DPICHANGED && l != 0 {
        let suggested = *(l as *const RECT);
        SetWindowPos(
            h,
            null_mut(),
            suggested.left,
            suggested.top,
            suggested.right - suggested.left,
            suggested.bottom - suggested.top,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        return 0;
    }
    if m == WM_GETMINMAXINFO {
        let q = &mut *(l as *mut MINMAXINFO);
        q.ptMinTrackSize = POINT {
            x: 840.min(GetSystemMetrics(SM_CXSCREEN)),
            y: 560.min(GetSystemMetrics(SM_CYSCREEN)),
        };
        return 0;
    }
    let r = STATE.with(|s| s.try_borrow_mut().ok()?.as_mut()?.msg(h, m, w, l));
    r.unwrap_or_else(|| DefWindowProcW(h, m, w, l))
}
fn main() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--verify-github")) {
            std::process::exit(if update::verify_online() { 0 } else { 1 })
        }
        if !cfg!(feature = "preview") && install::dispatch() {
            return;
        }
        if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--self-test")) {
            let art = Art::new();
            let mut c = Canvas::screen(1024, 672);
            let mut app = App::new(data::fresh());
            app.readonly = true;
            for page in [0, 3, 5, 6, 7, 14] {
                app.go(page);
                app.render(&mut c, &art);
                assert!(
                    c.hits.iter().any(|h| h.a == ("explore", 0))
                        && c.hits.iter().any(|h| h.x >= 221 && h.y >= 80 && h.y < 795)
                        && c.pixels().len() == 1024 * 672 * 4
                )
            }
            app.go(1);
            app.act(("g_hub", 0));
            app.render(&mut c, &art);
            assert_eq!(c.hits.iter().filter(|h| h.a.0 == "g_play").count(), 5);
            for k in [0, 1, 3] {
                app.act(("g_play", k));
                app.render(&mut c, &art);
                assert!(c.hits.iter().any(|h| matches!(h.a.0, "g_note" | "g_flip")));
            }
            return;
        }
        let (class, title) = if cfg!(feature = "preview") {
            (
                wide("Pulso.Native.Preview"),
                wide(&format!("{VERSION}  ·  Prueba local  ·  Interfaz")),
            )
        } else {
            (
                wide("Pulso.Native.4"),
                wide("Pulso  ·  Bajo y armonía jazz"),
            )
        };
        let guard = CreateMutexW(null(), 0, class.as_ptr());
        if !guard.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            let h = FindWindowW(class.as_ptr(), null());
            if !h.is_null() {
                ShowWindow(h, SW_RESTORE);
                SetForegroundWindow(h);
            }
            return;
        }
        let inst = GetModuleHandleW(null());
        let wc = WNDCLASSW {
            lpfnWndProc: Some(window),
            hInstance: inst,
            lpszClassName: class.as_ptr(),
            hIcon: LoadIconW(inst, 1usize as *const u16),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            style: CS_HREDRAW | CS_VREDRAW,
            ..Default::default()
        };
        RegisterClassW(&wc);
        let mut area = RECT::default();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut area as *mut RECT).cast(), 0);
        let sw = area.right - area.left;
        let sh = area.bottom - area.top;
        let w = (sw * 86 / 100).max(840).min(sw);
        let y = (sh * 90 / 100).max(560).min(sh);
        let h = CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            area.left + (sw - w) / 2,
            area.top + ((sh - y) / 2).max(0),
            w,
            y,
            null_mut(),
            null_mut(),
            inst,
            null(),
        );
        if h.is_null() {
            return;
        }
        let existing = data::home().exists();
        let source = if cfg!(feature = "preview") && !existing {
            data::installed_profile()
        } else {
            data::home()
        };
        let p = files::bounded(&source, 12_000_000)
            .ok()
            .and_then(|s| data::read(std::str::from_utf8(&s).ok()?));
        let readonly = existing && p.is_none();
        let mut app = App::new(
            p.or_else(|| data::profile(&data::previous(&source)))
                .unwrap_or_else(data::fresh),
        );
        if readonly {
            app.say("Perfil ilegible · revisa y exporta la copia disponible. Se conserva el archivo original.")
        }
        app.readonly = readonly;
        app.window = h;
        app.load_levels();
        app.load_recovery();
        app.resume_view();
        if cfg!(feature = "preview")
            && std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--juegos"))
        {
            app.idx[1] = 0;
            app.go(1);
            app.act(("g_hub", 0));
        } else if cfg!(feature = "preview") && !app.p["coach"]["introduced"].yes() {
            app.go(1);
        }
        let art = Art::new();
        app.entry = Instant::now();
        app.page_entered = app.entry;
        STATE.with(|s| {
            s.replace(Some(State {
                app,
                c: Canvas::screen(1280, SCREEN_H),
                art,
                down: None,
                tracking: false,
            }))
        });
        caption::enable(h);
        SetTimer(h, 1, 16, None);
        ShowWindow(h, SW_SHOWMAXIMIZED);
        UpdateWindow(h);
        update::notify_success();
        let mut msg = MSG::default();
        let mut clock = clock::Clock::new();
        loop {
            let active = IsIconic(h) == 0
                && STATE.with(|s| {
                    s.borrow().as_ref().is_some_and(|s| {
                        let a = &s.app;
                        !a.p["reduce"].yes()
                            && (s.c.motion.active()
                                || a.entry.elapsed().as_millis() < 570
                                || a.hover.elapsed().as_millis() < 560
                                || a.page_entered.elapsed().as_millis() < 480)
                    })
                });
            if !clock.message(h, &mut msg, active) {
                break;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        STATE.with(|s| s.replace(None));
        if !guard.is_null() {
            CloseHandle(guard);
        }
    }
}
#[cfg(test)]
mod tests;
