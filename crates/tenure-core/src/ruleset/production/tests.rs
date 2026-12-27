use serde_json::{Value, json};

use super::*;

pub(super) fn calendar() -> Calendar {
    serde_json::from_value(json!({
        "year": {"kind": "modern"},
        "marks": [
            {"id": "winter", "date": {"kind": "date", "month": 12, "day": 1}},
            {
                "id": "summer",
                "date": {
                    "kind": "range",
                    "from": {"kind": "date", "month": 6, "day": 1},
                    "to": {"kind": "date", "month": 8, "day": 31},
                },
            },
            {"id": "sunday", "date": {"kind": "cycle-day", "cycle": "week", "day": 1}},
            {
                "id": "fair",
                "date": {"kind": "date", "month": 9, "day": 1},
                "when": {"switch": "dearth", "values": ["normal"]},
            },
            {"id": "market-day", "date": {"kind": "date", "month": 9, "day": 2}, "settlement_kinds": ["town"]},
            {"id": "after-fair", "date": {"kind": "offset", "from": {"kind": "mark", "mark": "fair"}, "days": 1}},
            {"id": "hiring-day", "date": {"kind": "slot"}},
            {"id": "hiring-again", "date": {"kind": "mark", "mark": "hiring-day"}},
            {"id": "wake", "date": {"kind": "slot", "default": {"kind": "date", "month": 6, "day": 24}}},
        ],
        "cycles": [{"id": "week", "length": 7, "epoch": {"year": 1970, "month": 1, "day": 4}}],
    }))
    .unwrap()
}

pub(super) fn switches() -> Switches {
    serde_json::from_value(json!([
        {"id": "dearth", "values": ["normal", "short", "famine"], "default": "normal", "set_by": ["command"]},
    ]))
    .unwrap()
}

pub(super) fn goods() -> GoodsSection {
    serde_json::from_value(json!({
        "goods": [
            {"id": "wheat", "unit": "kilogram", "mass": 1000},
            {"id": "flour", "unit": "kilogram", "mass": 1000},
            {"id": "bran", "unit": "kilogram", "mass": 1000},
            {"id": "rice", "unit": "kilogram", "mass": 1000},
            {"id": "sake", "unit": "litre", "mass": 1100},
            {"id": "stone", "unit": "cubic-metre", "mass": 2_600_000},
            {"id": "night-soil", "unit": "kilogram", "mass": 1000},
            {"id": "firewood", "unit": "kilogram", "mass": 2000},
            {"id": "ox", "unit": {"count": "head"}, "mass": 500_000, "capital": true},
            {"id": "quern", "unit": {"count": "piece"}, "mass": 30_000, "capital": true},
            {"id": "silver", "unit": "kilogram", "mass": 1000},
            {"id": "bath", "unit": {"count": "attendance"}, "flow": {}},
            {"id": "straw", "unit": "kilogram", "mass": 4000},
            {"id": "sheep", "unit": {"count": "head"}, "mass": 40_000, "livestock": {"fodder": {"need": "fodder", "per_day": 1500}}},
            {"id": "wool", "unit": "kilogram", "mass": 2000},
            {"id": "pig", "unit": {"count": "head"}, "mass": 30_000, "livestock": {"fodder": {"need": "fodder", "per_day": 1000}}},
        ],
    }))
    .unwrap()
}

/// The section with every field, written as it serialises.
pub(super) fn full() -> Value {
    json!({
        "recipes": [
            {
                "id": "mill-wheat",
                "venue": {"kind": "establishment", "establishment_kind": "water-mill"},
                "custom": true,
                "inputs": [{"good": "wheat", "quantity": 100_000}],
                "labour": [{"occupation": "miller", "minutes": 60}],
                "outputs": [{"good": "flour", "quantity": 80_000}, {"good": "bran", "quantity": 18_000}],
            },
            {
                "id": "grind-at-home",
                "venue": {"kind": "household"},
                "inputs": [{"good": "wheat", "quantity": 1000}],
                "capital": [{"good": "quern", "quantity": 1, "hire": {"money": 1, "per": 2}}],
                "labour": [{"groups": ["woman"], "minutes": {"value": 12, "note": "a kilogram an hour at the quern, less rests"}}],
                "outputs": [{"good": "flour", "quantity": 850}],
            },
            {
                "id": "brew-sake",
                "when": {"switch": "dearth", "values": ["normal", "short"]},
                "venue": {"kind": "establishment", "establishment_kind": "brewery"},
                "inputs": [{"good": "rice", "quantity": 100_000}],
                "labour": [{"occupation": "brewer", "minutes": 600}, {"occupation": "labourer", "minutes": 1200}],
                "outputs": [{"good": "sake", "quantity": 150_000}],
                "season": "winter",
            },
            {
                "id": "quarry-stone",
                "venue": {"kind": "site", "site_kind": "quarry", "capacity": 40},
                "capital": [{"good": "ox", "quantity": 2}],
                "labour": [{"occupation": "quarryman", "minutes": 480}],
                "outputs": [{"good": "stone", "quantity": 1000}],
            },
            {
                "id": "spin",
                "venue": {"kind": "rural-unit"},
                "inputs": [{"good": "firewood", "quantity": 1000}],
                "labour": [{"groups": ["girl"], "minutes": 30}],
                "outputs": [{"good": "bran", "quantity": 1}],
            },
            {
                "id": "night-soil",
                "venue": {"kind": "household"},
                "per_head": true,
                "outputs": [{"good": "night-soil", "quantity": 1200}],
            },
            {
                "id": "heat-bath",
                "venue": {"kind": "establishment", "establishment_kind": "bathhouse"},
                "inputs": [{"good": "firewood", "quantity": 50_000}],
                "labour": [{"occupation": "bath-keeper", "minutes": 480}],
                "outputs": [{"good": "bath", "quantity": 200}],
            },
            {
                "id": "strike-coin",
                "venue": {"kind": "establishment", "establishment_kind": "mint"},
                "inputs": [{"good": "silver", "quantity": 1000}],
                "labour": [{"occupation": "moneyer", "minutes": 240}],
            },
            {
                "id": "brew-shochu",
                "venue": {"kind": "establishment", "establishment_kind": "brewery"},
                "inputs": [{"good": "rice", "quantity": 100_000}],
                "labour": [{"occupation": "brewer", "minutes": 900}],
                "outputs": [{"good": "sake", "quantity": 40_000}],
            },
        ],
        "cuts": [
            {
                "id": "brewing-in-dearth",
                "when": {"switch": "dearth", "values": ["short", "famine"]},
                "recipes": ["brew-sake", "brew-shochu"],
                "good": "rice",
                "quantity": {"switch": "dearth", "values": {"short": {"value": 2_000_000, "note": "a third of the licensed rice"}}, "default": 1_000_000},
            },
            {
                "id": "sake-in-famine",
                "when": {"switch": "dearth", "values": ["famine"]},
                "recipes": ["brew-sake"],
                "good": "rice",
                "quantity": 0,
            },
        ],
        "crops": [
            {
                "id": "wheat",
                "when": {"switch": "dearth", "values": ["normal", "short"]},
                "land_kind": "arable",
                "group": "grain",
                "seed": {"good": "wheat", "quantity": 180_000},
                "outputs": [{"good": "wheat", "quantity": 900_000}, {"good": "straw", "quantity": 1_500_000}],
                "grades": [{"grade": "good", "factor": 1200}, {"grade": "poor", "factor": {"value": 700, "note": "thin soil"}}],
                "sowing": {"kind": "date", "month": 10, "day": 15},
                "harvest": {
                    "kind": "range",
                    "from": {"kind": "date", "month": 7, "day": 20},
                    "to": {"kind": "date", "month": 8, "day": 20},
                },
                "tasks": [
                    {
                        "id": "plough",
                        "dates": {
                            "kind": "range",
                            "from": {"kind": "date", "month": 9, "day": 15},
                            "to": {"kind": "date", "month": 10, "day": 31},
                        },
                        "labour": [{"groups": ["man"], "minutes": 1800}],
                        "capital": [{"good": "ox", "quantity": 2, "hectares": 12, "hire": {"money": 3, "per": 2}}],
                    },
                    {
                        "id": "reap",
                        "dates": {"kind": "anchor", "anchor": {"harvest-start": "wheat"}},
                        "labour": [{"groups": ["man"], "minutes": 3000}, {"groups": ["woman"], "minutes": 1200}],
                    },
                ],
                "inputs": [{
                    "good": "night-soil",
                    "levels": [{"quantity": 1_000_000, "factor": 1100}, {"quantity": 2_000_000, "factor": 1180}],
                }],
                "second_crop": true,
            },
            {
                "id": "rice",
                "land_kind": "paddy",
                "group": "rice",
                "seed": {"good": "rice", "quantity": 40_000},
                "outputs": [{"good": "rice", "quantity": 2_000_000}],
                "sowing": {"kind": "mark", "mark": "summer"},
                "harvest": {"kind": "offset", "from": {"kind": "anchor", "anchor": {"harvest-end": "wheat"}}, "days": 30},
                "tasks": [{"id": "transplant", "dates": {"kind": "mark", "mark": "summer"}, "labour": [{"groups": ["woman"], "minutes": 9000}]}],
                "water": {"seasons": [{"mark": "summer", "per_day": 60_000}], "loss": 800},
            },
            {
                "id": "coppice",
                "land_kind": "woodland",
                "group": "grain",
                "outputs": [{"good": "firewood", "quantity": 5_000_000}],
                "harvest": {"kind": "mark", "mark": "winter"},
                "tasks": [{"id": "cut", "dates": {"kind": "mark", "mark": "winter"}, "labour": [{"groups": ["man"], "minutes": 6000}]}],
                "years_to_bearing": 7,
            },
            {
                "id": "beans",
                "land_kind": "arable",
                "group": "grain",
                "outputs": [{"good": "straw", "quantity": 500_000}],
                "sowing": {"kind": "date", "month": 8, "day": 25},
                "harvest": {"kind": "date", "month": 11, "day": 1},
                "tasks": [{"id": "sow", "dates": {"kind": "date", "month": 8, "day": 25}, "labour": [{"groups": ["man"], "minutes": 600}]}],
                "second_crop": true,
            },
        ],
        "herds": [{
            "id": "flock",
            "when": {"switch": "dearth", "values": ["normal"]},
            "land_kind": "pasture",
            "livestock": "sheep",
            "stocking": {"head": 3, "hectares": 1},
            "outputs": [{"good": "wool", "quantity": 12_000}, {"good": "sheep", "quantity": 8}],
            "labour": [{"groups": ["boy"], "minutes": 9000}],
            "per": 10,
            "grazing": "summer",
        }],
        "harvest_variation": {
            "regions": [{"id": "home"}, {"id": "far"}],
            "groups": [
                {"id": "grain", "variation": {"value": 250, "source": "an estimate"}, "floor": 200, "persistence": 150},
                {"id": "rice", "variation": 150, "floor": 300},
            ],
            "distance": [{"km": 50, "correlation": 800}, {"km": 200, "correlation": 400}],
            "shared_source": 900,
            "between_regions": [{"regions": ["home", "far"], "correlation": 200}],
            "between_groups": [{"groups": ["grain", "rice"], "correlation": 400}],
            "events": [
                {"id": "frost", "chance": 50, "season": "winter", "regions": ["home"], "land_kinds": ["arable"], "groups": ["grain"], "loss": 300},
                {"id": "wet-harvest", "chance": 150, "season": "summer", "loss": 0},
            ],
            "sources": [{"source": "river", "variation": 200, "floor": 300, "persistence": 100, "region": "home", "correlation": 900}],
            "known": 30,
        },
        "land_use": {
            "kinds": [
                {
                    "id": "arable",
                    "courses": [
                        {"kind": "crop", "crop": "wheat", "share": 500, "second_crop": {"crop": "beans", "share": 300}},
                        {"kind": "fallow", "share": {"value": 300, "note": "a third in fallow"}},
                        {"kind": "grazing", "share": 200},
                    ],
                    "rotate": true,
                    "condition": {"fall": 100, "fallow": 100, "flood": 50, "floor": 333, "crops": [{"crop": "wheat", "least": 600}]},
                },
                {
                    "id": "paddy",
                    "courses": [{"kind": "crop", "crop": "rice", "share": 1000}],
                    "depends_on": {"kind": "work", "work_kind": "dyke", "reverts_to": "marsh"},
                },
                {"id": "marsh"},
                {"id": "woodland", "courses": [{"kind": "crop", "crop": "coppice", "share": 1000}]},
                {
                    "id": "pasture",
                    "courses": [{"kind": "grazing", "share": 1000}],
                    "depends_on": {"kind": "water", "source": "river", "reverts_to": "marsh"},
                },
                {"id": "hillside", "site": {"site_kind": "quarry", "hectares": 20}},
            ],
            "grades": [{"id": "good"}, {"id": "poor"}],
            "conversions": [
                {
                    "id": "enclose",
                    "when": {"switch": "dearth", "values": ["normal"]},
                    "from": "arable",
                    "to": "pasture",
                    "labour": [{"groups": ["man"], "minutes": 600}],
                    "materials": [{"good": "firewood", "quantity": 100_000}],
                    "holder_share": 750,
                    "ends": ["stubble-grazing"],
                },
                {"id": "plant-coppice", "from": "arable", "to": "woodland", "labour": [{"groups": ["man"], "minutes": 3000}], "years": 7},
                {
                    "id": "drain-marsh",
                    "from": "marsh",
                    "to": "paddy",
                    "labour": [{"groups": ["man"], "minutes": 30_000}],
                    "years": 2,
                    "work_kind": "dyke",
                    "water": {"source": "river", "share": 5},
                },
            ],
            "plan": {"kind": "responsive", "share": 100},
        },
        "common_rights": [
            {
                "id": "stubble-grazing",
                "when": {"switch": "dearth", "values": ["normal", "short"]},
                "land_kind": "arable",
                "holders": {"kind": "households"},
                "season": "summer",
                "takes": {"kind": "grazing", "livestock": "sheep", "head": 2, "hectares": 1},
                "due": {"price": {"money": 1, "per": 2}, "payee": {"actor_kind": "manor", "fund": "rents"}},
                "reserve": true,
                "paid": true,
            },
            {
                "id": "stone-getting",
                "land_kind": "hillside",
                "holders": {"kind": "members", "actor_kind": "village"},
                "takes": {"kind": "good", "good": "stone", "quantity": 1000},
            },
        ],
    })
}

pub(super) fn section(json: &Value) -> ProductionSection {
    serde_json::from_value(json.clone()).unwrap()
}

pub(super) fn check(json: &Value) -> Result<(), FieldError> {
    section(json).validate(&goods(), &calendar(), &switches())
}

/// The error from checking the section `json`.
pub(super) fn error_of(json: &Value) -> FieldError {
    check(json).expect_err("the section is refused")
}

pub(super) fn error(field: &str, message: &str) -> FieldError {
    FieldError::new(field, message)
}

#[test]
fn a_section_with_every_field_is_read_and_written_back() {
    let json = full();
    let production = section(&json);
    production
        .validate(&goods(), &calendar(), &switches())
        .unwrap();
    assert_eq!(serde_json::to_value(&production).unwrap(), json);
    let mill = production.recipes.get("mill-wheat").unwrap();
    assert!(mill.custom && !mill.per_head);
    assert_eq!(mill.outputs[1].quantity.get(), Quantity(18_000));
    let quarry = production.recipes.get("quarry-stone").unwrap();
    let Venue::Site { capacity, .. } = &quarry.venue else {
        panic!("a quarry is a site");
    };
    assert_eq!(capacity.get(), 40);
    let cut = production.cuts.get("brewing-in-dearth").unwrap();
    assert_eq!(
        cut.quantity.get("famine").unwrap().get(),
        Quantity(1_000_000)
    );
    assert_eq!(
        production
            .recipe(&cut.recipes[0], "recipe")
            .unwrap()
            .season
            .as_ref()
            .unwrap()
            .as_str(),
        "winter"
    );
    assert_eq!(
        production
            .recipe(&Id::new("bake").unwrap(), "recipe")
            .unwrap_err(),
        error("recipe", "there is no recipe `bake`")
    );
}

#[test]
fn only_the_recipes_are_required() {
    let json = json!({"recipes": []});
    let production = section(&json);
    production
        .validate(&goods(), &calendar(), &switches())
        .unwrap();
    assert_eq!(serde_json::to_value(&production).unwrap(), json);
    assert!(serde_json::from_value::<ProductionSection>(json!({})).is_err());
}

#[test]
fn a_recipe_may_be_worked_only_under_some_values_of_a_switch() {
    let mut json = full();
    json["recipes"][2]["when"] = json!({"switch": "drought", "values": ["declared"]});
    assert_eq!(
        error_of(&json),
        error(
            "recipes[brew-sake].when.switch",
            "there is no switch `drought`"
        )
    );
}

#[test]
fn a_venue_is_one_of_four_kinds() {
    for venue in [
        json!({"kind": "household", "establishment_kind": "mill"}),
        json!({"kind": "site", "site_kind": "quarry"}),
        json!({"kind": "field"}),
    ] {
        assert!(serde_json::from_value::<Venue>(venue).is_err());
    }
    let mut json = full();
    json["recipes"][3]["venue"]["capacity"] = json!(0);
    assert_eq!(
        error_of(&json),
        error(
            "recipes[quarry-stone].venue.capacity",
            "a site's capacity is at least 1"
        )
    );
}

#[test]
fn a_recipe_for_each_member_of_a_household_needs_nothing_and_makes_something() {
    let per_head = |change: &dyn Fn(&mut Value)| {
        let mut json = full();
        change(&mut json["recipes"][5]);
        error_of(&json)
    };
    assert_eq!(
        per_head(&|recipe| recipe["venue"] = json!({"kind": "rural-unit"})),
        error(
            "recipes[night-soil].per_head",
            "only a household works a recipe for each member each day"
        )
    );
    assert_eq!(
        per_head(&|recipe| recipe["custom"] = json!(true)),
        error(
            "recipes[night-soil].custom",
            "a recipe for each member of a household is not worked on a customer's goods"
        )
    );
    let needs_nothing = "a recipe for each member of a household needs no input, capital or labour";
    assert_eq!(
        per_head(&|recipe| recipe["inputs"] = json!([{"good": "wheat", "quantity": 1}])),
        error("recipes[night-soil].inputs", needs_nothing)
    );
    assert_eq!(
        per_head(&|recipe| recipe["capital"] = json!([{"good": "quern", "quantity": 1}])),
        error("recipes[night-soil].capital", needs_nothing)
    );
    assert_eq!(
        per_head(&|recipe| recipe["labour"] = json!([{"groups": ["man"], "minutes": 1}])),
        error("recipes[night-soil].labour", needs_nothing)
    );
    assert_eq!(
        per_head(&|recipe| recipe["outputs"] = json!([])),
        error(
            "recipes[night-soil].outputs",
            "a recipe for each member of a household makes something"
        )
    );
}

#[test]
fn only_an_establishment_works_a_customers_goods() {
    let mut json = full();
    json["recipes"][1]["custom"] = json!(true);
    assert_eq!(
        error_of(&json),
        error(
            "recipes[grind-at-home].custom",
            "only an establishment works a recipe on a customer's goods"
        )
    );
    let mut json = full();
    json["recipes"][0]["inputs"] = json!([]);
    assert_eq!(
        error_of(&json),
        error(
            "recipes[mill-wheat].inputs",
            "a recipe worked on a customer's goods has an input, which the customer brings"
        )
    );
}

#[test]
fn a_site_needs_only_labour() {
    let mut json = full();
    json["recipes"][3]["inputs"] = json!([{"good": "firewood", "quantity": 1000}]);
    assert_eq!(
        error_of(&json),
        error(
            "recipes[quarry-stone].inputs",
            "a site's output needs only labour, so its recipe consumes no input"
        )
    );
    let mut json = full();
    json["recipes"][3]["labour"] = json!([]);
    assert_eq!(
        error_of(&json),
        error(
            "recipes[quarry-stone].labour",
            "the recipe has neither input nor labour, so it would make its outputs from nothing"
        )
    );
}

#[test]
fn inputs_and_outputs_are_declared_goods_each_given_once() {
    let recipe = |field: &str, amounts: Value| {
        let mut json = full();
        json["recipes"][0][field] = amounts;
        error_of(&json)
    };
    assert_eq!(
        recipe("inputs", json!([{"good": "barley", "quantity": 1}])),
        error(
            "recipes[mill-wheat].inputs[0].good",
            "there is no good `barley`"
        )
    );
    assert_eq!(
        recipe(
            "inputs",
            json!([{"good": "wheat", "quantity": 1}, {"good": "wheat", "quantity": 2}])
        ),
        error(
            "recipes[mill-wheat].inputs[1].good",
            "`wheat` is given twice"
        )
    );
    assert_eq!(
        recipe("inputs", json!([{"good": "wheat", "quantity": 0}])),
        error(
            "recipes[mill-wheat].inputs[0].quantity",
            "an input is at least 1, not 0"
        )
    );
    assert_eq!(
        recipe("outputs", json!([{"good": "flour", "quantity": -5}])),
        error(
            "recipes[mill-wheat].outputs[0].quantity",
            "an output is at least 1, not -5"
        )
    );
}

#[test]
fn capital_is_a_good_that_can_serve_as_capital() {
    let capital = |capital: Value| {
        let mut json = full();
        json["recipes"][1]["capital"] = capital;
        error_of(&json)
    };
    assert_eq!(
        capital(json!([{"good": "plough", "quantity": 1}])),
        error(
            "recipes[grind-at-home].capital[0].good",
            "there is no good `plough`"
        )
    );
    assert_eq!(
        capital(json!([{"good": "wheat", "quantity": 1}])),
        error(
            "recipes[grind-at-home].capital[0].good",
            "`wheat` cannot serve as capital"
        )
    );
    assert_eq!(
        capital(json!([{"good": "quern", "quantity": 1}, {"good": "quern", "quantity": 1}])),
        error(
            "recipes[grind-at-home].capital[1].good",
            "`quern` is given twice"
        )
    );
    assert_eq!(
        capital(json!([{"good": "quern", "quantity": 0}])),
        error(
            "recipes[grind-at-home].capital[0].quantity",
            "the capital a batch uses is at least 1, not 0"
        )
    );
    assert_eq!(
        capital(json!([{"good": "quern", "quantity": 1, "hire": {"money": 1, "per": 0}}])),
        error(
            "recipes[grind-at-home].capital[0].hire.per",
            "a price is for at least 1 unit of the good"
        )
    );
}

#[test]
fn labour_is_by_occupation_or_by_labour_group_as_the_venue_works() {
    let labour = |at: usize, labour: Value| {
        let mut json = full();
        json["recipes"][at]["labour"] = labour;
        error_of(&json)
    };
    let exactly_one =
        "labour is stated for an occupation or for labour groups, exactly one of the two";
    assert_eq!(
        labour(0, json!([{"minutes": 60}])),
        error("recipes[mill-wheat].labour[0]", exactly_one)
    );
    assert_eq!(
        labour(
            0,
            json!([{"occupation": "miller", "groups": ["man"], "minutes": 60}])
        ),
        error("recipes[mill-wheat].labour[0]", exactly_one)
    );
    assert_eq!(
        labour(1, json!([{"occupation": "miller", "minutes": 60}])),
        error(
            "recipes[grind-at-home].labour[0].occupation",
            "a household or a rural unit works by labour group, not by occupation"
        )
    );
    assert_eq!(
        labour(3, json!([{"groups": ["man"], "minutes": 60}])),
        error(
            "recipes[quarry-stone].labour[0].groups",
            "an establishment or a site works by occupation, not by labour group"
        )
    );
    assert_eq!(
        labour(
            1,
            json!([{"groups": ["woman"], "minutes": 6}, {"groups": ["woman"], "minutes": 6}])
        ),
        error(
            "recipes[grind-at-home].labour[1].groups",
            "an earlier entry is for the same labour groups"
        )
    );
    assert_eq!(
        labour(
            1,
            json!([{"groups": ["woman", "man", "woman"], "minutes": 6}])
        ),
        error(
            "recipes[grind-at-home].labour[0].groups[2]",
            "`woman` is given twice"
        )
    );
    assert_eq!(
        labour(1, json!([{"groups": [], "minutes": 6}])),
        error("recipes[grind-at-home].labour[0]", exactly_one)
    );
    assert_eq!(
        labour(
            0,
            json!([{"occupation": "miller", "minutes": 6}, {"occupation": "miller", "minutes": 6}])
        ),
        error(
            "recipes[mill-wheat].labour[1].occupation",
            "`miller` is given twice"
        )
    );
    assert_eq!(
        labour(0, json!([{"occupation": "miller", "minutes": 0}])),
        error(
            "recipes[mill-wheat].labour[0].minutes",
            "the minutes of a batch's labour is at least 1"
        )
    );
}

#[test]
fn only_an_establishment_provides_a_flow_good() {
    let mut json = full();
    json["recipes"][4]["outputs"] =
        json!([{"good": "bran", "quantity": 1}, {"good": "bath", "quantity": 1}]);
    assert_eq!(
        error_of(&json),
        error(
            "recipes[spin].outputs[1].good",
            "`bath` is a flow good, whose capacity only an establishment provides"
        )
    );
}

#[test]
fn a_season_is_a_mark_of_the_calendar() {
    let mut json = full();
    json["recipes"][2]["season"] = json!("spring");
    assert_eq!(
        error_of(&json),
        error("recipes[brew-sake].season", "there is no mark `spring`")
    );
}

#[test]
fn a_cut_limits_an_input_of_a_recipe_under_a_switch() {
    let cut = |change: &dyn Fn(&mut Value)| {
        let mut json = full();
        change(&mut json["cuts"][0]);
        error_of(&json)
    };
    let mut json = full();
    json["cuts"][0].as_object_mut().unwrap().remove("when");
    let error_text = serde_json::from_value::<ProductionSection>(json)
        .unwrap_err()
        .to_string();
    assert!(error_text.contains("missing field `when`"), "{error_text}");
    assert_eq!(
        cut(&|cut| cut["when"]["values"] = json!(["normal", "short", "famine"])),
        error(
            "cuts[brewing-in-dearth].when.values",
            "it names every value of the switch `dearth`, so it always holds"
        )
    );
    assert_eq!(
        cut(&|cut| cut["recipes"] = json!([])),
        error(
            "cuts[brewing-in-dearth].recipes",
            "the cut limits no recipe"
        )
    );
    assert_eq!(
        cut(&|cut| cut["recipes"] = json!(["brew-sake", "brew-shochu", "brew-sake"])),
        error(
            "cuts[brewing-in-dearth].recipes[2]",
            "`brew-sake` is given twice"
        )
    );
    assert_eq!(
        cut(&|cut| cut["recipes"][1] = json!("brew-beer")),
        error(
            "cuts[brewing-in-dearth].recipes[1]",
            "there is no recipe `brew-beer`"
        )
    );
    // The good is an input of every recipe the cut limits.
    assert_eq!(
        cut(&|cut| cut["recipes"][1] = json!("mill-wheat")),
        error(
            "cuts[brewing-in-dearth].good",
            "`rice` is not an input of the recipe `mill-wheat`"
        )
    );
    assert_eq!(
        cut(&|cut| cut["good"] = json!("wheat")),
        error(
            "cuts[brewing-in-dearth].good",
            "`wheat` is not an input of the recipe `brew-sake`"
        )
    );
    assert_eq!(
        cut(&|cut| cut["quantity"] = json!(-1)),
        error(
            "cuts[brewing-in-dearth].quantity",
            "a quantity is at least 0, not -1"
        )
    );
    assert_eq!(
        cut(&|cut| cut["quantity"] =
            json!({"switch": "dearth", "values": {"short": 0, "drought": 0}})),
        error(
            "cuts[brewing-in-dearth].quantity.values.drought",
            "`drought` is not a value of the switch `dearth`"
        )
    );
}

#[test]
fn several_cuts_may_limit_the_same_good_in_the_same_recipes() {
    // Both cuts are in force in a famine, and a venue keeps within each.
    let json = full();
    let production = section(&json);
    production
        .validate(&goods(), &calendar(), &switches())
        .unwrap();
    let rice = |id: &str| production.cuts.get(id).unwrap();
    assert_eq!(rice("brewing-in-dearth").good, rice("sake-in-famine").good);
    assert!(
        rice("sake-in-famine")
            .recipes
            .iter()
            .all(|recipe| rice("brewing-in-dearth").recipes.contains(recipe))
    );
}

#[test]
fn crops_herds_and_harvest_variation_are_read() {
    let production = section(&full());
    let wheat = production.crop(&Id::new("wheat").unwrap(), "crop").unwrap();
    assert!(wheat.second_crop && wheat.years_to_bearing.is_none());
    assert_eq!(
        wheat.grades[1].factor.note.as_ref().unwrap().as_str(),
        "thin soil"
    );
    assert_eq!(
        wheat.tasks.get("plough").unwrap().capital[0].hectares.get(),
        12
    );
    let rice = production.crops.get("rice").unwrap();
    assert_eq!(rice.water.as_ref().unwrap().loss.get(), 800);
    assert_eq!(
        production
            .crop(&Id::new("barley").unwrap(), "crop")
            .unwrap_err(),
        error("crop", "there is no crop `barley`")
    );
    let flock = production.herds.get("flock").unwrap();
    assert_eq!(flock.stocking.hectares.get(), 1);
    let variation = production.harvest_variation.as_ref().unwrap();
    assert_eq!(
        variation.sources[0].persistence.as_ref().unwrap().get(),
        100
    );
    assert!(variation.events.get("frost").is_some());
}

/// The error from checking `full()` with `change` made to it.
pub(super) fn changed(change: &dyn Fn(&mut Value)) -> FieldError {
    let mut json = full();
    change(&mut json);
    error_of(&json)
}

#[test]
fn a_crop_belongs_to_a_declared_crop_group() {
    assert_eq!(
        changed(&|json| json["crops"][0]["when"] = json!({"switch": "drought", "values": ["on"]})),
        error("crops[wheat].when.switch", "there is no switch `drought`")
    );
    assert_eq!(
        changed(&|json| json["crops"][0]["group"] = json!("vine")),
        error("crops[wheat].group", "there is no crop group `vine`")
    );
    assert_eq!(
        changed(&|json| {
            json.as_object_mut().unwrap().remove("harvest_variation");
        }),
        error("crops[wheat].group", "there is no crop group `grain`")
    );
}

#[test]
fn a_crops_seed_and_outputs_are_stocked_goods() {
    let crop = |field: &str, value: Value| changed(&|json| json["crops"][0][field] = value.clone());
    assert_eq!(
        crop("seed", json!({"good": "barley", "quantity": 1})),
        error("crops[wheat].seed.good", "there is no good `barley`")
    );
    assert_eq!(
        crop("seed", json!({"good": "wheat", "quantity": 0})),
        error(
            "crops[wheat].seed.quantity",
            "the seed for a hectare is at least 1, not 0"
        )
    );
    let flow =
        "`bath` is a flow good, which is never stocked, so land neither yields it nor takes it";
    assert_eq!(
        crop("seed", json!({"good": "bath", "quantity": 1})),
        error("crops[wheat].seed.good", flow)
    );
    assert_eq!(
        crop("outputs", json!([])),
        error("crops[wheat].outputs", "the crop yields nothing")
    );
    assert_eq!(
        crop(
            "outputs",
            json!([{"good": "wheat", "quantity": 1}, {"good": "bath", "quantity": 1}])
        ),
        error("crops[wheat].outputs[1].good", flow)
    );
    assert_eq!(
        crop(
            "outputs",
            json!([{"good": "wheat", "quantity": 1}, {"good": "wheat", "quantity": 2}])
        ),
        error("crops[wheat].outputs[1].good", "`wheat` is given twice")
    );
    assert_eq!(
        crop(
            "grades",
            json!([{"grade": "good", "factor": 1}, {"grade": "good", "factor": 2}])
        ),
        error("crops[wheat].grades[1].grade", "`good` is given twice")
    );
    assert_eq!(
        crop("grades", json!([{"grade": "good", "factor": 0}])),
        error(
            "crops[wheat].grades[0].factor",
            "a grade's multiplier is at least 1"
        )
    );
}

#[test]
fn a_crop_is_sown_each_year_unless_it_is_a_tree_crop() {
    assert_eq!(
        changed(&|json| {
            json["crops"][0].as_object_mut().unwrap().remove("sowing");
        }),
        error(
            "crops[wheat].sowing",
            "a crop that is not a tree crop is sown each year, so it has a sowing"
        )
    );
    let tree = |field: &str, value: Value| changed(&|json| json["crops"][2][field] = value.clone());
    assert_eq!(
        tree("seed", json!({"good": "wheat", "quantity": 1})),
        error(
            "crops[coppice].seed",
            "a tree crop is not sown, so it has no seed"
        )
    );
    assert_eq!(
        tree("sowing", json!({"kind": "mark", "mark": "winter"})),
        error(
            "crops[coppice].sowing",
            "a tree crop is not sown, so it has no sowing"
        )
    );
    assert_eq!(
        tree("years_to_bearing", json!(0)),
        error(
            "crops[coppice].years_to_bearing",
            "the years to bearing is at least 1"
        )
    );
    assert_eq!(
        tree("second_crop", json!(true)),
        error(
            "crops[coppice].second_crop",
            "a tree crop stands all year, so it cannot be a second crop"
        )
    );
}

#[test]
fn a_crops_dates_are_spans_of_the_calendar_and_name_its_crops() {
    let not_a_span =
        "it must be a date, an anchor, an offset or a range, or a mark that is one of these";
    let crop = |field: &str, value: Value| changed(&|json| json["crops"][0][field] = value.clone());
    assert_eq!(
        crop(
            "sowing",
            json!({"kind": "cycle-day", "cycle": "week", "day": 1})
        ),
        error("crops[wheat].sowing", not_a_span)
    );
    assert_eq!(
        crop("sowing", json!({"kind": "mark", "mark": "sunday"})),
        error("crops[wheat].sowing", not_a_span)
    );
    assert_eq!(
        crop("harvest", json!({"kind": "mark", "mark": "lammas"})),
        error("crops[wheat].harvest.mark", "there is no mark `lammas`")
    );
    assert_eq!(
        crop(
            "harvest",
            json!({
                "kind": "range",
                "from": {"kind": "date", "month": 7, "day": 1},
                "to": {"kind": "anchor", "anchor": {"harvest-end": "barley"}},
            })
        ),
        error(
            "crops[wheat].harvest.to.anchor.harvest-end",
            "there is no crop `barley`"
        )
    );
    assert_eq!(
        changed(&|json| json["crops"][0]["tasks"][1]["dates"] = json!({
            "kind": "every",
            "years": 2,
            "date": {"kind": "anchor", "anchor": {"harvest-start": "wheat"}},
        })),
        error("crops[wheat].tasks[reap].dates", not_a_span)
    );
}

#[test]
fn a_crop_has_tasks_with_labour_and_capital() {
    assert_eq!(
        changed(&|json| json["crops"][0]["tasks"] = json!([])),
        error(
            "crops[wheat].tasks",
            "the crop has no task, so it would yield without labour"
        )
    );
    let task = |field: &str, value: Value| {
        changed(&|json| json["crops"][0]["tasks"][0][field] = value.clone())
    };
    assert_eq!(
        task("labour", json!([])),
        error(
            "crops[wheat].tasks[plough].labour",
            "the task has no labour"
        )
    );
    assert_eq!(
        task(
            "labour",
            json!([{"groups": ["man"], "minutes": 1}, {"groups": ["man"], "minutes": 2}])
        ),
        error(
            "crops[wheat].tasks[plough].labour[1].groups",
            "an earlier entry is for the same labour groups"
        )
    );
    assert_eq!(
        task(
            "labour",
            json!([{"groups": ["man", "woman"], "minutes": 1}, {"groups": ["woman", "man"], "minutes": 2}])
        ),
        error(
            "crops[wheat].tasks[plough].labour[1].groups",
            "an earlier entry is for the same labour groups"
        )
    );
    assert_eq!(
        task("labour", json!([{"groups": [], "minutes": 1}])),
        error(
            "crops[wheat].tasks[plough].labour[0].groups",
            "no labour group does the work"
        )
    );
    assert_eq!(
        task("labour", json!([{"groups": ["man", "man"], "minutes": 1}])),
        error(
            "crops[wheat].tasks[plough].labour[0].groups[1]",
            "`man` is given twice"
        )
    );
    assert_eq!(
        task("labour", json!([{"groups": ["man"], "minutes": 0}])),
        error(
            "crops[wheat].tasks[plough].labour[0].minutes",
            "the minutes of labour is at least 1"
        )
    );
    let capital = |capital: Value| task("capital", json!([capital]));
    assert_eq!(
        capital(json!({"good": "cart", "quantity": 1, "hectares": 1})),
        error(
            "crops[wheat].tasks[plough].capital[0].good",
            "there is no good `cart`"
        )
    );
    assert_eq!(
        capital(json!({"good": "wheat", "quantity": 1, "hectares": 1})),
        error(
            "crops[wheat].tasks[plough].capital[0].good",
            "`wheat` cannot serve as capital"
        )
    );
    assert_eq!(
        capital(json!({"good": "ox", "quantity": 0, "hectares": 1})),
        error(
            "crops[wheat].tasks[plough].capital[0].quantity",
            "the capital a task uses is at least 1, not 0"
        )
    );
    assert_eq!(
        capital(json!({"good": "ox", "quantity": 1, "hectares": 0})),
        error(
            "crops[wheat].tasks[plough].capital[0].hectares",
            "the hectares the capital works is at least 1"
        )
    );
    assert_eq!(
        capital(json!({"good": "ox", "quantity": 1, "hectares": 1, "hire": {"money": 0}})).field,
        "crops[wheat].tasks[plough].capital[0].hire.money"
    );
    assert_eq!(
        task(
            "capital",
            json!([
                {"good": "ox", "quantity": 1, "hectares": 1},
                {"good": "ox", "quantity": 2, "hectares": 1},
            ])
        ),
        error(
            "crops[wheat].tasks[plough].capital[1].good",
            "`ox` is given twice"
        )
    );
    let reap = json!({
        "id": "reap",
        "dates": {"kind": "mark", "mark": "summer"},
        "labour": [{"groups": ["man"], "minutes": 1}],
    });
    assert!(serde_json::from_value::<Declarations<Task>>(json!([reap, reap])).is_err());
}

#[test]
fn a_crops_water_is_by_season_with_the_share_lost_without_it() {
    let water = |seasons: Value, loss: u32| {
        changed(&|json| json["crops"][1]["water"] = json!({"seasons": seasons, "loss": loss}))
    };
    assert_eq!(
        water(json!([]), 500),
        error(
            "crops[rice].water.seasons",
            "the crop needs water in no season"
        )
    );
    assert_eq!(
        water(json!([{"mark": "spring", "per_day": 1}]), 500),
        error(
            "crops[rice].water.seasons[0].mark",
            "there is no mark `spring`"
        )
    );
    assert_eq!(
        water(
            json!([{"mark": "summer", "per_day": 1}, {"mark": "summer", "per_day": 2}]),
            500
        ),
        error(
            "crops[rice].water.seasons[1].mark",
            "`summer` is given twice"
        )
    );
    assert_eq!(
        water(json!([{"mark": "summer", "per_day": 0}]), 500),
        error(
            "crops[rice].water.seasons[0].per_day",
            "the water a hectare needs each day is at least 1"
        )
    );
    let summer = json!([{"mark": "summer", "per_day": 1}]);
    assert_eq!(
        water(summer.clone(), 0),
        error(
            "crops[rice].water.loss",
            "the share lost without water is at least 1"
        )
    );
    assert_eq!(
        water(summer, 1001),
        error(
            "crops[rice].water.loss",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
}

#[test]
fn an_input_raises_the_yield_by_level() {
    let input = |value: Value| changed(&|json| json["crops"][0]["inputs"] = value.clone());
    let level = json!([{"quantity": 1, "factor": 1100}]);
    assert_eq!(
        input(json!([{"good": "marl", "levels": level}])),
        error("crops[wheat].inputs[0].good", "there is no good `marl`")
    );
    assert_eq!(
        input(json!([{"good": "bath", "levels": level}])),
        error(
            "crops[wheat].inputs[0].good",
            "`bath` is a flow good, which is never stocked, so it cannot be put on land"
        )
    );
    assert_eq!(
        input(json!([{"good": "straw", "levels": level}, {"good": "straw", "levels": level}])),
        error("crops[wheat].inputs[1].good", "`straw` is given twice")
    );
    assert_eq!(
        input(json!([{"good": "straw", "levels": []}])),
        error("crops[wheat].inputs[0].levels", "the input has no level")
    );
    assert_eq!(
        input(json!([{"good": "straw", "levels": [{"quantity": 0, "factor": 1}]}])),
        error(
            "crops[wheat].inputs[0].levels[0].quantity",
            "an input's quantity for a hectare is at least 1, not 0"
        )
    );
    assert_eq!(
        input(json!([{
            "good": "straw",
            "levels": [{"quantity": 2, "factor": 1}, {"quantity": 2, "factor": 2}],
        }])),
        error(
            "crops[wheat].inputs[0].levels[1].quantity",
            "2 does not come after 2: the levels must ascend"
        )
    );
    assert_eq!(
        input(json!([{"good": "straw", "levels": [{"quantity": 1, "factor": 0}]}])),
        error(
            "crops[wheat].inputs[0].levels[0].factor",
            "a level's multiplier is at least 1"
        )
    );
}

#[test]
fn a_herd_is_livestock_on_grazed_land() {
    let herd = |field: &str, value: Value| changed(&|json| json["herds"][0][field] = value.clone());
    assert_eq!(
        herd("when", json!({"switch": "drought", "values": ["on"]})),
        error("herds[flock].when.switch", "there is no switch `drought`")
    );
    assert_eq!(
        herd("livestock", json!("goat")),
        error("herds[flock].livestock", "there is no good `goat`")
    );
    assert_eq!(
        herd("livestock", json!("ox")),
        error("herds[flock].livestock", "`ox` is not livestock")
    );
    assert_eq!(
        herd("stocking", json!({"head": 0, "hectares": 1})),
        error(
            "herds[flock].stocking.head",
            "the head of a stocking is at least 1"
        )
    );
    assert_eq!(
        herd("stocking", json!({"head": 1, "hectares": 0})),
        error(
            "herds[flock].stocking.hectares",
            "the hectares of a stocking is at least 1"
        )
    );
    assert_eq!(
        herd("outputs", json!([])),
        error("herds[flock].outputs", "the herd yields nothing")
    );
    assert_eq!(
        herd("outputs", json!([{"good": "bath", "quantity": 1}])).field,
        "herds[flock].outputs[0].good"
    );
    assert_eq!(
        herd(
            "labour",
            json!([{"groups": ["boy"], "minutes": 1}, {"groups": ["boy"], "minutes": 1}])
        ),
        error(
            "herds[flock].labour[1].groups",
            "an earlier entry is for the same labour groups"
        )
    );
    assert_eq!(
        herd("per", json!(0)),
        error(
            "herds[flock].per",
            "the head whose output is given is at least 1"
        )
    );
    assert_eq!(
        herd("grazing", json!("spring")),
        error("herds[flock].grazing", "there is no mark `spring`")
    );
}

#[test]
fn harvest_variation_has_regions_and_crop_groups() {
    assert_eq!(
        changed(&|json| json["harvest_variation"]["regions"] = json!([])),
        error("harvest_variation.regions", "there is no weather region")
    );
    assert_eq!(
        changed(&|json| {
            json["harvest_variation"]["groups"] = json!([]);
            json.as_object_mut().unwrap().remove("crops");
        }),
        error("harvest_variation.groups", "there is no crop group")
    );
    let group = |key: &str, value: u32| {
        changed(&|json| json["harvest_variation"]["groups"][0][key] = json!(value))
    };
    assert_eq!(
        group("variation", 1001),
        error(
            "harvest_variation.groups[grain].variation",
            "1001 is too large for a coefficient of variation in thousandths, which is at most \
             1000"
        )
    );
    assert_eq!(
        group("floor", 1000),
        error(
            "harvest_variation.groups[grain].floor",
            "1000 is too large for a floor below the mean, which is at most 999"
        )
    );
    assert_eq!(
        group("persistence", 1000),
        error(
            "harvest_variation.groups[grain].persistence",
            "1000 is too large for a correlation from year to year, which is at most 999"
        )
    );
}

#[test]
fn harvests_are_correlated_by_distance_region_and_group() {
    let variation = |field: &str, value: Value| {
        changed(&|json| json["harvest_variation"][field] = value.clone())
    };
    assert_eq!(
        variation("distance", json!([{"km": 0, "correlation": 1}])),
        error(
            "harvest_variation.distance[0].km",
            "a distance is at least 1"
        )
    );
    assert_eq!(
        variation(
            "distance",
            json!([{"km": 50, "correlation": 1}, {"km": 50, "correlation": 1}])
        ),
        error(
            "harvest_variation.distance[1].km",
            "50 does not come after 50: the distances must ascend"
        )
    );
    let too_large = "1001 is too large for a correlation in thousandths, which is at most 1000";
    assert_eq!(
        variation("distance", json!([{"km": 50, "correlation": 1001}])),
        error("harvest_variation.distance[0].correlation", too_large)
    );
    assert_eq!(
        variation("shared_source", json!(1001)),
        error("harvest_variation.shared_source", too_large)
    );
    let regions = |regions: Value| {
        variation(
            "between_regions",
            json!([
                {"regions": ["home", "far"], "correlation": 1},
                {"regions": regions, "correlation": 1},
            ]),
        )
    };
    assert_eq!(
        regions(json!(["home", "abroad"])),
        error(
            "harvest_variation.between_regions[1].regions[1]",
            "there is no weather region `abroad`"
        )
    );
    assert_eq!(
        regions(json!(["far", "far"])),
        error(
            "harvest_variation.between_regions[1].regions[1]",
            "`far` is given twice: a correlation is between two of them"
        )
    );
    assert_eq!(
        regions(json!(["far", "home"])),
        error(
            "harvest_variation.between_regions[1].regions",
            "the pair `far` and `home` is given twice"
        )
    );
    assert!(
        serde_json::from_value::<RegionCorrelation>(json!({"regions": ["home"], "correlation": 1}))
            .is_err()
    );
    assert_eq!(
        variation(
            "between_groups",
            json!([{"groups": ["grain", "barley"], "correlation": 1}])
        ),
        error(
            "harvest_variation.between_groups[0].groups[1]",
            "there is no crop group `barley`"
        )
    );
    assert_eq!(
        variation(
            "between_groups",
            json!([{"groups": ["grain", "rice"], "correlation": 1001}])
        ),
        error("harvest_variation.between_groups[0].correlation", too_large)
    );
}

#[test]
fn a_weather_event_strikes_in_a_season() {
    let event = |field: &str, value: Value| {
        changed(&|json| json["harvest_variation"]["events"][0][field] = value.clone())
    };
    assert_eq!(
        event("chance", json!(0)),
        error(
            "harvest_variation.events[frost].chance",
            "the chance of an event is at least 1"
        )
    );
    assert_eq!(
        event("chance", json!(1001)),
        error(
            "harvest_variation.events[frost].chance",
            "1001 is too large for a chance in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        event("season", json!("spring")),
        error(
            "harvest_variation.events[frost].season",
            "there is no mark `spring`"
        )
    );
    assert_eq!(
        event("regions", json!(["home", "home"])),
        error(
            "harvest_variation.events[frost].regions[1]",
            "`home` is given twice"
        )
    );
    assert_eq!(
        event("regions", json!(["abroad"])),
        error(
            "harvest_variation.events[frost].regions[0]",
            "there is no weather region `abroad`"
        )
    );
    assert_eq!(
        event("land_kinds", json!(["arable", "arable"])),
        error(
            "harvest_variation.events[frost].land_kinds[1]",
            "`arable` is given twice"
        )
    );
    assert_eq!(
        event("groups", json!(["grain", "grain"])),
        error(
            "harvest_variation.events[frost].groups[1]",
            "`grain` is given twice"
        )
    );
    assert_eq!(
        event("groups", json!(["wine"])),
        error(
            "harvest_variation.events[frost].groups[0]",
            "there is no crop group `wine`"
        )
    );
    assert_eq!(
        event("loss", json!(1001)),
        error(
            "harvest_variation.events[frost].loss",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
}

#[test]
fn a_water_sources_factor_follows_a_region() {
    let source = |field: &str, value: Value| {
        changed(&|json| json["harvest_variation"]["sources"][0][field] = value.clone())
    };
    assert_eq!(
        changed(&|json| {
            let first = json["harvest_variation"]["sources"][0].clone();
            json["harvest_variation"]["sources"] = json!([first, first]);
        }),
        error(
            "harvest_variation.sources[1].source",
            "`river` is given twice"
        )
    );
    assert_eq!(
        source("floor", json!(1000)).field,
        "harvest_variation.sources[0].floor"
    );
    assert_eq!(
        source("region", json!("abroad")),
        error(
            "harvest_variation.sources[0].region",
            "there is no weather region `abroad`"
        )
    );
    assert_eq!(
        source("correlation", json!(1001)).field,
        "harvest_variation.sources[0].correlation"
    );
    assert_eq!(
        changed(&|json| json["harvest_variation"]["known"] = json!(366)),
        error(
            "harvest_variation.known",
            "366 is too large for the days before a harvest, which is at most 365"
        )
    );
}

/// A crop of wheat harvested on `harvest`, reaped on the first day of its harvest.
fn crop_harvested(id: &str, harvest: &Value) -> Value {
    json!({
        "id": id,
        "land_kind": "arable",
        "group": "grain",
        "outputs": [{"good": "wheat", "quantity": 1}],
        "sowing": {"kind": "date", "month": 10, "day": 1},
        "harvest": harvest,
        "tasks": [{
            "id": "reap",
            "dates": {"kind": "anchor", "anchor": {"harvest-start": id}},
            "labour": [{"groups": ["man"], "minutes": 1}],
        }],
    })
}

#[test]
fn a_crops_harvest_may_not_be_dated_by_itself() {
    let loops = |crops: &[Value], marks: &Value| {
        let mut json = full();
        json["crops"] = json!(crops);
        let calendar: Calendar =
            serde_json::from_value(json!({"year": {"kind": "modern"}, "marks": marks})).unwrap();
        section(&json).check_harvest_loops(&calendar)
    };
    let after = |crop: &str| json!({"kind": "offset", "from": {"kind": "anchor", "anchor": {"harvest-end": crop}}, "days": 7});
    let august = json!({"kind": "date", "month": 8, "day": 1});
    let none = json!([]);
    // A task dated by its own crop's harvest is no loop, nor is a chain of harvests.
    assert_eq!(
        loops(
            &[
                crop_harvested("wheat", &august),
                crop_harvested("oats", &after("wheat"))
            ],
            &none
        ),
        Ok(())
    );
    let refers_back = |id: &str| {
        Err(error(
            &format!("crops[{id}].harvest"),
            "the crop's harvest is dated by its own harvest",
        ))
    };
    assert_eq!(
        loops(&[crop_harvested("wheat", &after("wheat"))], &none),
        refers_back("wheat")
    );
    assert_eq!(
        loops(
            &[
                crop_harvested("wheat", &after("oats")),
                crop_harvested("oats", &after("wheat"))
            ],
            &none
        ),
        refers_back("wheat")
    );
    // Through a mark of the calendar, which may name other marks.
    let marks = json!([
        {
            "id": "harvest-time",
            "date": {
                "kind": "range",
                "from": {"kind": "anchor", "anchor": {"harvest-start": "wheat"}},
                "to": {"kind": "mark", "mark": "lammas"},
            },
        },
        {"id": "lammas", "date": {"kind": "date", "month": 8, "day": 1}},
    ]);
    let in_harvest_time = json!({"kind": "mark", "mark": "harvest-time"});
    assert_eq!(
        loops(&[crop_harvested("wheat", &in_harvest_time)], &marks),
        refers_back("wheat")
    );
    assert_eq!(
        loops(
            &[
                crop_harvested("wheat", &august),
                crop_harvested("oats", &in_harvest_time)
            ],
            &marks
        ),
        Ok(())
    );
}

#[test]
fn a_chain_of_harvests_may_be_as_long_as_a_ruleset() {
    let count = 25_000;
    let calendar = json!({
        "year": {"kind": "modern"},
        "marks": [{"id": "last-sheaf", "date": {"kind": "anchor", "anchor": {"harvest-end": "c20000"}}}],
    });
    let calendar: Calendar = serde_json::from_value(calendar).unwrap();
    let mut section = section(&full());
    // Each crop is harvested after the next, and the last on `last`.
    let mut check = |last: &str| {
        let crop = |at: usize| {
            let next = format!(
                r#"{{"kind":"offset","from":{{"kind":"anchor","anchor":{{"harvest-end":"c{}"}}}},"days":1}}"#,
                at + 1
            );
            let harvest = if at == count { last } else { &next };
            format!(
                r#"{{"id":"c{at}","land_kind":"arable","group":"grain","outputs":[{{"good":"rye","quantity":1}}],"harvest":{harvest},"tasks":[]}}"#
            )
        };
        let crops: Vec<String> = (1..=count).map(crop).collect();
        let crops = format!("[{}]", crops.join(","));
        // More than the 4 MB that a ruleset has at most in a snapshot.
        assert!(crops.len() > 4 << 20);
        section.crops = serde_json::from_str(&crops).unwrap();
        section.check_harvest_loops(&calendar)
    };
    assert_eq!(check(r#"{"kind":"date","month":8,"day":1}"#), Ok(()));
    let error = check(r#"{"kind":"mark","mark":"last-sheaf"}"#).unwrap_err();
    assert_eq!(error.field, "crops[c20000].harvest");
}

#[test]
fn a_crops_dates_hold_under_every_switch_value_and_in_every_settlement() {
    let advice = "so the crop would have no dates where it does not hold; a crop that differs by \
                  switch is declared once for each value, each with a condition";
    let crop = |field: &str, mark: &str| {
        changed(&|json| json["crops"][0][field] = json!({"kind": "mark", "mark": mark}))
    };
    assert_eq!(
        crop("harvest", "fair"),
        error(
            "crops[wheat].harvest.mark",
            &format!("`fair` holds only under some values of a switch, {advice}")
        )
    );
    assert_eq!(
        crop("sowing", "market-day"),
        error(
            "crops[wheat].sowing.mark",
            &format!("`market-day` applies only to some kinds of settlement, {advice}")
        )
    );
    assert_eq!(
        changed(&|json| json["crops"][0]["tasks"][0]["dates"] = json!({
            "kind": "range",
            "from": {"kind": "mark", "mark": "after-fair"},
            "to": {"kind": "date", "month": 10, "day": 1},
        })),
        error(
            "crops[wheat].tasks[plough].dates.from.mark",
            &format!(
                "`after-fair` is dated by `fair`, which holds only under some values of a \
                 switch, {advice}"
            )
        )
    );
    // A slot is not a single day or a range, so a crop's dates never name one, whether or not
    // it has a default, directly or through other marks; nor can an offset or a range of the
    // calendar count from one.
    let not_a_span =
        "it must be a date, an anchor, an offset or a range, or a mark that is one of these";
    for slot in ["hiring-day", "hiring-again", "wake"] {
        assert_eq!(
            crop("harvest", slot),
            error("crops[wheat].harvest", not_a_span)
        );
    }
}
