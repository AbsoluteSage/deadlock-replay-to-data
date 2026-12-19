//! `heroHits`: one row per hero-to-hero damage message: tick, attacker seat, victim seat, ability id, damage, hitgroup, damage kind.
//!
//! Appended after `casts`, so no existing artifact number moves. Filled in `localdemo::Sink`.

use crate::fetch_replay::extract::Extractor;

pub struct HeroHits;

impl Extractor for HeroHits {
    fn id(&self) -> &'static str {
        "heroHits"
    }

    /// An event at a second.
    fn s(&self) -> i64 {
        1
    }

    /// A ceiling, not an expectation.
    fn est(&self) -> i64 {
        30000
    }
}
