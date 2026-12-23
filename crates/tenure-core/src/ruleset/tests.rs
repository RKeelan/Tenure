use serde_json::{Value, json};

use super::*;

fn manifest() -> Value {
    json!({"format": 1, "name": "Test", "tileset": "test-tiles"})
}

fn time() -> Value {
    json!({
        "calendar": {
            "year": {"kind": "modern"},
            "marks": [{"id": "lady-day", "date": {"kind": "date", "month": 3, "day": 25}}],
        },
        "working_time": {"daylight": {"kind": "latitude"}},
    })
}

fn money() -> Value {
    json!({"money_of_account": {"base_unit": "as", "accounts_in": "as"}})
}

fn goods() -> Value {
    json!({"goods": []})
}

fn production() -> Value {
    json!({"recipes": []})
}

fn markets() -> Value {
    json!({
        "groups": [],
        "market_rule": {"damping": 100, "step": 50, "carry_over": 60, "days": 30},
    })
}

/// A section of markets that puts every good of the section of goods `goods` but a flow good in
/// one group, and prices each but the money good of the section of money `money`.
fn markets_for(goods: &Value, money: &Value) -> Value {
    let stocked: Vec<&Value> = goods["goods"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|good| good.get("flow").is_none())
        .map(|good| &good["id"])
        .collect();
    let mut markets = markets();
    markets["groups"] = json!([{"id": "all", "goods": stocked}]);
    markets["prices"] = stocked
        .iter()
        .filter(|good| **good != &money["money_good"]["good"])
        .map(|good| json!({"good": good, "reference": 10}))
        .collect();
    markets
}

fn society() -> Value {
    json!({"dimensions": [], "statuses": [], "classes": [], "scale": [{"share": 1000}]})
}

/// A section of work that declares the labour groups, occupations and kinds of establishment
/// that the other sections of these tests name.
fn work() -> Value {
    json!({
        "labour_groups": [
            {"id": "man", "sex": "male", "age": {"at_least": 14}, "share": 1000, "day_wage": 12},
            {"id": "woman", "sex": "female", "age": {"at_least": 14}, "share": 1000, "day_wage": 8},
        ],
        "occupations": [{"id": "boatman"}, {"id": "moneyer"}, {"id": "porter"}],
        "terms_of_hire": [{"id": "moneyer-by-the-day", "occupation": "moneyer", "period": {"kind": "day"}, "pay": {"terms": {"denomination": {"kind": "money"}}, "rates": [{"amount": 12}]}}],
        "establishments": [{
            "id": "mint",
            "working_capital": 2,
            "posts": [{"occupation": "moneyer", "number": {"kind": "fixed", "count": 4}, "sources": ["hire"]}],
        }],
    })
}

/// A section of corporate actors that declares the kinds of actor that the other sections of
/// these tests name, but for bodies that households join by choice.
fn actors() -> Value {
    json!({
        "actors": [
            {"id": "crown"},
            {"id": "commune"},
            {"id": "temple", "funds": [{"id": "granary"}]},
            {"id": "town"},
            {"id": "bakers-guild", "members": {"kind": "residents"}},
            {"id": "boatmen", "members": {"kind": "occupations", "occupations": ["boatman"]}},
            {"id": "carters", "members": {"kind": "occupations", "occupations": ["porter"]}},
            {"id": "merchants", "members": {"kind": "residents"}},
        ],
    })
}

/// A section of holdings that declares only the rule of succession every ruleset gives, whose
/// estates without heirs go to the crown of [`actors`].
fn holdings() -> Value {
    json!({"succession": [{"children": {"kind": "all"}, "no_heir": {"kind": "actor", "actor_kind": "crown"}}]})
}

fn population() -> Value {
    json!({
        "vital_rates": {
            "mortality": [{"age": 0, "deaths": {"female": 30, "male": 30}}],
            "childbirth": 10,
            "fertility": {"bands": [{"age": 20, "births": 300}, {"age": 45, "births": 0}]},
            "marriage": {"age": {"female": 23, "male": 27}},
            "household_formation": "new-household",
        }
    })
}

fn population_with_deficit_leaving() -> Value {
    let mut population = population();
    population["movement"]["leaving_in_deficit"] = json!({
        "destination": "outside",
        "money": 1000,
        "goods": 1000,
        "return_share": 0,
        "return_years": 1,
    });
    population
}

/// The section of [`actors`] with `parish`, a body that households join by choice, for sections of
/// society whose ladders of wants pay its dues.
fn with_parish() -> Value {
    let mut actors = actors();
    actors["actors"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "parish", "members": {"kind": "choice"}}));
    actors
}

fn load(files: &[(&str, Value)]) -> Result<Ruleset, LoadError> {
    Ruleset::from_files(
        files
            .iter()
            .map(|(name, json)| ((*name).to_owned(), json.to_string().into_bytes()))
            .chain([("generation.json".to_owned(), b"{}".to_vec())]),
    )
}

fn load_error(files: &[(&str, Value)]) -> String {
    load(files).expect_err("the ruleset is refused").to_string()
}

#[test]
fn a_ruleset_loads_from_its_files() {
    let ruleset = load(&[
        ("ruleset.json", manifest()),
        ("time.json", time()),
        ("money.json", money()),
        ("goods.json", goods()),
        ("production.json", production()),
        ("markets.json", markets()),
        ("society.json", society()),
        ("work.json", work()),
        ("actors.json", actors()),
        ("holdings.json", holdings()),
        ("levies.json", json!({})),
        ("credit.json", json!({})),
        ("settlements.json", json!({})),
        ("population.json", population()),
    ])
    .unwrap();
    assert_eq!(ruleset.manifest.name.as_str(), "Test");
    assert_eq!(ruleset.manifest.tileset.as_str(), "test-tiles");
    assert_eq!(ruleset.mechanisms.time.calendar.marks.len(), 1);
    assert!(
        ruleset
            .mechanisms
            .time
            .calendar
            .marks
            .get("lady-day")
            .is_some()
    );
}

#[test]
fn class_marriage_ages_and_monthly_mortality_load_without_harvest_variation() {
    let mut society = society();
    society["classes"] = json!([{
        "id": "labourer",
        "by_birth": true,
        "ladder": {"rungs": [{"id": "dues", "want": {"kind": "dues", "actor": "parish", "amount": 12}}]},
    }]);
    let mut population = population_with_deficit_leaving();
    population["vital_rates"]["marriage"]["ages"] =
        json!([{"class": "labourer", "age": {"female": 24, "male": 28}}]);
    population["vital_rates"]["mortality_factors"] =
        json!({"months": [{"month": 1, "factor": 1120}]});
    load(&[
        ("ruleset.json", manifest()),
        ("time.json", time()),
        ("money.json", money()),
        ("goods.json", goods()),
        ("production.json", production()),
        ("markets.json", markets()),
        ("society.json", society),
        ("work.json", work()),
        ("actors.json", with_parish()),
        ("holdings.json", holdings()),
        ("levies.json", json!({})),
        ("credit.json", json!({})),
        ("settlements.json", json!({})),
        ("population.json", population),
    ])
    .unwrap();
}

#[test]
fn another_format_number_is_refused_before_anything_else() {
    // The rest of a later format's manifest and files may differ in any way.
    let later = json!({"format": 2, "title": "Test"});
    let error = load(&[
        ("ruleset.json", later),
        ("time.json", json!([])),
        ("seasons.json", json!({})),
    ])
    .unwrap_err();
    assert_eq!(error, LoadError::Format(FormatMismatch { found: 2 }));
    assert_eq!(
        error.to_string(),
        "ruleset.json: the ruleset is written for format 2, which is newer than format 1, the \
         one this build of Tenure reads; it needs a newer build"
    );
    assert_eq!(
        load_error(&[("ruleset.json", json!({"format": 0}))]),
        "ruleset.json: there is no ruleset format 0; formats are numbered from 1, and this build \
         of Tenure reads format 1"
    );
}

#[test]
fn a_format_number_that_is_not_a_whole_number_is_refused() {
    for (format, expected) in [
        (
            json!(null),
            "ruleset.json: format: null is not a format number, a whole number from 1",
        ),
        (
            json!(-1),
            "ruleset.json: format: -1 is not a format number, a whole number from 1",
        ),
        (
            json!("1"),
            "ruleset.json: format: \"1\" is not a format number, a whole number from 1",
        ),
    ] {
        let mut manifest = manifest();
        manifest["format"] = format;
        assert_eq!(load_error(&[("ruleset.json", manifest)]), expected);
    }
    let mut manifest = manifest();
    manifest.as_object_mut().unwrap().remove("format");
    assert_eq!(
        load_error(&[("ruleset.json", manifest)]),
        "ruleset.json: format: it is missing"
    );
    assert_eq!(
        load_error(&[("ruleset.json", json!([1]))]),
        "ruleset.json: the manifest is not a JSON object"
    );
}

#[test]
fn missing_unexpected_and_malformed_files_are_named() {
    assert_eq!(
        load_error(&[("time.json", time()), ("money.json", money())]),
        "ruleset.json: the file is missing"
    );
    // Without a manifest there is no format to judge the other files by.
    assert_eq!(
        load_error(&[("time.json", time()), ("seasons.json", json!({}))]),
        "ruleset.json: the file is missing"
    );
    assert_eq!(
        load_error(&[("ruleset.json", manifest())]),
        "time.json: the file is missing"
    );
    assert_eq!(
        load_error(&[
            ("ruleset.json", manifest()),
            ("time.json", time()),
            ("seasons.json", json!({})),
        ]),
        "seasons.json: there is no such file in format 1 of a ruleset"
    );
    let mut manifest_with_extra = manifest();
    manifest_with_extra["author"] = json!("A");
    let error = load_error(&[
        ("ruleset.json", manifest_with_extra),
        ("time.json", time()),
        ("money.json", money()),
        ("goods.json", goods()),
        ("production.json", production()),
        ("markets.json", markets()),
        ("society.json", society()),
        ("work.json", work()),
        ("actors.json", actors()),
        ("holdings.json", holdings()),
        ("levies.json", json!({})),
        ("credit.json", json!({})),
        ("settlements.json", json!({})),
        ("population.json", population()),
    ]);
    assert!(
        error.starts_with("ruleset.json: unknown field `author`"),
        "{error}"
    );
    let error = load_error(&[("ruleset.json", manifest()), ("time.json", json!({}))]);
    assert!(
        error.starts_with("time.json: missing field `calendar` at line 1 column"),
        "{error}"
    );
    let error = Ruleset::from_files([
        (
            "ruleset.json".to_owned(),
            manifest().to_string().into_bytes(),
        ),
        ("time.json".to_owned(), b"{\"calendar\": ".to_vec()),
    ])
    .unwrap_err();
    assert!(
        matches!(&error, LoadError::Json { file, .. } if file == "time.json"),
        "{error}"
    );
}

#[test]
fn a_field_that_breaks_a_rule_is_named_with_its_file() {
    let mut time = time();
    time["calendar"]["marks"][0]["date"]["month"] = json!(13);
    let error = load(&[
        ("ruleset.json", manifest()),
        ("time.json", time),
        ("money.json", money()),
        ("goods.json", goods()),
        ("production.json", production()),
        ("markets.json", markets()),
        ("society.json", society()),
        ("work.json", work()),
        ("actors.json", actors()),
        ("holdings.json", holdings()),
        ("levies.json", json!({})),
        ("credit.json", json!({})),
        ("settlements.json", json!({})),
        ("population.json", population()),
    ])
    .unwrap_err();
    assert_eq!(
        error,
        LoadError::Invalid {
            file: "time.json".to_owned(),
            field: "calendar.marks[lady-day].date.month".to_owned(),
            message: "13 is not a month of the modern calendar, which are numbered 1 to 12"
                .to_owned(),
        }
    );
    assert_eq!(
        error.to_string(),
        "time.json: calendar.marks[lady-day].date.month: 13 is not a month of the modern \
         calendar, which are numbered 1 to 12"
    );
}

#[test]
fn switches_are_checked_before_the_working_time_that_names_them() {
    let mut time = time();
    time["switches"] = json!([
        {"id": "reform", "values": ["old", "new"], "default": "old", "set_by": ["command"]},
    ]);
    time["working_time"]["allowance"] =
        json!({"switch": "reform", "values": {"old": 60, "new": 1441}});
    assert_eq!(
        load_error(&[
            ("ruleset.json", manifest()),
            ("time.json", time.clone()),
            ("money.json", money()),
            ("goods.json", goods()),
            ("production.json", production()),
            ("markets.json", markets()),
            ("society.json", society()),
            ("work.json", work()),
            ("actors.json", actors()),
            ("holdings.json", holdings()),
            ("levies.json", json!({})),
            ("credit.json", json!({})),
            ("settlements.json", json!({})),
            ("population.json", population()),
        ]),
        "time.json: working_time.allowance.values.new: 1441 is too large for a number of minutes \
         in a day, which is at most 1440"
    );
    time["switches"][0]["default"] = json!("newer");
    assert_eq!(
        load_error(&[
            ("ruleset.json", manifest()),
            ("time.json", time),
            ("money.json", money()),
            ("goods.json", goods()),
            ("production.json", production()),
            ("markets.json", markets()),
            ("society.json", society()),
            ("work.json", work()),
            ("actors.json", actors()),
            ("holdings.json", holdings()),
            ("levies.json", json!({})),
            ("credit.json", json!({})),
            ("settlements.json", json!({})),
            ("population.json", population()),
        ]),
        "time.json: switches[reform].default: `newer` is not one of the switch's values"
    );
}

#[test]
fn a_mark_may_hold_only_under_some_values_of_a_switch() {
    let mut time = time();
    time["switches"] = json!([
        {"id": "reform", "values": ["old", "new"], "default": "old", "set_by": ["scenario-schedule"]},
    ]);
    time["calendar"]["marks"][0]["when"] = json!({"switch": "reform", "values": ["old"]});
    let ruleset = load(&[
        ("ruleset.json", manifest()),
        ("time.json", time.clone()),
        ("money.json", money()),
        ("goods.json", goods()),
        ("production.json", production()),
        ("markets.json", markets()),
        ("society.json", society()),
        ("work.json", work()),
        ("actors.json", actors()),
        ("holdings.json", holdings()),
        ("levies.json", json!({})),
        ("credit.json", json!({})),
        ("settlements.json", json!({})),
        ("population.json", population()),
    ])
    .unwrap();
    let lady_day = ruleset
        .mechanisms
        .time
        .calendar
        .marks
        .get("lady-day")
        .unwrap();
    assert_eq!(lady_day.when.as_ref().unwrap().switch.as_str(), "reform");
    time["calendar"]["marks"][0]["when"] = json!({"switch": "reform", "values": ["abolished"]});
    assert_eq!(
        load_error(&[
            ("ruleset.json", manifest()),
            ("time.json", time.clone()),
            ("money.json", money()),
            ("goods.json", goods()),
            ("production.json", production()),
            ("markets.json", markets()),
            ("society.json", society()),
            ("work.json", work()),
            ("actors.json", actors()),
            ("holdings.json", holdings()),
            ("levies.json", json!({})),
            ("credit.json", json!({})),
            ("settlements.json", json!({})),
            ("population.json", population()),
        ]),
        "time.json: calendar.marks[lady-day].when.values[0]: `abolished` is not a value of the \
         switch `reform`"
    );
    time["calendar"]["marks"][0]["when"] = json!({"switch": "reformation", "values": ["old"]});
    assert_eq!(
        load_error(&[
            ("ruleset.json", manifest()),
            ("time.json", time),
            ("money.json", money()),
            ("goods.json", goods()),
            ("production.json", production()),
            ("markets.json", markets()),
            ("society.json", society()),
            ("work.json", work()),
            ("actors.json", actors()),
            ("holdings.json", holdings()),
            ("levies.json", json!({})),
            ("credit.json", json!({})),
            ("settlements.json", json!({})),
            ("population.json", population()),
        ]),
        "time.json: calendar.marks[lady-day].when.switch: there is no switch `reformation`"
    );
}

#[test]
fn the_section_of_money_is_read_after_time_and_checked_against_its_switches() {
    assert_eq!(
        load_error(&[("ruleset.json", manifest()), ("time.json", time())]),
        "money.json: the file is missing"
    );
    let mut time = time();
    time["switches"] = json!([
        {"id": "coinage", "values": ["sound", "debased"], "default": "sound", "set_by": ["command"]},
    ]);
    let mut money = money();
    money["mints"] = json!([{
        "id": "mint",
        "recipe": "strike",
        "actor_kind": "crown",
        "face_value": {"switch": "coinage", "values": {"sound": 100, "debased": 0}},
        "quota": 10000,
    }]);
    let error = load(&[
        ("ruleset.json", manifest()),
        ("time.json", time.clone()),
        ("money.json", money.clone()),
        ("goods.json", goods()),
        ("production.json", production()),
        ("markets.json", markets()),
        ("society.json", society()),
        ("work.json", work()),
        ("actors.json", actors()),
        ("holdings.json", holdings()),
        ("levies.json", json!({})),
        ("credit.json", json!({})),
        ("settlements.json", json!({})),
        ("population.json", population()),
    ])
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        "money.json: mints[mint].face_value.values.debased: a face value is at least 1, not 0"
    );
    money["mints"][0]["face_value"]["values"]["debased"] = json!(125);
    let ruleset = load(&[
        ("ruleset.json", manifest()),
        ("time.json", time),
        ("money.json", money),
        ("goods.json", goods()),
        ("production.json", strike()),
        ("markets.json", markets()),
        ("society.json", society()),
        ("work.json", work()),
        ("actors.json", actors()),
        ("holdings.json", holdings()),
        ("levies.json", json!({})),
        ("credit.json", json!({})),
        ("settlements.json", json!({})),
        ("population.json", population()),
    ])
    .unwrap();
    assert_eq!(ruleset.mechanisms.money.mints.len(), 1);
}

/// A section of production whose only recipe, `strike`, is worked by a mint.
fn strike() -> Value {
    json!({
        "recipes": [{
            "id": "strike",
            "venue": {"kind": "establishment", "establishment_kind": "mint"},
            "labour": [{"occupation": "moneyer", "minutes": 60}],
        }],
    })
}

#[test]
fn the_section_of_production_is_read_after_goods_and_checked_against_them() {
    let goods = json!({"goods": [{"id": "flour", "unit": "kilogram", "mass": 1000}]});
    let files = |production: Option<&Value>| {
        let mut files = vec![
            ("ruleset.json", manifest()),
            ("time.json", time()),
            ("money.json", money()),
            ("goods.json", goods.clone()),
        ];
        if let Some(production) = production {
            files.push(("production.json", production.clone()));
            files.push(("markets.json", markets_for(&goods, &money())));
            files.push(("society.json", society()));
            files.push(("work.json", work()));
            files.push(("actors.json", actors()));
            files.push(("holdings.json", holdings()));
            files.push(("levies.json", json!({})));
            files.push(("credit.json", json!({})));
            files.push(("settlements.json", json!({})));
            files.push(("population.json", population()));
        }
        load(&files).map(|_| ()).map_err(|error| error.to_string())
    };
    assert_eq!(
        files(None),
        Err("production.json: the file is missing".to_owned())
    );
    let mut production = json!({
        "recipes": [{
            "id": "bake",
            "venue": {"kind": "household"},
            "inputs": [{"good": "flour", "quantity": 1000}],
            "outputs": [{"good": "bread", "quantity": 1300}],
            "season": "lady-day",
        }],
    });
    assert_eq!(
        files(Some(&production)),
        Err("production.json: recipes[bake].outputs[0].good: there is no good `bread`".to_owned())
    );
    production["recipes"][0]["outputs"][0]["good"] = json!("flour");
    assert_eq!(files(Some(&production)), Ok(()));
    production["recipes"][0]["season"] = json!("lent");
    assert_eq!(
        files(Some(&production)),
        Err("production.json: recipes[bake].season: there is no mark `lent`".to_owned())
    );
}

#[test]
fn the_recipes_of_mints_are_resolved_after_every_section_is_checked() {
    let mut money = money();
    money["mints"] = json!([{
        "id": "mint",
        "recipe": "strike",
        "actor_kind": "crown",
        "face_value": 100,
        "quota": 10000,
    }]);
    let files = |money: &Value, production: &Value| {
        load(&[
            ("ruleset.json", manifest()),
            ("time.json", time()),
            ("money.json", money.clone()),
            ("goods.json", goods()),
            ("production.json", production.clone()),
            ("markets.json", markets()),
            ("society.json", society()),
            ("work.json", work()),
            ("actors.json", actors()),
            ("holdings.json", holdings()),
            ("levies.json", json!({})),
            ("credit.json", json!({})),
            ("settlements.json", json!({})),
            ("population.json", population()),
        ])
        .map(|_| ())
        .map_err(|error| error.to_string())
    };
    assert_eq!(files(&money, &strike()), Ok(()));
    assert_eq!(
        files(&money, &production()),
        Err("money.json: mints[mint].recipe: there is no recipe `strike`".to_owned())
    );
    let mut at_home = strike();
    at_home["recipes"][0]["venue"] = json!({"kind": "household"});
    at_home["recipes"][0]["labour"] = json!([{"groups": ["man"], "minutes": 60}]);
    assert_eq!(
        files(&money, &at_home),
        Err(
            "money.json: mints[mint].recipe: the recipe `strike` is not worked in an \
             establishment, so no actor's establishment can strike money with it"
                .to_owned()
        )
    );
    // A recipe that makes nothing is refused unless a mint strikes money with it.
    assert_eq!(
        files(&self::money(), &strike()),
        Err(
            "production.json: recipes[strike].outputs: the recipe makes nothing, and no mint \
             strikes money with it"
                .to_owned()
        )
    );
}

#[test]
fn the_crops_that_the_calendar_and_triggers_name_are_resolved_against_production() {
    let goods = json!({"goods": [{"id": "wheat", "unit": "kilogram", "mass": 1000}]});
    let production = |harvest: Value| {
        json!({
            "recipes": [],
            "crops": [{
                "id": "wheat",
                "land_kind": "arable",
                "group": "grain",
                "outputs": [{"good": "wheat", "quantity": 900_000}],
                "sowing": {"kind": "date", "month": 10, "day": 1},
                "harvest": harvest,
                "tasks": [{"id": "reap", "dates": {"kind": "mark", "mark": "harvest-home"}, "labour": [{"groups": ["man"], "minutes": 3000}]}],
            }],
            "harvest_variation": {
                "regions": [{"id": "home"}],
                "groups": [{"id": "grain", "variation": 250, "floor": 200}],
            },
            "land_use": {"kinds": [{"id": "arable", "courses": [{"kind": "crop", "crop": "wheat", "share": 1000}]}]},
        })
    };
    let august = json!({"kind": "date", "month": 8, "day": 1});
    let mut time = time();
    time["calendar"]["marks"] = json!([{
        "id": "harvest-home",
        "date": {"kind": "offset", "from": {"kind": "anchor", "anchor": {"harvest-end": "wheat"}}, "days": 1},
    }]);
    time["switches"] = json!([{
        "id": "dearth",
        "values": ["normal", "declared"],
        "default": "normal",
        "scope": "jurisdiction",
        "triggers": [{
            "id": "short-harvest",
            "actor_kind": "commune",
            "condition": {"kind": "harvest", "crop": "wheat", "factor": {"below": 700}},
            "ends": {"kind": "next-harvest"},
            "value": "declared",
        }],
    }]);
    let files = |time: &Value, production: &Value| {
        load(&[
            ("ruleset.json", manifest()),
            ("time.json", time.clone()),
            ("money.json", money()),
            ("goods.json", goods.clone()),
            ("production.json", production.clone()),
            ("markets.json", markets_for(&goods, &money())),
            ("society.json", society()),
            ("work.json", work()),
            ("actors.json", actors()),
            ("holdings.json", holdings()),
            ("levies.json", json!({})),
            ("credit.json", json!({})),
            ("settlements.json", json!({})),
            ("population.json", population()),
        ])
        .map(|_| ())
        .map_err(|error| error.to_string())
    };
    assert_eq!(files(&time, &production(august.clone())), Ok(()));
    let mut unknown = time.clone();
    unknown["calendar"]["marks"][0]["date"]["from"]["anchor"] = json!({"harvest-end": "barley"});
    assert_eq!(
        files(&unknown, &production(august.clone())),
        Err(
            "time.json: calendar.marks[harvest-home].date.from.anchor.harvest-end: there is no \
             crop `barley`"
                .to_owned()
        )
    );
    let mut unknown = time.clone();
    unknown["switches"][0]["triggers"][0]["condition"]["crop"] = json!("barley");
    assert_eq!(
        files(&unknown, &production(august)),
        Err(
            "time.json: switches[dearth].triggers[short-harvest].condition.crop: there is no \
             crop `barley`"
                .to_owned()
        )
    );
    // A crop harvested on a mark dated by the crop's own harvest is a loop across sections.
    assert_eq!(
        files(
            &time,
            &production(json!({"kind": "mark", "mark": "harvest-home"}))
        ),
        Err(
            "production.json: crops[wheat].harvest: the crop's harvest is dated by its own \
             harvest"
                .to_owned()
        )
    );
}

#[test]
fn the_section_of_goods_is_read_after_money_and_checked_against_marks_and_switches() {
    assert_eq!(
        load_error(&[
            ("ruleset.json", manifest()),
            ("time.json", time()),
            ("money.json", money()),
        ]),
        "goods.json: the file is missing"
    );
    let mut goods = json!({
        "goods": [{"id": "herring", "unit": {"count": "piece"}, "mass": 200}],
        "needs": [{
            "id": "fish",
            "members": [{"good": "herring", "quantity": 1, "forbidden": [{"mark": "lent"}]}],
        }],
    });
    let files = |goods: &Value| {
        load_error(&[
            ("ruleset.json", manifest()),
            ("time.json", time()),
            ("money.json", money()),
            ("goods.json", goods.clone()),
            ("production.json", production()),
            ("markets.json", markets_for(goods, &money())),
            ("society.json", society()),
            ("work.json", work()),
            ("actors.json", actors()),
            ("holdings.json", holdings()),
            ("levies.json", json!({})),
            ("credit.json", json!({})),
            ("settlements.json", json!({})),
            ("population.json", population()),
        ])
    };
    assert_eq!(
        files(&goods),
        "goods.json: needs[fish].members[0].forbidden[0].mark: there is no mark `lent`"
    );
    goods["needs"][0]["members"][0]["forbidden"][0]["mark"] = json!("lady-day");
    let ruleset = load(&[
        ("ruleset.json", manifest()),
        ("time.json", time()),
        ("money.json", money()),
        ("goods.json", goods.clone()),
        ("production.json", production()),
        ("markets.json", markets_for(&goods, &money())),
        ("society.json", society()),
        ("work.json", work()),
        ("actors.json", actors()),
        ("holdings.json", holdings()),
        ("levies.json", json!({})),
        ("credit.json", json!({})),
        ("settlements.json", json!({})),
        ("population.json", population()),
    ])
    .unwrap();
    assert!(ruleset.mechanisms.goods.needs.get("fish").is_some());
}

#[test]
fn the_goods_that_earlier_sections_name_are_resolved_after_every_section_is_checked() {
    let goods = json!({
        "goods": [
            {"id": "silver", "unit": "kilogram", "mass": 1000},
            {"id": "wheat", "unit": "kilogram", "mass": 1000},
            {"id": "well-water", "unit": "litre", "flow": {}},
            {"id": "rain-water", "unit": "litre", "flow": {"cistern": true}},
        ],
    });
    let mut time = time();
    time["switches"] = json!([{
        "id": "dearth",
        "values": ["normal", "declared"],
        "default": "normal",
        "scope": "jurisdiction",
        "triggers": [{
            "id": "dear-bread",
            "actor_kind": "commune",
            "condition": {"kind": "supply", "good": "wheat", "days": {"below": 30}},
            "ends": {"kind": "next-harvest"},
            "value": "declared",
        }],
    }]);
    let mut money = money();
    money["money_good"] = json!({"good": "silver", "par": 6});
    money["rate_tables"] = json!({
        "tables": [{"id": "rates", "entries": [{"good": "wheat", "rate": {"kind": "scenario", "default": 40}}]}],
    });
    let files = |time: &Value, money: &Value| {
        load(&[
            ("ruleset.json", manifest()),
            ("time.json", time.clone()),
            ("money.json", money.clone()),
            ("goods.json", goods.clone()),
            ("production.json", production()),
            ("markets.json", markets_for(&goods, money)),
            ("society.json", society()),
            ("work.json", work()),
            ("actors.json", actors()),
            ("holdings.json", holdings()),
            ("levies.json", json!({})),
            ("credit.json", json!({})),
            ("settlements.json", json!({})),
            ("population.json", population()),
        ])
        .map(|_| ())
        .map_err(|error| error.to_string())
    };
    assert_eq!(files(&time, &money), Ok(()));
    let mut flow = time.clone();
    flow["switches"][0]["triggers"][0]["condition"]["good"] = json!("well-water");
    assert_eq!(
        files(&flow, &money),
        Err(
            "time.json: switches[dearth].triggers[dear-bread].condition.good: `well-water` is a \
             flow good that no cistern holds, so no store has a supply of it"
                .to_owned()
        )
    );
    flow["switches"][0]["triggers"][0]["condition"] =
        json!({"kind": "price", "good": "well-water", "amount": {"above": 10}});
    assert_eq!(
        files(&flow, &money),
        Err(
            "time.json: switches[dearth].triggers[dear-bread].condition.good: `well-water` is a \
             flow good, which has a fee but no market price"
                .to_owned()
        )
    );
    flow["switches"][0]["triggers"][0]["condition"] =
        json!({"kind": "supply", "good": "rain-water", "days": {"below": 30}});
    assert_eq!(files(&flow, &money), Ok(()));
    let mut unknown = time.clone();
    unknown["switches"][0]["triggers"][0]["condition"]["good"] = json!("rye");
    // A field that breaks a rule in a later section is reported before a reference that does
    // not resolve.
    let mut broken = money.clone();
    broken["money_good"]["par"] = json!(0);
    assert_eq!(
        files(&unknown, &broken),
        Err("money.json: money_good.par: a par is at least 1, not 0".to_owned())
    );
    assert_eq!(
        files(&unknown, &money),
        Err(
            "time.json: switches[dearth].triggers[dear-bread].condition.good: there is no good \
             `rye`"
                .to_owned()
        )
    );
    let mut unknown = money.clone();
    unknown["money_good"]["good"] = json!("gold");
    assert_eq!(
        files(&time, &unknown),
        Err("money.json: money_good.good: there is no good `gold`".to_owned())
    );
    let mut flow = money.clone();
    flow["money_good"]["good"] = json!("well-water");
    assert_eq!(
        files(&time, &flow),
        Err(
            "money.json: money_good.good: `well-water` is a flow good, which is never stocked, so \
             money cannot be made of it"
                .to_owned()
        )
    );
    let mut flow = money.clone();
    flow["rate_tables"]["tables"][0]["entries"][0] =
        json!({"good": "rain-water", "rate": {"kind": "market", "factor": 1000}});
    assert_eq!(
        files(&time, &flow),
        Err(
            "money.json: rate_tables.tables[rates].entries[0].good: `rain-water` is a flow good, \
             which is never owed or paid, so it has no rate"
                .to_owned()
        )
    );
    let mut unknown = money;
    unknown["rate_tables"]["tables"][0]["entries"][0]["good"] = json!("barley");
    assert_eq!(
        files(&time, &unknown),
        Err(
            "money.json: rate_tables.tables[rates].entries[0].good: there is no good `barley`"
                .to_owned()
        )
    );
}

#[test]
fn the_section_of_markets_is_checked_after_production_and_resolves_the_forms_goods_name() {
    assert_eq!(
        load_error(&[
            ("ruleset.json", manifest()),
            ("time.json", time()),
            ("money.json", money()),
            ("goods.json", goods()),
            ("production.json", production()),
        ]),
        "markets.json: the file is missing"
    );
    let goods = json!({
        "goods": [{"id": "wheat", "unit": "kilogram", "mass": 1000}],
        "restrictions": [{
            "id": "forestalling",
            "goods": ["wheat"],
            "act": "buy-to-resell",
            "place": {"kind": "jurisdiction", "actor_kind": "commune"},
            "favoured": [{"kind": "members", "actor_kind": "bakers-guild"}],
            "others": {"kind": "market", "form": "market-place"},
        }],
    });
    let mut markets = markets_for(&goods, &money());
    let files = |markets: &Value| {
        load(&[
            ("ruleset.json", manifest()),
            ("time.json", time()),
            ("money.json", money()),
            ("goods.json", goods.clone()),
            ("production.json", production()),
            ("markets.json", markets.clone()),
            ("society.json", society()),
            ("work.json", work()),
            ("actors.json", actors()),
            ("holdings.json", holdings()),
            ("levies.json", json!({})),
            ("credit.json", json!({})),
            ("settlements.json", json!({})),
            ("population.json", population()),
        ])
        .map(|_| ())
        .map_err(|error| error.to_string())
    };
    markets["forms"] = json!([{"id": "market-place", "days": "market-day", "groups": ["all"]}]);
    assert_eq!(
        files(&markets),
        Err("markets.json: forms[market-place].days: there is no mark `market-day`".to_owned())
    );
    markets["forms"][0]["id"] = json!("shop");
    markets["forms"][0]["days"] = json!("lady-day");
    assert_eq!(
        files(&markets),
        Err(
            "goods.json: restrictions[forestalling].others.form: there is no form of market \
             `market-place`"
                .to_owned()
        )
    );
    markets["forms"][0]["id"] = json!("market-place");
    assert_eq!(files(&markets), Ok(()));
}

#[test]
fn the_kinds_of_leg_that_goods_name_are_resolved_against_markets() {
    let goods = json!({
        "goods": [{"id": "wheat", "unit": "kilogram", "mass": 1000}],
        "restrictions": [{
            "id": "boatmen",
            "goods": ["wheat"],
            "act": "carry",
            "place": {"kind": "leg", "leg_kind": "river"},
            "favoured": [{"kind": "members", "actor_kind": "boatmen"}],
            "others": {"kind": "shut-out"},
        }],
    });
    let mut markets = markets_for(&goods, &money());
    let files = |markets: &Value| {
        load(&[
            ("ruleset.json", manifest()),
            ("time.json", time()),
            ("money.json", money()),
            ("goods.json", goods.clone()),
            ("production.json", production()),
            ("markets.json", markets.clone()),
            ("society.json", society()),
            ("work.json", work()),
            ("actors.json", actors()),
            ("holdings.json", holdings()),
            ("levies.json", json!({})),
            ("credit.json", json!({})),
            ("settlements.json", json!({})),
            ("population.json", population()),
        ])
        .map(|_| ())
        .map_err(|error| error.to_string())
    };
    assert_eq!(
        files(&markets),
        Err(
            "goods.json: restrictions[boatmen].place.leg_kind: there is no kind of leg `river`"
                .to_owned()
        )
    );
    markets["legs"] = json!({"fielded": 250, "kinds": [{"id": "river", "water": true}]});
    assert_eq!(files(&markets), Ok(()));
}

#[test]
fn the_classes_and_statuses_that_goods_name_are_resolved_against_society() {
    assert_eq!(
        load_error(&[
            ("ruleset.json", manifest()),
            ("time.json", time()),
            ("money.json", money()),
            ("goods.json", goods()),
            ("production.json", production()),
            ("markets.json", markets()),
        ]),
        "society.json: the file is missing"
    );
    let goods = json!({
        "goods": [{"id": "wheat", "unit": "kilogram", "mass": 1000}],
        "restrictions": [{
            "id": "bakers",
            "goods": ["wheat"],
            "act": "sell-retail",
            "place": {"kind": "jurisdiction", "actor_kind": "commune"},
            "favoured": [{"kind": "class", "class": "artisan"}],
            "others": {"kind": "shut-out"},
        }],
    });
    let mut society = json!({
        "dimensions": [{"id": "freedom", "birth": {"kind": "mother"}, "default": "free"}],
        "scale": [{"share": 1000}],
        "statuses": [{"id": "free", "dimension": "fredom"}],
        "classes": [{
            "id": "labourer",
            "tests": [{"occupations": ["porter"]}],
            "ladder": {"rungs": [{"id": "dues", "want": {"kind": "dues", "actor": "parish", "amount": 12}}]},
        }],
    });
    let parish = with_parish();
    let files = |society: &Value| {
        load(&[
            ("ruleset.json", manifest()),
            ("time.json", time()),
            ("money.json", money()),
            ("goods.json", goods.clone()),
            ("production.json", production()),
            ("markets.json", markets_for(&goods, &money())),
            ("society.json", society.clone()),
            ("work.json", work()),
            ("actors.json", parish.clone()),
            ("holdings.json", holdings()),
            ("levies.json", json!({})),
            ("credit.json", json!({})),
            ("settlements.json", json!({})),
            ("population.json", population_with_deficit_leaving()),
        ])
        .map(|_| ())
        .map_err(|error| error.to_string())
    };
    // The section is checked before the references to it are resolved.
    assert_eq!(
        files(&society),
        Err("society.json: statuses[free].dimension: there is no dimension `fredom`".to_owned())
    );
    society["statuses"][0]["dimension"] = json!("freedom");
    assert_eq!(
        files(&society),
        Err(
            "goods.json: restrictions[bakers].favoured[0].class: there is no class `artisan`"
                .to_owned()
        )
    );
    society["classes"][0]["id"] = json!("artisan");
    assert_eq!(files(&society), Ok(()));
}

#[test]
fn the_classes_and_kinds_of_store_that_markets_and_society_name_are_resolved() {
    let goods = json!({"goods": [{"id": "wheat", "unit": "kilogram", "mass": 1000}]});
    let mut markets = markets_for(&goods, &money());
    markets["stockholding"] = json!({
        "response": 1000,
        "rules": [{"id": "household-grain", "owner": {"kind": "class", "class": "peasant"}, "good": "wheat"}],
    });
    markets["stores"] = json!([
        {"id": "bin", "attached": [{"kind": "dwelling", "classes": ["peasant"]}], "capacity": 2000},
    ]);
    let mut society = json!({
        "dimensions": [{"id": "freedom", "birth": {"kind": "mother"}, "default": "free"}],
        "scale": [{"share": 1000}],
        "statuses": [
            {"id": "free", "dimension": "freedom"},
            {"id": "slave", "dimension": "freedom", "bondable": true, "passes_to_children": false},
        ],
        "bonds": [{
            "id": "slavery",
            "status": "slave",
            "entry": [{"kind": "purchase"}],
            "price": {
                "terms": {
                    "denomination": {"kind": "good", "good": "wheat"},
                    "delivery": {
                        "switch": "dearth",
                        "values": {"declared": {"place": {"kind": "payee"}}},
                        "default": {"place": {"kind": "store", "store_kind": "granary"}},
                    },
                },
                "sums": [{"amount": 500_000}],
            },
        }],
        "transitions": [
            {"id": "freed-at-death", "from": "slave", "to": "free", "prompt": {"kind": "master-death"}},
        ],
        "classes": [{
            "id": "labourer",
            "by_birth": true,
            "ladder": {"rungs": [{"id": "dues", "want": {"kind": "dues", "actor": "parish", "amount": 12}}]},
        }],
    });
    let mut time = time();
    time["switches"] = json!([
        {"id": "dearth", "values": ["normal", "declared"], "default": "normal", "set_by": ["command"]},
    ]);
    let parish = with_parish();
    let files = |markets: &Value, society: &Value| {
        load(&[
            ("ruleset.json", manifest()),
            ("time.json", time.clone()),
            ("money.json", money()),
            ("goods.json", goods.clone()),
            ("production.json", production()),
            ("markets.json", markets.clone()),
            ("society.json", society.clone()),
            ("work.json", work()),
            ("actors.json", parish.clone()),
            ("holdings.json", holdings()),
            ("levies.json", json!({})),
            ("credit.json", json!({})),
            ("settlements.json", json!({})),
            ("population.json", population_with_deficit_leaving()),
        ])
        .map(|_| ())
        .map_err(|error| error.to_string())
    };
    assert_eq!(
        files(&markets, &society),
        Err(
            "markets.json: stockholding.rules[household-grain].owner.class: there is no class \
             `peasant`"
                .to_owned()
        )
    );
    markets["stockholding"]["rules"][0]["owner"]["class"] = json!("labourer");
    assert_eq!(
        files(&markets, &society),
        Err(
            "markets.json: stores[bin].attached[0].classes[0]: there is no class `peasant`"
                .to_owned()
        )
    );
    markets["stores"][0]["attached"][0]["classes"][0] = json!("labourer");
    assert_eq!(
        files(&markets, &society),
        Err(
            "society.json: bonds[slavery].price.terms.delivery.default.place.store_kind: there \
             is no kind of store `granary`"
                .to_owned()
        )
    );
    markets["stores"][0]["id"] = json!("granary");
    assert_eq!(files(&markets, &society), Ok(()));
    society["bonds"][0]["price"]["terms"]["delivery"] =
        json!({"place": {"kind": "store", "store_kind": "depot"}});
    assert_eq!(
        files(&markets, &society),
        Err(
            "society.json: bonds[slavery].price.terms.delivery.place.store_kind: there is no \
             kind of store `depot`"
                .to_owned()
        )
    );
    society["bonds"][0]["price"]["terms"]["delivery"] = json!({"place": {"kind": "payer"}});
    assert_eq!(files(&markets, &society), Ok(()));
    society["transitions"].as_array_mut().unwrap().push(json!({
        "id": "freed",
        "from": "slave",
        "to": "free",
        "prompt": {"kind": "rate", "rate": 10},
        "payment": {
            "terms": {
                "denomination": {"kind": "good", "good": "wheat"},
                "delivery": {"place": {"kind": "store", "store_kind": "depot"}},
            },
            "amount": 100,
            "payer": "master",
            "payee": {"kind": "fund", "actor": "temple", "fund": "granary"},
        },
    }));
    assert_eq!(
        files(&markets, &society),
        Err(
            "society.json: transitions[freed].payment.terms.delivery.place.store_kind: there is \
             no kind of store `depot`"
                .to_owned()
        )
    );
    society["transitions"][1]["payment"]["terms"]["delivery"] =
        json!({"place": {"kind": "store", "store_kind": "granary"}});
    assert_eq!(files(&markets, &society), Ok(()));
    let mut defaulted = society.clone();
    defaulted["bonds"][0] = json!({"id": "slavery", "status": "slave", "entry": [{"kind": "default", "who": ["child"]}]});
    // A bond entered by default needs no price, and only a rule of default to serve it.
    assert_eq!(
        files(&markets, &defaulted),
        Err(
            "society.json: bonds[slavery].entry[0]: no rule of default takes a person into service \
             under the bond, so no one enters it by default"
                .to_owned()
        )
    );

    // The pay of a term of hire may be delivered to a kind of store too.
    let paid_into = |store_kind: &str| {
        let mut work = work();
        work["terms_of_hire"][0]["pay"]["terms"] = json!({
            "denomination": {"kind": "good", "good": "wheat"},
            "delivery": {"place": {"kind": "store", "store_kind": store_kind}},
        });
        load(&[
            ("ruleset.json", manifest()),
            ("time.json", time.clone()),
            ("money.json", money()),
            ("goods.json", goods.clone()),
            ("production.json", production()),
            ("markets.json", markets.clone()),
            ("society.json", society.clone()),
            ("work.json", work),
            ("actors.json", parish.clone()),
            ("holdings.json", holdings()),
            ("levies.json", json!({})),
            ("credit.json", json!({})),
            ("settlements.json", json!({})),
            ("population.json", population_with_deficit_leaving()),
        ])
        .map(|_| ())
        .map_err(|error| error.to_string())
    };
    assert_eq!(
        paid_into("granery"),
        Err(
            "work.json: terms_of_hire[moneyer-by-the-day].pay.terms.delivery.place.store_kind: \
             there is no kind of store `granery`"
                .to_owned()
        )
    );
    assert_eq!(paid_into("granary"), Ok(()));
}

#[test]
fn the_occupations_groups_and_kinds_of_establishment_are_resolved_against_work() {
    let goods = json!({"goods": [{"id": "yarn", "unit": "kilogram", "mass": 1000}]});
    let files = |time: &Value, production: &Value, society: &Value, work: Option<&Value>| {
        let mut files = vec![
            ("ruleset.json", manifest()),
            ("time.json", time.clone()),
            ("money.json", money()),
            ("goods.json", goods.clone()),
            ("production.json", production.clone()),
            ("markets.json", markets_for(&goods, &money())),
            ("society.json", society.clone()),
        ];
        if let Some(work) = work {
            files.push(("work.json", work.clone()));
        }
        files.push(("actors.json", actors()));
        files.push(("holdings.json", holdings()));
        files.push(("levies.json", json!({})));
        files.push(("credit.json", json!({})));
        files.push(("settlements.json", json!({})));
        files.push(("population.json", population()));
        load(&files).map(|_| ()).map_err(|error| error.to_string())
    };
    let production = json!({
        "recipes": [{
            "id": "spin",
            "venue": {"kind": "household"},
            "labour": [{"groups": ["woman"], "minutes": 60}],
            "outputs": [{"good": "yarn", "quantity": 1000}],
        }],
    });
    assert_eq!(
        files(&time(), &production, &society(), None),
        Err("work.json: the file is missing".to_owned())
    );
    assert_eq!(
        files(&time(), &production, &society(), Some(&work())),
        Ok(())
    );

    // Each section names its file in the error.
    let mut night = time();
    night["working_time"]["after_dark"] = json!(["tavern"]);
    assert_eq!(
        files(&night, &production, &society(), Some(&work())),
        Err(
            "time.json: working_time.after_dark[0]: there is no kind of establishment `tavern`"
                .to_owned()
        )
    );
    let mut girl = production.clone();
    girl["recipes"][0]["labour"][0]["groups"][0] = json!("girl");
    assert_eq!(
        files(&time(), &girl, &society(), Some(&work())),
        Err(
            "production.json: recipes[spin].labour[0].groups[0]: there is no labour group `girl`"
                .to_owned()
        )
    );

    // The labour of a household names its groups in a list, and the error says so.
    let mut single = production.clone();
    single["recipes"][0]["labour"][0] = json!({"group": "woman", "minutes": 60});
    let refused = files(&time(), &single, &society(), Some(&work())).unwrap_err();
    assert!(
        refused.starts_with(
            "production.json: unknown field `group`, expected one of `occupation`, `groups`, \
             `minutes`"
        ),
        "{refused}"
    );
    let mut society = society();
    society["dimensions"] =
        json!([{"id": "estate", "birth": {"kind": "father"}, "default": "commoner"}]);
    society["statuses"] = json!([
        {"id": "commoner", "dimension": "estate"},
        {"id": "noble", "dimension": "estate"},
    ]);
    society["transitions"] = json!([{
        "id": "derogation",
        "from": "noble",
        "to": "commoner",
        "prompt": {"kind": "occupation-taken", "occupations": ["porter", "butcher"]},
    }]);
    assert_eq!(
        files(&time(), &production, &society, Some(&work())),
        Err(
            "society.json: transitions[derogation].prompt.occupations[1]: there is no occupation \
             `butcher`"
                .to_owned()
        )
    );

    // The section itself is checked against the recipes worked at its kinds.
    let at_the_mint = json!({
        "recipes": [{
            "id": "assay",
            "venue": {"kind": "establishment", "establishment_kind": "mint"},
            "labour": [{"occupation": "porter", "minutes": 10}],
            "outputs": [],
        }],
    });
    assert_eq!(
        files(&time(), &at_the_mint, &self::society(), Some(&work())),
        Err(
            "work.json: establishments[mint].posts: the recipe `assay` is worked at the kind with \
             the labour of `porter`, and the kind has no post of that occupation"
                .to_owned()
        )
    );
}

#[test]
fn the_labour_obligations_that_goods_name_and_the_legs_they_use_are_resolved() {
    let goods = |duty: &str| {
        json!({
            "goods": [{"id": "wheat", "unit": "kilogram", "mass": 1000}],
            "restrictions": [{
                "id": "carters",
                "goods": ["wheat"],
                "act": "carry",
                "place": {"kind": "jurisdiction", "actor_kind": "town"},
                "favoured": [{"kind": "members", "actor_kind": "carters"}],
                "others": {"kind": "shut-out"},
                "duty": duty,
            }],
        })
    };
    let files = |goods: &Value, leg_kind: &str| {
        let mut markets = markets_for(goods, &money());
        markets["legs"] = json!({"fielded": 250, "kinds": [{"id": "road"}]});
        let mut work = work();
        work["labour_obligations"] = json!([{
            "id": "relay",
            "source": {"kind": "residence", "actor_kind": "town"},
            "base": {"kind": "community", "allot": "rotation"},
            "creditor": {"kind": "actor", "actor_kind": "town"},
            "use": {"kind": "leg", "leg_kind": leg_kind},
            "amount": {"kind": "task"},
            "terms": {"denomination": {"kind": "labour", "group": "man"}},
        }]);
        load(&[
            ("ruleset.json", manifest()),
            ("time.json", time()),
            ("money.json", money()),
            ("goods.json", goods.clone()),
            ("production.json", production()),
            ("markets.json", markets),
            ("society.json", society()),
            ("work.json", work),
            ("actors.json", actors()),
            ("holdings.json", holdings()),
            ("levies.json", json!({})),
            ("credit.json", json!({})),
            ("settlements.json", json!({})),
            ("population.json", population()),
        ])
        .map(|_| ())
        .map_err(|error| error.to_string())
    };
    assert_eq!(files(&goods("relay"), "road"), Ok(()));
    assert_eq!(
        files(&goods("cartage"), "road"),
        Err(
            "goods.json: restrictions[carters].duty: there is no labour obligation `cartage`"
                .to_owned()
        )
    );
    assert_eq!(
        files(&goods("relay"), "river"),
        Err(
            "work.json: labour_obligations[relay].use.leg_kind: there is no kind of leg `river`"
                .to_owned()
        )
    );
}

#[test]
fn the_kinds_of_gateway_that_goods_and_bonds_name_are_resolved_against_markets() {
    let goods = json!({
        "goods": [{"id": "wheat", "unit": "kilogram", "mass": 1000}],
        "restrictions": [{
            "id": "staple",
            "goods": ["wheat"],
            "act": "cross-gateway",
            "place": {"kind": "gateway", "gateway": "river-port"},
            "favoured": [{"kind": "members", "actor_kind": "merchants"}],
            "others": {"kind": "shut-out"},
        }],
    });
    let mut markets = markets_for(&goods, &money());
    let mut society = json!({
        "dimensions": [{"id": "freedom", "birth": {"kind": "mother"}, "default": "free"}],
        "scale": [{"share": 1000}],
        "statuses": [
            {"id": "free", "dimension": "freedom"},
            {"id": "slave", "dimension": "freedom", "bondable": true, "passes_to_children": false},
        ],
        "bonds": [{
            "id": "slavery",
            "status": "slave",
            "entry": [{"kind": "purchase", "gateways": ["river-port", "road-gate"]}],
            "price": {"terms": {"denomination": {"kind": "money"}}, "sums": [{"amount": 500}]},
            "outside_sale": {"gateways": ["sea-gate"]},
        }],
        "transitions": [
            {"id": "freed-at-death", "from": "slave", "to": "free", "prompt": {"kind": "master-death"}},
        ],
        "classes": [],
    });
    let files = |markets: &Value, society: &Value| {
        load(&[
            ("ruleset.json", manifest()),
            ("time.json", time()),
            ("money.json", money()),
            ("goods.json", goods.clone()),
            ("production.json", production()),
            ("markets.json", markets.clone()),
            ("society.json", society.clone()),
            ("work.json", work()),
            ("actors.json", actors()),
            ("holdings.json", holdings()),
            ("levies.json", json!({})),
            ("credit.json", json!({})),
            ("settlements.json", json!({})),
            ("population.json", population()),
        ])
        .map(|_| ())
        .map_err(|error| error.to_string())
    };
    assert_eq!(
        files(&markets, &society),
        Err(
            "goods.json: restrictions[staple].place.gateway: there is no kind of gateway \
             `river-port`"
                .to_owned()
        )
    );
    markets["gateways"] = json!([{"id": "river-port", "modes": ["barge"]}]);
    markets["carriage"] = json!({
        "walking_speed": 5000,
        "modes": [{"id": "barge", "legs": ["river"], "load": {"kind": "goods", "kilograms": 1000}, "crew": [{"occupation": "boatman", "persons": 1}], "speed": 20, "tariff": {"money": 1}}],
    });
    markets["legs"] = json!({"fielded": 250, "kinds": [{"id": "river", "water": true}]});
    assert_eq!(
        files(&markets, &society),
        Err(
            "society.json: bonds[slavery].entry[0].gateways[1]: there is no kind of gateway \
             `road-gate`"
                .to_owned()
        )
    );
    society["bonds"][0]["entry"][0]["gateways"] = json!(["river-port"]);
    assert_eq!(
        files(&markets, &society),
        Err(
            "society.json: bonds[slavery].outside_sale.gateways[0]: there is no kind of gateway \
             `sea-gate`"
                .to_owned()
        )
    );
    society["bonds"][0]["outside_sale"]["gateways"] = json!(["river-port"]);
    assert_eq!(files(&markets, &society), Ok(()));
}

#[test]
fn errors_name_their_file() {
    let read = LoadError::Read {
        file: ".".to_owned(),
        message: "denied".to_owned(),
    };
    assert_eq!(read.to_string(), ".: cannot read: denied");
}

#[test]
fn field_paths_join_keys_and_list_items() {
    let error = FieldError::new("", "m")
        .within("date")
        .within("[a]")
        .within("marks");
    assert_eq!(error.field, "marks[a].date");
}

#[test]
fn descriptions_are_unwrapped_into_paragraphs() {
    let mut json = json!({
        "description": "one\ntwo\n\nthree",
        "properties": {"description": {"description": "four\nfive"}},
        "anyOf": [{"description": "six\nseven"}],
    });
    unwrap_descriptions(&mut json);
    assert_eq!(
        json,
        json!({
            "description": "one two\n\nthree",
            "properties": {"description": {"description": "four five"}},
            "anyOf": [{"description": "six seven"}],
        })
    );
}

#[test]
fn the_schema_has_a_property_for_every_file() {
    let schema = schema();
    let properties: Vec<&str> = schema["properties"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let mut files: Vec<&str> = std::iter::once(MANIFEST_FILE)
        .chain(mechanisms::FILES.iter().copied())
        .collect();
    files.sort_unstable();
    assert_eq!(properties, files);
    assert_eq!(schema["required"].as_array().unwrap().len(), files.len());
    assert_eq!(schema["title"], "Tenure ruleset, format 1");
    assert_eq!(
        schema["$defs"]["Manifest"]["properties"]["format"]["const"],
        FORMAT
    );
    assert!(schema_text().ends_with("}\n"));
}
