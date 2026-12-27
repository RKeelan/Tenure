//! The job of making the travel tables of a run, which a host may do on any thread, and the changes
//! to the streets that call for one.

use std::sync::Arc;

use tenure_core::document::Id;
use tenure_core::edit::StreetEdit;
use tenure_core::height_grid::HeightGrid;
use tenure_core::layers::Layers;
use tenure_core::layers::streets::{StreetSegment, StreetSegmentRow, Streets};
use tenure_core::plane::Plane;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::mechanisms::Mechanisms;
use tenure_core::table::Handle;

use super::access::FacilityAccess;
use super::carriage::{CityNetworks, CityTravel, Groupings};
use super::kinds::FacilityKind;
use super::level::{Band, SegmentState, WHOLE, Work};
use super::levy::LevyPoints;
use super::runner::{Alone, Runner};

/// Which streets of which run a job is for.
#[derive(Clone)]
pub(super) struct Stamp {
    /// The same for every job of a run, and for those of no other.
    pub run: Arc<()>,
    /// How many times the streets of the run have changed.
    pub changes: u64,
}

/// The job of making the travel tables of a run. It holds everything that the work needs, so it can
/// be done on another thread.
pub struct TravelJob {
    pub(super) stamp: Stamp,
    pub(super) place: Layers,
    pub(super) ruleset: Arc<Ruleset>,
    pub(super) plane: Plane,
    pub(super) ground: Arc<HeightGrid>,
    pub(super) kept: Groupings,
    pub(super) kinds: Arc<[FacilityKind]>,
}

/// The travel tables that a [`TravelJob`] made, for the run that gave the job.
pub struct TravelMade {
    pub(super) stamp: Stamp,
    pub(super) tables: Tables,
}

/// Everything about travel that is made again when the streets change.
pub(super) struct Tables {
    pub city: CityTravel,
    /// Each of the kinds of facility on the foot network of `city`.
    pub facilities: Vec<FacilityAccess>,
}

impl TravelJob {
    /// Makes the tables, with the searches divided among the threads of `runner`. The result is the
    /// same for any runner.
    #[must_use]
    pub fn run(self, runner: &dyn Runner) -> TravelMade {
        let mechanisms = &self.ruleset.mechanisms;
        let streets = &self.place.physical.streets;
        let mut states = vec![None; streets.segments.slot_count()];
        for (_, segment) in streets.segments.index().iter() {
            let (_, row) = streets.segments.get(segment).expect("the index is current");
            states[segment.slot()] = Some(segment_state(mechanisms, &row));
        }
        let state = |segment: Handle<StreetSegment>| {
            states[segment.slot()].expect("the city has the segment")
        };
        let gateways = &self.place.region.gateways;
        let nodes = gateways.index().iter().map(|(_, gateway)| {
            let (_, row) = gateways.get(gateway).expect("the index is current");
            row.node
        });
        let nodes: Vec<_> = nodes.collect();
        let levies = LevyPoints::new(mechanisms, &self.place.physical, state);
        let networks = CityNetworks::new(streets, &self.ground, &nodes, state, levies);
        let city = networks.tables(&self.plane, self.kept, runner);
        let foot = city.foot().network();
        let facilities = FacilityAccess::of_kinds(&self.kinds, &self.place.physical, foot, runner);
        TravelMade {
            stamp: self.stamp,
            tables: Tables { city, facilities },
        }
    }
}

/// The host of a run, which does the jobs of its travel tables where it likes.
pub trait TravelHost {
    /// Does a job and gives its result, waiting for it if it must.
    fn rebuild(&mut self, job: TravelJob) -> TravelMade;
}

/// Does each job on the thread that asks for it.
impl TravelHost for () {
    fn rebuild(&mut self, job: TravelJob) -> TravelMade {
        job.run(&Alone)
    }
}

/// The state of a segment for travel.
fn segment_state(mechanisms: &Mechanisms, row: &StreetSegmentRow) -> SegmentState {
    let works = row.works.iter().map(|kind| Work {
        kind,
        condition: condition(kind),
    });
    let works: Vec<_> = works.collect();
    SegmentState::new(mechanisms, &row.kind, &works, Band::Free, in_season)
}

/// The condition of a work on a segment, in thousandths. Every work is whole, since a run holds no
/// wear.
const fn condition(_: &Id) -> u32 {
    WHOLE
}

/// Whether it is the season that a mark of the calendar names. It always is, since a run holds no
/// seasons.
const fn in_season(_: &Id) -> bool {
    true
}

/// The first segment whose kind, or a kind of whose works, the ruleset does not declare, and what is
/// wrong with it. [`SegmentState::new`] takes no such segment.
pub(super) fn undeclared(mechanisms: &Mechanisms, streets: &Streets) -> Option<(Id, String)> {
    let works = &mechanisms.settlements.works;
    streets.segments.index().iter().find_map(|(id, segment)| {
        let (_, row) = streets.segments.get(segment).expect("the index is current");
        let message = if let Err(error) = mechanisms.markets.leg_kind(&row.kind, "kind") {
            error.message
        } else {
            let unknown = |work: &&Id| works.get(work.as_str()).is_none();
            let work = row.works.iter().find(unknown)?;
            format!("there is no kind of work `{work}`")
        };
        Some((id.clone(), message))
    })
}

/// Whether `edits`, which made the streets `after` of `before`, change how anybody travels: whether
/// a segment is new, gone, or has other ends, another line, another kind or other works, or a node
/// that has segments has moved or has another gate.
pub(super) fn change_travel(before: &Streets, after: &Streets, edits: &[StreetEdit]) -> bool {
    // Tables refer to segments by their handles, so one that was removed and added again is new.
    let segment = |streets: &Streets, id: &Id| {
        let handle = streets.segments.handle(id.as_str())?;
        let (_, mut row) = streets.segments.get(handle)?;
        row.works.sort_unstable();
        Some((handle, row.from, row.to, row.kind, row.works, row.via))
    };
    if edits
        .iter()
        .any(|edit| segment(before, edit.id()) != segment(after, edit.id()))
    {
        return true;
    }
    // No segment has other ends, so a node that is new or gone has none.
    let node = |streets: &Streets, id: &Id| {
        let handle = streets.nodes.handle(id.as_str())?;
        let (_, row) = streets.nodes.get(handle)?;
        Some((handle, row))
    };
    let changed = edits.iter().filter_map(|edit| {
        let now = node(after, edit.id())?;
        (node(before, edit.id()) != Some(now)).then_some(now.0)
    });
    let changed: Vec<_> = changed.collect();
    let mut segments = after.segments.index().iter();
    !changed.is_empty()
        && segments.any(|(_, segment)| {
            let (_, row) = after.segments.get(segment).expect("the index is current");
            changed.contains(&row.from) || changed.contains(&row.to)
        })
}
