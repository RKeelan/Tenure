//! Levies and transfers (mechanisms M42 to M47): the levies (M42), each with the kind of actor
//! that lays it, its base, which gives the fields of a due, a direct levy, an apportioned levy or
//! a levy on an event, its payee, the terms on which it is owed and paid, when it is laid, its
//! surcharges, who is liable and who is exempt, the bounds within which its payee sets its rate,
//! how it is collected, the share that pays, how it is remitted, and who answers for its arrears;
//! the compulsory purchases and sales (M43); the monopolies of goods (M44); the remittances
//! (M45); the distributions (M46); and the gifts and offerings (M47).
//! `docs/specs/ruleset.md` specifies the encoding.
//!
//! The section is checked after the section of holdings, so the levies, compulsory purchases,
//! monopolies, remittances, distributions and gifts that earlier sections name or need are
//! resolved against it in the final pass, by the `resolve_` methods of [`LeviesSection`].

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::actors::{ActorKind, ActorsSection, Key, Purpose, Revenue};
use super::calendar::{DateExpr, check_unique};
use super::exemption::{Exempted, Exemption, check_exemption};
use super::goods::at_least_one;
use super::holdings::{AssessmentDenomination, Bearer, HoldingsSection, Regrant, Superior, Tenure};
use super::markets::{Channel, MarketsSection, Origin, Owner, Rule, StockRule};
use super::mechanisms::{Declarations, Declared};
use super::money::RateBounds;
use super::number::Number;
use super::obligation::{Denomination, ObligationTerms, TermsContext};
use super::production::ProductionSection;
use super::society::{SocietySection, Want, check_dates};
use super::switch::{SwitchCondition, Switched, at_most, check_when};
use super::work::{Creditor, Defaulting, Funding, InstitutionKind, Supply, WorkSection};
use crate::document::Id;

mod apportioned;
mod collection;
mod compulsion;
mod direct;
mod distribution;
mod due;
mod event;
mod gift;
mod monopoly;
mod remittance;

pub use apportioned::{ApportionedLevy, Assessors, Community, Total};
pub use collection::{Answers, Collecting, Collection, FarmDebt};
pub use compulsion::{
    CarriageBearer, ClaimPlace, Commutation, Compulsion, CompulsionDirection, CompulsionPeriod,
    CompulsoryDelivery, CompulsoryParty, CompulsoryPayment, CompulsoryPlace, CompulsoryPrice,
    CompulsoryQuantity, PaymentMedium, PaymentTiming,
};
pub use direct::{BandSum, DirectLevy, DirectRate, Gives, IncomeStep, LevyPayer};
pub(crate) use distribution::channels;
pub use distribution::{
    ChildShare, Distribution, DistributionForm, Eligible, Facility, Given, Opening, Per, Vacancy,
};
pub use due::{
    AreaDue, DueAmount, DueArrears, DwellingDue, HarvestShare, LandTerms, LevyDue, SaleCharge,
    StandingOf, StockDue,
};
pub use event::{
    BoundUser, EventLevy, EventPayer, EventRate, FacilityBinding, HeirKin, LevyEvent, LevyGrant,
    LoadRate, QuantityRate, SaleKind, ScheduleEntry, TollPoint,
};
pub use gift::{
    Benefit, EndowmentPurpose, Gift, GiftAmount, GiftKind, GiftOccasion, GiftRecipient, GiftUse,
    OfficeShare, RecipientShare, Rite,
};
pub use monopoly::{LeakSource, Monopoly, MonopolyChannel, MonopolyLeak, MonopolySupply};
pub use remittance::{
    LevyQuota, Remittance, RemittanceAmount, RemittanceArrears, RemittanceParty, RemittanceRemedy,
    StandsFor,
};

/// The section's levies (M42), compulsory purchases and sales (M43), monopolies (M44),
/// remittances (M45), distributions (M46) and gifts (M47).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LeviesSection {
    /// The levies (M42): the rents, dues and levies owed by rule to a payee.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub levies: Declarations<Levy>,
    /// The compulsory purchases and sales (M43): exchanges that one party cannot refuse, at a
    /// price the actor sets.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub compulsions: Declarations<Compulsion>,
    /// The monopolies of goods (M44): actors' sole rights to sell goods at the prices they post.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub monopolies: Declarations<Monopoly>,
    /// The remittances (M45): standing transfers between actors, or between an actor and the
    /// outside world, for which nothing is given in return.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub remittances: Declarations<Remittance>,
    /// The distributions (M46): goods or money given by actors to eligible households, at a
    /// price that may be nothing.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub distributions: Declarations<Distribution>,
    /// The kinds of gift (M47): transfers from households to actors, to other households or to
    /// the outside world, for which nothing is owed in return.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub gifts: Declarations<Gift>,
}

/// A levy (M42): a sum of money or goods owed by rule to a payee, at a rate on a base, on a date
/// or at an event.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Levy {
    /// The levy's identifier.
    pub id: Id,
    /// The switch values under which it creates rows; absent, it always does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The kind of actor (M35) that lays it, in the jurisdiction of each actor of the kind.
    /// Absent, for a due charged on every holding of a tenure only, it is paid to the superior of
    /// each holding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_kind: Option<Id>,
    /// What it is laid on.
    pub base: LevyBase,
    /// To whom it is paid. Absent, to the actor that lays it, into its funds by their revenues,
    /// or, for a due with no kind of actor, to the superior of each holding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payee: Option<LevyPayee>,
    /// The terms (M7) on which its rows are stated and settled, in money or goods.
    pub terms: ObligationTerms,
    /// The days on which it creates rows, each given once. Absent, it is laid on an occasion or
    /// at an event.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dates: Vec<DateExpr>,
    /// The occasion on which it is laid, in place of dates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occasion: Option<LevyOccasion>,
    /// The shares added to it, each for a different purpose.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub surcharges: Vec<Surcharge>,
    /// Who is liable. Absent, all whom its base reaches in the jurisdiction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub liable: Option<Liability>,
    /// The exemptions and reduced rates, no two of whom they apply to the same.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exemptions: Vec<Exemption>,
    /// How far the payee may set the rate each year from the rate the levy gives. Absent, it may
    /// not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<RateBounds>,
    /// How it is collected: ways tried in order, each for kinds of settlement, only the last for
    /// any, which may depend on a switch. Absent, the payer delivers it by its terms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection: Option<Switched<Vec<Collecting>>>,
    /// The share of the liable base that pays, in thousandths, from 1 to 1000. Absent, all of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compliance: Option<Number<u32>>,
    /// The ways it is remitted, each of a different kind. Absent, it is never remitted.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remission: Vec<Remission>,
    /// Who answers for its arrears, which are carried in the ledger with the remedies of security
    /// and default (M49). Absent, the payer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answers: Option<Answers>,
}

impl Declared for Levy {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// What a levy is laid on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LevyBase {
    /// A due: a levy on a holding, owed by whoever holds it, with its own fields.
    Due(Box<LevyDue>),
    /// A direct levy: a sum owed by each liable person, household, establishment or
    /// office-holder, on a base that the payer carries.
    Direct(Box<DirectLevy>),
    /// An apportioned levy: a total owed by a community and divided among its members by a key.
    Apportioned(Box<ApportionedLevy>),
    /// A levy on an event of another mechanism, such as a sale or a holding passing, with its
    /// own fields.
    Event(Box<EventLevy>),
}

/// To whom a levy is paid, other than the actor that lays it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LevyPayee {
    /// Actors that share it, each into its funds by their revenues.
    Joint {
        /// The payees, at least two, each a different kind of actor, with shares that come to
        /// 1000.
        payees: Vec<JointPayee>,
    },
    /// The holder of an office (M36), to whom the receipts are assigned.
    Office {
        /// The office.
        office: Id,
    },
    /// A household to which the receipts are assigned, which the city document or the scenario
    /// gives.
    Household {},
}

/// One of the actors that share a levy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct JointPayee {
    /// The kind of actor.
    pub actor_kind: Id,
    /// Its share, in thousandths, from 1 to 999.
    pub share: Number<u32>,
}

/// The occasion on which a levy is laid.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LevyOccasion {
    /// An event that the scenario raises, such as a date or a life event of the ruler's family.
    Scenario {
        /// The event's identifier, which the scenario names.
        event: Id,
    },
    /// A yearly chance, drawn on the first day of each year.
    Chance {
        /// The chance, in thousandths, from 1 to 999.
        chance: Number<u32>,
    },
    /// A step of a fund's deficit rule (M50) that names it.
    Deficit {},
}

/// A share added to a levy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Surcharge {
    /// What it is added for.
    pub purpose: SurchargePurpose,
    /// The share, in thousandths of the levy, from 1 to 1000.
    pub share: Number<u32>,
}

/// What a surcharge is added for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum SurchargePurpose {
    /// Loss, in carriage or in store.
    Loss {},
    /// The cost of collection.
    Collection {},
    /// A fund (M37) of the kind of actor that lays the levy, which receives it.
    Fund {
        /// The fund.
        fund: Id,
    },
}

/// Who is liable to a levy, every condition given holding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Liability {
    /// The key (M25) that liable persons' statuses give, at the rate each gives it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<Id>,
    /// The classes (M27) of liable households, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<Id>,
    /// The assessment bands (M39) of liable holders, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bands: Vec<Id>,
    /// Whether those resident in the jurisdiction are liable, or those who are not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub residence: Option<LiableResidence>,
}

/// Residence in the jurisdiction of the actor that lays a levy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum LiableResidence {
    /// Those resident in it.
    Residents,
    /// Those who are not, such as merchants from elsewhere.
    Outsiders,
}

/// A way a levy is remitted, its rows struck out without settlement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Remission {
    /// By the year's assessed loss (M15) above a threshold.
    Loss {
        /// The threshold, in thousandths of the harvest, from 1 to 999.
        above: Number<u32>,
        /// The years, at least 1, for which a remission stands once granted, without inspection.
        /// Absent, the loss is judged by inspection each year.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        years: Option<Number<u32>>,
    },
    /// By decay, when a community's households fall below a share of their number when the
    /// total was fixed, for an apportioned levy.
    Decay {
        /// The share, in thousandths, from 1 to 999.
        below: Number<u32>,
    },
    /// While a switch has some values.
    Switch {
        /// The switch and its values.
        on: SwitchCondition,
    },
    /// By an act of remission (M51).
    Act {},
}

impl Remission {
    /// The kind's name, as written.
    fn kind(&self) -> &'static str {
        match self {
            Self::Loss { .. } => "loss",
            Self::Decay { .. } => "decay",
            Self::Switch { .. } => "switch",
            Self::Act {} => "act",
        }
    }
}

/// The sections that a levy is checked against.
pub(super) struct Sections<'a> {
    pub terms: &'a TermsContext<'a>,
    pub production: &'a ProductionSection,
    pub markets: &'a MarketsSection,
    pub society: &'a SocietySection,
    pub actors: &'a ActorsSection,
    pub holdings: &'a HoldingsSection,
    pub work: &'a WorkSection,
    pub levies: &'a Declarations<Levy>,
    pub compulsions: &'a Declarations<Compulsion>,
    pub monopolies: &'a Declarations<Monopoly>,
}

impl Levy {
    /// Whether actors of the kind `actor_kind` receive the levy into their funds: it is paid to
    /// the actor that lays it and that is of the kind, the kind is one of its joint payees, or it
    /// is paid to the superior of each holding of a tenure that may be held of an actor of the
    /// kind, in `holdings`.
    #[must_use]
    pub fn received_by(&self, actor_kind: &Id, holdings: &HoldingsSection) -> bool {
        match (&self.actor_kind, &self.payee) {
            (Some(kind), None) => kind == actor_kind,
            (None, _) => self.superiors_tenure(holdings).is_some_and(|tenure| {
                tenure.superior == (Superior::Any {}) || tenure.held_of(actor_kind)
            }),
            (Some(_), Some(LevyPayee::Joint { payees })) => {
                payees.iter().any(|payee| payee.actor_kind == *actor_kind)
            }
            (Some(_), Some(LevyPayee::Office { .. } | LevyPayee::Household {})) => false,
        }
    }

    /// Whether the levy is a direct or apportioned levy charged on holdings: a direct levy at a
    /// rate on an assessment of holdings, or an apportioned levy whose households' shares are by
    /// frontage or by an assessment of holdings, in `holdings`, their key being their body's in
    /// `actors` for a levy apportioned to a body.
    #[must_use]
    pub fn charged_on_holdings(&self, holdings: &HoldingsSection, actors: &ActorsSection) -> bool {
        let by_assessment = holdings.assesses_holdings();
        if let Some(direct) = self.direct() {
            return matches!(direct.rate, DirectRate::Assessment { .. }) && by_assessment;
        }
        let Some(apportioned) = self.apportioned() else {
            return false;
        };
        let key = match &apportioned.community {
            Community::Households { key } => Some(*key),
            Community::Body { actor_kind } | Community::Bodies { actor_kind, .. } => actors
                .actors
                .get(actor_kind.as_str())
                .and_then(|kind| kind.rules.as_ref())
                .and_then(|rules| rules.key),
        };
        match key {
            Some(Key::Frontage) => true,
            Some(Key::Assessment) => by_assessment,
            _ => false,
        }
    }

    /// For a due with no kind of actor, paid to the superior of each holding, its tenure in
    /// `holdings`.
    fn superiors_tenure<'a>(&self, holdings: &'a HoldingsSection) -> Option<&'a Tenure> {
        if self.actor_kind.is_some() {
            return None;
        }
        self.due()
            .and_then(|due| due.tenure.as_ref())
            .and_then(|tenure| holdings.tenures.get(tenure.as_str()))
    }

    /// Whether the levy is owed or paid in the good `good` under its terms, or under a due's terms
    /// for a kind of land.
    fn involves_good(&self, good: &Id) -> bool {
        self.terms.involves_good(good)
            || self.due().is_some_and(|due| {
                due.land_terms
                    .iter()
                    .any(|land| land.terms.involves_good(good))
            })
    }
}

impl LeviesSection {
    /// The declared levy `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No levy is declared with the identifier `id`.
    pub fn levy(&self, id: &Id, field: &str) -> Result<&Levy, FieldError> {
        self.levies
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no levy `{id}`")))
    }

    /// The declared remittance `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No remittance is declared with the identifier `id`.
    pub fn remittance(&self, id: &Id, field: &str) -> Result<&Remittance, FieldError> {
        self.remittances
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no remittance `{id}`")))
    }

    /// Checks the section against the sections checked before it: the kinds of actor, offices,
    /// funds and charges of the section of corporate actors that lay, receive, collect, owe and
    /// are exempt from levies, and the bodies and offices entered at events; the kinds of
    /// establishment of the section of work that pay them, and its terms of hire entered at events;
    /// the statuses, keys, classes, dwelling shares, bonds and transitions of the section of society
    /// that liability, exemptions, rents and events read; the tenures, the assessment and the price
    /// rule of the section of holdings that levies are charged on, read and farmed under; the kinds
    /// of store of the section of markets that terms deliver to, and its forms of market, kinds of
    /// leg, kinds of gateway and modes of carriage that events of goods and their rates name; the
    /// crops, herds, kinds of land, grades and recipes of the section of production that dates,
    /// dues and events name; and the calendar, switches, money and goods that terms, dates, rates
    /// and events name.
    /// Then no due may lead back to itself through the dues it reads. Then the compulsory
    /// purchases and sales are checked against the same sections, the institutional households of
    /// the section of work whose need they meet and during whose presence they apply, the levies
    /// that commute them, and the monopolies that bind producers to deliver. Then the monopolies
    /// are checked against the same sections, the restrictions of the section of goods that state
    /// their leaks, and the compulsory purchases and sales that supply them and set what each
    /// household must buy. Then the remittances are checked against the same sections, the
    /// official figures of the assessment that their amounts read, the levies that they are
    /// reckoned on and stand for, and the funds whose charges pay them and whose revenues receive
    /// them. Then the distributions are checked against the same sections, the needs, statuses,
    /// classes and kinds of establishment they name, and the charges of funds that pay for those
    /// of money or with a budget. Then the gifts are checked against the same sections and the
    /// gifts before them: the classes, statuses, offices, funds, kinds of institutional household
    /// and ladders of wants they name, and the rules of succession whose free parts they give.
    /// Last, each levy on a legacy has a gift of a free part to charge.
    ///
    /// # Errors
    ///
    /// The first field of a levy, in the order of its fields, that breaks a rule, a due that
    /// leads back to itself, or the first field of a compulsory purchase or sale, a monopoly, a
    /// remittance, a distribution or a gift that breaks a rule, or the first levy on a legacy with
    /// no gift of a free part to charge, with its path from the top of the file. If dues lead back
    /// to themselves in several loops, it is a due of one of them, always the same one for the same
    /// ruleset.
    pub(super) fn validate(&self, sections: &Sections<'_>) -> Result<(), FieldError> {
        for levy in &self.levies {
            check_levy(levy, sections)
                .map_err(|error| error.within(&format!("levies[{}]", levy.id)))?;
        }
        due::check_loops(&self.levies)?;
        for compulsion in &self.compulsions {
            compulsion::check_compulsion(compulsion, sections)
                .map_err(|error| error.within(&format!("compulsions[{}]", compulsion.id)))?;
        }
        let mut earlier = Vec::new();
        for monopoly in &self.monopolies {
            monopoly::check_monopoly(monopoly, &earlier, sections)
                .map_err(|error| error.within(&format!("monopolies[{}]", monopoly.id)))?;
            earlier.push(monopoly);
        }
        for remittance in &self.remittances {
            remittance::check_remittance(remittance, sections)
                .map_err(|error| error.within(&format!("remittances[{}]", remittance.id)))?;
        }
        for distribution in &self.distributions {
            distribution::check_distribution(distribution, sections)
                .map_err(|error| error.within(&format!("distributions[{}]", distribution.id)))?;
        }
        let mut earlier = Vec::new();
        for gift in &self.gifts {
            gift::check_gift(gift, &earlier, sections)
                .map_err(|error| error.within(&format!("gifts[{}]", gift.id)))?;
            earlier.push(gift);
        }
        self.check_legacies()
    }

    /// Checks that a levy on a legacy has a legacy to charge: some gift gives the free part of an
    /// estate to actors.
    fn check_legacies(&self) -> Result<(), FieldError> {
        let legacies = self
            .gifts
            .iter()
            .any(|gift| gift.of_free_part() && !gift.to_households_or_outside());
        for levy in &self.levies {
            if !legacies
                && levy
                    .event()
                    .is_some_and(|event| matches!(event.event, LevyEvent::Legacy {}))
            {
                return Err(FieldError::new(
                    format!("levies[{}].base.event.kind", levy.id),
                    "no gift gives the free part of an estate to actors, so there is no legacy \
                     to charge",
                ));
            }
        }
        Ok(())
    }

    /// Resolves the recipes of `production.json` that need levies: each recipe of the custom
    /// form, whose fee is a levy on the use of a facility that works it.
    ///
    /// # Errors
    ///
    /// The first recipe of the custom form that no levy on the use of a facility gives a fee,
    /// with its path from the top of `production.json`.
    pub fn resolve_production(&self, production: &ProductionSection) -> Result<(), FieldError> {
        for recipe in &production.recipes {
            if recipe.custom
                && !self.levies.iter().any(|levy| {
                    levy.event()
                        .is_some_and(|event| event.event.uses_facility(&recipe.id))
                })
            {
                return Err(FieldError::new(
                    format!("recipes[{}].custom", recipe.id),
                    "the recipe is worked on a customer's goods for a fee, and no levy on the use \
                     of a facility that works it is the fee",
                ));
            }
        }
        Ok(())
    }

    /// Resolves the levies, monopolies and distributions that `markets.json` names or needs: the
    /// levies from whose collection points consignments take goods, each paid to the
    /// consignment's kind of actor and owed or paid in its good, under its terms or a due's terms
    /// for a kind of land; the monopoly of each good whose price rule is posted; and the
    /// distributions to which stockholding rules let stock go.
    ///
    /// # Errors
    ///
    /// The first levy that is not declared or cannot be what names it, the first posted price of
    /// a good that no monopoly holds, or the first distribution that is not declared, is not
    /// given by the kind of actor whose fund owns under the rule, gives money or buys the good,
    /// or does not give the rule's good or need, with its path from the top of `markets.json`.
    pub fn resolve_markets(
        &self,
        markets: &MarketsSection,
        holdings: &HoldingsSection,
    ) -> Result<(), FieldError> {
        for consignment in &markets.consignments {
            let Origin::Collection { levy } = &consignment.origin else {
                continue;
            };
            let field = format!("consignments[{}].origin.levy", consignment.id);
            let found = self.levy(levy, &field)?;
            if !found.received_by(&consignment.actor_kind, holdings) {
                return Err(FieldError::new(
                    field,
                    format!(
                        "`{levy}` is not paid to actors of the kind `{}`, so they have no \
                         collection point of it",
                        consignment.actor_kind
                    ),
                ));
            }
            if !found.involves_good(&consignment.good) {
                return Err(FieldError::new(
                    field,
                    format!(
                        "`{levy}` is neither owed nor paid in `{}`, so its collection point has \
                         none to take",
                        consignment.good
                    ),
                ));
            }
        }
        for (at, price) in markets.prices.iter().enumerate() {
            if price.rule == Some(Rule::Posted {})
                && !self
                    .monopolies
                    .iter()
                    .any(|monopoly| monopoly.good == price.good)
            {
                return Err(FieldError::new(
                    format!("prices[{at}].rule.kind"),
                    format!(
                        "a posted price is set by the actor with a monopoly of `{}`, and no \
                         monopoly of it is declared",
                        price.good
                    ),
                ));
            }
        }
        let rules = markets
            .stockholding
            .as_ref()
            .map(|stockholding| &stockholding.rules);
        for rule in rules.into_iter().flatten() {
            let Some(channel) = &rule.channel else {
                continue;
            };
            for (suffix, channel) in distribution::channels(channel) {
                let Channel::Distribution { distribution } = channel else {
                    continue;
                };
                self.resolve_channel(rule, distribution).map_err(|error| {
                    error.within(&format!(
                        "stockholding.rules[{}].channel{suffix}.distribution",
                        rule.id
                    ))
                })?;
            }
        }
        Ok(())
    }

    /// Resolves the distribution `distribution` to which the stockholding rule `rule` lets stock
    /// go: one that gives goods from the stock of a fund of its kind of actor, the fund that owns
    /// under the rule, and gives the rule's good or need.
    fn resolve_channel(&self, rule: &StockRule, distribution: &Id) -> Result<(), FieldError> {
        let Some(found) = self.distributions.get(distribution.as_str()) else {
            return Err(FieldError::new(
                "",
                format!("there is no distribution `{distribution}`"),
            ));
        };
        if !matches!(&rule.owner, Owner::Fund { actor_kind, .. } if *actor_kind == found.actor_kind)
        {
            return Err(FieldError::new(
                "",
                format!(
                    "`{distribution}` is given by actors of the kind `{}`, and the rule's owner is \
                     not a fund of theirs",
                    found.actor_kind
                ),
            ));
        }
        if !found.from_stock() {
            return Err(FieldError::new(
                "",
                format!("`{distribution}` gives money or buys the good, so no stock goes to it"),
            ));
        }
        let same = match (&found.gives, &rule.good, &rule.need) {
            (Given::Good { good }, Some(ruled), _) => good == ruled,
            (Given::Need { need }, _, Some(ruled)) => need == ruled,
            _ => false,
        };
        if !same {
            return Err(FieldError::new(
                "",
                format!("`{distribution}` does not give the good or need that the rule lets go"),
            ));
        }
        Ok(())
    }

    /// Resolves the levies, compulsory purchases and remittances that `work.json` names: the levies
    /// by which labour obligations fine days not served, each a levy on the default of a labour
    /// obligation, and the dues from which a duty of keep relieves the household, each a levy on a
    /// holding, both paid to the obligation's creditor, who gives the relief and is owed the fine;
    /// the compulsory purchases that supply institutional households' rations, each made by the
    /// keeper and of a good of the rations; and the remittances that fund institutional households
    /// while they are here, each a standing remittance in money or goods from the outside world to
    /// the keeper.
    ///
    /// # Errors
    ///
    /// The first levy that is not declared, a fine that is not a levy on a default, a relief from
    /// a levy that is not a due, or either not paid to the obligation's creditor, the first
    /// compulsory purchase that is not declared or cannot supply the rations, or the first
    /// remittance that is not declared, is not paid from the outside world to the keeper, is owed in
    /// days of labour or is a call, with its path from the top of `work.json`.
    pub fn resolve_work(
        &self,
        work: &WorkSection,
        holdings: &HoldingsSection,
    ) -> Result<(), FieldError> {
        for obligation in &work.labour_obligations {
            let within =
                |error: FieldError| error.within(&format!("labour_obligations[{}]", obligation.id));
            if let Some(Defaulting::Fine { levy }) = &obligation.default {
                let found = self.levy(levy, "default.levy").map_err(within)?;
                if found.event().map(|event| &event.event) != Some(&LevyEvent::Default {}) {
                    return Err(within(FieldError::new(
                        "default.levy",
                        format!(
                            "a fine for days not served is charged when they are not served, \
                             so it is a levy on the default of a labour obligation, and `{levy}` \
                             is not one"
                        ),
                    )));
                }
                check_creditor(
                    found,
                    &obligation.creditor,
                    holdings,
                    "default.levy",
                    "is owed the fine",
                )
                .map_err(within)?;
            }
            if let Some(keep) = &obligation.keep {
                for (at, levy) in keep.relief.iter().enumerate() {
                    let field = format!("keep.relief[{at}]");
                    let found = self.levy(levy, &field).map_err(within)?;
                    if found.due().is_none() {
                        return Err(within(FieldError::new(
                            field,
                            format!("`{levy}` is not a due, a levy on a holding"),
                        )));
                    }
                    check_creditor(
                        found,
                        &obligation.creditor,
                        holdings,
                        &field,
                        "relieves the household",
                    )
                    .map_err(within)?;
                }
            }
        }
        for kind in &work.institutional_households {
            if let Some(Funding::Remittance { remittance }) = kind
                .presence
                .as_ref()
                .and_then(|presence| presence.funding.as_ref())
            {
                self.resolve_funding(kind, remittance).map_err(|error| {
                    error.within(&format!(
                        "institutional_households[{}].presence.funding.remittance",
                        kind.id
                    ))
                })?;
            }
            let Some(support) = &kind.support else {
                continue;
            };
            for (at, supply) in support.supply.iter().enumerate() {
                let Supply::Compulsory { purchase } = supply else {
                    continue;
                };
                self.resolve_supply(kind, purchase).map_err(|error| {
                    error.within(&format!(
                        "institutional_households[{}].support.supply[{at}].purchase",
                        kind.id
                    ))
                })?;
            }
        }
        Ok(())
    }

    /// Resolves the remittance `remittance` that funds the institutional household `kind` while it
    /// is here: a standing remittance in money or goods, not a call, from the outside world, the
    /// keeper's fund elsewhere, to the keeper.
    fn resolve_funding(&self, kind: &InstitutionKind, remittance: &Id) -> Result<(), FieldError> {
        let found = self.remittance(remittance, "")?;
        if let Some(keeper) = &kind.keeper
            && found.payee.actor_kind() != Some(keeper)
        {
            return Err(FieldError::new(
                "",
                format!("`{remittance}` is not paid to the keeper, `{keeper}`"),
            ));
        }
        if found.payer != (RemittanceParty::Outside {}) {
            return Err(FieldError::new(
                "",
                format!(
                    "`{remittance}` is not paid from the outside world, where the keeper's fund \
                     elsewhere is"
                ),
            ));
        }
        if found.in_labour() {
            return Err(FieldError::new(
                "",
                format!(
                    "`{remittance}` is owed in days of labour, and a fund remits money or goods"
                ),
            ));
        }
        if matches!(found.amount, RemittanceAmount::Call { .. }) {
            return Err(FieldError::new(
                "",
                format!(
                    "`{remittance}` is an occasional call, and the household is funded while here \
                     by a standing remittance"
                ),
            ));
        }
        Ok(())
    }

    /// Resolves the compulsory purchase `purchase` that supplies the rations of the institutional
    /// household `kind`: a purchase, by its keeper, of a good of its rations.
    fn resolve_supply(&self, kind: &InstitutionKind, purchase: &Id) -> Result<(), FieldError> {
        let Some(found) = self.compulsions.get(purchase.as_str()) else {
            return Err(FieldError::new(
                "",
                format!("there is no compulsory purchase `{purchase}`"),
            ));
        };
        if found.direction != CompulsionDirection::Purchase {
            return Err(FieldError::new(
                "",
                format!("`{purchase}` is a sale, and the rations are bought"),
            ));
        }
        if let Some(keeper) = &kind.keeper
            && *keeper != found.actor_kind
        {
            return Err(FieldError::new(
                "",
                format!(
                    "`{purchase}` is not made by the keeper, `{keeper}`, which supplies the rations"
                ),
            ));
        }
        let rationed = kind.support.iter().any(|support| {
            support
                .rations
                .iter()
                .any(|ration| ration.goods.iter().any(|good| good.good == found.good))
        });
        if !rationed {
            return Err(FieldError::new(
                "",
                format!(
                    "`{purchase}` buys `{}`, which is not in the rations",
                    found.good
                ),
            ));
        }
        Ok(())
    }

    /// Resolves the levies, remittances, distributions and gifts that `actors.json` names or needs:
    /// the levies that offices collect, and those assigned to funds, each received by the fund's
    /// kind of actor and laid by a kind of actor; the remittances that funds receive and whose
    /// charges pay them; the distributions that funds' charges pay for; and the gifts that funds
    /// receive and give.
    ///
    /// # Errors
    ///
    /// The first levy that is not declared, one assigned to a fund of a kind of actor that does
    /// not receive it, a due paid to the superior of each holding, which a fund receives by its
    /// `holdings` revenue instead, a levy granted to another fund, or a share of less than all of
    /// a levy granted to the fund, the first remittance that is not declared, is not paid to or
    /// by the fund's kind of actor, is owed in days of labour, or is paid by two charges, or the
    /// first distribution that is not declared, is not given by the fund's kind of actor or gives
    /// goods from stock, or the first `gifts` revenue of a fund into which no gift is paid or
    /// `gifts` charge with no gift to households or the outside world to give, with its path from
    /// the top of `actors.json`.
    pub fn resolve_actors(
        &self,
        actors: &ActorsSection,
        holdings: &HoldingsSection,
    ) -> Result<(), FieldError> {
        for kind in &actors.actors {
            let within = |error: FieldError| error.within(&format!("actors[{}]", kind.id));
            for office in &kind.offices {
                for (at, levy) in office.collects.iter().enumerate() {
                    self.levy(levy, &format!("offices[{}].collects[{at}]", office.id))
                        .map_err(within)?;
                }
            }
            for fund in &kind.funds {
                for (at, revenue) in fund.revenues.iter().enumerate() {
                    let Revenue::Levy { levy, share } = revenue else {
                        continue;
                    };
                    let field = format!("funds[{}].revenues[{at}].levy", fund.id);
                    let found = self.levy(levy, &field).map_err(within)?;
                    if let Some(tenure) = found.superiors_tenure(holdings) {
                        return Err(within(FieldError::new(
                            field,
                            format!(
                                "`{levy}` is paid to the superior of each holding, whose funds \
                                 receive it by their `holdings` revenues for `{}`",
                                tenure.id
                            ),
                        )));
                    }
                    if !found.received_by(&kind.id, holdings) {
                        return Err(within(FieldError::new(
                            field,
                            format!(
                                "`{levy}` is not paid to actors of the kind `{}`, so none of \
                                 their funds receives it",
                                kind.id
                            ),
                        )));
                    }
                    if let Some(granted) = found.event().and_then(EventLevy::granted_to) {
                        if *granted != fund.id {
                            return Err(within(FieldError::new(
                                field,
                                format!(
                                    "`{levy}` is granted to the fund `{granted}`, which receives \
                                     it whole"
                                ),
                            )));
                        }
                        if let Some(share) = share
                            && share.get() < 1000
                        {
                            return Err(within(FieldError::new(
                                format!("funds[{}].revenues[{at}].share", fund.id),
                                format!(
                                    "`{levy}` is granted to this fund, which receives it whole"
                                ),
                            )));
                        }
                    }
                }
            }
            self.resolve_funds(kind).map_err(within)?;
            self.resolve_fund_gifts(kind).map_err(within)?;
        }
        Ok(())
    }

    /// Resolves the gifts that the funds of the kind of actor `kind` receive and give: some gift
    /// is paid into each fund with a `gifts` revenue by the kind, and some gift to households or
    /// the outside world is declared for each `gifts` charge to give.
    fn resolve_fund_gifts(&self, kind: &ActorKind) -> Result<(), FieldError> {
        for fund in &kind.funds {
            for (at, revenue) in fund.revenues.iter().enumerate() {
                if *revenue == (Revenue::Gifts {})
                    && !self
                        .gifts
                        .iter()
                        .any(|gift| gift.paid_into(&kind.id, &fund.id))
                {
                    return Err(FieldError::new(
                        format!("funds[{}].revenues[{at}].kind", fund.id),
                        format!(
                            "no gift is paid into the fund by actors of the kind `{}`",
                            kind.id
                        ),
                    ));
                }
            }
            for charge in &fund.charges {
                if charge.purpose == (Purpose::Gifts {})
                    && !self.gifts.iter().any(Gift::to_households_or_outside)
                {
                    return Err(FieldError::new(
                        format!("funds[{}].charges[{}].purpose.kind", fund.id, charge.id),
                        "no gift to households or the outside world is declared, so the charge \
                         gives none",
                    ));
                }
            }
        }
        Ok(())
    }

    /// Resolves the gifts that the rungs of ladders of wants in `society` name: each is declared
    /// and given at a rung, the rung's amount.
    ///
    /// # Errors
    ///
    /// The first rung that names a gift that is not declared or gives an amount of its own, with
    /// its path from the top of `society.json`.
    pub fn resolve_society(&self, society: &SocietySection) -> Result<(), FieldError> {
        for class in &society.classes {
            let within = |error: FieldError| error.within(&format!("classes[{}]", class.id));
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
                for rung in &ladder.rungs {
                    let Want::Gift { gift, .. } = &rung.want else {
                        continue;
                    };
                    let field = format!("{path}.rungs[{}].want.gift", rung.id);
                    let Some(found) = self.gifts.get(gift.as_str()) else {
                        return Err(within(FieldError::new(
                            field,
                            format!("there is no gift `{gift}`"),
                        )));
                    };
                    if !matches!(found.amount, GiftAmount::Rung {}) {
                        return Err(within(FieldError::new(
                            field,
                            format!("`{gift}` gives an amount of its own, not a rung's"),
                        )));
                    }
                }
            }
        }
        Ok(())
    }

    /// Resolves the remittances and distributions that the funds of the kind of actor `kind` name:
    /// each remittance received by a revenue is paid to the kind, and each paid by a charge is paid
    /// by the kind, is paid by no other charge of its funds, and neither is owed in days of labour,
    /// which no fund holds; and each distribution a charge pays for is given by the kind and does
    /// not give goods from stock.
    fn resolve_funds(&self, kind: &ActorKind) -> Result<(), FieldError> {
        let labour = |remittance: &Id, field: &str| {
            FieldError::new(
                field,
                format!("`{remittance}` is owed in days of labour, which no fund holds"),
            )
        };
        let mut paid: Vec<(&Id, &Id, &Id)> = Vec::new();
        for fund in &kind.funds {
            for (at, revenue) in fund.revenues.iter().enumerate() {
                let Revenue::Remittance { remittance } = revenue else {
                    continue;
                };
                let field = format!("funds[{}].revenues[{at}].remittance", fund.id);
                let found = self.remittance(remittance, &field)?;
                if found.payee.actor_kind() != Some(&kind.id) {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "`{remittance}` is not paid to actors of the kind `{}`, so none of \
                             their funds receives it",
                            kind.id
                        ),
                    ));
                }
                if found.in_labour() {
                    return Err(labour(remittance, &field));
                }
            }
            for charge in &fund.charges {
                if let Purpose::Distribution { distribution } = &charge.purpose {
                    let field = format!(
                        "funds[{}].charges[{}].purpose.distribution",
                        fund.id, charge.id
                    );
                    let Some(found) = self.distributions.get(distribution.as_str()) else {
                        return Err(FieldError::new(
                            field,
                            format!("there is no distribution `{distribution}`"),
                        ));
                    };
                    if found.actor_kind != kind.id {
                        return Err(FieldError::new(
                            field,
                            format!(
                                "`{distribution}` is not given by actors of the kind `{}`, so \
                                 none of their funds pays for it",
                                kind.id
                            ),
                        ));
                    }
                    if found.from_stock() {
                        return Err(FieldError::new(
                            field,
                            format!(
                                "`{distribution}` gives goods from stock, so no charge pays for it"
                            ),
                        ));
                    }
                }
                let Purpose::Remittance { remittance } = &charge.purpose else {
                    continue;
                };
                let field = format!(
                    "funds[{}].charges[{}].purpose.remittance",
                    fund.id, charge.id
                );
                let found = self.remittance(remittance, &field)?;
                if found.payer.actor_kind() != Some(&kind.id) {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "`{remittance}` is not paid by actors of the kind `{}`, so none of \
                             their funds pays it",
                            kind.id
                        ),
                    ));
                }
                if found.in_labour() {
                    return Err(labour(remittance, &field));
                }
                if let Some((_, other_fund, other)) = paid.iter().find(|(id, ..)| *id == remittance)
                {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "`{remittance}` is already paid by the charge `{other}` of `{other_fund}`"
                        ),
                    ));
                }
                paid.push((remittance, &fund.id, &charge.id));
            }
        }
        Ok(())
    }

    /// Resolves the distributions that give goods from stock against the stockholding rules of
    /// `markets`, once their owners and channels are resolved: each is supplied by a rule whose
    /// channel names it.
    ///
    /// # Errors
    ///
    /// The first distribution from stock that no stockholding rule supplies, with its path from
    /// the top of `levies.json`.
    pub fn resolve_distributions(&self, markets: &MarketsSection) -> Result<(), FieldError> {
        for distribution in &self.distributions {
            distribution::check_stocked(distribution, markets)
                .map_err(|error| error.within(&format!("distributions[{}]", distribution.id)))?;
        }
        Ok(())
    }

    /// Resolves the levies that `holdings.json` names and the rules of tenures that need levies:
    /// the charge an heir pays to enter under a regrant rule, which is a levy on a succession to
    /// holdings of the tenure; a tenure whose holdings are forfeit for arrears or let to whoever
    /// pays their dues, whose holdings owe dues; and a tenure whose levies another than the holder
    /// bears, on whose objects a direct or apportioned levy is charged, by the keys of bodies in
    /// `actors`.
    ///
    /// # Errors
    ///
    /// The first levy that is not declared or is not a levy on such a succession, or the first
    /// rule of a tenure whose levies are not declared, with its path from the top of
    /// `holdings.json`.
    pub fn resolve_holdings(
        &self,
        holdings: &HoldingsSection,
        actors: &ActorsSection,
        terms: &TermsContext<'_>,
    ) -> Result<(), FieldError> {
        for tenure in &holdings.tenures {
            let within = |error: FieldError| error.within(&format!("tenures[{}]", tenure.id));
            let owes_dues = self.levies.iter().any(|levy| {
                levy.due()
                    .is_some_and(|due| due.tenure.as_ref().is_none_or(|id| *id == tenure.id))
            });
            let no_dues = "no due is charged on every holding of the tenure or on single holdings";
            if !owes_dues
                && tenure
                    .forfeiture
                    .as_ref()
                    .is_some_and(|forfeiture| forfeiture.arrears.is_some())
            {
                return Err(within(FieldError::new(
                    "forfeiture.arrears",
                    format!("{no_dues}, so a holding under it has no dues to fall into arrears"),
                )));
            }
            if matches!(tenure.levies, Some(Bearer::Superior | Bearer::Creditor))
                && !self
                    .levies
                    .iter()
                    .any(|levy| levy.charged_on_holdings(holdings, actors))
            {
                return Err(within(FieldError::new(
                    "levies",
                    "no direct or apportioned levy is charged on holdings, by their assessment or \
                     frontage, so no levy other than a due is charged on the object for another \
                     than the holder to bear",
                )));
            }
            let Some(regrant) = &tenure.regrant else {
                continue;
            };
            regrant
                .check(terms.switches, |rule| match rule {
                    Regrant::Heir {
                        levy: Some(levy), ..
                    } => {
                        let found = self.levy(levy, "levy")?;
                        if found
                            .event()
                            .is_some_and(|event| event.event.succession_to(&tenure.id))
                        {
                            Ok(())
                        } else {
                            Err(FieldError::new(
                                "levy",
                                format!(
                                    "the charge an heir pays to enter is a levy on a succession \
                                     to holdings of `{}`, and `{levy}` is not one",
                                    tenure.id
                                ),
                            ))
                        }
                    }
                    Regrant::Let { .. } if !owes_dues => Err(FieldError::new(
                        "kind",
                        format!("{no_dues}, so there are no dues for a taker to pay"),
                    )),
                    _ => Ok(()),
                })
                .map_err(|error| within(error.within("regrant")))?;
        }
        Ok(())
    }

    /// Resolves where the free part of each rule of succession in `holdings` goes: every class
    /// of `society` whose households can come to the rule, by its classes and statuses and those
    /// of the rules before it, gives some gift of the free part of an estate.
    ///
    /// # Errors
    ///
    /// The first rule of succession with a free part that a household of some class can come to
    /// whose class gives no gift of the free part, with its path from the top of
    /// `holdings.json`.
    pub fn resolve_free_parts(
        &self,
        holdings: &HoldingsSection,
        society: &SocietySection,
    ) -> Result<(), FieldError> {
        for (at, rule) in holdings.succession.iter().enumerate() {
            if rule.free.is_none() {
                continue;
            }
            for class in &society.classes {
                if holdings.reaches(at, &class.id, society)
                    && !self
                        .gifts
                        .iter()
                        .any(|gift| gift.of_free_part() && gift.given_by(&class.id))
                {
                    return Err(FieldError::new(
                        format!("succession[{at}].free"),
                        format!(
                            "households of the class `{}` come to the rule, and no gift that \
                             they give takes the free part of an estate",
                            class.id
                        ),
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Checks that a levy named in the field `field` is paid to a labour obligation's creditor, who
/// `does` by it: an actor of the creditor's kind receives it, or the receipts are assigned to the
/// creditor's office or to a household.
fn check_creditor(
    levy: &Levy,
    creditor: &Creditor,
    holdings: &HoldingsSection,
    field: &str,
    does: &str,
) -> Result<(), FieldError> {
    let (paid, whom) = match creditor {
        Creditor::Actor { actor_kind } => (
            levy.received_by(actor_kind, holdings),
            format!("actors of the kind `{actor_kind}`"),
        ),
        Creditor::Office { office } => (
            levy.actor_kind.is_some()
                && levy.payee
                    == Some(LevyPayee::Office {
                        office: office.clone(),
                    }),
            format!("the holder of `{office}`"),
        ),
        Creditor::Household {} => (
            match &levy.actor_kind {
                Some(_) => levy.payee == Some(LevyPayee::Household {}),
                None => levy
                    .superiors_tenure(holdings)
                    .is_some_and(|tenure| tenure.superior == (Superior::Any {})),
            },
            "a household".to_owned(),
        ),
    };
    if paid {
        Ok(())
    } else {
        Err(FieldError::new(
            field,
            format!(
                "the obligation's creditor {does}, and `{}` is not paid to {whom}",
                levy.id
            ),
        ))
    }
}

/// Checks a levy, in the order of its fields.
fn check_levy(levy: &Levy, sections: &Sections<'_>) -> Result<(), FieldError> {
    let actors = sections.actors;
    check_when(levy.when.as_ref(), sections.terms.switches)?;
    let kind = match &levy.actor_kind {
        Some(kind) => Some(actors.actor_kind(kind, "actor_kind")?),
        None if levy.due().is_some_and(|due| due.tenure.is_some()) => None,
        None => {
            return Err(FieldError::new(
                "actor_kind",
                "only a due charged on every holding of a tenure has no kind of actor that lays \
                 it, being paid to the superior of each holding",
            ));
        }
    };
    match &levy.base {
        LevyBase::Due(due) => due::check_due(levy, due, sections),
        LevyBase::Direct(direct) => direct::check_direct(levy, direct, sections),
        LevyBase::Apportioned(apportioned) => {
            apportioned::check_apportioned(levy, apportioned, sections)
        }
        LevyBase::Event(event) => event::check_event(levy, event, sections),
    }
    .map_err(|error| error.within("base"))?;
    if let Some(payee) = &levy.payee {
        if kind.is_none() {
            return Err(FieldError::new(
                "payee",
                "the due is paid to the superior of each holding, so it has no other payee",
            ));
        }
        check_payee(payee, actors).map_err(|error| error.within("payee"))?;
    }
    check_terms(&levy.terms, sections).map_err(|error| error.within("terms"))?;
    actors.resolve_redemption(&levy.terms, "terms")?;
    check_laying(levy, sections)?;
    for (at, surcharge) in levy.surcharges.iter().enumerate() {
        let within = |error: FieldError| error.within(&format!("surcharges[{at}]"));
        if levy.surcharges[..at]
            .iter()
            .any(|earlier| earlier.purpose == surcharge.purpose)
        {
            return Err(within(FieldError::new(
                "purpose",
                "an earlier surcharge is for the same purpose",
            )));
        }
        if let SurchargePurpose::Fund { fund } = &surcharge.purpose {
            let Some(kind) = kind else {
                return Err(within(FieldError::new(
                    "purpose.fund",
                    "no kind of actor lays the levy, so it has no funds to receive a surcharge",
                )));
            };
            kind.fund(fund, "purpose.fund").map_err(within)?;
        }
        share(&surcharge.share, 1000, "a surcharge", "share").map_err(within)?;
    }
    if let Some(liable) = &levy.liable {
        if kind.is_none() && liable.residence.is_some() {
            return Err(FieldError::new(
                "liable.residence",
                "no kind of actor lays the levy, so it has no jurisdiction to reside in",
            ));
        }
        check_liability(liable, sections).map_err(|error| error.within("liable"))?;
    }
    for (at, exemption) in levy.exemptions.iter().enumerate() {
        let within = |error: FieldError| error.within(&format!("exemptions[{at}]"));
        let passing = levy.event().map(|event| &event.event);
        check_exemption(
            exemption,
            &levy.exemptions[..at],
            sections.society,
            passing.is_some_and(LevyEvent::passes_estate),
        )
        .map_err(within)?;
        if let (
            Exempted::Kin { heir },
            Some(LevyEvent::Succession {
                heir: Some(charged),
                ..
            }),
        ) = (&exemption.by, passing)
            && heir != charged
        {
            return Err(within(FieldError::new(
                "by.heir",
                "the levy is charged on other heirs only, so the exemption applies to none",
            )));
        }
        if let Exempted::Office { office } = &exemption.by {
            actors.office(office, "by.office").map_err(within)?;
        }
    }
    if let Some(bounds) = &levy.bounds {
        check_bounds(bounds).map_err(|error| error.within("bounds"))?;
    }
    if let Some(collection) = &levy.collection {
        collection
            .check(sections.terms.switches, |ways| {
                collection::check_collection(levy, ways, sections)
            })
            .map_err(|error| error.within("collection"))?;
    }
    if let Some(compliance) = &levy.compliance {
        share(compliance, 1000, "a share that pays", "compliance")?;
    }
    for (at, remission) in levy.remission.iter().enumerate() {
        check_remission(levy, remission, &levy.remission[..at], sections)
            .map_err(|error| error.within(&format!("remission[{at}]")))?;
    }
    if let Some(answers) = levy.answers {
        collection::check_answers(levy, answers, sections)?;
    }
    Ok(())
}

/// Checks a payee other than the actor that lays the levy.
fn check_payee(payee: &LevyPayee, actors: &ActorsSection) -> Result<(), FieldError> {
    match payee {
        LevyPayee::Joint { payees } => {
            if payees.len() < 2 {
                return Err(FieldError::new("payees", "joint payees are at least two"));
            }
            let mut total = 0;
            for (at, payee) in payees.iter().enumerate() {
                let within = |error: FieldError| error.within(&format!("payees[{at}]"));
                actors
                    .actor_kind(&payee.actor_kind, "actor_kind")
                    .map_err(within)?;
                if payees[..at]
                    .iter()
                    .any(|earlier| earlier.actor_kind == payee.actor_kind)
                {
                    return Err(within(FieldError::new(
                        "actor_kind",
                        format!("`{}` is already a payee", payee.actor_kind),
                    )));
                }
                share(&payee.share, 999, "a share", "share").map_err(within)?;
                total += payee.share.get();
            }
            if total != 1000 {
                return Err(FieldError::new(
                    "payees",
                    format!("the shares come to {total}, not 1000"),
                ));
            }
        }
        LevyPayee::Office { office } => {
            actors.office(office, "office")?;
        }
        LevyPayee::Household {} => {}
    }
    Ok(())
}

/// Checks a levy's terms: they check as any obligation's do, owe nothing in days of labour, which
/// a labour obligation (M33) owes, and deliver to declared kinds of store.
fn check_terms(terms: &ObligationTerms, sections: &Sections<'_>) -> Result<(), FieldError> {
    terms.check(sections.terms)?;
    if let Some((field, _)) = terms.labour_groups().into_iter().next() {
        return Err(FieldError::new(
            field,
            "days of labour owed by rule are a labour obligation, not a levy",
        ));
    }
    for (field, store_kind) in terms.store_kinds() {
        sections.markets.store_kind(store_kind, &field)?;
    }
    Ok(())
}

/// Checks when a levy is laid: a levy on an event at its event, and any other on dates, each a
/// date expression that checks and given once, or on an occasion.
fn check_laying(levy: &Levy, sections: &Sections<'_>) -> Result<(), FieldError> {
    let event = levy.event().is_some();
    match (&levy.dates[..], &levy.occasion) {
        ([], None) if !event => {
            return Err(FieldError::new(
                "dates",
                "the levy is laid neither on dates nor on an occasion, so it is never laid",
            ));
        }
        ([_, ..], Some(_)) => {
            return Err(FieldError::new(
                "occasion",
                "the levy is laid on dates, so it is not also laid on an occasion",
            ));
        }
        ([_, ..], None) | ([], Some(_)) if event => {
            let field = if levy.dates.is_empty() {
                "occasion"
            } else {
                "dates"
            };
            return Err(FieldError::new(
                field,
                "a levy on an event is laid when the event occurs, not on dates or an occasion",
            ));
        }
        _ => {}
    }
    for (at, date) in levy.dates.iter().enumerate() {
        let field = format!("dates[{at}]");
        check_dates(date, sections.terms, sections.production)
            .map_err(|error| error.within(&field))?;
        if levy.dates[..at].contains(date) {
            return Err(FieldError::new(field, "the date is already given"));
        }
    }
    if let Some(LevyOccasion::Chance { chance }) = &levy.occasion {
        let within = |error: FieldError| error.within("occasion.chance");
        at_least_one(chance, "a chance").map_err(within)?;
        if chance.get() >= 1000 {
            return Err(within(FieldError::new(
                "",
                "a chance of every year is no chance, so the levy is laid on a date instead",
            )));
        }
    }
    Ok(())
}

/// Checks who is liable to a levy: at least one condition; a key that some status gives; declared
/// classes, given once; and bands of the assessment, given once.
fn check_liability(liable: &Liability, sections: &Sections<'_>) -> Result<(), FieldError> {
    if liable.key.is_none()
        && liable.classes.is_empty()
        && liable.bands.is_empty()
        && liable.residence.is_none()
    {
        return Err(FieldError::new(
            "",
            "it gives no condition, so it is the same as giving none",
        ));
    }
    if let Some(key) = &liable.key
        && !sections
            .society
            .statuses
            .iter()
            .any(|status| status.keys.get(key.as_str()).is_some())
    {
        return Err(FieldError::new(
            "key",
            format!("no status gives the key `{key}`"),
        ));
    }
    check_unique(&liable.classes, "classes")?;
    for (at, class) in liable.classes.iter().enumerate() {
        sections.society.class(class, &format!("classes[{at}]"))?;
    }
    check_unique(&liable.bands, "bands")?;
    for (at, band) in liable.bands.iter().enumerate() {
        sections.holdings.check_band(
            band,
            &format!("bands[{at}]"),
            "no holder has a band to be liable by",
        )?;
    }
    Ok(())
}

/// Checks the bounds within which a payee sets a levy's rate: at most 999 below, so that the rate
/// is never 0, at most 1,000,000 above, and not 0 both ways, which would let it set nothing.
fn check_bounds(bounds: &RateBounds) -> Result<(), FieldError> {
    at_most(&bounds.below, 999, "a share below the rate").map_err(|error| error.within("below"))?;
    at_most(&bounds.above, 1_000_000, "a share above the rate")
        .map_err(|error| error.within("above"))?;
    if bounds.below.get() == 0 && bounds.above.get() == 0 {
        return Err(FieldError::new(
            "",
            "the payee may move the rate neither down nor up, so it sets nothing",
        ));
    }
    Ok(())
}

/// Checks a way a levy is remitted against those before it.
fn check_remission(
    levy: &Levy,
    remission: &Remission,
    earlier: &[Remission],
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if earlier.iter().any(|other| other.kind() == remission.kind()) {
        return Err(FieldError::new(
            "kind",
            format!("an earlier remission is by {}", remission.kind()),
        ));
    }
    match remission {
        Remission::Loss { above, years } => {
            share(above, 999, "a threshold of loss", "above")?;
            if let Some(years) = years {
                at_least_one(years, "a number of years").map_err(|error| error.within("years"))?;
            }
        }
        Remission::Decay { below } => {
            if !levy
                .apportioned()
                .is_some_and(|apportioned| apportioned.total == (Total::Fixed {}))
            {
                return Err(FieldError::new(
                    "kind",
                    "only the fixed total of an apportioned levy stays as it was set while a \
                     community's households fall in number",
                ));
            }
            share(below, 999, "a share of households", "below")?;
        }
        Remission::Switch { on } => {
            on.check(sections.terms.switches)
                .map_err(|error| error.within("on"))?;
        }
        Remission::Act {} => {}
    }
    Ok(())
}

/// Whether the terms `terms` are in the unit of the assessment of `holdings`, as a rate on it is.
fn assessment_unit(holdings: &HoldingsSection, terms: &ObligationTerms) -> bool {
    match (
        holdings
            .assessment
            .as_ref()
            .map(|assessment| &assessment.denomination),
        &terms.denomination,
    ) {
        (Some(AssessmentDenomination::Money {}), Denomination::Money {}) => true,
        (Some(AssessmentDenomination::Good { good }), Denomination::Good { good: owed }) => {
            good == owed
        }
        _ => false,
    }
}

/// Checks that a share is from 1 to `max`, in the field `field`.
fn share(number: &Number<u32>, max: u32, what: &str, field: &str) -> Result<(), FieldError> {
    let within = |error: FieldError| error.within(field);
    at_least_one(number, what).map_err(within)?;
    at_most(number, max, what).map_err(within)
}

#[cfg(test)]
mod tests;
