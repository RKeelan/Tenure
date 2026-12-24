//! Work (mechanisms M30 to M34): the labour groups (M32), the occupations and their grades (M30),
//! the terms of hire (M31), the kinds of establishment with their posts (M30), the rest of the
//! labour budget (M32), the labour obligations (M33) and the kinds of institutional household
//! (M34). `docs/specs/ruleset.md` specifies the encoding.
//!
//! The section is checked after the section of society, so the occupations, labour groups,
//! kinds of establishment, labour obligations and kinds of institutional household that earlier
//! sections name are resolved against it in the final pass, by the `resolve_` methods of
//! [`WorkSection`].

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::calendar::check_unique;
use super::goods::{at_least_one, is_false};
use super::markets::{MarketsSection, Owner};
use super::mechanisms::{Declarations, Declared};
use super::money::{ClaimBuyer, MoneySection, positive_money};
use super::number::Number;
use super::obligation::TermsContext;
use super::production::{GroupLabour, ProductionSection, Venue};
use super::society::{
    Access, AgeBounds, GradeBy, Ladder, Prompt, Service, Sex, SocietySection, Want,
};
use super::switch::{Switches, at_most};
use super::working_time::WorkingTime;
use crate::document::Id;
use crate::fixed::{Money, Price};

mod budget;
mod hire;
mod institution;
mod labour;

pub use budget::{Claim, Compelled, HarvestWork, LabourBudget, LeavingHome, RuralClaim};
pub use hire::{
    Advance, AdvanceRecipient, Attached, Deduction, Keep, Length, Maximum, Pay, Period, Premium,
    Rate, TermOfHire,
};
pub use institution::{
    Admission, Animal, Exit, ExitTo, Funding, Hosts, InstitutionKind, InstitutionWork, Lodging,
    Members, Places, Presence, Ration, Recruitment, Residence, Schedule, Stay, Supply, Support,
};
pub use labour::{
    Allotment, Calls, CapitalGood, Creditor, Defaulting, DuringService, Exempted, Exemption,
    KeepDuty, LabourAmount, LabourBase, LabourObligation, LabourSource, LabourUse, Measure,
    RationGood,
};

/// The section's labour groups (M32), occupations (M30), terms of hire (M31), kinds of
/// establishment (M30), the rest of the labour budget (M32), labour obligations (M33) and kinds
/// of institutional household (M34).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkSection {
    /// The labour groups (M32): bands of sex and age within which hours are interchangeable, at
    /// least one, no two of which a person falls in.
    pub labour_groups: Declarations<LabourGroup>,
    /// The occupations (M30).
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub occupations: Declarations<Occupation>,
    /// The terms of hire (M31), each attached to an occupation.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub terms_of_hire: Declarations<TermOfHire>,
    /// The kinds of establishment (M30), such as a bakery, a tavern or a smithy.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub establishments: Declarations<EstablishmentKind>,
    /// The rest of the labour budget (M32): the order of claims, compelled service, harvest
    /// work, leaving home and a rural unit's order. Absent, the mechanism's orders and none of
    /// the others.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labour_budget: Option<LabourBudget>,
    /// The labour obligations (M33).
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub labour_obligations: Declarations<LabourObligation>,
    /// The kinds of institutional household (M34).
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub institutional_households: Declarations<InstitutionKind>,
}

/// A labour group (M32): a band of sex and age within which hours are interchangeable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LabourGroup {
    /// The group's identifier.
    pub id: Id,
    /// The sex of the persons in the group. Absent, both sexes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sex: Option<Sex>,
    /// Bounds on the age in years of the persons in the group. Absent, every age.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<AgeBounds>,
    /// The share of an adult's working day that a person of the group can work, in thousandths,
    /// from 1 to 1000.
    pub share: Number<u32>,
    /// The reference day wage, in base units of the money of account, at least 1 and less than
    /// 2³¹, which values a day of the group's labour owed or claimed.
    pub day_wage: Number<Money>,
}

impl Declared for LabourGroup {
    fn id(&self) -> &Id {
        &self.id
    }
}

impl LabourGroup {
    /// The ages the group spans, from the least to one past the greatest.
    fn ages(&self) -> (u32, u32) {
        let (at_least, below) = self.age.as_ref().map_or((None, None), AgeBounds::values);
        (at_least.unwrap_or(0), below.unwrap_or(u32::MAX))
    }

    /// Whether a person of some sex and age falls in both this group and `other`.
    fn overlaps(&self, other: &Self) -> bool {
        let sexes = match (self.sex, other.sex) {
            (Some(one), Some(two)) => one == two,
            _ => true,
        };
        let (from, to) = self.ages();
        let (other_from, other_to) = other.ages();
        sexes && from < other_to && other_from < to
    }
}

/// An occupation (M30): a kind of work.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Occupation {
    /// The occupation's identifier.
    pub id: Id,
    /// The labour groups that may follow it, each given once. Absent, every group may.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Id>,
    /// The kind of actor (M35) of the body whose membership practising it requires, which is a
    /// body of its practitioners. Absent, it requires none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Id>,
    /// The grades of the occupation, lowest first, such as apprentice, journeyman and master.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub grades: Declarations<OccupationGrade>,
}

impl Declared for Occupation {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A grade of an occupation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OccupationGrade {
    /// The grade's identifier.
    pub id: Id,
    /// What a person needs to rise to the grade from the grade below. The first grade, which a
    /// person enters with the occupation, has none, and every other grade has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rise: Option<Rise>,
}

impl Declared for OccupationGrade {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// What a person needs to rise to a grade from the grade below: every condition given, at least
/// one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rise {
    /// The years served in the grade below, at least 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub years: Option<Number<u32>>,
    /// A fee in base units of the money of account, at least 1, paid by the person's household
    /// to the body that the occupation requires.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fee: Option<Number<Money>>,
    /// The least wealth of the person's household, in base units of the money of account, at
    /// least 1, as the capital to set up on its own account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capital: Option<Number<Money>>,
    /// Whether the person needs a vacant place among the body's places in the grade; false if
    /// absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub vacancy: bool,
}

/// A kind of establishment (M30), such as a bakery, a tavern or a smithy. It is housed in a
/// building of any type that lists it (M55).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EstablishmentKind {
    /// The kind's identifier.
    pub id: Id,
    /// The weeks of its last completed week's output whose inputs and wages it keeps back as
    /// working capital at each weekly pass (M13), at least 1.
    pub working_capital: Number<u32>,
    /// Its posts, at least one, no occupation given twice at one place of work.
    pub posts: Vec<Post>,
}

impl Declared for EstablishmentKind {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A post: positions for workers of an occupation, and the sources from which they are filled.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Post {
    /// The occupation.
    pub occupation: Id,
    /// The number of positions.
    pub number: PostNumber,
    /// Where the work is done; at the establishment if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Workplace>,
    /// The sources from which the positions are filled, in order, at least one, each given once.
    pub sources: Vec<Source>,
}

impl Post {
    /// Where the work is done.
    fn workplace(&self) -> Workplace {
        self.at.unwrap_or(Workplace::Establishment)
    }
}

/// The number of positions of a post.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum PostNumber {
    /// A fixed number.
    Fixed {
        /// The number, at least 1.
        count: Number<u32>,
    },
    /// As many as the labour of the occupation in the recipes worked at the establishment needs
    /// at its output.
    Output {
        /// The most positions, at least 1. Absent, there is no limit.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        most: Option<Number<u32>>,
    },
}

/// Where the work of a post is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Workplace {
    /// At the establishment.
    Establishment,
    /// In the worker's home, as work put out is.
    Home,
    /// Away from the settlement.
    Away,
}

/// A source from which a post is filled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Source {
    /// The operator's own household, with its kin, resident dependants and bonded persons.
    Household,
    /// Members of an institutional household (M34) the operator keeps.
    Institution,
    /// Labour owed to the operator (M33).
    Owed,
    /// Hire (M31).
    Hire,
}

impl WorkSection {
    /// The declared labour group `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No labour group is declared with the identifier `id`.
    pub fn labour_group(&self, id: &Id, field: &str) -> Result<&LabourGroup, FieldError> {
        self.labour_groups
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no labour group `{id}`")))
    }

    /// The declared occupation `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No occupation is declared with the identifier `id`.
    pub fn occupation(&self, id: &Id, field: &str) -> Result<&Occupation, FieldError> {
        self.occupations
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no occupation `{id}`")))
    }

    /// Whether some labour group that may follow the occupation has adults, who are the persons
    /// old enough for one of the groups that do the greatest share of an adult's work.
    pub(super) fn admits_adults(&self, occupation: &Occupation) -> bool {
        let shares = self.labour_groups.iter().map(|group| group.share.get());
        let most = shares.max();
        let full = self.labour_groups.iter();
        let full = full.filter(|group| Some(group.share.get()) == most);
        let adult = full.map(|group| group.ages().0).min().unwrap_or(0);
        self.labour_groups.iter().any(|group| {
            (occupation.groups.is_empty() || occupation.groups.contains(&group.id))
                && group.ages().1 > adult
        })
    }

    /// The declared kind of establishment `id`, or an error in the field `field` if there is
    /// none.
    ///
    /// # Errors
    ///
    /// No kind of establishment is declared with the identifier `id`.
    pub fn establishment_kind(
        &self,
        id: &Id,
        field: &str,
    ) -> Result<&EstablishmentKind, FieldError> {
        self.establishments.get(id.as_str()).ok_or_else(|| {
            FieldError::new(field, format!("there is no kind of establishment `{id}`"))
        })
    }

    /// Checks the section against the sections checked before it: the calendar, switches, money
    /// and goods of `context`, which the terms of hire name; the section of society, whose
    /// statuses they name; and the section of production, whose recipes are worked at the kinds
    /// of establishment.
    ///
    /// # Errors
    ///
    /// The first field found, in the order labour groups, occupations, terms of hire, kinds of
    /// establishment, labour budget, labour obligations, kinds of institutional household, that
    /// breaks a rule, with its path from the top of the file.
    pub fn validate(
        &self,
        context: &TermsContext<'_>,
        society: &SocietySection,
        production: &ProductionSection,
    ) -> Result<(), FieldError> {
        if self.labour_groups.is_empty() {
            return Err(FieldError::new(
                "labour_groups",
                "there is no labour group; a ruleset that makes no distinction of sex or age \
                 declares one",
            ));
        }
        let groups: Vec<&LabourGroup> = self.labour_groups.iter().collect();
        for (at, group) in groups.iter().enumerate() {
            check_labour_group(group, &groups[..at])
                .map_err(|error| error.within(&format!("labour_groups[{}]", group.id)))?;
        }
        for occupation in &self.occupations {
            self.check_occupation(occupation)
                .map_err(|error| error.within(&format!("occupations[{}]", occupation.id)))?;
        }
        for term in &self.terms_of_hire {
            self.check_term_of_hire(term, context, society, production)
                .map_err(|error| error.within(&format!("terms_of_hire[{}]", term.id)))?;
        }
        for kind in &self.establishments {
            self.check_establishment(kind, production)
                .map_err(|error| error.within(&format!("establishments[{}]", kind.id)))?;
        }
        if let Some(budget) = &self.labour_budget {
            self.check_labour_budget(budget, context.calendar, society)
                .map_err(|error| error.within("labour_budget"))?;
        }
        for obligation in &self.labour_obligations {
            self.check_labour_obligation(obligation, context, society)
                .map_err(|error| error.within(&format!("labour_obligations[{}]", obligation.id)))?;
        }
        for kind in &self.institutional_households {
            self.check_institution(kind, context, society)
                .map_err(|error| error.within(&format!("institutional_households[{}]", kind.id)))?;
        }
        Ok(())
    }

    fn check_occupation(&self, occupation: &Occupation) -> Result<(), FieldError> {
        check_unique(&occupation.groups, "groups")?;
        for (at, group) in occupation.groups.iter().enumerate() {
            self.labour_group(group, &format!("groups[{at}]"))?;
        }
        for (at, grade) in occupation.grades.iter().enumerate() {
            let field = format!("grades[{}]", grade.id);
            match (&grade.rise, at) {
                (Some(_), 0) => {
                    return Err(FieldError::new(
                        format!("{field}.rise"),
                        "the first grade is entered with the occupation, so it has no rise",
                    ));
                }
                (None, 0) => {}
                (None, _) => {
                    return Err(FieldError::new(
                        field,
                        "a grade above the first is reached by a rise, so it has one",
                    ));
                }
                (Some(rise), _) => check_rise(rise, occupation.body.is_some())
                    .map_err(|error| error.within(&format!("{field}.rise")))?,
            }
        }
        Ok(())
    }

    fn check_establishment(
        &self,
        kind: &EstablishmentKind,
        production: &ProductionSection,
    ) -> Result<(), FieldError> {
        at_least_one(&kind.working_capital, "the weeks of working capital")
            .map_err(|error| error.within("working_capital"))?;
        if kind.posts.is_empty() {
            return Err(FieldError::new(
                "posts",
                "the kind has no post, so no establishment of it can work",
            ));
        }
        // The occupations whose labour the recipes worked at the kind need.
        let worked: Vec<(&Id, &Id)> = production
            .recipes
            .iter()
            .filter(|recipe| {
                matches!(&recipe.venue, Venue::Establishment { establishment_kind }
                    if *establishment_kind == kind.id)
            })
            .flat_map(|recipe| {
                recipe
                    .labour
                    .iter()
                    .filter_map(move |labour| labour.occupation.as_ref().map(|id| (&recipe.id, id)))
            })
            .collect();
        for (at, post) in kind.posts.iter().enumerate() {
            let field = format!("posts[{at}]");
            self.check_post(kind, at, post, &worked)
                .map_err(|error| error.within(&field))?;
        }
        if let Some((recipe, occupation)) = worked.iter().find(|(_, occupation)| {
            !kind
                .posts
                .iter()
                .any(|post| post.occupation == **occupation)
        }) {
            return Err(FieldError::new(
                "posts",
                format!(
                    "the recipe `{recipe}` is worked at the kind with the labour of `{occupation}`, \
                     and the kind has no post of that occupation"
                ),
            ));
        }
        Ok(())
    }

    fn check_post(
        &self,
        kind: &EstablishmentKind,
        at: usize,
        post: &Post,
        worked: &[(&Id, &Id)],
    ) -> Result<(), FieldError> {
        self.occupation(&post.occupation, "occupation")?;
        if kind.posts[..at].iter().any(|earlier| {
            earlier.occupation == post.occupation && earlier.workplace() == post.workplace()
        }) {
            return Err(FieldError::new(
                "occupation",
                format!(
                    "`{}` has an earlier post at the same place of work",
                    post.occupation
                ),
            ));
        }
        match &post.number {
            PostNumber::Fixed { count } => {
                at_least_one(count, "a number of positions")
                    .map_err(|error| error.within("number.count"))?;
            }
            PostNumber::Output { most } => {
                if let Some(most) = most {
                    at_least_one(most, "the most positions")
                        .map_err(|error| error.within("number.most"))?;
                }
                if !worked
                    .iter()
                    .any(|(_, occupation)| **occupation == post.occupation)
                {
                    return Err(FieldError::new(
                        "number",
                        format!(
                            "no recipe worked at the kind has labour of `{}`, so its output \
                             needs no positions of it",
                            post.occupation
                        ),
                    ));
                }
            }
        }
        if post.sources.is_empty() {
            return Err(FieldError::new(
                "sources",
                "the post has no source to fill it from",
            ));
        }
        for (index, source) in post.sources.iter().enumerate() {
            if post.sources[..index].contains(source) {
                return Err(FieldError::new(
                    format!("sources[{index}]"),
                    "the source is given twice",
                ));
            }
            if *source == Source::Hire
                && !self
                    .terms_of_hire
                    .iter()
                    .any(|term| term.occupation == post.occupation)
            {
                return Err(FieldError::new(
                    format!("sources[{index}]"),
                    format!(
                        "the post is filled by hire, and `{}` has no term of hire",
                        post.occupation
                    ),
                ));
            }
            if *source == Source::Owed && !self.labour_obligations.iter().any(|obligation| {
                obligation.keep.is_none()
                    && matches!(&obligation.use_, LabourUse::Establishment { establishment_kind }
                        if *establishment_kind == kind.id)
            }) {
                return Err(FieldError::new(
                    format!("sources[{index}]"),
                    format!(
                        "the post is filled from owed labour, and no labour obligation that owes \
                         days is used at `{}`",
                        kind.id
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Resolves the kinds of establishment and occupations that working time names in
    /// `time.json`: those that may work after dark, under every value of their switch, and those
    /// whom stoppages bind.
    ///
    /// # Errors
    ///
    /// The first that is not declared, with its path from the top of `time.json`.
    pub fn resolve_time(
        &self,
        working_time: &WorkingTime,
        switches: &Switches,
    ) -> Result<(), FieldError> {
        if let Some(after_dark) = &working_time.after_dark {
            after_dark
                .check(switches, |kinds| {
                    kinds.iter().enumerate().try_for_each(|(at, kind)| {
                        self.establishment_kind(kind, &format!("[{at}]"))
                            .map(|_| ())
                    })
                })
                .map_err(|error| error.within("working_time.after_dark"))?;
        }
        for stoppage in &working_time.stoppages {
            let within = |error: FieldError| {
                error.within(&format!("working_time.stoppages[{}]", stoppage.id))
            };
            for (at, kind) in stoppage.establishment_kinds.iter().enumerate() {
                self.establishment_kind(kind, &format!("establishment_kinds[{at}]"))
                    .map_err(within)?;
            }
            for (at, occupation) in stoppage.occupations.iter().enumerate() {
                self.occupation(occupation, &format!("occupations[{at}]"))
                    .map_err(within)?;
            }
        }
        Ok(())
    }

    /// Resolves the occupations that buy claims in `money.json`.
    ///
    /// # Errors
    ///
    /// The first that is not declared, with its path from the top of `money.json`.
    pub fn resolve_money(&self, money: &MoneySection) -> Result<(), FieldError> {
        let Some(obligations) = &money.obligations else {
            return Ok(());
        };
        for (at, buyer) in obligations.claims.buyers.iter().enumerate() {
            if let ClaimBuyer::Occupation { occupation } = buyer {
                self.occupation(
                    occupation,
                    &format!("obligations.claims.buyers[{at}].occupation"),
                )?;
            }
        }
        Ok(())
    }

    /// Resolves the kinds of establishment, occupations and labour groups that `production.json`
    /// names: the venues and labour of recipes, and the labour of crops' tasks, herds and
    /// conversions of land.
    ///
    /// # Errors
    ///
    /// The first that is not declared, with its path from the top of `production.json`.
    pub fn resolve_production(&self, production: &ProductionSection) -> Result<(), FieldError> {
        for recipe in &production.recipes {
            let within = |error: FieldError| error.within(&format!("recipes[{}]", recipe.id));
            if let Venue::Establishment { establishment_kind } = &recipe.venue {
                self.establishment_kind(establishment_kind, "venue.establishment_kind")
                    .map_err(within)?;
            }
            for (at, labour) in recipe.labour.iter().enumerate() {
                if let Some(occupation) = &labour.occupation {
                    self.occupation(occupation, &format!("labour[{at}].occupation"))
                        .map_err(within)?;
                }
                self.groups_are_declared(at, &labour.groups)
                    .map_err(within)?;
            }
        }
        for crop in &production.crops {
            for task in &crop.tasks {
                self.groups_of(&task.labour).map_err(|error| {
                    error.within(&format!("crops[{}].tasks[{}]", crop.id, task.id))
                })?;
            }
        }
        for herd in &production.herds {
            self.groups_of(&herd.labour)
                .map_err(|error| error.within(&format!("herds[{}]", herd.id)))?;
        }
        if let Some(land_use) = &production.land_use {
            for conversion in &land_use.conversions {
                self.groups_of(&conversion.labour).map_err(|error| {
                    error.within(&format!("land_use.conversions[{}]", conversion.id))
                })?;
            }
        }
        Ok(())
    }

    /// Resolves the labour groups of labour stated by group.
    fn groups_of(&self, labour: &[GroupLabour]) -> Result<(), FieldError> {
        let mut entries = labour.iter().enumerate();
        entries.try_for_each(|(at, labour)| self.groups_are_declared(at, &labour.groups))
    }

    /// Resolves the labour groups of the entry of labour at `at`.
    fn groups_are_declared(&self, at: usize, groups: &[Id]) -> Result<(), FieldError> {
        groups.iter().enumerate().try_for_each(|(n, group)| {
            self.labour_group(group, &format!("labour[{at}].groups[{n}]"))
                .map(|_| ())
        })
    }

    /// Resolves the kinds of establishment, occupations, labour obligations and kinds of
    /// institutional household that `markets.json` names: the establishments that own under
    /// stockholding rules, the crews of modes of carriage, the labour obligations that carry
    /// consignments, each of which owes days and is used for the carriage of consignments, and
    /// the kinds of institutional household that crew actors' own fleets.
    ///
    /// # Errors
    ///
    /// The first that is not declared, with its path from the top of `markets.json`.
    pub fn resolve_markets(&self, markets: &MarketsSection) -> Result<(), FieldError> {
        if let Some(stockholding) = &markets.stockholding {
            for rule in &stockholding.rules {
                if let Owner::Establishment { establishment_kind } = &rule.owner {
                    self.establishment_kind(
                        establishment_kind,
                        &format!("stockholding.rules[{}].owner.establishment_kind", rule.id),
                    )?;
                }
            }
        }
        if let Some(carriage) = &markets.carriage {
            for mode in &carriage.modes {
                for (at, crew) in mode.crew.iter().enumerate() {
                    self.occupation(
                        &crew.occupation,
                        &format!("carriage.modes[{}].crew[{at}].occupation", mode.id),
                    )?;
                }
            }
        }
        self.resolve_consignments(markets)?;
        self.resolve_crews(markets)
    }

    /// Resolves the kinds of store (M20), modes of carriage (M21) and kinds of leg (M22) that the
    /// section names against `markets.json`: the kinds of store that the terms of the pay of
    /// terms of hire and of labour obligations deliver to, the kinds of leg on which labour
    /// obligations are used for carriage, and the modes whose official rate those who serve
    /// them are paid.
    ///
    /// # Errors
    ///
    /// The first that is not declared, with its path from the top of `work.json`.
    pub fn resolve_against_markets(&self, markets: &MarketsSection) -> Result<(), FieldError> {
        for term in &self.terms_of_hire {
            if let Some(pay) = &term.pay {
                for (field, store_kind) in pay.terms.store_kinds() {
                    markets.store_kind(
                        store_kind,
                        &format!("terms_of_hire[{}].pay.terms.{field}", term.id),
                    )?;
                }
            }
        }
        for obligation in &self.labour_obligations {
            let at = format!("labour_obligations[{}]", obligation.id);
            for (field, store_kind) in obligation
                .terms
                .iter()
                .flat_map(|terms| terms.store_kinds())
            {
                markets.store_kind(store_kind, &format!("{at}.terms.{field}"))?;
            }
            if let LabourUse::Leg { leg_kind } = &obligation.use_ {
                markets.leg_kind(leg_kind, &format!("{at}.use.leg_kind"))?;
            }
            if let Some(DuringService::OfficialRate { mode }) = &obligation.during {
                let field = format!("{at}.during.mode");
                let carriage = markets.carriage_mode(mode, &field)?;
                if let LabourUse::Leg { leg_kind } = &obligation.use_
                    && !carriage.legs.contains(leg_kind)
                {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "the obligation is used on legs of the kind `{leg_kind}`, and `{mode}` \
                             does not travel on them"
                        ),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Resolves the occupations, kinds of establishment, terms of hire, labour obligations and
    /// kinds of institutional household that `society.json` names: the occupations open or
    /// closed to statuses, the grades of occupations that place households in a class's grades,
    /// the occupations of classes' tests and of bonds' prices, the terms of hire of classes'
    /// dependants and of their ladders' rungs, the occupations whose taking up prompts a
    /// transition, the kinds of establishment whose running does, the terms of hire and kinds of
    /// institutional household whose end of service does, the labour obligations that households
    /// apart owe and that transitions create, and the kinds of institutional household that
    /// transitions move persons into. It also checks that the persons a bond's price in day
    /// wages is for fall in labour groups.
    ///
    /// # Errors
    ///
    /// The first occupation, grade of one, kind of establishment, term of hire, labour obligation
    /// or kind of institutional household that is not declared, a rung that pays the premium of a
    /// term without one, a transition at the end of a term that does not end, a person priced in
    /// day wages who falls in no labour group, or a transition that creates a labour obligation
    /// that does not arise from a transition, with its path from the top of `society.json`.
    pub fn resolve_society(&self, society: &SocietySection) -> Result<(), FieldError> {
        let occupations = |ids: &[Id], field: &str| {
            ids.iter()
                .enumerate()
                .try_for_each(|(at, id)| self.occupation(id, &format!("{field}[{at}]")).map(|_| ()))
        };
        for status in &society.statuses {
            let within =
                |error: FieldError| error.within(&format!("statuses[{}].occupations", status.id));
            match &status.occupations {
                Some(Access::Open(ids)) => occupations(ids, "open").map_err(within)?,
                Some(Access::Closed(ids)) => occupations(ids, "closed").map_err(within)?,
                None => {}
            }
        }
        for class in &society.classes {
            let within = |error: FieldError| error.within(&format!("classes[{}]", class.id));
            for grade in &class.grades {
                if let Some(GradeBy::Occupation {
                    occupation,
                    grade: of,
                }) = &grade.by
                {
                    let field = format!("grades[{}].by", grade.id);
                    let declared = self
                        .occupation(occupation, &format!("{field}.occupation"))
                        .map_err(within)?;
                    if declared.grades.get(of.as_str()).is_none() {
                        return Err(within(FieldError::new(
                            format!("{field}.grade"),
                            format!("the occupation `{occupation}` has no grade `{of}`"),
                        )));
                    }
                }
            }
            for (at, test) in class.tests.iter().enumerate() {
                occupations(&test.occupations, &format!("tests[{at}].occupations"))
                    .map_err(within)?;
            }
            for (at, dependant) in class.dependants.iter().enumerate() {
                if let Some(term) = &dependant.hire {
                    self.term_of_hire(term, &format!("dependants[{at}].hire"))
                        .map_err(within)?;
                }
            }
            let ladders = class
                .ladder
                .iter()
                .map(|ladder| ("ladder".to_owned(), ladder));
            let graded = class.grades.iter().filter_map(|grade| {
                let field = format!("grades[{}].ladder", grade.id);
                grade.ladder.as_ref().map(|ladder| (field, ladder))
            });
            for (field, ladder) in ladders.chain(graded) {
                self.resolve_ladder(ladder)
                    .map_err(|error| within(error.within(&field)))?;
            }
        }
        for bond in &society.bonds {
            if let Some(price) = &bond.price {
                for (at, sum) in price.sums.iter().enumerate() {
                    let field = format!("bonds[{}].price.sums[{at}]", bond.id);
                    if let Some(occupation) = &sum.occupation {
                        self.occupation(occupation, &format!("{field}.occupation"))?;
                    }
                    if sum.day_wages.is_some() {
                        self.check_wage_earners(sum.sex, sum.age.as_ref())
                            .map_err(|error| error.within(&format!("{field}.day_wages")))?;
                    }
                }
            }
        }
        for transition in &society.transitions {
            let within =
                |error: FieldError| error.within(&format!("transitions[{}].prompt", transition.id));
            match &transition.prompt {
                Prompt::OccupationTaken { occupations: ids } => {
                    occupations(ids, "occupations").map_err(within)?;
                }
                Prompt::Establishment { establishment, .. } => {
                    self.establishment_kind(establishment, "establishment")
                        .map_err(within)?;
                }
                Prompt::Served {
                    service: Service::Hire { hire },
                    years,
                } => {
                    let term = self.term_of_hire(hire, "service.hire").map_err(within)?;
                    if years.is_none() && !term.period.length().is_some_and(Length::ends) {
                        return Err(within(FieldError::new(
                            "service.hire",
                            format!(
                                "the transition comes at the end of the term that `{hire}` gives, and \
                                 it gives none that ends, so the transition gives the years served"
                            ),
                        )));
                    }
                }
                _ => {}
            }
        }
        self.resolve_society_obligations(society)?;
        self.resolve_society_institutions(society)
    }

    /// Resolves the terms of hire that the rungs of a ladder of wants name: those of the
    /// dependants it keeps, and those whose premium it pays, which have one.
    fn resolve_ladder(&self, ladder: &Ladder) -> Result<(), FieldError> {
        for rung in &ladder.rungs {
            let field = format!("rungs[{}].want.hire", rung.id);
            match &rung.want {
                Want::Dependant {
                    hire: Some(hire), ..
                } => {
                    self.term_of_hire(hire, &field)?;
                }
                Want::Premium { hire } => {
                    let term = self.term_of_hire(hire, &field)?;
                    if term.premium.is_none() {
                        return Err(FieldError::new(
                            field,
                            format!("the term of hire `{hire}` has no premium to pay"),
                        ));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Checks that every person of the sex `sex`, or of either sex if it is absent, and of an age
    /// within `age`, or of any age if it is absent, falls in a labour group, and so has a
    /// reference day wage.
    fn check_wage_earners(
        &self,
        sex: Option<Sex>,
        age: Option<&AgeBounds>,
    ) -> Result<(), FieldError> {
        let (from, to) = age.map_or((None, None), AgeBounds::values);
        let (from, to) = (from.unwrap_or(0), to.unwrap_or(u32::MAX));
        let sexes = match sex {
            Some(sex) => vec![sex],
            None => vec![Sex::Female, Sex::Male],
        };
        for sex in sexes {
            let mut spans: Vec<(u32, u32)> = self
                .labour_groups
                .iter()
                .filter(|group| group.sex.is_none_or(|own| own == sex))
                .map(LabourGroup::ages)
                .collect();
            spans.sort_unstable();
            // The least age from which no group yet found covers the persons.
            let mut uncovered = from;
            for (start, end) in spans {
                if uncovered >= to || start > uncovered {
                    break;
                }
                uncovered = uncovered.max(end);
            }
            if uncovered < to {
                return Err(FieldError::new(
                    "",
                    format!(
                        "a {} person aged {uncovered} falls in no labour group, so has no day wage",
                        match sex {
                            Sex::Female => "female",
                            Sex::Male => "male",
                        }
                    ),
                ));
            }
        }
        Ok(())
    }
}

/// Checks a labour group against the groups declared before it.
fn check_labour_group(group: &LabourGroup, earlier: &[&LabourGroup]) -> Result<(), FieldError> {
    if let Some(age) = &group.age {
        age.check("falls in the group")
            .map_err(|error| error.within("age"))?;
    }
    at_least_one(&group.share, "a share of the working day")
        .map_err(|error| error.within("share"))?;
    at_most(&group.share, 1000, "a share in thousandths").map_err(|error| error.within("share"))?;
    positive_money(&group.day_wage, "a day wage").map_err(|error| error.within("day_wage"))?;
    let wage = group.day_wage.get();
    if Price::from_money(wage).is_none() {
        return Err(FieldError::new(
            "day_wage",
            format!(
                "{} is too high a day wage: a day wage is less than 2^31 base units, the highest \
                 price the simulation holds",
                wage.0
            ),
        ));
    }
    if let Some(other) = earlier.iter().find(|other| group.overlaps(other)) {
        return Err(FieldError::new(
            "",
            format!(
                "a person of some sex and age falls in both this group and `{}`, and a person \
                 falls in one labour group at most",
                other.id
            ),
        ));
    }
    Ok(())
}

/// Checks a rise to a grade of an occupation, which requires a body if `body` is true.
fn check_rise(rise: &Rise, body: bool) -> Result<(), FieldError> {
    if *rise == Rise::default() {
        return Err(FieldError::new("", "the rise gives no condition"));
    }
    if let Some(years) = &rise.years {
        at_least_one(years, "a number of years").map_err(|error| error.within("years"))?;
    }
    if let Some(fee) = &rise.fee {
        positive_money(fee, "a fee").map_err(|error| error.within("fee"))?;
        if !body {
            return Err(FieldError::new(
                "fee",
                "the fee is paid to the body that the occupation requires, and it requires none",
            ));
        }
    }
    if let Some(capital) = &rise.capital {
        positive_money(capital, "the capital").map_err(|error| error.within("capital"))?;
    }
    if rise.vacancy && !body {
        return Err(FieldError::new(
            "vacancy",
            "a vacant place is one of the places of the body that the occupation requires, and \
             it requires none",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
