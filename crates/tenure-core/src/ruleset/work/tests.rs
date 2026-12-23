use serde_json::{Value, json};

use super::*;
use crate::ruleset::calendar::Calendar;
use crate::ruleset::goods::GoodsSection;

/// A section of production whose recipe `bake` is worked at a bakery with a baker's labour, and
/// whose recipe `knead` is worked at home by a labour group.
fn production() -> ProductionSection {
    serde_json::from_value(json!({
        "recipes": [
            {
                "id": "bake",
                "venue": {"kind": "establishment", "establishment_kind": "bakery"},
                "labour": [{"occupation": "baker", "minutes": 10}],
            },
            {
                "id": "knead",
                "venue": {"kind": "household"},
                "labour": [{"groups": ["woman"], "minutes": 30}],
            },
        ],
    }))
    .unwrap()
}

/// The section with every field, written as it serialises.
pub(super) fn full() -> Value {
    json!({
        "labour_groups": [
            {"id": "man", "sex": "male", "age": {"at_least": 14}, "share": 1000, "day_wage": 2400},
            {"id": "woman", "sex": "female", "age": {"at_least": 14}, "share": 1000, "day_wage": {"value": 1200, "note": "half a man's"}},
            {"id": "child", "age": {"below": 14}, "share": 400, "day_wage": 600},
        ],
        "occupations": [
            {
                "id": "baker",
                "groups": ["man", "woman"],
                "body": "bakers-guild",
                "grades": [
                    {"id": "apprentice"},
                    {"id": "journeyman", "rise": {"years": 4}},
                    {"id": "master", "rise": {"years": 3, "fee": 4800, "capital": 48000, "vacancy": true}},
                ],
            },
            {"id": "spinner", "grades": [{"id": "spinner"}, {"id": "mistress", "rise": {"capital": 1200}}]},
            {"id": "carrier"},
        ],
        "terms_of_hire": [
            {
                "id": "journeyman-by-the-day",
                "occupation": "baker",
                "period": {"kind": "day"},
                "pay": {
                    "terms": {"denomination": {"kind": "money"}},
                    "rates": [
                        {"season": "harvest", "settlement_kinds": ["town"], "amount": 4},
                        {"season": "harvest", "amount": 3},
                        {"amount": 2},
                    ],
                    "short": 50,
                },
                "keep": "table",
                "deductions": [{"good": "bread", "quantity": 1}],
                "maximum": {"when": {"switch": "statute", "values": ["enacted"]}, "amount": 2, "share": 600},
            },
            {
                "id": "apprenticeship",
                "occupation": "baker",
                "period": {"kind": "term", "length": {"kind": "years", "years": 7}},
                "pay": {
                    "terms": {"denomination": {"kind": "money"}},
                    "rates": [{"amount": 1}],
                    "paid": {"kind": "mark", "mark": "lady-day"},
                },
                "keep": "resident",
                "premium": {"amount": 2400, "years": 1},
                "held": true,
                "days_off": {"kind": "mark", "mark": "harvest"},
                "may_leave": false,
                "status": "apprenticed",
            },
            {
                "id": "carrier-by-the-year",
                "occupation": "carrier",
                "period": {"kind": "term", "length": {"kind": "marks", "from": "martinmas", "to": "martinmas"}},
                "pay": {"terms": {"denomination": {"kind": "good", "good": "bread"}}, "rates": [{"amount": 2}]},
                "advance": {"share": 250, "to": "parents"},
            },
            {"id": "spinning", "occupation": "spinner", "period": {"kind": "piece"}, "pay": {"terms": {"denomination": {"kind": "money"}}, "rates": [{"amount": 3}]}},
            {"id": "spinning-mistress", "occupation": "spinner", "period": {"kind": "retained", "length": {"kind": "life"}}, "attached": {"kind": "fund", "actor": "guild", "fund": "chest"}},
            {"id": "spinster-for-keep", "occupation": "spinner", "period": {"kind": "term", "length": {"kind": "days", "days": 30}}, "keep": "resident"},
        ],
        "establishments": [
            {
                "id": "bakery",
                "working_capital": 2,
                "posts": [
                    {"occupation": "baker", "number": {"kind": "output", "most": 6}, "sources": ["household", "institution", "owed", "hire"]},
                    {"occupation": "carrier", "number": {"kind": "fixed", "count": 1}, "at": "away", "sources": ["hire"]},
                    {"occupation": "carrier", "number": {"kind": "fixed", "count": 1}, "sources": ["household"]},
                ],
            },
            {
                "id": "spinnery",
                "working_capital": 4,
                "posts": [
                    {"occupation": "spinner", "number": {"kind": "fixed", "count": 12}, "at": "home", "sources": ["hire"]},
                    {"occupation": "spinner", "number": {"kind": "fixed", "count": 1}, "at": "establishment", "sources": ["household"]},
                ],
            },
        ],
        "labour_budget": {
            "claims": ["recipes", "trips", "obligations", "holding", "contract", "day-hire"],
            "compelled": {"classes": ["labourer"], "statuses": ["free"], "hire": ["carrier-by-the-year"]},
            "harvest": {"share": 300, "distance": 8000, "season": "harvest"},
            "leaving_home": [
                {"class": "yeoman", "sex": "male", "share": 400, "age": 12, "hire": "apprenticeship"},
                {"class": "yeoman", "sex": "female", "share": 600, "age": 13, "hire": "apprenticeship"},
            ],
            "rural": ["crops", "dues", "carriage", "craft", "hire"],
        },
        "labour_obligations": [
            {
                "id": "boon-work",
                "source": {"kind": "status", "key": "boon"},
                "base": {"kind": "household"},
                "creditor": {"kind": "household"},
                "use": {"kind": "establishment", "establishment_kind": "bakery"},
                "amount": {
                    "switch": "statute",
                    "values": {"enacted": {"kind": "yearly", "days": 3000}},
                    "default": {"kind": "turn", "days": 2, "every": 14},
                },
                "with": [{"good": "ox", "number": 2}],
                "calls": {"season": "harvest", "not_on": ["martinmas"]},
                "exemptions": [
                    {"by": {"kind": "status", "status": "free"}},
                    {"by": {"kind": "class", "class": "yeoman"}, "rate": 500},
                    {"by": {"kind": "age", "age": {"at_least": 60}}},
                    {"by": {"kind": "sex", "sex": "female"}},
                    {"by": {"kind": "household", "members": {"below": 1}}},
                    {"by": {"kind": "office", "office": "reeve"}},
                    {"by": {"kind": "owed-elsewhere"}},
                ],
                "terms": {
                    "denomination": {"kind": "labour", "group": "man"},
                    "settlement": {
                        "media": [{"denomination": {"kind": "money"}, "rate": {"kind": "day-rate", "wage_factor": 800}}],
                        "chosen_by": "payer",
                    },
                },
                "substitute": true,
                "proceeds_hire": true,
                "during": {"kind": "fare", "per_day": 600},
                "default": {"kind": "arrears"},
            },
            {
                "id": "carrying",
                "when": {"switch": "statute", "values": ["enacted"]},
                "source": {"kind": "holding", "tenure": "villeinage"},
                "base": {"kind": "holding", "by": "area", "unit": 40000},
                "creditor": {"kind": "actor", "actor_kind": "manor"},
                "use": {"kind": "consignment"},
                "amount": {"kind": "task"},
                "calls": {"not_on": ["lady-day"], "task_dates": true},
                "terms": {"denomination": {"kind": "labour", "group": "man"}},
                "during": {"kind": "ration", "goods": [{"good": "bread", "quantity": 2}]},
                "default": {"kind": "forfeit"},
            },
            {
                "id": "stud",
                "source": {"kind": "holding", "tenure": "villeinage"},
                "base": {"kind": "household"},
                "creditor": {"kind": "actor", "actor_kind": "manor"},
                "use": {"kind": "holding"},
                "keep": {"good": "ox", "heads": 1, "relief": ["heriot"]},
                "default": {"kind": "fine", "levy": "boon-fine"},
            },
        ],
        "institutional_households": institutions(),
    })
}

/// The kinds of institutional household of `full()`, with every field and every kind of each.
fn institutions() -> Value {
    json!([
        {
            "id": "convent",
            "keeper": "abbey",
            "building": "cloister",
            "places": {
                "switch": "statute",
                "values": {"enacted": {"kind": "per-thousand", "count": 4}},
                "default": {"kind": "fixed", "count": 30},
            },
            "members": {"groups": ["woman", "child"], "statuses": ["free"]},
            "animals": [{"good": "ox", "heads": 100}],
            "families": true,
            "admission": [
                {"kind": "hire", "hire": "spinning"},
                {"kind": "transition", "transition": "profession"},
                {"kind": "bond", "bond": "servitude"},
                {"kind": "cohort", "status": "free", "share": 50, "age": 7},
                {
                    "kind": "recruitment",
                    "when": {"switch": "statute", "values": ["enacted"]},
                    "rate": {"switch": "statute", "values": {"enacted": 20}, "default": 5},
                    "age": {"at_least": 12, "below": 30},
                    "statuses": ["free", "burgher"],
                    "bounty": 240,
                    "sentence": true,
                    "quota": 3,
                },
            ],
            "stay": {"kind": "term", "years": 10},
            "exit": {"to": {"kind": "bond", "bond": "servitude"}, "bounty": 1200, "grant": "dower-lots"},
            "residence": "part",
            "support": {
                "rations": [
                    {"group": "woman", "goods": [{"good": "bread", "quantity": 2}]},
                    {"group": "woman", "occupation": "spinner", "goods": [{"good": "bread", "quantity": 3}, {"good": "wheat", "quantity": 500}]},
                ],
                "pay": ["spinning"],
                "supply": [{"kind": "market"}, {"kind": "stores"}, {"kind": "compulsory", "purchase": "purveyance"}, {"kind": "land"}],
                "endowment": "dowry",
            },
            "work": {"occupations": ["spinner"], "assign": true},
            "presence": {
                "schedule": {"kind": "marks", "marks": ["lady-day", "martinmas"]},
                "visits": ["york"],
                "passes": ["selby"],
                "standing": 200,
                "lodging": [
                    {"kind": "keeper"},
                    {"kind": "rented", "rent": "inn-rent"},
                    {"kind": "hosts", "class": "yeoman", "persons": 2, "days": 40},
                ],
                "funding": {"kind": "remittance", "remittance": "tithe-remittance"},
            },
        },
        {
            "id": "hospital",
            "keeper": "commune",
            "building": "spital",
            "places": {"kind": "per-establishment", "count": 2, "establishment_kind": "bakery"},
            "admission": [{"kind": "need", "sick": true, "old": 60, "destitute": true}],
            "stay": {"kind": "recovery", "recovery": 300, "death": 50},
            "exit": {"to": {"kind": "home"}},
            "presence": {"schedule": {"kind": "permanent"}, "funding": {"kind": "keeper", "fund": "alms"}},
        },
        {
            "id": "almshouse",
            "keeper": "guild",
            "places": {"kind": "fixed", "count": 6},
            "admission": [{"kind": "fee", "fee": 24000}],
            "stay": {"kind": "life"},
            "presence": {
                "schedule": {"kind": "cycle", "every": 2, "year": 1, "marks": ["martinmas"]},
                "lodging": [{"kind": "hosts", "status": "free", "persons": 1, "days": 10}],
            },
        },
        {
            "id": "fair",
            "places": {"kind": "fixed", "count": 100},
            "stay": {"kind": "term", "years": 1},
            "exit": {"to": {"kind": "away"}},
            "presence": {
                "schedule": {"kind": "drawn", "visits": 1500, "days": 5},
                "lodging": [{"kind": "hosts", "actor_kind": "abbey", "persons": 20, "days": 3}],
                "funding": {"kind": "outside", "per_day": 12},
            },
        },
    ])
}

pub(super) fn section(json: &Value) -> WorkSection {
    serde_json::from_value(json.clone()).unwrap()
}

/// Checks the section `work` against a calendar, switches, sections of money and goods, and a
/// section of society that its terms of hire and labour budget name, and the section of `production()`.
pub(super) fn validate(work: &WorkSection) -> Result<(), FieldError> {
    let calendar: Calendar = serde_json::from_value(json!({
        "year": {"kind": "modern"},
        "marks": [
            {"id": "martinmas", "date": {"kind": "date", "month": 11, "day": 11}},
            {"id": "lady-day", "date": {"kind": "date", "month": 3, "day": 25}},
            {"id": "harvest", "date": {"kind": "range", "from": {"kind": "date", "month": 8, "day": 1}, "to": {"kind": "date", "month": 9, "day": 15}}},
        ],
    }))
    .unwrap();
    let switches: Switches = serde_json::from_value(json!([
        {"id": "statute", "values": ["none", "enacted"], "default": "none", "set_by": ["command"]},
    ]))
    .unwrap();
    let money: MoneySection = serde_json::from_value(json!({
        "money_of_account": {"base_unit": "penny", "accounts_in": "penny"},
    }))
    .unwrap();
    let goods: GoodsSection = serde_json::from_value(json!({
        "goods": [
            {"id": "bread", "unit": {"count": "loaf"}, "mass": 500},
            {"id": "bath", "unit": {"count": "attendance"}, "flow": {}},
            {"id": "ox", "unit": {"count": "head"}, "mass": 500_000},
            {"id": "wheat", "unit": "kilogram", "mass": 1000},
        ],
    }))
    .unwrap();
    let society: SocietySection = serde_json::from_value(json!({
        "dimensions": [{"id": "freedom", "birth": {"kind": "mother"}, "default": "free"}],
        "statuses": [
            {"id": "free", "dimension": "freedom"},
            {"id": "apprenticed", "dimension": "freedom", "may_leave": false},
            {"id": "villein", "dimension": "freedom", "occupations": {"closed": ["carrier"]}, "keys": [{"id": "boon"}]},
            {"id": "burgher", "dimension": "freedom", "occupations": {"open": ["baker"]}},
            {"id": "carter", "dimension": "freedom", "occupations": {"open": ["baker", "carrier"]}},
            {"id": "slave", "dimension": "freedom", "bondable": true},
        ],
        "classes": [{"id": "yeoman", "tests": [{"idle": true}]}, {"id": "labourer", "tests": [{"idle": true}]}],
        "scale": [{"share": 1000}],
        "bonds": [{"id": "servitude", "status": "slave", "entry": [{"kind": "sentence"}]}],
        "transitions": [
            {"id": "manumission", "from": "slave", "to": "free", "prompt": {"kind": "rate", "rate": 10}, "labour": ["boon-work"]},
            {"id": "profession", "from": "burgher", "to": "free", "prompt": {"kind": "rate", "rate": 5}, "moves": {"kind": "institution", "institution": "convent"}},
        ],
    }))
    .unwrap();
    work.validate(
        &TermsContext {
            calendar: &calendar,
            switches: &switches,
            money: &money,
            goods: &goods,
        },
        &society,
        &production(),
    )
}

pub(super) fn check(json: &Value) -> Result<(), FieldError> {
    validate(&section(json))
}

pub(super) fn error_of(json: &Value) -> FieldError {
    check(json).expect_err("the section is refused")
}

pub(super) fn error(field: &str, message: &str) -> FieldError {
    FieldError::new(field, message)
}

pub(super) fn id(text: &str) -> Id {
    Id::try_from(text).unwrap()
}

#[test]
fn a_section_with_every_field_is_read_and_written_back() {
    let json = full();
    check(&json).unwrap();
    let work = section(&json);
    assert_eq!(serde_json::to_value(&work).unwrap(), json);
    assert_eq!(
        work.labour_group(&id("man"), "group").unwrap().share.get(),
        1000
    );
    assert_eq!(
        work.labour_group(&id("boy"), "group").unwrap_err(),
        error("group", "there is no labour group `boy`")
    );
    let baker = work.occupation(&id("baker"), "occupation").unwrap();
    assert_eq!(baker.grades.len(), 3);
    assert_eq!(
        work.occupation(&id("miller"), "occupation").unwrap_err(),
        error("occupation", "there is no occupation `miller`")
    );
    let bakery = work.establishment_kind(&id("bakery"), "kind").unwrap();
    assert_eq!(bakery.posts[1].workplace(), Workplace::Away);
    assert_eq!(bakery.posts[2].workplace(), Workplace::Establishment);
    assert_eq!(
        work.establishment_kind(&id("mill"), "kind").unwrap_err(),
        error("kind", "there is no kind of establishment `mill`")
    );
}

#[test]
fn a_section_needs_only_a_labour_group() {
    let json = json!({"labour_groups": [{"id": "adult", "share": 1000, "day_wage": 12}]});
    check(&json).unwrap();
    assert_eq!(serde_json::to_value(section(&json)).unwrap(), json);
    assert_eq!(
        error_of(&json!({"labour_groups": []})),
        error(
            "labour_groups",
            "there is no labour group; a ruleset that makes no distinction of sex or age \
             declares one"
        )
    );
}

#[test]
fn a_labour_group_has_a_share_and_a_day_wage_and_bounds_that_admit_an_age() {
    let cases = [
        (
            json!({"id": "g", "age": {}, "share": 1000, "day_wage": 12}),
            "labour_groups[g].age",
            "it gives no bound",
        ),
        (
            json!({"id": "g", "age": {"at_least": 14, "below": 14}, "share": 1000, "day_wage": 12}),
            "labour_groups[g].age.below",
            "no value is both at least the lower bound and below the upper",
        ),
        (
            json!({"id": "g", "age": {"below": 0}, "share": 1000, "day_wage": 12}),
            "labour_groups[g].age.below",
            "no age is below 0, so no person falls in the group",
        ),
        (
            json!({"id": "g", "share": 0, "day_wage": 12}),
            "labour_groups[g].share",
            "a share of the working day is at least 1",
        ),
        (
            json!({"id": "g", "share": 1001, "day_wage": 12}),
            "labour_groups[g].share",
            "1001 is too large for a share in thousandths, which is at most 1000",
        ),
        (
            json!({"id": "g", "share": 1000, "day_wage": 0}),
            "labour_groups[g].day_wage",
            "a day wage is at least 1, not 0",
        ),
        (
            json!({"id": "g", "share": 1000, "day_wage": 2_147_483_648_i64}),
            "labour_groups[g].day_wage",
            "2147483648 is too high a day wage: a day wage is less than 2^31 base units, the \
             highest price the simulation holds",
        ),
    ];
    for (group, field, message) in cases {
        assert_eq!(
            error_of(&json!({"labour_groups": [group]})),
            error(field, message),
            "{message}"
        );
    }
}

#[test]
fn no_person_falls_in_two_labour_groups() {
    let group = |id: &str, sex: Option<&str>, at_least: Option<u32>, below: Option<u32>| {
        let mut group = json!({"id": id, "share": 1000, "day_wage": 12});
        if let Some(sex) = sex {
            group["sex"] = json!(sex);
        }
        if at_least.is_some() || below.is_some() {
            let mut age = json!({});
            if let Some(at_least) = at_least {
                age["at_least"] = json!(at_least);
            }
            if let Some(below) = below {
                age["below"] = json!(below);
            }
            group["age"] = age;
        }
        group
    };
    // Bands of age that meet but do not overlap, and the same ages for each sex.
    let apart = [
        group("man", Some("male"), Some(14), None),
        group("woman", Some("female"), Some(14), None),
        group("boy", Some("male"), Some(7), Some(14)),
        group("girl", Some("female"), Some(7), Some(14)),
        group("infant", None, None, Some(7)),
    ];
    check(&json!({"labour_groups": apart})).unwrap();
    let overlapping = [
        // A group of both sexes overlaps one of either.
        (group("adult", None, Some(14), None), "man"),
        // A band of age that reaches into another.
        (group("youth", Some("male"), Some(12), Some(16)), "man"),
        // A group of every age.
        (group("anyone", Some("female"), None, None), "woman"),
    ];
    for (added, other) in overlapping {
        let id = added["id"].as_str().unwrap().to_owned();
        let mut groups = apart.to_vec();
        groups.push(added);
        assert_eq!(
            error_of(&json!({"labour_groups": groups})),
            error(
                &format!("labour_groups[{id}]"),
                &format!(
                    "a person of some sex and age falls in both this group and `{other}`, and a \
                     person falls in one labour group at most"
                )
            ),
            "{id}"
        );
    }
}

#[test]
fn an_occupation_names_declared_groups_once_and_its_grades_rise_from_the_first() {
    let with = |occupation: Value| {
        let mut json = full();
        json["occupations"] = json!([occupation]);
        json["establishments"] = json!([]);
        json
    };
    let cases = [
        (
            json!({"id": "o", "groups": ["man", "boy"]}),
            "occupations[o].groups[1]",
            "there is no labour group `boy`",
        ),
        (
            json!({"id": "o", "groups": ["man", "man"]}),
            "occupations[o].groups[1]",
            "`man` is given twice",
        ),
        (
            json!({"id": "o", "grades": [{"id": "a", "rise": {"years": 1}}]}),
            "occupations[o].grades[a].rise",
            "the first grade is entered with the occupation, so it has no rise",
        ),
        (
            json!({"id": "o", "grades": [{"id": "a"}, {"id": "b"}]}),
            "occupations[o].grades[b]",
            "a grade above the first is reached by a rise, so it has one",
        ),
        (
            json!({"id": "o", "grades": [{"id": "a"}, {"id": "b", "rise": {}}]}),
            "occupations[o].grades[b].rise",
            "the rise gives no condition",
        ),
        (
            json!({"id": "o", "grades": [{"id": "a"}, {"id": "b", "rise": {"vacancy": false}}]}),
            "occupations[o].grades[b].rise",
            "the rise gives no condition",
        ),
        (
            json!({"id": "o", "grades": [{"id": "a"}, {"id": "b", "rise": {"years": 0}}]}),
            "occupations[o].grades[b].rise.years",
            "a number of years is at least 1",
        ),
        (
            json!({"id": "o", "body": "guild", "grades": [{"id": "a"}, {"id": "b", "rise": {"fee": 0}}]}),
            "occupations[o].grades[b].rise.fee",
            "a fee is at least 1, not 0",
        ),
        (
            json!({"id": "o", "grades": [{"id": "a"}, {"id": "b", "rise": {"fee": 10}}]}),
            "occupations[o].grades[b].rise.fee",
            "the fee is paid to the body that the occupation requires, and it requires none",
        ),
        (
            json!({"id": "o", "grades": [{"id": "a"}, {"id": "b", "rise": {"capital": 0}}]}),
            "occupations[o].grades[b].rise.capital",
            "the capital is at least 1, not 0",
        ),
        (
            json!({"id": "o", "grades": [{"id": "a"}, {"id": "b", "rise": {"vacancy": true}}]}),
            "occupations[o].grades[b].rise.vacancy",
            "a vacant place is one of the places of the body that the occupation requires, and \
             it requires none",
        ),
    ];
    for (occupation, field, message) in cases {
        assert_eq!(
            validate(&section(&with(occupation))),
            Err(error(field, message)),
            "{message}"
        );
    }
}

#[test]
fn a_kind_of_establishment_keeps_working_capital_and_has_posts() {
    let with = |kind: Value| {
        let mut json = full();
        json["establishments"] = json!([kind]);
        json
    };
    let post = json!({"occupation": "carrier", "number": {"kind": "fixed", "count": 1}, "sources": ["hire"]});
    let cases = [
        (
            json!({"id": "shop", "working_capital": 0, "posts": [post]}),
            "establishments[shop].working_capital",
            "the weeks of working capital is at least 1",
        ),
        (
            json!({"id": "shop", "working_capital": 1, "posts": []}),
            "establishments[shop].posts",
            "the kind has no post, so no establishment of it can work",
        ),
        (
            json!({"id": "shop", "working_capital": 1, "posts": [{"occupation": "miller", "number": {"kind": "fixed", "count": 1}, "sources": ["hire"]}]}),
            "establishments[shop].posts[0].occupation",
            "there is no occupation `miller`",
        ),
        (
            json!({"id": "shop", "working_capital": 1, "posts": [post, {"occupation": "carrier", "number": {"kind": "fixed", "count": 2}, "at": "establishment", "sources": ["household"]}]}),
            "establishments[shop].posts[1].occupation",
            "`carrier` has an earlier post at the same place of work",
        ),
        (
            json!({"id": "shop", "working_capital": 1, "posts": [{"occupation": "carrier", "number": {"kind": "fixed", "count": 0}, "sources": ["hire"]}]}),
            "establishments[shop].posts[0].number.count",
            "a number of positions is at least 1",
        ),
        (
            json!({"id": "shop", "working_capital": 1, "posts": [{"occupation": "carrier", "number": {"kind": "fixed", "count": 1}, "sources": []}]}),
            "establishments[shop].posts[0].sources",
            "the post has no source to fill it from",
        ),
        (
            json!({"id": "shop", "working_capital": 1, "posts": [{"occupation": "carrier", "number": {"kind": "fixed", "count": 1}, "sources": ["hire", "household", "hire"]}]}),
            "establishments[shop].posts[0].sources[2]",
            "the source is given twice",
        ),
    ];
    for (kind, field, message) in cases {
        assert_eq!(
            validate(&section(&with(kind))),
            Err(error(field, message)),
            "{message}"
        );
    }
}

#[test]
fn the_posts_of_a_kind_cover_the_labour_of_the_recipes_worked_at_it() {
    let bakery = |posts: Value| {
        let mut json = full();
        json["establishments"] = json!([{"id": "bakery", "working_capital": 2, "posts": posts}]);
        validate(&section(&json))
    };
    let carrier = json!({"occupation": "carrier", "number": {"kind": "fixed", "count": 1}, "sources": ["hire"]});
    assert_eq!(
        bakery(json!([carrier.clone()])),
        Err(error(
            "establishments[bakery].posts",
            "the recipe `bake` is worked at the kind with the labour of `baker`, and the kind has \
             no post of that occupation"
        ))
    );
    // A fixed number of bakers covers the recipe too.
    bakery(json!([{"occupation": "baker", "number": {"kind": "fixed", "count": 2}, "sources": ["hire"]}])).unwrap();
    bakery(json!([{"occupation": "baker", "number": {"kind": "output"}, "sources": ["hire"]}]))
        .unwrap();
    assert_eq!(
        bakery(
            json!([{"occupation": "baker", "number": {"kind": "output", "most": 0}, "sources": ["hire"]}])
        ),
        Err(error(
            "establishments[bakery].posts[0].number.most",
            "the most positions is at least 1"
        ))
    );
    // Positions by output need a recipe worked at the kind with the occupation's labour.
    assert_eq!(
        bakery(json!([
            {"occupation": "baker", "number": {"kind": "output"}, "sources": ["hire"]},
            {"occupation": "carrier", "number": {"kind": "output"}, "sources": ["hire"]},
        ])),
        Err(error(
            "establishments[bakery].posts[1].number",
            "no recipe worked at the kind has labour of `carrier`, so its output needs no \
             positions of it"
        ))
    );
}

#[test]
fn the_occupations_kinds_and_groups_of_time_and_money_resolve_against_the_section() {
    let work = section(&full());
    let switches: Switches = serde_json::from_value(json!([
        {"id": "curfew", "values": ["kept", "lifted"], "default": "kept"},
    ]))
    .unwrap();
    let working_time = |json: Value| -> WorkingTime {
        let mut time = json!({"daylight": {"kind": "latitude"}});
        time.as_object_mut()
            .unwrap()
            .extend(json.as_object().unwrap().clone());
        serde_json::from_value(time).unwrap()
    };
    let resolve = |json: Value| work.resolve_time(&working_time(json), &switches);
    resolve(json!({
        "after_dark": {"switch": "curfew", "values": {"kept": ["bakery"], "lifted": ["bakery", "spinnery"]}},
        "stoppages": [{"id": "rest", "mark": "sunday", "establishment_kinds": ["bakery"], "occupations": ["carrier"], "share": 1000}],
    }))
    .unwrap();
    let cases = [
        (
            json!({"after_dark": {"switch": "curfew", "values": {"kept": ["bakery"], "lifted": ["bakery", "tavern"]}}}),
            "working_time.after_dark.values.lifted[1]",
            "there is no kind of establishment `tavern`",
        ),
        (
            json!({"stoppages": [{"id": "rest", "mark": "sunday", "establishment_kinds": ["tavern"], "share": 1000}]}),
            "working_time.stoppages[rest].establishment_kinds[0]",
            "there is no kind of establishment `tavern`",
        ),
        (
            json!({"stoppages": [{"id": "rest", "mark": "sunday", "occupations": ["carrier", "miller"], "share": 1000}]}),
            "working_time.stoppages[rest].occupations[1]",
            "there is no occupation `miller`",
        ),
    ];
    for (json, field, message) in cases {
        assert_eq!(resolve(json), Err(error(field, message)), "{field}");
    }

    let money = |buyer: &str| -> MoneySection {
        serde_json::from_value(json!({
            "money_of_account": {"base_unit": "as", "accounts_in": "as"},
            "obligations": {"claims": {
                "buyers": [{"kind": "lenders"}, {"kind": "occupation", "occupation": buyer}],
                "discount": {"per_year": 80},
            }},
        }))
        .unwrap()
    };
    work.resolve_money(&money("carrier")).unwrap();
    assert_eq!(
        work.resolve_money(&money("money-changer")),
        Err(error(
            "obligations.claims.buyers[1].occupation",
            "there is no occupation `money-changer`"
        ))
    );
    let no_obligations: MoneySection = serde_json::from_value(json!({
        "money_of_account": {"base_unit": "as", "accounts_in": "as"},
    }))
    .unwrap();
    work.resolve_money(&no_obligations).unwrap();
}

#[test]
fn the_occupations_kinds_and_groups_of_production_resolve_against_the_section() {
    let work = section(&full());
    work.resolve_production(&production()).unwrap();
    let production = |json: Value| -> ProductionSection { serde_json::from_value(json).unwrap() };
    let recipe = |venue: Value, labour: Value| {
        production(json!({"recipes": [{"id": "r", "venue": venue, "labour": labour}]}))
    };
    let bakery = json!({"kind": "establishment", "establishment_kind": "bakery"});
    let home = json!({"kind": "household"});
    let cases = [
        (
            recipe(
                json!({"kind": "establishment", "establishment_kind": "mill"}),
                json!([{"occupation": "baker", "minutes": 1}]),
            ),
            "recipes[r].venue.establishment_kind",
            "there is no kind of establishment `mill`",
        ),
        (
            recipe(bakery, json!([{"occupation": "miller", "minutes": 1}])),
            "recipes[r].labour[0].occupation",
            "there is no occupation `miller`",
        ),
        (
            recipe(
                home,
                json!([{"groups": ["man"], "minutes": 1}, {"groups": ["woman", "boy"], "minutes": 1}]),
            ),
            "recipes[r].labour[1].groups[1]",
            "there is no labour group `boy`",
        ),
        (
            production(json!({
                "recipes": [],
                "crops": [{
                    "id": "wheat",
                    "land_kind": "arable",
                    "group": "grain",
                    "outputs": [{"good": "wheat", "quantity": 1}],
                    "harvest": {"kind": "date", "month": 8, "day": 1},
                    "tasks": [{"id": "reap", "dates": {"kind": "date", "month": 8, "day": 1}, "labour": [{"groups": ["boy"], "minutes": 1}]}],
                }],
            })),
            "crops[wheat].tasks[reap].labour[0].groups[0]",
            "there is no labour group `boy`",
        ),
        (
            production(json!({
                "recipes": [],
                "herds": [{
                    "id": "flock",
                    "land_kind": "pasture",
                    "livestock": "sheep",
                    "stocking": {"head": 1, "hectares": 1},
                    "outputs": [{"good": "wool", "quantity": 1}],
                    "labour": [{"groups": ["boy"], "minutes": 1}],
                    "per": 1,
                }],
            })),
            "herds[flock].labour[0].groups[0]",
            "there is no labour group `boy`",
        ),
        (
            production(json!({
                "recipes": [],
                "land_use": {
                    "kinds": [{"id": "waste", "courses": []}],
                    "conversions": [{"id": "assart", "from": "waste", "to": "arable", "labour": [{"groups": ["boy"], "minutes": 1}]}],
                },
            })),
            "land_use.conversions[assart].labour[0].groups[0]",
            "there is no labour group `boy`",
        ),
    ];
    for (production, field, message) in cases {
        assert_eq!(
            work.resolve_production(&production),
            Err(error(field, message)),
            "{field}"
        );
    }
}

#[test]
fn the_occupations_and_kinds_of_markets_resolve_against_the_section() {
    let work = section(&full());
    let markets = |owner: &str, crew: &str| -> MarketsSection {
        serde_json::from_value(json!({
            "groups": [],
            "market_rule": {"damping": 100, "step": 50, "carry_over": 60, "days": 30},
            "stockholding": {"response": 1000, "rules": [
                {"id": "own", "owner": {"kind": "establishment", "establishment_kind": owner}, "good": "wheat"},
            ]},
            "carriage": {
                "walking_speed": 4000,
                "modes": [{"id": "cart", "legs": ["road"], "load": {"kind": "goods", "kilograms": 500}, "crew": [{"occupation": crew, "persons": 1}], "speed": 3000, "tariff": {"money": 1, "per": 4}}],
            },
        }))
        .unwrap()
    };
    work.resolve_markets(&markets("bakery", "carrier")).unwrap();
    assert_eq!(
        work.resolve_markets(&markets("granary", "carrier")),
        Err(error(
            "stockholding.rules[own].owner.establishment_kind",
            "there is no kind of establishment `granary`"
        ))
    );
    assert_eq!(
        work.resolve_markets(&markets("bakery", "carter")),
        Err(error(
            "carriage.modes[cart].crew[0].occupation",
            "there is no occupation `carter`"
        ))
    );
}

#[test]
fn the_occupations_and_kinds_of_society_resolve_against_the_section() {
    let work = section(&full());
    let society = |json: Value| -> SocietySection {
        let mut society =
            json!({"dimensions": [], "statuses": [], "classes": [], "scale": [{"share": 1000}]});
        society
            .as_object_mut()
            .unwrap()
            .extend(json.as_object().unwrap().clone());
        serde_json::from_value(society).unwrap()
    };
    let resolve = |json: Value| work.resolve_society(&society(json));
    let status = |occupations: Value| json!({"statuses": [{"id": "s", "dimension": "d", "occupations": occupations}]});
    let class = |class: Value| {
        let mut class = class;
        class["id"] = json!("c");
        json!({"classes": [class]})
    };
    let grade = |occupation: &str, grade: &str| {
        class(json!({
            "grades": [{"id": "g", "by": {"kind": "occupation", "occupation": occupation, "grade": grade}}],
            "tests": [],
        }))
    };
    let bond = |occupation: &str| {
        json!({"bonds": [{
            "id": "b",
            "status": "s",
            "entry": [{"kind": "sentence"}],
            "price": {
                "terms": {"denomination": {"kind": "money"}},
                "sums": [{"occupation": occupation, "amount": 2}, {"amount": 1}],
            },
        }]})
    };
    let transition = |prompt: Value| json!({"transitions": [{"id": "t", "from": "a", "to": "b", "prompt": prompt}]});
    let taken =
        |occupations: Value| json!({"kind": "occupation-taken", "occupations": occupations});
    let running = |kind: &str| json!({"kind": "establishment", "establishment": kind, "years": 7});
    for json in [
        status(json!({"open": ["baker"]})),
        status(json!({"closed": ["baker", "carrier"]})),
        grade("baker", "master"),
        class(json!({"tests": [{"occupations": ["baker"]}]})),
        bond("baker"),
        transition(taken(json!(["baker"]))),
        transition(running("bakery")),
    ] {
        resolve(json).unwrap();
    }
    let cases = [
        (
            status(json!({"open": ["miller"]})),
            "statuses[s].occupations.open[0]",
            "there is no occupation `miller`",
        ),
        (
            status(json!({"closed": ["baker", "miller"]})),
            "statuses[s].occupations.closed[1]",
            "there is no occupation `miller`",
        ),
        (
            grade("miller", "master"),
            "classes[c].grades[g].by.occupation",
            "there is no occupation `miller`",
        ),
        (
            grade("carrier", "master"),
            "classes[c].grades[g].by.grade",
            "the occupation `carrier` has no grade `master`",
        ),
        (
            class(json!({"tests": [{"occupations": ["baker"]}, {"occupations": ["miller"]}]})),
            "classes[c].tests[1].occupations[0]",
            "there is no occupation `miller`",
        ),
        (
            bond("miller"),
            "bonds[b].price.sums[0].occupation",
            "there is no occupation `miller`",
        ),
        (
            transition(taken(json!(["baker", "miller"]))),
            "transitions[t].prompt.occupations[1]",
            "there is no occupation `miller`",
        ),
        (
            transition(running("mill")),
            "transitions[t].prompt.establishment",
            "there is no kind of establishment `mill`",
        ),
    ];
    for (json, field, message) in cases {
        assert_eq!(resolve(json), Err(error(field, message)), "{field}");
    }
}

#[test]
fn the_terms_of_hire_and_day_wages_of_society_resolve_against_the_section() {
    let work = section(&full());
    let society = |json: Value| -> SocietySection {
        let mut society =
            json!({"dimensions": [], "statuses": [], "classes": [], "scale": [{"share": 1000}]});
        society
            .as_object_mut()
            .unwrap()
            .extend(json.as_object().unwrap().clone());
        serde_json::from_value(society).unwrap()
    };
    let resolve = |work: &WorkSection, json: Value| work.resolve_society(&society(json));
    let class = |class: Value| {
        let mut class = class;
        class["id"] = json!("c");
        class["tests"] = json!([]);
        json!({"classes": [class]})
    };
    let rung = |want: Value| json!({"rungs": [{"id": "r", "want": want}]});
    let served = |hire: &str, years: Option<u32>| {
        let mut prompt = json!({"kind": "served", "service": {"kind": "hire", "hire": hire}});
        if let Some(years) = years {
            prompt["years"] = json!(years);
        }
        json!({"transitions": [{"id": "t", "from": "a", "to": "b", "prompt": prompt}]})
    };
    let bond = |sums: Value| {
        json!({"bonds": [{
            "id": "b",
            "status": "s",
            "entry": [{"kind": "sentence"}],
            "price": {"terms": {"denomination": {"kind": "money"}}, "sums": sums},
        }]})
    };
    for json in [
        class(json!({"dependants": [{"hire": "apprenticeship", "number": 1}]})),
        class(json!({"ladder": rung(json!({"kind": "premium", "hire": "apprenticeship"}))})),
        class(
            json!({"grades": [{"id": "g", "ladder": rung(json!({"kind": "dependant", "hire": "spinster-for-keep"}))}]}),
        ),
        served("apprenticeship", None),
        served("journeyman-by-the-day", Some(3)),
        bond(json!([{"day_wages": 300_000}])),
    ] {
        resolve(&work, json).unwrap();
    }
    let cases = [
        (
            class(json!({"dependants": [{"hire": "ploughman", "number": 1}]})),
            "classes[c].dependants[0].hire",
            "there is no term of hire `ploughman`",
        ),
        (
            class(json!({"ladder": rung(json!({"kind": "dependant", "hire": "ploughman"}))})),
            "classes[c].ladder.rungs[r].want.hire",
            "there is no term of hire `ploughman`",
        ),
        (
            class(
                json!({"grades": [{"id": "g", "ladder": rung(json!({"kind": "premium", "hire": "spinning"}))}]}),
            ),
            "classes[c].grades[g].ladder.rungs[r].want.hire",
            "the term of hire `spinning` has no premium to pay",
        ),
        (
            served("ploughman", Some(3)),
            "transitions[t].prompt.service.hire",
            "there is no term of hire `ploughman`",
        ),
        (
            served("spinning-mistress", None),
            "transitions[t].prompt.service.hire",
            "the transition comes at the end of the term that `spinning-mistress` gives, and it \
             gives none that ends, so the transition gives the years served",
        ),
        (
            served("journeyman-by-the-day", None),
            "transitions[t].prompt.service.hire",
            "the transition comes at the end of the term that `journeyman-by-the-day` gives, and \
             it gives none that ends, so the transition gives the years served",
        ),
    ];
    for (json, field, message) in cases {
        assert_eq!(resolve(&work, json), Err(error(field, message)), "{field}");
    }

    // A price in day wages is for persons who fall in a labour group.
    let mut adults = full();
    adults["labour_groups"].as_array_mut().unwrap().pop();
    let adults = section(&adults);
    let cases = [
        (
            json!([{"day_wages": 300_000}]),
            "bonds[b].price.sums[0].day_wages",
            "a female person aged 0 falls in no labour group, so has no day wage",
        ),
        (
            json!([{"sex": "male", "age": {"at_least": 10}, "day_wages": 300_000}, {"amount": 1}]),
            "bonds[b].price.sums[0].day_wages",
            "a male person aged 10 falls in no labour group, so has no day wage",
        ),
    ];
    for (sums, field, message) in cases {
        assert_eq!(
            resolve(&adults, bond(sums)),
            Err(error(field, message)),
            "{message}"
        );
    }
    resolve(
        &adults,
        bond(json!([{"sex": "male", "age": {"at_least": 14, "below": 60}, "day_wages": 300_000}, {"amount": 1}])),
    )
    .unwrap();
}
