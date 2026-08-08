//! Deterministic fake matrix. Deleted in plan 1 once the engine is wired in.
//! Numbers here are NOT real and must never be published.

use crate::contract::{DeckRef, Matchup, MatrixDocument, SCHEMA_VERSION};
use crate::stats::wald_ci95;

const STUB_DECKS: [(&str, &str); 4] = [
    ("darkrai-magnezone", "Darkrai / Magnezone"),
    ("gyarados-ex", "Gyarados ex"),
    ("celebi-serperior", "Celebi / Serperior"),
    ("charizard-arcanine", "Charizard / Arcanine"),
];

/// Deterministic pseudo-random win count derived from the deck names, so that
/// repeated runs are byte-identical and usable as a test fixture.
fn fake_wins(a: &str, b: &str, on_the_play: bool, games: u64) -> u64 {
    let seed: u64 = a.bytes().map(u64::from).sum::<u64>() * 31
        + b.bytes().map(u64::from).sum::<u64>()
        + u64::from(on_the_play) * 7;
    // Map into roughly [0.35, 0.65] so intervals stay in the well-behaved regime.
    let rate = 0.35 + f64::from((seed % 300) as u32) / 1000.0;
    (games as f64 * rate).round() as u64
}

pub fn stub_matrix(set: &str, samples: u64) -> MatrixDocument {
    let decks: Vec<DeckRef> = STUB_DECKS
        .iter()
        .map(|(id, name)| DeckRef {
            id: (*id).to_string(),
            name: (*name).to_string(),
            list_hash: format!("sha256:stub-{id}"),
        })
        .collect();

    let mut matchups = Vec::new();
    for a in &decks {
        for b in &decks {
            if a.id == b.id {
                continue;
            }
            for on_the_play in [true, false] {
                let wins_a = fake_wins(&a.id, &b.id, on_the_play, samples);
                let (lo, hi) = wald_ci95(wins_a, samples);
                matchups.push(Matchup {
                    deck_a: a.id.clone(),
                    deck_b: b.id.clone(),
                    on_the_play,
                    games: samples,
                    wins_a,
                    draws: 0,
                    win_rate_a: wins_a as f64 / samples as f64,
                    ci95: [lo, hi],
                });
            }
        }
    }

    MatrixDocument {
        schema_version: SCHEMA_VERSION,
        engine_commit: "stub0000".to_string(),
        card_pool_version: set.to_string(),
        samples,
        generated_at: "1970-01-01T00:00:00Z".to_string(),
        bot_policy: "stub".to_string(),
        decks,
        matchups,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stub_matrix_is_deterministic() {
        let a = stub_matrix("A4b", 10_000);
        let b = stub_matrix("A4b", 10_000);
        assert_eq!(
            serde_json::to_string(&a).unwrap(),
            serde_json::to_string(&b).unwrap()
        );
    }

    #[test]
    fn stub_matrix_covers_every_ordered_pair_on_play_and_draw() {
        let m = stub_matrix("A4b", 1_000);
        let n = m.decks.len();
        // ordered pairs excluding mirrors, times play and draw
        assert_eq!(m.matchups.len(), n * (n - 1) * 2);
    }

    #[test]
    fn every_matchup_carries_an_interval_containing_its_win_rate() {
        for mu in stub_matrix("A4b", 10_000).matchups {
            assert!(
                mu.ci95[0] <= mu.win_rate_a && mu.win_rate_a <= mu.ci95[1],
                "{} vs {}: {} outside [{}, {}]",
                mu.deck_a,
                mu.deck_b,
                mu.win_rate_a,
                mu.ci95[0],
                mu.ci95[1]
            );
        }
    }
}
