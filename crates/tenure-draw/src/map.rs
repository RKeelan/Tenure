//! The reader-facing map of a city, drawn for people reading about the setting rather than for
//! checking the document.

use tenure_core::layers::PhysicalLayers;

use crate::page::{Page, PageTooLarge, Scale};
use crate::scene::{Scene, Shape};
use crate::style;
use crate::svg::Mm;
use crate::{Sheet, footer, neat_line, start};

/// The colour of the ground.
const GROUND: &str = "#f3ead7";

/// Draws the reader-facing map of a city's physical layers at `scale`.
///
/// # Errors
///
/// [`PageTooLarge`] if the page would be larger than a kilometre on a side.
pub fn draw(layers: &PhysicalLayers, scale: Scale) -> Result<Sheet, PageTooLarge> {
    let scene = Scene::of(layers);
    let page = Page::fit(scene.bounds(), scale)?;
    let paper = |hundredths| scale.paper(hundredths);
    let mut svg = start(&format!("Map, 1:{}", scale.denominator()), &page, GROUND);

    svg.open("terraces", "fill=\"#e6d8b8\"");
    for terrace in &scene.terraces {
        svg.polygon(&terrace.data.1, "");
    }
    svg.close();

    svg.open(
        "water",
        &format!("stroke-linejoin=\"round\" stroke-width=\"{}\"", paper(15)),
    );
    for water in &scene.water {
        let colour = style::water(&water.data.kind);
        match &water.data.shape {
            Shape::Area(ring) => svg.polygon(
                ring,
                &format!("fill=\"{colour}\" stroke=\"{}\"", style::WATER_EDGE),
            ),
            Shape::Line(line, width) => svg.polyline(
                line,
                &format!("fill=\"none\" stroke=\"{colour}\" stroke-width=\"{width}\""),
            ),
            Shape::Point(_) => {}
        }
    }
    svg.close();

    svg.open("city-blocks", "fill=\"#e9dcc0\"");
    for block in &scene.city_blocks {
        svg.polygon(&block.data, "");
    }
    svg.close();

    svg.open(
        "parcels",
        &format!(
            "fill=\"none\" stroke=\"#c9b48e\" stroke-width=\"{}\"",
            paper(10)
        ),
    );
    for parcel in &scene.parcels {
        svg.polygon(&parcel.data.ring, "");
    }
    svg.close();

    let casing = paper(25);
    svg.open(
        "street-casings",
        &format!(
            "fill=\"none\" stroke=\"{}\" stroke-linejoin=\"round\" stroke-linecap=\"round\"",
            style::STREET_CASING
        ),
    );
    for street in &scene.streets {
        let width = Mm(street.data.width.0 + 2 * casing.0);
        svg.polyline(&street.data.line, &format!("stroke-width=\"{width}\""));
    }
    svg.close();
    svg.open(
        "street-segments",
        "fill=\"none\" stroke-linejoin=\"round\" stroke-linecap=\"round\"",
    );
    for street in &scene.streets {
        let colour = style::street(&street.data.kind, street.data.rank.as_deref());
        svg.polyline(
            &street.data.line,
            &format!("stroke=\"{colour}\" stroke-width=\"{}\"", street.data.width),
        );
    }
    svg.close();

    svg.open(
        "structures",
        &format!("stroke=\"#5a4a3a\" stroke-width=\"{}\"", paper(10)),
    );
    for structure in &scene.structures {
        let fill = style::structure(&structure.data.kind);
        svg.polygon(&structure.data.footprint, &format!("fill=\"{fill}\""));
    }
    svg.close();

    // Lines first, then areas, then points, as on the review sheet.
    let mut fortifications: Vec<_> = scene.fortifications.iter().collect();
    fortifications.sort_by_key(|item| match item.data.shape {
        Shape::Line(..) => 0,
        Shape::Area(_) => 1,
        Shape::Point(_) => 2,
    });
    svg.open("fortifications", "stroke-linejoin=\"round\"");
    for fortification in fortifications {
        let colour = style::fortification(&fortification.data.kind);
        match &fortification.data.shape {
            Shape::Area(ring) => svg.polygon(ring, &format!("fill=\"{colour}\"")),
            Shape::Line(line, width) => svg.polyline(
                line,
                &format!("fill=\"none\" stroke=\"{colour}\" stroke-width=\"{width}\""),
            ),
            Shape::Point(at) => svg.circle(*at, paper(100), &format!("fill=\"{colour}\"")),
        }
    }
    svg.close();

    svg.open("water-points", "");
    for water in &scene.water {
        if let Shape::Point(at) = water.data.shape {
            let colour = style::water(&water.data.kind);
            svg.circle(at, paper(50), &format!("fill=\"{colour}\""));
        }
    }
    svg.close();

    neat_line(&mut svg, &page);
    footer(&mut svg, &page);
    Ok(Sheet {
        svg: svg.finish(),
        page,
    })
}
