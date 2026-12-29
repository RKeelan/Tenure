//! The ledger of debts in a snapshot, as `docs/specs/snapshots.md` specifies.

use std::io::{self, Read, Write};

use tenure_core::ruleset::Ruleset;

use super::{Cause, Debt, DebtKey, Debts, Party};
use crate::accounts::{Asset, Owner};
use crate::actors::Actors;
use crate::establishments::Establishments;
use crate::population::Population;
use crate::rural::RuralUnits;
use crate::snapshot::{BadValue, Column, Reader, SnapshotError, Writer, position_value, row_count};

/// The name and the version of the section.
const DEBTS: (&str, u32) = ("debts", 1);

impl Debts {
    /// Writes the debts.
    ///
    /// # Errors
    ///
    /// Any from writing.
    pub fn save<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        // Every field is named, so that a new one cannot be left out unseen.
        let Self { debts } = self;
        let rows = || {
            debts.iter().map(|&debt| {
                let Debt { key, amount } = debt;
                let DebtKey {
                    debtor,
                    creditor,
                    cause,
                    instance,
                    asset,
                    due,
                } = key;
                let what = (cause as u8, instance, asset);
                ((debtor.id(), creditor.id()), what, (due, amount))
            })
        };
        let (name, version) = DEBTS;
        let mut section = writer.section(name, version)?;
        section.table(row_count(debts.len()), 7)?;
        section.column("debts.debtor", rows().map(|(parties, ..)| parties.0))?;
        section.column("debts.creditor", rows().map(|(parties, ..)| parties.1))?;
        section.column("debts.cause", rows().map(|(_, what, _)| what.0))?;
        let instances = rows().map(|(_, what, _)| position_value(Some(what.1.into())));
        section.column("debts.instance", instances)?;
        let assets = rows().map(|(_, what, _)| position_value(what.2.index().checked_sub(1)));
        section.column("debts.asset", assets)?;
        section.column("debts.due", rows().map(|(.., (due, _))| due))?;
        section.column("debts.amount", rows().map(|(.., (_, amount))| amount))?;
        section.finish()
    }

    /// Reads what [`save`](Debts::save) wrote. The other arguments are what the snapshot gave
    /// before.
    ///
    /// # Errors
    ///
    /// If the next section is another or is damaged, or a value breaks a rule of the run state.
    pub fn load<R: Read>(
        reader: &mut Reader<R>,
        ruleset: &Ruleset,
        population: &Population,
        actors: &Actors,
        rural: &RuralUnits,
        establishments: &Establishments,
    ) -> Result<Self, SnapshotError> {
        let party = |column: &Column<u64>, row| {
            let owner = Owner::saved(column, row, population, actors, rural, establishments)?;
            Ok(owner.map_or(Party::Outside, Party::Holder))
        };
        let saved = SavedDebts::read(reader)?;
        let debts = saved.debts(ruleset, party);
        debts.map_err(|bad| reader.bad_value(DEBTS.0, bad))
    }
}

/// The columns of the debts.
struct SavedDebts {
    debtor: Column<u64>,
    creditor: Column<u64>,
    cause: Column<u8>,
    instance: Column<u16>,
    asset: Column<u16>,
    due: Column<u32>,
    amount: Column<i64>,
}

impl SavedDebts {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = DEBTS;
        let mut section = reader.section(name, version)?;
        section.table(7)?;
        let saved = Self {
            debtor: section.named_column("debts.debtor")?,
            creditor: section.named_column("debts.creditor")?,
            cause: section.named_column("debts.cause")?,
            instance: section.named_column("debts.instance")?,
            asset: section.named_column("debts.asset")?,
            due: section.named_column("debts.due")?,
            amount: section.named_column("debts.amount")?,
        };
        section.finish()?;
        Ok(saved)
    }

    /// The debts of the rows. `party` gives the debtor or the creditor in a row.
    fn debts(
        &self,
        ruleset: &Ruleset,
        party: impl Fn(&Column<u64>, usize) -> Result<Party, BadValue>,
    ) -> Result<Debts, BadValue> {
        let mut debts = Vec::new();
        for row in 0..self.debtor.len() {
            self.debtor.check_order(row, |row| {
                let parties = (self.debtor.get(row), self.creditor.get(row));
                let what = (self.cause.get(row), self.instance.get(row));
                (parties, what, self.asset.get(row), self.due.get(row))
            })?;
            let debtor = party(&self.debtor, row)?;
            let creditor = party(&self.creditor, row)?;
            if debtor == creditor {
                return Err(self.creditor.bad(row, "the creditor is the debtor"));
            }
            let cause = self.cause(row)?;
            let amount = self.amount.get(row);
            if amount <= 0 {
                return Err(self.amount.bad(row, "the amount is not above zero"));
            }
            let key = DebtKey {
                debtor,
                creditor,
                cause,
                instance: self.instance(row, cause, ruleset)?,
                asset: self.asset(row, ruleset)?,
                due: self.due.get(row),
            };
            if !key.is_payable() {
                let message = "a debt of the cause is not between these two";
                return Err(self.cause.bad(row, message));
            }
            debts.push(Debt { key, amount });
        }
        Ok(Debts { debts })
    }

    fn cause(&self, row: usize) -> Result<Cause, BadValue> {
        let number = self.cause.get(row);
        let cause = Cause::ALL.into_iter().find(|&cause| cause as u8 == number);
        cause.ok_or_else(|| {
            let message = format!("there is no cause {number}");
            self.cause.bad(row, message)
        })
    }

    fn instance(&self, row: usize, cause: Cause, ruleset: &Ruleset) -> Result<u16, BadValue> {
        let mechanisms = &ruleset.mechanisms;
        // A term is a position in the list of the bonds and then the terms of hire.
        let bonds = mechanisms.society.bonds.len();
        let (what, first, count) = match cause {
            Cause::Wage => {
                let terms = bonds + mechanisms.work.terms_of_hire.len();
                ("term of hire at position", bonds, terms)
            }
            Cause::Rent | Cause::Levy => ("levy", 0, mechanisms.levies.levies.len()),
            Cause::OutsideTrade => {
                let markets = &mechanisms.markets.outside_markets;
                ("outside market", 0, markets.len())
            }
            Cause::Carriage => {
                let carriage = mechanisms.markets.carriage.as_ref();
                let modes = carriage.map_or(0, |carriage| carriage.modes.len());
                ("mode of carriage", 0, modes)
            }
        };
        let number = |at| u16::try_from(at).ok().filter(|_| at >= first);
        let instance = self.instance.position(row, what, count, number)?;
        self.instance.required(row, instance)
    }

    fn asset(&self, row: usize, ruleset: &Ruleset) -> Result<Asset, BadValue> {
        let goods = &ruleset.mechanisms.goods.goods;
        let number = |at| u8::try_from(at).ok();
        let good = self.asset.position(row, "good", goods.len(), number)?;
        if let Some(good) = good.map(usize::from)
            && goods.iter().nth(good).is_some_and(|good| good.is_flow())
        {
            return Err(self.asset.bad(row, "nobody owes a flow good"));
        }
        Ok(Asset::at(self.asset.get(row).into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::Good;
    use crate::digest::Digest;
    use crate::fixtures::full_run;
    use crate::snapshot::tests::file_of;
    use crate::step::Run;

    /// The two households, the first fund, the first rural unit and the first establishment of [`full_run`].
    const FAMILY: u64 = (1 << 48) + 1;
    const CHAPTER: u64 = FAMILY + 1;
    const FUND: u64 = (5 << 48) + 1;
    const VILLAGE: u64 = (7 << 48) + 1;
    const BAKERY: u64 = (9 << 48) + 1;

    /// The values of a row: the debtor and the creditor, the cause, the instance, the asset, the day
    /// and the amount.
    type Row = ([u64; 2], u8, u16, u16, u32, i64);

    /// A row that is right. The first term of hire is after the only bond.
    const WAGE: Row = ([BAKERY, FAMILY], 1, 2, 0, 6, 40);

    fn write(rows: &[Row], writer: &mut Writer<Vec<u8>>) {
        let mut section = writer.section("debts", 1).unwrap();
        section.table(row_count(rows.len()), 7).unwrap();
        let debtors = rows.iter().map(|row| row.0[0]);
        section.column("debts.debtor", debtors).unwrap();
        let creditors = rows.iter().map(|row| row.0[1]);
        section.column("debts.creditor", creditors).unwrap();
        let causes = rows.iter().map(|row| row.1);
        section.column("debts.cause", causes).unwrap();
        let instances = rows.iter().map(|row| row.2);
        section.column("debts.instance", instances).unwrap();
        let assets = rows.iter().map(|row| row.3);
        section.column("debts.asset", assets).unwrap();
        let due = rows.iter().map(|row| row.4);
        section.column("debts.due", due).unwrap();
        let amounts = rows.iter().map(|row| row.5);
        section.column("debts.amount", amounts).unwrap();
        section.finish().unwrap();
    }

    /// Reads a file with these rows as the debts of `run`.
    fn read(rows: &[Row], run: &Run) -> Result<Debts, SnapshotError> {
        let file = file_of(|writer| write(rows, writer));
        let mut reader = Reader::open(&file[..], u64::MAX)?;
        let debts = Debts::load(
            &mut reader,
            run.ruleset(),
            &run.population,
            &run.actors,
            &run.rural,
            &run.establishments,
        )?;
        reader.end()?;
        Ok(debts)
    }

    /// One debt of each cause, in the order of the rows.
    #[test]
    fn debts_have_the_rows_that_are_specified_and_come_back() {
        let run = full_run();
        let rows = [
            ([0, FAMILY], 4, 2, 0, 0, i64::MAX),
            ([FAMILY, FUND], 2, 43, 0, 90, 12),
            ([CHAPTER, FUND + 1], 3, 1, 1, u32::MAX, 3),
            ([FUND, VILLAGE], 5, 4, 0, 1, 1),
            WAGE,
            ([BAKERY, FAMILY], 1, 11, 0, 6, 40),
        ];
        let debts = read(&rows, &run).unwrap();
        let mut found = debts.iter();
        let first = found.next().unwrap();
        assert_eq!((first.key.debtor, first.key.instance), (Party::Outside, 1));
        let grain = found.nth(1).unwrap().key;
        assert_eq!(
            (grain.cause, grain.asset),
            (Cause::Levy, Asset::Good(Good(0)))
        );
        let file = file_of(|writer| debts.save(writer).unwrap());
        assert_eq!(file, file_of(|writer| write(&rows, writer)));
        assert_eq!(read(&[], &run).unwrap(), Debts::default());

        // The digest has a row for each, and tells them apart by any part of the key.
        let digest = |rows: &[Row]| {
            let mut digest = Digest::default();
            read(rows, &run).unwrap().add_to_digest(&mut digest);
            digest.total()
        };
        let (parties, cause, instance, asset, due, amount) = WAGE;
        let mut digests = vec![digest(&[])];
        digests.extend(rows.map(|row| digest(&[row])));
        digests.push(digest(&[([BAKERY, CHAPTER], 1, 2, 0, 6, 40)]));
        digests.push(digest(&[(parties, 3, instance, asset, due, amount)]));
        digests.push(digest(&[(parties, cause, instance, 2, due, amount)]));
        digests.push(digest(&[(parties, cause, instance, asset, 7, amount)]));
        digests.push(digest(&[(parties, cause, instance, asset, due, 41)]));
        let count = digests.len();
        digests.sort_unstable();
        digests.dedup();
        assert_eq!(digests.len(), count);
    }

    #[test]
    fn a_debt_that_breaks_a_rule_is_refused() {
        let run = full_run();
        let (parties, cause, instance, asset, due, amount) = WAGE;
        for (row, column, message) in [
            (
                ([BAKERY + 2, FAMILY], cause, instance, asset, due, amount),
                "debtor",
                "0x9000000000003 is not a given Establishment identifier",
            ),
            (
                ([BAKERY, (2 << 48) + 1], cause, instance, asset, due, amount),
                "creditor",
                "0x2000000000001 is not the identifier of a household, a fund, a rural unit or an \
                 establishment",
            ),
            (
                ([BAKERY; 2], cause, instance, asset, due, amount),
                "creditor",
                "the creditor is the debtor",
            ),
            (
                ([0, 0], cause, instance, asset, due, amount),
                "creditor",
                "the creditor is the debtor",
            ),
            (
                (parties, 0, instance, asset, due, amount),
                "cause",
                "there is no cause 0",
            ),
            (
                (parties, 6, instance, asset, due, amount),
                "cause",
                "there is no cause 6",
            ),
            (
                (parties, cause, 0, asset, due, amount),
                "instance",
                "the value is missing",
            ),
            (
                ([BAKERY, FUND], cause, instance, asset, due, amount),
                "cause",
                "a debt of the cause is not between these two",
            ),
            (
                ([0, FAMILY], cause, instance, asset, due, amount),
                "cause",
                "a debt of the cause is not between these two",
            ),
            // The bond, and one more than there are of each.
            (
                (parties, cause, 1, asset, due, amount),
                "instance",
                "there is no term of hire at position 0",
            ),
            (
                (parties, cause, 12, asset, due, amount),
                "instance",
                "there is no term of hire at position 11",
            ),
            (
                (parties, 2, 44, asset, due, amount),
                "instance",
                "there is no levy 43",
            ),
            (
                (parties, 4, 3, asset, due, amount),
                "instance",
                "there is no outside market 2",
            ),
            (
                (parties, 5, 5, asset, due, amount),
                "instance",
                "there is no mode of carriage 4",
            ),
            (
                (parties, cause, instance, 22, due, amount),
                "asset",
                "there is no good 21",
            ),
            (
                (parties, cause, instance, 17, due, amount),
                "asset",
                "nobody owes a flow good",
            ),
            (
                (parties, cause, instance, asset, due, 0),
                "amount",
                "the amount is not above zero",
            ),
        ] {
            let error = read(&[row], &run).unwrap_err().to_string();
            let expected = format!(
                "section `debts`, column `debts.{column}`, row 0: {message} (written by version 1 \
                 of the game)"
            );
            assert_eq!(error, expected);
        }
        let before = (parties, cause, instance, asset, due - 1, amount);
        for after in [WAGE, before] {
            let error = read(&[WAGE, after], &run).unwrap_err();
            assert_eq!((error.column, error.row), (Some("debts.debtor"), Some(1)));
        }
    }
}
