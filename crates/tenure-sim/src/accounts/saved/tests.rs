//! Tests of the accounts in snapshots.

use tenure_core::layers::establishments::Premises;

use super::*;
use crate::accounts::{Account, Amount, Sale};
use crate::digest::Digest;
use crate::establishments::EstablishmentRow;
use crate::fixtures::town_run;
use crate::population::Standing;
use crate::snapshot::features_in_order;
use crate::snapshot::tests::file_of;
use crate::step::Run;

/// The numbers of the first identifiers of each kind, less one.
const HOUSEHOLD: u64 = 1 << 48;
const DWELLING: u64 = 3 << 48;
const FUND: u64 = 5 << 48;
const RURAL_UNIT: u64 = 7 << 48;
const ESTABLISHMENT: u64 = 9 << 48;

/// The rows of the four tables, right or wrong, as the specification has them.
struct Tables {
    /// The owner and the money.
    accounts: Vec<(u64, i64)>,
    /// The owner, the good and the quantity.
    stocks: Vec<(u64, u16, i64)>,
    /// The account, the asset and the balance.
    fixed: Vec<(u16, u16, i64)>,
    /// The category, the kind of account, the asset, and what was paid and received.
    totals: Vec<(u16, u16, u16, i64, i64)>,
}

/// What [`some_accounts`] is saved as.
fn tables() -> Tables {
    Tables {
        accounts: vec![
            (HOUSEHOLD + 1, 70),
            (HOUSEHOLD + 2, 0),
            (FUND + 1, 30),
            (RURAL_UNIT + 1, 0),
            (ESTABLISHMENT + 1, 0),
        ],
        stocks: vec![
            (HOUSEHOLD + 1, 1, 40),
            (HOUSEHOLD + 1, 3, 5),
            (HOUSEHOLD + 1, 21, 6),
            (RURAL_UNIT + 1, 1, 8),
            (ESTABLISHMENT + 1, 3, 2),
        ],
        fixed: vec![
            (0, 0, -100),
            (1, 1, -58),
            (1, 3, -7),
            (1, 21, -6),
            (2, 1, 10),
        ],
        totals: vec![
            (2, 2, 1, 0, 10),
            (2, 5, 1, 10, 0),
            (5, 5, 0, 30, 0),
            (5, 5, 3, 0, 5),
            (5, 6, 0, 0, 30),
            (5, 7, 3, 5, 0),
        ],
    }
}

fn write(tables: &Tables, writer: &mut Writer<Vec<u8>>) {
    let rows = &tables.accounts;
    let mut section = writer.section("accounts", 2).unwrap();
    section.table(row_count(rows.len()), 2).unwrap();
    let owners = rows.iter().map(|row| row.0);
    section.column("accounts.owner", owners).unwrap();
    let money = rows.iter().map(|row| row.1);
    section.column("accounts.money", money).unwrap();
    section.finish().unwrap();

    let rows = &tables.stocks;
    let mut section = writer.section("stocks", 1).unwrap();
    section.table(row_count(rows.len()), 3).unwrap();
    let owners = rows.iter().map(|row| row.0);
    section.column("owner", owners).unwrap();
    let goods = rows.iter().map(|row| row.1);
    section.column("good", goods).unwrap();
    let quantities = rows.iter().map(|row| row.2);
    section.column("quantity", quantities).unwrap();
    section.finish().unwrap();

    let rows = &tables.fixed;
    let mut section = writer.section("fixed-accounts", 1).unwrap();
    section.table(row_count(rows.len()), 3).unwrap();
    let accounts = rows.iter().map(|row| row.0);
    section.column("account", accounts).unwrap();
    let assets = rows.iter().map(|row| row.1);
    section.column("asset", assets).unwrap();
    let balances = rows.iter().map(|row| row.2);
    section.column("balance", balances).unwrap();
    section.finish().unwrap();

    let rows = &tables.totals;
    let mut section = writer.section("totals", 1).unwrap();
    section.table(row_count(rows.len()), 5).unwrap();
    let categories = rows.iter().map(|row| row.0);
    section.column("category", categories).unwrap();
    let accounts = rows.iter().map(|row| row.1);
    section.column("account", accounts).unwrap();
    let assets = rows.iter().map(|row| row.2);
    section.column("asset", assets).unwrap();
    let paid = rows.iter().map(|row| row.3);
    section.column("paid", paid).unwrap();
    let received = rows.iter().map(|row| row.4);
    section.column("received", received).unwrap();
    section.finish().unwrap();
}

/// The small town of the fixtures with two households, a fund and an establishment. The opening
/// balances are in a period that has ended, and a meal and a sale in the current one.
fn some_accounts() -> Run {
    let mut run = town_run();
    let actor = features_in_order(&run.place.actors.actors)[0];
    run.actors.add(actor, 0, [0]);
    let structure = features_in_order(&run.place.physical.structures)[0];
    run.establishments.add(EstablishmentRow {
        feature: None,
        kind: 0,
        premises: Premises::Structure(structure),
        operator: None,
    });
    let unit = features_in_order(&run.place.region.rural_units)[0];
    run.rural.add(unit, Vec::new());
    for _ in 0..2 {
        let standing = Standing::Ordinary {
            class: 0,
            grade: None,
        };
        run.population.add_household(standing);
    }
    let owners: Vec<_> = owners(
        &run.population,
        &run.actors,
        &run.rural,
        &run.establishments,
    )
    .collect();
    // They are opened in another order than that of the table.
    for &owner in owners.iter().rev() {
        run.accounts.open(owner).unwrap();
    }
    let holders = run.accounts.holders();
    let holder = |at: usize| Account::Holder(holders.handle(&owners[at]).unwrap());
    let (household, fund, establishment) = (holder(0), holder(2), holder(4));
    let unit = holder(3);
    let goods = |good, quantity| Amount::Goods(Good(good), Quantity(quantity));
    for (from, to, amount) in [
        (Account::Issue, household, Amount::Money(Money(100))),
        (Account::Production, household, goods(20, 6)),
        (Account::Production, household, goods(0, 50)),
        (Account::Production, unit, goods(0, 8)),
        (Account::Production, establishment, goods(2, 7)),
    ] {
        let given = run.accounts.transfer(from, to, amount, Category::Opening);
        given.unwrap();
    }
    run.accounts.close_period();
    let (to, category) = (Account::Consumption, Category::Consumption);
    let eaten = run.accounts.transfer(household, to, goods(0, 10), category);
    eaten.unwrap();
    let sale = Sale {
        from: establishment,
        payee: fund,
        buyer: household,
        good: Good(2),
        quantity: Quantity(5),
        money: Money(30),
    };
    run.accounts.sell(&sale, Category::Sale).unwrap();
    run
}

/// Saves `accounts` as those of `run`.
fn save(accounts: &Accounts, run: &Run, writer: &mut Writer<Vec<u8>>) -> io::Result<()> {
    accounts.save(
        &run.population,
        &run.actors,
        &run.rural,
        &run.establishments,
        writer,
    )
}

/// Loads accounts from a file of their tables, for what `run` has besides them.
fn load(file: &[u8], run: &Run) -> Result<Accounts, SnapshotError> {
    let mut reader = Reader::open(file, u64::MAX)?;
    let accounts = Accounts::load(
        &mut reader,
        &run.ruleset,
        &run.population,
        &run.actors,
        &run.rural,
        &run.establishments,
    )?;
    reader.end()?;
    Ok(accounts)
}

#[test]
fn accounts_have_the_rows_that_are_specified_and_come_back() {
    let run = some_accounts();
    let digest = |accounts: &Accounts| {
        let mut digest = Digest::default();
        accounts.add_to_digest(&mut digest);
        digest
    };
    let file = file_of(|writer| save(&run.accounts, &run, writer).unwrap());
    assert_eq!(file, file_of(|writer| write(&tables(), writer)));

    let loaded = load(&file, &run).unwrap();
    assert_eq!(digest(&loaded), digest(&run.accounts));
    assert_eq!(loaded.totals(), run.accounts.totals());
    let again = file_of(|writer| save(&loaded, &run, writer).unwrap());
    assert_eq!(again, file);
}

/// One change to the rows.
type Change = fn(&mut Tables);

/// Reads the tables with one change each, and checks where the error is and what it says.
#[test]
fn accounts_that_break_a_rule_are_refused() {
    let cases: [(Change, &str); 31] = [
        (
            |tables| tables.accounts[0].0 = 0,
            "`accounts`, column `accounts.owner`, row 0: the value is missing",
        ),
        (
            |tables| tables.accounts[1].0 = HOUSEHOLD + 1,
            "`accounts`, column `accounts.owner`, row 1: the row is not after the row before",
        ),
        (
            |tables| tables.accounts[1].0 = HOUSEHOLD + 3,
            "`accounts`, column `accounts.owner`, row 1: 0x1000000000003 is not a given \
             Household identifier",
        ),
        (
            |tables| tables.accounts[1].0 = DWELLING + 1,
            "`accounts`, column `accounts.owner`, row 1: 0x3000000000001 is not the identifier \
             of a household, a fund, a rural unit or an establishment",
        ),
        (
            |tables| tables.accounts[2].0 = FUND + 2,
            "`accounts`, column `accounts.owner`, row 2: 0x5000000000002 is not a given Fund \
             identifier",
        ),
        (
            |tables| tables.accounts[3].0 = RURAL_UNIT + 2,
            "`accounts`, column `accounts.owner`, row 3: 0x7000000000002 is not a given RuralUnit \
             identifier",
        ),
        (
            |tables| tables.accounts[4].0 = ESTABLISHMENT + 2,
            "`accounts`, column `accounts.owner`, row 4: 0x9000000000002 is not a given \
             Establishment identifier",
        ),
        (
            |tables| tables.accounts[0].1 = -1,
            "`accounts`, column `accounts.money`, row 0: the balance is below zero",
        ),
        (
            |tables| {
                tables.accounts.remove(1);
            },
            "`accounts`: the owner 0x1000000000002 has no account",
        ),
        (
            |tables| {
                tables.accounts.remove(4);
            },
            "`stocks`, column `owner`, row 4: the owner has no account",
        ),
        (
            |tables| tables.stocks[1].1 = 1,
            "`stocks`, column `owner`, row 1: the row is not after the row before",
        ),
        (
            |tables| tables.stocks[0].1 = 0,
            "`stocks`, column `good`, row 0: the value is missing",
        ),
        (
            |tables| tables.stocks[2].1 = 22,
            "`stocks`, column `good`, row 2: there is no good 21",
        ),
        (
            |tables| tables.stocks[2].2 = 0,
            "`stocks`, column `quantity`, row 2: the quantity is not above zero",
        ),
        (
            |tables| tables.stocks[2].2 = -6,
            "`stocks`, column `quantity`, row 2: the quantity is not above zero",
        ),
        (
            |tables| tables.fixed.swap(1, 2),
            "`fixed-accounts`, column `account`, row 2: the row is not after the row before",
        ),
        (
            |tables| tables.fixed[4].0 = 5,
            "`fixed-accounts`, column `account`, row 4: there is no fixed account 5",
        ),
        (
            |tables| tables.fixed[3].1 = 22,
            "`fixed-accounts`, column `asset`, row 3: there is no asset 22",
        ),
        (
            |tables| tables.fixed[1].1 = 0,
            "`fixed-accounts`, column `asset`, row 1: the account holds goods and no money",
        ),
        (
            |tables| tables.fixed[4].2 = 0,
            "`fixed-accounts`, column `balance`, row 4: the balance is zero",
        ),
        (
            |tables| tables.fixed[4].2 = -10,
            "`fixed-accounts`, column `balance`, row 4: the balance is below zero",
        ),
        (
            |tables| tables.fixed[0].2 = -101,
            "`fixed-accounts`: the money in all the accounts together is -1, not 0",
        ),
        (
            |tables| tables.fixed[4].2 = 12,
            "`fixed-accounts`: the good 0 in all the accounts together is 2, not 0",
        ),
        (
            |tables| tables.totals[1].1 = 2,
            "`totals`, column `category`, row 1: the row is not after the row before",
        ),
        (
            |tables| tables.totals[5].0 = 6,
            "`totals`, column `category`, row 5: there is no category 6",
        ),
        (
            |tables| tables.totals[5].1 = 9,
            "`totals`, column `account`, row 5: there is no kind of account 9",
        ),
        (
            |tables| tables.totals[5].2 = 22,
            "`totals`, column `asset`, row 5: there is no asset 22",
        ),
        (
            |tables| tables.totals[0].3 = -1,
            "`totals`, column `paid`, row 0: the total is below zero",
        ),
        (
            |tables| tables.totals[1].4 = -1,
            "`totals`, column `received`, row 1: the total is below zero",
        ),
        (
            |tables| tables.totals[1].3 = 0,
            "`totals`, column `paid`, row 1: nothing was paid or received",
        ),
        (
            |tables| tables.stocks[0].2 = i64::MAX,
            "`fixed-accounts`: the good 0 in all the accounts together is 9223372036854775767, \
             not 0",
        ),
    ];
    let run = some_accounts();
    for (change, message) in cases {
        let mut tables = tables();
        change(&mut tables);
        let error = load(&file_of(|writer| write(&tables, writer)), &run);
        let error = error.err().expect(message).to_string();
        let expected = format!("section {message} (written by version 1 of the game)");
        assert_eq!(error, expected);
    }
}

#[test]
fn accounts_that_would_not_load_are_not_saved() {
    let run = some_accounts();
    // Nobody has an account in these.
    let accounts = Accounts::new(21);
    let mut writer = Writer::start(Vec::new(), "1").unwrap();
    let error = save(&accounts, &run, &mut writer).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    let message = "the owner 0x1000000000001 has no account";
    assert_eq!(error.to_string(), message);
}
