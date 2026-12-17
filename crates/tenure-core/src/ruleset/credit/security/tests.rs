use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with_more};

/// A rule of security `extra` with the offers `offers`.
fn extra(offers: Value) -> Result<(), String> {
    with_more(
        "credit.json",
        "/securities",
        json!({"id": "extra", "offers": offers}),
    )
}

/// A rule of security `extra` with the one offer `offer`.
fn one(offer: Value) -> Result<(), String> {
    extra(json!([offer]))
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("credit.json: securities[extra].{field}: {message}"))
}

#[test]
fn a_rule_reads_and_writes_every_offer() {
    let json = json!({
        "id": "every",
        "offers": [
            {"kind": "crop", "crop": "wheat", "share": 500},
            {"kind": "charge", "share": 500},
            {"kind": "possession", "tenant": true, "redeem": 3, "share": 600},
            {"kind": "pawn", "goods": ["wine"], "days": 30, "share": 500},
            {"kind": "labour", "bond": "slavery", "exempt": ["noble"], "share": 500},
            {"kind": "bonded", "bonds": ["slavery"], "share": 500},
            {"kind": "claim", "share": 800},
            {"kind": "stored", "share": 900},
            {"kind": "income", "levy": "tallage"},
            {"kind": "guarantee", "actor_kind": "village", "group": true},
            {"kind": "sureties", "count": 2},
        ],
    });
    let security: Security = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&security).unwrap(), json);
    let kinds: Vec<_> = security.offers.iter().map(Offer::kind).collect();
    assert_eq!(
        kinds,
        [
            "crop",
            "charge",
            "possession",
            "pawn",
            "labour",
            "bonded",
            "claim",
            "stored",
            "income",
            "guarantee",
            "sureties"
        ]
    );
    let shares = security
        .offers
        .iter()
        .filter(|offer| offer.share().is_some())
        .count();
    assert_eq!(shares, 8);
    let id = |text: &str| Id::new(text).unwrap();
    assert!(security.hands_over_holdings());
    assert!(security.pledges_into(&id("slavery")));
    assert!(security.pledges_under(&id("slavery")));
    assert!(!security.pledges_into(&id("serfdom")));
    assert_eq!(security.offer_of(&["claim", "income"]).unwrap().0, 6);
    assert!(security.offer_of(&["none"]).is_none());
}

#[test]
fn a_rule_offers_something_and_no_offer_is_covered() {
    assert_eq!(extra(json!([])), failure("offers", "it offers no security"));
    let covered = |earlier: Value, later: Value| extra(json!([earlier, later]));
    let never = || {
        failure(
            "offers[1]",
            "`offers[0]` applies wherever this offer does, so this one never applies",
        )
    };
    assert_eq!(
        covered(
            json!({"kind": "charge"}),
            json!({"kind": "charge", "share": 100})
        ),
        never()
    );
    assert_eq!(
        covered(
            json!({"kind": "crop", "crop": "wheat"}),
            json!({"kind": "crop", "crop": "wheat", "share": 1})
        ),
        never()
    );
    assert_eq!(
        covered(
            json!({"kind": "crop", "crop": "wheat"}),
            json!({"kind": "crop", "crop": "oats"})
        ),
        Ok(())
    );
    // A pawn of any good is taken before a pawn of wine.
    assert_eq!(
        covered(
            json!({"kind": "pawn", "days": 30}),
            json!({"kind": "pawn", "goods": ["wine"], "days": 60})
        ),
        never()
    );
    assert_eq!(
        covered(
            json!({"kind": "pawn", "goods": ["wine"], "days": 30}),
            json!({"kind": "pawn", "days": 60})
        ),
        Ok(())
    );
    assert_eq!(
        covered(
            json!({"kind": "labour", "bond": "slavery"}),
            json!({"kind": "labour", "bond": "slavery", "share": 1})
        ),
        never()
    );
    // An earlier offer that exempts nobles leaves them to a later one that exempts no one.
    assert_eq!(
        covered(
            json!({"kind": "labour", "bond": "slavery", "exempt": ["noble"]}),
            json!({"kind": "labour", "bond": "slavery"})
        ),
        Ok(())
    );
    assert_eq!(
        covered(
            json!({"kind": "labour", "bond": "slavery", "exempt": ["noble"]}),
            json!({"kind": "labour", "bond": "slavery", "exempt": ["cleric", "noble"]})
        ),
        never()
    );
    assert_eq!(
        covered(
            json!({"kind": "bonded", "bonds": ["slavery"]}),
            json!({"kind": "bonded", "bonds": ["slavery"], "share": 1})
        ),
        never()
    );
    assert_eq!(
        covered(
            json!({"kind": "income", "levy": "tallage"}),
            json!({"kind": "income", "levy": "tithe"})
        ),
        Ok(())
    );
    assert_eq!(
        covered(
            json!({"kind": "guarantee", "actor_kind": "village"}),
            json!({"kind": "guarantee", "actor_kind": "village", "group": true})
        ),
        Ok(())
    );
    assert_eq!(
        covered(
            json!({"kind": "guarantee", "actor_kind": "village"}),
            json!({"kind": "guarantee", "actor_kind": "village"})
        ),
        never()
    );
    assert_eq!(
        covered(json!({"kind": "claim"}), json!({"kind": "stored"})),
        Ok(())
    );
}

#[test]
fn a_crop_and_a_share_are_checked() {
    assert_eq!(
        one(json!({"kind": "crop", "crop": "nowhere"})),
        failure("offers[0].crop", "there is no crop `nowhere`")
    );
    assert_eq!(
        one(json!({"kind": "claim", "share": 0})),
        failure("offers[0].share", "a share is at least 1")
    );
    assert_eq!(
        one(json!({"kind": "stored", "share": 1001})),
        failure(
            "offers[0].share",
            "1001 is too large for a share, which is at most 1000"
        )
    );
}

#[test]
fn a_holding_is_offered_only_where_holdings_may_be_pledged() {
    assert_eq!(
        one(json!({"kind": "possession", "redeem": 0})),
        failure("offers[0].redeem", "a number of years is at least 1")
    );
    let mut files = fixture();
    for tenure in files.get_mut("holdings.json").unwrap()["tenures"]
        .as_array_mut()
        .unwrap()
    {
        let tenure = tenure.as_object_mut().unwrap();
        if let Some(rights) = tenure.get_mut("rights") {
            rights.as_object_mut().unwrap().remove("pledge");
        }
        tenure.remove("upkeep");
    }
    assert_eq!(
        load(&files),
        Err(
            "credit.json: securities[peasant-pledge].offers[1].kind: no tenure's holdings may be \
             pledged, so no holding is offered"
                .to_owned()
        )
    );
}

#[test]
fn a_pawn_is_of_goods_kept_in_a_store_for_some_days() {
    let pawn = |goods: Value, days: u32| one(json!({"kind": "pawn", "goods": goods, "days": days}));
    assert_eq!(
        pawn(json!(["wine", "wine"]), 30),
        failure("offers[0].goods[1]", "`wine` is given twice")
    );
    assert_eq!(
        pawn(json!(["nowhere"]), 30),
        failure("offers[0].goods[0]", "there is no good `nowhere`")
    );
    assert_eq!(
        pawn(json!(["well-water"]), 30),
        failure(
            "offers[0].goods[0]",
            "`well-water` is a flow good, which is not kept in a store"
        )
    );
    assert_eq!(
        pawn(json!(["wine"]), 0),
        failure("offers[0].days", "a number of days is at least 1")
    );
}

#[test]
fn a_person_is_pledged_under_a_bond_that_allows_it() {
    // A bond entered by pledge, with no price and no power to pledge.
    let mut files = fixture();
    files.get_mut("society.json").unwrap()["bonds"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id": "pledged",
            "status": "slave",
            "entry": [{"kind": "pledge", "who": ["child"]}],
            "powers": ["bequeath"],
        }));
    let offered = |offer: Value| {
        let mut files = files.clone();
        files.get_mut("credit.json").unwrap()["securities"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": "extra", "offers": [offer]}));
        load(&files)
    };
    // A person's value is the price under the bond, whatever share of it is lent.
    assert_eq!(
        offered(json!({"kind": "labour", "bond": "pledged"})),
        failure(
            "offers[0].bond",
            "`pledged` has no price, so a person under it has no value to lend on"
        )
    );
    assert_eq!(
        one(json!({"kind": "labour", "bond": "slavery", "exempt": ["noble", "noble"]})),
        failure("offers[0].exempt[1]", "`noble` is given twice")
    );
    assert_eq!(
        one(json!({"kind": "labour", "bond": "slavery", "exempt": ["nowhere"]})),
        failure("offers[0].exempt[0]", "there is no status `nowhere`")
    );
    assert_eq!(
        offered(json!({"kind": "bonded", "bonds": ["pledged"]})),
        failure(
            "offers[0].bonds[0]",
            "the master may not pledge a person under `pledged`"
        )
    );
    assert_eq!(
        one(json!({"kind": "labour", "bond": "nowhere"})),
        failure("offers[0].bond", "there is no bond `nowhere`")
    );
    assert_eq!(
        one(json!({"kind": "bonded", "bonds": []})),
        failure("offers[0].bonds", "it names no bond")
    );
    assert_eq!(
        one(json!({"kind": "bonded", "bonds": ["slavery", "slavery"]})),
        failure("offers[0].bonds[1]", "`slavery` is given twice")
    );
    assert_eq!(
        one(json!({"kind": "bonded", "bonds": ["nowhere"]})),
        failure("offers[0].bonds[0]", "there is no bond `nowhere`")
    );
    // Slavery is no longer entered by pledge, so the peasant's child is not pledged into it.
    let mut files = fixture();
    files.get_mut("society.json").unwrap()["bonds"][0]["entry"]
        .as_array_mut()
        .unwrap()
        .remove(1);
    assert_eq!(
        load(&files),
        Err(
            "credit.json: securities[peasant-pledge].offers[3].bond: no one enters `slavery` by \
             pledge"
                .to_owned()
        )
    );
}

#[test]
fn an_income_a_guarantee_and_sureties_are_checked() {
    assert_eq!(
        one(json!({"kind": "income", "levy": "nowhere"})),
        failure("offers[0].levy", "there is no levy `nowhere`")
    );
    assert_eq!(
        one(json!({"kind": "guarantee", "actor_kind": "crown"})),
        failure(
            "offers[0].actor_kind",
            "the kind of actor `crown` has no members, so it is not a body"
        )
    );
    assert_eq!(
        one(json!({"kind": "guarantee", "actor_kind": "brewers-guild"})),
        failure(
            "offers[0].actor_kind",
            "`brewers-guild` has no key, by which its members would pay for the debtor"
        )
    );
    assert_eq!(
        one(json!({"kind": "guarantee", "actor_kind": "ward", "group": true})),
        failure(
            "offers[0].group",
            "`ward` has no smaller groups to guarantee its members"
        )
    );
    assert_eq!(
        one(json!({"kind": "guarantee", "actor_kind": "ward"})),
        Ok(())
    );
    assert_eq!(
        one(json!({"kind": "sureties", "count": 0})),
        failure("offers[0].count", "a number of sureties is at least 1")
    );
}
