use std::fs;

use serde_json::json;

use super::*;

pub fn example(folder: &Path, ruleset: &str) {
    let manifest = json!({
        "format": 1, "id": ruleset,
        "far":"far.json", "materials":"materials.json", "parts":"parts.json",
        "buildings":"buildings.json", "works":"works.json", "landmarks":"landmarks.json",
        "limits":{"near":1500,"middle":200,"materials":5},
        "fallback":{"wall":"stone","roof":"tile","ground":"earth"}
    });
    fs::create_dir_all(folder).unwrap();
    fs::write(folder.join("tileset.json"), manifest.to_string()).unwrap();
    for name in ["parts", "buildings", "works", "landmarks"] {
        fs::write(folder.join(format!("{name}.json")), "{}").unwrap();
    }
    fs::write(
        folder.join("materials.json"),
        r#"{"roof":{},"wall":{},"surfaces":{}}"#,
    )
    .unwrap();
    fs::write(
        folder.join("far.json"),
        r#"{"roof":{},"wall":{},"groups":[]}"#,
    )
    .unwrap();
}

fn trial(name: &str, test: impl FnOnce(&Path)) {
    let folder = std::env::temp_dir().join(format!("tenure-tileset-{name}-{}", std::process::id()));
    fs::create_dir(&folder).unwrap();
    example(&folder, "town");
    test(&folder);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn catalogues_replace_paths_in_the_manifest() {
    trial("catalogues", |dir| {
        let read = |name: &str| fs::read_to_string(dir.join(name)).unwrap();
        let write = |name: &str, text: &str| fs::write(dir.join(name), text).unwrap();
        let mut manifest: Value = serde_json::from_str(&read("tileset.json")).unwrap();
        let mut expected = manifest.clone();
        for name in CATALOGUES {
            let key = name.to_ascii_lowercase();
            if let Some(path) = manifest[&key].as_str() {
                expected[key] = serde_json::from_str(&read(path)).unwrap();
            }
        }
        let tileset = super::read(dir, "town").unwrap();
        assert_eq!(tileset.package.id, "town");
        assert_eq!(tileset.landmarks, json!({}));
        assert_eq!(
            serde_json::from_str::<Value>(&tileset.data).unwrap(),
            expected
        );
        assert!(
            super::read(dir, "another")
                .err()
                .unwrap()
                .contains("Expected a tileset for another")
        );

        fs::create_dir(dir.join("shelves")).unwrap();
        manifest["library"] = json!("shelves/library.json");
        write("tileset.json", &manifest.to_string());
        write("shelves/library.json", r#"{"rows":{}}"#);
        let materials = r#"{"roof":{"tile":"red","slate":"grey"},"wall":{},"surfaces":{}}"#;
        write("materials.json", materials);
        write("landmarks.json", r#"{"kinds":{"building":["hall"]}}"#);
        let tileset = super::read(dir, "town").unwrap();
        let merged: Value = serde_json::from_str(&tileset.data).unwrap();
        assert_eq!(merged["library"], json!({"rows":{}}));
        assert_eq!(merged["landmarks"], tileset.landmarks);
        assert!(tileset.data.contains(materials));
        assert_eq!(
            tileset
                .package
                .catalogue
                .materials
                .roof
                .keys()
                .collect::<Vec<_>>(),
            ["tile", "slate"]
        );
    });
}

#[test]
fn images_follow_the_surfaces_in_the_catalogue() {
    trial("textures", |dir| {
        let surface = |first, second| {
            let image = |path| {
                json!({
                    "path": path, "width": 1, "height": 1, "mips": 1, "bytes": 1, "encoding": "UASTC"
                })
            };
            json!({
                "colour": [1,1,1], "roughness": 1, "metalness": 0, "opacity": 1,
                "alpha": "opaque", "cutoff": 0, "emissive": [0,0,0], "strength": 0, "wrap": "clamp",
                "baseColour": image(first), "normal": image(second), "orm": image("stone.ktx2")
            })
        };
        let materials = format!(
            r#"{{"roof":{{}},"wall":{{}},"surfaces":{{"wall":{},"floor":{}}}}}"#,
            surface("wall.ktx2", "wall-n.ktx2"),
            surface("floor.ktx2", "floor-n.ktx2"),
        );
        fs::write(dir.join("materials.json"), materials).unwrap();
        let tileset = read(dir, "town").unwrap();
        assert_eq!(
            tileset.textures,
            [
                "wall.ktx2",
                "wall-n.ktx2",
                "stone.ktx2",
                "floor.ktx2",
                "floor-n.ktx2",
                "stone.ktx2"
            ]
        );
    });
}

#[test]
fn checks_the_manifest_before_opening_its_catalogues() {
    trial("manifest", |dir| {
        let path = dir.join("tileset.json");
        let original: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        fs::remove_file(dir.join("buildings.json")).unwrap();
        for (field, invalid) in [
            ("format", json!(2)),
            ("id", json!("con")),
            ("works", json!("../works.json")),
            ("other", json!(1)),
        ] {
            let mut manifest = original.clone();
            manifest[field] = invalid;
            fs::write(&path, manifest.to_string()).unwrap();
            let error = read(dir, "town").err().unwrap();
            assert!(error.starts_with("tileset.json"), "{error}");
        }
    });
}

#[test]
fn each_catalogue_uses_its_own_schema() {
    trial("schema", |dir| {
        let path = dir.join("tileset.json");
        let mut manifest: Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        manifest["library"] = json!("library.json");
        fs::write(&path, manifest.to_string()).unwrap();
        fs::write(dir.join("library.json"), "{}").unwrap();
        for (key, invalid) in [
            ("buildings", json!({"house":[]})),
            (
                "materials",
                json!({"roof":{},"wall":{},"surfaces":{"earth":{"roughness":2}}}),
            ),
            ("parts", json!({"door":{"stretch":["y","y"]}})),
            (
                "works",
                json!({"gate":{"draw":{"operation":"place","part":"post"},"limits":{"near":0}}}),
            ),
            ("landmarks", json!({"kinds":{"house":["hall","hall"]}})),
            (
                "far",
                json!({"roof":{},"wall":{"stone":"grey"},"groups":[]}),
            ),
            ("library", json!({"rows":{"courses":[]}})),
        ] {
            let name = format!("{key}.json");
            let path = dir.join(&name);
            let original = fs::read(&path).unwrap();
            fs::write(&path, invalid.to_string()).unwrap();
            let error = read(dir, "town").err().unwrap();
            assert!(error.starts_with(&name), "{name}: {error}");
            fs::write(&path, original).unwrap();
        }
    });
}

#[test]
fn shows_the_failing_field_inside_a_rule() {
    trial("rule", |dir| {
        let source = include_str!("../../../../docs/examples/tileset/france.json");
        let rule = source.replacen("\"principal\"", "\"front\"", 1);
        fs::write(dir.join("buildings.json"), rule).unwrap();
        let error = read(dir, "town").err().unwrap();
        assert!(
            error.starts_with("buildings.json/house/0/storeys/1/jetty/edge:"),
            "{error}"
        );
        assert!(
            error.contains("principal") && error.contains("street"),
            "{error}"
        );
        fs::write(
            dir.join("buildings.json"),
            json!(["x".repeat(2000)]).to_string(),
        )
        .unwrap();
        let error = read(dir, "town").err().unwrap();
        assert!(error.len() < 100 && error.contains("object"), "{error}");
    });
}

#[test]
fn a_bad_part_does_not_change_the_operation() {
    trial("part", |dir| {
        let work = json!({"gate": {"draw": {"operation":"place", "part":"Bad Part"}}});
        fs::write(dir.join("works.json"), work.to_string()).unwrap();
        let error = read(dir, "town").err().unwrap();
        assert!(error.starts_with("works.json/gate/draw/part:"), "{error}");
    });
}

#[test]
fn missing_fields_are_reported_for_the_chosen_operation() {
    trial("repeat", |dir| {
        let work = json!({"fence": {"draw": {"operation":"repeat", "part":"post", "spacing":2}}});
        fs::write(dir.join("works.json"), work.to_string()).unwrap();
        let error = read(dir, "town").err().unwrap();
        assert!(
            error.starts_with("works.json/fence/draw:") && error.contains("maximum"),
            "{error}"
        );
    });
}

fn missing_field(field: &str) {
    trial(field, |dir| {
        let mut rules: Value = serde_json::from_str(include_str!(
            "../../../../docs/examples/tileset/france.json"
        ))
        .unwrap();
        rules["house"][0].as_object_mut().unwrap().remove(field);
        fs::write(dir.join("buildings.json"), rules.to_string()).unwrap();
        let error = read(dir, "town").err().unwrap();
        assert!(
            error.starts_with("buildings.json/house/0:") && error.contains(field),
            "{error}"
        );
    });
}

#[test]
fn a_plain_rule_with_a_missing_roof_does_not_need_grades() {
    missing_field("roof");
}

#[test]
fn a_missing_layout_is_reported_before_its_conditional_fields() {
    missing_field("layout");
}

#[test]
fn a_misspelled_layout_is_reported_before_its_bays() {
    trial("hall", |dir| {
        let mut rules: Value = serde_json::from_str(include_str!(
            "../../../../docs/examples/tileset/france.json"
        ))
        .unwrap();
        rules["market-hall"][0]["layout"] = json!("hal");
        fs::write(dir.join("buildings.json"), rules.to_string()).unwrap();
        let error = read(dir, "town").err().unwrap();
        assert!(
            error.starts_with("buildings.json/market-hall/0/layout:"),
            "{error}"
        );
    });
}

#[test]
fn a_partial_gallery_is_missing_its_fraction_and_position() {
    trial("gallery", |dir| {
        let mut rules: Value =
            serde_json::from_str(include_str!("../../../../docs/examples/tileset/rome.json"))
                .unwrap();
        rules["insula"][0]["rows"][1]["gallery"]["choices"][0] =
            json!({"weight":1,"form":"partial"});
        fs::write(dir.join("buildings.json"), rules.to_string()).unwrap();
        let error = read(dir, "town").err().unwrap();
        assert!(
            error.starts_with("buildings.json/insula/0/rows/1/gallery/choices/0:")
                && (error.contains("fraction") || error.contains("position")),
            "{error}"
        );
    });
}

#[test]
fn a_graded_rule_with_stray_fields_does_not_need_a_layout() {
    trial("graded", |dir| {
        let source = include_str!("../../../../docs/examples/tileset/france.json");
        let mut rules: Value = serde_json::from_str(source).unwrap();
        let plan = &mut rules["house"][0];
        plan.as_object_mut().unwrap().remove("when");
        let graded = json!({"house": [{
            "grades": [{"weight": 1, "plan": plan}],
            "limits": {"near": 4500},
            "reductions": ["bands"]
        }]});
        fs::write(dir.join("buildings.json"), graded.to_string()).unwrap();
        let error = read(dir, "town").err().unwrap();
        assert!(
            error.starts_with("buildings.json/house/0:")
                && error.contains("limits")
                && error.contains("reductions"),
            "{error}"
        );
    });
}

#[test]
fn a_complete_plain_rule_reports_stray_grades() {
    trial("plain", |dir| {
        let source = include_str!("../../../../docs/examples/tileset/france.json");
        let mut rules: Value = serde_json::from_str(source).unwrap();
        rules["house"][0]["grades"] = json!([]);
        fs::write(dir.join("buildings.json"), rules.to_string()).unwrap();
        let error = read(dir, "town").err().unwrap();
        assert!(
            error.starts_with("buildings.json/house/0:") && error.contains("grades"),
            "{error}"
        );
    });
}

#[test]
fn checks_bytes_before_decoding_partial_utf8() {
    trial("encoding", |dir| {
        fs::write(dir.join("members.json"), "\"é\"").unwrap();
        let mut budget = Budget {
            plain: 1,
            compressed: 100,
        };
        let error = budget.read(dir, "members.json").unwrap_err();
        assert_eq!(error, "Tileset catalogues exceed 4 MB");
    });
}

#[test]
fn refuses_duplicate_names_and_numbers_outside_the_exact_range() {
    for document in [
        r#"[{"name":"a","\u006eame":"b"}]"#,
        "9007199254740992",
        "-9007199254740992",
        "1e16",
        "1e999",
        "{} []",
    ] {
        assert!(document::read(document).is_err(), "{document}");
    }
    let text = "[9007199254740991,-9007199254740991,-0,1e-9,true,null]";
    assert_eq!(
        document::read(text).unwrap(),
        serde_json::from_str::<Value>(text).unwrap()
    );
}

#[test]
fn no_device_names_aliases_or_escapes() {
    trial("paths", |dir| {
        assert!(file(dir, "far.json").is_ok());
        for name in [
            "",
            ".",
            "./far.json",
            "../far.json",
            "/far.json",
            r"C:\far.json",
            "far.json.",
            "nested//item",
            "COM1.glb",
            "nul",
            "aux.json",
            "con.json",
        ] {
            assert!(file(dir, name).is_err(), "{name}");
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(dir.join("far.json"), dir.join("alias")).unwrap();
            assert!(file(dir, "alias").is_err());
        }
    });
}

#[test]
fn both_byte_budgets_apply_to_the_sum_of_the_files() {
    trial("limits", |dir| {
        for (plain, compressed, message) in [(3, 100, "4 MB"), (100, 30, "1 MB")] {
            let mut budget = Budget { plain, compressed };
            budget.read(dir, "buildings.json").unwrap();
            let error = budget.read(dir, "parts.json").unwrap_err();
            assert!(error.contains(message), "{error}");
        }
    });
}
