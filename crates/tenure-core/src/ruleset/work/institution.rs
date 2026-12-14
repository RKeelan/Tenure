//! Kinds of institutional household (mechanism M34): households of non-kin kept by an actor that
//! houses, feeds and sometimes pays their members, such as a garrison, a court, a religious
//! house, a hospital or a school. `docs/specs/ruleset.md` specifies the encoding.
//!
//! A kind says who keeps it, how many places it has, who its members are, how they are
//! admitted, how long they stay and where they go, whether they live in, how they are supported,
//! what work they do, and when and where it is present, how it lodges and how it is funded.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

mod presence;

pub use presence::{Funding, Hosts, Lodging, Presence, Schedule};

use super::WorkSection;
use super::labour::{RationGood, check_ration, counted_good};
use crate::document::Id;
use crate::fixed::Money;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::{at_least_one, is_false};
use crate::ruleset::markets::{Carrier, MarketsSection};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::money::positive_money;
use crate::ruleset::number::Number;
use crate::ruleset::obligation::TermsContext;
use crate::ruleset::society::{AgeBounds, Move, Prompt, Service, SocietySection, check_bounds};
use crate::ruleset::switch::{SwitchCondition, Switched, at_most, check_when};

/// A kind of institutional household (M34). It has no class.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InstitutionKind {
    /// The kind's identifier.
    pub id: Id,
    /// The kind of actor (M35) that keeps it. Absent, it has no keeper, as a gathering of
    /// visitors who pay their own way has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keeper: Option<Id>,
    /// The building type (M55) that houses it. Absent, it has no building of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub building: Option<Id>,
    /// How many places it has.
    pub places: Switched<Places>,
    /// Who its members may be. Absent, anyone may.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub members: Option<Members>,
    /// The animals it keeps, which need food, each good once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub animals: Vec<Animal>,
    /// Whether the members' families live with them as attached households, which remain
    /// ordinary households; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub families: bool,
    /// The ways in which members are admitted, none twice. Absent, it admits no one here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub admission: Vec<Admission>,
    /// How long a member stays.
    pub stay: Stay,
    /// Where a member who leaves alive goes. Absent, back to the household the member came from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit: Option<Exit>,
    /// Whether the members live in; full if absent.
    #[serde(default, skip_serializing_if = "Residence::is_full")]
    pub residence: Residence,
    /// How the keeper supports the members. Absent, the members support themselves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support: Option<Support>,
    /// The work the members do. Absent, they do none for the keeper.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work: Option<InstitutionWork>,
    /// When and where it is present, how it lodges and how it is funded. Absent, it is here always,
    /// in its own building, funded by its keeper here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub presence: Option<Presence>,
}

impl Declared for InstitutionKind {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// How many places an institutional household has.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Places {
    /// A fixed number.
    Fixed {
        /// The number, at least 1.
        count: Number<u32>,
    },
    /// A number for each thousand residents of the settlement.
    PerThousand {
        /// The number, at least 1.
        count: Number<u32>,
    },
    /// A number for each establishment of a kind that it serves, as a hospital of a guild
    /// serves its masters' shops.
    PerEstablishment {
        /// The number, at least 1.
        count: Number<u32>,
        /// The kind of establishment (M30).
        establishment_kind: Id,
    },
}

/// Who the members of an institutional household may be.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Members {
    /// The labour groups (M32) of the members, each given once. Absent, every group.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Id>,
    /// The statuses (M25) the members hold, each given once. Absent, any status.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<Id>,
}

/// An animal an institutional household keeps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Animal {
    /// The animal, a good counted in items.
    pub good: Id,
    /// The heads kept for each place, in thousandths, at least 1.
    pub heads: Number<u32>,
}

/// A way in which an institutional household admits members.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Admission {
    /// Hire under a term of hire (M31).
    Hire {
        /// The term of hire.
        hire: Id,
    },
    /// A status transition (M25), such as ordination or enlistment, that moves the person into
    /// a household of the kind.
    Transition {
        /// The transition.
        transition: Id,
    },
    /// A bond (M26), the household of the kind being the master.
    Bond {
        /// The kind of bond.
        bond: Id,
    },
    /// A test of need, up to the places: every need given, at least one.
    Need {
        /// Whether the sick are admitted; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        sick: bool,
        /// The age in years, at least 1, from which the old are admitted. Absent, they are not
        /// admitted for their age.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        old: Option<Number<u32>>,
        /// Whether the destitute are admitted; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        destitute: bool,
    },
    /// A cohort: a share of the young of a status, taken at an age for the term of years that the
    /// kind's stay gives, as into a young men's house, a temple school or a novitiate.
    Cohort {
        /// The status.
        status: Id,
        /// The share taken, in thousandths, from 1 to 1000.
        share: Number<u32>,
        /// The age at which they are taken, in years, at least 1.
        age: Number<u32>,
    },
    /// A fee paid by the entrant's household to the keeper, for board for life.
    Fee {
        /// The fee, in base units of the money of account, at least 1.
        fee: Number<Money>,
    },
    /// Recruitment.
    Recruitment(Box<Recruitment>),
}

impl Admission {
    /// The kind of admission, and the term of hire, transition, kind of bond or status it names.
    fn key(&self) -> (&'static str, Option<&Id>) {
        match self {
            Self::Hire { hire } => ("hire", Some(hire)),
            Self::Transition { transition } => ("transition", Some(transition)),
            Self::Bond { bond } => ("bond", Some(bond)),
            Self::Need { .. } => ("need", None),
            Self::Cohort { status, .. } => ("cohort", Some(status)),
            Self::Fee { .. } => ("fee", None),
            Self::Recruitment(_) => ("recruitment", None),
        }
    }
}

/// Recruitment into an institutional household.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Recruitment {
    /// A condition on a switch under which it recruits, such as a call to arms. Absent, it
    /// always does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The share of those eligible who are recruited each year, in thousandths, from 1 to 1000.
    /// A switched value, which gives a higher rate in dearth.
    pub rate: Switched<Number<u32>>,
    /// Bounds on the age in years of those eligible. Absent, any age.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<AgeBounds>,
    /// The statuses (M25) of those eligible, each given once. Absent, any status.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<Id>,
    /// The bounty paid to a recruit, in base units of the money of account, at least 1. Absent,
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounty: Option<Number<Money>>,
    /// Whether persons also enter by sentence; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub sentence: bool,
    /// Where recruitment is compulsory, the recruits that each thousand households furnish a
    /// year, at least 1. Absent, it is voluntary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quota: Option<Number<u32>>,
}

/// How long a member of an institutional household stays.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Stay {
    /// A term of years.
    Term {
        /// The years, at least 1.
        years: Number<u32>,
    },
    /// For life.
    Life {},
    /// Until recovery or death, as in a hospital.
    Recovery {
        /// The share who recover each month, in thousandths, at least 1.
        recovery: Number<u32>,
        /// The share who die each month, in thousandths, at least 1, the two together at most
        /// 1000.
        death: Number<u32>,
    },
}

/// Where a member of an institutional household who leaves alive goes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Exit {
    /// Where the member goes.
    pub to: ExitTo,
    /// The bounty paid to the leaver, in base units of the money of account, at least 1.
    /// Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounty: Option<Number<Money>>,
    /// The grant of a holding (M40) made to the leaver. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grant: Option<Id>,
}

/// Where a member of an institutional household who leaves alive goes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ExitTo {
    /// Back to the household the member came from.
    Home {},
    /// To a new household here.
    Household {},
    /// To another settlement.
    Away {},
    /// Into bound service, under a kind of bond (M26).
    Bond {
        /// The kind of bond.
        bond: Id,
    },
}

/// Whether the members of an institutional household live in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Residence {
    /// They live and eat in.
    #[default]
    Full,
    /// They live in part, eating at home.
    Part,
}

impl Residence {
    /// Whether the members live in fully.
    fn is_full(&self) -> bool {
        *self == Self::Full
    }
}

/// How the keeper of an institutional household supports its members.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Support {
    /// The daily rations, by labour group and, where it differs by rank, by occupation, no two
    /// for the same group and occupation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rations: Vec<Ration>,
    /// The terms of hire (M31) on which members are paid, each given once and of an occupation
    /// the members follow.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pay: Vec<Id>,
    /// Where the goods of the rations come from, each kind once, at least one where there are
    /// rations and none where there are not.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supply: Vec<Supply>,
    /// The kind of fund (M37) of the endowment that supports it. Absent, it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub endowment: Option<Id>,
}

/// A daily ration for the members of a labour group.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ration {
    /// The labour group (M32).
    pub group: Id,
    /// The occupation (M30), for a ration by rank. Absent, every member of the group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occupation: Option<Id>,
    /// The goods of the ration, at least one, each good once.
    pub goods: Vec<RationGood>,
}

/// Where the goods of an institutional household's rations come from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Supply {
    /// Bought at market.
    Market {},
    /// Issued from the keeper's stores.
    Stores {},
    /// Taken by a compulsory purchase (M43).
    Compulsory {
        /// The compulsory purchase.
        purchase: Id,
    },
    /// Grown on land attached to it.
    Land {},
}

impl Supply {
    /// The kind of supply.
    fn kind(&self) -> &'static str {
        match self {
            Self::Market {} => "market",
            Self::Stores {} => "stores",
            Self::Compulsory { .. } => "compulsory",
            Self::Land {} => "land",
        }
    }
}

/// The work the members of an institutional household do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InstitutionWork {
    /// The occupations (M30) the members follow, at least one, each given once.
    pub occupations: Vec<Id>,
    /// Whether the keeper may assign them to any of its establishments, works and duties; false
    /// if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub assign: bool,
}

impl WorkSection {
    /// The declared kind of institutional household `id`, or an error in the field `field` if
    /// there is none.
    ///
    /// # Errors
    ///
    /// No kind of institutional household is declared with the identifier `id`.
    pub fn institution_kind(&self, id: &Id, field: &str) -> Result<&InstitutionKind, FieldError> {
        self.institutional_households
            .get(id.as_str())
            .ok_or_else(|| {
                FieldError::new(
                    field,
                    format!("there is no kind of institutional household `{id}`"),
                )
            })
    }

    /// Checks a kind of institutional household against the section and the sections checked
    /// before it.
    pub(super) fn check_institution(
        &self,
        kind: &InstitutionKind,
        context: &TermsContext<'_>,
        society: &SocietySection,
    ) -> Result<(), FieldError> {
        kind.places
            .check(context.switches, |places| self.check_places(places))
            .map_err(|error| error.within("places"))?;
        if let Some(members) = &kind.members {
            self.check_members(members, society)
                .map_err(|error| error.within("members"))?;
        }
        for (at, animal) in kind.animals.iter().enumerate() {
            let within = |error: FieldError| error.within(&format!("animals[{at}]"));
            counted_good(&animal.good, context).map_err(within)?;
            if kind.animals[..at]
                .iter()
                .any(|earlier| earlier.good == animal.good)
            {
                return Err(within(FieldError::new(
                    "good",
                    format!("`{}` is given twice", animal.good),
                )));
            }
            at_least_one(&animal.heads, "a number of heads")
                .map_err(|error| within(error.within("heads")))?;
        }
        for (at, admission) in kind.admission.iter().enumerate() {
            let within = |error: FieldError| error.within(&format!("admission[{at}]"));
            if kind.admission[..at]
                .iter()
                .any(|earlier| earlier.key() == admission.key())
            {
                return Err(within(FieldError::new(
                    "",
                    "an earlier admission is the same",
                )));
            }
            self.check_admission(kind, admission, context, society)
                .map_err(within)?;
        }
        check_stay(&kind.stay).map_err(|error| error.within("stay"))?;
        if let Some(exit) = &kind.exit {
            check_exit(exit, kind, society).map_err(|error| error.within("exit"))?;
        }
        if let Some(work) = &kind.work {
            check_unique(&work.occupations, "work.occupations")?;
            if work.occupations.is_empty() {
                return Err(FieldError::new(
                    "work.occupations",
                    "the members do work, so they follow an occupation",
                ));
            }
            for (at, occupation) in work.occupations.iter().enumerate() {
                self.occupation(occupation, &format!("work.occupations[{at}]"))?;
            }
            if work.assign && kind.keeper.is_none() {
                return Err(FieldError::new(
                    "work.assign",
                    "there is no keeper to assign the members",
                ));
            }
        }
        if let Some(support) = &kind.support {
            self.check_support(kind, support, context)
                .map_err(|error| error.within("support"))?;
        }
        presence::check(kind, context, society)?;
        Ok(())
    }

    /// Checks a value of the places of a kind of institutional household.
    fn check_places(&self, places: &Places) -> Result<(), FieldError> {
        let (Places::Fixed { count }
        | Places::PerThousand { count }
        | Places::PerEstablishment { count, .. }) = places;
        at_least_one(count, "a number of places").map_err(|error| error.within("count"))?;
        if let Places::PerEstablishment {
            establishment_kind, ..
        } = places
        {
            self.establishment_kind(establishment_kind, "establishment_kind")?;
        }
        Ok(())
    }

    /// Checks who the members of a kind of institutional household may be.
    fn check_members(&self, members: &Members, society: &SocietySection) -> Result<(), FieldError> {
        check_unique(&members.groups, "groups")?;
        for (at, group) in members.groups.iter().enumerate() {
            self.labour_group(group, &format!("groups[{at}]"))?;
        }
        check_unique(&members.statuses, "statuses")?;
        for (at, status) in members.statuses.iter().enumerate() {
            society.status(status, &format!("statuses[{at}]"))?;
        }
        Ok(())
    }

    /// Checks a way in which a kind of institutional household admits members.
    fn check_admission(
        &self,
        kind: &InstitutionKind,
        admission: &Admission,
        context: &TermsContext<'_>,
        society: &SocietySection,
    ) -> Result<(), FieldError> {
        match admission {
            Admission::Hire { hire } => {
                self.term_of_hire(hire, "hire")?;
                if kind.keeper.is_none() {
                    return Err(FieldError::new(
                        "hire",
                        "there is no keeper to hire the members",
                    ));
                }
            }
            Admission::Transition { transition } => {
                let declared = society.transition(transition, "transition")?;
                let into = Move::Institution {
                    institution: kind.id.clone(),
                };
                if declared.moves.as_ref() != Some(&into) {
                    return Err(FieldError::new(
                        "transition",
                        format!(
                            "the transition `{transition}` does not move the person into a \
                             household of the kind `{}`",
                            kind.id
                        ),
                    ));
                }
            }
            Admission::Bond { bond } => {
                society.bond(bond, "bond")?;
            }
            Admission::Need {
                sick,
                old,
                destitute,
            } => {
                if !sick && old.is_none() && !destitute {
                    return Err(FieldError::new("", "it gives no need"));
                }
                if let Some(old) = old {
                    at_least_one(old, "an age").map_err(|error| error.within("old"))?;
                }
            }
            Admission::Cohort { status, share, age } => {
                society.status(status, "status")?;
                check_share(share).map_err(|error| error.within("share"))?;
                at_least_one(age, "an age").map_err(|error| error.within("age"))?;
                if !matches!(kind.stay, Stay::Term { .. }) {
                    return Err(FieldError::new(
                        "",
                        "a cohort is taken for the term of years that the stay gives, and the \
                         stay is not a term",
                    ));
                }
            }
            Admission::Fee { fee } => {
                positive_money(fee, "a fee").map_err(|error| error.within("fee"))?;
                if kind.keeper.is_none() {
                    return Err(FieldError::new("fee", "there is no keeper to pay a fee to"));
                }
                if kind.stay != (Stay::Life {}) {
                    return Err(FieldError::new(
                        "fee",
                        "a fee buys board for life, and members do not stay for life",
                    ));
                }
            }
            Admission::Recruitment(recruitment) => {
                check_recruitment(recruitment, context, society)?;
                if recruitment.bounty.is_some() && kind.keeper.is_none() {
                    return Err(FieldError::new(
                        "bounty",
                        "there is no keeper to pay a bounty",
                    ));
                }
            }
        }
        Ok(())
    }

    /// Checks how the keeper supports the members of a kind of institutional household.
    fn check_support(
        &self,
        kind: &InstitutionKind,
        support: &Support,
        context: &TermsContext<'_>,
    ) -> Result<(), FieldError> {
        if kind.keeper.is_none() {
            return Err(FieldError::new(
                "",
                "there is no keeper, so the members support themselves",
            ));
        }
        let groups = kind
            .members
            .as_ref()
            .map_or(&[][..], |members| &members.groups[..]);
        let occupations = kind
            .work
            .as_ref()
            .map_or(&[][..], |work| &work.occupations[..]);
        for (at, ration) in support.rations.iter().enumerate() {
            let within = |error: FieldError| error.within(&format!("rations[{at}]"));
            self.labour_group(&ration.group, "group").map_err(within)?;
            if !groups.is_empty() && !groups.contains(&ration.group) {
                return Err(within(FieldError::new(
                    "group",
                    format!("no member is of the labour group `{}`", ration.group),
                )));
            }
            if let Some(occupation) = &ration.occupation
                && !occupations.contains(occupation)
            {
                return Err(within(FieldError::new(
                    "occupation",
                    format!("the members do not follow the occupation `{occupation}`"),
                )));
            }
            if support.rations[..at].iter().any(|earlier| {
                earlier.group == ration.group && earlier.occupation == ration.occupation
            }) {
                return Err(within(FieldError::new(
                    "",
                    "an earlier ration is for the same group and occupation",
                )));
            }
            check_ration(&ration.goods, context).map_err(within)?;
        }
        check_unique(&support.pay, "pay")?;
        for (at, term) in support.pay.iter().enumerate() {
            let field = format!("pay[{at}]");
            let declared = self.term_of_hire(term, &field)?;
            if !occupations.contains(&declared.occupation) {
                return Err(FieldError::new(
                    field,
                    format!(
                        "the term of hire `{term}` is for `{}`, which the members do not follow",
                        declared.occupation
                    ),
                ));
            }
        }
        for (at, supply) in support.supply.iter().enumerate() {
            if support.supply[..at]
                .iter()
                .any(|earlier| earlier.kind() == supply.kind())
            {
                return Err(FieldError::new(
                    format!("supply[{at}]"),
                    format!("`{}` is given twice", supply.kind()),
                ));
            }
        }
        match (support.rations.is_empty(), support.supply.is_empty()) {
            (false, true) => Err(FieldError::new(
                "supply",
                "the keeper gives rations, so it says where their goods come from",
            )),
            (true, false) => Err(FieldError::new(
                "supply",
                "the keeper gives no rations, so there are no goods to supply",
            )),
            _ => Ok(()),
        }
    }

    /// Resolves the kinds of institutional household that `markets.json` names: those whose
    /// members crew an actor's own fleet.
    pub(super) fn resolve_crews(&self, markets: &MarketsSection) -> Result<(), FieldError> {
        for consignment in &markets.consignments {
            if let Carrier::Fleet { crews, .. } = &consignment.carrier {
                self.institution_kind(
                    crews,
                    &format!("consignments[{}].carrier.crews", consignment.id),
                )?;
            }
        }
        Ok(())
    }

    /// Resolves the kinds of institutional household that transitions in `society.json` name:
    /// those whose service prompts a transition, which, where the transition gives no years
    /// served, has members who do not stay for life, and those that a transition moves the
    /// person into.
    pub(super) fn resolve_society_institutions(
        &self,
        society: &SocietySection,
    ) -> Result<(), FieldError> {
        for transition in &society.transitions {
            let at = format!("transitions[{}]", transition.id);
            if let Prompt::Served {
                service: Service::Institution { institution },
                years,
            } = &transition.prompt
            {
                let field = format!("{at}.prompt.service.institution");
                let kind = self.institution_kind(institution, &field)?;
                if years.is_none() && kind.stay == (Stay::Life {}) {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "the transition comes at the person's discharge from `{institution}`, \
                             whose members stay for life, so the transition gives the years served"
                        ),
                    ));
                }
            }
            if let Some(Move::Institution { institution }) = &transition.moves {
                self.institution_kind(institution, &format!("{at}.moves.institution"))?;
            }
        }
        Ok(())
    }
}

/// Checks that a share is from 1 to 1000.
fn check_share(share: &Number<u32>) -> Result<(), FieldError> {
    at_least_one(share, "a share")?;
    at_most(share, 1000, "a share in thousandths")
}

/// Checks recruitment into an institutional household, in the field of the admission.
fn check_recruitment(
    recruitment: &Recruitment,
    context: &TermsContext<'_>,
    society: &SocietySection,
) -> Result<(), FieldError> {
    check_when(recruitment.when.as_ref(), context.switches)?;
    recruitment
        .rate
        .check(context.switches, check_share)
        .map_err(|error| error.within("rate"))?;
    if let Some(age) = &recruitment.age {
        let (at_least, below) = age.values();
        check_bounds(at_least.map(i64::from), below.map(i64::from))
            .map_err(|error| error.within("age"))?;
    }
    check_unique(&recruitment.statuses, "statuses")?;
    for (at, status) in recruitment.statuses.iter().enumerate() {
        society.status(status, &format!("statuses[{at}]"))?;
    }
    if let Some(bounty) = &recruitment.bounty {
        positive_money(bounty, "a bounty").map_err(|error| error.within("bounty"))?;
    }
    if let Some(quota) = &recruitment.quota {
        at_least_one(quota, "a quota").map_err(|error| error.within("quota"))?;
    }
    Ok(())
}

/// Checks how long a member stays.
fn check_stay(stay: &Stay) -> Result<(), FieldError> {
    match stay {
        Stay::Term { years } => {
            at_least_one(years, "a number of years").map_err(|error| error.within("years"))
        }
        Stay::Life {} => Ok(()),
        Stay::Recovery { recovery, death } => {
            at_least_one(recovery, "a share who recover")
                .map_err(|error| error.within("recovery"))?;
            at_least_one(death, "a share who die").map_err(|error| error.within("death"))?;
            if u64::from(recovery.get()) + u64::from(death.get()) > 1000 {
                return Err(FieldError::new(
                    "death",
                    "no more than every member recovers or dies in a month, so the two shares \
                     together are at most 1000",
                ));
            }
            Ok(())
        }
    }
}
/// Checks where a member of a kind of institutional household who leaves alive goes.
/// Checks where a member who leaves alive goes, for a kind whose members stay for `stay`.
fn check_exit(
    exit: &Exit,
    kind: &InstitutionKind,
    society: &SocietySection,
) -> Result<(), FieldError> {
    if kind.stay == (Stay::Life {}) {
        return Err(FieldError::new(
            "",
            "members stay for life, so none leaves alive",
        ));
    }
    if let ExitTo::Bond { bond } = &exit.to {
        society.bond(bond, "to.bond")?;
    }
    if let Some(bounty) = &exit.bounty {
        positive_money(bounty, "a bounty").map_err(|error| error.within("bounty"))?;
        if kind.keeper.is_none() {
            return Err(FieldError::new(
                "bounty",
                "there is no keeper to pay a bounty",
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
