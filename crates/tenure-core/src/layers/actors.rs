//! Actors and authored households: the corporate bodies of the city, and the households and
//! persons a builder states, such as a named family or a garrison of a stated size.
//!
//! A corporate actor has a kind, which the ruleset declares with its offices, funds and levies,
//! and in the document an overlord, a seat on the map or outside it, whether it holds its
//! overlord's authorisation, and a jurisdiction of places.
//! An authored household is an ordinary household, with a class, or an institutional household,
//! with a kind and a keeper. A person is a member of an authored household, with a relation to its
//! head, a sex, a year of birth, a status in each dimension the builder gives and an occupation.
//! Ordinary households and people are made when a run is populated and are never in the document.
//! None of these layers lies inside city blocks.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::cadastre::{CityBlock, CityBlocks};
use super::districts::{District, Districts};
use super::region::{Gateway, Region, RegionRemaps, RouteLeg, RuralUnit};
use super::{
    Generations, PhysicalRemaps, RulesetKey, columns, id_of, is_default, not_itself, resolve,
    resolve_within,
};
use crate::document::{
    DocumentWriter, FeatureTable, Id, Layer, LayerSpec, LoadError, ParsedDocument, Placement,
    SaveError, build_table,
};
use crate::table::{Columns, Handle, Remap, StaleReference};

/// The actors layer, and the kind of its rows.
pub struct Actor;

/// The households layer, and the kind of its rows.
pub struct Household;

/// The persons layer, and the kind of its rows.
pub struct Person;

/// A corporate actor as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActorRecord {
    /// What kind of actor it is, such as a commune, a guild or a lord, as the ruleset declares
    /// it.
    pub kind: RulesetKey,
    /// The actor it answers to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overlord: Option<Id>,
    /// Whether it is seated outside the map.
    #[serde(default, skip_serializing_if = "is_default")]
    pub outside: bool,
    /// Whether it holds its overlord's authorisation, for a kind that needs one.
    #[serde(default, skip_serializing_if = "is_default")]
    pub authorised: bool,
    /// The places where its levies, rules and offices apply, each at most once.
    #[serde(default, skip_serializing_if = "is_default")]
    pub jurisdiction: Vec<Id>,
}

/// An authored household as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HouseholdRecord {
    /// For an institutional household, its kind, as the ruleset declares it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<RulesetKey>,
    /// For an institutional household, the actor that keeps it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keeper: Option<Id>,
    /// For an ordinary household, the actor whose family household it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family_of: Option<Id>,
    /// For an ordinary household, its class, as the ruleset declares it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<RulesetKey>,
    /// The number of its members, at least 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u32>,
}

/// A person's sex.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sex {
    /// Female.
    Female,
    /// Male.
    Male,
}

/// What a person is to the head of their household.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Relation {
    /// The head's wife or husband.
    Spouse,
    /// The head's son or daughter.
    Child,
    /// Any other relative of the head.
    Kin,
    /// Someone who is not kin of the head, such as a servant, a slave or a member of a garrison.
    Dependant,
}

/// A person's status in one dimension of status.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersonStatus {
    /// The dimension, as the ruleset declares it.
    pub dimension: RulesetKey,
    /// The status within the dimension, as the ruleset declares it.
    pub status: RulesetKey,
}

/// A person as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersonRecord {
    /// The household the person is a member of.
    pub household: Id,
    /// Whether the person heads the household.
    #[serde(default, skip_serializing_if = "is_default")]
    pub head: bool,
    /// What the person is to the head of the household, for anyone but the head.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relation: Option<Relation>,
    /// The person's sex.
    pub sex: Sex,
    /// The year of the person's birth, as the ruleset's calendar numbers years.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub born: Option<i32>,
    /// The person's status in each dimension given, each dimension at most once.
    #[serde(default, skip_serializing_if = "is_default")]
    pub statuses: Vec<PersonStatus>,
    /// The person's occupation, as the ruleset declares it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occupation: Option<RulesetKey>,
}

impl Layer for Actor {
    const SPEC: LayerSpec = LayerSpec {
        name: "actors",
        placement: Placement::Plane,
    };
    type Record = ActorRecord;
}

impl Layer for Household {
    const SPEC: LayerSpec = LayerSpec {
        name: "households",
        placement: Placement::Plane,
    };
    type Record = HouseholdRecord;
}

impl Layer for Person {
    const SPEC: LayerSpec = LayerSpec {
        name: "persons",
        placement: Placement::Plane,
    };
    type Record = PersonRecord;
}

/// A place in an actor's jurisdiction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// A district.
    District(Handle<District>),
    /// A city block.
    CityBlock(Handle<CityBlock>),
    /// A rural unit.
    RuralUnit(Handle<RuralUnit>),
    /// A gateway.
    Gateway(Handle<Gateway>),
    /// A route leg.
    RouteLeg(Handle<RouteLeg>),
}

/// The layers a place of a jurisdiction is in.
#[derive(Clone, Copy)]
pub(crate) struct Places<'a> {
    pub districts: &'a Districts,
    pub city_blocks: &'a CityBlocks,
    pub region: &'a Region,
}

impl Places<'_> {
    /// The place `id`, if there is one.
    fn resolve(self, id: &Id) -> Result<Place, String> {
        let id = id.as_str();
        if let Some(handle) = self.districts.handle(id) {
            Ok(Place::District(handle))
        } else if let Some(handle) = self.city_blocks.handle(id) {
            Ok(Place::CityBlock(handle))
        } else if let Some(handle) = self.region.rural_units.handle(id) {
            Ok(Place::RuralUnit(handle))
        } else if let Some(handle) = self.region.gateways.handle(id) {
            Ok(Place::Gateway(handle))
        } else if let Some(handle) = self.region.route_legs.handle(id) {
            Ok(Place::RouteLeg(handle))
        } else {
            Err(format!(
                "there is no district, city block, rural unit, gateway or route leg `{id}`"
            ))
        }
    }

    /// The identifier of the place, or an error if it is no longer in the place.
    fn id(self, place: Place) -> Result<Id, String> {
        match place {
            Place::District(handle) => id_of(self.districts, handle, "district"),
            Place::CityBlock(handle) => id_of(self.city_blocks, handle, "city block"),
            Place::RuralUnit(handle) => id_of(&self.region.rural_units, handle, "rural unit"),
            Place::Gateway(handle) => id_of(&self.region.gateways, handle, "gateway"),
            Place::RouteLeg(handle) => id_of(&self.region.route_legs, handle, "route leg"),
        }
    }
}

columns! {
    /// A corporate actor in the place.
    pub struct ActorRow in ActorColumns {
        /// What kind of actor it is.
        pub kind: RulesetKey,
        /// The actor it answers to.
        pub overlord: Option<Handle<Actor>>,
        /// Whether it is seated outside the map.
        pub outside: bool,
        /// Whether it holds its overlord's authorisation.
        pub authorised: bool,
        /// The places of its jurisdiction.
        pub jurisdiction: Vec<Place>,
    }
}

columns! {
    /// An authored household in the place.
    pub struct HouseholdRow in HouseholdColumns {
        /// For an institutional household, its kind.
        pub kind: Option<RulesetKey>,
        /// For an institutional household, the actor that keeps it.
        pub keeper: Option<Handle<Actor>>,
        /// For an ordinary household, the actor whose family household it is.
        pub family_of: Option<Handle<Actor>>,
        /// For an ordinary household, its class.
        pub class: Option<RulesetKey>,
        /// The number of its members.
        pub size: Option<u32>,
    }
}

columns! {
    /// A person in the place.
    pub struct PersonRow in PersonColumns {
        /// The household the person is a member of.
        pub household: Handle<Household>,
        /// Whether the person heads the household.
        pub head: bool,
        /// What the person is to the head of the household, if the document says.
        pub relation: Option<Relation>,
        /// The person's sex.
        pub sex: Sex,
        /// The year of the person's birth.
        pub born: Option<i32>,
        /// The person's status in each dimension given.
        pub statuses: Vec<PersonStatus>,
        /// The person's occupation.
        pub occupation: Option<RulesetKey>,
    }
}

/// The table of corporate actors.
pub type CorporateActors = FeatureTable<Actor, ActorColumns>;

/// The table of authored households.
pub type Households = FeatureTable<Household, HouseholdColumns>;

/// The table of persons.
pub type Persons = FeatureTable<Person, PersonColumns>;

/// The tables of the actors and authored households.
#[derive(Clone)]
pub struct Actors {
    /// The corporate actors.
    pub actors: CorporateActors,
    /// The authored households.
    pub households: Households,
    /// The persons.
    pub persons: Persons,
}

/// The reorders of the tables of [`Actors`], through which references to them are rewritten.
pub(crate) struct ActorRemaps {
    pub actors: Remap<Actor>,
    pub households: Remap<Household>,
    pub persons: Remap<Person>,
}

/// The first identifier of `ids` that an earlier one repeats.
fn repeated<'a>(ids: impl Iterator<Item = &'a Id>) -> Option<&'a Id> {
    let mut sorted: Vec<&Id> = ids.collect();
    sorted.sort();
    sorted
        .windows(2)
        .find(|pair| pair[0] == pair[1])
        .map(|pair| pair[0])
}

/// Checks that an actor does not answer to itself, is authorised only with an overlord, and
/// gives no place of its jurisdiction twice.
fn check_actor(id: &Id, record: &ActorRecord) -> Result<(), String> {
    if let Some(overlord) = &record.overlord {
        not_itself(id, overlord, "overlord")?;
    } else if record.authorised {
        return Err("it is authorised, and it has no overlord to authorise it".to_owned());
    }
    match repeated(record.jurisdiction.iter()) {
        Some(place) => Err(format!("it gives the place `{place}` twice")),
        None => Ok(()),
    }
}

/// Checks that a household has the fields of an institutional household or of an ordinary one,
/// and a size of at least 1.
fn check_household(record: &HouseholdRecord) -> Result<(), String> {
    if record.kind.is_some() {
        if record.class.is_some() {
            return Err("an institutional household has no class".to_owned());
        }
        if record.family_of.is_some() {
            return Err("an institutional household is not an actor's family household".to_owned());
        }
    } else if record.keeper.is_some() {
        return Err("only an institutional household has a keeper".to_owned());
    }
    if record.size == Some(0) {
        return Err("a household has at least one member".to_owned());
    }
    Ok(())
}

/// Checks that the head of a household gives no relation, that a member of an institutional
/// household is only a dependant, and that a person gives no dimension of status twice.
fn check_person(record: &PersonRecord, household: Option<&HouseholdRow>) -> Result<(), String> {
    if let Some(relation) = record.relation {
        if record.head {
            return Err("the head of a household has no `relation`".to_owned());
        }
        if relation != Relation::Dependant && household.is_some_and(|row| row.kind.is_some()) {
            return Err("a member of an institutional household is only a dependant".to_owned());
        }
    }
    match repeated(record.statuses.iter().map(|status| &status.dimension)) {
        Some(dimension) => Err(format!("it gives the dimension `{dimension}` twice")),
        None => Ok(()),
    }
}

/// The head of each household with one so far, to find a household with two.
#[derive(Default)]
struct Heads(BTreeMap<Id, Id>);

impl Heads {
    /// Notes that `person` heads `household`, if `head`.
    fn add(&mut self, person: &Id, household: &Id, head: bool) -> Result<(), String> {
        if !head {
            return Ok(());
        }
        match self.0.insert(household.clone(), person.clone()) {
            Some(earlier) => Err(format!(
                "the household `{household}` is already headed by `{earlier}`"
            )),
            None => Ok(()),
        }
    }
}

/// Resolves an optional reference by `resolve`.
fn resolve_optional<T>(
    id: Option<&Id>,
    resolve: impl FnOnce(&Id) -> Result<T, String>,
) -> Result<Option<T>, String> {
    id.map(resolve).transpose()
}

/// The identifier of an optional reference, for saving.
fn optional_id_of<L, C: Columns + Clone>(
    table: &FeatureTable<L, C>,
    handle: Option<Handle<L>>,
    what: &str,
) -> Result<Option<Id>, String> {
    handle.map(|handle| id_of(table, handle, what)).transpose()
}

impl Actors {
    /// Loads the actors and authored households, taking their features from `document`.
    ///
    /// # Errors
    ///
    /// A record that does not match its layer's schema, a reference that does not resolve or that
    /// an actor makes to itself, an actor that gives a place twice or is authorised without an
    /// overlord, a household with the fields of both kinds of household or a size of 0, a person
    /// who gives a dimension of status twice, a head with a relation, a member of an institutional
    /// household who is not a dependant, a second head of a household, or a generated feature
    /// from a generation its city block has not reached.
    pub(crate) fn load(
        document: &mut ParsedDocument,
        generations: &Generations,
        places: Places<'_>,
    ) -> Result<Self, LoadError> {
        let actors: CorporateActors = build_table(
            generations.take::<Actor>(document)?,
            |id, record, handles| {
                check_actor(id, &record)?;
                Ok(ActorRow {
                    overlord: resolve_optional(record.overlord.as_ref(), |overlord| {
                        resolve_within(handles, overlord, "corporate actor")
                    })?,
                    jurisdiction: record
                        .jurisdiction
                        .iter()
                        .map(|place| places.resolve(place))
                        .collect::<Result<_, _>>()?,
                    kind: record.kind,
                    outside: record.outside,
                    authorised: record.authorised,
                })
            },
        )?;
        let households: Households =
            build_table(generations.take::<Household>(document)?, |_, record, _| {
                check_household(&record)?;
                Ok(HouseholdRow {
                    keeper: resolve_optional(record.keeper.as_ref(), |keeper| {
                        resolve(&actors, keeper, "corporate actor")
                    })?,
                    family_of: resolve_optional(record.family_of.as_ref(), |actor| {
                        resolve(&actors, actor, "corporate actor")
                    })?,
                    kind: record.kind,
                    class: record.class,
                    size: record.size,
                })
            })?;
        let mut heads = Heads::default();
        let persons = build_table(generations.take::<Person>(document)?, |id, record, _| {
            let household = resolve(&households, &record.household, "household")?;
            let household_row = households.get(household).map(|(_, row)| row);
            check_person(&record, household_row.as_ref())?;
            heads.add(id, &record.household, record.head)?;
            Ok(PersonRow {
                household,
                head: record.head,
                relation: record.relation,
                sex: record.sex,
                born: record.born,
                statuses: record.statuses,
                occupation: record.occupation,
            })
        })?;
        Ok(Self {
            actors,
            households,
            persons,
        })
    }

    /// Adds every actor, household and person to `writer`, after checking what loading checks of
    /// them.
    ///
    /// # Errors
    ///
    /// As [`Generations::save`], a reference to a feature no longer in the place, and a record
    /// that loading would refuse.
    pub(crate) fn save(
        &self,
        generations: &Generations,
        writer: &mut DocumentWriter,
        places: Places<'_>,
    ) -> Result<(), SaveError> {
        generations.save(&self.actors, writer, |id, _, row| {
            let record = ActorRecord {
                kind: row.kind,
                overlord: optional_id_of(&self.actors, row.overlord, "corporate actor")?,
                outside: row.outside,
                authorised: row.authorised,
                jurisdiction: row
                    .jurisdiction
                    .into_iter()
                    .map(|place| places.id(place))
                    .collect::<Result<_, _>>()?,
            };
            check_actor(id, &record)?;
            Ok(record)
        })?;
        generations.save(&self.households, writer, |_, _, row| {
            let record = HouseholdRecord {
                kind: row.kind,
                keeper: optional_id_of(&self.actors, row.keeper, "corporate actor")?,
                family_of: optional_id_of(&self.actors, row.family_of, "corporate actor")?,
                class: row.class,
                size: row.size,
            };
            check_household(&record)?;
            Ok(record)
        })?;
        let mut heads = Heads::default();
        generations.save(&self.persons, writer, |id, _, row| {
            let household = self.households.get(row.household).map(|(_, row)| row);
            let record = PersonRecord {
                household: id_of(&self.households, row.household, "household")?,
                head: row.head,
                relation: row.relation,
                sex: row.sex,
                born: row.born,
                statuses: row.statuses,
                occupation: row.occupation,
            };
            check_person(&record, household.as_ref())?;
            heads.add(id, &record.household, record.head)?;
            Ok(record)
        })
    }

    /// Puts every table in identifier order and rewrites the references they make, to their own
    /// tables and through `physical` and `region` to the layers beneath.
    ///
    /// # Errors
    ///
    /// As [`PhysicalLayers::reorder`](super::PhysicalLayers::reorder).
    pub(crate) fn reorder(
        &mut self,
        physical: &PhysicalRemaps,
        region: &RegionRemaps,
    ) -> Result<ActorRemaps, StaleReference> {
        let remaps = ActorRemaps {
            actors: self.actors.reorder_by_id(),
            households: self.households.reorder_by_id(),
            persons: self.persons.reorder_by_id(),
        };
        let actors = &mut self.actors;
        actors.rewrite_optional(&remaps.actors, |columns| &mut columns.1.overlord)?;
        // Rewrites the places of every jurisdiction of one variant through a reorder.
        macro_rules! rewrite_places {
            ($variant:ident, $remap:expr) => {
                actors.rewrite_nested(
                    $remap,
                    |columns| &mut columns.1.jurisdiction,
                    |places, rewrite| {
                        for place in places {
                            if let Place::$variant(handle) = place {
                                rewrite(handle);
                            }
                        }
                    },
                )?;
            };
        }
        rewrite_places!(District, &physical.districts);
        rewrite_places!(CityBlock, &physical.city_blocks);
        rewrite_places!(RuralUnit, &region.rural_units);
        rewrite_places!(Gateway, &region.gateways);
        rewrite_places!(RouteLeg, &region.route_legs);
        let households = &mut self.households;
        households.rewrite_optional(&remaps.actors, |columns| &mut columns.1.keeper)?;
        households.rewrite_optional(&remaps.actors, |columns| &mut columns.1.family_of)?;
        self.persons
            .rewrite(&remaps.households, |columns| &mut columns.1.household)?;
        Ok(remaps)
    }
}
