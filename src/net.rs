//! The world top ten: talks to the score server through web/xlinus-net.js.
//! The browser does the fetching; the game hands it commands and picks up
//! its replies once a frame. Desktop builds have no world board.
//!
//! Commands: `top`, `run` (a game starts), `score<TAB>name<TAB>score<TAB>level`.
//! Replies: `top` + newline + board text, or `placed<TAB>place<TAB>shown<TAB>status`
//! + newline + board text, or `refused<TAB>why`.

use crate::scores::Table;

/// A reply from the score server.
#[derive(Clone, Debug, PartialEq)]
pub enum Reply {
    /// The current board.
    Top(Table),
    /// Our score went in: its place on the board (0 is the top), the name it
    /// shows under, and the new board.
    Placed { place: Option<usize>, shown: String, pending: bool, top: Table },
    /// The server did not take the score.
    Refused(String),
}

pub fn parse(msg: &str) -> Option<Reply> {
    let (head, rest) = msg.split_once('\n').unwrap_or((msg, ""));
    let f: Vec<&str> = head.split('\t').collect();
    match f.as_slice() {
        ["top"] => Table::parse(rest).map(Reply::Top),
        ["placed", place, shown, status] => Some(Reply::Placed {
            place: place.parse().ok(),
            shown: crate::handle::display_name(shown),
            pending: *status == "pending",
            top: Table::parse(rest)?,
        }),
        ["refused", why, ..] => Some(Reply::Refused(why.to_string())),
        _ => None,
    }
}

pub fn submit(name: &str, score: u32, level: u32) {
    send(&format!("score\t{name}\t{score}\t{level}"));
}

#[cfg(target_arch = "wasm32")]
mod imp {
    // Provided by web/xlinus-net.js.
    extern "C" {
        fn xl_net_send(ptr: *const u8, len: u32);
        fn xl_net_poll_len() -> u32;
        fn xl_net_poll_get(ptr: *mut u8, len: u32);
    }

    pub fn send(cmd: &str) {
        unsafe { xl_net_send(cmd.as_ptr(), cmd.len() as u32) };
    }

    pub fn poll() -> Option<String> {
        let len = unsafe { xl_net_poll_len() };
        if len == 0 {
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        unsafe { xl_net_poll_get(buf.as_mut_ptr(), len) };
        String::from_utf8(buf).ok()
    }

    /// Tells miniquad's loader the plugin is in use. Matches `version` in
    /// web/xlinus-net.js.
    #[no_mangle]
    pub extern "C" fn xlinus_net_crate_version() -> u32 {
        1
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    pub fn send(_cmd: &str) {}

    pub fn poll() -> Option<String> {
        None
    }
}

pub use imp::{poll, send};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replies_from_the_server() {
        let Some(Reply::Top(t)) = parse("top\nxlinus-scores 1\nken\t500\t2\n") else { panic!() };
        assert_eq!(t.entries[0].name, "ken");
        let r = parse("placed\t0\t#####\thashed\nxlinus-scores 1\n#####\t900\t3\nken\t500\t2\n").unwrap();
        let Reply::Placed { place, shown, pending, top } = r else { panic!() };
        assert_eq!((place, shown.as_str(), pending), (Some(0), "#####", false));
        assert_eq!(top.entries[0].name, "#####");
        let Some(Reply::Placed { place: None, pending: true, .. }) = parse("placed\t-\tdmr\tpending\nxlinus-scores 1\n") else { panic!() };
        assert_eq!(parse("refused\trate\n"), Some(Reply::Refused("rate".into())));
        assert_eq!(parse("top\n<html>"), None);
        assert_eq!(parse("rubbish"), None);
    }
}
