//! Static validation of a city document against its ruleset, in four tiers: geometry, topology,
//! plausibility and balance. It reports [findings](crate::finding) rather than refusing the
//! document, and validates an edit incrementally, through the spatial index, so that checking one
//! change does not recheck the city. `docs/specs/validation.md` specifies it.
//!
//! # Subjects and what their checks read
//!
//! Every feature of the physical layers is a subject, and every check is made of one subject.
//! A check reads the subject itself, the features the subject names whose geometry it needs, as a
//! district reads the district it is within and a street segment its nodes, and the features
//! whose bounding boxes meet the subject's. Each finding is the finding of the subject whose check
//! made it.
//!
//! # Incremental validation
//!
//! [`Validation`] keeps each subject's findings, a spatial index of the subjects' bounding boxes,
//! and, for each feature, the subjects that name it. After an edit,
//! [`Validation::revalidate`] is given the identifiers of the features the edit added, changed or
//! removed, and checks again only the subjects whose findings could have changed: the changed
//! features, the subjects that name them, and the subjects whose boxes meet a changed feature's
//! box before or after the edit. Since that is everything a check reads, the findings afterwards
//! are those a full validation of the edited city gives.

pub mod balance;
pub mod geometry;
pub mod plausibility;
pub mod topology;

use std::collections::{BTreeMap, BTreeSet};

use crate::document::{FeatureTable, Id};
use crate::finding::Finding;
use crate::geom::{Point, Rect, SpatialIndex};
use crate::layers::fortifications::FortificationShape;
use crate::layers::{PHYSICAL_LAYERS, PhysicalLayers, Shape};
use crate::table::Columns;

/// The shape a subject's checks see.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Geometry {
    /// No geometry of its own, as a fortification placed on another.
    None,
    /// A point.
    Point(Point),
    /// A line, with its width if it has one.
    Line {
        line: Vec<Point>,
        width: Option<u32>,
        /// Whether a vertex may not repeat the one before it, as in a breakline.
        distinct_vertices: bool,
    },
    /// A ring.
    Ring {
        ring: Vec<Point>,
        /// Whether the ring may run clockwise, as a terrace's may.
        either_winding: bool,
    },
}

impl Geometry {
    /// The bounding box of the shape, a line's grown by half its width rounded up.
    fn bounds(&self) -> Option<Rect> {
        match self {
            Geometry::None => None,
            Geometry::Point(p) => Some(Rect::of_point(*p)),
            Geometry::Line { line, width, .. } => {
                Rect::of_points(line).map(|r| r.expanded(width.unwrap_or(0).div_ceil(2)))
            }
            Geometry::Ring { ring, .. } => Rect::of_points(ring),
        }
    }

    /// Every vertex of the shape.
    pub(crate) fn points(&self) -> &[Point] {
        match self {
            Geometry::None => &[],
            Geometry::Point(p) => std::slice::from_ref(p),
            Geometry::Line { line, .. } => line,
            Geometry::Ring { ring, .. } => ring,
        }
    }
}

/// A feature as the checks see it.
#[derive(Clone, Debug)]
pub(crate) struct Subject {
    /// The feature.
    pub id: Id,
    /// Its layer, as an index into [`PHYSICAL_LAYERS`].
    pub layer: usize,
    /// What the feature is, in words, such as `street segment`.
    pub kind: &'static str,
    /// The field that holds its geometry, such as `ring` or `footprint`.
    pub field: &'static str,
    /// The vertices the feature itself holds. A street segment's line also passes through its
    /// nodes, which hold their own points.
    pub own: Vec<Point>,
    /// Its shape.
    pub geometry: Geometry,
    /// For a district within another, the other and its ring.
    pub within: Option<(Id, Vec<Point>)>,
    /// The features it names whose geometry its checks read.
    pub reads: Vec<Id>,
}

/// The row of feature `id` of a table, if the table has it.
fn row<L, C: Columns + Clone>(table: &FeatureTable<L, C>, id: &Id) -> Option<C::Row> {
    table.get(table.handle(id.as_str())?).map(|(_, row)| row)
}

/// The identifiers of a table's features, in identifier order.
fn ids<L, C: Columns + Clone>(table: &FeatureTable<L, C>) -> Vec<Id> {
    table.index().iter().map(|(id, _)| id.clone()).collect()
}

/// The identifiers of the features of layer `layer`, an index into [`PHYSICAL_LAYERS`].
fn layer_ids(layers: &PhysicalLayers, layer: usize) -> Vec<Id> {
    match layer {
        0 => ids(&layers.districts),
        1 => ids(&layers.terrain.terraces),
        2 => ids(&layers.terrain.spot_heights),
        3 => ids(&layers.terrain.breaklines),
        4 => ids(&layers.water),
        5 => ids(&layers.fortifications),
        6 => ids(&layers.streets.nodes),
        7 => ids(&layers.streets.segments),
        8 => ids(&layers.cadastre.city_blocks),
        9 => ids(&layers.cadastre.parcels),
        10 => ids(&layers.structures),
        _ => unreachable!("there are {} physical layers", PHYSICAL_LAYERS.len()),
    }
}

/// The geometry of a shape of water or a fortification.
fn of_shape(shape: Shape) -> (&'static str, Geometry) {
    match shape {
        Shape::Point(p) => ("at", Geometry::Point(p)),
        Shape::Line { line, width } => (
            "line",
            Geometry::Line {
                line,
                width: Some(width),
                distinct_vertices: false,
            },
        ),
        Shape::Area(ring) => (
            "ring",
            Geometry::Ring {
                ring,
                either_winding: false,
            },
        ),
    }
}

/// A ring that must run counter-clockwise.
fn ring(ring: Vec<Point>) -> Geometry {
    Geometry::Ring {
        ring,
        either_winding: false,
    }
}

/// The subject for feature `id` of layer `layer`, if the layer has it.
fn subject_in(layers: &PhysicalLayers, layer: usize, id: &Id) -> Option<Subject> {
    let mut within = None;
    let mut reads = Vec::new();
    let (kind, field, geometry) = match layer {
        0 => {
            let row = row(&layers.districts, id)?;
            if let Some(handle) = row.within
                && let Some(other) = layers.districts.id(handle)
            {
                reads.push(other.clone());
                if let Some(other_row) = layers.districts.get(handle) {
                    within = Some((other.clone(), other_row.1.ring));
                }
            }
            ("district", "ring", ring(row.ring))
        }
        1 => {
            let row = row(&layers.terrain.terraces, id)?;
            let geometry = Geometry::Ring {
                ring: row.ring,
                either_winding: true,
            };
            ("terrace", "ring", geometry)
        }
        2 => {
            let (at, _) = row(&layers.terrain.spot_heights, id)?;
            ("spot height", "at", Geometry::Point(at))
        }
        3 => {
            let row = row(&layers.terrain.breaklines, id)?;
            let geometry = Geometry::Line {
                line: row.vertices.iter().map(|&(p, _)| p).collect(),
                width: None,
                distinct_vertices: true,
            };
            ("breakline", "vertices", geometry)
        }
        4 => {
            let (field, geometry) = of_shape(row(&layers.water, id)?.shape);
            ("water", field, geometry)
        }
        5 => {
            let (field, geometry) = match row(&layers.fortifications, id)?.shape {
                FortificationShape::Shape(shape) => of_shape(shape),
                FortificationShape::On(_) => ("on", Geometry::None),
            };
            ("fortification", field, geometry)
        }
        6 => {
            let (at, _) = row(&layers.streets.nodes, id)?;
            ("street node", "at", Geometry::Point(at))
        }
        7 => {
            let row = row(&layers.streets.segments, id)?;
            let nodes = &layers.streets.nodes;
            for handle in [row.from, row.to] {
                reads.extend(nodes.id(handle).cloned());
            }
            // A segment whose node is not in the place has no line to check, though its own
            // vertices are still checked against the coordinate limit. Topology reports the
            // missing node.
            let geometry = match (nodes.get(row.from), nodes.get(row.to)) {
                (Some((_, (from, _))), Some((_, (to, _)))) => {
                    let mut line = Vec::with_capacity(row.via.len() + 2);
                    line.push(from);
                    line.extend_from_slice(&row.via);
                    line.push(to);
                    Geometry::Line {
                        line,
                        width: Some(row.width),
                        distinct_vertices: false,
                    }
                }
                _ => Geometry::None,
            };
            return Some(Subject {
                id: id.clone(),
                layer,
                kind: "street segment",
                field: "line",
                own: row.via,
                geometry,
                within,
                reads,
            });
        }
        8 => {
            let row = row(&layers.cadastre.city_blocks, id)?;
            ("city block", "ring", ring(row.ring))
        }
        9 => {
            let row = row(&layers.cadastre.parcels, id)?;
            ("parcel", "ring", ring(row.ring))
        }
        10 => {
            let row = row(&layers.structures, id)?;
            ("structure", "footprint", ring(row.footprint))
        }
        _ => unreachable!("there are {} physical layers", PHYSICAL_LAYERS.len()),
    };
    Some(Subject {
        id: id.clone(),
        layer,
        kind,
        field,
        own: geometry.points().to_vec(),
        geometry,
        within,
        reads,
    })
}

/// The subject for feature `id`, of whichever physical layer has it.
fn subject(layers: &PhysicalLayers, id: &Id) -> Option<Subject> {
    (0..PHYSICAL_LAYERS.len()).find_map(|layer| subject_in(layers, layer, id))
}

/// Every check of every tier, made of one subject.
fn check(subject: &Subject) -> Vec<Finding> {
    geometry::check(subject)
}

/// What validation keeps of one subject.
#[derive(Clone, Debug)]
struct Entry {
    /// Its layer, as an index into [`PHYSICAL_LAYERS`].
    layer: usize,
    /// Its key in the spatial index.
    key: u64,
    /// Its bounding box, if it has one, as it is in the spatial index.
    bounds: Option<Rect>,
    /// The features its checks read beside itself and its neighbours.
    reads: Vec<Id>,
    /// Its findings.
    findings: Vec<Finding>,
}

/// The findings of a city, kept so that they can be brought up to date after an edit by checking
/// only what the edit can affect.
#[derive(Clone, Debug, Default)]
pub struct Validation {
    /// Each subject, by identifier.
    entries: BTreeMap<Id, Entry>,
    /// The subjects' bounding boxes, by key.
    index: SpatialIndex<u64>,
    /// The subject of each key.
    keys: BTreeMap<u64, Id>,
    /// The key the next subject is given. Keys are not reused.
    next_key: u64,
    /// For each feature, the subjects whose checks read it.
    dependents: BTreeMap<Id, BTreeSet<Id>>,
}

impl Validation {
    /// Validates every feature of `layers`.
    #[must_use]
    pub fn new(layers: &PhysicalLayers) -> Self {
        let mut validation = Validation::default();
        for layer in 0..PHYSICAL_LAYERS.len() {
            for id in layer_ids(layers, layer) {
                let subject = subject_in(layers, layer, &id).expect("the layer has the feature");
                validation.add(&subject);
            }
        }
        validation
    }

    /// Every finding, layer by layer from the bottom, by the identifier of the subject that made
    /// it within each layer, and in the order of the checks within each subject.
    #[must_use]
    pub fn findings(&self) -> Vec<Finding> {
        let mut subjects: Vec<(usize, &Id, &Entry)> = self
            .entries
            .iter()
            .filter(|(_, entry)| !entry.findings.is_empty())
            .map(|(id, entry)| (entry.layer, id, entry))
            .collect();
        subjects.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
        subjects
            .into_iter()
            .flat_map(|(_, _, entry)| entry.findings.iter().cloned())
            .collect()
    }

    /// Brings the findings up to date after an edit. `layers` is the city after the edit, and
    /// `changed` holds the identifier of every feature the edit added, changed or removed.
    ///
    /// It checks again the changed features, the features that name them, and the features
    /// whose bounding boxes meet a changed feature's box before or after the edit, and returns
    /// their identifiers in order. A removed feature's findings are dropped.
    pub fn revalidate(&mut self, layers: &PhysicalLayers, changed: &[Id]) -> Vec<Id> {
        let mut affected = BTreeSet::new();
        let mut subjects = BTreeMap::new();
        for id in changed {
            affected.insert(id.clone());
            if let Some(entry) = self.entries.get(id) {
                self.neighbours(entry.bounds, &mut affected);
            }
            if let Some(dependents) = self.dependents.get(id) {
                affected.extend(dependents.iter().cloned());
            }
            if let Some(subject) = subject(layers, id) {
                self.neighbours(subject.geometry.bounds(), &mut affected);
                subjects.insert(id.clone(), subject);
            }
        }
        for id in &affected {
            self.remove(id);
            let subject = match subjects.remove(id) {
                Some(subject) => Some(subject),
                None => subject(layers, id),
            };
            if let Some(subject) = subject {
                self.add(&subject);
            }
        }
        affected.into_iter().collect()
    }

    /// Adds to `affected` the subjects whose boxes meet `bounds`.
    fn neighbours(&self, bounds: Option<Rect>, affected: &mut BTreeSet<Id>) {
        if let Some(bounds) = bounds {
            affected.extend(
                self.index
                    .query_rect(bounds)
                    .into_iter()
                    .map(|key| self.keys[&key].clone()),
            );
        }
    }

    /// Checks a subject and keeps what it found.
    fn add(&mut self, subject: &Subject) {
        let key = self.next_key;
        self.next_key += 1;
        let bounds = subject.geometry.bounds();
        if let Some(bounds) = bounds {
            self.index.insert(key, bounds);
        }
        self.keys.insert(key, subject.id.clone());
        for read in &subject.reads {
            self.dependents
                .entry(read.clone())
                .or_default()
                .insert(subject.id.clone());
        }
        let entry = Entry {
            layer: subject.layer,
            key,
            bounds,
            reads: subject.reads.clone(),
            findings: check(subject),
        };
        self.entries.insert(subject.id.clone(), entry);
    }

    /// Forgets a subject and its findings, if it is kept.
    fn remove(&mut self, id: &Id) {
        let Some(entry) = self.entries.remove(id) else {
            return;
        };
        self.index.remove(&entry.key);
        self.keys.remove(&entry.key);
        for read in &entry.reads {
            if let Some(dependents) = self.dependents.get_mut(read) {
                dependents.remove(id);
                if dependents.is_empty() {
                    self.dependents.remove(read);
                }
            }
        }
    }
}

/// Validates every feature of `layers` and returns the findings, as [`Validation::findings`]
/// orders them.
#[must_use]
pub fn validate(layers: &PhysicalLayers) -> Vec<Finding> {
    Validation::new(layers).findings()
}

#[cfg(test)]
mod tests;
