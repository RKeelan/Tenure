use serde_json::{Value, json};

use super::super::tests::{check, error, full, id, section};
use super::*;

/// The identifiers of the kinds of institutional household of `full()`, in order.
const KINDS: [&str; 4] = ["convent", "hospital", "almshouse", "fair"];

/// A change to a kind of institutional household.
type Change<'a> = &'a dyn Fn(&mut Value);

/// Checks each case: a change to the kind at `at`, the field it is refused in and the message.
fn refused(at: usize, cases: Vec<(Change<'_>, &str, &str)>) {
    for (change, field, message) in cases {
        let mut json = full();
        change(&mut json["institutional_households"][at]);
        assert_eq!(
            check(&json),
            Err(error(
                &format!("institutional_households[{}]{field}", KINDS[at]),
                message
            )),
            "{message}"
        );
    }
}

/// Checks that the kind at `at`, changed by `change`, is accepted.
fn accepted(at: usize, change: Change<'_>) {
    let mut json = full();
    change(&mut json["institutional_households"][at]);
    check(&json).unwrap();
}

#[test]
fn a_kind_of_institutional_household_is_read_and_looked_up() {
    let work = section(&full());
    let convent = work.institution_kind(&id("convent"), "kind").unwrap();
    assert_eq!(convent.residence, Residence::Part);
    assert_eq!(convent.admission.len(), 5);
    let fair = work.institution_kind(&id("fair"), "kind").unwrap();
    assert_eq!(fair.residence, Residence::Full);
    assert!(fair.keeper.is_none());
    assert_eq!(
        work.institution_kind(&id("barracks"), "kind").unwrap_err(),
        error(
            "kind",
            "there is no kind of institutional household `barracks`"
        )
    );
}

#[test]
fn places_are_at_least_1_and_serve_a_declared_kind_of_establishment() {
    refused(
        0,
        vec![
            (
                &|kind| kind["places"]["default"]["count"] = json!(0),
                ".places.default.count",
                "a number of places is at least 1",
            ),
            (
                &|kind| kind["places"]["switch"] = json!("charter"),
                ".places.switch",
                "there is no switch `charter`",
            ),
        ],
    );
    refused(
        1,
        vec![(
            &|kind| kind["places"]["establishment_kind"] = json!("mill"),
            ".places.establishment_kind",
            "there is no kind of establishment `mill`",
        )],
    );
}

#[test]
fn members_animals_and_admissions_name_what_is_declared_once() {
    refused(
        0,
        vec![
            (
                &|kind| kind["members"]["groups"] = json!(["woman", "elder"]),
                ".members.groups[1]",
                "there is no labour group `elder`",
            ),
            (
                &|kind| kind["members"]["groups"] = json!(["woman", "woman"]),
                ".members.groups[1]",
                "`woman` is given twice",
            ),
            (
                &|kind| kind["members"]["statuses"] = json!(["serf"]),
                ".members.statuses[0]",
                "there is no status `serf`",
            ),
            (
                &|kind| kind["members"]["statuses"] = json!(["free", "free"]),
                ".members.statuses[1]",
                "`free` is given twice",
            ),
            (
                &|kind| kind["animals"][0]["good"] = json!("wheat"),
                ".animals[0].good",
                "a head of capital is counted, and `wheat` is not counted in items",
            ),
            (
                &|kind| kind["animals"][0]["heads"] = json!(0),
                ".animals[0].heads",
                "a number of heads is at least 1",
            ),
            (
                &|kind| {
                    kind["animals"] =
                        json!([{"good": "ox", "heads": 1}, {"good": "ox", "heads": 2}])
                },
                ".animals[1].good",
                "`ox` is given twice",
            ),
            (
                &|kind| kind["admission"][0]["hire"] = json!("weaving"),
                ".admission[0].hire",
                "there is no term of hire `weaving`",
            ),
            (
                &|kind| kind["admission"][1]["transition"] = json!("manumission"),
                ".admission[1].transition",
                "the transition `manumission` does not move the person into a household of the \
                 kind `convent`",
            ),
            (
                &|kind| kind["admission"][1]["transition"] = json!("ordination"),
                ".admission[1].transition",
                "there is no transition `ordination`",
            ),
            (
                &|kind| kind["admission"][2]["bond"] = json!("pledge"),
                ".admission[2].bond",
                "there is no bond `pledge`",
            ),
            (
                &|kind| kind["admission"][3]["status"] = json!("serf"),
                ".admission[3].status",
                "there is no status `serf`",
            ),
            (
                &|kind| kind["admission"][3]["share"] = json!(1001),
                ".admission[3].share",
                "1001 is too large for a share in thousandths, which is at most 1000",
            ),
            (
                &|kind| kind["admission"][3]["share"] = json!(0),
                ".admission[3].share",
                "a share is at least 1",
            ),
            (
                &|kind| kind["admission"][3]["age"] = json!(0),
                ".admission[3].age",
                "an age is at least 1",
            ),
            (
                &|kind| kind["stay"] = json!({"kind": "recovery", "recovery": 300, "death": 50}),
                ".admission[3]",
                "a cohort is taken for the term of years that the stay gives, and the stay is not \
                 a term",
            ),
            (
                &|kind| kind["admission"][4]["when"]["values"] = json!(["repealed"]),
                ".admission[4].when.values[0]",
                "`repealed` is not a value of the switch `statute`",
            ),
            (
                &|kind| kind["admission"][4]["rate"]["default"] = json!(0),
                ".admission[4].rate.default",
                "a share is at least 1",
            ),
            (
                &|kind| kind["admission"][4]["age"] = json!({}),
                ".admission[4].age",
                "it gives no bound",
            ),
            (
                &|kind| kind["admission"][4]["statuses"] = json!(["free", "serf"]),
                ".admission[4].statuses[1]",
                "there is no status `serf`",
            ),
            (
                &|kind| kind["admission"][4]["statuses"] = json!(["free", "free"]),
                ".admission[4].statuses[1]",
                "`free` is given twice",
            ),
            (
                &|kind| kind["admission"][4]["bounty"] = json!(0),
                ".admission[4].bounty",
                "a bounty is at least 1, not 0",
            ),
            (
                &|kind| kind["admission"][4]["quota"] = json!(0),
                ".admission[4].quota",
                "a quota is at least 1",
            ),
            (
                &|kind| kind["admission"][1] = json!({"kind": "hire", "hire": "spinning"}),
                ".admission[1]",
                "an earlier admission is the same",
            ),
        ],
    );
    accepted(0, &|kind| {
        kind["admission"][1] = json!({"kind": "hire", "hire": "spinning-mistress"});
    });
}

#[test]
fn a_need_is_given_and_a_fee_buys_board_for_life() {
    refused(
        1,
        vec![
            (
                &|kind| kind["admission"][0] = json!({"kind": "need"}),
                ".admission[0]",
                "it gives no need",
            ),
            (
                &|kind| kind["admission"][0]["old"] = json!(0),
                ".admission[0].old",
                "an age is at least 1",
            ),
            (
                &|kind| {
                    kind["admission"] =
                        json!([{"kind": "need", "sick": true}, {"kind": "need", "old": 70}])
                },
                ".admission[1]",
                "an earlier admission is the same",
            ),
        ],
    );
    refused(
        2,
        vec![
            (
                &|kind| kind["admission"][0]["fee"] = json!(0),
                ".admission[0].fee",
                "a fee is at least 1, not 0",
            ),
            (
                &|kind| kind["stay"] = json!({"kind": "term", "years": 5}),
                ".admission[0].fee",
                "a fee buys board for life, and members do not stay for life",
            ),
        ],
    );
}

#[test]
fn a_stay_has_years_or_shares_and_only_one_that_ends_has_an_exit() {
    refused(
        0,
        vec![
            (
                &|kind| kind["stay"]["years"] = json!(0),
                ".stay.years",
                "a number of years is at least 1",
            ),
            (
                &|kind| kind["exit"]["to"]["bond"] = json!("pledge"),
                ".exit.to.bond",
                "there is no bond `pledge`",
            ),
            (
                &|kind| kind["exit"]["bounty"] = json!(0),
                ".exit.bounty",
                "a bounty is at least 1, not 0",
            ),
        ],
    );
    refused(
        1,
        vec![
            (
                &|kind| kind["stay"]["recovery"] = json!(0),
                ".stay.recovery",
                "a share who recover is at least 1",
            ),
            (
                &|kind| kind["stay"]["death"] = json!(0),
                ".stay.death",
                "a share who die is at least 1",
            ),
            (
                &|kind| kind["stay"]["death"] = json!(701),
                ".stay.death",
                "no more than every member recovers or dies in a month, so the two shares \
                 together are at most 1000",
            ),
        ],
    );
    accepted(1, &|kind| kind["stay"]["death"] = json!(700));
    refused(
        2,
        vec![(
            &|kind| kind["exit"] = json!({"to": {"kind": "household"}}),
            ".exit",
            "members stay for life, so none leaves alive",
        )],
    );
}

#[test]
fn support_comes_from_a_keeper_for_members_and_their_occupations() {
    refused(
        0,
        vec![
            (
                &|kind| kind["support"]["rations"][0]["group"] = json!("elder"),
                ".support.rations[0].group",
                "there is no labour group `elder`",
            ),
            (
                &|kind| kind["support"]["rations"][0]["group"] = json!("man"),
                ".support.rations[0].group",
                "no member is of the labour group `man`",
            ),
            (
                &|kind| kind["support"]["rations"][1]["occupation"] = json!("baker"),
                ".support.rations[1].occupation",
                "the members do not follow the occupation `baker`",
            ),
            (
                &|kind| {
                    kind["support"]["rations"][1] =
                        json!({"group": "woman", "goods": [{"good": "bread", "quantity": 1}]})
                },
                ".support.rations[1]",
                "an earlier ration is for the same group and occupation",
            ),
            (
                &|kind| kind["support"]["rations"][0]["goods"] = json!([]),
                ".support.rations[0].goods",
                "the ration has no good",
            ),
            (
                &|kind| kind["support"]["rations"][0]["goods"][0]["good"] = json!("bath"),
                ".support.rations[0].goods[0].good",
                "`bath` is a flow good, which is never stocked, so there is none to give",
            ),
            (
                &|kind| kind["support"]["pay"] = json!(["spinning", "spinning"]),
                ".support.pay[1]",
                "`spinning` is given twice",
            ),
            (
                &|kind| kind["support"]["pay"] = json!(["weaving"]),
                ".support.pay[0]",
                "there is no term of hire `weaving`",
            ),
            (
                &|kind| kind["support"]["pay"] = json!(["apprenticeship"]),
                ".support.pay[0]",
                "the term of hire `apprenticeship` is for `baker`, which the members do not follow",
            ),
            (
                &|kind| kind["support"]["supply"] = json!([{"kind": "market"}, {"kind": "market"}]),
                ".support.supply[1]",
                "`market` is given twice",
            ),
            (
                &|kind| kind["support"]["supply"] = json!([]),
                ".support.supply",
                "the keeper gives rations, so it says where their goods come from",
            ),
            (
                &|kind| kind["support"]["rations"] = json!([]),
                ".support.supply",
                "the keeper gives no rations, so there are no goods to supply",
            ),
        ],
    );
    // A ration for a group is open to every group where the members are not limited to some.
    accepted(1, &|kind| {
        kind["support"] = json!({"rations": [{"group": "man", "goods": [{"good": "bread", "quantity": 1}]}], "supply": [{"kind": "stores"}]});
    });
    refused(
        3,
        vec![(
            &|kind| kind["support"] = json!({"endowment": "alms"}),
            ".support",
            "there is no keeper, so the members support themselves",
        )],
    );
}

#[test]
fn members_follow_declared_occupations_that_only_a_keeper_assigns() {
    refused(
        0,
        vec![
            (
                &|kind| kind["work"]["occupations"] = json!([]),
                ".work.occupations",
                "the members do work, so they follow an occupation",
            ),
            (
                &|kind| kind["work"]["occupations"] = json!(["spinner", "miller"]),
                ".work.occupations[1]",
                "there is no occupation `miller`",
            ),
            (
                &|kind| kind["work"]["occupations"] = json!(["spinner", "spinner"]),
                ".work.occupations[1]",
                "`spinner` is given twice",
            ),
        ],
    );
    refused(
        3,
        vec![(
            &|kind| kind["work"] = json!({"occupations": ["carrier"], "assign": true}),
            ".work.assign",
            "there is no keeper to assign the members",
        )],
    );
    accepted(3, &|kind| {
        kind["work"] = json!({"occupations": ["carrier"]})
    });
}

#[test]
fn the_kinds_that_markets_and_society_name_resolve_against_the_section() {
    let work = section(&full());
    let markets = |crews: &str| -> MarketsSection {
        serde_json::from_value(json!({
            "groups": [],
            "market_rule": {"damping": 100, "step": 50, "carry_over": 60, "days": 30},
            "consignments": [{
                "id": "tithe-corn",
                "actor_kind": "manor",
                "fund": "barn",
                "good": "wheat",
                "origin": {"kind": "store", "store_kind": "barn"},
                "destination": {"kind": "store", "store_kind": "granary"},
                "quantity": {"kind": "share", "share": 1000},
                "trips": 2,
                "carrier": {"kind": "fleet", "mode": "cart", "crews": crews},
            }],
        }))
        .unwrap()
    };
    work.resolve_markets(&markets("convent")).unwrap();
    assert_eq!(
        work.resolve_markets(&markets("barracks")),
        Err(error(
            "consignments[tithe-corn].carrier.crews",
            "there is no kind of institutional household `barracks`"
        ))
    );

    let society = |prompt: Value, moves: Value| -> SocietySection {
        serde_json::from_value(json!({
            "dimensions": [],
            "statuses": [],
            "classes": [],
            "scale": [{"share": 1000}],
            "transitions": [{"id": "t", "from": "a", "to": "b", "prompt": prompt, "moves": moves}],
        }))
        .unwrap()
    };
    let served = |institution: &str| json!({"kind": "served", "service": {"kind": "institution", "institution": institution}});
    let into = |institution: &str| json!({"kind": "institution", "institution": institution});
    work.resolve_society(&society(served("hospital"), into("convent")))
        .unwrap();
    assert_eq!(
        work.resolve_society(&society(served("barracks"), into("convent"))),
        Err(error(
            "transitions[t].prompt.service.institution",
            "there is no kind of institutional household `barracks`"
        ))
    );
    assert_eq!(
        work.resolve_society(&society(served("hospital"), into("barracks"))),
        Err(error(
            "transitions[t].moves.institution",
            "there is no kind of institutional household `barracks`"
        ))
    );
}

#[test]
fn only_a_kind_with_a_keeper_hires_or_is_paid_a_fee_or_pays_a_bounty() {
    refused(
        3,
        vec![
            (
                &|kind| kind["admission"] = json!([{"kind": "hire", "hire": "spinning"}]),
                ".admission[0].hire",
                "there is no keeper to hire the members",
            ),
            (
                &|kind| {
                    kind["stay"] = json!({"kind": "life"});
                    kind.as_object_mut().unwrap().remove("exit");
                    kind["admission"] = json!([{"kind": "fee", "fee": 100}]);
                },
                ".admission[0].fee",
                "there is no keeper to pay a fee to",
            ),
            (
                &|kind| {
                    kind["admission"] = json!([{"kind": "recruitment", "rate": 5, "bounty": 100}]);
                },
                ".admission[0].bounty",
                "there is no keeper to pay a bounty",
            ),
            (
                &|kind| kind["exit"]["bounty"] = json!(100),
                ".exit.bounty",
                "there is no keeper to pay a bounty",
            ),
        ],
    );
    accepted(3, &|kind| {
        kind["admission"] = json!([{"kind": "recruitment", "rate": 5}]);
    });
}

#[test]
fn a_transition_at_discharge_from_a_kind_whose_members_stay_for_life_gives_the_years() {
    let work = section(&full());
    let society = |years: Option<u32>| -> SocietySection {
        let mut prompt = json!({"kind": "served", "service": {"kind": "institution", "institution": "almshouse"}});
        if let Some(years) = years {
            prompt["years"] = json!(years);
        }
        serde_json::from_value(json!({
            "dimensions": [],
            "statuses": [],
            "classes": [],
            "scale": [{"share": 1000}],
            "transitions": [{"id": "t", "from": "a", "to": "b", "prompt": prompt}],
        }))
        .unwrap()
    };
    assert_eq!(
        work.resolve_society(&society(None)),
        Err(error(
            "transitions[t].prompt.service.institution",
            "the transition comes at the person's discharge from `almshouse`, whose members stay \
             for life, so the transition gives the years served"
        ))
    );
    work.resolve_society(&society(Some(20))).unwrap();
}
