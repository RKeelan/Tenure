//! Kinds of loan (M48): who lends and who borrows, how near they must be, what is lent and in
//! which denomination, the cap on a loan, its term and its charge.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Sections;
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::actors::SurplusStep;
use crate::ruleset::calendar::{DateExpr, check_unique};
use crate::ruleset::goods::at_least_one;
use crate::ruleset::levies::{BandSum, channels};
use crate::ruleset::markets::{Channel, Owner};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::obligation::{Denomination, Due, ObligationTerms};
use crate::ruleset::society::{Asset, Class, Ladder, Surplus, Want, check_dates};
use crate::ruleset::switch::{SwitchCondition, at_most, check_when};

/// A kind of loan (M48): money or a good handed over now against a return later, as rows of the
/// ledger for the principal and the charge.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Loan {
    /// The kind of loan's identifier.
    pub id: Id,
    /// The switch values under which loans of the kind are made; absent, they always are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// Who lends.
    pub lender: Lender,
    /// Who borrows, and on what occasion.
    pub borrower: Borrower,
    /// How near the lender and the borrower must be. Absent, anywhere.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reach: Option<LoanReach>,
    /// The terms (M7) of the principal: what is lent, in its denomination, and when it falls
    /// due, unless the term gives that.
    pub terms: ObligationTerms,
    /// When the loan falls due, where its terms do not give a date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub term: Option<LoanTerm>,
    /// The most that may be lent to one borrower. Absent, no more than the lender has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cap: Option<LoanCap>,
    /// The charge on the loan while it runs. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charge: Option<LoanCharge>,
    /// The charge on the loan once it is overdue. Absent, none beyond the charge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overdue: Option<OverdueCharge>,
}

impl Declared for Loan {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// Who lends under a kind of loan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Lender {
    /// Households of classes (M27) whose ladders of wants lend.
    Households {
        /// The classes, at least one, each given once.
        classes: Vec<Id>,
    },
    /// The actors of a kind (M35), from a fund (M37) whose surplus rule lends.
    Fund {
        /// The kind of actor.
        actor_kind: Id,
        /// The fund.
        fund: Id,
    },
    /// The actors of a kind, from the stock of a fund that a stockholding rule (M19) lets go
    /// in loans of the kind.
    Stock {
        /// The kind of actor.
        actor_kind: Id,
        /// The fund that owns the stock.
        fund: Id,
    },
    /// The seller of goods, for the price left owing.
    Seller {},
    /// Dealers or agents of an occupation (M30), against goods to come.
    Dealer {
        /// The occupation.
        occupation: Id,
    },
}

/// Who borrows under a kind of loan, and on what occasion.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Borrower {
    /// Households of classes at the borrowing step of their recourse (M50).
    Recourse {
        /// The classes, at least one, each given once.
        classes: Vec<Id>,
    },
    /// A buyer, for the share of a price not paid down.
    Buyer {
        /// The share of the price paid down, in thousandths, at most 999. Absent, 0.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        down: Option<Number<u32>>,
        /// The goods sold so, each given once, none a flow good. Absent, any.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        goods: Vec<Id>,
    },
    /// The actors of a kind, under a fund's deficit rule (M50).
    Deficit {
        /// The kind of actor.
        actor_kind: Id,
    },
}

/// How near the lender and the borrower of a loan must be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum LoanReach {
    /// In the same settlement.
    Settlement,
    /// In the same rural unit.
    RuralUnit,
    /// Tied as landlord and tenant, the lender the landlord.
    Tenancy,
    /// Tied as dealer and client, the lender the dealer.
    Clientage,
}

/// When a loan falls due, where its terms do not give a date.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LoanTerm {
    /// On the next of the dates of a levy (M42).
    Levy {
        /// The levy, which is laid on dates.
        levy: Id,
    },
    /// On the arrival of a shipment, a consignment (M24).
    Shipment {
        /// The consignment.
        consignment: Id,
        /// What becomes of the loan if the cargo is lost.
        lost: ShipmentLoss,
    },
    /// On the death of the lender.
    Life {},
}

/// What becomes of a loan due on a shipment's arrival if the cargo is lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ShipmentLoss {
    /// The loan is void.
    Void,
    /// The loan is still owed, and falls due on the day the cargo is lost.
    Owed,
}

/// The most that may be lent to one borrower under a kind of loan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LoanCap {
    /// A sum by the borrowing household's band of assessment (M39).
    Bands {
        /// The sums, at least one, each for a band given once, in the loan's denomination. A
        /// household in a band not given borrows nothing.
        sums: Vec<BandSum>,
    },
    /// A share of the borrower's income in the last year, for a loan in money.
    Income {
        /// The share, in thousandths, from 1 to 1,000,000.
        share: Number<u32>,
    },
}

/// The charge on a loan while it runs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LoanCharge {
    /// A share of the principal for the term, whatever its length, due with the principal.
    Term {
        /// The share, in thousandths, from 1 to 1,000,000.
        share: Number<u32>,
    },
    /// A share of the principal outstanding, due on each of some dates.
    Periodic {
        /// The share, in thousandths, from 1 to 1,000,000.
        share: Number<u32>,
        /// The dates, at least one, each given once.
        dates: Vec<DateExpr>,
    },
}

/// The charge on a loan once it is overdue: a share of what is overdue, due on each of some
/// dates until it is paid.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OverdueCharge {
    /// The share, in thousandths, from 1 to 1,000,000.
    pub share: Number<u32>,
    /// The dates, at least one, each given once.
    pub dates: Vec<DateExpr>,
}

/// The most thousandths of the principal a charge may be: a thousand times it.
const MOST_SHARE: u32 = 1_000_000;

impl Loan {
    /// Whether households of the class `class` lend under the kind.
    #[must_use]
    pub fn lent_by_class(&self, class: &Id) -> bool {
        matches!(&self.lender, Lender::Households { classes } if classes.contains(class))
    }

    /// Whether actors of the kind `actor_kind` lend under the kind, from a fund or its stock.
    #[must_use]
    pub fn lent_by_actor(&self, kind: &Id) -> bool {
        matches!(
            &self.lender,
            Lender::Fund { actor_kind, .. } | Lender::Stock { actor_kind, .. } if actor_kind == kind
        )
    }

    /// Whether the actors of the kind `actor_kind` lend under the kind from their fund `fund`'s
    /// money.
    #[must_use]
    pub fn lent_from_fund(&self, kind: &Id, fund: &Id) -> bool {
        matches!(
            &self.lender,
            Lender::Fund { actor_kind, fund: from } if actor_kind == kind && from == fund
        )
    }

    /// Whether actors of the kind `actor_kind` borrow under the kind.
    #[must_use]
    pub fn borrowed_by_actor(&self, kind: &Id) -> bool {
        matches!(&self.borrower, Borrower::Deficit { actor_kind } if actor_kind == kind)
    }
}

/// Whether a ladder of wants lends: it lends its surplus, or a rung puts money toward a loan
/// made.
pub(crate) fn ladder_lends(ladder: &Ladder) -> bool {
    ladder.surplus == Surplus::Lend
        || ladder.rungs.iter().any(|rung| {
            matches!(
                rung.want,
                Want::Asset {
                    asset: Asset::Loan,
                    ..
                }
            )
        })
}

/// Whether some ladder of the class `class`, its own or a grade's, lends.
fn class_lends(class: &Class) -> bool {
    class.ladder.iter().any(ladder_lends)
        || class
            .grades
            .iter()
            .any(|grade| grade.ladder.as_ref().is_some_and(ladder_lends))
}

/// Checks a kind of loan against the sections before it, in the order of its fields.
pub(super) fn check_loan(loan: &Loan, sections: &Sections<'_>) -> Result<(), FieldError> {
    check_when(loan.when.as_ref(), sections.terms.switches)?;
    check_lender(loan, sections).map_err(|error| error.within("lender"))?;
    check_borrower(loan, sections).map_err(|error| error.within("borrower"))?;
    if loan.reach == Some(LoanReach::Clientage) && !matches!(loan.lender, Lender::Dealer { .. }) {
        return Err(FieldError::new(
            "reach",
            "only a dealer has clients, and the lender is not a dealer",
        ));
    }
    check_terms(loan, sections).map_err(|error| error.within("terms"))?;
    sections.actors.resolve_redemption(&loan.terms, "terms")?;
    if let Some(term) = &loan.term {
        check_term(loan, term, sections).map_err(|error| error.within("term"))?;
    }
    if let Some(cap) = &loan.cap {
        check_cap(loan, cap, sections).map_err(|error| error.within("cap"))?;
    }
    let never = matches!(loan.terms.due, Some(Due::Never));
    match &loan.charge {
        None if never => {
            return Err(FieldError::new(
                "terms.due",
                "a loan that is never due and has no charge each period returns nothing to its \
                 lender",
            ));
        }
        None => {}
        Some(LoanCharge::Term { share }) => {
            if never {
                return Err(FieldError::new(
                    "charge.kind",
                    "a charge for the term is due with the principal, which is never due",
                ));
            }
            check_share(share).map_err(|error| error.within("charge.share"))?;
        }
        Some(LoanCharge::Periodic { share, dates }) => {
            check_share(share).map_err(|error| error.within("charge.share"))?;
            check_charge_dates(dates, sections).map_err(|error| error.within("charge"))?;
        }
    }
    if let Some(overdue) = &loan.overdue {
        if never {
            return Err(FieldError::new(
                "overdue",
                "the loan is never due, so it is never overdue",
            ));
        }
        check_share(&overdue.share).map_err(|error| error.within("overdue.share"))?;
        check_charge_dates(&overdue.dates, sections).map_err(|error| error.within("overdue"))?;
    }
    Ok(())
}

/// Checks who lends: declared classes, given once, that lend; a fund whose surplus rule lends;
/// a fund's stock, let go in loans of the kind by a stockholding rule; only a seller to a buyer;
/// and a declared occupation.
fn check_lender(loan: &Loan, sections: &Sections<'_>) -> Result<(), FieldError> {
    match &loan.lender {
        Lender::Households { classes } => {
            if classes.is_empty() {
                return Err(FieldError::new("classes", "no class lends"));
            }
            check_unique(classes, "classes")?;
            for (at, id) in classes.iter().enumerate() {
                let field = format!("classes[{at}]");
                let class = sections.society.class(id, &field)?;
                if !class_lends(class) {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "no ladder of wants of `{id}` lends its surplus or has a rung for a \
                             loan made, so its households have nothing to lend"
                        ),
                    ));
                }
            }
        }
        Lender::Fund { actor_kind, fund } => {
            let found = sections
                .actors
                .fund(actor_kind, fund, "actor_kind", "fund")?;
            if !found.surplus.contains(&SurplusStep::Lend {}) {
                return Err(FieldError::new(
                    "fund",
                    format!("the surplus rule of `{fund}` has no step that lends"),
                ));
            }
        }
        Lender::Stock { actor_kind, fund } => {
            sections
                .actors
                .fund(actor_kind, fund, "actor_kind", "fund")?;
            let supplied = sections
                .markets
                .stockholding
                .iter()
                .flat_map(|stockholding| &stockholding.rules)
                .any(|rule| {
                    matches!(&rule.owner, Owner::Fund { actor_kind: owner, fund: owned }
                        if owner == actor_kind && owned == fund)
                        && rule.channel.as_ref().is_some_and(|channel| {
                            channels(channel).into_iter().any(|(_, channel)| {
                                matches!(channel, Channel::Loan { loan: named } if *named == loan.id)
                            })
                        })
                });
            if !supplied {
                return Err(FieldError::new(
                    "fund",
                    format!(
                        "no stockholding rule of `{fund}` lets its stock go in loans of the kind"
                    ),
                ));
            }
        }
        Lender::Seller {} => {
            if !matches!(loan.borrower, Borrower::Buyer { .. }) {
                return Err(FieldError::new(
                    "kind",
                    "a seller lends only to its buyer, and the borrower is not a buyer",
                ));
            }
        }
        Lender::Dealer { occupation } => {
            sections.work.occupation(occupation, "occupation")?;
        }
    }
    Ok(())
}

/// Checks who borrows: declared classes, given once; a buyer only from a seller, with a share
/// paid down below the whole, its goods declared, given once and none a flow good, and terms in
/// money; and a declared kind of actor with a fund that has a deficit rule.
fn check_borrower(loan: &Loan, sections: &Sections<'_>) -> Result<(), FieldError> {
    match &loan.borrower {
        Borrower::Recourse { classes } => {
            if classes.is_empty() {
                return Err(FieldError::new("classes", "no class borrows"));
            }
            check_unique(classes, "classes")?;
            for (at, id) in classes.iter().enumerate() {
                sections.society.class(id, &format!("classes[{at}]"))?;
            }
        }
        Borrower::Buyer { down, goods } => {
            if !matches!(loan.lender, Lender::Seller {}) {
                return Err(FieldError::new(
                    "kind",
                    "a buyer borrows only from its seller, and the lender is not a seller",
                ));
            }
            if let Some(down) = down {
                at_most(down, 999, "a share paid down").map_err(|error| error.within("down"))?;
            }
            check_unique(goods, "goods")?;
            for (at, id) in goods.iter().enumerate() {
                let field = format!("goods[{at}]");
                let good = sections.terms.goods.good(id, &field)?;
                if good.is_flow() {
                    return Err(FieldError::new(
                        field,
                        format!("`{id}` is a flow good, which is not sold on credit"),
                    ));
                }
            }
            if loan.terms.denomination != (Denomination::Money {}) {
                return Err(FieldError::new(
                    "kind",
                    "a buyer owes the price left owing, so the loan is in money",
                ));
            }
        }
        Borrower::Deficit { actor_kind } => {
            let kind = sections.actors.actor_kind(actor_kind, "actor_kind")?;
            if !kind.funds.iter().any(|fund| fund.deficit.is_some()) {
                return Err(FieldError::new(
                    "actor_kind",
                    format!("no fund of `{actor_kind}` has a deficit rule to borrow under"),
                ));
            }
        }
    }
    Ok(())
}

/// Checks the terms of the principal: they check as any obligation's do, in money or a good,
/// with the kinds of store they deliver to declared; a stock lends a good and a fund money; and the loan falls due
/// by its terms or its term, not both and not neither.
fn check_terms(loan: &Loan, sections: &Sections<'_>) -> Result<(), FieldError> {
    let terms = &loan.terms;
    terms.check(sections.terms)?;
    if !matches!(
        terms.denomination,
        Denomination::Money {} | Denomination::Good { .. }
    ) {
        return Err(FieldError::new(
            "denomination.kind",
            "what is lent is handed over, so it is money or a good",
        ));
    }
    if matches!(loan.lender, Lender::Stock { .. })
        && !matches!(terms.denomination, Denomination::Good { .. })
    {
        return Err(FieldError::new(
            "denomination.kind",
            "a stock lends a good, not money",
        ));
    }
    if matches!(loan.lender, Lender::Fund { .. })
        && !matches!(terms.denomination, Denomination::Money {})
    {
        return Err(FieldError::new(
            "denomination.kind",
            "a fund lends its money, and goods are lent from a stock",
        ));
    }
    for (field, store_kind) in terms.store_kinds() {
        sections.markets.store_kind(store_kind, &field)?;
    }
    match (&terms.due, &loan.term) {
        (None, None) => Err(FieldError::new(
            "due",
            "a loan with neither a due date nor a term falls due the day it is made",
        )),
        (Some(_), Some(_)) => Err(FieldError::new(
            "due",
            "the loan's term says when it falls due, so its terms do not",
        )),
        _ => Ok(()),
    }
}

/// Checks the term: a declared levy laid on dates; a declared consignment; and a lender who
/// dies, not an actor.
fn check_term(loan: &Loan, term: &LoanTerm, sections: &Sections<'_>) -> Result<(), FieldError> {
    match term {
        LoanTerm::Levy { levy } => {
            let found = sections.levies.levy(levy, "levy")?;
            if found.dates.is_empty() {
                return Err(FieldError::new(
                    "levy",
                    format!("`{levy}` is not laid on dates, so it gives the loan no due date"),
                ));
            }
        }
        LoanTerm::Shipment { consignment, .. } => {
            sections.markets.consignment(consignment, "consignment")?;
        }
        LoanTerm::Life {} => {
            if matches!(loan.lender, Lender::Fund { .. } | Lender::Stock { .. }) {
                return Err(FieldError::new(
                    "kind",
                    "the lender is an actor, which does not die",
                ));
            }
        }
    }
    Ok(())
}

/// Checks the cap: bands only for households that borrow at their recourse, at least one, each a declared band
/// given once, with an amount of at least 1; and a share of income from 1 to 1,000,000, for a
/// loan in money.
fn check_cap(loan: &Loan, cap: &LoanCap, sections: &Sections<'_>) -> Result<(), FieldError> {
    match cap {
        LoanCap::Bands { sums } => {
            if !matches!(loan.borrower, Borrower::Recourse { .. }) {
                return Err(FieldError::new(
                    "kind",
                    "only households that borrow at their recourse have a band of assessment, \
                     and the borrower is not such households",
                ));
            }
            if sums.is_empty() {
                return Err(FieldError::new("sums", "it gives no sum"));
            }
            for (at, sum) in sums.iter().enumerate() {
                let field = format!("sums[{at}]");
                sections.holdings.check_band(
                    &sum.band,
                    &format!("{field}.band"),
                    "no household has a band to be capped by",
                )?;
                if sums[..at].iter().any(|earlier| earlier.band == sum.band) {
                    return Err(FieldError::new(
                        format!("{field}.band"),
                        format!("`{}` is given twice", sum.band),
                    ));
                }
                if sum.amount.get() < 1 {
                    return Err(FieldError::new(
                        format!("{field}.amount"),
                        "an amount is at least 1",
                    ));
                }
            }
        }
        LoanCap::Income { share } => {
            check_share(share).map_err(|error| error.within("share"))?;
            if loan.terms.denomination != (Denomination::Money {}) {
                return Err(FieldError::new(
                    "kind",
                    "income is reckoned in money, and the loan is not in money",
                ));
            }
        }
    }
    Ok(())
}

/// Checks a share of the principal: from 1 to 1,000,000 thousandths.
fn check_share(share: &Number<u32>) -> Result<(), FieldError> {
    at_least_one(share, "a share")?;
    at_most(share, MOST_SHARE, "a share")
}

/// Checks the dates of a charge: at least one, each a date expression that checks, with the
/// crops of its harvest anchors declared, and none given twice.
fn check_charge_dates(dates: &[DateExpr], sections: &Sections<'_>) -> Result<(), FieldError> {
    if dates.is_empty() {
        return Err(FieldError::new("dates", "the charge falls on no date"));
    }
    for (at, date) in dates.iter().enumerate() {
        let field = format!("dates[{at}]");
        check_dates(date, sections.terms, sections.production)
            .map_err(|error| error.within(&field))?;
        if dates[..at].contains(date) {
            return Err(FieldError::new(field, "the date is already given"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
