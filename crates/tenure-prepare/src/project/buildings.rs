//! Buildings beside streets and those that belong to landmarks.

use std::collections::BTreeMap;

use tenure_buildings::failure::Failure;
use tenure_buildings::site::{Establishment, Site};
use tenure_town::town::Work;

use super::{Fixture, Form, Ruleset, cover};
use crate::access::bounds;
use crate::effort::Effort;
use crate::faulty;
use crate::frontage::Lines;
use crate::layers::{Structure, metres};
use crate::tree::Tree;

/// Landmarks and patches of ground have no walls to share with a neighbour.
struct Buildings<'a> {
    buildings: Vec<&'a Structure>,
    on: BTreeMap<&'a str, Vec<usize>>,
    boxes: Tree,
}

impl<'a> Buildings<'a> {
    fn new(buildings: Vec<&'a Structure>) -> Self {
        let mut on: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (i, s) in buildings.iter().enumerate() {
            on.entry(&s.parcel).or_default().push(i);
        }
        let boxes = Tree::new(buildings.iter().map(|s| bounds(&s.footprint, 0.0)));
        Self {
            buildings,
            on,
            boxes,
        }
    }

    /// All buildings on the lot, and others whose boxes so much as touch this one. The order
    /// of the survey decides the order of the shared walls.
    fn neighbours(
        &self,
        s: &Structure,
        effort: &mut Effort,
    ) -> Result<Vec<&'a Structure>, Failure> {
        let here = bounds(&s.footprint, 0.0);
        let mut all = effort.touching(&self.boxes, &here)?;
        if let Some(others) = self.on.get(s.parcel.as_str()) {
            effort.spend(20, others.len() as u64)?;
            all.extend(others);
            all.sort_unstable();
            all.dedup();
        }
        Ok(all.into_iter().map(|i| self.buildings[i]).collect())
    }
}

fn is_ground(kind: &str) -> bool {
    matches!(kind, "cemetery" | "market-place")
}

pub(super) fn sites(
    fixture: &Fixture,
    ruleset: &Ruleset,
    lines: &Lines,
    works: &mut Vec<Work>,
    effort: &mut Effort,
) -> Result<Vec<Site>, Failure> {
    let layers = &fixture.layers;
    let lots: BTreeMap<_, _> = layers.parcels.iter().map(|p| (p.id.as_str(), p)).collect();
    let members = fixture.reservations.iter().flat_map(|r| r.members.values());
    let members: BTreeMap<_, _> = members.map(|m| (m.id.as_str(), m)).collect();
    // The first design for a kind is the one in use.
    let forms = ruleset.settlements.works.iter().rev();
    let forms: BTreeMap<_, _> = forms.map(|w| (w.id.as_str(), &w.form)).collect();
    let mut inside: BTreeMap<&str, Vec<_>> = BTreeMap::new();
    for e in &layers.establishments {
        if let Some(id) = &e.structure {
            inside.entry(id).or_default().push(e);
        }
    }
    let ordinary = layers
        .structures
        .iter()
        .filter(|s| !members.contains_key(s.id.as_str()) && !is_ground(&s.kind));
    let buildings = Buildings::new(ordinary.collect());
    let mut sites = Vec::with_capacity(layers.structures.len() + fixture.blocks.len());
    // A site with empty lists. Count its strings and the contents of the lists separately.
    effort.hold(512, sites.capacity() as u64)?;
    for s in &layers.structures {
        let id = s.id.as_str();
        let kind = s.kind.as_str();
        let ring = s.footprint.iter().copied().map(metres).collect();
        if is_ground(kind) {
            cover(works, s.id.clone(), kind, ring, 0.012, effort)?;
            continue;
        }
        let Some(Some(Form {
            storeys: Some(storeys),
            roof: Some(roof),
            wall: Some(wall),
        })) = forms.get(kind)
        else {
            return Err(faulty(format!("Missing design {id}")));
        };
        let Some(&seed) = fixture.seeds.get(id) else {
            return Err(faulty(format!("Missing design {id}")));
        };
        let member = members.get(id);
        let wall = s.wall.as_ref().unwrap_or(&wall.default);
        let roof = s.roof.as_ref().unwrap_or(&roof.default);
        let band = fixture.bands.get(id);
        let names = [id, kind, wall, roof, band.map_or("", String::as_str)];
        effort.hold(1, names.iter().map(|name| name.len() as u64).sum())?;
        effort.hold(16, s.footprint.len() as u64)?;
        let mut site = Site {
            id: s.id.clone(),
            kind: s.kind.clone(),
            seed,
            wealth_band: band.cloned(),
            ring,
            height: s.height / 100.0,
            floor: member.map(|m| m.floor).or(s.floor).unwrap_or(0.0),
            wall: wall.clone(),
            roof: roof.clone(),
            ..Site::default()
        };
        if let Some(m) = member {
            site.storeys = Some(m.storeys);
            sites.push(site);
            continue;
        }
        let lot = lots
            .get(s.parcel.as_str())
            .ok_or_else(|| faulty(format!("Unknown feature {}", s.parcel)))?;
        if kind == "market-hall" && !fixture.undressed {
            cover(
                works,
                format!("{id}-paving"),
                "market-place",
                lot.ring.iter().copied().map(metres).collect(),
                0.012,
                effort,
            )?;
        }
        site.permitted = Some([storeys.least.amount(), storeys.most.amount()]);
        if let Some(entries) = inside.get(id) {
            effort.spend(100, entries.len() as u64)?;
            effort.hold(80, entries.len() as u64)?;
            site.establishments.reserve_exact(entries.len());
            for e in entries {
                effort.hold(1, e.id.len() as u64 + e.kind.len() as u64)?;
                site.establishments.push(Establishment {
                    id: e.id.clone(),
                    kind: e.kind.clone(),
                    frontage: e.frontage,
                });
            }
        }
        let neighbours = buildings.neighbours(s, effort)?;
        lines.project_lot(&mut site, s, lot, &neighbours, effort)?;
        for span in &mut site.projections {
            span.above += site.floor;
            if let Some(ground) = &mut span.ground {
                *ground += site.floor;
            }
        }
        sites.push(site);
    }
    Ok(sites)
}
