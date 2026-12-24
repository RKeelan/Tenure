//! Stockholding (mechanism M19): the rules by which a kind of owner acquires a stock of a good or
//! of the goods of a need, keeps part for its own use and lets the rest go.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Limit, MarketsSection, Origin, check_limit, check_multiple};
use crate::document::Id;
use crate::fixed::Quantity;
use crate::ruleset::FieldError;
use crate::ruleset::goods::{GoodsSection, Need, at_least_one, is_false, positive_quantity};
use crate::ruleset::mechanisms::{Declarations, Declared};
use crate::ruleset::money::{MAX_FACTOR, UnitPrice, check_factor};
use crate::ruleset::number::Number;
use crate::ruleset::production::ProductionSection;
use crate::ruleset::switch::{SwitchCondition, Switched, Switches, at_most, check_when};

/// The stockholding rules (M19), with the response to price of the design's paced release.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Stockholding {
    /// How much faster than its pace an owner releases stock as the price rises, unless a rule
    /// gives its own: the rise in the rate, as a share of the paced rate, for each 1000
    /// thousandths by which the day's price exceeds the reference price, and in proportion for
    /// less. Below the reference price the rate falls in the same proportion, to no less than
    /// nothing. In thousandths, at most 1,000,000.
    pub response: Number<u32>,
    /// The rules, each for a kind of owner and a good or a need. An owner's rules are also the
    /// order in which it sells stock when short of money.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub rules: Declarations<StockRule>,
}

/// A stockholding rule (M19): how a kind of owner acquires, keeps and lets go a good, or the
/// goods of a need.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StockRule {
    /// The rule's identifier.
    pub id: Id,
    /// The switch values under which the rule holds; absent, it always does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The kind of owner it applies to.
    pub owner: Owner,
    /// The good it applies to, which is not a flow good. A rule has a good or a need.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub good: Option<Id>,
    /// The need (M11) to whose members it applies, leaving out flow goods and the money good. A
    /// rule has a good or a need.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub need: Option<Id>,
    /// What the owner keeps back for its own use before it lets any go. Absent, nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep: Option<Keep>,
    /// The ways the owner buys the good, besides what it receives, each given once. Absent, it
    /// holds only what it receives.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub buy: Vec<Purchase>,
    /// How the owner lets the good go. Absent, at the design's pace with the section's response.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release: Option<Release>,
    /// Where what is let go goes. Absent, to sale on a market.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<Switched<Channel>>,
    /// Whether the owner sells the stock when short of money, as a step of its recourse (M50),
    /// in the order of its rules; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub recourse: bool,
    /// Whether the owner sends the good to an outside market (M23) when it returns more than the
    /// city's price; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub export: bool,
}

impl Declared for StockRule {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The kind of owner a stockholding rule applies to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Owner {
    /// The households of a class (M27).
    Class {
        /// The class.
        class: Id,
    },
    /// The establishments of a kind (M30).
    Establishment {
        /// The kind of establishment.
        establishment_kind: Id,
    },
    /// A kind of fund (M37) of the actors of a kind (M35).
    Fund {
        /// The kind of actor.
        actor_kind: Id,
        /// The kind of fund.
        fund: Id,
    },
    /// The rural units, for what their households hold together.
    RuralUnit {},
}

/// What an owner keeps back for its own use.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Keep {
    /// Whether it keeps what it will consume until its next receipt, the inputs of its recipes
    /// included; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub consumption: bool,
    /// Whether it keeps the seed for its next sowing; false if absent. Only a good that is the
    /// seed of a crop, or a need with such a good, is kept for seed.
    #[serde(default, skip_serializing_if = "is_false")]
    pub seed: bool,
    /// A reserve kept beyond these. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reserve: Option<Reserve>,
    /// The share of the reserve sold and bought again each year, so that it does not spoil, in
    /// thousandths from 1 to 1000. Only a rule with a reserve has it; absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turnover: Option<Number<u32>>,
}

/// A reserve an owner keeps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Reserve {
    /// So many days of the owner's use, at least 1.
    Days {
        /// The days.
        days: Number<u32>,
    },
    /// A share of its receipts, in thousandths from 1 to 1000.
    Share {
        /// The share.
        share: Number<u32>,
    },
}

/// A way an owner buys stock.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Purchase {
    /// After a harvest, up to its storage and its balance, when the rise in price it expects
    /// before the next harvest exceeds the cost of storing. Only a good that a crop yields, or a
    /// need with such a good, is bought so.
    AfterHarvest {},
    /// At a gateway (M23), when the city's price exceeds the landed cost.
    Gateway {},
    /// For a public stock: at a stated price, up to a yearly limit and the owner's fund. Only a
    /// rule for a good and a fund buys so.
    Public {
        /// The price it buys at.
        price: StockPrice,
        /// The most it buys in a year, at least 1, in thousandths of the good's unit or in items.
        limit: Number<Quantity>,
    },
}

impl Purchase {
    /// The way, as JSON names it.
    fn name(&self) -> &'static str {
        match self {
            Self::AfterHarvest {} => "after-harvest",
            Self::Gateway {} => "gateway",
            Self::Public { .. } => "public",
        }
    }
}

/// A price at which a public stock buys or sells.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum StockPrice {
    /// A price.
    Sum {
        /// The price.
        price: UnitPrice,
    },
    /// A multiple of the good's reference price.
    Multiple {
        /// The multiple in thousandths, from 1 to 1,000,000.
        factor: Number<u32>,
    },
    /// A multiple of the day's market price, as a premium above it or a discount below it.
    Market {
        /// The multiple in thousandths, from 1 to 1,000,000.
        factor: Number<u32>,
    },
}

/// How an owner lets stock go.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Release {
    /// The design's pace: at the rate that lasts to the next receipt, faster as the price rises.
    Paced {
        /// The response to price, as the section's. Absent, the section's.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        response: Option<Number<u32>>,
        /// A multiple of the rate, in thousandths from 1 to 1,000,000, by which a switch forces
        /// a release or holds one back. Absent, 1000.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        multiplier: Option<Switched<Number<u32>>>,
    },
    /// For a public stock: sale at a stated price while the market price is above a threshold.
    /// Only a rule for a good and a fund releases so.
    Public {
        /// The market price above which it sells.
        threshold: Limit,
        /// The price it sells at.
        price: StockPrice,
    },
}

/// Where what an owner lets go goes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Channel {
    /// Sale on a market (M17).
    Market {},
    /// A distribution (M46).
    Distribution {
        /// The distribution.
        distribution: Id,
    },
    /// Loans in the good (M48).
    Loan {
        /// The kind of loan.
        loan: Id,
    },
    /// A consignment (M24).
    Consignment {
        /// The consignment.
        consignment: Id,
    },
}

/// What a rule's own checks read besides the section: the switches, the goods, the money good and
/// the section of production.
pub(super) struct StockContext<'a> {
    pub switches: &'a Switches,
    pub goods: &'a GoodsSection,
    pub money_good: Option<&'a Id>,
    pub production: &'a ProductionSection,
}

impl MarketsSection {
    /// Checks the stockholding rules: the section's response, then each rule, then that no two
    /// rules for one kind of owner apply to a good under the same values of the switches.
    ///
    /// # Errors
    ///
    /// The first field found that breaks a rule, with its path from the top of the file.
    pub(super) fn check_stockholding(
        &self,
        stockholding: &Stockholding,
        context: &StockContext<'_>,
    ) -> Result<(), FieldError> {
        check_response(&stockholding.response).map_err(|error| error.within("response"))?;
        for rule in &stockholding.rules {
            self.check_rule(rule, context)
                .map_err(|error| error.within(&format!("rules[{}]", rule.id)))?;
        }
        for (at, rule) in stockholding.rules.iter().enumerate() {
            let goods = covered(rule, context);
            for earlier in stockholding.rules.iter().take(at) {
                if earlier.owner != rule.owner
                    || !overlap(earlier.when.as_ref(), rule.when.as_ref())
                {
                    continue;
                }
                let earlier_goods = covered(earlier, context);
                if let Some(good) = goods.intersection(&earlier_goods).next() {
                    let field = if rule.good.is_some() { "good" } else { "need" };
                    return Err(FieldError::new(
                        format!("rules[{}].{field}", rule.id),
                        format!(
                            "the rule `{}` already applies to `{good}` for the same owner, and \
                             the two can hold at once",
                            earlier.id
                        ),
                    ));
                }
            }
        }
        Ok(())
    }

    fn check_rule(&self, rule: &StockRule, context: &StockContext<'_>) -> Result<(), FieldError> {
        check_when(rule.when.as_ref(), context.switches)?;
        let goods = match (&rule.good, &rule.need) {
            (Some(good), None) => {
                let declared = context.goods.good(good, "good")?;
                if declared.is_flow() {
                    return Err(FieldError::new(
                        "good",
                        format!("`{good}` is a flow good, which is never stocked"),
                    ));
                }
                if Some(good) == context.money_good {
                    return Err(FieldError::new(
                        "good",
                        format!(
                            "`{good}` is the money good, which is held as money at par (M5), not \
                             as a stock to sell"
                        ),
                    ));
                }
                vec![good]
            }
            (None, Some(need)) => {
                let declared =
                    context.goods.needs.get(need.as_str()).ok_or_else(|| {
                        FieldError::new("need", format!("there is no need `{need}`"))
                    })?;
                let stocked = stocked_members(declared, context);
                if stocked.is_empty() {
                    return Err(FieldError::new(
                        "need",
                        format!(
                            "every member of the need `{need}` is a flow good or the money good, \
                             so it has no good a stock is held of"
                        ),
                    ));
                }
                stocked
            }
            (Some(_), Some(_)) => {
                return Err(FieldError::new(
                    "need",
                    "a rule applies to a good or to a need, not to both",
                ));
            }
            (None, None) => {
                return Err(FieldError::new(
                    "good",
                    "a rule applies to a good or to a need, and it names neither",
                ));
            }
        };
        let what = rule
            .good
            .as_ref()
            .map_or_else(|| "the need's goods".to_owned(), |good| format!("`{good}`"));
        if let Some(keep) = &rule.keep {
            check_keep(keep, &goods, &what, context.production)
                .map_err(|error| error.within("keep"))?;
        }
        let reference = rule.good.as_ref().and_then(|good| self.reference(good));
        for (at, purchase) in rule.buy.iter().enumerate() {
            let within = |error: FieldError| error.within(&format!("buy[{at}]"));
            if rule.buy[..at]
                .iter()
                .any(|earlier| earlier.name() == purchase.name())
            {
                return Err(within(FieldError::new(
                    "",
                    format!("`{}` is given twice", purchase.name()),
                )));
            }
            match purchase {
                Purchase::AfterHarvest {} => {
                    if !goods.iter().any(|good| harvested(good, context.production)) {
                        return Err(within(FieldError::new(
                            "",
                            format!("no crop yields {what}, so there is no harvest to buy after"),
                        )));
                    }
                }
                Purchase::Gateway {} => {}
                Purchase::Public { price, limit } => {
                    let reference =
                        public(rule, reference, "a public stock buys").map_err(within)?;
                    check_stock_price(price, reference)
                        .map_err(|error| within(error.within("price")))?;
                    positive_quantity(limit, "a yearly limit")
                        .map_err(|error| within(error.within("limit")))?;
                }
            }
        }
        match &rule.release {
            None => {}
            Some(Release::Paced {
                response,
                multiplier,
            }) => {
                if let Some(response) = response {
                    check_response(response).map_err(|error| error.within("release.response"))?;
                }
                if let Some(multiplier) = multiplier {
                    multiplier
                        .check(context.switches, check_factor)
                        .map_err(|error| error.within("release.multiplier"))?;
                }
            }
            Some(Release::Public { threshold, price }) => {
                let reference = public(rule, reference, "a public stock sells")
                    .map_err(|error| error.within("release"))?;
                check_limit(threshold, reference)
                    .map_err(|error| error.within("release.threshold"))?;
                check_stock_price(price, reference)
                    .map_err(|error| error.within("release.price"))?;
            }
        }
        if let Some(channel) = &rule.channel {
            channel
                .check(context.switches, |_| Ok(()))
                .map_err(|error| error.within("channel"))?;
        }
        Ok(())
    }

    /// Checks what each stockholding rule needs of the outside markets and the consignments: an
    /// outside market that sells a good the rule buys at a gateway and one that buys a good it
    /// exports, and, under every value of its channel, a consignment that moves a good of the
    /// rule from the owner's own fund.
    ///
    /// # Errors
    ///
    /// The first field found that breaks a rule, with its path from the stockholding rules.
    pub(super) fn check_trade(
        &self,
        stockholding: &Stockholding,
        context: &StockContext<'_>,
    ) -> Result<(), FieldError> {
        for rule in &stockholding.rules {
            let within = |error: FieldError| error.within(&format!("rules[{}]", rule.id));
            let goods = covered(rule, context);
            let what = rule
                .good
                .as_ref()
                .map_or_else(|| "the need's goods".to_owned(), |good| format!("`{good}`"));
            if let Some(at) = rule
                .buy
                .iter()
                .position(|purchase| *purchase == Purchase::Gateway {})
                && !goods.iter().any(|good| self.traded_outside(good, true))
            {
                return Err(within(FieldError::new(
                    format!("buy[{at}]"),
                    format!("no outside market sells {what}, so none is bought at a gateway"),
                )));
            }
            if rule.export && !goods.iter().any(|good| self.traded_outside(good, false)) {
                return Err(within(FieldError::new(
                    "export",
                    format!("no outside market buys {what}, so none is exported"),
                )));
            }
            if let Some(channel) = &rule.channel {
                for (field, condition, channel) in branches(channel, context.switches) {
                    self.check_consigned(rule, condition.as_ref(), channel, &goods)
                        .map_err(|error| {
                            let error = if field.is_empty() {
                                error
                            } else {
                                error.within(&field)
                            };
                            within(error.within("channel"))
                        })?;
                }
            }
        }
        Ok(())
    }

    /// Checks that a consignment that a rule's channel names is declared, moves a good of the
    /// rule, and moves it from the rule's owner, which is a kind of fund of the consignment's.
    fn check_consigned(
        &self,
        rule: &StockRule,
        branch: Option<&SwitchCondition>,
        channel: &Channel,
        goods: &BTreeSet<&Id>,
    ) -> Result<(), FieldError> {
        let Channel::Consignment { consignment } = channel else {
            return Ok(());
        };
        let declared = self.consignment(consignment, "consignment")?;
        if !overlap(branch, declared.when.as_ref())
            || !overlap(rule.when.as_ref(), declared.when.as_ref())
        {
            return Err(FieldError::new(
                "consignment",
                format!(
                    "the consignment `{consignment}` never stands while the rule lets its goods go \
                     into it"
                ),
            ));
        }
        if !matches!(declared.origin, Origin::Store { .. } | Origin::Depot { .. }) {
            return Err(FieldError::new(
                "consignment",
                format!(
                    "the consignment `{consignment}` does not take its goods from a store or a \
                     depot, where the rule's stock is held"
                ),
            ));
        }
        let own = matches!(
            &rule.owner,
            Owner::Fund { actor_kind, fund }
                if *actor_kind == declared.actor_kind && *fund == declared.fund
        );
        if !own {
            return Err(FieldError::new(
                "consignment",
                format!(
                    "the consignment `{consignment}` moves the goods of the fund `{}` of the \
                     actors of the kind `{}`, so the rule's owner is that kind of fund",
                    declared.fund, declared.actor_kind
                ),
            ));
        }
        if !goods.contains(&declared.good) {
            return Err(FieldError::new(
                "consignment",
                format!(
                    "the consignment `{consignment}` moves `{}`, which the rule does not hold",
                    declared.good
                ),
            ));
        }
        Ok(())
    }

    /// The reference price of the good `good`, if it has a price rule.
    pub(super) fn reference(&self, good: &Id) -> Option<&UnitPrice> {
        self.prices
            .iter()
            .find(|price| price.good == *good)
            .map(|price| &price.reference)
    }
}

/// The goods a rule applies to: its good, or the members of its need that are neither a flow
/// good nor the money good.
fn covered<'a>(rule: &'a StockRule, context: &StockContext<'a>) -> BTreeSet<&'a Id> {
    if let Some(good) = &rule.good {
        return BTreeSet::from([good]);
    }
    rule.need
        .as_ref()
        .and_then(|need| context.goods.needs.get(need.as_str()))
        .map(|need| stocked_members(need, context).into_iter().collect())
        .unwrap_or_default()
}

/// The members of the need `need` that a stock can be held of: those that are neither a flow
/// good nor the money good.
fn stocked_members<'a>(need: &'a Need, context: &StockContext<'_>) -> Vec<&'a Id> {
    need.members
        .iter()
        .map(|member| &member.good)
        .filter(|good| {
            Some(*good) != context.money_good
                && context
                    .goods
                    .goods
                    .get(good.as_str())
                    .is_some_and(|declared| !declared.is_flow())
        })
        .collect()
}

/// Each value that a channel takes, with the field it is given in, relative to the channel, and
/// the condition under which it holds: none for a channel that does not depend on a switch.
fn branches<'a>(
    channel: &'a Switched<Channel>,
    switches: &Switches,
) -> Vec<(String, Option<SwitchCondition>, &'a Channel)> {
    let by = match channel {
        Switched::Fixed(channel) => return vec![(String::new(), None, channel)],
        Switched::BySwitch(by) => by,
    };
    let condition = |values: Vec<Id>| SwitchCondition {
        switch: by.switch.clone(),
        values,
    };
    let mut branches: Vec<_> = by
        .values
        .iter()
        .map(|(value, channel)| {
            (
                format!("values.{value}"),
                Some(condition(vec![value.clone()])),
                channel,
            )
        })
        .collect();
    if let Some(default) = &by.default {
        let rest = switches
            .get(by.switch.as_str())
            .map(|switch| {
                switch
                    .values
                    .iter()
                    .filter(|value| !by.values.contains_key(*value))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        branches.push(("default".to_owned(), Some(condition(rest)), default));
    }
    branches
}

/// Whether two conditions can hold at once: unless both are on one switch with no value in
/// common, some value of the switches meets both.
fn overlap(left: Option<&SwitchCondition>, right: Option<&SwitchCondition>) -> bool {
    match (left, right) {
        (Some(left), Some(right)) if left.switch == right.switch => {
            left.values.iter().any(|value| right.values.contains(value))
        }
        _ => true,
    }
}

/// Whether a crop yields the good `good`.
fn harvested(good: &Id, production: &ProductionSection) -> bool {
    production
        .crops
        .iter()
        .any(|crop| crop.outputs.iter().any(|output| output.good == *good))
}

/// The reference price of the rule's good, against which a public way of buying or selling,
/// `what`, is priced, or an error if the rule is not for a good and a fund. `reference` is the
/// reference price of the rule's good: every good a rule may name has a price, so it is absent
/// only for a rule for a need.
fn public<'a>(
    rule: &StockRule,
    reference: Option<&'a UnitPrice>,
    what: &str,
) -> Result<&'a UnitPrice, FieldError> {
    if !matches!(rule.owner, Owner::Fund { .. }) {
        return Err(FieldError::new(
            "",
            format!("{what} from a fund, so the rule's owner is a kind of fund"),
        ));
    }
    reference.ok_or_else(|| {
        FieldError::new(
            "",
            format!("{what} at a price of a good, so the rule is for a good, not a need"),
        )
    })
}

fn check_response(response: &Number<u32>) -> Result<(), FieldError> {
    at_most(response, MAX_FACTOR, "a response in thousandths")
}

fn check_keep(
    keep: &Keep,
    goods: &[&Id],
    what: &str,
    production: &ProductionSection,
) -> Result<(), FieldError> {
    if keep.seed
        && !goods.iter().any(|good| {
            production
                .crops
                .iter()
                .any(|crop| crop.seed.as_ref().is_some_and(|seed| seed.good == **good))
        })
    {
        return Err(FieldError::new(
            "seed",
            format!("{what} is the seed of no crop, so none is kept for sowing"),
        ));
    }
    match &keep.reserve {
        Some(Reserve::Days { days }) => {
            at_least_one(days, "a number of days").map_err(|error| error.within("reserve.days"))?
        }
        Some(Reserve::Share { share }) => {
            at_least_one(share, "a share of receipts")
                .map_err(|error| error.within("reserve.share"))?;
            at_most(share, 1000, "a share in thousandths")
                .map_err(|error| error.within("reserve.share"))?;
        }
        None => {}
    }
    if let Some(turnover) = &keep.turnover {
        if keep.reserve.is_none() {
            return Err(FieldError::new(
                "turnover",
                "there is no reserve to turn over",
            ));
        }
        at_least_one(turnover, "a turnover").map_err(|error| error.within("turnover"))?;
        at_most(turnover, 1000, "a share in thousandths")
            .map_err(|error| error.within("turnover"))?;
    }
    Ok(())
}

/// Checks a price at which a public stock buys or sells a good whose reference price is
/// `reference`.
fn check_stock_price(price: &StockPrice, reference: &UnitPrice) -> Result<(), FieldError> {
    match price {
        StockPrice::Sum { price } => price.check().map_err(|error| error.within("price")),
        StockPrice::Multiple { factor } => {
            check_multiple(factor, reference).map_err(|error| error.within("factor"))
        }
        StockPrice::Market { factor } => {
            check_factor(factor).map_err(|error| error.within("factor"))
        }
    }
}

#[cfg(test)]
mod tests;
