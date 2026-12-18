//! Campaigns (M59): their calls, service, provisions, losses and returns.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Sections, SettlementsSection};
use crate::document::Id;
use crate::fixed::{Money, Quantity};
use crate::ruleset::FieldError;
use crate::ruleset::calendar::{Date, check_unique};
use crate::ruleset::goods::{at_least_one, positive_quantity};
use crate::ruleset::levies::{
    CompulsionDirection, CompulsionPeriod, CompulsoryPrice, RemittanceAmount,
};
use crate::ruleset::markets::Crew;
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::society::{Entry, Prompt};
use crate::ruleset::switch::at_most;
use crate::ruleset::work::{Creditor, LabourUse};

/// A kind of campaign called by an actor, possibly seated outside the settlement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Campaign {
    /// The campaign's identifier.
    pub id: Id,
    /// The kind of actor that calls it.
    pub actor_kind: Id,
    /// Dates fixed by the scenario.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dates: Vec<Date>,
    /// The calendar mark for the season of service.
    pub season: Id,
    /// The yearly chance in that season, in thousandths. Absent, there is no yearly draw.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chance: Option<Number<u32>>,
    /// Whether a command can call it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub command: bool,
    /// The term of service, in days.
    pub days: Number<u32>,
    /// The shares of people who owe service called up. The first matching call per obligation applies.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub service: Vec<CampaignService>,
    /// The terms under which companies are hired.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub companies: Vec<Id>,
    /// The kinds of institutional household serving as standing units.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub units: Vec<Id>,
    /// The capital goods taken along.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capital: Vec<CampaignCapital>,
    /// Porters per hundred people serving. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub porters: Option<Number<u32>>,
    /// Provisions per person per day.
    pub rations: Vec<CampaignRation>,
    /// Deaths, in thousandths of those serving, before the defeat multiplier.
    pub deaths: Number<u32>,
    /// The chance and effects of defeat. Absent, there is no defeat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defeat: Option<CampaignDefeat>,
    /// The share of survivors captured, in thousandths.
    pub captured: Number<u32>,
    /// What comes back from the campaign.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub returns: Option<CampaignReturns>,
}

impl Declared for Campaign {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A call on people who owe an armed-service obligation and match the given selectors.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignService {
    /// The labour obligation called on.
    pub obligation: Id,
    /// The labour group called, if restricted to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<Id>,
    /// The status called, if restricted to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Id>,
    /// The share called, in thousandths.
    pub share: Number<u32>,
}

/// Capital goods accompanying the campaign.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignCapital {
    /// A good that can serve as capital.
    pub good: Id,
    /// Amount in thousandths of the good's SI unit or in items.
    pub quantity: Number<Quantity>,
    /// Crew per unit, by occupation. Absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub crew: Vec<Crew>,
}

/// The daily ration of one good and where it comes from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignRation {
    /// A stocked good.
    pub good: Id,
    /// Amount in thousandths of the good's SI unit or in items.
    pub quantity: Number<Quantity>,
    /// Where the ration comes from.
    pub source: CampaignSupply,
}

/// The source of a campaign ration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum CampaignSupply {
    /// The household's own stock.
    Household {},
    /// The creditor's stores.
    Creditor {},
    /// The household's stock for a customary term, then purchases out of pay.
    Pay {
        /// The days of the customary term.
        after_days: Number<u32>,
    },
    /// A compulsory purchase on the road, at no price.
    Compulsory {
        /// The compulsory purchase of the ration good.
        purchase: Id,
    },
}

/// The chance and effects of defeat.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignDefeat {
    /// The chance of defeat, in thousandths.
    pub chance: Number<u32>,
    /// The multiplier on deaths, in thousandths, from 1000 upwards.
    pub death_multiplier: Number<u32>,
    /// The fraction of usual returns on defeat, in thousandths.
    pub returns: Number<u32>,
}

/// The campaign's returns at full outcome.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignReturns {
    /// Captives brought home and the bond they enter. Absent, none are brought home.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captives: Option<CampaignCaptives>,
    /// Plunder delivered to the actor.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actor_plunder: Vec<CampaignPlunder>,
    /// Plunder per person who served.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub service_plunder: Vec<CampaignPlunder>,
    /// A remittance from outside begun or raised.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remittance: Option<CampaignRemittance>,
    /// Status transitions for those who served, whose prompts give the shares.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transitions: Vec<Id>,
    /// Grants of land made on return.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grants: Vec<Id>,
}

/// Captives brought home at full outcome.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignCaptives {
    /// Persons returned per hundred people serving.
    pub per_hundred: Number<u32>,
    /// The bond they enter under.
    pub bond: Id,
}

/// A portion of the plunder, in goods or money.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum CampaignPlunder {
    /// A stocked good.
    Good {
        /// The good plundered.
        good: Id,
        /// Amount in thousandths of its SI unit or in items.
        quantity: Number<Quantity>,
    },
    /// Money.
    Money {
        /// Amount in base units.
        amount: Number<Money>,
    },
}

/// The change to a remittance owed by the outside world.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum CampaignRemittance {
    /// Begin a standing remittance.
    Begin {
        /// The remittance to begin.
        remittance: Id,
    },
    /// Raise a standing remittance.
    Raise {
        /// The remittance to raise.
        remittance: Id,
        /// The increase as a share of the remittance, in thousandths.
        increase: Number<u32>,
    },
}

impl SettlementsSection {
    /// The declared campaign, or a field error if there is none.
    ///
    /// # Errors
    ///
    /// No campaign is declared with the identifier `id`.
    pub fn campaign(&self, id: &Id, field: &str) -> Result<&Campaign, FieldError> {
        self.campaigns
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no campaign `{id}`")))
    }
}

pub(super) fn check_campaign(
    campaign: &Campaign,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    sections
        .actors
        .actor_kind(&campaign.actor_kind, "actor_kind")?;
    for (at, date) in campaign.dates.iter().enumerate() {
        sections
            .terms
            .calendar
            .check_dated_day(date)
            .map_err(|error| error.within(&format!("dates[{at}]")))?;
    }
    if sections
        .terms
        .calendar
        .marks
        .get(campaign.season.as_str())
        .is_none()
    {
        return Err(FieldError::new(
            "season",
            format!("there is no mark `{}`", campaign.season),
        ));
    }
    if let Some(chance) = &campaign.chance {
        check_share(chance, "a yearly chance", "chance", true)?;
    }
    if campaign.dates.is_empty() && campaign.chance.is_none() && !campaign.command {
        return Err(FieldError::new("dates", "the campaign has no way to start"));
    }
    at_least_one(&campaign.days, "a term").map_err(|error| error.within("days"))?;
    if campaign.service.is_empty() && campaign.companies.is_empty() && campaign.units.is_empty() {
        return Err(FieldError::new("service", "the campaign calls no one"));
    }
    for (at, call) in campaign.service.iter().enumerate() {
        check_service(call, &campaign.actor_kind, sections)
            .map_err(|error| error.within(&format!("service[{at}]")))?;
    }
    check_unique(&campaign.companies, "companies")?;
    for (at, hire) in campaign.companies.iter().enumerate() {
        sections
            .work
            .term_of_hire(hire, &format!("companies[{at}]"))?;
    }
    check_unique(&campaign.units, "units")?;
    for (at, unit) in campaign.units.iter().enumerate() {
        sections
            .work
            .institution_kind(unit, &format!("units[{at}]"))?;
    }
    for (at, capital) in campaign.capital.iter().enumerate() {
        check_capital(capital, sections)
            .map_err(|error| error.within(&format!("capital[{at}]")))?;
    }
    if let Some(porters) = &campaign.porters {
        at_least_one(porters, "a number of porters").map_err(|error| error.within("porters"))?;
    }
    if campaign.rations.is_empty() {
        return Err(FieldError::new("rations", "the campaign gives no rations"));
    }
    for (at, ration) in campaign.rations.iter().enumerate() {
        check_ration(ration, campaign, sections)
            .map_err(|error| error.within(&format!("rations[{at}]")))?;
    }
    check_share(&campaign.deaths, "a share of deaths", "deaths", false)?;
    if let Some(defeat) = &campaign.defeat {
        check_share(&defeat.chance, "a chance of defeat", "defeat.chance", false)?;
        if defeat.death_multiplier.get() < 1000 {
            return Err(FieldError::new(
                "defeat.death_multiplier",
                "a death multiplier is at least 1000",
            ));
        }
        check_share(
            &defeat.returns,
            "a share of returns",
            "defeat.returns",
            false,
        )?;
    }
    check_share(&campaign.captured, "a share captured", "captured", false)?;
    if let Some(returns) = &campaign.returns {
        check_returns(returns, &campaign.actor_kind, sections)
            .map_err(|error| error.within("returns"))?;
    }
    Ok(())
}

fn check_share(
    number: &Number<u32>,
    what: &str,
    field: &str,
    positive: bool,
) -> Result<(), FieldError> {
    if positive {
        at_least_one(number, what).map_err(|error| error.within(field))?;
    }
    at_most(number, 1000, what).map_err(|error| error.within(field))
}

fn check_service(
    call: &CampaignService,
    actor: &Id,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let obligation = sections
        .work
        .labour_obligation(&call.obligation, "obligation")?;
    if !matches!(obligation.use_, LabourUse::ArmedService {}) || obligation.amount.is_none() {
        return Err(FieldError::new(
            "obligation",
            format!("`{}` does not owe time for armed service", call.obligation),
        ));
    }
    let creditor = match &obligation.creditor {
        Creditor::Actor { actor_kind } => Some(actor_kind),
        Creditor::Office { office } => Some(&sections.actors.office(office, "obligation")?.0.id),
        Creditor::Household {} => None,
    };
    if creditor.is_some_and(|creditor| creditor != actor) {
        return Err(FieldError::new(
            "obligation",
            format!("`{}` is owed to another kind of actor", call.obligation),
        ));
    }
    if let Some(group) = &call.group {
        sections.work.labour_group(group, "group")?;
    }
    if let Some(status) = &call.status {
        sections.society.status(status, "status")?;
    }
    check_share(&call.share, "a share called", "share", true)
}

fn check_capital(capital: &CampaignCapital, sections: &Sections<'_>) -> Result<(), FieldError> {
    let good = sections.terms.goods.good(&capital.good, "good")?;
    if !good.capital || good.is_flow() {
        return Err(FieldError::new(
            "good",
            format!("`{}` is not a stocked capital good", capital.good),
        ));
    }
    positive_quantity(&capital.quantity, "a quantity of capital")
        .map_err(|error| error.within("quantity"))?;
    for (at, crew) in capital.crew.iter().enumerate() {
        sections
            .work
            .occupation(&crew.occupation, &format!("crew[{at}].occupation"))?;
        at_least_one(&crew.persons, "a crew size")
            .map_err(|error| error.within(&format!("crew[{at}].persons")))?;
    }
    Ok(())
}

fn check_ration(
    ration: &CampaignRation,
    campaign: &Campaign,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    check_stock_good(&ration.good, sections)?;
    positive_quantity(&ration.quantity, "a ration").map_err(|error| error.within("quantity"))?;
    match &ration.source {
        CampaignSupply::Household {} | CampaignSupply::Creditor {} => {}
        CampaignSupply::Pay { after_days } => {
            at_least_one(after_days, "a customary term")
                .map_err(|error| error.within("source.after_days"))?;
            if after_days.get() >= campaign.days.get() {
                return Err(FieldError::new(
                    "source.after_days",
                    "the customary term must end before the campaign ends",
                ));
            }
        }
        CampaignSupply::Compulsory { purchase } => {
            let field = "source.purchase";
            let compulsion = sections
                .levies
                .compulsions
                .get(purchase.as_str())
                .ok_or_else(|| {
                    FieldError::new(
                        field,
                        format!("there is no compulsory purchase `{purchase}`"),
                    )
                })?;
            if compulsion.direction != CompulsionDirection::Purchase
                || !matches!(compulsion.price, CompulsoryPrice::Nothing { .. })
                || compulsion.actor_kind != campaign.actor_kind
                || compulsion.good != ration.good
                || !matches!(&compulsion.during, Some(CompulsionPeriod::Campaign { campaign: id }) if *id == campaign.id)
            {
                return Err(FieldError::new(
                    field,
                    format!(
                        "`{purchase}` must buy the ration good at no price for the calling actor during this campaign"
                    ),
                ));
            }
        }
    }
    Ok(())
}

fn check_stock_good(id: &Id, sections: &Sections<'_>) -> Result<(), FieldError> {
    if sections.terms.goods.good(id, "good")?.is_flow() {
        return Err(FieldError::new("good", format!("`{id}` is a flow good")));
    }
    Ok(())
}

fn check_returns(
    returns: &CampaignReturns,
    actor: &Id,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if let Some(captives) = &returns.captives {
        at_least_one(&captives.per_hundred, "a number of captives")
            .map_err(|error| error.within("captives.per_hundred"))?;
        let bond = sections.society.bond(&captives.bond, "captives.bond")?;
        if !bond.entry.contains(&Entry::Captives {}) {
            return Err(FieldError::new(
                "captives.bond",
                format!("`{}` does not take captives", bond.id),
            ));
        }
    }
    for (field, plunder) in [
        ("actor_plunder", &returns.actor_plunder),
        ("service_plunder", &returns.service_plunder),
    ] {
        for (at, portion) in plunder.iter().enumerate() {
            check_plunder(portion, sections)
                .map_err(|error| error.within(&format!("{field}[{at}]")))?;
        }
    }
    if let Some(remittance) = &returns.remittance {
        check_remittance(remittance, actor, sections)
            .map_err(|error| error.within("remittance"))?;
    }
    check_unique(&returns.transitions, "transitions")?;
    for (at, id) in returns.transitions.iter().enumerate() {
        let field = format!("transitions[{at}]");
        let transition = sections.society.transition(id, &field)?;
        if !matches!(transition.prompt, Prompt::Campaign { .. }) {
            return Err(FieldError::new(
                field,
                format!("`{id}` is not prompted by a campaign"),
            ));
        }
    }
    check_unique(&returns.grants, "grants")?;
    for (at, id) in returns.grants.iter().enumerate() {
        let field = format!("grants[{at}]");
        let (grant, _) = sections.holdings.named_grant(id, &field)?;
        if grant.actor != *actor {
            return Err(FieldError::new(
                field,
                format!("`{id}` is made by another kind of actor"),
            ));
        }
    }
    Ok(())
}

fn check_plunder(plunder: &CampaignPlunder, sections: &Sections<'_>) -> Result<(), FieldError> {
    match plunder {
        CampaignPlunder::Good { good, quantity } => {
            check_stock_good(good, sections)?;
            positive_quantity(quantity, "a quantity of plunder")
                .map_err(|error| error.within("quantity"))
        }
        CampaignPlunder::Money { amount } if amount.get().0 < 1 => Err(FieldError::new(
            "amount",
            "an amount of plunder is at least 1",
        )),
        CampaignPlunder::Money { .. } => Ok(()),
    }
}

fn check_remittance(
    change: &CampaignRemittance,
    actor: &Id,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let id = match change {
        CampaignRemittance::Begin { remittance } => remittance,
        CampaignRemittance::Raise {
            remittance,
            increase,
        } => {
            at_least_one(increase, "an increase").map_err(|error| error.within("increase"))?;
            remittance
        }
    };
    let remittance = sections.levies.remittance(id, "remittance")?;
    if remittance.payer.actor_kind().is_some()
        || remittance.payee.actor_kind() != Some(actor)
        || remittance.in_labour()
        || matches!(remittance.amount, RemittanceAmount::Call { .. })
    {
        return Err(FieldError::new(
            "remittance",
            format!(
                "`{id}` is not a standing remittance in goods or money from outside to the calling actor"
            ),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
