//! Run tokens, sender tags and rate limits.
//!
//! A game asks for a run token when it starts and sends it back with its
//! score. The token carries its start time and is signed with the server's
//! key, so the server can tell how long the game took without keeping a row
//! per game, and each token is taken only once.

use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, VecDeque};
use std::io::Read;
use std::path::Path;

/// A run token is good this long after the game started.
pub const TOKEN_LIFE_MS: u64 = 12 * 3600 * 1000;

pub struct Keys {
    key: [u8; 32],
}

pub fn random_bytes<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b)).expect("/dev/urandom");
    b
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Compares without stopping at the first difference.
pub fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

impl Keys {
    /// The key lives in `dir/key`, made on first start.
    pub fn load(dir: &Path) -> std::io::Result<Keys> {
        let path = dir.join("key");
        let key = match std::fs::read(&path) {
            Ok(b) if b.len() == 32 => b.try_into().unwrap(),
            Ok(_) => return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "key file is not 32 bytes")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let k = random_bytes::<32>();
                write_private(&path, &k)?;
                k
            }
            Err(e) => return Err(e),
        };
        Ok(Keys { key })
    }

    #[cfg(test)]
    pub fn fixed() -> Keys {
        Keys { key: [7; 32] }
    }

    fn mac(&self, msg: &str) -> String {
        let mut m = Hmac::<Sha256>::new_from_slice(&self.key).unwrap();
        m.update(msg.as_bytes());
        hex(&m.finalize().into_bytes()[..16])
    }

    pub fn token(&self, start_ms: u64) -> String {
        let nonce = hex(&random_bytes::<8>());
        let body = format!("{start_ms:x}.{nonce}");
        format!("{body}.{}", self.mac(&format!("run:{body}")))
    }

    /// The start time and id of a genuine token.
    pub fn check(&self, token: &str) -> Option<(u64, String)> {
        let (body, mac) = token.rsplit_once('.')?;
        let (start, nonce) = body.split_once('.')?;
        if nonce.len() != 16 || !same(self.mac(&format!("run:{body}")).as_bytes(), mac.as_bytes()) {
            return None;
        }
        Some((u64::from_str_radix(start, 16).ok()?, nonce.to_string()))
    }

    /// Which sender, for rate limits and the admin page. The same address
    /// gets a different tag every day, and the address itself is not kept.
    pub fn tag(&self, ip: &str, day: u64) -> String {
        let mut h = Sha256::new();
        h.update(self.key);
        h.update(day.to_le_bytes());
        h.update(ip.as_bytes());
        hex(&h.finalize()[..6])
    }
}

fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    #[cfg(unix)]
    use std::os::unix::fs::OpenOptionsExt;
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    o.mode(0o600);
    let mut f = o.open(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}

/// So many events per hour per key.
#[derive(Default)]
pub struct Limiter {
    seen: HashMap<String, VecDeque<u64>>,
}

impl Limiter {
    /// Records an event at `now` (ms) unless `key` had `per_hour` already in
    /// the last hour.
    pub fn allow(&mut self, key: &str, per_hour: usize, now: u64) -> bool {
        let hour = 3_600_000;
        if self.seen.len() > 10_000 {
            self.seen.retain(|_, q| q.back().is_some_and(|&t| t + hour > now));
        }
        let q = self.seen.entry(key.to_string()).or_default();
        while q.front().is_some_and(|&t| t + hour <= now) {
            q.pop_front();
        }
        if q.len() >= per_hour {
            return false;
        }
        q.push_back(now);
        true
    }
}

/// Checks an `Authorization: Basic ...` header.
pub fn basic_ok(header: Option<&str>, user: &str, password: &str) -> bool {
    use base64::Engine;
    let Some(b64) = header.and_then(|h| h.strip_prefix("Basic ")) else { return false };
    let Ok(raw) = base64::engine::general_purpose::STANDARD.decode(b64.trim()) else { return false };
    let want = format!("{user}:{password}");
    !password.is_empty() && same(&raw, want.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_check_out_and_forgeries_do_not() {
        let k = Keys::fixed();
        let t = k.token(123_456);
        let (start, id) = k.check(&t).unwrap();
        assert_eq!(start, 123_456);
        assert_eq!(id.len(), 16);
        let forged = t.replacen(&format!("{:x}", 123_456), &format!("{:x}", 1), 1);
        assert!(k.check(&forged).is_none());
        assert!(k.check("nonsense").is_none());
        assert!(k.check("1.2.3").is_none());
        assert_ne!(k.token(1), k.token(1));
    }

    #[test]
    fn tags_change_by_day_and_address() {
        let k = Keys::fixed();
        assert_eq!(k.tag("1.2.3.4", 5), k.tag("1.2.3.4", 5));
        assert_ne!(k.tag("1.2.3.4", 5), k.tag("1.2.3.4", 6));
        assert_ne!(k.tag("1.2.3.4", 5), k.tag("1.2.3.5", 5));
    }

    #[test]
    fn the_limiter_counts_one_hour() {
        let mut l = Limiter::default();
        assert!(l.allow("a", 2, 0));
        assert!(l.allow("a", 2, 10));
        assert!(!l.allow("a", 2, 20));
        assert!(l.allow("b", 2, 20));
        assert!(l.allow("a", 2, 3_600_001));
    }

    #[test]
    fn basic_auth() {
        // "admin:pw"
        assert!(basic_ok(Some("Basic YWRtaW46cHc="), "admin", "pw"));
        assert!(!basic_ok(Some("Basic YWRtaW46cHc="), "admin", "px"));
        assert!(!basic_ok(None, "admin", "pw"));
        assert!(!basic_ok(Some("Basic Og=="), "", "")); // ":" with no password set
    }
}
