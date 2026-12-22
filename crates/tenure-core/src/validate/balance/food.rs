//! Food: the staple the city's people need, against what the land of its rural units can grow, what
//! outside markets can sell, what routes and gateways can carry, and what the city's own blocks can
//! grow.

use std::collections::BTreeMap;

use super::worth::{self, Worths, total};
use super::{
    FOOD_SHORT_OF_CARRIAGE, FOOD_SHORT_OF_GATEWAYS, FOOD_SHORT_OF_LAND, Most, available, days,
    establishments, needed, outside, people,
};
use crate::document::Id;
use crate::finding::{Finding, Severity};
use crate::geom::{Point, rings_overlap, twice_area};
use crate::layers::cadastre::Parcel;
use crate::layers::region::{LandArea, RouteLeg, RuralUnit};
use crate::ruleset::Ruleset;
use crate::ruleset::number::Number;
use crate::ruleset::production::{Course, Crop, LandKind, Plan};
use crate::ruleset::settlements::Effect;
use crate::ruleset::work::{InstitutionKind, RationGood, Residence, Schedule};
use crate::table::Handle;
use crate::validate::Context;
use crate::validate::topology::{count, measure, usable_ring};

/// The square metres of a hectare.
const HECTARE: u128 = 10_000;
/// The square decimetres of a square metre, doubled as the areas of rings are.
const SQUARE_METRE: u128 = 200;
/// The grams of a tonne.
const TONNE: u128 = 1_000_000;
/// What each message says of the option of a run that the limits do not hold for.
const IMPORTS: &str = "This does not apply to a run with unlimited imports.";

/// What the rural units can send in a day.
struct Region {
    /// What their land grows.
    land: Most,
    /// That, held to what each unit's routes can carry.
    carried: Most,
    /// The units held back by their routes.
    held_back: Vec<Id>,
}

/// Reports a city whose people need more food than can reach it. A city with no people, no rural
/// unit or no gateway drawn does not read the ruleset.
pub(super) fn check(context: &mut Context<'_>) -> Option<Finding> {
    let layers = context.layers();
    if (layers.dwellings.is_empty() && layers.actors.households.is_empty())
        || layers.region.rural_units.is_empty()
        || layers.region.gateways.is_empty()
    {
        return None;
    }
    let ruleset = context.ruleset()?;
    let worths = worth::of_staple(ruleset)?;
    let kinds = outside::actors(context);
    let places = establishments(context, ruleset);
    if outside::reaches_people(ruleset, &worths, &kinds, &places) {
        return None;
    }
    let tonne = tonne(ruleset, &worths);
    let dwellings = people::of_dwellings(context, ruleset)?;
    let institutions = institutions(context, ruleset, &worths);
    let region = Region::read(context, ruleset, &worths, tonne);
    let supply = Supply {
        plane: plane(context, ruleset, &worths).map(available),
        land: region.land.map(available),
        carried: region.carried.map(available),
        outside: outside::through_gateways(ruleset, &worths, &kinds).map(available),
        gateways: gateways(context, ruleset, tonne).map(available),
    };
    let need = needed(dwellings.saturating_add(institutions));
    let (code, features, message) = supply.shortfall(context, need, region.held_back)?;
    let finding = Finding::new(Severity::Error, code, features, message)
        .with("rations_needed", measure(need))
        .with("rations_dwellings", measure(needed(dwellings)))
        .with("rations_institutions", measure(needed(institutions)))
        .with("dwellings", count(layers.dwellings.len()));
    let numbers = [
        ("rations_plane", supply.plane),
        ("rations_grown", supply.land),
        ("rations_carried", supply.carried),
        ("rations_outside", supply.outside),
        ("rations_gateways", supply.gateways),
    ];
    let limits = numbers
        .into_iter()
        .filter_map(|(name, most)| Some((name, most?)));
    Some(limits.fold(finding, |finding, (name, most)| {
        finding.with(name, measure(most))
    }))
}

/// The limits on the food the city can have, in whole rations a day, each `None` where
/// nothing limits it.
struct Supply {
    /// What the city's own blocks grow, which needs no carriage and passes no gateway.
    plane: Most,
    /// What the land of the rural units grows.
    land: Most,
    /// That, held to what each unit's routes can carry.
    carried: Most,
    /// What outside markets sell.
    outside: Most,
    /// What the gateways pass.
    gateways: Most,
}

impl Supply {
    /// The code, features and message of the finding for a city that needs `need` rations a day,
    /// for the tightest of the limits, or `None` if they all admit it. `held_back` are the rural
    /// units whose routes carry less than their land grows.
    fn shortfall(
        &self,
        context: &Context<'_>,
        need: u128,
        held_back: Vec<Id>,
    ) -> Option<(&'static str, Vec<Id>, String)> {
        let plane = self.plane?;
        // What the city must be sent.
        let rest = need.checked_sub(plane)?;
        let needs = format!(
            "If every dwelling is lived in all year, the city needs at least {need} rations of its \
             staple a day, a grown man's each. Its own blocks can grow {plane}"
        );
        let brought = sum(self.carried, self.outside);
        if let Some(pass) = self.gateways
            && pass < rest
            && brought.is_none_or(|brought| pass <= brought)
        {
            let gateways = context.layers().region.gateways.index().iter();
            let message = format!(
                "{needs} and its gateways can pass {pass}, whatever its region grows. Add a \
                 gateway, or a quay or other work that lets more pass one. {IMPORTS}"
            );
            let gateways = gateways.map(|(id, _)| id.clone()).collect();
            return Some((FOOD_SHORT_OF_GATEWAYS, gateways, message));
        }
        let (carried, outside) = self.carried.zip(self.outside)?;
        if carried + outside >= rest {
            return None;
        }
        if let Some(land) = self.land.filter(|land| land + outside < rest) {
            let message = format!(
                "{needs} and it can be sent {}: {land} grown on the land of its rural units and \
                 {outside} sold by outside markets. Give the region more land for the staple, or \
                 the city fewer dwellings. {IMPORTS}",
                land + outside,
            );
            return Some((FOOD_SHORT_OF_LAND, Vec::new(), message));
        }
        let units = match held_back.as_slice() {
            [unit] => format!("rural unit `{unit}`"),
            units => format!("{} rural units", units.len()),
        };
        let message = format!(
            "{needs} and it can be sent {}: {carried} by the routes of its rural units and \
             {outside} by outside markets. The land grows enough, but the routes of {units} \
             carry less than it does. Add a route, or legs that carry more. {IMPORTS}",
            carried + outside,
        );
        Some((FOOD_SHORT_OF_CARRIAGE, held_back, message))
    }
}

/// Two amounts together, without limit if either is or if the sum is too large to hold.
fn sum(a: Most, b: Most) -> Most {
    a?.checked_add(b?)
}

/// `amount` times `factor` thousandths, rounded up.
fn scaled(amount: u128, factor: u32) -> Most {
    Some(amount.checked_mul(factor.into())?.div_ceil(1000))
}

/// What the city's institutional households need in a day, in billionths of a ration. One kept by
/// an actor seated outside is fed from there.
fn institutions(context: &mut Context<'_>, ruleset: &Ruleset, worths: &Worths<'_>) -> u128 {
    let actors = &context.layers().actors;
    let kinds = &ruleset.mechanisms.work.institutional_households;
    let mut need = 0_u128;
    for (_, handle) in actors.households.index().iter() {
        let Some((_, row)) = context.get(&actors.households, handle) else {
            continue;
        };
        let keeper = row.keeper.and_then(|k| context.get(&actors.actors, k));
        let kind = row.kind.and_then(|kind| kinds.get(kind.as_str()));
        if let (Some(kind), Some(size)) = (kind, row.size)
            && !keeper.is_some_and(|(_, keeper)| keeper.outside)
        {
            let members = least_ration(kind, worths).saturating_mul(size.into());
            need = need.saturating_add(members);
        }
    }
    need
}

/// The least of the staple that a member of an institutional household of a kind is given in a
/// day: that of the leanest of its rations. A household that is not always here, whose members
/// eat at home or whose kind gives no rations needs none.
fn least_ration(kind: &InstitutionKind, worths: &Worths<'_>) -> u128 {
    let always = kind
        .presence
        .as_ref()
        .is_none_or(|presence| matches!(presence.schedule, Schedule::Permanent {}));
    let Some(support) = kind
        .support
        .as_ref()
        .filter(|_| always && matches!(kind.residence, Residence::Full))
    else {
        return 0;
    };
    let staple = |goods: &[RationGood]| {
        goods.iter().fold(0_u128, |sum, ration| {
            let worth = worths.get(&ration.good).copied().unwrap_or(0);
            sum.saturating_add(worth.saturating_mul(ration.quantity.get().into()))
        })
    };
    let rations = support.rations.iter().map(|ration| staple(&ration.goods));
    rations.min().unwrap_or(0)
}

impl Region {
    /// Reads the rural units, and the routes and legs that carry from them.
    fn read(
        context: &mut Context<'_>,
        ruleset: &Ruleset,
        worths: &Worths<'_>,
        tonne: Most,
    ) -> Self {
        let region = &context.layers().region;
        let fields = fields(ruleset, worths);
        let routes = routes(context, ruleset, tonne);
        let days = days(ruleset);
        let mut read = Self {
            land: Some(0),
            carried: Some(0),
            held_back: Vec::new(),
        };
        for (id, handle) in region.rural_units.index().iter() {
            let Some((_, row)) = context.get(&region.rural_units, handle) else {
                continue;
            };
            let grown = grown(&row.land, &fields, days);
            let route = routes.get(&handle).copied().flatten();
            let carried = grown.map(|grown| route.map_or(grown, |route| grown.min(route)));
            if carried != grown {
                read.held_back.push(id.clone());
            }
            read.land = sum(read.land, grown);
            read.carried = sum(read.carried, carried);
        }
        read
    }
}

/// The most that a unit's land grows, by the day of a year of `days`. A unit that gives no land has
/// not had it drawn yet, and one that gives a kind the ruleset does not declare cannot be measured,
/// so nothing limits either.
fn grown(land: &[LandArea], fields: &BTreeMap<&Id, Most>, days: u128) -> Most {
    if land.is_empty() {
        return None;
    }
    let mut year = 0_u128;
    for LandArea { kind, area } in land {
        let hectare = fields.get(kind).copied().flatten()?;
        let harvest = hectare.checked_mul((*area).into())?.div_ceil(HECTARE);
        year = year.checked_add(harvest)?;
    }
    Some(year.div_ceil(days))
}

/// The most that the ground of the city's blocks grows, by the day: all of it but what buildings
/// stand on, under the best course of any kind of land. Parcels lie in blocks, and a block that is
/// not divided into any may be fields too. Nothing limits it if a block's ring cannot be measured.
fn plane(context: &mut Context<'_>, ruleset: &Ruleset, worths: &Worths<'_>) -> Most {
    let physical = &context.layers().physical;
    let mut ground = 0_u128;
    for (_, handle) in physical.cadastre.city_blocks.index().iter() {
        if let Some((_, row)) = context.get(&physical.cadastre.city_blocks, handle) {
            if !usable_ring(&row.ring) {
                return None;
            }
            ground = ground.checked_add(twice_area(&row.ring).unsigned_abs())?;
        }
    }
    let works = &ruleset.mechanisms.settlements.works;
    let mut built: BTreeMap<Handle<Parcel>, Vec<Vec<Point>>> = BTreeMap::new();
    for (_, handle) in physical.structures.index().iter() {
        let Some((_, row)) = context.get(&physical.structures, handle) else {
            continue;
        };
        let building = works
            .get(row.kind.as_str())
            .is_some_and(|work| work.building().is_some());
        if !building || row.height == 0 || !usable_ring(&row.footprint) {
            continue;
        }
        // Ground under two buildings is taken away once.
        let others = built.entry(row.parcel).or_default();
        if !others
            .iter()
            .any(|other| rings_overlap(other, &row.footprint))
        {
            ground = ground.saturating_sub(twice_area(&row.footprint).unsigned_abs());
            others.push(row.footprint);
        }
    }
    let kinds = ruleset.mechanisms.production.land_use.iter();
    let hectare = kinds
        .flat_map(|land_use| &land_use.kinds)
        .try_fold(0, |best, kind| {
            courses(ruleset, worths, kind, true).map(|hectare| best.max(hectare))
        })?;
    let year = hectare
        .checked_mul(ground)?
        .div_ceil(SQUARE_METRE * HECTARE);
    Some(year.div_ceil(days(ruleset)))
}

/// The most that a hectare of each kind of land yields in a usual year, less its seed.
fn fields<'r>(ruleset: &'r Ruleset, worths: &Worths<'_>) -> BTreeMap<&'r Id, Most> {
    let Some(land_use) = &ruleset.mechanisms.production.land_use else {
        return BTreeMap::new();
    };
    let responsive = matches!(land_use.plan, Some(Plan::Responsive { .. }));
    let mut fields: BTreeMap<&Id, Most> = land_use
        .kinds
        .iter()
        .map(|kind| (&kind.id, courses(ruleset, worths, kind, responsive)))
        .collect();
    // Land may be converted, or revert when what it depends on fails, and what it becomes may
    // change again.
    let conversions = land_use.conversions.iter().map(|c| (&c.from, &c.to));
    let reversions = land_use.kinds.iter().filter_map(|kind| {
        let depends_on = kind.depends_on.as_ref()?;
        Some((&kind.id, depends_on.reverts_to()))
    });
    let changes: Vec<(&Id, &Id)> = conversions.chain(reversions).collect();
    for _ in &changes {
        for (from, to) in &changes {
            let Some(to) = fields.get(to).copied() else {
                continue;
            };
            if let Some(from) = fields.get_mut(from) {
                *from = from.zip(to).map(|(from, to)| from.max(to));
            }
        }
    }
    fields
}

/// The most that a hectare of a kind yields under its courses: the whole of it under the best of
/// them where holders may move land between courses, and otherwise each on its share.
fn courses(ruleset: &Ruleset, worths: &Worths<'_>, kind: &LandKind, responsive: bool) -> Most {
    let mut hectare = 0_u128;
    for course in &kind.courses {
        let Course::Crop {
            crop,
            share,
            second_crop,
        } = course
        else {
            continue;
        };
        let mut course = harvest(ruleset, worths, crop)?;
        if let Some(second) = second_crop {
            let after = harvest(ruleset, worths, &second.crop)?;
            course = course.checked_add(scaled(after, second.share.get())?)?;
        }
        hectare = if responsive {
            hectare.max(course)
        } else {
            hectare.checked_add(scaled(course, share.get())?)?
        };
    }
    Some(hectare)
}

/// The most that a hectare under a crop yields: on the best grade of land, with the most that
/// each input adds, less the seed.
fn harvest(ruleset: &Ruleset, worths: &Worths<'_>, crop: &Id) -> Most {
    let crop: &Crop = ruleset.mechanisms.production.crops.get(crop.as_str())?;
    let best = |factors: &mut dyn Iterator<Item = &Number<u32>>| {
        factors.map(Number::get).max().unwrap_or(1000).max(1000)
    };
    let grade = best(&mut crop.grades.iter().map(|grade| &grade.factor));
    let mut gross = scaled(total(worths, &crop.outputs)?, grade)?;
    for input in &crop.inputs {
        gross = scaled(gross, best(&mut input.levels.iter().map(|l| &l.factor)))?;
    }
    Some(gross.saturating_sub(total(worths, crop.seed.as_slice())?))
}

/// The most rations in a tonne of any good, by the mass on which carriage is charged.
fn tonne(ruleset: &Ruleset, worths: &Worths<'_>) -> Most {
    let mut most = 0_u128;
    for (id, worth) in worths {
        let good = ruleset.mechanisms.goods.goods.get(id.as_str())?;
        let mass = good.mass.as_ref().map(Number::get).filter(|&m| m > 0)?;
        let unit = worth.checked_mul(if good.unit.is_counted() { 1 } else { 1000 })?;
        most = most.max(unit.checked_mul(TONNE)?.div_ceil(mass.into()));
    }
    Some(most)
}

/// The tonnes a day that each kind of work of `works` carries or passes, by `effect`.
fn tonnes<'a>(
    ruleset: &'a Ruleset,
    works: &'a [Id],
    effect: impl Fn(&Effect) -> Option<u32> + 'a,
) -> impl Iterator<Item = u32> + 'a {
    let kinds = &ruleset.mechanisms.settlements.works;
    works
        .iter()
        .filter_map(|work| kinds.get(work.as_str()))
        .flat_map(|kind| &kind.effects)
        .filter_map(effect)
}

/// The most that the routes of each rural unit carry together in a day, each route what the
/// narrowest of its legs does. Only a work limits a leg: the document does not hold the animals,
/// carts and hands a unit can spare. A unit with no route is not among them, since its route has
/// not been drawn.
fn routes(
    context: &mut Context<'_>,
    ruleset: &Ruleset,
    tonne: Most,
) -> BTreeMap<Handle<RuralUnit>, Most> {
    let region = &context.layers().region;
    let mut legs: BTreeMap<Handle<RouteLeg>, Most> = BTreeMap::new();
    for (_, handle) in region.route_legs.index().iter() {
        if let Some((_, row)) = context.get(&region.route_legs, handle) {
            let carried = tonnes(ruleset, &row.works, |effect| match effect {
                Effect::Route { capacity, .. } => capacity.as_ref().map(Number::get),
                _ => None,
            })
            .max();
            let most = carried.and_then(|tonnes| tonne?.checked_mul(tonnes.into()));
            legs.insert(handle, most);
        }
    }
    let mut routes: BTreeMap<Handle<RuralUnit>, Most> = BTreeMap::new();
    for (_, handle) in region.routes.index().iter() {
        let Some((_, row)) = context.get(&region.routes, handle) else {
            continue;
        };
        let narrowest = row
            .legs
            .iter()
            .filter_map(|leg| legs.get(leg).copied().flatten())
            .min();
        routes
            .entry(row.rural_unit)
            .and_modify(|carried| *carried = sum(*carried, narrowest))
            .or_insert(narrowest);
    }
    routes
}

/// The most that passes the gateways together in a day: each at the capacity of its widest
/// season, with all that the city's works add to any of them.
fn gateways(context: &mut Context<'_>, ruleset: &Ruleset, tonne: Most) -> Most {
    let layers = context.layers();
    let mut pass = 0_u128;
    for (_, handle) in layers.region.gateways.index().iter() {
        let Some((_, row)) = context.get(&layers.region.gateways, handle) else {
            continue;
        };
        let kind = ruleset.mechanisms.markets.gateways.get(row.kind.as_str())?;
        // A kind with no entry has no limit.
        let widest = kind.capacity.iter().map(|entry| entry.tonnes.get()).max()?;
        pass = pass.checked_add(widest.into())?;
    }
    let mut add = |works: &[Id]| {
        let added = tonnes(ruleset, works, |effect| match effect {
            Effect::Gateway { tonnes } => Some(tonnes.get()),
            _ => None,
        });
        pass = pass.saturating_add(added.map(u128::from).sum());
    };
    let physical = &layers.physical;
    for (_, handle) in physical.fortifications.index().iter() {
        if let Some((_, row)) = context.get(&physical.fortifications, handle) {
            add(&[row.kind]);
        }
    }
    for (_, handle) in physical.water.index().iter() {
        if let Some((_, row)) = context.get(&physical.water, handle) {
            add(&row.works);
        }
    }
    for (_, handle) in physical.streets.segments.index().iter() {
        if let Some((_, row)) = context.get(&physical.streets.segments, handle) {
            add(&row.works);
        }
    }
    for (_, handle) in layers.region.route_legs.index().iter() {
        if let Some((_, row)) = context.get(&layers.region.route_legs, handle) {
            add(&row.works);
        }
    }
    tonne?.checked_mul(pass)
}
