use std::io::Write;

use super::*;

const NO_LIMIT: u64 = u64::MAX;

/// What [`sample`] holds: the notes, and the identifiers and days of birth of the people.
type Sample = (Vec<u8>, Vec<u64>, Vec<i32>);

/// The bytes of a file with a section of bytes and then a table, the second in a stream of its own.
fn sample() -> Vec<u8> {
    let mut first = Writer::start(Vec::new(), "0.1.0").unwrap();
    let mut section = first.section("notes", 1).unwrap();
    section.value(3_u64).unwrap();
    section.write_all(b"abc").unwrap();
    section.finish().unwrap();
    let mut tables = Writer::tables(Vec::new());
    let mut section = tables.section("people", 1).unwrap();
    section.table(2, 2).unwrap();
    section.column("people.id", [5_u64, 9]).unwrap();
    section.column("people.born", [-1_i32, 7]).unwrap();
    section.finish().unwrap();
    joined(first, tables)
}

/// The file that two streams make.
fn joined(first: Writer<Vec<u8>>, tables: Writer<Vec<u8>>) -> Vec<u8> {
    let (mut file, first) = first.finish().unwrap();
    let (tables, hashes) = tables.finish().unwrap();
    file.extend(tables);
    write_end(&mut file, &first, &hashes).unwrap();
    file
}

/// What [`sample`] holds, as read from `file`.
fn read_sample(file: &[u8], limit: u64) -> Result<Sample, SnapshotError> {
    let mut reader = Reader::open(file, limit)?;
    let mut section = reader.section("notes", 1)?;
    let length = section.value()?;
    let notes = section.bytes(length)?;
    section.finish()?;
    let mut section = reader.section("people", 1)?;
    section.table(2)?;
    let ids = section.column("people.id")?;
    let born = section.column("people.born")?;
    section.finish()?;
    reader.end()?;
    Ok((notes, ids, born))
}

/// A file of one stream, whose sections `write` writes.
pub(crate) fn file_of(write: impl FnOnce(&mut Writer<Vec<u8>>)) -> Vec<u8> {
    let mut first = Writer::start(Vec::new(), "1").unwrap();
    write(&mut first);
    joined(first, Writer::tables(Vec::new()))
}

/// The start of a file.
pub(super) fn start(format: u32, game: &[u8]) -> Vec<u8> {
    let mut bytes = b"TENURE\x1a\x0a".to_vec();
    bytes.extend(format.to_le_bytes());
    bytes.push(u8::try_from(game.len()).unwrap());
    bytes.extend(game);
    bytes
}

/// A section of the given blocks, with the hash that it should have.
fn section(name: &[u8], version: u32, blocks: &[&[u8]]) -> Vec<u8> {
    let mut bytes = vec![u8::try_from(name.len()).unwrap()];
    bytes.extend(name);
    bytes.extend(version.to_le_bytes());
    for block in blocks {
        bytes.extend(u32::try_from(block.len()).unwrap().to_le_bytes());
        bytes.extend(*block);
    }
    bytes.extend([0; 4]);
    let hash = blake3::hash(&bytes);
    bytes.extend(hash.as_bytes());
    bytes
}

/// A file of the given parts, the first of which is its start, with the end that it should have.
pub(super) fn file(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut hashes = blake3::hash(&parts[0]).as_bytes().to_vec();
    for section in &parts[1..] {
        hashes.extend(&section[section.len() - 32..]);
    }
    let mut file = parts.concat();
    file.extend(section(b"end", 1, &[&hashes]));
    file
}

/// The parts of [`sample`], byte by byte.
fn sample_parts() -> [Vec<u8>; 3] {
    let notes = b"\x03\0\0\0\0\0\0\0abc";
    let people = [
        &b"\x02\0\0\0\x02\0"[..],
        b"\x09people.id\x08\x05\0\0\0\0\0\0\0\x09\0\0\0\0\0\0\0",
        b"\x0bpeople.born\x04\xff\xff\xff\xff\x07\0\0\0",
    ]
    .concat();
    [
        start(FORMAT, b"0.1.0"),
        section(b"notes", 1, &[notes]),
        section(b"people", 1, &[&people]),
    ]
}

/// The error of reading a file of one table with the given body.
fn table_error(blocks: &[&[u8]]) -> SnapshotError {
    let file = file(&[start(FORMAT, b"0.1.0"), section(b"people", 1, blocks)]);
    let mut reader = Reader::open(&file[..], NO_LIMIT).unwrap();
    let mut read = || {
        let mut section = reader.section("people", 1)?;
        section.table(1)?;
        section.column::<u64>("people.id")?;
        section.finish()
    };
    read().unwrap_err()
}

/// Reads a section `body` of `length` bytes.
fn read_body(file: &[u8], length: u64) -> Result<Vec<u8>, SnapshotError> {
    let mut reader = Reader::open(file, NO_LIMIT)?;
    let mut section = reader.section("body", 1)?;
    let body = section.bytes(length)?;
    section.finish()?;
    reader.end()?;
    Ok(body)
}

#[test]
fn a_file_has_the_bytes_that_are_specified() {
    assert_eq!(sample(), file(&sample_parts()));
}

#[test]
fn a_file_is_read_as_it_was_written() {
    let (notes, ids, born) = read_sample(&sample(), NO_LIMIT).unwrap();
    assert_eq!(notes, b"abc");
    assert_eq!(ids, [5, 9]);
    assert_eq!(born, [-1, 7]);
    let sample = sample();
    assert_eq!(Reader::open(&sample[..], NO_LIMIT).unwrap().game(), "0.1.0");
}

#[test]
fn a_body_of_any_length_comes_back() {
    for length in [0, 1, BLOCK - 1, BLOCK, BLOCK + 1, 2 * BLOCK] {
        let body: Vec<u8> = (0..=250).cycle().take(length).collect();
        let mut first = Writer::start(Vec::new(), "1").unwrap();
        let mut writer = first.section("body", 1).unwrap();
        writer.write_all(&body).unwrap();
        writer.finish().unwrap();
        let written = joined(first, Writer::tables(Vec::new()));
        let blocks: Vec<&[u8]> = body.chunks(BLOCK).collect();
        assert!(written == file(&[start(FORMAT, b"1"), section(b"body", 1, &blocks)]));
        assert!(read_body(&written, length as u64).unwrap() == body);
    }
}

#[test]
fn values_keep_their_extremes_and_may_lie_across_two_blocks() {
    fn check<T: Value + PartialEq + std::fmt::Debug>(extremes: [T; 2]) {
        // An odd number of bytes comes first, so a value wider than one byte meets each edge of a
        // block at another place in it.
        let values: Vec<T> = extremes.into_iter().cycle().take(BLOCK).collect();
        let rows = u32::try_from(values.len()).unwrap();
        let mut first = Writer::start(Vec::new(), "1").unwrap();
        let mut writer = first.section("table", 1).unwrap();
        writer.table(rows, 1).unwrap();
        writer.column("value", values.iter().copied()).unwrap();
        writer.finish().unwrap();
        let file = joined(first, Writer::tables(Vec::new()));
        let mut reader = Reader::open(&file[..], NO_LIMIT).unwrap();
        let mut section = reader.section("table", 1).unwrap();
        assert_eq!(section.table(1).unwrap(), rows);
        assert!(section.column::<T>("value").unwrap() == values);
        section.finish().unwrap();
        reader.end().unwrap();
    }
    check([u8::MIN, u8::MAX]);
    check([u16::MIN, u16::MAX]);
    check([u32::MIN, u32::MAX]);
    check([u64::MIN, u64::MAX]);
    check([i16::MIN, i16::MAX]);
    check([i32::MIN, i32::MAX]);
    check([i64::MIN, i64::MAX]);
    check([[0, 1, 2, 3, 4, 255], [255, 4, 3, 2, 1, 0]]);
}

#[test]
fn a_file_that_is_cut_off_anywhere_is_refused() {
    let file = sample();
    for length in 0..file.len() {
        let error = read_sample(&file[..length], NO_LIMIT).unwrap_err();
        assert!(
            matches!(error.problem, Problem::CutOff),
            "{length}: {error}"
        );
    }
}

#[test]
fn a_file_with_any_byte_changed_is_refused() {
    let file = sample();
    for at in 0..file.len() {
        for change in [1, 0x80, 0xff] {
            let mut file = file.clone();
            file[at] ^= change;
            assert!(read_sample(&file, NO_LIMIT).is_err(), "byte {at}");
        }
    }
}

#[test]
fn a_file_with_its_sections_changed_is_refused() {
    let [start, notes, people] = sample_parts();
    let end = file(&[start.clone(), notes.clone(), people.clone()]);
    let end = end[start.len() + notes.len() + people.len()..].to_vec();
    let read = |parts: &[&Vec<u8>]| {
        let file: Vec<u8> = parts.iter().copied().flatten().copied().collect();
        read_sample(&file, NO_LIMIT).map_err(|error| (error.section, error.problem))
    };
    assert!(read(&[&start, &notes, &people, &end]).is_ok());
    for (parts, at) in [
        (vec![&start, &people, &end], "notes"),
        (vec![&start, &people, &notes, &end], "notes"),
        (vec![&start, &notes, &notes, &people, &end], "people"),
        (vec![&start, &notes, &people, &people, &end], "end"),
    ] {
        let (section, problem) = read(&parts).unwrap_err();
        assert_eq!(section, Some(at));
        assert!(matches!(problem, Problem::UnexpectedSection(_)));
    }
    // A section whose own hash is right, but which is not the one that the end was written for.
    let other = section(b"notes", 1, &[b"\x03\0\0\0\0\0\0\0abd"]);
    let (section, problem) = read(&[&start, &other, &people, &end]).unwrap_err();
    assert_eq!(section, Some("end"));
    assert!(matches!(problem, Problem::Hash));
    // Something after the end.
    let (_, problem) = read(&[&start, &notes, &people, &end, &vec![0]]).unwrap_err();
    assert!(matches!(problem, Problem::LeftOver));
}

#[test]
fn a_block_has_the_length_that_it_should() {
    let read = |blocks: &[&[u8]], length| {
        let file = file(&[start(FORMAT, b"1"), section(b"body", 1, blocks)]);
        read_body(&file, length).unwrap_err().problem
    };
    assert!(matches!(read(&[b"ab", b"c"], 3), Problem::BadBlock));
    let long = vec![0; BLOCK + 1];
    assert!(matches!(read(&[&long], 1), Problem::BadBlock));
    assert!(matches!(read(&[b"abc"], 2), Problem::LeftOver));
    let full = vec![0; BLOCK];
    let read = read(&[&full, b"c"], BLOCK as u64);
    assert!(matches!(read, Problem::LeftOver));
}

#[test]
fn a_table_is_the_one_that_is_asked_for() {
    let error = table_error(&[b"\0\0\0\0\x02\0"]);
    assert!(matches!(error.problem, Problem::ColumnCount(2)));
    let error = table_error(&[b"\0\0\0\0\x01\0\x03age\x08"]);
    assert!(matches!(&error.problem, Problem::UnexpectedColumn(found) if found == "age"));
    assert_eq!(
        error.to_string(),
        "section `people`, column `people.id`: found column `age` instead (written by version \
         0.1.0 of the game)"
    );
    let error = table_error(&[b"\0\0\0\0\x01\0\x09people.id\x04"]);
    assert!(matches!(error.problem, Problem::Width(4)));
    for name in [&b"\0"[..], b"\x01\xff"] {
        let error = table_error(&[&[&b"\0\0\0\0\x01\0"[..], name].concat()]);
        assert!(matches!(error.problem, Problem::BadName));
    }
    let error = table_error(&[b"\0\0\0\0\x01\0\x09people.id\x08\0"]);
    assert!(matches!(error.problem, Problem::LeftOver));
}

#[test]
fn a_length_that_the_file_does_not_have_takes_no_room() {
    let short = file(&[start(FORMAT, b"1"), section(b"body", 1, &[b"abc"])]);
    let error = read_body(&short, u64::MAX).unwrap_err();
    assert!(matches!(error.problem, Problem::CutOff));
    let rows = b"\0\0\0\x10\x01\0\x09people.id\x08\x05\0\0\0\0\0\0\0";
    let error = table_error(&[rows]);
    assert!(matches!(error.problem, Problem::CutOff));
}

#[test]
fn a_table_of_too_many_rows_is_refused_before_its_columns() {
    let error = table_error(&[b"\x01\0\0\x10\x01\0"]);
    assert!(matches!(error.problem, Problem::TooManyRows(268_435_457)));
    let mut tables = Writer::tables(Vec::new());
    let mut section = tables.section("people", 1).unwrap();
    let error = section.table(MOST_ROWS + 1, 1).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}

#[test]
fn a_file_may_be_as_long_as_the_limit_and_no_longer() {
    let file = sample();
    let length = file.len() as u64;
    assert!(read_sample(&file, length).is_ok());
    for limit in 0..length {
        let error = read_sample(&file, limit).unwrap_err();
        assert!(
            matches!(error.problem, Problem::TooLong),
            "{limit}: {error}"
        );
    }
}

#[test]
fn a_number_that_is_not_known_is_refused_with_the_version_of_the_game() {
    let newer = start(FORMAT + 1, b"9.0");
    let error = Reader::open(&newer[..], NO_LIMIT).err().unwrap();
    let message = format!(
        "file format {} is not supported (written by version 9.0 of the game)",
        FORMAT + 1
    );
    assert_eq!(error.to_string(), message);
    let newer = file(&[start(FORMAT, b"9.0"), section(b"body", 2, &[])]);
    let error = read_body(&newer, 0).unwrap_err();
    assert_eq!(
        error.to_string(),
        "section `body`: version 2 is not supported (written by version 9.0 of the game)"
    );
}

#[test]
fn another_file_is_not_a_snapshot() {
    let error = Reader::open(&b"PK\x03\x04 and so on"[..], NO_LIMIT);
    let error = error.err().unwrap();
    assert!(matches!(error.problem, Problem::NotASnapshot));
    assert_eq!(error.to_string(), "the file is not a snapshot");
}

#[test]
fn an_error_of_the_stream_is_passed_on() {
    struct Broken;
    impl std::io::Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("the disk is gone"))
        }
    }
    let error = Reader::open(Broken, NO_LIMIT).err().unwrap();
    assert!(std::error::Error::source(&error).is_some());
    assert!(error.to_string().ends_with("the disk is gone"));
}

#[test]
#[should_panic(expected = "column `people.id` has 1 rows and its table 2")]
fn a_column_is_not_written_with_rows_missing() {
    let mut tables = Writer::tables(Vec::new());
    let mut section = tables.section("people", 1).unwrap();
    section.table(2, 1).unwrap();
    section.column("people.id", [1_u64]).unwrap();
}

#[test]
#[should_panic(expected = "1 columns are missing")]
fn a_table_is_not_finished_with_columns_missing() {
    let mut tables = Writer::tables(Vec::new());
    let mut section = tables.section("people", 1).unwrap();
    section.table(0, 1).unwrap();
    section.finish().unwrap();
}
