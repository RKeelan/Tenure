//! Tests of the hours that people can work.

use std::sync::Arc;

use tenure_core::ruleset::calendar::{Anchor, DateExpr};
use tenure_core::ruleset::working_time::Daylight;

use super::*;
use crate::fixtures::{change, full_run, town_run};

/// A Thursday and a Sunday in January, and a Tuesday in June, of 1970.
const WINTER: i64 = 0;
const SUNDAY: i64 = 3;
const SUMMER: i64 = 180;

/// Where the settlement is, at which a day is light for about eight hours in winter and sixteen in
/// summer.
fn latitude() -> Latitude {
    Latitude::from_tenths(489).unwrap()
}

fn id(text: &str) -> Id {
    Id::new(text).unwrap()
}

/// The ruleset of the fixtures, whose working time has an hour's allowance, or half an hour in
/// winter, and no work on Sundays.
fn ruleset() -> Ruleset {
    town_run().ruleset().clone()
}

/// The minutes of a day before any stoppage, in a town.
fn minutes(ruleset: &Ruleset, date: i64) -> u16 {
    WorkingDay::read(ruleset, Some(&id("town")), Some(latitude()), date).minutes()
}

/// The minutes for which a day is light, less some.
fn light_less(date: i64, less: u32) -> u16 {
    u16::try_from(latitude().daylight(date) - less).unwrap()
}

#[test]
fn a_working_day_is_its_daylight_less_the_allowance_of_its_season() {
    let mut ruleset = ruleset();
    let read = |ruleset: &Ruleset| [WINTER, SUMMER].map(|date| minutes(ruleset, date));
    let [winter, summer] = read(&ruleset);
    assert_eq!(winter, light_less(WINTER, 30));
    assert_eq!(summer, light_less(SUMMER, 60));
    assert!(winter < 500 && summer > 890, "{winter} and {summer}");
    // A day of no date has twelve hours.
    assert_eq!(usual_minutes(&ruleset), 660);

    // Where it is not known how long a day is light, nobody can work.
    let nowhere = WorkingDay::read(&ruleset, None, None, SUMMER);
    assert_eq!(nowhere.minutes(), 0);

    // An allowance of more than the day leaves nothing.
    let time = &mut ruleset.mechanisms.time.working_time;
    time.allowance = Some(Switched::Fixed(Number::new(1440)));
    assert_eq!(read(&ruleset), [winter, 0]);
    let time = &mut ruleset.mechanisms.time.working_time;
    time.allowance = None;
    time.seasons.clear();
    let light = [WINTER, SUMMER].map(|date| light_less(date, 0));
    assert_eq!(read(&ruleset), light);
    // Those of January and June.
    let months = (1..=12).map(|month| Number::new(month * 60)).collect();
    let time = &mut ruleset.mechanisms.time.working_time;
    time.daylight = Daylight::Table { months };
    assert_eq!(read(&ruleset), [60, 360]);
}

#[test]
fn a_season_is_that_of_a_mark_that_the_settlement_has() {
    let mut ruleset = ruleset();
    let marks = &mut ruleset.mechanisms.time.calendar.marks;
    change(marks, |mark| {
        if mark.id.as_str() == "winter" {
            mark.settlement_kinds = vec![id("city")];
        }
    });
    let minutes =
        |kind: Option<&Id>| WorkingDay::read(&ruleset, kind, Some(latitude()), WINTER).minutes();
    let usual = light_less(WINTER, 60);
    assert_eq!(minutes(Some(&id("city"))), light_less(WINTER, 30));
    assert_eq!(minutes(Some(&id("town"))), usual);
    assert_eq!(minutes(None), usual);
}

#[test]
fn a_stoppage_withdraws_a_share_of_the_labour_of_those_whom_it_binds() {
    let mut ruleset = ruleset();
    let left = |ruleset: &Ruleset, date| {
        let day = WorkingDay::read(ruleset, None, None, date);
        let workers = [("bakery", "baker"), ("market", "porter")];
        workers.map(|(kind, occupation)| day.left(600, &id(kind), &id(occupation)))
    };
    // Nobody works on a Sunday.
    assert_eq!(left(&ruleset, WINTER), [600, 600]);
    assert_eq!(left(&ruleset, SUNDAY), [0, 0]);

    // The one that takes most counts, and the odd minute is lost.
    let share = |share: u32| Some(Switched::Fixed(Number::new(share)));
    let stoppages = &mut ruleset.mechanisms.time.working_time.stoppages;
    change(stoppages, |stoppage| match stoppage.id.as_str() {
        "sunday-rest" => stoppage.share = share(251),
        _ => {
            stoppage.when = None;
            stoppage.mark = id("sunday");
            stoppage.occupations = vec![id("porter")];
            stoppage.share = share(500);
        }
    });
    assert_eq!(left(&ruleset, SUNDAY), [449, 300]);

    // The minutes that are cut go first, and the share is of the rest.
    let stoppages = &mut ruleset.mechanisms.time.working_time.stoppages;
    change(stoppages, |stoppage| {
        if stoppage.id.as_str() != "sunday-rest" {
            stoppage.occupations.clear();
            stoppage.establishment_kinds = vec![id("bakery")];
            stoppage.cut = Some(Switched::Fixed(Number::new(100)));
        }
    });
    assert_eq!(left(&ruleset, SUNDAY), [250, 449]);

    // One of the country binds nobody in the town.
    let stoppages = &mut ruleset.mechanisms.time.working_time.stoppages;
    change(stoppages, |stoppage| stoppage.area = Some(Area::Country));
    assert_eq!(left(&ruleset, SUNDAY), [600, 600]);
}

#[test]
fn a_kind_that_may_work_after_dark_has_at_least_twelve_hours() {
    let mut ruleset = ruleset();
    let read = |ruleset: &Ruleset, date| {
        let day = WorkingDay::read(ruleset, Some(&id("town")), Some(latitude()), date);
        ["bakery", "bathhouse"].map(|kind| {
            let minutes = day.minutes_at(&id(kind));
            [minutes, day.left(minutes, &id(kind), &id("baker"))]
        })
    };
    let (winter, summer) = (light_less(WINTER, 30), light_less(SUMMER, 60));
    // Twelve hours less the allowance of winter, and in summer the daylight, which is longer.
    assert_eq!(read(&ruleset, WINTER), [[690, 690], [winter, winter]]);
    assert_eq!(read(&ruleset, SUMMER), [[summer, summer], [summer, summer]]);

    // A stoppage takes its part of the longer day.
    let stoppages = &mut ruleset.mechanisms.time.working_time.stoppages;
    change(stoppages, |stoppage| {
        stoppage.cut = Some(Switched::Fixed(Number::new(90)));
        stoppage.share = Some(Switched::Fixed(Number::new(500)));
    });
    let sunday = light_less(SUNDAY, 30);
    let left = (sunday - 90) / 2;
    assert_eq!(read(&ruleset, SUNDAY), [[690, 300], [sunday, left]]);

    // The value of a switch says which kinds may.
    let kinds =
        r#"{"switch": "charter", "values": {"none": ["bathhouse"]}, "default": ["bakery"]}"#;
    let kinds = serde_json::from_str(kinds).unwrap();
    ruleset.mechanisms.time.working_time.after_dark = Some(kinds);
    let minutes = |ruleset: &Ruleset| read(ruleset, WINTER).map(|[minutes, _]| minutes);
    assert_eq!(minutes(&ruleset), [winter, 690]);
    change(&mut ruleset.mechanisms.time.switches, |switch| {
        if switch.id.as_str() == "charter" {
            switch.default = id("granted");
        }
    });
    assert_eq!(minutes(&ruleset), [690, winter]);
    ruleset.mechanisms.time.working_time.after_dark = None;
    assert_eq!(minutes(&ruleset), [winter, winter]);
}

#[test]
fn a_mark_that_is_not_worked_out_does_not_fall() {
    let mut ruleset = ruleset();
    let undated = |ruleset: &Ruleset| {
        let mark = undated_mark(ruleset, &id("town"));
        mark.map(ToString::to_string)
    };
    assert_eq!(undated(&ruleset), None);
    for (name, day) in [("michaelmas", None), ("winter", Some("winter"))] {
        let marks = &mut ruleset.mechanisms.time.calendar.marks;
        change(marks, |mark| {
            if mark.id.as_str() == name {
                mark.date = DateExpr::Anchor {
                    anchor: Anchor::WinterSolstice,
                };
            }
        });
        // The stoppage at Michaelmas is not in force.
        assert_eq!(undated(&ruleset).as_deref(), day);
    }
    assert_eq!(minutes(&ruleset, WINTER), light_less(WINTER, 60));

    // One that falls only in some years is found before they come.
    let marks = &mut ruleset.mechanisms.time.calendar.marks;
    change(marks, |mark| {
        if mark.id.as_str() == "winter" {
            mark.date = DateExpr::Every {
                years: Number::new(5),
                offset: Some(Number::new(1)),
                date: Box::new(mark.date.clone()),
            };
        }
    });
    assert_eq!(undated(&ruleset).as_deref(), Some("winter"));
}

#[test]
fn the_days_of_a_market_have_to_be_known_if_a_run_holds_it() {
    let mut ruleset = ruleset();
    change(&mut ruleset.mechanisms.time.calendar.marks, |mark| {
        if mark.id.as_str() == "market-day" {
            // It holds whatever charter the town has.
            mark.when = None;
            mark.date = DateExpr::Anchor {
                anchor: Anchor::WinterSolstice,
            };
        }
    });
    let undated = undated_mark(&ruleset, &id("town")).map(Id::as_str);
    assert_eq!(undated, Some("market-day"));
    // A form without places is held nowhere.
    change(&mut ruleset.mechanisms.markets.forms, |form| {
        form.places = None;
    });
    assert_eq!(undated_mark(&ruleset, &id("town")), None);
}

#[test]
fn the_days_of_fasts_and_of_grazing_have_to_be_known() {
    let mut ruleset = ruleset();
    for name in ["grazing", "ash-wednesday"] {
        change(&mut ruleset.mechanisms.time.calendar.marks, |mark| {
            if mark.id.as_str() == name {
                mark.date = DateExpr::Anchor {
                    anchor: Anchor::WinterSolstice,
                };
            }
        });
        let undated = undated_mark(&ruleset, &id("town")).map(Id::as_str);
        assert_eq!(undated, Some(name));
    }
    change(&mut ruleset.mechanisms.goods.needs, |need| {
        for member in &mut need.members {
            member.forbidden.clear();
        }
    });
    let undated = undated_mark(&ruleset, &id("town")).map(Id::as_str);
    assert_eq!(undated, Some("grazing"));
    // The days on which a class has a need have to be known too.
    change(&mut ruleset.mechanisms.society.classes, |class| {
        if let Some(ladder) = &mut class.ladder {
            change(&mut ladder.rungs, |rung| {
                rung.marks = vec![id("ash-wednesday")];
            });
        }
    });
    let undated = undated_mark(&ruleset, &id("town")).map(Id::as_str);
    assert_eq!(undated, Some("ash-wednesday"));
}

#[test]
fn a_household_allots_its_hours_once_a_week() {
    let mut run = full_run();
    // Winter ends with 31 January in the Julian calendar, which is day 1.
    run.first_day = 42;
    let minutes = |run: &Run| -> Vec<u16> {
        let establishments = run.establishments.establishments().table().iter();
        let jobs = establishments.flat_map(|row| run.jobs.at(row));
        jobs.map(|job| job.minutes).collect()
    };
    // Nobody waits for the first weekly work, as the fixture says how long each works.
    let mut expected = [600, 0];
    assert_eq!(minutes(&run), expected);
    for day in 0..=8 {
        run.step(&mut (), &mut ());
        let households = run.population.households();
        // The first household is the one with jobs.
        let (family, _) = households.index().iter().next().unwrap();
        if Span::Week.is_due(*family, day) {
            let allowance = if day > 1 { 60 } else { 30 };
            let light = light_less(42 + i64::from(day), 0);
            // The bakery may work after dark, and the bathhouse may not.
            expected = [light.max(720), light].map(|light| light - allowance);
        }
        assert_eq!(minutes(&run), expected, "day {day}");
    }
    assert_ne!(expected, [600, 0]);
}

#[test]
fn a_loaded_run_goes_on_with_the_minutes_that_it_had() {
    let mut run = full_run();
    let mut ruleset = ruleset();
    ruleset.mechanisms.time.working_time.seasons.clear();
    run.ruleset = Arc::new(ruleset);
    run.step(&mut (), &mut ());
    let file = run.save(Vec::new(), "1").unwrap();
    let mut loaded = Run::load(&file[..], file.len() as u64).unwrap();
    for _ in 0..8 {
        assert_eq!(loaded.digest(), run.digest());
        run.step(&mut (), &mut ());
        loaded.step(&mut (), &mut ());
    }
}
