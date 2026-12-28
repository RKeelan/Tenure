//! The ruleset of a synthetic city: 100 goods in chains from the field or the outside world to the
//! household, the trades that make them, and six classes that buy them.
//!
//! Prices follow from the recipes, so that no chain is worked at a loss, and the classes' shares of
//! the households follow from the homes they live in, so that a run can fill the city.

use serde_json::{Value, json};
use tenure_core::random::{Purpose, Seed, Stream, text_key};
use tenure_core::ruleset::goods::MAX_GOODS;

use super::Files;

/// The kind of settlement that a synthetic city is, which a run of one is to name.
pub const SETTLEMENT_KIND: &str = "city";

/// The draws of a ruleset's yields and prices.
const RULESET: Purpose = Purpose(1000);

/// The trades, each worked in a kind of workshop of its own.
pub(super) const TRADES: usize = 20;
/// The goods each trade makes, each from the ones before it.
const STAGES: usize = 4;
/// The crops of the arable land, which are the staples.
const STAPLES: usize = 4;
/// The crops, those of the gardens included.
const CROPS: usize = 11;
/// The goods that only the outside world sells.
const IMPORTS: usize = 8;
/// The goods that trades start from: the crops, and then the imports.
const MATERIALS: usize = CROPS + IMPORTS;
// Water is the other good.
const _: () = assert!(1 + MATERIALS + TRADES * STAGES == MAX_GOODS);

/// The needs beyond food, water and a home. Each is met by any of [`CHOICES`] goods, and together
/// they take the last two goods of every trade.
const COMFORTS: usize = 10;
const CHOICES: usize = 4;

/// The money a man earns in a day, in the base unit.
const DAY_WAGE: u64 = 240;
/// The minutes of a day's work.
const DAY: u32 = 480;

/// A building type.
pub(super) struct BuildingType {
    pub(super) id: &'static str,
    /// The least and the most storeys.
    pub(super) storeys: (u32, u32),
    /// The days a labourer takes to build one.
    days: u32,
}

pub(super) const BUILDING_TYPES: [BuildingType; 4] = [
    BuildingType {
        id: "great-house",
        storeys: (3, 4),
        days: 1500,
    },
    BuildingType {
        id: "town-house",
        storeys: (2, 4),
        days: 800,
    },
    BuildingType {
        id: "row-house",
        storeys: (2, 3),
        days: 400,
    },
    BuildingType {
        id: "cottage",
        storeys: (1, 2),
        days: 200,
    },
];

/// The homes of the city: a building type, a class that lives in it, and the share of all the
/// households that are of that class in that type, in thousandths. The shares come to 1000.
pub(super) const HOMES: [(&str, &str, u32); 7] = [
    ("great-house", "notable", 20),
    ("town-house", "merchant", 80),
    ("row-house", "craftsman", 300),
    ("row-house", "journeyman", 200),
    ("row-house", "labourer", 100),
    ("cottage", "labourer", 150),
    ("cottage", "poor", 150),
];

/// The classes from the highest, each with the number of [`COMFORTS`] it buys.
const CLASSES: [(&str, usize); 6] = [
    ("notable", 10),
    ("merchant", 9),
    ("craftsman", 6),
    ("journeyman", 4),
    ("labourer", 3),
    ("poor", 1),
];

/// The share of a building that a household lives in, and the share that nobody seeks.
pub(super) const HOUSE: &str = "house";
pub(super) const LOFT: &str = "loft";

/// The files of the ruleset for `seed`. The same seed always gives the same bytes.
#[must_use]
pub fn ruleset(seed: Seed) -> Files {
    let numbers = Numbers::draw(seed);
    let sections = [
        (
            "ruleset",
            json!({"format": 1, "name": "Synthetic city", "tileset": "synthetic"}),
        ),
        ("time", time()),
        (
            "money",
            json!({"money_of_account": {"base_unit": "penny", "accounts_in": "penny"}}),
        ),
        ("goods", goods()),
        ("production", production(&numbers)),
        ("markets", markets(&numbers)),
        ("society", society()),
        ("work", work()),
        (
            "actors",
            json!({"actors": [{"id": "crown"}, {"id": "city-council"}, {"id": "lord"}]}),
        ),
        ("holdings", holdings()),
        ("levies", json!({})),
        ("credit", json!({})),
        ("settlements", settlements()),
        ("population", population()),
        ("generation", generation()),
    ];
    sections
        .into_iter()
        .map(|(name, section)| (format!("{name}.json"), section.to_string().into_bytes()))
        .collect()
}

/// What the seed decides.
struct Numbers {
    /// The kilograms that a hectare of each crop yields.
    yields: [u64; CROPS],
    /// The price of a kilogram of each material.
    materials: [u64; MATERIALS],
}

impl Numbers {
    fn draw(seed: Seed) -> Self {
        // A number within a tenth of `middle`.
        let near = |what: String, middle: u64| {
            let mut stream = Stream::new(seed, text_key(&what), 0, RULESET);
            middle * (900 + stream.below(201)) / 1000
        };
        Self {
            yields: std::array::from_fn(|crop| near(format!("yield-{crop}"), 800)),
            materials: std::array::from_fn(|material| near(format!("price-{material}"), 40)),
        }
    }

    /// The prices of the goods that `trade` makes, for a kilogram or a piece: what a batch takes in
    /// goods and labour, and a tenth more.
    fn prices(&self, trade: usize) -> [u64; STAGES] {
        let price = |inputs: u64, made: u64| (inputs + DAY_WAGE) * 11 / (made * 10);
        let first = |trade: usize| price(5 * self.materials[material_of(trade)], 4);
        let second = price(4 * first(trade), 3);
        [
            first(trade),
            second,
            price(2 * second, 2),
            price(2 * second + first(next(trade)), 1),
        ]
    }
}

/// The trade whose first good goes into the last of `trade`'s.
fn next(trade: usize) -> usize {
    (trade + 1) % TRADES
}

fn crop(n: usize) -> String {
    format!("crop-{:02}", n + 1)
}

fn import(n: usize) -> String {
    format!("import-{:02}", n + 1)
}

/// The material that `trade` starts from. There is one fewer than there are trades, and the last
/// two trades share the last.
fn material_of(trade: usize) -> usize {
    trade.min(MATERIALS - 1)
}

fn material(n: usize) -> String {
    if n < CROPS {
        crop(n)
    } else {
        import(n - CROPS)
    }
}

/// The good that `trade` makes at `stage`, from 0. The first two are by weight and go into the
/// others, which are by the piece and are what households buy.
fn product(trade: usize, stage: usize) -> String {
    format!("ware-{:02}-{}", trade + 1, stage + 1)
}

pub(super) fn workshop(trade: usize) -> String {
    format!("workshop-{:02}", trade + 1)
}

fn occupation(trade: usize) -> String {
    format!("worker-{:02}", trade + 1)
}

fn comfort(n: usize) -> String {
    format!("comfort-{:02}", n + 1)
}

/// A list of `count` items, each made from its position.
fn list<T: Into<Value>>(count: usize, item: impl Fn(usize) -> T) -> Vec<Value> {
    (0..count).map(|n| item(n).into()).collect()
}

/// A day of the year.
fn date(month: u32, day: u32) -> Value {
    json!({"kind": "date", "month": month, "day": day})
}

fn time() -> Value {
    let season = |id: &str, from: Value, to: Value| json!({"id": id, "date": {"kind": "range", "from": from, "to": to}});
    json!({
        "calendar": {
            "year": {"kind": "modern"},
            "marks": [
                season("sowing", date(3, 1), date(4, 15)),
                season("harvest", date(8, 1), date(9, 15)),
            ],
        },
        "working_time": {"daylight": {"kind": "latitude"}},
    })
}

fn goods() -> Value {
    let by_weight = |id: String| json!({"id": id, "unit": "kilogram", "mass": 1000, "keeping": {"share": 100, "days": 365}});
    let by_piece = |id: String| json!({"id": id, "unit": {"count": "piece"}, "mass": 1000});
    let mut goods =
        vec![json!({"id": "water", "unit": "litre", "mass": 1000, "flow": {"carried": true}})];
    goods.extend(list(CROPS, |n| by_weight(crop(n))));
    goods.extend(list(IMPORTS, |n| by_weight(import(n))));
    for trade in 0..TRADES {
        for stage in 0..STAGES {
            let id = product(trade, stage);
            goods.push(if stage < 2 {
                by_weight(id)
            } else {
                by_piece(id)
            });
        }
    }

    let member = |good: String, quantity: u32| json!({"good": good, "quantity": quantity});
    // A kilogram of any staple, and ten litres of water.
    let mut needs = vec![
        json!({"id": "food", "members": list(STAPLES, |n| member(crop(n), 1000))}),
        json!({"id": "drink", "members": [member("water".to_owned(), 10_000)]}),
    ];
    for n in 0..COMFORTS {
        // Each need takes one good from each of four trades, five apart.
        let choice = |k: usize| member(product((n + 5 * k) % TRADES, 2 + n / 5), 1);
        needs.push(json!({"id": comfort(n), "members": list(CHOICES, choice)}));
    }
    json!({"goods": goods, "needs": needs})
}

fn production(numbers: &Numbers) -> Value {
    let recipes: Vec<Value> = (0..TRADES)
        .flat_map(|trade| (0..STAGES).map(move |stage| recipe(trade, stage)))
        .collect();
    let crops = list(CROPS, |n| {
        let staple = n < STAPLES;
        json!({
            "id": crop(n),
            "land_kind": if staple { "arable" } else { "garden" },
            "group": if staple { "staples" } else { "garden-crops" },
            "seed": {"good": crop(n), "quantity": 100_000},
            "outputs": [{"good": crop(n), "quantity": numbers.yields[n] * 1000}],
            "sowing": {"kind": "mark", "mark": "sowing"},
            "harvest": {"kind": "mark", "mark": "harvest"},
            "tasks": [
                {"id": "sow", "dates": {"kind": "mark", "mark": "sowing"}, "labour": [{"groups": ["man"], "minutes": 5 * DAY}]},
                {"id": "reap", "dates": {"kind": "mark", "mark": "harvest"}, "labour": [{"groups": ["man", "woman"], "minutes": 10 * DAY}]},
            ],
        })
    });
    // Every crop of a kind of land has an equal share of it, and the rest is fallow.
    let land = |id: &str, crops: std::ops::Range<usize>, share: usize| {
        let fallow = 1000 - share * crops.len();
        let mut courses: Vec<Value> = crops
            .map(|n| json!({"kind": "crop", "crop": crop(n), "share": share}))
            .collect();
        courses.push(json!({"kind": "fallow", "share": fallow}));
        json!({"id": id, "courses": courses, "rotate": true})
    };
    json!({
        "recipes": recipes,
        "crops": crops,
        "harvest_variation": {
            "regions": [{"id": "north"}, {"id": "south"}],
            "groups": [
                {"id": "staples", "variation": 200, "floor": 200},
                {"id": "garden-crops", "variation": 200, "floor": 200},
            ],
        },
        "land_use": {"kinds": [
            land("arable", 0..STAPLES, 200),
            land("garden", STAPLES..CROPS, 125),
        ]},
    })
}

/// What a worker of `trade` makes in a day at `stage`.
fn recipe(trade: usize, stage: usize) -> Value {
    let amount = |good: String, quantity: u32| json!({"good": good, "quantity": quantity});
    // By weight in grams, and by the piece in pieces.
    let (inputs, made) = match stage {
        0 => (vec![amount(material(material_of(trade)), 5000)], 4000),
        1 => (vec![amount(product(trade, 0), 4000)], 3000),
        2 => (vec![amount(product(trade, 1), 2000)], 2),
        _ => (
            vec![
                amount(product(trade, 1), 2000),
                amount(product(next(trade), 0), 1000),
            ],
            1,
        ),
    };
    let good = product(trade, stage);
    json!({
        "id": format!("make-{good}"),
        "venue": {"kind": "establishment", "establishment_kind": workshop(trade)},
        "inputs": inputs,
        "labour": [{"occupation": occupation(trade), "minutes": DAY}],
        "outputs": [amount(good, made)],
    })
}

fn markets(numbers: &Numbers) -> Value {
    let price = |good: String, price: u64| json!({"good": good, "reference": price});
    let mut groups = vec![
        json!({"id": "crops", "goods": list(CROPS, crop)}),
        json!({"id": "imports", "goods": list(IMPORTS, import)}),
    ];
    let mut prices = list(MATERIALS, |n| price(material(n), numbers.materials[n]));
    for stage in 0..STAGES {
        let wares = list(TRADES, |trade| product(trade, stage));
        groups.push(json!({"id": format!("wares-{}", stage + 1), "goods": wares}));
        prices.extend(list(TRADES, |trade| {
            price(product(trade, stage), numbers.prices(trade)[stage])
        }));
    }
    let offer = |price: u64| json!({"price": {"kind": "fixed", "price": price}});
    // A standing market, open every day, that sells every group.
    let sold: Vec<&Value> = groups.iter().map(|group| &group["id"]).collect();
    let forms = json!([{"id": "market", "places": ["market-place"], "groups": sold}]);
    let mut outside = list(
        IMPORTS,
        |n| json!({"good": import(n), "sells": offer(numbers.materials[CROPS + n])}),
    );
    outside.extend(list(
        TRADES,
        |trade| json!({"good": product(trade, 3), "buys": offer(numbers.prices(trade)[3])}),
    ));
    json!({
        "groups": groups,
        "forms": forms,
        "prices": prices,
        "market_rule": {"damping": 100, "step": 50, "carry_over": 60, "days": 30},
        "carriage": {
            "walking_speed": 5000,
            "modes": [{
                "id": "cart",
                "legs": ["road"],
                "load": {"kind": "goods", "kilograms": 500},
                "crew": [{"occupation": "carter", "persons": 1}],
                "speed": 25,
                "tariff": {"money": 40},
            }],
        },
        "legs": {"fielded": 250, "kinds": [{"id": "road"}]},
        "gateways": [{"id": "road-gate", "modes": ["cart"]}],
        "outside_markets": [{"id": "abroad", "goods": outside}],
    })
}

/// The households of `class`, in thousandths of all of them.
fn class_share(class: &str) -> u32 {
    let homes = HOMES
        .iter()
        .filter(|(_, lives_there, _)| *lives_there == class);
    homes.map(|(_, _, share)| share).sum()
}

fn society() -> Value {
    // The last class takes every household that meets no other, whatever its wealth.
    let tests = |class: &str| match class {
        "notable" => json!([{"wealth": {"at_least": 2_000_000}}]),
        "merchant" => json!([{"wealth": {"at_least": 200_000}}]),
        "craftsman" => {
            json!([{"occupations": list(TRADES, occupation), "wealth": {"at_least": 20_000}}])
        }
        "journeyman" => json!([{"occupations": list(TRADES, occupation)}]),
        "labourer" => json!([{"occupations": ["labourer", "carter", "porter"]}]),
        _ => {
            json!([{"idle": true}, {"wealth": {"at_least": 0}}, {"wealth": {"below": 0}}])
        }
    };
    let classes = CLASSES.map(|(class, comforts)| {
        let homes: Vec<Value> = HOMES
            .iter()
            .filter(|(_, lives_there, _)| *lives_there == class)
            .map(|(building_type, ..)| json!({"building_type": building_type, "share": HOUSE}))
            .collect();
        let need = |need: String, quantity: u32| json!({"id": need, "want": {"kind": "need", "need": need, "quantity": quantity}});
        let mut rungs = vec![need("food".to_owned(), 1000), need("drink".to_owned(), 1000)];
        // The best home comes last, so that a household climbs to it.
        for home in homes.iter().rev() {
            let mut want = home.clone();
            want["kind"] = json!("dwelling");
            rungs.push(json!({"id": home["building_type"], "want": want}));
        }
        // One piece for each grown person in a hundred days.
        rungs.extend(list(comforts, |n| need(comfort(n), 10)));
        json!({"id": class, "tests": tests(class), "dwellings": homes, "ladder": {"rungs": rungs}})
    });
    json!({
        "dimensions": [{"id": "freedom", "birth": {"kind": "mother"}, "default": "free"}],
        "statuses": [{"id": "free", "dimension": "freedom"}],
        "dwelling_shares": [{"id": HOUSE}, {"id": LOFT}],
        "classes": classes,
        "scale": [
            {"age": {"below": 14}, "share": 500},
            {"sex": "female", "share": 800},
            {"share": 1000},
        ],
    })
}

fn work() -> Value {
    let mut occupations = list(TRADES, occupation);
    occupations.extend(["carter", "labourer", "porter"].map(Value::from));
    let hire = |occupation: &Value| {
        let id = format!("{}-by-the-day", occupation.as_str().unwrap_or_default());
        json!({
            "id": id,
            "occupation": occupation,
            "period": {"kind": "day"},
            "pay": {"terms": {"denomination": {"kind": "money"}}, "rates": [{"amount": DAY_WAGE}]},
        })
    };
    let terms: Vec<Value> = occupations.iter().map(hire).collect();
    let occupations: Vec<Value> = occupations.iter().map(|id| json!({"id": id})).collect();
    let mut establishments = list(TRADES, |trade| {
        json!({
            "id": workshop(trade),
            "working_capital": 4,
            "posts": [{"occupation": occupation(trade), "number": {"kind": "fixed", "count": 3}, "sources": ["household", "hire"]}],
        })
    });
    establishments.push(json!({
        "id": "market",
        "working_capital": 1,
        "posts": [{"occupation": "porter", "number": {"kind": "fixed", "count": 4}, "sources": ["hire"]}],
    }));
    json!({
        "labour_groups": [
            {"id": "man", "sex": "male", "age": {"at_least": 14}, "share": 1000, "day_wage": DAY_WAGE},
            {"id": "woman", "sex": "female", "age": {"at_least": 14}, "share": 1000, "day_wage": DAY_WAGE * 2 / 3},
            {"id": "child", "age": {"at_least": 7, "below": 14}, "share": 400, "day_wage": DAY_WAGE / 3},
        ],
        "occupations": occupations,
        "terms_of_hire": terms,
        "establishments": establishments,
    })
}

fn holdings() -> Value {
    json!({
        "tenures": [
            {
                "id": "freehold",
                "objects": ["parcel", "dwelling", "rural-unit", "land"],
                "superior": {"kind": "none"},
                "term": {"kind": "heritable"},
                "rights": {"sell": true, "sublet": true, "bequeath": true},
            },
            {
                "id": "lease",
                "objects": ["parcel", "dwelling", "land", "facility"],
                "superior": {"kind": "any"},
                "term": {"kind": "years", "years": 9},
                "rights": {"sublet": true, "bequeath": true},
            },
        ],
        "owner_kinds": [{"id": "owner"}, {"id": "tenant"}],
        "succession": [{"children": {"kind": "all"}, "no_heir": {"kind": "actor", "actor_kind": "crown"}}],
    })
}

fn settlements() -> Value {
    let work = |id: &str, form: Value, days: u32, keeper: &str, per_season: u32| {
        json!({
            "id": id,
            "form": form,
            "cost": {"unit": "each", "labour": [{"occupation": "labourer", "days": days * 1000}], "per_season": per_season},
            "upkeep": {"kind": "share", "share": 25},
            "condition": {"fall": 100, "restore": {"kind": "share", "share": 300}, "scaled": 600, "failed": 200},
            "keeper": {"kind": keeper},
            "labour_sources": [{"kind": "hire"}],
            "started_by": ["command", "planned"],
        })
    };
    let mut works: Vec<Value> = BUILDING_TYPES
        .iter()
        .map(|building| {
            let (least, most) = building.storeys;
            let form = json!({
                "kind": "building",
                "storeys": {"least": least, "most": most},
                "roof": {"allowed": ["tile", "thatch"], "default": "tile"},
                "wall": {"allowed": ["timber", "stone"], "default": "timber"},
                "shares": [HOUSE, LOFT],
                "establishments": list(TRADES, workshop),
                "ruin": {"years": [{"material": "timber", "years": 15}, {"material": "stone", "years": 60}], "rebuild": 600},
            });
            work(building.id, form, building.days, "holder", 4)
        })
        .collect();
    works.push(work("well", json!({"kind": "water"}), 30, "none", 2));
    let ground = json!({"kind": "ground", "establishments": ["market"]});
    works.push(work("market-place", ground, 30, "none", 2));
    json!({
        "materials": [
            {"id": "tile", "parts": ["roof"]},
            {"id": "thatch", "parts": ["roof"]},
            {"id": "timber", "parts": ["wall"]},
            {"id": "stone", "parts": ["wall"]},
        ],
        "works": works,
        "street_ranks": [{"id": "main"}, {"id": "street"}],
        "settlement_kinds": [{"id": SETTLEMENT_KIND}],
        "water": {"kinds": [
            {"id": "well", "role": {"kind": "source", "drinkable": true, "well": true}},
            {"id": "fountain", "role": {"kind": "outlet", "serves": {"kind": "facility", "good": "water"}, "class": "public"}},
        ]},
    })
}

/// Rates chosen for a mean household of about 4.2 people, the ceiling's 250,000 in 60,000
/// households, and a life of about 40 years. Both are estimates from the rates.
fn population() -> Value {
    let deaths = [
        (0, 160, 180),
        (1, 20, 20),
        (5, 6, 6),
        (15, 8, 8),
        (25, 11, 11),
        (40, 21, 23),
        (55, 57, 63),
        (65, 115, 125),
        (75, 270, 290),
        (85, 400, 400),
        (100, 1000, 1000),
    ];
    let births = [
        (15, 440),
        (25, 430),
        (30, 375),
        (35, 285),
        (40, 145),
        (45, 35),
        (48, 0),
    ];
    json!({
        "vital_rates": {
            "mortality": deaths.map(|(age, female, male)| json!({"age": age, "deaths": {"female": female, "male": male}})),
            "childbirth": 10,
            "fertility": {"bands": births.map(|(age, births)| json!({"age": age, "births": births}))},
            "marriage": {"age": {"female": 20, "male": 26}},
            "household_formation": "new-household",
        },
        "movement": {"leaving_in_deficit": {
            "destination": "outside", "money": 1000, "goods": 1000, "return_share": 0, "return_years": 1,
        }},
    })
}

fn generation() -> Value {
    let classes = CLASSES.map(|(class, _)| {
        let share = class_share(class);
        json!({"id": class, "range": {"least": share, "most": share}})
    });
    json!({"priors": [{
        "settlement_kind": SETTLEMENT_KIND,
        "people": {"classes": classes, "household_size": {"least": 3, "most": 5}},
    }]})
}
