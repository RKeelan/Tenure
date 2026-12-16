//! Monopolies of goods (M44): an actor's sole right to sell a good in its jurisdiction, at the
//! price it posts, with where the good comes from, how it reaches buyers, the quantity every
//! household must buy, and the leak around it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::compulsion::{check_good, posted};
use super::{
    CompulsionDirection, CompulsoryParty, CompulsoryPrice, CompulsoryQuantity, Sections, share,
};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::goods::{Act, Place, at_least_one, is_false};
use crate::ruleset::holdings::{ObjectKind, Regrant, Superior, TenureTerm};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::production::Venue;

/// A monopoly of a good (M44): the sole right of an actor to sell it in its jurisdiction, where
/// it posts the good's price, so that the good has no market price there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Monopoly {
    /// Its identifier.
    pub id: Id,
    /// The kind of actor (M35) that holds it, in the jurisdiction of each actor of the kind.
    pub actor_kind: Id,
    /// The good (M9), whose price rule is posted (M18).
    pub good: Id,
    /// Where the actor's stock of the good comes from, at least one, each given once.
    pub supply: Vec<MonopolySupply>,
    /// How the good reaches buyers, at least one, each given once.
    pub channels: Vec<MonopolyChannel>,
    /// The compulsory sale (M43) at the posted price of the quantity that each party must buy.
    /// Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_purchase: Option<Id>,
    /// The leak around it. Absent, everyone complies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leak: Option<MonopolyLeak>,
}

impl Declared for Monopoly {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// Where the stock of a monopolised good comes from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum MonopolySupply {
    /// Producers bound to deliver their output, by a compulsory purchase (M43) by quota.
    Producers {
        /// The compulsory purchase from the producers of the good, which the actor makes.
        compulsion: Id,
    },
    /// The actor's own establishments of a kind (M30), whose recipes yield the good.
    Establishments {
        /// The kind of establishment.
        establishment_kind: Id,
    },
    /// A share of the imports of the good.
    Imports {
        /// The share, in thousandths, from 1 to 1000.
        share: Number<u32>,
    },
}

/// How a monopolised good reaches buyers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum MonopolyChannel {
    /// Shops that the actor runs, each an establishment of a kind (M30).
    Shops {
        /// The kind of establishment.
        establishment_kind: Id,
    },
    /// Licensed merchants, who pay the actor for a quantity, collect it at the works and sell
    /// it within the jurisdiction.
    Merchants {
        /// The quantity each licence is for, each year, in thousandths of the good's SI unit or
        /// in items, at least 1.
        quantity: Number<u32>,
        /// Whether they pay with a claim on the actor (M7) rather than in money; false if
        /// absent.
        #[serde(default, skip_serializing_if = "is_false")]
        claim: bool,
    },
    /// Licensed makers, who must buy the good from the actor as an input of their recipe.
    Makers {
        /// The recipe (M13), which takes the good as an input.
        recipe: Id,
    },
    /// A franchise, the right to make and sell the good in one place, let for a term to a
    /// bidder as a holding.
    Franchise {
        /// The tenure (M38) of the holding, which holds the right to make and sell a good in one
        /// place, is held of any holder or of the kind of actor, is for years or lives, and is let
        /// to the highest bidder.
        tenure: Id,
    },
}

/// The leak around a monopoly.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MonopolyLeak {
    /// The restriction (M12) on selling the good at retail in the jurisdiction of the kind of
    /// actor, which states the share that complies and the factor on the price for the rest.
    pub restriction: Id,
    /// Where the goods that leak come from.
    pub source: LeakSource,
}

/// Where the goods that leak around a monopoly come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum LeakSource {
    /// Output that bound producers hold back before procurement.
    HeldBack,
    /// The outside world.
    Outside,
}

/// Checks a monopoly against those before it, in the order of its fields.
pub(super) fn check_monopoly(
    monopoly: &Monopoly,
    earlier: &[&Monopoly],
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    sections
        .actors
        .actor_kind(&monopoly.actor_kind, "actor_kind")?;
    let good = &monopoly.good;
    check_good(good, sections, "good")?;
    if let Some(other) = earlier.iter().find(|other| other.good == *good) {
        return Err(FieldError::new(
            "good",
            format!(
                "`{good}` is already the good of the monopoly `{}`",
                other.id
            ),
        ));
    }
    if !posted(sections, good) {
        return Err(FieldError::new(
            "good",
            format!("`{good}` is not priced by a posted rule, so the monopoly posts no price"),
        ));
    }
    if monopoly.supply.is_empty() {
        return Err(FieldError::new("supply", "it gives no supply"));
    }
    for (at, supply) in monopoly.supply.iter().enumerate() {
        let field = format!("supply[{at}]");
        if monopoly.supply[..at].contains(supply) {
            return Err(FieldError::new(field, "it is given twice"));
        }
        check_supply(monopoly, supply, sections).map_err(|error| error.within(&field))?;
    }
    if monopoly.channels.is_empty() {
        return Err(FieldError::new("channels", "it gives no channel"));
    }
    for (at, channel) in monopoly.channels.iter().enumerate() {
        let field = format!("channels[{at}]");
        if monopoly.channels[..at].contains(channel) {
            return Err(FieldError::new(field, "it is given twice"));
        }
        check_channel(monopoly, channel, sections).map_err(|error| error.within(&field))?;
    }
    if let Some(purchase) = &monopoly.set_purchase {
        check_set_purchase(monopoly, purchase, sections)
            .map_err(|error| error.within("set_purchase"))?;
    }
    if let Some(leak) = &monopoly.leak {
        check_leak(monopoly, leak, sections).map_err(|error| error.within("leak"))?;
    }
    Ok(())
}

/// Checks where a monopolised good comes from: bound producers by a declared purchase of the
/// good from its producers by the actor, by quota; establishments of a declared kind whose recipes
/// yield it; or a share of imports from 1 to 1000.
fn check_supply(
    monopoly: &Monopoly,
    supply: &MonopolySupply,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let good = &monopoly.good;
    match supply {
        MonopolySupply::Producers { compulsion } => {
            let Some(found) = sections.compulsions.get(compulsion.as_str()) else {
                return Err(FieldError::new(
                    "compulsion",
                    format!("there is no compulsory purchase `{compulsion}`"),
                ));
            };
            if found.direction != CompulsionDirection::Purchase
                || found.parties != (CompulsoryParty::Producers {})
                || found.good != *good
                || found.actor_kind != monopoly.actor_kind
            {
                return Err(FieldError::new(
                    "compulsion",
                    format!(
                        "`{compulsion}` is not a purchase of `{good}` from its producers by `{}`",
                        monopoly.actor_kind
                    ),
                ));
            }
            if !matches!(found.quantity, CompulsoryQuantity::Quota { .. }) {
                return Err(FieldError::new(
                    "compulsion",
                    format!("`{compulsion}` is not by quota, as bound producers deliver"),
                ));
            }
        }
        MonopolySupply::Establishments { establishment_kind } => {
            sections
                .work
                .establishment_kind(establishment_kind, "establishment_kind")?;
            let yields = sections.production.recipes.iter().any(|recipe| {
                recipe.venue
                    == Venue::Establishment {
                        establishment_kind: establishment_kind.clone(),
                    }
                    && recipe.outputs.iter().any(|output| output.good == *good)
            });
            if !yields {
                return Err(FieldError::new(
                    "establishment_kind",
                    format!("no recipe worked at `{establishment_kind}` yields `{good}`"),
                ));
            }
        }
        MonopolySupply::Imports { share: part } => {
            share(part, 1000, "a share of imports", "share")?;
        }
    }
    Ok(())
}

/// Checks how a monopolised good reaches buyers: shops of a declared kind of establishment; a
/// licence for at least 1; a declared recipe that takes the good; or a declared tenure of the
/// right to make and sell a good, let by the actor or any holder for a term to the highest bidder.
fn check_channel(
    monopoly: &Monopoly,
    channel: &MonopolyChannel,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let good = &monopoly.good;
    match channel {
        MonopolyChannel::Shops { establishment_kind } => {
            sections
                .work
                .establishment_kind(establishment_kind, "establishment_kind")?;
        }
        MonopolyChannel::Merchants { quantity, .. } => {
            at_least_one(quantity, "a quantity").map_err(|error| error.within("quantity"))?;
        }
        MonopolyChannel::Makers { recipe } => {
            let found = sections.production.recipe(recipe, "recipe")?;
            if !found.inputs.iter().any(|input| input.good == *good) {
                return Err(FieldError::new(
                    "recipe",
                    format!("`{recipe}` takes no `{good}`, so its makers need none of it"),
                ));
            }
        }
        MonopolyChannel::Franchise { tenure } => {
            let found = sections.holdings.tenure(tenure, "tenure")?;
            let problem = if !found.holds(ObjectKind::Monopoly) {
                Some("holds no right to make and sell a good in one place")
            } else if found.superior != (Superior::Any {}) && !found.held_of(&monopoly.actor_kind) {
                Some("is not held of any holder or of the monopoly's kind of actor, which lets it")
            } else if !matches!(
                found.term,
                TenureTerm::Years { .. } | TenureTerm::Lives { .. }
            ) {
                Some("is not for years or for lives, so a franchise under it has no term")
            } else if !found
                .regrant
                .iter()
                .any(|regrant| regrant.branches().any(|rule| *rule == Regrant::Bid {}))
            {
                Some("is not let to the highest bidder")
            } else {
                None
            };
            if let Some(problem) = problem {
                return Err(FieldError::new(
                    "tenure",
                    format!("`{tenure}` {problem}, so no franchise is let under it"),
                ));
            }
        }
    }
    Ok(())
}

/// Checks the set purchase: a declared compulsory sale of the good by the actor, at the posted
/// price.
fn check_set_purchase(
    monopoly: &Monopoly,
    purchase: &Id,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let good = &monopoly.good;
    let Some(found) = sections.compulsions.get(purchase.as_str()) else {
        return Err(FieldError::new(
            "",
            format!("there is no compulsory sale `{purchase}`"),
        ));
    };
    if found.direction != CompulsionDirection::Sale
        || found.good != *good
        || found.actor_kind != monopoly.actor_kind
    {
        return Err(FieldError::new(
            "",
            format!(
                "`{purchase}` is not a sale of `{good}` by `{}`",
                monopoly.actor_kind
            ),
        ));
    }
    let whole = match &found.price {
        CompulsoryPrice::Posted { share } => share.as_ref().is_none_or(|share| share.get() == 1000),
        _ => false,
    };
    if !whole {
        return Err(FieldError::new(
            "",
            format!("`{purchase}` is not at the posted price"),
        ));
    }
    Ok(())
}

/// Checks the leak: a declared restriction on selling the good at retail in the jurisdiction of
/// the kind of actor, with which some do not comply, and goods held back only where bound
/// producers supply the good.
fn check_leak(
    monopoly: &Monopoly,
    leak: &MonopolyLeak,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let good = &monopoly.good;
    let restriction = &leak.restriction;
    let Some(found) = sections.terms.goods.restrictions.get(restriction.as_str()) else {
        return Err(FieldError::new(
            "restriction",
            format!("there is no restriction `{restriction}`"),
        ));
    };
    if found.act != Act::SellRetail || !found.goods.contains(good) {
        return Err(FieldError::new(
            "restriction",
            format!("`{restriction}` is not a restriction on selling `{good}` at retail"),
        ));
    }
    if found.place
        != (Place::Jurisdiction {
            actor_kind: monopoly.actor_kind.clone(),
        })
    {
        return Err(FieldError::new(
            "restriction",
            format!(
                "`{restriction}` does not apply in the jurisdiction of `{}`, where the monopoly \
                 holds",
                monopoly.actor_kind
            ),
        ));
    }
    if found
        .compliance
        .as_ref()
        .is_none_or(|share| share.get() >= 1000)
    {
        return Err(FieldError::new(
            "restriction",
            format!("everyone complies with `{restriction}`, so nothing leaks"),
        ));
    }
    if leak.source == LeakSource::HeldBack
        && !monopoly
            .supply
            .iter()
            .any(|supply| matches!(supply, MonopolySupply::Producers { .. }))
    {
        return Err(FieldError::new(
            "source",
            "no producers are bound to deliver the good, so none hold any back",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
