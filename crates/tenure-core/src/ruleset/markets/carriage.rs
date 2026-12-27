//! Carriage (mechanisms M21 and M22): the speed at which people walk, the modes of carriage
//! (M21), with the kinds of leg each can use, its load, capital, crew, speed, tariff, losses and
//! handling, and the kinds of route leg (M22), with what every leg of a kind shares.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Attachment, MAX_LEG_KINDS, MarketsSection};
use crate::document::Id;
use crate::fixed::{Money, Quantity};
use crate::ruleset::FieldError;
use crate::ruleset::calendar::{Calendar, check_unique};
use crate::ruleset::goods::{GoodsSection, at_least_one, is_false, positive_quantity};
use crate::ruleset::mechanisms::{Declarations, Declared};
use crate::ruleset::money::check_factor;
use crate::ruleset::number::Number;
use crate::ruleset::switch::{SwitchCondition, Switches, at_most, check_when};

/// Carriage (M21): the speed at which people walk, and the modes of carriage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Carriage {
    /// The speed at which a person walks, in metres an hour, at least 1.
    pub walking_speed: Number<u32>,
    /// The modes of carriage.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub modes: Declarations<Mode>,
}

/// A mode of carriage (M21): a way of moving goods.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Mode {
    /// The mode's identifier.
    pub id: Id,
    /// The kinds of leg (M22), and so of street segment, that it can use, at least one, each given
    /// once.
    pub legs: Vec<Id>,
    /// The places and hours where it is forbidden.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub forbidden: Vec<Ban>,
    /// What one unit of the mode carries.
    pub load: Load,
    /// The capital that one unit of the mode takes, each good given once. Absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capital: Vec<Capital>,
    /// The crew of one unit, by occupation, at least one, each occupation given once.
    pub crew: Vec<Crew>,
    /// The distance it goes in a day, in kilometres, at least 1, on land and on still water.
    pub speed: Number<u32>,
    /// What a shipper pays the carrier, for each tonne-kilometre of chargeable mass.
    pub tariff: Charge,
    /// What a shipper pays for an actor's official traffic, for each tonne-kilometre. Absent,
    /// the tariff.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub official: Option<Charge>,
    /// The speed and tariffs against the current, where they differ. Absent, as on still water.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream: Option<Direction>,
    /// The speed and tariffs with the current, where they differ. Absent, as on still water.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub downstream: Option<Direction>,
    /// The share of a cargo lost on the way. Absent, none; a drove loses head instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loss: Option<TransitLoss>,
    /// The time and charge for a tonne loaded onto the mode. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handling: Option<Handling>,
}

impl Declared for Mode {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// Where and when a mode is forbidden.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ban {
    /// The switch values under which it holds; absent, it always does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The kind of actor (M35) in whose jurisdiction the mode is forbidden.
    pub actor_kind: Id,
    /// The hours in which it is forbidden. Absent, at every hour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hours: Option<Hours>,
}

/// The hours of a day in which a ban holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Hours {
    /// By daylight.
    Daylight,
    /// After dark.
    Dark,
}

/// What one unit of a mode carries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Load {
    /// Goods, up to a chargeable mass.
    Goods {
        /// The chargeable mass it carries, in kilograms, at least 1.
        kilograms: Number<u32>,
    },
    /// Livestock, which carry themselves, driven on the hoof.
    Drove {
        /// The head that one unit drives, at least 1.
        head: Number<u32>,
        /// The share of the head lost each day on the way, which stands also for weight lost, in
        /// thousandths, at most 1000.
        loss: Number<u32>,
    },
}

/// Goods with a capital role that one unit of a mode takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Capital {
    /// The good, which can serve as capital.
    pub good: Id,
    /// The amount, in thousandths of its unit or in items, at least 1.
    pub quantity: Number<Quantity>,
}

/// The persons of one occupation in the crew of one unit of a mode.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Crew {
    /// The occupation (M30).
    pub occupation: Id,
    /// The persons, at least 1.
    pub persons: Number<u32>,
}

/// A charge in money for a number of tonnes or tonne-kilometres.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Charge {
    /// The money, in base units, at least 0.
    pub money: Number<Money>,
    /// The number of tonnes or tonne-kilometres it is paid for, at least 1; one if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per: Option<Number<u32>>,
}

/// The speed and tariffs of a mode in one direction on a leg with a current, each replacing the
/// mode's own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Direction {
    /// The distance it goes in a day, in kilometres, at least 1. Absent, the mode's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<Number<u32>>,
    /// The tariff. Absent, the mode's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tariff: Option<Charge>,
    /// The tariff for official traffic, for a mode that has one. Absent, the mode's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub official: Option<Charge>,
}

/// The share of a cargo lost on the way.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum TransitLoss {
    /// A share lost for each hundred kilometres.
    Distance {
        /// The share, in thousandths, from 1 to 1000.
        share: Number<u32>,
    },
    /// A share lost on each voyage: each run of legs that the cargo goes by the mode without
    /// changing to another.
    Voyage {
        /// The share, in thousandths, from 1 to 1000.
        share: Number<u32>,
    },
}

/// The time and charge for loading a tonne onto a mode, at each change of mode and each relay
/// station.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Handling {
    /// The minutes a tonne takes to load, by which the shipment is delayed.
    pub minutes: Number<u32>,
    /// What the shipper pays the handlers, for each tonne. Absent, nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charge: Option<Charge>,
    /// The kilometres between relay stations, at each of which the cargo is handled again, at
    /// least 1. Absent, there are none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stations: Option<Number<u32>>,
}

/// The kinds of route leg (M22), with how much of its labour a rural unit fields for carriage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Legs {
    /// The most of the labour a rural unit has left in a month, after its crop tasks and dues,
    /// that it fields to carry on its routes, in thousandths, from 1 to 1000.
    pub fielded: Number<u32>,
    /// The kinds of leg, which street segments carry too.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub kinds: Declarations<LegKind>,
}

/// A kind of route leg (M22), and of street segment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LegKind {
    /// The kind's identifier.
    pub id: Id,
    /// Whether legs of the kind are on water, as a river, a canal or the sea is; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub water: bool,
    /// The mark (M1) outside whose days legs of the kind are closed. Absent, they are always
    /// open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<Id>,
    /// The multiple of a mode's tariff charged on legs of the kind, in thousandths, from 1 to
    /// 1,000,000; 1000 if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tariff: Option<Number<u32>>,
    /// The kind of store (M20), attached to depots, that lies at each point where cargo changes
    /// mode onto or off a leg of the kind. Absent, there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depot: Option<Id>,
    /// The order in which shipments are served when a leg of the kind is full. Absent, in order
    /// of arrival.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serve: Option<Serve>,
}

impl Declared for LegKind {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The order in which shipments are served on a full leg.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Serve {
    /// In order of arrival.
    Arrival,
    /// An actor's official traffic first, and the rest in order of arrival.
    OfficialFirst,
    /// Every shipment in proportion to what it sought.
    Proportion,
}

/// What checking carriage reads from the sections before markets.
pub(super) struct CarriageContext<'a> {
    pub switches: &'a Switches,
    pub goods: &'a GoodsSection,
}

impl MarketsSection {
    /// The declared kind of leg `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No kind of leg is declared with the identifier `id`.
    pub fn leg_kind(&self, id: &Id, field: &str) -> Result<&LegKind, FieldError> {
        self.legs
            .as_ref()
            .and_then(|legs| legs.kinds.get(id.as_str()))
            .ok_or_else(|| FieldError::new(field, format!("there is no kind of leg `{id}`")))
    }

    /// Checks carriage: the walking speed, and each mode against the goods and switches and the
    /// section's kinds of leg.
    ///
    /// # Errors
    ///
    /// The first field found that breaks a rule, with its path from the top of the file.
    pub(super) fn check_carriage(
        &self,
        carriage: &Carriage,
        context: &CarriageContext<'_>,
    ) -> Result<(), FieldError> {
        at_least_one(&carriage.walking_speed, "a walking speed")
            .map_err(|error| error.within("walking_speed"))?;
        for mode in &carriage.modes {
            self.check_mode(mode, context)
                .map_err(|error| error.within(&format!("modes[{}]", mode.id)))?;
        }
        Ok(())
    }

    fn check_mode(&self, mode: &Mode, context: &CarriageContext<'_>) -> Result<(), FieldError> {
        if mode.legs.is_empty() {
            return Err(FieldError::new("legs", "the mode can use no kind of leg"));
        }
        check_unique(&mode.legs, "legs")?;
        let mut on_water = false;
        for (at, leg) in mode.legs.iter().enumerate() {
            on_water |= self.leg_kind(leg, &format!("legs[{at}]"))?.water;
        }
        for (at, ban) in mode.forbidden.iter().enumerate() {
            check_when(ban.when.as_ref(), context.switches)
                .map_err(|error| error.within(&format!("forbidden[{at}]")))?;
        }
        match &mode.load {
            Load::Goods { kilograms } => at_least_one(kilograms, "a load in kilograms")
                .map_err(|error| error.within("load.kilograms"))?,
            Load::Drove { head, loss } => {
                at_least_one(head, "the head of a drove")
                    .map_err(|error| error.within("load.head"))?;
                at_most(loss, 1000, "a share in thousandths")
                    .map_err(|error| error.within("load.loss"))?;
                if mode.loss.is_some() {
                    return Err(FieldError::new(
                        "loss",
                        "a drove loses head each day by its load's loss, not a share of a cargo",
                    ));
                }
            }
        }
        for (at, capital) in mode.capital.iter().enumerate() {
            let within = |error: FieldError| error.within(&format!("capital[{at}]"));
            let good = context.goods.good(&capital.good, "good").map_err(within)?;
            if !good.capital {
                return Err(within(FieldError::new(
                    "good",
                    format!("`{}` cannot serve as capital", good.id),
                )));
            }
            if mode.capital[..at]
                .iter()
                .any(|earlier| earlier.good == capital.good)
            {
                return Err(within(FieldError::new(
                    "good",
                    format!("`{}` is given twice", capital.good),
                )));
            }
            positive_quantity(&capital.quantity, "a quantity of capital")
                .map_err(|error| within(error.within("quantity")))?;
        }
        if mode.crew.is_empty() {
            return Err(FieldError::new(
                "crew",
                "the mode has no crew to carry for it",
            ));
        }
        for (at, crew) in mode.crew.iter().enumerate() {
            let within = |error: FieldError| error.within(&format!("crew[{at}]"));
            if mode.crew[..at]
                .iter()
                .any(|earlier| earlier.occupation == crew.occupation)
            {
                return Err(within(FieldError::new(
                    "occupation",
                    format!("`{}` is given twice", crew.occupation),
                )));
            }
            at_least_one(&crew.persons, "a crew")
                .map_err(|error| within(error.within("persons")))?;
        }
        at_least_one(&mode.speed, "a speed in kilometres a day")
            .map_err(|error| error.within("speed"))?;
        check_charge(&mode.tariff).map_err(|error| error.within("tariff"))?;
        if let Some(official) = &mode.official {
            check_charge(official).map_err(|error| error.within("official"))?;
        }
        for (name, direction) in [
            ("upstream", &mode.upstream),
            ("downstream", &mode.downstream),
        ] {
            if let Some(direction) = direction {
                check_direction(direction, mode, on_water).map_err(|error| error.within(name))?;
            }
        }
        if let Some(loss) = &mode.loss {
            let (TransitLoss::Distance { share } | TransitLoss::Voyage { share }) = loss;
            at_least_one(share, "a share of the cargo")
                .and_then(|()| at_most(share, 1000, "a share in thousandths"))
                .map_err(|error| error.within("loss.share"))?;
        }
        if let Some(handling) = &mode.handling {
            if let Some(charge) = &handling.charge {
                check_charge(charge).map_err(|error| error.within("handling.charge"))?;
            }
            if let Some(stations) = &handling.stations {
                at_least_one(stations, "the distance between relay stations")
                    .map_err(|error| error.within("handling.stations"))?;
            }
        }
        Ok(())
    }

    /// Checks the kinds of leg: the share a rural unit fields, how many kinds there are, and each
    /// kind against the calendar and the section's kinds of store.
    ///
    /// # Errors
    ///
    /// The first field found that breaks a rule, with its path from the top of the file.
    pub(super) fn check_legs(&self, legs: &Legs, calendar: &Calendar) -> Result<(), FieldError> {
        at_least_one(&legs.fielded, "the share of labour fielded")
            .and_then(|()| at_most(&legs.fielded, 1000, "a share in thousandths"))
            .map_err(|error| error.within("fielded"))?;
        let count = legs.kinds.len();
        if count > MAX_LEG_KINDS {
            let message = format!(
                "there are {count} kinds of leg, and a ruleset declares at most {MAX_LEG_KINDS}"
            );
            return Err(FieldError::new("kinds", message));
        }
        for kind in &legs.kinds {
            self.check_leg_kind(kind, calendar)
                .map_err(|error| error.within(&format!("kinds[{}]", kind.id)))?;
        }
        Ok(())
    }

    fn check_leg_kind(&self, kind: &LegKind, calendar: &Calendar) -> Result<(), FieldError> {
        if let Some(season) = &kind.season
            && calendar.marks.get(season.as_str()).is_none()
        {
            return Err(FieldError::new(
                "season",
                format!("there is no mark `{season}`"),
            ));
        }
        if let Some(tariff) = &kind.tariff {
            check_factor(tariff).map_err(|error| error.within("tariff"))?;
        }
        if let Some(depot) = &kind.depot {
            let store = self.store_kind(depot, "depot")?;
            if !store
                .attached
                .iter()
                .any(|attachment| matches!(attachment, Attachment::Depot {}))
            {
                return Err(FieldError::new(
                    "depot",
                    format!("the kind of store `{depot}` does not lie at depots"),
                ));
            }
        }
        Ok(())
    }
}

/// Checks a charge: money of at least 0, for at least 1 tonne or tonne-kilometre.
fn check_charge(charge: &Charge) -> Result<(), FieldError> {
    if charge.money.get().0 < 0 {
        return Err(FieldError::new(
            "money",
            format!(
                "{} is less than 0, and a charge is at least 0",
                charge.money.get().0
            ),
        ));
    }
    if let Some(per) = &charge.per {
        at_least_one(per, "the tonnes or tonne-kilometres a charge is for")
            .map_err(|error| error.within("per"))?;
    }
    Ok(())
}

fn check_direction(direction: &Direction, mode: &Mode, on_water: bool) -> Result<(), FieldError> {
    if !on_water {
        return Err(FieldError::new(
            "",
            "the mode uses no kind of leg on water, so it never meets a current",
        ));
    }
    if direction.speed.is_none() && direction.tariff.is_none() && direction.official.is_none() {
        return Err(FieldError::new(
            "",
            "it gives neither a speed nor a tariff, so it is the same as still water",
        ));
    }
    if let Some(speed) = &direction.speed {
        at_least_one(speed, "a speed in kilometres a day")
            .map_err(|error| error.within("speed"))?;
    }
    if let Some(tariff) = &direction.tariff {
        check_charge(tariff).map_err(|error| error.within("tariff"))?;
    }
    if let Some(official) = &direction.official {
        if mode.official.is_none() {
            return Err(FieldError::new(
                "official",
                "the mode has no tariff for official traffic for this to replace",
            ));
        }
        check_charge(official).map_err(|error| error.within("official"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
