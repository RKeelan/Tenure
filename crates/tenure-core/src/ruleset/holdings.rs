//! Holdings (mechanisms M38 to M41): the tenures on which holders have their objects, with who
//! may hold under each, whom it is held of, its term, the holder's rights, an office's portion,
//! the capital the superior supplies, who bears the upkeep and the levies, forfeiture, the
//! regrant of a holding in hand and the succession of a holding; the kinds of owner of the
//! holdings the city document leaves open; the assessment (M39); the price rule that gives a
//! holding's value, first refusal, the sale of empty property and grants (M40); and the
//! succession of estates (M41).
//! `docs/specs/ruleset.md` specifies the encoding.
//!
//! The section is checked after the section of corporate actors, so the tenures and the
//! assessment that earlier sections name are resolved against it in the final pass, by the
//! `resolve_` methods of [`HoldingsSection`].

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::actors::{ActorsSection, Defaulted, Filling, Key, Members, Revenue};
use super::calendar::check_unique;
use super::goods::{at_least_one, is_false, positive_quantity};
use super::mechanisms::{Declarations, Declared};
use super::number::Number;
use super::obligation::TermsContext;
use super::production::ProductionSection;
use super::society::{Access, SocietySection, Status, Want};
use super::switch::{SwitchCondition, Switched, at_most};
use super::work::{
    Allotment, Attached, Creditor, Defaulting, ExitTo, LabourBase, LabourSource, LabourUse,
    Measure, Period, WorkSection,
};
use crate::document::Id;
use crate::fixed::Quantity;
use assessment::{Need, Sections, check_reader};
use succession::{check_estates, reaches};
use transfer::{GrantSections, check_empty_property, check_refusal, check_sale};

mod assessment;
mod succession;
mod transfer;

pub use assessment::{
    AreaRate, Assessment, AssessmentDenomination, Band, Interval, PriceRule, Scale, State, Survey,
    Surveys, YieldRate,
};
pub use succession::{
    Adoptee, Adoption, Approval, Beneficiary, Children, Claim, Debts, DivisionInLife, EstateRule,
    HoldingSuccession, MarriagePayment, MarriagePortion, Minority, NoHeir, OneHeir, Passing,
    Portioned, Provided, Provision, Undivided,
};
pub use transfer::{EmptyProperty, Grant, Occasion, Refusal, Sale, SaleConsent};

/// The section's tenures (M38), kinds of owner, assessment (M39), price rule, first refusal, sale
/// of empty property and grants (M40), and rules of succession (M41).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HoldingsSection {
    /// The tenures (M38), such as freehold, a lease or a fief.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub tenures: Declarations<Tenure>,
    /// The kinds of owner of the holdings that the city document leaves open, such as
    /// owner-occupied or let by a private landlord.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub owner_kinds: Declarations<OwnerKind>,
    /// The assessment (M39) of holdings or households. Absent, nothing is assessed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assessment: Option<Assessment>,
    /// The price rule (M40) that gives a holding's value. Absent, holdings have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<PriceRule>,
    /// Those who have first refusal of a holding for sale, in order, at least one, each given
    /// once. Absent, no one has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_refusal: Option<Vec<Refusal>>,
    /// The owners who offer vacant lots, ruins and empty buildings for sale (M40). Absent, an
    /// owner sells only where another rule makes it a seller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub empty_property: Option<EmptyProperty>,
    /// The grants of holdings (M40), other than those a regrant rule makes.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub grants: Declarations<Grant>,
    /// The rules of succession (M41) for estates, tried in order, at least one, the last without
    /// a condition.
    pub succession: Vec<EstateRule>,
}

/// A tenure (M38): the terms on which a holder has an object, from whom, for how long and with
/// what rights.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Tenure {
    /// The tenure's identifier.
    pub id: Id,
    /// The statuses (M25) whose holders' households may hold under it, or those whose holders'
    /// households may not. Absent, a household whose head holds a status that holds property may.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statuses: Option<Access>,
    /// The kinds of holder that may hold under it, each given once. Absent, any household or
    /// actor.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holders: Vec<HolderKind>,
    /// The kinds of object held under it, at least one, each given once.
    pub objects: Vec<ObjectKind>,
    /// Whom a holding under it is held of.
    pub superior: Superior,
    /// How long a holding under it lasts.
    pub term: TenureTerm,
    /// What the holder keeps at the end of the term, for a term that ends other than by the
    /// night. Absent, nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keeps: Option<KeptShare>,
    /// The holder's rights. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rights: Option<Rights>,
    /// The conditions on a sale of a holding under it (M40), for a tenure whose holders may sell.
    /// Absent, none beyond the right to sell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sale: Option<Sale>,
    /// For a tenure of offices, the goods an actor gives the holder of an office held under it
    /// for each day of the holder's share. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portion: Option<Portion>,
    /// The capital the superior supplies at entry, returned in number at the end. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capital: Option<Capital>,
    /// Who bears the upkeep of the buildings on the object. Absent, the holder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upkeep: Option<Bearer>,
    /// Who bears the levies (M42) charged on the object other than its dues. Absent, the holder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub levies: Option<Bearer>,
    /// When a holding under it is forfeit to the superior. Absent, it is not forfeit by a rule of
    /// the tenure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forfeiture: Option<Forfeiture>,
    /// How the superior regrants a holding in hand, which may depend on a switch. Absent, it
    /// stays in hand, unworked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regrant: Option<Switched<Regrant>>,
    /// The rule of succession (M41) for a holding under it, which comes before the estate's, for
    /// a term that outlasts the holder. Absent, the holding passes by the estate's rule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub succession: Option<HoldingSuccession>,
}

impl Declared for Tenure {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A kind of holder that may hold under a tenure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum HolderKind {
    /// A household, authored or assigned to an open holding.
    Household {},
    /// An actor (M35).
    Actor {
        /// The kinds of actor, each given once. Absent, any kind.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        actor_kinds: Vec<Id>,
    },
    /// A household that is a member of a body.
    Member {
        /// The kind of actor of the body, which has members.
        actor_kind: Id,
    },
}

/// A kind of object held under a tenure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ObjectKind {
    /// A parcel.
    Parcel,
    /// A dwelling or a part of a building, down to a room, measured by floor area.
    Dwelling,
    /// A rural unit held whole.
    RuralUnit,
    /// An area of one kind of land in a rural unit.
    Land,
    /// A facility or place of business on another's land.
    Facility,
    /// An office (M36) or a share of one, counted in days of the year.
    Office,
    /// A place in a body.
    Place,
    /// The right to collect a levy (M42).
    Levy,
    /// The right to make and sell a good in one place.
    Monopoly,
}

impl ObjectKind {
    /// The kind as the ruleset writes it.
    fn name(self) -> &'static str {
        match self {
            Self::Parcel => "parcel",
            Self::Dwelling => "dwelling",
            Self::RuralUnit => "rural-unit",
            Self::Land => "land",
            Self::Facility => "facility",
            Self::Office => "office",
            Self::Place => "place",
            Self::Levy => "levy",
            Self::Monopoly => "monopoly",
        }
    }

    /// Whether an object of the kind has an area.
    pub(crate) fn has_area(self) -> bool {
        matches!(
            self,
            Self::Parcel | Self::Dwelling | Self::RuralUnit | Self::Land
        )
    }

    /// Whether an object of the kind carries buildings, whose upkeep someone bears.
    fn carries_buildings(self) -> bool {
        matches!(
            self,
            Self::Parcel | Self::Dwelling | Self::RuralUnit | Self::Facility
        )
    }
}

/// Whom a holding under a tenure is held of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Superior {
    /// No one, as full ownership is held.
    #[serde(rename = "none")]
    NoOne {},
    /// The holder of the holding it is held of, whoever that is, as a lease is held of a
    /// landlord.
    Any {},
    /// An actor of a kind, as a fief is held of a lord.
    Actor {
        /// The kind of actor, which, if a body, has a head.
        actor_kind: Id,
    },
    /// Actors that hold it jointly.
    Joint {
        /// The joint superiors, at least two, with shares that come to 1000.
        superiors: Vec<JointSuperior>,
    },
}

/// One of the joint superiors of a tenure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct JointSuperior {
    /// The kind of actor, given once, which, if a body, has a head.
    pub actor_kind: Id,
    /// Its share, in thousandths, from 1 to 999.
    pub share: Number<u32>,
}

/// How long a holding under a tenure lasts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum TenureTerm {
    /// For ever, passing to the holder's heirs.
    Heritable {},
    /// For a number of lives.
    Lives {
        /// The lives, at least 1.
        lives: Number<u32>,
    },
    /// For a number of years.
    Years {
        /// The years, at least 1.
        years: Number<u32>,
        /// The mark (M1) from which they run. Absent, from the day it is granted.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        start: Option<Id>,
    },
    /// At the superior's will.
    Will {},
    /// While the holder holds an office (M36).
    Office {
        /// The office.
        office: Id,
    },
    /// While the holder does the service the holding owes, a labour obligation (M33) that arises
    /// from holdings of the tenure.
    Service {},
    /// By the night, for a tenure of dwellings alone.
    Night {},
}

impl TenureTerm {
    /// Whether a holding on the term may be left by will: it outlasts the holder.
    fn outlasts_the_holder(&self) -> bool {
        match self {
            Self::Heritable {} | Self::Years { .. } => true,
            Self::Lives { lives } => lives.get() > 1,
            Self::Will {} | Self::Office { .. } | Self::Service {} | Self::Night {} => false,
        }
    }
}

/// What the holder keeps at the end of a term, as the planter of a vineyard kept half of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KeptShare {
    /// The share of the object, in thousandths, from 1 to 1000.
    pub share: Number<u32>,
    /// The tenure under which the holder then holds it: another tenure, open to every kind of
    /// object this one is.
    pub tenure: Id,
}

/// A holder's rights. Each flag is false if absent and may depend on a switch.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rights {
    /// To sell the holding (M40).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell: Option<Switched<bool>>,
    /// To let it to another, who holds of the holder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sublet: Option<Switched<bool>>,
    /// To pledge it as security for a loan (M49).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pledge: Option<Switched<bool>>,
    /// To leave it by will, for a term that outlasts the holder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bequeath: Option<Switched<bool>>,
    /// To give it up to the superior, for a tenure with a superior.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surrender: Option<Switched<bool>>,
    /// Whether a creditor may seize it (M49).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seizable: Option<Switched<bool>>,
    /// To divide it. Absent, it may not be divided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub divide: Option<Division>,
}

/// The right to divide a holding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Division {
    /// The size below which a part may not fall. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub floor: Option<Floor>,
}

/// The size below which a part of a divided holding may not fall.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Floor {
    /// An area, for a tenure of objects with an area.
    Area {
        /// The least area, in square metres, at least 1.
        at_least: Number<u32>,
    },
    /// An assessment (M39), where the assessment assesses holdings.
    Assessment {
        /// The least assessment, in the assessment's unit, at least 1.
        at_least: Number<u32>,
    },
    /// A frontage, for a tenure of parcels.
    Frontage {
        /// The least frontage, in metres, at least 1.
        at_least: Number<u32>,
    },
}

/// The goods an actor gives the holder of an office held under a tenure, for each day of the year
/// that the holder's share covers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Portion {
    /// The fund (M37) from whose stock they are given, which each kind of actor with an office
    /// filled by holding under the tenure declares.
    pub fund: Id,
    /// The goods, at least one.
    pub goods: Vec<PortionGood>,
}

/// A good of a portion, for each day of the share.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PortionGood {
    /// The good (M9), which is not a flow good, given once.
    pub good: Id,
    /// The quantity, at least 1, in thousandths of the good's unit or in items.
    pub quantity: Number<Quantity>,
}

/// The capital a superior supplies at entry, such as seed, a plough team, a flock or a boat,
/// which the holder returns in number at the end of the holding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Capital {
    /// The goods, at least one.
    pub goods: Vec<CapitalGood>,
    /// Who makes good what is lost beyond what is allowed. Absent, the holder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortfall: Option<Shortfall>,
}

/// A good of the capital a superior supplies.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CapitalGood {
    /// The good (M9), which is not a flow good, given once.
    pub good: Id,
    /// The quantity, at least 1, in thousandths of the good's unit or in items.
    pub quantity: Number<Quantity>,
    /// The share of it that the holder may lose in each year held without making it good, in
    /// thousandths from 1 to 999. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed: Option<Number<u32>>,
}

/// Who makes good the capital lost beyond what is allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Shortfall {
    /// The holder, who owes it to the superior as an obligation in each good that is short.
    Holder,
    /// The superior, who bears the loss.
    Superior,
}

/// Who bears the upkeep of the buildings on a holding's object, or the levies charged on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Bearer {
    /// The holder.
    Holder,
    /// The superior.
    Superior,
    /// A creditor in possession of the holding (M49) while there is one, and the holder
    /// otherwise.
    Creditor,
}

/// When a holding under a tenure is forfeit, falling in hand to the superior.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Forfeiture {
    /// The terms of its dues (M42) left unpaid, at least 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrears: Option<Number<u32>>,
    /// The years for which the object is left unused, at least 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disuse: Option<Number<u32>>,
    /// The holder's absence from the settlement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub absence: Option<Absence>,
    /// The switch and its values under which the superior may take the holding back by its own
    /// act.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub act: Option<SwitchCondition>,
}

/// The holder's absence, for which a holding is forfeit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Absence {
    /// The years of absence, at least 1.
    pub years: Number<u32>,
    /// Whether a member of the household who stays holds the holding for the absent holder, so
    /// that it is forfeit for absence only when the whole household is gone; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub substitute: bool,
}

/// How the superior regrants a holding in hand.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Regrant {
    /// To the heir of the last holder (M41), for a tenure that is not heritable.
    Heir {
        /// The charge the heir pays to enter, a levy (M42). Absent, none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        levy: Option<Id>,
        /// The share of heirs the superior refuses, in thousandths from 1 to 999. Absent, none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        refused: Option<Number<u32>>,
    },
    /// To the member of the body that is its superior with no land, or else with the least.
    Least {},
    /// To one who will do the service, a labour obligation (M33) that arises from holdings of
    /// the tenure.
    Service {},
    /// Let under the tenure to whoever will pay its dues.
    Let {
        /// How its dues are lowered while it stays vacant. Absent, they are not.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lowered: Option<Lowering>,
    },
    /// To the highest bidder, for a tenure for years or for lives.
    Bid {},
    /// Open to any taker once it has stayed in hand for a number of years.
    Taker {
        /// The years, at least 1.
        years: Number<u32>,
    },
    /// Kept in hand and worked.
    Kept {
        /// How it is worked.
        by: Working,
    },
}

/// How a vacant holding's dues are lowered while it stays vacant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Lowering {
    /// The share of the dues by which they are lowered each year, in thousandths from 1 to 1000.
    pub step: Number<u32>,
    /// The share of the dues below which they are not lowered, in thousandths from 0 to 999.
    pub floor: Number<u32>,
}

/// How a holding kept in hand is worked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Working {
    /// By the days of a labour obligation (M33) used on its creditor's holdings worked in hand
    /// and owed to the superior.
    Service {
        /// The labour obligation.
        obligation: Id,
    },
    /// By workers on a term of hire (M31) that is not retained.
    Hire {
        /// The term of hire.
        hire: Id,
    },
    /// By a lessee holding under another tenure.
    Lessee {
        /// The tenure, open to every kind of object this one is, and held of any holder or of a
        /// kind of actor this one is held of.
        tenure: Id,
    },
}

/// A kind of owner of a holding that the city document leaves open, held by an ordinary
/// household.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OwnerKind {
    /// The kind's identifier.
    pub id: Id,
    /// Whether the household that holds the object lets it to others rather than occupying it,
    /// as a private landlord does; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub lets: bool,
}

impl Declared for OwnerKind {
    fn id(&self) -> &Id {
        &self.id
    }
}

impl Tenure {
    /// Whether households may hold under it, any household or the members of a body.
    #[must_use]
    pub fn admits_households(&self) -> bool {
        self.holders.is_empty()
            || self.holders.iter().any(|holder| {
                matches!(holder, HolderKind::Household {} | HolderKind::Member { .. })
            })
    }

    /// Whether only households may hold under it, any household or the members of a body, and no
    /// actor.
    #[must_use]
    pub fn admits_only_households(&self) -> bool {
        !self.holders.is_empty()
            && self
                .holders
                .iter()
                .all(|holder| !matches!(holder, HolderKind::Actor { .. }))
    }

    /// Whether a household may hold under it whose head holds the statuses `held`, one in each
    /// dimension: households may, every one of the statuses holds property, and it is open to all
    /// of them. Whether the household is a member of a body is not known here, so a tenure under
    /// which only members may hold admits none.
    #[must_use]
    pub fn admits_household(&self, held: &[&Status], society: &SocietySection) -> bool {
        let households =
            self.holders.is_empty() || self.holders.contains(&HolderKind::Household {});
        households
            && held
                .iter()
                .all(|status| status.holds_property && self.admits_status(&status.id, society))
    }

    /// Whether the members of the body of the kind `body` may hold under it: any household or
    /// actor, households, or the members of that body.
    fn admits_members_of(&self, body: &Id) -> bool {
        self.holders.is_empty()
            || self.holders.iter().any(|holder| match holder {
                HolderKind::Household {} => true,
                HolderKind::Member { actor_kind } => actor_kind == body,
                HolderKind::Actor { .. } => false,
            })
    }

    /// Whether objects of the kind `object` are held under it.
    #[must_use]
    pub fn holds(&self, object: ObjectKind) -> bool {
        self.objects.contains(&object)
    }

    /// Whether a holding under it is held of an actor of the kind `actor_kind`, as its superior
    /// or one of its joint superiors.
    #[must_use]
    pub fn held_of(&self, actor_kind: &Id) -> bool {
        match &self.superior {
            Superior::Actor { actor_kind: kind } => kind == actor_kind,
            Superior::Joint { superiors } => superiors
                .iter()
                .any(|superior| superior.actor_kind == *actor_kind),
            Superior::NoOne {} | Superior::Any {} => false,
        }
    }

    /// Whether a holding under it is held of someone, so that it can fall in hand.
    #[must_use]
    pub fn has_superior(&self) -> bool {
        !matches!(self.superior, Superior::NoOne {})
    }

    /// Whether a holding under it may be held of whatever actor holds the holding above it, or of
    /// an actor of the kind `actor_kind`.
    fn held_of_any_or(&self, actor_kind: &Id) -> bool {
        matches!(self.superior, Superior::Any {}) || self.held_of(actor_kind)
    }

    /// Whether a household whose head holds the status `status` may hold under it, as far as its
    /// statuses say: its list does not close the status, and does not open only other statuses
    /// of the status's dimension.
    fn admits_status(&self, status: &Id, society: &SocietySection) -> bool {
        let dimension = |id: &Id| society.statuses.get(id.as_str()).map(|s| &s.dimension);
        match &self.statuses {
            None => true,
            Some(Access::Closed(closed)) => !closed.contains(status),
            Some(Access::Open(open)) => {
                open.contains(status)
                    || !open
                        .iter()
                        .any(|id| dimension(id).is_some() && dimension(id) == dimension(status))
            }
        }
    }
}

impl HoldingsSection {
    /// Whether a household of the class `class` can come to the rule of succession at `at`: the
    /// rule applies to some household of the class to which no earlier rule applies.
    #[must_use]
    pub fn reaches(&self, at: usize, class: &Id, society: &SocietySection) -> bool {
        reaches(&self.succession, at, class, society)
    }

    /// The declared tenure `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No tenure is declared with the identifier `id`.
    pub fn tenure(&self, id: &Id, field: &str) -> Result<&Tenure, FieldError> {
        self.tenures
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no tenure `{id}`")))
    }

    /// The declared tenure `id`, which households may hold under, or an error in the field
    /// `field`.
    fn household_tenure(&self, id: &Id, field: &str, why: &str) -> Result<&Tenure, FieldError> {
        let tenure = self.tenure(id, field)?;
        if tenure.admits_households() {
            Ok(tenure)
        } else {
            Err(FieldError::new(
                field,
                format!("households may not hold under `{id}`, so {why}"),
            ))
        }
    }

    /// Whether a household that is not yet a member of any of the bodies `joining` may come to
    /// hold under `tenure`: households may hold under it, or the members of a body that such a
    /// household can join. A body whose members are the holders under a tenure is joined by
    /// holding under that tenure; any other body is joined by its own rule.
    fn open_to_newcomers<'a>(
        &'a self,
        tenure: &'a Tenure,
        joining: &mut Vec<&'a Id>,
        actors: &'a ActorsSection,
    ) -> bool {
        if tenure.holders.is_empty()
            || tenure
                .holders
                .iter()
                .any(|holder| matches!(holder, HolderKind::Household {}))
        {
            return true;
        }
        tenure.holders.iter().any(|holder| {
            let HolderKind::Member { actor_kind } = holder else {
                return false;
            };
            if joining.contains(&actor_kind) {
                return false;
            }
            match actors
                .actors
                .get(actor_kind.as_str())
                .map(|body| &body.members)
            {
                Some(Some(Members::Holders { tenure: held })) => {
                    match self.tenures.get(held.as_str()) {
                        Some(held) => {
                            joining.push(actor_kind);
                            let open = self.open_to_newcomers(held, joining, actors);
                            joining.pop();
                            open
                        }
                        // An undeclared tenure is reported where the body names it.
                        None => true,
                    }
                }
                _ => true,
            }
        })
    }

    /// Checks the section against the sections checked before it: the section of society, whose
    /// statuses tenures are open or closed to and whose statuses, classes, bonds, transitions and
    /// ladders of wants rules of succession are checked against; the section of work, whose
    /// labour obligations are the service of a tenure held while it is done and work holdings
    /// kept in hand, as workers on its terms of hire do; the section of corporate actors, whose
    /// kinds of actor hold and are superiors under tenures and take estates without heirs, whose
    /// offices are held under them or while they are held, and whose funds give offices' portions
    /// and supply capital; the section of goods, whose goods make up portions and capital and may
    /// be the assessment's denomination; the section of production, whose kinds and grades of
    /// land are rated; the calendar, from whose marks terms run; and the switches, on which
    /// rights, forfeiture, regrant and surveys depend.
    ///
    /// # Errors
    ///
    /// The first field found that breaks a rule, with its path from the top of the file: each
    /// tenure, in the order of its fields, then each kind of owner, then the assessment, the
    /// price rule, first refusal, the sale of empty property, each grant and each rule of
    /// succession.
    pub fn validate(
        &self,
        terms: &TermsContext<'_>,
        production: &ProductionSection,
        society: &SocietySection,
        work: &WorkSection,
        actors: &ActorsSection,
    ) -> Result<(), FieldError> {
        let context = Context {
            holdings: self,
            terms,
            society,
            work,
            actors,
        };
        for tenure in &self.tenures {
            context
                .check_tenure(tenure)
                .map_err(|error| error.within(&format!("tenures[{}]", tenure.id)))?;
        }
        for kind in &self.owner_kinds {
            if kind.lets
                && !self
                    .tenures
                    .iter()
                    .any(|tenure| matches!(tenure.superior, Superior::Any {}))
            {
                return Err(FieldError::new(
                    format!("owner_kinds[{}].lets", kind.id),
                    "no tenure is held of any holder, so no one can hold of a household that \
                     lets",
                ));
            }
        }
        if let Some(assessment) = &self.assessment {
            let sections = Sections {
                terms,
                production,
                actors,
                price: self.price.as_ref(),
            };
            assessment
                .check(&sections)
                .map_err(|error| error.within("assessment"))?;
        }
        if let Some(price) = &self.price {
            price.check().map_err(|error| error.within("price"))?;
        }
        if let Some(refusal) = &self.first_refusal {
            check_refusal(refusal, self).map_err(|error| error.within("first_refusal"))?;
        }
        if let Some(empty) = &self.empty_property {
            check_empty_property(empty, self).map_err(|error| error.within("empty_property"))?;
        }
        let sections = GrantSections {
            holdings: self,
            production,
            society,
            actors,
        };
        for (at, grant) in self.grants.iter().enumerate() {
            grant
                .check(at, &sections)
                .map_err(|error| error.within(&format!("grants[{}]", grant.id)))?;
        }
        check_estates(&self.succession, &context).map_err(|error| error.within("succession"))?;
        Ok(())
    }

    /// Checks that the assessment gives what a reader in the field `field` needs, where without
    /// it `consequence` follows.
    fn read_assessment(
        &self,
        need: Need,
        field: &str,
        consequence: &str,
    ) -> Result<(), FieldError> {
        check_reader(self.assessment.as_ref(), need, field, consequence)
    }

    /// Checks that the ruleset declares an assessment, read in the field `field`, where without
    /// one `consequence` follows.
    pub(crate) fn check_assessment(
        &self,
        field: &str,
        consequence: &str,
    ) -> Result<(), FieldError> {
        self.read_assessment(Need::Any, field, consequence)
    }

    /// Checks that the assessment has bands, read in the field `field`, where without them
    /// `consequence` follows.
    pub(crate) fn check_band_scales(
        &self,
        field: &str,
        consequence: &str,
    ) -> Result<(), FieldError> {
        self.read_assessment(Need::Bands, field, consequence)
    }

    /// Whether the ruleset's assessment assesses holdings.
    pub(crate) fn assesses_holdings(&self) -> bool {
        self.assessment
            .as_ref()
            .is_some_and(|assessment| assessment.survey.assesses_holdings())
    }

    /// Checks that the assessment assesses holdings, read in the field `field`, where without
    /// such an assessment `consequence` follows.
    pub(crate) fn check_assesses_holdings(
        &self,
        field: &str,
        consequence: &str,
    ) -> Result<(), FieldError> {
        self.read_assessment(Need::Holdings, field, consequence)
    }

    /// Checks that `band` is a band of some scale of the assessment, read in the field `field`,
    /// where without bands `consequence` follows.
    pub(crate) fn check_band(
        &self,
        band: &Id,
        field: &str,
        consequence: &str,
    ) -> Result<(), FieldError> {
        self.read_assessment(Need::Bands, field, consequence)?;
        let declared = self.assessment.iter().any(|assessment| {
            assessment
                .bands
                .iter()
                .any(|scale| scale.bands.iter().any(|declared| declared.id == *band))
        });
        if declared {
            Ok(())
        } else {
            Err(FieldError::new(
                field,
                format!("no scale of the assessment has a band `{band}`"),
            ))
        }
    }

    /// Resolves the rules of succession, tenures and grants that `society.json` names: the rules
    /// that give the payment that the `marriage` rungs of classes' ladders of wants make, each
    /// applying to the class; the tenures of the holdings that classes' tests require, each open
    /// to households; the tenure by the night that dwelling shares let by the night need; and the
    /// grants that transitions give, each without an occasion of its own and under a tenure open
    /// to the statuses the transition gives.
    ///
    /// # Errors
    ///
    /// The first `marriage` rung whose payment no rule gives, the first dwelling share let by the
    /// night under no tenure, or the first tenure or grant that is not declared or cannot be what
    /// names it, with its path from the top of `society.json`.
    pub fn resolve_society(&self, society: &SocietySection) -> Result<(), FieldError> {
        let nightly = self
            .tenures
            .iter()
            .any(|tenure| tenure.term == (TenureTerm::Night {}) && tenure.admits_households());
        if let Some(share) = society.dwelling_shares.iter().find(|share| share.by_night)
            && !nightly
        {
            return Err(FieldError::new(
                format!("dwelling_shares[{}].by_night", share.id),
                "no tenure by the night is open to households",
            ));
        }
        for class in &society.classes {
            let ladders = class
                .ladder
                .iter()
                .map(|ladder| ("ladder".to_owned(), ladder))
                .chain(class.grades.iter().filter_map(|grade| {
                    grade
                        .ladder
                        .as_ref()
                        .map(|ladder| (format!("grades[{}].ladder", grade.id), ladder))
                }));
            for (field, ladder) in ladders {
                let Some(rung) = ladder
                    .rungs
                    .iter()
                    .find(|rung| rung.want == Want::Marriage {})
                else {
                    continue;
                };
                let paid = self.succession.iter().enumerate().any(|(at, rule)| {
                    rule.payment.is_some() && reaches(&self.succession, at, &class.id, society)
                });
                if !paid {
                    return Err(FieldError::new(
                        format!("classes[{}].{field}.rungs[{}].want", class.id, rung.id),
                        "no rule of succession that the class's households can come to gives a \
                         payment at a marriage",
                    ));
                }
            }
            for (at, test) in class.tests.iter().enumerate() {
                if let Some(test) = &test.tenure {
                    self.household_tenure(
                        &test.tenure,
                        &format!("classes[{}].tests[{at}].tenure.tenure", class.id),
                        "no household holds under it to meet the test",
                    )?;
                }
            }
        }
        for transition in &society.transitions {
            let Some(id) = &transition.grant else {
                continue;
            };
            let field = format!("transitions[{}].grant", transition.id);
            let (grant, tenure) = self.named_grant(id, &field)?;
            let given = std::iter::once(&transition.to).chain(&transition.also);
            if let Some(status) = given
                .into_iter()
                .find(|status| !tenure.admits_status(status, society))
            {
                return Err(FieldError::new(
                    field,
                    format!(
                        "`{}` is not open to `{status}`, which the transition gives, so the \
                         person granted `{id}` cannot hold it",
                        grant.tenure
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Resolves the grants made to members who leave kinds of institutional household: each
    /// without an occasion of its own, to a leaver who stays in the settlement, under a tenure
    /// open to the status of the bond a leaver enters, which holds property, and, for a leaver
    /// who enters no bond, where the kind names its members' statuses, to one of them that holds
    /// property.
    fn resolve_exits(
        &self,
        work: &WorkSection,
        society: &SocietySection,
    ) -> Result<(), FieldError> {
        for kind in &work.institutional_households {
            let Some(exit) = &kind.exit else {
                continue;
            };
            let Some(id) = &exit.grant else {
                continue;
            };
            let field = format!("institutional_households[{}].exit.grant", kind.id);
            let (grant, tenure) = self.named_grant(id, &field)?;
            let refused = match &exit.to {
                ExitTo::Away {} => Some(
                    "the leaver goes to another settlement, so holds no land granted here"
                        .to_owned(),
                ),
                ExitTo::Bond { bond } => society
                    .bonds
                    .get(bond.as_str())
                    .and_then(|bond| society.statuses.get(bond.status.as_str()))
                    .and_then(|status| {
                        if !status.holds_property {
                            Some(format!(
                                "the leaver holds `{}` under the bond `{bond}`, and a holder of \
                                 it holds no property, so cannot be granted land",
                                status.id
                            ))
                        } else if !tenure.admits_status(&status.id, society) {
                            Some(format!(
                                "`{}` is not open to `{}`, which the leaver holds under the bond \
                                 `{bond}`, so the leaver cannot hold `{id}`",
                                grant.tenure, status.id
                            ))
                        } else {
                            None
                        }
                    }),
                ExitTo::Home {} | ExitTo::Household {} => {
                    let statuses = kind
                        .members
                        .as_ref()
                        .map_or(&[][..], |members| members.statuses.as_slice());
                    let held = statuses.iter().any(|status| {
                        society
                            .statuses
                            .get(status.as_str())
                            .is_some_and(|status| status.holds_property)
                            && tenure.admits_status(status, society)
                    });
                    (!statuses.is_empty() && !held).then(|| {
                        format!(
                            "no status the members hold both holds property and is open under \
                             `{}`, so no leaver can hold `{id}`",
                            grant.tenure
                        )
                    })
                }
            };
            if let Some(message) = refused {
                return Err(FieldError::new(field, message));
            }
        }
        Ok(())
    }

    /// Resolves the tenures, the assessment and the grants that `work.json` names: the tenures of
    /// attached incomes, each open to households, and of the holdings from which labour
    /// obligations arise; the assessment that labour obligations' bases read, an assessment of
    /// holdings for a holding's and one with bands for an allotment by band; and the grants made
    /// to those who leave kinds of institutional household, against the statuses of `society`.
    ///
    /// # Errors
    ///
    /// The first tenure or grant that is not declared or cannot be what names it, or the first
    /// base that reads what the assessment does not give, with its path from the top of
    /// `work.json`.
    pub fn resolve_work(
        &self,
        work: &WorkSection,
        society: &SocietySection,
    ) -> Result<(), FieldError> {
        for term in &work.terms_of_hire {
            if let Some(Attached::Holding { tenure }) = &term.attached {
                self.household_tenure(
                    tenure,
                    &format!("terms_of_hire[{}].attached.tenure", term.id),
                    "no worker's household holds the income",
                )?;
            }
        }
        for obligation in &work.labour_obligations {
            if let LabourSource::Holding { tenure } = &obligation.source {
                let field = format!("labour_obligations[{}].source.tenure", obligation.id);
                let held = self.tenure(tenure, &field)?;
                if obligation.default == Some(Defaulting::Forfeit {}) && !held.has_superior() {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "`{tenure}` is held of no one, so a holding forfeit for days not \
                             served has no superior to fall to"
                        ),
                    ));
                }
            }
            let field = format!("labour_obligations[{}].base", obligation.id);
            match &obligation.base {
                LabourBase::Holding {
                    by: Some(Measure::Assessment),
                    ..
                } => self.read_assessment(
                    Need::Holdings,
                    &format!("{field}.by"),
                    "a holding has no assessment to measure it by",
                )?,
                LabourBase::Community {
                    allot: Allotment::Assessment,
                } => self.read_assessment(
                    Need::Any,
                    &format!("{field}.allot"),
                    "a household has no assessment to allot by",
                )?,
                LabourBase::Community {
                    allot: Allotment::Band,
                } => self.read_assessment(
                    Need::Bands,
                    &format!("{field}.allot"),
                    "a household has no band to allot by",
                )?,
                _ => {}
            }
        }
        self.resolve_exits(work, society)
    }

    /// Resolves the tenures and the assessment that `actors.json` names: the tenures of the
    /// holders who are the members of a body, each open to households and, for a body that
    /// reallots land, a tenure of land; those of the land a body lets and of the holdings whose
    /// dues and rents a fund receives, each held of any holder or of the kind of actor; those of
    /// offices filled by holding, each a tenure of offices; and the assessment that bodies' keys
    /// read, with bands for a key by band, and that offices make, with surveys.
    ///
    /// # Errors
    ///
    /// The first tenure that is not declared or cannot be what names it, or the first key or
    /// office that reads what the assessment does not give, with its path from the top of
    /// `actors.json`.
    pub fn resolve_actors(&self, actors: &ActorsSection) -> Result<(), FieldError> {
        for kind in &actors.actors {
            let within = |error: FieldError| error.within(&format!("actors[{}]", kind.id));
            match kind.rules.as_ref().and_then(|rules| rules.key) {
                Some(Key::Assessment) => self
                    .read_assessment(
                        Need::Any,
                        "rules.key",
                        "the members have no assessment to share by",
                    )
                    .map_err(within)?,
                Some(Key::Band) => self
                    .read_assessment(
                        Need::Bands,
                        "rules.key",
                        "the members have no band to share by",
                    )
                    .map_err(within)?,
                _ => {}
            }
            for office in &kind.offices {
                if office.assesses {
                    self.read_assessment(
                        Need::Surveys,
                        &format!("offices[{}].assesses", office.id),
                        "the office has no survey to make",
                    )
                    .map_err(within)?;
                }
            }
            let land = kind.rules.as_ref().and_then(|rules| rules.land.as_ref());
            if let Some(Members::Holders { tenure }) = &kind.members {
                let held = self
                    .household_tenure(tenure, "members.tenure", "it has no members")
                    .map_err(within)?;
                if !self.open_to_newcomers(held, &mut vec![&kind.id], actors) {
                    return Err(within(FieldError::new(
                        "members.tenure",
                        format!(
                            "only the members of bodies may hold under `{tenure}`, and each way \
                             into those bodies needs a holding under it first, so no household \
                             can become a member"
                        ),
                    )));
                }
                let forfeits = kind
                    .rules
                    .as_ref()
                    .and_then(|rules| rules.joint.as_ref())
                    .is_some_and(|joint| joint.on_default == Defaulted::Forfeit);
                if forfeits && !held.held_of_any_or(&kind.id) {
                    return Err(within(FieldError::new(
                        "rules.joint.default",
                        format!(
                            "the members hold under `{tenure}`, which is not held of any holder \
                             or of `{}`, so a forfeited holding cannot fall in hand to the body",
                            kind.id
                        ),
                    )));
                }
                if land.is_some_and(|land| land.reallotment.is_some())
                    && !held.holds(ObjectKind::Land)
                {
                    return Err(within(FieldError::new(
                        "rules.land.reallotment",
                        format!(
                            "the members hold under `{tenure}`, which is not a tenure of land, \
                             so there is no land to reallot"
                        ),
                    )));
                }
            }
            if let Some(lets) = land.and_then(|land| land.lets.as_ref()) {
                let tenure = self
                    .tenure(&lets.tenure, "rules.land.lets.tenure")
                    .map_err(within)?;
                if !tenure.held_of_any_or(&kind.id) {
                    return Err(within(FieldError::new(
                        "rules.land.lets.tenure",
                        format!(
                            "`{}` is not held of any holder or of `{}`, so the body cannot let \
                             land on it",
                            lets.tenure, kind.id
                        ),
                    )));
                }
            }
            for office in &kind.offices {
                if let Filling::Holding { tenure } = &office.filling {
                    let field = format!("offices[{}].filling.tenure", office.id);
                    let held = self.tenure(tenure, &field).map_err(within)?;
                    if !held.holds(ObjectKind::Office) {
                        return Err(within(FieldError::new(
                            field,
                            format!("`{tenure}` is not a tenure of offices"),
                        )));
                    }
                }
            }
            for fund in &kind.funds {
                for (at, revenue) in fund.revenues.iter().enumerate() {
                    if let Revenue::Holdings { tenure } = revenue {
                        let field = format!("funds[{}].revenues[{at}].tenure", fund.id);
                        let held = self.tenure(tenure, &field).map_err(within)?;
                        if !held.held_of_any_or(&kind.id) {
                            return Err(within(FieldError::new(
                                field,
                                format!(
                                    "`{tenure}` is not held of any holder or of `{}`, so no \
                                     dues or rents under it come to the fund",
                                    kind.id
                                ),
                            )));
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

/// The sections that a tenure is checked against.
struct Context<'a> {
    holdings: &'a HoldingsSection,
    terms: &'a TermsContext<'a>,
    society: &'a SocietySection,
    work: &'a WorkSection,
    actors: &'a ActorsSection,
}

impl Context<'_> {
    fn check_tenure(&self, tenure: &Tenure) -> Result<(), FieldError> {
        if let Some(statuses) = &tenure.statuses {
            self.check_statuses(tenure, statuses)
                .map_err(|error| error.within("statuses"))?;
        }
        self.check_holders(tenure)?;
        self.check_objects(tenure)?;
        self.check_superior(&tenure.superior)
            .map_err(|error| error.within("superior"))?;
        self.check_term(tenure)
            .map_err(|error| error.within("term"))?;
        if let Some(keeps) = &tenure.keeps {
            self.check_keeps(tenure, keeps)
                .map_err(|error| error.within("keeps"))?;
        }
        if let Some(rights) = &tenure.rights {
            self.check_rights(tenure, rights)
                .map_err(|error| error.within("rights"))?;
        }
        if let Some(sale) = &tenure.sale {
            check_sale(tenure, sale, self.terms.switches, self.actors)
                .map_err(|error| error.within("sale"))?;
        }
        if let Some(portion) = &tenure.portion {
            self.check_portion(tenure, portion)
                .map_err(|error| error.within("portion"))?;
        }
        if let Some(capital) = &tenure.capital {
            self.check_capital(tenure, capital)
                .map_err(|error| error.within("capital"))?;
        }
        if let Some(upkeep) = tenure.upkeep {
            if !tenure
                .objects
                .iter()
                .any(|object| object.carries_buildings())
            {
                return Err(FieldError::new(
                    "upkeep",
                    "the tenure holds no object that carries buildings",
                ));
            }
            check_bearer(tenure, upkeep).map_err(|error| error.within("upkeep"))?;
        }
        if let Some(levies) = tenure.levies {
            check_bearer(tenure, levies).map_err(|error| error.within("levies"))?;
        }
        if let Some(forfeiture) = &tenure.forfeiture {
            self.check_forfeiture(tenure, forfeiture)
                .map_err(|error| error.within("forfeiture"))?;
        }
        if let Some(regrant) = &tenure.regrant {
            if !tenure.has_superior() {
                return Err(FieldError::new(
                    "regrant",
                    "the tenure is held of no one, so no holding under it falls in hand",
                ));
            }
            regrant
                .check(self.terms.switches, |rule| self.check_regrant(tenure, rule))
                .map_err(|error| error.within("regrant"))?;
        }
        if let Some(succession) = &tenure.succession {
            self.check_succession(tenure, succession)
                .map_err(|error| error.within("succession"))?;
        }
        Ok(())
    }

    /// Whether a labour obligation arises from the holdings of the tenure `tenure`.
    fn owes_service(&self, tenure: &Id) -> bool {
        self.work.labour_obligations.iter().any(|obligation| {
            matches!(&obligation.source, LabourSource::Holding { tenure: held } if held == tenure)
        })
    }

    fn check_capital(&self, tenure: &Tenure, capital: &Capital) -> Result<(), FieldError> {
        match &tenure.superior {
            Superior::NoOne {} => {
                return Err(FieldError::new(
                    "",
                    "the tenure is held of no one, so no superior supplies capital",
                ));
            }
            Superior::Joint { .. } => {
                return Err(FieldError::new(
                    "",
                    "the tenure is held of joint superiors, and no one of them supplies capital",
                ));
            }
            Superior::Actor { actor_kind } => {
                let receives = self
                    .actors
                    .actor_kind(actor_kind, "")?
                    .funds
                    .iter()
                    .any(|fund| {
                        fund.revenues.iter().any(|revenue| {
                            matches!(revenue, Revenue::Holdings { tenure: held } if *held == tenure.id)
                        })
                    });
                if !receives {
                    return Err(FieldError::new(
                        "",
                        format!(
                            "no fund of `{actor_kind}` receives the dues and rents of holdings \
                             under the tenure, so none supplies the capital"
                        ),
                    ));
                }
            }
            Superior::Any {} => {}
        }
        if tenure.term == (TenureTerm::Night {}) {
            return Err(FieldError::new(
                "",
                "a lodging by the night is supplied no capital",
            ));
        }
        if capital.goods.is_empty() {
            return Err(FieldError::new("goods", "it supplies no good"));
        }
        for (at, supplied) in capital.goods.iter().enumerate() {
            let field = format!("goods[{at}]");
            if capital.goods[..at]
                .iter()
                .any(|earlier| earlier.good == supplied.good)
            {
                return Err(FieldError::new(
                    format!("{field}.good"),
                    format!("`{}` is given twice", supplied.good),
                ));
            }
            if self
                .terms
                .goods
                .good(&supplied.good, &format!("{field}.good"))?
                .is_flow()
            {
                return Err(FieldError::new(
                    format!("{field}.good"),
                    format!(
                        "`{}` is a flow good, which is not supplied from a stock",
                        supplied.good
                    ),
                ));
            }
            positive_quantity(&supplied.quantity, "a quantity")
                .map_err(|error| error.within(&format!("{field}.quantity")))?;
            if let Some(allowed) = &supplied.allowed {
                let within = |error: FieldError| error.within(&format!("{field}.allowed"));
                at_least_one(allowed, "an allowance").map_err(within)?;
                at_most(allowed, 999, "an allowance in thousandths").map_err(within)?;
                if capital.shortfall == Some(Shortfall::Superior) {
                    return Err(FieldError::new(
                        format!("{field}.allowed"),
                        "the superior bears the shortfall, so an allowance changes nothing",
                    ));
                }
            }
        }
        Ok(())
    }

    fn check_forfeiture(&self, tenure: &Tenure, forfeiture: &Forfeiture) -> Result<(), FieldError> {
        if !tenure.has_superior() {
            return Err(FieldError::new(
                "",
                "the tenure is held of no one, so a forfeit holding has no superior to fall to",
            ));
        }
        if *forfeiture == Forfeiture::default() {
            return Err(FieldError::new("", "it gives no condition"));
        }
        if let Some(arrears) = &forfeiture.arrears {
            at_least_one(arrears, "a number of terms").map_err(|error| error.within("arrears"))?;
        }
        if let Some(disuse) = &forfeiture.disuse {
            at_least_one(disuse, "a number of years").map_err(|error| error.within("disuse"))?;
        }
        if let Some(absence) = &forfeiture.absence {
            at_least_one(&absence.years, "a number of years")
                .map_err(|error| error.within("absence.years"))?;
        }
        if let Some(act) = &forfeiture.act {
            act.check(self.terms.switches)
                .map_err(|error| error.within("act"))?;
            if tenure.term == (TenureTerm::Will {}) {
                return Err(FieldError::new(
                    "act",
                    "the tenure is held at the superior's will, so it may take the holding back \
                     at any time",
                ));
            }
        }
        Ok(())
    }

    fn check_regrant(&self, tenure: &Tenure, rule: &Regrant) -> Result<(), FieldError> {
        match rule {
            Regrant::Heir { refused, .. } => {
                if tenure.term == (TenureTerm::Heritable {}) {
                    return Err(FieldError::new(
                        "",
                        "a heritable holding passes to the heir without a regrant",
                    ));
                }
                if let Some(refused) = refused {
                    let within = |error: FieldError| error.within("refused");
                    at_least_one(refused, "a share refused").map_err(within)?;
                    at_most(refused, 999, "a share refused").map_err(within)?;
                }
                Ok(())
            }
            Regrant::Least {} => self.check_least(tenure),
            Regrant::Service {} => {
                if self.owes_service(&tenure.id) {
                    Ok(())
                } else {
                    Err(FieldError::new(
                        "",
                        "no labour obligation arises from holdings of the tenure, so there is no \
                         service to do",
                    ))
                }
            }
            Regrant::Let { lowered } => {
                if let Some(lowered) = lowered {
                    let within = |error: FieldError| error.within("lowered.step");
                    at_least_one(&lowered.step, "a step").map_err(within)?;
                    at_most(&lowered.step, 1000, "a step in thousandths").map_err(within)?;
                    at_most(&lowered.floor, 999, "a floor in thousandths")
                        .map_err(|error| error.within("lowered.floor"))?;
                }
                Ok(())
            }
            Regrant::Bid {} => {
                if matches!(
                    tenure.term,
                    TenureTerm::Years { .. } | TenureTerm::Lives { .. }
                ) {
                    Ok(())
                } else {
                    Err(FieldError::new(
                        "",
                        "only a holding for years or for lives is let to a bidder for a term",
                    ))
                }
            }
            Regrant::Taker { years } => {
                at_least_one(years, "a number of years").map_err(|error| error.within("years"))
            }
            Regrant::Kept { by } => self
                .check_working(tenure, by)
                .map_err(|error| error.within("by")),
        }
    }

    /// Checks a regrant to the member of a body with no land or the least: some body of holders
    /// that the tenure is held of has members who hold land and may hold under the tenure.
    fn check_least(&self, tenure: &Tenure) -> Result<(), FieldError> {
        let mut first = None;
        for body in superior_kinds(&tenure.superior) {
            let Some(Some(Members::Holders { tenure: members })) = self
                .actors
                .actors
                .get(body.as_str())
                .map(|kind| &kind.members)
            else {
                continue;
            };
            let refused = if !self
                .holdings
                .tenures
                .get(members.as_str())
                .is_some_and(|held| held.holds(ObjectKind::Land))
            {
                Some(format!(
                    "the members of `{body}` hold under `{members}`, which is not a tenure of \
                     land, so no member has the least land"
                ))
            } else if !tenure.admits_members_of(body) {
                Some(format!(
                    "the members of `{body}` may not hold under the tenure, so it cannot be \
                     regranted to one"
                ))
            } else {
                None
            };
            match refused {
                None => return Ok(()),
                Some(message) => {
                    first.get_or_insert(message);
                }
            }
        }
        Err(FieldError::new(
            "",
            first.unwrap_or_else(|| {
                "the tenure is not held of a body of holders, so there is no member with the \
                 least land"
                    .to_owned()
            }),
        ))
    }

    fn check_working(&self, tenure: &Tenure, by: &Working) -> Result<(), FieldError> {
        match by {
            Working::Service { obligation } => {
                let owed = self.work.labour_obligation(obligation, "obligation")?;
                if owed.use_ != (LabourUse::Holding {}) {
                    return Err(FieldError::new(
                        "obligation",
                        format!("`{obligation}` is not used on holdings worked in hand"),
                    ));
                }
                let to_superior = match (&tenure.superior, &owed.creditor) {
                    (Superior::Any {}, Creditor::Household {} | Creditor::Actor { .. }) => true,
                    (_, Creditor::Actor { actor_kind }) => tenure.held_of(actor_kind),
                    _ => false,
                };
                if !to_superior {
                    return Err(FieldError::new(
                        "obligation",
                        format!(
                            "`{obligation}` is not owed to the superior, which keeps the holding \
                             in hand"
                        ),
                    ));
                }
                Ok(())
            }
            Working::Hire { hire } => {
                if matches!(
                    self.work.term_of_hire(hire, "hire")?.period,
                    Period::Retained { .. }
                ) {
                    return Err(FieldError::new(
                        "hire",
                        format!("`{hire}` is retained, so its workers are called only on summons"),
                    ));
                }
                Ok(())
            }
            Working::Lessee { tenure: lessee } => {
                if *lessee == tenure.id {
                    return Err(FieldError::new(
                        "tenure",
                        "the lessee holds under another tenure than the one kept in hand",
                    ));
                }
                let leased = self.holdings.tenure(lessee, "tenure")?;
                if let Some(object) = tenure.objects.iter().find(|object| !leased.holds(**object)) {
                    return Err(FieldError::new(
                        "tenure",
                        format!(
                            "`{lessee}` holds no `{}`, so a lessee cannot hold one under it",
                            object.name()
                        ),
                    ));
                }
                // A holding held of any holder may be in the hand of an actor of any kind.
                let of_superior = match tenure.superior {
                    Superior::Any {} => leased.has_superior(),
                    _ => {
                        matches!(leased.superior, Superior::Any {})
                            || superior_kinds(&tenure.superior).any(|kind| leased.held_of(kind))
                    }
                };
                if !of_superior {
                    return Err(FieldError::new(
                        "tenure",
                        format!(
                            "`{lessee}` is not held of any holder or of the superior, which keeps \
                             the holding in hand"
                        ),
                    ));
                }
                Ok(())
            }
        }
    }

    fn check_statuses(&self, tenure: &Tenure, statuses: &Access) -> Result<(), FieldError> {
        let (ids, field, open) = match statuses {
            Access::Open(ids) => (ids, "open", true),
            Access::Closed(ids) => (ids, "closed", false),
        };
        if ids.is_empty() {
            return Err(FieldError::new(field, "it names no status"));
        }
        check_unique(ids, field)?;
        for (at, id) in ids.iter().enumerate() {
            let field = format!("{field}[{at}]");
            let status = self.society.status(id, &field)?;
            if open && !status.holds_property {
                return Err(FieldError::new(
                    field,
                    format!("the holders of `{id}` do not hold property"),
                ));
            }
        }
        if !tenure.admits_households() {
            return Err(FieldError::new(
                "",
                "households may not hold under the tenure, so no status opens or closes it",
            ));
        }
        Ok(())
    }

    fn check_holders(&self, tenure: &Tenure) -> Result<(), FieldError> {
        let mut household = false;
        let mut actor = false;
        let mut bodies: Vec<&Id> = Vec::new();
        for (at, holder) in tenure.holders.iter().enumerate() {
            let field = format!("holders[{at}]");
            let twice = || FieldError::new(&field, "the kind of holder is given twice");
            match holder {
                HolderKind::Household {} => {
                    if household {
                        return Err(twice());
                    }
                    household = true;
                }
                HolderKind::Actor { actor_kinds } => {
                    if actor {
                        return Err(twice());
                    }
                    actor = true;
                    let field = format!("{field}.actor_kinds");
                    check_unique(actor_kinds, &field)?;
                    for (index, kind) in actor_kinds.iter().enumerate() {
                        self.actors.actor_kind(kind, &format!("{field}[{index}]"))?;
                    }
                }
                HolderKind::Member { actor_kind } => {
                    let field = format!("{field}.actor_kind");
                    if bodies.contains(&actor_kind) {
                        return Err(FieldError::new(
                            field,
                            format!("the members of `{actor_kind}` are given twice"),
                        ));
                    }
                    bodies.push(actor_kind);
                    self.actors.body(actor_kind, &field)?;
                }
            }
        }
        if household
            && let Some(at) = tenure
                .holders
                .iter()
                .position(|holder| matches!(holder, HolderKind::Member { .. }))
        {
            return Err(FieldError::new(
                format!("holders[{at}]"),
                "households may hold under the tenure, and the members of a body are households",
            ));
        }
        Ok(())
    }

    fn check_objects(&self, tenure: &Tenure) -> Result<(), FieldError> {
        if tenure.objects.is_empty() {
            return Err(FieldError::new("objects", "it holds no kind of object"));
        }
        for (at, object) in tenure.objects.iter().enumerate() {
            if tenure.objects[..at].contains(object) {
                return Err(FieldError::new(
                    format!("objects[{at}]"),
                    "the kind of object is given twice",
                ));
            }
        }
        if tenure.holds(ObjectKind::Office) && self.offices_held_under(&tenure.id).next().is_none()
        {
            return Err(FieldError::new(
                "objects",
                "no office is filled by holding under the tenure, so it holds no office",
            ));
        }
        Ok(())
    }

    /// The offices filled by holding under the tenure `tenure`, with their kinds of actor.
    fn offices_held_under<'b>(
        &'b self,
        tenure: &'b Id,
    ) -> impl Iterator<Item = &'b super::actors::ActorKind> + 'b {
        self.actors.actors.iter().filter(move |kind| {
            kind.offices.iter().any(
                |office| matches!(&office.filling, Filling::Holding { tenure: held } if held == tenure),
            )
        })
    }

    fn check_superior(&self, superior: &Superior) -> Result<(), FieldError> {
        match superior {
            Superior::NoOne {} | Superior::Any {} => Ok(()),
            Superior::Actor { actor_kind } => self.check_superior_kind(actor_kind, "actor_kind"),
            Superior::Joint { superiors } => {
                if superiors.len() < 2 {
                    return Err(FieldError::new(
                        "superiors",
                        "joint superiors are at least two",
                    ));
                }
                let mut total = 0;
                for (at, superior) in superiors.iter().enumerate() {
                    let field = format!("superiors[{at}]");
                    if superiors[..at]
                        .iter()
                        .any(|earlier| earlier.actor_kind == superior.actor_kind)
                    {
                        return Err(FieldError::new(
                            format!("{field}.actor_kind"),
                            format!("`{}` is given twice", superior.actor_kind),
                        ));
                    }
                    self.check_superior_kind(&superior.actor_kind, &format!("{field}.actor_kind"))?;
                    let within = |error: FieldError| error.within(&format!("{field}.share"));
                    at_least_one(&superior.share, "a share").map_err(within)?;
                    at_most(&superior.share, 999, "a share of a joint superior").map_err(within)?;
                    total += superior.share.get();
                }
                if total != 1000 {
                    return Err(FieldError::new(
                        "superiors",
                        format!("the shares come to {total}, not 1000"),
                    ));
                }
                Ok(())
            }
        }
    }

    /// Checks a kind of actor that is a superior: it is declared, and a body has a head to
    /// regrant its holdings in hand.
    fn check_superior_kind(&self, actor_kind: &Id, field: &str) -> Result<(), FieldError> {
        let kind = self.actors.actor_kind(actor_kind, field)?;
        if kind.is_body() && kind.rules.as_ref().is_none_or(|rules| rules.head.is_none()) {
            return Err(FieldError::new(
                field,
                format!("the body `{actor_kind}` has no head to regrant its holdings in hand"),
            ));
        }
        Ok(())
    }

    fn check_term(&self, tenure: &Tenure) -> Result<(), FieldError> {
        match &tenure.term {
            TenureTerm::Heritable {} => Ok(()),
            TenureTerm::Lives { lives } => {
                at_least_one(lives, "a number of lives").map_err(|error| error.within("lives"))
            }
            TenureTerm::Years { years, start } => {
                at_least_one(years, "a number of years").map_err(|error| error.within("years"))?;
                if let Some(start) = start
                    && self.terms.calendar.marks.get(start.as_str()).is_none()
                {
                    return Err(FieldError::new(
                        "start",
                        format!("there is no mark `{start}`"),
                    ));
                }
                Ok(())
            }
            TenureTerm::Will {} => {
                if matches!(tenure.superior, Superior::NoOne {}) {
                    return Err(FieldError::new(
                        "",
                        "the tenure is held of no one, so there is no superior at whose will it \
                         is held",
                    ));
                }
                Ok(())
            }
            TenureTerm::Office { office } => self.actors.office(office, "office").map(|_| ()),
            TenureTerm::Service {} => {
                if self.owes_service(&tenure.id) {
                    Ok(())
                } else {
                    Err(FieldError::new(
                        "",
                        "no labour obligation arises from holdings of the tenure, so they owe \
                         no service",
                    ))
                }
            }
            TenureTerm::Night {} => {
                if tenure
                    .objects
                    .iter()
                    .any(|object| *object != ObjectKind::Dwelling)
                {
                    return Err(FieldError::new(
                        "",
                        "only a dwelling is held by the night, and the tenure holds other \
                         objects",
                    ));
                }
                Ok(())
            }
        }
    }

    fn check_keeps(&self, tenure: &Tenure, keeps: &KeptShare) -> Result<(), FieldError> {
        match tenure.term {
            TenureTerm::Heritable {} => {
                return Err(FieldError::new(
                    "",
                    "a heritable term does not end, so there is no end at which to keep a share",
                ));
            }
            TenureTerm::Night {} => {
                return Err(FieldError::new(
                    "",
                    "a lodging by the night leaves no share of the dwelling",
                ));
            }
            _ => {}
        }
        at_least_one(&keeps.share, "a share").map_err(|error| error.within("share"))?;
        at_most(&keeps.share, 1000, "a share in thousandths")
            .map_err(|error| error.within("share"))?;
        if keeps.tenure == tenure.id {
            return Err(FieldError::new(
                "tenure",
                "the share is kept under another tenure than the one whose term ends",
            ));
        }
        let kept = self.holdings.tenure(&keeps.tenure, "tenure")?;
        if let Some(object) = tenure.objects.iter().find(|object| !kept.holds(**object)) {
            return Err(FieldError::new(
                "tenure",
                format!(
                    "`{}` holds no `{}`, so a share of one cannot be kept under it",
                    keeps.tenure,
                    object.name()
                ),
            ));
        }
        Ok(())
    }

    fn check_rights(&self, tenure: &Tenure, rights: &Rights) -> Result<(), FieldError> {
        if *rights == Rights::default() {
            return Err(FieldError::new("", "it gives no right"));
        }
        let switches = self.terms.switches;
        let flags = [
            (&rights.sell, "sell", None),
            (&rights.sublet, "sublet", None),
            (&rights.pledge, "pledge", None),
            (
                &rights.bequeath,
                "bequeath",
                (!tenure.term.outlasts_the_holder())
                    .then_some("the term does not outlast the holder, so the holding cannot be left by will"),
            ),
            (
                &rights.surrender,
                "surrender",
                matches!(tenure.superior, Superior::NoOne {})
                    .then_some("the tenure is held of no one, so there is no superior to give the holding up to"),
            ),
            (&rights.seizable, "seizable", None),
        ];
        for (flag, field, refused) in flags {
            if let Some(flag) = flag {
                flag.check(switches, |granted| match refused {
                    Some(message) if *granted => Err(FieldError::new("", message)),
                    _ => Ok(()),
                })
                .map_err(|error| error.within(field))?;
            }
        }
        if let Some(floor) = rights
            .divide
            .as_ref()
            .and_then(|divide| divide.floor.as_ref())
        {
            let (at_least, refused) = match floor {
                Floor::Area { at_least } => (
                    at_least,
                    (!tenure.objects.iter().any(|object| object.has_area()))
                        .then_some("the tenure holds no object with an area"),
                ),
                Floor::Assessment { at_least } => {
                    self.holdings.read_assessment(
                        Need::Holdings,
                        "divide.floor",
                        "a part has no assessment to fall below",
                    )?;
                    (at_least, None)
                }
                Floor::Frontage { at_least } => (
                    at_least,
                    (!tenure.holds(ObjectKind::Parcel))
                        .then_some("the tenure holds no parcel, which alone has a frontage"),
                ),
            };
            if let Some(message) = refused {
                return Err(FieldError::new("divide.floor", message));
            }
            at_least_one(at_least, "a floor")
                .map_err(|error| error.within("divide.floor.at_least"))?;
        }
        Ok(())
    }

    fn check_portion(&self, tenure: &Tenure, portion: &Portion) -> Result<(), FieldError> {
        if !tenure.holds(ObjectKind::Office) {
            return Err(FieldError::new(
                "",
                "the tenure holds no office, so no holder has a share of one",
            ));
        }
        for kind in self.offices_held_under(&tenure.id) {
            kind.fund(&portion.fund, "fund")?;
        }
        if portion.goods.is_empty() {
            return Err(FieldError::new("goods", "it gives no good"));
        }
        for (at, given) in portion.goods.iter().enumerate() {
            let field = format!("goods[{at}]");
            if portion.goods[..at]
                .iter()
                .any(|earlier| earlier.good == given.good)
            {
                return Err(FieldError::new(
                    format!("{field}.good"),
                    format!("`{}` is given twice", given.good),
                ));
            }
            if self
                .terms
                .goods
                .good(&given.good, &format!("{field}.good"))?
                .is_flow()
            {
                return Err(FieldError::new(
                    format!("{field}.good"),
                    format!(
                        "`{}` is a flow good, which is not given from a stock",
                        given.good
                    ),
                ));
            }
            positive_quantity(&given.quantity, "a quantity")
                .map_err(|error| error.within(&format!("{field}.quantity")))?;
        }
        Ok(())
    }
}

/// The kinds of actor a holding under a tenure with the superior `superior` is held of.
fn superior_kinds(superior: &Superior) -> impl Iterator<Item = &Id> {
    let (one, joint) = match superior {
        Superior::Actor { actor_kind } => (Some(actor_kind), &[][..]),
        Superior::Joint { superiors } => (None, superiors.as_slice()),
        Superior::NoOne {} | Superior::Any {} => (None, &[][..]),
    };
    one.into_iter()
        .chain(joint.iter().map(|superior| &superior.actor_kind))
}

/// Whether a right may be granted under some value of its switch.
pub(crate) fn may_be_granted(right: Option<&Switched<bool>>) -> bool {
    match right {
        None => false,
        Some(Switched::Fixed(granted)) => *granted,
        Some(Switched::BySwitch(by)) => {
            by.values.values().any(|granted| *granted) || by.default == Some(true)
        }
    }
}

/// Checks who bears the upkeep or the levies of a tenure's holdings: the superior only for a
/// tenure with one, and a creditor in possession only for one whose holdings may be pledged.
fn check_bearer(tenure: &Tenure, bearer: Bearer) -> Result<(), FieldError> {
    match bearer {
        Bearer::Holder => Ok(()),
        Bearer::Superior if !tenure.has_superior() => Err(FieldError::new(
            "",
            "the tenure is held of no one, so there is no superior to bear them",
        )),
        Bearer::Superior => Ok(()),
        Bearer::Creditor => {
            let rights = tenure.rights.as_ref();
            if may_be_granted(rights.and_then(|rights| rights.pledge.as_ref())) {
                Ok(())
            } else {
                Err(FieldError::new(
                    "",
                    "the holdings may never be pledged, so no creditor comes into possession",
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests;
