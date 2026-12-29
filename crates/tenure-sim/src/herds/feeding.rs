//! What the herds eat on the days when they do not graze.
//!
//! "What its animals eat" in `docs/specs/population.md` specifies the rules.

use std::collections::BTreeSet;

use tenure_core::document::Id;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::production::Herd;
use tenure_core::ruleset::society::MAX_DIMENSIONS;

use super::Herds;
use crate::needs::filling::{AlikeDays, Claimant, Goods, Stores};
use crate::needs::{Amount, DailyNeed, Filler, fodder, position};
use crate::rural::RuralUnitId;

/// What the animals of each herd eat, in the ruleset's order.
pub(crate) struct Fodder(Vec<HerdFodder>);

/// What the animals of a herd eat.
struct HerdFodder {
    need: usize,
    /// The amount of the need that an animal takes in a day.
    each: Amount,
    /// The goods that fill the need, the preferred one first.
    goods: Vec<Filler>,
    /// The mark on whose days the herd grazes, as a position among the calendar's. It grazes all
    /// year if there is none.
    grazing: Option<usize>,
}

impl Fodder {
    /// Reads the fodder of the herds of `ruleset`.
    pub(crate) fn read(ruleset: &Ruleset) -> Self {
        let herds = ruleset.mechanisms.production.herds.iter();
        Self(herds.map(|herd| HerdFodder::read(ruleset, herd)).collect())
    }

    /// The marks of the seasons of grazing, as positions among the calendar's.
    pub(crate) fn marks(&self) -> BTreeSet<usize> {
        self.0.iter().filter_map(|herd| herd.grazing).collect()
    }

    /// Takes from `store` what the herds of a unit eat on some days, as far as it goes.
    pub(crate) fn feed(
        &self,
        stores: &Stores,
        herds: &Herds,
        unit: RuralUnitId,
        days: &[AlikeDays],
        store: &mut Goods,
    ) {
        let needs = herds.of_unit(unit).iter().filter_map(|row| {
            let herd = &self.0[usize::from(row.herd)];
            let need = DailyNeed {
                need: Some(herd.need),
                amount: Amount(herd.each.0.saturating_mul(row.head)),
                goods: &herd.goods,
                marks: &[],
                is_protected: false,
            };
            Some((herd.grazing?, [need]))
        });
        let needs: Vec<_> = needs.collect();
        let claimants = needs.iter().flat_map(|(grazing, needs)| {
            let days = days.iter().filter(|days| !days.has(*grazing));
            days.map(|days| Claimant {
                needs,
                // Nothing is forbidden to animals, whatever the statuses.
                head: [0; MAX_DIMENSIONS],
                days,
            })
        });
        let claimants: Vec<_> = claimants.collect();
        stores.fill(store, &Goods::new(), &claimants);
    }
}

impl HerdFodder {
    fn read(ruleset: &Ruleset, herd: &Herd) -> Self {
        let mechanisms = &ruleset.mechanisms;
        let animal = mechanisms.goods.goods.get(herd.livestock.as_str());
        let livestock = animal.and_then(|animal| animal.livestock.as_ref());
        let livestock = livestock.expect("loading a ruleset checks that a herd is of livestock");
        let eaten = &livestock.fodder;
        let mark = |mark: &Id| position(&mechanisms.time.calendar.marks, mark);
        // The ruleset gives thousandths of a unit.
        let each = eaten.per_day.get().0.unsigned_abs().saturating_mul(1000);
        Self {
            need: position(&mechanisms.goods.needs, &eaten.need),
            each: Amount(each),
            goods: fodder(ruleset, &eaten.need),
            grazing: herd.grazing.as_ref().map(mark),
        }
    }
}
