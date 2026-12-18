//! `casts`: notable ability uses, from `k_EUserMessage_ImportantAbilityUsed` (365).
//!
//! One row per use: `t` (second), `slot` (lobby slot), `ability` (the same id space as `items.item`: MurmurHash2, seed
//! `0x31415926`, of the lowercased class name). This is a highlight list, not every cast: the message is only sent for
//! notable abilities. Appended last in the registry, so no existing artifact number moves.
//!
//! EXPERIMENTAL: written by an outside contributor, compare against `cooldown_counts` before relying on it.

use crate::fetch_replay::extract::Extractor;

pub struct Casts;

impl Extractor for Casts {
    fn id(&self) -> &'static str {
        "casts"
    }

    /// An event at a second, like a purchase or a death.
    fn s(&self) -> i64 {
        1
    }

    /// 2 208 events on a 44 min match; 8 000 is a ceiling.
    fn est(&self) -> i64 {
        8_000
    }
}
