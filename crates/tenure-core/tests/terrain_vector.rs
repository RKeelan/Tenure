//! A checked-in test vector for terrain baking: a small terrain with every kind of feature and
//! ground beyond its hull, and the grid it bakes to, in `fixtures/terrain-vector.txt`.
//!
//! Run with `TENURE_UPDATE_FIXTURES=1` to rewrite the file from the current bake.

use std::fmt::Write;
use std::path::PathBuf;

use tenure_core::geom::{Point, Rect};
use tenure_core::height_grid::HeightGrid;
use tenure_core::layers::terrain::{Breakline, SpotHeight, Terrace, Terrain};

fn terrain() -> Terrain {
    let p = Point::new;
    Terrain {
        terraces: vec![Terrace {
            ring: vec![
                p(300, 300),
                p(500, 300),
                p(500, 450),
                p(400, 520),
                p(300, 450),
            ],
            height: 800,
        }],
        spot_heights: [
            (150, 150, 300),
            (850, 100, 50),
            (520, 700, 600),
            (950, 750, 400),
        ]
        .into_iter()
        .map(|(x, y, height)| SpotHeight {
            at: p(x, y),
            height,
        })
        .collect(),
        breaklines: vec![
            Breakline {
                vertices: vec![(p(100, 700), 200), (p(300, 450), 800)],
            },
            Breakline {
                vertices: vec![(p(600, 0), 100), (p(700, 300), 150), (p(900, 600), 120)],
            },
        ],
    }
}

/// The grid as text: its columns and rows, then a line of heights for each row from the north.
fn render(grid: &HeightGrid) -> String {
    let mut out = format!("{} {}\n", grid.columns(), grid.rows());
    for row in grid.heights().chunks(grid.columns() as usize).rev() {
        let line: Vec<String> = row.iter().map(i32::to_string).collect();
        writeln!(out, "{}", line.join(" ")).unwrap();
    }
    out
}

#[test]
fn the_bake_matches_the_checked_in_vector() {
    let plane = Rect::new(Point::new(0, 0), Point::new(1000, 800));
    let grid = HeightGrid::bake(plane, &terrain()).unwrap();
    let text = render(&grid);
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/terrain-vector.txt");
    if std::env::var_os("TENURE_UPDATE_FIXTURES").is_some_and(|v| v == "1") {
        std::fs::write(&path, &text).unwrap();
    }
    let expected = std::fs::read(&path).unwrap();
    assert!(
        expected == text.as_bytes(),
        "the bake differs from {}; run with TENURE_UPDATE_FIXTURES=1 to rewrite it",
        path.display()
    );
}
