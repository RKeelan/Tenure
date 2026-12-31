//! Where a town's landmarks and works go, and which of its ground they cover.

use std::collections::{BTreeMap, BTreeSet};

use tenure_buildings::catalogue::{Drawing, Mesh, Vector};
use tenure_buildings::drawing::{Detail, Pose};
use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{Point, greatest, least};
use tenure_buildings::numbers::round;
use tenure_buildings::site::Site;

use crate::package::{Draw, Package};
use crate::town::{Object, Reservation, Town, Work};
use crate::{MOST_MESHES, check_meshes, faulty};

/// Something that is drawn at one level of detail or the other, according to how large it looks
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Subject<'a> {
    /// The box round it, from the least east, north and elevation to the greatest
    pub min: Vector,
    pub max: Vector,
    /// The height to judge it by, which for a low, wide decoration is more than its own
    pub height: f64,
    /// The group whose market days it is out on
    pub market: Option<&'a str>,
}

impl Subject<'_> {
    /// The box round this and another
    fn with(&self, other: &Self) -> Self {
        let min = [0, 1, 2].map(|i| least(self.min[i], other.min[i]));
        let max = [0, 1, 2].map(|i| greatest(self.max[i], other.max[i]));
        Self {
            min,
            max,
            height: max[2] - min[2],
            market: None,
        }
    }
}

/// An outline, and the elevations between which it stands
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block<'a> {
    pub ring: &'a [Point],
    pub floor: f64,
    pub height: f64,
}

impl<'a> From<&'a Site> for Block<'a> {
    fn from(site: &'a Site) -> Self {
        Self {
            ring: &site.ring,
            floor: site.floor,
            height: site.height,
        }
    }
}

/// The box round some blocks. Without any, its least numbers are infinity and its greatest are
/// minus infinity.
pub fn envelope<'b>(blocks: impl IntoIterator<Item = Block<'b>>) -> Subject<'static> {
    let nothing = Subject {
        min: [f64::INFINITY; 3],
        max: [f64::NEG_INFINITY; 3],
        height: f64::NEG_INFINITY,
        market: None,
    };
    let boxes = blocks.into_iter().map(|block| {
        let [low, high] = [block.floor, block.floor + block.height];
        let mut found = Subject {
            min: [f64::INFINITY, f64::INFINITY, low],
            max: [f64::NEG_INFINITY, f64::NEG_INFINITY, high],
            ..nothing
        };
        for &[east, north] in block.ring {
            for (i, n) in [east, north].into_iter().enumerate() {
                found.min[i] = least(found.min[i], n);
                found.max[i] = greatest(found.max[i], n);
            }
        }
        found
    });
    boxes.fold(nothing, |all, found| all.with(&found))
}

/// A landmark's model, or one of the meshes of a work
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed<'a> {
    pub mesh: &'a Mesh,
    pub pose: Pose,
    pub bounds: Subject<'a>,
}

/// Ground that a work covers
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cover<'a> {
    pub ring: &'a [Point],
    pub surface: &'a str,
    pub height: f64,
    /// Whether it is a stretch of river, whose first and third sides are the tops of its banks
    pub banks: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Located<'a> {
    pub placements: Vec<Placed<'a>>,
    pub covers: Vec<Cover<'a>>,
    /// The structures that landmarks stand for
    pub reserved: BTreeSet<&'a str>,
    /// The owners of the reservations whose model is missing or of another revision, or some of
    /// whose members aren't among the town's sites
    pub failures: Vec<&'a str>,
}

/// Places a town's landmarks and works, with their meshes at a level of detail. The two levels have
/// the same placements in the same order.
pub fn locate_works<'a>(
    package: &'a Package,
    town: &'a Town,
    detail: Detail,
) -> Result<Located<'a>, Failure> {
    locate(package, town, detail, MOST_MESHES)
}

/// Does what [`locate_works`] does, with its own limit on the number of meshes.
fn locate<'a>(
    package: &'a Package,
    town: &'a Town,
    detail: Detail,
    most: usize,
) -> Result<Located<'a>, Failure> {
    let mut located = Located::default();
    // Sites can share an id, and so can the members of a landmark.
    let mut sites: BTreeMap<&str, Subject> = BTreeMap::new();
    for site in &town.sites {
        let bounds = envelope([Block::from(site)]);
        let known = sites.entry(&site.id).or_insert(bounds);
        *known = known.with(&bounds);
    }
    for plot in &town.reservations {
        match landmark(package, plot, &sites, detail) {
            Some(placed) => {
                let members = plot.members.values().map(|member| member.id.as_str());
                located.reserved.extend(members);
                check_meshes(located.placements.len() + 1, most)?;
                located.placements.push(placed);
            }
            None => located.failures.push(&plot.owner),
        }
    }
    for work in &town.works {
        match work {
            Work::Area(area) => {
                let kind = &area.kind;
                let surface = match package.works.get(kind) {
                    Some(Draw::Cover { surface }) => surface,
                    _ => town.surfaces.get(kind).unwrap_or(kind),
                };
                if package.catalogue.materials.surfaces.get(surface).is_none() {
                    return Err(faulty(format!("Missing surface {surface}")));
                }
                located.covers.push(Cover {
                    ring: &area.ring,
                    surface,
                    height: area.height,
                    banks: area.banks,
                });
            }
            Work::Object(object) => place(package, object, detail, most, &mut located.placements)?,
        }
    }
    Ok(located)
}

fn landmark<'a>(
    package: &'a Package,
    plot: &'a Reservation,
    sites: &BTreeMap<&str, Subject<'static>>,
    detail: Detail,
) -> Option<Placed<'a>> {
    let model = package.landmarks.get(&plot.key)?;
    if model.revision != plot.revision {
        return None;
    }
    let mut bounds = envelope([]);
    for member in plot.members.values() {
        bounds = bounds.with(sites.get(member.id.as_str())?);
    }
    Some(Placed {
        mesh: model.mesh(detail),
        pose: Pose {
            position: plot.position,
            axis: [1.0, 0.0],
            scale: [1.0; 3],
        },
        bounds,
    })
}

fn place<'a>(
    package: &'a Package,
    object: &'a Object,
    detail: Detail,
    most: usize,
    placements: &mut Vec<Placed<'a>>,
) -> Result<(), Failure> {
    let Object {
        position: [x, y, z],
        axis,
        length,
        width,
        ..
    } = *object;
    let own = object.part.as_deref().filter(|part| !part.is_empty());
    let (name, repeat) = match (own, package.works.get(&object.kind)) {
        (Some(part), _) => (part, None),
        (None, Some(Draw::Place { part })) => (part.as_str(), None),
        (
            None,
            Some(Draw::Repeat {
                part,
                spacing,
                maximum,
            }),
        ) => (part.as_str(), Some((spacing, maximum))),
        (None, Some(Draw::Cover { .. }) | None) => {
            return Err(faulty(format!("Missing work {}", object.kind)));
        }
    };
    let part = package.catalogue.parts.get(name);
    let drawn = part.map(|part| {
        let drawing = match detail {
            Detail::Near => &part.near,
            Detail::Middle => &part.middle,
        };
        (part, drawing)
    });
    let Some((part, Drawing::Mesh(mesh))) = drawn else {
        return Err(faulty(format!("Missing mesh for {}", object.id)));
    };
    let count = match repeat {
        Some(_) if !(length > 0.0 && width > 0.0) => {
            return Err(faulty(format!("Invalid stretch {}", object.id)));
        }
        Some((spacing, maximum)) => {
            let least_that_fit = (length / maximum).ceil();
            greatest(greatest(1.0, round(length / spacing)), least_that_fit)
        }
        None => 1.0,
    };
    // A number past the greatest `usize` becomes the greatest.
    check_meshes(placements.len().saturating_add(count as usize), most)?;
    let bay = length / count;
    let scale = match repeat {
        Some(_) => [bay / part.size[0], 1.0, width / part.size[2]],
        None => object.scale.unwrap_or([1.0; 3]),
    };
    let [low, high] = part.clearance;
    let own_height = (high[1] - low[1]) * scale[1];
    let across = greatest(part.size[0] * scale[0], part.size[2] * scale[2]);
    let height = if object.kind == "decoration" {
        greatest(own_height, least(4.0, across))
    } else {
        own_height
    };
    // NaN gives none, as in the client.
    for i in 0..count as usize {
        let along = (i as f64 + 0.5 - count / 2.0) * bay;
        let position = [x + along * axis[0], y + along * axis[1], z];
        let corners = [low[0], high[0]].map(|u| {
            [low[2], high[2]].map(|v| {
                [
                    position[0] + axis[0] * u * scale[0] + axis[1] * v * scale[2],
                    position[1] + axis[1] * u * scale[0] - axis[0] * v * scale[2],
                ]
            })
        });
        let block = Block {
            ring: corners.as_flattened(),
            floor: z + low[1] * scale[1],
            height: own_height,
        };
        placements.push(Placed {
            mesh,
            pose: Pose {
                position,
                axis,
                scale,
            },
            bounds: Subject {
                height,
                market: object.market.as_deref(),
                ..envelope([block])
            },
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use tenure_buildings::catalogue::read;
    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test as test;

    use super::*;

    #[test]
    fn landmarks_are_counted_as_they_are_placed() {
        let mesh = json!({
            "path": "abbey.glb", "triangles": 1, "bindings": {}, "colourScale": 1, "attributes": [],
        });
        let package = json!({
            "id": "village", "buildings": {}, "parts": {}, "works": {},
            "materials": { "roof": {}, "wall": {}, "surfaces": {} },
            "fallback": { "roof": "tile", "wall": "stone", "ground": "stone" },
            "limits": { "near": 1, "middle": 1, "materials": 1 },
            "landmarks": { "models": { "abbey": { "revision": "1", "near": mesh, "middle": mesh } } },
        });
        let reservation = json!({
            "key": "abbey", "revision": "1", "owner": "abbey", "position": [0, 0, 0], "members": {},
            "threshold": {
                "id": "door", "at": [0, 0, 0], "out": [1, 0], "serves": [],
                "stop": { "along": "street", "side": "left", "offset": 0 },
            },
        });
        let town = json!({
            "city": "hamlet", "ruleset": "village", "sites": [], "works": [],
            "reservations": vec![reservation; 4],
        });
        let package: Package = read(&package.to_string()).unwrap();
        let town: Town = read(&town.to_string()).unwrap();
        let place = |most| {
            let located = locate(&package, &town, Detail::Near, most);
            located.map(|located| located.placements.len())
        };
        assert_eq!(
            (place(4), place(3)),
            (Ok(4), Err(faulty("Too many meshes")))
        );
    }
}
