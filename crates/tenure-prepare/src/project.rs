//! Projects the layers of a town's survey into sites, works and ground.

mod buildings;
mod streets;
mod terrain;
#[cfg(test)]
mod tests;
mod walls;

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use tenure_buildings::catalogue::{Part, read};
use tenure_buildings::failure::Failure;
use tenure_buildings::finishes::Factors;
use tenure_buildings::geometry::Point;
use tenure_buildings::names::{Names, Swap};
use tenure_buildings::site::Site;
use tenure_town::town::{Area, Market, Object, Reservation, Terrain, Town, Work};

use crate::align::align;
use crate::effort::Effort;
use crate::faulty;
use crate::frontage::Lines;
use crate::index::MOST_WELLS;
use crate::land::{MOST_NAME, Options, dress_counted};
use crate::layers::{Finish, Fortification, Layers, MOST_BUILDINGS, Survey, metres};
use crate::planting::MOST_AROUND;
use crate::routes::Notice;

/// A survey together with the choices for drawing the town. Distances in the layers are in
/// decimetres unless stated otherwise. Those in the works, blocks, views and terrain are in metres.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fixture {
    pub city: String,
    /// High Medieval France if absent
    pub ruleset: Option<Ruleset>,
    pub layers: Layers,
    /// The seed of each building
    pub seeds: Names<u32>,
    /// The wealth bands of buildings at the start of a run
    #[serde(default)]
    pub bands: Swap,
    pub reservations: Vec<Reservation>,
    #[serde(default)]
    pub views: Names<[f64; 6]>,
    /// A survey of the ground replaces the ground and rivers laid out from the layers.
    pub terrain: Option<Vec<Terrain>>,
    #[serde(default)]
    pub markets: Vec<Market>,
    #[serde(default)]
    pub plain: Vec<String>,
    #[serde(default)]
    pub surfaces: Swap,
    #[serde(default)]
    pub works: Vec<Work>,
    /// Extra sites to draw as blocks without a roof
    #[serde(default)]
    pub blocks: Vec<Block>,
    /// Give the town walls stairs.
    #[serde(default)]
    pub walk_stairs: bool,
    /// Cover lots with earth and leave out paths, fences, planting and market paving.
    #[serde(default)]
    pub undressed: bool,
}

/// A site in metres, with no survey or plan
#[derive(Clone, Debug, Deserialize)]
pub struct Block {
    pub id: String,
    pub kind: String,
    pub ring: Vec<Point>,
    pub height: f64,
}

/// The parts of a ruleset needed to choose building materials and heights
#[derive(Clone, Debug, Deserialize)]
pub struct Ruleset {
    pub id: String,
    pub settlements: Settlements,
}

impl Ruleset {
    /// The rules for High Medieval France
    pub fn france() -> Result<Self, Failure> {
        let settlements = include_str!("../../../rulesets/high-medieval-france/settlements.json");
        Ok(Self {
            id: "high-medieval-france".into(),
            settlements: read(settlements)?,
        })
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Settlements {
    pub works: Vec<Design>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Design {
    pub id: String,
    pub form: Option<Form>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Form {
    pub storeys: Option<Storeys>,
    pub roof: Option<Material>,
    pub wall: Option<Material>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Storeys {
    pub least: Quantity,
    pub most: Quantity,
}

/// A number written on its own or with a note about its source
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(untagged)]
pub enum Quantity {
    Plain(u32),
    Annotated { value: u32 },
}

impl Quantity {
    fn amount(self) -> u32 {
        match self {
            Self::Plain(n) | Self::Annotated { value: n } => n,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Material {
    pub default: String,
}

/// Projects a survey into a town and gives the notices about its layout. Without the parts
/// of the tileset, objects take the space [`footprint`](crate::access::footprint) assumes.
pub fn project(
    fixture: Fixture,
    parts: Option<&Names<Part>>,
) -> Result<(Town, Vec<Notice>), Failure> {
    project_with(fixture, parts, &mut Effort::default())
}

fn project_with(
    mut fixture: Fixture,
    parts: Option<&Names<Part>>,
    effort: &mut Effort,
) -> Result<(Town, Vec<Notice>), Failure> {
    check(&fixture)?;
    let held = align(&mut fixture.layers)?;
    let ruleset = match fixture.ruleset.take() {
        Some(ruleset) => ruleset,
        None => Ruleset::france()?,
    };
    let layers = &fixture.layers;
    let lines = Lines::new(layers, effort)?;
    let mut works = Vec::new();
    let mut sites = buildings::sites(&fixture, &ruleset, &lines, &mut works, effort)?;
    streets::lay(layers, &lines, &mut works, effort)?;
    lines.release(effort);

    let ground = terrain::Ground::new(layers);
    if fixture.views.is_empty() {
        fixture.views = Names::new(vec![("Overview".into(), ground.overview())])
            .map_err(|e| faulty(e.to_string()))?;
    }
    let terrain = ground.lay(
        layers,
        &sites,
        fixture.terrain,
        &fixture.works,
        &mut works,
        effort,
    )?;
    walls::lay(&layers.fortifications, &mut works, effort)?;
    let mut kinds = BTreeSet::new();
    fixture.plain.retain(|kind| kinds.insert(kind.clone()));
    for block in fixture.blocks {
        if kinds.insert(block.kind.clone()) {
            fixture.plain.push(block.kind.clone());
        }
        sites.push(Site {
            id: block.id,
            kind: block.kind,
            ring: block.ring,
            height: block.height,
            wall: "stone".into(),
            ..Site::default()
        });
    }
    if fixture.undressed {
        for lot in &layers.parcels {
            cover(
                &mut works,
                format!("{}-ground", lot.id),
                "earth",
                lot.ring.iter().copied().map(metres).collect(),
                -0.01,
                effort,
            )?;
        }
    }
    effort.add(fixture.works.len() as u64)?;
    works.extend(fixture.works);
    let mut town = Town {
        city: fixture.city,
        ruleset: ruleset.id,
        sites,
        works,
        views: fixture.views,
        markets: fixture.markets,
        plain: fixture.plain,
        surfaces: fixture.surfaces,
        finishes: factors(&layers.finishes)?,
        terrain,
        reservations: fixture.reservations,
        parcels: Vec::new(),
    };
    let notices = if fixture.undressed {
        Vec::new()
    } else {
        let options = Options {
            parts,
            walk_stairs: fixture.walk_stairs,
        };
        dress_counted(&mut town, layers, &held, options, MOST_AROUND, effort)?
    };
    Ok((town, notices))
}

/// Repeated names take their last value but keep their first place.
fn factors(finishes: &[Finish]) -> Result<Factors, Failure> {
    let mut places = BTreeMap::new();
    let mut pairs = Vec::new();
    for finish in finishes {
        let at = *places.entry(&finish.finish).or_insert(pairs.len());
        let pair = (finish.finish.clone(), finish.factor);
        if at == pairs.len() {
            pairs.push(pair);
        } else {
            pairs[at] = pair;
        }
    }
    Names::new(pairs).map_err(|e| faulty(e.to_string()))
}

fn check(fixture: &Fixture) -> Result<(), Failure> {
    let layers = &fixture.layers;
    if layers.structures.len().saturating_add(fixture.blocks.len()) > MOST_BUILDINGS {
        return Err(faulty("Too many buildings"));
    }
    for block in &fixture.blocks {
        crate::check_outline(&block.ring)?;
    }
    let wells = layers
        .water
        .iter()
        .filter(|w| matches!(w.survey, Some(Survey::Well { .. })));
    let supplied = fixture
        .works
        .iter()
        .filter(|w| matches!(w, Work::Object(o) if o.kind == "well"));
    if wells.count().saturating_add(supplied.count()) > MOST_WELLS {
        return Err(faulty("Too many wells"));
    }
    let names = layers
        .parcels
        .iter()
        .map(|p| &p.id)
        .chain(
            layers
                .parcels
                .iter()
                .flat_map(|p| p.frontage.iter().map(|f| &f.along)),
        )
        .chain(layers.structures.iter().flat_map(|s| [&s.id, &s.parcel]))
        .chain(
            layers
                .structures
                .iter()
                .flat_map(|s| s.entrances.iter().map(|e| &e.along)),
        )
        .chain(layers.street_nodes.iter().map(|n| &n.id))
        .chain(
            layers
                .street_segments
                .iter()
                .flat_map(|r| [&r.id, &r.from, &r.to]),
        )
        .chain(layers.water.iter().map(|w| &w.id))
        .chain(layers.fortifications.iter().map(|f| match f {
            Fortification::TownWall { id, .. }
            | Fortification::Tower { id, .. }
            | Fortification::Gate { id, .. } => id,
        }))
        .chain(fixture.blocks.iter().map(|b| &b.id));
    if names.into_iter().any(|name| name.len() > MOST_NAME) {
        return Err(faulty("Name too long"));
    }
    Ok(())
}

/// The horizontal face of a work
fn cover(
    works: &mut Vec<Work>,
    id: String,
    kind: &str,
    ring: Vec<Point>,
    height: f64,
    effort: &mut Effort,
) -> Result<(), Failure> {
    effort.add(1)?;
    effort.hold(16, ring.len() as u64)?;
    works.push(Work::Area(Area {
        id,
        kind: kind.into(),
        ring,
        height,
        banks: false,
    }));
    Ok(())
}

/// A single part of its usual size, out on every market day
fn object(id: String, kind: &str, [x, y]: Point, height: f64, axis: Point) -> Object {
    Object {
        id,
        kind: kind.into(),
        position: [x, y, height],
        axis,
        part: None,
        market: None,
        scale: None,
        length: 0.0,
        width: 0.0,
    }
}
