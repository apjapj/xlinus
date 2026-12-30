//! `xlinus-scores health` and `xlinus-scores admin ...`: small HTTP calls to
//! the running server inside the same container, so they need no curl.

use crate::Config;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

fn local(addr: &str) -> String {
    let port = addr.rsplit(':').next().unwrap_or("80");
    format!("127.0.0.1:{port}")
}

/// One HTTP/1.1 request; returns the status and body.
fn request(addr: &str, method: &str, path: &str, headers: &[(&str, String)], body: &str) -> std::io::Result<(u16, String)> {
    let mut s = TcpStream::connect(addr)?;
    s.set_read_timeout(Some(Duration::from_secs(5)))?;
    s.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut req = format!("{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nContent-Length: {}\r\n", body.len());
    for (k, v) in headers {
        req += &format!("{k}: {v}\r\n");
    }
    req += "\r\n";
    req += body;
    s.write_all(req.as_bytes())?;
    let mut raw = Vec::new();
    s.read_to_end(&mut raw)?;
    let raw = String::from_utf8_lossy(&raw);
    let (head, body) = raw.split_once("\r\n\r\n").unwrap_or((&raw, ""));
    let status = head.split_whitespace().nth(1).and_then(|c| c.parse().ok()).unwrap_or(0);
    // Small replies only; undo chunked encoding if the server used it.
    let body = if head.to_ascii_lowercase().contains("transfer-encoding: chunked") { unchunk(body) } else { body.to_string() };
    Ok((status, body))
}

fn unchunk(mut s: &str) -> String {
    let mut out = String::new();
    while let Some((size, rest)) = s.split_once("\r\n") {
        let Ok(n) = usize::from_str_radix(size.trim(), 16) else { break };
        if n == 0 || rest.len() < n {
            break;
        }
        out += &rest[..n];
        s = rest[n..].trim_start_matches("\r\n");
    }
    out
}

pub fn health(cfg: &Config) -> i32 {
    match request(&local(&cfg.public_addr), "GET", "/health", &[], "") {
        Ok((200, _)) => 0,
        _ => 1,
    }
}

const USAGE: &str = "usage: xlinus-scores admin list
       xlinus-scores admin <show | hash | hide | delete> <id>
       xlinus-scores admin rename <id> <new name>";

pub fn admin(cfg: &Config, args: &[String]) -> i32 {
    use base64::Engine;
    if cfg.admin_password.is_empty() {
        eprintln!("XS_ADMIN_PASSWORD is not set, so the admin side is off");
        return 1;
    }
    let auth = format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(format!("{}:{}", cfg.admin_user, cfg.admin_password)));
    let headers = [("Authorization", auth), ("X-Admin-CLI", "1".to_string())];
    let addr = local(&cfg.admin_addr);
    let res = match args {
        [cmd] if cmd == "list" => request(&addr, "GET", "/cli/list", &headers, ""),
        [cmd, id] if cmd != "rename" && cmd != "list" => request(&addr, "POST", "/cli/act", &headers, &format!("{cmd}\t{id}")),
        [cmd, id, name @ ..] if cmd == "rename" && !name.is_empty() => {
            request(&addr, "POST", "/cli/act", &headers, &format!("rename\t{id}\t{}", name.join(" ")))
        }
        _ => {
            eprintln!("{USAGE}");
            return 2;
        }
    };
    match res {
        Ok((200, body)) => {
            print!("{body}");
            0
        }
        Ok((code, body)) => {
            eprint!("{code}: {body}");
            1
        }
        Err(e) => {
            eprintln!("cannot reach the admin side at {addr}: {e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunked_bodies_are_put_back_together() {
        assert_eq!(unchunk("3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n"), "abcde");
        assert_eq!(local("0.0.0.0:8001"), "127.0.0.1:8001");
    }
}
