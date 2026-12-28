//! Where on a network the buildings and parcels of the city are.

use std::iter::successors;

use tenure_core::geom::{
    Point, Rect, SpatialIndex, SquaredDistance, centroid, squared_distance_to_segment,
};
use tenure_core::layers::PhysicalLayers;
use tenure_core::layers::cadastre::Parcel;
use tenure_core::layers::streets::{StreetNode, StreetSegment, Streets};
use tenure_core::layers::structures::Structure;
use tenure_core::query::{nearest_offset, round_distance};
use tenure_core::table::Handle;

use super::level::{nearest, point_along};
use super::network::{Network, Segment, line};

/// How far around a point its nearest segment is looked for first, in decimetres. It is about the
/// distance between streets.
const FIRST_MARGIN: u32 = 500;

/// What a place is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    /// A street segment, at an offset from its start.
    Segment(Handle<StreetSegment>, u32),
    /// A street node, as a gateway is.
    Node(Handle<StreetNode>),
}

/// Where a trip starts or ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// What it is on.
    pub site: Site,
    /// The point of the street there.
    pub at: Point,
    /// The straight line from the street to the feature, for a feature that no street serves. It is
    /// added to every trip.
    pub aside: u32,
}

/// The way along its segment from a place to one of the segment's nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct End {
    /// The node, by its position in [`Network::nodes`].
    pub node: u32,
    /// The level distance to it.
    pub level: u32,
    /// The measured length to it.
    pub length: u32,
}

impl Network {
    /// The place of a building: the first of its entrances that is on the network, or else that of
    /// its parcel's frontage, or else the nearest point of the network to the middle of its
    /// footprint.
    ///
    /// It is `None` if the network has no segments, or the building isn't in the city.
    #[must_use]
    pub fn structure_place(
        &self,
        layers: &PhysicalLayers,
        structure: Handle<Structure>,
    ) -> Option<Place> {
        let ((_, rows), row) = layers.structures.block(structure)?;
        let mut entrances = rows.entrances[row].iter();
        entrances
            .find_map(|entrance| self.along(&layers.streets, entrance.along, entrance.offset))
            .or_else(|| self.frontage_place(layers, rows.parcel[row]))
            .or_else(|| {
                self.nearest_place(&layers.streets, centroid(&rows.footprint[row])?.round())
            })
    }

    /// The place of a parcel: the middle of the first span of its frontage that is on the network,
    /// or else the nearest point of the network to the parcel's middle.
    ///
    /// It is `None` if the network has no segments, or the parcel isn't in the city.
    #[must_use]
    pub fn parcel_place(&self, layers: &PhysicalLayers, parcel: Handle<Parcel>) -> Option<Place> {
        self.frontage_place(layers, parcel).or_else(|| {
            let ((_, rows), row) = layers.cadastre.parcels.block(parcel)?;
            self.nearest_place(&layers.streets, centroid(&rows.ring[row])?.round())
        })
    }

    /// The place of a street node, such as a gateway's, if it is on the network.
    #[must_use]
    pub fn node_place(&self, node: Handle<StreetNode>) -> Option<Place> {
        let at = self.nodes()[self.node(node)? as usize].at;
        Some(Place {
            site: Site::Node(node),
            at,
            aside: 0,
        })
    }

    fn frontage_place(&self, layers: &PhysicalLayers, parcel: Handle<Parcel>) -> Option<Place> {
        let ((_, rows), row) = layers.cadastre.parcels.block(parcel)?;
        rows.frontage[row].iter().find_map(|span| {
            let middle = u32::midpoint(span.from, span.to);
            self.along(&layers.streets, span.along, middle)
        })
    }

    /// The place at `offset` along a street segment, or at its end if it is shorter, if the segment
    /// is on the network.
    fn along(
        &self,
        streets: &Streets,
        segment: Handle<StreetSegment>,
        offset: u32,
    ) -> Option<Place> {
        let length = self.segments()[self.segment(segment)? as usize].length;
        let offset = offset.min(length);
        Some(Place {
            site: Site::Segment(segment, offset),
            at: point_along(&centreline(streets, segment)?, offset.into()),
            aside: 0,
        })
    }

    /// The place on the network nearest to `p`, on the first segment in identifier order among
    /// equals. It is `None` if the network has no segments.
    ///
    /// The first call puts the boxes of the segments in an index, which the network keeps. So
    /// `streets` are always those that the network was made from.
    fn nearest_place(&self, streets: &Streets, p: Point) -> Option<Place> {
        let boxes = self.boxes.get_or_init(|| {
            let mut boxes = SpatialIndex::new();
            for (at, segment) in self.segments().iter().enumerate() {
                let line = centreline(streets, segment.handle);
                if let Some(rect) = line.and_then(|line| Rect::of_points(&line)) {
                    boxes.insert(at, rect);
                }
            }
            boxes
        });
        let mut margins = successors(Some(FIRST_MARGIN), |margin| margin.checked_mul(2));
        let near = margins.find_map(|margin| {
            let near = boxes.query_rect(Rect::of_point(p).expanded(margin));
            let segments = near.iter().map(|&at| &self.segments()[at]);
            // One that is farther than the margin may not be the nearest.
            nearest_on(streets, p, segments).filter(|place| place.aside < margin)
        });
        near.or_else(|| nearest_on(streets, p, self.segments()))
    }

    /// The places on the network nearest to each of `points`, as of a well, on the first segment in
    /// identifier order among equals. Each is `None` if the network has no segments.
    #[must_use]
    pub fn point_places(&self, streets: &Streets, points: &[Point]) -> Vec<Option<Place>> {
        let points = points.iter();
        points.map(|&p| self.nearest_place(streets, p)).collect()
    }

    /// The ways from a place to the two nodes of its segment, from the segment's start first, or
    /// `None` if the place isn't on the network. A place at a node has that node twice.
    ///
    /// A place divides its segment's level distance in proportion to its offset.
    #[must_use]
    pub fn ends(&self, place: &Place) -> Option<[End; 2]> {
        match place.site {
            Site::Node(node) => {
                let node = self.node(node)?;
                let end = End {
                    node,
                    level: 0,
                    length: 0,
                };
                Some([end; 2])
            }
            Site::Segment(segment, offset) => {
                let segment = self.segments()[self.segment(segment)? as usize];
                let offset = offset.min(segment.length);
                let part = u128::from(segment.level) * u128::from(offset);
                let level = nearest(part, u128::from(segment.length.max(1))) as u32;
                Some([
                    End {
                        node: segment.from,
                        level,
                        length: offset,
                    },
                    End {
                        node: segment.to,
                        level: segment.level - level,
                        length: segment.length - offset,
                    },
                ])
            }
        }
    }
}

/// The place nearest to `p` on some segments of a network, given in identifier order, on the first
/// among equals.
fn nearest_on<'a>(
    streets: &Streets,
    p: Point,
    segments: impl IntoIterator<Item = &'a Segment>,
) -> Option<Place> {
    let mut best: Option<(SquaredDistance, Handle<StreetSegment>, Vec<Point>)> = None;
    for segment in segments {
        let line = centreline(streets, segment.handle)?;
        let pieces = line.windows(2);
        let distance = pieces.map(|piece| squared_distance_to_segment(p, piece[0], piece[1]));
        let distance = distance.min()?;
        if best.as_ref().is_none_or(|(least, ..)| distance < *least) {
            best = Some((distance, segment.handle, line));
        }
    }
    let (distance, segment, line) = best?;
    let (offset, _) = nearest_offset(&line, p)?;
    Some(Place {
        site: Site::Segment(segment, u32::try_from(offset).unwrap_or(u32::MAX)),
        at: point_along(&line, offset),
        aside: u32::try_from(round_distance(distance)).unwrap_or(u32::MAX),
    })
}

/// The centreline of a street segment of the city.
fn centreline(streets: &Streets, segment: Handle<StreetSegment>) -> Option<Vec<Point>> {
    let ((_, rows), row) = streets.segments.block(segment)?;
    let at = |node| streets.nodes.get(node).map(|(_, (at, _))| at);
    Some(line(at(rows.from[row])?, &rows.via[row], at(rows.to[row])?))
}
