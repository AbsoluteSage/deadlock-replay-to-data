//! `idol`: The Idol: once a second while it is on the map, plus one row for each delivery.
//!
//! Built by `localdemo::world`; see that module for the classes and fields it reads.

use crate::fetch_replay::extract::Extractor;

pub struct Idol;

impl Extractor for Idol {
    fn id(&self) -> &'static str {
        "idol"
    }

    fn s(&self) -> i64 {
        1
    }

    fn est(&self) -> i64 {
        6_000
    }
}
