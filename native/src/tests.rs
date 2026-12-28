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
        assert!(d.hits.len() > 15);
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
        let rows = s.c.hits[..app::PAGES.len()].to_vec();
        for h in rows {
            hover_step(
                &mut s,
                &screen,
                &mut reference,
                frame,
                (h.x + 35, h.y + h.h / 2),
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
            s.app.update.simulate("4.1.0");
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
    s.app.update.simulate("4.1.0");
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
    s.app.update.simulate("4.1.0");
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
    s.app.update.simulate("4.1.0");
    assert!(!s.app.announce_update() && !s.app.update.notice);
    assert!(s.app.update.ready().is_some());
    s.app.update.simulate("4.1.1");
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
    assert!(s.c.hits.iter().any(|h| h.a == ("check", 0)));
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
        s.app.update.simulate("4.1.0");
        s.app.go(5);
        s.app.render(&mut s.c, &s.art);
        let controls = &s.c.hits[..app::PAGES.len() + 5];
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
    s.app.update.simulate("4.1.0");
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
