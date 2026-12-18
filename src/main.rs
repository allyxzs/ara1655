
use std::io::{Read, Write};
use std::net::TcpListener;
use ara1655::{compute, CHART, DEMO_JSON, PAGE, PORT};
fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new(); let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" { i += 2; continue; }
        if raw[i].starts_with("--lang=") { i += 1; continue; }
        args.push(raw[i].clone()); i += 1;
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "demo" => println!("{}", compute(DEMO_JSON).unwrap()),
        "--version" => println!("ara1655 1.0.0"),
        "grafico" => if let Some(p) = args.get(1) { std::fs::write(p, CHART).unwrap(); } else { print!("{}", CHART); },
        "kinetics" => {
            let input = if let Some(p) = args.get(1) { std::fs::read_to_string(p).unwrap() } else { DEMO_JSON.to_string() };
            match compute(&input) { Ok(o) => println!("{}", o), Err(e) => { eprintln!("{}", e); std::process::exit(1); } }
        }
        "serve" => serve(),
        _ => { eprintln!("usage: demo | kinetics [file.json] | grafico [out.svg] | serve | --version"); std::process::exit(2); }
    }
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).unwrap();
    println!("ARA 1655 at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream { handle(&mut s); }
    }
}
fn handle(s: &mut std::net::TcpStream) {
    let mut buf = [0u8; 16384];
    let n = s.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let first = req.lines().next().unwrap_or("").to_string();
    let body = req.split("\r\n\r\n").nth(1).unwrap_or("{}").to_string();
    let (code, ctype, out) = if first.starts_with("GET / ") {
        (200, "text/html; charset=utf-8", PAGE.to_string())
    } else if first.starts_with("GET /api/health") {
        (200, "application/json", format!("{{\"ok\":true,\"agente\":\"ara1655\",\"porta\":{}}}", PORT))
    } else if first.starts_with("GET /api/demo") {
        (200, "application/json", compute(DEMO_JSON).unwrap())
    } else if first.starts_with("POST /api/kinetics") {
        match compute(&body) { Ok(o) => (200, "application/json", o),
            Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", e)) }
    } else { (404, "application/json", "{\"error\":\"not found\"}".to_string()) };
    let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", code, ctype, out.len(), out);
    let _ = s.write_all(resp.as_bytes());
}
