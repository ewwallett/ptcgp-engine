//! Statistics for reported win rates. Pure functions, no I/O.

/// 95% Wald confidence interval on a Bernoulli proportion, clamped to [0, 1].
///
/// Caveat, deliberately not hidden: at p near 0 or 1 the Wald interval collapses
/// to near-zero width and is known to under-cover. At the sample sizes this
/// project uses (n >= 1000) and the win rates it reports (rarely outside
/// [0.15, 0.85]) that regime does not arise, and the simplicity is worth more
/// than a Wilson interval here. If a matchup ever reports p outside [0.02, 0.98],
/// the interval must not be trusted.
pub fn wald_ci95(wins: u64, games: u64) -> (f64, f64) {
    if games == 0 {
        return (0.0, 0.0);
    }
    let n = games as f64;
    let p = wins as f64 / n;
    let half_width = 1.96 * (p * (1.0 - p) / n).sqrt();
    ((p - half_width).max(0.0), (p + half_width).min(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wald_ci95_matches_hand_computed_value() {
        // p = 0.6140, half-width = 1.96 * sqrt(0.614 * 0.386 / 10000) = 0.0095419
        let (lo, hi) = wald_ci95(6140, 10_000);
        assert!((lo - 0.604_458).abs() < 1e-5, "lo was {lo}");
        assert!((hi - 0.623_542).abs() < 1e-5, "hi was {hi}");
    }

    #[test]
    fn wald_ci95_clamps_to_the_unit_interval() {
        let (lo, hi) = wald_ci95(0, 100);
        assert_eq!(lo, 0.0);
        assert!(
            hi < 1e-9,
            "a zero-win sample must not produce a positive upper bound"
        );
    }

    #[test]
    fn wald_ci95_of_an_empty_sample_is_degenerate() {
        assert_eq!(wald_ci95(0, 0), (0.0, 0.0));
    }
}
