//! The money and goods that a run starts with.
//!
//! "Accounts" in `docs/specs/run-state.md` specifies the rules, in the order of this file: the
//! accounts of the households, with the farm stock of those that have some in `farm`, those of the
//! actors' funds, those of the rural units, in `harvest`, those of the establishments, in
//! `capital`, and the money good that the issue account holds against all the money.

use std::collections::BTreeMap;

use tenure_core::document::Id;
use tenure_core::fixed::{Money, Price, Quantity};
use tenure_core::layers::Layers;
use tenure_core::layers::actors::{Actor as ActorFeature, Household as AuthoredHousehold};
use tenure_core::layers::establishments::Premises;
use tenure_core::layers::structures::Structure;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::actors::{ChargeAmount, Fund, Purpose, Reserve, SurplusStep};
use tenure_core::ruleset::goods::Good as DeclaredGood;
use tenure_core::ruleset::levies::Opening;
use tenure_core::ruleset::markets::Attachment;
use tenure_core::ruleset::society::{Class, SocietySection};
use tenure_core::ruleset::work::Residence;
use tenure_core::table::Handle;

use super::PopulateError;
use crate::accounts::{Account, AccountError, Accounts, Amount, Category, Good, Owner};
use crate::actors::Actors;
use crate::establishments::Establishments;
use crate::holdings::{Holder, Holdings};
use crate::jobs::Jobs;
use crate::markets::Markets;
use crate::markets::demand::MarketDemand;
use crate::needs::{self, DailyNeed, Filler, NeedRules};
use crate::population::{Household, HouseholdRow, Population, Standing};
use crate::production::reference_price;
use crate::rural::RuralUnits;

mod capital;
mod demand;
mod farm;
mod harvest;

use farm::Farms;
pub(super) use farm::first_day;

/// The most days of a need that a household starts with as goods. A good that keeps for less is
/// held as money instead.
const DAYS_IN_STORE: u32 = 28;

/// The days of needs that a household starts with, as goods and money together, if its class is
/// that of the idle.
const DAYS_OF_IDLE: u32 = 7;

/// The days for the poorest band of wealth, and for an institutional household.
const DAYS_OF_POOREST: u32 = 28;

/// The days for a band that is neither the poorest nor the richest.
const DAYS_OF_MIDDLING: u32 = 91;

/// The days for the richest band.
const DAYS_OF_RICHEST: u32 = 364;

/// What the money and goods are for: the rest of the state that a run starts with.
pub(super) struct Owners<'a> {
    pub(super) population: &'a Population,
    pub(super) actors: &'a Actors,
    pub(super) establishments: &'a Establishments,
    pub(super) jobs: &'a Jobs,
    pub(super) markets: &'a Markets,
    pub(super) rural: &'a RuralUnits,
    pub(super) holdings: &'a Holdings,
    /// The first day of the run, as [`first_day`] gives it.
    pub(super) first_day: i64,
    /// The kind of settlement that the city is.
    pub(super) settlement_kind: &'a Id,
    /// The authored households, each with the household of the run that it is.
    pub(super) authored: Vec<(Handle<AuthoredHousehold>, Handle<Household>)>,
}

/// Opens an account for each household, then each fund, each rural unit and each establishment, in
/// the order of their identifiers, with what it starts with. The money good comes last, since it
/// covers all the money. Gives with them what is taken to have been sought at the markets before the
/// run, since some of that follows from what the establishments start with.
pub(super) fn accounts(
    layers: &Layers,
    ruleset: &Ruleset,
    owners: &Owners<'_>,
) -> Result<(Accounts, MarketDemand), PopulateError> {
    let mut accounts = Accounts::new(ruleset.mechanisms.goods.goods.len());
    open_households(layers, ruleset, owners, &mut accounts)?;
    open_funds(layers, ruleset, owners, &mut accounts)?;
    harvest::open_rural_units(layers, ruleset, owners, &mut accounts)?;
    let inputs = capital::open_establishments(ruleset, owners, &mut accounts)?;
    back_money(ruleset, &mut accounts)?;
    let demand = demand::opening_demand(layers, ruleset, owners, &inputs)?;
    Ok((accounts, demand))
}

/// Gives an account money from issue or goods from production, or returns `None` if a balance or a
/// total would be too much to count.
fn give(accounts: &mut Accounts, to: Account, amount: Amount) -> Option<()> {
    let from = match amount {
        Amount::Money(_) => Account::Issue,
        Amount::Goods(..) => Account::Production,
    };
    match accounts.transfer(from, to, amount, Category::Opening) {
        Ok(()) => Some(()),
        Err(AccountError::Overflow) => None,
        Err(error) => unreachable!("an opening balance is refused only if it overflows: {error}"),
    }
}

/// Gives an account its goods and then its money, or returns `None` as [`give`] does.
fn give_share(accounts: &mut Accounts, to: Account, share: Share) -> Option<()> {
    give_goods(accounts, to, share.goods)?;
    give(accounts, to, Amount::Money(share.money))
}

/// Gives an account goods, or returns `None` as [`give`] does.
fn give_goods(accounts: &mut Accounts, to: Account, goods: Vec<(Good, Quantity)>) -> Option<()> {
    for (good, quantity) in goods {
        give(accounts, to, Amount::Goods(good, quantity))?;
    }
    Some(())
}

/// Opens the accounts of the households, each with its goods and then its money, so that the
/// stocks of each are stored together.
fn open_households(
    layers: &Layers,
    ruleset: &Ruleset,
    owners: &Owners<'_>,
    accounts: &mut Accounts,
) -> Result<(), PopulateError> {
    let population = owners.population;
    let rules = NeedRules::read(ruleset);
    let supply = Supply::read(ruleset);
    let rooms = Rooms::read(layers, ruleset, owners);
    let farms = Farms::read(ruleset, owners.rural, owners.holdings, owners.first_day)?;
    let households = population.households();
    let mut needs = Vec::new();
    for (&id, household) in households.index().iter() {
        let opened = accounts.open(Owner::Household(id));
        let account = opened.expect("no two households have the same identifier");
        let account = Account::Holder(account);
        let Some(row) = supply.needs_of(&rules, population, household, &mut needs) else {
            continue;
        };
        let mut farm = Some(Vec::new());
        let terms = match row.standing {
            Standing::Ordinary { class, .. } => {
                let teams = farms.teams_of(household);
                farm = teams
                    .zip(farms.seed_of(household))
                    .map(|(teams, seed)| [teams, seed].concat());
                let own_grain = farms.own_grain(class, household);
                let class = &supply.classes[usize::from(class)];
                Terms {
                    days: class.days,
                    staple: class.staple,
                    own_grain,
                    room: rooms.of_household(population, household, &row, class.room),
                }
            }
            Standing::Institution { .. } => Terms {
                days: DAYS_OF_POOREST,
                staple: None,
                own_grain: None,
                room: 0,
            },
        };
        let given = supply.share(&needs, terms).and_then(|mut share| {
            share.goods.extend(farm?);
            give_share(accounts, account, share)
        });
        given.ok_or_else(|| too_much_for(ruleset, row.standing))?;
    }
    Ok(())
}

/// The error for a household of this standing.
fn too_much_for(ruleset: &Ruleset, standing: Standing) -> PopulateError {
    let mechanisms = &ruleset.mechanisms;
    let (what, id) = match standing {
        Standing::Ordinary { class, .. } => {
            let class = mechanisms.society.classes.iter().nth(class.into());
            ("class", class.map(|class| &class.id))
        }
        Standing::Institution { kind } => {
            let kinds = &mechanisms.work.institutional_households;
            let kind = kinds.iter().nth(kind.into());
            ("kind of institutional household", kind.map(|kind| &kind.id))
        }
    };
    let id = id.expect("a household is of a standing that the ruleset declares");
    PopulateError::TooMuch {
        what,
        id: id.clone(),
    }
}

/// What the ruleset gives that decides how much a household starts with.
struct Supply {
    /// The goods, in the ruleset's order. A flow good, which cannot be held, is `None`.
    goods: Vec<Option<GoodRule>>,
    classes: Vec<ClassRule>,
    /// Whether the members of each kind of institutional household live in only in part, and so
    /// eat at home.
    eats_out: Vec<bool>,
}

/// How a good is held.
struct GoodRule {
    /// Its reference price, or the par of the money good.
    price: Price,
    /// Whether it keeps for as long as households start with goods for.
    keeps: bool,
    /// The chargeable mass of a thousandth of its unit or of an item, in milligrams.
    mass: u128,
}

/// What the households of a class start with.
struct ClassRule {
    /// The days of their needs that they have, in goods and money together.
    days: u32,
    /// The need whose good they work at home, as its position among the ruleset's needs.
    staple: Option<usize>,
    /// The room in the store of a dwelling of theirs, in milligrams.
    room: u128,
}

/// How much a household starts with, and the room it has for goods.
#[derive(Clone, Copy)]
struct Terms {
    /// The days of its needs that it has, in goods and money together.
    days: u32,
    /// The need that is stored after the others.
    staple: Option<usize>,
    /// The good that it grows for that need, if it does, and the days that it has it for.
    own_grain: Option<(Good, u32)>,
    /// The room, in milligrams.
    room: u128,
}

/// What a household starts with.
#[derive(Default)]
struct Share {
    goods: Vec<(Good, Quantity)>,
    money: Money,
}

impl Supply {
    fn read(ruleset: &Ruleset) -> Self {
        let mechanisms = &ruleset.mechanisms;
        let goods = mechanisms.goods.goods.iter();
        let classes = mechanisms.society.classes.iter();
        let kinds = mechanisms.work.institutional_households.iter();
        Self {
            goods: goods.map(|good| GoodRule::read(ruleset, good)).collect(),
            classes: classes
                .map(|class| ClassRule::read(ruleset, class))
                .collect(),
            eats_out: kinds
                .map(|kind| kind.residence == Residence::Part)
                .collect(),
        }
    }

    /// Puts in `needs` what a household needs on the first day, and returns its row. Returns `None`
    /// if it needs nothing, having no people or only some who eat elsewhere.
    fn needs_of<'n>(
        &self,
        rules: &'n NeedRules,
        population: &Population,
        household: Handle<Household>,
        needs: &mut Vec<DailyNeed<'n>>,
    ) -> Option<HouseholdRow> {
        let row = population.households().table().get(household);
        let row = row.expect("the index has the households that there are");
        // Members who live in only in part eat at home.
        if let Standing::Institution { kind } = row.standing
            && self.eats_out[usize::from(kind)]
        {
            return None;
        }
        let (_, head) = population.members(household).next()?;
        let people = population.members(household).map(|(_, person)| person);
        rules.of_household(row.standing, &head.statuses, people, 0, needs);
        Some(row)
    }

    /// Those of its `needs` that a household of this standing buys for every day. The others are
    /// its staple, which it works at home, and what it needs only on the days of a mark.
    fn bought<'n, 'r>(
        &self,
        needs: &'n [DailyNeed<'r>],
        standing: Standing,
    ) -> impl Iterator<Item = &'n DailyNeed<'r>> + use<'n, 'r> {
        let staple = match standing {
            Standing::Ordinary { class, .. } => self.classes[usize::from(class)].staple,
            Standing::Institution { .. } => None,
        };
        needs.iter().filter(move |need| {
            let is_staple = need.need.is_some() && need.need == staple;
            !is_staple && need.marks.is_empty()
        })
    }

    /// What a household with the needs `needs` starts with, or `None` if it would be too much to
    /// count.
    ///
    /// The money for a need is what the first good for it costs for all the days, less what the
    /// part that is in store costs. So what a household has for a need, in goods and money, is
    /// worth the same however much of it is in store. Only of grain of its own can it have more in
    /// store than that, and then it has no money for the need.
    fn share(&self, needs: &[DailyNeed<'_>], terms: Terms) -> Option<Share> {
        let Terms {
            days,
            staple,
            own_grain,
            mut room,
        } = terms;
        let is_staple = |need: &&DailyNeed<'_>| need.need.is_some() && need.need == staple;
        let others = needs.iter().filter(|need| !is_staple(need));
        let mut share = Share::default();
        for need in others.chain(needs.iter().filter(is_staple)) {
            let filler = &need.goods[0];
            let Some(good) = &self.goods[usize::from(filler.good)] else {
                continue;
            };
            if !need.marks.is_empty() {
                continue;
            }
            let wanted = to_fill(filler, need.amount, days)?;
            let own_grain = own_grain
                .filter(|&(good, _)| is_staple(&need) && good.0 == filler.good)
                .map_or(0, |(_, days)| days);
            let mut stored = Quantity::ZERO;
            if good.keeps {
                stored = to_fill(filler, need.amount, days.min(DAYS_IN_STORE).max(own_grain))?;
                if let Ok(fits) = i64::try_from(room / good.mass) {
                    stored = stored.min(Quantity(fits));
                }
                room -= u128::from(stored.0.unsigned_abs()) * good.mass;
            }
            if stored > Quantity::ZERO {
                share.goods.push((Good(filler.good), stored));
            }
            let money = good.price.checked_cost(wanted)?;
            let money = money.checked_sub(good.price.checked_cost(stored)?)?;
            let money = money.max(Money::ZERO);
            share.money = share.money.checked_add(money)?;
        }
        Some(share)
    }
}

/// The quantity of a good that fills `amount` a day for `days` days, or `None` if it is too much to
/// count.
fn to_fill(filler: &Filler, amount: needs::Amount, days: u32) -> Option<Quantity> {
    let amount = amount.for_days(days);
    let quantity = filler.to_fill(amount);
    // Both stop at the most that they can be.
    (amount.0 < u64::MAX && quantity < Quantity::MAX).then_some(quantity)
}

impl GoodRule {
    fn read(ruleset: &Ruleset, good: &DeclaredGood) -> Option<Self> {
        if good.is_flow() {
            return None;
        }
        let price = reference_price(ruleset, good);
        let mass = good.mass.as_ref();
        let mass = mass.expect("loading a ruleset checks that a stocked good has a mass");
        let keeping = good.keeping.as_ref();
        Some(Self {
            price: price.expect("loading a ruleset checks that a stocked good has a price"),
            keeps: keeping.is_none_or(|loss| loss.days.get() >= DAYS_IN_STORE),
            // Grams to a unit are milligrams to a thousandth of one.
            mass: u128::from(mass.get()) * if good.unit.is_counted() { 1000 } else { 1 },
        })
    }
}

impl ClassRule {
    fn read(ruleset: &Ruleset, class: &Class) -> Self {
        let mechanisms = &ruleset.mechanisms;
        let staple = class.staple.as_ref();
        let mut needs = mechanisms.goods.needs.iter();
        let mut stores = mechanisms.markets.stores.iter();
        let store = stores.find(|store| {
            store.attached.iter().any(|place| match place {
                Attachment::Dwelling { classes } => {
                    classes.is_empty() || classes.contains(&class.id)
                }
                _ => false,
            })
        });
        Self {
            days: days(&mechanisms.society, class),
            staple: staple.and_then(|staple| needs.position(|need| need.id == staple.need)),
            room: store.map_or(0, |store| milligrams(store.capacity.get())),
        }
    }
}

/// The days of their needs that the households of a class start with.
fn days(society: &SocietySection, class: &Class) -> u32 {
    if class.tests.iter().any(|test| test.idle) {
        return DAYS_OF_IDLE;
    }
    let bands = &society.wealth_bands;
    let band = class.wealth_band.as_ref();
    let band = band.and_then(|band| bands.iter().position(|one| one.id == *band));
    match band {
        // A single band is neither poor nor rich.
        Some(_) if bands.len() == 1 => DAYS_OF_MIDDLING,
        Some(0) => DAYS_OF_POOREST,
        Some(band) if band + 1 == bands.len() => DAYS_OF_RICHEST,
        _ => DAYS_OF_MIDDLING,
    }
}

fn milligrams(kilograms: u32) -> u128 {
    u128::from(kilograms) * 1_000_000
}

/// The stores of buildings that a household may have the use of.
struct Rooms<'a> {
    layers: &'a Layers,
    /// The room in the stores of each building with one dwelling, in milligrams.
    buildings: BTreeMap<Handle<Structure>, u128>,
    /// Who runs each establishment in a building.
    operators: BTreeMap<Handle<Structure>, Vec<Option<Holder>>>,
}

impl<'a> Rooms<'a> {
    fn read(layers: &'a Layers, ruleset: &Ruleset, owners: &Owners<'_>) -> Self {
        let mut dwellings: BTreeMap<_, usize> = BTreeMap::new();
        for dwelling in layers.dwellings.iter() {
            if let Some((_, row)) = layers.dwellings.get(dwelling) {
                *dwellings.entry(row.structure).or_default() += 1;
            }
        }
        let alone = dwellings
            .into_iter()
            .filter(|&(_, dwellings)| dwellings == 1);
        let mut operators: BTreeMap<_, Vec<_>> = BTreeMap::new();
        let establishments = owners.establishments.establishments().table();
        for establishment in establishments.iter() {
            let row = establishments.get(establishment);
            let row = row.expect("a table lists the rows that it has");
            if let Premises::Structure(structure) = row.premises {
                operators.entry(structure).or_default().push(row.operator);
            }
        }
        Self {
            layers,
            buildings: alone
                .map(|(structure, _)| (structure, room_in(layers, ruleset, structure)))
                .collect(),
            operators,
        }
    }

    /// The room that an ordinary household has, where the store of its dwelling has `dwelling`:
    /// none if it has no home, and that of the building as well if the dwelling is the only one
    /// there and nobody else runs an establishment in it.
    fn of_household(
        &self,
        population: &Population,
        household: Handle<Household>,
        row: &HouseholdRow,
        dwelling: u128,
    ) -> u128 {
        let home = row
            .home
            .and_then(|home| population.dwellings().table().get(home));
        let home = home.and_then(|home| self.layers.dwellings.get(home.feature));
        let Some((_, home)) = home else {
            return 0;
        };
        let operators = self.operators.get(&home.structure);
        let mut operators = operators.into_iter().flatten();
        let building = self.buildings.get(&home.structure);
        let building = building
            .filter(|_| operators.all(|operator| *operator == Some(Holder::Household(household))));
        dwelling + building.copied().unwrap_or(0)
    }
}

/// The room in the stores of a building, in milligrams.
fn room_in(layers: &Layers, ruleset: &Ruleset, structure: Handle<Structure>) -> u128 {
    let mechanisms = &ruleset.mechanisms;
    let structure = layers.physical.structures.get(structure);
    let kind = structure
        .and_then(|(_, structure)| mechanisms.settlements.works.get(structure.kind.as_str()));
    let building = kind.and_then(|kind| kind.building());
    let stores = building.into_iter().flat_map(|building| &building.stores);
    stores
        .filter_map(|stores| {
            let kind = mechanisms.markets.stores.get(stores.store.as_str())?;
            let count = stores.count.as_ref().map_or(1, |count| count.get());
            Some(milligrams(kind.capacity.get()) * u128::from(count))
        })
        .sum()
}

/// Opens the accounts of the actors' funds.
fn open_funds(
    layers: &Layers,
    ruleset: &Ruleset,
    owners: &Owners<'_>,
    accounts: &mut Accounts,
) -> Result<(), PopulateError> {
    let kinds = &ruleset.mechanisms.actors.actors;
    let goods = &ruleset.mechanisms.goods.goods;
    let members = members(layers, owners);
    let (actors, funds) = (owners.actors.actors().table(), owners.actors.funds());
    for (&id, fund) in funds.index().iter() {
        let opened = accounts.open(Owner::Fund(id));
        let account = opened.expect("no two funds have the same identifier");
        let account = Account::Holder(account);
        let row = funds.table().get(fund);
        let actor = row.and_then(|row| Some((row.position, actors.get(row.actor)?)));
        let (position, actor) = actor.expect("a fund has an actor");
        let kind = kinds.iter().nth(usize::from(actor.kind));
        let fund = kind.and_then(|kind| kind.funds.iter().nth(usize::from(position)));
        let fund = fund.expect("a fund is one of those of the actor's kind");
        let too_much = || PopulateError::TooMuch {
            what: "fund",
            id: fund.id.clone(),
        };
        for step in &fund.surplus {
            if let SurplusStep::Reserve {
                target: Reserve::Stock { good, quantity },
            } = step
            {
                let good = goods.iter().position(|one| one.id == *good);
                let good = good.and_then(|good| u8::try_from(good).ok());
                let good = good.expect("loading a ruleset resolves its references");
                let stock = Amount::Goods(Good(good), quantity.get());
                give(accounts, account, stock).ok_or_else(too_much)?;
            }
        }
        let members = |institution: &Id| {
            let members = members.get(&actor.feature);
            let members = members.and_then(|members| members.get(institution));
            members.copied().unwrap_or(0)
        };
        let money = year_of_charges(ruleset, fund, members);
        let given = money.and_then(|money| give(accounts, account, Amount::Money(money)));
        given.ok_or_else(too_much)?;
    }
    Ok(())
}

/// The number of people in the institutional households of each kind that each actor keeps.
fn members(
    layers: &Layers,
    owners: &Owners<'_>,
) -> BTreeMap<Handle<ActorFeature>, BTreeMap<Id, usize>> {
    let mut members: BTreeMap<_, BTreeMap<_, _>> = BTreeMap::new();
    for &(authored, household) in &owners.authored {
        let authored = layers.actors.households.get(authored);
        if let Some((_, authored)) = authored
            && let (Some(keeper), Some(kind)) = (authored.keeper, authored.kind)
        {
            let people = owners.population.members(household).count();
            let of_keeper = members.entry(keeper).or_default();
            *of_keeper.entry(kind).or_default() += people;
        }
    }
    members
}

/// What the charges of a fund that are a fixed sum or a sum a head come to in a year, or
/// `None` if it is too much to count. `members` gives the number of people in the institutional
/// households of a kind that its actor keeps.
fn year_of_charges(
    ruleset: &Ruleset,
    fund: &Fund,
    members: impl Fn(&Id) -> usize,
) -> Option<Money> {
    let distributions = &ruleset.mechanisms.levies.distributions;
    // Whether a distribution is given only when something happens, which may be in no year.
    let on_occasion = |distribution: &Id| {
        let distribution = distributions.get(distribution.as_str());
        let open = distribution.and_then(|distribution| distribution.open.as_ref());
        matches!(open, Some(Opening::Occasion { .. }))
    };
    let yearly = fund.charges.iter().map(|charge| {
        let (money, times) = match (&charge.amount, &charge.purpose) {
            // A remittance is paid out of what is collected for it, and a stock is bought only
            // when there is too little of it.
            (_, Purpose::Remittance { .. } | Purpose::Stock { .. }) => return 0,
            (_, Purpose::Distribution { distribution }) if on_occasion(distribution) => return 0,
            (ChargeAmount::Fixed { money }, _) => (money, 1),
            (ChargeAmount::Head { money }, Purpose::Institution { institution }) => {
                (money, members(institution))
            }
            // Nothing says who holds an office, and a share is of receipts that there are none of.
            _ => return 0,
        };
        i128::from(money.get().0) * times as i128
    });
    let mut sum = 0_i128;
    for yearly in yearly {
        sum = sum.checked_add(yearly)?;
    }
    Some(Money(i64::try_from(sum).ok()?))
}

/// Gives the issue account enough of the money good, if there is one, to be worth all the money in
/// existence at par.
fn back_money(ruleset: &Ruleset, accounts: &mut Accounts) -> Result<(), PopulateError> {
    let Some(money_good) = &ruleset.mechanisms.money.money_good else {
        return Ok(());
    };
    let mut goods = ruleset.mechanisms.goods.goods.iter();
    let good = goods.position(|good| good.id == money_good.good);
    let good = good.and_then(|good| u8::try_from(good).ok());
    let good = good.expect("loading a ruleset resolves its references");
    let issued = accounts.money(Account::Issue);
    let issued = issued.expect("the issue account is never closed");
    let par = money_good.par.get().0.unsigned_abs();
    let quantity = issued.0.unsigned_abs().div_ceil(par);
    let quantity = i64::try_from(quantity).ok();
    let given = quantity.and_then(|quantity| {
        let amount = Amount::Goods(Good(good), Quantity(quantity));
        give(accounts, Account::Issue, amount)
    });
    given.ok_or_else(|| PopulateError::TooMuch {
        what: "money good",
        id: money_good.good.clone(),
    })
}

#[cfg(test)]
mod tests;
