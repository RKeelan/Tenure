//! Tests of lots with several buildings, and of footprints given as points.

use serde_json::{Value, json};
use tenure_core::geom::{Location, Point, Rect, locate, ring_contains};
use tenure_core::layers::position::Side;

use super::plots::{listed, triangle};
use super::ways::{between_lanes, feature, features, findings, point, points, shortened_validly};
use super::*;

/// A house 9 m deep with an alley 1.5 m wide beside it.
fn house() -> Building {
    let dwelling = Dwelling::new("floor", FloorArea::Storey);
    let house = Building::new("house", 600).along(15).depth(90);
    house.dwelling(dwelling)
}

/// A cottage 5 m wide and deep in the yard, 15 m back from the street.
fn cottage() -> Building {
    let dwelling = Dwelling::new("house", FloorArea::Storey);
    let cottage = Building::new("cottage", 300).along(40).width(50);
    cottage.back(150).depth(50).dwelling(dwelling)
}

/// A block with its south-west corner at (20, 30), 260 dm wide and 270 from south to north, with two of
/// `lot` along the side `face`.
fn yard(face: Face, lot: Lot) -> Town {
    Town {
        north_south: vec![
            Street::new("west", 0, 40, "road"),
            Street::new("east", 300, 40, "road"),
        ],
        east_west: vec![
            Street::new("south", 0, 60, "road"),
            Street::new("north", 330, 60, "road"),
        ],
        blocks: vec![Block::new(
            "yard",
            0,
            0,
            Layout::Row {
                face,
                lots: vec![lot; 2],
            },
        )],
        ..Town::default()
    }
}

fn assert_valid(town: &Town) {
    let found = findings(town, true);
    assert!(found.is_empty(), "{found:#?}");
}

fn footprint(town: &Town, structure: &str) -> Value {
    feature(town, "structures", structure)["footprint"].clone()
}

#[test]
fn a_cottage_stands_in_the_yard_behind_a_house() {
    let town = yard(Face::South, Lot::new().buildings([house(), cottage()]));
    assert_valid(&town);
    assert_eq!(
        footprint(&town, "yard-1-building"),
        json!([[35, 30], [150, 30], [150, 120], [35, 120]])
    );
    assert_eq!(
        footprint(&town, "yard-1-building-2"),
        json!([[60, 180], [110, 180], [110, 230], [60, 230]])
    );
    // The house's entrance is opposite its middle.
    let entrance = |structure: &str| feature(&town, "structures", structure)["entrances"].clone();
    assert_eq!(
        entrance("yard-1-building"),
        json!([{"along": "south-1", "side": "left", "offset": 93}])
    );
}

#[test]
fn lots_and_buildings_facing_west_and_east_run_back_from_their_streets() {
    // The lot is 135 dm from south to north, and the house is 15 dm along it.
    let west = [
        json!([[110, 45], [110, 165], [20, 165], [20, 45]]),
        json!([[220, 70], [220, 120], [170, 120], [170, 70]]),
    ];
    let east = [
        json!([[280, 45], [280, 165], [190, 165], [190, 45]]),
        json!([[130, 70], [130, 120], [80, 120], [80, 70]]),
    ];
    for (face, segment, side, footprints) in [
        (Face::West, "west-1", "right", west),
        (Face::East, "east-1", "left", east),
    ] {
        let town = yard(face, Lot::new().buildings([house(), cottage()]));
        assert_valid(&town);
        let lot = feature(&town, "parcels", "yard-1");
        // Whichever way a lot faces, its ring starts at its south-west corner.
        let ring = json!([[20, 30], [280, 30], [280, 165], [20, 165]]);
        assert_eq!(lot["ring"], ring);
        let span = json!([{"along": segment, "side": side, "from": 30, "to": 165}]);
        assert_eq!(lot["frontage"], span);
        let structures = ["yard-1-building", "yard-1-building-2"];
        assert_eq!(structures.map(|id| footprint(&town, id)), footprints);
        let house = feature(&town, "structures", "yard-1-building");
        let entrance = json!([{"along": segment, "side": side, "offset": 105}]);
        assert_eq!(house["entrances"], entrance);
    }
}

#[test]
fn the_entrance_of_a_cottage_is_at_the_alley_that_leads_to_it() {
    for (face, segment, start) in [
        (Face::South, "south-1", 20),
        (Face::North, "north-1", 20),
        (Face::West, "west-1", 30),
        (Face::East, "east-1", 30),
    ] {
        let town = yard(face, Lot::new().buildings([house(), cottage()]));
        assert_valid(&town);
        let entrance = &feature(&town, "structures", "yard-1-building-2")["entrances"][0];
        assert_eq!(entrance["along"], segment);
        let offset = entrance["offset"].as_u64().unwrap();
        assert!((start + 5..=start + 10).contains(&offset), "{entrance}");
    }
}

#[test]
fn what_is_in_each_building_of_a_lot_is_its_own() {
    let tenancy = |holder| Tenancy::new("lease", Holder::open(holder));
    let shop = |kind: &str| Establishment::new(kind, Operator::open("lease", "tenant"));
    let mut cottage = cottage().establishment(shop("smithy"));
    cottage.dwellings[0].holding = Some(tenancy("tenant"));
    let lot = Lot::new()
        .held(tenancy("private-landlord"))
        .buildings([house().establishment(shop("bakery")), cottage]);
    let town = yard(Face::South, lot);
    let holding = feature(&town, "holdings", "yard-1-building-2-dwelling-1-holding");
    assert_eq!(holding["held_of"], "yard-1-holding");
    let dwelling = feature(&town, "dwellings", "yard-1-building-2-dwelling-1");
    assert_eq!(dwelling["floor_area"], 25);
    let site = |n: u32| {
        let shop = feature(
            &town,
            "establishments",
            &format!("yard-1-establishment-{n}"),
        );
        (shop["kind"].clone(), shop["structure"].clone())
    };
    assert_eq!(site(1), (json!("bakery"), json!("yard-1-building")));
    assert_eq!(site(2), (json!("smithy"), json!("yard-1-building-2")));
}

/// The corners of a house as wide as a lot 130 dm wide, with a wing back from one end of it.
const L_SHAPE: [(u32, u32); 6] = [(0, 0), (130, 0), (130, 60), (60, 60), (60, 160), (0, 160)];

fn corners(corners: &[(u32, u32)]) -> Vec<Spot> {
    let corners = corners.iter();
    corners.map(|&(along, back)| Spot { along, back }).collect()
}

#[test]
fn a_footprint_can_be_given_as_points() {
    let dwelling = Dwelling::new("floor", FloorArea::Storey);
    let winged = Building::new("great-house", 600)
        .footprint(corners(&L_SHAPE))
        .dwelling(dwelling);
    let shed = Building::new("shed", 300).along(80).width(50);
    let lot = Lot::new().buildings([winged, shed.back(100).depth(30)]);
    // The shed is behind the house, and there is no way round it.
    let shut = description_error(&yard(Face::South, lot.clone()));
    assert!(shut.contains("no way 10 dm wide"), "{shut}");
    let lot = Lot::new().buildings([lot.buildings[0].clone()]);
    let expected = [
        (
            Face::South,
            json!([
                [20, 30],
                [150, 30],
                [150, 90],
                [80, 90],
                [80, 190],
                [20, 190]
            ]),
        ),
        // Seen from the plane, the same corners are the other way round.
        (
            Face::North,
            json!([
                [20, 140],
                [80, 140],
                [80, 240],
                [150, 240],
                [150, 300],
                [20, 300]
            ]),
        ),
    ];
    for (face, ring) in expected {
        let town = yard(face, lot.clone());
        assert_valid(&town);
        assert_eq!(footprint(&town, "yard-1-building"), ring);
        let dwelling = feature(&town, "dwellings", "yard-1-building-dwelling-1");
        assert_eq!(dwelling["floor_area"], 138);
    }
}

#[test]
fn buildings_that_do_not_fit_on_their_lot_are_refused() {
    let two = |first: Building, second: Building| Lot::new().buildings([first, second]);
    let hut = || Building::new("hut", 300);
    let cases = [
        (
            two(house(), cottage().back(89)),
            "the buildings `yard-1-building` and `yard-1-building-2` overlap",
        ),
        (
            two(house(), cottage().width(91)),
            "the building `yard-1-building-2` is not on its lot, which is 130 dm wide and 270 dm",
        ),
        (two(house(), cottage().depth(121)), "is not on its lot"),
        (two(house(), cottage().width(0)), "has no size"),
        (two(house(), cottage().along(u32::MAX)), "is not on its lot"),
        (
            two(house().along(9), cottage()),
            "there is no way 10 dm wide from the street to the building `yard-1-building-2`",
        ),
        // The way is shut further back.
        (
            Lot::new().buildings([house(), hut().back(100).depth(30), cottage()]),
            "to the building `yard-1-building-3`",
        ),
        (
            two(
                house(),
                hut().footprint(corners(&[(0, 0), (131, 0), (0, 50)])),
            ),
            "a point 131 dm along and 0 dm back is off the lot `yard-1`",
        ),
        (
            Lot::new().building(hut().footprint(corners(&[(0, 0), (50, 50), (50, 0), (0, 50)]))),
            "`yard-1-building` has a footprint that is not a simple shape",
        ),
        (
            Lot::new().building(hut().footprint(corners(&[(0, 0), (50, 0)]))),
            "is not a simple shape",
        ),
        (
            Lot::new().building(hut().depth(50).footprint(corners(&L_SHAPE))),
            "has a footprint given as points, and also a width",
        ),
    ];
    for (lot, expected) in cases {
        let message = description_error(&yard(Face::South, lot));
        assert!(message.contains(expected), "`{message}`: {expected}");
    }
    // An alley a decimetre wider is a way.
    assert_valid(&yard(
        Face::South,
        two(house().along(10), cottage().back(100)),
    ));
}

#[test]
fn lots_along_a_curve_have_buildings_in_their_yards() {
    let p = Point::new;
    let way = Way::new("bend", p(0, 0))
        .straight(p(400, 90), 60, "road")
        .curve([p(810, 250), p(1171, 500)], 60, "road");
    let lot = Lot::new().buildings([house(), cottage()]);
    let strip =
        |id: &str, side| Strip::new(id, "bend", side, (40, 1240), 250).lots(vec![lot.clone(); 10]);
    let mut town = Town {
        ways: vec![way],
        strips: vec![strip("left", Side::Left), strip("right", Side::Right)],
        ..Town::default()
    };
    assert_eq!(shortened_validly(&town), []);
    assert_eq!(
        features(&town.build().unwrap(), "structures").len(),
        2 * 2 * 10
    );
    // A footprint can be given as points on lots with slanted sides.
    let l_shape = [(0, 0), (120, 0), (120, 60), (60, 60), (60, 160), (0, 160)];
    let winged = Building::new("great-house", 600).footprint(corners(&l_shape));
    for strip in &mut town.strips {
        strip.lots = vec![Lot::new().building(winged.clone()); 10];
    }
    assert_eq!(shortened_validly(&town), []);
    let first = footprint(&town, "left-1-building");
    assert_eq!(first.as_array().unwrap().len(), 6);
}

#[test]
fn a_building_keeps_its_place_when_its_lot_is_made_narrower() {
    // A lane takes the first 40 dm of the lot from 380 to 480 along the street.
    let town = |buildings: Vec<Building>, lanes: &[u32]| {
        between_lanes(Lot::new().buildings(buildings), (380, 480), lanes)
    };
    let narrowed = [("row-1".to_owned(), Some(60))];
    let hall = Building::new("hall", 600).along(30).depth(90);
    let hall = town(vec![hall], &[400]);
    assert_eq!(shortened_validly(&hall), narrowed);
    assert_eq!(
        footprint(&hall, "row-1-building"),
        json!([[420, -120], [480, -120], [480, -30], [420, -30]])
    );

    let house = |along: u32| Building::new("house", 600).along(along).width(85).depth(70);
    let cottage = || {
        let cottage = Building::new("cottage", 300).along(50).width(50);
        cottage.back(110).depth(50)
    };
    // The alley is on the side that is left.
    let beyond = town(vec![house(0), cottage()], &[400]);
    assert_eq!(shortened_validly(&beyond), narrowed);
    assert_eq!(
        footprint(&beyond, "row-1-building-2"),
        json!([[430, -190], [480, -190], [480, -140], [430, -140]])
    );
    // A building without dwellings can have a floor area of less than a square metre.
    let privy = corners(&[(60, 120), (69, 120), (69, 129), (60, 129)]);
    let privy = Building::new("privy", 200).footprint(privy);
    let with_privy = town(vec![house(0), privy], &[400]);
    assert_eq!(shortened_validly(&with_privy), narrowed);
    // On the other side, the lane takes the alley, and there is no way to the cottage.
    let buildings = vec![house(15), cottage()];
    assert_eq!(shortened_validly(&town(buildings.clone(), &[])), []);
    let shut = description_error(&town(buildings, &[400]));
    assert!(shut.contains("has no room"), "{shut}");
}

/// The block between streets of any shape with `lot` for its only kind of lot.
fn mixed(lot: Lot) -> Town {
    let mut town = triangle();
    town.plots[0].mix[0].lot = lot;
    town
}

#[test]
fn lots_cut_from_a_mix_have_buildings_in_their_yards() {
    // The well is past the rear of every lot, so it is moved.
    let spot = Spot {
        along: 45,
        back: 500,
    };
    let rest = Building::new("cottage", 300).along(20).back(130);
    let lot = Lot::new()
        .buildings([house(), rest])
        .water(Water::new("well", spot));
    let town = mixed(lot);
    assert_valid(&town);
    let files = town.build().unwrap();
    let structures = features(&files, "structures");
    let second = |structure: &&Value| structure["id"].as_str().unwrap().ends_with("-building-2");
    let built = structures.iter().filter(second).count();
    let left_out = town.buildings_left_out().unwrap();
    let houses = structures.len() - built;
    assert_eq!(built + left_out.len(), houses);
    assert!(built > houses / 2, "{built} of {houses}: {left_out:?}");
    let parcels = features(&files, "parcels");
    for well in features(&files, "water") {
        let at = point(&well["at"]);
        let inside = |ring: &Value| locate(at, &points(ring)) == Location::Inside;
        let parcel = parcels.iter().find(|parcel| inside(&parcel["ring"]));
        let parcel = parcel.expect("the well is on a lot");
        let buildings = structures.iter().filter(|s| s["parcel"] == parcel["id"]);
        for building in buildings {
            assert!(!inside(&building["footprint"]), "{at:?} in {building}");
        }
    }
}

#[test]
fn a_building_that_a_lot_of_a_mix_has_no_room_for_is_left_out() {
    let held = Dwelling::new("floor", FloorArea::Storey)
        .held(Tenancy::new("lease", Holder::open("tenant")));
    let far = Building::new("cottage", 300).back(1000).depth(50);
    let lot = Lot::new().buildings([house(), far.dwelling(held)]);
    let mut town = mixed(lot);
    assert_valid(&town);
    let left_out = town.buildings_left_out().unwrap();
    let houses = features(&town.build().unwrap(), "structures").len();
    assert_eq!(
        (left_out.len(), &*left_out[0]),
        (houses, "green-1-building-2")
    );
    // Nothing can name what would be in it.
    let superior = "green-1-building-2-dwelling-1-holding";
    town.plots[0].open.holding =
        Some(Tenancy::new("lease", Holder::open("tenant")).held_of(superior));
    town.plots[0].mix[0].lot.holding = town.plots[0].open.holding.clone();
    let message = description_error(&town);
    assert!(
        message.contains("there is no room for the building `green-1-building-2`, but"),
        "{message}"
    );
    // The first building stands on a lot that has no room for it where it is described.
    let town = mixed(Lot::new().building(house().back(1000)));
    assert_valid(&town);
    assert_eq!(town.buildings_left_out().unwrap(), Vec::<String>::new());
    // A mistake in the description is refused.
    let both = house().footprint(corners(&L_SHAPE));
    let message = description_error(&mixed(Lot::new().building(both)));
    assert!(message.contains("given as points, and also"), "{message}");
}

#[test]
fn a_lot_of_a_list_can_have_several_buildings() {
    let mut town = listed();
    let hall = &mut town.plots[0].lots[6].lot;
    hall.buildings = vec![house(), cottage().back(120)];
    assert_valid(&town);
    assert_eq!(town.buildings_left_out().unwrap(), Vec::<String>::new());
    let parcel: Vec<Point> = points(&feature(&town, "parcels", "hall")["ring"]);
    for structure in ["hall-building", "hall-building-2"] {
        assert!(ring_contains(
            &parcel,
            &points(&footprint(&town, structure))
        ));
    }
    // One that the lot has no room for is left out, by the lot's place in the list.
    let lot = &mut town.plots[0].lots[8].lot;
    lot.buildings.push(cottage().back(5000));
    assert_valid(&town);
    let left_out = town.buildings_left_out().unwrap();
    assert_eq!(left_out, ["green-9-building-2"]);
    // A mistake in the description is refused.
    let both = house().footprint(corners(&L_SHAPE));
    town.plots[0].lots[0].lot.buildings = vec![both];
    let message = description_error(&town);
    assert!(message.contains("given as points, and also"), "{message}");
}
#[test]
fn a_footprint_on_a_lot_with_a_slanted_front_can_be_given_as_points() {
    // One of the streets round the block is at a slant, and another is a curve.
    let hut = Building::new("hut", 300);
    let hut = hut.footprint(corners(&[(25, 0), (55, 0), (55, 30), (25, 30)]));
    let town = mixed(Lot::new().building(hut));
    assert_valid(&town);
    assert_eq!(town.buildings_left_out().unwrap(), Vec::<String>::new());
}

/// A square block of lots 250 dm deep, with `buildings` on the open ground in the middle of it.
fn with_open_ground(buildings: Vec<Building>) -> Town {
    let mut plots = triangle().plots.remove(0);
    plots.mix[0].size.depth = (250, 250);
    plots.inside = Point::new(600, 600);
    plots.open = Lot::new().buildings(buildings);
    Town {
        north_south: vec![
            Street::new("west", 0, 60, "road"),
            Street::new("east", 1200, 60, "road"),
        ],
        east_west: vec![
            Street::new("south", 0, 60, "road"),
            Street::new("north", 1200, 60, "road"),
        ],
        plots: vec![plots],
        ..Town::default()
    }
}

#[test]
fn open_ground_in_the_middle_of_a_block_has_several_buildings() {
    let barn = Building::new("barn", 500).width(120).depth(80);
    let shed = Building::new("shed", 300)
        .along(200)
        .width(60)
        .back(20)
        .depth(50);
    let town = with_open_ground(vec![barn, shed]);
    assert_valid(&town);
    assert_eq!(town.buildings_left_out().unwrap(), Vec::<String>::new());
    let files = town.build().unwrap();
    let (structures, parcels) = (features(&files, "structures"), features(&files, "parcels"));
    let of_kind = |kind: &str| structures.iter().find(|s| s["kind"] == kind).unwrap();
    let (barn, shed) = (of_kind("barn"), of_kind("shed"));
    assert_eq!(barn["parcel"], shed["parcel"]);
    let ground = parcels.iter().find(|p| p["id"] == barn["parcel"]).unwrap();
    for (building, size) in [(barn, [80, 120]), (shed, [50, 60])] {
        let footprint = points(&building["footprint"]);
        assert!(ring_contains(&points(&ground["ring"]), &footprint));
        let bounds = Rect::of_points(&footprint).unwrap();
        let mut sides = [bounds.width(), bounds.height()];
        sides.sort_unstable();
        assert_eq!(sides, size, "{footprint:?}");
    }
}

#[test]
fn buildings_that_shut_off_open_ground_together_are_not_both_built() {
    // Two barns in a line across the ground, from one side of it nearly to the other.
    let barn = |from: u32, to: u32| {
        let shape = [(from, 300), (to, 300), (to, 340), (from, 340)];
        Building::new("barn", 500).footprint(corners(&shape))
    };
    let apart = with_open_ground(vec![barn(0, 300), barn(330, 630)]);
    assert_valid(&apart);
    assert_eq!(apart.buildings_left_out().unwrap(), Vec::<String>::new());
    let close = with_open_ground(vec![barn(0, 300), barn(320, 630)]);
    assert_valid(&close);
    let left_out = close.buildings_left_out().unwrap();
    assert_eq!(left_out.len(), 1);
    assert!(left_out[0].ends_with("-building-2"), "{left_out:?}");
}
