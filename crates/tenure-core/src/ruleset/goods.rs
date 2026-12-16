//! Goods (mechanisms M9 to M12): the goods a ruleset declares, flow goods among them, the needs
//! that several goods can fill, and the restrictions that reserve an act concerning a good to
//! some. `docs/specs/ruleset.md` specifies the encoding.
//!
//! A good is measured in an SI unit and held in thousandths of it, or counted in whole items
//! ([`crate::fixed::Quantity`]). Its unit, like the money of account, fixes an account, so no
//! field of a good depends on a switch except the fee of a flow good.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::calendar::{Calendar, Date, DatedDay, check_unique};
use super::mechanisms::{Declarations, Declared};
use super::money::UnitPrice;
use super::number::Number;
use super::ordered::{check_uncovered, covers};
use super::switch::{SwitchCondition, Switched, Switches, at_most, check_when};
use crate::document::Id;
use crate::fixed::{Money, Quantity};

/// The most goods a ruleset declares, flow goods included.
pub const MAX_GOODS: usize = 100;

/// The section's goods (M9 and M10), needs (M11) and restrictions (M12).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GoodsSection {
    /// The goods (M9), flow goods (M10) among them.
    pub goods: Declarations<Good>,
    /// The needs (M11), each filled by any of several goods.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub needs: Declarations<Need>,
    /// The restrictions (M12), each reserving an act concerning goods to those it favours.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub restrictions: Declarations<Restriction>,
}

/// A kind of thing held in stocks, or for a flow good a daily capacity that is never stocked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Good {
    /// The good's identifier.
    pub id: Id,
    /// The unit it is measured or counted in.
    pub unit: Unit,
    /// The chargeable mass of one unit in grams, on which carriage is charged: its mass, or more
    /// for a bulky good. Every good that can be carried has one: every good but a flow good that
    /// carriers do not take.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mass: Option<Number<u32>>,
    /// The share lost in a household's store. Absent, none is lost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keeping: Option<Loss>,
    /// The share of a durable lost in use. Absent, none is lost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wear: Option<Loss>,
    /// For livestock, which is counted by head and walks to market: its fodder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub livestock: Option<Livestock>,
    /// Whether it can serve as an unconsumed input of a recipe or of carriage, as draught
    /// animals, ploughs and boats do; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub capital: bool,
    /// The period's measures of the good, for reading sources and printing reports.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub measures: Declarations<Measure>,
    /// For a flow good (M10), which exists only as a daily capacity: its parameters. Absent, the
    /// good is stocked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flow: Option<Flow>,
}

impl Declared for Good {
    fn id(&self) -> &Id {
        &self.id
    }
}

impl Good {
    /// Whether the good is a flow good.
    #[must_use]
    pub fn is_flow(&self) -> bool {
        self.flow.is_some()
    }

    /// Whether carriers can take the good: every stocked good, and a flow good they may sell on.
    #[must_use]
    pub fn is_carried(&self) -> bool {
        self.flow.as_ref().is_none_or(|flow| flow.carried)
    }
}

/// The unit of a good: an SI unit, held in thousandths, or a count of whole items. In JSON an SI
/// unit is its name, and a count is an object naming the item, as `{"count": "head"}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum Unit {
    /// The kilogram.
    Kilogram,
    /// The litre.
    Litre,
    /// The cubic metre.
    CubicMetre,
    /// The metre.
    Metre,
    /// The square metre.
    SquareMetre,
    /// Whole items, named by what one is, such as a piece, a head, a pair or a tonne of burden.
    Count(Id),
}

impl Unit {
    /// Whether the good is counted in whole items rather than measured in thousandths.
    #[must_use]
    pub fn is_counted(&self) -> bool {
        matches!(self, Self::Count(_))
    }
}

/// A share lost over a number of days, as spoilage in store or wear in use.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Loss {
    /// The share lost, in thousandths, from 1 to 1000.
    pub share: Number<u32>,
    /// The days over which it is lost, at least 1.
    pub days: Number<u32>,
}

/// What a head of livestock eats.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Livestock {
    /// The fodder a head needs each day when there is no grazing.
    pub fodder: Fodder,
}

/// The fodder a head of livestock needs each day.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fodder {
    /// The need (M11) its fodder fills.
    pub need: Id,
    /// The amount of the need a head takes each day, in thousandths of a unit of the need, at
    /// least 1.
    pub per_day: Number<Quantity>,
}

/// A period's measure of a good.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Measure {
    /// The measure's identifier, such as `bushel`.
    pub id: Id,
    /// The amount of the good in one measure, in thousandths of its SI unit or in items, at
    /// least 1.
    pub quantity: Number<Quantity>,
}

impl Declared for Measure {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The parameters of a flow good (M10). Its capacity is a parameter of the facility, building
/// type or water network that provides it, or for a service the days of its practitioners.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Flow {
    /// What a user pays for each unit: the first row that matches the user applies, and a user
    /// whom no row matches pays nothing. Absent, the good is free.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fee: Option<Switched<Vec<FeeRow>>>,
    /// Whether carriers may take it and sell it on; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub carried: bool,
    /// Whether a cistern may hold it as a stock; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub cistern: bool,
}

/// A row of the fee of a flow good.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FeeRow {
    /// The classes (M27) of user it applies to, each given once. Absent, it applies to every
    /// class.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<Id>,
    /// The needs (M11) on whose occasion it applies, each given once and each with the good as a
    /// member. Absent, it applies whatever the need.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<Id>,
    /// The price of a unit. Absent, those the row matches pay nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<UnitPrice>,
}

/// A named need that any of several goods can fill, each at an equivalence. Amounts of a need are
/// in thousandths of a unit of the need.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Need {
    /// The need's identifier.
    pub id: Id,
    /// The goods that fill it, at least one, in the order of preference of every class without
    /// an order of its own.
    pub members: Vec<Member>,
    /// Orders of preference for some classes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub preferences: Vec<Preference>,
}

impl Declared for Need {
    fn id(&self) -> &Id {
        &self.id
    }
}

impl Need {
    /// Whether `good` is a member of the need.
    #[must_use]
    pub fn has_member(&self, good: &Id) -> bool {
        self.members.iter().any(|member| member.good == *good)
    }
}

/// A good that fills a need.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Member {
    /// The good.
    pub good: Id,
    /// The amount of the good that fills one unit of the need, in thousandths of its SI unit or
    /// in items, at least 1.
    pub quantity: Number<Quantity>,
    /// The marks on which the good may not fill the need, and for whom.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub forbidden: Vec<Forbidden>,
}

/// A mark on which a member of a need is forbidden.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Forbidden {
    /// The mark (M1).
    pub mark: Id,
    /// The statuses (M25) to which it is forbidden, each given once. Absent, it is forbidden to
    /// everyone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<Id>,
}

/// The order in which households of some classes prefer the members of a need.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Preference {
    /// The classes (M27), at least one, none in an earlier preference of the need.
    pub classes: Vec<Id>,
    /// Every member's good, once each, most preferred first.
    pub order: Vec<Id>,
}

/// A rule that reserves an act concerning goods to those it favours, at a place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Restriction {
    /// The restriction's identifier.
    pub id: Id,
    /// The switch values under which it is in force; absent, it always is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The first day it is in force. Absent, it is in force from the start of any run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_date: Option<Date>,
    /// The last day it is in force. Absent, it stays in force.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_date: Option<Date>,
    /// The goods it concerns, at least one, each given once.
    pub goods: Vec<Id>,
    /// The act it reserves.
    pub act: Act,
    /// Where it applies.
    pub place: Place,
    /// Those to whom the act is reserved, at least one, each given once.
    pub favoured: Vec<Favoured>,
    /// What others may do.
    pub others: Others,
    /// The share of others that comply, in thousandths, at most 1000; 1000 if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compliance: Option<Number<u32>>,
    /// The factor on the price, in thousandths, at least 1 and not 1000, at which the demand of
    /// those who do not comply is met from ordinary supply. Given if and only if the compliance is
    /// below 1000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leak_factor: Option<Number<u32>>,
    /// Whether goods received as awards and gifts are exempt; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub gifts_exempt: bool,
    /// The labour obligation (M33) that goes with the privilege.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duty: Option<Id>,
}

impl Declared for Restriction {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// An act concerning a good that a restriction may reserve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Act {
    /// Buying it.
    Buy,
    /// Holding it.
    Hold,
    /// Using it.
    Use,
    /// Making it.
    Make,
    /// Selling it at retail.
    SellRetail,
    /// Buying it to sell again.
    BuyToResell,
    /// Carrying it on a stretch of route.
    Carry,
    /// Taking it through a gateway.
    CrossGateway,
}

impl Act {
    /// Whether the act is done at a market.
    fn at_market(self) -> bool {
        matches!(self, Self::Buy | Self::SellRetail | Self::BuyToResell)
    }
}

/// Where a restriction applies.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Place {
    /// The jurisdiction of each actor of a kind (M35).
    Jurisdiction {
        /// The kind of actor.
        actor_kind: Id,
    },
    /// Markets of a form (M17).
    Market {
        /// The form of market.
        form: Id,
    },
    /// Legs of a kind (M22).
    Leg {
        /// The kind of leg.
        leg_kind: Id,
    },
    /// A gateway (M23).
    Gateway {
        /// The gateway.
        gateway: Id,
    },
}

/// Those a restriction favours.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Favoured {
    /// Persons of a status (M25).
    Status {
        /// The status.
        status: Id,
    },
    /// Households of a class (M27).
    Class {
        /// The class.
        class: Id,
    },
    /// The members of a body of a kind of actor (M35).
    Members {
        /// The kind of actor.
        actor_kind: Id,
    },
}

/// What those a restriction does not favour may do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Others {
    /// Nothing: they are shut out.
    ShutOut {},
    /// The act, only at markets of a form (M17).
    Market {
        /// The form of market.
        form: Id,
    },
    /// Selling only wholesale, to those the restriction favours.
    Wholesale {},
    /// The act, for a fee: on each sale for buying, selling at retail and buying to resell, and
    /// on each shipment for carrying and crossing a gateway.
    Fee {
        /// The fee.
        fee: Fee,
        /// Who receives it.
        payee: Payee,
    },
}

/// The fee by which others are admitted to a restricted act.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Fee {
    /// A share of the goods' value at the city's price.
    Share {
        /// The share in thousandths, from 1 to 1000.
        share: Number<u32>,
    },
    /// A sum for each load of a shipment.
    Load {
        /// The sum, at least 1 base unit.
        money: Number<Money>,
    },
}

/// The fund that receives a fee.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Payee {
    /// The kind of actor (M35).
    pub actor_kind: Id,
    /// The kind of fund (M37) of that actor.
    pub fund: Id,
}

pub(super) fn is_false(value: &bool) -> bool {
    !*value
}

/// Checks that a count is at least 1, as `what` must be.
pub(super) fn at_least_one(number: &Number<u32>, what: &str) -> Result<(), FieldError> {
    if number.get() == 0 {
        return Err(FieldError::new("", format!("{what} is at least 1")));
    }
    Ok(())
}

/// Checks that a quantity is at least 1, as `what` must be.
pub(super) fn positive_quantity(number: &Number<Quantity>, what: &str) -> Result<(), FieldError> {
    let value = number.get().0;
    if value < 1 {
        return Err(FieldError::new(
            "",
            format!("{what} is at least 1, not {value}"),
        ));
    }
    Ok(())
}

impl GoodsSection {
    /// The declared good `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No good is declared with the identifier `id`.
    pub fn good(&self, id: &Id, field: &str) -> Result<&Good, FieldError> {
        self.goods
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no good `{id}`")))
    }

    /// Checks the section against the calendar, whose marks its needs name, and the ruleset's
    /// switches.
    ///
    /// # Errors
    ///
    /// The first field found, in the order goods, needs, restrictions, that breaks a rule, with
    /// its path from the top of the file.
    pub fn validate(&self, calendar: &Calendar, switches: &Switches) -> Result<(), FieldError> {
        if self.goods.len() > MAX_GOODS {
            return Err(FieldError::new(
                "goods",
                format!(
                    "there are {} goods, and a ruleset declares at most {MAX_GOODS}, flow goods \
                     included",
                    self.goods.len()
                ),
            ));
        }
        for good in &self.goods {
            self.check_good(good, switches)
                .map_err(|error| error.within(&format!("goods[{}]", good.id)))?;
        }
        for need in &self.needs {
            self.check_need(need, calendar)
                .map_err(|error| error.within(&format!("needs[{}]", need.id)))?;
        }
        for restriction in &self.restrictions {
            self.check_restriction(restriction, calendar, switches)
                .map_err(|error| error.within(&format!("restrictions[{}]", restriction.id)))?;
        }
        Ok(())
    }

    fn check_good(&self, good: &Good, switches: &Switches) -> Result<(), FieldError> {
        match (&good.mass, good.is_carried()) {
            (None, true) => {
                return Err(FieldError::new(
                    "mass",
                    "a good that can be carried has a chargeable mass",
                ));
            }
            (Some(_), false) => {
                return Err(FieldError::new(
                    "mass",
                    "a flow good that carriers do not take has no chargeable mass",
                ));
            }
            (Some(mass), true) => {
                at_least_one(mass, "a chargeable mass").map_err(|error| error.within("mass"))?;
                if good.unit == Unit::Kilogram && mass.get() < 1000 {
                    return Err(FieldError::new(
                        "mass",
                        format!(
                            "{} grams is less than the kilogram it is the chargeable mass of",
                            mass.get()
                        ),
                    ));
                }
            }
            (None, false) => {}
        }
        if let Some(keeping) = &good.keeping {
            if good.flow.as_ref().is_some_and(|flow| !flow.cistern) {
                return Err(FieldError::new(
                    "keeping",
                    "a flow good that no cistern holds is never stocked, so nothing is lost in \
                     store",
                ));
            }
            check_loss(keeping).map_err(|error| error.within("keeping"))?;
        }
        if let Some(wear) = &good.wear {
            if good.is_flow() {
                return Err(FieldError::new(
                    "wear",
                    "a flow good is used the day it is taken, so it does not wear",
                ));
            }
            check_loss(wear).map_err(|error| error.within("wear"))?;
        }
        if let Some(livestock) = &good.livestock {
            if good.is_flow() {
                return Err(FieldError::new("livestock", "a flow good is not livestock"));
            }
            if !good.unit.is_counted() {
                return Err(FieldError::new(
                    "livestock",
                    "livestock is counted by head, so its unit is a count",
                ));
            }
            let fodder = &livestock.fodder;
            if self.needs.get(fodder.need.as_str()).is_none() {
                return Err(FieldError::new(
                    "livestock.fodder.need",
                    format!("there is no need `{}`", fodder.need),
                ));
            }
            positive_quantity(&fodder.per_day, "the fodder a head needs each day")
                .map_err(|error| error.within("livestock.fodder.per_day"))?;
        }
        if good.capital && good.is_flow() {
            return Err(FieldError::new(
                "capital",
                "a flow good is used the day it is taken, so it cannot serve as capital",
            ));
        }
        for measure in &good.measures {
            positive_quantity(&measure.quantity, "a measure")
                .map_err(|error| error.within(&format!("measures[{}].quantity", measure.id)))?;
        }
        if let Some(fee) = good.flow.as_ref().and_then(|flow| flow.fee.as_ref()) {
            fee.check(switches, |rows| self.check_fee(&good.id, rows))
                .map_err(|error| error.within("flow.fee"))?;
        }
        Ok(())
    }

    /// Checks the rows of the fee of the flow good `good`.
    fn check_fee(&self, good: &Id, rows: &[FeeRow]) -> Result<(), FieldError> {
        for (at, row) in rows.iter().enumerate() {
            let field = format!("[{at}]");
            check_unique(&row.classes, "classes").map_err(|error| error.within(&field))?;
            check_unique(&row.needs, "needs").map_err(|error| error.within(&field))?;
            for (index, need) in row.needs.iter().enumerate() {
                let need_field = format!("{field}.needs[{index}]");
                let Some(declared) = self.needs.get(need.as_str()) else {
                    return Err(FieldError::new(
                        need_field,
                        format!("there is no need `{need}`"),
                    ));
                };
                if !declared.has_member(good) {
                    return Err(FieldError::new(
                        need_field,
                        format!("`{good}` is not a member of the need `{need}`"),
                    ));
                }
            }
            if let Some(price) = &row.price {
                price
                    .check()
                    .map_err(|error| error.within(&format!("{field}.price")))?;
            }
            if row.classes.is_empty() && row.needs.is_empty() && at + 1 < rows.len() {
                return Err(FieldError::new(
                    field,
                    "the row applies to every user, so the rows after it never apply",
                ));
            }
            check_uncovered(rows, at, "fee", "row", |earlier, later| {
                covers(&earlier.classes, &later.classes) && covers(&earlier.needs, &later.needs)
            })
            .map_err(|error| error.within(&field))?;
        }
        Ok(())
    }

    fn check_need(&self, need: &Need, calendar: &Calendar) -> Result<(), FieldError> {
        if need.members.is_empty() {
            return Err(FieldError::new("members", "the need has no member"));
        }
        for (at, member) in need.members.iter().enumerate() {
            let field = format!("members[{at}]");
            self.good(&member.good, "good")
                .map_err(|error| error.within(&field))?;
            if need.members[..at]
                .iter()
                .any(|earlier| earlier.good == member.good)
            {
                return Err(FieldError::new(
                    format!("{field}.good"),
                    format!("`{}` is a member twice", member.good),
                ));
            }
            positive_quantity(
                &member.quantity,
                "the quantity that fills a unit of the need",
            )
            .map_err(|error| error.within(&format!("{field}.quantity")))?;
            for (index, forbidden) in member.forbidden.iter().enumerate() {
                let forbidden_field = format!("{field}.forbidden[{index}]");
                if calendar.marks.get(forbidden.mark.as_str()).is_none() {
                    return Err(FieldError::new(
                        format!("{forbidden_field}.mark"),
                        format!("there is no mark `{}`", forbidden.mark),
                    ));
                }
                if member.forbidden[..index]
                    .iter()
                    .any(|earlier| earlier.mark == forbidden.mark)
                {
                    return Err(FieldError::new(
                        format!("{forbidden_field}.mark"),
                        format!("the mark `{}` is given twice", forbidden.mark),
                    ));
                }
                check_unique(&forbidden.statuses, "statuses")
                    .map_err(|error| error.within(&forbidden_field))?;
            }
        }
        for (at, preference) in need.preferences.iter().enumerate() {
            check_preference(need, at, preference)
                .map_err(|error| error.within(&format!("preferences[{at}]")))?;
        }
        Ok(())
    }

    fn check_restriction(
        &self,
        restriction: &Restriction,
        calendar: &Calendar,
        switches: &Switches,
    ) -> Result<(), FieldError> {
        check_when(restriction.when.as_ref(), switches)?;
        check_dates(restriction, calendar)?;
        if restriction.goods.is_empty() {
            return Err(FieldError::new("goods", "the restriction concerns no good"));
        }
        check_unique(&restriction.goods, "goods")?;
        for (at, good) in restriction.goods.iter().enumerate() {
            self.good(good, &format!("goods[{at}]"))?;
        }
        let act = restriction.act;
        let fits = match restriction.place {
            Place::Jurisdiction { .. } => true,
            Place::Market { .. } => act.at_market(),
            Place::Leg { .. } => act == Act::Carry,
            Place::Gateway { .. } => act == Act::CrossGateway,
        };
        if !fits {
            return Err(FieldError::new(
                "place",
                "the act is not done at the place: a market is a place for buying and selling, \
                 a leg for carrying and a gateway for crossing it",
            ));
        }
        if restriction.favoured.is_empty() {
            return Err(FieldError::new(
                "favoured",
                "the restriction favours no one",
            ));
        }
        for (at, favoured) in restriction.favoured.iter().enumerate() {
            if restriction.favoured[..at].contains(favoured) {
                return Err(FieldError::new(
                    format!("favoured[{at}]"),
                    "it is given twice",
                ));
            }
        }
        check_others(act, &restriction.others).map_err(|error| error.within("others"))?;
        let complies = restriction.compliance.as_ref().map_or(1000, Number::get);
        if let Some(compliance) = &restriction.compliance {
            at_most(compliance, 1000, "a share in thousandths")
                .map_err(|error| error.within("compliance"))?;
        }
        match (&restriction.leak_factor, complies < 1000) {
            (None, true) => {
                return Err(FieldError::new(
                    "leak_factor",
                    "some do not comply, so the factor on the price at which their demand is met \
                     is given",
                ));
            }
            (Some(_), false) => {
                return Err(FieldError::new(
                    "leak_factor",
                    "everyone complies, so no demand is met at a factor on the price",
                ));
            }
            (Some(factor), true) => {
                at_least_one(factor, "a factor").map_err(|error| error.within("leak_factor"))?;
                if factor.get() == 1000 {
                    return Err(FieldError::new(
                        "leak_factor",
                        "a factor of 1000 is the ordinary price, at which the restriction has no \
                         effect on those who do not comply",
                    ));
                }
            }
            (None, false) => {}
        }
        Ok(())
    }
}

/// Checks the first and last dates of a restriction: each is a day of the calendar, they are
/// both of the declared year or neither is, and the last is not before the first.
fn check_dates(restriction: &Restriction, calendar: &Calendar) -> Result<(), FieldError> {
    let check = |date: Option<&Date>, field: &str| {
        date.map(|date| {
            calendar
                .check_dated_day(date)
                .map_err(|error| error.within(field))
        })
        .transpose()
    };
    let first = check(restriction.first_date.as_ref(), "first_date")?;
    let last = check(restriction.last_date.as_ref(), "last_date")?;
    if let (Some(first), Some(last)) = (first, last) {
        let declared = |day: DatedDay| matches!(day, DatedDay::Declared { .. });
        if declared(first) != declared(last) {
            return Err(FieldError::new(
                "last_date",
                "the first and last dates are both in the declared year or neither is",
            ));
        }
        if last < first {
            return Err(FieldError::new(
                "last_date",
                "the last date is before the first",
            ));
        }
    }
    Ok(())
}

/// Checks a share lost over a number of days.
fn check_loss(loss: &Loss) -> Result<(), FieldError> {
    at_least_one(&loss.share, "a share lost").map_err(|error| error.within("share"))?;
    at_most(&loss.share, 1000, "a share in thousandths").map_err(|error| error.within("share"))?;
    at_least_one(&loss.days, "a number of days").map_err(|error| error.within("days"))
}

/// Checks the preference at `at` of the need `need`.
fn check_preference(need: &Need, at: usize, preference: &Preference) -> Result<(), FieldError> {
    if preference.classes.is_empty() {
        return Err(FieldError::new("classes", "the preference names no class"));
    }
    check_unique(&preference.classes, "classes")?;
    for (index, class) in preference.classes.iter().enumerate() {
        if need.preferences[..at]
            .iter()
            .any(|earlier| earlier.classes.contains(class))
        {
            return Err(FieldError::new(
                format!("classes[{index}]"),
                format!("the class `{class}` has an earlier preference"),
            ));
        }
    }
    check_unique(&preference.order, "order")?;
    for (index, good) in preference.order.iter().enumerate() {
        if !need.has_member(good) {
            return Err(FieldError::new(
                format!("order[{index}]"),
                format!("`{good}` is not a member of the need"),
            ));
        }
    }
    if let Some(member) = need
        .members
        .iter()
        .find(|member| !preference.order.contains(&member.good))
    {
        return Err(FieldError::new(
            "order",
            format!("the member `{}` is not in the order", member.good),
        ));
    }
    Ok(())
}

/// Checks what others may do under a restriction of the act `act`.
fn check_others(act: Act, others: &Others) -> Result<(), FieldError> {
    match others {
        Others::ShutOut {} => Ok(()),
        Others::Market { .. } if !act.at_market() => Err(FieldError::new(
            "",
            "only buying and selling can be confined to a market",
        )),
        Others::Wholesale {} if act != Act::SellRetail => Err(FieldError::new(
            "",
            "only a restriction on selling at retail leaves others selling wholesale",
        )),
        Others::Market { .. } | Others::Wholesale {} => Ok(()),
        Others::Fee { .. } if matches!(act, Act::Hold | Act::Use | Act::Make) => {
            Err(FieldError::new(
                "",
                "holding, using and making involve no sale or shipment on which a fee is charged",
            ))
        }
        Others::Fee {
            fee: Fee::Load { .. },
            ..
        } if act.at_market() => Err(FieldError::new(
            "fee",
            "a fee on buying or selling is charged on each sale, which is not a load, so it is a \
             share of the goods' value",
        )),
        Others::Fee { fee, .. } => match fee {
            Fee::Share { share } => {
                at_least_one(share, "a fee's share").map_err(|error| error.within("fee.share"))?;
                at_most(share, 1000, "a share in thousandths")
                    .map_err(|error| error.within("fee.share"))
            }
            Fee::Load { money } => {
                let value = money.get().0;
                if value < 1 {
                    return Err(FieldError::new(
                        "fee.money",
                        format!("a fee for a load is at least 1, not {value}"),
                    ));
                }
                Ok(())
            }
        },
    }
}

#[cfg(test)]
mod tests;
