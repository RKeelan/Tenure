//! Lays out the land of a town: the paths and fences of its yards, then what stands and grows there.

use std::collections::{BTreeMap, BTreeSet};

use tenure_buildings::catalogue::Part;
use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{Point, edge, left, length, shift, sub, unit};
use tenure_buildings::names::Names;
use tenure_town::town::{Area, Object, Parcel, Town, Work};

use crate::access::{Gate, Well, bounds};
use crate::crowd::{Barriers, MARGIN, Shape, barrier, barrier_of, meets};
use crate::effort::Effort;
use crate::fences::lay_fences;
use crate::index::{Facing, Index};
use crate::lanes::lay_lanes;
use crate::layers::{Layers, metres};
use crate::lots::{Lot, classify};
use crate::outdoors::{Outdoors, Stance, corridor};
use crate::planting::{Grounds, MOST_AROUND};
use crate::routes::{Notice, lay_routes, report};
use crate::tree::Tree;
use crate::{check_outline, faulty};

/// The most bytes in the id of a lot, a building or a well. Many things can have a copy of one.
pub(crate) const MOST_NAME: usize = 200;
/// The bytes of a well
const WELL: u64 = 200;

/// What [`dress_town`] needs besides a town and its record
#[derive(Clone, Copy, Debug, Default)]
pub struct Options<'a> {
    /// The parts of the tileset, which say how much space each object takes. Without them an object is 2 m
    /// square, and fences are narrower.
    pub parts: Option<&'a Names<Part>>,
    /// Whether there are stairs up the town walls
    pub walk_stairs: bool,
}

/// Lays out the yards of a town's lots, and the paths, fences, plants and outdoor objects on them. Each
/// step covers the whole town, and reads only what the steps before it decided.
///
/// The town has to have its buildings and its other works already. `layers` is its record, with the
/// buildings aligned, and `held` is what [`align`](crate::align::align) gives. The result says what was left
/// out. If there is an error, the town is left half done.
pub fn dress_town(
    town: &mut Town,
    layers: &Layers,
    held: &BTreeMap<String, Vec<bool>>,
    options: Options,
) -> Result<Vec<Notice>, Failure> {
    dress(
        town,
        layers,
        held,
        options,
        MOST_AROUND,
        &mut Effort::default(),
    )
}

pub(crate) fn dress(
    town: &mut Town,
    layers: &Layers,
    held: &BTreeMap<String, Vec<bool>>,
    options: Options,
    most_around: usize,
    effort: &mut Effort,
) -> Result<Vec<Notice>, Failure> {
    effort.add(town.works.len() as u64)?;
    dress_counted(town, layers, held, options, most_around, effort)
}

/// Dresses a town whose existing works are already counted by the caller.
pub(crate) fn dress_counted(
    town: &mut Town,
    layers: &Layers,
    held: &BTreeMap<String, Vec<bool>>,
    Options { parts, walk_stairs }: Options,
    most_around: usize,
    effort: &mut Effort,
) -> Result<Vec<Notice>, Failure> {
    layers.check()?;
    check_names(town, layers)?;
    let parcels = lots_of(layers, effort)?;
    let wells = turn_wells(&mut town.works, &parcels, layers, effort)?;
    let fences = layers.surveyed_fences();
    let index = Index::new(&town.sites, &wells, &fences)?;
    let ponds = ponds_of(&town.works, effort)?;

    let sites = &mut town.sites;
    let mut lots = classify(parcels, &layers.parcels, sites, &index, held, effort)?;
    // The yards around each shared well get a lane on one line.
    let lanes = lay_lanes(&mut lots, sites, &index, effort)?;
    let given = town.works.len();
    let mut outdoors = Outdoors::new(&mut town.works, 0, &ponds);
    let mut notices = Vec::new();
    let paths = lay_routes(
        &mut lots,
        &lanes,
        sites,
        &index,
        &mut outdoors,
        &mut notices,
        effort,
    )?;
    drop(lanes);
    lay_fences(
        &lots,
        sites,
        &index,
        &paths,
        &mut outdoors,
        &mut notices,
        effort,
    )?;
    place_gates(&paths.gates, &mut outdoors, effort)?;
    drop(paths.gates);

    // Free the neighbours and fences before the list of works grows to hold the plants.
    for lot in &mut lots {
        lot.nearby = Vec::new();
        lot.surveyed = Vec::new();
        lot.fences = Vec::new();
    }

    // Plants and objects keep clear of the paths, and of everything that was placed before them.
    let mut grounds = Grounds::new(parts, sites, &index, &paths.reserved, &lots, most_around);
    let mut blocking = Vec::new();
    for (i, work) in outdoors.works()[..given].iter().enumerate() {
        effort.spend(50, 1)?;
        let Some(shape) = barrier_of(work, parts) else {
            continue;
        };
        if grounds.blocks(&shape, effort)? {
            blocking.push(i);
            let (Work::Area(Area { id, .. }) | Work::Object(Object { id, .. })) = work;
            report(
                &mut notices,
                id,
                "Left out because it blocks a path".to_owned(),
                effort,
            )?;
        }
    }
    outdoors.remove(&blocking);
    let given = given - blocking.len();
    let fenced = outdoors.works().len();
    let barriers = Barriers::new(outdoors.works(), given..fenced, parts, effort)?;
    grounds.standing.push(barriers);
    for lot in &lots {
        place_surveyed(lot, &grounds, &mut outdoors, &mut notices, effort)?;
    }
    let others = (0..given).chain(fenced..outdoors.works().len());
    let barriers = Barriers::new(outdoors.works(), others, parts, effort)?;
    grounds.standing.push(barriers);
    for lot in &lots {
        grounds.furnish(lot, &mut outdoors, effort)?;
    }
    place_aprons(&grounds, &mut outdoors, effort)?;
    if walk_stairs {
        place_stairs(given, &mut outdoors, effort)?;
    }
    drop(grounds);
    town.parcels = lots.into_iter().map(|lot| lot.parcel).collect();
    Ok(notices)
}

fn check_names(town: &Town, layers: &Layers) -> Result<(), Failure> {
    let lots = layers.parcels.iter().map(|lot| &lot.id);
    let sites = town.sites.iter().map(|site| &site.id);
    let wells = town.works.iter().filter_map(|work| match work {
        Work::Object(Object { id, kind, .. }) if kind == "well" => Some(id),
        _ => None,
    });
    if lots
        .chain(sites)
        .chain(wells)
        .any(|id| id.len() > MOST_NAME)
    {
        return Err(faulty("Name too long"));
    }
    Ok(())
}

/// The lots as they are on record, with the names of what is on each
fn lots_of(layers: &Layers, effort: &mut Effort) -> Result<Vec<Parcel>, Failure> {
    let mut structures: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for structure in &layers.structures {
        let names = structures.entry(&structure.parcel).or_default();
        names.push(&structure.id);
    }
    let mut establishments: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for establishment in &layers.establishments {
        if let Some(parcel) = &establishment.parcel {
            let names = establishments.entry(parcel).or_default();
            names.push(&establishment.id);
        }
    }
    let names = |on: &BTreeMap<&str, Vec<&str>>, lot: &str, effort: &mut Effort| {
        let names = on.get(lot).map_or(&[][..], Vec::as_slice);
        effort.spend(50, names.len() as u64)?;
        effort.hold(1, names.iter().map(|name| name.len() as u64 + 40).sum())?;
        Ok::<_, Failure>(names.iter().map(|&name| name.to_owned()).collect())
    };
    let lots = layers.parcels.iter().map(|lot| {
        effort.hold(size_of::<Point>() as u64, lot.ring.len() as u64)?;
        effort.hold(1, lot.purpose.as_ref().map_or(0, String::len) as u64)?;
        Ok(Parcel {
            id: lot.id.clone(),
            ring: lot.ring.iter().copied().map(metres).collect(),
            purpose: lot.purpose.clone().unwrap_or_default(),
            structures: names(&structures, &lot.id, effort)?,
            access: Vec::new(),
            routes: Vec::new(),
            establishments: names(&establishments, &lot.id, effort)?,
        })
    });
    lots.collect()
}

/// Turns the wells on record to face as the lots around them do. Gives all the town's wells.
fn turn_wells(
    works: &mut [Work],
    parcels: &[Parcel],
    layers: &Layers,
    effort: &mut Effort,
) -> Result<Vec<Well>, Failure> {
    let recorded: BTreeSet<_> = layers.water.iter().map(|water| water.id.as_str()).collect();
    let facing = Facing::new(parcels)?;
    let mut wells = Vec::new();
    for work in works {
        let Work::Object(object) = work else {
            continue;
        };
        if object.kind != "well" {
            continue;
        }
        let [x, y, _] = object.position;
        if recorded.contains(object.id.as_str()) {
            object.axis = facing.axis([x, y], effort)?;
        }
        effort.hold(WELL, 1)?;
        wells.push(Well {
            id: object.id.clone(),
            point: [x, y],
            axis: object.axis,
        });
    }
    Ok(wells)
}

/// The ponds among a town's works. A stretch of river isn't one.
fn ponds_of(works: &[Work], effort: &mut Effort) -> Result<Vec<Vec<Point>>, Failure> {
    let mut ponds = Vec::new();
    for work in works {
        if let Work::Area(area) = work
            && area.kind == "water"
            && !area.banks
        {
            check_outline(&area.ring)?;
            effort.hold(size_of::<Point>() as u64, area.ring.len() as u64 + 2)?;
            ponds.push(area.ring.clone());
        }
    }
    Ok(ponds)
}

/// Places a gate wherever a path has one in a fence. Two paths can share one.
fn place_gates(
    gates: &[Gate],
    outdoors: &mut Outdoors,
    effort: &mut Effort,
) -> Result<(), Failure> {
    let by_gate = Tree::new(gates.iter().map(|gate| bounds(&[gate.at], 0.0)));
    let mut placed = vec![false; gates.len()];
    for (i, Gate { at, axis }) in gates.iter().enumerate() {
        let near = effort.search(&by_gate, &bounds(&[*at], 2.0 * MARGIN))?;
        let mut near = near.into_iter().filter(|&j| placed[j]);
        if near.any(|j| length(sub(*at, gates[j].at)) < 1e-3) {
            continue;
        }
        placed[i] = true;
        effort.add(1)?;
        let stance = Stance {
            axis: axis.map(|n| -n),
            ..Stance::default()
        };
        outdoors.place("gate-foot", *at, stance);
    }
    Ok(())
}

#[cfg(test)]
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn only_a_placed_gate_can_exclude_another() {
    // The middle gate is within a millimetre of both its neighbours, which are further apart.
    let gates = [0.0, 0.0008, 0.0016].map(|x| Gate {
        at: [x, 0.0],
        axis: [1.0, 0.0],
    });
    let mut works = Vec::new();
    let mut outdoors = Outdoors::new(&mut works, 0, &[]);
    place_gates(&gates, &mut outdoors, &mut Effort::default()).unwrap();
    let positions: Vec<_> = works
        .iter()
        .filter_map(|work| match work {
            Work::Object(object) => Some(object.position[0]),
            Work::Area(_) => None,
        })
        .collect();
    assert_eq!(positions, [0.0, 0.0016]);
}

/// Places what the survey found on a lot, and leaves out only what blocks a path.
fn place_surveyed(
    lot: &Lot,
    grounds: &Grounds,
    outdoors: &mut Outdoors,
    notices: &mut Vec<Notice>,
    effort: &mut Effort,
) -> Result<(), Failure> {
    let axis = unit(edge(&lot.ring, 0));
    for fixture in &lot.survey.points {
        let p = metres(fixture.at);
        effort.add(1)?;
        // The part name is copied into both the object and its id.
        effort.hold(fixture.kind.len() as u64, 2)?;
        if let Some(shape) = barrier(grounds.parts, &fixture.kind, p, axis) {
            let [x, y] = fixture.at.map(written);
            let name = format!("{} at {x}, {y}", fixture.kind);
            let id = &lot.parcel.id;
            if grounds.blocks(&shape, effort)? {
                let message = format!("{name} left out: blocks a path");
                report(notices, id, message, effort)?;
                continue;
            }
            // Only the fences are standing so far.
            let area = bounds(&shape, 0.0);
            let works = outdoors.works();
            let on_fence = grounds.visit(works, &area, effort, &mut |_, fence, effort| {
                meets(&shape, Shape::Square(fence), effort)
            })?;
            if on_fence {
                report(notices, id, format!("{name} overlaps a fence"), effort)?;
            }
        }
        let stance = Stance {
            axis,
            ..Stance::default()
        };
        outdoors.place(&fixture.kind, p, stance);
    }
    Ok(())
}

/// A number as JavaScript writes it
pub(crate) fn written(n: f64) -> String {
    let size = n.abs();
    if size >= 1e21 {
        format!("{n:e}").replace('e', "e+")
    } else if size > 0.0 && size < 1e-6 {
        format!("{n:e}")
    } else {
        // This turns -0 into 0.
        (n + 0.0).to_string()
    }
}

/// The four possible directions of an apron, with the bench on each
fn choices(well: &Well) -> [(Point, [Point; 4]); 4] {
    let x = well.axis;
    [x, left(x), x.map(|n| -n), left(x).map(|n| -n)].map(|axis| {
        let middle = shift(well.point, left(axis), -1.67);
        let end = |d| shift(middle, axis, d);
        (axis, corridor(end(-0.615), end(0.615), 0.47))
    })
}

/// Places the apron of each well, with its bench clear of everything. Only the bench stands above the
/// ground. The well itself has paving even if there is no room for a bench.
fn place_aprons(
    grounds: &Grounds,
    outdoors: &mut Outdoors,
    effort: &mut Effort,
) -> Result<(), Failure> {
    let wells = grounds.index.wells;
    // A supplied axis needn't be a unit vector, so the reach of a bench varies from well to well.
    let possible = Tree::new(wells.iter().map(|well| {
        let [a, b, c, d] = choices(well).map(|(_, bench)| bounds(&bench, 0.0));
        a.with(&b).with(&c).with(&d)
    }));
    let mut benches: Vec<Option<[Point; 4]>> = vec![None; wells.len()];
    for (i, well) in wells.iter().enumerate() {
        for (axis, bench) in choices(well) {
            if clear(
                &bench,
                i,
                grounds,
                &possible,
                &benches,
                outdoors.works(),
                effort,
            )? {
                benches[i] = Some(bench);
                effort.add(1)?;
                let stance = Stance {
                    axis,
                    height: 0.014,
                    ..Stance::default()
                };
                outdoors.place("well-apron", well.point, stance);
                break;
            }
        }
    }
    Ok(())
}

/// Whether the bench of a well is clear of everything else
fn clear(
    bench: &[Point; 4],
    well: usize,
    grounds: &Grounds,
    possible: &Tree,
    benches: &[Option<[Point; 4]>],
    works: &[Work],
    effort: &mut Effort,
) -> Result<bool, Failure> {
    if grounds.blocks(bench, effort)? {
        return Ok(false);
    }
    let about = bounds(bench, MARGIN);
    for (i, print) in grounds.wells(&about, effort)? {
        if i != well && meets(bench, Shape::Square(print), effort)? {
            return Ok(false);
        }
    }
    for i in effort.about(&grounds.index.by_building, &about)? {
        if meets(bench, Shape::Ring(&grounds.sites[i].ring), effort)? {
            return Ok(false);
        }
    }
    let area = bounds(bench, 0.0);
    if grounds.visit(works, &area, effort, &mut |_, shape, effort| {
        meets(bench, Shape::Square(shape), effort)
    })? {
        return Ok(false);
    }
    let around = effort.search(possible, &area)?;
    for other in around.into_iter().filter_map(|i| benches[i]) {
        if bounds(&other, 0.0).meet(&area) && meets(bench, Shape::Square(other), effort)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Places stairs up the long stretches of town wall among the first works.
fn place_stairs(given: usize, outdoors: &mut Outdoors, effort: &mut Effort) -> Result<(), Failure> {
    for i in 0..given {
        let Work::Object(wall) = &outdoors.works()[i] else {
            continue;
        };
        if wall.kind != "town-wall" || wall.length < 35.0 {
            continue;
        }
        let ([x, y, _], axis) = (wall.position, wall.axis);
        let start = shift(shift([x, y], axis, 13.0), left(axis), 1.8);
        effort.add(1)?;
        let stance = Stance {
            axis,
            ..Stance::default()
        };
        outdoors.place("walk-stair", start, stance);
    }
    Ok(())
}
