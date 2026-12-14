//! Labour obligations (mechanism M33): hours of labour owed by a person, a household or a
//! community to an actor, an office or another household without a contract of hire.
//! `docs/specs/ruleset.md` specifies the encoding.
//!
//! An obligation says what it arises from, on what base it is owed, to whom, for what use and
//! how much. Its rows are in days of a labour group, on obligation terms (M7) whose settlement
//! and parts commute the days into money or a good at a day rate.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::WorkSection;
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::goods::{GoodsSection, at_least_one, is_false};
use crate::ruleset::markets::{Carrier, MarketsSection};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::obligation::{Denomination, ObligationTerms, TermsContext};
use crate::ruleset::society::SocietySection;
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
    /// How much is owed for each unit of the base.
    pub amount: Switched<LabourAmount>,
    /// The terms of its rows (M7), in days of a labour group, which say in what else the days
    /// may be settled and who chooses.
    pub terms: ObligationTerms,
    /// Whether the debtor may hire a substitute to serve in its place; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub substitute: bool,
    /// Whether the creditor spends what is paid in place of the days on hire for the same use;
    /// false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub proceeds_hire: bool,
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
        obligation
            .amount
            .check(context.switches, check_amount)
            .map_err(|error| error.within("amount"))?;
        let terms = &obligation.terms;
        if !matches!(terms.denomination, Denomination::Labour { .. }) {
            return Err(FieldError::new(
                "terms.denomination",
                format!(
                    "a labour obligation is owed in days of labour, not in {}",
                    terms.denomination
                ),
            ));
        }
        terms
            .check(context)
            .map_err(|error| error.within("terms"))?;
        for (field, group) in terms.labour_groups() {
            self.labour_group(group, &field)
                .map_err(|error| error.within("terms"))?;
        }
        if obligation.proceeds_hire && !terms.pays_besides_labour() {
            return Err(FieldError::new(
                "proceeds_hire",
                "nothing is paid in place of the days, so there are no proceeds to spend on hire",
            ));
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
    /// consignments, each of which is used for the carriage of consignments.
    pub(super) fn resolve_consignments(&self, markets: &MarketsSection) -> Result<(), FieldError> {
        for consignment in &markets.consignments {
            if let Carrier::Owed { obligation } = &consignment.carrier {
                let field = format!("consignments[{}].carrier.obligation", consignment.id);
                let owed = self.labour_obligation(obligation, &field)?;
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
    /// apart owes its master days, each of which is owed to a household, and those that
    /// transitions create, each of which arises from a transition.
    pub(super) fn resolve_society_obligations(
        &self,
        society: &SocietySection,
    ) -> Result<(), FieldError> {
        for bond in &society.bonds {
            if let Some(labour) = bond.apart.as_ref().and_then(|apart| apart.labour.as_ref()) {
                let field = format!("bonds[{}].apart.labour", bond.id);
                let owed = self.labour_obligation(labour, &field)?;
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
        LabourBase::Capital { good } => {
            let declared = context.goods.good(good, "good")?;
            if declared.is_flow() {
                return Err(FieldError::new(
                    "good",
                    format!(
                        "`{good}` is a flow good, which is never stocked, so no one has a head of \
                         it"
                    ),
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
