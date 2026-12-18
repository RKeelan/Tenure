//! Compulsory purchases and sales (M43): an exchange that one party cannot refuse, at a price
//! the actor sets, with who must supply or take the good, how much, at what price, how and when
//! it is paid, where it is delivered and who carries it, when it applies, and the levy that
//! commutes it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Sections, share};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::at_least_one;
use crate::ruleset::markets::Rule;
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::production::Amount;
use crate::ruleset::switch::{SwitchCondition, check_when};
use crate::ruleset::work::Supply;

/// A compulsory purchase or sale (M43): goods that the actor takes from those who must supply
/// them, or hands to those who must take them, at a price it sets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Compulsion {
    /// Its identifier.
    pub id: Id,
    /// The switch values under which it applies; absent, it always does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The kind of actor (M35) that buys or sells, in the jurisdiction of each actor of the kind.
    pub actor_kind: Id,
    /// Whether the actor buys or sells.
    pub direction: CompulsionDirection,
    /// The good (M9), which is neither a flow good nor the money good.
    pub good: Id,
    /// Who must supply or take the good.
    pub parties: CompulsoryParty,
    /// How much each party supplies or takes.
    pub quantity: CompulsoryQuantity,
    /// The price the actor pays or is owed.
    pub price: CompulsoryPrice,
    /// How and when the price is paid. Absent, on delivery, in full, in money.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment: Option<CompulsoryPayment>,
    /// Where the goods are delivered and who carries them. Absent, they are taken where they
    /// lie, and the actor carries them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery: Option<CompulsoryDelivery>,
    /// The time during which it applies. Absent, it stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub during: Option<CompulsionPeriod>,
    /// The levy paid in place of it. Absent, it is not commuted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commutation: Option<Commutation>,
}

impl Declared for Compulsion {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// Whether the actor buys or sells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum CompulsionDirection {
    /// The actor buys: the parties must supply the good.
    Purchase,
    /// The actor sells: the parties must take the good.
    Sale,
}

/// Who must supply or take the good of a compulsory purchase or sale.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum CompulsoryParty {
    /// The owners of a stock of the good within a distance of a kind of place, which the city
    /// document places, for a purchase.
    Stock {
        /// The kind of place, which is not an institutional household.
        place: CompulsoryPlace,
        /// The distance, in kilometres, at least 1.
        kilometres: Number<u32>,
    },
    /// The rural units of the jurisdiction, each by a quota.
    RuralUnits {},
    /// The households whose holders are of the assessment bands (M39) `bands`.
    Households {
        /// The bands, at least one, each given once.
        bands: Vec<Id>,
    },
    /// The members of a body, through its head.
    Body {
        /// The kind of actor of the body, which has members and a head.
        actor_kind: Id,
    },
    /// The producers of the good, bound to deliver their output by the actor's monopoly of it
    /// (M44), for a purchase.
    Producers {},
    /// The importers at a gateway (M23), for a share of each cargo, for a purchase.
    Importers {
        /// The kinds of gateway, each given once. Absent, any.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        gateway_kinds: Vec<Id>,
    },
    /// Every household, for a set quantity it must buy, for a sale.
    EveryHousehold {},
}

impl CompulsoryParty {
    /// The party's name, as written.
    fn kind(&self) -> &'static str {
        match self {
            Self::Stock { .. } => "stock",
            Self::RuralUnits {} => "rural-units",
            Self::Households { .. } => "households",
            Self::Body { .. } => "body",
            Self::Producers {} => "producers",
            Self::Importers { .. } => "importers",
            Self::EveryHousehold {} => "every-household",
        }
    }
}

/// A kind of place at which goods lie or are delivered, which the city document places.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum CompulsoryPlace {
    /// A store (M20) of a kind.
    Store {
        /// The kind of store.
        store_kind: Id,
    },
    /// A market (M17) of a form.
    Market {
        /// The form of market.
        form: Id,
    },
    /// A gateway (M23) of a kind.
    Gateway {
        /// The kind of gateway.
        gateway_kind: Id,
    },
    /// The institutional household (M34) whose need the purchase meets.
    Institution {},
}

/// How much each party supplies or takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum CompulsoryQuantity {
    /// A yearly quota for each party.
    Quota {
        /// The quantity, in the good's unit, at least 1.
        amount: Number<u32>,
    },
    /// What the institutional households (M34) supplied by the purchase need.
    Need {},
    /// What the actor's stock in stores of a kind needs to be full.
    Stock {
        /// The kind of store (M20).
        store_kind: Id,
    },
    /// A share of the party's stock, output or cargo.
    Share {
        /// The share, in thousandths, from 1 to 1000.
        share: Number<u32>,
    },
}

/// The price of a compulsory purchase or sale, read on the day of delivery.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum CompulsoryPrice {
    /// A share of the market price, for a good that has one rather than a posted price.
    Market {
        /// The share, in thousandths, from 1 to 1000 for a purchase and from 1 to 1,000,000 for
        /// a sale.
        share: Number<u32>,
    },
    /// The good's rate in a rate table (M6).
    Table {
        /// The rate table, which has a rate for the good.
        table: Id,
    },
    /// The good's posted price (M18), or a share of it.
    Posted {
        /// The share, in thousandths, from 1 to 1000. Absent, all of it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
    },
    /// Nothing, for provisions owed in kind for a number of persons and days a year, for a
    /// purchase that meets an institutional household's or a campaign's need.
    Nothing {
        /// The persons each party feeds, at least 1.
        persons: Number<u32>,
        /// The days a year, at least 1.
        days: Number<u32>,
    },
}

/// How and when the price of a compulsory purchase or sale is paid.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CompulsoryPayment {
    /// When it is paid. Absent, on delivery.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timing: Option<PaymentTiming>,
    /// The share never paid, in thousandths, from 1 to 1000, for a purchase. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unpaid: Option<Number<u32>>,
    /// What it is paid in. Absent, money.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub medium: Option<PaymentMedium>,
}

/// When the price of a compulsory purchase or sale is paid.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum PaymentTiming {
    /// Before delivery, for a purchase.
    Advance {},
    /// On delivery.
    Delivery {},
    /// After a delay, as a sale on credit is paid by a later date.
    Delay {
        /// The days after delivery, at least 1.
        days: Number<u32>,
    },
}

/// What the price of a compulsory purchase is paid in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum PaymentMedium {
    /// Money.
    Money {},
    /// A claim on the actor, created in the ledger and payable at a place.
    Claim {
        /// Where it is payable.
        at: ClaimPlace,
        /// The good (M9) in which it is payable, which is not a flow good. Absent, money.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        good: Option<Id>,
    },
}

/// Where a claim on the actor is payable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ClaimPlace {
    /// A fund (M37) of the kind of actor.
    Fund {
        /// The fund.
        fund: Id,
    },
    /// The actor's stores of a kind (M20).
    Store {
        /// The kind of store.
        store_kind: Id,
    },
}

/// Where the goods of a compulsory purchase or sale are delivered, and who carries them there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CompulsoryDelivery {
    /// The kind of place.
    pub place: CompulsoryPlace,
    /// Who bears the carriage.
    pub carriage: CarriageBearer,
}

/// Who bears the carriage of the goods of a compulsory purchase or sale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum CarriageBearer {
    /// The actor.
    Actor,
    /// The party that supplies or takes the goods.
    Party,
}

/// The time during which a compulsory purchase or sale applies.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum CompulsionPeriod {
    /// While an institutional household (M34) of a kind is present.
    Institution {
        /// The kind of institutional household.
        institution_kind: Id,
    },
    /// During a campaign (M59) declared in `settlements.json`.
    Campaign {
        /// The campaign.
        campaign: Id,
    },
}

/// The commutation of a compulsory purchase or sale.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Commutation {
    /// The levy (M42) paid in its place, a direct or an apportioned levy that the same kind of
    /// actor lays, whose dates give the yearly or monthly sum.
    pub levy: Id,
}

impl Compulsion {
    /// Whether the actor buys from importers at every kind of gateway in `gateway_kinds`, any if
    /// it is empty.
    #[must_use]
    pub fn buys_from_importers_at(&self, gateway_kinds: &[Id]) -> bool {
        match (&self.direction, &self.parties) {
            (CompulsionDirection::Purchase, CompulsoryParty::Importers { gateway_kinds: at }) => {
                at.is_empty()
                    || (!gateway_kinds.is_empty()
                        && gateway_kinds.iter().all(|kind| at.contains(kind)))
            }
            _ => false,
        }
    }
}

/// Checks a compulsory purchase or sale, in the order of its fields.
pub(super) fn check_compulsion(
    compulsion: &Compulsion,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    check_when(compulsion.when.as_ref(), sections.terms.switches)?;
    let kind = sections
        .actors
        .actor_kind(&compulsion.actor_kind, "actor_kind")?;
    check_good(&compulsion.good, sections, "good")?;
    check_party(compulsion, sections).map_err(|error| error.within("parties"))?;
    let supplies_institution = compulsion.quantity == (CompulsoryQuantity::Need {})
        && sections.work.institutional_households.iter().any(|kind| {
            kind.support.as_ref().is_some_and(|support| {
                support.supply.iter().any(|supply| {
                    matches!(supply, Supply::Compulsory { purchase } if *purchase == compulsion.id)
                })
            })
        });
    check_quantity(compulsion, sections, supplies_institution)
        .map_err(|error| error.within("quantity"))?;
    check_price(compulsion, sections).map_err(|error| error.within("price"))?;
    if let Some(payment) = &compulsion.payment {
        check_payment(compulsion, payment, sections).map_err(|error| error.within("payment"))?;
    }
    if let Some(delivery) = &compulsion.delivery {
        if delivery.place == (CompulsoryPlace::Institution {}) && !supplies_institution {
            return Err(FieldError::new(
                "delivery.place.kind",
                "only goods bought for an institutional household's need are delivered to it",
            ));
        }
        check_place(&delivery.place, sections).map_err(|error| error.within("delivery.place"))?;
    }
    match &compulsion.during {
        Some(CompulsionPeriod::Institution { institution_kind }) => {
            sections
                .work
                .institution_kind(institution_kind, "during.institution_kind")?;
        }
        Some(CompulsionPeriod::Campaign { .. }) | None => {}
    }
    if let Some(commutation) = &compulsion.commutation {
        let field = "commutation.levy";
        let levy = &commutation.levy;
        let Some(found) = sections.levies.get(levy.as_str()) else {
            return Err(FieldError::new(field, format!("there is no levy `{levy}`")));
        };
        if found.direct().is_none() && found.apportioned().is_none() {
            return Err(FieldError::new(
                field,
                format!(
                    "`{levy}` is neither a direct nor an apportioned levy, which a commutation is"
                ),
            ));
        }
        if found.actor_kind.as_ref() != Some(&kind.id) {
            return Err(FieldError::new(
                field,
                format!(
                    "`{levy}` is not laid by `{}`, which commutes its own compulsion",
                    kind.id
                ),
            ));
        }
        if found.dates.is_empty() {
            return Err(FieldError::new(
                field,
                format!(
                    "`{levy}` is laid on an occasion, not on dates, so it is no yearly or monthly \
                     sum"
                ),
            ));
        }
    }
    Ok(())
}

/// Whether the good `good` is priced by a posted rule (M18).
pub(super) fn posted(sections: &Sections<'_>, good: &Id) -> bool {
    sections
        .markets
        .prices
        .iter()
        .any(|price| price.good == *good && price.rule == Some(Rule::Posted {}))
}

/// Checks a good bought or sold by compulsion or held in a monopoly: it is declared, and is
/// neither a flow good nor the money good.
pub(super) fn check_good(
    good: &Id,
    sections: &Sections<'_>,
    field: &str,
) -> Result<(), FieldError> {
    if sections.terms.goods.good(good, field)?.is_flow() {
        return Err(FieldError::new(
            field,
            format!("`{good}` is a flow good, which is never carried or sold"),
        ));
    }
    if sections
        .terms
        .money
        .money_good
        .as_ref()
        .is_some_and(|money| money.good == *good)
    {
        return Err(FieldError::new(
            field,
            format!("`{good}` is the money good, which is not bought or sold for money"),
        ));
    }
    Ok(())
}

/// Checks who must supply or take the good: owners of a stock, producers and importers only
/// supply it, every household only takes it, and the rest is declared.
fn check_party(compulsion: &Compulsion, sections: &Sections<'_>) -> Result<(), FieldError> {
    let party = &compulsion.parties;
    let sale = compulsion.direction == CompulsionDirection::Sale;
    match party {
        CompulsoryParty::Stock { .. }
        | CompulsoryParty::Producers {}
        | CompulsoryParty::Importers { .. }
            if sale =>
        {
            return Err(FieldError::new(
                "kind",
                format!(
                    "the actor sells, and `{}` only supply the good it buys",
                    party.kind()
                ),
            ));
        }
        CompulsoryParty::EveryHousehold {} if !sale => {
            return Err(FieldError::new(
                "kind",
                "the actor buys, and every household is made only to buy a set quantity",
            ));
        }
        _ => {}
    }
    match party {
        CompulsoryParty::Stock { place, kilometres } => {
            if *place == (CompulsoryPlace::Institution {}) {
                return Err(FieldError::new(
                    "place.kind",
                    "goods are stocked at a store, a market or a gateway, not an institutional \
                     household",
                ));
            }
            check_place(place, sections).map_err(|error| error.within("place"))?;
            at_least_one(kilometres, "a distance").map_err(|error| error.within("kilometres"))?;
        }
        CompulsoryParty::Households { bands } => {
            if bands.is_empty() {
                return Err(FieldError::new("bands", "it gives no band"));
            }
            check_unique(bands, "bands")?;
            for (at, band) in bands.iter().enumerate() {
                sections.holdings.check_band(
                    band,
                    &format!("bands[{at}]"),
                    "no household has a band to be chosen by",
                )?;
            }
        }
        CompulsoryParty::Body { actor_kind } => {
            let body = sections.actors.body(actor_kind, "actor_kind")?;
            if body
                .rules
                .as_ref()
                .and_then(|rules| rules.head.as_ref())
                .is_none()
            {
                return Err(FieldError::new(
                    "actor_kind",
                    format!("`{actor_kind}` has no head to act through"),
                ));
            }
        }
        CompulsoryParty::Importers { gateway_kinds } => {
            check_unique(gateway_kinds, "gateway_kinds")?;
            for (at, kind) in gateway_kinds.iter().enumerate() {
                sections
                    .markets
                    .gateway_kind(kind, &format!("gateway_kinds[{at}]"))?;
            }
        }
        CompulsoryParty::Producers {} => {
            let good = &compulsion.good;
            let production = sections.production;
            let made = |outputs: &[Amount]| outputs.iter().any(|output| output.good == *good);
            if !production
                .recipes
                .iter()
                .any(|recipe| made(&recipe.outputs))
                && !production.crops.iter().any(|crop| made(&crop.outputs))
                && !production.herds.iter().any(|herd| made(&herd.outputs))
            {
                return Err(FieldError::new(
                    "kind",
                    format!("no recipe, crop or herd yields `{good}`, so it has no producers"),
                ));
            }
            if !sections.monopolies.iter().any(|monopoly| {
                monopoly.good == *good && monopoly.actor_kind == compulsion.actor_kind
            }) {
                return Err(FieldError::new(
                    "kind",
                    format!(
                        "`{}` has no monopoly of `{good}`, so no producer is bound to deliver it",
                        compulsion.actor_kind
                    ),
                ));
            }
        }
        CompulsoryParty::RuralUnits {} | CompulsoryParty::EveryHousehold {} => {}
    }
    Ok(())
}

/// Checks a kind of place: its store kind, form or gateway kind is declared.
fn check_place(place: &CompulsoryPlace, sections: &Sections<'_>) -> Result<(), FieldError> {
    let markets = sections.markets;
    match place {
        CompulsoryPlace::Store { store_kind } => {
            markets.store_kind(store_kind, "store_kind")?;
        }
        CompulsoryPlace::Market { form } => {
            markets.form(form, "form")?;
        }
        CompulsoryPlace::Gateway { gateway_kind } => {
            markets.gateway_kind(gateway_kind, "gateway_kind")?;
        }
        CompulsoryPlace::Institution {} => {}
    }
    Ok(())
}

/// Checks the quantity: a sale and the rural units by a quota, importers by a share of each
/// cargo, a need of an institutional household that names the purchase, and a declared kind of
/// store.
fn check_quantity(
    compulsion: &Compulsion,
    sections: &Sections<'_>,
    supplies_institution: bool,
) -> Result<(), FieldError> {
    let quantity = &compulsion.quantity;
    let quota = matches!(quantity, CompulsoryQuantity::Quota { .. });
    if compulsion.direction == CompulsionDirection::Sale && !quota {
        return Err(FieldError::new(
            "kind",
            "the actor sells a set quantity, so it is a quota",
        ));
    }
    match &compulsion.parties {
        CompulsoryParty::RuralUnits {} if !quota => {
            return Err(FieldError::new("kind", "the rural units deliver by quota"));
        }
        CompulsoryParty::Importers { .. }
            if !matches!(quantity, CompulsoryQuantity::Share { .. }) =>
        {
            return Err(FieldError::new(
                "kind",
                "importers give a share of each cargo",
            ));
        }
        _ => {}
    }
    match quantity {
        CompulsoryQuantity::Quota { amount } => {
            at_least_one(amount, "a quota").map_err(|error| error.within("amount"))?;
        }
        CompulsoryQuantity::Need {} => {
            if !supplies_institution
                && !matches!(compulsion.during, Some(CompulsionPeriod::Campaign { .. }))
            {
                return Err(FieldError::new(
                    "kind",
                    format!(
                        "no institutional household is supplied by `{}`, so there is no need for \
                         it to meet",
                        compulsion.id
                    ),
                ));
            }
        }
        CompulsoryQuantity::Stock { store_kind } => {
            sections.markets.store_kind(store_kind, "store_kind")?;
        }
        CompulsoryQuantity::Share { share: part } => {
            share(part, 1000, "a share", "share")?;
        }
    }
    Ok(())
}

/// Checks the price: a share of the market price within its bounds, a rate table with a rate for
/// the good, a posted price of the good, and nothing only for provisions owed in kind.
fn check_price(compulsion: &Compulsion, sections: &Sections<'_>) -> Result<(), FieldError> {
    let good = &compulsion.good;
    let sale = compulsion.direction == CompulsionDirection::Sale;
    match &compulsion.price {
        CompulsoryPrice::Market { share: part } => {
            if posted(sections, good) {
                return Err(FieldError::new(
                    "kind",
                    format!(
                        "`{good}` has a posted price, which a monopoly sets, so it has no market \
                         price"
                    ),
                ));
            }
            let max = if sale { 1_000_000 } else { 1000 };
            share(part, max, "a share of the market price", "share")?;
        }
        CompulsoryPrice::Table { table } => {
            let Some(rates) = sections.terms.money.rate_tables.tables.get(table.as_str()) else {
                return Err(FieldError::new(
                    "table",
                    format!("there is no rate table `{table}`"),
                ));
            };
            if !rates
                .entries
                .iter()
                .any(|entry| entry.good.as_ref() == Some(good))
            {
                return Err(FieldError::new(
                    "table",
                    format!("`{table}` has no rate for `{good}`"),
                ));
            }
        }
        CompulsoryPrice::Posted { share: part } => {
            if !posted(sections, good) {
                return Err(FieldError::new(
                    "kind",
                    format!("`{good}` has no posted price"),
                ));
            }
            if let Some(part) = part {
                share(part, 1000, "a share of the posted price", "share")?;
            }
        }
        CompulsoryPrice::Nothing { persons, days } => {
            if sale {
                return Err(FieldError::new(
                    "kind",
                    "the actor sells, so the taker pays a price",
                ));
            }
            if compulsion.quantity != (CompulsoryQuantity::Need {}) {
                return Err(FieldError::new(
                    "kind",
                    if matches!(compulsion.during, Some(CompulsionPeriod::Campaign { .. })) {
                        "provisions are owed in kind to the campaign, so the quantity is its need"
                    } else {
                        "hospitality is owed in kind to an institutional household, so the quantity is its need"
                    },
                ));
            }
            at_least_one(persons, "a number of persons")
                .map_err(|error| error.within("persons"))?;
            at_least_one(days, "a number of days").map_err(|error| error.within("days"))?;
        }
    }
    Ok(())
}

/// Checks how the price is paid: nothing is paid for hospitality; a sale is paid in full, in
/// money, on delivery or later; and the rest within its bounds and declared.
fn check_payment(
    compulsion: &Compulsion,
    payment: &CompulsoryPayment,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if matches!(compulsion.price, CompulsoryPrice::Nothing { .. }) {
        return Err(FieldError::new(
            "",
            "hospitality is owed at no price, so nothing is paid",
        ));
    }
    let sale = compulsion.direction == CompulsionDirection::Sale;
    match &payment.timing {
        Some(PaymentTiming::Advance {}) if sale => {
            return Err(FieldError::new(
                "timing.kind",
                "the taker pays on delivery or later, not in advance",
            ));
        }
        Some(PaymentTiming::Delay { days }) => {
            at_least_one(days, "a delay").map_err(|error| error.within("timing.days"))?;
        }
        _ => {}
    }
    if let Some(unpaid) = &payment.unpaid {
        if sale {
            return Err(FieldError::new(
                "unpaid",
                "the taker owes all of the price, which is collected as any debt is",
            ));
        }
        share(unpaid, 1000, "a share never paid", "unpaid")?;
    }
    if let Some(PaymentMedium::Claim { at, good }) = &payment.medium {
        if sale {
            return Err(FieldError::new(
                "medium.kind",
                "the taker pays in money, and a claim is the actor's to give",
            ));
        }
        match at {
            ClaimPlace::Fund { fund } => {
                sections
                    .actors
                    .actor_kind(&compulsion.actor_kind, "medium.at.fund")?
                    .fund(fund, "medium.at.fund")?;
            }
            ClaimPlace::Store { store_kind } => {
                sections
                    .markets
                    .store_kind(store_kind, "medium.at.store_kind")?;
            }
        }
        if let Some(good) = good
            && sections.terms.goods.good(good, "medium.good")?.is_flow()
        {
            return Err(FieldError::new(
                "medium.good",
                format!(
                    "`{good}` is a flow good, which is used the day it is taken, so nothing is paid in it"
                ),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
