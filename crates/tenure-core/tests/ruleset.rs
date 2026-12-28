//! Loading a ruleset directory, and the JSON Schema of the format checked in at
//! `schema/ruleset-v1.json`.
//!
//! Run with `TENURE_UPDATE_FIXTURES=1` to rewrite the schema from the current types.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use tenure_core::document::Id;
use tenure_core::fixed::{Money, Price, Quantity};
use tenure_core::ruleset::actors::{
    Authorisation, ChargeAmount, Defaulted, Filling, Joint, Kept, Key, Members, OfficeTerm,
    Purpose, SurplusStep,
};
use tenure_core::ruleset::calendar::{Anchor, DateExpr, Ordinal, days_from_julian};
use tenure_core::ruleset::credit::{
    ActPrompt, Borrower, DefaultAfter, DefaultStep, DeficitStep, ForcedTake, Lender, LoanCap,
    LoanCharge, LoanLimit, LoanReach, LoanTerm, ObligationKind, Offer, RecourseStep,
    RecourseThreshold, RemissionClass, Repayment, ShipmentLoss,
};
use tenure_core::ruleset::exemption::Exempted;
use tenure_core::ruleset::goods::{Act, Others, Unit};
use tenure_core::ruleset::holdings::{
    Adoptee, AssessmentDenomination, Bearer, Children, Debts, Floor, HolderKind, Minority, NoHeir,
    ObjectKind, Occasion, OneHeir, Passing, Portioned, PriceRule, Provided, Refusal, Regrant,
    State, Superior, Survey, Surveys, TenureTerm,
};
use tenure_core::ruleset::levies::{
    Answers, Assessors, BoundUser, CarriageBearer, Collection, Community, CompulsionDirection,
    CompulsionPeriod, CompulsoryParty, CompulsoryPrice, CompulsoryQuantity, DistributionForm,
    DueAmount, EventPayer, EventRate, FarmDebt, GiftAmount, GiftKind, GiftOccasion, GiftRecipient,
    GiftUse, Given, Gives, HeirKin, LeakSource, LevyBase, LevyEvent, LevyOccasion, LevyPayee,
    LevyPayer, LiableResidence, MonopolyChannel, MonopolySupply, Opening, Per, Remission,
    RemittanceAmount, RemittanceParty, RemittanceRemedy, SaleKind, StandingOf, StandsFor,
    TollPoint, Vacancy,
};
use tenure_core::ruleset::markets::{
    Attachment, BoundKind, Carrier, Channel, Destination, Hours, Load, OutsidePrice, Owner,
    Passage, Purchase, Release, Rule, Serve,
};
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::production::{Amount, Course, Take, Venue};
use tenure_core::ruleset::settlements::{
    AfterHazard, Agent, Allotment, Change, Effect, FoundingLand, Gain, Grantee, HomeSite, Keeper,
    KeptBy, LabourSupply, Loss, LotUnit, Outlay, Part, PlayerRole, Response, RuleScope, Separation,
    Settlers, Site, StandingScope, Starter, WaterAllotment, WaterRole, WorkForm, WorkUnit,
};
use tenure_core::ruleset::society::{
    Access, Birth, Class, Entry, GradeBy, Payee, Power, Prompt, Service, Sex, Surplus, Want,
};
use tenure_core::ruleset::switch::TriggerCondition;
use tenure_core::ruleset::work::{
    Admission, AdvanceRecipient, Claim, Defaulting, DuringService, Funding, Keep, LabourAmount,
    LabourBase, LabourUse, Length, Lodging, Period, Places, PostNumber, Residence, RuralClaim,
    Schedule, Source, Stay, Workplace,
};
use tenure_core::ruleset::{LoadError, Ruleset, schema_text};

fn manifest_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn a_ruleset_that_is_written_out_loads_as_it_was() {
    for directory in [
        "tests/fixtures/ruleset",
        "../../rulesets/high-medieval-france",
        "../../rulesets/imperial-rome",
    ] {
        let ruleset = Ruleset::read_dir(&manifest_dir().join(directory)).unwrap();
        let files = ruleset.files();
        let loaded = Ruleset::from_files(files.clone()).unwrap();
        assert!(loaded == ruleset, "{directory}");
        assert!(loaded.files() == files, "{directory}");
    }
}

#[test]
fn historical_rulesets_declare_their_tileset_works() {
    // Keep these lists in step with docs/rulesets/building-types.md.
    let france: &[(&str, &[&str])] = &[
        (
            "building",
            &[
                "house",
                "small-house",
                "great-house",
                "lodging-house",
                "cottage",
                "farmhouse",
                "barn",
                "granary",
                "bakehouse",
                "mill",
                "market-hall",
                "parish-church",
                "religious-house",
                "hospital",
                "town-hall",
                "press-house",
                "cathedral",
                "college",
                "castle",
                "palace",
            ],
        ),
        ("ground", &["cemetery", "market-place"]),
        ("fortification", &["town-wall", "tower", "gate"]),
        ("segment", &["bridge", "paving"]),
        ("water", &["well", "public-well", "fountain", "aqueduct"]),
        ("leg", &["quay"]),
    ];

    let rome: &[(&str, &[&str])] = &[
        (
            "building",
            &[
                "domus",
                "house",
                "insula",
                "lodging-house",
                "market-hall",
                "temple",
                "basilica",
                "town-hall",
                "guild-hall",
                "baths",
                "palaestra",
                "theatre",
                "amphitheatre",
                "portico",
                "shrine",
                "tomb",
                "latrine",
                "farmhouse",
                "villa",
                "warehouse",
                "road-station",
                "barracks",
                "fort",
                "palace",
            ],
        ),
        ("ground", &["market-place"]),
        (
            "fortification",
            &[
                "town-wall",
                "tower",
                "gate",
                "imperial-tower",
                "imperial-gate",
            ],
        ),
        (
            "segment",
            &[
                "paving",
                "sewer",
                "bridge",
                "imperial-sewer",
                "imperial-bridge",
            ],
        ),
        (
            "water",
            &[
                "well",
                "public-well",
                "fountain",
                "water-tower",
                "distribution-tank",
                "aqueduct",
                "imperial-aqueduct",
                "imperial-tank",
                "street-basin",
                "harbour",
                "imperial-harbour",
            ],
        ),
        ("leg", &["quay", "imperial-quay"]),
    ];

    let root = manifest_dir().join("../../rulesets");
    for (directory, name, works) in [
        ("high-medieval-france", "High Medieval France", france),
        ("imperial-rome", "Imperial Rome", rome),
    ] {
        let ruleset = Ruleset::read_dir(&root.join(directory))
            .unwrap_or_else(|error| panic!("{directory}: {error}"));
        assert_eq!(ruleset.manifest.name.as_str(), name);
        for &(expected_form, ids) in works {
            for id in ids {
                let work = ruleset
                    .mechanisms
                    .settlements
                    .works
                    .get(id)
                    .unwrap_or_else(|| panic!("{directory}: missing work {id}"));
                let form = match work.form {
                    WorkForm::Building(_) => "building",
                    WorkForm::Ground { .. } => "ground",
                    WorkForm::Segment {} => "segment",
                    WorkForm::Leg {} => "leg",
                    WorkForm::Fortification {} => "fortification",
                    WorkForm::Water {} => "water",
                    WorkForm::Point {} => "point",
                };
                assert_eq!(form, expected_form, "{directory}: {id}");
            }
        }
    }
}

#[test]
fn rome_vital_rates_match_the_sketch_ranges() {
    use tenure_core::ruleset::population::disease::{Exposure, Occurrence};

    /// The shares of a place's people on a river's flood plain, near a marsh and drawing fouled
    /// water.
    struct Exposed {
        flood_plain: f64,
        marsh: f64,
        fouled_water: f64,
    }

    let path = manifest_dir().join("../../rulesets/imperial-rome");
    let ruleset = Ruleset::read_dir(&path).unwrap();
    let population = &ruleset.mechanisms.population;
    let rates = &population.vital_rates;
    let factors = &rates.mortality_factors;
    let rome_factor = factors
        .settlement_kinds
        .iter()
        .find(|entry| entry.settlement_kind.as_str() == "rome")
        .map(|entry| f64::from(entry.factor.get()) / 1000.0)
        .unwrap();
    let month_factors: Vec<f64> = (1..=12)
        .map(|month| {
            factors
                .months
                .iter()
                .find(|entry| entry.month.get() == month)
                .map_or(1.0, |entry| f64::from(entry.factor.get()) / 1000.0)
        })
        .collect();
    let year_factor = month_factors.iter().sum::<f64>() / 12.0;

    // The yearly chance of death from the endemic diseases, averaged over a place's people.
    let endemic = |exposed: &Exposed| {
        let mut chance = 0.0;
        for disease in &population.diseases {
            let Occurrence::Endemic {
                seasons,
                case_fatality,
            } = &disease.occurrence
            else {
                continue;
            };
            for season in seasons {
                assert_eq!(season.season.as_str(), "sickly-season");
                let Exposure::Field { field, bands, .. } = &season.exposure else {
                    panic!("expected a field-based hazard for {}", disease.id);
                };
                let shares = match field.as_str() {
                    "standing-water" => vec![exposed.flood_plain, exposed.marsh],
                    "contamination" => vec![exposed.fouled_water],
                    other => panic!("unexpected field {other}"),
                };
                assert_eq!(bands.len(), shares.len());
                for (band, share) in bands.iter().zip(shares) {
                    let sick = f64::from(band.factor.get()) / 1_000_000.0;
                    chance += share * sick * f64::from(case_fatality.get()) / 1000.0;
                }
            }
        }
        chance
    };
    // The yearly chance of death in an epidemic at an age, averaged over the years.
    let epidemic = |age: u32| {
        let mut chance = 0.0;
        for disease in &population.diseases {
            if let Occurrence::Epidemic { entry, course, .. } = &disease.occurrence {
                let outbreak = f64::from(entry.yearly_chance.as_ref().unwrap().get()) / 1000.0;
                let band = course.ages.iter().rfind(|band| band.age.get() <= age);
                chance += outbreak * f64::from(band.unwrap().deaths.get()) / 1000.0;
            }
        }
        chance
    };
    let births_at = |age: u32| {
        let band = rates.fertility.bands.iter().rfind(|b| b.age.get() <= age);
        if age < rates.marriage.age.female.get() {
            0.0
        } else {
            band.map_or(0.0, |band| f64::from(band.births.get()) / 1000.0)
        }
    };

    // Life expectancy, daughters per newborn girl, and deaths from the life table and from
    // epidemics per newborn, for one sex.
    let life_table = |female: bool, settlement_factor: f64, endemic: f64| {
        let mut survival = 1.0;
        let (mut person_years, mut daughters) = (0.0, 0.0);
        let (mut baseline_deaths, mut epidemic_deaths) = (0.0, 0.0);
        for age in 0..150 {
            let mortality = rates.mortality.iter().rfind(|b| b.age.get() <= age);
            let deaths = &mortality.unwrap().deaths;
            let deaths = if female { &deaths.female } else { &deaths.male };
            let factor = settlement_factor * year_factor;
            let baseline = (f64::from(deaths.get()) * factor / 1000.0).min(1.0);
            let births = if female { births_at(age) } else { 0.0 };
            let childbirth = births * f64::from(rates.childbirth.get()) / 1000.0;
            let next_survival = survival
                * (1.0 - baseline)
                * (1.0 - childbirth)
                * (1.0 - endemic)
                * (1.0 - epidemic(age));
            let midyear_survival = (survival + next_survival) / 2.0;
            person_years += midyear_survival;
            daughters += midyear_survival * births / 2.0;
            baseline_deaths += survival * baseline;
            epidemic_deaths += survival * epidemic(age);
            survival = next_survival;
        }
        (person_years, daughters, baseline_deaths, epidemic_deaths)
    };

    let town = endemic(&Exposed {
        flood_plain: 0.1,
        marsh: 0.0,
        fouled_water: 0.2,
    });
    let rome = endemic(&Exposed {
        flood_plain: 0.3,
        marsh: 0.1,
        fouled_water: 0.2,
    });
    for female in [true, false] {
        let (town_years, town_daughters, ..) = life_table(female, 1.0, town);
        let (rome_years, rome_daughters, ..) = life_table(female, rome_factor, rome);
        assert!((25.25..25.75).contains(&town_years), "{town_years}");
        assert!((22.25..22.75).contains(&rome_years), "{rome_years}");
        if female {
            assert!(town_daughters >= 1.0, "{town_daughters}");
            assert!(rome_daughters < 1.0, "{rome_daughters}");
        }
    }

    let fertility: f64 = (0..150).map(births_at).sum();
    assert!((5.0..=6.0).contains(&fertility), "{fertility}");

    // Deaths at Rome from August to October, against the year's average. The epidemic's autumn,
    // September to November, has two of its three months in that season.
    let (years, _, baseline, epidemics) = life_table(false, rome_factor, rome);
    let endemic_deaths = rome * years;
    let late_summer = month_factors[7..10].iter().sum::<f64>() / (12.0 * year_factor);
    let in_season = baseline * late_summer + endemic_deaths + epidemics * 2.0 / 3.0;
    let peak = 4.0 * in_season / (baseline + endemic_deaths + epidemics);
    assert!((1.45..1.55).contains(&peak), "{peak}");
}

#[test]
fn france_vital_rates_match_the_sketch_ranges() {
    use tenure_core::ruleset::population::disease::{Exposure, Occurrence};
    use tenure_core::ruleset::population::{FactorBand, FieldLocation};

    let path = manifest_dir().join("../../rulesets/high-medieval-france");
    let ruleset = Ruleset::read_dir(&path).unwrap();
    let population = &ruleset.mechanisms.population;
    let rates = &population.vital_rates;
    let factors = &rates.mortality_factors;

    // Approximate a year with equal-length months, moderate hunger in July and a
    // water draw at 40 filth units (both endemic diseases, below severe dysentery
    // exposure). Treat the seasonal endemic risks as independent annual risks.
    let band_factor = |bands: &[FactorBand], exposure, default| {
        bands
            .iter()
            .rfind(|band| band.at_least.get() <= exposure)
            .map_or(default, |band| f64::from(band.factor.get()))
    };
    let hunger = band_factor(&factors.hunger.as_ref().unwrap().bands, 5000, 1000.0) / 1000.0;
    let seasonal = (1..=12)
        .map(|month| {
            let factor = factors
                .months
                .iter()
                .find(|entry| entry.month.get() == month && entry.region.is_none())
                .map_or(1.0, |entry| f64::from(entry.factor.get()) / 1000.0);
            factor * if month == 7 { hunger } else { 1.0 }
        })
        .sum::<f64>()
        / 12.0;
    let water_filth = 40;
    let filth = factors
        .fields
        .iter()
        .find(|entry| entry.field.as_str() == "filth" && entry.at == FieldLocation::Water)
        .unwrap();
    let filth_factor = band_factor(&filth.bands, water_filth, 1000.0) / 1000.0;
    let endemic_survival = population
        .diseases
        .iter()
        .filter_map(|disease| match &disease.occurrence {
            Occurrence::Endemic {
                seasons,
                case_fatality,
            } => Some(seasons.iter().map(move |season| {
                let Exposure::Field { field, at, bands } = &season.exposure else {
                    panic!("expected a field-based endemic hazard for {}", disease.id);
                };
                assert_eq!(field.as_str(), "filth");
                assert_eq!(*at, FieldLocation::Water);
                let incidence = band_factor(bands, water_filth, 0.0) / 1_000_000.0;
                1.0 - incidence * f64::from(case_fatality.get()) / 1000.0
            })),
            _ => None,
        })
        .flatten()
        .product::<f64>();

    let life_table = |female, mortality_factor| {
        let mut survival = 1.0;
        let mut person_years = 0.0;
        let mut survival_at_fifteen = 0.0;
        let mut survival_at_twenty = 0.0;
        let mut person_years_before_twenty = 0.0;
        for age in 0..150 {
            if age == 15 {
                survival_at_fifteen = survival;
            }
            if age == 20 {
                survival_at_twenty = survival;
                person_years_before_twenty = person_years;
            }
            let band = rates
                .mortality
                .iter()
                .rfind(|band| band.age.get() <= age)
                .unwrap();
            let deaths = if female {
                band.deaths.female.get()
            } else {
                band.deaths.male.get()
            };
            let annual_mortality = f64::min(f64::from(deaths) * mortality_factor / 1000.0, 1.0);
            let next_survival = survival * (1.0 - annual_mortality) * endemic_survival;
            person_years += (survival + next_survival) / 2.0;
            survival = next_survival;
        }
        let adult_expectancy = (person_years - person_years_before_twenty) / survival_at_twenty;
        (person_years, survival_at_fifteen, adult_expectancy)
    };
    for kind in ["bourg", "large-city"] {
        let town = factors
            .settlement_kinds
            .iter()
            .find(|entry| entry.settlement_kind.as_str() == kind)
            .unwrap();
        let mortality_factor = seasonal * filth_factor * f64::from(town.factor.get()) / 1000.0;
        for female in [true, false] {
            let (at_birth, survival_at_fifteen, at_twenty) = life_table(female, mortality_factor);
            assert!((25.0..=35.0).contains(&at_birth), "{kind}: {at_birth}");
            assert!(
                (0.50..=0.60).contains(&survival_at_fifteen),
                "{kind}: {survival_at_fifteen}"
            );
            assert!((25.0..=30.0).contains(&at_twenty), "{kind}: {at_twenty}");
        }
    }

    let fertility = &rates.fertility.bands;
    let default_marriage = rates.marriage.age.female.get();
    let rural_marriages = rates.marriage.ages.iter().map(|row| row.age.female.get());
    for marriage_age in std::iter::once(default_marriage).chain(rural_marriages) {
        let births: u32 = (marriage_age..45)
            .filter_map(|age| fertility.iter().rfind(|band| band.age.get() <= age))
            .map(|band| band.births.get())
            .sum();
        assert!((4500..=6000).contains(&births));
    }
}

/// The historical rulesets, each with the occupations that only men follow.
fn historical_rulesets() -> [(Ruleset, &'static [&'static str]); 2] {
    let read = |directory: &str| {
        Ruleset::read_dir(&manifest_dir().join("../../rulesets").join(directory)).unwrap()
    };
    [
        (
            read("high-medieval-france"),
            &[
                "priest",
                "ploughman",
                "demesne-carter",
                "shepherd",
                "sergeant",
                "watchman",
                "castellan",
                "student",
            ],
        ),
        (
            read("imperial-rome"),
            &["banker", "soldier", "watchman", "water-worker"],
        ),
    ]
}

/// The marks of a historical ruleset on a day, all of them taken to apply.
fn marks_on(ruleset: &Ruleset, day: i64) -> BTreeSet<&str> {
    let mechanisms = &ruleset.mechanisms;
    let crops = &mechanisms.production.crops;
    let marks = mechanisms.time.calendar.marks_on(crops, day, |_| true);
    marks.unwrap().iter().map(|mark| mark.id.as_str()).collect()
}

#[test]
fn historical_marks_fall_on_known_days() {
    let [(france, _), (rome, _)] = historical_rulesets();
    // Easter was on 27 March in 1250, by the calendar of the day.
    let easter = days_from_julian(1250, 3, 27);
    let has = |day, mark: &str| marks_on(&france, day).contains(mark);
    assert!(has(easter, "easter") && has(easter, "sunday"));
    assert!(!has(easter, "lent") && has(easter - 1, "lent"));
    assert!(has(easter - 46, "lent") && !has(easter - 47, "lent"));
    // The ember days are the Wednesday, Friday and Saturday after the first Sunday of Lent.
    assert!(has(easter - 39, "ember-lent-wednesday"));
    assert!(has(easter - 37, "ember-lent-friday") && has(easter - 37, "friday"));
    assert!(has(easter - 36, "ember-lent-saturday") && has(easter - 36, "market-day"));
    assert!(has(easter + 39, "ascension") && has(easter + 38, "ascension-eve"));

    // Every mark of a ruleset is worked out on every day, and falls on some day if it is not a
    // slot that the ruleset leaves empty.
    for ruleset in [&france, &rome] {
        let days = easter..easter + 4 * 366;
        let seen: BTreeSet<&str> = days.flat_map(|day| marks_on(ruleset, day)).collect();
        for mark in ruleset.mechanisms.time.calendar.marks.iter() {
            let empty = matches!(mark.date, DateExpr::Slot { default: None });
            assert_eq!(seen.contains(mark.id.as_str()), !empty, "{}", mark.id);
        }
    }
}

#[test]
fn rome_pays_for_the_upkeep_of_every_kind_of_work_a_town_holds() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("../../rulesets/imperial-rome")).unwrap();
    let actors = &ruleset.mechanisms.actors.actors;
    let settlements = &ruleset.mechanisms.settlements;
    let pays = |actor_kind: &str, fund: Option<&str>, work: &str| {
        let funds = &actors.get(actor_kind).unwrap().funds;
        funds
            .iter()
            .filter(|row| fund.is_none_or(|fund| row.id.as_str() == fund))
            .flat_map(|row| row.charges.iter())
            .any(|charge| {
                matches!(&charge.purpose, Purpose::Upkeep { work: kept } if kept.as_str() == work)
            })
    };

    for work in settlements
        .works
        .iter()
        .filter(|work| work.upkeep.is_some())
    {
        let id = work.id.as_str();
        let paid = match &work.keeper {
            Keeper::Fund {
                actor_kind, fund, ..
            } => pays(actor_kind.as_str(), Some(fund.as_str()), id),
            Keeper::Frontage {} => true,
            Keeper::Holder {} => match id {
                "temple" | "market-hall" | "basilica" | "town-hall" | "baths" | "palaestra"
                | "theatre" | "amphitheatre" | "portico" | "shrine" | "latrine" | "warehouse"
                | "market-place" => pays("municipality", None, id),
                "guild-hall" => pays("augustales", None, id),
                // A household holds these, and pays from its own money.
                "domus" | "house" | "insula" | "lodging-house" | "tomb" | "farmhouse" | "villa"
                | "well" => true,
                // The state holds these, not the town.
                "road-station" | "barracks" | "fort" | "palace" => true,
                _ => panic!("{id}: state who holds works of the kind"),
            },
            keeper => panic!("{id}: {keeper:?} is not a keeper of the ruleset's works"),
        };
        assert!(paid, "{id}: no fund pays for its upkeep");
    }

    // Nobody holds a street, so a well there is of a kind that a fund keeps.
    let water = settlements.water.as_ref().unwrap();
    let kept_well = water.kinds.iter().any(|kind| {
        matches!(kind.role, WaterRole::Source { well: true, .. })
            && settlements
                .works
                .get(kind.id.as_str())
                .is_some_and(|work| matches!(work.keeper, Keeper::Fund { .. }))
    });
    assert!(kept_well, "no fund keeps the wells in the streets");
}

/// Whether something makes a good: a recipe that has a place to be worked in, a crop, a herd or an
/// outside market that sells it. `open` tells which kinds of establishment count as places.
fn supplied_by(ruleset: &Ruleset, good: &Id, open: impl Fn(&Id) -> bool) -> bool {
    let mechanisms = &ruleset.mechanisms;
    let production = &mechanisms.production;
    let land_kinds = &production.land_use.as_ref().unwrap().kinds;
    let worked = |venue: &Venue| match venue {
        Venue::Household {} | Venue::RuralUnit {} => true,
        Venue::Establishment { establishment_kind } => open(establishment_kind),
        Venue::Site { site_kind, .. } => land_kinds
            .iter()
            .filter_map(|kind| kind.site.as_ref())
            .any(|site| site.site_kind == *site_kind),
    };
    let recipes = production.recipes.iter();
    let made = recipes
        .filter(|recipe| worked(&recipe.venue))
        .flat_map(|recipe| &recipe.outputs);
    let grown = production.crops.iter().flat_map(|crop| &crop.outputs);
    let bred = production.herds.iter().flat_map(|herd| &herd.outputs);
    made.chain(grown)
        .chain(bred)
        .any(|output| output.good == *good)
        || mechanisms
            .markets
            .outside_markets
            .iter()
            .flat_map(|market| &market.goods)
            .any(|row| row.good == *good && row.sells.is_some())
}

/// Whether something makes a good, counting every kind of establishment that a building may house.
fn supplied(ruleset: &Ruleset, good: &Id) -> bool {
    supplied_by(ruleset, good, |kind| {
        let mut works = ruleset.mechanisms.settlements.works.iter();
        works.any(|work| work.establishments().contains(kind))
    })
}

#[test]
fn historical_rulesets_supply_the_goods_that_upkeep_needs() {
    for (ruleset, _) in historical_rulesets() {
        for work in &ruleset.mechanisms.settlements.works {
            let goods = match &work.upkeep {
                None => continue,
                Some(Outlay::Fixed { goods, .. }) => goods,
                Some(Outlay::Share { .. }) => &work.cost.goods,
            };
            for input in goods {
                assert!(
                    supplied(&ruleset, &input.good),
                    "{}: nothing supplies {} for the upkeep of {}",
                    ruleset.manifest.name.as_str(),
                    input.good,
                    work.id
                );
            }
        }
    }
}

#[test]
fn historical_stock_rules_keep_the_inputs_of_the_owners_recipes() {
    for (ruleset, _) in historical_rulesets() {
        let mechanisms = &ruleset.mechanisms;
        let rules = mechanisms.markets.stockholding.iter();
        for rule in rules.flat_map(|stockholding| stockholding.rules.iter()) {
            let need = rule.need.as_ref();
            let need = need.map(|need| mechanisms.goods.needs.get(need.as_str()).unwrap());
            let members = need.iter().flat_map(|need| &need.members);
            let mut held = members.map(|member| &member.good).chain(&rule.good);
            // A rural unit's recipes include those that its households work.
            let worked = mechanisms.production.recipes.iter().filter(|recipe| {
                match (&rule.owner, &recipe.venue) {
                    (
                        Owner::Establishment { establishment_kind },
                        Venue::Establishment {
                            establishment_kind: kind,
                        },
                    ) => establishment_kind == kind,
                    (Owner::RuralUnit {}, Venue::Household {} | Venue::RuralUnit {}) => true,
                    _ => false,
                }
            });
            let inputs: BTreeSet<&Id> = worked
                .flat_map(|recipe| recipe.inputs.iter().map(|input| &input.good))
                .collect();
            let keeps = rule.keep.as_ref().is_some_and(|keep| keep.consumption);
            let uses = held.any(|good| inputs.contains(good));
            assert!(keeps || !uses, "{} sells the inputs of recipes", rule.id);
        }
    }
}

#[test]
fn a_roman_councillor_who_becomes_an_equestrian_keeps_his_seat() {
    let [_, (ruleset, _)] = historical_rulesets();
    let statuses = &ruleset.mechanisms.society.statuses;
    let Some(Access::Closed(closed)) = &statuses.get("equestrian").unwrap().offices else {
        panic!("some offices are closed to equestrians");
    };
    assert!(closed.iter().all(|office| office.as_str() != "councillor"));
}

/// An equestrian who loses his census is still a decurion while he meets the council's, so a
/// councillor among them keeps his seat. Neither order passes to children, who are in no order.
#[test]
fn a_roman_equestrian_steps_down_by_the_census_he_still_meets() {
    let [_, (ruleset, _)] = historical_rulesets();
    let society = &ruleset.mechanisms.society;
    let orders_after = |wealth: i64| -> Vec<&str> {
        let transitions = society.transitions.iter();
        let losses = transitions.filter(|transition| {
            let bounds = transition.wealth.as_ref();
            let least = bounds.and_then(|bounds| bounds.at_least.as_ref());
            transition.from.as_str() == "equestrian"
                && matches!(&transition.prompt, Prompt::WealthLost { below } if wealth < below.get().0)
                && least.is_none_or(|least| wealth >= least.get().0)
        });
        losses.map(|transition| transition.to.as_str()).collect()
    };
    // The censuses are of 400,000 and 100,000 HS, of 400 base units each.
    assert!(orders_after(160_000_000).is_empty());
    assert_eq!(orders_after(159_999_999), ["decurion"]);
    assert_eq!(orders_after(40_000_000), ["decurion"]);
    assert_eq!(orders_after(39_999_999), ["no-order"]);

    for order in ["equestrian", "decurion"] {
        assert!(!society.statuses.get(order).unwrap().passes_to_children);
    }
    let orders = society.dimensions.get("order").unwrap();
    assert_eq!(orders.default.as_str(), "no-order");
}

/// Every good of Rome that is stocked has a source and a use, except those listed here.
#[test]
fn rome_has_a_source_and_a_use_for_every_good() {
    let [_, (ruleset, _)] = historical_rulesets();
    let mechanisms = &ruleset.mechanisms;
    let goods = &mechanisms.goods;
    let mut used: BTreeSet<&Id> = BTreeSet::new();
    for recipe in &mechanisms.production.recipes {
        used.extend(recipe.inputs.iter().map(|input| &input.good));
    }
    for class in &mechanisms.society.classes {
        for rung in class.ladder.iter().flat_map(|ladder| ladder.rungs.iter()) {
            if let Want::Good { good, .. } = &rung.want {
                used.insert(good);
            }
        }
    }
    for need in &goods.needs {
        used.extend(need.members.iter().map(|member| &member.good));
    }
    for work in &mechanisms.settlements.works {
        used.extend(work.goods().map(|input| &input.good));
    }
    let outside = mechanisms.markets.outside_markets.iter();
    for row in outside.flat_map(|market| &market.goods) {
        if row.buys.is_some() {
            used.insert(&row.good);
        }
    }

    let stocked = || goods.goods.iter().filter(|good| good.flow.is_none());
    let unsupplied: Vec<_> = stocked()
        .filter(|good| !supplied(&ruleset, &good.id))
        .map(|good| good.id.as_str())
        .collect();
    // No kind of land has a fishery, and nothing gathers fruit, keeps bees or breeds draught
    // animals.
    assert_eq!(
        unsupplied,
        [
            "fresh-fish",
            "dried-fruit-and-nuts",
            "honey",
            "mules-and-donkeys"
        ]
    );
    let unused: Vec<_> = stocked()
        .filter(|good| !good.capital && !used.contains(&good.id))
        .map(|good| good.id.as_str())
        .collect();
    // No need or recipe takes the sweetener or the condiment.
    assert_eq!(unused, ["honey", "fish-sauce"]);
}

/// Every kind of establishment of Rome has a recipe, except those that sell a service, and a
/// building that may house it.
#[test]
fn rome_has_a_recipe_and_a_building_for_every_kind_of_establishment() {
    let [_, (ruleset, _)] = historical_rulesets();
    let mechanisms = &ruleset.mechanisms;
    let mut idle = Vec::new();
    for kind in &mechanisms.work.establishments {
        let mut works = mechanisms.settlements.works.iter();
        assert!(
            works.any(|work| work.establishments().contains(&kind.id)),
            "no building houses {}",
            kind.id
        );
        let mut recipes = mechanisms.production.recipes.iter();
        if !recipes.any(|recipe| {
            matches!(&recipe.venue, Venue::Establishment { establishment_kind }
                if *establishment_kind == kind.id)
        }) {
            idle.push(kind.id.as_str());
        }
    }
    // The yard is paid for the works it contracts for, the shops resell grain and salt, the bank
    // lends, one office farms taxes and the other hands out the dole.
    let services = [
        "builders-yard",
        "grain-shop",
        "salt-shop",
        "bank",
        "tax-office",
        "grain-office",
    ];
    assert_eq!(idle, services);
}

/// At the reference prices and the reference town's skilled wage, what each recipe of an
/// establishment of Rome makes is worth at least its inputs and labour, and no outside market sells
/// it for less than they cost.
#[test]
fn rome_recipes_cover_their_inputs_and_labour() {
    let [_, (ruleset, _)] = historical_rulesets();
    let mechanisms = &ruleset.mechanisms;
    let goods = &mechanisms.goods.goods;
    let value = |amounts: &[Amount]| -> i64 {
        let priced = amounts.iter().filter_map(|amount| {
            let good = goods.get(amount.good.as_str()).unwrap();
            let mut prices = mechanisms.markets.prices.iter();
            // A flow good is not bought.
            let price = prices.find(|price| price.good == amount.good)?;
            let price = price.reference.to_price(good.unit.is_counted()).unwrap();
            Some(price.cost(amount.quantity.get()).0)
        });
        priced.sum()
    };
    for recipe in &mechanisms.production.recipes {
        if !matches!(recipe.venue, Venue::Establishment { .. }) {
            continue;
        }
        let labour = recipe.labour.iter().map(|labour| {
            let occupation = labour.occupation.as_ref().unwrap();
            let mut terms = mechanisms.work.terms_of_hire.iter();
            let by_day = terms
                .find(|term| {
                    term.occupation == *occupation && matches!(term.period, Period::Day { .. })
                })
                .unwrap();
            let rates = &by_day.pay.as_ref().unwrap().rates;
            rates.last().unwrap().amount.get() * i64::from(labour.minutes.get()) / 480
        });
        let cost = value(&recipe.inputs) + labour.sum::<i64>();
        let made = value(&recipe.outputs);
        assert!(made >= cost, "{}: {made} for {cost}", recipe.id);

        // A recipe that lacks an input makes nothing for an import to undercut.
        let mut inputs = recipe.inputs.iter().map(|input| &input.good);
        let workable = inputs.all(|good| {
            goods.get(good.as_str()).unwrap().flow.is_some() || supplied(&ruleset, good)
        });
        if !workable {
            continue;
        }
        for output in &recipe.outputs {
            let counted = goods.get(output.good.as_str()).unwrap().unit.is_counted();
            let outside = mechanisms.markets.outside_markets.iter();
            for row in outside.flat_map(|market| &market.goods) {
                let Some(offer) = row.sells.as_ref().filter(|_| row.good == output.good) else {
                    continue;
                };
                let OutsidePrice::Fixed { price } = &offer.price else {
                    panic!("{}: compare the outside price with the cost", row.good);
                };
                let import = price
                    .to_price(counted)
                    .unwrap()
                    .cost(output.quantity.get())
                    .0;
                let import = import + made - value(std::slice::from_ref(output));
                assert!(
                    import >= cost,
                    "{}: {} costs {cost} to make and {import} to import",
                    recipe.id,
                    output.good
                );
            }
        }
    }
}

/// Every kind of establishment that a town of Rome's ruleset may have can get its inputs, without
/// any other kind that the town may lack: from the land, from outside, from itself or from a kind
/// that every such town has.
#[test]
fn rome_priors_allow_no_trade_without_a_supplier() {
    let [_, (ruleset, _)] = historical_rulesets();
    let mechanisms = &ruleset.mechanisms;
    let mut trades = 0;
    let priors = mechanisms.generation.priors.iter();
    for counts in priors.filter_map(|prior| prior.per_thousand_residents.as_ref()) {
        for trade in &counts.establishments {
            if trade.count.most.get() == 0 {
                continue;
            }
            trades += 1;
            let present = |kind: &Id| {
                let row = counts.establishments.get(kind.as_str());
                *kind == trade.id || row.is_some_and(|row| row.count.least.get() > 0)
            };
            let recipes = mechanisms.production.recipes.iter().filter(|recipe| {
                matches!(&recipe.venue, Venue::Establishment { establishment_kind }
                    if *establishment_kind == trade.id)
            });
            for input in recipes.flat_map(|recipe| &recipe.inputs) {
                let good = mechanisms.goods.goods.get(input.good.as_str()).unwrap();
                assert!(
                    good.flow.is_some() || supplied_by(&ruleset, &good.id, present),
                    "a town may have a {} and nothing that supplies {}",
                    trade.id,
                    good.id
                );
            }
        }
    }
    assert!(trades > 0, "no prior gives a trade");
}

/// The heads of every class that an occupation can define have shares of occupations, and those of
/// no other class do. Each share says where it comes from.
#[test]
fn historical_rulesets_divide_the_heads_of_a_class_among_occupations() {
    let expected: [&[&str]; 2] = [&["bourg", "large-city"], &["other-settlement"]];
    for ((ruleset, _), expected) in historical_rulesets().into_iter().zip(expected) {
        let mechanisms = &ruleset.mechanisms;
        let classes = mechanisms.society.classes.iter();
        let classes = classes.filter(|class| {
            let mut tests = class.tests.iter();
            tests.any(|test| !test.occupations.is_empty())
        });
        let classes: Vec<&Id> = classes.map(|class| &class.id).collect();
        let mut kinds = Vec::new();
        for prior in &mechanisms.generation.priors {
            let Some(people) = &prior.people else {
                continue;
            };
            if people.occupations.is_empty() {
                continue;
            }
            assert!(prior.location.is_none());
            kinds.push(prior.settlement_kind.as_str());
            let given: Vec<&Id> = people.occupations.iter().map(|class| &class.id).collect();
            assert_eq!(given, classes, "{}", prior.settlement_kind);
            for class in &people.occupations {
                for row in &class.shares {
                    let note = row.share.note.as_ref().map_or("", |note| note.as_str());
                    let placeholder = note.starts_with("Placeholder: ");
                    assert!(
                        placeholder != note.starts_with("Worked out from ")
                            && placeholder == row.share.source.is_none(),
                        "{}: {}: {note}",
                        class.id,
                        row.id
                    );
                }
            }
        }
        assert_eq!(kinds, expected);
    }
}

#[test]
fn historical_armed_service_and_mens_occupations_admit_only_men() {
    let only_men = |groups: &[Id]| groups.len() == 1 && groups[0].as_str() == "man";
    for (ruleset, mens_occupations) in historical_rulesets() {
        let work = &ruleset.mechanisms.work;
        let groups: Vec<_> = work
            .labour_groups
            .iter()
            .map(|group| (group.id.as_str(), group.sex))
            .collect();
        assert_eq!(
            groups,
            [("man", Some(Sex::Male)), ("woman", Some(Sex::Female))]
        );
        for occupation in &work.occupations {
            let mens = mens_occupations.contains(&occupation.id.as_str());
            assert_eq!(only_men(&occupation.groups), mens, "{}", occupation.id);
        }
        for obligation in &work.labour_obligations {
            if obligation.use_ == (LabourUse::ArmedService {}) {
                for (_, group) in obligation.terms.as_ref().unwrap().labour_groups() {
                    assert_eq!(group.as_str(), "man", "{}", obligation.id);
                }
            }
        }
        for campaign in &ruleset.mechanisms.settlements.campaigns {
            for service in &campaign.service {
                let group = service.group.as_ref().map(Id::as_str);
                assert_eq!(group, Some("man"), "{}", campaign.id);
            }
        }
        for kind in &work.institutional_households {
            let recruits = kind
                .admission
                .iter()
                .any(|admission| matches!(admission, Admission::Recruitment(_)));
            let mens_work = kind.work.as_ref().is_some_and(|work| {
                work.occupations
                    .iter()
                    .all(|id| mens_occupations.contains(&id.as_str()))
            });
            if recruits || mens_work {
                let members = kind.members.as_ref().unwrap();
                assert!(only_men(&members.groups), "{}", kind.id);
            }
        }
    }
}

#[test]
fn historical_households_with_no_man_can_pay_a_mans_duty_or_are_exempt() {
    let mut all_exempt = Vec::new();
    for (ruleset, _) in historical_rulesets() {
        for obligation in &ruleset.mechanisms.work.labour_obligations {
            let terms = obligation.terms.as_ref().unwrap();
            let mens = terms
                .labour_groups()
                .iter()
                .any(|(_, group)| group.as_str() == "man");
            // A duty on each person falls only on the persons of its labour group.
            if !mens || obligation.base == (LabourBase::Person {}) {
                continue;
            }
            let exempt = obligation.exemptions.iter().any(|exemption| {
                exemption.rate.is_none()
                    && matches!(&exemption.by, Exempted::Household { members }
                        if members.at_least.is_none()
                            && members.below.as_ref().map(Number::get) == Some(1))
            });
            assert_ne!(terms.pays_besides_labour(), exempt, "{}", obligation.id);
            if exempt {
                all_exempt.push(obligation.id.to_string());
            }
        }
    }
    // The sketches give no commutation for these. They do for armed service and the watch.
    assert_eq!(
        all_exempt,
        ["franchise-carting", "town-carting", "town-sewer-carting"]
    );
}

#[test]
fn france_guild_watches_are_payable_and_exempt_only_men_over_sixty() {
    let [(france, _), _] = historical_rulesets();
    let watches: Vec<_> = france
        .mechanisms
        .work
        .labour_obligations
        .iter()
        .filter(|obligation| obligation.id.as_str().ends_with("-guet"))
        .collect();
    assert_eq!(watches.len(), 9);
    for watch in watches {
        // The member is a household, so one whose every man is over sixty owes nothing.
        assert_eq!(watch.base, LabourBase::Member {}, "{}", watch.id);
        let [exemption] = &watch.exemptions[..] else {
            panic!("{}: expected one exemption", watch.id);
        };
        assert!(exemption.rate.is_none(), "{}", watch.id);
        let Exempted::Age { age } = &exemption.by else {
            panic!("{}: expected an exemption by age", watch.id);
        };
        assert_eq!(age.at_least.as_ref().map(Number::get), Some(61));
        assert!(age.below.is_none(), "{}", watch.id);
        assert!(watch.terms.as_ref().unwrap().pays_besides_labour());
    }
}

#[test]
fn rome_freed_men_and_women_each_owe_their_patron_days() {
    let [_, (rome, _)] = historical_rulesets();
    let mut transitions = 0;
    for transition in &rome.mechanisms.society.transitions {
        if transition.labour.is_empty() {
            continue;
        }
        transitions += 1;
        let owed: Vec<_> = transition
            .labour
            .iter()
            .map(|id| {
                let obligation = rome
                    .mechanisms
                    .work
                    .labour_obligations
                    .get(id.as_str())
                    .unwrap();
                let amount = obligation.amount.as_ref().unwrap();
                let Some(LabourAmount::Yearly { days }) = amount.branches().next() else {
                    panic!("{id}: expected days a year");
                };
                let terms = obligation.terms.as_ref().unwrap();
                (terms.labour_groups()[0].1.as_str(), days.get())
            })
            .collect();
        assert_eq!(
            owed,
            [("man", 15_000), ("woman", 15_000)],
            "{}",
            transition.id
        );
    }
    assert_eq!(transitions, 4);
}

#[test]
fn rome_recruitment_matches_the_sketch() {
    let [_, (rome, _)] = historical_rulesets();
    let recruitment = |id: &str| {
        let kind = rome.mechanisms.work.institutional_households.get(id);
        let recruitment = kind.unwrap().admission.iter().find_map(|admission| {
            if let Admission::Recruitment(recruitment) = admission {
                Some(recruitment)
            } else {
                None
            }
        });
        let recruitment = recruitment.unwrap();
        let age = recruitment.age.as_ref().unwrap();
        (
            recruitment.rate.branches().next().unwrap().get(),
            age.at_least.as_ref().unwrap().get(),
            age.below.as_ref().unwrap().get(),
        )
    };
    // One man in a thousand aged 18 to 25 in Italy, and one in two hundred on a frontier.
    assert_eq!(recruitment("praetorian-cohorts"), (1, 18, 26));
    assert_eq!(recruitment("auxiliary-cohort"), (5, 18, 26));

    // About 17,500 freedmen at Rome are of the ages the vigiles recruit. Those recruited over a
    // term, less those who die, fill the seven cohorts and keep within the sketch's 3,500 to
    // 7,000 men.
    let (rate, from, below) = recruitment("vigiles");
    let vigiles = rome.mechanisms.work.institutional_households.get("vigiles");
    let vigiles = vigiles.unwrap();
    let Stay::Term { years } = &vigiles.stay else {
        panic!("the vigiles serve a term");
    };
    let rates = &rome.mechanisms.population.vital_rates;
    let factor = rates
        .mortality_factors
        .settlement_kinds
        .iter()
        .find(|entry| entry.settlement_kind.as_str() == "rome")
        .map(|entry| f64::from(entry.factor.get()) / 1000.0)
        .unwrap();
    let mut serving = 17_500.0 * f64::from(rate) / 1000.0;
    let mut strength = 0.0;
    let entry = u32::midpoint(from, below);
    for age in entry..entry + years.get() {
        strength += serving;
        let band = rates.mortality.iter().rfind(|band| band.age.get() <= age);
        serving *= 1.0 - f64::from(band.unwrap().deaths.male.get()) * factor / 1000.0;
    }
    let Some(Places::Fixed { count }) = vigiles.places.branches().next() else {
        panic!("the vigiles have a fixed strength");
    };
    assert!(
        (f64::from(count.get())..=7000.0).contains(&strength),
        "{strength}"
    );
}

#[test]
fn france_champart_is_taken_after_the_tithe() {
    let path = manifest_dir().join("../../rulesets/high-medieval-france");
    let ruleset = Ruleset::read_dir(&path).unwrap();
    for grain in ["wheat", "rye", "barley", "oat"] {
        let id = format!("{grain}-champart");
        let levy = ruleset.mechanisms.levies.levies.get(id.as_str()).unwrap();
        let LevyBase::Due(due) = &levy.base else {
            panic!("{id} must be a due");
        };
        let DueAmount::Harvest { after, .. } = &due.amount else {
            panic!("{id} must be a share of the harvest");
        };
        assert!(
            due.tenure.is_none(),
            "{id} is attached to individual holdings"
        );
        assert_eq!(after.len(), 1, "{id}");
        assert_eq!(after[0].as_str(), format!("{grain}-tithe"));
    }
}

#[test]
fn france_has_a_payer_for_the_upkeep_of_every_kind_of_work() {
    let path = manifest_dir().join("../../rulesets/high-medieval-france");
    let ruleset = Ruleset::read_dir(&path).unwrap();
    let actors = &ruleset.mechanisms.actors.actors;
    let settlements = &ruleset.mechanisms.settlements;
    let charged = |actor_kind: &str, fund: Option<&str>, id: &str| {
        let funds = actors.get(actor_kind).unwrap().funds.iter();
        funds
            .filter(|row| fund.is_none_or(|fund| row.id.as_str() == fund))
            .flat_map(|row| row.charges.iter())
            .any(
                |charge| matches!(&charge.purpose, Purpose::Upkeep { work } if work.as_str() == id),
            )
    };

    for work in settlements
        .works
        .iter()
        .filter(|work| work.upkeep.is_some())
    {
        let id = work.id.as_str();
        let holders: &[&str] = match &work.keeper {
            Keeper::Fund {
                actor_kind,
                fund,
                otherwise,
            } => {
                let paid = charged(actor_kind.as_str(), Some(fund.as_str()), id);
                assert!(paid, "{id}: the fund that keeps it has no charge for it");
                let other = otherwise.as_ref().expect("a town may have no commune");
                let paid = charged(other.actor_kind.as_str(), Some(other.fund.as_str()), id);
                assert!(paid, "{id}: the second fund has no charge for it");
                continue;
            }
            // The toll or the owners along the street pay, so a charge on a fund would pay twice.
            Keeper::Toll { .. } | Keeper::Frontage {} => {
                let twice = actors
                    .iter()
                    .any(|kind| charged(kind.id.as_str(), None, id));
                assert!(!twice, "{id}: a fund has a charge for it as well");
                continue;
            }
            Keeper::Holder {} => match id {
                "parish-church" | "cemetery" => &["parish"],
                "barn" => &["parish", "lordship"],
                "religious-house" => &["priory"],
                "hospital" | "cathedral" | "college" => &["chapter"],
                "granary" | "bakehouse" | "mill" | "press-house" => &["lordship"],
                "castle" => &["lordship", "crown"],
                "palace" => &["crown"],
                "town-hall" => &["commune", "crown", "lordship"],
                // Households hold most of these, and pay from their own money.
                "house" => &["parish"],
                "small-house" | "great-house" => &["lordship"],
                "well" => &["priory", "chapter"],
                "cesspit" => &["priory", "chapter", "parish"],
                "lodging-house" | "cottage" | "farmhouse" => &[],
                _ => panic!("{id}: state who holds works of the kind"),
            },
            keeper => panic!("{id}: {keeper:?} is not a keeper of the ruleset's works"),
        };
        for holder in holders {
            assert!(
                charged(holder, None, id),
                "{id}: the {holder} has no charge"
            );
        }
    }

    // Nobody holds a street, so a well there is of a kind that a fund keeps.
    let well = settlements.water.as_ref().unwrap().kinds.get("public-well");
    assert!(matches!(
        well.unwrap().role,
        WaterRole::Source { well: true, .. }
    ));
    let keeper = &settlements.works.get("public-well").unwrap().keeper;
    assert!(matches!(keeper, Keeper::Fund { .. }));
}

/// The members of a commune, whose households pay its taille, are its burgesses.
#[test]
fn france_admits_burgesses_and_starts_chartered_towns_with_some() {
    let path = manifest_dir().join("../../rulesets/high-medieval-france");
    let ruleset = Ruleset::read_dir(&path).unwrap();
    let society = &ruleset.mechanisms.society;
    let admission = society.transitions.get("burgess-admission").unwrap();
    let town = society.dimensions.get("town").unwrap();
    assert_eq!(admission.from, town.default);
    assert_eq!(admission.to.as_str(), "burgess");
    assert!(matches!(&admission.prompt, Prompt::Residence { days } if days.get() == 366));

    // The charter that admits burgesses is the one under which the taille is levied.
    let charter = admission.when.as_ref().unwrap();
    assert_eq!(charter.switch.as_str(), "communal-charter");
    let taille = ruleset.mechanisms.levies.levies.get("town-taille").unwrap();
    assert_eq!(taille.when.as_ref(), Some(charter));

    // A place takes the first kind whose standings it holds, so one with the charter is a commune
    // or of an earlier kind. Each has a share of burgesses throughout, walled or not.
    let kinds = &ruleset.mechanisms.settlements.settlement_kinds;
    let last = kinds
        .iter()
        .position(|kind| kind.standings.iter().all(|id| *id == charter.switch))
        .unwrap();
    let chartered: Vec<_> = kinds.iter().take(last + 1).map(|kind| &kind.id).collect();
    assert!(chartered.iter().any(|id| id.as_str() == "commune"));
    for id in chartered {
        let mut rows = ruleset.mechanisms.generation.priors.iter();
        let share = rows.any(|row| {
            let people = row.people.as_ref();
            row.settlement_kind == *id
                && row.location.is_none()
                && people.is_some_and(|people| people.statuses.get("burgess").is_some())
        });
        assert!(share, "{id} starts with no burgesses");
    }

    // The town owes a number of men together, not each burgess a term of service.
    let obligations = &ruleset.mechanisms.work.labour_obligations;
    let contingent = obligations.get("town-contingent").unwrap();
    assert!(matches!(contingent.base, LabourBase::Community { .. }));
}

#[test]
fn a_ruleset_directory_loads() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    assert_eq!(ruleset.manifest.name.as_str(), "Test ruleset");
    assert_eq!(ruleset.manifest.tileset.as_str(), "medieval-europe");
    let calendar = &ruleset.mechanisms.time.calendar;
    assert_eq!(calendar.cycles.get("week").unwrap().length.get(), 7);
    let michaelmas = calendar.marks.get("michaelmas").unwrap();
    let DateExpr::Date { month, day, .. } = &michaelmas.date else {
        panic!("Michaelmas is a date");
    };
    assert_eq!(*month, Ordinal::Number(Number::new(9)));
    assert_eq!(day.get(), 29);
    assert_eq!(day.note.as_ref().unwrap().as_str(), "a quarter day");
    assert_eq!(
        day.source.as_ref().unwrap().as_str(),
        "the Book of Common Prayer"
    );
    let ids: Vec<&str> = calendar.marks.iter().map(|mark| mark.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "sunday",
            "michaelmas",
            "ash-wednesday",
            "market-day",
            "winter",
            "spring",
            "grazing",
            "harvest-time",
            "harvest-home"
        ]
    );
    assert_eq!(Number::from(Quantity(650)).get(), Quantity(650));
}

#[test]
fn the_fixture_has_working_time_and_switches() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let time = &ruleset.mechanisms.time;
    let dearth = time.switches.get("dearth").unwrap();
    assert_eq!(dearth.default.as_str(), "normal");
    assert_eq!(
        dearth.triggers.get("dear-bread").unwrap().value.as_str(),
        "declared"
    );
    let winter = &time.working_time.seasons[0].allowance;
    assert_eq!(winter.switch().unwrap().as_str(), "dearth");
    assert_eq!(winter.get("declared").unwrap().get(), 0);
    assert_eq!(winter.get("normal").unwrap().get(), 30);
    let market_day = time.calendar.marks.get("market-day").unwrap();
    assert_eq!(
        market_day.when.as_ref().unwrap().values[0].as_str(),
        "granted"
    );
    let fair = time.working_time.stoppages.get("michaelmas-fair").unwrap();
    assert_eq!(fair.when.as_ref().unwrap().switch.as_str(), "charter");
    assert_eq!(
        fair.owed_labour.as_ref().unwrap().get("declared"),
        Some(&true)
    );
}

#[test]
fn the_fixture_has_money_and_obligations() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let money = &ruleset.mechanisms.money;
    let account = &money.money_of_account;
    assert_eq!(account.accounts_in.as_str(), "livre");
    assert_eq!(
        account.units.get("livre").unwrap().base_units.get(),
        Money(24000)
    );
    let good = money.money_good.as_ref().unwrap();
    assert_eq!(good.par.get(), Money(22));
    let mint = money.mints.get("royal-mint").unwrap();
    assert_eq!(mint.face_value.get("debased").unwrap().get(), Money(30000));
    assert_eq!(mint.quota.get("sound").unwrap().get(), Money(2_400_000));
    let claims = &money.obligations.as_ref().unwrap().claims;
    assert_eq!(claims.buyers.len(), 2);
    let tables = &money.rate_tables;
    assert!(tables.reckoning_units.get("livre-tournois").is_some());
    let wheat = &tables.tables.get("lords-rates").unwrap().entries[0];
    assert_eq!(wheat.bounds.as_ref().unwrap().above.get(), 500);
    assert_eq!(
        tables.tables.get("assize").unwrap().entries[0]
            .rate
            .switch()
            .unwrap()
            .as_str(),
        "coinage"
    );
}

#[test]
fn the_fixture_has_goods_needs_and_restrictions() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let goods = &ruleset.mechanisms.goods;
    let wheat = goods.goods.get("wheat").unwrap();
    assert_eq!(wheat.unit, Unit::Kilogram);
    assert_eq!(wheat.keeping.as_ref().unwrap().days.get(), 365);
    assert_eq!(
        wheat.measures.get("setier").unwrap().quantity.get(),
        Quantity(117_000)
    );
    let ox = goods.goods.get("ox").unwrap();
    assert!(ox.unit.is_counted() && ox.capital);
    assert_eq!(
        ox.livestock.as_ref().unwrap().fodder.per_day.get(),
        Quantity(8000)
    );
    let bath = goods.goods.get("bath").unwrap();
    assert!(bath.is_flow() && !bath.is_carried());
    assert!(goods.goods.get("well-water").unwrap().is_carried());
    let bread = goods.needs.get("bread-grain").unwrap();
    assert_eq!(bread.preferences[0].order[0].as_str(), "rye");
    let relish = goods.needs.get("relish").unwrap();
    assert_eq!(
        relish.members[1].forbidden[0].mark.as_str(),
        "ash-wednesday"
    );
    let bakers = goods.restrictions.get("bakers").unwrap();
    assert_eq!(bakers.act, Act::SellRetail);
    assert_eq!(bakers.leak_factor.as_ref().unwrap().get(), 1200);
    let malting = goods.restrictions.get("dearth-malting").unwrap();
    assert_eq!(malting.when.as_ref().unwrap().switch.as_str(), "dearth");
    // The money good and the goods the rate tables and triggers name are declared here.
    let silver = &ruleset.mechanisms.money.money_good.as_ref().unwrap().good;
    assert!(goods.goods.get(silver.as_str()).is_some());
}

#[test]
fn the_fixture_has_recipes_and_cuts() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let production = &ruleset.mechanisms.production;
    let brew = production.recipes.get("brew-ale").unwrap();
    assert_eq!(brew.inputs[0].quantity.get(), Quantity(55_000));
    assert_eq!(brew.labour[0].minutes.get(), 300);
    let hay = production.recipes.get("mow-hay").unwrap();
    let Venue::Site { capacity, .. } = &hay.venue else {
        panic!("a meadow is mown as a site");
    };
    assert_eq!(capacity.get(), 30);
    assert_eq!(
        hay.capital[0].hire.as_ref().unwrap().money.get(),
        Money(150)
    );
    let cut = production.cuts.get("dearth-brewing").unwrap();
    assert_eq!(cut.when.switch.as_str(), "dearth");
    assert_eq!(
        cut.quantity.get("declared").unwrap().get(),
        Quantity(500_000)
    );
    // The mint's recipe is declared here, and makes nothing but the mint's money.
    let mint = ruleset.mechanisms.money.mints.get("royal-mint").unwrap();
    assert!(
        production
            .recipes
            .get(mint.recipe.as_str())
            .unwrap()
            .outputs
            .is_empty()
    );
}

#[test]
fn the_fixture_has_crops_herds_and_harvest_variation() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let production = &ruleset.mechanisms.production;
    let wheat = production.crops.get("wheat").unwrap();
    assert_eq!(
        wheat.seed.as_ref().unwrap().quantity.get(),
        Quantity(180_000)
    );
    assert_eq!(wheat.outputs[1].good.as_str(), "straw");
    assert_eq!(wheat.grades[0].factor.get(), 1250);
    let plough = wheat.tasks.get("plough").unwrap();
    assert_eq!(plough.capital[0].hectares.get(), 12);
    assert_eq!(wheat.inputs[0].levels[1].factor.get(), 1250);
    let vines = production.crops.get("vines").unwrap();
    assert_eq!(vines.years_to_bearing.as_ref().unwrap().get(), 4);
    assert!(vines.sowing.is_none() && vines.seed.is_none());
    let sheep = production.herds.get("sheepfold").unwrap();
    assert_eq!(sheep.stocking.head.get(), 4);
    assert_eq!(sheep.per.as_ref().unwrap().get(), 10);
    let variation = production.harvest_variation.as_ref().unwrap();
    assert_eq!(variation.regions.len(), 2);
    let grain = variation.groups.get("grain").unwrap();
    assert_eq!(grain.variation.get(), 220);
    assert_eq!(
        grain.variation.source.as_ref().unwrap().as_str(),
        "Campbell 2000"
    );
    assert_eq!(variation.distance[1].km.get(), 200);
    assert_eq!(variation.events.get("wet-harvest").unwrap().loss.get(), 0);
    // The calendar's harvest anchors and the harvest trigger name a crop declared here.
    let harvest_home = ruleset
        .mechanisms
        .time
        .calendar
        .marks
        .get("harvest-home")
        .unwrap();
    let DateExpr::Offset { from, .. } = &harvest_home.date else {
        panic!("harvest home is a day after the harvest");
    };
    let DateExpr::Anchor {
        anchor: Anchor::HarvestEnd(crop),
    } = from.as_ref()
    else {
        panic!("harvest home counts from the end of the harvest");
    };
    assert!(production.crops.get(crop.as_str()).is_some());
    let trigger = ruleset.mechanisms.time.switches.get("dearth").unwrap();
    let TriggerCondition::Harvest { crop, .. } =
        &trigger.triggers.get("short-harvest").unwrap().condition
    else {
        panic!("a short harvest is a trigger on the harvest");
    };
    assert_eq!(crop.as_str(), "wheat");
}

#[test]
fn the_fixture_has_land_use_and_common_rights() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let production = &ruleset.mechanisms.production;
    let land_use = production.land_use.as_ref().unwrap();
    let arable = land_use.kinds.get("arable").unwrap();
    assert!(arable.rotate);
    let Course::Fallow { share } = &arable.courses[2] else {
        panic!("the third course of the three-field rotation is fallow");
    };
    assert_eq!(share.get(), 333);
    // Every crop's and herd's kind of land is declared here, with a course that grows or grazes
    // it, and so are the grades of land the crops name.
    for crop in &production.crops {
        let kind = land_use.kinds.get(crop.land_kind.as_str()).unwrap();
        assert!(kind.grows(&crop.id));
        for grade in &crop.grades {
            assert!(land_use.grades.get(grade.grade.as_str()).is_some());
        }
    }
    let sheep = production.herds.get("sheepfold").unwrap();
    assert!(
        land_use
            .kinds
            .get(sheep.land_kind.as_str())
            .unwrap()
            .is_grazed()
    );
    // The meadow is mown as a site, from which the commune takes hay by right.
    let meadow = land_use.kinds.get("meadow").unwrap();
    assert_eq!(meadow.site.as_ref().unwrap().site_kind.as_str(), "meadow");
    let hay = production.common_rights.get("lammas-hay").unwrap();
    let Take::Good { good, quantity } = &hay.takes else {
        panic!("lammas hay is a quantity of hay");
    };
    assert_eq!((good.as_str(), quantity.get()), ("hay", Quantity(200_000)));
    let vines = land_use.conversions.get("plant-vines").unwrap();
    assert_eq!(vines.years.as_ref().unwrap().get(), 4);
    let enclose = land_use.conversions.get("enclose").unwrap();
    assert_eq!(enclose.ends[0].as_str(), "fallow-grazing");
}

#[test]
fn the_fixture_has_groups_forms_of_market_and_price_rules() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let markets = &ruleset.mechanisms.markets;
    let ale = Id::new("ale").unwrap();
    assert_eq!(markets.group_of(&ale).unwrap().id.as_str(), "victuals");
    let place = markets.forms.get("market-place").unwrap();
    assert_eq!(place.days.as_ref().unwrap().as_str(), "market-day");
    assert!(place.compulsory && markets.sells(place, &ale));
    assert!(markets.forms.get("tavern").unwrap().after_dark);
    assert!(markets.forms.get("shop").unwrap().settlement.is_some());
    assert_eq!(markets.market_rule.carry_over.get(), 60);
    let wheat = &markets.prices[0];
    assert_eq!(
        wheat.reference.to_price(false).unwrap(),
        Price::from_ratio(Money(25), Quantity(1000)).unwrap()
    );
    assert_eq!(wheat.bounds[0].bound, BoundKind::Ceiling);
    let ale = markets
        .prices
        .iter()
        .find(|price| price.good == ale)
        .unwrap();
    let Some(Rule::Derived { recipe, allowances }) = &ale.rule else {
        panic!("ale's price is derived");
    };
    assert_eq!(recipe.as_str(), "brew-ale");
    assert_eq!(allowances[0].good.as_str(), "oats");
    // The money good is priced at its par, and the flow goods by their fees.
    for good in ["silver", "well-water", "bath"] {
        assert!(
            markets
                .prices
                .iter()
                .all(|price| price.good.as_str() != good)
        );
    }
    // The forms of market that restrictions name are declared here.
    let forestalling = ruleset.mechanisms.goods.restrictions.get("forestalling");
    let Some(Others::Market { form }) = forestalling.map(|restriction| &restriction.others) else {
        panic!("forestallers buy to resell only at a market");
    };
    assert!(markets.forms.get(form.as_str()).is_some());
}

#[test]
fn the_fixture_has_stockholding_rules_and_kinds_of_store() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let markets = &ruleset.mechanisms.markets;
    let stockholding = markets.stockholding.as_ref().unwrap();
    assert_eq!(stockholding.response.get(), 1000);
    let smallholders = stockholding.rules.get("smallholder-grain").unwrap();
    assert_eq!(
        smallholders.owner,
        Owner::Class {
            class: Id::new("smallholder").unwrap()
        }
    );
    assert!(smallholders.keep.as_ref().unwrap().seed && smallholders.recourse);
    let merchant = stockholding.rules.get("corn-merchant").unwrap();
    assert_eq!(
        merchant.buy,
        [Purchase::AfterHarvest {}, Purchase::Gateway {}]
    );
    let granary = stockholding.rules.get("town-granary").unwrap();
    assert!(matches!(granary.release, Some(Release::Public { .. })));
    assert_eq!(
        granary.channel.as_ref().unwrap().get("declared"),
        Some(&Channel::Distribution {
            distribution: Id::new("dole").unwrap()
        })
    );
    let store = markets
        .store_kind(&Id::new("granary").unwrap(), "store_kind")
        .unwrap();
    assert!(store.fireproof && store.custody.as_ref().unwrap().liable);
    assert_eq!(store.losses[0].share.get(), 30);
    let loft = markets.stores.get("cottage-loft").unwrap();
    assert!(matches!(&loft.attached[0], Attachment::Dwelling { classes } if classes.len() == 3));
}

#[test]
fn the_fixture_has_modes_of_carriage_and_kinds_of_leg() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let markets = &ruleset.mechanisms.markets;
    let carriage = markets.carriage.as_ref().unwrap();
    assert_eq!(carriage.walking_speed.get(), 5000);
    let cart = carriage.modes.get("ox-cart").unwrap();
    assert_eq!(cart.forbidden[0].hours, Some(Hours::Dark));
    assert!(matches!(cart.load, Load::Goods { .. }));
    assert_eq!(cart.capital[0].good.as_str(), "ox");
    let barge = carriage.modes.get("barge").unwrap();
    assert!(barge.upstream.is_some() && barge.downstream.is_some());
    let drove = carriage.modes.get("drove").unwrap();
    assert!(matches!(drove.load, Load::Drove { .. }));
    let legs = markets.legs.as_ref().unwrap();
    assert_eq!(legs.fielded.get(), 250);
    let river = markets
        .leg_kind(&Id::new("river").unwrap(), "leg_kind")
        .unwrap();
    assert!(river.water);
    assert_eq!(river.serve, Some(Serve::OfficialFirst));
    assert_eq!(river.depot.as_ref().unwrap().as_str(), "granary");
    // Every mode uses kinds of leg declared here.
    for mode in &carriage.modes {
        for leg in &mode.legs {
            assert!(legs.kinds.get(leg.as_str()).is_some());
        }
    }
}

#[test]
fn the_fixture_has_kinds_of_gateway_outside_markets_and_consignments() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let markets = &ruleset.mechanisms.markets;
    let port = markets
        .gateway_kind(&Id::new("river-port").unwrap(), "gateway_kind")
        .unwrap();
    assert_eq!(port.capacity[1].tonnes.get(), 60);
    assert_eq!(port.closures[0].direction, Some(Passage::Outward));
    let road = markets.gateways.get("road-gate").unwrap();
    assert!(port.inward.is_none() && road.inward.as_ref().unwrap().len() == 6);
    let rouen = markets
        .outside_market(&Id::new("rouen").unwrap(), "outside_market")
        .unwrap();
    // Rouen buys silver at 20,500 base units a kilogram, 20.5 a gram.
    let silver = &rouen.goods[2];
    let Some(OutsidePrice::Fixed { price }) = silver.buys.as_ref().map(|offer| &offer.price) else {
        panic!("Rouen buys silver at a fixed price");
    };
    assert_eq!(
        price.to_price(false).unwrap(),
        Price::from_ratio(Money(41), Quantity(2)).unwrap()
    );
    assert!(matches!(
        &rouen.goods[0].sells.as_ref().unwrap().price,
        OutsidePrice::Harvest { factor, .. } if factor.get() == 1100
    ));
    assert_eq!(rouen.terms.as_ref().unwrap().share.get(), 500);
    let tithe = markets
        .consignment(&Id::new("tithe-barn").unwrap(), "consignment")
        .unwrap();
    assert!(matches!(tithe.carrier, Carrier::Payer { .. }));
    assert!(matches!(tithe.destination, Destination::Store { .. }));
    let granary = markets
        .stockholding
        .as_ref()
        .unwrap()
        .rules
        .get("town-granary");
    assert_eq!(
        granary.unwrap().channel.as_ref().unwrap().get("normal"),
        Some(&Channel::Consignment {
            consignment: Id::new("granary-to-rouen").unwrap()
        })
    );
}

#[test]
fn the_historical_rulesets_give_classes_and_actors_bands_of_wealth() {
    let classes: [(&str, &[(&str, &str)]); 2] = [
        (
            "high-medieval-france",
            &[
                ("great", "rich"),
                ("notables", "rich"),
                ("substantial-peasants", "middling"),
                ("artisans", "middling"),
                ("smallholders", "poor"),
                ("labourers", "poor"),
                ("destitute", "poor"),
            ],
        ),
        (
            "imperial-rome",
            &[
                ("notables", "rich"),
                ("rich-traders", "rich"),
                ("shopkeepers", "middling"),
                ("smallholders", "middling"),
                ("labourers", "poor"),
                ("destitute", "poor"),
            ],
        ),
    ];
    for (name, expected) in classes {
        let path = manifest_dir().join("../../rulesets").join(name);
        let mechanisms = Ruleset::read_dir(&path).unwrap().mechanisms;
        let society = &mechanisms.society;
        let bands: Vec<&str> = society.wealth_bands.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(bands, ["poor", "middling", "rich"], "{name}");
        let given: Vec<(&str, &str)> = society
            .classes
            .iter()
            .map(|class| {
                (
                    class.id.as_str(),
                    class.wealth_band.as_ref().unwrap().as_str(),
                )
            })
            .collect();
        assert_eq!(given, expected, "{name}");
        // The classes whose households can prosper and still seek a whole building.
        let richer: Vec<(&str, &str, i64)> = society
            .classes
            .iter()
            .flat_map(|class| class.richer_bands.iter().map(move |band| (class, band)))
            .map(|(class, band)| (class.id.as_str(), band.band.as_str(), band.at_least.get().0))
            .collect();
        let expected: &[_] = if name == "imperial-rome" {
            &[
                ("shopkeepers", "rich", 20_000_000),
                ("smallholders", "rich", 20_000_000),
            ]
        } else {
            &[("artisans", "rich", 4_800_000)]
        };
        assert_eq!(richer, expected, "{name}");
        // Every kind of actor whose funds keep up works has a band for them to show.
        for kind in &mechanisms.actors.actors {
            let keeps = kind
                .funds
                .iter()
                .flat_map(|fund| &fund.charges)
                .any(|charge| matches!(charge.purpose, Purpose::Upkeep { .. }));
            assert_eq!(kind.wealth_band.is_some(), keeps, "{name}: {}", kind.id);
        }
    }
}

/// The dwellings of the rungs of a class's own ladder, lowest first.
fn dwelling_rungs(class: &Class) -> Vec<(&Id, &Id)> {
    let rungs = class.ladder.iter().flat_map(|ladder| ladder.rungs.iter());
    rungs
        .filter_map(|rung| match &rung.want {
            Want::Dwelling {
                building_type,
                share,
            } => Some((building_type, share)),
            _ => None,
        })
        .collect()
}

/// The rent of a dwelling for a year, where the switch that rents depend on has the value `scale`.
fn yearly_rent(ruleset: &Ruleset, scale: &str, (building_type, share): (&Id, &Id)) -> i64 {
    let mechanisms = &ruleset.mechanisms;
    let shares = &mechanisms.society.dwelling_shares;
    let by_night = shares.get(share.as_str()).unwrap().by_night;
    let rents: Vec<i64> = mechanisms
        .levies
        .levies
        .iter()
        .filter(|levy| {
            let when = levy.when.as_ref();
            when.is_none_or(|when| when.values.iter().any(|value| value.as_str() == scale))
        })
        .filter_map(|levy| {
            let due = levy.due()?;
            let DueAmount::Dwelling { rates } = &due.amount else {
                return None;
            };
            let tenure = due.tenure.as_ref()?;
            let tenure = mechanisms.holdings.tenures.get(tenure.as_str()).unwrap();
            if (tenure.term == TenureTerm::Night {}) != by_night {
                return None;
            }
            let rate = rates.iter().find(|rate| {
                rate.building_type
                    .as_ref()
                    .is_none_or(|id| id == building_type)
                    && rate.share.as_ref().is_none_or(|id| id == share)
            })?;
            let terms = if by_night { 365 } else { levy.dates.len() };
            Some(rate.amount.get() * i64::try_from(terms).unwrap())
        })
        .collect();
    assert_eq!(rents.len(), 1, "the rents of a {building_type}, {share}");
    rents[0]
}

/// A household moves up its ladder's steps of dwelling as its money reaches a higher rent, so no
/// step is cheaper than the one below it, and a year of beds costs less than any other home.
#[test]
fn historical_rents_rise_with_the_steps_of_dwelling() {
    for (ruleset, _) in historical_rulesets() {
        let society = &ruleset.mechanisms.society;
        for scale in ["reference-town", "rome"] {
            let mut beds = Vec::new();
            let mut homes = Vec::new();
            for class in &society.classes {
                let mut below = 0;
                for dwelling in dwelling_rungs(class) {
                    let rent = yearly_rent(&ruleset, scale, dwelling);
                    assert!(
                        rent >= below,
                        "{scale}: {} pay {rent} for the share {} of a {}, below {below} for the \
                         step before",
                        class.id,
                        dwelling.1,
                        dwelling.0
                    );
                    below = rent;
                    let share = society.dwelling_shares.get(dwelling.1.as_str()).unwrap();
                    if share.by_night {
                        beds.push(rent);
                    } else {
                        homes.push(rent);
                    }
                }
            }
            assert!(beds.iter().max().unwrap() < homes.iter().min().unwrap());
        }
    }
}

/// A class that practises a trade housed in ordinary houses seeks a whole building that may
/// house the trade, so that a household which prospers need not give it up to move. So does a
/// class that a household of any trade enters once its property makes it rich enough.
#[test]
fn historical_classes_seek_whole_buildings_that_house_their_trades() {
    for (ruleset, _) in historical_rulesets() {
        let mechanisms = &ruleset.mechanisms;
        let society = &mechanisms.society;
        let whole = &society.dwelling_shares.iter().next().unwrap().id;
        let building = |id: &Id| mechanisms.settlements.building_type(id, "").unwrap();
        let house = building(&Id::new("house").unwrap());
        let mut trades = 0;
        for kind in &mechanisms.work.establishments {
            if !house.establishments.contains(&kind.id) {
                continue;
            }
            let keeper = &kind.posts[0].occupation;
            for class in &society.classes {
                let practises = class.tests.iter().any(|test| {
                    let by_property = test.tenure.is_some() && test.wealth.is_some();
                    test.occupations.contains(keeper)
                        || (test.occupations.is_empty() && by_property)
                });
                if !practises {
                    continue;
                }
                trades += 1;
                assert!(
                    dwelling_rungs(class).into_iter().any(|(id, share)| {
                        share == whole && building(id).share_houses(share, &kind.id)
                    }),
                    "{} seek no whole building that houses a {}",
                    class.id,
                    kind.id
                );
            }
        }
        assert!(trades > 0);
    }
}

#[test]
fn historical_palaces_are_had_only_by_grant() {
    for (ruleset, _) in historical_rulesets() {
        let mut palaces = 0;
        for class in &ruleset.mechanisms.society.classes {
            for dwelling in &class.dwellings {
                let palace = dwelling.building_type.as_str() == "palace";
                assert_eq!(dwelling.by_grant, palace);
                palaces += usize::from(palace);
                let sought =
                    dwelling_rungs(class).contains(&(&dwelling.building_type, &dwelling.share));
                assert_ne!(sought, palace);
            }
        }
        assert_eq!(palaces, 1);
    }
}

/// The classes that build homes to live in, and the building types that they build.
#[test]
fn historical_rulesets_say_who_builds_a_home_to_live_in() {
    let expected: [(&[&str], &[&str]); 2] = [
        (
            &["great", "notables", "artisans"],
            &["house", "small-house", "great-house"],
        ),
        (
            &["notables", "rich-traders", "shopkeepers"],
            &["domus", "house"],
        ),
    ];
    for ((ruleset, _), (classes, types)) in historical_rulesets().into_iter().zip(expected) {
        let mechanisms = &ruleset.mechanisms;
        let rule = mechanisms.settlements.private_building.as_ref().unwrap();
        let homes = rule.own_homes.as_ref().unwrap();
        let builders: Vec<&str> = homes.classes.iter().map(Id::as_str).collect();
        assert_eq!(builders, classes);
        assert_eq!(homes.sites, [HomeSite::Vacant, HomeSite::Replace]);
        assert!(!homes.sitting_tenants);
        let started = |starter: Starter| {
            let works = mechanisms.settlements.works.iter();
            works
                .filter(|work| work.started_by.contains(&starter))
                .map(|work| work.id.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(started(Starter::OwnHome), types);
        // A great house would repay its cost in rent, and no landlord builds one.
        assert!(!started(Starter::Private).contains(&"great-house"));
        assert!(mechanisms.holdings.empty_property.is_some());
    }
}

#[test]
fn the_fixture_has_statuses_bonds_transitions_classes_ladders_and_dwelling_shares() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let society = &ruleset.mechanisms.society;
    let estate = society.dimensions.get("estate").unwrap();
    assert_eq!(estate.birth, Birth::Father {});
    assert_eq!(estate.default.as_str(), "commoner");
    let serf = society.statuses.get("serf").unwrap();
    assert!(!serf.may_leave && serf.holds_property);
    assert!(matches!(serf.occupations, Some(Access::Closed(_))));
    let inhabitant = society.statuses.get("inhabitant").unwrap();
    assert_eq!(
        inhabitant
            .keys
            .get("watch")
            .unwrap()
            .rate
            .as_ref()
            .unwrap()
            .get(),
        500
    );
    assert!(!society.statuses.get("cleric").unwrap().passes_to_children);
    assert!(society.statuses.get("slave").unwrap().bondable);
    let slavery = society.bonds.get("slavery").unwrap();
    assert_eq!(slavery.status.as_str(), "slave");
    assert!(matches!(&slavery.entry[0], Entry::Purchase { gateways } if gateways.len() == 1));
    let price = slavery.price.as_ref().unwrap();
    assert_eq!(price.sums[0].sex, Some(Sex::Female));
    assert_eq!(price.sums[1].day_wages.as_ref().unwrap().get(), 150_000);
    assert_eq!(price.sums[2].amount.as_ref().unwrap().get(), 240_000);
    assert_eq!(
        slavery.powers,
        [Power::Sell, Power::Bequeath, Power::HireOut, Power::Pledge]
    );
    assert!(matches!(&slavery.entry[1], Entry::Pledge { who } if who.len() == 1));
    let enfranchisement = society.transitions.get("enfranchisement").unwrap();
    assert_eq!(enfranchisement.prompt, Prompt::Purchase {});
    assert!(enfranchisement.household);
    assert!(matches!(
        &enfranchisement.payment.as_ref().unwrap().payee,
        Payee::Fund { fund, .. } if fund.as_str() == "chamber"
    ));
    assert_eq!(society.transitions.len(), 11);
    let ennoblement = society.transitions.get("ennoblement").unwrap();
    assert_eq!(ennoblement.grant.as_ref().unwrap().as_str(), "knights-fee");
    assert!(matches!(
        &society.transitions.get("freedom-by-apprenticeship").unwrap().prompt,
        Prompt::Served { service: Service::Hire { hire }, years: None }
            if hire.as_str() == "apprenticeship"
    ));
    let residence = society.transitions.get("year-and-a-day").unwrap();
    assert!(matches!(&residence.prompt, Prompt::Residence { days } if days.get() == 366));
    assert!(residence.when.is_some());
    let ids: Vec<&str> = society
        .classes
        .iter()
        .map(|class| class.id.as_str())
        .collect();
    assert_eq!(
        ids,
        [
            "great",
            "notable",
            "artisan",
            "smallholder",
            "labourer",
            "poor"
        ]
    );
    let great = society.classes.get("great").unwrap();
    assert!(matches!(
        great.grades.get("noble").unwrap().by,
        Some(GradeBy::Status { .. })
    ));
    assert!(great.grades.get("patrician").unwrap().by.is_none());
    assert_eq!(
        great.tests[1]
            .wealth
            .as_ref()
            .unwrap()
            .at_least
            .as_ref()
            .unwrap()
            .get(),
        Money(240_000)
    );
    let poor = society.classes.get("poor").unwrap();
    assert!(poor.tests[0].idle);
    let ladder = great.ladder.as_ref().unwrap();
    assert_eq!(ladder.rungs.len(), 10);
    assert!(matches!(
        &ladder.rungs.get("feast").unwrap().want,
        Want::Good { good, .. } if good.as_str() == "bacon"
    ));
    assert_eq!(ladder.surplus, Surplus::Lend);
    let artisan = society.classes.get("artisan").unwrap();
    assert!(matches!(
        &artisan.ladder.as_ref().unwrap().rungs.get("freedom").unwrap().want,
        Want::Purchase { transition } if transition.as_str() == "admission-to-the-freedom"
    ));
    assert_eq!(artisan.balance.as_ref().unwrap().get(), Money(2400));
    let notable = society.classes.get("notable").unwrap();
    let renewal = notable.ladder.as_ref().unwrap().renewal.as_ref().unwrap();
    assert_eq!(renewal.mark.as_str(), "michaelmas");
    assert_eq!(society.ladders().count(), 6);
    assert_eq!(society.scale.len(), 4);
    assert_eq!(society.scale[2].sex, Some(Sex::Female));
    let shares: Vec<&str> = society
        .dwelling_shares
        .iter()
        .map(|share| share.id.as_str())
        .collect();
    assert_eq!(shares, ["house", "floor", "room", "bed"]);
    let nightly = society.dwelling_shares.iter().filter(|row| row.by_night);
    assert_eq!(nightly.count(), 1);
    assert!(!great.dwellings[0].by_grant && great.dwellings[1].by_grant);
    let id = |text: &str| Id::new(text).unwrap();
    assert!(great.dwellings[1].is(&id("great-house"), &id("house")));
    let richer = &artisan.richer_bands[0];
    assert_eq!(
        (richer.band.as_str(), richer.at_least.get()),
        ("rich", Money(120_000))
    );
    // The classes the goods' fees and preferences name are declared here.
    assert!(society.classes.get("labourer").is_some());
}

#[test]
fn the_fixture_has_labour_groups_occupations_and_kinds_of_establishment() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let work = &ruleset.mechanisms.work;
    let groups: Vec<&str> = work
        .labour_groups
        .iter()
        .map(|group| group.id.as_str())
        .collect();
    assert_eq!(groups, ["man", "woman", "boy", "girl"]);
    let man = work.labour_groups.get("man").unwrap();
    assert_eq!(man.sex, Some(Sex::Male));
    assert_eq!(man.day_wage.get(), Money(2400));
    assert_eq!(
        man.day_wage.note.as_ref().unwrap().as_str(),
        "illustrative: two sous"
    );
    let boy = work.labour_groups.get("boy").unwrap();
    assert_eq!(boy.share.get(), 500);
    assert_eq!(boy.age.as_ref().unwrap().below.as_ref().unwrap().get(), 14);
    let baker = work.occupations.get("baker").unwrap();
    assert_eq!(baker.body.as_ref().unwrap().as_str(), "bakers-guild");
    let grades: Vec<&str> = baker.grades.iter().map(|grade| grade.id.as_str()).collect();
    assert_eq!(grades, ["apprentice", "journeyman", "master"]);
    let master = baker.grades.get("master").unwrap().rise.as_ref().unwrap();
    assert_eq!(master.fee.as_ref().unwrap().get(), Money(4800));
    assert!(master.vacancy);
    // The occupations that the other sections name are declared here.
    for occupation in ["moneyer", "carter", "money-changer", "labourer", "notary"] {
        assert!(work.occupations.get(occupation).is_some(), "{occupation}");
    }
    let servant = work.terms_of_hire.get("servant-by-year").unwrap();
    assert!(matches!(
        &servant.period,
        Period::Term { length: Length::Marks { from, to } } if from.as_str() == "michaelmas" && to == from
    ));
    assert_eq!(servant.keep, Some(Keep::Resident));
    assert_eq!(
        servant.advance.as_ref().unwrap().to,
        AdvanceRecipient::Parents
    );
    let porterage = work.terms_of_hire.get("porterage").unwrap();
    let pay = porterage.pay.as_ref().unwrap();
    assert_eq!(
        pay.rates[0].season.as_ref().unwrap().as_str(),
        "harvest-time"
    );
    assert_eq!(porterage.maximum.as_ref().unwrap().share.get(), 600);
    let apprenticeship = work.terms_of_hire.get("apprenticeship").unwrap();
    assert_eq!(apprenticeship.premium.as_ref().unwrap().amount.get(), 4800);
    assert_eq!(
        work.terms_of_hire.get("weaving").unwrap().period,
        Period::Piece {}
    );
    let budget = work.labour_budget.as_ref().unwrap();
    assert!(budget.claims.is_empty());
    assert_eq!(Claim::ALL[2], Claim::Obligations);
    assert_eq!(budget.rural[0], RuralClaim::Crops);
    assert_eq!(
        budget.compelled.as_ref().unwrap().hire[0].as_str(),
        "servant-by-year"
    );
    assert_eq!(
        budget.harvest.as_ref().unwrap().season.as_str(),
        "harvest-time"
    );
    assert_eq!(budget.leaving_home[1].sex, Some(Sex::Female));
    assert_eq!(budget.leaving_home[0].hire.as_str(), "apprenticeship");
    let watch = work.labour_obligations.get("watch").unwrap();
    assert_eq!(watch.base, LabourBase::Person {});
    assert!(watch.substitute && watch.proceeds_hire);
    assert!(watch.terms.as_ref().unwrap().settlement.is_some());
    let porterage = work.labour_obligations.get("market-porterage").unwrap();
    assert!(matches!(
        &porterage.use_,
        LabourUse::Establishment { establishment_kind } if establishment_kind.as_str() == "market"
    ));
    assert!(porterage.terms.as_ref().unwrap().pays_besides_labour());
    let host = work.labour_obligations.get("host").unwrap();
    assert_eq!(host.use_, LabourUse::ArmedService {});
    assert_eq!(host.with[0].number.get(), 2);
    assert!(matches!(host.during, Some(DuringService::Ration { .. })));
    assert_eq!(watch.exemptions.len(), 3);
    let team = work.labour_obligations.get("plough-team").unwrap();
    assert_eq!(team.keep.as_ref().unwrap().heads.get(), 1);
    assert_eq!(team.default, Some(Defaulting::Forfeit {}));
    assert!(team.amount.is_none() && team.terms.is_none());
    let chapter = work.institutional_households.get("chapter").unwrap();
    assert_eq!(chapter.stay, Stay::Life {});
    assert_eq!(chapter.residence, Residence::Part);
    let garrison = work.institutional_households.get("garrison").unwrap();
    assert!(matches!(garrison.admission[2], Admission::Recruitment(_)));
    assert_eq!(garrison.support.as_ref().unwrap().pay.len(), 1);
    let hospital = work.institutional_households.get("hotel-dieu").unwrap();
    assert!(matches!(hospital.stay, Stay::Recovery { .. }));
    let gathering = work.institutional_households.get("gathering").unwrap();
    let presence = gathering.presence.as_ref().unwrap();
    assert!(matches!(presence.funding, Some(Funding::Outside { .. })));
    assert!(matches!(presence.lodging[1], Lodging::Hosts(_)));
    let presence = garrison.presence.as_ref().unwrap();
    assert!(matches!(presence.schedule, Schedule::Cycle { .. }));
    assert_eq!(presence.standing.as_ref().unwrap().get(), 250);
    let brewhouse = work.establishments.get("brewhouse").unwrap();
    assert_eq!(brewhouse.working_capital.get(), 6);
    assert_eq!(brewhouse.posts[0].number, PostNumber::Output { most: None });
    let drapery = work.establishments.get("drapery").unwrap();
    assert_eq!(drapery.posts[1].at, Some(Workplace::Home));
    assert_eq!(drapery.posts[1].sources, [Source::Hire]);
    let market = work.establishments.get("market").unwrap();
    assert_eq!(market.posts[0].sources, [Source::Owed, Source::Hire]);
    // The kinds of establishment of the fixture city and of the reference town are declared too.
    for kind in [
        "bakery",
        "cloth-hall",
        "market",
        "mercery",
        "smithy",
        "workshop",
    ] {
        assert!(work.establishments.get(kind).is_some(), "{kind}");
    }
}

#[test]
fn the_fixture_has_kinds_of_actor() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let actors = &ruleset.mechanisms.actors;
    let crown = actors.actors.get("crown").unwrap();
    assert!(!crown.is_body());
    let church = actors.actors.get("church").unwrap();
    assert_eq!(
        church.members,
        Some(Members::Status {
            status: Id::new("cleric").unwrap()
        })
    );
    let guild = actors.actors.get("guild").unwrap();
    let Some(Members::Occupations { occupations }) = &guild.members else {
        panic!("a guild's members practise occupations");
    };
    assert_eq!(occupations.len(), 2);
    let village = actors.actors.get("village").unwrap();
    assert!(
        matches!(&village.members, Some(Members::Holders { tenure }) if tenure.as_str() == "villeinage")
    );
    assert_eq!(
        actors.actors.get("ward").unwrap().members,
        Some(Members::Residents {})
    );
    assert_eq!(
        actors.actors.get("confraternity").unwrap().members,
        Some(Members::Choice {})
    );
    // The kinds of actor of the fixture city and of the reference town are declared too.
    for kind in ["abbey", "commune", "crown", "guild", "lord", "ward"] {
        assert!(actors.actors.get(kind).is_some(), "{kind}");
    }
}

#[test]
fn the_fixture_has_offices() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let actors = &ruleset.mechanisms.actors;
    let (kind, watch) = actors.office(&Id::new("watch").unwrap(), "office").unwrap();
    assert_eq!(kind.id.as_str(), "commune");
    assert!(
        matches!(&watch.filling, Filling::Draft { obligation } if obligation.as_str() == "watch")
    );
    let (kind, bishop) = actors
        .office(&Id::new("bishop").unwrap(), "office")
        .unwrap();
    assert_eq!(kind.id.as_str(), "church");
    assert_eq!(bishop.term, OfficeTerm::Life {});
    assert!(
        matches!(&bishop.keeps[..], [Kept::Household { institution }] if institution.as_str() == "chapter")
    );
    // The offices that the sections of society and work name are declared.
    for office in ["alderman", "bishop", "echevin", "juror", "watch"] {
        assert!(
            actors.office(&Id::new(office).unwrap(), "office").is_ok(),
            "{office}"
        );
    }
}

#[test]
fn the_fixture_has_funds() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let actors = &ruleset.mechanisms.actors;
    let id = |text: &str| Id::new(text).unwrap();
    let chamber = actors
        .fund(&id("commune"), &id("chamber"), "actor", "fund")
        .unwrap();
    assert_eq!(chamber.charges.iter().count(), 4);
    assert_eq!(
        chamber.surplus.last(),
        Some(&SurplusStep::Pass {
            fund: id("granary")
        })
    );
    let granary = actors
        .fund(&id("commune"), &id("granary"), "actor", "fund")
        .unwrap();
    let stock = granary.charges.get("stock").unwrap();
    assert_eq!(stock.amount, ChargeAmount::Remainder {});
    assert!(matches!(&stock.purpose, Purpose::Stock { rule } if rule.as_str() == "town-granary"));
    // The funds that the other sections name are declared.
    for (kind, fund) in [
        ("abbey", "cellarer"),
        ("bakers-guild", "box"),
        ("church", "chapter-chest"),
        ("church", "prebends"),
        ("commune", "box"),
        ("lordship", "chamber"),
    ] {
        assert!(
            actors.fund(&id(kind), &id(fund), "actor", "fund").is_ok(),
            "{kind} {fund}"
        );
    }
}

#[test]
fn the_fixture_has_rules_of_bodies() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let actors = &ruleset.mechanisms.actors.actors;
    let bakers = actors.get("bakers-guild").unwrap();
    let rules = bakers.rules.as_ref().unwrap();
    assert_eq!(rules.head.as_ref().map(Id::as_str), Some("bakers-master"));
    assert!(
        rules
            .entry
            .as_ref()
            .is_some_and(|entry| entry.descent && entry.purchase)
    );
    assert!(rules.work.as_ref().is_some_and(|work| work.no_night_work));
    assert!(
        bakers
            .authorisation
            .as_ref()
            .is_some_and(|authorisation| authorisation.dissolved.is_some())
    );
    assert_eq!(
        actors.get("guild").unwrap().authorisation,
        Some(Authorisation { dissolved: None })
    );
    let village = actors.get("village").unwrap().rules.as_ref().unwrap();
    assert_eq!(village.groups.as_ref().map(|groups| groups.get()), Some(10));
    assert_eq!(village.key, Some(Key::Assessment));
    assert_eq!(
        village.joint,
        Some(Joint {
            on_default: Defaulted::Forfeit
        })
    );
    let land = village.land.as_ref().unwrap();
    let reallotment = land.reallotment.as_ref().unwrap();
    assert_eq!(reallotment.years.get(), 12);
    assert_eq!(reallotment.land_kinds, [Id::new("arable").unwrap()]);
    assert_eq!(
        land.lets.as_ref().map(|lets| lets.tenure.as_str()),
        Some("lease")
    );
}

#[test]
fn the_fixture_has_tenures_kinds_of_owner_an_assessment_a_price_rule_grants_and_succession() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let holdings = &ruleset.mechanisms.holdings;
    let freehold = holdings.tenures.get("freehold").unwrap();
    assert_eq!(freehold.superior, Superior::NoOne {});
    assert_eq!(freehold.term, TenureTerm::Heritable {});
    assert!(freehold.holds(ObjectKind::RuralUnit));
    let villeinage = holdings.tenures.get("villeinage").unwrap();
    let sell = villeinage.rights.as_ref().unwrap().sell.as_ref().unwrap();
    assert_eq!(sell.get("granted"), Some(&true));
    assert_eq!(sell.get("none"), Some(&false));
    let fief = holdings.tenures.get("fief").unwrap();
    assert!(fief.held_of(&Id::new("crown").unwrap()));
    assert!(fief.admits_households());
    let lease = holdings.tenures.get("lease").unwrap();
    let TenureTerm::Years { years, start } = &lease.term else {
        panic!("a lease is for years");
    };
    assert_eq!(years.get(), 9);
    assert_eq!(start.as_ref().map(Id::as_str), Some("michaelmas"));
    let planting = holdings.tenures.get("lease-to-plant").unwrap();
    assert_eq!(planting.keeps.as_ref().unwrap().share.get(), 500);
    let burgage = holdings.tenures.get("burgage").unwrap();
    let divide = burgage.rights.as_ref().unwrap().divide.as_ref().unwrap();
    let Some(Floor::Frontage { at_least }) = &divide.floor else {
        panic!("a burgage is divided by frontage");
    };
    assert_eq!(at_least.get(), 4);
    let prebend = holdings.tenures.get("prebend").unwrap();
    assert_eq!(
        prebend.holders,
        [HolderKind::Member {
            actor_kind: Id::new("church").unwrap()
        }]
    );
    assert_eq!(prebend.portion.as_ref().unwrap().goods.len(), 2);
    assert_eq!(prebend.regrant, Some(Regrant::Bid {}.into()));
    let stock = holdings.tenures.get("lease-with-stock").unwrap();
    let capital = stock.capital.as_ref().unwrap();
    assert_eq!(capital.goods[1].allowed.as_ref().unwrap().get(), 50);
    assert_eq!(capital.shortfall, None);
    assert_eq!(burgage.upkeep, Some(Bearer::Creditor));
    let censive = holdings.tenures.get("censive").unwrap();
    assert_eq!(censive.levies, Some(Bearer::Superior));
    let forfeiture = censive.forfeiture.as_ref().unwrap();
    assert_eq!(forfeiture.arrears.as_ref().unwrap().get(), 3);
    assert_eq!(forfeiture.act.as_ref().unwrap().switch.as_str(), "charter");
    let regrant = censive.regrant.as_ref().unwrap();
    let Some(Regrant::Taker { years }) = regrant.get("declared") else {
        panic!("a dearth opens vacant censives to any taker");
    };
    assert_eq!(years.get(), 2);
    assert!(matches!(
        regrant.get("normal"),
        Some(Regrant::Let { lowered: Some(_) })
    ));
    assert!(
        fief.forfeiture
            .as_ref()
            .unwrap()
            .absence
            .as_ref()
            .unwrap()
            .substitute
    );
    assert!(holdings.owner_kinds.get("private-landlord").unwrap().lets);
    assert!(!holdings.owner_kinds.get("owner-occupied").unwrap().lets);
    let assessment = holdings.assessment.as_ref().unwrap();
    assert_eq!(assessment.denomination, AssessmentDenomination::Money {});
    let Survey::Yield { rates } = &assessment.survey else {
        panic!("the fixture rates land by its yield");
    };
    assert_eq!(rates[0].grade.as_ref().map(Id::as_str), Some("good"));
    assert_eq!(rates[1].rate.get(), 6000);
    assert!(assessment.survey.assesses_holdings());
    let Some(Surveys::Every { intervals }) = &assessment.surveys else {
        panic!("the fixture surveys at intervals");
    };
    assert_eq!(intervals[1].years.get(), 30);
    assert_eq!(assessment.cost.as_ref().unwrap().get(), 3);
    assert_eq!(assessment.official, [Id::new("lordship").unwrap()]);
    assert_eq!(assessment.bands[0].bands[3].at_least.get(), 120_000);
    let Some(PriceRule::Area { rates }) = &holdings.price else {
        panic!("the fixture prices holdings by area");
    };
    assert_eq!(rates[0].state, Some(State::Built));
    assert_eq!(rates[2].money.get().0, 480_000);
    assert_eq!(
        holdings.first_refusal.as_deref(),
        Some(&[Refusal::Kin, Refusal::Neighbours][..])
    );
    let censive_sale = holdings
        .tenures
        .get("censive")
        .unwrap()
        .sale
        .as_ref()
        .unwrap();
    assert_eq!(censive_sale.consent.as_ref().unwrap().refused.get(), 100);
    assert!(freehold.sale.as_ref().unwrap().licence.is_some());
    let knights_fee = holdings.grants.get("knights-fee").unwrap();
    assert_eq!(knights_fee.area.as_ref().unwrap().get(), 400_000);
    assert_eq!(knights_fee.occasion, None);
    let vineyard = holdings.grants.get("new-vineyard").unwrap();
    assert_eq!(vineyard.occasion, Some(Occasion::Made {}));
    assert!(vineyard.area.is_none());
    let fief_succession = fief.succession.as_ref().unwrap();
    assert_eq!(
        fief_succession.passes,
        Some(Passing::Whole {
            heir: OneHeir::EldestSon
        })
    );
    assert_eq!(fief_succession.age.as_ref().unwrap().get(), 21);
    assert_eq!(fief_succession.approval.as_ref().unwrap().refused.get(), 50);
    assert!(villeinage.succession.as_ref().unwrap().serves);
    assert_eq!(
        censive.succession.as_ref().unwrap().passes,
        Some(Passing::Divided {})
    );
    let estates = &holdings.succession;
    assert_eq!(estates.len(), 6);
    assert_eq!(estates[0].children, Children::EldestSon {});
    assert!(matches!(
        &estates[0].provisions[0].takes,
        Provided::Life { share } if share.get() == 333
    ));
    assert_eq!(estates[0].free.as_ref().unwrap().get(), 200);
    assert_eq!(estates[1].classes, [Id::new("artisan").unwrap()]);
    assert_eq!(
        estates[5].adoption.as_ref().unwrap().of,
        [Adoptee::YoungerSon, Adoptee::SonInLaw]
    );
    assert!(estates[5].undivided.is_some());
    assert!(matches!(
        fief_succession.minority,
        Some(Minority::Wardship { sale: Some(_) })
    ));
    assert_eq!(
        estates[0].portion.as_ref().unwrap().to,
        Portioned::Daughters
    );
    assert!(matches!(
        &estates[0].no_heir,
        NoHeir::Actor { actor_kind } if actor_kind.as_str() == "crown"
    ));
    assert_eq!(estates[2].master.as_ref().unwrap().get(), 333);
    assert_eq!(estates[2].no_heir, NoHeir::Master {});
    assert_eq!(estates[3].debts, Some(Debts::Estate));
    assert_eq!(
        estates[3].claim.as_ref().unwrap().actor_kind.as_str(),
        "lord"
    );
    assert_eq!(estates[4].no_heir, NoHeir::Body {});
    assert!(estates[5].portion.as_ref().unwrap().kept);
    assert_eq!(estates[5].payment.as_ref().unwrap().money.get().0, 2400);
    assert_eq!(
        estates[5].division.as_ref().unwrap().band.as_str(),
        "greater"
    );
    assert_eq!(estates[5].debts, Some(Debts::Full));
}

#[test]
fn the_fixture_has_levies() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let levies = &ruleset.mechanisms.levies.levies;
    assert_eq!(levies.len(), 43);
    let holdings = &ruleset.mechanisms.holdings;
    let tithe = levies.get("tithe").unwrap();
    assert!(tithe.due().is_some_and(|due| due.tenure.is_none()));
    assert!(tithe.received_by(&Id::new("abbey").unwrap(), holdings));
    assert!(tithe.received_by(&Id::new("church").unwrap(), holdings));
    let champart = levies.get("champart").unwrap().due().unwrap();
    assert_eq!(champart.standing_of, Some(StandingOf::Occupier));
    assert_eq!(champart.land_terms[0].land.as_str(), "vineyard");
    let DueAmount::Harvest { shares, after } = &champart.amount else {
        panic!("champart is a share of the harvest");
    };
    assert_eq!(shares.len(), 2);
    assert_eq!(after[0].as_str(), "tithe");
    let cens = levies.get("cens").unwrap();
    assert!(cens.actor_kind.is_none());
    assert!(cens.received_by(&Id::new("lord").unwrap(), holdings));
    assert!(!cens.received_by(&Id::new("lordship").unwrap(), holdings));
    let arrears = cens.due().unwrap().arrears.as_ref().unwrap();
    assert_eq!(
        arrears.remedies.as_ref().map(|rule| rule.as_str()),
        Some("distraint")
    );
    assert!(
        levies
            .get("house-rent")
            .unwrap()
            .received_by(&Id::new("commune").unwrap(), holdings)
    );
    let rent_charge = levies.get("rent-charge").unwrap().due().unwrap();
    assert!(
        rent_charge
            .charge
            .as_ref()
            .is_some_and(|charge| charge.redeemable)
    );
    assert!(matches!(tithe.remission[0], Remission::Loss { .. }));
    let tallage = levies.get("tallage").unwrap();
    let apportioned = tallage.apportioned().unwrap();
    assert_eq!(
        apportioned.community,
        Community::Bodies {
            actor_kind: Id::new("ward").unwrap(),
            key: Key::Households
        }
    );
    assert!(tallage.charged_on_holdings(holdings, &ruleset.mechanisms.actors));
    assert_eq!(tallage.answers, Some(Answers::Body));
    let ways = tallage.collection.as_ref().unwrap().get("").unwrap();
    assert_eq!(ways[0].way, Collection::Officers {});
    let poll = levies.get("poll-tax").unwrap();
    assert!(matches!(
        poll.direct().unwrap().payer,
        LevyPayer::Person { sex: Some(_), .. }
    ));
    assert_eq!(poll.answers, Some(Answers::Collector));
    assert!(!poll.charged_on_holdings(holdings, &ruleset.mechanisms.actors));
    assert_eq!(
        levies
            .get("subsidy")
            .unwrap()
            .apportioned()
            .unwrap()
            .assessors,
        Some(Assessors::Officers)
    );
    assert!(matches!(
        levies
            .get("brewing-licence")
            .unwrap()
            .direct()
            .unwrap()
            .gives,
        Some(Gives::Licence {})
    ));
    assert_eq!(tallage.surcharges.len(), 2);
    let liable = tallage.liable.as_ref().unwrap();
    assert_eq!(liable.key.as_ref().map(Id::as_str), Some("town-taille"));
    assert_eq!(liable.residence, Some(LiableResidence::Residents));
    assert_eq!(tallage.compliance.as_ref().map(Number::get), Some(900));
    assert_eq!(tallage.bounds.as_ref().unwrap().above.get(), 500);
    let aid = levies.get("aid").unwrap();
    assert_eq!(
        aid.occasion,
        Some(LevyOccasion::Scenario {
            event: Id::new("knighting-of-the-heir").unwrap()
        })
    );
    let fines = levies.get("court-fines").unwrap();
    assert_eq!(
        fines.payee,
        Some(LevyPayee::Office {
            office: Id::new("reeve").unwrap()
        })
    );
    assert_eq!(
        levies.get("subsidy").unwrap().occasion,
        Some(LevyOccasion::Deficit {})
    );
    let id = |text: &str| Id::new(text).unwrap();
    let heriot = levies.get("heriot").unwrap().event().unwrap();
    assert_eq!(
        heriot.rate,
        EventRate::BestBeast {
            goods: vec![id("ox"), id("sheep")]
        }
    );
    assert!(heriot.event.succession_to(&id("lease-with-stock")));
    let slave_sale = levies.get("slave-sale-tax").unwrap().event().unwrap();
    assert_eq!(slave_sale.payer, Some(EventPayer::Buyer));
    assert_eq!(
        levies.get("relief").unwrap().event().unwrap().event,
        LevyEvent::Succession {
            heir: Some(HeirKin::Collateral),
            tenures: vec![id("fief")]
        }
    );
    assert_eq!(
        levies.get("corvee-fine").unwrap().event().unwrap().event,
        LevyEvent::Default {}
    );
    let death_duty = levies.get("death-duty").unwrap();
    assert!(death_duty.event().unwrap().event.passes_estate());
    assert_eq!(
        death_duty.exemptions[0].by,
        Exempted::Kin {
            heir: HeirKin::Direct
        }
    );
    let toll = levies.get("river-toll").unwrap().event().unwrap();
    assert_eq!(toll.payer, Some(EventPayer::Carrier));
    assert!(toll.stations);
    assert_eq!(
        toll.event,
        LevyEvent::Passage {
            point: TollPoint::Leg {
                leg_kind: id("river")
            }
        }
    );
    assert_eq!(toll.schedule[0].factor.get(), 2000);
    let pontage = levies.get("pontage").unwrap().event().unwrap();
    assert_eq!(pontage.granted_to(), Some(&id("box")));
    assert_eq!(
        levies.get("sales-tax").unwrap().event().unwrap().event,
        LevyEvent::GoodsSale {
            sales: vec![SaleKind::Retail, SaleKind::Wholesale]
        }
    );
    let customs = levies.get("customs").unwrap().event().unwrap();
    assert_eq!(customs.schedule[0].direction, Some(Passage::Inward));
    let fee = levies.get("brewing-fee").unwrap().event().unwrap();
    assert!(fee.event.uses_facility(&id("brew-for-customers")));
    assert_eq!(
        fee.binding.as_ref().unwrap().users,
        vec![BoundUser::Household {}]
    );
}

#[test]
fn the_fixture_has_compulsory_purchases_and_sales() {
    let id = |text: &str| Id::new(text).unwrap();
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let levies = &ruleset.mechanisms.levies;
    assert_eq!(levies.compulsions.len(), 8);
    let purveyance = levies.compulsions.get("purveyance").unwrap();
    assert_eq!(purveyance.direction, CompulsionDirection::Purchase);
    assert_eq!(purveyance.quantity, CompulsoryQuantity::Need {});
    assert_eq!(
        purveyance.delivery.as_ref().unwrap().carriage,
        CarriageBearer::Party
    );
    assert_eq!(
        purveyance.commutation.as_ref().unwrap().levy,
        id("purveyance-composition")
    );
    let prise = levies.compulsions.get("prise").unwrap();
    assert!(prise.buys_from_importers_at(&[id("river-port")]));
    assert_eq!(
        levies
            .levies
            .get("customs")
            .unwrap()
            .event()
            .unwrap()
            .compulsion,
        Some(id("prise"))
    );
    let ale = levies.compulsions.get("ale-quota").unwrap();
    assert_eq!(ale.parties, CompulsoryParty::EveryHousehold {});
    assert_eq!(
        ale.during,
        Some(CompulsionPeriod::Campaign {
            campaign: id("siege")
        })
    );
    assert!(matches!(
        levies.compulsions.get("hospital-rye").unwrap().price,
        CompulsoryPrice::Nothing { .. }
    ));
}

#[test]
fn the_fixture_has_monopolies() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    let monopolies = &ruleset.mechanisms.levies.monopolies;
    assert_eq!(monopolies.len(), 2);
    let herring = monopolies.get("herring-staple").unwrap();
    assert_eq!(
        herring.supply[0],
        MonopolySupply::Producers {
            compulsion: id("herring-delivery")
        }
    );
    assert!(matches!(
        herring.channels[1],
        MonopolyChannel::Merchants { claim: true, .. }
    ));
    assert_eq!(herring.leak.as_ref().unwrap().source, LeakSource::HeldBack);
    let plough = monopolies.get("plough-forge").unwrap();
    assert_eq!(plough.set_purchase, Some(id("plough-issue")));
    assert_eq!(
        plough.channels[1],
        MonopolyChannel::Franchise {
            tenure: id("plough-franchise")
        }
    );
}

#[test]
fn the_fixture_has_distributions() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    let distributions = &ruleset.mechanisms.levies.distributions;
    assert_eq!(distributions.len(), 2);
    let dole = distributions.get("dole").unwrap();
    assert_eq!(dole.gives, Given::Good { good: id("wheat") });
    assert_eq!(dole.per, Per::Person);
    assert!(matches!(
        dole.form,
        DistributionForm::List {
            vacancy: Vacancy::Household,
            transferable: false,
            ..
        }
    ));
    assert!(matches!(dole.open, Some(Opening::Switch { .. })));
    assert!(dole.from_stock());
    let alms = distributions.get("lenten-alms").unwrap();
    assert_eq!(alms.gives, Given::Money {});
    assert!(alms.eligible.as_ref().unwrap().no_earner);
    assert!(!alms.from_stock());
}

#[test]
fn the_fixture_has_gifts() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    let gifts = &ruleset.mechanisms.levies.gifts;
    assert_eq!(gifts.len(), 9);
    let alms = gifts.get("alms").unwrap();
    assert_eq!(alms.amount, GiftAmount::Rung {});
    assert!(alms.paid_into(&id("church"), &id("chapter-chest")));
    let portion = gifts.get("soul-portion").unwrap();
    assert!(portion.of_free_part());
    assert_eq!(portion.occasion, Some(GiftOccasion::Death {}));
    assert!(portion.paid_into(&id("abbey"), &id("cellarer")));
    let GiftRecipient::Shares { shares } = &portion.recipient else {
        panic!("{:?}", portion.recipient);
    };
    assert!(matches!(shares[1].into, Some(GiftUse::Offices { .. })));
    let chantry = gifts.get("chantry").unwrap();
    assert!(matches!(
        chantry.kind,
        GiftKind::Endowment { holding: true, .. }
    ));
    assert_eq!(chantry.classes, vec![id("great")]);
    let feast = gifts.get("warden-feast").unwrap();
    assert!(feast.to_households_or_outside());
    assert!(matches!(
        feast.kind,
        GiftKind::Feast {
            status: Some(_),
            ..
        }
    ));
}

#[test]
fn the_fixture_has_remittances() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    let remittances = &ruleset.mechanisms.levies.remittances;
    assert_eq!(remittances.len(), 4);
    let farm = remittances.get("fee-farm").unwrap();
    assert_eq!(
        farm.stands_for,
        Some(StandsFor::Levies {
            levies: vec![id("tallage")]
        })
    );
    let arrears = farm.arrears.as_ref().unwrap();
    assert_eq!(arrears.office, Some(id("mayor")));
    assert_eq!(arrears.remedy, Some(RemittanceRemedy::Withdraw {}));
    let aid = remittances.get("lordship-aid").unwrap();
    assert!(matches!(aid.amount, RemittanceAmount::Official { .. }));
    assert_eq!(
        remittances.get("exchequer-transfer").unwrap().payer,
        RemittanceParty::Outside {}
    );
    let host = remittances.get("host-service").unwrap();
    assert!(host.in_labour());
    assert!(matches!(
        host.amount,
        RemittanceAmount::Call {
            institution: None,
            ..
        }
    ));
}

#[test]
fn the_fixture_has_kinds_of_loan() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    let loans = &ruleset.mechanisms.credit.loans;
    assert_eq!(loans.len(), 12);
    let seed = loans.get("seed-corn").unwrap();
    assert_eq!(
        seed.lender,
        Lender::Households {
            classes: vec![id("great")]
        }
    );
    assert_eq!(seed.reach, Some(LoanReach::Settlement));
    assert!(matches!(&seed.cap, Some(LoanCap::Bands { sums }) if sums.len() == 2));
    assert!(matches!(seed.charge, Some(LoanCharge::Term { .. })));
    assert_eq!(seed.overdue.as_ref().unwrap().share.get(), 50);
    let barn = loans.get("seed-from-the-barn").unwrap();
    assert!(matches!(&barn.lender, Lender::Stock { fund, .. } if fund.as_str() == "cellarer"));
    // The abbey lends to the commune, whose chamber services the debt, from its cellarer's fund,
    // which receives the charges.
    let abbey = loans.get("abbey-loan").unwrap();
    assert!(abbey.lent_from_fund(&id("abbey"), &id("cellarer")));
    assert!(abbey.borrowed_by_actor(&id("commune")));
    assert_eq!(abbey.term, Some(LoanTerm::Levy { levy: id("tithe") }));
    assert!(matches!(
        loans.get("shop-credit").unwrap().borrower,
        Borrower::Buyer { .. }
    ));
    assert!(matches!(
        loans.get("advance-on-cargo").unwrap().term,
        Some(LoanTerm::Shipment {
            lost: ShipmentLoss::Void,
            ..
        })
    ));
    assert_eq!(
        loans.get("life-annuity").unwrap().term,
        Some(LoanTerm::Life {})
    );
    // Seed corn stands over a failed harvest, and the abbey's loan is repaid from the tallage.
    assert_eq!(seed.relief.as_ref().unwrap().below.get(), 500);
    assert_eq!(seed.class, Some(RemissionClass::Subsistence));
    assert_eq!(seed.refusal.as_ref().map(|years| years.get()), Some(3));
    assert_eq!(
        abbey.repayment,
        Some(Repayment::Income {
            levy: id("tallage")
        })
    );
    assert!(loans.get("rente").unwrap().redeemable);
    // A rent charge is a due sold on a house to the chapter.
    let rent = loans.get("house-rent").unwrap();
    assert_eq!(rent.sold_due(), Some(&id("rent-charge")));
    assert!(!rent.lent_from_fund(&id("church"), &id("chapter-chest")));
    // An advance before the harvest is repaid in days of labour that a labour obligation owes.
    let advance = loans.get("harvest-advance").unwrap();
    assert!(matches!(
        &advance.repayment,
        Some(Repayment::Labour { group, .. }) if group.as_str() == "man"
    ));
    assert!(advance.borrowed_by_households());
    // The commune borrows by force and by notes on its chamber, and the abbey lends by force.
    let forced = loans.get("forced-loan").unwrap();
    assert!(matches!(
        &forced.lender,
        Lender::Compelled {
            take: ForcedTake::Bands { sums }
        } if sums.len() == 2
    ));
    assert!(forced.borrowed_by_actor(&id("commune")));
    let notes = loans.get("town-notes").unwrap();
    assert_eq!(
        notes.terms.redeemed.as_ref().unwrap().fund.as_str(),
        "chamber"
    );
    assert_eq!(
        notes.limit.as_ref().unwrap().yearly.as_ref().unwrap().get(),
        250
    );
    let dearth = loans.get("grain-in-dearth").unwrap();
    assert!(matches!(&dearth.borrower, Borrower::Compelled { sums } if sums.len() == 1));
    assert!(matches!(
        &dearth.limit,
        Some(LoanLimit { yearly: None, outstanding }) if outstanding.get() == 1000
    ));
    // The kinds of loan that the other sections name are declared.
    let markets = &ruleset.mechanisms.markets;
    let rule = markets
        .stockholding
        .as_ref()
        .unwrap()
        .rules
        .get("abbey-seed")
        .unwrap();
    assert!(matches!(
        rule.channel.as_ref().unwrap().branches().next(),
        Some(Channel::Loan { loan }) if loans.get(loan.as_str()).is_some()
    ));
}

#[test]
fn the_fixture_has_rules_of_default() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    let credit = &ruleset.mechanisms.credit;
    assert_eq!(credit.defaults.len(), 5);
    // The lord distrains on a tenant two terms in arrears, and may sell the holding.
    let distraint = credit.defaults.get("distraint").unwrap();
    assert!(matches!(&distraint.after, DefaultAfter::Terms { terms } if terms.get() == 2));
    assert!(distraint.seizes_holdings());
    // A peasant who does not repay seed corn loses the pledge, or a child to service.
    let foreclosure = credit.defaults.get("foreclosure").unwrap();
    assert!(matches!(&foreclosure.after, DefaultAfter::Days { days } if days.get() == 30));
    assert_eq!(foreclosure.steps[2], DefaultStep::Keep { excess: true });
    assert!(foreclosure.serves_under(&id("slavery")));
    // A rente cannot be enforced, and its buyer only refuses to lend again.
    let rente = credit.loans.get("rente").unwrap();
    assert_eq!(rente.on_default, Some(id("no-remedy")));
    assert_eq!(
        credit.defaults.get("no-remedy").unwrap().steps,
        [DefaultStep::Nothing {}]
    );
    let seed = credit.loans.get("seed-corn").unwrap();
    assert_eq!(seed.on_default, Some(id("foreclosure")));
    assert_eq!(seed.refusal.as_ref().map(|years| years.get()), Some(3));
}

#[test]
fn the_fixture_has_recourse_lists() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    let credit = &ruleset.mechanisms.credit;
    assert_eq!(credit.recourse.len(), 3);
    // A smallholder short of food draws on the grain kept back, sells grain, borrows the
    // abbey's seed and then pledges for seed corn, sends a child into service, and sells land.
    let smallholders = credit.recourse_of(&id("smallholder")).unwrap();
    assert!(matches!(
        &smallholders.steps[0],
        RecourseStep::Reserve { threshold: Some(RecourseThreshold::Food { days }) } if days.get() == 60
    ));
    assert!(smallholders.borrows_under(&id("seed-from-the-barn")));
    assert_eq!(
        smallholders.steps[6],
        RecourseStep::Holding {
            part: true,
            threshold: None
        }
    );
    // A smallholder leaves after two terms in arrears, and its debts are struck out in ten years.
    assert!(matches!(
        smallholders.steps.last(),
        Some(RecourseStep::Leave {
            struck_out: Some(years),
            threshold: Some(RecourseThreshold::Arrears { terms }),
        }) if years.get() == 10 && terms.get() == 2
    ));
    // A labourer sells a child, or itself, into slavery before it leaves.
    let labourers = credit.recourse_of(&id("labourer")).unwrap();
    assert!(labourers.binds_under(&id("slavery")));
    // An artisan lets levies fall into arrears first, then loans, and dues last.
    let artisans = credit.recourse_of(&id("artisan")).unwrap();
    assert!(matches!(
        &artisans.steps[2],
        RecourseStep::Arrears { order, .. }
        if *order == [ObligationKind::Levies, ObligationKind::Loans]
    ));
    assert!(credit.recourse_of(&id("great")).is_none());
}

#[test]
fn the_fixture_has_deficit_rules() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    let mechanisms = &ruleset.mechanisms;
    let credit = &mechanisms.credit;
    assert_eq!(credit.deficits.len(), 5);
    // The town draws its reserve and borrows from its granary before it borrows, by force or by
    // notes if need be, and sells the freedom.
    let town = credit.deficits.get("town-recourse").unwrap();
    assert_eq!(
        town.steps[1],
        DeficitStep::Transfer {
            fund: id("granary")
        }
    );
    assert!(town.borrows_under(&id("forced-loan")));
    assert!(town.borrows_under(&id("town-notes")));
    assert!(matches!(
        &town.steps[5],
        DeficitStep::Status { status, yearly } if status.as_str() == "burgess" && yearly.get() == 4
    ));
    // The crown lays a subsidy, and the lord raises its rates.
    assert!(
        credit
            .deficits
            .get("crown-recourse")
            .unwrap()
            .lays(&id("subsidy"))
    );
    assert!(
        credit
            .deficits
            .get("lord-recourse")
            .unwrap()
            .raises(&id("lords-rates"))
    );
    // The granary, which the town borrows from, follows its own rule and sells its grain.
    let commune = mechanisms.actors.actors.get("commune").unwrap();
    for (fund, rule) in [
        ("chamber", "town-recourse"),
        ("granary", "granary-recourse"),
    ] {
        assert_eq!(commune.funds.get(fund).unwrap().deficit, Some(id(rule)));
    }
    assert!(
        credit
            .deficits
            .get("granary-recourse")
            .unwrap()
            .has_step("stock")
    );
}

#[test]
fn the_fixture_has_acts_of_remission() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    let mechanisms = &ruleset.mechanisms;
    let credit = &mechanisms.credit;
    assert_eq!(credit.acts.len(), 2);
    // The crown's jubilee, at a new reign, a dearth or by command, voids loans for food and
    // seed and the sale on credit of wine, remits the aid, frees debt slaves and returns
    // holdings sold in distress unless the buyer pays half their value to keep them.
    let jubilee = credit.acts.get("jubilee").unwrap();
    assert_eq!(jubilee.prompts[0], ActPrompt::Accession {});
    assert_eq!(jubilee.interval.as_ref().unwrap().get(), 10);
    let loans = jubilee.loans.as_ref().unwrap();
    assert_eq!(loans.kinds, [id("shop-credit")]);
    assert_eq!(loans.classes, [RemissionClass::Subsistence]);
    assert!(jubilee.remits(&id("aid")));
    assert!(jubilee.releases(&id("slavery")));
    assert_eq!(
        jubilee
            .holdings
            .as_ref()
            .unwrap()
            .keep
            .as_ref()
            .unwrap()
            .get(),
        500
    );
    let release = mechanisms
        .society
        .transitions
        .get("release-from-debt")
        .unwrap();
    assert_eq!(release.prompt.remitted_by(), Some(&id("jubilee")));
    // The lord forgives a term of champart to his serfs when he succeeds.
    let grace = credit.acts.get("lords-grace").unwrap();
    assert_eq!(grace.statuses, [id("serf")]);
    assert!(grace.remits(&id("champart")));
}

#[test]
fn the_fixture_has_rules_of_security() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    let credit = &ruleset.mechanisms.credit;
    assert_eq!(credit.securities.len(), 5);
    // A peasant offers the coming crop first, then the holding, then a child, then sureties.
    let peasant = credit.securities.get("peasant-pledge").unwrap();
    assert!(
        matches!(&peasant.offers[0], Offer::Crop { crop, share: Some(share) }
        if crop.as_str() == "wheat" && share.get() == 500)
    );
    assert!(matches!(
        &peasant.offers[1],
        Offer::Possession { tenant: true, redeem: Some(years), .. } if years.get() == 3
    ));
    assert!(peasant.hands_over_holdings());
    assert!(peasant.pledges_into(&id("slavery")));
    assert!(!peasant.pledges_under(&id("slavery")));
    assert!(matches!(&peasant.offers[4], Offer::Sureties { count } if count.get() == 2));
    let tithing = credit.securities.get("tithing").unwrap();
    assert_eq!(
        tithing.offers[0],
        Offer::Guarantee {
            actor_kind: id("village"),
            group: true
        }
    );
    let merchant = credit.securities.get("merchant-pledge").unwrap();
    assert!(
        matches!(&merchant.offers[0], Offer::Pawn { goods, days, .. }
        if goods.len() == 1 && days.get() == 365)
    );
    assert!(merchant.pledges_under(&id("slavery")));
    assert!(!merchant.hands_over_holdings());
    // The kinds of loan and the farmer's debt name their rules of security.
    let loans = &credit.loans;
    assert_eq!(
        loans.get("seed-corn").unwrap().security,
        Some(id("peasant-pledge"))
    );
    assert_eq!(
        loans.get("life-annuity").unwrap().security,
        Some(id("town-revenue"))
    );
    let collection = ruleset
        .mechanisms
        .levies
        .levies
        .iter()
        .filter_map(|levy| levy.collection.as_ref())
        .flat_map(|collection| collection.branches())
        .flatten()
        .find_map(|collecting| match &collecting.way {
            Collection::Farm { owes, .. } => owes.as_ref(),
            _ => None,
        });
    assert_eq!(
        collection,
        Some(&FarmDebt {
            security: id("farmer-sureties"),
            on_default: Some(id("farm-default")),
        })
    );
}

#[test]
fn the_fixture_has_kinds_of_work() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    let settlements = &ruleset.mechanisms.settlements;
    assert_eq!(settlements.materials.len(), 6);
    assert_eq!(
        settlements.material(&id("timber"), "").unwrap().parts,
        [Part::Roof, Part::Wall]
    );
    assert_eq!(settlements.works.len(), 25);
    assert_eq!(
        settlements.work(&id("cesspit"), "").unwrap().form,
        WorkForm::Point {}
    );
    let ranks: Vec<_> = settlements
        .street_ranks
        .iter()
        .map(|rank| rank.id.as_str())
        .collect();
    assert_eq!(ranks, ["main", "street", "lane"]);
    let row = settlements.building_type(&id("row-house"), "").unwrap();
    assert_eq!((row.storeys.least.get(), row.storeys.most.get()), (1, 3));
    assert_eq!(row.roof.default, id("thatch"));
    assert_eq!(row.wall.allowed, [id("wattle-and-daub"), id("timber")]);
    assert!(row.has_share(&id("room")) && !row.has_share(&id("bed")));
    let hotel = settlements.building_type(&id("hotel"), "").unwrap();
    assert_eq!(hotel.stores[1].count.as_ref().map(Number::get), Some(2));
    let baths = settlements.building_type(&id("bathhouse"), "").unwrap();
    assert_eq!(baths.flows[0].capacity.get(), Quantity(60_000));
    assert_eq!(
        settlements.work(&id("bridge"), "").unwrap().form,
        WorkForm::Segment {}
    );
    assert!(settlements.building_type(&id("town-wall"), "").is_err());
    let town_house = settlements.work(&id("town-house"), "").unwrap();
    assert_eq!(town_house.cost.unit, WorkUnit::Each);
    assert_eq!(town_house.cost.goods[0].material, Some(id("thatch")));
    assert_eq!(town_house.cost.season, Some(id("spring")));
    assert_eq!(town_house.keeper, Keeper::Holder {});
    assert!(town_house.started_by.contains(&Starter::Private));
    let house = settlements.building_type(&id("town-house"), "").unwrap();
    assert_eq!(house.ruin.years[1].years.get(), 60);
    let cottage = settlements.work(&id("cottage"), "").unwrap();
    assert!(
        matches!(&cottage.upkeep, Some(Outlay::Fixed { goods, labour }) if goods.len() == 1 && labour.len() == 1)
    );
    let wall = settlements.work(&id("town-wall"), "").unwrap();
    assert_eq!(wall.cost.unit, WorkUnit::Metre);
    assert!(matches!(
        wall.labour_sources[1],
        LabourSupply::Hungry { .. }
    ));
    assert_eq!(
        settlements.work(&id("bridge"), "").unwrap().keeper,
        Keeper::Fund {
            actor_kind: id("commune"),
            fund: id("chamber"),
            otherwise: None,
        }
    );
    assert_eq!(
        settlements.work(&id("causeway"), "").unwrap().keeper,
        Keeper::Frontage {}
    );
    assert_eq!(wall.effects, [Effect::Enclosure {}]);
    assert_eq!(
        settlements.work(&id("bridge"), "").unwrap().effects,
        [Effect::Route {
            leg_kind: Some(id("road")),
            capacity: None,
            time: None,
            closes: true
        }]
    );
    let paving = settlements.work(&id("paving"), "").unwrap();
    assert!(matches!(
        &paving.effects[1],
        Effect::Mitigation { field, share } if *field == id("contamination") && share.get() == 400
    ));
    assert!(
        settlements
            .work(&id("gate"), "")
            .unwrap()
            .effects
            .is_empty()
    );
    let market = settlements.work(&id("market-place"), "").unwrap();
    assert!(market.stands_on_parcel() && market.building().is_none());
    assert_eq!(market.establishments(), [id("market")]);
    assert!(
        !settlements
            .work(&id("gate"), "")
            .unwrap()
            .stands_on_parcel()
    );
    // The kinds of work that the other sections name are declared.
    let toll = ruleset
        .mechanisms
        .levies
        .levies
        .iter()
        .find_map(|levy| match &levy.base {
            LevyBase::Event(event) => match &event.event {
                LevyEvent::Passage {
                    point: TollPoint::Work { work },
                } => Some(work.clone()),
                _ => None,
            },
            _ => None,
        })
        .unwrap();
    assert!(settlements.work(&toll, "").is_ok());
    let chapter = ruleset
        .mechanisms
        .work
        .institutional_households
        .get("chapter")
        .unwrap();
    assert!(
        settlements
            .building_type(chapter.building.as_ref().unwrap(), "")
            .is_ok()
    );
}

#[test]
fn a_missing_directory_is_reported() {
    let error = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/no-such-ruleset"));
    assert_eq!(
        error.unwrap_err(),
        LoadError::Read {
            file: ".".to_owned(),
            message: "the ruleset directory does not exist".to_owned(),
        }
    );
}

#[test]
fn the_checked_in_schema_is_current() {
    let path: PathBuf = manifest_dir().join("../../schema/ruleset-v1.json");
    let text = schema_text();
    if std::env::var_os("TENURE_UPDATE_FIXTURES").is_some_and(|v| v == "1") {
        std::fs::write(&path, &text).unwrap();
    }
    let expected = std::fs::read(&path).unwrap();
    assert!(
        expected == text.as_bytes(),
        "the schema differs from {}; run with TENURE_UPDATE_FIXTURES=1 to rewrite it",
        path.display()
    );
}

#[test]
fn the_fixture_has_standings_and_kinds_of_settlement() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    let settlements = &ruleset.mechanisms.settlements;
    assert_eq!(settlements.standings.len(), 3);
    let charter = settlements.standing(&id("charter"), "").unwrap();
    assert_eq!(charter.held, [id("granted")]);
    assert_eq!(charter.scope, StandingScope::Settlement);
    assert!(charter.suburbs);
    assert_eq!(charter.grantor, Some(id("crown")));
    assert_eq!(
        charter.grantee,
        Some(Grantee::Actor {
            actor_kind: id("commune")
        })
    );
    assert_eq!(charter.gained.len(), 1);
    let franchise = settlements.standing(&id("franchise"), "").unwrap();
    assert_eq!(franchise.gained, [Gain::Foundation {}]);
    assert_eq!(charter.player, [PlayerRole::Seek]);
    let market = settlements.standing(&id("market-right"), "").unwrap();
    assert_eq!(
        market.radius.as_ref().map(|radius| radius.get()),
        Some(10000)
    );
    assert_eq!(
        market.gained[1],
        Gain::Work {
            work: id("market-place")
        }
    );
    assert_eq!(market.lost[1], Loss::Work {});
    let kinds: Vec<_> = settlements
        .settlement_kinds
        .iter()
        .map(|kind| kind.id.as_str())
        .collect();
    assert_eq!(kinds, ["city", "town", "market-town", "village"]);
    assert!(
        settlements
            .settlement_kinds
            .get("village")
            .unwrap()
            .standings
            .is_empty()
    );
    let lords_grace = ruleset.mechanisms.credit.acts.get("lords-grace").unwrap();
    assert_eq!(lords_grace.settlement_kinds, [id("village")]);
}

#[test]
fn the_fixture_has_building_rules() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    let rules = &ruleset.mechanisms.settlements.building_rules;
    assert_eq!(rules.len(), 2);
    let lords = rules.get("lords-rule").unwrap();
    assert_eq!(
        lords.over,
        RuleScope::Jurisdiction {
            actor_kind: id("lordship")
        }
    );
    assert_eq!(lords.limits.as_ref().unwrap().barred, [id("cesspit")]);
    assert_eq!(lords.changes[0].change, Change::Divide);
    assert_eq!(lords.changes[0].consent, Some(id("lordship")));
    assert_eq!(lords.changes[0].levy, Some(id("lods")));
    let town = rules.get("town-ordinance").unwrap();
    assert_eq!(
        town.over,
        RuleScope::Standing {
            standing: id("charter")
        }
    );
    let limits = town.limits.as_ref().unwrap();
    assert_eq!(limits.heights[1].rank, id("lane"));
    assert_eq!(
        limits.heights[1].centimetres.as_ref().map(|c| c.get()),
        Some(900)
    );
    assert_eq!(limits.statuses[0].bays.as_ref().map(|b| b.get()), Some(3));
    assert_eq!(limits.fronts[0].work, id("paving"));
    assert!(matches!(limits.separation, Some(Separation::Gap { .. })));
    assert_eq!(limits.distances[0].decimetres.get(), 20);
    assert_eq!(limits.equipment[1].by, KeptBy::Ward);
    assert!(!town.changes[1].allowed);
    assert!(town.changes[3].security);
    let encroachment = town.encroachment.as_ref().unwrap();
    assert_eq!(encroachment.streets[0].floor.get(), 30);
    assert_eq!(encroachment.ground.as_ref().unwrap().share.get(), 100);
    assert!(matches!(
        town.after_hazard,
        Some(AfterHazard::Replan {
            compensation: true,
            ..
        })
    ));
    assert_eq!(town.compliance.as_ref().map(|c| c.get()), Some(700));
}

#[test]
fn the_fixture_has_foundations() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    let foundations = &ruleset.mechanisms.settlements.foundations;
    assert_eq!(foundations.len(), 2);
    let town = foundations.get("new-town").unwrap();
    assert_eq!(town.founder, id("lord"));
    assert_eq!(town.founds, StandingScope::Settlement);
    assert_eq!(town.partners[0].share.get(), 500);
    assert!(matches!(&town.agent, Some(Agent::Headship { office, .. }) if *office == id("mayor")));
    assert_eq!(town.land[1], FoundingLand::Taken { admitted: true });
    let layout = town.layout.as_ref().unwrap();
    assert_eq!(layout.grid.as_ref().map(|grid| grid.get()), Some(200));
    let lots = layout.lots.as_ref().unwrap();
    assert_eq!(lots.unit, LotUnit::House);
    assert_eq!(lots.quarters[0].status, id("burgess"));
    assert_eq!(layout.reserved, [id("market-place"), id("house")]);
    let package = town.package.as_ref().unwrap();
    assert_eq!(package.standings, [id("franchise")]);
    assert_eq!(
        package.exemption.as_ref().map(|years| years.get()),
        Some(10)
    );
    let outlay = town.outlay.as_ref().unwrap();
    assert_eq!(outlay.works[1].count.get(), 2);
    assert_eq!(outlay.clear[0].conversion, id("enclose"));
    assert_eq!(
        town.settlers[1],
        Settlers::Trades {
            occupations: vec![id("smith"), id("weaver")]
        }
    );
    assert_eq!(town.allotment, Some(Allotment::Arrival));
    let colony = foundations.get("veterans-colony").unwrap();
    assert!(colony.when.is_some());
    assert_eq!(colony.founds, StandingScope::RuralUnit);
    assert_eq!(colony.settlers[2], Settlers::Movement {});
    assert_eq!(colony.allotment, Some(Allotment::Rank));
}

#[test]
fn the_fixture_has_a_private_building_rule() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    let rule = ruleset
        .mechanisms
        .settlements
        .private_building
        .as_ref()
        .unwrap();
    assert_eq!(rule.months.get(), 6);
    assert_eq!(rule.payback.get(), 12);
    assert_eq!(rule.households, [id("great")]);
    assert_eq!(rule.actors, [id("abbey")]);
    assert!(rule.tenants);
    assert_eq!(rule.sites[0], Site::DivideBuilding);
    assert_eq!(rule.sites.len(), 7);
    let homes = rule.own_homes.as_ref().unwrap();
    assert_eq!(homes.classes, [id("notable")]);
    assert_eq!(homes.months.get(), 6);
    assert!(homes.sitting_tenants);
    let surplus = rule.surplus.as_ref().unwrap();
    assert_eq!(surplus.months.get(), 24);
    assert_eq!(surplus.responses[1].response, Response::Join);
    let establishments = rule.establishments.as_ref().unwrap();
    assert_eq!(establishments.distance.get(), 400);
    assert!(establishments.markets);
}

#[test]
fn the_fixture_has_water_networks() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    let water = ruleset.mechanisms.settlements.water.as_ref().unwrap();
    assert_eq!(water.kinds.len(), 11);
    assert_eq!(
        water.kinds.get("well").unwrap().role,
        WaterRole::Source {
            drinkable: true,
            well: true
        }
    );
    let WaterRole::Channel {
        loss,
        staffed,
        navigation,
    } = &water.kinds.get("aqueduct").unwrap().role
    else {
        panic!("the aqueduct is a channel");
    };
    assert_eq!(loss.as_ref().map(|loss| loss.get()), Some(100));
    assert_eq!(staffed.as_ref().unwrap().occupation, id("labourer"));
    assert!(navigation.is_none());
    assert!(matches!(
        &water.kinds.get("canal").unwrap().role,
        WaterRole::Channel { navigation: Some(navigation), .. } if navigation.leg_kind == id("canal")
    ));
    assert!(matches!(
        water.allotment,
        Some(WaterAllotment::Priority { ref classes }) if classes.len() == 3
    ));
    assert!(water.turns);
    let grants = water.grants.as_ref().unwrap();
    assert_eq!(grants.fee, Some(id("water-grant")));
    assert_eq!(grants.lapses.len(), 2);
    assert_eq!(water.fees, [id("water-rate")]);
    assert_eq!(water.cut.len(), 3);
}
