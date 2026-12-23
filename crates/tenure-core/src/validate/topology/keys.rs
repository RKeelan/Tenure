//! The document's ruleset keys, resolved against the ruleset: a rural unit's kinds of land and a
//! holding's land, declared in `production.json`; the bonds and statuses of a rural unit's people,
//! declared in `society.json`; the kinds of street segments, route legs and
//! gateways, declared in `markets.json`; a dwelling's share, a household's class, a person's
//! statuses with their dimensions, and an open holding's class, declared in `society.json`;
//! an establishment's kind, a person's occupation and an institutional household's kind,
//! declared in `work.json`; an actor's kind, declared in `actors.json`, which needs
//! authorisation if the actor is authorised; and the tenure of a holding or an open operator and
//! the kind of owner of an open holding or operator, declared in `holdings.json`; and a
//! structure's kind and materials, a fortification's kind, a street segment's rank, the kinds of
//! water features and region channels, and the kinds of point works on parcels, declared in
//! `settlements.json`. [`works`] also checks a structure's kind with what it houses.

use super::works;
use super::{
    AUTHORISATION_NOT_NEEDED, Context, PEOPLE_STATUS_BONDABLE, STATUS_NOT_IN_DIMENSION,
    UNKNOWN_RULESET_KEY, WATER_KIND_NOT_CHANNEL, count, error, subject_capitalised,
};
use crate::finding::Finding;
use crate::layers::establishments::{Operator, Premises};
use crate::layers::gazetteer::Named;
use crate::layers::holdings::{Holder, HoldingObject};
use crate::layers::region::RuralStanding;
use crate::ruleset::settlements::{WaterRole, WorkForm};
use crate::validate::features::FeatureHandle;

/// Reports each ruleset key of the subject that the ruleset does not declare, and a status given
/// in a dimension other than its own or to people under no bond who need one. Without a ruleset, it reports nothing. Only a subject with
/// a key to resolve reads the ruleset.
pub(super) fn check(context: &mut Context<'_>, handle: FeatureHandle, findings: &mut Vec<Finding>) {
    let layers = context.layers();
    let subject = subject_capitalised(context);
    let unknown_in = |field: &str, key: &str, what: &str, file: &str| {
        format!(
            "{subject} gives `{key}` in `{field}`, which the ruleset does not declare among its \
             {what} in {file}. Use a declared key, or declare it."
        )
    };
    let unknown = |field: &str, key: &str, what: &str| unknown_in(field, key, what, "society.json");
    let leg_kind = |ruleset: &crate::ruleset::Ruleset, kind: &str| {
        let declared = ruleset
            .mechanisms
            .markets
            .legs
            .as_ref()
            .is_some_and(|legs| legs.kinds.get(kind).is_some());
        (!declared).then(|| unknown_in("kind", kind, "kinds of leg", "markets.json"))
    };
    match handle {
        FeatureHandle::Beneath(Named::StreetSegment(h)) => {
            let Some((_, row)) = layers.physical.streets.segments.get(h) else {
                return;
            };
            let Some(ruleset) = context.ruleset() else {
                return;
            };
            if let Some(message) = leg_kind(ruleset, row.kind.as_str()) {
                findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
            }
            if let Some(rank) = &row.rank
                && ruleset
                    .mechanisms
                    .settlements
                    .street_ranks
                    .get(rank.as_str())
                    .is_none()
            {
                let message = unknown_in("rank", rank.as_str(), "street ranks", "settlements.json");
                findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
            }
            works::attached(context, ruleset, &row.works, WorkForm::Segment {}, findings);
        }
        FeatureHandle::Beneath(Named::Water(h)) => {
            let Some((_, row)) = context.get(&layers.physical.water, h) else {
                return;
            };
            let Some(ruleset) = context.ruleset() else {
                return;
            };
            let kind = row.kind.as_str();
            let declared = ruleset
                .mechanisms
                .settlements
                .water
                .as_ref()
                .is_some_and(|water| water.kinds.get(kind).is_some());
            if !declared {
                let message = unknown_in("kind", kind, "kinds of water", "settlements.json");
                findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
            }
            works::attached(context, ruleset, &row.works, WorkForm::Water {}, findings);
        }
        FeatureHandle::Beneath(Named::Channel(h)) => {
            let Some((_, row)) = context.get(&layers.region.channels, h) else {
                return;
            };
            let Some(ruleset) = context.ruleset() else {
                return;
            };
            let kind = row.kind.as_str();
            let unfed = row.fed_by.is_empty() && row.fed_by_water.is_empty();
            match ruleset
                .mechanisms
                .settlements
                .water
                .as_ref()
                .and_then(|water| water.kinds.get(kind))
            {
                None => {
                    let message = unknown_in("kind", kind, "kinds of water", "settlements.json");
                    findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
                }
                Some(water) if matches!(water.role, WaterRole::Channel { .. }) => {}
                Some(water) if unfed && matches!(water.role, WaterRole::Source { .. }) => {}
                Some(water) => {
                    let role = water.role.name();
                    let allowed = if unfed {
                        "`channel` or `source`"
                    } else {
                        "`channel`"
                    };
                    let message = format!(
                        "{subject} gives `{kind}` in `kind`, which has the role `{role}` in \
                         settlements.json. Give a kind of water with the role {allowed}."
                    );
                    findings.push(error(context, WATER_KIND_NOT_CHANNEL, [], message));
                }
            }
        }
        FeatureHandle::Beneath(Named::Tract(h)) => {
            if let Some((_, row)) = context.get(&layers.region.tracts, h) {
                works::tract(context, &row, findings);
            }
        }
        FeatureHandle::Beneath(Named::Parcel(h)) => {
            let Some((_, row)) = context.get(&layers.physical.cadastre.parcels, h) else {
                return;
            };
            works::points(context, &row.points, findings);
        }
        FeatureHandle::Beneath(Named::RouteLeg(h)) => {
            let Some((_, row)) = layers.region.route_legs.get(h) else {
                return;
            };
            let Some(ruleset) = context.ruleset() else {
                return;
            };
            if let Some(message) = leg_kind(ruleset, row.kind.as_str()) {
                findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
            }
            works::attached(context, ruleset, &row.works, WorkForm::Leg {}, findings);
        }
        FeatureHandle::Beneath(Named::RuralUnit(h)) => {
            let Some((_, row)) = layers.region.rural_units.get(h) else {
                return;
            };
            if row.land.is_empty() && row.people.is_empty() {
                return;
            }
            let Some(ruleset) = context.ruleset() else {
                return;
            };
            let land_use = ruleset.mechanisms.production.land_use.as_ref();
            for (i, land) in row.land.iter().enumerate() {
                let kind = land.kind.as_str();
                if land_use
                    .and_then(|land_use| land_use.kinds.get(kind))
                    .is_none()
                {
                    let message = unknown_in("land", kind, "kinds of land", "production.json");
                    findings.push(
                        error(context, UNKNOWN_RULESET_KEY, [], message).with("index", count(i)),
                    );
                }
            }
            let society = &ruleset.mechanisms.society;
            for (i, people) in row.people.iter().enumerate() {
                let (code, message) = match &people.standing {
                    RuralStanding::Bond(bond) => match society.bonds.get(bond.as_str()) {
                        Some(_) => continue,
                        None => (
                            UNKNOWN_RULESET_KEY,
                            unknown("people", bond.as_str(), "bonds"),
                        ),
                    },
                    RuralStanding::Status(status) => match society.statuses.get(status.as_str()) {
                        Some(declared) if !declared.bondable => continue,
                        Some(_) => (
                            PEOPLE_STATUS_BONDABLE,
                            format!(
                                "{subject} gives people of the status `{status}` in `people`, \
                                 which is held only under a bond. Give their `bond` in place of \
                                 the status."
                            ),
                        ),
                        None => (
                            UNKNOWN_RULESET_KEY,
                            unknown("people", status.as_str(), "statuses"),
                        ),
                    },
                };
                findings.push(error(context, code, [], message).with("index", count(i)));
            }
        }
        FeatureHandle::Beneath(Named::Gateway(h)) => {
            let Some((_, row)) = layers.region.gateways.get(h) else {
                return;
            };
            let Some(ruleset) = context.ruleset() else {
                return;
            };
            let kind = row.kind.as_str();
            if ruleset.mechanisms.markets.gateways.get(kind).is_none() {
                let message = unknown_in("kind", kind, "kinds of gateway", "markets.json");
                findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
            }
        }
        FeatureHandle::Beneath(Named::Dwelling(h)) => {
            let Some((_, row)) = layers.dwellings.get(h) else {
                return;
            };
            let Some(ruleset) = context.ruleset() else {
                return;
            };
            let society = &ruleset.mechanisms.society;
            if society.dwelling_shares.get(row.share.as_str()).is_none() {
                let message = unknown("share", row.share.as_str(), "dwelling shares");
                findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
            } else {
                works::dwelling(context, ruleset, &row.share, row.structure, findings);
            }
        }
        FeatureHandle::Beneath(Named::Structure(h)) => {
            let Some((_, row)) = layers.physical.structures.get(h) else {
                return;
            };
            works::structure(context, &row, findings);
        }
        FeatureHandle::Beneath(Named::Fortification(h)) => {
            let Some((_, row)) = layers.physical.fortifications.get(h) else {
                return;
            };
            works::fortification(context, &row.kind, findings);
        }
        FeatureHandle::Beneath(Named::Actor(h)) => {
            let Some((_, row)) = layers.actors.actors.get(h) else {
                return;
            };
            let Some(ruleset) = context.ruleset() else {
                return;
            };
            let kind = row.kind.as_str();
            match ruleset.mechanisms.actors.actors.get(kind) {
                None => {
                    let message = unknown_in("kind", kind, "kinds of actor", "actors.json");
                    findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
                }
                Some(declared) if row.authorised && declared.authorisation.is_none() => {
                    let message = format!(
                        "{subject} is `authorised`, and its kind `{kind}` needs no authorisation \
                         in actors.json. Remove `authorised`, or give the kind an `authorisation`."
                    );
                    findings.push(error(context, AUTHORISATION_NOT_NEEDED, [], message));
                }
                Some(_) => {}
            }
        }
        FeatureHandle::Beneath(Named::Household(h)) => {
            let Some((_, row)) = layers.actors.households.get(h) else {
                return;
            };
            if row.class.is_none() && row.kind.is_none() {
                return;
            }
            let Some(ruleset) = context.ruleset() else {
                return;
            };
            if let Some(class) = row.class
                && ruleset
                    .mechanisms
                    .society
                    .classes
                    .get(class.as_str())
                    .is_none()
            {
                let message = unknown("class", class.as_str(), "classes");
                findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
            }
            if let Some(kind) = row.kind
                && ruleset
                    .mechanisms
                    .work
                    .institutional_households
                    .get(kind.as_str())
                    .is_none()
            {
                let message = unknown_in(
                    "kind",
                    kind.as_str(),
                    "kinds of institutional household",
                    "work.json",
                );
                findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
            }
        }
        FeatureHandle::Beneath(Named::Holding(h)) => {
            let Some((_, row)) = layers.holdings.get(h) else {
                return;
            };
            let land = match row.object {
                HoldingObject::RuralUnit(_, Some(land)) => Some(land.kind),
                _ => None,
            };
            let (owner_kind, class) = match row.holder {
                Holder::Open(open) => (Some(open.owner_kind), open.class),
                Holder::Party(_) => (None, None),
            };
            // Every holding has a tenure to resolve.
            let Some(ruleset) = context.ruleset() else {
                return;
            };
            let holdings = &ruleset.mechanisms.holdings;
            if let Some(land) = land {
                let land_use = ruleset.mechanisms.production.land_use.as_ref();
                if land_use
                    .and_then(|land_use| land_use.kinds.get(land.as_str()))
                    .is_none()
                {
                    let message =
                        unknown_in("land", land.as_str(), "kinds of land", "production.json");
                    findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
                }
            }
            if holdings.tenures.get(row.tenure.as_str()).is_none() {
                let message = unknown_in("tenure", row.tenure.as_str(), "tenures", "holdings.json");
                findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
            }
            if let Some(owner_kind) = owner_kind
                && holdings.owner_kinds.get(owner_kind.as_str()).is_none()
            {
                let message = unknown_in(
                    "owner_kind",
                    owner_kind.as_str(),
                    "kinds of owner",
                    "holdings.json",
                );
                findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
            }
            if let Some(class) = class
                && ruleset
                    .mechanisms
                    .society
                    .classes
                    .get(class.as_str())
                    .is_none()
            {
                let message = unknown("class", class.as_str(), "classes");
                findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
            }
        }
        FeatureHandle::Beneath(Named::Establishment(h)) => {
            let Some((_, row)) = layers.establishments.get(h) else {
                return;
            };
            let Some(ruleset) = context.ruleset() else {
                return;
            };
            let kind = row.kind.as_str();
            if ruleset.mechanisms.work.establishments.get(kind).is_none() {
                let message = unknown_in("kind", kind, "kinds of establishment", "work.json");
                findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
            } else if let Premises::Structure(structure) = row.premises {
                works::establishment(context, ruleset, &row.kind, structure, findings);
            }
            if let Operator::Open(open) = &row.operator {
                let holdings = &ruleset.mechanisms.holdings;
                if holdings.tenures.get(open.tenure.as_str()).is_none() {
                    let message =
                        unknown_in("tenure", open.tenure.as_str(), "tenures", "holdings.json");
                    findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
                }
                if holdings.owner_kinds.get(open.owner_kind.as_str()).is_none() {
                    let message = unknown_in(
                        "owner_kind",
                        open.owner_kind.as_str(),
                        "kinds of owner",
                        "holdings.json",
                    );
                    findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
                }
            }
        }
        FeatureHandle::Beneath(Named::Person(h)) => {
            let Some((_, row)) = layers.actors.persons.get(h) else {
                return;
            };
            if row.statuses.is_empty() && row.occupation.is_none() {
                return;
            }
            let Some(ruleset) = context.ruleset() else {
                return;
            };
            if let Some(occupation) = row.occupation
                && ruleset
                    .mechanisms
                    .work
                    .occupations
                    .get(occupation.as_str())
                    .is_none()
            {
                let message = unknown_in(
                    "occupation",
                    occupation.as_str(),
                    "occupations",
                    "work.json",
                );
                findings.push(error(context, UNKNOWN_RULESET_KEY, [], message));
            }
            let society = &ruleset.mechanisms.society;
            for (i, given) in row.statuses.iter().enumerate() {
                let dimension = given.dimension.as_str();
                let declared = society.dimensions.get(dimension).is_some();
                if !declared {
                    let message = unknown("statuses", dimension, "dimensions of status");
                    findings.push(
                        error(context, UNKNOWN_RULESET_KEY, [], message).with("index", count(i)),
                    );
                }
                let Some(status) = society.statuses.get(given.status.as_str()) else {
                    let message = unknown("statuses", given.status.as_str(), "statuses");
                    findings.push(
                        error(context, UNKNOWN_RULESET_KEY, [], message).with("index", count(i)),
                    );
                    continue;
                };
                // A status given in a dimension the ruleset does not declare is reported once,
                // for the dimension.
                if declared && status.dimension.as_str() != dimension {
                    findings.push(
                        error(
                            context,
                            STATUS_NOT_IN_DIMENSION,
                            [],
                            format!(
                                "{subject} gives the status `{}` in the dimension `{dimension}` \
                                 in `statuses`, but it is a status of the dimension `{}`. Give \
                                 it with its own dimension, or give a status of `{dimension}`.",
                                given.status, status.dimension
                            ),
                        )
                        .with("index", count(i)),
                    );
                }
            }
        }
        _ => {}
    }
}
