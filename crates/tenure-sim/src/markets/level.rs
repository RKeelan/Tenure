//! How much of each good a market should have, as "What a market has and is short of" in
//! `docs/specs/economy.md` specifies.

use tenure_core::document::Id;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::markets::{Form, Rule};

use super::demand::Sought;
use crate::accounts::Good;
use crate::hours::falls_on;

/// The days before and after a date in which the openings of a market are looked for.
pub(crate) const A_YEAR: u32 = 366;

/// The days of usual demand that the markets should have on a date.
pub struct Levels {
    /// Those of the rule of each good, in the ruleset's order.
    of_goods: Vec<u32>,
    /// Those from one opening to the next of a market of each form, in the ruleset's order.
    of_forms: Vec<u32>,
}

impl Levels {
    /// Reads the days for a date in a settlement of this kind.
    #[must_use]
    pub fn read(ruleset: &Ruleset, settlement_kind: Option<&Id>, date: i64) -> Self {
        let rules = &ruleset.mechanisms.markets;
        let goods = ruleset.mechanisms.goods.goods.iter().map(|good| {
            let rule = rules.prices.iter().find(|rule| rule.good == good.id);
            let days = match rule.and_then(|rule| rule.rule.as_ref()) {
                Some(Rule::Market { days, .. }) => days.as_ref(),
                _ => None,
            };
            days.unwrap_or(&rules.market_rule.days).get()
        });
        let forms = rules.forms.iter();
        Self {
            of_goods: goods.collect(),
            of_forms: forms
                .map(|form| between_openings(ruleset, settlement_kind, form, date))
                .collect(),
        }
    }

    /// The level of a good at a market of a form, where so much was `sought` of it.
    ///
    /// # Panics
    ///
    /// If the ruleset has no such form or good.
    #[must_use]
    pub fn level(&self, form: u8, good: Good, sought: &Sought) -> u128 {
        let of_good = self.of_goods[usize::from(good.0)];
        sought.usual(of_good.max(self.of_forms[usize::from(form)]))
    }
}

/// The days from the last opening of a market of this form, on the date or before it, to the next.
/// It is 0 if a run holds no such market, or if there is not an opening within a year each way.
fn between_openings(
    ruleset: &Ruleset,
    settlement_kind: Option<&Id>,
    form: &Form,
    date: i64,
) -> u32 {
    if form.places.is_none() {
        return 0;
    }
    let Some(mark) = &form.days else {
        return 1;
    };
    let is_open = |date| falls_on(ruleset, settlement_kind, mark, date) == Some(true);
    let last = (0..=i64::from(A_YEAR)).find(|days| is_open(date - days));
    let next = next_opening(ruleset, settlement_kind, mark, date + 1);
    let next = next.map(|next| next - date);
    let days = last.zip(next).map_or(0, |(last, next)| last + next);
    u32::try_from(days).expect("it is two years at most")
}

/// The first date from `from` on which a market is open that opens on the days of a mark, or `None` if
/// there is none among the [`A_YEAR`] dates from there.
pub(crate) fn next_opening(
    ruleset: &Ruleset,
    settlement_kind: Option<&Id>,
    mark: &Id,
    from: i64,
) -> Option<i64> {
    let mut dates = from..from + i64::from(A_YEAR);
    dates.find(|&date| falls_on(ruleset, settlement_kind, mark, date) == Some(true))
}

#[cfg(test)]
mod tests {
    use tenure_core::fixed::Quantity;
    use tenure_core::ruleset::number::Number;
    use tenure_gen::reference_town::towns::CHECKED_IN;

    use super::*;

    fn ruleset(name: &str) -> Ruleset {
        let town = CHECKED_IN.iter().find(|town| town.name == name).unwrap();
        Ruleset::read_dir(&town.ruleset()).unwrap()
    }

    /// The days of each form with places, on each of `dates`.
    fn days(ruleset: &Ruleset, dates: impl Iterator<Item = i64>) -> Vec<Vec<u32>> {
        let forms = ruleset.mechanisms.markets.forms.iter();
        let held: Vec<_> = forms.map(|form| form.places.is_some()).collect();
        let days = dates.map(|date| {
            let levels = Levels::read(ruleset, None, date);
            let days = levels.of_forms.into_iter().zip(&held);
            days.filter(|(_, held)| **held)
                .map(|(days, _)| days)
                .collect()
        });
        days.collect()
    }

    #[test]
    fn a_market_day_is_as_far_from_the_next_on_every_day_between_them() {
        // A Saturday market, and a market every eighth day beside one that is open every day.
        let france = days(&ruleset("high-medieval-france"), 0..20);
        assert_eq!(france, vec![vec![7]; 20]);
        for day in days(&ruleset("imperial-rome"), 0..20) {
            let mut day = day;
            day.sort_unstable();
            assert_eq!(day, [1, 8]);
        }
    }

    #[test]
    fn a_level_is_for_the_days_of_the_good_but_at_least_until_the_next_opening() {
        let sought = Sought {
            before: [280, 0, 0, 0].map(Quantity),
            ..Sought::default()
        };
        // The good's rule gives 21 days, and 10 a day were sought.
        let mut ruleset = ruleset("high-medieval-france");
        let level = |ruleset: &Ruleset| {
            let mut forms = ruleset.mechanisms.markets.forms.iter();
            let form = forms.position(|form| form.places.is_some()).unwrap();
            let levels = Levels::read(ruleset, None, 0);
            levels.level(u8::try_from(form).unwrap(), Good(0), &sought)
        };
        assert_eq!(level(&ruleset), 210);
        ruleset.mechanisms.markets.market_rule.days = Number::new(2);
        assert_eq!(level(&ruleset), 70);
        let good = ruleset.mechanisms.goods.goods.iter().next().unwrap();
        let id = good.id.clone();
        let mut rules = ruleset.mechanisms.markets.prices.iter_mut();
        rules.find(|rule| rule.good == id).unwrap().rule = Some(Rule::Market {
            damping: None,
            step: None,
            carry_over: None,
            days: Some(Number::new(9)),
        });
        assert_eq!(level(&ruleset), 90);
    }
}
