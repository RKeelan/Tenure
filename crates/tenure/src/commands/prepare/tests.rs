use std::fs;

use serde_json::Value;
use tenure_buildings::catalogue::read;
use tenure_buildings::site::Site;
use tenure_town::town::{Area, Work};

use super::*;

fn trial(name: &str, check: impl FnOnce(&mut Args, &mut Tileset)) {
    let dir = std::env::temp_dir().join(format!("tenure-prepare-{name}-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut args = Args {
        tileset: dir.join("tileset"),
        example: Some(Example::Weavers),
        output: dir.join("town"),
        basis: dir.join("basis"),
        rome: dir.join("rome"),
    };
    fs::create_dir(&args.basis).unwrap();
    for name in ["basis_transcoder.js", "basis_transcoder.wasm"] {
        fs::write(args.basis.join(name), name).unwrap();
    }
    let ruleset = "high-medieval-france";
    tileset::example(&args.tileset, ruleset);
    let mut tileset = tileset::read(&args.tileset, ruleset).unwrap();
    check(&mut args, &mut tileset);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn missing_french_landmarks_are_a_tileset_error() {
    trial("landmarks", |args, _| {
        args.example = None;
        let error = run(args).err().unwrap();
        assert_eq!(error.kind, ErrorKind::InvalidTileset);
        assert!(error.message.contains("parish-church"), "{error}");
        assert!(!args.output.exists());
    });
}

#[test]
fn prepares_a_roman_survey_from_disk() {
    trial("rome", |args, _| {
        args.example = Some(Example::Rome);
        tileset::example(&args.tileset, "imperial-rome");
        let layers = args.rome.join("authored");
        fs::create_dir_all(&layers).unwrap();
        for name in [
            "structures",
            "establishments",
            "parcels",
            "street-nodes",
            "street-segments",
            "fortifications",
            "water",
        ] {
            fs::write(layers.join(format!("{name}.jsonl")), "").unwrap();
        }
        let report = run(args).unwrap();
        assert_eq!(report.json["ordinary_structures"], 0);
        let town: Town = read(&fs::read_to_string(args.output.join("city.json")).unwrap()).unwrap();
        assert_eq!(town.ruleset, "imperial-rome");
        assert_eq!(town.views.keys().next(), Some("Town"));
        args.example = Some(Example::Weavers);
        assert_eq!(run(args).err().unwrap().kind, ErrorKind::InvalidTileset);
    });
}

#[test]
fn writes_a_readable_town_and_package_with_their_assets() {
    trial("files", |args, tileset| {
        fs::write(args.tileset.join("roof_1.ktx2"), b"image").unwrap();
        tileset.textures = vec!["roof_1.ktx2".into(), "roof_1.ktx2".into()];
        let town = Town {
            city: "city".into(),
            ruleset: tileset.package.id.clone(),
            views: Names::new(vec![("West".into(), [1.0; 6]), ("East".into(), [2.0; 6])]).unwrap(),
            finishes: read(r#"{"ash":25}"#).unwrap(),
            ..Town::default()
        };
        for _ in 0..2 {
            let report = prepare(args, tileset, &town, vec!["notice".into()]).unwrap();
            assert_eq!(report.json["assets"], 1);
            assert_eq!(
                report.json["warnings"],
                json!(["notice", "Unknown finish \"ash\" in the town's factors"])
            );
            assert!(report.text.contains("0 ordinary structures"));
            let contents = |name: &str| fs::read_to_string(args.output.join(name)).unwrap();
            assert_eq!(contents("roof_1.ktx2"), "image");
            assert_eq!(contents("basis_transcoder.wasm"), "basis_transcoder.wasm");
            assert_eq!(contents("basis_transcoder.js"), "basis_transcoder.js");
            assert_eq!(
                read::<Package>(&contents("package.json")).unwrap(),
                tileset.package
            );
            let text = contents("city.json");
            assert_eq!(read::<Town>(&text).unwrap(), town);
            assert!(text.find("West") < text.find("East"));
        }
    });
}

#[test]
fn checks_the_buildings_before_writing() {
    trial("buildings", |args, tileset| {
        let mut town = Town {
            sites: vec![Site {
                id: "barn-1".into(),
                kind: "barn".into(),
                ..Site::default()
            }],
            ..Town::default()
        };
        let error = prepare(args, tileset, &town, vec![]).err().unwrap();
        assert!(
            error
                .message
                .starts_with("Unplanned buildings: {\"barn\":\"barn-1 ")
        );
        assert!(!args.output.exists());
        town.sites.clear();
        town.works.push(Work::Area(Area {
            id: "path".into(),
            kind: "mud".into(),
            ring: vec![],
            height: 1.0,
            banks: false,
        }));
        let error = prepare(args, tileset, &town, vec![]).err().unwrap();
        assert_eq!(error.message, "Missing surface mud");
    });
}

#[test]
fn a_missing_or_invalid_asset_leaves_the_existing_town_alone() {
    trial("missing", |args, tileset| {
        fs::create_dir(&args.output).unwrap();
        let file = args.output.join("city.json");
        fs::write(&file, "{}").unwrap();
        for name in [
            "mesh.glb",
            "mesh/part.glb",
            "a.b.glb",
            ".ktx2",
            "map.jpg",
            "../city.json",
        ] {
            tileset.textures = vec![name.into()];
            let error = prepare(args, tileset, &Town::default(), vec![])
                .err()
                .unwrap();
            assert_eq!(error.kind, ErrorKind::InvalidTileset, "{name}");
            assert_eq!(fs::read_to_string(&file).unwrap(), "{}");
        }
        tileset.textures.clear();
        fs::remove_file(args.basis.join("basis_transcoder.wasm")).unwrap();
        let error = prepare(args, tileset, &Town::default(), vec![])
            .err()
            .unwrap();
        assert_eq!(error.kind, ErrorKind::InvalidArgument);
        assert_eq!(fs::read_to_string(file).unwrap(), "{}");
    });
}

#[test]
fn optional_fields_are_absent_in_the_clients_json() {
    let town: Town = read(r#"{
        "city":"village","ruleset":"demo","reservations":[],
        "sites":[{"id":"barn","kind":"barn","seed":1,"ring":[],"floor":0,"height":4,
            "roof":"tile","wall":"stone","entrances":[{"stop":{"segment":"road","side":"left","offset":4}}]}],
        "works":[{"id":"bench","kind":"bench","axis":[1,0],"position":[3,4,0]}]
    }"#).unwrap();
    let text = serde_json::to_string(&town).unwrap();
    let value: Value = read(&text).unwrap();
    assert!(!text.contains("null"));
    assert!(value["sites"][0]["entrances"][0].get("match").is_none());
    assert!(value["works"][0].get("scale").is_none());
    assert_eq!(read::<Town>(&text).unwrap(), town);
}
