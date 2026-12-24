use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with, with_more};

/// The fixture's tenures, by position: freehold 0, frankalmoign 1, fief 2, villeinage 3, censive
/// 4, burgage 5, lease 6, lease-to-plant 7, at-will 8, lodging 9, reeve-land 10, prebend 11.
fn tenure(at: usize, field: &str, value: Value) -> Result<(), String> {
    with("holdings.json", &format!("/tenures/{at}/{field}"), value)
}

/// Loads the fixture with `tenure` added to its tenures.
fn more(tenure: Value) -> Result<(), String> {
    with_more("holdings.json", "/tenures", tenure)
}

/// A tenure `extra` of parcels held of any holder for ever, with `fields` added.
fn extra(fields: Value) -> Result<(), String> {
    let mut tenure = json!({
        "id": "extra",
        "objects": ["parcel"],
        "superior": {"kind": "any"},
        "term": {"kind": "heritable"},
    });
    for (key, value) in fields.as_object().unwrap() {
        tenure[key] = value.clone();
    }
    more(tenure)
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("holdings.json: tenures[extra].{field}: {message}"))
}

#[test]
fn a_dwelling_share_let_by_the_night_needs_a_tenure_by_the_night() {
    assert_eq!(
        tenure(9, "term", json!({"kind": "will"})),
        Err(
            "society.json: dwelling_shares[bed].by_night: no tenure by the night is open to \
             households"
                .to_owned()
        )
    );
}

#[test]
fn a_tenure_admits_a_household_by_every_status_of_its_head() {
    let mut files = fixture();
    let mut take = |file| files.remove(file).unwrap();
    let section: HoldingsSection = serde_json::from_value(take("holdings.json")).unwrap();
    let society: SocietySection = serde_json::from_value(take("society.json")).unwrap();
    let admits = |tenure: &str, held: [&str; 2]| {
        let held = held.map(|status| society.statuses.get(status).unwrap());
        let tenure = section.tenures.get(tenure).unwrap();
        tenure.admits_household(&held, &society)
    };
    assert!(admits("fief", ["free", "noble"]));
    assert!(!admits("fief", ["free", "commoner"]));
    assert!(admits("villeinage", ["serf", "commoner"]));
    // A slave holds no property, whatever else they are.
    assert!(admits("burgage", ["free", "commoner"]));
    assert!(!admits("burgage", ["slave", "commoner"]));
    // Only an actor holds in frankalmoign, and only a member of the village holds the reeve's land.
    assert!(!admits("frankalmoign", ["free", "cleric"]));
    assert!(!admits("reeve-land", ["free", "commoner"]));
}

#[test]
fn the_section_reads_and_writes_every_field() {
    let json = json!({
        "succession": [{"children": {"kind": "all"}, "no_heir": {"kind": "body"}}],
        "tenures": [
            {
                "id": "fief",
                "statuses": {"open": ["noble"]},
                "holders": [
                    {"kind": "household"},
                    {"kind": "actor", "actor_kinds": ["abbey"]},
                    {"kind": "actor"},
                    {"kind": "member", "actor_kind": "village"},
                ],
                "objects": [
                    "parcel", "dwelling", "rural-unit", "land", "facility", "office", "place",
                    "levy", "monopoly",
                ],
                "superior": {"kind": "joint", "superiors": [
                    {"actor_kind": "crown", "share": 500},
                    {"actor_kind": "abbey", "share": 500},
                ]},
                "term": {"kind": "years", "years": 9, "start": "michaelmas"},
                "keeps": {"share": 500, "tenure": "freehold"},
                "rights": {
                    "sell": {"switch": "charter", "values": {"granted": true}, "default": false},
                    "sublet": true,
                    "pledge": true,
                    "bequeath": true,
                    "surrender": true,
                    "seizable": true,
                    "divide": {"floor": {"kind": "frontage", "at_least": 4}},
                },
                "portion": {"fund": "chest", "goods": [{"good": "wheat", "quantity": 2000}]},
                "capital": {
                    "goods": [{"good": "ox", "quantity": 2, "allowed": 100}, {"good": "wheat", "quantity": 400_000}],
                    "shortfall": "holder",
                },
                "upkeep": "creditor",
                "levies": "superior",
                "forfeiture": {
                    "arrears": 3,
                    "disuse": 2,
                    "absence": {"years": 1, "substitute": true},
                    "act": {"switch": "charter", "values": ["none"]},
                },
                "regrant": {
                    "switch": "dearth",
                    "values": {"declared": {"kind": "taker", "years": 2}},
                    "default": {"kind": "let", "lowered": {"step": 100, "floor": 500}},
                },
            },
            {
                "id": "h",
                "objects": ["land"],
                "superior": {"kind": "any"},
                "term": {"kind": "lives", "lives": 1},
                "capital": {"goods": [{"good": "ox", "quantity": 2}], "shortfall": "superior"},
                "upkeep": "holder",
                "regrant": {"kind": "heir", "levy": "relief", "refused": 100},
            },
            {"id": "i", "objects": ["land"], "superior": {"kind": "any"}, "term": {"kind": "will"}, "regrant": {"kind": "heir"}},
            {"id": "j", "objects": ["land"], "superior": {"kind": "any"}, "term": {"kind": "will"}, "regrant": {"kind": "least"}},
            {"id": "k", "objects": ["land"], "superior": {"kind": "any"}, "term": {"kind": "will"}, "regrant": {"kind": "service"}},
            {"id": "l", "objects": ["land"], "superior": {"kind": "any"}, "term": {"kind": "will"}, "regrant": {"kind": "let"}},
            {"id": "m", "objects": ["land"], "superior": {"kind": "any"}, "term": {"kind": "will"}, "regrant": {"kind": "bid"}},
            {
                "id": "n",
                "objects": ["land"],
                "superior": {"kind": "any"},
                "term": {"kind": "will"},
                "regrant": {"kind": "kept", "by": {"kind": "service", "obligation": "week-work"}},
            },
            {
                "id": "o",
                "objects": ["land"],
                "superior": {"kind": "any"},
                "term": {"kind": "will"},
                "regrant": {"kind": "kept", "by": {"kind": "hire", "hire": "day-labour"}},
            },
            {
                "id": "p",
                "objects": ["land"],
                "superior": {"kind": "any"},
                "term": {"kind": "will"},
                "regrant": {"kind": "kept", "by": {"kind": "lessee", "tenure": "g"}},
            },
            {"id": "a", "objects": ["land"], "superior": {"kind": "none"}, "term": {"kind": "heritable"}},
            {"id": "b", "objects": ["land"], "superior": {"kind": "any"}, "term": {"kind": "lives", "lives": 3}},
            {"id": "c", "objects": ["land"], "superior": {"kind": "actor", "actor_kind": "lord"}, "term": {"kind": "will"}},
            {"id": "d", "objects": ["land"], "superior": {"kind": "any"}, "term": {"kind": "office", "office": "reeve"}},
            {"id": "e", "objects": ["land"], "superior": {"kind": "any"}, "term": {"kind": "service"}},
            {
                "id": "f",
                "objects": ["dwelling"],
                "superior": {"kind": "any"},
                "term": {"kind": "night"},
                "rights": {"divide": {"floor": {"kind": "area", "at_least": 10}}},
            },
            {
                "id": "g",
                "objects": ["land"],
                "superior": {"kind": "any"},
                "term": {"kind": "years", "years": 1},
                "rights": {"divide": {"floor": {"kind": "assessment", "at_least": 1}}},
            },
        ],
        "owner_kinds": [{"id": "owner-occupied"}, {"id": "landlord", "lets": true}],
    });
    let section: HoldingsSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    let fief = section.tenures.get("fief").unwrap();
    assert!(fief.admits_households());
    assert!(fief.holds(ObjectKind::Monopoly));
    assert!(fief.held_of(&Id::new("abbey").unwrap()));
    assert!(!fief.held_of(&Id::new("lord").unwrap()));
    let c = section.tenures.get("c").unwrap();
    assert!(c.held_of(&Id::new("lord").unwrap()));
    assert!(
        !section
            .tenures
            .get("a")
            .unwrap()
            .held_of(&Id::new("lord").unwrap())
    );
    assert_eq!(
        section
            .tenure(&Id::new("z").unwrap(), "tenure")
            .unwrap_err(),
        FieldError::new("tenure", "there is no tenure `z`")
    );
    // A section with no tenures and no kinds of owner is written with only its rules of
    // succession.
    assert_eq!(
        serde_json::to_value(HoldingsSection::default()).unwrap(),
        json!({"succession": []})
    );
    // Every kind of object is named as the ruleset writes it.
    for object in &fief.objects {
        assert_eq!(serde_json::to_value(object).unwrap(), json!(object.name()));
    }
}

#[test]
fn the_fixture_loads_and_needs_the_section() {
    let mut files = fixture();
    assert_eq!(load(&files), Ok(()));
    files.remove("holdings.json");
    assert_eq!(
        load(&files),
        Err("holdings.json: the file is missing".to_owned())
    );
}

#[test]
fn the_statuses_of_a_tenure_are_checked() {
    let statuses = |statuses: Value| extra(json!({"statuses": statuses}));
    assert_eq!(
        statuses(json!({"open": []})),
        failure("statuses.open", "it names no status")
    );
    assert_eq!(
        statuses(json!({"closed": ["serf", "serf"]})),
        failure("statuses.closed[1]", "`serf` is given twice")
    );
    assert_eq!(
        statuses(json!({"open": ["serf", "thrall"]})),
        failure("statuses.open[1]", "there is no status `thrall`")
    );
    assert_eq!(
        statuses(json!({"open": ["slave"]})),
        failure(
            "statuses.open[0]",
            "the holders of `slave` do not hold property"
        )
    );
    assert_eq!(statuses(json!({"closed": ["slave"]})), Ok(()));
    assert_eq!(
        extra(json!({"statuses": {"open": ["noble"]}, "holders": [{"kind": "actor"}]})),
        failure(
            "statuses",
            "households may not hold under the tenure, so no status opens or closes it"
        )
    );
    assert_eq!(
        extra(json!({
            "statuses": {"open": ["noble"]},
            "holders": [{"kind": "member", "actor_kind": "village"}],
        })),
        Ok(())
    );
}

#[test]
fn the_holders_of_a_tenure_are_checked() {
    let holders = |holders: Value| extra(json!({"holders": holders}));
    assert_eq!(
        holders(json!([{"kind": "household"}, {"kind": "household"}])),
        failure("holders[1]", "the kind of holder is given twice")
    );
    assert_eq!(
        holders(json!([{"kind": "actor"}, {"kind": "actor", "actor_kinds": ["crown"]}])),
        failure("holders[1]", "the kind of holder is given twice")
    );
    assert_eq!(
        holders(json!([{"kind": "actor", "actor_kinds": ["crown", "crown"]}])),
        failure("holders[0].actor_kinds[1]", "`crown` is given twice")
    );
    assert_eq!(
        holders(json!([{"kind": "actor", "actor_kinds": ["nowhere"]}])),
        failure(
            "holders[0].actor_kinds[0]",
            "there is no kind of actor `nowhere`"
        )
    );
    assert_eq!(
        holders(json!([{"kind": "member", "actor_kind": "crown"}])),
        failure(
            "holders[0].actor_kind",
            "the kind of actor `crown` has no members, so it is not a body"
        )
    );
    assert_eq!(
        holders(json!([
            {"kind": "member", "actor_kind": "village"},
            {"kind": "member", "actor_kind": "village"},
        ])),
        failure(
            "holders[1].actor_kind",
            "the members of `village` are given twice"
        )
    );
    assert_eq!(
        holders(json!([
            {"kind": "member", "actor_kind": "village"},
            {"kind": "member", "actor_kind": "ward"},
            {"kind": "actor"},
        ])),
        Ok(())
    );
    assert_eq!(
        holders(json!([{"kind": "household"}, {"kind": "member", "actor_kind": "village"}])),
        failure(
            "holders[1]",
            "households may hold under the tenure, and the members of a body are households"
        )
    );
}

#[test]
fn the_objects_of_a_tenure_are_checked() {
    assert_eq!(
        extra(json!({"objects": []})),
        failure("objects", "it holds no kind of object")
    );
    assert_eq!(
        extra(json!({"objects": ["parcel", "land", "parcel"]})),
        failure("objects[2]", "the kind of object is given twice")
    );
    assert_eq!(
        extra(json!({"objects": ["office"]})),
        failure(
            "objects",
            "no office is filled by holding under the tenure, so it holds no office"
        )
    );
}

#[test]
fn the_superior_of_a_tenure_is_checked() {
    let superior = |superior: Value| extra(json!({"superior": superior}));
    assert_eq!(
        superior(json!({"kind": "actor", "actor_kind": "nowhere"})),
        failure("superior.actor_kind", "there is no kind of actor `nowhere`")
    );
    assert_eq!(
        superior(json!({"kind": "actor", "actor_kind": "ward"})),
        Ok(())
    );
    assert_eq!(
        superior(json!({"kind": "actor", "actor_kind": "confraternity"})),
        failure(
            "superior.actor_kind",
            "the body `confraternity` has no head to regrant its holdings in hand"
        )
    );
    let joint = |superiors: Value| superior(json!({"kind": "joint", "superiors": superiors}));
    assert_eq!(
        joint(json!([{"actor_kind": "crown", "share": 1000}])),
        failure("superior.superiors", "joint superiors are at least two")
    );
    assert_eq!(
        joint(
            json!([{"actor_kind": "crown", "share": 500}, {"actor_kind": "crown", "share": 500}])
        ),
        failure("superior.superiors[1].actor_kind", "`crown` is given twice")
    );
    assert_eq!(
        joint(
            json!([{"actor_kind": "crown", "share": 500}, {"actor_kind": "guild", "share": 500}])
        ),
        failure(
            "superior.superiors[1].actor_kind",
            "the body `guild` has no head to regrant its holdings in hand"
        )
    );
    assert_eq!(
        joint(json!([{"actor_kind": "crown", "share": 0}, {"actor_kind": "abbey", "share": 1000}])),
        failure("superior.superiors[0].share", "a share is at least 1")
    );
    assert_eq!(
        joint(json!([{"actor_kind": "crown", "share": 1}, {"actor_kind": "abbey", "share": 1000}])),
        failure(
            "superior.superiors[1].share",
            "1000 is too large for a share of a joint superior, which is at most 999"
        )
    );
    assert_eq!(
        joint(
            json!([{"actor_kind": "crown", "share": 600}, {"actor_kind": "abbey", "share": 300}])
        ),
        failure("superior.superiors", "the shares come to 900, not 1000")
    );
    assert_eq!(
        joint(
            json!([{"actor_kind": "crown", "share": 600}, {"actor_kind": "commune", "share": 400}])
        ),
        Ok(())
    );
}

#[test]
fn the_term_of_a_tenure_is_checked() {
    let term = |term: Value| extra(json!({"term": term}));
    assert_eq!(
        term(json!({"kind": "lives", "lives": 0})),
        failure("term.lives", "a number of lives is at least 1")
    );
    assert_eq!(
        term(json!({"kind": "years", "years": 0})),
        failure("term.years", "a number of years is at least 1")
    );
    assert_eq!(
        term(json!({"kind": "years", "years": 3, "start": "lady-day"})),
        failure("term.start", "there is no mark `lady-day`")
    );
    assert_eq!(
        extra(json!({"superior": {"kind": "none"}, "term": {"kind": "will"}})),
        failure(
            "term",
            "the tenure is held of no one, so there is no superior at whose will it is held"
        )
    );
    assert_eq!(
        term(json!({"kind": "office", "office": "sheriff"})),
        failure("term.office", "there is no office `sheriff`")
    );
    assert_eq!(
        term(json!({"kind": "service"})),
        failure(
            "term",
            "no labour obligation arises from holdings of the tenure, so they owe no service"
        )
    );
    // Villeinage owes the service of a plough team. Held while it is done, it does not outlast
    // the holder, so it has no succession.
    let mut files = fixture();
    let villeinage = &mut files.get_mut("holdings.json").unwrap()["tenures"][3];
    villeinage["term"] = json!({"kind": "service"});
    villeinage.as_object_mut().unwrap().remove("succession");
    assert_eq!(load(&files), Ok(()));
    assert_eq!(
        term(json!({"kind": "night"})),
        failure(
            "term",
            "only a dwelling is held by the night, and the tenure holds other objects"
        )
    );
}

#[test]
fn what_the_holder_keeps_is_checked() {
    let keeps = |term: Value, keeps: Value| {
        extra(json!({"objects": ["land"], "term": term, "keeps": keeps}))
    };
    let years = json!({"kind": "years", "years": 5});
    let half = json!({"share": 500, "tenure": "freehold"});
    assert_eq!(keeps(years.clone(), half.clone()), Ok(()));
    assert_eq!(
        keeps(json!({"kind": "heritable"}), half.clone()),
        failure(
            "keeps",
            "a heritable term does not end, so there is no end at which to keep a share"
        )
    );
    assert_eq!(
        extra(json!({"objects": ["dwelling"], "term": {"kind": "night"}, "keeps": half})),
        failure(
            "keeps",
            "a lodging by the night leaves no share of the dwelling"
        )
    );
    assert_eq!(
        keeps(years.clone(), json!({"share": 0, "tenure": "freehold"})),
        failure("keeps.share", "a share is at least 1")
    );
    assert_eq!(
        keeps(years.clone(), json!({"share": 1001, "tenure": "freehold"})),
        failure(
            "keeps.share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        keeps(years.clone(), json!({"share": 500, "tenure": "extra"})),
        failure(
            "keeps.tenure",
            "the share is kept under another tenure than the one whose term ends"
        )
    );
    assert_eq!(
        keeps(years.clone(), json!({"share": 500, "tenure": "allod"})),
        failure("keeps.tenure", "there is no tenure `allod`")
    );
    assert_eq!(
        extra(json!({
            "objects": ["land", "facility"],
            "term": years,
            "keeps": {"share": 500, "tenure": "freehold"},
        })),
        failure(
            "keeps.tenure",
            "`freehold` holds no `facility`, so a share of one cannot be kept under it"
        )
    );
}

#[test]
fn the_rights_of_a_tenure_are_checked() {
    let rights = |rights: Value| extra(json!({"rights": rights}));
    assert_eq!(rights(json!({})), failure("rights", "it gives no right"));
    assert_eq!(
        rights(json!({"sell": {"switch": "tithe", "values": {"due": true}}})),
        failure("rights.sell.switch", "there is no switch `tithe`")
    );
    assert_eq!(
        extra(json!({"term": {"kind": "will"}, "rights": {"bequeath": true}})),
        failure(
            "rights.bequeath",
            "the term does not outlast the holder, so the holding cannot be left by will"
        )
    );
    assert_eq!(
        extra(json!({
            "term": {"kind": "lives", "lives": 1},
            "rights": {"bequeath": {"switch": "charter", "values": {"granted": true}, "default": false}},
        })),
        failure(
            "rights.bequeath.values.granted",
            "the term does not outlast the holder, so the holding cannot be left by will"
        )
    );
    assert_eq!(
        extra(json!({"term": {"kind": "lives", "lives": 3}, "rights": {"bequeath": true}})),
        Ok(())
    );
    assert_eq!(
        extra(json!({"term": {"kind": "will"}, "rights": {"bequeath": false, "surrender": true}})),
        Ok(())
    );
    assert_eq!(
        extra(json!({"superior": {"kind": "none"}, "rights": {"surrender": true}})),
        failure(
            "rights.surrender",
            "the tenure is held of no one, so there is no superior to give the holding up to"
        )
    );
    let floor = |objects: Value, floor: Value| {
        extra(json!({"objects": objects, "rights": {"divide": {"floor": floor}}}))
    };
    assert_eq!(
        floor(json!(["levy"]), json!({"kind": "area", "at_least": 10})),
        failure(
            "rights.divide.floor",
            "the tenure holds no object with an area"
        )
    );
    assert_eq!(
        floor(
            json!(["dwelling"]),
            json!({"kind": "frontage", "at_least": 4})
        ),
        failure(
            "rights.divide.floor",
            "the tenure holds no parcel, which alone has a frontage"
        )
    );
    assert_eq!(
        floor(
            json!(["levy"]),
            json!({"kind": "assessment", "at_least": 0})
        ),
        failure("rights.divide.floor.at_least", "a floor is at least 1")
    );
}

#[test]
fn the_portion_of_a_tenure_of_offices_is_checked() {
    let portion = |portion: Value| tenure(11, "portion", portion);
    let failure = |field: &str, message: &str| {
        Err(format!(
            "holdings.json: tenures[prebend].portion.{field}: {message}"
        ))
    };
    assert_eq!(
        portion(json!({"fund": "box", "goods": [{"good": "wheat", "quantity": 1}]})),
        failure("fund", "the kind of actor `church` has no fund `box`")
    );
    assert_eq!(
        portion(json!({"fund": "chapter-chest", "goods": []})),
        failure("goods", "it gives no good")
    );
    assert_eq!(
        portion(json!({"fund": "chapter-chest", "goods": [
            {"good": "wheat", "quantity": 1},
            {"good": "wheat", "quantity": 2},
        ]})),
        failure("goods[1].good", "`wheat` is given twice")
    );
    assert_eq!(
        portion(json!({"fund": "chapter-chest", "goods": [{"good": "manna", "quantity": 1}]})),
        failure("goods[0].good", "there is no good `manna`")
    );
    assert_eq!(
        portion(json!({"fund": "chapter-chest", "goods": [{"good": "well-water", "quantity": 1}]})),
        failure(
            "goods[0].good",
            "`well-water` is a flow good, which is not given from a stock"
        )
    );
    assert_eq!(
        portion(json!({"fund": "chapter-chest", "goods": [{"good": "wheat", "quantity": 0}]})),
        failure("goods[0].quantity", "a quantity is at least 1, not 0")
    );
    assert_eq!(
        extra(
            json!({"portion": {"fund": "chapter-chest", "goods": [{"good": "wheat", "quantity": 1}]}})
        ),
        Err(
            "holdings.json: tenures[extra].portion: the tenure holds no office, so no holder has \
             a share of one"
                .to_owned()
        )
    );
}

#[test]
fn a_kind_of_owner_that_lets_needs_a_tenure_held_of_any_holder() {
    let mut files = fixture();
    let holdings = files.get_mut("holdings.json").unwrap();
    holdings["tenures"] = json!([
        {"id": "freehold", "objects": ["parcel"], "superior": {"kind": "none"}, "term": {"kind": "heritable"}},
    ]);
    // The tenures that the other sections name are resolved after the section is checked.
    assert_eq!(
        load(&files),
        Err(
            "holdings.json: owner_kinds[private-landlord].lets: no tenure is held of any holder, \
             so no one can hold of a household that lets"
                .to_owned()
        )
    );
}

/// Loads the fixture with the field `field` of the item `id` of the list `list` in the file
/// `file` set to `value`.
fn set(file: &str, list: &str, id: &str, field: &str, value: Value) -> Result<(), String> {
    let mut files = fixture();
    let item = files.get_mut(file).unwrap()[list]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|item| item["id"] == id)
        .unwrap();
    item[field] = value;
    load(&files)
}

#[test]
fn the_tenures_of_society_are_resolved() {
    let test = |tenure: &str| {
        set(
            "society.json",
            "classes",
            "smallholder",
            "tests",
            json!([{"tenure": {"tenure": tenure}}]),
        )
    };
    assert_eq!(
        test("allod"),
        Err(
            "society.json: classes[smallholder].tests[0].tenure.tenure: there is no tenure `allod`"
                .to_owned()
        )
    );
    assert_eq!(
        test("frankalmoign"),
        Err(
            "society.json: classes[smallholder].tests[0].tenure.tenure: households may not hold \
             under `frankalmoign`, so no household holds under it to meet the test"
                .to_owned()
        )
    );
    // Derogation is given each grant in turn, so that ennoblement still names the knight's fee.
    let grant = |grant: &str| {
        set(
            "society.json",
            "transitions",
            "derogation",
            "grant",
            json!(grant),
        )
    };
    let failure = |message: &str| {
        Err(format!(
            "society.json: transitions[derogation].grant: {message}"
        ))
    };
    assert_eq!(grant("allod"), failure("there is no grant `allod`"));
    assert_eq!(
        grant("settlers-lots"),
        failure("`settlers-lots` is made at a foundation, so it is not made on this occasion")
    );
    assert_eq!(
        grant("reeves-acre"),
        failure("`reeves-acre` is made with an office, so it is not made on this occasion")
    );
    assert_eq!(
        grant("new-vineyard"),
        failure(
            "`new-vineyard` is made to whoever made the land, so it is not made on this occasion"
        )
    );
    assert_eq!(grant("veterans-lots"), Ok(()));
    assert_eq!(
        grant("knights-fee"),
        failure(
            "`fief` is not open to `commoner`, which the transition gives, so the person \
             granted `knights-fee` cannot hold it"
        )
    );
    let not_open = Err(
        "society.json: transitions[ennoblement].grant: `fief` is not open to `noble`, which the \
         transition gives, so the person granted `knights-fee` cannot hold it"
            .to_owned(),
    );
    assert_eq!(
        tenure(2, "statuses", json!({"open": ["commoner"]})),
        not_open
    );
    assert_eq!(
        tenure(2, "statuses", json!({"closed": ["noble"]})),
        not_open
    );
    // A list that names no status of the dimension of one the transition gives says nothing of
    // it.
    assert_eq!(tenure(2, "statuses", json!({"open": ["burgess"]})), Ok(()));
}

#[test]
fn the_tenures_of_work_are_resolved() {
    let attached = |tenure: &str| {
        with_more(
            "work.json",
            "/terms_of_hire",
            json!({
                "id": "glebe",
                "occupation": "servant",
                "period": {"kind": "term", "length": {"kind": "marks", "from": "michaelmas", "to": "michaelmas"}},
                "attached": {"kind": "holding", "tenure": tenure},
            }),
        )
    };
    assert_eq!(attached("lease"), Ok(()));
    assert_eq!(
        attached("allod"),
        Err(
            "work.json: terms_of_hire[glebe].attached.tenure: there is no tenure `allod`"
                .to_owned()
        )
    );
    assert_eq!(
        attached("frankalmoign"),
        Err(
            "work.json: terms_of_hire[glebe].attached.tenure: households may not hold under \
             `frankalmoign`, so no worker's household holds the income"
                .to_owned()
        )
    );
    // Villeinage's heir does its service, which then arises from no holding of it.
    let mut files = fixture();
    files.get_mut("holdings.json").unwrap()["tenures"][3]
        .as_object_mut()
        .unwrap()
        .remove("succession");
    let plough_team = files.get_mut("work.json").unwrap()["labour_obligations"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|item| item["id"] == "plough-team")
        .unwrap();
    plough_team["source"] = json!({"kind": "holding", "tenure": "allod"});
    assert_eq!(
        load(&files),
        Err(
            "work.json: labour_obligations[plough-team].source.tenure: there is no tenure `allod`"
                .to_owned()
        )
    );
    // A holding forfeit for days not served falls to a superior.
    let mut files = fixture();
    let villeinage = &mut files.get_mut("holdings.json").unwrap()["tenures"][3];
    villeinage["superior"] = json!({"kind": "none"});
    villeinage["rights"] = json!({"sell": true});
    assert_eq!(
        load(&files),
        Err(
            "work.json: labour_obligations[plough-team].source.tenure: `villeinage` is held of \
             no one, so a holding forfeit for days not served has no superior to fall to"
                .to_owned()
        )
    );
}

#[test]
fn the_tenures_of_actors_are_resolved() {
    // The reeve's land, regranted to the member with the least land, needs members who hold
    // land, so it is regranted otherwise here.
    let members = |tenure: &str| {
        let mut files = fixture();
        files.get_mut("holdings.json").unwrap()["tenures"][10]["regrant"] = json!({"kind": "let"});
        files.get_mut("actors.json").unwrap()["actors"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|kind| kind["id"] == "village")
            .unwrap()["members"] = json!({"kind": "holders", "tenure": tenure});
        load(&files)
    };
    let failure = |field: &str, message: &str| {
        Err(format!("actors.json: actors[village].{field}: {message}"))
    };
    assert_eq!(
        members("frankalmoign"),
        failure(
            "members.tenure",
            "households may not hold under `frankalmoign`, so it has no members"
        )
    );
    assert_eq!(
        members("burgage"),
        failure(
            "rules.joint.default",
            "the members hold under `burgage`, which is not held of any holder or of `village`, \
             so a forfeited holding cannot fall in hand to the body"
        )
    );
    assert_eq!(
        members("lodging"),
        failure(
            "rules.land.reallotment",
            "the members hold under `lodging`, which is not a tenure of land, so there is no \
             land to reallot"
        )
    );
    // A tenure held of the body, here jointly, takes a forfeited holding in hand.
    let mut files = fixture();
    files.get_mut("holdings.json").unwrap()["tenures"][3]["superior"] = json!({"kind": "joint", "superiors": [{"actor_kind": "lordship", "share": 500}, {"actor_kind": "village", "share": 500}]});
    assert_eq!(load(&files), Ok(()));
    // Membership of the village needs a holding in villeinage, which needs membership of a body.
    let closed = failure(
        "members.tenure",
        "only the members of bodies may hold under `villeinage`, and each way into those bodies \
         needs a holding under it first, so no household can become a member",
    );
    assert_eq!(
        tenure(
            3,
            "holders",
            json!([{"kind": "member", "actor_kind": "village"}])
        ),
        closed
    );
    assert_eq!(
        tenure(
            3,
            "holders",
            json!([{"kind": "member", "actor_kind": "ward"}])
        ),
        Ok(())
    );
    let mut files = fixture();
    files.get_mut("holdings.json").unwrap()["tenures"][3]["holders"] =
        json!([{"kind": "member", "actor_kind": "hamlet"}]);
    files.get_mut("holdings.json").unwrap()["tenures"][7]["holders"] =
        json!([{"kind": "member", "actor_kind": "village"}]);
    files.get_mut("actors.json").unwrap()["actors"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "hamlet", "members": {"kind": "holders", "tenure": "lease-to-plant"}}));
    assert_eq!(load(&files), closed);
    // Lands let on a tenure held of the body itself.
    assert_eq!(
        tenure(
            6,
            "superior",
            json!({"kind": "actor", "actor_kind": "village"})
        ),
        Ok(())
    );
    // The rent of houses is of another tenure, since no one is owed one under this.
    let mut files = fixture();
    files.get_mut("holdings.json").unwrap()["tenures"][6]["superior"] = json!({"kind": "none"});
    let levies = files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap();
    let rent = levies.iter_mut().find(|levy| levy["id"] == "house-rent");
    rent.unwrap()["base"]["tenure"] = json!("at-will");
    assert_eq!(
        load(&files),
        failure(
            "rules.land.lets.tenure",
            "`lease` is not held of any holder or of `village`, so the body cannot let land on it"
        )
    );
    assert_eq!(
        tenure(
            11,
            "superior",
            json!({"kind": "actor", "actor_kind": "crown"})
        ),
        Err(
            "actors.json: actors[church].funds[prebends].revenues[0].tenure: `prebend` is not \
             held of any holder or of `church`, so no dues or rents under it come to the fund"
                .to_owned()
        )
    );
    let office = |tenure: &str| {
        with_more(
            "actors.json",
            "/actors/4/offices",
            json!({
                "id": "chaplain",
                "number": {"kind": "actor", "count": 1},
                "filling": {"kind": "holding", "tenure": tenure},
                "term": {"kind": "life"},
            }),
        )
    };
    assert_eq!(office("prebend"), Ok(()));
    assert_eq!(
        office("lease"),
        Err(
            "actors.json: actors[church].offices[chaplain].filling.tenure: `lease` is not a \
             tenure of offices"
                .to_owned()
        )
    );
    assert_eq!(
        office("allod"),
        Err(
            "actors.json: actors[church].offices[chaplain].filling.tenure: there is no tenure \
             `allod`"
                .to_owned()
        )
    );
}

#[test]
fn the_capital_a_superior_supplies_is_checked() {
    let capital = |capital: Value| extra(json!({"capital": capital}));
    let oxen = json!({"goods": [{"good": "ox", "quantity": 2, "allowed": 100}]});
    assert_eq!(capital(oxen.clone()), Ok(()));
    assert_eq!(
        capital(json!({"goods": []})),
        failure("capital.goods", "it supplies no good")
    );
    assert_eq!(
        capital(json!({"goods": [{"good": "ox", "quantity": 2}, {"good": "ox", "quantity": 1}]})),
        failure("capital.goods[1].good", "`ox` is given twice")
    );
    assert_eq!(
        capital(json!({"goods": [{"good": "nowhere", "quantity": 2}]})),
        failure("capital.goods[0].good", "there is no good `nowhere`")
    );
    assert_eq!(
        capital(json!({"goods": [{"good": "well-water", "quantity": 2}]})),
        failure(
            "capital.goods[0].good",
            "`well-water` is a flow good, which is not supplied from a stock"
        )
    );
    assert_eq!(
        capital(json!({"goods": [{"good": "ox", "quantity": 0}]})),
        failure(
            "capital.goods[0].quantity",
            "a quantity is at least 1, not 0"
        )
    );
    assert_eq!(
        capital(json!({"goods": [{"good": "ox", "quantity": 2, "allowed": 0}]})),
        failure("capital.goods[0].allowed", "an allowance is at least 1")
    );
    assert_eq!(
        capital(json!({"goods": [{"good": "ox", "quantity": 2, "allowed": 1000}]})),
        failure(
            "capital.goods[0].allowed",
            "1000 is too large for an allowance in thousandths, which is at most 999"
        )
    );
    assert_eq!(
        capital(
            json!({"goods": [{"good": "ox", "quantity": 2, "allowed": 100}], "shortfall": "superior"})
        ),
        failure(
            "capital.goods[0].allowed",
            "the superior bears the shortfall, so an allowance changes nothing"
        )
    );
    assert_eq!(
        capital(json!({"goods": [{"good": "ox", "quantity": 2}], "shortfall": "superior"})),
        Ok(())
    );
    assert_eq!(
        extra(json!({"superior": {"kind": "none"}, "capital": oxen})),
        failure(
            "capital",
            "the tenure is held of no one, so no superior supplies capital"
        )
    );
    assert_eq!(
        extra(json!({
            "superior": {"kind": "joint", "superiors": [
                {"actor_kind": "crown", "share": 500},
                {"actor_kind": "lord", "share": 500},
            ]},
            "capital": oxen,
        })),
        failure(
            "capital",
            "the tenure is held of joint superiors, and no one of them supplies capital"
        )
    );
    assert_eq!(
        extra(json!({"objects": ["dwelling"], "term": {"kind": "night"}, "capital": oxen})),
        failure("capital", "a lodging by the night is supplied no capital")
    );
    // An actor supplies it from the fund that receives the dues and rents of the holdings.
    let held_of_lordship = json!({
        "id": "extra",
        "objects": ["land"],
        "superior": {"kind": "actor", "actor_kind": "lordship"},
        "term": {"kind": "years", "years": 6},
        "capital": oxen,
    });
    let mut files = fixture();
    files.get_mut("holdings.json").unwrap()["tenures"]
        .as_array_mut()
        .unwrap()
        .push(held_of_lordship);
    assert_eq!(
        load(&files),
        failure(
            "capital",
            "no fund of `lordship` receives the dues and rents of holdings under the tenure, so \
             none supplies the capital"
        )
    );
    files.get_mut("actors.json").unwrap()["actors"][2]["funds"][0]["revenues"]
        .as_array_mut()
        .unwrap()
        .push(json!({"kind": "holdings", "tenure": "extra"}));
    assert_eq!(load(&files), Ok(()));
}

#[test]
fn who_bears_the_upkeep_and_the_levies_is_checked() {
    assert_eq!(extra(json!({"upkeep": "superior"})), Ok(()));
    assert_eq!(
        extra(json!({"objects": ["levy"], "upkeep": "holder"})),
        failure(
            "upkeep",
            "the tenure holds no object that carries buildings"
        )
    );
    assert_eq!(
        extra(json!({"superior": {"kind": "none"}, "upkeep": "superior"})),
        failure(
            "upkeep",
            "the tenure is held of no one, so there is no superior to bear them"
        )
    );
    let never = "the holdings may never be pledged, so no creditor comes into possession";
    assert_eq!(
        extra(json!({"levies": "creditor"})),
        failure("levies", never)
    );
    assert_eq!(
        extra(json!({"levies": "creditor", "rights": {"seizable": false, "sublet": true}})),
        failure("levies", never)
    );
    assert_eq!(
        extra(json!({
            "levies": "creditor",
            "rights": {"pledge": {"switch": "charter", "values": {"granted": true}, "default": false}},
        })),
        Ok(())
    );
    assert_eq!(
        extra(json!({
            "levies": "creditor",
            "rights": {"pledge": {"switch": "charter", "values": {"granted": false}, "default": true}},
        })),
        Ok(())
    );
    // A creditor that seizes a holding holds it, and is not in possession of the debtor's.
    assert_eq!(
        extra(json!({"upkeep": "creditor", "rights": {"seizable": true}})),
        failure("upkeep", never)
    );
}

#[test]
fn the_forfeiture_of_a_holding_is_checked() {
    let forfeiture = |forfeiture: Value| extra(json!({"forfeiture": forfeiture}));
    assert_eq!(
        forfeiture(json!({
            "arrears": 3,
            "disuse": 2,
            "absence": {"years": 1, "substitute": true},
            "act": {"switch": "charter", "values": ["none"]},
        })),
        Ok(())
    );
    assert_eq!(
        forfeiture(json!({})),
        failure("forfeiture", "it gives no condition")
    );
    assert_eq!(
        forfeiture(json!({"arrears": 0})),
        failure("forfeiture.arrears", "a number of terms is at least 1")
    );
    assert_eq!(
        forfeiture(json!({"disuse": 0})),
        failure("forfeiture.disuse", "a number of years is at least 1")
    );
    assert_eq!(
        forfeiture(json!({"absence": {"years": 0}})),
        failure(
            "forfeiture.absence.years",
            "a number of years is at least 1"
        )
    );
    assert_eq!(
        forfeiture(json!({"act": {"switch": "charter", "values": ["none", "granted"]}})),
        failure(
            "forfeiture.act.values",
            "it names every value of the switch `charter`, so it always holds"
        )
    );
    assert_eq!(
        extra(json!({
            "term": {"kind": "will"},
            "forfeiture": {"act": {"switch": "charter", "values": ["none"]}},
        })),
        failure(
            "forfeiture.act",
            "the tenure is held at the superior's will, so it may take the holding back at any \
             time"
        )
    );
    assert_eq!(
        extra(json!({"superior": {"kind": "none"}, "forfeiture": {"arrears": 3}})),
        failure(
            "forfeiture",
            "the tenure is held of no one, so a forfeit holding has no superior to fall to"
        )
    );
}

#[test]
fn the_regrant_rule_is_checked() {
    let regrant = |rule: Value| extra(json!({"regrant": rule}));
    let for_years =
        |rule: Value| extra(json!({"term": {"kind": "years", "years": 9}, "regrant": rule}));
    assert_eq!(
        extra(json!({"superior": {"kind": "none"}, "regrant": {"kind": "bid"}})),
        failure(
            "regrant",
            "the tenure is held of no one, so no holding under it falls in hand"
        )
    );
    // To the heir.
    assert_eq!(
        for_years(json!({"kind": "heir", "levy": "heriot", "refused": 100})),
        Ok(())
    );
    assert_eq!(
        regrant(json!({"kind": "heir"})),
        failure(
            "regrant",
            "a heritable holding passes to the heir without a regrant"
        )
    );
    assert_eq!(
        for_years(json!({"kind": "heir", "refused": 0})),
        failure("regrant.refused", "a share refused is at least 1")
    );
    assert_eq!(
        for_years(json!({"kind": "heir", "refused": 1000})),
        failure(
            "regrant.refused",
            "1000 is too large for a share refused, which is at most 999"
        )
    );
    // A switched rule is checked under each value.
    assert_eq!(
        regrant(json!({
            "switch": "dearth",
            "values": {"declared": {"kind": "heir"}},
            "default": {"kind": "let"},
        })),
        failure(
            "regrant.values.declared",
            "a heritable holding passes to the heir without a regrant"
        )
    );
    assert_eq!(
        regrant(json!({"switch": "dearth", "values": {"declared": {"kind": "taker", "years": 2}}})),
        failure(
            "regrant.values",
            "there is no value for `normal` of the switch `dearth`, and no default"
        )
    );
    // To the member with the least land.
    assert_eq!(
        regrant(json!({"kind": "least"})),
        failure(
            "regrant",
            "the tenure is not held of a body of holders, so there is no member with the least \
             land"
        )
    );
    assert_eq!(
        set(
            "holdings.json",
            "tenures",
            "reeve-land",
            "regrant",
            json!({"kind": "least"})
        ),
        Ok(())
    );
    let of_village = |holders: Value| {
        extra(json!({
            "holders": holders,
            "superior": {"kind": "actor", "actor_kind": "village"},
            "regrant": {"kind": "least"},
        }))
    };
    assert_eq!(
        of_village(json!([{"kind": "member", "actor_kind": "village"}])),
        Ok(())
    );
    assert_eq!(
        of_village(json!([{"kind": "actor"}])),
        failure(
            "regrant",
            "the members of `village` may not hold under the tenure, so it cannot be regranted \
             to one"
        )
    );
    assert_eq!(
        of_village(json!([{"kind": "member", "actor_kind": "church"}])),
        failure(
            "regrant",
            "the members of `village` may not hold under the tenure, so it cannot be regranted \
             to one"
        )
    );
    // The members' land is what is measured.
    let mut files = fixture();
    files.get_mut("actors.json").unwrap()["actors"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|kind| kind["id"] == "village")
        .unwrap()["members"] = json!({"kind": "holders", "tenure": "burgage"});
    assert_eq!(
        load(&files),
        Err(
            "holdings.json: tenures[reeve-land].regrant: the members of `village` hold under \
             `burgage`, which is not a tenure of land, so no member has the least land"
                .to_owned()
        )
    );
    // To one who will do the service.
    assert_eq!(
        regrant(json!({"kind": "service"})),
        failure(
            "regrant",
            "no labour obligation arises from holdings of the tenure, so there is no service to \
             do"
        )
    );
    assert_eq!(
        set(
            "holdings.json",
            "tenures",
            "villeinage",
            "regrant",
            json!({"kind": "service"})
        ),
        Ok(())
    );
    // Let at its dues, lowered while it stays vacant.
    assert_eq!(
        regrant(json!({"kind": "let", "lowered": {"step": 1000, "floor": 0}})),
        Ok(())
    );
    assert_eq!(
        regrant(json!({"kind": "let", "lowered": {"step": 0, "floor": 500}})),
        failure("regrant.lowered.step", "a step is at least 1")
    );
    assert_eq!(
        regrant(json!({"kind": "let", "lowered": {"step": 1001, "floor": 500}})),
        failure(
            "regrant.lowered.step",
            "1001 is too large for a step in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        regrant(json!({"kind": "let", "lowered": {"step": 100, "floor": 1000}})),
        failure(
            "regrant.lowered.floor",
            "1000 is too large for a floor in thousandths, which is at most 999"
        )
    );
    // To the highest bidder, or to any taker.
    assert_eq!(for_years(json!({"kind": "bid"})), Ok(()));
    assert_eq!(
        regrant(json!({"kind": "bid"})),
        failure(
            "regrant",
            "only a holding for years or for lives is let to a bidder for a term"
        )
    );
    assert_eq!(
        regrant(json!({"kind": "taker", "years": 0})),
        failure("regrant.years", "a number of years is at least 1")
    );
}

#[test]
fn a_holding_kept_in_hand_is_worked() {
    let kept = |by: Value| extra(json!({"regrant": {"kind": "kept", "by": by}}));
    // By service owed to the superior on its holdings in hand.
    assert_eq!(
        kept(json!({"kind": "service", "obligation": "plough-team"})),
        Ok(())
    );
    assert_eq!(
        kept(json!({"kind": "service", "obligation": "nowhere"})),
        failure(
            "regrant.by.obligation",
            "there is no labour obligation `nowhere`"
        )
    );
    assert_eq!(
        kept(json!({"kind": "service", "obligation": "host"})),
        failure(
            "regrant.by.obligation",
            "`host` is not used on holdings worked in hand"
        )
    );
    let held_of = |actor_kind: &str| {
        extra(json!({
            "superior": {"kind": "actor", "actor_kind": actor_kind},
            "regrant": {"kind": "kept", "by": {"kind": "service", "obligation": "plough-team"}},
        }))
    };
    assert_eq!(held_of("abbey"), Ok(()));
    assert_eq!(
        held_of("lord"),
        failure(
            "regrant.by.obligation",
            "`plough-team` is not owed to the superior, which keeps the holding in hand"
        )
    );
    // By hire.
    assert_eq!(
        kept(json!({"kind": "hire", "hire": "baker-by-the-day"})),
        Ok(())
    );
    assert_eq!(
        kept(json!({"kind": "hire", "hire": "nowhere"})),
        failure("regrant.by.hire", "there is no term of hire `nowhere`")
    );
    let mut files = fixture();
    files.get_mut("work.json").unwrap()["terms_of_hire"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id": "retainer",
            "occupation": "soldier",
            "period": {"kind": "retained", "length": {"kind": "years", "years": 1}},
        }));
    files.get_mut("holdings.json").unwrap()["tenures"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id": "extra",
            "objects": ["parcel"],
            "superior": {"kind": "any"},
            "term": {"kind": "heritable"},
            "regrant": {"kind": "kept", "by": {"kind": "hire", "hire": "retainer"}},
        }));
    assert_eq!(
        load(&files),
        failure(
            "regrant.by.hire",
            "`retainer` is retained, so its workers are called only on summons"
        )
    );
    // By a lessee.
    assert_eq!(kept(json!({"kind": "lessee", "tenure": "lease"})), Ok(()));
    assert_eq!(
        kept(json!({"kind": "lessee", "tenure": "extra"})),
        failure(
            "regrant.by.tenure",
            "the lessee holds under another tenure than the one kept in hand"
        )
    );
    assert_eq!(
        kept(json!({"kind": "lessee", "tenure": "nowhere"})),
        failure("regrant.by.tenure", "there is no tenure `nowhere`")
    );
    assert_eq!(
        kept(json!({"kind": "lessee", "tenure": "lodging"})),
        failure(
            "regrant.by.tenure",
            "`lodging` holds no `parcel`, so a lessee cannot hold one under it"
        )
    );
    // A holding held of any holder may be in the hand of the commune.
    assert_eq!(kept(json!({"kind": "lessee", "tenure": "burgage"})), Ok(()));
    let not_of_superior = |lessee: &str| {
        failure(
            "regrant.by.tenure",
            &format!(
                "`{lessee}` is not held of any holder or of the superior, which keeps the holding \
                 in hand"
            ),
        )
    };
    assert_eq!(
        kept(json!({"kind": "lessee", "tenure": "freehold"})),
        not_of_superior("freehold")
    );
    let held_of = |actor_kind: &str| {
        extra(json!({
            "superior": {"kind": "actor", "actor_kind": actor_kind},
            "regrant": {"kind": "kept", "by": {"kind": "lessee", "tenure": "burgage"}},
        }))
    };
    assert_eq!(held_of("commune"), Ok(()));
    assert_eq!(held_of("lord"), not_of_superior("burgage"));
}
