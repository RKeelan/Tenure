use serde_json::{Value, json};

use super::super::tests::{check, error, error_of, full, section};
use super::*;

/// `full()` with the stockholding rule at `at` changed by `change`.
fn rule_changed(at: usize, change: &dyn Fn(&mut Value)) -> Value {
    let mut json = full();
    change(&mut json["stockholding"]["rules"][at]);
    json
}

/// The error from checking `full()` with the stockholding rule at `at` changed by `change`.
fn rule_error(at: usize, change: &dyn Fn(&mut Value)) -> FieldError {
    error_of(&rule_changed(at, change))
}

#[test]
fn stockholding_rules_are_read_in_order() {
    let json = full();
    check(&json).unwrap();
    let markets = section(&json);
    let stockholding = markets.stockholding.as_ref().unwrap();
    assert_eq!(stockholding.response.get(), 1000);
    let ids: Vec<&str> = stockholding
        .rules
        .iter()
        .map(|rule| rule.id.as_str())
        .collect();
    assert_eq!(
        ids,
        [
            "household-grain",
            "corn-merchant",
            "annona",
            "salt-loans",
            "bran-tribute"
        ]
    );
    let household = stockholding.rules.get("household-grain").unwrap();
    assert!(household.recourse && household.good.is_none());
    let keep = household.keep.as_ref().unwrap();
    assert!(keep.consumption && keep.seed);
    let merchant = stockholding.rules.get("corn-merchant").unwrap();
    assert_eq!(
        merchant.buy,
        [Purchase::AfterHarvest {}, Purchase::Gateway {}]
    );
    assert!(merchant.export);
    let Some(Release::Paced {
        multiplier: Some(multiplier),
        ..
    }) = &merchant.release
    else {
        panic!("the merchant's release is paced with a multiplier");
    };
    assert_eq!(multiplier.get("declared").unwrap().get(), 3000);
    let annona = stockholding.rules.get("annona").unwrap();
    assert_eq!(
        annona.channel.as_ref().unwrap().get("normal"),
        Some(&Channel::Market {})
    );
    assert!(matches!(
        &stockholding.rules.get("bran-tribute").unwrap().owner,
        Owner::Fund { fund, .. } if fund.as_str() == "tribute"
    ));
}

#[test]
fn the_response_to_price_is_at_most_a_thousandfold() {
    let mut json = full();
    json["stockholding"]["response"] = json!(1_000_001);
    assert_eq!(
        error_of(&json),
        error(
            "stockholding.response",
            "1000001 is too large for a response in thousandths, which is at most 1000000"
        )
    );
    assert_eq!(
        rule_error(1, &|rule| rule["release"]["response"] = json!(1_000_001)),
        error(
            "stockholding.rules[corn-merchant].release.response",
            "1000001 is too large for a response in thousandths, which is at most 1000000"
        )
    );
    assert_eq!(
        rule_error(1, &|rule| {
            rule["release"]["multiplier"] =
                json!({"switch": "dearth", "values": {"declared": 0}, "default": 1000});
        }),
        error(
            "stockholding.rules[corn-merchant].release.multiplier.values.declared",
            "a factor is at least 1"
        )
    );
}

#[test]
fn a_rule_applies_to_one_stocked_good_or_one_need() {
    let field = |field: &str| format!("stockholding.rules[corn-merchant].{field}");
    assert_eq!(
        rule_error(1, &|rule| rule["need"] = json!("bread-grain")),
        error(
            &field("need"),
            "a rule applies to a good or to a need, not to both"
        )
    );
    assert_eq!(
        rule_error(1, &|rule| {
            rule.as_object_mut().unwrap().remove("good");
        }),
        error(
            &field("good"),
            "a rule applies to a good or to a need, and it names neither"
        )
    );
    assert_eq!(
        rule_error(1, &|rule| rule["good"] = json!("cheese")),
        error(&field("good"), "there is no good `cheese`")
    );
    assert_eq!(
        rule_error(1, &|rule| rule["good"] = json!("well-water")),
        error(
            &field("good"),
            "`well-water` is a flow good, which is never stocked"
        )
    );
    assert_eq!(
        rule_error(1, &|rule| rule["good"] = json!("silver")),
        error(
            &field("good"),
            "`silver` is the money good, which is held as money at par (M5), not as a stock to \
             sell"
        )
    );
    assert_eq!(
        rule_error(0, &|rule| rule["need"] = json!("relish")),
        error(
            "stockholding.rules[household-grain].need",
            "there is no need `relish`"
        )
    );
    assert_eq!(
        rule_error(2, &|rule| rule["when"] =
            json!({"switch": "plague", "values": ["on"]})),
        error(
            "stockholding.rules[annona].when.switch",
            "there is no switch `plague`"
        )
    );
}

#[test]
fn seed_is_kept_of_a_crop_seed_and_a_reserve_is_days_or_a_share() {
    assert_eq!(
        rule_error(4, &|rule| rule["keep"] = json!({"seed": true})),
        error(
            "stockholding.rules[bran-tribute].keep.seed",
            "`bran` is the seed of no crop, so none is kept for sowing"
        )
    );
    let keep_error = |keep: Value| rule_error(2, &|rule| rule["keep"] = keep.clone());
    let field = |field: &str| format!("stockholding.rules[annona].keep.{field}");
    assert_eq!(
        keep_error(json!({"reserve": {"kind": "days", "days": 0}})),
        error(&field("reserve.days"), "a number of days is at least 1")
    );
    assert_eq!(
        keep_error(json!({"reserve": {"kind": "share", "share": 0}})),
        error(&field("reserve.share"), "a share of receipts is at least 1")
    );
    assert_eq!(
        keep_error(json!({"reserve": {"kind": "share", "share": 1001}})),
        error(
            &field("reserve.share"),
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        keep_error(json!({"turnover": 100})),
        error(&field("turnover"), "there is no reserve to turn over")
    );
    let reserve = json!({"kind": "days", "days": 365});
    assert_eq!(
        keep_error(json!({"reserve": reserve, "turnover": 0})),
        error(&field("turnover"), "a turnover is at least 1")
    );
    assert_eq!(
        keep_error(json!({"reserve": reserve, "turnover": 1001})),
        error(
            &field("turnover"),
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
}

#[test]
fn each_way_of_buying_is_given_once_and_fits_the_rule() {
    assert_eq!(
        rule_error(1, &|rule| rule["buy"][1] = json!({"kind": "after-harvest"})),
        error(
            "stockholding.rules[corn-merchant].buy[1]",
            "`after-harvest` is given twice"
        )
    );
    assert_eq!(
        rule_error(4, &|rule| rule["buy"] = json!([{"kind": "after-harvest"}])),
        error(
            "stockholding.rules[bran-tribute].buy[0]",
            "no crop yields `bran`, so there is no harvest to buy after"
        )
    );
    let mut json = full();
    json["stockholding"]["rules"][0]["buy"] = json!([{"kind": "after-harvest"}]);
    json["stockholding"]["rules"][2]["buy"]
        .as_array_mut()
        .unwrap()
        .insert(0, json!({"kind": "gateway"}));
    json["stockholding"]["rules"][1]["release"] = json!({"kind": "paced"});
    check(&json).unwrap();
    let public = json!({"kind": "public", "price": {"kind": "sum", "price": 25}, "limit": 1000});
    assert_eq!(
        rule_error(0, &|rule| {
            rule["owner"] = json!({"kind": "fund", "actor_kind": "crown", "fund": "treasury"});
            rule["buy"] = json!([public]);
        }),
        error(
            "stockholding.rules[household-grain].buy[0]",
            "a public stock buys at a price of a good, so the rule is for a good, not a need"
        )
    );
    assert_eq!(
        rule_error(1, &|rule| rule["buy"] = json!([public])),
        error(
            "stockholding.rules[corn-merchant].buy[0]",
            "a public stock buys from a fund, so the rule's owner is a kind of fund"
        )
    );
    let buy_error = |purchase: Value| rule_error(2, &|rule| rule["buy"] = json!([purchase]));
    let field = |field: &str| format!("stockholding.rules[annona].buy[0].{field}");
    assert_eq!(
        buy_error(json!({"kind": "public", "price": {"kind": "sum", "price": 0}, "limit": 1000})),
        error(
            &field("price.price.money"),
            "0 is not a price, which is at least 1 base unit"
        )
    );
    assert_eq!(
        buy_error(
            json!({"kind": "public", "price": {"kind": "market", "factor": 0}, "limit": 1000})
        ),
        error(&field("price.factor"), "a factor is at least 1")
    );
    assert_eq!(
        buy_error(json!({"kind": "public", "price": {"kind": "sum", "price": 25}, "limit": 0})),
        error(&field("limit"), "a yearly limit is at least 1, not 0")
    );
    // A thousandth of a base unit for a million kilograms rounds to nothing for a gram.
    let mut json = full();
    json["prices"][2]["reference"] = json!({"money": 1, "per": 1_000_000});
    let rule = &mut json["stockholding"]["rules"][4];
    rule["owner"] = json!({"kind": "fund", "actor_kind": "crown", "fund": "treasury"});
    rule["buy"] =
        json!([{"kind": "public", "price": {"kind": "multiple", "factor": 1}, "limit": 1000}]);
    assert_eq!(
        error_of(&json),
        error(
            "stockholding.rules[bran-tribute].buy[0].price.factor",
            "1 thousandths of the reference price is not a price the simulation holds: it is \
             2^31 base units or more for an item, or rounds to nothing for a thousandth of a unit"
        )
    );
}

#[test]
fn a_public_release_sells_a_good_from_a_fund_above_a_threshold() {
    let public = json!({
        "kind": "public",
        "threshold": {"kind": "multiple", "factor": 1500},
        "price": {"kind": "sum", "price": 30},
    });
    assert_eq!(
        rule_error(0, &|rule| {
            rule["owner"] = json!({"kind": "fund", "actor_kind": "crown", "fund": "treasury"});
            rule["release"] = public.clone();
        }),
        error(
            "stockholding.rules[household-grain].release",
            "a public stock sells at a price of a good, so the rule is for a good, not a need"
        )
    );
    assert_eq!(
        rule_error(1, &|rule| rule["release"] = public.clone()),
        error(
            "stockholding.rules[corn-merchant].release",
            "a public stock sells from a fund, so the rule's owner is a kind of fund"
        )
    );
    assert_eq!(
        rule_error(2, &|rule| rule["release"]["threshold"]["factor"] = json!(0)),
        error(
            "stockholding.rules[annona].release.threshold.factor",
            "a factor is at least 1"
        )
    );
    assert_eq!(
        rule_error(3, &|rule| rule["release"]["threshold"]["price"] = json!(0)),
        error(
            "stockholding.rules[salt-loans].release.threshold.price.money",
            "0 is not a price, which is at least 1 base unit"
        )
    );
    assert_eq!(
        rule_error(2, &|rule| rule["release"]["price"]["factor"] =
            json!(1_000_001)),
        error(
            "stockholding.rules[annona].release.price.factor",
            "1000001 is too large for a factor in thousandths, which is at most 1000000"
        )
    );
}

#[test]
fn a_switched_channel_names_a_declared_switch() {
    assert_eq!(
        rule_error(2, &|rule| rule["channel"]["switch"] = json!("plague")),
        error(
            "stockholding.rules[annona].channel.switch",
            "there is no switch `plague`"
        )
    );
}

#[test]
fn an_owner_has_one_rule_for_a_good_under_any_values_of_the_switches() {
    let message = |earlier: &str, good: &str| {
        format!(
            "the rule `{earlier}` already applies to `{good}` for the same owner, and the two can \
             hold at once"
        )
    };
    // The annona's rule holds only in a declared dearth, so a rule for the same fund in normal
    // times does not overlap it.
    let mut json = full();
    let mut normal = json["stockholding"]["rules"][2].clone();
    normal["id"] = json!("annona-normal");
    normal["when"]["values"] = json!(["normal"]);
    json["stockholding"]["rules"]
        .as_array_mut()
        .unwrap()
        .push(normal.clone());
    check(&json).unwrap();
    normal["when"]["values"] = json!(["declared"]);
    json["stockholding"]["rules"][5] = normal.clone();
    assert_eq!(
        error_of(&json),
        error(
            "stockholding.rules[annona-normal].good",
            &message("annona", "wheat")
        )
    );
    normal["when"] = json!({"switch": "charter", "values": ["granted"]});
    json["stockholding"]["rules"][5] = normal.clone();
    assert_eq!(error_of(&json).message, message("annona", "wheat"));
    normal.as_object_mut().unwrap().remove("when");
    json["stockholding"]["rules"][5] = normal;
    assert_eq!(error_of(&json).message, message("annona", "wheat"));
    // A rule for a need applies to each of its goods.
    let mut json = full();
    json["stockholding"]["rules"][1]["owner"] = json!({"kind": "class", "class": "peasant"});
    json["stockholding"]["rules"][1]["buy"] = json!([]);
    assert_eq!(
        error_of(&json),
        error(
            "stockholding.rules[corn-merchant].good",
            &message("household-grain", "wheat")
        )
    );
    json["stockholding"]["rules"][1]["good"] = json!("bran");
    check(&json).unwrap();
    let mut json = full();
    json["stockholding"]["rules"][4]["owner"] = json!({"kind": "class", "class": "peasant"});
    json["stockholding"]["rules"][4]["good"] = json!("flour");
    let need_rule = json["stockholding"]["rules"][0].clone();
    let rules = json["stockholding"]["rules"].as_array_mut().unwrap();
    rules.remove(0);
    rules.push(need_rule);
    assert_eq!(
        error_of(&json),
        error(
            "stockholding.rules[household-grain].need",
            &message("bran-tribute", "flour")
        )
    );
}

#[test]
fn a_section_without_stockholding_stores_or_trade_is_read() {
    let mut json = full();
    let object = json.as_object_mut().unwrap();
    object.remove("stockholding");
    // The kinds of leg and the consignments name kinds of store.
    for key in [
        "stores",
        "carriage",
        "legs",
        "gateways",
        "outside_markets",
        "consignments",
    ] {
        object.remove(key);
    }
    check(&json).unwrap();
    let markets = section(&json);
    assert!(markets.stockholding.is_none() && markets.stores.is_empty());
    assert!(markets.gateways.is_empty() && markets.outside_markets.is_empty());
    assert!(markets.consignments.is_empty());
    let mut json = full();
    json["stockholding"]
        .as_object_mut()
        .unwrap()
        .remove("rules");
    check(&json).unwrap();
    assert_eq!(serde_json::to_value(section(&json)).unwrap(), json);
}

#[test]
fn a_rule_for_a_need_holds_only_its_stocked_members() {
    assert_eq!(
        rule_error(0, &|rule| rule["need"] = json!("drink")),
        error(
            "stockholding.rules[household-grain].need",
            "every member of the need `drink` is a flow good or the money good, so it has no good \
             a stock is held of"
        )
    );
    // Of bread, well water and silver, a rule for the need holds only bread, so it overlaps a
    // rule for bread and no rule for anything else.
    let mut json = full();
    json["stockholding"]["rules"][0]["need"] = json!("victuals");
    json["stockholding"]["rules"][0]["keep"] = json!({"consumption": true});
    check(&json).unwrap();
    json["stockholding"]["rules"][4]["owner"] = json!({"kind": "class", "class": "peasant"});
    json["stockholding"]["rules"][4]["good"] = json!("bread");
    assert_eq!(
        error_of(&json),
        error(
            "stockholding.rules[bran-tribute].good",
            "the rule `household-grain` already applies to `bread` for the same owner, and the \
             two can hold at once"
        )
    );
    let markets = section(&json);
    let goods: GoodsSection = serde_json::from_value(json!({
        "goods": [
            {"id": "bread", "unit": "kilogram", "mass": 1000},
            {"id": "silver", "unit": "kilogram", "mass": 1000},
            {"id": "well-water", "unit": "litre", "mass": 1000, "flow": {"carried": true}},
        ],
        "needs": [{"id": "victuals", "members": [
            {"good": "bread", "quantity": 1000},
            {"good": "well-water", "quantity": 1000},
            {"good": "silver", "quantity": 1},
        ]}],
    }))
    .unwrap();
    let production: ProductionSection = serde_json::from_value(json!({"recipes": []})).unwrap();
    let silver = Id::try_from("silver").unwrap();
    let context = StockContext {
        switches: &Switches::default(),
        goods: &goods,
        money_good: Some(&silver),
        production: &production,
    };
    let rule = markets
        .stockholding
        .as_ref()
        .unwrap()
        .rules
        .get("household-grain")
        .unwrap();
    let held: Vec<&str> = covered(rule, &context)
        .into_iter()
        .map(Id::as_str)
        .collect();
    assert_eq!(held, ["bread"]);
}
