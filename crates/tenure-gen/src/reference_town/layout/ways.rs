//! The streets, the blocks of the grid, and the strips of lots along streets.

use tenure_core::document::Id;
use tenure_core::geom::{Point, centroid, squared_distance_to_segment, twice_area};
use tenure_core::layers::cadastre::{CityBlock, CityBlockRecord};
use tenure_core::layers::position::{Position, Side, Span};
use tenure_core::layers::streets::{
    StreetNode, StreetNodeRecord, StreetSegment, StreetSegmentRecord,
};
use tenure_core::query::nearest_offset;
use tenure_core::validate::plausibility::{frontage_gap, side_of_street};
use tenure_core::validate::topology::span_fault;

use super::super::{Building, Error, FloorArea, Lot, Shortened, Spot, Strip, Way};
use super::buildings::{self, Standing, structure_id};
use super::grid::GridBlock;
use super::junctions::{Network, Node, Route};
use super::land::{Stretch, Taken};
use super::plots;
use super::walls::PlacedWall;
use super::water::WaterLine;
use super::{
    Builder, Ground, check_works, external, fault, id, key, lot_features, off_lot, parcel_id,
    segment_works, widths,
};
use crate::block;
use crate::line::Line;
use crate::strip::{self, Fault, Frontage, Judged, Plot, Refusal, Size};

/// A segment of a street, placed.
struct Segment {
    id: Id,
    /// Where it starts and ends along its street.
    along: (u32, u32),
    width: u32,
    /// Its centreline.
    line: Vec<Point>,
    /// The length of its centreline, which can differ from its length along its street by the
    /// rounding of a junction.
    length: u32,
}

impl Segment {
    /// The distance along the segment of the point `at` along its street.
    fn offset(&self, at: u32) -> u32 {
        let (start, end) = self.along;
        let whole = u64::from(end - start).max(1);
        let offset = u64::from(at - start) * u64::from(self.length) + whole / 2;
        u32::try_from(offset / whole).unwrap_or(self.length)
    }
}

/// A street, placed: its centreline as it is described, and the segments it is divided into.
struct PlacedWay<'a> {
    way: &'a Way,
    line: &'a Line,
    /// Where each of its segments ends along it, and its width there.
    widths: Vec<(u32, u32)>,
    segments: Vec<Segment>,
}

/// A stretch of a street segment that a lot fronts.
struct Fronted<'a> {
    segment: &'a Segment,
    /// Where it starts and ends along the street.
    along: (u32, u32),
    span: Span<Id>,
}

impl PlacedWay<'_> {
    /// The street as a row of lots on its side `side` fronts it.
    fn beside(&self, side: Side) -> Frontage<'_> {
        Frontage {
            line: self.line,
            side,
            widths: &self.widths,
        }
    }

    /// The frontage of `plot` on the side `side` of the street, with a span for each segment it
    /// fronts. A lot at a sharp bend can reach past the line of a segment, and then lies on the
    /// wrong side of it to front it, and one set back to the edge of a wider segment
    /// can lie too far from it.
    fn frontage(&self, side: Side, plot: &Plot) -> Vec<Fronted<'_>> {
        let Some(inside) = centroid(&plot.ring).map(|c| c.round()) else {
            return Vec::new();
        };
        let (a, b) = plot.along;
        self.segments
            .iter()
            .filter(|segment| segment.along.0 < b && a < segment.along.1)
            .map(|segment| {
                let along = (a.max(segment.along.0), b.min(segment.along.1));
                let span = Span {
                    along: segment.id.clone(),
                    side,
                    from: segment.offset(along.0),
                    to: segment.offset(along.1),
                };
                Fronted {
                    segment,
                    along,
                    span,
                }
            })
            .filter(|Fronted { segment, span, .. }| {
                span.from < span.to
                    && span_fault(&segment.line, segment.width, span, &plot.ring, inside).is_none()
                    && frontage_gap(
                        &segment.line,
                        segment.width,
                        (span.from, span.to),
                        &plot.ring,
                    )
                    .is_none()
            })
            .collect()
    }
}

/// Adds the streets and their junctions, which are `network`, the blocks of the grid, and the strips
/// along the streets, which give way to the wall `wall` and the lines of water `water`.
pub(super) fn add(
    builder: &mut Builder<'_>,
    wall: Option<&PlacedWall<'_>>,
    network: &Network<'_>,
    water: &[WaterLine],
) -> Result<(), Error> {
    let town = builder.town;
    for (junction, at) in &network.junctions {
        let mark = junction.mark.unwrap_or(town.mark);
        let record = StreetNodeRecord {
            gate: None,
            at: *at,
        };
        builder.add::<StreetNode>(id(&junction.id)?, mark, None, record)?;
    }
    let ways = network
        .routes
        .iter()
        .map(|route| street(builder, route))
        .collect::<Result<Vec<_>, _>>()?;

    let segments = ways.iter().map(|way| {
        let segments = way.segments.iter().map(|segment| Stretch {
            line: segment.line.clone(),
            width: segment.width,
        });
        segments.collect()
    });
    let blocks = &builder.expanded.blocks;
    let mut taken = Taken::new(
        town,
        blocks,
        wall,
        water,
        network.routes.iter().zip(segments),
    )?;
    let streets = ways.iter().flat_map(|placed| {
        placed.segments.iter().map(|segment| {
            let street = block::Street {
                line: segment.line.clone(),
                width: segment.width,
            };
            (segment.id.clone(), placed.way.id.as_str(), street)
        })
    });
    plots::add(builder, streets.collect(), &mut taken)?;
    for block in blocks {
        grid_block(builder, &ways, block)?;
    }
    for strip in &town.strips {
        let Some(way) = ways.iter().find(|placed| placed.way.id == strip.way) else {
            return Err(fault(format!(
                "the strip `{}` is on `{}`, which is not a street of the town",
                strip.id, strip.way
            )));
        };
        let ring = lay_out(builder, way, strip, &taken)?;
        taken.take(ring);
    }
    Ok(())
}

/// Adds the nodes of the street `route` that are not junctions or at gates, its segments and its name.
fn street<'a>(builder: &mut Builder<'_>, route: &'a Route<'_>) -> Result<PlacedWay<'a>, Error> {
    let way = route.way;
    let points: Vec<Point> = route.vertices.iter().map(|vertex| vertex.at).collect();
    let mark = way.mark.unwrap_or(builder.town.mark);
    check_works(&way.id, &way.works, way.stretches.len())?;
    let rank = way.rank.as_deref().map(key).transpose()?;
    // The place of each node among the vertices, and its identifier.
    let nodes = route.nodes()?;
    for (i, node) in &nodes {
        let vertex = &route.vertices[*i];
        if vertex.node == Node::Own {
            let record = StreetNodeRecord {
                gate: None,
                at: vertex.at,
            };
            builder.add::<StreetNode>(node.clone(), mark, None, record)?;
        }
    }
    let mut segments: Vec<Segment> = Vec::with_capacity(nodes.len());
    for (n, pair) in nodes.windows(2).enumerate() {
        let [(first, from), (last, to)] = pair else {
            unreachable!("a window of two")
        };
        let segment = id(&builder.expanded.segment(&way.id, n, nodes.len() - 1))?;
        let start = &route.vertices[*first];
        let number = start.stretch;
        let stretch = &way.stretches[number];
        let line = points[*first..=*last].to_vec();
        let record = StreetSegmentRecord {
            from: from.clone(),
            to: to.clone(),
            kind: key(&stretch.kind)?,
            works: segment_works(segment.as_str(), &way.works, number + 1, start.bridge)?,
            rank: rank.clone(),
            width: stretch.width,
            via: line[1..line.len() - 1].to_vec(),
        };
        builder.add::<StreetSegment>(segment.clone(), mark, None, record)?;
        segments.push(Segment {
            id: segment,
            along: (start.offset, route.vertices[*last].offset),
            width: stretch.width,
            length: Line::new(&line).map_or(0, |line| line.length()),
            line,
        });
    }
    if let Some(name) = &way.name {
        let of = segments.iter().map(|segment| segment.id.clone()).collect();
        builder.name(id(&way.id)?, mark, name, of)?;
    }
    let widths = segments
        .iter()
        .map(|segment| (segment.along.1, segment.width))
        .collect();
    Ok(PlacedWay {
        way,
        line: &route.line,
        widths,
        segments,
    })
}

/// The error of the row of lots `of`, whose parcels are `parcels`.
fn refused(of: &str, parcels: &[Id], Refusal { lot, fault: what }: Refusal) -> Error {
    match what {
        Fault::NoRoom => fault(format!("{of} {what}")),
        _ => fault(format!("the lot `{}` {what}", parcels[lot])),
    }
}

/// Cuts the row of lots `row`, which is of `of`, a block or strip, along the street `way`. It gives the
/// parcel of each lot, numbered after the `before` lots of the block's other row, and its land.
fn cut(
    way: &PlacedWay<'_>,
    of: &str,
    row: &Strip,
    before: usize,
) -> Result<(Vec<Id>, Vec<Plot>), Error> {
    let (from, to) = row.along;
    if row.side == Side::Centre {
        return Err(fault(format!("{of} is on neither side of its street")));
    }
    if from >= to || to > way.line.length() {
        return Err(fault(format!(
            "{of} is not in order along its street, which is {} dm long",
            way.line.length()
        )));
    }
    let length = i32::try_from(to - from).map_err(|_| fault(format!("{of} is too long")))?;
    let sizes: Vec<Size> = row
        .lots
        .iter()
        .zip(widths(of, &row.lots, length)?)
        .map(|(lot, width)| Size {
            width: width.unsigned_abs(),
            depth: lot.depth.unwrap_or(row.depth),
        })
        .collect();
    let parcels = row
        .lots
        .iter()
        .enumerate()
        .map(|(n, lot)| parcel_id(lot, &row.id, before + n + 1))
        .collect::<Result<Vec<_>, _>>()?;
    let lots = strip::Strip::lots(&way.beside(row.side), from, &sizes)
        .map_err(|refusal| refused(of, &parcels, refusal))?;
    Ok((parcels, lots))
}

/// Adds the block `block` of the grid, whose streets are among `ways`, with its lots.
fn grid_block(
    builder: &mut Builder<'_>,
    ways: &[PlacedWay<'_>],
    block: &GridBlock,
) -> Result<(), Error> {
    let of = format!("the block `{}`", block.id);
    let mark = block.mark.unwrap_or(builder.town.mark);
    let record = CityBlockRecord {
        generation: 0,
        ring: block.ring.clone(),
    };
    let reference = external(block.external.as_ref())?;
    let block_id = id(&block.id)?;
    builder.add::<CityBlock>(block_id.clone(), mark, reference, record)?;
    let mut before = 0;
    for row in &block.rows {
        let Some(way) = ways.iter().find(|placed| placed.way.id == row.way) else {
            unreachable!("a block of the grid is between its streets")
        };
        let (parcels, plots) = cut(way, &of, row, before)?;
        before += row.lots.len();
        for ((lot, parcel), mut plot) in row.lots.iter().zip(&parcels).zip(plots) {
            // A row's lots start at the south-east corner on a block's east and west sides. The rings of the
            // grid are specified to start at the south-west one, where what reads the document can expect
            // them to.
            let corners = plot.ring.iter().enumerate();
            let first = corners.min_by_key(|(_, corner)| (corner.y, corner.x));
            let first = first.map_or(0, |(n, _)| n);
            plot.ring.rotate_left(first);
            let place = StripLot::new(&block_id, way, row.side, &plot, &plot);
            lot_features(builder, &place, parcel, lot, lot.mark.unwrap_or(mark))?;
        }
    }
    Ok(())
}

/// Adds the strip `strip` on the street `way`, shortened until it is clear of the land `taken`, with
/// every lot left in it, and gives its ring.
fn lay_out(
    builder: &mut Builder<'_>,
    way: &PlacedWay<'_>,
    strip: &Strip,
    taken: &Taken,
) -> Result<Vec<Point>, Error> {
    let of = format!("the strip `{}`", strip.id);
    let block = id(&strip.id)?;
    let (parcels, lots) = cut(way, &of, strip, 0)?;
    // Whatever is in the way of a lot, a mistake in what is on it is an error.
    let mut described: Vec<Vec<Standing>> = Vec::with_capacity(lots.len());
    for ((lot, parcel), plot) in strip.lots.iter().zip(&parcels).zip(&lots) {
        let place = StripLot::new(&block, way, strip.side, plot, plot);
        described.push(check_lot(&place, parcel, lot)?);
    }
    let cut = strip::Strip::fit(&way.beside(strip.side), &lots, |n, plot| {
        if !taken.is_clear(&strip.way, &plot.ring) {
            return Judged::Blocked;
        }
        let (lot, whole) = (&strip.lots[n], &lots[n]);
        let place = StripLot::new(&block, way, strip.side, whole, plot);
        let holds_all = || {
            let standing = check_lot(&place, &parcels[n], lot);
            standing.is_ok_and(|standing| holds_dwellings(lot, &described[n], &standing))
        };
        if place.frontage.is_empty() {
            Judged::Blocked
        } else if plot == whole || holds_all() {
            Judged::Clear
        } else {
            Judged::TooSmall
        }
    })
    .map_err(|refusal| refused(&of, &parcels, refusal))?;
    for (n, (parcel, whole)) in parcels.iter().zip(&lots).enumerate() {
        let plot = n.checked_sub(cut.first).and_then(|n| cut.plots.get(n));
        let width = plot.map(Plot::width);
        if width != Some(whole.width()) {
            builder.shortened.push(Shortened {
                strip: strip.id.clone(),
                lot: parcel.to_string(),
                width,
            });
        }
    }

    let mark = strip.mark.unwrap_or(builder.town.mark);
    let record = CityBlockRecord {
        generation: 0,
        ring: cut.ring.clone(),
    };
    let reference = external(strip.external.as_ref())?;
    builder.add::<CityBlock>(block.clone(), mark, reference, record)?;
    let lots = strip.lots.iter().zip(&parcels).zip(&lots).skip(cut.first);
    for (((lot, parcel), whole), plot) in lots.zip(&cut.plots) {
        let place = StripLot::new(&block, way, strip.side, whole, plot);
        lot_features(builder, &place, parcel, lot, lot.mark.unwrap_or(mark))?;
    }
    for (n, (lot, parcel)) in strip.lots.iter().zip(&parcels).enumerate() {
        if (cut.first..cut.first + cut.plots.len()).contains(&n) {
            continue;
        }
        builder.leaving_out = Some(format!("the lot `{parcel}`"));
        lot_features(builder, &LeftOut { block: &block }, parcel, lot, mark)?;
        builder.leaving_out = None;
    }
    Ok(cut.ring)
}

/// Checks that the buildings of `lot` and the points on it can be laid out on `place`, the land of
/// the lot, whose parcel is `parcel`, and places the buildings. A lot with no frontage has nowhere for
/// an entrance.
fn check_lot(place: &StripLot<'_>, parcel: &Id, lot: &Lot) -> Result<Vec<Standing>, Error> {
    let works = lot.points.iter().map(|work| work.at);
    for spot in works.chain(lot.water.iter().map(|water| water.site)) {
        place.point(parcel, spot)?;
    }
    let standing = place.buildings(parcel, &lot.buildings)?;
    if !place.frontage.is_empty() {
        if lot.ground.is_some() {
            let ground = id(&format!("{parcel}-ground"))?;
            place.entrance(&ground, &place.ring(), None)?;
        }
        for building in &standing {
            place.entrance(&building.structure, &building.footprint, building.door)?;
        }
    }
    Ok(standing)
}

/// Whether each building of `lot` still holds its dwellings, whose floor areas can be given in square
/// metres, as it stands in `narrowed`, in as many storeys as it needs for them as it stands in `whole`.
fn holds_dwellings(lot: &Lot, whole: &[Standing], narrowed: &[Standing]) -> bool {
    let mut buildings = lot.buildings.iter().zip(whole.iter().zip(narrowed));
    buildings.all(|(building, (whole, narrowed))| {
        // A building without dwellings can be of any size.
        if building.dwellings.is_empty() {
            return true;
        }
        // The footprint in square metres, rounded down, and the floor area of the dwellings on it.
        let areas = |standing: &Standing| {
            let storey = twice_area(&standing.footprint) / 200;
            let dwellings = building.dwellings.iter();
            let floor = dwellings.map(|dwelling| match dwelling.floor_area {
                FloorArea::Storey => storey,
                FloorArea::SquareMetres(area) => i128::from(area),
            });
            (storey, floor.sum::<i128>())
        };
        let ((whole, floor), (storey, narrowed)) = (areas(whole), areas(narrowed));
        whole > 0 && narrowed <= (floor + whole - 1) / whole * storey
    })
}

/// A lot that is left out. It has no land, so what its features say of it means nothing, and only
/// their identifiers are kept.
struct LeftOut<'a> {
    block: &'a Id,
}

impl Ground for LeftOut<'_> {
    fn block(&self) -> &Id {
        self.block
    }

    fn ring(&self) -> Vec<Point> {
        Vec::new()
    }

    fn frontage(&self) -> Vec<Span<Id>> {
        Vec::new()
    }

    fn entrance(&self, _: &Id, _: &[Point], _: Option<Point>) -> Result<Position<Id>, Error> {
        Ok(Position {
            along: self.block.clone(),
            side: Side::Centre,
            offset: 0,
        })
    }

    fn buildings(&self, parcel: &Id, buildings: &[Building]) -> Result<Vec<Standing>, Error> {
        let standing = |n| {
            Ok(Standing {
                structure: structure_id(parcel, n)?,
                footprint: Vec::new(),
                door: None,
                left_out: false,
            })
        };
        (0..buildings.len()).map(standing).collect()
    }

    fn point(&self, _: &Id, _: Spot) -> Result<Point, Error> {
        Ok(Point::new(0, 0))
    }
}

/// A lot of a strip.
struct StripLot<'a> {
    block: &'a Id,
    /// Its frontage, which is empty if it lies on the wrong side of its street or too far from it.
    frontage: Vec<Fronted<'a>>,
    plot: &'a Plot,
    /// Where it starts and ends along its street as it is described.
    whole: (u32, u32),
}

impl<'a> StripLot<'a> {
    /// The lot `plot` of the block `block`, on the side `side` of the street `way`, which is `whole`
    /// as it is described.
    fn new(
        block: &'a Id,
        way: &'a PlacedWay<'_>,
        side: Side,
        whole: &Plot,
        plot: &'a Plot,
    ) -> Self {
        Self {
            block,
            frontage: way.frontage(side, plot),
            plot,
            whole: whole.along,
        }
    }

    /// The footprint of `building`, the building `structure` of the lot `parcel`. It keeps its place on
    /// the ground where the lot is narrower than it is described, and any other than one given as
    /// points is cut off at the edge of what is left.
    fn footprint(
        &self,
        parcel: &Id,
        structure: &Id,
        building: &Building,
    ) -> Result<Vec<Point>, Error> {
        let (first, last) = self.whole;
        let (start, end) = self.plot.along;
        if let Some(corners) = &building.footprint {
            return buildings::cornered(structure, building, corners, |corner| {
                let at = first.saturating_add(corner.along).checked_sub(start);
                at.and_then(|along| self.plot.point(along, corner.back))
                    .ok_or_else(|| self.off(parcel, corner))
            });
        }
        let extent = buildings::extent(structure, building, last - first, self.plot.depth)?;
        let left = |along: u32| (first + along).clamp(start, end) - start;
        let along = (left(extent.along.0), left(extent.along.1));
        self.plot
            .footprint_within(along, extent.back)
            .map_err(|what| fault(format!("the building `{structure}` {what}")))
    }

    /// The error of the point `spot`, which is not on the lot `parcel`.
    fn off(&self, parcel: &Id, spot: Spot) -> Error {
        off_lot(parcel, spot, self.plot.width(), self.plot.rounded_depth())
    }
}

impl Ground for StripLot<'_> {
    fn block(&self) -> &Id {
        self.block
    }

    fn ring(&self) -> Vec<Point> {
        self.plot.ring.clone()
    }

    fn frontage(&self) -> Vec<Span<Id>> {
        let spans = self.frontage.iter();
        spans.map(|fronted| fronted.span.clone()).collect()
    }

    fn entrance(
        &self,
        structure: &Id,
        footprint: &[Point],
        door: Option<Point>,
    ) -> Result<Position<Id>, Error> {
        let (a, b) = self.plot.along;
        let middle = a + (b - a) / 2;
        let beside = self
            .frontage
            .iter()
            .filter(|Fronted { segment, span, .. }| {
                let side = side_of_street(footprint, &segment.line);
                side == Side::Centre || side == span.side
            });
        let position = |fronted: &Fronted<'_>, offset| Position {
            along: fronted.span.along.clone(),
            side: fronted.span.side,
            offset,
        };
        // Where two segments meet there, the entrance is on the second.
        let nearest = if let Some(door) = door {
            let nearest = beside.rev().min_by_key(|fronted| {
                let pieces = fronted.segment.line.windows(2);
                let away = pieces.map(|w| squared_distance_to_segment(door, w[0], w[1]));
                away.min()
            });
            nearest.and_then(|fronted| {
                let (offset, _) = nearest_offset(&fronted.segment.line, door)?;
                let offset = u32::try_from(offset).ok()?;
                Some(position(
                    fronted,
                    offset.clamp(fronted.span.from, fronted.span.to),
                ))
            })
        } else {
            let at = |fronted: &Fronted<'_>| middle.clamp(fronted.along.0, fronted.along.1);
            let nearest = beside
                .rev()
                .min_by_key(|fronted| middle.abs_diff(at(fronted)));
            nearest.map(|fronted| position(fronted, fronted.segment.offset(at(fronted))))
        };
        nearest.ok_or_else(|| {
            fault(format!(
                "the building `{structure}` is not beside the stretches of street that its lot \
                 fronts"
            ))
        })
    }

    fn buildings(&self, parcel: &Id, buildings: &[Building]) -> Result<Vec<Standing>, Error> {
        let (ring, front) = (&self.plot.ring, self.plot.front());
        buildings::stand(parcel, buildings, ring, front, |structure, building| {
            self.footprint(parcel, structure, building)
        })
    }

    fn point(&self, parcel: &Id, spot: Spot) -> Result<Point, Error> {
        let depth = self.plot.rounded_depth();
        let (start, end) = self.plot.along;
        // A point of the whole lot stays where it is, or at the edge of what is left of the lot if
        // it is past that.
        let (along, back) = if self.whole == (start, end) {
            (spot.along, spot.back)
        } else {
            let at = self.whole.0.saturating_add(spot.along);
            (at.clamp(start, end) - start, spot.back.min(depth))
        };
        self.plot
            .point(along, back)
            .ok_or_else(|| self.off(parcel, spot))
    }
}
