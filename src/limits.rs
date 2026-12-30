//! What a believable score looks like, for the world top ten. The score
//! server (server/) includes this file; the game's tests check it against
//! the real rules, so a change to the scoring cannot quietly make honest
//! scores look fake.
//!
//! The limits are wide on purpose: they stop made-up numbers, not a careful
//! cheat.

/// The highest level a score may claim.
pub const LEVEL_MAX: u32 = 99;

/// Penguinistas in a level's wave (game.rs: `wave_total`).
pub fn wave_total(level: u32) -> u32 {
    4 + level * 2
}

/// Seconds between spawns (game.rs: `spawn_gap`).
pub fn spawn_gap(level: u32) -> f32 {
    (2.6 - level as f32 * 0.15).max(0.9)
}

/// Most points one level can give, with a wide margin. A very good level 10
/// is worth about 130 000 points; this allows 480 000. The game's tests
/// check a generous best case against it for levels 1 to 20.
pub fn level_cap(level: u32) -> u64 {
    let l = level as u64;
    4_000 * l * l + 8_000 * l
}

/// Most points a game that reached `level` can have.
pub fn max_score(level: u32) -> u64 {
    (1..=level).map(level_cap).sum()
}

/// Fewest seconds a game needs to reach `level`: the levels before it must
/// each spawn their wave. Spawning can run up to about twice as fast (the
/// /. traffic spike), so this takes 30% of the calm pace.
pub fn min_seconds(level: u32) -> f32 {
    (1..level).map(|l| 0.3 * (wave_total(l) - 1) as f32 * spawn_gap(l)).sum()
}

/// Whether a score could have come from a real game of this length.
pub fn plausible(score: u64, level: u32, seconds: f32) -> bool {
    (1..=LEVEL_MAX).contains(&level) && score > 0 && score <= max_score(level) && seconds >= min_seconds(level)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_grow_with_the_level() {
        assert!(max_score(1) >= 6_000);
        assert!(max_score(10) > max_score(9));
        assert_eq!(min_seconds(1), 0.0);
        assert!(min_seconds(10) > 30.0);
        assert!(plausible(12_000, 3, 600.0));
        assert!(!plausible(999_999_999, 3, 600.0));
        assert!(!plausible(12_000, 10, 5.0));
        assert!(!plausible(0, 1, 10.0));
        assert!(!plausible(10, 100, 1e9));
    }
}
