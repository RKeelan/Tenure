use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::{Gain, Grantee, Loss, PlayerRole, Price, SettlementKind, Standing, StandingScope};
use crate::ruleset::actors::tests::{fixture, load};

/// The fixture changed by `change`, loaded.
fn changed(change: impl FnOnce(&mut BTreeMap<String, Value>)) -> Result<(), String> {
    let mut files = fixture();
    change(&mut files);
    load(&files)
}

/// The fixture with the fields `fields` of the standing `charter` replaced, a field whose value
/// is null being removed.
fn charter(fields: Value) -> Result<(), String> {
    changed(|files| {
        let standing = &mut files.get_mut("settlements.json").unwrap()["standings"][0];
        for (field, value) in fields.as_object().unwrap() {
            if value.is_null() {
                standing.as_object_mut().unwrap().remove(field);
            } else {
                standing[field] = value.clone();
            }
        }
    })
}

/// The fixture with the kinds of settlement `kinds`.
fn kinds(kinds: Value) -> Result<(), String> {
    changed(|files| {
        files.get_mut("settlements.json").unwrap()["settlement_kinds"] = kinds;
    })
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!(
        "settlements.json: standings[charter].{field}: {message}"
    ))
}

/// A petition at a lump sum of 100 from the commune's chamber into the crown's treasury, with
/// the fields `fields` of the price replaced.
fn lump(fields: Value) -> Value {
    let mut price = json!({
        "kind": "lump",
        "money": 100,
        "from": {"kind": "fund", "fund": "chamber"},
        "fund": "treasury",
    });
    for (field, value) in fields.as_object().unwrap() {
        price[field] = value.clone();
    }
    json!({"kind": "petition", "price": price})
}

#[test]
fn a_standing_reads_and_writes_every_field() {
    let json = json!({
        "id": "charter",
        "held": ["granted"],
        "scope": "settlement",
        "suburbs": true,
        "radius": 10000,
        "grantor": "crown",
        "confirmed": true,
        "grantee": {"kind": "actor", "actor_kind": "commune"},
        "gained": [
            {"kind": "petition", "price": {"kind": "lump", "money": 100, "from": {"kind": "levy", "levy": "tallage"}, "fund": "treasury"}},
            {"kind": "petition", "price": {"kind": "yearly", "remittance": "fee-farm"}},
            {"kind": "foundation"},
            {"kind": "work", "work": "town-wall"},
        ],
        "requires": {"standings": ["market-right"], "households": 200, "offices": true},
        "lost": [
            {"kind": "revoked"},
            {"kind": "arrears", "terms": 3},
            {"kind": "offices"},
            {"kind": "market", "years": 3},
            {"kind": "work"},
            {"kind": "removal"},
        ],
        "player": ["seek", "give"],
    });
    let standing: Standing = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(standing.scope, StandingScope::Settlement);
    assert_eq!(
        standing.grantee,
        Some(Grantee::Actor {
            actor_kind: crate::document::Id::new("commune").unwrap()
        })
    );
    assert!(matches!(
        &standing.gained[1],
        Gain::Petition {
            price: Price::Yearly { .. }
        }
    ));
    assert_eq!(standing.lost[5], Loss::Removal {});
    assert_eq!(standing.player, [PlayerRole::Seek, PlayerRole::Give]);
    assert_eq!(serde_json::to_value(&standing).unwrap(), json);
    let ward: Grantee = serde_json::from_value(json!({"kind": "ward"})).unwrap();
    assert_eq!(ward, Grantee::Ward {});
    let scope: StandingScope = serde_json::from_value(json!("rural-unit")).unwrap();
    assert_eq!(scope, StandingScope::RuralUnit);
    let kind: SettlementKind = serde_json::from_value(json!({"id": "village"})).unwrap();
    assert!(kind.standings.is_empty());
}

#[test]
fn a_standing_is_a_switch_held_for_each_place() {
    assert_eq!(charter(json!({})), Ok(()));
    assert_eq!(
        changed(|files| {
            files.get_mut("settlements.json").unwrap()["standings"][0]["id"] = json!("borough");
        }),
        Err("settlements.json: standings[borough].id: there is no switch `borough`".to_owned())
    );
    assert_eq!(
        changed(|files| {
            let standing = &mut files.get_mut("settlements.json").unwrap()["standings"][0];
            standing["id"] = json!("coinage");
            standing["held"] = json!(["debased"]);
        }),
        Err(
            "settlements.json: standings[coinage].id: the switch `coinage` is not held for each \
             place"
                .to_owned()
        )
    );
}

#[test]
fn a_standing_is_held_under_some_values_of_its_switch() {
    assert_eq!(
        charter(json!({"held": []})),
        failure("held", "it gives no value")
    );
    assert_eq!(
        charter(json!({"held": ["granted", "granted"]})),
        failure("held[1]", "`granted` is given twice")
    );
    assert_eq!(
        charter(json!({"held": ["chartered"]})),
        failure(
            "held[0]",
            "`chartered` is not a value of the switch `charter`"
        )
    );
    assert_eq!(
        charter(json!({"held": ["none", "granted"]})),
        failure(
            "held",
            "it gives every value of the switch, so every place holds the standing"
        )
    );
}

#[test]
fn its_scope_radius_grantor_and_grantee_are_checked() {
    assert_eq!(
        charter(json!({"scope": "district"})),
        failure(
            "suburbs",
            "only a standing of settlements covers building outside the wall"
        )
    );
    assert_eq!(
        charter(json!({"radius": 0})),
        failure("radius", "a radius is at least 1")
    );
    assert_eq!(
        charter(json!({"grantor": "emperor"})),
        failure("grantor", "there is no kind of actor `emperor`")
    );
    assert_eq!(charter(json!({"confirmed": true})), Ok(()));
    assert_eq!(
        charter(json!({
            "grantor": null, "confirmed": true, "gained": null, "lost": null, "player": null,
        })),
        failure(
            "confirmed",
            "it has no grantor, so no overlord confirms a grant"
        )
    );
    assert_eq!(
        charter(json!({"grantee": {"kind": "actor", "actor_kind": "emperor"}})),
        failure("grantee.actor_kind", "there is no kind of actor `emperor`")
    );
    assert_eq!(
        charter(json!({"grantee": {"kind": "ward"}, "gained": null, "player": null})),
        failure(
            "grantee",
            "only a standing of districts is granted to a ward"
        )
    );
    assert_eq!(
        changed(|files| {
            let settlements = files.get_mut("settlements.json").unwrap();
            let standing = settlements["standings"][0].as_object_mut().unwrap();
            standing.remove("suburbs");
            standing.remove("gained");
            standing.remove("player");
            standing.insert("scope".to_owned(), json!("district"));
            standing.insert("grantee".to_owned(), json!({"kind": "ward"}));
            standing.insert("lost".to_owned(), json!([{"kind": "revoked"}]));
            settlements["settlement_kinds"] =
                json!([{"id": "town", "standings": ["charter"]}, {"id": "village"}]);
            settlements
                .as_object_mut()
                .unwrap()
                .remove("building_rules");
            settlements["hazards"][0]["event"]["response"]
                .as_array_mut()
                .unwrap()
                .retain(|response| response["from"]["kind"] != "householders");
        }),
        Ok(())
    );
}

#[test]
fn a_petition_needs_a_grantor_and_a_grantee_that_pay_and_receive_its_price() {
    let gained = |gain: Value| charter(json!({ "gained": [gain] }));
    assert_eq!(gained(lump(json!({}))), Ok(()));
    assert_eq!(
        charter(json!({"gained": [{"kind": "foundation"}, {"kind": "foundation"}]})),
        failure("gained[1]", "the way is given twice")
    );
    assert_eq!(
        charter(json!({"grantee": null})),
        failure(
            "gained[0]",
            "a petition needs a grantor and a grantee that is an actor"
        )
    );
    assert_eq!(
        gained(lump(json!({"money": 0}))),
        failure("gained[0].price.money", "a lump sum is at least 1, not 0")
    );
    assert_eq!(
        gained(lump(json!({"from": {"kind": "fund", "fund": "treasury"}}))),
        failure(
            "gained[0].price.from.fund",
            "the kind of actor `commune` has no fund `treasury`"
        )
    );
    assert_eq!(
        gained(lump(json!({"from": {"kind": "levy", "levy": "tallage"}}))),
        Ok(())
    );
    assert_eq!(
        gained(lump(json!({"from": {"kind": "levy", "levy": "poll-tax"}}))),
        failure(
            "gained[0].price.from.levy",
            "`poll-tax` is not an apportioned levy"
        )
    );
    assert_eq!(
        gained(lump(json!({"from": {"kind": "levy", "levy": "geld"}}))),
        failure("gained[0].price.from.levy", "there is no levy `geld`")
    );
    assert_eq!(
        gained(lump(json!({"fund": "chamber"}))),
        failure(
            "gained[0].price.fund",
            "the kind of actor `crown` has no fund `chamber`"
        )
    );
    assert_eq!(
        charter(json!({"gained": [{"kind": "work", "work": "town-wall"}], "player": null})),
        Ok(())
    );
    assert_eq!(
        charter(json!({"gained": [{"kind": "work", "work": "castle-wall"}], "player": null})),
        failure("gained[0].work", "there is no kind of work `castle-wall`")
    );
}

#[test]
fn a_yearly_sum_is_a_remittance_that_stands_for_the_standing() {
    let yearly = |remittance: &str| json!({"kind": "petition", "price": {"kind": "yearly", "remittance": remittance}});
    let stands_for = |standing: Value| {
        changed(|files| {
            files.get_mut("levies.json").unwrap()["remittances"][0]["stands_for"] = standing;
            files.get_mut("settlements.json").unwrap()["standings"][0]["gained"] =
                json!([yearly("fee-farm")]);
        })
    };
    assert_eq!(
        stands_for(json!({"kind": "standing", "standing": "charter"})),
        Ok(())
    );
    assert_eq!(
        stands_for(json!({"kind": "standing", "standing": "market-right"})),
        failure(
            "gained[0].price.remittance",
            "`fee-farm` does not stand for `charter`"
        )
    );
    assert_eq!(
        charter(json!({"gained": [yearly("tithe-farm")]})),
        failure(
            "gained[0].price.remittance",
            "there is no remittance `tithe-farm`"
        )
    );
}

#[test]
fn what_it_requires_is_something_declared() {
    let requires = |requires: Value| charter(json!({ "requires": requires }));
    assert_eq!(requires(json!({"standings": ["market-right"]})), Ok(()));
    assert_eq!(
        requires(json!({})),
        failure("requires", "it requires nothing")
    );
    assert_eq!(
        requires(json!({"standings": ["market-right", "market-right"]})),
        failure("requires.standings[1]", "`market-right` is given twice")
    );
    assert_eq!(
        requires(json!({"standings": ["charter"]})),
        failure(
            "requires.standings[0]",
            "a standing does not require itself"
        )
    );
    assert_eq!(
        requires(json!({"standings": ["see"]})),
        failure("requires.standings[0]", "there is no standing `see`")
    );
    assert_eq!(
        requires(json!({"households": 0})),
        failure(
            "requires.households",
            "a number of households is at least 1"
        )
    );
}

#[test]
fn each_way_it_is_lost_has_what_it_reads() {
    let lost = |loss: Value| charter(json!({ "lost": [loss] }));
    assert_eq!(
        charter(json!({"lost": [{"kind": "offices"}, {"kind": "offices"}]})),
        failure("lost[1]", "`offices` is given twice")
    );
    assert_eq!(
        charter(json!({
            "grantor": null, "lost": [{"kind": "revoked"}], "gained": null, "player": null,
        })),
        failure(
            "lost[0]",
            "it has no grantor, so no grantor or overlord revokes it"
        )
    );
    assert_eq!(
        lost(json!({"kind": "arrears", "terms": 2})),
        failure(
            "lost[0]",
            "it is not bought by a yearly sum, so it has no arrears"
        )
    );
    assert_eq!(
        changed(|files| {
            files.get_mut("levies.json").unwrap()["remittances"][0]["stands_for"] =
                json!({"kind": "standing", "standing": "charter"});
            let standing = &mut files.get_mut("settlements.json").unwrap()["standings"][0];
            standing["gained"] = json!([{"kind": "petition", "price": {"kind": "yearly", "remittance": "fee-farm"}}]);
            standing["lost"] = json!([{"kind": "arrears", "terms": 0}]);
        }),
        failure("lost[0].terms", "a number of terms is at least 1")
    );
    assert_eq!(
        lost(json!({"kind": "market", "years": 0})),
        failure("lost[0].years", "a number of years is at least 1")
    );
    assert_eq!(
        lost(json!({"kind": "work"})),
        failure("lost[0]", "it is not gained by a work, so it rests on none")
    );
}

#[test]
fn the_player_seeks_by_petition_and_gives_as_grantor() {
    assert_eq!(
        charter(json!({"player": ["seek", "seek"]})),
        failure("player[1]", "`seek` is given twice")
    );
    assert_eq!(
        charter(json!({"gained": [{"kind": "foundation"}]})),
        failure(
            "player[0]",
            "it is not gained by petition, so the player cannot seek it"
        )
    );
    assert_eq!(
        charter(json!({
            "grantor": null, "gained": null, "lost": null, "player": ["give"],
        })),
        failure(
            "player[0]",
            "it has no grantor, so the player cannot give it"
        )
    );
}

#[test]
fn a_kind_of_settlement_is_a_set_of_declared_standings_not_covered_by_an_earlier_kind() {
    assert_eq!(
        kinds(json!([
            {"id": "city", "standings": ["charter", "market-right"]},
            {"id": "town", "standings": ["charter"]},
            {"id": "village"},
            {"id": "hamlet", "standings": ["see"]},
        ])),
        Err(
            "settlements.json: settlement_kinds[hamlet].standings[0]: there is no standing `see`"
                .to_owned()
        )
    );
    assert_eq!(
        kinds(json!([{"id": "town", "standings": ["charter", "charter"]}])),
        Err(
            "settlements.json: settlement_kinds[town].standings[1]: `charter` is given twice"
                .to_owned()
        )
    );
    assert_eq!(
        kinds(json!([
            {"id": "town", "standings": ["charter"]},
            {"id": "city", "standings": ["market-right", "charter"]},
        ])),
        Err(
            "settlements.json: settlement_kinds[city]: `settlement_kinds[0]` applies wherever \
             this kind of settlement does, so this one never applies"
                .to_owned()
        )
    );
}

#[test]
fn a_lump_from_a_levy_is_paid_to_the_grantee_by_its_members() {
    let from_levy = |levy: &str, community: Option<Value>| {
        changed(|files| {
            if let Some(community) = community {
                let levies = &mut files.get_mut("levies.json").unwrap()["levies"];
                let found = levies
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|found| found["id"] == levy)
                    .unwrap();
                found["base"]["community"] = community;
            }
            files.get_mut("settlements.json").unwrap()["standings"][0]["gained"][0]["price"]["from"] =
                json!({"kind": "levy", "levy": levy});
        })
    };
    assert_eq!(from_levy("tallage", None), Ok(()));
    assert_eq!(
        from_levy("subsidy", None),
        failure(
            "gained[0].price.from.levy",
            "`subsidy` is not paid to the grantee, `commune`"
        )
    );
    assert_eq!(
        from_levy(
            "tallage",
            Some(json!({"kind": "body", "actor_kind": "ward"}))
        ),
        failure(
            "gained[0].price.from.levy",
            "`tallage` is apportioned among the members of `ward`, not of the grantee, `commune`"
        )
    );
}

#[test]
fn a_yearly_sum_is_paid_by_the_grantee_to_the_grantor() {
    let yearly = |remittance: usize, grantor: &str| {
        changed(|files| {
            let found = &mut files.get_mut("levies.json").unwrap()["remittances"][remittance];
            found["stands_for"] = json!({"kind": "standing", "standing": "charter"});
            let id = found["id"].clone();
            let standing = &mut files.get_mut("settlements.json").unwrap()["standings"][0];
            standing["grantor"] = json!(grantor);
            standing["gained"] = json!([{
                "kind": "petition",
                "price": {"kind": "yearly", "remittance": id},
            }]);
        })
    };
    assert_eq!(yearly(0, "crown"), Ok(()));
    assert_eq!(
        yearly(1, "crown"),
        failure(
            "gained[0].price.remittance",
            "`lordship-aid` is not paid by the grantee, `commune`, to the grantor, `crown`"
        )
    );
    assert_eq!(
        yearly(0, "lordship"),
        failure(
            "gained[0].price.remittance",
            "`fee-farm` is not paid by the grantee, `commune`, to the grantor, `lordship`"
        )
    );
}

#[test]
fn only_a_standing_held_by_an_actor_ends_with_its_removal() {
    assert_eq!(
        charter(json!({
            "scope": "district", "suburbs": null, "grantee": {"kind": "ward"},
            "gained": null, "player": null,
        })),
        failure(
            "lost[1]",
            "its grantee is not an actor, so no overlord removes the actor that holds it"
        )
    );
}

#[test]
fn standings_do_not_require_one_another_in_a_loop() {
    let requiring = |market: Value| {
        changed(|files| {
            let standings = &mut files.get_mut("settlements.json").unwrap()["standings"];
            standings[0]["requires"] = json!({"standings": ["market-right"]});
            standings[1]["requires"] = market;
        })
    };
    assert_eq!(requiring(json!({"households": 100})), Ok(()));
    assert_eq!(
        requiring(json!({"standings": ["charter"]})),
        failure(
            "requires.standings[0]",
            "`market-right` requires `charter`, directly or through other standings, so neither \
             can be gained"
        )
    );
}

#[test]
fn a_kind_of_settlement_has_standings_of_one_scope() {
    assert_eq!(
        changed(|files| {
            let settlements = files.get_mut("settlements.json").unwrap();
            settlements["standings"][1]["scope"] = json!("district");
            settlements["settlement_kinds"] = json!([
                {"id": "city", "standings": ["charter", "market-right"]},
                {"id": "village"},
            ]);
        }),
        Err(
            "settlements.json: settlement_kinds[city].standings[1]: `market-right` is held by \
             places of another scope than `charter`, so no place holds both"
                .to_owned()
        )
    );
}
