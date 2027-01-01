//! Compare whole surveys with the towns, notices and errors recorded by `record-project.ts`.

use std::fmt::Debug;

use serde::Deserialize;
use tenure_buildings::catalogue::Part;
use tenure_buildings::names::Names;
use tenure_town::town::Town;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

use crate::project::{Fixture, project};
use crate::recordings::chosen;

#[derive(Deserialize)]
struct Recording {
    fixture: Fixture,
    parts: Option<Names<Part>>,
    town: Option<Town>,
    error: Option<String>,
    #[serde(default)]
    notices: Vec<[String; 2]>,
}

fn equal<T: Debug + PartialEq>(a: &T, b: &T, place: &str) {
    assert_eq!(a, b, "{place}");
    // The sign of zero survives the recording and Debug, but ordinary equality ignores it.
    assert_eq!(format!("{a:?}"), format!("{b:?}"), "{place}");
}

/// Compare the long lists separately so a failure shows just the first difference.
fn compare<T: Debug + PartialEq>(
    found: &mut Vec<T>,
    expected: &mut Vec<T>,
    town: usize,
    kind: &str,
) {
    assert_eq!(found.len(), expected.len(), "town {town}, number of {kind}");
    for (i, (a, b)) in found.drain(..).zip(expected.drain(..)).enumerate() {
        equal(&a, &b, &format!("town {town}, {kind}[{i}]"));
    }
}

#[test]
fn projects_match() {
    let cases: Vec<Recording> = chosen("project", include_str!("../tests/recordings/project.json"));
    for (i, case) in cases.into_iter().enumerate() {
        let (mut found, notices) = match project(case.fixture, case.parts.as_ref()) {
            Ok(result) => result,
            Err(e) => {
                assert_eq!(Some(e.to_string()), case.error, "town {i}");
                continue;
            }
        };
        assert_eq!(case.error, None, "town {i} succeeded");
        let mut recorded = case.town.expect("Missing projected town");
        let notices: Vec<_> = notices.into_iter().map(|n| [n.owner, n.message]).collect();
        assert_eq!(notices, case.notices, "town {i}");
        compare(&mut found.sites, &mut recorded.sites, i, "sites");
        compare(&mut found.works, &mut recorded.works, i, "works");
        compare(&mut found.parcels, &mut recorded.parcels, i, "parcels");
        equal(&found, &recorded, &format!("town {i}"));
    }
}
