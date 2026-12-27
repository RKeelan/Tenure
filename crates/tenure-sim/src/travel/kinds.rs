//! The kinds of facility that households visit, and the facilities of each that a city has.

use std::fmt;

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

use super::network::Network;
use super::place::Place;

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

/// A place where anyone may get a flow good.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facility {
    /// What it is in the city document.
    pub feature: FacilityFeature,
    /// Its place on the foot network, if that has any segments.
    pub place: Option<Place>,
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
    pub own_wells: Vec<OwnWell>,
}

/// A city has more facilities of a kind that anyone may use than a run can number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TooManyFacilities {
    /// The good that they provide.
    pub good: Id,
    /// How many there are.
    pub count: usize,
}

impl fmt::Display for TooManyFacilities {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { good, count } = self;
        write!(
            f,
            "the city has {count} facilities that provide `{good}`, and a run has room for \
             {MOST_FACILITIES}"
        )
    }
}

impl std::error::Error for TooManyFacilities {}

impl FacilityKind {
    /// The kinds of facility of a city, one for each flow good, in the order of the ruleset's
    /// goods. `network` is the foot network.
    ///
    /// # Errors
    ///
    /// If anyone may use more than 65,535 facilities of a kind.
    pub fn read_all(
        ruleset: &Ruleset,
        layers: &PhysicalLayers,
        network: &Network,
    ) -> Result<Vec<Self>, TooManyFacilities> {
        let settlements = &ruleset.mechanisms.settlements;
        let sources = water_sources(settlements, layers, network);
        let goods = (0..=u8::MAX).zip(ruleset.mechanisms.goods.goods.iter());
        let kinds = goods.filter(|(_, good)| good.is_flow()).map(|(at, good)| {
            let counted = good.unit.is_counted();
            let mut shared = buildings(settlements, layers, network, &good.id);
            let mut own_wells = Vec::new();
            for source in &sources {
                if !provides(settlements, source.role, &good.id, counted) {
                    continue;
                }
                let water = source.water;
                match source.reach {
                    Reach::Anyone(place) => {
                        let facility = Facility {
                            feature: FacilityFeature::Water(water),
                            place,
                            capacity: None,
                        };
                        shared.push((source.id, facility));
                    }
                    Reach::Parcel(parcel) => {
                        let at = source.at;
                        own_wells.push((source.id, OwnWell { parcel, water, at }));
                    }
                }
            }
            shared.sort_by_key(|(id, _)| *id);
            own_wells.sort_by_key(|(id, well)| (well.parcel, *id));
            Self::new(
                at,
                &good.id,
                shared.into_iter().map(|(_, facility)| facility).collect(),
                own_wells.into_iter().map(|(_, well)| well).collect(),
            )
        });
        kinds.collect()
    }

    /// A kind of the facilities that provide the good `id`, whose position is `good`. They and the
    /// wells are in order.
    pub(super) fn new(
        good: u8,
        id: &Id,
        facilities: Vec<Facility>,
        own_wells: Vec<OwnWell>,
    ) -> Result<Self, TooManyFacilities> {
        if facilities.len() > MOST_FACILITIES {
            return Err(TooManyFacilities {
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

/// Whether water of a kind whose role is `role` provides the flow good `good` to households: a
/// public outlet where they fetch it, or a well with drinkable water, if some kind of outlet serves
/// the good. One that is `counted`, as visits to a bath are, does not come out of a well.
fn provides(settlements: &SettlementsSection, role: &WaterRole, good: &Id, counted: bool) -> bool {
    match role {
        WaterRole::Outlet {
            serves: OutletServes::Facility { good: own, drawn },
            class: OutletClass::Public,
        } => *drawn && own == good,
        WaterRole::Source {
            drinkable: true,
            well: true,
        } => {
            let mut kinds = settlements
                .water
                .iter()
                .flat_map(|water| water.kinds.iter());
            !counted
                && kinds.any(|kind| {
                    matches!(
                        &kind.role,
                        WaterRole::Outlet {
                            serves: OutletServes::Facility { good: own, .. },
                            ..
                        } if own == good
                    )
                })
        }
        _ => false,
    }
}

/// A well or an outlet of a city.
struct WaterSource<'a> {
    id: &'a Id,
    water: Handle<Water>,
    /// What it is in a water network.
    role: &'a WaterRole,
    at: Point,
    reach: Reach,
}

/// Who may use a well or an outlet.
enum Reach {
    /// Anyone, at its place on the foot network, if that has any segments.
    Anyone(Option<Place>),
    /// Those who live on a parcel.
    Parcel(Handle<Parcel>),
}

/// The wells and outlets of a city, whatever they provide.
fn water_sources<'a>(
    settlements: &'a SettlementsSection,
    layers: &'a PhysicalLayers,
    network: &Network,
) -> Vec<WaterSource<'a>> {
    let Some(rules) = &settlements.water else {
        return Vec::new();
    };
    let parcels = Parcels::new(layers);
    let found = layers.water.iter().filter_map(|water| {
        let id = layers.water.id(water)?;
        let (_, row) = layers.water.get(water)?;
        let role = &rules.kinds.get(row.kind.as_str())?.role;
        let is_well = matches!(role, WaterRole::Source { well: true, .. });
        if !is_well && !matches!(role, WaterRole::Outlet { .. }) {
            return None;
        }
        let at = middle(&row.shape)?;
        let is_kept = is_well && has_holder(settlements, &row);
        let parcel = is_kept.then(|| parcels.at(at)).flatten();
        Some(WaterSource {
            id,
            water,
            role,
            at,
            reach: parcel.map_or(Reach::Anyone(None), Reach::Parcel),
        })
    });
    let mut found: Vec<_> = found.collect();
    let shared = found
        .iter_mut()
        .filter_map(|source| match &mut source.reach {
            Reach::Anyone(place) => Some((source.at, place)),
            Reach::Parcel(_) => None,
        });
    let (points, places): (Vec<_>, Vec<_>) = shared.unzip();
    let nearest = network.point_places(&layers.streets, &points);
    for (place, nearest) in places.into_iter().zip(nearest) {
        *place = nearest;
    }
    found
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
    network: &Network,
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
            place: network.structure_place(layers, structure),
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
        Shape::Area(ring) => {
            let middle = centroid(ring).map(|middle| middle.round());
            middle.or_else(|| ring.first().copied())
        }
    }
}

/// The parcels of a city, for finding the one at a point.
struct Parcels<'a> {
    layers: &'a PhysicalLayers,
    boxes: SpatialIndex<Handle<Parcel>>,
}

impl<'a> Parcels<'a> {
    fn new(layers: &'a PhysicalLayers) -> Self {
        let mut boxes = SpatialIndex::new();
        for parcel in layers.cadastre.parcels.iter() {
            let row = layers.cadastre.parcels.get(parcel);
            if let Some(rect) = row.and_then(|(_, row)| Rect::of_points(&row.ring)) {
                boxes.insert(parcel, rect);
            }
        }
        Self { layers, boxes }
    }

    /// The parcel that `p` is in or on the edge of, the first by identifier if there are several.
    fn at(&self, p: Point) -> Option<Handle<Parcel>> {
        let parcels = &self.layers.cadastre.parcels;
        let near = self.boxes.query_point(p).into_iter();
        let around = near.filter(|&parcel| {
            let row = parcels.get(parcel);
            row.is_some_and(|(_, row)| locate(p, &row.ring) != Location::Outside)
        });
        around.min_by_key(|&parcel| parcels.id(parcel))
    }
}
