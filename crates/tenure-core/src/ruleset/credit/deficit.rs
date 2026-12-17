//! Deficit rules (M50): the ordered list of steps that a fund of a kind of actor takes when it
//! cannot meet its charges, each defined by another mechanism. A fund names the rule it follows.

use std::mem::discriminant;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::loan::Borrower;
use super::{CreditSection, Sections};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::actors::{ActorsSection, Fund};
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::at_least_one;
use crate::ruleset::levies::LevyOccasion;
use crate::ruleset::markets::{MarketsSection, Owner};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;

/// A deficit rule (M50): the steps that a fund of a kind of actor takes, in order, when it
/// cannot meet its charges.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeficitRule {
    /// The rule's identifier.
    pub id: Id,
    /// The kind of actor (M35) whose funds follow it, at least one of them.
    pub actor_kind: Id,
    /// The steps, at least one, each kind given once, in order.
    pub steps: Vec<DeficitStep>,
}

impl Declared for DeficitRule {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A step of a fund's deficit rule.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DeficitStep {
    /// Draw on the fund's reserve.
    Reserve {},
    /// Borrow from another fund of the same actor.
    Transfer {
        /// The fund lent from, of the rule's kind of actor, and not one that follows the rule.
        fund: Id,
    },
    /// Cut charges, from the end of the fund's list.
    Charges {},
    /// Lower the places of the institutional households it keeps (M34).
    Places {},
    /// Leave upkeep unpaid, so that the work decays (M55).
    Upkeep {},
    /// Sell stock early, under the stockholding rules that sell at recourse (M19). Each fund that
    /// follows the rule owns stock under one.
    Stock {},
    /// Pay offices and members short (M31).
    Short {},
    /// Leave compulsory purchases unpaid (M43).
    Purchases {},
    /// Press those in arrears to it under a rule of default (M49).
    Press {
        /// The rule of default.
        default: Id,
    },
    /// Call on officers for their obligatory spending (M36).
    Officers {},
    /// Raise the rates of rate tables it posts, within their bounds (M8).
    Rates {
        /// The rate tables, at least one, each given once.
        tables: Vec<Id>,
    },
    /// Lay levies on the occasion of a deficit (M42).
    Levy {
        /// The levies, at least one, each given once, in order, each laid by the rule's kind of
        /// actor with no payee, so that it is paid to the actor.
        levies: Vec<Id>,
    },
    /// Borrow, take a forced loan or issue notes, under kinds of loan in order (M48).
    Borrow {
        /// The kinds of loan, at least one, each given once.
        loans: Vec<Id>,
    },
    /// Sell a status (M25), up to a yearly number.
    Status {
        /// The status.
        status: Id,
        /// The most sold in a year, at least 1.
        yearly: Number<u32>,
    },
    /// Sell rights or holdings (M40).
    Holdings {},
    /// Fall into arrears to its overlord.
    Arrears {},
    /// Draw on its overlord or the outside world, which is recorded.
    Draw {},
    /// Remit what it cannot collect, writing off its own arrears. This is not an act of remission
    /// (M51), which an actor proclaims on its own prompts.
    Remit {},
}

impl DeficitStep {
    /// The step's kind, as it is written.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Reserve {} => "reserve",
            Self::Transfer { .. } => "transfer",
            Self::Charges {} => "charges",
            Self::Places {} => "places",
            Self::Upkeep {} => "upkeep",
            Self::Stock {} => "stock",
            Self::Short {} => "short",
            Self::Purchases {} => "purchases",
            Self::Press { .. } => "press",
            Self::Officers {} => "officers",
            Self::Rates { .. } => "rates",
            Self::Levy { .. } => "levy",
            Self::Borrow { .. } => "borrow",
            Self::Status { .. } => "status",
            Self::Holdings {} => "holdings",
            Self::Arrears {} => "arrears",
            Self::Draw {} => "draw",
            Self::Remit {} => "remit",
        }
    }
}

impl DeficitRule {
    /// Whether the rule has a step of the kind `kind`.
    #[must_use]
    pub fn has_step(&self, kind: &str) -> bool {
        self.steps.iter().any(|step| step.kind() == kind)
    }

    /// Whether the rule borrows under the kind of loan `loan`.
    #[must_use]
    pub fn borrows_under(&self, loan: &Id) -> bool {
        self.steps
            .iter()
            .any(|step| matches!(step, DeficitStep::Borrow { loans } if loans.contains(loan)))
    }

    /// Whether the rule lays the levy `levy`.
    #[must_use]
    pub fn lays(&self, levy: &Id) -> bool {
        self.steps
            .iter()
            .any(|step| matches!(step, DeficitStep::Levy { levies } if levies.contains(levy)))
    }

    /// Whether the rule raises the rates of the rate table `table`.
    #[must_use]
    pub fn raises(&self, table: &Id) -> bool {
        self.steps
            .iter()
            .any(|step| matches!(step, DeficitStep::Rates { tables } if tables.contains(table)))
    }
}

/// Checks a deficit rule against the kinds of loan and rules of default of its own section and
/// the sections before credit: a declared kind of actor; at least one step, each kind given
/// once; and each step's fields.
pub(super) fn check_deficit(
    rule: &DeficitRule,
    credit: &CreditSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    sections.actors.actor_kind(&rule.actor_kind, "actor_kind")?;
    if rule.steps.is_empty() {
        return Err(FieldError::new("steps", "it gives no step"));
    }
    for (at, step) in rule.steps.iter().enumerate() {
        let field = format!("steps[{at}]");
        if rule.steps[..at]
            .iter()
            .any(|earlier| discriminant(earlier) == discriminant(step))
        {
            return Err(FieldError::new(
                field,
                format!("a `{}` step is given twice", step.kind()),
            ));
        }
        check_step(step, rule, credit, sections).map_err(|error| error.within(&field))?;
    }
    Ok(())
}

/// Checks a step of a deficit rule.
fn check_step(
    step: &DeficitStep,
    rule: &DeficitRule,
    credit: &CreditSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let kind = &rule.actor_kind;
    match step {
        DeficitStep::Transfer { fund } => {
            sections.actors.fund(kind, fund, "fund", "fund")?;
        }
        DeficitStep::Press { default } => {
            if credit.defaults.get(default.as_str()).is_none() {
                return Err(FieldError::new(
                    "default",
                    format!("there is no rule of default `{default}`"),
                ));
            }
        }
        DeficitStep::Rates { tables } => {
            check_listed(tables, "tables", "rate table")?;
            for (at, id) in tables.iter().enumerate() {
                let field = format!("tables[{at}]");
                let table = sections
                    .terms
                    .money
                    .rate_tables
                    .tables
                    .get(id.as_str())
                    .ok_or_else(|| {
                        FieldError::new(&field, format!("there is no rate table `{id}`"))
                    })?;
                if table.posted_by.as_ref() != Some(kind) {
                    return Err(FieldError::new(
                        field,
                        format!("`{id}` is not posted by `{kind}`"),
                    ));
                }
                if table.entries.iter().all(|entry| entry.bounds.is_none()) {
                    return Err(FieldError::new(
                        field,
                        format!("`{id}` has no entry with bounds, so no rate is raised"),
                    ));
                }
            }
        }
        DeficitStep::Levy { levies } => {
            check_listed(levies, "levies", "levy")?;
            for (at, id) in levies.iter().enumerate() {
                let field = format!("levies[{at}]");
                let levy = sections.levies.levy(id, &field)?;
                if levy.actor_kind.as_ref() != Some(kind) {
                    return Err(FieldError::new(
                        field,
                        format!("`{id}` is not laid by `{kind}`"),
                    ));
                }
                if levy.payee.is_some() {
                    return Err(FieldError::new(
                        field,
                        format!("`{id}` is paid to a payee other than `{kind}`"),
                    ));
                }
                if levy.occasion != Some(LevyOccasion::Deficit {}) {
                    return Err(FieldError::new(
                        field,
                        format!("`{id}` is not laid on the occasion of a deficit"),
                    ));
                }
            }
        }
        DeficitStep::Borrow { loans } => {
            check_listed(loans, "loans", "kind of loan")?;
            for (at, id) in loans.iter().enumerate() {
                let field = format!("loans[{at}]");
                let loan = credit.loan(id, &field)?;
                if !matches!(&loan.borrower, Borrower::Deficit { actor_kind } if actor_kind == kind)
                {
                    return Err(FieldError::new(
                        field,
                        format!("`{id}` is not borrowed by `{kind}` under a deficit rule"),
                    ));
                }
            }
        }
        DeficitStep::Status { status, yearly } => {
            sections.society.status(status, "status")?;
            at_least_one(yearly, "a yearly number").map_err(|error| error.within("yearly"))?;
        }
        DeficitStep::Reserve {}
        | DeficitStep::Charges {}
        | DeficitStep::Places {}
        | DeficitStep::Upkeep {}
        | DeficitStep::Stock {}
        | DeficitStep::Short {}
        | DeficitStep::Purchases {}
        | DeficitStep::Officers {}
        | DeficitStep::Holdings {}
        | DeficitStep::Arrears {}
        | DeficitStep::Draw {}
        | DeficitStep::Remit {} => {}
    }
    Ok(())
}

/// Resolves a deficit rule against the funds that follow it, once every section is loaded: some
/// fund follows it, and if it has a `stock` step, each fund that follows it owns stock under a
/// stockholding rule that sells at recourse.
pub(super) fn resolve_deficit(
    rule: &DeficitRule,
    markets: &MarketsSection,
    actors: &ActorsSection,
) -> Result<(), FieldError> {
    let followers: Vec<&Fund> = actors
        .actors
        .get(rule.actor_kind.as_str())
        .into_iter()
        .flat_map(|kind| &kind.funds)
        .filter(|fund| fund.deficit.as_ref() == Some(&rule.id))
        .collect();
    if followers.is_empty() {
        return Err(FieldError::new(
            "id",
            format!("no fund of `{}` follows the rule", rule.actor_kind),
        ));
    }
    let Some(at) = rule
        .steps
        .iter()
        .position(|step| matches!(step, DeficitStep::Stock {}))
    else {
        return Ok(());
    };
    let rules = markets
        .stockholding
        .as_ref()
        .map(|stockholding| &stockholding.rules);
    for fund in followers {
        let sold = rules.into_iter().flatten().any(|stock| {
            stock.recourse
                && matches!(
                    &stock.owner,
                    Owner::Fund { actor_kind, fund: owner }
                        if *actor_kind == rule.actor_kind && *owner == fund.id
                )
        });
        if !sold {
            return Err(FieldError::new(
                format!("steps[{at}]"),
                format!(
                    "`{}` follows the rule and owns no stock under a rule that sells at recourse",
                    fund.id
                ),
            ));
        }
    }
    Ok(())
}

/// Checks a list of identifiers of a step: at least one, each given once.
fn check_listed(ids: &[Id], field: &str, what: &str) -> Result<(), FieldError> {
    if ids.is_empty() {
        return Err(FieldError::new(field, format!("it gives no {what}")));
    }
    check_unique(ids, field)
}

#[cfg(test)]
mod tests;
