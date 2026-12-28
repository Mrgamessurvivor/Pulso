use super::*;
use std::fs;
fn render(d: &mut Canvas, a: &App, art: &Art, label: &str) {
    a.render(d, art);
    assert!(d.hits.len() > 15);
    assert!(d.hits.iter().any(|h| h.a.0 == "release" && h.y >= 800));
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
            let h = d
                .hits
                .iter()
                .rev()
                .find(|h| h.has((339, 177 + 37 * k)))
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
        x: 0,
        y: 0,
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
fn margins_never_paint_over_the_app() {
    for (width, height) in [
        (1280, 840),
        (1223, 802),
        (1920, 1017),
        (1365, 768),
        (1001, 876),
        (3840, 2160),
        (5119, 2879),
    ] {
        let client = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        let frame = paint::viewport(client);
        let mut area = (frame.right - frame.left) * (frame.bottom - frame.top);
        for r in paint::margins(client, frame) {
            assert!(r.left >= 0 && r.top >= 0 && r.right <= width && r.bottom <= height);
            assert!(
                r.right <= frame.left
                    || r.left >= frame.right
                    || r.bottom <= frame.top
                    || r.top >= frame.bottom
            );
            area += (r.right - r.left) * (r.bottom - r.top);
        }
        assert_eq!(area, width * height);
        if width == 1223 {
            assert_eq!(frame.right - frame.left, width);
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
        x: 0,
        y: 0,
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
    let client = RECT {
        left: 0,
        top: 0,
        right: screen.w,
        bottom: screen.h,
    };
    for hit in delta.into_iter().flatten() {
        let dirty = paint::damage(frame, hit);
        assert!((dirty.right - dirty.left) * (dirty.bottom - dirty.top) < screen.w * screen.h / 16);
        if nav {
            assert!(paint::nav_only(frame, dirty));
        }
        s.render_frame(frame, dirty);
        unsafe {
            paint::present(screen.dc, s.c.dc, client, frame, dirty);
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
    for (width, height) in [(1280, 840), (1365, 768), (1001, 876), (1920, 1017)] {
        let client = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        let frame = paint::viewport(client);
        let mut s = hover_state(frame.right - frame.left, frame.bottom - frame.top);
        let screen = Canvas::screen(width, height);
        let mut reference = Canvas::screen(s.c.w, s.c.h);
        s.render_frame(frame, client);
        unsafe {
            paint::present(screen.dc, s.c.dc, client, frame, client);
        }
        let rows = s.c.hits[..app::PAGES.len()].to_vec();
        for h in rows {
            hover_step(
                &mut s,
                &screen,
                &mut reference,
                frame,
                (h.x + 35, h.y + 18),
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
    let frame = paint::viewport(client);
    let mut s = hover_state(frame.right - frame.left, frame.bottom - frame.top);
    let screen = Canvas::screen(client.right, client.bottom);
    let mut reference = Canvas::screen(s.c.w, s.c.h);
    for page in [5, 11] {
        s.app.go(page);
        s.app.menu = Some(4);
        s.render_frame(frame, client);
        unsafe {
            paint::present(screen.dc, s.c.dc, client, frame, client);
        }
        for i in [1, 2, 3, 4, 5, 6, 0] {
            hover_step(
                &mut s,
                &screen,
                &mut reference,
                frame,
                (303, 185 + 37 * i),
                false,
            );
        }
        hover_step(&mut s, &screen, &mut reference, frame, (72, 160), false);
        assert_eq!(s.app.menu, Some(0));
    }
}
