//! The reference towns checked in under `cities/`: each directory is what its description
//! builds, loads, saves back unchanged, validates against its ruleset, and has what the ruleset's
//! rules need: superiors and actors for its dues, inputs for its establishments, sources for its
//! classes' needs, keepers for its works and roads for its carts. Broken copies of each town show
//! that each tier of validation finds what is wrong with one.
//!
//! Run with `TENURE_UPDATE_FIXTURES=1` to rewrite the directories from the descriptions.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tenure_core::directory::CityDirectory;
use tenure_core::document::{DocumentWriter, ParsedDocument};
use tenure_core::finding::Finding;
use tenure_core::geom::{Location, Point, locate};
use tenure_core::layers::{LAYERS, Layers};
use tenure_core::query::starting_bands;
use tenure_core::ruleset::Ruleset;
use tenure_core::validate::balance::{FOOD_SHORT_OF_LAND, WATER_SHORT};
use tenure_core::validate::geometry::RING_CLOCKWISE;
use tenure_core::validate::plausibility::CLASS_SHARE_UNUSUAL;
use tenure_core::validate::topology::STREET_GRAPH_DISCONNECTED;
use tenure_core::validate::validate;
use tenure_gen::reference_town::towns::{CHECKED_IN, CheckedIn};

type Files = BTreeMap<String, Vec<u8>>;

/// Every file under `root`, by its path from there with `/` between its parts, but for the state
/// directory `.tenure`, which appears when a program opens a city and which Git ignores.
fn files_under(root: &Path) -> Files {
    let mut files = Files::new();
    let mut directories = vec![PathBuf::new()];
    while let Some(directory) = directories.pop() {
        let Ok(entries) = std::fs::read_dir(root.join(&directory)) else {
            continue;
        };
        for entry in entries {
            let entry = entry.unwrap();
            let path = directory.join(entry.file_name());
            if entry.file_name() == ".tenure" {
                continue;
            }
            if entry.file_type().unwrap().is_dir() {
                directories.push(path);
            } else {
                let name = path.to_str().unwrap().replace('\\', "/");
                files.insert(name, std::fs::read(entry.path()).unwrap());
            }
        }
    }
    files
}

/// Replaces the directory `root` with one holding `files`.
fn write(root: &Path, files: &Files) {
    if root.exists() {
        std::fs::remove_dir_all(root).unwrap();
    }
    for (name, bytes) in files {
        let path = root.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
}

/// The files of a checked-in town, which are first rewritten if the tests are to update them.
fn checked_in(town: &CheckedIn) -> Files {
    // Tests run at the same time, so only one of them rewrites, before any other reads.
    static UPDATED: std::sync::Once = std::sync::Once::new();
    UPDATED.call_once(|| {
        if std::env::var_os("TENURE_UPDATE_FIXTURES").is_some_and(|v| v == "1") {
            for town in CHECKED_IN {
                write(&town.directory(), &(town.town)().build().unwrap());
            }
        }
    });
    files_under(&town.directory())
}

/// The checked-in town with the name `name`.
fn checked_in_town(name: &str) -> &'static CheckedIn {
    CHECKED_IN.iter().find(|town| town.name == name).unwrap()
}

/// The points of a ring or a line.
fn points(list: &Value) -> Vec<Point> {
    items(list).map(point).collect()
}

/// The point given as the pair `at`.
fn point(at: &Value) -> Point {
    let part = |at: &Value| i32::try_from(at.as_i64().unwrap()).unwrap();
    Point::new(part(&at[0]), part(&at[1]))
}

/// The features of a layer, one to a line of its file.
fn features(files: &Files, layer: &str) -> Vec<Value> {
    let file = &files[&format!("authored/{layer}.jsonl")];
    let lines = std::str::from_utf8(file).unwrap().lines();
    lines.map(|l| serde_json::from_str(l).unwrap()).collect()
}

/// The feature's field `field`, or an empty string if it has none.
fn text<'a>(feature: &'a Value, field: &str) -> &'a str {
    feature[field].as_str().unwrap_or_default()
}

/// How many times each item occurs.
fn tally<'a>(items: impl IntoIterator<Item = &'a str>) -> BTreeMap<&'a str, usize> {
    let mut counts = BTreeMap::new();
    for item in items {
        *counts.entry(item).or_default() += 1;
    }
    counts
}

#[test]
fn each_directory_holds_exactly_the_files_its_description_builds() {
    for town in CHECKED_IN {
        let found = checked_in(town);
        let built = (town.town)().build().unwrap();
        let names: BTreeSet<&String> = found.keys().chain(built.keys()).collect();
        let wrong: Vec<_> = names
            .into_iter()
            .filter(|name| found.get(*name) != built.get(*name))
            .collect();
        assert!(
            wrong.is_empty(),
            "in cities/{}, these files are missing, differ or should not be there: {wrong:?}; \
             run with TENURE_UPDATE_FIXTURES=1 to rewrite them",
            town.name
        );
    }
}

#[test]
fn every_directory_under_cities_is_a_reference_town() {
    let names: BTreeSet<String> = CHECKED_IN.iter().map(|town| town.name.into()).collect();
    checked_in(&CHECKED_IN[0]);
    let cities = CHECKED_IN[0].directory().join("..");
    let found = std::fs::read_dir(cities).unwrap();
    let found = found.map(|entry| entry.unwrap().file_name().into_string().unwrap());
    assert_eq!(found.collect::<BTreeSet<_>>(), names);
}

#[test]
fn each_directory_saves_back_through_the_city_directory_with_no_change() {
    for town in CHECKED_IN {
        let files = checked_in(town);
        // Opening a city directory writes to it, so the test works on a copy.
        let copy = Path::new(env!("CARGO_TARGET_TMPDIR")).join(town.name);
        write(&copy, &files);
        let mut directory = CityDirectory::open(&copy, None).unwrap();
        let loaded = directory.load().unwrap();
        assert_eq!(loaded, files);
        let mut document = ParsedDocument::from_files(loaded, &LAYERS).unwrap();
        let mut writer = DocumentWriter::new();
        Layers::load(&mut document)
            .unwrap()
            .save(&mut writer)
            .unwrap();
        let saved = writer.finish().unwrap();
        assert!(saved == files, "{} is not in canonical form", town.name);
        directory.save(&saved).unwrap();
        drop(directory);
        assert_eq!(files_under(&copy), files);
    }
}

#[test]
fn each_town_validates_against_its_ruleset_with_no_findings() {
    for town in CHECKED_IN {
        checked_in(town);
        let mut document = ParsedDocument::read_dir(&town.directory(), &LAYERS).unwrap();
        let layers = Layers::load(&mut document).unwrap();
        let ruleset = Ruleset::read_dir(&town.ruleset()).unwrap();
        let findings = validate(&layers, Some(&ruleset));
        assert!(findings.is_empty(), "{}: {findings:#?}", town.name);
    }
}

#[test]
fn every_building_of_each_town_shows_a_band_of_wealth() {
    for town in CHECKED_IN {
        checked_in(town);
        let mut document = ParsedDocument::read_dir(&town.directory(), &LAYERS).unwrap();
        let layers = Layers::load(&mut document).unwrap();
        let ruleset = Ruleset::read_dir(&town.ruleset()).unwrap();
        let bands = starting_bands(&layers, &ruleset);
        let expected = match town.name {
            "high-medieval-france" => [("middling", 45), ("poor", 24), ("rich", 24)],
            "high-medieval-france-large" => [("middling", 296), ("poor", 197), ("rich", 118)],
            "imperial-rome" => [("middling", 71), ("poor", 3), ("rich", 19)],
            "imperial-rome-large" => [("middling", 1_020), ("poor", 108), ("rich", 188)],
            name => panic!("nothing says which bands {name} has"),
        };
        let counts = tally(bands.values().map(|band| band.as_str()));
        assert_eq!(counts, BTreeMap::from(expected), "{}", town.name);
        let structures = layers.physical.structures.index().iter().count();
        assert_eq!(bands.len(), structures, "{}", town.name);
    }
}

/// Every household of each town is measured against its ruleset's shares of the classes, which
/// the test above shows it is within: with the shares replaced by one the town cannot have, the
/// finding counts them all, and knows the class of each.
#[test]
fn the_classes_of_each_town_are_measured_over_all_its_households() {
    for town in CHECKED_IN {
        checked_in(town);
        let mut document = ParsedDocument::read_dir(&town.directory(), &LAYERS).unwrap();
        let layers = Layers::load(&mut document).unwrap();
        let mut ruleset = Ruleset::read_dir(&town.ruleset()).unwrap();
        let priors = &mut ruleset.mechanisms.generation.priors;
        let mut rows = serde_json::to_value(&*priors).unwrap();
        let rows = rows.as_array_mut().unwrap();
        rows.retain(|row| row["people"]["classes"].is_array());
        for row in &mut *rows {
            row["people"]["classes"] =
                json!([{"id": "destitute", "range": {"least": 1000, "most": 1000}}]);
        }
        *priors = serde_json::from_value(Value::Array(rows.clone())).unwrap();
        let findings = validate(&layers, Some(&ruleset));
        let found = findings.iter().find(|f| f.code == "class-share-unusual");
        let found = found.unwrap_or_else(|| panic!("{} is not measured", town.name));
        let measured = (found.numbers["of"], found.numbers["unknown"]);
        let households = i64::try_from(town.dwellings).unwrap();
        assert_eq!(measured, (households, 0), "{}", town.name);
    }
}

/// Replaces the features of a layer, which its file gives in the order of their identifiers.
fn put(files: &mut Files, layer: &str, features: Vec<Value>) {
    let lines: BTreeMap<String, String> = features
        .into_iter()
        .map(|feature| (text(&feature, "id").to_owned(), format!("{feature}\n")))
        .collect();
    let lines: String = lines.into_values().collect();
    files.insert(format!("authored/{layer}.jsonl"), lines.into_bytes());
}

/// The findings of the document `files` against the ruleset of `town`.
fn findings(town: &CheckedIn, files: Files) -> Vec<Finding> {
    let mut document = ParsedDocument::from_files(files, &LAYERS).unwrap();
    let layers = Layers::load(&mut document).unwrap();
    let ruleset = Ruleset::read_dir(&town.ruleset()).unwrap();
    validate(&layers, Some(&ruleset))
}

/// A town with `times` as many homes in the same buildings, let as they are, and the land of its
/// region divided by `divisor`.
fn outgrown(mut files: Files, times: usize, divisor: u64) -> Files {
    for layer in ["dwellings", "holdings", "rural-units"] {
        let mut all = Vec::new();
        for mut feature in features(&files, layer) {
            let areas = feature.get_mut("land").and_then(Value::as_array_mut);
            for land in areas.into_iter().flatten() {
                land["area"] = (land["area"].as_u64().unwrap() / divisor).into();
            }
            if layer == "dwellings" || !feature["dwelling"].is_null() {
                for n in 1..times {
                    let mut copy = feature.clone();
                    for field in ["id", "dwelling"] {
                        if let Some(id) = feature[field].as_str() {
                            copy[field] = format!("{id}-copy-{n}").into();
                        }
                    }
                    all.push(copy);
                }
            }
            all.push(feature);
        }
        put(&mut files, layer, all);
    }
    files
}

/// The codes of the findings about food of the French town outgrown by `times` and `divisor`.
fn food_findings(times: usize, divisor: u64) -> Vec<&'static str> {
    let town = CHECKED_IN
        .iter()
        .find(|town| town.name == "high-medieval-france")
        .unwrap();
    let findings = findings(town, outgrown(checked_in(town), times, divisor));
    let codes = findings.iter().map(|finding| finding.code);
    codes.filter(|code| code.starts_with("food-")).collect()
}

#[test]
fn a_french_town_that_outgrows_its_region_is_short_of_food() {
    // The town's homes need about 120 rations a day. Its fields and villages grow about 2,400,
    // with their woods cleared, and the Paris basin sells 1,827.
    assert!(food_findings(20, 1).is_empty());
    assert_eq!(food_findings(40, 1), ["food-short-of-land"]);
    assert_eq!(food_findings(20, 10), ["food-short-of-land"]);
}

/// Checks that the document `files`, a broken copy of `town`, has a finding with the code `code`
/// that names each of `features`.
fn assert_found(town: &CheckedIn, files: Files, code: &str, features: &[&str]) {
    let findings = findings(town, files);
    let found = findings.iter().any(|finding| {
        let named = |id: &&str| finding.features.iter().any(|f| f.as_str() == *id);
        finding.code == code && features.iter().all(named)
    });
    assert!(
        found,
        "{}: no {code} of {features:?} in {findings:#?}",
        town.name
    );
}

#[test]
fn a_town_with_a_ring_reversed_has_a_finding_of_geometry() {
    for town in CHECKED_IN {
        let mut files = checked_in(town);
        let mut blocks = features(&files, "city-blocks");
        blocks[0]["ring"].as_array_mut().unwrap().reverse();
        let block = text(&blocks[0], "id").to_owned();
        put(&mut files, "city-blocks", blocks);
        assert_found(town, files, RING_CLOCKWISE, &[&block]);
    }
}

/// The points of the centreline of a street segment, whose ends are among `nodes`.
fn street_line(street: &Value, nodes: &[Value]) -> Vec<Value> {
    let node = |id: &Value| nodes.iter().find(|node| node["id"] == *id).unwrap();
    let mut line = vec![node(&street["from"])["at"].clone()];
    line.extend(items(&street["via"]).cloned());
    line.push(node(&street["to"])["at"].clone());
    line
}

/// The street from a gateway ends halfway along its last stretch. A gateway whose street is taken
/// away altogether has no finding, since a node that no street joins is taken as not drawn yet.
#[test]
fn a_town_with_a_street_from_a_gateway_cut_has_a_finding_of_topology() {
    for town in CHECKED_IN {
        let mut files = checked_in(town);
        let gateway = text(&features(&files, "gateways")[0], "node").to_owned();
        let mut nodes = features(&files, "street-nodes");
        let mut streets = features(&files, "street-segments");
        let street = streets.iter_mut().find(|street| {
            let ends = [&street["from"], &street["to"]];
            ends.into_iter().any(|end| *end == gateway.as_str())
        });
        let street = street.unwrap();
        let line = street_line(street, &nodes);
        let (end, stretch) = if street["from"] == gateway.as_str() {
            ("to", &line[line.len() - 2..])
        } else {
            ("from", &line[..2])
        };
        let middle = |axis: usize| {
            let along = stretch.iter().map(|at| at[axis].as_i64().unwrap());
            along.sum::<i64>() / 2
        };
        let at = json!([middle(0), middle(1)]);
        street[end] = "dead-end".into();
        nodes.push(json!({"id": "dead-end", "status": "canon", "at": at}));
        put(&mut files, "street-nodes", nodes);
        put(&mut files, "street-segments", streets);
        assert_found(town, files, STREET_GRAPH_DISCONNECTED, &[&gateway]);
    }
}

#[test]
fn a_town_whose_people_are_all_destitute_has_a_finding_of_plausibility() {
    for town in CHECKED_IN {
        let mut files = checked_in(town);
        let mut holdings = features(&files, "holdings");
        for holding in &mut holdings {
            if holding["class"].is_string() {
                holding["class"] = "destitute".into();
            }
        }
        put(&mut files, "holdings", holdings);
        assert_found(town, files, CLASS_SHARE_UNUSUAL, &[]);
    }
}

/// `files` without their water, and without the channels and names that refer to it.
fn dry(mut files: Files) -> Files {
    let water = features(&files, "water");
    let water: BTreeSet<&str> = water.iter().map(|water| text(water, "id")).collect();
    let mut names = features(&files, "names");
    names.retain(|name| {
        items(&name["of"]).all(|id| !water.contains(id.as_str().unwrap_or_default()))
    });
    put(&mut files, "names", names);
    for layer in ["water", "channels"] {
        files.remove(&format!("authored/{layer}.jsonl"));
    }
    files
}

/// A town of high medieval France lacks food when its region has a hundredth of the land. The
/// outside markets sell enough for about 1,500 homes, so a smaller town is given more of them. A
/// Roman town can buy wheat without limit, so it is left without water instead.
#[test]
fn a_town_that_cannot_be_supplied_has_a_finding_of_balance() {
    for town in CHECKED_IN {
        let files = checked_in(town);
        let (files, code) = match town.ruleset {
            "high-medieval-france" => {
                let homes = features(&files, "dwellings").len();
                let times = 2_000_usize.div_ceil(homes);
                (outgrown(files, times, 100), FOOD_SHORT_OF_LAND)
            }
            "imperial-rome" => (dry(files), WATER_SHORT),
            ruleset => panic!("nothing says how a town of {ruleset} runs short"),
        };
        assert_found(town, files, code, &[]);
    }
}

#[test]
fn no_well_is_within_ten_metres_of_a_cesspit() {
    for town in CHECKED_IN {
        let files = checked_in(town);
        let at = |feature: &Value| {
            let at = feature["at"].as_array()?;
            Some((at[0].as_i64()?, at[1].as_i64()?))
        };
        let water = features(&files, "water");
        let wells = water
            .iter()
            .filter(|water| ["well", "public-well"].contains(&text(water, "kind")));
        let wells: Vec<_> = wells.filter_map(at).collect();
        assert!(!wells.is_empty());
        for parcel in features(&files, "parcels") {
            for point in parcel["points"].as_array().into_iter().flatten() {
                let pit = at(point).unwrap();
                for well in &wells {
                    let (x, y) = (well.0 - pit.0, well.1 - pit.1);
                    let id = &parcel["id"];
                    assert!(x * x + y * y > 100 * 100, "{id}'s cesspit and {well:?}");
                }
            }
        }
    }
}

/// The dwellings of a building have no more floor between them than its storeys, of at least 280 cm each.
#[test]
fn no_building_has_more_floor_in_its_dwellings_than_in_its_storeys() {
    for town in CHECKED_IN {
        let files = checked_in(town);
        let mut floors: BTreeMap<String, f64> = BTreeMap::new();
        for dwelling in features(&files, "dwellings") {
            let floor = floors.entry(text(&dwelling, "structure").to_owned());
            *floor.or_default() += dwelling["floor_area"].as_f64().unwrap();
        }
        assert!(!floors.is_empty());
        for building in features(&files, "structures") {
            let id = text(&building, "id");
            let Some(floor) = floors.get(id) else {
                continue;
            };
            let storeys = (building["height"].as_f64().unwrap() / 280.0)
                .floor()
                .max(1.0);
            let held = size(&building, "square-metre") * storeys;
            // The sum for the footprint is rounded.
            assert!(*floor <= held + 0.01, "{id}: {floor} m² of {held}");
        }
    }
}

/// A town's features and its ruleset's declarations, to ask whether it has what the
/// ruleset's rules need.
struct Workings {
    files: Files,
    rules: PathBuf,
}

impl Workings {
    fn of(town: &CheckedIn) -> Self {
        Self {
            files: checked_in(town),
            rules: town.ruleset(),
        }
    }

    /// The features of a layer, or none if the town has no file for it.
    fn layer(&self, layer: &str) -> Vec<Value> {
        if self.files.contains_key(&format!("authored/{layer}.jsonl")) {
            features(&self.files, layer)
        } else {
            Vec::new()
        }
    }

    /// The section `section` of the ruleset.
    fn section(&self, section: &str) -> Value {
        let path = self.rules.join(format!("{section}.json"));
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    }

    /// The items of the list `list` of the section `section` of the ruleset.
    fn rules(&self, section: &str, list: &str) -> Vec<Value> {
        items(&self.section(section)[list]).cloned().collect()
    }

    /// Whether each of `places` is in the jurisdiction of an actor of the kind `kind`.
    fn governs(&self, kind: &str, places: &[String]) -> bool {
        let mut actors = self.layer("actors");
        actors.retain(|actor| actor["kind"] == kind);
        places.iter().all(|place| {
            let has = |actor: &Value| items(&actor["jurisdiction"]).any(|p| p == place.as_str());
            actors.iter().any(has)
        })
    }

    /// The identifiers of the features of a layer.
    fn ids(&self, layer: &str) -> Vec<String> {
        let features = self.layer(layer);
        features.iter().map(|f| text(f, "id").to_owned()).collect()
    }

    /// The identifiers and rings of the town's districts.
    fn districts(&self) -> Vec<(String, Vec<Point>)> {
        let districts = self.layer("districts");
        let rings = districts.iter().map(|d| points(&d["ring"]));
        self.ids("districts").into_iter().zip(rings).collect()
    }

    /// The land kinds of the region.
    fn land(&self) -> BTreeSet<String> {
        let units = self.layer("rural-units");
        let land = units.iter().flat_map(|unit| items(&unit["land"]));
        land.map(|land| text(land, "kind").to_owned()).collect()
    }

    /// The goods that can be had: water, what outside markets sell, what the land bears, and what
    /// the recipes that have a place to be worked make of goods that can be had.
    fn goods(&self) -> BTreeSet<String> {
        let mut goods = BTreeSet::new();
        if !self.layer("water").is_empty() {
            goods.insert("water".to_owned());
        }
        for market in self.rules("markets", "outside_markets") {
            let sold = items(&market["goods"]).filter(|good| good["sells"].is_object());
            goods.extend(sold.map(|good| text(good, "good").to_owned()));
        }
        let land = self.land();
        for list in ["crops", "herds"] {
            for grown in self.rules("production", list) {
                if land.contains(text(&grown, "land_kind")) {
                    goods.extend(names(&grown["outputs"], "good"));
                }
            }
        }
        let mut recipes = self.rules("production", "recipes");
        let establishments = self.layer("establishments");
        let trades: BTreeSet<&str> = establishments.iter().map(|e| text(e, "kind")).collect();
        recipes.retain(|recipe| self.has_venue(&recipe["venue"], &land, &trades));
        while let Some(at) = recipes.iter().position(|r| can_be_worked(r, &goods)) {
            goods.extend(names(&recipes.remove(at)["outputs"], "good"));
        }
        goods
    }

    /// Whether the town, whose region has the kinds of land `land` and which has the kinds of
    /// establishment `trades`, has a place of the kind a recipe is worked in.
    fn has_venue(&self, venue: &Value, land: &BTreeSet<String>, trades: &BTreeSet<&str>) -> bool {
        match text(venue, "kind") {
            "establishment" => trades.contains(text(venue, "establishment_kind")),
            "site" => {
                let production = self.section("production");
                items(&production["land_use"]["kinds"]).any(|kind| {
                    land.contains(text(kind, "id"))
                        && kind["site"]["site_kind"] == venue["site_kind"]
                })
            }
            _ => true,
        }
    }
}

/// The items of a list, or none if it is absent.
fn items(list: &Value) -> impl Iterator<Item = &Value> {
    list.as_array().into_iter().flatten()
}

/// The field `field` of each item of a list.
fn names(list: &Value, field: &str) -> Vec<String> {
    items(list)
        .map(|item| text(item, field).to_owned())
        .collect()
}

/// The items of a list of strings.
fn names_of(list: &Value) -> Vec<String> {
    let items = items(list).filter_map(Value::as_str);
    items.map(ToOwned::to_owned).collect()
}

/// Whether every input of a recipe is among `goods`.
fn can_be_worked(recipe: &Value, goods: &BTreeSet<String>) -> bool {
    names(&recipe["inputs"], "good")
        .iter()
        .all(|good| goods.contains(good))
}

/// A holding is held of the kind of superior its tenure calls for, if the tenure names a kind of
/// actor or a due on it is paid to the superior.
#[test]
fn each_holding_has_the_superior_its_tenure_and_dues_call_for() {
    for town in CHECKED_IN {
        let town = Workings::of(town);
        let (actors, holdings) = (town.layer("actors"), town.layer("holdings"));
        let mut dues = town.rules("levies", "levies");
        dues.retain(|levy| levy["base"]["kind"] == "due" && levy["actor_kind"].is_null());
        let tenures = town.rules("holdings", "tenures");
        let by_id: BTreeMap<&str, &Value> = holdings.iter().map(|h| (text(h, "id"), h)).collect();
        for holding in &holdings {
            let tenure = tenures
                .iter()
                .find(|t| t["id"] == holding["tenure"])
                .unwrap();
            let superior = by_id.get(text(holding, "held_of"));
            let paid = dues
                .iter()
                .any(|due| due["base"]["tenure"] == holding["tenure"]);
            assert!(!paid || superior.is_some(), "no one is paid: {holding}");
            let kind = &tenure["superior"]["actor_kind"];
            if kind.is_string() {
                let holder = superior.map(|superior| &superior["holder"]);
                let lord = actors.iter().find(|actor| Some(&actor["id"]) == holder);
                assert_eq!(lord.map(|lord| &lord["kind"]), Some(kind), "{holding}");
            }
        }
    }
}

/// An actor of the kind that lays a due on a tenure or a harvest has jurisdiction wherever the tenure
/// or the crop is. Which holdings owe a due that names no tenure, the document cannot say.
#[test]
fn each_due_is_laid_where_what_it_is_charged_on_is() {
    for town in CHECKED_IN {
        let town = Workings::of(town);
        let (holdings, units) = (town.layer("holdings"), town.layer("rural-units"));
        let districts = town.ids("districts");
        let crops = town.rules("production", "crops");
        for levy in town.rules("levies", "levies") {
            let (base, kind) = (&levy["base"], text(&levy, "actor_kind"));
            if base["kind"] != "due" || kind.is_empty() {
                continue;
            }
            let mut places = BTreeSet::new();
            for holding in &holdings {
                if holding["tenure"] == base["tenure"] {
                    match holding["rural_unit"].as_str() {
                        Some(unit) => places.extend([unit.to_owned()]),
                        None => places.extend(districts.iter().cloned()),
                    }
                }
            }
            for share in items(&base["amount"]["shares"]) {
                let Some(crop) = crops.iter().find(|crop| crop["id"] == share["crop"]) else {
                    continue;
                };
                for unit in &units {
                    if items(&unit["land"]).any(|land| land["kind"] == crop["land_kind"]) {
                        places.insert(text(unit, "id").to_owned());
                    }
                }
            }
            let places: Vec<String> = places.into_iter().collect();
            assert!(town.governs(kind, &places), "{} in {places:?}", levy["id"]);
        }
    }
}

#[test]
fn each_establishment_can_get_the_inputs_of_a_recipe_worked_in_it() {
    for town in CHECKED_IN {
        let town = Workings::of(town);
        let goods = town.goods();
        let recipes = town.rules("production", "recipes");
        for establishment in town.layer("establishments") {
            let worked =
                |recipe: &&Value| recipe["venue"]["establishment_kind"] == establishment["kind"];
            let worked: Vec<&Value> = recipes.iter().filter(worked).collect();
            let works = worked.iter().any(|recipe| can_be_worked(recipe, &goods));
            assert!(worked.is_empty() || works, "{establishment}");
        }
    }
}

#[test]
fn each_need_of_each_class_has_a_source() {
    for town in CHECKED_IN {
        let town = Workings::of(town);
        let goods = town.goods();
        let needs = town.rules("goods", "needs");
        let (holdings, households) = (town.layer("holdings"), town.layer("households"));
        let present = |class: &Value| {
            let mut all = holdings.iter().chain(&households);
            all.any(|feature| feature["class"] == class["id"])
        };
        for class in town
            .rules("society", "classes")
            .iter()
            .filter(|c| present(c))
        {
            for rung in items(&class["ladder"]["rungs"]) {
                let want = &rung["want"];
                if want["kind"] == "need" {
                    let need = needs
                        .iter()
                        .find(|need| need["id"] == want["need"])
                        .unwrap();
                    let mut members = names(&need["members"], "good").into_iter();
                    let met = members.any(|good| goods.contains(&good));
                    assert!(met, "{} of {}", want["need"], class["id"]);
                }
            }
        }
    }
}

/// The districts of `districts`, each with its ring, that `at` is strictly inside.
fn districts_at(at: Point, districts: &[(String, Vec<Point>)]) -> Vec<&str> {
    let around = districts
        .iter()
        .filter(|(_, ring)| locate(at, ring) == Location::Inside);
    around.map(|(id, _)| id.as_str()).collect()
}

/// A work kept from an actor's fund or from a toll has an actor of the kind with jurisdiction over
/// the town, over every district that a point of such a work is inside, and over the gateways where it is
/// kept from a toll. Gates, which have no point of their own, and works outside every district, such as a wall
/// along the edge of one or a bridge beyond it, are checked only against the town.
#[test]
fn each_work_kept_by_an_actor_has_one() {
    for town in CHECKED_IN {
        let town = Workings::of(town);
        let levies = town.rules("levies", "levies");
        let districts = town.districts();
        let present: Vec<(String, Value)> = ["structures", "fortifications", "water"]
            .iter()
            .flat_map(|layer| town.layer(layer))
            .map(|feature| (text(&feature, "kind").to_owned(), feature))
            .chain(town.street_works())
            .collect();
        for work in town.rules("settlements", "works") {
            let keeper = &work["keeper"];
            let found = present.iter().filter(|(kind, _)| work["id"] == *kind);
            let found: Vec<&Value> = found.map(|(_, feature)| feature).collect();
            if found.is_empty() {
                continue;
            }
            let mut places = vec!["town".to_owned()];
            for feature in found {
                let mut place = points(&feature["footprint"]);
                place.extend(points(&feature["line"]));
                place.extend(feature.get("at").map(point));
                let around = place.iter().flat_map(|&at| districts_at(at, &districts));
                places.extend(around.map(ToOwned::to_owned));
            }
            let kind = match text(keeper, "kind") {
                "fund" => &keeper["actor_kind"],
                "toll" => {
                    places.extend(town.ids("gateways"));
                    let toll = levies.iter().find(|levy| levy["id"] == keeper["levy"]);
                    &toll.unwrap()["actor_kind"]
                }
                _ => continue,
            };
            let kind = kind.as_str().unwrap();
            assert!(
                town.governs(kind, &places),
                "no {kind} keeps {}",
                work["id"]
            );
        }
    }
}

/// How many of a town's dwellings are home to a household of each class. A dwelling is its
/// holder's, or where it has no holding, the holder's of its lot.
fn homes_by_class(files: &Files) -> BTreeMap<String, usize> {
    let [structures, dwellings, holdings, households] =
        ["structures", "dwellings", "holdings", "households"].map(|layer| features(files, layer));
    let held: BTreeMap<&str, &Value> = holdings
        .iter()
        .flat_map(|holding| [("parcel", holding), ("dwelling", holding)])
        .filter(|(object, holding)| holding[*object].is_string())
        .map(|(object, holding)| (text(holding, object), holding))
        .collect();
    let lots: BTreeMap<&str, &str> = structures
        .iter()
        .map(|structure| (text(structure, "id"), text(structure, "parcel")))
        .collect();
    let mut homes = BTreeMap::new();
    for dwelling in &dwellings {
        let lot = lots[text(dwelling, "structure")];
        let holding = held.get(text(dwelling, "id")).unwrap_or(&held[lot]);
        assert_ne!(holding["owner_kind"], "private-landlord", "{dwelling}");
        let household = households.iter().find(|h| h["id"] == holding["holder"]);
        let class = text(household.unwrap_or(holding), "class");
        *homes.entry(class.to_owned()).or_default() += 1;
    }
    homes
}

/// Counts by name, to compare with those of a town.
fn counts(expected: &[(&str, usize)]) -> BTreeMap<String, usize> {
    let owned = expected
        .iter()
        .map(|&(name, count)| (name.to_owned(), count));
    owned.collect()
}

/// The figures the specification and the description give for the French town.
#[test]
fn the_french_town_is_the_size_and_make_up_documented() {
    let files = checked_in(&CHECKED_IN[0]);
    let [parcels, structures, households, establishments, water] = [
        "parcels",
        "structures",
        "households",
        "establishments",
        "water",
    ]
    .map(|layer| features(&files, layer));
    assert_eq!((parcels.len(), establishments.len()), (98, 30));

    let kinds = tally(structures.iter().map(|structure| text(structure, "kind")));
    let buildings = structures.len() - kinds["market-place"] - kinds["cemetery"];
    assert_eq!(
        (buildings, kinds["house"], kinds["small-house"]),
        (91, 41, 22)
    );

    let expected = counts(&[
        ("artisans", 35),
        ("destitute", 5),
        ("great", 3),
        ("labourers", 25),
        ("notables", 12),
        ("smallholders", 15),
        ("substantial-peasants", 5),
    ]);
    assert_eq!(homes_by_class(&files), expected);

    let in_institutions: u64 = households.iter().filter_map(|h| h["size"].as_u64()).sum();
    assert_eq!(in_institutions, 20);
    let supply = tally(water.iter().map(|water| text(water, "kind")));
    // The sketch has a public well for every 200 to 400 people.
    assert_eq!(supply["public-well"], 2);
    // The sketch has private wells in 10 to 30% of houses.
    assert!((10..=30).contains(&(100 * supply["well"] / parcels.len())));
}

/// The figures the specification and the description give for the large French town.
#[test]
fn the_large_french_town_is_the_size_and_make_up_documented() {
    let town = Workings::of(checked_in_town("high-medieval-france-large"));
    let [structures, establishments, water] =
        ["structures", "establishments", "water"].map(|layer| town.layer(layer));
    let kinds = tally(structures.iter().map(|structure| text(structure, "kind")));
    let expected = [
        ("bakehouse", 3),
        ("barn", 13),
        ("castle", 1),
        ("cemetery", 1),
        ("cottage", 78),
        ("farmhouse", 35),
        ("granary", 1),
        ("great-house", 21),
        ("hospital", 2),
        ("house", 284),
        ("lodging-house", 5),
        ("market-hall", 1),
        ("market-place", 1),
        ("mill", 1),
        ("parish-church", 1),
        ("press-house", 1),
        ("religious-house", 1),
        ("small-house", 159),
        ("town-hall", 2),
    ];
    assert_eq!(kinds, BTreeMap::from(expected));

    let expected = counts(&[
        ("artisans", 245),
        ("destitute", 35),
        ("great", 21),
        ("labourers", 175),
        ("notables", 84),
        ("smallholders", 105),
        ("substantial-peasants", 35),
    ]);
    assert_eq!(homes_by_class(&town.files), expected);
    let sizes = town.layer("households");
    let sizes = sizes.iter().filter_map(|h| h["size"].as_u64());
    assert_eq!(sizes.sum::<u64>(), 69);
    // The smallest usual household, of four, needs 16 m² at 4 m² each.
    let mut homes = town.layer("dwellings").into_iter();
    assert!(homes.all(|home| home["share"] == "bed" || number(&home["floor_area"]) > 16.0));

    let trades = tally(establishments.iter().map(|e| text(e, "kind")));
    assert_eq!(establishments.len(), 125);
    // Those that the sketch has a number of for each 1,000 people, of whom there are about 2,870.
    let expected = [
        ("bakery", 8),
        ("butchery", 6),
        ("smithy", 4),
        ("shoemaker-shop", 12),
        ("tavern", 9),
    ];
    for (kind, count) in expected {
        assert_eq!(trades[kind], count, "{kind}");
    }

    // The sketch has plots of 6 to 10 m. A plot can front several segments of a street.
    let mut plots = town.layer("parcels");
    plots.retain(|plot| {
        let mut on_plot = structures.iter().filter(|s| s["parcel"] == plot["id"]);
        on_plot.any(|s| ["house", "small-house"].contains(&text(s, "kind")))
    });
    let narrow = plots.iter().filter(|plot| {
        let mut widths: BTreeMap<&str, f64> = BTreeMap::new();
        for front in items(&plot["frontage"]) {
            let (street, _) = text(front, "along").rsplit_once('-').unwrap();
            *widths.entry(street).or_default() += number(&front["to"]) - number(&front["from"]);
        }
        widths.values().any(|&width| width < 60.0)
    });
    assert_eq!((plots.len(), narrow.count()), (443, 1));

    let supply = tally(water.iter().map(|water| text(water, "kind")));
    // The sketch has a public well for every 200 to 400 people.
    assert_eq!(supply["public-well"], 10);
    // The sketch has private wells in 10 to 30% of houses.
    let parcels = town.layer("parcels").len();
    assert_eq!(parcels, 732);
    assert!((10..=30).contains(&(100 * supply["well"] / parcels)));
    let villagers = town.layer("rural-units");
    let villagers = villagers
        .iter()
        .filter_map(|unit| unit["households"].as_u64());
    assert_eq!(villagers.sum::<u64>(), 1_680);
}

/// Every block and building of the large French town, and so every lot and home, is inside one of its
/// districts and clear of the others. The Crown, the lord and the parish have jurisdiction over all of them,
/// and the commune only inside the wall.
#[test]
fn every_home_of_the_large_french_town_is_in_a_district() {
    let town = Workings::of(checked_in_town("high-medieval-france-large"));
    let districts = town.districts();
    let mut within = BTreeMap::new();
    for (layer, ring) in [("city-blocks", "ring"), ("structures", "footprint")] {
        for feature in town.layer(layer) {
            let ring = points(&feature[ring]);
            let around = districts_at(ring[0], &districts);
            assert_eq!(around.len(), 1, "{} is in {around:?}", feature["id"]);
            for at in ring {
                assert_eq!(districts_at(at, &districts), around, "{}", feature["id"]);
            }
            within.insert(text(&feature, "id").to_owned(), around[0]);
        }
    }
    let homes = town.layer("dwellings");
    let homes = tally(homes.iter().map(|home| within[text(home, "structure")]));
    let expected = [
        ("north-suburb", 10),
        ("town", 658),
        ("water-lane-suburb", 6),
        ("west-suburb", 26),
    ];
    assert_eq!(homes, BTreeMap::from(expected));

    let all = town.ids("districts");
    for kind in ["crown", "lordship", "parish"] {
        assert!(town.governs(kind, &all), "{kind}");
    }
    let chartered = all
        .iter()
        .filter(|&d| town.governs("commune", std::slice::from_ref(d)));
    assert!(chartered.eq(["town"]));
}

/// The figures the specification and the description give for the Roman town.
#[test]
fn the_roman_town_is_the_size_and_make_up_documented() {
    let files = checked_in(checked_in_town("imperial-rome"));
    let [parcels, structures, establishments, water, units] = [
        "parcels",
        "structures",
        "establishments",
        "water",
        "rural-units",
    ]
    .map(|layer| features(&files, layer));
    assert_eq!((parcels.len(), establishments.len()), (96, 19));

    let kinds = tally(structures.iter().map(|structure| text(structure, "kind")));
    assert_eq!(structures.len() - kinds["market-place"], 92);
    let homes = ["domus", "house", "insula", "lodging-house"].map(|kind| kinds[kind]);
    assert_eq!(homes, [7, 71, 2, 1]);

    let expected = counts(&[
        ("destitute", 4),
        ("labourers", 13),
        ("notables", 4),
        ("rich-traders", 3),
        ("shopkeepers", 17),
        ("smallholders", 59),
    ]);
    assert_eq!(homes_by_class(&files), expected);

    let trades = tally(establishments.iter().map(|e| text(e, "kind")));
    let expected = [
        ("bakery", 2),
        ("bank", 1),
        ("builders-yard", 1),
        ("carpenter-shop", 1),
        ("fullery", 1),
        ("grain-shop", 1),
        ("pottery", 1),
        ("salt-shop", 1),
        ("shoemaker-shop", 1),
        ("smithy", 1),
        ("tavern", 3),
        ("tax-office", 1),
        ("weaving-shop", 4),
    ];
    assert_eq!(trades, BTreeMap::from(expected));

    let supply = tally(water.iter().map(|water| text(water, "kind")));
    let expected = [
        ("aqueduct", 1),
        ("bath-pipe", 1),
        ("distribution-tank", 1),
        ("fountain", 3),
        ("private-pipe", 2),
        ("water-tower", 1),
        ("public-well", 2),
        // One behind each atrium house.
        ("well", 7),
    ];
    assert_eq!(supply, BTreeMap::from(expected));

    // The hectares under wheat and pulses, from which the description works out the grain.
    assert_eq!(hectares(&units, "wheat-arable"), 865);
    // The slaves whose number the description works out, and those of the villages and farms.
    let bound = units.iter().flat_map(|unit| items(&unit["people"]));
    let bound: Vec<_> = bound
        .map(|people| (text(people, "bond"), people["number"].as_u64()))
        .collect();
    assert_eq!(bound, [("slavery", Some(22))]);
    let villagers = units.iter().filter_map(|unit| unit["households"].as_u64());
    assert_eq!(villagers.sum::<u64>(), 157);
    // One site, which yields the stone that the upkeep of the town takes.
    let quarries = units.iter().flat_map(|unit| items(&unit["land"]));
    let quarries = quarries.filter(|land| land["kind"] == "quarry");
    let areas: Vec<_> = quarries.map(|land| land["area"].as_u64()).collect();
    assert_eq!(areas, [Some(10_000)]);
}

/// The figures the specification and the description give for the large Roman town.
#[test]
fn the_large_roman_town_is_the_size_and_make_up_documented() {
    let files = checked_in(checked_in_town("imperial-rome-large"));
    let [structures, establishments, water, units, walls] = [
        "structures",
        "establishments",
        "water",
        "rural-units",
        "fortifications",
    ]
    .map(|layer| features(&files, layer));

    let mut kinds = tally(structures.iter().map(|structure| text(structure, "kind")));
    assert!(kinds.remove("market-place").is_some());
    let expected = [
        ("basilica", 1),
        ("baths", 3),
        ("domus", 140),
        ("guild-hall", 1),
        ("house", 1_020),
        ("insula", 100),
        ("latrine", 3),
        ("lodging-house", 8),
        ("market-hall", 1),
        ("palaestra", 2),
        ("portico", 4),
        ("shrine", 20),
        ("temple", 8),
        ("town-hall", 1),
        ("warehouse", 3),
    ];
    assert_eq!(kinds, BTreeMap::from(expected));

    let homes = homes_by_class(&files);
    let expected = counts(&[
        ("destitute", 80),
        ("labourers", 700),
        ("notables", 80),
        ("rich-traders", 60),
        ("shopkeepers", 640),
        ("smallholders", 580),
    ]);
    assert_eq!(homes, expected);
    // The people, at the mean number in a household that the description takes.
    let town = 4 * homes.values().sum::<usize>();
    let slaves = features(&files, "households");
    let slaves: u64 = slaves.iter().filter_map(|h| h["size"].as_u64()).sum();
    assert_eq!((town, slaves), (8_560, 40));

    let trades = tally(establishments.iter().map(|e| text(e, "kind")));
    let expected = [
        ("bakery", 30),
        ("bank", 3),
        ("builders-yard", 21),
        ("butchery", 20),
        ("carpenter-shop", 10),
        ("fullery", 10),
        ("grain-shop", 10),
        ("pottery", 10),
        ("shoemaker-shop", 20),
        ("smithy", 10),
        ("tannery", 2),
        ("tavern", 120),
        ("tax-office", 3),
        ("weaving-shop", 99),
    ];
    assert_eq!(trades, BTreeMap::from(expected));

    let supply = tally(water.iter().map(|water| text(water, "kind")));
    let expected = [
        ("aqueduct", 1),
        ("bath-pipe", 3),
        ("distribution-tank", 1),
        ("fountain", 40),
        // The two strips of the sea are of the same kind as the harbour.
        ("harbour", 3),
        ("private-pipe", 40),
        ("public-well", 1),
        ("water-tower", 12),
        // One behind each atrium house.
        ("well", 140),
    ];
    assert_eq!(supply, BTreeMap::from(expected));
    let gates = walls.iter().filter(|wall| wall["kind"] == "gate");
    assert_eq!(gates.count(), 7);

    // What the description works out the grain, the wine, the wool and the stone from.
    let land = ["wheat-arable", "vineyard", "pasture", "quarry"];
    assert_eq!(
        land.map(|kind| hectares(&units, kind)),
        [8_300, 1_098, 5_202, 13]
    );
    let villagers = units.iter().filter_map(|unit| unit["households"].as_u64());
    assert_eq!(villagers.sum::<u64>(), 1_000);
    let bound = units.iter().flat_map(|unit| items(&unit["people"]));
    let bound = bound.filter_map(|people| people["number"].as_u64());
    assert_eq!(bound.sum::<u64>(), 1_331);
}

/// How many hectares of land of the kind `kind` the rural units `units` have.
fn hectares(units: &[Value], kind: &str) -> u64 {
    let land = units.iter().flat_map(|unit| items(&unit["land"]));
    let land = land.filter(|land| land["kind"] == kind);
    land.filter_map(|land| land["area"].as_u64()).sum::<u64>() / 10_000
}

/// Every house of the Roman town is within 80 m of a fountain or a public well, the most the
/// sketch allows, measured from its nearest corner.
#[test]
fn no_house_of_the_roman_town_is_far_from_water() {
    let files = checked_in(checked_in_town("imperial-rome"));
    let far = houses_far_from(&files, &["fountain", "public-well"]);
    assert!(far.is_empty(), "{far:?}");
}

/// The same is so of the large Roman town, where two houses rely on a public well. The private pipe of a
/// house comes from the nearest water tower, which is at most 150 m away.
#[test]
fn no_house_of_the_large_roman_town_is_far_from_water() {
    let files = checked_in(checked_in_town("imperial-rome-large"));
    let far = houses_far_from(&files, &["fountain", "public-well"]);
    assert!(far.is_empty(), "{far:?}");
    let far = houses_far_from(&files, &["fountain"]);
    assert_eq!(far.len(), 2, "{far:?}");

    let water = features(&files, "water");
    let of_kind = |kind| water.iter().filter(move |water| water["kind"] == kind);
    for pipe in of_kind("private-pipe") {
        let from = |tower: &Value| {
            let along = |axis: usize| {
                pipe["at"][axis].as_i64().unwrap() - tower["at"][axis].as_i64().unwrap()
            };
            along(0).pow(2) + along(1).pow(2)
        };
        let nearest = of_kind("water-tower").min_by_key(|tower| from(tower));
        let nearest = nearest.unwrap();
        assert_eq!(pipe["fed_by"], serde_json::json!([nearest["id"]]), "{pipe}");
        assert!(from(nearest) <= 1500 * 1500, "{pipe}");
    }
}

/// No block of a quarter of the large Roman town is mostly gardens, as one is whose lots at fixed points are
/// cut along the wrong street.
#[test]
fn no_quarter_block_of_the_large_roman_town_is_mostly_open() {
    let files = checked_in(checked_in_town("imperial-rome-large"));
    let mut blocks: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    for parcel in features(&files, "parcels") {
        let ground = serde_json::json!({ "footprint": parcel["ring"] });
        let area = size(&ground, "square-metre");
        let block = text(&parcel, "city_block");
        let (all, open) = blocks.entry(block.to_owned()).or_default();
        *all += area;
        if text(&parcel, "id").starts_with(&format!("{block}-open-")) {
            *open += area;
        }
    }
    assert_eq!(blocks.len(), 90);
    blocks.retain(|_, (all, open)| *open > *all / 2.0);
    assert!(blocks.is_empty(), "{blocks:?}");
}

/// Every building of the large Roman town but the shrines is at least 4 m wide, and at most four times as long
/// as it is wide.
#[test]
fn no_building_of_the_large_roman_town_is_a_narrow_strip() {
    let files = checked_in(checked_in_town("imperial-rome-large"));
    let mut buildings = features(&files, "structures");
    buildings.retain(|building| building["kind"] != "shrine");
    assert_eq!(buildings.len(), 1_296);
    for building in &buildings {
        let (width, length) = narrowest_rectangle(&points_in_metres(building, "footprint"));
        let is_strip = width < 4.0 || length > 4.0 * width;
        assert!(!is_strip, "{width} m by {length} m: {building}");
    }
}

/// The width and the length of the narrowest rectangle round `ring` that has a side along one of its edges.
fn narrowest_rectangle(ring: &[(f64, f64)]) -> (f64, f64) {
    let next = ring.iter().cycle().skip(1);
    let rectangles = ring.iter().zip(next).map(|(from, to)| {
        let (east, north) = (to.0 - from.0, to.1 - from.1);
        // How far the ring reaches in a direction as long as the edge.
        let reach = |east: f64, north: f64| {
            let along = ring.iter().map(|at| at.0 * east + at.1 * north);
            let (least, most) = along.fold((f64::MAX, f64::MIN), |(least, most), at| {
                (least.min(at), most.max(at))
            });
            (most - least) / east.hypot(north)
        };
        let (along, across) = (reach(east, north), reach(-north, east));
        (along.min(across), along.max(across))
    });
    rectangles.min_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
}

/// The buildings with homes that are more than 80 m from any water of the kinds `kinds`, measured from the
/// nearest corner of each.
fn houses_far_from(files: &Files, kinds: &[&str]) -> Vec<String> {
    let at = |feature: &Value| {
        let at = &feature["at"];
        Some((at[0].as_i64()?, at[1].as_i64()?))
    };
    let water = features(files, "water");
    let water = water
        .iter()
        .filter(|water| kinds.contains(&text(water, "kind")));
    let water: Vec<_> = water.filter_map(at).collect();
    let homes: BTreeSet<String> = features(files, "dwellings")
        .iter()
        .map(|dwelling| text(dwelling, "structure").to_owned())
        .collect();
    let mut structures = features(files, "structures");
    structures.retain(|structure| {
        // The corner of the building nearest to any of the water.
        let corners = items(&structure["footprint"]);
        let near = corners.filter_map(|corner| {
            let (x, y) = (corner[0].as_i64()?, corner[1].as_i64()?);
            let squared = water.iter().map(|(a, b)| (x - a).pow(2) + (y - b).pow(2));
            squared.min()
        });
        homes.contains(text(structure, "id")) && near.min().unwrap() > 800 * 800
    });
    let far = structures.iter().map(|structure| text(structure, "id"));
    far.map(ToOwned::to_owned).collect()
}

/// A number of a ruleset, which may be given with its source and note.
fn number(value: &Value) -> f64 {
    value.as_f64().or(value["value"].as_f64()).unwrap()
}

/// The item of `list` whose field `field` is `id`.
fn find(list: &Value, field: &str, id: &str) -> Value {
    let found = items(list).find(|item| item[field] == id);
    found.unwrap_or_else(|| panic!("no {id}")).clone()
}

/// The points of the field `field` of a feature, in metres.
fn points_in_metres(feature: &Value, field: &str) -> Vec<(f64, f64)> {
    let metres = |at: &Value| at.as_f64().unwrap() / 10.0;
    let points = items(&feature[field]).map(|at| (metres(&at[0]), metres(&at[1])));
    points.collect()
}

/// How many units a feature is of a kind of work that is measured by the `unit`.
fn size(feature: &Value, unit: &str) -> f64 {
    match unit {
        "each" => 1.0,
        "metre" => {
            let line = points_in_metres(feature, "line");
            let lengths = line.windows(2).map(|ends| {
                let ((a, b), (x, y)) = (ends[0], ends[1]);
                (x - a).hypot(y - b)
            });
            lengths.sum()
        }
        "square-metre" => {
            let ring = points_in_metres(feature, "footprint");
            let next = ring.iter().cycle().skip(1);
            let doubled = ring.iter().zip(next).map(|((a, b), (x, y))| a * y - x * b);
            doubled.sum::<f64>() / 2.0
        }
        unit => panic!("{feature} is measured by the {unit}"),
    }
}

/// A fund of a kind of actor that keeps works in a town.
struct Chest {
    actor_kind: &'static str,
    fund: &'static str,
    /// What comes into it in a year.
    revenue: f64,
    /// By how much its charges may exceed that, for a known shortfall. It is below zero to leave room
    /// for a charge whose household the document does not have.
    excess: f64,
    /// The kinds of work whose charges cover only a part of their upkeep, at least two fifths of it, so that
    /// they decay a little.
    short: &'static [&'static str],
}

impl Workings {
    /// The cost of a year's upkeep of a unit of a kind of work, at the reference prices and the
    /// day wages of a settlement of a kind that is given no wage of its own.
    fn upkeep(&self, work: &Value) -> f64 {
        self.upkeep_in(work, "")
    }

    /// The same, at the day wages of a settlement of the kind `settlement`. A tenth of the days of labour
    /// are paid again, to the contractor who runs the builders' yard, if the ruleset has one.
    fn upkeep_in(&self, work: &Value, settlement: &str) -> f64 {
        let (markets, terms) = (self.section("markets"), self.section("work"));
        let day_wage = |occupation: &Value| {
            let hire = items(&terms["terms_of_hire"])
                .find(|hire| hire["occupation"] == *occupation && hire["period"]["kind"] == "day");
            let rates = &hire.unwrap()["pay"]["rates"];
            let mut own = items(rates).filter(|rate| {
                items(&rate["settlement_kinds"]).any(|kind| kind.as_str() == Some(settlement))
            });
            number(&own.next().or(items(rates).last()).unwrap()["amount"])
        };
        let mut yards = items(&terms["establishments"]);
        let yard = yards.find(|yard| yard["id"] == "builders-yard");
        let contractor = yard.map_or(0.0, |yard| {
            let mut posts = items(&yard["posts"]);
            let post = posts.find(|post| post["sources"] == serde_json::json!(["household"]));
            day_wage(&post.unwrap()["occupation"]) / 10.0
        });
        let outlay = |outlay: &Value| {
            let goods = items(&outlay["goods"]).map(|input| {
                let price = find(&markets["prices"], "good", text(input, "good"));
                number(&input["quantity"]) * number(&price["reference"])
            });
            let labour = items(&outlay["labour"]).map(|input| {
                number(&input["days"]) * (day_wage(&input["occupation"]) + contractor)
            });
            (goods.sum::<f64>() + labour.sum::<f64>()) / 1000.0
        };
        let upkeep = &work["upkeep"];
        if upkeep["kind"] == "share" {
            outlay(&work["cost"]) * number(&upkeep["share"]) / 1000.0
        } else {
            outlay(upkeep)
        }
    }

    /// Each work of the town but the paving of its streets: its kind, the lot it stands on, or nothing, and
    /// the feature that it is or stands on.
    fn works(&self) -> Vec<(String, String, Value)> {
        let parcels = self.layer("parcels");
        let mut works: Vec<(&str, &str, &Value)> = Vec::new();
        let [structures, walls, water] =
            ["structures", "fortifications", "water"].map(|layer| self.layer(layer));
        for feature in structures.iter().chain(&walls) {
            works.push((text(feature, "kind"), text(feature, "parcel"), feature));
        }
        for feature in &water {
            // The well of a lot is named after it.
            let lot = text(feature, "id").split_once("-water-");
            let lot = lot.map_or("", |(lot, _)| lot);
            works.extend(items(&feature["works"]).map(|w| (w.as_str().unwrap(), lot, feature)));
        }
        for parcel in &parcels {
            let pits = items(&parcel["points"]).filter(|point| point["kind"] == "cesspit");
            works.extend(pits.map(|pit| ("cesspit", text(parcel, "id"), pit)));
        }
        let owned = |(kind, lot, feature): (&str, &str, &Value)| {
            (kind.to_owned(), lot.to_owned(), feature.clone())
        };
        works.into_iter().map(owned).collect()
    }

    /// How many units of each kind of work with upkeep each kind of actor keeps.
    fn kept(&self) -> BTreeMap<(String, String), f64> {
        let settlements = self.section("settlements");
        let (actors, holdings) = (self.layer("actors"), self.layer("holdings"));
        // The first holding of each lot.
        let held = holdings.iter().rev();
        let held = held.filter(|holding| holding["parcel"].is_string());
        let held: BTreeMap<&str, &Value> = held.map(|h| (text(h, "parcel"), h)).collect();
        let mut kept = BTreeMap::new();
        for (kind, lot, feature) in self.works() {
            let work = find(&settlements["works"], "id", &kind);
            if work["upkeep"].is_null() {
                continue;
            }
            let keeper = &work["keeper"];
            let keeper = if keeper["kind"] == "fund" {
                text(keeper, "actor_kind")
            } else {
                let holder = held.get(lot.as_str()).map(|holding| &holding["holder"]);
                // A household keeps what no actor holds.
                let Some(actor) = actors.iter().find(|actor| Some(&actor["id"]) == holder) else {
                    continue;
                };
                text(actor, "kind")
            };
            let size = size(&feature, text(&work["cost"], "unit"));
            *kept.entry((keeper.to_owned(), kind)).or_default() += size;
        }
        kept
    }

    /// Each work on a street segment, with the segment, whose `line` is its centreline.
    fn street_works(&self) -> Vec<(String, Value)> {
        let nodes = self.layer("street-nodes");
        let mut works = Vec::new();
        for mut street in self.layer("street-segments") {
            street["line"] = street_line(&street, &nodes).into();
            for work in names_of(&street["works"]) {
                works.push((work, street.clone()));
            }
        }
        works
    }

    /// Checks that the toll of each work that is kept from one pays for its upkeep, when `carts` carts pay it
    /// in a year, and that there are `count` of them.
    fn assert_tolls_pay(&self, count: usize, carts: f64) {
        let (settlements, levies) = (self.section("settlements"), self.section("levies"));
        let mut found = 0;
        for (kind, street) in self.street_works() {
            let work = find(&settlements["works"], "id", &kind);
            if work["keeper"]["kind"] != "toll" {
                continue;
            }
            let toll = find(&levies["levies"], "id", text(&work["keeper"], "levy"));
            let rate = find(&toll["base"]["rate"]["rates"], "mode", "horse-cart");
            let paid = carts * number(&rate["amount"]);
            let needed = size(&street, text(&work["cost"], "unit")) * self.upkeep(&work);
            assert!(paid >= needed, "{kind}: {paid} of the {needed} it needs");
            found += 1;
        }
        assert_eq!(found, count);
    }

    /// The stone, in cubic metres, and the days of builders that a year's upkeep of all the works of the town
    /// takes, whoever keeps them.
    fn upkeep_takes(&self) -> (f64, f64) {
        let kinds = &self.section("settlements")["works"];
        let mut sizes: BTreeMap<String, f64> = BTreeMap::new();
        for (kind, _, feature) in self.works() {
            let unit = &find(kinds, "id", &kind)["cost"]["unit"];
            *sizes.entry(kind).or_default() += size(&feature, unit.as_str().unwrap());
        }
        let nodes = self.layer("street-nodes");
        let nodes: BTreeMap<&str, &Value> =
            nodes.iter().map(|n| (text(n, "id"), &n["at"])).collect();
        for street in self.layer("street-segments") {
            let mut line = vec![nodes[text(&street, "from")].clone()];
            line.extend(items(&street["via"]).cloned());
            line.push(nodes[text(&street, "to")].clone());
            let length = size(&serde_json::json!({ "line": line }), "metre");
            for work in items(&street["works"]) {
                assert_eq!(work, "paving");
                let area = length * number(&street["width"]) / 10.0;
                *sizes.entry("paving".to_owned()).or_default() += area;
            }
        }
        let (mut stone, mut days) = (0.0, 0.0);
        for (kind, size) in sizes {
            let work = find(kinds, "id", &kind);
            if work["upkeep"].is_null() {
                continue;
            }
            assert_eq!(work["upkeep"]["kind"], "share", "{kind}");
            // The share is in thousandths, and so are the quantities.
            let units = size * number(&work["upkeep"]["share"]) / 1_000_000.0;
            let (goods, labour) = (&work["cost"]["goods"], &work["cost"]["labour"]);
            stone += units * number(&find(goods, "good", "building-stone")["quantity"]);
            days += units * number(&find(labour, "occupation", "builder")["days"]);
        }
        (stone, days)
    }

    /// What the households of a class spend in a year on a rung of its ladder paid in money.
    fn spent_on(&self, class: &str, rung: &str) -> f64 {
        let ladder = &find(&self.section("society")["classes"], "id", class)["ladder"];
        let rung = find(&ladder["rungs"], "id", rung);
        let homes = homes_by_class(&self.files)[class];
        number(&rung["want"]["amount"]) * f64::from(u32::try_from(homes).unwrap())
    }

    /// Each crop of the ruleset, with the hectares that the rural units `units` sow of it in a year.
    fn sown(&self, units: &[Value]) -> Vec<(Value, f64)> {
        let production = self.section("production");
        let crops = items(&production["crops"]).map(|crop| {
            let kind = text(crop, "land_kind");
            let land = units.iter().flat_map(|unit| items(&unit["land"]));
            let land = land.filter(|land| land["kind"] == kind);
            let area: f64 = land.filter_map(|land| land["area"].as_f64()).sum();
            let courses = &find(&production["land_use"]["kinds"], "id", kind)["courses"];
            let share = number(&find(courses, "crop", text(crop, "id"))["share"]);
            (crop.clone(), area / 10_000.0 * share / 1000.0)
        });
        crops.collect()
    }

    /// The share that the levy `levy` takes of what is harvested of `crop`.
    fn share_of_harvest(&self, levy: &str, crop: &Value) -> f64 {
        let levy = find(&self.section("levies")["levies"], "id", levy);
        let shares = items(&levy["base"]["amount"]["shares"]);
        let shares = shares.filter(|share| share["crop"] == crop["id"]);
        shares.map(|share| number(&share["share"]) / 1000.0).sum()
    }

    /// What `levies`, which each take a share of a harvest, bring in a year from the rural units in the
    /// jurisdiction of the actor `actor`, at the ruleset's prices.
    fn harvest_dues(&self, actor: &str, levies: &[&str]) -> f64 {
        let (rules, markets) = (self.section("levies"), self.section("markets"));
        let actor = find(&self.layer("actors").into(), "id", actor);
        let places = names_of(&actor["jurisdiction"]);
        let mut units = self.layer("rural-units");
        units.retain(|unit| places.contains(&text(unit, "id").to_owned()));
        let mut dues = 0.0;
        for (crop, hectares) in self.sown(&units) {
            let price = |output: &Value| {
                let price = find(&markets["prices"], "good", text(output, "good"));
                number(&output["quantity"]) / 1000.0 * number(&price["reference"])
            };
            for levy in levies {
                let share = self.share_of_harvest(levy, &crop);
                if share == 0.0 {
                    continue;
                }
                let first = &find(&rules["levies"], "id", levy)["base"]["amount"]["after"];
                let first = names_of(first);
                let taken: f64 = first
                    .iter()
                    .map(|levy| self.share_of_harvest(levy, &crop))
                    .sum();
                let worth: f64 = items(&crop["outputs"]).map(price).sum();
                dues += hectares * worth * (1.0 - taken) * share;
            }
        }
        dues
    }

    /// The kilograms of winter corn that the villages with a route to the gateway `gateway` can send to the
    /// town in a year, after seed, the tithe and what they eat and lose. A household needs 900 kg of grain.
    /// It eats its peas and beans and half its oats, and the rest of what it needs is winter corn, of which a
    /// tenth is lost in store.
    fn spare_corn(&self, gateway: &str) -> f64 {
        let mut routes = self.layer("routes");
        routes.retain(|route| route["gateway"] == gateway);
        let mut units = self.layer("rural-units");
        units.retain(|unit| routes.iter().any(|route| route["rural_unit"] == unit["id"]));
        let households = units.iter().filter_map(|unit| unit["households"].as_f64());
        let needed = 900.0 * households.sum::<f64>();
        let sown = self.sown(&units);
        let left = |id: &str, tithe: Option<&str>| {
            let (crop, hectares) = sown.iter().find(|(crop, _)| crop["id"] == id).unwrap();
            let grown: f64 = items(&crop["outputs"])
                .map(|o| number(&o["quantity"]))
                .sum();
            let tithe = tithe.map_or(0.0, |tithe| self.share_of_harvest(tithe, crop));
            let seed = number(&crop["seed"]["quantity"]);
            hectares * (grown * (1.0 - tithe) - seed) / 1000.0
        };
        let winter = left("wheat", Some("wheat-tithe")) + left("rye", Some("rye-tithe"));
        let spring = left("oats", Some("oat-tithe")) / 2.0 + left("peas-and-beans", None);
        winter * 0.9 - (needed - spring)
    }

    /// What the commune's taille brings, at 4 sous of 1,200 units from each household in its jurisdiction that
    /// is not one of the great.
    fn taille(&self) -> f64 {
        let mut districts = self.districts();
        districts.retain(|(id, _)| self.governs("commune", std::slice::from_ref(id)));
        let mut buildings = self.layer("structures");
        buildings.retain(|building| {
            let corner = points(&building["footprint"])[0];
            !districts_at(corner, &districts).is_empty()
        });
        let mut homes = self.layer("dwellings");
        homes.retain(|home| buildings.iter().any(|b| b["id"] == home["structure"]));
        let homes = homes.len() - homes_by_class(&self.files)["great"];
        4.0 * 1200.0 * f64::from(u32::try_from(homes).unwrap())
    }

    /// What the commune's excise brings from the drink that the households of the town want in a year, with
    /// 3.5 adults to a household, if half of it is wine and half ale.
    fn excise(&self) -> f64 {
        let classes = &self.section("society")["classes"];
        let homes = homes_by_class(&self.files).into_iter();
        let millilitres: f64 = homes
            .map(|(class, homes)| {
                let ladder = &find(classes, "id", &class)["ladder"];
                let drink = &find(&ladder["rungs"], "id", "drink")["want"]["quantity"];
                number(drink) * f64::from(u32::try_from(homes).unwrap())
            })
            .sum();
        let litres = millilitres / 1000.0 * 3.5 * 365.0;
        let prices = &self.section("markets")["prices"];
        let price = |good| number(&find(prices, "good", good)["reference"]);
        let excise = find(&self.section("levies")["levies"], "id", "drink-excise");
        let rate = number(&excise["base"]["rate"]["rate"]) / 1000.0;
        litres * (price("wine") + price("ale")) / 2.0 * rate
    }

    /// Checks that each charge for upkeep of `chests` covers the works it is for, that the charges
    /// of each chest are within its revenue and allowed excess, and that `chests` keep every
    /// work that an actor keeps. A charge for a kind of work the actor has none of takes nothing.
    fn assert_chests_pay(&self, chests: &[Chest]) {
        let (actors, settlements) = (self.section("actors"), self.section("settlements"));
        let (kept, households) = (self.kept(), self.layer("households"));
        let mut checked = 0;
        for chest in chests {
            let (actor_kind, revenue) = (chest.actor_kind, chest.revenue);
            let actor = find(&actors["actors"], "id", actor_kind);
            let fund = find(&actor["funds"], "id", chest.fund);
            let works: BTreeMap<&str, f64> = kept
                .iter()
                .filter(|((keeper, _), _)| keeper == actor_kind)
                .map(|((_, kind), size)| (kind.as_str(), *size))
                .collect();
            let mut spent = 0.0;
            let mut covered = BTreeMap::new();
            for charge in items(&fund["charges"]) {
                let (amount, purpose) = (&charge["amount"], &charge["purpose"]);
                let sum = match text(amount, "kind") {
                    "share" => revenue * number(&amount["share"]) / 1000.0,
                    "fixed" => number(&amount["money"]),
                    "head" => {
                        let paid = households
                            .iter()
                            .filter(|h| h["kind"] == purpose["institution"]);
                        let heads: f64 = paid.filter_map(|h| h["size"].as_f64()).sum();
                        number(&amount["money"]) * heads
                    }
                    _ => continue,
                };
                if purpose["kind"] == "upkeep" {
                    let work = text(purpose, "work");
                    if !works.contains_key(work) {
                        continue;
                    }
                    covered.insert(work.to_owned(), sum);
                }
                spent += sum;
            }
            for office in items(&actor["offices"]) {
                let allowance = &office["spending"]["allowance"];
                if !allowance.is_null() {
                    spent += number(&office["number"]["count"]) * number(&allowance["amount"]);
                }
            }
            let most = revenue + chest.excess;
            assert!(spent <= most, "{actor_kind}: {spent} of {most}");
            for (kind, size) in works {
                let needed = size * self.upkeep(&find(&settlements["works"], "id", kind));
                let paid = covered.get(kind).copied().unwrap_or_default();
                let is_paid = if chest.short.contains(&kind) {
                    (needed * 0.4..needed).contains(&paid)
                } else {
                    paid >= needed
                };
                assert!(
                    is_paid,
                    "{actor_kind}, {kind}: {paid} of the {needed} it needs"
                );
                checked += 1;
            }
        }
        assert_eq!(checked, kept.len(), "{kept:?}");
    }
}

#[test]
fn the_roman_towns_chests_pay_for_the_upkeep_of_its_works() {
    // The town's description names these too.
    const SHORT: &[&str] = &[
        "basilica",
        "baths",
        "distribution-tank",
        "gate",
        "latrine",
        "market-hall",
        "palaestra",
        "portico",
        "tower",
        "town-hall",
        "warehouse",
    ];
    assert_roman_chests_pay(&Workings::of(checked_in_town("imperial-rome")), SHORT);
}

/// The revenue is within what the sketch gives a town of 10,000 people, 100,000 to 300,000 HS.
#[test]
fn the_large_roman_towns_chests_pay_for_the_upkeep_of_its_works() {
    const SESTERTIUS: f64 = 400.0;
    let town = Workings::of(checked_in_town("imperial-rome-large"));
    let revenue = assert_roman_chests_pay(&town, &[]) / SESTERTIUS;
    assert!((221_000.0..223_000.0).contains(&revenue), "{revenue}");
}

/// The quarries yield the stone, and the builders' yards work the days, that a year's upkeep of the buildings
/// and works of the large Roman town takes. A quarry is worked for 150 days, which the estates' slaves have
/// time for, and a builder works for 250.
#[test]
fn the_large_roman_town_has_the_stone_and_builders_for_its_upkeep() {
    let town = Workings::of(checked_in_town("imperial-rome-large"));
    let (stone, days) = town.upkeep_takes();

    let production = town.section("production");
    let recipe = find(&production["recipes"], "id", "work-quarry");
    let batch = find(&recipe["outputs"], "good", "building-stone");
    let a_day = number(&recipe["venue"]["capacity"]) * number(&batch["quantity"]) / 1000.0;
    let quarry = find(&production["land_use"]["kinds"], "id", "quarry");
    let site = number(&quarry["site"]["hectares"]);
    let hectares = hectares(&town.layer("rural-units"), "quarry");
    let sites = f64::from(u32::try_from(hectares).unwrap()) / site;
    let quarried = sites * a_day * 150.0;
    assert!(stone <= quarried, "{stone} of {quarried}");

    let yard = find(
        &town.section("work")["establishments"],
        "id",
        "builders-yard",
    );
    let builders = number(&find(&yard["posts"], "occupation", "builder")["number"]["count"]);
    let mut yards = town.layer("establishments");
    yards.retain(|establishment| establishment["kind"] == "builders-yard");
    let worked = f64::from(u32::try_from(yards.len()).unwrap()) * builders * 250.0;
    assert!(days <= worked, "{days} of {worked}");

    // What the description gives.
    let given = [(stone, 3_570.0), (days, 37_460.0)];
    assert!(
        given.iter().all(|(is, given)| (is - given).abs() < 10.0),
        "{given:?}"
    );
}

/// Checks that the chests of the Roman town `town` and of its Augustales can each pay, from what comes in
/// every year, for the upkeep of the works it keeps, and that each charge for upkeep covers the works it is
/// for, but for the works of the municipality that are `short` of it. The fees of new magistrates, which come
/// only as offices are filled, are not counted. It gives the revenue of the town, in the base units of money.
fn assert_roman_chests_pay(town: &Workings, short: &'static [&'static str]) -> f64 {
    // What the municipality's leases of public land bring, and the dues of every rich trader.
    let rents = find(
        &town.section("levies")["levies"],
        "id",
        "public-land-lease-rent",
    );
    let holdings = town.layer("holdings");
    let leases = holdings
        .iter()
        .filter(|h| h["tenure"] == "public-land-lease");
    let leases = leases.map(|holding| {
        let rates = &rents["base"]["amount"]["rates"];
        let rate = find(rates, "land", text(holding, "land"));
        holding["area"].as_f64().unwrap() / 10_000.0 * number(&rate["amount"])
    });
    let revenue = leases.sum();
    town.assert_chests_pay(&[
        Chest {
            actor_kind: "municipality",
            fund: "town-chest",
            revenue,
            excess: 0.0,
            short,
        },
        Chest {
            actor_kind: "augustales",
            fund: "cult-chest",
            revenue: town.spent_on("rich-traders", "augustales-dues"),
            excess: 0.0,
            short: &[],
        },
    ]);
    town.assert_tolls_pay(0, 0.0);
    revenue
}

/// The works that the notes of a fund's charges for upkeep count.
struct Noted {
    fund: &'static str,
    /// The kind of settlement whose day wages are paid, or nothing for one that is given no wage of its own.
    settlement: &'static str,
    /// The yearly revenue that the shares are of, in sesterces.
    revenue: f64,
    /// How many units there are of each kind of work.
    works: &'static [(&'static str, f64)],
}

/// The works in the notes of the Roman charges for upkeep, but for the towns' aqueduct, whose charge is for
/// its stone alone.
const NOTED: [Noted; 6] = [
    Noted {
        fund: "town-chest",
        settlement: "",
        revenue: 100_000.0,
        works: &[
            ("water-tower", 12.0),
            ("fountain", 40.0),
            ("sewer", 3_000.0),
            ("baths", 3.0),
            ("latrine", 3.0),
            ("market-place", 5_000.0),
            ("bridge", 20.0),
            ("quay", 100.0),
            ("harbour", 100.0),
            ("portico", 4.0),
            ("theatre", 1.0),
            ("amphitheatre", 1.0),
            ("temple", 8.0),
            ("shrine", 40.0),
            ("warehouse", 3.0),
            ("public-well", 40.0),
        ],
    },
    Noted {
        fund: "town-chest",
        settlement: "",
        revenue: 36_000.0,
        works: &[
            ("distribution-tank", 1.0),
            ("market-hall", 1.0),
            ("basilica", 1.0),
            ("town-hall", 1.0),
            ("gate", 4.0),
            ("tower", 8.0),
            ("palaestra", 1.0),
        ],
    },
    Noted {
        fund: "cult-chest",
        settlement: "",
        revenue: 0.0,
        works: &[("guild-hall", 1.0)],
    },
    Noted {
        fund: "fiscus",
        settlement: "rome",
        revenue: 0.0,
        works: &[
            ("palace", 1.0),
            ("barracks", 20.0),
            ("imperial-aqueduct", 450_000.0),
            ("imperial-tank", 247.0),
            ("street-basin", 591.0),
            ("baths", 30.0),
            ("theatre", 3.0),
            ("amphitheatre", 1.0),
            ("portico", 30.0),
            ("basilica", 4.0),
            ("market-hall", 3.0),
            ("imperial-sewer", 40_000.0),
            ("imperial-bridge", 800.0),
            ("imperial-quay", 3_000.0),
            ("imperial-harbour", 2_000.0),
            ("imperial-gate", 18.0),
            ("imperial-tower", 50.0),
            ("temple", 100.0),
            ("latrine", 100.0),
            ("market-place", 60_000.0),
            ("palaestra", 5.0),
        ],
    },
    Noted {
        fund: "annona",
        settlement: "rome",
        revenue: 0.0,
        works: &[("warehouse", 100.0)],
    },
    Noted {
        fund: "garrison-chest",
        settlement: "",
        revenue: 0.0,
        works: &[("fort", 1.0)],
    },
];

#[test]
fn the_roman_charges_for_upkeep_cover_the_works_in_their_notes() {
    const SESTERTIUS: f64 = 400.0;
    let town = Workings::of(checked_in_town("imperial-rome"));
    let (actors, settlements) = (town.section("actors"), town.section("settlements"));
    let funds = items(&actors["actors"]).flat_map(|actor| items(&actor["funds"]));
    let mut checked = 0;
    for fund in funds {
        for charge in items(&fund["charges"]) {
            let (amount, purpose) = (&charge["amount"], &charge["purpose"]);
            let work = text(purpose, "work");
            if purpose["kind"] != "upkeep" || work == "aqueduct" {
                continue;
            }
            let mut noted = NOTED.iter().filter(|noted| fund["id"] == noted.fund);
            let found = noted.find_map(|noted| {
                let (_, units) = noted.works.iter().find(|(kind, _)| *kind == work)?;
                Some((noted, units))
            });
            let (noted, units) = found.unwrap_or_else(|| panic!("no count of {work}"));
            let paid = if amount["kind"] == "share" {
                noted.revenue * SESTERTIUS * number(&amount["share"]) / 1000.0
            } else {
                number(&amount["money"])
            };
            let kind = find(&settlements["works"], "id", work);
            let needed = units * town.upkeep_in(&kind, noted.settlement);
            let fund = noted.fund;
            assert!(
                paid >= needed,
                "{fund}, {work}: {paid} of the {needed} it needs"
            );
            checked += 1;
        }
    }
    let counted = NOTED.iter().map(|noted| noted.works.len());
    assert_eq!(checked, counted.sum::<usize>());
}

/// The funds that keep the French town's works can each pay for their upkeep, and each charge for
/// upkeep covers the works it is for. The priory and the chapter cannot also feed their households
/// out of rent and alms, and fall short by no more than is stated here.
///
/// The commune's excise and taille need a charter that nothing in the document grants, and the rate of the
/// taille is assumed. The Crown's income is that from the rest of its domain, which must also pay for its
/// court, without the tolls at the gates. The lordship's is its champart on wheat, and the parish's the
/// tithes on the crops of the town's fields.
#[test]
fn the_french_towns_chests_pay_for_the_upkeep_of_its_works() {
    let town = Workings::of(checked_in_town("high-medieval-france"));
    // The priory and the chapter are 5.0 and 3.8 livres short.
    assert_french_chests_pay(&town, [121_000.0, 92_000.0]);
    town.assert_tolls_pay(0, 0.0);
}

/// The same for the large French town, whose priory and chapter have land enough to feed their households
/// too. Its bridge is kept from a toll. The carts that pay it are those that bring the winter corn that the
/// villages beyond the river can spare.
#[test]
fn the_large_french_towns_chests_pay_for_the_upkeep_of_its_works() {
    let town = Workings::of(checked_in_town("high-medieval-france-large"));
    assert_french_chests_pay(&town, [0.0, 0.0]);
    let modes = &town.section("markets")["carriage"]["modes"];
    let load = number(&find(modes, "id", "horse-cart")["load"]["kilograms"]);
    let carts = town.spare_corn("south-street-end-gateway") / load;
    town.assert_tolls_pay(1, carts.floor());
}

/// Checks the chests of the French town `town`, whose priory and chapter fall short by no more than `short`,
/// in the base units of money.
fn assert_french_chests_pay(town: &Workings, short: [f64; 2]) {
    // The rent of the farms on a demesne of the actor `holder`.
    let rents = find(&town.section("levies")["levies"], "id", "farm-rent");
    let holdings = town.layer("holdings");
    let rent = |holder: &str| -> f64 {
        let demesnes = holdings.iter().filter(|h| h["holder"] == holder);
        let demesnes: Vec<&str> = demesnes.map(|h| text(h, "id")).collect();
        let farms = holdings
            .iter()
            .filter(|h| h["tenure"] == "farm-lease" && demesnes.contains(&text(h, "held_of")));
        let rents = farms.map(|farm| {
            let rates = &rents["base"]["amount"]["rates"];
            let rate = find(rates, "land", text(farm, "land"));
            farm["area"].as_f64().unwrap() / 10_000.0 * number(&rate["amount"])
        });
        rents.sum()
    };
    let chest = |actor_kind, fund, revenue, excess| Chest {
        actor_kind,
        fund,
        revenue,
        excess,
        short: &[],
    };
    // What the Crown has from the rest of its domain, and the keep of its court at full strength.
    let income = find(
        &town.section("levies")["remittances"],
        "id",
        "domain-income",
    );
    let payments = u32::try_from(items(&income["dates"]).count()).unwrap();
    let domain = number(&income["amount"]["amount"]) * f64::from(payments);
    let crown = find(&town.section("actors")["actors"], "id", "crown");
    let keep = find(
        &find(&crown["funds"], "id", "domain")["charges"],
        "id",
        "court",
    );
    let households = &town.section("work")["institutional_households"];
    let court = find(households, "id", "travelling-court");
    let court = number(&court["places"]["count"]) * number(&keep["amount"]["money"]);
    let priory = rent("priory") + town.spent_on("great", "priory-alms");
    let chapter = rent("chapter") + town.spent_on("notables", "hospital-alms");
    let commune = town.taille() + town.excise();
    let lordship = town.harvest_dues("lordship", &["wheat-champart"]);
    let tithes = [
        "wheat-tithe",
        "rye-tithe",
        "barley-tithe",
        "oat-tithe",
        "wine-tithe",
        "garden-tithe",
    ];
    let parish = town.harvest_dues("parish", &tithes);
    town.assert_chests_pay(&[
        chest("commune", "town-chest", commune, 0.0),
        chest("crown", "domain", domain, -court),
        chest("lordship", "lordship-chest", lordship, 0.0),
        chest("parish", "tithe-store", parish, 0.0),
        chest("priory", "priory-chest", priory, short[0]),
        chest("chapter", "chapter-chest", chapter, short[1]),
    ]);
}

impl Workings {
    /// The kinds of establishment that take goods in bulk: grain dealers', which have no recipe,
    /// and those with a recipe at which a worker uses up more in a day of ten hours than a porter
    /// carries at once. Water does not count, since it is not brought by cart.
    fn bulk_kinds(&self) -> BTreeSet<String> {
        let (goods, markets) = (self.section("goods"), self.section("markets"));
        let porter = find(&markets["carriage"]["modes"], "id", "porter");
        let load = number(&porter["load"]["kilograms"]);
        let kilograms = |input: &Value| {
            let good = find(&goods["goods"], "id", text(input, "good"));
            if good["flow"].is_object() {
                return 0.0;
            }
            // A quantity is in items of a good that is counted, and otherwise in thousandths of
            // its unit. The mass is in grams.
            let thousandths = if good["unit"].is_object() {
                1.0
            } else {
                1000.0
            };
            number(&input["quantity"]) * number(&good["mass"]) / thousandths / 1000.0
        };
        let mut kinds = BTreeSet::from(["grain-shop".to_owned()]);
        for recipe in self.rules("production", "recipes") {
            let Some(kind) = recipe["venue"]["establishment_kind"].as_str() else {
                continue;
            };
            let used: f64 = items(&recipe["inputs"]).map(kilograms).sum();
            let labour = items(&recipe["labour"]);
            let minutes: f64 = labour.map(|labour| number(&labour["minutes"])).sum();
            if used * 600.0 > load * minutes {
                kinds.insert(kind.to_owned());
            }
        }
        kinds
    }

    /// The kinds of street that carts can use.
    fn cart_roads(&self) -> BTreeSet<String> {
        let markets = self.section("markets");
        let modes = items(&markets["carriage"]["modes"]);
        let carts = modes.filter(|mode| text(mode, "id").ends_with("-cart"));
        let legs = carts.flat_map(|cart| items(&cart["legs"]));
        legs.map(|leg| leg.as_str().unwrap().to_owned()).collect()
    }
}

/// The validator joins streets of every kind, so a town whose market could be reached only by
/// footpath would have no finding.
#[test]
fn carts_can_reach_the_market_and_each_establishment_with_bulk_goods_from_every_gateway() {
    for town in CHECKED_IN {
        let workings = Workings::of(town);
        let roads = workings.cart_roads();
        let mut streets = workings.layer("street-segments");
        streets.retain(|street| roads.contains(text(street, "kind")));
        let kinds = workings.bulk_kinds();
        let mut establishments = workings.layer("establishments");
        establishments.retain(|e| kinds.contains(text(e, "kind")));
        let mut places = workings.layer("structures");
        places.retain(|place| {
            ["market-hall", "market-place"].contains(&text(place, "kind"))
                || establishments.iter().any(|e| e["structure"] == place["id"])
        });
        for kind in ["market-hall", "market-place"] {
            let found = places.iter().any(|place| place["kind"] == kind);
            assert!(found, "{} has no {kind}", town.name);
        }
        assert!(!establishments.is_empty(), "{}", town.name);
        let gateways = workings.layer("gateways");
        assert!(!gateways.is_empty(), "{}", town.name);
        for gateway in &gateways {
            let mut reached = BTreeSet::from([text(gateway, "node")]);
            loop {
                let before = reached.len();
                for street in &streets {
                    let ends = [text(street, "from"), text(street, "to")];
                    if ends.iter().any(|end| reached.contains(end)) {
                        reached.extend(ends);
                    }
                }
                if reached.len() == before {
                    break;
                }
            }
            let mut cut_off = places.clone();
            cut_off.retain(|place| {
                !items(&place["entrances"]).any(|entrance| {
                    streets.iter().any(|street| {
                        street["id"] == entrance["along"] && reached.contains(text(street, "from"))
                    })
                })
            });
            let cut_off: Vec<&str> = cut_off.iter().map(|place| text(place, "id")).collect();
            let gateway = text(gateway, "id");
            assert!(
                cut_off.is_empty(),
                "{}: carts from {gateway} cannot reach {cut_off:?}",
                town.name
            );
        }
    }
}
