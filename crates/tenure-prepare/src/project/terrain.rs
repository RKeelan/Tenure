//! The extent of a survey, the wells, and the sheet of ground cut round the rivers and ponds.

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{
    Point, anticlockwise, at, cut, greatest, least, left, length, shift, sub, triangles, unit,
};
use tenure_buildings::site::Site;
use tenure_town::ground::{Channel, GRADE, end_walls};
use tenure_town::town::{Area, Terrain, Work};

use super::{cover, object};
use crate::access::{Bounds, WELL_STEP, bounds, overlaps_well};
use crate::effort::Effort;
use crate::layers::{Fortification, Layers, Survey, metres};
use crate::tree::Tree;
use crate::{check_outline, faulty};

/// The drawing of a town takes at most 200 rivers. Each pair can meet at either end.
const MOST_RIVERS: usize = 200;
/// As for a patch cut round ponds, bound the number of pieces after every cut.
const MOST_PIECES: usize = 10_000;

pub(super) struct Ground {
    /// The town alone, for its camera
    settled: Bounds,
    /// The town including distant ends of rivers, with a margin around it
    sheet: Bounds,
}

fn size(b: Bounds) -> f64 {
    greatest(
        20.0,
        greatest((b.east - b.west) / 10.0, (b.north - b.south) / 10.0),
    )
}

/// Adds a point to the survey. Like `bounds`, adding a zero margin makes a maximum of -0 positive.
fn include(extent: &mut Option<Bounds>, [x, y]: Point) {
    let b = extent.get_or_insert(Bounds {
        west: x,
        east: x,
        south: y,
        north: y,
    });
    b.west = least(b.west, x);
    b.east = greatest(b.east, x) + 0.0;
    b.south = least(b.south, y);
    b.north = greatest(b.north, y) + 0.0;
}

impl Ground {
    pub(super) fn new(layers: &Layers) -> Self {
        let mut settled = None;
        for &point in layers
            .parcels
            .iter()
            .flat_map(|p| &p.ring)
            .chain(layers.street_nodes.iter().map(|n| &n.at))
            .chain(layers.street_segments.iter().flat_map(|r| &r.via))
        {
            include(&mut settled, point);
        }
        for item in &layers.fortifications {
            match item {
                Fortification::TownWall { line, .. } => {
                    for &point in line {
                        include(&mut settled, point);
                    }
                }
                Fortification::Tower { at, .. } => include(&mut settled, *at),
                Fortification::Gate { .. } => {}
            }
        }
        for water in &layers.water {
            if let Some(Survey::Well { at }) = water.survey {
                include(&mut settled, at);
            }
        }
        let mut full = settled;
        for water in &layers.water {
            if let Some(Survey::River { line, .. }) = water.survey {
                for point in line {
                    include(&mut full, point);
                }
            }
        }
        let full = full.unwrap_or_else(|| bounds(&[[0.0, 0.0]], 0.0));
        let pad = 2.0 * size(full);
        let sheet = Bounds {
            west: full.west / 10.0 - pad,
            east: full.east / 10.0 + pad,
            south: full.south / 10.0 - pad,
            north: full.north / 10.0 + pad,
        };
        Self {
            settled: settled.unwrap_or(full),
            sheet,
        }
    }

    pub(super) fn overview(&self) -> [f64; 6] {
        let b = self.settled;
        [
            (b.west + b.east) / 20.0,
            0.0,
            (b.south + b.north) / 20.0,
            0.0,
            size(b),
            size(b),
        ]
    }

    pub(super) fn lay(
        &self,
        layers: &Layers,
        sites: &[Site],
        supplied: Option<Vec<Terrain>>,
        extra: &[Work],
        works: &mut Vec<Work>,
        effort: &mut Effort,
    ) -> Result<Vec<Terrain>, Failure> {
        let rivers = water(layers, sites, supplied.is_none(), works, effort)?;
        if let Some(terrain) = supplied {
            return Ok(terrain);
        }
        let ponds: Vec<_> = extra
            .iter()
            .filter_map(|work| match work {
                Work::Area(a) if a.kind == "water" && !a.banks && a.height < GRADE => Some(a),
                _ => None,
            })
            .collect();
        let Bounds {
            west,
            east,
            south,
            north,
        } = self.sheet;
        if rivers.is_empty() && ponds.is_empty() {
            let column = |x| vec![[x, south, GRADE], [x, north, GRADE]];
            return Ok(vec![Terrain {
                surface: "ground".into(),
                a: column(west),
                b: column(east),
            }]);
        }
        let mut terrain = Vec::new();
        let mut sheet = vec![vec![
            [west, south],
            [east, south],
            [east, north],
            [west, north],
        ]];
        for (i, river) in rivers.iter().enumerate() {
            let others: Vec<_> = rivers[..i]
                .iter()
                .chain(&rivers[i + 1..])
                .copied()
                .collect();
            for wall in end_walls(river, &others)? {
                side(&mut terrain, wall.p, wall.q, river.level, wall.top, effort)?;
            }
            sheet = open(sheet, river.ring, effort)?;
        }
        for pond in ponds {
            check_outline(&pond.ring)?;
            if pond.ring.is_empty() {
                return Err(faulty("Empty sequence"));
            }
            let ring = anticlockwise(&pond.ring);
            for (i, &p) in ring.iter().enumerate() {
                side(
                    &mut terrain,
                    *at(&ring, i + 1),
                    p,
                    pond.height,
                    [GRADE; 2],
                    effort,
                )?;
            }
            let n = pond.ring.len() as u64;
            effort.spend(n * 50, n)?;
            for t in triangles(&pond.ring) {
                let hole = anticlockwise(&t.map(|i| pond.ring[i]));
                sheet = open(sheet, &hole, effort)?;
            }
        }
        for (i, ring) in sheet.into_iter().enumerate() {
            cover(works, format!("ground-{i}"), "ground", ring, GRADE, effort)?;
        }
        Ok(terrain)
    }
}

/// Adds wells and rivers in survey order. A well can touch the edge of the nearest building's box,
/// so include a small margin beyond its step.
fn water<'a>(
    layers: &Layers,
    sites: &[Site],
    channels: bool,
    works: &'a mut Vec<Work>,
    effort: &mut Effort,
) -> Result<Vec<Channel<'a>>, Failure> {
    let mut buildings = None;
    let mut rivers = Vec::new();
    for entry in &layers.water {
        let id = &entry.id;
        match entry.survey {
            Some(Survey::Well { at }) => {
                let p = metres(at);
                let buildings = buildings.get_or_insert_with(|| {
                    Tree::new(sites.iter().map(|site| bounds(&site.ring, 0.0)))
                });
                let nearby = effort.touching(buildings, &bounds(&[p], WELL_STEP + 1e-6))?;
                for i in nearby {
                    let site = &sites[i];
                    effort.compare(1, site.ring.len() as u64)?;
                    if overlaps_well(&site.ring, p) {
                        return Err(faulty(format!("Well {id} overlaps {}", site.id)));
                    }
                }
                effort.add(1)?;
                works.push(Work::Object(object(
                    id.clone(),
                    "well",
                    p,
                    0.02,
                    [1.0, 0.0],
                )));
            }
            Some(Survey::River { line, width, level }) => {
                if !channels {
                    continue;
                }
                let [a, b] = line.map(metres);
                let delta = sub(b, a);
                if length(delta) == 0.0 || width <= 0.0 {
                    return Err(faulty(format!("Invalid river {id}")));
                }
                if rivers.len() == MOST_RIVERS {
                    return Err(faulty("Too many rivers"));
                }
                let normal = left(unit(delta));
                let h = width / 20.0;
                let ring = vec![
                    shift(a, normal, -h),
                    shift(b, normal, -h),
                    shift(b, normal, h),
                    shift(a, normal, h),
                ];
                effort.add(1)?;
                effort.hold(16, 4)?;
                rivers.push(works.len());
                works.push(Work::Area(Area {
                    id: id.clone(),
                    kind: "water".into(),
                    ring,
                    height: level.unwrap_or(-1.0),
                    banks: true,
                }));
            }
            None => return Err(faulty(format!("Missing water survey {id}"))),
        }
    }
    Ok(rivers
        .into_iter()
        .map(|i| {
            let Work::Area(area) = &works[i] else {
                unreachable!()
            };
            Channel {
                ring: &area.ring,
                level: area.height,
            }
        })
        .collect())
}

/// A piece of the side of a pond or the end wall of a river
fn side(
    terrain: &mut Vec<Terrain>,
    p: Point,
    q: Point,
    bottom: f64,
    top: [f64; 2],
    effort: &mut Effort,
) -> Result<(), Failure> {
    effort.hold(200, 1)?;
    let column = |[x, y]: Point, z| vec![[x, y, bottom], [x, y, greatest(z, bottom)]];
    terrain.push(Terrain {
        surface: "ground".into(),
        a: column(p, top[0]),
        b: column(q, top[1]),
    });
    Ok(())
}

/// Cut out a river or a triangle of a pond. Count each piece even if a later hole removes it.
fn open(
    pieces: Vec<Vec<Point>>,
    hole: &[Point],
    effort: &mut Effort,
) -> Result<Vec<Vec<Point>>, Failure> {
    let mut next = Vec::new();
    for piece in pieces {
        effort.compare(1, piece.len() as u64)?;
        next.extend(cut(&[piece], hole));
        if next.len() > MOST_PIECES {
            return Err(faulty("Too many pieces of ground"));
        }
    }
    Ok(next)
}
