use serde_json::{Value, json};

use super::super::super::tests::{check, error, full, id, section};
use super::*;

/// The identifiers of the kinds of institutional household of `full()`, in order.
const KINDS: [&str; 4] = ["convent", "hospital", "almshouse", "fair"];

/// A change to a kind of institutional household.
type Change<'a> = &'a dyn Fn(&mut Value);

/// Checks each case: a change to the kind at `at`, the field below its presence that it is
/// refused in and the message.
fn refused(at: usize, cases: Vec<(Change<'_>, &str, &str)>) {
    for (change, field, message) in cases {
        let mut json = full();
        change(&mut json["institutional_households"][at]);
        assert_eq!(
            check(&json),
            Err(error(
                &format!("institutional_households[{}].presence{field}", KINDS[at]),
                message
            )),
            "{message}"
        );
    }
}

#[test]
fn a_presence_is_read_with_every_kind_of_schedule_lodging_and_funding() {
    let work = section(&full());
    let convent = work.institution_kind(&id("convent"), "kind").unwrap();
    let presence = convent.presence.as_ref().unwrap();
    assert_eq!(presence.lodging.len(), 3);
    assert!(matches!(presence.funding, Some(Funding::Remittance { .. })));
    let fair = work.institution_kind(&id("fair"), "kind").unwrap();
    let presence = fair.presence.as_ref().unwrap();
    assert!(matches!(presence.schedule, Schedule::Drawn { .. }));
}

#[test]
fn a_schedule_names_declared_marks_and_counts_of_at_least_1() {
    refused(
        0,
        vec![
            (
                &|kind| kind["presence"]["schedule"]["marks"] = json!([]),
                ".schedule.marks",
                "it names no mark",
            ),
            (
                &|kind| kind["presence"]["schedule"]["marks"] = json!(["lady-day", "lent"]),
                ".schedule.marks[1]",
                "there is no mark `lent`",
            ),
            (
                &|kind| kind["presence"]["schedule"]["marks"] = json!(["lady-day", "lady-day"]),
                ".schedule.marks[1]",
                "`lady-day` is given twice",
            ),
        ],
    );
    refused(
        3,
        vec![
            (
                &|kind| kind["presence"]["schedule"]["visits"] = json!(0),
                ".schedule.visits",
                "a number of visits is at least 1",
            ),
            (
                &|kind| kind["presence"]["schedule"]["days"] = json!(0),
                ".schedule.days",
                "a number of days is at least 1",
            ),
        ],
    );
    refused(
        2,
        vec![
            (
                &|kind| kind["presence"]["schedule"]["every"] = json!(1),
                ".schedule.every",
                "a cycle of one year is every year, so a cycle is at least 2 years",
            ),
            (
                &|kind| kind["presence"]["schedule"]["year"] = json!(2),
                ".schedule.year",
                "the years of the cycle are counted from 0, so the year is below 2",
            ),
        ],
    );
}

#[test]
fn only_a_household_that_comes_and_goes_visits_passes_through_or_has_a_standing_part() {
    refused(
        1,
        vec![
            (
                &|kind| kind["presence"]["visits"] = json!(["york"]),
                ".visits",
                "it is here always, so it has no settlements it visits",
            ),
            (
                &|kind| kind["presence"]["passes"] = json!(["selby"]),
                ".passes",
                "it is here always, so it has no settlements it passes through",
            ),
            (
                &|kind| kind["presence"]["standing"] = json!(100),
                ".standing",
                "it is here always, so it has no standing part",
            ),
        ],
    );
    refused(
        0,
        vec![
            (
                &|kind| kind["presence"]["visits"] = json!(["york", "york"]),
                ".visits[1]",
                "`york` is given twice",
            ),
            (
                &|kind| kind["presence"]["passes"] = json!(["selby", "selby"]),
                ".passes[1]",
                "`selby` is given twice",
            ),
            (
                &|kind| kind["presence"]["passes"] = json!(["selby", "york"]),
                ".passes[1]",
                "it visits `york`, so it does not only pass through it",
            ),
            (
                &|kind| kind["presence"]["standing"] = json!(0),
                ".standing",
                "a standing part is at least 1",
            ),
            (
                &|kind| kind["presence"]["standing"] = json!(1000),
                ".standing",
                "1000 is too large for a standing part, which is at most 999",
            ),
        ],
    );
}

#[test]
fn lodging_gives_each_kind_once_and_hosts_by_a_declared_class_or_status() {
    refused(
        0,
        vec![
            (
                &|kind| kind["presence"]["lodging"][1] = json!({"kind": "keeper"}),
                ".lodging[1].kind",
                "`keeper` is given twice",
            ),
            (
                &|kind| kind["presence"]["lodging"][2]["class"] = json!("gentry"),
                ".lodging[2].class",
                "there is no class `gentry`",
            ),
            (
                &|kind| kind["presence"]["lodging"][2]["status"] = json!("free"),
                ".lodging[2]",
                "it gives exactly one of a class, a status and a kind of actor as the hosts",
            ),
            (
                &|kind| {
                    kind["presence"]["lodging"][2] =
                        json!({"kind": "hosts", "persons": 1, "days": 1});
                },
                ".lodging[2]",
                "it gives exactly one of a class, a status and a kind of actor as the hosts",
            ),
            (
                &|kind| kind["presence"]["lodging"][2]["persons"] = json!(0),
                ".lodging[2].persons",
                "a number of persons is at least 1",
            ),
            (
                &|kind| kind["presence"]["lodging"][2]["days"] = json!(0),
                ".lodging[2].days",
                "a number of days is at least 1",
            ),
        ],
    );
    refused(
        2,
        vec![(
            &|kind| kind["presence"]["lodging"][0]["status"] = json!("serf"),
            ".lodging[0].status",
            "there is no status `serf`",
        )],
    );
    refused(
        3,
        vec![(
            &|kind| kind["presence"]["lodging"] = json!([{"kind": "keeper"}]),
            ".lodging[0]",
            "there is no keeper whose buildings lodge it",
        )],
    );
}

#[test]
fn visitors_without_a_keeper_give_their_presence_and_bring_money_from_outside() {
    let mut json = full();
    json["institutional_households"][3]
        .as_object_mut()
        .unwrap()
        .remove("presence");
    assert_eq!(
        check(&json),
        Err(error(
            "institutional_households[fair].presence",
            "there is no keeper, so the visitors come from outside and it gives their presence \
             and the money they bring"
        ))
    );
    let keeper = "there is no keeper, so the visitors bring money from outside";
    refused(
        3,
        vec![
            (
                &|kind| {
                    kind["presence"].as_object_mut().unwrap().remove("funding");
                },
                ".funding",
                keeper,
            ),
            (
                &|kind| kind["presence"]["funding"] = json!({"kind": "keeper", "fund": "box"}),
                ".funding",
                keeper,
            ),
            (
                &|kind| {
                    kind["presence"]["funding"] = json!({"kind": "remittance", "remittance": "r"});
                },
                ".funding",
                keeper,
            ),
            (
                &|kind| kind["presence"]["funding"]["per_day"] = json!(0),
                ".funding.per_day",
                "the money brought a day is at least 1, not 0",
            ),
        ],
    );
}

#[test]
fn a_drawn_stay_is_at_most_a_year_and_a_cycle_names_declared_marks() {
    refused(
        3,
        vec![(
            &|kind| kind["presence"]["schedule"]["days"] = json!(367),
            ".schedule.days",
            "a stay is at most a year, and the longest year has 366 days",
        )],
    );
    let mut json = full();
    json["institutional_households"][3]["presence"]["schedule"]["days"] = json!(366);
    check(&json).unwrap();
    refused(
        2,
        vec![
            (
                &|kind| kind["presence"]["schedule"]["marks"] = json!(["martinmas", "lent"]),
                ".schedule.marks[1]",
                "there is no mark `lent`",
            ),
            (
                &|kind| kind["presence"]["schedule"]["marks"] = json!(["martinmas", "martinmas"]),
                ".schedule.marks[1]",
                "`martinmas` is given twice",
            ),
        ],
    );
    let mut json = full();
    json["institutional_households"][2]["presence"]["schedule"]
        .as_object_mut()
        .unwrap()
        .remove("marks");
    check(&json).unwrap();
}

#[test]
fn a_kind_without_a_building_of_its_own_says_how_it_lodges() {
    refused(
        1,
        vec![(
            &|kind| {
                kind.as_object_mut().unwrap().remove("building");
            },
            ".lodging",
            "it has no building of its own, so it gives how it lodges",
        )],
    );
    let mut json = full();
    let hospital = json["institutional_households"][1].as_object_mut().unwrap();
    hospital.remove("building");
    hospital.remove("presence");
    assert_eq!(
        check(&json),
        Err(error(
            "institutional_households[hospital].presence",
            "it has no building of its own, so it gives its presence and how it lodges"
        ))
    );
    let mut json = full();
    json["institutional_households"][1]
        .as_object_mut()
        .unwrap()
        .remove("presence");
    check(&json).unwrap();
}
