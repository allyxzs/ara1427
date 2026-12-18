//! Astronaut-style training load + readiness. Session load = duration x RPE
//! (Foster). Readiness blends sleep vs 7.5 h, resting-HR drift and ACWR.
#[derive(Debug, Clone)]
pub struct Session { pub kind: String, pub duration_min: f64, pub rpe: f64 }
#[derive(Debug, Clone)]
pub struct Input { pub sleep_h: f64, pub resting_hr: f64, pub baseline_hr: f64,
                   pub chronic_weekly_load: f64, pub sessions: Vec<Session> }
pub const DEMO_JSON: &str = r#"{"sleep_h":7.2,"resting_hr":52,"baseline_hr":50,"chronic_weekly_load":1800,"sessions":[{"type":"run","duration_min":45,"rpe":7},{"type":"strength","duration_min":60,"rpe":8},{"type":"bike","duration_min":50,"rpe":6},{"type":"mobility","duration_min":30,"rpe":3},{"type":"run","duration_min":40,"rpe":8}]}"#;
fn num_after(s: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = s.find(&pat)? + pat.len();
    let rest = s[i..].trim_start_matches(|c| c == ':' || c == ' ' || c == '\t');
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(rest.len());
    rest[..end].parse().ok()
}
fn str_after(s: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = s.find(&pat)? + pat.len();
    let rest = s[i..].trim_start_matches(|c| c == ':' || c == ' ' || c == '\t' || c == '"');
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}
pub fn parse(s: &str) -> Result<Input, String> {
    let sleep_h = num_after(s, "sleep_h").ok_or("sleep_h required")?;
    let resting_hr = num_after(s, "resting_hr").ok_or("resting_hr required")?;
    let baseline_hr = num_after(s, "baseline_hr").unwrap_or(resting_hr);
    let chronic = num_after(s, "chronic_weekly_load").unwrap_or(0.0);
    if !(0.0..=16.0).contains(&sleep_h) { return Err("sleep_h must be 0..16".into()); }
    if !(30.0..=120.0).contains(&resting_hr) { return Err("resting_hr must be 30..120".into()); }
    let mut sessions = Vec::new();
    if let Some(start) = s.find("\"sessions\"") {
        for chunk in s[start..].split('{').skip(1) {
            if let (Some(d), Some(r)) = (num_after(chunk, "duration_min"), num_after(chunk, "rpe")) {
                if !(0.0..=600.0).contains(&d) || !(1.0..=10.0).contains(&r) {
                    return Err("session duration_min 0..600 and rpe 1..10".into());
                }
                sessions.push(Session { kind: str_after(chunk, "type").unwrap_or_else(|| "session".into()),
                                        duration_min: d, rpe: r });
            }
        }
    }
    if sessions.is_empty() { return Err("at least one session required".into()); }
    Ok(Input { sleep_h, resting_hr, baseline_hr, chronic_weekly_load: chronic, sessions })
}
fn r1(x: f64) -> f64 { (x * 10.0).round() / 10.0 }
pub fn assess(inp: &Input) -> String {
    let loads: Vec<f64> = inp.sessions.iter().map(|s| s.duration_min * s.rpe).collect();
    let weekly: f64 = loads.iter().sum();
    let minutes: f64 = inp.sessions.iter().map(|s| s.duration_min).sum();
    let acwr = if inp.chronic_weekly_load > 0.0 { weekly / inp.chronic_weekly_load } else { 1.0 };
    let sleep_score = (inp.sleep_h / 7.5).min(1.0) * 45.0;
    let hr_drift = (inp.resting_hr - inp.baseline_hr).max(0.0);
    let hr_score = (25.0 - hr_drift * 3.0).max(0.0);
    let acwr_score = if (0.8..=1.3).contains(&acwr) { 30.0 }
        else if acwr < 0.8 { 30.0 - (0.8 - acwr) * 40.0 } else { (30.0 - (acwr - 1.3) * 45.0).max(0.0) };
    let readiness = r1((sleep_score + hr_score + acwr_score).clamp(0.0, 100.0));
    let verdict = if readiness >= 80.0 { "green - go for full training" }
        else if readiness >= 60.0 { "amber - train, cap intensity" }
        else { "red - recovery day" };
    let mut warnings = Vec::new();
    if acwr > 1.5 { warnings.push("ACWR above 1.5: spike risk"); }
    if inp.sleep_h < 6.5 { warnings.push("sleep below 6.5 h"); }
    if hr_drift >= 5.0 { warnings.push("resting HR 5+ bpm above baseline"); }
    let sess: Vec<String> = inp.sessions.iter().zip(&loads).map(|(s, l)|
        format!("{{\"type\":\"{}\",\"duration_min\":{},\"rpe\":{},\"load\":{}}}", s.kind, s.duration_min, s.rpe, r1(*l))).collect();
    let warn: Vec<String> = warnings.iter().map(|w| format!("\"{}\"", w)).collect();
    format!("{{\"readiness\":{},\"verdict\":\"{}\",\"weekly_load\":{},\"total_minutes\":{},\"acwr\":{},\"sessions\":[{}],\"warnings\":[{}],\"assumptions\":\"load=duration x RPE; readiness=sleep(45)+resting HR(25)+ACWR(30)\"}}",
        readiness, verdict, r1(weekly), r1(minutes), (acwr * 100.0).round() / 100.0, sess.join(","), warn.join(","))
}
pub fn demo_json() -> String {
    format!("{{\"input\":{},\"result\":{}}}", DEMO_JSON, assess(&parse(DEMO_JSON).unwrap()))
}
pub fn chart_svg() -> String {
    let inp = parse(DEMO_JSON).unwrap();
    let items: Vec<(String, f64)> = inp.sessions.iter().enumerate()
        .map(|(i, s)| (format!("{} {}", i + 1, s.kind), s.duration_min * s.rpe)).collect();
    let mx = items.iter().map(|(_, v)| *v).fold(1.0f64, f64::max);
    let mut rows = String::new();
    for (i, (lab, v)) in items.iter().enumerate() {
        let y = 54 + i * 42; let bw = (430.0 * v / mx) as i64;
        rows += &format!("<text x=\"20\" y=\"{}\" fill=\"#dbeafe\" font-size=\"15\">{}</text><rect x=\"190\" y=\"{}\" width=\"{}\" height=\"24\" rx=\"7\" fill=\"#fbbf24\"/><text x=\"{}\" y=\"{}\" fill=\"#eef2f7\" font-size=\"15\">{}</text>",
            y + 17, lab, y, bw, 200 + bw, y + 17, v);
    }
    let h = 70 + items.len() * 42;
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {h}\"><rect width=\"760\" height=\"{h}\" fill=\"#0b1220\"/><text x=\"20\" y=\"34\" fill=\"#eef2f7\" font-size=\"21\" font-family=\"sans-serif\">Session load, duration x RPE (demo)</text>{rows}</svg>\n")
}
