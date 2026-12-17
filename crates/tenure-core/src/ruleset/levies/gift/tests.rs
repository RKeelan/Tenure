use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with, with_more};
use crate::ruleset::levies::LeviesSection;

/// The fixture's files with `fields` merged into its gift `id`, a field whose value is null
/// removed.
fn merged(id: &str, fields: &Value) -> BTreeMap<String, Value> {
    let mut files = fixture();
    merge(&mut files, id, fields);
    files
}

/// Merges `fields` into the gift `id` of `files`, a field whose value is null removed.
fn merge(files: &mut BTreeMap<String, Value>, id: &str, fields: &Value) {
    let gift = files.get_mut("levies.json").unwrap()["gifts"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|gift| gift["id"] == id)
        .unwrap();
    for (key, value) in fields.as_object().unwrap() {
        if value.is_null() {
            gift.as_object_mut().unwrap().remove(key);
        } else {
            gift[key] = value.clone();
        }
    }
}

/// The fixture's files without the gift `id`.
fn without(id: &str) -> BTreeMap<String, Value> {
    let mut files = fixture();
    files.get_mut("levies.json").unwrap()["gifts"]
        .as_array_mut()
        .unwrap()
        .retain(|gift| gift["id"] != id);
    files
}

/// Loads the fixture with `fields` merged into its gift `id`.
fn gift(id: &str, fields: Value) -> Result<(), String> {
    load(&merged(id, &fields))
}

fn failure(id: &str, field: &str, message: &str) -> Result<(), String> {
    Err(format!("levies.json: gifts[{id}].{field}: {message}"))
}

#[test]
fn a_gift_reads_and_writes_every_field() {
    let json = json!({"gifts": [
        {
            "id": "lamp",
            "kind": {"kind": "offering", "good": "oil", "used": 1000},
            "occasion": {"kind": "mark", "mark": "dedication"},
            "classes": ["citizens"],
            "recipient": {"kind": "outside"},
            "amount": {"kind": "income", "share": 5},
        },
        {
            "id": "stips",
            "kind": {"kind": "alms"},
            "recipient": {"kind": "body", "actor_kind": "temple", "into": {"kind": "fund", "fund": "treasure"}},
            "amount": {"kind": "rung"},
        },
        {
            "id": "obit",
            "kind": {"kind": "rite", "rite": "memorial"},
            "occasion": {"kind": "birth"},
            "recipient": {"kind": "body", "actor_kind": "temple", "into": {"kind": "institution", "institution": "priests"}},
            "amount": {"kind": "income", "share": 1},
        },
        {
            "id": "foundation",
            "kind": {
                "kind": "endowment",
                "purpose": {"kind": "works", "building_type": "aqueduct"},
                "restriction": {"kind": "term", "years": 5, "building_type": "aqueduct"},
                "holding": true,
            },
            "occasion": {"kind": "death"},
            "recipient": {"kind": "shares", "shares": [
                {"actor_kind": "city", "share": 1000},
            ]},
            "amount": {"kind": "estate"},
        },
        {
            "id": "games",
            "kind": {"kind": "benefaction", "pays_for": {"kind": "measure", "on": {"switch": "dearth", "values": ["declared"]}}},
            "occasion": {"kind": "office", "office": "aedile"},
            "recipient": {"kind": "body", "actor_kind": "city", "into": {"kind": "offices", "offices": [
                {"office": "aedile", "share": 1000},
            ]}},
            "amount": {"kind": "income", "share": 100},
        },
        {
            "id": "epulum",
            "kind": {"kind": "feast", "goods": ["wine"], "status": "patron"},
            "occasion": {"kind": "marriage"},
            "recipient": {"kind": "classes", "classes": ["plebs"]},
            "amount": {"kind": "income", "share": 10},
        },
        {
            "id": "plate",
            "kind": {"kind": "lasting", "good": "plate"},
            "occasion": {"kind": "vow", "rate": 1},
            "recipient": {"kind": "body", "actor_kind": "temple", "into": {"kind": "fund", "fund": "treasure"}},
            "amount": {"kind": "income", "share": 1},
        },
    ]});
    let section: LeviesSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    let get = |id: &str| section.gifts.get(id).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    assert!(get("foundation").of_free_part());
    assert!(!get("stips").of_free_part());
    assert!(get("lamp").given_by(&id("citizens")));
    assert!(!get("lamp").given_by(&id("plebs")));
    assert!(get("stips").given_by(&id("plebs")));
    assert!(get("stips").paid_into(&id("temple"), &id("treasure")));
    assert!(!get("stips").paid_into(&id("city"), &id("treasure")));
    assert!(!get("obit").paid_into(&id("temple"), &id("treasure")));
    assert!(!get("foundation").paid_into(&id("city"), &id("treasure")));
    assert!(!get("lamp").paid_into(&id("temple"), &id("treasure")));
    assert!(get("lamp").to_households_or_outside());
    assert!(get("epulum").to_households_or_outside());
    assert!(!get("stips").to_households_or_outside());
    let benefits = [
        json!({"kind": "work", "building_type": "temple"}),
        json!({"kind": "mark", "mark": "games"}),
    ];
    for benefit in benefits {
        let read: Benefit = serde_json::from_value(benefit.clone()).unwrap();
        assert_eq!(serde_json::to_value(read).unwrap(), benefit);
    }
    for purpose in [
        json!({"kind": "office", "office": "priest"}),
        json!({"kind": "institution", "institution": "priests"}),
        json!({"kind": "mark", "mark": "dedication"}),
    ] {
        let read: EndowmentPurpose = serde_json::from_value(purpose.clone()).unwrap();
        assert_eq!(serde_json::to_value(read).unwrap(), purpose);
    }
    let rite: Rite = serde_json::from_value(json!("funeral")).unwrap();
    assert_eq!(rite, Rite::Funeral);
}

#[test]
fn what_is_given_is_checked() {
    let offering = |kind: Value| gift("guild-candle", json!({"kind": kind}));
    let refused = |field: &str, message: &str| failure("guild-candle", field, message);
    assert_eq!(
        offering(json!({"kind": "offering", "good": "nowhere", "used": 500})),
        refused("kind.good", "there is no good `nowhere`")
    );
    assert_eq!(
        offering(json!({"kind": "offering", "good": "well-water", "used": 500})),
        refused(
            "kind.good",
            "`well-water` is a flow good, which is used where it is drawn"
        )
    );
    assert_eq!(
        offering(json!({"kind": "offering", "good": "silver", "used": 500})),
        refused("kind.good", "`silver` is the money good, which alms give")
    );
    assert_eq!(
        offering(json!({"kind": "offering", "good": "wine", "used": 0})),
        refused("kind.used", "a share is at least 1")
    );
    assert_eq!(
        offering(json!({"kind": "offering", "good": "wine", "used": 1001})),
        refused(
            "kind.used",
            "1001 is too large for a share, which is at most 1000"
        )
    );
    assert_eq!(
        offering(json!({"kind": "lasting", "good": "well-water"})),
        refused(
            "kind.good",
            "`well-water` is a flow good, which is used where it is drawn"
        )
    );
    assert_eq!(offering(json!({"kind": "lasting", "good": "wine"})), Ok(()));
    let chantry = |kind: Value| gift("chantry", json!({"kind": kind}));
    let refused = |field: &str, message: &str| failure("chantry", field, message);
    assert_eq!(
        chantry(json!({
            "kind": "endowment",
            "purpose": {"kind": "mark", "mark": "nowhere"},
            "restriction": {"kind": "fixed"},
        })),
        refused("kind.purpose.mark", "there is no mark `nowhere`")
    );
    assert_eq!(
        chantry(json!({
            "kind": "endowment",
            "purpose": {"kind": "works", "building_type": "chapel"},
            "restriction": {"kind": "term", "years": 0, "building_type": "chapel"},
        })),
        refused("kind.restriction.years", "a number of years is at least 1")
    );
    let bridge = |pays_for: Value| {
        gift(
            "bridge-work",
            json!({"kind": {"kind": "benefaction", "pays_for": pays_for}}),
        )
    };
    let refused = |field: &str, message: &str| failure("bridge-work", field, message);
    assert_eq!(
        bridge(json!({"kind": "mark", "mark": "nowhere"})),
        refused("kind.pays_for.mark", "there is no mark `nowhere`")
    );
    assert_eq!(
        bridge(json!({"kind": "mark", "mark": "michaelmas"})),
        Ok(())
    );
    assert!(
        bridge(json!({"kind": "measure", "on": {"switch": "nowhere", "values": ["x"]}}))
            .unwrap_err()
            .starts_with("levies.json: gifts[bridge-work].kind.pays_for.on.switch: ")
    );
    assert_eq!(
        bridge(json!({"kind": "measure", "on": {"switch": "dearth", "values": ["declared"]}})),
        Ok(())
    );
    let feast = |goods: Value, status: Value| {
        gift(
            "warden-feast",
            json!({"kind": {"kind": "feast", "goods": goods, "status": status}}),
        )
    };
    let refused = |field: &str, message: &str| failure("warden-feast", field, message);
    assert_eq!(
        feast(json!([]), json!("burgess")),
        refused("kind.goods", "the feast buys no goods")
    );
    assert_eq!(
        feast(json!(["wine", "wine"]), json!("burgess")),
        refused("kind.goods[1]", "`wine` is given twice")
    );
    assert_eq!(
        feast(json!(["wine", "nowhere"]), json!("burgess")),
        refused("kind.goods[1]", "there is no good `nowhere`")
    );
    assert_eq!(
        feast(json!(["wine"]), json!("nowhere")),
        refused("kind.status", "there is no status `nowhere`")
    );
}

#[test]
fn the_occasion_and_the_classes_are_checked() {
    let refused = |field: &str, message: &str| failure("bridge-work", field, message);
    let occasion = |occasion: Value| gift("bridge-work", json!({"occasion": occasion}));
    assert_eq!(
        occasion(json!({"kind": "mark", "mark": "nowhere"})),
        refused("occasion.mark", "there is no mark `nowhere`")
    );
    assert_eq!(
        occasion(json!({"kind": "office", "office": "nowhere"})),
        refused("occasion.office", "there is no office `nowhere`")
    );
    assert_eq!(
        occasion(json!({"kind": "vow", "rate": 0})),
        refused("occasion.rate", "a rate is at least 1")
    );
    assert_eq!(
        occasion(json!({"kind": "vow", "rate": 1000})),
        refused(
            "occasion.rate",
            "1000 is too large for a rate, which is at most 999"
        )
    );
    for occasion in [json!({"kind": "birth"}), json!({"kind": "marriage"})] {
        assert_eq!(gift("bridge-work", json!({"occasion": occasion})), Ok(()));
    }
    assert_eq!(gift("bridge-work", json!({"occasion": null})), Ok(()));
    let classes = |classes: Value| gift("bridge-work", json!({"classes": classes}));
    assert_eq!(
        classes(json!(["notable", "notable"])),
        refused("classes[1]", "`notable` is given twice")
    );
    assert_eq!(
        classes(json!(["nowhere"])),
        refused("classes[0]", "there is no class `nowhere`")
    );
    assert_eq!(
        gift("alms", json!({"classes": ["great"]})),
        failure(
            "alms",
            "classes",
            "the gift is given at rungs of ladders of wants, so the classes whose ladders name it \
             give it"
        )
    );
}

#[test]
fn a_feast_and_a_gift_to_the_outside_world_are_checked() {
    let recipient = |id: &str, recipient: Value| gift(id, json!({"recipient": recipient}));
    assert_eq!(
        recipient(
            "funeral",
            json!({"kind": "classes", "classes": ["artisan"]})
        ),
        failure(
            "funeral",
            "recipient.kind",
            "only a feast is given to households of named classes, as its guests"
        )
    );
    let refused = |field: &str, message: &str| failure("warden-feast", field, message);
    assert_eq!(
        recipient("warden-feast", json!({"kind": "outside"})),
        refused(
            "recipient.kind",
            "a feast is given to its guests, the households of named classes"
        )
    );
    assert_eq!(
        recipient("warden-feast", json!({"kind": "classes", "classes": []})),
        refused("recipient.classes", "it gives no class")
    );
    assert_eq!(
        recipient(
            "warden-feast",
            json!({"kind": "classes", "classes": ["artisan", "artisan"]})
        ),
        refused("recipient.classes[1]", "`artisan` is given twice")
    );
    assert_eq!(
        recipient(
            "warden-feast",
            json!({"kind": "classes", "classes": ["nowhere"]})
        ),
        refused("recipient.classes[0]", "there is no class `nowhere`")
    );
    assert_eq!(recipient("funeral", json!({"kind": "outside"})), Ok(()));
    assert_eq!(
        recipient("bridge-work", json!({"kind": "outside"})),
        failure(
            "bridge-work",
            "recipient.kind",
            "only offerings, alms and payments for rites go to the outside world"
        )
    );
}

#[test]
fn what_an_actor_does_with_a_gift_is_checked() {
    let into = |id: &str, actor_kind: &str, into: Value| {
        gift(
            id,
            json!({"recipient": {"kind": "body", "actor_kind": actor_kind, "into": into}}),
        )
    };
    let refused = |field: &str, message: &str| failure("funeral", field, message);
    assert_eq!(
        gift(
            "funeral",
            json!({"recipient": {"kind": "body", "actor_kind": "nowhere"}})
        ),
        refused(
            "recipient.actor_kind",
            "there is no kind of actor `nowhere`"
        )
    );
    assert_eq!(
        gift(
            "funeral",
            json!({"recipient": {"kind": "body", "actor_kind": "church"}})
        ),
        refused(
            "recipient.into",
            "nothing says what the recipient does with the gift"
        )
    );
    assert_eq!(
        into(
            "funeral",
            "church",
            json!({"kind": "fund", "fund": "nowhere"})
        ),
        refused("recipient.into.fund", "`church` has no fund `nowhere`")
    );
    assert_eq!(
        into(
            "funeral",
            "church",
            json!({"kind": "fund", "fund": "prebends"})
        ),
        refused(
            "recipient.into.fund",
            "`prebends` has no `gifts` revenue, so no gift is paid into it"
        )
    );
    assert_eq!(
        into(
            "funeral",
            "church",
            json!({"kind": "institution", "institution": "nowhere"})
        ),
        refused(
            "recipient.into.institution",
            "there is no kind of institutional household `nowhere`"
        )
    );
    assert_eq!(
        into(
            "funeral",
            "church",
            json!({"kind": "institution", "institution": "hotel-dieu"})
        ),
        refused(
            "recipient.into.institution",
            "`hotel-dieu` is not kept by `church`"
        )
    );
    assert_eq!(
        into(
            "funeral",
            "church",
            json!({"kind": "institution", "institution": "chapter"})
        ),
        Ok(())
    );
    let offices = |offices: Value| {
        into(
            "funeral",
            "church",
            json!({"kind": "offices", "offices": offices}),
        )
    };
    assert_eq!(
        offices(json!([])),
        refused("recipient.into.offices", "it gives no office")
    );
    assert_eq!(
        offices(json!([{"office": "mayor", "share": 1000}])),
        refused(
            "recipient.into.offices[0].office",
            "`church` has no office `mayor`"
        )
    );
    assert_eq!(
        offices(json!([{"office": "canon", "share": 500}, {"office": "canon", "share": 500}])),
        refused(
            "recipient.into.offices[1].office",
            "`canon` is already given a share"
        )
    );
    assert_eq!(
        offices(json!([{"office": "canon", "share": 0}])),
        refused("recipient.into.offices[0].share", "a share is at least 1")
    );
    assert_eq!(
        offices(json!([{"office": "canon", "share": 500}])),
        refused(
            "recipient.into.offices",
            "the shares come to 500 thousandths, and they divide the whole"
        )
    );
    assert_eq!(
        gift(
            "guild-candle",
            json!({
                "kind": {"kind": "lasting", "good": "wine"},
                "recipient": {"kind": "body", "actor_kind": "commune", "into": {"kind": "institution", "institution": "hotel-dieu"}},
            })
        ),
        failure(
            "guild-candle",
            "recipient.into.kind",
            "a lasting gift is held and never spent, so it is paid into a fund"
        )
    );
}

#[test]
fn an_endowment_founds_a_fund_of_its_own_for_a_purpose_of_its_recipient() {
    let refused = |field: &str, message: &str| failure("chantry", field, message);
    assert_eq!(
        gift(
            "chantry",
            json!({"recipient": {"kind": "body", "actor_kind": "church", "into": {"kind": "fund", "fund": "chapter-chest"}}})
        ),
        refused(
            "recipient.into",
            "an endowment founds or adds to a restricted fund of its own, so it names no use"
        )
    );
    let purpose = |purpose: Value| {
        gift(
            "chantry",
            json!({"kind": {"kind": "endowment", "purpose": purpose, "restriction": {"kind": "fixed"}}}),
        )
    };
    assert_eq!(
        purpose(json!({"kind": "office", "office": "mayor"})),
        refused("kind.purpose.office", "`church` has no office `mayor`")
    );
    assert_eq!(
        purpose(json!({"kind": "institution", "institution": "hotel-dieu"})),
        refused(
            "kind.purpose.institution",
            "`hotel-dieu` is not kept by `church`"
        )
    );
    assert_eq!(
        purpose(json!({"kind": "institution", "institution": "chapter"})),
        Ok(())
    );
    assert_eq!(
        purpose(json!({"kind": "mark", "mark": "michaelmas"})),
        Ok(())
    );
    assert_eq!(
        gift("chantry", json!({"recipient": {"kind": "outside"}})),
        refused(
            "recipient.kind",
            "only offerings, alms and payments for rites go to the outside world"
        )
    );
    let bequest = merged(
        "soul-portion",
        &json!({
            "kind": {"kind": "endowment", "purpose": {"kind": "office", "office": "canon"}, "restriction": {"kind": "fixed"}},
            "recipient": {"kind": "shares", "shares": [
                {"actor_kind": "church", "share": 1000},
            ]},
        }),
    );
    let mut files = bequest.clone();
    files.get_mut("actors.json").unwrap()["actors"][3]["funds"][0]["revenues"] =
        json!([{"kind": "levy", "levy": "tithe"}]);
    assert_eq!(load(&files), Ok(()));
    assert_eq!(
        load(&bequest),
        Err(
            "actors.json: actors[abbey].funds[cellarer].revenues[1].kind: no gift is paid into \
             the fund by actors of the kind `abbey`"
                .into()
        )
    );
}

#[test]
fn the_shares_of_a_free_part_are_checked() {
    let shares = |shares: Value| {
        gift(
            "soul-portion",
            json!({"recipient": {"kind": "shares", "shares": shares}}),
        )
    };
    let refused = |field: &str, message: &str| failure("soul-portion", field, message);
    let church = |share: u32| json!({"actor_kind": "church", "share": share, "into": {"kind": "fund", "fund": "chapter-chest"}});
    assert_eq!(
        shares(json!([])),
        refused("recipient.shares", "it gives no share")
    );
    assert_eq!(
        shares(json!([{"actor_kind": "nowhere", "share": 1000}])),
        refused(
            "recipient.shares[0].actor_kind",
            "there is no kind of actor `nowhere`"
        )
    );
    assert_eq!(
        shares(json!([church(500), church(500)])),
        refused(
            "recipient.shares[1].actor_kind",
            "`church` is already given a share"
        )
    );
    assert_eq!(
        shares(json!([church(0)])),
        refused("recipient.shares[0].share", "a share is at least 1")
    );
    assert_eq!(
        shares(json!([{"actor_kind": "church", "share": 1000}])),
        refused(
            "recipient.shares[0].into",
            "nothing says what the recipient does with the gift"
        )
    );
    assert_eq!(
        shares(json!([church(900)])),
        refused(
            "recipient.shares",
            "the shares come to 900 thousandths, and they divide the whole"
        )
    );
    assert_eq!(
        gift(
            "funeral",
            json!({"recipient": {"kind": "shares", "shares": [church(1000)]}})
        ),
        failure(
            "funeral",
            "recipient.kind",
            "only the free part of an estate is divided by shares among kinds of actor"
        )
    );
}

#[test]
fn the_amount_is_checked() {
    assert_eq!(
        gift("alms", json!({"occasion": {"kind": "death"}})),
        failure(
            "alms",
            "amount.kind",
            "a ladder of wants is the spending of the living, and the gift is given at death"
        )
    );
    assert_eq!(
        gift("funeral", json!({"amount": {"kind": "rung"}})),
        failure(
            "funeral",
            "amount.kind",
            "a ladder of wants is the spending of the living, and the gift is given at death"
        )
    );
    assert_eq!(
        gift(
            "bridge-work",
            json!({"classes": null, "amount": {"kind": "rung"}})
        ),
        failure(
            "bridge-work",
            "amount.kind",
            "no rung of a ladder of wants gives the gift"
        )
    );
    assert_eq!(
        gift(
            "bridge-work",
            json!({"amount": {"kind": "income", "share": 0}})
        ),
        failure("bridge-work", "amount.share", "a share is at least 1")
    );
    let refused = |field: &str, message: &str| failure("soul-portion", field, message);
    assert_eq!(
        gift("soul-portion", json!({"occasion": null})),
        refused(
            "amount.kind",
            "the free part of an estate is given at the head's death, and the gift is not"
        )
    );
    let mut files = fixture();
    files.get_mut("holdings.json").unwrap()["succession"][0]
        .as_object_mut()
        .unwrap()
        .remove("free");
    assert_eq!(
        load(&files),
        refused(
            "amount.kind",
            "no rule of succession that applies to the givers leaves a free part"
        )
    );
    files.get_mut("holdings.json").unwrap()["succession"][1]["free"] = json!(100);
    merge(&mut files, "soul-portion", &json!({"classes": ["great"]}));
    assert_eq!(
        load(&files),
        refused(
            "amount.kind",
            "no rule of succession that applies to the givers leaves a free part"
        )
    );
    merge(&mut files, "soul-portion", &json!({"classes": ["artisan"]}));
    assert_eq!(load(&files), Ok(()));
}

#[test]
fn a_free_part_goes_by_one_gift() {
    let legacy = json!({
        "id": "second-portion",
        "kind": {"kind": "alms"},
        "occasion": {"kind": "death"},
        "classes": ["great"],
        "recipient": {"kind": "body", "actor_kind": "church", "into": {"kind": "fund", "fund": "chapter-chest"}},
        "amount": {"kind": "estate"},
    });
    assert_eq!(
        with_more("levies.json", "/gifts", legacy.clone()),
        failure(
            "second-portion",
            "amount.kind",
            "the free part of an estate of some household of the gift's classes already goes by \
             `soul-portion`"
        )
    );
    let mut files = merged("soul-portion", &json!({"classes": ["notable"]}));
    files.get_mut("levies.json").unwrap()["gifts"]
        .as_array_mut()
        .unwrap()
        .push(legacy.clone());
    assert_eq!(
        load(&files),
        Err(
            "holdings.json: succession[0].free: households of the class `artisan` come to the rule, \
             and no gift that they give takes the free part of an estate"
                .into()
        )
    );
    merge(
        &mut files,
        "second-portion",
        &json!({"classes": ["notable"]}),
    );
    assert_eq!(
        load(&files),
        failure(
            "second-portion",
            "amount.kind",
            "the free part of an estate of some household of the gift's classes already goes by \
             `soul-portion`"
        )
    );
}

#[test]
fn a_free_part_needs_a_gift_for_each_class_its_rule_names() {
    let mut files = fixture();
    files.get_mut("holdings.json").unwrap()["succession"][1]["free"] = json!(100);
    assert_eq!(load(&files), Ok(()));
    merge(&mut files, "soul-portion", &json!({"classes": ["great"]}));
    files.get_mut("holdings.json").unwrap()["succession"][0]["classes"] = json!(["great"]);
    assert_eq!(
        load(&files),
        Err(
            "holdings.json: succession[1].free: households of the class `artisan` come to the rule, \
             and no gift that they give takes the free part of an estate"
                .into()
        )
    );
}

#[test]
fn a_levy_on_a_legacy_needs_a_gift_of_a_free_part() {
    assert_eq!(
        load(&without("soul-portion")),
        Err(
            "levies.json: levies[legacy-duty].base.event.kind: no gift gives the free part of an \
             estate to actors, so there is no legacy to charge"
                .into()
        )
    );
}

#[test]
fn the_rungs_and_funds_that_name_gifts_are_resolved() {
    let rung = |gift: &str| {
        with_more(
            "society.json",
            "/classes/0/ladder/rungs",
            json!({"id": "more", "want": {"kind": "gift", "gift": gift, "amount": 100}}),
        )
    };
    assert_eq!(
        rung("nowhere"),
        Err(
            "society.json: classes[great].ladder.rungs[more].want.gift: there is no gift \
             `nowhere`"
                .into()
        )
    );
    assert_eq!(
        rung("funeral"),
        Err(
            "society.json: classes[great].ladder.rungs[more].want.gift: `funeral` gives an \
             amount of its own, not a rung's"
                .into()
        )
    );
    let mut files = fixture();
    files.get_mut("society.json").unwrap()["classes"][0]["grades"][0]["ladder"] = json!({
        "rungs": [{"id": "alms", "want": {"kind": "gift", "gift": "funeral", "amount": 100}}],
    });
    assert_eq!(
        load(&files),
        Err(
            "society.json: classes[great].grades[noble].ladder.rungs[alms].want.gift: `funeral` \
             gives an amount of its own, not a rung's"
                .into()
        )
    );
    assert_eq!(
        with_more(
            "actors.json",
            "/actors/0/funds",
            json!({"id": "alms-box", "revenues": [{"kind": "gifts"}]}),
        ),
        Err(
            "actors.json: actors[crown].funds[alms-box].revenues[0].kind: no gift is paid into \
             the fund by actors of the kind `crown`"
                .into()
        )
    );
    let largesse = json!({
        "id": "largesse",
        "charges": [{"id": "largesse", "amount": {"kind": "fixed", "money": 100}, "purpose": {"kind": "gifts"}}],
    });
    assert_eq!(
        with_more("actors.json", "/actors/0/funds", largesse.clone()),
        Ok(())
    );
    let mut files = without("warden-feast");
    files.get_mut("actors.json").unwrap()["actors"][0]["funds"]
        .as_array_mut()
        .unwrap()
        .push(largesse);
    assert_eq!(
        load(&files),
        Err(
            "actors.json: actors[crown].funds[largesse].charges[largesse].purpose.kind: no gift \
             to households or the outside world is declared, so the charge gives none"
                .into()
        )
    );
    assert_eq!(
        with("levies.json", "/gifts", json!([])),
        Err(
            "levies.json: levies[legacy-duty].base.event.kind: no gift gives the free part of an \
             estate to actors, so there is no legacy to charge"
                .into()
        )
    );
}

#[test]
fn the_free_parts_of_different_classes_go_by_different_gifts() {
    let mut files = merged("soul-portion", &json!({"classes": ["great"]}));
    files.get_mut("holdings.json").unwrap()["succession"] = json!([
        {
            "classes": ["great"],
            "children": {"kind": "eldest-son"},
            "free": 200,
            "no_heir": {"kind": "actor", "actor_kind": "crown"},
        },
        {
            "children": {"kind": "all"},
            "free": 100,
            "payment": {"money": 100},
            "no_heir": {"kind": "actor", "actor_kind": "crown"},
        },
    ]);
    let others = json!({
        "id": "other-portion",
        "kind": {"kind": "alms"},
        "occasion": {"kind": "death"},
        "classes": ["notable", "artisan", "smallholder", "labourer", "poor"],
        "recipient": {"kind": "body", "actor_kind": "church", "into": {"kind": "fund", "fund": "chapter-chest"}},
        "amount": {"kind": "estate"},
    });
    files.get_mut("levies.json").unwrap()["gifts"]
        .as_array_mut()
        .unwrap()
        .push(others);
    assert_eq!(load(&files), Ok(()));
    merge(
        &mut files,
        "other-portion",
        &json!({"classes": ["notable", "artisan", "smallholder", "labourer"]}),
    );
    assert_eq!(
        load(&files),
        Err(
            "holdings.json: succession[1].free: households of the class `poor` come to the rule, \
             and no gift that they give takes the free part of an estate"
                .into()
        )
    );
}
