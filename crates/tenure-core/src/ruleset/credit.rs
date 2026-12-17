//! Credit and deficit (mechanisms M48 to M51): the kinds of loan (M48), each with its lender and
//! borrower, by choice or by force, how near they must be, what is lent and in which
//! denomination, the cap on a loan and the limit on an actor's forced loans and notes, its term,
//! its charge, which may be a due sold on a holding, how it is repaid, its relief, its class for
//! remission and the years for which a lender refuses a defaulter.
//! `docs/specs/ruleset.md` specifies the encoding.
//!
//! The section is checked after the section of levies and transfers, so the kinds of loan that
//! earlier sections name or need are resolved against it in the final pass, by the `resolve_`
//! methods of [`CreditSection`].

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::actors::{ActorKind, ActorsSection, Purpose, Revenue, SurplusStep};
use super::holdings::HoldingsSection;
use super::levies::{LeviesSection, LevyBase, channels};
use super::markets::{Channel, MarketsSection, Owner, StockRule};
use super::mechanisms::Declarations;
use super::money::{ClaimBuyer, MoneySection};
use super::obligation::{Denomination, TermsContext};
use super::production::ProductionSection;
use super::society::{SocietySection, Surplus, Want};
use super::work::{Creditor, LabourSource, WorkSection};
use crate::document::Id;

mod loan;

pub use loan::{
    Borrower, ForcedTake, Lender, Loan, LoanCap, LoanCharge, LoanLimit, LoanReach, LoanTerm,
    OverdueCharge, Relief, RemissionClass, Repayment, ShipmentLoss,
};

/// The section's kinds of loan (M48).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreditSection {
    /// The kinds of loan (M48): money or goods handed over now against a return later.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub loans: Declarations<Loan>,
}

/// The sections checked before credit and deficit that its checks read.
pub(super) struct Sections<'a> {
    pub terms: &'a TermsContext<'a>,
    pub production: &'a ProductionSection,
    pub markets: &'a MarketsSection,
    pub society: &'a SocietySection,
    pub work: &'a WorkSection,
    pub actors: &'a ActorsSection,
    pub holdings: &'a HoldingsSection,
    pub levies: &'a LeviesSection,
}

impl CreditSection {
    /// The declared kind of loan `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No kind of loan is declared with the identifier `id`.
    pub fn loan(&self, id: &Id, field: &str) -> Result<&Loan, FieldError> {
        self.loans
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no kind of loan `{id}`")))
    }

    /// Checks the section against the sections checked before it: the kinds of actor and funds
    /// of the section of corporate actors that lend, borrow, buy dues, redeem notes and receive
    /// the levies that repay loans; the classes and ladders of wants of the section of society
    /// whose households lend and borrow; the occupations, labour groups and labour obligations
    /// of the section of work whose dealers lend and in whose days loans are repaid; the
    /// stockholding rules, kinds of store and consignments of the section of markets that stocks
    /// lend through, terms deliver to and terms fall due on; the bands of the assessment of the
    /// section of holdings that caps and forced loans read; the levies of the section of levies
    /// and transfers on whose dates terms fall due, that are sold as dues and that repay loans;
    /// the crops of the section of production that dates and relief name; and the calendar,
    /// switches, money and goods that terms, dates, day rates and buyers' goods name.
    ///
    /// # Errors
    ///
    /// The first field of a kind of loan, in the order of its fields, that breaks a rule, with
    /// its path from the top of the file.
    pub(super) fn validate(&self, sections: &Sections<'_>) -> Result<(), FieldError> {
        for loan in &self.loans {
            loan::check_loan(loan, sections)
                .map_err(|error| error.within(&format!("loans[{}]", loan.id)))?;
        }
        Ok(())
    }

    /// Resolves the lenders whom `money.json` lets buy claims: some kind of loan is declared.
    ///
    /// # Errors
    ///
    /// The first buyer of claims that is the lenders where no kind of loan is declared, with its
    /// path from the top of `money.json`.
    pub fn resolve_money(&self, money: &MoneySection) -> Result<(), FieldError> {
        let Some(obligations) = &money.obligations else {
            return Ok(());
        };
        for (at, buyer) in obligations.claims.buyers.iter().enumerate() {
            if *buyer == (ClaimBuyer::Lenders {}) && self.loans.is_empty() {
                return Err(FieldError::new(
                    format!("obligations.claims.buyers[{at}].kind"),
                    "no kind of loan is declared, so there are no lenders to buy claims",
                ));
            }
        }
        Ok(())
    }

    /// Resolves the kinds of loan to which the stockholding rules of `markets.json` let stock go:
    /// each is declared, is lent by the rule's owner, a fund from its stock or a class's
    /// households, and is of the rule's good.
    ///
    /// # Errors
    ///
    /// The first kind of loan that is not declared or that the rule cannot lend, with its path
    /// from the top of `markets.json`.
    pub fn resolve_markets(&self, markets: &MarketsSection) -> Result<(), FieldError> {
        let rules = markets
            .stockholding
            .as_ref()
            .map(|stockholding| &stockholding.rules);
        for rule in rules.into_iter().flatten() {
            let Some(channel) = &rule.channel else {
                continue;
            };
            for (suffix, channel) in channels(channel) {
                let Channel::Loan { loan } = channel else {
                    continue;
                };
                self.resolve_channel(rule, loan).map_err(|error| {
                    error.within(&format!(
                        "stockholding.rules[{}].channel{suffix}.loan",
                        rule.id
                    ))
                })?;
            }
        }
        Ok(())
    }

    /// Resolves the kind of loan `loan` to which the stockholding rule `rule` lets stock go.
    fn resolve_channel(&self, rule: &StockRule, loan: &Id) -> Result<(), FieldError> {
        let found = self.loan(loan, "")?;
        let lent = match &rule.owner {
            Owner::Fund { actor_kind, fund } => matches!(
                &found.lender,
                Lender::Stock { actor_kind: kind, fund: from } if kind == actor_kind && from == fund
            ),
            Owner::Class { class } => found.lent_by_class(class),
            Owner::Establishment { .. } | Owner::RuralUnit {} => {
                return Err(FieldError::new(
                    "",
                    "only households and funds lend from stock, and the rule's owner is neither",
                ));
            }
        };
        if !lent {
            return Err(FieldError::new(
                "",
                format!("`{loan}` is not lent by the rule's owner"),
            ));
        }
        let same = matches!(
            (&found.terms.denomination, &rule.good),
            (Denomination::Good { good }, Some(ruled)) if good == ruled
        );
        if !same {
            return Err(FieldError::new(
                "",
                format!("`{loan}` is not a loan of the good that the rule lets go"),
            ));
        }
        Ok(())
    }

    /// Resolves the classes of `society.json` whose ladders of wants lend, by their surplus or a
    /// rung for a loan made: some kind of loan is lent by the class's households.
    ///
    /// # Errors
    ///
    /// The first ladder that lends for a class whose households lend under no kind of loan, with
    /// its path from the top of `society.json`.
    pub fn resolve_society(&self, society: &SocietySection) -> Result<(), FieldError> {
        for class in &society.classes {
            if self.loans.iter().any(|loan| loan.lent_by_class(&class.id)) {
                continue;
            }
            let ladders = class
                .ladder
                .iter()
                .map(|ladder| ("ladder".to_owned(), ladder))
                .chain(class.grades.iter().filter_map(|grade| {
                    grade
                        .ladder
                        .as_ref()
                        .map(|ladder| (format!("grades[{}].ladder", grade.id), ladder))
                }));
            for (path, ladder) in ladders {
                let field = if ladder.surplus == Surplus::Lend {
                    Some(format!("{path}.surplus"))
                } else {
                    ladder.rungs.iter().find_map(|rung| {
                        matches!(
                            rung.want,
                            Want::Asset {
                                asset: super::society::Asset::Loan,
                                ..
                            }
                        )
                        .then(|| format!("{path}.rungs[{}].want.asset", rung.id))
                    })
                };
                if let Some(field) = field {
                    return Err(FieldError::new(
                        field,
                        format!("no kind of loan is lent by households of `{}`", class.id),
                    )
                    .within(&format!("classes[{}]", class.id)));
                }
            }
        }
        Ok(())
    }

    /// Resolves the kinds of loan that the labour obligations of `work.json` arise from: each is
    /// declared, is borrowed by households, which owe the days, is repaid in days of labour, and
    /// is lent by the obligation's creditor: a household for households or a dealer that lend,
    /// and an actor of the lender's kind for a fund or a stock that lends; and the obligation's
    /// days are of the labour group in which the loan is repaid.
    ///
    /// # Errors
    ///
    /// The first kind of loan that is not declared, is not borrowed by households, is not repaid
    /// in days of labour, or is not lent by the obligation's creditor, or the first obligation
    /// whose days are not of the loan's labour group, with its path from the top of `work.json`.
    pub fn resolve_work(&self, work: &WorkSection) -> Result<(), FieldError> {
        for obligation in &work.labour_obligations {
            let LabourSource::Loan { loan } = &obligation.source else {
                continue;
            };
            let within =
                |error: FieldError| error.within(&format!("labour_obligations[{}]", obligation.id));
            let found = self.loan(loan, "source.loan").map_err(within)?;
            if !found.borrowed_by_households() {
                return Err(within(FieldError::new(
                    "source.loan",
                    format!(
                        "`{loan}` is not borrowed by households, so no household owes days for it"
                    ),
                )));
            }
            let Some(Repayment::Labour { group, .. }) = &found.repayment else {
                return Err(within(FieldError::new(
                    "source.loan",
                    format!("`{loan}` is not repaid in days of labour"),
                )));
            };
            let lent = match (&found.lender, &obligation.creditor) {
                (Lender::Households { .. } | Lender::Dealer { .. }, Creditor::Household {}) => true,
                (
                    Lender::Fund { actor_kind, .. } | Lender::Stock { actor_kind, .. },
                    Creditor::Actor {
                        actor_kind: creditor,
                    },
                ) => actor_kind == creditor,
                _ => false,
            };
            if !lent {
                return Err(within(FieldError::new(
                    "creditor",
                    format!("the creditor does not lend `{loan}`, so the days are not owed to it"),
                )));
            }
            let days = Denomination::Labour {
                group: group.clone(),
            };
            match &obligation.terms {
                Some(terms) if terms.denomination == days => {}
                Some(_) => {
                    return Err(within(FieldError::new(
                        "terms.denomination",
                        format!("`{loan}` is repaid in days of `{group}`, and these days are not"),
                    )));
                }
                None => {
                    return Err(within(FieldError::new(
                        "keep",
                        format!(
                            "`{loan}` is repaid in days of labour, and a duty of keep owes none"
                        ),
                    )));
                }
            }
        }
        Ok(())
    }

    /// Resolves the dues of `levies.json` that are charges created by sale: each is sold under
    /// some kind of loan.
    ///
    /// # Errors
    ///
    /// The first due created by sale that no kind of loan sells, with its path from the top of
    /// `levies.json`.
    pub fn resolve_levies(&self, levies: &LeviesSection) -> Result<(), FieldError> {
        for levy in &levies.levies {
            let LevyBase::Due(due) = &levy.base else {
                continue;
            };
            if due.charge.is_some()
                && !self
                    .loans
                    .iter()
                    .any(|loan| loan.sold_due() == Some(&levy.id))
            {
                return Err(FieldError::new(
                    format!("levies[{}].base.charge", levy.id),
                    format!("no kind of loan sells `{}`, so nothing creates it", levy.id),
                ));
            }
        }
        Ok(())
    }

    /// Resolves the kinds of loan that the funds of `actors.json` name and need: the charges on
    /// loans that a fund receives are on loans that its kind of actor lends; the debt that a
    /// charge services is on loans that its kind borrows, neither on a kind that sells a due,
    /// which is received and paid as a levy; and a fund whose surplus rule lends lends under some
    /// kind of loan.
    ///
    /// # Errors
    ///
    /// The first kind of loan that is not declared, sells a due, or is not lent or borrowed by the
    /// fund's kind of actor, or the first step that lends from a fund that no kind of loan lends from, with
    /// its path from the top of `actors.json`.
    pub fn resolve_actors(&self, actors: &ActorsSection) -> Result<(), FieldError> {
        for kind in &actors.actors {
            self.resolve_funds(kind)
                .map_err(|error| error.within(&format!("actors[{}]", kind.id)))?;
        }
        Ok(())
    }

    /// Resolves the kinds of loan that the funds of the kind of actor `kind` name and need.
    fn resolve_funds(&self, kind: &ActorKind) -> Result<(), FieldError> {
        for fund in &kind.funds {
            for (at, revenue) in fund.revenues.iter().enumerate() {
                let Revenue::Loans { loan } = revenue else {
                    continue;
                };
                let field = format!("funds[{}].revenues[{at}].loan", fund.id);
                let found = self.loan(loan, &field)?;
                if found.sold_due().is_some() {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "`{loan}` sells a due, which is received as a levy, not as charges on a loan"
                        ),
                    ));
                }
                if !found.lent_by_actor(&kind.id) {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "`{loan}` is not lent by actors of the kind `{}`, so they receive no \
                             charges on it",
                            kind.id
                        ),
                    ));
                }
            }
            for charge in &fund.charges {
                let Purpose::Debt { loan } = &charge.purpose else {
                    continue;
                };
                let field = format!("funds[{}].charges[{}].purpose.loan", fund.id, charge.id);
                let found = self.loan(loan, &field)?;
                if found.sold_due().is_some() {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "`{loan}` sells a due, which is paid as a levy, not as debt on a loan"
                        ),
                    ));
                }
                if !found.borrowed_by_actor(&kind.id) {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "`{loan}` is not borrowed by actors of the kind `{}`, so they owe no \
                             debt on it",
                            kind.id
                        ),
                    ));
                }
            }
            for (at, step) in fund.surplus.iter().enumerate() {
                if *step == (SurplusStep::Lend {})
                    && !self
                        .loans
                        .iter()
                        .any(|loan| loan.lent_from_fund(&kind.id, &fund.id))
                {
                    return Err(FieldError::new(
                        format!("funds[{}].surplus[{at}].kind", fund.id),
                        format!(
                            "no kind of loan is lent from the fund by actors of the kind `{}`",
                            kind.id
                        ),
                    ));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
