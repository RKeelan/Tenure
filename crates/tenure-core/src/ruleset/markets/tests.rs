use serde_json::{Value, json};

use super::*;
use crate::ruleset::calendar::Calendar;
use crate::ruleset::money::MoneySection;
use crate::ruleset::switch::Switches;

fn calendar() -> Calendar {
    serde_json::from_value(json!({
        "year": {"kind": "modern"},
        "marks": [{"id": "market-day", "date": {"kind": "slot"}}],
    }))
    .unwrap()
}

fn switches() -> Switches {
    serde_json::from_value(json!([
        {"id": "dearth", "values": ["normal", "declared"], "default": "normal", "set_by": ["command"]},
        {"id": "charter", "values": ["withheld", "granted"], "default": "withheld", "set_by": ["command"]},
    ]))
    .unwrap()
}

fn money() -> MoneySection {
    serde_json::from_value(json!({
        "money_of_account": {"base_unit": "denier", "accounts_in": "denier"},
        "money_good": {"good": "silver", "par": 22},
        "rate_tables": {
            "tables": [{"id": "lords-rates", "entries": [{"good": "wheat", "rate": {"kind": "fixed", "price": 25}}]}],
        },
    }))
    .unwrap()
}

fn goods() -> GoodsSection {
    serde_json::from_value(json!({
        "goods": [
            {"id": "wheat", "unit": "kilogram", "mass": 1000},
            {"id": "flour", "unit": "kilogram", "mass": 1000},
            {"id": "bran", "unit": "kilogram", "mass": 1000},
            {"id": "bread", "unit": "kilogram", "mass": 1000},
            {"id": "salt", "unit": "kilogram", "mass": 1000},
            {"id": "silver", "unit": "kilogram", "mass": 1000},
            {"id": "ox", "unit": {"count": "head"}, "mass": 500_000, "capital": true},
            {"id": "well-water", "unit": "litre", "mass": 1000, "flow": {"carried": true}},
        ],
        "needs": [
            {"id": "bread-grain", "members": [{"good": "wheat", "quantity": 1000}, {"good": "flour", "quantity": 800}]},
            {"id": "drink", "members": [{"good": "well-water", "quantity": 1000}, {"good": "silver", "quantity": 1}]},
            {"id": "victuals", "members": [{"good": "bread", "quantity": 1000}, {"good": "well-water", "quantity": 1000}, {"good": "silver", "quantity": 1}]},
        ],
        "restrictions": [
            {
                "id": "forestalling",
                "goods": ["wheat"],
                "act": "buy-to-resell",
                "place": {"kind": "market", "form": "market-place"},
                "favoured": [{"kind": "members", "actor_kind": "bakers-guild"}],
                "others": {"kind": "market", "form": "market-place"},
            },
        ],
    }))
    .unwrap()
}

fn production() -> ProductionSection {
    serde_json::from_value(json!({
        "recipes": [
            {
                "id": "mill",
                "venue": {"kind": "establishment", "establishment_kind": "mill"},
                "inputs": [{"good": "wheat", "quantity": 1000}],
                "labour": [{"occupation": "miller", "minutes": 6}],
                "outputs": [{"good": "flour", "quantity": 800}, {"good": "bran", "quantity": 180}],
            },
            {
                "id": "bake",
                "venue": {"kind": "establishment", "establishment_kind": "bakery"},
                "inputs": [{"good": "flour", "quantity": 1000}, {"good": "well-water", "quantity": 600}],
                "labour": [{"occupation": "baker", "minutes": 10}],
                "outputs": [{"good": "bread", "quantity": 1300}],
            },
            {
                "id": "brine",
                "venue": {"kind": "establishment", "establishment_kind": "salt-works"},
                "inputs": [{"good": "well-water", "quantity": 100_000}],
                "labour": [{"occupation": "salter", "minutes": 600}],
                "outputs": [{"good": "salt", "quantity": 2000}],
            },
            {
                "id": "boil-salt",
                "venue": {"kind": "site", "site_kind": "salt-pan", "capacity": 10},
                "labour": [{"occupation": "salter", "minutes": 600}],
                "outputs": [{"good": "salt", "quantity": 50_000}],
            },
        ],
        "crops": [
            {
                "id": "wheat",
                "land_kind": "arable",
                "group": "grain",
                "seed": {"good": "wheat", "quantity": 180_000},
                "outputs": [{"good": "wheat", "quantity": 900_000}],
                "harvest": {"kind": "date", "month": 8, "day": 1},
                "tasks": [],
            },
        ],
        "harvest_variation": {
            "regions": [{"id": "seine"}, {"id": "loire"}],
            "groups": [{"id": "grain", "variation": 200, "floor": 300}],
        },
    }))
    .unwrap()
}

/// The section with every field, written as it serialises.
pub(super) fn full() -> Value {
    json!({
        "groups": [
            {"id": "grain", "goods": ["wheat", "flour", "bran"]},
            {"id": "bread", "goods": ["bread"]},
            {"id": "wares", "goods": ["salt", "silver", "ox"]},
        ],
        "forms": [
            {
                "id": "market-place",
                "days": "market-day",
                "places": ["market-place", "market-hall"],
                "groups": ["grain", "bread"],
                "sale_only": {"actor_kind": "commune", "goods": ["wheat"]},
                "compulsory": true,
            },
            {
                "id": "shop",
                "after_dark": true,
                "places": ["shop-row"],
                "groups": ["bread", "wares"],
                "settlement": {
                    "media": [{"denomination": {"kind": "good", "good": "wheat"}, "rate": {"kind": "table", "table": "lords-rates"}}],
                    "chosen_by": "payer",
                },
            },
        ],
        "market_rule": {"damping": 100, "step": 50, "carry_over": 60, "days": 30},
        "prices": [
            {
                "good": "wheat",
                "reference": 25,
                "rule": {"kind": "market", "damping": 200, "step": 100, "carry_over": 90},
                "bounds": [
                    {
                        "when": {"switch": "dearth", "values": ["declared"]},
                        "bound": "ceiling",
                        "limit": {"kind": "multiple", "factor": 2000},
                        "actor_kind": "commune",
                        "compensation": {"money": 1, "per": 2},
                    },
                    {"bound": "floor", "limit": {"kind": "sum", "price": {"money": 1, "per": 10}}, "actor_kind": "crown"},
                ],
            },
            {"good": "flour", "reference": 35, "rule": {"kind": "derived", "recipe": "mill"}},
            {"good": "bran", "reference": {"money": 1, "per": 4}, "rule": {"kind": "market", "days": 10}},
            {
                "good": "bread",
                "reference": 40,
                "rule": {"kind": "derived", "recipe": "bake", "allowances": [{"good": "flour", "price": {"money": 1, "per": 2}}]},
                "bounds": [{"bound": "ceiling", "limit": {"kind": "multiple", "factor": 1500}, "actor_kind": "commune"}],
            },
            {"good": "salt", "reference": 30, "rule": {"kind": "posted"}},
            {"good": "ox", "reference": 120_000},
        ],
        "stockholding": {
            "response": 1000,
            "rules": [
                {
                    "id": "household-grain",
                    "owner": {"kind": "class", "class": "peasant"},
                    "need": "bread-grain",
                    "keep": {"consumption": true, "seed": true, "reserve": {"kind": "days", "days": 30}},
                    "recourse": true,
                },
                {
                    "id": "corn-merchant",
                    "owner": {"kind": "establishment", "establishment_kind": "corn-chandler"},
                    "good": "wheat",
                    "buy": [{"kind": "after-harvest"}, {"kind": "gateway"}],
                    "release": {
                        "kind": "paced",
                        "response": 1500,
                        "multiplier": {"switch": "dearth", "values": {"declared": 3000}, "default": 1000},
                    },
                    "export": true,
                },
                {
                    "id": "annona",
                    "when": {"switch": "dearth", "values": ["declared"]},
                    "owner": {"kind": "fund", "actor_kind": "commune", "fund": "annona"},
                    "good": "wheat",
                    "keep": {"reserve": {"kind": "share", "share": 200}, "turnover": 333},
                    "buy": [{"kind": "public", "price": {"kind": "market", "factor": 1100}, "limit": 500_000_000}],
                    "release": {
                        "kind": "public",
                        "threshold": {"kind": "multiple", "factor": 1500},
                        "price": {"kind": "multiple", "factor": 1200},
                    },
                    "channel": {
                        "switch": "dearth",
                        "values": {"declared": {"kind": "distribution", "distribution": "dole"}},
                        "default": {"kind": "market"},
                    },
                },
                {
                    "id": "salt-loans",
                    "owner": {"kind": "fund", "actor_kind": "crown", "fund": "treasury"},
                    "good": "salt",
                    "buy": [{"kind": "public", "price": {"kind": "sum", "price": 25}, "limit": 1_000_000}],
                    "release": {"kind": "public", "threshold": {"kind": "sum", "price": 35}, "price": {"kind": "sum", "price": 32}},
                    "channel": {"kind": "loan", "loan": "salt-loan"},
                },
                {
                    "id": "bran-tribute",
                    "owner": {"kind": "fund", "actor_kind": "crown", "fund": "tribute"},
                    "good": "bran",
                    "channel": {
                        "switch": "dearth",
                        "values": {"normal": {"kind": "consignment", "consignment": "bran-sale"}},
                        "default": {"kind": "market"},
                    },
                },
            ],
        },
        "stores": [
            {
                "id": "granary",
                "attached": [{"kind": "building"}, {"kind": "depot"}],
                "losses": [{"group": "grain", "share": 20, "days": 365}, {"group": "bread", "share": 0, "days": 1}],
                "capacity": 200_000,
                "custody": {"rent": {"kind": "money", "money": 1, "per": 100, "days": 30}, "liable": true},
                "fireproof": true,
            },
            {"id": "bin", "attached": [{"kind": "dwelling", "classes": ["peasant"]}, {"kind": "rural-unit"}], "capacity": 2000},
            {
                "id": "warehouse",
                "attached": [{"kind": "building"}, {"kind": "depot"}],
                "capacity": 500_000,
                "custody": {"rent": {"kind": "share", "share": 10, "days": 365}},
            },
            {"id": "relay", "attached": [{"kind": "depot"}], "capacity": 50_000},
        ],
        "gateways": [
            {
                "id": "river-port",
                "modes": ["barge", "cart"],
                "capacity": [{"season": "market-day", "tonnes": 20}, {"tonnes": 60}],
                "inward": ["wheat", "salt", "silver"],
                "outward": ["wheat", "bran", "silver"],
                "closures": [
                    {
                        "when": {"switch": "dearth", "values": ["declared"]},
                        "direction": "outward",
                        "goods": ["wheat"],
                        "outside_market": "rouen",
                    },
                ],
                "delays": [
                    {"when": {"switch": "charter", "values": ["withheld"]}, "outside_market": "rouen", "days": 40},
                ],
                "caps": [{"outside_market": "rouen", "money": 1_000_000}],
            },
            {"id": "road-gate", "modes": ["cart"]},
        ],
        "outside_markets": [
            {
                "id": "rouen",
                "region": "seine",
                "goods": [
                    {
                        "good": "wheat",
                        "sells": {
                            "price": {"kind": "harvest", "group": "grain", "factor": 1100, "response": 1500},
                            "quantity": 500_000_000,
                        },
                        "buys": {"price": {"kind": "harvest", "group": "grain", "factor": 900, "response": 1500}},
                    },
                    {
                        "good": "salt",
                        "sells": {
                            "price": {
                                "kind": "dated",
                                "entries": [
                                    {"from": {"year": 1250, "month": 1, "day": 1}, "price": 20},
                                    {"from": {"year": 1300, "month": 1, "day": 1}, "price": {"money": 45, "per": 2}},
                                ],
                            },
                        },
                    },
                    {
                        "good": "silver",
                        "sells": {"price": {"kind": "fixed", "price": 5800}},
                        "buys": {"price": {"kind": "fixed", "price": {"money": 11000, "per": 2}}, "quantity": 1000},
                    },
                ],
                "terms": {"share": 500, "due": {"kind": "from-start", "days": 90}},
            },
            {"id": "fair", "goods": [{"good": "bran", "buys": {"price": {"kind": "fixed", "price": 1}}}]},
        ],
        "consignments": [
            {
                "id": "tribute-bran",
                "when": {"switch": "dearth", "values": ["normal"]},
                "actor_kind": "crown",
                "fund": "tribute",
                "good": "bran",
                "origin": {"kind": "collection", "levy": "bran-due"},
                "destination": {"kind": "outside-market", "outside_market": "fair"},
                "quantity": {"kind": "share", "share": 1000},
                "season": "market-day",
                "trips": 12,
                "carrier": {"kind": "payer", "distance": 10_000},
                "depots": [
                    {
                        "store_kind": "relay",
                        "target": {"when": {"switch": "charter", "values": ["granted"]}, "quantity": 1_000_000},
                        "purchase": {"when": {"switch": "dearth", "values": ["normal"]}, "fund": "tribute"},
                    },
                ],
                "commission": 50,
                "proceeds": "treasury",
            },
            {
                "id": "annona-shipment",
                "actor_kind": "commune",
                "fund": "annona",
                "good": "wheat",
                "origin": {"kind": "gateway", "gateway_kind": "river-port"},
                "destination": {"kind": "store", "store_kind": "granary"},
                "quantity": {"kind": "quota", "quantity": 100_000_000},
                "trips": 4,
                "carrier": {"kind": "fleet", "mode": "barge", "crews": "bargemen"},
            },
            {
                "id": "wheat-relay",
                "actor_kind": "crown",
                "fund": "treasury",
                "good": "wheat",
                "origin": {"kind": "depot", "store_kind": "relay"},
                "destination": {"kind": "store", "store_kind": "warehouse"},
                "quantity": {"kind": "above-reserve", "reserve": 0},
                "trips": 1,
                "carrier": {"kind": "hired", "mode": "cart"},
                "depots": [{"store_kind": "relay"}],
            },
            {
                "id": "bran-sale",
                "when": {"switch": "dearth", "values": ["normal"]},
                "actor_kind": "crown",
                "fund": "tribute",
                "good": "bran",
                "origin": {"kind": "store", "store_kind": "granary"},
                "destination": {"kind": "outside-market", "outside_market": "fair"},
                "quantity": {"kind": "above-reserve", "reserve": 0},
                "trips": 2,
                "carrier": {"kind": "hired", "mode": "cart"},
            },
        ],
        "carriage": {
            "walking_speed": 5000,
            "modes": [
                {
                    "id": "cart",
                    "legs": ["road"],
                    "forbidden": [
                        {"when": {"switch": "charter", "values": ["granted"]}, "actor_kind": "commune", "hours": "daylight"},
                        {"actor_kind": "crown"},
                    ],
                    "load": {"kind": "goods", "kilograms": 500},
                    "capital": [{"good": "ox", "quantity": 2}],
                    "crew": [{"occupation": "carter", "persons": 1}, {"occupation": "porter", "persons": 1}],
                    "speed": 20,
                    "tariff": {"money": 1, "per": 4},
                    "official": {"money": 0},
                    "loss": {"kind": "distance", "share": 2},
                    "handling": {"minutes": 60, "charge": {"money": 1, "per": 2}, "stations": 30},
                },
                {
                    "id": "barge",
                    "legs": ["river", "canal"],
                    "load": {"kind": "goods", "kilograms": 10_000},
                    "crew": [{"occupation": "boatman", "persons": 2}],
                    "speed": 25,
                    "tariff": {"money": 1, "per": 20},
                    "official": {"money": 1, "per": 40},
                    "upstream": {"speed": 10, "tariff": {"money": 1, "per": 8}, "official": {"money": 1, "per": 16}},
                    "downstream": {"speed": 40},
                    "loss": {"kind": "voyage", "share": 5},
                    "handling": {"minutes": 30},
                },
                {
                    "id": "drove",
                    "legs": ["road", "footpath"],
                    "load": {"kind": "drove", "head": 40, "loss": 3},
                    "crew": [{"occupation": "drover", "persons": 1}],
                    "speed": 15,
                    "tariff": {"money": 1, "per": 10},
                },
            ],
        },
        "legs": {
            "fielded": 250,
            "kinds": [
                {"id": "road"},
                {"id": "footpath"},
                {"id": "river", "water": true, "tariff": 800, "depot": "warehouse", "serve": "official-first"},
                {"id": "canal", "water": true, "season": "market-day", "serve": "proportion"},
            ],
        },
    })
}

pub(super) fn section(json: &Value) -> MarketsSection {
    serde_json::from_value(json.clone()).unwrap()
}

pub(super) fn check(json: &Value) -> Result<(), FieldError> {
    let (calendar, switches, money, goods) = (calendar(), switches(), money(), goods());
    let context = TermsContext {
        calendar: &calendar,
        switches: &switches,
        money: &money,
        goods: &goods,
    };
    section(json).validate(&context, &production())
}

pub(super) fn error_of(json: &Value) -> FieldError {
    check(json).expect_err("the section is refused")
}

pub(super) fn error(field: &str, message: &str) -> FieldError {
    FieldError::new(field, message)
}

#[test]
fn a_section_with_every_field_is_read_and_written_back() {
    let json = full();
    check(&json).unwrap();
    let markets = section(&json);
    assert_eq!(serde_json::to_value(&markets).unwrap(), json);
    let place = markets
        .form(&Id::new("market-place").unwrap(), "form")
        .unwrap();
    assert!(place.compulsory && !place.after_dark);
    assert!(markets.sells(place, &Id::new("bread").unwrap()));
    assert!(!markets.sells(place, &Id::new("salt").unwrap()));
    assert_eq!(
        markets
            .group_of(&Id::new("bran").unwrap())
            .unwrap()
            .id
            .as_str(),
        "grain"
    );
    assert_eq!(
        markets.form(&Id::new("fair").unwrap(), "form").unwrap_err(),
        error("form", "there is no form of market `fair`")
    );
    assert_eq!(markets.prices[0].bounds[0].bound, BoundKind::Ceiling);
}

#[test]
fn the_groups_and_the_market_rule_are_required() {
    let json = json!({
        "groups": [{"id": "all", "goods": ["wheat", "flour", "bran", "bread", "salt", "silver", "ox"]}],
        "market_rule": {"damping": 100, "step": 50, "carry_over": 0, "days": 30},
        "prices": [
            {"good": "wheat", "reference": 25},
            {"good": "flour", "reference": 30},
            {"good": "bran", "reference": 5},
            {"good": "bread", "reference": 40},
            {"good": "salt", "reference": 30},
            {"good": "ox", "reference": 120_000},
        ],
    });
    check(&json).unwrap();
    assert_eq!(serde_json::to_value(section(&json)).unwrap(), json);
    for missing in ["groups", "market_rule"] {
        let mut json = json.clone();
        json.as_object_mut().unwrap().remove(missing);
        assert!(serde_json::from_value::<MarketsSection>(json).is_err());
    }
}

#[test]
fn every_good_but_a_flow_good_is_in_exactly_one_group() {
    let mut json = full();
    json["groups"][2]["goods"] = json!(["salt"]);
    assert_eq!(
        error_of(&json),
        error("groups", "the good `silver` is in no group")
    );
    json["groups"][2]["goods"] = json!(["salt", "silver", "well-water"]);
    assert_eq!(
        error_of(&json),
        error(
            "groups[wares].goods[2]",
            "`well-water` is a flow good, which is never stocked or sold at a market"
        )
    );
    json["groups"][2]["goods"] = json!(["salt", "silver", "salt"]);
    assert_eq!(
        error_of(&json),
        error("groups[wares].goods[2]", "`salt` is given twice")
    );
    json["groups"][2]["goods"] = json!(["salt", "silver", "bread"]);
    assert_eq!(
        error_of(&json),
        error(
            "groups[wares].goods[2]",
            "`bread` is already in the group `bread`"
        )
    );
    json["groups"][2]["goods"] = json!(["salt", "silver", "cheese"]);
    assert_eq!(
        error_of(&json),
        error("groups[wares].goods[2]", "there is no good `cheese`")
    );
    json["groups"][2]["goods"] = json!([]);
    assert_eq!(
        error_of(&json),
        error("groups[wares].goods", "the group has no good")
    );
}

#[test]
fn there_are_at_most_eight_groups() {
    let mut json = full();
    let goods = ["wheat", "flour", "bran", "bread", "salt", "silver", "ox"];
    let mut groups: Vec<Value> = goods
        .iter()
        .map(|good| json!({"id": good, "goods": [good]}))
        .collect();
    json["groups"] = json!(groups);
    json["forms"] = json!([]);
    // The kinds of store lose the goods of groups that are replaced.
    for store in json["stores"].as_array_mut().unwrap() {
        store.as_object_mut().unwrap().remove("losses");
    }
    check(&json).unwrap();
    groups.extend((0..2).map(|at| json!({"id": format!("empty-{at}"), "goods": []})));
    json["groups"] = json!(groups);
    assert_eq!(
        error_of(&json),
        error(
            "groups",
            "there are 9 groups of goods, and a ruleset declares at most 8"
        )
    );
}

#[test]
fn a_form_is_held_on_a_mark_and_sells_declared_groups() {
    let mut json = full();
    json["forms"][0]["days"] = json!("fair-day");
    assert_eq!(
        error_of(&json),
        error("forms[market-place].days", "there is no mark `fair-day`")
    );
    let mut json = full();
    json["forms"][0]["groups"] = json!([]);
    assert_eq!(
        error_of(&json),
        error(
            "forms[market-place].groups",
            "the form sells no group of goods"
        )
    );
    json["forms"][0]["groups"] = json!(["grain", "grain"]);
    assert_eq!(
        error_of(&json),
        error("forms[market-place].groups[1]", "`grain` is given twice")
    );
    json["forms"][0]["groups"] = json!(["grain", "cloth"]);
    assert_eq!(
        error_of(&json),
        error(
            "forms[market-place].groups[1]",
            "there is no group of goods `cloth`"
        )
    );
}

#[test]
fn a_form_is_held_at_places_of_its_own() {
    let of_shop = |places: Value| {
        let mut json = full();
        json["forms"][1]["places"] = places;
        json
    };
    assert_eq!(
        error_of(&of_shop(json!([]))),
        error("forms[shop].places", "the form is held at no kind of work")
    );
    assert_eq!(
        error_of(&of_shop(json!(["house", "house"]))),
        error("forms[shop].places[1]", "`house` is given twice")
    );
    assert_eq!(
        error_of(&of_shop(json!(["house", "market-hall"]))),
        error(
            "forms[shop].places[1]",
            "`market-hall` is already a place of the form `market-place`"
        )
    );
}

#[test]
fn the_sale_only_rule_holds_for_goods_the_form_sells() {
    let mut json = full();
    json["forms"][0]["sale_only"]["goods"] = json!(["wheat", "wheat"]);
    assert_eq!(
        error_of(&json),
        error(
            "forms[market-place].sale_only.goods[1]",
            "`wheat` is given twice"
        )
    );
    json["forms"][0]["sale_only"]["goods"] = json!(["salt"]);
    assert_eq!(
        error_of(&json),
        error(
            "forms[market-place].sale_only.goods[0]",
            "the form does not sell `salt`"
        )
    );
    json["forms"][0]["sale_only"]["goods"] = json!(["cheese"]);
    assert_eq!(
        error_of(&json),
        error(
            "forms[market-place].sale_only.goods[0]",
            "there is no good `cheese`"
        )
    );
    json["forms"][0]["sale_only"] = json!({"actor_kind": "commune"});
    check(&json).unwrap();
}

#[test]
fn a_buyer_may_settle_in_another_good_at_a_rate() {
    let mut json = full();
    json["forms"][1]["settlement"]["media"][0]["rate"] =
        json!({"kind": "table", "table": "assize"});
    assert_eq!(
        error_of(&json),
        error(
            "forms[shop].settlement.media[0].rate.table",
            "there is no rate table `assize`"
        )
    );
    json["forms"][1]["settlement"]["media"][0] = json!({"denomination": {"kind": "money"}});
    assert_eq!(
        error_of(&json),
        error(
            "forms[shop].settlement.media[0].denomination",
            "every part is in money, so it is not another medium"
        )
    );
    json["forms"][1]["settlement"] = json!({
        "switch": "dearth",
        "values": {
            "normal": {"media": [{"denomination": {"kind": "good", "good": "silver"}}], "chosen_by": "payee"},
            "declared": {"media": [{"denomination": {"kind": "good", "good": "bran"}, "rate": {"kind": "market", "factor": 0}}], "chosen_by": "payer"},
        },
    });
    assert_eq!(
        error_of(&json),
        error(
            "forms[shop].settlement.values.declared.media[0].rate.factor",
            "a factor is at least 1"
        )
    );
    json["forms"][1]["settlement"]["values"]["declared"]["media"][0]["rate"]["factor"] =
        json!(1100);
    check(&json).unwrap();
}

#[test]
fn the_market_rule_has_shares_and_days() {
    for (field, value, message) in [
        ("damping", 0, "the damping is at least 1"),
        (
            "damping",
            1001,
            "1001 is too large for a share in thousandths, which is at most 1000",
        ),
        ("step", 0, "the largest step is at least 1"),
        (
            "step",
            1000,
            "1000 is too large for the largest step, which is at most 999 thousandths, so that a \
             step down never takes the price to nothing",
        ),
        ("days", 0, "a number of days of demand is at least 1"),
    ] {
        let mut json = full();
        json["market_rule"][field] = json!(value);
        assert_eq!(
            error_of(&json),
            error(&format!("market_rule.{field}"), message),
            "{field}"
        );
    }
}

#[test]
fn every_good_but_a_flow_good_and_the_money_good_has_one_price() {
    let mut json = full();
    json["prices"].as_array_mut().unwrap().pop();
    assert_eq!(
        error_of(&json),
        error("prices", "the good `ox` has no price")
    );
    let mut json = full();
    json["prices"][4]["good"] = json!("wheat");
    assert_eq!(
        error_of(&json),
        error("prices[4].good", "`wheat` has an earlier price")
    );
    json["prices"][4]["good"] = json!("silver");
    assert_eq!(
        error_of(&json),
        error(
            "prices[4].good",
            "`silver` is the money good, whose price is its par (M5)"
        )
    );
    json["prices"][4]["good"] = json!("well-water");
    assert_eq!(
        error_of(&json),
        error(
            "prices[4].good",
            "`well-water` is a flow good, which has a fee but no market price"
        )
    );
    json["prices"][4]["good"] = json!("cheese");
    assert_eq!(
        error_of(&json),
        error("prices[4].good", "there is no good `cheese`")
    );
    let mut json = full();
    json["prices"][4]["reference"] = json!({"money": 0});
    assert_eq!(
        error_of(&json),
        error(
            "prices[4].reference.money",
            "0 is not a price, which is at least 1 base unit"
        )
    );
}

#[test]
fn the_target_of_a_harvested_good_is_a_carry_over_and_of_another_days_of_demand() {
    let mut json = full();
    json["prices"][0]["rule"] = json!({"kind": "market", "days": 30});
    assert_eq!(
        error_of(&json),
        error(
            "prices[0].rule.days",
            "a crop yields `wheat`, so its target is the days to its next harvest and a \
             carry-over, not days of demand"
        )
    );
    json["prices"][0]["rule"] = json!({"kind": "market", "damping": 0});
    assert_eq!(
        error_of(&json),
        error("prices[0].rule.damping", "the damping is at least 1")
    );
    json["prices"][0]["rule"] = json!({"kind": "market", "step": 1000});
    assert_eq!(
        error_of(&json),
        error(
            "prices[0].rule.step",
            "1000 is too large for the largest step, which is at most 999 thousandths, so that a \
             step down never takes the price to nothing"
        )
    );
    let mut json = full();
    json["prices"][2]["rule"] = json!({"kind": "market", "carry_over": 30});
    assert_eq!(
        error_of(&json),
        error(
            "prices[2].rule.carry_over",
            "no crop yields `bran`, so its target is days of demand, not a carry-over past the \
             harvest"
        )
    );
    json["prices"][2]["rule"] = json!({"kind": "market", "days": 0});
    assert_eq!(
        error_of(&json),
        error(
            "prices[2].rule.days",
            "a number of days of demand is at least 1"
        )
    );
}

#[test]
fn a_derived_price_is_the_cost_of_a_recipe_that_makes_the_good() {
    let mut json = full();
    json["prices"][3]["rule"]["recipe"] = json!("brew");
    assert_eq!(
        error_of(&json),
        error("prices[3].rule.recipe", "there is no recipe `brew`")
    );
    json["prices"][3]["rule"]["recipe"] = json!("mill");
    assert_eq!(
        error_of(&json),
        error(
            "prices[3].rule.recipe",
            "the recipe `mill` does not make `bread`"
        )
    );
    let mut json = full();
    json["prices"][4]["rule"] = json!({"kind": "derived", "recipe": "boil-salt"});
    assert_eq!(
        error_of(&json),
        error(
            "prices[4].rule.recipe",
            "the recipe `boil-salt` has no input, so there is no cost to derive a price from"
        )
    );
    // Brine is all water, a flow good, so without an allowance its salt would cost nothing.
    let mut json = full();
    json["prices"][4]["rule"] = json!({"kind": "derived", "recipe": "brine"});
    assert_eq!(
        error_of(&json),
        error(
            "prices[4].rule.recipe",
            "every input of the recipe `brine` is a flow good, which counts at nothing, and \
             there is no allowance, so the price would be nothing"
        )
    );
    json["prices"][4]["rule"]["allowances"] =
        json!([{"good": "well-water", "price": {"money": 1, "per": 100}}]);
    check(&json).unwrap();
    let mut json = full();
    let allowances = &mut json["prices"][3]["rule"]["allowances"];
    allowances[0]["good"] = json!("wheat");
    assert_eq!(
        error_of(&json),
        error(
            "prices[3].rule.allowances[0].good",
            "`wheat` is not an input of the recipe `bake`"
        )
    );
    let mut json = full();
    let allowances = &mut json["prices"][3]["rule"]["allowances"];
    allowances[0]["price"] = json!({"money": 1, "per": 0});
    assert_eq!(
        error_of(&json),
        error(
            "prices[3].rule.allowances[0].price.per",
            "a price is for at least 1 unit of the good"
        )
    );
    let mut json = full();
    let allowances = json["prices"][3]["rule"]["allowances"]
        .as_array_mut()
        .unwrap();
    allowances.push(allowances[0].clone());
    assert_eq!(
        error_of(&json),
        error(
            "prices[3].rule.allowances[1].good",
            "`flour` has an earlier allowance"
        )
    );
}

#[test]
fn a_derived_price_that_depends_on_itself_is_refused() {
    let mut production = production();
    let recipes: Vec<_> = production.recipes.iter().cloned().collect();
    let mut more: Vec<Value> = recipes
        .iter()
        .map(|recipe| serde_json::to_value(recipe).unwrap())
        .collect();
    more.push(json!({
        "id": "unbake",
        "venue": {"kind": "household"},
        "inputs": [{"good": "bread", "quantity": 1000}],
        "outputs": [{"good": "flour", "quantity": 1000}],
        "labour": [{"groups": ["woman"], "minutes": 1}],
    }));
    production.recipes = serde_json::from_value(json!(more)).unwrap();
    let mut json = full();
    json["prices"][1]["rule"]["recipe"] = json!("unbake");
    let (calendar, switches, money, goods) = (calendar(), switches(), money(), goods());
    let context = TermsContext {
        calendar: &calendar,
        switches: &switches,
        money: &money,
        goods: &goods,
    };
    assert_eq!(
        section(&json).validate(&context, &production).unwrap_err(),
        error(
            "prices[1].rule.recipe",
            "the price is derived from itself: `flour` from `bread` from `flour`"
        )
    );
}

#[test]
fn a_bound_is_a_price_the_simulation_holds() {
    let mut json = full();
    json["prices"][0]["bounds"][0]["limit"]["factor"] = json!(0);
    assert_eq!(
        error_of(&json),
        error("prices[0].bounds[0].limit.factor", "a factor is at least 1")
    );
    // A hundred times 25 base units a kilogram is a price the simulation holds, but a hundred
    // times 30,000,000 is more than 2^31.
    json["prices"][0]["bounds"][0]["limit"]["factor"] = json!(100_000);
    check(&json).unwrap();
    json["prices"][0]["reference"] = json!(30_000_000);
    assert_eq!(
        error_of(&json),
        error(
            "prices[0].bounds[0].limit.factor",
            "100000 thousandths of the reference price is not a price the simulation holds: it \
             is 2^31 base units or more for an item, or rounds to nothing for a thousandth of a \
             unit"
        )
    );
    // A base unit for a million kilograms is about 4 parts in 2^32 of a base unit for a gram,
    // and a thousandth of it rounds to nothing.
    let mut json = full();
    json["prices"][2]["reference"] = json!({"money": 1, "per": 1_000_000});
    json["prices"][2]["bounds"] = json!([
        {"bound": "floor", "limit": {"kind": "multiple", "factor": 1}, "actor_kind": "crown"},
    ]);
    assert_eq!(error_of(&json).field, "prices[2].bounds[0].limit.factor");
    let mut json = full();
    json["prices"][0]["bounds"][1]["limit"]["price"] = json!(0);
    assert_eq!(
        error_of(&json),
        error(
            "prices[0].bounds[1].limit.price.money",
            "0 is not a price, which is at least 1 base unit"
        )
    );
}

#[test]
fn only_a_ceiling_is_compensated_and_a_posted_price_is_not_bounded() {
    let mut json = full();
    json["prices"][0]["bounds"][1]["compensation"] = json!(1);
    assert_eq!(
        error_of(&json),
        error(
            "prices[0].bounds[1].compensation",
            "only a ceiling is compensated, for each unit sold under it"
        )
    );
    let mut json = full();
    json["prices"][0]["bounds"][0]["compensation"] = json!(0);
    assert_eq!(
        error_of(&json),
        error(
            "prices[0].bounds[0].compensation.money",
            "0 is not a price, which is at least 1 base unit"
        )
    );
    let mut json = full();
    json["prices"][0]["bounds"][0]["when"]["switch"] = json!("war");
    assert_eq!(
        error_of(&json),
        error(
            "prices[0].bounds[0].when.switch",
            "there is no switch `war`"
        )
    );
    let mut json = full();
    json["prices"][4]["bounds"] = json["prices"][3]["bounds"].clone();
    assert_eq!(
        error_of(&json),
        error(
            "prices[4].bounds",
            "a posted price is the monopolist's to set, so no actor bounds it"
        )
    );
}

#[test]
fn the_forms_that_restrictions_name_are_resolved() {
    let markets = section(&full());
    let mut goods = goods();
    markets.resolve_goods(&goods).unwrap();
    let restriction = goods.restrictions.iter().next().unwrap().clone();
    let mut changed = restriction.clone();
    changed.others = Others::Market {
        form: Id::new("fair").unwrap(),
    };
    goods.restrictions = Declarations::new(vec![changed]).unwrap();
    assert_eq!(
        markets.resolve_goods(&goods).unwrap_err(),
        error(
            "restrictions[forestalling].others.form",
            "there is no form of market `fair`"
        )
    );
    let mut changed = restriction;
    changed.goods = vec![Id::new("salt").unwrap()];
    goods.restrictions = Declarations::new(vec![changed]).unwrap();
    assert_eq!(
        markets.resolve_goods(&goods).unwrap_err(),
        error(
            "restrictions[forestalling].place.form",
            "the form of market `market-place` does not sell `salt`"
        )
    );
}

#[test]
fn a_chain_of_derived_prices_may_be_as_long_as_a_ruleset() {
    let count = 25_000;
    let recipe = |at: usize, input: usize| {
        format!(
            r#"{{"id":"r{at}","venue":{{"kind":"household"}},"inputs":[{{"good":"g{input}","quantity":1}}],"outputs":[{{"good":"g{at}","quantity":1}}]}}"#
        )
    };
    let price = |at: usize| {
        format!(r#"{{"good":"g{at}","reference":1,"rule":{{"kind":"derived","recipe":"r{at}"}}}}"#)
    };
    let prices: Vec<String> = (1..=count).map(price).collect();
    let prices = format!("[{}]", prices.join(","));
    let mut markets = section(&full());
    markets.prices = serde_json::from_str(&prices).unwrap();
    // The price of the last good is derived from that of a good without a derived one, or of the
    // first.
    let check = |last: usize| {
        let mut recipes: Vec<String> = (1..count).map(|at| recipe(at, at + 1)).collect();
        recipes.push(recipe(count, last));
        let recipes = format!("[{}]", recipes.join(","));
        // More than the 4 MB that a ruleset has at most in a snapshot.
        assert!(prices.len() + recipes.len() > 4 << 20);
        let mut production = production();
        production.recipes = serde_json::from_str(&recipes).unwrap();
        markets.check_derived_loops(&production)
    };
    assert_eq!(check(count + 1), Ok(()));
    let error = check(1).unwrap_err();
    assert_eq!(error.field, "prices[0].rule.recipe");
    let start = "the price is derived from itself: `g1` from `g2` from ";
    assert!(error.message.starts_with(start));
    assert!(error.message.ends_with(" from `g25000` from `g1`"));
}
