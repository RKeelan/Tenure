//! Kinds of loan (M48): who lends and who borrows, by choice or by force, how near they must be,
//! what is lent and in which denomination, the cap on a loan, the security it requires and the
//! rule of default its lender follows (M49), the limit on an actor's forced loans and notes, its
//! term, its charge, how it is repaid, the relief it gives, its class for remission and the years
//! for which a lender refuses a defaulter.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::defaults::DefaultAfter;
use super::security::{Offer, Security};
use super::{CreditSection, Sections};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::actors::{Revenue, SurplusStep};
use crate::ruleset::calendar::{DateExpr, check_unique};
use crate::ruleset::goods::{at_least_one, is_false};
use crate::ruleset::levies::{BandSum, LevyBase, LevyPayee, channels};
use crate::ruleset::markets::{Channel, Owner};
use crate::ruleset::mechanisms::{Declarations, Declared};
use crate::ruleset::number::Number;
use crate::ruleset::obligation::{
    Conversion, Denomination, Due, ObligationTerms, check_conversion,
};
use crate::ruleset::society::{Asset, Class, Ladder, Surplus, Want, check_dates};
use crate::ruleset::switch::{SwitchCondition, at_most, check_when};
use crate::ruleset::work::LabourSource;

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
    /// The rule of security (M49) that the borrower offers. Absent, the loan is unsecured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security: Option<Id>,
    /// The rule of default (M49) under which the lender acts if the borrower defaults. Absent,
    /// the loan is carried with its charges, and the borrower is never in default.
    #[serde(rename = "default", default, skip_serializing_if = "Option::is_none")]
    pub on_default: Option<Id>,
    /// The most that an actor lends or borrows under the kind by force, or issues as notes, as
    /// multiples of its yearly revenue. Given exactly for such a kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<LoanLimit>,
    /// The charge on the loan while it runs. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charge: Option<LoanCharge>,
    /// The charge on the loan once it is overdue. Absent, none beyond the charge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overdue: Option<OverdueCharge>,
    /// Whether the borrower may repay a loan that is never due, for the same sum, and so end its
    /// charge; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub redeemable: bool,
    /// How the loan is repaid, where not by its terms. Absent, by its terms: in its denomination
    /// or in a medium of their settlement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repayment: Option<Repayment>,
    /// The relief given when the borrower's harvest fails. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relief: Option<Relief>,
    /// Its class for remission (M51). Absent, it has none, and no act reaches it by class.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<RemissionClass>,
    /// The years, at least 1, for which a lender refuses a borrower who has defaulted. Absent,
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal: Option<Number<u32>>,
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
    /// The households of the borrowing actor's jurisdiction, compelled to lend it money.
    Compelled {
        /// What the actor takes from each household.
        take: ForcedTake,
    },
}

/// What an actor takes from each household compelled to lend to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ForcedTake {
    /// A sum by the household's band of assessment (M39).
    Bands {
        /// The sums, at least one, each for a band given once, in base units of money. A
        /// household in a band not given lends nothing.
        sums: Vec<BandSum>,
    },
    /// A share of the household's money.
    Balance {
        /// The share, in thousandths, from 1 to 1000.
        share: Number<u32>,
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
    /// The households of the lending actor's jurisdiction, assigned loans by their band of
    /// assessment (M39), which they must take and repay with the charge.
    Compelled {
        /// The sums, at least one, each for a band given once, in the loan's denomination. A
        /// household in a band not given is assigned nothing.
        sums: Vec<BandSum>,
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
    /// A due (M42) created on the borrower's holding and sold to the lender, which pays its
    /// years' purchase as the principal and receives the due each term.
    Due {
        /// The due, a charge created by sale.
        due: Id,
    },
}

/// The most that an actor lends or borrows under a kind of loan by force, or issues as notes,
/// each in thousandths of its yearly revenue, from 1 to 1,000,000.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LoanLimit {
    /// The most it borrows in a year. Given exactly where the actor borrows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yearly: Option<Number<u32>>,
    /// The most outstanding at once.
    pub outstanding: Number<u32>,
}

/// How a loan is repaid, where not by its terms.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Repayment {
    /// In days of a labour group (M32), owed under the labour obligations (M33) that arise from
    /// the kind.
    Labour {
        /// The labour group.
        group: Id,
        /// What a day served repays, a day rate into the loan's denomination.
        rate: Conversion,
    },
    /// Out of the receipts of a levy (M42) assigned to the lender, who receives them first.
    Income {
        /// The levy, a revenue of a fund of the borrowing actor.
        levy: Id,
    },
}

/// The relief a loan gives when the borrower's harvest fails: the loan stands over to the next
/// harvest, with no charge for the year.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Relief {
    /// The crop (M14) whose assessed harvest (M15) is read and to whose next harvest the loan
    /// stands over.
    pub crop: Id,
    /// The share of a normal harvest below which relief is given, in thousandths, from 1 to 999.
    pub below: Number<u32>,
}

/// The class of a kind of loan for remission (M51).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum RemissionClass {
    /// A loan for food or seed.
    Subsistence,
    /// A loan for trade.
    Trade,
    /// A public loan, made to or by an actor.
    Public,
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
    /// money, by the step of its surplus rule that lends rather than by buying a due.
    #[must_use]
    pub fn lent_from_fund(&self, kind: &Id, fund: &Id) -> bool {
        self.sold_due().is_none()
            && matches!(
                &self.lender,
                Lender::Fund { actor_kind, fund: from } if actor_kind == kind && from == fund
            )
    }

    /// Whether actors of the kind `actor_kind` borrow under the kind.
    #[must_use]
    pub fn borrowed_by_actor(&self, kind: &Id) -> bool {
        matches!(&self.borrower, Borrower::Deficit { actor_kind } if actor_kind == kind)
    }

    /// Whether households borrow under the kind, at their recourse or by force.
    #[must_use]
    pub fn borrowed_by_households(&self) -> bool {
        matches!(
            self.borrower,
            Borrower::Recourse { .. } | Borrower::Compelled { .. }
        )
    }

    /// The due that the kind sells on the borrower's holding, if it sells one.
    #[must_use]
    pub fn sold_due(&self) -> Option<&Id> {
        match &self.charge {
            Some(LoanCharge::Due { due }) => Some(due),
            _ => None,
        }
    }

    /// Whether an actor borrows under the kind by force, from households compelled to lend, or
    /// by notes, claims on it redeemed at its fund.
    fn borrowed_by_force(&self) -> bool {
        matches!(self.lender, Lender::Compelled { .. }) || self.terms.redeemed.is_some()
    }
}

/// Whether a ladder of wants lends: it lends its surplus, or a rung puts money toward a loan
/// made.
pub(crate) fn ladder_lends(ladder: &Ladder) -> bool {
    ladder.surplus == Surplus::Lend || ladder_buys(ladder, Asset::Loan)
}

/// Whether a rung of a ladder of wants puts money toward the asset `asset`.
fn ladder_buys(ladder: &Ladder, asset: Asset) -> bool {
    ladder.rungs.iter().any(|rung| {
        matches!(
            &rung.want,
            Want::Asset { asset: wanted, .. } if *wanted == asset
        )
    })
}

/// The ladders of the class `class`, its own and its grades'.
fn ladders(class: &Class) -> impl Iterator<Item = &Ladder> {
    class.ladder.iter().chain(
        class
            .grades
            .iter()
            .filter_map(|grade| grade.ladder.as_ref()),
    )
}

/// Checks a kind of loan against the sections before it, in the order of its fields.
pub(super) fn check_loan(
    loan: &Loan,
    credit: &CreditSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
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
    if let Some(term) = &loan.term {
        check_term(loan, term, sections).map_err(|error| error.within("term"))?;
    }
    if let Some(cap) = &loan.cap {
        check_cap(loan, cap, sections).map_err(|error| error.within("cap"))?;
    }
    if let Some(id) = &loan.security {
        check_secured(loan, id, &credit.securities, sections)?;
    }
    if let Some(id) = &loan.on_default {
        check_defaulted(loan, id, credit)?;
    }
    check_limit(loan)?;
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
        Some(LoanCharge::Due { due }) => {
            if !never {
                return Err(FieldError::new(
                    "terms.due",
                    "a due sold on a holding is owed each term for ever, so the capital is never \
                     due",
                ));
            }
            check_sold_due(loan, due, sections).map_err(|error| error.within("charge"))?;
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
    if loan.redeemable {
        if !never {
            return Err(FieldError::new(
                "redeemable",
                "the loan falls due and is repaid then, so only a loan that is never due is \
                 redeemed",
            ));
        }
        if loan.sold_due().is_some() {
            return Err(FieldError::new(
                "redeemable",
                "the `charge` of the due sold says whether it may be redeemed",
            ));
        }
    }
    if let Some(repayment) = &loan.repayment {
        check_repayment(loan, repayment, sections).map_err(|error| error.within("repayment"))?;
    }
    if let Some(relief) = &loan.relief {
        check_relief(loan, relief, sections).map_err(|error| error.within("relief"))?;
    }
    if let Some(years) = &loan.refusal {
        if loan.on_default.is_none() {
            return Err(FieldError::new(
                "refusal",
                "the kind has no rule of default, so no borrower defaults to be refused",
            ));
        }
        at_least_one(years, "a number of years").map_err(|error| error.within("refusal"))?;
    }
    Ok(())
}

/// Checks who lends: declared classes, given once, that lend, or that buy rent charges for a
/// due sold; a fund whose surplus rule lends, or buys for a due sold; a fund's stock, let go in
/// loans of the kind by a stockholding rule; only a seller to a buyer; a declared occupation;
/// households compelled to lend only to an actor, by declared bands given once or by a share of
/// their money; and only households or a fund for a due sold.
fn check_lender(loan: &Loan, sections: &Sections<'_>) -> Result<(), FieldError> {
    let sells_due = loan.sold_due().is_some();
    if sells_due && !matches!(loan.lender, Lender::Households { .. } | Lender::Fund { .. }) {
        return Err(FieldError::new(
            "kind",
            "a due is bought by households or by a fund, and the lender is neither",
        ));
    }
    match &loan.lender {
        Lender::Households { classes } => {
            if classes.is_empty() {
                return Err(FieldError::new("classes", "no class lends"));
            }
            check_unique(classes, "classes")?;
            for (at, id) in classes.iter().enumerate() {
                let field = format!("classes[{at}]");
                let class = sections.society.class(id, &field)?;
                if sells_due {
                    if !ladders(class).any(|ladder| {
                        ladder_lends(ladder) || ladder_buys(ladder, Asset::RentCharge)
                    }) {
                        return Err(FieldError::new(
                            field,
                            format!(
                                "no ladder of wants of `{id}` lends its surplus or has a rung for \
                                 a loan made or a rent charge, so its households buy no due"
                            ),
                        ));
                    }
                } else if !ladders(class).any(ladder_lends) {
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
            let (step, does) = if sells_due {
                (SurplusStep::Buy {}, "buys holdings or rent charges")
            } else {
                (SurplusStep::Lend {}, "lends")
            };
            if !found.surplus.contains(&step) {
                return Err(FieldError::new(
                    "fund",
                    format!("the surplus rule of `{fund}` has no step that {does}"),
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
        Lender::Compelled { take } => {
            if !matches!(loan.borrower, Borrower::Deficit { .. }) {
                return Err(FieldError::new(
                    "kind",
                    "households are compelled to lend only to an actor that borrows under its \
                     deficit rule, and the borrower is not one",
                ));
            }
            match take {
                ForcedTake::Bands { sums } => {
                    check_band_sums(sums, sections, "no household has a band to be taken by")
                        .map_err(|error| error.within("take"))?;
                }
                ForcedTake::Balance { share } => {
                    at_least_one(share, "a share").map_err(|error| error.within("take.share"))?;
                    at_most(share, 1000, "a share").map_err(|error| error.within("take.share"))?;
                }
            }
        }
    }
    Ok(())
}

/// Checks who borrows: declared classes, given once; a buyer only from a seller, with a share
/// paid down below the whole, its goods declared, given once and none a flow good, and terms in
/// money; a declared kind of actor with a fund that has a deficit rule; and households compelled
/// to borrow only from an actor's fund or stock, by declared bands given once.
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
        Borrower::Compelled { sums } => {
            if !matches!(loan.lender, Lender::Fund { .. } | Lender::Stock { .. }) {
                return Err(FieldError::new(
                    "kind",
                    "only an actor compels households to borrow, from a fund or a stock, and the \
                     lender is neither",
                ));
            }
            check_band_sums(sums, sections, "no household has a band to be assigned by")?;
        }
    }
    Ok(())
}

/// Checks the terms of the principal: they check as any obligation's do, in money or a good,
/// with the kinds of store they deliver to declared; a stock lends a good, and a fund and
/// households compelled to lend money; the loan falls due by its terms or its term, not both and
/// not neither; and a note is redeemed at a fund of the actor that borrows.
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
    if matches!(loan.lender, Lender::Compelled { .. })
        && !matches!(terms.denomination, Denomination::Money {})
    {
        return Err(FieldError::new(
            "denomination.kind",
            "households are compelled to lend their money, so the loan is in money",
        ));
    }
    for (field, store_kind) in terms.store_kinds() {
        sections.markets.store_kind(store_kind, &field)?;
    }
    match (&terms.due, &loan.term) {
        (None, None) => {
            return Err(FieldError::new(
                "due",
                "a loan with neither a due date nor a term falls due the day it is made",
            ));
        }
        (Some(_), Some(_)) => {
            return Err(FieldError::new(
                "due",
                "the loan's term says when it falls due, so its terms do not",
            ));
        }
        _ => {}
    }
    if let Some(redeemed) = &terms.redeemed {
        let Borrower::Deficit { actor_kind } = &loan.borrower else {
            return Err(FieldError::new(
                "redeemed",
                "a note is a claim on the actor that issues it, and the borrower is not an actor",
            ));
        };
        sections
            .actors
            .fund(actor_kind, &redeemed.fund, "", "redeemed.fund")?;
    }
    Ok(())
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
            if matches!(loan.lender, Lender::Compelled { .. }) {
                return Err(FieldError::new(
                    "kind",
                    "a forced loan is the actor's debt to the households it takes from, which do \
                     not buy a life annuity",
                ));
            }
        }
    }
    Ok(())
}

/// Checks the cap: none for households compelled to borrow; bands only for households that
/// borrow at their recourse, checked as any sums by band are; and a share of income from 1 to
/// 1,000,000, for a loan in money.
fn check_cap(loan: &Loan, cap: &LoanCap, sections: &Sections<'_>) -> Result<(), FieldError> {
    if matches!(loan.borrower, Borrower::Compelled { .. }) {
        return Err(FieldError::new(
            "",
            "households compelled to borrow are assigned their sums, so the kind has no cap",
        ));
    }
    match cap {
        LoanCap::Bands { sums } => {
            if !matches!(loan.borrower, Borrower::Recourse { .. }) {
                return Err(FieldError::new(
                    "kind",
                    "only households that borrow at their recourse have a band of assessment, \
                     and the borrower is not such households",
                ));
            }
            check_band_sums(sums, sections, "no household has a band to be capped by")?;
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

/// Checks the rule of security a loan names: it is declared; an actor that borrows by force or
/// by notes gives none, nor does the seller of a due, which its holding secures, nor households
/// compelled to borrow, which are assigned their sums; only households pledge their members'
/// labour or have their body guarantee them; and an income offered is a levy that a fund of the
/// borrowing actor receives, other than the one that repays the loan.
fn check_secured(
    loan: &Loan,
    id: &Id,
    securities: &Declarations<Security>,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let security = securities.get(id.as_str()).ok_or_else(|| {
        FieldError::new("security", format!("there is no rule of security `{id}`"))
    })?;
    if loan.borrowed_by_force() {
        return Err(FieldError::new(
            "security",
            "an actor that borrows by force or by notes gives no security",
        ));
    }
    if loan.sold_due().is_some() {
        return Err(FieldError::new(
            "security",
            "a due sold is charged on the holding, which secures it",
        ));
    }
    if matches!(loan.borrower, Borrower::Compelled { .. }) {
        return Err(FieldError::new(
            "security",
            "households compelled to borrow are assigned their sums, whatever they could offer, so \
             the kind takes no security",
        ));
    }
    if !loan.borrowed_by_households()
        && let Some((at, offer)) = security.offer_of(&["labour", "guarantee"])
    {
        return Err(FieldError::new(
            "security",
            format!(
                "`{id}` offers {} at `offers[{at}]`, which only households give, and the \
                 borrower is not households",
                match offer {
                    Offer::Labour { .. } => "a member's labour",
                    _ => "a body's guarantee",
                }
            ),
        ));
    }
    for (at, offer) in security.offers.iter().enumerate() {
        let Offer::Income { levy } = offer else {
            continue;
        };
        let Borrower::Deficit { actor_kind } = &loan.borrower else {
            return Err(FieldError::new(
                "security",
                format!(
                    "`{id}` offers a levy's receipts at `offers[{at}]`, and the borrower is not \
                     an actor that receives levies"
                ),
            ));
        };
        let kind = sections.actors.actor_kind(actor_kind, "")?;
        let receives = kind.funds.iter().any(|fund| {
            fund.revenues.iter().any(
                |revenue| matches!(revenue, Revenue::Levy { levy: named, .. } if named == levy),
            )
        });
        if !receives {
            return Err(FieldError::new(
                "security",
                format!(
                    "`{id}` offers the receipts of `{levy}` at `offers[{at}]`, which no fund of \
                     `{actor_kind}` receives"
                ),
            ));
        }
        if matches!(&loan.repayment, Some(Repayment::Income { levy: repaid }) if repaid == levy) {
            return Err(FieldError::new(
                "security",
                format!(
                    "`{id}` offers the receipts of `{levy}` at `offers[{at}]`, which already \
                     repay the loan"
                ),
            ));
        }
    }
    Ok(())
}

/// Checks the rule of default a loan names: it is declared; a delay in terms is for a loan with a
/// periodic charge, whose dates are its terms; guarantors pay only where the loan's security
/// offers a guarantee or sureties, and a pledge is kept only where it offers one; only households
/// are taken into service; no loan is a dwelling's rent, for which a tenant is evicted; and a
/// holding handed to the creditor for a term of redemption is kept if it is not redeemed.
fn check_defaulted(loan: &Loan, id: &Id, credit: &CreditSection) -> Result<(), FieldError> {
    let rule = credit
        .defaults
        .get(id.as_str())
        .ok_or_else(|| FieldError::new("default", format!("there is no rule of default `{id}`")))?;
    let security = loan
        .security
        .as_ref()
        .and_then(|security| credit.securities.get(security.as_str()));
    let refused = |message: String| Err(FieldError::new("default", message));
    if matches!(rule.after, DefaultAfter::Terms { .. })
        && !matches!(loan.charge, Some(LoanCharge::Periodic { .. }))
    {
        return refused(format!(
            "`{id}` counts terms left unpaid, and the loan has no periodic charge whose dates are \
             its terms"
        ));
    }
    if let Some((at, _)) = rule.step_of(&["guarantors"])
        && security.is_none_or(|security| security.offer_of(&["guarantee", "sureties"]).is_none())
    {
        return refused(format!(
            "`{id}` calls on guarantors at `steps[{at}]`, and the loan's security offers none"
        ));
    }
    if let Some((at, _)) = rule.step_of(&["keep"])
        && !security.is_some_and(Security::offers_pledge)
    {
        return refused(format!(
            "`{id}` keeps the pledge at `steps[{at}]`, and the loan's security offers no pledge"
        ));
    }
    if let Some((at, _)) = rule.step_of(&["service"])
        && !loan.borrowed_by_households()
    {
        return refused(format!(
            "`{id}` takes a person into service at `steps[{at}]`, and the borrower is not \
             households"
        ));
    }
    if let Some((at, _)) = rule.step_of(&["eviction"]) {
        return refused(format!(
            "`{id}` evicts at `steps[{at}]`, which is for a dwelling's rent, and a loan is not \
             rent"
        ));
    }
    if security.is_some_and(Security::redeemable_within_term) && rule.step_of(&["keep"]).is_none() {
        return refused(format!(
            "the loan's security hands a holding over to be redeemed within a term, and `{id}` \
             does not keep it when it is not"
        ));
    }
    Ok(())
}

/// Checks sums by band, at the field `sums`: at least one, each a declared band given once, with
/// an amount of at least 1. `consequence` says what follows if there are no bands.
fn check_band_sums(
    sums: &[BandSum],
    sections: &Sections<'_>,
    consequence: &str,
) -> Result<(), FieldError> {
    if sums.is_empty() {
        return Err(FieldError::new("sums", "it gives no sum"));
    }
    for (at, sum) in sums.iter().enumerate() {
        let field = format!("sums[{at}]");
        sections
            .holdings
            .check_band(&sum.band, &format!("{field}.band"), consequence)?;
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
    Ok(())
}

/// Checks the limit: given exactly where an actor lends or borrows by force or issues notes; a
/// yearly bound exactly where it borrows; and each bound from 1 to 1,000,000.
fn check_limit(loan: &Loan) -> Result<(), FieldError> {
    let borrows = loan.borrowed_by_force();
    let lends = matches!(loan.borrower, Borrower::Compelled { .. });
    let Some(limit) = &loan.limit else {
        if borrows || lends {
            return Err(FieldError::new(
                "limit",
                "an actor lends or borrows by force, or issues notes, within a limit, and the \
                 kind gives none",
            ));
        }
        return Ok(());
    };
    if !borrows && !lends {
        return Err(FieldError::new(
            "limit",
            "no actor lends or borrows by force under the kind or issues notes under it, so it \
             has no limit",
        ));
    }
    match (&limit.yearly, borrows) {
        (None, true) => {
            return Err(FieldError::new(
                "limit",
                "what an actor borrows by force or by notes is bounded in each year, and the \
                 limit gives no yearly bound",
            ));
        }
        (Some(_), false) => {
            return Err(FieldError::new(
                "limit.yearly",
                "what an actor lends by force is bounded by its fund, not in each year",
            ));
        }
        (Some(yearly), true) => {
            check_share(yearly).map_err(|error| error.within("limit.yearly"))?;
        }
        (None, false) => {}
    }
    check_share(&limit.outstanding).map_err(|error| error.within("limit.outstanding"))
}

/// Checks a due sold on a holding: sold by households at their recourse or an actor under its
/// deficit rule, which hold holdings; a declared due that is a charge created by sale, charged
/// on single holdings, owed in the loan's denomination and paid to the lender.
fn check_sold_due(loan: &Loan, due: &Id, sections: &Sections<'_>) -> Result<(), FieldError> {
    if !matches!(
        loan.borrower,
        Borrower::Recourse { .. } | Borrower::Deficit { .. }
    ) {
        return Err(FieldError::new(
            "kind",
            "a due is sold by the holder of a holding, households at their recourse or an actor \
             under its deficit rule, and the borrower is neither",
        ));
    }
    let levy = sections.levies.levy(due, "due")?;
    let LevyBase::Due(base) = &levy.base else {
        return Err(FieldError::new("due", format!("`{due}` is not a due")));
    };
    if base.charge.is_none() {
        return Err(FieldError::new(
            "due",
            format!("`{due}` is not a charge created by sale, which gives its years' purchase"),
        ));
    }
    if base.tenure.is_some() {
        return Err(FieldError::new(
            "due",
            format!(
                "`{due}` is charged on every holding of a tenure, and a charge sold falls on the \
                 one holding it is sold on"
            ),
        ));
    }
    if levy.terms.denomination != loan.terms.denomination {
        return Err(FieldError::new(
            "due",
            format!(
                "`{due}` is not owed in the loan's denomination, in which its years' purchase is \
                 paid"
            ),
        ));
    }
    let paid = match (&loan.lender, &levy.payee) {
        (Lender::Households { .. }, Some(LevyPayee::Household {})) => true,
        (Lender::Fund { actor_kind, .. }, None) => levy.actor_kind.as_ref() == Some(actor_kind),
        _ => false,
    };
    if !paid {
        return Err(FieldError::new(
            "due",
            format!("`{due}` is not paid to the lender, who buys it"),
        ));
    }
    if let Lender::Fund { actor_kind, fund } = &loan.lender {
        let found = sections.actors.fund(actor_kind, fund, "", "")?;
        let receives = found
            .revenues
            .iter()
            .any(|revenue| matches!(revenue, Revenue::Levy { levy, .. } if levy == due));
        if !receives {
            return Err(FieldError::new(
                "due",
                format!("`{due}` is not a revenue of `{fund}`, the fund that buys it"),
            ));
        }
    }
    Ok(())
}

/// Checks the repayment: days of labour only from households, of a declared labour group, at a
/// day rate into the loan's denomination, owed under some labour obligation that arises from
/// the kind; and an income only from an actor, a declared levy that a fund of its kind receives.
fn check_repayment(
    loan: &Loan,
    repayment: &Repayment,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    match repayment {
        Repayment::Labour { group, rate } => {
            if !loan.borrowed_by_households() {
                return Err(FieldError::new(
                    "kind",
                    "only households serve days, and the borrower is not households",
                ));
            }
            sections.work.labour_group(group, "group")?;
            check_conversion(
                &Denomination::Labour {
                    group: group.clone(),
                },
                &loan.terms.denomination,
                rate,
                sections.terms,
            )
            .map_err(|error| error.within("rate"))?;
            let owed = sections.work.labour_obligations.iter().any(|obligation| {
                matches!(&obligation.source, LabourSource::Loan { loan: named } if *named == loan.id)
            });
            if !owed {
                return Err(FieldError::new(
                    "kind",
                    "no labour obligation arises from the kind, so no days are owed for it",
                ));
            }
        }
        Repayment::Income { levy } => {
            let Borrower::Deficit { actor_kind } = &loan.borrower else {
                return Err(FieldError::new(
                    "kind",
                    "only an actor has a levy's receipts to assign, and the borrower is not an \
                     actor",
                ));
            };
            let found = sections.levies.levy(levy, "levy")?;
            let kind = sections.actors.actor_kind(actor_kind, "")?;
            let receives = kind.funds.iter().any(|fund| {
                fund.revenues.iter().any(
                    |revenue| matches!(revenue, Revenue::Levy { levy: named, .. } if named == levy),
                )
            });
            if !receives {
                return Err(FieldError::new(
                    "levy",
                    format!(
                        "no fund of `{actor_kind}` receives `{levy}`, so its receipts are not the \
                         borrower's to assign"
                    ),
                ));
            }
            if found.terms.denomination != loan.terms.denomination {
                return Err(FieldError::new(
                    "levy",
                    format!(
                        "`{levy}` is not owed in the loan's denomination, so its receipts do not \
                         repay the loan"
                    ),
                ));
            }
        }
    }
    Ok(())
}

/// Checks the relief: only for households, whose land has a harvest; only for a loan that falls
/// due by a date in its terms, which can stand over to the next harvest; a declared crop; and a
/// share from 1 to 999.
fn check_relief(loan: &Loan, relief: &Relief, sections: &Sections<'_>) -> Result<(), FieldError> {
    if !loan.borrowed_by_households() {
        return Err(FieldError::new(
            "",
            "only households' land has a harvest to assess, and the borrower is not households",
        ));
    }
    if !matches!(loan.terms.due, Some(Due::Date(_))) {
        return Err(FieldError::new(
            "",
            "the loan does not fall due by a date in its terms, so it has no date to stand over",
        ));
    }
    sections.production.crop(&relief.crop, "crop")?;
    at_least_one(&relief.below, "a share").map_err(|error| error.within("below"))?;
    at_most(&relief.below, 999, "a share").map_err(|error| error.within("below"))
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
