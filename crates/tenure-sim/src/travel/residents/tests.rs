//! Tests of giving out facilities in the steps of a run.

use std::sync::Arc;

use serde_json::json;
use tenure_core::document::Id;
use tenure_core::layers::actors::Sex;
use tenure_core::random::Seed;

use super::*;
use crate::accounts::Owner;
use crate::fixtures::{change, town_run};
use crate::population::{Dwelling, PersonRow, Relation, Standing};
use crate::snapshot::features_in_order;
use crate::step::{Observer, System};
use crate::travel::state::tests::{carry_out, path, reloaded, step, town_with};

/// The number of the kind of a bathhouse, the only one with a limit.
const BATHS: u8 = 2;

/// The number of a kind that only wells provide.
const WATER: u8 = 0;

/// The rows that travel and weekly work touched, with the system.
#[derive(Default)]
struct Touched(Vec<(System, u64)>);

impl Observer for Touched {
    fn begin(&mut self, _: System) {}

    fn end(&mut self, system: System, rows: u64) {
        if system != System::Commands {
            self.0.push((system, rows));
        }
    }
}

/// The small town with a bathhouse, and a household of one that goes to the baths, with its home.
fn town_with_bather() -> (Run, Handle<Dwelling>) {
    town_with_bather_on(&[])
}

/// The town of [`town_with_bather`], where the household goes to the baths on the days of `marks`
/// only, or on every day if there are none.
fn town_with_bather_on(marks: &[&str]) -> (Run, Handle<Dwelling>) {
    let bath = r#"{"id":"z-bath","status":"canon","parcel":"market-yard","kind":"bathhouse","height":500,"footprint":[[1310,610],[1400,610],[1400,700],[1310,700]]}"#;
    let place = town_with(&[("authored/structures.jsonl", bath)]);
    // The baths of the class are a want for a good in the fixture, and not a need.
    let mut ruleset = town_run().ruleset;
    let classes = &mut Arc::make_mut(&mut ruleset).mechanisms.society.classes;
    let mut names = classes.iter().map(|class| class.id.as_str());
    let class = names.position(|class| class == "artisan").unwrap();
    change(classes, |class| {
        if let Some(ladder) = &mut class.ladder {
            change(&mut ladder.rungs, |rung| {
                if rung.id.as_str() == "baths" {
                    let want = json!({ "kind": "need", "need": "washing", "quantity": 26 });
                    rung.want = serde_json::from_value(want).unwrap();
                    rung.marks = marks.iter().map(|mark| Id::new(mark).unwrap()).collect();
                }
            });
        }
    });
    let mut run = Run::new(place, ruleset, Seed(1)).unwrap();
    let class = u8::try_from(class).unwrap();
    let standing = Standing::Ordinary { class, grade: None };
    let household = run.population.add_household(standing);
    let person = PersonRow {
        born: -10_000,
        sex: Sex::Female,
        relation: Relation::Head,
        statuses: [0; 6],
        occupation: None,
        kept_by: None,
    };
    run.population.add_person(household, person).unwrap();
    let home = features_in_order(&run.place.dwellings)[0];
    let home = run.population.add_dwelling(home);
    run.population.set_home(household, Some(home)).unwrap();
    let id = *run.population.households().id(household).unwrap();
    run.accounts.open(Owner::Household(id)).unwrap();
    (run, home)
}

/// The only household of a run.
fn bather(run: &Run) -> Handle<Household> {
    let mut households = run.population.households().table().iter();
    households.next().unwrap()
}

/// Whether the household uses a bathhouse.
fn bathes(run: &Run) -> bool {
    run.facility(bather(run), BATHS).is_some()
}

fn set_home(run: &mut Run, home: Option<Handle<Dwelling>>) {
    let household = bather(run);
    run.population.set_home(household, home).unwrap();
}

#[test]
fn a_kind_with_limits_is_given_out_on_the_first_day_and_then_on_its_day_of_the_week() {
    let (mut run, home) = town_with_bather();
    assert!(!bathes(&run));
    step(&mut run);
    let uses = run.facility(bather(&run), BATHS).unwrap();
    assert_eq!(uses.facility, 0);
    // Nobody seeks the water, which has no limit. There is no fourth kind.
    let water = run.facility(bather(&run), WATER);
    assert!(water.is_some());
    assert_eq!(run.facility(bather(&run), 3), None);
    set_home(&mut run, None);
    for day in 1..=9 {
        if day == 5 {
            set_home(&mut run, Some(home));
        }
        step(&mut run);
        assert_eq!(bathes(&run), day < 2 || day == 9, "day {day}");
        // The water is not given out again.
        assert_eq!(run.facility(bather(&run), WATER), water);
    }
}

#[test]
fn a_need_on_the_days_of_a_mark_does_not_count_for_a_kind_with_limits() {
    let (mut run, _) = town_with_bather_on(&["sunday"]);
    for _ in 0..8 {
        step(&mut run);
        assert!(!bathes(&run));
        assert!(run.facility(bather(&run), WATER).is_some());
    }

    // The need every day, and nine times as much on a feast.
    let (run, _) = town_with_bather();
    let good = run.facility_kinds()[usize::from(BATHS)].good;
    let row = run.population.households().table().get(bather(&run));
    let head = run.population.members(bather(&run)).next().unwrap().1;
    let mut needs = Vec::new();
    let statuses = head.statuses;
    let eaters = std::iter::once(head);
    let rules = &run.need_rules;
    rules.of_household(row.unwrap().standing, &statuses, eaters, 0, &mut needs);
    let mut needs = needs.into_iter();
    let daily = needs.find(|need| need.goods[0].good == good).unwrap();
    let feast = DailyNeed {
        amount: daily.amount.for_days(9),
        marks: &[0],
        ..daily
    };
    let sought = sought_of(good, &[daily]);
    assert!(sought > Quantity(0));
    assert_eq!(sought_of(good, &[daily, feast]), sought);
}

#[test]
fn every_kind_is_given_out_when_the_streets_change_and_not_when_tables_are_only_missing() {
    let (mut run, _) = town_with_bather();
    for _ in 0..3 {
        step(&mut run);
    }
    set_home(&mut run, None);
    // On day 3 the loaded run makes the tables that it lacks, and nobody's facility changes.
    let mut loaded = reloaded(&run);
    for run in [&mut run, &mut loaded] {
        step(run);
        assert!(bathes(run));
    }
    assert_eq!(loaded.digest(), run.digest());
    carry_out(&mut run, json!([path()]));
    let mut loaded = reloaded(&run);
    for run in [&mut run, &mut loaded] {
        assert!(bathes(run));
        assert!(run.facility(bather(run), WATER).is_some());
        step(run);
        assert!(!bathes(run));
        assert_eq!(run.facility(bather(run), WATER), None);
    }
    assert_eq!(loaded.digest(), run.digest());
}

#[test]
fn a_kind_given_out_at_dawn_is_not_given_out_again_that_day() {
    let (mut run, _) = town_with_bather();
    let mut days = Vec::new();
    for day in 0..8 {
        if day == 7 {
            carry_out(&mut run, json!([path()]));
        }
        let mut touched = Touched::default();
        run.step(&mut touched, &mut ());
        days.push(touched.0);
    }
    // The town has three streets and one household, and gains a street on day 7. Only the
    // baths have a limit, and their day is the third of the week. The hours of work look at the
    // household every day, and at its one person on its own day of the week.
    let household = *run.population.households().id(bather(&run)).unwrap();
    let hours = |day| {
        if Span::Week.is_due(household, day) {
            2
        } else {
            1
        }
    };
    // There are no rural units, so the systems that see to their herds touch nothing.
    let others = |weekly| {
        vec![
            (System::Monthly, 0),
            (System::Weekly, weekly),
            (System::Production, 0),
            (System::Payments, 0),
        ]
    };
    let dawn = |rows, day| [vec![(System::Travel, rows)], others(hours(day))].concat();
    let weekly = |baths: u64, day| others(baths + hours(day));
    assert_eq!(days[0], dawn(3 + 1, 0));
    for (day, touched) in (0..).zip(&days).take(7).skip(1) {
        assert_eq!(*touched, weekly(u64::from(day == 2), day), "day {day}");
    }
    assert_eq!(days[7], dawn(4 + 1, 7));
}
