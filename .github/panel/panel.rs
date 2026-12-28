//! Panel de 30 días. Solo se usan fechas, etiquetas de versión y estados.
use std::{fmt::Write, fs};
fn input(name: &str) -> String {
    fs::read_to_string(format!("{name}.txt")).unwrap()
}
fn bars(data: &[usize], left: usize, color: &str, label: &str, value: &str, small: &str) -> String {
    let mut s = format!(
        r#"<g transform="translate({left} 86)">
 <rect width="312" height="206" rx="12" class="frame"/>
 <text x="18" y="32" font-size="16" fill="{color}" font-weight="600">{label}</text>
 <text x="18" y="75" font-size="30" font-weight="700" class="fg">{value}</text>
 <text x="18" y="98" font-size="13" class="sub">{small}</text>"#
    );
    for y in [124, 151, 178] {
        write!(s, r#"<path d="M19 {y}h274" class="grid"/>"#).unwrap();
    }
    let peak = data.iter().copied().max().unwrap_or(0).max(1);
    for (i, &n) in data.iter().enumerate() {
        if n == 0 {
            continue;
        }
        let h = (n * 63 / peak).max(4);
        write!(s,r#"<rect x="{}" y="{}" width="7" height="{h}" rx="2" fill="{color}"><title>{n}</title></rect>"#,21+9*i,178-h).unwrap();
    }
    if data.iter().all(|n| *n == 0) {
        write!(s,r#"<text x="156" y="155" text-anchor="middle" class="sub" font-size="12">Sin actividad en el período</text>"#).unwrap();
    }
    s.push_str("</g>");
    s
}
fn main() {
    let dates = input("dias");
    let days: Vec<_> = dates.lines().collect();
    assert_eq!(days.len(), 30);
    let rel = input("versiones");
    let mut versions: Vec<_> = rel.lines().filter_map(|s| s.split_once('\t')).collect();
    versions.sort_unstable();
    let version = versions.last().map(|x| x.1).unwrap_or("—");
    assert!(
        version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c))
            || version == "—"
    );
    let prs = input("cambios");
    let commits = input("commits");
    let open = prs.lines().filter(|s| s.ends_with("\topen")).count();
    let mut a = [0usize; 30];
    let mut b = a;
    let mut c = a;
    for (i, &day) in days.iter().enumerate() {
        a[i] = versions.iter().filter(|v| v.0 == day).count();
        b[i] = prs
            .lines()
            .filter(|s| s.split('\t').next() == Some(day))
            .count();
        c[i] = commits.lines().filter(|s| *s == day).count();
    }
    let nc = c.iter().sum::<usize>();
    let nr = a.iter().sum::<usize>();
    let np = b.iter().sum::<usize>();
    let active = c.iter().filter(|&&x| x > 0).count();
    let mut s = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 328" width="960" height="328" role="img" aria-label="Pulso. Commits en treinta días, {nc}. Versiones, {nr}. Solicitudes nuevas, {np}.">
 <style>
 text{{font-family:'Segoe UI',Ubuntu,Arial,sans-serif}}
 .frame{{fill:#10151b;stroke:#333c47}} .grid{{stroke:#26313d}} .fg{{fill:#eff2f4}} .sub{{fill:#b2bfcb}}
 </style>
 <rect x="1" y="4" width="958" height="68" rx="12" class="frame"/>
 <path stroke="#c4fa68" stroke-width="4" stroke-linecap="round" d="M22 36v5m7-12v19m7-24v29m7-22v15m7-10v5"/>
 <text x="69" y="35" font-size="19" font-weight="700" fill="#c4fa68">Commits en los últimos 30 días · {nc}</text>
 <text x="69" y="55" font-size="13" class="sub">Rama principal · Actividad diaria</text>"##
    );
    let peak = c.iter().max().unwrap().to_owned().max(1);
    for (i, n) in c.iter().copied().enumerate() {
        let shade = if n == 0 {
            "#26303b"
        } else if n * 2 < peak {
            "#739945"
        } else {
            "#c4fa68"
        };
        write!(s,r#"<rect x="{}" y="32" height="12" width="12" rx="2" fill="{shade}"><title>{} · {n}</title></rect>"#,455+i*16,days[i]).unwrap();
    }
    s.push_str(&bars(
        &a,
        1,
        "#ffbf72",
        "Última versión",
        version,
        &format!("Publicaciones en el período · {nr}"),
    ));
    s.push_str(&bars(
        &b,
        324,
        "#c6aeff",
        "Solicitudes abiertas",
        &open.to_string(),
        &format!("Nuevas en el período · {np}"),
    ));
    s.push_str(&bars(
        &c,
        647,
        "#98dffd",
        "Commits en main",
        &nc.to_string(),
        &format!("Días con cambios · {active}"),
    ));
    write!(s,r#"<text x="2" y="317" font-size="13" class="sub">{}  —  {}  ·  UTC</text><text x="958" y="317" text-anchor="end" font-size="13" class="sub">Pulso   /   GitHub Actions</text></svg>"#,days[0],days[29]).unwrap();
    fs::write("actividad.svg", s).unwrap();
}
