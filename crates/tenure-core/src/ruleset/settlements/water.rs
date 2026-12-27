//! Water networks (M56): the kinds of water, each a source, a channel, an outlet or a body of
//! water, and the rules by which a network's flow is allotted among its outlets, granted to
//! holdings, charged for and cut.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Effect, Sections, SettlementsSection};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::goods::{at_least_one, is_false};
use crate::ruleset::levies::{LevyBase, LevyPayer};
use crate::ruleset::mechanisms::{Declarations, Declared};
use crate::ruleset::number::Number;
use crate::ruleset::production::{Dependence, ProductionSection};
use crate::ruleset::switch::at_most;

/// The water networks' rules (M56): the kinds of water and how a network's flow is allotted,
/// granted, charged for and cut. A network itself is features of the city document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WaterRules {
    /// The kinds of water, each a source, a channel, an outlet or a body of water.
    pub kinds: Declarations<WaterKind>,
    /// How a network's flow is allotted among its outlets. Absent, in order from the head.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allotment: Option<WaterAllotment>,
    /// Whether in a short year the outlets take the flow by turns rather than in the allotment's
    /// order; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub turns: bool,
    /// Private grants of water to holdings. Absent, none are made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grants: Option<WaterGrants>,
    /// The fees laid on the kinds of establishment that draw heavily, each a direct levy (M42) on
    /// the establishments of one kind, which is the kind it marks as drawing heavily. Each levy
    /// and each kind is given once. Absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fees: Vec<Id>,
    /// Who may cut a network at its head, each given once. Absent, no one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cut: Vec<Cutter>,
}

/// A kind of water.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WaterKind {
    /// The kind's identifier.
    pub id: Id,
    /// What the kind is in a network.
    pub role: WaterRole,
}

impl Declared for WaterKind {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// What a kind of water is in a network.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum WaterRole {
    /// A source, such as a spring, a well or a river's headworks, whose capacity by month is a
    /// fact of the town. A cistern is a store, not a source.
    Source {
        /// Whether its water is fit to drink; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        drinkable: bool,
        /// Whether it is a well, whose depth to water is a fact of the town; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        well: bool,
    },
    /// A channel, such as a canal, an aqueduct or a conduit, whose capacity follows the
    /// condition of the work that it is (M55).
    Channel {
        /// The share of its flow lost whatever the staff, in thousandths. Absent, none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        loss: Option<Number<u32>>,
        /// The further loss that falls with the staff posted to the network. Absent, none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        staffed: Option<StaffedLoss>,
        /// The boats it carries, as a leg (M22). Absent, none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        navigation: Option<Navigation>,
    },
    /// An outlet, where water leaves the network.
    Outlet {
        /// What it serves.
        serves: OutletServes,
        /// Its class of priority.
        class: OutletClass,
    },
    /// A body of water, such as a river, a harbour or a pond, which is neither source, channel
    /// nor outlet.
    Body {},
}

impl WaterRole {
    /// The role's name, as the ruleset writes it.
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::Source { .. } => "source",
            Self::Channel { .. } => "channel",
            Self::Outlet { .. } => "outlet",
            Self::Body {} => "body",
        }
    }
}

/// The loss along a channel that falls with the staff posted to the network.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StaffedLoss {
    /// The share of its flow lost with no staff, in thousandths, at least 1.
    pub share: Number<u32>,
    /// The posts for each thousand cubic metres a day that remove the loss, at least 1.
    pub posts: Number<u32>,
    /// The occupation (M30) of the posts.
    pub occupation: Id,
}

/// The boats a channel carries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Navigation {
    /// The kind of leg (M22), a leg on water, that the channel is.
    pub leg_kind: Id,
    /// The least flow, in cubic metres a day, at least 1, at which boats can pass.
    pub flow: Number<u32>,
}

/// What an outlet serves.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum OutletServes {
    /// A facility, whose capacity in a flow good (M10) the network sets, such as a fountain or
    /// a bath.
    Facility {
        /// The flow good.
        good: Id,
        /// Whether households fetch the good there, as at a fountain, and not at a pipe into a
        /// bath or a tank that feeds fountains; true if absent.
        #[serde(default = "yes", skip_serializing_if = "is_true")]
        drawn: bool,
    },
    /// An area of irrigated land, whose crop reads the water it received.
    Land {},
}

fn yes() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}

/// A class of priority among outlets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum OutletClass {
    /// Public basins and baths.
    Public,
    /// Institutions.
    Institution,
    /// Private grants.
    Grant,
}

impl OutletClass {
    /// The class's name, as the ruleset writes it.
    fn name(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Institution => "institution",
            Self::Grant => "grant",
        }
    }
}

/// How a network's flow is allotted among its outlets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum WaterAllotment {
    /// By classes of priority, in the order given, and from the head within a class.
    Priority {
        /// The classes, highest first, each given once, every class some outlet is of among
        /// them.
        classes: Vec<OutletClass>,
    },
    /// In order from the head.
    Head {},
    /// By fixed shares, which the city document gives each outlet.
    Shares {},
}

/// Private grants of water to holdings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WaterGrants {
    /// The levy (M42) paid for a grant: a due with no tenure, which is charged on the holdings
    /// that the city document names, the holdings with grants, and owed by whoever holds each.
    /// Absent, grants are free.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fee: Option<Id>,
    /// What ends a grant, each given once. Absent, a grant stands.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lapses: Vec<Lapse>,
}

/// What ends a private grant of water.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Lapse {
    /// Its holder's death.
    Death,
    /// The sale of its holding.
    Sale,
}

/// Who may cut a network at its head.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Cutter {
    /// A command.
    Command,
    /// The scenario.
    Scenario,
    /// A hazard (M58).
    Hazard,
}

impl Cutter {
    /// The cutter's name, as the ruleset writes it.
    fn name(self) -> &'static str {
        match self {
            Self::Command => "command",
            Self::Scenario => "scenario",
            Self::Hazard => "hazard",
        }
    }
}

impl Lapse {
    /// The lapse's name, as the ruleset writes it.
    fn name(self) -> &'static str {
        match self {
            Self::Death => "death",
            Self::Sale => "sale",
        }
    }
}

/// Checks the water networks' rules against the occupations, kinds of establishment, kinds of
/// leg, goods and levies of earlier sections.
pub(super) fn check_water(water: &WaterRules, sections: &Sections<'_>) -> Result<(), FieldError> {
    for kind in &water.kinds {
        check_kind(kind, sections).map_err(|error| error.within(&format!("kinds[{}]", kind.id)))?;
    }
    if let Some(WaterAllotment::Priority { classes }) = &water.allotment {
        let field = "allotment.classes";
        if classes.is_empty() {
            return Err(FieldError::new(field, "it names no class"));
        }
        for (at, class) in classes.iter().enumerate() {
            if classes[..at].contains(class) {
                return Err(FieldError::new(
                    format!("{field}[{at}]"),
                    format!("`{}` is given twice", class.name()),
                ));
            }
        }
        for kind in &water.kinds {
            if let WaterRole::Outlet { class, .. } = &kind.role
                && !classes.contains(class)
            {
                return Err(FieldError::new(
                    field,
                    format!(
                        "the outlets of `{}` are of the class `{}`, which it does not rank",
                        kind.id,
                        class.name()
                    ),
                ));
            }
        }
    }
    if let Some(grants) = &water.grants {
        if let Some(fee) = &grants.fee {
            let levy = sections.levies.levy(fee, "grants.fee")?;
            if !matches!(&levy.base, LevyBase::Due(due) if due.tenure.is_none()) {
                return Err(FieldError::new(
                    "grants.fee",
                    format!(
                        "`{fee}` is not a due on the holdings that the city document names, \
                         which a grant's holder owes"
                    ),
                ));
            }
        }
        for (at, lapse) in grants.lapses.iter().enumerate() {
            if grants.lapses[..at].contains(lapse) {
                return Err(FieldError::new(
                    format!("grants.lapses[{at}]"),
                    format!("`{}` is given twice", lapse.name()),
                ));
            }
        }
    }
    let mut drawers: Vec<(&Id, &Id)> = Vec::new();
    for (at, fee) in water.fees.iter().enumerate() {
        let field = format!("fees[{at}]");
        let levy = sections.levies.levy(fee, &field)?;
        if water.fees[..at].contains(fee) {
            return Err(FieldError::new(field, format!("`{fee}` is given twice")));
        }
        let LevyBase::Direct(direct) = &levy.base else {
            return Err(not_on_establishments(field, fee));
        };
        let LevyPayer::Establishment { establishment_kind } = &direct.payer else {
            return Err(not_on_establishments(field, fee));
        };
        if let Some((_, earlier)) = drawers.iter().find(|(kind, _)| *kind == establishment_kind) {
            return Err(FieldError::new(
                field,
                format!(
                    "`{fee}` is laid on `{establishment_kind}`, which already pays `{earlier}`"
                ),
            ));
        }
        drawers.push((establishment_kind, fee));
    }
    for (at, cutter) in water.cut.iter().enumerate() {
        if water.cut[..at].contains(cutter) {
            return Err(FieldError::new(
                format!("cut[{at}]"),
                format!("`{}` is given twice", cutter.name()),
            ));
        }
    }
    Ok(())
}

/// The error that the fee `fee`, in the field `field`, is not a direct levy on establishments.
fn not_on_establishments(field: String, fee: &Id) -> FieldError {
    FieldError::new(
        field,
        format!("`{fee}` is not a direct levy on establishments"),
    )
}

/// Checks a kind of water.
fn check_kind(kind: &WaterKind, sections: &Sections<'_>) -> Result<(), FieldError> {
    match &kind.role {
        WaterRole::Source { .. } | WaterRole::Body {} => Ok(()),
        WaterRole::Channel {
            loss,
            staffed,
            navigation,
        } => {
            let mut total = 0;
            if let Some(loss) = loss {
                share(loss, "role.loss")?;
                total += loss.get();
            }
            if let Some(staffed) = staffed {
                share(&staffed.share, "role.staffed.share")?;
                total += staffed.share.get();
                at_least_one(&staffed.posts, "a number of posts")
                    .map_err(|error| error.within("role.staffed.posts"))?;
                sections
                    .work
                    .occupation(&staffed.occupation, "role.staffed.occupation")?;
            }
            if total > 1000 {
                return Err(FieldError::new(
                    "role",
                    "its losses come to more than all its flow",
                ));
            }
            if let Some(navigation) = navigation {
                let leg = sections
                    .markets
                    .leg_kind(&navigation.leg_kind, "role.navigation.leg_kind")?;
                if !leg.water {
                    return Err(FieldError::new(
                        "role.navigation.leg_kind",
                        format!("`{}` is not a leg on water", navigation.leg_kind),
                    ));
                }
                at_least_one(&navigation.flow, "a flow")
                    .map_err(|error| error.within("role.navigation.flow"))?;
            }
            Ok(())
        }
        WaterRole::Outlet { serves, .. } => {
            if let OutletServes::Facility { good, .. } = serves {
                let field = "role.serves.good";
                if !sections.terms.goods.good(good, field)?.is_flow() {
                    return Err(FieldError::new(
                        field,
                        format!("`{good}` is not a flow good"),
                    ));
                }
            }
            Ok(())
        }
    }
}

/// Checks a share in thousandths from 1 to 1000 at `field`.
fn share(number: &Number<u32>, field: &str) -> Result<(), FieldError> {
    at_least_one(number, "a share").map_err(|error| error.within(field))?;
    at_most(number, 1000, "a share").map_err(|error| error.within(field))
}

impl SettlementsSection {
    /// The declared kind of water `id`, which is of the role `role`, or an error in the field
    /// `field`.
    pub(in crate::ruleset) fn water_kind(
        &self,
        id: &Id,
        role: &str,
        field: &str,
    ) -> Result<&WaterKind, FieldError> {
        let kind = self
            .water
            .as_ref()
            .and_then(|water| water.kinds.get(id.as_str()))
            .ok_or_else(|| FieldError::new(field, format!("there is no kind of water `{id}`")))?;
        if kind.role.name() != role {
            return Err(FieldError::new(
                field,
                format!("`{id}` is a kind of water that is not a {role}"),
            ));
        }
        Ok(kind)
    }

    /// Checks that the kinds of source and channel that the kinds of work's effects name are
    /// declared kinds of water of those roles.
    pub(super) fn check_water_effects(&self) -> Result<(), FieldError> {
        for work in &self.works {
            for (at, effect) in work.effects.iter().enumerate() {
                let field = format!("works[{}].effects[{at}]", work.id);
                match effect {
                    Effect::Source { source } => {
                        self.water_kind(source, "source", &format!("{field}.source"))?;
                    }
                    Effect::Channel { channel } => {
                        self.water_kind(channel, "channel", &format!("{field}.channel"))?;
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /// Resolves the water sources that `production.json` names, in the yearly factors of
    /// harvest variation and in the land that depends on water or takes a share of it: each a
    /// kind of water that is a source.
    pub(super) fn resolve_water_sources(
        &self,
        production: &ProductionSection,
    ) -> Result<(), FieldError> {
        if let Some(variation) = &production.harvest_variation {
            for (at, factor) in variation.sources.iter().enumerate() {
                self.water_kind(
                    &factor.source,
                    "source",
                    &format!("harvest_variation.sources[{at}].source"),
                )?;
            }
        }
        if let Some(land_use) = &production.land_use {
            for kind in &land_use.kinds {
                if let Some(Dependence::Water { source, .. }) = &kind.depends_on {
                    self.water_kind(
                        source,
                        "source",
                        &format!("land_use.kinds[{}].depends_on.source", kind.id),
                    )?;
                }
            }
            for conversion in &land_use.conversions {
                if let Some(water) = &conversion.water {
                    self.water_kind(
                        &water.source,
                        "source",
                        &format!("land_use.conversions[{}].water.source", conversion.id),
                    )?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
