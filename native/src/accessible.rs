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
            "explore" if a.explore => "Volver al menú principal".into(),
            "explore" => "Explorar las demás secciones".into(),
            "extra" if a.extra => match a.page {
                2 => "Cerrar registro de práctica",
                4 => "Cerrar ajustes de la ronda",
                8 => "Ver voces guía",
                11 => "Cerrar opciones de audio",
                12 => "Cerrar configuración del pedal MIDI",
                14 => "Cerrar archivos y licencia",
                _ => "Cerrar opciones",
            }
            .into(),
            "monitor" => format!("Oír bajo, {}", on(a.monitor.active())),
            "metro" => format!("Metrónomo, {}", on(a.playing("metro"))),
            "mask" if a.page == 1 => format!(
                "Pistas, {}",
                ["nombres y trastes", "solo trastes", "ocultas"][a.study.help]
            ),
            "options" if a.study.options => "Cerrar opciones de práctica".into(),
            "options" => format!(
                "Opciones de práctica, clic {}, repetir {}",
                on(a.click),
                on(a.repeat)
            ),
            "mix" | "fx" => {
                let j = z.unsigned_abs() as usize - 1;
                let (name, level) = if cmd == "mix" {
                    (["bajo guía", "batería", "teclas y saxo"][j], a.mix[j])
                } else {
                    (["compresión", "chorus", "eco"][j], a.fx[j])
                };
                format!("{value} {name}, {level} %")
            }
            "trio_mode" => format!("{value}, {}", on(a.combo.mine == (z == 1))),
            "trio_tone" => format!(
                "{value}, {}",
                on(match z {
                    0 => a.combo.sax,
                    1 => a.combo.colors,
                    _ => !a.combo.dry,
                })
            ),
            "stand" => format!("Modo atril, {}", on(a.study.stand)),
            "tools" if a.study.panel => "Taller, abierto, volver a la partitura".into(),
            "hint_once" => format!("Pista de una nota, {}", on(a.study.reveal)),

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
        let mut p = POINT {
            x: 35,
            y: 35 + caption::height(h),
        };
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

impl State {
    fn ordered(&self) -> Vec<usize> {
        let mut out: Vec<_> = (0..self.c.hits.len())
            .filter(|&i| !self.description(i).is_empty())
            .collect();
        out.sort_by_key(|&i| {
            let h = self.c.hits[i];
            (
                if h.x < 221 {
                    3
                } else if h.y < 80 {
                    2
                } else if h.y >= 795 {
                    1
                } else {
                    0
                },
                h.y / 10,
                h.x,
            )
        });
        out
    }
    pub fn tab(&mut self, rev: bool) {
        let order = self.ordered();
        let n = order.len();
        if n == 0 {
            return;
        }
        let i = order.iter().position(|&i| i == self.c.focus);
        self.c.focus = order[i
            .map(|i| app::wrap(i, if rev { -1 } else { 1 }, n))
            .unwrap_or(if rev { n - 1 } else { 0 })];
    }
    pub fn expanded(&mut self) {
        let Some(page) = self.app.large else { return };
        if self.app.update.panel || self.app.update.busy || self.app.menu.is_some() {
            self.app.large = None;
            return;
        }
        let batch = 10;
        let entries: Vec<_> = self
            .ordered()
            .into_iter()
            .filter(|&i| self.c.hits[i].a.0 != "expand")
            .map(|i| (self.c.hits[i].a, self.description(i)))
            .collect();
        let pages = entries.len().div_ceil(batch).max(1);
        let page = page.min(pages - 1);
        self.app.large = Some(page);
        let d = &mut self.c;
        d.hits.clear();
        d.labels.clear();
        d.lesson();
        d.rect(0, 0, 1280, 840, 0, BG);
        d.label(
            260,
            98,
            838,
            62,
            &format!("Controles grandes    /    {} de {}", page + 1, pages),
            28,
            FG,
            700,
        );
        let mut frames = d.frames.iter().copied().collect::<Vec<_>>();
        frames.sort_unstable();
        if !frames.is_empty() {
            d.label(270,154,926,38,&format!("F6 · Menú     ·     F8 · FPS     ·     Tab para recorrer     ·     Pintura p95 {:.1} ms",frames[(frames.len()*95).div_ceil(100)-1]as f32/1000.),17,DIM,500);
        }
        for (i, (act, label)) in entries
            .into_iter()
            .skip(page * batch)
            .take(batch)
            .enumerate()
        {
            d.btn(
                260 + (i % 2) as i32 * 491,
                205 + (i / 2) as i32 * 94,
                477,
                83,
                label,
                act,
                SUB,
            );
        }
        if page > 0 {
            d.btn(260, 696, 300, 84, "Anterior", ("more", -1), LILAC);
        }
        if page + 1 < pages {
            d.btn(575, 696, 314, 84, "Siguiente", ("more", 1), ICE);
        }
        d.btn(904, 696, 316, 84, "Volver · Esc", ("collapse", 0), GREEN);
        d.finish();
    }
}
