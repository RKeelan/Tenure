//! The header of a snapshot: what the run started from, and its days.

use std::io::{self, Read, Write};
use std::ops::RangeInclusive;

use tenure_core::random::Seed;
use tenure_core::ruleset::working_time::Latitude;

use super::{Reader, SnapshotError, Writer};
use crate::step::Run;

/// The name and the version of the section.
const SECTION: (&str, u32) = ("header", 3);

/// What stands for no latitude, which is beyond both poles.
const NO_LATITUDE: i16 = i16::MAX;

/// The dates that day 0 can have. Every year that a run can start in is within them, and the date
/// of any day of the run is an `i64`.
const FIRST_DAYS: RangeInclusive<i64> = -(1 << 40)..=1 << 40;

/// The most days that a run can have begun.
const MOST_DAYS: u32 = 1 << 31;

/// What a snapshot says of its run before the ruleset, the place and the run state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    /// The seed of the run.
    pub seed: Seed,
    /// The hash of the city document that the run started from.
    pub document_hash: blake3::Hash,
    /// The hash of the ruleset that the run started from.
    pub ruleset_hash: blake3::Hash,
    /// The date of day 0, as [`Run::first_day`] gives it.
    pub first_day: i64,
    /// The kind of settlement that the city is, as [`Run::settlement_kind`] gives it.
    pub settlement_kind: Option<u32>,
    /// The latitude of the city, as [`Run::latitude`] gives it.
    pub latitude: Option<Latitude>,
    /// The first day that has not begun.
    pub next_day: u32,
}

impl Header {
    /// The header of a snapshot of `run`.
    #[must_use]
    pub fn of(run: &Run) -> Self {
        Self {
            seed: run.seed,
            document_hash: run.document_hash,
            ruleset_hash: run.ruleset_hash,
            first_day: run.first_day,
            settlement_kind: run.settlement_kind,
            latitude: run.latitude,
            next_day: run.events.next_day(),
        }
    }
}

impl<W: Write> Writer<W> {
    /// Writes the header.
    ///
    /// # Errors
    ///
    /// Any from writing.
    pub fn header(&mut self, header: &Header) -> io::Result<()> {
        let (name, version) = SECTION;
        let mut section = self.section(name, version)?;
        section.value(header.seed.0)?;
        section.write_all(header.document_hash.as_bytes())?;
        section.write_all(header.ruleset_hash.as_bytes())?;
        section.value(header.first_day)?;
        section.value(header.next_day)?;
        section.value(header.settlement_kind.map_or(0, |at| at + 1))?;
        section.value(header.latitude.map_or(NO_LATITUDE, Latitude::tenths))?;
        section.finish()
    }
}

impl<R: Read> Reader<R> {
    /// Reads the header.
    ///
    /// # Errors
    ///
    /// If the next section is not a header, or gives a day or a latitude that a run cannot have.
    pub fn header(&mut self) -> Result<Header, SnapshotError> {
        let (name, version) = SECTION;
        let mut section = self.section(name, version)?;
        let mut header = Header {
            seed: Seed(section.value()?),
            document_hash: section.hash()?,
            ruleset_hash: section.hash()?,
            first_day: section.value()?,
            next_day: section.value()?,
            settlement_kind: section.value::<u32>()?.checked_sub(1),
            latitude: None,
        };
        let tenths = section.value()?;
        if tenths != NO_LATITUDE {
            header.latitude = Latitude::from_tenths(tenths);
            if header.latitude.is_none() {
                let message = format!("there is no latitude of {tenths} tenths of a degree");
                return Err(section.invalid(message));
            }
        }
        if !FIRST_DAYS.contains(&header.first_day) {
            return Err(section.invalid(format!("day 0 cannot be day {}", header.first_day)));
        }
        if header.next_day > MOST_DAYS {
            return Err(section.invalid(format!("a run has no day {}", header.next_day)));
        }
        section.finish()?;
        Ok(header)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::town_run;
    use crate::snapshot::FORMAT;
    use crate::snapshot::tests::{file_of, start};

    /// Writes a header and reads it back.
    fn read_back(header: &Header) -> Result<Header, SnapshotError> {
        let file = file_of(|writer| writer.header(header).unwrap());
        let mut reader = Reader::open(&file[..], u64::MAX)?;
        let header = reader.header()?;
        reader.end()?;
        Ok(header)
    }

    #[test]
    fn a_header_has_the_bytes_that_are_specified() {
        let header = Header {
            seed: Seed(5),
            document_hash: blake3::Hash::from_bytes([1; 32]),
            ruleset_hash: blake3::Hash::from_bytes([2; 32]),
            first_day: -2,
            next_day: 3,
            settlement_kind: Some(4),
            latitude: Latitude::from_tenths(-5),
        };
        let file = file_of(|writer| writer.header(&header).unwrap());
        let body = [
            &b"\x05\0\0\0\0\0\0\0"[..],
            &[1; 32],
            &[2; 32],
            b"\xfe\xff\xff\xff\xff\xff\xff\xff\x03\0\0\0\x05\0\0\0\xfb\xff",
        ]
        .concat();
        // Before the body are the start of the file, the name of the section, its version and the
        // length of its one block.
        let at = start(FORMAT, b"1").len() + 1 + "header".len() + 4 + 4;
        assert_eq!(file[at..at + body.len()], body);
        assert_eq!(read_back(&header).unwrap(), header);
    }

    #[test]
    fn a_run_gives_its_header() {
        let mut run = town_run();
        run.first_day = -200_000;
        run.settlement_kind = Some(1);
        run.latitude = Latitude::from_tenths(900);
        run.step(&mut (), &mut Vec::new());
        let header = Header::of(&run);
        assert_eq!(header.seed, run.seed);
        assert_eq!(header.first_day, -200_000);
        assert_eq!(header.settlement_kind, Some(1));
        assert_eq!(header.latitude.map(Latitude::tenths), Some(900));
        assert_eq!(header.next_day, 1);
        assert_ne!(header.document_hash, header.ruleset_hash);
        assert_eq!(read_back(&header).unwrap(), header);
    }

    #[test]
    fn a_header_has_no_latitude_beyond_a_pole() {
        let read = |tenths: i16| {
            let file = file_of(|writer| {
                let mut section = writer.section(SECTION.0, SECTION.1).unwrap();
                section.write_all(&[0; 8 + 32 + 32 + 8 + 4 + 4]).unwrap();
                section.value(tenths).unwrap();
                section.finish().unwrap();
            });
            let header = Reader::open(&file[..], u64::MAX).unwrap().header();
            let latitude = header.map(|header| header.latitude.map(Latitude::tenths));
            latitude.map_err(|error| error.problem.to_string())
        };
        assert_eq!(read(-900), Ok(Some(-900)));
        assert_eq!(read(NO_LATITUDE), Ok(None));
        let message = "there is no latitude of 901 tenths of a degree";
        assert_eq!(read(901), Err(message.to_owned()));
    }

    #[test]
    fn a_header_has_only_days_that_a_run_can_have() {
        let header = Header::of(&town_run());
        for (first_day, next_day, message) in [
            (1 << 40, 1 << 31, None),
            (-(1 << 40), 0, None),
            ((1 << 40) + 1, 0, Some("day 0 cannot be day 1099511627777")),
            (
                -(1 << 40) - 1,
                0,
                Some("day 0 cannot be day -1099511627777"),
            ),
            (0, (1 << 31) + 1, Some("a run has no day 2147483649")),
        ] {
            let read = read_back(&Header {
                first_day,
                next_day,
                ..header
            });
            let problem = read.err().map(|error| error.problem.to_string());
            assert_eq!(problem.as_deref(), message);
        }
    }
}
