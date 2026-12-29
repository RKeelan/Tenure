//! The ledger of debts, as `docs/specs/economy.md` specifies under "Debts".
//!
//! A debt is money or a good that one holder is to pay another by a day, or that the outside world
//! is to pay a holder or to be paid by one. The ledger is no part of the
//! [`accounts`](crate::accounts), so a debt that is entered moves nothing.

use std::collections::BTreeMap;

use crate::accounts::{AccountKind, Asset, Category, Owner};
use crate::digest::{Digest, list_word};

mod payments;
mod saved;

pub(crate) use payments::pay;

/// What a debt is for.
///
/// A cause's number is stored in saved runs, so it never changes and is never given to another
/// cause.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Cause {
    /// Work that has been done. The instance is the term of hire, as a position in the list of the
    /// ruleset's bonds and then its terms of hire, which is that of [`jobs`](crate::jobs).
    Wage = 1,
    /// A rent or a due on a holding. The instance is one of the ruleset's levies.
    Rent = 2,
    /// Any other levy. The instance is one of the ruleset's levies.
    Levy = 3,
    /// The rest of the price of goods bought from outside the city or sold there. The instance is
    /// one of the ruleset's outside markets.
    OutsideTrade = 4,
    /// The carriage of goods. The instance is one of the ruleset's modes of carriage.
    Carriage = 5,
}

impl Cause {
    /// Every cause, in the order of their numbers.
    pub const ALL: [Self; 5] = [
        Self::Wage,
        Self::Rent,
        Self::Levy,
        Self::OutsideTrade,
        Self::Carriage,
    ];

    /// The category of the transfers that pay such a debt.
    #[must_use]
    pub const fn category(self) -> Category {
        match self {
            Self::Wage => Category::Wage,
            Self::Rent => Category::Rent,
            Self::Levy => Category::Levy,
            Self::OutsideTrade => Category::Sale,
            Self::Carriage => Category::Carriage,
        }
    }
}

/// Who owes a debt, or whom it is owed to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Party {
    /// The outside world, which is also every actor without a fund.
    Outside,
    /// Whoever has an account.
    Holder(Owner),
}

impl Party {
    /// The kind of its account.
    #[must_use]
    pub const fn kind(self) -> AccountKind {
        match self {
            Self::Outside => AccountKind::Outside,
            Self::Holder(owner) => owner.kind(),
        }
    }

    /// The identifier of the holder as a number, or 0 for the outside world.
    #[must_use]
    pub const fn id(self) -> u64 {
        match self {
            Self::Outside => 0,
            Self::Holder(owner) => owner.id(),
        }
    }
}

/// What tells a debt from every other. Debts are in this order in the ledger.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DebtKey {
    /// Who owes it.
    pub debtor: Party,
    /// Whom it is owed to.
    pub creditor: Party,
    /// What it is for.
    pub cause: Cause,
    /// Which wage, rent, levy, outside market or mode of carriage it is, as a position in the list
    /// that the [cause](Cause) names, from 0.
    pub instance: u16,
    /// What it is owed in.
    pub asset: Asset,
    /// The day on which it falls due.
    pub due: u32,
}

impl DebtKey {
    /// Whether a debt of its cause can be between its debtor and its creditor. A wage is owed by a
    /// holder to a household.
    fn is_payable(&self) -> bool {
        let (from, to) = (self.debtor.kind(), self.creditor.kind());
        self.cause.category().allows(from, to)
    }

    /// The key as the row of a digest.
    fn word(&self) -> u64 {
        list_word([
            self.debtor.id(),
            self.creditor.id(),
            self.cause as u64,
            u64::from(self.instance) + 1,
            self.asset.index() as u64,
            self.due.into(),
        ])
    }
}

/// A debt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Debt {
    /// What tells it from every other.
    pub key: DebtKey,
    /// What is left to pay: base units of money, or the good's
    /// [`Quantity`](tenure_core::fixed::Quantity).
    pub amount: i64,
}

impl Debt {
    /// Adds the amount of `other`, which is then no longer owed apart. It is always true, for
    /// [`Vec::dedup_by`].
    fn join(&mut self, other: &Self) -> bool {
        self.amount = self.amount.saturating_add(other.amount);
        true
    }
}

/// The ledger: every debt of a run that is not paid.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Debts {
    /// In the order of their keys, no two of which are the same. Every amount is above zero.
    debts: Vec<Debt>,
}

impl Debts {
    /// Enters debts, in any order. One that differs from another in the amount alone is added to
    /// it, and one of nothing is not entered. An amount stops at the most that it can hold.
    ///
    /// It goes through the whole ledger, so the debts of a day are entered together.
    ///
    /// # Panics
    ///
    /// If an amount is negative, a debtor is the creditor, or a wage is owed to anybody but a
    /// household or by the outside world.
    pub fn enter(&mut self, debts: impl IntoIterator<Item = Debt>) {
        let debts = debts.into_iter().inspect(|debt| {
            assert!(debt.amount >= 0, "a debt is not negative");
            assert!(
                debt.key.debtor != debt.key.creditor,
                "a debt is owed to somebody else"
            );
            assert!(debt.key.is_payable(), "the debt cannot be paid");
        });
        self.debts.extend(debts.filter(|debt| debt.amount > 0));
        // The debts from before are in order already, which this sort makes use of.
        self.debts.sort_by_key(|debt| debt.key);
        self.debts
            .dedup_by(|next, kept| next.key == kept.key && kept.join(next));
    }

    /// Every debt, in the order of their keys.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &Debt> {
        self.debts.iter()
    }

    /// The debts that a debtor owes, in the order of their keys.
    #[must_use]
    pub fn of(&self, debtor: Party) -> &[Debt] {
        let from = self.debts.partition_point(|debt| debt.key.debtor < debtor);
        let rest = &self.debts[from..];
        &rest[..rest.partition_point(|debt| debt.key.debtor == debtor)]
    }

    /// Whether a debtor owes a wage that fell due before `day`.
    #[must_use]
    pub fn has_wages_in_arrears(&self, debtor: Party, day: u32) -> bool {
        let mut debts = self.of(debtor).iter();
        debts.any(|debt| debt.key.cause == Cause::Wage && debt.key.due < day)
    }

    /// What fell due before `day` and is not paid, by cause, kind of debtor and asset. Only what is
    /// not zero is there.
    #[must_use]
    pub fn arrears(&self, day: u32) -> BTreeMap<(Cause, AccountKind, Asset), i128> {
        let mut arrears = BTreeMap::new();
        for Debt { key, amount } in self.debts.iter().filter(|debt| debt.key.due < day) {
            let of = (key.cause, key.debtor.kind(), key.asset);
            *arrears.entry(of).or_insert(0) += i128::from(*amount);
        }
        arrears
    }

    /// Adds every debt to `digest`.
    pub fn add_to_digest(&self, digest: &mut Digest) {
        for debt in &self.debts {
            let amount = debt.amount.cast_unsigned();
            digest.add("debts.amount", debt.key.word(), amount);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::Good;
    use crate::establishments::Establishment;
    use crate::id::RunId;
    use crate::population::Household;

    /// The establishment with a number.
    fn shop(number: u64) -> Party {
        let id = RunId::<Establishment>::from_number((9 << 48) + number);
        Party::Holder(Owner::Establishment(id))
    }

    /// The household with a number.
    fn home(number: u64) -> Party {
        let id = RunId::<Household>::from_number((1 << 48) + number);
        Party::Holder(Owner::Household(id))
    }

    /// A wage of 100.
    const fn wage(debtor: Party, creditor: Party, due: u32) -> Debt {
        let key = DebtKey {
            debtor,
            creditor,
            cause: Cause::Wage,
            instance: 3,
            asset: Asset::Money,
            due,
        };
        Debt { key, amount: 100 }
    }

    #[test]
    fn debts_that_are_the_same_but_for_the_amount_are_one() {
        let first = wage(shop(1), home(1), 6);
        let others = [
            wage(shop(2), home(1), 6),
            wage(shop(1), home(2), 6),
            wage(shop(1), home(3), 6),
            wage(shop(1), home(1), 7),
        ];
        let changed = |change: fn(&mut DebtKey)| {
            let mut debt = first;
            change(&mut debt.key);
            debt
        };
        let others = others.into_iter().chain([
            changed(|key| key.cause = Cause::Levy),
            changed(|key| key.instance = 4),
            changed(|key| key.asset = Asset::Good(Good(0))),
        ]);
        let mut debts = Debts::default();
        debts.enter([first, Debt { amount: 0, ..first }]);
        debts.enter(others.clone().chain([Debt { amount: 7, ..first }]));
        debts.enter([Debt { amount: 5, ..first }, Debt { amount: 3, ..first }]);

        assert_eq!(debts.iter().len(), 8);
        assert!(debts.iter().is_sorted_by(|a, b| a.key < b.key));
        let amount = |key| debts.iter().find(|debt| debt.key == key).unwrap().amount;
        assert_eq!(amount(first.key), 115);
        assert!(others.clone().all(|debt| amount(debt.key) == 100));

        // The order in which they are entered doesn't count, in one go or in several.
        let mut together = Debts::default();
        let mut all: Vec<_> = others.collect();
        all.extend([115].map(|amount| Debt { amount, ..first }));
        all.reverse();
        together.enter(all);
        assert_eq!(together, debts);
    }

    #[test]
    fn an_amount_stops_at_the_most_that_it_can_hold() {
        let debt = wage(shop(1), home(1), 6);
        let most = i64::MAX;
        let mut debts = Debts::default();
        debts.enter([
            debt,
            Debt {
                amount: most,
                ..debt
            },
        ]);
        assert_eq!(debts.iter().next().unwrap().amount, most);
    }

    #[test]
    #[should_panic(expected = "a debt is owed to somebody else")]
    fn nobody_owes_a_debt_to_themselves() {
        Debts::default().enter([wage(shop(1), shop(1), 6)]);
    }

    #[test]
    #[should_panic(expected = "a debt is not negative")]
    fn a_debt_is_not_negative() {
        let debt = wage(shop(1), home(1), 6);
        Debts::default().enter([Debt { amount: -1, ..debt }]);
    }

    #[test]
    fn a_debt_is_in_arrears_after_the_day_on_which_it_is_due() {
        let mut levy = wage(shop(2), home(1), 2);
        levy.key.cause = Cause::Levy;
        let mut grain = wage(shop(3), home(1), 5);
        grain.key.asset = Asset::Good(Good(0));
        let mut price = wage(Party::Outside, shop(1), 9);
        price.key.cause = Cause::OutsideTrade;
        let mut debts = Debts::default();
        debts.enter([
            wage(shop(1), home(1), 6),
            wage(shop(1), home(2), 6),
            wage(shop(1), home(2), 8),
            levy,
            grain,
            price,
        ]);
        let in_arrears = |day| {
            let shops = [1, 2, 3, 4].map(shop);
            shops.map(|shop| debts.has_wages_in_arrears(shop, day))
        };
        assert_eq!(in_arrears(5), [false; 4]);
        assert_eq!(in_arrears(6), [false, false, true, false]);
        assert_eq!(in_arrears(7), [true, false, true, false]);
        assert_eq!(debts.of(shop(1)).len(), 3);
        assert_eq!(debts.of(Party::Outside).len(), 1);
        assert!(debts.of(home(1)).is_empty());

        let shops = AccountKind::Establishment;
        let grain = Asset::Good(Good(0));
        assert_eq!(debts.arrears(2), BTreeMap::new());
        let on_day_8 = [
            ((Cause::Wage, shops, Asset::Money), 200),
            ((Cause::Wage, shops, grain), 100),
            ((Cause::Levy, shops, Asset::Money), 100),
        ];
        assert_eq!(debts.arrears(8), BTreeMap::from(on_day_8));
        let outside = (Cause::OutsideTrade, AccountKind::Outside, Asset::Money);
        assert_eq!(debts.arrears(10)[&outside], 100);
    }
}
