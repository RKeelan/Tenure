//! The accounts of money and goods, specified in `docs/specs/accounts.md`.
//!
//! All the money and goods of a run are in [`Accounts`]. Each holder, such as a household, has an
//! account, and five fixed accounts stand for where money and goods come from and go to. Nothing
//! changes a balance except [`transfer`](Accounts::transfer) and [`sell`](Accounts::sell), which
//! take from one account what they add to another. The sum over all accounts, of money and of each
//! good, is therefore always nothing, and [`check`](Accounts::check) finds out whether it is.
//!
//! The stocks of a holder lie side by side in [`GroupedRows`], with a row only for a good it has
//! some of, since most holders have few of the goods there are.

use std::collections::BTreeSet;
use std::fmt;

use tenure_core::columns;
use tenure_core::fixed::{Money, Quantity};
use tenure_core::ruleset::goods::MAX_GOODS;
use tenure_core::table::{DuplicateId, Handle, KeyedTable};

use crate::actors::{Actors, FundId};
use crate::digest::Digest;
use crate::establishments::{EstablishmentId, Establishments};
use crate::groups::{Group, GroupedRows};
use crate::population::{HouseholdId, Population};
use crate::rural::{RuralUnitId, RuralUnits};

mod saved;
mod totals;

pub use totals::Totals;

/// A good, as its position in the list of goods of the run's ruleset, from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Good(pub u8);

/// What an account holds an amount of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Asset {
    /// Money.
    Money,
    /// A good.
    Good(Good),
}

impl Asset {
    /// Its place in a list of money and then each good.
    pub(crate) const fn index(self) -> usize {
        match self {
            Self::Money => 0,
            Self::Good(good) => good.0 as usize + 1,
        }
    }

    /// The asset at a place in that list.
    pub(crate) const fn at(index: usize) -> Self {
        match index {
            0 => Self::Money,
            _ => Self::Good(Good((index - 1) as u8)),
        }
    }

    /// So much of the asset: base units of money, or the good's [`Quantity`].
    pub(crate) const fn amount(self, amount: i64) -> Amount {
        match self {
            Self::Money => Amount::Money(Money(amount)),
            Self::Good(good) => Amount::Goods(good, Quantity(amount)),
        }
    }
}

impl fmt::Display for Asset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Money => f.write_str("the money"),
            Self::Good(good) => write!(f, "the good {}", good.0),
        }
    }
}

/// An amount to transfer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Amount {
    /// Some money.
    Money(Money),
    /// Some of a good.
    Goods(Good, Quantity),
}

impl Amount {
    const fn parts(self) -> (Asset, i64) {
        match self {
            Self::Money(money) => (Asset::Money, money.0),
            Self::Goods(good, quantity) => (Asset::Good(good), quantity.0),
        }
    }
}

/// What a transfer is for. The totals are kept by category.
///
/// A category's number is stored in saved runs, so it never changes and is never given to another
/// category.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Category {
    /// What a holder has when the run starts.
    Opening = 0,
    /// Goods made, and goods used up in making them.
    Production = 1,
    /// Goods eaten, burnt, worn out or otherwise used.
    Consumption = 2,
    /// Goods lost in store, on the way or in a disaster.
    Spoilage = 3,
    /// The money good turned into money at par, or money into it.
    Conversion = 4,
    /// Goods sold, and the money paid for them.
    Sale = 5,
    /// Pay for work.
    Wage = 7,
    /// Rents and dues on holdings.
    Rent = 9,
    /// Levies that are not dues.
    Levy = 10,
    /// The carriage of goods.
    Carriage = 11,
}

impl Category {
    /// Every category, in the order of their numbers. Some numbers have no category yet.
    pub const ALL: [Self; 10] = [
        Self::Opening,
        Self::Production,
        Self::Consumption,
        Self::Spoilage,
        Self::Conversion,
        Self::Sale,
        Self::Wage,
        Self::Rent,
        Self::Levy,
        Self::Carriage,
    ];

    /// Whether a transfer between accounts of these kinds can be in this category. One side is the
    /// category's own fixed account and the other a holder's, except that a sale, a rent, a levy and
    /// carriage can be between two holders, that a wage always is, and goes to a household, and that
    /// issue is given its opening stock of the money good by production.
    pub(crate) const fn allows(self, from: AccountKind, to: AccountKind) -> bool {
        let fixed = match (from.is_fixed(), to.is_fixed()) {
            (true, true) => {
                return matches!(
                    (self, from, to),
                    (Self::Opening, AccountKind::Production, AccountKind::Issue)
                );
            }
            (true, false) => from,
            (false, true) => to,
            (false, false) => {
                return match self {
                    Self::Sale | Self::Rent | Self::Levy | Self::Carriage => true,
                    Self::Wage => matches!(to, AccountKind::Household),
                    _ => false,
                };
            }
        };
        matches!(
            (self, fixed),
            (Self::Opening, AccountKind::Issue | AccountKind::Production)
                | (Self::Production, AccountKind::Production)
                | (Self::Consumption, AccountKind::Consumption)
                | (Self::Spoilage, AccountKind::Spoilage)
                | (Self::Conversion, AccountKind::Issue)
                | (
                    Self::Sale | Self::Rent | Self::Levy | Self::Carriage,
                    AccountKind::Outside
                )
        )
    }
}

/// The kinds of account. The totals are kept by kind.
///
/// A kind's number is stored in saved runs, so it never changes and is never given to another
/// kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum AccountKind {
    /// The issue account.
    Issue = 0,
    /// The production account.
    Production = 1,
    /// The consumption account.
    Consumption = 2,
    /// The spoilage account.
    Spoilage = 3,
    /// The outside world.
    Outside = 4,
    /// The accounts of households.
    Household = 5,
    /// The accounts of the actors' funds.
    Fund = 6,
    /// The accounts of establishments.
    Establishment = 7,
    /// The accounts of rural units.
    RuralUnit = 8,
}

impl AccountKind {
    /// Every kind, by number.
    pub const ALL: [Self; 9] = [
        Self::Issue,
        Self::Production,
        Self::Consumption,
        Self::Spoilage,
        Self::Outside,
        Self::Household,
        Self::Fund,
        Self::Establishment,
        Self::RuralUnit,
    ];

    /// Whether this is one of the fixed accounts and not a kind of holder.
    const fn is_fixed(self) -> bool {
        (self as usize) < FIXED
    }

    /// Whether an account of this kind can hold money.
    const fn holds_money(self) -> bool {
        !matches!(self, Self::Production | Self::Consumption | Self::Spoilage)
    }

    /// Whether an account of this kind can have less than none of an asset, because the asset
    /// enters the run through it.
    const fn can_go_below_zero(self, asset: Asset) -> bool {
        matches!(
            (self, asset),
            (Self::Issue, Asset::Money) | (Self::Production, Asset::Good(_)) | (Self::Outside, _)
        )
    }
}

/// How many accounts are fixed. Their kinds have the lowest numbers.
const FIXED: usize = 5;

/// Whose an account is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Owner {
    /// A household.
    Household(HouseholdId),
    /// A fund of a corporate actor.
    Fund(FundId),
    /// A rural unit, for all its people together.
    RuralUnit(RuralUnitId),
    /// An establishment.
    Establishment(EstablishmentId),
}

impl Owner {
    /// The kind of its account.
    #[must_use]
    pub const fn kind(self) -> AccountKind {
        match self {
            Self::Household(_) => AccountKind::Household,
            Self::Fund(_) => AccountKind::Fund,
            Self::RuralUnit(_) => AccountKind::RuralUnit,
            Self::Establishment(_) => AccountKind::Establishment,
        }
    }

    /// The owner's identifier as a number.
    #[must_use]
    pub const fn id(self) -> u64 {
        match self {
            Self::Household(id) => id.get(),
            Self::Fund(id) => id.get(),
            Self::RuralUnit(id) => id.get(),
            Self::Establishment(id) => id.get(),
        }
    }
}

/// Every owner in a run with these households, actors, rural units and establishments: each
/// household, then each fund, each rural unit and each establishment, in the order of their
/// identifiers.
pub fn owners(
    population: &Population,
    actors: &Actors,
    rural: &RuralUnits,
    establishments: &Establishments,
) -> impl Iterator<Item = Owner> {
    let households = population.households().index().iter();
    let funds = actors.funds().index().iter();
    let establishments = establishments.establishments().index().iter();
    let households = households.map(|(&id, _)| Owner::Household(id));
    let funds = funds.map(|(&id, _)| Owner::Fund(id));
    let units = rural.units().index().iter();
    let units = units.map(|(&id, _)| Owner::RuralUnit(id));
    let establishments = establishments.map(|(&id, _)| Owner::Establishment(id));
    households.chain(funds).chain(units).chain(establishments)
}

/// The kind of the rows of holders' accounts.
pub struct Holder;

columns! {
    /// A holder's account.
    pub struct HolderRow in HolderColumns {
        /// Its balance of money.
        pub money: Money,
        /// Where its stocks are among the rows of stocks.
        pub stocks: Group,
    }
}

/// An account: a holder's, or one of the five fixed ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Account {
    /// A holder's.
    Holder(Handle<Holder>),
    /// Where money is created and destroyed. It is below zero by the money it has issued, and
    /// holds the money good that has been turned into money.
    Issue,
    /// Where goods come from when they are made, and go when they are used up in making others.
    Production,
    /// Where goods go when they are used.
    Consumption,
    /// Where goods go when they are lost.
    Spoilage,
    /// Everywhere that is not simulated.
    Outside,
}

impl Account {
    /// The fixed accounts, by the numbers of their kinds.
    const FIXED: [Self; FIXED] = [
        Self::Issue,
        Self::Production,
        Self::Consumption,
        Self::Spoilage,
        Self::Outside,
    ];
}

/// Goods that change owner, and the money paid for them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sale {
    /// The account that the goods are taken from.
    pub from: Account,
    /// The account that is paid, which need not be the one that held the goods.
    pub payee: Account,
    /// The account that receives the goods and pays for them.
    pub buyer: Account,
    /// The good.
    pub good: Good,
    /// How much of it is sold.
    pub quantity: Quantity,
    /// What is paid for all of it. The caller works it out once, with
    /// [`Price::cost`](tenure_core::fixed::Price::cost) for a price times a quantity.
    pub money: Money,
}

/// Why a change to the accounts was refused. The accounts are then unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountError {
    /// The account has been closed.
    Closed,
    /// The account that would give is the one that would receive.
    SameAccount,
    /// The amount is negative.
    Negative,
    /// The account has less than the amount.
    Short,
    /// The account holds goods and no money.
    GoodsOnly,
    /// The category is not for transfers between these accounts.
    WrongCategory,
    /// A balance or a total would not fit in 64 bits.
    Overflow,
    /// The account to be closed still has money or goods.
    NotEmpty,
}

impl fmt::Display for AccountError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Closed => "the account has been closed",
            Self::SameAccount => "the account cannot transfer to itself",
            Self::Negative => "the amount is negative",
            Self::Short => "the account has less than the amount",
            Self::GoodsOnly => "the account holds goods and no money",
            Self::WrongCategory => "the category is not for transfers between these accounts",
            Self::Overflow => "a balance or a total would overflow",
            Self::NotEmpty => "the account still has money or goods",
        })
    }
}

impl std::error::Error for AccountError {}

/// What [`Accounts::check`] found wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The sum of an asset over all accounts is not nothing.
    Unbalanced {
        /// The asset.
        asset: Asset,
        /// The sum.
        sum: i128,
    },
    /// An account has less than none of an asset that it cannot be below zero in.
    BelowZero(Account, Asset),
    /// An account that holds only goods has money.
    HasMoney(Account),
    /// A holder has two rows for a good, or a row for one it has none of.
    BadStock(Owner, Good),
    /// An account is open and its owner is gone.
    OwnerGone(Owner),
    /// An owner has no account.
    NoAccount(Owner),
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unbalanced { asset, sum } => {
                write!(f, "{asset} in all the accounts together is {sum}, not 0")
            }
            Self::BelowZero(_, asset) => write!(f, "{asset} in an account is below zero"),
            Self::HasMoney(_) => f.write_str("an account that holds only goods has money"),
            Self::BadStock(owner, good) => write!(
                f,
                "the owner {:#x} has two rows for the good {}, or an empty one",
                owner.id(),
                good.0
            ),
            Self::OwnerGone(owner) => {
                write!(f, "the owner {:#x} of an account is gone", owner.id())
            }
            Self::NoAccount(owner) => write!(f, "the owner {:#x} has no account", owner.id()),
        }
    }
}

impl std::error::Error for Fault {}

/// Where a balance is stored.
#[derive(Clone, Copy)]
enum Place {
    /// The fixed account with this number.
    Fixed(usize),
    /// The holder's account in this slot.
    Holder(usize),
}

/// A transfer that has been checked: the balances and totals it leaves.
struct Checked {
    asset: Asset,
    from: (Place, i64),
    to: (Place, i64),
    totals: totals::Entry,
}

/// All the money and goods of a run, with the totals of what has moved in the current period.
pub struct Accounts {
    holders: KeyedTable<Holder, Owner, HolderColumns>,
    stocks: GroupedRows<(Vec<Good>, Vec<Quantity>)>,
    /// The balance of each asset in each fixed account, by the number of its kind.
    fixed: [Vec<i64>; FIXED],
    totals: Totals,
}

impl Accounts {
    /// Accounts with nothing in them, for a ruleset with this many goods.
    ///
    /// # Panics
    ///
    /// If there are more than [`MAX_GOODS`].
    #[must_use]
    pub fn new(goods: usize) -> Self {
        assert!(goods <= MAX_GOODS, "a run has at most {MAX_GOODS} goods");
        let assets = goods + 1;
        Self {
            holders: KeyedTable::default(),
            stocks: GroupedRows::default(),
            fixed: std::array::from_fn(|_| vec![0; assets]),
            totals: Totals::new(assets),
        }
    }

    /// Opens an account with nothing in it.
    ///
    /// # Errors
    ///
    /// If the owner has one already.
    pub fn open(&mut self, owner: Owner) -> Result<Handle<Holder>, DuplicateId<Owner>> {
        let row = HolderRow {
            money: Money::ZERO,
            stocks: Group::default(),
        };
        self.holders.insert(owner, row)
    }

    /// Closes an account, so that its handle addresses nothing from then on. Whoever removes an
    /// owner from the run closes its account.
    ///
    /// # Errors
    ///
    /// If the account is closed already, or still has money or goods.
    pub fn close(&mut self, holder: Handle<Holder>) -> Result<Owner, AccountError> {
        let row = self
            .holders
            .table()
            .get(holder)
            .ok_or(AccountError::Closed)?;
        if row.money != Money::ZERO || !row.stocks.is_empty() {
            return Err(AccountError::NotEmpty);
        }
        self.holders.remove(holder).ok_or(AccountError::Closed)
    }

    /// Moves `amount` from one account to another. An amount of zero moves nothing.
    ///
    /// # Errors
    ///
    /// If either account is closed, they are the same one, `from` has too little or `to` cannot
    /// hold it, `category` is not for transfers between the two, or the amount is negative or too
    /// large to add.
    ///
    /// # Panics
    ///
    /// If the run has no such good.
    pub fn transfer(
        &mut self,
        from: Account,
        to: Account,
        amount: Amount,
        category: Category,
    ) -> Result<(), AccountError> {
        let checked = self.check_transfer(from, to, amount, category)?;
        self.apply(&checked);
        Ok(())
    }

    /// Moves the goods of a sale and the money paid for them, or neither. If the buyer is the
    /// payee, as when an owner buys back its own goods, the goods move and no money does.
    ///
    /// It also turns the money good into money and back, with the issue account as one side.
    ///
    /// # Errors
    ///
    /// If the goods or the payment would be refused as a [`transfer`](Accounts::transfer).
    ///
    /// # Panics
    ///
    /// If the run has no such good.
    pub fn sell(&mut self, sale: &Sale, category: Category) -> Result<(), AccountError> {
        let amount = Amount::Goods(sale.good, sale.quantity);
        let goods = self.check_transfer(sale.from, sale.buyer, amount, category)?;
        if sale.buyer == sale.payee {
            if sale.money < Money::ZERO {
                return Err(AccountError::Negative);
            }
            self.apply(&goods);
            return Ok(());
        }
        // One transfer moves a good and the other money, so neither changes a balance or a total
        // that the other was checked against.
        let amount = Amount::Money(sale.money);
        let payment = self.check_transfer(sale.buyer, sale.payee, amount, category)?;
        self.apply(&goods);
        self.apply(&payment);
        Ok(())
    }

    /// The money in an account, or `None` if it is closed.
    #[must_use]
    pub fn money(&self, account: Account) -> Option<Money> {
        let (_, place) = self.find(account).ok()?;
        Some(Money(self.balance(place, Asset::Money)))
    }

    /// How much of a good is in an account, or `None` if it is closed.
    ///
    /// # Panics
    ///
    /// If the run has no such good.
    #[must_use]
    pub fn stock(&self, account: Account, good: Good) -> Option<Quantity> {
        self.assert_exists(Asset::Good(good));
        let (_, place) = self.find(account).ok()?;
        Some(Quantity(self.balance(place, Asset::Good(good))))
    }

    /// The goods a holder has some of, and how much. There are none if the account is closed.
    ///
    /// Their order depends on the changes the account has been through, so a rule that chooses
    /// among them does not choose by it.
    pub fn stocks(&self, holder: Handle<Holder>) -> impl Iterator<Item = (Good, Quantity)> {
        let row = self.holders.table().get(holder);
        let group = row.map_or_else(Group::default, |row| row.stocks);
        (0..group.len()).filter_map(move |position| self.stocks.get(group, position))
    }

    /// The table of holders' accounts, by owner.
    #[must_use]
    pub fn holders(&self) -> &KeyedTable<Holder, Owner, HolderColumns> {
        &self.holders
    }

    /// The totals of the current period.
    #[must_use]
    pub fn totals(&self) -> &Totals {
        &self.totals
    }

    /// Ends the current period and returns its totals. The next one starts from nothing.
    pub fn close_period(&mut self) -> Totals {
        let next = Totals::new(self.fixed[0].len());
        std::mem::replace(&mut self.totals, next)
    }

    /// Checks that money and each good sum to nothing over all accounts, that no account holds
    /// what it cannot, and that each of `owners`, which are all there are in the run, has an
    /// account and nobody else has.
    ///
    /// It reads every account, and is meant for tests and for snapshots.
    ///
    /// # Errors
    ///
    /// The first fault found.
    pub fn check(&self, owners: impl IntoIterator<Item = Owner>) -> Result<(), Fault> {
        let owners: BTreeSet<Owner> = owners.into_iter().collect();
        for &owner in &owners {
            if self.holders.handle(&owner).is_none() {
                return Err(Fault::NoAccount(owner));
            }
        }
        let mut sums = vec![0_i128; self.fixed[0].len()];
        for (number, balances) in self.fixed.iter().enumerate() {
            let (account, kind) = (Account::FIXED[number], AccountKind::ALL[number]);
            for (index, &balance) in balances.iter().enumerate() {
                let asset = Asset::at(index);
                if asset == Asset::Money && balance != 0 && !kind.holds_money() {
                    return Err(Fault::HasMoney(account));
                }
                if balance < 0 && !kind.can_go_below_zero(asset) {
                    return Err(Fault::BelowZero(account, asset));
                }
                sums[index] += i128::from(balance);
            }
        }
        for (&owner, holder) in self.holders.index().iter() {
            if !owners.contains(&owner) {
                return Err(Fault::OwnerGone(owner));
            }
            let account = Account::Holder(holder);
            let money = self.holders.table().columns().money[holder.slot()];
            if money < Money::ZERO {
                return Err(Fault::BelowZero(account, Asset::Money));
            }
            sums[Asset::Money.index()] += i128::from(money.0);
            let mut seen = BTreeSet::new();
            for (good, quantity) in self.stocks(holder) {
                if quantity == Quantity::ZERO || !seen.insert(good) {
                    return Err(Fault::BadStock(owner, good));
                }
                if quantity < Quantity::ZERO {
                    return Err(Fault::BelowZero(account, Asset::Good(good)));
                }
                sums[Asset::Good(good).index()] += i128::from(quantity.0);
            }
        }
        match sums.iter().position(|&sum| sum != 0) {
            Some(index) => Err(Fault::Unbalanced {
                asset: Asset::at(index),
                sum: sums[index],
            }),
            None => Ok(()),
        }
    }

    /// Adds every balance to `digest`, and the totals of the current period.
    pub fn add_to_digest(&self, digest: &mut Digest) {
        for (owner, holder) in self.holders.index().iter() {
            let id = owner.id();
            digest.add("accounts.owner", id, id);
            let money = self.holders.table().columns().money[holder.slot()];
            digest.add("accounts.money", id, money.0.cast_unsigned());
            for (good, quantity) in self.stocks(holder) {
                // An identifier is below 2⁵³, which leaves the bits above it for the good.
                let row = (u64::from(good.0) << 53) | id;
                digest.add("accounts.stock", row, quantity.0.cast_unsigned());
            }
        }
        for (kind, balances) in self.fixed.iter().enumerate() {
            for (asset, balance) in balances.iter().enumerate() {
                let row = ((kind as u64) << 16) | asset as u64;
                digest.add("accounts.fixed", row, balance.cast_unsigned());
            }
        }
        self.totals.add_to_digest(digest);
    }

    /// Refuses a good that the ruleset does not have, which only a mistake in the program asks for.
    fn assert_exists(&self, asset: Asset) {
        assert!(
            asset.index() < self.fixed[0].len(),
            "the run has no such good"
        );
    }

    /// The kind of an account and where its balances are.
    fn find(&self, account: Account) -> Result<(AccountKind, Place), AccountError> {
        let kind = match account {
            Account::Holder(holder) => {
                let owner = self.holders.id(holder).ok_or(AccountError::Closed)?;
                return Ok((owner.kind(), Place::Holder(holder.slot())));
            }
            Account::Issue => AccountKind::Issue,
            Account::Production => AccountKind::Production,
            Account::Consumption => AccountKind::Consumption,
            Account::Spoilage => AccountKind::Spoilage,
            Account::Outside => AccountKind::Outside,
        };
        Ok((kind, Place::Fixed(kind as usize)))
    }

    fn balance(&self, place: Place, asset: Asset) -> i64 {
        match (place, asset) {
            (Place::Fixed(number), _) => self.fixed[number][asset.index()],
            (Place::Holder(slot), Asset::Money) => self.holders.table().columns().money[slot].0,
            (Place::Holder(slot), Asset::Good(good)) => self
                .stock_slot(slot, good)
                .map_or(0, |stock| self.stocks.columns().1[stock].0),
        }
    }

    /// The slot of a good among the rows of stocks, if the holder in `slot` has some of it.
    fn stock_slot(&self, slot: usize, good: Good) -> Option<usize> {
        let slots = self.holders.table().columns().stocks[slot].slots();
        let start = slots.start;
        self.stocks.columns().0[slots]
            .iter()
            .position(|&held| held == good)
            .map(|position| start + position)
    }

    /// Checks a transfer without making it.
    fn check_transfer(
        &self,
        from: Account,
        to: Account,
        amount: Amount,
        category: Category,
    ) -> Result<Checked, AccountError> {
        let (asset, amount) = amount.parts();
        self.assert_exists(asset);
        let (from_kind, from_place) = self.find(from)?;
        let (to_kind, to_place) = self.find(to)?;
        if from == to {
            return Err(AccountError::SameAccount);
        }
        if amount < 0 {
            return Err(AccountError::Negative);
        }
        if asset == Asset::Money && !(from_kind.holds_money() && to_kind.holds_money()) {
            return Err(AccountError::GoodsOnly);
        }
        if !category.allows(from_kind, to_kind) {
            return Err(AccountError::WrongCategory);
        }
        let from_balance = self.balance(from_place, asset);
        if from_balance < amount && !from_kind.can_go_below_zero(asset) {
            return Err(AccountError::Short);
        }
        let from_after = from_balance.checked_sub(amount);
        let to_after = self.balance(to_place, asset).checked_add(amount);
        Ok(Checked {
            asset,
            from: (from_place, from_after.ok_or(AccountError::Overflow)?),
            to: (to_place, to_after.ok_or(AccountError::Overflow)?),
            totals: self
                .totals
                .check(category, from_kind, to_kind, asset, amount)
                .ok_or(AccountError::Overflow)?,
        })
    }

    fn apply(&mut self, transfer: &Checked) {
        for (place, balance) in [transfer.from, transfer.to] {
            match (place, transfer.asset) {
                (Place::Fixed(number), asset) => self.fixed[number][asset.index()] = balance,
                (Place::Holder(slot), Asset::Money) => {
                    self.holders.columns_mut().money[slot] = Money(balance);
                }
                (Place::Holder(slot), Asset::Good(good)) => {
                    self.set_stock(slot, good, Quantity(balance));
                }
            }
        }
        self.totals.apply(&transfer.totals);
    }

    /// Sets how much of a good the holder in `slot` has. A good it has none of has no row.
    fn set_stock(&mut self, slot: usize, good: Good, quantity: Quantity) {
        let stock = self.stock_slot(slot, good);
        let group = &mut self.holders.columns_mut().stocks[slot];
        match stock {
            Some(stock) if quantity == Quantity::ZERO => {
                let position = stock - group.slots().start;
                self.stocks.swap_remove(group, position);
            }
            Some(stock) => self.stocks.columns_mut().1[stock] = quantity,
            None if quantity == Quantity::ZERO => {}
            None => self.stocks.push(group, (good, quantity)),
        }
    }
}

#[cfg(test)]
mod tests;
