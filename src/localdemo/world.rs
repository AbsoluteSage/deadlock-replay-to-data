//! The map's objects that are neither heroes nor troopers: the Idol, the Rifts, the crates and the Sinner's Sacrifice
//! shrines. Four local-only families, read in the same pass as everything else.
//!
//! Every class and field here was found in the all-fields dump (`--raw=all`) of match 151579166 before a line of this
//! was written, and every family says what it could not see rather than guessing:
//!
//! * `idol`: once a second, where the Idol is. On the ground it is a `CCitadelItemPickupIdol` (team 4 when it spawns in
//!   the middle, the dropping side's team when a carrier dies); carried, the carrier holds a `CCitadel_Ability_GoldenIdol`
//!   whose `m_hOwnerEntity` is the carrier's pawn. A carry that ends with no pickup on the ground within two seconds is
//!   written as one `state = 2` row: the Idol left the map, which is a delivery.
//! * `rifts`: once a second while a Rift is live, from the game rules' `m_pGameRules.m_*Koth*` fields ("Koth" is the
//!   game's internal name for a Rift), plus one `state = 0` row the second its spawner appears.
//! * `crates`: one row per `CCitadel_BreakableProp`: where it stood, when it appeared, and when it was deleted. Not every
//!   deletion is a break. Measured on match 151579166: 499 crates are deleted in the same second (4:00) and 101 more at
//!   6:00, each exactly 60 s after it appeared, with no field changing in between; the game takes them out of the
//!   recording, nobody broke 600 crates at once. A deletion that is part of a batch of three or more in one second,
//!   exactly 60 s after the crate appeared, is written as `gone`; every other deletion is `broke`. A crate still
//!   standing when the recording stops has neither.
//! * `sinners`: one row per change of a `CNPC_Neutral_SinnersSacrifice`'s health or vault state, at second resolution.

use super::{Keys, Kind, Table, SHIFT, TICK_RATE};
use std::collections::{BTreeMap, HashMap};

pub(super) const IDOL_GROUND: &str = "CCitadelItemPickupIdol";
pub(super) const IDOL_HELD: &str = "CCitadel_Ability_GoldenIdol";
pub(super) const RIFT_SPAWNER: &str = "CCitadelItemKothSpawner";
pub(super) const CRATE: &str = "CCitadel_BreakableProp";
pub(super) const SINNER: &str = "CNPC_Neutral_SinnersSacrifice";

/// The classes this module needs decoded, on top of the pawn and the game rules the other families already ask for.
pub(super) const CLASSES: &[&str] = &[IDOL_GROUND, IDOL_HELD, RIFT_SPAWNER, CRATE, SINNER];

/// The wire's sides are 2 and 3; the page's are 0 and 1, and anything else (4 is the map's own neutral) is 2.
fn side(raw: i64) -> i64 {
    match raw {
        2 => 0,
        3 => 1,
        _ => 2,
    }
}

pub(super) const IDOL: &[(&str, Kind)] = &[
    ("t", Kind::ReqI64),
    ("state", Kind::ReqI64),
    ("team", Kind::ReqI64),
    ("hero", Kind::ReqI64),
    ("x", Kind::OptF64),
    ("y", Kind::OptF64),
];

pub(super) const RIFT: &[(&str, Kind)] = &[
    ("t", Kind::ReqI64),
    ("num", Kind::ReqI64),
    ("state", Kind::ReqI64),
    ("team", Kind::ReqI64),
    ("p0", Kind::OptF64),
    ("p1", Kind::OptF64),
    ("n0", Kind::ReqI64),
    ("n1", Kind::ReqI64),
    ("x", Kind::OptF64),
    ("y", Kind::OptF64),
];

pub(super) const CRATES: &[(&str, Kind)] = &[
    ("id", Kind::ReqI64),
    ("born", Kind::ReqI64),
    ("broke", Kind::OptI64),
    ("gone", Kind::OptI64),
    ("x", Kind::OptF64),
    ("y", Kind::OptF64),
];

pub(super) const SINNERS: &[(&str, Kind)] = &[
    ("t", Kind::ReqI64),
    ("id", Kind::ReqI64),
    ("hp", Kind::ReqI64),
    ("hp_max", Kind::ReqI64),
    ("state", Kind::ReqI64),
    ("souls", Kind::ReqI64),
    ("x", Kind::OptF64),
    ("y", Kind::OptF64),
];

#[derive(Clone, Copy)]
struct IdolRow {
    state: i64,
    team: i64,
    hero: i64,
    at: Option<(f64, f64)>,
}

#[derive(Clone, Copy)]
struct RiftRow {
    num: i64,
    state: i64,
    team: i64,
    p: [Option<f64>; 2],
    n: [i64; 2],
    at: Option<(f64, f64)>,
}

struct Crate {
    born: i64,
    broke: Option<i64>,
    at: Option<(f64, f64)>,
}

#[derive(Clone, Copy, PartialEq)]
struct SinnerRow {
    hp: i64,
    hp_max: i64,
    state: i64,
    souls: i64,
    at: Option<(f64, f64)>,
}

/// The game rules' Rift fields, resolved once.
struct RiftKeys {
    started: Option<u64>,
    scoring: Option<u64>,
    location: Option<u64>,
    progress: [Option<u64>; 2],
    capturers: [Option<u64>; 2],
}

/// Everything this module keeps. Lives on the `Sink` as `world`.
#[derive(Default)]
pub struct World {
    keys: HashMap<String, Keys>,
    hero_key: Option<Option<u64>>,
    owner_key: HashMap<String, Option<u64>>,
    other_keys: HashMap<(String, &'static str), Option<u64>>,
    rift_keys: Option<RiftKeys>,
    idol: BTreeMap<i64, IdolRow>,
    rift: BTreeMap<i64, RiftRow>,
    rift_live: bool,
    rift_num: i64,
    crates: BTreeMap<i64, Crate>,
    sinners: BTreeMap<(i64, i64), SinnerRow>,
    sinner_last: HashMap<i64, SinnerRow>,
    /// Diagnostics, printed by the binary beside the other counters.
    pub idol_carrier_unresolved: i64,
    pub rifts_seen: i64,
}

/// An entity handle as one number that a reused slot cannot collide with.
fn handle(index: i32, serial: u32) -> i64 {
    ((serial as i64) << 14) | index as i64
}

impl World {
    fn keys_for(&mut self, ctx: &boon::Context, class: &str) -> Option<&Keys> {
        if !self.keys.contains_key(class) {
            let serializer = ctx.serializers().get(class)?;
            self.keys.insert(class.to_string(), Keys::resolve(serializer));
        }
        self.keys.get(class)
    }

    fn field(&mut self, ctx: &boon::Context, class: &str, name: &'static str) -> Option<u64> {
        let k = (class.to_string(), name);
        if let Some(v) = self.other_keys.get(&k) {
            return *v;
        }
        let v = ctx
            .serializers()
            .get(class)
            .and_then(|s| s.resolve_field_key(name));
        self.other_keys.insert(k, v);
        v
    }

    /// One tick. Creations and deletions are read every tick (a crate breaks between two samples); the rest once a
    /// second, from the container, which holds what every entity's last packet said.
    pub(super) fn observe(&mut self, ctx: &boon::Context) {
        let tick = ctx.tick() as i64;
        let second = tick / TICK_RATE;

        let changes: Vec<(boon::EntityChangeKind, i32, u32)> = ctx
            .entities()
            .entity_changes()
            .iter()
            .filter(|c| c.class_name.as_ref() == CRATE)
            .map(|c| (c.kind, c.index, c.serial))
            .collect();
        for (kind, index, serial) in changes {
            let id = handle(index, serial);
            match kind {
                boon::EntityChangeKind::Deleted => {
                    if let Some(c) = self.crates.get_mut(&id) {
                        c.broke.get_or_insert(second);
                    }
                }
                boon::EntityChangeKind::LeftPvs => {}
                _ => {
                    if !self.crates.contains_key(&id) {
                        let at = match (ctx.entities().get(index), self.keys_for(ctx, CRATE)) {
                            (Some(e), Some(k)) => k.position(e),
                            _ => None,
                        };
                        self.crates.insert(
                            id,
                            Crate {
                                born: second,
                                broke: None,
                                at,
                            },
                        );
                    }
                }
            }
        }

        if tick % TICK_RATE != 0 {
            return;
        }
        self.sample_idol(ctx, second);
        self.sample_rift(ctx, second);
        self.sample_sinners(ctx, second);
    }

    fn sample_idol(&mut self, ctx: &boon::Context, second: i64) {
        // Carried wins over on the ground: in the tick a carrier picks it up, both can exist for a moment.
        let held: Option<(i32, u32)> = ctx
            .entities()
            .iter()
            .find(|(_, e)| e.class_name.as_ref() == IDOL_HELD)
            .map(|(i, e)| (i, e.serial));
        if let Some((index, _)) = held {
            if !self.owner_key.contains_key(IDOL_HELD) {
                let k = ctx
                    .serializers()
                    .get(IDOL_HELD)
                    .and_then(|s| s.resolve_field_key("m_hOwnerEntity"));
                self.owner_key.insert(IDOL_HELD.to_string(), k);
            }
            let owner_key = self.owner_key[IDOL_HELD];
            let owner = ctx
                .entities()
                .get(index)
                .and_then(|e| e.get_u64(owner_key))
                .map(|h| h as u32);
            let pawn = owner.and_then(|h| ctx.entities().get((h & boon::ENTITY_HANDLE_INDEX_MASK) as i32));
            match pawn {
                Some(p) => {
                    let class = p.class_name.to_string();
                    if self.hero_key.is_none() {
                        self.hero_key = Some(
                            ctx.serializers()
                                .get(&class)
                                .and_then(|s| s.resolve_field_key("m_CCitadelHeroComponent.m_spawnedHero.m_nHeroID")),
                        );
                    }
                    let hero = p.get_i64(self.hero_key.flatten());
                    let team_key = self.field(ctx, &class, "m_iTeamNum");
                    let team = side(p.get_i64(team_key));
                    let at = self.keys_for(ctx, &class).and_then(|k| k.position(p));
                    self.idol.insert(
                        second,
                        IdolRow {
                            state: 1,
                            team,
                            hero,
                            at,
                        },
                    );
                }
                None => self.idol_carrier_unresolved += 1,
            }
            return;
        }
        let ground: Option<i32> = ctx
            .entities()
            .iter()
            .find(|(_, e)| e.class_name.as_ref() == IDOL_GROUND)
            .map(|(i, _)| i);
        if let Some(index) = ground {
            let team_key = self.field(ctx, IDOL_GROUND, "m_iTeamNum");
            let Some(e) = ctx.entities().get(index) else {
                return;
            };
            let team = side(e.get_i64(team_key));
            let at = self.keys_for(ctx, IDOL_GROUND).and_then(|k| k.position(e));
            self.idol.insert(
                second,
                IdolRow {
                    state: 0,
                    team,
                    hero: 0,
                    at,
                },
            );
        }
    }

    fn sample_rift(&mut self, ctx: &boon::Context, second: i64) {
        // The spawner lives for a few ticks and is the announcement: where the next Rift will open.
        let spawner: Option<i32> = ctx
            .entities()
            .iter()
            .find(|(_, e)| e.class_name.as_ref() == RIFT_SPAWNER)
            .map(|(i, _)| i);
        if let Some(index) = spawner {
            if let Some(e) = ctx.entities().get(index) {
                let at = self.keys_for(ctx, RIFT_SPAWNER).and_then(|k| k.position(e));
                self.rift.entry(second).or_insert(RiftRow {
                    num: self.rift_num + 1,
                    state: 0,
                    team: 2,
                    p: [None, None],
                    n: [0, 0],
                    at,
                });
            }
        }
        let Some((_, rules)) = ctx
            .entities()
            .iter()
            .find(|(_, e)| e.class_name.as_ref() == super::GAME_RULES)
        else {
            return;
        };
        if self.rift_keys.is_none() {
            let Some(s) = ctx.serializers().get(super::GAME_RULES) else {
                return;
            };
            let k = |n: &str| s.resolve_field_key(&format!("m_pGameRules.{n}"));
            self.rift_keys = Some(RiftKeys {
                started: k("m_timeKothCashInStarted"),
                scoring: k("m_nKothScoringTeam"),
                location: k("m_vKothCashInCurrentLocation"),
                progress: [
                    k("m_vecTeamKothStates.0.m_flCaptureProgressFrac"),
                    k("m_vecTeamKothStates.1.m_flCaptureProgressFrac"),
                ],
                capturers: [
                    k("m_vecTeamKothStates.0.m_nCapturerCount"),
                    k("m_vecTeamKothStates.1.m_nCapturerCount"),
                ],
            });
        }
        let k = self.rift_keys.as_ref().expect("resolved just above");
        let started = rules.get_f32(k.started);
        let live = started > 0.0 && started.is_finite();
        if !live {
            self.rift_live = false;
            return;
        }
        if !self.rift_live {
            self.rift_live = true;
            self.rift_num += 1;
            self.rifts_seen += 1;
        }
        let loc = rules.get_vector3(k.location);
        // After a Rift the game parks the location at FLT_MAX, which is finite, so a size check and not `is_finite`.
        let at = (loc != [0.0; 3] && loc.iter().all(|c| c.abs() < 1.0e6))
            .then(|| (loc[0] as f64 + SHIFT[0], loc[1] as f64 + SHIFT[1]));
        let frac = |key: Option<u64>| {
            rules
                .field_value(key)
                .map(|_| rules.get_f32(key) as f64)
                .filter(|v| v.is_finite())
        };
        let row = RiftRow {
            num: self.rift_num,
            state: 1,
            // `m_nKothScoringTeam` is -1 (or 0) while contested and the side's wire number once it has scored.
            team: side(rules.get_i64(k.scoring)),
            p: [frac(k.progress[0]), frac(k.progress[1])],
            n: [rules.get_i64(k.capturers[0]), rules.get_i64(k.capturers[1])],
            at,
        };
        self.rift.insert(second, row);
    }

    fn sample_sinners(&mut self, ctx: &boon::Context, second: i64) {
        let found: Vec<(i32, u32)> = ctx
            .entities()
            .iter()
            .filter(|(_, e)| e.class_name.as_ref() == SINNER)
            .map(|(i, e)| (i, e.serial))
            .collect();
        if found.is_empty() {
            return;
        }
        let hp = self.field(ctx, SINNER, "m_iHealth");
        let hp_max = self.field(ctx, SINNER, "m_iMaxHealth");
        let state = self.field(ctx, SINNER, "m_iVaultState");
        let souls = self.field(ctx, SINNER, "m_nGoldToGiveOnDamage");
        for (index, serial) in found {
            let id = handle(index, serial);
            let Some(e) = ctx.entities().get(index) else {
                continue;
            };
            let at = self.keys_for(ctx, SINNER).and_then(|k| k.position(e));
            let row = SinnerRow {
                hp: e.get_i64(hp),
                hp_max: e.get_i64(hp_max),
                state: e.get_i64(state),
                souls: e.get_i64(souls),
                at,
            };
            let same = self
                .sinner_last
                .get(&id)
                .map(|p| p.hp == row.hp && p.state == row.state && p.souls == row.souls)
                .unwrap_or(false);
            if !same {
                self.sinners.insert((second, id), row);
                self.sinner_last.insert(id, row);
            }
        }
    }

    pub(super) fn idol_table(&self) -> Table {
        let mut t = Table::new(IDOL);
        let mut push = |s: i64, r: &IdolRow| {
            t.i64("t", Some(s));
            t.i64("state", Some(r.state));
            t.i64("team", Some(r.team));
            t.i64("hero", Some(r.hero));
            t.f64("x", r.at.map(|v| v.0));
            t.f64("y", r.at.map(|v| v.1));
        };
        let rows: Vec<(i64, IdolRow)> = self.idol.iter().map(|(s, r)| (*s, *r)).collect();
        for (i, (s, r)) in rows.iter().enumerate() {
            push(*s, r);
            // The end of a carry: the next row is not within two seconds, or it is not the Idol on the ground. A carry
            // that ends with the Idol nowhere on the map is a delivery, written once, where the carrier was.
            if r.state == 1 {
                let next = rows.get(i + 1);
                let continues = next.map(|(ns, _)| *ns - *s <= 2).unwrap_or(false);
                if !continues {
                    push(
                        *s + 1,
                        &IdolRow {
                            state: 2,
                            ..*r
                        },
                    );
                }
            }
        }
        t
    }

    pub(super) fn rift_table(&self) -> Table {
        let mut t = Table::new(RIFT);
        for (s, r) in &self.rift {
            t.i64("t", Some(*s));
            t.i64("num", Some(r.num));
            t.i64("state", Some(r.state));
            t.i64("team", Some(r.team));
            t.f64("p0", r.p[0]);
            t.f64("p1", r.p[1]);
            t.i64("n0", Some(r.n[0]));
            t.i64("n1", Some(r.n[1]));
            t.f64("x", r.at.map(|v| v.0));
            t.f64("y", r.at.map(|v| v.1));
        }
        t
    }

    pub(super) fn crates_table(&self) -> Table {
        let mut t = Table::new(CRATES);
        let mut batch: HashMap<i64, i64> = HashMap::new();
        for c in self.crates.values() {
            if let Some(b) = c.broke {
                *batch.entry(b).or_insert(0) += 1;
            }
        }
        for (id, c) in &self.crates {
            let removed = c
                .broke
                .map(|b| (b - c.born - 60).abs() <= 1 && batch.get(&b).copied().unwrap_or(0) >= 3)
                .unwrap_or(false);
            t.i64("id", Some(*id));
            t.i64("born", Some(c.born));
            t.i64("broke", if removed { None } else { c.broke });
            t.i64("gone", if removed { c.broke } else { None });
            t.f64("x", c.at.map(|v| v.0));
            t.f64("y", c.at.map(|v| v.1));
        }
        t
    }

    pub(super) fn sinners_table(&self) -> Table {
        let mut t = Table::new(SINNERS);
        for ((s, id), r) in &self.sinners {
            t.i64("t", Some(*s));
            t.i64("id", Some(*id));
            t.i64("hp", Some(r.hp));
            t.i64("hp_max", Some(r.hp_max));
            t.i64("state", Some(r.state));
            t.i64("souls", Some(r.souls));
            t.f64("x", r.at.map(|v| v.0));
            t.f64("y", r.at.map(|v| v.1));
        }
        t
    }
}
