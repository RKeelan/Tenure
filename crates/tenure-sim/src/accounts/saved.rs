//! The accounts in a snapshot, as `docs/specs/snapshots.md` specifies: the holders' accounts and
//! their stocks, the fixed accounts, and the totals of the current period.

use std::io::{self, Read, Write};

use tenure_core::fixed::{Money, Quantity};
use tenure_core::ruleset::Ruleset;
use tenure_core::table::KeyedTable;

use super::totals::Moved;
use super::{
    AccountKind, Accounts, Actors, Asset, Category, Establishments, FIXED, Fault, Good, Group,
    GroupedRows, HolderColumns, HolderRow, Owner, Population, RuralUnits, Totals, owners,
};
use crate::id::Kind;
use crate::snapshot::{
    BadValue, Column, Reader, SnapshotError, Writer, byte, position_value, row_count,
};

/// The names and the versions of the sections.
const ACCOUNTS: (&str, u32) = ("accounts", 2);
const STOCKS: (&str, u32) = ("stocks", 1);
const FIXED_ACCOUNTS: (&str, u32) = ("fixed-accounts", 1);
const TOTALS: (&str, u32) = ("totals", 1);

impl Accounts {
    /// Writes the accounts and the totals of the current period. The other arguments are the
    /// run's.
    ///
    /// # Errors
    ///
    /// If the accounts do not pass their [check](Accounts::check), before anything is written, or
    /// any from writing.
    pub fn save<W: Write>(
        &self,
        population: &Population,
        actors: &Actors,
        rural: &RuralUnits,
        establishments: &Establishments,
        writer: &mut Writer<W>,
    ) -> io::Result<()> {
        let checked = self.check(owners(population, actors, rural, establishments));
        checked.map_err(|fault| io::Error::new(io::ErrorKind::InvalidInput, fault))?;
        // Every field and every column is named here and below, so that a new one cannot be left
        // out unseen.
        let Self {
            holders,
            stocks: _,
            fixed: _,
            totals: _,
        } = self;
        let HolderColumns {
            money,
            // The rows of stocks name their owner.
            stocks: _,
        } = holders.table().columns();
        let rows = || holders.index().iter();
        let (name, version) = ACCOUNTS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows().count()), 2)?;
        section.column("accounts.owner", rows().map(|(owner, _)| owner.id()))?;
        let balances = rows().map(|(_, holder)| money[holder.slot()].0);
        section.column("accounts.money", balances)?;
        section.finish()?;
        self.save_stocks(writer)?;
        self.save_fixed(writer)?;
        self.save_totals(writer)
    }

    /// Reads what [`save`](Accounts::save) wrote. The other arguments are what the snapshot gave
    /// before.
    ///
    /// # Errors
    ///
    /// If the next sections are others or are damaged, a value breaks a rule of the run state, or
    /// the accounts do not pass their [check](Accounts::check).
    pub fn load<R: Read>(
        reader: &mut Reader<R>,
        ruleset: &Ruleset,
        population: &Population,
        actors: &Actors,
        rural: &RuralUnits,
        establishments: &Establishments,
    ) -> Result<Self, SnapshotError> {
        let assets = ruleset.mechanisms.goods.goods.len() + 1;
        // Every field is named, so that a new one cannot be left empty unseen.
        let mut accounts = Self {
            holders: KeyedTable::default(),
            stocks: GroupedRows::default(),
            fixed: std::array::from_fn(|_| vec![0; assets]),
            totals: Totals::new(assets),
        };
        let owner = |column: &Column<u64>, row| {
            let owner = Owner::saved(column, row, population, actors, rural, establishments)?;
            column.required(row, owner)
        };
        let saved = SavedAccounts::read(reader)?;
        let added = accounts.add_saved_accounts(&saved, owner);
        added.map_err(|bad| reader.bad_value(ACCOUNTS.0, bad))?;
        let saved = SavedStocks::read(reader)?;
        let added = accounts.add_saved_stocks(&saved, owner);
        added.map_err(|bad| reader.bad_value(STOCKS.0, bad))?;
        let saved = SavedFixed::read(reader)?;
        let added = accounts.add_saved_fixed(&saved);
        added.map_err(|bad| reader.bad_value(FIXED_ACCOUNTS.0, bad))?;
        let checked = accounts.check(owners(population, actors, rural, establishments));
        checked.map_err(|fault| {
            let section = match fault {
                Fault::NoAccount(_) => ACCOUNTS.0,
                _ => FIXED_ACCOUNTS.0,
            };
            reader.bad_section(section, fault.to_string())
        })?;
        let saved = SavedTotals::read(reader)?;
        let added = accounts.add_saved_totals(&saved);
        added.map_err(|bad| reader.bad_value(TOTALS.0, bad))?;
        Ok(accounts)
    }

    fn save_stocks<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        let (good, quantity) = self.stocks.columns();
        let groups = &self.holders.table().columns().stocks;
        let mut rows = Vec::new();
        for (owner, holder) in self.holders.index().iter() {
            let start = rows.len();
            let slots = groups[holder.slot()].slots();
            rows.extend(slots.map(|slot| (owner.id(), slot)));
            rows[start..].sort_unstable_by_key(|&(_, slot)| good[slot]);
        }
        let (name, version) = STOCKS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows.len()), 3)?;
        section.column("owner", rows.iter().map(|&(owner, _)| owner))?;
        let slots = || rows.iter().map(|&(_, slot)| slot);
        let goods = slots().map(|slot| position_value(Some(good[slot].0.into())));
        section.column("good", goods)?;
        section.column("quantity", slots().map(|slot| quantity[slot].0))?;
        section.finish()
    }

    fn save_fixed<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        let rows = || {
            (0_u16..).zip(&self.fixed).flat_map(|(account, balances)| {
                let balances = (0_u16..).zip(balances.iter().copied());
                let balances = balances.filter(|&(_, balance)| balance != 0);
                balances.map(move |(asset, balance)| (account, asset, balance))
            })
        };
        let (name, version) = FIXED_ACCOUNTS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows().count()), 3)?;
        section.column("account", rows().map(|(account, ..)| account))?;
        section.column("asset", rows().map(|(_, asset, _)| asset))?;
        section.column("balance", rows().map(|(.., balance)| balance))?;
        section.finish()
    }

    fn save_totals<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        let rows = || self.totals.moved();
        let (name, version) = TOTALS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(rows().count()), 5)?;
        section.column("category", rows().map(|row| row.category as u16))?;
        section.column("account", rows().map(|row| row.kind as u16))?;
        let assets = rows().map(|row| position_value(row.asset.index().checked_sub(1)));
        section.column("asset", assets)?;
        section.column("paid", rows().map(|row| row.paid))?;
        section.column("received", rows().map(|row| row.received))?;
        section.finish()
    }

    fn add_saved_accounts(
        &mut self,
        saved: &SavedAccounts,
        owner: impl Fn(&Column<u64>, usize) -> Result<Owner, BadValue>,
    ) -> Result<(), BadValue> {
        for row in 0..saved.owner.len() {
            saved.owner.check_order(row, |row| saved.owner.get(row))?;
            let money = Money(saved.money.get(row));
            if money < Money::ZERO {
                return Err(saved.money.bad(row, "the balance is below zero"));
            }
            let holder = HolderRow {
                money,
                stocks: Group::default(),
            };
            let added = self.holders.insert(owner(&saved.owner, row)?, holder);
            added.expect("no owner is there twice");
        }
        Ok(())
    }

    fn add_saved_stocks(
        &mut self,
        saved: &SavedStocks,
        owner: impl Fn(&Column<u64>, usize) -> Result<Owner, BadValue>,
    ) -> Result<(), BadValue> {
        let goods = self.fixed[0].len() - 1;
        for row in 0..saved.owner.len() {
            saved
                .owner
                .check_order(row, |row| (saved.owner.get(row), saved.good.get(row)))?;
            let holder = self.holders.handle(&owner(&saved.owner, row)?);
            let holder = holder.ok_or_else(|| saved.owner.bad(row, "the owner has no account"))?;
            let good = saved.good.position(row, "good", goods, byte)?;
            let good = Good(saved.good.required(row, good)?);
            let quantity = Quantity(saved.quantity.get(row));
            if quantity <= Quantity::ZERO {
                return Err(saved.quantity.bad(row, "the quantity is not above zero"));
            }
            let group = &mut self.holders.columns_mut().stocks[holder.slot()];
            self.stocks.push(group, (good, quantity));
        }
        Ok(())
    }

    fn add_saved_fixed(&mut self, saved: &SavedFixed) -> Result<(), BadValue> {
        for row in 0..saved.account.len() {
            let key = |row| (saved.account.get(row), saved.asset.get(row));
            saved.account.check_order(row, key)?;
            let number = usize::from(saved.account.get(row));
            if number >= FIXED {
                let message = format!("there is no fixed account {number}");
                return Err(saved.account.bad(row, message));
            }
            let kind = AccountKind::ALL[number];
            let asset = self.saved_asset(&saved.asset, row)?;
            if asset == Asset::Money && !kind.holds_money() {
                return Err(saved.asset.bad(row, "the account holds goods and no money"));
            }
            let balance = saved.balance.get(row);
            if balance == 0 {
                return Err(saved.balance.bad(row, "the balance is zero"));
            }
            if balance < 0 && !kind.can_go_below_zero(asset) {
                return Err(saved.balance.bad(row, "the balance is below zero"));
            }
            self.fixed[number][asset.index()] = balance;
        }
        Ok(())
    }

    fn add_saved_totals(&mut self, saved: &SavedTotals) -> Result<(), BadValue> {
        for row in 0..saved.category.len() {
            saved.category.check_order(row, |row| {
                let account = (saved.category.get(row), saved.account.get(row));
                (account, saved.asset.get(row))
            })?;
            let number = saved.category.get(row);
            let category = Category::ALL
                .into_iter()
                .find(|&category| category as u16 == number);
            let category = category.ok_or_else(|| {
                let message = format!("there is no category {number}");
                saved.category.bad(row, message)
            })?;
            let number = saved.account.get(row);
            let kind = AccountKind::ALL.get(usize::from(number)).copied();
            let kind = kind.ok_or_else(|| {
                let message = format!("there is no kind of account {number}");
                saved.account.bad(row, message)
            })?;
            for column in [&saved.paid, &saved.received] {
                if column.get(row) < 0 {
                    return Err(column.bad(row, "the total is below zero"));
                }
            }
            let moved = Moved {
                category,
                kind,
                asset: self.saved_asset(&saved.asset, row)?,
                paid: saved.paid.get(row),
                received: saved.received.get(row),
            };
            if (moved.paid, moved.received) == (0, 0) {
                return Err(saved.paid.bad(row, "nothing was paid or received"));
            }
            self.totals.set(&moved);
        }
        Ok(())
    }

    /// The asset in a row.
    fn saved_asset(&self, column: &Column<u16>, row: usize) -> Result<Asset, BadValue> {
        let number = column.get(row);
        if usize::from(number) >= self.fixed[0].len() {
            return Err(column.bad(row, format!("there is no asset {number}")));
        }
        Ok(Asset::at(number.into()))
    }
}

impl Owner {
    /// The owner that the value in a row of `column` refers to, or `None` if it is 0. The other
    /// arguments are the run's.
    pub(crate) fn saved(
        column: &Column<u64>,
        row: usize,
        population: &Population,
        actors: &Actors,
        rural: &RuralUnits,
        establishments: &Establishments,
    ) -> Result<Option<Self>, BadValue> {
        let value = column.get(row);
        if value == 0 {
            return Ok(None);
        }
        Ok(match Kind::of(value) {
            Some(Kind::Household) => {
                let household = population.saved_household(column, row)?;
                let id = household.and_then(|household| population.households().id(household));
                id.copied().map(Self::Household)
            }
            Some(Kind::Fund) => {
                let fund = actors.saved_fund(column, row)?;
                let id = fund.and_then(|fund| actors.funds().id(fund));
                id.copied().map(Self::Fund)
            }
            Some(Kind::RuralUnit) => {
                let unit = rural.saved_unit(column, row)?;
                rural.units().id(unit).copied().map(Self::RuralUnit)
            }
            Some(Kind::Establishment) => {
                let establishment = establishments.saved_establishment(column, row)?;
                let table = establishments.establishments();
                let id = establishment.and_then(|establishment| table.id(establishment));
                id.copied().map(Self::Establishment)
            }
            _ => {
                let message = format!(
                    "{value:#x} is not the identifier of a household, a fund, a rural unit or an \
                     establishment"
                );
                return Err(column.bad(row, message));
            }
        })
    }
}

/// The columns of the holders' accounts.
struct SavedAccounts {
    owner: Column<u64>,
    money: Column<i64>,
}

impl SavedAccounts {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = ACCOUNTS;
        let mut section = reader.section(name, version)?;
        section.table(2)?;
        let saved = Self {
            owner: section.named_column("accounts.owner")?,
            money: section.named_column("accounts.money")?,
        };
        section.finish()?;
        Ok(saved)
    }
}

/// The columns of the holders' stocks.
struct SavedStocks {
    owner: Column<u64>,
    good: Column<u16>,
    quantity: Column<i64>,
}

impl SavedStocks {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = STOCKS;
        let mut section = reader.section(name, version)?;
        section.table(3)?;
        let saved = Self {
            owner: section.named_column("owner")?,
            good: section.named_column("good")?,
            quantity: section.named_column("quantity")?,
        };
        section.finish()?;
        Ok(saved)
    }
}

/// The columns of the fixed accounts.
struct SavedFixed {
    account: Column<u16>,
    asset: Column<u16>,
    balance: Column<i64>,
}

impl SavedFixed {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = FIXED_ACCOUNTS;
        let mut section = reader.section(name, version)?;
        section.table(3)?;
        let saved = Self {
            account: section.named_column("account")?,
            asset: section.named_column("asset")?,
            balance: section.named_column("balance")?,
        };
        section.finish()?;
        Ok(saved)
    }
}

/// The columns of the totals.
struct SavedTotals {
    category: Column<u16>,
    account: Column<u16>,
    asset: Column<u16>,
    paid: Column<i64>,
    received: Column<i64>,
}

impl SavedTotals {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = TOTALS;
        let mut section = reader.section(name, version)?;
        section.table(5)?;
        let saved = Self {
            category: section.named_column("category")?,
            account: section.named_column("account")?,
            asset: section.named_column("asset")?,
            paid: section.named_column("paid")?,
            received: section.named_column("received")?,
        };
        section.finish()?;
        Ok(saved)
    }
}

#[cfg(test)]
mod tests;
