//! The gazetteer of named places and people. Each entry gives a name to one or more features of
//! the layers beneath it, such as a street made of several segments, a ward, a village or a
//! person, so that the names of a city live in one layer rather than in a field of every other. A
//! feature has at most one name, which [`NameIndex`] looks up by the feature's identifier.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::actors::{self, ActorRemaps, Actors};
use super::dwellings::{self, Dwellings};
use super::establishments::{self, Establishments};
use super::holdings::{self, Holdings};
use super::region::{self, Region, RegionRemaps};
use super::{
    Generations, PhysicalLayers, PhysicalRemaps, cadastre, columns, districts, fortifications,
    streets, structures, terrain, water,
};
use crate::document::{
    DocumentWriter, FeatureTable, Id, Layer, LayerSpec, LoadError, ParsedDocument, Placement,
    SaveError, build_table,
};
use crate::table::{Handle, Remap, StaleReference};

/// The gazetteer's layer, and the kind of its rows.
pub struct Name;

/// An entry of the gazetteer as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NameRecord {
    /// The name, as it is written on a map or in a report. It is not empty.
    pub name: String,
    /// The features it names, at least one, of any layer beneath the gazetteer.
    pub of: Vec<Id>,
}

impl Layer for Name {
    const SPEC: LayerSpec = LayerSpec {
        name: "names",
        placement: Placement::Plane,
    };
    type Record = NameRecord;
}

/// The layers beneath the gazetteer, through which the features it names resolve.
#[derive(Clone, Copy)]
pub struct Beneath<'a> {
    /// The physical layers.
    pub physical: &'a PhysicalLayers,
    /// The region.
    pub region: &'a Region,
    /// The dwellings.
    pub dwellings: &'a Dwellings,
    /// The actors and authored households.
    pub actors: &'a Actors,
    /// The holdings.
    pub holdings: &'a Holdings,
    /// The establishments.
    pub establishments: &'a Establishments,
}

/// Defines [`Named`], with a variant for each layer beneath the gazetteer, and the functions that
/// resolve, identify and rewrite it. Each layer is given as its variant, its kind, its layer's
/// name, the path of its table within [`Beneath`] and the path of its reorder within
/// [`Remaps`].
macro_rules! named {
    ($($variant:ident($kind:ty), $layer:literal, $table:ident $(.$tables:ident)*, $remap:ident $(.$remaps:ident)*;)+) => {
        /// A feature of any layer beneath the gazetteer.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Named {
            $(
                #[doc = concat!("A feature of the `", $layer, "` layer.")]
                $variant(Handle<$kind>),
            )+
        }

        impl Named {
            /// The feature `id` of the layers beneath, if there is one.
            #[must_use]
            pub fn resolve(beneath: Beneath<'_>, id: &str) -> Option<Self> {
                $(
                    if let Some(handle) = beneath.$table$(.$tables)*.handle(id) {
                        return Some(Self::$variant(handle));
                    }
                )+
                None
            }

            /// The identifier of the feature, or `None` if it is no longer in the place.
            #[must_use]
            pub fn id<'a>(self, beneath: Beneath<'a>) -> Option<&'a Id> {
                match self {
                    $(Self::$variant(handle) => beneath.$table$(.$tables)*.id(handle),)+
                }
            }

            /// The name of the feature's layer.
            #[must_use]
            pub fn layer(self) -> &'static str {
                match self {
                    $(Self::$variant(_) => $layer,)+
                }
            }
        }

        /// Rewrites the features every entry of the gazetteer names through `remaps`.
        fn rewrite(gazetteer: &mut Gazetteer, remaps: &Remaps<'_>) -> Result<(), StaleReference> {
            $(
                gazetteer.rewrite_nested(
                    &remaps.$remap$(.$remaps)*,
                    |columns| &mut columns.1.of,
                    |of, rewrite| {
                        for named in of {
                            if let Named::$variant(handle) = named {
                                rewrite(handle);
                            }
                        }
                    },
                )?;
            )+
            Ok(())
        }
    };
}

named! {
    District(districts::District), "districts", physical.districts, physical.districts;
    Terrace(terrain::TerraceLayer), "terraces", physical.terrain.terraces, physical.terraces;
    SpotHeight(terrain::SpotHeightLayer), "spot-heights", physical.terrain.spot_heights, physical.spot_heights;
    Breakline(terrain::BreaklineLayer), "breaklines", physical.terrain.breaklines, physical.breaklines;
    Water(water::Water), "water", physical.water, physical.water;
    Fortification(fortifications::Fortification), "fortifications", physical.fortifications, physical.fortifications;
    StreetNode(streets::StreetNode), "street-nodes", physical.streets.nodes, physical.street_nodes;
    StreetSegment(streets::StreetSegment), "street-segments", physical.streets.segments, physical.street_segments;
    CityBlock(cadastre::CityBlock), "city-blocks", physical.cadastre.city_blocks, physical.city_blocks;
    Parcel(cadastre::Parcel), "parcels", physical.cadastre.parcels, physical.parcels;
    Structure(structures::Structure), "structures", physical.structures, physical.structures;
    RuralUnit(region::RuralUnit), "rural-units", region.rural_units, region.rural_units;
    Gateway(region::Gateway), "gateways", region.gateways, region.gateways;
    RouteLeg(region::RouteLeg), "route-legs", region.route_legs, region.route_legs;
    Route(region::Route), "routes", region.routes, region.routes;
    Channel(region::Channel), "channels", region.channels, region.channels;
    Tract(region::Tract), "tracts", region.tracts, region.tracts;
    Dwelling(dwellings::Dwelling), "dwellings", dwellings, dwellings;
    Actor(actors::Actor), "actors", actors.actors, actors.actors;
    Household(actors::Household), "households", actors.households, actors.households;
    Person(actors::Person), "persons", actors.persons, actors.persons;
    Holding(holdings::Holding), "holdings", holdings, holdings;
    Establishment(establishments::Establishment), "establishments", establishments, establishments;
}

/// The reorders of the layers beneath the gazetteer.
pub(crate) struct Remaps<'a> {
    pub physical: &'a PhysicalRemaps,
    pub region: &'a RegionRemaps,
    pub dwellings: &'a Remap<dwellings::Dwelling>,
    pub actors: &'a ActorRemaps,
    pub holdings: &'a Remap<holdings::Holding>,
    pub establishments: &'a Remap<establishments::Establishment>,
}

columns! {
    /// An entry of the gazetteer in the place.
    pub struct NameRow in NameColumns {
        /// The name.
        pub name: String,
        /// The features it names.
        pub of: Vec<Named>,
    }
}

/// The table of the gazetteer's entries.
pub type Gazetteer = FeatureTable<Name, NameColumns>;

/// The entry that names each feature named so far, to find a feature named twice.
#[derive(Default)]
struct FeaturesNamed(BTreeMap<Id, Id>);

impl FeaturesNamed {
    /// Notes that `entry` names every feature of `of`.
    fn add(&mut self, entry: &Id, of: &[Id]) -> Result<(), String> {
        for feature in of {
            match self.0.insert(feature.clone(), entry.clone()) {
                Some(earlier) if &earlier == entry => {
                    return Err(format!("it names the feature `{feature}` twice"));
                }
                Some(earlier) => {
                    return Err(format!(
                        "the feature `{feature}` is already named by `{earlier}`"
                    ));
                }
                None => {}
            }
        }
        Ok(())
    }
}

/// Checks that a record has a name and names at least one feature.
fn check(record: &NameRecord) -> Result<(), String> {
    if record.name.is_empty() {
        return Err("its name is empty".to_owned());
    }
    if record.of.is_empty() {
        return Err("it names no feature".to_owned());
    }
    Ok(())
}

/// Checks a record, and resolves the features it names.
fn named(beneath: Beneath<'_>, record: &NameRecord) -> Result<Vec<Named>, String> {
    check(record)?;
    record
        .of
        .iter()
        .map(|id| {
            Named::resolve(beneath, id.as_str())
                .ok_or_else(|| format!("there is no feature `{id}`"))
        })
        .collect()
}

/// Loads the gazetteer, taking it from `document`.
///
/// # Errors
///
/// A record that does not match the schema, an empty name, an entry that names no feature, a
/// feature that is not in a layer beneath, a feature named twice, by one entry or by two, or a
/// generated entry from a generation its city block has not reached.
pub(crate) fn load(
    document: &mut ParsedDocument,
    generations: &Generations,
    beneath: Beneath<'_>,
) -> Result<Gazetteer, LoadError> {
    let mut named_so_far = FeaturesNamed::default();
    build_table(generations.take::<Name>(document)?, |id, record, _| {
        let of = named(beneath, &record)?;
        named_so_far.add(id, &record.of)?;
        Ok(NameRow {
            name: record.name,
            of,
        })
    })
}

/// Adds every entry of the gazetteer to `writer`.
///
/// # Errors
///
/// As [`Generations::save`], an empty name, an entry that names no feature, and an entry that
/// names a feature that another entry names, or that is no longer in the place.
pub(crate) fn save(
    gazetteer: &Gazetteer,
    generations: &Generations,
    writer: &mut DocumentWriter,
    beneath: Beneath<'_>,
) -> Result<(), SaveError> {
    let mut named_so_far = FeaturesNamed::default();
    generations.save(gazetteer, writer, |id, _, row| {
        let of = row
            .of
            .into_iter()
            .map(|named| {
                named.id(beneath).cloned().ok_or_else(|| {
                    format!(
                        "it names a feature of the `{}` layer that is not in the place",
                        named.layer()
                    )
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let record = NameRecord { name: row.name, of };
        check(&record)?;
        named_so_far.add(id, &record.of)?;
        Ok(record)
    })
}

/// Puts the gazetteer in identifier order and rewrites the features it names through `remaps`.
///
/// # Errors
///
/// As [`PhysicalLayers::reorder`].
pub(crate) fn reorder(
    gazetteer: &mut Gazetteer,
    remaps: &Remaps<'_>,
) -> Result<(), StaleReference> {
    gazetteer.reorder_by_id();
    rewrite(gazetteer, remaps)
}

/// The name of every named feature, by the feature's identifier.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NameIndex(BTreeMap<Id, String>);

impl NameIndex {
    /// The index of the names `gazetteer` gives the features of `beneath`. A feature no longer in
    /// the place is left out.
    #[must_use]
    pub fn new(gazetteer: &Gazetteer, beneath: Beneath<'_>) -> Self {
        let mut names = BTreeMap::new();
        for (_, handle) in gazetteer.index().iter() {
            let (_, row) = gazetteer
                .get(handle)
                .expect("the index holds only live rows");
            for named in row.of {
                if let Some(id) = named.id(beneath) {
                    names.insert(id.clone(), row.name.clone());
                }
            }
        }
        Self(names)
    }

    /// The name of the feature `id`, if it has one.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&str> {
        self.0.get(id).map(String::as_str)
    }

    /// Every named feature's identifier and name, in identifier order.
    pub fn iter(&self) -> impl Iterator<Item = (&Id, &str)> {
        self.0.iter().map(|(id, name)| (id, name.as_str()))
    }
}
