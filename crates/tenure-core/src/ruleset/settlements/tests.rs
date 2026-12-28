use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::ruleset::actors::tests::{fixture, load};

/// The item with the identifier `id` in the list `list`.
fn item<'a>(list: &'a mut Value, id: &str) -> &'a mut Value {
    list.as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|item| item["id"] == id)
        .unwrap()
}

/// The fixture changed by `change`, loaded.
fn changed(change: impl FnOnce(&mut BTreeMap<String, Value>)) -> Result<(), String> {
    let mut files = fixture();
    change(&mut files);
    load(&files)
}

/// The fixture with the form of the kind of work `work` replaced by `form`.
fn reformed(work: &str, form: Value) -> Result<(), String> {
    changed(|files| {
        item(
            &mut files.get_mut("settlements.json").unwrap()["works"],
            work,
        )["form"] = form;
    })
}

#[test]
fn the_fixture_loads_and_needs_the_section() {
    let mut files = fixture();
    assert_eq!(load(&files), Ok(()));
    files.remove("settlements.json");
    assert_eq!(
        load(&files),
        Err("settlements.json: the file is missing".to_owned())
    );
}

#[test]
fn the_kinds_of_work_that_triggers_read_are_resolved() {
    let condition = |work: &str, upkeep: bool| {
        changed(|files| {
            if !upkeep {
                let kind = item(
                    &mut files.get_mut("settlements.json").unwrap()["works"],
                    work,
                );
                kind.as_object_mut().unwrap().remove("upkeep");
                kind["condition"].as_object_mut().unwrap().remove("fall");
            }
            files.get_mut("time.json").unwrap()["switches"][0]["triggers"][0]["condition"] =
                json!({"kind": "work", "work_kind": work, "condition": {"below": 500}});
        })
    };
    assert_eq!(condition("town-wall", true), Ok(()));
    assert_eq!(
        condition("town-wall", false),
        Err("time.json: switches[dearth].triggers[dear-bread].condition.work_kind: `town-wall` has no yearly upkeep".into())
    );
    assert_eq!(
        condition("dyke", true),
        Err(
            "time.json: switches[dearth].triggers[dear-bread].condition.work_kind: there is no \
             kind of work `dyke`"
                .to_owned()
        )
    );
}

#[test]
fn the_kinds_of_work_that_land_needs_are_resolved() {
    let depends = |work: &str, upkeep: bool| {
        changed(|files| {
            if !upkeep {
                let kind = item(
                    &mut files.get_mut("settlements.json").unwrap()["works"],
                    work,
                );
                kind.as_object_mut().unwrap().remove("upkeep");
                kind["condition"].as_object_mut().unwrap().remove("fall");
            }
            let kinds = &mut files.get_mut("production.json").unwrap()["land_use"]["kinds"];
            item(kinds, "pasture")["depends_on"] =
                json!({"kind": "work", "work_kind": work, "reverts_to": "meadow"});
        })
    };
    assert_eq!(depends("town-wall", true), Ok(()));
    assert_eq!(
        depends("town-wall", false),
        Err("production.json: land_use.kinds[pasture].depends_on.work_kind: `town-wall` has no yearly upkeep".into())
    );
    assert_eq!(
        depends("dyke", true),
        Err(
            "production.json: land_use.kinds[pasture].depends_on.work_kind: there is no kind of \
             work `dyke`"
                .to_owned()
        )
    );
    let converted = |work: &str| {
        changed(|files| {
            let conversions =
                &mut files.get_mut("production.json").unwrap()["land_use"]["conversions"];
            item(conversions, "enclose")["work_kind"] = json!(work);
        })
    };
    assert_eq!(converted("paving"), Ok(()));
    assert_eq!(
        converted("dyke"),
        Err(
            "production.json: land_use.conversions[enclose].work_kind: there is no kind of work \
             `dyke`"
                .to_owned()
        )
    );
}

#[test]
fn a_kind_of_store_in_buildings_is_listed_by_a_building_type() {
    let cellar = |listed: bool| {
        changed(|files| {
            files.get_mut("markets.json").unwrap()["stores"]
                .as_array_mut()
                .unwrap()
                .push(json!({
                    "id": "cellar",
                    "attached": [{"kind": "depot"}, {"kind": "building"}],
                    "capacity": 1000,
                }));
            if listed {
                let works = &mut files.get_mut("settlements.json").unwrap()["works"];
                item(works, "cottage")["form"]["stores"] = json!([{"store": "cellar"}]);
            }
        })
    };
    assert_eq!(cellar(true), Ok(()));
    assert_eq!(
        cellar(false),
        Err(
            "markets.json: stores[cellar].attached[1]: no building type lists `cellar` among its \
             stores, so none lies in a building"
                .to_owned()
        )
    );
}

#[test]
fn the_dwellings_that_classes_seek_are_shares_of_building_types() {
    assert_eq!(
        changed(|files| {
            item(
                &mut files.get_mut("settlements.json").unwrap()["works"],
                "hotel",
            )["id"] = json!("inn");
        }),
        Err(
            "society.json: classes[great].dwellings[0].building_type: there is no kind of work \
             `hotel`"
                .to_owned()
        )
    );
    assert_eq!(
        reformed("hotel", json!({"kind": "water"})),
        Err(
            "society.json: classes[great].dwellings[0].building_type: `hotel` is not a building \
             type"
                .to_owned()
        )
    );
    assert_eq!(
        changed(|files| {
            let works = &mut files.get_mut("settlements.json").unwrap()["works"];
            item(works, "hotel")["form"]["shares"] = json!(["floor"]);
        }),
        Err(
            "society.json: classes[great].dwellings[0].share: `hotel` is not divided into \
             dwellings of the share `house`"
                .to_owned()
        )
    );
}

#[test]
fn the_buildings_of_institutions_and_the_works_of_labour_are_resolved() {
    assert_eq!(
        reformed("cathedral", json!({"kind": "fortification"})),
        Err(
            "work.json: institutional_households[chapter].building: `cathedral` is not a building \
             type"
                .to_owned()
        )
    );
    let used = |work: &str| {
        changed(|files| {
            let obligations = &mut files.get_mut("work.json").unwrap()["labour_obligations"];
            let mut walls = item(obligations, "watch").clone();
            walls["id"] = json!("wall-work");
            walls["use"] = json!({"kind": "work", "work": work});
            obligations.as_array_mut().unwrap().push(walls);
        })
    };
    assert_eq!(used("town-wall"), Ok(()));
    assert_eq!(
        used("dyke"),
        Err(
            "work.json: labour_obligations[wall-work].use.work: there is no kind of work \
             `dyke`"
                .to_owned()
        )
    );
}

#[test]
fn the_kinds_of_work_that_funds_name_are_resolved() {
    let fund = |change: &dyn Fn(&mut Value)| {
        changed(|files| {
            let actors = &mut files.get_mut("actors.json").unwrap()["actors"];
            change(item(&mut item(actors, "commune")["funds"], "box"));
        })
    };
    let charge = |purpose: Value| {
        fund(&|found| {
            found["charges"] = json!([{
                "id": "works",
                "amount": {"kind": "remainder"},
                "purpose": purpose.clone(),
            }]);
        })
    };
    assert_eq!(
        charge(json!({"kind": "upkeep", "work": "town-wall"})),
        Ok(())
    );
    assert_eq!(
        charge(json!({"kind": "upkeep", "work": "moat"})),
        Err(
            "actors.json: actors[commune].funds[box].charges[works].purpose.work: there is no \
             kind of work `moat`"
                .to_owned()
        )
    );
    assert_eq!(
        charge(json!({"kind": "building", "work": "moat"})),
        Err(
            "actors.json: actors[commune].funds[box].charges[works].purpose.work: there is no \
             kind of work `moat`"
                .to_owned()
        )
    );
    assert_eq!(
        fund(&|found| found["restriction"]["work"] = json!("moat")),
        Err(
            "actors.json: actors[commune].funds[box].restriction.work: there is no kind of work \
             `moat`"
                .to_owned()
        )
    );
    assert_eq!(
        fund(&|found| found["surplus"] = json!([{"kind": "build", "work": "moat"}])),
        Err(
            "actors.json: actors[commune].funds[box].surplus[0].work: there is no kind of work \
             `moat`"
                .to_owned()
        )
    );
}

#[test]
fn a_kind_without_yearly_upkeep_has_no_yearly_condition_loss() {
    let mut files = fixture();
    let works = &mut files.get_mut("settlements.json").unwrap()["works"];
    let wall = item(works, "town-wall");
    let upkeep = wall.as_object_mut().unwrap().remove("upkeep").unwrap();
    assert_eq!(
        load(&files),
        Err("settlements.json: works[town-wall].condition.fall: requires yearly upkeep".into())
    );

    let works = &mut files.get_mut("settlements.json").unwrap()["works"];
    let wall = item(works, "town-wall");
    wall["condition"].as_object_mut().unwrap().remove("fall");
    assert_eq!(load(&files), Ok(()));

    let works = &mut files.get_mut("settlements.json").unwrap()["works"];
    item(works, "town-wall")["upkeep"] = upkeep;
    assert_eq!(
        load(&files),
        Err(
            "settlements.json: works[town-wall].condition.fall: required with yearly upkeep".into()
        )
    );
}

#[test]
fn upkeep_references_require_yearly_upkeep() {
    let without_upkeep = |change: &dyn Fn(&mut BTreeMap<String, Value>)| {
        changed(|files| {
            let wall = item(
                &mut files.get_mut("settlements.json").unwrap()["works"],
                "town-wall",
            );
            wall.as_object_mut().unwrap().remove("upkeep");
            wall["condition"].as_object_mut().unwrap().remove("fall");
            change(files);
        })
    };
    let charge = |purpose| {
        without_upkeep(&|files| {
            let commune = item(
                &mut files.get_mut("actors.json").unwrap()["actors"],
                "commune",
            );
            item(&mut commune["funds"], "box")["charges"] = json!([{
                "id": "wall",
                "amount": {"kind": "remainder"},
                "purpose": {"kind": purpose, "work": "town-wall"},
            }]);
        })
    };
    assert_eq!(charge("building"), Ok(()));
    assert_eq!(
        charge("upkeep"),
        Err("actors.json: actors[commune].funds[box].charges[wall].purpose.work: `town-wall` has no yearly upkeep".into())
    );

    let labour = |upkeep| {
        without_upkeep(&|files| {
            let obligations = &mut files.get_mut("work.json").unwrap()["labour_obligations"];
            let mut walls = item(obligations, "watch").clone();
            walls["id"] = json!("wall-work");
            walls["use"] = json!({"kind": "work", "work": "town-wall", "upkeep": upkeep});
            obligations.as_array_mut().unwrap().push(walls);
        })
    };
    assert_eq!(labour(false), Ok(()));
    assert_eq!(
        labour(true),
        Err(
            "work.json: labour_obligations[wall-work].use.work: `town-wall` has no yearly upkeep"
                .into()
        )
    );
    assert_eq!(
        without_upkeep(&|files| {
            item(&mut files.get_mut("settlements.json").unwrap()["works"], "town-wall")["keeper"] =
                json!({"kind": "labour", "obligation": "watch"});
        }),
        Err("settlements.json: works[town-wall].keeper.obligation: a labour keeper requires yearly upkeep".into())
    );

    let kept_by = |keeper: Value, fund| {
        without_upkeep(&|files| {
            item(
                &mut files.get_mut("settlements.json").unwrap()["works"],
                "town-wall",
            )["keeper"] = keeper.clone();
            let deficits = &mut files.get_mut("credit.json").unwrap()["deficits"];
            let rule = if fund == "granary" {
                "granary-recourse"
            } else {
                "town-recourse"
            };
            item(deficits, rule)["steps"]
                .as_array_mut()
                .unwrap()
                .push(json!({"kind": "upkeep"}));
        })
    };
    let deficit = |fund| {
        let keeper = json!({"kind": "fund", "actor_kind": "commune", "fund": fund});
        kept_by(keeper, fund)
    };
    let unkept = Err("credit.json: deficits[granary-recourse].steps[2]: `granary` follows the rule but its works have no yearly upkeep".into());
    assert_eq!(deficit("chamber"), Ok(()));
    assert_eq!(deficit("granary"), unkept);
    let second = json!({
        "kind": "fund", "actor_kind": "crown", "fund": "treasury",
        "otherwise": {"actor_kind": "commune", "fund": "granary"},
    });
    assert_eq!(kept_by(second, "granary"), unkept);
}

#[test]
fn tolls_are_taken_at_works_that_goods_pass() {
    let toll = |work: &str| {
        changed(|files| {
            let levies = &mut files.get_mut("levies.json").unwrap()["levies"];
            item(levies, "pontage")["base"]["event"]["point"]["work"] = json!(work);
        })
    };
    assert_eq!(toll("gate"), Ok(()));
    assert_eq!(
        toll("moat"),
        Err(
            "levies.json: levies[pontage].base.event.point.work: there is no kind of work `moat`"
                .to_owned()
        )
    );
    for work in ["bridge", "causeway", "well"] {
        assert_eq!(toll(work), Ok(()));
    }
    for work in ["cottage", "market-place"] {
        assert_eq!(
            toll(work),
            Err(format!(
                "levies.json: levies[pontage].base.event.point.work: `{work}` stands on a parcel, \
                 which goods enter rather than pass"
            ))
        );
    }
    assert_eq!(
        toll("cesspit"),
        Err(
            "levies.json: levies[pontage].base.event.point.work: `cesspit` stands at a point, \
             on no route that goods pass"
                .to_owned()
        )
    );
}

#[test]
fn the_building_types_of_rents_are_resolved() {
    let rate = |at: usize, building_type: &str| {
        changed(|files| {
            let levies = &mut files.get_mut("levies.json").unwrap()["levies"];
            item(levies, "house-rent")["base"]["amount"]["rates"][at]["building_type"] =
                json!(building_type);
        })
    };
    assert_eq!(rate(0, "row-house"), Ok(()));
    assert_eq!(
        rate(1, "palace"),
        Err(
            "levies.json: levies[house-rent].base.amount.rates[1].building_type: there is no \
             kind of work `palace`"
                .to_owned()
        )
    );
    assert_eq!(
        rate(1, "bridge"),
        Err(
            "levies.json: levies[house-rent].base.amount.rates[1].building_type: `bridge` is not \
             a building type"
                .to_owned()
        )
    );
    assert_eq!(
        rate(0, "cottage"),
        Err(
            "levies.json: levies[house-rent].base.amount.rates[0].share: `cottage` is not \
             divided into dwellings of the share `room`"
                .to_owned()
        )
    );
}

#[test]
fn the_kinds_of_work_that_gifts_pay_for_are_resolved() {
    let gift = |id: &str, kind: Value| {
        changed(|files| {
            let gifts = &mut files.get_mut("levies.json").unwrap()["gifts"];
            item(gifts, id)["kind"] = kind;
        })
    };
    assert_eq!(
        gift(
            "bridge-work",
            json!({"kind": "benefaction", "pays_for": {"kind": "work", "work": "moat"}})
        ),
        Err(
            "levies.json: gifts[bridge-work].kind.pays_for.work: there is no kind of work `moat`"
                .to_owned()
        )
    );
    let endowed = |purpose: &str, restriction: &str| {
        gift(
            "chantry",
            json!({
                "kind": "endowment",
                "purpose": {"kind": "works", "work": purpose},
                "restriction": {"kind": "term", "years": 5, "work": restriction},
            }),
        )
    };
    assert_eq!(endowed("bridge", "bridge"), Ok(()));
    assert_eq!(
        endowed("moat", "bridge"),
        Err(
            "levies.json: gifts[chantry].kind.purpose.work: there is no kind of work `moat`"
                .to_owned()
        )
    );
    assert_eq!(
        endowed("bridge", "moat"),
        Err(
            "levies.json: gifts[chantry].kind.restriction.work: there is no kind of work `moat`"
                .to_owned()
        )
    );
}

#[test]
fn the_kinds_of_settlement_that_other_sections_name_are_declared() {
    use crate::ruleset::actors::tests::with;
    let unknown = |file: &str, field: &str| {
        Err(format!(
            "{file}: {field}: there is no kind of settlement `borough`"
        ))
    };
    let cases = [
        (
            "time.json",
            "/calendar/marks/3/settlement_kinds/0",
            "calendar.marks[market-day].settlement_kinds[0]",
        ),
        (
            "holdings.json",
            "/assessment/surveys/intervals/0/settlement_kinds/0",
            "assessment.surveys.intervals[0].settlement_kinds[0]",
        ),
        (
            "holdings.json",
            "/assessment/bands/0/settlement_kinds/0",
            "assessment.bands[0].settlement_kinds[0]",
        ),
        (
            "holdings.json",
            "/price/rates/0/settlement_kinds/0",
            "price.rates[0].settlement_kinds[0]",
        ),
        (
            "levies.json",
            "/levies/5/base/amount/rates/1/settlement_kinds/0",
            "levies[house-rent].base.amount.rates[1].settlement_kinds[0]",
        ),
        (
            "levies.json",
            "/levies/9/collection/0/settlement_kinds/0",
            "levies[tallage].collection[0].settlement_kinds[0]",
        ),
        (
            "credit.json",
            "/acts/1/settlement_kinds/0",
            "acts[lords-grace].settlement_kinds[0]",
        ),
    ];
    for (file, pointer, field) in cases {
        assert_eq!(with(file, pointer, json!("borough")), unknown(file, field));
    }
    assert_eq!(
        with(
            "work.json",
            "/terms_of_hire/5/pay/rates/0",
            json!({"season": "harvest-time", "settlement_kinds": ["borough"], "amount": 3000})
        ),
        unknown(
            "work.json",
            "terms_of_hire[porterage].pay.rates[0].settlement_kinds[0]"
        )
    );
    assert_eq!(
        with(
            "levies.json",
            "/levies/11/collection/values/granted",
            json!([
                {"settlement_kinds": ["borough"], "way": {"kind": "payer"}},
                {"way": {"kind": "payer"}},
            ])
        ),
        unknown(
            "levies.json",
            "levies[poll-tax].collection.values.granted[0].settlement_kinds[0]"
        )
    );
}

#[test]
fn the_standing_a_remittance_stands_for_is_declared() {
    use crate::ruleset::actors::tests::with;
    assert_eq!(
        with(
            "levies.json",
            "/remittances/0/stands_for",
            json!({"kind": "standing", "standing": "charter"})
        ),
        Ok(())
    );
    assert_eq!(
        with(
            "levies.json",
            "/remittances/0/stands_for",
            json!({"kind": "standing", "standing": "see"})
        ),
        Err(
            "levies.json: remittances[fee-farm].stands_for.standing: there is no standing `see`"
                .to_owned()
        )
    );
}

#[test]
fn the_places_of_forms_of_market_are_building_types_or_open_ground() {
    let held_at = |place: &str| {
        changed(|files| {
            let forms = &mut files.get_mut("markets.json").unwrap()["forms"];
            item(forms, "shop")["places"] = json!(["cottage", place]);
        })
    };
    assert_eq!(held_at("guildhall"), Ok(()));
    assert_eq!(
        held_at("forum"),
        Err("markets.json: forms[shop].places[1]: there is no kind of work `forum`".to_owned())
    );
    assert_eq!(
        held_at("bridge"),
        Err(
            "markets.json: forms[shop].places[1]: `bridge` is neither a building type nor open \
             ground, so no market is held there"
                .to_owned()
        )
    );
}
