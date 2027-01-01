//! Reads the catalogues named by a tileset's manifest and validates each against its own
//! definition in the shared schema. See `docs/specs/tileset.md`.

mod document;

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use flate2::{Compression, write::GzEncoder};
use jsonschema::error::{ValidationError, ValidationErrorKind};
use serde::ser::{SerializeMap, Serializer};
use serde_json::{Value, value::RawValue};
use tenure_buildings::names::Names;
use tenure_town::package::Package;

#[cfg(test)]
mod tests;
#[cfg(test)]
pub use tests::example;

/// The generator reads just the fields it draws. The client also needs the rest of the package,
/// including the images of the surfaces, and the French town uses the landmarks' site data.
pub struct Tileset {
    pub package: Package,
    pub data: String,
    pub landmarks: Value,
    /// Referenced images, in the order in which the client copies them
    pub textures: Vec<String>,
}

const SCHEMA: &str = include_str!("../../../schema/tileset-v1.json");
const SCHEMA_ID: &str = "urn:tenure:tileset-v1";
const CATALOGUES: [&str; 7] = [
    "Buildings",
    "Materials",
    "Parts",
    "Works",
    "Landmarks",
    "Far",
    "Library",
];

/// Check the path before opening a catalogue or copying an asset. All paths are relative to
/// the package root, including those in a catalogue in a subdirectory.
pub fn file(folder: &Path, name: &str) -> Result<PathBuf, String> {
    let invalid = || format!("Invalid tileset path {name}");
    let mut path = folder
        .canonicalize()
        .map_err(|e| format!("{}: {e}", folder.display()))?;
    for part in name.split('/') {
        if part.is_empty()
            || part.starts_with('.')
            || part.ends_with('.')
            || !part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
            || device(part)
        {
            return Err(invalid());
        }
        path.push(part);
    }
    let resolved = path.canonicalize().map_err(|e| format!("{name}: {e}"))?;
    if resolved != path || !resolved.is_file() {
        return Err(invalid());
    }
    Ok(resolved)
}

/// Windows also recognises device names with an extension, such as `nul.json`.
fn device(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    matches!(stem.as_str(), "aux" | "con" | "nul" | "prn")
        || matches!(
            stem.as_bytes(),
            [b'c', b'o', b'm', b'0'..=b'9'] | [b'l', b'p', b't', b'0'..=b'9']
        )
}

struct Budget {
    plain: usize,
    compressed: usize,
}

impl Budget {
    /// Count the manifest and every catalogue, each compressed separately at level 9.
    fn read(&mut self, folder: &Path, name: &str) -> Result<String, String> {
        let path = file(folder, name)?;
        let mut bytes = Vec::new();
        File::open(path)
            .and_then(|f| f.take(self.plain as u64 + 1).read_to_end(&mut bytes))
            .map_err(|e| format!("{name}: {e}"))?;
        self.plain = self
            .plain
            .checked_sub(bytes.len())
            .ok_or("Tileset catalogues exceed 4 MB")?;
        let text = String::from_utf8(bytes).map_err(|e| format!("{name}: {e}"))?;
        let mut gzip = GzEncoder::new(Vec::new(), Compression::best());
        let bytes = gzip
            .write_all(text.as_bytes())
            .and_then(|()| gzip.finish())
            .map_err(|e| format!("{name}: {e}"))?;
        self.compressed = self
            .compressed
            .checked_sub(bytes.len())
            .ok_or("Compressed tileset catalogues exceed 1 MB")?;
        Ok(text)
    }
}

/// Prefer a schema for the right type of value, work operation or gallery form. Of the
/// remaining schemas, prefer one that recognises the fields that are present.
fn mismatch(path: &str, branch: &[ValidationError<'_>]) -> (bool, bool, usize, usize, usize) {
    let mut wrong_type = false;
    let mut wrong_choice = false;
    let mut extra_grades = false;
    let mut missing_fields = false;
    let mut unknown = 0;
    let mut here = 0;
    for error in branch {
        match error.instance_path().as_str().strip_prefix(path) {
            Some("") => {
                here += 1;
                match error.kind() {
                    ValidationErrorKind::Type { .. } => wrong_type = true,
                    ValidationErrorKind::Required { .. } => missing_fields = true,
                    ValidationErrorKind::AdditionalProperties { unexpected } => {
                        unknown += unexpected.len();
                        extra_grades |= unexpected.iter().any(|key| key == "grades");
                    }
                    _ => {}
                }
            }
            Some("/operation" | "/form") => {
                wrong_choice |= matches!(
                    error.kind(),
                    ValidationErrorKind::Constant { .. } | ValidationErrorKind::Enum { .. }
                );
            }
            _ => {}
        }
    }
    // Grades select the graded rule unless the plain rule already has all its required fields.
    wrong_choice |= extra_grades && missing_fields;
    (wrong_type, wrong_choice, unknown, here, branch.len())
}

/// Report the most specific failure of the best matching schema.
fn cause<'a, 'i>(error: &'a ValidationError<'i>) -> &'a ValidationError<'i> {
    match error.kind() {
        ValidationErrorKind::OneOfNotValid { context } | ValidationErrorKind::AnyOf { context } => {
            context
                .iter()
                .min_by_key(|branch| mismatch(error.instance_path().as_str(), branch))
                .into_iter()
                .flatten()
                // Keep the first failure at a given depth, before any that depend on it.
                .rev()
                .map(cause)
                .max_by_key(|e| e.instance_path().as_str().matches('/').count())
                .unwrap_or(error)
        }
        _ => error,
    }
}

/// Additional properties and JSON pointers can contain arbitrarily long keys.
fn brief(text: &str) -> String {
    match text.char_indices().nth(512) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

/// Read the validated package without reordering maps or rounding the numbers it contains.
pub fn read(folder: &Path, ruleset: &str) -> Result<Tileset, String> {
    let schema: Value = serde_json::from_str(SCHEMA).map_err(|e| e.to_string())?;
    let registry = jsonschema::Registry::new()
        .add(SCHEMA_ID, schema)
        .map_err(|e| e.to_string())?
        .prepare()
        .map_err(|e| e.to_string())?;
    let options = jsonschema::options().with_registry(&registry);
    let check = |name: &str, text: &str, pointer: &str| {
        let value = document::read(text).map_err(|e| format!("{name}: {e}"))?;
        let validator = options
            .build_at(SCHEMA_ID, pointer)
            .map_err(|e| e.to_string())?;
        validator.validate(&value).map_err(|error| {
            let e = cause(&error);
            format!(
                "{name}{}: {}",
                brief(e.instance_path().as_str()),
                brief(&e.masked().to_string())
            )
        })?;
        Ok::<_, String>(value)
    };
    let mut budget = Budget {
        plain: 4_000_000,
        compressed: 1_000_000,
    };
    let text = budget.read(folder, "tileset.json")?;
    let manifest = check("tileset.json", &text, "")?;
    let id = manifest["id"].as_str().ok_or("Missing tileset id")?;
    if id != ruleset {
        return Err(format!(
            "Expected a tileset for {ruleset}, but this one is for {id}"
        ));
    }
    let mut landmarks = Value::Null;
    let mut materials = Value::Null;
    let mut catalogues = BTreeMap::new();
    for definition in CATALOGUES {
        let key = definition.to_ascii_lowercase();
        let Some(name) = manifest[&key].as_str() else {
            // The manifest schema requires every catalogue except the library.
            continue;
        };
        let contents = budget.read(folder, name)?;
        let value = check(name, &contents, &format!("/$defs/{definition}"))?;
        match key.as_str() {
            "landmarks" => landmarks = value,
            "materials" => materials = value,
            _ => {}
        }
        catalogues.insert(key, contents);
    }
    let data = join(&text, &catalogues).map_err(|e| format!("package.json: {e}"))?;
    let package: Package = tenure_buildings::catalogue::read(&data).map_err(|e| e.to_string())?;
    let mut textures = Vec::new();
    for key in package.catalogue.materials.surfaces.keys() {
        let surface = &materials["surfaces"][key];
        for image in ["baseColour", "normal", "orm"] {
            if let Some(path) = surface[image]["path"].as_str() {
                textures.push(path.to_owned());
            }
        }
    }
    Ok(Tileset {
        package,
        data,
        landmarks,
        textures,
    })
}

/// Replace catalogue paths in place. A round trip through `Value` would sort the names of
/// the parts, surfaces and building rules.
fn join(text: &str, catalogues: &BTreeMap<String, String>) -> serde_json::Result<String> {
    let fields: Names<&RawValue> = serde_json::from_str(text)?;
    let mut bytes = Vec::new();
    let mut serializer = serde_json::Serializer::new(&mut bytes);
    let mut package = serializer.serialize_map(Some(fields.len()))?;
    for (key, &field) in fields.iter() {
        let data = match catalogues.get(key) {
            Some(text) => serde_json::from_str::<&RawValue>(text)?,
            None => field,
        };
        package.serialize_entry(key, data)?;
    }
    package.end()?;
    Ok(String::from_utf8(bytes).expect("JSON is UTF-8"))
}
