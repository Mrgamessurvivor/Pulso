//! F6 opens a standard Windows actions menu with the same commands as the current frame.
use super::*;
impl State {
    pub(crate) fn description(&self, i: usize) -> String {
        let Some(hit) = self.c.hits.get(i) else {
            return String::new();
        };
        let (cmd, z) = hit.a;
        let value = self.c.labels.get(i).map(String::as_str).unwrap_or("");
        let a = &self.app;
        let on = |x: bool| if x { "activado" } else { "desactivado" };
        match cmd {
            "shield" | "choose" | "dismiss" if cmd == "shield" || z < 0 => String::new(),
            "go" => app::PAGES
                .get(z as usize)
                .map(|s| {
                    format!(
                        "{}{}",
                        s,
                        if z as usize == a.page { ", actual" } else { "" }
                    )
                })
                .unwrap_or_default(),
            "monitor" => format!("Oír bajo, {}", on(a.monitor.active())),
            "metro" => format!("Metrónomo, {}", on(a.playing("metro"))),
            "click" => format!("Clic, {}", on(a.click)),
            "repeat" => format!("Repetir, {}", on(a.repeat)),
            "release" => VERSION.into(),
            "menu" => "Cambiar ejercicio".into(),
            "g_play" => games::NAMES
                .get(z as usize)
                .map(|n| format!("Jugar a {n}"))
                .unwrap_or_default(),
            "g_note" | "note" => format!("Nota {}{}", music::note(z, a.abc()), z / 12 - 1),
            "g_flip" => format!("Tarjeta {}", z + 1),
            "fifth" => format!("Armadura de {} alteraciones", music::tag(z)),
            "tempo" => format!("{value} tempo, {} BPM", a.bpm()),
            "source" => format!("Abrir fuente {}", z + 1),
            "slot" => format!(
                "Toma {}{}",
                if z == 0 { "A" } else { "B" },
                if a.idx[12] == z as usize {
                    ", seleccionada"
                } else {
                    ""
                }
            ),
            "chordnote" => format!("Acorde del grado {}", z + 1),
            _ if !value.is_empty() => value.to_string(),
            _ => format!("{} · acción {}", app::PAGES[a.page], i + 1),
        }
    }
    unsafe fn context(&self) -> String {
        if let Some(award) = self.app.coach.announcement() {
            return award;
        }
        if !self.app.msg.is_empty() {
            return self.app.msg.clone();
        }
        if let Some(r) = &self.app.quiz {
            if r.finished {
                return format!("Resultado {} de {}", r.points, r.count);
            }
            if r.answer.is_some() {
                return r.q.why.clone();
            }
            return r.q.ask.clone();
        }
        if let Some(f) = &self.app.coach.follow {
            return format!("Toca {}", self.app.line.display(f.index, self.app.abc()));
        }
        app::PAGES[self.app.page].into()
    }
    pub(crate) unsafe fn controls_menu(&mut self) {
        let h = self.app.window;
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        let title = self.context().replace('&', "&&");
        AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, wide(&title).as_ptr());
        for i in 0..self.c.hits.len() {
            let name = self.description(i);
            if !name.is_empty() {
                AppendMenuW(
                    menu,
                    MF_STRING,
                    i + 1,
                    wide(&name.replace('&', "&&")).as_ptr(),
                );
            }
        }
        let mut p = POINT { x: 35, y: 35 };
        ClientToScreen(h, &mut p);
        let clicked = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY, p.x, p.y, 0, h, null());
        DestroyMenu(menu);
        if clicked > 0 {
            if let Some(hit) = self.c.hits.get(clicked as usize - 1) {
                self.act(hit.a)
            }
        }
    }
    pub(crate) unsafe fn announce(&mut self, h: HWND) {
        let label = self.description(self.c.focus);
        let text = if label.is_empty() {
            format!("Pulso · {}", self.context())
        } else {
            format!("Pulso · {} · {label}", self.context())
        };
        if self.c.spoken != text {
            self.c.spoken = text;
            SetWindowTextW(h, wide(&self.c.spoken).as_ptr());
        }
    }
}
