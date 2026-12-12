//! One feature as one line of JSON.

use std::fmt;

use serde::de::{DeserializeOwned, Deserializer, MapAccess, Visitor};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::error::{LineError, SaveError};
use super::feature::{Feature, Status};
use super::id::Id;

/// The keys of the envelope, which no layer's record may use.
pub const ENVELOPE_KEYS: [&str; 4] = ["id", "layer", "status", "external"];

/// A line read but not yet typed: the envelope, the layer if the line names one, and the other
/// fields, which belong to the layer's record.
#[derive(Debug)]
pub(super) struct RawLine {
    pub id: Id,
    pub layer: Option<String>,
    pub status: Status,
    pub external: Option<String>,
    pub fields: Map<String, Value>,
}

/// A JSON object's members in the order written, repeated keys included.
struct Members(Vec<(String, Value)>);

impl<'de> Deserialize<'de> for Members {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct MembersVisitor;

        impl<'de> Visitor<'de> for MembersVisitor {
            type Value = Members;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a JSON object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Members, A::Error> {
                let mut members = Vec::new();
                while let Some(member) = map.next_entry()? {
                    members.push(member);
                }
                Ok(Members(members))
            }
        }

        deserializer.deserialize_map(MembersVisitor)
    }
}

/// serde_json's message without its position, which for one line is only a column.
fn json_message(error: &serde_json::Error) -> String {
    let message = error.to_string();
    match message.rsplit_once(" at line ") {
        Some((text, _)) if error.column() > 0 => format!("{text} at column {}", error.column()),
        Some((text, _)) => text.to_owned(),
        None => message,
    }
}

fn take_string(
    fields: &mut Map<String, Value>,
    key: &'static str,
) -> Result<Option<String>, LineError> {
    match fields.remove(key) {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(_) => Err(LineError::NotAString(key)),
    }
}

/// Reads the envelope of one line, which holds one JSON object, and keeps its other fields.
pub(super) fn decode(text: &str) -> Result<RawLine, LineError> {
    if text.trim().is_empty() {
        return Err(LineError::Blank);
    }
    let Members(members) =
        serde_json::from_str(text).map_err(|error| LineError::Json(json_message(&error)))?;
    let mut fields = Map::new();
    for (key, value) in members {
        if fields.contains_key(&key) {
            return Err(LineError::RepeatedKey(key));
        }
        fields.insert(key, value);
    }
    let id = take_string(&mut fields, "id")?.ok_or(LineError::Missing("id"))?;
    let id = Id::new(&id).map_err(|error| LineError::BadId(id, error))?;
    let layer = take_string(&mut fields, "layer")?;
    let status = take_string(&mut fields, "status")?.ok_or(LineError::Missing("status"))?;
    let status = Status::parse(&status).ok_or(LineError::BadStatus(status))?;
    let external = take_string(&mut fields, "external")?;
    if external.as_deref() == Some("") {
        return Err(LineError::EmptyExternal);
    }
    Ok(RawLine {
        id,
        layer,
        status,
        external,
        fields,
    })
}

/// Types a line's remaining fields as a layer's record.
pub(super) fn record<R: DeserializeOwned>(fields: Map<String, Value>) -> Result<R, LineError> {
    R::deserialize(Value::Object(fields)).map_err(|error| LineError::Record(error.to_string()))
}

fn push_json(line: &mut String, value: &str) {
    line.push_str(&serde_json::to_string(value).expect("a string always serialises"));
}

/// Writes one feature as a line in the canonical form, ending in a line feed. `layer` is given
/// for a feature in a city block's generated file.
pub(super) fn encode<R: Serialize>(
    feature: &Feature<R>,
    layer: Option<&str>,
) -> Result<String, SaveError> {
    let record = serde_json::to_string(&feature.record).map_err(|error| SaveError::Record {
        id: feature.id.clone(),
        message: error.to_string(),
    })?;
    let fail = |message: String| SaveError::Record {
        id: feature.id.clone(),
        message,
    };
    // Read the record back, so that the line is one that loading accepts.
    let inner = match serde_json::from_str::<Members>(&record) {
        Ok(Members(members)) => {
            let mut keys: Vec<&str> = members.iter().map(|(key, _)| key.as_str()).collect();
            if let Some(key) = keys.iter().find(|key| ENVELOPE_KEYS.contains(key)) {
                return Err(fail(format!(
                    "the record has the field `{key}`, which belongs to the envelope"
                )));
            }
            keys.sort_unstable();
            if let Some(pair) = keys.windows(2).find(|pair| pair[0] == pair[1]) {
                return Err(fail(format!(
                    "the record has the field `{}` twice",
                    pair[0]
                )));
            }
            &record[1..record.len() - 1]
        }
        Err(_) => {
            return Err(fail(format!(
                "the record serialises to {record}, not a JSON object"
            )));
        }
    };
    let mut line = String::with_capacity(record.len() + 64);
    line.push_str("{\"id\":");
    push_json(&mut line, feature.id.as_str());
    if let Some(layer) = layer {
        line.push_str(",\"layer\":");
        push_json(&mut line, layer);
    }
    line.push_str(",\"status\":\"");
    line.push_str(feature.status.as_str());
    line.push('"');
    if let Some(external) = &feature.external {
        if external.is_empty() {
            return Err(SaveError::EmptyExternal(feature.id.clone()));
        }
        line.push_str(",\"external\":");
        push_json(&mut line, external);
    }
    if !inner.is_empty() {
        line.push(',');
        line.push_str(inner);
    }
    line.push_str("}\n");
    Ok(line)
}
