//! What a check is given: its subject, the city, the ruleset, and the ways of reading them that
//! record what it read, so that validation knows when to check the subject again.

use crate::document::{FeatureTable, Frame, Id, Layer};
use crate::geom::Rect;
use crate::layers::Layers;
use crate::ruleset::Ruleset;
use crate::table::{Columns, Handle};

use super::features::{FeatureHandle, Shape, layer_of, shape};
use super::{Neighbourhood, Reads, References, Subject};

/// The subject a check examines, with the city and the ruleset, and a record of what the check
/// reads.
///
/// A check may read the subject's own data freely. Everything else it reads must be recorded,
/// since the subject is checked again after an edit only when something it read changed:
///
/// - another feature's data, through [`Context::get`], or [`Context::read`] for data read from
///   [`Context::layers`] directly. A check that follows a chain of references, as from a
///   structure to the street segment of its entrance and on to the segment's nodes, reads every
///   feature along it.
/// - the ruleset, through [`Context::ruleset`].
/// - the features whose bounding boxes meet the subject's, through [`Context::neighbours`].
/// - the features that name the subject, through [`Context::referrers`].
///
/// The city is checked again after every edit, so a check of the city need not record what it reads.
pub struct Context<'a> {
    /// The subject.
    subject: &'a Subject,
    /// The subject's handle, for a feature that is in the place.
    handle: Option<FeatureHandle>,
    /// The city.
    layers: &'a Layers,
    /// The ruleset, if there is one.
    ruleset: Option<&'a Ruleset>,
    /// The spatial index of the subjects' boxes.
    neighbourhood: &'a Neighbourhood,
    /// The references between features.
    references: &'a References,
    /// The subject's shape, once it has been worked out: `None` until then, and `Some(None)` for
    /// a subject with no shape.
    shape: Option<Option<Shape>>,
    /// What the check has read.
    reads: Reads,
}

impl<'a> Context<'a> {
    /// A context for checking `subject`.
    pub(super) fn new(
        subject: &'a Subject,
        layers: &'a Layers,
        ruleset: Option<&'a Ruleset>,
        neighbourhood: &'a Neighbourhood,
        references: &'a References,
    ) -> Self {
        let handle = match subject {
            Subject::Feature { layer, id } => FeatureHandle::resolve(layers, *layer, id),
            Subject::City => None,
        };
        Context {
            subject,
            handle,
            layers,
            ruleset,
            neighbourhood,
            references,
            shape: None,
            reads: Reads::default(),
        }
    }

    /// The subject.
    #[must_use]
    pub fn subject(&self) -> &'a Subject {
        self.subject
    }

    /// The subject's identifier, or `None` for the city.
    #[must_use]
    pub fn id(&self) -> Option<&'a Id> {
        self.subject.id()
    }

    /// The subject's layer, as an index into [`LAYERS`](crate::layers::LAYERS), or `None` for
    /// the city.
    #[must_use]
    pub fn layer(&self) -> Option<usize> {
        match self.subject {
            Subject::Feature { layer, .. } => Some(*layer),
            Subject::City => None,
        }
    }

    /// The subject's handle, or `None` for the city.
    #[must_use]
    pub fn handle(&self) -> Option<FeatureHandle> {
        self.handle
    }

    /// The city. What a check reads through it of features other than the subject, it records
    /// with [`Context::read`].
    #[must_use]
    pub fn layers(&self) -> &'a Layers {
        self.layers
    }
    /// Records that the check read the data of feature `id` of layer `layer`, an index into
    /// [`LAYERS`](crate::layers::LAYERS).
    pub fn read(&mut self, layer: usize, id: &Id) {
        let feature = Subject::Feature {
            layer,
            id: id.clone(),
        };
        if &feature != self.subject {
            self.reads.features.insert(feature);
        }
    }

    /// The frame and row of feature `handle` of `table`, recording that the check read it, or
    /// `None` if it is no longer in the place.
    pub fn get<L: Layer, C: Columns + Clone>(
        &mut self,
        table: &FeatureTable<L, C>,
        handle: Handle<L>,
    ) -> Option<(Frame, C::Row)> {
        let id = table.id(handle)?;
        self.read(layer_of::<L>(), id);
        table.get(handle)
    }

    /// The ruleset, if there is one, recording that the check read it. A check that needs the
    /// ruleset and is given none makes nothing of it.
    pub fn ruleset(&mut self) -> Option<&'a Ruleset> {
        self.reads.ruleset = true;
        self.ruleset
    }

    /// The features other than the subject whose bounding boxes meet the subject's, in
    /// [`Subject`] order, recording that the check read them. A subject with no box has no
    /// neighbours.
    pub fn neighbours(&mut self) -> Vec<Subject> {
        let Some(bounds) = self.bounds() else {
            return Vec::new();
        };
        let mut found: Vec<Subject> = self
            .neighbourhood
            .index
            .query_rect(bounds)
            .into_iter()
            .map(|key| &self.neighbourhood.keys[&key])
            .filter(|subject| *subject != self.subject)
            .cloned()
            .collect();
        found.sort();
        self.reads.features.extend(found.iter().cloned());
        found
    }

    /// The features that name the subject, in [`Subject`] order, recording that the check read
    /// them. A check that reads their data also reads them through [`Context::get`].
    pub fn referrers(&mut self) -> Vec<Subject> {
        self.reads.referrers = true;
        self.references
            .named_by
            .get(self.subject)
            .map(|set| set.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// The subject's shape, for a feature of the physical layers.
    pub(crate) fn shape(&mut self) -> Option<&Shape> {
        if self.shape.is_none() {
            let shape = shape(self);
            self.shape = Some(shape);
        }
        self.shape.as_ref().and_then(Option::as_ref)
    }

    /// The subject's bounding box, if it has one.
    pub(super) fn bounds(&mut self) -> Option<Rect> {
        self.shape().and_then(|shape| shape.bounds)
    }

    /// What the check read.
    pub(super) fn into_reads(self) -> Reads {
        self.reads
    }
}
