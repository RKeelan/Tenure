//! Tests of which features of a city are facilities.

use std::sync::Arc;

use tenure_core::fixed::Quantity;
use tenure_core::layers::Shape;
use tenure_core::layers::cadastre::{CityBlock, CityBlockRecord, Parcel, ParcelRecord};
use tenure_core::layers::structures::{Structure, StructureRecord};
use tenure_core::layers::water::{Water, WaterRecord};
use tenure_core::ruleset::mechanisms::Declarations;
use tenure_core::ruleset::settlements::{OutletClass, OutletServes, WaterKind, WaterRole};
use tenure_core::table::Slots;

use super::super::kinds::middle;
use super::*;

/// The ruleset of a reference town.
fn reference(name: &str) -> Ruleset {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    Ruleset::read_dir(&root.join("../../rulesets").join(name)).unwrap()
}

fn square(x: i32, y: i32, side: i32) -> Vec<Point> {
    let corners = [(x, y), (x + side, y), (x + side, y + side), (x, y + side)];
    corners.map(|(x, y)| Point::new(x, y)).to_vec()
}

/// A water feature's identifier, its kind, the kinds of work that it is, and its place.
type Feature<'a> = (&'a str, &'a str, &'a [&'a str], (i32, i32));

/// A street 100 m long with a parcel 5 m north of it, a building of the kind `building` on the
/// parcel, and the features of `water`.
fn city(building: &str, water: &[Feature<'_>]) -> PhysicalLayers {
    city_with(1, building, water)
}

/// The same with `parcels` copies of the parcel, of which that with the building is the first.
fn city_with(parcels: usize, building: &str, water: &[Feature<'_>]) -> PhysicalLayers {
    let mut draft = Draft::default();
    draft.node("a", 0, 0);
    draft.node("b", 1000, 0);
    draft.street("street", "a", "b", "road");
    let block = CityBlockRecord {
        generation: 0,
        ring: square(100, 50, 300),
    };
    draft.add::<CityBlock>(id("block"), block);
    let parcel = ParcelRecord {
        city_block: id("block"),
        frontage: Vec::new(),
        ring: square(100, 50, 200),
        points: Vec::new(),
    };
    draft.add::<Parcel>(id("parcel"), parcel.clone());
    for n in 1..parcels {
        draft.add::<Parcel>(id(&format!("parcel-{n:02}")), parcel.clone());
    }
    let building = StructureRecord {
        parcel: id("parcel"),
        kind: id(building),
        roof: None,
        wall: None,
        height: 500,
        entrances: Vec::new(),
        footprint: square(110, 60, 100),
    };
    draft.add::<Structure>(id("building"), building);
    for (name, kind, works, (x, y)) in water {
        let record = WaterRecord {
            kind: id(kind),
            works: works.iter().map(|work| id(work)).collect(),
            fed_by: Vec::new(),
            at: Some(Point::new(*x, *y)),
            line: None,
            width: None,
            ring: None,
        };
        draft.add::<Water>(id(name), record);
    }
    draft.finish()
}

/// The facilities that anyone may use, for each flow good by the good's identifier, each by its
/// own.
fn facilities(ruleset: &Ruleset, city: &PhysicalLayers) -> Vec<(String, Vec<(String, Facility)>)> {
    let kinds = FacilityKind::read_all(ruleset, city).unwrap();
    let named = kinds.into_iter().map(|kind| {
        let good = ruleset.mechanisms.goods.goods.iter().nth(kind.good.into());
        let facilities = kind.facilities.into_iter().map(|facility| {
            let id = match facility.feature {
                FacilityFeature::Water(water) => city.water.id(water),
                FacilityFeature::Building(building) => city.structures.id(building),
            };
            (id.unwrap().to_string(), facility)
        });
        (good.unwrap().id.to_string(), facilities.collect())
    });
    named.collect()
}

#[test]
fn wells_public_outlets_and_buildings_with_a_flow_are_facilities() {
    let water = [
        ("well", "well", &["well"][..], (500, 40)),
        ("fountain", "fountain", &[][..], (300, -20)),
        ("spring", "spring", &[][..], (600, 40)),
        ("river", "river", &[][..], (700, 40)),
        ("pond", "pond", &[][..], (800, 40)),
        // It serves the good of a bath, but only an institution.
        ("cistern", "bath-cistern", &[][..], (900, 40)),
    ];
    let city = city("bathhouse", &water);
    let found = facilities(&ruleset(), &city);
    let names = |good: &str| -> Vec<&str> {
        let (_, facilities) = found.iter().find(|(id, _)| id == good).unwrap();
        facilities.iter().map(|(id, _)| id.as_str()).collect()
    };
    // Every flow good has a kind, in the order of the goods, though it has no facility.
    let goods: Vec<_> = found.iter().map(|(good, _)| good.as_str()).collect();
    assert_eq!(goods, ["well-water", "midwifery", "bath"]);
    assert_eq!(names("well-water"), ["fountain", "well"]);
    assert!(names("midwifery").is_empty());
    // A bath is a visit, which no well provides, though an outlet serves it.
    assert_eq!(names("bath"), ["building"]);

    let capacities = |good: usize| -> Vec<_> {
        let facilities = found[good].1.iter();
        facilities.map(|(_, facility)| facility.capacity).collect()
    };
    assert_eq!(capacities(0), [None, None]);
    assert_eq!(capacities(2), [Some(Quantity(60_000))]);

    let kinds = FacilityKind::read_all(&ruleset(), &city).unwrap();
    let access = FacilityAccess::of_kinds(&kinds, &city, &network(&city), &Alone);
    let places: Vec<_> = access.iter().map(|kind| &kind.places[..]).collect();
    let street = city.streets.segments.handle("street").unwrap();
    let place = |offset, aside| {
        let at = Point::new(offset, 0);
        let site = Site::Segment(street, offset as u32);
        Some(Place { site, at, aside })
    };
    // Without an entrance or a frontage, the nearest point of the street serves the building.
    let bath = place(160, 110);
    assert_eq!(
        places,
        [&[place(300, 20), place(500, 40)][..], &[], &[bath]]
    );
}

#[test]
fn a_well_that_a_holder_keeps_is_that_of_the_parcel_it_stands_on() {
    let ruleset = reference("high-medieval-france");
    let water = [
        ("edge", "well", &["well"][..], (300, 100)),
        ("public", "public-well", &["public-well"][..], (150, 200)),
        ("stray", "well", &["well"][..], (500, 200)),
        ("yard", "well", &["well"][..], (150, 200)),
    ];
    let city = city("house", &water);
    let kinds = FacilityKind::read_all(&ruleset, &city).unwrap();
    let [kind] = &kinds[..] else {
        panic!("water is the only flow good");
    };
    let parcel = city.cadastre.parcels.handle("parcel").unwrap();
    let own = |name: &str, x, y| OwnWell {
        parcel,
        water: city.water.handle(name).unwrap(),
        at: Point::new(x, y),
    };
    let expected = [own("edge", 300, 100), own("yard", 150, 200)];
    assert_eq!(kind.own_wells[..], expected);
    // Nobody holds the land that the stray one is on.
    let shared = facilities(&ruleset, &city).remove(0).1;
    let shared: Vec<_> = shared.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(shared, ["public", "stray"]);
}

#[test]
fn the_steps_to_find_the_parcels_of_wells_are_limited() {
    let ruleset = reference("high-medieval-france");
    // A hundred wells on a hundred copies of one parcel, which take a step for each box, four for
    // each ring, and two for the rows of the index.
    let names: Vec<_> = (0..100).map(|n| format!("yard-{n:02}")).collect();
    let wells = names.iter();
    let wells = wells.map(|name| (name.as_str(), "well", &["well"][..], (150, 200)));
    let city = city_with(100, "house", &wells.collect::<Vec<_>>());
    let steps = 100 * (100 * 5 + 2);
    let kinds = FacilityKind::read_within(&ruleset, &city, steps).unwrap();
    let first = city.cadastre.parcels.handle("parcel").unwrap();
    assert_eq!(kinds[0].own_wells.len(), 100);
    assert!(kinds[0].own_wells.iter().all(|well| well.parcel == first));
    let error = FacilityKind::read_within(&ruleset, &city, steps - 1).unwrap_err();
    assert_eq!(error, FacilitiesError::TooManyParcels);
    let expected = "finding the parcels that wells stand on takes too long, since too many parcels \
                    overlap or are close together";
    assert_eq!(error.to_string(), expected);
}

#[test]
fn the_goods_that_wells_provide_share_one_list_of_them() {
    let mut ruleset = reference("high-medieval-france");
    let goods = &mut ruleset.mechanisms.goods.goods;
    let mut washing = goods.iter().find(|good| good.is_flow()).unwrap().clone();
    washing.id = id("washing-water");
    *goods = Declarations::new(goods.iter().cloned().chain([washing]).collect()).unwrap();
    let rules = ruleset.mechanisms.settlements.water.as_mut().unwrap();
    let outlet = WaterKind {
        id: id("wash-house"),
        role: WaterRole::Outlet {
            serves: OutletServes::Facility {
                good: id("washing-water"),
                drawn: true,
            },
            class: OutletClass::Public,
        },
    };
    rules.kinds = Declarations::new(rules.kinds.iter().cloned().chain([outlet]).collect()).unwrap();
    let city = city("house", &[("yard", "well", &["well"][..], (150, 200))]);
    let kinds = FacilityKind::read_all(&ruleset, &city).unwrap();
    let [drinking, washing] = &kinds[..] else {
        panic!("there are two flow goods");
    };
    assert_eq!(drinking.own_wells.len(), 1);
    assert!(Arc::ptr_eq(&drinking.own_wells, &washing.own_wells));
}

#[test]
fn a_well_whose_water_is_not_drinkable_is_not_a_facility() {
    let mut ruleset = ruleset();
    let rules = ruleset.mechanisms.settlements.water.as_mut().unwrap();
    let kinds = rules.kinds.iter().cloned().map(|mut kind| {
        if kind.id.as_str() == "well" {
            kind.role = WaterRole::Source {
                drinkable: false,
                well: true,
            };
        }
        kind
    });
    rules.kinds = Declarations::new(kinds.collect()).unwrap();
    // The brackish well is beside the house, and the fountain farther away.
    let water = [
        ("brackish", "well", &["well"][..], (150, 40)),
        ("fountain", "fountain", &[][..], (900, 40)),
    ];
    let found = facilities(&ruleset, &city("house", &water));
    let found: Vec<_> = found[0].1.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(found, ["fountain"]);
}

#[test]
fn a_kind_has_no_more_facilities_that_anyone_may_use_than_can_be_numbered() {
    let facility = Facility {
        feature: FacilityFeature::Water(Slots::new().allocate()),
        capacity: None,
    };
    let kind = |count| FacilityKind::new(0, &id("water"), vec![facility; count], Arc::default());
    assert!(kind(65_535).is_ok());
    let error = kind(65_536).unwrap_err();
    let expected = "the city has 65536 facilities that provide `water`, and a run has room for \
                    65535";
    assert_eq!(error.to_string(), expected);
}

#[test]
fn households_fetch_nothing_from_the_tanks_and_pipes_of_a_roman_town() {
    let kinds = [
        "bath-pipe",
        "distribution-tank",
        "fountain",
        "imperial-tank",
        "private-pipe",
        "street-basin",
        "water-tower",
    ];
    let water = kinds.map(|kind| (kind, kind, &[][..], (500, 40)));
    let found = facilities(&reference("imperial-rome"), &city("shop", &water));
    let [(_, found)] = &found[..] else {
        panic!("water is the only flow good");
    };
    let names: Vec<_> = found.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(names, ["fountain", "street-basin"]);
}

#[test]
fn a_ruleset_without_water_has_no_wells() {
    let mut ruleset = ruleset();
    ruleset.mechanisms.settlements.water = None;
    let city = city("house", &[("well", "well", &["well"][..], (500, 40))]);
    let found = facilities(&ruleset, &city);
    assert!(found.iter().all(|(_, facilities)| facilities.is_empty()));
}

#[test]
fn a_feature_stands_at_its_point_the_end_of_its_line_or_the_middle_of_its_area() {
    let point = Point::new(3, 4);
    assert_eq!(middle(&Shape::Point(point)), Some(point));
    let line = vec![Point::new(0, 0), point];
    assert_eq!(middle(&Shape::Line { line, width: 5 }), Some(point));
    let ring = square(0, 0, 10);
    assert_eq!(middle(&Shape::Area(ring)), Some(Point::new(5, 5)));
}

#[test]
fn a_point_is_placed_on_the_nearest_segment_however_far_it_is() {
    let mut draft = Draft::default();
    draft.node("a", 0, 0);
    draft.node("b", 1000, 0);
    draft.node("c", 0, 900);
    draft.node("d", 1000, 900);
    draft.street("north", "c", "d", "road");
    draft.street("south", "a", "b", "road");
    let city = draft.finish();
    let points = [
        (200, 440),
        (200, 460),
        (200, 450),
        (200, 30_000),
        (1300, -400),
    ];
    let points = points.map(|(x, y)| Point::new(x, y));
    let places = network(&city).point_places(&city.streets, &points);
    let found = places.iter().map(|place| {
        let place = place.unwrap();
        let Site::Segment(segment, offset) = place.site else {
            panic!("a point is placed on a segment");
        };
        let name = city.streets.segments.id(segment).unwrap();
        (name.as_str(), offset, place.aside)
    });
    let found: Vec<_> = found.collect();
    let expected = [
        ("south", 200, 440),
        ("north", 200, 440),
        // The first by identifier of two that are equally near.
        ("north", 200, 450),
        ("north", 200, 29_100),
        ("south", 1000, 500),
    ];
    assert_eq!(found, expected);

    let shut = network_with(&city, |_| SegmentState {
        way: Way::Closed,
        ..OPEN
    });
    assert_eq!(shut.point_places(&city.streets, &points), [None; 5]);
}
