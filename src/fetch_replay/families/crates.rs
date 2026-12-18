//! `crates`: The crates: one row per crate, with when it appeared and when it broke. No time axis, so `s` is 0.
//!
//! Built by `localdemo::world`; see that module for the classes and fields it reads.

use crate::fetch_replay::extract::Extractor;

pub struct Crates;

impl Extractor for Crates {
    fn id(&self) -> &'static str {
        "crates"
    }

    fn s(&self) -> i64 {
        0
    }

    fn est(&self) -> i64 {
        4_000
    }
}
