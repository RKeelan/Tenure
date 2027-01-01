//! A deterministic market town for testing a French tileset. The export includes
//! the authored layers and design data that are outside the layer schemas.

use super::{Block, Building, Face, Holder, Layout, Lot, Street, Tenancy, Town, Water, WaterSite};
use serde_json::{Value, json};
use std::{collections::BTreeMap, error::Error};
use tenure_core::{
    document::{Id, ParsedDocument},
    geom::Point,
    layers::{LAYERS, Layers},
    query::starting_bands,
    random::text_key,
    ruleset::Ruleset,
    validate::validate,
};

const CITY: &str = "french-market-town";
type Records = BTreeMap<String, Vec<Value>>;

fn building(kind: &str, height: u32, depth: u32) -> Lot {
    Lot::new().building(Building::new(kind, height).depth(depth))
}

/// The lot held by a household of `class` that lives there or uses it.
fn owned(lot: Lot, class: &str) -> Lot {
    let holder = Holder::open_to("owner-occupied", class);
    lot.held(Tenancy::new("burgage", holder))
}

fn grid() -> Town {
    let street = |(n, at)| {
        let street = Street::new(format!("street-{n}"), at, 60, "road");
        if [3, 9, 10].contains(&n) {
            street.work("paving")
        } else {
            street
        }
    };
    let river = WaterSite::Line {
        line: vec![Point::new(-15000, -620), Point::new(15000, -620)],
        width: 560,
    };
    let wells = [
        (1850, 1000),
        (2280, 1140),
        (1410, 630),
        (3110, 1580),
        (360, 2110),
    ];
    let mut water = vec![Water::new("river", river).id("river")];
    water.extend(wells.into_iter().enumerate().map(|(i, (x, y))| {
        Water::new("well", WaterSite::Point(Point::new(x, y)))
            .id(format!("well-{i}"))
            .work("well")
    }));
    let mut town = Town {
        north_south: [0, 600, 1160, 1720, 2430, 2990, 3550]
            .into_iter()
            .enumerate()
            .map(street)
            .collect(),
        east_west: [0, 420, 840, 1260, 1900, 2320]
            .into_iter()
            .enumerate()
            .map(|(n, at)| street((n + 7, at)))
            .collect(),
        water,
        ..Town::default()
    };
    let farmers = "substantial-peasants";
    for row in 0..5 {
        for col in 0..6 {
            let row_of = |lots| Layout::Row {
                face: Face::South,
                lots,
            };
            let blank = |name| Lot::new().id(name);
            let layout = match (col, row) {
                (2, 2) | (3, 3) => Layout::Row {
                    face: Face::West,
                    lots: vec![blank(if col == 2 { "churchyard" } else { "cloister" })],
                },
                (3, 2) => row_of(vec![
                    blank("market-west").width(220),
                    building("market-hall", 1382, 320).width(180),
                    blank("market-east"),
                ]),
                (2, 3) => row_of(vec![
                    blank("burial-ground").width(180),
                    building("parish-church", 1250, 220).width(100),
                    blank("green").width(40),
                    building("religious-house", 1390, 100),
                ]),
                (3, 1) => row_of(vec![
                    building("town-hall", 1310, 90).width(200),
                    blank("court").width(60),
                    owned(building("great-house", 1310, 100).width(190), "great"),
                    blank("lane").width(50),
                    building("granary", 1290, 200).width(100),
                    building("bakehouse", 575, 80),
                ]),
                (0, 3) => row_of(vec![
                    building("hospital", 1230, 80).width(360),
                    blank("garden"),
                ]),
                (5, 4) => row_of(vec![
                    owned(building("farmhouse", 1060, 80).width(120), farmers),
                    blank("farmyard").width(40),
                    owned(building("barn", 1230, 300).width(100), farmers),
                    blank("field").width(60),
                    owned(building("cottage", 765, 70).width(90), "smallholders"),
                    owned(building("cottage", 765, 70), "smallholders"),
                ]),
                _ => {
                    let count = [9, 8, 8, 10, 8, 8][col];
                    let houses = |side: usize| {
                        (0..count)
                            .map(|i| {
                                let n = (i + col * 3 + row * 7 + side * 5) % 13;
                                let (kind, height, class) = match n {
                                    0 => ("lodging-house", 930, "artisans"),
                                    1..=3 => ("small-house", 650, "labourers"),
                                    4..=6 => ("house", 1200, "artisans"),
                                    7 => ("house", 1480, "notables"),
                                    _ => ("house", 940, "artisans"),
                                };
                                owned(building(kind, height, 95 + (n as u32 % 4) * 7), class)
                            })
                            .collect()
                    };
                    Layout::BackToBack {
                        face: Face::South,
                        depth: if row == 3 { 290 } else { 180 },
                        lots: houses(0),
                        back: houses(1),
                    }
                }
            };
            town.blocks
                .push(Block::new(format!("block-{col}-{row}"), col, row, layout));
        }
    }
    town
}

fn add(records: &mut Records, layer: &str, id: &str, mut fields: Value) {
    fields["id"] = json!(id);
    fields["status"] = json!("placeholder");
    records.entry(layer.into()).or_default().push(fields);
}

fn feature<'a>(records: &'a Records, layer: &str, id: &str) -> &'a Value {
    records[layer].iter().find(|r| r["id"] == id).unwrap()
}

// The north and south gates each have a street node. The bridge has
// its own segment with endpoints at the banks.
fn survey(r: &mut Records) {
    // The open hall has no designated door.
    for building in r.get_mut("structures").unwrap() {
        if matches!(
            building["kind"].as_str(),
            Some("house" | "small-house" | "lodging-house")
        ) {
            let key = text_key(building["id"].as_str().unwrap());
            if key % 4 == 1 {
                building["wall"] = json!("wattle-and-daub");
            }
            if key % 7 == 1 {
                building["roof"] = json!("thatch");
            }
        }
        if building["kind"] == "market-hall" {
            building.as_object_mut().unwrap().remove("entrances");
        }
    }
    for (i, (a, b)) in [
        ([-120, -120], [3670, -120]),
        ([3670, -120], [3670, 2440]),
        ([3670, 2440], [-120, 2440]),
        ([-120, 2440], [-120, -120]),
    ]
    .into_iter()
    .enumerate()
    {
        let wall = format!("wall-{i}");
        add(
            r,
            "fortifications",
            &wall,
            json!({"kind":"town-wall","line":[a,b],"width":24}),
        );
        let count = if i % 2 == 0 { 6 } else { 5 };
        for j in 0..count {
            if i % 2 == 0 && j == 3 {
                continue;
            }
            let point = [
                a[0] + (b[0] - a[0]) * j / count,
                a[1] + (b[1] - a[1]) * j / count,
            ];
            add(
                r,
                "fortifications",
                &format!("tower-{i}-{j}"),
                json!({"kind":"tower","at":point}),
            );
        }
    }
    for (name, wall, y, offset) in [("south", 0, -120, 1840), ("north", 2, 2440, 1950)] {
        let gate = format!("{name}-gate");
        add(
            r,
            "fortifications",
            &gate,
            json!({"kind":"gate","on":{"along":format!("wall-{wall}"),"side":"centre","offset":offset}}),
        );
        add(r, "street-nodes", name, json!({"at":[1720,y],"gate":gate}));
    }
    for (name, x, y) in [
        ("outer", 1720, 2740),
        ("bank", 1720, -340),
        ("far-bank", 1720, -900),
        ("road-end", 1720, -1270),
        ("mill-end", 2190, -190),
        ("mill-turn", 1720, -190),
    ] {
        add(r, "street-nodes", name, json!({"at":[x,y]}));
    }
    for (id, from, to) in [
        ("north-road", "street-3-x-street-12", "north"),
        ("outward", "north", "outer"),
        ("south-road", "south", "street-3-x-street-7"),
        ("to-gate", "mill-turn", "south"),
        ("approach", "bank", "mill-turn"),
        ("crossing", "far-bank", "bank"),
        ("beyond", "road-end", "far-bank"),
        ("mill-lane", "mill-turn", "mill-end"),
    ] {
        let works = if id == "crossing" {
            vec!["bridge"]
        } else {
            vec!["paving"]
        };
        add(
            r,
            "street-segments",
            id,
            json!({"from":from,"to":to,"width":54,"kind":"road","works":works}),
        );
    }
    let ring = [[1830, -340], [1970, -340], [1970, -217], [1830, -217]];
    add(r, "city-blocks", "riverside", json!({"ring":ring}));
    add(
        r,
        "parcels",
        "mill-lot",
        json!({"city_block":"riverside","ring":ring,"frontage":[{"along":"mill-lane","side":"right","from":110,"to":250}]}),
    );
    add(
        r,
        "structures",
        "mill",
        json!({"parcel":"mill-lot","kind":"mill","height":865,"footprint":[[1830,-297],[1970,-297],[1970,-217],[1830,-217]],"entrances":[{"along":"mill-lane","side":"right","offset":180}]}),
    );
    for (id, kind) in [
        ("market-west", "market-place"),
        ("market-east", "market-place"),
        ("burial-ground", "cemetery"),
    ] {
        let ring = feature(r, "parcels", id)["ring"].clone();
        add(
            r,
            "structures",
            &format!("{id}-surface"),
            json!({"parcel":id,"kind":kind,"height":0,"footprint":ring}),
        );
    }
}

// A fixture reservation has one west gate and an unrotated plot.
// Bind every occupied range to that stop, retaining its own structure.
fn reserve(
    r: &mut Records,
    key: &str,
    parcel: &str,
    model: &Value,
) -> Result<Value, Box<dyn Error>> {
    let lot = feature(r, "parcels", parcel);
    let [x, y]: [i64; 2] = serde_json::from_value(lot["ring"][0].clone())?;
    let front = &lot["frontage"][0];
    let invalid = || format!("Invalid placement for {key}");
    let place = |p: &Value| -> Result<_, String> {
        let offset =
            |n: &Value| Ok::<_, String>((n.as_f64().ok_or_else(invalid)? * 10.0).round() as i64);
        Ok([
            x.checked_add(offset(&p[0])?).ok_or_else(invalid)?,
            y.checked_add(offset(&p[1])?).ok_or_else(invalid)?,
        ])
    };
    let local = &model["placement"];
    let ring = |points: &Value| {
        points
            .as_array()
            .ok_or_else(invalid)?
            .iter()
            .map(place)
            .collect::<Result<Vec<_>, _>>()
    };
    if local["frontage"].as_f64() != Some(3.0) || json!(ring(&local["plot"])?) != lot["ring"] {
        return Err(format!("Expected {key} to fit {parcel} with its gate on the west").into());
    }
    let gates = local["thresholds"].as_object().ok_or_else(invalid)?;
    if gates.len() != 1 {
        return Err(format!("Expected one gate for {key}").into());
    }
    let (gate, t) = gates.iter().next().ok_or_else(invalid)?;
    let [tx, ty, tz]: [f64; 3] = serde_json::from_value(t["at"].clone())?;
    let offset = front["from"]
        .as_i64()
        .ok_or_else(invalid)?
        .checked_add((ty * 10.0).round() as i64)
        .ok_or_else(invalid)?;
    let stop = json!({"along":front["along"],"side":front["side"],"offset":offset});
    let mut members = json!({});
    let mut served = Vec::new();
    let serves = t["serves"].as_array().ok_or_else(invalid)?;
    for (name, m) in local["members"].as_object().ok_or_else(invalid)? {
        if !serves.contains(&json!(name)) {
            return Err(format!("Gate {gate} does not serve {key}-{name}").into());
        }
        let id = format!("{key}-{name}");
        let c = &model["construction"][name];
        let pair = &c["pairs"][0];
        let footprint = ring(&m["ring"])?;
        let height = (m["height"].as_f64().ok_or_else(invalid)? * 100.0).round() as i64;
        // JSON Schema accepts whole numbers written with a decimal point.
        let storeys = m["storeys"]
            .as_f64()
            .filter(|n| n.fract() == 0.0 && (1.0..=f64::from(u32::MAX)).contains(n))
            .ok_or_else(|| format!("Invalid storey count for {id}"))? as u32;
        add(
            r,
            "structures",
            &id,
            json!({"kind":c["kind"],"wall":pair["wall"],"roof":pair["roof"],"parcel":parcel,"footprint":footprint,"height":height,"entrances":[stop]}),
        );
        let floor = (m["datum"].as_f64().ok_or_else(invalid)? * 100.0).round() / 100.0;
        let area = m["floorArea"].as_f64().ok_or_else(invalid)?.floor() as u64;
        members[name] = json!({"id":id,"floor":floor,"storeys":storeys,"area":area});
        served.push(id);
    }
    let owner = members[model["principal"].as_str().ok_or_else(invalid)?]["id"]
        .as_str()
        .ok_or_else(invalid)?;
    Ok(
        json!({"owner":owner,"key":key,"revision":model["revision"],"parcel":parcel,"position":[x as f64/10.0,y as f64/10.0,0],"members":members,
        "threshold":{"id":gate,"at":[x as f64/10.0+tx,y as f64/10.0+ty,tz],"out":t["out"],"serves":served,"stop":stop}}),
    )
}

fn records() -> Records {
    let mut r = Records::new();
    for (path, bytes) in grid().build().unwrap() {
        let layer = path
            .strip_prefix("authored/")
            .unwrap()
            .strip_suffix(".jsonl")
            .unwrap();
        r.insert(
            layer.into(),
            String::from_utf8(bytes)
                .unwrap()
                .lines()
                .map(|s| serde_json::from_str(s).unwrap())
                .collect(),
        );
    }
    survey(&mut r);
    r
}

/// Checks that the town has no findings, and gives the band of wealth of each building with one.
fn check(r: &Records) -> Result<BTreeMap<Id, Id>, Box<dyn Error>> {
    let mut files = BTreeMap::new();
    for (layer, rows) in r {
        let mut bytes = Vec::new();
        let mut ordered = rows.iter().collect::<Vec<_>>();
        ordered.sort_by_key(|row| row["id"].as_str().unwrap());
        for row in ordered {
            serde_json::to_writer(&mut bytes, row)?;
            bytes.push(b'\n');
        }
        files.insert(format!("authored/{layer}.jsonl"), bytes);
    }
    let mut doc = ParsedDocument::from_files(files, &LAYERS)?;
    let layers = Layers::load(&mut doc)?;
    // The survey and the town's building materials use the same rules even outside the checkout.
    macro_rules! french_files {
        ($($name:literal),*) => {[$((
            concat!($name,".json").to_owned(),
            include_bytes!(concat!("../../../../rulesets/high-medieval-france/", $name, ".json")).to_vec(),
        )),*]};
    }
    let rules = Ruleset::from_files(french_files![
        "ruleset",
        "actors",
        "credit",
        "generation",
        "goods",
        "holdings",
        "levies",
        "markets",
        "money",
        "population",
        "production",
        "settlements",
        "society",
        "time",
        "work"
    ])?;
    let issues = validate(&layers, Some(&rules));
    if !issues.is_empty() {
        return Err(format!(
            "{} findings: {:#?}",
            issues.len(),
            &issues[..issues.len().min(3)]
        )
        .into());
    }
    Ok(starting_bands(&layers, &rules))
}

/// Builds and validates the market town, reserving the church and priory in the landmark catalogue.
pub fn export(landmarks: &Value) -> Result<Value, Box<dyn Error>> {
    let mut r = records();
    let reservations = [
        reserve(
            &mut r,
            "parish-church",
            "churchyard",
            &landmarks["models"]["parish-church"],
        )?,
        reserve(&mut r, "priory", "cloister", &landmarks["models"]["priory"])?,
    ];
    let bands = check(&r)?;
    let mut seeds = BTreeMap::new();
    for row in &r["structures"] {
        let id = row["id"].as_str().unwrap();
        seeds.insert(id, text_key(&format!("{CITY}/{id}")) as u32);
    }
    Ok(json!({"city":CITY,"layers":r,"reservations":reservations,"seeds":seeds,"bands":bands}))
}

#[test]
fn landmark_integers_can_have_a_decimal_point() {
    let catalogue: Value = serde_json::from_str(include_str!(
        "../../../../docs/examples/tileset/landmarks.json"
    ))
    .unwrap();
    let mut model = catalogue["models"]["two-ranges"].clone();
    let placement = &mut model["placement"];
    placement["frontage"] = json!(3.0);
    placement["members"]["west"]["storeys"] = json!(2.0);
    let parcel = json!({
        "id": "plot", "ring": [[0, 0], [160, 0], [160, 120], [0, 120]],
        "frontage": [{"along":"street","side":"right","from":0}]
    });
    let place = |model: &Value| {
        let mut records = Records::from([("parcels".into(), vec![parcel.clone()])]);
        reserve(&mut records, "two-ranges", "plot", model)
    };
    let members = &place(&model).unwrap()["members"];
    assert_eq!(members["west"]["storeys"].as_u64(), Some(2));
    assert_eq!(members["east"]["storeys"].as_u64(), Some(1));
    model["placement"]["frontage"] = json!(3.5);
    assert!(place(&model).is_err());
    model["placement"]["frontage"] = json!(3);
    for invalid in [-1.0, 0.0, 1.5, 4_294_967_296.0] {
        model["placement"]["members"]["west"]["storeys"] = json!(invalid);
        assert!(place(&model).is_err());
    }
}

#[test]
fn a_missing_model_is_refused() {
    assert!(export(&json!({"models":{}})).is_err());
}

#[test]
fn french_streets_and_works_validate_and_homes_have_bands() {
    let records = records();
    let bands = check(&records).unwrap();
    for (kind, expected) in [
        ("small-house", &["poor"][..]),
        ("cottage", &["poor"]),
        ("farmhouse", &["middling"]),
        ("house", &["middling", "rich"]),
        ("great-house", &["rich"]),
    ] {
        let homes = records["structures"].iter().filter(|r| r["kind"] == kind);
        let shown = homes.map(|r| bands[r["id"].as_str().unwrap()].as_str());
        assert_eq!(
            shown.collect::<std::collections::BTreeSet<_>>(),
            expected.iter().copied().collect()
        );
    }
}
