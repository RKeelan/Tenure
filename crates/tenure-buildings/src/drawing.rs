//! A building's faces, in batches by surface, and its meshes.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::catalogue::{Attribute, Mesh, Reduction, Surface, Vector};
use crate::draws::Place;
use crate::failure::{Failure, Rejection};
use crate::finishes::swap;
use crate::geometry::{Point, hypot};
use crate::names::{Names, Swap};
use crate::site::Site;

/// Which of a part's drawings to use
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    Near,
    Middle,
}

/// An opening that the shader sets back in its wall
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recess {
    /// The depth as a share of the opening's width, which is negative if it has panes, then as a
    /// share of its height, which is negative if the wall's face shows at the back
    pub depth: Point,
    /// The colour of its sides
    pub lining: Vector,
}

/// A corner of a face
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Vertex {
    pub p: Vector,
    /// If this is absent, the surface's images repeat over the face in metres.
    pub uv: Option<Point>,
    /// The numbers that the shader draws a wall's timbers or a roof's courses from
    pub band: Option<Vector>,
    /// How far right and up the corner is across an opening, and the opening
    pub recess: Option<(Point, Recess)>,
    /// White if this is absent
    pub tint: Option<Vector>,
}

pub(crate) fn vertex([x, y]: Point, z: f64) -> Vertex {
    Vertex {
        p: [x, y, z],
        ..Vertex::default()
    }
}

/// Faces that share a key, as a range of a batch's indices
#[derive(Clone, Debug, PartialEq)]
pub struct Feature {
    pub key: Arc<str>,
    pub start: usize,
    pub count: usize,
}

/// The faces in one surface. The lists have an item for each corner, but `band`, `opening` and
/// `lining` are empty if no corner has one, and zeros stand for the corners without. The client's
/// batches also have `skyVis`, which is 1 at every corner.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Batch<'a> {
    pub surface: &'a str,
    /// From the drawing's origin
    pub position: Vec<Vector>,
    pub normal: Vec<Vector>,
    pub uv: Vec<Point>,
    pub tint: Vec<Vector>,
    pub band: Vec<Vector>,
    /// The place of a corner in a [`Recess`], then the recess's depth
    pub opening: Vec<[f64; 4]>,
    pub lining: Vec<Vector>,
    /// Three for each triangle
    pub indices: Vec<u32>,
    pub features: Vec<Feature>,
}

/// Where a mesh or a panel goes
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub position: Vector,
    /// The direction that its right is in
    pub axis: Point,
    /// How many times its own size it is to its right, upwards and outwards
    pub scale: Vector,
}

/// A part that is drawn as a mesh
#[derive(Clone, Debug, PartialEq)]
pub struct Instance<'a> {
    pub key: Arc<str>,
    /// That of the part, but further back if the drawing has the sides of the opening it is in
    pub pose: Pose,
    /// The width and height of the opening that it fills or surrounds
    pub opening: Option<Point>,
    /// The file of its mesh
    pub path: &'a str,
    /// How many triangles the mesh has
    pub triangles: u64,
    /// The surface for each of the mesh's materials, after the plan's replacements. The instances of
    /// a mesh share them.
    pub bindings: Arc<Names<&'a str>>,
    /// What the mesh's colours have to be multiplied by
    pub colour_scale: f64,
    pub attributes: &'a [Attribute],
    pub recess: Option<Recess>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Drawing<'a> {
    pub origin: Vector,
    /// In the order that their surfaces are first used
    pub batches: Vec<Batch<'a>>,
    pub instances: Vec<Instance<'a>>,
    pub triangles: u64,
    /// The surfaces of the faces and the meshes, in the order that they are first used
    pub materials: Vec<&'a str>,
    pub reductions: Vec<Reduction>,
}

/// A region of a surface's image, in shares of the image from its bottom left
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Patch {
    pub origin: Point,
    pub size: Point,
    /// What one repeat of it covers, in metres
    pub repeat: Option<[f64; 2]>,
}

pub(crate) fn region(
    surfaces: &Names<Surface>,
    surface: &str,
    id: &str,
) -> Result<Patch, Rejection> {
    let sheet = surfaces.get(surface);
    let known = sheet.and_then(|sheet| sheet.regions.get(id).zip(sheet.base_colour));
    let (region, image) =
        known.ok_or_else(|| Rejection(format!("Missing region {id} on {surface}")))?;
    let [width, height] = [image.width, image.height].map(|n| n.get() as f64);
    Ok(Patch {
        origin: [
            region.origin[0] / width,
            1.0 - (region.origin[1] + region.size[1]) / height,
        ],
        size: [region.size[0] / width, region.size[1] / height],
        repeat: region.repeat,
    })
}

/// The most corners that a building's faces can have. Real ones have far fewer, and a faulty
/// package could ask for enough to use up the memory.
const MOST_CORNERS: usize = 1_000_000;

/// Collects a building's faces and meshes
pub(crate) struct Builder<'a> {
    pub site: &'a Site,
    pub surfaces: &'a Names<Surface>,
    reductions: Vec<Reduction>,
    /// Replacements for surfaces
    swaps: Vec<&'a Swap>,
    origin: Vector,
    batches: Vec<Batch<'a>>,
    /// The places of the surfaces in `batches`
    places: BTreeMap<&'a str, usize>,
    instances: Vec<Instance<'a>>,
    /// The bindings of the instances' meshes, by the address of the mesh
    bindings: BTreeMap<usize, Arc<Names<&'a str>>>,
    materials: Vec<&'a str>,
    /// How many keys have been given out for each thing
    keys: BTreeMap<String, usize>,
    triangles: u64,
    corners: usize,
}

impl<'a> Builder<'a> {
    /// The site's ring has to have a corner.
    pub fn new(
        site: &'a Site,
        surfaces: &'a Names<Surface>,
        reductions: &[Reduction],
        swaps: &[&'a Swap],
    ) -> Self {
        let [x, y] = site.ring[0];
        Self {
            site,
            surfaces,
            reductions: reductions.to_vec(),
            swaps: swaps.to_vec(),
            origin: [x, y, site.floor],
            batches: Vec::new(),
            places: BTreeMap::new(),
            instances: Vec::new(),
            bindings: BTreeMap::new(),
            materials: Vec::new(),
            keys: BTreeMap::new(),
            triangles: 0,
            corners: 0,
        }
    }

    pub fn has(&self, reduction: Reduction) -> bool {
        self.reductions.contains(&reduction)
    }

    /// A name for something in the building that nothing else in it has. It is the same whatever
    /// the reductions.
    pub fn key(&mut self, role: &str, place: Place) -> Arc<str> {
        let name = format!("{}/{place}/{role}", self.site.id);
        let next = self.keys.get(&name).copied().unwrap_or(0);
        let key = format!("{name}/{next}").into();
        self.keys.insert(name, next + 1);
        key
    }

    /// The surface that a name stands for once its replacements have applied
    pub fn surface(&self, id: &'a str) -> &'a str {
        swap(&self.swaps, id)
    }

    /// The size in metres of one repeat of the images of a surface that has had its replacements
    fn repeat(&self, surface: &str) -> [f64; 2] {
        let surface = self.surfaces.get(surface);
        surface.and_then(|s| s.repeat).unwrap_or([1.0, 1.0])
    }

    /// The size in metres of one repeat of the images of the surface that a name stands for
    pub fn metres(&self, id: &'a str) -> [f64; 2] {
        self.repeat(self.surface(id))
    }

    fn use_material(&mut self, surface: &'a str) {
        if !self.materials.contains(&surface) {
            self.materials.push(surface);
        }
    }

    pub fn instance(
        &mut self,
        key: Arc<str>,
        pose: Pose,
        opening: Option<Point>,
        mesh: &'a Mesh,
        recess: Option<Recess>,
    ) {
        let address = std::ptr::from_ref(mesh).addr();
        let bindings = match self.bindings.get(&address) {
            Some(bindings) => bindings.clone(),
            None => {
                let bindings = Arc::new(mesh.bindings.map(|_, id| self.surface(id)));
                for &surface in bindings.values() {
                    self.use_material(surface);
                }
                self.bindings.insert(address, bindings.clone());
                bindings
            }
        };
        self.triangles = self.triangles.saturating_add(mesh.triangles.get());
        self.instances.push(Instance {
            key,
            pose,
            opening,
            path: &mesh.path,
            triangles: mesh.triangles.get(),
            bindings,
            colour_scale: mesh.colour_scale,
            attributes: &mesh.attributes,
            recess,
        });
    }

    /// Adds a flat convex face, cut into triangles that all have its first corner. Triangles with
    /// no area are left out, and so is a face with no others.
    pub fn face(
        &mut self,
        key: &Arc<str>,
        id: &'a str,
        vertices: &[Vertex],
    ) -> Result<(), Failure> {
        let first = vertices.first().ok_or_else(Failure::empty)?.p;
        let mut normal = [0.0; 3];
        let mut triangles = Vec::new();
        for i in 2..vertices.len() {
            let [x, y, z] = from(vertices[i - 1].p, first);
            let [u, v, w] = from(vertices[i].p, first);
            let n = [y * w - z * v, z * u - x * w, x * v - y * u];
            let length = hypot(n);
            if length < 1e-10 {
                continue;
            }
            normal = n.map(|part| part / length);
            triangles.push([0, i - 1, i]);
        }
        if triangles.is_empty() {
            return Ok(());
        }
        self.corners += vertices.len();
        if self.corners > MOST_CORNERS {
            return Err(Failure::Faulty("Too many faces".to_owned()));
        }

        let surface = self.surface(id);
        let place = match self.places.get(surface) {
            Some(&place) => place,
            None => {
                self.batches.push(Batch {
                    surface,
                    ..Batch::default()
                });
                self.places.insert(surface, self.batches.len() - 1);
                self.use_material(surface);
                self.batches.len() - 1
            }
        };
        let (repeat, origin) = (self.repeat(surface), self.origin);
        self.triangles = self.triangles.saturating_add(triangles.len() as u64);
        let batch = &mut self.batches[place];
        let offset = batch.position.len();
        batch.features.push(Feature {
            key: key.clone(),
            start: batch.indices.len(),
            count: 3 * triangles.len(),
        });
        let corners = triangles.as_flattened().iter();
        // `MOST_CORNERS` keeps them within a `u32`.
        batch.indices.extend(corners.map(|i| (i + offset) as u32));
        for vertex in vertices {
            batch.add(vertex, origin, normal, repeat);
        }
        Ok(())
    }

    pub fn finish(self) -> Drawing<'a> {
        Drawing {
            origin: self.origin,
            batches: self.batches,
            instances: self.instances,
            triangles: self.triangles,
            materials: self.materials,
            reductions: self.reductions,
        }
    }
}

/// The way to a point from another
fn from(p: Vector, other: Vector) -> Vector {
    std::array::from_fn(|i| p[i] - other[i])
}

/// Adds the value of a corner that has some number of corners before it. A list stays empty until
/// a corner has a value.
fn pad<const N: usize>(values: &mut Vec<[f64; N]>, before: usize, value: Option<[f64; N]>) {
    if value.is_some() || !values.is_empty() {
        values.resize(before, [0.0; N]);
        values.push(value.unwrap_or([0.0; N]));
    }
}

impl Batch<'_> {
    fn add(&mut self, vertex: &Vertex, origin: Vector, normal: Vector, repeat: [f64; 2]) {
        let before = self.position.len();
        let position = from(vertex.p, origin);
        let [x, y, z] = position;
        let uv = vertex.uv.unwrap_or_else(|| {
            let [u, v] = if normal[2].abs() > 0.5 {
                [x, y]
            } else {
                [-x * normal[1] + y * normal[0], z]
            };
            [u / repeat[0], v / repeat[1]]
        });
        self.position.push(position);
        self.normal.push(normal);
        self.uv.push(uv);
        self.tint.push(vertex.tint.unwrap_or([1.0; 3]));
        pad(&mut self.band, before, vertex.band);
        let opening = vertex.recess.map(|([s, t], recess)| {
            let [width, height] = recess.depth;
            [s, t, width, height]
        });
        pad(&mut self.opening, before, opening);
        let lining = vertex.recess.map(|(_, recess)| recess.lining);
        pad(&mut self.lining, before, lining);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test as test;

    #[test]
    fn a_building_with_too_many_faces_is_refused() {
        let site = Site {
            ring: vec![[0.0, 0.0]],
            ..Site::default()
        };
        let surfaces = Names::default();
        let mut b = Builder::new(&site, &surfaces, &[], &[]);
        let key = b.key("wall", Place::default());
        let corners = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(|p| vertex(p, 0.0));
        let half: Vec<_> = corners.into_iter().cycle().take(MOST_CORNERS / 2).collect();
        assert_eq!(b.face(&key, "oak", &half), Ok(()));
        assert_eq!(b.face(&key, "tile", &half), Ok(()));
        // A face with no area takes no room.
        assert_eq!(b.face(&key, "oak", &[corners[0]; 3]), Ok(()));
        assert_eq!(b.face(&key, "oak", &[]), Err(Failure::empty()));
        let refused = Err(Failure::Faulty("Too many faces".to_owned()));
        assert_eq!(b.face(&key, "oak", &corners), refused);
    }

    #[test]
    fn instances_of_a_mesh_share_its_bindings() {
        let site = Site {
            ring: vec![[0.0, 0.0]],
            ..Site::default()
        };
        let surfaces = Names::default();
        let mesh: Mesh = serde_json::from_value(serde_json::json!({
            "path": "door.glb",
            "triangles": 12,
            "bindings": { "leaf": "oak" },
            "colourScale": 1,
            "attributes": [],
        }))
        .unwrap();
        let mut b = Builder::new(&site, &surfaces, &[], &[]);
        for _ in 0..2 {
            let key = b.key("entrance", Place::default());
            b.instance(key, Pose::default(), None, &mesh, None);
        }
        let instances = b.finish().instances;
        assert!(Arc::ptr_eq(&instances[0].bindings, &instances[1].bindings));
    }
}
