//! `heroStatus`: modifiers one hero puts on another (stuns, slows, hooks, parries, lock-ons): apply and removal with duration.
//!
//! Appended after `casts`, so no existing artifact number moves. Filled in `localdemo::Sink`.

use crate::fetch_replay::extract::Extractor;

pub struct HeroStatus;

impl Extractor for HeroStatus {
    fn id(&self) -> &'static str {
        "heroStatus"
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
