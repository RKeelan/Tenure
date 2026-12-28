//! Funds (mechanism M37): the accounts of a kind of actor, each with the revenues assigned to it,
//! the charges it meets in order, and its rules for a surplus and a deficit.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::office::check_bought;
use super::{ActorKind, ActorsSection, Context, Members};
use crate::document::Id;
use crate::fixed::{Money, Quantity};
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::{at_least_one, positive_quantity};
use crate::ruleset::markets::Owner;
use crate::ruleset::mechanisms::{Declarations, Declared};
use crate::ruleset::money::positive_money;
use crate::ruleset::number::Number;
use crate::ruleset::obligation::ObligationTerms;
use crate::ruleset::switch::at_most;

/// A fund (M37): an account of an actor with its own balance of money and stocks of goods, such
/// as a treasury, a revenue tied to one expense or an endowed trust. Its identifier is unique
/// within its kind of actor, so that other sections name a fund by its kind of actor and its
/// identifier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fund {
    /// The fund's identifier.
    pub id: Id,
    /// The revenues assigned to it, none given twice. Absent, none, as for a fund that other
    /// funds pass their surplus to.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revenues: Vec<Revenue>,
    /// The charges it meets, in order. Absent, none.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub charges: Declarations<Charge>,
    /// How its purposes and holdings are restricted. Absent, they are not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restriction: Option<Restriction>,
    /// The surplus rule: what it does with what remains after its charges, as steps in order.
    /// Absent, the surplus stays in the fund.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub surplus: Vec<SurplusStep>,
    /// The deficit rule (M50) of `credit.json` that it follows when it cannot meet its charges,
    /// one for its kind of actor. Absent, the charges it cannot meet go unmet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deficit: Option<Id>,
}

impl Declared for Fund {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A revenue assigned to a fund.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Revenue {
    /// A levy (M42), or a share of one.
    Levy {
        /// The levy.
        levy: Id,
        /// The share of it, in thousandths, from 1 to 1000. Absent, all of it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
    },
    /// The dues and rents of the actor's holdings held under a tenure (M38).
    Holdings {
        /// The tenure.
        tenure: Id,
    },
    /// The takings of the actor's establishments of a kind (M30).
    Establishments {
        /// The kind of establishment.
        establishment_kind: Id,
    },
    /// A remittance (M45) received.
    Remittance {
        /// The remittance.
        remittance: Id,
    },
    /// The dues that households pay the actor, a body they join by choice, at the rungs of their
    /// ladders of wants (M28) that name it.
    Dues {},
    /// Gifts (M47) to the actor.
    Gifts {},
    /// The charges on the actor's loans (M48) of a kind.
    Loans {
        /// The kind of loan.
        loan: Id,
    },
}

/// A charge that a fund meets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Charge {
    /// The charge's identifier, unique within its fund.
    pub id: Id,
    /// How much it is.
    pub amount: ChargeAmount,
    /// What it pays for.
    pub purpose: Purpose,
}

impl Declared for Charge {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// How much a charge is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ChargeAmount {
    /// A fixed sum a year.
    Fixed {
        /// The sum, in base units of the money of account, at least 1.
        money: Number<Money>,
    },
    /// A sum a year for each holder of the office or member of the institutional household it
    /// pays for.
    Head {
        /// The sum, in base units of the money of account, at least 1.
        money: Number<Money>,
    },
    /// A share of the fund's revenue.
    Share {
        /// The share, in thousandths, from 1 to 1000.
        share: Number<u32>,
    },
    /// What remains after the charges before it.
    Remainder {},
}

/// What a charge pays for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Purpose {
    /// The pay of an office (M36) of the actor.
    Office {
        /// The office.
        office: Id,
    },
    /// The support of the actor's institutional households of a kind (M34).
    Institution {
        /// The kind of institutional household.
        institution: Id,
    },
    /// An allowance to the actor's family household, for an actor that is not a body.
    Allowance {},
    /// The upkeep of the actor's works of a kind (M55).
    Upkeep {
        /// The kind of work.
        work: Id,
    },
    /// A remittance (M45) sent.
    Remittance {
        /// The remittance.
        remittance: Id,
    },
    /// The service of the actor's debt on loans of a kind (M48).
    Debt {
        /// The kind of loan.
        loan: Id,
    },
    /// A distribution (M46).
    Distribution {
        /// The distribution.
        distribution: Id,
    },
    /// Purchases for the stock a stockholding rule (M19) gives the fund.
    Stock {
        /// The stockholding rule, whose owner is the fund.
        rule: Id,
    },
    /// Spending on a mark of the calendar: the purchase of the goods used that day, such as those
    /// of games or a festival.
    Mark {
        /// The mark.
        mark: Id,
        /// The goods bought, at least one, each given once, none a flow good.
        goods: Vec<Id>,
    },
    /// Building works of a kind (M55).
    Building {
        /// The kind of work.
        work: Id,
    },
    /// Gifts (M47) to households or the outside world.
    Gifts {},
}

/// How a fund's purposes and holdings are restricted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Restriction {
    /// Its purposes are fixed, and its holdings cannot be sold.
    Fixed {},
    /// It and its revenue last for a term, for one work.
    Term {
        /// The years, at least 1.
        years: Number<u32>,
        /// The kind of work (M55).
        work: Id,
    },
}

/// A step of a fund's surplus rule.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum SurplusStep {
    /// Hold a reserve, up to a target.
    Reserve {
        /// The target.
        target: Reserve,
    },
    /// Pay down debt.
    Debt {},
    /// Build works of a kind (M55).
    Build {
        /// The kind of work.
        work: Id,
    },
    /// Buy holdings or rent charges (M40, M48).
    Buy {},
    /// Lend (M48).
    Lend {},
    /// Widen charges of the fund.
    Widen {
        /// The charges, at least one, each given once, none a remainder.
        charges: Vec<Id>,
    },
    /// Pass the rest to another fund of the actor. It is the last step.
    Pass {
        /// The fund.
        fund: Id,
    },
}

impl SurplusStep {
    /// The kind of step, as JSON names it.
    fn name(&self) -> &'static str {
        match self {
            Self::Reserve { .. } => "reserve",
            Self::Debt {} => "debt",
            Self::Build { .. } => "build",
            Self::Buy {} => "buy",
            Self::Lend {} => "lend",
            Self::Widen { .. } => "widen",
            Self::Pass { .. } => "pass",
        }
    }
}

/// The target of a reserve.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Reserve {
    /// A sum of money.
    Money {
        /// The sum, in base units of the money of account, at least 1.
        money: Number<Money>,
    },
    /// A sum of money for each person who lives in the settlement.
    Resident {
        /// The sum for each, in base units of the money of account, at least 1.
        money: Number<Money>,
    },
    /// A stock of a good.
    Stock {
        /// The good, which is not a flow good.
        good: Id,
        /// The stock, at least 1, in thousandths of the good's unit or in items.
        quantity: Number<Quantity>,
    },
}

impl ActorKind {
    /// The fund `id` of the kind, or an error in the field `field` if it has none.
    ///
    /// # Errors
    ///
    /// The kind declares no fund with the identifier `id`.
    pub fn fund(&self, id: &Id, field: &str) -> Result<&Fund, FieldError> {
        self.funds.get(id.as_str()).ok_or_else(|| {
            FieldError::new(
                field,
                format!("the kind of actor `{}` has no fund `{id}`", self.id),
            )
        })
    }
}

impl ActorsSection {
    /// The fund `fund` of the kind of actor `actor_kind`, with an error in the field
    /// `actor_field` if the kind is not declared, or in `fund_field` if it has no such fund.
    ///
    /// # Errors
    ///
    /// No kind of actor is declared with the identifier `actor_kind`, or it has no fund `fund`.
    pub fn fund(
        &self,
        actor_kind: &Id,
        fund: &Id,
        actor_field: &str,
        fund_field: &str,
    ) -> Result<&Fund, FieldError> {
        self.actor_kind(actor_kind, actor_field)?
            .fund(fund, fund_field)
    }

    /// Checks that some kind of actor declares a fund `fund`, for a claim whose issuer the
    /// format does not yet give.
    pub(super) fn any_fund(&self, fund: &Id, field: &str) -> Result<(), FieldError> {
        if self
            .actors
            .iter()
            .any(|kind| kind.funds.get(fund.as_str()).is_some())
        {
            Ok(())
        } else {
            Err(FieldError::new(
                field,
                format!("no kind of actor has a fund `{fund}`"),
            ))
        }
    }

    /// Resolves the fund at which a claim under the terms `terms`, at the field `field`, is
    /// redeemed, which some kind of actor declares.
    pub(crate) fn resolve_redemption(
        &self,
        terms: &ObligationTerms,
        field: &str,
    ) -> Result<(), FieldError> {
        match &terms.redeemed {
            Some(redeemed) => self.any_fund(&redeemed.fund, &format!("{field}.redeemed.fund")),
            None => Ok(()),
        }
    }

    /// Checks that no two funds of a kind of actor are assigned one revenue, beyond shares of a
    /// levy that come to at most the whole of it.
    pub(super) fn check_revenues(kind: &ActorKind) -> Result<(), FieldError> {
        let mut seen: Vec<(&Revenue, &Id)> = Vec::new();
        let mut levies: Vec<(&Id, u32)> = Vec::new();
        for fund in &kind.funds {
            for (at, revenue) in fund.revenues.iter().enumerate() {
                let field = format!("funds[{}].revenues[{at}]", fund.id);
                if let Revenue::Levy { levy, share } = revenue {
                    let share = share.as_ref().map_or(1000, Number::get);
                    let total = match levies.iter_mut().find(|(id, _)| *id == levy) {
                        Some((_, total)) => {
                            *total += share;
                            *total
                        }
                        None => {
                            levies.push((levy, share));
                            share
                        }
                    };
                    if total > 1000 {
                        return Err(FieldError::new(
                            field,
                            format!(
                                "the funds of `{}` are assigned more than the whole of `{levy}`",
                                kind.id
                            ),
                        ));
                    }
                } else if let Some((_, earlier)) = seen.iter().find(|(other, _)| *other == revenue)
                {
                    return Err(FieldError::new(
                        field,
                        format!("the revenue is also assigned to `{earlier}`"),
                    ));
                } else {
                    seen.push((revenue, &fund.id));
                }
            }
        }
        Ok(())
    }
}

/// Checks a fund of the kind of actor `kind`.
pub(super) fn check_fund(
    kind: &ActorKind,
    fund: &Fund,
    context: &Context<'_>,
) -> Result<(), FieldError> {
    for (at, revenue) in fund.revenues.iter().enumerate() {
        if let Revenue::Levy { levy, .. } = revenue
            && fund.revenues[..at].iter().any(
                |earlier| matches!(earlier, Revenue::Levy { levy: other, .. } if other == levy),
            )
        {
            return Err(FieldError::new(
                format!("revenues[{at}].levy"),
                format!("the fund is already assigned `{levy}`"),
            ));
        }
        check_revenue(kind, revenue, context)
            .map_err(|error| error.within(&format!("revenues[{at}]")))?;
    }
    let mut shares = 0;
    let count = fund.charges.iter().count();
    for (at, charge) in fund.charges.iter().enumerate() {
        let within = |error: FieldError| error.within(&format!("charges[{}]", charge.id));
        // The charge's share is at most 1000 once checked, so the running total cannot overflow.
        check_charge(kind, fund, charge, at + 1 == count, context).map_err(within)?;
        if let ChargeAmount::Share { share } = &charge.amount {
            shares += share.get();
        }
        if shares > 1000 {
            return Err(within(FieldError::new(
                "amount.share",
                "the shares of the fund's revenue that its charges take come to more than 1000",
            )));
        }
    }
    if let Some(restriction) = &fund.restriction {
        check_restriction(fund, restriction).map_err(|error| error.within("restriction"))?;
    }
    for (at, step) in fund.surplus.iter().enumerate() {
        check_step(kind, fund, step, at, context)
            .map_err(|error| error.within(&format!("surplus[{at}]")))?;
    }
    Ok(())
}

fn check_revenue(
    kind: &ActorKind,
    revenue: &Revenue,
    context: &Context<'_>,
) -> Result<(), FieldError> {
    match revenue {
        Revenue::Levy {
            share: Some(share), ..
        } => {
            at_least_one(share, "a share").map_err(|error| error.within("share"))?;
            at_most(share, 1000, "a share in thousandths").map_err(|error| error.within("share"))
        }
        Revenue::Establishments { establishment_kind } => context
            .work
            .establishment_kind(establishment_kind, "establishment_kind")
            .map(|_| ()),
        Revenue::Dues {} if kind.members != Some(Members::Choice {}) => Err(FieldError::new(
            "",
            format!(
                "`{}` is not a body that households join by choice, so none pay it dues",
                kind.id
            ),
        )),
        _ => Ok(()),
    }
}

fn check_charge(
    kind: &ActorKind,
    fund: &Fund,
    charge: &Charge,
    last: bool,
    context: &Context<'_>,
) -> Result<(), FieldError> {
    match &charge.amount {
        ChargeAmount::Fixed { money } | ChargeAmount::Head { money } => {
            positive_money(money, "a sum").map_err(|error| error.within("amount.money"))?;
        }
        ChargeAmount::Share { share } => {
            at_least_one(share, "a share").map_err(|error| error.within("amount.share"))?;
            at_most(share, 1000, "a share in thousandths")
                .map_err(|error| error.within("amount.share"))?;
        }
        ChargeAmount::Remainder {} if !last => {
            return Err(FieldError::new(
                "amount",
                "the charge takes what remains, so it is the fund's last",
            ));
        }
        ChargeAmount::Remainder {} => {}
    }
    if matches!(charge.amount, ChargeAmount::Head { .. })
        && !matches!(
            charge.purpose,
            Purpose::Office { .. } | Purpose::Institution { .. }
        )
    {
        return Err(FieldError::new(
            "amount",
            "a sum a head is for the holders of an office or the members of an institutional \
             household, and the charge pays for neither",
        ));
    }
    check_purpose(kind, fund, &charge.purpose, context).map_err(|error| error.within("purpose"))
}

fn check_purpose(
    kind: &ActorKind,
    fund: &Fund,
    purpose: &Purpose,
    context: &Context<'_>,
) -> Result<(), FieldError> {
    match purpose {
        Purpose::Office { office } => {
            if kind.offices.get(office.as_str()).is_none() {
                return Err(FieldError::new(
                    "office",
                    format!("`{}` has no office `{office}`", kind.id),
                ));
            }
        }
        Purpose::Institution { institution } => {
            let declared = context.work.institution_kind(institution, "institution")?;
            if declared.keeper.as_ref() != Some(&kind.id) {
                return Err(FieldError::new(
                    "institution",
                    format!(
                        "`{institution}` is not kept by `{}`, so its funds do not support it",
                        kind.id
                    ),
                ));
            }
        }
        Purpose::Allowance {} if kind.is_body() => {
            return Err(FieldError::new(
                "",
                format!(
                    "`{}` is a body, which has no family household to pay an allowance to",
                    kind.id
                ),
            ));
        }
        Purpose::Stock { rule } => {
            let declared = context
                .markets
                .stockholding
                .as_ref()
                .and_then(|stockholding| stockholding.rules.get(rule.as_str()))
                .ok_or_else(|| {
                    FieldError::new("rule", format!("there is no stockholding rule `{rule}`"))
                })?;
            let owned = matches!(
                &declared.owner,
                Owner::Fund { actor_kind, fund: owner }
                    if *actor_kind == kind.id && *owner == fund.id
            );
            if !owned {
                return Err(FieldError::new(
                    "rule",
                    format!("the stock that `{rule}` gives is not the fund's"),
                ));
            }
        }
        Purpose::Mark { mark, goods } => {
            if context.calendar.marks.get(mark.as_str()).is_none() {
                return Err(FieldError::new(
                    "mark",
                    format!("there is no mark `{mark}`"),
                ));
            }
            if goods.is_empty() {
                return Err(FieldError::new(
                    "goods",
                    "the fund buys no goods on the mark",
                ));
            }
            check_bought(goods, context.goods, "goods")?;
        }
        _ => {}
    }
    Ok(())
}

fn check_restriction(fund: &Fund, restriction: &Restriction) -> Result<(), FieldError> {
    if let Restriction::Term { years, .. } = restriction {
        at_least_one(years, "a number of years").map_err(|error| error.within("years"))?;
    }
    if let Some(SurplusStep::Pass { fund: other }) = fund.surplus.last() {
        return Err(FieldError::new(
            "",
            format!(
                "the fund\x27s purposes are restricted, and its surplus passes to `{other}`, \
                 which spends it on others"
            ),
        ));
    }
    Ok(())
}

fn check_step(
    kind: &ActorKind,
    fund: &Fund,
    step: &SurplusStep,
    at: usize,
    context: &Context<'_>,
) -> Result<(), FieldError> {
    if let Some(remainder) = fund
        .charges
        .iter()
        .find(|charge| charge.amount == ChargeAmount::Remainder {})
    {
        return Err(FieldError::new(
            "",
            format!(
                "`{}` takes what remains after the fund\x27s charges, so there is no surplus",
                remainder.id
            ),
        ));
    }
    if fund.surplus[..at]
        .iter()
        .any(|earlier| earlier.name() == step.name())
    {
        return Err(FieldError::new(
            "kind",
            format!("the surplus rule has a `{}` step already", step.name()),
        ));
    }
    match step {
        SurplusStep::Reserve {
            target: Reserve::Money { money } | Reserve::Resident { money },
        } => positive_money(money, "a sum").map_err(|error| error.within("target.money")),
        SurplusStep::Reserve {
            target: Reserve::Stock { good, quantity },
        } => {
            if context.goods.good(good, "target.good")?.is_flow() {
                return Err(FieldError::new(
                    "target.good",
                    format!("`{good}` is a flow good, which is not held in stock"),
                ));
            }
            positive_quantity(quantity, "a stock").map_err(|error| error.within("target.quantity"))
        }
        SurplusStep::Widen { charges } => {
            if charges.is_empty() {
                return Err(FieldError::new("charges", "it widens no charge"));
            }
            check_unique(charges, "charges")?;
            for (index, charge) in charges.iter().enumerate() {
                let field = format!("charges[{index}]");
                if fund.charges.get(charge.as_str()).is_none() {
                    return Err(FieldError::new(
                        field,
                        format!("the fund has no charge `{charge}`"),
                    ));
                }
            }
            Ok(())
        }
        SurplusStep::Pass { fund: other } => {
            if at + 1 != fund.surplus.len() {
                return Err(FieldError::new(
                    "",
                    "the step passes the rest on, so it is the surplus rule\x27s last",
                ));
            }
            kind.fund(other, "fund")?;
            // Follow the funds the surplus passes to, which end unless they come back.
            let mut next = other;
            for _ in 0..kind.funds.iter().count() {
                if *next == fund.id {
                    return Err(FieldError::new(
                        "fund",
                        format!(
                            "the surplus of `{other}` passes back to `{}`, so it never comes to \
                             rest",
                            fund.id
                        ),
                    ));
                }
                let Some(SurplusStep::Pass { fund: after }) = kind
                    .funds
                    .get(next.as_str())
                    .and_then(|declared| declared.surplus.last())
                else {
                    break;
                };
                next = after;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests;
