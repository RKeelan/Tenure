//! Land use (mechanism M14) and common rights (M16): the kinds of land, with the courses that
//! share each kind's area among crops, fallow and grazing, the grades of land, the conversions
//! that move land from one kind to another, and the rights of households to take from land they
//! do not hold. `docs/specs/ruleset.md` specifies the encoding.
//!
//! A kind of land is cropped or grazed by its courses, and a site of extraction by its site; a
//! kind with neither is closed to all use. A kind that is a site of extraction is one site of a
//! kind of site for every so many hectares, at which the recipes whose venue is a site of that
//! kind are worked, and from which common rights take goods.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{
    Amount, GroupLabour, ProductionSection, Recipe, Venue, check_amounts, check_group_labour,
    check_stocked,
};
use crate::document::Id;
use crate::fixed::Quantity;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::{Calendar, check_unique};
use crate::ruleset::goods::{GoodsSection, Payee, at_least_one, is_false, positive_quantity};
use crate::ruleset::mechanisms::{Declarations, Declared};
use crate::ruleset::money::UnitPrice;
use crate::ruleset::number::Number;
use crate::ruleset::switch::{SwitchCondition, Switches, at_most, check_when};

/// Land use (M14): the kinds of land, the grades of land, the conversions between kinds, and the
/// rule by which holders plan their courses.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LandUse {
    /// The kinds of land, at least one.
    pub kinds: Declarations<LandKind>,
    /// The grades of land that the city document gives rural units and parcels, by which a
    /// crop's yield is multiplied.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub grades: Declarations<Grade>,
    /// The conversions, each moving land from one kind to another.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub conversions: Declarations<Conversion>,
    /// The rule by which holders share each kind's area among its courses each year. Absent, the
    /// plan is fixed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<Plan>,
}

/// The cycles of kinds of land that revert to one another, each by its first kind in the order that
/// they are declared, and listed from that one in the order in which they revert.
type Cycles<'a> = BTreeMap<&'a Id, Vec<&'a Id>>;

impl LandUse {
    /// The cycles of kinds that revert to one another. Each kind is followed once, so this takes
    /// time in proportion to the number of kinds, times its logarithm.
    fn cycles(&self) -> Cycles<'_> {
        let ids: Vec<&Id> = self.kinds.iter().map(|kind| &kind.id).collect();
        let positions: BTreeMap<&Id, usize> = ids.iter().copied().zip(0..).collect();
        let reverts_to = |kind: &LandKind| {
            let to = kind.depends_on.as_ref()?.reverts_to();
            positions.get(to).copied()
        };
        let next: Vec<Option<usize>> = self.kinds.iter().map(reverts_to).collect();
        let mut cycles = BTreeMap::new();
        let mut reached = vec![false; ids.len()];
        for start in 0..ids.len() {
            let mut path = Vec::new();
            let mut here = Some(start);
            while let Some(kind) = here
                && !reached[kind]
            {
                reached[kind] = true;
                path.push(kind);
                here = next[kind];
            }
            // The path has met itself, and not one from another start.
            if let Some(kind) = here
                && let Some(from) = path.iter().position(|&passed| passed == kind)
            {
                let mut cycle = path.split_off(from);
                let first = (0..cycle.len()).min_by_key(|&at| cycle[at]);
                cycle.rotate_left(first.unwrap_or(0));
                cycles.insert(ids[cycle[0]], cycle.iter().map(|&at| ids[at]).collect());
            }
        }
        cycles
    }
}

/// A kind of land: what it is used for, what it depends on and how cropping wears it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LandKind {
    /// The kind's identifier.
    pub id: Id,
    /// The courses among which the kind's area is shared each year, their shares coming to 1000.
    /// Absent, the land is neither cropped nor grazed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub courses: Vec<Course>,
    /// Whether the courses rotate over the land from year to year, so that each part of it
    /// passes through each course in the order given; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub rotate: bool,
    /// The site of extraction that the land is. Absent, nothing is extracted from it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<LandSite>,
    /// What the kind depends on, without which its land reverts to another kind. Absent, it
    /// depends on nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depends_on: Option<Dependence>,
    /// The land's condition, which falls with cropping, recovers with rest and multiplies the
    /// yield. Absent, cropping does not wear the land.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<LandCondition>,
}

impl Declared for LandKind {
    fn id(&self) -> &Id {
        &self.id
    }
}

impl LandKind {
    /// Whether the land is closed to all use: neither cropped, grazed nor a site of extraction.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.courses.is_empty() && self.site.is_none()
    }

    /// Whether a course of the kind grows the crop `crop`, as its crop or its second crop.
    #[must_use]
    pub fn grows(&self, crop: &Id) -> bool {
        self.courses.iter().any(|course| match course {
            Course::Crop {
                crop: first,
                second_crop,
                ..
            } => {
                first == crop
                    || second_crop
                        .as_ref()
                        .is_some_and(|second| &second.crop == crop)
            }
            Course::Fallow { .. } | Course::Grazing { .. } => false,
        })
    }

    /// Whether a course of the kind is grazed.
    #[must_use]
    pub fn is_grazed(&self) -> bool {
        self.courses
            .iter()
            .any(|course| matches!(course, Course::Grazing { .. }))
    }
}

/// A course: what a share of a kind's area carries in a year.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Course {
    /// A crop (M13), which may be followed in the same year by a second crop.
    Crop {
        /// The crop, grown on the kind.
        crop: Id,
        /// The share of the kind's area, in thousandths, at least 1.
        share: Number<u32>,
        /// The second crop sown on part of the course after the crop's harvest. Absent, none
        /// is.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        second_crop: Option<SecondCrop>,
    },
    /// Fallow: land rested for the year.
    Fallow {
        /// The share of the kind's area, in thousandths, at least 1.
        share: Number<u32>,
    },
    /// Grazing: land in grass, on which the herds of the kind are kept.
    Grazing {
        /// The share of the kind's area, in thousandths, at least 1.
        share: Number<u32>,
    },
}

impl Course {
    /// The course's share of the kind's area.
    #[must_use]
    pub fn share(&self) -> &Number<u32> {
        match self {
            Self::Crop { share, .. } | Self::Fallow { share } | Self::Grazing { share } => share,
        }
    }
}

/// A second crop: one sown on part of a course after the course's crop is harvested.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SecondCrop {
    /// The crop, grown on the kind, which can be a second crop.
    pub crop: Id,
    /// The share of the course's area that carries it, in thousandths, from 1 to 1000.
    pub share: Number<u32>,
}

/// The site of extraction that land of a kind is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LandSite {
    /// The kind of site, at which recipes are worked (M13).
    pub site_kind: Id,
    /// The hectares of the land that make one site, at least 1.
    pub hectares: Number<u32>,
}

/// What a kind of land depends on, and the kind its land reverts to without it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Dependence {
    /// A work (M55) that protects or drains the land, such as a dyke; the land reverts when the
    /// work has failed.
    Work {
        /// The kind of work.
        work_kind: Id,
        /// The kind of land it reverts to.
        reverts_to: Id,
    },
    /// Water from a source (M56), as irrigated land has; the land reverts when it receives none.
    Water {
        /// The water source.
        source: Id,
        /// The kind of land it reverts to.
        reverts_to: Id,
    },
}

impl Dependence {
    /// The kind of land it reverts to.
    #[must_use]
    pub fn reverts_to(&self) -> &Id {
        match self {
            Self::Work { reverts_to, .. } | Self::Water { reverts_to, .. } => reverts_to,
        }
    }
}

/// The condition of land of a kind: a number in thousandths, held for each rural unit's land of
/// the kind, that falls with cropping, recovers with rest and flooding, and multiplies the yield
/// of every crop grown on it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LandCondition {
    /// The fall for each crop taken without a fallow year before it, in thousandths, from 1 to
    /// 1000.
    pub fall: Number<u32>,
    /// The recovery for each fallow year, in thousandths, at most 1000.
    pub fallow: Number<u32>,
    /// The recovery for each flood, in thousandths, at most 1000; 0 if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flood: Option<Number<u32>>,
    /// The least condition, in thousandths, below 1000.
    pub floor: Number<u32>,
    /// The conditions below which crops of the kind cannot be grown, each crop given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub crops: Vec<CropCondition>,
}

/// The condition below which a crop cannot be grown.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CropCondition {
    /// The crop, grown on the kind.
    pub crop: Id,
    /// The least condition at which it is grown, in thousandths, above the floor and at most
    /// 1000.
    pub least: Number<u32>,
}

/// A grade of land.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Grade {
    /// The grade's identifier.
    pub id: Id,
}

impl Declared for Grade {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A conversion of land from one kind to another, as reclamation, enclosure or planting does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Conversion {
    /// The conversion's identifier.
    pub id: Id,
    /// The switch values under which the conversion may be made; absent, it always may.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The kind of land converted.
    pub from: Id,
    /// The kind it becomes.
    pub to: Id,
    /// The labour of converting a hectare, by labour group (M32).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labour: Vec<GroupLabour>,
    /// The materials consumed in converting a hectare, each good given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub materials: Vec<Amount>,
    /// The years before the new land bears, at least 1. Absent, it bears the next year.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub years: Option<Number<u32>>,
    /// The kind of work (M55) without which the conversion cannot be made. Absent, it needs
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work_kind: Option<Id>,
    /// The least share of the rural unit's cropped land, in thousandths, from 1 to 1000, that
    /// the holder who converts must hold. Absent, any holder may convert.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holder_share: Option<Number<u32>>,
    /// The common rights (M16) on the converted land that the conversion ends, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ends: Vec<Id>,
    /// The share of a water source (M56) that the new land takes from the outlets below it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub water: Option<WaterShare>,
}

impl Declared for Conversion {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A share of a water source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WaterShare {
    /// The water source (M56).
    pub source: Id,
    /// The share of its capacity, in thousandths, from 1 to 1000.
    pub share: Number<u32>,
}

/// The rule by which holders share each kind's area among its courses.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Plan {
    /// Each year the courses take the shares the kind gives them.
    Fixed {},
    /// Each year a holder moves up to a share of its area toward the courses with the higher net
    /// return at the last year's prices.
    Responsive {
        /// The most of a holder's area moved in a year, in thousandths, from 1 to 1000.
        share: Number<u32>,
    },
}

/// A right of a set of households to take something from land of a kind that they do not hold
/// (M16).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CommonRight {
    /// The right's identifier.
    pub id: Id,
    /// The switch values under which the right holds; absent, it always does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The kind of land it is exercised on, which is not closed to all use.
    pub land_kind: Id,
    /// Those who hold it.
    pub holders: RightHolders,
    /// The mark (M1) whose days are the season in which it holds. Absent, it holds all year.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<Id>,
    /// What may be taken.
    pub takes: Take,
    /// The due paid for what is taken. Absent, it is taken free.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<Due>,
    /// Whether the land's superior may reserve it, which ends the right; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub reserve: bool,
    /// Whether those who lose the right are paid for it; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub paid: bool,
}

impl Declared for CommonRight {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// Those who hold a common right.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum RightHolders {
    /// The members of a body of a kind of actor (M35).
    Members {
        /// The kind of actor.
        actor_kind: Id,
    },
    /// The households of the rural unit or district where the land lies.
    Households {},
    /// Everyone.
    Everyone {},
}

/// What a common right takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Take {
    /// Grazing, by the stint: so many head for so many hectares of each holding, on land with
    /// courses: its grazing and fallow, and its crops' stubble after the harvest.
    Grazing {
        /// The livestock (M9) grazed, which a herd keeps.
        livestock: Id,
        /// The head, at least 1.
        head: Number<u32>,
        /// The hectares of a holding, at least 1.
        hectares: Number<u32>,
    },
    /// A quantity of a good for a household in a year, taken at the land's capacity as a site
    /// of extraction.
    Good {
        /// The good (M9).
        good: Id,
        /// The quantity, in thousandths of its SI unit or in items, at least 1.
        quantity: Number<Quantity>,
    },
}

/// The due paid for what a common right takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Due {
    /// The price of a head grazed for the season, or of a unit of the good taken.
    pub price: UnitPrice,
    /// The fund that receives it.
    pub payee: Payee,
}

impl ProductionSection {
    /// The declared kind of land `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No kind of land is declared with the identifier `id`.
    pub fn land_kind(&self, id: &Id, field: &str) -> Result<&LandKind, FieldError> {
        self.land_use
            .as_ref()
            .and_then(|land_use| land_use.kinds.get(id.as_str()))
            .ok_or_else(|| FieldError::new(field, format!("there is no kind of land `{id}`")))
    }

    /// Checks that a grade of land is declared, in the field `field`.
    pub(crate) fn check_grade(&self, id: &Id, field: &str) -> Result<(), FieldError> {
        if self
            .land_use
            .as_ref()
            .and_then(|land_use| land_use.grades.get(id.as_str()))
            .is_none()
        {
            return Err(FieldError::new(
                field,
                format!("there is no grade of land `{id}`"),
            ));
        }
        Ok(())
    }

    /// Checks that a tree crop on the kind of land `land_kind`, bearing `years` after planting,
    /// can be planted: a conversion to the kind gives at least as many years before it bears.
    pub(super) fn check_planted(&self, land_kind: &Id, years: u32) -> Result<(), FieldError> {
        let planted = self.land_use.as_ref().is_some_and(|land_use| {
            land_use.conversions.iter().any(|conversion| {
                &conversion.to == land_kind
                    && conversion
                        .years
                        .as_ref()
                        .is_some_and(|given| given.get() >= years)
            })
        });
        if !planted {
            return Err(FieldError::new(
                "years_to_bearing",
                format!(
                    "a tree crop is planted by a conversion of land, and no conversion to \
                     `{land_kind}` gives at least {years} years before it bears"
                ),
            ));
        }
        Ok(())
    }

    /// The recipes worked at sites of the kind `site_kind`.
    fn site_recipes<'a>(&'a self, site_kind: &'a Id) -> impl Iterator<Item = &'a Recipe> {
        self.recipes.iter().filter(move |recipe| {
            matches!(&recipe.venue, Venue::Site { site_kind: kind, .. } if kind == site_kind)
        })
    }

    /// Checks land use, if the section has it, and then each common right.
    pub(super) fn check_land(
        &self,
        goods: &GoodsSection,
        calendar: &Calendar,
        switches: &Switches,
    ) -> Result<(), FieldError> {
        if let Some(land_use) = &self.land_use {
            self.check_land_use(land_use, goods, switches)
                .map_err(|error| error.within("land_use"))?;
        }
        for right in &self.common_rights {
            self.check_right(right, goods, calendar, switches)
                .map_err(|error| error.within(&format!("common_rights[{}]", right.id)))?;
        }
        Ok(())
    }

    /// Checks land use in the order of its fields.
    fn check_land_use(
        &self,
        land_use: &LandUse,
        goods: &GoodsSection,
        switches: &Switches,
    ) -> Result<(), FieldError> {
        if land_use.kinds.is_empty() {
            return Err(FieldError::new("kinds", "there is no kind of land"));
        }
        let cycles = land_use.cycles();
        for kind in &land_use.kinds {
            self.check_kind(kind, &cycles)
                .map_err(|error| error.within(&format!("kinds[{}]", kind.id)))?;
        }
        for conversion in &land_use.conversions {
            self.check_conversion(conversion, goods, switches)
                .map_err(|error| error.within(&format!("conversions[{}]", conversion.id)))?;
        }
        if let Some(Plan::Responsive { share }) = &land_use.plan {
            check_share(share, "the share of area moved in a year")
                .map_err(|error| error.within("plan.share"))?;
        }
        Ok(())
    }

    /// Checks a kind of land in the order of its fields. `cycles` is what [`LandUse::cycles`] gives.
    fn check_kind(&self, kind: &LandKind, cycles: &Cycles<'_>) -> Result<(), FieldError> {
        let mut total = 0_u64;
        for (at, course) in kind.courses.iter().enumerate() {
            self.check_course(kind, course)
                .map_err(|error| error.within(&format!("courses[{at}]")))?;
            total += u64::from(course.share().get());
        }
        if !kind.courses.is_empty() && total != 1000 {
            return Err(FieldError::new(
                "courses",
                format!("the shares of the courses come to {total}, not 1000"),
            ));
        }
        if kind.rotate {
            if kind.courses.len() < 2 {
                return Err(FieldError::new(
                    "rotate",
                    "courses rotate only where there are two or more",
                ));
            }
            if let Some(tree) = kind.courses.iter().find_map(|course| match course {
                Course::Crop { crop, .. } => self
                    .crops
                    .get(crop.as_str())
                    .filter(|crop| crop.years_to_bearing.is_some()),
                Course::Fallow { .. } | Course::Grazing { .. } => None,
            }) {
                return Err(FieldError::new(
                    "rotate",
                    format!(
                        "`{}` is a tree crop, which stands for years, so its courses do not \
                         rotate",
                        tree.id
                    ),
                ));
            }
        }
        if let Some(site) = &kind.site {
            if self.site_recipes(&site.site_kind).next().is_none() {
                return Err(FieldError::new(
                    "site.site_kind",
                    format!(
                        "no recipe is worked at a site of the kind `{}`",
                        site.site_kind
                    ),
                ));
            }
            at_least_one(&site.hectares, "the hectares of a site")
                .map_err(|error| error.within("site.hectares"))?;
        }
        if kind.depends_on.is_some() {
            self.check_reversion(kind, cycles)
                .map_err(|error| error.within("depends_on.reverts_to"))?;
        }
        if let Some(condition) = &kind.condition {
            self.check_condition(kind, condition)
                .map_err(|error| error.within("condition"))?;
        }
        Ok(())
    }

    /// Checks a course of the kind of land `kind`.
    fn check_course(&self, kind: &LandKind, course: &Course) -> Result<(), FieldError> {
        at_least_one(course.share(), "a course's share").map_err(|error| error.within("share"))?;
        let Course::Crop {
            crop, second_crop, ..
        } = course
        else {
            return Ok(());
        };
        let first = self.crop(crop, "crop")?;
        check_grown_on(&first.land_kind, kind, crop, "crop")?;
        let Some(second) = second_crop else {
            return Ok(());
        };
        if first.years_to_bearing.is_some() {
            return Err(FieldError::new(
                "second_crop",
                format!(
                    "`{crop}` is a tree crop, which stands all year, so no second crop follows it"
                ),
            ));
        }
        let found = self.crop(&second.crop, "second_crop.crop")?;
        check_grown_on(&found.land_kind, kind, &second.crop, "second_crop.crop")?;
        if !found.second_crop {
            return Err(FieldError::new(
                "second_crop.crop",
                format!("`{}` cannot be a second crop", second.crop),
            ));
        }
        check_share(&second.share, "a second crop's share")
            .map_err(|error| error.within("second_crop.share"))
    }

    /// Checks that the kind of land `kind` reverts to a declared kind, and that it is not the
    /// first of a cycle in `cycles`, which is what [`LandUse::cycles`] gives. A kind further along
    /// that is not declared is reported by its own check, and a cycle that `kind` leads into
    /// without being its first is reported by that.
    fn check_reversion(&self, kind: &LandKind, cycles: &Cycles<'_>) -> Result<(), FieldError> {
        let Some(dependence) = &kind.depends_on else {
            return Ok(());
        };
        self.land_kind(dependence.reverts_to(), "")?;
        let Some(cycle) = cycles.get(&kind.id) else {
            return Ok(());
        };
        let names: Vec<String> = cycle.iter().map(|id| format!("`{id}`")).collect();
        Err(FieldError::new(
            "",
            format!(
                "{} revert to one another in a cycle, so their land would never settle on a kind",
                names.join(", ")
            ),
        ))
    }

    /// Checks the condition of the kind of land `kind`.
    fn check_condition(
        &self,
        kind: &LandKind,
        condition: &LandCondition,
    ) -> Result<(), FieldError> {
        if !kind
            .courses
            .iter()
            .any(|course| matches!(course, Course::Crop { .. }))
        {
            return Err(FieldError::new(
                "",
                "the kind grows no crop, so cropping does not wear it",
            ));
        }
        check_share(&condition.fall, "the fall for a crop")
            .map_err(|error| error.within("fall"))?;
        at_most(&condition.fallow, 1000, "a recovery in thousandths")
            .map_err(|error| error.within("fallow"))?;
        if let Some(flood) = &condition.flood {
            at_most(flood, 1000, "a recovery in thousandths")
                .map_err(|error| error.within("flood"))?;
        }
        at_most(&condition.floor, 999, "a floor below 1000")
            .map_err(|error| error.within("floor"))?;
        for (at, entry) in condition.crops.iter().enumerate() {
            let field = format!("crops[{at}]");
            let crop = self
                .crop(&entry.crop, "crop")
                .map_err(|error| error.within(&field))?;
            check_grown_on(&crop.land_kind, kind, &entry.crop, "crop")
                .map_err(|error| error.within(&field))?;
            if condition.crops[..at]
                .iter()
                .any(|other| other.crop == entry.crop)
            {
                return Err(FieldError::new(
                    format!("{field}.crop"),
                    format!("`{}` is given twice", entry.crop),
                ));
            }
            let least = entry.least.get();
            let floor = condition.floor.get();
            if least <= floor {
                return Err(FieldError::new(
                    format!("{field}.least"),
                    format!(
                        "{least} is not above the floor of {floor}, so the crop would never be \
                         barred"
                    ),
                ));
            }
            at_most(&entry.least, 1000, "a condition in thousandths")
                .map_err(|error| error.within(&format!("{field}.least")))?;
        }
        Ok(())
    }

    /// Checks a conversion in the order of its fields.
    fn check_conversion(
        &self,
        conversion: &Conversion,
        goods: &GoodsSection,
        switches: &Switches,
    ) -> Result<(), FieldError> {
        check_when(conversion.when.as_ref(), switches)?;
        self.land_kind(&conversion.from, "from")?;
        self.land_kind(&conversion.to, "to")?;
        if conversion.to == conversion.from {
            return Err(FieldError::new(
                "to",
                format!(
                    "the conversion leaves `{}` as it is: land is converted to another kind",
                    conversion.to
                ),
            ));
        }
        check_group_labour(&conversion.labour).map_err(|error| error.within("labour"))?;
        check_amounts(&conversion.materials, goods, "a material")
            .and_then(|()| check_stocked(&conversion.materials, goods))
            .map_err(|error| error.within("materials"))?;
        if let Some(years) = &conversion.years {
            at_least_one(years, "the years before the land bears")
                .map_err(|error| error.within("years"))?;
        }
        if let Some(share) = &conversion.holder_share {
            check_share(share, "the holder's share")
                .map_err(|error| error.within("holder_share"))?;
        }
        check_unique(&conversion.ends, "ends")?;
        for (at, right) in conversion.ends.iter().enumerate() {
            let field = format!("ends[{at}]");
            let Some(found) = self.common_rights.get(right.as_str()) else {
                return Err(FieldError::new(
                    field,
                    format!("there is no common right `{right}`"),
                ));
            };
            if found.land_kind != conversion.from {
                return Err(FieldError::new(
                    field,
                    format!(
                        "`{right}` is a right on `{}`, not on the land the conversion takes",
                        found.land_kind
                    ),
                ));
            }
        }
        if let Some(water) = &conversion.water {
            check_share(&water.share, "a share of a water source")
                .map_err(|error| error.within("water.share"))?;
        }
        Ok(())
    }

    /// Checks a common right in the order of its fields.
    fn check_right(
        &self,
        right: &CommonRight,
        goods: &GoodsSection,
        calendar: &Calendar,
        switches: &Switches,
    ) -> Result<(), FieldError> {
        check_when(right.when.as_ref(), switches)?;
        let kind = self.land_kind(&right.land_kind, "land_kind")?;
        if kind.is_closed() {
            return Err(FieldError::new(
                "land_kind",
                format!(
                    "`{}` is closed to all use, so no right is exercised on it",
                    kind.id
                ),
            ));
        }
        if let Some(season) = &right.season
            && calendar.marks.get(season.as_str()).is_none()
        {
            return Err(FieldError::new(
                "season",
                format!("there is no mark `{season}`"),
            ));
        }
        match &right.takes {
            Take::Grazing {
                livestock,
                head,
                hectares,
            } => {
                if kind.courses.is_empty() {
                    return Err(FieldError::new(
                        "takes",
                        format!(
                            "`{}` has no courses, so it is not grazed: grazing is on its \
                             courses of grazing and fallow, and on the stubble of its crops",
                            kind.id
                        ),
                    ));
                }
                let good = goods
                    .good(livestock, "livestock")
                    .map_err(|error| error.within("takes"))?;
                if good.livestock.is_none() {
                    return Err(FieldError::new(
                        "takes.livestock",
                        format!("`{livestock}` is not livestock"),
                    ));
                }
                if !self.herds.iter().any(|herd| &herd.livestock == livestock) {
                    return Err(FieldError::new(
                        "takes.livestock",
                        format!(
                            "no herd keeps `{livestock}`, so there is no herd for the right to \
                             graze"
                        ),
                    ));
                }
                at_least_one(head, "the head of a stint")
                    .map_err(|error| error.within("takes.head"))?;
                at_least_one(hectares, "the hectares of a stint")
                    .map_err(|error| error.within("takes.hectares"))?;
            }
            Take::Good { good, quantity } => {
                let found = goods
                    .good(good, "good")
                    .map_err(|error| error.within("takes"))?;
                if found.is_flow() {
                    return Err(FieldError::new(
                        "takes.good",
                        format!(
                            "`{good}` is a flow good, which is never stocked, so it is not \
                             taken from land"
                        ),
                    ));
                }
                let Some(site) = &kind.site else {
                    return Err(FieldError::new(
                        "takes.good",
                        format!(
                            "`{}` is not a site of extraction, so a right takes only grazing \
                             from it",
                            kind.id
                        ),
                    ));
                };
                let extracted = self
                    .site_recipes(&site.site_kind)
                    .any(|recipe| recipe.outputs.iter().any(|output| &output.good == good));
                if !extracted {
                    return Err(FieldError::new(
                        "takes.good",
                        format!(
                            "no recipe worked at a site of the kind `{}` yields `{good}`",
                            site.site_kind
                        ),
                    ));
                }
                positive_quantity(quantity, "the quantity a household takes")
                    .map_err(|error| error.within("takes.quantity"))?;
            }
        }
        if let Some(due) = &right.due {
            due.price
                .check()
                .map_err(|error| error.within("due.price"))?;
        }
        Ok(())
    }
}

/// Checks that a crop named in the field `field` of the kind of land `kind` is grown on it.
fn check_grown_on(
    grown_on: &Id,
    kind: &LandKind,
    crop: &Id,
    field: &str,
) -> Result<(), FieldError> {
    if grown_on != &kind.id {
        return Err(FieldError::new(
            field,
            format!("`{crop}` is grown on `{grown_on}`, not on `{}`", kind.id),
        ));
    }
    Ok(())
}

/// Checks a share in thousandths from 1 to 1000, as `what` must be.
fn check_share(share: &Number<u32>, what: &str) -> Result<(), FieldError> {
    at_least_one(share, what).and_then(|()| at_most(share, 1000, "a share in thousandths"))
}

#[cfg(test)]
mod tests;
