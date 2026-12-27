//! The region: the rural units that feed the city, the gateways where their roads and rivers enter
//! the plane, the routes between them, the channels that water them, and their flood tracts.
//!
//! A rural unit is a village or a group of villages beyond the plane, held as its number of
//! households and its land by kind. A gateway is a street node of the plane where a route from
//! outside enters it. A route leg is one stretch of road, river or sea, and a route is the legs
//! from a rural unit to a gateway, in order. A channel carries water beyond the plane, from other
//! channels or from water of the plane, to the rural units it waters and the water of the plane it
//! feeds. A tract groups the rural units, districts and parcels struck together by a flood and
//! names the legs that close and the works that protect or flood it.

use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use super::cadastre::Parcel;
use super::districts::District;
use super::fortifications::Fortification;
use super::streets::StreetNode;
use super::structures::Structure;
use super::water::Water;
use super::{
    Generations, PhysicalLayers, PhysicalRemaps, RulesetKey, check_works, columns, id_of,
    is_default, not_itself, resolve, resolve_within,
};
use crate::document::{
    DocumentWriter, FeatureTable, Id, Layer, LayerSpec, LoadError, ParsedDocument, Placement,
    SaveError, build_table,
};
use crate::table::{Columns, Handle, Remap, StaleReference};

/// The rural units layer, and the kind of its rows.
pub struct RuralUnit;

/// The gateways layer, and the kind of its rows.
pub struct Gateway;

/// The route legs layer, and the kind of its rows.
pub struct RouteLeg;

/// The routes layer, and the kind of its rows.
pub struct Route;

/// The channels layer, and the kind of its rows.
pub struct Channel;

/// The tracts layer, and the kind of its rows.
pub struct Tract;

/// An area of one kind of land in a rural unit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LandArea {
    /// The kind of land, as the ruleset declares it.
    pub kind: RulesetKey,
    /// The area, in square metres.
    pub area: u64,
}

/// People of a rural unit under a bond or of a status, as they are written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuralPeopleRecord {
    /// For people under a bond, the bond, as the ruleset declares it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bond: Option<RulesetKey>,
    /// For people of a status, the status, as the ruleset declares it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<RulesetKey>,
    /// The number of people.
    pub number: NonZeroU32,
}

/// What sets people of a rural unit apart from those of its households.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RuralStanding {
    /// A bond, whose master is the holder of the unit's land.
    Bond(RulesetKey),
    /// A status.
    Status(RulesetKey),
}

/// People of a rural unit under a bond or of a status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuralPeople {
    /// The bond or the status.
    pub standing: RuralStanding,
    /// The number of people.
    pub number: NonZeroU32,
}

impl RuralPeople {
    /// The people a record gives.
    fn read(record: RuralPeopleRecord) -> Result<Self, String> {
        let standing = match (record.bond, record.status) {
            (Some(bond), None) => RuralStanding::Bond(bond),
            (None, Some(status)) => RuralStanding::Status(status),
            _ => {
                return Err(
                    "each entry of `people` gives exactly one of a `bond` and a `status`"
                        .to_owned(),
                );
            }
        };
        Ok(Self {
            standing,
            number: record.number,
        })
    }

    /// The record of the people, for saving.
    fn record(self) -> RuralPeopleRecord {
        let (bond, status) = match self.standing {
            RuralStanding::Bond(bond) => (Some(bond), None),
            RuralStanding::Status(status) => (None, Some(status)),
        };
        RuralPeopleRecord {
            bond,
            status,
            number: self.number,
        }
    }
}

impl RuralStanding {
    /// The bond or status, after which of the two it is, as in "bond `slavery`".
    pub(crate) fn described(&self) -> String {
        match self {
            Self::Bond(bond) => format!("bond `{bond}`"),
            Self::Status(status) => format!("status `{status}`"),
        }
    }
}

/// A rural unit as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuralUnitRecord {
    /// The number of households that live in it.
    pub households: u32,
    /// The people who live in it besides those of its households, under a bond or of a status,
    /// each bond and status at most once.
    #[serde(default, skip_serializing_if = "is_default")]
    pub people: Vec<RuralPeopleRecord>,
    /// Its land, by kind, each kind at most once.
    #[serde(default, skip_serializing_if = "is_default")]
    pub land: Vec<LandArea>,
}

/// A gateway as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GatewayRecord {
    /// The street node at which the route enters the plane.
    pub node: Id,
    /// What kind of gateway it is, as the ruleset declares it.
    pub kind: RulesetKey,
}

/// Which way water flows along a route leg, relative to the city.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Flow {
    /// Towards the city: downstream for goods sent to it.
    Inward,
    /// Away from the city: upstream for goods sent to it.
    Outward,
}

/// A route leg as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RouteLegRecord {
    /// What kind of leg it is, such as a road, a river or the sea, as the ruleset declares it.
    /// Street segments carry the same kinds.
    pub kind: RulesetKey,
    /// The kinds of work that stand on this leg.
    #[serde(default, skip_serializing_if = "is_default")]
    pub works: Vec<RulesetKey>,
    /// Its length, in metres.
    pub length: u32,
    /// Which way water flows along it, for a river or another leg with a current.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flow: Option<Flow>,
}

/// A route as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RouteRecord {
    /// The rural unit it starts at.
    pub rural_unit: Id,
    /// The gateway it ends at.
    pub gateway: Id,
    /// Its legs, in order from the rural unit to the gateway. There is at least one.
    pub legs: Vec<Id>,
}

/// A channel as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChannelRecord {
    /// What kind of channel it is, as the ruleset declares it.
    pub kind: RulesetKey,
    /// The channels that feed this one.
    #[serde(default, skip_serializing_if = "is_default")]
    pub fed_by: Vec<Id>,
    /// The water of the plane that feeds this one, as a river diverted at a weir.
    #[serde(default, skip_serializing_if = "is_default")]
    pub fed_by_water: Vec<Id>,
    /// The rural units it waters, in the order in which they are served.
    #[serde(default, skip_serializing_if = "is_default")]
    pub waters: Vec<Id>,
    /// The water of the plane it feeds, as an aqueduct feeds a town's conduit.
    #[serde(default, skip_serializing_if = "is_default")]
    pub feeds: Vec<Id>,
}

/// A flood tract as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TractRecord {
    /// The rural units struck together.
    #[serde(default, skip_serializing_if = "is_default")]
    pub rural_units: Vec<Id>,
    /// The districts struck together.
    #[serde(default, skip_serializing_if = "is_default")]
    pub districts: Vec<Id>,
    /// The parcels struck together.
    #[serde(default, skip_serializing_if = "is_default")]
    pub parcels: Vec<Id>,
    /// The legs that close when the tract floods.
    #[serde(default, skip_serializing_if = "is_default")]
    pub route_legs: Vec<Id>,
    /// The works that reduce the chance of flooding.
    #[serde(default, skip_serializing_if = "is_default")]
    pub protected_by: Vec<Id>,
    /// The works that increase the chance of flooding.
    #[serde(default, skip_serializing_if = "is_default")]
    pub flooded_by: Vec<Id>,
}

impl Layer for Tract {
    const SPEC: LayerSpec = LayerSpec {
        name: "tracts",
        placement: Placement::Plane,
    };
    type Record = TractRecord;
}

impl Layer for RuralUnit {
    const SPEC: LayerSpec = LayerSpec {
        name: "rural-units",
        placement: Placement::Plane,
    };
    type Record = RuralUnitRecord;
}

impl Layer for Gateway {
    const SPEC: LayerSpec = LayerSpec {
        name: "gateways",
        placement: Placement::Plane,
    };
    type Record = GatewayRecord;
}

impl Layer for RouteLeg {
    const SPEC: LayerSpec = LayerSpec {
        name: "route-legs",
        placement: Placement::Plane,
    };
    type Record = RouteLegRecord;
}

impl Layer for Route {
    const SPEC: LayerSpec = LayerSpec {
        name: "routes",
        placement: Placement::Plane,
    };
    type Record = RouteRecord;
}

impl Layer for Channel {
    const SPEC: LayerSpec = LayerSpec {
        name: "channels",
        placement: Placement::Plane,
    };
    type Record = ChannelRecord;
}

columns! {
    /// A rural unit in the place.
    pub struct RuralUnitRow in RuralUnitColumns {
        /// The number of households that live in it.
        pub households: u32,
        /// The people who live in it besides those of its households.
        pub people: Vec<RuralPeople>,
        /// Its land, by kind.
        pub land: Vec<LandArea>,
    }
}

columns! {
    /// A gateway in the place.
    pub struct GatewayRow in GatewayColumns {
        /// The street node at which the route enters the plane.
        pub node: Handle<StreetNode>,
        /// What kind of gateway it is.
        pub kind: RulesetKey,
    }
}

columns! {
    /// A route leg in the place.
    pub struct RouteLegRow in RouteLegColumns {
        /// What kind of leg it is.
        pub kind: RulesetKey,
        /// The kinds of work that stand on this leg.
        pub works: Vec<RulesetKey>,
        /// Its length, in metres.
        pub length: u32,
        /// Which way water flows along it, if it has a current.
        pub flow: Option<Flow>,
    }
}

columns! {
    /// A route in the place.
    pub struct RouteRow in RouteColumns {
        /// The rural unit it starts at.
        pub rural_unit: Handle<RuralUnit>,
        /// The gateway it ends at.
        pub gateway: Handle<Gateway>,
        /// Its legs, in order from the rural unit to the gateway.
        pub legs: Vec<Handle<RouteLeg>>,
    }
}

columns! {
    /// A channel in the place.
    pub struct ChannelRow in ChannelColumns {
        /// What kind of channel it is.
        pub kind: RulesetKey,
        /// The channels that feed this one.
        pub fed_by: Vec<Handle<Channel>>,
        /// The water of the plane that feeds this one.
        pub fed_by_water: Vec<Handle<Water>>,
        /// The rural units it waters, in the order in which they are served.
        pub waters: Vec<Handle<RuralUnit>>,
        /// The water of the plane it feeds.
        pub feeds: Vec<Handle<Water>>,
    }
}

/// The table of rural units.
pub type RuralUnits = FeatureTable<RuralUnit, RuralUnitColumns>;

/// The table of gateways.
pub type Gateways = FeatureTable<Gateway, GatewayColumns>;

/// The table of route legs.
pub type RouteLegs = FeatureTable<RouteLeg, RouteLegColumns>;

/// The table of routes.
pub type Routes = FeatureTable<Route, RouteColumns>;

/// The table of channels.
pub type Channels = FeatureTable<Channel, ChannelColumns>;

/// A named feature that can carry a work's effects on a tract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TractWork {
    /// A work on a regional route leg.
    RouteLeg(Handle<RouteLeg>),
    /// A work on a street segment.
    StreetSegment(Handle<super::streets::StreetSegment>),
    /// A water feature.
    Water(Handle<Water>),
    /// A fortification.
    Fortification(Handle<Fortification>),
    /// A building or open ground.
    Structure(Handle<Structure>),
}

impl TractWork {
    fn resolve(physical: &PhysicalLayers, legs: &RouteLegs, id: &Id) -> Result<Self, String> {
        let key = id.as_str();
        legs.handle(key)
            .map(Self::RouteLeg)
            .or_else(|| {
                physical
                    .streets
                    .segments
                    .handle(key)
                    .map(Self::StreetSegment)
            })
            .or_else(|| physical.water.handle(key).map(Self::Water))
            .or_else(|| physical.fortifications.handle(key).map(Self::Fortification))
            .or_else(|| physical.structures.handle(key).map(Self::Structure))
            .ok_or_else(|| format!("there is no work `{id}`"))
    }

    /// The feature identifier, if the work is still in the place.
    pub(crate) fn id<'a>(
        self,
        physical: &'a PhysicalLayers,
        legs: &'a RouteLegs,
    ) -> Option<&'a Id> {
        match self {
            Self::RouteLeg(h) => legs.id(h),
            Self::StreetSegment(h) => physical.streets.segments.id(h),
            Self::Water(h) => physical.water.id(h),
            Self::Fortification(h) => physical.fortifications.id(h),
            Self::Structure(h) => physical.structures.id(h),
        }
    }

    /// The layer of the work.
    pub(crate) fn layer(self) -> &'static str {
        match self {
            Self::RouteLeg(_) => RouteLeg::SPEC.name,
            Self::StreetSegment(_) => super::streets::StreetSegment::SPEC.name,
            Self::Water(_) => Water::SPEC.name,
            Self::Fortification(_) => Fortification::SPEC.name,
            Self::Structure(_) => Structure::SPEC.name,
        }
    }
}

columns! {
    /// A flood tract in the place.
    pub struct TractRow in TractColumns {
        /// The rural units struck together.
        pub rural_units: Vec<Handle<RuralUnit>>,
        /// The districts struck together.
        pub districts: Vec<Handle<District>>,
        /// The parcels struck together.
        pub parcels: Vec<Handle<Parcel>>,
        /// The legs that close when the tract floods.
        pub route_legs: Vec<Handle<RouteLeg>>,
        /// The works that reduce the chance of flooding.
        pub protected_by: Vec<TractWork>,
        /// The works that increase the chance of flooding.
        pub flooded_by: Vec<TractWork>,
    }
}

/// The table of tracts.
pub type Tracts = FeatureTable<Tract, TractColumns>;

/// The tables of the region.
#[derive(Clone)]
pub struct Region {
    /// The rural units.
    pub rural_units: RuralUnits,
    /// The gateways.
    pub gateways: Gateways,
    /// The route legs.
    pub route_legs: RouteLegs,
    /// The routes.
    pub routes: Routes,
    /// The channels.
    pub channels: Channels,
    /// The flood tracts.
    pub tracts: Tracts,
}

/// The reorders of the region's tables, through which references to them are rewritten.
pub(crate) struct RegionRemaps {
    pub rural_units: Remap<RuralUnit>,
    pub gateways: Remap<Gateway>,
    pub route_legs: Remap<RouteLeg>,
    pub routes: Remap<Route>,
    pub channels: Remap<Channel>,
    pub tracts: Remap<Tract>,
}

/// Resolves every identifier of `ids` by `resolve`.
fn resolve_each<T>(
    ids: &[Id],
    mut resolve: impl FnMut(&Id) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    ids.iter().map(&mut resolve).collect()
}

/// Resolves a tract's field, in which each feature may appear once.
fn tract_refs<T>(
    ids: &[Id],
    field: &str,
    resolve: impl FnMut(&Id) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    let mut seen = std::collections::BTreeSet::new();
    for id in ids {
        if !seen.insert(id) {
            return Err(format!("it gives `{id}` twice in `{field}`"));
        }
    }
    resolve_each(ids, resolve)
}

/// The identifiers of every handle of `handles`, for saving.
fn ids_of<L, C: Columns + Clone>(
    table: &FeatureTable<L, C>,
    handles: Vec<Handle<L>>,
    what: &str,
) -> Result<Vec<Id>, String> {
    handles
        .into_iter()
        .map(|handle| id_of(table, handle, what))
        .collect()
}

impl Region {
    /// Loads the region, taking its features from `document`.
    ///
    /// # Errors
    ///
    /// A record that does not match its layer's schema, a rural unit with a kind of land, a bond or
    /// a status twice, or with people under neither or both of a bond and a status, a route leg with
    /// a kind given twice in `works`, a route with no legs, a tract with no members or a repeated
    /// reference in a field, a reference that does not resolve or that a channel makes to itself,
    /// or a generated feature from a generation its city block has not reached.
    pub(crate) fn load(
        document: &mut ParsedDocument,
        generations: &Generations,
        physical: &PhysicalLayers,
    ) -> Result<Self, LoadError> {
        let water = &physical.water;
        let streets = &physical.streets;
        let rural_units: RuralUnits =
            build_table(generations.take::<RuralUnit>(document)?, |_, record, _| {
                let mut kinds: Vec<&Id> = record.land.iter().map(|land| &land.kind).collect();
                kinds.sort();
                if let Some(pair) = kinds.windows(2).find(|pair| pair[0] == pair[1]) {
                    return Err(format!("it gives the land `{}` twice", pair[0]));
                }
                let people = record.people.into_iter().map(RuralPeople::read);
                let people: Vec<_> = people.collect::<Result<_, _>>()?;
                let mut standings: Vec<_> = people.iter().map(|people| &people.standing).collect();
                standings.sort();
                if let Some(pair) = standings.windows(2).find(|pair| pair[0] == pair[1]) {
                    let what = pair[0].described();
                    return Err(format!("it gives the {what} twice in `people`"));
                }
                Ok(RuralUnitRow {
                    households: record.households,
                    people,
                    land: record.land,
                })
            })?;
        let gateways: Gateways =
            build_table(generations.take::<Gateway>(document)?, |_, record, _| {
                Ok(GatewayRow {
                    node: resolve(&streets.nodes, &record.node, "street node")?,
                    kind: record.kind,
                })
            })?;
        let route_legs: RouteLegs =
            build_table(generations.take::<RouteLeg>(document)?, |_, record, _| {
                check_works(&record.works)?;
                Ok(RouteLegRow {
                    kind: record.kind,
                    works: record.works,
                    length: record.length,
                    flow: record.flow,
                })
            })?;
        let routes = build_table(generations.take::<Route>(document)?, |_, record, _| {
            if record.legs.is_empty() {
                return Err("a route has at least one leg".to_owned());
            }
            Ok(RouteRow {
                rural_unit: resolve(&rural_units, &record.rural_unit, "rural unit")?,
                gateway: resolve(&gateways, &record.gateway, "gateway")?,
                legs: resolve_each(&record.legs, |id| resolve(&route_legs, id, "route leg"))?,
            })
        })?;
        let channels = build_table(
            generations.take::<Channel>(document)?,
            |id, record, handles| {
                Ok(ChannelRow {
                    kind: record.kind,
                    fed_by: resolve_each(&record.fed_by, |feeder| {
                        not_itself(id, feeder, "fed_by")?;
                        resolve_within(handles, feeder, "channel")
                    })?,
                    fed_by_water: resolve_each(&record.fed_by_water, |feeder| {
                        resolve(water, feeder, "water")
                    })?,
                    waters: resolve_each(&record.waters, |unit| {
                        resolve(&rural_units, unit, "rural unit")
                    })?,
                    feeds: resolve_each(&record.feeds, |fed| resolve(water, fed, "water"))?,
                })
            },
        )?;
        let tracts = build_table(generations.take::<Tract>(document)?, |_, record, _| {
            if record.rural_units.is_empty()
                && record.districts.is_empty()
                && record.parcels.is_empty()
            {
                return Err("a tract has no rural units, districts or parcels".to_owned());
            }
            let work = |id: &Id| TractWork::resolve(physical, &route_legs, id);
            Ok(TractRow {
                rural_units: tract_refs(&record.rural_units, "rural_units", |id| {
                    resolve(&rural_units, id, "rural unit")
                })?,
                districts: tract_refs(&record.districts, "districts", |id| {
                    resolve(&physical.districts, id, "district")
                })?,
                parcels: tract_refs(&record.parcels, "parcels", |id| {
                    resolve(&physical.cadastre.parcels, id, "parcel")
                })?,
                route_legs: tract_refs(&record.route_legs, "route_legs", |id| {
                    resolve(&route_legs, id, "route leg")
                })?,
                protected_by: tract_refs(&record.protected_by, "protected_by", work)?,
                flooded_by: tract_refs(&record.flooded_by, "flooded_by", work)?,
            })
        })?;
        Ok(Self {
            rural_units,
            gateways,
            route_legs,
            routes,
            channels,
            tracts,
        })
    }

    /// Adds every feature of the region to `writer`.
    ///
    /// # Errors
    ///
    /// As [`Generations::save`].
    pub(crate) fn save(
        &self,
        generations: &Generations,
        writer: &mut DocumentWriter,
        physical: &PhysicalLayers,
    ) -> Result<(), SaveError> {
        let water = &physical.water;
        let streets = &physical.streets;
        generations.save(&self.rural_units, writer, |_, _, row| {
            Ok(RuralUnitRecord {
                households: row.households,
                people: row.people.into_iter().map(RuralPeople::record).collect(),
                land: row.land,
            })
        })?;
        generations.save(&self.gateways, writer, |_, _, row| {
            Ok(GatewayRecord {
                node: id_of(&streets.nodes, row.node, "street node")?,
                kind: row.kind,
            })
        })?;
        generations.save(&self.route_legs, writer, |_, _, row| {
            Ok(RouteLegRecord {
                kind: row.kind,
                works: row.works,
                length: row.length,
                flow: row.flow,
            })
        })?;
        generations.save(&self.routes, writer, |_, _, row| {
            Ok(RouteRecord {
                rural_unit: id_of(&self.rural_units, row.rural_unit, "rural unit")?,
                gateway: id_of(&self.gateways, row.gateway, "gateway")?,
                legs: ids_of(&self.route_legs, row.legs, "route leg")?,
            })
        })?;
        generations.save(&self.channels, writer, |_, _, row| {
            Ok(ChannelRecord {
                kind: row.kind,
                fed_by: ids_of(&self.channels, row.fed_by, "channel")?,
                fed_by_water: ids_of(water, row.fed_by_water, "feature of water")?,
                waters: ids_of(&self.rural_units, row.waters, "rural unit")?,
                feeds: ids_of(water, row.feeds, "feature of water")?,
            })
        })?;
        generations.save(&self.tracts, writer, |_, _, row| {
            let work_ids = |works: Vec<TractWork>| {
                works
                    .into_iter()
                    .map(|work| {
                        work.id(physical, &self.route_legs)
                            .cloned()
                            .ok_or_else(|| "a work is no longer in the place".to_owned())
                    })
                    .collect::<Result<Vec<_>, _>>()
            };
            Ok(TractRecord {
                rural_units: ids_of(&self.rural_units, row.rural_units, "rural unit")?,
                districts: ids_of(&physical.districts, row.districts, "district")?,
                parcels: ids_of(&physical.cadastre.parcels, row.parcels, "parcel")?,
                route_legs: ids_of(&self.route_legs, row.route_legs, "route leg")?,
                protected_by: work_ids(row.protected_by)?,
                flooded_by: work_ids(row.flooded_by)?,
            })
        })
    }

    /// Puts every table of the region in identifier order and rewrites the references it makes,
    /// to its own tables and through the reorders of the physical layers.
    ///
    /// # Errors
    ///
    /// As [`PhysicalLayers::reorder`](super::PhysicalLayers::reorder).
    pub(crate) fn reorder(
        &mut self,
        physical: &PhysicalRemaps,
    ) -> Result<RegionRemaps, StaleReference> {
        let remaps = RegionRemaps {
            rural_units: self.rural_units.reorder_by_id(),
            gateways: self.gateways.reorder_by_id(),
            route_legs: self.route_legs.reorder_by_id(),
            routes: self.routes.reorder_by_id(),
            channels: self.channels.reorder_by_id(),
            tracts: self.tracts.reorder_by_id(),
        };
        self.gateways
            .rewrite(&physical.street_nodes, |columns| &mut columns.1.node)?;
        let routes = &mut self.routes;
        routes.rewrite(&remaps.rural_units, |columns| &mut columns.1.rural_unit)?;
        routes.rewrite(&remaps.gateways, |columns| &mut columns.1.gateway)?;
        routes.rewrite_nested(&remaps.route_legs, |columns| &mut columns.1.legs, each)?;
        let channels = &mut self.channels;
        channels.rewrite_nested(&remaps.channels, |columns| &mut columns.1.fed_by, each)?;
        channels.rewrite_nested(&physical.water, |columns| &mut columns.1.fed_by_water, each)?;
        channels.rewrite_nested(&remaps.rural_units, |columns| &mut columns.1.waters, each)?;
        channels.rewrite_nested(&physical.water, |columns| &mut columns.1.feeds, each)?;
        let tracts = &mut self.tracts;
        tracts.rewrite_nested(&remaps.rural_units, |c| &mut c.1.rural_units, each)?;
        tracts.rewrite_nested(&physical.districts, |c| &mut c.1.districts, each)?;
        tracts.rewrite_nested(&physical.parcels, |c| &mut c.1.parcels, each)?;
        tracts.rewrite_nested(&remaps.route_legs, |c| &mut c.1.route_legs, each)?;
        macro_rules! rewrite_works {
            ($remap:expr, $variant:ident) => {{
                let rewrite = |works: &mut Vec<TractWork>, rewrite: &mut dyn FnMut(&mut _)| {
                    for work in works {
                        if let TractWork::$variant(h) = work {
                            rewrite(h);
                        }
                    }
                };
                tracts.rewrite_nested($remap, |c| &mut c.1.protected_by, rewrite)?;
                tracts.rewrite_nested($remap, |c| &mut c.1.flooded_by, rewrite)?;
            }};
        }
        rewrite_works!(&remaps.route_legs, RouteLeg);
        rewrite_works!(&physical.street_segments, StreetSegment);
        rewrite_works!(&physical.water, Water);
        rewrite_works!(&physical.fortifications, Fortification);
        rewrite_works!(&physical.structures, Structure);
        Ok(remaps)
    }
}

/// Calls `rewrite` on every handle of a list, for
/// [`rewrite_nested`](crate::place::KeyedBlockTable::rewrite_nested).
#[expect(
    clippy::ptr_arg,
    reason = "the argument has the type of the column's values, as `rewrite_nested` requires"
)]
fn each<U>(handles: &mut Vec<Handle<U>>, rewrite: &mut dyn FnMut(&mut Handle<U>)) {
    handles.iter_mut().for_each(rewrite);
}
