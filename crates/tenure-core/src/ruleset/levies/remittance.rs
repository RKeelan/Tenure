//! Remittances (M45): standing transfers between two actors, or between an actor and the outside
//! world, for which nothing is given in return, with their amount, what they stand for, their
//! terms and dates, and their arrears.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::direct::positive;
use super::{Levy, Sections, share};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::actors::{Purpose, Revenue};
use crate::ruleset::calendar::DateExpr;
use crate::ruleset::goods::is_false;
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::obligation::{Denomination, ObligationTerms};
use crate::ruleset::society::check_dates;
use crate::ruleset::switch::{SwitchCondition, check_when};

/// A remittance (M45): a standing transfer from a payer to a payee, either of which may be the
/// outside world, for which nothing is given in return.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Remittance {
    /// Its identifier.
    pub id: Id,
    /// The switch values under which it is owed; absent, it always is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// Who pays it.
    pub payer: RemittanceParty,
    /// Who receives it.
    pub payee: RemittanceParty,
    /// How much is owed, in the unit of its terms' denomination.
    pub amount: RemittanceAmount,
    /// What it stands for, and so what ends if it stops. Absent, nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stands_for: Option<StandsFor>,
    /// The terms (M7) on which its rows are stated, settled and delivered.
    pub terms: ObligationTerms,
    /// The days on which it creates rows, each given once. A table from the scenario and a call
    /// have none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dates: Vec<DateExpr>,
    /// Who answers for its arrears, which are carried, and the remedy for them. Absent, the payer
    /// answers, and there is no remedy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrears: Option<RemittanceArrears>,
}

impl Declared for Remittance {
    fn id(&self) -> &Id {
        &self.id
    }
}

impl Remittance {
    /// Whether it is owed wholly in days of labour, as a call for labour is, so that it moves
    /// hours and no fund pays or receives it.
    #[must_use]
    pub fn in_labour(&self) -> bool {
        !self.terms.pays_besides_labour()
    }
}

/// The payer or the payee of a remittance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum RemittanceParty {
    /// Each actor of a kind (M35), from or into the fund whose charges or revenues name the
    /// remittance.
    Actor {
        /// The kind of actor.
        actor_kind: Id,
    },
    /// The outside world, to whose account a remittance goes and from which one comes.
    Outside {},
}

impl RemittanceParty {
    /// The kind of actor, or none for the outside world.
    #[must_use]
    pub fn actor_kind(&self) -> Option<&Id> {
        match self {
            Self::Actor { actor_kind } => Some(actor_kind),
            Self::Outside {} => None,
        }
    }
}

/// How much a remittance owes, in the unit of its terms' denomination.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum RemittanceAmount {
    /// A sum fixed for ever, on each of its dates.
    Fixed {
        /// The sum, at least 1.
        amount: Number<i64>,
    },
    /// A quota for each of the payer's levies (M42).
    Quota {
        /// The quotas, at least one, each for a levy given once.
        quotas: Vec<LevyQuota>,
    },
    /// The assessed total of the payer's levies, the payer bearing any shortfall in collection.
    Assessed {
        /// The levies, at least one, each given once.
        levies: Vec<Id>,
    },
    /// What the payer collected of its levies, less a share it keeps.
    Collected {
        /// The levies, at least one, each given once.
        levies: Vec<Id>,
        /// The share it keeps, in thousandths, from 1 to 999.
        kept: Number<u32>,
    },
    /// A share of what the payer's levies yield.
    Receipts {
        /// The levies, at least one, each given once.
        levies: Vec<Id>,
        /// The share, in thousandths, from 1 to 1000.
        share: Number<u32>,
    },
    /// A sum for each unit of the payer's official assessment (M39).
    Official {
        /// The sum, at least 1.
        amount: Number<i64>,
    },
    /// A table of dated quantities that the scenario gives.
    Scenario {
        /// Whether quantities of a good are scaled by the harvest factor (M15) at the payer's
        /// place; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        harvest: bool,
    },
    /// An occasional call for money, goods or labour.
    Call {
        /// The yearly chance of a call, in thousandths, from 1 to 999.
        chance: Number<u32>,
        /// The size of a call, at least 1.
        amount: Number<i64>,
        /// For a call for labour from the outside world, the kind of institutional household
        /// (M34) as which the gang arrives for the term, fed as its support says. Only such a
        /// call has it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        institution: Option<Id>,
    },
}

impl RemittanceAmount {
    /// The levies it names, with the field of each.
    fn levies(&self) -> Vec<(String, &Id)> {
        match self {
            Self::Quota { quotas } => quotas
                .iter()
                .enumerate()
                .map(|(at, quota)| (format!("quotas[{at}].levy"), &quota.levy))
                .collect(),
            Self::Assessed { levies }
            | Self::Collected { levies, .. }
            | Self::Receipts { levies, .. } => levies
                .iter()
                .enumerate()
                .map(|(at, levy)| (format!("levies[{at}]"), levy))
                .collect(),
            _ => Vec::new(),
        }
    }
}

/// A quota owed for one of the payer's levies.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LevyQuota {
    /// The levy.
    pub levy: Id,
    /// The quota, at least 1.
    pub amount: Number<i64>,
}

/// What a remittance stands for, and so what ends if it stops.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum StandsFor {
    /// Levies (M42) that the payer collects for itself.
    Levies {
        /// The levies, at least one, each given once.
        levies: Vec<Id>,
    },
    /// A duty of service.
    Service {},
    /// A grant of standing (M52).
    Standing {
        /// The standing.
        standing: Id,
    },
    /// Tribute.
    Tribute {},
}

/// Who answers for a remittance's arrears, and the remedy for them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemittanceArrears {
    /// The office (M36) of the payer's kind whose holder answers for them. Absent, the payer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub office: Option<Id>,
    /// The remedy. Absent, the arrears are carried and nothing else is done.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remedy: Option<RemittanceRemedy>,
}

/// The remedy for a remittance's arrears.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum RemittanceRemedy {
    /// The payee replaces the payer's officers.
    Replace {},
    /// The payee reduces the sum on petition.
    Reduce {
        /// The share by which it reduces it, in thousandths, from 1 to 999.
        share: Number<u32>,
    },
    /// The payee withdraws the levies or the standing that the remittance stands for.
    Withdraw {},
}

/// Checks a remittance, in the order of its fields.
pub(super) fn check_remittance(
    remittance: &Remittance,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let actors = sections.actors;
    check_when(remittance.when.as_ref(), sections.terms.switches)?;
    if let Some(kind) = remittance.payer.actor_kind() {
        actors.actor_kind(kind, "payer.actor_kind")?;
    }
    match remittance.payee.actor_kind() {
        Some(kind) => {
            actors.actor_kind(kind, "payee.actor_kind")?;
        }
        None if remittance.payer.actor_kind().is_none() => {
            return Err(FieldError::new(
                "payee",
                "the payer is the outside world, so the payee is not",
            ));
        }
        None => {}
    }
    check_amount(remittance, sections).map_err(|error| error.within("amount"))?;
    if let Some(StandsFor::Levies { levies }) = &remittance.stands_for {
        let within = |error: FieldError| error.within("stands_for");
        if levies.is_empty() {
            return Err(within(FieldError::new("levies", "it gives no levy")));
        }
        let fields: Vec<_> = levies
            .iter()
            .enumerate()
            .map(|(at, levy)| (format!("levies[{at}]"), levy))
            .collect();
        check_levies(remittance, levies, &fields, sections).map_err(within)?;
    }
    check_terms(remittance, sections).map_err(|error| error.within("terms"))?;
    actors.resolve_redemption(&remittance.terms, "terms")?;
    check_dated(remittance, sections)?;
    if let Some(arrears) = &remittance.arrears {
        check_arrears(remittance, arrears, sections).map_err(|error| error.within("arrears"))?;
    }
    check_funds(remittance, sections)
}

/// Checks a remittance's amount against its payer and terms.
fn check_amount(remittance: &Remittance, sections: &Sections<'_>) -> Result<(), FieldError> {
    match &remittance.amount {
        RemittanceAmount::Fixed { amount } | RemittanceAmount::Official { amount } => {
            positive(amount, "amount")?;
        }
        RemittanceAmount::Quota { quotas } => {
            if quotas.is_empty() {
                return Err(FieldError::new("quotas", "it gives no quota"));
            }
            for (at, quota) in quotas.iter().enumerate() {
                positive(&quota.amount, &format!("quotas[{at}].amount"))?;
            }
        }
        RemittanceAmount::Assessed { levies } => {
            if levies.is_empty() {
                return Err(FieldError::new("levies", "it gives no levy"));
            }
        }
        RemittanceAmount::Collected { levies, kept } => {
            if levies.is_empty() {
                return Err(FieldError::new("levies", "it gives no levy"));
            }
            share(kept, 999, "a share kept", "kept")?;
        }
        RemittanceAmount::Receipts {
            levies,
            share: part,
        } => {
            if levies.is_empty() {
                return Err(FieldError::new("levies", "it gives no levy"));
            }
            share(part, 1000, "a share", "share")?;
        }
        RemittanceAmount::Scenario { harvest } => {
            if *harvest && !matches!(remittance.terms.denomination, Denomination::Good { .. }) {
                return Err(FieldError::new(
                    "harvest",
                    "the quantities are not of a good, so no harvest scales them",
                ));
            }
        }
        RemittanceAmount::Call {
            chance,
            amount,
            institution,
        } => {
            share(chance, 999, "a chance", "chance")?;
            positive(amount, "amount")?;
            let gang = remittance.in_labour() && remittance.payer.actor_kind().is_none();
            match institution {
                Some(institution) if gang => {
                    sections.work.institution_kind(institution, "institution")?;
                }
                Some(_) => {
                    return Err(FieldError::new(
                        "institution",
                        "only a gang called for labour from the outside world arrives as an \
                         institutional household",
                    ));
                }
                None if gang => {
                    return Err(FieldError::new(
                        "institution",
                        "a gang called for labour from the outside world arrives as an \
                         institutional household, and none is given",
                    ));
                }
                None => {}
            }
        }
    }
    let levies = remittance.amount.levies();
    if !levies.is_empty() {
        let ids: Vec<Id> = levies.iter().map(|(_, levy)| (*levy).clone()).collect();
        check_levies(remittance, &ids, &levies, sections)?;
    }
    if matches!(
        remittance.amount,
        RemittanceAmount::Assessed { .. }
            | RemittanceAmount::Collected { .. }
            | RemittanceAmount::Receipts { .. }
    ) {
        check_units(remittance, &levies, sections)?;
    }
    if matches!(remittance.amount, RemittanceAmount::Official { .. }) {
        let Some(payer) = remittance.payer.actor_kind() else {
            return Err(FieldError::new(
                "kind",
                "the payer is the outside world, which has no official assessment",
            ));
        };
        let official = sections
            .holdings
            .assessment
            .as_ref()
            .is_some_and(|assessment| assessment.official.contains(payer));
        if !official {
            return Err(FieldError::new(
                "kind",
                format!("the assessment gives `{payer}` no official figure"),
            ));
        }
    }
    Ok(())
}

/// Checks the levies `ids`, each named at its field in `fields`: each given once, declared and
/// received by the payer, which is an actor.
fn check_levies(
    remittance: &Remittance,
    ids: &[Id],
    fields: &[(String, &Id)],
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let Some(payer) = remittance.payer.actor_kind() else {
        return Err(FieldError::new(
            "kind",
            "the payer is the outside world, which receives no levy",
        ));
    };
    for (at, (field, levy)) in fields.iter().enumerate() {
        if ids[..at].contains(levy) {
            return Err(FieldError::new(field, format!("`{levy}` is given twice")));
        }
        let Some(found) = sections.levies.get(levy.as_str()) else {
            return Err(FieldError::new(field, format!("there is no levy `{levy}`")));
        };
        if !found.received_by(payer, sections.holdings) {
            return Err(FieldError::new(
                field,
                format!("`{levy}` is not paid to actors of the kind `{payer}`, which pay this"),
            ));
        }
    }
    Ok(())
}

/// Checks that each of the declared levies in `levies`, named at its field, on which the amount is
/// reckoned is owed in the remittance's denomination, under its own terms and, for a due, under
/// its terms for every kind of land.
fn check_units(
    remittance: &Remittance,
    levies: &[(String, &Id)],
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let unit = &remittance.terms.denomination;
    let in_unit = |levy: &Levy| {
        levy.terms.denomination == *unit
            && levy.due().is_none_or(|due| {
                due.land_terms
                    .iter()
                    .all(|land| land.terms.denomination == *unit)
            })
    };
    for (field, levy) in levies {
        if sections
            .levies
            .get(levy.as_str())
            .is_some_and(|found| !in_unit(found))
        {
            return Err(FieldError::new(
                field,
                format!(
                    "`{levy}` is not owed in the remittance's denomination, so the amount is not \
                     reckoned in its unit"
                ),
            ));
        }
    }
    Ok(())
}

/// Checks a remittance's terms: they check as any obligation's do, deliver to declared kinds of
/// store, and owe days of labour of declared labour groups only for a call, and then nothing
/// besides.
fn check_terms(remittance: &Remittance, sections: &Sections<'_>) -> Result<(), FieldError> {
    let terms = &remittance.terms;
    terms.check(sections.terms)?;
    for (field, group) in terms.labour_groups() {
        if !matches!(remittance.amount, RemittanceAmount::Call { .. }) {
            return Err(FieldError::new(
                field,
                "days of labour are owed by a remittance only on a call",
            ));
        }
        if terms.pays_besides_labour() {
            return Err(FieldError::new(
                field,
                "a call for labour is owed wholly in days of labour, and the terms pay something \
                 besides",
            ));
        }
        sections.work.labour_group(group, &field)?;
    }
    for (field, store_kind) in terms.store_kinds() {
        sections.markets.store_kind(store_kind, &field)?;
    }
    Ok(())
}

/// Checks a remittance's dates: a table from the scenario and a call have none, and any other
/// has at least one, each a date expression that checks and given once.
fn check_dated(remittance: &Remittance, sections: &Sections<'_>) -> Result<(), FieldError> {
    let undated = match remittance.amount {
        RemittanceAmount::Scenario { .. } => Some("the scenario's table dates it"),
        RemittanceAmount::Call { .. } => Some("a call is drawn by its chance"),
        _ => None,
    };
    match (undated, remittance.dates.is_empty()) {
        (Some(why), false) => {
            return Err(FieldError::new(
                "dates",
                format!("{why}, so it has no dates"),
            ));
        }
        (None, true) => {
            return Err(FieldError::new(
                "dates",
                "the remittance has no dates, so it is never owed",
            ));
        }
        _ => {}
    }
    for (at, date) in remittance.dates.iter().enumerate() {
        let field = format!("dates[{at}]");
        check_dates(date, sections.terms, sections.production)
            .map_err(|error| error.within(&field))?;
        if remittance.dates[..at].contains(date) {
            return Err(FieldError::new(field, "the date is already given"));
        }
    }
    Ok(())
}

/// Checks who answers for a remittance's arrears, and the remedy.
fn check_arrears(
    remittance: &Remittance,
    arrears: &RemittanceArrears,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let Some(payer) = remittance.payer.actor_kind() else {
        return Err(FieldError::new(
            "",
            "the payer is the outside world, which falls into no arrears",
        ));
    };
    if let Some(office) = &arrears.office {
        let (kind, _) = sections.actors.office(office, "office")?;
        if kind.id != *payer {
            return Err(FieldError::new(
                "office",
                format!("`{office}` is not an office of the payer, `{payer}`"),
            ));
        }
    }
    match &arrears.remedy {
        Some(RemittanceRemedy::Reduce { share: part }) => {
            share(part, 999, "a share", "remedy.share")?;
        }
        Some(RemittanceRemedy::Withdraw {})
            if !matches!(
                remittance.stands_for,
                Some(StandsFor::Levies { .. } | StandsFor::Standing { .. })
            ) =>
        {
            return Err(FieldError::new(
                "remedy",
                "the remittance stands for no levies or standing, so nothing is withdrawn",
            ));
        }
        _ => {}
    }
    Ok(())
}

/// Checks that the funds of an actor that pays or receives a remittance in money or goods name
/// it: a charge of a fund of the payer's kind gives its place among the fund's charges, and a
/// revenue of a fund of the payee's kind receives it.
fn check_funds(remittance: &Remittance, sections: &Sections<'_>) -> Result<(), FieldError> {
    if remittance.in_labour() {
        return Ok(());
    }
    if let Some(payer) = remittance.payer.actor_kind() {
        let met = sections.actors.actor_kind(payer, "payer.actor_kind")?.funds.iter().any(|fund| {
            fund.charges.iter().any(|charge| {
                matches!(&charge.purpose, Purpose::Remittance { remittance: id } if *id == remittance.id)
            })
        });
        if !met {
            return Err(FieldError::new(
                "payer",
                format!(
                    "no charge of a fund of `{payer}` pays the remittance, so it has no place \
                     among the fund's charges"
                ),
            ));
        }
    }
    if let Some(payee) = remittance.payee.actor_kind() {
        let received = sections
            .actors
            .actor_kind(payee, "payee.actor_kind")?
            .funds
            .iter()
            .any(|fund| {
                fund.revenues.iter().any(|revenue| {
                matches!(revenue, Revenue::Remittance { remittance: id } if *id == remittance.id)
            })
            });
        if !received {
            return Err(FieldError::new(
                "payee",
                format!("no fund of `{payee}` is assigned the remittance, so none receives it"),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
