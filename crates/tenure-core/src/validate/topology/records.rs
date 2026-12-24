//! The rules of loading that an edit to the place can break: of the envelope and generated
//! features, and of the records of works, the region, the actors and authored households, the
//! gazetteer and the town's finishes.

use std::collections::BTreeMap;

use super::{
    AUTHORISED_WITHOUT_OVERLORD, BOUND_PEOPLE_WITHOUT_MASTER, CHILD_BORN_BEFORE_HEAD, Context,
    EXTERNAL_EMPTY, FEATURE_NAMED_TWICE, FINISH_FACTOR_TOO_HIGH, FINISH_GIVEN_TWICE,
    GENERATED_OUTSIDE_SCOPE, GENERATION_NOT_REACHED, HEAD_WITH_RELATION,
    HOUSEHOLD_KEEPER_WITHOUT_KIND, HOUSEHOLD_MORE_PERSONS_THAN_SIZE, HOUSEHOLD_SIZE_ZERO,
    HOUSEHOLD_TWO_HEADS, IDENTIFIER_NOT_GENERATED_FORM, INSTITUTIONAL_HOUSEHOLD_WITH_CLASS,
    INSTITUTIONAL_HOUSEHOLD_WITH_FAMILY_OF, INSTITUTIONAL_HOUSEHOLD_WITH_KIN,
    JURISDICTION_PLACE_TWICE, LAND_KIND_TWICE, NAME_EMPTY, NAME_NAMES_NOTHING, PEOPLE_GIVEN_TWICE,
    ROUTE_WITHOUT_LEGS, SCOPE_NOT_A_CITY_BLOCK, STATUS_DIMENSION_TWICE, TRACT_REFERENCE_TWICE,
    TRACT_WITHOUT_MEMBERS, WORK_KIND_TWICE, count, error, subject_capitalised,
};
use crate::document::{FeatureTable, Frame, Id, Placement, Status};
use crate::finding::{Finding, Severity};
use crate::layers::actors::{Household, Person, PersonRow, Relation};
use crate::layers::cadastre::{CityBlock, Parcel};
use crate::layers::establishments::Premises;
use crate::layers::finishes::MOST_FACTOR;
use crate::layers::gazetteer::Named;
use crate::layers::holdings::Holding;
use crate::layers::region::RuralStanding;
use crate::layers::structures::Structure;
use crate::layers::{LAYERS, Layers, RulesetKey, repeated_work};
use crate::table::{Columns, Handle};
use crate::validate::Subject;
use crate::validate::features::{FeatureHandle, NAMES, layer_of};

/// The frame of the feature `handle`, if it is in the place.
fn frame(layers: &Layers, handle: FeatureHandle) -> Option<Frame> {
    fn of<L, C: Columns + Clone>(table: &FeatureTable<L, C>, handle: Handle<L>) -> Option<Frame> {
        table.get(handle).map(|(frame, _)| frame)
    }
    let physical = &layers.physical;
    let region = &layers.region;
    let actors = &layers.actors;
    let named = match handle {
        FeatureHandle::Beneath(named) => named,
        FeatureHandle::Name(h) => return of(&layers.gazetteer, h),
        FeatureHandle::Finish(h) => return of(&layers.finishes, h),
    };
    match named {
        Named::District(h) => of(&physical.districts, h),
        Named::Terrace(h) => of(&physical.terrain.terraces, h),
        Named::SpotHeight(h) => of(&physical.terrain.spot_heights, h),
        Named::Breakline(h) => of(&physical.terrain.breaklines, h),
        Named::Water(h) => of(&physical.water, h),
        Named::Fortification(h) => of(&physical.fortifications, h),
        Named::StreetNode(h) => of(&physical.streets.nodes, h),
        Named::StreetSegment(h) => of(&physical.streets.segments, h),
        Named::CityBlock(h) => of(&physical.cadastre.city_blocks, h),
        Named::Parcel(h) => of(&physical.cadastre.parcels, h),
        Named::Structure(h) => of(&physical.structures, h),
        Named::RuralUnit(h) => of(&region.rural_units, h),
        Named::Gateway(h) => of(&region.gateways, h),
        Named::RouteLeg(h) => of(&region.route_legs, h),
        Named::Route(h) => of(&region.routes, h),
        Named::Channel(h) => of(&region.channels, h),
        Named::Tract(h) => of(&region.tracts, h),
        Named::Dwelling(h) => of(&layers.dwellings, h),
        Named::Actor(h) => of(&actors.actors, h),
        Named::Household(h) => of(&actors.households, h),
        Named::Person(h) => of(&actors.persons, h),
        Named::Holding(h) => of(&layers.holdings, h),
        Named::Establishment(h) => of(&layers.establishments, h),
    }
}

/// Reports an empty external reference, and a generated feature without an identifier of the
/// generated form, from a generation its city block has not reached, of a layer inside city
/// blocks whose scope is not a city block, or lying in a city block other than its scope.
pub(super) fn envelope(
    context: &mut Context<'_>,
    handle: FeatureHandle,
    findings: &mut Vec<Finding>,
) {
    let layers = context.layers();
    let Some(frame) = frame(layers, handle) else {
        return;
    };
    let subject = subject_capitalised(context);
    if frame.external.as_deref() == Some("") {
        findings.push(error(
            context,
            EXTERNAL_EMPTY,
            [],
            format!("{subject} has an empty `external`. Give the reference, or remove the field."),
        ));
    }
    if frame.status != Status::Generated {
        return;
    }
    let id = context.id().expect("a feature has an identifier");
    let Some(parts) = id.generated_parts() else {
        findings.push(error(
            context,
            IDENTIFIER_NOT_GENERATED_FORM,
            [],
            format!(
                "{subject} is generated, but its identifier does not have the generated form \
                 `<scope>-g<generation>-<index>`. Give it an identifier of that form, or make it \
                 authored."
            ),
        ));
        return;
    };
    let scope = Id::new(parts.scope).expect("a scope is an identifier");
    let blocks = &layers.physical.cadastre.city_blocks;
    // The city block is read even when it is not in the place, so that adding it rechecks the
    // feature.
    context.read(layer_of::<CityBlock>(), &scope);
    let generation = blocks
        .handle(scope.as_str())
        .and_then(|block| blocks.get(block))
        .map(|(_, row)| row.generation);
    let layer = context.layer().expect("a feature has a layer");
    match generation {
        Some(latest) if parts.generation > latest => {
            findings.push(
                error(
                    context,
                    GENERATION_NOT_REACHED,
                    [scope.clone()],
                    format!(
                        "{subject} is from generation {} of the city block `{scope}`, whose \
                         latest generation is {latest}, so a later generation could make its \
                         identifier again. Raise the city block's `generation`, or give the \
                         feature another identifier.",
                        parts.generation
                    ),
                )
                .with("generation", parts.generation)
                .with("latest", latest),
            );
        }
        Some(_) => {}
        None => {
            if LAYERS[layer].placement == Placement::CityBlocks {
                findings.push(error(
                    context,
                    SCOPE_NOT_A_CITY_BLOCK,
                    [],
                    format!(
                        "{subject} is generated, inside city blocks, but its scope `{scope}` is \
                         not a city block in the place. Give it the identifier of a generation \
                         of the city block it lies in."
                    ),
                ));
            }
            return;
        }
    }
    if let Some(lies_in) = city_block_of(context, handle)
        && lies_in != scope
    {
        findings.push(error(
            context,
            GENERATED_OUTSIDE_SCOPE,
            [lies_in.clone(), scope.clone()],
            format!(
                "{subject} was generated by the city block `{scope}` but lies in `{lies_in}`, and \
                 a city block's generation makes features only inside it. Move it into \
                 `{scope}`, or make it authored."
            ),
        ));
    }
}

/// The city block a parcel, structure, dwelling or establishment lies in, read through the
/// features between, or `None` for a feature of another layer or a reference that does not
/// resolve.
fn city_block_of(context: &mut Context<'_>, handle: FeatureHandle) -> Option<Id> {
    let layers = context.layers();
    let physical = &layers.physical;
    let parcel: Handle<Parcel> = match handle {
        FeatureHandle::Beneath(Named::Parcel(h)) => h,
        FeatureHandle::Beneath(Named::Structure(h)) => physical.structures.get(h)?.1.parcel,
        FeatureHandle::Beneath(Named::Dwelling(h)) => {
            let structure: Handle<Structure> = layers.dwellings.get(h)?.1.structure;
            context.get(&physical.structures, structure)?.1.parcel
        }
        FeatureHandle::Beneath(Named::Establishment(h)) => {
            match layers.establishments.get(h)?.1.premises {
                Premises::Structure(structure) => {
                    context.get(&physical.structures, structure)?.1.parcel
                }
                Premises::Parcel(parcel) => parcel,
            }
        }
        _ => return None,
    };
    let (_, row) = context.get(&physical.cadastre.parcels, parcel)?;
    let blocks = &physical.cadastre.city_blocks;
    let id = blocks.id(row.city_block)?.clone();
    context.read(layer_of::<CityBlock>(), &id);
    Some(id)
}

/// The first two indices of `items` that hold equal values.
fn repeated<T: PartialEq>(items: &[T]) -> Option<(usize, usize)> {
    (1..items.len()).find_map(|j| (0..j).find(|&i| items[i] == items[j]).map(|i| (i, j)))
}

/// Whether some holding is of the subject, or of a part of it.
fn is_held(context: &mut Context<'_>) -> bool {
    let holdings = layer_of::<Holding>();
    let mut referrers = context.referrers().into_iter();
    referrers
        .any(|referrer| matches!(referrer, Subject::Feature { layer, .. } if layer == holdings))
}

/// Reports what loading refuses of the subject's record: a kind of work or land, the people under
/// a bond or of a status, a place of a jurisdiction or a dimension of status given twice; a rural unit
/// whose bound people have no master, which loading admits; a route with no legs; a household with
/// fields of both kinds of household, a size of 0, two heads, more persons than its size or members
/// whose relations do not fit it; a head of a household with a relation; an
/// entry of the gazetteer with an empty name or naming nothing; a feature named twice;
/// and a finish with too great a factor.
pub(super) fn rules(context: &mut Context<'_>, handle: FeatureHandle, findings: &mut Vec<Finding>) {
    let layers = context.layers();
    let subject = subject_capitalised(context);
    match handle {
        FeatureHandle::Beneath(Named::StreetSegment(h)) => {
            if let Some((_, row)) = layers.physical.streets.segments.get(h) {
                work_kind_twice(context, &row.works, findings);
            }
        }
        FeatureHandle::Beneath(Named::Water(h)) => {
            if let Some((_, row)) = layers.physical.water.get(h) {
                work_kind_twice(context, &row.works, findings);
            }
        }
        FeatureHandle::Beneath(Named::RouteLeg(h)) => {
            if let Some((_, row)) = layers.region.route_legs.get(h) {
                work_kind_twice(context, &row.works, findings);
            }
        }
        FeatureHandle::Beneath(Named::RuralUnit(h)) => {
            let Some((_, row)) = layers.region.rural_units.get(h) else {
                return;
            };
            let kinds: Vec<&Id> = row.land.iter().map(|land| &land.kind).collect();
            if let Some((first, second)) = repeated(&kinds) {
                findings.push(
                    error(
                        context,
                        LAND_KIND_TWICE,
                        [],
                        format!(
                            "{subject} gives the land `{}` twice in `land`, at {first} and \
                             {second}. Give each kind of land once, with its whole area.",
                            kinds[first]
                        ),
                    )
                    .with("first", count(first))
                    .with("second", count(second)),
                );
            }
            let standings: Vec<&RuralStanding> =
                row.people.iter().map(|people| &people.standing).collect();
            if let Some((first, second)) = repeated(&standings) {
                findings.push(
                    error(
                        context,
                        PEOPLE_GIVEN_TWICE,
                        [],
                        format!(
                            "{subject} gives the {} twice in `people`, at {first} and {second}. \
                             Give each bond and status once, with all its people.",
                            standings[first].described()
                        ),
                    )
                    .with("first", count(first))
                    .with("second", count(second)),
                );
            }
            let bound = |standing: &&RuralStanding| matches!(standing, RuralStanding::Bond(_));
            if standings.iter().any(bound) && !is_held(context) {
                findings.push(error(
                    context,
                    BOUND_PEOPLE_WITHOUT_MASTER,
                    [],
                    format!(
                        "{subject} has people under a bond in `people`, whose master is the \
                         holder of its land, and no holding is of the rural unit or of land in \
                         it. Add a holding, or remove the people."
                    ),
                ));
            }
        }
        FeatureHandle::Beneath(Named::Route(h)) => {
            if layers
                .region
                .routes
                .get(h)
                .is_some_and(|(_, row)| row.legs.is_empty())
            {
                findings.push(error(
                    context,
                    ROUTE_WITHOUT_LEGS,
                    [],
                    format!("{subject} has no `legs`. Give it at least one route leg."),
                ));
            }
        }
        FeatureHandle::Beneath(Named::Tract(h)) => {
            let Some((_, row)) = context.get(&layers.region.tracts, h) else {
                return;
            };
            if row.rural_units.is_empty() && row.districts.is_empty() && row.parcels.is_empty() {
                findings.push(error(
                    context,
                    TRACT_WITHOUT_MEMBERS,
                    [],
                    format!("{subject} has no rural units, districts or parcels. Give it at least one member."),
                ));
            }
            for (field, pair) in [
                ("rural_units", repeated(&row.rural_units)),
                ("districts", repeated(&row.districts)),
                ("parcels", repeated(&row.parcels)),
                ("route_legs", repeated(&row.route_legs)),
                ("protected_by", repeated(&row.protected_by)),
                ("flooded_by", repeated(&row.flooded_by)),
            ] {
                if let Some((first, second)) = pair {
                    findings.push(
                        error(
                            context,
                            TRACT_REFERENCE_TWICE,
                            [],
                            format!(
                                "{subject} gives one feature twice in `{field}`, at {first} and \
                                 {second}. Remove one of them."
                            ),
                        )
                        .with("first", count(first))
                        .with("second", count(second)),
                    );
                }
            }
        }
        FeatureHandle::Beneath(Named::Actor(h)) => {
            let Some((_, row)) = layers.actors.actors.get(h) else {
                return;
            };
            if let Some((first, second)) = repeated(&row.jurisdiction) {
                findings.push(
                    error(
                        context,
                        JURISDICTION_PLACE_TWICE,
                        [],
                        format!(
                            "{subject} gives one place twice in `jurisdiction`, at {first} and \
                             {second}. Remove one of them."
                        ),
                    )
                    .with("first", count(first))
                    .with("second", count(second)),
                );
            }
            if row.authorised && row.overlord.is_none() {
                findings.push(error(
                    context,
                    AUTHORISED_WITHOUT_OVERLORD,
                    [],
                    format!(
                        "{subject} is `authorised`, and it has no `overlord` to authorise it. Give \
                         it an overlord, or remove `authorised`."
                    ),
                ));
            }
        }
        FeatureHandle::Beneath(Named::Household(h)) => household(context, h, findings),
        FeatureHandle::Beneath(Named::Person(h)) => {
            let Some((_, row)) = layers.actors.persons.get(h) else {
                return;
            };
            if row.head && row.relation.is_some() {
                let message = format!(
                    "{subject} is the `head` of a household and has a `relation`, which only its \
                     other members have. Remove one of them."
                );
                findings.push(error(context, HEAD_WITH_RELATION, [], message));
            }
            let dimensions: Vec<&Id> = row.statuses.iter().map(|s| &s.dimension).collect();
            if let Some((first, second)) = repeated(&dimensions) {
                findings.push(
                    error(
                        context,
                        STATUS_DIMENSION_TWICE,
                        [],
                        format!(
                            "{subject} gives the dimension `{}` twice in `statuses`, at {first} \
                             and {second}. Give one status in each dimension.",
                            dimensions[first]
                        ),
                    )
                    .with("first", count(first))
                    .with("second", count(second)),
                );
            }
        }
        FeatureHandle::Name(h) => {
            let Some((_, row)) = layers.gazetteer.get(h) else {
                return;
            };
            if row.name.is_empty() {
                findings.push(error(
                    context,
                    NAME_EMPTY,
                    [],
                    format!("{subject} has an empty `name`. Give the name, or remove the entry."),
                ));
            }
            if row.of.is_empty() {
                findings.push(error(
                    context,
                    NAME_NAMES_NOTHING,
                    [],
                    format!(
                        "{subject} names no feature in `of`. Name at least one, or remove the \
                         entry."
                    ),
                ));
            }
        }
        FeatureHandle::Finish(h) => {
            let Some((_, row)) = layers.finishes.get(h) else {
                return;
            };
            if row.factor > MOST_FACTOR {
                let message = format!(
                    "{subject} has a `factor` of {}, and the most is {MOST_FACTOR}. Lower it.",
                    row.factor
                );
                let finding = error(context, FINISH_FACTOR_TOO_HIGH, [], message);
                findings.push(finding.with("factor", i64::from(row.factor)));
            }
        }
        _ => {}
    }
    if let FeatureHandle::Beneath(named) = handle {
        named_twice(context, named, findings);
    }
}

/// Reports the first repeated kind in a feature's list of works.
fn work_kind_twice(context: &Context<'_>, works: &[RulesetKey], findings: &mut Vec<Finding>) {
    if let Some((first, second)) = repeated_work(works) {
        let subject = subject_capitalised(context);
        let kind = &works[first];
        findings.push(
            error(
                context,
                WORK_KIND_TWICE,
                [],
                format!(
                    "{subject} gives `{kind}` twice in `works`, at {first} and {second}. +                     Give each kind of work once."
                ),
            )
            .with("first", count(first))
            .with("second", count(second)),
        );
    }
}

/// Reports a household with the fields of both kinds of household or a size of 0, and, from the
/// persons that name it, one with two heads, more persons than its size or members whose relations
/// do not fit it.
fn household(context: &mut Context<'_>, h: Handle<Household>, findings: &mut Vec<Finding>) {
    let layers = context.layers();
    let Some((_, row)) = layers.actors.households.get(h) else {
        return;
    };
    let subject = subject_capitalised(context);
    if let Some(kind) = &row.kind {
        if let Some(class) = &row.class {
            findings.push(error(
                context,
                INSTITUTIONAL_HOUSEHOLD_WITH_CLASS,
                [],
                format!(
                    "{subject} has the `kind` `{kind}`, which makes it institutional, and the \
                     `class` `{class}`, which only an ordinary household has. Remove one of them."
                ),
            ));
        }
        if row.family_of.is_some() {
            findings.push(error(
                context,
                INSTITUTIONAL_HOUSEHOLD_WITH_FAMILY_OF,
                [],
                format!(
                    "{subject} has the `kind` `{kind}`, which makes it institutional, and a \
                     `family_of`, which only an ordinary household has. Remove one of them."
                ),
            ));
        }
    } else if row.keeper.is_some() {
        findings.push(error(
            context,
            HOUSEHOLD_KEEPER_WITHOUT_KIND,
            [],
            format!(
                "{subject} has a `keeper` but no `kind`, and only an institutional household has \
                 a keeper. Give its kind, or remove the keeper."
            ),
        ));
    }
    if row.size == Some(0) {
        findings.push(error(
            context,
            HOUSEHOLD_SIZE_ZERO,
            [],
            format!("{subject} has a `size` of 0. A household has at least one member."),
        ));
    }

    let persons_layer = layer_of::<Person>();
    let persons = &layers.actors.persons;
    let mut members: Vec<(Id, PersonRow)> = Vec::new();
    for referrer in context.referrers() {
        let Subject::Feature { layer, id } = referrer else {
            continue;
        };
        if layer != persons_layer {
            continue;
        }
        let Some(person) = persons.handle(id.as_str()) else {
            continue;
        };
        let Some((_, person_row)) = context.get(persons, person) else {
            continue;
        };
        if person_row.household == h {
            members.push((id, person_row));
        }
    }
    let heads = members.iter().filter(|(_, person)| person.head);
    let heads: Vec<Id> = heads.map(|(id, _)| id.clone()).collect();
    if heads.len() > 1 {
        let list: Vec<String> = heads.iter().map(|id| format!("`{id}`")).collect();
        findings.push(
            error(
                context,
                HOUSEHOLD_TWO_HEADS,
                heads.clone(),
                format!(
                    "{subject} is headed by {}, and a household has at most one head. Make one \
                     of them its head.",
                    list.join(" and ")
                ),
            )
            .with("heads", count(heads.len())),
        );
    }
    relations(context, row.kind.is_some(), &members, findings);
    if let Some(size) = row.size
        && size > 0
        && members.len() > size as usize
    {
        findings.push(
            error(
                context,
                HOUSEHOLD_MORE_PERSONS_THAN_SIZE,
                [],
                format!(
                    "{subject} has a `size` of {size}, but {} persons name it as their \
                     `household`, and its size counts the persons the document gives. Raise its \
                     size, or move persons to another household.",
                    members.len()
                ),
            )
            .with("size", size)
            .with("persons", count(members.len())),
        );
    }
}

/// Reports an institutional household with a member who is not a dependant, or each child of the
/// head of an ordinary one who was born before the head.
fn relations(
    context: &Context<'_>,
    institutional: bool,
    members: &[(Id, PersonRow)],
    findings: &mut Vec<Finding>,
) {
    let subject = subject_capitalised(context);
    if institutional {
        // A head with a relation has a finding of its own.
        let is_kin =
            |row: &PersonRow| !row.head && row.relation.is_some_and(|of| of != Relation::Dependant);
        let kin = members.iter().filter(|(_, row)| is_kin(row));
        let kin: Vec<Id> = kin.map(|(id, _)| id.clone()).collect();
        if !kin.is_empty() {
            let list: Vec<String> = kin.iter().map(|id| format!("`{id}`")).collect();
            let message = format!(
                "{subject} is institutional, and gives {} a `relation` other than `dependant`. The \
                 members of an institutional household are not kin. Remove the relation.",
                list.join(" and ")
            );
            findings.push(error(
                context,
                INSTITUTIONAL_HOUSEHOLD_WITH_KIN,
                kin,
                message,
            ));
        }
        return;
    }
    // Of two heads, the document does not say whose child it is.
    let mut heads = members.iter().filter(|(_, row)| row.head);
    let (Some((head, head_row)), None) = (heads.next(), heads.next()) else {
        return;
    };
    for (child, row) in members {
        if row.relation == Some(Relation::Child)
            && let (Some(born), Some(head_born)) = (row.born, head_row.born)
            && born < head_born
        {
            let message = format!(
                "{subject} has the child `{child}`, born in {born}, before its head `{head}`, born \
                 in {head_born}. Correct one of the years, or give the person another `relation`."
            );
            let others = [child.clone(), head.clone()];
            findings.push(
                error(context, CHILD_BORN_BEFORE_HEAD, others, message)
                    .with("child", born)
                    .with("head", head_born),
            );
        }
    }
}

/// Reports a feature that the gazetteer names more than once, by one entry or by several.
fn named_twice(context: &mut Context<'_>, named: Named, findings: &mut Vec<Finding>) {
    let gazetteer = &context.layers().gazetteer;
    let mut entries: Vec<Id> = Vec::new();
    let mut times = 0;
    for referrer in context.referrers() {
        let Subject::Feature { layer, id } = referrer else {
            continue;
        };
        if layer != NAMES {
            continue;
        }
        let Some(entry) = gazetteer.handle(id.as_str()) else {
            continue;
        };
        let Some((_, row)) = context.get(gazetteer, entry) else {
            continue;
        };
        let here = row.of.iter().filter(|&&of| of == named).count();
        if here > 0 {
            times += here;
            entries.push(id);
        }
    }
    if times < 2 {
        return;
    }
    let list: Vec<String> = entries.iter().map(|id| format!("`{id}`")).collect();
    let by = if entries.len() == 1 {
        format!("{} times by the entry {}", times, list[0])
    } else {
        format!("by the entries {}", list.join(", "))
    };
    let message = format!(
        "{} is named {by} of the gazetteer, and a feature has at most one name. Keep one, and \
         remove the others.",
        subject_capitalised(context)
    );
    findings
        .push(error(context, FEATURE_NAMED_TWICE, entries, message).with("names", count(times)));
}

/// Reports each finish that more than one feature gives. It is a check of the city, since no
/// feature refers to another that gives the same finish.
pub(super) fn finishes_twice(context: &mut Context<'_>) -> Vec<Finding> {
    let finishes = &context.layers().finishes;
    let mut given: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
    for (id, handle) in finishes.index().iter() {
        if let Some((_, row)) = context.get(finishes, handle) {
            given.entry(row.finish).or_default().push(id.clone());
        }
    }
    let repeated = given.into_iter().filter(|(_, ids)| ids.len() > 1);
    let finding = |(finish, ids): (Id, Vec<Id>)| {
        let list: Vec<String> = ids.iter().map(|id| format!("`{id}`")).collect();
        let message = format!(
            "The finish `{finish}` is given by {}, and a finish has at most one factor. Keep one, \
             and remove the others.",
            list.join(", ")
        );
        Finding::new(Severity::Error, FINISH_GIVEN_TWICE, ids, message)
    };
    repeated.map(finding).collect()
}
