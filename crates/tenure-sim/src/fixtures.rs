//! The runs that tests start from.

use std::num::NonZeroU32;
use std::path::Path;
use std::sync::Arc;

use tenure_core::document::ParsedDocument;
use tenure_core::fixed::{Money, Quantity};
use tenure_core::layers::actors::Sex;
use tenure_core::layers::establishments::Premises;
use tenure_core::layers::{LAYERS, Layers};
use tenure_core::random::Seed;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::mechanisms::{Declarations, Declared};
use tenure_core::ruleset::working_time::Latitude;
use tenure_core::table::Handle;

use crate::accounts::{Account, Amount, Asset, Category, Good, Owner, owners};
use crate::debts::{Cause, Debt, DebtKey, Party};
use crate::establishments::EstablishmentRow;
use crate::events::{EventKind, EventNumber};
use crate::herds::Herds;
use crate::holdings::{Holder, HoldingRow, Object};
use crate::jobs::JobRow;
use crate::markets::MarketRow;
use crate::markets::demand::Sought;
use crate::outside::OutsideRoute;
use crate::population::{Household, Person, PersonRow, Position, Relation, Standing};
use crate::rural::eating::Tillage;
use crate::rural::{
    AgeBands, BandRow, ClassRow, LandHolder, LandHoldingRow, LandRow, LandSuperior, RuralUnit,
};
use crate::snapshot::features_in_order;
use crate::step::Run;
use crate::travel::{FacilityUse, Grouping, Groupings};

/// The fixtures of the data model, which hold a small town and a ruleset for it.
const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../tenure-core/tests/fixtures");

const DEATH: EventKind<Person> = EventKind::new(EventNumber::TestDeath);
const DIVISION: EventKind<Household> = EventKind::new(EventNumber::TestDivision);

fn run(mut document: ParsedDocument) -> Run {
    let ruleset = Ruleset::read_dir(&Path::new(FIXTURES).join("ruleset")).unwrap();
    let place = Layers::load(&mut document).unwrap();
    Run::new(place, Arc::new(ruleset), Seed(1)).unwrap()
}

/// A run in a city with nothing in it.
pub(crate) fn empty_run() -> Run {
    run(ParsedDocument::from_files([], &LAYERS).unwrap())
}

/// A run in the small town, with nobody in it.
pub(crate) fn town_run() -> Run {
    run(ParsedDocument::read_dir(&Path::new(FIXTURES).join("city"), &LAYERS).unwrap())
}

/// Adds a rural unit with `land` that does its monthly work on the days with the remainder `turn`
/// from 28, and gives it the first account. The units before it, which make it the one with that
/// turn, have nothing.
pub(crate) fn add_unit_of_turn(run: &mut Run, turn: u64, land: Vec<LandRow>) -> Handle<RuralUnit> {
    let feature = features_in_order(&run.place.region.rural_units)[0];
    let before = (0..(turn + 27) % 28).map(|_| run.rural.add(feature, Vec::new()));
    let before: Vec<_> = before.collect();
    let unit = run.rural.add(feature, land);
    let id = *run.rural.units().id(unit).unwrap();
    assert_eq!(id.get() % 28, turn);
    for unit in std::iter::once(unit).chain(before) {
        let id = *run.rural.units().id(unit).unwrap();
        run.accounts.open(Owner::RuralUnit(id)).unwrap();
    }
    unit
}

/// A run in the small town with a few rows in every table of a snapshot, which it can be saved to.
pub(crate) fn full_run() -> Run {
    let mut run = town_run();
    run.latitude = Latitude::from_tenths(489);
    add_outside_routes(&mut run);
    add_households(&mut run);
    add_work(&mut run);
    add_land(&mut run);
    add_accounts(&mut run);
    add_debts(&mut run);
    run.travel.set_groupings(Groupings {
        foot: Some(Grouping::Cells(8)),
        cart: Some(Grouping::Nodes),
        water: Some(Grouping::Undivided(200)),
    });
    add_facility_uses(&mut run);
    run
}

/// Gives each household the well of the town for its water.
fn add_facility_uses(run: &mut Run) {
    let households = run.population.households().index().iter();
    let households = households.map(|(&id, household)| (id, household));
    for (household, metres) in households.zip([35, 120]) {
        let uses = FacilityUse {
            facility: 0,
            metres,
        };
        run.facility_uses.set(household, 0, Some(uses));
    }
}

/// Adds ways from both outside markets of the ruleset.
fn add_outside_routes(run: &mut Run) {
    let gateways = &run.place.region.gateways;
    let features = features_in_order(gateways);
    for (gateway, market, [inward, outward], metres) in
        [(0, 1, [0, 0], 90_000), (1, 0, [2, 1], 120_000)]
    {
        let route = OutsideRoute {
            gateway: features[gateway],
            market,
            inward,
            outward,
            metres: NonZeroU32::new(metres).unwrap(),
        };
        assert!(run.outside_routes.add(gateways, route));
    }
}

/// Adds a household of three with a home, a chapter without one, an empty dwelling, and events to
/// come for the first household and its head.
fn add_households(run: &mut Run) {
    let population = &mut run.population;
    let family = population.add_household(Standing::Ordinary {
        class: 0,
        grade: Some(1),
    });
    let chapter = population.add_household(Standing::Institution { kind: 2 });
    let person = |born, sex, relation| PersonRow {
        born,
        sex,
        relation,
        statuses: [0; 6],
        occupation: None,
        kept_by: None,
    };
    let servant = PersonRow {
        statuses: [2, 0, 1, 0, 0, 0],
        occupation: Position::new(22),
        kept_by: Position::new(10),
        ..person(-5000, Sex::Female, Relation::Dependant)
    };
    let head = person(-20_000, Sex::Male, Relation::Head);
    let head = population.add_person(family, head).unwrap();
    let spouse = person(-12_000, Sex::Female, Relation::Spouse);
    population.add_person(family, spouse).unwrap();
    population.add_person(family, servant).unwrap();
    let canon = person(-9000, Sex::Male, Relation::Head);
    population.add_person(chapter, canon).unwrap();
    let features = features_in_order(&run.place.dwellings);
    let home = population.add_dwelling(features[0]);
    population.set_home(family, Some(home)).unwrap();
    population.add_dwelling(features[2]);
    let family = *population.households().id(family).unwrap();
    run.events.file(9, DIVISION, family);
    run.events.file(9, DEATH, head);
    run.events.file(40, DEATH, head);
}

/// Adds two actors, the first with two funds, and two establishments, one of which the first
/// household runs, with jobs at both and a batch in hand at the other, and a market where ale was
/// sought.
fn add_work(run: &mut Run) {
    let actors = features_in_order(&run.place.actors.actors);
    run.actors.add(actors[3], 5, 0..2);
    run.actors.add(actors[0], 0, []);
    let households = run.population.households();
    let family = households.index().iter().next().unwrap().1;
    let structure = features_in_order(&run.place.physical.structures)[0];
    let parcel = features_in_order(&run.place.physical.cadastre.parcels)[2];
    let bakery = run.establishments.add(EstablishmentRow {
        feature: Some(features_in_order(&run.place.establishments)[0]),
        kind: 0,
        premises: Premises::Structure(structure),
        operator: Some(Holder::Household(family)),
    });
    let bathhouse = run.establishments.add(EstablishmentRow {
        feature: None,
        kind: 1,
        premises: Premises::Parcel(parcel),
        operator: None,
    });
    let members = run.population.members(family);
    let people: Vec<_> = members.map(|(id, _)| id).collect();
    let jobs = [
        (bakery, people[0], None, 600),
        (bathhouse, people[2], Position::new(5), 0),
    ];
    for (establishment, person, term, minutes) in jobs {
        let household = run.population.household_of(person).unwrap();
        let job = JobRow {
            person,
            post: 0,
            term,
            minutes,
            called: 0,
            household,
        };
        run.jobs.add(establishment, job);
    }
    let structure = features_in_order(&run.place.physical.structures)[1];
    let market = run.markets.add(MarketRow { structure, form: 1 });
    let market = *run.markets.markets().id(market).unwrap();
    let sought = Sought {
        week: Quantity(3),
        before: [40, 0, 20, 10].map(Quantity),
    };
    run.market_demand.set(market, Good(5), sought);
    // The bathhouse has heated a quarter of a bath.
    let bathhouse = run.establishments.establishments().id(bathhouse);
    run.batches.set(*bathhouse.unwrap(), 3, 250_000);
}

/// Adds a holding of each kind of object, and two rural units with land, households, people and
/// holdings of land.
fn add_land(run: &mut Run) {
    let population = &run.population;
    let household = population.households().index().iter().next().unwrap().1;
    let dwelling = population.dwellings().index().iter().next().unwrap().1;
    let actor = run.actors.actors().index().iter().next().unwrap().1;
    let parcel = features_in_order(&run.place.physical.cadastre.parcels)[0];
    let units = features_in_order(&run.place.region.rural_units);
    let feature = features_in_order(&run.place.holdings)[0];
    let whole = run.holdings.add(HoldingRow {
        feature: Some(feature),
        object: Object::RuralUnit(units[0]),
        tenure: 1,
        superior: None,
        holder: Some(Holder::Actor(actor)),
    });
    let lot = run.holdings.add(HoldingRow {
        feature: None,
        object: Object::Parcel(parcel),
        tenure: 5,
        superior: None,
        holder: None,
    });
    run.holdings.add(HoldingRow {
        feature: None,
        object: Object::Dwelling(dwelling),
        tenure: 8,
        superior: Some(lot),
        holder: Some(Holder::Household(household)),
    });

    let land = |kind, area| LandRow { kind, area };
    let village = run.rural.add(units[0], vec![land(0, 7000), land(2, 9000)]);
    let hamlet = run.rural.add(units[1], vec![land(3, 0)]);
    let class = |class, number| ClassRow { class, number };
    let households = vec![class(1, 3), class(5, 12)];
    run.rural.add_households(village, households);
    let count = AgeBands::read(&run.ruleset).starts().len();
    let mut bands = vec![BandRow { female: 0, male: 0 }; count];
    bands[0] = BandRow { female: 4, male: 5 };
    bands[2] = BandRow { female: 0, male: 6 };
    let serf = [1, 0, 0, 0, 0, 0];
    run.rural.add_people(village, serf, Some(0), bands.clone());
    run.rural.add_people(village, [0; 6], None, bands);
    let holding = |superior, holder| LandHoldingRow {
        kind: 0,
        tenure: 4,
        superior,
        holder,
        number: 2,
        area: 500,
    };
    let superior = Some(LandSuperior::Holding(whole));
    let holder = Some(LandHolder::One(Holder::Household(household)));
    let demesne = vec![holding(superior, holder), holding(None, None)];
    let demesne = run.rural.add_holdings(village, demesne)[0];
    let superior = Some(LandSuperior::Land(demesne));
    let tenants = holding(superior, Some(LandHolder::Class(5)));
    run.rural.add_holdings(hamlet, vec![tenants]);
    run.herds = Herds::read(&run.ruleset, &run.rural, &run.holdings);
    run.herds.set_first_minutes(20);
    run.tillage = Tillage::read(&run.rural, &run.holdings);
}

/// Opens an account for everyone who has one, with money and goods in the first and a payment to
/// the last, in the current period.
fn add_accounts(run: &mut Run) {
    let owners: Vec<_> = owners(
        &run.population,
        &run.actors,
        &run.rural,
        &run.establishments,
    )
    .collect();
    let accounts = owners.iter().map(|&owner| {
        let opened = run.accounts.open(owner);
        Account::Holder(opened.unwrap())
    });
    let accounts: Vec<_> = accounts.collect();
    let (first, last) = (accounts[0], accounts[accounts.len() - 1]);
    let grain = |quantity| Amount::Goods(Good(0), Quantity(quantity));
    let coin = |money| Amount::Money(Money(money));
    for (from, to, amount, category) in [
        (Account::Issue, first, coin(100), Category::Opening),
        (Account::Production, first, grain(50), Category::Opening),
        (first, last, coin(30), Category::Sale),
        (
            first,
            Account::Consumption,
            grain(10),
            Category::Consumption,
        ),
    ] {
        let given = run.accounts.transfer(from, to, amount, category);
        given.unwrap();
    }
}

/// Adds a wage and a levy in grain, both owed to the first holder of an account by the last, and what
/// the outside world owes that holder for goods.
fn add_debts(run: &mut Run) {
    let holders = run.accounts.holders().index();
    let mut holders = holders.iter().map(|(&owner, _)| Party::Holder(owner));
    let first = holders.next().unwrap();
    let last = holders.last().unwrap();
    let grain = Asset::Good(Good(0));
    let owed = [
        (last, Cause::Wage, 5, Asset::Money),
        (last, Cause::Levy, 1, grain),
        (Party::Outside, Cause::OutsideTrade, 1, Asset::Money),
    ];
    let debts = owed.map(|(debtor, cause, instance, asset)| {
        let key = DebtKey {
            debtor,
            creditor: first,
            cause,
            instance,
            asset,
            due: 6,
        };
        Debt { key, amount: 40 }
    });
    run.debts.enter(debts);
}

/// Changes the declarations of a ruleset one by one.
pub(crate) fn change<T: Declared + Clone>(declared: &mut Declarations<T>, change: impl Fn(&mut T)) {
    let mut changed: Vec<T> = declared.iter().cloned().collect();
    changed.iter_mut().for_each(change);
    *declared = Declarations::new(changed).unwrap();
}
