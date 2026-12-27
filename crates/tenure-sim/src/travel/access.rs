//! Where the facilities of a city are on its foot network, which changes with its streets.

use tenure_core::layers::PhysicalLayers;

use super::facilities::NearestFew;
use super::kinds::{FacilityFeature, FacilityKind, middle};
use super::network::Network;
use super::place::Place;
use super::runner::Runner;

/// The facilities of a kind on the foot network: the place of each that anyone may use, and those
/// nearest to each node.
#[derive(Clone, Debug)]
pub struct FacilityAccess {
    /// The place of each facility, by its number, if the network has any segments.
    pub(super) places: Vec<Option<Place>>,
    nearest: NearestFew,
}

impl FacilityAccess {
    /// Finds the facilities of each of `kinds`, which are those of the city `layers`, on `network`,
    /// its foot network. The searches are divided among the threads of `runner`, which makes no
    /// difference to the result.
    #[must_use]
    pub fn of_kinds(
        kinds: &[FacilityKind],
        layers: &PhysicalLayers,
        network: &Network,
        runner: &dyn Runner,
    ) -> Vec<Self> {
        Self::of_places(network, places(kinds, layers, network), runner)
    }

    /// The same for kinds whose facilities have these places.
    pub(super) fn of_places(
        network: &Network,
        kinds: Vec<Vec<Option<Place>>>,
        runner: &dyn Runner,
    ) -> Vec<Self> {
        let searches = kinds.iter().map(|places| (numbered(places), None));
        let nearest = NearestFew::of_kinds(network, searches, runner);
        let found = kinds.into_iter().zip(nearest);
        found
            .map(|(places, nearest)| Self { places, nearest })
            .collect()
    }

    /// The facilities nearest to each node of the network.
    #[must_use]
    pub const fn nearest(&self) -> &NearestFew {
        &self.nearest
    }

    /// The same of only those facilities whose numbers `is_open` takes.
    pub(super) fn nearest_open(
        &self,
        network: &Network,
        is_open: impl Fn(u16) -> bool,
    ) -> NearestFew {
        let open = numbered(&self.places).filter(|&(number, _)| is_open(number));
        NearestFew::new(network, open, None)
    }
}

/// The facilities that have places, with their numbers.
fn numbered(places: &[Option<Place>]) -> impl Iterator<Item = (u16, Place)> {
    let numbered = (0..u16::MAX).zip(places);
    numbered.filter_map(|(number, place)| Some((number, (*place)?)))
}

/// The place of each facility of each kind: that of a building, or the point of the network nearest
/// to a water feature.
fn places(
    kinds: &[FacilityKind],
    layers: &PhysicalLayers,
    network: &Network,
) -> Vec<Vec<Option<Place>>> {
    let facilities = kinds.iter().flat_map(|kind| &kind.facilities);
    let points = facilities.filter_map(|facility| match facility.feature {
        FacilityFeature::Water(water) => {
            let (_, row) = layers.water.get(water).expect("the city has the facility");
            Some(middle(&row.shape).expect("a facility stands somewhere"))
        }
        FacilityFeature::Building(_) => None,
    });
    let points: Vec<_> = points.collect();
    let mut of_water = network.point_places(&layers.streets, &points).into_iter();
    let kinds = kinds.iter().map(|kind| {
        let facilities = kind.facilities.iter();
        let places = facilities.map(|facility| match facility.feature {
            FacilityFeature::Water(_) => of_water.next().expect("each point has its result"),
            FacilityFeature::Building(building) => network.structure_place(layers, building),
        });
        places.collect()
    });
    kinds.collect()
}
