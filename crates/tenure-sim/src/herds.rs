//! The herds that the people of the rural units keep on the land that they work.
//!
//! "Work on land" in `docs/specs/economy.md` specifies the rules. How many animals a herd has
//! follows from the land. What a run keeps of it is the labour done since it last yielded. It
//! yields by that at the end of the day before the monthly work of the unit.

use tenure_core::document::Id;
use tenure_core::fixed::Quantity;
use tenure_core::random::Stream;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::production::{Course, Herd};

use crate::accounts::{Account, AccountError, Amount, Category, Good, Owner};
use crate::digest::{Digest, list_word};
use crate::holdings::Holdings;
use crate::hours::working_day;
use crate::labour::{Hands, LabourGroups};
use crate::needs::filling::Goods;
use crate::needs::good_position;
use crate::purpose::HERD_YIELD;
use crate::rural::{RuralUnitId, RuralUnits, WorkedLand};
use crate::span::Span;
use crate::step::{Rows, Run};
use crate::switches::is_in_force;

pub(crate) mod feeding;
mod saved;

/// The quarters of a day in a year of 365¼ days.
const YEAR_QUARTERS: u128 = 1461;

/// The square metres of a hectare.
const HECTARE: u128 = 10_000;

/// The parts in which the share of a kind of land that is grazed is counted.
const PARTS: u128 = 1000;

/// The herds of a run, in the order of the units that keep them and then of the ruleset.
#[derive(Debug, Default)]
pub(crate) struct Herds(Vec<HerdRow>);

/// A herd that the people of a rural unit keep there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HerdRow {
    unit: RuralUnitId,
    /// The herd, as a position among the ruleset's, from 0.
    herd: u16,
    /// The animals, one at least.
    head: u64,
    /// The labour done since it last yielded, or since the run started.
    minutes: u64,
}

impl Herds {
    /// The herds that the land of `rural` carries, for which no labour has been done. `holdings` are
    /// the run's.
    pub(crate) fn read(ruleset: &Ruleset, rural: &RuralUnits, holdings: &Holdings) -> Self {
        let kinds: Vec<_> = kinds(ruleset).collect();
        let mut rows = Vec::new();
        for (unit, land) in rural.worked_by_units(holdings) {
            let unit = *rural
                .units()
                .id(unit)
                .expect("the unit is one of the run's");
            for kind in &kinds {
                let head = kind.kept_on(&land);
                if head > 0 {
                    rows.push(HerdRow {
                        unit,
                        herd: kind.position,
                        head,
                        minutes: 0,
                    });
                }
            }
        }
        Self(rows)
    }

    /// The herds that the people of a unit keep.
    fn of_unit(&self, unit: RuralUnitId) -> &[HerdRow] {
        let start = self.0.partition_point(|row| row.unit < unit);
        let herds = &self.0[start..];
        &herds[..herds.partition_point(|row| row.unit == unit)]
    }

    /// The number of herds that the people of a unit keep.
    pub(crate) fn number_in(&self, unit: RuralUnitId) -> usize {
        self.of_unit(unit).len()
    }

    /// Makes the labour done for the first herd `minutes`.
    #[cfg(test)]
    pub(crate) fn set_first_minutes(&mut self, minutes: u64) {
        self.0[0].minutes = minutes;
    }

    /// Adds the labour done for the herds to `digest`.
    pub(crate) fn add_to_digest(&self, digest: &mut Digest) {
        for row in &self.0 {
            let unit = row.unit.get();
            let key = list_word([unit, unit, u64::from(row.herd)]);
            digest.add("herds.minutes", key, row.minutes);
        }
    }
}

/// A herd of the ruleset, and the land that it is kept on.
struct HerdKind<'a> {
    herd: &'a Herd,
    /// The herd, as a position among the ruleset's.
    position: u16,
    /// The kind of land, as a position among the ruleset's.
    field: u8,
    /// The share of the land that the herd has, in [`PARTS`] times `herds`.
    grazed: u128,
    /// The number of herds that are kept on the kind of land, which have equal parts of what is
    /// grazed.
    herds: u128,
}

/// The herds that may be kept, in the ruleset's order.
fn kinds(ruleset: &Ruleset) -> impl Iterator<Item = HerdKind<'_>> {
    let production = &ruleset.mechanisms.production;
    let kept = |herd: &&Herd| is_in_force(ruleset, herd.when.as_ref());
    let herds = (0..=u16::MAX).zip(&production.herds);
    let herds = herds.filter(move |(_, herd)| kept(herd));
    herds.filter_map(move |(position, herd)| {
        let mut kinds = (0..=u8::MAX).zip(&production.land_use.as_ref()?.kinds);
        let (field, kind) = kinds.find(|(_, kind)| kind.id == herd.land_kind)?;
        let grazed = kind.courses.iter().map(|course| match course {
            Course::Grazing { share } => u128::from(share.get()),
            Course::Crop { .. } | Course::Fallow { .. } => 0,
        });
        let others = production.herds.iter().filter(kept);
        let herds = others.filter(|other| other.land_kind == herd.land_kind);
        Some(HerdKind {
            herd,
            position,
            field,
            grazed: grazed.sum(),
            herds: herds.count() as u128,
        })
    })
}

/// What the herds that `land` carries yield in so many days with all the labour that they take,
/// each output rounded down.
pub(crate) fn yield_on(ruleset: &Ruleset, land: &[WorkedLand], days: u32) -> Goods {
    let mut goods = Goods::new();
    for kind in kinds(ruleset) {
        let head = kind.kept_on(land);
        for output in &kind.herd.outputs {
            let (yielded, parts) = kind.yielded(output.quantity.get(), head, days, u64::MAX);
            let yielded = i64::try_from(yielded / parts).unwrap_or(i64::MAX);
            let sum = goods.entry(good_position(ruleset, &output.good));
            let sum: &mut i64 = sum.or_default();
            *sum = sum.saturating_add(yielded);
        }
    }
    goods
}

impl HerdKind<'_> {
    /// The animals that some land carries, counting what of it is of the kind.
    fn kept_on(&self, land: &[WorkedLand]) -> u64 {
        let land = land.iter().filter(|land| land.kind == self.field);
        self.head_on(land.map(|land| u128::from(land.area)).sum())
    }

    /// The animals that so many square metres of the kind of land carry, rounded down.
    fn head_on(&self, area: u128) -> u64 {
        let stocking = &self.herd.stocking;
        let carried = area * self.grazed * u128::from(stocking.head.get());
        let each = PARTS * self.herds * HECTARE * u128::from(stocking.hectares.get());
        u64::try_from(carried / each).unwrap_or(u64::MAX)
    }

    /// The number of animals whose yield and labour the ruleset gives.
    fn per(&self) -> u128 {
        self.herd.per.as_ref().map_or(1, |per| per.get().into())
    }

    /// The minutes of an entry of the herd's labour that so many animals take in the first `days`
    /// days after the monthly work, rounded down.
    fn minutes_in(&self, entry: usize, head: u64, days: u32) -> u64 {
        let year = u128::from(self.herd.labour[entry].minutes.get()) * u128::from(head);
        let minutes = year * quarters(days) / (self.per() * YEAR_QUARTERS);
        u64::try_from(minutes).unwrap_or(u64::MAX)
    }

    /// The minutes of labour that so many animals take in the first `days` days after the monthly
    /// work, each entry rounded down as it is when it is done.
    fn minutes_wanted(&self, head: u64, days: u32) -> u64 {
        let entries = 0..self.herd.labour.len();
        let minutes = entries.map(|entry| self.minutes_in(entry, head, days));
        minutes.fold(0, u64::saturating_add)
    }

    /// What a herd of `head` animals has yielded in so many days of an output, of which
    /// [`per`](Self::per) animals give `quantity` in a year, as a fraction. It is in proportion to
    /// the `minutes` done of the labour that the herd wanted, and whole if it wanted none.
    fn yielded(&self, quantity: Quantity, head: u64, days: u32, minutes: u64) -> (u128, u128) {
        let wanted = self.minutes_wanted(head, days);
        let (done, wanted) = if minutes < wanted {
            (minutes, wanted)
        } else {
            (1, 1)
        };
        let quantity = u128::from(quantity.0.unsigned_abs());
        let yielded = [head.into(), quarters(days), done.into()];
        let yielded = yielded.into_iter().fold(quantity, u128::saturating_mul);
        (yielded, self.per() * YEAR_QUARTERS * u128::from(wanted))
    }
}

fn quarters(days: u32) -> u128 {
    u128::from(days) * 4
}

/// The days from the last monthly work of a unit before `day` to that day. Every unit does it on
/// day 0.
fn days_since_work(unit: RuralUnitId, day: u32) -> u32 {
    let month = Span::Month.days();
    let turn = u32::try_from(unit.get() % u64::from(month)).expect("it is less than a month");
    let days = (day % month + month - turn) % month;
    let days = if days == 0 { month } else { days };
    days.min(day)
}

/// Has the people of the rural units tend their herds for a day. The labour of a year is spread
/// evenly over its days, and what one day lacks the next does not make up. At the end of the day
/// the units that do their monthly work the next morning get what their herds have yielded.
///
/// Animals need care every day, so no stoppage stops it.
pub(crate) fn tend(run: &mut Run, day: u32, rows: &mut Rows) {
    let ruleset = &run.ruleset;
    let kinds: Vec<_> = kinds(ruleset).collect();
    let groups = LabourGroups::read(ruleset);
    let positions = |ids: &[Id]| -> Vec<usize> {
        let all = ruleset.mechanisms.work.labour_groups.iter();
        let all = all.enumerate().filter(|(_, group)| ids.contains(&group.id));
        all.map(|(position, _)| position).collect()
    };
    let workers: Vec<Vec<_>> = kinds
        .iter()
        .map(|kind| {
            let labour = kind.herd.labour.iter();
            labour.map(|entry| positions(&entry.groups)).collect()
        })
        .collect();
    let minutes = working_day(run, day).minutes();
    for herds in run.herds.0.chunk_by_mut(|a, b| a.unit == b.unit) {
        let id = herds[0].unit;
        let unit = run.rural.units().handle(&id);
        let unit = unit.expect("a herd is kept in one of the run's units");
        rows.add(1 + herds.len());
        let mut hands = Hands::of_unit(&groups, &run.rural, unit, minutes, rows);
        // Today is counted from the monthly work that was done this morning, if it was.
        let next = days_since_work(id, day + 1);
        for row in herds {
            let at = kinds.iter().position(|kind| kind.position == row.herd);
            let at = at.expect("a herd that is kept is one that may be");
            for (entry, workers) in workers[at].iter().enumerate() {
                let by = |days| kinds[at].minutes_in(entry, row.head, days);
                row.minutes += hands.take(workers, by(next) - by(next - 1));
            }
        }
    }
    gather(run, day);
}

/// Gives the rural units whose monthly work is due on the morning after `day` what their herds have
/// yielded since the last.
fn gather(run: &mut Run, day: u32) {
    let morning = day + 1;
    let kinds: Vec<_> = kinds(&run.ruleset).collect();
    let herds = run.herds.0.iter_mut();
    for row in herds.filter(|row| Span::Month.is_due(row.unit, morning)) {
        let minutes = std::mem::take(&mut row.minutes);
        let days = days_since_work(row.unit, morning);
        let kind = kinds.iter().find(|kind| kind.position == row.herd);
        let kind = kind.expect("a herd that is kept is one that may be");
        let to = run.accounts.holders().handle(&Owner::RuralUnit(row.unit));
        let to = Account::Holder(to.expect("every rural unit has an account"));
        let key = list_word([row.unit.get(), row.unit.get(), u64::from(row.herd)]);
        let mut draws = Stream::new(run.seed, key, day, HERD_YIELD);
        for output in &kind.herd.outputs {
            let goods = (0..=u8::MAX).zip(&run.ruleset.mechanisms.goods.goods);
            let mut goods = goods.filter(|(_, good)| good.id == output.good);
            let (good, unit) = goods.next().expect("loading resolves the goods of a herd");
            let (yielded, parts) = kind.yielded(output.quantity.get(), row.head, days, minutes);
            let (mut quantity, rest) = (yielded / parts, yielded % parts);
            if unit.unit.is_counted() {
                // The part of an item counts as one with that part as its chance. Of more parts than
                // a draw takes, the last bits are left out.
                let excess = (parts.ilog2() + 1).saturating_sub(u64::BITS);
                let parts = u64::try_from(parts >> excess).expect("it has 64 bits at most");
                quantity += u128::from(u128::from(draws.below(parts)) < rest >> excess);
            }
            let quantity = Quantity(i64::try_from(quantity).unwrap_or(i64::MAX));
            let amount = Amount::Goods(Good(good), quantity);
            let given =
                run.accounts
                    .transfer(Account::Production, to, amount, Category::Production);
            // What is more than an account can hold is lost.
            assert!(
                matches!(given, Ok(()) | Err(AccountError::Overflow)),
                "{given:?}"
            );
        }
    }
}

#[cfg(test)]
mod tests;
