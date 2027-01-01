//! Prepare a reference town for the client, with the assets its tileset uses.

mod files;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde_json::json;
use tenure_buildings::building::{Form, generate_building};
use tenure_buildings::catalogue::Drawing;
use tenure_buildings::drawing::Detail;
use tenure_buildings::finishes::{check_bands, check_finishes, unknown_finishes};
use tenure_buildings::names::Names;
use tenure_prepare::{project::project, towns};
use tenure_town::package::Package;
use tenure_town::town::Town;
use tenure_town::works::locate_works;

use crate::error::{Error, ErrorKind};
use crate::output::Output;
use crate::tileset::{self, Tileset};

#[derive(Clone, Copy, clap::ValueEnum)]
enum Example {
    Weavers,
    Rome,
}

#[derive(clap::Args)]
pub struct Args {
    /// Directory containing tileset.json and the files it names.
    tileset: PathBuf,

    /// Prepare this example instead of the French market town.
    #[arg(value_enum)]
    example: Option<Example>,

    /// Directory for city.json, package.json and the assets.
    #[arg(short, long, default_value = "client/dist/town")]
    output: PathBuf,

    /// Directory containing basis_transcoder.js and basis_transcoder.wasm.
    #[arg(
        long,
        default_value = "client/node_modules/three/examples/jsm/libs/basis"
    )]
    basis: PathBuf,

    /// City directory for the Roman example.
    #[arg(long, default_value = "cities/imperial-rome")]
    rome: PathBuf,
}

fn invalid(error: impl ToString) -> Error {
    Error::new(ErrorKind::InvalidTileset, error.to_string())
}

pub fn run(args: &Args) -> Result<Output, Error> {
    let ruleset = match args.example {
        Some(Example::Rome) => "imperial-rome",
        _ => "high-medieval-france",
    };
    let tileset = tileset::read(&args.tileset, ruleset).map_err(invalid)?;
    let city =
        |e: tenure_buildings::failure::Failure| Error::new(ErrorKind::InvalidCity, e.to_string());
    let survey = match args.example {
        Some(Example::Rome) => towns::imperial_rome(&args.rome).map_err(city)?,
        Some(Example::Weavers) => towns::weavers().map_err(city)?,
        None => towns::french(&tileset.landmarks).map_err(invalid)?,
    };
    let (town, notices) = project(survey, Some(&tileset.package.catalogue.parts)).map_err(city)?;
    let warnings = notices
        .into_iter()
        .map(|n| format!("{}: {}", n.owner, n.message))
        .collect();
    prepare(args, &tileset, &town, warnings)
}

fn prepare(
    args: &Args,
    tileset: &Tileset,
    town: &Town,
    mut warnings: Vec<String>,
) -> Result<Output, Error> {
    let package = &tileset.package;
    let catalogue = &package.catalogue;
    let bands = towns::wealth_bands(&package.id)
        .map_err(|e| Error::new(ErrorKind::InvalidRuleset, e.to_string()))?;
    let bands: Vec<_> = bands.iter().map(String::as_str).collect();
    let mut faults = check_finishes(catalogue);
    faults.extend(check_bands(&catalogue.buildings, &bands));
    if !faults.is_empty() {
        return Err(invalid(faults.join("\n")));
    }
    for name in unknown_finishes(&catalogue.library, &town.finishes) {
        warnings.push(format!("Unknown finish \"{name}\" in the town's factors"));
    }

    let mut assets = BTreeSet::new();
    assets.extend(tileset.textures.iter().map(String::as_str));
    let mut reserved = BTreeSet::new();
    for detail in [Detail::Near, Detail::Middle] {
        let located = locate_works(package, town, detail).map_err(invalid)?;
        if !located.failures.is_empty() {
            return Err(invalid(format!(
                "Missing landmarks {}",
                located.failures.join(",")
            )));
        }
        reserved = located.reserved;
        assets.extend(located.placements.into_iter().map(|p| p.mesh.path.as_str()));
    }
    let kinds = check_buildings(package, town, &reserved, &mut warnings)?;
    for part in catalogue.parts.values() {
        for drawing in [&part.near, &part.middle] {
            if let Drawing::Mesh(mesh) = drawing {
                assets.insert(&mesh.path);
            }
        }
    }

    files::write(args, &assets, &tileset.data, town)?;
    let structures = town.sites.len() - reserved.len();
    let landmarks = town.reservations.len();
    let assets = assets.len();
    let json = json!({
        "output": args.output.display().to_string(),
        "ordinary_structures": structures, "building_types": kinds,
        "landmarks": landmarks, "assets": assets, "warnings": warnings
    });
    warnings.push(format!(
        "{structures} ordinary structures, {kinds} building types, {landmarks} landmarks, {assets} assets"
    ));
    Ok(Output::new(json, warnings.join("\n")))
}

/// Check every ordinary building at both levels of detail. A town can opt into drawing
/// certain kinds as plain blocks. Report their counts in the order they occur.
fn check_buildings(
    package: &Package,
    town: &Town,
    reserved: &BTreeSet<&str>,
    warnings: &mut Vec<String>,
) -> Result<usize, Error> {
    let mut rejected = Vec::new();
    let mut plain: Vec<(String, usize)> = Vec::new();
    let mut kinds = BTreeSet::new();
    for site in &town.sites {
        if reserved.contains(site.id.as_str()) {
            continue;
        }
        kinds.insert(&site.kind);
        let building =
            generate_building(&package.catalogue, site, &town.finishes).map_err(invalid)?;
        if let Form::Planned(planned) = &building.form {
            if planned.plan.court_door_omitted {
                warnings.push(format!(
                    "{}: No room for a door at the end of its path",
                    site.id
                ));
            }
            continue;
        }
        let mut seen = BTreeSet::new();
        let reasons: Vec<_> = building
            .diagnostics
            .iter()
            .map(|d| d.reason.as_str())
            .filter(|r| seen.insert(*r))
            .collect();
        let reasons = reasons.join(", ");
        if matches!(building.form, Form::Massing(_)) && town.plain.contains(&site.kind) {
            let key = format!("{}: {reasons}", site.kind);
            if let Some((_, count)) = plain.iter_mut().find(|(k, _)| *k == key) {
                *count += 1;
            } else {
                plain.push((key, 1));
            }
        } else if !rejected.iter().any(|(kind, _)| *kind == site.kind) {
            rejected.push((site.kind.clone(), format!("{} {reasons}", site.id)));
        }
    }
    for (key, count) in plain {
        let noun = if count == 1 { "block" } else { "blocks" };
        warnings.push(format!("{count} plain {noun} for {key}"));
    }
    if !rejected.is_empty() {
        let reasons = Names::new(rejected).map_err(invalid)?;
        let json = serde_json::to_string(&reasons).map_err(invalid)?;
        return Err(invalid(format!("Unplanned buildings: {json}")));
    }
    Ok(kinds.len())
}
