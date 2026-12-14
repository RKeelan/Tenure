use serde_json::{Value, json};

use super::super::tests::{check, error, error_of, full, section};
use super::*;

/// The error from checking `full()` with its first kind of store changed by `change`.
fn store_error(change: &dyn Fn(&mut Value)) -> FieldError {
    let mut json = full();
    change(&mut json["stores"][0]);
    error_of(&json)
}

#[test]
fn kinds_of_store_are_read_and_found_by_identifier() {
    let json = full();
    check(&json).unwrap();
    let markets = section(&json);
    let id = |id: &str| Id::try_from(id).unwrap();
    let granary = markets.store_kind(&id("granary"), "store_kind").unwrap();
    assert_eq!(
        granary.attached,
        [Attachment::Building {}, Attachment::Depot {}]
    );
    assert_eq!(granary.losses[1].share.get(), 0);
    assert_eq!(granary.capacity.get(), 200_000);
    let custody = granary.custody.as_ref().unwrap();
    assert!(custody.liable && granary.fireproof);
    assert!(matches!(custody.rent, Some(Rent::Money { .. })));
    let bin = markets.store_kind(&id("bin"), "store_kind").unwrap();
    assert!(bin.custody.is_none() && !bin.fireproof && bin.losses.is_empty());
    assert_eq!(
        markets.store_kind(&id("cellar"), "store_kind").unwrap_err(),
        error("store_kind", "there is no kind of store `cellar`")
    );
}

#[test]
fn a_kind_of_store_lies_somewhere_and_names_each_kind_of_place_once() {
    assert_eq!(
        store_error(&|store| store["attached"] = json!([])),
        error(
            "stores[granary].attached",
            "the kind lies nowhere: it is attached to no kind of place"
        )
    );
    assert_eq!(
        store_error(&|store| {
            store["attached"] = json!([{"kind": "rural-unit"}, {"kind": "rural-unit"}]);
        }),
        error("stores[granary].attached[1]", "`rural-unit` is given twice")
    );
    assert_eq!(
        store_error(&|store| {
            store["attached"] = json!([{"kind": "dwelling", "classes": ["noble", "noble"]}]);
        }),
        error(
            "stores[granary].attached[0].classes[1]",
            "`noble` is given twice"
        )
    );
    let mut json = full();
    json["stores"][0]["attached"] = json!([{"kind": "dwelling"}]);
    json["stores"][1]["attached"] = json!([{"kind": "building"}]);
    check(&json).unwrap();
}

#[test]
fn a_household_has_one_store_in_its_dwelling() {
    let message = |whose: &str| {
        format!(
            "the dwellings of {whose} already have the kind of store `granary`, and a household \
             has one store in its dwelling"
        )
    };
    let refused = |granary: Value, bin: Value| {
        let mut json = full();
        json["stores"][0]["attached"] = json!([granary]);
        json["stores"][1]["attached"] = json!([bin]);
        check(&json).map_err(|error| error.message)
    };
    let dwelling = |classes: &[&str]| json!({"kind": "dwelling", "classes": classes});
    assert_eq!(
        refused(dwelling(&[]), dwelling(&[])),
        Err(message("every class"))
    );
    assert_eq!(
        refused(dwelling(&["noble"]), dwelling(&[])),
        Err(message("the class `noble`"))
    );
    assert_eq!(
        refused(dwelling(&[]), dwelling(&["peasant"])),
        Err(message("the class `peasant`"))
    );
    assert_eq!(
        refused(dwelling(&["noble", "peasant"]), dwelling(&["peasant"])),
        Err(message("the class `peasant`"))
    );
    assert_eq!(
        refused(dwelling(&["noble"]), dwelling(&["peasant"])),
        Ok(())
    );
    let mut json = full();
    json["stores"][0]["attached"] = json!([dwelling(&[])]);
    assert_eq!(error_of(&json).field, "stores[bin].attached");
}

#[test]
fn a_loss_names_a_group_once_with_a_share_over_days() {
    assert_eq!(
        store_error(&|store| store["losses"][0]["group"] = json!("cloth")),
        error(
            "stores[granary].losses[0].group",
            "there is no group of goods `cloth`"
        )
    );
    assert_eq!(
        store_error(&|store| store["losses"][1]["group"] = json!("grain")),
        error(
            "stores[granary].losses[1].group",
            "`grain` has an earlier loss"
        )
    );
    assert_eq!(
        store_error(&|store| store["losses"][0]["share"] = json!(1001)),
        error(
            "stores[granary].losses[0].share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        store_error(&|store| store["losses"][0]["days"] = json!(0)),
        error(
            "stores[granary].losses[0].days",
            "a number of days is at least 1"
        )
    );
}

#[test]
fn a_store_holds_something() {
    assert_eq!(
        store_error(&|store| store["capacity"] = json!(0)),
        error(
            "stores[granary].capacity",
            "a capacity in kilograms is at least 1"
        )
    );
}

#[test]
fn a_rent_is_money_for_a_mass_and_a_time_or_a_share_over_time() {
    let rent_error = |rent: Value| store_error(&|store| store["custody"]["rent"] = rent.clone());
    let money = |money: u32, per: u32, days: u32| json!({"kind": "money", "money": money, "per": per, "days": days});
    assert_eq!(
        rent_error(money(0, 100, 30)),
        error(
            "stores[granary].custody.rent.money",
            "a rent in money is at least 1 base unit"
        )
    );
    assert_eq!(
        rent_error(money(1, 0, 30)),
        error(
            "stores[granary].custody.rent.per",
            "a number of kilograms is at least 1"
        )
    );
    assert_eq!(
        rent_error(money(1, 100, 0)),
        error(
            "stores[granary].custody.rent.days",
            "a number of days is at least 1"
        )
    );
    let share = |share: u32, days: u32| json!({"kind": "share", "share": share, "days": days});
    assert_eq!(
        rent_error(share(0, 365)),
        error(
            "stores[granary].custody.rent.share",
            "a share of the goods is at least 1"
        )
    );
    assert_eq!(
        rent_error(share(1001, 365)),
        error(
            "stores[granary].custody.rent.share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        rent_error(share(10, 0)),
        error(
            "stores[granary].custody.rent.days",
            "a number of days is at least 1"
        )
    );
    let mut json = full();
    json["stores"][0]["custody"] = json!({});
    check(&json).unwrap();
    assert_eq!(
        section(&json).stores.iter().next().unwrap().custody,
        Some(Custody {
            rent: None,
            liable: false
        })
    );
}
