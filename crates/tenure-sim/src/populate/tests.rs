//! Tests of filling the homes of the reference towns, as they are checked in and with parts of
//! their documents taken out.

use std::sync::Arc;

use serde_json::json;
use tenure_core::document::ParsedDocument;
use tenure_core::fixed::Quantity;
use tenure_core::geom::Point;
use tenure_core::layers::LAYERS;
use tenure_core::ruleset::calendar::{Anchor, DateExpr};
use tenure_core::ruleset::number::{Number, Text};
use tenure_core::ruleset::settlements::{FlowCapacity, WorkForm};
use tenure_core::ruleset::switch::Switched;
use tenure_core::ruleset::working_time::Daylight;
use tenure_gen::reference_town::towns::{CHECKED_IN, CheckedIn};

use super::*;
use crate::accounts::{Account, AccountKind, Asset, Category, Good, Totals, owners};
use crate::command::Command;
use crate::digest::Digest;
use crate::fixtures::{change, empty_run};
use crate::needs::NeedRules;
use crate::step::Run;
use crate::travel::{FacilityUse, FacilityUses, OWN_WELL};

pub(super) fn id(text: &str) -> Id {
    Id::new(text).unwrap()
}

/// A reference town's document, which a test may change, with its ruleset, and what the document
/// does not say of it.
pub(super) struct Town {
    files: BTreeMap<String, Vec<u8>>,
    pub(super) ruleset: Ruleset,
    settlement_kind: Id,
    latitude: Option<Latitude>,
}

impl Town {
    pub(super) fn new(town: &CheckedIn) -> Self {
        // The rulesets take their examples from the country around Paris, and from Pompeii.
        let (settlement_kind, latitude) = match town.name {
            "high-medieval-france" | "high-medieval-france-large" => ("commune", 489),
            "imperial-rome" | "imperial-rome-large" => ("other-settlement", 407),
            name => panic!("say here which kind of settlement `{name}` is, and where"),
        };
        Self {
            files: (town.town)().build().unwrap(),
            ruleset: Ruleset::read_dir(&town.ruleset()).unwrap(),
            settlement_kind: id(settlement_kind),
            latitude: Latitude::from_tenths(latitude),
        }
    }

    pub(super) fn named(name: &str) -> Self {
        Self::new(CHECKED_IN.iter().find(|town| town.name == name).unwrap())
    }

    /// Puts `new` for every `old` in the authored features of a layer, of which there is one at
    /// least.
    pub(super) fn replace(&mut self, layer: &str, old: &str, new: &str) {
        let file = self.files.get_mut(&format!("authored/{layer}.jsonl"));
        let file = file.unwrap();
        let text = String::from_utf8(std::mem::take(file)).unwrap();
        assert!(text.contains(old), "no feature of `{layer}` has {old}");
        *file = text.replace(old, new).into_bytes();
    }

    /// Takes the class out of every open holding, so that the run chooses it.
    fn without_classes(mut self) -> Self {
        for class in &self.ruleset.mechanisms.society.classes {
            let field = format!(r#","class":"{}""#, class.id);
            let file = self.files.get_mut("authored/holdings.jsonl").unwrap();
            let text = String::from_utf8(std::mem::take(file)).unwrap();
            *file = text.replace(&field, "").into_bytes();
        }
        self
    }

    pub(super) fn layers(&self) -> Layers {
        let mut document = ParsedDocument::from_files(self.files.clone(), &LAYERS).unwrap();
        Layers::load(&mut document).unwrap()
    }

    /// The home of each authored household that has one, by their identifiers in the document.
    fn homes_of_authored(&self) -> BTreeMap<String, String> {
        let layers = self.layers();
        let classes = Classes::read(&self.ruleset, &self.settlement_kind).unwrap();
        let mut homes = homes(&layers, &self.ruleset);
        plan_authored(&layers, &self.ruleset, &classes, &mut homes).unwrap();
        let mut lived_in = BTreeMap::new();
        for home in &homes {
            if let Resident::Authored(household) = home.resident {
                let household = layers.actors.households.id(household).unwrap();
                lived_in.insert(household.to_string(), home.id.to_string());
            }
        }
        lived_in
    }

    /// How a run of the town starts, in the year 100.
    pub(super) fn start<'a>(&'a self, layers: &'a Layers, seed: u64) -> Start<'a> {
        Start {
            layers,
            ruleset: &self.ruleset,
            settlement_kind: &self.settlement_kind,
            year: 100,
            latitude: self.latitude,
            outside_routes: &[],
            seed: Seed(seed),
        }
    }

    pub(super) fn fill(&self, seed: u64) -> Result<Filled, PopulateError> {
        let layers = self.layers();
        let populated = populate(self.start(&layers, seed))?;
        Ok(Filled { layers, populated })
    }

    /// A run of the town, on the day before it starts.
    fn run(self, seed: u64) -> Run {
        let Filled { layers, populated } = self.fill(seed).unwrap();
        Run::filled(layers, Arc::new(self.ruleset), populated).unwrap()
    }
}

/// A town and the run state made from it.
pub(super) struct Filled {
    pub(super) layers: Layers,
    pub(super) populated: Populated,
}

impl Filled {
    /// The digest of the state in three parts: all that is not in the others, the establishments
    /// with the jobs there, what people do and what keeps them, and what is in the accounts.
    fn digest(&self) -> [u64; 3] {
        let mut digest = Digest::default();
        let population = &self.populated.population;
        population.add_to_digest(&self.layers.dwellings, &mut digest);
        let actors = &self.populated.actors;
        actors.add_to_digest(&self.layers.actors.actors, &mut digest);
        let holdings = &self.populated.holdings;
        holdings.add_to_digest(&self.layers, population, actors, &mut digest);
        let establishments = &self.populated.establishments;
        establishments.add_to_digest(&self.layers, population, actors, &mut digest);
        let jobs = &self.populated.jobs;
        jobs.add_to_digest(establishments, &mut digest);
        let units = &self.layers.region.rural_units;
        let rural = &self.populated.rural;
        rural.add_to_digest(units, population, actors, holdings, &mut digest);
        self.populated.accounts.add_to_digest(&mut digest);
        let mut parts = [0_u64; 3];
        for (name, sum) in digest.columns() {
            let work = name.starts_with("establishments.")
                || name.starts_with("jobs.")
                || ["people.occupation", "people.kept-by"].contains(&name);
            // Whose the accounts are follows from who is in the run.
            let held = name.starts_with("accounts.") && name != "accounts.owner";
            let part = &mut parts[if held { 2 } else { usize::from(work) }];
            *part = part.wrapping_add(sum);
        }
        // That establishments and rural units have accounts is counted with what is in them.
        let mut owners = Digest::default();
        for (id, _) in establishments.establishments().index().iter() {
            owners.add("accounts.owner", id.get(), id.get());
        }
        for (id, _) in rural.units().index().iter() {
            owners.add("accounts.owner", id.get(), id.get());
        }
        parts[0] = parts[0].wrapping_sub(owners.total());
        parts[2] = parts[2].wrapping_add(owners.total());
        parts
    }

    /// The standing of the household in each home, by the home's identifier in the document.
    pub(super) fn standings(&self) -> BTreeMap<&str, Option<Standing>> {
        let population = &self.populated.population;
        let dwellings = population.dwellings().table();
        dwellings
            .iter()
            .map(|dwelling| {
                let row = dwellings.get(dwelling).unwrap();
                let household = row.household.map(|household| {
                    let household = population.households().table().get(household).unwrap();
                    assert_eq!(household.home, Some(dwelling));
                    household.standing
                });
                let feature = self.layers.dwellings.id(row.feature).unwrap();
                (feature.as_str(), household)
            })
            .collect()
    }
}

/// The class of a household of the town's ruleset.
pub(super) fn class_of(town: &Town, standing: Option<Standing>) -> &Class {
    let Some(Standing::Ordinary { class, .. }) = standing else {
        panic!("{standing:?} is not an ordinary household");
    };
    let mut classes = town.ruleset.mechanisms.society.classes.iter();
    classes.nth(usize::from(class)).unwrap()
}

#[test]
fn every_home_of_a_reference_town_has_a_household_and_its_classes_are_within_their_shares() {
    for checked_in in CHECKED_IN {
        let town = Town::new(checked_in);
        let filled = town.fill(1).unwrap();
        let standings = filled.standings();
        assert_eq!(standings.len(), checked_in.dwellings);
        assert!(standings.values().all(Option::is_some));

        // The shares of a commune are those of a bourg, since it has none of its own.
        let shares = prior(&town.ruleset, &town.settlement_kind, |people| {
            (!people.classes.is_empty()).then_some(&people.classes)
        });
        let shares = shares.unwrap();
        let counts = &filled.populated.classes;
        let households: u64 = counts.iter().map(|count| count.households).sum();
        assert_eq!(households, checked_in.dwellings as u64);
        for count in counts {
            let range = &shares.get(count.class.as_str()).unwrap().range;
            let share = count.households * 1000 / households;
            assert!(
                (u64::from(range.least.get())..=u64::from(range.most.get())).contains(&share),
                "{}: {share} in a thousand households are {}",
                checked_in.name,
                count.class
            );
        }
        // The households without homes are the document's institutional ones.
        for household in filled.populated.population.households().table().iter() {
            let households = filled.populated.population.households().table();
            let row = households.get(household).unwrap();
            let institution = matches!(row.standing, Standing::Institution { .. });
            assert_eq!(row.home.is_none(), institution);
        }
    }
}

#[test]
fn the_accounts_of_a_reference_town_balance_from_the_start_and_open_only_once() {
    for checked_in in CHECKED_IN {
        let town = Town::new(checked_in);
        let Filled { layers, populated } = town.fill(1).unwrap();
        let goods = town.ruleset.mechanisms.goods.goods.len();
        let mut run = Run::filled(layers, Arc::new(town.ruleset), populated).unwrap();
        let funds = run.actors.funds().len();
        assert!(funds > 0);
        assert!(!run.holdings.holdings().is_empty());
        let households = run.population.households().len();
        assert!(households >= checked_in.dwellings);
        let establishments = run.establishments.establishments().len();
        assert!(establishments > 0);
        let holders = run.accounts.holders();
        let units = run.rural.units().len();
        assert!(units > 0);
        assert_eq!(holders.len(), households + funds + units + establishments);
        // Each holder has room for 16 goods at most.
        let kinds = holders.table().iter();
        let kinds = kinds.map(|holder| run.accounts.stocks(holder).count());
        assert!((1..=16).contains(&kinds.max().unwrap()));

        // Issue and production are below zero by what the holders have.
        let held = |of: &dyn Fn(Account) -> i64| -> i64 {
            let holders = holders.table().iter();
            holders.map(|holder| of(Account::Holder(holder))).sum()
        };
        let money = |account| run.accounts.money(account).unwrap().0;
        assert!(held(&money) > 0);
        assert_eq!(money(Account::Issue), -held(&money));
        for good in 0..goods {
            let good = Good(u8::try_from(good).unwrap());
            let stock = |account| run.accounts.stock(account, good).unwrap().0;
            assert_eq!(stock(Account::Production), -held(&stock));
        }

        let check = |run: &Run| {
            let owners = owners(
                &run.population,
                &run.actors,
                &run.rural,
                &run.establishments,
            );
            run.accounts.check(owners)
        };
        assert_eq!(check(&run), Ok(()));
        let opening = |totals: &Totals| {
            let paid = |kind| totals.paid(Category::Opening, kind, Asset::Money);
            AccountKind::ALL.map(paid)
        };
        let first = run.accounts.close_period();
        assert_ne!(opening(&first), [0; AccountKind::ALL.len()]);
        for day in 0..60 {
            run.step(&mut (), &mut ());
            assert_eq!(check(&run), Ok(()), "{}, day {day}", checked_in.name);
        }
        let later = run.accounts.close_period();
        assert_eq!(opening(&later), [0; AccountKind::ALL.len()]);
        for good in 0..goods {
            let good = Asset::Good(Good(u8::try_from(good).unwrap()));
            let made = later.paid(Category::Opening, AccountKind::Production, good);
            assert_eq!(made, 0);
        }
    }
}

/// A command that adds a street node, or moves it, to a place where no street ends.
fn street_node(edit: &str, x: i32) -> Command {
    let edit = json!({ "edit": edit, "id": "a-lonely-place", "status": "canon",
                       "record": { "at": [x, 0] } });
    serde_json::from_value(json!({ "command": "edit-streets", "edits": [edit] })).unwrap()
}

/// A command that bends one of the street segments of the run's city, given by its place in the
/// order of their identifiers, by way of a point 2 dm north of its first node.
fn bend_a_street(run: &Run, segment: usize) -> Command {
    let streets = &run.place().physical.streets;
    let (id, segment) = streets.segments.index().iter().nth(segment).unwrap();
    let (_, row) = streets.segments.get(segment).unwrap();
    let ends = [row.from, row.to].map(|node| streets.nodes.id(node).unwrap());
    let (_, (at, _)) = streets.nodes.get(row.from).unwrap();
    let bend = std::iter::once(Point::new(at.x, at.y + 2));
    let via: Vec<Point> = bend.chain(row.via).collect();
    let edit = json!({ "edit": "change-street-segment", "id": id, "status": "canon",
                       "record": { "from": ends[0], "to": ends[1], "kind": row.kind,
                                   "works": row.works, "rank": row.rank, "width": row.width,
                                   "via": via } });
    serde_json::from_value(json!({ "command": "edit-streets", "edits": [edit] })).unwrap()
}

/// Applies a command between days, which must be carried out.
fn carry_out(run: &mut Run, command: Command) {
    let mut outcomes = Vec::new();
    run.queue(command).unwrap();
    run.apply_queued(&mut outcomes);
    assert_eq!(outcomes[0].refusal, None);
}

/// Runs the days up to `until`. A street node is added on day 10, and moved on day 40.
fn run_until(run: &mut Run, until: u32) {
    while run.events.next_day() < until {
        match run.events.next_day() {
            10 => _ = run.queue(street_node("add-street-node", 0)).unwrap(),
            40 => _ = run.queue(street_node("change-street-node", 50)).unwrap(),
            _ => {}
        }
        let mut outcomes = Vec::new();
        run.step(&mut (), &mut outcomes);
        assert!(outcomes.iter().all(|outcome| outcome.refusal.is_none()));
    }
}

/// Checks that a run which is saved on day 30 and loaded has the same day 60 as one that goes on.
fn check_saved_on_day_30(town: Town, name: &str) {
    let mut kinds = town.ruleset.mechanisms.settlements.settlement_kinds.iter();
    let kind = kinds.position(|kind| kind.id == town.settlement_kind);
    let latitude = town.latitude;
    let mut run = town.run(1);
    run_until(&mut run, 20);
    let bend = bend_a_street(&run, 0);
    carry_out(&mut run, bend);
    run_until(&mut run, 30);
    // The travel tables for this are made on day 30, after the run is saved.
    let bend = bend_a_street(&run, 1);
    carry_out(&mut run, bend);
    let file = run.save(Vec::new(), "1").unwrap();
    let mut loaded = Run::load(&file[..], u64::MAX).unwrap();
    assert_eq!(loaded.digest(), run.digest(), "{name}");
    assert!(loaded.save(Vec::new(), "1").unwrap() == file, "{name}");

    assert_eq!(loaded.settlement_kind.map(|at| at as usize), kind);
    assert_eq!(loaded.latitude, latitude);
    let day_30 = run.digest();
    run_until(&mut run, 60);
    run_until(&mut loaded, 60);
    assert_ne!(run.digest(), day_30, "{name}");
    assert_eq!(loaded.digest(), run.digest(), "{name}");
    let file = run.save(Vec::new(), "1").unwrap();
    assert!(loaded.save(Vec::new(), "1").unwrap() == file, "{name}");
}

#[test]
fn a_reference_town_saved_on_day_30_has_the_same_day_60() {
    for checked_in in CHECKED_IN {
        check_saved_on_day_30(Town::new(checked_in), checked_in.name);
    }
}

/// The French town with no wells. Its two halls and five farmhouses provide its water instead, and
/// each has `capacity` thousandths of a litre a day.
fn town_without_wells(capacity: i64) -> Town {
    let mut town = Town::named("high-medieval-france");
    for kind in ["well", "public-well"] {
        let kind = format!(r#""kind":"{kind}""#);
        town.replace("water", &kind, r#""kind":"pond""#);
    }
    let works = &mut town.ruleset.mechanisms.settlements.works;
    change(works, |work| {
        if let WorkForm::Building(building) = &mut work.form
            && ["town-hall", "farmhouse"].contains(&work.id.as_str())
        {
            building.flows.push(FlowCapacity {
                good: id("water"),
                capacity: Number::new(Quantity(capacity)),
            });
        }
    });
    town
}

/// The capacity at which each facility of [`town_without_wells`] takes a few households, and all of
/// them about half of the town.
const TOO_LITTLE: i64 = 400_000;

#[test]
fn a_town_whose_facilities_are_full_saved_on_day_30_has_the_same_day_60() {
    check_saved_on_day_30(town_without_wells(TOO_LITTLE), "without wells");
}

/// The facility that each household uses for its water, in the order of their identifiers.
fn water_of(run: &Run) -> Vec<Option<FacilityUse>> {
    let households = run.population.households().index().iter();
    households
        .map(|(_, household)| run.facility(household, 0))
        .collect()
}

#[test]
fn every_home_of_a_reference_town_has_water_from_the_first_day() {
    for checked_in in CHECKED_IN {
        let mut run = Town::new(checked_in).run(1);
        assert!(water_of(&run).iter().all(Option::is_none));
        run.step(&mut (), &mut ());
        let [water] = run.facility_kinds() else {
            panic!("water is the only flow good of {}", checked_in.name);
        };

        // The households use the wells of their own yards, and nobody else does.
        let place = run.place();
        let (mut homes, mut private) = (0, 0);
        for (_, household) in run.population.households().index().iter() {
            let uses = run.facility(household, 0);
            let row = run.population.households().table().get(household).unwrap();
            assert_eq!(uses.is_some(), row.home.is_some());
            let Some((home, uses)) = row.home.zip(uses) else {
                continue;
            };
            homes += 1;
            if uses.facility == OWN_WELL {
                private += 1;
                let home = run.population.dwellings().table().get(home).unwrap();
                let (_, home) = place.dwellings.get(home.feature).unwrap();
                let (_, building) = place.physical.structures.get(home.structure).unwrap();
                let mut wells = water.own_wells.iter();
                assert!(wells.any(|well| well.parcel == building.parcel));
            }
        }
        assert_eq!(homes, checked_in.dwellings);
        assert!(private > 0, "{}", checked_in.name);
    }
}

#[test]
fn lots_settle_who_uses_a_facility_that_is_full() {
    // The uses on the first day, and those of a week later by households that used none before.
    let uses = |capacity, seed| {
        let mut run = town_without_wells(capacity).run(1);
        run.seed = Seed(seed);
        run.step(&mut (), &mut ());
        let first = water_of(&run);
        run.facility_uses = FacilityUses::new(1);
        run_until(&mut run, 8);
        (first, water_of(&run))
    };
    let (first, later) = uses(TOO_LITTLE, 1);
    assert_ne!(first, later);
    assert_eq!(uses(TOO_LITTLE, 1), (first.clone(), later));
    assert_ne!(uses(TOO_LITTLE, 2).0, first);
    // With room for everyone, the lots make no difference.
    let (first, later) = uses(100 * TOO_LITTLE, 1);
    assert_eq!(first, later);
    assert_eq!(uses(100 * TOO_LITTLE, 2).0, first);
}

/// The herds of each unit have yielded twice, the last time in the evening of a day from 28 to 33.
/// The people of the units are enough for their herds. Those of the fields of the town have none,
/// since nobody lives there.
#[test]
fn the_people_of_the_country_have_what_their_herds_yield() {
    for (name, yielded) in [
        (
            "high-medieval-france",
            [("wool", 66_147), ("milk-butter-eggs", 5_061_953)],
        ),
        (
            "imperial-rome",
            [("wool", 121_194), ("milk-and-eggs", 6_088_808)],
        ),
    ] {
        let mut town = Town::named(name);
        // Nobody has a use for the milk, so all of it stays there.
        let [_, (milk, _)] = yielded;
        change(&mut town.ruleset.mechanisms.goods.needs, |need| {
            need.members.retain(|member| member.good.as_str() != milk);
        });
        let mut run = town.run(1);
        let goods = &run.ruleset().mechanisms.goods.goods;
        let goods = yielded.map(|(name, _)| {
            let at = goods.iter().position(|good| good.id.as_str() == name);
            Good(u8::try_from(at.unwrap()).unwrap())
        });
        let held = |run: &Run| {
            goods.map(|good| {
                let units = run.accounts.holders().index().iter();
                let units = units.filter(|(owner, _)| owner.kind() == AccountKind::RuralUnit);
                let stock = |(_, unit)| run.accounts.stock(Account::Holder(unit), good);
                units.map(|unit| stock(unit).unwrap().0).sum::<i64>()
            })
        };
        assert_eq!(held(&run), [0; 2]);
        run_until(&mut run, 56);
        assert_eq!(held(&run), yielded.map(|(_, quantity)| quantity), "{name}");
    }
}

/// Looks in the tables of a snapshot for the name of each column that the digest of a reference
/// town has, or for the section that stands for it.
#[test]
fn a_snapshot_has_every_column_that_the_digest_has() {
    let town = Town::named("high-medieval-france");
    let Filled { layers, populated } = town.fill(1).unwrap();
    let mut run = Run::filled(layers, Arc::new(town.ruleset), populated).unwrap();
    run.step(&mut (), &mut ());
    // Every name is there without a row, which leaves little to search.
    let (tables, _) = empty_run().save_tables(Vec::new()).unwrap();
    let digest = run.digest();
    let mut seen = 0;
    for (column, _) in digest.columns() {
        let name = match column {
            // The place and the header have these.
            _ if column.starts_with("street-") => continue,
            "run.day" => continue,
            _ if column.ends_with(".identifiers-given") => "identifiers",
            "rural-units.land" => "rural-land",
            "rural-units.households" => "rural-households",
            "rural-units.people" => "rural-people",
            "accounts.stock" => "stocks",
            "accounts.fixed" => "fixed-accounts",
            "accounts.paid" | "accounts.received" => "totals",
            _ => column,
        };
        let mut written = vec![u8::try_from(name.len()).unwrap()];
        written.extend(name.as_bytes());
        let mut windows = tables.windows(written.len());
        assert!(windows.any(|window| window == written), "{column}");
        seen += 1;
    }
    assert!(seen > 40, "the town has only {seen} columns");
}

#[test]
fn classes_that_the_document_leaves_out_follow_the_homes_and_the_seed() {
    let digests = CHECKED_IN.iter().map(|checked_in| {
        let town = Town::new(checked_in).without_classes();
        let filled = town.fill(1).unwrap();
        let homes = homes(&filled.layers, &town.ruleset);
        let standings = filled.standings();
        let classes = Classes::read(&town.ruleset, &town.settlement_kind).unwrap();
        let counts = &filled.populated.classes;
        let households: u64 = counts.iter().map(|count| count.households).sum();
        let total: i64 = classes.weights.iter().sum();
        let short = |class: u8| {
            let class = usize::from(class);
            let wanted = households.cast_signed() * classes.weights[class];
            wanted - counts[class].households.cast_signed() * total
        };
        for home in &homes {
            if matches!(home.resident, Resident::Authored(_)) {
                continue;
            }
            let class = class_of(&town, standings[home.id.as_str()]);
            assert!(home.is_sought_by(class), "{} has {}", home.id, class.id);
            // No other class of the home would bring the two nearer to their shares.
            let class = classes.position(&class.id).unwrap();
            for other in classes.with_shares(|class| home.is_sought_by(class)) {
                assert!(short(other) - short(class) <= total, "{}", home.id);
            }
        }
        assert_eq!(town.fill(1).unwrap().digest(), filled.digest());
        assert_ne!(town.fill(2).unwrap().digest(), filled.digest());
        (checked_in.name, filled.digest())
    });
    // These change only when the way that homes or rural units are filled does, or the towns do.
    let on_record = [
        (
            "high-medieval-france",
            [
                11_608_380_000_688_075_104,
                12_278_115_937_028_798_886,
                18_203_742_286_892_084_426,
            ],
        ),
        (
            "high-medieval-france-large",
            [
                374_277_968_827_640_646,
                12_343_908_546_656_974_795,
                4_127_744_272_234_833_634,
            ],
        ),
        (
            "imperial-rome",
            [
                18_022_342_983_345_865_873,
                15_748_381_420_663_587_375,
                12_682_699_870_654_441_133,
            ],
        ),
        (
            "imperial-rome-large",
            [
                14_215_052_216_386_661_855,
                15_020_385_629_860_479_745,
                13_794_666_439_476_290_627,
            ],
        ),
    ];
    assert_eq!(digests.collect::<Vec<_>>(), on_record);
}

/// The state of each town as it is checked in, whose holdings give their classes.
#[test]
fn a_reference_town_starts_with_the_state_on_record() {
    let digests = CHECKED_IN.iter().map(|checked_in| {
        let filled = Town::new(checked_in).fill(1).unwrap();
        (checked_in.name, filled.digest())
    });
    let on_record = [
        (
            "high-medieval-france",
            [
                3_453_677_619_365_840_025,
                13_673_595_885_573_263_558,
                9_377_482_858_671_921_152,
            ],
        ),
        (
            "high-medieval-france-large",
            [
                14_248_722_854_039_864_508,
                10_614_195_113_446_371_614,
                10_571_648_409_109_782_120,
            ],
        ),
        (
            "imperial-rome",
            [
                17_949_421_331_860_658_487,
                2_645_321_273_517_241_891,
                10_484_187_257_743_653_303,
            ],
        ),
        (
            "imperial-rome-large",
            [
                10_665_318_461_567_650_425,
                11_939_791_090_892_890_911,
                636_337_865_807_629_041,
            ],
        ),
    ];
    assert_eq!(digests.collect::<Vec<_>>(), on_record);
}

#[test]
fn a_class_is_chosen_by_how_far_it_is_below_its_share() {
    let town = Town::named("imperial-rome");
    let classes = Classes::read(&town.ruleset, &town.settlement_kind).unwrap();
    let keys: Vec<Id> = (0..10).map(|n| id(&format!("home-{n}"))).collect();
    // Shopkeepers have 500 of the 1990 that the weights come to, and smallholders 850.
    let options = |n| match n {
        0..3 => vec![2],
        _ => vec![2, 3],
    };
    let mut planned: Vec<_> = keys
        .iter()
        .zip(0..)
        .map(|(key, n)| Planned {
            key,
            authored: None,
            home: None,
            options: Options::Classes(options(n)),
        })
        .collect();
    let counts = choose_classes(&classes, &mut planned, Seed(5));
    let counts: Vec<_> = counts.iter().map(|c| (c.households, c.wanted)).collect();
    assert_eq!(counts, [(0, 0), (0, 0), (4, 3), (6, 4), (0, 2), (0, 0)]);
}

#[test]
fn a_thing_that_too_many_have_is_set_aside_and_the_rest_is_shared_out_in_proportion() {
    let tally = |counts: [i64; 4]| {
        let mut tally = Tally::new(vec![400, 200, 250, 150], 20);
        tally.counts = counts.to_vec();
        tally
    };
    let results = |tally: &Tally| tally.results().unzip::<_, _, Vec<_>, Vec<_>>();
    // Eight have the third thing, whose share is five. Of the twelve who are left, the share of the
    // last is less than the three who have it, and the other nine divide by two to one.
    let mut options = vec![vec![0, 1, 2, 3]; 9];
    let mut all = tally([0, 0, 8, 3]);
    all.set_aside(&mut options);
    assert_eq!(options, vec![vec![0, 1]; 9]);
    all.choose(&options);
    assert_eq!(results(&all), (vec![6, 3, 8, 3], vec![8, 4, 5, 3]));

    // One who may have nothing else still takes it.
    let mut options = vec![vec![0, 1, 2], vec![2]];
    let mut one = tally([0, 0, 8, 3]);
    one.set_aside(&mut options);
    assert_eq!(options, [vec![0, 1], vec![2]]);
    assert_eq!(one.choose(&options), [0, 2]);

    // Nothing is set aside where each has its share at most, even of all of them.
    let mut options = vec![vec![0, 1, 2, 3]];
    let mut full = tally([8, 4, 5, 3]);
    full.set_aside(&mut options);
    assert_eq!(options, [vec![0, 1, 2, 3]]);
}

#[test]
fn a_new_home_leaves_the_turns_of_the_others_in_order() {
    let keys: Vec<Id> = (0..50).map(|n| id(&format!("home-{n}"))).collect();
    let order = |keys: &[Id]| -> Vec<Id> {
        let turns = turns(Seed(3), CLASS_TURN, keys.iter());
        turns.into_iter().map(|at| keys[at].clone()).collect()
    };
    let all = order(&keys);
    assert_ne!(all, keys);
    let without: Vec<Id> = all.into_iter().filter(|key| *key != keys[20]).collect();
    let mut fewer = keys.clone();
    fewer.remove(20);
    assert_eq!(order(&fewer), without);
}

#[test]
fn a_home_had_only_by_grant_stays_empty_unless_the_document_gives_its_household() {
    let mut town = Town::named("high-medieval-france");
    // The lord's house is a palace that the lordship holds, and the lord's household lives in it.
    let holder = |town: &mut Town, old: &str, new: &str| {
        let field = |text: &str| format!(r#""held_of":"town-fields-manor",{text}"#);
        town.replace("holdings", &field(old), &field(new));
    };
    let palace = "market-east-1-building-dwelling-1";
    town.replace(
        "structures",
        r#""kind":"great-house""#,
        r#""kind":"palace""#,
    );
    holder(
        &mut town,
        r#""holder":"lord-household""#,
        r#""holder":"lordship""#,
    );
    let great = class_of(&town, town.fill(1).unwrap().standings()[palace]);
    assert_eq!(great.id, id("great"));

    // With no household of its own to live there, nobody does.
    town.replace("households", r#""family_of":"lordship","#, "");
    holder(&mut town, r#""holder":"lordship""#, r#""holder":"crown""#);
    let filled = town.fill(1).unwrap();
    assert_eq!(filled.standings()[palace], None);
    let households = filled.populated.population.households().table();
    let homeless = households.iter().filter(|&household| {
        let row = households.get(household).unwrap();
        row.home.is_none() && matches!(row.standing, Standing::Ordinary { .. })
    });
    assert_eq!(homeless.count(), 1);
}

#[test]
fn the_family_of_an_actor_chooses_first_among_the_actors_homes_and_by_its_class() {
    let house = "church-close-3-building-dwelling-1";
    let great_house = "market-east-1-building-dwelling-1";
    let mut town = Town::named("high-medieval-france");
    // The lordship holds a house and the great house, and a household of the same class as the
    // lord's, with an earlier identifier, has no home.
    town.replace(
        "holdings",
        r#""holder":"lord-household""#,
        r#""holder":"lordship""#,
    );
    town.replace(
        "holdings",
        r#""holder":"priest-household""#,
        r#""holder":"lordship""#,
    );
    let bailiff = r#"{"id":"bailiff-household","status":"canon","class":"great"}"#;
    let hospital = r#"{"id":"hospital-household""#;
    town.replace("households", hospital, &format!("{bailiff}\n{hospital}"));
    let homes = town.homes_of_authored();
    assert_eq!(homes["lord-household"], great_house);
    assert!(!homes.contains_key("bailiff-household"));

    // A palace is a kind of dwelling the class has by grant, and still comes before a house.
    let kind = r#""kind":"great-house""#;
    town.replace("structures", kind, r#""kind":"palace""#);
    assert_eq!(town.homes_of_authored()["lord-household"], great_house);

    // A house will do if the actor has no more.
    let great_house_holder = r#""held_of":"town-fields-manor","holder":"lordship""#;
    let crown = r#""held_of":"town-fields-manor","holder":"crown""#;
    town.replace("holdings", great_house_holder, crown);
    assert_eq!(town.homes_of_authored()["lord-household"], house);
}

#[test]
fn an_institutional_household_takes_no_home_that_its_keeper_holds() {
    let mut town = Town::named("high-medieval-france");
    let mayor = r#""holder":"mayor-household""#;
    // The chapter keeps the hospital's household, whose identifier is before the mayor's.
    town.replace("holdings", mayor, r#""holder":"chapter""#);
    let homes = town.homes_of_authored();
    assert_eq!(
        homes["mayor-household"],
        "water-middle-3-building-dwelling-1"
    );
    assert!(!homes.contains_key("hospital-household"));
}

#[test]
fn an_authored_household_has_a_home_and_a_class_where_the_document_leaves_them_out() {
    let mut town = Town::named("high-medieval-france");
    let mayor = r#""id":"mayor-household","status":"canon","class":"notables""#;
    let holder = r#""holder":"mayor-household""#;
    let home = "water-middle-3-building-dwelling-1";
    // The mayor's house is let, and no other home is without a household.
    town.replace("holdings", holder, r#""owner_kind":"private-landlord""#);
    let filled = town.fill(1).unwrap();
    assert_eq!(class_of(&town, filled.standings()[home]).id, id("notables"));

    // Without a class, the household takes one of those that seek a house.
    let mut town = Town::named("high-medieval-france");
    town.replace(
        "households",
        mayor,
        r#""id":"mayor-household","status":"canon""#,
    );
    let filled = town.fill(1).unwrap();
    let class = class_of(&town, filled.standings()[home]);
    assert!(["notables", "artisans"].contains(&class.id.as_str()));

    // With neither, it takes the home as well.
    town.replace("holdings", holder, r#""owner_kind":"private-landlord""#);
    assert_eq!(town.homes_of_authored()["mayor-household"], home);
    let filled = town.fill(1).unwrap();
    let class = class_of(&town, filled.standings()[home]);
    assert!(["notables", "artisans"].contains(&class.id.as_str()));

    let open = |town: &Town, given: &[(&str, &str)]| {
        let classes = Classes::read(&town.ruleset, &town.settlement_kind).unwrap();
        let given = given.iter().map(|(dimension, status)| PersonStatus {
            dimension: id(dimension),
            status: id(status),
        });
        classes.open_to(&given.collect::<Vec<_>>())
    };
    // Only a noble is one of the great, and every noble is.
    assert_eq!(open(&town, &[("freedom", "free")]), [0, 1, 2, 3, 4, 5, 6]);
    assert_eq!(open(&town, &[("estate", "commoner")]), [1, 2, 3, 4, 5, 6]);
    assert_eq!(open(&town, &[("estate", "noble")]), [0]);

    // The notables are citizens or foreigners, and no other class is closed to a freedman.
    let town = Town::named("imperial-rome");
    let citizen = ("legal-status", "citizen");
    let freedman = ("legal-status", "freedman");
    assert_eq!(open(&town, &[citizen]), [0, 1, 2, 3, 4, 5]);
    assert_eq!(open(&town, &[freedman]), [1, 2, 3, 4, 5]);

    // The order of decurions alone makes a citizen one of the notables.
    let decurion = ("order", "decurion");
    assert_eq!(open(&town, &[citizen, decurion]), [0]);
    assert_eq!(open(&town, &[freedman, decurion]), [2, 3, 4, 5]);
}

#[test]
fn a_run_starts_with_the_hours_of_its_first_day_allotted() {
    for checked_in in CHECKED_IN {
        let mut town = Town::new(checked_in);
        let latitude = town.latitude.unwrap();
        // The kind of each establishment where somebody works, and the minutes of each of them.
        let start = |town: &Town| -> (i64, Vec<(Id, u16)>) {
            let populated = town.fill(1).unwrap().populated;
            let kinds = &town.ruleset.mechanisms.work.establishments;
            let table = populated.establishments.establishments().table();
            let minutes = table.iter().flat_map(|establishment| {
                let kind = usize::from(table.get(establishment).unwrap().kind);
                let kind = &kinds.iter().nth(kind).unwrap().id;
                let jobs = populated.jobs.at(establishment);
                jobs.map(move |job| (kind.clone(), job.minutes))
            });
            (populated.first_day, minutes.collect())
        };
        // Both rulesets start in July, and the French one allows two hours at midsummer.
        let (first_day, minutes) = start(&town);
        let light = latitude.daylight(first_day);
        assert!(!minutes.is_empty(), "{}", checked_in.name);
        for (_, allotted) in minutes {
            let less = light - u32::from(allotted);
            assert!([60, 120].contains(&less), "{}: {less}", checked_in.name);
        }

        // A ruleset that gives the daylight of each month needs no latitude.
        town.latitude = None;
        let time = &mut town.ruleset.mechanisms.time.working_time;
        let months = [600; 12].map(Number::new).to_vec();
        time.daylight = Daylight::Table { months };
        time.allowance = None;
        time.seasons.clear();
        let after_dark = id("bakery");
        time.after_dark = Some(Switched::Fixed(vec![after_dark.clone()]));
        let (_, minutes) = start(&town);
        assert!(minutes.iter().any(|(kind, _)| *kind == after_dark));
        for (kind, minutes) in minutes {
            assert_eq!(minutes, if kind == after_dark { 720 } else { 600 });
        }
    }
}

#[test]
fn a_run_starts_with_the_ways_to_the_outside_markets_that_it_is_given() {
    let town = Town::named("imperial-rome");
    let layers = town.layers();
    let names = [
        "forum-street-east-gateway",
        "campania",
        "river-up",
        "river-down",
    ]
    .map(id);
    let [gateway, market, up, down] = &names;
    let route = StartRoute {
        gateway,
        market,
        inward: up,
        outward: down,
        metres: NonZeroU32::new(30_000).unwrap(),
    };
    let fill = |outside_routes: &[StartRoute<'_>]| {
        let filled = populate(Start {
            outside_routes,
            ..town.start(&layers, 1)
        });
        filled.map(|populated| populated.outside_routes)
    };

    let given = fill(&[route]).unwrap();
    let markets = &town.ruleset.mechanisms.markets;
    let kinds = &markets.legs.as_ref().unwrap().kinds;
    let leg = |name| position(kinds, "kind of leg", name).unwrap();
    let expected = OutsideRoute {
        gateway: layers.region.gateways.handle(gateway.as_str()).unwrap(),
        market: position(&markets.outside_markets, "outside market", market).unwrap(),
        inward: leg(up),
        outward: leg(down),
        metres: route.metres,
    };
    assert!(given.iter().eq([&expected]));
    assert_eq!(fill(&[]).unwrap(), OutsideRoutes::default());

    let refusal = |routes: &[StartRoute<'_>]| {
        let error = fill(routes).unwrap_err();
        (error.to_string(), error)
    };
    let nowhere = id("nowhere");
    let undeclared = |what| PopulateError::Undeclared {
        what,
        id: nowhere.clone(),
    };
    let market = &nowhere;
    let (_, error) = refusal(&[StartRoute { market, ..route }]);
    assert_eq!(error, undeclared("outside market"));
    let inward = &nowhere;
    let (_, error) = refusal(&[StartRoute { inward, ..route }]);
    assert_eq!(error, undeclared("kind of leg"));
    let outward = &nowhere;
    let (_, error) = refusal(&[StartRoute { outward, ..route }]);
    assert_eq!(error, undeclared("kind of leg"));
    let gateway = &nowhere;
    let (text, error) = refusal(&[StartRoute { gateway, ..route }]);
    assert!(matches!(error, PopulateError::NoGateway { .. }), "{text}");
    assert_eq!(text, "the city has no gateway `nowhere`");
    let (text, error) = refusal(&[
        route,
        StartRoute {
            inward: down,
            ..route
        },
    ]);
    assert!(matches!(error, PopulateError::TwoRoutes { .. }), "{text}");
    assert_eq!(
        text,
        "the outside market `campania` is given two ways to the gateway \
         `forum-street-east-gateway`"
    );
}

#[test]
fn a_start_that_does_not_fit_is_refused() {
    let refusal = |change: &dyn Fn(&mut Town)| {
        let mut town = Town::named("high-medieval-france");
        change(&mut town);
        let error = town.fill(1).err().unwrap();
        (error.to_string(), error)
    };
    let undeclared = |what, name| PopulateError::Undeclared { what, id: id(name) };
    let (text, error) = refusal(&|town| town.settlement_kind = id("camp"));
    assert_eq!(error, undeclared("kind of settlement", "camp"));
    assert_eq!(text, "the ruleset declares no kind of settlement `camp`");

    // A season or a stoppage has to have days that are known.
    let (text, error) = refusal(&|town| {
        let calendar = &mut town.ruleset.mechanisms.time.calendar;
        let mut marks: Vec<_> = calendar.marks.iter().cloned().collect();
        let mark = marks.iter_mut().find(|mark| mark.id == id("winter"));
        mark.unwrap().date = DateExpr::Anchor {
            anchor: Anchor::WinterSolstice,
        };
        calendar.marks = Declarations::new(marks).unwrap();
    });
    assert_eq!(error, PopulateError::UndatedMark { mark: id("winter") });
    assert!(text.contains("depends on the mark `winter`"), "{text}");
    // So do the days on which a term of hire is paid.
    let (text, error) = refusal(&|town| {
        let work = &mut town.ruleset.mechanisms.work;
        let mut terms: Vec<_> = work.terms_of_hire.iter().cloned().collect();
        let term = terms
            .iter_mut()
            .find(|term| term.id == id("ploughman-by-year"));
        let pay = term.unwrap().pay.as_mut().unwrap();
        pay.paid = Some(DateExpr::Anchor {
            anchor: Anchor::WinterSolstice,
        });
        work.terms_of_hire = Declarations::new(terms).unwrap();
    });
    let term = id("ploughman-by-year");
    assert_eq!(error, PopulateError::UndatedPay { term });
    assert!(text.contains("term of hire `ploughman-by-year`"), "{text}");
    let (text, error) = refusal(&|town| town.latitude = None);
    assert_eq!(error, PopulateError::NoLatitude);
    assert!(text.contains("daylight from the latitude"), "{text}");

    let class = r#""class":"smallholders""#;
    let (_, error) = refusal(&|town| town.replace("holdings", class, r#""class":"hermits""#));
    assert_eq!(error, undeclared("class", "hermits"));

    let kind = r#""kind":"priory-household""#;
    let (_, error) = refusal(&|town| town.replace("households", kind, r#""kind":"camp""#));
    assert_eq!(error, undeclared("kind of institutional household", "camp"));

    // The market hall can have no dwellings, and a house must be given some.
    let hall = r#""kind":"market-hall""#;
    let (text, error) = refusal(&|town| town.replace("structures", hall, r#""kind":"house""#));
    assert!(matches!(error, PopulateError::Undivided { .. }), "{text}");
    assert!(text.contains("divided into dwellings"), "{text}");

    let (_, error) = refusal(&|town| town.ruleset.mechanisms.generation.priors.clear());
    assert_eq!(error, PopulateError::NoClassShares);
    assert_eq!(check_count("classes", 256), Ok(()));
    let error = check_count("classes", 257).unwrap_err();
    let (what, most) = ("classes", 256);
    assert_eq!(error, PopulateError::TooMany { what, most });
    assert!(error.to_string().contains("more than 256 classes"));
}

#[test]
fn every_household_of_a_reference_town_needs_something_that_a_good_fills() {
    for checked_in in CHECKED_IN {
        let town = Town::new(checked_in);
        let filled = town.fill(1).unwrap();
        let population = &filled.populated.population;
        let rules = NeedRules::read(&town.ruleset);
        let mut needs = Vec::new();
        for household in population.households().table().iter() {
            let row = population.households().table().get(household).unwrap();
            let mut people = population.members(household).map(|(_, person)| person);
            let head = people.next().unwrap();
            let statuses = head.statuses;
            let people = std::iter::once(head).chain(people);
            rules.of_household(row.standing, &statuses, people, 0, &mut needs);
            assert!(!needs.is_empty(), "{:?}", row.standing);
            assert!(needs.iter().all(|need| !need.goods.is_empty()));
        }
    }
}

#[test]
fn a_run_does_not_start_with_a_ruleset_that_a_snapshot_does_not_take() {
    let mut town = Town::named("high-medieval-france");
    let most = usize::try_from(RULESET_LIMIT).unwrap();
    town.ruleset.manifest.name = Text::new(&"a".repeat(most)).unwrap();
    assert_eq!(town.fill(1).err(), Some(PopulateError::RulesetTooLarge));
}
