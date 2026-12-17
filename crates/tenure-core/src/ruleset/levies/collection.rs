//! The collection of levies (M42): who collects a levy, which may differ by kind of settlement and
//! under a switch, and who answers for its arrears.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::LevyPayer;
use super::{Levy, Sections, share};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::holdings::{ObjectKind, Superior, Tenure};
use crate::ruleset::number::Number;
use crate::ruleset::ordered::{check_uncovered, covers};

/// A way a levy is collected, in the kinds of settlement it is for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Collecting {
    /// The kinds of settlement it is for, each given once. Absent, any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settlement_kinds: Vec<Id>,
    /// How the levy is collected there.
    pub way: Collection,
}

/// How a levy is collected.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Collection {
    /// By the payee's officers, the holders of the offices (M36) that collect it, at a cost in
    /// their pay.
    Officers {},
    /// By a farmer, who holds the revenue for a term as a holding let to a bidder for a fixed
    /// sum, and keeps what it collects.
    Farm {
        /// The tenure (M38) of the right to collect a levy under which the farm is held, held of
        /// any holder or of whoever is paid the levy.
        tenure: Id,
        /// The fixed sum, as a share of the expected receipts, in thousandths from 1 to 1000.
        share: Number<u32>,
        /// The debt by which the farmer owes a shortfall it cannot meet. Absent, it meets the
        /// shortfall from its own money.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        owes: Option<FarmDebt>,
    },
    /// By the liable community through its head, with the joint liability of its body (M35), for
    /// a levy owed by bodies or by their members.
    Community {
        /// The kind of actor of the body, which has members and a head.
        actor_kind: Id,
    },
    /// By the payer, who delivers by the levy's terms.
    Payer {},
}

/// The debt by which a farmer owes a shortfall it cannot meet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FarmDebt {
    /// The rule of security (M49) on which the debt is secured, which offers sureties.
    pub security: Id,
    /// The rule of default (M49) under which the payee acts if the farmer does not pay. Absent,
    /// the debt is carried, and the farmer is never in default.
    #[serde(rename = "default", default, skip_serializing_if = "Option::is_none")]
    pub on_default: Option<Id>,
}

/// Who answers for the arrears of a levy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Answers {
    /// The payer.
    Payer,
    /// The body of the community that owes it or collects it.
    Body,
    /// The farmer that collects it.
    Collector,
}

/// Checks the ways a levy is collected, tried in order.
pub(super) fn check_collection(
    levy: &Levy,
    ways: &[Collecting],
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if ways.is_empty() {
        return Err(FieldError::new("", "it gives no way of collection"));
    }
    for (at, collecting) in ways.iter().enumerate() {
        let within = |error: FieldError| error.within(&format!("[{at}]"));
        check_unique(&collecting.settlement_kinds, "settlement_kinds").map_err(within)?;
        let last = at + 1 == ways.len();
        let open = collecting.settlement_kinds.is_empty();
        if last && !open {
            return Err(within(FieldError::new(
                "settlement_kinds",
                "the last way is for some kinds of settlement, so the levy goes uncollected in \
                 the rest",
            )));
        }
        if !last && open {
            return Err(within(FieldError::new(
                "settlement_kinds",
                "only the last way is for any kind of settlement, since the ways after it never \
                 apply",
            )));
        }
        check_uncovered(ways, at, "collection", "way", |earlier, later| {
            covers(&earlier.settlement_kinds, &later.settlement_kinds)
        })
        .map_err(within)?;
        check_way(levy, &collecting.way, sections).map_err(|error| within(error.within("way")))?;
    }
    Ok(())
}

/// Checks a way a levy is collected.
fn check_way(levy: &Levy, way: &Collection, sections: &Sections<'_>) -> Result<(), FieldError> {
    match way {
        Collection::Officers {} => {
            let collected = sections.actors.actors.iter().any(|kind| {
                kind.offices
                    .iter()
                    .any(|office| office.collects.contains(&levy.id))
            });
            if !collected {
                return Err(FieldError::new(
                    "kind",
                    "no office collects the levy, so it has no officers to collect it",
                ));
            }
        }
        Collection::Farm {
            tenure,
            share: part,
            ..
        } => {
            let found = sections.holdings.tenure(tenure, "tenure")?;
            if !found.holds(ObjectKind::Levy) {
                return Err(FieldError::new(
                    "tenure",
                    format!("`{tenure}` holds no right to collect a levy"),
                ));
            }
            check_farmed_of(levy, found, sections)?;
            share(part, 1000, "a share of the receipts", "share")?;
        }
        Collection::Community { actor_kind } => {
            let kind = sections.actors.actor_kind(actor_kind, "actor_kind")?;
            if kind
                .rules
                .as_ref()
                .and_then(|rules| rules.head.as_ref())
                .is_none()
            {
                return Err(FieldError::new(
                    "actor_kind",
                    format!("`{actor_kind}` has no head to collect through"),
                ));
            }
            let owed_by = match (
                levy.apportioned(),
                levy.direct().map(|direct| &direct.payer),
            ) {
                (Some(apportioned), _) => match apportioned.community.body() {
                    Some(body) => body,
                    None => {
                        return Err(FieldError::new(
                            "kind",
                            "the levy is apportioned among households without a body, which has \
                             no head to collect it",
                        ));
                    }
                },
                (None, Some(LevyPayer::Member { actor_kind: body })) => body,
                _ => {
                    return Err(FieldError::new(
                        "kind",
                        "only a levy owed by bodies or by their members is collected through a \
                         body's head",
                    ));
                }
            };
            if owed_by != actor_kind {
                return Err(FieldError::new(
                    "actor_kind",
                    format!(
                        "the levy is owed by bodies of `{owed_by}` or their members, which collect it"
                    ),
                ));
            }
        }
        Collection::Payer {} => {}
    }
    Ok(())
}

/// Checks that the tenure `tenure` of a farm is held of whoever lets it: of the kind of actor that
/// lays the levy, or, for a due paid to the superior of each holding, of a kind of actor that its
/// tenure is held of, or of any holder. A superior that may be anyone lets it under a tenure held
/// of any holder.
fn check_farmed_of(
    levy: &Levy,
    tenure: &Tenure,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let letters: Vec<&Id> = match &levy.actor_kind {
        Some(kind) => vec![kind],
        None => {
            let superior = levy
                .due()
                .and_then(|due| due.tenure.as_ref())
                .and_then(|id| sections.holdings.tenures.get(id.as_str()))
                .map(|held| &held.superior);
            match superior {
                Some(Superior::Actor { actor_kind }) => vec![actor_kind],
                Some(Superior::Joint { superiors }) => {
                    superiors.iter().map(|joint| &joint.actor_kind).collect()
                }
                _ => Vec::new(),
            }
        }
    };
    let let_by =
        tenure.superior == (Superior::Any {}) || letters.iter().any(|kind| tenure.held_of(kind));
    if let_by {
        Ok(())
    } else {
        Err(FieldError::new(
            "tenure",
            format!(
                "`{}` is not held of any holder or of whoever is paid the levy, so the farm is not \
                 let by its payee",
                tenure.id
            ),
        ))
    }
}

/// The ways of collection the levy has under any value of its switch.
fn ways(levy: &Levy) -> impl Iterator<Item = &Collection> {
    levy.collection.iter().flat_map(|collection| {
        collection
            .branches()
            .flat_map(|ways| ways.iter().map(|collecting| &collecting.way))
    })
}

/// Checks who answers for a levy's arrears: a body only where a body owes or collects it, one of
/// which has joint liability, by which it answers for its members; and a collector only where a
/// farmer collects it and owes what it does not collect.
pub(super) fn check_answers(
    levy: &Levy,
    answers: Answers,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    match answers {
        Answers::Payer => Ok(()),
        Answers::Body => {
            let owing = levy
                .apportioned()
                .and_then(|apportioned| apportioned.community.body());
            let collecting = ways(levy).filter_map(|way| match way {
                Collection::Community { actor_kind } => Some(actor_kind),
                _ => None,
            });
            let bodies: Vec<&Id> = owing.into_iter().chain(collecting).collect();
            if bodies.is_empty() {
                return Err(FieldError::new(
                    "answers",
                    "no body owes or collects the levy to answer for its arrears",
                ));
            }
            let joint = bodies.iter().any(|body| {
                sections
                    .actors
                    .actors
                    .get(body.as_str())
                    .and_then(|kind| kind.rules.as_ref())
                    .is_some_and(|rules| rules.joint.is_some())
            });
            if joint {
                Ok(())
            } else {
                Err(FieldError::new(
                    "answers",
                    "no body that owes or collects the levy has joint liability, by which it \
                     answers for its members' arrears",
                ))
            }
        }
        Answers::Collector => {
            if !ways(levy).any(|way| matches!(way, Collection::Farm { .. })) {
                return Err(FieldError::new(
                    "answers",
                    "no farmer collects the levy to answer for its arrears",
                ));
            }
            if ways(levy).any(|way| matches!(way, Collection::Farm { owes: Some(_), .. })) {
                Ok(())
            } else {
                Err(FieldError::new(
                    "answers",
                    "no farmer that collects the levy owes what it does not collect, so none \
                     answers for its arrears",
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests;
