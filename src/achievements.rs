//! Achievements: kept with the top ten (scores.rs, as `ach` lines), shown on
//! the menu, announced in a banner when earned.

pub(crate) struct Achievement {
    pub(crate) id: &'static str,
    pub(crate) title: &'static str,
    pub(crate) how: &'static str,
}

pub(crate) const ALL: &[Achievement] = &[
    Achievement { id: "uptime", title: "99.999% uptime", how: "Finish a level without losing a machine" },
    Achievement { id: "merged", title: "Merged anyway", how: "Revert the \"Just for Fun\" Architect" },
    Achievement { id: "thread", title: "Read the whole thread", how: "Mark 10 LKML mails read in one game" },
    Achievement { id: "webscale", title: "/dev/null is web scale", how: "Recycle 5 ISOs in a quick run" },
    Achievement { id: "vacuum", title: "VACUUM FULL", how: "Let the elephant clean the floor" },
    Achievement { id: "haiku", title: "BeOS lives", how: "Keep the Haiku box clean until it compiles" },
    Achievement { id: "slashdot", title: "Survived the /. effect", how: "Finish a slashdotted level" },
    Achievement { id: "level10", title: "Senior sysadmin", how: "Reach level 10" },
];

pub(crate) fn get(id: &str) -> Option<&'static Achievement> {
    ALL.iter().find(|a| a.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_text_fits() {
        for (i, a) in ALL.iter().enumerate() {
            assert!(ALL[i + 1..].iter().all(|b| b.id != a.id), "{} twice", a.id);
            assert!(a.title.len() <= 24 && a.how.len() <= 44, "{} too long", a.id);
            assert!(!a.id.contains(['\t', '\n']));
        }
        assert_eq!(get("uptime").unwrap().title, "99.999% uptime");
        assert!(get("nope").is_none());
    }
}
