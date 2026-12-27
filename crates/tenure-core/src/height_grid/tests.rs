use super::*;
use crate::layers::terrain::{Breakline, SpotHeight, Terrace};

fn p(x: i32, y: i32) -> Point {
    Point::new(x, y)
}

fn plane(width: i32, height: i32) -> Rect {
    Rect::new(p(0, 0), p(width, height))
}

fn spot(x: i32, y: i32, height: i32) -> SpotHeight {
    SpotHeight {
        at: p(x, y),
        height,
    }
}

fn line(vertices: &[(i32, i32, i32)]) -> Breakline {
    Breakline {
        vertices: vertices.iter().map(|&(x, y, h)| (p(x, y), h)).collect(),
    }
}

fn square(x0: i32, y0: i32, x1: i32, y1: i32, height: i32) -> Terrace {
    Terrace {
        ring: vec![p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)],
        height,
    }
}

/// A breakline at `height` along the whole of the line x = `x` in a plane `extent` high.
fn meridian(x: i32, extent: i32, height: i32) -> Breakline {
    line(&[(x, 0, height), (x, extent, height)])
}

fn rows(grid: &HeightGrid) -> Vec<Vec<i32>> {
    grid.heights()
        .chunks(grid.columns() as usize)
        .map(<[i32]>::to_vec)
        .collect()
}

/// SplitMix64, for repeatable synthetic terrain.
struct Sequence(u64);

impl Sequence {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        lo + (self.next() % (hi - lo + 1) as u64) as i32
    }
}

/// Valid terrain on a square plane `size` decimetres on a side: spot heights on a jittered lattice
/// of `spacing`, east-west breaklines in bands, and square terraces between the bands, kept apart
/// so that nothing crosses and no vertex lies on an edge or inside a terrace.
fn synthetic(size: i32, spacing: i32, seed: u64) -> (Rect, Terrain) {
    let mut seq = Sequence(seed);
    let band = 10 * spacing;
    let jitter = spacing / 4;
    let mut terrain = Terrain::default();

    // A breakline across the plane in the middle of each band, wandering within a quarter spacing.
    let mut y = band / 2;
    while y < size {
        let mut vertices = Vec::new();
        let mut x = 0;
        while x <= size {
            vertices.push((x, y + seq.range(-jitter, jitter), seq.range(0, 4000)));
            x += spacing;
        }
        terrain.breaklines.push(line(&vertices));
        y += band;
    }

    // A terrace in some of the gaps between bands, a few spacings square.
    let mut terraces = Vec::new();
    let mut ty = band;
    while ty < size {
        let mut tx = band / 2;
        while tx + 3 * spacing < size {
            if seq.range(0, 2) == 0 {
                let (x0, y0) = (tx, ty - spacing);
                terraces.push((x0, y0, x0 + 2 * spacing, y0 + 2 * spacing));
                terrain.terraces.push(square(
                    x0,
                    y0,
                    x0 + 2 * spacing,
                    y0 + 2 * spacing,
                    seq.range(500, 3500),
                ));
            }
            tx += band;
        }
        ty += band;
    }

    // Spot heights away from the breakline bands and terraces.
    let mut sy = spacing / 2;
    while sy < size {
        let mut sx = spacing / 2;
        while sx < size {
            let at = (
                sx + seq.range(-jitter, jitter),
                sy + seq.range(-jitter, jitter),
            );
            let off_band = (at.1 - band / 2)
                .rem_euclid(band)
                .min(band - (at.1 - band / 2).rem_euclid(band))
                > 2 * jitter;
            let off_terrace = terraces.iter().all(|&(x0, y0, x1, y1)| {
                at.0 < x0 - jitter || at.0 > x1 + jitter || at.1 < y0 - jitter || at.1 > y1 + jitter
            });
            if off_band && off_terrace {
                terrain
                    .spot_heights
                    .push(spot(at.0, at.1, seq.range(-200, 4200)));
            }
            sx += spacing;
        }
        sy += spacing;
    }
    (plane(size, size), terrain)
}

/// Every height lies between the least and greatest authored heights, and every cell whose centre
/// is strictly inside a terrace is at the terrace's height.
fn check_bake(grid: &HeightGrid, terrain: &Terrain) {
    let authored: Vec<i32> = terrain
        .spot_heights
        .iter()
        .map(|s| s.height)
        .chain(terrain.terraces.iter().map(|t| t.height))
        .chain(
            terrain
                .breaklines
                .iter()
                .flat_map(|b| b.vertices.iter().map(|v| v.1)),
        )
        .collect();
    let lo = *authored.iter().min().unwrap();
    let hi = *authored.iter().max().unwrap();
    assert!(grid.heights().iter().all(|&h| (lo..=hi).contains(&h)));
    for terrace in &terrain.terraces {
        let bounds = Rect::of_points(&terrace.ring).unwrap();
        let (c0, r0) = grid.cell_at(bounds.min()).unwrap();
        let (c1, r1) = grid
            .cell_at(bounds.max())
            .unwrap_or((grid.columns() - 1, grid.rows() - 1));
        for row in r0..=r1 {
            for column in c0..=c1 {
                if locate(grid.cell_centre(column, row), &terrace.ring) == Location::Inside {
                    assert_eq!(grid.height(column, row), Some(terrace.height));
                }
            }
        }
    }
}

/// The same terrain with its features in reverse order, breaklines reversed and terrace rings
/// reversed and rotated.
fn reordered(terrain: &Terrain) -> Terrain {
    let mut t = terrain.clone();
    t.spot_heights.reverse();
    t.breaklines.reverse();
    for b in &mut t.breaklines {
        b.vertices.reverse();
    }
    t.terraces.reverse();
    for (k, terrace) in t.terraces.iter_mut().enumerate() {
        terrace.ring.reverse();
        let n = terrace.ring.len();
        terrace.ring.rotate_left(k % n);
    }
    t
}

#[test]
fn one_spot_height_sets_every_cell() {
    let terrain = Terrain {
        spot_heights: vec![spot(123, 77, 4567)],
        ..Terrain::default()
    };
    let grid = HeightGrid::bake(plane(400, 300), &terrain).unwrap();
    assert_eq!((grid.columns(), grid.rows()), (10, 8));
    assert!(grid.heights().iter().all(|&h| h == 4567));
}

#[test]
fn three_spot_heights_give_a_plane_inside_their_triangle() {
    // h = 1000 + 3x - 2y centimetres, with x and y in decimetres.
    let h = |x: i32, y: i32| 1000 + 3 * x - 2 * y;
    let corners = [p(100, 100), p(1900, 300), p(500, 1900)];
    let terrain = Terrain {
        spot_heights: corners
            .iter()
            .map(|c| spot(c.x, c.y, h(c.x, c.y)))
            .collect(),
        ..Terrain::default()
    };
    let grid = HeightGrid::bake(plane(2000, 2000), &terrain).unwrap();
    let mut inside = 0;
    for row in 0..grid.rows() {
        for column in 0..grid.columns() {
            let c = grid.cell_centre(column, row);
            if locate(c, &corners) != Location::Outside {
                inside += 1;
                assert_eq!(grid.height(column, row), Some(h(c.x, c.y)), "{c:?}");
            }
        }
    }
    assert!(inside > 900);
    check_bake(&grid, &terrain);
}

#[test]
fn halves_round_upwards() {
    // Between 0 and 1 cm over 40 dm, a cell centre 20 dm along is exactly half a centimetre.
    let terrain = Terrain {
        breaklines: vec![
            meridian(0, 80, 0),
            meridian(40, 80, 1),
            meridian(80, 80, -1),
        ],
        ..Terrain::default()
    };
    let grid = HeightGrid::bake(plane(80, 80), &terrain).unwrap();
    // Column 0 is 0.5 cm, rounded up to 1; column 1 is 0, halfway between 1 and -1.
    assert_eq!(rows(&grid), vec![vec![1, 0], vec![1, 0]]);
    assert_eq!(round_div(-1, 2), 0);
    assert_eq!(round_div(-3, 2), -1);
    assert_eq!(round_div(5, 2), 3);
    assert_eq!(
        round_div(i128::from(i64::MAX) * 4 + 1, 4),
        i128::from(i64::MAX)
    );
}

#[test]
fn a_terrace_is_flat_inside_and_slopes_away() {
    let terrain = Terrain {
        terraces: vec![square(100, 100, 300, 300, 500)],
        spot_heights: vec![
            spot(0, 0, 0),
            spot(400, 0, 0),
            spot(400, 400, 0),
            spot(0, 400, 0),
        ],
        ..Terrain::default()
    };
    let grid = HeightGrid::bake(plane(400, 400), &terrain).unwrap();
    for row in 0..10 {
        for column in 0..10 {
            let h = grid.height(column, row).unwrap();
            if (3..7).contains(&row) && (3..7).contains(&column) {
                assert_eq!(h, 500);
            } else {
                assert!((0..=500).contains(&h));
            }
        }
    }
    // West of the terrace, centres 20 dm from the plane's edge are a fifth of the way up.
    for row in 3..7 {
        assert_eq!(grid.height(0, row), Some(100));
    }
    check_bake(&grid, &terrain);
}

#[test]
fn interpolation_does_not_reach_across_a_ridge() {
    let terrain = Terrain {
        breaklines: vec![
            meridian(0, 400, 0),
            meridian(200, 400, 1000),
            meridian(400, 400, 0),
        ],
        ..Terrain::default()
    };
    let grid = HeightGrid::bake(plane(400, 400), &terrain).unwrap();
    let expected = vec![100, 300, 500, 700, 900, 900, 700, 500, 300, 100];
    assert!(rows(&grid).iter().all(|r| *r == expected));
}

#[test]
fn two_close_breaklines_make_a_step() {
    // A 5 m bank between x = 19.9 m and x = 20.1 m.
    let terrain = Terrain {
        breaklines: vec![
            meridian(0, 400, 0),
            meridian(199, 400, 0),
            meridian(201, 400, 500),
            meridian(400, 400, 500),
        ],
        ..Terrain::default()
    };
    let grid = HeightGrid::bake(plane(400, 400), &terrain).unwrap();
    let expected = vec![0, 0, 0, 0, 0, 500, 500, 500, 500, 500];
    assert!(rows(&grid).iter().all(|r| *r == expected));
}

#[test]
fn a_breakline_holds_the_ground_where_spot_heights_alone_would_not() {
    // A valley floor at 0 from (0, 200) to (400, 200), between banks at 1000 cm on the plane's
    // corners and at (200, 120) and (200, 280). As a breakline the floor is an edge; as spot
    // heights at its ends it is not, since the banks' short diagonal is the Delaunay edge.
    let banks = vec![
        spot(0, 0, 1000),
        spot(400, 0, 1000),
        spot(400, 400, 1000),
        spot(0, 400, 1000),
        spot(200, 120, 1000),
        spot(200, 280, 1000),
    ];
    let with_line = Terrain {
        spot_heights: banks.clone(),
        breaklines: vec![line(&[(0, 200, 0), (400, 200, 0)])],
        ..Terrain::default()
    };
    let mut ends = banks;
    ends.extend([spot(0, 200, 0), spot(400, 200, 0)]);
    let with_spots = Terrain {
        spot_heights: ends,
        ..Terrain::default()
    };
    let a = HeightGrid::bake(plane(400, 400), &with_line).unwrap();
    let b = HeightGrid::bake(plane(400, 400), &with_spots).unwrap();
    // The centre of cell (5, 5), (220, 220), lies in the triangle from the floor to (200, 280)
    // with the breakline, and in the one from (200, 120) and (200, 280) to (400, 200) without.
    assert_eq!(a.height(5, 5), Some(250));
    assert_eq!(b.height(5, 5), Some(900));
}

#[test]
fn a_breakline_follows_its_own_slope() {
    // A floor along y = 200 between banks: rows 4 and 5 have centres 20 dm from it, and the
    // ground rises 1000 cm over 200 dm to the banks.
    let terrain = Terrain {
        spot_heights: vec![
            spot(0, 0, 1000),
            spot(400, 0, 1000),
            spot(400, 400, 1000),
            spot(0, 400, 1000),
        ],
        breaklines: vec![line(&[(0, 200, 0), (400, 200, 0)])],
        ..Terrain::default()
    };
    let grid = HeightGrid::bake(plane(400, 400), &terrain).unwrap();
    assert!(rows(&grid)[4].iter().all(|&h| h == 100));
    assert!(rows(&grid)[5].iter().all(|&h| h == 100));
}

#[test]
fn beyond_the_hull_the_ground_levels_out() {
    // Two spot heights: the hull is the segment between them, and every cell lies beyond it.
    let terrain = Terrain {
        spot_heights: vec![spot(100, 200, 0), spot(300, 200, 1000)],
        ..Terrain::default()
    };
    let grid = HeightGrid::bake(plane(400, 400), &terrain).unwrap();
    let r = rows(&grid);
    for row in 0..10 {
        assert_eq!(r[row], r[9 - row], "symmetric about the segment");
        assert!(r[row].windows(2).all(|w| w[0] <= w[1]), "rising eastwards");
    }
    // Beside the segment's ends the ground is level with them.
    assert_eq!(r[4][0], 0);
    assert_eq!(r[5][9], 1000);
    check_bake(&grid, &terrain);
}

#[test]
fn the_edge_points_take_the_height_of_the_nearest_point_of_the_hull() {
    // A 1.2 km plane has edge points every 256 m. The terrain is a level line from (300 m, 600 m)
    // to (900 m, 600 m) rising from 0 to 6000 cm, so the edge point at (512 m, 0) is nearest the
    // point (512 m, 600 m) on it, at 2120 cm, and the cell beneath it is at that height too.
    let terrain = Terrain {
        breaklines: vec![line(&[(3000, 6000, 0), (9000, 6000, 6000)])],
        ..Terrain::default()
    };
    let grid = HeightGrid::bake(plane(12000, 12000), &terrain).unwrap();
    let work = Work::new(MOST_STEPS);
    let inputs = Inputs::gather(plane(12000, 12000), &terrain, &work).unwrap();
    let pieces = hull_pieces(&inputs, &work).unwrap();
    assert_eq!(hull_height(p(5120, 0), &inputs, &pieces), 2120);
    assert_eq!(hull_height(p(0, 0), &inputs, &pieces), 0);
    assert_eq!(hull_height(p(12000, 3000), &inputs, &pieces), 6000);
    // Cell (127, 0) has its centre at (510 m, 2 m), almost on the edge point.
    let h = grid.height(127, 0).unwrap();
    assert!((2100..=2120).contains(&h), "{h}");
}

#[test]
fn the_grid_rounds_the_plane_up_to_whole_cells() {
    let grid = HeightGrid::flat(Rect::new(p(-100, 50), p(-15, 91)), 7).unwrap();
    assert_eq!(grid.origin(), p(-100, 50));
    assert_eq!((grid.columns(), grid.rows()), (3, 2));
    assert_eq!(grid.cell_centre(2, 1), p(0, 110));
    assert_eq!(grid.cell_at(p(-100, 50)), Some((0, 0)));
    assert_eq!(grid.cell_at(p(-61, 89)), Some((0, 0)));
    assert_eq!(grid.cell_at(p(-60, 90)), Some((1, 1)));
    assert_eq!(grid.cell_at(p(19, 129)), Some((2, 1)));
    assert_eq!(grid.cell_at(p(20, 90)), None);
    assert_eq!(grid.cell_at(p(-101, 90)), None);
    assert_eq!(grid.cell_at(p(0, 49)), None);
    assert_eq!(grid.height(2, 1), Some(7));
    assert_eq!(grid.height(3, 0), None);
    assert_eq!(grid.height(0, 2), None);
}

#[test]
fn input_order_does_not_change_the_grid() {
    let (plane, terrain) = synthetic(4000, 400, 5);
    let grid = HeightGrid::bake(plane, &terrain).unwrap();
    assert_eq!(HeightGrid::bake(plane, &reordered(&terrain)).unwrap(), grid);
    // Repeating a vertex in another feature, at the same height, changes nothing either.
    let mut doubled = terrain.clone();
    doubled.spot_heights.push(SpotHeight {
        at: terrain.breaklines[0].vertices[3].0,
        height: terrain.breaklines[0].vertices[3].1,
    });
    doubled.breaklines.push(Breakline {
        vertices: terrain.breaklines[0].vertices[2..4].to_vec(),
    });
    assert_eq!(HeightGrid::bake(plane, &doubled).unwrap(), grid);
}

#[test]
fn a_kilometre_plane_bakes() {
    let (plane, terrain) = synthetic(10_000, 400, 1);
    assert!(terrain.spot_heights.len() > 400);
    assert!(!terrain.terraces.is_empty());
    let grid = HeightGrid::bake(plane, &terrain).unwrap();
    assert_eq!((grid.columns(), grid.rows()), (250, 250));
    check_bake(&grid, &terrain);
    assert_eq!(HeightGrid::bake(plane, &reordered(&terrain)).unwrap(), grid);
}

#[test]
fn a_bake_stops_wherever_its_steps_run_out() {
    let (plane, terrain) = synthetic(10_000, 400, 1);
    let bake = |terrain: &Terrain, most: u64| {
        let work = Work::new(most);
        HeightGrid::bake_within(plane, terrain, &work).map(|grid| (grid, most - work.left()))
    };
    let (grid, steps) = bake(&terrain, MOST_STEPS).unwrap();
    // The steps do not depend on the order of the features, and are all needed.
    assert_eq!(bake(&reordered(&terrain), steps).unwrap(), (grid, steps));
    for part in 0..50 {
        let most = steps * part / 50;
        assert_eq!(bake(&terrain, most).err(), Some(BakeError::TooComplex));
    }
    assert_eq!(bake(&terrain, steps - 1).err(), Some(BakeError::TooComplex));
}

#[test]
fn terrain_that_would_take_too_long_is_refused() {
    // Each breakline is compared with every other, since they are too long to tell apart by place.
    let breaklines = (0..20_000).map(|x| meridian(x, 100_000, 0)).collect();
    let terrain = Terrain {
        breaklines,
        ..Terrain::default()
    };
    let baked = HeightGrid::bake(plane(100_000, 100_000), &terrain);
    assert_eq!(baked.unwrap_err(), BakeError::TooComplex);
}

#[test]
#[ignore = "a full-size bake, for the nightly run"]
fn a_ten_kilometre_plane_bakes() {
    let (plane, terrain) = synthetic(100_000, 400, 2);
    let start = std::time::Instant::now();
    let grid = HeightGrid::bake(plane, &terrain).unwrap();
    eprintln!(
        "baked {} spot heights, {} breaklines and {} terraces to {} cells in {:?}",
        terrain.spot_heights.len(),
        terrain.breaklines.len(),
        terrain.terraces.len(),
        grid.heights().len(),
        start.elapsed()
    );
    assert_eq!((grid.columns(), grid.rows()), (2500, 2500));
    check_bake(&grid, &terrain);
}

#[test]
fn bad_planes_are_rejected() {
    let terrain = Terrain {
        spot_heights: vec![spot(0, 0, 0)],
        ..Terrain::default()
    };
    let bake = |r: Rect| HeightGrid::bake(r, &terrain).unwrap_err();
    assert_eq!(
        bake(Rect::new(p(0, 0), p(0, 10))),
        BakeError::Plane(PlaneError::Empty)
    );
    assert_eq!(
        bake(Rect::new(p(0, 0), p(40 * 4096 + 1, 10))),
        BakeError::Plane(PlaneError::TooLarge {
            columns: 4097,
            rows: 1
        })
    );
    assert!(HeightGrid::flat(Rect::new(p(0, 0), p(40 * 4096, 40 * 4096)), 0).is_ok());
    let limit = crate::geom::COORD_LIMIT;
    assert_eq!(
        bake(Rect::new(p(limit - 50, 0), p(limit, 10))),
        BakeError::Plane(PlaneError::OutOfRange)
    );
    assert_eq!(
        bake(Rect::new(p(i32::MIN, 0), p(i32::MIN + 10, 10))),
        BakeError::Plane(PlaneError::OutOfRange)
    );
}

#[test]
fn bad_terrain_is_rejected() {
    let bake = |terrain: Terrain| HeightGrid::bake(plane(1000, 1000), &terrain).unwrap_err();
    let spots = |s: Vec<SpotHeight>| Terrain {
        spot_heights: s,
        ..Terrain::default()
    };
    let lines = |b: Vec<Breakline>| Terrain {
        breaklines: b,
        ..Terrain::default()
    };
    use TerrainFeature as F;

    assert_eq!(bake(Terrain::default()), BakeError::NoTerrain);
    assert_eq!(
        bake(spots(vec![spot(0, 0, 0), spot(1001, 5, 0)])),
        BakeError::OutsidePlane {
            feature: F::SpotHeight(1),
            point: p(1001, 5)
        }
    );
    assert_eq!(
        bake(spots(vec![spot(0, 0, HEIGHT_LIMIT + 1)])),
        BakeError::HeightOutOfRange {
            feature: F::SpotHeight(0),
            height: HEIGHT_LIMIT + 1
        }
    );
    assert!(HeightGrid::bake(plane(10, 10), &spots(vec![spot(0, 0, -HEIGHT_LIMIT)])).is_ok());
    assert_eq!(
        bake(spots(vec![spot(5, 5, 1), spot(9, 9, 0), spot(5, 5, 2)])),
        BakeError::ConflictingHeights {
            point: p(5, 5),
            first: (F::SpotHeight(0), 1),
            second: (F::SpotHeight(2), 2)
        }
    );
    assert_eq!(
        bake(lines(vec![line(&[(5, 5, 0)])])),
        BakeError::TooFewVertices {
            feature: F::Breakline(0)
        }
    );
    assert_eq!(
        bake(lines(vec![line(&[(5, 5, 0), (5, 5, 0), (9, 9, 0)])])),
        BakeError::ZeroLengthSegment {
            feature: F::Breakline(0),
            point: p(5, 5)
        }
    );
    let bowtie = Terrace {
        ring: vec![p(0, 0), p(100, 100), p(100, 0), p(0, 100)],
        height: 0,
    };
    assert_eq!(
        bake(Terrain {
            terraces: vec![square(0, 0, 50, 50, 0), bowtie],
            ..Terrain::default()
        }),
        BakeError::InvalidTerrace {
            feature: F::Terrace(1),
            error: RingError::SelfIntersection {
                first: 0,
                second: 2
            }
        }
    );
    // A clockwise ring is a valid terrace.
    let clockwise = Terrace {
        ring: vec![p(0, 0), p(0, 100), p(100, 100), p(100, 0)],
        height: 0,
    };
    assert!(
        HeightGrid::bake(
            plane(1000, 1000),
            &Terrain {
                terraces: vec![clockwise],
                ..Terrain::default()
            }
        )
        .is_ok()
    );
    assert_eq!(
        bake(Terrain {
            spot_heights: vec![spot(50, 0, 0)],
            breaklines: vec![line(&[(0, 0, 0), (100, 0, 0)])],
            ..Terrain::default()
        }),
        BakeError::VertexOnSegment {
            vertex: F::SpotHeight(0),
            point: p(50, 0),
            segment: F::Breakline(0)
        }
    );
    // Collinear overlap shows up as a vertex on the other segment.
    assert_eq!(
        bake(lines(vec![
            line(&[(0, 0, 0), (100, 0, 0)]),
            line(&[(50, 0, 0), (200, 0, 0)])
        ])),
        BakeError::VertexOnSegment {
            vertex: F::Breakline(1),
            point: p(50, 0),
            segment: F::Breakline(0)
        }
    );
    assert_eq!(
        bake(Terrain {
            terraces: vec![square(100, 100, 200, 200, 0)],
            breaklines: vec![line(&[(0, 150, 0), (300, 150, 0)])],
            ..Terrain::default()
        }),
        BakeError::CrossingSegments {
            first: F::Breakline(0),
            second: F::Terrace(0)
        }
    );
    assert_eq!(
        bake(Terrain {
            terraces: vec![square(100, 100, 200, 200, 0)],
            spot_heights: vec![spot(150, 150, 0)],
            ..Terrain::default()
        }),
        BakeError::VertexInsideTerrace {
            vertex: F::SpotHeight(0),
            point: p(150, 150),
            terrace: F::Terrace(0)
        }
    );
    // A breakline may end on a terrace's corner at the terrace's height, and share its edges.
    assert!(
        HeightGrid::bake(
            plane(1000, 1000),
            &Terrain {
                terraces: vec![square(100, 100, 200, 200, 70)],
                breaklines: vec![line(&[(0, 0, 0), (100, 100, 70), (200, 100, 70)])],
                ..Terrain::default()
            }
        )
        .is_ok()
    );
}

#[test]
fn errors_describe_themselves() {
    use TerrainFeature as F;
    let cases: Vec<(BakeError, &str)> = vec![
        (BakeError::Plane(PlaneError::Empty), "the plane has no area"),
        (
            BakeError::Plane(PlaneError::TooLarge {
                columns: 5000,
                rows: 2,
            }),
            "the plane needs 5000 by 2 cells, more than 4096 on a side",
        ),
        (
            BakeError::Plane(PlaneError::OutOfRange),
            "the plane is beyond the coordinate limit",
        ),
        (BakeError::NoTerrain, "there is no terrain"),
        (BakeError::TooComplex, "the terrain is too complex to bake"),
        (
            BakeError::OutsidePlane {
                feature: F::SpotHeight(2),
                point: p(1, -2),
            },
            "spot height 2 has a vertex outside the plane at (1, -2)",
        ),
        (
            BakeError::HeightOutOfRange {
                feature: F::Terrace(0),
                height: 2_000_000,
            },
            "terrace 0 has a height of 2000000 cm, beyond the limit",
        ),
        (
            BakeError::InvalidTerrace {
                feature: F::Terrace(1),
                error: RingError::TooFewVertices,
            },
            "terrace 1 is not a simple polygon: TooFewVertices",
        ),
        (
            BakeError::TooFewVertices {
                feature: F::Breakline(3),
            },
            "breakline 3 has fewer than two vertices",
        ),
        (
            BakeError::ZeroLengthSegment {
                feature: F::Breakline(0),
                point: p(5, 5),
            },
            "breakline 0 repeats the vertex at (5, 5)",
        ),
        (
            BakeError::ConflictingHeights {
                point: p(5, 6),
                first: (F::SpotHeight(0), 1),
                second: (F::Breakline(1), 2),
            },
            "spot height 0 gives 1 cm and breakline 1 gives 2 cm at (5, 6)",
        ),
        (
            BakeError::VertexOnSegment {
                vertex: F::SpotHeight(0),
                point: p(5, 0),
                segment: F::Breakline(0),
            },
            "the vertex of spot height 0 at (5, 0) lies on an edge of breakline 0",
        ),
        (
            BakeError::CrossingSegments {
                first: F::Terrace(0),
                second: F::Breakline(0),
            },
            "an edge of terrace 0 crosses an edge of breakline 0",
        ),
        (
            BakeError::VertexInsideTerrace {
                vertex: F::SpotHeight(0),
                point: p(5, 5),
                terrace: F::Terrace(0),
            },
            "the vertex of spot height 0 at (5, 5) lies inside terrace 0",
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
    }
}

#[test]
fn the_hull_drops_collinear_vertices() {
    assert_eq!(convex_hull(&[]), Vec::<Point>::new());
    assert_eq!(convex_hull(&[p(1, 1)]), vec![p(1, 1)]);
    assert_eq!(
        convex_hull(&[p(0, 0), p(1, 1), p(2, 2)]),
        vec![p(0, 0), p(2, 2)]
    );
    let mut square = vec![
        p(0, 0),
        p(0, 5),
        p(0, 10),
        p(5, 0),
        p(5, 5),
        p(10, 0),
        p(10, 10),
    ];
    square.sort();
    assert_eq!(
        convex_hull(&square),
        vec![p(0, 0), p(10, 0), p(10, 10), p(0, 10)]
    );
}

mod image {
    use super::*;

    fn encode(
        width: u32,
        height: u32,
        colour: png::ColorType,
        depth: png::BitDepth,
        data: &[u8],
    ) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(colour);
        encoder.set_depth(depth);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(data)
            .unwrap();
        out
    }

    fn sixteen_bit(width: u32, levels: &[u16]) -> Vec<u8> {
        let data: Vec<u8> = levels.iter().flat_map(|v| v.to_be_bytes()).collect();
        let height = levels.len() as u32 / width;
        encode(
            width,
            height,
            png::ColorType::Grayscale,
            png::BitDepth::Sixteen,
            &data,
        )
    }

    const SCALE: HeightScale = HeightScale {
        offset: -500,
        step: 10,
    };

    #[test]
    fn pixels_map_to_cells_with_the_top_row_north() {
        // Three columns and two rows of 4 m cells.
        let png = sixteen_bit(3, &[0, 1, 2, 100, 200, u16::MAX]);
        let grid = HeightGrid::from_png(plane(120, 80), &png, SCALE).unwrap();
        assert_eq!((grid.columns(), grid.rows()), (3, 2));
        assert_eq!(
            rows(&grid),
            vec![vec![500, 1500, 654_850], vec![-500, -490, -480]]
        );
    }

    #[test]
    fn wrong_images_are_rejected() {
        let read = |png: &[u8]| HeightGrid::from_png(plane(120, 80), png, SCALE).unwrap_err();
        assert_eq!(
            read(&sixteen_bit(2, &[0; 4])),
            HeightImageError::WrongSize {
                expected: (3, 2),
                found: (2, 2)
            }
        );
        assert_eq!(
            read(&encode(
                3,
                2,
                png::ColorType::Grayscale,
                png::BitDepth::Eight,
                &[0; 6]
            )),
            HeightImageError::NotSixteenBit { bits: 8 }
        );
        assert_eq!(
            read(&encode(
                3,
                2,
                png::ColorType::Rgb,
                png::BitDepth::Sixteen,
                &[0; 36]
            )),
            HeightImageError::NotGreyscale
        );
        assert_eq!(
            read(&encode(
                3,
                2,
                png::ColorType::GrayscaleAlpha,
                png::BitDepth::Sixteen,
                &[0; 24]
            )),
            HeightImageError::NotGreyscale
        );
        assert!(matches!(read(b"not a png"), HeightImageError::Decode(_)));
        let mut truncated = sixteen_bit(3, &[7; 6]);
        truncated.truncate(truncated.len() - 20);
        assert!(matches!(read(&truncated), HeightImageError::Decode(_)));
    }

    #[test]
    fn bad_scales_and_planes_are_rejected() {
        let png = sixteen_bit(3, &[0; 6]);
        let read = |r: Rect, scale| HeightGrid::from_png(r, &png, scale).unwrap_err();
        assert_eq!(
            read(plane(120, 80), HeightScale { offset: 0, step: 0 }),
            HeightImageError::InvalidStep { step: 0 }
        );
        assert_eq!(
            read(
                plane(120, 80),
                HeightScale {
                    offset: 0,
                    step: 16
                }
            ),
            HeightImageError::HeightOutOfRange {
                lowest: 0,
                highest: 1_048_560
            }
        );
        assert_eq!(
            read(
                plane(120, 80),
                HeightScale {
                    offset: -HEIGHT_LIMIT - 1,
                    step: 1
                }
            ),
            HeightImageError::HeightOutOfRange {
                lowest: -1_000_001,
                highest: -934_466
            }
        );
        assert_eq!(
            read(plane(0, 80), SCALE),
            HeightImageError::Plane(PlaneError::Empty)
        );
        assert!(
            HeightGrid::from_png(
                plane(120, 80),
                &png,
                HeightScale {
                    offset: -HEIGHT_LIMIT,
                    step: 15
                }
            )
            .is_ok()
        );
    }

    #[test]
    fn image_errors_describe_themselves() {
        let cases = [
            (
                HeightImageError::Plane(PlaneError::Empty),
                "the plane has no area",
            ),
            (
                HeightImageError::InvalidStep { step: -1 },
                "the height step -1 cm is not positive",
            ),
            (
                HeightImageError::HeightOutOfRange {
                    lowest: 0,
                    highest: 2_000_000,
                },
                "the height scale runs from 0 cm to 2000000 cm, beyond the limit",
            ),
            (
                HeightImageError::Decode("bad".to_string()),
                "the height image could not be read: bad",
            ),
            (
                HeightImageError::NotGreyscale,
                "the height image is not greyscale",
            ),
            (
                HeightImageError::NotSixteenBit { bits: 8 },
                "the height image has 8-bit samples, not 16-bit",
            ),
            (
                HeightImageError::WrongSize {
                    expected: (3, 2),
                    found: (4, 5),
                },
                "the height image is 4 by 5 pixels but the grid is 3 by 2 cells",
            ),
        ];
        for (error, text) in cases {
            assert_eq!(error.to_string(), text);
        }
    }
}
