use ara1427::nucleo::{assess, chart_svg, demo_json, parse, DEMO_JSON};
use ara1427::web::PAGE;
#[test] fn demo_load_and_readiness() {
    let r = assess(&parse(DEMO_JSON).unwrap());
    assert!(r.contains("\"weekly_load\":1505"), "{r}");
    assert!(r.contains("\"acwr\":0.84"), "{r}");
}
#[test] fn readiness_red_when_exhausted() {
    let j = r#"{"sleep_h":4.5,"resting_hr":62,"baseline_hr":50,"chronic_weekly_load":500,"sessions":[{"type":"run","duration_min":90,"rpe":10}]}"#;
    assert!(assess(&parse(j).unwrap()).contains("red"));
}
#[test] fn validation_errors() {
    assert!(parse("{}").is_err());
    assert!(parse(r#"{"sleep_h":20,"resting_hr":50,"sessions":[{"duration_min":10,"rpe":5}]}"#).is_err());
    assert!(parse(r#"{"sleep_h":7,"resting_hr":50,"sessions":[]}"#).is_err());
    assert!(parse(r#"{"sleep_h":7,"resting_hr":50,"sessions":[{"duration_min":10,"rpe":11}]}"#).is_err());
}
#[test] fn demo_and_chart_deterministic() {
    assert_eq!(demo_json(), demo_json());
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("<svg"));
}
#[test] fn page_trilingual() {
    for s in ["\"en\"", "\"pt\"", "\"es\"", "data-l=\"en\"", "data-l=\"pt\"", "data-l=\"es\"", "localStorage", "ara1427-lang"] {
        assert!(PAGE.contains(s), "{s}");
    }
    for key in ["\"run\":", "\"input\":", "\"result\":", "\"m0\":", "\"m1\":", "\"m2\":"] {
        assert_eq!(PAGE.matches(key).count(), 3, "{key}");
    }
}
#[test] fn readmes_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] { assert!(txt.contains(other), "{f} -> {other}"); }
    }
}
