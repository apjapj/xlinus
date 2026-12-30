//! The world top ten's data: every score sent in, kept in one JSON file.
//! There are a few hundred small rows at most, so the whole file is
//! rewritten (to a temporary file, then renamed) after every change.

use crate::filter::Blocklist;
use crate::handle::{clean_name, hashed, NAME_MAX};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Rows on the board.
pub const SLOTS: usize = 10;
/// Rows kept in all; past this the lowest scores go.
pub const KEEP: usize = 5_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// On the board under its name.
    Shown,
    /// On the board as `#####`.
    Hashed,
    /// On the board as `#####` until approved (pre-moderation).
    Pending,
    /// Off the board.
    Hidden,
}

impl Status {
    pub fn word(self) -> &'static str {
        match self {
            Status::Shown => "shown",
            Status::Hashed => "hashed",
            Status::Pending => "pending",
            Status::Hidden => "hidden",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub id: u64,
    /// The handle as typed (after the character rules).
    pub name: String,
    /// A name the admin gave it instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub renamed: Option<String>,
    pub score: u64,
    pub level: u32,
    /// Unix seconds.
    pub at: u64,
    pub status: Status,
    /// Which sender, for the admin: a hash of the IP address that changes
    /// every day.
    pub tag: String,
}

impl Entry {
    /// The name the board shows.
    pub fn shown(&self) -> String {
        match self.status {
            Status::Shown => self.renamed.clone().unwrap_or_else(|| self.name.clone()),
            _ => hashed(&self.name),
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Data {
    pub next_id: u64,
    pub entries: Vec<Entry>,
    /// Run tokens already used, with when they expire (unix ms).
    #[serde(default)]
    pub used: Vec<(String, u64)>,
}

pub struct Store {
    path: PathBuf,
    pub data: Data,
}

/// What the admin can do to an entry.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Show,
    Hash,
    Hide,
    Delete,
    Rename(String),
}

impl Action {
    pub fn parse(word: &str, name: &str) -> Option<Action> {
        Some(match word {
            "show" | "approve" | "restore" => Action::Show,
            "hash" => Action::Hash,
            "hide" => Action::Hide,
            "delete" => Action::Delete,
            "rename" => Action::Rename(clean_name(name)).filter_renamed()?,
            _ => return None,
        })
    }

    fn filter_renamed(self) -> Option<Action> {
        match &self {
            Action::Rename(n) if n.is_empty() => None,
            _ => Some(self),
        }
    }
}

impl Store {
    pub fn open(dir: &Path) -> std::io::Result<Store> {
        let path = dir.join("store.json");
        let data = match std::fs::read_to_string(&path) {
            Ok(s) => serde_json::from_str(&s).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Data { next_id: 1, ..Data::default() },
            Err(e) => return Err(e),
        };
        Ok(Store { path, data })
    }

    pub fn save(&self) -> std::io::Result<()> {
        let tmp = self.path.with_extension("json.tmp");
        let text = serde_json::to_string_pretty(&self.data).map_err(std::io::Error::other)?;
        {
            use std::io::Write;
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(text.as_bytes())?;
            f.sync_all()?;
        }
        std::fs::rename(&tmp, &self.path)
    }

    /// The board: entries not hidden, best first; equal scores in the order
    /// they came.
    pub fn top(&self) -> Vec<&Entry> {
        let mut v: Vec<&Entry> = self.data.entries.iter().filter(|e| e.status != Status::Hidden).collect();
        v.sort_by(|a, b| b.score.cmp(&a.score).then(a.at.cmp(&b.at)).then(a.id.cmp(&b.id)));
        v.truncate(SLOTS);
        v
    }

    /// The board as the game reads it (scores.rs `Table::parse`).
    pub fn top_text(&self) -> String {
        let mut s = String::from("xlinus-scores 1\n");
        for e in self.top() {
            s += &format!("{}\t{}\t{}\n", e.shown(), e.score, e.level);
        }
        s
    }

    /// Whether a run token was used already; marks it used if not.
    pub fn use_token(&mut self, id: &str, expires: u64, now_ms: u64) -> bool {
        self.data.used.retain(|(_, exp)| *exp > now_ms);
        if self.data.used.iter().any(|(t, _)| t == id) {
            return false;
        }
        self.data.used.push((id.to_string(), expires));
        true
    }

    /// Adds a score. Returns the new entry's id.
    pub fn add(&mut self, name: &str, score: u64, level: u32, at: u64, tag: &str, list: &Blocklist, pre: bool) -> u64 {
        let name = match clean_name(name) {
            n if n.is_empty() => "anonymous".to_string(),
            n => n,
        };
        let status = if list.hits(&name) {
            Status::Hashed
        } else if pre {
            Status::Pending
        } else {
            Status::Shown
        };
        let id = self.data.next_id.max(1);
        self.data.next_id = id + 1;
        self.data.entries.push(Entry { id, name, renamed: None, score, level, at, status, tag: tag.to_string() });
        self.trim();
        id
    }

    /// Past KEEP rows, drop the lowest scores (the oldest of equal ones).
    fn trim(&mut self) {
        while self.data.entries.len() > KEEP {
            let worst = (0..self.data.entries.len())
                .min_by(|&a, &b| {
                    let (x, y) = (&self.data.entries[a], &self.data.entries[b]);
                    x.score.cmp(&y.score).then(x.at.cmp(&y.at))
                })
                .unwrap();
            self.data.entries.remove(worst);
        }
    }

    /// Where an entry is on the board (0 is the top), if it is on it.
    pub fn place(&self, id: u64) -> Option<usize> {
        self.top().iter().position(|e| e.id == id)
    }

    pub fn get(&self, id: u64) -> Option<&Entry> {
        self.data.entries.iter().find(|e| e.id == id)
    }

    /// Applies an admin action. False if there is no such entry.
    pub fn act(&mut self, id: u64, action: &Action) -> bool {
        let Some(i) = self.data.entries.iter().position(|e| e.id == id) else { return false };
        let e = &mut self.data.entries[i];
        match action {
            Action::Show => e.status = Status::Shown,
            Action::Hash => e.status = Status::Hashed,
            Action::Hide => e.status = Status::Hidden,
            Action::Rename(n) => {
                e.renamed = Some(n.chars().take(NAME_MAX).collect());
                e.status = Status::Shown;
            }
            Action::Delete => {
                self.data.entries.remove(i);
            }
        }
        true
    }

    /// After the blocklist changed: hash out shown entries that now hit it.
    /// Entries the admin renamed are judged by their new name. Returns how
    /// many changed.
    pub fn recheck(&mut self, list: &Blocklist) -> usize {
        let mut n = 0;
        for e in self.data.entries.iter_mut().filter(|e| e.status == Status::Shown) {
            if list.hits(e.renamed.as_deref().unwrap_or(&e.name)) {
                e.status = Status::Hashed;
                n += 1;
            }
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store() -> (Store, PathBuf) {
        let dir = std::env::temp_dir().join(format!("xs-test-{}-{}", std::process::id(), rand_suffix()));
        std::fs::create_dir_all(&dir).unwrap();
        (Store::open(&dir).unwrap(), dir)
    }

    fn rand_suffix() -> u64 {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        N.fetch_add(1, Ordering::Relaxed)
    }

    #[test]
    fn rude_names_are_hashed_and_the_board_is_sorted() {
        let (mut s, dir) = temp_store();
        let list = Blocklist::parse("slut");
        let a = s.add("ken", 500, 2, 10, "t", &list, false);
        let b = s.add("s1ut", 900, 3, 11, "t", &list, false);
        let c = s.add("", 700, 3, 12, "t", &list, false);
        assert_eq!(s.top_text(), "xlinus-scores 1\n####\t900\t3\nanonymous\t700\t3\nken\t500\t2\n");
        assert_eq!(s.place(b), Some(0));
        assert_eq!(s.place(a), Some(2));
        assert_eq!(s.get(c).unwrap().status, Status::Shown);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn pre_moderation_holds_names_until_approved() {
        let (mut s, dir) = temp_store();
        let id = s.add("dmr", 100, 1, 1, "t", &Blocklist::default(), true);
        assert_eq!(s.top()[0].shown(), "###");
        assert!(s.act(id, &Action::Show));
        assert_eq!(s.top()[0].shown(), "dmr");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn admin_actions_and_saving() {
        let (mut s, dir) = temp_store();
        let list = Blocklist::default();
        let id = s.add("wozza", 300, 2, 5, "t", &list, false);
        assert!(s.act(id, &Action::Rename("woz".into())));
        assert_eq!(s.top()[0].shown(), "woz");
        assert!(s.act(id, &Action::Hash));
        assert_eq!(s.top()[0].shown(), "#####");
        assert!(s.act(id, &Action::Hide));
        assert!(s.top().is_empty());
        s.save().unwrap();
        let again = Store::open(&dir).unwrap();
        assert_eq!(again.data.entries.len(), 1);
        assert_eq!(again.data.entries[0].status, Status::Hidden);
        let mut again = again;
        assert!(again.act(id, &Action::Delete));
        assert!(!again.act(id, &Action::Delete));
        assert_eq!(Action::parse("rename", "!!"), None);
        assert_eq!(Action::parse("approve", ""), Some(Action::Show));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_new_blocklist_word_hashes_shown_names() {
        let (mut s, dir) = temp_store();
        let none = Blocklist::default();
        s.add("ken", 1, 1, 1, "t", &none, false);
        s.add("bozo", 2, 1, 1, "t", &none, false);
        assert_eq!(s.recheck(&Blocklist::parse("bozo")), 1);
        assert_eq!(s.top()[0].shown(), "####");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn tokens_work_once_and_the_table_stays_small() {
        let (mut s, dir) = temp_store();
        assert!(s.use_token("a", 100, 0));
        assert!(!s.use_token("a", 100, 50));
        assert!(s.use_token("a", 300, 150)); // expired, forgotten
        let none = Blocklist::default();
        for i in 0..(KEEP as u64 + 5) {
            s.add("x", i + 1, 1, i, "t", &none, false);
        }
        assert_eq!(s.data.entries.len(), KEEP);
        assert!(s.data.entries.iter().all(|e| e.score > 5));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
