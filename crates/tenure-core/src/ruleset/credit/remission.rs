//! Acts of remission (M51): what an actor's act strikes out in its jurisdiction, and what it undoes
//! of what default has done.

use std::mem::discriminant;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::loan::RemissionClass;
use super::{CreditSection, Sections};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::at_least_one;
use crate::ruleset::levies::{Levy, LevyBase, Remission};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::society::{Entry, SocietySection};
use crate::ruleset::switch::SwitchCondition;

/// An act of remission (M51): an act of a kind of actor that strikes out stated kinds of
/// obligation in its jurisdiction and may undo what default has done.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemissionAct {
    /// The act's identifier.
    pub id: Id,
    /// The kind of actor (M35) that proclaims it, in the jurisdiction of each actor of the kind.
    pub actor_kind: Id,
    /// What prompts it, at least one, each kind given once.
    pub prompts: Vec<ActPrompt>,
    /// The least number of years between two acts, at least 1. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interval: Option<Number<u32>>,
    /// The kinds of settlement (M52) whose places in the jurisdiction it covers, each given once.
    /// Absent, the whole jurisdiction.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settlement_kinds: Vec<Id>,
    /// The statuses (M25) of the debtors it covers, each given once. Absent, every debtor.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<Id>,
    /// The loans it voids. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loans: Option<VoidedLoans>,
    /// The levies laid by its kind of actor whose arrears it remits, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arrears: Vec<Id>,
    /// The dues laid by its kind of actor of which it forgives one term, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub term: Vec<Id>,
    /// The bonds (M26) from which the persons who entered them for a debt go free, each given
    /// once. The households that stand jointly for a bond so released are released with them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub release: Vec<Id>,
    /// The return of holdings forfeited or sold in distress since the last act. Absent, none
    /// return.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holdings: Option<Returned>,
}

impl Declared for RemissionAct {
    fn id(&self) -> &Id {
        &self.id
    }
}

impl RemissionAct {
    /// Whether the act remits the arrears of the levy `levy`, or forgives a term of it.
    #[must_use]
    pub fn remits(&self, levy: &Id) -> bool {
        self.arrears.contains(levy) || self.term.contains(levy)
    }

    /// Whether the act frees persons from the bond `bond`.
    #[must_use]
    pub fn releases(&self, bond: &Id) -> bool {
        self.release.contains(bond)
    }
}

/// What prompts an act of remission.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ActPrompt {
    /// A new ruler of the actor, in the first year of the reign.
    Accession {},
    /// A switch (M3) taking one of some values, such as one set by a trigger that counts the
    /// households at a step of recourse.
    Switch {
        /// The switch and its values.
        on: SwitchCondition,
    },
    /// An event that the scenario raises, such as a date it gives.
    Scenario {
        /// The event's identifier, which the scenario names.
        event: Id,
    },
    /// A command, in Builder mode or by the player in Scenario mode.
    Command {},
}

impl ActPrompt {
    /// The prompt's kind, as the JSON names it.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Accession {} => "accession",
            Self::Switch { .. } => "switch",
            Self::Scenario { .. } => "scenario",
            Self::Command {} => "command",
        }
    }
}

/// The loans an act voids: those of the kinds named and those of the classes named.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VoidedLoans {
    /// The kinds of loan (M48), each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kinds: Vec<Id>,
    /// The classes for remission, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<RemissionClass>,
}

/// The return of holdings forfeited or sold in distress to their former holders or their heirs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Returned {
    /// The sum that the holder may pay the former holder to keep the holding, in thousandths of
    /// its value, from 1 to 1000. Absent, every holding returns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep: Option<Number<u32>>,
}

/// Checks an act of remission against the kinds of loan, recourse lists and rules of default of
/// its own section and the sections before credit: a declared kind of actor; its prompts, at
/// least one, each kind given once; an interval of at least 1; kinds of settlement each given
/// once; declared statuses; at least one
/// effect; and each effect's fields.
pub(super) fn check_act(
    act: &RemissionAct,
    credit: &CreditSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let kind = &act.actor_kind;
    sections.actors.actor_kind(kind, "actor_kind")?;
    if act.prompts.is_empty() {
        return Err(FieldError::new("prompts", "it gives no prompt"));
    }
    for (at, prompt) in act.prompts.iter().enumerate() {
        let field = format!("prompts[{at}]");
        if act.prompts[..at]
            .iter()
            .any(|earlier| discriminant(earlier) == discriminant(prompt))
        {
            return Err(FieldError::new(
                field,
                format!("a `{}` prompt is given twice", prompt.kind()),
            ));
        }
        if let ActPrompt::Switch { on } = prompt {
            on.check(sections.terms.switches)
                .map_err(|error| error.within(&format!("{field}.on")))?;
        }
    }
    if let Some(interval) = &act.interval {
        at_least_one(interval, "an interval").map_err(|error| error.within("interval"))?;
    }
    check_unique(&act.settlement_kinds, "settlement_kinds")?;
    check_unique(&act.statuses, "statuses")?;
    for (at, status) in act.statuses.iter().enumerate() {
        sections
            .society
            .status(status, &format!("statuses[{at}]"))?;
    }
    if act.loans.is_none()
        && act.arrears.is_empty()
        && act.term.is_empty()
        && act.release.is_empty()
        && act.holdings.is_none()
    {
        return Err(FieldError::new(
            "id",
            "it voids no loan, remits no arrears, forgives no term, releases no bond and returns \
             no holding",
        ));
    }
    if let Some(loans) = &act.loans {
        check_loans(loans, credit).map_err(|error| error.within("loans"))?;
    }
    check_levies(act, &act.arrears, "arrears", sections, |_| None)?;
    check_levies(act, &act.term, "term", sections, |levy| {
        (!matches!(levy.base, LevyBase::Due(_))).then_some("is not a due, so it has no term")
    })?;
    check_unique(&act.release, "release")?;
    for (at, id) in act.release.iter().enumerate() {
        check_release(act, id, sections.society)
            .map_err(|error| error.within(&format!("release[{at}]")))?;
    }
    if let Some(holdings) = &act.holdings {
        if let Some(keep) = &holdings.keep
            && !(1..=1000).contains(&keep.get())
        {
            return Err(FieldError::new(
                "holdings.keep",
                "a sum to keep a holding is from 1 to 1000 thousandths of its value",
            ));
        }
        let lost = credit.recourse.iter().any(|list| list.has_step("holding"))
            || credit.defaults.iter().any(|rule| rule.seizes_holdings())
            || keeps_pledged_holding(credit);
        if !lost {
            return Err(FieldError::new(
                "holdings",
                "no recourse list has a `holding` step, no rule of default seizes holdings and no \
                 kind of loan keeps a pledged holding, so no holding is lost in distress",
            ));
        }
    }
    Ok(())
}

/// Whether some kind of loan is secured on a holding, charged or handed over, under a rule of
/// default with a `keep` step, by which the creditor keeps the holding.
fn keeps_pledged_holding(credit: &CreditSection) -> bool {
    credit.loans.iter().any(|loan| {
        let pledged = loan
            .security
            .as_ref()
            .and_then(|id| credit.securities.get(id.as_str()))
            .is_some_and(|security| security.offers_holding());
        let kept = loan
            .on_default
            .as_ref()
            .and_then(|id| credit.defaults.get(id.as_str()))
            .is_some_and(|rule| rule.step_of(&["keep"]).is_some());
        pledged && kept
    })
}

/// Checks the loans an act voids: at least one kind or class, each given once and declared; a
/// kind not of a class named; and a class that some kind of loan is of.
fn check_loans(loans: &VoidedLoans, credit: &CreditSection) -> Result<(), FieldError> {
    if loans.kinds.is_empty() && loans.classes.is_empty() {
        return Err(FieldError::new(
            "kinds",
            "it gives no kind of loan and no class",
        ));
    }
    check_unique(&loans.kinds, "kinds")?;
    for (at, id) in loans.kinds.iter().enumerate() {
        let field = format!("kinds[{at}]");
        let loan = credit.loan(id, &field)?;
        if let Some(class) = loan.class
            && loans.classes.contains(&class)
        {
            return Err(FieldError::new(
                field,
                format!("`{id}` is of a class the act voids already"),
            ));
        }
    }
    for (at, class) in loans.classes.iter().enumerate() {
        let field = format!("classes[{at}]");
        if loans.classes[..at].contains(class) {
            return Err(FieldError::new(field, "the class is given twice"));
        }
        if !credit.loans.iter().any(|loan| loan.class == Some(*class)) {
            return Err(FieldError::new(
                field,
                "no kind of loan is of the class, so it voids none",
            ));
        }
    }
    Ok(())
}

/// Checks the levies `ids` of an act's list `field`: each given once, declared, laid by the act's kind
/// of actor and remitted by an act; and `other`, which gives the reason a levy is refused, if it
/// is.
fn check_levies(
    act: &RemissionAct,
    ids: &[Id],
    field: &str,
    sections: &Sections<'_>,
    other: impl Fn(&Levy) -> Option<&'static str>,
) -> Result<(), FieldError> {
    check_unique(ids, field)?;
    let kind = &act.actor_kind;
    for (at, id) in ids.iter().enumerate() {
        let field = format!("{field}[{at}]");
        let levy = sections.levies.levy(id, &field)?;
        if levy.actor_kind.as_ref() != Some(kind) {
            return Err(FieldError::new(
                field,
                format!("`{id}` is not laid by `{kind}`"),
            ));
        }
        if let Some(reason) = other(levy) {
            return Err(FieldError::new(field, format!("`{id}` {reason}")));
        }
        if !levy
            .remission
            .iter()
            .any(|remission| matches!(remission, Remission::Act {}))
        {
            return Err(FieldError::new(
                field,
                format!("`{id}` is not remitted by an act"),
            ));
        }
    }
    Ok(())
}

/// Checks a bond an act releases: declared; entered for a debt, by pledge, default or sale; and
/// left by a transition that the act prompts, which every person under the bond takes.
fn check_release(act: &RemissionAct, id: &Id, society: &SocietySection) -> Result<(), FieldError> {
    let bond = society
        .bonds
        .get(id.as_str())
        .ok_or_else(|| FieldError::new("", format!("there is no bond `{id}`")))?;
    if !bond.entry.iter().any(|entry| {
        matches!(
            entry,
            Entry::Pledge { .. } | Entry::LoanDefault { .. } | Entry::Sale { .. }
        )
    }) {
        return Err(FieldError::new(
            "",
            format!("no one enters `{id}` for a debt, by pledge, default or sale"),
        ));
    }
    let left = society.transitions.iter().any(|transition| {
        transition.from == bond.status
            && transition.is_unconditional()
            && transition.prompt.remitted_by() == Some(&act.id)
    });
    if !left {
        return Err(FieldError::new(
            "",
            format!(
                "no transition out of `{}` that everyone takes is prompted by the act, so no one \
                 goes free",
                bond.status
            ),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
