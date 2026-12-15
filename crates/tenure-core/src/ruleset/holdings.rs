//! Holdings (mechanism M38): the tenures on which holders have their objects, with who may hold
//! under each, whom it is held of, its term, the holder's rights and an office's portion, and the
//! kinds of owner of the holdings the city document leaves open. `docs/specs/ruleset.md`
//! specifies the encoding.
//!
//! The section is checked after the section of corporate actors, so the tenures that earlier
//! sections name are resolved against it in the final pass, by the `resolve_` methods of
//! [`HoldingsSection`].

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::actors::{ActorsSection, Filling, Members, Revenue};
use super::calendar::check_unique;
use super::goods::{at_least_one, is_false, positive_quantity};
use super::mechanisms::{Declarations, Declared};
use super::number::Number;
use super::obligation::TermsContext;
use super::society::{Access, SocietySection};
use super::switch::{Switched, at_most};
use super::work::{Attached, LabourSource, WorkSection};
use crate::document::Id;
use crate::fixed::Quantity;

/// The section's tenures (M38) and kinds of owner.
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
    /// For a tenure of offices, the goods an actor gives the holder of an office held under it
    /// for each day of the holder's share. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portion: Option<Portion>,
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
    fn has_area(self) -> bool {
        matches!(
            self,
            Self::Parcel | Self::Dwelling | Self::RuralUnit | Self::Land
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
    /// An assessment (M39).
    Assessment {
        /// The least assessment, in units of the assessment, at least 1.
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
    /// statuses tenures are open or closed to; the section of work, whose labour obligations are
    /// the service of a tenure held while it is done; the section of corporate actors, whose kinds
    /// of actor hold and are superiors under tenures, whose offices are held under them or while
    /// they are held, and whose funds give offices' portions; the section of goods, whose goods
    /// make up portions; the calendar, from whose marks terms run; and the switches, on which
    /// rights depend.
    ///
    /// # Errors
    ///
    /// The first field found that breaks a rule, with its path from the top of the file: each
    /// tenure, in the order of its fields, and then each kind of owner.
    pub fn validate(
        &self,
        terms: &TermsContext<'_>,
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
        Ok(())
    }

    /// Resolves the tenures that `society.json` names: those of the holdings that classes' tests
    /// require, each open to households; and those of the land that transitions grant, each a
    /// tenure of land open to households and to the statuses the transition gives, and held of
    /// no one, of any holder or of the kind of actor that grants it.
    ///
    /// # Errors
    ///
    /// The first tenure that is not declared or cannot be what names it, with its path from the
    /// top of `society.json`.
    pub fn resolve_society(&self, society: &SocietySection) -> Result<(), FieldError> {
        for class in &society.classes {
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
            let Some(land) = &transition.land else {
                continue;
            };
            let field = format!("transitions[{}].land.tenure", transition.id);
            let tenure = self.household_tenure(
                &land.tenure,
                &field,
                "no one granted land with the transition holds it",
            )?;
            if !tenure.holds(ObjectKind::Land) {
                return Err(FieldError::new(
                    field,
                    format!(
                        "`{}` is not a tenure of land, so no land is granted under it",
                        land.tenure
                    ),
                ));
            }
            if !matches!(tenure.superior, Superior::NoOne {}) && !tenure.held_of_any_or(&land.actor)
            {
                return Err(FieldError::new(
                    field,
                    format!(
                        "`{}` is held of another than `{}`, which grants the land from its own",
                        land.tenure, land.actor
                    ),
                ));
            }
            let given = std::iter::once(&transition.to).chain(&transition.also);
            if let Some(status) = given
                .into_iter()
                .find(|status| !tenure.admits_status(status, society))
            {
                return Err(FieldError::new(
                    field,
                    format!(
                        "`{}` is not open to `{status}`, which the transition gives, so the \
                         person granted the land cannot hold it",
                        land.tenure
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Resolves the tenures that `work.json` names: those of attached incomes, each open to
    /// households, and those of the holdings from which labour obligations arise.
    ///
    /// # Errors
    ///
    /// The first tenure that is not declared or cannot be what names it, with its path from the
    /// top of `work.json`.
    pub fn resolve_work(&self, work: &WorkSection) -> Result<(), FieldError> {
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
                self.tenure(
                    tenure,
                    &format!("labour_obligations[{}].source.tenure", obligation.id),
                )?;
            }
        }
        Ok(())
    }

    /// Resolves the tenures that `actors.json` names: those of the holders who are the members
    /// of a body, each open to households and, for a body that reallots land, a tenure of land;
    /// those of the land a body lets and of the holdings whose dues and rents a fund receives,
    /// each held of any holder or of the kind of actor; and those of offices filled by holding,
    /// each a tenure of offices.
    ///
    /// # Errors
    ///
    /// The first tenure that is not declared or cannot be what names it, with its path from the
    /// top of `actors.json`.
    pub fn resolve_actors(&self, actors: &ActorsSection) -> Result<(), FieldError> {
        for kind in &actors.actors {
            let within = |error: FieldError| error.within(&format!("actors[{}]", kind.id));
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
        if let Some(portion) = &tenure.portion {
            self.check_portion(tenure, portion)
                .map_err(|error| error.within("portion"))?;
        }
        Ok(())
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
                let owed = self.work.labour_obligations.iter().any(|obligation| {
                    matches!(&obligation.source, LabourSource::Holding { tenure: held } if *held == tenure.id)
                });
                if owed {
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
                Floor::Assessment { at_least } => (at_least, None),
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

#[cfg(test)]
mod tests;
