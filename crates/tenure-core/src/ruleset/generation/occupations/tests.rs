use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::document::Id;
use crate::ruleset::Ruleset;
use crate::ruleset::actors::tests::{fixture, load};

const FILE: &str = "generation.json";

/// The shares of a class's occupations.
fn shares(class: &str, shares: &[(&str, u32)]) -> Value {
    let shares = shares.iter();
    let shares: Vec<Value> = shares
        .map(|(id, share)| json!({"id": id, "share": share}))
        .collect();
    json!({"id": class, "shares": shares})
}

/// The fixture ruleset with `occupations` in place of its own.
fn files(occupations: Value) -> BTreeMap<String, Value> {
    let mut files = fixture();
    files.get_mut(FILE).unwrap()["priors"][0]["people"]["occupations"] = occupations;
    files
}

/// Loads the fixture ruleset with the shares of one class in place of its own.
fn given(class: &str, occupations: &[(&str, u32)]) -> Result<(), String> {
    load(&files(json!([shares(class, occupations)])))
}

/// The refusal of an occupation of a class.
fn refused(class: &str, occupation: &str, message: &str) -> Result<(), String> {
    Err(format!(
        "{FILE}: priors[0].people.occupations[{class}].shares[{occupation}].id: {message}"
    ))
}

/// The declaration `id` in the list `list` of the file `file`.
fn declaration<'a>(
    files: &'a mut BTreeMap<String, Value>,
    file: &str,
    list: &str,
    id: &str,
) -> &'a mut Value {
    let list = files.get_mut(file).unwrap()[list].as_array_mut().unwrap();
    list.iter_mut().find(|row| row["id"] == id).unwrap()
}

#[test]
fn a_class_and_an_occupation_are_given_once() {
    let artisan = shares("artisan", &[("baker", 1000)]);
    let error = load(&files(json!([artisan, artisan]))).unwrap_err();
    assert!(error.contains("`artisan` is declared twice"), "{error}");
    let error = given("artisan", &[("baker", 500), ("baker", 500)]).unwrap_err();
    assert!(error.contains("`baker` is declared twice"), "{error}");
}

#[test]
fn the_shares_of_a_class_come_to_the_whole() {
    let total = |total: u32| {
        Err(format!(
            "{FILE}: priors[0].people.occupations[artisan].shares: the shares come to {total}, \
             not 1000"
        ))
    };
    assert_eq!(given("artisan", &[("baker", 1000)]), Ok(()));
    assert_eq!(given("artisan", &[]), total(0));
    assert_eq!(
        given("artisan", &[("baker", 600), ("weaver", 399)]),
        total(999)
    );
    assert_eq!(
        given("artisan", &[("baker", 600), ("weaver", 401)]),
        total(1001)
    );
    assert_eq!(
        given("artisan", &[("baker", 1000), ("weaver", 0)]),
        Err(format!(
            "{FILE}: priors[0].people.occupations[artisan].shares[weaver].share: a share is at \
             least 1"
        ))
    );
}

#[test]
fn a_test_of_the_class_admits_the_occupation() {
    let no_test = |class: &str, occupation: &str| {
        let message =
            format!("no test of the class `{class}` admits a head who follows `{occupation}`");
        refused(class, occupation, &message)
    };
    assert_eq!(
        given("artisan", &[("porter", 1000)]),
        no_test("artisan", "porter")
    );
    // The poor are the households whose heads have no occupation.
    assert_eq!(
        given("poor", &[("porter", 1000)]),
        no_test("poor", "porter")
    );
    // One test of the great names the draper, and the other names no occupations.
    assert_eq!(given("great", &[("draper", 500), ("smith", 500)]), Ok(()));
    // A smallholder is one by a holding, whatever their occupation.
    assert_eq!(given("smallholder", &[("day-labourer", 1000)]), Ok(()));
}

#[test]
fn the_occupation_does_not_put_the_head_in_an_earlier_class() {
    let draper = [("draper", 1000)];
    assert_eq!(
        given("smallholder", &draper),
        refused(
            "smallholder",
            "draper",
            "following `draper` is enough to put a household in the class `notable`, which comes \
             before `smallholder`"
        )
    );
    // The great and the notable have the draper in a test, and that of the great needs wealth too.
    assert_eq!(given("notable", &draper), Ok(()));
    // An artisan has one of some statuses, so a baker need not be one.
    assert_eq!(given("smallholder", &[("baker", 1000)]), Ok(()));

    // The tests do not move a household out of a class that it is born into.
    let mut files = files(json!([shares("smallholder", &draper)]));
    let class = declaration(&mut files, "society.json", "classes", "smallholder");
    class.as_object_mut().unwrap().remove("tests");
    class["by_birth"] = json!(true);
    assert_eq!(load(&files), Ok(()));
}

#[test]
fn a_status_of_the_class_leaves_the_occupation_open() {
    let with_statuses = |changes: &[(&str, Value)], asked: Option<&str>| {
        let mut files = files(json!([shares("artisan", &[("weaver", 1000)])]));
        for (status, occupations) in changes {
            declaration(&mut files, "society.json", "statuses", status)["occupations"] =
                occupations.clone();
        }
        if let Some(asked) = asked {
            let class = declaration(&mut files, "society.json", "classes", "artisan");
            class["tests"][0]["statuses"] = json!([asked]);
        }
        load(&files)
    };
    let closed = refused(
        "artisan",
        "weaver",
        "every head of the class `artisan` holds a status that closes `weaver`",
    );
    let shut = json!({"closed": ["weaver"]});
    let open = json!({"open": ["weaver"]});
    let others = json!({"open": ["baker"]});

    // The free are the only ones of their dimension among the class's statuses.
    assert_eq!(with_statuses(&[("free", shut.clone())], None), closed);
    assert_eq!(with_statuses(&[("free", others.clone())], None), closed);
    assert_eq!(with_statuses(&[("free", open)], None), Ok(()));
    // An inhabitant may still follow it where a burgess may not.
    let burgess = [("burgess", shut.clone())];
    assert_eq!(with_statuses(&burgess, None), Ok(()));
    // The test asks for a burgess.
    assert_eq!(with_statuses(&burgess, Some("burgess")), closed);
    assert_eq!(with_statuses(&burgess, Some("inhabitant")), Ok(()));
    // The class names no status of the estates, so its heads are of any.
    let estates = |last: Value| {
        let shut = shut.clone();
        [
            ("commoner", shut.clone()),
            ("noble", shut),
            ("cleric", last),
        ]
    };
    assert_eq!(with_statuses(&estates(others), None), closed);
    assert_eq!(
        with_statuses(&estates(json!({"closed": ["baker"]})), None),
        Ok(())
    );
}

#[test]
fn an_adult_may_follow_the_occupation() {
    let with_groups = |groups: Value| {
        let mut files = files(json!([shares("artisan", &[("weaver", 1000)])]));
        declaration(&mut files, "work.json", "occupations", "weaver")["groups"] = groups;
        load(&files)
    };
    assert_eq!(with_groups(json!(["boy", "woman"])), Ok(()));
    assert_eq!(
        with_groups(json!(["boy", "girl"])),
        refused(
            "artisan",
            "weaver",
            "no labour group with adults may follow `weaver`"
        )
    );
}

#[test]
fn a_class_admits_an_occupation_by_the_statuses_of_the_head() {
    let mut files = files(json!([shares("artisan", &[("baker", 1000)])]));
    let shut = json!({"closed": ["weaver"]});
    declaration(&mut files, "society.json", "statuses", "noble")["occupations"] = shut;
    let artisan = declaration(&mut files, "society.json", "classes", "artisan");
    let weavers = json!({"occupations": ["weaver"], "statuses": ["burgess"]});
    artisan["tests"] = json!([weavers, {"occupations": ["baker"]}]);
    let admits = |files: &BTreeMap<String, Value>, class: &str, occupation: &str, held: &[&str]| {
        let files = files.iter();
        let files = files.map(|(name, json)| (name.clone(), json.to_string().into_bytes()));
        let ruleset = Ruleset::from_files(files).unwrap();
        let society = &ruleset.mechanisms.society;
        let held: Vec<_> = held.iter().map(|status| Id::new(status).unwrap()).collect();
        let held: Vec<_> = held.iter().collect();
        let class = society.classes.get(class).unwrap();
        class.admits(&Id::new(occupation).unwrap(), &held, society)
    };
    assert!(admits(&files, "artisan", "weaver", &["free", "burgess"]));
    assert!(!admits(
        &files,
        "artisan",
        "weaver",
        &["free", "inhabitant"]
    ));
    assert!(admits(&files, "artisan", "baker", &["free", "inhabitant"]));
    assert!(!admits(&files, "artisan", "porter", &["free", "burgess"]));
    // A burgess who is a noble holds a status that closes weaving.
    assert!(!admits(&files, "artisan", "weaver", &["noble", "burgess"]));

    // A draper is one of the notable, unless the class is taken by birth.
    assert!(!admits(&files, "smallholder", "draper", &["free"]));
    let class = declaration(&mut files, "society.json", "classes", "smallholder");
    class.as_object_mut().unwrap().remove("tests");
    class["by_birth"] = json!(true);
    assert!(admits(&files, "smallholder", "draper", &["free"]));
    assert!(!admits(&files, "smallholder", "weaver", &["noble"]));
}
