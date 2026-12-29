//! The jobs: who works at each establishment, in which of its posts.
//!
//! The jobs of an establishment lie side by side, and a person has one job at most. What a post is,
//! such as its occupation and its number of positions, is the ruleset's. The positions that nobody
//! fills are not stored, since the number and the jobs give them.

use std::collections::BTreeMap;

use tenure_core::columns;
use tenure_core::table::Handle;

use crate::digest::Digest;
use crate::establishments::{Establishment, Establishments};
use crate::groups::{Group, GroupedRows};
use crate::population::{HouseholdId, PersonId, Position};

mod saved;

columns! {
    /// A job at an establishment.
    pub struct JobRow in JobColumns {
        /// Who has it.
        pub person: PersonId,
        /// The post, as a position among those of the establishment's kind, from 0.
        pub post: u8,
        /// The term on which the person is hired, or `None` for one who works there as one of the
        /// household that runs it. It is a position in the list of
        /// [`kept_by`](crate::population::PersonRow::kept_by), which has the ruleset's bonds and
        /// then its terms of hire.
        pub term: Option<Position>,
        /// The minutes a day that the person can work there, before any stoppage, as their
        /// household last allotted them. It is 0 until it first does.
        pub minutes: u16,
        /// One more than the day on which the person, hired by the day or the piece, was last called
        /// to work, or 0 for one who has not been. Those who have gone longest come first.
        pub called: u32,
        /// The household in which the person lives, which is paid for their work. It follows from
        /// where the people are, so it is neither saved nor in the digest. Whatever moves a person
        /// to another household changes it here too.
        pub household: HouseholdId,
    }
}

/// Everybody's jobs, by establishment and by person.
#[derive(Default)]
pub struct Jobs {
    jobs: GroupedRows<JobColumns>,
    /// Where the jobs at each establishment are, for those that have some.
    of_establishments: BTreeMap<Handle<Establishment>, Group>,
    /// Where each person who has a job works.
    workplaces: BTreeMap<PersonId, Handle<Establishment>>,
}

impl Jobs {
    /// Gives a person a job at an establishment.
    ///
    /// # Panics
    ///
    /// If the person has a job already.
    pub fn add(&mut self, establishment: Handle<Establishment>, job: JobRow) {
        let before = self.workplaces.insert(job.person, establishment);
        assert!(before.is_none(), "a person has one job at most");
        let group = self.of_establishments.entry(establishment).or_default();
        self.jobs.push(group, job);
    }

    /// Where a person works, or `None` if they have no job.
    #[must_use]
    pub fn workplace(&self, person: PersonId) -> Option<Handle<Establishment>> {
        self.workplaces.get(&person).copied()
    }

    /// Sets the minutes a day that a person can work at their job. Gives whether they have one.
    pub fn set_minutes(&mut self, person: PersonId, minutes: u16) -> bool {
        let Some(establishment) = self.workplace(person) else {
            return false;
        };
        let group = self.group(establishment);
        let JobColumns {
            person: people,
            minutes: allotted,
            ..
        } = self.jobs.columns_mut();
        let slot = group.slots().find(|&slot| people[slot] == person);
        allotted[slot.expect("a person who works there has a job there")] = minutes;
        true
    }

    /// Sets the minutes a day that everyone who has a job can work at it, to what `minutes` gives
    /// for the establishment.
    pub fn set_all_minutes(&mut self, minutes: impl Fn(Handle<Establishment>) -> u16) {
        let allotted = &mut self.jobs.columns_mut().minutes;
        for (&establishment, group) in &self.of_establishments {
            allotted[group.slots()].fill(minutes(establishment));
        }
    }

    /// The jobs at an establishment. Their order means nothing.
    pub fn at(&self, establishment: Handle<Establishment>) -> impl Iterator<Item = JobRow> {
        self.in_group(self.group(establishment))
    }

    /// Where the jobs at an establishment are.
    pub(crate) fn group(&self, establishment: Handle<Establishment>) -> Group {
        let group = self.of_establishments.get(&establishment);
        group.copied().unwrap_or_default()
    }

    /// The jobs in the group of an establishment, by their positions there.
    pub(crate) fn in_group(&self, group: Group) -> impl Iterator<Item = JobRow> {
        (0..group.len()).filter_map(move |position| self.jobs.get(group, position))
    }

    /// Sets when the person with the job at a position in the group of an establishment was
    /// [last called](JobRow::called).
    pub(crate) fn set_called(&mut self, group: Group, position: usize, called: u32) {
        let slot = group.slots().nth(position);
        let slot = slot.expect("the position is that of a job");
        self.jobs.columns_mut().called[slot] = called;
    }

    /// The number of jobs.
    #[must_use]
    pub fn len(&self) -> usize {
        self.workplaces.len()
    }

    /// Whether nobody has a job.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.workplaces.is_empty()
    }

    /// Checks that each job is kept with the household in which its person lives.
    #[cfg(test)]
    pub(crate) fn check_households(&self, population: &crate::population::Population) {
        for &establishment in self.of_establishments.keys() {
            for job in self.at(establishment) {
                let household = population.household_of(job.person);
                assert_eq!(household, Some(job.household));
            }
        }
    }

    /// Adds every job to `digest`, as a row of the person who has it. `establishments` are the
    /// run's.
    pub fn add_to_digest(&self, establishments: &Establishments, digest: &mut Digest) {
        for &establishment in self.of_establishments.keys() {
            let id = establishments.establishments().id(establishment);
            let id = id.map_or(0, |id| id.get());
            for job in self.at(establishment) {
                let person = job.person.get();
                digest.add("jobs.establishment", person, id);
                digest.add("jobs.post", person, u64::from(job.post) + 1);
                digest.add("jobs.term", person, Position::word(job.term));
                digest.add("jobs.minutes", person, u64::from(job.minutes));
                digest.add("jobs.called", person, u64::from(job.called));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use tenure_core::layers::establishments::Premises;
    use tenure_core::table::Table;

    use super::*;
    use crate::establishments::EstablishmentRow;
    use crate::id::IdAllocator;

    /// Two establishments on the same ground.
    fn two_establishments() -> (Establishments, [Handle<Establishment>; 2]) {
        let mut parcels = Table::<_, Vec<u8>>::default();
        let premises = Premises::Parcel(parcels.insert(0));
        let mut establishments = Establishments::default();
        let handles = [0, 0].map(|kind| {
            establishments.add(EstablishmentRow {
                feature: None,
                kind,
                premises,
                operator: None,
            })
        });
        (establishments, handles)
    }

    #[test]
    fn a_job_is_found_by_its_person_and_its_establishment() {
        let (_, [first, second]) = two_establishments();
        let mut people = IdAllocator::default();
        let people = [(); 4].map(|()| people.next_id());
        let mut jobs = Jobs::default();
        assert!(jobs.is_empty());
        let job = |person, post| JobRow {
            person,
            post,
            term: Position::new(4),
            minutes: 0,
            called: 0,
            household: IdAllocator::default().next_id(),
        };
        jobs.add(first, job(people[0], 0));
        jobs.add(second, job(people[1], 0));
        jobs.add(first, job(people[2], 1));
        assert_eq!(jobs.len(), 3);
        let at = |establishment| jobs.at(establishment).collect::<Vec<_>>();
        assert_eq!(at(first), [job(people[0], 0), job(people[2], 1)]);
        assert_eq!(at(second), [job(people[1], 0)]);
        assert_eq!(jobs.workplace(people[2]), Some(first));
        assert_eq!(jobs.workplace(people[3]), None);
    }

    #[test]
    fn minutes_are_those_of_one_person() {
        let (_, [first, second]) = two_establishments();
        let mut people = IdAllocator::default();
        let people = [(); 4].map(|()| people.next_id());
        let mut jobs = Jobs::default();
        let job = |person, minutes| JobRow {
            person,
            post: 0,
            term: None,
            minutes,
            called: 0,
            household: IdAllocator::default().next_id(),
        };
        for (establishment, person) in [(first, 0), (first, 1), (second, 2)] {
            jobs.add(establishment, job(people[person], 0));
        }
        assert!(jobs.set_minutes(people[1], 600));
        assert!(jobs.set_minutes(people[2], 660));
        assert!(!jobs.set_minutes(people[3], 720));
        let at = |jobs: &Jobs, establishment| jobs.at(establishment).collect::<Vec<_>>();
        assert_eq!(at(&jobs, first), [job(people[0], 0), job(people[1], 600)]);
        assert_eq!(at(&jobs, second), [job(people[2], 660)]);
        jobs.set_all_minutes(|establishment| if establishment == first { 540 } else { 480 });
        assert_eq!(at(&jobs, first), [job(people[0], 540), job(people[1], 540)]);
        assert_eq!(at(&jobs, second), [job(people[2], 480)]);
    }

    #[test]
    #[should_panic(expected = "one job at most")]
    fn nobody_has_two_jobs() {
        let (_, establishments) = two_establishments();
        let person = IdAllocator::default().next_id();
        let mut jobs = Jobs::default();
        for establishment in establishments {
            let (post, term) = (0, None);
            let job = JobRow {
                person,
                post,
                term,
                minutes: 0,
                called: 0,
                household: IdAllocator::default().next_id(),
            };
            jobs.add(establishment, job);
        }
    }

    #[test]
    fn every_value_of_a_job_counts_in_the_digest() {
        let (establishments, [first, second]) = two_establishments();
        let mut people = IdAllocator::default();
        let [person, other] = [(); 2].map(|()| people.next_id());
        let base = JobRow {
            person,
            post: 0,
            term: None,
            minutes: 0,
            called: 0,
            household: IdAllocator::default().next_id(),
        };
        let total = |jobs: &[(Handle<Establishment>, JobRow)]| {
            let mut all = Jobs::default();
            for (establishment, job) in jobs {
                all.add(*establishment, job.clone());
            }
            let mut digest = Digest::default();
            all.add_to_digest(&establishments, &mut digest);
            digest.total()
        };
        assert_eq!(total(&[]), 0);
        let another = JobRow {
            person: other,
            ..base
        };
        let terms = [0, 1].map(|at| {
            (
                first,
                JobRow {
                    term: Position::new(at),
                    ..base
                },
            )
        });
        let totals = [
            total(&[(first, base.clone())]),
            total(&[(second, base.clone())]),
            total(&[(first, another.clone())]),
            total(&[(first, JobRow { post: 1, ..base })]),
            total(&[(first, JobRow { minutes: 1, ..base })]),
            total(&[(first, JobRow { called: 1, ..base })]),
            total(&[terms[0].clone()]),
            total(&[terms[1].clone()]),
            total(&[(first, base.clone()), (first, another.clone())]),
        ];
        let different: BTreeSet<_> = totals.iter().collect();
        assert_eq!(different.len(), totals.len());
        // The order in which people were given their jobs does not count.
        let reversed = total(&[(first, another), (first, base)]);
        assert_eq!(reversed, totals[totals.len() - 1]);
    }
}
