//! Which finish a building takes, what it replaces, and faults in a package's finishes.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::catalogue::{
    Axis, Buildings, Candidate, Catalogue, Drawing, Library, Roof, Rule, Vector,
};
use crate::draws::{Place, word};
use crate::failure::{Failure, require_fit};
use crate::names::{Names, Swap};
use crate::site::Site;
use crate::whole::Whole;

/// A town's percentages of the plans' weights for finishes, 100 for a name that is absent
pub type Factors = Names<Whole<0, 1000>>;

/// A plan's replacements, in the order they apply. Those within one map apply together.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Swaps<'a> {
    pub parts: Vec<&'a Swap>,
    pub surfaces: Vec<&'a Swap>,
}

/// The name that takes the place of another once every map has applied
pub(crate) fn swap<'a>(maps: &[&'a Swap], name: &'a str) -> &'a str {
    maps.iter()
        .fold(name, |name, map| map.get(name).map_or(name, String::as_str))
}

/// The base-2 logarithm of 2³² / (word + 1) in units of 2⁻³²
pub(crate) fn rarity(word: u32) -> u64 {
    let n = u64::from(word) + 1;
    let whole = n.ilog2();
    // A number from 1 up to 2 with 32 binary places. Each squaring gives one bit of its logarithm.
    let mut x = u128::from(n << (32 - whole));
    let mut log = u64::from(whole);
    for _ in 0..32 {
        x = (x * x) >> 32;
        log <<= 1;
        if x >> 33 != 0 {
            x >>= 1;
            log |= 1;
        }
    }
    (32 << 32) - log
}

/// Chooses a plan's finish for a structure, or `None` if the plan has no finishes. Each finish has
/// a draw of its own, so adding, removing or reweighting one, or changing its factor, moves
/// structures only to or from that finish.
pub(crate) fn choose_finish<'a, R>(
    library: &Library,
    site: &Site,
    rule: &'a Rule<R>,
    factors: &Factors,
) -> Result<Option<&'a str>, Failure> {
    let Some(finishes) = &rule.finishes else {
        return Ok(None);
    };
    let mut entries = Vec::new();
    for entry in finishes {
        let name = entry.finish.as_str();
        if library.finishes.get(name).is_none() {
            return Err(Failure::Faulty(format!("Unknown finish \"{name}\"")));
        }
        if !suits(&entry.wall, &site.wall) || !suits(&entry.roof, &site.roof) {
            continue;
        }
        // A site without a band has the weight for an empty name, if there is one.
        let band = site.wealth_band.as_deref().unwrap_or("");
        let weight = entry.weights.get(band).or(entry.weight.as_ref());
        let weight = weight.map_or(1, |w| w.get());
        let factor = factors.get(name).map_or(100, |f| f.get());
        entries.push((name, weight, factor));
    }
    // A town that leaves out every finish of a plan gets the plan's own mix.
    let none = entries.iter().all(|&(.., factor)| factor == 0);
    let kept = entries
        .into_iter()
        .filter(|&(.., factor)| none || factor != 0);
    let best = kept
        .map(|(name, share, factor)| {
            let score = rarity(word(site.seed, &format!("finish.{name}"), Place::default()));
            (name, score, share * if factor == 0 { 100 } else { factor })
        })
        .reduce(|best, next| {
            // The least score / weight, compared without dividing. The products are below 2⁶³.
            let order = (next.1 * best.2).cmp(&(best.1 * next.2));
            let first = || next.0.encode_utf16().cmp(best.0.encode_utf16());
            if order.then_with(first) == Ordering::Less {
                next
            } else {
                best
            }
        });
    require_fit(best.is_some(), "No finish suits the construction")?;
    Ok(best.map(|(name, ..)| name))
}

/// Whether a finish suits a material. One without a list suits every material.
fn suits(list: &Option<Vec<String>>, material: &str) -> bool {
    list.as_ref()
        .is_none_or(|list| list.iter().any(|name| name == material))
}

/// A plan's replacements: those of its finish, then those of the structure's states. The client's
/// `swaps` keeps an empty map, which this leaves out because it replaces nothing.
pub(crate) fn swaps<'a, R>(
    library: &'a Library,
    site: &Site,
    rule: &'a Rule<R>,
    finish: Option<&str>,
) -> Swaps<'a> {
    let finish = finish.and_then(|name| library.finishes.get(name));
    let vacant = site.vacant.then_some(&rule.states.vacant);
    let derelict = site.derelict.then_some(&rule.states.derelict);
    let present = |finish: Option<&'a Swap>, state: Option<&'a Swap>| {
        let maps = [finish, state].into_iter().flatten();
        maps.filter(|map| !map.is_empty()).collect()
    };
    Swaps {
        parts: present(finish.map(|f| &f.parts), vacant),
        surfaces: present(finish.map(|f| &f.surfaces), derelict),
    }
}

/// The names in a town's factors that the package's library lacks. Drawing ignores them, since a
/// town must outlast a change to its tileset.
pub fn unknown_finishes<'a>(library: &Library, factors: &'a Factors) -> Vec<&'a str> {
    let names = factors.keys();
    names
        .filter(|name| library.finishes.get(name).is_none())
        .collect()
}

/// Faults in the building rules' weights by band of wealth: bands that the ruleset doesn't declare,
/// and weights for grades that aren't one for each grade
pub fn check_bands<R>(buildings: &Buildings<R>, bands: &[&str]) -> Vec<String> {
    fn check<T>(weights: &Names<T>, bands: &[&str], path: &str, faults: &mut Vec<String>) {
        for band in weights.keys().filter(|band| !bands.contains(band)) {
            faults.push(format!("Unknown band \"{band}\" at {path}/weights"));
        }
    }
    let mut faults = Vec::new();
    for (kind, rules) in buildings.iter() {
        for (i, rule) in rules.iter().enumerate() {
            let Candidate::Graded(rule) = rule else {
                continue;
            };
            let path = format!("/{kind}/{i}");
            check(&rule.weights, bands, &path, &mut faults);
            let expected = rule.grades.len();
            for (band, weights) in rule.weights.iter() {
                let found = weights.len();
                if found != expected {
                    faults.push(format!(
                        "Expected {expected} weights, found {found}, at {path}/weights/{band}"
                    ));
                }
            }
        }
    }
    for plan in crate::catalogue::plans(buildings) {
        for (i, choice) in plan.plan.finishes.iter().flatten().enumerate() {
            let path = format!("{}/finishes/{i}", plan.path);
            check(&choice.weights, bands, &path, &mut faults);
        }
    }
    faults
}

/// The regions that a package uses of each surface, in the order they come up
type Regions<'a> = BTreeMap<&'a str, Vec<&'a str>>;

/// Faults in a package's finishes, each with its place in the library or the building rules
pub fn check_finishes<R>(catalogue: &Catalogue<R>) -> Vec<String> {
    let mut faults = Vec::new();
    let mut regions = Regions::new();
    for part in catalogue.parts.values() {
        for drawing in [&part.near, &part.middle] {
            if let Drawing::Sprite(sprite) = drawing {
                note(&mut regions, &sprite.surface, &sprite.region);
            }
        }
    }
    check_plans(catalogue, &mut regions, &mut faults);
    check_library(catalogue, &regions, &mut faults);
    faults
}

fn note<'a>(regions: &mut Regions<'a>, surface: &'a str, region: &'a str) {
    let used = regions.entry(surface).or_default();
    if !used.contains(&region) {
        used.push(region);
    }
}

/// Finds faults in the plans' choices of finish, and notes the regions that their roofs use.
fn check_plans<'a, R>(
    catalogue: &'a Catalogue<R>,
    regions: &mut Regions<'a>,
    faults: &mut Vec<String>,
) {
    let materials = &catalogue.materials;
    for plan in crate::catalogue::plans(&catalogue.buildings) {
        let (path, when) = (&plan.path, plan.when);
        let rear: Option<&Roof> = plan.plan.ranges.as_ref().and_then(|r| r.rear_roof.as_ref());
        for roof in [Some(&plan.plan.roof), rear].into_iter().flatten() {
            // An empty name is no band.
            if let Some(band) = roof.band.as_ref().filter(|band| !band.is_empty()) {
                note(regions, &roof.surface, band);
            }
        }
        let Some(finishes) = &plan.plan.finishes else {
            continue;
        };
        for (i, choice) in finishes.iter().enumerate() {
            let name = &choice.finish;
            let place = format!("\"{name}\" at {path}/finishes/{i}");
            if catalogue.library.finishes.get(name).is_none() {
                faults.push(format!("Unknown finish {place}"));
            }
            if finishes[..i].iter().any(|other| other.finish == *name) {
                faults.push(format!("Repeated finish {place}"));
            }
        }
        for wall in accepted(&when.wall, &materials.wall) {
            for roof in accepted(&when.roof, &materials.roof) {
                if !finishes
                    .iter()
                    .any(|f| suits(&f.wall, wall) && suits(&f.roof, roof))
                {
                    faults.push(format!(
                        "No finish for {wall} and {roof} at {path}/finishes: add one, or limit \
                         the rule's `when`"
                    ));
                }
            }
        }
    }
}

/// The materials that a rule accepts, which are all of the package's if it lists none
fn accepted<'a>(listed: &'a Option<Vec<String>>, all: &'a Swap) -> Vec<&'a str> {
    match listed {
        Some(names) => names.iter().map(String::as_str).collect(),
        None => all.keys().collect(),
    }
}

/// Finds faults in what the library's finishes replace.
fn check_library<R>(catalogue: &Catalogue<R>, regions: &Regions, faults: &mut Vec<String>) {
    let shape = |id: &str| -> Option<(Vector, Vec<Axis>, [Vector; 2])> {
        let part = catalogue.parts.get(id)?;
        let mut stretch = part.stretch.clone();
        stretch.sort();
        Some((part.size, stretch, part.clearance))
    };
    let surfaces = &catalogue.materials.surfaces;
    for (name, finish) in catalogue.library.finishes.iter() {
        for (from, to) in finish.parts.iter() {
            let place = format!("at /finishes/{name}/parts/{from}");
            let shapes = [from, to].map(|id| (id, shape(id)));
            for (id, _) in shapes.iter().filter(|(_, shape)| shape.is_none()) {
                faults.push(format!("Unknown part \"{id}\" {place}"));
            }
            if let [(_, Some(a)), (_, Some(b))] = &shapes
                && a != b
            {
                faults.push(format!(
                    "\"{to}\" differs in size, stretch or clearance {place}"
                ));
            }
        }
        for (from, to) in finish.surfaces.iter() {
            let place = format!("at /finishes/{name}/surfaces/{from}");
            for id in [from, to]
                .into_iter()
                .filter(|id| surfaces.get(id).is_none())
            {
                faults.push(format!("Unknown surface \"{id}\" {place}"));
            }
            let Some(target) = surfaces.get(to) else {
                continue;
            };
            let needed = regions.get(from).map_or(&[][..], Vec::as_slice);
            if target.base_colour.is_none() && !needed.is_empty() {
                faults.push(format!(
                    "\"{to}\" has no base colour image for regions {place}"
                ));
            }
            for region in needed.iter().filter(|r| target.regions.get(r).is_none()) {
                faults.push(format!("\"{to}\" has no region \"{region}\" {place}"));
            }
        }
    }
}
