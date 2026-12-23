//! The features of every layer as validation sees them: their handles, the features each names,
//! and, for the physical layers, the shape their geometric checks and bounding boxes come from.

use crate::document::{FeatureTable, Id, Layer};
use crate::geom::{Point, Rect};
use crate::layers::actors::Place;
use crate::layers::establishments::{Operator, Premises};
use crate::layers::finishes::Finish;
use crate::layers::fortifications::FortificationShape;
use crate::layers::gazetteer::{Name, Named};
use crate::layers::holdings::{Holder, HoldingObject, Party};
use crate::layers::{LAYERS, Layers, Shape as LayerShape};
use crate::table::{Columns, Handle};

use super::{Context, Subject};

/// The index in [`LAYERS`] of the gazetteer.
pub(crate) const NAMES: usize = LAYERS.len() - 2;

/// The index in [`LAYERS`] of the town's finishes, the top layer.
pub(crate) const FINISHES: usize = LAYERS.len() - 1;

/// The handle of a feature of any layer of the document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeatureHandle {
    /// A feature of a layer beneath the gazetteer.
    Beneath(Named),
    /// An entry of the gazetteer.
    Name(Handle<Name>),
    /// One of the town's finishes.
    Finish(Handle<Finish>),
}

impl FeatureHandle {
    /// The feature `id` of layer `layer`, an index into [`LAYERS`], if that layer has it. An
    /// identifier is unique across the document when it loads, but an edit can give two layers
    /// the same one, so a feature is found by its layer and identifier together.
    #[must_use]
    pub fn resolve(layers: &Layers, layer: usize, id: &Id) -> Option<Self> {
        let physical = &layers.physical;
        let region = &layers.region;
        let actors = &layers.actors;
        let id = id.as_str();
        let named = match layer {
            0 => physical.districts.handle(id).map(Named::District),
            1 => physical.terrain.terraces.handle(id).map(Named::Terrace),
            2 => physical
                .terrain
                .spot_heights
                .handle(id)
                .map(Named::SpotHeight),
            3 => physical.terrain.breaklines.handle(id).map(Named::Breakline),
            4 => physical.water.handle(id).map(Named::Water),
            5 => physical.fortifications.handle(id).map(Named::Fortification),
            6 => physical.streets.nodes.handle(id).map(Named::StreetNode),
            7 => physical
                .streets
                .segments
                .handle(id)
                .map(Named::StreetSegment),
            8 => physical
                .cadastre
                .city_blocks
                .handle(id)
                .map(Named::CityBlock),
            9 => physical.cadastre.parcels.handle(id).map(Named::Parcel),
            10 => physical.structures.handle(id).map(Named::Structure),
            11 => region.rural_units.handle(id).map(Named::RuralUnit),
            12 => region.gateways.handle(id).map(Named::Gateway),
            13 => region.route_legs.handle(id).map(Named::RouteLeg),
            14 => region.routes.handle(id).map(Named::Route),
            15 => region.channels.handle(id).map(Named::Channel),
            16 => region.tracts.handle(id).map(Named::Tract),
            17 => layers.dwellings.handle(id).map(Named::Dwelling),
            18 => actors.actors.handle(id).map(Named::Actor),
            19 => actors.households.handle(id).map(Named::Household),
            20 => actors.persons.handle(id).map(Named::Person),
            21 => layers.holdings.handle(id).map(Named::Holding),
            22 => layers.establishments.handle(id).map(Named::Establishment),
            NAMES => return layers.gazetteer.handle(id).map(Self::Name),
            FINISHES => return layers.finishes.handle(id).map(Self::Finish),
            _ => unreachable!("there are {} layers", LAYERS.len()),
        };
        named.map(Self::Beneath)
    }

    /// The layers that have a feature `id`, as indices into [`LAYERS`], from the bottom.
    pub(crate) fn layers_of(layers: &Layers, id: &Id) -> Vec<usize> {
        (0..LAYERS.len())
            .filter(|&layer| Self::resolve(layers, layer, id).is_some())
            .collect()
    }
}

/// The index in [`LAYERS`] of the layer named `name`.
pub(crate) fn layer_index(name: &str) -> usize {
    LAYERS
        .iter()
        .position(|spec| spec.name == name)
        .expect("every layer is in LAYERS")
}

/// The index in [`LAYERS`] of layer `L`.
pub(crate) fn layer_of<L: Layer>() -> usize {
    layer_index(L::SPEC.name)
}

/// The feature `handle` of `table`, as a subject, or `None` if it is no longer in the place.
fn feature<L: Layer, C: Columns + Clone>(
    table: &FeatureTable<L, C>,
    handle: Handle<L>,
) -> Option<Subject> {
    table.id(handle).map(|id| Subject::Feature {
        layer: layer_of::<L>(),
        id: id.clone(),
    })
}

/// The identifiers of a table's features, in identifier order.
fn ids<L, C: Columns + Clone>(table: &FeatureTable<L, C>) -> impl Iterator<Item = Id> + '_ {
    table.index().iter().map(|(id, _)| id.clone())
}

/// The identifiers of the features of layer `layer`, an index into [`LAYERS`], in identifier
/// order.
pub(crate) fn layer_ids(layers: &Layers, layer: usize) -> Vec<Id> {
    let physical = &layers.physical;
    let region = &layers.region;
    let actors = &layers.actors;
    match layer {
        0 => ids(&physical.districts).collect(),
        1 => ids(&physical.terrain.terraces).collect(),
        2 => ids(&physical.terrain.spot_heights).collect(),
        3 => ids(&physical.terrain.breaklines).collect(),
        4 => ids(&physical.water).collect(),
        5 => ids(&physical.fortifications).collect(),
        6 => ids(&physical.streets.nodes).collect(),
        7 => ids(&physical.streets.segments).collect(),
        8 => ids(&physical.cadastre.city_blocks).collect(),
        9 => ids(&physical.cadastre.parcels).collect(),
        10 => ids(&physical.structures).collect(),
        11 => ids(&region.rural_units).collect(),
        12 => ids(&region.gateways).collect(),
        13 => ids(&region.route_legs).collect(),
        14 => ids(&region.routes).collect(),
        15 => ids(&region.channels).collect(),
        16 => ids(&region.tracts).collect(),
        17 => ids(&layers.dwellings).collect(),
        18 => ids(&actors.actors).collect(),
        19 => ids(&actors.households).collect(),
        20 => ids(&actors.persons).collect(),
        21 => ids(&layers.holdings).collect(),
        22 => ids(&layers.establishments).collect(),
        NAMES => ids(&layers.gazetteer).collect(),
        FINISHES => ids(&layers.finishes).collect(),
        _ => unreachable!("there are {} layers", LAYERS.len()),
    }
}

/// The identifiers of the features that feature `handle` names, in the order of its fields, each
/// once. A reference to a feature no longer in the place names nothing.
pub(crate) fn references(layers: &Layers, handle: FeatureHandle) -> Vec<Subject> {
    let physical = &layers.physical;
    let region = &layers.region;
    let actors = &layers.actors;
    let mut out: Vec<Subject> = Vec::new();
    let mut add = |feature: Option<Subject>| {
        if let Some(feature) = feature
            && !out.contains(&feature)
        {
            out.push(feature);
        }
    };
    match handle {
        FeatureHandle::Beneath(named) => match named {
            Named::District(h) => {
                if let Some(row) = row(physical.districts.get(h))
                    && let Some(within) = row.within
                {
                    add(feature(&physical.districts, within));
                }
            }
            Named::Terrace(_)
            | Named::SpotHeight(_)
            | Named::Breakline(_)
            | Named::CityBlock(_)
            | Named::RuralUnit(_)
            | Named::RouteLeg(_) => {}
            Named::Water(h) => {
                for fed in row(physical.water.get(h))
                    .map(|r| r.fed_by)
                    .unwrap_or_default()
                {
                    add(feature(&physical.water, fed));
                }
            }
            Named::Fortification(h) => {
                if let Some(row) = row(physical.fortifications.get(h))
                    && let FortificationShape::On(on) = row.shape
                {
                    add(feature(&physical.fortifications, on.along));
                }
            }
            Named::StreetNode(h) => {
                if let Some((_, (_, Some(gate)))) = physical.streets.nodes.get(h) {
                    add(feature(&physical.fortifications, gate));
                }
            }
            Named::StreetSegment(h) => {
                if let Some(row) = row(physical.streets.segments.get(h)) {
                    add(feature(&physical.streets.nodes, row.from));
                    add(feature(&physical.streets.nodes, row.to));
                }
            }
            Named::Parcel(h) => {
                if let Some(row) = row(physical.cadastre.parcels.get(h)) {
                    add(feature(&physical.cadastre.city_blocks, row.city_block));
                    for span in &row.frontage {
                        add(feature(&physical.streets.segments, span.along));
                    }
                }
            }
            Named::Structure(h) => {
                if let Some(row) = row(physical.structures.get(h)) {
                    add(feature(&physical.cadastre.parcels, row.parcel));
                    for entrance in &row.entrances {
                        add(feature(&physical.streets.segments, entrance.along));
                    }
                }
            }
            Named::Gateway(h) => {
                if let Some(gateway) = row(region.gateways.get(h)) {
                    add(feature(&physical.streets.nodes, gateway.node));
                }
            }
            Named::Route(h) => {
                if let Some(row) = row(region.routes.get(h)) {
                    add(feature(&region.rural_units, row.rural_unit));
                    add(feature(&region.gateways, row.gateway));
                    for leg in row.legs {
                        add(feature(&region.route_legs, leg));
                    }
                }
            }
            Named::Channel(h) => {
                if let Some(row) = row(region.channels.get(h)) {
                    for channel in row.fed_by {
                        add(feature(&region.channels, channel));
                    }
                    for water in row.fed_by_water {
                        add(feature(&physical.water, water));
                    }
                    for unit in row.waters {
                        add(feature(&region.rural_units, unit));
                    }
                    for water in row.feeds {
                        add(feature(&physical.water, water));
                    }
                }
            }
            Named::Tract(h) => {
                if let Some(row) = row(region.tracts.get(h)) {
                    for unit in row.rural_units {
                        add(feature(&region.rural_units, unit));
                    }
                    for district in row.districts {
                        add(feature(&physical.districts, district));
                    }
                    for parcel in row.parcels {
                        add(feature(&physical.cadastre.parcels, parcel));
                    }
                    for leg in row.route_legs {
                        add(feature(&region.route_legs, leg));
                    }
                    for work in row.protected_by.into_iter().chain(row.flooded_by) {
                        add(work
                            .id(physical, &region.route_legs)
                            .map(|id| Subject::Feature {
                                layer: layer_index(work.layer()),
                                id: id.clone(),
                            }));
                    }
                }
            }
            Named::Dwelling(h) => {
                if let Some(row) = row(layers.dwellings.get(h)) {
                    add(feature(&physical.structures, row.structure));
                }
            }
            Named::Actor(h) => {
                if let Some(row) = row(actors.actors.get(h)) {
                    if let Some(overlord) = row.overlord {
                        add(feature(&actors.actors, overlord));
                    }
                    for place in row.jurisdiction {
                        add(match place {
                            Place::District(h) => feature(&physical.districts, h),
                            Place::CityBlock(h) => feature(&physical.cadastre.city_blocks, h),
                            Place::RuralUnit(h) => feature(&region.rural_units, h),
                            Place::Gateway(h) => feature(&region.gateways, h),
                            Place::RouteLeg(h) => feature(&region.route_legs, h),
                        });
                    }
                }
            }
            Named::Household(h) => {
                if let Some(row) = row(actors.households.get(h)) {
                    for actor in [row.keeper, row.family_of].into_iter().flatten() {
                        add(feature(&actors.actors, actor));
                    }
                }
            }
            Named::Person(h) => {
                if let Some(row) = row(actors.persons.get(h)) {
                    add(feature(&actors.households, row.household));
                }
            }
            Named::Holding(h) => {
                if let Some(row) = row(layers.holdings.get(h)) {
                    add(match row.object {
                        HoldingObject::Parcel(h) => feature(&physical.cadastre.parcels, h),
                        HoldingObject::Dwelling(h) => feature(&layers.dwellings, h),
                        HoldingObject::RuralUnit(h, _) => feature(&region.rural_units, h),
                    });
                    if let Some(held_of) = row.held_of {
                        add(feature(&layers.holdings, held_of));
                    }
                    if let Holder::Party(party) = row.holder {
                        add(party_feature(layers, party));
                    }
                }
            }
            Named::Establishment(h) => {
                if let Some(row) = row(layers.establishments.get(h)) {
                    add(match row.premises {
                        Premises::Structure(h) => feature(&physical.structures, h),
                        Premises::Parcel(h) => feature(&physical.cadastre.parcels, h),
                    });
                    if let Operator::Party(party) = row.operator {
                        add(party_feature(layers, party));
                    }
                }
            }
        },
        FeatureHandle::Name(h) => {
            if let Some(row) = row(layers.gazetteer.get(h)) {
                for named in row.of {
                    add(named.id(layers.beneath()).map(|id| Subject::Feature {
                        layer: layer_index(named.layer()),
                        id: id.clone(),
                    }));
                }
            }
        }
        FeatureHandle::Finish(_) => {}
    }
    out
}

/// The actor or authored household `party`, as a subject, or `None` if it is no longer in the
/// place.
fn party_feature(layers: &Layers, party: Party) -> Option<Subject> {
    match party {
        Party::Actor(h) => feature(&layers.actors.actors, h),
        Party::Household(h) => feature(&layers.actors.households, h),
    }
}

/// The shape a check of geometry sees.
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
    /// The bounding box of the shape. A line with a width has its box grown on every side by
    /// half its width, rounded up.
    fn bounds(&self) -> Option<Rect> {
        match self {
            Geometry::None => None,
            Geometry::Point(p) => Some(Rect::of_point(*p)),
            Geometry::Line { line, width, .. } => line_bounds(line, *width),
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

/// The box of a line's vertices, grown on every side by half its width, rounded up.
fn line_bounds(line: &[Point], width: Option<u32>) -> Option<Rect> {
    Rect::of_points(line).map(|r| r.expanded(width.unwrap_or(0).div_ceil(2)))
}

/// A feature of the physical layers as the checks of geometry see it.
#[derive(Clone, Debug)]
pub(crate) struct Shape {
    /// The feature.
    pub id: Id,
    /// What the feature is, in words, such as `street segment`.
    pub kind: &'static str,
    /// The field that holds its geometry, such as `ring` or `footprint`.
    pub field: &'static str,
    /// The vertices the feature itself holds. A street segment's line also passes through its
    /// nodes, which hold their own points.
    pub own: Vec<Point>,
    /// Its shape.
    pub geometry: Geometry,
    /// Its bounding box, if it has one.
    pub bounds: Option<Rect>,
}

/// The shape of a shape of water or a fortification, and the field that holds it.
fn of_shape(shape: LayerShape) -> (&'static str, Geometry) {
    match shape {
        LayerShape::Point(p) => ("at", Geometry::Point(p)),
        LayerShape::Line { line, width } => (
            "line",
            Geometry::Line {
                line,
                width: Some(width),
                distinct_vertices: false,
            },
        ),
        LayerShape::Area(ring) => (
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

/// The shape of the subject of `context`, if it is a feature of the physical layers. A street
/// segment's line reads its nodes, which `context` records.
pub(crate) fn shape(context: &mut Context<'_>) -> Option<Shape> {
    let Some(FeatureHandle::Beneath(named)) = context.handle() else {
        return None;
    };
    let physical = &context.layers().physical;
    let mut point_works = Vec::new();
    let (kind, field, geometry) = match named {
        Named::District(h) => (
            "district",
            "ring",
            ring(row(physical.districts.get(h))?.ring),
        ),
        Named::Terrace(h) => {
            let geometry = Geometry::Ring {
                ring: row(physical.terrain.terraces.get(h))?.ring,
                either_winding: true,
            };
            ("terrace", "ring", geometry)
        }
        Named::SpotHeight(h) => {
            let (at, _) = row(physical.terrain.spot_heights.get(h))?;
            ("spot height", "at", Geometry::Point(at))
        }
        Named::Breakline(h) => {
            let row = row(physical.terrain.breaklines.get(h))?;
            let geometry = Geometry::Line {
                line: row.vertices.iter().map(|&(p, _)| p).collect(),
                width: None,
                distinct_vertices: true,
            };
            ("breakline", "vertices", geometry)
        }
        Named::Water(h) => {
            let (field, geometry) = of_shape(row(physical.water.get(h))?.shape);
            ("water", field, geometry)
        }
        Named::Fortification(h) => {
            let (field, geometry) = match row(physical.fortifications.get(h))?.shape {
                FortificationShape::Shape(shape) => of_shape(shape),
                FortificationShape::On(_) => ("on", Geometry::None),
            };
            ("fortification", field, geometry)
        }
        Named::StreetNode(h) => {
            let (at, _) = row(physical.streets.nodes.get(h))?;
            ("street node", "at", Geometry::Point(at))
        }
        Named::StreetSegment(h) => return segment_shape(context, h),
        Named::CityBlock(h) => (
            "city block",
            "ring",
            ring(row(physical.cadastre.city_blocks.get(h))?.ring),
        ),
        Named::Parcel(h) => {
            let parcel = row(context.get(&physical.cadastre.parcels, h))?;
            point_works = parcel.points;
            ("parcel", "ring", ring(parcel.ring))
        }
        Named::Structure(h) => (
            "structure",
            "footprint",
            ring(row(physical.structures.get(h))?.footprint),
        ),
        _ => return None,
    };
    let mut own = geometry.points().to_vec();
    own.extend(point_works.into_iter().map(|point| point.at));
    Some(Shape {
        id: context.id()?.clone(),
        kind,
        field,
        own,
        bounds: geometry.bounds(),
        geometry,
    })
}

/// The shape of a street segment, whose line runs from its `from` node through its `via`
/// vertices to its `to` node.
fn segment_shape(
    context: &mut Context<'_>,
    handle: Handle<crate::layers::streets::StreetSegment>,
) -> Option<Shape> {
    let layers = context.layers();
    let (_, row) = layers.physical.streets.segments.get(handle)?;
    let nodes = &layers.physical.streets.nodes;
    let from = context.get(nodes, row.from);
    let to = context.get(nodes, row.to);
    let width = Some(row.width);
    // A segment whose node is not in the place has no line to check, though its own vertices
    // are still checked against the coordinate limit, and it is boxed by them. Topology reports
    // the missing node.
    let (geometry, bounds) = match (from, to) {
        (Some((_, (from, _))), Some((_, (to, _)))) => {
            let mut line = Vec::with_capacity(row.via.len() + 2);
            line.push(from);
            line.extend_from_slice(&row.via);
            line.push(to);
            let geometry = Geometry::Line {
                line,
                width,
                distinct_vertices: false,
            };
            let bounds = geometry.bounds();
            (geometry, bounds)
        }
        _ => (Geometry::None, line_bounds(&row.via, width)),
    };
    Some(Shape {
        id: context.id()?.clone(),
        kind: "street segment",
        field: "line",
        own: row.via,
        geometry,
        bounds,
    })
}

/// The row of a table's `get`, without its frame.
fn row<F, R>(get: Option<(F, R)>) -> Option<R> {
    get.map(|(_, row)| row)
}
