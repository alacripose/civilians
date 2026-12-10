//! What the civilian can find, where it is, and what it means together. Phase 6, from `:1428`.
//!
//! The contract asks for discoveries distributed across districts, optional discoveries, major
//! discoveries that can happen in any order, and a central story that stands without the optional
//! ones. This module is the register: each discovery has a district, a place, a reach and whether
//! it is optional. Nothing here is a word a player reads: an id is a key for code and tests.
//!
//! `:1436` "major discoveries can occur in different orders" and `:1438` "the central story
//! remains understandable without all optional discoveries" are the two lines this stage meets.

/// A district of the facility. The register says where a discovery is, so a test can state that
/// the discoveries are spread and not stacked in one room. `:1435`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum District {
    Intake,
    Pump,
    Foundry,
    Ruin,
}

impl District {
    pub fn name(self) -> &'static str {
        match self {
            District::Intake => "intake",
            District::Pump => "pump",
            District::Foundry => "foundry",
            District::Ruin => "ruin",
        }
    }
}

/// One thing that can be found. `optional` is the contract's own word: a discovery that is not
/// needed for the central story to stand. `:1438`.
#[derive(Clone, Copy, Debug)]
pub struct Discovery {
    /// A key for code and tests. It is never drawn.
    pub id: &'static str,
    pub district: District,
    /// Where the civilian has to be to reach it.
    pub at: [f64; 3],
    /// How near counts as reaching it.
    pub reach: f64,
    /// Not needed for the central story to stand.
    pub optional: bool,
    /// It is under something, so the body has to be low to reach it.
    pub low: bool,
}

/// The register. The card under the porter's bunk is the central one; the other three are in other
/// districts and are optional.
pub const DISCOVERIES: [Discovery; 4] = [
    Discovery {
        id: "card",
        district: District::Intake,
        at: [-8.05, 0.0, 5.35],
        reach: 1.4,
        optional: false,
        low: true,
    },
    Discovery {
        id: "fitter-tin",
        district: District::Pump,
        at: [-12.95, 0.0, -15.35],
        reach: 1.2,
        optional: true,
        low: false,
    },
    Discovery {
        id: "sweeper-tin",
        district: District::Foundry,
        at: [37.85, 0.0, -2.35],
        reach: 1.2,
        optional: true,
        low: false,
    },
    Discovery {
        id: "ruin-tally",
        district: District::Ruin,
        at: [4.2, 0.0, 20.6],
        reach: 1.3,
        optional: true,
        low: false,
    },
];

/// What an earlier discovery means now that later evidence is in. `:1437` earlier discoveries can
/// be reinterpreted by later evidence: the same place reads differently after a later find.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Meaning {
    /// Not found yet.
    Unfound,
    /// Found, and nothing found since changes it.
    Alone,
    /// Found, and a later find makes it one of a pair: the same tin in two rooms.
    Paired,
    /// Found, and a later find counts against it: the tally and the card disagree.
    Contradicted,
}

/// What a discovery means, given everything else that has been found. `:1437`.
pub fn meaning(story: &Story, id: &str) -> Meaning {
    if !story.has(id) {
        return Meaning::Unfound;
    }
    match id {
        "fitter-tin" | "sweeper-tin" => {
            let other = if id == "fitter-tin" { "sweeper-tin" } else { "fitter-tin" };
            if story.has(other) {
                Meaning::Paired
            } else {
                Meaning::Alone
            }
        }
        "card" | "ruin-tally" => {
            let other = if id == "card" { "ruin-tally" } else { "card" };
            if story.has(other) {
                Meaning::Contradicted
            } else {
                Meaning::Alone
            }
        }
        _ => Meaning::Alone,
    }
}

/// The civilian's identity, as the contract leaves it: unresolved. `:1442` the civilian's identity
/// remains unresolved. A type with one variant cannot be resolved by accident.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unresolved {
    Unresolved,
}

/// The institution's history, as the contract leaves it: partly unknowable. `:1443`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Partial {
    Partial,
}

/// What the world's state amounts to at the end. The contract names properties of the ending and
/// not a resolution: `:1440` variations reflect accumulated discoveries and relationships, `:1441`
/// the ending does not require resolving every mystery. So this is a reading of what was found and
/// who knows whom, and it resolves nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ending {
    /// How many discoveries were found.
    pub found: usize,
    /// How many of them were optional.
    pub optional: usize,
    /// How many districts they were in.
    pub districts: usize,
    /// How many machine relationships were formed.
    pub relationships: usize,
    /// The central story stands.
    pub central: bool,
    /// Always unresolved. `:1442`.
    pub identity: Unresolved,
    /// Always partial. `:1443`.
    pub institution: Partial,
}

impl Ending {
    /// Read the ending off what the world holds. `:1440`.
    pub fn of(story: &Story, relationships: usize) -> Ending {
        Ending {
            found: story.order.len(),
            optional: story.optional_found().len(),
            districts: story.districts().len(),
            relationships,
            central: story.central(),
            identity: Unresolved::Unresolved,
            institution: Partial::Partial,
        }
    }
}

/// What has been found, and in what order. The order is kept because the contract asks that
/// discoveries can happen in different orders, and a test can only state that if the order is a
/// value. `:1436`.
#[derive(Clone, Debug, Default)]
pub struct Story {
    /// The ids found, in the order they were found.
    pub order: Vec<&'static str>,
}

impl Story {
    pub fn has(&self, id: &str) -> bool {
        self.order.iter().any(|f| *f == id)
    }

    /// Record a discovery once. Returns whether this call is what found it.
    pub fn find(&mut self, id: &'static str) -> bool {
        if self.has(id) {
            return false;
        }
        self.order.push(id);
        true
    }

    /// The central story stands: every discovery that is not optional has been found. `:1438`.
    pub fn central(&self) -> bool {
        DISCOVERIES
            .iter()
            .filter(|d| !d.optional)
            .all(|d| self.has(d.id))
    }

    /// The optional discoveries found, in order. `:1438`.
    pub fn optional_found(&self) -> Vec<&'static str> {
        self.order
            .iter()
            .copied()
            .filter(|id| {
                DISCOVERIES
                    .iter()
                    .any(|d| d.id == *id && d.optional)
            })
            .collect()
    }

    /// The districts the civilian has found something in. `:1435`.
    pub fn districts(&self) -> Vec<District> {
        let mut out: Vec<District> = Vec::new();
        for id in &self.order {
            if let Some(d) = DISCOVERIES.iter().find(|d| d.id == *id) {
                if !out.contains(&d.district) {
                    out.push(d.district);
                }
            }
        }
        out
    }
}
