use serde_json::{Value, json};

use super::*;

fn calendar() -> Calendar {
    serde_json::from_value(json!({
        "year": {"kind": "modern"},
        "marks": [
            {"id": "friday", "date": {"kind": "date", "month": 1, "day": 1}},
            {"id": "lent", "date": {"kind": "date", "month": 3, "day": 1}},
        ],
    }))
    .unwrap()
}

fn switches() -> Switches {
    serde_json::from_value(json!([
        {"id": "dearth", "values": ["normal", "declared"], "default": "normal", "set_by": ["command"]},
    ]))
    .unwrap()
}

/// The section with every field, written as it serialises.
fn full() -> Value {
    json!({
        "goods": [
            {
                "id": "wheat",
                "unit": "kilogram",
                "mass": 1000,
                "keeping": {"share": 100, "days": 365},
                "measures": [{"id": "setier", "quantity": {"value": 117_000, "note": "the setier of Paris"}}],
            },
            {"id": "rye", "unit": "kilogram", "mass": 1000},
            {"id": "herring", "unit": {"count": "piece"}, "mass": 200, "keeping": {"share": 500, "days": 1}},
            {"id": "hay", "unit": "kilogram", "mass": 3000},
            {
                "id": "ox",
                "unit": {"count": "head"},
                "mass": 500_000,
                "wear": {"share": 1000, "days": 3650},
                "livestock": {"fodder": {"need": "fodder", "per_day": 8000}},
                "capital": true,
            },
            {
                "id": "well-water",
                "unit": "litre",
                "mass": 1000,
                "keeping": {"share": 10, "days": 30},
                "flow": {"carried": true, "cistern": true},
            },
            {
                "id": "bath",
                "unit": {"count": "attendance"},
                "flow": {
                    "fee": {
                        "switch": "dearth",
                        "values": {
                            "normal": [
                                {"classes": ["poor"], "needs": ["washing"]},
                                {"classes": ["citizen"], "price": {"money": 1, "per": 4}},
                                {"price": 2},
                            ],
                            "declared": [],
                        },
                    },
                },
            },
        ],
        "needs": [
            {
                "id": "bread-grain",
                "members": [
                    {"good": "wheat", "quantity": 1000},
                    {"good": "rye", "quantity": 1100},
                    {"good": "herring", "quantity": 4, "forbidden": [{"mark": "lent", "statuses": ["clergy", "laity"]}, {"mark": "friday"}]},
                ],
                "preferences": [{"classes": ["poor", "labourer"], "order": ["rye", "wheat", "herring"]}],
            },
            {"id": "fodder", "members": [{"good": "hay", "quantity": 1000}]},
            {"id": "washing", "members": [{"good": "bath", "quantity": 1}]},
        ],
        "restrictions": [
            {
                "id": "bakers",
                "when": {"switch": "dearth", "values": ["normal"]},
                "first_date": {"year": 1200, "month": 1, "day": 1},
                "last_date": {"reckoning": "julian", "year": 1350, "month": 12, "day": 31},
                "goods": ["wheat", "rye"],
                "act": "sell-retail",
                "place": {"kind": "jurisdiction", "actor_kind": "commune"},
                "favoured": [{"kind": "members", "actor_kind": "bakers-guild"}, {"kind": "status", "status": "citizen"}],
                "others": {
                    "kind": "fee",
                    "fee": {"kind": "share", "share": 50},
                    "payee": {"actor_kind": "bakers-guild", "fund": "box"},
                },
                "compliance": 900,
                "leak_factor": 1500,
                "duty": "watch",
            },
            {
                "id": "river-merchants",
                "goods": ["wheat"],
                "act": "carry",
                "place": {"kind": "leg", "leg_kind": "river"},
                "favoured": [{"kind": "class", "class": "merchant"}],
                "others": {"kind": "fee", "fee": {"kind": "load", "money": 240}, "payee": {"actor_kind": "hanse", "fund": "treasury"}},
            },
            {
                "id": "brewing",
                "goods": ["wheat"],
                "act": "use",
                "place": {"kind": "jurisdiction", "actor_kind": "commune"},
                "favoured": [{"kind": "members", "actor_kind": "brewers-guild"}],
                "others": {"kind": "shut-out"},
                "gifts_exempt": true,
            },
            {
                "id": "staple",
                "goods": ["herring"],
                "act": "buy-to-resell",
                "place": {"kind": "market", "form": "fish-market"},
                "favoured": [{"kind": "status", "status": "citizen"}],
                "others": {"kind": "market", "form": "staple"},
            },
            {
                "id": "regrating",
                "goods": ["herring"],
                "act": "sell-retail",
                "place": {"kind": "market", "form": "fish-market"},
                "favoured": [{"kind": "status", "status": "citizen"}],
                "others": {"kind": "wholesale"},
            },
        ],
    })
}

fn section(json: &Value) -> GoodsSection {
    serde_json::from_value(json.clone()).unwrap()
}

fn check(json: &Value) -> Result<(), FieldError> {
    section(json).validate(&calendar(), &switches())
}

/// The error from checking the section `json`.
fn error_of(json: &Value) -> FieldError {
    check(json).expect_err("the section is refused")
}

fn error(field: &str, message: &str) -> FieldError {
    FieldError::new(field, message)
}

#[test]
fn a_section_with_every_field_is_read_and_written_back() {
    let json = full();
    let goods = section(&json);
    goods.validate(&calendar(), &switches()).unwrap();
    assert_eq!(serde_json::to_value(&goods).unwrap(), json);
    let wheat = goods.goods.get("wheat").unwrap();
    assert_eq!(wheat.unit, Unit::Kilogram);
    assert!(!wheat.unit.is_counted());
    assert_eq!(
        wheat.measures.get("setier").unwrap().quantity.get(),
        Quantity(117_000)
    );
    let ox = goods.goods.get("ox").unwrap();
    assert!(ox.unit.is_counted());
    assert!(ox.capital && !ox.is_flow() && ox.is_carried());
    let bath = goods.goods.get("bath").unwrap();
    assert!(bath.is_flow() && !bath.is_carried());
    assert!(goods.goods.get("well-water").unwrap().is_carried());
    let bread = goods.needs.get("bread-grain").unwrap();
    assert!(bread.has_member(&Id::try_from("rye").unwrap()));
    assert_eq!(goods.restrictions.len(), 5);
}

#[test]
fn only_the_goods_are_required() {
    let json = json!({"goods": []});
    let goods = section(&json);
    goods.validate(&calendar(), &switches()).unwrap();
    assert_eq!(serde_json::to_value(&goods).unwrap(), json);
    assert!(serde_json::from_value::<GoodsSection>(json!({})).is_err());
}

#[test]
fn a_unit_is_an_si_unit_or_a_count() {
    for (json, unit) in [
        (json!("kilogram"), Unit::Kilogram),
        (json!("litre"), Unit::Litre),
        (json!("cubic-metre"), Unit::CubicMetre),
        (json!("metre"), Unit::Metre),
        (json!("square-metre"), Unit::SquareMetre),
        (
            json!({"count": "tonne-of-burden"}),
            Unit::Count(Id::try_from("tonne-of-burden").unwrap()),
        ),
    ] {
        assert_eq!(serde_json::from_value::<Unit>(json.clone()).unwrap(), unit);
        assert_eq!(serde_json::to_value(&unit).unwrap(), json);
    }
    assert!(serde_json::from_value::<Unit>(json!("bushel")).is_err());
    assert!(serde_json::from_value::<Unit>(json!({"count": "head", "of": "oxen"})).is_err());
}

#[test]
fn the_units_of_goods_do_not_depend_on_a_switch() {
    let mut json = full();
    json["goods"][0]["mass"] =
        json!({"switch": "dearth", "values": {"normal": 1000}, "default": 1200});
    let error = serde_json::from_value::<GoodsSection>(json).unwrap_err();
    assert!(
        error.to_string().contains("cannot depend on a switch"),
        "{error}"
    );
    let mut json = full();
    json["goods"][0]["when"] = json!({"switch": "dearth", "values": ["normal"]});
    let error = serde_json::from_value::<GoodsSection>(json).unwrap_err();
    assert!(
        error.to_string().contains("unknown field `when`"),
        "{error}"
    );
}

#[test]
fn a_good_that_can_be_carried_has_a_chargeable_mass() {
    let mut json = full();
    json["goods"][1].as_object_mut().unwrap().remove("mass");
    assert_eq!(
        error_of(&json),
        error(
            "goods[rye].mass",
            "a good that can be carried has a chargeable mass"
        )
    );
    let mut json = full();
    json["goods"][1]["mass"] = json!(999);
    assert_eq!(
        error_of(&json),
        error(
            "goods[rye].mass",
            "999 grams is less than the kilogram it is the chargeable mass of"
        )
    );
    let mut json = full();
    json["goods"][2]["mass"] = json!(0);
    assert_eq!(
        error_of(&json),
        error("goods[herring].mass", "a chargeable mass is at least 1")
    );
    let mut json = full();
    json["goods"][6]["mass"] = json!(1);
    assert_eq!(
        error_of(&json),
        error(
            "goods[bath].mass",
            "a flow good that carriers do not take has no chargeable mass"
        )
    );
    let mut json = full();
    json["goods"][5]["flow"]["carried"] = json!(false);
    assert_eq!(
        error_of(&json),
        error(
            "goods[well-water].mass",
            "a flow good that carriers do not take has no chargeable mass"
        )
    );
}

#[test]
fn a_good_is_lost_in_store_and_in_use_by_a_share_over_days() {
    let mut json = full();
    json["goods"][0]["keeping"]["share"] = json!(0);
    assert_eq!(
        error_of(&json),
        error("goods[wheat].keeping.share", "a share lost is at least 1")
    );
    let mut json = full();
    json["goods"][0]["keeping"]["share"] = json!(1001);
    assert_eq!(
        error_of(&json),
        error(
            "goods[wheat].keeping.share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    let mut json = full();
    json["goods"][4]["wear"]["days"] = json!(0);
    assert_eq!(
        error_of(&json),
        error("goods[ox].wear.days", "a number of days is at least 1")
    );
}

#[test]
fn a_flow_good_is_never_stocked_except_in_a_cistern() {
    let mut json = full();
    json["goods"][5]["flow"]["cistern"] = json!(false);
    assert_eq!(
        error_of(&json),
        error(
            "goods[well-water].keeping",
            "a flow good that no cistern holds is never stocked, so nothing is lost in store"
        )
    );
    let mut json = full();
    json["goods"][5]["wear"] = json!({"share": 1, "days": 1});
    assert_eq!(
        error_of(&json),
        error(
            "goods[well-water].wear",
            "a flow good is used the day it is taken, so it does not wear"
        )
    );
    let mut json = full();
    json["goods"][5]["capital"] = json!(true);
    assert_eq!(
        error_of(&json),
        error(
            "goods[well-water].capital",
            "a flow good is used the day it is taken, so it cannot serve as capital"
        )
    );
    let mut json = full();
    json["goods"][5]["livestock"] = json!({"fodder": {"need": "fodder", "per_day": 1}});
    assert_eq!(
        error_of(&json),
        error(
            "goods[well-water].livestock",
            "a flow good is not livestock"
        )
    );
}

#[test]
fn livestock_is_counted_by_head_and_eats_a_need() {
    let mut json = full();
    json["goods"][4]["unit"] = json!("kilogram");
    assert_eq!(
        error_of(&json),
        error(
            "goods[ox].livestock",
            "livestock is counted by head, so its unit is a count"
        )
    );
    let mut json = full();
    json["goods"][4]["livestock"]["fodder"]["need"] = json!("grazing");
    assert_eq!(
        error_of(&json),
        error(
            "goods[ox].livestock.fodder.need",
            "there is no need `grazing`"
        )
    );
    let mut json = full();
    json["goods"][4]["livestock"]["fodder"]["per_day"] = json!(0);
    assert_eq!(
        error_of(&json),
        error(
            "goods[ox].livestock.fodder.per_day",
            "the fodder a head needs each day is at least 1, not 0"
        )
    );
}

#[test]
fn a_measure_holds_some_of_the_good() {
    let mut json = full();
    json["goods"][0]["measures"][0]["quantity"] = json!(0);
    assert_eq!(
        error_of(&json),
        error(
            "goods[wheat].measures[setier].quantity",
            "a measure is at least 1, not 0"
        )
    );
    let mut json = full();
    json["goods"][0]["measures"] =
        json!([{"id": "setier", "quantity": 1}, {"id": "setier", "quantity": 2}]);
    let error = serde_json::from_value::<GoodsSection>(json).unwrap_err();
    assert!(
        error.to_string().contains("`setier` is declared twice"),
        "{error}"
    );
}

#[test]
fn the_fee_of_a_flow_good_is_checked_under_every_value() {
    let fee = |rows: Value| {
        let mut json = full();
        json["goods"][6]["flow"]["fee"]["values"]["normal"] = rows;
        check(&json)
    };
    assert_eq!(
        fee(json!([{"classes": ["poor", "poor"]}])),
        Err(error(
            "goods[bath].flow.fee.values.normal[0].classes[1]",
            "`poor` is given twice"
        ))
    );
    assert_eq!(
        fee(json!([{"needs": ["cleanliness"]}])),
        Err(error(
            "goods[bath].flow.fee.values.normal[0].needs[0]",
            "there is no need `cleanliness`"
        ))
    );
    assert_eq!(
        fee(json!([{"needs": ["fodder"]}])),
        Err(error(
            "goods[bath].flow.fee.values.normal[0].needs[0]",
            "`bath` is not a member of the need `fodder`"
        ))
    );
    assert_eq!(
        fee(json!([{"price": 0}])),
        Err(error(
            "goods[bath].flow.fee.values.normal[0].price.money",
            "0 is not a price, which is at least 1 base unit"
        ))
    );
    assert_eq!(
        fee(json!([{"price": 2}, {"classes": ["poor"]}])),
        Err(error(
            "goods[bath].flow.fee.values.normal[0]",
            "the row applies to every user, so the rows after it never apply"
        ))
    );
    for (earlier, later) in [
        (
            json!({"classes": ["poor", "citizen"], "price": 1}),
            json!({"classes": ["citizen"], "needs": ["washing"]}),
        ),
        (
            json!({"needs": ["washing"]}),
            json!({"classes": ["citizen", "poor"], "needs": ["washing"], "price": 1}),
        ),
    ] {
        assert_eq!(
            fee(json!([earlier, later, {"price": 2}])),
            Err(error(
                "goods[bath].flow.fee.values.normal[1]",
                "`fee[0]` applies wherever this row does, so this one never applies"
            ))
        );
    }
    assert_eq!(
        fee(json!([
            {"classes": ["citizen"], "needs": ["washing"]},
            {"classes": ["poor", "citizen"], "price": 1},
            {"needs": ["washing"], "price": 3},
        ])),
        Ok(())
    );
    let mut json = full();
    json["goods"][6]["flow"]["fee"]["switch"] = json!("charter");
    assert_eq!(
        error_of(&json),
        error(
            "goods[bath].flow.fee.switch",
            "there is no switch `charter`"
        )
    );
}

#[test]
fn a_need_has_members_each_given_once() {
    let mut json = full();
    json["needs"][1]["members"] = json!([]);
    assert_eq!(
        error_of(&json),
        error("needs[fodder].members", "the need has no member")
    );
    let mut json = full();
    json["needs"][1]["members"][0]["good"] = json!("straw");
    assert_eq!(
        error_of(&json),
        error("needs[fodder].members[0].good", "there is no good `straw`")
    );
    let mut json = full();
    json["needs"][0]["members"][1]["good"] = json!("wheat");
    assert_eq!(
        error_of(&json),
        error(
            "needs[bread-grain].members[1].good",
            "`wheat` is a member twice"
        )
    );
    let mut json = full();
    json["needs"][0]["members"][1]["quantity"] = json!(0);
    assert_eq!(
        error_of(&json),
        error(
            "needs[bread-grain].members[1].quantity",
            "the quantity that fills a unit of the need is at least 1, not 0"
        )
    );
}

#[test]
fn a_member_is_forbidden_on_marks_of_the_calendar() {
    let mut json = full();
    json["needs"][0]["members"][2]["forbidden"][1]["mark"] = json!("advent");
    assert_eq!(
        error_of(&json),
        error(
            "needs[bread-grain].members[2].forbidden[1].mark",
            "there is no mark `advent`"
        )
    );
    let mut json = full();
    json["needs"][0]["members"][2]["forbidden"][1]["mark"] = json!("lent");
    assert_eq!(
        error_of(&json),
        error(
            "needs[bread-grain].members[2].forbidden[1].mark",
            "the mark `lent` is given twice"
        )
    );
    let mut json = full();
    json["needs"][0]["members"][2]["forbidden"][0]["statuses"] = json!(["clergy", "clergy"]);
    assert_eq!(
        error_of(&json),
        error(
            "needs[bread-grain].members[2].forbidden[0].statuses[1]",
            "`clergy` is given twice"
        )
    );
}

#[test]
fn a_preference_orders_every_member_for_its_classes() {
    let preference = |preferences: Value| {
        let mut json = full();
        json["needs"][0]["preferences"] = preferences;
        check(&json)
    };
    let order = json!(["rye", "wheat", "herring"]);
    assert_eq!(
        preference(json!([{"classes": [], "order": order}])),
        Err(error(
            "needs[bread-grain].preferences[0].classes",
            "the preference names no class"
        ))
    );
    assert_eq!(
        preference(json!([{"classes": ["poor", "poor"], "order": order}])),
        Err(error(
            "needs[bread-grain].preferences[0].classes[1]",
            "`poor` is given twice"
        ))
    );
    assert_eq!(
        preference(json!([
            {"classes": ["poor"], "order": order},
            {"classes": ["rich", "poor"], "order": order},
        ])),
        Err(error(
            "needs[bread-grain].preferences[1].classes[1]",
            "the class `poor` has an earlier preference"
        ))
    );
    assert_eq!(
        preference(json!([{"classes": ["poor"], "order": ["rye", "rye", "wheat"]}])),
        Err(error(
            "needs[bread-grain].preferences[0].order[1]",
            "`rye` is given twice"
        ))
    );
    assert_eq!(
        preference(json!([{"classes": ["poor"], "order": ["rye", "oats", "wheat"]}])),
        Err(error(
            "needs[bread-grain].preferences[0].order[1]",
            "`oats` is not a member of the need"
        ))
    );
    assert_eq!(
        preference(json!([{"classes": ["poor"], "order": ["rye", "wheat"]}])),
        Err(error(
            "needs[bread-grain].preferences[0].order",
            "the member `herring` is not in the order"
        ))
    );
}

#[test]
fn a_restriction_concerns_declared_goods_each_given_once() {
    let mut json = full();
    json["restrictions"][0]["when"]["values"] = json!(["famine"]);
    assert_eq!(
        error_of(&json),
        error(
            "restrictions[bakers].when.values[0]",
            "`famine` is not a value of the switch `dearth`"
        )
    );
    let mut json = full();
    json["restrictions"][0]["goods"] = json!([]);
    assert_eq!(
        error_of(&json),
        error(
            "restrictions[bakers].goods",
            "the restriction concerns no good"
        )
    );
    let mut json = full();
    json["restrictions"][0]["goods"] = json!(["wheat", "wheat"]);
    assert_eq!(
        error_of(&json),
        error("restrictions[bakers].goods[1]", "`wheat` is given twice")
    );
    let mut json = full();
    json["restrictions"][0]["goods"] = json!(["wheat", "bread"]);
    assert_eq!(
        error_of(&json),
        error("restrictions[bakers].goods[1]", "there is no good `bread`")
    );
}

#[test]
fn a_restriction_applies_where_its_act_is_done() {
    let place = |act: &str, place: Value| {
        let mut json = full();
        json["restrictions"][1]["act"] = json!(act);
        json["restrictions"][1]["place"] = place;
        json["restrictions"][1]["others"] = json!({"kind": "shut-out"});
        check(&json)
    };
    let refused = Err(error(
        "restrictions[river-merchants].place",
        "the act is not done at the place: a market is a place for buying and selling, a leg \
         for carrying and a gateway for crossing it",
    ));
    let market = json!({"kind": "market", "form": "fish-market"});
    let leg = json!({"kind": "leg", "leg_kind": "river"});
    let gateway = json!({"kind": "gateway", "gateway": "river-port"});
    let jurisdiction = json!({"kind": "jurisdiction", "actor_kind": "commune"});
    assert_eq!(place("carry", market.clone()), refused);
    assert_eq!(place("make", market.clone()), refused);
    assert_eq!(place("buy", leg.clone()), refused);
    assert_eq!(place("carry", gateway.clone()), refused);
    assert_eq!(place("buy", market), Ok(()));
    assert_eq!(place("carry", leg), Ok(()));
    assert_eq!(place("cross-gateway", gateway), Ok(()));
    for act in ["hold", "make", "carry", "cross-gateway"] {
        assert_eq!(place(act, jurisdiction.clone()), Ok(()));
    }
}

#[test]
fn a_restriction_favours_some_and_says_what_others_may_do() {
    let mut json = full();
    json["restrictions"][1]["favoured"] = json!([]);
    assert_eq!(
        error_of(&json),
        error(
            "restrictions[river-merchants].favoured",
            "the restriction favours no one"
        )
    );
    let mut json = full();
    json["restrictions"][0]["favoured"][1] =
        json!({"kind": "members", "actor_kind": "bakers-guild"});
    assert_eq!(
        error_of(&json),
        error("restrictions[bakers].favoured[1]", "it is given twice")
    );
    let mut json = full();
    json["restrictions"][2]["others"] = json!({"kind": "market", "form": "staple"});
    assert_eq!(
        error_of(&json),
        error(
            "restrictions[brewing].others",
            "only buying and selling can be confined to a market"
        )
    );
    let mut json = full();
    json["restrictions"][3]["others"] = json!({"kind": "wholesale"});
    assert_eq!(
        error_of(&json),
        error(
            "restrictions[staple].others",
            "only a restriction on selling at retail leaves others selling wholesale"
        )
    );
    let mut json = full();
    json["restrictions"][0]["others"]["fee"]["share"] = json!(0);
    assert_eq!(
        error_of(&json),
        error(
            "restrictions[bakers].others.fee.share",
            "a fee's share is at least 1"
        )
    );
    json["restrictions"][0]["others"]["fee"]["share"] = json!(1001);
    assert_eq!(
        error_of(&json),
        error(
            "restrictions[bakers].others.fee.share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    let mut json = full();
    json["restrictions"][1]["others"]["fee"]["money"] = json!(0);
    assert_eq!(
        error_of(&json),
        error(
            "restrictions[river-merchants].others.fee.money",
            "a fee for a load is at least 1, not 0"
        )
    );
}

#[test]
fn those_who_do_not_comply_buy_at_a_factor_on_the_price() {
    let mut json = full();
    json["restrictions"][0]["compliance"] = json!(1001);
    assert_eq!(
        error_of(&json),
        error(
            "restrictions[bakers].compliance",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    let mut json = full();
    json["restrictions"][0]
        .as_object_mut()
        .unwrap()
        .remove("leak_factor");
    assert_eq!(
        error_of(&json),
        error(
            "restrictions[bakers].leak_factor",
            "some do not comply, so the factor on the price at which their demand is met is given"
        )
    );
    let mut json = full();
    json["restrictions"][0]["leak_factor"] = json!(0);
    assert_eq!(
        error_of(&json),
        error("restrictions[bakers].leak_factor", "a factor is at least 1")
    );
    let mut json = full();
    json["restrictions"][0]["compliance"] = json!(1000);
    assert_eq!(
        error_of(&json),
        error(
            "restrictions[bakers].leak_factor",
            "everyone complies, so no demand is met at a factor on the price"
        )
    );
}

#[test]
fn a_ruleset_declares_at_most_a_hundred_goods() {
    let goods: Vec<Value> = (0..=MAX_GOODS)
        .map(|at| json!({"id": format!("good-{at}"), "unit": "litre", "flow": {}}))
        .collect();
    assert_eq!(
        check(&json!({"goods": goods})),
        Err(error(
            "goods",
            "there are 101 goods, and a ruleset declares at most 100, flow goods included"
        ))
    );
    assert_eq!(check(&json!({"goods": goods[..MAX_GOODS]})), Ok(()));
}

#[test]
fn a_leak_factor_of_1000_is_the_ordinary_price() {
    let mut json = full();
    json["restrictions"][0]["leak_factor"] = json!(1000);
    assert_eq!(
        error_of(&json),
        error(
            "restrictions[bakers].leak_factor",
            "a factor of 1000 is the ordinary price, at which the restriction has no effect on \
             those who do not comply"
        )
    );
}

#[test]
fn a_fee_is_charged_on_each_sale_or_shipment() {
    let fee = |act: &str, fee: Value| {
        let mut json = full();
        json["restrictions"][1]["act"] = json!(act);
        json["restrictions"][1]["place"] = json!({"kind": "jurisdiction", "actor_kind": "commune"});
        json["restrictions"][1]["others"]["fee"] = fee;
        check(&json)
    };
    let share = json!({"kind": "share", "share": 50});
    let load = json!({"kind": "load", "money": 240});
    for act in ["hold", "use", "make"] {
        assert_eq!(
            fee(act, share.clone()),
            Err(error(
                "restrictions[river-merchants].others",
                "holding, using and making involve no sale or shipment on which a fee is charged"
            ))
        );
    }
    for act in ["buy", "sell-retail", "buy-to-resell"] {
        assert_eq!(fee(act, share.clone()), Ok(()));
        assert_eq!(
            fee(act, load.clone()),
            Err(error(
                "restrictions[river-merchants].others.fee",
                "a fee on buying or selling is charged on each sale, which is not a load, so it \
                 is a share of the goods' value"
            ))
        );
    }
    for act in ["carry", "cross-gateway"] {
        assert_eq!(fee(act, share.clone()), Ok(()));
        assert_eq!(fee(act, load.clone()), Ok(()));
    }
}

#[test]
fn a_restriction_is_in_force_between_days_of_the_calendar() {
    let mut json = full();
    json["restrictions"][0]["first_date"]["month"] = json!(13);
    assert_eq!(
        error_of(&json),
        error(
            "restrictions[bakers].first_date.month",
            "13 is not a month of the modern calendar, which are numbered 1 to 12"
        )
    );
    let mut json = full();
    json["restrictions"][0]["last_date"] = json!({"year": 1199, "month": 12, "day": 31});
    assert_eq!(
        error_of(&json),
        error(
            "restrictions[bakers].last_date",
            "the last date is before the first"
        )
    );
    // A single day is both the first and the last.
    json["restrictions"][0]["last_date"] = json!({"year": 1200, "month": 1, "day": 1});
    assert_eq!(check(&json), Ok(()));
    json["restrictions"][0]
        .as_object_mut()
        .unwrap()
        .remove("first_date");
    assert_eq!(check(&json), Ok(()));
}

#[test]
fn the_dates_of_a_restriction_may_be_in_the_declared_year() {
    let calendar: Calendar = serde_json::from_value(json!({
        "year": {
            "kind": "declared",
            "months": [{"id": "first", "days": 180}, {"id": "second", "days": 185}],
            "first_year": 1519,
            "first_day": {"reckoning": "julian", "year": 1519, "month": 2, "day": 2},
        },
    }))
    .unwrap();
    let mut json = full();
    json["needs"][0]["members"][2]
        .as_object_mut()
        .unwrap()
        .remove("forbidden");
    json["restrictions"][0]["first_date"] =
        json!({"reckoning": "declared", "year": 1520, "month": "second", "day": 1});
    json["restrictions"][0]["last_date"] =
        json!({"reckoning": "declared", "year": 1521, "month": "first", "day": 1});
    let check = |json: &Value| section(json).validate(&calendar, &switches());
    assert_eq!(check(&json), Ok(()));
    json["restrictions"][0]["last_date"]["year"] = json!(1520);
    assert_eq!(
        check(&json),
        Err(error(
            "restrictions[bakers].last_date",
            "the last date is before the first"
        ))
    );
    json["restrictions"][0]["last_date"] = json!({"year": 1600, "month": 1, "day": 1});
    assert_eq!(
        check(&json),
        Err(error(
            "restrictions[bakers].last_date",
            "the first and last dates are both in the declared year or neither is"
        ))
    );
}

#[test]
fn a_good_is_found_by_its_identifier() {
    let goods = section(&full());
    let wheat = Id::try_from("wheat").unwrap();
    assert_eq!(goods.good(&wheat, "good").unwrap().id, wheat);
    assert_eq!(
        goods.good(&Id::try_from("salt").unwrap(), "good"),
        Err(error("good", "there is no good `salt`"))
    );
}
