//! Times a day's work at the establishments of a made-up city at the design's ceiling or at the
//! supported maximum. It works 20 days, or the number given, and prints the least and the median
//! time of a day:
//!
//! ```text
//! cargo run --release -p tenure-sim --example production -- [ceiling|maximum] [days]
//! ```
//!
//! For steady figures, pin the process to one performance core, and run nothing else beside it.
//!
//! The city has no markets, so each establishment is asked for more of every good that it makes than
//! it has time for. This is the most work that a day can have: everybody is considered for a call,
//! and every recipe is worked. What the city starts with is all that it has to work with, so the
//! number of people called on the first day and on the last is printed too.
//!
//! These are left out:
//!
//! - working out what each establishment is asked for;
//! - paying for the work.

#![expect(
    clippy::disallowed_types,
    reason = "a benchmark reads the clock, which the simulation itself does not"
)]

use std::error::Error;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tenure_core::document::{Id, ParsedDocument};
use tenure_core::fixed::Quantity;
use tenure_core::layers::{LAYERS, Layers};
use tenure_core::random::Seed;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::working_time::Latitude;
use tenure_gen::synthetic::{self, Size};
use tenure_sim::populate::{Start, populate};
use tenure_sim::production::{make_goods, reference_prices};
use tenure_sim::step::{Rows, Run};

/// The days that are worked if the command doesn't say how many.
const DAYS: NonZeroU32 = NonZeroU32::new(20).unwrap();

/// How much of a good is wanted, which is more than anybody has time to make.
const WANTED: Quantity = Quantity(1_000_000_000_000);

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

/// The number of people who were called to their jobs on a day.
fn called(run: &Run, day: u32) -> usize {
    let establishments = run.establishments.establishments().table().iter();
    let jobs = establishments.flat_map(|establishment| run.jobs.at(establishment));
    jobs.filter(|job| job.called == day + 1).count()
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let size = match args.next().as_deref() {
        None | Some("ceiling") => Size::ceiling(),
        Some("maximum") => Size::maximum(),
        Some(other) => return Err(format!("unknown size: {other}").into()),
    };
    let days: NonZeroU32 = args.next().map_or(Ok(DAYS), |days| days.parse())?;

    let mut run = start_run(&size)?;
    let establishments = run.establishments.establishments().len();
    println!(
        "Run: {establishments} establishments, {} jobs",
        run.jobs.len()
    );
    let prices = reference_prices(run.ruleset());
    let mut times = Vec::new();
    for day in 0..days.get() {
        let mut rows = Rows::default();
        let start = Instant::now();
        make_goods(&mut run, day, |_, _| WANTED, &prices, &mut rows);
        times.push(start.elapsed());
        if day == 0 || day + 1 == days.get() {
            let (called, batches) = (called(&run, day), run.batches.iter().len());
            println!("Day {day}: {called} people called, {batches} batches in hand after it");
        }
    }
    times.sort_unstable();
    let middle = [times[(times.len() - 1) / 2], times[times.len() / 2]];
    let median = middle.iter().sum::<Duration>() / 2;
    let ms = |time: Duration| time.as_secs_f64() * 1000.0;
    println!(
        "A day: least {:.2} ms, median {:.2} ms",
        ms(times[0]),
        ms(median)
    );
    Ok(())
}
