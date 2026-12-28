//! Times saving and loading a run of a made-up city at the design's ceiling or at the supported
//! maximum, and prints the size of each section of its snapshot. It saves and loads 5 times, or the
//! number given, and prints the least and the median time of each part and of the whole:
//!
//! ```text
//! cargo run --release -p tenure-sim --example snapshot -- [ceiling|maximum] [runs]
//! ```
//!
//! For steady figures, pin the process to one performance core, and run nothing else beside it.
//!
//! The run is on its first day. What is saved is thrown away as it is written, so the times have
//! the hashes in them and no output. A run waits while its place is copied and its tables are saved,
//! which includes the check of its accounts. The rest of saving can be done on another thread.
//!
//! These are left out:
//!
//! - compressing the bytes and writing them to a file, which the host does;
//! - institutional households, of which the city has none;
//! - events, which no system files.

#![expect(
    clippy::disallowed_types,
    reason = "a benchmark reads the clock, which the simulation itself does not"
)]

use std::error::Error;
use std::hint::black_box;
use std::io;
use std::num::NonZeroUsize;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tenure_core::document::{Id, ParsedDocument};
use tenure_core::layers::{LAYERS, Layers};
use tenure_core::random::Seed;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::working_time::Latitude;
use tenure_gen::synthetic::{self, Size};
use tenure_sim::accounts::owners;
use tenure_sim::populate::{Start, populate};
use tenure_sim::snapshot::{MAGIC, place_files};
use tenure_sim::step::Run;

/// The times that a run is saved and loaded if the command doesn't say how many.
const RUNS: NonZeroUsize = NonZeroUsize::new(5).unwrap();

/// The version of the game in the snapshots.
const GAME: &str = env!("CARGO_PKG_VERSION");

/// The bytes of the number of the format, of the version of a section and of the length of a block.
const NUMBER: usize = 4;

/// The bytes of the hash of a section.
const HASH: usize = 32;

/// The times of each part of the work, one for each run.
#[derive(Default)]
struct Times(Vec<(&'static str, Vec<Duration>)>);

impl Times {
    /// Times `make`, but not the freeing of what it makes.
    fn time<T>(&mut self, part: &'static str, make: impl FnOnce() -> T) -> T {
        let start = Instant::now();
        let made = black_box(make());
        let time = start.elapsed();
        match self.0.iter_mut().find(|(name, _)| *name == part) {
            Some((_, times)) => times.push(time),
            None => self.0.push((part, vec![time])),
        }
        made
    }

    fn print(&mut self) {
        for (part, times) in &mut self.0 {
            times.sort_unstable();
            let middle = [times[(times.len() - 1) / 2], times[times.len() / 2]];
            let median = middle.iter().sum::<Duration>() / 2;
            let ms = |time: Duration| time.as_secs_f64() * 1000.0;
            let (least, median) = (ms(times[0]), ms(median));
            println!("{part}: least {least:.2} ms, median {median:.2} ms");
        }
    }
}

/// A run of the made-up city of this size.
fn start_run(size: &Size) -> Result<Run, Box<dyn Error>> {
    let mut document = ParsedDocument::from_files(synthetic::city(Seed(1), size), &LAYERS)?;
    let city = Layers::load(&mut document)?;
    let ruleset = Ruleset::from_files(synthetic::ruleset(Seed(1)))?;
    let populated = populate(Start {
        layers: &city,
        ruleset: &ruleset,
        settlement_kind: &Id::new(synthetic::SETTLEMENT_KIND)?,
        year: 1300,
        latitude: Latitude::from_tenths(489),
        outside_routes: &[],
        seed: Seed(1),
    })?;
    Ok(Run::filled(city, Arc::new(ruleset), populated)?)
}

/// The name of each section of a snapshot, and the bytes that it takes with its name and its hash.
fn sections(file: &[u8]) -> Result<Vec<(&str, usize)>, Box<dyn Error>> {
    let name = |at: usize| str::from_utf8(&file[at + 1..=at + usize::from(file[at])]);
    let mut sections = Vec::new();
    let mut at = MAGIC.len() + NUMBER;
    at += 1 + name(at)?.len();
    while at < file.len() {
        let start = at;
        let name = name(at)?;
        at += 1 + name.len() + NUMBER;
        loop {
            let length = u32::from_le_bytes(file[at..at + NUMBER].try_into()?);
            at += NUMBER + usize::try_from(length)?;
            if length == 0 {
                break;
            }
        }
        at += HASH;
        sections.push((name, at - start));
    }
    Ok(sections)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let size = match args.next().as_deref() {
        None | Some("ceiling") => Size::ceiling(),
        Some("maximum") => Size::maximum(),
        Some(other) => return Err(format!("unknown size: {other}").into()),
    };
    let runs: NonZeroUsize = args.next().map_or(Ok(RUNS), |runs| runs.parse())?;

    let run = start_run(&size)?;
    let people = run.population.person_count();
    let households = run.population.households().len();
    let units = run.rural.units().len();
    println!("Run: {people} people, {households} households, {units} rural units");
    let file = run.save(Vec::new(), GAME)?;
    for (name, bytes) in sections(&file)? {
        println!("Section {name}: {bytes} bytes");
    }
    println!("Whole snapshot: {} bytes", file.len());

    let mut times = Times::default();
    for _ in 0..runs.get() {
        let start = times.time("Copy of the place", || run.snapshot_start());
        times.time("Text of the place", || place_files(run.place()))?;
        times.time("First stream, with that text", || {
            start.write(io::sink(), GAME)
        })?;
        times.time("Check of the accounts", || {
            run.accounts.check(owners(
                &run.population,
                &run.actors,
                &run.rural,
                &run.establishments,
            ))
        })?;
        times.time("Tables, with that check", || run.save_tables(io::sink()))?;
        times.time("Whole save", || run.save(io::sink(), GAME))?;
        times.time("Load", || Run::load(&file[..], u64::MAX))?;
    }
    times.print();
    Ok(())
}
