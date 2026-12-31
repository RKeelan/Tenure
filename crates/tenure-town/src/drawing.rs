//! Draws a town: its ground, its water, its works and its buildings.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use tenure_buildings::building::{Form, generate_building};
use tenure_buildings::catalogue::{Attribute, Mesh};
use tenure_buildings::drawing::{Detail, Instance, Pose, Recess};
use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{Point, convex, triangles};
use tenure_buildings::names::Names;

pub use crate::canvas::{Buffer, Selection, Span};
use crate::canvas::{Canvas, Corner};
use crate::ground::Channel;
use crate::package::Package;
use crate::town::Town;
use crate::water::{pool, river, terrain};
use crate::works::{Block, Cover, Placed, Subject, envelope, locate_works};
use crate::{MOST_MESHES, MOST_RIVERS, check_meshes, check_outline, faulty};

/// The faces and the meshes of a town
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnTown<'a> {
    /// In the order in which their surfaces are first used
    pub buffers: Vec<Buffer<'a>>,
    pub placements: Vec<Placement<'a>>,
    /// The structures that couldn't be drawn as the town asks: the owners of the reservations that
    /// have no model, and the sites that no plan suits, unless the town lets their kind be plain
    pub failures: Vec<&'a str>,
    /// What changes from one level of detail to the other as a whole
    pub subjects: Vec<Subject<'a>>,
}

/// Where a mesh goes, in east, north and up. The caller loads the mesh.
#[derive(Clone, Debug, PartialEq)]
pub struct Placement<'a> {
    pub pose: Pose,
    /// The width and height of the opening that it fills or surrounds
    pub opening: Option<Point>,
    pub recess: Option<Recess>,
    /// The file of the mesh
    pub path: &'a str,
    /// How many triangles the mesh has
    pub triangles: u64,
    /// The surface for each of the mesh's materials, which placements with the same ones share
    pub bindings: Arc<Names<&'a str>>,
    /// What the mesh's colours have to be multiplied by
    pub colour_scale: f64,
    pub attributes: &'a [Attribute],
    /// When to draw it, or always if this is absent
    pub selection: Option<Selection>,
}

/// Draws a town with a package. The levels of detail are both drawn if `detail` is `None`, with
/// what a caller needs to choose between them for each subject.
pub fn draw_town<'a>(
    package: &'a Package,
    town: &'a Town,
    detail: Option<Detail>,
) -> Result<DrawnTown<'a>, Failure> {
    let located = locate_works(package, town, detail.unwrap_or(Detail::Middle))?;
    let mut canvas = Canvas::default();
    ground(&mut canvas, package, town, &located.covers)?;

    let mut meshes = Meshes::default();
    let mut subjects = Vec::new();
    if detail.is_some() {
        for placed in &located.placements {
            meshes.place(placed, None)?;
        }
    } else {
        let near = locate_works(package, town, Detail::Near)?.placements;
        for (middle, near) in located.placements.iter().zip(&near) {
            let subject = subjects.len();
            subjects.push(middle.bounds);
            for (placed, detail) in [(middle, Detail::Middle), (near, Detail::Near)] {
                meshes.place(placed, Some(Selection { subject, detail }))?;
            }
        }
    }

    let mut failures = located.failures;
    let levels = match &detail {
        Some(detail) => std::slice::from_ref(detail),
        None => &[Detail::Middle, Detail::Near],
    };
    let plain: BTreeSet<_> = town.plain.iter().collect();
    for site in &town.sites {
        if located.reserved.contains(site.id.as_str()) {
            continue;
        }
        let building = generate_building(&package.catalogue, site, &town.finishes)?;
        if !matches!(building.form, Form::Planned(_)) && !plain.contains(&site.kind) {
            failures.push(&site.id);
        }
        let subject = subjects.len();
        subjects.push(envelope([Block::from(site)]));
        for &level in levels {
            let Some(drawing) = building.drawing(level) else {
                continue;
            };
            let selection = detail.is_none().then_some(Selection {
                subject,
                detail: level,
            });
            for batch in &drawing.batches {
                canvas.batch(batch, drawing.origin, selection)?;
            }
            for instance in &drawing.instances {
                meshes.instance(instance, selection)?;
            }
        }
    }
    Ok(DrawnTown {
        buffers: canvas.buffers,
        placements: meshes.placements,
        failures,
        subjects,
    })
}

/// Draws the paving, the water and the terrain.
fn ground<'a>(
    canvas: &mut Canvas<'a>,
    package: &'a Package,
    town: &'a Town,
    covers: &[Cover<'a>],
) -> Result<(), Failure> {
    let surfaces = &package.catalogue.materials.surfaces;
    let repeat = |surface: &str| surfaces.get(surface).and_then(|surface| surface.repeat);
    let rivers = covers.iter().filter(|cover| cover.banks);
    let channels: Vec<_> = rivers
        .map(|&Cover { ring, height, .. }| Channel {
            ring,
            level: height,
        })
        .collect();
    if channels.len() > MOST_RIVERS {
        return Err(faulty("Too many rivers"));
    }
    let mut river_index = 0;
    for cover in covers {
        let place = canvas.buffer(cover.surface);
        if cover.banks {
            let banks = canvas.buffer("ground");
            river(canvas, place, banks, &channels, river_index)?;
            river_index += 1;
        } else if cover.surface == "water" {
            pool(canvas, place, cover.ring, cover.height)?;
        } else {
            pave(
                canvas,
                place,
                cover,
                repeat(cover.surface).unwrap_or([1.0; 2]),
            )?;
        }
    }
    for strip in &town.terrain {
        let surface = strip.surface.as_str();
        let place = canvas.buffer(surface);
        let size = repeat(surface).unwrap_or([24.0; 2]);
        terrain(
            canvas,
            place,
            [&strip.a, &strip.b],
            surface == "water",
            size,
        )?;
    }
    Ok(())
}

/// Covers any outline with a flat surface.
fn pave(canvas: &mut Canvas, place: usize, cover: &Cover, [u, v]: [f64; 2]) -> Result<(), Failure> {
    let corners = cover.ring.iter().map(|&[x, y]| Corner {
        position: [x, cover.height, -y],
        normal: [0.0, 1.0, 0.0],
        uv: [x / u, y / v],
        colour: [1.0; 3],
    });
    if convex(cover.ring) {
        return canvas.face(place, corners);
    }
    check_outline(cover.ring)?;
    let base = canvas.corners(place, corners)?;
    let places = triangles(cover.ring).into_iter().flatten();
    let index = &mut canvas.buffers[place].index;
    index.extend(places.map(|i| base + i as u32));
    Ok(())
}

/// Collects the placements of meshes
#[derive(Default)]
struct Meshes<'a> {
    placements: Vec<Placement<'a>>,
    count: usize,
    /// The bindings of the works' meshes, by the address of the mesh
    bindings: BTreeMap<usize, Arc<Names<&'a str>>>,
    /// The bindings that placements share. A building makes its own, and many are equal.
    shared: BTreeSet<Arc<Names<&'a str>>>,
}

impl<'a> Meshes<'a> {
    fn push(&mut self, placement: Placement<'a>) -> Result<(), Failure> {
        self.count += 1;
        check_meshes(self.count, MOST_MESHES)?;
        self.placements.push(placement);
        Ok(())
    }

    fn share(&mut self, bindings: &Arc<Names<&'a str>>) -> Arc<Names<&'a str>> {
        if let Some(known) = self.shared.get(bindings) {
            return known.clone();
        }
        self.shared.insert(bindings.clone());
        bindings.clone()
    }

    /// Adds a landmark or a mesh of a work.
    fn place(&mut self, placed: &Placed<'a>, selection: Option<Selection>) -> Result<(), Failure> {
        let mesh: &'a Mesh = placed.mesh;
        let address = std::ptr::from_ref(mesh).addr();
        let bindings = match self.bindings.get(&address) {
            Some(bindings) => bindings.clone(),
            None => {
                let bindings = Arc::new(mesh.bindings.map(|_, surface| surface.as_str()));
                let bindings = self.share(&bindings);
                self.bindings.insert(address, bindings.clone());
                bindings
            }
        };
        self.push(Placement {
            pose: placed.pose,
            opening: None,
            recess: None,
            path: &mesh.path,
            triangles: mesh.triangles.get(),
            bindings,
            colour_scale: mesh.colour_scale,
            attributes: &mesh.attributes,
            selection,
        })
    }

    /// Adds a mesh of a building.
    fn instance(
        &mut self,
        instance: &Instance<'a>,
        selection: Option<Selection>,
    ) -> Result<(), Failure> {
        let bindings = self.share(&instance.bindings);
        self.push(Placement {
            pose: instance.pose,
            opening: instance.opening,
            recess: instance.recess,
            path: instance.path,
            triangles: instance.triangles,
            bindings,
            colour_scale: instance.colour_scale,
            attributes: instance.attributes,
            selection,
        })
    }
}

#[cfg(test)]
mod tests {
    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test as test;

    use tenure_buildings::catalogue::read;

    use super::*;
    use crate::works::envelope;

    #[test]
    fn a_town_with_too_many_meshes_is_refused() {
        let mut meshes = Meshes {
            count: MOST_MESHES - 1,
            ..Meshes::default()
        };
        let placement = || Placement {
            pose: Pose::default(),
            opening: None,
            recess: None,
            path: "well.glb",
            triangles: 1,
            bindings: Arc::default(),
            colour_scale: 1.0,
            attributes: &[],
            selection: None,
        };
        assert_eq!(meshes.push(placement()), Ok(()));
        assert_eq!(meshes.push(placement()), Err(faulty("Too many meshes")));
    }
    #[test]
    fn meshes_with_equal_bindings_keep_the_same_ones() {
        let mesh = |path| Mesh {
            path,
            ..read(
                r#"{
                    "path": "", "triangles": 1, "bindings": { "stone": "wall" }, "colourScale": 1,
                    "attributes": []
                }"#,
            )
            .unwrap()
        };
        let [well, arch] = ["well.glb", "arch.glb"].map(|path| mesh(path.to_owned()));
        let mut meshes = Meshes::default();
        for mesh in [&well, &arch, &arch] {
            let placed = Placed {
                mesh,
                pose: Pose::default(),
                bounds: envelope([]),
            };
            meshes.place(&placed, None).unwrap();
        }
        assert_eq!((meshes.bindings.len(), meshes.shared.len()), (2, 1));
        // One in each placement, one for each mesh, and the one that is shared
        let bindings = &meshes.placements[0].bindings;
        assert_eq!(Arc::strong_count(bindings), 3 + 2 + 1);
    }
}
