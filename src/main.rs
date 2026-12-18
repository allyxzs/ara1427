use std::io::{Read, Write};
use std::net::TcpListener;
use ara1427::nucleo::{assess, chart_svg, demo_json, parse, DEMO_JSON};
use ara1427::web::PAGE;
const PORT: u16 = 14270;
fn pretty(s: &str) -> String { // tiny indenter for our own JSON
    let mut out = String::new(); let mut depth = 0; let mut in_str = false; let mut esc = false;
    for c in s.chars() {
        if in_str { out.push(c); if esc { esc = false; } else if c == '\\' { esc = true; } else if c == '"' { in_str = false; } continue; }
        match c {
            '"' => { in_str = true; out.push(c); }
            '{' | '[' => { depth += 1; out.push(c); out.push('\n'); out += &"  ".repeat(depth); }
            '}' | ']' => { depth -= 1; out.push('\n'); out += &"  ".repeat(depth); out.push(c); }
            ',' => { out.push(c); out.push('\n'); out += &"  ".repeat(depth); }
            ':' => out.push_str(": "),
            _ => out.push(c),
        }
    }
    out
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1:14270");
    println!("ARA 1427 at http://127.0.0.1:{PORT}");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 65536];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let first = req.lines().next().unwrap_or("").to_string();
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            let (code, ctype, payload) = if first.starts_with("GET / ") {
                (200, "text/html; charset=utf-8", PAGE.to_string())
            } else if first.starts_with("GET /api/health") {
                (200, "application/json", format!("{{\"ok\":true,\"agente\":\"ara1427\",\"porta\":{PORT}}}"))
            } else if first.starts_with("GET /api/demo") {
                (200, "application/json", demo_json())
            } else if first.starts_with("POST /api/assess") {
                match parse(body) {
                    Ok(inp) => (200, "application/json", assess(&inp)),
                    Err(e) => (400, "application/json", format!("{{\"error\":\"{e}\"}}")),
                }
            } else { (404, "application/json", "{\"error\":\"not found\"}".to_string()) };
            let resp = format!("HTTP/1.1 {code} OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}", payload.len());
            let _ = s.write_all(resp.as_bytes());
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).filter(|x| !x.starts_with("--lang")).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match cmd {
        "--version" => println!("ara1427 1.0.0"),
        "demo" => println!("{}", pretty(&demo_json())),
        "assess" => {
            let text = if let Some(p) = args.get(1) { std::fs::read_to_string(p).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) }) }
                       else { DEMO_JSON.to_string() };
            match parse(&text) { Ok(inp) => println!("{}", pretty(&assess(&inp))),
                Err(e) => { eprintln!("{{\"error\":\"{e}\"}}"); std::process::exit(1); } }
        }
        "grafico" => {
            let out = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            std::fs::write(&out, chart_svg()).expect("write chart");
            println!("wrote {out}");
        }
        "serve" => serve(),
        _ => { println!("ARA 1427 Astronaut Training Log\nusage: ara1427 demo|assess <file.json>|grafico [out.svg]|serve|--version"); }
    }
}
