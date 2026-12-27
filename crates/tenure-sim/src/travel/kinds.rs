//! The kinds of facility that households visit, and the facilities of each that a city has.

use std::fmt;
use std::sync::Arc;

use tenure_core::document::Id;
use tenure_core::fixed::Quantity;
use tenure_core::geom::{Location, Point, Rect, SpatialIndex, centroid, locate};
use tenure_core::layers::cadastre::Parcel;
use tenure_core::layers::structures::Structure;
use tenure_core::layers::water::{Water, WaterRow};
use tenure_core::layers::{PhysicalLayers, Shape};
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::settlements::{
    Keeper, OutletClass, OutletServes, SettlementsSection, WaterRole,
};
use tenure_core::table::Handle;

/// The feature of the city document that a facility is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FacilityFeature {
    /// A water feature, such as a well or a fountain.
    Water(Handle<Water>),
    /// A building that provides a flow good, such as a bathhouse.
    Building(Handle<Structure>),
}

/// The most facilities of a kind that a run can number. A number has 16 bits, and one of its values
/// stands for a well on a home's own parcel.
const MOST_FACILITIES: usize = u16::MAX as usize;

/// The most steps to find the parcels that wells stand on. A well in an ordinary city takes a few
/// hundred at most.
const MOST_STEPS: u64 = 1_000_000_000;

/// A place where anyone may get a flow good.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facility {
    /// What it is in the city document.
    pub feature: FacilityFeature,
    /// How much it provides in a day, or `None` if it has no limit.
    pub capacity: Option<Quantity>,
}

/// A well that the holder of a parcel keeps, which serves only the homes on the parcel. It has no
/// limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnWell {
    /// The parcel that it stands on.
    pub parcel: Handle<Parcel>,
    /// What it is in the city document.
    pub water: Handle<Water>,
    /// Where it stands.
    pub at: Point,
}

/// A kind of facility: all those of a city that provide one flow good.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FacilityKind {
    /// The good, as its position among the ruleset's goods.
    pub good: u8,
    /// The facilities that anyone may use, in identifier order. A facility's number is its position
    /// here.
    pub facilities: Vec<Facility>,
    /// The wells that serve only their own parcels, in the order of the parcels' handles and then
    /// of their own identifiers. They have no numbers.
    pub own_wells: Arc<[OwnWell]>,
}

/// Why the facilities of a city cannot be listed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FacilitiesError {
    /// The city has more facilities of a kind that anyone may use than a run can number.
    TooMany {
        /// The good that they provide.
        good: Id,
        /// How many there are.
        count: usize,
    },
    /// Finding the parcels that wells stand on would take too long.
    TooManyParcels,
}

impl fmt::Display for FacilitiesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooMany { good, count } => write!(
                f,
                "the city has {count} facilities that provide `{good}`, and a run has room for \
                 {MOST_FACILITIES}"
            ),
            Self::TooManyParcels => write!(
                f,
                "finding the parcels that wells stand on takes too long, since too many parcels \
                 overlap or are close together"
            ),
        }
    }
}

impl std::error::Error for FacilitiesError {}

impl FacilityKind {
    /// Whether any facility of the kind has a limit to how much it provides.
    #[must_use]
    pub fn has_limits(&self) -> bool {
        self.facilities
            .iter()
            .any(|facility| facility.capacity.is_some())
    }

    /// The kinds of facility of a city, one for each flow good, in the order of the ruleset's
    /// goods.
    ///
    /// # Errors
    ///
    /// If anyone may use more than 65,535 facilities of a kind, or too many parcels overlap or are
    /// close together around the wells.
    pub fn read_all(
        ruleset: &Ruleset,
        layers: &PhysicalLayers,
    ) -> Result<Vec<Self>, FacilitiesError> {
        Self::read_within(ruleset, layers, MOST_STEPS)
    }

    /// The same, with at most `steps` steps to find the parcels that wells stand on.
    pub(super) fn read_within(
        ruleset: &Ruleset,
        layers: &PhysicalLayers,
        steps: u64,
    ) -> Result<Vec<Self>, FacilitiesError> {
        let settlements = &ruleset.mechanisms.settlements;
        let WaterSources {
            wells,
            outlets,
            own_wells,
        } = WaterSources::read(settlements, layers, steps)?;
        let no_wells: Arc<[OwnWell]> = Arc::default();
        let goods = (0..=u8::MAX).zip(ruleset.mechanisms.goods.goods.iter());
        let kinds = goods.filter(|(_, good)| good.is_flow()).map(|(at, good)| {
            let water = |&(id, water): &(_, _)| {
                let facility = Facility {
                    feature: FacilityFeature::Water(water),
                    capacity: None,
                };
                (id, facility)
            };
            let mut shared = buildings(settlements, layers, &good.id);
            let outlets = outlets.iter().filter(|(_, own)| **own == good.id);
            shared.extend(outlets.map(|(outlet, _)| water(outlet)));
            let has_wells = !good.unit.is_counted() && is_served(settlements, &good.id);
            if has_wells {
                shared.extend(wells.iter().map(water));
            }
            shared.sort_by_key(|(id, _)| *id);
            let own_wells = if has_wells { &own_wells } else { &no_wells };
            Self::new(
                at,
                &good.id,
                shared.into_iter().map(|(_, facility)| facility).collect(),
                Arc::clone(own_wells),
            )
        });
        kinds.collect()
    }

    /// The number of the facility that is `feature`, if one is. The facilities are those of the city
    /// `layers`.
    pub(super) fn number_of(
        &self,
        layers: &PhysicalLayers,
        feature: FacilityFeature,
    ) -> Option<u16> {
        let id = |feature| match feature {
            FacilityFeature::Water(water) => layers.water.id(water),
            FacilityFeature::Building(building) => layers.structures.id(building),
        };
        let sought = id(feature);
        let facilities = &self.facilities;
        let start = facilities.partition_point(|facility| id(facility.feature) < sought);
        // A building and a water feature may have the same identifier.
        let mut same = (start..facilities.len()).take(2);
        let at = same.find(|&at| facilities[at].feature == feature)?;
        u16::try_from(at).ok()
    }

    /// A kind of the facilities that provide the good `id`, whose position is `good`. They and the
    /// wells are in order.
    pub(super) fn new(
        good: u8,
        id: &Id,
        facilities: Vec<Facility>,
        own_wells: Arc<[OwnWell]>,
    ) -> Result<Self, FacilitiesError> {
        if facilities.len() > MOST_FACILITIES {
            return Err(FacilitiesError::TooMany {
                good: id.clone(),
                count: facilities.len(),
            });
        }
        Ok(Self {
            good,
            facilities,
            own_wells,
        })
    }
}

/// Whether some kind of outlet serves the flow good `good`. If it is measured, and not counted as
/// visits to a bath are, wells with drinkable water provide it too.
fn is_served(settlements: &SettlementsSection, good: &Id) -> bool {
    let water = settlements.water.iter();
    let mut kinds = water.flat_map(|water| water.kinds.iter());
    kinds.any(|kind| {
        matches!(
            &kind.role,
            WaterRole::Outlet {
                serves: OutletServes::Facility { good: own, .. },
                ..
            } if own == good
        )
    })
}

/// A water feature with its identifier.
type Named<'a> = (&'a Id, Handle<Water>);

/// The water features of a city from which households may fetch something.
#[derive(Default)]
struct WaterSources<'a> {
    /// The wells with drinkable water that anyone may use.
    wells: Vec<Named<'a>>,
    /// The public outlets, each with the good that is drawn from it.
    outlets: Vec<(Named<'a>, &'a Id)>,
    /// The wells with drinkable water that serve only their own parcels, in the order of
    /// [`FacilityKind::own_wells`]. They provide the same goods, so the kinds share one list.
    own_wells: Arc<[OwnWell]>,
}

impl<'a> WaterSources<'a> {
    /// Reads them, with at most `steps` steps to find the parcels that wells stand on.
    fn read(
        settlements: &'a SettlementsSection,
        layers: &'a PhysicalLayers,
        steps: u64,
    ) -> Result<Self, FacilitiesError> {
        let mut found = Self::default();
        let Some(rules) = &settlements.water else {
            return Ok(found);
        };
        let mut parcels = Parcels::new(layers, steps);
        let mut own_wells = Vec::new();
        for water in layers.water.iter() {
            let Some((id, (_, row))) = layers.water.id(water).zip(layers.water.get(water)) else {
                continue;
            };
            let kind = rules.kinds.get(row.kind.as_str());
            let Some((kind, at)) = kind.zip(middle(&row.shape)) else {
                continue;
            };
            match &kind.role {
                WaterRole::Outlet {
                    serves: OutletServes::Facility { good, drawn: true },
                    class: OutletClass::Public,
                } => found.outlets.push(((id, water), good)),
                WaterRole::Source {
                    drinkable: true,
                    well: true,
                } => {
                    let parcel = if has_holder(settlements, &row) {
                        parcels.at(at)?
                    } else {
                        None
                    };
                    match parcel {
                        Some(parcel) => own_wells.push((id, OwnWell { parcel, water, at })),
                        None => found.wells.push((id, water)),
                    }
                }
                _ => {}
            }
        }
        own_wells.sort_by_key(|(id, well)| (well.parcel, *id));
        found.own_wells = own_wells.into_iter().map(|(_, well)| well).collect();
        Ok(found)
    }
}

/// Whether the holder of the land keeps a work that a water feature is.
fn has_holder(settlements: &SettlementsSection, water: &WaterRow) -> bool {
    let mut works = water.works.iter();
    works.any(|work| {
        let work = settlements.works.get(work.as_str());
        work.is_some_and(|work| matches!(work.keeper, Keeper::Holder { .. }))
    })
}

/// The buildings of a city whose type provides the flow good `good`.
fn buildings<'a>(
    settlements: &SettlementsSection,
    layers: &'a PhysicalLayers,
    good: &Id,
) -> Vec<(&'a Id, Facility)> {
    let capacity = |kind: &Id| {
        let building = settlements.works.get(kind.as_str())?.building()?;
        let mut flows = building.flows.iter();
        let flow = flows.find(|flow| flow.good == *good)?;
        Some(flow.capacity.get())
    };
    let mut works = settlements.works.iter();
    if !works.any(|work| capacity(&work.id).is_some()) {
        return Vec::new();
    }
    let found = layers.structures.iter().filter_map(|structure| {
        let id = layers.structures.id(structure)?;
        let (_, row) = layers.structures.get(structure)?;
        let facility = Facility {
            feature: FacilityFeature::Building(structure),
            capacity: Some(capacity(&row.kind)?),
        };
        Some((id, facility))
    });
    found.collect()
}

/// The point at which a feature is taken to stand: a point itself, the end of a line, where water
/// leaves a channel, or the middle of an area.
pub(super) fn middle(shape: &Shape) -> Option<Point> {
    match shape {
        Shape::Point(at) => Some(*at),
        Shape::Line { line, .. } => line.last().copied(),
        Shape::Area(ring) => middle_of(ring),
    }
}

/// The middle of an area.
pub(super) fn middle_of(ring: &[Point]) -> Option<Point> {
    let middle = centroid(ring).map(|middle| middle.round());
    middle.or_else(|| ring.first().copied())
}

/// The parcels of a city, for finding the one at a point.
struct Parcels<'a> {
    layers: &'a PhysicalLayers,
    boxes: SpatialIndex<Handle<Parcel>>,
    /// How many more steps may be taken. A step looks at a row or a cell of `boxes`, or
    /// compares a point with a box or with an edge.
    steps: u64,
}

impl<'a> Parcels<'a> {
    fn new(layers: &'a PhysicalLayers, steps: u64) -> Self {
        let mut boxes = SpatialIndex::new();
        for parcel in layers.cadastre.parcels.iter() {
            let row = layers.cadastre.parcels.get(parcel);
            if let Some(rect) = row.and_then(|(_, row)| Rect::of_points(&row.ring)) {
                boxes.insert(parcel, rect);
            }
        }
        Self {
            layers,
            boxes,
            steps,
        }
    }

    /// The parcel that `p` is in or on the edge of, the first by identifier if there are several.
    fn at(&mut self, p: Point) -> Result<Option<Handle<Parcel>>, FacilitiesError> {
        let parcels = &self.layers.cadastre.parcels;
        let (near, steps) = self.boxes.query_counted(Rect::of_point(p));
        self.take(steps)?;
        let mut around = Vec::new();
        for parcel in near {
            if let Some((_, row)) = parcels.get(parcel) {
                self.take(row.ring.len() as u64)?;
                if locate(p, &row.ring) != Location::Outside {
                    around.push(parcel);
                }
            }
        }
        Ok(around.into_iter().min_by_key(|&parcel| parcels.id(parcel)))
    }

    /// Takes `steps` from those that are left.
    fn take(&mut self, steps: u64) -> Result<(), FacilitiesError> {
        let left = self.steps.checked_sub(steps);
        self.steps = left.ok_or(FacilitiesError::TooManyParcels)?;
        Ok(())
    }
}
