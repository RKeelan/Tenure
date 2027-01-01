//! Wall stretches between the gate towers, and the direction of the walks through a tower.

use std::collections::BTreeMap;

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{Point, cross, dot, length, on, order, shift, sub, unit};
use tenure_buildings::numbers::round;
use tenure_town::town::{Object, Work};

use super::object;
use crate::access::{Segment, bounds};
use crate::effort::Effort;
use crate::faulty;
use crate::land::written;
use crate::layers::{Fortification, metres};
use crate::tree::Tree;

/// The survey stops the wall at each of the two gate tower axes.
const HALF_GATE: f64 = 5.86;

fn tower(
    id: &str,
    at: Point,
    walls: &[Segment],
    tree: &Tree,
    effort: &mut Effort,
) -> Result<Object, Failure> {
    // Test a wider box than the tolerance in on(), including at a diagonal end.
    let nearby = effort.touching(tree, &bounds(&[at], 0.000_002))?;
    effort.cross(1, nearby.len() as u64)?;
    let mut walks = nearby
        .into_iter()
        .map(|i| walls[i])
        .filter(|&[a, b]| on(a, b, at))
        .flatten()
        .map(|p| sub(p, at))
        .filter(|&d| length(d) != 0.0)
        .map(unit);
    let (Some(a), Some(b), None) = (walks.next(), walks.next(), walks.next()) else {
        return Err(faulty(format!("Expected two wall walks at {id}")));
    };
    let mut tower = object(id.into(), "tower", metres(at), 0.0, b);
    let turn = dot(a, b);
    if turn < -0.99999 {
        return Ok(tower);
    }
    if turn.abs() > 1e-6 {
        return Err(faulty(format!("Unsupported tower angle at {id}")));
    }
    tower.axis = if cross(a, b) < 0.0 { a } else { b };
    tower.part = Some("corner-tower".into());
    Ok(tower)
}

pub(super) fn lay(
    defences: &[Fortification],
    works: &mut Vec<Work>,
    effort: &mut Effort,
) -> Result<(), Failure> {
    let mut walls = Vec::new();
    let mut gates: BTreeMap<&str, Vec<(f64, &str)>> = BTreeMap::new();
    for item in defences {
        match item {
            Fortification::TownWall { line, .. } => walls.push(*line),
            Fortification::Gate { id, on } => {
                gates.entry(&on.along).or_default().push((on.offset, id))
            }
            Fortification::Tower { .. } => {}
        }
    }
    for list in gates.values_mut() {
        list.sort_by(|a, b| order(a.0, b.0));
    }
    let tree = Tree::new(walls.iter().map(|wall| bounds(wall, 0.0)));
    for item in defences {
        if let Fortification::Tower { id, at } = item {
            effort.add(1)?;
            works.push(Work::Object(tower(id, *at, &walls, &tree, effort)?));
        }
        let Fortification::TownWall { id, line, width } = item else {
            continue;
        };
        let [a, b] = line.map(metres);
        let delta = sub(b, a);
        let total = length(delta);
        let axis = delta.map(|d| d / total);
        let position = |d| shift(a, axis, d);
        let stretch = |start: f64, end: f64| {
            if end <= start {
                return Err(faulty(format!("Invalid wall opening {id}")));
            }
            let name = format!("{id}-{}", written(round(start * 100.0)));
            let mut wall = object(name, "town-wall", position((start + end) / 2.0), 0.0, axis);
            wall.length = end - start;
            wall.width = width / 10.0;
            Ok(Work::Object(wall))
        };
        let mut start = 0.0;
        for &(offset, gate) in gates.get(id.as_str()).into_iter().flatten() {
            let d = offset / 10.0;
            effort.add(2)?;
            works.push(stretch(start, d - HALF_GATE)?);
            works.push(Work::Object(object(
                gate.into(),
                "gate",
                position(d),
                0.0,
                axis,
            )));
            start = d + HALF_GATE;
        }
        effort.add(1)?;
        works.push(stretch(start, total)?);
    }
    Ok(())
}
