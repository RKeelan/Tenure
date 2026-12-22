//! The reference towns checked in as city directories under `cities/`, one for each historical
//! ruleset that has one, and what their descriptions share.
//!
//! `docs/specs/reference-towns.md` describes each town. Another crate's tests can load a town
//! from its directory or build it from its description.

mod high_medieval_france;

use std::path::{Path, PathBuf};

use tenure_core::document::Id;
use tenure_core::layers::holdings::HoldingRecord;
use tenure_core::layers::region::{LandArea, RouteLegRecord, RouteRecord, RuralUnitRecord};

use super::{Authored, Establishment, Lot, Operator, Spot, Town, Water};

pub use high_medieval_france::high_medieval_france;

/// A reference town checked in as a city directory.
#[derive(Clone, Copy, Debug)]
pub struct CheckedIn {
    /// The name of its directory under `cities/` and of its ruleset under `rulesets/`.
    pub name: &'static str,
    /// Its description.
    pub town: fn() -> Town,
}

/// Every reference town checked in.
pub const CHECKED_IN: &[CheckedIn] = &[CheckedIn {
    name: "high-medieval-france",
    town: high_medieval_france,
}];

impl CheckedIn {
    /// Its city directory. A test that opens it as a city directory works on a copy, since
    /// opening one writes to it.
    #[must_use]
    pub fn directory(&self) -> PathBuf {
        repository().join("cities").join(self.name)
    }

    /// The directory of its ruleset.
    #[must_use]
    pub fn ruleset(&self) -> PathBuf {
        repository().join("rulesets").join(self.name)
    }
}

/// The root of the repository.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The identifier or ruleset key `text`.
fn key(text: &str) -> Id {
    Id::new(text).expect("a town's description gives valid identifiers")
}

/// `lots` with the widths `widths`, in order.
fn widths<const N: usize>(widths: [u32; N], lots: [Lot; N]) -> Vec<Lot> {
    lots.into_iter()
        .zip(widths)
        .map(|(lot, width)| lot.width(width))
        .collect()
}

/// `lot` with an establishment of the kind `kind` run by `operator` in its building.
fn shop(mut lot: Lot, kind: &str, operator: Operator) -> Lot {
    lot.building = lot
        .building
        .map(|building| building.establishment(Establishment::new(kind, operator)));
    lot
}

/// `lot` with a private well in the yard, 1 m behind a building `building` decimetres deep.
fn yard_well(lot: Lot, building: u32) -> Lot {
    let spot = Spot {
        along: 40,
        back: building + 10,
    };
    lot.water(Water::new("well", spot).work("well"))
}

/// A village or a tract of fields, how it is held, and the way from it to town.
struct Village<'a> {
    id: &'a str,
    name: &'a str,
    households: u32,
    /// Its land by kind, in square metres.
    land: Vec<(&'a str, u64)>,
    /// The gateway its route ends at.
    gateway: &'a str,
    /// The route legs from it to the gateway.
    legs: &'a [&'a str],
}

impl Village<'_> {
    /// Its rural unit.
    fn unit(&self) -> Authored<RuralUnitRecord> {
        let land = self.land.iter().map(|&(kind, area)| LandArea {
            kind: key(kind),
            area,
        });
        let record = RuralUnitRecord {
            households: self.households,
            land: land.collect(),
        };
        Authored::new(self.id, record).name(self.name)
    }

    /// Its route to town.
    fn route(&self) -> Authored<RouteRecord> {
        let record = RouteRecord {
            rural_unit: key(self.id),
            gateway: key(self.gateway),
            legs: self.legs.iter().map(|leg| key(leg)).collect(),
        };
        Authored::new(format!("{}-route", self.id), record)
    }
}

/// A road of the region, `length` metres long.
fn road(id: &str, length: u32) -> Authored<RouteLegRecord> {
    let record = RouteLegRecord {
        kind: key("road"),
        works: Vec::new(),
        length,
        flow: None,
    };
    Authored::new(id, record)
}

/// Who holds land in a rural unit.
enum LandHolder<'a> {
    /// An actor or authored household, on one holding.
    Party(&'a str),
    /// A number of ordinary households of a class, on a holding each.
    Class(&'a str, u32),
}

/// The holding `id` of the rural unit `unit` whole, as a manor is held.
fn manor(id: String, unit: &str, tenure: &str, holder: &str) -> Authored<HoldingRecord> {
    let record = HoldingRecord {
        parcel: None,
        dwelling: None,
        rural_unit: Some(key(unit)),
        land: None,
        area: None,
        number: None,
        tenure: key(tenure),
        held_of: None,
        holder: Some(key(holder)),
        owner_kind: None,
        class: None,
    };
    Authored::new(id, record)
}

/// The holding `id` of `area` square metres of the land `land` in the rural unit `unit`, on
/// `tenure`, held of the holding `held_of` if given.
fn land_holding(
    id: String,
    unit: &str,
    (land, area): (&str, u32),
    tenure: &str,
    held_of: Option<&str>,
    holder: LandHolder<'_>,
) -> Authored<HoldingRecord> {
    let (holder, class, number) = match holder {
        LandHolder::Party(party) => (Some(key(party)), None, None),
        LandHolder::Class(class, number) => (None, Some(key(class)), Some(number)),
    };
    let record = HoldingRecord {
        parcel: None,
        dwelling: None,
        rural_unit: Some(key(unit)),
        land: Some(key(land)),
        area: Some(area),
        number,
        tenure: key(tenure),
        held_of: held_of.map(key),
        holder,
        owner_kind: class.as_ref().map(|_| key("owner-occupied")),
        class,
    };
    Authored::new(id, record)
}
