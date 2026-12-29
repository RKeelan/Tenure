//! What the people of the rural units make of their own produce, such as grain of sheaves.
//!
//! "Rural units" in `docs/specs/run-state.md` specifies which recipe they work with each good.

use tenure_core::document::Id;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::production::{Recipe, Venue};

use crate::needs::good_position;
use crate::switches::is_in_force;

/// What a recipe with one input makes of it.
pub(crate) struct Conversion {
    /// The input, as a position among the ruleset's goods.
    pub(crate) from: u8,
    input: u128,
    /// The outputs, each with the quantity that `input` makes.
    outputs: Vec<(u8, u128)>,
}

impl Conversion {
    /// What the people of a rural unit make of each good of which they make another, in the order
    /// of the goods.
    pub(crate) fn read_all(ruleset: &Ruleset) -> Vec<Self> {
        let goods = ruleset.mechanisms.goods.goods.iter();
        let recipes = goods.filter_map(|good| recipe_for(ruleset, &good.id));
        recipes.map(|recipe| Self::read(ruleset, recipe)).collect()
    }

    fn read(ruleset: &Ruleset, recipe: &Recipe) -> Self {
        let input = &recipe.inputs[0];
        let outputs = recipe.outputs.iter().map(|output| {
            let quantity = output.quantity.get().0.unsigned_abs();
            (good_position(ruleset, &output.good), quantity.into())
        });
        Self {
            from: good_position(ruleset, &input.good),
            input: input.quantity.get().0.unsigned_abs().into(),
            outputs: outputs.collect(),
        }
    }

    /// What so much of the input makes, each output rounded down.
    pub(crate) fn made_of(&self, input: i64) -> Vec<(u8, i64)> {
        let input = u128::from(input.max(0).unsigned_abs());
        let made = self.outputs.iter().map(|&(good, quantity)| {
            let made = input.saturating_mul(quantity) / self.input;
            (good, i64::try_from(made).unwrap_or(i64::MAX))
        });
        made.collect()
    }

    /// The least of the input that makes as much of each output as `wanted` says.
    pub(crate) fn input_for(&self, wanted: impl Fn(u8) -> i64) -> i64 {
        let inputs = self.outputs.iter().map(|&(good, quantity)| {
            let wanted = u128::from(wanted(good).max(0).unsigned_abs());
            wanted.saturating_mul(self.input).div_ceil(quantity)
        });
        i64::try_from(inputs.max().unwrap_or(0)).unwrap_or(i64::MAX)
    }
}

/// The first recipe that a rural unit or its households work with the good and no other input, in
/// no season, while each switch has its default value.
pub(crate) fn recipe_for<'a>(ruleset: &'a Ruleset, input: &Id) -> Option<&'a Recipe> {
    let mut recipes = ruleset.mechanisms.production.recipes.iter();
    recipes.find(|recipe| {
        let at_home = matches!(recipe.venue, Venue::RuralUnit {} | Venue::Household {});
        let input = matches!(&recipe.inputs[..], [one] if one.good == *input);
        at_home && input && recipe.season.is_none() && is_in_force(ruleset, recipe.when.as_ref())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enough_of_the_input_is_taken_for_the_output_that_needs_most() {
        // Ten of the input make 96 of the first and 3 of the second.
        let conversion = Conversion {
            from: 0,
            input: 10,
            outputs: vec![(1, 96), (2, 3)],
        };
        assert_eq!(conversion.made_of(25), [(1, 240), (2, 7)]);
        assert_eq!(conversion.made_of(-1), [(1, 0), (2, 0)]);
        let wanted = |first, second| move |good| if good == 1 { first } else { second };
        assert_eq!(conversion.input_for(wanted(97, 0)), 11);
        assert_eq!(conversion.input_for(wanted(97, 7)), 24);
        assert_eq!(conversion.made_of(24), [(1, 230), (2, 7)]);
        assert_eq!(conversion.input_for(wanted(0, 0)), 0);
        assert_eq!(
            conversion.input_for(wanted(i64::MAX, 0)),
            960_767_920_505_705_814
        );
    }
}
