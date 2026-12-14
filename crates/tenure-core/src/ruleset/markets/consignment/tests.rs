use serde_json::{Value, json};

use super::super::tests::{check, error, error_of, full, section};
use super::*;

/// The error from checking `full()` with the consignment at `at` changed by `change`.
fn consignment_error(at: usize, change: &dyn Fn(&mut Value)) -> FieldError {
    let mut json = full();
    change(&mut json["consignments"][at]);
    error_of(&json)
}

#[test]
fn consignments_are_read_and_found_by_identifier() {
    let json = full();
    check(&json).unwrap();
    let markets = section(&json);
    let id = |id: &str| Id::try_from(id).unwrap();
    let tribute = markets
        .consignment(&id("tribute-bran"), "consignment")
        .unwrap();
    assert!(matches!(tribute.origin, Origin::Collection { .. }));
    assert!(matches!(
        tribute.destination,
        Destination::OutsideMarket { .. }
    ));
    assert_eq!(tribute.commission.as_ref().unwrap().get(), 50);
    assert!(tribute.depots[0].purchase.is_some());
    let shipment = markets
        .consignment(&id("annona-shipment"), "consignment")
        .unwrap();
    assert!(matches!(shipment.carrier, Carrier::Fleet { .. }));
    assert!(matches!(shipment.quantity, ConsignedQuantity::Quota { .. }));
    let relay = markets
        .consignment(&id("wheat-relay"), "consignment")
        .unwrap();
    assert!(relay.depots[0].target.is_none() && relay.season.is_none());
    assert_eq!(
        markets
            .consignment(&id("tithe"), "consignment")
            .unwrap_err(),
        error("consignment", "there is no consignment `tithe`")
    );
}

#[test]
fn a_consignment_moves_a_stocked_good_under_a_declared_switch() {
    assert_eq!(
        consignment_error(0, &|consignment| consignment["when"]["switch"] =
            json!("war")),
        error(
            "consignments[tribute-bran].when.switch",
            "there is no switch `war`"
        )
    );
    assert_eq!(
        consignment_error(0, &|consignment| consignment["good"] = json!("well-water")),
        error(
            "consignments[tribute-bran].good",
            "`well-water` is a flow good, which is never carried"
        )
    );
    assert_eq!(
        consignment_error(0, &|consignment| consignment["good"] = json!("silver")),
        error(
            "consignments[tribute-bran].good",
            "`silver` is the money good, which is held as money at par (M5), not moved as a stock"
        )
    );
    assert_eq!(
        consignment_error(0, &|consignment| consignment["good"] = json!("cheese")),
        error(
            "consignments[tribute-bran].good",
            "there is no good `cheese`"
        )
    );
}

#[test]
fn the_origin_and_destination_are_declared_and_fit_the_good() {
    assert_eq!(
        consignment_error(1, &|consignment| {
            consignment["origin"] = json!({"kind": "store", "store_kind": "cellar"});
        }),
        error(
            "consignments[annona-shipment].origin.store_kind",
            "there is no kind of store `cellar`"
        )
    );
    assert_eq!(
        consignment_error(2, &|consignment| {
            consignment["origin"] = json!({"kind": "depot", "store_kind": "bin"});
        }),
        error(
            "consignments[wheat-relay].origin.store_kind",
            "the kind of store `bin` does not lie at depots"
        )
    );
    assert_eq!(
        consignment_error(1, &|consignment| {
            consignment["origin"] = json!({"kind": "gateway", "gateway_kind": "postern"});
        }),
        error(
            "consignments[annona-shipment].origin.gateway_kind",
            "there is no kind of gateway `postern`"
        )
    );
    assert_eq!(
        consignment_error(1, &|consignment| consignment["good"] = json!("bran")),
        error(
            "consignments[annona-shipment].origin.gateway_kind",
            "`bran` does not pass inward through gateways of the kind"
        )
    );
    assert_eq!(
        consignment_error(1, &|consignment| {
            consignment["destination"] = json!({"kind": "store", "store_kind": "cellar"});
        }),
        error(
            "consignments[annona-shipment].destination.store_kind",
            "there is no kind of store `cellar`"
        )
    );
    assert_eq!(
        consignment_error(0, &|consignment| {
            consignment["destination"]["outside_market"] = json!("bruges");
        }),
        error(
            "consignments[tribute-bran].destination.outside_market",
            "there is no outside market `bruges`"
        )
    );
    assert_eq!(
        consignment_error(0, &|consignment| {
            consignment["destination"]["outside_market"] = json!("rouen");
        }),
        error(
            "consignments[tribute-bran].destination.outside_market",
            "the outside market `rouen` does not buy `bran`"
        )
    );
}

#[test]
fn the_quantity_is_a_quota_a_share_or_what_stands_above_a_reserve() {
    assert_eq!(
        consignment_error(1, &|consignment| consignment["quantity"]["quantity"] =
            json!(0)),
        error(
            "consignments[annona-shipment].quantity.quantity",
            "a yearly quota is at least 1, not 0"
        )
    );
    assert_eq!(
        consignment_error(0, &|consignment| consignment["quantity"]["share"] =
            json!(1001)),
        error(
            "consignments[tribute-bran].quantity.share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        consignment_error(2, &|consignment| consignment["quantity"]["reserve"] =
            json!(-1)),
        error(
            "consignments[wheat-relay].quantity.reserve",
            "a reserve is at least 0, not -1"
        )
    );
}

#[test]
fn trips_are_made_in_a_season_by_a_carrier() {
    assert_eq!(
        consignment_error(0, &|consignment| consignment["season"] = json!("lent")),
        error(
            "consignments[tribute-bran].season",
            "there is no mark `lent`"
        )
    );
    assert_eq!(
        consignment_error(0, &|consignment| consignment["trips"] = json!(0)),
        error(
            "consignments[tribute-bran].trips",
            "a number of trips is at least 1"
        )
    );
    assert_eq!(
        consignment_error(1, &|consignment| consignment["carrier"]["mode"] =
            json!("galley")),
        error(
            "consignments[annona-shipment].carrier.mode",
            "there is no mode of carriage `galley`"
        )
    );
    assert_eq!(
        consignment_error(1, &|consignment| {
            consignment["carrier"] = json!({"kind": "payer", "distance": 1000});
        }),
        error(
            "consignments[annona-shipment].carrier",
            "only the payers of a levy carry it, so the origin is a levy's collection point"
        )
    );
    assert_eq!(
        consignment_error(0, &|consignment| consignment["carrier"]["distance"] =
            json!(0)),
        error(
            "consignments[tribute-bran].carrier.distance",
            "a distance in metres is at least 1"
        )
    );
    let mut json = full();
    json["consignments"][2]["carrier"] = json!({"kind": "owed", "obligation": "cartage"});
    check(&json).unwrap();
}

#[test]
fn a_depot_lies_on_the_way_and_buys_only_to_its_target() {
    assert_eq!(
        consignment_error(0, &|consignment| consignment["depots"][0]["store_kind"] =
            json!("bin")),
        error(
            "consignments[tribute-bran].depots[0].store_kind",
            "the kind of store `bin` does not lie at depots"
        )
    );
    assert_eq!(
        consignment_error(2, &|consignment| {
            consignment["depots"] = json!([{"store_kind": "relay"}, {"store_kind": "relay"}]);
        }),
        error(
            "consignments[wheat-relay].depots[1].store_kind",
            "`relay` is given twice"
        )
    );
    assert_eq!(
        consignment_error(0, &|consignment| {
            consignment["depots"][0]["target"]["when"]["switch"] = json!("war");
        }),
        error(
            "consignments[tribute-bran].depots[0].target.when.switch",
            "there is no switch `war`"
        )
    );
    assert_eq!(
        consignment_error(0, &|consignment| {
            consignment["depots"][0]["target"]["quantity"] = json!(0);
        }),
        error(
            "consignments[tribute-bran].depots[0].target.quantity",
            "a target stock is at least 1, not 0"
        )
    );
    assert_eq!(
        consignment_error(0, &|consignment| {
            consignment["depots"][0]
                .as_object_mut()
                .unwrap()
                .remove("target");
        }),
        error(
            "consignments[tribute-bran].depots[0].purchase",
            "a depot buys to make up a shortfall of its target stock, and it has none"
        )
    );
    assert_eq!(
        consignment_error(0, &|consignment| {
            consignment["depots"][0]["purchase"]["when"]["switch"] = json!("war");
        }),
        error(
            "consignments[tribute-bran].depots[0].purchase.when.switch",
            "there is no switch `war`"
        )
    );
}

#[test]
fn only_goods_sent_to_an_outside_market_are_sold_for_a_commission() {
    let message = "only goods sent to an outside market are sold, with proceeds and an agent's \
                   commission";
    assert_eq!(
        consignment_error(1, &|consignment| consignment["commission"] = json!(50)),
        error("consignments[annona-shipment].commission", message)
    );
    assert_eq!(
        consignment_error(1, &|consignment| consignment["proceeds"] =
            json!("treasury")),
        error("consignments[annona-shipment].proceeds", message)
    );
    assert_eq!(
        consignment_error(0, &|consignment| consignment["commission"] = json!(0)),
        error(
            "consignments[tribute-bran].commission",
            "a commission is at least 1"
        )
    );
}

#[test]
fn a_stockholding_rule_buys_exports_and_consigns_what_the_trade_allows() {
    let rule_error = |at: usize, change: &dyn Fn(&mut Value)| {
        let mut json = full();
        change(&mut json["stockholding"]["rules"][at]);
        error_of(&json)
    };
    // Rouen sells and buys wheat; nobody sells bran, and only the fair buys it.
    assert_eq!(
        rule_error(4, &|rule| rule["buy"] = json!([{"kind": "gateway"}])),
        error(
            "stockholding.rules[bran-tribute].buy[0]",
            "no outside market sells `bran`, so none is bought at a gateway"
        )
    );
    let mut json = full();
    json["outside_markets"][1]["goods"][0]["sells"] =
        json!({"price": {"kind": "fixed", "price": 1}});
    json["stockholding"]["rules"][4]["buy"] = json!([{"kind": "gateway"}]);
    json["stockholding"]["rules"][4]["export"] = json!(true);
    check(&json).unwrap();
    json["outside_markets"][1]["goods"][0]
        .as_object_mut()
        .unwrap()
        .remove("buys");
    for at in [0, 3] {
        json["consignments"][at]["destination"] = json!({"kind": "store", "store_kind": "granary"});
    }
    for key in ["commission", "proceeds"] {
        json["consignments"][0].as_object_mut().unwrap().remove(key);
    }
    assert_eq!(
        error_of(&json),
        error(
            "stockholding.rules[bran-tribute].export",
            "no outside market buys `bran`, so none is exported"
        )
    );
    let consign = |consignment: &str| json!({"kind": "consignment", "consignment": consignment});
    assert_eq!(
        rule_error(4, &|rule| rule["channel"]["values"]["normal"] =
            consign("tithe")),
        error(
            "stockholding.rules[bran-tribute].channel.values.normal.consignment",
            "there is no consignment `tithe`"
        )
    );
    let unlike_owner = "the consignment `bran-sale` moves the goods of the fund `tribute` of the \
                        actors of the kind `crown`, so the rule's owner is that kind of fund";
    assert_eq!(
        rule_error(4, &|rule| rule["owner"]["fund"] = json!("treasury")),
        error(
            "stockholding.rules[bran-tribute].channel.values.normal.consignment",
            unlike_owner
        )
    );
    assert_eq!(
        rule_error(4, &|rule| rule["owner"] = json!({"kind": "rural-unit"})),
        error(
            "stockholding.rules[bran-tribute].channel.values.normal.consignment",
            unlike_owner
        )
    );
    assert_eq!(
        rule_error(3, &|rule| {
            rule["channel"] = json!({
                "switch": "dearth",
                "values": {"declared": consign("wheat-relay")},
                "default": {"kind": "market"},
            });
        }),
        error(
            "stockholding.rules[salt-loans].channel.values.declared.consignment",
            "the consignment `wheat-relay` moves `wheat`, which the rule does not hold"
        )
    );
}

#[test]
fn a_channel_consigns_only_while_the_consignment_stands_and_from_the_rule_s_stock() {
    let rule_error = |change: &dyn Fn(&mut Value)| {
        let mut json = full();
        change(&mut json["stockholding"]["rules"][4]);
        error_of(&json)
    };
    let never = "the consignment `bran-sale` never stands while the rule lets its goods go into it";
    // The consignment stands only in a normal year, so not in a declared dearth.
    assert_eq!(
        rule_error(&|rule| {
            rule["channel"] = json!({
                "switch": "dearth",
                "values": {"declared": {"kind": "consignment", "consignment": "bran-sale"}},
                "default": {"kind": "market"},
            });
        }),
        error(
            "stockholding.rules[bran-tribute].channel.values.declared.consignment",
            never
        )
    );
    assert_eq!(
        rule_error(&|rule| {
            rule["channel"] = json!({
                "switch": "dearth",
                "values": {"normal": {"kind": "market"}},
                "default": {"kind": "consignment", "consignment": "bran-sale"},
            });
        }),
        error(
            "stockholding.rules[bran-tribute].channel.default.consignment",
            never
        )
    );
    let fixed = json!({"kind": "consignment", "consignment": "bran-sale"});
    assert_eq!(
        rule_error(&|rule| {
            rule["channel"] = fixed.clone();
            rule["when"] = json!({"switch": "dearth", "values": ["declared"]});
        }),
        error(
            "stockholding.rules[bran-tribute].channel.consignment",
            never
        )
    );
    // Under a condition on another switch, the two may stand together.
    let mut json = full();
    json["stockholding"]["rules"][4]["channel"] = fixed.clone();
    json["stockholding"]["rules"][4]["when"] = json!({"switch": "charter", "values": ["granted"]});
    check(&json).unwrap();
    assert_eq!(
        rule_error(
            &|rule| rule["channel"] = json!({"kind": "consignment", "consignment": "tribute-bran"})
        ),
        error(
            "stockholding.rules[bran-tribute].channel.consignment",
            "the consignment `tribute-bran` does not take its goods from a store or a depot, where \
             the rule's stock is held"
        )
    );
    // A consignment from a depot takes from the rule's stock too.
    let mut json = full();
    json["consignments"][3]["origin"] = json!({"kind": "depot", "store_kind": "relay"});
    check(&json).unwrap();
}

#[test]
fn goods_sold_outside_pass_outward_and_goods_from_a_gateway_come_by_its_modes() {
    let mut json = full();
    for gateway in json["gateways"].as_array_mut().unwrap() {
        gateway["outward"] = json!(["wheat"]);
    }
    assert_eq!(
        error_of(&json),
        error(
            "consignments[tribute-bran].destination.outside_market",
            "no kind of gateway lets `bran` pass outward"
        )
    );
    json["gateways"][1]["outward"] = json!(["wheat", "bran"]);
    check(&json).unwrap();
    assert_eq!(
        consignment_error(1, &|consignment| {
            consignment["carrier"] = json!({"kind": "hired", "mode": "drove"});
        }),
        error(
            "consignments[annona-shipment].carrier.mode",
            "the mode `drove` does not reach gateways of the kind `river-port`"
        )
    );
}
