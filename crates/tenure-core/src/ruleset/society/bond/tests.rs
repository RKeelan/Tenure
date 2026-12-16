use serde_json::{Value, json};

use super::super::tests::{check, error, error_of, full, section};
use super::*;

/// `full()` with its bond changed by `change`.
fn bond_changed(change: &dyn Fn(&mut Value)) -> Value {
    let mut json = full();
    change(&mut json["bonds"][0]);
    json
}

/// The error from checking `full()` with its bond changed by `change`.
fn bond_error(change: &dyn Fn(&mut Value)) -> FieldError {
    error_of(&bond_changed(change))
}

/// `json` without the transitions `ids`.
fn without_transitions(mut json: Value, ids: &[&str]) -> Value {
    json["transitions"]
        .as_array_mut()
        .unwrap()
        .retain(|transition| !ids.contains(&transition["id"].as_str().unwrap()));
    json
}

/// `full()` with its bond replaced by the least bond of debt service, and without the
/// transitions out of the ways it does not end.
fn debt_service() -> Value {
    without_transitions(
        bond_changed(&|bond| {
            *bond = json!({"id": "slavery", "status": "slave", "entry": [{"kind": "default", "who": ["child"]}]});
        }),
        &["redeemed", "released", "returned", "manumission"],
    )
}

#[test]
fn bonds_are_read_and_found_by_identifier() {
    let society = section(&full());
    check(&society).unwrap();
    let id = |id: &str| Id::try_from(id).unwrap();
    let slavery = society.bond(&id("slavery"), "bond").unwrap();
    assert_eq!(slavery.status.as_str(), "slave");
    assert_eq!(slavery.entry.len(), 6);
    assert!(matches!(&slavery.entry[3], Entry::LoanDefault { who } if who.len() == 3));
    let price = slavery.price.as_ref().unwrap();
    assert_eq!(price.sums[0].sex, Some(Sex::Male));
    assert_eq!(price.sums[1].amount.as_ref().unwrap().get(), 30);
    assert_eq!(slavery.powers[3], Power::HireOut);
    assert_eq!(
        slavery
            .outside_sale
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .unwrap()
            .get(),
        50
    );
    let term = slavery.term.as_ref().unwrap();
    assert_eq!(term.repaid, Some(Repayment::PriceAndKeep));
    assert!(slavery.joint && slavery.fund);
    assert_eq!(
        slavery
            .apart
            .as_ref()
            .unwrap()
            .labour
            .as_ref()
            .unwrap()
            .as_str(),
        "slave-days"
    );
    assert_eq!(
        society.bond(&id("serfdom"), "bond").unwrap_err(),
        error("bond", "there is no bond `serfdom`")
    );
    // The least bond is a status and a way in.
    let json = debt_service();
    let society = section(&json);
    check(&society).unwrap();
    assert_eq!(serde_json::to_value(&society).unwrap(), json);
}

#[test]
fn a_bond_is_attached_to_a_bondable_status() {
    let attached_to = |status: &str| {
        let mut json = full();
        json["statuses"][1]["bondable"] = json!(false);
        json["bonds"][0]["status"] = json!(status);
        error_of(&json)
    };
    assert_eq!(
        attached_to("thrall"),
        error("bonds[slavery].status", "there is no status `thrall`")
    );
    assert_eq!(
        attached_to("slave"),
        error(
            "bonds[slavery].status",
            "the status `slave` is not bondable"
        )
    );
    let mut json = full();
    json["bonds"] = json!([]);
    assert_eq!(
        error_of(&json),
        error(
            "statuses[slave].bondable",
            "no bond is attached to the status, so none of its holders can be held under one"
        )
    );
}

#[test]
fn a_person_holds_a_bonds_status_only_under_the_bond() {
    let mut json = full();
    json["dimensions"][0]["default"] = json!("slave");
    assert_eq!(
        error_of(&json),
        error(
            "bonds[slavery].status",
            "`slave` is the default of the dimension `freedom`, which a person holds with no master"
        )
    );
    let mut json = full();
    json["statuses"][1]["bondable"] = json!(false);
    json["statuses"][7]["bondable"] = json!(true);
    json["bonds"][0]["status"] = json!("page");
    assert_eq!(
        error_of(&json),
        error(
            "bonds[slavery].status",
            "`page` is drawn at birth in the dimension `service`, so a child would hold it with no \
             master"
        )
    );
}

#[test]
fn a_child_is_born_under_a_bond_whose_status_passes_from_the_mother() {
    let birth = |bond: &mut Value| {
        bond["entry"]
            .as_array_mut()
            .unwrap()
            .push(json!({"kind": "birth"}));
    };
    assert_eq!(
        bond_error(&birth),
        error(
            "bonds[slavery].entry[6]",
            "a child is born under the bond only if it takes the status `slave`, which ends with \
             its holder"
        )
    );
    let mut json = full();
    json["statuses"][1]
        .as_object_mut()
        .unwrap()
        .remove("passes_to_children");
    assert_eq!(
        error_of(&json),
        error(
            "bonds[slavery].status",
            "`slave` passes to children, and the bond is not entered by birth, so a child would \
             hold it with no master"
        )
    );
    birth(&mut json["bonds"][0]);
    check(&section(&json)).unwrap();
    json["dimensions"][0]["birth"] = json!({"kind": "father"});
    assert_eq!(
        error_of(&json),
        error(
            "bonds[slavery].entry[6]",
            "a child born under the bond serves its mother's master, so the dimension `freedom` \
             takes a child's status from the mother"
        )
    );
}

#[test]
fn each_way_into_a_bond_is_given_once() {
    assert_eq!(
        error_of(&bond_changed(&|bond| bond["entry"] = json!([]))),
        error("bonds[slavery].entry", "no one can enter the bond")
    );
    assert_eq!(
        bond_error(&|bond| bond["entry"][5] = json!({"kind": "sale", "who": ["spouse"]})),
        error("bonds[slavery].entry[5]", "entry by `sale` is given twice")
    );
    assert_eq!(
        bond_error(&|bond| bond["entry"][1]["who"] = json!([])),
        error("bonds[slavery].entry[1].who", "it names no member")
    );
    assert_eq!(
        bond_error(&|bond| bond["entry"][3]["who"] = json!(["child", "spouse", "child"])),
        error(
            "bonds[slavery].entry[3].who[2]",
            "the member is given twice"
        )
    );
    assert_eq!(
        bond_error(&|bond| bond["entry"][0]["gateways"] = json!(["port", "port"])),
        error(
            "bonds[slavery].entry[0].gateways[1]",
            "`port` is given twice"
        )
    );
}

#[test]
fn a_bond_has_a_price_where_a_person_is_sold_or_valued() {
    let mut json = full();
    json["bonds"][0].as_object_mut().unwrap().remove("price");
    assert_eq!(
        error_of(&json),
        error(
            "bonds[slavery].price",
            "the bond has no price, and a person enters it by purchase or sale"
        )
    );
    let mut json = debt_service();
    json["bonds"][0]["powers"] = json!(["bequeath", "pledge"]);
    assert_eq!(
        error_of(&json),
        error(
            "bonds[slavery].price",
            "the bond has no price, and the master may sell or pledge a person under it"
        )
    );
    let mut json = debt_service();
    json["bonds"][0]["outside_sale"] = json!({"gateways": ["port"]});
    assert_eq!(
        error_of(&json),
        error(
            "bonds[slavery].price",
            "the bond has no price, and the outside world buys persons under it"
        )
    );
    // The debt is repaid for a person pledged or taken for one.
    let mut json = debt_service();
    json["bonds"][0]["term"] = json!({"repaid": "price"});
    json["transitions"].as_array_mut().unwrap().push(
        json!({"id": "redeemed", "from": "slave", "to": "free", "prompt": {"kind": "redemption"}}),
    );
    check(&section(&json)).unwrap();
    json["bonds"][0]["entry"]
        .as_array_mut()
        .unwrap()
        .push(json!({"kind": "sentence"}));
    assert_eq!(
        error_of(&json),
        error(
            "bonds[slavery].price",
            "the bond has no price, and it ends when the price is repaid, and a person enters it \
             other than for a debt"
        )
    );
}

#[test]
fn a_price_is_stated_on_terms_and_paid() {
    assert_eq!(
        bond_error(&|bond| {
            bond["price"]["terms"]["denomination"] = json!({"kind": "labour", "group": "men"});
        }),
        error(
            "bonds[slavery].price.terms.denomination",
            "a price is paid, and days of labour are served, not paid"
        )
    );
    let mut json = full();
    json["bonds"][0]["price"]["terms"]["denomination"]["good"] = json!("bath");
    assert!(
        error_of(&json)
            .field
            .starts_with("bonds[slavery].price.terms.denomination")
    );
    // Silver, the money good, converts from money at par.
    let mut json = full();
    json["bonds"][0]["price"]["terms"] = json!({
        "denomination": {"kind": "money"},
        "components": {"switch": "dearth", "values": {"famine": [
            {"share": 500, "denomination": {"kind": "money"}},
            {"share": 500, "denomination": {"kind": "good", "good": "silver"}},
        ]}, "default": [{"share": 1000, "denomination": {"kind": "money"}}]},
        "due": {"kind": "mark", "mark": "michaelmas"},
    });
    check(&section(&json)).unwrap();
}

#[test]
fn a_sum_is_an_amount_or_a_number_of_day_wages() {
    let field = "bonds[slavery].price.sums[1]";
    let in_money = |bond: &mut Value| {
        bond["price"]["terms"] = json!({"denomination": {"kind": "money"}});
    };
    let mut json = full();
    in_money(&mut json["bonds"][0]);
    json["bonds"][0]["price"]["sums"][1] = json!({"day_wages": 300_000});
    check(&section(&json)).unwrap();
    assert_eq!(
        bond_error(&|bond| bond["price"]["sums"][1] = json!({"day_wages": 300_000})),
        error(
            &format!("{field}.day_wages"),
            "a day wage is a sum of money, so a price in day wages is in money, not the good \
             `cape`"
        )
    );
    let cases = [
        (
            json!({"amount": 1, "day_wages": 1000}),
            field.to_owned(),
            "a sum gives an amount or a number of day wages, exactly one",
        ),
        (
            json!({}),
            field.to_owned(),
            "a sum gives an amount or a number of day wages, exactly one",
        ),
        (
            json!({"day_wages": 0}),
            format!("{field}.day_wages"),
            "a number of day wages is at least 1",
        ),
        (
            json!({"day_wages": 10_000_001}),
            format!("{field}.day_wages"),
            "10000001 is too large for a number of day wages in thousandths, which is at most \
             10000000",
        ),
    ];
    for (sum, field, message) in cases {
        assert_eq!(
            bond_error(&|bond| {
                in_money(bond);
                bond["price"]["sums"][1] = sum.clone();
            }),
            error(&field, message),
            "{message}"
        );
    }
}

#[test]
fn every_person_has_one_price() {
    let field = "bonds[slavery].price.sums";
    assert_eq!(
        bond_error(&|bond| bond["price"]["sums"] = json!([])),
        error(field, "the price gives no sum")
    );
    assert_eq!(
        bond_error(&|bond| bond["price"]["sums"][1]["sex"] = json!("female")),
        error(
            &format!("{field}[1]"),
            "the last sum has no condition, so that every person has a price"
        )
    );
    assert_eq!(
        bond_error(&|bond| {
            bond["price"]["sums"]
                .as_array_mut()
                .unwrap()
                .insert(0, json!({"amount": 20}));
        }),
        error(
            &format!("{field}[0]"),
            "a sum without a condition is met by every person, so it can only be the last"
        )
    );
    assert_eq!(
        bond_error(&|bond| {
            let first = bond["price"]["sums"][0].clone();
            bond["price"]["sums"]
                .as_array_mut()
                .unwrap()
                .insert(1, first);
        }),
        error(
            &format!("{field}[1]"),
            "`sums[0]` applies wherever this sum does, so this one never applies"
        )
    );
    // Conditions are compared by value, whatever notes they carry.
    assert_eq!(
        bond_error(&|bond| {
            let mut first = bond["price"]["sums"][0].clone();
            first["age"]["at_least"] = json!({"value": 15, "note": "of age"});
            bond["price"]["sums"]
                .as_array_mut()
                .unwrap()
                .insert(1, first);
        }),
        error(
            &format!("{field}[1]"),
            "`sums[0]` applies wherever this sum does, so this one never applies"
        )
    );
    // A sum is covered by an earlier one with fewer conditions or wider bounds on age.
    let first = |sum: Value| {
        bond_changed(&|bond| {
            bond["price"]["sums"]
                .as_array_mut()
                .unwrap()
                .insert(0, sum.clone());
        })
    };
    for earlier in [
        json!({"sex": "male", "amount": 50}),
        json!({"age": {"below": 40}, "amount": 50}),
        json!({"age": {"at_least": 15}, "amount": 50}),
        json!({"sex": "male", "age": {"at_least": 10, "below": 50}, "amount": 50}),
    ] {
        assert_eq!(
            error_of(&first(earlier.clone())),
            error(
                &format!("{field}[1]"),
                "`sums[0]` applies wherever this sum does, so this one never applies"
            ),
            "{earlier}"
        );
    }
    for earlier in [
        json!({"sex": "female", "amount": 50}),
        json!({"age": {"below": 39}, "amount": 50}),
        json!({"age": {"at_least": 16}, "amount": 50}),
    ] {
        check(&section(&first(earlier))).unwrap();
    }
    assert_eq!(
        bond_error(&|bond| bond["price"]["sums"][0]["age"] = json!({"at_least": 40, "below": 15})),
        error(
            &format!("{field}[0].age.below"),
            "no value is both at least the lower bound and below the upper"
        )
    );
    assert_eq!(
        bond_error(&|bond| bond["price"]["sums"][0]["age"] = json!({})),
        error(&format!("{field}[0].age"), "it gives no bound")
    );
    assert_eq!(
        bond_error(&|bond| bond["price"]["sums"][1]["amount"] = json!(0)),
        error(&format!("{field}[1].amount"), "a sum is at least 1")
    );
}

#[test]
fn a_master_has_each_power_once_and_takes_wages_only_from_those_without_their_own() {
    assert_eq!(
        bond_error(&|bond| bond["powers"] = json!(["sell", "pledge", "sell"])),
        error("bonds[slavery].powers[2]", "the power is given twice")
    );
    let mut json = full();
    json["statuses"][1]
        .as_object_mut()
        .unwrap()
        .remove("own_wages");
    assert_eq!(
        error_of(&json),
        error(
            "bonds[slavery].powers[3]",
            "a master who hires out a person takes the wage, and the status `slave` receives its \
             own wages"
        )
    );
}

#[test]
fn the_outside_world_buys_at_named_gateways() {
    assert_eq!(
        bond_error(&|bond| bond["outside_sale"]["gateways"] = json!([])),
        error(
            "bonds[slavery].outside_sale.gateways",
            "it names no gateway"
        )
    );
    assert_eq!(
        bond_error(&|bond| bond["outside_sale"]["gateways"] = json!(["port", "port"])),
        error(
            "bonds[slavery].outside_sale.gateways[1]",
            "`port` is given twice"
        )
    );
    assert_eq!(
        bond_error(&|bond| bond["outside_sale"]["returns"] = json!(1001)),
        error(
            "bonds[slavery].outside_sale.returns",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
}

#[test]
fn a_term_is_years_or_repayment() {
    assert_eq!(
        bond_error(&|bond| bond["term"] = json!({})),
        error("bonds[slavery].term", "it gives no term")
    );
    assert_eq!(
        bond_error(&|bond| bond["term"]["years"] = json!(0)),
        error("bonds[slavery].term.years", "a term in years is at least 1")
    );
    let json = without_transitions(
        bond_changed(&|bond| bond["term"] = json!({"years": 4})),
        &["redeemed"],
    );
    check(&section(&json)).unwrap();
}

#[test]
fn households_stand_jointly_only_for_a_member_they_sold() {
    assert_eq!(
        bond_error(&|bond| {
            bond["entry"].as_array_mut().unwrap().remove(1);
        }),
        error(
            "bonds[slavery].joint",
            "households stand jointly for a member they sold, so the bond is entered by sale"
        )
    );
}

#[test]
fn a_household_apart_gives_the_master_takings_or_days() {
    assert_eq!(
        bond_error(&|bond| bond["apart"] = json!({})),
        error(
            "bonds[slavery].apart",
            "a household apart gives the master a share of its takings or days of labour, and it \
             gives neither"
        )
    );
    assert_eq!(
        bond_error(&|bond| bond["apart"]["takings"] = json!(0)),
        error(
            "bonds[slavery].apart.takings",
            "a share of takings is at least 1"
        )
    );
    assert_eq!(
        bond_error(&|bond| bond["apart"]["takings"] = json!(1001)),
        error(
            "bonds[slavery].apart.takings",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    let json = bond_changed(&|bond| bond["apart"] = json!({"labour": "slave-days"}));
    check(&section(&json)).unwrap();
}
