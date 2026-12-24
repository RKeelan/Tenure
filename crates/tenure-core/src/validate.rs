//! Static validation of a city document against its ruleset, in four tiers: geometry, topology,
//! plausibility and balance. It reports [findings](crate::finding) rather than refusing the
//! document, and validates an edit incrementally, through the spatial index, so that checking one
//! change does not recheck the city. `docs/specs/validation.md` specifies it.
//!
//! # Subjects and what their checks read
//!
//! Every feature of every layer is a [`Subject`], and so is the city as a whole, after every
//! layer. Each check examines one subject, through a [`Context`] that records what it reads: the
//! features whose data it reads, through any chain of references; the ruleset; the features whose
//! bounding boxes meet the subject's, which it asks the spatial index for; and the features that
//! name the subject. Each finding is the finding of the subject whose check made it.
//!
//! # Incremental validation
//!
//! [`Validation`] keeps each subject's findings and reads, a spatial index of the subjects'
//! bounding boxes, and each feature's references. After an edit, [`Validation::revalidate`] is
//! given a [`Change`] and rechecks, until nothing more can change, every subject whose findings
//! could have changed. The findings afterwards are those a validation of the whole edited city
//! gives.
//!
//! `street_edit_errors` finds the errors an edit to the streets adds, for refusing the edit. It
//! keeps nothing from one edit to the next, and makes only the checks of the first two tiers.

mod context;
mod features;
mod streets;

pub mod balance;
pub mod geometry;
pub mod plausibility;
pub mod topology;

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use crate::document::Id;
use crate::finding::Finding;
use crate::geom::{Rect, SpatialIndex};
use crate::layers::actors::Household;
use crate::layers::holdings::{Holder, Holding, HoldingRow, Party};
use crate::layers::{LAYERS, Layers};
use crate::ruleset::Ruleset;
use crate::table::Handle;

pub use self::context::Context;
pub use self::features::FeatureHandle;
use self::features::{layer_ids, references};
pub(crate) use self::streets::street_edit_errors;
#[cfg(test)]
pub(crate) use self::streets::{STREET_CHECKS, added_errors, is_of_graph};

/// One check: it examines the subject of a context and returns what it finds, in order. A check
/// that has nothing to say of a kind of subject returns nothing for it.
pub type Check = fn(&mut Context<'_>) -> Vec<Finding>;

/// Every check of every tier, in the order their findings are listed within a subject.
const CHECKS: &[Check] = &[
    geometry::check,
    topology::check,
    plausibility::check,
    balance::check,
];

/// What a check examines: a feature, or the city as a whole.
///
/// Subjects are ordered as their findings are listed: layer by layer from the bottom, by
/// identifier within each layer, and the city last.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Subject {
    /// A feature.
    Feature {
        /// Its layer, as an index into [`LAYERS`].
        layer: usize,
        /// Its identifier.
        id: Id,
    },
    /// The city as a whole.
    City,
}

impl Subject {
    /// The feature's identifier, or `None` for the city.
    #[must_use]
    pub fn id(&self) -> Option<&Id> {
        match self {
            Subject::Feature { id, .. } => Some(id),
            Subject::City => None,
        }
    }
}

/// What an edit changed, for [`Validation::revalidate`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Change {
    /// The identifier of every feature the edit added, changed or removed, of any layer.
    pub features: Vec<Id>,
    /// Whether the ruleset changed, or was given or taken away.
    pub ruleset: bool,
}

impl Change {
    /// A change to the features `features`, with the ruleset unchanged.
    #[must_use]
    pub fn features(features: impl IntoIterator<Item = Id>) -> Self {
        Change {
            features: features.into_iter().collect(),
            ruleset: false,
        }
    }
}

/// What [`Validation::revalidate`] did: the findings it removed and added, each in the order the
/// findings are listed, and the subjects it rechecked or dropped, in order. A finding that a
/// rechecked subject had before and still has is in neither list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Revalidation {
    /// The findings that are no longer found.
    pub removed: Vec<Finding>,
    /// The findings that are new.
    pub added: Vec<Finding>,
    /// The subjects that were checked again, and the removed features whose findings were
    /// dropped.
    pub rechecked: Vec<Subject>,
}

/// What a check of a subject read beyond the subject itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Reads {
    /// The features whose data it read, through any chain of references, including the
    /// neighbours the spatial index gave it.
    features: BTreeSet<Subject>,
    /// Whether it read the ruleset, or asked for it and found none.
    ruleset: bool,
    /// Whether it read the features that name the subject.
    referrers: bool,
}

/// What validation keeps of one subject.
#[derive(Clone, Debug)]
struct Entry {
    /// Its key in the spatial index, for a feature.
    key: Option<u64>,
    /// Its bounding box, if it has one, as it is in the spatial index.
    bounds: Option<Rect>,
    /// What its checks read.
    reads: Reads,
    /// Its findings.
    findings: Vec<Finding>,
}

/// The spatial index of the subjects' bounding boxes.
#[derive(Clone, Debug, Default)]
struct Neighbourhood {
    /// The boxes, by key.
    index: SpatialIndex<u64>,
    /// The subject of each key.
    keys: BTreeMap<u64, Subject>,
}

/// The references between features: what each names, and what names each.
#[derive(Clone, Debug, Default)]
struct References {
    /// The features each feature names, as [`references`] lists them.
    outgoing: BTreeMap<Subject, Vec<Subject>>,
    /// The features that name each feature.
    named_by: BTreeMap<Subject, BTreeSet<Subject>>,
}

impl References {
    /// Sets the features `feature` names, and returns those it named before.
    fn set(&mut self, feature: &Subject, names: Vec<Subject>) -> Vec<Subject> {
        let before = if names.is_empty() {
            self.outgoing.remove(feature)
        } else {
            self.outgoing.insert(feature.clone(), names.clone())
        }
        .unwrap_or_default();
        for old in &before {
            if let Some(set) = self.named_by.get_mut(old) {
                set.remove(feature);
                if set.is_empty() {
                    self.named_by.remove(old);
                }
            }
        }
        for new in names {
            self.named_by
                .entry(new)
                .or_default()
                .insert(feature.clone());
        }
        before
    }
}

/// The findings of a city, kept so that they can be brought up to date after an edit by checking
/// only what the edit can affect.
#[derive(Clone, Debug)]
pub struct Validation {
    /// The checks, in order.
    checks: &'static [Check],
    /// Each subject, in the order findings are listed.
    entries: BTreeMap<Subject, Entry>,
    /// The subjects' bounding boxes.
    neighbourhood: Neighbourhood,
    /// The key the next box is given. Keys are not reused.
    next_key: u64,
    /// The references between features.
    references: References,
    /// For each feature, the subjects whose checks read it.
    readers: BTreeMap<Subject, BTreeSet<Subject>>,
    /// The subjects whose checks read the ruleset.
    ruleset_readers: BTreeSet<Subject>,
}

/// What evaluating a subject gives.
struct Evaluation {
    bounds: Option<Rect>,
    reads: Reads,
    findings: Vec<Finding>,
}

impl Validation {
    /// Validates every feature of `layers`, and the city as a whole, against `ruleset`. Without
    /// a ruleset, the checks that need one find nothing.
    #[must_use]
    pub fn new(layers: &Layers, ruleset: Option<&Ruleset>) -> Self {
        Self::with_checks(layers, ruleset, CHECKS)
    }

    /// Validates `layers` with the checks `checks`.
    pub(crate) fn with_checks(
        layers: &Layers,
        ruleset: Option<&Ruleset>,
        checks: &'static [Check],
    ) -> Self {
        let mut validation = Validation {
            checks,
            entries: BTreeMap::new(),
            neighbourhood: Neighbourhood::default(),
            next_key: 0,
            references: References::default(),
            readers: BTreeMap::new(),
            ruleset_readers: BTreeSet::new(),
        };
        // Every box and reference is in place before any check runs, so that the neighbours and
        // referrers a check asks for are those of the whole city.
        let mut subjects = Vec::new();
        for layer in 0..LAYERS.len() {
            for id in layer_ids(layers, layer) {
                let handle = FeatureHandle::resolve(layers, layer, &id).expect("the layer has it");
                let subject = Subject::Feature { layer, id };
                let bounds = validation.context(layers, ruleset, &subject).bounds();
                validation.place(&subject, bounds);
                validation
                    .references
                    .set(&subject, references(layers, handle));
                subjects.push(subject);
            }
        }
        subjects.push(Subject::City);
        for subject in subjects {
            let evaluation = validation.evaluate(layers, ruleset, &subject);
            validation.keep(subject, evaluation);
        }
        validation
    }

    /// Every finding: subject by subject in [`Subject`] order, and in the order of the checks
    /// within each subject.
    #[must_use]
    pub fn findings(&self) -> Vec<Finding> {
        self.entries
            .values()
            .flat_map(|entry| entry.findings.iter().cloned())
            .collect()
    }

    /// Whether any check read the ruleset. A validation without a ruleset has not made those
    /// checks.
    #[must_use]
    pub fn reads_ruleset(&self) -> bool {
        !self.ruleset_readers.is_empty()
    }

    /// Brings the findings up to date after an edit. `layers` and `ruleset` are the city and its
    /// ruleset after the edit, and `change` says what the edit changed.
    ///
    /// It rechecks the changed features, the features that read them, the features that read the
    /// features that name them, before or after the edit, the features whose boxes meet a
    /// changed feature's box before or after the edit, the readers of the ruleset if it changed,
    /// and the city. A rechecked subject whose box changes adds the subjects that meet its old and
    /// new boxes and those that read it, until nothing more is added. A removed feature's
    /// findings are dropped.
    pub fn revalidate(
        &mut self,
        layers: &Layers,
        ruleset: Option<&Ruleset>,
        change: &Change,
    ) -> Revalidation {
        let mut work: BTreeSet<Subject> = BTreeSet::from([Subject::City]);
        if change.ruleset {
            work.extend(self.ruleset_readers.iter().cloned());
        }
        let mut changed: BTreeSet<Subject> = BTreeSet::new();
        for id in &change.features {
            // An edit can give two layers the same identifier, so a changed identifier is the
            // feature of every layer that had it before the edit or has it after.
            let mut feature_layers: BTreeSet<usize> = (0..LAYERS.len())
                .filter(|&layer| {
                    self.entries.contains_key(&Subject::Feature {
                        layer,
                        id: id.clone(),
                    })
                })
                .collect();
            feature_layers.extend(FeatureHandle::layers_of(layers, id));
            for layer in feature_layers {
                let subject = Subject::Feature {
                    layer,
                    id: id.clone(),
                };
                if let Some(readers) = self.readers.get(&subject) {
                    work.extend(readers.iter().cloned());
                }
                let after = FeatureHandle::resolve(layers, layer, id)
                    .map(|handle| references(layers, handle))
                    .unwrap_or_default();
                let before = self.references.set(&subject, after.clone());
                for named in before.iter().chain(&after) {
                    self.add_if_reads_referrers(named, &mut work);
                }
                // The references to a removed or replaced feature no longer resolve.
                let referrers: Vec<Subject> = self
                    .references
                    .named_by
                    .get(&subject)
                    .map(|set| set.iter().cloned().collect())
                    .unwrap_or_default();
                for referrer in referrers {
                    let names = match &referrer {
                        Subject::Feature { layer, id } => {
                            FeatureHandle::resolve(layers, *layer, id)
                                .map(|handle| references(layers, handle))
                                .unwrap_or_default()
                        }
                        Subject::City => Vec::new(),
                    };
                    self.references.set(&referrer, names);
                }
                changed.insert(subject);
            }
        }
        work.extend(changed.iter().cloned());

        let mut before: BTreeMap<Subject, Vec<Finding>> = BTreeMap::new();
        while let Some(subject) = work.pop_first() {
            let old = self.entries.get(&subject);
            let old_bounds = old.and_then(|entry| entry.bounds);
            if let Some(entry) = old {
                before
                    .entry(subject.clone())
                    .or_insert_with(|| entry.findings.clone());
            } else {
                before.entry(subject.clone()).or_default();
            }
            let is_changed = changed.remove(&subject);
            let exists = match &subject {
                Subject::Feature { layer, id } => {
                    FeatureHandle::resolve(layers, *layer, id).is_some()
                }
                Subject::City => true,
            };
            if !exists {
                self.add_neighbours(old_bounds, &subject, &mut work);
                if let Some(readers) = self.readers.get(&subject) {
                    work.extend(readers.iter().cloned());
                }
                self.forget(&subject);
                continue;
            }
            // The subject's own box is not among its neighbours, so it can be checked before its
            // box is moved.
            let evaluation = self.evaluate(layers, ruleset, &subject);
            let bounds = evaluation.bounds;
            if is_changed || bounds != old_bounds {
                self.add_neighbours(old_bounds, &subject, &mut work);
                self.add_neighbours(bounds, &subject, &mut work);
                if let Some(readers) = self.readers.get(&subject) {
                    work.extend(readers.iter().cloned());
                }
            }
            self.place(&subject, bounds);
            self.keep(subject, evaluation);
        }

        let mut revalidation = Revalidation::default();
        for (subject, old) in before {
            let new = self
                .entries
                .get(&subject)
                .map(|entry| entry.findings.as_slice())
                .unwrap_or_default();
            revalidation.removed.extend(difference(&old, new));
            revalidation.added.extend(difference(new, &old));
            revalidation.rechecked.push(subject);
        }
        revalidation
    }

    /// A context for checking `subject`.
    fn context<'a>(
        &'a self,
        layers: &'a Layers,
        ruleset: Option<&'a Ruleset>,
        subject: &'a Subject,
    ) -> Context<'a> {
        Context::new(
            subject,
            layers,
            ruleset,
            &self.neighbourhood,
            &self.references,
        )
    }

    /// Works out `subject`'s box and runs every check of it.
    fn evaluate(
        &self,
        layers: &Layers,
        ruleset: Option<&Ruleset>,
        subject: &Subject,
    ) -> Evaluation {
        let mut context = self.context(layers, ruleset, subject);
        let bounds = context.bounds();
        let mut findings = Vec::new();
        for check in self.checks {
            findings.extend(check(&mut context));
        }
        Evaluation {
            bounds,
            reads: context.into_reads(),
            findings,
        }
    }

    /// Puts `subject`'s box in the spatial index, or takes it out if it has none.
    fn place(&mut self, subject: &Subject, bounds: Option<Rect>) {
        let key = match self.entries.get(subject).and_then(|entry| entry.key) {
            Some(key) => key,
            None if subject == &Subject::City => return,
            None => {
                let key = self.next_key;
                self.next_key += 1;
                self.neighbourhood.keys.insert(key, subject.clone());
                // The entry holds the key from now on, even before the subject's checks run.
                self.entries.insert(
                    subject.clone(),
                    Entry {
                        key: Some(key),
                        bounds: None,
                        reads: Reads::default(),
                        findings: Vec::new(),
                    },
                );
                key
            }
        };
        match bounds {
            Some(bounds) => {
                self.neighbourhood.index.insert(key, bounds);
            }
            None => {
                self.neighbourhood.index.remove(&key);
            }
        }
        if let Some(entry) = self.entries.get_mut(subject) {
            entry.bounds = bounds;
        }
    }

    /// Keeps what checking `subject` found and read, in place of what it had.
    fn keep(&mut self, subject: Subject, evaluation: Evaluation) {
        let key = self.entries.get(&subject).and_then(|entry| entry.key);
        self.unread(&subject);
        for read in &evaluation.reads.features {
            self.readers
                .entry(read.clone())
                .or_default()
                .insert(subject.clone());
        }
        if evaluation.reads.ruleset {
            self.ruleset_readers.insert(subject.clone());
        }
        let entry = Entry {
            key,
            bounds: evaluation.bounds,
            reads: evaluation.reads,
            findings: evaluation.findings,
        };
        self.entries.insert(subject, entry);
    }

    /// Forgets what `subject`'s checks read.
    fn unread(&mut self, subject: &Subject) {
        let Some(entry) = self.entries.get(subject) else {
            return;
        };
        for read in &entry.reads.features {
            if let Some(readers) = self.readers.get_mut(read) {
                readers.remove(subject);
                if readers.is_empty() {
                    self.readers.remove(read);
                }
            }
        }
        self.ruleset_readers.remove(subject);
    }

    /// Forgets a subject that is no longer in the city, and its findings.
    fn forget(&mut self, subject: &Subject) {
        self.unread(subject);
        if let Some(entry) = self.entries.remove(subject)
            && let Some(key) = entry.key
        {
            self.neighbourhood.index.remove(&key);
            self.neighbourhood.keys.remove(&key);
        }
    }

    /// Adds to `work` the subjects other than `subject` whose boxes meet `bounds`.
    fn add_neighbours(
        &self,
        bounds: Option<Rect>,
        subject: &Subject,
        work: &mut BTreeSet<Subject>,
    ) {
        let Some(bounds) = bounds else {
            return;
        };
        for key in self.neighbourhood.index.query_rect(bounds) {
            let neighbour = &self.neighbourhood.keys[&key];
            if neighbour != subject {
                work.insert(neighbour.clone());
            }
        }
    }

    /// Adds `subject` to `work` if its checks read the features that name it.
    fn add_if_reads_referrers(&self, subject: &Subject, work: &mut BTreeSet<Subject>) {
        if self
            .entries
            .get(subject)
            .is_some_and(|entry| entry.reads.referrers)
        {
            work.insert(subject.clone());
        }
    }
}

/// The findings of `a` that `b` does not have, counting repeats, in the order of `a`.
fn difference(a: &[Finding], b: &[Finding]) -> Vec<Finding> {
    let mut unmatched: Vec<&Finding> = b.iter().collect();
    let mut out = Vec::new();
    for finding in a {
        match unmatched.iter().position(|other| *other == finding) {
            Some(i) => {
                unmatched.swap_remove(i);
            }
            None => out.push(finding.clone()),
        }
    }
    out
}

/// Validates every feature of `layers`, and the city as a whole, against `ruleset`, and returns
/// the findings, as [`Validation::findings`] orders them.
#[must_use]
pub fn validate(layers: &Layers, ruleset: Option<&Ruleset>) -> Vec<Finding> {
    Validation::new(layers, ruleset).findings()
}

/// Works out who lives in each dwelling, asked of the dwellings in identifier order, and then in
/// each building not yet divided into dwellings, if those are asked of. A household lives in one
/// home, the first, however many it holds.
#[derive(Default)]
pub struct Residents {
    open_holdings: BTreeSet<Handle<Holding>>,
    households: BTreeSet<Handle<Household>>,
}

impl Residents {
    /// The household that lives in the next dwelling: an open holder or an authored household.
    /// `held` are the holdings of the dwelling or, if it has none, of the parcel it stands on.
    /// `None` where the document does not give who lives there, as where an actor or a landlord
    /// holds it, or a household that lives in an earlier dwelling.
    pub fn resident<'h>(
        &mut self,
        ruleset: &Ruleset,
        held: &'h [(Handle<Holding>, HoldingRow)],
    ) -> Option<&'h Holder> {
        let (holding, holder) = occupier(ruleset, held)?;
        let first = match holder {
            Holder::Open(_) => self.open_holdings.insert(holding),
            Holder::Party(Party::Household(household)) => self.households.insert(*household),
            Holder::Party(Party::Actor(_)) => false,
        };
        first.then_some(holder)
    }
}

/// The holding whose holder occupies what `held` are the holdings of, and that holder, one at the
/// bottom of a chain and not a landlord, who lets it to a household the document does not give.
/// Of several, an authored household comes before an open holder, and that before an actor, and
/// then the first is taken.
#[must_use]
pub fn occupier<'h>(
    ruleset: &Ruleset,
    held: &'h [(Handle<Holding>, HoldingRow)],
) -> Option<(Handle<Holding>, &'h Holder)> {
    let owners = &ruleset.mechanisms.holdings.owner_kinds;
    likeliest(held, |holder| match holder {
        Holder::Open(open) => owners
            .get(open.owner_kind.as_str())
            .is_some_and(|owner| !owner.lets),
        Holder::Party(_) => true,
    })
}

/// The holding by which someone holds what `held` are the holdings of, landlords included, and
/// that holder: the one at the bottom of a chain, and of several, the one [`occupier`] would take.
#[must_use]
pub fn last_holder(held: &[(Handle<Holding>, HoldingRow)]) -> Option<(Handle<Holding>, &Holder)> {
    likeliest(held, |_| true)
}

/// Of the holdings of `held` at the bottom of a chain whose holders `admit` accepts, the likeliest
/// by [`occupier_rank`], and then the first.
fn likeliest(
    held: &[(Handle<Holding>, HoldingRow)],
    admit: impl Fn(&Holder) -> bool,
) -> Option<(Handle<Holding>, &Holder)> {
    held.iter()
        .filter(|(handle, _)| held.iter().all(|(_, row)| row.held_of != Some(*handle)))
        .filter(|(_, row)| admit(&row.holder))
        .min_by_key(|(_, row)| Reverse(occupier_rank(&row.holder)))
        .map(|(handle, row)| (*handle, &row.holder))
}

/// How likely a holder of a dwelling, or of the parcel it stands on, is to live there, the higher
/// the likelier: an authored household before an open holder, whom an ordinary household fills, and
/// that before an actor.
fn occupier_rank(holder: &Holder) -> u8 {
    match holder {
        Holder::Party(Party::Actor(_)) => 0,
        Holder::Open(_) => 1,
        Holder::Party(Party::Household(_)) => 2,
    }
}

#[cfg(test)]
mod tests;
