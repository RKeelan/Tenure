//! Dues (M42): levies on holdings, owed by whoever holds them. A due is charged on every holding
//! of a tenure, or on single holdings that the city document names, and gives its amount for each
//! term, when in the term it is paid, whose standing its liability reads, the years a new holding
//! is spared, the terms of a charge created by sale, what follows arrears, and terms for
//! holdings of particular kinds of land.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Levy, LevyBase, Sections, check_terms, share};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::{at_least_one, is_false};
use crate::ruleset::holdings::{AssessmentDenomination, ObjectKind, Tenure};
use crate::ruleset::mechanisms::Declarations;
use crate::ruleset::number::Number;
use crate::ruleset::obligation::{Denomination, ObligationTerms};
use crate::ruleset::ordered::{check_uncovered, covers, covers_one};

/// What a due gives besides the fields every levy has.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LevyDue {
    /// The tenure (M38) on every holding of which it is charged. Absent, it is charged on the
    /// single holdings that the city document names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenure: Option<Id>,
    /// The amount for each term, in the unit of the terms' denomination.
    pub amount: DueAmount,
    /// Whether it is paid at the start of each term rather than at its end; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub advance: bool,
    /// The share of a term's amount paid on entry to a holding, in thousandths from 1 to 1000.
    /// Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<Number<u32>>,
    /// Whose status, class, household and other standing the levy's liability and exemptions
    /// read. Absent, the holder's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standing_of: Option<StandingOf>,
    /// The years, at least 1, for which a new holding, such as reclaimed land, is spared it.
    /// Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_holdings: Option<Number<u32>>,
    /// For a charge created by sale (M48), its terms. Absent, it is not one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charge: Option<SaleCharge>,
    /// What follows arrears of it. Absent, they are carried without penalty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrears: Option<DueArrears>,
    /// Terms in place of the levy's for holdings of particular kinds of land, each kind once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub land_terms: Vec<LandTerms>,
}

/// The amount of a due for each term.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DueAmount {
    /// A fixed sum or quantity for the holding.
    Fixed {
        /// The amount, at least 1.
        amount: Number<i64>,
    },
    /// So much for each hectare of land, by kind and grade.
    Area {
        /// The rates, at least one, no two for the same kind and grade.
        rates: Vec<AreaDue>,
    },
    /// So much for each metre of frontage, for a holding of a parcel.
    Frontage {
        /// The amount for a metre, at least 1.
        amount: Number<i64>,
    },
    /// So much for each unit of the capital the superior supplies, by good.
    Stock {
        /// The rates, at least one, each for a good of the tenure's capital, given once.
        rates: Vec<StockDue>,
    },
    /// So much for a dwelling, by its building type, its share and the kind of settlement, which
    /// is the design's rent.
    Dwelling {
        /// The rates, at least one, tried in order; only the last has no condition.
        rates: Vec<DwellingDue>,
    },
    /// A rate on the holding's assessment (M39).
    Assessment {
        /// The rate, in thousandths of the assessment, from 1 to 1,000,000.
        rate: Number<u32>,
    },
    /// A share of each harvest, taken at the field.
    Harvest {
        /// The shares, at least one, each of a crop or a herd given once.
        shares: Vec<HarvestShare>,
        /// The dues taken at the field before it, each a share of the harvest given once.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        after: Vec<Id>,
    },
    /// A share of the holder's net receipts from the holding, such as the rents of those who hold
    /// of the holder or the tolls of a mill, for a due that passes up a chain.
    Receipts {
        /// The share, in thousandths, from 1 to 1000.
        share: Number<u32>,
    },
    /// A rate on another due of the holding, in that due's denomination.
    Due {
        /// The other due, on the same tenure.
        due: Id,
        /// The rate, in thousandths of the other due, from 1 to 1,000,000.
        rate: Number<u32>,
    },
}

/// A due's amount for a hectare of land of a kind and grade.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AreaDue {
    /// The kind of land (M14).
    pub land: Id,
    /// The grade of land. Absent, land of the kind whose grade has no rate of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grade: Option<Id>,
    /// The amount for a hectare, at least 1.
    pub amount: Number<i64>,
}

/// A due's amount for each unit of a good of the capital the superior supplies.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StockDue {
    /// The good.
    pub good: Id,
    /// The amount for a thousandth of its unit, or an item, at least 1.
    pub amount: Number<i64>,
}

/// A due's amount for a dwelling, where its conditions hold.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DwellingDue {
    /// The building type (M55) of the dwelling. Absent, any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub building_type: Option<Id>,
    /// The dwelling share (M29) the dwelling is. Absent, any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share: Option<Id>,
    /// The kinds of settlement, each given once. Absent, any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settlement_kinds: Vec<Id>,
    /// The amount, at least 1.
    pub amount: Number<i64>,
}

/// A share of the harvest of a crop or a herd.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HarvestShare {
    /// The crop (M13). Given exactly when `herd` is not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<Id>,
    /// The herd (M13), whose yearly output, such as wool and young, is its harvest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub herd: Option<Id>,
    /// The share, in thousandths, from 1 to 1000.
    pub share: Number<u32>,
}

/// Whose standing a due's liability and exemptions read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum StandingOf {
    /// The holder's.
    Holder,
    /// The occupier's, at the bottom of the chain of holdings.
    Occupier,
}

/// The terms of a due that is a charge created by sale (M48), such as a rent charge.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SaleCharge {
    /// The years' purchase at which it is sold, at least 1.
    pub years: Number<u32>,
    /// Whether the holder may redeem it for the same sum; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub redeemable: bool,
    /// The years, at least 1, of vacancy or ruin after which it lapses. Absent, it never does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lapses: Option<Number<u32>>,
}

/// What follows arrears of a due, giving at least one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DueArrears {
    /// The penalty added to arrears, in thousandths of them, from 1 to 1000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub penalty: Option<Number<u32>>,
    /// The terms left unpaid, at least 1, after which the remedies of security and default (M49)
    /// apply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remedies: Option<Number<u32>>,
}

/// Terms of a due for holdings of a kind of land.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LandTerms {
    /// The kind of land (M14).
    pub land: Id,
    /// The terms (M7), in place of the levy's.
    pub terms: ObligationTerms,
}

impl Levy {
    /// The levy's fields as a due, if it is one.
    #[must_use]
    pub fn due(&self) -> Option<&LevyDue> {
        match &self.base {
            LevyBase::Due(due) => Some(due.as_ref()),
            _ => None,
        }
    }
}

/// Checks that an amount, in the field `field`, is at least 1.
fn positive(amount: &Number<i64>, field: &str) -> Result<(), FieldError> {
    if amount.get() < 1 {
        return Err(FieldError::new(field, "an amount is at least 1"));
    }
    Ok(())
}

/// Checks a rate in thousandths from 1 to 1,000,000.
fn rate(rate: &Number<u32>, field: &str) -> Result<(), FieldError> {
    share(rate, 1_000_000, "a rate", field)
}

/// Checks the fields of the due `due` of the levy `levy`, in their order, with their paths from
/// the due.
pub(super) fn check_due(
    levy: &Levy,
    due: &LevyDue,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let tenure = match &due.tenure {
        Some(id) => Some(sections.holdings.tenure(id, "tenure")?),
        None => None,
    };
    if levy.actor_kind.is_none() && tenure.is_some_and(|tenure| !tenure.has_superior()) {
        return Err(FieldError::new(
            "tenure",
            "a holding under the tenure is held of no one, so a due paid to its superior is paid \
             to no one",
        ));
    }
    check_amount(levy, due, tenure, sections).map_err(|error| error.within("amount"))?;
    if let Some(entry) = &due.entry {
        share(entry, 1000, "a share paid on entry", "entry")?;
    }
    if due.standing_of == Some(StandingOf::Occupier)
        && levy.liable.is_none()
        && levy.exemptions.is_empty()
    {
        return Err(FieldError::new(
            "standing_of",
            "the levy gives neither liability nor exemptions, so whose standing they read does \
             not matter",
        ));
    }
    if let Some(years) = &due.new_holdings {
        at_least_one(years, "a number of years").map_err(|error| error.within("new_holdings"))?;
    }
    if let Some(charge) = &due.charge {
        at_least_one(&charge.years, "a years' purchase")
            .map_err(|error| error.within("charge.years"))?;
        if let Some(lapses) = &charge.lapses {
            at_least_one(lapses, "a number of years")
                .map_err(|error| error.within("charge.lapses"))?;
        }
    }
    if let Some(arrears) = &due.arrears {
        if arrears.penalty.is_none() && arrears.remedies.is_none() {
            return Err(FieldError::new(
                "arrears",
                "it gives neither a penalty nor remedies",
            ));
        }
        if let Some(penalty) = &arrears.penalty {
            share(penalty, 1000, "a penalty", "arrears.penalty")?;
        }
        if let Some(remedies) = &arrears.remedies {
            at_least_one(remedies, "a number of terms")
                .map_err(|error| error.within("arrears.remedies"))?;
        }
    }
    if !due.land_terms.is_empty()
        && !matches!(
            due.amount,
            DueAmount::Area { .. } | DueAmount::Assessment { .. } | DueAmount::Harvest { .. }
        )
    {
        return Err(FieldError::new(
            "land_terms",
            "the amount is not by land, its assessment or its harvest, so it does not differ by \
             kind of land",
        ));
    }
    for (at, terms) in due.land_terms.iter().enumerate() {
        let field = format!("land_terms[{at}]");
        sections
            .production
            .land_kind(&terms.land, &format!("{field}.land"))?;
        if due.land_terms[..at]
            .iter()
            .any(|earlier| earlier.land == terms.land)
        {
            return Err(FieldError::new(
                format!("{field}.land"),
                format!("`{}` already has terms", terms.land),
            ));
        }
        if !charges_land(due, &terms.land, sections) {
            return Err(FieldError::new(
                format!("{field}.land"),
                format!(
                    "the amount charges nothing on land of the kind `{}`",
                    terms.land
                ),
            ));
        }
        check_terms(&terms.terms, sections)
            .map_err(|error| error.within(&format!("{field}.terms")))?;
        sections
            .actors
            .resolve_redemption(&terms.terms, &format!("{field}.terms"))?;
    }
    Ok(())
}

/// Checks that a tenure, if the due is charged on one, holds some kind of object that `holds`
/// admits, where without one `consequence` follows.
fn check_objects(
    tenure: Option<&Tenure>,
    holds: impl Fn(ObjectKind) -> bool,
    consequence: &str,
) -> Result<(), FieldError> {
    match tenure {
        Some(tenure) if !tenure.objects.iter().any(|object| holds(*object)) => Err(
            FieldError::new("", format!("the tenure `{}` {consequence}", tenure.id)),
        ),
        _ => Ok(()),
    }
}

/// The terms of the due `due` of the levy `levy` for a holding of land of the kind `land`.
fn terms_for<'a>(levy: &'a Levy, due: &'a LevyDue, land: &Id) -> &'a ObligationTerms {
    due.land_terms
        .iter()
        .find(|terms| terms.land == *land)
        .map_or(&levy.terms, |terms| &terms.terms)
}

/// Whether a due's amount charges anything on land of the kind `land`: by area, a rate for the
/// kind; on the harvest, a share of a crop grown or a herd kept on it; on the assessment, any.
fn charges_land(due: &LevyDue, land: &Id, sections: &Sections<'_>) -> bool {
    let production = sections.production;
    match &due.amount {
        DueAmount::Area { rates } => rates.iter().any(|rate| rate.land == *land),
        DueAmount::Harvest { shares, .. } => shares.iter().any(|part| {
            let crop = part
                .crop
                .as_ref()
                .and_then(|crop| production.crops.get(crop.as_str()));
            let herd = part
                .herd
                .as_ref()
                .and_then(|herd| production.herds.get(herd.as_str()));
            crop.is_some_and(|crop| crop.land_kind == *land)
                || herd.is_some_and(|herd| herd.land_kind == *land)
        }),
        _ => true,
    }
}

/// Checks a due's amount.
fn check_amount(
    levy: &Levy,
    due: &LevyDue,
    tenure: Option<&Tenure>,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let production = sections.production;
    match &due.amount {
        DueAmount::Fixed { amount } => positive(amount, "amount"),
        DueAmount::Area { rates } => {
            check_objects(tenure, ObjectKind::has_area, "holds no object with an area")?;
            if rates.is_empty() {
                return Err(FieldError::new("rates", "it gives no rate"));
            }
            for (at, rate) in rates.iter().enumerate() {
                let field = format!("rates[{at}]");
                production.land_kind(&rate.land, &format!("{field}.land"))?;
                if let Some(grade) = &rate.grade {
                    production.check_grade(grade, &format!("{field}.grade"))?;
                }
                if rates[..at]
                    .iter()
                    .any(|earlier| earlier.land == rate.land && earlier.grade == rate.grade)
                {
                    return Err(FieldError::new(
                        field,
                        "an earlier rate is for the same kind and grade of land",
                    ));
                }
                positive(&rate.amount, &format!("{field}.amount"))?;
            }
            Ok(())
        }
        DueAmount::Frontage { amount } => {
            check_objects(
                tenure,
                |object| object == ObjectKind::Parcel,
                "holds no parcels, which alone have frontage",
            )?;
            positive(amount, "amount")
        }
        DueAmount::Stock { rates } => {
            let capital = tenure.and_then(|tenure| tenure.capital.as_ref());
            let Some(capital) = capital else {
                return Err(FieldError::new(
                    "",
                    "the due is not charged on a tenure whose superior supplies capital",
                ));
            };
            if rates.is_empty() {
                return Err(FieldError::new("rates", "it gives no rate"));
            }
            let goods: Vec<Id> = rates.iter().map(|rate| rate.good.clone()).collect();
            check_unique(&goods, "rates")?;
            for (at, rate) in rates.iter().enumerate() {
                let field = format!("rates[{at}]");
                if !capital.goods.iter().any(|good| good.good == rate.good) {
                    return Err(FieldError::new(
                        format!("{field}.good"),
                        format!("`{}` is not supplied as the tenure's capital", rate.good),
                    ));
                }
                positive(&rate.amount, &format!("{field}.amount"))?;
            }
            Ok(())
        }
        DueAmount::Dwelling { rates } => {
            check_objects(
                tenure,
                |object| object == ObjectKind::Dwelling,
                "holds no dwellings",
            )?;
            check_dwelling_rates(rates, sections)
        }
        DueAmount::Assessment { rate: assessed } => {
            sections
                .holdings
                .check_assesses_holdings("", "a holding has no assessment to charge a rate on")?;
            rate(assessed, "rate")?;
            let assessment = sections.holdings.assessment.as_ref();
            let unit = |terms: &ObligationTerms| match (
                assessment.map(|assessment| &assessment.denomination),
                &terms.denomination,
            ) {
                (Some(AssessmentDenomination::Money {}), Denomination::Money {}) => true,
                (
                    Some(AssessmentDenomination::Good { good }),
                    Denomination::Good { good: owed },
                ) => good == owed,
                _ => false,
            };
            if unit(&levy.terms) && due.land_terms.iter().all(|land| unit(&land.terms)) {
                Ok(())
            } else {
                Err(FieldError::new(
                    "",
                    "a rate on the assessment is in the assessment's unit, and the terms are not",
                ))
            }
        }
        DueAmount::Harvest { shares, after } => check_harvest(levy, due, shares, after, sections),
        DueAmount::Receipts { share: part } => {
            share(part, 1000, "a share", "share")?;
            if levy.terms.denomination == (Denomination::Money {}) {
                Ok(())
            } else {
                Err(FieldError::new(
                    "",
                    "net receipts are money, and the terms are not in money",
                ))
            }
        }
        DueAmount::Due {
            due: other,
            rate: of,
        } => {
            if *other == levy.id {
                return Err(FieldError::new("due", "a due is not a rate on itself"));
            }
            let found = sections
                .levies
                .get(other.as_str())
                .ok_or_else(|| FieldError::new("due", format!("there is no levy `{other}`")))?;
            let Some(found_due) = found.due() else {
                return Err(FieldError::new(
                    "due",
                    format!("`{other}` is not a due, a levy on a holding"),
                ));
            };
            if let (Some(tenure), Some(other_tenure)) = (&due.tenure, &found_due.tenure)
                && tenure != other_tenure
            {
                return Err(FieldError::new(
                    "due",
                    format!("`{other}` is charged on holdings of another tenure"),
                ));
            }
            rate(of, "rate")?;
            let unit = &levy.terms.denomination;
            if found.terms.denomination == *unit
                && found_due
                    .land_terms
                    .iter()
                    .all(|land| land.terms.denomination == *unit)
            {
                Ok(())
            } else {
                Err(FieldError::new(
                    "",
                    format!(
                        "a rate on another due is in that due's unit, and `{other}` is not owed \
                         in the terms' denomination"
                    ),
                ))
            }
        }
    }
}

/// Checks the rates of a rent by dwelling, tried in order.
fn check_dwelling_rates(rates: &[DwellingDue], sections: &Sections<'_>) -> Result<(), FieldError> {
    if rates.is_empty() {
        return Err(FieldError::new("rates", "it gives no rate"));
    }
    let unconditional = |rate: &DwellingDue| {
        rate.building_type.is_none() && rate.share.is_none() && rate.settlement_kinds.is_empty()
    };
    for (at, rate) in rates.iter().enumerate() {
        let field = format!("rates[{at}]");
        let within = |error: FieldError| error.within(&field);
        if let Some(share) = &rate.share
            && sections
                .society
                .dwelling_shares
                .get(share.as_str())
                .is_none()
        {
            return Err(within(FieldError::new(
                "share",
                format!("there is no dwelling share `{share}`"),
            )));
        }
        check_unique(&rate.settlement_kinds, "settlement_kinds").map_err(within)?;
        positive(&rate.amount, "amount").map_err(within)?;
        let last = at + 1 == rates.len();
        if last && !unconditional(rate) {
            return Err(within(FieldError::new(
                "",
                "the last rate has a condition, so some dwelling may have no rent",
            )));
        }
        if !last && unconditional(rate) {
            return Err(within(FieldError::new(
                "",
                "only the last rate has no condition, since the rates after it never apply",
            )));
        }
        check_uncovered(rates, at, "rates", "rate", |earlier, later| {
            covers_one(earlier.building_type.as_ref(), later.building_type.as_ref())
                && covers_one(earlier.share.as_ref(), later.share.as_ref())
                && covers(&earlier.settlement_kinds, &later.settlement_kinds)
        })
        .map_err(within)?;
    }
    Ok(())
}

/// Checks the shares of a harvest that a due takes, and the dues taken before it.
fn check_harvest(
    levy: &Levy,
    due: &LevyDue,
    shares: &[HarvestShare],
    after: &[Id],
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if shares.is_empty() {
        return Err(FieldError::new("shares", "it gives no share"));
    }
    for (at, part) in shares.iter().enumerate() {
        let field = format!("shares[{at}]");
        let (land, outputs) = match (&part.crop, &part.herd) {
            (Some(crop), None) => {
                let crop = sections.production.crop(crop, &format!("{field}.crop"))?;
                (&crop.land_kind, &crop.outputs)
            }
            (None, Some(herd)) => {
                let herd = sections
                    .production
                    .herds
                    .get(herd.as_str())
                    .ok_or_else(|| {
                        FieldError::new(
                            format!("{field}.herd"),
                            format!("there is no herd `{herd}`"),
                        )
                    })?;
                (&herd.land_kind, &herd.outputs)
            }
            _ => {
                return Err(FieldError::new(
                    field,
                    "a share is of a crop or of a herd, exactly one",
                ));
            }
        };
        if shares[..at]
            .iter()
            .any(|earlier| earlier.crop == part.crop && earlier.herd == part.herd)
        {
            return Err(FieldError::new(
                field,
                "an earlier share is of the same harvest",
            ));
        }
        let Denomination::Good { good } = &terms_for(levy, due, land).denomination else {
            return Err(FieldError::new(
                field,
                "a share of the harvest is taken in the good harvested, and the terms for its \
                 land are not in a good",
            ));
        };
        if !outputs.iter().any(|output| output.good == *good) {
            return Err(FieldError::new(
                field,
                format!(
                    "the harvest does not yield `{good}`, the good the terms for its land are in"
                ),
            ));
        }
        share(&part.share, 1000, "a share", &format!("{field}.share"))?;
    }
    check_unique(after, "after")?;
    for (at, other) in after.iter().enumerate() {
        let field = format!("after[{at}]");
        let taken = sections
            .levies
            .get(other.as_str())
            .ok_or_else(|| FieldError::new(&field, format!("there is no levy `{other}`")))?;
        let harvest = taken
            .due()
            .is_some_and(|due| matches!(due.amount, DueAmount::Harvest { .. }));
        if !harvest {
            return Err(FieldError::new(
                field,
                format!("`{other}` is not a due that takes a share of the harvest"),
            ));
        }
    }
    Ok(())
}

/// The dues that a due's amount reads, or that are taken at the field before it, which may not
/// lead back to it.
fn reads(levy: &Levy) -> Vec<&Id> {
    match levy.due().map(|due| &due.amount) {
        Some(DueAmount::Due { due, .. }) => vec![due],
        Some(DueAmount::Harvest { after, .. }) => after.iter().collect(),
        _ => Vec::new(),
    }
}

/// Checks that no due leads back to itself through the dues its amount reads or that are taken
/// before it at the field.
pub(super) fn check_loops(levies: &Declarations<Levy>) -> Result<(), FieldError> {
    for levy in levies {
        let mut stack: Vec<&Id> = reads(levy);
        let mut seen: Vec<&Id> = Vec::new();
        while let Some(next) = stack.pop() {
            if *next == levy.id {
                return Err(FieldError::new(
                    format!("levies[{}].base.amount", levy.id),
                    "the due leads back to itself through the dues it reads or is taken after",
                ));
            }
            if seen.contains(&next) {
                continue;
            }
            seen.push(next);
            if let Some(found) = levies.get(next.as_str()) {
                stack.extend(reads(found));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
