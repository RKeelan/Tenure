use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load};

/// The fixture with an act `extra` of `actor_kind` that has the fields `fields` added.
fn act(actor_kind: &str, fields: Value) -> Result<(), String> {
    let mut files = fixture();
    let mut extra =
        json!({"id": "extra", "actor_kind": actor_kind, "prompts": [{"kind": "command"}]});
    for (field, value) in fields.as_object().unwrap() {
        extra[field] = value.clone();
    }
    files.get_mut("credit.json").unwrap()["acts"]
        .as_array_mut()
        .unwrap()
        .push(extra);
    load(&files)
}

/// The fixture with an act `extra` of the crown that has the fields `fields`.
fn crown(fields: Value) -> Result<(), String> {
    act("crown", fields)
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("credit.json: acts[extra].{field}: {message}"))
}

#[test]
fn an_act_reads_and_writes_every_field() {
    let json = json!({
        "id": "every",
        "actor_kind": "crown",
        "prompts": [
            {"kind": "accession"},
            {"kind": "switch", "on": {"switch": "dearth", "values": ["declared"]}},
            {"kind": "scenario", "event": "edict"},
            {"kind": "command"},
        ],
        "interval": 7,
        "settlement_kinds": ["town", "village"],
        "statuses": ["free"],
        "loans": {"kinds": ["shop-credit"], "classes": ["subsistence", "trade", "public"]},
        "arrears": ["aid"],
        "term": ["champart"],
        "release": ["slavery"],
        "holdings": {"keep": 500},
    });
    let act: RemissionAct = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&act).unwrap(), json);
    let kinds: Vec<_> = act.prompts.iter().map(ActPrompt::kind).collect();
    assert_eq!(kinds, ["accession", "switch", "scenario", "command"]);
    let id = |text: &str| Id::new(text).unwrap();
    assert!(act.remits(&id("aid")) && act.remits(&id("champart")));
    assert!(!act.remits(&id("tallage")));
    assert!(act.releases(&id("slavery")) && !act.releases(&id("other")));
    let bare: RemissionAct = serde_json::from_value(
        json!({"id": "bare", "actor_kind": "crown", "prompts": [], "holdings": {}}),
    )
    .unwrap();
    assert_eq!(bare.holdings, Some(Returned { keep: None }));
}

#[test]
fn the_fixture_acts_load() {
    let files = fixture();
    assert_eq!(files["credit.json"]["acts"].as_array().unwrap().len(), 2);
    assert_eq!(load(&files), Ok(()));
}

#[test]
fn the_kind_of_actor_and_the_prompts_are_checked() {
    let arrears = json!({"arrears": ["aid"]});
    assert_eq!(
        act("nowhere", arrears.clone()),
        failure("actor_kind", "there is no kind of actor `nowhere`")
    );
    let prompted = |prompts: Value| {
        let mut fields = arrears.clone();
        fields["prompts"] = prompts;
        crown(fields)
    };
    assert_eq!(
        prompted(json!([])),
        failure("prompts", "it gives no prompt")
    );
    assert_eq!(
        prompted(json!([{"kind": "command"}, {"kind": "accession"}, {"kind": "command"}])),
        failure("prompts[2]", "a `command` prompt is given twice")
    );
    assert_eq!(
        prompted(json!([{"kind": "switch", "on": {"switch": "nowhere", "values": ["on"]}}])),
        failure("prompts[0].on.switch", "there is no switch `nowhere`")
    );
    assert_eq!(
        prompted(
            json!([{"kind": "scenario", "event": "edict"}, {"kind": "switch", "on": {"switch": "dearth", "values": ["declared"]}}])
        ),
        Ok(())
    );
    assert_eq!(
        crown(json!({"interval": 0, "arrears": ["aid"]})),
        failure("interval", "an interval is at least 1")
    );
    assert_eq!(
        crown(json!({"settlement_kinds": ["town"], "arrears": ["aid"]})),
        Ok(())
    );
    assert_eq!(
        crown(json!({"settlement_kinds": ["town", "town"], "arrears": ["aid"]})),
        failure("settlement_kinds[1]", "`town` is given twice")
    );
    assert_eq!(
        crown(json!({"statuses": ["free", "free"], "arrears": ["aid"]})),
        failure("statuses[1]", "`free` is given twice")
    );
    assert_eq!(
        crown(json!({"statuses": ["nowhere"], "arrears": ["aid"]})),
        failure("statuses[0]", "there is no status `nowhere`")
    );
    assert_eq!(
        crown(json!({})),
        failure(
            "id",
            "it voids no loan, remits no arrears, forgives no term, releases no bond and returns \
             no holding"
        )
    );
}

#[test]
fn loans_are_voided_by_kind_and_class() {
    let voided = |loans: Value| crown(json!({"loans": loans}));
    assert_eq!(
        voided(json!({})),
        failure("loans.kinds", "it gives no kind of loan and no class")
    );
    assert_eq!(
        voided(json!({"kinds": ["nowhere"]})),
        failure("loans.kinds[0]", "there is no kind of loan `nowhere`")
    );
    assert_eq!(
        voided(json!({"kinds": ["rente", "rente"]})),
        failure("loans.kinds[1]", "`rente` is given twice")
    );
    assert_eq!(
        voided(json!({"kinds": ["seed-corn"], "classes": ["subsistence"]})),
        failure(
            "loans.kinds[0]",
            "`seed-corn` is of a class the act voids already"
        )
    );
    assert_eq!(
        voided(json!({"classes": ["public", "public"]})),
        failure("loans.classes[1]", "the class is given twice")
    );
    assert_eq!(
        voided(json!({"classes": ["trade"]})),
        failure(
            "loans.classes[0]",
            "no kind of loan is of the class, so it voids none"
        )
    );
    assert_eq!(
        voided(json!({"kinds": ["rente"], "classes": ["public"]})),
        Ok(())
    );
}

#[test]
fn arrears_and_terms_are_of_the_actor_s_own_levies_remitted_by_an_act() {
    assert_eq!(
        crown(json!({"arrears": ["nowhere"]})),
        failure("arrears[0]", "there is no levy `nowhere`")
    );
    assert_eq!(
        crown(json!({"arrears": ["aid", "aid"]})),
        failure("arrears[1]", "`aid` is given twice")
    );
    assert_eq!(
        crown(json!({"arrears": ["tallage"]})),
        failure("arrears[0]", "`tallage` is not laid by `crown`")
    );
    assert_eq!(
        crown(json!({"arrears": ["subsidy"]})),
        failure("arrears[0]", "`subsidy` is not remitted by an act")
    );
    assert_eq!(
        crown(json!({"term": ["aid"]})),
        failure("term[0]", "`aid` is not a due, so it has no term")
    );
    assert_eq!(
        crown(json!({"term": ["champart"]})),
        failure("term[0]", "`champart` is not laid by `crown`")
    );
    assert_eq!(
        act(
            "lordship",
            json!({"arrears": ["champart"], "term": ["champart"]})
        ),
        Ok(())
    );
}

#[test]
fn a_bond_is_released_for_a_debt_by_a_transition_the_act_prompts() {
    assert_eq!(
        crown(json!({"release": ["nowhere"]})),
        failure("release[0]", "there is no bond `nowhere`")
    );
    assert_eq!(
        crown(json!({"release": ["slavery", "slavery"]})),
        failure("release[1]", "`slavery` is given twice")
    );
    assert_eq!(
        crown(json!({"release": ["slavery"]})),
        failure(
            "release[0]",
            "no transition out of `slave` that everyone takes is prompted by the act, so no one \
             goes free"
        )
    );
    // A transition the act prompts with a condition leaves some under the bond.
    let mut files = fixture();
    let transitions = files.get_mut("society.json").unwrap()["transitions"]
        .as_array_mut()
        .unwrap();
    transitions
        .iter_mut()
        .find(|transition| transition["id"] == "release-from-debt")
        .unwrap()["age"] = json!({"at_least": 15});
    assert_eq!(
        load(&files),
        Err(
            "credit.json: acts[jubilee].release[0]: no transition out of `slave` that everyone \
             takes is prompted by the act, so no one goes free"
                .to_owned()
        )
    );
    // Captives are not bound for a debt.
    let mut files = fixture();
    let society = files.get_mut("society.json").unwrap();
    society["statuses"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "captive", "dimension": "freedom", "bondable": true, "passes_to_children": false}));
    society["bonds"].as_array_mut().unwrap().push(json!({
        "id": "captivity",
        "status": "captive",
        "entry": [{"kind": "captives"}],
        "powers": ["bequeath"],
    }));
    files.get_mut("credit.json").unwrap()["acts"][0]["release"] = json!(["slavery", "captivity"]);
    assert_eq!(
        load(&files),
        Err(
            "credit.json: acts[jubilee].release[1]: no one enters `captivity` for a debt, by \
             pledge, default or sale"
                .to_owned()
        )
    );
}

#[test]
fn holdings_return_only_where_they_are_sold_in_distress() {
    assert_eq!(
        crown(json!({"holdings": {"keep": 0}})),
        failure(
            "holdings.keep",
            "a sum to keep a holding is from 1 to 1000 thousandths of its value"
        )
    );
    assert_eq!(
        crown(json!({"holdings": {"keep": 1001}})),
        failure(
            "holdings.keep",
            "a sum to keep a holding is from 1 to 1000 thousandths of its value"
        )
    );
    assert_eq!(crown(json!({"holdings": {"keep": 1000}})), Ok(()));
    let mut files = fixture();
    let credit = files.get_mut("credit.json").unwrap();
    for list in credit["recourse"].as_array_mut().unwrap() {
        list["steps"]
            .as_array_mut()
            .unwrap()
            .retain(|step| step["kind"] != "holding");
    }
    assert_eq!(load(&files), Ok(()));
    files.get_mut("credit.json").unwrap()["defaults"][0]["steps"][1]["holdings"] = json!(false);
    // The seed corn is secured on a holding, which foreclosure keeps, so the act passes and the
    // first failure is a later one, of a tenure whose holdings no rule now seizes.
    assert_eq!(
        load(&files),
        Err(
            "holdings.json: tenures[freehold].rights.seizable: no rule of default seizes a \
             holding, so no creditor seizes one"
                .to_owned()
        )
    );
    // Without a holding to keep, no holding is lost.
    files.get_mut("credit.json").unwrap()["securities"][0]["offers"]
        .as_array_mut()
        .unwrap()
        .retain(|offer| !["charge", "possession"].contains(&offer["kind"].as_str().unwrap()));
    assert_eq!(
        load(&files),
        Err(
            "credit.json: acts[jubilee].holdings: no recourse list has a `holding` step, no rule \
             of default seizes holdings and no kind of loan keeps a pledged holding, so no \
             holding is lost in distress"
                .to_owned()
        )
    );
}
