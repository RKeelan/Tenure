use serde_json::{Value, json};

use super::super::tests::{check, error, full, section};
use super::*;

/// `full()` with its labour budget changed by `change`.
fn changed(change: &dyn Fn(&mut Value)) -> Value {
    let mut json = full();
    change(&mut json["labour_budget"]);
    json
}

/// A change to the labour budget.
type Change<'a> = &'a dyn Fn(&mut Value);

/// Checks each case: a change to the labour budget, the field it is refused in and the message.
fn refused(cases: Vec<(Change<'_>, &str, &str)>) {
    for (change, field, message) in cases {
        assert_eq!(
            check(&changed(change)),
            Err(error(&format!("labour_budget{field}"), message)),
            "{message}"
        );
    }
}

#[test]
fn a_labour_budget_is_read_and_may_be_empty() {
    let work = section(&full());
    let budget = work.labour_budget.as_ref().unwrap();
    assert_eq!(budget.claims[0], Claim::Recipes);
    assert_eq!(budget.rural[4], RuralClaim::Hire);
    assert_eq!(budget.harvest.as_ref().unwrap().distance.get(), 8000);
    assert_eq!(budget.leaving_home[1].sex, Some(Sex::Female));
    check(&changed(&|budget| *budget = json!({}))).unwrap();
    let mut json = full();
    json.as_object_mut().unwrap().remove("labour_budget");
    check(&json).unwrap();
}

#[test]
fn an_order_gives_every_claim_once() {
    refused(vec![
        (
            &|budget| budget["claims"][1] = json!("recipes"),
            ".claims[1]",
            "the claim is given twice",
        ),
        (
            &|budget| {
                budget["claims"].as_array_mut().unwrap().pop();
            },
            ".claims",
            "the order leaves out `day-hire`, and an order gives every claim",
        ),
        (
            &|budget| budget["rural"] = json!(["dues", "crops", "carriage", "craft"]),
            ".rural",
            "the order leaves out `hire`, and an order gives every claim",
        ),
        (
            &|budget| budget["rural"][4] = json!("dues"),
            ".rural[4]",
            "the claim is given twice",
        ),
    ]);
}

#[test]
fn compelled_service_names_whom_it_compels_and_a_term_worked() {
    refused(vec![
        (
            &|budget| budget["compelled"] = json!({"hire": ["carrier-by-the-year"]}),
            ".compelled",
            "it compels no class or status, so no one",
        ),
        (
            &|budget| budget["compelled"]["classes"] = json!(["labourer", "labourer"]),
            ".compelled.classes[1]",
            "`labourer` is given twice",
        ),
        (
            &|budget| budget["compelled"]["classes"] = json!(["cottar"]),
            ".compelled.classes[0]",
            "there is no class `cottar`",
        ),
        (
            &|budget| budget["compelled"]["statuses"] = json!(["cottar"]),
            ".compelled.statuses[0]",
            "there is no status `cottar`",
        ),
        (
            &|budget| budget["compelled"]["statuses"] = json!(["free", "free"]),
            ".compelled.statuses[1]",
            "`free` is given twice",
        ),
        (
            &|budget| budget["compelled"]["hire"] = json!([]),
            ".compelled.hire",
            "it names no term of hire to take",
        ),
        (
            &|budget| {
                budget["compelled"]["hire"] = json!(["carrier-by-the-year", "carrier-by-the-year"]);
            },
            ".compelled.hire[1]",
            "`carrier-by-the-year` is given twice",
        ),
        (
            &|budget| budget["compelled"]["hire"] = json!(["ploughman"]),
            ".compelled.hire[0]",
            "there is no term of hire `ploughman`",
        ),
        (
            &|budget| budget["compelled"]["hire"] = json!(["journeyman-by-the-day"]),
            ".compelled.hire[0]",
            "service is hire for a term worked, and `journeyman-by-the-day` is not one",
        ),
    ]);
}

#[test]
fn a_compelled_status_may_follow_the_occupation_of_each_term_it_takes() {
    let compel =
        |status: &str| changed(&|budget| budget["compelled"]["statuses"] = json!(["free", status]));
    check(&compel("carter")).unwrap();
    for (status, message) in [
        (
            "villein",
            "the status `villein` is compelled to take `carrier-by-the-year`, and the occupation \
             `carrier` is closed to it",
        ),
        (
            "burgher",
            "the status `burgher` is compelled to take `carrier-by-the-year`, and the occupation \
             `carrier` is closed to it",
        ),
    ] {
        assert_eq!(
            check(&compel(status)),
            Err(error("labour_budget.compelled.hire[0]", message)),
            "{status}"
        );
    }
}

#[test]
fn harvest_work_has_a_share_a_distance_and_a_season() {
    refused(vec![
        (
            &|budget| budget["harvest"]["share"] = json!(0),
            ".harvest.share",
            "a share of the day labourers is at least 1",
        ),
        (
            &|budget| budget["harvest"]["share"] = json!(1001),
            ".harvest.share",
            "1001 is too large for a share in thousandths, which is at most 1000",
        ),
        (
            &|budget| budget["harvest"]["distance"] = json!(0),
            ".harvest.distance",
            "a distance is at least 1",
        ),
        (
            &|budget| budget["harvest"]["season"] = json!("reaping"),
            ".harvest.season",
            "there is no mark `reaping`",
        ),
    ]);
}

#[test]
fn the_young_of_a_class_and_sex_leave_home_once_for_a_resident_term() {
    refused(vec![
        (
            &|budget| budget["leaving_home"][0]["class"] = json!("cottar"),
            ".leaving_home[0].class",
            "there is no class `cottar`",
        ),
        (
            &|budget| budget["leaving_home"][1]["sex"] = json!("male"),
            ".leaving_home[1]",
            "an earlier entry is for the young of `yeoman` of the same sex, so they would leave \
             twice",
        ),
        (
            &|budget| {
                budget["leaving_home"][1]
                    .as_object_mut()
                    .unwrap()
                    .remove("sex");
            },
            ".leaving_home[1]",
            "an earlier entry is for the young of `yeoman` of the same sex, so they would leave \
             twice",
        ),
        (
            &|budget| budget["leaving_home"][0]["share"] = json!(0),
            ".leaving_home[0].share",
            "a share of the young is at least 1",
        ),
        (
            &|budget| budget["leaving_home"][0]["share"] = json!(1001),
            ".leaving_home[0].share",
            "1001 is too large for a share in thousandths, which is at most 1000",
        ),
        (
            &|budget| budget["leaving_home"][0]["age"] = json!(0),
            ".leaving_home[0].age",
            "an age of leaving is at least 1",
        ),
        (
            &|budget| budget["leaving_home"][0]["hire"] = json!("ploughman"),
            ".leaving_home[0].hire",
            "there is no term of hire `ploughman`",
        ),
        (
            &|budget| budget["leaving_home"][0]["hire"] = json!("carrier-by-the-year"),
            ".leaving_home[0].hire",
            "the young live in another household for a term, and `carrier-by-the-year` is not a \
             term worked with the worker resident",
        ),
        (
            &|budget| budget["leaving_home"][0]["hire"] = json!("journeyman-by-the-day"),
            ".leaving_home[0].hire",
            "the young live in another household for a term, and `journeyman-by-the-day` is not \
             a term worked with the worker resident",
        ),
    ]);
    // The young of another class may leave by the same term.
    check(&changed(&|budget| {
        budget["leaving_home"][1] =
            json!({"class": "labourer", "share": 200, "age": 12, "hire": "apprenticeship"});
    }))
    .unwrap();
}
