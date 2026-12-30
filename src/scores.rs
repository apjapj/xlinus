//! The top ten: kept in a small text file on the desktop and in the
//! browser's localStorage on the web.

pub const SLOTS: usize = 10;
pub use crate::handle::{clean_name, name_char, NAME_MAX};
use crate::handle::display_name;

#[derive(Clone, PartialEq, Debug)]
pub struct Entry {
    pub name: String,
    pub score: u32,
    pub level: u32,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Table {
    pub entries: Vec<Entry>,
    /// The handle typed last time, offered again.
    pub last_name: String,
    /// Achievements earned, by id (achievements.rs).
    pub achievements: Vec<String>,
}

impl Table {
    /// A fresh install comes with the usual system accounts on the board.
    pub fn default_table() -> Table {
        let names = ["root", "operator", "daemon", "bin", "sys", "uucp", "news", "lp", "games", "nobody"];
        Table {
            entries: names
                .iter()
                .enumerate()
                .map(|(i, n)| Entry { name: n.to_string(), score: 10_000 - i as u32 * 1_000, level: 10 - i as u32 })
                .collect(),
            last_name: String::new(),
            achievements: vec![],
        }
    }

    pub fn parse(s: &str) -> Option<Table> {
        let mut lines = s.lines();
        if lines.next()? != "xlinus-scores 1" {
            return None;
        }
        let mut t = Table { entries: vec![], last_name: String::new(), achievements: vec![] };
        for l in lines {
            let f: Vec<&str> = l.split('\t').collect();
            match f.as_slice() {
                ["last", n] => t.last_name = clean_name(n),
                ["ach", id] => {
                    if !t.achievements.iter().any(|a| a == id) {
                        t.achievements.push(id.to_string());
                    }
                }
                [n, s, lv] => t.entries.push(Entry { name: display_name(n), score: s.parse().ok()?, level: lv.parse().ok()? }),
                _ => {}
            }
        }
        t.entries.sort_by(|a, b| b.score.cmp(&a.score));
        t.entries.truncate(SLOTS);
        Some(t)
    }

    pub fn to_text(&self) -> String {
        let mut s = format!("xlinus-scores 1\nlast\t{}\n", self.last_name);
        for a in &self.achievements {
            s += &format!("ach\t{a}\n");
        }
        for e in &self.entries {
            s += &format!("{}\t{}\t{}\n", e.name, e.score, e.level);
        }
        s
    }

    pub fn qualifies(&self, score: u32) -> bool {
        score > 0 && (self.entries.len() < SLOTS || self.entries.last().map_or(true, |e| score > e.score))
    }

    /// Adds a score and returns its place (0 is the top), if it made the board.
    pub fn insert(&mut self, name: &str, score: u32, level: u32) -> Option<usize> {
        if !self.qualifies(score) {
            return None;
        }
        let name = match clean_name(name) {
            n if n.is_empty() => "anonymous".to_string(),
            n => n,
        };
        // Ties go below the scores already there.
        let at = self.entries.iter().position(|e| score > e.score).unwrap_or(self.entries.len());
        self.entries.insert(at, Entry { name: name.clone(), score, level });
        self.entries.truncate(SLOTS);
        self.last_name = name;
        Some(at)
    }

    pub fn load() -> Table {
        storage::read().and_then(|s| Table::parse(&s)).unwrap_or_else(Table::default_table)
    }

    pub fn save(&self) {
        storage::write(&self.to_text());
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod storage {
    use std::path::PathBuf;

    fn path() -> Option<PathBuf> {
        let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        let base = if cfg!(windows) {
            env("APPDATA")?
        } else if cfg!(target_os = "macos") {
            env("HOME")?.join("Library/Application Support")
        } else {
            env("XDG_DATA_HOME").or_else(|| env("HOME").map(|h| h.join(".local/share")))?
        };
        Some(base.join("xlinus").join("scores.txt"))
    }

    pub fn read() -> Option<String> {
        std::fs::read_to_string(path()?).ok()
    }

    pub fn write(s: &str) {
        if let Some(p) = path() {
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(p, s);
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod storage {
    // Provided by web/xlinus-store.js.
    extern "C" {
        fn xl_store_len() -> u32;
        fn xl_store_get(ptr: *mut u8, len: u32);
        fn xl_store_set(ptr: *const u8, len: u32);
    }

    pub fn read() -> Option<String> {
        let len = unsafe { xl_store_len() };
        if len == 0 {
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        unsafe { xl_store_get(buf.as_mut_ptr(), len) };
        String::from_utf8(buf).ok()
    }

    pub fn write(s: &str) {
        unsafe { xl_store_set(s.as_ptr(), s.len() as u32) };
    }
    /// Tells miniquad's loader the store plugin is in use (else it logs that
    /// it isn't). Matches `version` in web/xlinus-store.js.
    #[no_mangle]
    pub extern "C" fn xlinus_store_crate_version() -> u32 {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_board_is_full_and_sorted() {
        let t = Table::default_table();
        assert_eq!(t.entries.len(), SLOTS);
        assert!(t.entries.windows(2).all(|w| w[0].score > w[1].score));
        assert!(!t.qualifies(1_000));
        assert!(t.qualifies(1_001));
    }

    #[test]
    fn insert_ranks_and_drops_the_last() {
        let mut t = Table::default_table();
        assert_eq!(t.insert("ken", 9_500, 7), Some(1));
        assert_eq!(t.entries.len(), SLOTS);
        assert_eq!(t.entries[1].name, "ken");
        assert_eq!(t.entries.last().unwrap().name, "games");
        assert_eq!(t.last_name, "ken");
        // A tie goes below the existing score.
        assert_eq!(t.insert("dmr", 10_000, 9), Some(1));
        assert_eq!(t.insert("nope", 10, 1), None);
    }

    #[test]
    fn names_are_cleaned() {
        assert_eq!(clean_name("  bad\tname\n "), "badname");
        assert_eq!(clean_name("a_very-long.name.here"), "a_very-long.");
        let mut t = Table::default_table();
        let at = t.insert(" \t ", 50_000, 12).unwrap();
        assert_eq!(t.entries[at].name, "anonymous");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn saves_to_the_data_dir_and_loads_back() {
        let dir = std::env::temp_dir().join(format!("xlinus-test-{}", std::process::id()));
        std::env::set_var("XDG_DATA_HOME", &dir);
        assert_eq!(Table::load(), Table::default_table());
        let mut t = Table::default_table();
        t.insert("tux", 99_999, 20);
        t.save();
        assert!(dir.join("xlinus/scores.txt").exists());
        assert_eq!(Table::load(), t);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn text_round_trip() {
        let mut t = Table::default_table();
        t.insert("beastie", 12_345, 11);
        t.achievements = vec!["uptime".into(), "merged".into()];
        assert_eq!(Table::parse(&t.to_text()), Some(t));
        // Older versions' files have no achievements; newer lines older ones skip.
        assert!(Table::parse("xlinus-scores 1\nlast\tken\n").unwrap().achievements.is_empty());
        assert_eq!(Table::parse("garbage"), None);
    }
}
