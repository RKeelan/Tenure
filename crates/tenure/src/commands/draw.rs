//! `tenure draw`: draws the labelled true-scale review sheet or the reader-facing map of a city
//! as SVG, from a city directory without the server or the simulation.

use std::path::PathBuf;

use serde_json::json;
use tenure_draw::{Scale, map, review_sheet};

use crate::city;
use crate::error::{Error, ErrorKind};
use crate::output::Output;

/// What to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Sheet {
    /// The true-scale review sheet, with every feature labelled by its identifier.
    ReviewSheet,
    /// The map for readers.
    Map,
}

impl Sheet {
    fn name(self) -> &'static str {
        match self {
            Self::ReviewSheet => "review-sheet",
            Self::Map => "map",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::ReviewSheet => "review sheet",
            Self::Map => "map",
        }
    }
}

#[derive(clap::Args)]
pub struct Args {
    /// What to draw.
    #[arg(value_enum)]
    sheet: Sheet,

    /// The city directory.
    city: PathBuf,

    /// The SVG file to write.
    #[arg(long, short)]
    output: PathBuf,

    /// The denominator N of the scale 1:N.
    #[arg(
        long,
        default_value_t = Scale::DEFAULT.denominator(),
        value_parser = clap::value_parser!(u32)
            .range(i64::from(Scale::MIN_DENOMINATOR)..=i64::from(Scale::MAX_DENOMINATOR))
    )]
    scale: u32,
}

pub fn run(args: &Args) -> Result<Output, Error> {
    let scale = Scale::new(args.scale).expect("clap checks the range of the scale");
    let layers = city::load(&args.city)?;
    let sheet = match args.sheet {
        Sheet::ReviewSheet => review_sheet::draw(&layers, scale),
        Sheet::Map => map::draw(&layers, scale),
    }
    .map_err(|e| Error::new(ErrorKind::PageTooLarge, e.to_string()))?;
    std::fs::write(&args.output, &sheet.svg).map_err(|e| {
        Error::new(
            ErrorKind::Write,
            format!("{}: cannot write: {e}", args.output.display()),
        )
    })?;

    let page = sheet.page;
    let json = json!({
        "sheet": args.sheet.name(),
        "output": args.output.display().to_string(),
        "scale": scale.denominator(),
        "page": { "width_mm": page.width_mm, "height_mm": page.height_mm },
        "bytes": sheet.svg.len(),
    });
    let text = format!(
        "Wrote the {} at 1:{} on a page {} mm by {} mm to {}",
        args.sheet.description(),
        scale.denominator(),
        page.width_mm,
        page.height_mm,
        args.output.display()
    );
    Ok(Output::new(json, text))
}
