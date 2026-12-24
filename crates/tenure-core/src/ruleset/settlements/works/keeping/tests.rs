use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::super::tests::{building_form, extra, extra_changed};

/// The fixture with a building type `extra` whose fields are given `fields`.
fn kept(fields: Value) -> Result<(), String> {
    extra(building_form(json!({})), fields)
}

/// The fixture with a fortification `extra` whose fields are given `fields`.
fn fortification(fields: Value) -> Result<(), String> {
    extra(json!({"kind": "fortification"}), fields)
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("settlements.json: works[extra].{field}: {message}"))
}

/// The fixture with the labour obligation `harvest-work` used on the upkeep of works of `extra`,
/// and a fortification `extra` whose fields are given `fields`.
fn owed(fields: Value) -> Result<(), String> {
    owed_for(true, fields)
}

/// The fixture with the labour obligation `harvest-work` used on works of `extra`, for their
/// upkeep if `upkeep`, and a fortification `extra` whose fields are given `fields`.
fn owed_for(upkeep: bool, fields: Value) -> Result<(), String> {
    extra_changed(json!({"kind": "fortification"}), fields, |files| {
        files.get_mut("work.json").unwrap()["labour_obligations"][4]["use"] =
            json!({"kind": "work", "work": "extra", "upkeep": upkeep});
    })
}

/// The item with the identifier `id` in the list `list` of the file `file`.
fn item<'a>(
    files: &'a mut BTreeMap<String, Value>,
    file: &str,
    list: &str,
    id: &str,
) -> &'a mut Value {
    files.get_mut(file).unwrap()[list]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|item| item["id"] == id)
        .unwrap()
}

#[test]
fn a_fund_that_keeps_works_is_declared() {
    let keeper = |keeper: Value| fortification(json!({ "keeper": keeper }));
    assert_eq!(
        keeper(json!({"kind": "fund", "actor_kind": "commune", "fund": "chamber"})),
        Ok(())
    );
    assert_eq!(
        keeper(json!({"kind": "fund", "actor_kind": "town", "fund": "chamber"})),
        failure("keeper.actor_kind", "there is no kind of actor `town`")
    );
    assert_eq!(
        keeper(json!({"kind": "fund", "actor_kind": "commune", "fund": "purse"})),
        failure(
            "keeper.fund",
            "the kind of actor `commune` has no fund `purse`"
        )
    );
    assert_eq!(
        keeper(json!({"kind": "restricted", "actor_kind": "town"})),
        failure("keeper.actor_kind", "there is no kind of actor `town`")
    );
    assert_eq!(keeper(json!({"kind": "none"})), Ok(()));
}

#[test]
fn a_second_fund_that_keeps_works_is_declared_and_of_another_kind_of_actor() {
    let otherwise = |actor_kind: &str, fund: &str| {
        fortification(json!({"keeper": {
            "kind": "fund",
            "actor_kind": "commune",
            "fund": "chamber",
            "otherwise": {"actor_kind": actor_kind, "fund": fund},
        }}))
    };
    assert_eq!(otherwise("crown", "treasury"), Ok(()));
    assert_eq!(
        otherwise("town", "treasury"),
        failure(
            "keeper.otherwise.actor_kind",
            "there is no kind of actor `town`"
        )
    );
    assert_eq!(
        otherwise("crown", "chamber"),
        failure(
            "keeper.otherwise.fund",
            "the kind of actor `crown` has no fund `chamber`"
        )
    );
    assert_eq!(
        otherwise("commune", "chamber"),
        failure(
            "keeper.otherwise.actor_kind",
            "`commune` is the kind of actor it stands in for"
        )
    );
}

#[test]
fn a_restricted_fund_that_keeps_works_is_founded_by_an_endowment_for_them() {
    let restricted = json!({"keeper": {"kind": "restricted", "actor_kind": "church"}});
    let endowed = |kind: Value, recipient: Value| {
        extra_changed(
            json!({"kind": "fortification"}),
            restricted.clone(),
            |files| {
                let chantry = item(files, "levies.json", "gifts", "chantry");
                chantry["kind"] = kind;
                chantry["recipient"] = recipient;
            },
        )
    };
    let church = json!({"kind": "body", "actor_kind": "church"});
    let fixed = |work: &str| {
        json!({
            "kind": "endowment",
            "purpose": {"kind": "works", "work": work},
            "restriction": {"kind": "fixed"},
        })
    };
    let term = json!({
        "kind": "endowment",
        "purpose": {"kind": "office", "office": "canon"},
        "restriction": {"kind": "term", "years": 5, "work": "extra"},
    });
    assert_eq!(endowed(fixed("extra"), church.clone()), Ok(()));
    assert_eq!(endowed(term.clone(), church.clone()), Ok(()));
    let bequest = extra_changed(
        json!({"kind": "fortification"}),
        restricted.clone(),
        |files| {
            let portion = item(files, "levies.json", "gifts", "soul-portion");
            portion["kind"] = term;
            portion["recipient"] =
                json!({"kind": "shares", "shares": [{"actor_kind": "church", "share": 1000}]});
            // The cellarer's gifts came from the share that now goes to the church.
            item(files, "actors.json", "actors", "abbey")["funds"][0]["revenues"]
                .as_array_mut()
                .unwrap()
                .retain(|revenue| revenue["kind"] != "gifts");
        },
    );
    assert_eq!(bequest, Ok(()));
    let unfounded = failure(
        "keeper.actor_kind",
        "no endowment to `church` founds a fund restricted to works of `extra`",
    );
    assert_eq!(fortification(restricted.clone()), unfounded);
    assert_eq!(endowed(fixed("bridge"), church), unfounded);
    assert_eq!(
        endowed(
            fixed("extra"),
            json!({"kind": "body", "actor_kind": "commune"})
        ),
        unfounded
    );
}

#[test]
fn a_toll_or_levy_that_keeps_works_is_of_the_right_base() {
    let keeper = |keeper: Value| fortification(json!({ "keeper": keeper }));
    let pontage = extra_changed(
        json!({"kind": "fortification"}),
        json!({"keeper": {"kind": "toll", "levy": "pontage"}}),
        |files| {
            item(files, "levies.json", "levies", "pontage")["base"]["event"]["point"] =
                json!({"kind": "work", "work": "extra"});
        },
    );
    assert_eq!(pontage, Ok(()));
    for levy in ["river-toll", "pontage"] {
        assert_eq!(
            keeper(json!({"kind": "toll", "levy": levy})),
            failure(
                "keeper.levy",
                &format!("`{levy}` is not a toll on goods passing works of `extra`")
            )
        );
    }
    assert_eq!(
        keeper(json!({"kind": "toll", "levy": "murage"})),
        failure("keeper.levy", "there is no levy `murage`")
    );
    assert_eq!(
        keeper(json!({"kind": "toll", "levy": "tallage"})),
        failure(
            "keeper.levy",
            "`tallage` is not a toll on goods passing works of `extra`"
        )
    );
    assert_eq!(keeper(json!({"kind": "levy", "levy": "tallage"})), Ok(()));
    assert_eq!(
        keeper(json!({"kind": "levy", "levy": "pontage"})),
        failure("keeper.levy", "`pontage` is not an apportioned levy")
    );
}

#[test]
fn labour_that_keeps_works_is_used_on_them() {
    let keeper = json!({"keeper": {"kind": "labour", "obligation": "harvest-work"}});
    assert_eq!(owed(keeper.clone()), Ok(()));
    let unused = failure(
        "keeper.obligation",
        "`harvest-work` is not used on the upkeep of works of `extra`",
    );
    assert_eq!(owed_for(false, keeper.clone()), unused);
    assert_eq!(fortification(keeper), unused);
    assert_eq!(
        fortification(json!({"keeper": {"kind": "labour", "obligation": "dyke-work"}})),
        failure(
            "keeper.obligation",
            "there is no labour obligation `dyke-work`"
        )
    );
}

#[test]
fn only_a_work_off_a_parcel_is_kept_along_its_frontage() {
    let frontage = json!({"keeper": {"kind": "frontage"}});
    assert_eq!(fortification(frontage.clone()), Ok(()));
    assert_eq!(
        kept(frontage),
        failure(
            "keeper",
            "a work on a parcel has no stretch along its holders' land"
        )
    );
    assert_eq!(fortification(json!({"keeper": {"kind": "holder"}})), Ok(()));
}

#[test]
fn the_sources_of_labour_are_needed_given_once_and_can_supply_it() {
    let sources = |sources: Value| kept(json!({ "labour_sources": sources }));
    assert_eq!(
        sources(Value::Null),
        failure(
            "labour_sources",
            "the works need labour, but it gives no source of it"
        )
    );
    assert_eq!(
        kept(json!({
            "cost": {"unit": "each", "goods": [{"good": "straw", "quantity": 1}], "per_season": 1},
            "goods_sources": [{"kind": "purchase"}],
        })),
        failure("labour_sources", "the works need no labour")
    );
    assert_eq!(
        sources(json!([{"kind": "hire"}, {"kind": "hire"}])),
        failure("labour_sources[1]", "the source is given twice")
    );
    assert_eq!(
        sources(json!([{"kind": "institution"}])),
        failure(
            "labour_sources[0]",
            "the keeper is not an actor that keeps an institutional household"
        )
    );
    let institution = |actor_kind: &str, fund: &str| {
        kept(json!({
            "keeper": {"kind": "fund", "actor_kind": actor_kind, "fund": fund},
            "labour_sources": [{"kind": "institution"}],
        }))
    };
    assert_eq!(institution("abbey", "cellarer"), Ok(()));
    assert_eq!(
        kept(json!({
            "keeper": {
                "kind": "fund", "actor_kind": "lord", "fund": "purse",
                "otherwise": {"actor_kind": "abbey", "fund": "cellarer"},
            },
            "labour_sources": [{"kind": "institution"}],
        })),
        Ok(())
    );
    assert_eq!(
        institution("lord", "purse"),
        failure(
            "labour_sources[0]",
            "the keeper is not an actor that keeps an institutional household"
        )
    );
    assert_eq!(
        sources(json!([{"kind": "owed"}])),
        failure(
            "labour_sources[0]",
            "no labour obligation is used on works of `extra`"
        )
    );
    assert_eq!(owed(json!({"labour_sources": [{"kind": "owed"}]})), Ok(()));
    assert_eq!(
        kept(json!({
            "cost": {"unit": "each", "labour": [{"occupation": "mower", "days": 1000}], "per_season": 1},
        })),
        failure(
            "labour_sources[0]",
            "no term of hire hires `mower` by the day or the piece"
        )
    );
    assert_eq!(
        sources(json!([{"kind": "contract", "establishment_kind": "workshop"}])),
        Ok(())
    );
    assert_eq!(
        sources(json!([{"kind": "contract", "establishment_kind": "lodge"}])),
        failure(
            "labour_sources[0].establishment_kind",
            "there is no kind of establishment `lodge`"
        )
    );
    let hungry = |values: Value| {
        sources(json!([{"kind": "hungry", "when": {"switch": "dearth", "values": values}}]))
    };
    assert_eq!(hungry(json!(["declared"])), Ok(()));
    assert_eq!(
        hungry(json!(["famine"])),
        failure(
            "labour_sources[0].when.values[0]",
            "`famine` is not a value of the switch `dearth`"
        )
    );
}

#[test]
fn the_sources_of_goods_are_needed_given_once_and_declared() {
    let goods = |good: &str, sources: Value| {
        kept(json!({
            "cost": {
                "unit": "each",
                "goods": [{"good": good, "quantity": 1000}],
                "labour": [{"occupation": "labourer", "days": 1000}],
                "per_season": 1,
            },
            "goods_sources": sources,
        }))
    };
    let straw = |sources: Value| goods("straw", sources);
    assert_eq!(
        kept(json!({"goods_sources": [{"kind": "stock"}]})),
        failure("goods_sources", "the works take no goods")
    );
    assert_eq!(
        straw(json!([{"kind": "stock"}, {"kind": "stock"}])),
        failure("goods_sources[1]", "the source is given twice")
    );
    let stock = |keeper: Value| {
        kept(json!({
            "cost": {
                "unit": "each",
                "goods": [{"good": "straw", "quantity": 1000}],
                "labour": [{"occupation": "labourer", "days": 1000}],
                "per_season": 1,
            },
            "keeper": keeper,
            "goods_sources": [{"kind": "stock"}],
        }))
    };
    assert_eq!(stock(json!({"kind": "holder"})), Ok(()));
    assert_eq!(
        stock(json!({"kind": "fund", "actor_kind": "commune", "fund": "chamber"})),
        Ok(())
    );
    assert_eq!(
        stock(json!({"kind": "none"})),
        failure(
            "goods_sources[0]",
            "the keeper is not a fund or a holder, so it has no stock"
        )
    );
    assert_eq!(
        goods(
            "wheat",
            json!([{"kind": "compulsion", "compulsion": "purveyance"}])
        ),
        Ok(())
    );
    assert_eq!(
        straw(json!([{"kind": "compulsion", "compulsion": "purveyance"}])),
        failure(
            "goods_sources[0].compulsion",
            "the works take no `wheat`, which `purveyance` buys"
        )
    );
    assert_eq!(
        straw(json!([{"kind": "compulsion", "compulsion": "plough-issue"}])),
        failure(
            "goods_sources[0].compulsion",
            "`plough-issue` is a compulsory sale, not a purchase"
        )
    );
    assert_eq!(
        straw(json!([{"kind": "compulsion", "compulsion": "corvee"}])),
        failure(
            "goods_sources[0].compulsion",
            "there is no compulsory purchase `corvee`"
        )
    );
    assert_eq!(straw(json!([{"kind": "levy", "levy": "champart"}])), Ok(()));
    assert_eq!(
        straw(json!([{"kind": "levy", "levy": "pontage"}])),
        failure(
            "goods_sources[0].levy",
            "`pontage` is stated in money, not taken in kind"
        )
    );
    assert_eq!(
        straw(json!([{"kind": "remittance", "remittance": "fee-farm"}])),
        failure(
            "goods_sources[0].remittance",
            "`fee-farm` is stated in money, not taken in kind"
        )
    );
    assert_eq!(
        straw(json!([{"kind": "remittance", "remittance": "host-service"}])),
        failure(
            "goods_sources[0].remittance",
            "`host-service` is owed wholly in days of labour"
        )
    );
    assert_eq!(
        straw(json!([{"kind": "levy", "levy": "murage"}])),
        failure("goods_sources[0].levy", "there is no levy `murage`")
    );
    assert_eq!(
        straw(json!([{"kind": "remittance", "remittance": "tribute"}])),
        failure(
            "goods_sources[0].remittance",
            "there is no remittance `tribute`"
        )
    );
}

#[test]
fn the_starters_are_given_once_and_only_a_building_is_built_privately() {
    let started = |form: Value, starters: Value| extra(form, json!({ "started_by": starters }));
    assert_eq!(
        started(
            building_form(json!({"shares": ["house"]})),
            json!(["command", "planned", "private"])
        ),
        Ok(())
    );
    assert_eq!(
        started(building_form(json!({})), json!(["command", "command"])),
        failure("started_by[1]", "`command` is given twice")
    );
    for starter in ["private", "own-home"] {
        assert_eq!(
            started(json!({"kind": "fortification"}), json!([starter])),
            failure(
                "started_by[0]",
                "the private building rule builds only building types"
            )
        );
    }
}

#[test]
fn a_work_at_a_point_is_not_kept_along_its_frontage() {
    let point = |keeper: Value| extra(json!({"kind": "point"}), json!({ "keeper": keeper }));
    assert_eq!(point(json!({"kind": "holder"})), Ok(()));
    assert_eq!(
        point(json!({"kind": "frontage"})),
        failure(
            "keeper",
            "a work at a point has no stretch along its holders' land"
        )
    );
}
