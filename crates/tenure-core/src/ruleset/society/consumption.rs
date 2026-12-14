//! Household consumption (mechanism M29): the scale by which a household's members' ages and
//! sexes scale the quantities its ladder of wants gives, the form in which a class takes its
//! staple, and the balance above which a row of households in a rural unit buys the city's
//! manufactures. `docs/specs/ruleset.md` specifies the encoding.
//!
//! A household takes what it consumes first from its own stock and then from its market, an
//! order that the ruleset does not change. A resident dependant eats as a member of the household
//! that keeps them.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{AgeBounds, Class, Sex, SocietySection, at_least_one, check_bounds};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::number::Number;
use crate::ruleset::obligation::TermsContext;
use crate::ruleset::production::{ProductionSection, Venue};

/// A band of the scale: the fraction of an adult man's consumption that a person of a sex and
/// age consumes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScaleBand {
    /// The person's sex. Absent, either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sex: Option<Sex>,
    /// Bounds on the person's age in years. Absent, any age.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<AgeBounds>,
    /// The fraction of an adult man's consumption, in thousandths, at least 1.
    pub share: Number<u32>,
}

/// The form in which a class takes its staple: a member of a need that it works at home, with a
/// bought member as the fallback when the household lacks the hours for the home recipe.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Staple {
    /// The need (M11) that is the staple.
    pub need: Id,
    /// The member of the need the household takes, such as grain.
    pub good: Id,
    /// The recipe (M13) worked in the household that makes the good ready to eat, with the good
    /// among its inputs.
    pub recipe: Id,
    /// The member of the need the household buys in its place when it lacks the hours for the
    /// recipe, such as bread.
    pub fallback: Id,
}

impl SocietySection {
    /// Checks the class `class`'s staple and balance against the sections of goods and
    /// production.
    pub(super) fn check_consumption(
        class: &Class,
        context: &TermsContext<'_>,
        production: &ProductionSection,
    ) -> Result<(), FieldError> {
        if let Some(staple) = &class.staple {
            check_staple(staple, context, production).map_err(|error| error.within("staple"))?;
        }
        if class
            .balance
            .as_ref()
            .is_some_and(|balance| balance.get().0 < 1)
        {
            return Err(FieldError::new("balance", "a balance is at least 1"));
        }
        Ok(())
    }

    /// Checks the scale.
    pub(super) fn check_scale(&self) -> Result<(), FieldError> {
        if self.scale.is_empty() {
            return Err(FieldError::new("scale", "the scale has no band"));
        }
        for (at, band) in self.scale.iter().enumerate() {
            let field = format!("scale[{at}]");
            let unconditional = band.sex.is_none() && band.age.is_none();
            if unconditional != (at + 1 == self.scale.len()) {
                return Err(FieldError::new(
                    field,
                    if unconditional {
                        "a band without a condition takes every person, so it can only be the last"
                    } else {
                        "the last band has no condition, so that every person is scaled"
                    },
                ));
            }
            if self.scale[..at].iter().any(|earlier| {
                earlier.sex == band.sex
                    && earlier.age.as_ref().map(AgeBounds::values)
                        == band.age.as_ref().map(AgeBounds::values)
            }) {
                return Err(FieldError::new(
                    field,
                    "an earlier band has the same conditions, so no person reaches this one",
                ));
            }
            if let Some(age) = &band.age {
                check_bounds(
                    age.at_least.as_ref().map(|age| i64::from(age.get())),
                    age.below.as_ref().map(|age| i64::from(age.get())),
                )
                .map_err(|error| error.within(&format!("{field}.age")))?;
            }
            at_least_one(&band.share, "a share")
                .map_err(|error| error.within(&format!("{field}.share")))?;
        }
        Ok(())
    }
}

fn check_staple(
    staple: &Staple,
    context: &TermsContext<'_>,
    production: &ProductionSection,
) -> Result<(), FieldError> {
    let need = context
        .goods
        .needs
        .get(staple.need.as_str())
        .ok_or_else(|| FieldError::new("need", format!("there is no need `{}`", staple.need)))?;
    for (field, good) in [("good", &staple.good), ("fallback", &staple.fallback)] {
        if !need.has_member(good) {
            return Err(FieldError::new(
                field,
                format!("`{good}` is not a member of the need `{}`", need.id),
            ));
        }
    }
    if staple.fallback == staple.good {
        return Err(FieldError::new(
            "fallback",
            "the fallback is bought in place of the good, so it is another member",
        ));
    }
    let recipe = production.recipe(&staple.recipe, "recipe")?;
    if recipe.venue != (Venue::Household {}) {
        return Err(FieldError::new(
            "recipe",
            format!("`{}` is not worked in a household", recipe.id),
        ));
    }
    if !recipe.inputs.iter().any(|input| input.good == staple.good) {
        return Err(FieldError::new(
            "recipe",
            format!("`{}` does not take `{}`", recipe.id, staple.good),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
