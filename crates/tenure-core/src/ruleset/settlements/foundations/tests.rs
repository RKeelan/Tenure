use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::ruleset::actors::tests::{fixture, load};

/// The fixture with the foundation template at `at` changed by `change`, loaded.
fn foundation(at: usize, change: impl FnOnce(&mut Value)) -> Result<(), String> {
    let mut files = fixture();
    change(&mut files.get_mut("settlements.json").unwrap()["foundations"][at]);
    load(&files)
}

/// The fixture with the field at the JSON pointer `pointer` of `new-town` set to `value`, the
/// field being added if absent.
fn town(pointer: &str, value: Value) -> Result<(), String> {
    foundation(0, |found| set(found, pointer, value))
}

/// The fixture with the field at the JSON pointer `pointer` of `veterans-colony` set to
/// `value`, the field being added if absent.
fn colony(pointer: &str, value: Value) -> Result<(), String> {
    foundation(1, |found| set(found, pointer, value))
}

fn set(found: &mut Value, pointer: &str, value: Value) {
    let (parent, key) = pointer.rsplit_once('/').unwrap();
    let parent = found.pointer_mut(parent).unwrap();
    match parent {
        Value::Array(items) => items[key.parse::<usize>().unwrap()] = value,
        _ => parent[key] = value,
    }
}

fn failure(id: &str, field: &str, message: &str) -> Result<(), String> {
    Err(format!(
        "settlements.json: foundations[{id}].{field}: {message}"
    ))
}

/// The fixture changed by `change`, loaded.
fn changed(change: impl FnOnce(&mut BTreeMap<String, Value>)) -> Result<(), String> {
    let mut files = fixture();
    change(&mut files);
    load(&files)
}

#[test]
fn the_fixtures_foundations_load() {
    assert_eq!(foundation(0, |_| {}), Ok(()));
}

#[test]
fn a_foundation_names_a_declared_switch_and_founder() {
    assert_eq!(
        colony("/when/switch", json!("plague")),
        failure(
            "veterans-colony",
            "when.switch",
            "there is no switch `plague`"
        )
    );
    assert_eq!(
        town("/founder", json!("duke")),
        failure("new-town", "founder", "there is no kind of actor `duke`")
    );
}

#[test]
fn partners_are_other_kinds_given_once_leaving_the_founder_a_share() {
    assert_eq!(
        town("/partners/0/actor_kind", json!("lord")),
        failure(
            "new-town",
            "partners[0].actor_kind",
            "`lord` is the founder"
        )
    );
    assert_eq!(
        town("/partners/0/actor_kind", json!("duke")),
        failure(
            "new-town",
            "partners[0].actor_kind",
            "there is no kind of actor `duke`"
        )
    );
    assert_eq!(
        town(
            "/partners",
            json!([{"actor_kind": "abbey", "share": 1}, {"actor_kind": "abbey", "share": 1}])
        ),
        failure(
            "new-town",
            "partners[1].actor_kind",
            "`abbey` is given twice"
        )
    );
    assert_eq!(
        town(
            "/partners",
            json!([{"actor_kind": "abbey", "share": 600}, {"actor_kind": "crown", "share": 400}])
        ),
        failure(
            "new-town",
            "partners[1].share",
            "the partners' shares come to 1000 or more, leaving the founder none"
        )
    );
    assert!(
        town("/partners/0/share", json!(0))
            .unwrap_err()
            .contains("partners[0].share")
    );
}

#[test]
fn an_office_agent_is_the_founders_and_paid_by_a_grant() {
    let reeve = |founder: &str| {
        foundation(1, |found| {
            found["founder"] = json!(founder);
            found["agent"] = json!({"kind": "office", "office": "reeve"});
        })
    };
    assert_eq!(
        reeve("crown"),
        failure(
            "veterans-colony",
            "agent.office",
            "the kind of actor `crown` has no office `reeve`"
        )
    );
    assert_eq!(
        foundation(1, |found| {
            found["founder"] = json!("commune");
            found["agent"] = json!({"kind": "office", "office": "mayor"});
        }),
        failure(
            "veterans-colony",
            "agent.office",
            "no grant by `commune` is made with the office `mayor`, so it is paid by no holding"
        )
    );
    assert_eq!(reeve("village"), Ok(()));
}

#[test]
fn a_headship_is_a_declared_office_with_a_share_of_fines() {
    assert_eq!(
        town("/agent/office", json!("doge")),
        failure("new-town", "agent.office", "there is no office `doge`")
    );
    assert!(
        town("/agent/share", json!(1001))
            .unwrap_err()
            .contains("agent.share")
    );
    assert!(
        town("/agent/share", json!(0))
            .unwrap_err()
            .contains("agent.share")
    );
}

#[test]
fn a_facility_stands_on_a_parcel() {
    assert_eq!(
        colony("/agent/work", json!("bridge")),
        failure(
            "veterans-colony",
            "agent.work",
            "`bridge` does not stand on a parcel"
        )
    );
}

#[test]
fn the_land_is_come_by_somehow_each_way_once() {
    assert_eq!(
        town("/land", json!([])),
        failure("new-town", "land", "it gives no way to come by the land")
    );
    assert_eq!(
        town(
            "/land",
            json!([{"kind": "taken"}, {"kind": "taken", "admitted": true}])
        ),
        failure("new-town", "land[1]", "`taken` is given twice")
    );
}

#[test]
fn a_layout_has_lots_the_founder_grants_and_sites_on_parcels() {
    assert!(
        town("/layout/grid", json!(0))
            .unwrap_err()
            .contains("layout.grid")
    );
    assert_eq!(
        colony(
            "/layout",
            json!({"lots": {"unit": "arable", "area": 10000}})
        ),
        failure(
            "veterans-colony",
            "layout.lots",
            "no grant by `crown` is made at a foundation, so no lot is granted"
        )
    );
    assert!(
        town("/layout/lots/area", json!(0))
            .unwrap_err()
            .contains("layout.lots.area")
    );
    assert_eq!(
        town("/layout/lots/quarters/0/status", json!("helot")),
        failure(
            "new-town",
            "layout.lots.quarters[0].status",
            "there is no status `helot`"
        )
    );
    assert_eq!(
        town(
            "/layout/lots/quarters",
            json!([{"status": "burgess", "area": 1}, {"status": "burgess", "area": 2}])
        ),
        failure(
            "new-town",
            "layout.lots.quarters[1].status",
            "`burgess` is given twice"
        )
    );
    assert!(
        town("/layout/lots/quarters/0/area", json!(0))
            .unwrap_err()
            .contains("layout.lots.quarters[0].area")
    );
    assert_eq!(
        town("/layout/reserved", json!(["house", "house"])),
        failure("new-town", "layout.reserved[1]", "`house` is given twice")
    );
    assert_eq!(
        town("/layout/reserved", json!(["town-wall"])),
        failure(
            "new-town",
            "layout.reserved[0]",
            "`town-wall` does not stand on a parcel"
        )
    );
}

#[test]
fn a_package_begins_with_standings_of_the_place_gained_by_foundation() {
    assert_eq!(
        town("/package/standings", json!(["franchise", "franchise"])),
        failure(
            "new-town",
            "package.standings[1]",
            "`franchise` is given twice"
        )
    );
    assert_eq!(
        town("/package/standings", json!(["liberties"])),
        failure(
            "new-town",
            "package.standings[0]",
            "there is no standing `liberties`"
        )
    );
    assert_eq!(
        town("/founds", json!("district")),
        failure(
            "new-town",
            "package.standings[0]",
            "`franchise` is held by places of another scope than those founded"
        )
    );
    assert_eq!(
        town("/package/standings", json!(["franchise", "charter"])),
        failure(
            "new-town",
            "package.standings[1]",
            "`charter` is not gained by foundation"
        )
    );
    for field in ["exemption", "build_within"] {
        assert!(
            town(&format!("/package/{field}"), json!(0))
                .unwrap_err()
                .contains(&format!("package.{field}"))
        );
    }
}

#[test]
fn a_standing_gained_by_foundation_begins_some_package() {
    assert_eq!(
        town("/package/standings", json!([])),
        Err(
            "settlements.json: standings[franchise].gained: it is gained by foundation, and no \
             foundation's package begins with it"
                .to_owned()
        )
    );
}

#[test]
fn an_outlay_names_declared_works_and_conversions_once() {
    assert_eq!(
        town("/outlay/works/0/work", json!("aqueduct")),
        failure(
            "new-town",
            "outlay.works[0].work",
            "there is no kind of work `aqueduct`"
        )
    );
    assert_eq!(
        town("/outlay/works/1/work", json!("town-wall")),
        failure(
            "new-town",
            "outlay.works[1].work",
            "`town-wall` is given twice"
        )
    );
    assert!(
        town("/outlay/works/0/count", json!(0))
            .unwrap_err()
            .contains("outlay.works[0].count")
    );
    assert_eq!(
        town("/outlay/clear/0/conversion", json!("assart")),
        failure(
            "new-town",
            "outlay.clear[0].conversion",
            "there is no conversion of land `assart`"
        )
    );
    assert_eq!(
        town(
            "/outlay/clear",
            json!([{"conversion": "enclose", "hectares": 1}, {"conversion": "enclose", "hectares": 1}])
        ),
        failure(
            "new-town",
            "outlay.clear[1].conversion",
            "`enclose` is given twice"
        )
    );
    assert!(
        town("/outlay/clear/0/hectares", json!(0))
            .unwrap_err()
            .contains("outlay.clear[0].hectares")
    );
}

#[test]
fn settlers_come_somehow_each_way_once() {
    assert_eq!(
        town("/settlers", json!([])),
        failure(
            "new-town",
            "settlers",
            "it gives no way to people the place"
        )
    );
    assert_eq!(
        town("/settlers", json!([{"kind": "offer"}, {"kind": "offer"}])),
        failure("new-town", "settlers[1]", "`offer` is given twice")
    );
}

#[test]
fn a_discharge_is_from_the_founders_institution_to_a_new_household() {
    let discharge = |settlers: Value| colony("/settlers/0", settlers);
    assert_eq!(
        discharge(json!({"kind": "discharge", "institution": "garrison", "fund": "treasury"})),
        Ok(())
    );
    assert_eq!(
        discharge(json!({"kind": "discharge", "institution": "legion"})),
        failure(
            "veterans-colony",
            "settlers[0].institution",
            "there is no kind of institutional household `legion`"
        )
    );
    assert_eq!(
        discharge(json!({"kind": "discharge", "institution": "chapter"})),
        failure(
            "veterans-colony",
            "settlers[0].institution",
            "`chapter` is not kept by the founder `crown`"
        )
    );
    assert_eq!(
        discharge(json!({"kind": "discharge", "institution": "garrison"})),
        failure(
            "veterans-colony",
            "settlers[0].fund",
            "the exit from `garrison` pays a bounty, and no fund pays it"
        )
    );
    assert_eq!(
        discharge(json!({"kind": "discharge", "institution": "garrison", "fund": "purse"})),
        failure(
            "veterans-colony",
            "settlers[0].fund",
            "the kind of actor `crown` has no fund `purse`"
        )
    );
    let exit = |exit: Value, settlers: Value| {
        changed(|files| {
            files.get_mut("work.json").unwrap()["institutional_households"][2]["exit"] = exit;
            files.get_mut("settlements.json").unwrap()["foundations"][1]["settlers"][0] = settlers;
        })
    };
    assert_eq!(
        exit(
            json!({"to": {"kind": "household"}, "grant": "veterans-lots"}),
            json!({"kind": "discharge", "institution": "garrison", "fund": "treasury"})
        ),
        failure(
            "veterans-colony",
            "settlers[0].fund",
            "the exit from `garrison` pays no bounty"
        )
    );
    assert_eq!(
        exit(
            json!({"to": {"kind": "household"}, "grant": "veterans-lots"}),
            json!({"kind": "discharge", "institution": "garrison"})
        ),
        Ok(())
    );
    assert_eq!(
        foundation(1, |found| {
            found["founder"] = json!("commune");
            found["settlers"][0] = json!({"kind": "discharge", "institution": "hotel-dieu"});
        }),
        failure(
            "veterans-colony",
            "settlers[0].institution",
            "a member who leaves `hotel-dieu` goes to no new household here with a bounty or a \
             grant"
        )
    );
}

#[test]
fn a_quota_service_or_trade_names_declared_keys() {
    assert_eq!(
        colony("/settlers/0/actor_kind", json!("crown")),
        Err(
            "settlements.json: foundations[veterans-colony].settlers[0].actor_kind: the kind of \
             actor `crown` has no members, so it is not a body"
                .to_owned()
        )
    );
    assert!(
        colony("/settlers/0/households", json!(0))
            .unwrap_err()
            .contains("settlers[0].households")
    );
    assert_eq!(
        colony("/settlers/1/statuses", json!([])),
        failure(
            "veterans-colony",
            "settlers[1].statuses",
            "it names no status"
        )
    );
    assert_eq!(
        colony("/settlers/1/statuses", json!(["free", "free"])),
        failure(
            "veterans-colony",
            "settlers[1].statuses[1]",
            "`free` is given twice"
        )
    );
    assert_eq!(
        colony("/settlers/1/statuses", json!(["helot"])),
        failure(
            "veterans-colony",
            "settlers[1].statuses[0]",
            "there is no status `helot`"
        )
    );
    assert_eq!(
        town("/settlers/1/occupations", json!([])),
        failure(
            "new-town",
            "settlers[1].occupations",
            "it names no occupation"
        )
    );
    assert_eq!(
        town("/settlers/1/occupations", json!(["smith", "smith"])),
        failure(
            "new-town",
            "settlers[1].occupations[1]",
            "`smith` is given twice"
        )
    );
    assert_eq!(
        town("/settlers/1/occupations", json!(["alchemist"])),
        failure(
            "new-town",
            "settlers[1].occupations[0]",
            "there is no occupation `alchemist`"
        )
    );
}

#[test]
fn a_kind_that_grants_at_a_foundation_founds_with_a_template() {
    assert_eq!(
        changed(|files| {
            files
                .get_mut("settlements.json")
                .unwrap()
                .as_object_mut()
                .unwrap()
                .remove("foundations");
            files.get_mut("settlements.json").unwrap()["standings"][2]["gained"] = json!([]);
            files.insert("generation.json".into(), json!({}));
        }),
        Err(
            "holdings.json: grants[burgesses-lots].occasion: it is made at a foundation by `lord`, \
             which founds with no foundation template"
                .to_owned()
        )
    );
}
