//! The city as a whole measured against the ruleset's shares: building types among its buildings,
//! materials and dwelling shares within a type, classes among the households of its
//! dwellings, and tenures among its parcels and dwellings. It is a check of the city.
//!
//! The city is measured against each kind of settlement, and reported as the kind it breaches the
//! fewest shares of, since the document does not say which it is.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use super::priors::{Fit, Site};
use super::{
    BUILDING_SHARE_UNUSUAL, CLASS_SHARE_UNUSUAL, DWELLING_SHARE_UNUSUAL, MATERIAL_SHARE_UNUSUAL,
    TENURE_SHARE_UNUSUAL,
};
use crate::document::Id;
use crate::finding::{Finding, Severity};
use crate::layers::cadastre::Parcel;
use crate::layers::dwellings::Dwelling;
use crate::layers::holdings::{Holder, Holding, HoldingObject, HoldingRow, Party};
use crate::layers::structures::Structure;
use crate::ruleset::Ruleset;
use crate::ruleset::generation::{KindRange, Location, Prior, Range};
use crate::ruleset::holdings::ObjectKind;
use crate::table::Handle;
use crate::validate::topology::count;
use crate::validate::{Context, occupier_rank};

/// The fewest features of which a share is measured.
const LEAST_FEATURES: usize = 50;

/// A building of the city.
struct Building {
    kind: Id,
    /// The material of its roof, its type's default if the document gives none.
    roof: Id,
    /// The material of its walls, as for its roof.
    wall: Id,
    /// Where it stands.
    site: Site,
    /// The dwelling share of each of its dwellings.
    dwellings: Vec<Id>,
}

/// What the document holds of the features that shares are measured of.
struct Drawn {
    buildings: Vec<Building>,
    /// The class of the household that lives in each dwelling, `None` where the document does not
    /// give it.
    classes: Vec<Option<Id>>,
    /// For each parcel held, the tenures it is held under.
    parcels: Vec<BTreeSet<Id>>,
    /// For each dwelling held, the tenures it is held under.
    dwellings: Vec<BTreeSet<Id>>,
}

/// A share of the city's features, measured against a range.
struct Share<'r> {
    code: &'static str,
    /// What the share is of, as "buildings".
    population: String,
    /// What the features counted are, as "of the type `house`".
    counted: String,
    count: usize,
    /// The features among which they are counted, those that `unknown` counts included.
    of: usize,
    /// Of a share by a property the document may leave out, the features it leaves it out of. Any
    /// of them may be of the kind counted.
    unknown: Option<usize>,
    range: &'r Range,
}

impl Share<'_> {
    /// The features whose kind is known.
    fn known(&self) -> usize {
        self.of - self.unknown.unwrap_or(0)
    }

    /// Whether the count lies outside the range, whose bounds are widened by [`chance`] and
    /// rounded outward to whole features, whatever the unknown features are.
    fn is_unusual(&self) -> bool {
        let of = self.of as u64;
        let count = self.count as u64;
        let least = u64::from(self.range.least.get());
        let most = u64::from(self.range.most.get());
        let unknown = self.unknown.unwrap_or(0) as u64;
        count + unknown + chance(of, least) < least * of / 1000
            || (most * of).div_ceil(1000) + chance(of, most) < count
    }

    /// The finding for an unusual share in a settlement of the kind `kind`.
    fn finding(&self, kind: &Id) -> Finding {
        let (least, most) = (self.range.least.get(), self.range.most.get());
        let share = (1000 * self.count + self.of / 2) / self.of;
        let mut message = format!(
            "Of the city's {} {}, {} are {}: {share} in a thousand, where {least} to {most} is \
             usual in a `{kind}`, the kind of settlement whose shares the city comes nearest to. \
             Change some of them.",
            self.of, self.population, self.count, self.counted
        );
        if let Some(unknown) = self.unknown.filter(|&unknown| unknown > 0) {
            message.push_str(&format!(
                " Whichever classes live in the {unknown} for which the document gives none, the \
                 share is unusual."
            ));
        }
        let finding = Finding::new(Severity::Warning, self.code, Vec::new(), message)
            .with("share", count(share))
            .with("least", least)
            .with("most", most)
            .with("count", count(self.count))
            .with("of", count(self.of));
        match self.unknown {
            Some(unknown) => finding.with("unknown", count(unknown)),
            None => finding,
        }
    }
}

/// Two standard deviations of a count among `of` features drawn at a share of `share`
/// thousandths, rounded up. A city drawn at the ruleset's own share differs from it by chance,
/// and seldom by more than this.
fn chance(of: u64, share: u64) -> u64 {
    // The allowance is the least a for which 1000a is at least the root of 4 · of · share ·
    // (1000 − share).
    let square = 4 * of * share * 1000_u64.saturating_sub(share);
    let root = square.isqrt();
    (root + u64::from(root * root < square)).div_ceil(1000)
}

/// Reports the shares of the city that are unusual. A city with nothing to count does not read
/// the ruleset.
pub(super) fn check(context: &mut Context<'_>) -> Vec<Finding> {
    let layers = context.layers();
    if layers.physical.structures.is_empty() && layers.holdings.is_empty() {
        return Vec::new();
    }
    let Some(ruleset) = context.ruleset() else {
        return Vec::new();
    };
    if ruleset.mechanisms.generation.priors.is_empty() {
        return Vec::new();
    }
    let drawn = Drawn::read(context, ruleset);
    let mut best: Option<(&Id, Vec<Share<'_>>)> = None;
    for kind in &ruleset.mechanisms.settlements.settlement_kinds {
        let shares: Vec<Share<'_>> = ruleset
            .mechanisms
            .generation
            .priors
            .iter()
            .filter(|prior| prior.settlement_kind == kind.id)
            .flat_map(|prior| drawn.shares(prior))
            .filter(|share| share.known() >= LEAST_FEATURES)
            .collect();
        // A kind that gives no share the city can be measured against says nothing of it.
        if shares.is_empty() {
            continue;
        }
        let unusual: Vec<Share<'_>> = shares.into_iter().filter(Share::is_unusual).collect();
        if best
            .as_ref()
            .is_none_or(|(_, fewest)| unusual.len() < fewest.len())
        {
            best = Some((&kind.id, unusual));
        }
    }
    best.map_or_else(Vec::new, |(kind, unusual)| {
        unusual.iter().map(|share| share.finding(kind)).collect()
    })
}

impl Drawn {
    /// Reads the city's structures, dwellings and holdings.
    fn read(context: &mut Context<'_>, ruleset: &Ruleset) -> Self {
        let layers = context.layers();
        let physical = &layers.physical;
        let mut divided: BTreeMap<Handle<Structure>, Vec<Id>> = BTreeMap::new();
        for (_, handle) in layers.dwellings.index().iter() {
            if let Some((_, row)) = context.get(&layers.dwellings, handle) {
                divided.entry(row.structure).or_default().push(row.share);
            }
        }
        let mut buildings = Vec::new();
        for (_, handle) in physical.structures.index().iter() {
            let Some((_, row)) = context.get(&physical.structures, handle) else {
                continue;
            };
            let Some(building) = ruleset
                .mechanisms
                .settlements
                .works
                .get(row.kind.as_str())
                .and_then(|work| work.building())
            else {
                continue;
            };
            let site = match context.get(&physical.cadastre.parcels, row.parcel) {
                Some((_, parcel)) => Site::of_parcel(context, &parcel),
                None => Site::unknown(),
            };
            buildings.push(Building {
                kind: row.kind,
                roof: row.roof.unwrap_or_else(|| building.roof.default.clone()),
                wall: row.wall.unwrap_or_else(|| building.wall.default.clone()),
                site,
                dwellings: divided.remove(&handle).unwrap_or_default(),
            });
        }
        let mut parcels: BTreeMap<_, Held> = BTreeMap::new();
        let mut dwellings: BTreeMap<_, Held> = BTreeMap::new();
        for (_, handle) in layers.holdings.index().iter() {
            let Some((_, row)) = context.get(&layers.holdings, handle) else {
                continue;
            };
            let held = match row.object {
                HoldingObject::Parcel(h) => parcels.entry(h).or_default(),
                HoldingObject::Dwelling(h) => dwellings.entry(h).or_default(),
                HoldingObject::RuralUnit(..) => continue,
            };
            held.push((handle, row));
        }
        Self {
            buildings,
            classes: classes(context, ruleset, &dwellings, &parcels),
            parcels: parcels.into_values().map(tenures).collect(),
            dwellings: dwellings.into_values().map(tenures).collect(),
        }
    }

    /// Every share of a row of priors, measured where the row is known to apply.
    fn shares<'r>(&self, prior: &'r Prior) -> Vec<Share<'r>> {
        let mut shares = Vec::new();
        let location = prior.location.as_ref();
        if let Some(plan) = &prior.plan {
            let here: Vec<&Building> = self
                .buildings
                .iter()
                .filter(|building| building.site.fit(location) == Fit::Here)
                .collect();
            let at = place(location);
            for row in &plan.buildings {
                let of_type: Vec<&&Building> = here.iter().filter(|b| b.kind == row.id).collect();
                shares.push(Share {
                    code: BUILDING_SHARE_UNUSUAL,
                    population: format!("buildings{at}"),
                    counted: format!("of the type `{}`", row.id),
                    count: of_type.len(),
                    of: here.len(),
                    unknown: None,
                    range: &row.share,
                });
                let of = format!("buildings of the type `{}`{at}", row.id);
                let roofs: Vec<&Id> = of_type.iter().map(|b| &b.roof).collect();
                let walls: Vec<&Id> = of_type.iter().map(|b| &b.wall).collect();
                let dwellings: Vec<&Id> = of_type.iter().flat_map(|b| &b.dwellings).collect();
                for (code, ranges, population, counted, given) in [
                    (
                        MATERIAL_SHARE_UNUSUAL,
                        &row.roofs,
                        of.clone(),
                        "roofed with",
                        roofs,
                    ),
                    (
                        MATERIAL_SHARE_UNUSUAL,
                        &row.walls,
                        of.clone(),
                        "walled with",
                        walls,
                    ),
                    (
                        DWELLING_SHARE_UNUSUAL,
                        &row.dwellings,
                        format!("dwellings in {of}"),
                        "of the share",
                        dwellings,
                    ),
                ] {
                    for range in ranges {
                        shares.push(among(code, &population, counted, range, &given));
                    }
                }
            }
        }
        // The document does not place a household or a holding by street.
        if let Some(people) = &prior.people
            && Site::unknown().fit(location) == Fit::Here
        {
            let known: Vec<&Id> = self.classes.iter().flatten().collect();
            for range in &people.classes {
                let share = among(
                    CLASS_SHARE_UNUSUAL,
                    "dwellings",
                    "home to the class",
                    range,
                    &known,
                );
                shares.push(Share {
                    of: self.classes.len(),
                    unknown: Some(self.classes.len() - known.len()),
                    ..share
                });
            }
            for row in &people.tenures {
                let (held, what) = match row.object {
                    ObjectKind::Parcel => (&self.parcels, "parcels held"),
                    ObjectKind::Dwelling => (&self.dwellings, "dwellings held"),
                    _ => continue,
                };
                shares.push(Share {
                    code: TENURE_SHARE_UNUSUAL,
                    population: what.to_owned(),
                    counted: format!("under the tenure `{}`", row.tenure),
                    count: held.iter().filter(|of| of.contains(&row.tenure)).count(),
                    of: held.len(),
                    unknown: None,
                    range: &row.share,
                });
            }
        }
        shares
    }
}

/// The holdings of one parcel or dwelling, in identifier order.
type Held = Vec<(Handle<Holding>, HoldingRow)>;

/// The class of the household that lives in each of the city's dwellings, `None` where the
/// document does not give it, from the holdings of the dwellings, `homes`, and of the parcels
/// they stand on, `lots`.
///
/// A dwelling with holdings of its own is lived in by who holds it, and one with none by who
/// holds its parcel. A household lives in one dwelling, however many it holds, and who lives in
/// the others is not given.
fn classes(
    context: &mut Context<'_>,
    ruleset: &Ruleset,
    homes: &BTreeMap<Handle<Dwelling>, Held>,
    lots: &BTreeMap<Handle<Parcel>, Held>,
) -> Vec<Option<Id>> {
    let layers = context.layers();
    let mut classes = Vec::new();
    let mut open_holdings = BTreeSet::new();
    let mut households = BTreeSet::new();
    for (_, handle) in layers.dwellings.index().iter() {
        let Some((_, dwelling)) = context.get(&layers.dwellings, handle) else {
            continue;
        };
        let held = homes.get(&handle).or_else(|| {
            let (_, structure) = context.get(&layers.physical.structures, dwelling.structure)?;
            lots.get(&structure.parcel)
        });
        let class = match held.and_then(|held| occupier(ruleset, held)) {
            Some((holding, Holder::Open(open))) => open_holdings
                .insert(holding)
                .then(|| open.class.clone())
                .flatten(),
            Some((_, Holder::Party(Party::Household(household)))) => households
                .insert(*household)
                .then(|| context.get(&layers.actors.households, *household))
                .flatten()
                .and_then(|(_, row)| row.class),
            Some((_, Holder::Party(Party::Actor(_)))) | None => None,
        };
        classes.push(class);
    }
    classes
}

/// The holding whose holder occupies what `held` are the holdings of, and that holder, one at the
/// bottom of a chain and not a landlord, who lets it to a household the document does not give.
/// Of several, it is the likeliest by [`occupier_rank`], and then the first.
fn occupier<'h>(
    ruleset: &Ruleset,
    held: &'h [(Handle<Holding>, HoldingRow)],
) -> Option<(Handle<Holding>, &'h Holder)> {
    let owners = &ruleset.mechanisms.holdings.owner_kinds;
    let bottom = held
        .iter()
        .filter(|(handle, _)| held.iter().all(|(_, row)| row.held_of != Some(*handle)));
    let occupiers = bottom.filter(|(_, row)| match &row.holder {
        Holder::Open(open) => owners
            .get(open.owner_kind.as_str())
            .is_some_and(|owner| !owner.lets),
        Holder::Party(_) => true,
    });
    let likeliest = occupiers.min_by_key(|(_, row)| Reverse(occupier_rank(&row.holder)));
    likeliest.map(|(handle, row)| (*handle, &row.holder))
}

/// The tenures of `held`.
fn tenures(held: Held) -> BTreeSet<Id> {
    held.into_iter().map(|(_, row)| row.tenure).collect()
}

/// The share of `given` that is of the kind of `range`.
fn among<'r>(
    code: &'static str,
    population: &str,
    counted: &str,
    range: &'r KindRange,
    given: &[&Id],
) -> Share<'r> {
    Share {
        code,
        population: population.to_owned(),
        counted: format!("{counted} `{}`", range.id),
        count: given.iter().filter(|id| ***id == range.id).count(),
        of: given.len(),
        unknown: None,
        range: &range.range,
    }
}

/// Where a row of priors applies, in words that follow what it is of.
fn place(location: Option<&Location>) -> String {
    let mut words = String::new();
    if let Some(location) = location {
        match location.frontage {
            Some(true) => words.push_str(" on plots that front a street"),
            Some(false) => words.push_str(" on plots that front no street"),
            None => {}
        }
        if let Some(rank) = &location.street_rank {
            words.push_str(&format!(" by streets of the rank `{rank}`"));
        }
    }
    words
}
