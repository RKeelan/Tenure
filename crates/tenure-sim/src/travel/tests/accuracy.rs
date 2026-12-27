//! How near the estimates of trips are to the shortest ways, on the synthetic city.

use tenure_core::layers::establishments::Premises;
use tenure_core::layers::terrain::{SpotHeight, Terrain};
use tenure_core::layers::{LAYERS, Layers};
use tenure_core::random::{Purpose, Seed, Stream};
use tenure_core::table::Handle;
use tenure_gen::synthetic::{self, Size};

use super::super::search::Search;
use super::super::trip::Rule;
use super::*;

/// The pairs of places drawn for a test.
const PAIRS: usize = 100_000;

/// A minute's walk at 5,000 m an hour, in decimetres.
const MINUTE: u64 = 833;

/// The draws of pairs of places, and those of what makes the streets of a city uneven.
const PLACES: Purpose = Purpose(1);
const STREETS: Purpose = Purpose(2);

/// The largest error of some estimates, in decimetres, and the trip that it is of.
type Worst = (u64, String);

/// What makes the streets of a synthetic city uneven. They are lines from west to east and cross
/// streets between them. Every fifth line is paved, a third of the cross streets, drawn at random,
/// are slow, and of those in the middle of the city only one is open, as the only bridge between
/// two halves.
struct Uneven {
    seed: Seed,
    paved: usize,
    /// The bridge, by the number of its node on its line.
    bridge: usize,
    /// The middle of a hill, which is within the town.
    hill: Point,
}

impl Uneven {
    fn new(seed: Seed, size: &Size) -> Self {
        let mut draws = Stream::new(seed, 0, 0, STREETS);
        let mut draw = |bound: usize| draws.below(bound as u64) as usize;
        Self {
            seed,
            paved: draw(5),
            // Within the quarter of the nodes in the middle, all of which have cross streets.
            bridge: 3 * size.nodes / 8 + draw(size.nodes / 4),
            hill: Point::new(45_000 + draw(10_000) as i32, 48_000 + draw(4_000) as i32),
        }
    }

    /// The state of a segment of the city of `size`.
    fn state(
        &self,
        city: &PhysicalLayers,
        size: &Size,
        segment: Handle<StreetSegment>,
    ) -> SegmentState {
        let (_, row) = city.streets.segments.get(segment).unwrap();
        // The nodes are numbered along each line in turn, from the south.
        let number = |node| {
            let name = city.streets.nodes.id(node).unwrap().to_string();
            let digits = name.rsplit('-').next().unwrap();
            digits.parse::<usize>().unwrap()
        };
        let (from, to) = (number(row.from), number(row.to));
        let (line, node) = (from / size.nodes, from % size.nodes);
        if line == to / size.nodes {
            let works = if line % 5 == self.paved { 800 } else { 1000 };
            return SegmentState { works, ..OPEN };
        }
        // Every second node has a cross street.
        if line == size.lines / 2 && node / 2 != self.bridge / 2 {
            return SegmentState {
                way: Way::Closed,
                ..OPEN
            };
        }
        let slow = Stream::new(self.seed, from as u64 + 1, 0, STREETS).below(3) == 0;
        let works = if slow { 1500 } else { 1000 };
        SegmentState { works, ..OPEN }
    }

    /// Level ground, but for the hill, 60 m high, which rises by 12%.
    fn heights(&self) -> HeightGrid {
        let spot = |x, y, height| SpotHeight {
            at: Point::new(x, y),
            height,
        };
        let Point { x, y } = self.hill;
        let foot = [(x - 5000, y), (x + 5000, y), (x, y - 5000), (x, y + 5000)];
        let corners = [(0, 0), (0, 100_000), (100_000, 0), (100_000, 100_000)];
        let level = foot.into_iter().chain(corners);
        let mut spot_heights: Vec<_> = level.map(|(x, y)| spot(x, y, 0)).collect();
        spot_heights.push(spot(x, y, 6000));
        let terrain = Terrain {
            spot_heights,
            ..Terrain::default()
        };
        HeightGrid::bake(plane().bounds(), &terrain).unwrap()
    }
}

/// A city's travel tables, homes, and workplaces and markets.
struct Town {
    seed: Seed,
    travel: TravelTables,
    homes: Vec<Place>,
    works: Vec<Place>,
}

impl Town {
    fn new(seed: Seed, city: &Layers, network: Network) -> Self {
        let physical = &city.physical;
        let homes = homes(city, &network);
        let works = city.establishments.iter().map(|establishment| {
            let (_, row) = city.establishments.get(establishment).unwrap();
            let place = match row.premises {
                Premises::Structure(structure) => network.structure_place(physical, structure),
                Premises::Parcel(parcel) => network.parcel_place(physical, parcel),
            };
            place.unwrap()
        });
        let works = works.collect();
        Self {
            seed,
            travel: TravelTables::new(network, &plane(), None),
            homes,
            works,
        }
    }

    /// Pairs of a home and a workplace or market that are drawn at random and that `wanted` takes.
    fn pairs(&self, stream: u64, wanted: impl Fn(&Place, &Place) -> bool) -> Vec<(Place, Place)> {
        let mut draws = Stream::new(self.seed, stream, 0, PLACES);
        let mut one = |of: &[Place]| of[draws.below(of.len() as u64) as usize];
        let mut pairs = Vec::with_capacity(PAIRS);
        while pairs.len() < PAIRS {
            let pair = (one(&self.homes), one(&self.works));
            if wanted(&pair.0, &pair.1) {
                pairs.push(pair);
            }
        }
        pairs
    }

    fn ends(&self, place: &Place) -> [End; 2] {
        self.travel.network().ends(place).unwrap()
    }

    /// The level distance and the measured length of the shortest way between each pair, in
    /// decimetres, by a search from each node that the ways start at.
    fn exact(&self, pairs: &[(Place, Place)]) -> Vec<(u64, u64)> {
        let network = self.travel.network();
        let mut starts = Vec::with_capacity(2 * pairs.len());
        let mut best = Vec::with_capacity(pairs.len());
        for (index, (from, to)) in pairs.iter().enumerate() {
            let (a, b) = (self.ends(from), self.ends(to));
            starts.extend(a.map(|end| (end.node, index, end)));
            // Two places on one segment may have it as their shortest way.
            let along: (u64, u64) = match (from.site, to.site) {
                (Site::Segment(from, _), Site::Segment(to, _)) if from == to => (
                    a[0].level.abs_diff(b[0].level).into(),
                    a[0].length.abs_diff(b[0].length).into(),
                ),
                _ => (u64::MAX, u64::MAX),
            };
            best.push(along);
        }
        starts.sort_unstable_by_key(|&(node, index, _)| (node, index));
        let mut search = Search::new(network.nodes().len());
        let mut unused = vec![0; network.nodes().len()];
        let sum = |a: u32, b: u32, c: u32| u64::from(a) + u64::from(b) + u64::from(c);
        for group in starts.chunk_by(|a, b| a.0 == b.0) {
            search.run(network, group[0].0, &mut unused);
            for (_, index, start) in group {
                for end in self.ends(&pairs[*index].1) {
                    let node = end.node as usize;
                    let way = (
                        sum(start.level, search.level[node], end.level),
                        sum(start.length, search.length[node], end.length),
                    );
                    best[*index] = way.min(best[*index]);
                }
            }
        }
        best
    }

    /// Whether enough of the estimates of the trips of `pairs` are within a tenth of the exact
    /// distance or a minute's walk. It prints their shares and the largest errors. The least shares,
    /// in hundredths, are for level distances and for lengths.
    fn check(&self, what: &str, least: [usize; 2], pairs: &[(Place, Place)]) -> bool {
        let (mut within, mut lengths_within) = (0, 0);
        let (mut worst, mut worst_length) = (Worst::default(), Worst::default());
        for ((from, to), exact) in pairs.iter().zip(self.exact(pairs)) {
            let trip = self.travel.trip(from, to).unwrap();
            // The estimates include how far the places are from the street.
            let aside = u64::from(from.aside) + u64::from(to.aside);
            let compare = |estimate: u64, exact: u64, worst: &mut Worst| {
                let error = (10 * estimate).abs_diff(exact);
                if error > worst.0 {
                    let ends = format!("{:?} to {:?}", from.at, to.at);
                    *worst = (error, format!("{estimate} m for {} m, {ends}", exact / 10));
                }
                usize::from(error <= MINUTE.max(exact / 10))
            };
            within += compare(trip.level, exact.0 + aside, &mut worst);
            lengths_within += compare(trip.length, exact.1 + aside, &mut worst_length);
        }
        let share = |within: usize| 100.0 * within as f64 / pairs.len() as f64;
        let report = format!(
            "{what}: {:.2}% within the limits, the worst {}; of lengths, {:.2}%, the worst {}",
            share(within),
            worst.1,
            share(lengths_within),
            worst_length.1
        );
        println!("{report}");
        let enough = |within: usize, least: usize| 100 * within >= least * pairs.len();
        enough(within, least[0]) && enough(lengths_within, least[1])
    }

    /// Checks trips between zones that are the same or touch, and all others apart from those along
    /// one segment.
    fn check_all(&self, what: &str, least: [usize; 2]) -> bool {
        let rule =
            |from: &Place, to: &Place| self.travel.rule(from, to, &self.ends(from), &self.ends(to));
        let near = self.pairs(1, |from, to| matches!(rule(from, to), Some(Rule::Near(..))));
        let near = self.check(&format!("Near trips on {what} streets"), least, &near);
        let far = self.pairs(2, |from, to| matches!(rule(from, to), Some(Rule::Far(..))));
        self.check(&format!("Far trips on {what} streets"), least, &far) && near
    }
}

/// The places of a city's homes.
pub(super) fn homes(city: &Layers, network: &Network) -> Vec<Place> {
    let homes = city.dwellings.iter().map(|dwelling| {
        let (_, row) = city.dwellings.get(dwelling).unwrap();
        let place = network.structure_place(&city.physical, row.structure);
        place.unwrap()
    });
    homes.collect()
}

/// A city of `size`, and its foot network on level, even streets, and on uneven ones.
pub(super) fn city(seed: Seed, size: &Size) -> (Layers, [Network; 2]) {
    let files = synthetic::city(seed, size);
    let mut document = ParsedDocument::from_files(files, &LAYERS).unwrap();
    let city = Layers::load(&mut document).unwrap();
    let streets = &city.physical.streets;

    let even = Network::foot(streets, &level_ground(), |_| OPEN);
    let uneven = Uneven::new(seed, size);
    let state = |segment| uneven.state(&city.physical, size, segment);
    let uneven = Network::foot(streets, &uneven.heights(), state);
    (city, [even, uneven])
}

/// Checks the trips in a city of `size` on level, even streets, and on uneven ones.
fn check(seed: Seed, size: &Size) {
    let (city, [even, uneven]) = city(seed, size);
    let even = Town::new(seed, &city, even).check_all("even", [95, 95]);
    let uneven = Town::new(seed, &city, uneven).check_all("uneven", [95, 90]);
    assert!(even && uneven, "too few estimates are within the limits");
}

#[test]
fn trips_in_a_tenth_of_the_largest_city_are_near_the_shortest_ways() {
    check(Seed(1), &Size::tenth());
}

#[test]
fn trips_with_another_seed_are_near_the_shortest_ways() {
    check(Seed(2), &Size::tenth());
}

#[test]
#[ignore = "a city at the design's ceiling, for the nightly run"]
fn trips_in_the_largest_city_are_near_the_shortest_ways() {
    check(Seed(1), &Size::ceiling());
}

#[test]
#[ignore = "a city at the design's ceiling, for the nightly run"]
fn trips_in_the_largest_city_with_another_seed_are_near_the_shortest_ways() {
    check(Seed(2), &Size::ceiling());
}
