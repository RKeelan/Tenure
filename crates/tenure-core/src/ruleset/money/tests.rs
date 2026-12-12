use serde_json::{Value, json};

use super::*;

fn switches() -> Switches {
    serde_json::from_value(json!([
        {"id": "coinage", "values": ["sound", "debased"], "default": "sound", "set_by": ["command"]},
    ]))
    .unwrap()
}

/// The section with every field, written as it serialises.
fn full() -> Value {
    json!({
        "money_of_account": {
            "base_unit": "hundredth-denier",
            "units": [
                {"id": "denier", "base_units": 100},
                {"id": "sou", "base_units": 1200},
                {"id": "livre", "base_units": {"value": 24000, "note": "twenty sous"}},
            ],
            "accounts_in": "livre",
        },
        "money_good": {
            "good": "silver",
            "par": 6,
            "outside": [
                {"gateway": "river-port", "sells": 5800, "buys": {"money": 5600, "per": 1}},
                {"gateway": "west-road", "sells": {"money": 11500, "per": 2}, "buys": 5500},
            ],
        },
        "mints": [
            {
                "id": "town-mint",
                "when": {"switch": "coinage", "values": ["debased"]},
                "recipe": "strike-deniers",
                "actor_kind": "crown",
                "face_value": {"switch": "coinage", "values": {"sound": 24000, "debased": 30000}},
                "quota": 2_400_000,
            },
        ],
        "obligations": {
            "claims": {
                "buyers": [{"kind": "occupation", "occupation": "money-changer"}, {"kind": "lenders"}],
                "discount": {
                    "per_year": {"switch": "coinage", "values": {"debased": 150}, "default": 80},
                    "by_issue": [{"multiple": 500, "share": 0}, {"multiple": 1000, "share": 100}],
                },
            },
        },
        "rate_tables": {
            "reckoning_units": [{"id": "pound-of-silver"}],
            "tables": [
                {
                    "id": "receivers-rates",
                    "posted_by": "crown",
                    "entries": [
                        {
                            "good": "wheat",
                            "rate": {"kind": "fixed", "price": {"money": 1, "per": 400}},
                            "bounds": {"below": 200, "above": 500},
                        },
                        {"good": "barley", "rate": {"kind": "market", "factor": 900}},
                        {"unit": "pound-of-silver", "rate": {"kind": "scenario", "default": 40}},
                    ],
                },
                {
                    "id": "custom",
                    "entries": [
                        {
                            "good": "cloth",
                            "rate": {
                                "switch": "coinage",
                                "values": {"sound": {"kind": "fixed", "price": 300}, "debased": {"kind": "market", "factor": 1000}},
                            },
                        },
                    ],
                },
            ],
        },
    })
}

fn section(json: &Value) -> MoneySection {
    serde_json::from_value(json.clone()).unwrap()
}

/// The error from checking the section `json`.
fn error_of(json: &Value) -> FieldError {
    section(json)
        .validate(&switches())
        .expect_err("the section is refused")
}

fn error(field: &str, message: &str) -> FieldError {
    FieldError::new(field, message)
}

#[test]
fn a_section_with_every_field_is_read_and_written_back() {
    let json = full();
    let money = section(&json);
    money.validate(&switches()).unwrap();
    assert_eq!(serde_json::to_value(&money).unwrap(), json);
    assert_eq!(
        money
            .money_of_account
            .units
            .get("livre")
            .unwrap()
            .base_units
            .get(),
        Money(24000)
    );
    let mint = money.mints.get("town-mint").unwrap();
    assert_eq!(mint.face_value.get("debased").unwrap().get(), Money(30000));
    assert!(!money.rate_tables.is_empty());
}

#[test]
fn only_the_money_of_account_is_required() {
    let json = json!({"money_of_account": {"base_unit": "as", "accounts_in": "as"}});
    let money = section(&json);
    money.validate(&switches()).unwrap();
    assert!(money.rate_tables.is_empty());
    assert_eq!(serde_json::to_value(&money).unwrap(), json);
}

#[test]
fn the_money_of_account_has_named_units_of_base_units() {
    let mut json = full();
    json["money_of_account"]["units"][0]["id"] = json!("hundredth-denier");
    assert_eq!(
        error_of(&json),
        error(
            "money_of_account.units[hundredth-denier].id",
            "`hundredth-denier` is the name of the base unit"
        )
    );
    let mut json = full();
    json["money_of_account"]["units"][1]["base_units"] = json!(0);
    assert_eq!(
        error_of(&json),
        error(
            "money_of_account.units[sou].base_units",
            "a named unit's number of base units is at least 1, not 0"
        )
    );
    let mut json = full();
    json["money_of_account"]["accounts_in"] = json!("mark");
    assert_eq!(
        error_of(&json),
        error(
            "money_of_account.accounts_in",
            "`mark` is neither the base unit nor a named unit"
        )
    );
    json["money_of_account"]["accounts_in"] = json!("hundredth-denier");
    section(&json).validate(&switches()).unwrap();
}

#[test]
fn the_accounts_do_not_depend_on_a_switch() {
    let mut json = full();
    json["money_of_account"]["units"][0]["base_units"] =
        json!({"switch": "coinage", "values": {"sound": 100, "debased": 120}});
    let error = serde_json::from_value::<MoneySection>(json).unwrap_err();
    assert!(error.to_string().contains("switch"), "{error}");
    let mut json = full();
    json["money_good"]["par"] = json!({"switch": "coinage", "values": {"sound": 6}, "default": 5});
    assert!(serde_json::from_value::<MoneySection>(json).is_err());
    let mut json = full();
    json["money_good"]["when"] = json!({"switch": "coinage", "values": ["sound"]});
    let error = serde_json::from_value::<MoneySection>(json).unwrap_err();
    assert!(
        error.to_string().contains("unknown field `when`"),
        "{error}"
    );
}

#[test]
fn the_money_good_has_a_par_and_outside_prices() {
    let mut json = full();
    json["money_good"]["par"] = json!(0);
    assert_eq!(
        error_of(&json),
        error("money_good.par", "a par is at least 1, not 0")
    );
    json["money_good"]["par"] = json!(2_147_483_648_i64);
    assert_eq!(
        error_of(&json),
        error(
            "money_good.par",
            "2147483648 is too high a par: a par is less than 2^31 base units, the highest price \
             the simulation holds"
        )
    );
    json["money_good"]["par"] = json!(2_147_483_647_i64);
    section(&json).validate(&switches()).unwrap();
    let mut json = full();
    json["money_good"]["outside"][1]["gateway"] = json!("river-port");
    assert_eq!(
        error_of(&json),
        error(
            "money_good.outside[1].gateway",
            "the gateway `river-port` is given twice"
        )
    );
    let mut json = full();
    json["money_good"]["outside"][0]["sells"] = json!(0);
    assert_eq!(
        error_of(&json),
        error(
            "money_good.outside[0].sells.money",
            "0 is not a price, which is at least 1 base unit"
        )
    );
    let mut json = full();
    json["money_good"]["outside"][0]["buys"] = json!({"money": 1, "per": 0});
    assert_eq!(
        error_of(&json),
        error(
            "money_good.outside[0].buys.per",
            "a price is for at least 1 unit of the good"
        )
    );
    // 11,500 for 2 is 5,750, which is above 5,500 and below 5,800.
    let mut json = full();
    json["money_good"]["outside"][1]["buys"] = json!(5751);
    assert_eq!(
        error_of(&json),
        error(
            "money_good.outside[1].buys",
            "the outside world buys the good dearer than it sells it"
        )
    );
    json["money_good"]["outside"][1]["buys"] = json!({"money": 11500, "per": 2});
    section(&json).validate(&switches()).unwrap();
}

#[test]
fn a_mint_strikes_at_least_one_base_unit_under_every_value() {
    let mut json = full();
    json["mints"][0]["face_value"]["values"]["debased"] = json!(0);
    assert_eq!(
        error_of(&json),
        error(
            "mints[town-mint].face_value.values.debased",
            "a face value is at least 1, not 0"
        )
    );
    let mut json = full();
    json["mints"][0]["quota"] = json!(-5);
    assert_eq!(
        error_of(&json),
        error("mints[town-mint].quota", "a quota is at least 1, not -5")
    );
    let mut json = full();
    json["mints"][0]["when"]["values"] = json!(["sound", "debased"]);
    assert_eq!(
        error_of(&json),
        error(
            "mints[town-mint].when.values",
            "it names every value of the switch `coinage`, so it always holds"
        )
    );
    let mut json = full();
    json["mints"][0]["face_value"]["switch"] = json!("reform");
    assert_eq!(
        error_of(&json),
        error(
            "mints[town-mint].face_value.switch",
            "there is no switch `reform`"
        )
    );
}

#[test]
fn claims_have_buyers_and_a_discount_that_rises_with_issue() {
    let mut json = full();
    json["obligations"]["claims"]["buyers"] = json!([]);
    assert_eq!(
        error_of(&json),
        error("obligations.claims.buyers", "there is no buyer of claims")
    );
    let mut json = full();
    json["obligations"]["claims"]["buyers"][1] =
        json!({"kind": "occupation", "occupation": "money-changer"});
    assert_eq!(
        error_of(&json),
        error("obligations.claims.buyers[1]", "it is given twice")
    );
    let mut json = full();
    json["obligations"]["claims"]["discount"]["per_year"]["values"] = json!({"rising": 1});
    assert_eq!(
        error_of(&json),
        error(
            "obligations.claims.discount.per_year.values.rising",
            "`rising` is not a value of the switch `coinage`"
        )
    );
    let steps = "obligations.claims.discount.by_issue";
    for (by_issue, field, message) in [
        (
            json!([{"multiple": 500, "share": 0}, {"multiple": 500, "share": 100}]),
            "[1].multiple",
            "the multiples ascend from step to step",
        ),
        (
            json!([{"multiple": 500, "share": 200}, {"multiple": 1000, "share": 100}]),
            "[1].share",
            "the discount does not fall as the issuer's claims rise",
        ),
        (
            json!([{"multiple": 500, "share": 1001}]),
            "[0].share",
            "1001 is too large for a share in thousandths, which is at most 1000",
        ),
    ] {
        let mut json = full();
        json["obligations"]["claims"]["discount"]["by_issue"] = by_issue;
        assert_eq!(error_of(&json), error(&format!("{steps}{field}"), message));
    }
    let mut json = full();
    json["obligations"]["claims"]["discount"] = json!({});
    section(&json).validate(&switches()).unwrap();
}

#[test]
fn a_rate_table_entry_is_for_one_good_or_reckoning_unit() {
    let table = "rate_tables.tables[receivers-rates]";
    let cases = [
        (json!([]), "entries", "the table has no entry"),
        (
            json!([{"good": "wheat", "unit": "pound-of-silver", "rate": {"kind": "scenario", "default": 40}}]),
            "entries[0].unit",
            "an entry is for a good or a reckoning unit, not both",
        ),
        (
            json!([{"rate": {"kind": "scenario", "default": 40}}]),
            "entries[0].good",
            "an entry needs a `good` or a reckoning `unit`",
        ),
        (
            json!([{"good": "silver", "rate": {"kind": "scenario", "default": 40}}]),
            "entries[0].good",
            "`silver` is the money good, which converts to money at par and has no rate",
        ),
        (
            json!([{"unit": "mark", "rate": {"kind": "scenario", "default": 40}}]),
            "entries[0].unit",
            "there is no reckoning unit `mark`",
        ),
        (
            json!([{"good": "wheat", "rate": {"kind": "scenario", "default": 40}}, {"good": "wheat", "rate": {"kind": "scenario", "default": 40}}]),
            "entries[1].good",
            "`wheat` has an earlier entry in the table",
        ),
        (
            json!([{"unit": "pound-of-silver", "rate": {"kind": "scenario", "default": 40}}, {"unit": "pound-of-silver", "rate": {"kind": "scenario", "default": 40}}]),
            "entries[1].unit",
            "`pound-of-silver` has an earlier entry in the table",
        ),
        (
            json!([{"unit": "pound-of-silver", "rate": {"kind": "market", "factor": 1000}}]),
            "entries[0].rate",
            "a reckoning unit has no market price, so its rate is fixed or the scenario's",
        ),
        (
            json!([{"good": "wheat", "rate": {"kind": "market", "factor": 0}}]),
            "entries[0].rate.factor",
            "a factor is at least 1",
        ),
        (
            json!([{"good": "wheat", "rate": {"kind": "fixed", "price": {"money": 0, "per": 2}}}]),
            "entries[0].rate.price.money",
            "0 is not a price, which is at least 1 base unit",
        ),
        (
            json!([{"good": "wheat", "rate": {"kind": "scenario", "default": 40}, "bounds": {"below": 100, "above": 100}}]),
            "entries[0].rate",
            "a rate the scenario gives by date is not revised by the poster",
        ),
        (
            json!([{"good": "wheat", "rate": {"kind": "market", "factor": 1000}, "bounds": {"below": 1000, "above": 100}}]),
            "entries[0].bounds.below",
            "1000 is too large for a share below the rate in thousandths, which is at most 999",
        ),
        (
            json!([{"good": "wheat", "rate": {"kind": "market", "factor": 1000}, "bounds": {"below": 999, "above": 1_000_001}}]),
            "entries[0].bounds.above",
            "1000001 is too large for a share above the rate in thousandths, which is at most \
             1000000",
        ),
        (
            json!([{"good": "wheat", "rate": {"kind": "market", "factor": 1_000_001}}]),
            "entries[0].rate.factor",
            "1000001 is too large for a factor in thousandths, which is at most 1000000",
        ),
        (
            json!([{"unit": "pound-of-silver", "rate": {"kind": "scenario", "default": 0}}]),
            "entries[0].rate.default.money",
            "0 is not a price, which is at least 1 base unit",
        ),
        // 2³⁰ base units an item, raised by 1000 thousandths, is 2³¹, too high for a price.
        (
            json!([{"good": "wheat", "rate": {"kind": "fixed", "price": 1_073_741_824_i64}, "bounds": {"below": 0, "above": 1000}}]),
            "entries[0].rate.price",
            "raised by 1000 thousandths, the price is too high: a price is less than 2^31 base \
             units for an item",
        ),
    ];
    for (entries, field, message) in cases {
        let mut json = full();
        json["rate_tables"]["tables"][0]["entries"] = entries;
        assert_eq!(error_of(&json), error(&format!("{table}.{field}"), message));
    }
}

#[test]
fn only_a_table_an_actor_posts_has_bounds() {
    let mut json = full();
    json["rate_tables"]["tables"][1]["entries"][0]["bounds"] = json!({"below": 0, "above": 0});
    assert_eq!(
        error_of(&json),
        error(
            "rate_tables.tables[custom].entries[0].bounds",
            "only an actor that posts a table revises its rates, and the ruleset posts this one"
        )
    );
}

#[test]
fn a_poster_may_raise_a_rate_as_far_as_the_simulation_holds_it() {
    let mut json = full();
    let bounds = json!({"below": 999, "above": 999});
    json["rate_tables"]["tables"][0]["entries"] = json!([
        {"good": "wheat", "rate": {"kind": "fixed", "price": 1_073_741_823_i64}, "bounds": bounds},
        {"good": "barley", "rate": {"kind": "market", "factor": 1_000_000}, "bounds": {"below": 0, "above": 1_000_000}},
    ]);
    section(&json).validate(&switches()).unwrap();
    let price = UnitPrice::from(Money(1_073_741_824));
    assert!(price.raised_fits(999) && !price.raised_fits(1000));
}

#[test]
fn a_poster_may_lower_a_rate_only_as_far_as_a_price_that_is_not_nothing() {
    // 1 base unit for 8,590 kilograms, lowered to a thousandth, is less than half of 2⁻³² of a
    // base unit a gram; for 8,589 kilograms it is just more.
    let price = |per: u32| UnitPrice {
        money: Number::new(Money(1)),
        per: Some(Number::new(per)),
    };
    assert!(price(8589).lowered_fits(999) && !price(8590).lowered_fits(999));
    assert!(price(8590).lowered_fits(998) && price(8590).lowered_fits(0));
    let mut json = full();
    json["rate_tables"]["tables"][0]["entries"][0]["rate"]["price"] =
        json!({"money": 1, "per": 8590});
    json["rate_tables"]["tables"][0]["entries"][0]["bounds"]["below"] = json!(999);
    assert_eq!(
        error_of(&json),
        error(
            "rate_tables.tables[receivers-rates].entries[0].rate.price",
            "lowered by 999 thousandths, the price is too low: it rounds to nothing for a \
             thousandth of a unit"
        )
    );
    json["rate_tables"]["tables"][0]["entries"][0]["rate"]["price"] =
        json!({"money": 1, "per": 8589});
    section(&json).validate(&switches()).unwrap();
}

#[test]
fn a_switched_rate_is_checked_under_every_value() {
    let mut json = full();
    json["rate_tables"]["tables"][1]["entries"][0]["rate"]["values"]["debased"]["factor"] =
        json!(0);
    assert_eq!(
        error_of(&json),
        error(
            "rate_tables.tables[custom].entries[0].rate.values.debased.factor",
            "a factor is at least 1"
        )
    );
}

#[test]
fn a_price_is_whole_base_units_for_one_unit_or_a_stated_number() {
    let bare: UnitPrice = serde_json::from_value(json!(120)).unwrap();
    assert_eq!(bare, UnitPrice::from(Money(120)));
    assert_eq!(bare.per(), 1);
    let noted: UnitPrice =
        serde_json::from_value(json!({"value": 120, "note": "a denier and a fifth"})).unwrap();
    assert_eq!(noted.money.get(), Money(120));
    assert!(noted.per.is_none());
    let per: UnitPrice = serde_json::from_value(json!({"money": 1, "per": 400})).unwrap();
    assert_eq!(per.per(), 400);
    assert_eq!(
        serde_json::to_value(&per).unwrap(),
        json!({"money": 1, "per": 400})
    );
    let money_alone: UnitPrice = serde_json::from_value(json!({"money": 7})).unwrap();
    assert_eq!(money_alone.per(), 1);
    assert_eq!(serde_json::to_value(&money_alone).unwrap(), json!(7));
    for (json, expected) in [
        (
            json!({"money": 1, "per": 2, "unit": "kg"}),
            "unknown field `unit`",
        ),
        (json!({"per": 2}), "unknown field `per`"),
        (json!(1.5), "1.5 is not an integer"),
    ] {
        let error = serde_json::from_value::<UnitPrice>(json.clone())
            .map(|_| ())
            .unwrap_err();
        assert!(
            error.to_string().contains(expected),
            "{json}: {error} does not contain {expected:?}"
        );
    }
    let error = serde_json::from_str::<UnitPrice>(r#"{"money": 1, "money": 2}"#).unwrap_err();
    assert!(
        error.to_string().contains("duplicate field `money`"),
        "{error}"
    );
}

#[test]
fn a_price_is_divided_once_into_the_price_per_unit_of_quantity() {
    // 1,000 base units a kilogram is 1 a gram, exactly; 1 for 400 kg is 1/400,000 a gram,
    // rounded once to the nearest 2^-32.
    let kilogram = UnitPrice::from(Money(1000));
    assert_eq!(kilogram.to_price(false), Some(Price::ONE));
    assert_eq!(kilogram.to_price(true), Price::from_money(Money(1000)));
    let bulk: UnitPrice = serde_json::from_value(json!({"money": 1, "per": 400})).unwrap();
    let price = bulk.to_price(false).unwrap();
    assert_eq!(
        price,
        Price::from_ratio(Money(1), Quantity(400_000)).unwrap()
    );
    assert_eq!(price.raw(), 10_737);
    // The cost of 400 kg at that price is the 1 base unit the ruleset gave.
    assert_eq!(price.cost(Quantity(400_000)), Money(1));
    assert_eq!(bulk.to_price(true).unwrap().cost(Quantity(400)), Money(1));
}

#[test]
fn a_price_is_one_the_simulation_can_hold_for_any_good() {
    let price = |json: Value| serde_json::from_value::<UnitPrice>(json).unwrap();
    // Just under 2^31 base units an item is the highest price.
    price(json!(2_147_483_647)).check().unwrap();
    assert_eq!(
        price(json!(2_147_483_648_i64)).check(),
        Err(error(
            "money",
            "2147483648 base units for 1 units is too high a price: a price is less than 2^31 \
             base units for an item"
        ))
    );
    price(json!({"money": 4_294_967_294_i64, "per": 2}))
        .check()
        .unwrap();
    assert!(
        price(json!({"money": 4_294_967_296_i64, "per": 2}))
            .check()
            .is_err()
    );
    // One base unit for 2^32 thousandths rounds to nothing; for fewer it rounds to the step.
    price(json!({"money": 1, "per": 2_147_483}))
        .check()
        .unwrap();
    assert_eq!(
        price(json!({"money": 1, "per": 4_294_967_295_u32})).check(),
        Err(error(
            "per",
            "1 base units for 4294967295 units is too low a price: it is less than half of 2^-32 \
             of a base unit for a thousandth of a unit, which rounds to nothing"
        ))
    );
    assert_eq!(
        price(json!(-3)).check(),
        Err(error(
            "money",
            "-3 is not a price, which is at least 1 base unit"
        ))
    );
    assert_eq!(
        UnitPrice::from(Money(1)).to_price(false).unwrap().raw(),
        4_294_967
    );
}

#[test]
fn prices_compare_as_the_amounts_they_are() {
    let price = |json: Value| serde_json::from_value::<UnitPrice>(json).unwrap();
    assert_eq!(
        price(json!({"money": 3, "per": 2})).compare(&price(json!({"money": 6, "per": 4}))),
        Ordering::Equal
    );
    assert_eq!(
        price(json!(2)).compare(&price(json!({"money": 3, "per": 2}))),
        Ordering::Greater
    );
    assert_eq!(
        price(json!({"money": 1, "per": 3})).compare(&price(json!({"money": 1, "per": 2}))),
        Ordering::Less
    );
}

#[test]
fn the_price_schema_has_both_forms() {
    let schema = schemars::schema_for!(UnitPrice);
    let json = schema.as_value();
    assert_eq!(json["title"], "UnitPrice");
    assert_eq!(json["anyOf"][1]["required"], json!(["money"]));
}
