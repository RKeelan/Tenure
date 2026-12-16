use serde_json::{Value, json};

use super::super::tests::{check, error, error_of, full, section};
use super::*;
use crate::fixed::Money;

/// The error from checking `full()` with its scale changed by `change`.
fn scale_error(change: &dyn Fn(&mut Value)) -> FieldError {
    let mut json = full();
    change(&mut json["scale"]);
    error_of(&json)
}

/// The error from checking `full()` with the artisan class's staple changed by `change`.
fn staple_error(change: &dyn Fn(&mut Value)) -> FieldError {
    let mut json = full();
    change(&mut json["classes"][1]["staple"]);
    error_of(&json)
}

#[test]
fn the_scale_staple_and_balance_are_read() {
    let society = section(&full());
    check(&society).unwrap();
    assert_eq!(society.scale.len(), 3);
    assert_eq!(society.scale[0].sex, Some(Sex::Female));
    assert_eq!(society.scale[1].share.get(), 500);
    let artisan = society.classes.get("artisan").unwrap();
    let staple = artisan.staple.as_ref().unwrap();
    assert_eq!(
        (
            staple.good.as_str(),
            staple.recipe.as_str(),
            staple.fallback.as_str()
        ),
        ("wheat", "bake", "rye")
    );
    assert_eq!(artisan.balance.as_ref().unwrap().get(), Money(500));
}

#[test]
fn the_scale_ends_with_one_band_for_every_person() {
    assert_eq!(
        scale_error(&|scale| *scale = json!([])),
        error("scale", "the scale has no band")
    );
    assert_eq!(
        scale_error(&|scale| scale[2]["sex"] = json!("male")),
        error(
            "scale[2]",
            "the last band has no condition, so that every person is scaled"
        )
    );
    assert_eq!(
        scale_error(&|scale| scale[1] = json!({"share": 900})),
        error(
            "scale[1]",
            "a band without a condition takes every person, so it can only be the last"
        )
    );
    assert_eq!(
        scale_error(&|scale| {
            scale[1] = json!({"sex": "female", "age": {"at_least": {"value": 15, "note": "again"}}, "share": 700});
        }),
        error(
            "scale[1]",
            "`scale[0]` applies wherever this band does, so this one never applies"
        )
    );
    // A band is covered by an earlier one with fewer conditions or wider bounds on age.
    assert_eq!(
        scale_error(
            &|scale| scale[1] = json!({"sex": "female", "age": {"at_least": 20}, "share": 700})
        ),
        error(
            "scale[1]",
            "`scale[0]` applies wherever this band does, so this one never applies"
        )
    );
    assert_eq!(
        scale_error(&|scale| {
            scale[0] = json!({"age": {"below": 15}, "share": 500});
            scale[1] = json!({"sex": "male", "age": {"at_least": 2, "below": 12}, "share": 400});
        }),
        error(
            "scale[1]",
            "`scale[0]` applies wherever this band does, so this one never applies"
        )
    );
    let mut json = full();
    json["scale"][1] = json!({"sex": "female", "age": {"at_least": 12}, "share": 700});
    check(&section(&json)).unwrap();
    assert_eq!(
        scale_error(&|scale| scale[1]["age"] = json!({})),
        error("scale[1].age", "it gives no bound")
    );
    assert_eq!(
        scale_error(&|scale| scale[0]["share"] = json!(0)),
        error("scale[0].share", "a share is at least 1")
    );
}

#[test]
fn a_staple_is_worked_at_home_from_one_member_of_its_need_and_bought_as_another() {
    assert_eq!(
        staple_error(&|staple| staple["need"] = json!("relish")),
        error("classes[artisan].staple.need", "there is no need `relish`")
    );
    assert_eq!(
        staple_error(&|staple| staple["good"] = json!("silver")),
        error(
            "classes[artisan].staple.good",
            "`silver` is not a member of the need `bread-grain`"
        )
    );
    assert_eq!(
        staple_error(&|staple| staple["fallback"] = json!("cape")),
        error(
            "classes[artisan].staple.fallback",
            "`cape` is not a member of the need `bread-grain`"
        )
    );
    assert_eq!(
        staple_error(&|staple| staple["fallback"] = json!("wheat")),
        error(
            "classes[artisan].staple.fallback",
            "the fallback is bought in place of the good, so it is another member"
        )
    );
    assert_eq!(
        staple_error(&|staple| staple["recipe"] = json!("brew")),
        error(
            "classes[artisan].staple.recipe",
            "there is no recipe `brew`"
        )
    );
    assert_eq!(
        staple_error(&|staple| staple["recipe"] = json!("bake-for-sale")),
        error(
            "classes[artisan].staple.recipe",
            "`bake-for-sale` is not worked in a household"
        )
    );
    assert_eq!(
        staple_error(&|staple| {
            staple["good"] = json!("rye");
            staple["fallback"] = json!("wheat");
        }),
        error(
            "classes[artisan].staple.recipe",
            "`bake` does not take `rye`"
        )
    );
}

#[test]
fn a_balance_is_at_least_one() {
    let mut json = full();
    json["classes"][1]["balance"] = json!(0);
    assert_eq!(
        error_of(&json),
        error("classes[artisan].balance", "a balance is at least 1")
    );
}
