use serde_json::{Value, json};

use crate::ruleset::actors::tests::{fixture, load, with};
use crate::ruleset::actors::{ActorsSection, Key};

/// Loads the fixture ruleset with the rules of the bakers' guild, the fixture's ninth kind of
/// actor, replaced by `rules`.
fn bakers(rules: Value) -> Result<(), String> {
    with("actors.json", "/actors/8/rules", rules)
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!(
        "actors.json: actors[bakers-guild].rules.{field}: {message}"
    ))
}

#[test]
fn the_rules_of_a_body_read_and_write_every_field() {
    let json = json!({
        "actors": [{
            "id": "bakers",
            "members": {"kind": "occupations", "occupations": ["baker"]},
            "rules": {
                "places": {
                    "count": {"switch": "dearth", "values": {"declared": 20}, "default": 24},
                    "input": {"good": "wheat", "quantity": 1000},
                },
                "tenants_excluded": true,
                "groups": 10,
                "entry": {
                    "apprentices": {"hire": "apprenticeship", "most": 2},
                    "descent": true,
                    "purchase": true,
                    "consent": {"refused": 100},
                },
                "ranks": ["yeomanry", "livery"],
                "head": "master",
                "wardens": ["warden"],
                "register": "clerk",
                "work": {"no_night_work": true, "closed": ["sunday"], "search_reaches_others": true},
                "status": "burgess",
                "key": "assessment",
                "joint": {"default": "arrears"},
                "land": {
                    "reallotment": {"years": 12, "land_kinds": ["arable"]},
                    "lets": {"tenure": "lease"},
                },
            },
            "authorisation": {"dissolved": {"switch": "sworn-associations", "values": ["suppressed"]}},
        }],
    });
    let section: ActorsSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
}

#[test]
fn only_a_body_has_rules() {
    let mut files = fixture();
    files.get_mut("actors.json").unwrap()["actors"][0]["rules"] = json!({});
    assert_eq!(
        load(&files),
        Err(
            "actors.json: actors[crown].rules: the kind has no members, so it is not a body and \
             has no rules of one"
                .to_owned()
        )
    );
}

#[test]
fn each_rule_fits_only_the_bodies_whose_members_it_is_for() {
    let commune = |rules: Value| {
        let mut files = fixture();
        files.get_mut("actors.json").unwrap()["actors"][5]["rules"] = rules;
        load(&files)
    };
    let not_a_craft = |field: &str, what: &str| {
        Err(format!(
            "actors.json: actors[commune].rules.{field}: its members are not the practitioners \
             of occupations, so it has no {what}"
        ))
    };
    assert_eq!(
        commune(json!({"places": {"count": 1}})),
        not_a_craft("places", "fixed places")
    );
    assert_eq!(
        commune(json!({"work": {"no_night_work": true}})),
        not_a_craft("work", "rules of work")
    );
    assert_eq!(
        commune(json!({"entry": {"apprentices": {"hire": "apprenticeship"}}})),
        not_a_craft("entry.apprentices", "apprentices")
    );
    assert_eq!(
        commune(json!({"entry": {"descent": true}})),
        not_a_craft("entry.descent", "entry by descent")
    );
    assert_eq!(
        commune(json!({"entry": {"purchase": true}})),
        not_a_craft("entry.purchase", "entry by purchase")
    );
    assert_eq!(
        bakers(json!({"entry": {"consent": {"refused": 100}}})),
        failure(
            "entry.consent",
            "its members do not hold under a tenure, so it has no transfer of a holding to \
             consent to"
        )
    );
}

#[test]
fn the_places_and_groups_of_a_body_are_checked() {
    assert_eq!(
        bakers(json!({"places": {"count": 0}})),
        failure("places.count", "a number of places is at least 1")
    );
    assert_eq!(
        bakers(json!({"places": {"count": {"switch": "nowhere", "values": {"a": 1}}}})),
        failure("places.count.switch", "there is no switch `nowhere`")
    );
    let input = |good: &str, quantity: Value| {
        bakers(json!({"places": {"count": 1, "input": {"good": good, "quantity": quantity}}}))
    };
    assert_eq!(
        input("nowhere", json!(1)),
        failure("places.input.good", "there is no good `nowhere`")
    );
    assert_eq!(
        input("bath", json!(1)),
        failure(
            "places.input.good",
            "`bath` is a flow good, which a place cannot give in a quantity"
        )
    );
    assert_eq!(
        input("wheat", json!(0)),
        failure("places.input.quantity", "a quantity is at least 1, not 0")
    );
    assert_eq!(input("wheat", json!(1000)), Ok(()));
    assert_eq!(
        bakers(json!({"groups": 1})),
        failure("groups", "a group of 1 does not guarantee another member")
    );
}

#[test]
fn the_entry_to_a_body_is_checked() {
    let entry = |entry: Value| bakers(json!({"entry": entry}));
    assert_eq!(
        entry(json!({})),
        failure("entry", "it gives no rule of entry")
    );
    let apprentices =
        |hire: &str, most: u32| entry(json!({"apprentices": {"hire": hire, "most": most}}));
    assert_eq!(
        apprentices("nowhere", 2),
        failure(
            "entry.apprentices.hire",
            "there is no term of hire `nowhere`"
        )
    );
    assert_eq!(
        apprentices("brewer-by-the-day", 2),
        failure(
            "entry.apprentices.hire",
            "`brewer-by-the-day` is a term of `brewer`, which the members do not practise"
        )
    );
    assert_eq!(
        apprentices("baker-by-the-day", 2),
        failure(
            "entry.apprentices.hire",
            "`baker-by-the-day` is not for a term worked, so no apprentice is bound on it"
        )
    );
    assert_eq!(
        apprentices("apprenticeship", 0),
        failure(
            "entry.apprentices.most",
            "a number of apprentices is at least 1"
        )
    );
    let village = |refused: u32| {
        with(
            "actors.json",
            "/actors/7/rules/entry/consent/refused",
            json!(refused),
        )
    };
    assert_eq!(
        village(0),
        Err(
            "actors.json: actors[village].rules.entry.consent.refused: a share is at least 1"
                .to_owned()
        )
    );
    assert_eq!(
        village(1001),
        Err(
            "actors.json: actors[village].rules.entry.consent.refused: 1001 is too large for a \
             share in thousandths, which is at most 1000"
                .to_owned()
        )
    );
}

#[test]
fn the_ranks_and_officers_of_a_body_are_checked() {
    assert_eq!(
        bakers(json!({"ranks": ["livery", "livery"]})),
        failure("ranks[1]", "`livery` is given twice")
    );
    assert_eq!(
        bakers(json!({"head": "mayor"})),
        failure("head", "`bakers-guild` has no office `mayor`")
    );
    assert_eq!(
        bakers(json!({"wardens": ["bakers-warden", "nowhere"]})),
        failure("wardens[1]", "`bakers-guild` has no office `nowhere`")
    );
    assert_eq!(
        bakers(json!({"head": "bakers-master", "register": "bakers-master"})),
        failure(
            "register",
            "`bakers-master` is already one of the body's officers"
        )
    );
}

#[test]
fn the_rules_of_work_and_status_of_a_body_are_checked() {
    assert_eq!(
        bakers(json!({"work": {}})),
        failure("work", "it sets no rule")
    );
    assert_eq!(
        bakers(json!({"work": {"closed": ["sunday", "sunday"]}})),
        failure("work.closed[1]", "`sunday` is given twice")
    );
    assert_eq!(
        bakers(json!({"work": {"closed": ["nowhere"]}})),
        failure("work.closed[0]", "there is no mark `nowhere`")
    );
    assert_eq!(
        bakers(json!({"status": "nowhere"})),
        failure("status", "there is no status `nowhere`")
    );
    assert_eq!(
        bakers(json!({"status": "slave"})),
        failure(
            "status",
            "`slave` is bondable, and membership confers no bond"
        )
    );
    let mut files = fixture();
    files.get_mut("actors.json").unwrap()["actors"][5]["rules"] = json!({"status": "noble"});
    assert_eq!(
        load(&files),
        Err(
            "actors.json: actors[commune].rules.status: its members hold `burgess` already, so \
             membership confers no status"
                .to_owned()
        )
    );
}

/// Loads the fixture ruleset with the rules of the village, the fixture's eighth kind of actor,
/// replaced by `rules`, which keep its head.
fn village(mut rules: Value) -> Result<(), String> {
    rules["head"] = json!("reeve");
    with("actors.json", "/actors/7/rules", rules)
}

fn village_failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!(
        "actors.json: actors[village].rules.{field}: {message}"
    ))
}

#[test]
fn each_key_reads_and_writes() {
    for key in [
        Key::Heads,
        Key::Households,
        Key::Assessment,
        Key::Frontage,
        Key::Band,
        Key::Wealth,
    ] {
        let json = serde_json::to_value(key).unwrap();
        assert_eq!(serde_json::from_value::<Key>(json).unwrap(), key);
    }
    assert_eq!(serde_json::to_value(Key::Heads).unwrap(), json!("heads"));
}

#[test]
fn joint_liability_is_checked() {
    assert_eq!(
        village(json!({"joint": {"default": "arrears"}})),
        village_failure(
            "joint",
            "it has no key by which the other members make good a member's failure"
        )
    );
    assert_eq!(
        bakers(json!({"key": "wealth", "joint": {"default": "forfeit"}})),
        failure(
            "joint.default",
            "its members do not hold under a tenure, so it has no holding to forfeit"
        )
    );
    assert_eq!(
        with("actors.json", "/actors/7/rules/head", Value::Null),
        Err(
            "actors.json: actors[village].rules.joint.default: it has no head to regrant a \
             forfeited holding"
                .to_owned()
        )
    );
    assert_eq!(
        bakers(json!({"key": "wealth", "joint": {"default": "arrears"}})),
        Ok(())
    );
}

#[test]
fn the_land_of_a_body_is_checked() {
    assert_eq!(
        village(json!({"land": {}})),
        village_failure("land", "it gives no rule of land")
    );
    let reallotment = |years: u32, land_kinds: Value| {
        village(json!({"land": {"reallotment": {"years": years, "land_kinds": land_kinds}}}))
    };
    assert_eq!(
        bakers(json!({"land": {"reallotment": {"years": 1, "land_kinds": ["arable"]}}})),
        failure(
            "land.reallotment",
            "its members do not hold under a tenure, so it has no holdings to reallot"
        )
    );
    assert_eq!(
        reallotment(0, json!(["arable"])),
        village_failure("land.reallotment.years", "a number of years is at least 1")
    );
    assert_eq!(
        reallotment(1, json!([])),
        village_failure("land.reallotment.land_kinds", "it reallots no kind of land")
    );
    assert_eq!(
        reallotment(1, json!(["arable", "arable"])),
        village_failure("land.reallotment.land_kinds[1]", "`arable` is given twice")
    );
    assert_eq!(
        reallotment(1, json!(["nowhere"])),
        village_failure(
            "land.reallotment.land_kinds[0]",
            "there is no kind of land `nowhere`"
        )
    );
    let mut files = fixture();
    files
        .get_mut("production.json")
        .unwrap()
        .pointer_mut("/land_use/kinds")
        .unwrap()
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "waste"}));
    files.get_mut("actors.json").unwrap()["actors"][7]["rules"]["land"] =
        json!({"reallotment": {"years": 1, "land_kinds": ["arable", "waste"]}});
    assert_eq!(
        load(&files),
        village_failure(
            "land.reallotment.land_kinds[1]",
            "`waste` is closed to all use, so no one holds it to reallot"
        )
    );
    assert_eq!(
        village(json!({"land": {"lets": {"tenure": "copyhold"}}})),
        village_failure(
            "land.lets.tenure",
            "no fund of `village` receives the dues and rents of its holdings under `copyhold`, \
             so the rent has nowhere to go"
        )
    );
    assert_eq!(
        bakers(json!({"land": {"lets": {"tenure": "lease"}}})),
        failure(
            "land.lets.tenure",
            "no fund of `bakers-guild` receives the dues and rents of its holdings under \
             `lease`, so the rent has nowhere to go"
        )
    );
}

#[test]
fn the_switch_that_dissolves_actors_without_authorisation_is_checked() {
    assert_eq!(
        with(
            "actors.json",
            "/actors/8/authorisation/dissolved/values/0",
            json!("revoked")
        ),
        Err(
            "actors.json: actors[bakers-guild].authorisation.dissolved.values[0]: `revoked` is \
             not a value of the switch `sworn-associations`"
                .to_owned()
        )
    );
}

#[test]
fn practising_an_occupation_requires_membership_only_of_a_body_of_its_practitioners() {
    assert_eq!(
        with("work.json", "/occupations/0/body", json!("brewers-guild")),
        Err(
            "work.json: occupations[baker].body: the members of `brewers-guild` are not the \
             practitioners of `baker`, so practising it cannot require membership of \
             `brewers-guild`"
                .to_owned()
        )
    );
    assert_eq!(
        with("work.json", "/occupations/0/body", json!("commune")),
        Err(
            "work.json: occupations[baker].body: the members of `commune` are not the \
             practitioners of `baker`, so practising it cannot require membership of `commune`"
                .to_owned()
        )
    );
}
