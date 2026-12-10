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
        at: [38.45, 0.0, -2.95],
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
