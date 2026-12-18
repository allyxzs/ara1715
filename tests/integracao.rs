
use ara1715::grafico::grafico_svg;
use ara1715::nucleo::{build, clock, demo_input, parse_input, Input};
use ara1715::web::{handle, health_json, PAGE};
use std::collections::BTreeSet;

#[test] fn demo_circuit_math() {
    let r = build(demo_input());
    assert_eq!(r.stations.len(), 8);
    assert_eq!(r.total_sec, 1500);
    assert_eq!(clock(r.total_sec), "25:00");
    assert_eq!(r.work_total, 960);
    assert_eq!(r.ratio, 2.0);
    assert!((r.density - 0.64).abs() < 1e-9);
    assert!((r.kcal - 156.8).abs() < 0.01);
    assert_eq!(r.patterns_covered, 5);
    assert_eq!(r.balance, 100.0);
    assert_eq!(r.recommendation, "balanced");
}
#[test] fn patterns_never_repeat_adjacent() {
    for n in 4..=12 {
        let r = build(Input { stations: n, work_sec: 30, rest_sec: 15, rounds: 2, level: 3 });
        for w in r.stations.windows(2) { assert_ne!(w[0].pattern, w[1].pattern); }
    }
    let dense = build(Input { stations: 10, work_sec: 60, rest_sec: 5, rounds: 4, level: 3 });
    assert_eq!(dense.recommendation, "dense");
    let gentle = build(Input { stations: 4, work_sec: 20, rest_sec: 60, rounds: 1, level: 1 });
    assert_eq!(gentle.recommendation, "gentle");
    let clamped = build(Input { stations: 99, work_sec: 999, rest_sec: 0, rounds: 99, level: 9 });
    assert_eq!(clamped.stations.len(), 12);
    assert_eq!(clamped.rounds, 6);
}
#[test] fn parse_example_shape() {
    let inp = parse_input("{\"stations\":6,\"work_sec\":30,\"rest_sec\":15,\"rounds\":4,\"level\":1}");
    assert_eq!(inp.stations, 6); assert_eq!(inp.rounds, 4); assert_eq!(inp.level, 1);
    let r = build(inp);
    assert_eq!(r.stations[0].exercise, "chair_squat");
}
#[test] fn health_and_routes() {
    assert_eq!(health_json(), "{\"ok\":true,\"agente\":\"ara1715\",\"porta\":17150}");
    let (code, _, body) = handle("GET", "/api/demo", "");
    assert_eq!(code, 200); assert!(body.contains("\"stations\""));
    let (code, _, body) = handle("POST", "/api/build", "{\"stations\":8,\"work_sec\":40,\"rest_sec\":20,\"rounds\":3,\"level\":2}");
    assert_eq!(code, 200); assert!(body.contains("\"25:00\""));
    assert_eq!(handle("GET", "/nope", "").0, 404);
}
#[test] fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("#34d399"));
}
fn i18n_keys(lang: &str) -> BTreeSet<String> {
    let start = PAGE.find("const I18N = ").unwrap();
    let seg = &PAGE[start..];
    let lstart = seg.find(&format!("\"{}\":", lang)).unwrap();
    let rest = &seg[lstart..];
    let end = [rest.find("},"), rest.find("};")].into_iter().flatten().min().unwrap_or(rest.len());
    let toks: Vec<&str> = rest[..end].split('"').collect();
    let mut keys = BTreeSet::new();
    for w in toks.windows(2) { if w[1].starts_with(':') { keys.insert(w[0].to_string()); } }
    keys.remove(lang);
    keys
}
#[test] fn trilingual_ui_and_readmes() {
    let (en, pt, es) = (i18n_keys("en"), i18n_keys("pt"), i18n_keys("es"));
    assert!(en.len() >= 40, "keys: {:?}", en);
    assert_eq!(en, pt); assert_eq!(en, es);
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage"] {
        assert!(PAGE.contains(needle), "missing {}", needle);
    }
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        assert!(txt.contains("README.pt-BR.md") && txt.contains("README.es.md"), "{}", f);
    }
}
