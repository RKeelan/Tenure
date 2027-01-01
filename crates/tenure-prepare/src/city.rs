//! The authored layers of a city, including works drawn as plain blocks.
//!
//! Coordinates are in decimetres in the layers and metres in the blocks.

use std::collections::{BTreeMap, BTreeSet};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

use serde::Deserialize;
use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{Point, dot, left, length, order, shift, sub, unit};
use tenure_buildings::names::Names;
use tenure_buildings::text_word;

use crate::access::{bounds, distance};
use crate::effort::Effort;
use crate::faulty;
use crate::layers::{Fortification, Layers, MOST_BUILDINGS, Structure, metres};
use crate::outdoors::corridor;
use crate::project::Block;
use crate::tree::Tree;

/// The records needed to draw a city. Its waterworks can include aqueducts and tanks in addition to
/// the wells and rivers of a town survey.
#[derive(Clone, Debug, Default)]
pub struct City {
    /// The layers other than water
    pub layers: Layers,
    pub water: Vec<Water>,
}

/// A waterwork in the record of the city.
#[derive(Clone, Debug, Deserialize)]
pub struct Water {
    pub id: String,
    pub kind: String,
    /// What stands on the site. An underground pipe has no works.
    #[serde(default)]
    pub works: Vec<String>,
    pub line: Option<[Point; 2]>,
    pub width: Option<f64>,
    pub at: Option<Point>,
}

/// Reads the seven files in the city's `authored` directory that the reference towns use.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_city(city: &Path) -> Result<City, Failure> {
    fn layer<T: serde::de::DeserializeOwned>(city: &Path, name: &str) -> Result<Vec<T>, Failure> {
        let path = city.join("authored").join(format!("{name}.jsonl"));
        let file = File::open(&path).map_err(|e| faulty(format!("{}: {e}", path.display())))?;
        let mut rows = Vec::new();
        for (i, line) in BufReader::new(file).lines().enumerate() {
            let at = || format!("{}:{}", path.display(), i + 1);
            let line = line.map_err(|e| faulty(format!("{}: {e}", at())))?;
            if !line.trim().is_empty() {
                let row =
                    serde_json::from_str(&line).map_err(|e| faulty(format!("{}: {e}", at())))?;
                rows.push(row);
            }
        }
        Ok(rows)
    }
    let layers = Layers {
        structures: layer(city, "structures")?,
        establishments: layer(city, "establishments")?,
        parcels: layer(city, "parcels")?,
        street_nodes: layer(city, "street-nodes")?,
        street_segments: layer(city, "street-segments")?,
        fortifications: layer(city, "fortifications")?,
        ..Layers::default()
    };
    layers.check()?;
    Ok(City {
        layers,
        water: layer(city, "water")?,
    })
}

/// A stable visual seed for each distinct structure of the city.
pub fn visual_seeds(city: &str, structures: &[Structure]) -> Result<Names<u32>, Failure> {
    let mut seen = BTreeSet::new();
    let unique = structures
        .iter()
        .map(|s| &s.id)
        .filter(|id| seen.insert(*id));
    let pairs = unique.map(|id| (id.clone(), text_word(&format!("{city}/{id}"))));
    Names::new(pairs.collect()).map_err(|e| faulty(e.to_string()))
}

fn around(p: Point, axis: Point, size: f64, depth: f64) -> [Point; 4] {
    corridor(
        shift(p, axis, -size / 2.0),
        shift(p, axis, size / 2.0),
        depth,
    )
}

fn block(id: String, kind: &str, outline: [Point; 4], height: f64) -> Block {
    Block {
        id,
        kind: kind.into(),
        ring: outline.map(metres).to_vec(),
        height,
    }
}

/// How far the centre of each flanking tower is from the gate, in decimetres.
const OFFSET: f64 = 75.0;

/// Plain blocks for the walls, towers and gates of a city. A wall ends at the axes of the towers.
pub fn fortification_blocks(items: &[Fortification]) -> Result<Vec<Block>, Failure> {
    use Fortification::{Gate, Tower, TownWall};

    let mut records = BTreeMap::new();
    let mut gates: BTreeMap<_, Vec<f64>> = BTreeMap::new();
    for item in items {
        let id = match item {
            Gate { id, on } => {
                gates.entry(&on.along).or_default().push(on.offset);
                id
            }
            TownWall { id, .. } | Tower { id, .. } => id,
        };
        records.entry(id).or_insert(item);
    }
    for offsets in gates.values_mut() {
        offsets.sort_by(|&a, &b| order(a, b));
    }
    let mut blocks = Vec::new();
    for item in items {
        match item {
            Tower { id, at } => blocks.push(block(
                id.clone(),
                "tower",
                around(*at, [1.0, 0.0], 50.0, 50.0),
                9.0,
            )),
            Gate { id, on } => {
                let Some(TownWall { line: [a, b], .. }) = records.get(&on.along) else {
                    return Err(faulty(format!("Gate {id} has no wall")));
                };
                let axis = unit(sub(*b, *a));
                for (name, side) in [("a", -OFFSET), ("b", OFFSET)] {
                    let p = shift(*a, axis, on.offset + side);
                    blocks.push(block(
                        format!("{id}-{name}"),
                        "gate",
                        around(p, axis, 40.0, 45.0),
                        9.0,
                    ));
                }
            }
            TownWall {
                id,
                line: [a, b],
                width,
            } => {
                let offsets = gates.get(id).map_or(&[][..], Vec::as_slice);
                if blocks.len() + offsets.len() + 1 > MOST_BUILDINGS {
                    return Err(faulty("Too many buildings"));
                }
                let d = sub(*b, *a);
                let axis = unit(d);
                let ends = offsets
                    .iter()
                    .map(|offset| offset - OFFSET)
                    .chain([length(d)]);
                let mut start = 0.0;
                for (i, end) in ends.enumerate() {
                    let ring = corridor(shift(*a, axis, start), shift(*a, axis, end), *width);
                    blocks.push(block(format!("{id}-{i}"), "town-wall", ring, 6.0));
                    if let Some(&offset) = offsets.get(i) {
                        start = offset + OFFSET;
                    }
                }
            }
        }
        if blocks.len() > MOST_BUILDINGS {
            return Err(faulty("Too many buildings"));
        }
    }
    Ok(blocks)
}

/// Plain blocks for waterworks above ground. A point close to a wall is moved towards the nearest
/// street. In a tie the first street in the survey wins.
pub fn water_blocks(items: &[Water], layers: &Layers) -> Result<Vec<Block>, Failure> {
    let nodes: BTreeMap<_, _> = layers
        .street_nodes
        .iter()
        .map(|node| (&node.id, node.at))
        .collect();
    let roads: Vec<_> = layers
        .street_segments
        .iter()
        .filter_map(|r| Some([*nodes.get(&r.from)?, *nodes.get(&r.to)?]))
        .collect();
    let buildings: Vec<_> = layers
        .structures
        .iter()
        .filter(|b| b.height > 0.0)
        .collect();
    let boxes = Tree::new(buildings.iter().map(|b| bounds(&b.footprint, 0.0)));
    let mut effort = Effort::default();
    let mut blocks = Vec::new();
    for water in items.iter().filter(|w| !w.works.is_empty()) {
        if blocks.len() >= MOST_BUILDINGS {
            return Err(faulty("Too many buildings"));
        }
        let Water { id, kind, .. } = water;
        if let Some([a, b]) = water.line {
            let width = water
                .width
                .filter(|&n| n != 0.0)
                .ok_or_else(|| faulty(format!("Missing width of {id}")))?;
            blocks.push(block(id.clone(), kind, corridor(a, b, width), 5.0));
            continue;
        }
        let missing = || faulty(format!("Missing size of {kind} {id}"));
        let mut p = water.at.ok_or_else(missing)?;
        let (size, depth, height) = match kind.as_str() {
            "well" => (14.0, 14.0, 0.9),
            "public-well" => (20.0, 20.0, 0.9),
            "fountain" => (30.0, 18.0, 1.1),
            "water-tower" => (22.0, 22.0, 6.0),
            "distribution-tank" => (50.0, 50.0, 3.5),
            _ => return Err(missing()),
        };
        let mut axis = [1.0, 0.0];
        for i in effort.touching(&boxes, &bounds(&[p], depth / 2.0))? {
            let outline = &buildings[i].footprint;
            effort.compare(1, outline.len() as u64)?;
            if distance(p, outline) < depth / 2.0 {
                effort.cross(1, roads.len() as u64 * 2)?;
                let nearest = roads
                    .iter()
                    .min_by(|a, b| order(distance(p, *a), distance(p, *b)));
                if let Some(&[a, b]) = nearest {
                    axis = unit(sub(b, a));
                    let normal = left(axis);
                    let d = dot(normal, sub(a, p));
                    let side = if d == 0.0 { d } else { d.signum() };
                    p = shift(p, normal, side * (depth / 2.0 + 1.0));
                }
                break;
            }
        }
        blocks.push(block(
            id.clone(),
            kind,
            around(p, axis, size, depth),
            height,
        ));
    }
    Ok(blocks)
}
