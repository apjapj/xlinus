//! The word filter for handles on the world top ten.
//!
//! A blocklist has one word per line. A word matches a whole part of a handle
//! (the handle split at spaces, dots, dashes and underscores, or all of it
//! joined up), so "ass" catches "a.s.s" and "big ass" but not "assassin".
//! A word written as `*word` also matches inside other words: keep those for
//! words that never hide inside innocent ones. Lines starting with `#` are
//! comments.
//!
//! Before comparing, letters are lowercased, digits read as letters
//! (0 o, 1 i or l, 3 e, 4 a, 5 s, 7 t, 8 b, 9 g) and repeated letters
//! squeezed ("fuuuck" is "fuck").

#[derive(Clone, Debug, Default)]
pub struct Blocklist {
    whole: Vec<Word>,
    inside: Vec<Word>,
}

#[derive(Clone, Debug)]
struct Word {
    /// Folded, repeats squeezed.
    squeezed: String,
    /// Folded length before squeezing: a part must be at least this long, so
    /// "as" is not taken for "ass".
    len: usize,
}

impl Word {
    fn new(w: &str) -> Option<Word> {
        let folded = fold(w, 'i');
        (!folded.is_empty()).then(|| Word { squeezed: squeeze(&folded), len: folded.chars().count() })
    }
}

/// Lowercase letters only, digits read as letters (`one` says what 1 is).
fn fold(s: &str, one: char) -> String {
    s.chars()
        .filter_map(|c| match c.to_ascii_lowercase() {
            c @ 'a'..='z' => Some(c),
            '0' => Some('o'),
            '1' => Some(one),
            '3' => Some('e'),
            '4' => Some('a'),
            '5' => Some('s'),
            '7' => Some('t'),
            '8' => Some('b'),
            '9' => Some('g'),
            _ => None,
        })
        .collect()
}

fn squeeze(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if !out.ends_with(c) {
            out.push(c);
        }
    }
    out
}

impl Blocklist {
    pub fn parse(text: &str) -> Blocklist {
        let mut b = Blocklist::default();
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            match line.strip_prefix('*') {
                Some(w) => b.inside.extend(Word::new(w)),
                None => b.whole.extend(Word::new(line)),
            }
        }
        b
    }

    pub fn len(&self) -> usize {
        self.whole.len() + self.inside.len()
    }

    /// Whether a handle contains a blocked word.
    pub fn hits(&self, name: &str) -> bool {
        ['i', 'l'].iter().any(|&one| self.hits_as(name, one))
    }

    fn hits_as(&self, name: &str, one: char) -> bool {
        let mut parts: Vec<String> = name
            .split(|c: char| matches!(c, ' ' | '.' | '-' | '_'))
            .map(|p| fold(p, one))
            .filter(|p| !p.is_empty())
            .collect();
        parts.push(fold(name, one));
        parts.iter().any(|p| {
            let sq = squeeze(p);
            let n = p.chars().count();
            self.whole.iter().any(|w| n >= w.len && sq == w.squeezed)
                || self.inside.iter().any(|w| n >= w.len && sq.contains(&w.squeezed))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list() -> Blocklist {
        Blocklist::parse("# test list\nass\nslut\n*kurwa\n\n")
    }

    #[test]
    fn catches_disguised_words() {
        let b = list();
        for n in ["ass", "ASS", "a.s.s", "big ass", "a55", "aaasss", "s1ut", "Kurwa", "k_u_r_w_a", "xkurwax", "kuurwaa"] {
            assert!(b.hits(n), "{n}");
        }
    }

    #[test]
    fn leaves_innocent_names_alone() {
        let b = list();
        for n in ["assassin", "as", "classic", "bass guitar", "Scunthorpe", "linus", "root", "ken", "kurw"] {
            assert!(!b.hits(n), "{n}");
        }
    }

    #[test]
    fn counts_words_and_skips_comments() {
        assert_eq!(list().len(), 3);
        assert_eq!(Blocklist::parse("").len(), 0);
        assert!(!Blocklist::parse("").hits("anything"));
    }
}
