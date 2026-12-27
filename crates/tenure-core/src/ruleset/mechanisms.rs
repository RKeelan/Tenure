//! The ruleset's instances of the mechanisms specified in `docs/specs/mechanisms.md`, other than
//! the calendar, which is in [`super::calendar`].
//!
//! The mechanisms are grouped in sections, following the sections of the specification, and each
//! section is one file of the ruleset directory, or two for goods and production, holding a JSON
//! object with one key for each of its mechanisms. [`Mechanisms`] has a field for each file and
//! [`FILES`] names them.
//! A section is added by giving it a type with `validate`, a field of [`Mechanisms`], an entry in
//! [`FILES`], and a line in each of `Mechanisms::read`, `Mechanisms::files` and
//! `Mechanisms::validate`.
//!
//! A section's `validate` resolves the references within it, and its references to the sections
//! checked before it, which it is given: every later section is given the switches (M3) of the
//! time section, against which it checks its switched values and conditions with
//! [`super::switch::Switched::check`] and [`super::switch::SwitchCondition::check`]. References
//! from a section to a later one, such as a money good naming a good, are resolved, and loops
//! through them refused, in a final pass after every section is checked, `Mechanisms::resolve`,
//! which grows with the sections it names.
//!
//! The instances a ruleset declares of one kind, such as its goods or its marks, are a
//! [`Declarations`]: a list of objects, each with an `id` unique in the list.

use std::borrow::Cow;
use std::collections::BTreeMap;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::actors::ActorsSection;
use super::calendar::{Calendar, DateRef};
use super::credit::{self, CreditSection};
use super::generation::GenerationSection;
use super::goods::GoodsSection;
use super::holdings::HoldingsSection;
use super::levies::{self, LeviesSection};
use super::markets::MarketsSection;
use super::money::MoneySection;
use super::obligation::TermsContext;
use super::population::PopulationSection;
use super::production::{ProductionSection, Venue};
use super::settlements::{self, SettlementsSection};
use super::society::{Entry, SocietySection};
use super::switch::{self, Switches, TriggerCondition};
use super::work::WorkSection;
use super::working_time::WorkingTime;
use super::{FieldError, Files, LoadError, to_json};
use crate::document::Id;

/// The files of the ruleset directory that hold the sections of the mechanisms, in the order
/// they are read.
pub const FILES: &[&str] = &[
    TIME_FILE,
    MONEY_FILE,
    GOODS_FILE,
    PRODUCTION_FILE,
    MARKETS_FILE,
    SOCIETY_FILE,
    WORK_FILE,
    ACTORS_FILE,
    HOLDINGS_FILE,
    LEVIES_FILE,
    CREDIT_FILE,
    SETTLEMENTS_FILE,
    POPULATION_FILE,
    GENERATION_FILE,
];

/// The file of the time section.
pub const TIME_FILE: &str = "time.json";

/// The file of the section of money and obligations.
pub const MONEY_FILE: &str = "money.json";

/// The file of the section of goods.
pub const GOODS_FILE: &str = "goods.json";

/// The file of the section of production.
pub const PRODUCTION_FILE: &str = "production.json";

/// The file of the section of markets, stocks and carriage.
pub const MARKETS_FILE: &str = "markets.json";

/// The file of the section of society.
pub const SOCIETY_FILE: &str = "society.json";

/// The file of the section of work.
pub const WORK_FILE: &str = "work.json";

/// The file of the section of corporate actors.
pub const ACTORS_FILE: &str = "actors.json";

/// The file of the section of holdings.
pub const HOLDINGS_FILE: &str = "holdings.json";

/// The file of the section of levies and transfers.
pub const LEVIES_FILE: &str = "levies.json";

/// The file of the section of credit and deficit.
pub const CREDIT_FILE: &str = "credit.json";

/// The file of the section of settlements and works.
pub const SETTLEMENTS_FILE: &str = "settlements.json";

/// The file of the section of population.
pub const POPULATION_FILE: &str = "population.json";

/// The file of the section of generation and findings.
pub const GENERATION_FILE: &str = "generation.json";

/// Every section of the mechanisms, in its files.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema)]
pub struct Mechanisms {
    /// Time and changing rules.
    #[schemars(rename = "time.json")]
    pub time: Time,
    /// Money and obligations.
    #[schemars(rename = "money.json")]
    pub money: MoneySection,
    /// Goods, needs and restrictions.
    #[schemars(rename = "goods.json")]
    pub goods: GoodsSection,
    /// Recipes, cuts, crops, herds, harvest variation, land use and common rights.
    #[schemars(rename = "production.json")]
    pub production: ProductionSection,
    /// Markets, stocks and carriage: groups of goods, forms of market, price rules, stockholding
    /// rules, kinds of store, carriage, kinds of route leg, kinds of gateway, outside markets and
    /// consignments.
    #[schemars(rename = "markets.json")]
    pub markets: MarketsSection,
    /// Society: statuses, bonds, transitions, classes with their ladders of wants, dwelling shares
    /// and the scale of household consumption.
    #[schemars(rename = "society.json")]
    pub society: SocietySection,
    /// Work: labour groups, occupations, terms of hire and kinds of establishment.
    #[schemars(rename = "work.json")]
    pub work: WorkSection,
    /// Corporate actors: kinds of actor, with their offices and funds.
    #[schemars(rename = "actors.json")]
    pub actors: ActorsSection,
    /// Holdings: tenures, kinds of owner, the assessment, the price rule, first refusal, grants
    /// and the rules of succession.
    #[schemars(rename = "holdings.json")]
    pub holdings: HoldingsSection,
    /// Levies and transfers: levies, compulsory purchases and sales, monopolies, remittances,
    /// distributions, and gifts and offerings.
    #[schemars(rename = "levies.json")]
    pub levies: LeviesSection,
    /// Credit and deficit: rules of security and default, kinds of loan, recourse lists, deficit
    /// rules and acts of remission.
    #[schemars(rename = "credit.json")]
    pub credit: CreditSection,
    /// Settlements and works: materials and kinds of work.
    #[schemars(rename = "settlements.json")]
    pub settlements: SettlementsSection,
    /// Population: vital rates.
    #[schemars(rename = "population.json")]
    pub population: PopulationSection,
    /// Generation and findings: priors for settlements and their countryside.
    #[schemars(rename = "generation.json")]
    pub generation: GenerationSection,
}

impl Mechanisms {
    /// Reads every section from its file.
    pub(super) fn read(files: &Files) -> Result<Self, LoadError> {
        Ok(Self {
            time: files.required(TIME_FILE)?,
            money: files.required(MONEY_FILE)?,
            goods: files.required(GOODS_FILE)?,
            production: files.required(PRODUCTION_FILE)?,
            markets: files.required(MARKETS_FILE)?,
            society: files.required(SOCIETY_FILE)?,
            work: files.required(WORK_FILE)?,
            actors: files.required(ACTORS_FILE)?,
            holdings: files.required(HOLDINGS_FILE)?,
            levies: files.required(LEVIES_FILE)?,
            credit: files.required(CREDIT_FILE)?,
            settlements: files.required(SETTLEMENTS_FILE)?,
            population: files.required(POPULATION_FILE)?,
            generation: files.required(GENERATION_FILE)?,
        })
    }

    /// The text of every section's file, in the order of [`FILES`].
    pub(super) fn files(&self) -> [(&'static str, Vec<u8>); 14] {
        // Every field is named, so that a new section cannot be left out unseen.
        let Self {
            time,
            money,
            goods,
            production,
            markets,
            society,
            work,
            actors,
            holdings,
            levies,
            credit,
            settlements,
            population,
            generation,
        } = self;
        [
            (TIME_FILE, to_json(time)),
            (MONEY_FILE, to_json(money)),
            (GOODS_FILE, to_json(goods)),
            (PRODUCTION_FILE, to_json(production)),
            (MARKETS_FILE, to_json(markets)),
            (SOCIETY_FILE, to_json(society)),
            (WORK_FILE, to_json(work)),
            (ACTORS_FILE, to_json(actors)),
            (HOLDINGS_FILE, to_json(holdings)),
            (LEVIES_FILE, to_json(levies)),
            (CREDIT_FILE, to_json(credit)),
            (SETTLEMENTS_FILE, to_json(settlements)),
            (POPULATION_FILE, to_json(population)),
            (GENERATION_FILE, to_json(generation)),
        ]
    }

    /// Checks every section, reporting the first error found, section by section in the order
    /// of [`FILES`], and then resolves the references from each section to later ones.
    pub(super) fn validate(&self) -> Result<(), LoadError> {
        self.time
            .validate()
            .map_err(|error| error.in_file(TIME_FILE))?;
        self.money
            .validate(&self.time.switches)
            .map_err(|error| error.in_file(MONEY_FILE))?;
        self.goods
            .validate(&self.time.calendar, &self.time.switches)
            .map_err(|error| error.in_file(GOODS_FILE))?;
        self.production
            .validate(&self.goods, &self.time.calendar, &self.time.switches)
            .map_err(|error| error.in_file(PRODUCTION_FILE))?;
        let terms = TermsContext {
            calendar: &self.time.calendar,
            switches: &self.time.switches,
            money: &self.money,
            goods: &self.goods,
        };
        self.markets
            .validate(&terms, &self.production)
            .map_err(|error| error.in_file(MARKETS_FILE))?;
        self.society
            .validate(&terms, &self.production)
            .map_err(|error| error.in_file(SOCIETY_FILE))?;
        self.work
            .validate(&terms, &self.society, &self.production)
            .map_err(|error| error.in_file(WORK_FILE))?;
        self.actors
            .validate(
                &terms,
                &self.production,
                &self.markets,
                &self.society,
                &self.work,
            )
            .map_err(|error| error.in_file(ACTORS_FILE))?;
        self.holdings
            .validate(
                &terms,
                &self.production,
                &self.society,
                &self.work,
                &self.actors,
            )
            .map_err(|error| error.in_file(HOLDINGS_FILE))?;
        self.levies
            .validate(&levies::Sections {
                terms: &terms,
                production: &self.production,
                markets: &self.markets,
                society: &self.society,
                actors: &self.actors,
                holdings: &self.holdings,
                work: &self.work,
                levies: &self.levies.levies,
                compulsions: &self.levies.compulsions,
                monopolies: &self.levies.monopolies,
            })
            .map_err(|error| error.in_file(LEVIES_FILE))?;
        self.credit
            .validate(&credit::Sections {
                terms: &terms,
                production: &self.production,
                markets: &self.markets,
                society: &self.society,
                work: &self.work,
                actors: &self.actors,
                holdings: &self.holdings,
                levies: &self.levies,
            })
            .map_err(|error| error.in_file(CREDIT_FILE))?;
        self.settlements
            .validate(&settlements::Sections {
                terms: &terms,
                markets: &self.markets,
                society: &self.society,
                work: &self.work,
                actors: &self.actors,
                levies: &self.levies,
                production: &self.production,
                holdings: &self.holdings,
                credit: &self.credit,
            })
            .map_err(|error| error.in_file(SETTLEMENTS_FILE))?;
        self.population
            .validate(self)
            .map_err(|error| error.in_file(POPULATION_FILE))?;
        self.generation
            .validate(self)
            .map_err(|error| error.in_file(GENERATION_FILE))?;
        self.resolve()
    }

    /// Resolves the references from each section to a later one, in the order of [`FILES`]: the
    /// crops that the calendar's harvest anchors name; the goods and crops that triggers'
    /// conditions name; the kinds of establishment and occupations that working time names; the
    /// money good, the goods of rate tables and the recipes of mints; the occupations that buy
    /// claims; the mints that the recipes without outputs serve; the kinds of establishment,
    /// occupations and labour groups of recipes, crops, herds and conversions of land; the forms
    /// of market, kinds of leg, kinds of gateway, classes and statuses that goods name, and the
    /// labour obligations that go with restrictions' privileges; the classes that kinds of store
    /// and stockholding rules name; the kinds of establishment that own under stockholding rules,
    /// the occupations of carriage crews, the labour obligations that carry consignments and the
    /// kinds of institutional household that crew fleets; the kinds of gateway at which bonds'
    /// persons are bought and sold, and the kinds of store that the terms of bonds' prices and
    /// transitions' payments deliver to; and the occupations, grades of occupations, kinds of
    /// establishment, terms of hire, labour obligations and kinds of institutional household that
    /// the section of society names, and the labour groups of the persons a bond's price in day
    /// wages is for; and the kinds of store that the terms of terms of hire's pay and of labour
    /// obligations deliver to, the kinds of leg on which labour obligations carry, and the modes
    /// whose official rate they pay; the kinds of actor and funds that every earlier section
    /// names, and the offices that the sections of society and work name, against the section of
    /// corporate actors; the tenures that the sections of society, work and corporate actors name,
    /// and the grants that society and work name, against the section of holdings; the
    /// levies that the sections of production, markets, work, corporate actors and holdings name or
    /// need, the compulsory purchases that the section of work names, the monopolies that the
    /// section of markets needs, the remittances that the sections of work and corporate actors
    /// name, the distributions that the sections of markets and corporate actors name, and the
    /// gifts that the sections of society, corporate actors and holdings name or need, against
    /// the section of levies and transfers; the lenders that buy claims, and the kinds of loan
    /// that the sections of markets, society, work, corporate actors and levies name or need,
    /// against the section of credit and deficit; and last, the kinds of work and building types
    /// that the sections of time, production, markets, society, work, corporate actors and levies
    /// name or need, against the section of settlements and works.
    /// A crop whose harvest is dated by its own harvest, through the calendar's marks, is refused
    /// after the crops that the marks name are resolved.
    ///
    /// # Errors
    ///
    /// The first reference that does not resolve, in the file that holds it, or one that cannot
    /// be what names it: a flow good as the money good, in a rate table or in a trigger on price,
    /// a flow good that no cistern holds in a trigger on supply, or a mint's recipe that is not
    /// worked in an establishment, or a kind of actor without members where a body is named. A
    /// recipe that makes nothing and that no mint works, a crop whose harvest is dated by itself,
    /// and dues paid at a rung of a ladder of wants to a body that households do not join by
    /// choice, are also refused, as is a tenure that cannot be what names it, such as one that
    /// households may not hold under where a household holds under it, and a levy that cannot be
    /// what names it, such as one assigned to a fund of a kind of actor that it is not paid to,
    /// and a kind of loan that cannot be what names it, such as one on which a fund receives
    /// charges that its kind of actor does not lend.
    pub(super) fn resolve(&self) -> Result<(), LoadError> {
        for mark in &self.time.calendar.marks {
            for (field, reference) in mark.date.references() {
                if let DateRef::Crop(crop) = reference {
                    self.production.crop(crop, &field).map_err(|error| {
                        error
                            .within(&format!("calendar.marks[{}].date", mark.id))
                            .in_file(TIME_FILE)
                    })?;
                }
            }
        }
        for switch in &self.time.switches {
            for trigger in &switch.triggers {
                let in_file = |error: FieldError| {
                    error
                        .within(&format!(
                            "switches[{}].triggers[{}].condition",
                            switch.id, trigger.id
                        ))
                        .in_file(TIME_FILE)
                };
                match &trigger.condition {
                    TriggerCondition::Price { good, .. } => {
                        let good = self.goods.good(good, "good").map_err(in_file)?;
                        if good.is_flow() {
                            return Err(in_file(FieldError::new(
                                "good",
                                format!(
                                    "`{}` is a flow good, which has a fee but no market price",
                                    good.id
                                ),
                            )));
                        }
                    }
                    TriggerCondition::Supply { good, .. } => {
                        let good = self.goods.good(good, "good").map_err(in_file)?;
                        if good.flow.as_ref().is_some_and(|flow| !flow.cistern) {
                            return Err(in_file(FieldError::new(
                                "good",
                                format!(
                                    "`{}` is a flow good that no cistern holds, so no store has \
                                     a supply of it",
                                    good.id
                                ),
                            )));
                        }
                    }
                    TriggerCondition::Harvest { crop, .. } => {
                        self.production.crop(crop, "crop").map_err(in_file)?;
                    }
                    _ => {}
                }
            }
        }
        self.work
            .resolve_time(&self.time.working_time, &self.time.switches)
            .map_err(|error| error.in_file(TIME_FILE))?;
        if let Some(money_good) = &self.money.money_good {
            let good = self
                .goods
                .good(&money_good.good, "money_good.good")
                .map_err(|error| error.in_file(MONEY_FILE))?;
            if good.is_flow() {
                return Err(FieldError::new(
                    "money_good.good",
                    format!(
                        "`{}` is a flow good, which is never stocked, so money cannot be made of it",
                        good.id
                    ),
                )
                .in_file(MONEY_FILE));
            }
        }
        for table in &self.money.rate_tables.tables {
            for (at, entry) in table.entries.iter().enumerate() {
                if let Some(good) = &entry.good {
                    let in_file = |error: FieldError| {
                        error
                            .within(&format!("rate_tables.tables[{}].entries[{at}]", table.id))
                            .in_file(MONEY_FILE)
                    };
                    let good = self.goods.good(good, "good").map_err(in_file)?;
                    if good.is_flow() {
                        return Err(in_file(FieldError::new(
                            "good",
                            format!(
                                "`{}` is a flow good, which is never owed or paid, so it has no \
                                 rate",
                                good.id
                            ),
                        )));
                    }
                }
            }
        }
        for mint in &self.money.mints {
            let field = format!("mints[{}].recipe", mint.id);
            let recipe = self
                .production
                .recipe(&mint.recipe, &field)
                .map_err(|error| error.in_file(MONEY_FILE))?;
            if !matches!(recipe.venue, Venue::Establishment { .. }) {
                return Err(FieldError::new(
                    field,
                    format!(
                        "the recipe `{}` is not worked in an establishment, so no actor's \
                         establishment can strike money with it",
                        recipe.id
                    ),
                )
                .in_file(MONEY_FILE));
            }
        }
        self.work
            .resolve_money(&self.money)
            .map_err(|error| error.in_file(MONEY_FILE))?;
        for recipe in &self.production.recipes {
            if recipe.outputs.is_empty()
                && !self.money.mints.iter().any(|mint| mint.recipe == recipe.id)
            {
                return Err(FieldError::new(
                    format!("recipes[{}].outputs", recipe.id),
                    "the recipe makes nothing, and no mint strikes money with it",
                )
                .in_file(PRODUCTION_FILE));
            }
        }
        self.production
            .check_harvest_loops(&self.time.calendar)
            .map_err(|error| error.in_file(PRODUCTION_FILE))?;
        self.work
            .resolve_production(&self.production)
            .map_err(|error| error.in_file(PRODUCTION_FILE))?;
        self.markets
            .resolve_goods(&self.goods)
            .map_err(|error| error.in_file(GOODS_FILE))?;
        self.society
            .resolve_goods(&self.goods, &self.time.switches)
            .map_err(|error| error.in_file(GOODS_FILE))?;
        self.work
            .resolve_goods(&self.goods)
            .map_err(|error| error.in_file(GOODS_FILE))?;
        self.markets
            .resolve_society(&self.society)
            .map_err(|error| error.in_file(MARKETS_FILE))?;
        self.work
            .resolve_markets(&self.markets)
            .map_err(|error| error.in_file(MARKETS_FILE))?;
        for bond in &self.society.bonds {
            let in_file = |error: FieldError| {
                error
                    .within(&format!("bonds[{}]", bond.id))
                    .in_file(SOCIETY_FILE)
            };
            for (at, entry) in bond.entry.iter().enumerate() {
                if let Entry::Purchase { gateways } = entry {
                    for (index, gateway) in gateways.iter().enumerate() {
                        self.markets
                            .gateway_kind(gateway, &format!("entry[{at}].gateways[{index}]"))
                            .map_err(in_file)?;
                    }
                }
            }
            if let Some(sale) = &bond.outside_sale {
                for (index, gateway) in sale.gateways.iter().enumerate() {
                    self.markets
                        .gateway_kind(gateway, &format!("outside_sale.gateways[{index}]"))
                        .map_err(in_file)?;
                }
            }
            if let Some(price) = &bond.price {
                for (field, store_kind) in price.terms.store_kinds() {
                    self.markets
                        .store_kind(
                            store_kind,
                            &format!("bonds[{}].price.terms.{field}", bond.id),
                        )
                        .map_err(|error| error.in_file(SOCIETY_FILE))?;
                }
            }
        }
        for transition in &self.society.transitions {
            if let Some(payment) = &transition.payment {
                for (field, store_kind) in payment.terms.store_kinds() {
                    self.markets
                        .store_kind(
                            store_kind,
                            &format!("transitions[{}].payment.terms.{field}", transition.id),
                        )
                        .map_err(|error| error.in_file(SOCIETY_FILE))?;
                }
            }
        }
        self.work
            .resolve_society(&self.society)
            .map_err(|error| error.in_file(SOCIETY_FILE))?;
        self.work
            .resolve_against_markets(&self.markets)
            .map_err(|error| error.in_file(WORK_FILE))?;
        self.resolve_actors()
    }

    /// Resolves the kinds of actor and funds that each earlier section names, and the offices
    /// that the sections of society and work name, against the section of corporate actors, in
    /// the order of [`FILES`].
    fn resolve_actors(&self) -> Result<(), LoadError> {
        let actors = &self.actors;
        actors
            .resolve_time(&self.time.switches)
            .map_err(|error| error.in_file(TIME_FILE))?;
        actors
            .resolve_money(&self.money)
            .map_err(|error| error.in_file(MONEY_FILE))?;
        actors
            .resolve_goods(&self.goods)
            .map_err(|error| error.in_file(GOODS_FILE))?;
        actors
            .resolve_production(&self.production)
            .map_err(|error| error.in_file(PRODUCTION_FILE))?;
        actors
            .resolve_markets(&self.markets)
            .map_err(|error| error.in_file(MARKETS_FILE))?;
        actors
            .resolve_society(&self.society)
            .map_err(|error| error.in_file(SOCIETY_FILE))?;
        actors
            .resolve_work(&self.work)
            .map_err(|error| error.in_file(WORK_FILE))?;
        self.resolve_holdings()
    }

    /// Resolves the tenures that the sections of society, work and corporate actors name, and the
    /// grants that the sections of society and work name, against the section of holdings, in the
    /// order of [`FILES`], and then the levies that the sections name against
    /// the section of levies and transfers.
    fn resolve_holdings(&self) -> Result<(), LoadError> {
        let holdings = &self.holdings;
        holdings
            .resolve_society(&self.society)
            .map_err(|error| error.in_file(SOCIETY_FILE))?;
        holdings
            .resolve_work(&self.work, &self.society)
            .map_err(|error| error.in_file(WORK_FILE))?;
        holdings
            .resolve_actors(&self.actors)
            .map_err(|error| error.in_file(ACTORS_FILE))?;
        self.resolve_levies()
    }

    /// Resolves the levies that the sections of production, markets, work, corporate actors and
    /// holdings name or need, the compulsory purchases that the section of work names, the
    /// monopolies that the section of markets needs, the remittances that the sections of work and
    /// corporate actors name, the distributions that the sections of markets and corporate actors
    /// name, and the gifts that the sections of society, corporate actors and holdings name or
    /// need, against the section of levies and transfers, in the order of [`FILES`]; then that
    /// each distribution of goods from stock is supplied by a stockholding rule; and then the
    /// kinds of loan that the sections name against the section of credit and deficit.
    fn resolve_levies(&self) -> Result<(), LoadError> {
        let levies = &self.levies;
        levies
            .resolve_production(&self.production)
            .map_err(|error| error.in_file(PRODUCTION_FILE))?;
        levies
            .resolve_markets(&self.markets, &self.holdings)
            .map_err(|error| error.in_file(MARKETS_FILE))?;
        levies
            .resolve_society(&self.society)
            .map_err(|error| error.in_file(SOCIETY_FILE))?;
        levies
            .resolve_work(&self.work, &self.holdings)
            .map_err(|error| error.in_file(WORK_FILE))?;
        levies
            .resolve_actors(&self.actors, &self.holdings)
            .map_err(|error| error.in_file(ACTORS_FILE))?;
        let terms = TermsContext {
            calendar: &self.time.calendar,
            switches: &self.time.switches,
            money: &self.money,
            goods: &self.goods,
        };
        levies
            .resolve_holdings(&self.holdings, &self.actors, &terms)
            .map_err(|error| error.in_file(HOLDINGS_FILE))?;
        levies
            .resolve_free_parts(&self.holdings, &self.society)
            .map_err(|error| error.in_file(HOLDINGS_FILE))?;
        levies
            .resolve_distributions(&self.markets)
            .map_err(|error| error.in_file(LEVIES_FILE))?;
        self.resolve_credit()
    }

    /// Resolves the steps of recourse that triggers count households at in `time.json`, the
    /// lenders that buy claims and the rates that posters may revise in `money.json`, the
    /// stockholding rules of `markets.json` that sell at recourse and the kinds of loan they let
    /// stock go to, the classes of `society.json` whose ladders of wants lend, its bonds by which
    /// persons are pledged, sold or taken for a debt and its transitions prompted by default or by
    /// an act of remission, the kinds of loan that labour obligations arise from in `work.json`,
    /// the deficit rules and kinds of loan that funds name and the funds that lend in
    /// `actors.json`, the deficit rules of `credit.json` against the funds that follow them, the
    /// creditors in possession and seizable tenures of `holdings.json`, and the levies laid at a
    /// deficit or remitted by an act, the dues created by sale, the remedies of dues and the
    /// farmers' debts in `levies.json`, against the section of credit and deficit, in the order of
    /// [`FILES`]; and then the kinds of work and building types that the sections name against
    /// the section of settlements and works.
    fn resolve_credit(&self) -> Result<(), LoadError> {
        let credit = &self.credit;
        credit
            .resolve_time(&self.time.switches)
            .map_err(|error| error.in_file(TIME_FILE))?;
        credit
            .resolve_money(&self.money)
            .map_err(|error| error.in_file(MONEY_FILE))?;
        credit
            .resolve_markets(&self.markets, &self.actors)
            .map_err(|error| error.in_file(MARKETS_FILE))?;
        credit
            .resolve_society(&self.society)
            .map_err(|error| error.in_file(SOCIETY_FILE))?;
        credit
            .resolve_work(&self.work)
            .map_err(|error| error.in_file(WORK_FILE))?;
        credit
            .resolve_actors(&self.actors)
            .map_err(|error| error.in_file(ACTORS_FILE))?;
        credit
            .resolve_deficits(&self.markets, &self.actors)
            .map_err(|error| error.in_file(CREDIT_FILE))?;
        credit
            .resolve_holdings(&self.holdings)
            .map_err(|error| error.in_file(HOLDINGS_FILE))?;
        credit
            .resolve_levies(&self.levies, &self.holdings)
            .map_err(|error| error.in_file(LEVIES_FILE))?;
        self.resolve_settlements()
    }

    /// Resolves the kinds of settlement that marks apply to and the kinds of work and hazards
    /// that triggers read in `time.json`, the kinds of work on which kinds of land depend and
    /// conversions of land need in `production.json`, the kinds of store of `markets.json` that
    /// lie in buildings, the dwellings that the classes of `society.json` seek, the kinds of
    /// settlement of rates of hire, the building types that house kinds of institutional
    /// household and the kinds of work on which labour obligations are used in `work.json`, the
    /// kinds of work that funds name in `actors.json`, the kinds of settlement of the assessment
    /// and the price rule in `holdings.json`, the works at which levies take tolls, the building
    /// types and kinds of settlement by which dues charge rent, the kinds of settlement of levies'
    /// collection, the standings that remittances stand for and the kinds of work that gifts pay
    /// for in `levies.json`, and the kinds of settlement that acts of remission cover in
    /// `credit.json`, against the section of settlements and works, in the order of [`FILES`].
    fn resolve_settlements(&self) -> Result<(), LoadError> {
        let settlements = &self.settlements;
        settlements
            .resolve_time(&self.time.calendar, &self.time.switches)
            .map_err(|error| error.in_file(TIME_FILE))?;
        settlements
            .resolve_production(&self.production)
            .map_err(|error| error.in_file(PRODUCTION_FILE))?;
        settlements
            .resolve_markets(&self.markets)
            .map_err(|error| error.in_file(MARKETS_FILE))?;
        settlements
            .resolve_society(&self.society)
            .map_err(|error| error.in_file(SOCIETY_FILE))?;
        settlements
            .resolve_work(&self.work)
            .map_err(|error| error.in_file(WORK_FILE))?;
        settlements
            .resolve_actors(&self.actors)
            .map_err(|error| error.in_file(ACTORS_FILE))?;
        settlements
            .resolve_holdings(&self.holdings, &self.society, &self.work)
            .map_err(|error| error.in_file(HOLDINGS_FILE))?;
        settlements
            .resolve_levies(&self.levies, &self.time.switches)
            .map_err(|error| error.in_file(LEVIES_FILE))?;
        settlements
            .resolve_credit(&self.credit, &self.actors)
            .map_err(|error| error.in_file(CREDIT_FILE))?;
        self.population
            .resolve_time(&self.time.switches)
            .map_err(|error| error.in_file(TIME_FILE))?;
        self.population.movement.resolve_earlier_sections(self)?;
        self.generation
            .resolve_society(&self.society)
            .map_err(|error| error.in_file(SOCIETY_FILE))
    }
}

/// The section of time and changing rules: the calendar (M1), working time (M2) and switches
/// (M3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Time {
    /// The calendar (M1): the base year, cycles, any lunisolar reckoning, and the marks.
    pub calendar: Calendar,
    /// Working time (M2): daylight, its allowances, and the stoppages on marked days.
    pub working_time: WorkingTime,
    /// The switches (M3), each with its triggers.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub switches: Switches,
}

impl Time {
    /// Checks the section: the calendar, then the switches, then the marks' conditions on them,
    /// then working time, which refers to marks and switches.
    ///
    /// # Errors
    ///
    /// The first field found that breaks a rule of its mechanism.
    pub fn validate(&self) -> Result<(), FieldError> {
        self.calendar
            .validate()
            .map_err(|error| error.within("calendar"))?;
        switch::validate(&self.switches).map_err(|error| error.within("switches"))?;
        self.calendar
            .check_conditions(&self.switches)
            .map_err(|error| error.within("calendar"))?;
        self.working_time
            .validate(&self.calendar, &self.switches)
            .map_err(|error| error.within("working_time"))
    }
}

/// An instance the ruleset declares, with an identifier unique among those of its kind.
pub trait Declared {
    /// The instance's identifier.
    fn id(&self) -> &Id;
}

/// The instances a ruleset declares of one kind, in the order it gives them. In JSON it is a list
/// of objects, each with an `id` that no other in the list has.
#[derive(Clone, Debug)]
pub struct Declarations<T> {
    items: Vec<T>,
    index: BTreeMap<Id, usize>,
}

impl<T: Declared> Declarations<T> {
    /// The declarations, or the identifier that two of them share.
    ///
    /// # Errors
    ///
    /// The first identifier, in list order, that an earlier declaration already has.
    pub fn new(items: Vec<T>) -> Result<Self, Id> {
        let mut index = BTreeMap::new();
        for (at, item) in items.iter().enumerate() {
            if index.insert(item.id().clone(), at).is_some() {
                return Err(item.id().clone());
            }
        }
        Ok(Self { items, index })
    }

    /// The declaration with the identifier `id`.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&T> {
        self.index.get(id).map(|&at| &self.items[at])
    }

    /// The declarations in the order the ruleset gives them.
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.items.iter()
    }

    /// The number of declarations.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether there are none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl<T> Default for Declarations<T> {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            index: BTreeMap::new(),
        }
    }
}

impl<T: PartialEq> PartialEq for Declarations<T> {
    fn eq(&self, other: &Self) -> bool {
        self.items == other.items
    }
}

impl<T: Eq> Eq for Declarations<T> {}

impl<'a, T> IntoIterator for &'a Declarations<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl<T: Serialize> Serialize for Declarations<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.items.serialize(serializer)
    }
}

impl<'de, T: Declared + Deserialize<'de>> Deserialize<'de> for Declarations<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(Vec::deserialize(deserializer)?)
            .map_err(|id| D::Error::custom(format_args!("`{id}` is declared twice")))
    }
}

impl<T: JsonSchema> JsonSchema for Declarations<T> {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        format!("Declarations_of_{}", T::schema_name()).into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let mut schema = Vec::<T>::json_schema(generator);
        schema.insert(
            "description".into(),
            "A list of declarations, each with an `id` that no other in the list has.".into(),
        );
        schema
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct Thing {
        id: Id,
        size: u32,
    }

    impl Declared for Thing {
        fn id(&self) -> &Id {
            &self.id
        }
    }

    #[test]
    fn declarations_keep_their_order_and_are_found_by_identifier() {
        let json = json!([{"id": "b", "size": 1}, {"id": "a", "size": 2}]);
        let things: Declarations<Thing> = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(things.len(), 2);
        assert!(!things.is_empty());
        assert_eq!(things.get("a").unwrap().size, 2);
        assert!(things.get("c").is_none());
        let ids: Vec<&str> = things.iter().map(|thing| thing.id.as_str()).collect();
        assert_eq!(ids, ["b", "a"]);
        assert_eq!(serde_json::to_value(&things).unwrap(), json);
        assert_eq!(things.clone(), things);
        assert!(Declarations::<Thing>::default().is_empty());
    }

    #[test]
    fn an_identifier_declared_twice_is_refused() {
        let json = json!([{"id": "a", "size": 1}, {"id": "a", "size": 2}]);
        let error = serde_json::from_value::<Declarations<Thing>>(json).unwrap_err();
        assert_eq!(error.to_string(), "`a` is declared twice");
    }
}
