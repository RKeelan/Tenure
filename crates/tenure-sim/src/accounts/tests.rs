//! Tests of the accounts of money and goods.

use tenure_core::fixed::Price;
use tenure_core::random::{Purpose, Seed, Stream};

use super::*;
use crate::actors::Fund;
use crate::establishments::Establishment;
use crate::id::IdAllocator;
use crate::population::Standing;
use crate::rural::RuralUnit;

const WHEAT: Good = Good(0);
const SILVER: Good = Good(1);
const GOODS: usize = 3;

const LABOURERS: Standing = Standing::Ordinary {
    class: 3,
    grade: None,
};

/// The identifiers of `count` new households.
fn households(population: &mut Population, count: usize) -> Vec<Owner> {
    (0..count)
        .map(|_| {
            let household = population.add_household(LABOURERS);
            Owner::Household(*population.households().id(household).unwrap())
        })
        .collect()
}

/// Accounts for `count` households, each empty.
fn accounts(count: usize) -> (Accounts, Vec<Account>) {
    let mut accounts = Accounts::new(GOODS);
    let holders = households(&mut Population::default(), count)
        .into_iter()
        .map(|owner| Account::Holder(accounts.open(owner).unwrap()))
        .collect();
    (accounts, holders)
}

/// Gives an account money and wheat to start with.
fn endow(accounts: &mut Accounts, account: Account, money: i64, wheat: i64) {
    for (from, amount) in [
        (Account::Issue, coins(money)),
        (Account::Production, Amount::Goods(WHEAT, Quantity(wheat))),
    ] {
        accounts
            .transfer(from, account, amount, Category::Opening)
            .unwrap();
    }
}

fn coins(money: i64) -> Amount {
    Amount::Money(Money(money))
}

/// A sale of wheat, paid to the account that holds it.
fn sale(seller: Account, buyer: Account, quantity: i64, money: i64) -> Sale {
    Sale {
        from: seller,
        payee: seller,
        buyer,
        good: WHEAT,
        quantity: Quantity(quantity),
        money: Money(money),
    }
}

fn digest(accounts: &Accounts) -> Digest {
    let mut digest = Digest::default();
    accounts.add_to_digest(&mut digest);
    digest
}

#[test]
fn a_fault_says_what_is_wrong() {
    let owner = households(&mut Population::default(), 1)[0];
    let cases = [
        (
            Fault::Unbalanced {
                asset: Asset::Money,
                sum: -3,
            },
            "the money in all the accounts together is -3, not 0",
        ),
        (
            Fault::BelowZero(Account::Spoilage, Asset::Good(SILVER)),
            "the good 1 in an account is below zero",
        ),
        (
            Fault::HasMoney(Account::Spoilage),
            "an account that holds only goods has money",
        ),
        (
            Fault::BadStock(owner, WHEAT),
            "the owner 0x1000000000001 has two rows for the good 0, or an empty one",
        ),
        (
            Fault::OwnerGone(owner),
            "the owner 0x1000000000001 of an account is gone",
        ),
        (
            Fault::NoAccount(owner),
            "the owner 0x1000000000001 has no account",
        ),
    ];
    for (fault, message) in cases {
        assert_eq!(fault.to_string(), message);
    }
}

/// Checks the accounts, taking every owner of one to be in the run.
fn check(accounts: &Accounts) -> Result<(), Fault> {
    accounts.check(accounts.holders().index().iter().map(|(&owner, _)| owner))
}

/// The balance of each asset in an account.
fn balances(accounts: &Accounts, account: Account) -> [i64; GOODS + 1] {
    std::array::from_fn(|index| match Asset::at(index) {
        Asset::Money => accounts.money(account).unwrap().0,
        Asset::Good(good) => accounts.stock(account, good).unwrap().0,
    })
}

/// The numbers of the fixed accounts that each category uses, in the order of the categories.
const USES: [&[usize]; 10] = [&[0, 1], &[1], &[2], &[3], &[0], &[4], &[], &[4], &[4], &[4]];

/// The place in that order of the category for sales, which is the first of those that can be between
/// two holders, and of the one for wages.
const SALE: usize = 5;
const WAGE: usize = 6;

/// How many households are in the model. They come after the fixed accounts, and before the other
/// holders.
const HOUSEHOLDS: usize = 5;

/// An amount that moves in the model: from one account, to another, of an asset. Accounts are
/// numbered with the fixed ones first, and 0 is issue, 1 production and 4 the outside world.
type Move = (usize, usize, usize, i64);

/// Whether the model allows a transfer.
fn allowed(model: &[[i64; GOODS + 1]], category: usize, (from, to, asset, size): Move) -> bool {
    let in_category = match (from < FIXED, to < FIXED) {
        (true, true) => (category, from, to) == (0, 1, 0),
        (false, false) => category >= SALE && (category != WAGE || to < FIXED + HOUSEHOLDS),
        _ => USES[category].contains(&from.min(to)),
    };
    let goods_only = |account: usize| (1..=3).contains(&account);
    let can_hold = asset != 0 || !(goods_only(from) || goods_only(to));
    let bottomless = from == 4 || from == usize::from(asset != 0);
    let enough = bottomless || model[from][asset] >= size;
    from != to && size >= 0 && in_category && can_hold && enough
}

/// An account for a random transfer: a holder's, one that the category uses, or any at all.
fn pick(draws: &mut Stream, category: usize, accounts: usize) -> usize {
    match draws.below(4) {
        0 => draws.below(accounts as u64) as usize,
        1 if !USES[category].is_empty() => {
            USES[category][draws.below(USES[category].len() as u64) as usize]
        }
        _ => FIXED + draws.below((accounts - FIXED) as u64) as usize,
    }
}

/// Random transfers and sales, many of them refused, leave every balance as a plain list of
/// balances has it, every sum at nothing, and the totals equal to what moved. A refused one
/// changes nothing.
#[test]
fn random_transfers_conserve_and_agree_with_the_totals() {
    let mut draws = Stream::new(Seed(11), 0, 0, Purpose(0));
    let (mut accounts, mut holders) = accounts(HOUSEHOLDS);
    let first_fund = FIXED + holders.len();
    let mut funds = IdAllocator::<Fund>::default();
    for _ in 0..3 {
        let fund = accounts.open(Owner::Fund(funds.next_id())).unwrap();
        holders.push(Account::Holder(fund));
    }
    let first_unit = FIXED + holders.len();
    let mut units = IdAllocator::<RuralUnit>::default();
    for _ in 0..2 {
        let unit = accounts.open(Owner::RuralUnit(units.next_id())).unwrap();
        holders.push(Account::Holder(unit));
    }
    let first_establishment = FIXED + holders.len();
    let mut establishments = IdAllocator::<Establishment>::default();
    for _ in 0..2 {
        let owner = Owner::Establishment(establishments.next_id());
        holders.push(Account::Holder(accounts.open(owner).unwrap()));
    }
    let everyone: Vec<Account> = Account::FIXED.into_iter().chain(holders).collect();
    let mut model = vec![[0_i64; GOODS + 1]; everyone.len()];
    let mut opening = model.clone();
    // How many transfers and sales were refused, and how many were made.
    let mut outcomes = [[0; 2]; 2];
    for step in 0..9000 {
        if step == 4500 {
            accounts.close_period();
            opening.clone_from(&model);
        }
        let is_sale = draws.below(2) == 1;
        // Half the sales are in the category for them.
        let number = if is_sale && draws.below(2) == 1 {
            SALE
        } else {
            draws.below(USES.len() as u64) as usize
        };
        let category = Category::ALL[number];
        let from = pick(&mut draws, number, everyone.len());
        let to = pick(&mut draws, number, everyone.len());
        let size = draws.below(60) as i64 - 3;
        let before = digest(&accounts);
        let (expected, moves, result) = if is_sale {
            let good = draws.below(GOODS as u64) as usize;
            let money = draws.below(40) as i64 - 2;
            // The buyer is sometimes the payee, as an owner that buys back its own goods is.
            let payee = match draws.below(4) {
                0 => pick(&mut draws, number, everyone.len()),
                1 => to,
                _ => from,
            };
            let goods = (from, to, good + 1, size);
            let payment = (to, payee, 0, money);
            let sale = Sale {
                from: everyone[from],
                payee: everyone[payee],
                buyer: everyone[to],
                good: Good(good as u8),
                quantity: Quantity(size),
                money: Money(money),
            };
            let result = accounts.sell(&sale, category);
            if payee == to {
                let expected = allowed(&model, number, goods) && money >= 0;
                (expected, vec![goods], result)
            } else {
                let expected = allowed(&model, number, goods) && allowed(&model, number, payment);
                (expected, vec![goods, payment], result)
            }
        } else {
            let asset = draws.below(GOODS as u64 + 1) as usize;
            let amount = match Asset::at(asset) {
                Asset::Money => coins(size),
                Asset::Good(good) => Amount::Goods(good, Quantity(size)),
            };
            let result = accounts.transfer(everyone[from], everyone[to], amount, category);
            let transfer = (from, to, asset, size);
            (allowed(&model, number, transfer), vec![transfer], result)
        };
        assert_eq!(result.is_ok(), expected, "step {step}: {result:?}");
        outcomes[usize::from(is_sale)][usize::from(expected)] += 1;
        if expected {
            for (from, to, asset, size) in moves {
                model[from][asset] -= size;
                model[to][asset] += size;
            }
        } else {
            assert_eq!(digest(&accounts), before);
        }
        assert_eq!(check(&accounts), Ok(()));
    }
    assert!(
        outcomes.as_flattened().iter().all(|&count| count > 300),
        "{outcomes:?}"
    );

    for (&account, expected) in everyone.iter().zip(&model) {
        assert_eq!(&balances(&accounts, account), expected);
    }
    for kind in AccountKind::ALL {
        let number = kind as usize;
        let members = match kind {
            AccountKind::Household => FIXED..first_fund,
            AccountKind::Fund => first_fund..first_unit,
            AccountKind::RuralUnit => first_unit..first_establishment,
            AccountKind::Establishment => first_establishment..everyone.len(),
            _ => number..number + 1,
        };
        for asset in 0..=GOODS {
            let moved: i64 = Category::ALL
                .into_iter()
                .map(|category| {
                    accounts.totals().received(category, kind, Asset::at(asset))
                        - accounts.totals().paid(category, kind, Asset::at(asset))
                })
                .sum();
            let change: i64 = members
                .clone()
                .map(|member| model[member][asset] - opening[member][asset])
                .sum();
            assert_eq!(moved, change, "{kind:?}, asset {asset}");
        }
    }
}

#[test]
fn a_refusal_says_why() {
    let (mut accounts, holders) = accounts(2);
    let [ann, bob] = holders[..] else {
        unreachable!()
    };
    endow(&mut accounts, ann, 10, 5);
    let wheat = |quantity| Amount::Goods(WHEAT, Quantity(quantity));
    use AccountError::{GoodsOnly, Negative, Overflow, SameAccount, Short, WrongCategory};
    for (from, to, amount, error) in [
        (ann, bob, coins(11), Short),
        (ann, bob, wheat(6), Short),
        (ann, bob, coins(-1), Negative),
        (ann, ann, coins(1), SameAccount),
        (ann, Account::Consumption, coins(1), GoodsOnly),
        (Account::Production, ann, coins(1), GoodsOnly),
        (Account::Issue, ann, coins(1), WrongCategory),
        (ann, Account::Spoilage, wheat(1), WrongCategory),
        (Account::Outside, ann, coins(i64::MAX), Overflow),
    ] {
        let before = digest(&accounts);
        assert_eq!(
            accounts.transfer(from, to, amount, Category::Sale),
            Err(error)
        );
        assert_eq!(digest(&accounts), before);
    }
}

/// Every category between every two kinds of account, against the list of what is allowed.
#[test]
fn a_category_needs_its_own_fixed_account() {
    use AccountKind::{
        Consumption, Establishment, Fund, Household, Issue, Outside, Production, RuralUnit,
        Spoilage,
    };
    let either_way = [
        (Category::Opening, Issue),
        (Category::Opening, Production),
        (Category::Production, Production),
        (Category::Consumption, Consumption),
        (Category::Spoilage, Spoilage),
        (Category::Conversion, Issue),
        (Category::Sale, Outside),
        (Category::Rent, Outside),
        (Category::Levy, Outside),
        (Category::Carriage, Outside),
    ];
    let between_holders = [
        Category::Sale,
        Category::Rent,
        Category::Levy,
        Category::Carriage,
    ];
    let holds = |kind| matches!(kind, Household | Fund | Establishment | RuralUnit);
    for category in Category::ALL {
        for from in AccountKind::ALL {
            for to in AccountKind::ALL {
                let expected = either_way.contains(&(category, from)) && holds(to)
                    || either_way.contains(&(category, to)) && holds(from)
                    || between_holders.contains(&category) && holds(from) && holds(to)
                    || category == Category::Wage && holds(from) && to == Household
                    || (category, from, to) == (Category::Opening, Production, Issue);
                assert_eq!(
                    category.allows(from, to),
                    expected,
                    "{category:?} from {from:?} to {to:?}"
                );
            }
        }
    }
}

#[test]
fn a_balance_or_total_that_would_overflow_refuses_the_transfer() {
    let (mut accounts, holders) = accounts(2);
    let [ann, bob] = holders[..] else {
        unreachable!()
    };
    let pay = |accounts: &mut Accounts, from, to, money| {
        accounts.transfer(from, to, coins(money), Category::Sale)
    };
    let outside = Account::Outside;
    pay(&mut accounts, outside, ann, i64::MAX).unwrap();
    // The totals start again, so what is refused is the balance of the account that gives. It
    // can go one lower.
    accounts.close_period();
    assert_eq!(
        pay(&mut accounts, outside, bob, 2),
        Err(AccountError::Overflow)
    );
    pay(&mut accounts, outside, bob, 1).unwrap();

    // What holders have paid is all that a total holds.
    accounts.close_period();
    pay(&mut accounts, bob, outside, 1).unwrap();
    pay(&mut accounts, ann, outside, i64::MAX - 1).unwrap();
    assert_eq!(
        pay(&mut accounts, ann, outside, 1),
        Err(AccountError::Overflow)
    );
    accounts.close_period();
    pay(&mut accounts, ann, outside, 1).unwrap();
}

#[test]
fn a_sale_moves_both_sides_or_neither() {
    let (mut accounts, holders) = accounts(2);
    let [baker, buyer] = holders[..] else {
        unreachable!()
    };
    endow(&mut accounts, baker, 0, 1000);
    endow(&mut accounts, buyer, 100, 0);
    let price = Price::from_ratio(Money(1), Quantity(8)).unwrap();
    let mut buy = |quantity| {
        let money = price.cost(Quantity(quantity)).0;
        accounts.sell(&sale(baker, buyer, quantity, money), Category::Sale)
    };
    // The buyer has too little money, and then the baker too little wheat.
    assert_eq!(buy(900), Err(AccountError::Short));
    assert_eq!(buy(300), Ok(()));
    assert_eq!(buy(701), Err(AccountError::Short));
    // 300 at an eighth is 37.5, which rounds to the even 38.
    assert_eq!(balances(&accounts, baker), [38, 700, 0, 0]);
    assert_eq!(balances(&accounts, buyer), [62, 300, 0, 0]);
    let totals = accounts.close_period();
    let household = AccountKind::Household;
    assert_eq!(totals.paid(Category::Sale, household, Asset::Money), 38);
    assert_eq!(
        totals.received(Category::Sale, household, Asset::Good(WHEAT)),
        300
    );
    let next = accounts.totals();
    assert_eq!(next.paid(Category::Sale, household, Asset::Money), 0);
}

/// The stall stands for the account of what an owner has on a market.
#[test]
fn a_sale_pays_the_payee_and_not_the_account_the_goods_were_in() {
    let (mut accounts, holders) = accounts(3);
    let [stall, owner, buyer] = holders[..] else {
        unreachable!()
    };
    endow(&mut accounts, stall, 0, 100);
    endow(&mut accounts, buyer, 50, 0);
    let mut sell = |buyer, money| {
        let sale = Sale {
            payee: owner,
            ..sale(stall, buyer, 30, money)
        };
        accounts.sell(&sale, Category::Sale)
    };
    assert_eq!(sell(buyer, 30), Ok(()));
    // The owner takes some back, and has too little money to have paid for it.
    assert_eq!(sell(owner, 90), Ok(()));
    assert_eq!(sell(owner, -1), Err(AccountError::Negative));
    assert_eq!(balances(&accounts, stall), [0, 40, 0, 0]);
    assert_eq!(balances(&accounts, owner), [30, 30, 0, 0]);
    assert_eq!(balances(&accounts, buyer), [20, 30, 0, 0]);
}

#[test]
fn a_sale_is_refused_whole_if_either_side_is() {
    let (mut accounts, holders) = accounts(4);
    let [rich, buyer, seller, closed] = holders[..] else {
        unreachable!()
    };
    let all = coins(i64::MAX);
    accounts
        .transfer(Account::Outside, rich, all, Category::Sale)
        .unwrap();
    accounts.close_period();
    for holder in [buyer, seller] {
        endow(&mut accounts, holder, 5, 5);
    }
    let Account::Holder(handle) = closed else {
        unreachable!()
    };
    accounts.close(handle).unwrap();
    let paid_to = |payee| Sale {
        payee,
        ..sale(seller, buyer, 1, 1)
    };
    for (sale, error) in [
        (sale(closed, buyer, 1, 1), AccountError::Closed),
        (sale(seller, closed, 1, 1), AccountError::Closed),
        (paid_to(closed), AccountError::Closed),
        (sale(seller, seller, 1, 1), AccountError::SameAccount),
        (paid_to(rich), AccountError::Overflow),
        (paid_to(Account::Issue), AccountError::WrongCategory),
    ] {
        let before = digest(&accounts);
        assert_eq!(accounts.sell(&sale, Category::Sale), Err(error));
        assert_eq!(digest(&accounts), before);
    }
}

/// A run whose money is silver, at a par of 20: the issue account starts with silver worth all the
/// money, and conversion keeps the two equal.
#[test]
fn the_money_good_backs_the_money_at_par() {
    let (mut accounts, holders) = accounts(1);
    let smith = holders[0];
    endow(&mut accounts, smith, 400, 50);
    accounts
        .transfer(
            Account::Production,
            Account::Issue,
            Amount::Goods(SILVER, Quantity(20)),
            Category::Opening,
        )
        .unwrap();
    assert_eq!(balances(&accounts, Account::Issue), [-400, 0, 20, 0]);
    assert_eq!(balances(&accounts, Account::Production), [0, -50, -20, 0]);
    assert_eq!(check(&accounts), Ok(()));

    let mut melt = |quantity| {
        let sale = Sale {
            good: SILVER,
            ..sale(Account::Issue, smith, quantity, quantity * 20)
        };
        accounts.sell(&sale, Category::Conversion)
    };
    assert_eq!(melt(5), Ok(()));
    assert_eq!(melt(16), Err(AccountError::Short));
    assert_eq!(balances(&accounts, Account::Issue), [-300, 0, 15, 0]);
    assert_eq!(balances(&accounts, smith), [300, 50, 5, 0]);
}

#[test]
fn a_closed_account_is_out_of_reach_when_its_slot_is_used_again() {
    let owners = households(&mut Population::default(), 2);
    let mut accounts = Accounts::new(GOODS);
    let old = accounts.open(owners[0]).unwrap();
    assert!(accounts.open(owners[0]).is_err());
    endow(&mut accounts, Account::Holder(old), 7, 0);
    assert_eq!(accounts.close(old), Err(AccountError::NotEmpty));
    let pay =
        |accounts: &mut Accounts, from, to| accounts.transfer(from, to, coins(7), Category::Sale);
    pay(&mut accounts, Account::Holder(old), Account::Outside).unwrap();
    assert_eq!(accounts.close(old), Ok(owners[0]));
    assert_eq!(accounts.close(old), Err(AccountError::Closed));

    let new = accounts.open(owners[1]).unwrap();
    assert_eq!(new.slot(), old.slot());
    endow(&mut accounts, Account::Holder(new), 7, 9);
    let (old, new) = (Account::Holder(old), Account::Holder(new));
    let before = digest(&accounts);
    for (from, to) in [(old, Account::Outside), (Account::Outside, old), (new, old)] {
        assert_eq!(pay(&mut accounts, from, to), Err(AccountError::Closed));
    }
    assert_eq!(digest(&accounts), before);
    assert_eq!(accounts.money(old), None);
    assert_eq!(accounts.stock(old, WHEAT), None);
    assert_eq!(balances(&accounts, new), [7, 9, 0, 0]);
}

#[test]
fn the_check_finds_owners_and_accounts_that_do_not_match() {
    let owners = households(&mut Population::default(), 2);
    let mut accounts = Accounts::new(GOODS);
    accounts.open(owners[0]).unwrap();
    assert_eq!(
        accounts.check(owners.iter().copied()),
        Err(Fault::NoAccount(owners[1]))
    );
    accounts.open(owners[1]).unwrap();
    assert_eq!(accounts.check(owners.iter().copied()), Ok(()));
    assert_eq!(
        accounts.check([owners[0]]),
        Err(Fault::OwnerGone(owners[1]))
    );
}

#[test]
fn the_check_finds_balances_that_cannot_be() {
    let owner = households(&mut Population::default(), 1)[0];
    let fault = |spoil: fn(&mut Accounts)| {
        let mut accounts = Accounts::new(GOODS);
        accounts.open(owner).unwrap();
        spoil(&mut accounts);
        accounts.check([owner]).unwrap_err()
    };
    fn add_stock(accounts: &mut Accounts, quantity: i64) {
        let group = &mut accounts.holders.columns_mut().stocks[0];
        accounts.stocks.push(group, (SILVER, Quantity(quantity)));
    }
    let silver = Asset::Good(SILVER);
    assert_eq!(
        fault(|accounts| add_stock(accounts, 4)),
        Fault::Unbalanced {
            asset: silver,
            sum: 4
        }
    );
    assert_eq!(
        fault(|accounts| add_stock(accounts, 0)),
        Fault::BadStock(owner, SILVER)
    );
    assert_eq!(
        fault(|accounts| {
            add_stock(accounts, 4);
            add_stock(accounts, 4);
        }),
        Fault::BadStock(owner, SILVER)
    );
    assert!(matches!(
        fault(|accounts| add_stock(accounts, -4)),
        Fault::BelowZero(Account::Holder(_), asset) if asset == silver
    ));
    assert!(matches!(
        fault(|accounts| accounts.holders.columns_mut().money[0] = Money(-1)),
        Fault::BelowZero(Account::Holder(_), Asset::Money)
    ));
    assert_eq!(
        fault(|accounts| accounts.fixed[AccountKind::Issue as usize]
            [Asset::Good(SILVER).index()] = -1),
        Fault::BelowZero(Account::Issue, silver)
    );
    assert_eq!(
        fault(|accounts| accounts.fixed[AccountKind::Spoilage as usize][0] = 1),
        Fault::HasMoney(Account::Spoilage)
    );
}

#[test]
fn the_digest_does_not_depend_on_the_order_of_holders_or_of_their_goods() {
    let owners = households(&mut Population::default(), 5);
    let fill = |order: [usize; 5], goods: [u8; 3]| {
        let mut accounts = Accounts::new(GOODS);
        for owner in order {
            let holder = Account::Holder(accounts.open(owners[owner]).unwrap());
            endow(&mut accounts, holder, owner as i64 + 1, 0);
            for good in goods {
                let quantity = Quantity(10 * owner as i64 + i64::from(good) + 1);
                accounts
                    .transfer(
                        Account::Production,
                        holder,
                        Amount::Goods(Good(good), quantity),
                        Category::Production,
                    )
                    .unwrap();
            }
        }
        accounts
    };
    let accounts = fill([0, 1, 2, 3, 4], [0, 1, 2]);
    let mut shuffled = fill([3, 0, 4, 2, 1], [2, 0, 1]);
    assert_eq!(digest(&accounts), digest(&shuffled));

    // One coin that moves is enough to change it.
    let [from, to] =
        [0, 1].map(|owner| Account::Holder(shuffled.holders().handle(&owners[owner]).unwrap()));
    shuffled
        .transfer(from, to, coins(1), Category::Sale)
        .unwrap();
    assert_ne!(digest(&accounts), digest(&shuffled));
}

#[test]
fn an_account_takes_the_memory_that_the_specification_gives() {
    // The table keeps the generation of each slot in four bytes.
    let columns = size_of::<Owner>() + size_of::<Money>() + size_of::<Group>() + 4;
    assert_eq!(columns, 36);
    // An entry of the index.
    assert_eq!(size_of::<Owner>() + size_of::<Handle<Holder>>(), 24);
}

#[test]
fn accounts_with_nothing_in_them_add_nothing_to_the_digest() {
    assert_eq!(digest(&Accounts::new(GOODS)), Digest::default());
}

const NO_SUCH_GOOD: Amount = Amount::Goods(Good(GOODS as u8), Quantity(1));

#[test]
#[should_panic(expected = "the run has no such good")]
fn a_holder_cannot_give_a_good_the_run_does_not_have() {
    let (mut accounts, holders) = accounts(1);
    let _ = accounts.transfer(holders[0], Account::Outside, NO_SUCH_GOOD, Category::Sale);
}

#[test]
#[should_panic(expected = "the run has no such good")]
fn a_fixed_account_cannot_give_a_good_the_run_does_not_have() {
    let (mut accounts, holders) = accounts(1);
    let _ = accounts.transfer(Account::Outside, holders[0], NO_SUCH_GOOD, Category::Sale);
}

#[test]
#[should_panic(expected = "the run has no such good")]
fn a_good_the_run_does_not_have_has_no_stock() {
    let (accounts, holders) = accounts(1);
    let _ = accounts.stock(holders[0], Good(GOODS as u8));
}
