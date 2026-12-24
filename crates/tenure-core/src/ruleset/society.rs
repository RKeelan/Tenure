//! Society (mechanisms M25 to M29): the dimensions of status and the statuses within them, the
//! bonds by which a master holds a person's labour, the transitions between statuses, the classes
//! of households with their ladders of wants, bands of wealth and what they consume, and the shares
//! of a structure that a dwelling may be.
//! `docs/specs/ruleset.md` specifies the encoding.
//!
//! A status's identifier is unique across the ruleset, not only within its dimension, so that
//! another section can name a status by its identifier alone.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::calendar::check_unique;
use super::goods::{Favoured, GoodsSection};
use super::mechanisms::{Declarations, Declared};
use super::number::Number;
use super::obligation::TermsContext;
use super::production::ProductionSection;
use super::switch::{Switches, at_most};
use crate::document::Id;
use crate::fixed::Money;

mod bond;
mod consumption;
mod ladder;
mod transition;

pub use bond::{
    AgeBounds, Apart, Bond, Entry, MAX_DAY_WAGES, Member, OutsideSale, Power, Price, PriceSum,
    Repayment, Term,
};
pub use consumption::{ScaleBand, Staple};
pub use ladder::{Ladder, Obliged, Renewal, Rung, Surplus, Want};
pub(crate) use transition::check_dates;
pub use transition::{
    Asset, Cap, CapBand, Move, Passing, Payee, Payer, Payment, Prompt, Service, Transition,
};

/// The most dimensions of status a ruleset declares.
pub const MAX_DIMENSIONS: usize = 6;

/// The section's dimensions of status, statuses and transitions (M25), bonds (M26), classes
/// (M27) with their ladders of wants (M28) and bands of wealth, the scale of household consumption
/// (M29), and the shares of a structure that a dwelling may be.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SocietySection {
    /// The dimensions of status, at most six, such as freedom, estate and religion.
    pub dimensions: Declarations<Dimension>,
    /// The statuses (M25), each within one dimension. A status's identifier is unique across
    /// every dimension.
    pub statuses: Declarations<Status>,
    /// The bonds (M26), each attached to a bondable status.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub bonds: Declarations<Bond>,
    /// The transitions between statuses (M25).
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub transitions: Declarations<Transition>,
    /// The bands of wealth that classes and kinds of actor fall in, poorest first. Absent, none
    /// falls in one.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub wealth_bands: Declarations<WealthBand>,
    /// The classes (M27), in order of precedence, highest first.
    pub classes: Declarations<Class>,
    /// The shares of a structure that a dwelling may be, from the largest, such as a whole house,
    /// down to the smallest, such as a bed.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub dwelling_shares: Declarations<DwellingShare>,
    /// The scale of household consumption (M29): the fraction of an adult man's consumption for
    /// each band of sex and age, tried in order, the last without a condition.
    pub scale: Vec<ScaleBand>,
}

/// A dimension of status, in which every person holds one status.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Dimension {
    /// The dimension's identifier.
    pub id: Id,
    /// How a child's status in the dimension is set at birth.
    pub birth: Birth,
    /// The status of the dimension a person holds when nothing else gives one: a child whose
    /// parent's status ends with its holder, and a child not drawn for a status.
    pub default: Id,
}

impl Declared for Dimension {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// How a child's status in a dimension is set at birth.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Birth {
    /// The mother's status.
    Mother {},
    /// The father's status.
    Father {},
    /// The status of the household the child is born into, which is its head's.
    Household {},
    /// Drawn among statuses with their own shares, whatever the parents' status.
    Drawn {
        /// The statuses and the share of children that hold each, in thousandths, summing to
        /// 1000.
        shares: Vec<StatusShare>,
        /// The age in years at which a child is found to hold its status, by selection or
        /// testing, at least 1. Until then it holds the dimension's default. Absent, the status
        /// is drawn at birth.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        age: Option<Number<u32>>,
        /// The only sex drawn; children of the other hold the dimension's default. Absent,
        /// children of both sexes are drawn.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sex: Option<Sex>,
    },
}

/// A sex.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Sex {
    /// Female.
    Female,
    /// Male.
    Male,
}

/// The share of children drawn for a status.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StatusShare {
    /// The status, of the dimension.
    pub status: Id,
    /// The share, in thousandths, at least 1.
    pub share: Number<u32>,
}

/// A person's legal standing in one dimension, with the flags and keys other mechanisms read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Status {
    /// The status's identifier, unique across every dimension.
    pub id: Id,
    /// The dimension it is a status of.
    pub dimension: Id,
    /// Whether its holder may hold property; true if absent.
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub holds_property: bool,
    /// Whether its holder may be held under a bond (M26), which a status is if and only if a bond
    /// is attached to it; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub bondable: bool,
    /// Whether its holder receives their own wages; true if absent.
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub own_wages: bool,
    /// Whether its holder may leave their rural unit, lord or master; true if absent.
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub may_leave: bool,
    /// Whether it passes to children, or ends with its holder; true if absent.
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub passes_to_children: bool,
    /// The kinds of quarter its holders may live in, each given once. Absent, they may live
    /// anywhere.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quarters: Vec<Id>,
    /// The occupations (M30) open or closed to it. Absent, all are open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occupations: Option<Access>,
    /// The offices (M36) open or closed to it. Absent, all are open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offices: Option<Access>,
    /// The keys it gives to levies, labour obligations, restrictions, distributions and
    /// exemptions, each whole or at a reduced rate.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub keys: Declarations<Key>,
    /// The kind of actor (M35) of the body through which its levies and orders pass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Id>,
}

impl Declared for Status {
    fn id(&self) -> &Id {
        &self.id
    }
}

impl Status {
    /// Whether its holder may follow the occupation.
    #[must_use]
    pub fn opens(&self, occupation: &Id) -> bool {
        match &self.occupations {
            None => true,
            Some(Access::Open(ids)) => ids.contains(occupation),
            Some(Access::Closed(ids)) => !ids.contains(occupation),
        }
    }
}

/// Which of a kind of thing are open to a status: only those named, or all but those named.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum Access {
    /// Only these, at least one, each given once.
    Open(Vec<Id>),
    /// All but these, at least one, each given once.
    Closed(Vec<Id>),
}

/// A key a status gives, which levies and other mechanisms read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Key {
    /// The key's identifier.
    pub id: Id,
    /// The rate at which the status bears it, in thousandths, from 1 to 1000; 1000 if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<Number<u32>>,
}

impl Declared for Key {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A household's social standing, which governs its dwelling, consumption and make-up.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Class {
    /// The class's identifier.
    pub id: Id,
    /// The statuses it sits within, each given once. In each dimension of these statuses, a
    /// household's head holds one of them. Absent, the class is open to every status.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<Id>,
    /// The grades within the class, highest first. A household takes the first whose condition
    /// it meets.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub grades: Declarations<Grade>,
    /// Whether a household takes the class by birth, from its parents, rather than by the tests;
    /// false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub by_birth: bool,
    /// The tests that define the class, of which a household meets one. Given if and only if the
    /// class is not taken by birth.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tests: Vec<ClassTest>,
    /// The dependants its households keep.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dependants: Vec<Dependant>,
    /// The dwellings it seeks, in order, each a building type and a share of one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dwellings: Vec<Dwelling>,
    /// Its ladder of wants (M28). Absent, every household of the class is in a grade that has
    /// one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ladder: Option<Ladder>,
    /// The form in which it takes its staple (M29). Absent, it takes its staple's members by
    /// their order of preference and works none at home.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub staple: Option<Staple>,
    /// The money, in base units of the money of account, at least 1, above which a row of its
    /// households in a rural unit buys the city's manufactures (M29). Absent, it holds nothing
    /// back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub balance: Option<Number<Money>>,
    /// The band of wealth its households typically fall in, which the buildings built for them
    /// have. Given if and only if the section declares bands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wealth_band: Option<Id>,
    /// The richer bands of wealth that a household of the class has from a stated wealth, poorest
    /// first. Absent, every household of the class has the class's band.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub richer_bands: Vec<RicherBand>,
}

impl Declared for Class {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A grade within a class.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Grade {
    /// The grade's identifier.
    pub id: Id,
    /// What places a household in the grade. Absent, every household of the class not in an
    /// earlier grade is in it, so only the last grade may lack one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<GradeBy>,
    /// The grade's ladder of wants (M28), which its households spend by in place of the class's.
    /// Absent, they spend by the class's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ladder: Option<Ladder>,
}

impl Declared for Grade {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// What places a household in a grade.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum GradeBy {
    /// A status its head holds, such as a rank.
    Status {
        /// The status.
        status: Id,
    },
    /// An office (M36) a member holds.
    Office {
        /// The office.
        office: Id,
    },
    /// A grade of its head's occupation (M30).
    Occupation {
        /// The occupation.
        occupation: Id,
        /// The occupation's grade.
        grade: Id,
    },
}

/// A test of a class: a household meets it if it meets every condition given.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClassTest {
    /// Statuses, of which the head holds one, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<Id>,
    /// Occupations (M30), of which the head follows one, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub occupations: Vec<Id>,
    /// A holding under a tenure, of a size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenure: Option<TenureTest>,
    /// The household's wealth, in base units of the money of account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wealth: Option<WealthBounds>,
    /// Whether the head has no occupation and the household holds nothing, apart from a home that
    /// it rents; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub idle: bool,
}

/// A holding a class's test requires.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TenureTest {
    /// The tenure (M38) it is held under.
    pub tenure: Id,
    /// Its area in square metres. Absent, a holding of any size meets the test.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<AreaBounds>,
}

/// Bounds on a household's wealth, in base units of the money of account: at least one, and when
/// both are given, the lower below the upper.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WealthBounds {
    /// The least wealth that meets the test.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_least: Option<Number<Money>>,
    /// The wealth that meets the test is below this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub below: Option<Number<Money>>,
}

/// Bounds on the area of a holding, in square metres: at least one, and when both are given, the
/// lower below the upper.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AreaBounds {
    /// The least area that meets the test.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_least: Option<Number<u32>>,
    /// The area that meets the test is below this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub below: Option<Number<u32>>,
}

/// A kind of dependant a class's households keep, by a term of hire or a bond.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Dependant {
    /// The term of hire (M31) they are kept by. Given if and only if there is no bond.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hire: Option<Id>,
    /// The kind of bond (M26) they are kept by. Given if and only if there is no term of hire.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bond: Option<Id>,
    /// The number a household keeps, at least 1.
    pub number: Number<u32>,
    /// The most a household may keep, at least the number. Absent, there is no limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cap: Option<Number<u32>>,
}

/// A dwelling a class seeks, or has only by grant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Dwelling {
    /// The building type.
    pub building_type: Id,
    /// The share of it, a declared dwelling share.
    pub share: Id,
    /// Whether a household has it only by grant or with an office, as a palace is, so that none
    /// moves to it by its wealth; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub by_grant: bool,
}

impl Dwelling {
    /// Whether it is the share `share` of the building type `building_type`.
    #[must_use]
    pub fn is(&self, building_type: &Id, share: &Id) -> bool {
        self.building_type == *building_type && self.share == *share
    }
}

/// A band of wealth that a household of a class has from a stated wealth, in place of the
/// class's own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RicherBand {
    /// The band of wealth, richer than the class's and than the one before it in the list.
    pub band: Id,
    /// The least wealth of a household in the band, in base units of the money of account, at
    /// least 1 and more than that of the one before it in the list.
    pub at_least: Number<Money>,
}

/// A band of wealth, such as poor or rich, by which a tileset chooses how a building looks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WealthBand {
    /// The band's identifier.
    pub id: Id,
}

impl Declared for WealthBand {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A share of a structure that a dwelling may be, such as a whole house, a floor, a room or a
/// bed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DwellingShare {
    /// The share's identifier.
    pub id: Id,
    /// Whether dwellings of the share are let by the night, as a bed in a lodging house is; false
    /// if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub by_night: bool,
    /// The least floor area for each person who lives in a dwelling of the share, in square
    /// metres, at least 1. Absent, a dwelling holds any number of people.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub floor_per_person: Option<Number<u32>>,
}

impl DwellingShare {
    /// The most people that a dwelling of the share with `floor_area` square metres of floor
    /// holds, which is never fewer than one. `None` if there is no limit.
    #[must_use]
    pub fn holds(&self, floor_area: u32) -> Option<u32> {
        let each = self.floor_per_person.as_ref()?.get();
        Some(floor_area.checked_div(each)?.max(1))
    }
}

impl Declared for DwellingShare {
    fn id(&self) -> &Id {
        &self.id
    }
}

fn yes() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}

fn is_false(value: &bool) -> bool {
    !*value
}

/// Checks that a count is at least 1, as `what` must be.
fn at_least_one(number: &Number<u32>, what: &str) -> Result<(), FieldError> {
    if number.get() == 0 {
        return Err(FieldError::new("", format!("{what} is at least 1")));
    }
    Ok(())
}

/// Checks that a list is not empty and gives no identifier twice.
fn check_list(ids: &[Id], field: &str, what: &str) -> Result<(), FieldError> {
    if ids.is_empty() {
        return Err(FieldError::new(field, format!("it names no {what}")));
    }
    check_unique(ids, field)
}

/// Checks bounds: at least one is given and, when both are, the lower is below the upper.
pub(crate) fn check_bounds(at_least: Option<i64>, below: Option<i64>) -> Result<(), FieldError> {
    match (at_least, below) {
        (None, None) => Err(FieldError::new("", "it gives no bound")),
        (Some(at_least), Some(below)) if at_least >= below => Err(FieldError::new(
            "below",
            "no value is both at least the lower bound and below the upper",
        )),
        _ => Ok(()),
    }
}

impl SocietySection {
    /// The declared status `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No status is declared with the identifier `id`.
    pub fn status(&self, id: &Id, field: &str) -> Result<&Status, FieldError> {
        self.statuses
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no status `{id}`")))
    }

    /// The declared class `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No class is declared with the identifier `id`.
    pub fn class(&self, id: &Id, field: &str) -> Result<&Class, FieldError> {
        self.classes
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no class `{id}`")))
    }

    /// The declared band of wealth `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No band of wealth is declared with the identifier `id`.
    pub fn wealth_band(&self, id: &Id, field: &str) -> Result<&WealthBand, FieldError> {
        self.wealth_bands
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no band of wealth `{id}`")))
    }

    /// Resolves the classes and statuses that the section of goods names: in the fees of flow
    /// goods under every value of their switches, the members and preferences of needs, and
    /// those restrictions favour.
    ///
    /// # Errors
    ///
    /// The first class or status that is not declared, with its path from the top of
    /// `goods.json`.
    pub fn resolve_goods(
        &self,
        goods: &GoodsSection,
        switches: &Switches,
    ) -> Result<(), FieldError> {
        let classes = |ids: &[Id], field: &str| {
            ids.iter()
                .enumerate()
                .try_for_each(|(at, id)| self.class(id, &format!("{field}[{at}]")).map(|_| ()))
        };
        for good in &goods.goods {
            if let Some(fee) = good.flow.as_ref().and_then(|flow| flow.fee.as_ref()) {
                fee.check(switches, |rows| {
                    rows.iter()
                        .enumerate()
                        .try_for_each(|(at, row)| classes(&row.classes, &format!("[{at}].classes")))
                })
                .map_err(|error| error.within(&format!("goods[{}].flow.fee", good.id)))?;
            }
        }
        for need in &goods.needs {
            let within = |error: FieldError| error.within(&format!("needs[{}]", need.id));
            for (at, member) in need.members.iter().enumerate() {
                for (index, forbidden) in member.forbidden.iter().enumerate() {
                    for (place, status) in forbidden.statuses.iter().enumerate() {
                        self.status(
                            status,
                            &format!("members[{at}].forbidden[{index}].statuses[{place}]"),
                        )
                        .map_err(within)?;
                    }
                }
            }
            for (at, preference) in need.preferences.iter().enumerate() {
                classes(&preference.classes, &format!("preferences[{at}].classes"))
                    .map_err(within)?;
            }
        }
        for restriction in &goods.restrictions {
            for (at, favoured) in restriction.favoured.iter().enumerate() {
                let field = format!("restrictions[{}].favoured[{at}]", restriction.id);
                match favoured {
                    Favoured::Status { status } => {
                        self.status(status, &format!("{field}.status"))?;
                    }
                    Favoured::Class { class } => {
                        self.class(class, &format!("{field}.class"))?;
                    }
                    Favoured::Members { .. } => {}
                }
            }
        }
        Ok(())
    }

    /// Checks the section, against the calendar, the switches and the sections of money and goods
    /// for the terms of bonds' prices and transitions' payments, and for the marks, needs and
    /// goods that ladders of wants name, and against the section of production for the crops
    /// that transitions' dates name, the kinds of land they grant and the recipes of staples.
    ///
    /// # Errors
    ///
    /// The first field found, in the order statuses, dimensions, bonds, dwelling shares, classes,
    /// transitions, ladders of wants and staples, the transitions that rungs must name, and the
    /// scale, that breaks a rule, with its path from the top of the file.
    pub fn validate(
        &self,
        context: &TermsContext<'_>,
        production: &ProductionSection,
    ) -> Result<(), FieldError> {
        for status in &self.statuses {
            self.check_status(status)
                .map_err(|error| error.within(&format!("statuses[{}]", status.id)))?;
        }
        if self.dimensions.len() > MAX_DIMENSIONS {
            return Err(FieldError::new(
                "dimensions",
                format!(
                    "there are {} dimensions of status, and a ruleset declares at most \
                     {MAX_DIMENSIONS}",
                    self.dimensions.len()
                ),
            ));
        }
        for dimension in &self.dimensions {
            self.check_dimension(dimension)
                .map_err(|error| error.within(&format!("dimensions[{}]", dimension.id)))?;
        }
        for bond in &self.bonds {
            self.check_bond(bond, context)
                .map_err(|error| error.within(&format!("bonds[{}]", bond.id)))?;
        }
        for share in &self.dwelling_shares {
            if let Some(floor) = &share.floor_per_person {
                let field = format!("dwelling_shares[{}].floor_per_person", share.id);
                at_least_one(floor, "the floor area for a person")
                    .map_err(|error| error.within(&field))?;
            }
        }
        for class in &self.classes {
            self.check_class(class)
                .map_err(|error| error.within(&format!("classes[{}]", class.id)))?;
        }
        for transition in &self.transitions {
            self.check_transition(transition, context, production)
                .map_err(|error| error.within(&format!("transitions[{}]", transition.id)))?;
        }
        for class in &self.classes {
            self.check_ladders(class, context)
                .and_then(|()| Self::check_consumption(class, context, production))
                .map_err(|error| error.within(&format!("classes[{}]", class.id)))?;
        }
        for transition in &self.transitions {
            self.check_named(transition)
                .map_err(|error| error.within(&format!("transitions[{}]", transition.id)))?;
        }
        self.check_scale()
    }

    /// The declared status `id`, which must be of the dimension `dimension`.
    fn status_of(&self, id: &Id, dimension: &Id, field: &str) -> Result<(), FieldError> {
        let status = self.status(id, field)?;
        if status.dimension != *dimension {
            return Err(FieldError::new(
                field,
                format!(
                    "`{id}` is a status of the dimension `{}`, not `{dimension}`",
                    status.dimension
                ),
            ));
        }
        Ok(())
    }

    fn check_dimension(&self, dimension: &Dimension) -> Result<(), FieldError> {
        self.status_of(&dimension.default, &dimension.id, "default")?;
        if let Birth::Drawn { shares, age, .. } = &dimension.birth {
            if shares.is_empty() {
                return Err(FieldError::new("birth.shares", "it names no status"));
            }
            let mut total = 0_u64;
            for (at, share) in shares.iter().enumerate() {
                let field = format!("birth.shares[{at}]");
                self.status_of(&share.status, &dimension.id, "status")
                    .map_err(|error| error.within(&field))?;
                if shares[..at]
                    .iter()
                    .any(|earlier| earlier.status == share.status)
                {
                    return Err(FieldError::new(
                        format!("{field}.status"),
                        format!("`{}` is given twice", share.status),
                    ));
                }
                at_least_one(&share.share, "a share")
                    .map_err(|error| error.within(&format!("{field}.share")))?;
                total += u64::from(share.share.get());
            }
            if total != 1000 {
                return Err(FieldError::new(
                    "birth.shares",
                    format!("the shares come to {total}, not 1000"),
                ));
            }
            if let Some(age) = age {
                at_least_one(age, "an age at which a status is found")
                    .map_err(|error| error.within("birth.age"))?;
            }
        }
        Ok(())
    }

    fn check_status(&self, status: &Status) -> Result<(), FieldError> {
        if self.dimensions.get(status.dimension.as_str()).is_none() {
            return Err(FieldError::new(
                "dimension",
                format!("there is no dimension `{}`", status.dimension),
            ));
        }
        if status.bondable && !self.bonds.iter().any(|bond| bond.status == status.id) {
            return Err(FieldError::new(
                "bondable",
                "no bond is attached to the status, so none of its holders can be held under one",
            ));
        }
        check_unique(&status.quarters, "quarters")?;
        for (access, field, what) in [
            (&status.occupations, "occupations", "occupation"),
            (&status.offices, "offices", "office"),
        ] {
            match access {
                Some(Access::Open(ids)) => check_list(ids, "open", what),
                Some(Access::Closed(ids)) => check_list(ids, "closed", what),
                None => Ok(()),
            }
            .map_err(|error| error.within(field))?;
        }
        for key in &status.keys {
            if let Some(rate) = &key.rate {
                let within = |error: FieldError| error.within(&format!("keys[{}].rate", key.id));
                at_least_one(rate, "a rate").map_err(within)?;
                at_most(rate, 1000, "a rate in thousandths").map_err(within)?;
            }
        }
        Ok(())
    }

    fn check_class(&self, class: &Class) -> Result<(), FieldError> {
        check_unique(&class.statuses, "statuses")?;
        for (at, status) in class.statuses.iter().enumerate() {
            self.status(status, &format!("statuses[{at}]"))?;
        }
        let grades: Vec<&Grade> = class.grades.iter().collect();
        for (at, grade) in grades.iter().enumerate() {
            let field = format!("grades[{}]", grade.id);
            match &grade.by {
                None if at + 1 < grades.len() => {
                    return Err(FieldError::new(
                        format!("{field}.by"),
                        "a grade without a condition takes every household not in an earlier \
                         grade, so it can only be the last",
                    ));
                }
                Some(by)
                    if grades[..at]
                        .iter()
                        .any(|earlier| earlier.by.as_ref() == Some(by)) =>
                {
                    return Err(FieldError::new(
                        format!("{field}.by"),
                        "an earlier grade has the same condition, so no household reaches this one",
                    ));
                }
                Some(GradeBy::Status { status }) => {
                    self.status_within(class, status, "status")
                        .map_err(|error| error.within(&format!("{field}.by")))?;
                }
                _ => {}
            }
        }
        match (class.by_birth, class.tests.is_empty()) {
            (true, false) => {
                return Err(FieldError::new(
                    "tests",
                    "a class taken by birth is not entered by the tests",
                ));
            }
            (false, true) => {
                return Err(FieldError::new(
                    "tests",
                    "a class not taken by birth is defined by its tests",
                ));
            }
            _ => {}
        }
        for (at, test) in class.tests.iter().enumerate() {
            self.check_test(class, test)
                .map_err(|error| error.within(&format!("tests[{at}]")))?;
        }
        for (at, dependant) in class.dependants.iter().enumerate() {
            let within = |error: FieldError| error.within(&format!("dependants[{at}]"));
            check_dependant(class, at, dependant).map_err(within)?;
            if let Some(bond) = &dependant.bond {
                self.bond(bond, "bond").map_err(within)?;
            }
        }
        for (at, dwelling) in class.dwellings.iter().enumerate() {
            let field = format!("dwellings[{at}]");
            if self.dwelling_shares.get(dwelling.share.as_str()).is_none() {
                return Err(FieldError::new(
                    format!("{field}.share"),
                    format!("there is no dwelling share `{}`", dwelling.share),
                ));
            }
            if class.dwellings[..at]
                .iter()
                .any(|earlier| earlier.is(&dwelling.building_type, &dwelling.share))
            {
                return Err(FieldError::new(field, "the dwelling is given twice"));
            }
        }
        match &class.wealth_band {
            Some(band) => {
                self.wealth_band(band, "wealth_band")?;
            }
            None if !self.wealth_bands.is_empty() => {
                return Err(FieldError::new(
                    "wealth_band",
                    "the ruleset declares bands of wealth, and the class names none",
                ));
            }
            None => {}
        }
        self.check_richer_bands(class)
    }

    /// Checks that a class's richer bands are declared, each richer than the one before, the
    /// first than the class's own, and from a greater wealth.
    fn check_richer_bands(&self, class: &Class) -> Result<(), FieldError> {
        let place = |id: &Id| self.wealth_bands.iter().position(|band| band.id == *id);
        let mut poorer = class.wealth_band.as_ref();
        let mut least = 0;
        for (at, richer) in class.richer_bands.iter().enumerate() {
            let field = format!("richer_bands[{at}]");
            self.wealth_band(&richer.band, &format!("{field}.band"))?;
            if let Some(poorer) = poorer
                && place(&richer.band) <= place(poorer)
            {
                return Err(FieldError::new(
                    format!("{field}.band"),
                    format!("`{}` is not richer than `{poorer}`", richer.band),
                ));
            }
            let wealth = richer.at_least.get().0;
            if wealth <= least {
                return Err(FieldError::new(
                    format!("{field}.at_least"),
                    format!("a wealth of {wealth} is not above {least}"),
                ));
            }
            poorer = Some(&richer.band);
            least = wealth;
        }
        Ok(())
    }

    /// The declared status `id`, which the class `class` must allow: where the class sits within
    /// statuses of the dimension of `id`, it is one of them.
    fn status_within(&self, class: &Class, id: &Id, field: &str) -> Result<(), FieldError> {
        let status = self.status(id, field)?;
        let allowed: Vec<&Id> = class
            .statuses
            .iter()
            .filter(|allowed| {
                self.statuses
                    .get(allowed.as_str())
                    .is_some_and(|allowed| allowed.dimension == status.dimension)
            })
            .collect();
        if !allowed.is_empty() && !allowed.contains(&id) {
            return Err(FieldError::new(
                field,
                format!("the class does not sit within the status `{id}`"),
            ));
        }
        Ok(())
    }

    fn check_test(&self, class: &Class, test: &ClassTest) -> Result<(), FieldError> {
        if *test == ClassTest::default() {
            return Err(FieldError::new("", "the test gives no condition"));
        }
        check_unique(&test.statuses, "statuses")?;
        for (at, id) in test.statuses.iter().enumerate() {
            self.status_within(class, id, &format!("statuses[{at}]"))?;
        }
        check_unique(&test.occupations, "occupations")?;
        if test.idle && (!test.occupations.is_empty() || test.tenure.is_some()) {
            return Err(FieldError::new(
                "idle",
                "a household with no occupation and no holding cannot also need one",
            ));
        }
        if let Some(area) = test.tenure.as_ref().and_then(|tenure| tenure.area.as_ref()) {
            check_bounds(
                area.at_least.as_ref().map(|area| i64::from(area.get())),
                area.below.as_ref().map(|area| i64::from(area.get())),
            )
            .map_err(|error| error.within("tenure.area"))?;
        }
        if let Some(wealth) = &test.wealth {
            check_bounds(
                wealth.at_least.as_ref().map(|wealth| wealth.get().0),
                wealth.below.as_ref().map(|wealth| wealth.get().0),
            )
            .map_err(|error| error.within("wealth"))?;
        }
        Ok(())
    }
}

/// Checks the dependant at `at` of the class `class`.
fn check_dependant(class: &Class, at: usize, dependant: &Dependant) -> Result<(), FieldError> {
    let (field, id) = match (&dependant.hire, &dependant.bond) {
        (Some(term), None) => ("hire", term),
        (None, Some(bond)) => ("bond", bond),
        _ => {
            return Err(FieldError::new(
                "",
                "a dependant is kept by a term of hire or by a bond, and not both",
            ));
        }
    };
    if class.dependants[..at]
        .iter()
        .any(|earlier| earlier.hire == dependant.hire && earlier.bond == dependant.bond)
    {
        return Err(FieldError::new(
            field,
            format!("`{id}` is given twice among the class's dependants"),
        ));
    }
    at_least_one(&dependant.number, "the number kept").map_err(|error| error.within("number"))?;
    if let Some(cap) = &dependant.cap
        && cap.get() < dependant.number.get()
    {
        return Err(FieldError::new(
            "cap",
            format!(
                "the most a household may keep, {}, is less than the number it keeps, {}",
                cap.get(),
                dependant.number.get()
            ),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
