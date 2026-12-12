//! Production (mechanism M13): the recipes that turn inputs into outputs in one step of work,
//! and the cuts that limit, under a switch, how much of an input one venue may use in a year.
//! `docs/specs/ruleset.md` specifies the encoding.
//!
//! A recipe is worked at a venue: an establishment, a household, a rural unit or a site of
//! extraction. Crops, the field form of a recipe, and herds are not yet part of the format.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::calendar::{Calendar, check_unique};
use super::goods::{GoodsSection, at_least_one, is_false, positive_quantity};
use super::mechanisms::{Declarations, Declared};
use super::money::UnitPrice;
use super::number::Number;
use super::switch::{SwitchCondition, Switched, Switches, check_when};
use crate::document::Id;
use crate::fixed::Quantity;

/// The section's recipes and cuts (M13).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProductionSection {
    /// The recipes (M13), each worked at a venue.
    pub recipes: Declarations<Recipe>,
    /// The cuts, each limiting under a switch the quantity of an input that one venue may use in
    /// some recipes together in a year.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub cuts: Declarations<Cut>,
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

/// The labour of a batch at one occupation or of one labour group.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Labour {
    /// The occupation (M30), at an establishment or a site.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occupation: Option<Id>,
    /// The labour group (M32), in a household or a rural unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<Id>,
    /// The minutes of work, at least 1.
    pub minutes: Number<u32>,
}

impl Labour {
    /// The occupation or labour group, whichever is given.
    fn worker(&self) -> Option<&Id> {
        self.occupation.as_ref().or(self.group.as_ref())
    }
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

    /// Checks the section against the goods it names, the calendar, whose marks are seasons, and
    /// the ruleset's switches.
    ///
    /// # Errors
    ///
    /// The first field found, in the order recipes, cuts, that breaks a rule, with its path from
    /// the top of the file.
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
    match (&labour.occupation, &labour.group, venue.works_by_group()) {
        (Some(_), Some(_), _) | (None, None, _) => {
            return Err(FieldError::new(
                "",
                "labour is stated for an occupation or a labour group, exactly one",
            ));
        }
        (Some(_), None, true) => {
            return Err(FieldError::new(
                "occupation",
                "a household or a rural unit works by labour group, not by occupation",
            ));
        }
        (None, Some(_), false) => {
            return Err(FieldError::new(
                "group",
                "an establishment or a site works by occupation, not by labour group",
            ));
        }
        _ => {}
    }
    let field = if labour.occupation.is_some() {
        "occupation"
    } else {
        "group"
    };
    let worker = labour.worker().expect("exactly one is given");
    if earlier.iter().any(|other| other.worker() == Some(worker)) {
        return Err(FieldError::new(field, format!("`{worker}` is given twice")));
    }
    at_least_one(&labour.minutes, "the minutes of a batch's labour")
        .map_err(|error| error.within("minutes"))
}

#[cfg(test)]
mod tests;
