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
fn the_section_reads_and_writes_every_field() {
    let json = json!({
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
            .tenure(&Id::new("h").unwrap(), "tenure")
            .unwrap_err(),
        FieldError::new("tenure", "there is no tenure `h`")
    );
    // A section with no tenures and no kinds of owner is written as an empty object.
    assert_eq!(
        serde_json::to_value(HoldingsSection::default()).unwrap(),
        json!({})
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
    // Villeinage owes the service of a plough team.
    assert_eq!(tenure(3, "term", json!({"kind": "service"})), Ok(()));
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
    let grant = |tenure: &str| {
        set(
            "society.json",
            "transitions",
            "ennoblement",
            "land",
            json!({"actor": "crown", "land": "arable", "area": 400000, "tenure": tenure}),
        )
    };
    let failure = |message: &str| {
        Err(format!(
            "society.json: transitions[ennoblement].land.tenure: {message}"
        ))
    };
    assert_eq!(grant("allod"), failure("there is no tenure `allod`"));
    assert_eq!(
        grant("frankalmoign"),
        failure(
            "households may not hold under `frankalmoign`, so no one granted land with the \
             transition holds it"
        )
    );
    assert_eq!(
        grant("burgage"),
        failure("`burgage` is not a tenure of land, so no land is granted under it")
    );
    assert_eq!(
        grant("censive"),
        failure("`censive` is held of another than `crown`, which grants the land from its own")
    );
    assert_eq!(grant("freehold"), Ok(()));
    assert_eq!(grant("lease"), Ok(()));
    assert_eq!(
        tenure(2, "statuses", json!({"open": ["commoner"]})),
        failure(
            "`fief` is not open to `noble`, which the transition gives, so the person granted the land cannot hold it"
        )
    );
    assert_eq!(
        tenure(2, "statuses", json!({"closed": ["noble"]})),
        failure(
            "`fief` is not open to `noble`, which the transition gives, so the person granted the land cannot hold it"
        )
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
    assert_eq!(
        set(
            "work.json",
            "labour_obligations",
            "plough-team",
            "source",
            json!({"kind": "holding", "tenure": "allod"}),
        ),
        Err(
            "work.json: labour_obligations[plough-team].source.tenure: there is no tenure `allod`"
                .to_owned()
        )
    );
}

#[test]
fn the_tenures_of_actors_are_resolved() {
    let members = |tenure: &str| {
        set(
            "actors.json",
            "actors",
            "village",
            "members",
            json!({"kind": "holders", "tenure": tenure}),
        )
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
            "rules.land.reallotment",
            "the members hold under `burgage`, which is not a tenure of land, so there is no \
             land to reallot"
        )
    );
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
    assert_eq!(
        tenure(6, "superior", json!({"kind": "none"})),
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
