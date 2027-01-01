//! Limits on the work of projecting a survey.

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

use super::{Fixture, project_with};
use crate::effort::Effort;
use crate::layers::{Parcel, Structure, Survey, Water};
use tenure_buildings::names::Names;

/// In a long row the two neighbours of a house have to be found without comparing every pair of
/// houses, and a well near the row needs only a few buildings checked for overlap.
#[test]
fn houses_only_need_the_neighbourhood() {
    let mut survey = Fixture {
        undressed: true,
        ..Fixture::default()
    };
    let mut seeds = Vec::new();
    for i in 0..4_096 {
        let id = i.to_string();
        let x = f64::from(i) * 80.0;
        let ring = vec![[x, 0.0], [x + 80.0, 0.0], [x + 80.0, 90.0], [x, 90.0]];
        seeds.push((id.clone(), i));
        survey.layers.structures.push(Structure {
            id: id.clone(),
            parcel: id.clone(),
            kind: "house".into(),
            height: 600.0,
            footprint: ring.clone(),
            ..Structure::default()
        });
        survey.layers.parcels.push(Parcel {
            id,
            ring,
            ..Parcel::default()
        });
        if i % 8 == 0 {
            survey.layers.water.push(Water {
                id: format!("well-{i}"),
                survey: Some(Survey::Well { at: [x, -20.0] }),
            });
        }
    }
    survey.seeds = Names::new(seeds).unwrap();
    let (town, _) = project_with(survey, None, &mut Effort::left(60_000_000)).unwrap();
    assert_eq!(town.sites.len(), 4_096);
    assert_eq!(town.sites[0].shared.len(), 1);
    assert_eq!(town.sites[1].shared.len(), 2);
    assert_eq!(town.works.len(), 4_096 + 512);
}

/// At this distance the step around the well disappears in rounding. The well is still on the
/// house's corner, so the search must include the house.
#[test]
fn a_well_and_a_house_can_meet_at_a_single_point() {
    let x = 4e17;
    let ring = vec![[x, 0.0], [x + 256.0, 0.0], [x + 256.0, 90.0], [x, 90.0]];
    let mut survey = Fixture {
        seeds: Names::new(vec![("house".into(), 0)]).unwrap(),
        ..Fixture::default()
    };
    survey.layers.parcels.push(Parcel {
        id: "lot".into(),
        ring: ring.clone(),
        ..Parcel::default()
    });
    survey.layers.structures.push(Structure {
        id: "house".into(),
        parcel: "lot".into(),
        kind: "house".into(),
        footprint: ring,
        ..Structure::default()
    });
    survey.layers.water.push(Water {
        id: "well".into(),
        survey: Some(Survey::Well { at: [x, 0.0] }),
    });
    let err = super::project(survey, None).unwrap_err();
    assert_eq!(err.to_string(), "Well well overlaps house");
}
