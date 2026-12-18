//! What the works of a kind do (M55): their effects on the segments and legs they stand on, on
//! gateways, on the water network, on ground fields and hazards, and on what lies inside a wall.
//! Each effect is whole while a work's condition is at or above the level of scaling, and is
//! scaled down in proportion to nothing at the level of failure.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::super::{HazardEvent, Sections, SettlementsSection};
use super::cost::share;
use super::{WorkForm, WorkKind};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::goods::{at_least_one, is_false};
use crate::ruleset::money::check_factor;
use crate::ruleset::number::Number;

/// An effect of the works of a kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Effect {
    /// What a work does to the street segment or route leg (M22) it is a property of: the kind of
    /// leg it makes it, its capacity and travel time, and whether it closes when the work fails.
    Route {
        /// The kind of leg the segment or leg is while the work has not failed, which sets the
        /// modes that can use it, its tariff and its season. Absent, its own.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        leg_kind: Option<Id>,
        /// The tonnes of chargeable mass it carries in a day, at least 1. Absent, the work sets
        /// none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        capacity: Option<Number<u32>>,
        /// The multiple of a mode's travel time along it, in thousandths, from 1 to 1,000,000.
        /// Absent, the work changes none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        time: Option<Number<u32>>,
        /// Whether the segment or leg is closed once the work has failed, as a fallen bridge
        /// closes its crossing; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        closes: bool,
    },
    /// The capacity a work adds to the gateway (M23) it stands at.
    Gateway {
        /// The tonnes of chargeable mass a day, at least 1.
        tonnes: Number<u32>,
    },
    /// A source of the water network (M56), whose capacity follows the work's condition.
    Source {
        /// The kind of source.
        source: Id,
    },
    /// A channel of the water network (M56), whose capacity follows the work's condition.
    Channel {
        /// The kind of channel.
        channel: Id,
    },
    /// Mitigation of a ground field (M57) where the work stands.
    Mitigation {
        /// The declared ground field.
        field: Id,
        /// The share of the field's strength it takes away, in thousandths from 1 to 1000.
        share: Number<u32>,
    },
    /// Protection of the tract behind the work from a hazard (M58).
    Protection {
        /// The hazard.
        hazard: Id,
        /// The share of the tract's yearly chance of the hazard it takes away, in thousandths
        /// from 1 to 1000.
        share: Number<u32>,
    },
    /// Enclosure: the work sets what is inside and outside it, for priors (M63) and for the gates
    /// at which tolls are taken.
    Enclosure {},
    /// A harm to the outlets below the work: a share of the capacity of the source or channel it
    /// stands on that they lose (M56).
    Diversion {
        /// The share, in thousandths from 1 to 1000.
        share: Number<u32>,
    },
    /// A harm to the tract the work floods: a rise in its yearly chance of a hazard (M58).
    Flooding {
        /// The hazard.
        hazard: Id,
        /// The rise in the yearly chance, in thousandths from 1 to 1000.
        rise: Number<u32>,
    },
}

impl Effect {
    /// The effect's kind, as the ruleset writes it, and what it names, if it names a field, a
    /// hazard, a source or a channel: no two effects of a kind of work have both the same.
    fn key(&self) -> (&'static str, Option<&Id>) {
        match self {
            Self::Route { .. } => ("route", None),
            Self::Gateway { .. } => ("gateway", None),
            Self::Source { source } => ("source", Some(source)),
            Self::Channel { channel } => ("channel", Some(channel)),
            Self::Mitigation { field, .. } => ("mitigation", Some(field)),
            Self::Protection { hazard, .. } => ("protection", Some(hazard)),
            Self::Enclosure {} => ("enclosure", None),
            Self::Diversion { .. } => ("diversion", None),
            Self::Flooding { hazard, .. } => ("flooding", Some(hazard)),
        }
    }
}

/// Checks a kind of work's effects: none given twice, each one that the kind's form can have,
/// and their numbers within bounds.
pub(super) fn check_effects(
    work: &WorkKind,
    settlements: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    for (at, effect) in work.effects.iter().enumerate() {
        let field = format!("effects[{at}]");
        let (kind, names) = effect.key();
        if work.effects[..at]
            .iter()
            .any(|earlier| earlier.key() == (kind, names))
        {
            let message = match names {
                Some(name) => format!("a `{kind}` effect on `{name}` is given twice"),
                None => format!("a `{kind}` effect is given twice"),
            };
            return Err(FieldError::new(field, message));
        }
        check_effect(effect, &work.form, settlements, sections)
            .map_err(|error| error.within(&field))?;
    }
    Ok(())
}

/// Checks one effect against the form of its kind of work, the ground fields, the hazards and
/// the kinds of leg of the section of markets.
fn check_effect(
    effect: &Effect,
    form: &WorkForm,
    settlements: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    match effect {
        Effect::Route {
            leg_kind,
            capacity,
            time,
            closes,
        } => {
            if !matches!(form, WorkForm::Segment {} | WorkForm::Leg {}) {
                return Err(FieldError::new(
                    "",
                    "only a work on a street segment or a leg has an effect on a route",
                ));
            }
            if leg_kind.is_none() && capacity.is_none() && time.is_none() && !closes {
                return Err(FieldError::new(
                    "",
                    "it gives no kind of leg, capacity or time, and does not close",
                ));
            }
            if let Some(leg_kind) = leg_kind {
                sections.markets.leg_kind(leg_kind, "leg_kind")?;
            }
            if let Some(capacity) = capacity {
                at_least_one(capacity, "a capacity").map_err(|error| error.within("capacity"))?;
            }
            if let Some(time) = time {
                check_factor(time).map_err(|error| error.within("time"))?;
            }
            Ok(())
        }
        Effect::Gateway { tonnes } => {
            if matches!(form, WorkForm::Building(_) | WorkForm::Ground { .. }) {
                return Err(FieldError::new(
                    "",
                    "a work on a parcel does not stand at a gateway",
                ));
            }
            if *form == (WorkForm::Point {}) {
                return Err(FieldError::new(
                    "",
                    "a work at a point does not stand at a gateway",
                ));
            }
            at_least_one(tonnes, "a capacity").map_err(|error| error.within("tonnes"))
        }
        Effect::Source { .. } | Effect::Channel { .. } => water(form),
        Effect::Diversion { share: value } => {
            water(form)?;
            share(value, 1000, "a share of capacity", "share")
        }
        Effect::Mitigation {
            field,
            share: value,
        } => {
            settlements.ground_field(field, "field")?;
            share(value, 1000, "a share", "share")
        }
        Effect::Protection {
            hazard,
            share: value,
        } => {
            check_flood(settlements, hazard)?;
            share(value, 1000, "a share", "share")
        }
        Effect::Enclosure {} => {
            if *form == (WorkForm::Fortification {}) {
                Ok(())
            } else {
                Err(FieldError::new("", "only a fortification encloses"))
            }
        }
        Effect::Flooding { hazard, rise } => {
            check_flood(settlements, hazard)?;
            share(rise, 1000, "a rise in a yearly chance", "rise")
        }
    }
}

fn check_flood(settlements: &SettlementsSection, id: &Id) -> Result<(), FieldError> {
    let hazard = settlements.hazard(id, "hazard")?;
    if !matches!(hazard.event, HazardEvent::Flood { .. }) {
        return Err(FieldError::new("hazard", format!("`{id}` is not a flood")));
    }
    Ok(())
}

/// Checks that an effect on the water network is of a water feature.
fn water(form: &WorkForm) -> Result<(), FieldError> {
    if *form == (WorkForm::Water {}) {
        Ok(())
    } else {
        Err(FieldError::new(
            "",
            "only a water feature is part of the water network",
        ))
    }
}

#[cfg(test)]
mod tests;
