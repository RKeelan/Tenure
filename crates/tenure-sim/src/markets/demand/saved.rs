//! What has been sought at the markets in a snapshot, as `docs/specs/snapshots.md` specifies.

use std::io::{self, Read, Write};

use tenure_core::fixed::Quantity;

use super::{MarketDemand, Sought, WEEKS};
use crate::accounts::Good;
use crate::markets::Markets;
use crate::snapshot::{
    BadValue, Column, Reader, SnapshotError, Writer, byte, position_value, row_count,
};

/// The name and the version of the section.
const DEMAND: (&str, u32) = ("market-demand", 1);

/// The columns of the weeks before the current one, the latest first.
const BEFORE: [&str; WEEKS] = [
    "market-demand.week-1",
    "market-demand.week-2",
    "market-demand.week-3",
    "market-demand.week-4",
];

impl MarketDemand {
    /// Writes what was sought.
    ///
    /// # Errors
    ///
    /// Any from writing.
    pub fn save<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        let (name, version) = DEMAND;
        let mut section = writer.section(name, version)?;
        section.table(row_count(self.iter().len()), 7)?;
        let markets = self.iter().map(|(market, ..)| market.get());
        section.column("market-demand.market", markets)?;
        let goods = self.iter();
        let goods = goods.map(|(_, good, _)| position_value(Some(good.0.into())));
        section.column("market-demand.good", goods)?;
        // Every field is named, so that a new one cannot be left out unseen.
        let rows = || {
            self.iter()
                .map(|(.., &Sought { week, before })| (week, before))
        };
        section.column("market-demand.week", rows().map(|(week, _)| week.0))?;
        for (at, name) in BEFORE.into_iter().enumerate() {
            section.column(name, rows().map(|(_, before)| before[at].0))?;
        }
        section.finish()
    }

    /// Reads what [`save`](MarketDemand::save) wrote, where the ruleset has so many `goods` and the
    /// snapshot gave the `markets` before.
    ///
    /// # Errors
    ///
    /// If the next section is another or is damaged, or a value breaks a rule of the run state.
    pub fn load<R: Read>(
        reader: &mut Reader<R>,
        goods: usize,
        markets: &Markets,
    ) -> Result<Self, SnapshotError> {
        let saved = SavedDemand::read(reader)?;
        let demand = saved.demand(goods, markets);
        demand.map_err(|bad| reader.bad_value(DEMAND.0, bad))
    }
}

/// The columns of what was sought.
struct SavedDemand {
    market: Column<u64>,
    good: Column<u16>,
    week: Column<i64>,
    before: Vec<Column<i64>>,
}

impl SavedDemand {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = DEMAND;
        let mut section = reader.section(name, version)?;
        section.table(7)?;
        let mut saved = Self {
            market: section.named_column("market-demand.market")?,
            good: section.named_column("market-demand.good")?,
            week: section.named_column("market-demand.week")?,
            before: Vec::with_capacity(WEEKS),
        };
        for name in BEFORE {
            saved.before.push(section.named_column(name)?);
        }
        section.finish()?;
        Ok(saved)
    }

    fn demand(&self, goods: usize, markets: &Markets) -> Result<MarketDemand, BadValue> {
        let mut demand = MarketDemand::default();
        for row in 0..self.market.len() {
            let key = |row| (self.market.get(row), self.good.get(row));
            self.market.check_order(row, key)?;
            let market = markets.saved_market(&self.market, row)?;
            let market = self.market.required(row, market)?;
            let good = self.good.position(row, "good", goods, byte)?;
            let good = Good(self.good.required(row, good)?);
            let mut sought = Sought {
                week: quantity(&self.week, row)?,
                ..Sought::default()
            };
            for (week, column) in sought.before.iter_mut().zip(&self.before) {
                *week = quantity(column, row)?;
            }
            if sought == Sought::default() {
                return Err(self.week.bad(row, "a good that nobody sought has no row"));
            }
            demand.set(market, good, sought);
        }
        Ok(demand)
    }
}

/// The quantity in a row of a column.
fn quantity(column: &Column<i64>, row: usize) -> Result<Quantity, BadValue> {
    let quantity = Quantity(column.get(row));
    if quantity < Quantity::ZERO {
        return Err(column.bad(row, "nobody seeks less than nothing"));
    }
    Ok(quantity)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::full_run;
    use crate::snapshot::tests::file_of;

    /// The one market of [`full_run`].
    const MARKET: u64 = (10 << 48) + 1;

    /// A row of the table, right or wrong, as the specification has it: the market, the good and
    /// what was sought in the current week and in each of the four before it.
    type Row = (u64, u16, [i64; 5]);

    const ROWS: [Row; 2] = [
        (MARKET, 1, [7, 10, 20, 30, 40]),
        (MARKET, 21, [0, 0, 0, 0, i64::MAX]),
    ];

    fn write(rows: &[Row]) -> Vec<u8> {
        file_of(|writer| {
            let mut section = writer.section("market-demand", 1).unwrap();
            section.table(row_count(rows.len()), 7).unwrap();
            let markets = rows.iter().map(|row| row.0);
            section.column("market-demand.market", markets).unwrap();
            let goods = rows.iter().map(|row| row.1);
            section.column("market-demand.good", goods).unwrap();
            let names = ["market-demand.week"].into_iter().chain(BEFORE);
            for (at, name) in names.enumerate() {
                let weeks = rows.iter().map(|row| row.2[at]);
                section.column(name, weeks).unwrap();
            }
            section.finish().unwrap();
        })
    }

    fn read(rows: &[Row]) -> Result<MarketDemand, String> {
        let file = write(rows);
        let run = full_run();
        let mut reader = Reader::open(&file[..], u64::MAX).unwrap();
        let goods = run.ruleset.mechanisms.goods.goods.len();
        let demand = MarketDemand::load(&mut reader, goods, &run.markets);
        let demand = demand.map_err(|error| error.to_string())?;
        reader.end().unwrap();
        Ok(demand)
    }

    #[test]
    fn demand_has_the_rows_that_are_specified_and_comes_back() {
        let demand = read(&ROWS).unwrap();
        let sought = |week, before: [i64; WEEKS]| Sought {
            week: Quantity(week),
            before: before.map(Quantity),
        };
        let expected = [
            (MARKET, Good(0), sought(7, [10, 20, 30, 40])),
            (MARKET, Good(20), sought(0, [0, 0, 0, i64::MAX])),
        ];
        let rows = demand.iter();
        let rows = rows.map(|(market, good, sought)| (market.get(), good, *sought));
        assert_eq!(rows.collect::<Vec<_>>(), expected);
        assert_eq!(file_of(|writer| demand.save(writer).unwrap()), write(&ROWS));
    }

    #[test]
    fn a_row_that_breaks_a_rule_is_refused() {
        type Change = fn(&mut [Row; 2]);
        let cases: [(Change, &str); 7] = [
            (
                |rows| rows[1].1 = 1,
                "column `market-demand.market`, row 1: ",
            ),
            (
                |rows| rows[0].0 = 0,
                "column `market-demand.market`, row 0: ",
            ),
            (
                |rows| rows[1].0 += 1,
                "column `market-demand.market`, row 1: ",
            ),
            (
                |rows| rows[0].1 = 0,
                "column `market-demand.good`, row 0: the value is missing",
            ),
            (
                |rows| rows[1].1 = 22,
                "column `market-demand.good`, row 1: there is no good 21",
            ),
            (
                |rows| rows[0].2[3] = -1,
                "column `market-demand.week-3`, row 0: nobody seeks less than nothing",
            ),
            (
                |rows| rows[1].2 = [0; 5],
                "column `market-demand.week`, row 1: a good that nobody sought has no row",
            ),
        ];
        for (change, message) in cases {
            let mut rows = ROWS;
            change(&mut rows);
            let error = read(&rows).expect_err(message);
            let message = format!("section `market-demand`, {message}");
            assert!(error.starts_with(&message), "{error}");
        }
    }
}
