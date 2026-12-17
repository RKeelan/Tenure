use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with, with_more};
use crate::ruleset::levies::LeviesSection;

/// The fixture's files with `fields` merged into its distribution `id`, a field whose value is
/// null removed.
fn merged(id: &str, fields: &Value) -> BTreeMap<String, Value> {
    let mut files = fixture();
    let distribution = files.get_mut("levies.json").unwrap()["distributions"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|distribution| distribution["id"] == id)
        .unwrap();
    for (key, value) in fields.as_object().unwrap() {
        if value.is_null() {
            distribution.as_object_mut().unwrap().remove(key);
        } else {
            distribution[key] = value.clone();
        }
    }
    files
}

/// Loads the fixture with `fields` merged into the commune's dole of wheat from its granary.
fn dole(fields: Value) -> Result<(), String> {
    load(&merged("dole", &fields))
}

/// Loads the fixture with `fields` merged into the abbey's alms of money in Lent.
fn alms(fields: Value) -> Result<(), String> {
    load(&merged("lenten-alms", &fields))
}

fn failure(id: &str, field: &str, message: &str) -> Result<(), String> {
    Err(format!(
        "levies.json: distributions[{id}].{field}: {message}"
    ))
}

#[test]
fn a_distribution_reads_and_writes_every_field() {
    let json = json!({"distributions": [
        {
            "id": "frumentatio",
            "actor_kind": "city",
            "gives": {"kind": "good", "good": "wheat"},
            "quantity": 33000,
            "per": "person",
            "child": {"below": 10, "share": 500},
            "collection": [{"kind": "mark", "mark": "kalends"}],
            "price": {"money": 1, "per": 2},
            "eligible": {
                "statuses": ["citizen"],
                "sex": "male",
                "age": {"at_least": 10},
                "residents": true,
                "classes": ["plebs"],
                "no_earner": true,
                "excluded": ["senators"],
            },
            "form": {"kind": "list", "cap": 200_000, "vacancy": "lot", "transferable": true},
            "open": {"kind": "occasion", "occasion": {"kind": "chance", "chance": 10}},
            "facility": {"establishment_kind": "porticus", "catchment": 5000},
        },
        {
            "id": "bread",
            "actor_kind": "city",
            "gives": {"kind": "need", "need": "bread-grain"},
            "quantity": 1000,
            "per": "household",
            "collection": [{"kind": "mark", "mark": "sunday"}],
            "form": {"kind": "open"},
            "open": {"kind": "marks", "marks": ["sunday"]},
            "facility": {"establishment_kind": "bakery"},
        },
        {
            "id": "congiarium",
            "actor_kind": "city",
            "gives": {"kind": "money"},
            "quantity": 300,
            "per": "household",
            "collection": [{"kind": "mark", "mark": "triumph"}],
            "form": {"kind": "budget", "money": 1000},
            "open": {"kind": "switch", "on": {"switch": "dearth", "values": ["declared"]}},
            "facility": {"establishment_kind": "porticus"},
        },
    ]});
    let section: LeviesSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    let get = |id: &str| section.distributions.get(id).unwrap();
    assert!(get("frumentatio").from_stock());
    assert!(get("bread").from_stock());
    assert!(!get("congiarium").from_stock());
    let list: DistributionForm =
        serde_json::from_value(json!({"kind": "list", "cap": 1, "vacancy": "household"})).unwrap();
    assert_eq!(
        list,
        DistributionForm::List {
            cap: Number::new(1),
            vacancy: Vacancy::Household,
            transferable: false
        }
    );
}

#[test]
fn what_is_given_and_how_much_are_checked() {
    let refused = |field: &str, message: &str| failure("dole", field, message);
    assert_eq!(
        dole(json!({"actor_kind": "nowhere"})),
        refused("actor_kind", "there is no kind of actor `nowhere`")
    );
    let gives = |gives: Value| dole(json!({"gives": gives}));
    assert_eq!(
        gives(json!({"kind": "good", "good": "nowhere"})),
        refused("gives.good", "there is no good `nowhere`")
    );
    assert_eq!(
        gives(json!({"kind": "good", "good": "well-water"})),
        refused(
            "gives.good",
            "`well-water` is a flow good, which is used where it is drawn"
        )
    );
    assert_eq!(
        gives(json!({"kind": "good", "good": "silver"})),
        refused(
            "gives.good",
            "`silver` is the money good, which a grant of money gives"
        )
    );
    assert_eq!(
        gives(json!({"kind": "need", "need": "nowhere"})),
        refused("gives.need", "there is no need `nowhere`")
    );
    assert_eq!(
        dole(json!({"quantity": 0})),
        refused("quantity", "an amount is at least 1")
    );
    assert_eq!(
        dole(json!({"per": "household"})),
        refused(
            "child",
            "the distribution is to each household, so no child receives a share of its own"
        )
    );
    assert_eq!(
        dole(json!({"child": {"below": 0, "share": 500}})),
        refused("child.below", "an age is at least 1")
    );
    assert_eq!(
        dole(json!({"child": {"below": 12, "share": 1000}})),
        refused(
            "child.share",
            "1000 is too large for a share, which is at most 999"
        )
    );
}

#[test]
fn the_collection_and_the_price_are_checked() {
    let refused = |field: &str, message: &str| failure("dole", field, message);
    assert_eq!(
        dole(json!({"collection": []})),
        refused(
            "collection",
            "it gives no day of collection, so nothing is collected"
        )
    );
    assert_eq!(
        dole(json!({"collection": [{"kind": "mark", "mark": "nowhere"}]})),
        refused("collection[0].mark", "there is no mark `nowhere`")
    );
    assert_eq!(
        dole(json!({"collection": [
            {"kind": "mark", "mark": "sunday"}, {"kind": "mark", "mark": "sunday"},
        ]})),
        refused("collection[1]", "the date is already given")
    );
    assert_eq!(
        dole(json!({"price": {"money": 0}})),
        refused(
            "price.money",
            "0 is not a price, which is at least 1 base unit"
        )
    );
    assert_eq!(
        alms(json!({"price": {"money": 1}})),
        failure(
            "lenten-alms",
            "price",
            "only a good is given at a price, and the distribution gives none"
        )
    );
}

#[test]
fn eligibility_is_checked() {
    let refused = |field: &str, message: &str| failure("dole", field, message);
    let eligible = |eligible: Value| dole(json!({"eligible": eligible}));
    assert_eq!(
        eligible(json!({})),
        refused(
            "eligible",
            "it gives no condition, so it is the same as giving none"
        )
    );
    assert_eq!(
        eligible(json!({"statuses": ["burgess", "burgess"]})),
        refused("eligible.statuses[1]", "`burgess` is given twice")
    );
    assert_eq!(
        eligible(json!({"statuses": ["nowhere"]})),
        refused("eligible.statuses[0]", "there is no status `nowhere`")
    );
    assert_eq!(
        eligible(json!({"age": {}})),
        refused("eligible.age", "it gives no bound")
    );
    assert_eq!(eligible(json!({"sex": "female"})), Ok(()));
    assert_eq!(
        dole(json!({"per": "household", "child": null, "eligible": {"sex": "female"}})),
        refused(
            "eligible.sex",
            "a household has no sex or age, so only a distribution to each person tests them"
        )
    );
    assert_eq!(
        dole(json!({"per": "household", "child": null, "eligible": {"age": {"below": 60}}})),
        refused(
            "eligible.age",
            "a household has no sex or age, so only a distribution to each person tests them"
        )
    );
    assert_eq!(
        eligible(json!({"classes": ["nowhere"]})),
        refused("eligible.classes[0]", "there is no class `nowhere`")
    );
    assert_eq!(
        eligible(json!({"excluded": ["nowhere"]})),
        refused("eligible.excluded[0]", "there is no class `nowhere`")
    );
    assert_eq!(
        eligible(json!({"classes": ["poor"], "excluded": ["poor"]})),
        refused(
            "eligible.excluded[0]",
            "`poor` is an eligible class, so it is not also excluded"
        )
    );
}

#[test]
fn the_form_and_the_opening_are_checked() {
    let refused = |field: &str, message: &str| failure("dole", field, message);
    assert_eq!(
        dole(json!({"form": {"kind": "list", "cap": 0, "vacancy": "lot"}})),
        refused("form.cap", "a number of places is at least 1")
    );
    assert_eq!(
        alms(json!({"form": {"kind": "budget", "money": 1}})),
        failure(
            "lenten-alms",
            "form.kind",
            "a budget buys a good, and the distribution gives none"
        )
    );
    assert_eq!(
        dole(json!({"form": {"kind": "budget", "money": 0}})),
        refused("form.money", "a budget is at least 1, not 0")
    );
    let open = |open: Value| dole(json!({"open": open}));
    assert_eq!(
        open(json!({"kind": "marks", "marks": []})),
        refused("open.marks", "it gives no mark")
    );
    assert_eq!(
        open(json!({"kind": "marks", "marks": ["sunday", "sunday"]})),
        refused("open.marks[1]", "`sunday` is given twice")
    );
    assert_eq!(
        open(json!({"kind": "marks", "marks": ["nowhere"]})),
        refused("open.marks[0]", "there is no mark `nowhere`")
    );
    assert_eq!(
        open(json!({"kind": "occasion", "occasion": {"kind": "chance", "chance": 1000}})),
        refused(
            "open.occasion.chance",
            "1000 is too large for a chance, which is at most 999"
        )
    );
    assert_eq!(
        open(json!({"kind": "occasion", "occasion": {"kind": "deficit"}})),
        refused(
            "open.occasion.kind",
            "a fund's deficit rule draws money in, and a distribution gives it out"
        )
    );
    assert_eq!(
        open(json!({"kind": "occasion", "occasion": {"kind": "scenario", "event": "famine"}})),
        Ok(())
    );
    assert_eq!(
        open(json!({"kind": "switch", "on": {"switch": "nowhere", "values": ["on"]}})),
        refused("open.on.switch", "there is no switch `nowhere`")
    );
    assert_eq!(dole(json!({"open": null})), Ok(()));
}

#[test]
fn the_facility_and_the_supply_are_checked() {
    let refused = |field: &str, message: &str| failure("dole", field, message);
    assert_eq!(
        dole(json!({"facility": {"establishment_kind": "nowhere"}})),
        refused(
            "facility.establishment_kind",
            "there is no kind of establishment `nowhere`"
        )
    );
    assert_eq!(
        dole(json!({"facility": {"establishment_kind": "market", "catchment": 0}})),
        refused("facility.catchment", "a distance is at least 1")
    );
    // The granary's rule sells on the market, so nothing supplies the dole.
    assert_eq!(
        with(
            "markets.json",
            "/stockholding/rules/2/channel",
            json!({"kind": "market"})
        ),
        refused(
            "form",
            "the distribution gives goods from stock, and no stockholding rule of a fund of \
             `commune` lets stock go to it"
        )
    );
    // A rule whose owner is mistyped is reported in markets.json, not as a dole without a supply.
    assert_eq!(
        with(
            "markets.json",
            "/stockholding/rules/2/owner/fund",
            json!("nowhere")
        ),
        Err(
            "markets.json: stockholding.rules[town-granary].channel.default.consignment: the \
             consignment `granary-to-rouen` moves the goods of the fund `granary` of the actors of \
             the kind `commune`, so the rule's owner is that kind of fund"
                .to_owned()
        )
    );
    assert_eq!(
        with(
            "actors.json",
            "/actors/3/funds/0/charges/1/purpose",
            json!({"kind": "gifts"})
        ),
        failure(
            "lenten-alms",
            "form",
            "the distribution gives money or buys the good, and no charge of a fund of `abbey` \
             pays for it"
        )
    );
}

#[test]
fn the_distributions_of_funds_are_resolved() {
    let charge = |distribution: &str| {
        with_more(
            "actors.json",
            "/actors/3/funds/0/charges",
            json!({"id": "more", "amount": {"kind": "fixed", "money": 1}, "purpose": {"kind": "distribution", "distribution": distribution}}),
        )
    };
    let refused = |message: &str| {
        Err(format!(
            "actors.json: actors[abbey].funds[cellarer].charges[more].purpose.distribution: \
             {message}"
        ))
    };
    assert_eq!(
        charge("nowhere"),
        refused("there is no distribution `nowhere`")
    );
    assert_eq!(
        charge("dole"),
        refused(
            "`dole` is not given by actors of the kind `abbey`, so none of their funds pays for it"
        )
    );
    assert_eq!(
        with_more(
            "actors.json",
            "/actors/5/funds/0/charges",
            json!({"id": "dole", "amount": {"kind": "fixed", "money": 1}, "purpose": {"kind": "distribution", "distribution": "dole"}}),
        ),
        Err(
            "actors.json: actors[commune].funds[chamber].charges[dole].purpose.distribution: \
             `dole` gives goods from stock, so no charge pays for it"
                .to_owned()
        )
    );
}

#[test]
fn the_distributions_of_stockholding_rules_are_resolved() {
    // The rule names another distribution.
    let channel = |distribution: &str| {
        let mut files = fixture();
        files.get_mut("markets.json").unwrap()["stockholding"]["rules"][2]["channel"]["values"]["declared"]
            ["distribution"] = json!(distribution);
        load(&files)
    };
    let refused = |message: &str| {
        Err(format!(
            "markets.json: stockholding.rules[town-granary].channel.values.declared.distribution: \
             {message}"
        ))
    };
    assert_eq!(
        channel("nowhere"),
        refused("there is no distribution `nowhere`")
    );
    assert_eq!(
        channel("lenten-alms"),
        refused(
            "`lenten-alms` is given by actors of the kind `abbey`, and the rule's owner is not a \
             fund of theirs"
        )
    );
    // The dole of the goods of a need is supplied by the rule, which lets wheat go.
    assert_eq!(
        dole(json!({"gives": {"kind": "need", "need": "bread-grain"}, "price": null})),
        refused("`dole` does not give the good or need that the rule lets go")
    );
    // A dole bought with a budget is paid for by a charge of the commune's chamber.
    let mut files = merged("dole", &json!({"form": {"kind": "budget", "money": 100}}));
    files.get_mut("actors.json").unwrap()["actors"][5]["funds"][0]["charges"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "dole", "amount": {"kind": "fixed", "money": 1}, "purpose": {"kind": "distribution", "distribution": "dole"}}));
    assert_eq!(
        load(&files),
        refused("`dole` gives money or buys the good, so no stock goes to it")
    );
}
