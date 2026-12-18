
//! Local HTTP server on 127.0.0.1:20710 (std TcpListener only).

use crate::json::{get_f64, get_string};
use crate::nucleo::{demo, explain, resultado_json, Entrada};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORTA: u16 = 20710;

fn lang_of(path: &str, body: &str) -> String {
    if let Some(l) = get_string(body, "lang") { return l; }
    for l in ["pt", "es", "en"] {
        if path.contains(&format!("lang={}", l)) { return l.to_string(); }
    }
    "en".to_string()
}

/// Pure request handler (testable without sockets).
pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    let route = path.split('?').next().unwrap_or(path);
    match (method, route) {
        ("GET", "/") => (200, "text/html; charset=utf-8", crate::pagina::PAGINA.to_string()),
        ("GET", "/api/health") => (200, "application/json",
            format!("{{\"ok\":true,\"agente\":\"ara2071\",\"porta\":{}}}", PORTA)),
        ("GET", "/api/demo") => (200, "application/json", resultado_json(&demo(&lang_of(path, body)))),
        ("POST", "/api/explain") => {
            let e = Entrada {
                modality: get_string(body, "modality").unwrap_or_else(|| "eeg".into()),
                channels: get_f64(body, "channels").unwrap_or(32.0),
                sampling_hz: get_f64(body, "sampling_hz").unwrap_or(256.0),
                latency_ms: get_f64(body, "latency_ms").unwrap_or(120.0),
                lang: lang_of(path, body),
            };
            (200, "application/json", resultado_json(&explain(&e)))
        }
        _ => (404, "application/json", "{\"ok\":false,\"error\":\"not found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 2071 em http://127.0.0.1:{}", PORTA);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 16384];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts = req.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut it = head.split_whitespace();
        let method = it.next().unwrap_or("GET");
        let path = it.next().unwrap_or("/");
        let (status, ctype, payload) = handle(method, path, body);
        let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            status, ctype, payload.len(), payload);
        let _ = stream.write_all(resp.as_bytes());
    }
    Ok(())
}
