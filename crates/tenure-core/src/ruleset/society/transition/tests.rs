use serde_json::{Value, json};

use super::super::tests::{check, error, error_of, full, section};
use super::*;

/// `full()` with its transition `id` changed by `change`.
fn changed(id: &str, change: &dyn Fn(&mut Value)) -> Value {
    let mut json = full();
    let transition = json["transitions"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|transition| transition["id"] == id)
        .unwrap();
    change(transition);
    json
}

/// The error from checking `full()` with its transition `id` changed by `change`.
fn error_in(id: &str, change: &dyn Fn(&mut Value)) -> FieldError {
    error_of(&changed(id, change))
}

/// `full()` without the transition `id`.
fn without(id: &str) -> Value {
    let mut json = full();
    json["transitions"]
        .as_array_mut()
        .unwrap()
        .retain(|transition| transition["id"] != id);
    json
}

#[test]
fn transitions_are_read_and_found_by_identifier() {
    let society = section(&full());
    check(&society).unwrap();
    let id = |id: &str| Id::try_from(id).unwrap();
    let manumission = society
        .transition(&id("manumission"), "transition")
        .unwrap();
    assert_eq!(manumission.to.as_str(), "free");
    assert_eq!(manumission.also[0].as_str(), "burgess");
    assert!(matches!(&manumission.prompt, Prompt::Rate { rate } if rate.get() == 30));
    let payment = manumission.payment.as_ref().unwrap();
    assert_eq!(payment.payer, Payer::Person);
    assert_eq!(payment.payee, Payee::Master {});
    assert_eq!(
        manumission.moves,
        Some(Move::Household {
            share: Some(600.into())
        })
    );
    assert!(manumission.keep && !manumission.household);
    assert_eq!(manumission.passes, Some(Passing::Once));
    let will = society
        .transition(&id("freed-by-will"), "transition")
        .unwrap();
    let cap = will.cap.as_ref().unwrap();
    assert_eq!(cap.bands[1].share.get(), 333);
    assert_eq!(cap.most.as_ref().unwrap().get(), 100);
    let kinds: Vec<&str> = society
        .transitions
        .iter()
        .map(|transition| transition.prompt.kind())
        .collect();
    assert_eq!(
        kinds,
        [
            "rate",
            "master-death",
            "master-death",
            "redemption",
            "term-end",
            "return",
            "purchase",
            "grant",
            "campaign",
            "occupation-taken",
            "wealth-lost",
            "marriage",
            "sentence",
            "default",
            "office-ended",
            "act",
            "grant",
            "residence",
            "served",
            "served",
            "served",
            "establishment",
            "asset",
            "competition",
        ]
    );
    let knighted = society.transition(&id("knighted"), "transition").unwrap();
    assert_eq!(knighted.grant.as_ref().unwrap().as_str(), "knights-fee");
    let watchman = society.transition(&id("watchman"), "transition").unwrap();
    assert!(matches!(
        &watchman.prompt,
        Prompt::Served { service: Service::Institution { institution }, years: Some(years) }
            if institution.as_str() == "watch" && years.get() == 6
    ));
    let builder = society.transition(&id("builder"), "transition").unwrap();
    assert!(matches!(
        &builder.prompt,
        Prompt::Asset { asset: Asset::Building, cost: Some(cost), share: Some(share) }
            if cost.get() == Money(200_000) && share.get() == 500
    ));
    assert_eq!(
        society
            .transition(&id("apotheosis"), "transition")
            .unwrap_err(),
        error("transition", "there is no transition `apotheosis`")
    );
}

#[test]
fn every_way_out_of_a_bond_is_a_transition() {
    assert_eq!(
        error_of(&without("released")),
        error(
            "bonds[slavery].term.years",
            "the bond ends after its years, and no transition from `slave` is prompted by \
             `term-end` for every person under it"
        )
    );
    assert_eq!(
        error_of(&without("redeemed")),
        error(
            "bonds[slavery].term.repaid",
            "the bond ends when it is repaid, and no transition from `slave` is prompted by \
             `redemption` for every person under it"
        )
    );
    assert_eq!(
        error_of(&without("returned")),
        error(
            "bonds[slavery].outside_sale.returns",
            "some of those sold to the outside world return, and no transition from `slave` is \
             prompted by `return` for every person under it"
        )
    );
    // The will frees only some, so it is not a way out for everyone.
    let mut json = without("freed-at-death");
    json["bonds"][0]["powers"] = json!(["sell"]);
    assert_eq!(
        error_of(&json),
        error(
            "bonds[slavery].powers",
            "the master may not bequeath a person under the bond, so it ends at the master's \
             death, and no transition from `slave` is prompted by `master-death` for every person \
             under it"
        )
    );
    // A bond that passes with the estate needs no transition at the master's death.
    check(&section(&without("freed-at-death"))).unwrap();
}

#[test]
fn a_way_out_of_a_bond_is_one_that_every_person_under_it_takes() {
    let message = "the bond ends after its years, and no transition from `slave` is prompted by \
                   `term-end` for every person under it";
    let conditions = [
        json!({"when": {"switch": "dearth", "values": ["normal"]}}),
        json!({"age": {"at_least": 30}}),
        json!({"master_age": {"at_least": 20}}),
        json!({"wealth": {"at_least": 1}}),
        json!({"statuses": ["none"]}),
        json!({"refused": 1}),
    ];
    for condition in conditions {
        let json = changed("released", &|transition| {
            for (key, value) in condition.as_object().unwrap() {
                transition[key] = value.clone();
            }
        });
        assert_eq!(
            error_of(&json),
            error("bonds[slavery].term.years", message),
            "{condition}"
        );
    }
    let at_death = |change: &dyn Fn(&mut Value)| {
        let mut json = changed("freed-at-death", change);
        json["bonds"][0]["powers"] = json!(["sell"]);
        check(&section(&json))
    };
    assert!(at_death(&|_| {}).is_ok());
    assert!(at_death(&|transition| transition["prompt"]["share"] = json!(1000)).is_ok());
    assert!(at_death(&|transition| transition["prompt"]["share"] = json!(999)).is_err());
    assert!(at_death(&|transition| transition["prompt"]["children"] = json!(true)).is_err());
    assert!(at_death(&|transition| transition["cap"] = json!({"most": 100})).is_err());
}

#[test]
fn a_transition_leads_to_another_status_of_its_dimension() {
    assert_eq!(
        error_in("ruin", &|transition| transition["from"] = json!("baron")),
        error("transitions[ruin].from", "there is no status `baron`")
    );
    assert_eq!(
        error_in("ruin", &|transition| transition["to"] = json!("villein")),
        error("transitions[ruin].to", "there is no status `villein`")
    );
    assert_eq!(
        error_in("ruin", &|transition| transition["to"] = json!("noble")),
        error(
            "transitions[ruin].to",
            "a transition leads to another status"
        )
    );
    assert_eq!(
        error_in("ruin", &|transition| transition["to"] = json!("free")),
        error(
            "transitions[ruin].to",
            "`free` is a status of the dimension `freedom`, and `noble` of `estate`"
        )
    );
    assert_eq!(
        error_in("ruin", &|transition| {
            transition["from"] = json!("free");
            transition["to"] = json!("slave");
        }),
        error(
            "transitions[ruin].to",
            "`slave` is bondable, and a person takes it by entering a bond, not by a transition"
        )
    );
}

#[test]
fn a_transition_also_gives_statuses_of_other_dimensions() {
    assert_eq!(
        error_in("manumission", &|transition| transition["also"] =
            json!(["citizen"])),
        error(
            "transitions[manumission].also[0]",
            "there is no status `citizen`"
        )
    );
    assert_eq!(
        error_in("ruin", &|transition| transition["also"] = json!(["slave"])),
        error(
            "transitions[ruin].also[0]",
            "`slave` is bondable, and a person takes it by entering a bond, not by a transition"
        )
    );
    assert_eq!(
        error_in("manumission", &|transition| transition["also"] =
            json!(["free"])),
        error(
            "transitions[manumission].also[0]",
            "the transition already gives a status of the dimension `freedom`"
        )
    );
    assert_eq!(
        error_in("manumission", &|transition| {
            transition["also"] = json!(["burgess", "inhabitant"]);
        }),
        error(
            "transitions[manumission].also[1]",
            "the transition already gives a status of the dimension `town`"
        )
    );
}

#[test]
fn rates_and_shares_of_a_prompt_are_in_thousandths() {
    assert_eq!(
        error_in("manumission", &|transition| transition["prompt"]["rate"] =
            json!(0)),
        error(
            "transitions[manumission].prompt.rate",
            "a rate is at least 1"
        )
    );
    assert_eq!(
        error_in("knighted", &|transition| transition["prompt"]["rate"] =
            json!(1001)),
        error(
            "transitions[knighted].prompt.rate",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        error_in(
            "freed-by-will",
            &|transition| transition["prompt"]["share"] = json!(0)
        ),
        error(
            "transitions[freed-by-will].prompt.share",
            "a share is at least 1"
        )
    );
    assert_eq!(
        error_in(
            "disfranchised",
            &|transition| transition["prompt"]["share"] = json!(1001)
        ),
        error(
            "transitions[disfranchised].prompt.share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        error_in("valour", &|transition| transition["prompt"]["share"] =
            json!(0)),
        error("transitions[valour].prompt.share", "a share is at least 1")
    );
    assert_eq!(
        error_in("admission", &|transition| transition["prompt"]["share"] =
            json!(0)),
        error(
            "transitions[admission].prompt.share",
            "a share is at least 1"
        )
    );
}

#[test]
fn a_prompt_of_a_bond_needs_a_bond_that_ends_so() {
    let mut json = without("redeemed");
    json["bonds"][0]
        .as_object_mut()
        .unwrap()
        .remove("outside_sale");
    json["bonds"][0]["term"] = json!({"repaid": "price"});
    json["bonds"][0]["powers"] = json!(["bequeath"]);
    json["transitions"].as_array_mut().unwrap().push(
        json!({"id": "redeemed", "from": "slave", "to": "free", "prompt": {"kind": "redemption"}}),
    );
    assert_eq!(
        error_of(&json),
        error(
            "transitions[released].prompt.kind",
            "no bond on the status `slave` ends after a number of years"
        )
    );
    let mut json = full();
    json["bonds"][0]["outside_sale"]
        .as_object_mut()
        .unwrap()
        .remove("returns");
    assert_eq!(
        error_of(&json),
        error(
            "transitions[returned].prompt.kind",
            "no bond on the status `slave` has persons sold to the outside world who return"
        )
    );
    assert_eq!(
        error_in("redeemed", &|transition| {
            transition["payment"] = json!({
                "terms": {"denomination": {"kind": "money"}},
                "amount": 1,
                "payer": "person",
                "payee": {"kind": "master"},
            });
        }),
        error(
            "transitions[redeemed].prompt.kind",
            "what redeems a person is the bond's, so a redemption has no payment"
        )
    );
    assert_eq!(
        error_in("ruin", &|transition| transition["prompt"] =
            json!({"kind": "master-death"})),
        error(
            "transitions[ruin].prompt.kind",
            "a holder of `noble` has no master"
        )
    );
}

#[test]
fn the_redemption_of_a_bond_that_cannot_be_redeemed_is_refused() {
    let mut json = full();
    json["bonds"][0]["term"] = json!({"years": 3});
    assert_eq!(
        error_of(&json),
        error(
            "transitions[redeemed].prompt.kind",
            "no bond on the status `slave` ends when it is repaid"
        )
    );
}

#[test]
fn other_prompts_name_what_they_need() {
    assert_eq!(
        error_in("admission", &|transition| {
            transition["prompt"]["spouse"] = json!(["burgess", "burgess"]);
        }),
        error(
            "transitions[admission].prompt.spouse[1]",
            "`burgess` is given twice"
        )
    );
    assert_eq!(
        error_in("admission", &|transition| transition["prompt"]["spouse"] =
            json!(["citizen"])),
        error(
            "transitions[admission].prompt.spouse[0]",
            "there is no status `citizen`"
        )
    );
    assert_eq!(
        error_in("release-of-pages", &|transition| {
            transition["prompt"]["on"]["switch"] = json!("jubilee");
        }),
        error(
            "transitions[release-of-pages].prompt.on.switch",
            "there is no switch `jubilee`"
        )
    );
    assert_eq!(
        error_in(
            "derogation",
            &|transition| transition["prompt"]["occupations"] = json!([])
        ),
        error(
            "transitions[derogation].prompt.occupations",
            "it names no occupation"
        )
    );
    assert_eq!(
        error_in("ennoblement", &|transition| {
            transition.as_object_mut().unwrap().remove("payment");
        }),
        error(
            "transitions[ennoblement].payment",
            "a transition the household purchases has a payment"
        )
    );
    assert_eq!(
        error_in("ruin", &|transition| {
            transition["when"] = json!({"switch": "dearth", "values": ["normal", "famine"]});
        }),
        error(
            "transitions[ruin].when.values",
            "it names every value of the switch `dearth`, so it always holds"
        )
    );
}

#[test]
fn conditions_give_bounds_that_admit_a_value() {
    assert_eq!(
        error_in("manumission", &|transition| transition["age"] = json!({})),
        error("transitions[manumission].age", "it gives no bound")
    );
    assert_eq!(
        error_in("manumission", &|transition| {
            transition["master_age"] = json!({"at_least": 20, "below": 20});
        }),
        error(
            "transitions[manumission].master_age.below",
            "no value is both at least the lower bound and below the upper"
        )
    );
    assert_eq!(
        error_in("ruin", &|transition| transition["master_age"] =
            json!({"below": 20})),
        error(
            "transitions[ruin].master_age",
            "a holder of `noble` has no master"
        )
    );
    assert_eq!(
        error_in("manumission", &|transition| transition["wealth"] =
            json!({})),
        error("transitions[manumission].wealth", "it gives no bound")
    );
}

#[test]
fn conditions_name_statuses_of_other_dimensions() {
    assert_eq!(
        error_in("manumission", &|transition| transition["statuses"] =
            json!(["none", "none"])),
        error(
            "transitions[manumission].statuses[1]",
            "`none` is given twice"
        )
    );
    assert_eq!(
        error_in("manumission", &|transition| transition["statuses"] =
            json!(["citizen"])),
        error(
            "transitions[manumission].statuses[0]",
            "there is no status `citizen`"
        )
    );
    assert_eq!(
        error_in("manumission", &|transition| transition["statuses"] =
            json!(["free"])),
        error(
            "transitions[manumission].statuses[0]",
            "`free` is a status of the dimension `freedom`, in which the person holds `slave`"
        )
    );
}

#[test]
fn a_cap_limits_those_freed_at_a_masters_death() {
    assert_eq!(
        error_in("manumission", &|transition| transition["cap"] =
            json!({"most": 100})),
        error(
            "transitions[manumission].cap",
            "a cap limits those freed at a master's death, and the transition is not prompted by \
             it"
        )
    );
    assert_eq!(
        error_in("freed-by-will", &|transition| transition["cap"] = json!({})),
        error(
            "transitions[freed-by-will].cap",
            "it gives no band and no most"
        )
    );
    assert_eq!(
        error_in("freed-by-will", &|transition| transition["cap"]["bands"]
            [0]["at_least"] =
            json!(0)),
        error(
            "transitions[freed-by-will].cap.bands[0].at_least",
            "a number of persons is at least 1"
        )
    );
    assert_eq!(
        error_in("freed-by-will", &|transition| transition["cap"]["bands"]
            [1]["at_least"] =
            json!(3)),
        error(
            "transitions[freed-by-will].cap.bands[1].at_least",
            "the bands are in rising order of the number of persons"
        )
    );
    assert_eq!(
        error_in("freed-by-will", &|transition| transition["cap"]["bands"]
            [1]["share"] =
            json!(1001)),
        error(
            "transitions[freed-by-will].cap.bands[1].share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        error_in("freed-by-will", &|transition| transition["cap"]["most"] =
            json!(0)),
        error(
            "transitions[freed-by-will].cap.most",
            "the most is at least 1"
        )
    );
}

#[test]
fn a_share_refused_leaves_some_cases_allowed() {
    assert_eq!(
        error_in("manumission", &|transition| transition["refused"] =
            json!(0)),
        error(
            "transitions[manumission].refused",
            "a share refused is at least 1"
        )
    );
    assert_eq!(
        error_in("manumission", &|transition| transition["refused"] =
            json!(1000)),
        error(
            "transitions[manumission].refused",
            "1000 is too large for a share refused, which is at most 999"
        )
    );
}

#[test]
fn a_payment_is_paid_on_terms_by_a_party_with_a_master_where_it_names_one() {
    assert_eq!(
        error_in("manumission", &|transition| {
            transition["payment"]["terms"]["denomination"] =
                json!({"kind": "labour", "group": "men"});
        }),
        error(
            "transitions[manumission].payment.terms.denomination",
            "a payment is paid, and days of labour are served, not paid"
        )
    );
    assert_eq!(
        error_in("manumission", &|transition| {
            transition["payment"]["terms"]["denomination"] =
                json!({"kind": "good", "good": "gold"});
        }),
        error(
            "transitions[manumission].payment.terms.denomination.good",
            "there is no good `gold`"
        )
    );
    assert_eq!(
        error_in(
            "manumission",
            &|transition| transition["payment"]["amount"] = json!(0)
        ),
        error(
            "transitions[manumission].payment.amount",
            "a payment is at least 1"
        )
    );
    assert_eq!(
        error_in(
            "ennoblement",
            &|transition| transition["payment"]["payer"] = json!("master")
        ),
        error(
            "transitions[ennoblement].payment.payer",
            "a holder of `commoner` has no master"
        )
    );
    assert_eq!(
        error_in("ennoblement", &|transition| {
            transition["payment"]["payee"] = json!({"kind": "master"});
            transition["payment"]
                .as_object_mut()
                .unwrap()
                .remove("yearly");
        }),
        error(
            "transitions[ennoblement].payment.payee",
            "a holder of `commoner` has no master"
        )
    );
    assert_eq!(
        error_in(
            "manumission",
            &|transition| transition["payment"]["payer"] = json!("master")
        ),
        error(
            "transitions[manumission].payment.payee",
            "the master does not pay the master"
        )
    );
    assert_eq!(
        error_in(
            "ennoblement",
            &|transition| transition["payment"]["payee"] = json!({"kind": "body"})
        ),
        error(
            "transitions[ennoblement].payment.payee",
            "the status `noble` has no body"
        )
    );
    let mut json = changed("ennoblement", &|transition| {
        transition["payment"]["payee"] = json!({"kind": "body"});
    });
    json["statuses"][3]["body"] = json!("order-of-nobles");
    check(&section(&json)).unwrap();
}

#[test]
fn a_person_pays_from_property_or_a_fund() {
    let mut json = full();
    json["bonds"][0]["fund"] = json!(false);
    assert_eq!(
        error_of(&json),
        error(
            "transitions[manumission].payment.payer",
            "a holder of `slave` holds no property, and no bond on the status gives a fund"
        )
    );
    json["statuses"][1]["holds_property"] = json!(true);
    check(&section(&json)).unwrap();
}

#[test]
fn only_a_status_an_actor_sells_is_limited_to_a_number_a_year() {
    let message = "only a status that an actor sells is limited to a number a year";
    assert_eq!(
        error_in(
            "manumission",
            &|transition| transition["payment"]["yearly"] = json!(5)
        ),
        error("transitions[manumission].payment.yearly", message)
    );
    assert_eq!(
        error_in("ennoblement", &|transition| {
            transition["payment"]["payer"] = json!("person");
            transition["prompt"] = json!({"kind": "rate", "rate": 1});
        }),
        error("transitions[ennoblement].payment.yearly", message)
    );
    assert_eq!(
        error_in(
            "ennoblement",
            &|transition| transition["payment"]["yearly"] = json!(0)
        ),
        error(
            "transitions[ennoblement].payment.yearly",
            "a number a year is at least 1"
        )
    );
}

#[test]
fn consequences_are_ones_the_person_can_bear() {
    assert_eq!(
        error_in("taken-to-court", &|transition| transition["household"] =
            json!(true)),
        error(
            "transitions[taken-to-court].moves",
            "the household follows the person, so the person does not leave it"
        )
    );
    assert_eq!(
        error_in("manumission", &|transition| transition["moves"]["share"] =
            json!(0)),
        error(
            "transitions[manumission].moves.share",
            "a share is at least 1"
        )
    );
    assert_eq!(
        error_in("ruin", &|transition| transition["keep"] = json!(true)),
        error(
            "transitions[ruin].keep",
            "keep is owed to a former master, and a holder of `noble` has none"
        )
    );
    assert_eq!(
        error_in("manumission", &|transition| transition["passes"] =
            json!("always")),
        error(
            "transitions[manumission].passes",
            "every status the transition gives passes to children of itself"
        )
    );
    let mut json = changed("manumission", &|transition| {
        transition["passes"] = json!("always")
    });
    json["statuses"][5]["passes_to_children"] = json!(false);
    check(&section(&json)).unwrap();
    assert_eq!(
        error_in("manumission", &|transition| transition["lapses"] = json!(5)),
        error(
            "transitions[manumission].lapses",
            "a person whose statuses lapsed would hold `slave` again with no bond"
        )
    );
    assert_eq!(
        error_in("ennoblement", &|transition| transition["lapses"] = json!(0)),
        error(
            "transitions[ennoblement].lapses",
            "a term in years is at least 1"
        )
    );
    assert_eq!(
        error_in("redeemed", &|transition| transition["household"] =
            json!(true)),
        error(
            "transitions[redeemed].household",
            "a holder of `slave` lives in the master's household, which does not follow"
        )
    );
}

#[test]
fn counts_of_years_days_captives_and_passes_are_at_least_one() {
    for (id, field, message) in [
        ("watchman", "years", "a number of years is at least 1"),
        ("shipmaster", "years", "a number of years is at least 1"),
        ("year-and-a-day", "days", "a number of days is at least 1"),
        ("valour", "captives", "a number of captives is at least 1"),
        ("examined", "passes", "a number of passes is at least 1"),
    ] {
        assert_eq!(
            error_in(id, &|transition| transition["prompt"][field] = json!(0)),
            error(&format!("transitions[{id}].prompt.{field}"), message)
        );
    }
}

#[test]
fn an_asset_has_a_cost_or_a_share_of_wealth() {
    assert_eq!(
        error_in("builder", &|transition| {
            let prompt = transition["prompt"].as_object_mut().unwrap();
            prompt.remove("cost");
            prompt.remove("share");
        }),
        error(
            "transitions[builder].prompt",
            "it gives no cost and no share"
        )
    );
    assert_eq!(
        error_in("builder", &|transition| transition["prompt"]["cost"] =
            json!(0)),
        error("transitions[builder].prompt.cost", "a cost is at least 1")
    );
    assert_eq!(
        error_in("builder", &|transition| transition["prompt"]["share"] =
            json!(1001)),
        error(
            "transitions[builder].prompt.share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    check(&section(&changed("builder", &|transition| {
        transition["prompt"].as_object_mut().unwrap().remove("cost");
    })))
    .unwrap();
}

#[test]
fn a_competition_is_held_on_dates_with_a_weight_above_even_for_the_prepared() {
    assert_eq!(
        error_in("examined", &|transition| {
            transition["prompt"]["on"]["date"]["anchor"] = json!({"harvest-end": "rye"});
        }),
        error(
            "transitions[examined].prompt.on.date.anchor.harvest-end",
            "there is no crop `rye`"
        )
    );
    assert_eq!(
        error_in("examined", &|transition| {
            transition["prompt"]["on"] = json!({"kind": "mark", "mark": "lady-day"});
        }),
        error(
            "transitions[examined].prompt.on.mark",
            "there is no mark `lady-day`"
        )
    );
    assert_eq!(
        error_in("examined", &|transition| {
            transition["prompt"]["on"] = json!({"kind": "from-start", "days": 3});
        }),
        error(
            "transitions[examined].prompt.on",
            "only an obligation's own dates can be counted from its start"
        )
    );
    assert_eq!(
        error_in("examined", &|transition| transition["prompt"]["prepared"] =
            json!(1000)),
        error(
            "transitions[examined].prompt.prepared",
            "the weight of a prepared entrant is above 1000, that of one who is not"
        )
    );
    check(&section(&changed("examined", &|transition| {
        transition["prompt"]["on"] = json!({"kind": "mark", "mark": "michaelmas"});
    })))
    .unwrap();
}

#[test]
fn land_is_granted_to_a_person_who_may_hold_it() {
    let mut json = full();
    json["statuses"][3]["holds_property"] = json!(false);
    assert_eq!(
        error_of(&json),
        error(
            "transitions[knighted].grant",
            "a holder of `noble` holds no property, so cannot be granted land"
        )
    );
    let mut json = changed("magistracy", &|transition| {
        transition["also"] = json!(["page"]);
        transition["grant"] = json!("knights-fee");
    });
    json["statuses"][7]["holds_property"] = json!(false);
    assert_eq!(
        error_of(&json),
        error(
            "transitions[magistracy].grant",
            "a holder of `page` holds no property, so cannot be granted land"
        )
    );
}

#[test]
fn land_granted_with_a_lapse_is_kept_only_by_a_from_that_holds_property() {
    let lapsing = || changed("knighted", &|transition| transition["lapses"] = json!(10));
    check(&section(&lapsing())).unwrap();
    let mut json = lapsing();
    json["statuses"][2]["holds_property"] = json!(false);
    assert_eq!(
        error_of(&json),
        error(
            "transitions[knighted].grant",
            "the statuses the transition gives lapse, and a holder of `commoner` holds no \
             property, so cannot keep the land"
        )
    );
    // Without a lapse, the person never holds `commoner` again.
    json["transitions"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|transition| transition["id"] == "knighted")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .remove("lapses");
    check(&section(&json)).unwrap();
}

#[test]
fn an_act_is_under_a_switch_or_an_act_of_remission() {
    let message = "an act has exactly one of a switch and an act of remission";
    assert_eq!(
        error_in("release-of-pages", &|transition| transition["prompt"] =
            json!({"kind": "act"})),
        error("transitions[release-of-pages].prompt.kind", message)
    );
    assert_eq!(
        error_in(
            "release-of-pages",
            &|transition| transition["prompt"]["remission"] = json!("jubilee")
        ),
        error("transitions[release-of-pages].prompt.kind", message)
    );
    let remitted = changed("release-of-pages", &|transition| {
        transition["prompt"] = json!({"kind": "act", "remission": "jubilee"});
    });
    let section: SocietySection = serde_json::from_value(remitted).unwrap();
    let release = section.transitions.get("release-of-pages").unwrap();
    assert_eq!(
        release.prompt.remitted_by().map(Id::as_str),
        Some("jubilee")
    );
    assert_eq!(
        section
            .transitions
            .get("bankrupt")
            .unwrap()
            .prompt
            .remitted_by(),
        None
    );
}
