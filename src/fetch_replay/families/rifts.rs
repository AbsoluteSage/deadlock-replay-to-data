//! `rifts`: The Rifts: once a second while one is live, plus the second its spawner appears.
//!
//! Built by `localdemo::world`; see that module for the classes and fields it reads.

use crate::fetch_replay::extract::Extractor;

pub struct Rifts;

impl Extractor for Rifts {
    fn id(&self) -> &'static str {
        "rifts"
    }

    fn s(&self) -> i64 {
        1
    }

    fn est(&self) -> i64 {
        2_000
    }
}
