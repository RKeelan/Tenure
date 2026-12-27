use serde_json::{Value, json};

use super::super::tests::{check, error, error_of, full, section};
use super::*;
use crate::ruleset::goods::{Act, Others, Place, Restriction};

/// The error from checking `full()` with its mode `at` changed by `change`.
fn mode_error(at: usize, change: &dyn Fn(&mut Value)) -> FieldError {
    let mut json = full();
    change(&mut json["carriage"]["modes"][at]);
    error_of(&json)
}

/// The error from checking `full()` with its kinds of leg changed by `change`.
fn legs_error(change: &dyn Fn(&mut Value)) -> FieldError {
    let mut json = full();
    change(&mut json["legs"]);
    error_of(&json)
}

fn id(id: &str) -> Id {
    Id::new(id).unwrap()
}

#[test]
fn carriage_and_kinds_of_leg_are_read_and_found_by_identifier() {
    let json = full();
    check(&json).unwrap();
    let markets = section(&json);
    let carriage = markets.carriage.as_ref().unwrap();
    assert_eq!(carriage.walking_speed.get(), 5000);
    let cart = carriage.modes.get("cart").unwrap();
    assert_eq!(cart.forbidden[0].hours, Some(Hours::Daylight));
    assert_eq!(cart.forbidden[1].hours, None);
    assert!(matches!(cart.load, Load::Goods { .. }));
    assert_eq!(cart.capital[0].quantity.get(), Quantity(2));
    assert_eq!(cart.official.as_ref().unwrap().money.get(), Money(0));
    let barge = carriage.modes.get("barge").unwrap();
    assert!(matches!(barge.loss, Some(TransitLoss::Voyage { .. })));
    assert_eq!(
        barge
            .downstream
            .as_ref()
            .unwrap()
            .speed
            .as_ref()
            .unwrap()
            .get(),
        40
    );
    let drove = carriage.modes.get("drove").unwrap();
    assert!(matches!(drove.load, Load::Drove { .. }) && drove.loss.is_none());

    let legs = markets.legs.as_ref().unwrap();
    assert_eq!(legs.fielded.get(), 250);
    let river = markets.leg_kind(&id("river"), "leg_kind").unwrap();
    assert!(river.water);
    assert_eq!(river.serve, Some(Serve::OfficialFirst));
    let road = markets.leg_kind(&id("road"), "leg_kind").unwrap();
    assert!(!road.water && road.season.is_none() && road.depot.is_none());
    assert_eq!(
        markets.leg_kind(&id("sea"), "leg_kind").unwrap_err(),
        error("leg_kind", "there is no kind of leg `sea`")
    );

    // Without kinds of leg, none is found, and carriage and legs may both be left out, with the
    // kinds of gateway and consignments that name modes and the stockholding that names those.
    let mut json = full();
    let object = json.as_object_mut().unwrap();
    object.remove("carriage");
    for key in ["legs", "gateways", "consignments", "stockholding"] {
        object.remove(key);
    }
    check(&json).unwrap();
    assert_eq!(
        section(&json)
            .leg_kind(&id("road"), "leg_kind")
            .unwrap_err(),
        error("leg_kind", "there is no kind of leg `road`")
    );
    let mut json = full();
    json["carriage"] = json!({"walking_speed": 4000});
    json["legs"] = json!({"fielded": 1000});
    for key in ["gateways", "consignments", "stockholding"] {
        json.as_object_mut().unwrap().remove(key);
    }
    check(&json).unwrap();
    assert_eq!(serde_json::to_value(section(&json)).unwrap(), json);
}

#[test]
fn the_walking_speed_and_the_share_fielded_are_checked() {
    let mut json = full();
    json["carriage"]["walking_speed"] = json!(0);
    assert_eq!(
        error_of(&json),
        error("carriage.walking_speed", "a walking speed is at least 1")
    );
    assert_eq!(
        legs_error(&|legs| legs["fielded"] = json!(0)),
        error("legs.fielded", "the share of labour fielded is at least 1")
    );
    assert_eq!(
        legs_error(&|legs| legs["fielded"] = json!(1001)),
        error(
            "legs.fielded",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
}

#[test]
fn a_mode_uses_declared_kinds_of_leg_each_once() {
    assert_eq!(
        mode_error(0, &|mode| mode["legs"] = json!([])),
        error(
            "carriage.modes[cart].legs",
            "the mode can use no kind of leg"
        )
    );
    assert_eq!(
        mode_error(0, &|mode| mode["legs"] = json!(["road", "road"])),
        error("carriage.modes[cart].legs[1]", "`road` is given twice")
    );
    assert_eq!(
        mode_error(0, &|mode| mode["legs"] = json!(["road", "sea"])),
        error(
            "carriage.modes[cart].legs[1]",
            "there is no kind of leg `sea`"
        )
    );
    let mut json = full();
    json.as_object_mut().unwrap().remove("legs");
    assert_eq!(
        error_of(&json),
        error(
            "carriage.modes[cart].legs[0]",
            "there is no kind of leg `road`"
        )
    );
}

#[test]
fn a_ban_names_a_declared_switch() {
    assert_eq!(
        mode_error(0, &|mode| {
            mode["forbidden"][0]["when"] = json!({"switch": "plague", "values": ["declared"]});
        }),
        error(
            "carriage.modes[cart].forbidden[0].when.switch",
            "there is no switch `plague`"
        )
    );
}

#[test]
fn a_load_is_at_least_a_kilogram_or_a_head() {
    assert_eq!(
        mode_error(0, &|mode| mode["load"]["kilograms"] = json!(0)),
        error(
            "carriage.modes[cart].load.kilograms",
            "a load in kilograms is at least 1"
        )
    );
    assert_eq!(
        mode_error(2, &|mode| mode["load"]["head"] = json!(0)),
        error(
            "carriage.modes[drove].load.head",
            "the head of a drove is at least 1"
        )
    );
    assert_eq!(
        mode_error(2, &|mode| mode["load"]["loss"] = json!(1001)),
        error(
            "carriage.modes[drove].load.loss",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        mode_error(2, &|mode| mode["loss"] =
            json!({"kind": "distance", "share": 5})),
        error(
            "carriage.modes[drove].loss",
            "a drove loses head each day by its load's loss, not a share of a cargo"
        )
    );
}

#[test]
fn capital_is_goods_that_can_serve_as_capital() {
    assert_eq!(
        mode_error(0, &|mode| mode["capital"][0]["good"] = json!("mule")),
        error(
            "carriage.modes[cart].capital[0].good",
            "there is no good `mule`"
        )
    );
    assert_eq!(
        mode_error(0, &|mode| mode["capital"][0]["good"] = json!("wheat")),
        error(
            "carriage.modes[cart].capital[0].good",
            "`wheat` cannot serve as capital"
        )
    );
    assert_eq!(
        mode_error(0, &|mode| {
            mode["capital"] = json!([{"good": "ox", "quantity": 2}, {"good": "ox", "quantity": 1}]);
        }),
        error(
            "carriage.modes[cart].capital[1].good",
            "`ox` is given twice"
        )
    );
    assert_eq!(
        mode_error(0, &|mode| mode["capital"][0]["quantity"] = json!(0)).field,
        "carriage.modes[cart].capital[0].quantity"
    );
}

#[test]
fn a_mode_has_a_crew_of_occupations_each_once() {
    assert_eq!(
        mode_error(0, &|mode| mode["crew"] = json!([])),
        error(
            "carriage.modes[cart].crew",
            "the mode has no crew to carry for it"
        )
    );
    assert_eq!(
        mode_error(0, &|mode| mode["crew"][1]["occupation"] = json!("carter")),
        error(
            "carriage.modes[cart].crew[1].occupation",
            "`carter` is given twice"
        )
    );
    assert_eq!(
        mode_error(0, &|mode| mode["crew"][0]["persons"] = json!(0)),
        error(
            "carriage.modes[cart].crew[0].persons",
            "a crew is at least 1"
        )
    );
}

#[test]
fn speeds_and_charges_are_checked() {
    assert_eq!(
        mode_error(0, &|mode| mode["speed"] = json!(0)),
        error(
            "carriage.modes[cart].speed",
            "a speed in kilometres a day is at least 1"
        )
    );
    assert_eq!(
        mode_error(0, &|mode| mode["tariff"]["money"] = json!(-1)),
        error(
            "carriage.modes[cart].tariff.money",
            "-1 is less than 0, and a charge is at least 0"
        )
    );
    assert_eq!(
        mode_error(0, &|mode| mode["tariff"]["per"] = json!(0)),
        error(
            "carriage.modes[cart].tariff.per",
            "the tonnes or tonne-kilometres a charge is for is at least 1"
        )
    );
    assert_eq!(
        mode_error(0, &|mode| mode["official"]["money"] = json!(-1)).field,
        "carriage.modes[cart].official.money"
    );
    assert_eq!(
        mode_error(0, &|mode| mode["handling"]["charge"]["per"] = json!(0)).field,
        "carriage.modes[cart].handling.charge.per"
    );
    assert_eq!(
        mode_error(0, &|mode| mode["handling"]["stations"] = json!(0)),
        error(
            "carriage.modes[cart].handling.stations",
            "the distance between relay stations is at least 1"
        )
    );
}

#[test]
fn only_a_mode_on_water_has_a_speed_or_tariff_for_a_current() {
    assert_eq!(
        mode_error(0, &|mode| mode["upstream"] = json!({"speed": 10})),
        error(
            "carriage.modes[cart].upstream",
            "the mode uses no kind of leg on water, so it never meets a current"
        )
    );
    assert_eq!(
        mode_error(1, &|mode| mode["downstream"] = json!({})),
        error(
            "carriage.modes[barge].downstream",
            "it gives neither a speed nor a tariff, so it is the same as still water"
        )
    );
    assert_eq!(
        mode_error(1, &|mode| mode["upstream"]["speed"] = json!(0)).field,
        "carriage.modes[barge].upstream.speed"
    );
    assert_eq!(
        mode_error(1, &|mode| mode["upstream"]["tariff"]["per"] = json!(0)).field,
        "carriage.modes[barge].upstream.tariff.per"
    );
    assert_eq!(
        mode_error(1, &|mode| mode["upstream"]["official"]["per"] = json!(0)).field,
        "carriage.modes[barge].upstream.official.per"
    );
    assert_eq!(
        mode_error(1, &|mode| {
            mode.as_object_mut().unwrap().remove("official");
        }),
        error(
            "carriage.modes[barge].upstream.official",
            "the mode has no tariff for official traffic for this to replace"
        )
    );
}

#[test]
fn a_loss_on_the_way_is_a_share_from_1_to_1000() {
    assert_eq!(
        mode_error(0, &|mode| mode["loss"]["share"] = json!(0)),
        error(
            "carriage.modes[cart].loss.share",
            "a share of the cargo is at least 1"
        )
    );
    assert_eq!(
        mode_error(1, &|mode| mode["loss"]["share"] = json!(1001)),
        error(
            "carriage.modes[barge].loss.share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
}

#[test]
fn there_are_at_most_as_many_kinds_of_leg_as_16_bits_number() {
    let with = |count: usize| {
        let mut json = full();
        let kinds = json["legs"]["kinds"].as_array_mut().unwrap();
        let more = count - kinds.len();
        kinds.extend((0..more).map(|at| json!({"id": format!("path-{at}")})));
        json
    };
    check(&with(65_536)).unwrap();
    assert_eq!(
        error_of(&with(65_537)),
        error(
            "legs.kinds",
            "there are 65537 kinds of leg, and a ruleset declares at most 65536"
        )
    );
}

#[test]
fn a_kind_of_leg_has_a_season_a_tariff_and_a_depot_that_check() {
    assert_eq!(
        legs_error(&|legs| legs["kinds"][3]["season"] = json!("sailing")),
        error("legs.kinds[canal].season", "there is no mark `sailing`")
    );
    assert_eq!(
        legs_error(&|legs| legs["kinds"][2]["tariff"] = json!(0)),
        error("legs.kinds[river].tariff", "a factor is at least 1")
    );
    assert_eq!(
        legs_error(&|legs| legs["kinds"][2]["depot"] = json!("cellar")),
        error(
            "legs.kinds[river].depot",
            "there is no kind of store `cellar`"
        )
    );
    assert_eq!(
        legs_error(&|legs| legs["kinds"][2]["depot"] = json!("bin")),
        error(
            "legs.kinds[river].depot",
            "the kind of store `bin` does not lie at depots"
        )
    );
}

#[test]
fn the_kinds_of_leg_that_restrictions_name_are_resolved() {
    let markets = section(&full());
    let mut goods: GoodsSection = serde_json::from_value(json!({
        "goods": [{"id": "wheat", "unit": "kilogram", "mass": 1000}],
    }))
    .unwrap();
    let restriction = Restriction {
        place: Place::Leg {
            leg_kind: id("river"),
        },
        ..serde_json::from_value(json!({
            "id": "boatmen",
            "goods": ["wheat"],
            "act": "carry",
            "place": {"kind": "leg", "leg_kind": "river"},
            "favoured": [{"kind": "members", "actor_kind": "boatmen"}],
            "others": {"kind": "shut-out"},
        }))
        .unwrap()
    };
    assert_eq!(restriction.act, Act::Carry);
    assert_eq!(restriction.others, Others::ShutOut {});
    goods.restrictions = Declarations::new(vec![restriction.clone()]).unwrap();
    markets.resolve_goods(&goods).unwrap();
    let mut changed = restriction;
    changed.place = Place::Leg {
        leg_kind: id("sea"),
    };
    goods.restrictions = Declarations::new(vec![changed]).unwrap();
    assert_eq!(
        markets.resolve_goods(&goods).unwrap_err(),
        error(
            "restrictions[boatmen].place.leg_kind",
            "there is no kind of leg `sea`"
        )
    );
}
