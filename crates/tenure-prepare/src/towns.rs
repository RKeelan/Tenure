//! The reference towns that the client previews. Each supplies a survey for [`project`](crate::project::project).

#[cfg(any(test, not(target_arch = "wasm32")))]
mod french;
#[cfg(not(target_arch = "wasm32"))]
mod rome;
#[cfg(test)]
mod tests;

use serde::Deserialize;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use tenure_buildings::catalogue::read;
use tenure_buildings::failure::Failure;

use crate::faulty;
use crate::project::Fixture;

/// A market town with a churchyard and a priory reserved for models from the landmark catalogue.
#[cfg(not(target_arch = "wasm32"))]
pub fn french(landmarks: &serde_json::Value) -> Result<Fixture, Failure> {
    let data =
        tenure_gen::reference_town::french::export(landmarks).map_err(|e| faulty(e.to_string()))?;
    let has_trades = data["layers"].get("establishments").is_some();
    let source = serde_json::from_value(data).map_err(|e| faulty(e.to_string()))?;
    french::market_town(source, has_trades)
}

/// A Roman town read from an authored city directory, with blocks for its walls and waterworks.
#[cfg(not(target_arch = "wasm32"))]
pub fn imperial_rome(city_dir: &Path) -> Result<Fixture, Failure> {
    rome::town(crate::city::read_city(city_dir)?)
}

/// Weavers' End, two cottages sharing a court and well.
pub fn weavers() -> Result<Fixture, Failure> {
    read(include_str!("towns/weavers.json"))
}

/// The bands of wealth whose names are accepted in the tileset of a reference town.
pub fn wealth_bands(ruleset: &str) -> Result<Vec<String>, Failure> {
    #[derive(Deserialize)]
    struct Band {
        id: String,
    }
    #[derive(Deserialize)]
    struct Society {
        wealth_bands: Vec<Band>,
    }
    let file = match ruleset {
        "high-medieval-france" => {
            include_str!("../../../rulesets/high-medieval-france/society.json")
        }
        "imperial-rome" => include_str!("../../../rulesets/imperial-rome/society.json"),
        _ => return Err(faulty(format!("Unknown ruleset {ruleset}"))),
    };
    let society: Society = read(file)?;
    Ok(society
        .wealth_bands
        .into_iter()
        .map(|band| band.id)
        .collect())
}
