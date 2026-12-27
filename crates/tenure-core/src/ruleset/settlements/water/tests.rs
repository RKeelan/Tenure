use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::{OutletServes, WaterKind, WaterRole};
use crate::ruleset::actors::tests::{fixture, load};

/// The fixture changed by `change`, loaded.
fn changed(change: impl FnOnce(&mut BTreeMap<String, Value>)) -> Result<(), String> {
    let mut files = fixture();
    change(&mut files);
    load(&files)
}

/// The fixture with the field at the JSON pointer `pointer` of the water networks' rules set to
/// `value`, the field being added if absent.
fn water(pointer: &str, value: Value) -> Result<(), String> {
    changed(|files| {
        let found = &mut files.get_mut("settlements.json").unwrap()["water"];
        let (parent, key) = pointer.rsplit_once('/').unwrap();
        let parent = found.pointer_mut(parent).unwrap();
        match parent {
            Value::Array(items) => items[key.parse::<usize>().unwrap()] = value,
            _ => parent[key] = value,
        }
    })
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("settlements.json: water.{field}: {message}"))
}

#[test]
fn the_fixtures_water_loads() {
    assert_eq!(changed(|_| {}), Ok(()));
}

#[test]
fn a_channels_losses_are_shares_of_its_flow() {
    for pointer in ["/kinds/3/role/loss", "/kinds/3/role/staffed/share"] {
        assert!(
            water(pointer, json!(0))
                .unwrap_err()
                .contains("kinds[aqueduct].role")
        );
        assert!(
            water(pointer, json!(1001))
                .unwrap_err()
                .contains("kinds[aqueduct].role")
        );
    }
    assert_eq!(
        water("/kinds/3/role/loss", json!(900)),
        failure(
            "kinds[aqueduct].role",
            "its losses come to more than all its flow"
        )
    );
    assert!(
        water("/kinds/3/role/staffed/posts", json!(0))
            .unwrap_err()
            .contains("kinds[aqueduct].role.staffed.posts")
    );
    assert_eq!(
        water("/kinds/3/role/staffed/occupation", json!("plumber")),
        failure(
            "kinds[aqueduct].role.staffed.occupation",
            "there is no occupation `plumber`"
        )
    );
}

#[test]
fn a_navigable_channel_is_a_leg_on_water() {
    assert_eq!(
        water("/kinds/4/role/navigation/leg_kind", json!("towpath")),
        failure(
            "kinds[canal].role.navigation.leg_kind",
            "there is no kind of leg `towpath`"
        )
    );
    assert_eq!(
        water("/kinds/4/role/navigation/leg_kind", json!("road")),
        failure(
            "kinds[canal].role.navigation.leg_kind",
            "`road` is not a leg on water"
        )
    );
    assert!(
        water("/kinds/4/role/navigation/flow", json!(0))
            .unwrap_err()
            .contains("kinds[canal].role.navigation.flow")
    );
}

#[test]
fn a_facility_outlet_serves_a_flow_good() {
    assert_eq!(
        water("/kinds/5/role/serves/good", json!("wine")),
        failure(
            "kinds[fountain].role.serves.good",
            "`wine` is not a flow good"
        )
    );
    assert_eq!(
        water("/kinds/5/role/serves/good", json!("nectar")),
        failure(
            "kinds[fountain].role.serves.good",
            "there is no good `nectar`"
        )
    );
}

#[test]
fn households_fetch_a_good_at_a_facility_outlet_unless_it_says_otherwise() {
    let outlet = |serves: Value| {
        json!({
            "id": "tank",
            "role": { "kind": "outlet", "serves": serves, "class": "public" }
        })
    };
    let given = [
        (json!({"kind": "facility", "good": "well-water"}), true),
        (
            json!({"kind": "facility", "good": "well-water", "drawn": false}),
            false,
        ),
    ];
    for (serves, expected) in given {
        assert_eq!(water("/kinds/5/role/serves", serves.clone()), Ok(()));
        let json = outlet(serves);
        let kind: WaterKind = serde_json::from_value(json.clone()).unwrap();
        let WaterRole::Outlet {
            serves: OutletServes::Facility { drawn, .. },
            ..
        } = &kind.role
        else {
            panic!("{kind:?} is not a facility");
        };
        assert_eq!(*drawn, expected);
        assert_eq!(serde_json::to_value(&kind).unwrap(), json);
    }
    // Nobody fetches anything from the land that an outlet waters.
    let land = outlet(json!({"kind": "land", "drawn": false}));
    assert!(serde_json::from_value::<WaterKind>(land).is_err());
}

#[test]
fn an_allotment_by_priority_ranks_every_class_of_outlet_once() {
    assert_eq!(
        water("/allotment/classes", json!([])),
        failure("allotment.classes", "it names no class")
    );
    assert_eq!(
        water("/allotment/classes", json!(["public", "grant", "public"])),
        failure("allotment.classes[2]", "`public` is given twice")
    );
    assert_eq!(
        water("/allotment/classes", json!(["public", "grant"])),
        failure(
            "allotment.classes",
            "the outlets of `bath-cistern` are of the class `institution`, which it does not rank"
        )
    );
    assert_eq!(water("/allotment", json!({"kind": "head"})), Ok(()));
    assert_eq!(water("/allotment", json!({"kind": "shares"})), Ok(()));
}

#[test]
fn grants_fees_and_cuts_name_declared_keys_once() {
    assert_eq!(
        water("/grants/fee", json!("water-gift")),
        failure("grants.fee", "there is no levy `water-gift`")
    );
    assert_eq!(
        water("/grants/lapses", json!(["death", "death"])),
        failure("grants.lapses[1]", "`death` is given twice")
    );
    assert_eq!(
        water("/fees/0", json!("water-gift")),
        failure("fees[0]", "there is no levy `water-gift`")
    );
    assert_eq!(
        water("/fees", json!(["water-rate", "water-rate"])),
        failure("fees[1]", "`water-rate` is given twice")
    );
    assert_eq!(
        water("/cut", json!(["command", "command"])),
        failure("cut[1]", "`command` is given twice")
    );
}

#[test]
fn a_grants_fee_is_a_due_on_the_holdings_the_city_names() {
    // The tithe is a due with no tenure, as the grant's fee is.
    assert_eq!(water("/grants/fee", json!("tithe")), Ok(()));
    // The landgable is a due on every burgage, and the water rate a direct levy.
    for levy in ["landgable", "water-rate"] {
        assert_eq!(
            water("/grants/fee", json!(levy)),
            failure(
                "grants.fee",
                &format!(
                    "`{levy}` is not a due on the holdings that the city document names, which \
                     a grant's holder owes"
                )
            )
        );
    }
}

#[test]
fn a_heavy_drawers_fee_is_a_direct_levy_on_establishments_of_one_kind() {
    // The brewing licence is a direct levy on brewhouses, and the water rate on bathhouses.
    assert_eq!(
        water("/fees", json!(["water-rate", "brewing-licence"])),
        Ok(())
    );
    // The landgable is a due, and the aid a direct levy on households.
    for levy in ["landgable", "aid"] {
        assert_eq!(
            water("/fees/0", json!(levy)),
            failure(
                "fees[0]",
                &format!("`{levy}` is not a direct levy on establishments")
            )
        );
    }
    let result = changed(|files| {
        let levies = files.get_mut("levies.json").unwrap()["levies"]
            .as_array_mut()
            .unwrap();
        let licence = levies
            .iter_mut()
            .find(|levy| levy["id"] == "brewing-licence")
            .unwrap();
        licence["base"]["payer"]["establishment_kind"] = json!("bathhouse");
        files.get_mut("settlements.json").unwrap()["water"]["fees"] =
            json!(["water-rate", "brewing-licence"]);
    });
    assert_eq!(
        result,
        failure(
            "fees[1]",
            "`brewing-licence` is laid on `bathhouse`, which already pays `water-rate`"
        )
    );
}

#[test]
fn effects_name_kinds_of_water_of_their_role() {
    let effect = |effect: Value| {
        changed(|files| {
            files.get_mut("settlements.json").unwrap()["works"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|work| work["id"] == "well")
                .unwrap()["effects"] = json!([effect]);
        })
    };
    assert_eq!(
        effect(json!({"kind": "source", "source": "spring"})),
        Ok(())
    );
    assert_eq!(
        effect(json!({"kind": "source", "source": "geyser"})),
        Err(
            "settlements.json: works[well].effects[0].source: there is no kind of water `geyser`"
                .to_owned()
        )
    );
    assert_eq!(
        effect(json!({"kind": "source", "source": "canal"})),
        Err(
            "settlements.json: works[well].effects[0].source: `canal` is a kind of water that is \
             not a source"
                .to_owned()
        )
    );
    assert_eq!(
        effect(json!({"kind": "channel", "channel": "river"})),
        Err(
            "settlements.json: works[well].effects[0].channel: `river` is a kind of water that \
             is not a channel"
                .to_owned()
        )
    );
}

#[test]
fn the_water_sources_of_production_are_kinds_of_source() {
    let production = |change: &dyn Fn(&mut Value)| {
        changed(|files| change(files.get_mut("production.json").unwrap()))
    };
    assert_eq!(
        production(&|json| {
            json["harvest_variation"]["sources"] = json!([{
                "source": "fountain", "variation": 200, "floor": 300, "persistence": 100,
                "region": "paris-basin", "correlation": 900
            }]);
        }),
        Err(
            "production.json: harvest_variation.sources[0].source: `fountain` is a kind of water \
             that is not a source"
                .to_owned()
        )
    );
    assert_eq!(
        production(&|json| {
            json["land_use"]["conversions"][0]["water"] = json!({"source": "lake", "share": 100});
        })
        .map_err(|error| error.contains(".water.source: there is no kind of water `lake`")),
        Err(true)
    );
    assert_eq!(
        production(&|json| {
            json["land_use"]["kinds"][1]["depends_on"] =
                json!({"kind": "water", "source": "harbour", "reverts_to": "arable"});
        }),
        Err(
            "production.json: land_use.kinds[vineyard].depends_on.source: `harbour` is a kind of \
             water that is not a source"
                .to_owned()
        )
    );
}
