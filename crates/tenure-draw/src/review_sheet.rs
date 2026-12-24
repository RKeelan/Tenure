//! The labelled review sheet: a true-scale drawing of the place with every feature labelled by its
//! identifier, for checking a city document by eye.

use tenure_core::document::{Id, Status};
use tenure_core::layers::PhysicalLayers;

use crate::geometry::{box_centre, length, point_along};
use crate::labels::{Anchor, DOT, HALO, Placer, TYPE};
use crate::page::{Page, PageTooLarge, Scale};
use crate::scene::{Item, Kinded, Scene, Shape};
use crate::style;
use crate::svg::{Mm, P, Svg};
use crate::{Sheet, footer, neat_line, start};

struct Label {
    id: String,
    status: Status,
    anchor: Anchor,
}

/// Draws the review sheet of a city's physical layers at `scale`.
///
/// # Errors
///
/// [`PageTooLarge`] if the page would be larger than a kilometre on a side.
pub fn draw(layers: &PhysicalLayers, scale: Scale) -> Result<Sheet, PageTooLarge> {
    let scene = Scene::of(layers);
    let page = Page::fit(scene.bounds(), scale)?;
    let mut sheet = Draw {
        svg: start(
            &format!("Review sheet, 1:{}", scale.denominator()),
            &page,
            "#ffffff",
        ),
        page,
        labels: Vec::new(),
    };
    sheet.features(&scene);
    let overlapping = sheet.labels();
    let Draw { mut svg, page, .. } = sheet;
    neat_line(&mut svg, &page);
    footer(&mut svg, &page);
    key(&mut svg, &page);
    if overlapping > 0 {
        svg.text(
            page.footer(0, 2200),
            &format!("Overlapping labels: {overlapping}"),
            &format!(
                "font-family=\"sans-serif\" font-size=\"{}\"",
                scale.paper(250)
            ),
        );
    }
    Ok(Sheet {
        svg: svg.finish(),
        page,
    })
}

struct Draw {
    svg: Svg,
    page: Page,
    labels: Vec<Label>,
}

/// A height in centimetres, written in metres.
fn metres(cm: i32) -> String {
    format!("{} m", Mm(i64::from(cm)))
}

impl Draw {
    fn paper(&self, hundredths: i64) -> Mm {
        self.page.scale.paper(hundredths)
    }

    /// The `stroke-dasharray` attribute of an outline of a feature of `status`, with a leading
    /// space, or nothing for a solid line.
    fn dashes(&self, status: Status) -> String {
        style::status_dashes(status).map_or_else(String::new, |[on, off]| {
            format!(
                " stroke-dasharray=\"{} {}\"",
                self.paper(on),
                self.paper(off)
            )
        })
    }

    fn label(&mut self, id: &Id, status: Status, anchor: Anchor) {
        self.label_text(id.as_str().to_owned(), status, anchor);
    }

    fn label_text(&mut self, id: String, status: Status, anchor: Anchor) {
        self.labels.push(Label { id, status, anchor });
    }

    fn line_label(&mut self, id: &Id, status: Status, line: &[P]) {
        if let Some(at) = point_along(line, length(line) / 2.0, 0.0) {
            self.label(id, status, Anchor::Centre(at));
        }
    }

    fn area_label(&mut self, id: &Id, status: Status, ring: &[P]) {
        if let Some(at) = box_centre(ring) {
            self.label(id, status, Anchor::Centre(at));
        }
    }

    /// Draws a group of areas, each outlined by its status.
    fn areas<'a>(
        &mut self,
        group: &str,
        attrs: &str,
        items: impl Iterator<Item = (Status, &'a [P])>,
    ) {
        self.svg.open(group, attrs);
        for (status, ring) in items {
            let dashes = self.dashes(status);
            self.svg.polygon(ring, dashes.trim_start());
        }
        self.svg.close();
    }

    /// Draws water or fortifications: areas filled and outlined, lines at their widths and
    /// points as discs above them, each in the colour `colour` gives its kind. Points are drawn only if
    /// `points` is set; those of water are left for [`Draw::water_points`].
    fn kinded(
        &mut self,
        group: &str,
        items: &[Item<Kinded>],
        colour: fn(&str) -> &'static str,
        edge: &str,
        points: bool,
    ) {
        let thin = self.paper(15);
        let radius = self.paper(100);
        self.svg.open(group, "");
        // Lines first, then areas, then points, so that a tower shows over the wall it stands on
        // and a gate over the wall it stands in.
        let mut items: Vec<_> = items.iter().collect();
        items.sort_by_key(|item| match item.data.shape {
            Shape::Line(..) => 0,
            Shape::Area(_) => 1,
            Shape::Point(_) => 2,
        });
        for item in items {
            let colour = colour(&item.data.kind);
            match &item.data.shape {
                Shape::Area(ring) => {
                    let dashes = self.dashes(item.status);
                    self.svg.polygon(
                        ring,
                        &format!(
                            "fill=\"{colour}\" stroke=\"{edge}\" stroke-width=\"{thin}\"{dashes}"
                        ),
                    );
                    self.area_label(&item.id, item.status, ring);
                }
                Shape::Line(line, width) => {
                    self.svg.polyline(
                        line,
                        &format!(
                            "fill=\"none\" stroke=\"{colour}\" stroke-width=\"{width}\" \
                             stroke-linejoin=\"round\""
                        ),
                    );
                    self.line_label(&item.id, item.status, line);
                }
                Shape::Point(at) if points => {
                    self.svg.circle(
                        *at,
                        radius,
                        &format!("fill=\"{colour}\" stroke=\"{edge}\" stroke-width=\"{thin}\""),
                    );
                    self.label(&item.id, item.status, Anchor::Below(*at, radius));
                }
                Shape::Point(_) => {}
            }
        }
        self.svg.close();
    }

    fn features(&mut self, scene: &Scene) {
        let thin = self.paper(15);

        let attrs = format!(
            "fill=\"none\" stroke=\"#7b3fa0\" stroke-width=\"{}\"",
            self.paper(50)
        );
        self.areas(
            "districts",
            &attrs,
            scene
                .districts
                .iter()
                .map(|d| (d.status, d.data.as_slice())),
        );
        for district in &scene.districts {
            let anchor = Anchor::Corner(district.data.clone());
            self.label(&district.id, district.status, anchor);
        }

        let attrs = format!(
            "fill=\"#a0704a\" fill-opacity=\"0.1\" stroke=\"#a0704a\" stroke-width=\"{}\"",
            self.paper(20)
        );
        self.areas(
            "terraces",
            &attrs,
            scene
                .terraces
                .iter()
                .map(|t| (t.status, t.data.1.as_slice())),
        );
        for terrace in &scene.terraces {
            if let Some(at) = box_centre(&terrace.data.1) {
                let text = format!("{} {}", terrace.id, metres(terrace.data.0));
                self.label_text(text, terrace.status, Anchor::Centre(at));
            }
        }

        let attrs = format!(
            "fill=\"none\" stroke=\"#a0704a\" stroke-width=\"{}\"",
            self.paper(25)
        );
        self.svg.open("breaklines", &attrs);
        for breakline in &scene.breaklines {
            self.svg.polyline(&breakline.data, "");
            self.line_label(&breakline.id, breakline.status, &breakline.data);
        }
        self.svg.close();

        self.kinded(
            "water",
            &scene.water,
            style::water,
            style::WATER_EDGE,
            false,
        );

        let attrs = format!(
            "fill=\"#f2ece0\" stroke=\"#6e6250\" stroke-width=\"{}\"",
            self.paper(30)
        );
        self.areas(
            "city-blocks",
            &attrs,
            scene
                .city_blocks
                .iter()
                .map(|b| (b.status, b.data.as_slice())),
        );
        for block in &scene.city_blocks {
            self.label(&block.id, block.status, Anchor::Corner(block.data.clone()));
        }

        let attrs = format!("fill=\"#faf6ee\" stroke=\"#9b8e78\" stroke-width=\"{thin}\"");
        self.areas(
            "parcels",
            &attrs,
            scene
                .parcels
                .iter()
                .map(|p| (p.status, p.data.ring.as_slice())),
        );
        for parcel in &scene.parcels {
            // A parcel's label sits a line above its centre, so that it clears the label of a
            // structure on it.
            if let Some(at) = box_centre(&parcel.data.ring) {
                self.label(&parcel.id, parcel.status, Anchor::LineAbove(at));
            }
        }

        self.streets(scene);

        let attrs = format!(
            "fill=\"none\" stroke=\"#2e8b57\" stroke-width=\"{}\"",
            self.paper(40)
        );
        self.svg.open("frontages", &attrs);
        for parcel in &scene.parcels {
            for piece in &parcel.data.frontage {
                self.svg.polyline(piece, "");
            }
        }
        self.svg.close();

        self.svg.open(
            "structures",
            &format!("stroke=\"#3d3226\" stroke-width=\"{}\"", self.paper(20)),
        );
        for structure in &scene.structures {
            let dashes = self.dashes(structure.status);
            let fill = structure.data.colour();
            self.svg.polygon(
                &structure.data.footprint,
                &format!("fill=\"{fill}\"{dashes}"),
            );
            self.area_label(&structure.id, structure.status, &structure.data.footprint);
        }
        self.svg.close();

        let radius = self.paper(40);
        self.svg.open("entrances", "fill=\"#2e8b57\"");
        for structure in &scene.structures {
            for &entrance in &structure.data.entrances {
                self.svg.circle(entrance, radius, "");
            }
        }
        self.svg.close();

        self.kinded(
            "fortifications",
            &scene.fortifications,
            style::fortification,
            "#000000",
            true,
        );
        self.water_points(scene);

        let radius = self.paper(40);
        self.svg.open("spot-heights", "fill=\"#a0704a\"");
        for spot in &scene.spot_heights {
            self.svg.circle(spot.data.1, radius, "");
            let text = format!("{} {}", spot.id, metres(spot.data.0));
            self.label_text(text, spot.status, Anchor::Above(spot.data.1, radius));
        }
        self.svg.close();
    }

    /// Draws the street segments, each at its width with a casing, and the street nodes.
    fn streets(&mut self, scene: &Scene) {
        let casing = self.paper(30);
        self.svg.open(
            "street-casings",
            &format!(
                "fill=\"none\" stroke=\"{}\" stroke-linejoin=\"round\" \
                 stroke-linecap=\"round\"",
                style::STREET_CASING
            ),
        );
        for street in &scene.streets {
            let width = Mm(street.data.width.0 + 2 * casing.0);
            self.svg
                .polyline(&street.data.line, &format!("stroke-width=\"{width}\""));
        }
        self.svg.close();
        self.svg.open(
            "street-segments",
            "fill=\"none\" stroke-linejoin=\"round\" stroke-linecap=\"round\"",
        );
        for street in &scene.streets {
            let colour = style::street(&street.data.kind, street.data.rank.as_deref());
            self.svg.polyline(
                &street.data.line,
                &format!("stroke=\"{colour}\" stroke-width=\"{}\"", street.data.width),
            );
            self.line_label(&street.id, street.status, &street.data.line);
        }
        self.svg.close();

        let radius = self.paper(35);
        self.svg.open("street-nodes", "fill=\"#444444\"");
        for node in &scene.street_nodes {
            self.svg.circle(node.data, radius, "");
            self.label(&node.id, node.status, Anchor::Above(node.data, radius));
        }
        self.svg.close();
    }

    /// Draws the points of water, such as wells, above the cadastre and the structures.
    fn water_points(&mut self, scene: &Scene) {
        let thin = self.paper(15);
        let radius = self.paper(60);
        self.svg.open(
            "water-points",
            &format!("stroke=\"{}\" stroke-width=\"{thin}\"", style::WATER_EDGE),
        );
        for item in &scene.water {
            if let Shape::Point(at) = item.data.shape {
                let fill = style::water(&item.data.kind);
                self.svg.circle(at, radius, &format!("fill=\"{fill}\""));
                self.label(&item.id, item.status, Anchor::Above(at, radius));
            }
        }
        self.svg.close();
    }

    /// Writes every label above everything else, in the order the features were drawn, over the lines
    /// from the labels that were moved and beneath the dots at their ends. Gives the number that overlap others.
    fn labels(&mut self) -> usize {
        let mut placer = Placer::new(self.page);
        let labels = std::mem::take(&mut self.labels);
        let texts: Vec<_> = labels.iter().map(|l| (l.id.as_str(), &l.anchor)).collect();
        let placed = placer.place(&texts);

        let attrs = format!("stroke-width=\"{}\"", self.paper(10));
        self.svg.open("label-lines", &attrs);
        for (placed, label) in placed.iter().zip(&labels) {
            if let Some(line) = &placed.line {
                let stroke = style::status_colour(label.status);
                self.svg.polyline(line, &format!("stroke=\"{stroke}\""));
            }
        }
        self.svg.close();

        self.svg.open(
            "labels",
            &format!(
                "font-family=\"sans-serif\" font-size=\"{}\" text-anchor=\"middle\" \
                 stroke=\"#ffffff\" stroke-width=\"{}\" stroke-linejoin=\"round\" \
                 paint-order=\"stroke\"",
                self.paper(TYPE),
                self.paper(HALO)
            ),
        );
        for (placed, label) in placed.iter().zip(&labels) {
            let fill = style::status_colour(label.status);
            let anchor = if placed.starts {
                " text-anchor=\"start\""
            } else {
                ""
            };
            self.svg
                .text(placed.at, &label.id, &format!("fill=\"{fill}\"{anchor}"));
        }
        self.svg.close();

        // Above the labels, so that one that has to cover the end of a line still shows it.
        let radius = self.paper(DOT);
        self.svg.open("label-dots", "");
        for (placed, label) in placed.iter().zip(&labels) {
            if let Some([end, _]) = placed.line {
                let fill = style::status_colour(label.status);
                self.svg.circle(end, radius, &format!("fill=\"{fill}\""));
            }
        }
        self.svg.close();
        placer.overlapping
    }
}

/// Draws the key to the statuses in the footer, 70 mm from the left of the map.
fn key(svg: &mut Svg, page: &Page) {
    let paper = |hundredths| page.scale.paper(hundredths);
    svg.open(
        "key",
        &format!("font-family=\"sans-serif\" font-size=\"{}\"", paper(250)),
    );
    for (row, status) in [Status::Canon, Status::Placeholder, Status::Generated]
        .into_iter()
        .enumerate()
    {
        let down = 300 + 600 * i64::try_from(row).expect("there are three statuses");
        let dashes = style::status_dashes(status).map_or_else(String::new, |[on, off]| {
            format!(" stroke-dasharray=\"{} {}\"", paper(on), paper(off))
        });
        svg.rect(
            page.footer(7000, down),
            paper(600),
            paper(300),
            &format!(
                "fill=\"#faf6ee\" stroke=\"#000000\" stroke-width=\"{}\"{dashes}",
                paper(20)
            ),
        );
        let name = match status {
            Status::Canon => "Canon",
            Status::Placeholder => "Placeholder",
            Status::Generated => "Generated",
        };
        svg.text(
            page.footer(7800, down + 280),
            name,
            &format!("fill=\"{}\"", style::status_colour(status)),
        );
    }
    svg.close();
}
