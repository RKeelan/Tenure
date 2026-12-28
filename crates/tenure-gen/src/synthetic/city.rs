//! The document of a synthetic city: a town of regular blocks among fields, on a street graph most
//! of whose junctions have three arms, and the rural units round it.
//!
//! The streets are lines from west to east, with cross streets between neighbouring lines at every
//! second node, staggered as the joints of brickwork are. That gives half as many segments again as
//! there are nodes, and a few cross streets more make it exactly so.

use std::ops::Range;

use tenure_core::document::{DocumentWriter, Feature, Id, Layer, Status};
use tenure_core::geom::Point;
use tenure_core::layers::actors::{Actor, ActorRecord};
use tenure_core::layers::cadastre::{CityBlock, CityBlockRecord, Parcel, ParcelRecord};
use tenure_core::layers::districts::{District, DistrictRecord};
use tenure_core::layers::dwellings::{Dwelling, DwellingRecord};
use tenure_core::layers::establishments::{Establishment, EstablishmentRecord};
use tenure_core::layers::holdings::{Holding, HoldingRecord};
use tenure_core::layers::position::{Position, Side, Span};
use tenure_core::layers::region::{
    Gateway, GatewayRecord, LandArea, Route, RouteLeg, RouteLegRecord, RouteRecord, RuralUnit,
    RuralUnitRecord,
};
use tenure_core::layers::streets::{
    StreetNode, StreetNodeRecord, StreetSegment, StreetSegmentRecord,
};
use tenure_core::layers::structures::{Structure, StructureRecord};
use tenure_core::layers::terrain::{SpotHeightLayer, SpotHeightRecord};
use tenure_core::layers::water::{Water, WaterRecord};
use tenure_core::random::{Purpose, Seed, Stream, text_key};

use super::Files;
use super::ruleset::{BUILDING_TYPES, HOMES, HOUSE, LOFT, TRADES, workshop};

/// The draws of a city's details.
const CITY: Purpose = Purpose(1001);

/// The parcels of a block, in two rows back to back.
const LOTS: usize = 10;
const LOTS_IN_ROW: i32 = 5;

/// The width of a line of streets and of a cross street, in decimetres, as those that follow are.
const LINE_WIDTH: i32 = 80;
const CROSS_WIDTH: i32 = 60;
/// The distance in the town between nodes along a line, and between lines.
const NODE_SPACING: i32 = 250;
const LINE_SPACING: i32 = 600;
/// The space between a building and the street and sides of its parcel, and how deep it is.
const SETBACK: i32 = 5;
const BUILDING_DEPTH: i32 = 120;
/// The distance of a well from the street.
const WELL_DEPTH: i32 = 200;
/// The least width and depth that the lots of a field are given.
const LEAST_LOT: i32 = 20;
/// The height of a storey, in centimetres.
const STOREY: u32 = 280;

/// The rural units that share a lord and the road that brings them to a gateway.
const UNITS_TO_ROAD: usize = 100;
/// One home in so many is held freehold, and the rest are leased.
const HOMES_TO_FREEHOLD: usize = 4;
/// The spot heights along each side of the plane.
const SPOT_HEIGHTS: i32 = 11;

/// How much of everything a synthetic city has.
///
/// The city has `lines × nodes` nodes and half as many segments again. Each town block has ten
/// parcels, each with a building; every third building has a second dwelling, and every third a
/// workshop. Three homes in four are leased from a lord, who holds the parcel. Each of the other
/// blocks is a field of ten parcels, but for one that is not divided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Size {
    /// The lines of streets from west to east.
    pub lines: usize,
    /// The nodes on each line, an even number.
    pub nodes: usize,
    /// The rows of town blocks, each between two lines.
    pub town_rows: usize,
    /// The town blocks in each row.
    pub town_columns: usize,
    /// The wells, at most one for each town block.
    pub wells: usize,
    /// The markets, at most one for each town block. Each is an establishment and an open ground.
    pub markets: usize,
    /// The rural units, at least one.
    pub rural_units: usize,
    /// The length of each side of the city plane, in decimetres.
    pub plane: i32,
}

impl Size {
    /// The ceiling of the design: 60,000 buildings with 80,000 dwellings on 100,000 parcels, 20,000
    /// workshops, 3,000 wells and markets, 20,000 nodes and 30,000 segments, and 10,000 rural
    /// units, on a plane 10 km on a side.
    #[must_use]
    pub fn ceiling() -> Self {
        Self {
            lines: 100,
            nodes: 200,
            town_rows: 75,
            town_columns: 80,
            wells: 2_900,
            markets: 100,
            rural_units: 10_000,
            plane: 100_000,
        }
    }

    /// The supported maximum of the design: four times everything in [`Size::ceiling`], on a plane
    /// of the same size.
    #[must_use]
    pub fn maximum() -> Self {
        Self {
            lines: 200,
            nodes: 400,
            town_rows: 150,
            town_columns: 160,
            wells: 11_600,
            markets: 400,
            rural_units: 40_000,
            plane: 100_000,
        }
    }

    /// A tenth of everything in [`Size::ceiling`], on a plane of the same size.
    #[must_use]
    pub fn tenth() -> Self {
        Self {
            lines: 20,
            nodes: 100,
            town_rows: 15,
            town_columns: 40,
            wells: 290,
            markets: 10,
            rural_units: 1_000,
            plane: 100_000,
        }
    }

    /// The gaps between lines, and the columns of blocks in each, that the town takes up: those in
    /// the middle.
    fn town(&self) -> (Range<usize>, Range<usize>) {
        let middle = |of: usize, count: usize| {
            let first = of.saturating_sub(count) / 2;
            assert!(
                count > 0 && first > 0 && first + count < of,
                "a town of {count} blocks across has no fields round it among {of}"
            );
            first..first + count
        };
        assert!(
            self.nodes.is_multiple_of(2),
            "a line has an even number of nodes"
        );
        (
            middle(self.lines - 1, self.town_rows),
            middle(self.nodes / 2, self.town_columns),
        )
    }
}

/// The files of the document of a city of `size`, for `seed`, whose ruleset is that of
/// [`ruleset`](super::ruleset()) for any seed. The same seed and size always give the same bytes.
///
/// # Panics
///
/// If the size breaks a rule of [`Size`], leaves no fields on some side of the town, or has a plane
/// too small for the town or for the streets and lots of the fields.
#[must_use]
pub fn city(seed: Seed, size: &Size) -> Files {
    let town = size.town_rows * size.town_columns;
    assert!(
        size.wells <= town && size.markets <= town,
        "a town block has one well and one market at most"
    );
    assert!(size.rural_units > 0, "a city has at least one rural unit");
    let grid = Grid::new(size);
    let mut city = City {
        writer: DocumentWriter::new(),
        seed,
        size,
        start: Stream::new(seed, text_key("homes"), 0, CITY).below(1000) as usize,
        grid,
        blocks: 0,
        parcels: 0,
        holdings: 0,
        workshops: 0,
        dwellings: 0,
    };
    city.ground();
    city.streets();
    city.blocks();
    city.region();
    city.writer
        .finish()
        .expect("every feature has an identifier of its own")
}

/// Where the nodes, the cross streets and the town are.
struct Grid {
    /// How far east the nodes of every line are.
    xs: Vec<i32>,
    /// How far north the lines are.
    ys: Vec<i32>,
    /// For the gap north of each line but the last, the nodes from which cross streets run, from
    /// the west.
    crossings: Vec<Vec<usize>>,
    /// The gaps, and the blocks in each from the west, that the town takes up.
    rows: Range<usize>,
    columns: Range<usize>,
}

impl Grid {
    fn new(size: &Size) -> Self {
        let (rows, columns) = size.town();
        // Blocks are two nodes across, and in every other row they start a node further west.
        let nodes = 2 * columns.start - 1..2 * columns.end;
        let mut extra = size.nodes / 2 + 1;
        let last = size.lines - 2;
        let mut crossings: Vec<Vec<usize>> = (0..=last)
            .map(|gap| {
                let staggered = |node: &usize| node % 2 == gap % 2;
                let ends = |node: &usize| *node == 0 || node + 1 == size.nodes;
                (0..size.nodes)
                    .filter(|node| staggered(node) || ends(node))
                    .collect()
            })
            .collect();
        // The cross streets that bring the segments to half as many again as the nodes, in the
        // fields at the south edge and then the north.
        for gap in [0, last] {
            let spare = (0..size.nodes).filter(|node| !crossings[gap].contains(node));
            let added: Vec<usize> = spare.take(extra).collect();
            extra -= added.len();
            crossings[gap].extend(added);
            crossings[gap].sort_unstable();
        }
        assert_eq!(extra, 0, "the city has too few lines for its cross streets");
        let xs = spread(size.nodes, nodes, NODE_SPACING, size.plane);
        let ys = spread(size.lines, rows.clone(), LINE_SPACING, size.plane);
        // The narrowest blocks are a single node across.
        let least = |along: &[i32]| along.windows(2).map(|pair| pair[1] - pair[0]).min();
        assert!(
            least(&xs) >= Some(CROSS_WIDTH + LOTS_IN_ROW * LEAST_LOT)
                && least(&ys) >= Some(LINE_WIDTH + 2 * LEAST_LOT),
            "the plane is too small for the streets and lots of the fields"
        );
        Self {
            xs,
            ys,
            crossings,
            rows,
            columns,
        }
    }

    fn at(&self, line: usize, node: usize) -> Point {
        Point::new(self.xs[node], self.ys[line])
    }

    /// The block in the gap north of the line `gap`, between the cross streets at the ends of
    /// `nodes`.
    fn block(&self, gap: usize, nodes: &Range<usize>) -> Area {
        Area {
            west: self.xs[nodes.start] + CROSS_WIDTH / 2,
            south: self.ys[gap] + LINE_WIDTH / 2,
            east: self.xs[nodes.end] - CROSS_WIDTH / 2,
            north: self.ys[gap + 1] - LINE_WIDTH / 2,
        }
    }
}

/// `count` coordinates from 0 to `plane`, `spacing` apart from the first of `core` to its end,
/// which are in the middle, and evenly spread on either side.
fn spread(count: usize, core: Range<usize>, spacing: i32, plane: i32) -> Vec<i32> {
    let whole = |n: usize| i32::try_from(n).expect("a city has far fewer lines and nodes");
    let (first, last) = (whole(core.start), whole(core.end));
    let across = (last - first) * spacing;
    let start = (plane - across) / 2;
    assert!(start > 0, "the plane is too small for the town");
    let end = start + across;
    (0..whole(count))
        .map(|n| {
            if n < first {
                start * n / first
            } else if n <= last {
                start + (n - first) * spacing
            } else {
                end + (plane - end) * (n - last) / (whole(count) - 1 - last)
            }
        })
        .collect()
}

/// A box, by its corners.
#[derive(Clone, Copy)]
struct Area {
    west: i32,
    south: i32,
    east: i32,
    north: i32,
}

impl Area {
    fn ring(self) -> Vec<Point> {
        vec![
            Point::new(self.west, self.south),
            Point::new(self.east, self.south),
            Point::new(self.east, self.north),
            Point::new(self.west, self.north),
        ]
    }
}

/// A parcel of a block and the street it faces.
struct Lot {
    id: Id,
    area: Area,
    /// The line it faces, and the side of the line that it is on.
    line: usize,
    side: Side,
    /// The nodes of the line between which its block lies.
    nodes: Range<usize>,
}

fn id(text: &str) -> Id {
    Id::new(text).expect("the generator's names are valid identifiers")
}

/// The identifier of the feature at `index`, from 0, among those called `name`.
fn numbered(name: &str, index: usize, digits: usize) -> Id {
    id(&format!("{name}-{:0digits$}", index + 1))
}

fn node_id(size: &Size, line: usize, node: usize) -> Id {
    numbered("node", line * size.nodes + node, 5)
}

/// The identifier of the segment along `line` from `node` to the next.
fn segment_id(size: &Size, line: usize, node: usize) -> Id {
    numbered("street", line * (size.nodes - 1) + node, 6)
}

/// Whether the item at `index` of `total` is one of `count` that are spread evenly among them.
fn is_one_of(count: usize, index: usize, total: usize) -> bool {
    (index + 1) * count / total > index * count / total
}

/// A holding with nothing given but the tenure.
fn holding(tenure: &str) -> HoldingRecord {
    HoldingRecord {
        parcel: None,
        dwelling: None,
        rural_unit: None,
        land: None,
        area: None,
        number: None,
        tenure: id(tenure),
        held_of: None,
        holder: None,
        owner_kind: None,
        class: None,
    }
}

struct City<'a> {
    writer: DocumentWriter,
    seed: Seed,
    size: &'a Size,
    /// The place of the first building's home among the thousand of [`HOMES`].
    start: usize,
    grid: Grid,
    /// How many there are so far of each.
    blocks: usize,
    parcels: usize,
    holdings: usize,
    workshops: usize,
    dwellings: usize,
}

impl City<'_> {
    fn add<L: Layer>(&mut self, id: Id, record: L::Record) {
        let feature = Feature {
            id,
            status: Status::Placeholder,
            external: None,
            record,
        };
        self.writer
            .add::<L>(&feature)
            .expect("the generator's records can be written");
    }

    /// The draws for the feature `of`.
    fn draws(&self, of: &Id) -> Stream {
        Stream::new(self.seed, text_key(of.as_str()), 0, CITY)
    }

    /// Adds the plane's heights, its district, and the actors who hold or govern it.
    fn ground(&mut self) {
        let plane = self.size.plane;
        for n in 0..SPOT_HEIGHTS * SPOT_HEIGHTS {
            let along = |n: i32| plane / (SPOT_HEIGHTS - 1) * n;
            let feature = id(&format!("height-{:03}", n + 1));
            let height = self.draws(&feature).below(2000) as i32;
            let at = Point::new(along(n % SPOT_HEIGHTS), along(n / SPOT_HEIGHTS));
            self.add::<SpotHeightLayer>(feature, SpotHeightRecord { height, at });
        }
        let whole = Area {
            west: 0,
            south: 0,
            east: plane,
            north: plane,
        };
        let record = DistrictRecord {
            within: None,
            ring: whole.ring(),
        };
        self.add::<District>(id("city"), record);
        let actor = |kind: &str| ActorRecord {
            kind: id(kind),
            overlord: None,
            outside: false,
            authorised: false,
            jurisdiction: Vec::new(),
        };
        let crown = ActorRecord {
            outside: true,
            ..actor("crown")
        };
        self.add::<Actor>(id("crown"), crown);
        let council = ActorRecord {
            jurisdiction: vec![id("city")],
            ..actor("city-council")
        };
        self.add::<Actor>(id("city-council"), council);
        for lord in 0..self.roads() {
            self.add::<Actor>(numbered("lord", lord, 3), actor("lord"));
        }
    }

    /// The roads that rural units share to the gateways, and the lords, of whom each has the units
    /// of a road and the parcels of leased homes.
    fn roads(&self) -> usize {
        self.size.rural_units.div_ceil(UNITS_TO_ROAD)
    }

    fn streets(&mut self) {
        let size = self.size;
        for line in 0..size.lines {
            for node in 0..size.nodes {
                let at = self.grid.at(line, node);
                let record = StreetNodeRecord { gate: None, at };
                self.add::<StreetNode>(node_id(size, line, node), record);
            }
        }
        let street = |from: Id, to: Id, rank: &str, width: i32| StreetSegmentRecord {
            from,
            to,
            kind: id("road"),
            works: Vec::new(),
            rank: Some(id(rank)),
            width: width.unsigned_abs(),
            via: Vec::new(),
        };
        for line in 0..size.lines {
            for node in 0..size.nodes - 1 {
                let (from, to) = (node_id(size, line, node), node_id(size, line, node + 1));
                let record = street(from, to, "main", LINE_WIDTH);
                self.add::<StreetSegment>(segment_id(size, line, node), record);
            }
        }
        let mut segments = size.lines * (size.nodes - 1);
        for line in 0..size.lines - 1 {
            for node in self.grid.crossings[line].clone() {
                let (from, to) = (node_id(size, line, node), node_id(size, line + 1, node));
                let record = street(from, to, "street", CROSS_WIDTH);
                self.add::<StreetSegment>(numbered("street", segments, 6), record);
                segments += 1;
            }
        }
    }

    /// Adds the blocks with all that is in them, row by row from the south.
    fn blocks(&mut self) {
        let crossings = std::mem::take(&mut self.grid.crossings);
        let total: usize = crossings.iter().map(|nodes| nodes.len() - 1).sum();
        // The last block is a field, and is not divided.
        let undivided = total - 1;
        let mut town_blocks = 0;
        for (gap, nodes) in crossings.iter().enumerate() {
            for (column, ends) in nodes.windows(2).enumerate() {
                let block = numbered("block", self.blocks, 5);
                let divided = self.blocks != undivided;
                self.blocks += 1;
                let nodes = ends[0]..ends[1];
                let area = self.grid.block(gap, &nodes);
                let record = CityBlockRecord {
                    generation: 0,
                    ring: area.ring(),
                };
                self.add::<CityBlock>(block.clone(), record);
                if !divided {
                    continue;
                }
                let lots = self.lots(&block, area, gap, &nodes);
                if self.grid.rows.contains(&gap) && self.grid.columns.contains(&column) {
                    self.town_block(town_blocks, area, &lots);
                    town_blocks += 1;
                } else {
                    for lot in lots {
                        let held = HoldingRecord {
                            parcel: Some(lot.id),
                            owner_kind: Some(id("owner")),
                            ..holding("freehold")
                        };
                        self.hold(held);
                    }
                }
            }
        }
    }

    /// Cuts a block into its parcels: a row facing the line to the south, from the west, and then a
    /// row facing the line to the north.
    fn lots(&mut self, block: &Id, area: Area, gap: usize, nodes: &Range<usize>) -> Vec<Lot> {
        let middle = (area.south + area.north) / 2;
        let edge = |n: i32| area.west + (area.east - area.west) * n / LOTS_IN_ROW;
        let rows = [
            (gap, Side::Left, area.south, middle),
            (gap + 1, Side::Right, middle, area.north),
        ];
        let mut lots = Vec::with_capacity(LOTS);
        for (line, side, south, north) in rows {
            for n in 0..LOTS_IN_ROW {
                let lot = Lot {
                    id: numbered("parcel", self.parcels, 6),
                    area: Area {
                        west: edge(n),
                        south,
                        east: edge(n + 1),
                        north,
                    },
                    line,
                    side,
                    nodes: nodes.clone(),
                };
                self.parcels += 1;
                let record = ParcelRecord {
                    city_block: block.clone(),
                    frontage: self.frontage(&lot),
                    ring: lot.area.ring(),
                    points: Vec::new(),
                };
                self.add::<Parcel>(lot.id.clone(), record);
                lots.push(lot);
            }
        }
        lots
    }

    /// The stretch of each segment of its line that a lot faces.
    fn frontage(&self, lot: &Lot) -> Vec<Span<Id>> {
        let xs = &self.grid.xs;
        lot.nodes
            .clone()
            .filter_map(|node| {
                let from = lot.area.west.max(xs[node]);
                let to = lot.area.east.min(xs[node + 1]);
                (from < to).then(|| Span {
                    along: segment_id(self.size, lot.line, node),
                    side: lot.side,
                    from: from.abs_diff(xs[node]),
                    to: to.abs_diff(xs[node]),
                })
            })
            .collect()
    }

    /// Adds what stands on the lots of a town block, which is the town's block at `index`.
    fn town_block(&mut self, index: usize, area: Area, lots: &[Lot]) {
        let town = self.size.town_rows * self.size.town_columns;
        for (n, lot) in lots.iter().enumerate() {
            self.building(index * LOTS + n, lot);
        }
        if is_one_of(self.size.wells, index, town) {
            // In the yard of the middle lot of the southern row.
            let at = Point::new((area.west + area.east) / 2, area.south + WELL_DEPTH);
            let well = numbered("well", index * self.size.wells / town, 4);
            let record = WaterRecord {
                kind: id("well"),
                works: vec![id("well")],
                fed_by: Vec::new(),
                at: Some(at),
                line: None,
                width: None,
                ring: None,
            };
            self.add::<Water>(well, record);
        }
        if is_one_of(self.size.markets, index, town) {
            // In the yard behind the building of the last lot, which faces the line to the north.
            let lot = &lots[LOTS - 1];
            let ground = Area {
                west: lot.area.west + SETBACK,
                south: lot.area.south + SETBACK,
                east: lot.area.east - SETBACK,
                north: lot.area.north - 2 * SETBACK - BUILDING_DEPTH,
            };
            let record = StructureRecord {
                parcel: lot.id.clone(),
                kind: id("market-place"),
                roof: None,
                wall: None,
                height: 0,
                entrances: Vec::new(),
                footprint: ground.ring(),
            };
            let number = index * self.size.markets / town;
            self.add::<Structure>(numbered("market-place", number, 4), record);
            let market = numbered("market", number, 4);
            let record = EstablishmentRecord {
                kind: id("market"),
                structure: None,
                parcel: Some(lot.id.clone()),
                operator: Some(id("city-council")),
                tenure: None,
                owner_kind: None,
            };
            self.add::<Establishment>(market, record);
        }
    }

    /// Adds the building at `index` of the town, which stands on `lot`, with its dwellings and
    /// workshop.
    fn building(&mut self, index: usize, lot: &Lot) {
        let building = numbered("building", index, 6);
        let mut draws = self.draws(&building);
        // Every thousand buildings in a row take each place once, since the step shares no factor
        // with 1000, and so have exactly the shares.
        let place = (index * 617 + self.start) % 1000;
        let (building_type, class) = home(place as u32);
        let kind = BUILDING_TYPES
            .iter()
            .find(|kind| kind.id == building_type)
            .expect("every home is of a building type");
        let (least, most) = kind.storeys;
        let storeys = least + draws.below(u64::from(most - least + 1)) as u32;
        let mut either = |a: &str, b: &str| Some(id(if draws.below(4) == 0 { a } else { b }));
        let (roof, wall) = (either("thatch", "tile"), either("stone", "timber"));

        let (west, east) = (lot.area.west + SETBACK, lot.area.east - SETBACK);
        let (south, north) = if lot.side == Side::Left {
            let front = lot.area.south + SETBACK;
            (front, front + BUILDING_DEPTH)
        } else {
            let front = lot.area.north - SETBACK;
            (front - BUILDING_DEPTH, front)
        };
        let footprint = Area {
            west,
            south,
            east,
            north,
        };
        // The door is near the west side, so that the middle lot's is not at the junction there.
        let door = lot.area.west + (lot.area.east - lot.area.west) / 4;
        let node = lot
            .nodes
            .clone()
            .rfind(|node| self.grid.xs[*node] <= door)
            .expect("a lot lies between the nodes of its block");
        let offset = door.abs_diff(self.grid.xs[node]);
        let record = StructureRecord {
            parcel: lot.id.clone(),
            kind: id(building_type),
            roof,
            wall,
            height: storeys * STOREY,
            entrances: vec![Position {
                along: segment_id(self.size, lot.line, node),
                side: lot.side,
                offset,
            }],
            footprint: footprint.ring(),
        };
        self.add::<Structure>(building.clone(), record);

        // In square metres, over all the storeys.
        let floor = west.abs_diff(east) * south.abs_diff(north) / 100 * storeys;
        let loft = if index.is_multiple_of(3) {
            floor / 3
        } else {
            0
        };
        let dwelling = self.dwelling(&building, HOUSE, floor - loft);
        // One place in every ten, and so a tenth of the homes of each class, does not say the class.
        let known = !(place + place / 10).is_multiple_of(10);
        let home = HoldingRecord {
            dwelling: Some(dwelling),
            class: known.then(|| id(class)),
            ..holding("freehold")
        };
        let home = if index.is_multiple_of(HOMES_TO_FREEHOLD) {
            HoldingRecord {
                owner_kind: Some(id("owner")),
                ..home
            }
        } else {
            // The leased homes before this one, so that the lords take them in turn.
            let leased = index - index / HOMES_TO_FREEHOLD - 1;
            let landlord = HoldingRecord {
                parcel: Some(lot.id.clone()),
                holder: Some(numbered("lord", leased % self.roads(), 3)),
                ..holding("freehold")
            };
            HoldingRecord {
                tenure: id("lease"),
                held_of: Some(self.hold(landlord)),
                owner_kind: Some(id("tenant")),
                ..home
            }
        };
        self.hold(home);
        if loft > 0 {
            self.dwelling(&building, LOFT, loft);
        }
        if index % 3 == 1 {
            let feature = numbered("workshop", self.workshops, 5);
            let trade = (self.workshops + self.start) % TRADES;
            self.workshops += 1;
            let record = EstablishmentRecord {
                kind: id(&workshop(trade)),
                structure: Some(building),
                parcel: None,
                operator: None,
                tenure: Some(id("lease")),
                owner_kind: Some(id("tenant")),
            };
            self.add::<Establishment>(feature, record);
        }
    }

    fn dwelling(&mut self, building: &Id, share: &str, floor_area: u32) -> Id {
        let dwelling = numbered("dwelling", self.dwellings, 6);
        self.dwellings += 1;
        let record = DwellingRecord {
            structure: building.clone(),
            share: id(share),
            floor_area,
        };
        self.add::<Dwelling>(dwelling.clone(), record);
        dwelling
    }

    fn hold(&mut self, record: HoldingRecord) -> Id {
        let holding = numbered("holding", self.holdings, 6);
        self.holdings += 1;
        self.add::<Holding>(holding.clone(), record);
        holding
    }

    /// Adds the gateways, the roads to them, and the rural units with a route each.
    fn region(&mut self) {
        let size = self.size;
        let (lines, nodes) = (size.lines - 1, size.nodes - 1);
        // The corners of the plane and the middle of each side.
        let gateways = [
            (0, 0),
            (0, nodes / 2),
            (0, nodes),
            (lines / 2, nodes),
            (lines, nodes),
            (lines, nodes / 2),
            (lines, 0),
            (lines / 2, 0),
        ];
        for (n, (line, node)) in gateways.into_iter().enumerate() {
            let record = GatewayRecord {
                node: node_id(size, line, node),
                kind: id("road-gate"),
            };
            self.add::<Gateway>(numbered("gateway", n, 1), record);
        }
        for road in 0..self.roads() {
            self.leg(numbered("road", road, 3), 10_000, 40_000);
        }
        for n in 0..size.rural_units {
            let unit = numbered("village", n, 5);
            let mut draws = self.draws(&unit);
            let households = 40 + draws.below(41) as u32;
            let land = |kind: &str, each: u64| LandArea {
                kind: id(kind),
                area: u64::from(households) * each,
            };
            let record = RuralUnitRecord {
                households,
                people: Vec::new(),
                land: vec![land("arable", 30_000), land("garden", 4_000)],
            };
            self.add::<RuralUnit>(unit.clone(), record);
            let road = n % self.roads();
            let held = HoldingRecord {
                rural_unit: Some(unit.clone()),
                holder: Some(numbered("lord", road, 3)),
                ..holding("freehold")
            };
            self.hold(held);
            let lane = numbered("lane", n, 5);
            self.leg(lane.clone(), 1_000, 15_000);
            let record = RouteRecord {
                rural_unit: unit,
                gateway: numbered("gateway", road % gateways.len(), 1),
                legs: vec![lane, numbered("road", road, 3)],
            };
            self.add::<Route>(numbered("route", n, 5), record);
        }
    }

    /// Adds a leg of a route, of a length in metres from `least` to below `most`.
    fn leg(&mut self, leg: Id, least: u32, most: u32) {
        let length = least + self.draws(&leg).below(u64::from(most - least)) as u32;
        let record = RouteLegRecord {
            kind: id("road"),
            works: Vec::new(),
            length,
            flow: None,
        };
        self.add::<RouteLeg>(leg, record);
    }
}

/// The building type and the class of the home at `place`, below 1000, when each of [`HOMES`] takes
/// as many places as its share.
fn home(place: u32) -> (&'static str, &'static str) {
    let mut below = 0;
    HOMES
        .iter()
        .find(|(_, _, share)| {
            below += share;
            place < below
        })
        .map(|(building_type, class, _)| (*building_type, *class))
        .expect("the shares of the homes come to 1000")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grid_of_the_supported_maximum_has_its_counts_and_room_for_every_lot() {
        let size = Size::maximum();
        let grid = Grid::new(&size);
        assert_eq!(grid.xs.len() * grid.ys.len(), 80_000);
        let crossings: usize = grid.crossings.iter().map(Vec::len).sum();
        assert_eq!(size.lines * (size.nodes - 1) + crossings, 120_000);

        let (mut town, mut fields) = (0, 0);
        for (gap, nodes) in grid.crossings.iter().enumerate() {
            for (column, ends) in nodes.windows(2).enumerate() {
                let block = grid.block(gap, &(ends[0]..ends[1]));
                let lot_width = (block.east - block.west) / LOTS_IN_ROW;
                let lot_depth = (block.north - block.south) / 2;
                if grid.rows.contains(&gap) && grid.columns.contains(&column) {
                    town += 1;
                    assert_eq!((lot_width, lot_depth), (88, 260));
                } else {
                    fields += 1;
                    assert!(lot_width >= LEAST_LOT && lot_depth >= LEAST_LOT);
                }
            }
        }
        // One of the fields is not divided.
        assert_eq!((town, fields), (24_000, 16_001));
    }
}
