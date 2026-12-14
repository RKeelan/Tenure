//! Labour obligations (mechanism M33): hours of labour owed by a person, a household or a
//! community to an actor, an office or another household without a contract of hire.
//! `docs/specs/ruleset.md` specifies the encoding.
//!
//! An obligation says what it arises from, on what base it is owed, to whom, for what use and
//! how much, with what capital, when it is called, who is exempt, what those who serve are
//! given, and what follows a default. Its rows are in days of a labour group, on obligation
//! terms (M7) whose settlement and parts commute the days into money or a good at a day rate.
//! A duty of keep is owed in place of hours, and creates no rows of days.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::WorkSection;
use crate::document::Id;
use crate::fixed::Money;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::{GoodsSection, at_least_one, is_false};
use crate::ruleset::markets::{Carrier, MarketsSection};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::money::positive_money;
use crate::ruleset::number::Number;
use crate::ruleset::obligation::{Denomination, ObligationTerms, TermsContext};
use crate::ruleset::society::{AgeBounds, Sex, SocietySection, check_bounds};
use crate::ruleset::switch::{SwitchCondition, Switched, at_most, check_when};

/// A labour obligation (M33).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LabourObligation {
    /// The obligation's identifier.
    pub id: Id,
    /// The condition on a switch under which it creates rows. Absent, it always does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// What it arises from: a standing rule or an event.
    pub source: LabourSource,
    /// The units on which it is owed.
    pub base: LabourBase,
    /// To whom it is owed.
    pub creditor: Creditor,
    /// What the creditor uses the days for.
    #[serde(rename = "use")]
    pub use_: LabourUse,
    /// How much is owed for each unit of the base. Every obligation of hours has it, and a duty
    /// of keep does not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<Switched<LabourAmount>>,
    /// The capital goods that serve with the persons, each good once. Absent, persons serve
    /// alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub with: Vec<CapitalGood>,
    /// A duty of keep in place of hours: an animal of the creditor's placed with the household.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep: Option<KeepDuty>,
    /// When the days may be called. Absent, on any day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calls: Option<Calls>,
    /// The exemptions and reduced rates, no two of whom they apply to the same.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exemptions: Vec<Exemption>,
    /// The terms of its rows (M7), in days of a labour group, which say in what else the days
    /// may be settled and who chooses. Every obligation of hours has them, and a duty of keep
    /// does not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms: Option<ObligationTerms>,
    /// Whether the debtor may hire a substitute to serve in its place; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub substitute: bool,
    /// Whether the creditor spends what is paid in place of the days on hire for the same use;
    /// false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub proceeds_hire: bool,
    /// What the creditor gives those who serve. Absent, nothing: they serve at their own keep.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub during: Option<DuringService>,
    /// What follows when days are not served. Absent, they are carried as arrears.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<Defaulting>,
}

/// A capital good that serves with each person who serves, such as a cart and its team.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CapitalGood {
    /// The good, which is counted in items.
    pub good: Id,
    /// The heads of it with each person, at least 1.
    pub number: Number<u32>,
}

/// A duty of keep: an animal of the creditor's placed with the household, which feeds it from
/// its own stock and makes good its death.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KeepDuty {
    /// The animal, a good counted in items.
    pub good: Id,
    /// The heads placed with each unit of the base, at least 1.
    pub heads: Number<u32>,
    /// The dues (M42) from which the household is relieved in return, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relief: Vec<Id>,
}

/// When the days of a labour obligation may be called: every condition given, at least one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Calls {
    /// The mark (M1) whose days are the season in which they may be called.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<Id>,
    /// The marks on whose days they may not be called, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_on: Vec<Id>,
    /// Whether they are called on the dates of the use's own task, such as a crop task on a
    /// demesne, in place of a season; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub task_dates: bool,
}

/// An exemption from a labour obligation, or a reduced rate of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Exemption {
    /// Whom it applies to.
    pub by: Exempted,
    /// The share of the amount they still owe, in thousandths, from 1 to 999. Absent, they owe
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<Number<u32>>,
}

/// Whom an exemption applies to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Exempted {
    /// The holders of a status (M25).
    Status {
        /// The status.
        status: Id,
    },
    /// The households of a class (M27).
    Class {
        /// The class.
        class: Id,
    },
    /// Persons whose age is within bounds.
    Age {
        /// The bounds, in years.
        age: AgeBounds,
    },
    /// Persons of a sex.
    Sex {
        /// The sex.
        sex: Sex,
    },
    /// Households whose members of the obligation's labour group number within bounds, such as
    /// a widow's household with no man in it.
    Household {
        /// The bounds on the number of members.
        members: AgeBounds,
    },
    /// The holders of an office (M36).
    Office {
        /// The office.
        office: Id,
    },
    /// Those who owe the same service to another creditor.
    OwedElsewhere {},
}

/// What the creditor gives those who serve.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DuringService {
    /// A ration for each day served, from the creditor's stock, eaten that day.
    Ration {
        /// The goods of the ration, at least one, each good once.
        goods: Vec<RationGood>,
    },
    /// A fare in money for each day served, paid to the worker's household, below the reference
    /// day wage of the labour group whose days are owed.
    Fare {
        /// The fare a day, in base units of the money of account, at least 1.
        per_day: Number<Money>,
    },
    /// For carriage, the official tariff of a carriage mode (M21), paid to the carrier's
    /// household.
    OfficialRate {
        /// The carriage mode.
        mode: Id,
    },
}

/// A good of a ration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RationGood {
    /// The good, which is not a flow good.
    pub good: Id,
    /// The quantity a day served, at least 1, in thousandths of its SI unit or in items.
    pub quantity: Number<u32>,
}

/// What follows when the days of a labour obligation are not served.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Defaulting {
    /// They are carried as arrears.
    Arrears {},
    /// They are fined, by a levy (M42).
    Fine {
        /// The levy.
        levy: Id,
    },
    /// The holding on which it is owed is forfeit (M38).
    Forfeit {},
}

impl Declared for LabourObligation {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// What a labour obligation arises from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LabourSource {
    /// A standing rule on a status: the holders of the statuses that give a key (M25).
    Status {
        /// The key.
        key: Id,
    },
    /// A standing rule on residence in the jurisdiction of an actor of a kind (M35).
    Residence {
        /// The kind of actor.
        actor_kind: Id,
    },
    /// A standing rule on membership of a body of a kind of actor (M35).
    Body {
        /// The kind of actor of the body.
        actor_kind: Id,
    },
    /// A standing rule on a holding under a tenure (M38), with which it passes.
    Holding {
        /// The tenure.
        tenure: Id,
    },
    /// A status transition (M25) that names the obligation.
    Transition {},
    /// A loan of a kind (M48) to be repaid in work.
    Loan {
        /// The kind of loan.
        loan: Id,
    },
    /// A grant by an actor of a kind (M35).
    Grant {
        /// The kind of actor that grants it.
        actor: Id,
    },
}

/// The units on which a labour obligation is owed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LabourBase {
    /// Each person of the labour group whose days are owed.
    Person {},
    /// Each household.
    Household {},
    /// Each holding, or each unit of a measure of it.
    Holding {
        /// The measure. Absent, each holding is one unit.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<Measure>,
        /// The size of one unit of the measure, at least 1: square metres of area, units of the
        /// assessment (M39), or metres of frontage. Given if and only if the measure is.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        unit: Option<Number<u32>>,
    },
    /// Each head of a capital good, such as a yoke of oxen, a horse or a boat.
    Capital {
        /// The good, which is counted in items.
        good: Id,
    },
    /// Each member of the body whose membership is the source.
    Member {},
    /// A community, which owes a total and allots it among its households.
    Community {
        /// How the total is allotted.
        allot: Allotment,
    },
}

/// A measure of a holding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Measure {
    /// Its area.
    Area,
    /// Its assessment (M39).
    Assessment,
    /// Its frontage.
    Frontage,
}

/// How a community allots what it owes among its households.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Allotment {
    /// By rotation, each household in turn.
    Rotation,
    /// By the number of its adult men.
    AdultMen,
    /// By its assessment (M39).
    Assessment,
    /// By its frontage.
    Frontage,
    /// By its band of assessment (M39).
    Band,
}

/// To whom a labour obligation is owed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Creditor {
    /// An actor of a kind (M35).
    Actor {
        /// The kind of actor.
        actor_kind: Id,
    },
    /// The holder of an office (M36).
    Office {
        /// The office.
        office: Id,
    },
    /// A household that the source gives, such as a lord, a former master or a lender.
    Household {},
}

/// What the creditor uses the days of a labour obligation for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LabourUse {
    /// The creditor's establishments of a kind (M30), whose posts are filled from owed labour.
    Establishment {
        /// The kind of establishment.
        establishment_kind: Id,
    },
    /// The creditor's holdings worked in hand, such as a demesne or designated fields.
    Holding {},
    /// A work of a kind (M55), or its upkeep.
    Work {
        /// The kind of work.
        work: Id,
        /// Whether the days go to its upkeep rather than to building it; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        upkeep: bool,
    },
    /// A post that is a duty, such as a watch, a fire brigade or an unpaid office (M36).
    Office {
        /// The office.
        office: Id,
    },
    /// Carriage on legs of a kind (M22), as the relay duty of villages on a road.
    Leg {
        /// The kind of leg.
        leg_kind: Id,
    },
    /// Carriage for the consignments (M24) that name the obligation as their carrier.
    Consignment {},
    /// Armed service in a campaign (M59).
    ArmedService {},
}

/// How much of a labour obligation is owed for each unit of its base.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LabourAmount {
    /// A number of days a year.
    Yearly {
        /// The days, in thousandths of a day, at least 1.
        days: Number<u32>,
    },
    /// A turn of so many days every so many days.
    Turn {
        /// The days of a turn, at least 1.
        days: Number<u32>,
        /// The days from the start of one turn to the start of the next, at least the days of a
        /// turn.
        every: Number<u32>,
    },
    /// What the use's task needs, divided over the base.
    Task {},
    /// What the creditor calls as it needs, up to a cap.
    Need {
        /// The most days a year, in thousandths of a day, at least 1.
        cap: Number<u32>,
    },
    /// An extraordinary call, with a yearly chance.
    Extraordinary {
        /// The chance of a call in a year, in thousandths, from 1 to 1000.
        chance: Number<u32>,
        /// The days a call lasts, in thousandths of a day, at least 1.
        days: Number<u32>,
    },
}

impl WorkSection {
    /// The declared labour obligation `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No labour obligation is declared with the identifier `id`.
    pub fn labour_obligation(&self, id: &Id, field: &str) -> Result<&LabourObligation, FieldError> {
        self.labour_obligations
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no labour obligation `{id}`")))
    }

    /// Checks the labour obligation `obligation`, after the kinds of establishment.
    pub(super) fn check_labour_obligation(
        &self,
        obligation: &LabourObligation,
        context: &TermsContext<'_>,
        society: &SocietySection,
    ) -> Result<(), FieldError> {
        check_when(obligation.when.as_ref(), context.switches)?;
        if let LabourSource::Status { key } = &obligation.source
            && !society
                .statuses
                .iter()
                .any(|status| status.keys.get(key.as_str()).is_some())
        {
            return Err(FieldError::new(
                "source.key",
                format!("no status gives the key `{key}`"),
            ));
        }
        if obligation.source == (LabourSource::Transition {})
            && !society
                .transitions
                .iter()
                .any(|transition| transition.labour.as_ref() == Some(&obligation.id))
        {
            return Err(FieldError::new(
                "source",
                "the obligation arises from a transition, and no transition names it as its \
                 `labour`",
            ));
        }
        check_base(obligation, context).map_err(|error| error.within("base"))?;
        if let LabourUse::Establishment { establishment_kind } = &obligation.use_ {
            self.establishment_kind(establishment_kind, "use.establishment_kind")?;
        }
        match &obligation.keep {
            Some(keep) => check_keep(obligation, keep, context)?,
            None => self.check_hours(obligation, context)?,
        }
        for (at, exemption) in obligation.exemptions.iter().enumerate() {
            let keep = obligation.keep.is_some();
            check_exemption(exemption, &obligation.exemptions[..at], keep, society)
                .map_err(|error| error.within(&format!("exemptions[{at}]")))?;
        }
        if obligation.default == Some(Defaulting::Forfeit {})
            && !matches!(obligation.source, LabourSource::Holding { .. })
        {
            return Err(FieldError::new(
                "default",
                "only a holding can be forfeit, and the obligation does not arise from one",
            ));
        }
        Ok(())
    }

    /// Checks what an obligation of hours gives: its amount, the capital that serves with the
    /// persons, when it is called, its terms, the spending of its proceeds, and what those who
    /// serve are given.
    fn check_hours(
        &self,
        obligation: &LabourObligation,
        context: &TermsContext<'_>,
    ) -> Result<(), FieldError> {
        let Some(amount) = &obligation.amount else {
            return Err(FieldError::new(
                "amount",
                "the obligation owes hours, so it gives how many",
            ));
        };
        amount
            .check(context.switches, check_amount)
            .map_err(|error| error.within("amount"))?;
        for (at, capital) in obligation.with.iter().enumerate() {
            let within = |error: FieldError| error.within(&format!("with[{at}]"));
            counted_good(&capital.good, context).map_err(within)?;
            if obligation.with[..at]
                .iter()
                .any(|earlier| earlier.good == capital.good)
            {
                return Err(within(FieldError::new(
                    "good",
                    format!("`{}` is given twice", capital.good),
                )));
            }
            at_least_one(&capital.number, "a number of heads")
                .map_err(|error| within(error.within("number")))?;
        }
        if let Some(calls) = &obligation.calls {
            check_calls(calls, amount, context).map_err(|error| error.within("calls"))?;
        }
        let Some(terms) = &obligation.terms else {
            return Err(FieldError::new(
                "terms",
                "the obligation owes days of labour, so it gives the terms of its rows",
            ));
        };
        let Denomination::Labour { group } = &terms.denomination else {
            return Err(FieldError::new(
                "terms.denomination",
                format!(
                    "a labour obligation is owed in days of labour, not in {}",
                    terms.denomination
                ),
            ));
        };
        terms
            .check(context)
            .map_err(|error| error.within("terms"))?;
        for (field, named) in terms.labour_groups() {
            self.labour_group(named, &field)
                .map_err(|error| error.within("terms"))?;
        }
        if obligation.proceeds_hire && !terms.pays_besides_labour() {
            return Err(FieldError::new(
                "proceeds_hire",
                "nothing is paid in place of the days, so there are no proceeds to spend on hire",
            ));
        }
        if let Some(during) = &obligation.during {
            let wage = self
                .labour_group(group, "terms.denomination.group")?
                .day_wage
                .get();
            check_during(during, &obligation.use_, group, wage, context)
                .map_err(|error| error.within("during"))?;
        }
        Ok(())
    }

    /// Resolves the labour obligations that go with the privileges of restrictions in
    /// `goods.json`.
    ///
    /// # Errors
    ///
    /// The first that is not declared, with its path from the top of `goods.json`.
    pub fn resolve_goods(&self, goods: &GoodsSection) -> Result<(), FieldError> {
        for restriction in &goods.restrictions {
            if let Some(duty) = &restriction.duty {
                self.labour_obligation(duty, &format!("restrictions[{}].duty", restriction.id))?;
            }
        }
        Ok(())
    }

    /// Resolves the labour obligations that `markets.json` names: those that carry
    /// consignments, each of which owes days and is used for the carriage of
    /// consignments.
    pub(super) fn resolve_consignments(&self, markets: &MarketsSection) -> Result<(), FieldError> {
        for consignment in &markets.consignments {
            if let Carrier::Owed { obligation } = &consignment.carrier {
                let field = format!("consignments[{}].carrier.obligation", consignment.id);
                let owed = self.labour_obligation(obligation, &field)?;
                owes_days(owed, &field)?;
                if owed.use_ != (LabourUse::Consignment {}) {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "the labour obligation `{obligation}` is not used for the carriage of \
                             consignments"
                        ),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Resolves the labour obligations that `society.json` names: those by which a household
    /// apart owes its master days, each of which owes days and is owed to a household, and
    /// those that transitions create, each of which arises from a transition.
    pub(super) fn resolve_society_obligations(
        &self,
        society: &SocietySection,
    ) -> Result<(), FieldError> {
        for bond in &society.bonds {
            if let Some(labour) = bond.apart.as_ref().and_then(|apart| apart.labour.as_ref()) {
                let field = format!("bonds[{}].apart.labour", bond.id);
                let owed = self.labour_obligation(labour, &field)?;
                owes_days(owed, &field)?;
                if owed.creditor != (Creditor::Household {}) {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "a household apart owes its master days, and the labour obligation \
                             `{labour}` is not owed to a household"
                        ),
                    ));
                }
            }
        }
        for transition in &society.transitions {
            if let Some(labour) = &transition.labour {
                let field = format!("transitions[{}].labour", transition.id);
                let owed = self.labour_obligation(labour, &field)?;
                if owed.source != (LabourSource::Transition {}) {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "the labour obligation `{labour}` does not arise from a transition"
                        ),
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Checks that `obligation`, named in `field` where days are needed, owes days rather than a
/// duty of keep.
fn owes_days(obligation: &LabourObligation, field: &str) -> Result<(), FieldError> {
    if obligation.keep.is_some() {
        return Err(FieldError::new(
            field,
            format!(
                "the labour obligation `{}` is a duty of keep, which owes no days",
                obligation.id
            ),
        ));
    }
    Ok(())
}

/// Checks that `good` is a declared good counted in items and not a flow good, as a head of
/// capital or an animal is, in the field `good`.
pub(super) fn counted_good(good: &Id, context: &TermsContext<'_>) -> Result<(), FieldError> {
    let declared = context.goods.good(good, "good")?;
    if declared.is_flow() {
        return Err(FieldError::new(
            "good",
            format!("`{good}` is a flow good, which is never stocked, so no one has a head of it"),
        ));
    }
    if !declared.unit.is_counted() {
        return Err(FieldError::new(
            "good",
            format!("a head of capital is counted, and `{good}` is not counted in items"),
        ));
    }
    Ok(())
}

/// Checks a duty of keep, which is owed in place of hours.
fn check_keep(
    obligation: &LabourObligation,
    keep: &KeepDuty,
    context: &TermsContext<'_>,
) -> Result<(), FieldError> {
    let hours = [
        (obligation.amount.is_some(), "amount", "an amount of days"),
        (!obligation.with.is_empty(), "with", "capital that serves"),
        (obligation.calls.is_some(), "calls", "days to call"),
        (obligation.terms.is_some(), "terms", "rows of days"),
        (obligation.substitute, "substitute", "substitute"),
        (
            obligation.proceeds_hire,
            "proceeds_hire",
            "proceeds to spend on hire",
        ),
        (obligation.during.is_some(), "during", "ration or fare"),
    ];
    if let Some((_, field, what)) = hours.iter().find(|(given, _, _)| *given) {
        return Err(FieldError::new(
            *field,
            format!("the obligation is a duty of keep in place of hours, so it has no {what}"),
        ));
    }
    counted_good(&keep.good, context).map_err(|error| error.within("keep"))?;
    at_least_one(&keep.heads, "a number of heads").map_err(|error| error.within("keep.heads"))?;
    check_unique(&keep.relief, "keep.relief")
}

/// Checks when the days of an obligation whose amount is `amount` are called.
fn check_calls(
    calls: &Calls,
    amount: &Switched<LabourAmount>,
    context: &TermsContext<'_>,
) -> Result<(), FieldError> {
    if *calls == Calls::default() {
        return Err(FieldError::new("", "it gives no condition on the days"));
    }
    let mark = |id: &Id, field: &str| {
        if context.calendar.marks.get(id.as_str()).is_none() {
            return Err(FieldError::new(field, format!("there is no mark `{id}`")));
        }
        Ok(())
    };
    if let Some(season) = &calls.season {
        if calls.task_dates {
            return Err(FieldError::new(
                "task_dates",
                "the days are called on the task's own dates in place of a season, and a season \
                 is given",
            ));
        }
        mark(season, "season")?;
    }
    check_unique(&calls.not_on, "not_on")?;
    for (at, id) in calls.not_on.iter().enumerate() {
        mark(id, &format!("not_on[{at}]"))?;
    }
    let all_tasks = match amount {
        Switched::Fixed(amount) => *amount == LabourAmount::Task {},
        Switched::BySwitch(by) => by
            .values
            .values()
            .chain(&by.default)
            .all(|amount| *amount == LabourAmount::Task {}),
    };
    if calls.task_dates && !all_tasks {
        return Err(FieldError::new(
            "task_dates",
            "only what a task needs is called on the task's own dates, and the amount is not \
             what a task needs under every value of its switch",
        ));
    }
    Ok(())
}

/// Whether two exemptions apply to some of the same persons: those of the same kind that name
/// the same status, class, sex or office, or whose bounds overlap.
fn overlaps(one: &Exempted, other: &Exempted) -> bool {
    let range = |bounds: &AgeBounds| {
        let (at_least, below) = bounds.values();
        (at_least.unwrap_or(0), below.unwrap_or(u32::MAX))
    };
    let ranges_meet = |one: &AgeBounds, other: &AgeBounds| {
        let ((low, high), (other_low, other_high)) = (range(one), range(other));
        low.max(other_low) < high.min(other_high)
    };
    match (one, other) {
        (Exempted::Age { age }, Exempted::Age { age: other }) => ranges_meet(age, other),
        (Exempted::Household { members }, Exempted::Household { members: other }) => {
            ranges_meet(members, other)
        }
        _ => one == other,
    }
}

/// Checks an exemption against those before it, on a duty of keep where `keep` is true.
fn check_exemption(
    exemption: &Exemption,
    earlier: &[Exemption],
    keep: bool,
    society: &SocietySection,
) -> Result<(), FieldError> {
    if keep && matches!(exemption.by, Exempted::Household { .. }) {
        return Err(FieldError::new(
            "by",
            "a duty of keep owes no days of a labour group, so there are no members of one to \
             count",
        ));
    }
    if keep && exemption.rate.is_some() {
        return Err(FieldError::new(
            "rate",
            "a duty of keep owes no amount of days, so there is no rate to reduce",
        ));
    }
    let bounds = |bounds: &AgeBounds, field: &str| {
        let (at_least, below) = bounds.values();
        check_bounds(at_least.map(i64::from), below.map(i64::from))
            .map_err(|error| error.within(field))
    };
    match &exemption.by {
        Exempted::Status { status } => {
            society.status(status, "by.status")?;
        }
        Exempted::Class { class } => {
            society.class(class, "by.class")?;
        }
        Exempted::Age { age } => bounds(age, "by.age")?,
        Exempted::Household { members } => bounds(members, "by.members")?,
        Exempted::Sex { .. } | Exempted::Office { .. } | Exempted::OwedElsewhere {} => {}
    }
    if earlier
        .iter()
        .any(|other| overlaps(&other.by, &exemption.by))
    {
        return Err(FieldError::new(
            "by",
            "an earlier exemption applies to some of the same persons",
        ));
    }
    if let Some(rate) = &exemption.rate {
        let within = |error: FieldError| error.within("rate");
        at_least_one(rate, "a reduced rate").map_err(within)?;
        at_most(rate, 999, "a reduced rate").map_err(within)?;
    }
    Ok(())
}

/// Checks what those who serve an obligation used for `use_` are given, the days owed being of
/// the labour group `group`, whose reference day wage is `wage`.
fn check_during(
    during: &DuringService,
    use_: &LabourUse,
    group: &Id,
    wage: Money,
    context: &TermsContext<'_>,
) -> Result<(), FieldError> {
    match during {
        DuringService::Ration { goods } => check_ration(goods, context),
        DuringService::Fare { per_day } => {
            positive_money(per_day, "a fare").map_err(|error| error.within("per_day"))?;
            if per_day.get() >= wage {
                return Err(FieldError::new(
                    "per_day",
                    format!(
                        "a fare is below the wage, and the reference day wage of `{group}` is {}",
                        wage.0
                    ),
                ));
            }
            Ok(())
        }
        DuringService::OfficialRate { .. } => {
            if matches!(use_, LabourUse::Leg { .. } | LabourUse::Consignment {}) {
                Ok(())
            } else {
                Err(FieldError::new(
                    "",
                    "an official rate is paid for carriage, and the obligation is not used for \
                     carriage",
                ))
            }
        }
    }
}

/// Checks the goods of a ration: at least one, each declared, not a flow good and given once,
/// with a quantity of at least 1.
pub(super) fn check_ration(
    goods: &[RationGood],
    context: &TermsContext<'_>,
) -> Result<(), FieldError> {
    if goods.is_empty() {
        return Err(FieldError::new("goods", "the ration has no good"));
    }
    for (at, part) in goods.iter().enumerate() {
        let field = format!("goods[{at}]");
        let declared = context.goods.good(&part.good, &format!("{field}.good"))?;
        if declared.is_flow() {
            return Err(FieldError::new(
                format!("{field}.good"),
                format!(
                    "`{}` is a flow good, which is never stocked, so there is none to give",
                    part.good
                ),
            ));
        }
        if goods[..at].iter().any(|earlier| earlier.good == part.good) {
            return Err(FieldError::new(
                format!("{field}.good"),
                format!("`{}` is given twice", part.good),
            ));
        }
        at_least_one(&part.quantity, "a quantity")
            .map_err(|error| error.within(&format!("{field}.quantity")))?;
    }
    Ok(())
}

/// Checks the base of a labour obligation.
fn check_base(obligation: &LabourObligation, context: &TermsContext<'_>) -> Result<(), FieldError> {
    match &obligation.base {
        LabourBase::Holding { by, unit } => match (by, unit) {
            (Some(_), Some(unit)) => {
                at_least_one(unit, "a unit of a measure").map_err(|error| error.within("unit"))
            }
            (Some(_), None) => Err(FieldError::new(
                "unit",
                "a holding measured by its area, assessment or frontage gives the size of a unit",
            )),
            (None, Some(_)) => Err(FieldError::new(
                "unit",
                "each holding is one unit, so there is no unit of a measure",
            )),
            (None, None) => Ok(()),
        },
        LabourBase::Capital { good } => counted_good(good, context),
        LabourBase::Member {} => {
            if matches!(obligation.source, LabourSource::Body { .. }) {
                Ok(())
            } else {
                Err(FieldError::new(
                    "",
                    "each member of a body owes it, so it arises from membership of a body",
                ))
            }
        }
        LabourBase::Person {} | LabourBase::Household {} | LabourBase::Community { .. } => Ok(()),
    }
}

/// Checks an amount of a labour obligation.
fn check_amount(amount: &LabourAmount) -> Result<(), FieldError> {
    match amount {
        LabourAmount::Yearly { days } => {
            at_least_one(days, "a number of days").map_err(|error| error.within("days"))
        }
        LabourAmount::Turn { days, every } => {
            at_least_one(days, "a turn").map_err(|error| error.within("days"))?;
            if every.get() < days.get() {
                return Err(FieldError::new(
                    "every",
                    "a turn starts no sooner than the last one ends, so `every` is at least the \
                     days of a turn",
                ));
            }
            Ok(())
        }
        LabourAmount::Task {} => Ok(()),
        LabourAmount::Need { cap } => {
            at_least_one(cap, "a cap").map_err(|error| error.within("cap"))
        }
        LabourAmount::Extraordinary { chance, days } => {
            let within = |error: FieldError| error.within("chance");
            at_least_one(chance, "a chance").map_err(within)?;
            at_most(chance, 1000, "a chance in thousandths").map_err(within)?;
            at_least_one(days, "a number of days").map_err(|error| error.within("days"))
        }
    }
}

#[cfg(test)]
mod tests;
