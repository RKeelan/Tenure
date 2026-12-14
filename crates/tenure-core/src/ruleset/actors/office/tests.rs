use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with, with_more};

/// The pointer to the office at `at` of the commune, the fixture's sixth kind of actor, whose
/// offices are the mayor, the échevins, the jurors, the watch and the granary keeper.
fn commune(at: usize, rest: &str) -> String {
    format!("/actors/5/offices/{at}{rest}")
}

/// Loads the fixture ruleset with the office `office` pushed onto the crown's, which has none.
fn with_office(office: Value) -> Result<(), String> {
    let mut files = fixture();
    files.get_mut("actors.json").unwrap()["actors"][0]["offices"] = json!([office]);
    load(&files)
}

/// An office of the crown with the fields of `fields` added to the least it needs.
fn office(fields: Value) -> Value {
    let mut office = json!({
        "id": "bailiff",
        "number": {"kind": "actor", "count": 1},
        "filling": {"kind": "appointment", "by": "head"},
        "term": {"kind": "pleasure"},
    });
    for (key, value) in fields.as_object().unwrap() {
        office[key] = value.clone();
    }
    office
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!(
        "actors.json: actors[crown].offices[bailiff].{field}: {message}"
    ))
}

fn no_office(file: &str, field: &str) -> Result<(), String> {
    Err(format!("{file}: {field}: there is no office `nowhere`"))
}

#[test]
fn an_office_reads_and_writes_every_field() {
    let json = json!({
        "actors": [{
            "id": "commune",
            "offices": [
                {
                    "id": "mayor",
                    "number": {"kind": "district", "count": 1},
                    "eligible": {
                        "classes": ["great"],
                        "sex": "male",
                        "age": {"at_least": 25},
                        "body": "guild",
                        "office": "echevin",
                    },
                    "filling": {"kind": "appointment", "by": "overlord", "outside": true},
                    "term": {"kind": "years", "years": 1},
                    "pay": {"hire": "mayors-fee", "share": 10},
                    "spending": {"amount": 100, "goods": ["wine"], "allowance": {"amount": 10, "fund": "chamber"}},
                    "liable": true,
                    "collects": ["tallage"],
                    "assesses": true,
                    "keeps": [
                        {"kind": "household", "institution": "watch"},
                        {"kind": "store", "store_kind": "granary"},
                    ],
                    "status": "noble",
                },
                {"id": "a", "number": {"kind": "households", "households": 50},
                 "filling": {"kind": "draw"}, "term": {"kind": "months", "months": 1}},
                {"id": "b", "number": {"kind": "actor", "count": 1},
                 "filling": {"kind": "rotation"}, "term": {"kind": "life"}},
                {"id": "c", "number": {"kind": "actor", "count": 1},
                 "filling": {"kind": "draft", "obligation": "watch"}, "term": {"kind": "pleasure"}},
                {"id": "d", "number": {"kind": "actor", "count": 1},
                 "filling": {"kind": "inheritance", "confirmed": true}, "term": {"kind": "life"}},
                {"id": "e", "number": {"kind": "actor", "count": 1},
                 "filling": {"kind": "holding", "tenure": "fee"}, "term": {"kind": "life"}},
            ],
        }],
    });
    let section: ActorsSection = serde_json::from_value(json.clone()).unwrap();
    let (kind, mayor) = section
        .office(&Id::new("mayor").unwrap(), "office")
        .unwrap();
    assert_eq!(kind.id.as_str(), "commune");
    assert!(mayor.term.ends());
    assert!(
        !section
            .office(&Id::new("e").unwrap(), "")
            .unwrap()
            .1
            .term
            .ends()
    );
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
}

#[test]
fn the_fixture_declares_offices_on_kinds_of_actor() {
    assert_eq!(load(&fixture()), Ok(()));
    assert_eq!(
        with_more(
            "actors.json",
            "/actors/6/offices",
            json!({"id": "watch", "number": {"kind": "actor", "count": 1},
                   "filling": {"kind": "draw"}, "term": {"kind": "life"}}),
        ),
        Err(
            "actors.json: actors[ward].offices[watch]: `watch` is also an office of `commune`, \
             and an office's identifier is unique across the ruleset"
                .to_owned()
        )
    );
}

#[test]
fn the_number_and_term_of_an_office_are_at_least_one() {
    assert_eq!(
        with_office(office(json!({"number": {"kind": "district", "count": 0}}))),
        failure("number.count", "a number of holders is at least 1")
    );
    assert_eq!(
        with_office(office(
            json!({"number": {"kind": "households", "households": 0}})
        )),
        failure("number.households", "a number of households is at least 1")
    );
    assert_eq!(
        with_office(office(json!({"term": {"kind": "months", "months": 0}}))),
        failure("term.months", "a number of months is at least 1")
    );
    assert_eq!(
        with_office(office(json!({"term": {"kind": "years", "years": 0}}))),
        failure("term.years", "a number of years is at least 1")
    );
}

#[test]
fn who_may_hold_an_office_is_checked() {
    let eligible = |eligible: Value| with_office(office(json!({"eligible": eligible})));
    assert_eq!(
        eligible(json!({})),
        failure("eligible", "it gives no condition")
    );
    assert_eq!(
        eligible(json!({"classes": ["nowhere"]})),
        failure("eligible.classes[0]", "there is no class `nowhere`")
    );
    assert_eq!(
        eligible(json!({"classes": ["great", "great"]})),
        failure("eligible.classes[1]", "`great` is given twice")
    );
    assert_eq!(
        eligible(json!({"age": {"at_least": 30, "below": 20}})),
        failure(
            "eligible.age.below",
            "no value is both at least the lower bound and below the upper"
        )
    );
    assert_eq!(
        eligible(json!({"age": {"below": 0}})),
        failure(
            "eligible.age.below",
            "no age is below 0, so no person may hold the office"
        )
    );
    assert_eq!(
        eligible(json!({"body": "crown"})),
        failure(
            "eligible.body",
            "the kind of actor `crown` has no members, so it is not a body"
        )
    );
    assert_eq!(
        eligible(json!({"office": "nowhere"})),
        failure("eligible.office", "there is no office `nowhere`")
    );
    assert_eq!(eligible(json!({"office": "mayor", "sex": "male"})), Ok(()));
    assert_eq!(
        with(
            "actors.json",
            &commune(2, "/eligible"),
            json!({"office": "mayor"})
        ),
        Err(
            "actors.json: actors[commune].offices[mayor].eligible.office: `echevin` needs `mayor` \
             to have been held, by way of the offices below it, so neither can be held first"
                .to_owned()
        )
    );
}

#[test]
fn only_a_body_with_a_head_appoints_by_its_head() {
    // The crown has no members, so its head is its own.
    assert_eq!(with_office(office(json!({}))), Ok(()));
    let mut files = fixture();
    files.get_mut("actors.json").unwrap()["actors"][5]
        .as_object_mut()
        .unwrap()
        .remove("rules");
    assert_eq!(
        load(&files),
        Err(
            "actors.json: actors[commune].offices[granary-keeper].filling.by: the body `commune` \
             has no head in its rules, so no head appoints"
                .to_owned()
        )
    );
    assert_eq!(
        with("actors.json", &commune(0, "/filling/by"), json!("head")),
        Err(
            "actors.json: actors[commune].offices[mayor].filling.by: the office heads the body, \
             so it is not appointed by its head"
                .to_owned()
        )
    );
}

#[test]
fn how_an_office_is_filled_is_checked() {
    assert_eq!(
        with_office(office(json!({"filling": {"kind": "rotation"}}))),
        failure(
            "filling",
            "the office rotates among the members of `crown`, which has none"
        )
    );
    let draft = |obligation: &str| {
        with_office(office(
            json!({"filling": {"kind": "draft", "obligation": obligation}}),
        ))
    };
    assert_eq!(
        draft("nowhere"),
        failure(
            "filling.obligation",
            "there is no labour obligation `nowhere`"
        )
    );
    assert_eq!(
        draft("watch"),
        failure(
            "filling.obligation",
            "the office is filled by draft from `watch`, which owes no days used at it"
        )
    );
    assert_eq!(
        with_office(office(
            json!({"filling": {"kind": "inheritance", "confirmed": true}, "term": {"kind": "life"}})
        )),
        Ok(())
    );
    for filling in [
        json!({"kind": "draw"}),
        json!({"kind": "inheritance"}),
        json!({"kind": "holding", "tenure": "fee"}),
    ] {
        assert_eq!(
            with_office(office(json!({"filling": filling}))),
            failure(
                "term",
                "the office is held at the pleasure of whoever appoints to it, and it is not \
                 filled by appointment"
            )
        );
    }
}

#[test]
fn the_pay_of_an_office_is_checked() {
    let pay = |pay: Value, collects: Value| {
        with_office(office(json!({"pay": pay, "collects": collects})))
    };
    assert_eq!(
        pay(json!({}), json!(["tallage"])),
        failure("pay", "it gives no pay")
    );
    assert_eq!(
        pay(json!({"hire": "nowhere"}), json!([])),
        failure("pay.hire", "there is no term of hire `nowhere`")
    );
    assert_eq!(
        pay(json!({"hire": "apprenticeship"}), json!([])),
        failure(
            "pay.hire",
            "`apprenticeship` is neither for a term of office nor by the piece, so it does not \
             pay the holder of an office"
        )
    );
    assert_eq!(
        pay(json!({"share": 1001}), json!(["tallage"])),
        failure(
            "pay.share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        pay(json!({"share": 10}), json!([])),
        failure(
            "pay.share",
            "the holder keeps a share of what the office collects, and it collects nothing"
        )
    );
}

#[test]
fn the_spending_of_an_office_is_checked() {
    let spending = |spending: Value| with_office(office(json!({"spending": spending})));
    assert_eq!(
        spending(json!({"amount": 0, "goods": ["wine"]})),
        failure("spending.amount", "a sum is at least 1, not 0")
    );
    assert_eq!(
        spending(json!({"amount": 10, "goods": []})),
        failure("spending.goods", "the holder spends on no goods")
    );
    assert_eq!(
        spending(json!({"amount": 10, "goods": ["wine", "wine"]})),
        failure("spending.goods[1]", "`wine` is given twice")
    );
    assert_eq!(
        spending(json!({"amount": 10, "goods": ["nowhere"]})),
        failure("spending.goods[0]", "there is no good `nowhere`")
    );
    assert_eq!(
        spending(json!({"amount": 10, "goods": ["bath"]})),
        failure(
            "spending.goods[0]",
            "`bath` is a flow good, which is not bought at market"
        )
    );
    assert_eq!(
        spending(
            json!({"amount": 10, "goods": ["wine"], "allowance": {"amount": 0, "fund": "chamber"}})
        ),
        failure(
            "spending.allowance.amount",
            "an allowance is at least 1, not 0"
        )
    );
    assert_eq!(
        spending(
            json!({"amount": 10, "goods": ["wine"], "allowance": {"amount": 10, "fund": "chamber"}})
        ),
        failure(
            "spending.allowance.fund",
            "the kind of actor `crown` has no fund `chamber`"
        )
    );
}

#[test]
fn what_an_office_does_is_checked() {
    let fields = |fields: Value| with_office(office(fields));
    assert_eq!(
        fields(json!({"collects": ["tallage", "tallage"]})),
        failure("collects[1]", "`tallage` is given twice")
    );
    assert_eq!(
        fields(json!({"liable": true})),
        failure(
            "liable",
            "the holder makes good a shortfall in what the office collects or keeps, and it \
             collects and keeps nothing"
        )
    );
    let store = json!({"kind": "store", "store_kind": "granary"});
    assert_eq!(
        fields(json!({"keeps": [store, store]})),
        failure("keeps[1]", "it is given twice")
    );
    assert_eq!(
        fields(json!({"keeps": [{"kind": "store", "store_kind": "nowhere"}]})),
        failure("keeps[0].store_kind", "there is no kind of store `nowhere`")
    );
    assert_eq!(
        fields(json!({"keeps": [{"kind": "household", "institution": "nowhere"}]})),
        failure(
            "keeps[0].institution",
            "there is no kind of institutional household `nowhere`"
        )
    );
    assert_eq!(
        fields(json!({"keeps": [{"kind": "household", "institution": "chapter"}]})),
        failure(
            "keeps[0].institution",
            "`chapter` is not kept by `crown`, so its office does not command it"
        )
    );
    assert_eq!(
        fields(json!({"keeps": [{"kind": "household", "institution": "garrison"}]})),
        Ok(())
    );
    assert_eq!(
        fields(json!({"status": "nowhere"})),
        failure("status", "there is no status `nowhere`")
    );
    assert_eq!(
        fields(json!({"status": "slave"})),
        failure(
            "status",
            "`slave` is bondable, and holding an office confers no bond"
        )
    );
    assert_eq!(
        fields(json!({"status": "burgess"})),
        failure(
            "status",
            "`burgess` is barred from the office, so holding the office cannot confer it"
        )
    );
    let mut files = fixture();
    files.get_mut("society.json").unwrap()["statuses"][7]["offices"] =
        json!({"closed": ["bailiff"]});
    files.get_mut("actors.json").unwrap()["actors"][0]["offices"] =
        json!([office(json!({"status": "burgess"}))]);
    assert_eq!(
        load(&files),
        failure(
            "status",
            "`burgess` is barred from the office, so holding the office cannot confer it"
        )
    );
    files.get_mut("society.json").unwrap()["statuses"][7]["offices"] = json!({"closed": ["mayor"]});
    assert_eq!(load(&files), Ok(()));
    assert_eq!(
        fields(json!({"keeps": [{"kind": "store", "store_kind": "cottage-loft"}]})),
        failure(
            "keeps[0].store_kind",
            "stores of `cottage-loft` lie only in households' dwellings and rural units, so an \
             actor has none for the office to keep"
        )
    );
}

#[test]
fn the_offices_of_society_are_resolved() {
    assert_eq!(
        with(
            "society.json",
            "/statuses/7/offices/open/1",
            json!("nowhere")
        ),
        no_office("society.json", "statuses[burgess].offices.open[1]")
    );
    assert_eq!(
        with(
            "society.json",
            "/statuses/7/offices",
            json!({"closed": ["nowhere"]})
        ),
        no_office("society.json", "statuses[burgess].offices.closed[0]")
    );
    assert_eq!(
        with(
            "society.json",
            "/classes/0/grades/1/by/office",
            json!("nowhere")
        ),
        no_office("society.json", "classes[great].grades[prelate].by.office")
    );
    let prompt = |prompt: Value| with("society.json", "/transitions/6/prompt", prompt);
    assert_eq!(
        prompt(json!({"kind": "office-ended", "office": "nowhere"})),
        no_office(
            "society.json",
            "transitions[freedom-by-apprenticeship].prompt.office"
        )
    );
    let served = |office: &str| json!({"kind": "office", "office": office});
    assert_eq!(
        prompt(json!({"kind": "served", "service": served("nowhere")})),
        no_office(
            "society.json",
            "transitions[freedom-by-apprenticeship].prompt.service.office"
        )
    );
    assert_eq!(
        prompt(json!({"kind": "served", "service": served("echevin")})),
        Ok(())
    );
    assert_eq!(
        prompt(json!({"kind": "served", "service": served("bishop")})),
        Err(
            "society.json: transitions[freedom-by-apprenticeship].prompt.service.office: the \
             transition comes at the end of a term of `bishop`, which has none that ends, so \
             the transition gives the years served"
                .to_owned()
        )
    );
    assert_eq!(
        prompt(json!({"kind": "served", "service": served("bishop"), "years": 10})),
        Ok(())
    );
    assert_eq!(
        prompt(json!({"kind": "office-ended", "office": "bishop"})),
        Err(
            "society.json: transitions[freedom-by-apprenticeship].prompt.office: `bishop` is held \
             for life, so the holder's term in it ends only at their death"
                .to_owned()
        )
    );
    assert_eq!(
        prompt(json!({"kind": "office-ended", "office": "granary-keeper"})),
        Ok(())
    );
}

#[test]
fn the_offices_of_work_are_resolved() {
    assert_eq!(
        with(
            "work.json",
            "/labour_obligations/0/exemptions/2/by/office",
            json!("nowhere")
        ),
        no_office(
            "work.json",
            "labour_obligations[watch].exemptions[2].by.office"
        )
    );
    assert_eq!(
        with(
            "work.json",
            "/labour_obligations/0/creditor",
            json!({"kind": "office", "office": "nowhere"})
        ),
        no_office("work.json", "labour_obligations[watch].creditor.office")
    );
    assert_eq!(
        with(
            "work.json",
            "/labour_obligations/0/creditor",
            json!({"kind": "office", "office": "mayor"})
        ),
        Ok(())
    );
    let mut files = fixture();
    files.get_mut("work.json").unwrap()["labour_obligations"][0]["use"]["office"] =
        json!("nowhere");
    files.get_mut("actors.json").unwrap()["actors"][5]["offices"][3]["filling"] =
        json!({"kind": "draw"});
    assert_eq!(
        load(&files),
        no_office("work.json", "labour_obligations[watch].use.office")
    );
}

#[test]
fn a_term_of_hire_for_a_term_of_office_pays_an_office() {
    let salary = |paid: Option<Value>| {
        let mut term = json!({
            "id": "salary",
            "occupation": "baker",
            "period": {"kind": "term", "length": {"kind": "office"}},
            "pay": {"terms": {"denomination": {"kind": "money"}}, "rates": [{"amount": 24000}]},
        });
        if let Some(paid) = paid {
            term["pay"]["paid"] = paid;
        }
        term
    };
    let paying = |office: &str, term: Value| {
        let mut files = fixture();
        files.get_mut("work.json").unwrap()["terms_of_hire"]
            .as_array_mut()
            .unwrap()
            .push(term);
        if !office.is_empty() {
            let actors = &mut files.get_mut("actors.json").unwrap()["actors"];
            let office = actors
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .filter_map(|kind| kind.get_mut("offices").and_then(Value::as_array_mut))
                .flatten()
                .find(|declared| declared["id"] == office)
                .unwrap();
            office["pay"] = json!({"hire": "salary"});
        }
        load(&files)
    };
    assert_eq!(
        paying("", salary(None)),
        Err(
            "work.json: terms_of_hire[salary].period.length: `salary` is for a term of office, \
             and no office pays its holder on it"
                .to_owned()
        )
    );
    assert_eq!(paying("echevin", salary(None)), Ok(()));
    assert_eq!(
        paying("bishop", salary(None)),
        Err(
            "work.json: terms_of_hire[salary].pay.paid: `bishop` is held for no fixed term, so a \
             term of it gives the days on which its pay is paid"
                .to_owned()
        )
    );
    assert_eq!(
        paying("granary-keeper", salary(None)),
        Err(
            "work.json: terms_of_hire[salary].pay.paid: `granary-keeper` is held for no fixed \
             term, so a term of it gives the days on which its pay is paid"
                .to_owned()
        )
    );
    assert_eq!(
        paying(
            "bishop",
            salary(Some(json!({"kind": "mark", "mark": "michaelmas"})))
        ),
        Ok(())
    );
}
