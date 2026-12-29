use super::*;
use std::fs;
fn render(d: &mut Canvas, a: &App, art: &Art, label: &str) {
    a.render(d, art);
    if a.update.panel {
        assert!(d.hits.iter().any(|h| h.a == ("updates", 0)));
        assert!(d
            .hits
            .iter()
            .all(|h| matches!(h.a.0, "updates" | "dismiss" | "shield" | "check" | "update")));
    } else {
        assert!(
            d.hits.iter().any(|h| h.a == ("explore", 0)),
            "navigation missing: {label}"
        );
        if a.game.is_some() {
            assert!(
                d.hits.iter().any(|h| h.a == ("g_exit", 0)),
                "game exit missing: {label}"
            );
        } else {
            assert!(
                d.hits.iter().any(|h| h.x >= 221 && h.y >= 80 && h.y < 795),
                "empty content: {label}"
            );
        }
        assert!(d.hits.iter().any(|h| h.a.0 == "release" && h.y >= 800));
    }
    for h in &d.hits {
        assert!(
            h.x >= 0 && h.y >= 0 && h.x + h.w <= 1280 && h.y + h.h <= SCREEN_H,
            "{} {:?}",
            label,
            h.a
        )
    }
    capture(d, label);
}

fn capture(d: &Canvas, label: &str) {
    if let Some(out) = std::env::var_os("PULSO_QA") {
        let mut bmp = b"BM".to_vec();
        let size = (d.w * d.h * 4) as u32;
        for n in [
            54 + size,
            0,
            54,
            40,
            d.w as u32,
            (-d.h) as u32,
            0x200001,
            0,
            size,
            0,
            0,
            0,
            0,
        ] {
            bmp.extend(n.to_le_bytes())
        }
        bmp.extend(d.pixels());
        fs::write(
            std::path::PathBuf::from(out).join(format!("{label}.bmp")),
            bmp,
        )
        .unwrap()
    }
}
#[test]
fn screens() {
    let art = Art::new();
    let mut d = Canvas::screen(1280, SCREEN_H);
    let mut a = App::new(data::fresh());
    a.readonly = false;
    for p in 0..16 {
        a.go(p);
        a.entry -= std::time::Duration::from_secs(1);
        a.page_entered = a.entry;
        render(&mut d, &a, &art, &p.to_string())
    }
    assert_eq!(d.hits.iter().filter(|h| h.a.0 == "source").count(), 7);
    a.act(("columns", 0));
    render(&mut d, &a, &art, "sources");
    assert_eq!(d.hits.iter().filter(|h| h.a.0 == "source").count(), 13);
    a.act(("guide", 1));
    render(&mut d, &a, &art, "guide");
    a.go(6);
    if let Some(out) = std::env::var_os("PULSO_QA") {
        visual::export_gif(&a, &std::path::PathBuf::from(out).join("scale.gif")).unwrap()
    }
    a.go(4);
    a.begin(0);
    render(&mut d, &a, &art, "q");
    a.readonly = true;
    for _ in 0..10 {
        let ans = a.quiz.as_ref().unwrap().q.right as i32;
        a.answer(ans);
        a.advance()
    }
    assert_eq!(a.quiz.as_ref().unwrap().points, 10);
    a.go(1);
    a.begin(1);
    for _ in 0..2 {
        a.answer(a.quiz.as_ref().unwrap().q.right as i32);
        a.advance()
    }
    assert_eq!(a.p["done"].count(), 1);
    for p in [1, 2, 5] {
        a.go(p);
        for i in 0..match p {
            1 => 24,
            2 => 240,
            _ => 8,
        } {
            a.idx[p] = i;
            a.refresh_line();
            assert!(!a.line.notes.is_empty());
            assert_eq!(a.line.notes.len(), a.line.dur.len());
            assert!(a.line.notes.iter().all(|x| (0..=65).contains(x)))
        }
    }
}
#[test]
fn ear_content() {
    for i in 0..7 {
        for _ in 0..20 {
            let q = app::ear(i, false);
            assert!(q.opts.len() >= 3);
            assert!(!q.audio.is_empty())
        }
    }
}
#[test]
fn rhythm_timing() {
    let mut a = App::new(data::fresh());
    a.readonly = true;
    for i in 0..6 {
        a.idx[10] = i;
        let mut taps = vec![];
        for bar in 0..4 {
            for x in music::nums(a.c.rhythms[i][1]) {
                taps.push(bar as f32 * 4. + x)
            }
        }
        a.taps = taps;
        a.rhythm_result();
        assert!(a.score.starts_with("100%"))
    }
}

#[test]
fn selector() {
    let art = Art::new();
    let mut d = Canvas::screen(1280, SCREEN_H);
    let mut a = App::new(data::fresh());
    for page in [5, 11] {
        a.go(page);
        for k in 1..=6 {
            a.act(("menu", 0));
            render(&mut d, &a, &art, "selector");
            let row = d.hits.iter().find(|h| h.a == ("choose", k)).unwrap();
            let h = d
                .hits
                .iter()
                .rev()
                .find(|h| h.has((row.x + row.w / 2, row.y + row.h / 2)))
                .unwrap();
            assert_eq!(h.a, ("choose", k));
            a.act(h.a);
            assert!(a.menu.is_none());
            assert_eq!(a.line.title, music::EXERCISES[k as usize]);
            assert_eq!(a.line.len(), [0., 8., 4., 8., 16., 16., 8.][k as usize]);
            assert_eq!(
                a.line.notes.iter().filter(|x| **x == 0).count(),
                if k == 6 { 2 } else { 0 }
            );
            let mut m = a.mixer(a.line.len());
            m.line(&a.line, 0.);
            let v = m.finish();
            assert!(v.iter().any(|&x| x != 0));
        }
    }
    let mut s = State {
        app: a,
        c: d,
        art,
        down: None,
        tracking: false,
    };
    s.act(("menu", 0));
    unsafe {
        s.key(VK_DOWN);
        s.key(VK_DOWN);
        s.key(VK_RETURN);
    }
    assert_eq!(s.app.line.notes, vec![33, 38, 33, 38]);
    s.act(("menu", 0));
    unsafe {
        s.key(VK_END);
        s.key(VK_ESCAPE);
    }
    assert_eq!(s.app.line.notes, vec![33, 38, 33, 38]);
}
#[test]
fn scrolling() {
    let mut a = App::new(data::fresh());
    a.readonly = true;
    a.go(15);
    assert!(a.is_list());
    a.wheel_guide(-60);
    assert_eq!(a.source_start, 0);
    a.wheel_guide(-60);
    assert_eq!(a.source_start, 2);
    a.move_thumb(800);
    assert_eq!(a.source_start, 6);
    assert_eq!(a.thumb() + 302, 772);
    let art = Art::new();
    let mut d = Canvas::screen(1024, 672);
    render(&mut d, &a, &art, "end");
    assert!(d.hits.iter().any(|h| h.a == ("source", 12)));
    a.move_thumb(-20);
    assert_eq!(a.source_start, 0);
    a.act(("columns", 0));
    assert!(!a.is_list());
    a.render(&mut d, &art);
    assert!(!d.hits.iter().any(|h| h.a.0 == "rail"));
}

#[test]
fn layout_uses_all_client_pixels() {
    for (width, height) in [
        (1280, 840),
        (1223, 802),
        (1920, 1017),
        (1365, 768),
        (1001, 876),
        (2560, 1368),
        (3840, 2160),
        (5119, 2879),
        (840, 1100),
    ] {
        let layout = paint::Layout::new(width, height);
        assert_eq!(layout.x(1280), width);
        assert_eq!(layout.logical(layout.side, 0), (221, 0));
        assert_eq!(layout.logical(width, 0), (-1, -1));
        assert_eq!(layout.logical(0, height), (-1, -1));
        for x in 0..width {
            let (u, _) = layout.logical(x, 0);
            assert!(layout.x(u) <= x && layout.x(u + 1) >= x);
        }
    }
}

fn hover_state(width: i32, height: i32) -> State {
    let mut a = App::new(data::fresh());
    a.readonly = false;
    a.p["reduce"] = true.into();
    a.entry -= std::time::Duration::from_secs(3);
    let art = Art::new();
    State {
        app: a,
        c: Canvas::screen(width, height),
        art,
        down: None,
        tracking: false,
    }
}

// Exercise the actual GDI presentation on a memory surface. After each hover,
// the screen must match a fresh full render, including fractional scale factors.
fn hover_step(
    s: &mut State,
    screen: &Canvas,
    expected: &mut Canvas,
    frame: RECT,
    point: (i32, i32),
    nav: bool,
) {
    let old = s.target(s.c.cursor);
    s.c.cursor = point;
    let delta = s.hover_damage(old);
    for hit in delta.into_iter().flatten() {
        if matches!(hit.a, ("shield", _) | ("dismiss", -1)) {
            continue;
        }
        let dirty = paint::damage(s.c.layout, hit);
        assert!((dirty.right - dirty.left) * (dirty.bottom - dirty.top) < screen.w * screen.h / 16);
        if nav {
            assert!(paint::nav_only(s.c.layout, dirty));
        }
        s.render_frame(frame, dirty);
        unsafe {
            paint::present(screen.dc, s.c.dc, dirty);
        }
    }
    expected.cursor = point;
    s.app.render(expected, &s.art);
    let actual = screen.pixels();
    let reference = expected.pixels();
    for y in 0..expected.h {
        let i = ((frame.top + y) * screen.w + frame.left) as usize * 4;
        let j = (y * expected.w) as usize * 4;
        let span = expected.w as usize * 4;
        if actual[i..i + span] == reference[j..j + span] {
            continue;
        }
        if let Some(k) = actual[i..i + span]
            .iter()
            .zip(&reference[j..j + span])
            .position(|(a, b)| a != b)
        {
            panic!(
                "hover {point:?}, at scale {}: difference at ({}, {y}), {} vs {}",
                expected.w,
                k / 4,
                actual[i + k],
                reference[j + k]
            );
        }
    }
    assert_eq!(s.c.hits, expected.hits);
}

#[test]
fn sidebar_hover_matches_full_frame() {
    for (width, height) in [
        (1280, 840),
        (1365, 768),
        (1001, 876),
        (1920, 1017),
        (2560, 1368),
        (900, 1160),
    ] {
        let client = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        let frame = client;
        let mut s = hover_state(frame.right - frame.left, frame.bottom - frame.top);
        let screen = Canvas::screen(width, height);
        let mut reference = Canvas::screen(s.c.w, s.c.h);
        s.render_frame(frame, client);
        unsafe {
            paint::present(screen.dc, s.c.dc, client);
        }
        let rows: Vec<_> = s.c.hits.iter().copied().filter(|h| h.x < 221).collect();
        assert_eq!(rows.len(), 8);
        assert_eq!(
            rows.iter()
                .filter(|h| matches!(h.a.0, "go" | "explore"))
                .count(),
            6
        );
        for h in rows {
            hover_step(
                &mut s,
                &screen,
                &mut reference,
                frame,
                (h.x + h.w / 2, h.y + h.h / 2),
                true,
            );
            let prior = s.target(s.c.cursor);
            s.c.cursor.0 += 2;
            assert_eq!(s.hover_damage(prior), [None, None]);
        }
        hover_step(&mut s, &screen, &mut reference, frame, (-1, -1), true);
    }
}

#[test]
fn selector_hover_matches_full_frame() {
    let client = RECT {
        left: 0,
        top: 0,
        right: 1365,
        bottom: 768,
    };
    let frame = client;
    let mut s = hover_state(frame.right - frame.left, frame.bottom - frame.top);
    let screen = Canvas::screen(client.right, client.bottom);
    let mut reference = Canvas::screen(s.c.w, s.c.h);
    for page in [5, 11] {
        s.app.go(page);
        s.app.menu = Some(4);
        s.render_frame(frame, client);
        unsafe {
            paint::present(screen.dc, s.c.dc, client);
        }
        for i in [1, 2, 3, 4, 5, 6, 0] {
            let row =
                s.c.hits
                    .iter()
                    .find(|h| h.a == ("choose", i))
                    .copied()
                    .unwrap();
            hover_step(
                &mut s,
                &screen,
                &mut reference,
                frame,
                (row.x + row.w / 2, row.y + row.h / 2),
                false,
            );
        }
        hover_step(&mut s, &screen, &mut reference, frame, (72, 160), false);
        assert_eq!(s.app.menu, Some(0));
    }
}

#[test]
fn resize_and_click_each_page() {
    let mut s = hover_state(1280, 840);
    for (w, h) in [
        (2560, 1368),
        (1280, 840),
        (900, 1100),
        (1366, 681),
        (840, 528),
        (3440, 1350),
    ] {
        let client = RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: h,
        };
        let map = paint::Layout::new(w, h);
        for page in 0..16 {
            s.app.go(page);
            s.render_frame(client, client);
            assert_eq!((s.c.w, s.c.h), (w, h));
            for target in &s.c.hits {
                let x = map.x(target.x + target.w / 2);
                let y = map.y(target.y + target.h / 2);
                let point = s.point(x, y);
                assert!(target.has(point), "{w}x{h} page {page} {:?}", target.a);
                if matches!(target.a.0, "fifth" | "release" | "menu") || target.x < 221 {
                    assert_eq!(s.target(point).map(|b| b.a), Some(target.a));
                }
            }
            if matches!(w, 2560 | 900 | 1366)
                && matches!(page, 0 | 3 | 5 | 15)
                && std::env::var_os("PULSO_QA").is_some()
            {
                render(&mut s.c, &s.app, &s.art, &format!("size{w}-{page}"));
            }
            if page == 3 {
                let dots: Vec<_> = s.c.hits.iter().filter(|b| b.a.0 == "fifth").collect();
                assert_eq!(dots.len(), 12);
                let center = |i: usize| {
                    let b = dots[i];
                    (map.x(b.x + b.w / 2), map.y(b.y + b.h / 2))
                };
                let dx = center(3).0 - center(9).0;
                let dy = center(6).1 - center(0).1;
                assert!((dx - dy).abs() < dx / 15 + 4);
            }
        }
    }
}

#[test]
fn yellow_update_button() {
    let mut s = hover_state(1280, 840);
    for (w, h) in [(1280, 840), (840, 528), (2560, 1368), (900, 1100)] {
        let client = RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: h,
        };
        let layout = paint::Layout::new(w, h);
        for page in 0..16 {
            s.app.go(page);
            s.app.update.simulate("4.0.1");
            s.c.cursor = (-1, -1);
            s.render_frame(client, client);
            assert!(!s.c.hits.iter().any(|h| h.a.0 == "updates"));
            s.app.update.simulate("5.1.1");
            s.render_frame(client, client);
            s.c.cursor = s.point(
                layout.x(1242) - (18. * layout.chrome()).round() as i32,
                layout.y(40),
            );
            assert_eq!(s.hit(), Some(("updates", 0)));
            s.act(s.hit().unwrap());
            assert!(s.app.update.panel);
            s.render_frame(client, client);
            assert_eq!(s.target((89, 146)).unwrap().a, ("dismiss", -1));
            for (x, y, action) in [
                (125, 70, ("shield", 0)),
                (100, 111, ("update", 0)),
                (25, 19, ("updates", 1)),
                (277, 110, ("dismiss", 0)),
            ] {
                let point = s.point(
                    layout.x(1242) - (x as f32 * layout.chrome()) as i32,
                    layout.header + (y as f32 * layout.chrome()) as i32,
                );
                assert_eq!(s.target(point).unwrap().a, action);
            }
            if page == 0 && matches!(w, 1280 | 840) {
                s.c.cursor = (-1, -1);
                render(
                    &mut s.c,
                    &s.app,
                    &s.art,
                    if w == 1280 {
                        "update-panel"
                    } else {
                        "mini-panel"
                    },
                );
            }
            if page % 2 == 0 {
                s.act(("dismiss", 0));
            } else {
                unsafe {
                    s.key(VK_ESCAPE);
                }
            }
            assert!(!s.app.update.panel);
            assert_eq!(s.app.page, page);
        }
    }
    s.app.go(4);
    s.app.begin(0);
    s.app.render(&mut s.c, &s.art);
    s.c.focus = s.c.hits.iter().position(|h| h.a == ("updates", 0)).unwrap();
    unsafe {
        s.key(VK_SPACE);
    }
    assert!(s.app.update.panel && s.app.quiz.is_some());
    s.app.render(&mut s.c, &s.art);
    unsafe {
        s.key(VK_TAB);
        s.key(VK_RETURN);
    }
    assert!(!s.app.update.panel && s.app.quiz.is_some());
}

#[test]
fn update_tooltip_leaves_no_trace() {
    let mut s = hover_state(1280, 840);
    let screen = Canvas::screen(1280, 840);
    let mut full = Canvas::screen(1280, 840);
    let client = RECT {
        left: 0,
        top: 0,
        right: 1280,
        bottom: 840,
    };
    s.app.update.simulate("5.1.1");
    s.render_frame(client, client);
    unsafe {
        paint::present(screen.dc, s.c.dc, client);
    }
    for point in [(1225, 30), (1175, 41), (1220, 40), (-1, -1)] {
        hover_step(&mut s, &screen, &mut full, client, point, false);
    }
}

#[test]
fn one_prompt_per_release_and_no_false_updates() {
    let mut s = hover_state(1280, 840);
    for v in [
        env!("CARGO_PKG_VERSION"),
        "3.10.14",
        "4.1.0-rc",
        "malformed",
    ] {
        s.app.update.simulate(v);
        s.act(("updates", 0));
        s.app.render(&mut s.c, &s.art);
        assert!(!s.app.update.panel && !s.app.announce_update());
        assert!(!s
            .c
            .hits
            .iter()
            .any(|h| matches!(h.a.0, "update" | "updates")));
    }
    s.app.update.simulate("5.1.1");
    s.app.go(4);
    s.app.begin(0);
    assert!(!s.app.announce_update());
    s.app.go(0);
    s.app.journal = Some(String::new());
    assert!(!s.app.announce_update());
    s.app.journal = None;
    s.app.menu = Some(1);
    assert!(!s.app.announce_update());
    s.app.menu = None;
    assert!(s.app.announce_update());
    s.app.render(&mut s.c, &s.art);
    assert!(s.c.hits.iter().any(|h| h.a == ("continue", 0)));
    assert!(s.c.hits.iter().any(|h| h.a == ("update", 0)));
    s.act(("dismiss", 0));
    s.app.update.simulate("5.1.1");
    assert!(!s.app.announce_update() && !s.app.update.notice);
    assert!(s.app.update.ready().is_some());
    s.app.update.simulate("5.1.2");
    assert!(s.app.announce_update());
    unsafe {
        s.key(VK_TAB);
        s.app.render(&mut s.c, &s.art);
        assert_eq!(s.c.hits[s.c.focus].a, ("dismiss", 0));
        s.key(VK_ESCAPE);
    }
    assert!(!s.app.update.notice && !s.app.announce_update());
    s.app.update.cancel();
    assert!(s.app.update.ready().is_none());
    s.app.go(14);
    s.app.render(&mut s.c, &s.art);
    assert_eq!(
        s.c.hits.iter().any(|h| h.a == ("check", 0)),
        !cfg!(feature = "preview")
    );
}

#[test]
fn compact_controls_follow_dpi() {
    for (w, h, dpi) in [
        (840, 528, 96),
        (1024, 600, 120),
        (900, 1100, 144),
        (1280, 840, 96),
        (1920, 1017, 120),
        (2560, 1368, 96),
        (2560, 1368, 144),
        (3840, 2060, 192),
        (3440, 1152, 96),
    ] {
        let mut s = hover_state(w, h);
        let l = paint::Layout::at_dpi(w, h, dpi);
        s.c.layout = l;
        assert!(l.side <= 224 * dpi as i32 / 96 && l.side * 100 <= 18 * w);
        s.app.update.simulate("5.1.1");
        s.app.go(5);
        s.app.render(&mut s.c, &s.art);
        let controls: Vec<_> =
            s.c.hits
                .iter()
                .copied()
                .filter(|h| h.x < 221 || h.y < 80)
                .collect();
        for action in ["metro", "tempo", "monitor", "updates", "explore"] {
            assert!(controls.iter().any(|h| h.a.0 == action), "{action} missing");
        }
        for (i, a) in controls.iter().enumerate() {
            assert!(a.w > 0 && a.h > 0);
            let point = s.point(l.x(a.x + a.w / 2), l.y(a.y + a.h / 2));
            assert_eq!(s.target(point).unwrap().a, a.a);
            for b in &controls[i + 1..] {
                assert!(
                    a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y,
                    "{a:?} {b:?}"
                );
            }
        }
        let icon = s.c.hits.iter().find(|b| b.a.0 == "updates").unwrap();
        let pixels = l.x(icon.x + icon.w) - l.x(icon.x);
        assert!((25..=(44 * dpi as i32 / 96)).contains(&pixels));
        if w == 2560 && dpi == 96 {
            s.app.go(0);
            assert!(s.app.announce_update());
            render(&mut s.c, &s.app, &s.art, "desktop-notice");
        }
    }
}

#[test]
fn prompt_hover_never_highlights_controls_behind_it() {
    let frame = RECT {
        left: 0,
        top: 0,
        right: 1280,
        bottom: 840,
    };
    let mut s = hover_state(1280, 840);
    let screen = Canvas::screen(1280, 840);
    let mut full = Canvas::screen(1280, 840);
    s.app.go(5);
    s.app.update.simulate("5.1.1");
    assert!(s.app.announce_update());
    s.render_frame(frame, frame);
    unsafe {
        paint::present(screen.dc, s.c.dc, frame);
    }
    let controls = s.c.hits.clone();
    for act in [
        ("updates", 1),
        ("dismiss", 0),
        ("update", 0),
        ("shield", 0),
        ("menu", 0),
    ] {
        let b = controls.iter().find(|b| b.a == act).unwrap();
        let p = (b.x + b.w / 2, b.y + b.h / 2);
        assert_eq!(s.target(p).unwrap().a, act);
        hover_step(&mut s, &screen, &mut full, frame, p, false);
    }
    hover_step(&mut s, &screen, &mut full, frame, (-1, -1), false);
}

#[test]
fn monitor_ui() {
    for (w, h, dpi) in [
        (840, 528, 96),
        (1024, 600, 120),
        (1366, 720, 96),
        (1920, 1017, 120),
        (2560, 1368, 144),
    ] {
        let mut s = hover_state(w, h);
        let l = paint::Layout::at_dpi(w, h, dpi);
        s.c.layout = l;
        assert!(!s.app.monitor.active());
        s.app.update.simulate("5.1.1");
        render(&mut s.c, &s.app, &s.art, &format!("monitor-off-{w}"));
        let idle = *s.c.hits.iter().find(|h| h.a.0 == "monitor").unwrap();
        s.app.monitor.simulate();
        assert!(!s.app.announce_update());
        s.app.go(11);
        assert!(s.app.monitor.active() && s.app.monitor.ready && s.app.monitor.signal);
        assert!(s.app.mic.is_none());
        assert_eq!(s.app.monitor.volume(), 100);
        assert_eq!(s.app.monitor.label(), "100%");
        render(&mut s.c, &s.app, &s.art, &format!("monitor-on-{w}"));
        for hit in s.c.hits.iter().filter(|h| h.a.0.starts_with("monitor")) {
            if hit.a.0 == "monitor" {
                assert_eq!((idle.x, idle.y), (hit.x, hit.y));
            }
            assert!(hit.x > 221 && hit.w > 0 && hit.h > 0);
            for x in [hit.x + 3, hit.x + hit.w / 2, hit.x + hit.w - 3] {
                assert_eq!(s.target((x, hit.y + hit.h / 2)).unwrap().a, hit.a)
            }
        }
        for _ in 0..25 {
            s.app.act(("monitor_level", 1));
        }
        assert_eq!(s.app.monitor.volume(), 118);
        assert_eq!(s.app.monitor.label(), "+18 dB");
        render(&mut s.c, &s.app, &s.art, &format!("monitor-boost-{w}"));
        for _ in 0..27 {
            s.app.act(("monitor_level", -1));
        }
        assert_eq!(s.app.monitor.volume(), 0);
        s.app.go(5);
        assert!(s.app.monitor.active());
        unsafe {
            s.key(VK_ESCAPE);
        }
        assert_eq!(s.app.page, 5);
        assert!(!s.app.monitor.active());
        assert!(s.app.announce_update());
    }
}

#[test]
fn first_games_surfaces() {
    use games::*;
    for (w, h, n) in [(1366, 720, 6), (1024, 670, 4), (960, 920, 5)] {
        let mut s = hover_state(w, h);
        let a = &mut s.app;
        a.p["strings"] = n.into();
        let mut show = |a: &App, id: &str| {
            render(&mut s.c, a, &s.art, &format!("game-{n}-{id}"));
            for hit in &s.c.hits {
                if hit.a.0.starts_with("g_") || hit.a.0.starts_with("coach_") {
                    assert!(hit.y + hit.h < 800, "{id} {:?}", hit.a);
                    let center = (hit.x + hit.w / 2, hit.y + hit.h / 2);
                    assert_eq!(
                        s.c.hits.iter().rev().find(|h| h.has(center)).unwrap().a,
                        hit.a
                    );
                }
            }
        };
        a.go(1);
        show(a, "route");
        a.p["coach"]["introduced"] = true.into();
        a.route_progress(1);
        a.celebrate("¡Primera escucha!", "Ahora intenta tocar el ejemplo.");
        show(a, "guide");
        a.coach.clear();
        a.act(("g_hub", 0));
        show(a, "lobby");
        a.act(("g_mode", 1));
        show(a, "fast");
        a.act(("g_mode", 0));
        a.readonly = true;
        for k in 0..HUB {
            a.act(a.game_key(49 + k as u16).unwrap());
            let game = a.game.as_mut().unwrap();
            assert_eq!(game.kind, k);
            if k == ECHO {
                game.lit = Some(0);
            }
            if k == PAIRS {
                game.first = Some(1);
            }
            if k == TIME {
                game.beat = 0.25;
            }
            a.readonly = false;
            show(a, &format!("kind-{k}"));
            a.readonly = true;
            a.pause_game();
            assert_eq!(a.game.as_ref().unwrap().stage, Stage::Paused);
            a.act(("g_pause", 0));
            if k == FLY {
                a.act(("g_note", 28));
                assert_eq!(a.game.as_ref().unwrap().stage, Stage::Miss);
                show(a, "miss");
                for _ in 0..18 {
                    a.act(("g_next", 0));
                    if a.game.as_ref().unwrap().stage == Stage::Done {
                        break;
                    }
                    let m = a.game.as_ref().unwrap().target();
                    a.act(("g_note", m));
                }
                a.act(("g_next", 0));
                assert_eq!(a.game.as_ref().unwrap().stage, Stage::Done);
                a.readonly = false;
                show(a, "done");
                a.readonly = true;
                let restored = data::read(&data::export(&a.p)).unwrap();
                assert_eq!(
                    restored["firstGames"][&slot(n as usize, false, FLY)]["played"].n(),
                    1
                );
                assert_eq!(restored["done"].count(), 0);
                assert_eq!(restored["coach"]["steps"]["0"].n(), 1);
                a.act(("g_review", 0));
                let g = a.game.as_ref().unwrap();
                assert_eq!(g.target(), 33);
                assert!((6..=7).contains(&g.total));
            } else if k == MAP {
                a.act(("g_hint", 0));
                show(a, "hint");
                a.act(a.game_key(51).unwrap());
                assert_eq!(a.game.as_ref().unwrap().stage, Stage::Good);
            }
            a.act(("back", 0));
        }
        a.act(("g_exit", 0));
        assert!(a.game.is_none());
        for i in 0..24 {
            a.idx[1] = i;
            a.refresh_line();
            a.act(("g_hub", 0));
            assert_eq!(a.game.is_some(), i < 4);
            a.exit_games();
        }
    }
}

#[test]
fn first_games_focus_and_quiz() {
    let mut a = App::new(data::fresh());
    a.readonly = true;
    a.go(1);
    a.heard_example();
    a.act(("coach_play", 0));
    assert_eq!(a.game.as_ref().unwrap().kind, games::FLY);
    for _ in 0..10 {
        let m = a.game.as_ref().unwrap().target();
        a.act(("g_note", m));
        a.pause_game();
        assert_eq!(a.game.as_ref().unwrap().stage, games::Stage::Paused);
        a.act(("g_pause", 0));
    }
    assert_eq!(a.game.as_ref().unwrap().stage, games::Stage::Done);
    a.act(("g_quiz", 0));
    assert!(a.game.is_none());
    assert_eq!(a.quiz.as_ref().unwrap().kind, 1);
    assert_eq!(a.p["done"].count(), 0);
    for _ in 0..2 {
        a.answer(a.quiz.as_ref().unwrap().q.right as i32);
        a.advance();
    }
    assert_eq!(a.p["done"].count(), 1);
    assert!(a.coach.has_award());
    a.act(("continue", 0));
    assert_eq!(a.idx[1], 1);
    assert!(a.p["coach"]["introduced"].yes());
}

#[test]
fn independent_course_matrix() {
    let c = music::Course::new();
    let beats = [
        0, 16, 32, 8, 4, 4, 8, 4, 4, 16, 4, 4, 8, 4, 8, 4, 16, 16, 16, 4, 12, 4, 8, 16,
    ];
    let counts = [
        0, 16, 32, 8, 4, 4, 4, 5, 4, 15, 4, 4, 8, 4, 8, 4, 4, 4, 16, 4, 12, 4, 8, 16,
    ];
    for n in 4..=6 {
        for i in 0..24 {
            let l = practice::lesson(&c, i, n, 0, false);
            let length = if i == 0 {
                if n == 4 {
                    8
                } else {
                    12
                }
            } else {
                beats[i]
            };
            let notes = if i == 0 { n as usize * 2 } else { counts[i] };
            assert_eq!(
                l.notes.iter().filter(|&&m| m != 0).count(),
                notes,
                "lesson {}",
                i + 1
            );
            assert_eq!(l.len(), length as f32);
            assert_eq!(l.bars(), length / 4);
            assert_eq!(l.dur.len(), l.notes.len());
            assert_eq!(l.plan.spelling.len(), l.notes.len());
            assert_eq!(
                l.preview_len(true),
                if i == 1 || i == 2 { 4. } else { length as f32 }
            );
            for start in l.pages() {
                let (a, b) = l.window(start, usize::MAX);
                assert_eq!(a, start);
                assert_eq!(l.dur[a..b].iter().sum::<f32>() % 4., 0.);
                assert!(b - a <= 8);
            }
            if i == 2 {
                assert!(l.notes.iter().all(|&m| m == 33));
                assert_eq!(l.pages(), [0, 8, 16, 24]);
            }
            if i == 8 {
                assert_eq!(l.finger(3, n, false), "Re/5");
            }
            if i == 21 {
                assert_eq!(l.display(2, false), "Sol♯");
            }
            for lead in [0, 4] {
                let mut m = audio::Mixer::new(120, (lead + length) as f32, 80, [0; 3]);
                m.line(&l, lead as f32);
                let pcm = m.finish();
                let unit = audio::RATE / 2;
                assert_eq!(pcm.len(), (length + lead) * unit);
                assert!(pcm[..lead * unit].iter().all(|&v| v == 0));
                assert!(pcm[lead * unit..].iter().any(|v| *v != 0));
                assert_eq!(l.at(-0.5), usize::MAX);
                assert_eq!(l.at(length as f32 - 0.05), l.notes.len() - 1);
            }
        }
    }
}
#[test]
fn keys_keep_degree_rhythm_register() {
    let c = music::Course::new();
    for id in [16, 17, 22, 23] {
        let original = practice::lesson(&c, id, 4, 0, false);
        for k in 0..12 {
            let l = practice::lesson(&c, id, 4, k, false);
            assert_eq!(original.dur, l.dur);
            for (i, (&m, &base)) in l.notes.iter().zip(&original.notes).enumerate() {
                assert!((28..=56).contains(&m));
                assert_eq!((m - base).rem_euclid(12), k);
                let (p, alt) = l.plan.spelling[i];
                assert_eq!(
                    (music::BASE[(p + 4).rem_euclid(7) as usize] + alt).rem_euclid(12),
                    m % 12
                );
                assert!(alt.abs() <= 2);
            }
        }
    }
}
#[test]
fn lesson_banks_and_review_surfaces() {
    let mut s = hover_state(1280, SCREEN_H);
    let a = &mut s.app;
    a.readonly = true;
    a.p["strings"] = 6.into();
    a.go(1);
    a.act(("lesson", 2));
    render(&mut s.c, a, &s.art, "eight-bars");
    a.act(("tools", 0));
    render(&mut s.c, a, &s.art, "workshop");
    a.act(("route_record", 0));
    a.takes[0] = vec![11, 12];
    a.takes[1] = vec![21];
    a.idx[12] = 1;
    a.act(("return_course", 0));
    a.act(("lesson", 1));
    a.act(("route_record", 0));
    assert!(a.takes[0].is_empty() && a.takes[1].is_empty());
    assert!(a.pending());
    a.takes[0] = vec![33];
    a.act(("return_course", 0));
    a.act(("lesson", -1));
    a.act(("route_record", 0));
    assert_eq!(a.takes, [vec![11, 12], vec![21]]);
    assert_eq!(a.idx[12], 1);
    a.act(("details", 0));
    render(&mut s.c, a, &s.art, "takes");
    a.go(4);
    a.act(("reason", 0));
    render(&mut s.c, a, &s.art, "reason");
    for z in [1, 3, 0, 2, 1, 0, 1, 0] {
        a.act(("reason_answer", z));
        assert_eq!(a.study.correct, Some(true));
        a.act(("reason_next", 0));
    }
    assert!(a.study.tutor.is_none());
    assert!(a.coach.has_award());
    a.go(1);
    a.idx[1] = 18;
    a.refresh_line();
    a.act(("tools", 0));
    render(&mut s.c, a, &s.art, "modes");
    for z in [2, 1, 4, 3] {
        a.act(("mode_fret", z));
    }
    assert!(a.coach.has_award());
    a.go(4);
    a.act(("begin", 0));
    for _ in 0..10 {
        render(&mut s.c, a, &s.art, "speed");
        let idx = a.quiz.as_ref().unwrap().q.right;
        a.answer(idx as i32);
        a.advance();
    }
    assert!(a.quiz.as_ref().unwrap().finished);
}
#[test]
fn controls_have_names_and_keyboard_actions() {
    let mut s = hover_state(1280, SCREEN_H);
    s.app.readonly = true;
    s.app.go(1);
    s.app.render(&mut s.c, &s.art);
    for i in 0..s.c.hits.len() {
        assert!(!s.description(i).is_empty())
    }
    let i = s.c.hits.iter().position(|h| h.a == ("tools", 0)).unwrap();
    s.c.focus = i;
    assert_eq!(s.description(i), "Taller");
    unsafe {
        assert!(s.key(VK_SPACE));
    }
    assert!(s.app.study.panel);
}

#[test]
fn unplug_pauses_and_modes_stay_separate() {
    let mut a = App::new(data::fresh());
    a.readonly = true;
    a.go(1);
    a.monitor.ready = true;
    a.act(("coach_hx", 0));
    a.coach.follow.as_mut().unwrap().index = 2;
    a.monitor.ready = false;
    a.coach_tick();
    assert!(a.coach.follow.is_none());
    a.monitor.ready = true;
    a.act(("coach_hx", 0));
    assert_eq!(a.coach.follow.as_ref().unwrap().index, 2);
    a.act(("g_hub", 0));
    a.act(("g_blind", 0));
    a.act(("g_play", games::ECHO as i32));
    let g = a.game.as_mut().unwrap();
    assert!(g.blind && g.index().ends_with("-ear"));
    g.hx = true;
    a.monitor.ready = false;
    a.game_tick();
    assert_eq!(a.game.as_ref().unwrap().stage, games::Stage::Paused);
    for offset in [4, 8, 0] {
        a.act(("g_hub", 0));
        a.act(("g_zone", 0));
        a.act(("g_play", games::MAP as i32));
        let g = a.game.as_ref().unwrap();
        for &m in &g.targets {
            let (_, f) = g.position(m);
            assert!((offset + i32::from(offset > 0)..=offset + 4).contains(&f));
        }
    }
}
#[test]
fn study_time_ignores_background_and_teaches_with_two_rounds() {
    let mut a = App::new(data::fresh());
    a.readonly = true;
    a.go(4);
    a.idx[18] = 5;
    a.idx[4] = 0;
    for _ in 0..2 {
        a.act(("begin", 0));
        for _ in 0..10 {
            let r = a.quiz.as_ref().unwrap();
            let opt = r.q.right;
            a.answer(opt as i32);
            a.advance();
        }
        a.act(("back", 0));
    }
    assert!(a.speed_tip().contains("Ensayo dirigido"));
    assert_eq!(a.p["sessions"].arr()[0]["name"].s(), "Ensayo dirigido");
    assert_eq!(a.p["tones"][&a.f.to_string()]["right"].n(), 20);
    a.study.focused = false;
    a.study.track(false);
    a.study.account(&mut a.p);
    assert_eq!(a.p["seconds"][&data::date()].n(), 0);
}
#[test]
fn backbeat_drops_only_the_right_clicks() {
    let mut mix = audio::Mixer::new(60, 8., 70, [0; 3]);
    mix.pattern(8, 4, 2, 4);
    let pcm = mix.finish();
    let sounded: Vec<_> = pcm
        .chunks(audio::RATE)
        .map(|x| x.iter().any(|n| *n != 0))
        .collect();
    assert_eq!(sounded, [true, true, true, true, false, true, false, true]);
}
#[test]
fn home_controls_and_motion() {
    let art = Art::new();
    for (w, h) in [(900, 1100), (1366, 681)] {
        let mut d = Canvas::screen(w, h);
        let mut a = App::new(data::fresh());
        a.readonly = true;
        a.p["reduce"] = false.into();
        a.entry = Instant::now();
        a.page_entered = a.entry;
        a.render(&mut d, &art);
        let hits = d.hits.clone();
        a.page_entered -= std::time::Duration::from_secs(1);
        a.entry = a.page_entered;
        a.render(&mut d, &art);
        assert_eq!(hits, d.hits);
        let last = d.pixels().to_vec();
        a.p["reduce"] = true.into();
        a.entry = Instant::now();
        a.page_entered = a.entry;
        a.render(&mut d, &art);
        assert_eq!(hits, d.hits);
        assert!(
            d.pixels() == last,
            "Reduced motion must equal the settled frame"
        );
        let actions: Vec<_> = hits
            .iter()
            .filter(|hit| hit.x >= 257 && hit.y >= 480 && hit.y < 645)
            .map(|hit| hit.a)
            .collect();
        assert_eq!(actions, [("go", 3), ("go", 5), ("go", 9), ("begin", 3)]);
        a.act(actions[0]);
        assert_eq!(app::PAGES[a.page], "Armaduras");
    }
}

#[test]
fn progress_offers_practice_only_when_review_queue_is_empty() {
    let art = Art::new();
    let mut d = Canvas::screen(1280, SCREEN_H);
    let mut a = App::new(data::fresh());
    a.readonly = true;
    for kind in [3, 5] {
        if kind == 5 {
            a.p["study"][&app::studyid(0)]["due"] = data::date().into();
        }
        a.go(13);
        a.render(&mut d, &art);
        let primary = d.hits.iter().find(|hit| hit.a.0 == "begin").unwrap().a;
        assert_eq!(primary, ("begin", kind));
        a.act(primary);
        let quiz = a.quiz.as_ref().unwrap();
        assert_eq!(quiz.count, if kind == 3 { 10 } else { 1 });
    }
}

#[test]
fn big_targets_and_route_order() {
    for dpi in [96, 144, 192] {
        let mut s = hover_state(840, 528);
        s.c.layout = paint::Layout::at_dpi(840, 528, dpi);
        for page in [0, 1, 4, 11] {
            s.app.go(page);
            s.app.render(&mut s.c, &s.art);
            if page == 1 {
                s.c.focus = usize::MAX;
                s.tab(false);
                assert_eq!(s.c.hits[s.c.focus].a, ("lesson", -1));
                let first = s.c.focus;
                s.tab(false);
                s.tab(true);
                assert_eq!(s.c.focus, first);
            }
            let acts =
                s.c.hits
                    .iter()
                    .filter(|h| h.a.0 != "expand")
                    .map(|h| h.a)
                    .collect::<Vec<_>>();
            let mut large = vec![];
            for i in 0..acts.len().div_ceil(10) {
                s.app.render(&mut s.c, &s.art);
                s.app.large = Some(i);
                s.expanded();
                for h in &s.c.hits {
                    let l = s.c.layout;
                    let min = 24 * dpi as i32 / 96;
                    assert!(
                        l.y(h.y + h.h) - l.y(h.y) >= min && l.x(h.x + h.w) - l.x(h.x) >= min,
                        "{:?} {dpi}",
                        h.a
                    );
                    large.push(h.a)
                }
            }
            for a in acts {
                assert!(large.contains(&a), "{a:?}")
            }
            s.app.large = None;
        }
    }
}
#[test]
fn release_screens_and_frame_budget() {
    let mut s = hover_state(1280, 840);
    let a = &mut s.app;
    a.go(1);
    render(&mut s.c, a, &s.art, "ruta420");
    assert_eq!(
        s.c.labels
            .iter()
            .filter(|n| n.as_str() == "Escuchar ejemplo")
            .count(),
        1
    );
    a.act(("score_note", 2));
    render(&mut s.c, a, &s.art, "posicion420");
    a.act(("stand", 0));
    render(&mut s.c, a, &s.art, "atril420");
    a.act(("back", 0));
    a.act(("mask", 0));
    render(&mut s.c, a, &s.art, "trastes420");
    a.go(4);
    a.idx[4] = 4;
    a.idx[18] = 5;
    a.begin(0);
    render(&mut s.c, a, &s.art, "do420");
    a.go(6);
    a.act(("fifth", 6));
    render(&mut s.c, a, &s.art, "diapason420");
    a.go(8);
    render(&mut s.c, a, &s.art, "banda420");
    a.act(("trio_mode", 1));
    assert!(a.combo.mine);
    a.act(("extra", 0));
    a.act(("trio_tone", 0));
    assert!(a.combo.sax);
    render(&mut s.c, a, &s.art, "mezcla440");
    a.act(("extra", 0));
    a.act(("trio_mode", 0));
    assert!(!a.combo.mine);
    a.act(("feel", -1));
    assert_eq!(a.idx[15], 9);
    a.act(("form", 1));
    render(&mut s.c, a, &s.art, "menor440");
    a.study.band_training = true;
    render(&mut s.c, a, &s.art, "reto420");
    a.go(11);
    a.say("Comprueba tu entrada y pulsa Grabar.");
    render(&mut s.c, a, &s.art, "aviso420");
    assert!(s.c.hits.iter().any(|h| h.a == ("rec", 0)));
    assert!(!s.c.hits.iter().any(|h| h.a.0 == "wav"));
    let more = s.c.hits.iter().find(|h| h.a.0 == "extra").unwrap().a;
    a.act(more);
    render(&mut s.c, a, &s.art, "audio-options");
    assert!(!s
        .c
        .hits
        .iter()
        .any(|h| matches!(h.a.0, "save_all" | "wav" | "take")));
    for action in ["rec", "details", "cal"] {
        let h = s.c.hits.iter().find(|h| h.a.0 == action).unwrap();
        assert!(h.y + h.h < 799)
    }
    if std::env::var_os("PULSO_QA").is_none() {
        return;
    }
    for phase in 0..3 {
        let mut samples = vec![];
        for i in 0..60 {
            if phase == 1 {
                a.go(i % 16)
            } else if i == 0 {
                a.go(if phase == 0 { 0 } else { 11 })
            }
            if phase == 2 {
                a.live = true;
                a.takes[0] = vec![300; audio::RATE * 2 + i * 160];
            }
            let now = Instant::now();
            a.render(&mut s.c, &s.art);
            samples.push(now.elapsed().as_micros());
        }
        samples.sort_unstable();
        println!(
            "P45 paint-only 1280x840 phase={phase} n=60 p95_us={}",
            samples[56]
        );
    }
}

#[test]
fn practice_options_are_reversible_without_moving_the_score() {
    for (width, height, dpi) in [
        (840, 528, 96),
        (1280, 840, 96),
        (1920, 1080, 144),
        (950, 1100, 144),
    ] {
        let mut s = hover_state(width, height);
        s.c.layout = paint::Layout::at_dpi(width, height, dpi);
        let frame = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        for page in [1, 2, 5] {
            s.app.go(page);
            s.app.study.options = false;
            s.c.focus = usize::MAX;
            s.render_frame(frame, frame);
            let place = |s: &State, id: &str| {
                s.c.hits
                    .iter()
                    .filter(|h| h.a.0 == id)
                    .map(|h| (h.x, h.y, h.w, h.h))
                    .collect::<Vec<_>>()
            };
            let notes = place(&s, "score_note");
            let options = place(&s, "options");
            assert_eq!(options.len(), 1);
            if page == 1 {
                assert!(!notes.is_empty());
            }
            assert!(place(&s, "click").is_empty());
            let primary = if page == 1 { "coach_intro" } else { "line" };
            let play = place(&s, primary)[0];
            s.c.focus = s.c.hits.iter().position(|h| h.a.0 == "options").unwrap();
            assert!(unsafe { s.key(VK_RETURN) });
            s.render_frame(frame, frame);
            assert_eq!(s.c.hits[s.c.focus].a, ("click", 0));
            assert_eq!(place(&s, "options"), options);
            assert_eq!(place(&s, "score_note"), notes);
            assert_eq!(place(&s, primary)[0], play);
            for id in ["click", "repeat", "mask", "options"] {
                assert_eq!(place(&s, id).len(), 1);
            }
            assert_eq!(!place(&s, "tabs").is_empty(), page == 5);
            assert_eq!(!place(&s, "full_bar").is_empty(), page == 1);
            let old = s.app.click;
            assert!(unsafe { s.key(VK_SPACE) });
            s.render_frame(frame, frame);
            assert_ne!(s.app.click, old);
            s.app.monitor.simulate();
            assert!(unsafe { s.key(VK_ESCAPE) });
            s.render_frame(frame, frame);
            assert!(s.app.monitor.active());
            assert_eq!(s.c.hits[s.c.focus].a, ("options", 0));
            assert_eq!(place(&s, "options"), options);
            assert!(place(&s, "click").is_empty());
            assert_ne!(s.app.click, old);
            s.app.act(("monitor", 0));
            s.act(("options", 0));
            assert!(s.app.study.options);
            s.app.go(0);
            assert!(!s.app.study.options);
        }
    }
}

#[test]
fn compact_actions_have_unique_targets_and_names() {
    for (w, h, dpi) in [
        (840, 528, 96),
        (1024, 600, 120),
        (1280, 840, 96),
        (1366, 720, 96),
        (1920, 1080, 144),
        (900, 1100, 144),
    ] {
        let mut s = hover_state(w, h);
        let l = paint::Layout::at_dpi(w, h, dpi);
        s.c.layout = l;
        for page in 0..16 {
            s.app.go(page);
            for (options, extra) in [(false, false), (true, false), (false, true)] {
                if extra && !matches!(page, 2 | 4 | 8 | 11 | 12 | 14) {
                    continue;
                }
                s.app.extra = extra;
                if options && !matches!(page, 1 | 2 | 5) {
                    continue;
                }
                s.app.study.options = options;
                s.app.render(&mut s.c, &s.art);
                for (i, hit) in s.c.hits.iter().enumerate() {
                    if hit.x < 221 || hit.y < 80 || hit.y >= 795 {
                        continue;
                    }
                    assert!(!s.description(i).is_empty(), "{page} {:?}", hit.a);
                    for x in [hit.x + 3, hit.x + hit.w / 2, hit.x + hit.w - 3] {
                        let p = s.point(l.x(x), l.y(hit.y + hit.h / 2));
                        assert_eq!(
                            s.target(p).map(|b| b.a),
                            Some(hit.a),
                            "{page} {w} {:?}",
                            hit.a
                        );
                    }
                }
                if extra && w == 1280 {
                    render(&mut s.c, &s.app, &s.art, &format!("extras-{page}"));
                }
                if options && matches!(w, 840 | 1280) {
                    render(&mut s.c, &s.app, &s.art, &format!("options-{page}-{w}"));
                }
            }
        }
    }
}

#[test]
fn compact_navigation_reaches_every_page() {
    for (w, h, dpi) in [
        (840, 528, 96),
        (1280, 840, 96),
        (900, 1100, 144),
        (1366, 720, 144),
    ] {
        let mut s = hover_state(w, h);
        s.c.layout = paint::Layout::at_dpi(w, h, dpi);
        s.app.go(1);
        s.app.render(&mut s.c, &s.art);
        let mut found = vec![];
        for expected in [6, 12] {
            let nav: Vec<_> = s.c.hits.iter().copied().filter(|h| h.x < 221).collect();
            assert_eq!(nav.len(), expected + 2);
            for action in ["theme", "find"] {
                assert!(nav.iter().any(|h| h.a.0 == action))
            }
            for hit in nav {
                let px = s.c.layout.x(hit.x + hit.w / 2);
                let py = s.c.layout.y(hit.y + hit.h / 2);
                assert!(px < w && py < h);
                assert_eq!(s.target(s.point(px, py)).map(|b| b.a), Some(hit.a));
                if hit.a.0 == "go" {
                    found.push(hit.a.1);
                }
            }
            if expected == 6 {
                assert_eq!(found, [0, 1, 11, 13, 14]);
                let visible = |a: Act| s.c.hits.iter().any(|h| h.a == a);
                assert_eq!(
                    s.c.hits
                        .iter()
                        .filter(|h| h.x >= 221 && h.y >= 601 && h.y < 660)
                        .count(),
                    3
                );
                for secondary in [
                    ("coach_hx", 0),
                    ("g_hub", 0),
                    ("stand", 0),
                    ("route_record", 0),
                    ("begin", 1),
                ] {
                    assert!(!visible(secondary), "{secondary:?}");
                }
                s.act(("explore", 0));
                render(&mut s.c, &s.app, &s.art, &format!("explorar-{w}"));
            }
        }
        found.sort_unstable();
        assert_eq!(found, (0..16).collect::<Vec<_>>());
        assert!(unsafe { s.key(VK_ESCAPE) });
        assert!(!s.app.explore);
        s.act(("options", 0));
        s.app.render(&mut s.c, &s.art);
        for secondary in [
            ("coach_hx", 0),
            ("g_hub", 0),
            ("stand", 0),
            ("route_record", 0),
            ("begin", 1),
        ] {
            assert!(s.c.hits.iter().any(|h| h.a == secondary), "{secondary:?}");
        }
        s.app.readonly = true;
        s.act(("explore", 0));
        s.act(("go", 9));
        assert!(!s.app.explore && !s.app.study.options && !s.app.extra);
        assert_eq!(s.app.page, 9);
    }
}
#[test]
fn take_controls_follow_the_current_slot_and_lock_while_recording() {
    let mut s = hover_state(1280, 840);
    s.app.go(11);
    s.app.takes[0] = vec![2600; 1000];
    let has = |s: &State, k: &str| s.c.hits.iter().any(|h| h.a.0 == k);
    s.app.render(&mut s.c, &s.art);
    assert!(has(&s, "take") && has(&s, "wav") && !has(&s, "details"));
    s.act(("slot", 1));
    s.app.render(&mut s.c, &s.art);
    assert!(!has(&s, "take") && !has(&s, "wav"));
    s.act(("extra", 0));
    s.app.render(&mut s.c, &s.art);
    assert!(has(&s, "cal") && has(&s, "save_all") && !has(&s, "wav"));
    assert!(unsafe { s.key(VK_ESCAPE) });
    s.app.live = true;
    s.app.render(&mut s.c, &s.art);
    assert!(has(&s, "rec"));
    for name in [
        "tune", "device", "slot", "menu", "choose", "take", "wav", "extra",
    ] {
        assert!(!has(&s, name), "{name}");
    }
    for a in [("slot", 0), ("menu", 0), ("choose", 3), ("device", 1)] {
        s.app.act(a);
    }
    assert!(s.app.live && s.app.menu.is_none());
    assert_eq!(s.app.idx[12], 1);
    assert_eq!(s.app.takes[0].len(), 1000);
    s.app.live = false;
}
#[test]
fn transitions_respect_reduced_motion_and_performance_mode() {
    let mut s = hover_state(840, 528);
    let frame = RECT {
        left: 0,
        top: 0,
        right: 840,
        bottom: 528,
    };
    s.app.go(1);
    s.render_frame(frame, frame);
    s.act(("options", 0));
    assert!(!s.c.motion.blending());
    s.app.p["reduce"] = false.into();
    s.render_frame(frame, frame);
    s.act(("options", 0));
    assert!(s.c.motion.blending());
    s.render_frame(frame, frame);
    assert!(s.c.hits.iter().any(|h| h.a == ("options", 0)));
    assert!(!s.c.hits.iter().any(|h| h.a == ("click", 0)));
    s.app.p["reduce"] = true.into();
    s.render_frame(frame, frame);
    assert!(!s.c.motion.blending());
    s.app.p["reduce"] = false.into();
    s.app.live = true;
    s.act(("explore", 0));
    assert!(!s.c.motion.blending());
    s.app.live = false;
}
#[test]
fn untimed_question_stops_repainting_but_flash_and_timer_expire() {
    let mut a = App::new(data::fresh());
    a.readonly = true;
    a.p["reduce"] = true.into();
    a.p["mental"] = false.into();
    a.go(4);
    a.idx[4] = 4;
    a.idx[19] = 0;
    a.idx[20] = 0;
    a.begin(0);
    a.wait_ms = 0;
    a.quiz.as_mut().unwrap().q.audio.clear();
    assert!(!a.tick());
    a.idx[20] = 6;
    a.entry -= std::time::Duration::from_secs(2);
    assert!(a.tick());
    assert!(!a.tick());
    a.idx[19] = 6;
    assert!(a.tick());
    assert_eq!(a.quiz.as_ref().unwrap().answer, Some(-1));
}

// Exercise the Windows compositor at fixed timestamps, independent of CI speed.
#[test]
fn navigation_fades_commit_the_new_frame() {
    let mut s = hover_state(1280, 840);
    s.app.p["reduce"] = false.into();
    s.app.go(0);
    s.app.entry -= std::time::Duration::from_secs(2);
    s.app.page_entered = s.app.entry;
    s.app.render(&mut s.c, &s.art);
    let film = std::env::var_os("PULSO_CAPTURE_MOTION").is_some();
    if film {
        capture(&s.c, "motion-0-0");
    }
    for (i, act) in [
        ("go", 1),
        ("options", 0),
        ("options", 0),
        ("explore", 0),
        ("go", 5),
    ]
    .into_iter()
    .enumerate()
    {
        assert!(s.c.hits.iter().any(|h| h.a == act));
        s.act(act);
        assert!(s.c.motion.blending());
        let mut targets = None;
        for step in 0..=10 {
            if !film && !matches!(step, 0 | 4 | 9 | 10) {
                continue;
            }
            s.app.render(&mut s.c, &s.art);
            assert_eq!(*targets.get_or_insert_with(|| s.c.hits.clone()), s.c.hits);
            let target = s.c.pixels().to_owned();
            s.c.motion.blend_at(s.c.dc, step as f32 / 60.);
            assert_eq!(
                s.c.pixels() == target,
                step == 10,
                "target at {act:?} {step}"
            );
            if film {
                capture(&s.c, &format!("motion-{}-{step}", i + 1));
            }
        }
        assert!(!s.c.motion.blending());
    }
}

#[test]
fn catalogue_filter_saved_items_and_navigation() {
    let mut a = App::new(data::fresh());
    a.readonly = true;
    a.act(("find", 0));
    let type_in = |a: &mut App, s: &str| {
        for ch in s.chars() {
            a.finder.input(ch, &a.p)
        }
    };
    type_in(&mut a, "aire cuerdas");
    a.act(("find_all", 0));
    a.act(("find_save", 0));
    assert!(a.p["practiceList"].arr().contains(&data::V::from("1-1")));
    a.act(("find_top", 0));
    assert_eq!((a.page, a.idx[1]), (1, 0));
    a.act(("find", 0));
    type_in(&mut a, "A-012");
    a.act(("find_top", 0));
    assert_eq!((a.page, a.idx[2]), (2, 11));
    a.act(("find", 0));
    type_in(&mut a, "oido");
    a.act(("find_top", 0));
    assert_eq!(a.page, 9);
    a.act(("find", 0));
    a.act(("find_mode", 0));
    a.act(("find_all", 0));
    a.act(("find_save", 0));
    assert!(a.p["practiceList"].arr().is_empty());
    a.act(("find_exit", 0));
    a.live = true;
    a.act(("find", 0));
    assert!(!a.finder.open);
}
#[test]
fn appearance_switch_keeps_hit_targets_and_restore() {
    let art = Art::new();
    let mut d = Canvas::screen(1280, 840);
    let mut a = App::new(data::fresh());
    a.readonly = true;
    a.p["reduce"] = true.into();
    a.render(&mut d, &art);
    let h = d.hits.clone();
    capture(&d, "home-light");
    let light = d.pixels().to_vec();
    a.act(("theme", 0));
    a.render(&mut d, &art);
    assert_eq!(h, d.hits);
    capture(&d, "home-dark");
    assert!(d.pixels() != light);
    a.act(("theme", 0));
    a.render(&mut d, &art);
    assert!(d.pixels() == light);
    a.act(("find", 0));
    a.render(&mut d, &art);
    capture(&d, "search-light");
    assert_eq!(d.hits.iter().filter(|h| h.a.0 == "find_open").count(), 7);
}

// Opt-in pacing check on a real Win32 timer. Draw into a second DIB to
// exercise the blit without touching the user's visible window or profile.
#[test]
fn windows_frame_pacing() {
    if std::env::var_os("PULSO_PACING").is_none() {
        return;
    }
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let host = CreateWindowExW(
            0,
            wide("STATIC").as_ptr(),
            null(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        assert!(!host.is_null());
        let tick = SetTimer(host, 1, 16, None);
        assert_ne!(tick, 0);
        for (w, h) in [(1280, 840), (2560, 1360)] {
            let mut s = hover_state(w, h);
            s.app.p["reduce"] = false.into();
            s.app.readonly = true;
            let screen = Canvas::screen(w, h);
            let frame = RECT {
                left: 0,
                top: 0,
                right: w,
                bottom: h,
            };
            s.render_frame(frame, frame);
            for scene in ["menu", "inicio", "ruta", "cambio"] {
                let mut stamps = Vec::new();
                let mut cost = Vec::new();
                s.app.go(usize::from(scene == "ruta"));
                s.render_frame(frame, frame);
                let nav = *s.c.hits.iter().find(|h| h.a == ("go", 1)).unwrap();
                let mut msg = MSG::default();
                let mut clock = clock::Clock::new();
                for n in 0..66 {
                    loop {
                        assert!(clock.message(host, &mut msg, true));
                        if msg.message == WM_TIMER {
                            break;
                        }
                        DispatchMessageW(&msg);
                    }
                    let t = Instant::now();
                    let dirty = if scene == "menu" {
                        if n % 6 == 0 {
                            let on = n % 12 == 0;
                            s.c.cursor = if on { (nav.x + 8, nav.y + 8) } else { (-1, -1) };
                            s.c.motion.hover(nav, on)
                        }
                        s.c.motion.hover_damage(|_| {});
                        paint::damage(s.c.layout, nav)
                    } else {
                        if scene == "cambio" && n % 10 == 0 {
                            s.act(("go", if n % 20 == 0 { 1 } else { 0 }))
                        }
                        frame
                    };
                    s.render_frame(frame, dirty);
                    paint::present(screen.dc, s.c.dc, dirty);
                    GdiFlush();
                    if n >= 5 {
                        stamps.push(Instant::now());
                        cost.push(t.elapsed().as_micros());
                    }
                }
                cost.sort_unstable();
                let elapsed = stamps
                    .last()
                    .unwrap()
                    .duration_since(stamps[0])
                    .as_secs_f64();
                println!(
                    "FPS {w}x{h} {scene} fps={:.1} median={:.2}ms p95={:.2}ms",
                    60. / elapsed,
                    cost[30] as f64 / 1000.,
                    cost[57] as f64 / 1000.
                );
            }
        }
        KillTimer(host, tick);
        DestroyWindow(host);
    }
}

#[test]
fn cached_cover_matches_first_paint_across_themes() {
    let mut s = hover_state(1317, 847);
    for dark in [true, false, true] {
        s.app.p["dark"] = dark.into();
        s.app.render(&mut s.c, &s.art);
        let mut fresh = Canvas::screen(1317, 847);
        s.app.render(&mut fresh, &s.art);
        let before = fresh.pixels();
        s.app.render(&mut s.c, &s.art);
        let after = s.c.pixels();
        assert!(
            before == after,
            "the cache must not include animated content or change edges"
        );
    }
}

// Opt-in Win32 integration test, exercising the actual paint and timer handlers.
// Runs alone on an off-screen window with a fresh, non-persistent profile.
#[test]
fn windows_frame_window() {
    if std::env::var_os("PULSO_PACING").is_none() {
        return;
    }
    unsafe extern "system" fn sample(h: HWND, m: u32, w: usize, l: isize) -> isize {
        if m == WM_CLOSE || m == WM_DESTROY {
            return 0;
        }
        window(h, m, w, l)
    }
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let class = wide("Pulso.QA.Frame");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(sample),
            hInstance: GetModuleHandleW(null()),
            lpszClassName: class.as_ptr(),
            style: CS_HREDRAW | CS_VREDRAW,
            ..Default::default()
        };
        assert_ne!(RegisterClassW(&wc), 0);
        let h = CreateWindowExW(
            WS_EX_NOACTIVATE,
            class.as_ptr(),
            wide("Pulso · QA").as_ptr(),
            WS_OVERLAPPEDWINDOW,
            -14500,
            0,
            2576,
            1399,
            null_mut(),
            null_mut(),
            wc.hInstance,
            null(),
        );
        assert!(!h.is_null());
        SetWindowPos(
            h,
            null_mut(),
            -14500,
            0,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER | SWP_SHOWWINDOW,
        );
        std::thread::sleep(std::time::Duration::from_millis(90));
        let mut info = TITLEBARINFOEX {
            cbSize: std::mem::size_of::<TITLEBARINFOEX>() as u32,
            ..Default::default()
        };
        SendMessageW(h, WM_GETTITLEBARINFOEX, 0, &mut info as *mut _ as isize);
        let mut s = hover_state(1280, 840);
        s.app.p["reduce"] = false.into();
        s.app.p["manualUpdates"] = true.into();
        s.app.p["dark"] = true.into();
        s.app.window = h;
        s.app.readonly = true;
        s.app.go(0);
        STATE.with(|slot| slot.replace(Some(s)));
        caption::enable(h);
        let mut c = RECT::default();
        GetClientRect(h, &mut c);
        let mut origin = POINT::default();
        ClientToScreen(h, &mut origin);
        let offset = caption::height(h);
        let bar = caption::geometry(h).unwrap();
        println!(
            "content {}x{} caption {} dpi {} origin {} {}",
            c.right,
            c.bottom - offset,
            offset,
            GetDpiForWindow(h),
            origin.x,
            origin.y
        );
        let pack = |x: i32, y: i32| ((y as isize) << 16) | (x as u16 as isize);
        let hit = |x, y| SendMessageW(h, WM_NCHITTEST, 0, pack(x + origin.x, y + origin.y)) as u32;
        for (i, b) in bar.buttons.iter().enumerate() {
            let orig = info.rgrect[[2, 3, 5][i]];
            println!(
                "button {i}: orig={}..{} y={}..{}, new={}..{} y={}..{}",
                orig.left - origin.x,
                orig.right - origin.x,
                orig.top - origin.y,
                orig.bottom - origin.y,
                b.left,
                b.right,
                b.top,
                b.bottom
            );
            if GetDpiForWindow(h) == 96 && orig.right - orig.left >= 36 {
                assert_eq!(
                    (b.left, b.right, b.top, b.bottom),
                    (
                        orig.left - origin.x,
                        orig.right - origin.x,
                        orig.top - origin.y,
                        orig.bottom - origin.y
                    )
                );
            }
            let id = [HTMINBUTTON, HTMAXBUTTON, HTCLOSE][i];
            for (x, y) in [
                (b.left, b.top),
                (b.right - 1, b.bottom - 1),
                ((b.left + b.right) / 2, offset / 2),
            ] {
                assert_eq!(hit(x, y), id);
            }
            assert_eq!(hit(b.left, b.bottom), HTCLIENT);
        }
        assert_eq!(hit(c.right / 2, offset / 2), HTCAPTION);
        assert_eq!(hit(c.right / 2, 0), HTTOP);
        assert_eq!(hit(c.right / 2, offset + 1), HTCLIENT);
        let mut msg = MSG::default();
        let timer = SetTimer(h, 1, 16, None);
        SendMessageW(h, WM_KEYDOWN, VK_F8 as usize, 0);
        InvalidateRect(h, null(), 0);
        UpdateWindow(h);
        for (page, label) in [(0, "inicio"), (1, "ruta"), (0, "regreso")] {
            STATE.with(|v| {
                let mut a = v.borrow_mut();
                let s = a.as_mut().unwrap();
                s.act(("go", page as i32));
                s.app.entry = Instant::now();
                s.app.page_entered = s.app.entry;
            });
            InvalidateRect(h, null(), 0);
            UpdateWindow(h);
            let mut clock = clock::Clock::new();
            let mut times = vec![];
            let start = Instant::now();
            while start.elapsed().as_millis() < 530 {
                assert!(clock.message(h, &mut msg, true));
                let mut dirty = RECT::default();
                let body = msg.message == WM_PAINT
                    && GetUpdateRect(h, &mut dirty, 0) != 0
                    && dirty.bottom > offset;
                DispatchMessageW(&msg);
                if body {
                    GdiFlush();
                    times.push(start.elapsed().as_secs_f64());
                }
            }
            assert!(times.len() >= 3, "no body paint");
            let mut ms: Vec<_> = times.windows(2).map(|t| (t[1] - t[0]) * 1000.).collect();
            ms.sort_by(f64::total_cmp);
            println!(
                "Win32 {label} {} frames {:.1} fps p95 {:.1}ms",
                times.len(),
                ms.len() as f64 / (times.last().unwrap() - times[0]),
                ms[ms.len() * 95 / 100]
            );
        }
        KillTimer(h, timer);
        let screen = Canvas::screen(c.right, c.bottom);
        STATE.with(|slot| {
            let mut a = slot.borrow_mut();
            let s = a.as_mut().unwrap();
            assert_eq!(s.c.h, c.bottom - offset);
            s.app.readonly = false; // Render only. No ticks or persistence in this block.
            for theme in [true, false] {
                s.app.p["dark"] = theme.into();
                s.app.render(&mut s.c, &s.art);
                caption::paint(h, screen.dc, s.app.page, theme);
                BitBlt(screen.dc, 0, offset, c.right, s.c.h, s.c.dc, 0, 0, SRCCOPY);
                capture(&screen, if theme { "ventana431" } else { "clara431" });
            }
            s.app.readonly = true;
            let btn = s.c.hits.iter().find(|b| b.a == ("theme", 0)).unwrap();
            let x = s.c.layout.x(btn.x + btn.w / 2);
            let y = s.c.layout.y(btn.y + btn.h / 2);
            s.track(pack(x, y + offset));
            assert_eq!(s.hit(), Some(("theme", 0)));
        });
        for (i, b) in bar.buttons.iter().enumerate() {
            let id = [HTMINBUTTON, HTMAXBUTTON, HTCLOSE][i];
            for inside in [true, false] {
                let x = (b.left + b.right) / 2;
                let y = (b.top + b.bottom) / 2;
                SendMessageW(
                    h,
                    WM_NCLBUTTONDOWN,
                    id as usize,
                    pack(origin.x + x, origin.y + y),
                );
                SendMessageW(
                    h,
                    WM_LBUTTONUP,
                    0,
                    pack(x, if inside { y } else { offset + 25 }),
                );
                let queued =
                    PeekMessageW(&mut msg, h, WM_SYSCOMMAND, WM_SYSCOMMAND, PM_REMOVE) != 0;
                assert_eq!(queued, inside);
                if inside {
                    assert_eq!(msg.wParam, [SC_MINIMIZE, SC_MAXIMIZE, SC_CLOSE][i] as usize);
                }
            }
        }
        drop(screen);
        caption::message(h, WM_DESTROY, 0, 0);
        STATE.with(|slot| slot.replace(None));
        automation::clear();
        DestroyWindow(h);
        // Probe a maximized window separately, including the screen corner.
        let z = CreateWindowExW(
            WS_EX_NOACTIVATE,
            class.as_ptr(),
            wide("Pulso · QA Zoom").as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_MAXIMIZE,
            -14500,
            0,
            2576,
            1399,
            null_mut(),
            null_mut(),
            wc.hInstance,
            null(),
        );
        assert!(!z.is_null());
        SetWindowPos(
            z,
            null_mut(),
            -14500,
            -8,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER | SWP_SHOWWINDOW,
        );
        std::thread::sleep(std::time::Duration::from_millis(90));
        assert_ne!(IsZoomed(z), 0);
        SendMessageW(z, WM_GETTITLEBARINFOEX, 0, &mut info as *mut _ as isize);
        let mut old_origin = POINT::default();
        ClientToScreen(z, &mut old_origin);
        let mut old_win = RECT::default();
        GetWindowRect(z, &mut old_win);
        old_origin.y = old_win.top
            + GetSystemMetricsForDpi(SM_CYSIZEFRAME, GetDpiForWindow(z))
            + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, GetDpiForWindow(z));
        caption::enable(z);
        origin = POINT::default();
        ClientToScreen(z, &mut origin);
        let bar = caption::geometry(z).unwrap();
        GetClientRect(z, &mut c);
        for (i, b) in bar.buttons.iter().enumerate() {
            let orig = info.rgrect[[2, 3, 5][i]];
            println!(
                "zoom {i}: orig={}..{} y={}..{}, new={}..{} y={}..{}",
                orig.left - old_origin.x,
                orig.right - old_origin.x,
                orig.top - old_origin.y,
                orig.bottom - old_origin.y,
                b.left,
                b.right,
                b.top,
                b.bottom
            );
            let id = [HTMINBUTTON, HTMAXBUTTON, HTCLOSE][i];
            if GetDpiForWindow(z) == 96 && orig.right - orig.left >= 36 {
                assert_eq!(
                    (b.left, b.right, b.top, b.bottom),
                    (
                        orig.left - old_origin.x,
                        (orig.right - old_origin.x).min(c.right),
                        (orig.top - old_origin.y).max(0),
                        orig.bottom - old_origin.y
                    )
                );
            }
            assert_eq!(
                SendMessageW(z, WM_NCHITTEST, 0, pack(origin.x + b.right - 1, origin.y)) as u32,
                id
            );
        }
        caption::command(z, HTMAXBUTTON);
        assert_ne!(
            PeekMessageW(&mut msg, z, WM_SYSCOMMAND, WM_SYSCOMMAND, PM_REMOVE),
            0
        );
        assert_eq!(msg.wParam, SC_RESTORE as usize);
        caption::message(z, WM_DESTROY, 0, 0);
        DestroyWindow(z);
        UnregisterClassW(class.as_ptr(), wc.hInstance);
    }
}
