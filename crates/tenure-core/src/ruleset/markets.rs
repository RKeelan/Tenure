//! Markets, stocks and carriage (mechanisms M17 to M24): the groups of goods, the forms of
//! market (M17), the price rule of each good (M18), the stockholding rules (M19), in
//! `stock`, the kinds of store (M20), in `store`, carriage and the kinds of route leg (M21,
//! M22), in `carriage`, the kinds of gateway and outside markets (M23), in `gateway`, and the
//! consignments (M24), in `consignment`. `docs/specs/ruleset.md` specifies the encoding.
//!
//! A good's price is held as a [`crate::fixed::Price`], and every price the simulation computes
//! from another is held at most at [`crate::fixed::Price::MAX`]. Loading refuses the products it
//! can see that would pass it, such as a bound at a multiple of the reference price.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::calendar::check_unique;
use super::chains::longest_chains;
use super::goods::{Good, GoodsSection, Others, Place, Restriction, at_least_one, is_false};
use super::mechanisms::{Declarations, Declared};
use super::money::{UnitPrice, check_factor};
use super::number::Number;
use super::obligation::{Denomination, Settlement, TermsContext, check_settlement};
use super::production::ProductionSection;
use super::society::SocietySection;
use super::switch::{SwitchCondition, Switched, at_most, check_when};
use crate::document::Id;

mod carriage;
mod consignment;
mod gateway;
mod stock;
mod store;

pub use carriage::{
    Ban, Capital, Carriage, Charge, Crew, Direction, Handling, Hours, LegKind, Legs, Load, Mode,
    Serve, TransitLoss,
};
pub use consignment::{
    Carrier, ConsignedQuantity, Consignment, Depot, DepotPurchase, Destination, Origin, Target,
};
pub use gateway::{
    Capacity, Closure, DatedPrice, Delay, GatewayKind, Offer, OutsideGood, OutsideMarket,
    OutsidePrice, Passage, PaymentTerms, TradeCap,
};
pub use stock::{
    Channel, Keep, Owner, Purchase, Release, Reserve, StockPrice, StockRule, Stockholding,
};
pub use store::{Attachment, Custody, Rent, StoreKind, StoreLoss};

/// The most groups of goods a ruleset declares, which is the most markets a household is
/// assigned.
pub const MAX_GROUPS: usize = 8;

/// The most kinds of leg that a ruleset declares, so that the position of one fits in 16 bits.
pub const MAX_LEG_KINDS: usize = 1 << 16;

/// The section's groups of goods, forms of market (M17), price rules (M18), stockholding rules
/// (M19), kinds of store (M20), carriage (M21), kinds of route leg (M22), kinds of gateway and
/// outside markets (M23), and consignments (M24).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MarketsSection {
    /// The groups of goods: a household is assigned one market for each, and a store loses
    /// each at its own rate. Every good but a flow good is in exactly one.
    pub groups: Declarations<Group>,
    /// The forms of market (M17).
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub forms: Declarations<Form>,
    /// The parameters of the market rule (M18) that every good priced by it shares, unless its
    /// own rule gives others.
    pub market_rule: MarketRule,
    /// The price rule (M18) of every good but a flow good and the money good, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prices: Vec<PriceRule>,
    /// The stockholding rules (M19).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stockholding: Option<Stockholding>,
    /// The kinds of store (M20).
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub stores: Declarations<StoreKind>,
    /// Carriage (M21): the walking speed and the modes of carriage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carriage: Option<Carriage>,
    /// The kinds of route leg (M22), which street segments carry too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legs: Option<Legs>,
    /// The kinds of gateway (M23), of which each gateway of the city document is one.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub gateways: Declarations<GatewayKind>,
    /// The outside markets (M23), which the scenario binds to gateways.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub outside_markets: Declarations<OutsideMarket>,
    /// The consignments (M24).
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub consignments: Declarations<Consignment>,
}

/// A group of goods.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Group {
    /// The group's identifier.
    pub id: Id,
    /// Its goods, at least one, none a flow good and none in another group.
    pub goods: Vec<Id>,
}

impl Declared for Group {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A form of market (M17): a market place held on stated days, or standing retail frontage open
/// every day.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Form {
    /// The form's identifier.
    pub id: Id,
    /// The mark (M1) on whose days a market of the form is held, often a slot that each
    /// settlement fills with its own market day. Absent, it is open every day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days: Option<Id>,
    /// Whether it trades after dark as well as by daylight; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub after_dark: bool,
    /// The kinds of work (M55) at which a market of the form is held, at least one, each given once
    /// and at no other form. Every such work of a settlement is a market of the form. Absent, a run
    /// holds no market of the form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub places: Option<Vec<Id>>,
    /// The groups of goods sold there, at least one, each given once.
    pub groups: Vec<Id>,
    /// The goods that may be sold, in the jurisdiction of an actor of a kind, only at markets of
    /// the form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sale_only: Option<SaleOnly>,
    /// Whether the rural units of the district a market of the form serves must bring their
    /// surplus of the goods it sells to it; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub compulsory: bool,
    /// What else a buyer may pay in besides money, as the settlement of an obligation in money.
    /// Absent, buyers pay in money.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settlement: Option<Switched<Settlement>>,
}

impl Declared for Form {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The sale-only rule of a form of market.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SaleOnly {
    /// The kind of actor (M35) in whose jurisdiction the rule holds.
    pub actor_kind: Id,
    /// The goods it holds for, each given once and each sold at the form. Absent, every good the
    /// form sells.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goods: Vec<Id>,
}

/// The parameters of the market rule, the design's damped daily step of the price toward the
/// level at which the city's supply meets a target.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MarketRule {
    /// The share of the gap between supply and the target, as a share of the target, by which
    /// the price moves in a day, in thousandths, from 1 to 1000.
    pub damping: Number<u32>,
    /// The largest move of the price in a day, in thousandths of the price, from 1 to 999.
    pub step: Number<u32>,
    /// For a good that a crop yields, the days of usual demand held over beyond the next
    /// harvest, which with the days to that harvest make the target.
    pub carry_over: Number<u32>,
    /// For any other good, the days of usual demand that make the target, at least 1.
    pub days: Number<u32>,
}

/// The price rule of a good (M18).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PriceRule {
    /// The good, which is neither a flow good nor the money good.
    pub good: Id,
    /// The reference price: the starting price, and the base of thresholds and of a bound given
    /// as a multiple.
    pub reference: UnitPrice,
    /// How the price is set. Absent, by the market rule with the section's parameters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<Rule>,
    /// The ceilings and floors that actors may set on the price, for a good priced by the market
    /// or derived rule.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bounds: Vec<Bound>,
}

/// How a good's price is set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Rule {
    /// The market rule, with any of the section's parameters replaced.
    Market {
        /// The damping, in thousandths, from 1 to 1000. Absent, the section's.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        damping: Option<Number<u32>>,
        /// The largest step in a day, in thousandths, from 1 to 999. Absent, the section's.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        step: Option<Number<u32>>,
        /// The carry-over in days, for a good that a crop yields. Absent, the section's.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        carry_over: Option<Number<u32>>,
        /// The days of usual demand, at least 1, for any other good. Absent, the section's.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        days: Option<Number<u32>>,
    },
    /// The cost of the inputs of a recipe at the day's prices, with an allowance, over the
    /// recipe's output of the good.
    Derived {
        /// The recipe (M13), which makes the good from at least one input.
        recipe: Id,
        /// The allowance for each unit of some inputs, each an input of the recipe given once.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        allowances: Vec<Allowance>,
    },
    /// The price that the actor with a monopoly of the good (M44) posts.
    Posted {},
}

/// The allowance a maker is paid for each unit of an input of a derived price.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Allowance {
    /// The input.
    pub good: Id,
    /// The allowance for each unit of it.
    pub price: UnitPrice,
}

/// A ceiling or floor on a good's price, set by an actor in its jurisdiction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Bound {
    /// The switch values under which it is in force; absent, it always is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// Whether it is a ceiling or a floor.
    pub bound: BoundKind,
    /// The price it holds the market price to.
    pub limit: Limit,
    /// The kind of actor (M35) that sets it.
    pub actor_kind: Id,
    /// For a ceiling, what the actor pays the seller for each unit sold under it. Absent,
    /// nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compensation: Option<UnitPrice>,
}

/// Whether a bound is a ceiling or a floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum BoundKind {
    /// The price may not rise above it.
    Ceiling,
    /// The price may not fall below it.
    Floor,
}

/// The price at which a bound holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Limit {
    /// A multiple of the reference price.
    Multiple {
        /// The multiple in thousandths, from 1 to 1,000,000.
        factor: Number<u32>,
    },
    /// A price.
    Sum {
        /// The price.
        price: UnitPrice,
    },
}

impl MarketsSection {
    /// The declared form of market `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No form of market is declared with the identifier `id`.
    pub fn form(&self, id: &Id, field: &str) -> Result<&Form, FieldError> {
        self.forms
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no form of market `{id}`")))
    }

    /// The group that holds the good `good`, if any does.
    #[must_use]
    pub fn group_of(&self, good: &Id) -> Option<&Group> {
        self.groups.iter().find(|group| group.goods.contains(good))
    }

    /// Whether a market of the form `form` sells the good `good`.
    #[must_use]
    pub fn sells(&self, form: &Form, good: &Id) -> bool {
        self.group_of(good)
            .is_some_and(|group| form.groups.contains(&group.id))
    }

    /// Checks the section against the sections before it: the calendar, whose marks are market
    /// days and seasons, the switches, the money good and rate tables of the section of money,
    /// the goods, and the recipes, crops, weather regions and crop groups of the section of
    /// production.
    ///
    /// # Errors
    ///
    /// The first field found, in the order groups, forms, market rule, prices, stockholding,
    /// stores, carriage, legs, gateways, outside markets, consignments, and then the stockholding
    /// rules' trade and consignments, that breaks a rule, with its path from the top of the file.
    pub fn validate(
        &self,
        context: &TermsContext<'_>,
        production: &ProductionSection,
    ) -> Result<(), FieldError> {
        self.check_groups(context.goods)?;
        for form in &self.forms {
            self.check_form(form, context)
                .map_err(|error| error.within(&format!("forms[{}]", form.id)))?;
        }
        check_market_rule(&self.market_rule).map_err(|error| error.within("market_rule"))?;
        self.check_prices(context, production)?;
        let money_good = context.money.money_good.as_ref().map(|money| &money.good);
        let stock_context = stock::StockContext {
            switches: context.switches,
            goods: context.goods,
            money_good,
            production,
        };
        if let Some(stockholding) = &self.stockholding {
            self.check_stockholding(stockholding, &stock_context)
                .map_err(|error| error.within("stockholding"))?;
        }
        self.check_stores()?;
        if let Some(carriage) = &self.carriage {
            let carriage_context = carriage::CarriageContext {
                switches: context.switches,
                goods: context.goods,
            };
            self.check_carriage(carriage, &carriage_context)
                .map_err(|error| error.within("carriage"))?;
        }
        if let Some(legs) = &self.legs {
            self.check_legs(legs, context.calendar)
                .map_err(|error| error.within("legs"))?;
        }
        let trade_context = gateway::TradeContext {
            calendar: context.calendar,
            switches: context.switches,
            goods: context.goods,
            money_good,
            production,
        };
        self.check_gateways(&trade_context)?;
        self.check_outside_markets(&trade_context)?;
        self.check_consignments(&trade_context)?;
        if let Some(stockholding) = &self.stockholding {
            self.check_trade(stockholding, &stock_context)
                .map_err(|error| error.within("stockholding"))?;
        }
        Ok(())
    }

    /// Resolves the classes (M27) that the section names against the section of society: the
    /// classes whose dwellings hold a kind of store, and the classes that own under a
    /// stockholding rule.
    ///
    /// # Errors
    ///
    /// The first class that is not declared, with its path from the top of the file.
    pub fn resolve_society(&self, society: &SocietySection) -> Result<(), FieldError> {
        if let Some(stockholding) = &self.stockholding {
            for rule in &stockholding.rules {
                if let Owner::Class { class } = &rule.owner {
                    society.class(
                        class,
                        &format!("stockholding.rules[{}].owner.class", rule.id),
                    )?;
                }
            }
        }
        for store in &self.stores {
            for (at, attachment) in store.attached.iter().enumerate() {
                if let Attachment::Dwelling { classes } = attachment {
                    for (index, class) in classes.iter().enumerate() {
                        society.class(
                            class,
                            &format!("stores[{}].attached[{at}].classes[{index}]", store.id),
                        )?;
                    }
                }
            }
        }
        Ok(())
    }

    fn check_groups(&self, goods: &GoodsSection) -> Result<(), FieldError> {
        if self.groups.len() > MAX_GROUPS {
            return Err(FieldError::new(
                "groups",
                format!(
                    "there are {} groups of goods, and a ruleset declares at most {MAX_GROUPS}",
                    self.groups.len()
                ),
            ));
        }
        let mut grouped: BTreeMap<&Id, &Id> = BTreeMap::new();
        for group in &self.groups {
            let within = |error: FieldError| error.within(&format!("groups[{}]", group.id));
            if group.goods.is_empty() {
                return Err(within(FieldError::new("goods", "the group has no good")));
            }
            for (at, id) in group.goods.iter().enumerate() {
                let field = format!("goods[{at}]");
                let good = goods.good(id, &field).map_err(within)?;
                if good.is_flow() {
                    return Err(within(FieldError::new(
                        field,
                        format!(
                            "`{id}` is a flow good, which is never stocked or sold at a market"
                        ),
                    )));
                }
                if let Some(earlier) = grouped.insert(id, &group.id) {
                    let message = if *earlier == group.id {
                        format!("`{id}` is given twice")
                    } else {
                        format!("`{id}` is already in the group `{earlier}`")
                    };
                    return Err(within(FieldError::new(field, message)));
                }
            }
        }
        if let Some(good) = goods
            .goods
            .iter()
            .find(|good| !good.is_flow() && !grouped.contains_key(&good.id))
        {
            return Err(FieldError::new(
                "groups",
                format!("the good `{}` is in no group", good.id),
            ));
        }
        Ok(())
    }

    /// Checks the places of `form`, none of which is a place of a form before it.
    fn check_places(&self, form: &Form, places: &[Id]) -> Result<(), FieldError> {
        if places.is_empty() {
            return Err(FieldError::new(
                "places",
                "the form is held at no kind of work",
            ));
        }
        check_unique(places, "places")?;
        let earlier = || self.forms.iter().take_while(|other| other.id != form.id);
        for (at, place) in places.iter().enumerate() {
            let has = |other: &&Form| other.places.iter().flatten().any(|had| had == place);
            if let Some(other) = earlier().find(has) {
                return Err(FieldError::new(
                    format!("places[{at}]"),
                    format!("`{place}` is already a place of the form `{}`", other.id),
                ));
            }
        }
        Ok(())
    }

    fn check_form(&self, form: &Form, context: &TermsContext<'_>) -> Result<(), FieldError> {
        if let Some(days) = &form.days
            && context.calendar.marks.get(days.as_str()).is_none()
        {
            return Err(FieldError::new(
                "days",
                format!("there is no mark `{days}`"),
            ));
        }
        if let Some(places) = &form.places {
            self.check_places(form, places)?;
        }
        if form.groups.is_empty() {
            return Err(FieldError::new(
                "groups",
                "the form sells no group of goods",
            ));
        }
        check_unique(&form.groups, "groups")?;
        for (at, group) in form.groups.iter().enumerate() {
            if self.groups.get(group.as_str()).is_none() {
                return Err(FieldError::new(
                    format!("groups[{at}]"),
                    format!("there is no group of goods `{group}`"),
                ));
            }
        }
        if let Some(sale_only) = &form.sale_only {
            check_unique(&sale_only.goods, "goods").map_err(|error| error.within("sale_only"))?;
            for (at, good) in sale_only.goods.iter().enumerate() {
                let field = format!("sale_only.goods[{at}]");
                context.goods.good(good, &field)?;
                if !self.sells(form, good) {
                    return Err(FieldError::new(
                        field,
                        format!("the form does not sell `{good}`"),
                    ));
                }
            }
        }
        if let Some(settlement) = &form.settlement {
            settlement
                .check(context.switches, |settlement| {
                    check_settlement(settlement, &[&Denomination::Money {}], context)
                })
                .map_err(|error| error.within("settlement"))?;
        }
        Ok(())
    }

    fn check_prices(
        &self,
        context: &TermsContext<'_>,
        production: &ProductionSection,
    ) -> Result<(), FieldError> {
        let money_good = context.money.money_good.as_ref().map(|money| &money.good);
        let mut priced = BTreeSet::new();
        for (at, price) in self.prices.iter().enumerate() {
            let within = |error: FieldError| error.within(&format!("prices[{at}]"));
            let good = context.goods.good(&price.good, "good").map_err(within)?;
            if good.is_flow() {
                return Err(within(FieldError::new(
                    "good",
                    format!(
                        "`{}` is a flow good, which has a fee but no market price",
                        good.id
                    ),
                )));
            }
            if Some(&good.id) == money_good {
                return Err(within(FieldError::new(
                    "good",
                    format!(
                        "`{}` is the money good, whose price is its par (M5)",
                        good.id
                    ),
                )));
            }
            if !priced.insert(&good.id) {
                return Err(within(FieldError::new(
                    "good",
                    format!("`{}` has an earlier price", good.id),
                )));
            }
            check_price(price, context, production).map_err(within)?;
        }
        if let Some(good) = context.goods.goods.iter().find(|good| {
            !good.is_flow() && Some(&good.id) != money_good && !priced.contains(&good.id)
        }) {
            return Err(FieldError::new(
                "prices",
                format!("the good `{}` has no price", good.id),
            ));
        }
        self.check_derived_loops(production)
    }

    /// Refuses a derived price that depends on itself, directly or through the derived prices of
    /// its inputs. If prices do so in several loops, the error names one of them, always the same one
    /// for the same ruleset.
    fn check_derived_loops(&self, production: &ProductionSection) -> Result<(), FieldError> {
        let derived = self.prices.iter().enumerate().filter_map(|(at, price)| {
            let Some(Rule::Derived { recipe, .. }) = &price.rule else {
                return None;
            };
            Some((at, &price.good, production.recipes.get(recipe.as_str())?))
        });
        let derived: Vec<_> = derived.collect();
        let positions = derived.iter().enumerate();
        let positions: BTreeMap<&Id, usize> = positions
            .map(|(position, (_, good, _))| (*good, position))
            .collect();
        // The derived prices that each reads: those of the inputs of its recipe.
        let references = derived.iter().map(|(_, _, recipe)| {
            let inputs = recipe.inputs.iter();
            inputs
                .filter_map(|input| positions.get(&input.good).copied())
                .collect()
        });
        let references: Vec<Vec<usize>> = references.collect();
        let Err(found) = longest_chains(&references) else {
            return Ok(());
        };
        let chain = found.iter().chain(&found[..1]);
        let chain: Vec<_> = chain
            .map(|&position| format!("`{}`", derived[position].1))
            .collect();
        Err(FieldError::new(
            format!("prices[{}].rule.recipe", derived[found[0]].0),
            format!("the price is derived from itself: {}", chain.join(" from ")),
        ))
    }

    /// Resolves the forms of market, kinds of leg and kinds of gateway that the restrictions of
    /// `goods.json` name: each is declared, and each form sells every good the restriction
    /// concerns.
    ///
    /// # Errors
    ///
    /// The first form, kind of leg or kind of gateway that is not declared, or form that does not
    /// sell a good of its restriction, with its path from the top of `goods.json`.
    pub fn resolve_goods(&self, goods: &GoodsSection) -> Result<(), FieldError> {
        for restriction in &goods.restrictions {
            let within =
                |error: FieldError| error.within(&format!("restrictions[{}]", restriction.id));
            match &restriction.place {
                Place::Market { form } => {
                    self.check_restricted_form(restriction, form, "place.form")
                        .map_err(within)?;
                }
                Place::Leg { leg_kind } => {
                    self.leg_kind(leg_kind, "place.leg_kind").map_err(within)?;
                }
                Place::Gateway { gateway } => {
                    self.gateway_kind(gateway, "place.gateway")
                        .map_err(within)?;
                }
                Place::Jurisdiction { .. } => {}
            }
            if let Others::Market { form } = &restriction.others {
                self.check_restricted_form(restriction, form, "others.form")
                    .map_err(within)?;
            }
        }
        Ok(())
    }

    fn check_restricted_form(
        &self,
        restriction: &Restriction,
        form: &Id,
        field: &str,
    ) -> Result<(), FieldError> {
        let declared = self.form(form, field)?;
        if let Some(good) = restriction
            .goods
            .iter()
            .find(|good| !self.sells(declared, good))
        {
            return Err(FieldError::new(
                field,
                format!("the form of market `{form}` does not sell `{good}`"),
            ));
        }
        Ok(())
    }
}

/// Checks a share in thousandths from 1 to 1000.
fn check_share(number: &Number<u32>, what: &str) -> Result<(), FieldError> {
    at_least_one(number, what)?;
    at_most(number, 1000, "a share in thousandths")
}

/// Checks the largest step of a price in a day, from 1 to 999 thousandths, so that a step down
/// never takes the price to nothing.
fn check_step(step: &Number<u32>) -> Result<(), FieldError> {
    at_least_one(step, "the largest step")?;
    if step.get() >= 1000 {
        return Err(FieldError::new(
            "",
            format!(
                "{} is too large for the largest step, which is at most 999 thousandths, so that \
                 a step down never takes the price to nothing",
                step.get()
            ),
        ));
    }
    Ok(())
}

fn check_market_rule(rule: &MarketRule) -> Result<(), FieldError> {
    check_share(&rule.damping, "the damping").map_err(|error| error.within("damping"))?;
    check_step(&rule.step).map_err(|error| error.within("step"))?;
    at_least_one(&rule.days, "a number of days of demand").map_err(|error| error.within("days"))
}

/// Checks a good's price: its reference price, its rule and its bounds.
fn check_price(
    price: &PriceRule,
    context: &TermsContext<'_>,
    production: &ProductionSection,
) -> Result<(), FieldError> {
    price
        .reference
        .check()
        .map_err(|error| error.within("reference"))?;
    let harvested = production
        .crops
        .iter()
        .any(|crop| crop.outputs.iter().any(|output| output.good == price.good));
    match &price.rule {
        None => {}
        Some(Rule::Market {
            damping,
            step,
            carry_over,
            days,
        }) => {
            if let Some(damping) = damping {
                check_share(damping, "the damping")
                    .map_err(|error| error.within("rule.damping"))?;
            }
            if let Some(step) = step {
                check_step(step).map_err(|error| error.within("rule.step"))?;
            }
            if carry_over.is_some() && !harvested {
                return Err(FieldError::new(
                    "rule.carry_over",
                    format!(
                        "no crop yields `{}`, so its target is days of demand, not a carry-over \
                         past the harvest",
                        price.good
                    ),
                ));
            }
            if let Some(days) = days {
                if harvested {
                    return Err(FieldError::new(
                        "rule.days",
                        format!(
                            "a crop yields `{}`, so its target is the days to its next harvest \
                             and a carry-over, not days of demand",
                            price.good
                        ),
                    ));
                }
                at_least_one(days, "a number of days of demand")
                    .map_err(|error| error.within("rule.days"))?;
            }
        }
        Some(Rule::Derived { recipe, allowances }) => {
            check_derived(&price.good, recipe, allowances, context.goods, production)
                .map_err(|error| error.within("rule"))?;
        }
        Some(Rule::Posted {}) if !price.bounds.is_empty() => {
            return Err(FieldError::new(
                "bounds",
                "a posted price is the monopolist's to set, so no actor bounds it",
            ));
        }
        Some(Rule::Posted {}) => {}
    }
    for (at, bound) in price.bounds.iter().enumerate() {
        check_bound(bound, &price.reference, context)
            .map_err(|error| error.within(&format!("bounds[{at}]")))?;
    }
    Ok(())
}

fn check_derived(
    good: &Id,
    recipe: &Id,
    allowances: &[Allowance],
    goods: &GoodsSection,
    production: &ProductionSection,
) -> Result<(), FieldError> {
    let declared = production.recipe(recipe, "recipe")?;
    if !declared.outputs.iter().any(|output| output.good == *good) {
        return Err(FieldError::new(
            "recipe",
            format!("the recipe `{recipe}` does not make `{good}`"),
        ));
    }
    if declared.inputs.is_empty() {
        return Err(FieldError::new(
            "recipe",
            format!(
                "the recipe `{recipe}` has no input, so there is no cost to derive a price from"
            ),
        ));
    }
    for (at, allowance) in allowances.iter().enumerate() {
        let field = format!("allowances[{at}]");
        if !declared
            .inputs
            .iter()
            .any(|input| input.good == allowance.good)
        {
            return Err(FieldError::new(
                format!("{field}.good"),
                format!(
                    "`{}` is not an input of the recipe `{recipe}`",
                    allowance.good
                ),
            ));
        }
        if allowances[..at]
            .iter()
            .any(|earlier| earlier.good == allowance.good)
        {
            return Err(FieldError::new(
                format!("{field}.good"),
                format!("`{}` has an earlier allowance", allowance.good),
            ));
        }
        allowance
            .price
            .check()
            .map_err(|error| error.within(&format!("{field}.price")))?;
    }
    let costless = declared.inputs.iter().all(|input| {
        goods
            .goods
            .get(input.good.as_str())
            .is_some_and(Good::is_flow)
    });
    if costless && allowances.is_empty() {
        return Err(FieldError::new(
            "recipe",
            format!(
                "every input of the recipe `{recipe}` is a flow good, which counts at nothing, \
                 and there is no allowance, so the price would be nothing"
            ),
        ));
    }
    Ok(())
}

/// Checks a price given as a multiple of the reference price or as a sum.
fn check_limit(limit: &Limit, reference: &UnitPrice) -> Result<(), FieldError> {
    match limit {
        Limit::Multiple { factor } => {
            check_multiple(factor, reference).map_err(|error| error.within("factor"))
        }
        Limit::Sum { price } => price.check().map_err(|error| error.within("price")),
    }
}

/// Checks a multiple of the reference price `reference`, in thousandths: from 1 to 1,000,000, and
/// a price the simulation holds.
fn check_multiple(factor: &Number<u32>, reference: &UnitPrice) -> Result<(), FieldError> {
    check_factor(factor)?;
    let factor = factor.get();
    let fits = if factor >= 1000 {
        reference.raised_fits(factor - 1000)
    } else {
        reference.lowered_fits(1000 - factor)
    };
    if !fits {
        return Err(FieldError::new(
            "",
            format!(
                "{factor} thousandths of the reference price is not a price the simulation \
                 holds: it is 2^31 base units or more for an item, or rounds to nothing for a \
                 thousandth of a unit"
            ),
        ));
    }
    Ok(())
}

fn check_bound(
    bound: &Bound,
    reference: &UnitPrice,
    context: &TermsContext<'_>,
) -> Result<(), FieldError> {
    check_when(bound.when.as_ref(), context.switches)?;
    check_limit(&bound.limit, reference).map_err(|error| error.within("limit"))?;
    if let Some(compensation) = &bound.compensation {
        if bound.bound == BoundKind::Floor {
            return Err(FieldError::new(
                "compensation",
                "only a ceiling is compensated, for each unit sold under it",
            ));
        }
        compensation
            .check()
            .map_err(|error| error.within("compensation"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
