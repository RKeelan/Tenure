//! The town's two JSON files, meshes, images and texture decoder.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use tenure_town::town::Town;

use super::{Args, invalid};
use crate::error::{Error, ErrorKind};
use crate::tileset;

const BASIS: [&str; 2] = ["basis_transcoder.js", "basis_transcoder.wasm"];

fn asset(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(stem, extension)| {
        matches!(extension, "glb" | "ktx2")
            && !stem.is_empty()
            && stem
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    })
}

fn writing(path: &Path, error: io::Error) -> Error {
    Error::new(ErrorKind::Write, format!("{}: {error}", path.display()))
}

/// Finish reading all the inputs before replacing any files. Renaming files into the output
/// directory also avoids writing through links left there. Publish the town description last.
pub(super) fn write(
    args: &Args,
    assets: &BTreeSet<&str>,
    package: &str,
    town: &Town,
) -> Result<(), Error> {
    let mut sources = Vec::new();
    let mut spellings = BTreeSet::new();
    for &name in assets {
        if !asset(name) {
            return Err(invalid(format!("Unexpected file {name}")));
        }
        if !spellings.insert(name.to_ascii_lowercase()) {
            return Err(invalid(format!("Asset names differ only in case: {name}")));
        }
        sources.push((name, tileset::file(&args.tileset, name).map_err(invalid)?));
    }
    for name in BASIS {
        let path = args.basis.join(name);
        if !path.is_file() {
            return Err(Error::new(
                ErrorKind::InvalidArgument,
                format!("Missing {}", path.display()),
            ));
        }
        sources.push((name, path));
    }
    let city = serde_json::to_vec(town).map_err(invalid)?;
    let output = &args.output;
    fs::create_dir_all(output).map_err(|e| writing(output, e))?;
    let destination = output.canonicalize().map_err(|e| writing(output, e))?;
    for input in [&args.tileset, &args.basis] {
        if input.canonicalize().map_err(|e| writing(input, e))? == destination {
            return Err(Error::new(
                ErrorKind::InvalidArgument,
                "The output directory must differ from the tileset and Basis directories",
            ));
        }
    }

    let staging = output.join(format!(".prepare-{}", std::process::id()));
    fs::create_dir(&staging).map_err(|e| writing(&staging, e))?;
    let copy = || -> Result<(), Error> {
        for (name, path) in &sources {
            fs::copy(path, staging.join(name)).map_err(|e| writing(path, e))?;
        }
        fs::write(staging.join("package.json"), package).map_err(|e| writing(output, e))?;
        fs::write(staging.join("city.json"), city).map_err(|e| writing(output, e))?;
        for name in sources
            .iter()
            .map(|(name, _)| *name)
            .chain(["package.json", "city.json"])
        {
            let dest = output.join(name);
            fs::rename(staging.join(name), &dest).map_err(|e| writing(&dest, e))?;
        }
        Ok(())
    };
    let result = copy();
    let cleaned = fs::remove_dir_all(&staging).map_err(|e| writing(&staging, e));
    result.and(cleaned)
}
