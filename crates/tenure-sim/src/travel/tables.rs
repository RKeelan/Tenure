//! The travel tables of a network, made by one search outward from the centre of each zone.
//!
//! The searches can be divided among several [`Worker`]s in any way. What a search finds goes to a
//! [`Row`] of the tables that no other search writes, or into sums of integers, so the tables are
//! the same whichever worker makes which row, and in whatever order.

use tenure_core::query::piece_length;

use super::compass::{Direction, LINES, POINTS};
use super::level::nearest;
use super::levy::{ListMaker, Lists, NO_POINTS};
use super::network::Network;
use super::search::{FAR, NO_STEP, Search};
use super::zones::{Grouping, Zones};

/// The distance in a table between two centres that no way joins.
const NO_WAY: u16 = u16::MAX;

/// The correction of a node toward a point of the compass that no centre is nearest to.
const NO_CORRECTION: i16 = i16::MIN;

/// Decimetres in whole metres, rounded to the nearest with halves up, or 65,534 if there are more.
fn metres(decimetres: u32) -> u16 {
    let metres = nearest(decimetres.into(), 10);
    u16::try_from(metres).map_or(NO_WAY - 1, |metres| metres.min(NO_WAY - 1))
}

/// Some ways between nodes and centres near them, summed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Detour {
    /// The straight lines.
    pub straight: u64,
    /// The level distances of the ways.
    pub level: u64,
    /// The measured lengths of the ways.
    pub length: u64,
}

impl Detour {
    pub fn plus(self, other: Self) -> Self {
        Self {
            straight: self.straight + other.straight,
            level: self.level + other.level,
            length: self.length + other.length,
        }
    }
}

/// Where the distances of the near table are. It is empty if each node is a zone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct NearPlaces {
    /// For each zone travelled to and each of the zones near it, where the distances start of the
    /// nodes of the second.
    starts: Vec<Vec<u32>>,
    /// The position of each node among those of its zone.
    positions: Vec<u32>,
}

impl NearPlaces {
    /// The places for the nodes of `zones`, and how many there are.
    fn new(zones: &Zones, nodes: usize) -> (Self, usize) {
        let mut sizes = vec![0; zones.count()];
        let positions = (0..nodes as u32).map(|node| {
            let Some(zone) = zones.of(node) else {
                return 0;
            };
            let size = &mut sizes[usize::from(zone)];
            *size += 1;
            *size - 1
        });
        let positions = positions.collect();
        let mut end = 0;
        let mut start = |zone: &u16| {
            let start = end;
            end += sizes[usize::from(*zone)];
            start
        };
        let starts = zones.near.iter();
        let starts = starts.map(|near| near.iter().map(&mut start).collect());
        let starts = starts.collect();
        (Self { starts, positions }, end as usize)
    }

    /// Where the row of a zone travelled to starts, of the `whole` near table.
    fn row(&self, to: usize, whole: usize) -> usize {
        self.starts
            .get(to)
            .map_or(whole, |starts| starts[0] as usize)
    }
}

/// The travel tables of a network.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Tables {
    pub zones: Zones,
    /// By the zone travelled to and then the zone travelled from, the level distance between their
    /// centres, in metres.
    distance: Vec<u16>,
    /// The same for the measured length of the way that the next steps give, in metres.
    length: Vec<u16>,
    /// The same for the levy points on that way, as the number of their list. It is empty if the
    /// network has none.
    levies: Vec<u32>,
    lists: Lists,
    /// By the zone travelled to and then the node, the next arm of the node on the way.
    next: Vec<u8>,
    /// For each node and point of the compass, how much farther it is to go from the node than from
    /// its zone's centre, in metres, or `NO_CORRECTION`. It is empty if each node is a zone.
    corrections: Vec<[i16; POINTS]>,
    /// By the zone travelled to, then the zones near it and then the nodes of each of those, the
    /// level distance from the node to the zone's centre, in metres. It is empty if each node is a
    /// zone.
    near: Vec<u16>,
    near_places: NearPlaces,
    /// For each zone, the ways from its nodes to the centres of the zones near it, by the line of
    /// the compass nearest to the straight line. It is empty if each node is a zone.
    detours: Vec<[Detour; LINES]>,
    /// Those of every zone.
    whole: [Detour; LINES],
}

impl Tables {
    /// Makes the tables of `network` for `zones`.
    pub fn new(network: &Network, zones: Zones) -> Self {
        Self::by(Search::of(network), network, zones)
    }

    /// The same, made by a search of the network.
    pub fn by(search: Search, network: &Network, zones: Zones) -> Self {
        let mut making = Making::new(network, zones);
        let (plan, rows) = making.split();
        let mut worker = Worker::new(plan, search);
        rows.into_iter().for_each(|row| worker.make(row));
        let sums = worker.finish();
        making.finish([sums])
    }

    /// The level distance and the measured length between the centres of two zones, in metres, if
    /// there is a way.
    pub fn between(&self, from: u16, to: u16) -> Option<(u16, u16)> {
        let at = usize::from(to) * self.zones.count() + usize::from(from);
        (self.distance[at] != NO_WAY).then(|| (self.distance[at], self.length[at]))
    }

    /// The levy points on the way between the centres of two zones, in order.
    pub fn levies(&self, from: u16, to: u16) -> Vec<u32> {
        let at = usize::from(to) * self.zones.count() + usize::from(from);
        let list = self.levies.get(at).copied().unwrap_or(NO_POINTS);
        self.lists.points(list).collect()
    }

    /// The position among the arms of `node` of the next on the way to the centre of `to`, if there
    /// is a way and `node` isn't the centre.
    pub fn next(&self, node: u32, to: u16) -> Option<usize> {
        let nodes = self.next.len() / self.zones.count();
        let step = self.next[usize::from(to) * nodes + node as usize];
        (step != NO_STEP).then_some(step.into())
    }

    /// How much farther it is to go toward `point` of the compass from a node than from its zone's
    /// centre, in metres, if there are zones that way which are neither near nor out of reach.
    pub fn correction(&self, node: u32, point: usize) -> Option<i16> {
        let correction = self.corrections[node as usize][point];
        (correction != NO_CORRECTION).then_some(correction)
    }

    /// The level distance from a node to the centre of `zone` in metres, if that is the node's own
    /// zone or touches it.
    pub fn near(&self, node: u32, zone: u16) -> Option<u16> {
        let position = self.zones.near_position(zone, self.zones.of(node)?)?;
        let start = self.near_places.starts[usize::from(zone)][position];
        Some(self.near[(start + self.near_places.positions[node as usize]) as usize])
    }

    /// The ways from the nodes of two zones, or of one, to the centres near them along a line of the
    /// compass. If there are none, it is their ways along every line, or else those of the whole
    /// network along this one.
    pub fn detour(&self, zones: [u16; 2], line: usize) -> Detour {
        let count = if zones[0] == zones[1] { 1 } else { 2 };
        let detours = zones[..count]
            .iter()
            .map(|&zone| &self.detours[usize::from(zone)]);
        let along = detours.clone().map(|lines| lines[line]);
        let along = along.fold(Detour::default(), Detour::plus);
        if along.straight != 0 {
            return along;
        }
        let every = detours.flatten().copied();
        let every = every.fold(Detour::default(), Detour::plus);
        if every.straight != 0 {
            every
        } else {
            self.whole[line]
        }
    }
}

/// The tables of a network while they are made.
pub(super) struct Making<'n> {
    network: &'n Network,
    tables: Tables,
}

/// What every search for the tables of a network reads.
#[derive(Clone, Copy)]
pub(super) struct Plan<'t> {
    pub network: &'t Network,
    zones: &'t Zones,
    near_places: &'t NearPlaces,
}

/// The parts of the tables that the search outward from the centre of one zone fills.
pub(super) struct Row<'t> {
    /// The zone.
    to: u16,
    distance: &'t mut [u16],
    length: &'t mut [u16],
    next: &'t mut [u8],
    near: &'t mut [u16],
}

impl<'n> Making<'n> {
    /// Makes room for the tables.
    pub fn new(network: &'n Network, zones: Zones) -> Self {
        let (nodes, count) = (network.nodes().len(), zones.count());
        let (near_places, near) = if zones.grouping == Grouping::Nodes {
            Default::default()
        } else {
            NearPlaces::new(&zones, nodes)
        };
        let tables = Tables {
            distance: vec![NO_WAY; count * count],
            length: vec![0; count * count],
            levies: Vec::new(),
            lists: Lists::default(),
            next: vec![NO_STEP; count * nodes],
            corrections: Vec::new(),
            near: vec![0; near],
            near_places,
            detours: Vec::new(),
            whole: [Detour::default(); LINES],
            zones,
        };
        Self { network, tables }
    }

    /// What the searches read, and the rows that they are to fill, one for each zone.
    pub fn split(&mut self) -> (Plan<'_>, Vec<Row<'_>>) {
        let tables = &mut self.tables;
        let plan = Plan {
            network: self.network,
            zones: &tables.zones,
            near_places: &tables.near_places,
        };
        let (count, nodes) = (plan.zones.count(), self.network.nodes().len());
        // A network without nodes has no zones, and no rows either.
        let distances = tables.distance.chunks_mut(count.max(1));
        let lengths = tables.length.chunks_mut(count.max(1));
        let steps = tables.next.chunks_mut(nodes.max(1));
        let whole = tables.near.len();
        let mut rest = &mut tables.near[..];
        let rows = distances.zip(lengths).zip(steps).enumerate();
        let rows = rows.map(|(to, ((distance, length), next))| {
            let places = plan.near_places;
            let size = places.row(to + 1, whole) - places.row(to, whole);
            let (near, others) = std::mem::take(&mut rest).split_at_mut(size);
            rest = others;
            Row {
                to: to as u16,
                distance,
                length,
                next,
                near,
            }
        });
        (plan, rows.collect())
    }

    /// The tables, once every row is made, given the sums of every worker.
    pub fn finish(self, sums: impl IntoIterator<Item = Option<Sums>>) -> Tables {
        let Self {
            network,
            mut tables,
        } = self;
        if let Some(sums) = sums.into_iter().flatten().reduce(Sums::plus) {
            sums.finish(&mut tables);
        }
        if !network.tolls().is_empty() {
            tables.list_levies(network);
        }
        tables
    }
}

impl Tables {
    /// Lists the levy points on the way between each two centres. The lists are numbered as they
    /// are made, so they are made in the order of the zones.
    fn list_levies(&mut self, network: &Network) {
        let (nodes, count) = (network.nodes().len(), self.zones.count());
        self.levies = vec![NO_POINTS; count * count];
        let mut lists = ListMaker::new(network);
        for to in 0..count {
            let next = &self.next[to * nodes..(to + 1) * nodes];
            lists.start();
            for (from, &centre) in self.zones.centres.iter().enumerate() {
                let at = to * count + from;
                if self.distance[at] != NO_WAY {
                    self.levies[at] = lists.follow(next, centre);
                }
            }
        }
        self.lists = lists.finish();
    }
}

/// Makes some of the rows of the tables of a network, one after another.
pub(super) struct Worker<'t> {
    plan: Plan<'t>,
    search: Search,
    /// There are none if each node is a zone.
    sums: Option<Sums>,
}

impl<'t> Worker<'t> {
    pub fn new(plan: Plan<'t>, search: Search) -> Self {
        let sums = plan.zones.grouping != Grouping::Nodes;
        Self {
            plan,
            search,
            sums: sums.then(|| Sums::new(plan)),
        }
    }

    pub fn make(&mut self, row: Row<'_>) {
        let zones = self.plan.zones;
        let centre = zones.centres[usize::from(row.to)];
        let search = &mut self.search;
        search.run(self.plan.network, centre, row.next);
        for (from, &centre) in zones.centres.iter().enumerate() {
            let centre = centre as usize;
            if search.level[centre] != FAR {
                row.distance[from] = metres(search.level[centre]);
                row.length[from] = metres(search.length[centre]);
            }
        }
        if let Some(sums) = &mut self.sums {
            sums.add(self.plan, search, row.to, row.near);
        }
    }

    /// The sums over the rows that it made.
    pub fn finish(self) -> Option<Sums> {
        self.sums
    }
}

/// The sums over some searches from which the corrections and the detours are worked out.
pub(super) struct Sums {
    /// For each point of the compass and then each node, the sum of what is averaged, in decimetres.
    corrections: Vec<i64>,
    /// For each zone and point, how many zones the averages are over.
    counts: Vec<[i64; POINTS]>,
    /// The detours of each zone.
    detours: Vec<[Detour; LINES]>,
}

/// What the search from one centre gives the nodes of a zone.
#[derive(Clone, Copy)]
enum Gives {
    Nothing,
    /// Their distances, which start at a position in the near row.
    Near(usize),
    /// A part of the correction toward a point, whose sums start at the first number, given the
    /// distance of their own centre.
    Correction(usize, u32),
}

impl Sums {
    fn new(plan: Plan<'_>) -> Self {
        let (nodes, zones) = (plan.network.nodes().len(), plan.zones.count());
        Self {
            corrections: vec![0; POINTS * nodes],
            counts: vec![[0; POINTS]; zones],
            detours: vec![[Detour::default(); LINES]; zones],
        }
    }

    /// The sums over the searches of both.
    pub fn plus(mut self, other: Self) -> Self {
        let sums = self.corrections.iter_mut().zip(other.corrections);
        sums.for_each(|(sum, other)| *sum += other);
        let counts = self.counts.iter_mut().flatten();
        let counts = counts.zip(other.counts.into_iter().flatten());
        counts.for_each(|(count, other)| *count += other);
        let detours = self.detours.iter_mut().flatten();
        let detours = detours.zip(other.detours.into_iter().flatten());
        detours.for_each(|(detour, other)| *detour = detour.plus(other));
        self
    }

    /// Adds what the search outward from the centre of `to` found, and fills its row of the near
    /// table.
    fn add(&mut self, plan: Plan<'_>, search: &Search, to: u16, near: &mut [u16]) {
        let (zones, places) = (plan.zones, plan.near_places);
        let nodes = plan.network.nodes();
        let place = |zone: u16| nodes[zones.centres[usize::from(zone)] as usize].at;
        let starts = &places.starts[usize::from(to)];
        let gives: Vec<Gives> = (0..zones.count() as u16)
            .map(|zone| {
                let centre = search.level[zones.centres[usize::from(zone)] as usize];
                if let Some(position) = zones.near_position(to, zone) {
                    Gives::Near((starts[position] - starts[0]) as usize)
                } else if centre == FAR {
                    Gives::Nothing
                } else {
                    let point = Direction::new(place(zone), place(to)).nearest();
                    self.counts[usize::from(zone)][point] += 1;
                    Gives::Correction(point * nodes.len(), centre)
                }
            })
            .collect();
        for (index, (node, &level)) in nodes.iter().zip(&search.level).enumerate() {
            let Some(zone) = zones.of(index as u32) else {
                continue;
            };
            match gives[usize::from(zone)] {
                Gives::Nothing => {}
                Gives::Near(start) => {
                    near[start + places.positions[index] as usize] = metres(level);
                    if level != FAR {
                        let line = Direction::new(node.at, place(to)).nearest() % LINES;
                        let detour = &mut self.detours[usize::from(zone)][line];
                        *detour = detour.plus(Detour {
                            straight: piece_length(node.at, place(to)),
                            level: level.into(),
                            length: search.length[index].into(),
                        });
                    }
                }
                Gives::Correction(start, centre) => {
                    self.corrections[start + index] += i64::from(level) - i64::from(centre);
                }
            }
        }
    }

    /// Averages the corrections, and puts them and the detours in the tables.
    fn finish(self, tables: &mut Tables) {
        let nodes = tables.near_places.positions.len();
        let mut corrections = Vec::with_capacity(nodes);
        for node in 0..nodes {
            let Some(zone) = tables.zones.of(node as u32) else {
                corrections.push([NO_CORRECTION; POINTS]);
                continue;
            };
            corrections.push(std::array::from_fn(|point| {
                let count = self.counts[usize::from(zone)][point];
                if count == 0 {
                    return NO_CORRECTION;
                }
                let sum = self.corrections[point * nodes + node];
                let metres = (2 * sum + 10 * count).div_euclid(20 * count);
                metres.clamp((NO_CORRECTION + 1).into(), i16::MAX.into()) as i16
            }));
        }
        tables.corrections = corrections;
        for detours in &self.detours {
            for (whole, &detour) in tables.whole.iter_mut().zip(detours) {
                *whole = whole.plus(detour);
            }
        }
        tables.detours = self.detours;
    }
}
