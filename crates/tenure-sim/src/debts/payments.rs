//! Paying debts on the day on which they fall due, and what is in arrears once a week, as
//! `docs/specs/economy.md` specifies under "When a debt is paid".
//!
//! One of its rules is not applied. The rents, the other levies and the trade of every debtor are paid
//! in that order, also where the recourse list of a household has another.

use tenure_core::fixed::Money;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::levies::LevyBase;

use super::{Cause, Debt, DebtKey, Debts, Party};
use crate::accounts::{Account, AccountError, Accounts, Asset, Owner};
use crate::living::Living;
use crate::needs::filling::Goods;
use crate::span::Span;
use crate::step::{Rows, Run};

/// Pays the debts that fall due on `day`, and what is in arrears of each debtor whose weekly work
/// is on that day, as far as the debtor has the money or the good. What is left of a debt is then
/// joined to the arrears.
pub(crate) fn pay(run: &mut Run, day: u32, rows: &mut Rows) {
    rows.add(run.debts.debts.len());
    // What everybody has is read before anything is paid, so that nobody pays with what they are
    // paid on the same day.
    let payments = payments(run, day);
    let Run {
        debts, accounts, ..
    } = run;
    for payment in payments {
        let debt = &mut debts.debts[payment.debt];
        let DebtKey {
            debtor,
            creditor,
            cause,
            asset,
            ..
        } = debt.key;
        let [from, to] = [debtor, creditor].map(|party| account(accounts, party));
        let amount = asset.amount(payment.amount);
        let moved = accounts.transfer(from, to, amount, cause.category());
        // What is more than an account can hold stays owed.
        assert!(
            matches!(moved, Ok(()) | Err(AccountError::Overflow)),
            "{moved:?}"
        );
        if moved.is_ok() {
            debt.amount -= payment.amount;
        }
    }
    debts.join_arrears(day);
}

impl Debts {
    /// Removes the debts of which nothing is left, and joins those that fell due by `day` and are
    /// alike in all but the day and the amount, under the earliest day.
    fn join_arrears(&mut self, day: u32) {
        self.debts.retain(|debt| debt.amount > 0);
        // They are next to one another, the earliest first.
        self.debts.dedup_by(|next, kept| {
            let earliest = DebtKey {
                due: kept.key.due,
                ..next.key
            };
            next.key.due <= day && kept.key == earliest && kept.join(next)
        });
    }
}

/// What is paid of a debt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Payment {
    /// Which debt it is of the ledger's.
    debt: usize,
    /// How much of it is paid, which is above zero.
    amount: i64,
}

/// What is paid of each debt on `day`.
fn payments(run: &Run, day: u32) -> Vec<Payment> {
    let (debts, accounts) = (&run.debts.debts, &run.accounts);
    let ranks = Ranks::read(&run.ruleset);
    // It is read once a household has something to pay.
    let mut living = None;
    let days = Span::Week.days();
    let mut payments = Vec::new();
    let mut due = Vec::new();
    let mut from = 0;
    for owed in debts.chunk_by(|a, b| a.key.debtor == b.key.debtor) {
        let debtor = owed[0].key.debtor;
        // The day of its weekly work, or for a rural unit the one that it would have.
        let is_weekly_day = debtor.id() % u64::from(days) == u64::from(day % days);
        let is_due = |debt: &Debt| debt.key.due == day || (is_weekly_day && debt.key.due < day);
        due.clear();
        due.extend(
            (from..)
                .zip(owed)
                .filter(|(_, debt)| is_due(debt))
                .map(|(at, debt)| Due {
                    asset: debt.key.asset,
                    rank: ranks.of(&debt.key),
                    day: debt.key.due,
                    debt: at,
                    amount: debt.amount,
                }),
        );
        from += owed.len();
        due.sort_unstable();
        let mut given = Goods::new();
        // Money comes before the goods in the order of assets, but is paid after them, since what a
        // household gives of its store is no longer there to live on.
        for due in due.chunk_by(|a, b| a.asset == b.asset).rev() {
            let asset = due[0].asset;
            let mut held = held(accounts, debtor, asset);
            let before = payments.len();
            if let (Party::Holder(Owner::Household(id)), Asset::Money) = (debtor, asset) {
                let living = living.get_or_insert_with(|| Living::read(run, day));
                held = (held - i128::from(living.kept_from_creditors(id, &given).0)).max(0);
            }
            pay_in_order(due, held, &mut payments);
            if let (Party::Holder(_), Asset::Good(good)) = (debtor, asset) {
                // It is no more than the holder has.
                let paid = payments[before..].iter().map(|payment| payment.amount);
                given.insert(good.0, paid.sum());
            }
        }
    }
    payments
}

/// A debt that is due, in the order in which those of one debtor are paid. The debts in each asset
/// are apart, since a debt is paid in what it is owed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Due {
    asset: Asset,
    /// The place of its cause.
    rank: u8,
    /// The day on which it fell due.
    day: u32,
    /// Which debt it is of the ledger's. Those of one rank and day share what there is, so it
    /// decides nothing but who has the last unit when two parts are left with the same fraction.
    debt: usize,
    amount: i64,
}

/// Pays the debts of one debtor in one asset, of which it has `held`. Those of one rank and day are
/// paid in full or, when there is not enough, in proportion to their amounts.
fn pay_in_order(due: &[Due], mut held: i128, payments: &mut Vec<Payment>) {
    for alike in due.chunk_by(|a, b| (a.rank, a.day) == (b.rank, b.day)) {
        let sum: i128 = alike.iter().map(|due| i128::from(due.amount)).sum();
        let paid = |(due, amount): (&Due, i64)| Payment {
            debt: due.debt,
            amount,
        };
        if sum <= held {
            held -= sum;
            payments.extend(alike.iter().map(|due| paid((due, due.amount))));
            continue;
        }
        let amounts: Vec<_> = alike.iter().map(|due| due.amount).collect();
        let held = i64::try_from(held).expect("only a holder has too little");
        // A quantity of a good is divided in the same way as money.
        let shares = Money(held).apportion(&amounts);
        let shares = shares.expect("no debt is of nothing");
        let shares = shares.into_iter().map(|share| share.0);
        let shares = alike.iter().zip(shares).filter(|&(_, share)| share > 0);
        payments.extend(shares.map(paid));
        return;
    }
}

/// How much a debtor has of an asset: base units of money, or the quantity of the good. The
/// outside world has as much as it takes.
fn held(accounts: &Accounts, debtor: Party, asset: Asset) -> i128 {
    if debtor == Party::Outside {
        return i128::MAX;
    }
    let account = account(accounts, debtor);
    let held = match asset {
        Asset::Money => accounts.money(account).map(|money| money.0),
        Asset::Good(good) => accounts.stock(account, good).map(|quantity| quantity.0),
    };
    held.expect("the account is open").into()
}

/// The account of a debtor or a creditor.
///
/// # Panics
///
/// If it has none. Whatever ends the owner of an account gives its debts to somebody else.
fn account(accounts: &Accounts, party: Party) -> Account {
    match party {
        Party::Outside => Account::Outside,
        Party::Holder(owner) => {
            let holder = accounts.holders().handle(&owner);
            Account::Holder(holder.expect("whoever is in the ledger has an account"))
        }
    }
}

/// The order in which the causes of debts are paid.
struct Ranks {
    /// Whether each levy of the ruleset is one on an event.
    is_on_event: Vec<bool>,
}

impl Ranks {
    fn read(ruleset: &Ruleset) -> Self {
        let levies = ruleset.mechanisms.levies.levies.iter();
        let is_on_event = levies.map(|levy| matches!(levy.base, LevyBase::Event(_)));
        Self {
            is_on_event: is_on_event.collect(),
        }
    }

    /// The place of a debt's cause in the order, the first to be paid having the lowest.
    fn of(&self, key: &DebtKey) -> u8 {
        match key.cause {
            Cause::Carriage => 0,
            Cause::Levy if self.is_on_event[usize::from(key.instance)] => 0,
            Cause::Wage => 1,
            Cause::Rent => 2,
            Cause::Levy => 3,
            Cause::OutsideTrade => 4,
        }
    }
}

#[cfg(test)]
mod tests;
