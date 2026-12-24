//! Tests of tier 4, balance.
//!
//! By the fixture ruleset a grown man of the poor, whose ladder asks least, needs 700
//! thousandths of a unit of bread grain a day, which is 700 g of wheat: a ration. The smallest
//! household its priors allow has 3 persons. One is grown and consumes at least 800 thousandths
//! of a man's share, and the others at least 200 each, so a household needs 1.2 rations. That is
//! what a dwelling needs that is a whole house, and one that is a floor, a room or a bed needs the
//! 0.8 of one person.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::*;
use crate::document::ParsedDocument;
use crate::layers::{LAYERS, Layers};
use crate::validate::tests::{
    Sequence, edit, fixture_city, fixture_ruleset, id, revalidate_with, summary,
};
use crate::validate::{Change, Check, Validation};

const CHECKS: &[Check] = &[check];

/// A city as the records of its upper layers. Its dwellings are all in one structure, `building`
/// on the parcel `plot`.
struct Town {
    dwellings: usize,
    /// The share of a building that each dwelling is.
    share: &'static str,
    units: Vec<Value>,
    legs: Vec<Value>,
    gateways: Vec<&'static str>,
    households: Vec<Value>,
    well: bool,
    /// The width in metres of a block of open ground 400 m deep, beside the one the building
    /// fills, and none for 0.
    field: u32,
    /// Structures besides the one with the dwellings, on the same parcel.
    structures: Vec<Value>,
    /// Records of other layers, each with its layer's name.
    others: Vec<(&'static str, Value)>,
}

/// A town of `dwellings` dwellings with one village, `vale`, of 40 households on `hectares`
/// hectares of arable, whose route comes over the leg `track` to a river port.
fn town(dwellings: usize, hectares: u64) -> Town {
    Town {
        dwellings,
        share: "house",
        units: vec![json!({"id": "vale", "status": "canon", "households": 40,
            "land": [{"kind": "arable", "area": hectares * 10_000}]})],
        legs: vec![json!({"id": "track", "status": "canon", "kind": "road", "length": 5000})],
        gateways: vec!["river-port"],
        households: Vec::new(),
        well: true,
        field: 0,
        structures: Vec::new(),
        others: Vec::new(),
    }
}

/// The ring of a rectangle `width` metres wide and 400 m deep, clear of the town's building.
fn field(width: u32) -> Value {
    let east = 200 + 10 * width;
    json!([[200, 0], [east, 0], [east, 4000], [200, 4000]])
}

impl Town {
    fn layers(&self) -> Layers {
        let mut files: BTreeMap<&str, Vec<Value>> = BTreeMap::new();
        let ring = json!([[0, 0], [100, 0], [100, 100], [0, 100]]);
        let mut blocks = vec![json!({"id": "block", "status": "canon", "ring": ring})];
        if self.field > 0 {
            blocks.push(json!({"id": "field", "status": "canon", "ring": field(self.field)}));
        }
        files.insert("city-blocks", blocks);
        files.insert(
            "parcels",
            vec![json!({"id": "plot", "status": "canon", "city_block": "block", "ring": ring})],
        );
        let mut structures = vec![
            json!({"id": "building", "status": "canon", "parcel": "plot", "kind": "house",
                "height": 60, "footprint": ring}),
        ];
        structures.extend(self.structures.iter().cloned());
        files.insert("structures", structures);
        files.insert(
            "street-nodes",
            vec![json!({"id": "entry", "status": "canon", "at": [0, 0]})],
        );
        let dwelling = |n| {
            json!({"id": format!("home-{n:05}"), "status": "canon", "structure": "building",
                "share": self.share, "floor_area": 20})
        };
        files.insert("dwellings", (0..self.dwellings).map(dwelling).collect());
        let gateway = |(n, kind): (usize, &&str)| json!({"id": format!("gateway-{n}"), "status": "canon", "node": "entry", "kind": kind});
        files.insert(
            "gateways",
            self.gateways.iter().enumerate().map(gateway).collect(),
        );
        if !self.gateways.is_empty() && !self.units.is_empty() {
            files.insert(
                "routes",
                vec![
                    json!({"id": "vale-route", "status": "canon", "rural_unit": "vale",
                    "gateway": "gateway-0", "legs": ["track"]}),
                ],
            );
        }
        files.insert("rural-units", self.units.clone());
        files.insert("route-legs", self.legs.clone());
        files.insert("households", self.households.clone());
        if self.well {
            files.insert(
                "water",
                vec![json!({"id": "well", "status": "canon", "kind": "well", "at": [5, 5]})],
            );
        }
        for (layer, record) in &self.others {
            files.entry(layer).or_default().push(record.clone());
        }
        let files = files.into_iter().map(|(layer, mut records)| {
            records.sort_by_key(|record| record["id"].to_string());
            let lines: Vec<_> = records.iter().map(|record| format!("{record}\n")).collect();
            let file = format!("authored/{layer}.jsonl");
            (file, lines.concat().into_bytes())
        });
        let mut document = ParsedDocument::from_files(files, &LAYERS).unwrap();
        Layers::load(&mut document).unwrap()
    }

    /// The findings of balance alone.
    fn found(&self, ruleset: &Ruleset) -> Vec<Finding> {
        Validation::with_checks(&self.layers(), Some(ruleset), CHECKS).findings()
    }

    /// The code of its only finding, or `None` if it has none.
    fn code(&self, ruleset: &Ruleset) -> Option<&'static str> {
        let found = self.found(ruleset);
        assert!(found.len() <= 1, "{found:#?}");
        found.first().map(|finding| finding.code)
    }
}

/// Changes a part of a ruleset as JSON.
fn change<T: Serialize + DeserializeOwned>(part: &mut T, f: impl FnOnce(&mut Value)) {
    let mut json = serde_json::to_value(&*part).unwrap();
    f(&mut json);
    *part = serde_json::from_value(json).unwrap();
}

/// The object of a list whose identifier is `id`.
fn named<'a>(list: &'a mut Value, id: &str) -> &'a mut Value {
    let items = list.as_array_mut().unwrap();
    items.iter_mut().find(|item| item["id"] == id).unwrap()
}

/// The fixture ruleset without the wheat its soldiers bring home as plunder, whose outside markets
/// sell 25,500 kg of wheat a year: 69.86 kg a day, or 99.8 rations, which round up to 100.
fn limited() -> Ruleset {
    let mut ruleset = fixture_ruleset();
    change(&mut ruleset.mechanisms.settlements.campaigns, |campaigns| {
        named(campaigns, "siege")["returns"]["service_plunder"] = json!([]);
    });
    change(&mut ruleset.mechanisms.markets.outside_markets, |markets| {
        named(markets, "rouen")["goods"][0]["sells"]["quantity"] = json!(25_500_000);
    });
    ruleset
}

/// [`limited`] without the wheat paid for service in the host and to the holders of prebends.
fn paid_in_money() -> Ruleset {
    let mut ruleset = limited();
    change(&mut ruleset.mechanisms.work.labour_obligations, |owed| {
        named(owed, "host")
            .as_object_mut()
            .unwrap()
            .remove("during");
    });
    change(&mut ruleset.mechanisms.holdings.tenures, |tenures| {
        named(tenures, "prebend")
            .as_object_mut()
            .unwrap()
            .remove("portion");
    });
    ruleset
}

/// [`limited`] with a causeway that carries one tonne a day. A tonne of wheat is 1428.6 rations,
/// which round up to 1429.
fn narrow() -> Ruleset {
    let mut ruleset = limited();
    change(&mut ruleset.mechanisms.settlements.works, |works| {
        named(works, "causeway")["effects"][0]["capacity"] = json!(1);
    });
    ruleset
}

/// [`limited`] with river ports that pass one tonne a day in winter and nothing in the rest of
/// the year.
fn narrow_gateways() -> Ruleset {
    let mut ruleset = limited();
    change(&mut ruleset.mechanisms.markets.gateways, |kinds| {
        named(kinds, "river-port")["capacity"] = json!([{"season": "winter", "tonnes": 1}]);
    });
    ruleset
}

/// A ruleset of the repository.
fn historical(name: &str) -> Ruleset {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../rulesets");
    Ruleset::read_dir(&Path::new(root).join(name)).unwrap()
}

fn number(finding: &Finding, name: &str) -> i64 {
    finding.numbers[name]
}

#[test]
fn a_city_that_needs_more_than_land_and_markets_give_is_reported() {
    // A hectare of wheat yields 720 kg, times 1.25 on good land and 1.25 with the most dung:
    // 1125 kg, less 180 kg of seed. A course of 334 thousandths makes that 315.6 kg for each
    // hectare of arable. 120 ha give 37,876 kg a year, 103.8 kg or 148.2 rations a day, which
    // round up to 149, and the markets add 100. What the village eats itself is not taken away.
    let ruleset = limited();
    // 208 dwellings need 249.6 rations, which round down to 249.
    assert_eq!(town(208, 120).code(&ruleset), None);
    assert_eq!(town(209, 120).code(&ruleset), Some(FOOD_SHORT_OF_LAND));

    let found = town(400, 120).found(&ruleset);
    let [finding] = found.as_slice() else {
        panic!("{found:#?}")
    };
    assert_eq!(finding.severity, crate::finding::Severity::Error);
    assert!(finding.features.is_empty());
    assert_eq!(number(finding, "rations_needed"), 480);
    assert_eq!(number(finding, "rations_dwellings"), 480);
    assert_eq!(number(finding, "rations_institutions"), 0);
    assert_eq!(number(finding, "dwellings"), 400);
    assert_eq!(number(finding, "rations_plane"), 0);
    assert_eq!(number(finding, "rations_grown"), 149);
    assert_eq!(number(finding, "rations_carried"), 149);
    assert_eq!(number(finding, "rations_outside"), 100);
    // The river port passes 60 tonnes a day.
    assert_eq!(number(finding, "rations_gateways"), 85_715);
    let message = &finding.message;
    assert!(message.contains("can be sent 249: 149 grown"), "{message}");
    assert!(message.starts_with("If every dwelling is lived in all year"));
    assert!(message.ends_with("This does not apply to a run with unlimited imports."));
}

/// A ruleset whose year has 300 days has as many between two harvests.
#[test]
fn a_harvest_lasts_as_long_as_the_year() {
    let mut ruleset = limited();
    change(&mut ruleset.mechanisms.time.calendar, |calendar| {
        calendar["year"] = json!({"kind": "declared", "months": [{"id": "only", "days": 300}],
            "first_year": 1, "first_day": {"reckoning": "modern", "year": 1, "month": 1, "day": 1}});
    });
    // 54,108 rations from the land and 36,429 from the markets.
    let found = town(400, 120).found(&ruleset);
    assert_eq!(number(&found[0], "rations_grown"), 181);
    assert_eq!(number(&found[0], "rations_outside"), 122);
    // 252 dwellings need 302.4 rations.
    assert_eq!(town(252, 120).code(&ruleset), None);
    assert_eq!(town(252, 120).code(&limited()), Some(FOOD_SHORT_OF_LAND));
}

#[test]
fn a_part_of_a_house_is_one_persons() {
    let ruleset = limited();
    let of = |dwellings, share| Town {
        share,
        ..town(dwellings, 120)
    };
    assert_eq!(of(300, "house").code(&ruleset), Some(FOOD_SHORT_OF_LAND));
    for share in ["floor", "room", "bed", "unheard-of"] {
        assert_eq!(of(300, share).code(&ruleset), None, "{share}");
        let found = of(400, share).found(&ruleset);
        assert_eq!(summary(&found), [(FOOD_SHORT_OF_LAND, vec![])]);
        assert_eq!(number(&found[0], "rations_dwellings"), 320, "{share}");
    }
}

#[test]
fn a_house_has_no_more_people_than_it_holds() {
    let mut ruleset = limited();
    let mut hold = |floor: u32| {
        change(&mut ruleset.mechanisms.society.dwelling_shares, |shares| {
            named(shares, "house")["floor_per_person"] = json!(floor);
        });
        ruleset.clone()
    };
    let need = |town: &Town, ruleset: &Ruleset| {
        let found = town.found(ruleset);
        number(&found[0], "rations_dwellings")
    };
    // In 20 m², a household of three needs 1.2 rations, one of two needs 1, and one person 0.8.
    let mut town = town(400, 120);
    assert_eq!(need(&town, &hold(1)), 480);
    assert_eq!(need(&town, &hold(10)), 400);
    let alone = hold(20);
    assert_eq!(need(&town, &alone), 320);
    // Households of one that hold no dwelling take the place of those people, and of no others.
    town.households = (0..400)
        .map(|n| json!({"id": format!("widow-{n}"), "status": "canon", "class": "poor", "size": 1}))
        .collect();
    assert_eq!(need(&town, &alone), 320);
}

#[test]
fn a_grown_person_is_of_any_band_that_reaches_adulthood() {
    let need = |ruleset: &Ruleset| {
        let rooms = Town {
            share: "room",
            ..town(5000, 120)
        };
        number(&rooms.found(ruleset)[0], "rations_dwellings")
    };
    let mut ruleset = limited();
    assert_eq!(need(&ruleset), 4000);
    // Only the last band has no upper age, and the first takes in grown women. The second ends
    // at 14, when men and women start to do the whole of an adult's work.
    change(&mut ruleset.mechanisms.society.scale, |scale| {
        *scale = json!([
            {"age": {"below": 14}, "share": 100},
            {"sex": "female", "age": {"below": 60}, "share": 700},
            {"sex": "male", "age": {"below": 60}, "share": 1000},
            {"share": 900},
        ]);
    });
    assert_eq!(need(&ruleset), 3500);
    // Without the labour groups the ruleset does not say who is grown.
    change(&mut ruleset.mechanisms.work.labour_groups, |groups| {
        *groups = json!([]);
    });
    assert_eq!(need(&ruleset), 500);
}

#[test]
fn a_city_whose_gateways_are_too_narrow_is_reported() {
    let ruleset = narrow_gateways();
    // 1191 dwellings need 1429.2 rations.
    assert_eq!(town(1191, 100_000).code(&ruleset), None);
    let found = town(1500, 100_000).found(&ruleset);
    assert_eq!(
        summary(&found),
        [(FOOD_SHORT_OF_GATEWAYS, vec!["gateway-0"])]
    );
    assert_eq!(number(&found[0], "rations_needed"), 1800);
    assert_eq!(number(&found[0], "rations_gateways"), 1429);

    // A second gateway admits the city, and so does a kind of gateway without limit.
    let mut wider = town(1500, 100_000);
    wider.gateways = vec!["river-port", "river-port"];
    assert_eq!(wider.code(&ruleset), None);
    wider.gateways = vec!["river-port", "road-gate"];
    assert_eq!(wider.code(&ruleset), None);
}

#[test]
fn ground_in_the_city_that_is_not_built_on_grows_food() {
    // A block of 250 m by 400 m is 10 ha. All of it in wheat every year yields 945 kg a hectare:
    // 9450 kg, or 36.99 rations a day.
    let with_field = |dwellings, hectares| Town {
        field: 250,
        ..town(dwellings, hectares)
    };
    // The land and the markets give 249 rations, and 239 dwellings need 286.8.
    let ruleset = limited();
    assert_eq!(town(239, 120).code(&ruleset), Some(FOOD_SHORT_OF_LAND));
    assert_eq!(with_field(239, 120).code(&ruleset), None);
    let found = with_field(240, 120).found(&ruleset);
    assert_eq!(summary(&found), [(FOOD_SHORT_OF_LAND, vec![])]);
    assert_eq!(number(&found[0], "rations_plane"), 37);
    assert!(found[0].message.contains("blocks can grow 37"));

    // The gateways pass 1429, and 1222 dwellings need 1466.4.
    let ruleset = narrow_gateways();
    assert_eq!(
        town(1222, 100_000).code(&ruleset),
        Some(FOOD_SHORT_OF_GATEWAYS)
    );
    assert_eq!(with_field(1222, 100_000).code(&ruleset), None);
    assert_eq!(
        with_field(1223, 100_000).code(&ruleset),
        Some(FOOD_SHORT_OF_GATEWAYS)
    );

    // The causeway carries 1429 and the markets sell 100. 1305 dwellings need 1566.
    let ruleset = narrow();
    let mut town = with_field(1305, 100_000);
    town.legs[0]["works"] = json!(["causeway"]);
    assert_eq!(town.code(&ruleset), None);
    town.field = 0;
    assert_eq!(town.code(&ruleset), Some(FOOD_SHORT_OF_CARRIAGE));
}

#[test]
fn ground_under_buildings_grows_nothing() {
    let structure = |n: u32, kind: &str, height: u32| {
        json!({"id": format!("building-{n}"), "status": "canon", "parcel": "plot", "kind": kind,
            "height": height, "footprint": field(125)})
    };
    let plane = |structures: Vec<Value>| {
        let town = Town {
            field: 250,
            structures,
            ..town(5000, 120)
        };
        number(&town.found(&limited())[0], "rations_plane")
    };
    assert_eq!(plane(vec![]), 37);
    // A building on half of the field leaves 18.5 rations, and a second on the same ground as
    // many.
    assert_eq!(plane(vec![structure(1, "house", 60)]), 19);
    let twice = vec![structure(1, "house", 60), structure(2, "shed", 30)];
    assert_eq!(plane(twice), 19);
    // Open ground is not built on.
    assert_eq!(plane(vec![structure(1, "market-place", 0)]), 37);
    assert_eq!(plane(vec![structure(1, "house", 0)]), 37);

    // The ground of a block whose ring crosses itself cannot be measured.
    let town = Town {
        field: 250,
        ..town(5000, 120)
    };
    let mut layers = town.layers();
    edit(
        &mut layers.physical.cadastre.city_blocks,
        "field",
        |_, row| row.ring.swap(0, 1),
    );
    let validation = Validation::with_checks(&layers, Some(&limited()), CHECKS);
    assert_eq!(validation.findings(), Vec::new());
}

#[test]
fn works_add_to_what_the_gateways_pass() {
    let mut ruleset = narrow_gateways();
    change(&mut ruleset.mechanisms.settlements.works, |works| {
        named(works, "causeway")["effects"] = json!([{"kind": "gateway", "tonnes": 1}]);
    });
    let mut town = town(1500, 100_000);
    assert_eq!(town.code(&ruleset), Some(FOOD_SHORT_OF_GATEWAYS));
    town.legs[0]["works"] = json!(["causeway"]);
    assert_eq!(town.code(&ruleset), None);
}

#[test]
fn a_city_whose_routes_carry_too_little_is_reported() {
    let ruleset = narrow();
    let over_causeway = |dwellings| {
        let mut town = town(dwellings, 100_000);
        town.legs[0]["works"] = json!(["causeway"]);
        town
    };
    // The causeway carries 1429 rations and the markets sell 100. 1274 dwellings need 1528.8.
    assert_eq!(over_causeway(1274).code(&ruleset), None);
    assert_eq!(
        over_causeway(1275).code(&ruleset),
        Some(FOOD_SHORT_OF_CARRIAGE)
    );
    let found = over_causeway(2000).found(&ruleset);
    assert_eq!(summary(&found), [(FOOD_SHORT_OF_CARRIAGE, vec!["vale"])]);
    assert_eq!(number(&found[0], "rations_carried"), 1429);
    assert!(found[0].message.contains("rural unit `vale`"));
    // Without the causeway nothing limits the leg.
    assert_eq!(town(2000, 100_000).code(&ruleset), None);
}

/// An institutional household, `inmates`.
fn inmates(kind: &str, size: u32) -> Value {
    json!({"id": "inmates", "status": "canon", "kind": kind, "size": size})
}

#[test]
fn members_of_an_institution_with_rations_are_fed() {
    // A place in the hospital gets 500 g of rye, of which a ration is 735 g. 1000 places take 680
    // rations, and their holders fill the 140 dwellings.
    let ruleset = limited();
    let mut town = town(140, 120);
    assert_eq!(town.code(&ruleset), None);
    town.households = vec![inmates("hotel-dieu", 1000)];
    let found = town.found(&ruleset);
    assert_eq!(summary(&found), [(FOOD_SHORT_OF_LAND, vec![])]);
    assert_eq!(number(&found[0], "rations_institutions"), 680);
    assert_eq!(number(&found[0], "rations_dwellings"), 0);
    assert_eq!(number(&found[0], "rations_needed"), 680);

    // The hospital of an actor seated outside is fed from there.
    town.households[0]["keeper"] = json!("bishop");
    let mut bishop = json!({"id": "bishop", "status": "canon", "kind": "church"});
    town.others = vec![("actors", bishop.clone())];
    let ruleset = paid_in_money();
    assert_eq!(town.code(&ruleset), Some(FOOD_SHORT_OF_LAND));
    bishop["outside"] = json!(true);
    town.others = vec![("actors", bishop)];
    assert_eq!(town.code(&ruleset), None);
}

#[test]
fn members_of_an_institution_may_be_who_lives_in_the_dwellings() {
    // 130 beds are 104 rations and the markets sell 100. The hospital's 130 inmates take 88.4.
    let ruleset = limited();
    let mut beds = Town {
        share: "bed",
        ..town(130, 0)
    };
    assert_eq!(beds.code(&ruleset), Some(FOOD_SHORT_OF_LAND));
    beds.households = vec![inmates("hotel-dieu", 130)];
    assert_eq!(beds.code(&ruleset), None);

    // A garrison is here one year in two, a religious house gives no rations, and what a kind the
    // ruleset does not declare gives is not known. A chapter's members eat at home, where they
    // are counted already.
    let mut town = town(300, 120);
    assert_eq!(town.code(&ruleset), Some(FOOD_SHORT_OF_LAND));
    for kind in ["garrison", "religious-house", "unheard-of"] {
        town.households = vec![inmates(kind, 100_000)];
        assert_eq!(town.code(&ruleset), None, "{kind}");
    }
    town.households = vec![inmates("chapter", 100_000)];
    assert_eq!(town.code(&ruleset), Some(FOOD_SHORT_OF_LAND));
    // One whose size is not given may have any number.
    town.households = vec![json!({"id": "inmates", "status": "canon", "kind": "hotel-dieu"})];
    assert_eq!(town.code(&ruleset), None);
}

#[test]
fn an_authored_household_is_counted_once_and_at_its_size() {
    let ruleset = limited();
    let mut town = town(400, 120);
    let held = |object: &str, on: &str, by: Value| {
        let mut holding = json!({"id": format!("{on}-holding"), "status": "canon",
            "tenure": "burgage"});
        holding[object] = json!(on);
        let (field, value) = by.as_object().unwrap().iter().next().unwrap();
        holding[field] = value.clone();
        ("holdings", holding)
    };
    let manor = json!({"id": "manor", "status": "canon", "kind": "lordship"});
    // The lord's household holds the plot with all of the dwellings.
    town.households = vec![json!({"id": "lord", "status": "canon", "class": "great"})];
    assert_eq!(town.code(&ruleset), Some(FOOD_SHORT_OF_LAND));
    town.others = vec![held("parcel", "plot", json!({"holder": "lord"}))];
    assert_eq!(town.code(&ruleset), None);
    // So it does where they are its lordship's, unless they are let.
    let of_manor = |household: &mut Value| household["family_of"] = json!("manor");
    town.others = vec![
        ("actors", manor),
        held("parcel", "plot", json!({"holder": "manor"})),
    ];
    assert_eq!(town.code(&ruleset), Some(FOOD_SHORT_OF_LAND));
    of_manor(&mut town.households[0]);
    assert_eq!(town.code(&ruleset), None);
    let mut lease = held("parcel", "plot", json!({"owner_kind": "private-landlord"}));
    lease.1["id"] = json!("lease");
    lease.1["held_of"] = json!("plot-holding");
    town.others.push(lease);
    assert_eq!(town.code(&ruleset), Some(FOOD_SHORT_OF_LAND));
    // The holding of a dwelling comes before that of its plot: 200 are the lord's own.
    let own = |n| {
        held(
            "dwelling",
            &format!("home-{n:05}"),
            json!({"holder": "lord"}),
        )
    };
    town.others.extend((0..200).map(own));
    assert_eq!(town.code(&ruleset), None);

    // 240 households need 288 rations, and 192 if each is a widow.
    let mut widows = self::town(240, 120);
    assert_eq!(widows.code(&ruleset), Some(FOOD_SHORT_OF_LAND));
    let household = |size: u32| {
        (0..240)
            .map(|n| {
                json!({"id": format!("widow-{n}"), "status": "canon", "class": "poor",
                    "size": size})
            })
            .collect()
    };
    widows.households = household(1);
    assert_eq!(widows.code(&ruleset), None);
    widows.households = household(9);
    assert_eq!(number(&widows.found(&ruleset)[0], "rations_needed"), 288);
}

#[test]
fn a_region_that_is_not_drawn_is_not_measured() {
    let ruleset = narrow_gateways();
    let mut short = town(5000, 1);
    assert!(short.code(&ruleset).is_some());
    short.gateways.clear();
    assert_eq!(short.code(&ruleset), None);
    let mut short = town(5000, 1);
    short.units.clear();
    assert_eq!(short.code(&ruleset), None);
    // A unit that gives no land, or land the ruleset does not know, may grow anything, but the
    // gateways still limit what comes of it.
    for land in [json!([]), json!([{"kind": "moor", "area": 1}])] {
        let mut unknown = town(5000, 1);
        unknown.units[0]["land"] = land;
        assert_eq!(unknown.code(&limited()), None);
        assert_eq!(unknown.code(&ruleset), Some(FOOD_SHORT_OF_GATEWAYS));
    }
    let nobody = town(0, 1);
    assert_eq!(nobody.code(&ruleset), None);
    assert!(!Validation::with_checks(&nobody.layers(), None, CHECKS).reads_ruleset());
}

#[test]
fn a_ruleset_that_sets_no_limit_gives_no_finding() {
    let short = town(5000, 1);
    assert_eq!(short.code(&limited()), Some(FOOD_SHORT_OF_LAND));
    let unlimited: &[fn(&mut Ruleset)] = &[
        // An outside market sells wheat without limit.
        |ruleset| {
            change(&mut ruleset.mechanisms.markets.outside_markets, |markets| {
                let sells = &mut named(markets, "rouen")["goods"][0]["sells"];
                sells.as_object_mut().unwrap().remove("quantity");
            });
        },
        // No outside market is declared yet.
        |ruleset| {
            change(&mut ruleset.mechanisms.markets.outside_markets, |markets| {
                *markets = json!([]);
            });
        },
        // The outside world sends grain.
        |ruleset| {
            change(&mut ruleset.mechanisms.levies.remittances, |remittances| {
                named(remittances, "exchequer-transfer")["terms"]["denomination"] =
                    json!({"kind": "good", "good": "wheat"});
            });
        },
        // An actor, who may be seated outside, sends grain, or money that may be paid in it.
        |ruleset| {
            change(&mut ruleset.mechanisms.levies.remittances, |remittances| {
                named(remittances, "fee-farm")["terms"]["denomination"] =
                    json!({"kind": "good", "good": "wheat"});
            });
        },
        |ruleset| {
            change(&mut ruleset.mechanisms.levies.remittances, |remittances| {
                named(remittances, "fee-farm")["terms"]["settlement"] = json!({
                    "media": [{"denomination": {"kind": "good", "good": "rye"}}],
                    "chosen_by": "payer"});
            });
        },
        // Grain is smuggled past a monopoly of it.
        |ruleset| {
            change(&mut ruleset.mechanisms.levies.monopolies, |monopolies| {
                named(monopolies, "plough-forge")["good"] = json!("wheat");
            });
        },
        // Soldiers and their lord bring it home.
        |ruleset| {
            ruleset.mechanisms.settlements.campaigns =
                fixture_ruleset().mechanisms.settlements.campaigns;
        },
        |ruleset| {
            change(&mut ruleset.mechanisms.settlements.campaigns, |campaigns| {
                named(campaigns, "siege")["returns"]["actor_plunder"] =
                    json!([{"kind": "good", "good": "rye", "quantity": 1}]);
            });
        },
        // A toll takes a share of the grain that goes by.
        |ruleset| {
            change(&mut ruleset.mechanisms.levies.levies, |levies| {
                named(levies, "customs")["base"]["rate"]["kind"] = json!("share");
            });
        },
        // An actor's grain comes in at a gateway.
        |ruleset| {
            change(&mut ruleset.mechanisms.markets.consignments, |orders| {
                named(orders, "tithe-barn")["origin"] =
                    json!({"kind": "gateway", "gateway_kind": "river-port"});
            });
        },
        // Money is grain.
        |ruleset| {
            change(&mut ruleset.mechanisms.money.money_good, |money| {
                money["good"] = json!("wheat");
            });
        },
        // Nobody may eat bread on some day.
        |ruleset| {
            change(&mut ruleset.mechanisms.goods.needs, |needs| {
                for member in named(needs, "bread-grain")["members"]
                    .as_array_mut()
                    .unwrap()
                {
                    member["forbidden"] = json!([{"mark": "ash-wednesday"}]);
                }
            });
        },
        // Flour makes more flour than it takes.
        |ruleset| {
            change(&mut ruleset.mechanisms.production.recipes, |recipes| {
                named(recipes, "bake-wheat-bread")["outputs"] = json!([
                    {"good": "wheat-flour", "quantity": 1000},
                    {"good": "wheat", "quantity": 1},
                ]);
            });
        },
        // The staple can be gathered.
        |ruleset| {
            change(&mut ruleset.mechanisms.production.recipes, |recipes| {
                named(recipes, "herring-fishery")["outputs"][0]["good"] = json!("rye");
            });
        },
        // A class has no need on its ladder.
        |ruleset| {
            change(&mut ruleset.mechanisms.society.classes, |classes| {
                named(classes, "poor")["ladder"]["rungs"]
                    .as_array_mut()
                    .unwrap()
                    .retain(|rung| rung["want"]["kind"] != "need");
            });
        },
    ];
    for (n, change) in unlimited.iter().enumerate() {
        let mut ruleset = limited();
        change(&mut ruleset);
        assert_eq!(short.code(&ruleset), None, "change {n}");
    }
}

#[test]
fn an_actor_seated_outside_may_feed_the_city() {
    let mut town = town(5000, 1);
    town.others = vec![(
        "establishments",
        json!({"id": "works", "status": "canon", "kind": "market", "parcel": "plot",
            "tenure": "burgage", "owner_kind": "private-landlord"}),
    )];
    let mut inside = paid_in_money();
    let mut seat = |kind: &str, outside: bool, ruleset: &Ruleset| {
        town.others.truncate(1);
        town.others.push((
            "actors",
            json!({"id": "giver", "status": "canon", "kind": kind, "outside": outside}),
        ));
        town.code(ruleset)
    };
    // A commune gives a dole of wheat at a market, and an abbey lends seed.
    for kind in ["commune", "abbey"] {
        assert_eq!(seat(kind, false, &inside), Some(FOOD_SHORT_OF_LAND));
        assert_eq!(seat(kind, true, &inside), None, "{kind}");
    }
    // A crown takes wheat, but gives none until it sells what it took or pays in it.
    assert_eq!(seat("crown", true, &inside), Some(FOOD_SHORT_OF_LAND));
    assert_eq!(seat("crown", true, &limited()), None);
    change(&mut inside.mechanisms.levies.compulsions, |compulsions| {
        named(compulsions, "purveyance")["direction"] = json!("sale");
    });
    assert_eq!(seat("crown", false, &inside), Some(FOOD_SHORT_OF_LAND));
    assert_eq!(seat("crown", true, &inside), None);

    // With no market there is nowhere to give the dole.
    let inside = paid_in_money();
    assert_eq!(seat("commune", true, &inside), None);
    town.others.remove(0);
    assert_eq!(town.code(&inside), Some(FOOD_SHORT_OF_LAND));
}

#[test]
fn holders_who_may_move_or_convert_land_use_the_best_of_it() {
    // All of 120 ha in wheat yields 945 kg a hectare: 443.8 rations a day.
    let grown = |ruleset: &Ruleset, town: &Town| {
        let found = town.found(ruleset);
        assert_eq!(summary(&found), [(FOOD_SHORT_OF_LAND, vec![])]);
        number(&found[0], "rations_grown")
    };
    let mut ruleset = limited();
    let mut town = town(5000, 120);
    assert_eq!(grown(&ruleset, &town), 149);
    change(&mut ruleset.mechanisms.production.land_use, |land_use| {
        land_use["plan"] = json!({"kind": "responsive", "share": 100});
    });
    assert_eq!(grown(&ruleset, &town), 444);

    town.units[0]["land"][0]["kind"] = json!("pasture");
    let mut ruleset = limited();
    assert_eq!(grown(&ruleset, &town), 0);
    change(&mut ruleset.mechanisms.production.land_use, |land_use| {
        land_use["conversions"] = json!([
            {"id": "break", "from": "vineyard", "to": "arable"},
            {"id": "plant", "from": "pasture", "to": "vineyard"},
        ]);
    });
    assert_eq!(grown(&ruleset, &town), 149);

    // Pasture that a dyke keeps from going back to arable grows what arable does.
    let mut ruleset = limited();
    change(&mut ruleset.mechanisms.production.land_use, |land_use| {
        named(&mut land_use["kinds"], "pasture")["depends_on"] =
            json!({"kind": "work", "work_kind": "dyke", "reverts_to": "arable"});
    });
    assert_eq!(grown(&ruleset, &town), 149);

    // A second crop of wheat on half of the wheat's course adds half as much again: 222.4
    // rations.
    let mut ruleset = limited();
    change(&mut ruleset.mechanisms.production.land_use, |land_use| {
        named(&mut land_use["kinds"], "arable")["courses"][0]["second_crop"] =
            json!({"crop": "wheat", "share": 500});
    });
    town.units[0]["land"][0]["kind"] = json!("arable");
    assert_eq!(grown(&ruleset, &town), 223);
}

#[test]
fn absurd_figures_are_measured_without_overflow() {
    let mut town = town(500, 0);
    town.units[0]["households"] = json!(u32::MAX);
    town.units[0]["land"] = json!([{"kind": "arable", "area": u64::MAX}]);
    town.households = vec![inmates("hotel-dieu", u32::MAX)];
    let mut ruleset = limited();
    // The land grows enough for all of them, and the port cannot pass it.
    assert_eq!(town.code(&ruleset), Some(FOOD_SHORT_OF_GATEWAYS));
    change(&mut ruleset.mechanisms.production.crops, |crops| {
        named(crops, "wheat")["outputs"][0]["quantity"] = json!(i64::MAX);
    });
    town.gateways = vec!["road-gate"];
    assert_eq!(town.code(&ruleset), None);
}

/// The fixture ruleset with a need of 16 litres of water a day on every ladder, and houses that
/// give `litres` a day.
fn with_water(litres: u32) -> Ruleset {
    let mut ruleset = fixture_ruleset();
    change(&mut ruleset.mechanisms.goods.needs, |needs| {
        needs.as_array_mut().unwrap().push(json!({"id": "water",
            "members": [{"good": "well-water", "quantity": 1000}]}));
    });
    change(&mut ruleset.mechanisms.society.classes, |classes| {
        for class in classes.as_array_mut().unwrap() {
            let grades = class
                .get("grades")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            let ladders = (0..grades)
                .map(|n| format!("/grades/{n}/ladder/rungs"))
                .chain(["/ladder/rungs".to_owned()]);
            for ladder in ladders {
                if let Some(rungs) = class.pointer_mut(&ladder) {
                    rungs.as_array_mut().unwrap().push(json!({"id": "water",
                        "want": {"kind": "need", "need": "water", "quantity": 16_000}}));
                }
            }
        }
    });
    if litres > 0 {
        change(&mut ruleset.mechanisms.settlements.works, |works| {
            named(works, "house")["form"]["flows"] =
                json!([{"good": "well-water", "capacity": litres * 1000}]);
        });
    }
    ruleset
}

#[test]
fn a_city_without_water_is_reported() {
    // Ten households of 1.2 rations need 192 litres a day.
    let mut town = town(10, 120);
    town.well = false;
    assert_eq!(town.code(&with_water(192)), None);
    let found = town.found(&with_water(170));
    assert_eq!(summary(&found), [(WATER_SHORT, vec![])]);
    assert_eq!(number(&found[0], "rations_needed"), 12);
    // 170 litres are 10.6 rations.
    assert_eq!(number(&found[0], "rations_provided"), 11);
    assert_eq!(number(&found[0], "ration"), 16_000);
    assert_eq!(town.code(&with_water(0)), Some(WATER_SHORT));

    // The document gives a well no capacity, so one is enough for any number.
    town.well = true;
    town.dwellings = 100;
    assert_eq!(town.code(&with_water(0)), None);

    // Water raised at an establishment, once the town has one or a building that can hold one, or
    // drawn at home, may be enough.
    town.well = false;
    let raised = |venue: Value| {
        let mut ruleset = with_water(0);
        change(&mut ruleset.mechanisms.production.recipes, |recipes| {
            let recipe = named(recipes, "forge-plough");
            recipe["venue"] = venue;
            recipe["outputs"][0]["good"] = json!("well-water");
        });
        ruleset
    };
    let at = |kind: &str| raised(json!({"kind": "establishment", "establishment_kind": kind}));
    assert_eq!(town.code(&at("smithy")), None);
    assert_eq!(town.code(&raised(json!({"kind": "household"}))), None);
    assert_eq!(town.code(&at("bathhouse")), Some(WATER_SHORT));
    town.others = vec![(
        "establishments",
        json!({"id": "works", "status": "canon", "kind": "bathhouse", "parcel": "plot",
            "tenure": "burgage", "owner_kind": "private-landlord"}),
    )];
    assert_eq!(town.code(&at("bathhouse")), None);
    town.others.clear();

    // Neither a town with no dwellings, a ruleset with no need of water, nor one whose cisterns
    // hold rain is measured.
    town.well = false;
    assert_eq!(town.code(&fixture_ruleset()), None);
    let mut ruleset = with_water(0);
    change(&mut ruleset.mechanisms.goods.goods, |goods| {
        named(goods, "well-water")["flow"]["cistern"] = json!(true);
    });
    assert_eq!(town.code(&ruleset), None);
    let mut ruleset = with_water(0);
    ruleset.mechanisms.settlements.water = None;
    assert_eq!(town.code(&ruleset), None);
    town.dwellings = 0;
    assert_eq!(town.code(&with_water(0)), None);
}

#[test]
fn a_staple_is_traced_from_the_harvest_to_the_table() {
    // By the French ruleset a grown man needs 720 thousandths of a unit of bread grain a day,
    // a unit being 1105 g of bread: 795.6 g. A kilogram of wheat makes 850 g of flour, and that
    // 1105 g of bread, so a ration is 720 g of wheat, in the sheaf or threshed.
    let ruleset = historical("high-medieval-france");
    let worths = worth::of_staple(&ruleset).unwrap();
    for good in ["wheat", "wheat-sheaves", "rye"] {
        let grams = RATION / worths[&id(good)];
        assert!((719..=720).contains(&grams), "{good}: {grams}");
    }
    assert!(!worths.contains_key(&id("firewood")));

    // By the Roman one a smallholder needs 650 g of wheat.
    let ruleset = historical("imperial-rome");
    let worths = worth::of_staple(&ruleset).unwrap();
    let grams = RATION / worths[&id("wheat-sheaves")];
    assert!((649..=650).contains(&grams), "{grams}");
}

#[test]
fn towns_are_measured_by_the_historical_rulesets() {
    // A hectare of rich wheat land yields 1400.4 kg less 200 of seed, on 334 thousandths of it:
    // 400.9 kg, or 1.525 rations a day. 500 ha give 763. The Paris basin sells 480 t of wheat and
    // rye a year, 1827 rations a day. A household of at least 4 persons needs 1.85.
    let ruleset = historical("high-medieval-france");
    let french = |dwellings| {
        let mut town = town(dwellings, 500);
        town.share = "whole";
        town.units[0]["land"][0]["kind"] = json!("wheat-arable");
        town.gateways = vec!["road-gate"];
        town
    };
    // 1400 households need 2590 rations.
    assert_eq!(french(1400).code(&ruleset), None);
    assert_eq!(french(1401).code(&ruleset), Some(FOOD_SHORT_OF_LAND));
    let found = french(1500).found(&ruleset);
    assert_eq!(summary(&found), [(FOOD_SHORT_OF_LAND, vec![])]);
    assert_eq!(number(&found[0], "rations_needed"), 2775);
    assert_eq!(number(&found[0], "rations_grown"), 763);
    assert_eq!(number(&found[0], "rations_outside"), 1827);

    // Rome's outside markets sell without limit.
    let ruleset = historical("imperial-rome");
    let mut roman = french(5000);
    assert_eq!(roman.code(&ruleset), None);
    roman.well = false;
    assert_eq!(roman.code(&ruleset), Some(WATER_SHORT));

    // A road gate still limits them: it passes 20 tonnes a day, or 39,448 rations as flour, of
    // which 507 g make the bread of one. Each slave gets a kilogram of bread, 1.3 rations.
    let mut roman = french(1);
    let mut slaves = |size| {
        roman.households = vec![inmates("public-slaves", size)];
        roman.code(&ruleset)
    };
    assert_eq!(slaves(25_000), None);
    assert_eq!(slaves(50_000), Some(FOOD_SHORT_OF_GATEWAYS));
    // The emperor, seated outside, gives grain only where there is an office to give it at.
    roman.others = vec![(
        "actors",
        json!({"id": "emperor", "status": "canon", "kind": "emperor", "outside": true}),
    )];
    assert_eq!(roman.code(&ruleset), Some(FOOD_SHORT_OF_GATEWAYS));
    roman.others.push((
        "establishments",
        json!({"id": "office", "status": "canon", "kind": "grain-office", "parcel": "plot",
            "tenure": "burgage", "owner_kind": "private-landlord"}),
    ));
    assert_eq!(roman.code(&ruleset), None);
}

#[test]
fn the_fixture_city_balances() {
    let found =
        |ruleset| Validation::with_checks(&fixture_city(), Some(&ruleset), CHECKS).findings();
    assert_eq!(found(fixture_ruleset()), Vec::new());
    assert_eq!(found(limited()), Vec::new());
}

#[test]
fn incremental_validation_matches_a_full_validation_after_edits_that_change_balance() {
    let ruleset = with_water(0);
    let mut narrow = narrow();
    narrow.mechanisms.goods = ruleset.mechanisms.goods.clone();
    narrow.mechanisms.society = ruleset.mechanisms.society.clone();
    let ruleset = narrow;
    let mut start = town(1000, 100_000);
    start.households = vec![inmates("hotel-dieu", 1)];
    let mut layers = start.layers();
    let mut validation = Validation::with_checks(&layers, Some(&ruleset), CHECKS);
    assert!(validation.findings().is_empty());
    let mut sequence = Sequence(7);
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..200 {
        let mut pick =
            |values: &[u64]| values[usize::try_from(sequence.below(values.len() as u64)).unwrap()];
        let changed = match pick(&[0, 1, 2, 3, 4]) {
            0 => {
                let hectares = pick(&[100, 1000, 100_000]);
                edit(&mut layers.region.rural_units, "vale", |_, row| {
                    row.land[0].area = hectares * 10_000;
                });
                "vale"
            }
            1 => {
                let works = if pick(&[0, 1]) == 0 {
                    vec![]
                } else {
                    vec![id("causeway")]
                };
                edit(&mut layers.region.route_legs, "track", |_, row| {
                    row.works = works;
                });
                "track"
            }
            2 => {
                let kind = ["river-port", "road-gate"][usize::try_from(pick(&[0, 1])).unwrap()];
                edit(&mut layers.region.gateways, "gateway-0", |_, row| {
                    row.kind = id(kind);
                });
                "gateway-0"
            }
            3 => {
                let size = u32::try_from(pick(&[1, 3000, 500_000])).unwrap();
                edit(&mut layers.actors.households, "inmates", |_, row| {
                    row.size = Some(size);
                });
                "inmates"
            }
            _ => {
                // The well is drawn once, and removed for good.
                if pick(&[0, 1, 2, 3, 4, 5, 6, 7]) > 0 || layers.physical.water.is_empty() {
                    continue;
                }
                layers.physical.water.remove_id("well").unwrap();
                "well"
            }
        };
        let change = Change::features([id(changed)]);
        revalidate_with(&mut validation, &layers, Some(&ruleset), &change);
        seen.extend(validation.findings().iter().map(|finding| finding.code));
    }
    assert_eq!(
        Vec::from_iter(seen),
        [
            FOOD_SHORT_OF_CARRIAGE,
            FOOD_SHORT_OF_GATEWAYS,
            FOOD_SHORT_OF_LAND,
            WATER_SHORT
        ]
    );
}
