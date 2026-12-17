use serde_json::{Value, json};

use super::super::tests::{building_form, extra};

/// The fixture with a building type `extra` of thatch and wattle whose fields are given
/// `fields`.
fn costed(fields: Value) -> Result<(), String> {
    extra(building_form(json!({})), fields)
}

/// The fixture with a building type `extra` of thatch and wattle, built at the cost `cost`.
fn cost(cost: Value) -> Result<(), String> {
    costed(json!({ "cost": cost }))
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("settlements.json: works[extra].{field}: {message}"))
}

/// A cost of a day of a labourer's work, with `goods` and `labour` added.
fn with_inputs(goods: Value, labour: Value) -> Value {
    json!({"unit": "each", "goods": goods, "labour": labour, "per_season": 1})
}

#[test]
fn the_build_cost_gives_goods_or_labour_and_the_most_built_in_a_season() {
    assert_eq!(
        cost(json!({"unit": "metre", "per_season": 1})),
        failure("cost", "it gives neither goods nor labour")
    );
    let labour = json!([{"occupation": "labourer", "days": 1000}]);
    assert_eq!(
        cost(json!({"unit": "each", "labour": labour, "per_season": 0})),
        failure(
            "cost.per_season",
            "the most built in a season is at least 1"
        )
    );
    assert_eq!(
        cost(json!({"unit": "each", "labour": labour, "per_season": 1, "season": "summer"})),
        failure("cost.season", "there is no mark `summer`")
    );
    assert_eq!(
        cost(json!({"unit": "cubic-metre", "labour": labour, "per_season": 9, "season": "spring"})),
        Ok(())
    );
}

#[test]
fn the_goods_of_a_cost_are_declared_given_once_and_not_money() {
    assert_eq!(
        costed(json!({
            "cost": with_inputs(json!([{"good": "straw", "quantity": 1000}]), json!([])),
            "labour_sources": null,
        })),
        failure(
            "goods_sources",
            "the works take goods, but it gives no source of them"
        )
    );
    let sourced = |goods: Value| {
        costed(json!({
            "cost": with_inputs(goods, json!([])),
            "labour_sources": null,
            "goods_sources": [{"kind": "purchase"}],
        }))
    };
    assert_eq!(
        sourced(
            json!([{"good": "straw", "quantity": 1000}, {"good": "straw", "quantity": 1000, "material": "thatch"}])
        ),
        Ok(())
    );
    assert_eq!(
        sourced(json!([{"good": "straw", "quantity": 1000}, {"good": "straw", "quantity": 5}])),
        failure("cost.goods[1].good", "`straw` is given twice")
    );
    assert_eq!(
        sourced(json!([{"good": "stone", "quantity": 1000}])),
        failure("cost.goods[0].good", "there is no good `stone`")
    );
    assert_eq!(
        sourced(json!([{"good": "bath", "quantity": 1000}])),
        failure(
            "cost.goods[0].good",
            "`bath` is a flow good, which is not built with"
        )
    );
    assert_eq!(
        sourced(json!([{"good": "silver", "quantity": 1000}])),
        failure(
            "cost.goods[0].good",
            "`silver` is the money good, and no sum of money is a cost of its own"
        )
    );
    assert_eq!(
        sourced(json!([{"good": "straw", "quantity": 0}])),
        failure("cost.goods[0].quantity", "a quantity is at least 1, not 0")
    );
}

#[test]
fn the_labour_of_a_cost_is_of_declared_occupations_given_once() {
    let labour = |labour: Value| cost(with_inputs(json!([]), labour));
    assert_eq!(
        labour(
            json!([{"occupation": "labourer", "days": 1000}, {"occupation": "labourer", "days": 1}])
        ),
        failure("cost.labour[1].occupation", "`labourer` is given twice")
    );
    assert_eq!(
        labour(json!([{"occupation": "mason", "days": 1000}])),
        failure(
            "cost.labour[0].occupation",
            "there is no occupation `mason`"
        )
    );
    assert_eq!(
        labour(json!([{"occupation": "labourer", "days": 0}])),
        failure("cost.labour[0].days", "a number of days is at least 1")
    );
}

#[test]
fn a_material_of_an_input_is_one_the_building_type_allows() {
    let labour = |material: &str| {
        cost(with_inputs(
            json!([]),
            json!([{"occupation": "labourer", "days": 1000, "material": material}]),
        ))
    };
    assert_eq!(labour("thatch"), Ok(()));
    assert_eq!(labour("wattle-and-daub"), Ok(()));
    assert_eq!(
        labour("stone"),
        failure(
            "cost.labour[0].material",
            "the building type allows `stone` for neither its roof nor its walls"
        )
    );
    assert_eq!(
        extra(
            json!({"kind": "fortification"}),
            json!({"cost": with_inputs(json!([]), json!([{"occupation": "labourer", "days": 1000, "material": "stone"}]))}),
        ),
        failure(
            "cost.labour[0].material",
            "only a building type's inputs depend on a material"
        )
    );
}

#[test]
fn the_upkeep_and_restoration_are_goods_and_labour_or_a_share_of_the_cost() {
    let upkeep = |upkeep: Value| costed(json!({ "upkeep": upkeep }));
    assert_eq!(
        upkeep(json!({"kind": "fixed", "labour": [{"occupation": "labourer", "days": 10}]})),
        Ok(())
    );
    assert_eq!(
        upkeep(json!({"kind": "fixed"})),
        failure("upkeep", "it gives neither goods nor labour")
    );
    assert_eq!(
        upkeep(json!({"kind": "fixed", "labour": [{"occupation": "mason", "days": 10}]})),
        failure(
            "upkeep.labour[0].occupation",
            "there is no occupation `mason`"
        )
    );
    assert_eq!(
        upkeep(json!({"kind": "share", "share": 0})),
        failure("upkeep.share", "a share of the build cost is at least 1")
    );
    assert_eq!(
        upkeep(json!({"kind": "share", "share": 1001})),
        failure(
            "upkeep.share",
            "1001 is too large for a share of the build cost, which is at most 1000"
        )
    );
    let restore = |restore: Value| {
        costed(json!({
            "condition": {"fall": 100, "restore": restore, "scaled": 500, "failed": 100},
        }))
    };
    assert_eq!(
        restore(json!({"kind": "fixed", "labour": [{"occupation": "labourer", "days": 10}]})),
        Ok(())
    );
    assert_eq!(
        restore(json!({"kind": "share", "share": 0})),
        failure(
            "condition.restore.share",
            "a share of the build cost is at least 1"
        )
    );
}

#[test]
fn the_condition_falls_and_fails_below_the_level_of_scaling() {
    let condition = |fall: u32, scaled: u32, failed: u32| {
        costed(json!({
            "condition": {
                "fall": fall,
                "restore": {"kind": "share", "share": 300},
                "scaled": scaled,
                "failed": failed,
            },
        }))
    };
    assert_eq!(condition(1000, 1000, 0), Ok(()));
    assert_eq!(
        condition(0, 500, 100),
        failure("condition.fall", "a fall in a year is at least 1")
    );
    assert_eq!(
        condition(1001, 500, 100),
        failure(
            "condition.fall",
            "1001 is too large for a fall in a year, which is at most 1000"
        )
    );
    assert_eq!(
        condition(100, 0, 0),
        failure("condition.scaled", "a level of scaling is at least 1")
    );
    assert_eq!(
        condition(100, 500, 500),
        failure(
            "condition.failed",
            "500 is not below the level of scaling, 500"
        )
    );
}

#[test]
fn a_building_type_falls_to_ruin_in_years_by_the_material_of_its_walls() {
    let ruin = |ruin: Value| {
        extra(
            building_form(json!({
                "wall": {"allowed": ["wattle-and-daub", "timber"], "default": "timber"},
                "ruin": ruin,
            })),
            json!({}),
        )
    };
    let years = |years: Value| ruin(json!({"years": years, "rebuild": 500}));
    let both =
        json!([{"material": "timber", "years": 20}, {"material": "wattle-and-daub", "years": 5}]);
    assert_eq!(years(both), Ok(()));
    assert_eq!(
        years(json!([{"material": "timber", "years": 20}])),
        failure(
            "form.ruin.years",
            "it gives no years for walls of `wattle-and-daub`"
        )
    );
    assert_eq!(
        years(json!([{"material": "timber", "years": 20}, {"material": "timber", "years": 5}])),
        failure("form.ruin.years[1].material", "`timber` is given twice")
    );
    assert_eq!(
        years(json!([{"material": "thatch", "years": 20}])),
        failure(
            "form.ruin.years[0].material",
            "the building type does not allow `thatch` for its walls"
        )
    );
    assert_eq!(
        years(
            json!([{"material": "timber", "years": 0}, {"material": "wattle-and-daub", "years": 5}])
        ),
        failure(
            "form.ruin.years[0].years",
            "a number of years is at least 1"
        )
    );
    let rebuild = |rebuild: u32| {
        ruin(json!({
            "years": [{"material": "timber", "years": 20}, {"material": "wattle-and-daub", "years": 5}],
            "rebuild": rebuild,
        }))
    };
    assert_eq!(
        rebuild(0),
        failure(
            "form.ruin.rebuild",
            "a share of the build cost is at least 1"
        )
    );
    assert_eq!(
        rebuild(1000),
        failure(
            "form.ruin.rebuild",
            "1000 is too large for a share of the build cost, which is at most 999"
        )
    );
}
