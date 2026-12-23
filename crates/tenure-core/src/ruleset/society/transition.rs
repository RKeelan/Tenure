//! Status transitions (mechanism M25): the rules by which a person moves from one status to
//! another, with what prompts the move, the conditions on it, its payment and its consequences.
//! `docs/specs/ruleset.md` specifies the encoding.
//!
//! A person enters a bond by one of the bond's ways of entry, which sets its status, so no
//! transition leads to a bondable status. Every way a person leaves a bond is a transition.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{
    AgeBounds, Power, SocietySection, Status, WealthBounds, at_least_one, check_bounds, check_list,
    is_false,
};
use crate::document::Id;
use crate::fixed::Money;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::{DateExpr, DateRef, Holder, check_unique};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::obligation::{Denomination, ObligationTerms, TermsContext};
use crate::ruleset::production::ProductionSection;
use crate::ruleset::switch::{SwitchCondition, at_most, check_when};

/// A rule that moves a person from one status to another in the same dimension, and optionally
/// sets statuses in other dimensions at the same moment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    /// The transition's identifier.
    pub id: Id,
    /// The status the person leaves.
    pub from: Id,
    /// The status the person takes, of the same dimension as `from`, and not bondable.
    pub to: Id,
    /// Statuses the person takes at the same moment in other dimensions, each in a dimension of
    /// its own, none bondable.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<Id>,
    /// What prompts the transition.
    pub prompt: Prompt,
    /// The condition on a switch under which the transition is present. Absent, it always is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// Bounds on the person's age in years. Absent, any age.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<AgeBounds>,
    /// Bounds on the master's age in years, for a transition out of a bondable status. Absent,
    /// any age.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub master_age: Option<AgeBounds>,
    /// Bounds on the wealth of the person's household, in base units of the money of account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wealth: Option<WealthBounds>,
    /// Statuses of other dimensions than that of `from`, each given once. In each dimension that
    /// one of them is of, the person holds one of them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<Id>,
    /// The most persons one master may free at death, for a transition prompted by the master's
    /// death. Absent, there is no limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cap: Option<Cap>,
    /// The share of cases refused, in thousandths, from 1 to 999. Absent, none is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<Number<u32>>,
    /// What is paid for the transition. Absent, nothing is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment: Option<Payment>,
    /// Whether the members of the person's household who hold `from` follow the person; false if
    /// absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub household: bool,
    /// Where the person goes. Absent, the person stays in the household, as a dependant where it
    /// is a former master's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moves: Option<Move>,
    /// The labour obligations (M33) that the transition creates, each owed only by a person of
    /// the labour group whose days it is of. No two are of one labour group.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labour: Vec<Id>,
    /// The grant of land (M40) made to the person with the transition, declared in the section of
    /// holdings without an occasion of its own. Absent, none is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grant: Option<Id>,
    /// Whether the person owes the former master keep for the master's life; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub keep: bool,
    /// How far the statuses taken pass to children, where that differs from their own flag.
    /// Absent, as each status's flag says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passes: Option<Passing>,
    /// The years after which the statuses taken lapse and the person holds `from` again, at
    /// least 1. Absent, they do not lapse.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lapses: Option<Number<u32>>,
}

impl Transition {
    /// Whether the transition moves everyone its prompt befalls: it has no condition on a
    /// switch, no conditions, no share refused, and, prompted by the master's death, no share
    /// below 1000, no limit to the master's children and no cap.
    #[must_use]
    pub fn is_unconditional(&self) -> bool {
        let whole = match &self.prompt {
            Prompt::MasterDeath { share, children } => {
                !children
                    && self.cap.is_none()
                    && share.as_ref().is_none_or(|share| share.get() == 1000)
            }
            _ => true,
        };
        whole
            && self.when.is_none()
            && self.age.is_none()
            && self.master_age.is_none()
            && self.wealth.is_none()
            && self.statuses.is_empty()
            && self.refused.is_none()
    }
}

impl Declared for Transition {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// What prompts a transition.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Prompt {
    /// A yearly rate among those who meet the conditions.
    Rate {
        /// The share of them who make the transition each year, in thousandths, from 1 to 1000.
        rate: Number<u32>,
    },
    /// A payment the household chooses to make, as a rung of its ladder of wants (M28), which
    /// names the transition.
    Purchase {},
    /// The household's acquiring an asset of a kind, at a rung of its ladder of wants (M28), at
    /// a cost of at least one of `cost` and `share`.
    Asset {
        /// The kind of asset.
        asset: Asset,
        /// The least cost, in base units of the money of account, at least 1.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cost: Option<Number<Money>>,
        /// The least cost as a share of the household's wealth before it acquires the asset, in
        /// thousandths, from 1 to 1000.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
    },
    /// Repayment of what ends a bond on the person's status (M26), as the bond's term gives,
    /// by the person or kin to the master.
    Redemption {},
    /// The end of the years of a bond on the person's status.
    TermEnd {},
    /// The end of the person's term in an office, a term of hire or an institutional household,
    /// or of years served in one.
    Served {
        /// What the person serves in.
        service: Service,
        /// The years served, at least 1. Absent, the transition comes at the end of the term
        /// that the office or the term of hire gives, or at the person's discharge from the
        /// institutional household.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        years: Option<Number<u32>>,
    },
    /// Years running an establishment of a kind (M30), for an actor where one is given.
    Establishment {
        /// The kind of establishment.
        establishment: Id,
        /// The kind of actor (M35) for which the establishment works, such as a ship that
        /// carries its grain. Absent, it may work for anyone.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        actor: Option<Id>,
        /// The years, at least 1.
        years: Number<u32>,
    },
    /// Days of residence in a settlement. Where only some settlements' standing (M52) allows
    /// the transition, its condition `when` names the standing.
    Residence {
        /// The days, at least 1.
        days: Number<u32>,
    },
    /// The master's death.
    MasterDeath {
        /// The share of the master's persons under a bond who make the transition, in
        /// thousandths, from 1 to 1000; 1000 if absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
        /// Whether only the master's children by a woman under the bond make it, with their
        /// mothers; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        children: bool,
    },
    /// The return of a person sold to the outside world under a bond, by redemption by kin or
    /// otherwise.
    Return {},
    /// The person's marriage.
    Marriage {
        /// Statuses, each given once, of which the spouse holds one. Absent, any spouse.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        spouse: Vec<Id>,
        /// The share of marriages that prompt the transition, in thousandths, from 1 to 1000;
        /// 1000 if absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
    },
    /// Default by the person's household on a loan (M49).
    #[serde(rename = "default")]
    LoanDefault {
        /// The kind of loan (M48) defaulted on, which households borrow and which has a rule of
        /// default. Absent, any such kind.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        loan: Option<Id>,
    },
    /// A sentence.
    Sentence {
        /// The share of sentences that prompt the transition, in thousandths, from 1 to 1000;
        /// 1000 if absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
    },
    /// Service in a campaign (M59).
    Campaign {
        /// The share of those who serve who make the transition, in thousandths, from 1 to 1000;
        /// 1000 if absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
        /// The least number of captives the person has taken in campaigns, in all, at least 1,
        /// for a rank won by deeds. Absent, service alone prompts it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        captives: Option<Number<u32>>,
    },
    /// A competition, such as an examination, among those who meet the conditions, which are
    /// those who may enter.
    Competition {
        /// The days on which it is held.
        on: DateExpr,
        /// The number of entrants who pass each time it is held, at least 1.
        passes: Number<u32>,
        /// The weight of an entrant whose household has reached a rung of its ladder of wants
        /// (M28) that prepares the transition, such as schooling, against 1000 for one whose
        /// household has not, above 1000. Absent, every entrant has the same chance.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        prepared: Option<Number<u32>>,
    },
    /// A grant by an actor (M35).
    Grant {
        /// The kind of actor that grants it.
        actor: Id,
        /// The share of those who meet the conditions to whom it is granted each year, in
        /// thousandths, from 1 to 1000. Absent, it is granted by command.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rate: Option<Number<u32>>,
    },
    /// A general act, which moves everyone who holds `from` when a switch takes one of the values,
    /// or an act of remission (M51), which moves those who entered a bond on `from` for a debt.
    /// It has exactly one of `on` and `remission`.
    Act {
        /// The switch and the values that make the act.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        on: Option<SwitchCondition>,
        /// The act of remission in `credit.json`, which releases a bond on `from`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        remission: Option<Id>,
    },
    /// The household's wealth falling below a threshold.
    WealthLost {
        /// The threshold, in base units of the money of account.
        below: Number<Money>,
    },
    /// The end of the person's term in an office (M36).
    OfficeEnded {
        /// The office.
        office: Id,
    },
    /// The person taking up an occupation (M30) that the status forbids on pain of losing it.
    OccupationTaken {
        /// The occupations, at least one, each given once.
        occupations: Vec<Id>,
    },
}

impl Prompt {
    /// The act of remission that prompts the transition, if one does.
    #[must_use]
    pub fn remitted_by(&self) -> Option<&Id> {
        match self {
            Self::Act { remission, .. } => remission.as_ref(),
            _ => None,
        }
    }

    /// The prompt's kind, as the JSON names it.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Rate { .. } => "rate",
            Self::Purchase {} => "purchase",
            Self::Asset { .. } => "asset",
            Self::Redemption {} => "redemption",
            Self::TermEnd {} => "term-end",
            Self::Served { .. } => "served",
            Self::Establishment { .. } => "establishment",
            Self::Residence { .. } => "residence",
            Self::MasterDeath { .. } => "master-death",
            Self::Return {} => "return",
            Self::Marriage { .. } => "marriage",
            Self::LoanDefault { .. } => "default",
            Self::Sentence { .. } => "sentence",
            Self::Campaign { .. } => "campaign",
            Self::Competition { .. } => "competition",
            Self::Grant { .. } => "grant",
            Self::Act { .. } => "act",
            Self::WealthLost { .. } => "wealth-lost",
            Self::OfficeEnded { .. } => "office-ended",
            Self::OccupationTaken { .. } => "occupation-taken",
        }
    }
}

/// A kind of asset whose acquisition prompts a transition, as a rung of a ladder of wants (M28)
/// names one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Asset {
    /// Land.
    Land,
    /// A house.
    House,
    /// A new building (M65).
    Building,
    /// A rent charge (M48).
    RentCharge,
    /// An office or a share of one (M38).
    OfficeShare,
    /// A loan made (M48).
    Loan,
}

/// What a person serves a term in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Service {
    /// An office (M36).
    Office {
        /// The office.
        office: Id,
    },
    /// A term of hire (M31), such as an apprenticeship.
    Hire {
        /// The term of hire.
        hire: Id,
    },
    /// An institutional household (M34), such as a corps of the watch or an army.
    Institution {
        /// The kind of institutional household.
        institution: Id,
    },
}

/// The most persons one master may free at death: at least one of bands and a most.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Cap {
    /// The shares by the number of persons the master holds under bonds, in rising order of that
    /// number. A master who holds fewer than the first band's number is not limited.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bands: Vec<CapBand>,
    /// The most persons, at least 1, whatever the band.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub most: Option<Number<u32>>,
}

/// A band of a cap: a master holding at least the number may free the share of them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CapBand {
    /// The least number of persons held under bonds, at least 1.
    pub at_least: Number<u32>,
    /// The share of them the master may free, in thousandths, from 1 to 1000.
    pub share: Number<u32>,
}

/// A payment for a transition.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Payment {
    /// The terms on which it is stated and paid (M7). Its denomination is not days of labour.
    pub terms: ObligationTerms,
    /// The sum in the unit of the terms' denomination, at least 1.
    pub amount: Number<i64>,
    /// Who pays.
    pub payer: Payer,
    /// Who receives it.
    pub payee: Payee,
    /// For a status an actor sells, the most it sells in a year, at least 1. Absent, there is no
    /// limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yearly: Option<Number<u32>>,
}

/// Who pays for a transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Payer {
    /// The person, from their own property or fund.
    Person,
    /// The person's household.
    Household,
    /// The person's master.
    Master,
}

/// Who receives the payment for a transition.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Payee {
    /// The former master.
    Master {},
    /// The body through which the levies and orders of the status taken pass.
    Body {},
    /// A fund (M37) of an actor (M35).
    Fund {
        /// The kind of actor.
        actor: Id,
        /// The kind of fund.
        fund: Id,
    },
}

/// Where a person goes on a transition.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Move {
    /// To form a household of their own.
    Household {
        /// The share who do, in thousandths, from 1 to 1000; 1000 if absent. The rest stay.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
    },
    /// Into an institutional household (M34).
    Institution {
        /// The kind of institutional household.
        institution: Id,
    },
}

/// How far the statuses a transition gives pass to children.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Passing {
    /// To the person's children, and not to theirs.
    Once,
    /// To every descendant.
    Always,
}

/// Checks that a share is from 1 to 1000, as `what` must be.
fn check_share(share: &Number<u32>, what: &str) -> Result<(), FieldError> {
    at_least_one(share, what)?;
    at_most(share, 1000, "a share in thousandths")
}

/// Checks that a count, where one is given, is at least 1, in the field `field`.
fn count(number: Option<&Number<u32>>, field: &str, what: &str) -> Result<(), FieldError> {
    number.map_or(Ok(()), |number| {
        at_least_one(number, what).map_err(|error| error.within(field))
    })
}

/// Checks days held by a rule that is not an obligation, such as a competition's, by the
/// calendar's rules, and the crops whose harvests they name against the section of production.
pub(crate) fn check_dates(
    on: &DateExpr,
    context: &TermsContext<'_>,
    production: &ProductionSection,
) -> Result<(), FieldError> {
    context.calendar.check_expr(on, Holder::Shared)?;
    for (field, reference) in on.references() {
        if let DateRef::Crop(crop) = reference {
            production.crop(crop, &field)?;
        }
    }
    Ok(())
}

/// Checks bounds on an age.
fn check_age(age: &AgeBounds) -> Result<(), FieldError> {
    check_bounds(
        age.at_least.as_ref().map(|age| i64::from(age.get())),
        age.below.as_ref().map(|age| i64::from(age.get())),
    )
}

impl SocietySection {
    /// The declared transition `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No transition is declared with the identifier `id`.
    pub fn transition(&self, id: &Id, field: &str) -> Result<&Transition, FieldError> {
        self.transitions
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no transition `{id}`")))
    }

    /// Checks that every way of leaving the bond `bond` has a transition out of its status: the
    /// end of its years, repayment, return from the outside world, and the master's death where
    /// the bond does not pass with the master's estate.
    pub(super) fn check_bond_exits(&self, bond: &super::Bond) -> Result<(), FieldError> {
        let exits = |kind: &str| {
            self.transitions.iter().any(|transition| {
                transition.from == bond.status
                    && transition.prompt.kind() == kind
                    && transition.is_unconditional()
            })
        };
        let missing = |field: &str, how: &str, kind: &str| {
            FieldError::new(
                field,
                format!(
                    "{how}, and no transition from `{}` is prompted by `{kind}` for every person \
                     under it",
                    bond.status
                ),
            )
        };
        if let Some(term) = &bond.term {
            if term.years.is_some() && !exits("term-end") {
                return Err(missing(
                    "term.years",
                    "the bond ends after its years",
                    "term-end",
                ));
            }
            if term.repaid.is_some() && !exits("redemption") {
                return Err(missing(
                    "term.repaid",
                    "the bond ends when it is repaid",
                    "redemption",
                ));
            }
        }
        if bond
            .outside_sale
            .as_ref()
            .and_then(|sale| sale.returns.as_ref())
            .is_some_and(|returns| returns.get() > 0)
            && !exits("return")
        {
            return Err(missing(
                "outside_sale.returns",
                "some of those sold to the outside world return",
                "return",
            ));
        }
        if !bond.powers.contains(&Power::Bequeath) && !exits("master-death") {
            return Err(missing(
                "powers",
                "the master may not bequeath a person under the bond, so it ends at the master's \
                 death",
                "master-death",
            ));
        }
        Ok(())
    }

    /// Checks the transition `transition`, after the statuses, dimensions and bonds, against the
    /// section of production for the crops its dates name.
    pub(super) fn check_transition(
        &self,
        transition: &Transition,
        context: &TermsContext<'_>,
        production: &ProductionSection,
    ) -> Result<(), FieldError> {
        let (from, to) = self.check_pair(transition)?;
        self.check_also(transition, to)?;
        self.check_prompt(transition, from, context, production)
            .map_err(|error| error.within("prompt"))?;
        check_when(transition.when.as_ref(), context.switches)?;
        self.check_conditions(transition, from)?;
        if let Some(payment) = &transition.payment {
            let has_means = from.holds_property || self.bonded(from, |bond| bond.fund);
            check_payment(payment, transition, from, to, has_means, context)
                .map_err(|error| error.within("payment"))?;
        } else if matches!(transition.prompt, Prompt::Purchase {}) {
            return Err(FieldError::new(
                "payment",
                "a transition the household purchases has a payment",
            ));
        }
        let given = || {
            transition
                .also
                .iter()
                .filter_map(|id| self.statuses.get(id.as_str()))
                .chain([to])
        };
        let all_pass = given().all(|status| status.passes_to_children);
        check_consequences(transition, from, all_pass)?;
        if transition.grant.is_some() {
            if let Some(status) = given().find(|status| !status.holds_property) {
                return Err(FieldError::new(
                    "grant",
                    format!(
                        "a holder of `{}` holds no property, so cannot be granted land",
                        status.id
                    ),
                ));
            }
            if transition.lapses.is_some() && !from.holds_property {
                return Err(FieldError::new(
                    "grant",
                    format!(
                        "the statuses the transition gives lapse, and a holder of `{}` holds no \
                         property, so cannot keep the land",
                        from.id
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Checks a transition's `from` and `to`: both declared, different, of one dimension, and
    /// `to` not bondable.
    fn check_pair<'a>(
        &'a self,
        transition: &Transition,
    ) -> Result<(&'a Status, &'a Status), FieldError> {
        let from = self.status(&transition.from, "from")?;
        let to = self.status(&transition.to, "to")?;
        if from.id == to.id {
            return Err(FieldError::new(
                "to",
                "a transition leads to another status",
            ));
        }
        if from.dimension != to.dimension {
            return Err(FieldError::new(
                "to",
                format!(
                    "`{}` is a status of the dimension `{}`, and `{}` of `{}`",
                    to.id, to.dimension, from.id, from.dimension
                ),
            ));
        }
        not_bondable(to, "to")?;
        Ok((from, to))
    }

    /// Checks the statuses a transition also gives: each declared, not bondable, and in a
    /// dimension of its own, other than that of `to`.
    fn check_also(&self, transition: &Transition, to: &Status) -> Result<(), FieldError> {
        let mut dimensions = vec![&to.dimension];
        for (at, id) in transition.also.iter().enumerate() {
            let field = format!("also[{at}]");
            let status = self.status(id, &field)?;
            not_bondable(status, &field)?;
            if dimensions.contains(&&status.dimension) {
                return Err(FieldError::new(
                    field,
                    format!(
                        "the transition already gives a status of the dimension `{}`",
                        status.dimension
                    ),
                ));
            }
            dimensions.push(&status.dimension);
        }
        Ok(())
    }

    /// Whether a bond on the status `status` meets `test`.
    fn bonded(&self, status: &Status, test: impl Fn(&super::Bond) -> bool) -> bool {
        self.bonds
            .iter()
            .any(|bond| bond.status == status.id && test(bond))
    }

    fn check_prompt(
        &self,
        transition: &Transition,
        from: &Status,
        context: &TermsContext<'_>,
        production: &ProductionSection,
    ) -> Result<(), FieldError> {
        let no_bond = |what: &str| {
            Err(FieldError::new(
                "kind",
                format!("no bond on the status `{}` {what}", from.id),
            ))
        };
        let share = |share: &Option<Number<u32>>, what: &str| {
            share.as_ref().map_or(Ok(()), |share| {
                check_share(share, what).map_err(|error| error.within("share"))
            })
        };
        match &transition.prompt {
            Prompt::Rate { rate } => {
                check_share(rate, "a rate").map_err(|error| error.within("rate"))
            }
            Prompt::Grant { rate, .. } => rate.as_ref().map_or(Ok(()), |rate| {
                check_share(rate, "a rate").map_err(|error| error.within("rate"))
            }),
            Prompt::Redemption {} => {
                if !self.bonded(from, |bond| {
                    bond.term.as_ref().is_some_and(|term| term.repaid.is_some())
                }) {
                    return no_bond("ends when it is repaid");
                }
                if transition.payment.is_some() {
                    return Err(FieldError::new(
                        "kind",
                        "what redeems a person is the bond's, so a redemption has no payment",
                    ));
                }
                Ok(())
            }
            Prompt::TermEnd {} => {
                if self.bonded(from, |bond| {
                    bond.term.as_ref().is_some_and(|term| term.years.is_some())
                }) {
                    Ok(())
                } else {
                    no_bond("ends after a number of years")
                }
            }
            Prompt::Return {} => {
                if self.bonded(from, |bond| {
                    bond.outside_sale
                        .as_ref()
                        .and_then(|sale| sale.returns.as_ref())
                        .is_some_and(|returns| returns.get() > 0)
                }) {
                    Ok(())
                } else {
                    no_bond("has persons sold to the outside world who return")
                }
            }
            Prompt::MasterDeath { share: of, .. } => {
                if !from.bondable {
                    return Err(FieldError::new(
                        "kind",
                        format!("a holder of `{}` has no master", from.id),
                    ));
                }
                share(of, "a share")
            }
            Prompt::Marriage { spouse, share: of } => {
                check_unique(spouse, "spouse")?;
                for (at, id) in spouse.iter().enumerate() {
                    self.status(id, &format!("spouse[{at}]"))?;
                }
                share(of, "a share")
            }
            Prompt::Sentence { share: of } => share(of, "a share"),
            Prompt::Campaign {
                share: of,
                captives,
            } => {
                share(of, "a share")?;
                count(captives.as_ref(), "captives", "a number of captives")
            }
            Prompt::Asset {
                cost, share: of, ..
            } => {
                if cost.is_none() && of.is_none() {
                    return Err(FieldError::new("", "it gives no cost and no share"));
                }
                if cost.as_ref().is_some_and(|cost| cost.get().0 < 1) {
                    return Err(FieldError::new("cost", "a cost is at least 1"));
                }
                share(of, "a share")
            }
            Prompt::Served { years, .. } => count(years.as_ref(), "years", "a number of years"),
            Prompt::Establishment { years, .. } => count(Some(years), "years", "a number of years"),
            Prompt::Residence { days } => count(Some(days), "days", "a number of days"),
            Prompt::Competition {
                on,
                passes,
                prepared,
            } => {
                check_dates(on, context, production).map_err(|error| error.within("on"))?;
                count(Some(passes), "passes", "a number of passes")?;
                if prepared.as_ref().is_some_and(|weight| weight.get() <= 1000) {
                    return Err(FieldError::new(
                        "prepared",
                        "the weight of a prepared entrant is above 1000, that of one who is not",
                    ));
                }
                Ok(())
            }
            Prompt::Act { on, remission } => match (on, remission) {
                (Some(on), None) => on
                    .check(context.switches)
                    .map_err(|error| error.within("on")),
                (None, Some(_)) => Ok(()),
                _ => Err(FieldError::new(
                    "kind",
                    "an act has exactly one of a switch and an act of remission",
                )),
            },
            Prompt::OccupationTaken { occupations } => {
                check_list(occupations, "occupations", "occupation")
            }
            Prompt::Purchase {}
            | Prompt::LoanDefault { .. }
            | Prompt::WealthLost { .. }
            | Prompt::OfficeEnded { .. } => Ok(()),
        }
    }

    /// Checks a transition's conditions: its bounds, its statuses, its cap and its share refused.
    fn check_conditions(&self, transition: &Transition, from: &Status) -> Result<(), FieldError> {
        if let Some(age) = &transition.age {
            check_age(age).map_err(|error| error.within("age"))?;
        }
        if let Some(age) = &transition.master_age {
            if !from.bondable {
                return Err(FieldError::new(
                    "master_age",
                    format!("a holder of `{}` has no master", from.id),
                ));
            }
            check_age(age).map_err(|error| error.within("master_age"))?;
        }
        if let Some(wealth) = &transition.wealth {
            check_bounds(
                wealth.at_least.as_ref().map(|wealth| wealth.get().0),
                wealth.below.as_ref().map(|wealth| wealth.get().0),
            )
            .map_err(|error| error.within("wealth"))?;
        }
        check_unique(&transition.statuses, "statuses")?;
        for (at, id) in transition.statuses.iter().enumerate() {
            let field = format!("statuses[{at}]");
            let status = self.status(id, &field)?;
            if status.dimension == from.dimension {
                return Err(FieldError::new(
                    field,
                    format!(
                        "`{id}` is a status of the dimension `{}`, in which the person holds `{}`",
                        status.dimension, from.id
                    ),
                ));
            }
        }
        if let Some(cap) = &transition.cap {
            if !matches!(transition.prompt, Prompt::MasterDeath { .. }) {
                return Err(FieldError::new(
                    "cap",
                    "a cap limits those freed at a master's death, and the transition is not \
                     prompted by it",
                ));
            }
            check_cap(cap).map_err(|error| error.within("cap"))?;
        }
        if let Some(refused) = &transition.refused {
            let within = |error: FieldError| error.within("refused");
            at_least_one(refused, "a share refused").map_err(within)?;
            at_most(refused, 999, "a share refused").map_err(within)?;
        }
        Ok(())
    }
}

/// Checks that the status `status`, which a transition gives, is not bondable.
fn not_bondable(status: &Status, field: &str) -> Result<(), FieldError> {
    if status.bondable {
        return Err(FieldError::new(
            field,
            format!(
                "`{}` is bondable, and a person takes it by entering a bond, not by a transition",
                status.id
            ),
        ));
    }
    Ok(())
}

/// Checks a cap: it gives bands or a most, its bands rise and each share is from 1 to 1000.
fn check_cap(cap: &Cap) -> Result<(), FieldError> {
    if cap.bands.is_empty() && cap.most.is_none() {
        return Err(FieldError::new("", "it gives no band and no most"));
    }
    for (at, band) in cap.bands.iter().enumerate() {
        let field = format!("bands[{at}]");
        at_least_one(&band.at_least, "a number of persons")
            .map_err(|error| error.within(&format!("{field}.at_least")))?;
        if at > 0 && cap.bands[at - 1].at_least.get() >= band.at_least.get() {
            return Err(FieldError::new(
                format!("{field}.at_least"),
                "the bands are in rising order of the number of persons",
            ));
        }
        check_share(&band.share, "a share")
            .map_err(|error| error.within(&format!("{field}.share")))?;
    }
    if let Some(most) = &cap.most {
        at_least_one(most, "the most").map_err(|error| error.within("most"))?;
    }
    Ok(())
}

/// Checks a transition's payment.
fn check_payment(
    payment: &Payment,
    transition: &Transition,
    from: &Status,
    to: &Status,
    has_means: bool,
    context: &TermsContext<'_>,
) -> Result<(), FieldError> {
    if matches!(payment.terms.denomination, Denomination::Labour { .. }) {
        return Err(FieldError::new(
            "terms.denomination",
            "a payment is paid, and days of labour are served, not paid",
        ));
    }
    payment
        .terms
        .check(context)
        .map_err(|error| error.within("terms"))?;
    if payment.amount.get() < 1 {
        return Err(FieldError::new("amount", "a payment is at least 1"));
    }
    let masterless =
        |field: &str| FieldError::new(field, format!("a holder of `{}` has no master", from.id));
    if payment.payer == Payer::Master && !from.bondable {
        return Err(masterless("payer"));
    }
    if payment.payer == Payer::Person && !has_means {
        return Err(FieldError::new(
            "payer",
            format!(
                "a holder of `{}` holds no property, and no bond on the status gives a fund",
                from.id
            ),
        ));
    }
    match &payment.payee {
        Payee::Master {} if !from.bondable => return Err(masterless("payee")),
        Payee::Master {} if payment.payer == Payer::Master => {
            return Err(FieldError::new(
                "payee",
                "the master does not pay the master",
            ));
        }
        Payee::Body {} if to.body.is_none() => {
            return Err(FieldError::new(
                "payee",
                format!("the status `{}` has no body", to.id),
            ));
        }
        _ => {}
    }
    if let Some(yearly) = &payment.yearly {
        if !matches!(transition.prompt, Prompt::Purchase {})
            || matches!(payment.payee, Payee::Master {})
        {
            return Err(FieldError::new(
                "yearly",
                "only a status that an actor sells is limited to a number a year",
            ));
        }
        at_least_one(yearly, "a number a year").map_err(|error| error.within("yearly"))?;
    }
    Ok(())
}

/// Checks a transition's consequences.
fn check_consequences(
    transition: &Transition,
    from: &Status,
    all_pass: bool,
) -> Result<(), FieldError> {
    match &transition.moves {
        Some(_) if transition.household => {
            return Err(FieldError::new(
                "moves",
                "the household follows the person, so the person does not leave it",
            ));
        }
        Some(Move::Household { share: Some(share) }) => {
            check_share(share, "a share").map_err(|error| error.within("moves.share"))?;
        }
        _ => {}
    }
    if transition.household && from.bondable {
        return Err(FieldError::new(
            "household",
            format!(
                "a holder of `{}` lives in the master's household, which does not follow",
                from.id
            ),
        ));
    }
    if transition.keep && !from.bondable {
        return Err(FieldError::new(
            "keep",
            format!(
                "keep is owed to a former master, and a holder of `{}` has none",
                from.id
            ),
        ));
    }
    if transition.passes == Some(Passing::Always) && all_pass {
        return Err(FieldError::new(
            "passes",
            "every status the transition gives passes to children of itself",
        ));
    }
    if let Some(lapses) = &transition.lapses {
        if from.bondable {
            return Err(FieldError::new(
                "lapses",
                format!(
                    "a person whose statuses lapsed would hold `{}` again with no bond",
                    from.id
                ),
            ));
        }
        at_least_one(lapses, "a term in years").map_err(|error| error.within("lapses"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
