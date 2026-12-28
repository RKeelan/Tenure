//! The ways to the outside markets in a snapshot, as `docs/specs/snapshots.md` specifies.

use std::io::{self, Read, Write};
use std::num::NonZeroU32;

use tenure_core::layers::region::Gateways;
use tenure_core::ruleset::Ruleset;

use super::{OutsideRoute, OutsideRoutes};
use crate::snapshot::{
    BadValue, Column, FeatureValues, Reader, SnapshotError, Writer, byte, features_in_order,
    position_value, row_count,
};

/// The name and the version of the section.
const ROUTES: (&str, u32) = ("outside-routes", 1);

impl OutsideRoutes {
    /// Writes the ways. `gateways` are those of the run's place.
    ///
    /// # Errors
    ///
    /// Any from writing.
    ///
    /// # Panics
    ///
    /// If a gateway is one that `gateways` does not have.
    pub fn save<W: Write>(&self, gateways: &Gateways, writer: &mut Writer<W>) -> io::Result<()> {
        // Every field is named, so that a new one cannot be left out unseen.
        let Self { routes } = self;
        let gateways = FeatureValues::new(gateways);
        let rows = || routes.values();
        let (name, version) = ROUTES;
        let mut section = writer.section(name, version)?;
        section.table(row_count(routes.len()), 5)?;
        section.column("gateway", rows().map(|route| gateways.of(route.gateway)))?;
        let markets = rows().map(|route| position_value(Some(route.market.into())));
        section.column("market", markets)?;
        let legs = rows().map(|route| position_value(Some(route.inward.into())));
        section.column("inward", legs)?;
        let legs = rows().map(|route| position_value(Some(route.outward.into())));
        section.column("outward", legs)?;
        section.column("metres", rows().map(|route| route.metres.get()))?;
        section.finish()
    }

    /// Reads what [`save`](OutsideRoutes::save) wrote. The other arguments are what the snapshot
    /// gave before: the ruleset, and the gateways of the place.
    ///
    /// # Errors
    ///
    /// If the next section is another or is damaged, or a value breaks a rule of the run state.
    pub fn load<R: Read>(
        reader: &mut Reader<R>,
        ruleset: &Ruleset,
        gateways: &Gateways,
    ) -> Result<Self, SnapshotError> {
        let saved = SavedRoutes::read(reader)?;
        let routes = saved.routes(ruleset, gateways);
        routes.map_err(|bad| reader.bad_value(ROUTES.0, bad))
    }
}

/// The columns of the ways.
struct SavedRoutes {
    gateway: Column<u32>,
    market: Column<u16>,
    inward: Column<u16>,
    outward: Column<u16>,
    metres: Column<u32>,
}

impl SavedRoutes {
    fn read<R: Read>(reader: &mut Reader<R>) -> Result<Self, SnapshotError> {
        let (name, version) = ROUTES;
        let mut section = reader.section(name, version)?;
        section.table(5)?;
        let saved = Self {
            gateway: section.named_column("gateway")?,
            market: section.named_column("market")?,
            inward: section.named_column("inward")?,
            outward: section.named_column("outward")?,
            metres: section.named_column("metres")?,
        };
        section.finish()?;
        Ok(saved)
    }

    fn routes(&self, ruleset: &Ruleset, gateways: &Gateways) -> Result<OutsideRoutes, BadValue> {
        let features = features_in_order(gateways);
        let rules = &ruleset.mechanisms.markets;
        let markets = rules.outside_markets.len();
        let legs = rules.legs.as_ref().map_or(0, |legs| legs.kinds.len());
        let mut routes = OutsideRoutes::default();
        for row in 0..self.gateway.len() {
            let key = |row| (self.gateway.get(row), self.market.get(row));
            self.gateway.check_order(row, key)?;
            let gateway = self.gateway.feature(row, &features)?;
            let market = self.market.position(row, "outside market", markets, byte)?;
            let inward = self.inward.position(row, "kind of leg", legs, byte)?;
            let outward = self.outward.position(row, "kind of leg", legs, byte)?;
            let route = OutsideRoute {
                gateway: self.gateway.required(row, gateway)?,
                market: self.market.required(row, market)?,
                inward: self.inward.required(row, inward)?,
                outward: self.outward.required(row, outward)?,
                metres: self
                    .metres
                    .required(row, NonZeroU32::new(self.metres.get(row)))?,
            };
            let added = routes.add(gateways, route);
            assert!(added, "the rows are in order, so no two are the same");
        }
        Ok(routes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::town_run;
    use crate::snapshot::tests::file_of;

    /// The values of a row: the gateway, the market, the kinds of leg inward and outward, and the metres.
    type Row = (u32, u16, u16, u16, u32);

    /// Reads a file with these rows, and gives the ways, or where the error is and what it says.
    fn read(rows: &[Row]) -> Result<OutsideRoutes, (&'static str, Option<u32>, String)> {
        let file = file_of(|writer| {
            let mut section = writer.section(ROUTES.0, ROUTES.1).unwrap();
            section.table(row_count(rows.len()), 5).unwrap();
            section
                .column("gateway", rows.iter().map(|row| row.0))
                .unwrap();
            section
                .column("market", rows.iter().map(|row| row.1))
                .unwrap();
            section
                .column("inward", rows.iter().map(|row| row.2))
                .unwrap();
            section
                .column("outward", rows.iter().map(|row| row.3))
                .unwrap();
            section
                .column("metres", rows.iter().map(|row| row.4))
                .unwrap();
            section.finish().unwrap();
        });
        let run = town_run();
        let mut reader = Reader::open(&file[..], u64::MAX).unwrap();
        let gateways = &run.place().region.gateways;
        let routes = OutsideRoutes::load(&mut reader, run.ruleset(), gateways);
        routes.map_err(|error| {
            let column = error.column.unwrap();
            (column, error.row, error.problem.to_string())
        })
    }

    #[test]
    fn ways_come_back_in_one_order_however_they_were_added() {
        let run = town_run();
        let gateways = &run.place().region.gateways;
        let features = features_in_order(gateways);
        let route = |gateway: usize, market, metres| OutsideRoute {
            gateway: features[gateway],
            market,
            inward: 3,
            outward: 2,
            metres: NonZeroU32::new(metres).unwrap(),
        };
        let mut routes = OutsideRoutes::default();
        for added in [route(1, 0, 5), route(0, 1, 6), route(0, 0, u32::MAX)] {
            assert!(routes.add(gateways, added));
        }
        assert!(!routes.add(gateways, route(1, 0, 7)));
        let in_order = [route(0, 0, u32::MAX), route(0, 1, 6), route(1, 0, 5)];
        assert!(routes.iter().eq(&in_order));

        let file = file_of(|writer| routes.save(gateways, writer).unwrap());
        let mut reader = Reader::open(&file[..], u64::MAX).unwrap();
        let loaded = OutsideRoutes::load(&mut reader, run.ruleset(), gateways);
        assert_eq!(loaded.unwrap(), routes);
        reader.end().unwrap();
    }

    #[test]
    fn a_way_has_a_gateway_a_market_two_kinds_of_leg_and_a_length() {
        let good = (2, 2, 4, 3, 1);
        assert_eq!(read(&[(1, 2, 1, 1, 9), good]).unwrap().iter().len(), 2);
        for (row, column, message) in [
            ((0, 2, 4, 3, 1), "gateway", "the value is missing"),
            ((3, 2, 4, 3, 1), "gateway", "the place has no feature 2"),
            ((2, 0, 4, 3, 1), "market", "the value is missing"),
            ((2, 3, 4, 3, 1), "market", "there is no outside market 2"),
            ((2, 2, 0, 3, 1), "inward", "the value is missing"),
            ((2, 2, 5, 3, 1), "inward", "there is no kind of leg 4"),
            ((2, 2, 4, 0, 1), "outward", "the value is missing"),
            ((2, 2, 4, 5, 1), "outward", "there is no kind of leg 4"),
            ((2, 2, 4, 3, 0), "metres", "the value is missing"),
        ] {
            let error = (column, Some(0), message.to_owned());
            assert_eq!(read(&[row]), Err(error), "{row:?}");
        }
        // A market has one way to a gateway, and the rows are in order.
        for after in [good, (2, 2, 1, 1, 7), (2, 1, 4, 3, 1), (1, 2, 4, 3, 1)] {
            let (column, row, _) = read(&[good, after]).unwrap_err();
            assert_eq!((column, row), ("gateway", Some(1)), "{after:?}");
        }
    }
}
