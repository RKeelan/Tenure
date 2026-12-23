//! References between features: identifiers given to two layers, references to features no longer
//! in the place, and cycles of references.

use std::collections::BTreeSet;

use super::{
    Context, DANGLING_REFERENCE, DUPLICATE_IDENTIFIER, REFERENCE_CYCLE, count, error, kind,
    subject_capitalised,
};
use crate::document::{FeatureTable, Id, Layer};
use crate::finding::Finding;
use crate::layers::actors::{Actors, Place};
use crate::layers::establishments::{Operator, Premises};
use crate::layers::fortifications::FortificationShape;
use crate::layers::gazetteer::Named;
use crate::layers::holdings::{Holder, HoldingObject, Party};
use crate::table::{Columns, Handle};
use crate::validate::features::{FeatureHandle, layer_index, layer_of};

/// Reports an identifier that features of other layers also have. Each feature with it reports
/// the others.
pub(super) fn identifier(context: &mut Context<'_>, findings: &mut Vec<Finding>) {
    let (Some(layer), Some(id)) = (context.layer(), context.id()) else {
        return;
    };
    let others: Vec<usize> = FeatureHandle::layers_of(context.layers(), id)
        .into_iter()
        .filter(|&other| other != layer)
        .collect();
    if others.is_empty() {
        return;
    }
    for &other in &others {
        context.read(other, id);
    }
    let names: Vec<String> = others
        .iter()
        .map(|&other| format!("the {} `{id}`", kind(other)))
        .collect();
    findings.push(error(
        context,
        DUPLICATE_IDENTIFIER,
        [],
        format!(
            "{} has the identifier of {}, and an identifier is unique across the document. Give \
             one of them another identifier.",
            subject_capitalised(context),
            names.join(" and ")
        ),
    ));
}

/// Whether `handle` resolves to a feature of `table`, recording that the check read it.
pub(super) fn resolves<L: Layer, C: Columns + Clone>(
    context: &mut Context<'_>,
    table: &FeatureTable<L, C>,
    handle: Handle<L>,
) -> bool {
    match table.id(handle) {
        Some(id) => {
            context.read(layer_of::<L>(), id);
            true
        }
        None => false,
    }
}

/// The references a check of dangling references reports: for each field, the position in its
/// list if it is one, what it names, and whether that resolves.
struct Dangling<'c, 'a> {
    context: &'c mut Context<'a>,
    found: Vec<(&'static str, Option<usize>, &'static str)>,
}

impl Dangling<'_, '_> {
    /// Notes the reference `handle` of the field `field`, at `index` in a list, to a `what` of
    /// `table`, if it does not resolve.
    fn check<L: Layer, C: Columns + Clone>(
        &mut self,
        field: &'static str,
        index: Option<usize>,
        what: &'static str,
        table: &FeatureTable<L, C>,
        handle: Handle<L>,
    ) {
        if !resolves(self.context, table, handle) {
            self.found.push((field, index, what));
        }
    }

    /// Notes the reference `party` of the field `field` to an actor or an authored household.
    fn party(&mut self, field: &'static str, actors: &Actors, party: Party) {
        match party {
            Party::Actor(h) => self.check(field, None, "corporate actor", &actors.actors, h),
            Party::Household(h) => self.check(field, None, "household", &actors.households, h),
        }
    }

    /// Notes every reference of a list field.
    fn list<L: Layer, C: Columns + Clone>(
        &mut self,
        field: &'static str,
        what: &'static str,
        table: &FeatureTable<L, C>,
        handles: impl IntoIterator<Item = Handle<L>>,
    ) {
        for (i, handle) in handles.into_iter().enumerate() {
            self.check(field, Some(i), what, table, handle);
        }
    }
}

/// Reports each reference of the subject to a feature no longer in the place, in the order of its
/// fields.
pub(super) fn dangling(
    context: &mut Context<'_>,
    handle: FeatureHandle,
    findings: &mut Vec<Finding>,
) {
    let layers = context.layers();
    let physical = &layers.physical;
    let region = &layers.region;
    let actors = &layers.actors;
    let mut d = Dangling {
        context,
        found: Vec::new(),
    };
    match handle {
        FeatureHandle::Beneath(named) => match named {
            Named::District(h) => {
                if let Some((_, row)) = physical.districts.get(h)
                    && let Some(within) = row.within
                {
                    d.check("within", None, "district", &physical.districts, within);
                }
            }
            Named::Water(h) => {
                if let Some((_, row)) = physical.water.get(h) {
                    d.list("fed_by", "feature of water", &physical.water, row.fed_by);
                }
            }
            Named::Fortification(h) => {
                if let Some((_, row)) = physical.fortifications.get(h)
                    && let FortificationShape::On(on) = row.shape
                {
                    let table = &physical.fortifications;
                    d.check("on", None, "fortification", table, on.along);
                }
            }
            Named::StreetNode(h) => {
                if let Some((_, (_, Some(gate)))) = physical.streets.nodes.get(h) {
                    d.check(
                        "gate",
                        None,
                        "fortification",
                        &physical.fortifications,
                        gate,
                    );
                }
            }
            Named::StreetSegment(h) => {
                if let Some((_, row)) = physical.streets.segments.get(h) {
                    let nodes = &physical.streets.nodes;
                    d.check("from", None, "street node", nodes, row.from);
                    d.check("to", None, "street node", nodes, row.to);
                }
            }
            Named::Parcel(h) => {
                if let Some((_, row)) = physical.cadastre.parcels.get(h) {
                    let blocks = &physical.cadastre.city_blocks;
                    d.check("city_block", None, "city block", blocks, row.city_block);
                    let spans = row.frontage.iter().map(|span| span.along);
                    d.list(
                        "frontage",
                        "street segment",
                        &physical.streets.segments,
                        spans,
                    );
                }
            }
            Named::Structure(h) => {
                if let Some((_, row)) = physical.structures.get(h) {
                    let parcels = &physical.cadastre.parcels;
                    d.check("parcel", None, "parcel", parcels, row.parcel);
                    let along = row.entrances.iter().map(|entrance| entrance.along);
                    d.list(
                        "entrances",
                        "street segment",
                        &physical.streets.segments,
                        along,
                    );
                }
            }
            Named::Gateway(h) => {
                if let Some((_, gateway)) = region.gateways.get(h) {
                    d.check(
                        "node",
                        None,
                        "street node",
                        &physical.streets.nodes,
                        gateway.node,
                    );
                }
            }
            Named::Route(h) => {
                if let Some((_, row)) = region.routes.get(h) {
                    let units = &region.rural_units;
                    d.check("rural_unit", None, "rural unit", units, row.rural_unit);
                    d.check("gateway", None, "gateway", &region.gateways, row.gateway);
                    d.list("legs", "route leg", &region.route_legs, row.legs);
                }
            }
            Named::Channel(h) => {
                if let Some((_, row)) = region.channels.get(h) {
                    d.list("fed_by", "channel", &region.channels, row.fed_by);
                    let water = &physical.water;
                    d.list("fed_by_water", "feature of water", water, row.fed_by_water);
                    d.list("waters", "rural unit", &region.rural_units, row.waters);
                    d.list("feeds", "feature of water", water, row.feeds);
                }
            }
            Named::Tract(h) => {
                if let Some((_, row)) = d.context.get(&region.tracts, h) {
                    d.list(
                        "rural_units",
                        "rural unit",
                        &region.rural_units,
                        row.rural_units,
                    );
                    d.list("districts", "district", &physical.districts, row.districts);
                    d.list("parcels", "parcel", &physical.cadastre.parcels, row.parcels);
                    d.list(
                        "route_legs",
                        "route leg",
                        &region.route_legs,
                        row.route_legs,
                    );
                    for (field, works) in [
                        ("protected_by", row.protected_by),
                        ("flooded_by", row.flooded_by),
                    ] {
                        for (index, work) in works.into_iter().enumerate() {
                            if let Some(id) = work.id(physical, &region.route_legs) {
                                d.context.read(layer_index(work.layer()), id);
                            } else {
                                d.found.push((field, Some(index), "work"));
                            }
                        }
                    }
                }
            }
            Named::Dwelling(h) => {
                if let Some((_, row)) = layers.dwellings.get(h) {
                    let structures = &physical.structures;
                    d.check("structure", None, "structure", structures, row.structure);
                }
            }
            Named::Actor(h) => {
                if let Some((_, row)) = actors.actors.get(h) {
                    if let Some(overlord) = row.overlord {
                        d.check(
                            "overlord",
                            None,
                            "corporate actor",
                            &actors.actors,
                            overlord,
                        );
                    }
                    for (i, place) in row.jurisdiction.into_iter().enumerate() {
                        let field = "jurisdiction";
                        let index = Some(i);
                        match place {
                            Place::District(p) => {
                                d.check(field, index, "district", &physical.districts, p);
                            }
                            Place::CityBlock(p) => {
                                let blocks = &physical.cadastre.city_blocks;
                                d.check(field, index, "city block", blocks, p);
                            }
                            Place::RuralUnit(p) => {
                                d.check(field, index, "rural unit", &region.rural_units, p);
                            }
                            Place::Gateway(p) => {
                                d.check(field, index, "gateway", &region.gateways, p);
                            }
                            Place::RouteLeg(p) => {
                                d.check(field, index, "route leg", &region.route_legs, p);
                            }
                        }
                    }
                }
            }
            Named::Household(h) => {
                if let Some((_, row)) = actors.households.get(h) {
                    if let Some(keeper) = row.keeper {
                        d.check("keeper", None, "corporate actor", &actors.actors, keeper);
                    }
                    if let Some(family_of) = row.family_of {
                        d.check(
                            "family_of",
                            None,
                            "corporate actor",
                            &actors.actors,
                            family_of,
                        );
                    }
                }
            }
            Named::Person(h) => {
                if let Some((_, row)) = actors.persons.get(h) {
                    let households = &actors.households;
                    d.check("household", None, "household", households, row.household);
                }
            }
            Named::Holding(h) => {
                if let Some((_, row)) = layers.holdings.get(h) {
                    match row.object {
                        HoldingObject::Parcel(p) => {
                            let parcels = &physical.cadastre.parcels;
                            d.check("parcel", None, "parcel", parcels, p);
                        }
                        HoldingObject::Dwelling(p) => {
                            d.check("dwelling", None, "dwelling", &layers.dwellings, p);
                        }
                        HoldingObject::RuralUnit(p, _) => {
                            d.check("rural_unit", None, "rural unit", &region.rural_units, p);
                        }
                    }
                    if let Some(held_of) = row.held_of {
                        d.check("held_of", None, "holding", &layers.holdings, held_of);
                    }
                    if let Holder::Party(party) = row.holder {
                        d.party("holder", actors, party);
                    }
                }
            }
            Named::Establishment(h) => {
                if let Some((_, row)) = layers.establishments.get(h) {
                    match row.premises {
                        Premises::Structure(p) => {
                            let structures = &physical.structures;
                            d.check("structure", None, "structure", structures, p);
                        }
                        Premises::Parcel(p) => {
                            let parcels = &physical.cadastre.parcels;
                            d.check("parcel", None, "parcel", parcels, p);
                        }
                    }
                    if let Operator::Party(party) = row.operator {
                        d.party("operator", actors, party);
                    }
                }
            }
            Named::Terrace(_)
            | Named::SpotHeight(_)
            | Named::Breakline(_)
            | Named::CityBlock(_)
            | Named::RuralUnit(_)
            | Named::RouteLeg(_) => {}
        },
        FeatureHandle::Name(h) => {
            if let Some((_, row)) = layers.gazetteer.get(h) {
                for (i, named) in row.of.into_iter().enumerate() {
                    match named.id(layers.beneath()) {
                        Some(id) => d.context.read(layer_index(named.layer()), id),
                        None => d.found.push(("of", Some(i), "feature")),
                    }
                }
            }
        }
        FeatureHandle::Finish(_) => {}
    }
    let Dangling { context, found } = d;
    for (field, index, what) in found {
        let at = index.map_or_else(String::new, |i| format!(", at index {i},"));
        let mut finding = error(
            context,
            DANGLING_REFERENCE,
            [],
            format!(
                "{} names in `{field}`{at} a {what} that is no longer in the place. Name one that \
                 is, or remove the reference.",
                subject_capitalised(context)
            ),
        );
        if let Some(i) = index {
            finding = finding.with("index", count(i));
        }
        findings.push(finding);
    }
}

/// Reports a cycle of references that leads from the subject back to it: through `within` of a
/// district, `fed_by` of water or of a channel, `on` of a fortification, `overlord` of an actor or
/// `held_of` of a holding.
/// Every feature on a cycle reports it, from itself.
pub(super) fn cycles(
    context: &mut Context<'_>,
    handle: FeatureHandle,
    findings: &mut Vec<Finding>,
) {
    let layers = context.layers();
    let physical = &layers.physical;
    let FeatureHandle::Beneath(named) = handle else {
        return;
    };
    let cycle = match named {
        Named::District(h) => {
            let found = cycle(context, &physical.districts, h, |row| {
                row.within.into_iter().collect()
            });
            found.map(|ids| ("within", ids))
        }
        Named::Water(h) => {
            cycle(context, &physical.water, h, |row| row.fed_by).map(|ids| ("fed_by", ids))
        }
        Named::Fortification(h) => {
            let found = cycle(context, &physical.fortifications, h, |row| {
                match row.shape {
                    FortificationShape::On(on) => vec![on.along],
                    FortificationShape::Shape(_) => Vec::new(),
                }
            });
            found.map(|ids| ("on", ids))
        }
        Named::Channel(h) => {
            let channels = &layers.region.channels;
            cycle(context, channels, h, |row| row.fed_by).map(|ids| ("fed_by", ids))
        }
        Named::Actor(h) => {
            let actors = &layers.actors.actors;
            let found = cycle(context, actors, h, |row| row.overlord.into_iter().collect());
            found.map(|ids| ("overlord", ids))
        }
        Named::Holding(h) => {
            let holdings = &layers.holdings;
            let found = cycle(context, holdings, h, |row| {
                row.held_of.into_iter().collect()
            });
            found.map(|ids| ("held_of", ids))
        }
        _ => None,
    };
    let Some((field, ids)) = cycle else {
        return;
    };
    let subject = subject_capitalised(context);
    let message = if ids.len() == 1 {
        format!("{subject} names itself in `{field}`. Remove the reference.")
    } else {
        let chain: Vec<String> = ids.iter().map(|id| format!("`{id}`")).collect();
        format!(
            "{subject} leads back to itself through `{field}`, by way of {}. Remove one of the \
             references so that the chain ends.",
            chain[1..].join(", ")
        )
    };
    findings.push(
        error(context, REFERENCE_CYCLE, ids[1..].to_vec(), message)
            .with("length", count(ids.len())),
    );
}

/// The first cycle, in the order of the references `next` gives, that leads from the feature
/// `start` of `table` back to it, as the identifiers of its features from `start`, or `None` if
/// there is none. It reads every feature it reaches.
fn cycle<L: Layer, C: Columns + Clone>(
    context: &mut Context<'_>,
    table: &FeatureTable<L, C>,
    start: Handle<L>,
    next: impl Fn(C::Row) -> Vec<Handle<L>>,
) -> Option<Vec<Id>> {
    let (_, row) = table.get(start)?;
    let mut seen: BTreeSet<Handle<L>> = BTreeSet::from([start]);
    // The path from `start`, each feature with the references from it still to follow.
    let mut path: Vec<(Handle<L>, std::vec::IntoIter<Handle<L>>)> =
        vec![(start, next(row).into_iter())];
    while let Some((_, rest)) = path.last_mut() {
        let Some(handle) = rest.next() else {
            path.pop();
            continue;
        };
        if handle == start {
            let ids = path.iter().map(|(h, _)| table.id(*h).cloned());
            return ids.collect();
        }
        if !seen.insert(handle) {
            continue;
        }
        if let Some((_, row)) = context.get(table, handle) {
            path.push((handle, next(row).into_iter()));
        }
    }
    None
}
