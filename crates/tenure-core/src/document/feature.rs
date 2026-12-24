//! The feature envelope, layers, and the place's tables of features.

use std::fmt;
use std::marker::PhantomData;
use std::num::NonZeroU32;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};

use super::error::{LoadError, Location};
use super::id::Id;
use crate::place::KeyedBlockTable;
use crate::table::{Columns, Handle};

/// Where a feature came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Authored, and true of the setting.
    Canon,
    /// Authored to stand in until something better is known.
    Placeholder,
    /// Made by the generator.
    Generated,
}

impl Status {
    /// The status as it is written in a layer file.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Canon => "canon",
            Self::Placeholder => "placeholder",
            Self::Generated => "generated",
        }
    }

    /// The status written as `text`, if any.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        [Self::Canon, Self::Placeholder, Self::Generated]
            .into_iter()
            .find(|status| status.as_str() == text)
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Where a layer's features lie, which decides where its generated features are stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// Each feature lies inside a city block. Generated features are stored in one file for each
    /// city block, beside the generated features of the block's other layers.
    CityBlocks,
    /// Features are not tied to a city block. Generated features are stored in one file for the
    /// layer.
    Plane,
}

/// What the frame needs to know of a layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerSpec {
    /// The layer's name, which names its files and, in a city block's generated file, marks its
    /// features. It follows the rules of an identifier.
    pub name: &'static str,
    /// Where its features lie.
    pub placement: Placement,
}

/// A layer of the city document: a collection of features of one kind with a fixed schema.
///
/// The implementing type is the kind of the layer's rows in the place.
pub trait Layer {
    /// The layer's name and placement.
    const SPEC: LayerSpec;

    /// A feature's fields beyond the envelope, as they are written in a layer file. It serialises
    /// to a JSON object whose keys are none of `id`, `layer`, `status` and `external`, and it
    /// rejects unknown fields when it deserialises.
    type Record: Serialize + DeserializeOwned;
}

/// A feature: its envelope, which every feature has, and its record, whose fields depend on its
/// layer.
///
/// As JSON it is an object that holds the record under `record`. A line of a layer file has the
/// record's fields beside the envelope's instead, and a [`DocumentWriter`](super::DocumentWriter)
/// writes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Feature<R> {
    /// The feature's identifier, unique across the document.
    pub id: Id,
    /// Where the feature came from.
    pub status: Status,
    /// A reference to something outside the game, such as a floor plan file or a row in the
    /// setting's own tables, which the game stores and reports but does not interpret. Never
    /// empty.
    #[serde(
        default,
        deserialize_with = "not_null",
        skip_serializing_if = "Option::is_none"
    )]
    pub external: Option<String>,
    /// The fields of the feature's layer.
    pub record: R,
}

/// Reads the value of an optional field that is given. The field is left out for `None`, and not
/// given as null, as in a layer file.
fn not_null<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    String::deserialize(deserializer).map(Some)
}

/// The envelope of a feature without its identifier: the values of [`FrameColumns`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    /// Where the feature came from.
    pub status: Status,
    /// The feature's external reference.
    pub external: Option<String>,
}

/// The columns of the envelope, which every table of features has beside its layer's own.
#[derive(Clone, Debug, Default)]
pub struct FrameColumns {
    /// Each feature's status.
    pub status: Vec<Status>,
    /// Each feature's external reference.
    pub external: Vec<Option<Box<str>>>,
}

impl Columns for FrameColumns {
    type Row = Frame;

    fn put(&mut self, slot: usize, row: Frame) {
        let external = row.external.map(String::into_boxed_str);
        if slot == self.status.len() {
            self.status.push(row.status);
            self.external.push(external);
        } else {
            self.status[slot] = row.status;
            self.external[slot] = external;
        }
    }

    fn row(&self, slot: usize) -> Frame {
        Frame {
            status: self.status[slot],
            external: self.external[slot].as_deref().map(str::to_owned),
        }
    }

    fn gather(&mut self, order: &[usize]) {
        self.status = order.iter().map(|&slot| self.status[slot]).collect();
        self.external = order
            .iter()
            .map(|&slot| self.external[slot].take())
            .collect();
    }
}

/// The place's table of one layer's features: keyed by identifier, with the envelope in
/// [`FrameColumns`] and the layer's own values in `C`.
pub type FeatureTable<L, C> = KeyedBlockTable<L, Id, (FrameColumns, C)>;

/// A layer's features, each with the line it was read from, as
/// [`ParsedDocument::take`](super::ParsedDocument::take) gives them.
pub type LayerFeatures<R> = Vec<(Location, Feature<R>)>;

/// The handles that a layer's features will have in the table [`build_table`] builds, known
/// before the table exists, so that a feature can refer to another feature of its own layer,
/// before or after it in identifier order.
pub struct LayerHandles<'a, L> {
    ids: &'a [Id],
    kind: PhantomData<fn() -> L>,
}

impl<L> LayerHandles<'_, L> {
    /// The handle the feature `id` of this layer will have, or `None` if the layer has no such
    /// feature.
    #[must_use]
    pub fn handle(&self, id: &str) -> Option<Handle<L>> {
        let slot = self.ids.binary_search_by(|x| x.as_str().cmp(id)).ok()?;
        let slot = u32::try_from(slot).expect("a table has fewer than 2^32 slots");
        // A new table puts the nth row in slot n at the first generation.
        Some(Handle::new(slot, NonZeroU32::MIN))
    }
}

/// Builds the table of a layer from its features, which must be in strictly ascending order of
/// identifier, as [`ParsedDocument::take`](super::ParsedDocument::take) gives them. Each record
/// becomes a row by `row`, which may resolve references to features of the layers beneath through
/// their tables, and to features of this layer through the [`LayerHandles`] it is given. The rows
/// occupy slots `0..len` in identifier order, so the table needs no reordering.
///
/// # Errors
///
/// [`LoadError::Record`] if `row` fails for a feature, naming the feature, its file and its line.
///
/// # Panics
///
/// If the features are not in strictly ascending order of identifier.
pub fn build_table<L, R, C: Columns + Clone>(
    features: LayerFeatures<R>,
    mut row: impl FnMut(&Id, R, &LayerHandles<'_, L>) -> Result<C::Row, String>,
) -> Result<FeatureTable<L, C>, LoadError> {
    let ids: Vec<Id> = features.iter().map(|(_, f)| f.id.clone()).collect();
    assert!(
        ids.windows(2).all(|pair| pair[0] < pair[1]),
        "features must be in ascending order of identifier"
    );
    let handles = LayerHandles {
        ids: &ids,
        kind: PhantomData,
    };
    let mut table = FeatureTable::<L, C>::new();
    for (at, feature) in features {
        let values =
            row(&feature.id, feature.record, &handles).map_err(|message| LoadError::Record {
                at,
                id: feature.id.clone(),
                message,
            })?;
        let frame = Frame {
            status: feature.status,
            external: feature.external,
        };
        let expected = handles.handle(feature.id.as_str());
        let handle = table
            .insert(feature.id, (frame, values))
            .expect("identifiers are ascending, so none repeats");
        assert_eq!(
            Some(handle),
            expected,
            "rows take slots in identifier order"
        );
    }
    Ok(table)
}

/// The features of a table in identifier order, each with its record made from its row by
/// `record`, which may resolve handles through the tables of its own layer and those beneath.
pub fn table_features<'a, L, R, C: Columns + Clone>(
    table: &'a FeatureTable<L, C>,
    mut record: impl FnMut(&Id, C::Row) -> R + 'a,
) -> impl Iterator<Item = Feature<R>> + 'a {
    table.index().iter().map(move |(id, handle)| {
        let (frame, values) = table.get(handle).expect("the index holds only live rows");
        Feature {
            id: id.clone(),
            status: frame.status,
            external: frame.external,
            record: record(id, values),
        }
    })
}
