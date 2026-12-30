//! Handles on the top ten: which characters are allowed and how long one may
//! be. Shared with the score server (server/), which includes this file.

pub const NAME_MAX: usize = 12;

/// Characters allowed in a handle: letters, digits and a little punctuation.
pub fn name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ' ')
}

/// A handle with only allowed characters, at most NAME_MAX long.
pub fn clean_name(s: &str) -> String {
    s.chars()
        .filter(|&c| name_char(c))
        .take(NAME_MAX)
        .collect::<String>()
        .trim()
        .to_string()
}

/// A handle as a board shows it: either a clean handle, or a name the world
/// board has hashed out (only `#`).
pub fn display_name(s: &str) -> String {
    if !s.is_empty() && s.chars().all(|c| c == '#') {
        s.chars().take(NAME_MAX).collect()
    } else {
        clean_name(s)
    }
}

/// A hashed-out handle of the same length, at least three marks.
pub fn hashed(s: &str) -> String {
    "#".repeat(s.chars().count().clamp(3, NAME_MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashed_names_survive_display_but_not_cleaning() {
        assert_eq!(clean_name("#####"), "");
        assert_eq!(display_name("#####"), "#####");
        assert_eq!(display_name("ab#c"), "abc");
        assert_eq!(hashed("ab"), "###");
        assert_eq!(hashed("abcdefghijklmnop"), "############");
    }
}
