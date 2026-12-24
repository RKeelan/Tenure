//! Draws the flat maps of a city as SVG: the labelled true-scale review sheet, for checking a
//! city document by eye, and the reader-facing map. `docs/specs/draw.md` specifies both.
//!
//! Both are drawn from the physical layers at a stated scale on a page sized to fit, and the same
//! layers at the same scale always give the same bytes.

mod geometry;
mod labels;
pub mod map;
mod page;
pub mod review_sheet;
mod scene;
mod style;
mod svg;

pub use page::{MAX_PAGE_MM, Page, PageTooLarge, Scale};
pub use svg::escape;

use crate::page::{metres_label, scale_bar_divisions};
use crate::svg::{Mm, Svg};

/// A drawn sheet: the SVG document and the page it is drawn on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// The SVG document, as UTF-8 text.
    pub svg: String,
    /// The page.
    pub page: Page,
}

/// The width of the thin lines of the footer, in hundredths of a millimetre on paper.
const FOOTER_LINE: i64 = 15;

/// Starts a sheet's document, with the page's background.
fn start(title: &str, page: &Page, background: &str) -> Svg {
    let (width, height) = page.size();
    let mut svg = Svg::new(
        title,
        page.width_mm,
        page.height_mm,
        page.top_left(),
        width,
        height,
    );
    svg.rect(
        page.top_left(),
        width,
        height,
        &format!("fill=\"{background}\""),
    );
    svg
}

/// Draws the line around the map.
fn neat_line(svg: &mut Svg, page: &Page) {
    let (width, height) = page.map_size();
    let stroke = page.scale.paper(25);
    svg.rect(
        page.map_top_left,
        width,
        height,
        &format!("fill=\"none\" stroke=\"#000000\" stroke-width=\"{stroke}\""),
    );
}

/// Draws the scale bar, the scale and the north arrow in the footer, inside an open group.
fn footer(svg: &mut Svg, page: &Page) {
    let scale = page.scale;
    let paper = |hundredths| scale.paper(hundredths);
    let metres = scale.scale_bar_metres();
    let divisions = scale_bar_divisions(metres);
    let part = Mm(i64::try_from(metres * 1000 / divisions).expect("a scale bar fits in an i64"));

    svg.open(
        "scale-bar",
        &format!(
            "stroke=\"#000000\" stroke-width=\"{}\" font-family=\"sans-serif\" font-size=\"{}\" \
             text-anchor=\"middle\"",
            paper(FOOTER_LINE),
            paper(250)
        ),
    );
    let start = page.footer(0, 900);
    for i in 0..divisions {
        let fill = if i % 2 == 0 { "#000000" } else { "#ffffff" };
        let i = i64::try_from(i).expect("a scale bar has five parts at most");
        svg.rect(
            start.offset(i * part.0, 0),
            part,
            paper(150),
            &format!("fill=\"{fill}\""),
        );
    }
    let end = i64::try_from(metres * 1000).expect("a scale bar fits in an i64");
    svg.text(page.footer(0, 750), "0", "stroke=\"none\"");
    svg.text(
        page.footer(0, 750).offset(end, 0),
        &metres_label(metres),
        "stroke=\"none\"",
    );
    svg.text(
        page.footer(0, 1700),
        &format!("Scale 1:{}", scale.denominator()),
        &format!(
            "stroke=\"none\" text-anchor=\"start\" font-size=\"{}\"",
            paper(300)
        ),
    );
    svg.close();

    // The north arrow, 10 mm in from the right of the map: a triangle pointing up the page with
    // an N above it.
    let right = i64::from(page.map_width_mm) * 100 - 1000;
    svg.open("north-arrow", "fill=\"#000000\"");
    svg.polygon(
        &[
            page.footer(right, 800),
            page.footer(right + 250, 1900),
            page.footer(right, 1600),
            page.footer(right - 250, 1900),
        ],
        "",
    );
    svg.text(
        page.footer(right, 650),
        "N",
        &format!(
            "font-family=\"sans-serif\" font-size=\"{}\" text-anchor=\"middle\"",
            paper(300)
        ),
    );
    svg.close();
}
