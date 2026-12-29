//! Tests of the step, with systems that exist only here.

use std::collections::BTreeMap;

use tenure_core::fixed::{Money, Quantity};
use tenure_core::layers::actors::Sex;
use tenure_core::layers::establishments::Premises;
use tenure_core::random::{Purpose, Seed, random};

use super::*;
use crate::accounts::{Account, AccountKind, Amount, Asset, Category, Good, Owner, Sale, owners};
use crate::debts::{Cause, Debt, DebtKey, Party};
use crate::establishments::EstablishmentRow;
use crate::events::{EventKind, EventNumber};
use crate::fixtures::{empty_run, town_run};
use crate::holdings::{HoldingRow, Object};
use crate::id::IdAllocator;
use crate::jobs::JobRow;
use crate::population::{Person, PersonId, PersonRow, Relation, Standing};
use crate::rural::LandRow;
use crate::travel::FacilityUse;

const DEATH: EventKind<Person> = EventKind::new(EventNumber::TestDeath);

/// What an observer is told: each system as it begins, and again as it ends with its rows.
#[derive(Default)]
struct Log(Vec<(System, Option<u64>)>);

impl Observer for Log {
    fn begin(&mut self, system: System) {
        self.0.push((system, None));
    }

    fn end(&mut self, system: System, rows: u64) {
        self.0.push((system, Some(rows)));
    }
}

/// Adds a household of one person, and opens its account.
fn add_person(run: &mut Run, born: i32) -> PersonId {
    let household = run.population.add_household(Standing::Ordinary {
        class: 0,
        grade: None,
    });
    let id = *run.population.households().id(household).unwrap();
    run.accounts.open(Owner::Household(id)).unwrap();
    let person = PersonRow {
        born,
        sex: Sex::Female,
        relation: Relation::Head,
        statuses: [0; 6],
        occupation: None,
        kept_by: None,
    };
    run.population.add_person(household, person).unwrap()
}

/// Ends the household of its only person, and closes its account.
fn end_household(run: &mut Run, person: PersonId) {
    let household = run.population.address(person).unwrap().household;
    run.population.remove_person(person).unwrap();
    let id = run.population.remove_household(household).unwrap();
    let account = run.accounts.holders().handle(&Owner::Household(id));
    run.accounts.close(account.unwrap()).unwrap();
}

/// Checks the accounts against the households, funds, rural units and establishments that are in the
/// run.
fn check_accounts(run: &Run) {
    let owners = owners(
        &run.population,
        &run.actors,
        &run.rural,
        &run.establishments,
    );
    assert_eq!(run.accounts.check(owners), Ok(()));
}

/// Runs a day with the given systems, and checks the accounts after it.
fn run_day(run: &mut Run, passes: &[(System, Pass)], observer: &mut impl Observer) {
    run.step_through(passes, observer, &mut (), &mut ());
    check_accounts(run);
}

/// The columns in which the digests of two runs differ.
fn differing(a: &Run, b: &Run) -> Vec<&'static str> {
    let columns = |run: &Run| run.digest().columns().collect::<BTreeMap<_, _>>();
    let (a, b) = (columns(a), columns(b));
    let mut names: Vec<_> = a.keys().chain(b.keys()).copied().collect();
    names.sort_unstable();
    names.dedup();
    names.retain(|name| a.get(name) != b.get(name));
    names
}

/// A birth a day, to a household of its own.
fn births(run: &mut Run, day: u32, rows: &mut Rows) {
    add_person(run, day.try_into().unwrap());
    rows.add(1);
}

fn weekly(run: &mut Run, day: u32, rows: &mut Rows) {
    assert_eq!(run.households_due(Span::Week, day, rows).len(), 2);
}

/// Each person whose death is due is followed in their household by an heir, who is given the next
/// identifier and a day of death that depends on it. The order in which deaths are taken therefore
/// changes who is given which identifier.
fn deaths(run: &mut Run, day: u32, rows: &mut Rows) {
    for person in run.events.take(DEATH, rows) {
        let Some(address) = run.population.address(person) else {
            continue;
        };
        let row = run.population.remove_person(person).unwrap();
        let heir = run.population.add_person(address.household, row).unwrap();
        let days = u32::try_from(heir.get() % 5).unwrap();
        run.events.file(day + 1 + days, DEATH, heir);
    }
}

#[test]
fn systems_run_in_order_and_are_observed_with_their_rows() {
    let mut run = empty_run();
    let people: Vec<PersonId> = (0..14).map(|born| add_person(&mut run, -born)).collect();
    run.events.file(0, DEATH, people[4]);
    run.events.file(0, DEATH, people[9]);
    // The event of a person who is gone is taken and does nothing.
    run.population.remove_person(people[9]).unwrap();
    let mut log = Log::default();
    let passes: [(System, Pass); 3] = [
        (System::Calendar, births),
        (System::Weekly, weekly),
        (System::Health, deaths),
    ];
    run_day(&mut run, &passes, &mut log);
    assert_eq!(
        log.0,
        [
            (System::Commands, None),
            (System::Commands, Some(0)),
            // The first day makes the travel tables, of a city with no streets, and gives out the
            // facilities to the households.
            (System::Travel, None),
            (System::Travel, Some(14)),
            (System::Calendar, None),
            (System::Calendar, Some(1)),
            (System::Weekly, None),
            (System::Weekly, Some(15)),
            (System::Health, None),
            (System::Health, Some(2)),
        ]
    );
    assert_eq!(run.population.address(people[4]), None);
    assert_eq!(run.population.person_count(), 14);
}

#[test]
fn the_first_step_runs_day_0() {
    let mut run = empty_run();
    assert_eq!(run.events.next_day(), 0);
    for _ in 0..3 {
        run_day(&mut run, &[(System::Monthly, births)], &mut ());
    }
    assert_eq!(run.events.next_day(), 3);
    let born: Vec<i32> = run
        .population
        .households()
        .table()
        .iter()
        .flat_map(|household| run.population.members(household))
        .map(|(_, person)| person.born)
        .collect();
    assert_eq!(born, [0, 1, 2]);
}

#[test]
fn the_order_in_which_events_are_filed_changes_nothing() {
    let start = |shuffled: bool| {
        let mut run = empty_run();
        let people: Vec<PersonId> = (0..60).map(|born| add_person(&mut run, -born)).collect();
        // Everyone has two deaths filed, and the later one finds them gone.
        let mut events: Vec<(u32, PersonId)> = (0..)
            .zip(&people)
            .flat_map(|(count, &person)| [(count % 7, person), (7 + count % 11, person)])
            .collect();
        if shuffled {
            events.sort_by_key(|&(day, person)| random(Seed(1), person.get(), day, Purpose(0), 0));
        }
        for (day, person) in events {
            run.events.file(day, DEATH, person);
        }
        run
    };
    let (mut run, mut shuffled) = (start(false), start(true));
    for day in 0..40 {
        assert_eq!(run.digest(), shuffled.digest(), "before day {day}");
        run_day(&mut run, &[(System::Health, deaths)], &mut ());
        run_day(&mut shuffled, &[(System::Health, deaths)], &mut ());
    }
    assert_eq!(run.digest(), shuffled.digest());
}

#[test]
fn the_digest_covers_the_day_and_the_events_to_come() {
    let start = |death: u32| {
        let mut run = empty_run();
        let person = add_person(&mut run, 0);
        run.events.file(death, DEATH, person);
        run
    };
    let run = start(5);
    assert_eq!(differing(&run, &start(5)), Vec::<&str>::new());
    assert_eq!(differing(&run, &start(6)), ["events.day"]);
    let mut stepped = start(5);
    stepped.step(&mut (), &mut ());
    let made = ["run.day", "travel-networks.grouping", "travel.current"];
    assert_eq!(differing(&run, &stepped), made);
    assert_eq!(empty_run().digest().total(), 0);
}

/// Adds the first actor of the city document to a run, with one fund, whose account it opens.
fn add_fund(run: &mut Run) -> Account {
    let (_, feature) = run.place.actors.actors.index().iter().next().unwrap();
    let actor = run.actors.add(feature, 0, [0]);
    let fund = run.actors.funds_of(actor).next().unwrap();
    let id = *run.actors.funds().id(fund).unwrap();
    Account::Holder(run.accounts.open(Owner::Fund(id)).unwrap())
}

#[test]
fn the_digest_covers_every_table_of_the_run_and_what_every_account_holds() {
    let start = || {
        let mut run = town_run();
        let fund = add_fund(&mut run);
        (run, fund)
    };
    let (mut run, fund) = start();
    assert_eq!(differing(&run, &start().0), Vec::<&str>::new());
    assert_eq!(
        differing(&run, &town_run()),
        [
            "accounts.owner",
            "actors.feature",
            "actors.id",
            "actors.identifiers-given",
            "actors.kind",
            "funds.actor",
            "funds.id",
            "funds.identifiers-given",
            "funds.position",
        ]
    );
    let money = Amount::Money(Money(5));
    run.accounts
        .transfer(Account::Issue, fund, money, Category::Opening)
        .unwrap();
    assert_eq!(
        differing(&run, &start().0),
        [
            "accounts.fixed",
            "accounts.money",
            "accounts.paid",
            "accounts.received",
        ]
    );

    let (mut run, _) = start();
    let (&owner, _) = run.accounts.holders().index().iter().next().unwrap();
    let key = DebtKey {
        debtor: Party::Outside,
        creditor: Party::Holder(owner),
        cause: Cause::Levy,
        instance: 0,
        asset: Asset::Money,
        due: 0,
    };
    run.debts.enter([Debt { key, amount: 5 }]);
    assert_eq!(differing(&run, &start().0), ["debts.amount"]);

    let (mut run, _) = start();
    let parcels = &run.place.physical.cadastre.parcels;
    let (_, parcel) = parcels.index().iter().next().unwrap();
    run.holdings.add(HoldingRow {
        feature: None,
        object: Object::Parcel(parcel),
        tenure: 0,
        superior: None,
        holder: None,
    });
    assert_eq!(
        differing(&run, &start().0),
        [
            "holdings.id",
            "holdings.identifiers-given",
            "holdings.parcel",
            "holdings.tenure",
        ]
    );

    let with_establishment = || {
        let (mut run, _) = start();
        let establishment = run.establishments.add(EstablishmentRow {
            feature: None,
            kind: 0,
            premises: Premises::Parcel(parcel),
            operator: None,
        });
        (run, establishment)
    };
    let (mut run, establishment) = with_establishment();
    assert_eq!(
        differing(&run, &start().0),
        [
            "establishments.id",
            "establishments.identifiers-given",
            "establishments.kind",
            "establishments.parcel",
        ]
    );
    let person = IdAllocator::default().next_id();
    let (post, term) = (0, None);
    run.jobs.add(
        establishment,
        JobRow {
            person,
            post,
            term,
            minutes: 0,
            called: 0,
            household: IdAllocator::default().next_id(),
        },
    );
    assert_eq!(
        differing(&run, &with_establishment().0),
        ["jobs.establishment", "jobs.post"]
    );

    let (mut run, _) = start();
    let units = &run.place.region.rural_units;
    let (_, unit) = units.index().iter().next().unwrap();
    run.rural.add(unit, vec![LandRow { kind: 0, area: 1 }]);
    assert_eq!(
        differing(&run, &start().0),
        [
            "rural-units.feature",
            "rural-units.id",
            "rural-units.identifiers-given",
            "rural-units.land",
        ]
    );

    let with_household = || {
        let (mut run, _) = start();
        let standing = Standing::Institution { kind: 0 };
        let household = run.population.add_household(standing);
        let id = *run.population.households().id(household).unwrap();
        (run, (id, household))
    };
    let (mut run, household) = with_household();
    let (facility, metres) = (0, 35);
    let uses = FacilityUse { facility, metres };
    run.facility_uses.set(household, 0, Some(uses));
    assert_eq!(
        differing(&run, &with_household().0),
        ["facility-uses.metres", "facility-uses.water"]
    );
}

/// Each holder of an account buys a little of a good from another drawn at random, every third day
/// for nothing. One that has too little money, or whose seller has too little of the good, is
/// refused.
fn trade(run: &mut Run, day: u32, rows: &mut Rows) {
    let index = run.accounts.holders().index();
    let holders: Vec<_> = index.iter().map(|(_, holder)| holder).collect();
    rows.add(holders.len());
    for (key, &buyer) in (0..).zip(&holders) {
        let drawn = random(Seed(1), key, day, Purpose(0), 0) % holders.len() as u64;
        let seller = Account::Holder(holders[drawn as usize]);
        let sale = Sale {
            from: seller,
            payee: seller,
            buyer: Account::Holder(buyer),
            good: Good(0),
            quantity: Quantity(3),
            money: Money(i64::from(day % 3)),
        };
        let _ = run.accounts.sell(&sale, Category::Sale);
    }
}

#[test]
fn the_accounts_balance_after_every_day_as_owners_come_and_trade() {
    let mut run = town_run();
    let fund = add_fund(&mut run);
    let grain = Amount::Goods(Good(0), Quantity(100));
    let coins = Amount::Money(Money(100));
    for (from, amount) in [(Account::Production, grain), (Account::Issue, coins)] {
        let given = run.accounts.transfer(from, fund, amount, Category::Opening);
        given.unwrap();
    }
    check_accounts(&run);
    let passes: [(System, Pass); 2] = [(System::Calendar, births), (System::Buying, trade)];
    for _ in 0..30 {
        run_day(&mut run, &passes, &mut ());
    }
    // The fund, and a household born on each day.
    let holders = run.accounts.holders();
    assert_eq!(holders.len(), 31);
    let mut with_grain = holders.table().iter().filter(|&holder| {
        let account = Account::Holder(holder);
        account != fund && run.accounts.stock(account, Good(0)) > Some(Quantity::ZERO)
    });
    assert!(with_grain.next().is_some());
    // Nothing has entered the run since it started.
    assert_eq!(run.accounts.money(Account::Issue), Some(Money(-100)));
    let made = run.accounts.stock(Account::Production, Good(0));
    assert_eq!(made, Some(Quantity(-100)));
}

/// Each holder of an account comes to owe a rent to another drawn at random, due on one of the next
/// three days.
fn owe(run: &mut Run, day: u32, rows: &mut Rows) {
    let index = run.accounts.holders().index();
    let holders: Vec<_> = index
        .iter()
        .map(|(&owner, _)| Party::Holder(owner))
        .collect();
    rows.add(holders.len());
    let debts = (0..).zip(&holders).map(|(key, &debtor)| {
        let drawn = random(Seed(1), key, day, Purpose(1), 0) % holders.len() as u64;
        let creditor = holders[drawn as usize];
        let key = DebtKey {
            debtor,
            creditor,
            cause: Cause::Rent,
            instance: 0,
            asset: Asset::Money,
            due: day + (key % 3) as u32,
        };
        Debt { key, amount: 2 }
    });
    let debts = debts.filter(|debt| debt.key.debtor != debt.key.creditor);
    run.debts.enter(debts);
}

/// A run in which people are born, die on days that are known beforehand, trade and owe one another,
/// is saved on day 30. The rows of the loaded run are in other slots, since households had ended
/// before.
#[test]
fn a_run_saved_on_day_30_has_the_same_day_60() {
    let mut run = town_run();
    let fund = add_fund(&mut run);
    let people: Vec<_> = (0..40).map(|born| add_person(&mut run, -born)).collect();
    let (gone, living) = people.split_at(20);
    for &person in gone {
        end_household(&mut run, person);
    }
    for (count, &person) in (0..).zip(living) {
        run.events.file(count % 7, DEATH, person);
        run.events.file(40 + count % 11, DEATH, person);
    }
    let grain = Amount::Goods(Good(0), Quantity(100));
    let coins = Amount::Money(Money(100));
    for (from, amount) in [(Account::Production, grain), (Account::Issue, coins)] {
        let given = run.accounts.transfer(from, fund, amount, Category::Opening);
        given.unwrap();
    }
    let passes: [(System, Pass); 5] = [
        (System::Calendar, births),
        (System::Production, owe),
        (System::Buying, trade),
        (System::Health, deaths),
        (System::Payments, debts::pay),
    ];
    for _ in 0..30 {
        run_day(&mut run, &passes, &mut ());
    }
    // Some have paid, and others are in arrears.
    let paid = run.accounts.totals();
    assert!(paid.paid(Category::Rent, AccountKind::Fund, Asset::Money) > 0);
    assert!(!run.debts.arrears(30).is_empty());
    let file = run.save(Vec::new(), "1").unwrap();
    let mut loaded = Run::load(&file[..], u64::MAX).unwrap();
    assert_eq!(loaded.digest(), run.digest());
    let slots = |run: &Run| {
        let households = run.population.households().index().iter();
        households.map(|(_, row)| row.slot()).collect::<Vec<_>>()
    };
    assert_ne!(slots(&loaded), slots(&run));
    for day in 30..60 {
        run_day(&mut run, &passes, &mut ());
        run_day(&mut loaded, &passes, &mut ());
        assert_eq!(loaded.digest(), run.digest(), "after day {day}");
    }
    let file = run.save(Vec::new(), "1").unwrap();
    assert!(loaded.save(Vec::new(), "1").unwrap() == file);
}

#[test]
fn a_household_does_the_work_of_a_span_once_in_any_span_and_evenly() {
    let mut run = empty_run();
    let first: Vec<_> = (0..100).map(|born| add_person(&mut run, -born)).collect();
    for born in 0..900 {
        add_person(&mut run, -born);
    }
    // Free the first slots and use some of them again, so that slots are out of order.
    for person in first {
        end_household(&mut run, person);
    }
    for born in 0..10 {
        add_person(&mut run, -born);
    }
    let count = run.population.households().len();
    assert_eq!(count, 910);
    check_accounts(&run);
    for span in [Span::Week, Span::Month] {
        let days = span.days() as usize;
        let mut last_done = BTreeMap::new();
        for day in 0..3 * span.days() {
            let mut rows = Rows::default();
            let due = run.households_due(span, day, &mut rows);
            assert_eq!(rows.0, 910);
            assert!(due.is_sorted_by(|a, b| a.0 < b.0));
            assert!((count / days..=count.div_ceil(days)).contains(&due.len()));
            for (id, household) in due {
                assert_eq!(run.population.households().id(household), Some(&id));
                assert!(Span::Week.is_due(id, day));
                match last_done.insert(id, day) {
                    Some(last) => assert_eq!(day - last, span.days()),
                    None => assert!(day < span.days()),
                }
            }
            for (&id, _) in run.population.households().index().iter() {
                let last = last_done.get(&id).copied().unwrap_or(0);
                assert_eq!(span.latest_day(id, day), last);
            }
        }
        assert_eq!(last_done.len(), count);
    }
}

#[test]
#[should_panic(expected = "events of kind 1")]
fn an_event_that_no_system_takes_is_a_fault() {
    let mut run = empty_run();
    let person = add_person(&mut run, 0);
    run.events.file(0, DEATH, person);
    run.step(&mut (), &mut ());
}

#[test]
#[should_panic(expected = "in the order of `System`")]
fn systems_out_of_order_are_a_fault() {
    let passes: [(System, Pass); 2] = [(System::Health, deaths), (System::Weekly, weekly)];
    empty_run().step_through(&passes, &mut (), &mut (), &mut ());
}
