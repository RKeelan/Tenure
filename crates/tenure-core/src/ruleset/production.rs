//! Production (mechanisms M13 to M16): the recipes that turn inputs into outputs in one step of
//! work, the cuts that limit, under a switch, how much of an input one venue may use in a year,
//! the crops and herds that work land, the rule that varies the harvest from year to year, and,
//! in the submodule `land`, the kinds of land and the common rights over them.
//! `docs/specs/ruleset.md` specifies the encoding.
//!
//! A recipe is worked at a venue: an establishment, a household, a rural unit or a site of
//! extraction. A crop, the field form of a recipe, and a herd are declared apart from the
//! recipes, so that what names a crop, such as a harvest anchor of the calendar, cannot name a
//! recipe.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::calendar::{Calendar, DateExpr, DateRef, check_unique};
use super::chains::longest_chains;
use super::goods::{GoodsSection, at_least_one, is_false, positive_quantity};
use super::mechanisms::{Declarations, Declared};
use super::money::UnitPrice;
use super::number::Number;
use super::switch::{SwitchCondition, Switched, Switches, at_most, check_when};
use crate::document::Id;
use crate::fixed::Quantity;

mod land;

pub use land::{
    CommonRight, Conversion, Course, CropCondition, Dependence, Due, Grade, LandCondition,
    LandKind, LandSite, LandUse, Plan, RightHolders, SecondCrop, Take, WaterShare,
};

/// The section's recipes and cuts and its crops and herds (M13), harvest variation (M15), land
/// use (M14) and common rights (M16).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProductionSection {
    /// The recipes (M13), each worked at a venue.
    pub recipes: Declarations<Recipe>,
    /// The cuts, each limiting under a switch the quantity of an input that one venue may use in
    /// some recipes together in a year.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub cuts: Declarations<Cut>,
    /// The crops (M13), each grown on land of a kind.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub crops: Declarations<Crop>,
    /// The herds (M13), each kept on grazed land of a kind.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub herds: Declarations<Herd>,
    /// The rule that draws the harvest factor (M15), with its weather regions and crop groups.
    /// Absent, no crop can be declared, since every crop belongs to a group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub harvest_variation: Option<HarvestVariation>,
    /// The kinds of land, with their courses, grades and conversions (M14). Absent, no crop or
    /// herd can be declared, since each is kept on land of a kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub land_use: Option<LandUse>,
    /// The common rights (M16), each over land of a kind.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub common_rights: Declarations<CommonRight>,
}

/// A rule that turns inputs into outputs in one step of work, a batch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    /// The recipe's identifier.
    pub id: Id,
    /// The switch values under which the recipe may be worked; absent, it always may.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// Where it is worked.
    pub venue: Venue,
    /// Whether it is the per-head form, worked by a household for each member each day with no
    /// input or labour; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub per_head: bool,
    /// Whether it is the custom form, worked by an establishment on a customer's goods and
    /// returned to the customer less a fee; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub custom: bool,
    /// The goods a batch consumes, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<Amount>,
    /// The capital a batch uses without consuming it, each good given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capital: Vec<Capital>,
    /// The labour of a batch, by occupation or by labour group.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labour: Vec<Labour>,
    /// The goods a batch makes, by-products included, each given once; for the per-head form,
    /// what each member makes each day.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outputs: Vec<Amount>,
    /// The mark (M1) whose days are the season in which it is worked. Absent, it is worked all
    /// year.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<Id>,
}

impl Declared for Recipe {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// Where a recipe is worked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Venue {
    /// An establishment of a kind (M30).
    Establishment {
        /// The kind of establishment.
        establishment_kind: Id,
    },
    /// A household, for work done at home.
    Household {},
    /// A rural unit, for rural crafts.
    RuralUnit {},
    /// A site of extraction, such as a mine, quarry, salt pan, fishery or forest, where output
    /// needs only labour up to the site's capacity.
    Site {
        /// The kind of site.
        site_kind: Id,
        /// The most batches one site yields in a day, at least 1.
        capacity: Number<u32>,
    },
}

impl Venue {
    /// Whether the venue's labour is stated by labour group, as a household's and a rural
    /// unit's is, rather than by occupation.
    fn works_by_group(&self) -> bool {
        matches!(self, Self::Household {} | Self::RuralUnit {})
    }
}

/// An amount of a good.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Amount {
    /// The good (M9).
    pub good: Id,
    /// The amount, in thousandths of the good's SI unit or in items, at least 1.
    pub quantity: Number<Quantity>,
}

/// A good that a recipe uses without consuming it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Capital {
    /// The good (M9), which can serve as capital.
    pub good: Id,
    /// The amount a batch uses, in thousandths of the good's SI unit or in items, at least 1.
    pub quantity: Number<Quantity>,
    /// The price of a day's use, for which an operator who lacks the good hires it from a
    /// household with some to spare. Absent, it is not hired, and an operator without it does
    /// not work the recipe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hire: Option<UnitPrice>,
}

/// The labour of a batch at one occupation, or of the labour groups any of which can do it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Labour {
    /// The occupation (M30), at an establishment or a site.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occupation: Option<Id>,
    /// The labour groups (M32), any of which can do the work, in a household or a rural unit,
    /// each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Id>,
    /// The minutes of work, at least 1.
    pub minutes: Number<u32>,
}

/// A limit, under a switch, on the quantity of an input that one venue may use in a year in some
/// recipes together. Where several cuts in force limit the same good at a venue, the venue keeps
/// within each of them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Cut {
    /// The cut's identifier.
    pub id: Id,
    /// The switch values under which the cut is in force.
    pub when: SwitchCondition,
    /// The recipes it limits, at least one, each given once.
    pub recipes: Vec<Id>,
    /// The input it limits, an input of every one of the recipes.
    pub good: Id,
    /// The most of the good that one venue may use in all of the recipes together in a year, in
    /// thousandths of its SI unit or in items, from 0.
    pub quantity: Switched<Number<Quantity>>,
}

impl Declared for Cut {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The field form of a recipe: seed and labour for a hectare of a land kind, and the product of
/// a mean year, which arrives at the harvest. The year's harvest is the mean times the harvest
/// factor (M15) and the factors for the land's grade, the water and inputs the crop received,
/// the labour done in each task's dates and the land's condition (M14).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Crop {
    /// The crop's identifier.
    pub id: Id,
    /// The switch values under which the crop may be grown; absent, it always may.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The kind of land it is grown on (M14), a course of which grows it.
    pub land_kind: Id,
    /// Its crop group (M15), whose harvest factor it takes.
    pub group: Id,
    /// The seed sown on a hectare. Absent, nothing is sown, as for a crop grown from its roots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<Amount>,
    /// The product of a hectare in a mean year, gross of seed, in the form it is stored in, with
    /// its by-products, each good given once.
    pub outputs: Vec<Amount>,
    /// The multipliers on the outputs for the grades of land (M14) that the city document gives
    /// each rural unit or parcel, each grade given once; a grade not given has a multiplier of
    /// 1000.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grades: Vec<GradeFactor>,
    /// The days on which it is sown: a single day or a range. A tree crop is not sown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sowing: Option<DateExpr>,
    /// The days of its harvest: a single day or a range, whose first and last days are the
    /// crop's harvest anchors.
    pub harvest: DateExpr,
    /// The tasks that work a hectare, each with its dates.
    pub tasks: Declarations<Task>,
    /// On irrigated land, the water a hectare needs and the yield lost without it (M56).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub water: Option<Water>,
    /// The inputs that raise the yield, such as manure and bought fertiliser, each good given
    /// once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<Response>,
    /// For a tree crop, the years from planting to its first harvest, at least 1. Absent, the
    /// crop is sown each year.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub years_to_bearing: Option<Number<u32>>,
    /// Whether it can be a second crop, sown on land after another crop's harvest in the same
    /// year (M14); false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub second_crop: bool,
}

impl Declared for Crop {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A multiplier on a crop's outputs for a grade of land.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GradeFactor {
    /// The grade (M14).
    pub grade: Id,
    /// The multiplier in thousandths, at least 1.
    pub factor: Number<u32>,
}

/// A task of a crop: the labour and capital that work a hectare within its dates.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Task {
    /// The task's identifier, unique within the crop.
    pub id: Id,
    /// The days within which it is done: a single day or a range.
    pub dates: DateExpr,
    /// The labour for a hectare, by labour group (M32), at least one entry.
    pub labour: Vec<GroupLabour>,
    /// The capital it uses, each good given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capital: Vec<FieldCapital>,
}

impl Declared for Task {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The labour of the labour groups any of which can do it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GroupLabour {
    /// The labour groups (M32), any of which can do the work, at least one, each given once.
    pub groups: Vec<Id>,
    /// The minutes of work, at least 1.
    pub minutes: Number<u32>,
}

/// Capital that a crop's task uses: so much of a good to so many hectares, as a plough team.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FieldCapital {
    /// The good (M9), which can serve as capital.
    pub good: Id,
    /// The amount, in thousandths of the good's SI unit or in items, at least 1.
    pub quantity: Number<Quantity>,
    /// The hectares that amount works in the task's dates, at least 1.
    pub hectares: Number<u32>,
    /// The price of a day's use, for which an occupier who lacks the good hires it from a
    /// household with some to spare. Absent, it is not hired, and an occupier without it does
    /// not do the task.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hire: Option<UnitPrice>,
}

/// The water a crop on irrigated land needs, and the yield it loses without it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Water {
    /// The water a hectare needs each day, by season, at least one.
    pub seasons: Vec<WaterSeason>,
    /// The share of the yield lost if none of the water is received, in thousandths, from 1 to
    /// 1000. A crop that receives part of its water loses that part of the share.
    pub loss: Number<u32>,
}

/// The water a crop needs on the days of a season.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WaterSeason {
    /// The mark (M1) whose days are the season, given once among the crop's.
    pub mark: Id,
    /// The water a hectare needs each day, in litres, at least 1.
    pub per_day: Number<u32>,
}

/// An input whose effect on a crop's yield is given by level.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Response {
    /// The good (M9).
    pub good: Id,
    /// The levels, at least one, in ascending order of quantity.
    pub levels: Vec<Level>,
}

/// A level of an input: the quantity given a hectare and the multiplier on the yield it brings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Level {
    /// The quantity for a hectare, in thousandths of the good's SI unit or in items, at least 1.
    pub quantity: Number<Quantity>,
    /// The multiplier on the yield, in thousandths, at least 1.
    pub factor: Number<u32>,
}

/// The herd form of a recipe: livestock kept on grazed land, as capital that yields each year.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Herd {
    /// The herd's identifier.
    pub id: Id,
    /// The switch values under which the herd may be kept; absent, it always may.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The kind of land it is kept on (M14), which has a course of grazing.
    pub land_kind: Id,
    /// The livestock (M9) it is made of.
    pub livestock: Id,
    /// The head that the land carries.
    pub stocking: Stocking,
    /// The yearly output of `per` head, such as wool, young and milk, each good given once.
    pub outputs: Vec<Amount>,
    /// The yearly labour of `per` head, by labour group (M32).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labour: Vec<GroupLabour>,
    /// The number of head whose output and labour are given, at least 1; one if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per: Option<Number<u32>>,
    /// The mark (M1) whose days are the season of grazing, outside which each head eats its
    /// livestock's fodder. Absent, the herd grazes all year.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grazing: Option<Id>,
}

impl Declared for Herd {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The head of livestock that so many hectares carry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Stocking {
    /// The head, at least 1.
    pub head: Number<u32>,
    /// The hectares, at least 1.
    pub hectares: Number<u32>,
}

/// The rule that draws each year's harvest factor (M15): for each weather region, rural unit
/// and crop group, a multiplier on the mean yield.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HarvestVariation {
    /// The weather regions, at least one. Which region each rural unit and district belongs to
    /// is a fact of the city document.
    pub regions: Declarations<Region>,
    /// The crop groups, at least one.
    pub groups: Declarations<CropGroup>,
    /// The correlation of two rural units of one region by the distance between them, in bands
    /// of ascending distance. Absent, the units of a region share one factor.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub distance: Vec<DistanceBand>,
    /// The least correlation, in thousandths, of two rural units watered by one source (M56);
    /// absent, a shared source adds nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_source: Option<Number<u32>>,
    /// The correlations between pairs of regions; a pair not given is uncorrelated.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub between_regions: Vec<RegionCorrelation>,
    /// The correlations between pairs of crop groups in one place; a pair not given is
    /// uncorrelated.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub between_groups: Vec<GroupCorrelation>,
    /// The weather events, such as frost, drought and insects.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub events: Declarations<WeatherEvent>,
    /// The yearly factors on the capacity of water sources (M56).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceFactor>,
    /// The days before a crop's harvest begins on which its year's factor becomes known, at most
    /// 365; 0 if absent, when it is known as the harvest begins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub known: Option<Number<u32>>,
}

/// A weather region: an area whose harvests vary together.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Region {
    /// The region's identifier.
    pub id: Id,
}

impl Declared for Region {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A crop group: crops whose harvest factor is one draw.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CropGroup {
    /// The group's identifier.
    pub id: Id,
    /// The coefficient of variation of the factor, in thousandths, at most 1000.
    pub variation: Number<u32>,
    /// The least factor, in thousandths of the mean, below 1000.
    pub floor: Number<u32>,
    /// The correlation of one year's factor with the year before's, in thousandths, below 1000;
    /// 0 if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub persistence: Option<Number<u32>>,
}

impl Declared for CropGroup {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The correlation of two rural units of one region no farther apart than a distance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DistanceBand {
    /// The distance in kilometres, at least 1.
    pub km: Number<u32>,
    /// The correlation in thousandths, at most 1000.
    pub correlation: Number<u32>,
}

/// The correlation between two weather regions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RegionCorrelation {
    /// The two regions.
    pub regions: [Id; 2],
    /// The correlation in thousandths, at most 1000.
    pub correlation: Number<u32>,
}

/// The correlation between two crop groups in one place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GroupCorrelation {
    /// The two groups.
    pub groups: [Id; 2],
    /// The correlation in thousandths, at most 1000.
    pub correlation: Number<u32>,
}

/// A weather event, such as frost, drought or insects, that strikes standing crops in a season.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WeatherEvent {
    /// The event's identifier, by which a disease (M61) may read that it marked a harvest.
    pub id: Id,
    /// The chance in a year that it strikes a region, in thousandths, from 1 to 1000.
    pub chance: Number<u32>,
    /// The mark (M1) whose days are the season in which it strikes.
    pub season: Id,
    /// The regions it strikes, each given once; absent, every region.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub regions: Vec<Id>,
    /// The kinds of land (M14) it strikes, each given once; absent, every kind.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub land_kinds: Vec<Id>,
    /// The crop groups it strikes, each given once; absent, every group.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Id>,
    /// The share of the harvest lost, in thousandths, at most 1000. At 0 it only marks the
    /// harvest, as a wet harvest does for a disease to read.
    pub loss: Number<u32>,
}

impl Declared for WeatherEvent {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The yearly factor on a water source's capacity, drawn as a crop group's harvest factor is
/// and correlated with the harvest of the region that feeds the source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SourceFactor {
    /// The water source (M56), given once.
    pub source: Id,
    /// The coefficient of variation of the factor, in thousandths, at most 1000.
    pub variation: Number<u32>,
    /// The least factor, in thousandths of the mean, below 1000.
    pub floor: Number<u32>,
    /// The correlation of one year's factor with the year before's, in thousandths, below 1000;
    /// 0 if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub persistence: Option<Number<u32>>,
    /// The region whose weather feeds the source.
    pub region: Id,
    /// The correlation of the factor with the region's harvest, in thousandths, at most 1000.
    pub correlation: Number<u32>,
}

impl ProductionSection {
    /// The declared recipe `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No recipe is declared with the identifier `id`.
    pub fn recipe(&self, id: &Id, field: &str) -> Result<&Recipe, FieldError> {
        self.recipes
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no recipe `{id}`")))
    }

    /// The declared crop `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No crop is declared with the identifier `id`.
    pub fn crop(&self, id: &Id, field: &str) -> Result<&Crop, FieldError> {
        self.crops
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no crop `{id}`")))
    }

    /// Checks the section against the goods it names, the calendar, whose marks are seasons and
    /// dates, and the ruleset's switches.
    ///
    /// # Errors
    ///
    /// The first field found, in the order recipes, cuts, crops, herds, harvest variation, land
    /// use, common rights, that breaks a rule, with its path from the top of the file.
    pub fn validate(
        &self,
        goods: &GoodsSection,
        calendar: &Calendar,
        switches: &Switches,
    ) -> Result<(), FieldError> {
        for recipe in &self.recipes {
            check_recipe(recipe, goods, calendar, switches)
                .map_err(|error| error.within(&format!("recipes[{}]", recipe.id)))?;
        }
        for cut in &self.cuts {
            self.check_cut(cut, switches)
                .map_err(|error| error.within(&format!("cuts[{}]", cut.id)))?;
        }
        for crop in &self.crops {
            self.check_crop(crop, goods, calendar, switches)
                .map_err(|error| error.within(&format!("crops[{}]", crop.id)))?;
        }
        for herd in &self.herds {
            self.check_herd(herd, goods, calendar, switches)
                .map_err(|error| error.within(&format!("herds[{}]", herd.id)))?;
        }
        if let Some(variation) = &self.harvest_variation {
            variation
                .check(self, calendar)
                .map_err(|error| error.within("harvest_variation"))?;
        }
        self.check_land(goods, calendar, switches)
    }

    /// Refuses a crop whose harvest is dated, through marks of the calendar or the harvests of
    /// other crops, by its own harvest. The section and the calendar have each been checked,
    /// and the crops that the calendar's marks name resolved.
    ///
    /// # Errors
    ///
    /// If harvests refer to one another in a loop, the first crop in it, in the order the ruleset
    /// gives them. If there are several loops, it is a crop of one of them, always the same one for
    /// the same ruleset.
    pub fn check_harvest_loops(&self, calendar: &Calendar) -> Result<(), FieldError> {
        // The crops and then the marks. A loop has a crop in it, since marks alone are in none, so
        // the first of its items is a crop.
        let crops = self.crops.iter().map(|crop| &crop.id).zip(0..);
        let crops: BTreeMap<&Id, usize> = crops.collect();
        let marks = calendar.marks.iter().map(|mark| &mark.id);
        let marks: BTreeMap<&Id, usize> = marks.zip(crops.len()..).collect();
        let harvests = self.crops.iter().map(|crop| &crop.harvest);
        let dates = harvests.chain(calendar.marks.iter().map(|mark| &mark.date));
        let references = dates.map(|date| {
            let references = date.references().into_iter();
            let positions = references.filter_map(|(_, reference)| match reference {
                DateRef::Mark(mark) => marks.get(mark).copied(),
                DateRef::Crop(crop) => crops.get(crop).copied(),
            });
            positions.collect()
        });
        let references: Vec<Vec<usize>> = references.collect();
        let Err(found) = longest_chains(&references) else {
            return Ok(());
        };
        let crop = self.crops.iter().nth(found[0]);
        let crop = crop.expect("marks do not refer to one another in a loop");
        Err(FieldError::new(
            format!("crops[{}].harvest", crop.id),
            "the crop's harvest is dated by its own harvest",
        ))
    }

    /// Checks a crop in the order of its fields.
    fn check_crop(
        &self,
        crop: &Crop,
        goods: &GoodsSection,
        calendar: &Calendar,
        switches: &Switches,
    ) -> Result<(), FieldError> {
        check_when(crop.when.as_ref(), switches)?;
        let kind = self.land_kind(&crop.land_kind, "land_kind")?;
        if !kind.grows(&crop.id) {
            return Err(FieldError::new(
                "land_kind",
                format!("no course of `{}` grows the crop", kind.id),
            ));
        }
        if self
            .harvest_variation
            .as_ref()
            .and_then(|variation| variation.groups.get(crop.group.as_str()))
            .is_none()
        {
            return Err(FieldError::new(
                "group",
                format!("there is no crop group `{}`", crop.group),
            ));
        }
        let tree = crop.years_to_bearing.is_some();
        if let Some(seed) = &crop.seed {
            if tree {
                return Err(FieldError::new(
                    "seed",
                    "a tree crop is not sown, so it has no seed",
                ));
            }
            check_seed(seed, goods).map_err(|error| error.within("seed"))?;
        }
        if crop.outputs.is_empty() {
            return Err(FieldError::new("outputs", "the crop yields nothing"));
        }
        check_amounts(&crop.outputs, goods, "an output")
            .and_then(|()| check_stocked(&crop.outputs, goods))
            .map_err(|error| error.within("outputs"))?;
        for (at, grade) in crop.grades.iter().enumerate() {
            let field = format!("grades[{at}]");
            self.check_grade(&grade.grade, &format!("{field}.grade"))?;
            if crop.grades[..at]
                .iter()
                .any(|other| other.grade == grade.grade)
            {
                return Err(FieldError::new(
                    format!("{field}.grade"),
                    format!("`{}` is given twice", grade.grade),
                ));
            }
            at_least_one(&grade.factor, "a grade's multiplier")
                .map_err(|error| error.within(&format!("{field}.factor")))?;
        }
        match (&crop.sowing, tree) {
            (Some(_), true) => {
                return Err(FieldError::new(
                    "sowing",
                    "a tree crop is not sown, so it has no sowing",
                ));
            }
            (None, false) => {
                return Err(FieldError::new(
                    "sowing",
                    "a crop that is not a tree crop is sown each year, so it has a sowing",
                ));
            }
            (Some(sowing), false) => self
                .check_dates(sowing, calendar)
                .map_err(|error| error.within("sowing"))?,
            (None, true) => {}
        }
        self.check_dates(&crop.harvest, calendar)
            .map_err(|error| error.within("harvest"))?;
        if crop.tasks.is_empty() {
            return Err(FieldError::new(
                "tasks",
                "the crop has no task, so it would yield without labour",
            ));
        }
        for task in &crop.tasks {
            self.check_task(task, goods, calendar)
                .map_err(|error| error.within(&format!("tasks[{}]", task.id)))?;
        }
        if let Some(water) = &crop.water {
            check_water(water, calendar).map_err(|error| error.within("water"))?;
        }
        for (at, input) in crop.inputs.iter().enumerate() {
            check_response(input, &crop.inputs[..at], goods)
                .map_err(|error| error.within(&format!("inputs[{at}]")))?;
        }
        if let Some(years) = &crop.years_to_bearing {
            at_least_one(years, "the years to bearing")
                .map_err(|error| error.within("years_to_bearing"))?;
            self.check_planted(&crop.land_kind, years.get())?;
            if crop.second_crop {
                return Err(FieldError::new(
                    "second_crop",
                    "a tree crop stands all year, so it cannot be a second crop",
                ));
            }
        }
        Ok(())
    }

    /// Checks the dates of a crop or of a task: a span of days whose harvest anchors name crops
    /// of the section.
    /// A mark that holds only under some values of a switch or in some kinds of settlement is
    /// refused, directly or through the marks it names, since the crop would have no dates
    /// where it does not hold. A mark that names another crop's harvest is not followed into it:
    /// that crop's own dates are checked in the same way.
    fn check_dates(&self, expr: &DateExpr, calendar: &Calendar) -> Result<(), FieldError> {
        calendar.check_span(expr)?;
        for (field, reference) in expr.references() {
            match reference {
                DateRef::Crop(crop) => {
                    self.crop(crop, &field)?;
                }
                DateRef::Mark(mark) => check_mark_everywhere(mark, calendar)
                    .map_err(|message| FieldError::new(field, message))?,
            }
        }
        Ok(())
    }

    /// Checks a task of a crop in the order of its fields.
    fn check_task(
        &self,
        task: &Task,
        goods: &GoodsSection,
        calendar: &Calendar,
    ) -> Result<(), FieldError> {
        self.check_dates(&task.dates, calendar)
            .map_err(|error| error.within("dates"))?;
        if task.labour.is_empty() {
            return Err(FieldError::new("labour", "the task has no labour"));
        }
        check_group_labour(&task.labour).map_err(|error| error.within("labour"))?;
        for (at, capital) in task.capital.iter().enumerate() {
            check_field_capital(capital, &task.capital[..at], goods)
                .map_err(|error| error.within(&format!("capital[{at}]")))?;
        }
        Ok(())
    }

    fn check_cut(&self, cut: &Cut, switches: &Switches) -> Result<(), FieldError> {
        cut.when
            .check(switches)
            .map_err(|error| error.within("when"))?;
        if cut.recipes.is_empty() {
            return Err(FieldError::new("recipes", "the cut limits no recipe"));
        }
        check_unique(&cut.recipes, "recipes")?;
        for (at, recipe) in cut.recipes.iter().enumerate() {
            let recipe = self.recipe(recipe, &format!("recipes[{at}]"))?;
            if !recipe.inputs.iter().any(|input| input.good == cut.good) {
                return Err(FieldError::new(
                    "good",
                    format!(
                        "`{}` is not an input of the recipe `{}`",
                        cut.good, recipe.id
                    ),
                ));
            }
        }
        cut.quantity
            .check(switches, |quantity| {
                let value = quantity.get().0;
                if value < 0 {
                    return Err(FieldError::new(
                        "",
                        format!("a quantity is at least 0, not {value}"),
                    ));
                }
                Ok(())
            })
            .map_err(|error| error.within("quantity"))
    }
}

/// Checks a recipe in the order of its fields.
fn check_recipe(
    recipe: &Recipe,
    goods: &GoodsSection,
    calendar: &Calendar,
    switches: &Switches,
) -> Result<(), FieldError> {
    check_when(recipe.when.as_ref(), switches)?;
    if let Venue::Site { capacity, .. } = &recipe.venue {
        at_least_one(capacity, "a site's capacity")
            .map_err(|error| error.within("venue.capacity"))?;
    }
    if recipe.per_head {
        if recipe.venue != (Venue::Household {}) {
            return Err(FieldError::new(
                "per_head",
                "only a household works a recipe for each member each day",
            ));
        }
        if recipe.custom {
            return Err(FieldError::new(
                "custom",
                "a recipe for each member of a household is not worked on a customer's goods",
            ));
        }
        for (field, given) in [
            ("inputs", !recipe.inputs.is_empty()),
            ("capital", !recipe.capital.is_empty()),
            ("labour", !recipe.labour.is_empty()),
        ] {
            if given {
                return Err(FieldError::new(
                    field,
                    "a recipe for each member of a household needs no input, capital or labour",
                ));
            }
        }
        if recipe.outputs.is_empty() {
            return Err(FieldError::new(
                "outputs",
                "a recipe for each member of a household makes something",
            ));
        }
    }
    if recipe.custom {
        if !matches!(recipe.venue, Venue::Establishment { .. }) {
            return Err(FieldError::new(
                "custom",
                "only an establishment works a recipe on a customer's goods",
            ));
        }
        if recipe.inputs.is_empty() {
            return Err(FieldError::new(
                "inputs",
                "a recipe worked on a customer's goods has an input, which the customer brings",
            ));
        }
    }
    if matches!(recipe.venue, Venue::Site { .. }) && !recipe.inputs.is_empty() {
        return Err(FieldError::new(
            "inputs",
            "a site's output needs only labour, so its recipe consumes no input",
        ));
    }
    check_amounts(&recipe.inputs, goods, "an input").map_err(|error| error.within("inputs"))?;
    for (at, capital) in recipe.capital.iter().enumerate() {
        check_capital(capital, &recipe.capital[..at], goods)
            .map_err(|error| error.within(&format!("capital[{at}]")))?;
    }
    for (at, labour) in recipe.labour.iter().enumerate() {
        check_labour(labour, &recipe.labour[..at], &recipe.venue)
            .map_err(|error| error.within(&format!("labour[{at}]")))?;
    }
    if !recipe.per_head && recipe.inputs.is_empty() && recipe.labour.is_empty() {
        return Err(FieldError::new(
            "labour",
            "the recipe has neither input nor labour, so it would make its outputs from nothing",
        ));
    }
    check_amounts(&recipe.outputs, goods, "an output").map_err(|error| error.within("outputs"))?;
    if !matches!(recipe.venue, Venue::Establishment { .. })
        && let Some(at) = recipe.outputs.iter().position(|output| {
            goods
                .goods
                .get(output.good.as_str())
                .is_some_and(|good| good.is_flow())
        })
    {
        return Err(FieldError::new(
            format!("outputs[{at}].good"),
            format!(
                "`{}` is a flow good, whose capacity only an establishment provides",
                recipe.outputs[at].good
            ),
        ));
    }
    if let Some(season) = &recipe.season
        && calendar.marks.get(season.as_str()).is_none()
    {
        return Err(FieldError::new(
            "season",
            format!("there is no mark `{season}`"),
        ));
    }
    Ok(())
}

/// Checks the inputs or outputs of a recipe: each names a declared good, given once, in a
/// quantity of at least 1.
fn check_amounts(amounts: &[Amount], goods: &GoodsSection, what: &str) -> Result<(), FieldError> {
    for (at, amount) in amounts.iter().enumerate() {
        let field = format!("[{at}]");
        goods
            .good(&amount.good, "good")
            .map_err(|error| error.within(&field))?;
        if amounts[..at].iter().any(|other| other.good == amount.good) {
            return Err(FieldError::new(
                format!("{field}.good"),
                format!("`{}` is given twice", amount.good),
            ));
        }
        positive_quantity(&amount.quantity, what)
            .map_err(|error| error.within(&format!("{field}.quantity")))?;
    }
    Ok(())
}

/// Checks a good of a recipe's capital, after the `earlier` ones.
fn check_capital(
    capital: &Capital,
    earlier: &[Capital],
    goods: &GoodsSection,
) -> Result<(), FieldError> {
    let good = goods.good(&capital.good, "good")?;
    if !good.capital {
        return Err(FieldError::new(
            "good",
            format!("`{}` cannot serve as capital", good.id),
        ));
    }
    if earlier.iter().any(|other| other.good == capital.good) {
        return Err(FieldError::new(
            "good",
            format!("`{}` is given twice", capital.good),
        ));
    }
    positive_quantity(&capital.quantity, "the capital a batch uses")
        .map_err(|error| error.within("quantity"))?;
    if let Some(hire) = &capital.hire {
        hire.check().map_err(|error| error.within("hire"))?;
    }
    Ok(())
}

/// Checks an entry of a recipe's labour at the venue `venue`, after the `earlier` ones.
fn check_labour(labour: &Labour, earlier: &[Labour], venue: &Venue) -> Result<(), FieldError> {
    match (
        &labour.occupation,
        labour.groups.is_empty(),
        venue.works_by_group(),
    ) {
        (Some(_), false, _) | (None, true, _) => {
            return Err(FieldError::new(
                "",
                "labour is stated for an occupation or for labour groups, exactly one of the two",
            ));
        }
        (Some(_), true, true) => {
            return Err(FieldError::new(
                "occupation",
                "a household or a rural unit works by labour group, not by occupation",
            ));
        }
        (None, false, false) => {
            return Err(FieldError::new(
                "groups",
                "an establishment or a site works by occupation, not by labour group",
            ));
        }
        (Some(occupation), true, false) => {
            let mut others = earlier.iter().filter_map(|other| other.occupation.as_ref());
            if others.any(|other| other == occupation) {
                return Err(FieldError::new(
                    "occupation",
                    format!("`{occupation}` is given twice"),
                ));
            }
        }
        (None, false, true) => {
            check_groups(
                &labour.groups,
                earlier.iter().map(|other| &other.groups[..]),
            )?;
        }
    }
    at_least_one(&labour.minutes, "the minutes of a batch's labour")
        .map_err(|error| error.within("minutes"))
}

/// Checks a crop's seed: a declared good that is not a flow good, in a quantity of at least 1.
fn check_seed(seed: &Amount, goods: &GoodsSection) -> Result<(), FieldError> {
    let good = goods.good(&seed.good, "good")?;
    if good.is_flow() {
        return Err(FieldError::new(
            "good",
            format!(
                "`{}` is a flow good, which is never stocked, so land neither yields it nor \
                 takes it",
                good.id
            ),
        ));
    }
    positive_quantity(&seed.quantity, "the seed for a hectare")
        .map_err(|error| error.within("quantity"))
}

/// Refuses, with the reason, a mark of a crop's dates that holds only under some values of a
/// switch or in some kinds of settlement, or that is dated, through other marks, by one that
/// does. The calendar's marks do not refer to one another in a loop.
fn check_mark_everywhere(mark: &Id, calendar: &Calendar) -> Result<(), String> {
    let mut stack = vec![mark];
    let mut seen = BTreeSet::new();
    while let Some(next) = stack.pop() {
        if !seen.insert(next) {
            continue;
        }
        let Some(found) = calendar.marks.get(next.as_str()) else {
            continue;
        };
        let reason = if found.when.is_some() {
            Some("holds only under some values of a switch")
        } else if !found.settlement_kinds.is_empty() {
            Some("applies only to some kinds of settlement")
        } else {
            None
        };
        if let Some(reason) = reason {
            let through = if next == mark {
                String::new()
            } else {
                format!(" is dated by `{next}`, which")
            };
            return Err(format!(
                "`{mark}`{through} {reason}, so the crop would have no dates where it does not \
                 hold; a crop that differs by switch is declared once for each value, each with \
                 a condition"
            ));
        }
        stack.extend(found.date.references().into_iter().filter_map(
            |(_, reference)| match reference {
                DateRef::Mark(mark) => Some(mark),
                DateRef::Crop(_) => None,
            },
        ));
    }
    Ok(())
}

/// Refuses a flow good among amounts that land yields or that are sown on it, since a flow good
/// is never stocked and its capacity only an establishment provides.
fn check_stocked(amounts: &[Amount], goods: &GoodsSection) -> Result<(), FieldError> {
    for (at, amount) in amounts.iter().enumerate() {
        if goods
            .goods
            .get(amount.good.as_str())
            .is_some_and(|good| good.is_flow())
        {
            return Err(FieldError::new(
                format!("[{at}].good"),
                format!(
                    "`{}` is a flow good, which is never stocked, so land neither yields it nor \
                     takes it",
                    amount.good
                ),
            ));
        }
    }
    Ok(())
}

/// Checks the labour groups of an entry of labour against themselves and those of the `earlier`
/// entries: at least one, each given once, and not the same groups, in any order, as an earlier
/// entry's.
fn check_groups<'a>(
    groups: &[Id],
    mut earlier: impl Iterator<Item = &'a [Id]>,
) -> Result<(), FieldError> {
    if groups.is_empty() {
        return Err(FieldError::new("groups", "no labour group does the work"));
    }
    for (at, group) in groups.iter().enumerate() {
        if groups[..at].contains(group) {
            return Err(FieldError::new(
                format!("groups[{at}]"),
                format!("`{group}` is given twice"),
            ));
        }
    }
    if earlier.any(|other| {
        other.len() == groups.len() && groups.iter().all(|group| other.contains(group))
    }) {
        return Err(FieldError::new(
            "groups",
            "an earlier entry is for the same labour groups",
        ));
    }
    Ok(())
}

/// Checks labour stated by labour group: the groups of each entry, and at least 1 minute.
fn check_group_labour(labour: &[GroupLabour]) -> Result<(), FieldError> {
    for (at, entry) in labour.iter().enumerate() {
        let field = format!("[{at}]");
        check_groups(
            &entry.groups,
            labour[..at].iter().map(|other| &other.groups[..]),
        )
        .map_err(|error| error.within(&field))?;
        at_least_one(&entry.minutes, "the minutes of labour")
            .map_err(|error| error.within(&format!("{field}.minutes")))?;
    }
    Ok(())
}

/// Checks a good of a task's capital, after the `earlier` ones.
fn check_field_capital(
    capital: &FieldCapital,
    earlier: &[FieldCapital],
    goods: &GoodsSection,
) -> Result<(), FieldError> {
    let good = goods.good(&capital.good, "good")?;
    if !good.capital {
        return Err(FieldError::new(
            "good",
            format!("`{}` cannot serve as capital", good.id),
        ));
    }
    if earlier.iter().any(|other| other.good == capital.good) {
        return Err(FieldError::new(
            "good",
            format!("`{}` is given twice", capital.good),
        ));
    }
    positive_quantity(&capital.quantity, "the capital a task uses")
        .map_err(|error| error.within("quantity"))?;
    at_least_one(&capital.hectares, "the hectares the capital works")
        .map_err(|error| error.within("hectares"))?;
    if let Some(hire) = &capital.hire {
        hire.check().map_err(|error| error.within("hire"))?;
    }
    Ok(())
}

/// Checks the water a crop needs.
fn check_water(water: &Water, calendar: &Calendar) -> Result<(), FieldError> {
    if water.seasons.is_empty() {
        return Err(FieldError::new(
            "seasons",
            "the crop needs water in no season",
        ));
    }
    for (at, season) in water.seasons.iter().enumerate() {
        let field = format!("seasons[{at}]");
        if calendar.marks.get(season.mark.as_str()).is_none() {
            return Err(FieldError::new(
                format!("{field}.mark"),
                format!("there is no mark `{}`", season.mark),
            ));
        }
        if water.seasons[..at]
            .iter()
            .any(|other| other.mark == season.mark)
        {
            return Err(FieldError::new(
                format!("{field}.mark"),
                format!("`{}` is given twice", season.mark),
            ));
        }
        at_least_one(&season.per_day, "the water a hectare needs each day")
            .map_err(|error| error.within(&format!("{field}.per_day")))?;
    }
    at_least_one(&water.loss, "the share lost without water")
        .and_then(|()| at_most(&water.loss, 1000, "a share in thousandths"))
        .map_err(|error| error.within("loss"))
}

/// Checks an input with a response, after the `earlier` ones.
fn check_response(
    input: &Response,
    earlier: &[Response],
    goods: &GoodsSection,
) -> Result<(), FieldError> {
    let good = goods.good(&input.good, "good")?;
    if good.is_flow() {
        return Err(FieldError::new(
            "good",
            format!(
                "`{}` is a flow good, which is never stocked, so it cannot be put on land",
                good.id
            ),
        ));
    }
    if earlier.iter().any(|other| other.good == input.good) {
        return Err(FieldError::new(
            "good",
            format!("`{}` is given twice", input.good),
        ));
    }
    if input.levels.is_empty() {
        return Err(FieldError::new("levels", "the input has no level"));
    }
    for (at, level) in input.levels.iter().enumerate() {
        let field = format!("levels[{at}]");
        positive_quantity(&level.quantity, "an input's quantity for a hectare")
            .map_err(|error| error.within(&format!("{field}.quantity")))?;
        if let Some(before) = at.checked_sub(1).map(|before| &input.levels[before])
            && level.quantity.get() <= before.quantity.get()
        {
            return Err(FieldError::new(
                format!("{field}.quantity"),
                format!(
                    "{} does not come after {}: the levels must ascend",
                    level.quantity.get().0,
                    before.quantity.get().0
                ),
            ));
        }
        at_least_one(&level.factor, "a level's multiplier")
            .map_err(|error| error.within(&format!("{field}.factor")))?;
    }
    Ok(())
}

impl ProductionSection {
    /// Checks a herd in the order of its fields.
    fn check_herd(
        &self,
        herd: &Herd,
        goods: &GoodsSection,
        calendar: &Calendar,
        switches: &Switches,
    ) -> Result<(), FieldError> {
        check_when(herd.when.as_ref(), switches)?;
        let kind = self.land_kind(&herd.land_kind, "land_kind")?;
        if !kind.is_grazed() {
            return Err(FieldError::new(
                "land_kind",
                format!(
                    "`{}` has no course of grazing, so no herd is kept on it",
                    kind.id
                ),
            ));
        }
        let livestock = goods.good(&herd.livestock, "livestock")?;
        if livestock.livestock.is_none() {
            return Err(FieldError::new(
                "livestock",
                format!("`{}` is not livestock", livestock.id),
            ));
        }
        at_least_one(&herd.stocking.head, "the head of a stocking")
            .map_err(|error| error.within("stocking.head"))?;
        at_least_one(&herd.stocking.hectares, "the hectares of a stocking")
            .map_err(|error| error.within("stocking.hectares"))?;
        if herd.outputs.is_empty() {
            return Err(FieldError::new("outputs", "the herd yields nothing"));
        }
        check_amounts(&herd.outputs, goods, "an output")
            .and_then(|()| check_stocked(&herd.outputs, goods))
            .map_err(|error| error.within("outputs"))?;
        check_group_labour(&herd.labour).map_err(|error| error.within("labour"))?;
        if let Some(per) = &herd.per {
            at_least_one(per, "the head whose output is given")
                .map_err(|error| error.within("per"))?;
        }
        if let Some(grazing) = &herd.grazing
            && calendar.marks.get(grazing.as_str()).is_none()
        {
            return Err(FieldError::new(
                "grazing",
                format!("there is no mark `{grazing}`"),
            ));
        }
        Ok(())
    }
}

impl HarvestVariation {
    /// Checks the rule in the order of its fields.
    fn check(&self, section: &ProductionSection, calendar: &Calendar) -> Result<(), FieldError> {
        if self.regions.is_empty() {
            return Err(FieldError::new("regions", "there is no weather region"));
        }
        if self.groups.is_empty() {
            return Err(FieldError::new("groups", "there is no crop group"));
        }
        for group in &self.groups {
            check_draw(&group.variation, &group.floor, group.persistence.as_ref())
                .map_err(|error| error.within(&format!("groups[{}]", group.id)))?;
        }
        for (at, band) in self.distance.iter().enumerate() {
            let field = format!("distance[{at}]");
            at_least_one(&band.km, "a distance")
                .map_err(|error| error.within(&format!("{field}.km")))?;
            if let Some(before) = at.checked_sub(1).map(|before| &self.distance[before])
                && band.km.get() <= before.km.get()
            {
                return Err(FieldError::new(
                    format!("{field}.km"),
                    format!(
                        "{} does not come after {}: the distances must ascend",
                        band.km.get(),
                        before.km.get()
                    ),
                ));
            }
            check_correlation(&band.correlation)
                .map_err(|error| error.within(&format!("{field}.correlation")))?;
        }
        if let Some(shared) = &self.shared_source {
            check_correlation(shared).map_err(|error| error.within("shared_source"))?;
        }
        for (at, pair) in self.between_regions.iter().enumerate() {
            check_pair(
                &pair.regions,
                &pair.correlation,
                self.between_regions[..at]
                    .iter()
                    .map(|other| &other.regions),
                |id| self.regions.get(id.as_str()).is_some(),
                ("regions", "weather region"),
            )
            .map_err(|error| error.within(&format!("between_regions[{at}]")))?;
        }
        for (at, pair) in self.between_groups.iter().enumerate() {
            check_pair(
                &pair.groups,
                &pair.correlation,
                self.between_groups[..at].iter().map(|other| &other.groups),
                |id| self.groups.get(id.as_str()).is_some(),
                ("groups", "crop group"),
            )
            .map_err(|error| error.within(&format!("between_groups[{at}]")))?;
        }
        for event in &self.events {
            self.check_event(event, section, calendar)
                .map_err(|error| error.within(&format!("events[{}]", event.id)))?;
        }
        for (at, source) in self.sources.iter().enumerate() {
            let field = format!("sources[{at}]");
            if self.sources[..at]
                .iter()
                .any(|other| other.source == source.source)
            {
                return Err(FieldError::new(
                    format!("{field}.source"),
                    format!("`{}` is given twice", source.source),
                ));
            }
            check_draw(
                &source.variation,
                &source.floor,
                source.persistence.as_ref(),
            )
            .map_err(|error| error.within(&field))?;
            if self.regions.get(source.region.as_str()).is_none() {
                return Err(FieldError::new(
                    format!("{field}.region"),
                    format!("there is no weather region `{}`", source.region),
                ));
            }
            check_correlation(&source.correlation)
                .map_err(|error| error.within(&format!("{field}.correlation")))?;
        }
        if let Some(known) = &self.known {
            at_most(known, 365, "the days before a harvest")
                .map_err(|error| error.within("known"))?;
        }
        Ok(())
    }

    /// Checks a weather event in the order of its fields.
    fn check_event(
        &self,
        event: &WeatherEvent,
        section: &ProductionSection,
        calendar: &Calendar,
    ) -> Result<(), FieldError> {
        at_least_one(&event.chance, "the chance of an event")
            .and_then(|()| at_most(&event.chance, 1000, "a chance in thousandths"))
            .map_err(|error| error.within("chance"))?;
        if calendar.marks.get(event.season.as_str()).is_none() {
            return Err(FieldError::new(
                "season",
                format!("there is no mark `{}`", event.season),
            ));
        }
        check_unique(&event.regions, "regions")?;
        for (at, region) in event.regions.iter().enumerate() {
            if self.regions.get(region.as_str()).is_none() {
                return Err(FieldError::new(
                    format!("regions[{at}]"),
                    format!("there is no weather region `{region}`"),
                ));
            }
        }
        check_unique(&event.land_kinds, "land_kinds")?;
        for (at, land_kind) in event.land_kinds.iter().enumerate() {
            section.land_kind(land_kind, &format!("land_kinds[{at}]"))?;
        }
        check_unique(&event.groups, "groups")?;
        for (at, group) in event.groups.iter().enumerate() {
            if self.groups.get(group.as_str()).is_none() {
                return Err(FieldError::new(
                    format!("groups[{at}]"),
                    format!("there is no crop group `{group}`"),
                ));
            }
        }
        at_most(&event.loss, 1000, "a share in thousandths").map_err(|error| error.within("loss"))
    }
}

/// Checks the parameters of a yearly draw: its coefficient of variation, floor and persistence.
fn check_draw(
    variation: &Number<u32>,
    floor: &Number<u32>,
    persistence: Option<&Number<u32>>,
) -> Result<(), FieldError> {
    at_most(variation, 1000, "a coefficient of variation in thousandths")
        .map_err(|error| error.within("variation"))?;
    at_most(floor, 999, "a floor below the mean").map_err(|error| error.within("floor"))?;
    if let Some(persistence) = persistence {
        at_most(persistence, 999, "a correlation from year to year")
            .map_err(|error| error.within("persistence"))?;
    }
    Ok(())
}

/// Checks a correlation in thousandths, at most 1000.
fn check_correlation(correlation: &Number<u32>) -> Result<(), FieldError> {
    at_most(correlation, 1000, "a correlation in thousandths")
}

/// Checks a correlation between a pair, in the field `field`, of `what`s: two different ones,
/// each declared, as `declared` says, and not a pair given `earlier`, in either order.
fn check_pair<'a>(
    pair: &[Id; 2],
    correlation: &Number<u32>,
    mut earlier: impl Iterator<Item = &'a [Id; 2]>,
    declared: impl Fn(&Id) -> bool,
    (field, what): (&str, &str),
) -> Result<(), FieldError> {
    for (at, id) in pair.iter().enumerate() {
        if !declared(id) {
            return Err(FieldError::new(
                format!("{field}[{at}]"),
                format!("there is no {what} `{id}`"),
            ));
        }
    }
    if pair[0] == pair[1] {
        return Err(FieldError::new(
            format!("{field}[1]"),
            format!(
                "`{}` is given twice: a correlation is between two of them",
                pair[1]
            ),
        ));
    }
    if earlier.any(|other| {
        (other[0] == pair[0] && other[1] == pair[1]) || (other[0] == pair[1] && other[1] == pair[0])
    }) {
        return Err(FieldError::new(
            field,
            format!("the pair `{}` and `{}` is given twice", pair[0], pair[1]),
        ));
    }
    check_correlation(correlation).map_err(|error| error.within("correlation"))
}

#[cfg(test)]
mod tests;
