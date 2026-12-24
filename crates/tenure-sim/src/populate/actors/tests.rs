use super::super::PopulateError;
use super::super::tests::{Filled, Town, id};

/// The funds of each actor of a filled town, by the names that the document and the ruleset give
/// them.
fn funds(town: &Town, filled: &Filled) -> Vec<(String, Vec<String>)> {
    let actors = &filled.populated.actors;
    let kinds = &town.ruleset.mechanisms.actors.actors;
    let of_actor = |actor| {
        let row = actors.actors().table().get(actor).unwrap();
        let features = &filled.layers.actors.actors;
        let kind = kinds.iter().nth(usize::from(row.kind)).unwrap();
        assert_eq!(features.get(row.feature).unwrap().1.kind, kind.id);
        let funds = actors.funds_of(actor).map(|fund| {
            let fund = actors.funds().table().get(fund).unwrap();
            assert_eq!(fund.actor, actor);
            let fund = kind.funds.iter().nth(usize::from(fund.position));
            fund.unwrap().id.to_string()
        });
        let funds = funds.collect();
        (features.id(row.feature).unwrap().to_string(), funds)
    };
    let index = actors.actors().index();
    index.iter().map(|(_, actor)| of_actor(actor)).collect()
}

fn named(expected: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
    let names = |names: &[&str]| names.iter().map(|&name| name.to_owned()).collect();
    let expected = expected.iter();
    expected
        .map(|(actor, funds)| ((*actor).to_owned(), names(funds)))
        .collect()
}

#[test]
fn each_actor_of_a_reference_town_has_the_funds_of_its_kind_unless_it_is_seated_outside() {
    let town = Town::named("high-medieval-france");
    let expected: [(&str, &[&str]); 12] = [
        ("chapter", &[]),
        ("commune", &["town-chest"]),
        ("crown", &[]),
        ("east-village-parish", &["tithe-store"]),
        ("hill-village-parish", &["tithe-store"]),
        ("lordship", &["lordship-chest"]),
        ("parish", &["tithe-store"]),
        ("priory", &["priory-chest"]),
        ("vale-lordship", &["lordship-chest"]),
        ("vale-village-parish", &["tithe-store"]),
        ("west-village-parish", &["tithe-store"]),
        ("wood-village-parish", &["tithe-store"]),
    ];
    assert_eq!(funds(&town, &town.fill(1).unwrap()), named(&expected));

    let town = Town::named("imperial-rome");
    let expected: [(&str, &[&str]); 3] = [
        ("augustales", &["cult-chest"]),
        ("emperor", &[]),
        (
            "municipality",
            &["town-chest", "grain-relief", "tribute-chest"],
        ),
    ];
    assert_eq!(funds(&town, &town.fill(1).unwrap()), named(&expected));
}

#[test]
fn an_actor_seated_in_the_city_has_every_fund_of_its_kind() {
    let mut town = Town::named("imperial-rome");
    let seat = r#""kind":"emperor","outside":true"#;
    town.replace("actors", seat, r#""kind":"emperor""#);
    let funds = funds(&town, &town.fill(1).unwrap());
    let emperor = funds.into_iter().find(|(actor, _)| actor == "emperor");
    let kinds = &town.ruleset.mechanisms.actors.actors;
    let kind = kinds.get("emperor").unwrap();
    let expected: Vec<_> = kind.funds.iter().map(|fund| fund.id.to_string()).collect();
    assert_eq!(expected.len(), 6);
    assert_eq!(emperor.unwrap().1, expected);
}

#[test]
fn an_actor_of_a_kind_that_the_ruleset_does_not_declare_is_refused() {
    let mut town = Town::named("high-medieval-france");
    town.replace("actors", r#""kind":"priory""#, r#""kind":"camp""#);
    let error = PopulateError::Undeclared {
        what: "kind of actor",
        id: id("camp"),
    };
    assert_eq!(town.fill(1).err(), Some(error));
}
