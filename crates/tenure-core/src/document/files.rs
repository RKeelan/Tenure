//! The layer files of a city directory: where each feature is stored, reading them, and writing
//! them.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Map, Value};

use super::error::{LineError, LoadError, Location, SaveError};
use super::feature::{Feature, Layer, LayerFeatures, LayerSpec, Placement, Status};
use super::id::{GeneratedParts, Id};
use super::line::{self, RawLine};

/// The directory of authored layer files.
pub const AUTHORED_DIR: &str = "authored";
/// The directory of generated layer files.
pub const GENERATED_DIR: &str = "generated";
/// The directory of the generated files of city blocks.
pub const CITY_BLOCKS_DIR: &str = "generated/blocks";
/// The extension of every layer file.
pub const EXTENSION: &str = ".jsonl";

/// The file of a layer's authored features.
#[must_use]
pub fn authored_file(layer: &str) -> String {
    format!("{AUTHORED_DIR}/{layer}{EXTENSION}")
}

/// The file of the generated features of a layer that is not inside city blocks.
#[must_use]
pub fn generated_file(layer: &str) -> String {
    format!("{GENERATED_DIR}/{layer}{EXTENSION}")
}

/// The file of a city block's generated features, of every layer inside city blocks.
#[must_use]
pub fn city_block_file(city_block: &str) -> String {
    format!("{CITY_BLOCKS_DIR}/{city_block}{EXTENSION}")
}

/// What a file holds, which follows from where it is.
enum FileKind {
    Authored(LayerSpec),
    Generated(LayerSpec),
    CityBlock(Id),
}

fn classify(file: &str, layers: &[LayerSpec]) -> Result<FileKind, LoadError> {
    let unexpected = |message: String| LoadError::UnexpectedFile {
        file: file.to_owned(),
        message,
    };
    let layer = |name: &str| {
        layers
            .iter()
            .find(|spec| spec.name == name)
            .copied()
            .ok_or_else(|| unexpected(format!("there is no layer {name:?}")))
    };
    let Some((dir, name)) = file
        .strip_suffix(EXTENSION)
        .and_then(|stem| stem.rsplit_once('/'))
    else {
        return Err(unexpected(
            "this is not where a layer file belongs".to_owned(),
        ));
    };
    match dir {
        AUTHORED_DIR => layer(name).map(FileKind::Authored),
        GENERATED_DIR => {
            let spec = layer(name)?;
            match spec.placement {
                Placement::Plane => Ok(FileKind::Generated(spec)),
                Placement::CityBlocks => Err(unexpected(format!(
                    "the layer `{name}` is inside city blocks, so its generated features belong \
                     in {CITY_BLOCKS_DIR}/<city block>{EXTENSION}"
                ))),
            }
        }
        CITY_BLOCKS_DIR => Id::new(name)
            .map(FileKind::CityBlock)
            .map_err(|error| unexpected(format!("{name:?} is not a valid identifier: {error}"))),
        _ => Err(unexpected(
            "this is not where a layer file belongs".to_owned(),
        )),
    }
}

/// A feature read from a file, with its record's fields not yet typed.
struct RawFeature {
    at: Location,
    id: Id,
    status: Status,
    external: Option<String>,
    fields: Map<String, Value>,
}

/// The parts of a generated feature's identifier, or the error that it has none.
fn generated_parts(line: &RawLine) -> Result<GeneratedParts<'_>, LineError> {
    line.id
        .generated_parts()
        .ok_or_else(|| LineError::NotGeneratedForm(line.id.clone()))
}

/// Checks a line against the file it is in, and returns the name of its layer.
fn place_line(
    line: &RawLine,
    kind: &FileKind,
    layers: &[LayerSpec],
) -> Result<&'static str, LineError> {
    match kind {
        FileKind::Authored(spec) | FileKind::Generated(spec) => {
            if line.layer.is_some() {
                return Err(LineError::UnexpectedLayer);
            }
            if matches!(kind, FileKind::Authored(_)) {
                if line.status == Status::Generated {
                    return Err(LineError::GeneratedInAuthored);
                }
            } else {
                if line.status != Status::Generated {
                    return Err(LineError::AuthoredInGenerated);
                }
                generated_parts(line)?;
            }
            Ok(spec.name)
        }
        FileKind::CityBlock(city_block) => {
            let name = line.layer.as_deref().ok_or(LineError::MissingLayer)?;
            let spec = layers
                .iter()
                .find(|spec| spec.name == name)
                .ok_or_else(|| LineError::UnknownLayer(name.to_owned()))?;
            if spec.placement != Placement::CityBlocks {
                return Err(LineError::NotInCityBlocks(spec.name));
            }
            if line.status != Status::Generated {
                return Err(LineError::AuthoredInGenerated);
            }
            if generated_parts(line)?.scope != city_block.as_str() {
                return Err(LineError::OtherCityBlock {
                    id: line.id.clone(),
                    city_block: city_block.clone(),
                });
            }
            Ok(spec.name)
        }
    }
}

/// The features of a city document read from its files, by layer, with each feature's record not
/// yet typed. [`ParsedDocument::take`] types one layer's records.
pub struct ParsedDocument {
    layers: BTreeMap<&'static str, Vec<RawFeature>>,
    city_blocks: Vec<Id>,
}

impl ParsedDocument {
    /// Reads the layer files of the city directory at `root`: every file whose name ends in
    /// `.jsonl` in `authored`, `generated` and `generated/blocks`. Other files, and other
    /// directories, are not read. A directory that does not exist holds no files.
    ///
    /// # Errors
    ///
    /// As [`ParsedDocument::from_files`], and [`LoadError::Read`] if `root` is not a directory or
    /// a file or directory cannot be read.
    pub fn read_dir(root: &Path, layers: &[LayerSpec]) -> Result<Self, LoadError> {
        let read_error = |file: &str, error: std::io::Error| LoadError::Read {
            file: file.to_owned(),
            message: error.to_string(),
        };
        if !root.is_dir() {
            return Err(LoadError::Read {
                file: ".".to_owned(),
                message: "the city directory does not exist".to_owned(),
            });
        }
        let mut files = Vec::new();
        for dir in [AUTHORED_DIR, GENERATED_DIR, CITY_BLOCKS_DIR] {
            let path = root.join(dir);
            if !path.is_dir() {
                continue;
            }
            for entry in std::fs::read_dir(&path).map_err(|error| read_error(dir, error))? {
                let entry = entry.map_err(|error| read_error(dir, error))?;
                let name = entry.file_name();
                let name = name.to_string_lossy();
                let file = format!("{dir}/{name}");
                if !name.ends_with(EXTENSION) || !entry.path().is_file() {
                    continue;
                }
                let bytes =
                    std::fs::read(entry.path()).map_err(|error| read_error(&file, error))?;
                files.push((file, bytes));
            }
        }
        Self::from_files(files, layers)
    }

    /// Reads a city document from the contents of its layer files, each given with its path
    /// relative to the city directory, with `/` between its parts. The document has the layers
    /// `layers`; a layer with no file has no features of that kind.
    ///
    /// # Errors
    ///
    /// The first error found, reading the files in order of path and each file from its first
    /// line:
    ///
    /// * [`LoadError::UnexpectedFile`] for a file that is not where a layer file belongs, or names
    ///   a layer that is not in `layers`;
    /// * [`LoadError::Line`] for a line that is not a feature or does not belong in its file, or
    ///   whose identifier does not sort after the line before;
    /// * [`LoadError::Duplicate`] for two features with one identifier, in one file or in two.
    pub fn from_files(
        files: impl IntoIterator<Item = (String, Vec<u8>)>,
        layers: &[LayerSpec],
    ) -> Result<Self, LoadError> {
        let files: BTreeMap<String, Vec<u8>> = files.into_iter().collect();
        let mut document = Self {
            layers: layers.iter().map(|spec| (spec.name, Vec::new())).collect(),
            city_blocks: Vec::new(),
        };
        for (file, bytes) in &files {
            let kind = classify(file, layers)?;
            document.read_file(file, bytes, &kind, layers)?;
            if let FileKind::CityBlock(city_block) = kind {
                document.city_blocks.push(city_block);
            }
        }
        document.city_blocks.sort();
        for features in document.layers.values_mut() {
            features.sort_by(|a, b| a.id.cmp(&b.id));
        }
        document.check_unique()?;
        Ok(document)
    }

    fn read_file(
        &mut self,
        file: &str,
        bytes: &[u8],
        kind: &FileKind,
        layers: &[LayerSpec],
    ) -> Result<(), LoadError> {
        let at = |line: usize| Location {
            file: file.to_owned(),
            line,
        };
        let text = std::str::from_utf8(bytes).map_err(|error| {
            let line = bytes[..error.valid_up_to()]
                .iter()
                .filter(|&&b| b == b'\n')
                .count();
            LoadError::Line {
                at: at(line + 1),
                error: LineError::NotUtf8,
            }
        })?;
        let text = text.strip_suffix('\n').unwrap_or(text);
        if text.is_empty() {
            return Ok(());
        }
        let mut previous: Option<Id> = None;
        for (index, line) in text.split('\n').enumerate() {
            let number = index + 1;
            let line = line.strip_suffix('\r').unwrap_or(line);
            let fail = |error| LoadError::Line {
                at: at(number),
                error,
            };
            let raw = line::decode(line).map_err(fail)?;
            let layer = place_line(&raw, kind, layers).map_err(fail)?;
            if let Some(previous) = &previous {
                if raw.id == *previous {
                    return Err(LoadError::Duplicate {
                        id: raw.id,
                        first: at(number - 1),
                        second: at(number),
                    });
                }
                if raw.id < *previous {
                    return Err(fail(LineError::Unsorted {
                        id: raw.id,
                        previous: previous.clone(),
                    }));
                }
            }
            previous = Some(raw.id.clone());
            self.layers
                .get_mut(layer)
                .expect("every layer has an entry")
                .push(RawFeature {
                    at: at(number),
                    id: raw.id,
                    status: raw.status,
                    external: raw.external,
                    fields: raw.fields,
                });
        }
        Ok(())
    }

    /// Checks that no identifier is used by two features, in any layers.
    fn check_unique(&self) -> Result<(), LoadError> {
        let mut all: Vec<(&Id, &Location)> = self
            .layers
            .values()
            .flatten()
            .map(|feature| (&feature.id, &feature.at))
            .collect();
        all.sort();
        match all.windows(2).find(|pair| pair[0].0 == pair[1].0) {
            Some(pair) => Err(LoadError::Duplicate {
                id: pair[0].0.clone(),
                first: pair[0].1.clone(),
                second: pair[1].1.clone(),
            }),
            None => Ok(()),
        }
    }

    /// The city blocks that have a generated file, in identifier order. Whether each is a city
    /// block of the document is for the cadastre to check.
    #[must_use]
    pub fn city_blocks(&self) -> &[Id] {
        &self.city_blocks
    }

    /// Takes the features of layer `L`, authored and generated together, in identifier order,
    /// each with the line it was read from, and types their records. A second call gives no
    /// features.
    ///
    /// # Errors
    ///
    /// [`LoadError::Line`] with [`LineError::Record`] for the first feature whose fields are not a
    /// record of the layer.
    ///
    /// # Panics
    ///
    /// If `L` is not one of the layers the document was read with.
    pub fn take<L: Layer>(&mut self) -> Result<LayerFeatures<L::Record>, LoadError> {
        let raw = std::mem::take(
            self.layers
                .get_mut(L::SPEC.name)
                .expect("the document was read with this layer"),
        );
        raw.into_iter()
            .map(|feature| {
                let record = line::record(feature.fields).map_err(|error| LoadError::Line {
                    at: feature.at.clone(),
                    error,
                })?;
                Ok((
                    feature.at,
                    Feature {
                        id: feature.id,
                        status: feature.status,
                        external: feature.external,
                        record,
                    },
                ))
            })
            .collect()
    }
}

/// Collects the features of a city document and writes them as layer files in the canonical form.
#[derive(Default)]
pub struct DocumentWriter {
    files: BTreeMap<String, Vec<(Id, String)>>,
}

impl DocumentWriter {
    /// A writer with no features.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a feature of layer `L`, in the file where it belongs: the layer's authored file, or
    /// for a generated feature its city block's file or the layer's generated file.
    ///
    /// # Errors
    ///
    /// [`SaveError::NotGeneratedForm`] for a generated feature without a generated identifier,
    /// [`SaveError::EmptyExternal`] for an empty external reference, and [`SaveError::Record`]
    /// for a record that does not serialise to a JSON object.
    pub fn add<L: Layer>(&mut self, feature: &Feature<L::Record>) -> Result<(), SaveError> {
        let spec = L::SPEC;
        let (file, layer) = if feature.status == Status::Generated {
            let parts = feature
                .id
                .generated_parts()
                .ok_or_else(|| SaveError::NotGeneratedForm(feature.id.clone()))?;
            match spec.placement {
                Placement::CityBlocks => (city_block_file(parts.scope), Some(spec.name)),
                Placement::Plane => (generated_file(spec.name), None),
            }
        } else {
            (authored_file(spec.name), None)
        };
        let text = line::encode(feature, layer)?;
        self.files
            .entry(file)
            .or_default()
            .push((feature.id.clone(), text));
        Ok(())
    }

    /// Adds every feature of `features`, as [`DocumentWriter::add`] does.
    ///
    /// # Errors
    ///
    /// As [`DocumentWriter::add`], for the first feature that fails.
    pub fn add_all<L: Layer>(
        &mut self,
        features: impl IntoIterator<Item = Feature<L::Record>>,
    ) -> Result<(), SaveError> {
        features
            .into_iter()
            .try_for_each(|feature| self.add::<L>(&feature))
    }

    /// The contents of every layer file that has features, by path relative to the city
    /// directory. Each file's lines are sorted by identifier. A layer file of the directory that
    /// is not among them has no features and is to be removed.
    ///
    /// # Errors
    ///
    /// [`SaveError::Duplicate`] if two features have the same identifier.
    pub fn finish(mut self) -> Result<BTreeMap<String, Vec<u8>>, SaveError> {
        let mut ids: Vec<&Id> = self.files.values().flatten().map(|(id, _)| id).collect();
        ids.sort();
        if let Some(pair) = ids.windows(2).find(|pair| pair[0] == pair[1]) {
            return Err(SaveError::Duplicate(pair[0].clone()));
        }
        Ok(std::mem::take(&mut self.files)
            .into_iter()
            .map(|(file, mut lines)| {
                lines.sort_by(|a, b| a.0.cmp(&b.0));
                let bytes = lines.into_iter().flat_map(|(_, text)| text.into_bytes());
                (file, bytes.collect())
            })
            .collect())
    }
}
