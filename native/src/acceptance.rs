//! Regression contracts for version 4.2. All tests use throwaway data.
use super::*;
use crate::{
    app::{future, studyid},
    data::{date, fresh, V},
    music::*,
};
fn learner() -> App {
    let mut a = App::new(fresh());
    a.readonly = true;
    a.p["reduce"] = true.into();
    a
}
fn settle(a: &mut App, correct: bool) {
    let r = a.quiz.as_ref().unwrap();
    let j = (r.q.right + usize::from(!correct)) % r.q.opts.len();
    a.answer(j as i32);
    a.advance();
}
#[test]
fn zero_to_seven() {
    let mut a = learner();
    a.go(4);
    a.idx[4] = 4;
    a.idx[18] = 5;
    for abc in [false, true] {
        a.p["letters"] = abc.into();
        for k in -7..=7 {
            a.f = k;
            a.begin(0);
            let q = &a.quiz.as_ref().unwrap().q;
            let answer = signs(k, abc)
                .last()
                .cloned()
                .unwrap_or_else(|| "Ninguno".to_string());
            assert_eq!(q.tone, Some(k));
            assert_eq!(q.opts[q.right], answer);
            settle(&mut a, true);
            assert_eq!(
                a.p["tones"][&k.to_string()]["right"].n(),
                if abc { 2 } else { 1 }
            );
        }
    }
}
#[test]
fn five_trials_and_late_clock() {
    let mut p = fresh();
    let day = date();
    for _ in 0..5 {
        learning::schedule(&mut p, 0, true, &day);
        assert_eq!(p["study"]["c0.0"]["due"].s(), future(1));
    }
    let v = p.clone();
    learning::schedule(&mut p, 0, true, "1999-01-01");
    assert_eq!(v["study"], p["study"]);
    learning::schedule(&mut p, 0, false, &day);
    learning::schedule(&mut p, 0, true, &day);
    assert_eq!(p["study"]["c0.0"]["due"].s(), future(1));
    assert_eq!(p["study"]["c0.0"]["rank"].n(), -1);
}
#[test]
fn queue_no_starvation() {
    let mut a = learner();
    for id in 0..25 {
        a.p["study"][&studyid(id)]["due"] = if id == 24 {
            "2001-01-01".into()
        } else {
            date().into()
        }
    }
    a.begin(5);
    let old = a.quiz.as_ref().unwrap().ids.clone();
    assert_eq!(old[0], 24);
    for _ in 0..20 {
        settle(&mut a, false)
    }
    assert_eq!(a.p["sessions"].arr()[0]["name"].s(), "Repaso pendiente");
    assert_eq!(&a.due()[..5], &old[20..]);
    a.begin(3);
    for _ in 0..10 {
        settle(&mut a, true)
    }
    assert_eq!(a.p["sessions"].arr()[0]["name"].s(), "Quiz rápido");
}
#[test]
fn assisted_manual_timeout_and_scrubbed_export() {
    let mut a = learner();
    a.go(4);
    a.begin(0);
    a.act(("cue", 0));
    settle(&mut a, true);
    a.answer(-1);
    a.advance();
    a.act(("mental", 0));
    a.act(("reveal", 0));
    a.advance();
    assert_eq!(a.quiz.as_ref().unwrap().points, 0);
    settle(&mut a, false);
    settle(&mut a, true);
    let ev = a.p["attemptsV2"].list();
    assert_eq!(
        ev.iter().map(|r| r["result"].n()).collect::<Vec<_>>(),
        vec![1, 3, 4, 2, 0]
    );
    ev[0]["device"] = "PRIVATE".into();
    ev[1]["samples"] = "PRIVATE".into();
    ev[2]["day"] = "PRIVATE".into();
    let json = learning::export_events(&a.p);
    assert!(!json.contains("PRIVATE"));
    assert_eq!(data::json(&json).unwrap()["events"].count(), 5);
}
#[test]
fn shared_review_and_transfer() {
    let mut a = learner();
    a.go(2);
    a.begin(2);
    settle(&mut a, false);
    a.go(5);
    a.begin(6);
    settle(&mut a, false);
    let due = learning::queue(&a.p, &future(1));
    assert_eq!(due.len(), 2);
    assert!(due.contains(&48));
    assert!(due.iter().any(|&id| (288..384).contains(&id)));
    for id in 48..288 {
        let old = Q::lesson(&a.c, id);
        a.p["academyRuns"][&id.to_string()] = 1.into();
        let new = learning::card(&a, id);
        assert_ne!(new.ask, old.ask, "{id}");
        assert!(new.staff.is_some());
    }
    let id = 391;
    for i in 0..4 {
        a.p["study"][&studyid(id)]["cycle"] = i.into();
        let q = learning::card(&a, id);
        assert!(match i {
            0 => q.sig == Some(0),
            1 => q.ask.contains("armadura"),
            2 => q.ask.contains("grado"),
            _ => q.ask.contains("traste"),
        })
    }
}
#[test]
fn difficult_pair_has_two_intervening_items() {
    let mut a = learner();
    a.go(4);
    a.idx[18] = 5;
    a.f = -1;
    a.begin(0);
    let r = a.quiz.as_ref().unwrap();
    let wrong = (r.q.right + 1) % 4;
    a.answer(wrong as i32);
    assert!(a.quiz.as_ref().unwrap().q.why.contains("Si♭ mayor"));
    a.advance();
    for _ in 0..2 {
        assert_ne!(a.quiz.as_ref().unwrap().q.sig, Some(-1));
        settle(&mut a, true)
    }
    assert_eq!(a.quiz.as_ref().unwrap().q.sig, Some(-1));
}
#[test]
fn two_dates_before_speed() {
    let mut p = fresh();
    for _ in 0..5 {
        learning::pace(&mut p, "s", "2026-12-27", true, true)
    }
    assert_eq!(p["pace"]["s"]["days"].n(), 1);
    learning::pace(&mut p, "s", "2026-12-28", false, true);
    assert_eq!(p["pace"]["s"]["days"].n(), 1);
    learning::pace(&mut p, "s", "2026-12-28", true, true);
    assert_eq!(p["pace"]["s"]["days"].n(), 2);
}
#[test]
fn time_guide_stand_and_resume() {
    let mut a = learner();
    a.idx[1] = 2;
    a.go(1);
    assert!(studio::counter(-4., 4, 32.).contains("Entrada"));
    assert!(studio::counter(-0.01, 4, 32.).contains("4 de 4"));
    assert!(studio::counter(0., 4, 32.).contains("1/32"));
    assert!(studio::counter(32., 4, 32.).contains("32/32"));
    a.route_progress(2);
    a.act(("coach_toggle", 0));
    a.act(("coach_toggle", 0));
    assert_eq!(a.p["coach"]["steps"]["2"].n(), 2);
    a.act(("route_page", 1));
    let page = a.idx[6];
    let i = a.line.pages()[page];
    a.act(("score_note", i as i32));
    a.act(("mask", 0));
    a.act(("hint_once", 0));
    a.act(("stand", 0));
    a.act(("back", 0));
    assert!(!a.study.stand);
    a.p["bpm"] = 85.into();
    a.save_view();
    let mut b = App::new(data::read(&data::export(&a.p)).unwrap());
    b.readonly = true;
    b.resume_view();
    assert_eq!(
        (b.idx[1], b.idx[6], b.study.help, b.bpm(), b.study.selected),
        (2, page, 1, 85, Some(i))
    );
    assert!(b.mic.is_none() && !b.monitor.active() && b.play.is_none());
    assert_eq!(studio::fragment(&b.line, 2, false), (1, 4));
    assert_eq!(studio::fragment(&b.line, 2, true), (0, 4));
}
#[test]
fn spelling_and_voice_leading() {
    let mut a = learner();
    a.f = 6;
    a.go(6);
    assert_eq!(a.line.display(6, false), "Mi♯");
    for f in -5..=6 {
        a.f = f;
        let major = a.major();
        for i in 0..2 {
            let g = crate::trio::guides(&major, &a.chart(), a.abc(), i);
            let delta = if i == 0 { [3, 10, 4] } else { [10, 4, 11] };
            for (j, k) in [1, 4, 0].into_iter().enumerate() {
                assert_eq!((g[j].1 - major[k].m).rem_euclid(12), delta[j]);
            }
            assert!((g[0].1 - g[2].1).abs() <= 1);
        }
    }
    for n in 4..=6 {
        a.p["strings"] = n.into();
        a.act(("fret_challenge", 0));
        let (s, m) = a.study.fret_target.unwrap();
        a.act(("find_pitch", 100 * s + m - s + 12));
        assert!(a.study.fret_target.is_some());
        a.act(("find_pitch", 100 * (s - 5) + m - s + 5));
        assert!(a.study.fret_target.is_none());
    }
}
#[test]
fn migration_invalid_disk_and_pending_update() {
    let root = std::env::temp_dir().join(format!(
        "pulso-upgrade-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let path = root.join("profile.json");
    let mut p = fresh();
    p["legacy"] = "ok".into();
    p["done"] = V::A(vec![1.into()]);
    data::save(
        &path,
        &data::export(&p).replace("\"pulso\":4", "\"pulso\":3"),
    )
    .unwrap();
    let mut a = App::new(data::profile(&path).unwrap());
    a.p["bpm"] = 85.into();
    data::save_profile(&path, &a.p).unwrap();
    assert_eq!(
        data::profile(&data::previous(&path)).unwrap()["legacy"].s(),
        "ok"
    );
    a.takes[0] = vec![5, 6];
    assert!(a.update_blocked());
    a.update.simulate("5.4.0");
    a.request_update();
    assert!(!a.update.busy);
    assert!(a.pending());
    assert_eq!(a.takes[0], vec![5, 6]);
    let tmp = root.join(format!(".pulso-{}.tmp", std::process::id()));
    std::fs::write(&tmp, b"locked").unwrap();
    a.p["bpm"] = 120.into();
    assert!(data::save_profile(&path, &a.p).is_err());
    assert_eq!(data::profile(&path).unwrap()["bpm"].n(), 85);
    std::fs::write(&path, b"{").unwrap();
    assert!(data::save_profile(&path, &a.p).is_err());
    assert_eq!(
        data::profile(&data::previous(&path)).unwrap()["legacy"].s(),
        "ok"
    );
    for f in [tmp, path.clone(), data::previous(&path)] {
        std::fs::remove_file(f).unwrap()
    }
    std::fs::remove_dir(root).unwrap();
}
