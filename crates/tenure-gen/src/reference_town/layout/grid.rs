//! The grid of a town, a short way to describe streets that run due north and east, the blocks between
//! them and a wall around them.
//!
//! [`expand`] writes them out as streets that follow any line, rows of lots along those and a wall with
//! a line of its own, so the rest of the layout has one kind of each. What the grid sets that those
//! parts of a description cannot say is in [`Expanded`], beside the town.

use std::collections::BTreeSet;

use tenure_core::geom::Point;
use tenure_core::layers::position::Side;

use super::super::{
    Block, Centreline, Error, Face, GatePlace, GatewayPlace, Layout, Lot, Mark, Meeting, Place,
    SlopedGrid, Street, StreetEnd, Strip, Town, WallCourse, WaterSite, Way,
};
use super::{check_works, fault, junctions, no_street, point, water};

/// The sides of a wall around the grid, counter-clockwise from its south-west corner.
const SIDES: [Face; 4] = [Face::South, Face::East, Face::North, Face::West];

/// A town whose grid is written out.
pub(in super::super) struct Expanded {
    /// The town, with the streets of its grid before its others, and no grid or blocks.
    pub(super) town: Town,
    /// The land within the centrelines of the outer streets of the grid, if there is one.
    pub(super) outline: Option<Vec<Point>>,
    /// The blocks of the grid.
    pub(super) blocks: Vec<GridBlock>,
    /// The streets of the grid, those that run north first.
    streets: Vec<GridStreet>,
    /// Whether the wall is around the grid.
    is_around: bool,
}

/// A block in a cell of the grid.
pub(super) struct GridBlock {
    pub(super) id: String,
    pub(super) mark: Option<Mark>,
    pub(super) external: Option<String>,
    pub(super) ring: Vec<Point>,
    /// Its rows of lots, which fill it.
    pub(super) rows: Vec<Strip>,
}

/// A street of the grid, by its two ends: first the southern or western one, where it starts.
struct GridStreet {
    id: String,
    /// The x of a street that runs north, or the y of one that runs east.
    at: i32,
    /// The side of the grid that each end is on.
    sides: [Face; 2],
    /// Where its outermost crossings are, along its axis.
    crossings: [i32; 2],
    /// The length of the road from each of those to a gate, which is 0 where there is none.
    roads: [u32; 2],
}

impl GridStreet {
    /// The street `street`, which ends on the sides `sides` and crosses the streets `crossed`.
    fn new(street: &Street, sides: [Face; 2], crossed: &[Street]) -> Self {
        let at = |street: Option<&Street>| street.map_or(0, |street| street.at);
        Self {
            id: street.id.clone(),
            at: street.at,
            sides,
            crossings: [at(crossed.first()), at(crossed.last())],
            roads: [0, 0],
        }
    }

    /// The distance `offset` from its first crossing, measured from its start. If that is past its last
    /// crossing, the error is the distance between the two.
    fn measured(&self, offset: u32) -> Result<u32, u32> {
        let length = self.crossings[0].abs_diff(self.crossings[1]);
        if offset > length {
            return Err(length);
        }
        Ok(self.roads[0] + offset)
    }

    /// The distance from its start of the point `at`, if that is on its road to a gate at either end.
    fn on_road(&self, at: Point) -> Option<u32> {
        let (across, along) = match self.sides[0] {
            Face::South => (at.x, at.y),
            _ => (at.y, at.x),
        };
        let [first, last] = self.crossings;
        let (before, after) = (first.abs_diff(along), last.abs_diff(along));
        if across != self.at {
            None
        } else if along < first && before < self.roads[0] {
            Some(self.roads[0] - before)
        } else if along > last && after < self.roads[1] {
            Some(self.roads[0] + before)
        } else {
            None
        }
    }
}

/// The street `id` of `streets`.
fn find<'s>(streets: &'s [GridStreet], id: &str) -> Option<&'s GridStreet> {
    streets.iter().find(|street| street.id == id)
}

/// The place among `streets` of the street `id`, and its end on the side `side` of the grid. The streets
/// off the grid are `ways`.
fn end(
    streets: &[GridStreet],
    ways: &[Way],
    id: &str,
    side: Face,
) -> Result<(usize, StreetEnd), Error> {
    let side_name = side.name();
    let Some(n) = streets.iter().position(|street| street.id == id) else {
        if ways.iter().any(|way| way.id == id) {
            return Err(fault(format!(
                "the street `{id}` is off the grid, so it has a start and an end, but no {side_name} \
                 end"
            )));
        }
        return Err(no_street(id));
    };
    match streets[n].sides.iter().position(|&other| other == side) {
        Some(0) => Ok((n, StreetEnd::Start)),
        Some(_) => Ok((n, StreetEnd::End)),
        None => Err(fault(format!("the street `{id}` has no {side_name} end"))),
    }
}

/// Writes out the grid of `town`.
pub(in super::super) fn expand(town: &Town) -> Result<Expanded, Error> {
    let mut town = town.clone();
    let has_grid =
        town.ways.is_empty() || !town.north_south.is_empty() || !town.east_west.is_empty();
    let mut grid = SlopedGrid::new(Point::new(0, 0), (1, 0))
        .north(std::mem::take(&mut town.north_south))
        .east(std::mem::take(&mut town.east_west));
    let north = grid.north.iter();
    let north = north.map(|street| GridStreet::new(street, [Face::South, Face::North], &grid.east));
    let east = grid.east.iter();
    let east = east.map(|street| GridStreet::new(street, [Face::West, Face::East], &grid.north));
    let mut streets: Vec<GridStreet> = north.chain(east).collect();

    let is_around = wall(&mut town, &mut grid, &mut streets)?;
    for gateway in &mut town.region.gateways {
        if let GatewayPlace::Side(side) = gateway.at {
            gateway.at = match end(&streets, &town.ways, &gateway.street, side)?.1 {
                StreetEnd::Start => GatewayPlace::Start,
                StreetEnd::End => GatewayPlace::End,
            };
            let id = format!("{}-{}-gateway", gateway.street, side.name());
            gateway.id.get_or_insert(id);
        }
    }
    let mut outline = None;
    if has_grid {
        add_streets(&mut town, &grid, &streets)?;
        let ([west, .., east], [south, .., north]) = (&grid.north[..], &grid.east[..]) else {
            unreachable!("a grid that is laid out has two streets each way")
        };
        outline = Some(rectangle((west.at, east.at), (south.at, north.at)));
    }
    measure_from_starts(&mut town, &streets)?;

    let mut cells = BTreeSet::new();
    let mut blocks = Vec::with_capacity(town.blocks.len());
    for described in std::mem::take(&mut town.blocks) {
        if !cells.insert((described.column, described.row)) {
            return Err(fault(format!(
                "the block `{}` is in a cell that has a block already",
                described.id
            )));
        }
        blocks.push(block(&grid, &streets, described)?);
    }
    Ok(Expanded {
        town,
        outline,
        blocks,
        streets,
        is_around,
    })
}

/// Gives the wall of `town` a line of its own if it is around the grid `grid`, and takes the streets
/// with gates at sides of the grid on to them, which are then at numbered crossings of the wall. Gives
/// whether the wall is around the grid.
fn wall(town: &mut Town, grid: &mut SlopedGrid, streets: &mut [GridStreet]) -> Result<bool, Error> {
    let Some(wall) = &mut town.wall else {
        return Ok(false);
    };
    let mut corners = None;
    if let WallCourse::AroundGrid { distance } = wall.course {
        let ([west, .., east], [south, .., north]) = (&grid.north[..], &grid.east[..]) else {
            return Err(fault(format!(
                "the wall `{}` is around the grid, but the town has none",
                wall.id
            )));
        };
        // How far the wall's centreline is outside that of an outer street.
        let out = |street: &Street| {
            let halves = street
                .width
                .div_ceil(2)
                .saturating_add(wall.width.div_ceil(2));
            i64::from(halves) + i64::from(distance)
        };
        let at = |street: &Street| i64::from(street.at);
        let sw = point(&wall.id, at(west) - out(west), at(south) - out(south))?;
        let ne = point(&wall.id, at(east) + out(east), at(north) + out(north))?;
        let line = Centreline::new(sw)
            .straight(Point::new(ne.x, sw.y))
            .straight(ne)
            .straight(Point::new(sw.x, ne.y))
            .straight(sw);
        wall.course = WallCourse::Along(line);
        corners = Some((sw, ne));
    }
    let described = wall.gates.clone();
    for gate in &mut wall.gates {
        let GatePlace::Side(side) = gate.at else {
            continue;
        };
        let (n, end) = end(streets, &town.ways, &gate.street, side)?;
        let Some((sw, ne)) = corners else {
            return Err(fault(format!(
                "the gate of the street `{}` is at the {} side of the grid, but the wall `{}` is not \
                 around the grid",
                gate.street,
                side.name(),
                wall.id
            )));
        };
        let street = &mut streets[n];
        let (to, along) = match side {
            Face::South => (Point::new(street.at, sw.y), sw.y),
            Face::North => (Point::new(street.at, ne.y), ne.y),
            Face::West => (Point::new(sw.x, street.at), sw.x),
            Face::East => (Point::new(ne.x, street.at), ne.x),
        };
        let road = &mut street.roads[end as usize];
        // A second gate at one end is refused with those at one crossing.
        if *road == 0 {
            *road = street.crossings[end as usize].abs_diff(along);
            grid.meets.push(Meeting {
                street: gate.street.clone(),
                end,
                to: to.into(),
            });
        }
        let at_start = GatePlace::Side(street.sides[0]);
        let has_first = described
            .iter()
            .any(|other| other.street == gate.street && other.at == at_start);
        gate.at = GatePlace::Crossing(1 + usize::from(end == StreetEnd::End && has_first));
        let id = format!("{}-{}-gate", gate.street, side.name());
        gate.id.get_or_insert(id);
    }
    Ok(corners.is_some())
}

/// Adds the streets of `grid` to `town` as streets off it, before its own, and their crossings. The works
/// on a part of a street are numbered on from its road to a gate.
fn add_streets(town: &mut Town, grid: &SlopedGrid, streets: &[GridStreet]) -> Result<(), Error> {
    let mut parts = grid.lay()?;
    for (way, street) in parts.ways.iter_mut().zip(streets) {
        let roads = street.roads.iter().filter(|&&road| road > 0).count();
        check_works(&way.id, &way.works, way.stretches.len() - roads)?;
        if street.roads[0] > 0 {
            for segment in way
                .works
                .iter_mut()
                .filter_map(|work| work.segment.as_mut())
            {
                *segment += 1;
            }
        }
    }
    let is_canon = |street: &Street| street.mark.unwrap_or(town.mark) == Mark::Canon;
    for (n, crossing) in parts.junctions.iter_mut().enumerate() {
        let (north, east) = (n / grid.east.len(), n % grid.east.len());
        let both = is_canon(&grid.north[north]) && is_canon(&grid.east[east]);
        crossing.mark = Some(if both { Mark::Canon } else { Mark::Placeholder });
    }
    parts.ways.append(&mut town.ways);
    parts.junctions.append(&mut town.junctions);
    (town.ways, town.junctions) = (parts.ways, parts.junctions);
    Ok(())
}

/// Changes the distances of the junctions, water and strips of `town` along `streets`, which are from
/// their first crossings, to be from their starts, which can be at gates. Junctions at points of their
/// roads to gates become junctions along them.
fn measure_from_starts(town: &mut Town, streets: &[GridStreet]) -> Result<(), Error> {
    for junction in &mut town.junctions {
        // Other streets can cross a road to a gate at a point of it.
        if let Place::Point(at) = junction.place
            && let Some((street, offset)) = streets
                .iter()
                .find_map(|street| Some((street.id.clone(), street.on_road(at)?)))
        {
            junction.place = Place::Along { street, offset };
        } else if let Place::Along { street, offset } = &mut junction.place
            && let Some(street) = find(streets, street)
        {
            *offset = street
                .measured(*offset)
                .map_err(|length| junctions::beyond(&junction.id, &street.id, length))?;
        }
    }
    for (n, water) in town.water.iter_mut().enumerate() {
        let of = water::water_id(n, water);
        if let WaterSite::Street { street, offset, .. } = &mut water.site
            && let Some(street) = find(streets, street)
        {
            *offset = street
                .measured(*offset)
                .map_err(|length| water::beyond(&of, *offset, &street.id, length))?;
        }
    }
    for strip in &mut town.strips {
        if let Some(street) = find(streets, &strip.way) {
            let from_start = |offset: u32| offset.saturating_add(street.roads[0]);
            strip.along = (from_start(strip.along.0), from_start(strip.along.1));
        }
    }
    Ok(())
}

/// A rectangle's ring, counter-clockwise from its south-west corner.
fn rectangle((west, east): (i32, i32), (south, north): (i32, i32)) -> Vec<Point> {
    vec![
        Point::new(west, south),
        Point::new(east, south),
        Point::new(east, north),
        Point::new(west, north),
    ]
}

/// The block `block`, with its rows of lots along `streets`, the streets of `grid`.
fn block(grid: &SlopedGrid, streets: &[GridStreet], block: Block) -> Result<GridBlock, Error> {
    let (column, row) = (block.column, block.row);
    let around = |streets: &[Street], n: usize| {
        let (before, after) = (streets.get(n)?, streets.get(n + 1)?);
        // The grid is laid out, so there is ground between them.
        let half = |street: &Street| street.width.div_ceil(2) as i32;
        Some((before.at + half(before), after.at - half(after)))
    };
    let (Some(across), Some(up)) = (around(&grid.north, column), around(&grid.east, row)) else {
        return Err(fault(format!(
            "the block `{}` is outside the grid",
            block.id
        )));
    };
    // Streets run east and north, so a block lies to the left of the street on its south and the street on
    // its east, and to the right of the others.
    let row_along = |face: Face, depth: u32, lots: Vec<Lot>| {
        let first_east = grid.north.len();
        let (n, side, (from, to)) = match face {
            Face::South => (first_east + row, Side::Left, across),
            Face::North => (first_east + row + 1, Side::Right, across),
            Face::West => (column, Side::Right, up),
            Face::East => (column + 1, Side::Left, up),
        };
        let street = &streets[n];
        let along = |at: i32| street.roads[0] + street.crossings[0].abs_diff(at);
        let along = (along(from), along(to));
        Strip::new(block.id.as_str(), street.id.as_str(), side, along, depth).lots(lots)
    };
    let depth_from = |face: Face| match face {
        Face::North | Face::South => up.0.abs_diff(up.1),
        Face::East | Face::West => across.0.abs_diff(across.1),
    };
    let rows = match block.layout {
        Layout::Row { face, lots } => vec![row_along(face, depth_from(face), lots)],
        Layout::BackToBack {
            face,
            depth,
            lots,
            back,
        } => {
            let whole = depth_from(face);
            if !(1..whole).contains(&depth) {
                return Err(fault(format!(
                    "the front row of the block `{}` is not from 1 to {} dm deep",
                    block.id,
                    whole - 1
                )));
            }
            vec![
                row_along(face, depth, lots),
                row_along(face.opposite(), whole - depth, back),
            ]
        }
    };
    if rows
        .iter()
        .flat_map(|row| &row.lots)
        .any(|lot| lot.depth.is_some())
    {
        return Err(fault(format!(
            "a lot of the block `{}` has a depth of its own",
            block.id
        )));
    }
    Ok(GridBlock {
        ring: rectangle(across, up),
        id: block.id,
        mark: block.mark,
        external: block.external,
        rows,
    })
}

/// The identifiers of the parts of a grid that are named for a side of it. Those of its crossings and of
/// its gates and gateways are given when it is written out.
impl Expanded {
    /// The identifier of the `n`th of the `count` segments of the street `way`, counting from 0. The one
    /// that reaches a gate at a side of the grid is not numbered, but the rest of the road to it is.
    pub(super) fn segment(&self, way: &str, n: usize, count: usize) -> String {
        let street = find(&self.streets, way);
        let [start, end] = street.map_or([false; 2], |street| street.roads.map(|road| road > 0));
        match street {
            Some(street) if start && n == 0 => format!("{way}-{}", street.sides[0].name()),
            Some(street) if end && n + 1 == count => format!("{way}-{}", street.sides[1].name()),
            _ => format!("{way}-{}", n + 1 - usize::from(start)),
        }
    }

    /// The identifier of the `n`th part of the wall `wall`, counting from 0.
    pub(super) fn wall_part(&self, wall: &str, n: usize) -> String {
        if self.is_around {
            format!("{wall}-{}", SIDES[n].name())
        } else {
            format!("{wall}-{}", n + 1)
        }
    }
}
