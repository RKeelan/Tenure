//! The run state that a run starts with, made from the city document, the ruleset and a seed.
//!
//! [`populate`] gives every home of the document a household with a class, and every household its
//! people, and makes the corporate actors and the holdings, as "Filling a run" in
//! `docs/specs/run-state.md` specifies. Its steps are in the order of this file: the homes and who
//! the document says lives in each, the authored households and the homes of those to which it
//! gives none, the classes a household may take, and the choice among them. The people come next,
//! in `people`, and then the holdings, in `holdings`, with the rural units, their land and those
//! who live there. The actors, in `actors`, depend on none of this. The establishments, who runs
//! them, who works there and what people do are in `work`. Last, in `opening`, an account is opened
//! for each household, each fund, each rural unit and each establishment, with the money and goods
//! that it starts with. Those of a household that farms and of a rural unit depend on the date on
//! which the run starts, which is worked out there too.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::num::NonZeroU32;

use tenure_core::document::Id;
use tenure_core::layers::Layers;
use tenure_core::layers::actors::{Actor, Household as AuthoredHousehold, PersonStatus};
use tenure_core::layers::cadastre::Parcel;
use tenure_core::layers::dwellings::Dwelling as DwellingFeature;
use tenure_core::layers::holdings::{Holder, Holding, HoldingObject, Party};
use tenure_core::layers::structures::Structure;
use tenure_core::random::{Purpose, Seed, random, text_key};
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::generation::People as PeoplePrior;
use tenure_core::ruleset::mechanisms::{Declarations, Declared};
use tenure_core::ruleset::society::{Class, ClassTest, Dwelling, SocietySection};
use tenure_core::ruleset::working_time::Latitude;
use tenure_core::table::Handle;
use tenure_core::validate::{Residents, last_holder, occupier};

use crate::accounts::Accounts;
use crate::actors::Actors;
use crate::establishments::{Establishment, Establishments};
use crate::holdings::Holdings;
use crate::hours;
use crate::jobs::Jobs;
use crate::markets::Markets;
use crate::markets::demand::MarketDemand;
use crate::outside::{OutsideRoute, OutsideRoutes};
use crate::population::{Population, Position, Standing};
use crate::production::wages::undated_term;
use crate::purpose::CLASS_TURN;
use crate::rural::{MOST_BAND_ROWS, RuralUnits};
use crate::snapshot::{self, RULESET_LIMIT};

mod actors;
mod families;
mod holdings;
mod opening;
mod people;
mod sizes;
mod statuses;
pub(crate) mod strangers;
mod work;

/// The most classes, kinds of institutional household, statuses in a dimension, bonds, kinds of
/// actor, funds of one kind of actor, tenures, kinds of land, kinds of establishment, or posts of
/// one kind of establishment, that a run has room for.
const MOST_POSITIONS: usize = 1 << u8::BITS;

/// What a run starts from.
#[derive(Clone, Copy)]
pub struct Start<'a> {
    /// The city document.
    pub layers: &'a Layers,
    /// Its ruleset.
    pub ruleset: &'a Ruleset,
    /// The kind of settlement that the city is at the start, as the ruleset declares it. The
    /// document does not give it.
    pub settlement_kind: &'a Id,
    /// The year in which the run starts, in the modern calendar. The run starts the day after the
    /// first main grain harvest to end in the year or later, or on the first day of the year if the
    /// ruleset has no such harvest.
    pub year: i32,
    /// The latitude of the city, which the document does not give. It may be `None` if the ruleset
    /// gives the daylight of each month.
    pub latitude: Option<Latitude>,
    /// The ways from the outside markets to the city's gateways, which the document does not give.
    /// The city trades with no outside market that has none.
    pub outside_routes: &'a [StartRoute<'a>],
    /// The run's seed.
    pub seed: Seed,
}

/// The way from an outside market to a gateway of the city, by their names.
#[derive(Clone, Copy, Debug)]
pub struct StartRoute<'a> {
    /// The gateway, as the document names it.
    pub gateway: &'a Id,
    /// The outside market, as the ruleset declares it.
    pub market: &'a Id,
    /// The kind of leg that the way is from the market to the gateway, as the ruleset declares it.
    pub inward: &'a Id,
    /// The kind of leg that it is from the gateway to the market. A road is of the same kind both
    /// ways, and a river of one kind upstream and another downstream.
    pub outward: &'a Id,
    /// The length of the way, in metres.
    pub metres: NonZeroU32,
}

/// The run state a run starts with, and how well the city's homes fit its ruleset.
pub struct Populated {
    /// The run's seed.
    pub seed: Seed,
    /// The date of day 0 of the run, as a number of days from 1 January 1970 in the modern calendar,
    /// negative before it.
    pub first_day: i64,
    /// The kind of settlement that the city is at the start, as its position among those that the
    /// ruleset declares.
    pub settlement_kind: u32,
    /// The latitude of the city, if the start gave one.
    pub latitude: Option<Latitude>,
    /// The ways from the outside markets to the city's gateways.
    pub outside_routes: OutsideRoutes,
    /// The households, their people and their homes. The households have no grade within their
    /// class yet, which depends on the head's statuses, offices and occupation.
    pub population: Population,
    /// The corporate actors and their funds.
    pub actors: Actors,
    /// The holdings of the lots, the dwellings and whole rural units.
    pub holdings: Holdings,
    /// The establishments, and who runs each.
    pub establishments: Establishments,
    /// Who works at each establishment, in which of its posts, and for how long on day 0.
    pub jobs: Jobs,
    /// The markets.
    pub markets: Markets,
    /// What is taken to have been sought at the markets in the weeks before the run.
    pub market_demand: MarketDemand,
    /// The rural units, their land, its holdings, and their households and people.
    pub rural: RuralUnits,
    /// An account for each household, each fund, each rural unit and each establishment, with what it
    /// starts with.
    pub accounts: Accounts,
    /// The number of households of each class, in the ruleset's order.
    pub classes: Vec<ClassCount>,
    /// The mean size of the ordinary households, and the factor on births that gives it.
    pub size: MeanSize,
    /// The number of households that a widow or widower heads.
    pub widowed: usize,
    /// The dependants that the ordinary households keep, by class and then in the class's order.
    pub dependants: Vec<DependantCount>,
    /// The number who hold each status of which the priors for the kind of settlement give a
    /// share, in the ruleset's order.
    pub statuses: Vec<StatusCount>,
    /// How well the households fit their homes, and the sizes that the document gives them.
    pub fit: Fit,
    /// The positions that nobody fills, in the order of the establishments and then of the posts
    /// of the kind.
    pub openings: Vec<Opening>,
    /// The occupations of the heads of households, by class and then in the order of the
    /// ruleset's shares, for the classes and occupations that have one.
    pub occupations: Vec<OccupationCount>,
}

/// The positions of a post that nobody fills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opening {
    /// The establishment.
    pub establishment: Handle<Establishment>,
    /// The post, as a position among those of the establishment's kind, from 0.
    pub post: u8,
    /// The number of positions, at least 1.
    pub positions: u32,
}

/// How many heads of the households of a class follow an occupation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OccupationCount {
    /// The class.
    pub class: Id,
    /// The occupation.
    pub occupation: Id,
    /// The number of heads who follow it.
    pub heads: u64,
    /// The number that its share of all the class's heads comes to, to the nearest one with
    /// halves up.
    pub wanted: u64,
}

/// How many households of a class a run starts with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassCount {
    /// The class.
    pub class: Id,
    /// The number of its households.
    pub households: u64,
    /// The number that its share of the settlement's households comes to, to the nearest one with
    /// halves up. The class has fewer where the city has too few of the homes that it seeks.
    pub wanted: u64,
}

/// The mean size of a town's ordinary households, but for those whose size the document gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeanSize {
    /// The factor on births, in thousandths.
    pub births: u32,
    /// The mean number of people in a household, in thousandths, to the nearest one with halves
    /// up. It counts dependants. It is 0 if there are no such households.
    pub mean: u64,
    /// The least and the most that the mean is to be, in people, if the ruleset's priors say. The
    /// mean is outside them where no factor that a run allows brings it within them.
    pub wanted: Option<(u32, u32)>,
}

/// How many dependants the households of a class keep by a bond or a term of hire, beyond those
/// whom the document gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DependantCount {
    /// The class.
    pub class: Id,
    /// The bond or the term of hire.
    pub kept_by: Id,
    /// The number that the ruleset has them keep.
    pub wanted: u64,
    /// The number they have. It is less where homes have no room, or where the town would have more
    /// people of the bond's status than the ruleset's priors say, and more where a household needs
    /// them to reach the size that the document gives it.
    pub kept: u64,
}

/// How many of a town's people hold a status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusCount {
    /// The status.
    pub status: Id,
    /// The number that the midpoint of its share of residents comes to, rounded down.
    pub wanted: u64,
    /// The number who hold it.
    pub holders: u64,
}

/// How many households do not fit their homes, or the sizes that the document gives them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fit {
    /// The ordinary households from which somebody is left out, because they would be more than
    /// the home holds or than the size.
    pub cut: usize,
    /// The households whose people who are never left out are more than the home holds or than the
    /// size.
    pub overfull: usize,
    /// The ordinary households with fewer people than the size.
    pub short: usize,
    /// The ordinary households whose size is more than the home holds.
    pub crowded: usize,
}

/// Why a run cannot start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PopulateError {
    /// The ruleset does not declare something that the start or the document names.
    Undeclared {
        /// What it should be, such as "class".
        what: &'static str,
        /// The name.
        id: Id,
    },
    /// The ruleset declares more of something than a run has room for.
    TooMany {
        /// What there are too many of.
        what: &'static str,
        /// The most there may be.
        most: usize,
    },
    /// The ruleset is larger than a snapshot of the run takes.
    RulesetTooLarge,
    /// The ruleset gives no kind of settlement shares of households by class.
    NoClassShares,
    /// The ruleset gives no size of household, and people live in a rural unit in households.
    NoHouseholdSize,
    /// A rural unit has more households or more people than a run has room for.
    TooManyInUnit {
        /// What there are too many of.
        what: &'static str,
        /// The unit.
        unit: Id,
    },
    /// The rural units have more sets of people alike in status and bond, times the bands of age,
    /// than a run has room for.
    TooManyBandRows,
    /// The document gives no dwellings for a building of a type that is divided into them.
    Undivided {
        /// The building.
        structure: Id,
    },
    /// The document gives an ordinary household no class, and its head's statuses are open to
    /// none that the settlement has.
    NoClass {
        /// The household.
        household: Id,
    },
    /// The document gives a person a year of birth from which nobody is living on the first day of
    /// the year in which the run starts.
    NotLiving {
        /// The person.
        person: Id,
    },
    /// The ruleset has the statuses of a dimension drawn at birth, which is not built.
    DrawnAtBirth {
        /// The dimension.
        dimension: Id,
    },
    /// The ruleset has couples join the husband's parents, of whom a run makes no households.
    JoinsParents,
    /// The ruleset's year is not that of the modern calendar.
    NotModernYear,
    /// The harvest of a crop falls on days that are not worked out, such as those counted from
    /// an equinox.
    Undated {
        /// The crop.
        crop: Id,
    },
    /// The next harvest of a crop is more days away than a run counts, since its date moves to the
    /// day of a cycle many times over.
    FarHarvest {
        /// The crop.
        crop: Id,
    },
    /// Something that a run goes by, such as a season, a stoppage of working time, a market or a
    /// fast, falls on the days of a mark that are not worked out.
    UndatedMark {
        /// The mark.
        mark: Id,
    },
    /// A term of hire is paid on days that are not worked out, or that can be more than eight years
    /// apart.
    UndatedPay {
        /// The term of hire.
        term: Id,
    },
    /// The ruleset takes daylight from the latitude of the city, and the start gives none.
    NoLatitude,
    /// The start gives a way to a gateway that the city does not have.
    NoGateway {
        /// The gateway.
        gateway: Id,
    },
    /// The start gives an outside market two ways to one gateway.
    TwoRoutes {
        /// The outside market.
        market: Id,
        /// The gateway.
        gateway: Id,
    },
    /// The money or goods that the households, the funds, the rural units and the establishments
    /// start with, which follow from the ruleset's amounts and prices, are more than an account or
    /// a total can hold.
    TooMuch {
        /// What the run was giving money or goods when they became too much, such as "class".
        what: &'static str,
        /// Its name in the ruleset.
        id: Id,
    },
}

impl fmt::Display for PopulateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Undeclared { what, id } => write!(f, "the ruleset declares no {what} `{id}`"),
            Self::TooMany { what, most } => write!(
                f,
                "the ruleset declares more than {most} {what}, the most a run can have"
            ),
            Self::RulesetTooLarge => write!(
                f,
                "the ruleset is larger than {RULESET_LIMIT} bytes, the most a run can have"
            ),
            Self::NoClassShares => {
                f.write_str("the ruleset gives no shares of households by class")
            }
            Self::NoHouseholdSize => {
                f.write_str("the ruleset gives no size of household, which the rural units need")
            }
            Self::TooManyInUnit { what, unit } => write!(
                f,
                "the rural unit `{unit}` has more than {} {what}, the most a run can have",
                u32::MAX
            ),
            Self::TooManyBandRows => write!(
                f,
                "the rural units have more than {MOST_BAND_ROWS} groups of people by status, bond \
                 and band of age, the most a run can have"
            ),
            Self::Undivided { structure } => write!(
                f,
                "the building `{structure}` is of a type that is divided into dwellings, and the \
                 city gives it none"
            ),
            Self::NoClass { household } => write!(
                f,
                "the household `{household}` has no class, and its head's statuses allow none that \
                 the settlement has"
            ),
            Self::NotLiving { person } => write!(
                f,
                "the person `{person}` was not born when the run starts, or would be too old"
            ),
            Self::DrawnAtBirth { dimension } => write!(
                f,
                "the ruleset has the statuses of `{dimension}` drawn at birth, which is not built"
            ),
            Self::JoinsParents => f.write_str(
                "the ruleset has couples join the husband's parents, which is not built",
            ),
            Self::NotModernYear => f.write_str(
                "the ruleset's year is not that of the modern calendar, which is not built",
            ),
            Self::Undated { crop } => write!(
                f,
                "the harvest of `{crop}` is not given by dates of the modern or the Julian calendar, \
                 which is not built"
            ),
            Self::FarHarvest { crop } => write!(
                f,
                "the next harvest of `{crop}` is more days away than a run can count"
            ),
            Self::UndatedMark { mark } => write!(
                f,
                "the run depends on the mark `{mark}`, which is not given by dates of the modern or \
                 the Julian calendar, which is not built"
            ),
            Self::UndatedPay { term } => write!(
                f,
                "the days on which the term of hire `{term}` is paid are not given by dates of the \
                 modern or the Julian calendar, or can be more than eight years apart, which is not \
                 built"
            ),
            Self::NoLatitude => f.write_str(
                "the ruleset takes daylight from the latitude of the city, and none is given",
            ),
            Self::NoGateway { gateway } => write!(f, "the city has no gateway `{gateway}`"),
            Self::TwoRoutes { market, gateway } => write!(
                f,
                "the outside market `{market}` is given two ways to the gateway `{gateway}`"
            ),
            Self::TooMuch { what, id } => write!(
                f,
                "the ruleset's amounts and prices are too large: the money or goods at the start \
                 become more than a run can count at the {what} `{id}`"
            ),
        }
    }
}

impl std::error::Error for PopulateError {}

/// Makes the run state that a run starts with. Each home has one household at most.
///
/// # Errors
///
/// If the ruleset is larger than [`RULESET_LIMIT`]; if it does not declare the kind of settlement,
/// the class or the kind of institutional household that the document gives a household of the
/// city, the kind of one of its actors, the tenure, the kind of owner or the class of a holding, a
/// kind of land, the bond or the status of people of a rural unit, the occupation of a person, or
/// the kind of an establishment or the tenure or the kind of owner of its operator; if it declares
/// too many classes, kinds of institutional household or of actor, bonds, funds of a kind of actor,
/// tenures, kinds of land or of establishment, posts of a kind of establishment, occupations, or
/// bonds and terms of hire together; if it gives no shares of households by class, or no size of
/// household and a rural unit has households; if a rural unit has too many households or people, or
/// the rural units have too many sets of people; if there are too many bands of age; if a status
/// that the document gives a person is not one of its dimension, or a dimension has too many; if a
/// building that is divided into dwellings has none in the document; if no class is open to an
/// authored household without one; if a person of the document cannot be living; if the ruleset has
/// couples join the husband's parents, or a status drawn at birth; if its year is not the modern
/// calendar's, or the harvest of a crop that households eat or that the people of a rural unit grow
/// has a date that is not worked out; if a season or a stoppage of its working time has such a mark;
/// if it pays a term of hire on such days, or on days that can be more than eight years apart; if it
/// takes daylight from the latitude and `start` gives none; if `start` gives a way to a
/// gateway that the city lacks, from an outside market or of a kind of leg that the ruleset does not
/// declare or that is past the most a run has room for, or two ways from one market to one gateway;
/// or if the households, the funds, the rural units and the establishments would start with more money
/// or goods than a run can count.
pub fn populate(start: Start<'_>) -> Result<Populated, PopulateError> {
    if snapshot::size(&start.ruleset.files()) > RULESET_LIMIT {
        return Err(PopulateError::RulesetTooLarge);
    }
    let Plan {
        homes,
        planned,
        counts,
    } = plan(start)?;
    let outside_routes = outside_routes(start)?;
    let actors = actors::actors(start.layers, start.ruleset)?;
    let people = people::people(start, &homes, &planned)?;

    let mut population = Population::default();
    let mut households = Vec::new();
    let dwellings: Vec<_> = homes
        .iter()
        .map(|home| population.add_dwelling(home.feature))
        .collect();
    for (at, planned) in planned.iter().enumerate() {
        let standing = match &planned.options {
            Options::Institution(kind) => Standing::Institution { kind: *kind },
            Options::Classes(classes) => Standing::Ordinary {
                class: classes[0],
                grade: None,
            },
        };
        let household = population.add_household(standing);
        population
            .set_home(household, planned.home.map(|at| dwellings[at]))
            .expect("each home is planned for one household");
        for person in people.rows(at) {
            let added = population.add_person(household, person);
            added.expect("the head of a household comes first");
        }
        households.push(household);
    }
    let made = holdings::Made {
        population: &population,
        dwellings: &dwellings,
        households: &households,
        actors: &actors,
    };
    let (holdings, rural) = holdings::holdings(start, &homes, &planned, &made)?;
    let establishments = work::establishments(start, &homes, &planned, &made, &holdings)?;
    check_count(
        "forms of market",
        start.ruleset.mechanisms.markets.forms.len(),
    )?;
    let markets = Markets::of_city(start.ruleset, &start.layers.physical.structures);
    let work::Work {
        mut jobs,
        openings,
        occupations,
    } = work::work(
        start,
        &planned,
        &households,
        &establishments,
        &mut population,
    )?;
    let first_day = opening::first_day(start.ruleset, start.year)?;
    let day = working_day(start, first_day)?;
    jobs.set_all_minutes(|workplace| day.minutes_in(start.ruleset, &establishments, workplace));
    let settlement_kinds = &start.ruleset.mechanisms.settlements.settlement_kinds;
    let settlement_kind = settlement_kinds
        .iter()
        .position(|kind| kind.id == *start.settlement_kind)
        .expect("the plan refuses a kind of settlement that is not declared");
    let authored = planned.iter().zip(&households);
    let authored = authored.filter_map(|(plan, &household)| Some((plan.authored?, household)));
    let owners = opening::Owners {
        population: &population,
        actors: &actors,
        establishments: &establishments,
        jobs: &jobs,
        markets: &markets,
        rural: &rural,
        holdings: &holdings,
        first_day,
        settlement_kind: start.settlement_kind,
        authored: authored.collect(),
    };
    let (accounts, market_demand) = opening::accounts(start.layers, start.ruleset, &owners)?;
    Ok(Populated {
        seed: start.seed,
        first_day,
        settlement_kind: u32::try_from(settlement_kind)
            .expect("a ruleset that a run can have has fewer kinds than that"),
        latitude: start.latitude,
        outside_routes,
        population,
        actors,
        holdings,
        establishments,
        jobs,
        markets,
        market_demand,
        rural,
        accounts,
        classes: counts,
        widowed: people.widowed(),
        size: people.size,
        dependants: people.dependants,
        statuses: people.statuses,
        fit: people.fit,
        openings,
        occupations,
    })
}

/// How long the first day of the run is worked.
fn working_day(start: Start<'_>, first_day: i64) -> Result<hours::WorkingDay<'_>, PopulateError> {
    if let Some(mark) = hours::undated_mark(start.ruleset, start.settlement_kind) {
        return Err(PopulateError::UndatedMark { mark: mark.clone() });
    }
    if let Some(term) = undated_term(start.ruleset, first_day) {
        return Err(PopulateError::UndatedPay { term: term.clone() });
    }
    let time = &start.ruleset.mechanisms.time;
    let light = time
        .working_time
        .daylight_on(&time.calendar, start.latitude, first_day);
    if light.is_none() {
        // The year is the modern one, or the run would have no first day.
        return Err(PopulateError::NoLatitude);
    }
    Ok(hours::WorkingDay::read(
        start.ruleset,
        Some(start.settlement_kind),
        start.latitude,
        first_day,
    ))
}

/// The ways from the outside markets that `start` gives.
fn outside_routes(start: Start<'_>) -> Result<OutsideRoutes, PopulateError> {
    let gateways = &start.layers.region.gateways;
    let rules = &start.ruleset.mechanisms.markets;
    let mut routes = OutsideRoutes::default();
    for given in start.outside_routes {
        let gateway = gateways.handle(given.gateway.as_str());
        let gateway = gateway.ok_or_else(|| PopulateError::NoGateway {
            gateway: given.gateway.clone(),
        })?;
        let leg = |name: &Id| {
            let what = "kind of leg";
            let legs = rules.legs.as_ref();
            let legs = legs.ok_or_else(|| PopulateError::Undeclared {
                what,
                id: name.clone(),
            })?;
            position(&legs.kinds, what, name)
        };
        let route = OutsideRoute {
            gateway,
            market: position(&rules.outside_markets, "outside market", given.market)?,
            inward: leg(given.inward)?,
            outward: leg(given.outward)?,
            metres: given.metres,
        };
        if !routes.add(gateways, route) {
            return Err(PopulateError::TwoRoutes {
                market: given.market.clone(),
                gateway: given.gateway.clone(),
            });
        }
    }
    Ok(routes)
}

/// The households to be made for a town.
struct Plan<'a> {
    homes: Vec<Home<'a>>,
    /// The households, each of whose class is settled, in the order in which they are made.
    planned: Vec<Planned<'a>>,
    counts: Vec<ClassCount>,
}

/// Plans the households of a town, with their homes and classes.
fn plan(start: Start<'_>) -> Result<Plan<'_>, PopulateError> {
    let Start {
        layers, ruleset, ..
    } = start;
    check_divided(layers, ruleset)?;
    let classes = Classes::read(ruleset, start.settlement_kind)?;
    let mut homes = homes(layers, ruleset);

    let mut planned = plan_authored(layers, ruleset, &classes, &mut homes)?;
    for (at, home) in homes.iter().enumerate() {
        let options = match &home.resident {
            // Its household is planned already.
            Resident::Authored(_) => continue,
            Resident::Open(Some(class)) => Options::Classes(vec![classes.position(class)?]),
            Resident::Open(None) | Resident::NotGiven(_) => {
                Options::Classes(classes.with_shares(|class| home.is_sought_by(class)))
            }
        };
        // A home that no class seeks stays empty.
        if !matches!(&options, Options::Classes(classes) if classes.is_empty()) {
            planned.push(Planned {
                key: home.id,
                authored: None,
                home: Some(at),
                options,
            });
        }
    }
    // In the order of the homes, and then those without one in the order of their identifiers.
    planned.sort_by_key(|planned| (planned.home.is_none(), planned.home, planned.key));
    let counts = choose_classes(&classes, &mut planned, start.seed);
    Ok(Plan {
        homes,
        planned,
        counts,
    })
}

/// Checks that every building of a type that is divided into dwellings has some.
fn check_divided(layers: &Layers, ruleset: &Ruleset) -> Result<(), PopulateError> {
    let divided: BTreeSet<_> = layers
        .dwellings
        .iter()
        .filter_map(|dwelling| Some(layers.dwellings.get(dwelling)?.1.structure))
        .collect();
    let works = &ruleset.mechanisms.settlements.works;
    for (id, structure) in layers.physical.structures.index().iter() {
        let row = layers.physical.structures.get(structure);
        let kind = row.and_then(|(_, row)| works.get(row.kind.as_str()));
        let building = kind.and_then(|kind| kind.building());
        if building.is_some_and(|building| !building.shares.is_empty())
            && !divided.contains(&structure)
        {
            return Err(PopulateError::Undivided {
                structure: id.clone(),
            });
        }
    }
    Ok(())
}

/// A dwelling of the document.
struct Home<'a> {
    id: &'a Id,
    feature: Handle<DwellingFeature>,
    building_type: Id,
    share: Id,
    /// The most people that it holds, if there is a limit.
    holds: Option<u32>,
    resident: Resident,
    /// The building it is in.
    structure: Handle<Structure>,
    /// The lot it stands on.
    parcel: Handle<Parcel>,
    /// The holding at the bottom of the chain of its own holdings, or of the lot's if it has none.
    /// Of several, a landlord's comes last.
    held: Option<Handle<Holding>>,
    /// The holding by which the household that the document gives it lives there.
    lives_by: Option<Handle<Holding>>,
}

/// Who the document says lives in a dwelling.
enum Resident {
    /// An authored household.
    Authored(Handle<AuthoredHousehold>),
    /// An ordinary household, of a class if the document gives it.
    Open(Option<Id>),
    /// Nobody in particular. The actor that holds the dwelling is given, if one does and does not
    /// let it.
    NotGiven(Option<Handle<Actor>>),
}

impl Home<'_> {
    /// Whether households of the class seek dwellings of this one's kind. One had only by grant or
    /// with an office is not sought.
    fn is_sought_by(&self, class: &Class) -> bool {
        let mut sought = class.dwellings.iter().filter(|kind| !kind.by_grant);
        sought.any(|kind| self.is_of(kind))
    }

    /// Whether the dwelling is of the kind.
    fn is_of(&self, kind: &Dwelling) -> bool {
        kind.is(&self.building_type, &self.share)
    }
}

/// The dwellings of the document, in identifier order, and who it says lives in each.
fn homes<'a>(layers: &'a Layers, ruleset: &Ruleset) -> Vec<Home<'a>> {
    let mut of_dwellings: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let mut of_parcels: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for (_, holding) in layers.holdings.index().iter() {
        let Some((_, row)) = layers.holdings.get(holding) else {
            continue;
        };
        match row.object {
            HoldingObject::Dwelling(dwelling) => {
                of_dwellings
                    .entry(dwelling)
                    .or_default()
                    .push((holding, row));
            }
            HoldingObject::Parcel(parcel) => {
                of_parcels.entry(parcel).or_default().push((holding, row));
            }
            HoldingObject::RuralUnit(..) => {}
        }
    }
    let mut residents = Residents::default();
    let mut homes = Vec::new();
    for (id, feature) in layers.dwellings.index().iter() {
        let Some((_, dwelling)) = layers.dwellings.get(feature) else {
            continue;
        };
        let Some((_, structure)) = layers.physical.structures.get(dwelling.structure) else {
            continue;
        };
        let held = of_dwellings
            .get(&feature)
            .or_else(|| of_parcels.get(&structure.parcel))
            .map_or(&[][..], Vec::as_slice);
        let given = residents.resident(ruleset, held);
        let occupied = occupier(ruleset, held);
        let lives_by = given.and(occupied);
        let resident = match given {
            Some(Holder::Party(Party::Household(household))) => Resident::Authored(*household),
            Some(Holder::Open(open)) => Resident::Open(open.class.clone()),
            _ => Resident::NotGiven(match occupied {
                Some((_, Holder::Party(Party::Actor(actor)))) => Some(*actor),
                _ => None,
            }),
        };
        let shares = &ruleset.mechanisms.society.dwelling_shares;
        let share = shares.get(dwelling.share.as_str());
        homes.push(Home {
            id,
            feature,
            holds: share.and_then(|share| share.holds(dwelling.floor_area)),
            building_type: structure.kind,
            share: dwelling.share,
            resident,
            structure: dwelling.structure,
            parcel: structure.parcel,
            held: occupied.or(last_holder(held)).map(|(holding, _)| holding),
            lives_by: lives_by.map(|(holding, _)| holding),
        });
    }
    homes
}

/// Plans the authored households, in the order of their identifiers: what each may be, and its
/// home, which is that of the document's holdings or else one that [`house`] finds.
fn plan_authored<'a>(
    layers: &'a Layers,
    ruleset: &Ruleset,
    classes: &Classes<'_>,
    homes: &mut [Home<'a>],
) -> Result<Vec<Planned<'a>>, PopulateError> {
    let actors = &layers.actors;
    let mut heads = BTreeMap::new();
    for person in actors.persons.iter() {
        if let Some((_, person)) = actors.persons.get(person)
            && person.head
        {
            heads.entry(person.household).or_insert(person.statuses);
        }
    }
    let mut lived_in = BTreeMap::new();
    for (at, home) in homes.iter().enumerate() {
        if let Resident::Authored(household) = home.resident {
            lived_in.insert(household, at);
        }
    }

    let mut planned = Vec::new();
    let mut homeless = Vec::new();
    for (id, household) in actors.households.index().iter() {
        let Some((_, row)) = actors.households.get(household) else {
            continue;
        };
        let options = if let Some(kind) = &row.kind {
            let kinds = &ruleset.mechanisms.work.institutional_households;
            Options::Institution(position(kinds, "kind of institutional household", kind)?)
        } else if let Some(class) = &row.class {
            Options::Classes(vec![classes.position(class)?])
        } else {
            let open = classes.open_to(heads.get(&household).map_or(&[][..], Vec::as_slice));
            if open.is_empty() {
                let household = id.clone();
                return Err(PopulateError::NoClass { household });
            }
            Options::Classes(open)
        };
        let home = lived_in.get(&household).copied();
        if let (None, Options::Classes(options)) = (home, &options) {
            homeless.push(Homeless {
                planned: planned.len(),
                household,
                family_of: row.family_of,
                classes: options.iter().map(|&class| classes.at(class)).collect(),
            });
        }
        planned.push(Planned {
            key: id,
            authored: Some(household),
            home,
            options,
        });
    }

    house(&homeless, &mut planned, homes);
    for planned in &mut planned {
        let Some(home) = planned.home.map(|at| &homes[at]) else {
            continue;
        };
        planned.key = home.id;
        if let Options::Classes(options) = &mut planned.options {
            let seeks = |class: &u8| home.is_sought_by(classes.at(*class));
            if options.iter().any(seeks) {
                options.retain(seeks);
            }
        }
    }
    Ok(planned)
}

/// An ordinary authored household that lives in no dwelling by the document's holdings.
struct Homeless<'c> {
    /// Its index into the planned households.
    planned: usize,
    household: Handle<AuthoredHousehold>,
    /// The actor whose family it is.
    family_of: Option<Handle<Actor>>,
    /// The classes it may be of.
    classes: Vec<&'c Class>,
}

impl Homeless<'_> {
    /// Makes the home at the index `home` its own.
    fn move_in(&self, home: usize, planned: &mut [Planned<'_>], homes: &mut [Home<'_>]) {
        homes[home].resident = Resident::Authored(self.household);
        planned[self.planned].home = Some(home);
    }
}

/// Gives each of the homeless, where it can, a home whose resident the document does not give:
/// first a home of the actor whose family it is, and once every family has had its turn, a home of
/// a kind that its class seeks.
fn house(homeless: &[Homeless<'_>], planned: &mut [Planned<'_>], homes: &mut [Home<'_>]) {
    for family in homeless {
        let Some(actor) = family.family_of else {
            continue;
        };
        let held = |home: &Home<'_>| match home.resident {
            Resident::NotGiven(holder) => holder == Some(actor),
            _ => false,
        };
        let lived_in = first_home(homes, &family.classes, |_| true, held);
        if let Some(home) = lived_in.or_else(|| homes.iter().position(held)) {
            family.move_in(home, planned, homes);
        }
    }
    let free = |home: &Home<'_>| matches!(home.resident, Resident::NotGiven(_));
    for household in homeless {
        if planned[household.planned].home.is_some() {
            continue;
        }
        if let Some(home) = first_home(homes, &household.classes, |kind| !kind.by_grant, free) {
            household.move_in(home, planned, homes);
        }
    }
}

/// The first of the homes that `free` accepts for a household of one of `classes`. Only the kinds
/// of dwelling that the classes live in and that `kinds` accepts will do. For one class, a home of
/// a kind that comes earlier in its order is taken before any of a later kind. Several have no
/// common order, so the first home of any of their kinds is taken.
fn first_home(
    homes: &[Home<'_>],
    classes: &[&Class],
    kinds: impl Fn(&Dwelling) -> bool,
    free: impl Fn(&Home<'_>) -> bool,
) -> Option<usize> {
    let lived_in = classes.iter().flat_map(|class| &class.dwellings);
    let lived_in: Vec<_> = lived_in.filter(|kind| kinds(kind)).collect();
    let first = |kinds: &[&Dwelling]| {
        let mut homes = homes.iter();
        homes.position(|home| free(home) && kinds.iter().any(|kind| home.is_of(kind)))
    };
    match classes {
        [_] => lived_in.chunks(1).find_map(first),
        _ => first(&lived_in),
    }
}

/// The ruleset's classes, with their weights in the settlement.
struct Classes<'a> {
    society: &'a SocietySection,
    /// The weight of each class, in the ruleset's order: the least and the most of its share of
    /// households added together, and so twice the midpoint. It is 0 for a class with no share.
    weights: Vec<i64>,
}

impl<'a> Classes<'a> {
    /// Reads the ruleset's classes, and the shares of households by class from its [`prior`]s.
    fn read(ruleset: &'a Ruleset, settlement_kind: &Id) -> Result<Self, PopulateError> {
        let mechanisms = &ruleset.mechanisms;
        let society = &mechanisms.society;
        let institutions = &mechanisms.work.institutional_households;
        check_count("classes", society.classes.len())?;
        check_count("kinds of institutional household", institutions.len())?;
        let kinds = &mechanisms.settlements.settlement_kinds;
        position(kinds, "kind of settlement", settlement_kind)?;

        let shares = prior(ruleset, settlement_kind, |people| {
            (!people.classes.is_empty()).then_some(&people.classes)
        });
        let shares = shares.ok_or(PopulateError::NoClassShares)?;
        let weight = |class: &Class| {
            let share = shares.get(class.id.as_str());
            share.map_or(0, |share| {
                i64::from(share.range.least.get()) + i64::from(share.range.most.get())
            })
        };
        let weights: Vec<i64> = society.classes.iter().map(weight).collect();
        if weights.iter().all(|&weight| weight == 0) {
            return Err(PopulateError::NoClassShares);
        }
        Ok(Self { society, weights })
    }

    /// The position of a class the document names.
    fn position(&self, class: &Id) -> Result<u8, PopulateError> {
        position(&self.society.classes, "class", class)
    }

    /// The class at a position.
    fn at(&self, position: u8) -> &'a Class {
        let class = self.society.classes.iter().nth(usize::from(position));
        class.expect("a position is that of a class")
    }

    /// The positions of the classes that a household may take whose head has the statuses
    /// `given`: the first that they alone make it one of, whatever its share, or if there is none,
    /// every class with a share that is open to them.
    fn open_to(&self, given: &[PersonStatus]) -> Vec<u8> {
        let mut classes = self.society.classes.iter();
        let made = classes.position(|class| self.allows(class, given) && is_made_by(class, given));
        if let Some(class) = made {
            return vec![u8::try_from(class).expect("the classes were counted")];
        }
        self.with_shares(|class| self.allows(class, given))
    }

    /// The positions of the classes that have a share of the settlement's households and that
    /// `admit` accepts.
    fn with_shares(&self, admit: impl Fn(&Class) -> bool) -> Vec<u8> {
        (0..=u8::MAX)
            .zip(self.society.classes.iter().zip(&self.weights))
            .filter(|(_, (class, weight))| **weight > 0 && admit(class))
            .map(|(position, _)| position)
            .collect()
    }

    /// Whether a head with the statuses `given` can be of the class: in each dimension of the
    /// statuses it sits within, the head holds one of them, and if every test asks for a status,
    /// one of those as well. A dimension that `given` leaves out rules nothing out.
    fn allows(&self, class: &Class, given: &[PersonStatus]) -> bool {
        let asked = asked_by(class);
        let may_hold = |status: &&Id| {
            let dimension = self.society.statuses.get(status.as_str());
            let dimension = dimension.map(|status| &status.dimension);
            let mut given = given.iter();
            let given = given.find(|given| Some(&given.dimension) == dimension);
            given.is_none_or(|given| given.status == **status)
        };
        if !asked.is_empty() && !asked.iter().any(may_hold) {
            return false;
        }
        given.iter().all(|given| {
            let of_dimension = |status: &&Id| {
                let status = self.society.statuses.get(status.as_str());
                status.is_some_and(|status| status.dimension == given.dimension)
            };
            let mut within = class.statuses.iter().filter(of_dimension).peekable();
            within.peek().is_none() || within.any(|status| *status == given.status)
        })
    }
}

/// What `pick` takes from the ruleset's prior on the people of the whole of a settlement of a
/// kind, or if it takes nothing from that, from the first prior for the whole of any that it does.
fn prior<'a, T>(
    ruleset: &'a Ruleset,
    settlement_kind: &Id,
    pick: impl Fn(&'a PeoplePrior) -> Option<T>,
) -> Option<T> {
    let priors = ruleset.mechanisms.generation.priors.iter();
    let priors = priors.filter(|prior| prior.location.is_none());
    let mut found =
        priors.filter_map(|prior| Some((&prior.settlement_kind, pick(prior.people.as_ref()?)?)));
    let own = found.clone().find(|(kind, _)| *kind == settlement_kind);
    own.or_else(|| found.next()).map(|(_, found)| found)
}

/// The statuses of which every head of a class's households holds one: those that its tests ask
/// for, if each of them asks for some.
fn asked_by(class: &Class) -> Vec<&Id> {
    if class.tests.iter().any(|test| test.statuses.is_empty()) {
        return Vec::new();
    }
    class.tests.iter().flat_map(|test| &test.statuses).collect()
}

/// Whether the statuses `given` meet a test of the class that asks for nothing else.
fn is_made_by(class: &Class, given: &[PersonStatus]) -> bool {
    class.tests.iter().any(|test| {
        let statuses = test.statuses.clone();
        let only_statuses = ClassTest {
            statuses,
            ..ClassTest::default()
        };
        *test == only_statuses
            && given
                .iter()
                .any(|given| test.statuses.contains(&given.status))
    })
}

/// Checks that a run has room for the position of each of `count` declarations.
fn check_count(what: &'static str, count: usize) -> Result<(), PopulateError> {
    check_most(what, count, MOST_POSITIONS)
}

/// Checks that `count` is at most `most`.
fn check_most(what: &'static str, count: usize, most: usize) -> Result<(), PopulateError> {
    if count > most {
        return Err(PopulateError::TooMany { what, most });
    }
    Ok(())
}

/// The position of the declaration `id` in the ruleset's list.
fn position<T: Declared>(
    declared: &Declarations<T>,
    what: &'static str,
    id: &Id,
) -> Result<u8, PopulateError> {
    let at = declared.iter().position(|item| item.id() == id);
    let at = at.ok_or_else(|| PopulateError::Undeclared {
        what,
        id: id.clone(),
    })?;
    let most = MOST_POSITIONS;
    u8::try_from(at).map_err(|_| PopulateError::TooMany { what, most })
}

/// The position of the occupation `id` in the ruleset's list.
fn occupation_at(ruleset: &Ruleset, id: &Id) -> Result<Position, PopulateError> {
    let what = "occupation";
    let at = position(&ruleset.mechanisms.work.occupations, what, id)?;
    let most = Position::MOST;
    Position::new(at.into()).ok_or(PopulateError::TooMany { what, most })
}

/// A household to be made.
struct Planned<'a> {
    /// The identifier that its draws are keyed by: its home's, or if it has none, its own in the
    /// document.
    key: &'a Id,
    /// The authored household that it is, if it is one.
    authored: Option<Handle<AuthoredHousehold>>,
    /// Its home, as an index into the homes.
    home: Option<usize>,
    options: Options,
}

/// What a household to be made may be.
enum Options {
    /// An institutional household, of the kind at a position in the ruleset's list.
    Institution(u8),
    /// An ordinary household, of one of the classes at these positions. There is at least one.
    Classes(Vec<u8>),
}

/// How many have each of a list of things that are to be shared out, such as classes among
/// households.
struct Tally {
    /// The weight of each thing, in proportion to its share.
    weights: Vec<i64>,
    /// The total of the weights.
    total: i64,
    /// How many have each.
    counts: Vec<i64>,
    /// How many the shares are of, those who have none of the things included.
    all: i64,
    /// How many the share of each thing comes to, to the nearest one with halves up.
    wanted: Vec<i64>,
}

impl Tally {
    /// Things that nobody has yet, whose shares are of `all`.
    fn new(weights: Vec<i64>, all: usize) -> Self {
        let total: i64 = weights.iter().sum();
        let all = i64::try_from(all).expect("a table has fewer rows than 2^32");
        let wanted = weights
            .iter()
            .map(|weight| (2 * all * weight + total) / (2 * total));
        Self {
            total,
            counts: vec![0; weights.len()],
            wanted: wanted.collect(),
            weights,
            all,
        }
    }

    /// Sets aside each thing that more have than its share comes to. Those who are left then share
    /// out the other things by their weights, as if those were all, and so on until no other has
    /// more than its share. A thing that is set aside is taken out of the `options` of each chooser
    /// who may have another.
    fn set_aside(&mut self, options: &mut [Vec<u8>]) {
        let mut aside = vec![false; self.weights.len()];
        // Those who are left are at least as many as have the other things, so not every thing can
        // be over its share, and the total stays above zero.
        while let Some(over) = (0..=u8::MAX)
            .zip(&aside)
            .find(|&(thing, aside)| !aside && self.short(thing) < 0)
            .map(|(thing, _)| usize::from(thing))
        {
            aside[over] = true;
            self.all -= self.counts[over];
            self.total -= self.weights[over];
        }
        for options in options {
            let is_left = |thing: &u8| !aside[usize::from(*thing)];
            if options.iter().any(is_left) {
                options.retain(is_left);
            }
        }
    }

    /// How many a thing is short of its share, times the total of the weights.
    fn short(&self, thing: u8) -> i64 {
        let thing = usize::from(thing);
        self.all * self.weights[thing] - self.counts[thing] * self.total
    }

    /// The thing that is furthest below its share, or the first of several.
    fn furthest_below(&self, options: &[u8]) -> u8 {
        let furthest = options
            .iter()
            .min_by_key(|&&thing| Reverse(self.short(thing)));
        *furthest.expect("there is at least one option")
    }

    /// Settles which thing each of the choosers takes, of whom `options` gives what each may have,
    /// at least one thing, in the order in which they choose. Those with one option are counted
    /// first. Each of the others takes what is then furthest below its share. In further rounds,
    /// each changes to another where that brings the two nearer to their shares, until a round
    /// moves none.
    fn choose(&mut self, options: &[Vec<u8>]) -> Vec<u8> {
        for options in options {
            if let [only] = options[..] {
                self.counts[usize::from(only)] += 1;
            }
        }
        let mut chosen = Vec::with_capacity(options.len());
        for options in options {
            let first = self.furthest_below(options);
            if options.len() > 1 {
                self.counts[usize::from(first)] += 1;
            }
            chosen.push(first);
        }
        // Each move brings the counts nearer to the shares, so the rounds come to an end.
        let mut moved = true;
        while moved {
            moved = false;
            for (options, chosen) in options.iter().zip(&mut chosen) {
                let other = self.furthest_below(options);
                if self.short(other) - self.short(*chosen) > self.total {
                    self.counts[usize::from(*chosen)] -= 1;
                    self.counts[usize::from(other)] += 1;
                    *chosen = other;
                    moved = true;
                }
            }
        }
        chosen
    }

    /// For each thing, how many have it, and how many its share comes to, to the nearest one with
    /// halves up.
    fn results(&self) -> impl Iterator<Item = (u64, u64)> {
        let counts = self.counts.iter().zip(&self.wanted);
        counts.map(|(count, wanted)| (count.cast_unsigned(), wanted.cast_unsigned()))
    }
}

/// Settles the class of every ordinary household, as [`Tally::choose`] does, in random turns.
fn choose_classes(
    classes: &Classes<'_>,
    planned: &mut [Planned<'_>],
    seed: Seed,
) -> Vec<ClassCount> {
    let ordinary = |planned: &&Planned<'_>| matches!(planned.options, Options::Classes(_));
    let households = planned.iter().filter(ordinary).count();
    let mut tally = Tally::new(classes.weights.clone(), households);
    let mut choosers = Vec::new();
    let mut options = Vec::new();
    for at in turns(seed, CLASS_TURN, planned.iter().map(|planned| planned.key)) {
        if let Options::Classes(classes) = &planned[at].options {
            choosers.push(at);
            options.push(classes.clone());
        }
    }
    for (at, class) in choosers.into_iter().zip(tally.choose(&options)) {
        planned[at].options = Options::Classes(vec![class]);
    }
    let results = classes.society.classes.iter().zip(tally.results());
    let count = |(class, (households, wanted)): (&Class, _)| ClassCount {
        class: class.id.clone(),
        households,
        wanted,
    };
    results.map(count).collect()
}

/// The order in which the households with the keys `keys` choose, as indices into them: by a draw
/// for each, for the purpose given, and then as they are given. Adding a key changes the order of no
/// others.
fn turns<'a>(seed: Seed, purpose: Purpose, keys: impl Iterator<Item = &'a Id>) -> Vec<usize> {
    let draw = |key: &Id| random(seed, text_key(key.as_str()), 0, purpose, 0);
    let mut turns: Vec<_> = keys.map(draw).zip(0..).collect();
    turns.sort_unstable();
    turns.into_iter().map(|(_, at)| at).collect()
}

#[cfg(test)]
mod tests;
