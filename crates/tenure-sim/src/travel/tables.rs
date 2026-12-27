//! The travel tables of a network, made by one search outward from the centre of each zone.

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
    /// For each node, the level distance to the centres of the zones near its own, in metres. It is
    /// empty if each node is a zone.
    near: Vec<u16>,
    /// Where each node's distances start among `near`.
    near_starts: Vec<u32>,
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
    pub fn by(mut search: Search, network: &Network, zones: Zones) -> Self {
        let (nodes, count) = (network.nodes().len(), zones.count());
        let mut tables = Self {
            distance: vec![NO_WAY; count * count],
            length: vec![0; count * count],
            levies: Vec::new(),
            lists: Lists::default(),
            next: vec![NO_STEP; count * nodes],
            corrections: Vec::new(),
            near: Vec::new(),
            near_starts: Vec::new(),
            detours: Vec::new(),
            whole: [Detour::default(); LINES],
            zones,
        };
        let mut ends = (tables.zones.grouping != Grouping::Nodes).then(|| Ends::new(&mut tables));
        let mut lists = (!network.tolls().is_empty()).then(|| ListMaker::new(network));
        if lists.is_some() {
            tables.levies = vec![NO_POINTS; count * count];
        }
        for to in 0..count {
            let next = &mut tables.next[to * nodes..(to + 1) * nodes];
            search.run(network, tables.zones.centres[to], next);
            for (from, &centre) in tables.zones.centres.iter().enumerate() {
                let centre = centre as usize;
                if search.level[centre] != FAR {
                    let at = to * count + from;
                    tables.distance[at] = metres(search.level[centre]);
                    tables.length[at] = metres(search.length[centre]);
                }
            }
            if let Some(lists) = &mut lists {
                lists.start();
                for (from, &centre) in tables.zones.centres.iter().enumerate() {
                    if search.level[centre as usize] != FAR {
                        tables.levies[to * count + from] = lists.follow(next, centre);
                    }
                }
            }
            if let Some(ends) = &mut ends {
                ends.add(network, &mut tables, &search, to as u16);
            }
        }
        if let Some(ends) = ends {
            ends.finish(&mut tables);
        }
        if let Some(lists) = lists {
            tables.lists = lists.finish();
        }
        tables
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
        let position = self.zones.near_position(self.zones.of(node)?, zone)?;
        Some(self.near[self.near_starts[node as usize] as usize + position])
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

/// The corrections while the searches are made.
struct Ends {
    /// For each point of the compass and then each node, the sum of what is averaged, in decimetres.
    sums: Vec<i64>,
    /// For each zone and point, how many zones the averages are over.
    counts: Vec<[i64; POINTS]>,
}

/// What the search from one centre gives the nodes of a zone.
#[derive(Clone, Copy)]
enum Gives {
    Nothing,
    /// The distance at a position among the zones near theirs.
    Near(usize),
    /// A part of the correction toward a point, whose sums start at the first number, given the
    /// distance of their own centre.
    Correction(usize, u32),
}

impl Ends {
    /// Makes room in the tables.
    fn new(tables: &mut Tables) -> Self {
        let zones = &tables.zones;
        let nodes = tables.next.len() / zones.count().max(1);
        let mut size = 0;
        for node in 0..nodes {
            tables.near_starts.push(size);
            let zone = zones.of(node as u32);
            size += zone.map_or(0, |zone| zones.near[usize::from(zone)].len() as u32);
        }
        tables.near = vec![0; size as usize];
        tables.detours = vec![[Detour::default(); LINES]; zones.count()];
        Self {
            sums: vec![0; POINTS * nodes],
            counts: vec![[0; POINTS]; zones.count()],
        }
    }

    /// Adds what the search outward from the centre of `to` found.
    fn add(&mut self, network: &Network, tables: &mut Tables, search: &Search, to: u16) {
        let zones = &tables.zones;
        let nodes = network.nodes();
        let place = |zone: u16| nodes[zones.centres[usize::from(zone)] as usize].at;
        let gives: Vec<Gives> = (0..zones.count() as u16)
            .map(|zone| {
                let centre = search.level[zones.centres[usize::from(zone)] as usize];
                if let Some(position) = zones.near_position(zone, to) {
                    Gives::Near(position)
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
                Gives::Near(position) => {
                    let at = tables.near_starts[index] as usize + position;
                    tables.near[at] = metres(level);
                    if level != FAR {
                        let line = Direction::new(node.at, place(to)).nearest() % LINES;
                        let detour = &mut tables.detours[usize::from(zone)][line];
                        *detour = detour.plus(Detour {
                            straight: piece_length(node.at, place(to)),
                            level: level.into(),
                            length: search.length[index].into(),
                        });
                    }
                }
                Gives::Correction(start, centre) => {
                    self.sums[start + index] += i64::from(level) - i64::from(centre);
                }
            }
        }
    }

    /// Averages the corrections.
    fn finish(self, tables: &mut Tables) {
        let nodes = tables.near_starts.len();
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
                let sum = self.sums[point * nodes + node];
                let metres = (2 * sum + 10 * count).div_euclid(20 * count);
                metres.clamp((NO_CORRECTION + 1).into(), i16::MAX.into()) as i16
            }));
        }
        tables.corrections = corrections;
        for detours in &tables.detours {
            for (whole, &detour) in tables.whole.iter_mut().zip(detours) {
                *whole = whole.plus(detour);
            }
        }
    }
}
