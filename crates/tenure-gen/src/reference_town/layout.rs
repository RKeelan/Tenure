//! Lays a [`Town`] out as the features of a city document, following the rules of
//! `docs/specs/reference-towns.md`.

mod buildings;
mod crossings;
mod grid;
mod junctions;
mod land;
mod plots;
mod quarters;
mod region;
mod walls;
mod water;
mod ways;

use std::collections::BTreeSet;

use tenure_core::document::{DocumentWriter, Feature, Id, Layer, SaveError};
use tenure_core::geom::{Point, twice_area};
use tenure_core::layers::actors::{Actor, Household, Person};
use tenure_core::layers::cadastre::{Parcel, ParcelRecord, PointWork};
use tenure_core::layers::districts::{District, DistrictRecord};
use tenure_core::layers::dwellings::{self, DwellingRecord};
use tenure_core::layers::establishments::{self, EstablishmentRecord};
use tenure_core::layers::gazetteer::{Name, NameRecord};
use tenure_core::layers::holdings::{Holding, HoldingRecord};
use tenure_core::layers::position::{Position, Span};
use tenure_core::layers::structures::{Structure, StructureRecord};

use super::{
    Authored, Building, Centreline, CentrelinePart, CutReport, Dwelling, Error, Establishment,
    FloorArea, Holder, Lot, Mark, Operator, QuarterReport, Shortened, Spot, StreetWork, Tenancy,
    Town,
};
use crate::line::{LONGEST_CURVE, LineError, Step, trace};
use buildings::Standing;
use grid::Expanded;
use walls::PlacedWall;

pub(super) use grid::expand;

/// The error of a description that cannot be laid out.
fn fault(message: impl Into<String>) -> Error {
    Error::Description(message.into())
}

/// The identifier `text`, which must not have the generated form.
fn id(text: &str) -> Result<Id, Error> {
    let id =
        Id::new(text).map_err(|error| fault(format!("`{text}` is not an identifier: {error}")))?;
    if id.generated_parts().is_some() {
        return Err(fault(format!(
            "`{text}` has the form of a generated identifier, which an authored feature should not have"
        )));
    }
    Ok(id)
}

/// The error of a street `id` that the town does not have.
fn no_street(id: &str) -> Error {
    fault(format!("the town has no street `{id}`"))
}

/// A ruleset key. It may have any form an identifier may.
fn key(text: &str) -> Result<Id, Error> {
    Id::new(text).map_err(|error| fault(format!("`{text}` is not a ruleset key: {error}")))
}

/// The ruleset keys of the works `works` on the feature `of`, each given once.
fn work_keys<'w>(of: &str, works: impl Iterator<Item = &'w str>) -> Result<Vec<Id>, Error> {
    let mut keys = Vec::new();
    for work in works {
        let work = key(work)?;
        if keys.contains(&work) {
            return Err(fault(format!("`{of}` has the work `{work}` twice")));
        }
        keys.push(work);
    }
    Ok(keys)
}

/// The point at `x` and `y`, which lies within the coordinate limit, for the feature `of`.
fn point(of: &str, x: i64, y: i64) -> Result<Point, Error> {
    match (i32::try_from(x), i32::try_from(y)) {
        (Ok(x), Ok(y)) if Point::new(x, y).is_within_limit() => Ok(Point::new(x, y)),
        _ => Err(fault(format!("`{of}` lies beyond the coordinate limit"))),
    }
}

/// Why a line cannot be drawn, as a message about what it is the line of. Its points are counted from
/// 1.
fn undrawable(error: LineError) -> String {
    match error {
        LineError::NoLength(i) => format!("passes the point {} twice running", i + 1),
        LineError::LongCurve(i) => format!(
            "curves over more than {LONGEST_CURVE} dm after its point {}",
            i + 1
        ),
        LineError::TurnsBack(i) => format!(
            "turns by more than a right angle where its curve after the point {} meets a straight \
             stretch",
            i + 1
        ),
        LineError::BeyondLimit(_) => "lies beyond the coordinate limit".into(),
    }
}

/// The points of each part of the line `centreline` of the feature `of`, both ends included.
fn drawn(of: &str, centreline: &Centreline) -> Result<Vec<Vec<Point>>, Error> {
    if centreline.parts.is_empty() {
        return Err(fault(format!("{of} has a line with no parts")));
    }
    // The points it passes, and for each step between them, how it runs and the place of its part.
    let (mut points, mut steps) = (vec![centreline.start], Vec::new());
    for (n, part) in centreline.parts.iter().enumerate() {
        let (through, step) = match part {
            CentrelinePart::Straight(to) => (std::slice::from_ref(to), Step::Straight),
            CentrelinePart::Curve(through) => (through.as_slice(), Step::Curved),
        };
        if through.is_empty() {
            return Err(fault(format!("{of} has a curve through no points")));
        }
        points.extend(through);
        steps.resize(points.len() - 1, (step, n));
    }
    let kinds: Vec<Step> = steps.iter().map(|&(step, _)| step).collect();
    let lines =
        trace(&points, &kinds).map_err(|error| fault(format!("{of} {}", undrawable(error))))?;
    let mut parts: Vec<Vec<Point>> = vec![Vec::new(); centreline.parts.len()];
    for (line, (_, n)) in lines.into_iter().zip(steps) {
        parts[n].extend(line);
        parts[n].dedup();
    }
    Ok(parts)
}

/// An external reference, which must not be empty.
fn external(text: Option<&String>) -> Result<Option<String>, Error> {
    match text {
        Some(text) if text.is_empty() => Err(fault("an external reference is empty")),
        other => Ok(other.cloned()),
    }
}

/// The town being laid out, and the writer its features are added to as they are made.
pub(super) struct Builder<'a> {
    town: &'a Town,
    /// The town with its grid written out, which `town` is part of.
    expanded: &'a Expanded,
    pub(super) writer: DocumentWriter,
    /// The identifiers of all the features, those of the lots left out included.
    ids: BTreeSet<Id>,
    /// The lots of strips that were made narrower or left out.
    pub(super) shortened: Vec<Shortened>,
    /// What was done where a block could not be cut into lots as the rules would have it.
    pub(super) cut_reports: Vec<CutReport>,
    /// The buildings that their lots have no room for.
    pub(super) buildings_left_out: Vec<String>,
    /// The features of the lots and buildings left out, by identifier, each with what names its lot or
    /// building in a message.
    pub(super) left_out: Vec<(Id, String)>,
    /// What names the lot or building being left out, if one is. Its features are not written.
    leaving_out: Option<String>,
    /// What each block of a quarter was given.
    pub(super) quarter_reports: Vec<QuarterReport>,
}

impl Builder<'_> {
    /// Adds a feature of layer `L`, or notes its identifier if its lot or building is being left out.
    fn add<L: Layer>(
        &mut self,
        id: Id,
        mark: Mark,
        external: Option<String>,
        record: L::Record,
    ) -> Result<(), Error> {
        if !self.ids.insert(id.clone()) {
            return Err(Error::Save(SaveError::Duplicate(id)));
        }
        if let Some(place) = &self.leaving_out {
            self.left_out.push((id, place.clone()));
            return Ok(());
        }
        let feature = Feature {
            id,
            status: mark.status(),
            external,
            record,
        };
        self.writer.add::<L>(&feature).map_err(Error::Save)
    }

    /// Adds an entry of the gazetteer, `entry`, giving the name `name` to `of`.
    fn name(&mut self, entry: Id, mark: Mark, name: &str, of: Vec<Id>) -> Result<(), Error> {
        if name.is_empty() {
            return Err(fault(format!("the name of `{}` is empty", of[0])));
        }
        let record = NameRecord {
            name: name.to_owned(),
            of,
        };
        self.add::<Name>(entry, mark, None, record)
    }

    /// Adds the name of the feature `of`, if it has one, as the entry `<of>-name`.
    fn name_of(&mut self, of: &Id, mark: Mark, name: Option<&String>) -> Result<(), Error> {
        match name {
            Some(name) => {
                let entry = id(&format!("{of}-name"))?;
                self.name(entry, mark, name, vec![of.clone()])
            }
            None => Ok(()),
        }
    }
}

/// Lays the town `expanded` out, giving a builder whose writer holds every feature, with the lots of its
/// strips that were made narrower or left out.
pub(super) fn lay_out(expanded: &Expanded) -> Result<Builder<'_>, Error> {
    let town = &expanded.town;
    let mut builder = Builder {
        town,
        expanded,
        writer: DocumentWriter::new(),
        ids: BTreeSet::new(),
        shortened: Vec::new(),
        cut_reports: Vec::new(),
        buildings_left_out: Vec::new(),
        quarter_reports: Vec::new(),
        left_out: Vec::new(),
        leaving_out: None,
    };
    let mut wall = town
        .wall
        .as_ref()
        .map(|wall| walls::place(expanded, wall))
        .transpose()?;
    district(&mut builder, wall.as_ref())?;
    let water = water::lines(town)?;
    let network = junctions::network(town, wall.as_mut(), &water)?;
    if let Some(wall) = &wall {
        walls::add(&mut builder, wall, &network.routes)?;
    }
    ways::add(&mut builder, wall.as_ref(), &network, &water)?;
    water::add(&mut builder, &network.routes, &water)?;
    authored(&mut builder)?;
    region::add(&mut builder, &network.routes)?;
    Ok(builder)
}

/// Adds the town's district, if it has one: the land of the grid, or, in a town without a grid, the
/// land within the centreline of the wall `wall`.
fn district(builder: &mut Builder<'_>, wall: Option<&PlacedWall<'_>>) -> Result<(), Error> {
    let Some(district) = &builder.town.district else {
        return Ok(());
    };
    let ring = if let Some(outline) = &builder.expanded.outline {
        outline.clone()
    } else if let Some(wall) = wall.filter(|wall| wall.is_closed()) {
        let mut ring = wall.line();
        ring.pop();
        if twice_area(&ring) < 0 {
            ring.reverse();
        }
        ring
    } else {
        return Err(fault("the town has a district, but no grid or closed wall"));
    };
    let record = DistrictRecord { within: None, ring };
    let mark = builder.town.mark;
    builder.add::<District>(id(district)?, mark, None, record)
}

/// Checks that the works `works` of the street `street` are on parts it has, of which there are
/// `count`.
fn check_works(street: &str, works: &[StreetWork], count: usize) -> Result<(), Error> {
    for work in works {
        if let Some(segment) = work.segment
            && !(1..=count).contains(&segment)
        {
            return Err(fault(format!(
                "the street `{street}` has the work `{}` on its part {segment}, but its parts \
                 are 1 to {count}",
                work.kind
            )));
        }
    }
    Ok(())
}

/// The keys of those of `works` that stand on the segment `segment` of their street, whose number
/// is `number`, and of the bridge of the kind `bridge`, if the segment is one.
fn segment_works(
    segment: &str,
    works: &[StreetWork],
    number: usize,
    bridge: Option<&str>,
) -> Result<Vec<Id>, Error> {
    let on = works
        .iter()
        .filter(|work| work.segment.is_none() || work.segment == Some(number));
    work_keys(segment, on.map(|work| work.kind.as_str()).chain(bridge))
}

/// The widths of the lots `lots` of `of`, a block or strip, along a row `length` decimetres long:
/// each lot's own width, and an equal share of what is left to each lot without one, the first
/// lots taking a decimetre more.
fn widths(of: &str, lots: &[Lot], length: i32) -> Result<Vec<i32>, Error> {
    if lots.is_empty() {
        return Err(fault(format!("{of} has a row with no lots")));
    }
    let mut given: i64 = 0;
    for lot in lots {
        match lot.width {
            Some(0) => {
                return Err(fault(format!("{of} has a lot of no width")));
            }
            Some(width) => given += i64::from(width),
            None => {}
        }
    }
    let shared = lots.iter().filter(|lot| lot.width.is_none()).count();
    let rest = i64::from(length) - given;
    let fits = if shared == 0 {
        rest == 0
    } else {
        rest >= i64::try_from(shared).unwrap_or(i64::MAX)
    };
    if !fits {
        return Err(fault(format!(
            "the lots of a row of {of} do not fill its {length} dm"
        )));
    }
    let shared = i64::try_from(shared).unwrap_or(1).max(1);
    let (each, extra) = (rest / shared, rest % shared);
    let mut nth = 0;
    Ok(lots
        .iter()
        .map(|lot| match lot.width {
            Some(width) => i32::try_from(width).unwrap_or(i32::MAX),
            None => {
                let width = each + i64::from(nth < extra);
                nth += 1;
                i32::try_from(width).unwrap_or(i32::MAX)
            }
        })
        .collect())
}

/// The identifier of the parcel of `lot`, the `n`th lot of the block or strip `of`.
fn parcel_id(lot: &Lot, of: &str, n: usize) -> Result<Id, Error> {
    match &lot.id {
        Some(text) => id(text),
        None => id(&format!("{of}-{n}")),
    }
}

/// The land of a lot, laid out: what the features on it need to know of its shape.
trait Ground {
    /// The city block it is in.
    fn block(&self) -> &Id;

    /// Its ring.
    fn ring(&self) -> Vec<Point>;

    /// Its frontage on the street.
    fn frontage(&self) -> Vec<Span<Id>>;

    /// The entrance of a structure with the footprint `footprint`, opposite the point `door`, or at
    /// the middle of the lot's frontage if that is not given.
    fn entrance(
        &self,
        structure: &Id,
        footprint: &[Point],
        door: Option<Point>,
    ) -> Result<Position<Id>, Error>;

    /// The buildings `buildings` of the lot, whose parcel is `parcel`, placed, in order. They stand on
    /// the lot and do not overlap, and there is a way from the street to each. Those that the lot has
    /// no room for are refused, or left out if the lot is of a block cut from a mix or a list.
    fn buildings(&self, parcel: &Id, buildings: &[Building]) -> Result<Vec<Standing>, Error>;

    /// The point of the lot `parcel` at `spot`, which must lie on the lot.
    fn point(&self, parcel: &Id, spot: Spot) -> Result<Point, Error>;
}

/// The error of a building that is deeper than its lot, or has no depth.
fn wrong_depth(structure: &Id, depth: impl std::fmt::Display) -> Error {
    fault(format!(
        "the building `{structure}` is not from 1 to {depth} dm deep, the depth of its lot"
    ))
}

/// The error of a point that is not on its lot, which is `width` wide and `depth` deep.
fn off_lot(
    parcel: &Id,
    spot: Spot,
    width: impl std::fmt::Display,
    depth: impl std::fmt::Display,
) -> Error {
    fault(format!(
        "a point {} dm along and {} dm back is off the lot `{parcel}`, which is {width} dm wide \
         and {depth} dm deep",
        spot.along, spot.back
    ))
}

/// Adds a lot's parcel and its holding, water, buildings, dwellings and establishments.
fn lot_features(
    builder: &mut Builder<'_>,
    place: &dyn Ground,
    parcel: &Id,
    lot: &Lot,
    mark: Mark,
) -> Result<(), Error> {
    let points = lot
        .points
        .iter()
        .map(|work| {
            Ok(PointWork {
                kind: key(&work.kind)?,
                at: place.point(parcel, work.at)?,
            })
        })
        .collect::<Result<_, Error>>()?;
    let record = ParcelRecord {
        city_block: place.block().clone(),
        frontage: place.frontage(),
        ring: place.ring(),
        points,
    };
    builder.add::<Parcel>(
        parcel.clone(),
        mark,
        external(lot.external.as_ref())?,
        record,
    )?;
    builder.name_of(parcel, mark, lot.name.as_ref())?;
    for (n, water) in lot.water.iter().enumerate() {
        let feature = format!("{parcel}-water-{}", n + 1);
        let shape = water::Shape::Point(place.point(parcel, water.site)?);
        water::feature(builder, &feature, water, shape, mark)?;
    }
    let held = match &lot.holding {
        Some(tenancy) => {
            let holding = id(&format!("{parcel}-holding"))?;
            holding_feature(
                builder,
                &holding,
                tenancy,
                mark,
                Object::Parcel(parcel),
                None,
            )?;
            Some(holding)
        }
        None => None,
    };
    let mut establishments = 0;
    for establishment in &lot.establishments {
        establishments += 1;
        let site = Site::Parcel(parcel.clone());
        establishment_feature(builder, parcel, establishments, establishment, site, mark)?;
    }
    if let Some(kind) = &lot.ground {
        let structure = id(&format!("{parcel}-ground"))?;
        let footprint = place.ring();
        let record = StructureRecord {
            parcel: parcel.clone(),
            kind: key(kind)?,
            roof: None,
            wall: None,
            height: 0,
            entrances: vec![place.entrance(&structure, &footprint, None)?],
            footprint,
        };
        builder.add::<Structure>(structure, mark, None, record)?;
    }
    let standing = place.buildings(parcel, &lot.buildings)?;
    for (building, standing) in lot.buildings.iter().zip(&standing) {
        let structure = &standing.structure;
        if standing.left_out {
            builder.buildings_left_out.push(structure.to_string());
            builder.leaving_out = Some(format!("the building `{structure}`"));
        }
        let held = held.as_ref();
        building_features(builder, place, parcel, standing, building, mark, held)?;
        for establishment in &building.establishments {
            establishments += 1;
            let site = Site::Structure(structure.clone());
            let mark = building.mark.unwrap_or(mark);
            establishment_feature(builder, parcel, establishments, establishment, site, mark)?;
        }
        if standing.left_out {
            builder.leaving_out = None;
        }
    }
    Ok(())
}

/// What a holding holds.
enum Object<'a> {
    Parcel(&'a Id),
    Dwelling(&'a Id),
}

/// Adds the holding `holding` of `object` on `tenancy`, held of the superior `tenancy` names, or
/// else of `held_of` if given.
fn holding_feature(
    builder: &mut Builder<'_>,
    holding: &Id,
    tenancy: &Tenancy,
    mark: Mark,
    object: Object<'_>,
    held_of: Option<&Id>,
) -> Result<(), Error> {
    let (holder, owner_kind, class) = match &tenancy.holder {
        Holder::Party(party) => (Some(id(party)?), None, None),
        Holder::Open { owner_kind, class } => (
            None,
            Some(key(owner_kind)?),
            class.as_deref().map(key).transpose()?,
        ),
    };
    let (parcel, dwelling) = match object {
        Object::Parcel(parcel) => (Some(parcel.clone()), None),
        Object::Dwelling(dwelling) => (None, Some(dwelling.clone())),
    };
    let held_of = match &tenancy.held_of {
        Some(superior) => Some(id(superior)?),
        None => held_of.cloned(),
    };
    let record = HoldingRecord {
        parcel,
        dwelling,
        rural_unit: None,
        land: None,
        area: None,
        number: None,
        tenure: key(&tenancy.tenure)?,
        held_of,
        holder,
        owner_kind,
        class,
    };
    builder.add::<Holding>(holding.clone(), tenancy.mark.unwrap_or(mark), None, record)
}

/// Where an establishment is.
enum Site {
    Structure(Id),
    Parcel(Id),
}

/// Adds the `n`th establishment of the lot `parcel`, at `site`.
fn establishment_feature(
    builder: &mut Builder<'_>,
    parcel: &Id,
    n: usize,
    establishment: &Establishment,
    site: Site,
    mark: Mark,
) -> Result<(), Error> {
    let (structure, parcel_site) = match site {
        Site::Structure(structure) => (Some(structure), None),
        Site::Parcel(parcel) => (None, Some(parcel)),
    };
    let (operator, tenure, owner_kind) = match &establishment.operator {
        Operator::Party(party) => (Some(id(party)?), None, None),
        Operator::Open { tenure, owner_kind } => (None, Some(key(tenure)?), Some(key(owner_kind)?)),
    };
    let record = EstablishmentRecord {
        kind: key(&establishment.kind)?,
        structure,
        parcel: parcel_site,
        operator,
        tenure,
        owner_kind,
    };
    let feature = id(&format!("{parcel}-establishment-{n}"))?;
    let mark = establishment.mark.unwrap_or(mark);
    builder.add::<establishments::Establishment>(feature, mark, None, record)
}

/// Adds a building of a lot, its name, its dwellings and their holdings, each held of the lot's
/// holding `held_of` if it has one.
fn building_features(
    builder: &mut Builder<'_>,
    place: &dyn Ground,
    parcel: &Id,
    standing: &Standing,
    building: &Building,
    lot_mark: Mark,
    held_of: Option<&Id>,
) -> Result<(), Error> {
    let (structure, footprint) = (&standing.structure, &standing.footprint);
    if building.height == 0 {
        return Err(fault(format!("the building `{structure}` has no height")));
    }
    let mark = building.mark.unwrap_or(lot_mark);
    // The footprint in square metres, rounded down.
    let storey = u32::try_from(twice_area(footprint) / 200).unwrap_or(u32::MAX);
    // A building that is left out is nowhere to have an entrance.
    let entrances = if standing.left_out {
        Vec::new()
    } else {
        vec![place.entrance(structure, footprint, standing.door)?]
    };
    let record = StructureRecord {
        parcel: parcel.clone(),
        kind: key(&building.kind)?,
        roof: None,
        wall: None,
        height: building.height,
        entrances,
        footprint: footprint.clone(),
    };
    builder.add::<Structure>(
        structure.clone(),
        mark,
        external(building.external.as_ref())?,
        record,
    )?;
    builder.name_of(structure, mark, building.name.as_ref())?;
    for (n, dwelling) in building.dwellings.iter().enumerate() {
        let floor_area = match dwelling.floor_area {
            FloorArea::Storey => storey,
            FloorArea::SquareMetres(area) => area,
        };
        dwelling_features(
            builder,
            structure,
            n + 1,
            dwelling,
            floor_area,
            mark,
            held_of,
        )?;
    }
    Ok(())
}

/// Adds the `n`th dwelling of `structure` and its holding, held of `held_of` if given and if its
/// tenancy names no other superior.
fn dwelling_features(
    builder: &mut Builder<'_>,
    structure: &Id,
    n: usize,
    dwelling: &Dwelling,
    floor_area: u32,
    building_mark: Mark,
    held_of: Option<&Id>,
) -> Result<(), Error> {
    let feature = id(&format!("{structure}-dwelling-{n}"))?;
    let mark = dwelling.mark.unwrap_or(building_mark);
    let record = DwellingRecord {
        structure: structure.clone(),
        share: key(&dwelling.share)?,
        floor_area,
    };
    builder.add::<dwellings::Dwelling>(feature.clone(), mark, None, record)?;
    match &dwelling.holding {
        Some(tenancy) => {
            let holding = id(&format!("{feature}-holding"))?;
            let object = Object::Dwelling(&feature);
            holding_feature(builder, &holding, tenancy, mark, object, held_of)
        }
        None => Ok(()),
    }
}

/// Adds the authored districts, actors, households and persons, and their names.
fn authored(builder: &mut Builder<'_>) -> Result<(), Error> {
    let town = builder.town;
    authored_layer::<District>(builder, &town.districts)?;
    authored_layer::<Actor>(builder, &town.actors)?;
    authored_layer::<Household>(builder, &town.households)?;
    authored_layer::<Person>(builder, &town.persons)
}

/// Adds the features `features` of layer `L`, and their names.
fn authored_layer<L: Layer>(
    builder: &mut Builder<'_>,
    features: &[Authored<L::Record>],
) -> Result<(), Error>
where
    L::Record: Clone,
{
    for authored in features {
        let feature = id(&authored.id)?;
        let mark = authored.mark.unwrap_or(builder.town.mark);
        let external = external(authored.external.as_ref())?;
        builder.add::<L>(feature.clone(), mark, external, authored.record.clone())?;
        builder.name_of(&feature, mark, authored.name.as_ref())?;
    }
    Ok(())
}
