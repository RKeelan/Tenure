//! The blocks between streets of any shape, cut into lots.

use tenure_core::document::Id;
use tenure_core::geom::{Location, Point, locate};
use tenure_core::layers::cadastre::{CityBlock, CityBlockRecord};
use tenure_core::layers::position::{Position, Span};
use tenure_core::random::{Seed, Stream, text_key};

use super::super::{Building, CutReport, Error, Lot, Mark, PlotLot, Plots, Spot};
use super::buildings::{self, Standing, structure_id};
use super::land::Taken;
use super::walls::PlacedWall;
use super::{Builder, Face, Grid, Ground, external, fault, id, lot_features, parcel_id, quarters};
use crate::block::{self, Block, Cut, Enclosed, Kind, LOTS, ListFault, Street, Wanted};
use crate::strip::LEAST_SIZE;

/// A segment of a street: its identifier, that of its street, and its line and width.
type Segment<'a> = (Id, &'a str, Street);

/// The segments of the town's streets, on the grid and off it.
pub(super) struct Segments<'a> {
    ids: Vec<Id>,
    /// The identifier of the street that each is part of.
    pub(super) of: Vec<&'a str>,
    pub(super) streets: Vec<Street>,
}

/// The segments of the streets of the grid, with those to its gates in the wall `wall`.
fn on_grid<'a>(grid: &Grid<'a>, wall: Option<&PlacedWall<'_>>) -> Result<Vec<Segment<'a>>, Error> {
    let north = (0..grid.north_south.len()).map(|n| (true, n));
    let east = (0..grid.east_west.len()).map(|n| (false, n));
    let mut segments = Vec::new();
    for (runs_north, n) in north.chain(east) {
        let (street, _) = grid.street(runs_north, n);
        let nodes = grid.nodes(runs_north, n).into_iter();
        let points: Vec<Point> = nodes
            .map(|(at, _, _)| grid.point(runs_north, n, at))
            .collect();
        let mut add = |segment: &str, from: Point, to: Point| -> Result<(), Error> {
            let line = vec![from, to];
            let width = street.width;
            segments.push((id(segment)?, street.id.as_str(), Street { line, width }));
            Ok(())
        };
        for (i, pair) in points.windows(2).enumerate() {
            add(&Grid::segment(street, i), pair[0], pair[1])?;
        }
        let ends = if runs_north {
            [Face::South, Face::North]
        } else {
            [Face::West, Face::East]
        };
        for (side, end) in ends.into_iter().zip([points[0], points[points.len() - 1]]) {
            let mut gates = wall.into_iter().flat_map(|wall| &wall.gates);
            if let Some(gate) = gates.find(|gate| gate.is_at(&street.id, side)) {
                let [from, to] = side.road(end, gate.at);
                add(&Grid::to_gate(street, side), from, to)?;
            }
        }
    }
    Ok(segments)
}

/// Adds the town's blocks between streets of any shape, those of its quarters included, among the
/// streets of the grid and those with the segments `off_grid` and those to the gates of the wall `wall`,
/// with every lot in them, and takes their land.
pub(super) fn add<'a>(
    builder: &mut Builder<'_>,
    grid: &Grid<'a>,
    wall: Option<&PlacedWall<'_>>,
    off_grid: Vec<Segment<'a>>,
    taken: &mut Taken,
) -> Result<(), Error> {
    let town = builder.town;
    if town.plots.is_empty() && town.quarters.is_empty() {
        return Ok(());
    }
    let mut segments = on_grid(grid, wall)?;
    segments.extend(off_grid);
    let mut all = Segments {
        ids: Vec::with_capacity(segments.len()),
        of: Vec::with_capacity(segments.len()),
        streets: Vec::with_capacity(segments.len()),
    };
    for (id, of, street) in segments {
        all.ids.push(id);
        all.of.push(of);
        all.streets.push(street);
    }
    let enclosed = block::enclosed(&all.streets);
    for plots in &town.plots {
        let found = find(&enclosed, &plots.id, plots.inside)?;
        let laid = cut(plots, &enclosed.blocks[found], &all.streets)?;
        place(builder, &laid, &all, taken)?;
    }
    for quarter in &town.quarters {
        quarters::add(builder, quarter, &enclosed, &all, taken)?;
    }
    Ok(())
}

/// The place among `enclosed` of the block `id`, which is around the point `inside`.
pub(super) fn find(enclosed: &Enclosed, id: &str, inside: Point) -> Result<usize, Error> {
    let holds = |ring: &[Point]| locate(inside, ring) != Location::Outside;
    let found = enclosed.blocks.iter().position(|block| holds(&block.ring));
    found.ok_or_else(|| {
        let why = if enclosed.cramped.iter().any(|face| holds(face)) {
            "has no room between its streets"
        } else {
            "is not around a point in a block between streets"
        };
        fault(format!("the block `{id}` {why}"))
    })
}

/// Whether `lot`, which is described as a kind of lot, has something that only a lot of its own can.
pub(super) fn is_sized(lot: &Lot) -> bool {
    lot.id.is_some() || lot.width.is_some() || lot.depth.is_some()
}

/// A block that is cut into lots.
pub(super) struct Laid<'a> {
    pub(super) id: String,
    pub(super) mark: Option<Mark>,
    pub(super) external: Option<&'a String>,
    pub(super) cut: Cut,
    /// The parcel of each lot, and the lot as it is described.
    pub(super) lots: Vec<(Id, &'a Lot)>,
}

/// Cuts the block `plots`, whose land is `found`, among the street segments `streets`.
fn cut<'a>(plots: &'a Plots, found: &Block, streets: &[Street]) -> Result<Laid<'a>, Error> {
    let of = |what: &str| fault(format!("the block `{}` {what}", plots.id));
    let lots = plots.mix.iter().map(|kind| &kind.lot).chain([&plots.open]);
    if lots.clone().any(is_sized) {
        return Err(of(
            "has a kind of lot with an identifier, a width or a depth",
        ));
    }
    let listed = plots.lots.iter().map(|listed| &listed.lot);
    for building in lots.chain(listed).flat_map(|lot| &lot.buildings) {
        buildings::check_shape(&format!("a building of the block `{}`", plots.id), building)?;
    }
    let cut = if plots.lots.is_empty() {
        let mix: Vec<Kind> = plots.mix.iter().map(|kind| kind.size).collect();
        let mut stream = Stream::new(Seed(plots.seed), text_key(&plots.id), 0, LOTS);
        block::cut(&found.ring, streets, &mix, &mut stream)
            .map_err(|_| of("does not have a simple ring"))?
    } else if plots.mix.is_empty() {
        cut_listed(plots, &found.ring, streets)?
    } else {
        return Err(of("has both a mix and a list of lots"));
    };
    // Open ground is numbered after the lots of a list.
    let mut open = plots.lots.len();
    let described = |(n, lot): (usize, &block::Lot)| -> Result<(Id, &'a Lot), Error> {
        let (described, number): (&Lot, usize) = match lot.kind {
            Some(place) if !plots.lots.is_empty() => (&plots.lots[place].lot, place + 1),
            Some(kind) => (&plots.mix[kind].lot, n + 1),
            None if plots.lots.is_empty() => (&plots.open, n + 1),
            None => {
                open += 1;
                (&plots.open, open)
            }
        };
        Ok((parcel_id(described, &plots.id, number)?, described))
    };
    let lots = cut.lots.iter().enumerate().map(described);
    let lots = lots.collect::<Result<_, _>>()?;
    Ok(Laid {
        id: plots.id.clone(),
        mark: plots.mark,
        external: plots.external.as_ref(),
        cut,
        lots,
    })
}

/// Adds the block `laid` and its lots, which front some of the street segments `segments`, and takes its
/// land.
pub(super) fn place(
    builder: &mut Builder<'_>,
    laid: &Laid<'_>,
    segments: &Segments<'_>,
    taken: &mut Taken,
) -> Result<(), Error> {
    let cut = &laid.cut;
    if !taken.is_free(&cut.ring) {
        return Err(fault(format!(
            "the block `{}` is on the land of the wall, of water or of another block",
            laid.id
        )));
    }
    let reports = cut.reports.iter().map(|report| CutReport {
        block: laid.id.clone(),
        what: report.what,
        at: report.at,
    });
    builder.cut_reports.extend(reports);

    let block = id(&laid.id)?;
    let mark = laid.mark.unwrap_or(builder.town.mark);
    let record = CityBlockRecord {
        generation: 0,
        ring: cut.ring.clone(),
    };
    let reference = external(laid.external)?;
    builder.add::<CityBlock>(block.clone(), mark, reference, record)?;
    for (lot, (parcel, described)) in cut.lots.iter().zip(&laid.lots) {
        let standing = stand(lot, parcel, &described.buildings)?;
        let place = CutLot {
            block: &block,
            lot,
            footprints: standing.iter().map(|s| s.footprint.clone()).collect(),
            standing,
            ids: &segments.ids,
            streets: &segments.streets,
        };
        let mark = described.mark.unwrap_or(mark);
        lot_features(builder, &place, parcel, described, mark)?;
    }
    taken.take(cut.ring.clone());
    Ok(())
}

/// Cuts the block `plots`, whose ring is `ring`, into the lots of its list.
fn cut_listed(plots: &Plots, ring: &[Point], streets: &[Street]) -> Result<Cut, Error> {
    let name = |n: usize| {
        let parcel = parcel_id(&plots.lots[n].lot, &plots.id, n + 1);
        parcel.map(|parcel| format!("`{parcel}`"))
    };
    let mut wanted = Vec::with_capacity(plots.lots.len());
    for (n, PlotLot { lot, at }) in plots.lots.iter().enumerate() {
        let width = lot.width.unwrap_or_default();
        if width < LEAST_SIZE || lot.depth.is_some_and(|depth| depth < LEAST_SIZE) {
            return Err(fault(format!(
                "the lot {} is not at least {LEAST_SIZE} dm wide and deep",
                name(n)?
            )));
        }
        let (depth, at) = (lot.depth, *at);
        wanted.push(Wanted {
            width,
            depth,
            at,
            along: None,
        });
    }
    block::cut_listed(ring, streets, &wanted).map_err(|error| match error {
        ListFault::Ring(_) => fault(format!(
            "the block `{}` does not have a simple ring",
            plots.id
        )),
        ListFault::NoPlace(lots) => match lots.into_iter().map(name).collect::<Result<Vec<_>, _>>()
        {
            Ok(lots) => fault(format!(
                "the block `{}` has no place for its lots {}",
                plots.id,
                lots.join(", ")
            )),
            Err(error) => error,
        },
    })
}

/// Places the buildings `buildings` on the lot `lot`, whose parcel is `parcel`, each in turn. One that
/// there is no room for beside those before it, with the ways to them and to the open ground behind a
/// passage, is left out, but the first then stands as though it had no place of its own, and is refused
/// if there is no room for that.
fn stand(lot: &block::Lot, parcel: &Id, buildings: &[Building]) -> Result<Vec<Standing>, Error> {
    let mut standing: Vec<Standing> = Vec::with_capacity(buildings.len());
    let kept = |standing: &[Standing]| -> Vec<Vec<Point>> {
        let kept = standing.iter().filter(|standing| !standing.left_out);
        kept.map(|kept| kept.footprint.clone()).collect()
    };
    let ways = |kept: &[Vec<Point>]| {
        let footprints: Vec<&[Point]> = kept.iter().map(Vec::as_slice).collect();
        let doors = buildings::ways(&lot.ring, lot.front(), &footprints).ok()?;
        lot.is_open_beside(&footprints).then_some(doors)
    };
    for (n, building) in buildings.iter().enumerate() {
        let structure = structure_id(parcel, n)?;
        let depth = building.depth;
        let whole = || lot.footprint(depth.unwrap_or_else(|| lot.depth()));
        let footprint = if let Some(corners) = &building.footprint {
            let point = |corner: Spot| {
                let point = lot.corner(corner.along, corner.back);
                point.ok_or_else(|| fault(format!("a corner of `{structure}` is off its lot")))
            };
            buildings::cornered(&structure, building, corners, point).ok()
        } else if building.is_whole_width() {
            whole()
        } else {
            lot.footprint_at((building.along, building.width), building.back, depth)
        };
        standing.push(Standing {
            structure,
            left_out: footprint.is_none(),
            footprint: footprint.unwrap_or_default(),
            door: None,
        });
        let is_first_whole = n == 0 && building.is_whole_width();
        let fits = !standing[n].left_out && (is_first_whole || ways(&kept(&standing)).is_some());
        if fits {
            continue;
        }
        let instead = if n == 0 && building.footprint.is_none() {
            whole()
        } else {
            None
        };
        if n == 0 && instead.is_none() {
            let place = if lot.has_passage() {
                " on the open ground behind its passage"
            } else {
                ""
            };
            return Err(fault(format!(
                "there is no room for the building `{}`{place}",
                standing[n].structure
            )));
        }
        standing[n].left_out = instead.is_none();
        standing[n].footprint = instead.unwrap_or_default();
    }
    if buildings::need_ways(buildings)
        && let Some(doors) = ways(&kept(&standing))
    {
        let kept = standing.iter_mut().zip(buildings);
        let kept = kept.filter(|(standing, _)| !standing.left_out);
        for ((standing, building), door) in kept.zip(doors) {
            standing.door = (!building.is_whole_width()).then_some(door);
        }
    }
    Ok(standing)
}

/// A lot of a block that was cut from a mix or a list.
struct CutLot<'a> {
    block: &'a Id,
    lot: &'a block::Lot,
    /// Its buildings, and the footprint of each, which is empty for one that is left out.
    standing: Vec<Standing>,
    footprints: Vec<Vec<Point>>,
    ids: &'a [Id],
    streets: &'a [Street],
}

impl Ground for CutLot<'_> {
    fn block(&self) -> &Id {
        self.block
    }

    fn ring(&self) -> Vec<Point> {
        self.lot.ring.clone()
    }

    fn frontage(&self) -> Vec<Span<Id>> {
        let frontage = self.lot.frontage.iter();
        frontage
            .map(|frontage| Span {
                along: self.ids[frontage.street].clone(),
                side: frontage.side,
                from: frontage.from,
                to: frontage.to,
            })
            .collect()
    }

    fn entrance(
        &self,
        structure: &Id,
        footprint: &[Point],
        door: Option<Point>,
    ) -> Result<Position<Id>, Error> {
        let entrance = if let Some(door) = door {
            self.lot.entrance_near(self.streets, footprint, door)
        } else {
            self.lot.entrance(self.streets, footprint)
        };
        entrance
            .map(|entrance| Position {
                along: self.ids[entrance.street].clone(),
                side: entrance.side,
                offset: entrance.offset,
            })
            .ok_or_else(|| fault(format!("`{structure}` is on a lot that is on no street")))
    }

    fn buildings(&self, _: &Id, _: &[Building]) -> Result<Vec<Standing>, Error> {
        Ok(self.standing.clone())
    }

    fn point(&self, parcel: &Id, spot: Spot) -> Result<Point, Error> {
        let point = self.lot.point(spot.along, spot.back, &self.footprints);
        point.ok_or_else(|| {
            fault(format!(
                "a point is on the lot `{parcel}`, which is on no street to measure it from"
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{Gate, Street as Road, Town, Wall};
    use super::super::{Along, walls};
    use super::*;

    #[test]
    fn the_segments_of_the_grid_run_as_they_do_in_the_document() {
        let gate = |street: &str, side| Gate::new(street, side, "gate");
        let wall = Wall::new("wall", "town-wall", 400, 20)
            .gate(gate("north-road", Face::South))
            .gate(gate("north-road", Face::North))
            .gate(gate("east-road", Face::West))
            .gate(gate("east-road", Face::East));
        let town = Town {
            north_south: vec![
                Road::new("west-lane", 0, 40, "road"),
                Road::new("north-road", 900, 60, "road"),
            ],
            east_west: vec![
                Road::new("south-lane", 0, 40, "road"),
                Road::new("east-road", 700, 60, "road"),
            ],
            wall: Some(wall),
            ..Town::default()
        };
        let grid = Grid {
            north_south: &town.north_south,
            east_west: &town.east_west,
            junctions: Along::new(),
        };
        let wall = walls::place(&town, &grid, town.wall.as_ref().unwrap()).unwrap();
        let layers = town.layers().unwrap();
        let streets = &layers.physical.streets;
        let segments = on_grid(&grid, Some(&wall)).unwrap();
        assert_eq!(segments.len(), 8);
        for (id, of, street) in segments {
            assert!(id.as_str().starts_with(of));
            let handle = streets.segments.handle(id.as_str()).unwrap();
            let (_, segment) = streets.segments.get(handle).unwrap();
            let ends = [segment.from, segment.to].map(|node| {
                let (_, (at, _)) = streets.nodes.get(node).unwrap();
                at
            });
            assert_eq!(street.line, ends, "{id}");
        }
    }
}
