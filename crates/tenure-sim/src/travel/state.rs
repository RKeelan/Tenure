//! What a run holds of travel: the plane of its city, its facilities, how the nodes of each network
//! are grouped, and the tables in force, which are made again from the rest.

use std::fmt;
use std::sync::Arc;

use tenure_core::document::{Id, SaveError};
use tenure_core::edit::StreetEdit;
use tenure_core::height_grid::{HeightGrid, PlaneError};
use tenure_core::layers::Layers;
use tenure_core::layers::streets::Streets;
use tenure_core::layers::terrain::TerrainError;
use tenure_core::plane::Plane;
use tenure_core::ruleset::Ruleset;

use super::access::FacilityAccess;
use super::carriage::{CityTravel, Groupings};
use super::job::{Stamp, Tables, TravelJob, TravelMade, change_travel, undeclared};
use super::kinds::{FacilitiesError, FacilityKind};
use super::zones::Grouping;
use crate::digest::Digest;
use crate::step::Run;

mod saved;

/// Why a run cannot start in a city.
#[derive(Debug)]
pub enum StartError {
    /// The city cannot be saved.
    Save(SaveError),
    /// The city can have no plane.
    Plane(PlaneError),
    /// The terrain of the city cannot be baked.
    Terrain(TerrainError),
    /// The ruleset does not declare the kind of a street segment, or of a work on one.
    Undeclared {
        /// The segment.
        segment: Id,
        /// What is not declared.
        message: String,
    },
    /// The facilities of the city cannot be listed.
    Facilities(FacilitiesError),
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Save(error) => error.fmt(f),
            Self::Plane(error) => error.fmt(f),
            Self::Terrain(error) => error.fmt(f),
            Self::Undeclared { segment, message } => {
                write!(f, "the street segment `{segment}`: {message}")
            }
            Self::Facilities(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for StartError {}

impl From<SaveError> for StartError {
    fn from(error: SaveError) -> Self {
        Self::Save(error)
    }
}

/// The travel of a run.
pub(crate) struct TravelState {
    /// The plane, which never changes.
    plane: Plane,
    /// The ground of the plane.
    ground: Arc<HeightGrid>,
    /// The kinds of facility and those of each that the city has, which never change.
    kinds: Arc<[FacilityKind]>,
    /// How the nodes of each network were grouped when tables were last made.
    groupings: Groupings,
    /// Whether tables have been made for the streets as they are.
    is_current: bool,
    /// The tables in force. A run that has just been loaded has none.
    tables: Option<Tables>,
    /// What the next job is for.
    stamp: Stamp,
}

impl TravelState {
    /// The travel of a run that starts in `place`, for which no tables have been made.
    pub(crate) fn new(place: &Layers, ruleset: &Ruleset) -> Result<Self, StartError> {
        let plane = Plane::of(&place.physical).map_err(StartError::Plane)?;
        Self::on(plane, place, ruleset)
    }

    fn on(plane: Plane, place: &Layers, ruleset: &Ruleset) -> Result<Self, StartError> {
        let city = &place.physical;
        if let Some((segment, message)) = undeclared(&ruleset.mechanisms, &city.streets) {
            return Err(StartError::Undeclared { segment, message });
        }
        let kinds = FacilityKind::read_all(ruleset, city).map_err(StartError::Facilities)?;
        let ground = city.terrain.ground(plane.extent());
        Ok(Self {
            plane,
            ground: Arc::new(ground.map_err(StartError::Terrain)?),
            kinds: kinds.into(),
            groupings: Groupings::default(),
            is_current: false,
            tables: None,
            stamp: Stamp {
                run: Arc::new(()),
                changes: 0,
            },
        })
    }

    /// Notes that `edits` have made the streets `after` of `before`.
    pub(crate) fn streets_changed(
        &mut self,
        before: &Streets,
        after: &Streets,
        edits: &[StreetEdit],
    ) {
        if change_travel(before, after, edits) {
            self.is_current = false;
            self.stamp.changes += 1;
        }
    }

    /// Whether the next day needs tables to be made before anything reads them.
    pub(crate) fn needs_tables(&self) -> bool {
        !self.is_current || self.tables.is_none()
    }

    /// Whether tables have been made for the streets as they are, though a run that has just been
    /// loaded may have lost them.
    pub(crate) fn is_current(&self) -> bool {
        self.is_current
    }

    /// The tables in force, if there are any.
    pub(super) fn tables(&self) -> Option<&Tables> {
        self.tables.as_ref()
    }

    /// The job of making the tables for the streets as they are.
    pub(crate) fn job(&self, place: &Layers, ruleset: &Arc<Ruleset>) -> TravelJob {
        TravelJob {
            stamp: self.stamp.clone(),
            place: place.clone(),
            ruleset: Arc::clone(ruleset),
            plane: self.plane,
            ground: Arc::clone(&self.ground),
            kept: self.groupings,
            kinds: Arc::clone(&self.kinds),
        }
    }

    /// Puts the tables that the last [`job`](Self::job) made in force.
    ///
    /// # Panics
    ///
    /// If they are of another job.
    pub(crate) fn put_in_force(&mut self, made: TravelMade) {
        assert!(
            self.is_of_run(&made) && made.stamp.changes == self.stamp.changes,
            "the host returns the result of the job that it was given"
        );
        self.groupings = made.tables.city.groupings();
        self.is_current = true;
        self.tables = Some(made.tables);
    }

    /// The kinds of facility, in the order of their numbers.
    pub(crate) fn kinds(&self) -> &[FacilityKind] {
        &self.kinds
    }

    fn is_of_run(&self, made: &TravelMade) -> bool {
        Arc::ptr_eq(&made.stamp.run, &self.stamp.run)
    }

    /// Makes the travel that of a run whose tables have been made, with these groupings, and has
    /// been loaded since.
    #[cfg(test)]
    pub(crate) fn set_groupings(&mut self, groupings: Groupings) {
        self.groupings = groupings;
        self.is_current = true;
    }

    /// Adds what is saved to `digest`.
    pub(crate) fn add_to_digest(&self, digest: &mut Digest) {
        let bounds = self.plane.bounds();
        for (column, at) in [
            ("travel.west", bounds.min().x),
            ("travel.south", bounds.min().y),
            ("travel.east", bounds.max().x),
            ("travel.north", bounds.max().y),
        ] {
            digest.add(column, 0, at.cast_unsigned().into());
        }
        digest.add("travel.current", 0, self.is_current.into());
        for (network, grouping) in numbered(&self.groupings) {
            let (kind, side) = grouping_words(grouping);
            digest.add("travel-networks.grouping", network.into(), kind.into());
            digest.add("travel-networks.side", network.into(), side.into());
        }
    }
}

/// The groupings that there are, with the numbers of their networks: 1 on foot, 2 by cart and 3 on
/// water.
fn numbered(groupings: &Groupings) -> impl Iterator<Item = (u8, Grouping)> {
    let Groupings { foot, cart, water } = *groupings;
    (1..)
        .zip([foot, cart, water])
        .filter_map(|(network, grouping)| Some((network, grouping?)))
}

/// The number of a kind of grouping, and the side of its cells in metres, which is 0 if it has none.
const fn grouping_words(grouping: Grouping) -> (u8, u32) {
    match grouping {
        Grouping::Nodes => (1, 0),
        Grouping::Cells(side) => (2, side),
        Grouping::Undivided(side) => (3, side),
    }
}

impl Run {
    /// The travel tables in force, which are those of the last day that ran. There are none before
    /// the first day, or after loading until the next day runs or the host
    /// [gives them](Run::take_travel).
    #[must_use]
    pub fn travel(&self) -> Option<&CityTravel> {
        self.travel.tables.as_ref().map(|tables| &tables.city)
    }

    /// The kinds of facility that households visit, with the facilities of each that the city has.
    #[must_use]
    pub fn facility_kinds(&self) -> &[FacilityKind] {
        self.travel.kinds()
    }

    /// Each of the [kinds of facility](Run::facility_kinds) on the foot network of the travel
    /// tables in force, if [there are any](Run::travel).
    #[must_use]
    pub fn facility_access(&self) -> Option<&[FacilityAccess]> {
        let tables = self.travel.tables.as_ref()?;
        Some(&tables.facilities)
    }

    /// The job of making the tables that were in force when the run was saved, if it has been
    /// loaded and has none yet. With them the host can answer questions about travel while the clock
    /// is paused. It is not needed otherwise, since a step makes the tables that it lacks.
    ///
    /// There is no job before the first day, or once an edit has changed how people travel, since the
    /// tables for it are made by the next step.
    #[must_use]
    pub fn travel_job(&self) -> Option<TravelJob> {
        let wanted = self.travel.is_current && self.travel.tables.is_none();
        wanted.then(|| self.travel.job(&self.place, &self.ruleset))
    }

    /// Takes the tables made by the job of [`travel_job`](Run::travel_job). They are passed over if
    /// a step has made tables since. If only an edit has come since, they are still those of the last
    /// day that ran, and serve until the next.
    ///
    /// # Panics
    ///
    /// If they are of another run.
    pub fn take_travel(&mut self, made: TravelMade) {
        assert!(
            self.travel.is_of_run(&made),
            "the travel tables are those of this run"
        );
        self.travel.tables.get_or_insert(made.tables);
    }
}

#[cfg(test)]
pub(super) mod tests;
