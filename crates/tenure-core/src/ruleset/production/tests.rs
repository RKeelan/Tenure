use serde_json::{Value, json};

use super::*;

fn calendar() -> Calendar {
    serde_json::from_value(json!({
        "year": {"kind": "modern"},
        "marks": [{"id": "winter", "date": {"kind": "date", "month": 12, "day": 1}}],
    }))
    .unwrap()
}

fn switches() -> Switches {
    serde_json::from_value(json!([
        {"id": "dearth", "values": ["normal", "short", "famine"], "default": "normal", "set_by": ["command"]},
    ]))
    .unwrap()
}

fn goods() -> GoodsSection {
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
        ],
    }))
    .unwrap()
}

/// The section with every field, written as it serialises.
fn full() -> Value {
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
                "labour": [{"group": "woman", "minutes": {"value": 12, "note": "a kilogram an hour at the quern, less rests"}}],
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
                "labour": [{"group": "girl", "minutes": 30}],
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
    })
}

fn section(json: &Value) -> ProductionSection {
    serde_json::from_value(json.clone()).unwrap()
}

fn check(json: &Value) -> Result<(), FieldError> {
    section(json).validate(&goods(), &calendar(), &switches())
}

/// The error from checking the section `json`.
fn error_of(json: &Value) -> FieldError {
    check(json).expect_err("the section is refused")
}

fn error(field: &str, message: &str) -> FieldError {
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
            .recipe(&Id::try_from("bake").unwrap(), "recipe")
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
        per_head(&|recipe| recipe["labour"] = json!([{"group": "man", "minutes": 1}])),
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
    let exactly_one = "labour is stated for an occupation or a labour group, exactly one";
    assert_eq!(
        labour(0, json!([{"minutes": 60}])),
        error("recipes[mill-wheat].labour[0]", exactly_one)
    );
    assert_eq!(
        labour(
            0,
            json!([{"occupation": "miller", "group": "man", "minutes": 60}])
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
        labour(3, json!([{"group": "man", "minutes": 60}])),
        error(
            "recipes[quarry-stone].labour[0].group",
            "an establishment or a site works by occupation, not by labour group"
        )
    );
    assert_eq!(
        labour(
            1,
            json!([{"group": "woman", "minutes": 6}, {"group": "woman", "minutes": 6}])
        ),
        error(
            "recipes[grind-at-home].labour[1].group",
            "`woman` is given twice"
        )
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
    json["recipes"][2]["season"] = json!("summer");
    assert_eq!(
        error_of(&json),
        error("recipes[brew-sake].season", "there is no mark `summer`")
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
