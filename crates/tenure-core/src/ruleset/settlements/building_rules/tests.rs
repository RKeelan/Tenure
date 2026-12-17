use serde_json::{Value, json};

use crate::ruleset::actors::tests::{fixture, load};

/// The fixture with the building rule `town-ordinance` changed by `change`, loaded.
fn town(change: impl FnOnce(&mut Value)) -> Result<(), String> {
    let mut files = fixture();
    change(&mut files.get_mut("settlements.json").unwrap()["building_rules"][1]);
    load(&files)
}

/// The fixture with the field at the JSON pointer `pointer` of `town-ordinance` set to `value`,
/// the field being added if absent.
fn set(pointer: &str, value: Value) -> Result<(), String> {
    town(|rule| {
        let (parent, key) = pointer.rsplit_once('/').unwrap();
        let parent = rule.pointer_mut(parent).unwrap();
        match parent {
            Value::Array(items) => items[key.parse::<usize>().unwrap()] = value,
            _ => parent[key] = value,
        }
    })
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!(
        "settlements.json: building_rules[town-ordinance].{field}: {message}"
    ))
}

#[test]
fn the_fixtures_building_rules_load() {
    assert_eq!(town(|_| {}), Ok(()));
}

#[test]
fn a_rule_names_a_declared_switch_kind_of_actor_and_standing() {
    assert_eq!(
        set("/when/switch", json!("plague")),
        failure("when.switch", "there is no switch `plague`")
    );
    assert_eq!(
        set(
            "/over",
            json!({"kind": "jurisdiction", "actor_kind": "duke"})
        ),
        failure("over.actor_kind", "there is no kind of actor `duke`")
    );
    assert_eq!(
        set("/over/standing", json!("staple")),
        failure("over.standing", "there is no standing `staple`")
    );
}

#[test]
fn a_rule_of_a_standing_needs_a_grantee_that_is_an_actor() {
    let mut files = fixture();
    let charter = files.get_mut("settlements.json").unwrap()["standings"][0]
        .as_object_mut()
        .unwrap();
    for field in ["grantee", "lost", "player"] {
        charter.remove(field);
    }
    charter.insert("gained".into(), json!([{"kind": "foundation"}]));
    assert_eq!(
        load(&files),
        failure(
            "over.standing",
            "the standing `charter` is not granted to an actor, whose rule it would be"
        )
    );
}

#[test]
fn a_height_names_a_declared_rank_once_and_gives_centimetres_or_storeys() {
    assert_eq!(
        set("/limits/heights/0/rank", json!("avenue")),
        failure("limits.heights[0].rank", "there is no street rank `avenue`")
    );
    assert_eq!(
        set("/limits/heights/1/rank", json!("main")),
        failure("limits.heights[1].rank", "`main` is given twice")
    );
    assert_eq!(
        set("/limits/heights/0", json!({"rank": "main"})),
        failure(
            "limits.heights[0]",
            "it gives neither centimetres nor storeys"
        )
    );
    assert!(
        set("/limits/heights/1/centimetres", json!(0))
            .unwrap_err()
            .contains("limits.heights[1].centimetres")
    );
}

#[test]
fn a_material_allowed_is_one_for_the_part() {
    assert_eq!(
        set("/limits/roof", json!(["stone"])),
        failure("limits.roof[0]", "`stone` is not a material for a roof")
    );
    assert_eq!(
        set("/limits/wall", json!(["timber", "marble"])),
        failure("limits.wall[1]", "there is no material `marble`")
    );
    assert_eq!(
        set("/limits/statuses/0/roof", json!(["thatch", "stone"])),
        failure(
            "limits.statuses[0].roof[1]",
            "`stone` is not a material for a roof"
        )
    );
}

#[test]
fn a_status_is_declared_given_once_and_limits_something() {
    assert_eq!(
        set("/limits/statuses/0/status", json!("baron")),
        failure("limits.statuses[0].status", "there is no status `baron`")
    );
    assert_eq!(
        town(|rule| {
            let forms = rule["limits"]["statuses"][0].clone();
            rule["limits"]["statuses"]
                .as_array_mut()
                .unwrap()
                .push(forms);
        }),
        failure("limits.statuses[1].status", "`burgess` is given twice")
    );
    assert_eq!(
        set("/limits/statuses/0", json!({"status": "burgess"})),
        failure(
            "limits.statuses[0]",
            "it limits neither storeys, roof nor bays"
        )
    );
    assert!(
        set("/limits/statuses/0/bays", json!(0))
            .unwrap_err()
            .contains("limits.statuses[0].bays")
    );
}

#[test]
fn shares_lie_between_one_and_a_thousand() {
    assert!(
        set("/limits/coverage", json!(1001))
            .unwrap_err()
            .contains("limits.coverage")
    );
    assert!(
        set("/compliance", json!(0))
            .unwrap_err()
            .contains("town-ordinance].compliance")
    );
    assert!(
        set("/encroachment/ground/share", json!(1001))
            .unwrap_err()
            .contains("encroachment.ground.share")
    );
}

#[test]
fn a_front_is_a_work_of_a_street_segment() {
    assert_eq!(
        set("/limits/fronts/0/work", json!("well")),
        failure(
            "limits.fronts[0].work",
            "`well` is not a property of a street segment"
        )
    );
}

#[test]
fn a_gap_is_at_least_a_decimetre() {
    assert!(
        set("/limits/separation/decimetres", json!(0))
            .unwrap_err()
            .contains("limits.separation.decimetres")
    );
    assert_eq!(
        set("/limits/separation", json!({"kind": "detached"})),
        Ok(())
    );
}

#[test]
fn a_barred_work_is_declared_once() {
    assert_eq!(
        set("/limits/barred", json!(["cesspit", "cesspit"])),
        failure("limits.barred[1]", "`cesspit` is given twice")
    );
    assert_eq!(
        set("/limits/barred", json!(["tannery"])),
        failure("limits.barred[0]", "there is no kind of work `tannery`")
    );
}

#[test]
fn a_distance_is_of_a_work_at_a_point() {
    assert_eq!(
        set("/limits/distances/0/work", json!("well")),
        failure(
            "limits.distances[0].work",
            "`well` is not a work at a point"
        )
    );
    assert_eq!(
        town(|rule| {
            rule["limits"]["distances"]
                .as_array_mut()
                .unwrap()
                .push(json!({"work": "cesspit", "decimetres": 10}));
        }),
        failure("limits.distances[1].work", "`cesspit` is given twice")
    );
    assert!(
        set("/limits/distances/0/decimetres", json!(0))
            .unwrap_err()
            .contains("limits.distances[0].decimetres")
    );
}

#[test]
fn equipment_is_a_kept_good_given_once_for_each_keeper() {
    assert_eq!(
        set("/limits/equipment/1/by", json!("household")),
        failure(
            "limits.equipment[1].good",
            "`bucket` is given twice for the same keeper"
        )
    );
    assert_eq!(
        set("/limits/equipment/0/good", json!("well-water")),
        failure(
            "limits.equipment[0].good",
            "`well-water` is a flow good, which is never kept"
        )
    );
    assert_eq!(
        set("/limits/equipment/0/good", json!("ladder")),
        failure("limits.equipment[0].good", "there is no good `ladder`")
    );
    assert!(
        set("/limits/equipment/0/quantity", json!(0))
            .unwrap_err()
            .contains("limits.equipment[0].quantity")
    );
}

#[test]
fn a_change_is_given_once_with_only_its_own_fields() {
    assert_eq!(
        set("/changes/1/change", json!("join")),
        failure("changes[1].change", "`join` is given twice")
    );
    assert_eq!(
        set("/changes/0/frontage", json!(40)),
        failure("changes[0].frontage", "only `divide` gives `frontage`")
    );
    assert_eq!(
        set("/changes/0/jurisdiction", json!("lordship")),
        failure(
            "changes[0].jurisdiction",
            "only `outside` gives `jurisdiction`"
        )
    );
    assert_eq!(
        set("/changes/0/security", json!(true)),
        failure("changes[0].security", "only `demolition` gives `security`")
    );
    assert_eq!(
        set("/changes/2/jurisdiction", json!("duke")),
        failure(
            "changes[2].jurisdiction",
            "there is no kind of actor `duke`"
        )
    );
}

#[test]
fn a_refused_change_has_no_consent_or_security() {
    assert_eq!(
        set("/changes/1/consent", json!("commune")),
        failure(
            "changes[1].consent",
            "the change is refused, so no consent allows it"
        )
    );
    assert_eq!(
        set("/changes/3/allowed", json!(false)),
        failure(
            "changes[3].security",
            "demolition is refused, so no security is given for it"
        )
    );
}

#[test]
fn a_change_names_a_declared_kind_of_actor_and_levy() {
    assert_eq!(
        town(|rule| rule["changes"][0]["consent"] = json!("duke")),
        failure("changes[0].consent", "there is no kind of actor `duke`")
    );
    assert_eq!(
        set("/changes/1/levy", json!("window-tax")),
        failure("changes[1].levy", "there is no levy `window-tax`")
    );
    assert!(
        town(
            |rule| rule["changes"][0] = json!({"change": "divide", "allowed": true, "frontage": 0})
        )
        .unwrap_err()
        .contains("changes[0].frontage")
    );
}

#[test]
fn encroachment_tolerates_something_on_declared_ranks() {
    assert_eq!(
        set("/encroachment", json!({})),
        failure("encroachment", "it tolerates no encroachment")
    );
    assert_eq!(
        set("/encroachment/streets/0/rank", json!("avenue")),
        failure(
            "encroachment.streets[0].rank",
            "there is no street rank `avenue`"
        )
    );
    for field in ["decade", "floor"] {
        assert!(
            set(&format!("/encroachment/streets/0/{field}"), json!(0))
                .unwrap_err()
                .contains(&format!("encroachment.streets[0].{field}"))
        );
    }
    for field in ["streets/0/fee", "streets/0/clearance", "ground/fee"] {
        assert!(
            set(&format!("/encroachment/{field}"), json!(0))
                .unwrap_err()
                .contains(&format!(
                    "encroachment.{}",
                    field.replace("/0/", "[0].").replace('/', ".")
                ))
        );
    }
}

#[test]
fn a_replanning_names_declared_ranks_and_statuses() {
    assert_eq!(
        set("/after_hazard/widen/0/rank", json!("avenue")),
        failure(
            "after_hazard.widen[0].rank",
            "there is no street rank `avenue`"
        )
    );
    assert!(
        set("/after_hazard/widen/0/decimetres", json!(0))
            .unwrap_err()
            .contains("after_hazard.widen[0].decimetres")
    );
    assert!(
        set("/after_hazard/firebreaks", json!(0))
            .unwrap_err()
            .contains("after_hazard.firebreaks")
    );
    assert_eq!(
        set("/after_hazard/moved", json!(["slave", "slave"])),
        failure("after_hazard.moved[1]", "`slave` is given twice")
    );
    assert_eq!(
        set("/after_hazard/moved", json!(["helot"])),
        failure("after_hazard.moved[0]", "there is no status `helot`")
    );
    assert_eq!(set("/after_hazard", json!({"kind": "rebuild"})), Ok(()));
}
