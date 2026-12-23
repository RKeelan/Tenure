//! Lays a [`Town`] out as the features of a city document, following the rules of
//! `docs/specs/reference-towns.md`.

mod region;
mod walls;
mod water;
mod ways;

use std::collections::BTreeSet;

use tenure_core::document::{DocumentWriter, Feature, Id, Layer};
use tenure_core::geom::{Point, twice_area};
use tenure_core::layers::actors::{Actor, Household, Person};
use tenure_core::layers::cadastre::{CityBlock, CityBlockRecord, Parcel, ParcelRecord, PointWork};
use tenure_core::layers::districts::{District, DistrictRecord};
use tenure_core::layers::dwellings::{self, DwellingRecord};
use tenure_core::layers::establishments::{self, EstablishmentRecord};
use tenure_core::layers::gazetteer::{Name, NameRecord};
use tenure_core::layers::holdings::{Holding, HoldingRecord};
use tenure_core::layers::position::{Position, Side, Span};
use tenure_core::layers::streets::{
    StreetNode, StreetNodeRecord, StreetSegment, StreetSegmentRecord,
};
use tenure_core::layers::structures::{Structure, StructureRecord};

use super::{
    Authored, Block, Building, Dwelling, Error, Establishment, Face, FloorArea, Holder, Layout,
    Lot, Mark, Operator, Spot, Street, StreetWork, Tenancy, Town,
};
use walls::PlacedGate;

/// The error of a description that cannot be laid out.
fn fault(message: impl Into<String>) -> Error {
    Error::Description(message.into())
}

/// The identifier `text`, which must not have the generated form.
fn id(text: &str) -> Result<Id, Error> {
    let id =
        Id::new(text).map_err(|error| fault(format!("`{text}` is not an identifier: {error}")))?;
    if id.generated_parts().is_some() {
        return Err(fault(format!(
            "`{text}` has the form of a generated identifier, which an authored feature should not have"
        )));
    }
    Ok(id)
}

/// A ruleset key. It may have any form an identifier may.
fn key(text: &str) -> Result<Id, Error> {
    Id::new(text).map_err(|error| fault(format!("`{text}` is not a ruleset key: {error}")))
}

/// The ruleset keys of the works `works` on the feature `of`, each given once.
fn work_keys<'w>(of: &str, works: impl Iterator<Item = &'w str>) -> Result<Vec<Id>, Error> {
    let mut keys = Vec::new();
    for work in works {
        let work = key(work)?;
        if keys.contains(&work) {
            return Err(fault(format!("`{of}` has the work `{work}` twice")));
        }
        keys.push(work);
    }
    Ok(keys)
}

/// The point at `x` and `y`, which lies within the coordinate limit, for the feature `of`.
fn point(of: &str, x: i64, y: i64) -> Result<Point, Error> {
    match (i32::try_from(x), i32::try_from(y)) {
        (Ok(x), Ok(y)) if Point::new(x, y).is_within_limit() => Ok(Point::new(x, y)),
        _ => Err(fault(format!("`{of}` lies beyond the coordinate limit"))),
    }
}

/// An external reference, which must not be empty.
fn external(text: Option<&String>) -> Result<Option<String>, Error> {
    match text {
        Some(text) if text.is_empty() => Err(fault("an external reference is empty")),
        other => Ok(other.cloned()),
    }
}

/// Half a street's width, rounded up: how far a block's edge lies from the street's centreline.
fn half(width: u32) -> i32 {
    i32::try_from(width.div_ceil(2)).unwrap_or(i32::MAX)
}

/// A rectangle's ring, counter-clockwise from its south-west corner.
fn rectangle(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<Point> {
    vec![
        Point::new(x0, y0),
        Point::new(x1, y0),
        Point::new(x1, y1),
        Point::new(x0, y1),
    ]
}

/// The town being laid out, and the writer its features are added to as they are made.
struct Builder<'a> {
    town: &'a Town,
    writer: DocumentWriter,
}

impl Builder<'_> {
    /// Adds a feature of layer `L`.
    fn add<L: Layer>(
        &mut self,
        id: Id,
        mark: Mark,
        external: Option<String>,
        record: L::Record,
    ) -> Result<(), Error> {
        let feature = Feature {
            id,
            status: mark.status(),
            external,
            record,
        };
        self.writer.add::<L>(&feature).map_err(Error::Save)
    }

    /// Adds an entry of the gazetteer, `entry`, giving the name `name` to `of`.
    fn name(&mut self, entry: Id, mark: Mark, name: &str, of: Vec<Id>) -> Result<(), Error> {
        if name.is_empty() {
            return Err(fault(format!("the name of `{}` is empty", of[0])));
        }
        let record = NameRecord {
            name: name.to_owned(),
            of,
        };
        self.add::<Name>(entry, mark, None, record)
    }

    /// Adds the name of the feature `of`, if it has one, as the entry `<of>-name`.
    fn name_of(&mut self, of: &Id, mark: Mark, name: Option<&String>) -> Result<(), Error> {
        match name {
            Some(name) => {
                let entry = id(&format!("{of}-name"))?;
                self.name(entry, mark, name, vec![of.clone()])
            }
            None => Ok(()),
        }
    }
}

/// The grid of streets: where each street's centreline is and how wide it is.
struct Grid<'a> {
    north_south: &'a [Street],
    east_west: &'a [Street],
}

impl<'a> Grid<'a> {
    /// The street `id`: whether it runs north, and its place among the streets that run its way.
    fn find(&self, id: &str) -> Result<(bool, usize), Error> {
        let among = |streets: &[Street]| streets.iter().position(|street| street.id == id);
        if let Some(i) = among(self.north_south) {
            Ok((true, i))
        } else if let Some(j) = among(self.east_west) {
            Ok((false, j))
        } else {
            Err(fault(format!("the town has no street `{id}`")))
        }
    }

    /// The street `id` and the identifier of its outermost node on the side `side` of the grid.
    fn end(&self, id: &str, side: Face) -> Result<(&'a Street, String), Error> {
        let (runs_north, n) = self.find(id)?;
        let node = match (runs_north, side) {
            (true, Face::South) => self.node(n, 0),
            (true, Face::North) => self.node(n, self.east_west.len() - 1),
            (false, Face::West) => self.node(0, n),
            (false, Face::East) => self.node(self.north_south.len() - 1, n),
            _ => {
                return Err(fault(format!(
                    "the street `{id}` has no {} end",
                    side.name()
                )));
            }
        };
        let streets = if runs_north {
            self.north_south
        } else {
            self.east_west
        };
        Ok((&streets[n], node))
    }

    /// The identifier of the node where the street running north `i` crosses the street running
    /// east `j`.
    fn node(&self, i: usize, j: usize) -> String {
        format!("{}-x-{}", self.north_south[i].id, self.east_west[j].id)
    }

    /// The identifier of the `n`th segment of `street`, counting from 0.
    fn segment(street: &Street, n: usize) -> String {
        format!("{}-{}", street.id, n + 1)
    }
}

/// Checks that a list of streets runs in order, with room for a block between each pair.
fn check_streets(streets: &[Street], across: &str) -> Result<(), Error> {
    if streets.len() < 2 {
        return Err(fault(format!(
            "the town has fewer than two streets running {across}"
        )));
    }
    for street in streets {
        if street.width == 0 {
            return Err(fault(format!("the street `{}` has no width", street.id)));
        }
        if !Point::new(street.at, street.at).is_within_limit() {
            return Err(fault(format!(
                "the street `{}` lies beyond the coordinate limit",
                street.id
            )));
        }
    }
    for pair in streets.windows(2) {
        let room = i64::from(pair[1].at) - i64::from(pair[0].at);
        if room <= i64::from(half(pair[0].width)) + i64::from(half(pair[1].width)) {
            return Err(fault(format!(
                "the streets `{}` and `{}` are not in order with room for a block between them",
                pair[0].id, pair[1].id
            )));
        }
    }
    Ok(())
}

/// Lays the town out, giving a writer holding every feature.
pub(super) fn lay_out(town: &Town) -> Result<DocumentWriter, Error> {
    if town.ways.is_empty() {
        check_streets(&town.north_south, "north")?;
        check_streets(&town.east_west, "east")?;
    } else if let [first, second, ..] = &town.ways[..] {
        return Err(fault(format!(
            "the streets `{}` and `{}` are both off the grid, and cannot meet",
            first.id, second.id
        )));
    } else if !town.north_south.is_empty() || !town.east_west.is_empty() {
        return Err(fault(format!(
            "the town has a grid and the street `{}`, which cannot meet it",
            town.ways[0].id
        )));
    } else if town.district.is_some() || town.wall.is_some() {
        return Err(fault("the town has a district or a wall, but no grid"));
    }
    let grid = Grid {
        north_south: &town.north_south,
        east_west: &town.east_west,
    };
    let mut builder = Builder {
        town,
        writer: DocumentWriter::new(),
    };
    district(&mut builder, &grid)?;
    let wall = town
        .wall
        .as_ref()
        .map(|wall| walls::place(town, &grid, wall))
        .transpose()?;
    let gates: &[PlacedGate<'_>] = wall.as_ref().map_or(&[], |wall| &wall.gates);
    streets(&mut builder, &grid, gates)?;
    if let Some(wall) = &wall {
        walls::add(&mut builder, wall)?;
    }
    let mut cells = BTreeSet::new();
    for block in &town.blocks {
        if !cells.insert((block.column, block.row)) {
            return Err(fault(format!(
                "the block `{}` is in a cell that has a block already",
                block.id
            )));
        }
        city_block(&mut builder, &grid, block)?;
    }
    ways::add(&mut builder)?;
    water::add(&mut builder, &grid)?;
    authored(&mut builder)?;
    region::add(&mut builder, &grid, gates)?;
    Ok(builder.writer)
}

/// Adds the town's district, if it has one.
fn district(builder: &mut Builder<'_>, grid: &Grid<'_>) -> Result<(), Error> {
    let Some(district) = &builder.town.district else {
        return Ok(());
    };
    let (west, east) = (
        grid.north_south[0].at,
        grid.north_south[grid.north_south.len() - 1].at,
    );
    let (south, north) = (
        grid.east_west[0].at,
        grid.east_west[grid.east_west.len() - 1].at,
    );
    let record = DistrictRecord {
        within: None,
        ring: rectangle(west, south, east, north),
    };
    let mark = builder.town.mark;
    builder.add::<District>(id(district)?, mark, None, record)
}

/// Adds the street nodes at every crossing, the segments between them and to the gates, and the
/// streets' names.
fn streets(
    builder: &mut Builder<'_>,
    grid: &Grid<'_>,
    gates: &[PlacedGate<'_>],
) -> Result<(), Error> {
    let town = builder.town;
    let mark = |street: &Street| street.mark.unwrap_or(town.mark);
    for (i, north) in grid.north_south.iter().enumerate() {
        for (j, east) in grid.east_west.iter().enumerate() {
            let node_mark = if mark(north) == Mark::Canon && mark(east) == Mark::Canon {
                Mark::Canon
            } else {
                Mark::Placeholder
            };
            let record = StreetNodeRecord {
                gate: None,
                at: Point::new(north.at, east.at),
            };
            builder.add::<StreetNode>(id(&grid.node(i, j))?, node_mark, None, record)?;
        }
    }
    for (i, street) in grid.north_south.iter().enumerate() {
        let nodes: Vec<_> = (0..grid.east_west.len()).map(|j| grid.node(i, j)).collect();
        let ends = (Face::South, Face::North);
        street_segments(builder, street, &nodes, ends, gates, mark(street))?;
    }
    for (j, street) in grid.east_west.iter().enumerate() {
        let nodes: Vec<_> = (0..grid.north_south.len())
            .map(|i| grid.node(i, j))
            .collect();
        let ends = (Face::West, Face::East);
        street_segments(builder, street, &nodes, ends, gates, mark(street))?;
    }
    Ok(())
}

/// Checks that the works `works` of the street `street` are on segments it has, of which there are
/// `count`.
fn check_works(street: &str, works: &[StreetWork], count: usize) -> Result<(), Error> {
    for work in works {
        if let Some(segment) = work.segment
            && !(1..=count).contains(&segment)
        {
            return Err(fault(format!(
                "the street `{street}` has the work `{}` on its segment {segment}, but its \
                 segments are 1 to {count}",
                work.kind
            )));
        }
    }
    Ok(())
}

/// The keys of those of `works` that stand on the segment `segment` of their street, whose number
/// is `number` if it has one.
fn segment_works(
    segment: &str,
    works: &[StreetWork],
    number: Option<usize>,
) -> Result<Vec<Id>, Error> {
    let on = works
        .iter()
        .filter(|work| work.segment.is_none() || work.segment == number);
    work_keys(segment, on.map(|work| work.kind.as_str()))
}

/// Adds the segments of `street` between each pair of consecutive nodes of `nodes` and from its
/// ends, on the sides `ends` of the grid, to the gates there, and its name.
fn street_segments(
    builder: &mut Builder<'_>,
    street: &Street,
    nodes: &[String],
    ends: (Face, Face),
    gates: &[PlacedGate<'_>],
    mark: Mark,
) -> Result<(), Error> {
    let kind = key(&street.kind)?;
    let rank = street.rank.as_deref().map(key).transpose()?;
    let count = nodes.len() - 1;
    check_works(&street.id, &street.works, count)?;
    let gate_at = |side: Face| {
        let gate = gates.iter().find(|gate| gate.is_at(&street.id, side))?;
        Some((format!("{}-{}", street.id, side.name()), &gate.node))
    };
    // Each stretch's identifier, its ends, and its number if it lies within the grid.
    let mut stretches = Vec::new();
    if let Some((stretch, node)) = gate_at(ends.0) {
        stretches.push((stretch, node.clone(), id(&nodes[0])?, None));
    }
    for (n, pair) in nodes.windows(2).enumerate() {
        let segment = Grid::segment(street, n);
        stretches.push((segment, id(&pair[0])?, id(&pair[1])?, Some(n + 1)));
    }
    if let Some((stretch, node)) = gate_at(ends.1) {
        stretches.push((stretch, id(&nodes[count])?, node.clone(), None));
    }
    let mut segments = Vec::new();
    for (stretch, from, to, number) in stretches {
        let segment = id(&stretch)?;
        let record = StreetSegmentRecord {
            from,
            to,
            kind: kind.clone(),
            works: segment_works(&stretch, &street.works, number)?,
            rank: rank.clone(),
            width: street.width,
            via: Vec::new(),
        };
        builder.add::<StreetSegment>(segment.clone(), mark, None, record)?;
        segments.push(segment);
    }
    match &street.name {
        Some(name) => builder.name(id(&street.id)?, mark, name, segments),
        None => Ok(()),
    }
}

/// A row of lots: the street it fronts, and how a point a distance along the street and a depth
/// back from it maps onto the plane.
struct Row {
    /// The street segment the row fronts.
    segment: Id,
    /// The side of the segment the row lies on.
    side: Side,
    /// Where the segment starts, along its street.
    origin: i32,
    /// Where the row starts and ends along the street.
    along: (i32, i32),
    /// The block's edge on the street, across the street.
    edge: i32,
    /// Whether depth runs in the negative direction across the street, from a northern or
    /// eastern edge.
    inward_negative: bool,
    /// Whether the street runs east, so that distance along it is x.
    runs_east: bool,
}

impl Row {
    /// The rectangle from `a` to `b` along the street and `depth` back from it.
    fn ring(&self, a: i32, b: i32, depth: i32) -> Vec<Point> {
        let (c0, c1) = if self.inward_negative {
            (self.edge - depth, self.edge)
        } else {
            (self.edge, self.edge + depth)
        };
        if self.runs_east {
            rectangle(a, c0, b, c1)
        } else {
            rectangle(c0, a, c1, b)
        }
    }

    /// The point `along` the street and `depth` back from it.
    fn point(&self, along: i32, depth: i32) -> Point {
        let across = if self.inward_negative {
            self.edge - depth
        } else {
            self.edge + depth
        };
        if self.runs_east {
            Point::new(along, across)
        } else {
            Point::new(across, along)
        }
    }

    /// The distance along the segment of the point `along` the street.
    fn offset(&self, along: i32) -> u32 {
        u32::try_from(along - self.origin).expect("a row lies along its segment")
    }
}

/// The ring of the cell at `column` and `row`, as its block's west, south, east and north edges.
fn cell(grid: &Grid<'_>, block: &Block) -> Result<(i32, i32, i32, i32), Error> {
    let (c, r) = (block.column, block.row);
    if c + 1 >= grid.north_south.len() || r + 1 >= grid.east_west.len() {
        return Err(fault(format!(
            "the block `{}` is outside the grid",
            block.id
        )));
    }
    let (w, e) = (&grid.north_south[c], &grid.north_south[c + 1]);
    let (s, n) = (&grid.east_west[r], &grid.east_west[r + 1]);
    Ok((
        w.at + half(w.width),
        s.at + half(s.width),
        e.at - half(e.width),
        n.at - half(n.width),
    ))
}

/// The row of lots of `block` along `face`.
fn row(grid: &Grid<'_>, block: &Block, face: Face) -> Result<Row, Error> {
    let (west, south, east, north) = cell(grid, block)?;
    let (c, r) = (block.column, block.row);
    let east_row = |street: &Street, side, edge, inward_negative| -> Result<Row, Error> {
        Ok(Row {
            segment: id(&Grid::segment(street, c))?,
            side,
            origin: grid.north_south[c].at,
            along: (west, east),
            edge,
            inward_negative,
            runs_east: true,
        })
    };
    let north_row = |street: &Street, side, edge, inward_negative| -> Result<Row, Error> {
        Ok(Row {
            segment: id(&Grid::segment(street, r))?,
            side,
            origin: grid.east_west[r].at,
            along: (south, north),
            edge,
            inward_negative,
            runs_east: false,
        })
    };
    // Streets run east and north, so a block lies to the left of the street on its south and
    // the street on its east, and to the right of the others.
    match face {
        Face::South => east_row(&grid.east_west[r], Side::Left, south, false),
        Face::North => east_row(&grid.east_west[r + 1], Side::Right, north, true),
        Face::West => north_row(&grid.north_south[c], Side::Right, west, false),
        Face::East => north_row(&grid.north_south[c + 1], Side::Left, east, true),
    }
}

/// The depth of `block` back from `face`.
fn block_depth(grid: &Grid<'_>, block: &Block, face: Face) -> Result<i32, Error> {
    let (west, south, east, north) = cell(grid, block)?;
    Ok(match face {
        Face::North | Face::South => north - south,
        Face::East | Face::West => east - west,
    })
}

/// The widths of the lots `lots` of `of`, a block or strip, along a row `length` decimetres long:
/// each lot's own width, and an equal share of what is left to each lot without one, the first
/// lots taking a decimetre more.
fn widths(of: &str, lots: &[Lot], length: i32) -> Result<Vec<i32>, Error> {
    if lots.is_empty() {
        return Err(fault(format!("{of} has a row with no lots")));
    }
    let mut given: i64 = 0;
    for lot in lots {
        match lot.width {
            Some(0) => {
                return Err(fault(format!("{of} has a lot of no width")));
            }
            Some(width) => given += i64::from(width),
            None => {}
        }
    }
    let shared = lots.iter().filter(|lot| lot.width.is_none()).count();
    let rest = i64::from(length) - given;
    let fits = if shared == 0 {
        rest == 0
    } else {
        rest >= i64::try_from(shared).unwrap_or(i64::MAX)
    };
    if !fits {
        return Err(fault(format!(
            "the lots of a row of {of} do not fill its {length} dm"
        )));
    }
    let shared = i64::try_from(shared).unwrap_or(1).max(1);
    let (each, extra) = (rest / shared, rest % shared);
    let mut nth = 0;
    Ok(lots
        .iter()
        .map(|lot| match lot.width {
            Some(width) => i32::try_from(width).unwrap_or(i32::MAX),
            None => {
                let width = each + i64::from(nth < extra);
                nth += 1;
                i32::try_from(width).unwrap_or(i32::MAX)
            }
        })
        .collect())
}

/// Adds a city block and every lot in it.
fn city_block(builder: &mut Builder<'_>, grid: &Grid<'_>, block: &Block) -> Result<(), Error> {
    let (west, south, east, north) = cell(grid, block)?;
    let block_id = id(&block.id)?;
    let mark = block.mark.unwrap_or(builder.town.mark);
    let record = CityBlockRecord {
        generation: 0,
        ring: rectangle(west, south, east, north),
    };
    builder.add::<CityBlock>(
        block_id.clone(),
        mark,
        external(block.external.as_ref())?,
        record,
    )?;
    let rows: Vec<(Face, i32, &[Lot])> = match &block.layout {
        Layout::Row { face, lots } => vec![(*face, block_depth(grid, block, *face)?, lots)],
        Layout::BackToBack {
            face,
            depth,
            lots,
            back,
        } => {
            let whole = block_depth(grid, block, *face)?;
            let depth = i32::try_from(*depth).unwrap_or(i32::MAX);
            if depth <= 0 || depth >= whole {
                return Err(fault(format!(
                    "the front row of the block `{}` is not from 1 to {} dm deep",
                    block.id,
                    whole - 1
                )));
            }
            vec![(*face, depth, lots), (face.opposite(), whole - depth, back)]
        }
    };
    let mut n = 0;
    for (face, depth, lots) in rows {
        let row = row(grid, block, face)?;
        let mut at = row.along.0;
        let of = format!("the block `{}`", block.id);
        for (lot, width) in lots.iter().zip(widths(&of, lots, row.along.1 - at)?) {
            n += 1;
            let parcel = parcel_id(lot, &block.id, n)?;
            if lot.depth.is_some() {
                return Err(fault(format!(
                    "the lot `{parcel}` of a block has a depth of its own"
                )));
            }
            let place = Place {
                block: &block_id,
                row: &row,
                along: (at, at + width),
                depth,
            };
            lot_features(builder, &place, &parcel, lot, lot.mark.unwrap_or(mark))?;
            at += width;
        }
    }
    Ok(())
}

/// The identifier of the parcel of `lot`, the `n`th lot of the block or strip `of`.
fn parcel_id(lot: &Lot, of: &str, n: usize) -> Result<Id, Error> {
    match &lot.id {
        Some(text) => id(text),
        None => id(&format!("{of}-{n}")),
    }
}

/// The land of a lot, laid out: what the features on it need to know of its shape.
trait Ground {
    /// The city block it is in.
    fn block(&self) -> &Id;

    /// Its ring.
    fn ring(&self) -> Vec<Point>;

    /// Its frontage on the street.
    fn frontage(&self) -> Vec<Span<Id>>;

    /// The entrance of a structure as wide as the lot, with the footprint `footprint`, at the
    /// middle of its frontage.
    fn entrance(&self, structure: &Id, footprint: &[Point]) -> Result<Position<Id>, Error>;

    /// The footprint of the building `structure`, the width of the lot and `depth` decimetres
    /// deep, or as deep as the lot.
    fn footprint(&self, structure: &Id, depth: Option<u32>) -> Result<Vec<Point>, Error>;

    /// The point of the lot `parcel` at `spot`, which must lie on the lot.
    fn point(&self, parcel: &Id, spot: Spot) -> Result<Point, Error>;
}

/// The error of a building that is deeper than its lot, or has no depth.
fn wrong_depth(structure: &Id, depth: impl std::fmt::Display) -> Error {
    fault(format!(
        "the building `{structure}` is not from 1 to {depth} dm deep, the depth of its lot"
    ))
}

/// The error of a point that is not on its lot, which is `width` wide and `depth` deep.
fn off_lot(
    parcel: &Id,
    spot: Spot,
    width: impl std::fmt::Display,
    depth: impl std::fmt::Display,
) -> Error {
    fault(format!(
        "a point {} dm along and {} dm back is off the lot `{parcel}`, which is {width} dm wide \
         and {depth} dm deep",
        spot.along, spot.back
    ))
}

/// A lot of a block of the grid: its block, its row, its stretch along the street and its depth.
struct Place<'a> {
    block: &'a Id,
    row: &'a Row,
    along: (i32, i32),
    depth: i32,
}

impl Ground for Place<'_> {
    fn block(&self) -> &Id {
        self.block
    }

    fn ring(&self) -> Vec<Point> {
        self.row.ring(self.along.0, self.along.1, self.depth)
    }

    fn frontage(&self) -> Vec<Span<Id>> {
        vec![Span {
            along: self.row.segment.clone(),
            side: self.row.side,
            from: self.row.offset(self.along.0),
            to: self.row.offset(self.along.1),
        }]
    }

    fn entrance(&self, _: &Id, _: &[Point]) -> Result<Position<Id>, Error> {
        let (a, b) = self.along;
        Ok(Position {
            along: self.row.segment.clone(),
            side: self.row.side,
            offset: self.row.offset(a + (b - a) / 2),
        })
    }

    fn footprint(&self, structure: &Id, depth: Option<u32>) -> Result<Vec<Point>, Error> {
        let depth = match depth {
            None => self.depth,
            Some(depth) => i32::try_from(depth)
                .ok()
                .filter(|depth| (1..=self.depth).contains(depth))
                .ok_or_else(|| wrong_depth(structure, self.depth))?,
        };
        Ok(self.row.ring(self.along.0, self.along.1, depth))
    }

    fn point(&self, parcel: &Id, spot: Spot) -> Result<Point, Error> {
        let (a, b) = self.along;
        match (i32::try_from(spot.along), i32::try_from(spot.back)) {
            (Ok(along), Ok(back)) if along <= b - a && back <= self.depth => {
                Ok(self.row.point(a + along, back))
            }
            _ => Err(off_lot(parcel, spot, b - a, self.depth)),
        }
    }
}

/// Adds a lot's parcel and its holding, water, building, dwellings and establishments.
fn lot_features(
    builder: &mut Builder<'_>,
    place: &dyn Ground,
    parcel: &Id,
    lot: &Lot,
    mark: Mark,
) -> Result<(), Error> {
    let points = lot
        .points
        .iter()
        .map(|work| {
            Ok(PointWork {
                kind: key(&work.kind)?,
                at: place.point(parcel, work.at)?,
            })
        })
        .collect::<Result<_, Error>>()?;
    let record = ParcelRecord {
        city_block: place.block().clone(),
        frontage: place.frontage(),
        ring: place.ring(),
        points,
    };
    builder.add::<Parcel>(
        parcel.clone(),
        mark,
        external(lot.external.as_ref())?,
        record,
    )?;
    builder.name_of(parcel, mark, lot.name.as_ref())?;
    for (n, water) in lot.water.iter().enumerate() {
        let feature = format!("{parcel}-water-{}", n + 1);
        let shape = water::Shape::Point(place.point(parcel, water.site)?);
        water::feature(builder, &feature, water, shape, mark)?;
    }
    let held = match &lot.holding {
        Some(tenancy) => {
            let holding = id(&format!("{parcel}-holding"))?;
            holding_feature(
                builder,
                &holding,
                tenancy,
                mark,
                Object::Parcel(parcel),
                None,
            )?;
            Some(holding)
        }
        None => None,
    };
    let mut establishments = 0;
    for establishment in &lot.establishments {
        establishments += 1;
        let site = Site::Parcel(parcel.clone());
        establishment_feature(builder, parcel, establishments, establishment, site, mark)?;
    }
    if let Some(kind) = &lot.ground {
        let structure = id(&format!("{parcel}-ground"))?;
        let footprint = place.ring();
        let record = StructureRecord {
            parcel: parcel.clone(),
            kind: key(kind)?,
            roof: None,
            wall: None,
            height: 0,
            entrances: vec![place.entrance(&structure, &footprint)?],
            footprint,
        };
        builder.add::<Structure>(structure, mark, None, record)?;
    }
    if let Some(building) = &lot.building {
        let structure = id(&format!("{parcel}-building"))?;
        building_features(
            builder,
            place,
            parcel,
            &structure,
            building,
            mark,
            held.as_ref(),
        )?;
        for establishment in &building.establishments {
            establishments += 1;
            let site = Site::Structure(structure.clone());
            let mark = building.mark.unwrap_or(mark);
            establishment_feature(builder, parcel, establishments, establishment, site, mark)?;
        }
    }
    Ok(())
}

/// What a holding holds.
enum Object<'a> {
    Parcel(&'a Id),
    Dwelling(&'a Id),
}

/// Adds the holding `holding` of `object` on `tenancy`, held of the superior `tenancy` names, or
/// else of `held_of` if given.
fn holding_feature(
    builder: &mut Builder<'_>,
    holding: &Id,
    tenancy: &Tenancy,
    mark: Mark,
    object: Object<'_>,
    held_of: Option<&Id>,
) -> Result<(), Error> {
    let (holder, owner_kind, class) = match &tenancy.holder {
        Holder::Party(party) => (Some(id(party)?), None, None),
        Holder::Open { owner_kind, class } => (
            None,
            Some(key(owner_kind)?),
            class.as_deref().map(key).transpose()?,
        ),
    };
    let (parcel, dwelling) = match object {
        Object::Parcel(parcel) => (Some(parcel.clone()), None),
        Object::Dwelling(dwelling) => (None, Some(dwelling.clone())),
    };
    let held_of = match &tenancy.held_of {
        Some(superior) => Some(id(superior)?),
        None => held_of.cloned(),
    };
    let record = HoldingRecord {
        parcel,
        dwelling,
        rural_unit: None,
        land: None,
        area: None,
        number: None,
        tenure: key(&tenancy.tenure)?,
        held_of,
        holder,
        owner_kind,
        class,
    };
    builder.add::<Holding>(holding.clone(), tenancy.mark.unwrap_or(mark), None, record)
}

/// Where an establishment is.
enum Site {
    Structure(Id),
    Parcel(Id),
}

/// Adds the `n`th establishment of the lot `parcel`, at `site`.
fn establishment_feature(
    builder: &mut Builder<'_>,
    parcel: &Id,
    n: usize,
    establishment: &Establishment,
    site: Site,
    mark: Mark,
) -> Result<(), Error> {
    let (structure, parcel_site) = match site {
        Site::Structure(structure) => (Some(structure), None),
        Site::Parcel(parcel) => (None, Some(parcel)),
    };
    let (operator, tenure, owner_kind) = match &establishment.operator {
        Operator::Party(party) => (Some(id(party)?), None, None),
        Operator::Open { tenure, owner_kind } => (None, Some(key(tenure)?), Some(key(owner_kind)?)),
    };
    let record = EstablishmentRecord {
        kind: key(&establishment.kind)?,
        structure,
        parcel: parcel_site,
        operator,
        tenure,
        owner_kind,
    };
    let feature = id(&format!("{parcel}-establishment-{n}"))?;
    let mark = establishment.mark.unwrap_or(mark);
    builder.add::<establishments::Establishment>(feature, mark, None, record)
}

/// Adds a lot's building, its name, its dwellings and their holdings, each held of the lot's
/// holding `held_of` if it has one.
fn building_features(
    builder: &mut Builder<'_>,
    place: &dyn Ground,
    parcel: &Id,
    structure: &Id,
    building: &Building,
    lot_mark: Mark,
    held_of: Option<&Id>,
) -> Result<(), Error> {
    let footprint = place.footprint(structure, building.depth)?;
    if building.height == 0 {
        return Err(fault(format!("the building `{structure}` has no height")));
    }
    let mark = building.mark.unwrap_or(lot_mark);
    // The footprint in square metres, rounded down.
    let storey = u32::try_from(twice_area(&footprint) / 200).unwrap_or(u32::MAX);
    let record = StructureRecord {
        parcel: parcel.clone(),
        kind: key(&building.kind)?,
        roof: None,
        wall: None,
        height: building.height,
        entrances: vec![place.entrance(structure, &footprint)?],
        footprint,
    };
    builder.add::<Structure>(
        structure.clone(),
        mark,
        external(building.external.as_ref())?,
        record,
    )?;
    builder.name_of(structure, mark, building.name.as_ref())?;
    for (n, dwelling) in building.dwellings.iter().enumerate() {
        let floor_area = match dwelling.floor_area {
            FloorArea::Storey => storey,
            FloorArea::SquareMetres(area) => area,
        };
        dwelling_features(
            builder,
            structure,
            n + 1,
            dwelling,
            floor_area,
            mark,
            held_of,
        )?;
    }
    Ok(())
}

/// Adds the `n`th dwelling of `structure` and its holding, held of `held_of` if given and if its
/// tenancy names no other superior.
fn dwelling_features(
    builder: &mut Builder<'_>,
    structure: &Id,
    n: usize,
    dwelling: &Dwelling,
    floor_area: u32,
    building_mark: Mark,
    held_of: Option<&Id>,
) -> Result<(), Error> {
    let feature = id(&format!("{structure}-dwelling-{n}"))?;
    let mark = dwelling.mark.unwrap_or(building_mark);
    let record = DwellingRecord {
        structure: structure.clone(),
        share: key(&dwelling.share)?,
        floor_area,
    };
    builder.add::<dwellings::Dwelling>(feature.clone(), mark, None, record)?;
    match &dwelling.holding {
        Some(tenancy) => {
            let holding = id(&format!("{feature}-holding"))?;
            let object = Object::Dwelling(&feature);
            holding_feature(builder, &holding, tenancy, mark, object, held_of)
        }
        None => Ok(()),
    }
}

/// Adds the authored actors, households and persons, and their names.
fn authored(builder: &mut Builder<'_>) -> Result<(), Error> {
    let town = builder.town;
    authored_layer::<Actor>(builder, &town.actors)?;
    authored_layer::<Household>(builder, &town.households)?;
    authored_layer::<Person>(builder, &town.persons)
}

/// Adds the features `features` of layer `L`, and their names.
fn authored_layer<L: Layer>(
    builder: &mut Builder<'_>,
    features: &[Authored<L::Record>],
) -> Result<(), Error>
where
    L::Record: Clone,
{
    for authored in features {
        let feature = id(&authored.id)?;
        let mark = authored.mark.unwrap_or(builder.town.mark);
        let external = external(authored.external.as_ref())?;
        builder.add::<L>(feature.clone(), mark, external, authored.record.clone())?;
        builder.name_of(&feature, mark, authored.name.as_ref())?;
    }
    Ok(())
}
