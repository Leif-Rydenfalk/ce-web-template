//! The web side: a loopback-only HTTP server (std threads, no runtime) that serves one page and a tiny JSON API.
//! Auth is the ce-net identity: the sign-in gate in front (apps.ce-net.com, gate-person) puts a SIGNED `X-Ce-Person`
//! header on every request and drops any the browser sent; this server trusts only that signature (`gate_person::person`),
//! never a bare header. The person then calls the typed cell op `Run`, scoped to them, exactly as a cell caller would.
//!
//! Local development without a gate: `WEB_TEMPLATE_DEV_PERSON=name` signs you in as `name`, accepted only on loopback.
use crate::Cell;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use web_template_api::RunReq;

pub const PAGE: &str = include_str!("../web/index.html");
pub const TOKENS: &str = include_str!("../web/tokens.css");
pub const COMPONENTS: &str = include_str!("../web/components.css");

fn reply(s: &mut TcpStream, status: &str, ty: &str, body: &str) {
    let h = format!("HTTP/1.1 {status}\r\nContent-Type: {ty}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n", body.len());
    let _ = s.write_all(h.as_bytes());
    let _ = s.write_all(body.as_bytes());
}

fn json_str(v: &str) -> String {
    let mut o = String::from("\"");
    for c in v.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Pull `"input":"..."` out of a tiny JSON body (the template avoids a JSON dependency; a real cell uses serde_json).
fn input_of(body: &str) -> Option<String> {
    let i = body.find("\"input\"")?;
    let rest = body[i + 7..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    let mut out = String::new();
    let mut it = rest.chars();
    while let Some(c) = it.next() {
        match c {
            '"' => return Some(out),
            '\\' => match it.next()? {
                'n' => out.push('\n'),
                'u' => {
                    let h: String = it.by_ref().take(4).collect();
                    out.push(char::from_u32(u32::from_str_radix(&h, 16).ok()?)?);
                }
                c => out.push(c),
            },
            c => out.push(c),
        }
    }
    None
}

pub fn person_of(head: &str) -> String {
    if let Some(p) = gate_person::person(head).filter(|p| !p.is_empty()) {
        return p;
    }
    std::env::var("WEB_TEMPLATE_DEV_PERSON").unwrap_or_default()
}

fn one(cell: &Cell, mut s: TcpStream) {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    let end = loop {
        let n = match s.read(&mut tmp) {
            Ok(0) | Err(_) => return,
            Ok(n) => n,
        };
        buf.extend_from_slice(&tmp[..n]);
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i + 4;
        }
        if buf.len() > 16 * 1024 {
            return reply(&mut s, "431 Request Header Fields Too Large", "text/plain", "");
        }
    };
    let head = String::from_utf8_lossy(&buf[..end]).to_string();
    let len: usize = gate_person::header(&head, "content-length").and_then(|v| v.trim().parse().ok()).unwrap_or(0).min(8192);
    while buf.len() < end + len {
        match s.read(&mut tmp) {
            Ok(0) | Err(_) => break,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
        }
    }
    let body = String::from_utf8_lossy(&buf[end..]).to_string();
    let mut parts = head.lines().next().unwrap_or("").split_whitespace();
    let (method, path) = (parts.next().unwrap_or(""), parts.next().unwrap_or("/"));
    let person = person_of(&head);
    match (method, path.split('?').next().unwrap_or("/")) {
        ("GET", "/") | ("GET", "/index.html") => reply(&mut s, "200 OK", "text/html; charset=utf-8", PAGE),
        ("GET", "/tokens.css") => reply(&mut s, "200 OK", "text/css", TOKENS),
        ("GET", "/components.css") => reply(&mut s, "200 OK", "text/css", COMPONENTS),
        ("GET", "/api/me") => {
            if person.is_empty() {
                reply(&mut s, "401 Unauthorized", "application/json", "{\"person\":null}")
            } else {
                reply(&mut s, "200 OK", "application/json", &format!("{{\"person\":{}}}", json_str(&person)))
            }
        }
        ("POST", "/api/run") => {
            if person.is_empty() {
                return reply(&mut s, "401 Unauthorized", "application/json", "{\"error\":\"sign in with your ce-net identity\"}");
            }
            let Some(input) = input_of(&body) else {
                return reply(&mut s, "400 Bad Request", "application/json", "{\"error\":\"body must be {\\\"input\\\":\\\"...\\\"}\"}");
            };
            match cell.run(&person, RunReq { input }) {
                Ok(r) => reply(&mut s, "200 OK", "application/json", &format!("{{\"output\":{},\"person\":{}}}", json_str(&r.output), json_str(&person))),
                Err(e) => reply(&mut s, "422 Unprocessable Entity", "application/json", &format!("{{\"error\":{}}}", json_str(&format!("{e:?}")))),
            }
        }
        _ => reply(&mut s, "404 Not Found", "text/plain", "not found"),
    }
}

/// Serve forever on `addr` (must be loopback: the gate is in front, never the open internet).
pub fn serve(addr: &str, cell: Arc<Cell>) -> Result<(), String> {
    if !addr.starts_with("127.0.0.1:") {
        return Err(format!("{addr}: the HTTP side binds loopback only (the sign-in gate is in front)"));
    }
    let l = TcpListener::bind(addr).map_err(|e| format!("{addr}: {e}"))?;
    for s in l.incoming().flatten() {
        let c = cell.clone();
        std::thread::spawn(move || one(&c, s));
    }
    Ok(())
}
