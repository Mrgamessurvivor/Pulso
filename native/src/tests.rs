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
