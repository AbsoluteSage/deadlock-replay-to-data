//! `abilityNotice`: `k_EUserMsg_AbilityNotify`: an ability landed a status on a hero. attacker, victim, ability, status impact.
//!
//! Appended after `casts`, so no existing artifact number moves. Filled in `localdemo::Sink`.

use crate::fetch_replay::extract::Extractor;

pub struct AbilityNotice;

impl Extractor for AbilityNotice {
    fn id(&self) -> &'static str {
        "abilityNotice"
    }

    /// An event at a second.
    fn s(&self) -> i64 {
        1
    }

    /// A ceiling, not an expectation.
    fn est(&self) -> i64 {
        3000
    }
}
