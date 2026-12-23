//! The reference towns checked in under `cities/`: each directory is what its description
//! builds, loads, saves back unchanged, validates against its ruleset, and has what the ruleset's
//! rules need: superiors and actors for its dues, inputs for its establishments, sources for its
//! classes' needs and keepers for its works.
//!
//! Run with `TENURE_UPDATE_FIXTURES=1` to rewrite the directories from the descriptions.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tenure_core::directory::CityDirectory;
use tenure_core::document::{DocumentWriter, ParsedDocument};
use tenure_core::layers::{LAYERS, Layers};
use tenure_core::ruleset::Ruleset;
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

/// Every household of each town is measured against its ruleset's shares of the classes, which
/// the test above shows it is within: with the shares replaced by one the town cannot have, the
/// finding counts them all, and knows the class of each.
#[test]
fn the_classes_of_each_town_are_measured_over_all_its_households() {
    for (town, households) in CHECKED_IN.iter().zip([100, 107]) {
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
        assert_eq!(measured, (households, 0), "{}", town.name);
    }
}

/// The codes of the findings about food of the French town with `times` as many homes in the same
/// buildings, let as they are, and the land of its region divided by `divisor`.
fn food_findings(times: usize, divisor: u64) -> Vec<&'static str> {
    let town = CHECKED_IN
        .iter()
        .find(|town| town.name == "high-medieval-france")
        .unwrap();
    let mut files = checked_in(town);
    for layer in ["dwellings", "holdings", "rural-units"] {
        let mut lines = BTreeMap::new();
        for mut feature in features(&files, layer) {
            let areas = feature.get_mut("land").and_then(Value::as_array_mut);
            for land in areas.into_iter().flatten() {
                land["area"] = (land["area"].as_u64().unwrap() / divisor).into();
            }
            lines.insert(text(&feature, "id").to_owned(), format!("{feature}\n"));
            if layer != "dwellings" && feature["dwelling"].is_null() {
                continue;
            }
            for n in 1..times {
                let mut copy = feature.clone();
                for field in ["id", "dwelling"] {
                    if let Some(id) = feature[field].as_str() {
                        copy[field] = format!("{id}-copy-{n}").into();
                    }
                }
                lines.insert(text(&copy, "id").to_owned(), format!("{copy}\n"));
            }
        }
        let lines: String = lines.into_values().collect();
        files.insert(format!("authored/{layer}.jsonl"), lines.into_bytes());
    }
    let mut document = ParsedDocument::from_files(files, &LAYERS).unwrap();
    let layers = Layers::load(&mut document).unwrap();
    let ruleset = Ruleset::read_dir(&town.ruleset()).unwrap();
    let findings = validate(&layers, Some(&ruleset));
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
        recipes.retain(|recipe| self.has_venue(&recipe["venue"], &land));
        while let Some(at) = recipes.iter().position(|r| can_be_worked(r, &goods)) {
            goods.extend(names(&recipes.remove(at)["outputs"], "good"));
        }
        goods
    }

    /// Whether the town has a place of the kind a recipe is worked in.
    fn has_venue(&self, venue: &Value, land: &BTreeSet<String>) -> bool {
        match text(venue, "kind") {
            "establishment" => {
                let establishments = self.layer("establishments");
                establishments
                    .iter()
                    .any(|e| e["kind"] == venue["establishment_kind"])
            }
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
        for holding in &holdings {
            let tenure = tenures
                .iter()
                .find(|t| t["id"] == holding["tenure"])
                .unwrap();
            let superior = holdings.iter().find(|h| h["id"] == holding["held_of"]);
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

/// A work kept from an actor's fund or from a toll has an actor of the kind with jurisdiction over
/// the town, and over its gateways where it is kept from a toll.
#[test]
fn each_work_kept_by_an_actor_has_one() {
    for town in CHECKED_IN {
        let town = Workings::of(town);
        let levies = town.rules("levies", "levies");
        let present: BTreeSet<String> = ["structures", "fortifications"]
            .iter()
            .flat_map(|layer| town.layer(layer))
            .map(|feature| text(&feature, "kind").to_owned())
            .collect();
        for work in town.rules("settlements", "works") {
            let keeper = &work["keeper"];
            if !present.contains(text(&work, "id")) {
                continue;
            }
            let mut places = town.ids("districts");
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
    let private = |well: &&Value| text(well, "id").contains("-water-");
    let wells: Vec<&Value> = water.iter().filter(|w| w["kind"] == "well").collect();
    let private = wells.iter().copied().filter(private).count();
    assert_eq!(wells.len() - private, 2);
    // The sketch has private wells in 10 to 30% of houses.
    assert!((10..=30).contains(&(100 * private / parcels.len())));
}

/// The figures the specification and the description give for the Roman town.
#[test]
fn the_roman_town_is_the_size_and_make_up_documented() {
    let town = CHECKED_IN.iter().find(|town| town.name == "imperial-rome");
    let files = checked_in(town.unwrap());
    let [parcels, structures, establishments, water, units] = [
        "parcels",
        "structures",
        "establishments",
        "water",
        "rural-units",
    ]
    .map(|layer| features(&files, layer));
    assert_eq!((parcels.len(), establishments.len()), (86, 18));

    let kinds = tally(structures.iter().map(|structure| text(structure, "kind")));
    assert_eq!(structures.len() - kinds["market-place"], 75);
    let homes = ["domus", "house", "insula", "lodging-house"].map(|kind| kinds[kind]);
    assert_eq!(homes, [7, 51, 5, 1]);

    let expected = counts(&[
        ("destitute", 4),
        ("labourers", 35),
        ("notables", 4),
        ("rich-traders", 3),
        ("shopkeepers", 32),
        ("smallholders", 29),
    ]);
    assert_eq!(homes_by_class(&files), expected);

    let trades = tally(establishments.iter().map(|e| text(e, "kind")));
    let expected = [
        ("bakery", 2),
        ("bank", 1),
        ("butchery", 1),
        ("grain-shop", 1),
        ("tavern", 7),
        ("tax-office", 1),
        ("weaving-shop", 5),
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
    let wheat = units.iter().flat_map(|unit| items(&unit["land"]));
    let wheat = wheat.filter(|land| land["kind"] == "wheat-arable");
    let area: u64 = wheat.filter_map(|land| land["area"].as_u64()).sum();
    assert_eq!(area / 10_000, 865);
    // One site, which yields the stone that the upkeep of the town takes.
    let quarries = units.iter().flat_map(|unit| items(&unit["land"]));
    let quarries = quarries.filter(|land| land["kind"] == "quarry");
    let areas: Vec<_> = quarries.map(|land| land["area"].as_u64()).collect();
    assert_eq!(areas, [Some(10_000)]);
}

/// Every house of the Roman town is within 80 m of a fountain or a public well, the most the
/// sketch allows, measured from its nearest corner.
#[test]
fn no_house_of_the_roman_town_is_far_from_water() {
    let town = CHECKED_IN.iter().find(|town| town.name == "imperial-rome");
    let files = checked_in(town.unwrap());
    let at = |feature: &Value| {
        let at = &feature["at"];
        Some((at[0].as_i64()?, at[1].as_i64()?))
    };
    let water = features(&files, "water");
    let public = water
        .iter()
        .filter(|water| ["fountain", "public-well"].contains(&text(water, "kind")));
    let public: Vec<_> = public.filter_map(at).collect();
    assert_eq!(public.len(), 5);
    let homes: BTreeSet<String> = features(&files, "dwellings")
        .iter()
        .map(|dwelling| text(dwelling, "structure").to_owned())
        .collect();
    for structure in features(&files, "structures") {
        if !homes.contains(text(&structure, "id")) {
            continue;
        }
        // The corner of the building nearest to any of the water.
        let corners = items(&structure["footprint"]);
        let near = corners.filter_map(|corner| {
            let (x, y) = (corner[0].as_i64()?, corner[1].as_i64()?);
            let squared = public.iter().map(|(a, b)| (x - a).pow(2) + (y - b).pow(2));
            squared.min()
        });
        assert!(near.min().unwrap() <= 800 * 800, "{}", structure["id"]);
    }
}

/// The chests of the Roman town and of its Augustales can each pay, from what comes in every year,
/// for the upkeep of the works it keeps, and each charge for upkeep covers the works it is for. The
/// fees of new magistrates, which come only as offices are filled, are not counted.
#[test]
fn the_roman_towns_chests_pay_for_the_upkeep_of_its_works() {
    let town = CHECKED_IN.iter().find(|town| town.name == "imperial-rome");
    let files = checked_in(town.unwrap());
    let ruleset = |section: &str| -> Value {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rulesets/imperial-rome");
        let file = std::fs::read(path.join(format!("{section}.json"))).unwrap();
        serde_json::from_slice(&file).unwrap()
    };
    let [settlements, actors, levies, markets, terms, classes] = [
        "settlements",
        "actors",
        "levies",
        "markets",
        "work",
        "society",
    ]
    .map(ruleset);
    // A number of the ruleset, which may be given with its source and note.
    let number = |value: &Value| value.as_f64().or(value["value"].as_f64()).unwrap();
    let find = |list: &Value, field: &str, id: &str| -> Value {
        let found = items(list).find(|item| item[field] == id);
        found.unwrap_or_else(|| panic!("no {id}")).clone()
    };

    // The upkeep of a unit of each kind of work, at the reference prices and the town's wage.
    let builder = find(&terms["terms_of_hire"], "id", "builder-by-day");
    let wage = number(&items(&builder["pay"]["rates"]).last().unwrap()["amount"]);
    let upkeep = |work: &Value| {
        let cost = &work["cost"];
        let goods = items(&cost["goods"]).map(|input| {
            let price = find(&markets["prices"], "good", text(input, "good"));
            number(&input["quantity"]) * number(&price["reference"])
        });
        let labour = items(&cost["labour"]).map(|input| {
            assert_eq!(input["occupation"], "builder");
            number(&input["days"]) * wage
        });
        let build = (goods.sum::<f64>() + labour.sum::<f64>()) / 1000.0;
        build * number(&work["upkeep"]["share"]) / 1000.0
    };

    // How many units of each kind of work each kind of actor keeps.
    let point = |at: &Value| {
        (
            at[0].as_f64().unwrap() / 10.0,
            at[1].as_f64().unwrap() / 10.0,
        )
    };
    let mut kept: BTreeMap<(String, String), f64> = BTreeMap::new();
    let [structures, water, seated, households, holdings] =
        ["structures", "water", "actors", "households", "holdings"]
            .map(|layer| features(&files, layer));
    let kind_of = |id: &str| seated.iter().find(|actor| actor["id"] == id);
    let mut works: Vec<(String, &Value)> = Vec::new();
    works.extend(structures.iter().map(|s| (text(s, "kind").to_owned(), s)));
    let walls = features(&files, "fortifications");
    works.extend(walls.iter().map(|w| (text(w, "kind").to_owned(), w)));
    for water in &water {
        works.extend(items(&water["works"]).map(|w| (w.as_str().unwrap().to_owned(), water)));
    }
    for (kind, feature) in works {
        let work = find(&settlements["works"], "id", &kind);
        if work["upkeep"].is_null() {
            continue;
        }
        let keeper = if work["keeper"]["kind"] == "fund" {
            text(&work["keeper"], "actor_kind").to_owned()
        } else {
            let lot = feature["parcel"].as_str();
            let holding = lot.and_then(|lot| holdings.iter().find(|h| h["parcel"] == lot));
            // A household keeps what no actor holds.
            let Some(actor) = holding.and_then(|h| kind_of(text(h, "holder"))) else {
                continue;
            };
            text(actor, "kind").to_owned()
        };
        let size = match text(&work["cost"], "unit") {
            "each" => 1.0,
            "metre" => {
                let line: Vec<_> = items(&feature["line"]).map(point).collect();
                let lengths = line.windows(2).map(|ends| {
                    let ((a, b), (x, y)) = (ends[0], ends[1]);
                    (x - a).hypot(y - b)
                });
                lengths.sum()
            }
            "square-metre" => {
                let ring: Vec<_> = items(&feature["footprint"]).map(point).collect();
                let next = ring.iter().cycle().skip(1);
                let doubled = ring.iter().zip(next).map(|((a, b), (x, y))| a * y - x * b);
                doubled.sum::<f64>() / 2.0
            }
            unit => panic!("{kind} is measured by the {unit}"),
        };
        *kept.entry((keeper, kind)).or_default() += size;
    }

    // What the municipality's leases of public land bring, and the dues of every rich trader.
    let rents = find(&levies["levies"], "id", "public-land-lease-rent");
    let leases = holdings
        .iter()
        .filter(|h| h["tenure"] == "public-land-lease");
    let leases = leases.map(|holding| {
        let rate = find(
            &rents["base"]["amount"]["rates"],
            "land",
            text(holding, "land"),
        );
        holding["area"].as_f64().unwrap() / 10_000.0 * number(&rate["amount"])
    });
    let traders = find(&classes["classes"], "id", "rich-traders");
    let dues = find(&traders["ladder"]["rungs"], "id", "augustales-dues");
    let members = homes_by_class(&files)["rich-traders"];
    let dues = number(&dues["want"]["amount"]) * f64::from(u32::try_from(members).unwrap());

    let mut checked = 0;
    for (actor_kind, fund, revenue) in [
        ("municipality", "town-chest", leases.sum::<f64>()),
        ("augustales", "cult-chest", dues),
    ] {
        let actor = find(&actors["actors"], "id", actor_kind);
        let fund = find(&actor["funds"], "id", fund);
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
            spent += sum;
            if purpose["kind"] == "upkeep" {
                covered.insert(text(purpose, "work").to_owned(), sum);
            }
        }
        for office in items(&actor["offices"]) {
            let allowance = &office["spending"]["allowance"];
            if !allowance.is_null() {
                spent += number(&office["number"]["count"]) * number(&allowance["amount"]);
            }
        }
        assert!(spent <= revenue, "{actor_kind}: {spent} of {revenue}");
        for ((_, kind), size) in kept.iter().filter(|((keeper, _), _)| keeper == actor_kind) {
            let needed = size * upkeep(&find(&settlements["works"], "id", kind));
            let paid = covered.get(kind).copied().unwrap_or_default();
            assert!(paid >= needed, "{kind}: {paid} of the {needed} it needs");
            checked += 1;
        }
    }
    assert_eq!(checked, kept.len(), "{kept:?}");
}
