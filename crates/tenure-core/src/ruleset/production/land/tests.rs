use serde_json::{Value, json};

use super::super::tests::{
    calendar, changed, check, error, error_of, full, goods, section, switches,
};
use super::*;

/// The error from checking `full()` with the kind of land `kind` changed by `change`.
fn kind_changed(kind: usize, change: &dyn Fn(&mut Value)) -> FieldError {
    changed(&|json| change(&mut json["land_use"]["kinds"][kind]))
}

/// The error from checking `full()` with the field `field` of the conversion at `at` set to
/// `value`.
fn conversion(at: usize, field: &str, value: Value) -> FieldError {
    changed(&|json| json["land_use"]["conversions"][at][field] = value.clone())
}

/// The error from checking `full()` with the field `field` of the common right at `at` set to
/// `value`.
fn right(at: usize, field: &str, value: Value) -> FieldError {
    changed(&|json| json["common_rights"][at][field] = value.clone())
}

#[test]
fn land_use_and_common_rights_are_read() {
    let production = section(&full());
    production
        .validate(&goods(), &calendar(), &switches())
        .unwrap();
    let id = |id: &str| Id::new(id).unwrap();
    let arable = production.land_kind(&id("arable"), "land_kind").unwrap();
    assert!(arable.rotate && arable.grows(&id("wheat")) && arable.grows(&id("beans")));
    assert!(arable.is_grazed() && !arable.grows(&id("rice")));
    assert_eq!(arable.courses[1].share().get(), 300);
    assert_eq!(arable.condition.as_ref().unwrap().crops[0].least.get(), 600);
    let paddy = production.land_kind(&id("paddy"), "land_kind").unwrap();
    assert!(!paddy.is_grazed());
    assert_eq!(
        paddy.depends_on.as_ref().unwrap().reverts_to().as_str(),
        "marsh"
    );
    let pasture = production.land_kind(&id("pasture"), "land_kind").unwrap();
    assert_eq!(
        pasture.depends_on.as_ref().unwrap().reverts_to().as_str(),
        "marsh"
    );
    assert!(
        production
            .land_kind(&id("marsh"), "land_kind")
            .unwrap()
            .is_closed()
    );
    let hillside = production.land_kind(&id("hillside"), "land_kind").unwrap();
    assert!(!hillside.is_closed());
    assert_eq!(hillside.site.as_ref().unwrap().hectares.get(), 20);
    assert_eq!(
        production.land_kind(&id("fen"), "land_kind").unwrap_err(),
        error("land_kind", "there is no kind of land `fen`")
    );
    let land_use = production.land_use.as_ref().unwrap();
    assert!(land_use.grades.get("poor").is_some());
    let drain = land_use.conversions.get("drain-marsh").unwrap();
    assert_eq!(drain.water.as_ref().unwrap().share.get(), 5);
    assert_eq!(
        land_use.plan,
        Some(Plan::Responsive {
            share: Number::new(100)
        })
    );
    let grazing = production.common_rights.get("stubble-grazing").unwrap();
    assert!(grazing.reserve && grazing.paid);
    assert_eq!(grazing.holders, RightHolders::Households {});
    assert_eq!(grazing.due.as_ref().unwrap().price.per(), 2);
    let stone = production.common_rights.get("stone-getting").unwrap();
    assert!(matches!(stone.takes, Take::Good { .. }));
}

#[test]
fn land_use_has_a_kind_and_a_plan_that_moves_some_area() {
    let check = |land_use: Value| {
        section(&json!({"recipes": [], "land_use": land_use})).validate(
            &goods(),
            &calendar(),
            &switches(),
        )
    };
    assert_eq!(
        check(json!({"kinds": []})),
        Err(error("land_use.kinds", "there is no kind of land"))
    );
    assert_eq!(
        check(json!({"kinds": [{"id": "waste"}], "plan": {"kind": "fixed"}})),
        Ok(())
    );
    assert_eq!(
        check(json!({"kinds": [{"id": "waste"}], "plan": {"kind": "responsive", "share": 0}})),
        Err(error(
            "land_use.plan.share",
            "the share of area moved in a year is at least 1"
        ))
    );
    assert_eq!(
        check(json!({"kinds": [{"id": "waste"}], "plan": {"kind": "responsive", "share": 1001}})),
        Err(error(
            "land_use.plan.share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        ))
    );
}

#[test]
fn crops_herds_and_weather_events_name_declared_kinds_of_land() {
    assert_eq!(
        changed(&|json| json["crops"][0]["land_kind"] = json!("fen")),
        error("crops[wheat].land_kind", "there is no kind of land `fen`")
    );
    assert_eq!(
        changed(&|json| {
            json.as_object_mut().unwrap().remove("land_use");
        }),
        error(
            "crops[wheat].land_kind",
            "there is no kind of land `arable`"
        )
    );
    assert_eq!(
        kind_changed(1, &|kind| kind["courses"] =
            json!([{"kind": "fallow", "share": 1000}])),
        error(
            "crops[rice].land_kind",
            "no course of `paddy` grows the crop"
        )
    );
    assert_eq!(
        changed(&|json| json["crops"][0]["grades"][0]["grade"] = json!("rich")),
        error(
            "crops[wheat].grades[0].grade",
            "there is no grade of land `rich`"
        )
    );
    assert_eq!(
        changed(&|json| json["herds"][0]["land_kind"] = json!("woodland")),
        error(
            "herds[flock].land_kind",
            "`woodland` has no course of grazing, so no herd is kept on it"
        )
    );
    assert_eq!(
        changed(&|json| json["herds"][0]["land_kind"] = json!("fen")),
        error("herds[flock].land_kind", "there is no kind of land `fen`")
    );
    // A herd may be kept on cropped land with a course of grazing.
    let mut json = full();
    json["herds"][0]["land_kind"] = json!("arable");
    section(&json)
        .validate(&goods(), &calendar(), &switches())
        .unwrap();
    assert_eq!(
        changed(
            &|json| json["harvest_variation"]["events"][0]["land_kinds"] = json!(["arable", "fen"])
        ),
        error(
            "harvest_variation.events[frost].land_kinds[1]",
            "there is no kind of land `fen`"
        )
    );
}

#[test]
fn a_tree_crop_is_planted_by_a_conversion_that_waits_for_it_to_bear() {
    let unplanted = error(
        "crops[coppice].years_to_bearing",
        "a tree crop is planted by a conversion of land, and no conversion to `woodland` gives \
         at least 7 years before it bears",
    );
    assert_eq!(
        changed(&|json| {
            json["land_use"]["conversions"]
                .as_array_mut()
                .unwrap()
                .remove(1);
        }),
        unplanted
    );
    assert_eq!(conversion(1, "years", json!(6)), unplanted);
    let mut json = full();
    json["land_use"]["conversions"][1]["years"] = json!(9);
    section(&json)
        .validate(&goods(), &calendar(), &switches())
        .unwrap();
}

#[test]
fn courses_share_a_kinds_area_among_its_crops_fallow_and_grazing() {
    let arable = |change: &dyn Fn(&mut Value)| kind_changed(0, change);
    assert_eq!(
        arable(&|kind| kind["courses"][1]["share"] = json!(0)),
        error(
            "land_use.kinds[arable].courses[1].share",
            "a course's share is at least 1"
        )
    );
    assert_eq!(
        arable(&|kind| kind["courses"][1]["share"] = json!(301)),
        error(
            "land_use.kinds[arable].courses",
            "the shares of the courses come to 1001, not 1000"
        )
    );
    assert_eq!(
        arable(&|kind| kind["courses"][2] = json!({"kind": "crop", "crop": "barley", "share": 200})),
        error(
            "land_use.kinds[arable].courses[2].crop",
            "there is no crop `barley`"
        )
    );
    assert_eq!(
        arable(&|kind| kind["courses"][2] = json!({"kind": "crop", "crop": "rice", "share": 200})),
        error(
            "land_use.kinds[arable].courses[2].crop",
            "`rice` is grown on `paddy`, not on `arable`"
        )
    );
    assert_eq!(
        arable(&|kind| kind["courses"][0]["second_crop"]["share"] = json!(0)),
        error(
            "land_use.kinds[arable].courses[0].second_crop.share",
            "a second crop's share is at least 1"
        )
    );
    assert_eq!(
        arable(&|kind| kind["courses"][0]["second_crop"]["share"] = json!(1001)),
        error(
            "land_use.kinds[arable].courses[0].second_crop.share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    let paddy = |second: &str| {
        kind_changed(1, &|kind| {
            kind["courses"][0]["second_crop"] = json!({"crop": second, "share": 500});
        })
    };
    assert_eq!(
        paddy("rice"),
        error(
            "land_use.kinds[paddy].courses[0].second_crop.crop",
            "`rice` cannot be a second crop"
        )
    );
    assert_eq!(
        paddy("beans"),
        error(
            "land_use.kinds[paddy].courses[0].second_crop.crop",
            "`beans` is grown on `arable`, not on `paddy`"
        )
    );
    assert_eq!(
        paddy("barley"),
        error(
            "land_use.kinds[paddy].courses[0].second_crop.crop",
            "there is no crop `barley`"
        )
    );
    assert_eq!(
        kind_changed(3, &|kind| {
            kind["courses"][0]["second_crop"] = json!({"crop": "beans", "share": 500});
        }),
        error(
            "land_use.kinds[woodland].courses[0].second_crop",
            "`coppice` is a tree crop, which stands all year, so no second crop follows it"
        )
    );
}

#[test]
fn courses_rotate_where_there_are_several_and_no_tree_crop() {
    assert_eq!(
        kind_changed(1, &|kind| kind["rotate"] = json!(true)),
        error(
            "land_use.kinds[paddy].rotate",
            "courses rotate only where there are two or more"
        )
    );
    assert_eq!(
        kind_changed(3, &|kind| {
            kind["courses"] = json!([
                {"kind": "crop", "crop": "coppice", "share": 500},
                {"kind": "fallow", "share": 500},
            ]);
            kind["rotate"] = json!(true);
        }),
        error(
            "land_use.kinds[woodland].rotate",
            "`coppice` is a tree crop, which stands for years, so its courses do not rotate"
        )
    );
}

#[test]
fn a_site_of_extraction_is_one_where_a_recipe_is_worked() {
    assert_eq!(
        kind_changed(5, &|kind| kind["site"]["site_kind"] = json!("mine")),
        error(
            "land_use.kinds[hillside].site.site_kind",
            "no recipe is worked at a site of the kind `mine`"
        )
    );
    assert_eq!(
        kind_changed(5, &|kind| kind["site"]["hectares"] = json!(0)),
        error(
            "land_use.kinds[hillside].site.hectares",
            "the hectares of a site is at least 1"
        )
    );
}

#[test]
fn land_reverts_to_a_declared_kind_that_does_not_lead_back() {
    let reverts = |kind: usize, to: &str| {
        kind_changed(kind, &|kind| kind["depends_on"]["reverts_to"] = json!(to))
    };
    assert_eq!(
        reverts(1, "swamp"),
        error(
            "land_use.kinds[paddy].depends_on.reverts_to",
            "there is no kind of land `swamp`"
        )
    );
    // A kind further along the chain that is not declared is reported at the kind that names
    // it, not at one that leads to it.
    assert_eq!(
        kind_changed(2, &|kind| {
            kind["depends_on"] =
                json!({"kind": "work", "work_kind": "dyke", "reverts_to": "swamp"});
        }),
        error(
            "land_use.kinds[marsh].depends_on.reverts_to",
            "there is no kind of land `swamp`"
        )
    );
    let cycle = |at: &str, kinds: &str| {
        error(
            &format!("land_use.kinds[{at}].depends_on.reverts_to"),
            &format!(
                "{kinds} revert to one another in a cycle, so their land would never settle on \
                 a kind"
            ),
        )
    };
    assert_eq!(reverts(1, "paddy"), cycle("paddy", "`paddy`"));
    // Marsh, which paddy and pasture revert to, reverting in turn to pasture: the cycle is
    // reported at marsh, its first kind, and not at paddy, which only leads into it.
    assert_eq!(
        kind_changed(2, &|kind| {
            kind["depends_on"] =
                json!({"kind": "work", "work_kind": "dyke", "reverts_to": "pasture"});
        }),
        cycle("marsh", "`marsh`, `pasture`")
    );
    // Paddy reverting to pasture, which reverts to marsh, which reverts to paddy.
    assert_eq!(
        changed(&|json| {
            json["land_use"]["kinds"][1]["depends_on"]["reverts_to"] = json!("pasture");
            json["land_use"]["kinds"][2]["depends_on"] =
                json!({"kind": "work", "work_kind": "dyke", "reverts_to": "paddy"});
        }),
        cycle("paddy", "`paddy`, `pasture`, `marsh`")
    );
}

#[test]
fn a_long_chain_of_reversion_is_checked_in_one_pass() {
    const LINKS: usize = 20_000;
    let chain = |last: Option<usize>| {
        let mut json = full();
        let kinds = json["land_use"]["kinds"].as_array_mut().unwrap();
        kinds.extend((0..LINKS).map(|at| {
            let mut kind = json!({"id": format!("link-{at}")});
            let to = if at + 1 < LINKS { Some(at + 1) } else { last };
            if let Some(to) = to {
                kind["depends_on"] = json!({"kind": "work", "work_kind": "dyke",
                                            "reverts_to": format!("link-{to}")});
            }
            kind
        }));
        json
    };
    check(&chain(None)).unwrap();
    // The chain leads into a cycle of its last three kinds, which the first of them reports.
    let links = [LINKS - 3, LINKS - 2, LINKS - 1];
    let error = error_of(&chain(Some(links[0])));
    let [first, second, third] = links.map(|at| format!("link-{at}"));
    assert_eq!(
        error.field,
        format!("land_use.kinds[{first}].depends_on.reverts_to")
    );
    let names = format!("`{first}`, `{second}`, `{third}` revert to one another");
    assert!(error.message.starts_with(&names), "{}", error.message);
}

#[test]
fn only_cropped_land_has_a_condition_which_may_bar_its_crops() {
    let arable = |field: &str, value: Value| {
        kind_changed(0, &|kind| kind["condition"][field] = value.clone())
    };
    assert_eq!(
        kind_changed(4, &|kind| kind["condition"] =
            json!({"fall": 1, "fallow": 1, "floor": 0})),
        error(
            "land_use.kinds[pasture].condition",
            "the kind grows no crop, so cropping does not wear it"
        )
    );
    assert_eq!(
        arable("fall", json!(0)),
        error(
            "land_use.kinds[arable].condition.fall",
            "the fall for a crop is at least 1"
        )
    );
    assert_eq!(
        arable("fall", json!(1001)),
        error(
            "land_use.kinds[arable].condition.fall",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    for field in ["fallow", "flood"] {
        assert_eq!(
            arable(field, json!(1001)),
            error(
                &format!("land_use.kinds[arable].condition.{field}"),
                "1001 is too large for a recovery in thousandths, which is at most 1000"
            )
        );
    }
    assert_eq!(
        arable("floor", json!(1000)),
        error(
            "land_use.kinds[arable].condition.floor",
            "1000 is too large for a floor below 1000, which is at most 999"
        )
    );
    let least = |crops: Value| arable("crops", crops);
    assert_eq!(
        least(json!([{"crop": "barley", "least": 500}])),
        error(
            "land_use.kinds[arable].condition.crops[0].crop",
            "there is no crop `barley`"
        )
    );
    assert_eq!(
        least(json!([{"crop": "rice", "least": 500}])),
        error(
            "land_use.kinds[arable].condition.crops[0].crop",
            "`rice` is grown on `paddy`, not on `arable`"
        )
    );
    assert_eq!(
        least(json!([{"crop": "wheat", "least": 500}, {"crop": "wheat", "least": 600}])),
        error(
            "land_use.kinds[arable].condition.crops[1].crop",
            "`wheat` is given twice"
        )
    );
    assert_eq!(
        least(json!([{"crop": "wheat", "least": 333}])),
        error(
            "land_use.kinds[arable].condition.crops[0].least",
            "333 is not above the floor of 333, so the crop would never be barred"
        )
    );
    assert_eq!(
        least(json!([{"crop": "wheat", "least": 1001}])),
        error(
            "land_use.kinds[arable].condition.crops[0].least",
            "1001 is too large for a condition in thousandths, which is at most 1000"
        )
    );
}

#[test]
fn a_conversion_moves_land_to_another_kind() {
    assert_eq!(
        conversion(0, "when", json!({"switch": "drought", "values": ["on"]})),
        error(
            "land_use.conversions[enclose].when.switch",
            "there is no switch `drought`"
        )
    );
    assert_eq!(
        conversion(0, "from", json!("fen")),
        error(
            "land_use.conversions[enclose].from",
            "there is no kind of land `fen`"
        )
    );
    assert_eq!(
        conversion(0, "to", json!("fen")),
        error(
            "land_use.conversions[enclose].to",
            "there is no kind of land `fen`"
        )
    );
    assert_eq!(
        conversion(0, "to", json!("arable")),
        error(
            "land_use.conversions[enclose].to",
            "the conversion leaves `arable` as it is: land is converted to another kind"
        )
    );
    assert_eq!(
        conversion(
            0,
            "labour",
            json!([{"groups": ["man"], "minutes": 1}, {"groups": ["man"], "minutes": 2}])
        ),
        error(
            "land_use.conversions[enclose].labour[1].groups",
            "an earlier entry is for the same labour groups"
        )
    );
    assert_eq!(
        conversion(0, "materials", json!([{"good": "bath", "quantity": 1}])),
        error(
            "land_use.conversions[enclose].materials[0].good",
            "`bath` is a flow good, which is never stocked, so land neither yields it nor takes it"
        )
    );
    assert_eq!(
        conversion(0, "materials", json!([{"good": "wheat", "quantity": 0}])),
        error(
            "land_use.conversions[enclose].materials[0].quantity",
            "a material is at least 1, not 0"
        )
    );
    assert_eq!(
        conversion(0, "years", json!(0)),
        error(
            "land_use.conversions[enclose].years",
            "the years before the land bears is at least 1"
        )
    );
    assert_eq!(
        conversion(0, "holder_share", json!(1001)),
        error(
            "land_use.conversions[enclose].holder_share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        conversion(2, "water", json!({"source": "river", "share": 0})),
        error(
            "land_use.conversions[drain-marsh].water.share",
            "a share of a water source is at least 1"
        )
    );
}

#[test]
fn a_conversion_ends_common_rights_on_the_land_it_takes() {
    assert_eq!(
        conversion(0, "ends", json!(["stubble-grazing", "stubble-grazing"])),
        error(
            "land_use.conversions[enclose].ends[1]",
            "`stubble-grazing` is given twice"
        )
    );
    assert_eq!(
        conversion(0, "ends", json!(["turbary"])),
        error(
            "land_use.conversions[enclose].ends[0]",
            "there is no common right `turbary`"
        )
    );
    assert_eq!(
        conversion(2, "ends", json!(["stubble-grazing"])),
        error(
            "land_use.conversions[drain-marsh].ends[0]",
            "`stubble-grazing` is a right on `arable`, not on the land the conversion takes"
        )
    );
}

#[test]
fn a_common_right_is_exercised_on_land_open_to_use() {
    assert_eq!(
        right(0, "when", json!({"switch": "drought", "values": ["on"]})),
        error(
            "common_rights[stubble-grazing].when.switch",
            "there is no switch `drought`"
        )
    );
    assert_eq!(
        right(1, "land_kind", json!("fen")),
        error(
            "common_rights[stone-getting].land_kind",
            "there is no kind of land `fen`"
        )
    );
    assert_eq!(
        right(1, "land_kind", json!("marsh")),
        error(
            "common_rights[stone-getting].land_kind",
            "`marsh` is closed to all use, so no right is exercised on it"
        )
    );
    assert_eq!(
        right(0, "season", json!("spring")),
        error(
            "common_rights[stubble-grazing].season",
            "there is no mark `spring`"
        )
    );
    assert_eq!(
        right(
            0,
            "due",
            json!({"price": 0, "payee": {"actor_kind": "manor", "fund": "rents"}})
        ),
        error(
            "common_rights[stubble-grazing].due.price.money",
            "0 is not a price, which is at least 1 base unit"
        )
    );
}

#[test]
fn a_common_right_grazes_livestock_by_the_stint() {
    let stint = |livestock: &str, head: u32, hectares: u32| {
        right(
            0,
            "takes",
            json!({"kind": "grazing", "livestock": livestock, "head": head, "hectares": hectares}),
        )
    };
    assert_eq!(
        stint("deer", 1, 1),
        error(
            "common_rights[stubble-grazing].takes.livestock",
            "there is no good `deer`"
        )
    );
    assert_eq!(
        stint("ox", 1, 1),
        error(
            "common_rights[stubble-grazing].takes.livestock",
            "`ox` is not livestock"
        )
    );
    assert_eq!(
        stint("pig", 1, 1),
        error(
            "common_rights[stubble-grazing].takes.livestock",
            "no herd keeps `pig`, so there is no herd for the right to graze"
        )
    );
    assert_eq!(
        stint("sheep", 0, 1),
        error(
            "common_rights[stubble-grazing].takes.head",
            "the head of a stint is at least 1"
        )
    );
    assert_eq!(
        stint("sheep", 1, 0),
        error(
            "common_rights[stubble-grazing].takes.hectares",
            "the hectares of a stint is at least 1"
        )
    );
}

#[test]
fn a_common_right_grazes_land_with_courses() {
    let grazing = json!({"kind": "grazing", "livestock": "sheep", "head": 1, "hectares": 1});
    assert_eq!(
        right(1, "takes", grazing.clone()),
        error(
            "common_rights[stone-getting].takes",
            "`hillside` has no courses, so it is not grazed: grazing is on its courses of grazing \
             and fallow, and on the stubble of its crops"
        )
    );
    // Land whose only course is a crop is grazed on the stubble.
    let mut json = full();
    json["common_rights"][1]["land_kind"] = json!("paddy");
    json["common_rights"][1]["takes"] = grazing;
    section(&json)
        .validate(&goods(), &calendar(), &switches())
        .unwrap();
}

#[test]
fn a_common_right_takes_a_good_that_its_land_yields_as_a_site() {
    let take = |at: usize, good: &str, quantity: i64| {
        right(
            at,
            "takes",
            json!({"kind": "good", "good": good, "quantity": quantity}),
        )
    };
    assert_eq!(
        take(1, "slate", 1),
        error(
            "common_rights[stone-getting].takes.good",
            "there is no good `slate`"
        )
    );
    assert_eq!(
        take(1, "bath", 1),
        error(
            "common_rights[stone-getting].takes.good",
            "`bath` is a flow good, which is never stocked, so it is not taken from land"
        )
    );
    assert_eq!(
        take(1, "wheat", 1),
        error(
            "common_rights[stone-getting].takes.good",
            "no recipe worked at a site of the kind `quarry` yields `wheat`"
        )
    );
    assert_eq!(
        take(1, "stone", 0),
        error(
            "common_rights[stone-getting].takes.quantity",
            "the quantity a household takes is at least 1, not 0"
        )
    );
    assert_eq!(
        take(0, "stone", 1),
        error(
            "common_rights[stubble-grazing].takes.good",
            "`arable` is not a site of extraction, so a right takes only grazing from it"
        )
    );
}
