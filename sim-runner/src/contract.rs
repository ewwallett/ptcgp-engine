//! The cross-process contract. Anything serialised here is consumed by
//! ptcgp-studio, which must never link this crate. Changing a field name here
//! is a breaking change to a public interface — bump SCHEMA_VERSION.

use serde::{Deserialize, Serialize};

/// Bump when any field is renamed, removed, or changes meaning.
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatrixDocument {
    pub schema_version: u32,
    /// Short commit hash of the engine that produced this. Part of the cache key.
    pub engine_commit: String,
    /// Set code of the card pool, e.g. "A4b". Part of the cache key.
    pub card_pool_version: String,
    /// Games simulated per matchup. Part of the cache key.
    pub samples: u64,
    /// RFC 3339 timestamp. Informational only, never part of the cache key.
    pub generated_at: String,
    /// Which bot policy produced these numbers. Published alongside every win
    /// rate, because the numbers measure the deck under this policy and no other.
    pub bot_policy: String,
    pub decks: Vec<DeckRef>,
    pub matchups: Vec<Matchup>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeckRef {
    /// Stable kebab-case identifier, referenced by Matchup.deck_a / deck_b.
    pub id: String,
    /// Display name, safe to render.
    pub name: String,
    /// Hash of the decklist that produced these results. Part of the cache key.
    pub list_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Matchup {
    pub deck_a: String,
    pub deck_b: String,
    /// True when deck A went first. Play and draw are reported separately
    /// because going first is a large effect in this game.
    pub on_the_play: bool,
    pub games: u64,
    pub wins_a: u64,
    /// Games that ended without a winner. Excluded from wins, included in games.
    pub draws: u64,
    /// wins_a / games. Draws count against A, which is the conservative reading.
    pub win_rate_a: f64,
    /// 95% Wald interval on win_rate_a. Required — never optional, never null.
    pub ci95: [f64; 2],
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> MatrixDocument {
        MatrixDocument {
            schema_version: SCHEMA_VERSION,
            engine_commit: "abc1234".to_string(),
            card_pool_version: "A4b".to_string(),
            samples: 10_000,
            generated_at: "2026-08-08T12:00:00Z".to_string(),
            bot_policy: "default".to_string(),
            decks: vec![DeckRef {
                id: "darkrai-magnezone".to_string(),
                name: "Darkrai / Magnezone".to_string(),
                list_hash: "sha256:0000".to_string(),
            }],
            matchups: vec![Matchup {
                deck_a: "darkrai-magnezone".to_string(),
                deck_b: "gyarados-ex".to_string(),
                on_the_play: true,
                games: 10_000,
                wins_a: 6140,
                draws: 20,
                win_rate_a: 0.614,
                ci95: [0.604_458, 0.623_542],
            }],
        }
    }

    #[test]
    fn serialises_to_camel_case_json() {
        let json = serde_json::to_string(&sample()).expect("serialise");
        assert!(json.contains("\"schemaVersion\":1"), "got {json}");
        assert!(json.contains("\"winRateA\":0.614"), "got {json}");
        assert!(json.contains("\"onThePlay\":true"), "got {json}");
        assert!(
            !json.contains("win_rate_a"),
            "snake_case leaked into the contract"
        );
    }

    #[test]
    fn round_trips_through_json() {
        let json = serde_json::to_string(&sample()).expect("serialise");
        let back: MatrixDocument = serde_json::from_str(&json).expect("deserialise");
        assert_eq!(back.matchups[0].wins_a, 6140);
        assert_eq!(back.decks[0].id, "darkrai-magnezone");
    }
}
