//! The interface through which the web client's worker draws a town in WebAssembly.
//!
//! `new Drawing(package, town)` takes the texts of a prepared town's `package.json` and `city.json`,
//! and draws both levels of detail with [`tenure_town::drawing::draw_town`]. It throws an `Error` with
//! the failure's message. The rest are methods that hand over the results as strings and typed arrays:
//! each array is copied once, out of WebAssembly's memory, and frees its place there. A second call
//! gives an empty one. The numbers of [`Faces`] are in 32 bits, as the graphics card gets them, and
//! the others are in 64.
//!
//! The numbers of [`placements`](Drawing::placements), [`subjects`](Drawing::subjects) and
//! [`spans`](Faces::spans) are in rows. `client/src/wasm-town.ts` reads them, and has to be changed
//! with them.
//!
//! A panic ends the worker's call with a `RuntimeError`, after its message is written to the console.

use std::collections::BTreeMap;
use std::mem::take;

use serde_json::json;
use tenure_buildings::catalogue::{Attribute, read};
use tenure_buildings::drawing::Detail;
use tenure_buildings::failure::Failure;
use tenure_town::drawing::{Buffer, Placement, Selection, Span, draw_town};
use tenure_town::package::Package;
use tenure_town::town::Town;
use tenure_town::works::Subject;
use wasm_bindgen::prelude::wasm_bindgen;

/// The faces of a town in one surface. [`Buffer`] says what is in each list.
#[wasm_bindgen]
#[derive(Debug, Default)]
pub struct Faces {
    surface: String,
    position: Vec<f32>,
    normal: Vec<f32>,
    uv: Vec<f32>,
    colour: Vec<f32>,
    band: Vec<f32>,
    opening: Vec<f32>,
    lining: Vec<f32>,
    index: Vec<u32>,
    spans: Vec<u32>,
}

#[wasm_bindgen]
impl Faces {
    pub fn surface(&mut self) -> String {
        take(&mut self.surface)
    }

    pub fn position(&mut self) -> Vec<f32> {
        take(&mut self.position)
    }

    pub fn normal(&mut self) -> Vec<f32> {
        take(&mut self.normal)
    }

    pub fn uv(&mut self) -> Vec<f32> {
        take(&mut self.uv)
    }

    pub fn colour(&mut self) -> Vec<f32> {
        take(&mut self.colour)
    }

    pub fn band(&mut self) -> Vec<f32> {
        take(&mut self.band)
    }

    pub fn opening(&mut self) -> Vec<f32> {
        take(&mut self.opening)
    }

    pub fn lining(&mut self) -> Vec<f32> {
        take(&mut self.lining)
    }

    pub fn index(&mut self) -> Vec<u32> {
        take(&mut self.index)
    }

    /// Rows of 4: the start and the end in the index, the place of the subject, and the level of
    /// detail, which is 0 for near and 1 for middle
    pub fn spans(&mut self) -> Vec<u32> {
        take(&mut self.spans)
    }
}

/// Rounds to 32 bits as a `Float32Array` does.
fn narrow<const N: usize>(rows: &[[f64; N]]) -> Vec<f32> {
    rows.as_flattened().iter().map(|&n| n as f32).collect()
}

impl From<Buffer<'_>> for Faces {
    fn from(buffer: Buffer) -> Self {
        let row = |&Span {
                       start,
                       end,
                       selection: Selection { subject, detail },
                   }| [start as u32, end as u32, subject as u32, level(detail)];
        Self {
            surface: buffer.surface.to_owned(),
            position: narrow(&buffer.position),
            normal: narrow(&buffer.normal),
            uv: narrow(&buffer.uv),
            colour: narrow(&buffer.colour),
            band: narrow(&buffer.band),
            opening: narrow(&buffer.opening),
            lining: narrow(&buffer.lining),
            index: buffer.index,
            spans: buffer.spans.iter().flat_map(row).collect(),
        }
    }
}

fn level(detail: Detail) -> u32 {
    match detail {
        Detail::Near => 0,
        Detail::Middle => 1,
    }
}

/// A town, drawn at both levels of detail
#[wasm_bindgen]
#[derive(Debug, Default)]
pub struct Drawing {
    faces: Vec<Faces>,
    meshes: String,
    placements: Vec<f64>,
    failures: Vec<String>,
    subjects: Vec<f64>,
    markets: Vec<String>,
}

impl Drawing {
    /// Draws a town from the texts of its files.
    pub fn draw(package: &str, town: &str) -> Result<Self, Failure> {
        let package: Package = read(package)?;
        let town: Town = read(town)?;
        let drawn = draw_town(&package, &town, None)?;
        let mut meshes = Places::default();
        let mut placements = Vec::with_capacity(drawn.placements.len() * PLACEMENT);
        for placement in &drawn.placements {
            let mesh = meshes.place(mesh(placement));
            placements.extend(placement_row(placement, mesh));
        }
        let mut markets = Places::default();
        let mut subjects = Vec::with_capacity(drawn.subjects.len() * SUBJECT);
        for subject in &drawn.subjects {
            let market = subject.market.map(|market| markets.place(market.into()));
            subjects.extend(subject_row(subject, market));
        }
        Ok(Self {
            meshes: format!("[{}]", meshes.items.join(",")),
            placements,
            failures: drawn.failures.iter().map(|&id| id.to_owned()).collect(),
            subjects,
            markets: markets.items,
            faces: drawn.buffers.into_iter().map(Faces::from).collect(),
        })
    }
}

#[wasm_bindgen]
impl Drawing {
    #[wasm_bindgen(constructor)]
    pub fn new(package: &str, town: &str) -> Result<Self, wasm_bindgen::JsError> {
        Self::draw(package, town)
            .map_err(|failure| wasm_bindgen::JsError::new(&failure.to_string()))
    }

    /// In the order in which their surfaces are first used
    pub fn faces(&mut self) -> Vec<Faces> {
        take(&mut self.faces)
    }

    /// The meshes to place, as the text of a JSON array. A mesh is here once for each set of surfaces
    /// that it is drawn in.
    pub fn meshes(&mut self) -> String {
        take(&mut self.meshes)
    }

    /// Rows of 20: the position, axis and scale (8), the place of the mesh in
    /// [`meshes`](Self::meshes), the place of the subject, the level of detail, whether there is an
    /// opening, its width and height, whether there is a recess, its depth (2) and its lining (3).
    /// The level is 0 for near and 1 for middle, and the subject is -1 for a mesh that is always
    /// drawn.
    pub fn placements(&mut self) -> Vec<f64> {
        take(&mut self.placements)
    }

    /// The structures that couldn't be drawn as the town asks
    pub fn failures(&mut self) -> Vec<String> {
        take(&mut self.failures)
    }

    /// Rows of 8: the least and the greatest east, north and elevation, the height, and the place of
    /// the group in [`markets`](Self::markets), or -1
    pub fn subjects(&mut self) -> Vec<f64> {
        take(&mut self.subjects)
    }

    pub fn markets(&mut self) -> Vec<String> {
        take(&mut self.markets)
    }
}

const PLACEMENT: usize = 20;
const SUBJECT: usize = 8;

/// Texts without repeats, in the order in which they are first given
#[derive(Default)]
struct Places {
    items: Vec<String>,
    places: BTreeMap<String, usize>,
}

impl Places {
    fn place(&mut self, item: String) -> usize {
        if let Some(&place) = self.places.get(&item) {
            return place;
        }
        let place = self.items.len();
        self.items.push(item.clone());
        self.places.insert(item, place);
        place
    }
}

/// The mesh of a placement in JSON, as the client's `Mesh`
fn mesh(placement: &Placement) -> String {
    let attributes = placement
        .attributes
        .iter()
        .map(|attribute| match attribute {
            Attribute::SkyVis => "skyVis",
            Attribute::Band => "band",
            Attribute::Opening => "opening",
            Attribute::Lining => "lining",
        });
    let rest = json!({
        "path": placement.path,
        "triangles": placement.triangles,
        "colourScale": placement.colour_scale,
        "attributes": attributes.collect::<Vec<_>>(),
    })
    .to_string();
    // `json!` would put the bindings in the order of their names.
    let bindings = placement.bindings.iter();
    let bindings: Vec<_> = bindings
        .map(|(material, surface)| format!("{}:{}", json!(material), json!(surface)))
        .collect();
    let start = rest.trim_end_matches('}');
    let bindings = bindings.join(",");
    format!("{start},\"bindings\":{{{bindings}}}}}")
}

fn placement_row(placement: &Placement, mesh: usize) -> [f64; PLACEMENT] {
    let [x, y, z] = placement.pose.position;
    let [a, b] = placement.pose.axis;
    let [u, v, w] = placement.pose.scale;
    let [subject, detail] = placement.selection.map_or([-1.0, 0.0], |chosen| {
        [chosen.subject as f64, f64::from(level(chosen.detail))]
    });
    let opens = f64::from(u8::from(placement.opening.is_some()));
    let [width, height] = placement.opening.unwrap_or_default();
    let recessed = f64::from(u8::from(placement.recess.is_some()));
    let (depth, lining) = placement
        .recess
        .map_or_else(Default::default, |recess| (recess.depth, recess.lining));
    let ([across, up], [red, green, blue]) = (depth, lining);
    [
        x,
        y,
        z,
        a,
        b,
        u,
        v,
        w,
        mesh as f64,
        subject,
        detail,
        opens,
        width,
        height,
        recessed,
        across,
        up,
        red,
        green,
        blue,
    ]
}

fn subject_row(subject: &Subject, market: Option<usize>) -> [f64; SUBJECT] {
    let ([a, b, c], [d, e, f]) = (subject.min, subject.max);
    let market = market.map_or(-1.0, |place| place as f64);
    [a, b, c, d, e, f, subject.height, market]
}

#[cfg(target_arch = "wasm32")]
mod console {
    use wasm_bindgen::prelude::wasm_bindgen;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = console)]
        fn error(message: &str);
    }

    /// Runs when the module is loaded. Without it, a panic says only "unreachable".
    #[wasm_bindgen(start)]
    fn report_panics() {
        std::panic::set_hook(Box::new(|panic| error(&panic.to_string())));
    }
}

#[cfg(test)]
mod tests {
    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test as test;

    use super::*;

    fn files(kind: &str) -> [String; 2] {
        let mesh = |path| {
            json!({
                "path": path, "triangles": 4, "bindings": { "10": "oak", "2": "wool" },
                "colourScale": 1.5, "attributes": ["skyVis"],
            })
        };
        let package = json!({
            "id": "village",
            "buildings": {},
            "parts": { "stall": {
                "size": [2, 2, 2], "stretch": [], "clearance": [[-1, 0, -1], [1, 2, 1]],
                "near": mesh("near.glb"), "middle": mesh("middle.glb"),
            } },
            "materials": { "roof": {}, "wall": {}, "surfaces": { "water": {} } },
            "fallback": { "roof": "tile", "wall": "stone", "ground": "stone" },
            "limits": { "near": 1, "middle": 1, "materials": 1 },
            "works": { "stall": { "draw": { "operation": "place", "part": "stall" } } },
            "landmarks": {},
        });
        let stall = |x: f64, market: Option<&str>| {
            json!({
                "id": "stall", "kind": kind, "position": [x, 0, 0], "axis": [1, 0],
                "market": market,
            })
        };
        let town = json!({
            "city": "hamlet", "ruleset": "village", "sites": [], "reservations": [],
            "works": [
                { "id": "pond", "kind": "water", "ring": [[0, 0], [2, 0], [0, 2]], "height": -1 },
                stall(5.0, None), stall(9.0, Some("fair")),
            ],
        });
        [package.to_string(), town.to_string()]
    }

    #[test]
    fn a_drawing_is_handed_over_once() {
        let [package, town] = files("stall");
        let mut drawing = Drawing::draw(&package, &town).unwrap();
        let mut faces = drawing.faces();
        assert!(drawing.faces().is_empty());
        let water = &mut faces[0];
        assert_eq!(
            (water.surface(), water.index()),
            ("water".into(), vec![0, 1, 2])
        );
        assert_eq!((water.position().len(), water.position().len()), (9, 0));
        // Two meshes, each in two places
        let mesh = |path| {
            format!(
                "{{\"attributes\":[\"skyVis\"],\"colourScale\":1.5,\"path\":\"{path}\",\"triangles\":4,\
                 \"bindings\":{{\"2\":\"wool\",\"10\":\"oak\"}}}}"
            )
        };
        assert_eq!(
            drawing.meshes(),
            format!("[{},{}]", mesh("middle.glb"), mesh("near.glb"))
        );
        let placements = drawing.placements();
        let rows: Vec<_> = placements
            .chunks(PLACEMENT)
            .map(|row| &row[8..11])
            .collect();
        assert_eq!(
            rows,
            [
                [0.0, 0.0, 1.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 1.0],
                [1.0, 1.0, 0.0]
            ]
        );
        let subjects = drawing.subjects();
        let rows: Vec<_> = subjects.chunks(SUBJECT).collect();
        assert_eq!(rows[0], [4.0, -1.0, 0.0, 6.0, 1.0, 2.0, 2.0, -1.0]);
        assert_eq!(rows[1], [8.0, -1.0, 0.0, 10.0, 1.0, 2.0, 2.0, 0.0]);
        assert_eq!(drawing.markets(), ["fair"]);
        assert!(drawing.placements().is_empty() && drawing.subjects().is_empty());
    }

    #[test]
    fn a_town_that_cannot_be_drawn_says_why() {
        let [package, town] = files("booth");
        let failure = Drawing::draw(&package, &town).unwrap_err();
        assert_eq!(failure.to_string(), "Missing work booth");
        assert!(Drawing::draw(&package, "{").is_err());
    }
}
