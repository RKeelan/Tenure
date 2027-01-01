//! Compare two exports made from the same local tileset. The artworks are supplied separately.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;
use tenure_buildings::catalogue::read;
use tenure_town::package::Package;
use tenure_town::town::Town;

/// Bun's trigonometry and Rust's can differ in the last bits of a coordinate. All decisions,
/// including the order of elements in an array, have to match.
fn compare(a: &Value, b: &Value, path: &str, tolerance: f64) {
    match (a, b) {
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}");
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                compare(a, b, &format!("{path}/{i}"), tolerance);
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            assert_eq!(a.len(), b.len(), "{path}");
            for (key, a) in a {
                let b = b.get(key).unwrap_or_else(|| panic!("Missing {path}/{key}"));
                compare(a, b, &format!("{path}/{key}"), tolerance);
            }
        }
        (Value::Number(a), Value::Number(b)) => {
            assert!(
                (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() <= tolerance,
                "{path}: {a} != {b}"
            );
        }
        _ => assert_eq!(a, b, "{path}"),
    }
}

fn files(folder: &Path) -> BTreeSet<String> {
    fs::read_dir(folder)
        .unwrap()
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .collect()
}

#[test]
fn prepared_towns_match() {
    let Some(bun) = std::env::var_os("TENURE_BUN_TOWN") else {
        return;
    };
    let rust =
        std::env::var_os("TENURE_RUST_TOWN").expect("Set TENURE_RUST_TOWN with TENURE_BUN_TOWN");
    let (a, b) = (Path::new(&bun), Path::new(&rust));
    let files = files(a);
    assert_eq!(files, self::files(b));
    for name in [
        "city.json",
        "package.json",
        "basis_transcoder.js",
        "basis_transcoder.wasm",
    ] {
        assert!(files.contains(name), "Missing {name}");
    }
    for name in files {
        let (a, b) = (a.join(&name), b.join(&name));
        match name.as_str() {
            "city.json" => {
                let town = |path| read::<Town>(&fs::read_to_string(path).unwrap()).unwrap();
                let (a, b) = (town(a), town(b));
                assert_eq!(
                    a.views.keys().collect::<Vec<_>>(),
                    b.views.keys().collect::<Vec<_>>()
                );
                compare(
                    &serde_json::to_value(a).unwrap(),
                    &serde_json::to_value(b).unwrap(),
                    &name,
                    1e-9,
                );
            }
            "package.json" => {
                let (a, b) = (
                    fs::read_to_string(a).unwrap(),
                    fs::read_to_string(b).unwrap(),
                );
                assert!(
                    read::<Package>(&a).unwrap() == read::<Package>(&b).unwrap(),
                    "Catalogue or order differs"
                );
                compare(&read(&a).unwrap(), &read(&b).unwrap(), &name, 0.0);
            }
            _ => assert!(fs::read(a).unwrap() == fs::read(b).unwrap(), "{name}"),
        }
    }
}
