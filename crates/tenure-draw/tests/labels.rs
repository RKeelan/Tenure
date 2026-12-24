//! The labels of the review sheet do not overlap, on the small towns in `cities` and on a generated
//! town of two thousand lots.

use std::collections::BTreeMap;
use std::path::PathBuf;

use tenure_core::document::ParsedDocument;
use tenure_core::layers::{LAYERS, Layers, PhysicalLayers};
use tenure_draw::{Scale, review_sheet};

/// The size of the labels' type at 1:1000, in decimetres on the ground.
const TYPE: f64 = 18.0;

fn city(name: &str) -> PhysicalLayers {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../cities/{name}"));
    let mut document = ParsedDocument::read_dir(&root, &LAYERS).unwrap();
    Layers::load(&mut document).unwrap().physical
}

/// A town of a hundred blocks, ten by ten, with streets 8 m wide between them. Each has two rows of
/// ten lots, 9 m wide and 30 m deep, with a house on each lot.
fn grid_town() -> PhysicalLayers {
    let rectangle = |x: i32, y: i32, width: i32, depth: i32| {
        let (right, top) = (x + width, y + depth);
        format!("[[{x},{y}],[{right},{y}],[{right},{top}],[{x},{top}]]")
    };
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut add = |layer: &str, id: &str, fields: &str| {
        let line = format!("{{\"id\":\"{id}\",\"status\":\"canon\",{fields}}}\n");
        let file = files.entry(format!("authored/{layer}.jsonl")).or_default();
        file.extend(line.into_bytes());
    };
    for block in 0..100 {
        let (x, y) = (block % 10 * 980, block / 10 * 680);
        let block = format!("block-{block:02}");
        let ring = rectangle(x, y, 900, 600);
        add("city-blocks", &block, &format!("\"ring\":{ring}"));
        for lot in 0..20 {
            let (x, back) = (x + lot % 10 * 90, lot / 10);
            let id = format!("{block}-{lot:02}");
            let ring = rectangle(x, y + back * 300, 90, 300);
            add(
                "parcels",
                &id,
                &format!("\"city_block\":\"{block}\",\"ring\":{ring}"),
            );
            // The houses are along the streets, not along the line between the rows.
            let footprint = rectangle(x, y + back * 480, 90, 120);
            add(
                "structures",
                &format!("{id}-building"),
                &format!(
                    "\"parcel\":\"{id}\",\"kind\":\"house\",\"height\":600,\
                     \"footprint\":{footprint}"
                ),
            );
        }
    }
    let mut document = ParsedDocument::from_files(files, &LAYERS).unwrap();
    Layers::load(&mut document).unwrap().physical
}

/// A label's text and the box that it covers: left, right, top and bottom, down the page.
struct Label<'a> {
    text: &'a str,
    sides: [f64; 4],
}

fn labels(svg: &str) -> Vec<Label<'_>> {
    let start = svg.find("<g id=\"labels\"").unwrap();
    let group = svg[start..].split("</g>").next().unwrap();
    let attribute = |line: &str, name: &str| -> f64 {
        let value = line.split(&format!(" {name}=\"")).nth(1).unwrap();
        value.split('"').next().unwrap().parse().unwrap()
    };
    group
        .lines()
        .filter(|line| line.starts_with("<text"))
        .map(|line| {
            let text = line.split(['<', '>']).nth(2).unwrap();
            let (x, y) = (attribute(line, "x"), attribute(line, "y"));
            let width = text.chars().map(|_| TYPE * 0.6).sum::<f64>();
            let left = if line.contains("text-anchor=\"start\"") {
                x
            } else {
                x - width / 2.0
            };
            // Three quarters of the type's height is above the baseline.
            let (top, bottom) = (y - TYPE * 0.75, y + TYPE * 0.25);
            Label {
                text,
                sides: [left, left + width, top, bottom],
            }
        })
        .collect()
}

/// The pairs of labels that overlap.
fn overlaps<'a>(labels: &[Label<'a>]) -> Vec<(&'a str, &'a str)> {
    let mut pairs = Vec::new();
    for (i, a) in labels.iter().enumerate() {
        let [left, right, top, bottom] = a.sides;
        for b in &labels[..i] {
            let [other_left, other_right, other_top, other_bottom] = b.sides;
            if left < other_right && other_left < right && top < other_bottom && other_top < bottom
            {
                pairs.push((b.text, a.text));
            }
        }
    }
    pairs
}

#[test]
fn no_labels_overlap_on_the_small_towns() {
    for name in ["high-medieval-france", "imperial-rome"] {
        let sheet = review_sheet::draw(&city(name), Scale::DEFAULT).unwrap();
        let labels = labels(&sheet.svg);
        assert!(labels.len() > 200, "{name}: {}", labels.len());
        let overlaps = overlaps(&labels);
        assert!(overlaps.is_empty(), "{name}: {overlaps:?}");
        assert!(!sheet.svg.contains("Overlapping labels"), "{name}");
    }
}

#[test]
fn no_labels_overlap_on_a_town_of_two_thousand_lots() {
    let layers = grid_town();
    let sheet = review_sheet::draw(&layers, Scale::DEFAULT).unwrap();
    let labels = labels(&sheet.svg);
    assert_eq!(labels.len(), 4100);
    let overlaps = overlaps(&labels);
    assert!(overlaps.is_empty(), "{overlaps:?}");
    assert_eq!(review_sheet::draw(&layers, Scale::DEFAULT).unwrap(), sheet);
}

#[test]
fn labels_with_no_room_are_all_written_and_the_footer_counts_them() {
    let sheet = review_sheet::draw(&grid_town(), Scale::new(5000).unwrap()).unwrap();
    assert_eq!(labels(&sheet.svg).len(), 4100);
    let count = sheet.svg.split("Overlapping labels: ").nth(1).unwrap();
    let count: usize = count.split('<').next().unwrap().parse().unwrap();
    assert!((1..4100).contains(&count), "{count}");
}
