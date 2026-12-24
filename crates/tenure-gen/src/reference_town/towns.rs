//! The reference towns checked in as city directories under `cities/`, each a town of one of
//! the historical rulesets, and what their descriptions share.
//!
//! `docs/specs/reference-towns.md` describes each town. Another crate's tests can load a town
//! from its directory or build it from its description.

mod high_medieval_france;
mod high_medieval_france_large;
mod imperial_rome;
mod imperial_rome_large;

use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

use tenure_core::document::Id;
use tenure_core::layers::actors::{
    ActorRecord, HouseholdRecord, PersonRecord, PersonStatus, Relation, Sex,
};
use tenure_core::layers::holdings::HoldingRecord;
use tenure_core::layers::position::Side;
use tenure_core::layers::region::{
    LandArea, RouteLegRecord, RouteRecord, RuralPeopleRecord, RuralUnitRecord,
};

use super::{
    Authored, Block, Dwelling, Establishment, Face, FloorArea, Holder, Layout, Lot, Operator, Spot,
    Tenancy, Town, Water, WaterSite,
};

pub use high_medieval_france::high_medieval_france;
pub use high_medieval_france_large::high_medieval_france_large;
pub use imperial_rome::imperial_rome;
pub use imperial_rome_large::imperial_rome_large;

/// The kind of owner of a holding whose household lives in it, whether it owns or rents.
const OCCUPIER: &str = "owner-occupied";

/// The kind of owner of a holding let to others.
const LANDLORD: &str = "private-landlord";

/// A reference town checked in as a city directory.
#[derive(Clone, Copy, Debug)]
pub struct CheckedIn {
    /// The name of its directory under `cities/`.
    pub name: &'static str,
    /// The name of its ruleset's directory under `rulesets/`.
    pub ruleset: &'static str,
    /// How many dwellings it has, of one household each.
    pub dwellings: usize,
    /// Its description.
    pub town: fn() -> Town,
}

/// Every reference town checked in.
pub const CHECKED_IN: &[CheckedIn] = &[
    CheckedIn {
        name: "high-medieval-france",
        ruleset: "high-medieval-france",
        dwellings: 100,
        town: high_medieval_france,
    },
    CheckedIn {
        name: "high-medieval-france-large",
        ruleset: "high-medieval-france",
        dwellings: 700,
        town: high_medieval_france_large,
    },
    CheckedIn {
        name: "imperial-rome",
        ruleset: "imperial-rome",
        dwellings: 107,
        town: imperial_rome,
    },
    CheckedIn {
        name: "imperial-rome-large",
        ruleset: "imperial-rome",
        dwellings: 2_140,
        town: imperial_rome_large,
    },
];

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
        repository().join("rulesets").join(self.ruleset)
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

/// The block `id` at a column and row, with a front row facing a side to a depth, and a back row.
fn block(
    (id, column, row): (&str, usize, usize),
    (face, depth): (Face, u32),
    lots: Vec<Lot>,
    back: Vec<Lot>,
) -> Block {
    let layout = Layout::BackToBack {
        face,
        depth,
        lots,
        back,
    };
    Block::new(id, column, row, layout)
}

/// The tenancy of an ordinary household of the class `class` that rents its dwelling.
fn tenant(tenure: &str, class: &str) -> Tenancy {
    Tenancy::new(tenure, Holder::open_to(OCCUPIER, class))
}

/// A dwelling that is the whole of its building, with one storey of living space.
fn whole() -> Dwelling {
    Dwelling::new("whole", FloorArea::Storey)
}

/// `lot` with an establishment of the kind `kind` run by `operator` in its first building.
fn shop(mut lot: Lot, kind: &str, operator: Operator) -> Lot {
    if let Some(building) = lot.buildings.first_mut() {
        let establishment = Establishment::new(kind, operator);
        building.establishments.push(establishment);
    }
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

/// The public well `id`, of the kind of water and of work `kind`, `offset` decimetres along the
/// street `street`.
fn public_well(kind: &str, id: &str, street: &str, offset: u32, side: Side) -> Water<WaterSite> {
    let site = WaterSite::Street {
        street: street.into(),
        offset,
        side,
    };
    Water::new(kind, site).id(id).work(kind)
}

/// The actor `id` of the kind `kind`, with jurisdiction over `places`, seated on the map unless
/// it is `outside`.
fn actor(
    (id, kind, name): (&str, &str, &str),
    overlord: Option<&str>,
    outside: bool,
    places: &[&str],
) -> Authored<ActorRecord> {
    let record = ActorRecord {
        kind: key(kind),
        overlord: overlord.map(key),
        outside,
        authorised: false,
        jurisdiction: places.iter().map(|place| key(place)).collect(),
    };
    Authored::new(id, record).name(name)
}

/// The ordinary household `id` of the class `class`.
fn family(id: &str, class: &str) -> Authored<HouseholdRecord> {
    let record = HouseholdRecord {
        kind: None,
        keeper: None,
        family_of: None,
        class: Some(key(class)),
        size: None,
    };
    Authored::new(id, record)
}

/// The institutional household `id` of the kind `kind`, with `size` members.
fn institution(id: &str, kind: &str, keeper: &str, size: u32) -> Authored<HouseholdRecord> {
    let record = HouseholdRecord {
        kind: Some(key(kind)),
        keeper: Some(key(keeper)),
        family_of: None,
        class: None,
        size: Some(size),
    };
    Authored::new(id, record)
}

/// The person `id` of the household `household`, its head or with a relation to its head, with a
/// status in each dimension of `statuses`.
fn person(
    id: &str,
    (household, head, relation): (&str, bool, Option<Relation>),
    sex: Sex,
    statuses: &[(&str, &str)],
    occupation: Option<&str>,
) -> Authored<PersonRecord> {
    let status = |&(dimension, status): &(&str, &str)| PersonStatus {
        dimension: key(dimension),
        status: key(status),
    };
    let record = PersonRecord {
        household: key(household),
        head,
        relation,
        sex,
        born: None,
        statuses: statuses.iter().map(status).collect(),
        occupation: occupation.map(key),
    };
    Authored::new(id, record)
}

/// A village or a tract of fields, how it is held, and the way from it to town.
struct Village<'a> {
    id: &'a str,
    name: &'a str,
    households: u32,
    /// The slaves who live in it and work its land, besides its households.
    slaves: u32,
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
        let people = NonZeroU32::new(self.slaves).map(|number| RuralPeopleRecord {
            bond: Some(key("slavery")),
            status: None,
            number,
        });
        let record = RuralUnitRecord {
            households: self.households,
            people: people.into_iter().collect(),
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
        owner_kind: class.as_ref().map(|_| key(OCCUPIER)),
        class,
    };
    Authored::new(id, record)
}
