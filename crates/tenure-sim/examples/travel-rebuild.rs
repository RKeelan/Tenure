//! Times a rebuild of the travel tables, with the nearest facilities of 15 kinds, for a made-up
//! city at the design's ceiling or at the supported maximum. It makes 20 rebuilds, or the number
//! given, and prints the size of each network and the least and the median time of each part and of
//! the whole:
//!
//! ```text
//! cargo run --release -p tenure-sim --example travel-rebuild -- \
//!     [ceiling|maximum] [runs] [threads] [tolls]
//! ```
//!
//! With more than one thread, the searches of the whole rebuild and of the first build are divided
//! among them. The parts are always timed on one.
//!
//! With `tolls`, works with a levy on passage stand on 20 segments, and divide the zones.
//!
//! The searches for cart ends and landings are timed only within the whole. For steady figures, pin
//! the process to one performance core if it has one thread, and run nothing else beside it.
//!
//! A rebuild is what a run makes from its new streets after an edit to them, with the zones grouped
//! as they were. The first build of a city, which also looks for the size of the zones, is timed
//! apart. These are left out:
//!
//! - applying the edit, and working out the state of each segment from its works and crowding;
//! - finding the places of buildings on the new streets, and giving out the facilities again;
//! - finding the levy points of the city;
//! - freeing the old tables.

#![expect(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    reason = "a benchmark reads the clock and makes threads, which the simulation itself does not"
)]

use std::error::Error;
use std::hint::black_box;
use std::num::NonZeroUsize;
use std::time::{Duration, Instant};

use tenure_core::document::{Id, ParsedDocument};
use tenure_core::geom::{Point, Rect};
use tenure_core::height_grid::HeightGrid;
use tenure_core::layers::streets::{StreetNode, StreetSegment, Streets};
use tenure_core::layers::{LAYERS, Layers};
use tenure_core::plane::Plane;
use tenure_core::random::Seed;
use tenure_core::table::Handle;
use tenure_gen::synthetic::{self, Size};
use tenure_sim::travel::{
    Alone, Band, CityNetworks, Groupings, LevyPoints, NearestFew, Network, Place, Runner,
    SegmentState, TravelTables, Way,
};

/// The rebuilds that are timed if the command doesn't say how many.
const RUNS: NonZeroUsize = NonZeroUsize::new(20).unwrap();

/// The kinds of facility that households visit.
const KINDS: usize = 15;

/// The lines of streets of which one has a canal.
const CANAL_EVERY: usize = 5;

/// The cross streets of which one has stairs, which carts can't use.
const STAIRS_EVERY: usize = 10;

/// The segments that have a toll, with `tolls`.
const TOLLS: usize = 20;

/// Runs work on a number of threads.
struct Threads(NonZeroUsize);

impl Runner for Threads {
    fn run(&self, work: &(dyn Fn() + Sync)) {
        std::thread::scope(|scope| {
            for _ in 1..self.0.get() {
                scope.spawn(work);
            }
            work();
        });
    }
}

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

/// The state of each segment by its slot, and the node of a gateway on each canal.
///
/// Every fifth line of streets has a canal in place of half its length, in the west and in the east
/// by turns, so a tenth of the nodes are on water. Streets go round the other end. Every node is
/// still on a street, since each has a cross street.
fn states(streets: &Streets, size: &Size) -> (Vec<SegmentState>, Vec<Handle<StreetNode>>) {
    // The nodes are in order along each line in turn, from the south.
    let mut number = vec![0; streets.nodes.slot_count()];
    let mut gateways = Vec::new();
    let half = size.nodes / 2;
    let canal = |line: usize| (line % CANAL_EVERY == 2).then_some(line / CANAL_EVERY % 2 * half);
    for (at, (_, node)) in streets.nodes.index().iter().enumerate() {
        number[node.slot()] = at;
        if canal(at / size.nodes) == Some(at % size.nodes) {
            gateways.push(node);
        }
    }
    let open = SegmentState {
        way: Way::Land,
        leg: 0,
        carts: true,
        works: 1000,
        carried: false,
        band: Band::Free,
    };
    let mut states = vec![open; streets.segments.slot_count()];
    let mut crossings = 0;
    for (_, segment) in streets.segments.index().iter() {
        let (_, row) = streets.segments.get(segment).expect("the index is current");
        let [from, to] = [row.from, row.to].map(|node| number[node.slot()]);
        let state = &mut states[segment.slot()];
        let line = from / size.nodes;
        if line != to / size.nodes {
            crossings += 1;
            state.carts = crossings % STAIRS_EVERY != 0;
        } else if let Some(start) = canal(line)
            && (start..start + half - 1).contains(&(from % size.nodes))
        {
            state.way = Way::Water;
        }
    }
    (states, gateways)
}

/// The places of the facilities of each kind, which are at homes spread evenly over the city.
fn facilities(city: &Layers, size: &Size, network: &Network) -> Vec<Vec<Place>> {
    let count = size.wells + size.markets;
    let homes = city.dwellings.iter();
    let homes = homes.step_by(city.dwellings.len() / count).take(count);
    let places = homes.filter_map(|home| {
        let (_, row) = city.dwellings.get(home)?;
        network.structure_place(&city.physical, row.structure)
    });
    let places: Vec<Place> = places.collect();
    let kinds = (0..KINDS).map(|kind| places.iter().skip(kind).step_by(KINDS).copied());
    kinds.map(Iterator::collect).collect()
}

/// Searches for the nearest facilities of every kind.
fn nearest(network: &Network, facilities: &[Vec<Place>], runner: &dyn Runner) -> Vec<NearestFew> {
    let kinds = facilities
        .iter()
        .map(|places| ((0..).zip(places.iter().copied()), None));
    NearestFew::of_kinds(network, kinds, runner)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let size = match args.next().as_deref() {
        None | Some("ceiling") => Size::ceiling(),
        Some("maximum") => Size::maximum(),
        Some(other) => return Err(format!("unknown size: {other}").into()),
    };
    let runs: NonZeroUsize = args.next().map_or(Ok(RUNS), |runs| runs.parse())?;
    let threads = args.next().map(|threads| threads.parse::<NonZeroUsize>());
    let threads = Threads(threads.transpose()?.unwrap_or(NonZeroUsize::MIN));
    let tolls = match args.next().as_deref() {
        None => 0,
        Some("tolls") => TOLLS,
        Some(other) => return Err(format!("unknown option: {other}").into()),
    };

    let mut document = ParsedDocument::from_files(synthetic::city(Seed(1), &size), &LAYERS)?;
    let city = Layers::load(&mut document)?;
    let streets = &city.physical.streets;
    let bounds = Rect::new(Point::new(0, 0), Point::new(size.plane, size.plane));
    let plane = &Plane::around(bounds)?;
    let ground = HeightGrid::flat(plane.extent(), 0)?;
    let (states, gateways) = states(streets, &size);
    let state = |segment: Handle<StreetSegment>| states[segment.slot()];

    let mut levies = LevyPoints::default();
    let evenly = streets
        .segments
        .iter()
        .step_by(streets.segments.len() / TOLLS);
    for segment in evenly.take(tolls) {
        levies.add_work(segment, Id::new("bridge")?);
    }

    let make_foot = || Network::foot(streets, &ground, state).with_levies(&levies);
    let make_cart = || {
        let network = Network::cart(streets, &ground, &gateways, state);
        let network = network.expect("some streets have stairs");
        network.with_levies(&levies)
    };
    let make_water = || {
        let network = Network::water(streets, &ground, &gateways, state);
        let network = network.expect("some lines have canals");
        network.with_levies(&levies)
    };
    let build = |kept: Groupings| {
        let levies = levies.clone();
        let networks = CityNetworks::new(streets, &ground, &gateways, state, levies);
        networks.tables(plane, kept, &threads)
    };
    let networks = [
        ("Foot", make_foot()),
        ("Cart", make_cart()),
        ("Water", make_water()),
    ];
    for (name, network) in &networks {
        let (nodes, segments) = (network.nodes().len(), network.segments().len());
        println!("{name} network: {nodes} nodes, {segments} segments");
    }
    let facilities = facilities(&city, &size, &networks[0].1);
    let count: usize = facilities.iter().map(Vec::len).sum();
    println!("Facilities: {count} of {KINDS} kinds");
    let kept = build(Groupings::default()).groupings();

    let mut times = Times::default();
    for _ in 0..runs.get() {
        let foot = times.time("Foot network", make_foot);
        let cart = times.time("Cart network", make_cart);
        let water = times.time("Water network", make_water);
        let foot = times.time("Foot tables", || TravelTables::new(foot, plane, kept.foot));
        times.time("Cart tables", || {
            TravelTables::carriage(cart, plane, kept.cart)
        });
        times.time("Water tables", || {
            TravelTables::carriage(water, plane, kept.water)
        });
        times.time("Nearest facilities", || {
            nearest(foot.network(), &facilities, &Alone)
        });
        times.time("Whole rebuild", || {
            let travel = build(kept);
            let nearest = nearest(travel.foot().network(), &facilities, &threads);
            (travel, nearest)
        });
        times.time("First build, without facilities", || {
            build(Groupings::default())
        });
    }
    times.print();
    Ok(())
}
