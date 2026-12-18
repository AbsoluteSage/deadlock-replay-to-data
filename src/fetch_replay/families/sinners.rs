//! `sinners`: Sinner's Sacrifice: one row per change of a shrine's health or state.
//!
//! Built by `localdemo::world`; see that module for the classes and fields it reads.

use crate::fetch_replay::extract::Extractor;

pub struct Sinners;

impl Extractor for Sinners {
    fn id(&self) -> &'static str {
        "sinners"
    }

    fn s(&self) -> i64 {
        1
    }

    fn est(&self) -> i64 {
        4_000
    }
}
