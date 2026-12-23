use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use super::*;
use crate::ruleset::Ruleset;

/// The files of the fixture ruleset, by name.
pub(crate) fn fixture() -> BTreeMap<String, Value> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ruleset");
    std::fs::read_dir(root)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (
                name,
                serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap(),
            )
        })
        .collect()
}

pub(crate) fn load(files: &BTreeMap<String, Value>) -> Result<(), String> {
    Ruleset::from_files(
        files
            .iter()
            .map(|(name, json)| (name.clone(), json.to_string().into_bytes())),
    )
    .map(|_| ())
    .map_err(|error| error.to_string())
}

/// Loads the fixture ruleset with the value at `pointer` in the file `file` replaced.
pub(crate) fn with(file: &str, pointer: &str, value: Value) -> Result<(), String> {
    let mut files = fixture();
    *files.get_mut(file).unwrap().pointer_mut(pointer).unwrap() = value;
    load(&files)
}

/// Loads the fixture ruleset with `value` pushed onto the list at `pointer` in the file `file`.
pub(crate) fn with_more(file: &str, pointer: &str, value: Value) -> Result<(), String> {
    let mut files = fixture();
    files
        .get_mut(file)
        .unwrap()
        .pointer_mut(pointer)
        .unwrap()
        .as_array_mut()
        .unwrap()
        .push(value);
    load(&files)
}

fn no_kind(file: &str, field: &str) -> Result<(), String> {
    Err(format!(
        "{file}: {field}: there is no kind of actor `nowhere`"
    ))
}

fn no_body(file: &str, field: &str) -> Result<(), String> {
    Err(format!(
        "{file}: {field}: the kind of actor `crown` has no members, so it is not a body"
    ))
}

#[test]
fn the_section_reads_and_writes_every_form_of_members() {
    let json = json!({
        "actors": [
            {"id": "crown", "wealth_band": "rich"},
            {"id": "church", "members": {"kind": "status", "status": "cleric"}},
            {"id": "ward", "members": {"kind": "residents"}},
            {"id": "village", "members": {"kind": "holders", "tenure": "villeinage"}},
            {"id": "bakers", "members": {"kind": "occupations", "occupations": ["baker"]}},
            {"id": "fraternity", "members": {"kind": "choice"}},
        ],
    });
    let section: ActorsSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    assert!(!section.actors.get("crown").unwrap().is_body());
    assert!(section.actors.get("ward").unwrap().is_body());
    let id = |text: &str| Id::new(text).unwrap();
    assert_eq!(
        section.actor_kind(&id("guild"), "body").unwrap_err(),
        FieldError::new("body", "there is no kind of actor `guild`")
    );
    assert_eq!(
        section.body(&id("bakers"), "body").unwrap().id,
        id("bakers")
    );
    assert_eq!(
        section.body(&id("crown"), "body").unwrap_err().message,
        "the kind of actor `crown` has no members, so it is not a body"
    );
    // A section with no kinds is written as an empty object.
    assert_eq!(
        serde_json::to_value(ActorsSection::default()).unwrap(),
        json!({})
    );
}

#[test]
fn the_fixture_loads_and_needs_the_section() {
    let mut files = fixture();
    assert_eq!(load(&files), Ok(()));
    files.remove("actors.json");
    assert_eq!(
        load(&files),
        Err("actors.json: the file is missing".to_owned())
    );
}

#[test]
fn the_members_of_a_body_are_checked() {
    let kind = |members: Value| {
        with_more(
            "actors.json",
            "/actors",
            json!({"id": "fellowship", "members": members}),
        )
    };
    assert_eq!(
        kind(json!({"kind": "occupations", "occupations": []})),
        Err(
            "actors.json: actors[fellowship].members.occupations: the body has no occupation \
             whose practitioners are its members"
                .to_owned()
        )
    );
    assert_eq!(
        kind(json!({"kind": "occupations", "occupations": ["baker", "baker"]})),
        Err(
            "actors.json: actors[fellowship].members.occupations[1]: `baker` is given twice"
                .to_owned()
        )
    );
    assert_eq!(
        kind(json!({"kind": "occupations", "occupations": ["baker", "alchemist"]})),
        Err(
            "actors.json: actors[fellowship].members.occupations[1]: there is no occupation \
             `alchemist`"
                .to_owned()
        )
    );
    assert_eq!(
        kind(json!({"kind": "status", "status": "knight"})),
        Err(
            "actors.json: actors[fellowship].members.status: there is no status `knight`"
                .to_owned()
        )
    );
    assert_eq!(
        kind(json!({"kind": "choice"})),
        Err(
            "actors.json: actors[fellowship].members: households join the body by choice at a \
             rung that pays its dues, and no ladder of wants has one"
                .to_owned()
        )
    );
    // The tenure of a body of holders is resolved against holdings.json.
    assert_eq!(
        kind(json!({"kind": "holders", "tenure": "censive"})),
        Ok(())
    );
    assert_eq!(
        kind(json!({"kind": "holders", "tenure": "copyhold"})),
        Err(
            "actors.json: actors[fellowship].members.tenure: there is no tenure `copyhold`"
                .to_owned()
        )
    );
    // A ladder of a grade of a class may pay the dues of a body joined by choice.
    let mut files = fixture();
    files.get_mut("actors.json").unwrap()["actors"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "fellowship", "members": {"kind": "choice"}}));
    files.get_mut("society.json").unwrap()["classes"][1]["ladder"]["rungs"][5]["want"]["actor"] =
        json!("fellowship");
    assert_eq!(
        load(&files),
        Err(
            "actors.json: actors[confraternity].members: households join the body by choice at a \
             rung that pays its dues, and no ladder of wants has one"
                .to_owned()
        )
    );
}

#[test]
fn a_kind_of_actor_may_name_a_declared_band_of_wealth() {
    assert_eq!(
        with("actors.json", "/actors/0/wealth_band", json!("middling")),
        Ok(())
    );
    assert_eq!(
        with("actors.json", "/actors/0/wealth_band", json!("comfortable")),
        Err(
            "actors.json: actors[crown].wealth_band: there is no band of wealth `comfortable`"
                .to_owned()
        )
    );
}

#[test]
fn the_kinds_of_actor_of_time_and_money_are_resolved() {
    assert_eq!(
        with(
            "time.json",
            "/switches/0/triggers/0/actor_kind",
            json!("nowhere")
        ),
        no_kind(
            "time.json",
            "switches[dearth].triggers[dear-bread].actor_kind"
        )
    );
    assert_eq!(
        with("money.json", "/mints/0/actor_kind", json!("nowhere")),
        no_kind("money.json", "mints[royal-mint].actor_kind")
    );
    // The lord's deficit rule no longer raises the table's rates, which it would no longer post.
    let mut files = fixture();
    files.get_mut("money.json").unwrap()["rate_tables"]["tables"][0]["posted_by"] =
        json!("nowhere");
    files.get_mut("credit.json").unwrap()["deficits"][3]["steps"]
        .as_array_mut()
        .unwrap()
        .remove(0);
    assert_eq!(
        load(&files),
        no_kind("money.json", "rate_tables.tables[lords-rates].posted_by")
    );
}

#[test]
fn the_kinds_of_actor_of_goods_and_production_are_resolved() {
    assert_eq!(
        with(
            "goods.json",
            "/restrictions/0/place/actor_kind",
            json!("nowhere")
        ),
        no_kind("goods.json", "restrictions[bakers].place.actor_kind")
    );
    assert_eq!(
        with(
            "goods.json",
            "/restrictions/0/favoured/0/actor_kind",
            json!("crown")
        ),
        no_body("goods.json", "restrictions[bakers].favoured[0].actor_kind")
    );
    assert_eq!(
        with(
            "goods.json",
            "/restrictions/0/others/payee/actor_kind",
            json!("nowhere")
        ),
        no_kind("goods.json", "restrictions[bakers].others.payee.actor_kind")
    );
    assert_eq!(
        with(
            "production.json",
            "/common_rights/1/holders/actor_kind",
            json!("crown")
        ),
        no_body(
            "production.json",
            "common_rights[lammas-hay].holders.actor_kind"
        )
    );
    assert_eq!(
        with(
            "production.json",
            "/common_rights/1/due/payee/actor_kind",
            json!("nowhere")
        ),
        no_kind(
            "production.json",
            "common_rights[lammas-hay].due.payee.actor_kind"
        )
    );
}

#[test]
fn the_kinds_of_actor_of_markets_are_resolved() {
    assert_eq!(
        with(
            "markets.json",
            "/forms/0/sale_only/actor_kind",
            json!("nowhere")
        ),
        no_kind("markets.json", "forms[market-place].sale_only.actor_kind")
    );
    assert_eq!(
        with(
            "markets.json",
            "/prices/0/bounds/0/actor_kind",
            json!("nowhere")
        ),
        no_kind("markets.json", "prices[0].bounds[0].actor_kind")
    );
    // The consignment that the rule buys through moves the goods of the same kind of fund.
    let mut files = fixture();
    let markets = files.get_mut("markets.json").unwrap();
    markets["stockholding"]["rules"][2]["owner"]["actor_kind"] = json!("nowhere");
    markets["consignments"][0]["actor_kind"] = json!("nowhere");
    // The commune's granary buys for the stock the rule gives it.
    files.get_mut("actors.json").unwrap()["actors"][5]["funds"][1]["charges"] = json!([]);
    assert_eq!(
        load(&files),
        no_kind(
            "markets.json",
            "stockholding.rules[town-granary].owner.actor_kind"
        )
    );
    assert_eq!(
        with(
            "markets.json",
            "/carriage/modes/0/forbidden/0/actor_kind",
            json!("nowhere")
        ),
        no_kind(
            "markets.json",
            "carriage.modes[ox-cart].forbidden[0].actor_kind"
        )
    );
    assert_eq!(
        with(
            "markets.json",
            "/consignments/1/actor_kind",
            json!("nowhere")
        ),
        no_kind("markets.json", "consignments[tithe-barn].actor_kind")
    );
}

#[test]
fn the_kinds_of_actor_of_society_are_resolved() {
    assert_eq!(
        with("society.json", "/statuses/5/body", json!("crown")),
        no_body("society.json", "statuses[cleric].body")
    );
    assert_eq!(
        with(
            "society.json",
            "/transitions/3/prompt/actor",
            json!("nowhere")
        ),
        no_kind("society.json", "transitions[ennoblement].prompt.actor")
    );
    assert_eq!(
        with(
            "society.json",
            "/transitions/3/prompt",
            json!({"kind": "establishment", "establishment": "bakery", "actor": "nowhere", "years": 5}),
        ),
        no_kind("society.json", "transitions[ennoblement].prompt.actor")
    );
    assert_eq!(
        with(
            "society.json",
            "/transitions/2/payment/payee/actor",
            json!("nowhere")
        ),
        no_kind(
            "society.json",
            "transitions[enfranchisement].payment.payee.actor"
        )
    );
    // The rung names the only body joined by choice, which is left out when the rung names another.
    let dues_to = |actor: &str| {
        let mut files = fixture();
        files.get_mut("society.json").unwrap()["classes"][1]["ladder"]["rungs"][5]["want"]["actor"] =
            json!(actor);
        files.get_mut("actors.json").unwrap()["actors"]
            .as_array_mut()
            .unwrap()
            .retain(|kind| kind["id"] != "confraternity");
        load(&files)
    };
    assert_eq!(
        dues_to("crown"),
        no_body(
            "society.json",
            "classes[notable].ladder.rungs[confraternity].want.actor"
        )
    );
    // Dues paid at a rung are paid to a body that households join by choice.
    assert_eq!(
        dues_to("commune"),
        Err(
            "society.json: classes[notable].ladder.rungs[confraternity].want.actor: a household \
             pays dues at a rung to a body it joins by choice, and households do not join \
             `commune` by choice"
                .to_owned()
        )
    );
    // So are those of a grade's ladder, which a body joined by choice may be joined at.
    let graded = |actor: &str| {
        let mut files = fixture();
        let society = files.get_mut("society.json").unwrap();
        let mut class = society["classes"][1].take();
        let mut ladder = class.as_object_mut().unwrap().remove("ladder").unwrap();
        ladder["rungs"].as_array_mut().unwrap().push(
            json!({"id": "more-dues", "want": {"kind": "dues", "actor": actor, "amount": 600}}),
        );
        class["grades"] = json!([{"id": "all", "ladder": ladder}]);
        society["classes"][1] = class;
        load(&files)
    };
    assert_eq!(graded("confraternity"), Ok(()));
    assert_eq!(
        graded("crown"),
        no_body(
            "society.json",
            "classes[notable].grades[all].ladder.rungs[more-dues].want.actor"
        )
    );
}

#[test]
fn the_kinds_of_actor_of_work_are_resolved() {
    assert_eq!(
        with("work.json", "/occupations/0/body", json!("crown")),
        no_body("work.json", "occupations[baker].body")
    );
    assert_eq!(
        with_more(
            "work.json",
            "/terms_of_hire",
            json!({
                "id": "prebend",
                "occupation": "notary",
                "period": {"kind": "term", "length": {"kind": "life"}},
                "attached": {"kind": "fund", "actor": "nowhere", "fund": "chest"},
            }),
        ),
        no_kind("work.json", "terms_of_hire[prebend].attached.actor")
    );
    let source = "/labour_obligations/1/source";
    assert_eq!(
        with(
            "work.json",
            source,
            json!({"kind": "residence", "actor_kind": "nowhere"})
        ),
        no_kind(
            "work.json",
            "labour_obligations[market-porterage].source.actor_kind"
        )
    );
    assert_eq!(
        with(
            "work.json",
            source,
            json!({"kind": "body", "actor_kind": "crown"})
        ),
        no_body(
            "work.json",
            "labour_obligations[market-porterage].source.actor_kind"
        )
    );
    assert_eq!(
        with(
            "work.json",
            source,
            json!({"kind": "grant", "actor": "nowhere"})
        ),
        no_kind(
            "work.json",
            "labour_obligations[market-porterage].source.actor"
        )
    );
    assert_eq!(
        with(
            "work.json",
            "/labour_obligations/0/creditor/actor_kind",
            json!("nowhere")
        ),
        no_kind("work.json", "labour_obligations[watch].creditor.actor_kind")
    );
    assert_eq!(
        with(
            "work.json",
            "/institutional_households/2/keeper",
            json!("nowhere")
        ),
        no_kind("work.json", "institutional_households[garrison].keeper")
    );
    assert_eq!(
        with(
            "work.json",
            "/institutional_households/1/presence/lodging/1/actor_kind",
            json!("nowhere"),
        ),
        no_kind(
            "work.json",
            "institutional_households[gathering].presence.lodging[1].actor_kind"
        )
    );
}
