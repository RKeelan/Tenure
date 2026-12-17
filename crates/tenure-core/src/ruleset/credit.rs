//! Credit and deficit (mechanisms M48 to M51): the rules of security (M49), each the securities a
//! debtor offers in order; the rules of default (M49), each when a debtor is in default and the
//! steps a creditor then takes; the kinds of loan (M48), each with its lender and borrower, by
//! choice or by force, how near they must be, what is lent and in which denomination, the cap on
//! a loan, its security and default and the limit on an actor's forced loans and notes, its
//! term, its charge, which may be a due sold on a holding, how it is repaid, its relief, its
//! class for remission and the years for which a lender refuses a defaulter; the recourse lists
//! (M50), each the steps that the households of classes take, in order, when short of food or
//! money; the deficit rules (M50), each the steps that a fund of a kind of actor takes, in order,
//! when it cannot meet its charges; and the acts of remission (M51), each what an actor's act
//! strikes out and undoes, and what prompts it. `docs/specs/ruleset.md` specifies the encoding.
//!
//! The section is checked after the section of levies and transfers, so the kinds of loan, rules
//! of security, default and deficit, acts of remission and steps of recourse that earlier
//! sections name or need are resolved against it in the final pass, by the `resolve_` methods of
//! [`CreditSection`].

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::actors::{ActorKind, ActorsSection, Purpose, Revenue, SurplusStep};
use super::holdings::{Bearer, HoldingsSection, ObjectKind, Tenure, may_be_granted};
use super::levies::{
    Collection, FarmDebt, LeviesSection, LevyBase, LevyDue, LevyOccasion, Remission, channels,
};
use super::markets::{Channel, MarketsSection, Owner, StockRule};
use super::mechanisms::Declarations;
use super::money::{ClaimBuyer, MoneySection};
use super::obligation::{Denomination, TermsContext};
use super::production::ProductionSection;
use super::society::{Entry, Power, Prompt, SocietySection, Surplus, Want};
use super::switch::{Switched, Switches, TriggerCondition};
use super::work::{Creditor, LabourSource, WorkSection};
use crate::document::Id;

mod defaults;
mod deficit;
mod loan;
mod recourse;
mod remission;
mod security;

pub use defaults::{DefaultAfter, DefaultRule, DefaultStep};
pub use deficit::{DeficitRule, DeficitStep};
pub use loan::{
    Borrower, ForcedTake, Lender, Loan, LoanCap, LoanCharge, LoanLimit, LoanReach, LoanTerm,
    OverdueCharge, Relief, RemissionClass, Repayment, ShipmentLoss,
};
pub use recourse::{ObligationKind, Recourse, RecourseStep, RecourseThreshold, STEPS};
pub use remission::{ActPrompt, RemissionAct, Returned, VoidedLoans};
pub use security::{Offer, Security};

/// The section's rules of security and default (M49), kinds of loan (M48), households' recourse
/// lists and funds' deficit rules (M50), and acts of remission (M51).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreditSection {
    /// The rules of security (M49): what a debtor offers to stand behind an obligation.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub securities: Declarations<Security>,
    /// The rules of default (M49): when a debtor is in default, and what the creditor does then.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub defaults: Declarations<DefaultRule>,
    /// The kinds of loan (M48): money or goods handed over now against a return later.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub loans: Declarations<Loan>,
    /// The recourse lists of households (M50): the steps that the households of classes take,
    /// in order, when short of food or money. A class with none takes the design's own steps,
    /// arrears and then leaving.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub recourse: Declarations<Recourse>,
    /// The deficit rules of funds (M50): the steps that a fund of a kind of actor takes, in
    /// order, when it cannot meet its charges.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub deficits: Declarations<DeficitRule>,
    /// The acts of remission (M51): what an actor's act strikes out in its jurisdiction, and what
    /// it undoes of what default has done.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub acts: Declarations<RemissionAct>,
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
    /// of the section of corporate actors that lend, borrow, buy dues, redeem notes, receive the
    /// levies that repay and secure loans, and guarantee their members; the classes, ladders of
    /// wants, statuses and bonds of the section of society whose households lend, borrow and
    /// follow recourse lists and whose persons are pledged and sold; the occupations, labour
    /// groups, terms of hire and labour obligations of the section of work whose dealers lend, in
    /// whose days loans are repaid and under which households send members into service; the
    /// stockholding rules, kinds of store and consignments of the section of markets that stocks
    /// lend through, that households draw on and sell at recourse, that terms deliver to and that
    /// terms fall due on; the tenures and the bands of the assessment of the section of holdings
    /// whose holdings are pledged and sold and that caps and forced loans read; the levies of the
    /// section of levies and transfers on whose dates terms fall due, that are sold as dues and
    /// that repay and secure loans; the crops of the section of production that dates, relief
    /// and securities name; and the calendar, switches, money and goods that terms, dates, day
    /// rates, buyers' goods and pawns name. A deficit rule also names the funds of its kind of
    /// actor that it borrows from, the rate tables it raises, the levies it lays and the statuses
    /// it sells; and an act of remission names the kind of actor that proclaims it, the switches
    /// that prompt it, the statuses it covers, the levies whose arrears or terms it remits and the
    /// bonds it releases, with the transitions by which their persons go free.
    ///
    /// # Errors
    ///
    /// The first field of a rule of security, then of a rule of default, then of a kind of loan,
    /// then of a recourse list, then of a deficit rule, and then of an act of remission, in the
    /// order of its fields, that breaks a rule, a recourse list's class that an earlier list
    /// names being one; then the first kind of loan borrowed at recourse or under a deficit rule
    /// that no list or rule of its borrower names; each with its path from the top of the file.
    pub(super) fn validate(&self, sections: &Sections<'_>) -> Result<(), FieldError> {
        for security in &self.securities {
            security::check_security(security, sections)
                .map_err(|error| error.within(&format!("securities[{}]", security.id)))?;
        }
        for rule in &self.defaults {
            defaults::check_default(rule, sections)
                .map_err(|error| error.within(&format!("defaults[{}]", rule.id)))?;
        }
        for loan in &self.loans {
            loan::check_loan(loan, self, sections)
                .map_err(|error| error.within(&format!("loans[{}]", loan.id)))?;
        }
        for list in &self.recourse {
            recourse::check_recourse(list, self, sections)
                .map_err(|error| error.within(&format!("recourse[{}]", list.id)))?;
            for (at, class) in list.classes.iter().enumerate() {
                if let Some(other) = self.recourse_of(class)
                    && other.id != list.id
                {
                    return Err(FieldError::new(
                        format!("recourse[{}].classes[{at}]", list.id),
                        format!("`{class}` follows the recourse list `{}` already", other.id),
                    ));
                }
            }
        }
        for rule in &self.deficits {
            deficit::check_deficit(rule, self, sections)
                .map_err(|error| error.within(&format!("deficits[{}]", rule.id)))?;
        }
        for act in &self.acts {
            remission::check_act(act, self, sections)
                .map_err(|error| error.within(&format!("acts[{}]", act.id)))?;
        }
        for loan in &self.loans {
            let tied = match &loan.borrower {
                Borrower::Recourse { classes } => {
                    for (at, class) in classes.iter().enumerate() {
                        if !self
                            .recourse_of(class)
                            .is_some_and(|list| list.borrows_under(&loan.id))
                        {
                            return Err(FieldError::new(
                                format!("loans[{}].borrower.classes[{at}]", loan.id),
                                format!(
                                    "the recourse of `{class}` has no `borrow` or `pledge` step \
                                     that names `{}`, so its households never borrow under it",
                                    loan.id
                                ),
                            ));
                        }
                    }
                    true
                }
                Borrower::Deficit { actor_kind } => self
                    .deficits
                    .iter()
                    .any(|rule| rule.actor_kind == *actor_kind && rule.borrows_under(&loan.id)),
                _ => true,
            };
            if !tied {
                return Err(FieldError::new(
                    format!("loans[{}].borrower.actor_kind", loan.id),
                    format!(
                        "no deficit rule of the borrower's kind of actor has a `borrow` step that \
                         names `{}`, so it never borrows under it",
                        loan.id
                    ),
                ));
            }
        }
        Ok(())
    }

    /// The recourse list that the households of the class `class` follow, the first that names
    /// it, if any does.
    #[must_use]
    pub fn recourse_of(&self, class: &Id) -> Option<&Recourse> {
        self.recourse
            .iter()
            .find(|list| list.classes.contains(class))
    }

    /// Resolves the deficit rules against the funds of `actors.json` that follow them, once every
    /// section is loaded: some fund follows each rule, and each fund that follows a rule with a
    /// `stock` step owns stock under a stockholding rule of `markets.json` that sells at recourse.
    ///
    /// # Errors
    ///
    /// The first deficit rule that no fund follows, or `stock` step that a fund following the rule
    /// cannot take, with its path from the top of `credit.json`.
    pub fn resolve_deficits(
        &self,
        markets: &MarketsSection,
        actors: &ActorsSection,
    ) -> Result<(), FieldError> {
        for rule in &self.deficits {
            deficit::resolve_deficit(rule, markets, actors)
                .map_err(|error| error.within(&format!("deficits[{}]", rule.id)))?;
        }
        Ok(())
    }

    /// Resolves the steps of recourse that the switches' triggers in `time.json` count households
    /// at: each is a kind of step, and one that some recourse list has, or `arrears` or `leave`,
    /// which every household takes, or `service`, a member in service for a debt, where some rule
    /// of default has a `service` step.
    ///
    /// # Errors
    ///
    /// The first step that is no kind of step or that no household takes, with its path from the
    /// top of `time.json`.
    pub fn resolve_time(&self, switches: &Switches) -> Result<(), FieldError> {
        for switch in switches {
            for trigger in &switch.triggers {
                let TriggerCondition::Recourse { step, .. } = &trigger.condition else {
                    continue;
                };
                let field = format!(
                    "switches[{}].triggers[{}].condition.step",
                    switch.id, trigger.id
                );
                if step.as_str() == "service" {
                    if !self
                        .defaults
                        .iter()
                        .any(|rule| rule.step_of(&["service"]).is_some())
                    {
                        return Err(FieldError::new(
                            field,
                            "no rule of default has a `service` step, so no household has a \
                             member in service for a debt",
                        ));
                    }
                    continue;
                }
                if !STEPS.contains(&step.as_str()) {
                    return Err(FieldError::new(
                        field,
                        format!("there is no step of recourse `{step}`"),
                    ));
                }
                if !matches!(step.as_str(), "arrears" | "leave")
                    && !self
                        .recourse
                        .iter()
                        .any(|list| list.has_step(step.as_str()))
                {
                    return Err(FieldError::new(
                        field,
                        format!("no recourse list has a `{step}` step, so no household is at it"),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Resolves the lenders whom `money.json` lets buy claims: some kind of loan is declared; and
    /// the rates that a poster may revise, within their bounds: some deficit rule of the
    /// poster's kind of actor raises the table's rates.
    ///
    /// # Errors
    ///
    /// The first buyer of claims that is the lenders where no kind of loan is declared, or the
    /// first entry with bounds whose table no deficit rule raises, with its path from the top of
    /// `money.json`.
    pub fn resolve_money(&self, money: &MoneySection) -> Result<(), FieldError> {
        if let Some(obligations) = &money.obligations {
            for (at, buyer) in obligations.claims.buyers.iter().enumerate() {
                if *buyer == (ClaimBuyer::Lenders {}) && self.loans.is_empty() {
                    return Err(FieldError::new(
                        format!("obligations.claims.buyers[{at}].kind"),
                        "no kind of loan is declared, so there are no lenders to buy claims",
                    ));
                }
            }
        }
        for table in &money.rate_tables.tables {
            let Some(at) = table
                .entries
                .iter()
                .position(|entry| entry.bounds.is_some())
            else {
                continue;
            };
            let raised = self.deficits.iter().any(|rule| {
                table.posted_by.as_ref() == Some(&rule.actor_kind) && rule.raises(&table.id)
            });
            if !raised {
                return Err(FieldError::new(
                    format!("rate_tables.tables[{}].entries[{at}].bounds", table.id),
                    "no deficit rule of the poster has a `rates` step that names the table, so \
                     its rates are never revised",
                ));
            }
        }
        Ok(())
    }

    /// Resolves the stockholding rules of `markets.json`: one under which a class's households
    /// sell stock at recourse is for a class whose recourse list has a `stock` step, and one under
    /// which a fund sells stock at recourse is for a fund whose deficit rule has one; and the kind
    /// of loan to which one lets stock go is declared, is lent by the rule's owner, a fund from
    /// its stock or a class's households, and is of the rule's good.
    ///
    /// # Errors
    ///
    /// The first rule that sells at recourse for a class or fund with no `stock` step, or kind of
    /// loan that is not declared or that the rule cannot lend, with its path from the top of
    /// `markets.json`.
    pub fn resolve_markets(
        &self,
        markets: &MarketsSection,
        actors: &ActorsSection,
    ) -> Result<(), FieldError> {
        let rules = markets
            .stockholding
            .as_ref()
            .map(|stockholding| &stockholding.rules);
        for rule in rules.into_iter().flatten() {
            if let Owner::Class { class } = &rule.owner
                && rule.recourse
                && !self
                    .recourse_of(class)
                    .is_some_and(|list| list.has_step("stock"))
            {
                return Err(FieldError::new(
                    format!("stockholding.rules[{}].recourse", rule.id),
                    format!(
                        "the recourse of `{class}` has no `stock` step, so its households never \
                         sell the stock at recourse"
                    ),
                ));
            }
            if let Owner::Fund { actor_kind, fund } = &rule.owner
                && rule.recourse
                && !actors
                    .fund(actor_kind, fund, "", "")
                    .ok()
                    .and_then(|found| found.deficit.as_ref())
                    .and_then(|id| self.deficits.get(id.as_str()))
                    .is_some_and(|deficit| deficit.has_step("stock"))
            {
                return Err(FieldError::new(
                    format!("stockholding.rules[{}].recourse", rule.id),
                    format!(
                        "the deficit rule of the fund `{fund}` of `{actor_kind}` has no `stock` \
                         step, so the fund never sells the stock at recourse"
                    ),
                ));
            }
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
    /// rung for a loan made: some kind of loan is lent by the class's households; the transitions
    /// prompted by an act of remission: the act is declared and releases a bond on the status the
    /// transition leaves; the bonds by which persons are pledged, sold or taken for a debt: a bond
    /// entered by pledge is offered by some rule of security as a member's labour, one whose
    /// master may pledge a person is offered as a person held under it, one entered by sale is
    /// named at a `bind` step of some recourse list, and one entered by default is served under by
    /// some rule of default; and the transitions prompted by default on a loan: the kind of loan
    /// named, or some kind if none is, is borrowed by households and has a rule of default.
    ///
    /// # Errors
    ///
    /// The first ladder that lends for a class whose households lend under no kind of loan, the
    /// first transition prompted by an act of remission that is not declared or releases no bond
    /// on its status, the first entry or power to pledge that no rule of security offers, the
    /// first entry by sale that no recourse list binds under, the first entry by default that no
    /// rule of default serves under, or the first transition prompted by a default that no kind
    /// of loan gives, with its path from the top of `society.json`.
    pub fn resolve_society(&self, society: &SocietySection) -> Result<(), FieldError> {
        self.resolve_classes(society)?;
        for transition in &society.transitions {
            let Some(id) = transition.prompt.remitted_by() else {
                continue;
            };
            let field = format!("transitions[{}].prompt.remission", transition.id);
            let act = self.acts.get(id.as_str()).ok_or_else(|| {
                FieldError::new(&field, format!("there is no act of remission `{id}`"))
            })?;
            let released = society
                .bonds
                .iter()
                .any(|bond| bond.status == transition.from && act.releases(&bond.id));
            if !released {
                return Err(FieldError::new(
                    field,
                    format!(
                        "`{id}` releases no bond on `{}`, so no one goes free by it",
                        transition.from
                    ),
                ));
            }
        }
        for transition in &society.transitions {
            let Prompt::LoanDefault { loan } = &transition.prompt else {
                continue;
            };
            let within =
                |error: FieldError| error.within(&format!("transitions[{}]", transition.id));
            let defaulted =
                |found: &Loan| found.borrowed_by_households() && found.on_default.is_some();
            match loan {
                Some(id) => {
                    let found = self.loan(id, "prompt.loan").map_err(within)?;
                    if !defaulted(found) {
                        return Err(within(FieldError::new(
                            "prompt.loan",
                            format!(
                                "`{id}` is not borrowed by households under a rule of default, so \
                                 no household defaults on it"
                            ),
                        )));
                    }
                }
                None if !self.loans.iter().any(defaulted) => {
                    return Err(within(FieldError::new(
                        "prompt.kind",
                        "no kind of loan is borrowed by households under a rule of default, so no \
                         household defaults",
                    )));
                }
                None => {}
            }
        }
        for bond in &society.bonds {
            let within = |error: FieldError| error.within(&format!("bonds[{}]", bond.id));
            if let Some(at) = bond
                .entry
                .iter()
                .position(|entry| matches!(entry, Entry::Pledge { .. }))
                && !self
                    .securities
                    .iter()
                    .any(|security| security.pledges_into(&bond.id))
            {
                return Err(within(FieldError::new(
                    format!("entry[{at}]"),
                    "no rule of security offers a member's labour under the bond, so no one is \
                     pledged into it",
                )));
            }
            if let Some(at) = bond.powers.iter().position(|power| *power == Power::Pledge)
                && !self
                    .securities
                    .iter()
                    .any(|security| security.pledges_under(&bond.id))
            {
                return Err(within(FieldError::new(
                    format!("powers[{at}]"),
                    "no rule of security offers a person held under the bond, so no master \
                     pledges one",
                )));
            }
            if let Some(at) = bond
                .entry
                .iter()
                .position(|entry| matches!(entry, Entry::Sale { .. }))
                && !self.recourse.iter().any(|list| list.binds_under(&bond.id))
            {
                return Err(within(FieldError::new(
                    format!("entry[{at}]"),
                    "no recourse list has a `bind` step that names the bond, so no household \
                     sells a person into it",
                )));
            }
            if let Some(at) = bond
                .entry
                .iter()
                .position(|entry| matches!(entry, Entry::LoanDefault { .. }))
                && !self.defaults.iter().any(|rule| rule.serves_under(&bond.id))
            {
                return Err(within(FieldError::new(
                    format!("entry[{at}]"),
                    "no rule of default takes a person into service under the bond, so no one \
                     enters it by default",
                )));
            }
        }
        Ok(())
    }

    /// Resolves the classes of `society.json` whose ladders of wants lend.
    fn resolve_classes(&self, society: &SocietySection) -> Result<(), FieldError> {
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

    /// Resolves the tenures of `holdings.json` whose upkeep or levies a creditor in possession
    /// bears: some rule of security offers a holding handed to the creditor; and those whose
    /// holdings a creditor may seize: some rule of default seizes holdings.
    ///
    /// # Errors
    ///
    /// The first such bearer where no rule of security hands a holding over, or the first
    /// seizable tenure where no rule of default seizes a holding, with its path from the top of
    /// `holdings.json`.
    pub fn resolve_holdings(&self, holdings: &HoldingsSection) -> Result<(), FieldError> {
        let handed = self.securities.iter().any(Security::hands_over_holdings);
        let seized = self.defaults.iter().any(DefaultRule::seizes_holdings);
        for tenure in &holdings.tenures {
            let field = [("upkeep", tenure.upkeep), ("levies", tenure.levies)]
                .into_iter()
                .find(|(_, bearer)| *bearer == Some(Bearer::Creditor));
            if let Some((field, _)) = field
                && !handed
            {
                return Err(FieldError::new(
                    format!("tenures[{}].{field}", tenure.id),
                    "no rule of security hands a holding to the creditor, so no creditor comes \
                     into possession",
                ));
            }
            let seizable = tenure
                .rights
                .as_ref()
                .and_then(|rights| rights.seizable.as_ref());
            if may_be_granted(seizable) && !seized {
                return Err(FieldError::new(
                    format!("tenures[{}].rights.seizable", tenure.id),
                    "no rule of default seizes a holding, so no creditor seizes one",
                ));
            }
        }
        Ok(())
    }

    /// Resolves the levies of `levies.json` laid on the occasion of a deficit: each is laid at a
    /// step of some deficit rule; the dues that are charges created by sale: each is sold under
    /// some kind of loan; the rules of default whose steps dues take against arrears: each is
    /// declared, calls on no guarantors and keeps no pledge, since a due has no security, and
    /// evicts only for a due charged on a tenure of dwellings held of a superior; and the farmers'
    /// debts: the rule of security on which each is secured is declared, offers sureties, and
    /// offers no member's labour, levy's receipts or body's guarantee, which are checked against
    /// a kind of loan's borrower, and its rule of default, if it names one, is declared, counts
    /// days rather than terms, and neither takes a person into service, since a farmer may be an
    /// actor, nor evicts; and the levies remitted by an act: each is remitted by some act of
    /// remission.
    ///
    /// # Errors
    ///
    /// The first levy laid at a deficit that no deficit rule lays, levy remitted by an act that no
    /// act remits, due created by sale that no kind of loan sells, or due's remedies or farmer's
    /// debt that breaks a rule, with its path from the top of `levies.json`.
    pub fn resolve_levies(
        &self,
        levies: &LeviesSection,
        holdings: &HoldingsSection,
    ) -> Result<(), FieldError> {
        for levy in &levies.levies {
            if let Some(collection) = &levy.collection {
                for (suffix, ways) in branches(collection) {
                    for (at, collecting) in ways.iter().enumerate() {
                        let Collection::Farm {
                            owes: Some(debt), ..
                        } = &collecting.way
                        else {
                            continue;
                        };
                        self.resolve_farm_debt(debt).map_err(|error| {
                            error.within(&format!(
                                "levies[{}].collection{suffix}[{at}].way.owes",
                                levy.id
                            ))
                        })?;
                    }
                }
            }
            if levy.occasion == Some(LevyOccasion::Deficit {})
                && !self.deficits.iter().any(|rule| rule.lays(&levy.id))
            {
                return Err(FieldError::new(
                    format!("levies[{}].occasion", levy.id),
                    "no deficit rule has a `levy` step that names the levy, so it is never laid",
                ));
            }
            if let Some(at) = levy
                .remission
                .iter()
                .position(|remission| matches!(remission, Remission::Act {}))
                && !self.acts.iter().any(|act| act.remits(&levy.id))
            {
                return Err(FieldError::new(
                    format!("levies[{}].remission[{at}]", levy.id),
                    "no act of remission remits the levy's arrears or forgives a term of it",
                ));
            }
            let LevyBase::Due(due) = &levy.base else {
                continue;
            };
            if let Some(id) = due
                .arrears
                .as_ref()
                .and_then(|arrears| arrears.remedies.as_ref())
            {
                self.resolve_remedies(id, due, holdings).map_err(|error| {
                    error.within(&format!("levies[{}].base.arrears.remedies", levy.id))
                })?;
            }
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

    /// Resolves the rule of security on which a farmer owes its shortfall.
    fn resolve_farm_debt(&self, debt: &FarmDebt) -> Result<(), FieldError> {
        let id = &debt.security;
        let security = self.securities.get(id.as_str()).ok_or_else(|| {
            FieldError::new("security", format!("there is no rule of security `{id}`"))
        })?;
        if security.offer_of(&["sureties"]).is_none() {
            return Err(FieldError::new(
                "security",
                format!("`{id}` offers no sureties, on which a farmer's debt is secured"),
            ));
        }
        if let Some((at, _)) = security.offer_of(&["labour", "income", "guarantee"]) {
            return Err(FieldError::new(
                "security",
                format!(
                    "`{id}` offers a member's labour, a levy's receipts or a body's guarantee at \
                     `offers[{at}]`, which only a kind of loan's borrower gives"
                ),
            ));
        }
        let Some(id) = &debt.on_default else {
            return Ok(());
        };
        let rule = self.default_rule(id)?;
        if matches!(rule.after, DefaultAfter::Terms { .. }) {
            return Err(FieldError::new(
                "default",
                format!("`{id}` counts terms left unpaid, and a farmer's debt is one sum"),
            ));
        }
        if let Some((at, _)) = rule.step_of(&["service", "eviction"]) {
            return Err(FieldError::new(
                "default",
                format!(
                    "`{id}` takes a person into service or evicts at `steps[{at}]`, and a farmer \
                     may be an actor and owes no rent"
                ),
            ));
        }
        if let Some((at, _)) = rule.step_of(&["keep"])
            && !security.offers_pledge()
        {
            return Err(FieldError::new(
                "default",
                format!(
                    "`{id}` keeps the pledge at `steps[{at}]`, and `{}` offers no pledge",
                    debt.security
                ),
            ));
        }
        if security.redeemable_within_term() && rule.step_of(&["keep"]).is_none() {
            return Err(FieldError::new(
                "default",
                format!(
                    "`{}` hands a holding over to be redeemed within a term, and `{id}` does not \
                     keep it when it is not",
                    debt.security
                ),
            ));
        }
        Ok(())
    }

    /// The declared rule of default `id`, or an error in the field `default` if there is none.
    fn default_rule(&self, id: &Id) -> Result<&DefaultRule, FieldError> {
        self.defaults.get(id.as_str()).ok_or_else(|| {
            FieldError::new("default", format!("there is no rule of default `{id}`"))
        })
    }

    /// Resolves the rule of default whose steps the payee of the due `due` takes against its
    /// arrears.
    fn resolve_remedies(
        &self,
        id: &Id,
        due: &LevyDue,
        holdings: &HoldingsSection,
    ) -> Result<(), FieldError> {
        let rule = self
            .defaults
            .get(id.as_str())
            .ok_or_else(|| FieldError::new("", format!("there is no rule of default `{id}`")))?;
        if let Some((at, _)) = rule.step_of(&["guarantors", "keep"]) {
            return Err(FieldError::new(
                "",
                format!(
                    "`{id}` calls on guarantors or keeps a pledge at `steps[{at}]`, and a due has \
                     no security"
                ),
            ));
        }
        let tenure = due
            .tenure
            .as_ref()
            .and_then(|tenure| holdings.tenures.get(tenure.as_str()));
        if let Some((at, _)) = rule.step_of(&["service"])
            && !tenure.is_some_and(Tenure::admits_only_households)
        {
            return Err(FieldError::new(
                "",
                format!(
                    "`{id}` takes a person into service at `steps[{at}]`, and the due is not \
                     charged on a tenure that only households hold, so its payer may be an actor"
                ),
            ));
        }
        if let Some((at, _)) = rule.step_of(&["eviction"]) {
            let rented = tenure.is_some_and(|tenure| {
                tenure.has_superior() && tenure.objects.contains(&ObjectKind::Dwelling)
            });
            if !rented {
                return Err(FieldError::new(
                    "",
                    format!(
                        "`{id}` evicts at `steps[{at}]`, and the due is not charged on a tenure of \
                         dwellings held of a superior, whose rent it would be"
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Resolves the deficit rules and kinds of loan that the funds of `actors.json` name and need:
    /// the deficit rule a fund follows is declared, for its kind of actor and has no `transfer`
    /// step from the fund itself; the charges on loans that a fund receives are on loans that its
    /// kind of actor lends; the debt that a charge services is on loans that its kind borrows,
    /// neither on a kind that sells a due, which is received and paid as a levy; and a fund whose
    /// surplus rule lends lends under some kind of loan.
    ///
    /// # Errors
    ///
    /// The first deficit rule that is not declared, is for another kind of actor or transfers from
    /// the fund that follows it, kind of loan that is not declared, sells a due, or is not lent or
    /// borrowed by the fund's kind of actor, or step that lends from a fund that no kind of loan
    /// lends from, with its path from the top of `actors.json`.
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
            if let Some(id) = &fund.deficit {
                let field = format!("funds[{}].deficit", fund.id);
                let rule = self.deficits.get(id.as_str()).ok_or_else(|| {
                    FieldError::new(&field, format!("there is no deficit rule `{id}`"))
                })?;
                if rule.actor_kind != kind.id {
                    return Err(FieldError::new(
                        field,
                        format!("`{id}` is followed by funds of `{}`", rule.actor_kind),
                    ));
                }
                let transfers = rule.steps.iter().any(
                    |step| matches!(step, DeficitStep::Transfer { fund: from } if *from == fund.id),
                );
                if transfers {
                    return Err(FieldError::new(
                        field,
                        format!("`{id}` has a `transfer` step from the fund itself"),
                    ));
                }
            }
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

/// Each value that a switched value takes, with the field it is given in, relative to the value.
fn branches<T>(value: &Switched<T>) -> Vec<(String, &T)> {
    match value {
        Switched::Fixed(fixed) => vec![(String::new(), fixed)],
        Switched::BySwitch(by) => by
            .values
            .iter()
            .map(|(value, branch)| (format!(".values.{value}"), branch))
            .chain(
                by.default
                    .iter()
                    .map(|branch| (".default".to_owned(), branch)),
            )
            .collect(),
    }
}

#[cfg(test)]
pub(crate) mod tests;
