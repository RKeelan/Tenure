use serde_json::{Value, json};

use super::super::tests::{check, error, error_of, full, section};
use super::*;

/// `full()` with the rung `rung` of the great class's ladder changed by `change`.
fn rung_changed(rung: &str, change: &dyn Fn(&mut Value)) -> Value {
    let mut json = full();
    let found = json["classes"][0]["ladder"]["rungs"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|found| found["id"] == rung)
        .unwrap();
    change(found);
    json
}

/// The error from checking `full()` with the rung `rung` of the great class's ladder changed by
/// `change`.
fn rung_error(rung: &str, change: &dyn Fn(&mut Value)) -> FieldError {
    error_of(&rung_changed(rung, change))
}

/// `full()` with the great class's ladder changed by `change`.
fn ladder_changed(change: &dyn Fn(&mut Value)) -> Value {
    let mut json = full();
    change(&mut json["classes"][0]["ladder"]);
    json
}

#[test]
fn ladders_are_read_with_their_rungs_in_order() {
    let society = section(&full());
    check(&society).unwrap();
    let great = society.classes.get("great").unwrap();
    let ladder = great.ladder.as_ref().unwrap();
    let ids: Vec<&str> = ladder.rungs.iter().map(|rung| rung.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "bread",
            "house",
            "servants",
            "slaves",
            "capes",
            "baths",
            "tutor",
            "rank",
            "alms",
            "confraternity",
            "land"
        ]
    );
    assert!(matches!(
        &ladder.rungs.get("bread").unwrap().want,
        Want::Need { quantity, share: Some(share), .. }
            if quantity.get().0 == 1200 && share.get() == 300
    ));
    assert_eq!(
        ladder.rungs.get("servants").unwrap().obligatory[1],
        Obliged::Grade {
            grade: Id::try_from("prelate").unwrap()
        }
    );
    assert_eq!(ladder.surplus, Surplus::Lend);
    assert_eq!(ladder.renewal.as_ref().unwrap().rungs[0].as_str(), "capes");
    assert_eq!(ladder.protected.as_ref().unwrap().as_str(), "house");
    assert!(great.grades.get("noble").unwrap().ladder.is_some());
    // The great class's own ladder, its noble grade's, and one for each other class.
    assert_eq!(society.ladders().count(), 5);
    let poor = society
        .classes
        .get("poor")
        .unwrap()
        .ladder
        .as_ref()
        .unwrap();
    assert_eq!(poor.surplus, Surplus::Hold);
}

#[test]
fn every_household_of_a_class_has_a_ladder() {
    let mut json = full();
    json["classes"][3].as_object_mut().unwrap().remove("ladder");
    assert_eq!(
        error_of(&json),
        error(
            "classes[poor].ladder",
            "the class has no ladder of wants, and not every household of it is in a grade that \
             has one"
        )
    );
    // A class whose every grade has a ladder, the last without a condition, needs none.
    json["classes"][3]["grades"] = json!([
        {"id": "beggar", "by": {"kind": "status", "status": "free"}, "ladder": {"rungs": [{"id": "alms", "want": {"kind": "dues", "actor": "parish", "amount": 1}}]}},
        {"id": "vagrant", "ladder": {"rungs": [{"id": "bread", "want": {"kind": "need", "need": "bread-grain", "quantity": 500}}]}},
    ]);
    check(&section(&json)).unwrap();
    json["classes"][3]["grades"][1]
        .as_object_mut()
        .unwrap()
        .remove("ladder");
    assert_eq!(
        error_of(&json).field,
        "classes[poor].ladder",
        "a grade without a ladder"
    );
    json["classes"][3]["grades"] = json!([
        {"id": "beggar", "by": {"kind": "status", "status": "free"}, "ladder": {"rungs": [{"id": "alms", "want": {"kind": "dues", "actor": "parish", "amount": 1}}]}},
    ]);
    assert_eq!(
        error_of(&json).field,
        "classes[poor].ladder",
        "a household in no grade"
    );
    let mut json = full();
    json["classes"][0]["grades"][0]["ladder"]["rungs"][0]["want"]["need"] = json!("fish");
    assert_eq!(
        error_of(&json),
        error(
            "classes[great].grades[noble].ladder.rungs[bread].want.need",
            "there is no need `fish`"
        )
    );
}

#[test]
fn a_dwelling_had_only_by_grant_has_no_rung() {
    let granted = |by_grant: bool| {
        let mut json = rung_changed("house", &|rung| {
            rung["want"]["building_type"] = json!("palace");
        });
        json["classes"][0]["dwellings"][1]["by_grant"] = json!(by_grant);
        json
    };
    check(&section(&granted(false))).unwrap();
    assert_eq!(
        error_of(&granted(true)),
        error(
            "classes[great].ladder.rungs[house].want",
            "the share `house` of a `palace` is had only by grant, so no money reaches it"
        )
    );
}

#[test]
fn a_ladder_has_rungs_and_names_its_own() {
    assert_eq!(
        error_of(&ladder_changed(&|ladder| ladder["rungs"] = json!([]))),
        error("classes[great].ladder.rungs", "the ladder has no rung")
    );
    assert_eq!(
        error_of(&ladder_changed(
            &|ladder| ladder["protected"] = json!("palace")
        )),
        error(
            "classes[great].ladder.protected",
            "the ladder has no rung `palace`"
        )
    );
    assert_eq!(
        error_of(&ladder_changed(
            &|ladder| ladder["withhold"] = json!("palace")
        )),
        error(
            "classes[great].ladder.withhold",
            "the ladder has no rung `palace`"
        )
    );
    let mut json = full();
    json["classes"][0]["ladder"]["rungs"][1]["id"] = json!("bread");
    assert!(serde_json::from_value::<SocietySection>(json).is_err());
}

#[test]
fn a_rung_of_a_need_or_a_good_names_a_declared_one_in_a_quantity() {
    assert_eq!(
        rung_error("bread", &|rung| rung["want"]["quantity"] = json!(0)),
        error(
            "classes[great].ladder.rungs[bread].want.quantity",
            "a quantity is at least 1, not 0"
        )
    );
    assert_eq!(
        rung_error("bread", &|rung| rung["want"]["share"] = json!(0)),
        error(
            "classes[great].ladder.rungs[bread].want.share",
            "a share is at least 1"
        )
    );
    assert_eq!(
        rung_error("bread", &|rung| rung["want"]["share"] = json!(1001)),
        error(
            "classes[great].ladder.rungs[bread].want.share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        rung_error("capes", &|rung| rung["want"]["good"] = json!("gown")),
        error(
            "classes[great].ladder.rungs[capes].want.good",
            "there is no good `gown`"
        )
    );
    assert_eq!(
        rung_error("capes", &|rung| rung["want"]["quantity"] = json!(-1)),
        error(
            "classes[great].ladder.rungs[capes].want.quantity",
            "a quantity is at least 1, not -1"
        )
    );
    // A need may be given at more than one rung, as more bread for a household that can afford
    // it.
    check(&section(&rung_changed("baths", &|rung| {
        rung["want"] = json!({"kind": "need", "need": "bread-grain", "quantity": 300});
    })))
    .unwrap();
}

#[test]
fn a_rung_of_a_dwelling_or_a_dependant_is_one_the_class_has_and_is_given_once() {
    assert_eq!(
        rung_error("house", &|rung| rung["want"]["share"] = json!("room")),
        error(
            "classes[great].ladder.rungs[house].want",
            "the class does not seek the share `room` of a `hotel`"
        )
    );
    assert_eq!(
        rung_error("baths", &|rung| {
            rung["want"] = json!({"kind": "dwelling", "building_type": "hotel", "share": "house"});
        }),
        error(
            "classes[great].ladder.rungs[baths].want",
            "a lower rung of the ladder already spends on it"
        )
    );
    assert_eq!(
        rung_error("slaves", &|rung| rung["want"]["hire"] =
            json!("servant-by-year")),
        error(
            "classes[great].ladder.rungs[slaves].want",
            "a dependant is kept by a term of hire or by a bond, and not both"
        )
    );
    assert_eq!(
        rung_error("slaves", &|rung| rung["want"] =
            json!({"kind": "dependant"})),
        error(
            "classes[great].ladder.rungs[slaves].want",
            "a dependant is kept by a term of hire or by a bond, and not both"
        )
    );
    assert_eq!(
        rung_error("slaves", &|rung| rung["want"]["bond"] = json!("serfdom")),
        error(
            "classes[great].ladder.rungs[slaves].want.bond",
            "the class keeps no such dependant"
        )
    );
    assert_eq!(
        rung_error("slaves", &|rung| {
            rung["want"] = json!({"kind": "dependant", "hire": "page"});
        }),
        error(
            "classes[great].ladder.rungs[slaves].want.hire",
            "the class keeps no such dependant"
        )
    );
    assert_eq!(
        rung_error("slaves", &|rung| {
            rung["want"] = json!({"kind": "dependant", "hire": "servant-by-year"});
        }),
        error(
            "classes[great].ladder.rungs[slaves].want",
            "a lower rung of the ladder already spends on it"
        )
    );
}

#[test]
fn a_rung_that_buys_a_transition_names_one_prompted_by_a_purchase() {
    assert_eq!(
        rung_error("rank", &|rung| rung["want"]["transition"] =
            json!("knighthood")),
        error(
            "classes[great].ladder.rungs[rank].want.transition",
            "there is no transition `knighthood`"
        )
    );
    assert_eq!(
        rung_error("rank", &|rung| rung["want"]["transition"] =
            json!("knighted")),
        error(
            "classes[great].ladder.rungs[rank].want.transition",
            "`knighted` is not prompted by a purchase"
        )
    );
    let mut json = full();
    json["classes"][0]["statuses"] = json!(["noble"]);
    json["classes"][0]["tests"] = json!([{"statuses": ["noble"]}]);
    assert_eq!(
        error_of(&json),
        error(
            "classes[great].ladder.rungs[rank].want.transition",
            "`ennoblement` is from `commoner`, which no household of the class holds"
        )
    );
    let mut json = full();
    let rungs = json["classes"][0]["ladder"]["rungs"]
        .as_array_mut()
        .unwrap();
    rungs.push(json!({"id": "again", "want": {"kind": "purchase", "transition": "ennoblement"}}));
    assert_eq!(
        error_of(&json),
        error(
            "classes[great].ladder.rungs[again].want",
            "a lower rung of the ladder already spends on it"
        )
    );
    let mut json = full();
    json["classes"][0]["ladder"]["rungs"]
        .as_array_mut()
        .unwrap()
        .retain(|rung| rung["id"] != "rank");
    assert_eq!(
        error_of(&json),
        error(
            "transitions[ennoblement].prompt",
            "no rung of a ladder of wants purchases the transition"
        )
    );
}

#[test]
fn an_asset_rung_names_the_transitions_that_acquiring_the_asset_prompts() {
    let artisan = |change: &dyn Fn(&mut Value)| {
        let mut json = full();
        change(&mut json["classes"][1]["ladder"]["rungs"][3]["want"]);
        error_of(&json)
    };
    assert_eq!(
        artisan(&|want| want["amount"] = json!(0)),
        error(
            "classes[artisan].ladder.rungs[house].want.amount",
            "an amount is at least 1"
        )
    );
    assert_eq!(
        artisan(&|want| want["transitions"] = json!(["builder", "builder"])),
        error(
            "classes[artisan].ladder.rungs[house].want.transitions[1]",
            "`builder` is given twice"
        )
    );
    assert_eq!(
        artisan(&|want| want["transitions"] = json!(["founder"])),
        error(
            "classes[artisan].ladder.rungs[house].want.transitions[0]",
            "there is no transition `founder`"
        )
    );
    assert_eq!(
        artisan(&|want| want["asset"] = json!("land")),
        error(
            "classes[artisan].ladder.rungs[house].want.transitions[0]",
            "`builder` is not prompted by acquiring an asset of the kind"
        )
    );
    assert_eq!(
        artisan(&|want| {
            want.as_object_mut().unwrap().remove("transitions");
        }),
        error(
            "transitions[builder].prompt",
            "no asset rung of a ladder of wants names the transition"
        )
    );
}

#[test]
fn gifts_and_dues_are_sums_of_at_least_one() {
    assert_eq!(
        rung_error("alms", &|rung| rung["want"]["amount"] = json!(0)),
        error(
            "classes[great].ladder.rungs[alms].want.amount",
            "an amount is at least 1"
        )
    );
    assert_eq!(
        rung_error("confraternity", &|rung| rung["want"]["amount"] = json!(-5)),
        error(
            "classes[great].ladder.rungs[confraternity].want.amount",
            "an amount is at least 1"
        )
    );
    assert_eq!(
        rung_error("baths", &|rung| {
            rung["want"] = json!({"kind": "premium", "hire": "tutorship"});
        }),
        error(
            "classes[great].ladder.rungs[tutor].want",
            "a lower rung of the ladder already spends on it"
        )
    );
}

#[test]
fn a_rung_applies_on_declared_marks_and_is_obligatory_for_the_class_s_statuses_and_grades() {
    assert_eq!(
        rung_error("capes", &|rung| rung["marks"] =
            json!(["michaelmas", "michaelmas"])),
        error(
            "classes[great].ladder.rungs[capes].marks[1]",
            "`michaelmas` is given twice"
        )
    );
    assert_eq!(
        rung_error("capes", &|rung| rung["marks"] = json!(["lady-day"])),
        error(
            "classes[great].ladder.rungs[capes].marks[0]",
            "there is no mark `lady-day`"
        )
    );
    assert_eq!(
        rung_error("servants", &|rung| {
            rung["obligatory"] = json!([{"kind": "grade", "grade": "prelate"}, {"kind": "grade", "grade": "prelate"}]);
        }),
        error(
            "classes[great].ladder.rungs[servants].obligatory[1]",
            "it is given twice"
        )
    );
    assert_eq!(
        rung_error("servants", &|rung| {
            rung["obligatory"] = json!([{"kind": "grade", "grade": "abbot"}]);
        }),
        error(
            "classes[great].ladder.rungs[servants].obligatory[0].grade",
            "the class has no grade `abbot`"
        )
    );
    assert_eq!(
        rung_error("servants", &|rung| {
            rung["obligatory"] = json!([{"kind": "status", "status": "earl"}]);
        }),
        error(
            "classes[great].ladder.rungs[servants].obligatory[0].status",
            "there is no status `earl`"
        )
    );
}

#[test]
fn a_rung_prepares_for_a_competition_that_weighs_the_prepared() {
    assert_eq!(
        rung_error("tutor", &|rung| rung["prepares"] =
            json!(["examined", "examined"])),
        error(
            "classes[great].ladder.rungs[tutor].prepares[1]",
            "`examined` is given twice"
        )
    );
    assert_eq!(
        rung_error("tutor", &|rung| rung["prepares"] = json!(["viva"])),
        error(
            "classes[great].ladder.rungs[tutor].prepares[0]",
            "there is no transition `viva`"
        )
    );
    assert_eq!(
        rung_error("tutor", &|rung| rung["prepares"] = json!(["knighted"])),
        error(
            "classes[great].ladder.rungs[tutor].prepares[0]",
            "`knighted` is not a competition with a weight for the prepared"
        )
    );
    assert_eq!(
        rung_error("tutor", &|rung| {
            rung.as_object_mut().unwrap().remove("prepares");
        }),
        error(
            "transitions[examined].prompt.prepared",
            "no rung of a ladder of wants prepares for the competition"
        )
    );
    // A competition that weighs every entrant alike needs no rung to prepare for it.
    let mut json = rung_changed("tutor", &|rung| {
        rung.as_object_mut().unwrap().remove("prepares");
    });
    let transitions = json["transitions"].as_array_mut().unwrap();
    let examined = transitions
        .iter_mut()
        .find(|transition| transition["id"] == "examined")
        .unwrap();
    examined["prompt"]
        .as_object_mut()
        .unwrap()
        .remove("prepared");
    check(&section(&json)).unwrap();
}

#[test]
fn a_renewal_writes_off_the_goods_of_rungs_on_a_declared_mark() {
    let renewal =
        |value: Value| error_of(&ladder_changed(&|ladder| ladder["renewal"] = value.clone()));
    assert_eq!(
        renewal(json!({"mark": "lady-day", "rungs": ["capes"]})),
        error(
            "classes[great].ladder.renewal.mark",
            "there is no mark `lady-day`"
        )
    );
    assert_eq!(
        renewal(json!({"mark": "michaelmas", "rungs": []})),
        error("classes[great].ladder.renewal.rungs", "it names no rung")
    );
    assert_eq!(
        renewal(json!({"mark": "michaelmas", "rungs": ["capes", "capes"]})),
        error(
            "classes[great].ladder.renewal.rungs[1]",
            "`capes` is given twice"
        )
    );
    assert_eq!(
        renewal(json!({"mark": "michaelmas", "rungs": ["gowns"]})),
        error(
            "classes[great].ladder.renewal.rungs[0]",
            "the ladder has no rung `gowns`"
        )
    );
    assert_eq!(
        renewal(json!({"mark": "michaelmas", "rungs": ["alms"]})),
        error(
            "classes[great].ladder.renewal.rungs[0]",
            "`alms` is not a rung of a good, so there is nothing to renew"
        )
    );
    assert_eq!(
        renewal(json!({"mark": "michaelmas", "rungs": ["baths"]})),
        error(
            "classes[great].ladder.renewal.rungs[0]",
            "`bath` is a flow good, which is used the day it is taken"
        )
    );
}
