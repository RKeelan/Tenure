//! Settlements and works (mechanisms M52 to M59 and M65): the materials of roofs and walls; the
//! kinds of work (M55), building types among them, with what each building type is, and what
//! each kind costs to build and keep, who keeps it, where its labour and goods come from, who
//! starts it, and what it does; the street ranks (M54); the standings (M52) that places hold and
//! the kinds of settlement made of them; the building rules (M54) of jurisdictions and
//! standings; the foundation templates (M53) by which actors found places; and the private
//! building rule (M65) by which holders build without commands; and the kinds of water and
//! rules of water networks (M56), ground fields (M57), hazards (M58) and campaigns (M59).
//! `docs/specs/ruleset.md` specifies the encoding.
//!
//! The section is checked after the section of credit and deficit, so the kinds of work and
//! building types, standings and kinds of settlement that earlier sections name are resolved
//! against it in the final pass, by the `resolve_` methods of [`SettlementsSection`].

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::actors::{ActorsSection, Fund, Purpose, Restriction, SurplusStep};
use super::calendar::Calendar;
use super::credit::{CreditSection, DeficitStep};
use super::holdings::{HoldingsSection, PriceRule, Surveys};
use super::levies::{
    Benefit, CompulsionPeriod, CompulsoryQuantity, DueAmount, EndowmentPurpose, GiftKind,
    LeviesSection, LevyBase, LevyEvent, StandsFor, TollPoint,
};
use super::markets::{Attachment, MarketsSection};
use super::mechanisms::{Declarations, Declared};
use super::obligation::TermsContext;
use super::production::{Dependence, ProductionSection};
use super::society::{Entry, Prompt, SocietySection};
use super::switch::{Switches, TriggerCondition};
use super::work::{LabourUse, WorkSection};
use crate::document::Id;

mod building_rules;
mod campaigns;
mod fields;
mod foundations;
mod hazards;
mod private;
mod standings;
mod water;
mod works;

pub use building_rules::{
    AfterHazard, BuildingRule, Change, Distance, Encroachment, Equipment, Front,
    GroundEncroachment, Height, KeptBy, Limits, PlotChange, RuleScope, Separation, StatusForms,
    StreetEncroachment, Widening,
};

pub use campaigns::{
    Campaign, CampaignCapital, CampaignCaptives, CampaignDefeat, CampaignPlunder, CampaignRation,
    CampaignRemittance, CampaignReturns, CampaignService, CampaignSupply,
};

pub use fields::{FieldMitigation, FieldMitigationKind, FieldSource, FieldSourceKind, GroundField};

pub use foundations::{
    Agent, Allotment, Clearance, Foundation, FoundingLand, FoundingOutlay, FoundingWork, Layout,
    LotUnit, Lots, Package, Partner, Quarter, Settlers,
};

pub use hazards::{
    Fire, FireResponse, Hazard, HazardEvent, Ignition, LandDamage, Responders, Spread, Suppression,
    TractDamage,
};

pub use water::{
    Cutter, Lapse, Navigation, OutletClass, OutletServes, StaffedLoss, WaterAllotment, WaterGrants,
    WaterKind, WaterRole, WaterRules,
};

pub use private::{
    HomeSite, NewEstablishments, OwnHomes, PrivateBuilding, Response, Site, Surplus,
    SurplusResponse,
};

pub use standings::{
    Gain, Grantee, Loss, LumpSource, PlayerRole, Price, Requirements, SettlementKind, Standing,
    StandingScope,
};

pub use works::{
    BuildCost, BuildingType, Effect, FlowCapacity, GoodsInput, GoodsSupply, Keeper, KeeperFund,
    LabourInput, LabourSupply, Material, Materials, Outlay, Part, Ruin, RuinYears,
    ShareEstablishments, Starter, Stores, Storeys, WorkCondition, WorkForm, WorkKind, WorkUnit,
};

/// The section's materials, kinds of work (M55), street ranks (M54), standings and kinds of
/// settlement (M52), building rules (M54), foundation templates (M53), private building rule
/// (M65), water networks' rules (M56), ground fields (M57), hazards (M58) and campaigns (M59).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SettlementsSection {
    /// The materials of which roofs and walls may be built.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub materials: Declarations<Material>,
    /// The kinds of work (M55), building types among them.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub works: Declarations<WorkKind>,
    /// The street ranks (M54), highest first.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub street_ranks: Declarations<StreetRank>,
    /// The standings (M52), each a switch held for each place.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub standings: Declarations<Standing>,
    /// The kinds of settlement (M52), each a set of standings, tried in order.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub settlement_kinds: Declarations<SettlementKind>,
    /// The building rules (M54).
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub building_rules: Declarations<BuildingRule>,
    /// The foundation templates (M53).
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub foundations: Declarations<Foundation>,
    /// The private building rule (M65). Absent, no one builds without a command.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub private_building: Option<PrivateBuilding>,
    /// The kinds of water and the rules of water networks (M56). Absent, no kind of water is
    /// declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub water: Option<WaterRules>,
    /// The ground fields (M57), each with its sources and what lessens it.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub fields: Declarations<GroundField>,
    /// The kinds of hazard (M58).
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub hazards: Declarations<Hazard>,
    /// The campaigns (M59) that actors call.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub campaigns: Declarations<Campaign>,
}

/// A street rank (M54), such as a high street or a lane, which priors and building rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StreetRank {
    /// The rank's identifier.
    pub id: Id,
}

impl Declared for StreetRank {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The sections checked before settlements and works that its checks read.
pub(super) struct Sections<'a> {
    pub terms: &'a TermsContext<'a>,
    pub markets: &'a MarketsSection,
    pub society: &'a SocietySection,
    pub work: &'a WorkSection,
    pub actors: &'a ActorsSection,
    pub levies: &'a LeviesSection,
    pub production: &'a ProductionSection,
    pub holdings: &'a HoldingsSection,
    pub credit: &'a CreditSection,
}

impl SettlementsSection {
    /// The declared hazard `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No hazard is declared with the identifier `id`.
    pub fn hazard(&self, id: &Id, field: &str) -> Result<&Hazard, FieldError> {
        self.hazards
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no hazard `{id}`")))
    }

    /// The declared material `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No material is declared with the identifier `id`.
    pub fn material(&self, id: &Id, field: &str) -> Result<&Material, FieldError> {
        self.materials
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no material `{id}`")))
    }

    /// The declared kind of work `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No kind of work is declared with the identifier `id`.
    pub fn work(&self, id: &Id, field: &str) -> Result<&WorkKind, FieldError> {
        self.works
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no kind of work `{id}`")))
    }

    /// The declared standing `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No standing is declared with the identifier `id`.
    pub fn standing(&self, id: &Id, field: &str) -> Result<&Standing, FieldError> {
        self.standings
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no standing `{id}`")))
    }

    /// Checks that each of the kinds of settlement `kinds`, in the list `field`, is declared.
    fn settlement_kinds(&self, kinds: &[Id], field: &str) -> Result<(), FieldError> {
        for (at, kind) in kinds.iter().enumerate() {
            if self.settlement_kinds.get(kind.as_str()).is_none() {
                return Err(FieldError::new(
                    format!("{field}[{at}]"),
                    format!("there is no kind of settlement `{kind}`"),
                ));
            }
        }
        Ok(())
    }

    /// The declared building type `id`, or an error in the field `field` if there is none or the
    /// kind of work `id` is not a building type.
    ///
    /// # Errors
    ///
    /// No kind of work is declared with the identifier `id`, or it is not a building type.
    pub fn building_type(&self, id: &Id, field: &str) -> Result<&BuildingType, FieldError> {
        self.work(id, field)?
            .building()
            .ok_or_else(|| FieldError::new(field, format!("`{id}` is not a building type")))
    }

    /// Checks the section against the sections checked before it: the materials, and then the
    /// kinds of work, whose building types name the materials, the dwelling shares of the section
    /// of society, the kinds of establishment of the section of work, the kinds of store of the
    /// section of markets and the flow goods of the section of goods, and whose costs and keepers
    /// name marks, switches, goods, occupations, terms of hire, kinds of establishment, labour
    /// obligations, kinds of institutional household, funds, levies, compulsory purchases,
    /// remittances and gifts, and whose effects name the kinds of leg of the section of markets;
    /// then the standings, which name the switches, kinds of actor, funds, levies, remittances and
    /// kinds of work; then the kinds of settlement, which name the standings; then the building
    /// rules, which name the switches, kinds of actor, standings, street ranks, materials,
    /// statuses, kinds of work, goods and levies; then the foundation templates, which name the
    /// switches, kinds of actor, offices, funds, grants, kinds of work, standings, statuses,
    /// occupations, kinds of institutional household and conversions of land; and last that
    /// each standing gained by foundation is one a foundation template's package begins with;
    /// then the private building rule, which names the classes, kinds of actor, funds and kinds
    /// of loan; then that the private building rule and the kinds of work it starts name each
    /// other, each such kind charged a rent by dwelling; then the kinds of water and the rules
    /// of water networks, which name the occupations, kinds of establishment, kinds of leg, goods
    /// and levies; then that the kinds of source and channel that the kinds of work's
    /// effects name are kinds of water of those roles; then the ground fields, which name
    /// kinds of work, kinds of establishment, goods, kinds of water, kinds of land, materials,
    /// marks, occupations and building rules; then the hazards, which name ground fields,
    /// building types, marks, materials, kinds of institutional household, labour obligations,
    /// building rules, kinds of work and rules of default; then the campaigns, which name
    /// actors, marks, labour obligations, labour groups, statuses, terms of hire, institutional
    /// households, goods, occupations, compulsory purchases, bonds, transitions, remittances
    /// and grants.
    ///
    /// # Errors
    ///
    /// The first field, in the order materials, kinds of work, standings, kinds of settlement,
    /// building rules, foundation templates, the standings they begin with, the private building
    /// rule, the kinds of work it starts, the water networks' rules, the effects that name kinds
    /// of water, ground fields, hazards and campaigns, that breaks a rule, with its path from the top of the
    /// file.
    pub(super) fn validate(&self, sections: &Sections<'_>) -> Result<(), FieldError> {
        for material in &self.materials {
            works::check_material(material)
                .map_err(|error| error.within(&format!("materials[{}]", material.id)))?;
        }
        for work in &self.works {
            works::check_work(work, self, sections)
                .map_err(|error| error.within(&format!("works[{}]", work.id)))?;
        }
        for standing in &self.standings {
            standings::check_standing(standing, self, sections)
                .map_err(|error| error.within(&format!("standings[{}]", standing.id)))?;
        }
        let kinds = self.settlement_kinds.iter().as_slice();
        for (at, kind) in kinds.iter().enumerate() {
            standings::check_settlement_kind(kinds, at, self)
                .map_err(|error| error.within(&format!("settlement_kinds[{}]", kind.id)))?;
        }
        for rule in &self.building_rules {
            building_rules::check_rule(rule, self, sections)
                .map_err(|error| error.within(&format!("building_rules[{}]", rule.id)))?;
        }
        for foundation in &self.foundations {
            foundations::check_foundation(foundation, self, sections)
                .map_err(|error| error.within(&format!("foundations[{}]", foundation.id)))?;
        }
        foundations::check_founded_standings(self)?;
        if let Some(rule) = &self.private_building {
            private::check_private(rule, self, sections)
                .map_err(|error| error.within("private_building"))?;
        }
        private::check_private_starts(self, sections)?;
        if let Some(water) = &self.water {
            water::check_water(water, sections).map_err(|error| error.within("water"))?;
        }
        self.check_water_effects()?;
        for field in &self.fields {
            fields::check_field(field, self, sections)
                .map_err(|error| error.within(&format!("fields[{}]", field.id)))?;
        }
        for hazard in &self.hazards {
            hazards::check_hazard(hazard, self, sections)
                .map_err(|error| error.within(&format!("hazards[{}]", hazard.id)))?;
        }
        for campaign in &self.campaigns {
            campaigns::check_campaign(campaign, sections)
                .map_err(|error| error.within(&format!("campaigns[{}]", campaign.id)))?;
        }
        Ok(())
    }

    /// Resolves the kinds of settlement that the marks of `time.json` apply to, and the kinds of
    /// work and hazards its triggers read.
    ///
    /// # Errors
    ///
    /// An undeclared kind of settlement, kind of work or hazard, or a kind of work without
    /// yearly upkeep, with its path from the top of `time.json`.
    pub fn resolve_time(&self, calendar: &Calendar, switches: &Switches) -> Result<(), FieldError> {
        for mark in &calendar.marks {
            self.settlement_kinds(
                &mark.settlement_kinds,
                &format!("calendar.marks[{}].settlement_kinds", mark.id),
            )?;
        }
        for switch in switches {
            for trigger in &switch.triggers {
                let path = |field| {
                    format!(
                        "switches[{}].triggers[{}].condition.{field}",
                        switch.id, trigger.id
                    )
                };
                match &trigger.condition {
                    TriggerCondition::Work { work_kind, .. } => {
                        self.work_with_upkeep(work_kind, &path("work_kind"))?;
                    }
                    TriggerCondition::Hazard { hazard, .. } => {
                        self.hazard(hazard, &path("hazard"))?;
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /// Resolves the kinds of work on which the kinds of land of `production.json` depend, and
    /// without which its conversions of land cannot be made; and the water sources that it
    /// names, each a kind of water that is a source.
    ///
    /// # Errors
    ///
    /// An undeclared kind of work or water, a land dependence on a kind of work without yearly
    /// upkeep, or a kind of water that is not a source, with its path from the top of
    /// `production.json`.
    pub fn resolve_production(&self, production: &ProductionSection) -> Result<(), FieldError> {
        self.resolve_water_sources(production)?;
        let Some(land_use) = &production.land_use else {
            return Ok(());
        };
        for kind in &land_use.kinds {
            if let Some(Dependence::Work { work_kind, .. }) = &kind.depends_on {
                self.work_with_upkeep(
                    work_kind,
                    &format!("land_use.kinds[{}].depends_on.work_kind", kind.id),
                )?;
            }
        }
        for conversion in &land_use.conversions {
            if let Some(work_kind) = &conversion.work_kind {
                self.work(
                    work_kind,
                    &format!("land_use.conversions[{}].work_kind", conversion.id),
                )?;
            }
        }
        Ok(())
    }

    /// Resolves the kinds of work at which the forms of market of `markets.json` are held, each a
    /// building type or open ground, and its kinds of store that lie in buildings: some building
    /// type lists each among its stores.
    ///
    /// # Errors
    ///
    /// The first kind of work that is not declared or on which no market can be held, or kind of
    /// store that lies in buildings and that no building type lists, with its path from the top of
    /// `markets.json`.
    pub fn resolve_markets(&self, markets: &MarketsSection) -> Result<(), FieldError> {
        for form in &markets.forms {
            for (at, place) in form.places.iter().flatten().enumerate() {
                let field = format!("forms[{}].places[{at}]", form.id);
                let work = self.work(place, &field)?;
                if !work.stands_on_parcel() {
                    let message = format!(
                        "`{place}` is neither a building type nor open ground, so no market is \
                         held there"
                    );
                    return Err(FieldError::new(field, message));
                }
            }
        }
        for store in &markets.stores {
            let Some(at) = store
                .attached
                .iter()
                .position(|place| *place == (Attachment::Building {}))
            else {
                continue;
            };
            let listed = self
                .works
                .iter()
                .filter_map(WorkKind::building)
                .any(|building| building.has_store(&store.id));
            if !listed {
                return Err(FieldError::new(
                    format!("stores[{}].attached[{at}]", store.id),
                    format!(
                        "no building type lists `{}` among its stores, so none lies in a building",
                        store.id
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Resolves the dwellings that the classes of `society.json` seek: each is a share of a
    /// building type that the type may be divided into. Captive bonds and campaign prompts
    /// each need a campaign that uses them.
    ///
    /// # Errors
    ///
    /// The first incompatible dwelling, captive bond or campaign prompt, with its path from
    /// the top of `society.json`.
    pub fn resolve_society(&self, society: &SocietySection) -> Result<(), FieldError> {
        for class in &society.classes {
            for (at, dwelling) in class.dwellings.iter().enumerate() {
                let field = format!("classes[{}].dwellings[{at}]", class.id);
                let building =
                    self.building_type(&dwelling.building_type, &format!("{field}.building_type"))?;
                if !building.has_share(&dwelling.share) {
                    return Err(FieldError::new(
                        format!("{field}.share"),
                        format!(
                            "`{}` is not divided into dwellings of the share `{}`",
                            dwelling.building_type, dwelling.share
                        ),
                    ));
                }
            }
        }
        for bond in &society.bonds {
            if bond.entry.contains(&Entry::Captives {})
                && !self.campaigns.iter().any(|campaign| {
                    campaign
                        .returns
                        .as_ref()
                        .and_then(|returns| returns.captives.as_ref())
                        .is_some_and(|captives| captives.bond == bond.id)
                })
            {
                return Err(FieldError::new(
                    format!("bonds[{}].entry", bond.id),
                    "no campaign returns captives under this bond",
                ));
            }
        }
        for transition in &society.transitions {
            if let Prompt::Campaign { captives, .. } = &transition.prompt {
                let returns = self
                    .campaigns
                    .iter()
                    .filter_map(|campaign| campaign.returns.as_ref())
                    .filter(|returns| returns.transitions.contains(&transition.id));
                let field = format!("transitions[{}].prompt", transition.id);
                if returns.clone().next().is_none() {
                    return Err(FieldError::new(field, "no campaign gives this transition"));
                }
                if captives.is_some()
                    && !returns
                        .into_iter()
                        .any(|returns| returns.captives.is_some())
                {
                    return Err(FieldError::new(
                        format!("{field}.captives"),
                        "no campaign giving this transition returns captives",
                    ));
                }
            }
        }
        Ok(())
    }

    /// Resolves the kinds of settlement in which the rates of the terms of hire of `work.json` are
    /// paid, the building types that house its kinds of institutional household, and the kinds of
    /// work and campaigns in which its labour obligations are used.
    ///
    /// # Errors
    ///
    /// The first kind of settlement, building type or kind of work that is not declared, or a
    /// kind of work named as a building that is not a building type, with its path from the top
    /// of `work.json`, or an armed-service obligation owing days that no campaign calls on.
    pub fn resolve_work(&self, work: &WorkSection) -> Result<(), FieldError> {
        for term in &work.terms_of_hire {
            let Some(pay) = &term.pay else { continue };
            for (at, rate) in pay.rates.iter().enumerate() {
                self.settlement_kinds(
                    &rate.settlement_kinds,
                    &format!(
                        "terms_of_hire[{}].pay.rates[{at}].settlement_kinds",
                        term.id
                    ),
                )?;
            }
        }
        for obligation in &work.labour_obligations {
            if let LabourUse::Work { work: kind, upkeep } = &obligation.use_ {
                let field = format!("labour_obligations[{}].use.work", obligation.id);
                if *upkeep {
                    self.work_with_upkeep(kind, &field)?;
                } else {
                    self.work(kind, &field)?;
                }
            }
            if matches!(obligation.use_, LabourUse::ArmedService {})
                && obligation.keep.is_none()
                && !self.campaigns.iter().any(|campaign| {
                    campaign
                        .service
                        .iter()
                        .any(|call| call.obligation == obligation.id)
                })
            {
                return Err(FieldError::new(
                    format!("labour_obligations[{}].use", obligation.id),
                    "no campaign calls on this armed-service obligation",
                ));
            }
        }
        for kind in &work.institutional_households {
            if let Some(building) = &kind.building {
                self.building_type(
                    building,
                    &format!("institutional_households[{}].building", kind.id),
                )?;
            }
        }
        Ok(())
    }

    /// Resolves the kinds of work that the funds of `actors.json` pay to build and keep, are
    /// restricted to, or build from their surplus.
    ///
    /// # Errors
    ///
    /// The first kind of work that is not declared, with its path from the top of `actors.json`.
    pub fn resolve_actors(&self, actors: &ActorsSection) -> Result<(), FieldError> {
        for kind in &actors.actors {
            for fund in &kind.funds {
                self.resolve_fund(fund).map_err(|error| {
                    error.within(&format!("actors[{}].funds[{}]", kind.id, fund.id))
                })?;
            }
        }
        Ok(())
    }

    /// Resolves the kinds of work that the fund `fund` names.
    fn resolve_fund(&self, fund: &Fund) -> Result<(), FieldError> {
        for charge in &fund.charges {
            let field = format!("charges[{}].purpose.work", charge.id);
            match &charge.purpose {
                Purpose::Upkeep { work } => {
                    self.work_with_upkeep(work, &field)?;
                }
                Purpose::Building { work } => {
                    self.work(work, &field)?;
                }
                _ => {}
            }
        }
        if let Some(Restriction::Term { work, .. }) = &fund.restriction {
            self.work(work, "restriction.work")?;
        }
        for (at, step) in fund.surplus.iter().enumerate() {
            if let SurplusStep::Build { work } = step {
                self.work(work, &format!("surplus[{at}].work"))?;
            }
        }
        Ok(())
    }

    /// Resolves a reference that requires a kind of work with yearly upkeep.
    fn work_with_upkeep(&self, work: &Id, field: &str) -> Result<&WorkKind, FieldError> {
        let kind = self.work(work, field)?;
        if kind.upkeep.is_none() {
            return Err(FieldError::new(
                field,
                format!("`{work}` has no yearly upkeep"),
            ));
        }
        Ok(kind)
    }

    /// Resolves the works at which the levies of `levies.json` take tolls, each a work that
    /// does not stand on a parcel; the building types, shares and kinds of settlement by which
    /// its dues charge rent; the kinds of settlement for which its levies are collected; the
    /// standings that its remittances stand for; and the kinds of work that its gifts pay for.
    ///
    /// # Errors
    ///
    /// The first kind of work, building type, kind of settlement or standing that is not declared
    /// or cannot be what names it, with its path from the top of `levies.json`.
    pub fn resolve_levies(
        &self,
        levies: &LeviesSection,
        switches: &Switches,
    ) -> Result<(), FieldError> {
        for levy in &levies.levies {
            let within = |error: FieldError| error.within(&format!("levies[{}].base", levy.id));
            match &levy.base {
                LevyBase::Event(event) => {
                    if let LevyEvent::Passage {
                        point: TollPoint::Work { work },
                    } = &event.event
                    {
                        self.resolve_toll(work).map_err(within)?;
                    }
                }
                LevyBase::Due(due) => {
                    if let DueAmount::Dwelling { rates } = &due.amount {
                        for (at, rate) in rates.iter().enumerate() {
                            let field = format!("amount.rates[{at}]");
                            self.settlement_kinds(
                                &rate.settlement_kinds,
                                &format!("{field}.settlement_kinds"),
                            )
                            .map_err(within)?;
                            let Some(building_type) = &rate.building_type else {
                                continue;
                            };
                            let building = self
                                .building_type(building_type, &format!("{field}.building_type"))
                                .map_err(within)?;
                            if let Some(share) = &rate.share
                                && !building.has_share(share)
                            {
                                return Err(within(FieldError::new(
                                    format!("{field}.share"),
                                    format!(
                                        "`{building_type}` is not divided into dwellings of the \
                                         share `{share}`"
                                    ),
                                )));
                            }
                        }
                    }
                }
                _ => {}
            }
            if let Some(collection) = &levy.collection {
                collection
                    .check(switches, |ways| {
                        for (at, way) in ways.iter().enumerate() {
                            self.settlement_kinds(
                                &way.settlement_kinds,
                                &format!("[{at}].settlement_kinds"),
                            )?;
                        }
                        Ok(())
                    })
                    .map_err(|error| error.within(&format!("levies[{}].collection", levy.id)))?;
            }
        }
        for remittance in &levies.remittances {
            if let Some(StandsFor::Standing { standing }) = &remittance.stands_for {
                self.standing(
                    standing,
                    &format!("remittances[{}].stands_for.standing", remittance.id),
                )?;
            }
        }
        for compulsion in &levies.compulsions {
            if let Some(CompulsionPeriod::Campaign { campaign }) = &compulsion.during {
                let campaign = self.campaign(
                    campaign,
                    &format!("compulsions[{}].during.campaign", compulsion.id),
                )?;
                if matches!(compulsion.quantity, CompulsoryQuantity::Need {})
                    && !campaign.rations.iter().any(|ration| {
                        matches!(&ration.source, CampaignSupply::Compulsory { purchase } if *purchase == compulsion.id)
                    })
                {
                    return Err(FieldError::new(
                        format!("compulsions[{}].quantity.kind", compulsion.id),
                        "the campaign names no ration supplied by this purchase",
                    ));
                }
            }
        }
        for gift in &levies.gifts {
            let field = format!("gifts[{}].kind", gift.id);
            match &gift.kind {
                GiftKind::Endowment {
                    purpose,
                    restriction,
                    ..
                } => {
                    if let EndowmentPurpose::Works { work } = purpose {
                        self.work(work, &format!("{field}.purpose.work"))?;
                    }
                    if let Restriction::Term { work, .. } = restriction {
                        self.work(work, &format!("{field}.restriction.work"))?;
                    }
                }
                GiftKind::Benefaction {
                    pays_for: Benefit::Work { work },
                } => {
                    self.work(work, &format!("{field}.pays_for.work"))?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Resolves the kinds of settlement to which the intervals of survey and the scales of bands of
    /// the assessment of `holdings.json` apply, and those of the rates of its price rule; and
    /// checks that each kind of actor that grants holdings at a foundation founds with some
    /// foundation template, and that each grant without an occasion is named.
    ///
    /// # Errors
    ///
    /// The first unnamed grant without an occasion, undeclared kind of settlement or grant at
    /// a foundation by an actor kind with no template, with its path from the top of
    /// `holdings.json`.
    pub fn resolve_holdings(
        &self,
        holdings: &HoldingsSection,
        society: &SocietySection,
        work: &WorkSection,
    ) -> Result<(), FieldError> {
        for grant in &holdings.grants {
            if grant.occasion.is_none()
                && !society
                    .transitions
                    .iter()
                    .any(|transition| transition.grant.as_ref() == Some(&grant.id))
                && !work.institutional_households.iter().any(|kind| {
                    kind.exit.as_ref().and_then(|exit| exit.grant.as_ref()) == Some(&grant.id)
                })
                && !self
                    .campaigns
                    .iter()
                    .filter_map(|campaign| campaign.returns.as_ref())
                    .any(|returns| returns.grants.contains(&grant.id))
            {
                return Err(FieldError::new(
                    format!("grants[{}]", grant.id),
                    "it has no occasion, and no transition, kind of institutional household or \
                     campaign names it, so it is never made",
                ));
            }
        }
        if let Some(assessment) = &holdings.assessment {
            if let Some(Surveys::Every { intervals }) = &assessment.surveys {
                for (at, interval) in intervals.iter().enumerate() {
                    self.settlement_kinds(
                        &interval.settlement_kinds,
                        &format!("assessment.surveys.intervals[{at}].settlement_kinds"),
                    )?;
                }
            }
            for (at, scale) in assessment.bands.iter().enumerate() {
                self.settlement_kinds(
                    &scale.settlement_kinds,
                    &format!("assessment.bands[{at}].settlement_kinds"),
                )?;
            }
        }
        if let Some(PriceRule::Area { rates }) = &holdings.price {
            for (at, rate) in rates.iter().enumerate() {
                self.settlement_kinds(
                    &rate.settlement_kinds,
                    &format!("price.rates[{at}].settlement_kinds"),
                )?;
            }
        }
        foundations::check_foundation_grants(self.foundations.iter().as_slice(), holdings)
    }

    /// Resolves the kinds of settlement covered by acts of remission and checks whether
    /// funds following a deficit rule can skip the upkeep of their works.
    ///
    /// # Errors
    ///
    /// An undeclared kind of settlement or an upkeep step for a fund whose works have no
    /// upkeep, with its path from the top of `credit.json`.
    pub fn resolve_credit(
        &self,
        credit: &CreditSection,
        actors: &ActorsSection,
    ) -> Result<(), FieldError> {
        for actor in &actors.actors {
            for fund in &actor.funds {
                let Some(rule) = fund
                    .deficit
                    .as_ref()
                    .and_then(|id| credit.deficits.get(id.as_str()))
                else {
                    continue;
                };
                let Some(at) = rule
                    .steps
                    .iter()
                    .position(|step| matches!(step, DeficitStep::Upkeep {}))
                else {
                    continue;
                };
                let mut works = self
                    .works
                    .iter()
                    .filter(|work| work.keeper.is_fund(&actor.id, &fund.id));
                if let Some(first) = works.next()
                    && first.upkeep.is_none()
                    && works.all(|work| work.upkeep.is_none())
                    && !fund
                        .charges
                        .iter()
                        .any(|charge| matches!(charge.purpose, Purpose::Upkeep { .. }))
                {
                    return Err(FieldError::new(
                        format!("deficits[{}].steps[{at}]", rule.id),
                        format!(
                            "`{}` follows the rule but its works have no yearly upkeep",
                            fund.id
                        ),
                    ));
                }
            }
        }
        for act in &credit.acts {
            self.settlement_kinds(
                &act.settlement_kinds,
                &format!("acts[{}].settlement_kinds", act.id),
            )?;
        }
        Ok(())
    }

    /// Resolves the kind of work `work` at which a toll is taken: goods pass any work but one
    /// that stands on a parcel, a building or open ground, which they enter rather than pass, or
    /// at a point, which stands on no route.
    fn resolve_toll(&self, work: &Id) -> Result<(), FieldError> {
        let field = "event.point.work";
        let found = self.work(work, field)?;
        if found.stands_on_parcel() {
            return Err(FieldError::new(
                field,
                format!("`{work}` stands on a parcel, which goods enter rather than pass"),
            ));
        }
        if found.form == (WorkForm::Point {}) {
            return Err(FieldError::new(
                field,
                format!("`{work}` stands at a point, on no route that goods pass"),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
