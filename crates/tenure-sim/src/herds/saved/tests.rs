//! Tests of the herds in snapshots.

use super::*;
use crate::fixtures::full_run;
use crate::snapshot::tests::file_of;
use crate::step::Run;

/// The number of the first identifier of a rural unit, less one.
const UNIT: u64 = 7 << 48;

/// A row of the table, right or wrong, as the specification has it: worker, unit, herd and minutes.
type Row = (u64, u64, u16, u64);

/// What the herds of [`full_run`] are saved as. The first unit keeps three sheep, and the second
/// has no pasture.
const ROW: Row = (UNIT + 1, UNIT + 1, 1, 20);

fn write(rows: &[Row], writer: &mut Writer<Vec<u8>>) {
    let mut section = writer.section("herds", 2).unwrap();
    section.table(row_count(rows.len()), 4).unwrap();
    let workers = rows.iter().map(|row| row.0);
    section.column("worker", workers).unwrap();
    section
        .column("unit", rows.iter().map(|row| row.1))
        .unwrap();
    section
        .column("herd", rows.iter().map(|row| row.2))
        .unwrap();
    let minutes = rows.iter().map(|row| row.3);
    section.column("herds.minutes", minutes).unwrap();
    section.finish().unwrap();
}

fn load(rows: &[Row], run: &Run) -> Result<Herds, SnapshotError> {
    let file = file_of(|writer| write(rows, writer));
    let mut reader = Reader::open(&file[..], u64::MAX)?;
    let herds = Herds::load(&mut reader, &run.ruleset, &run.rural, &run.holdings)?;
    reader.end()?;
    Ok(herds)
}

#[test]
fn herds_have_the_rows_that_are_specified_and_come_back() {
    let run = full_run();
    let file = file_of(|writer| run.herds.save(writer).unwrap());
    assert_eq!(file, file_of(|writer| write(&[ROW], writer)));
    assert_eq!(load(&[ROW], &run).unwrap().0, run.herds.0);

    // A herd for which nothing is done has no row, and is there all the same.
    let mut idle = full_run().herds;
    idle.0[0].minutes = 0;
    let file = file_of(|writer| idle.save(writer).unwrap());
    assert_eq!(file, file_of(|writer| write(&[], writer)));
    assert_eq!(load(&[], &run).unwrap().0, idle.0);
}

#[test]
fn herds_that_break_a_rule_are_refused() {
    let run = full_run();
    let (worker, unit, herd, minutes) = ROW;
    let cases: [(&[Row], &str); 9] = [
        (
            &[ROW, ROW],
            "column `worker`, row 1: the row is not after the row before",
        ),
        (
            &[(worker, 0, herd, minutes)],
            "column `unit`, row 0: the value is missing",
        ),
        (
            &[(worker, UNIT + 3, herd, minutes)],
            "column `unit`, row 0: 0x7000000000003 is not a given RuralUnit identifier",
        ),
        (
            &[(UNIT + 2, unit, herd, minutes)],
            "column `worker`, row 0: the herds of a rural unit are kept by its own people",
        ),
        (
            &[(worker, unit, 0, minutes)],
            "column `herd`, row 0: the value is missing",
        ),
        (
            &[(worker, unit, 2, minutes)],
            "column `herd`, row 0: there is no herd 1",
        ),
        (
            &[(UNIT + 2, UNIT + 2, herd, minutes)],
            "column `herd`, row 0: the unit keeps no such herd",
        ),
        (
            &[(worker, unit, herd, 0)],
            "column `herds.minutes`, row 0: no labour is done",
        ),
        // Three sheep take 5,400 minutes a year.
        (
            &[(worker, unit, herd, 414)],
            "column `herds.minutes`, row 0: it is more labour than the herd takes in 28 days",
        ),
    ];
    for (rows, message) in cases {
        let error = load(rows, &run).err().unwrap().to_string();
        assert!(
            error.contains(&format!("section `herds`, {message}")),
            "{error}"
        );
    }
    assert!(load(&[(worker, unit, herd, 413)], &run).is_ok());
}
