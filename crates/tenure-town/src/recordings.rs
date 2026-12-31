//! Compares the crate with what the client's `drawTown` returns, as `client/src/record-town.ts`
//! records it. Every number has to be the same to the last bit, in 64 bits and in the 32 bits that
//! the client gives to the graphics card.
//!
//! Set `TENURE_TOWNS` to a folder to compare with the recordings there instead.

use std::collections::BTreeSet;
use std::sync::Arc;

use serde::Deserialize;
use serde_json::Value;
use tenure_buildings::catalogue::{Attribute, read};
use tenure_buildings::drawing::Detail;
use tenure_buildings::failure::Failure;
use tenure_buildings::names::Names;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

use crate::drawing::{Buffer, DrawnTown, Placement, Selection, draw_town};
use crate::ground::{Channel, Wall, end_walls};
use crate::package::Package;
use crate::town::{Town, Work};
use crate::works::Subject;

/// The variable that names a folder of other recordings
const FOLDER: &str = "TENURE_TOWNS";

#[derive(Deserialize)]
struct Recorded {
    packages: Vec<Package>,
    towns: Vec<Town>,
    cases: Vec<Case>,
    /// The walls at the ends of each river of each town
    walls: Vec<Vec<Outcome<Value>>>,
}

#[derive(Deserialize)]
struct Case {
    package: usize,
    town: usize,
    detail: Option<Level>,
    /// The buffers, the placements and the subjects in full
    whole: Option<Value>,
    #[serde(flatten)]
    outcome: Outcome<Hashes>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Level {
    Near,
    Middle,
}

impl From<Level> for Detail {
    fn from(level: Level) -> Self {
        match level {
            Level::Near => Detail::Near,
            Level::Middle => Detail::Middle,
        }
    }
}

#[derive(Debug, PartialEq, Deserialize)]
#[serde(untagged)]
enum Outcome<T> {
    Result { result: T },
    Error { error: String, rejected: bool },
}

impl<T> From<Result<T, Failure>> for Outcome<T> {
    fn from(found: Result<T, Failure>) -> Self {
        match found {
            Ok(result) => Self::Result { result },
            Err(failure) => Self::Error {
                error: failure.to_string(),
                rejected: matches!(failure, Failure::Rejected(_)),
            },
        }
    }
}

/// What is recorded of every drawing. The numbers beside the hashes are those of the items.
#[derive(Debug, PartialEq, Deserialize)]
struct Hashes {
    buffers: Vec<BufferHash>,
    placements: (usize, String),
    failures: Vec<String>,
    subjects: (usize, String),
}

#[derive(Debug, PartialEq, Deserialize)]
struct BufferHash {
    surface: String,
    corners: usize,
    hash: String,
    /// With its numbers in 32 bits
    narrow: String,
}

/// What values are written to, as the recorder writes them. A list stands for the fields of a type.
trait Sink {
    fn number(&mut self, n: f64);
    fn text(&mut self, text: &str);
    fn none(&mut self);
    fn list(&mut self, items: usize, write: impl FnOnce(&mut Self));

    fn numbers<'n>(
        &mut self,
        numbers: impl IntoIterator<Item = &'n f64, IntoIter: ExactSizeIterator>,
    ) {
        let numbers = numbers.into_iter();
        self.list(numbers.len(), |sink| numbers.for_each(|&n| sink.number(n)));
    }

    fn all<T>(&mut self, items: &[T], mut write: impl FnMut(&mut Self, &T)) {
        self.list(items.len(), |sink| {
            items.iter().for_each(|item| write(sink, item));
        });
    }

    fn option<T>(&mut self, item: Option<T>, write: impl FnOnce(&mut Self, T)) {
        match item {
            Some(item) => write(self, item),
            None => self.none(),
        }
    }
}

/// A hash, which the recorder works out in the same way
struct Hash(u64);

impl Hash {
    fn of(write: impl FnOnce(&mut Self)) -> String {
        let mut hash = Self(0xcbf2_9ce4_8422_2325);
        write(&mut hash);
        format!("{:x}", hash.0)
    }

    fn add(&mut self, n: f64) {
        self.0 = (self.0 ^ n.to_bits()).wrapping_mul(0x0100_0000_01b3);
        self.0 ^= self.0 >> 32;
    }
}

/// The name of a number that isn't finite, in JavaScript
fn name(n: f64) -> Option<&'static str> {
    if n.is_nan() {
        Some("NaN")
    } else if n.is_infinite() {
        Some(if n > 0.0 { "Infinity" } else { "-Infinity" })
    } else {
        None
    }
}

impl Sink for Hash {
    fn number(&mut self, n: f64) {
        match name(n) {
            Some(name) => self.text(name),
            None => self.add(n),
        }
    }

    fn text(&mut self, text: &str) {
        self.add(text.len() as f64);
        text.bytes().for_each(|byte| self.add(f64::from(byte)));
    }

    fn none(&mut self) {
        self.add(-1.0);
    }

    fn list(&mut self, items: usize, write: impl FnOnce(&mut Self)) {
        self.add(items as f64);
        write(self);
    }
}

/// A value in JSON
struct Json(Vec<Value>);

impl Json {
    fn of(write: impl FnOnce(&mut Self)) -> Value {
        let mut json = Self(Vec::new());
        write(&mut json);
        json.0.pop().expect("a value")
    }
}

impl Sink for Json {
    fn number(&mut self, n: f64) {
        self.0.push(name(n).map_or_else(|| n.into(), Value::from));
    }

    fn text(&mut self, text: &str) {
        self.0.push(text.into());
    }

    fn none(&mut self) {
        self.0.push(Value::Null);
    }

    fn list(&mut self, items: usize, write: impl FnOnce(&mut Self)) {
        let before = self.0.len();
        write(self);
        let list = self.0.split_off(before);
        assert_eq!(list.len(), items);
        self.0.push(list.into());
    }
}

/// Writes a buffer, whose numbers go through `narrow` first.
fn buffer(sink: &mut impl Sink, b: &Buffer, narrow: fn(f64) -> f64) {
    let lists = [
        b.position.as_flattened(),
        b.normal.as_flattened(),
        b.uv.as_flattened(),
        b.colour.as_flattened(),
        b.band.as_flattened(),
        b.opening.as_flattened(),
        b.lining.as_flattened(),
    ];
    sink.list(lists.len() + 2, |sink| {
        for list in lists {
            sink.all(list, |sink, &n| sink.number(narrow(n)));
        }
        sink.all(&b.index, |sink, &i| sink.number(f64::from(i)));
        sink.all(&b.spans, |sink, span| {
            sink.list(4, |sink| {
                sink.number(span.start as f64);
                sink.number(span.end as f64);
                selection(sink, span.selection);
            });
        });
    });
}

/// Writes the two fields of a selection.
fn selection(sink: &mut impl Sink, Selection { subject, detail }: Selection) {
    sink.number(subject as f64);
    sink.text(match detail {
        Detail::Near => "near",
        Detail::Middle => "middle",
    });
}

fn placement(sink: &mut impl Sink, p: &Placement) {
    sink.list(11, |sink| {
        sink.numbers(&p.pose.position);
        sink.numbers(&p.pose.axis);
        sink.numbers(&p.pose.scale);
        sink.option(p.opening, |sink, opening| sink.numbers(&opening));
        sink.option(p.recess, |sink, recess| {
            sink.list(2, |sink| {
                sink.numbers(&recess.depth);
                sink.numbers(&recess.lining);
            });
        });
        sink.text(p.path);
        sink.number(p.triangles as f64);
        bindings(sink, &p.bindings);
        sink.number(p.colour_scale);
        sink.all(p.attributes, |sink, attribute| {
            sink.text(match attribute {
                Attribute::Lining => "lining",
                Attribute::SkyVis => "skyVis",
                Attribute::Band => "band",
                Attribute::Opening => "opening",
            });
        });
        sink.option(p.selection, |sink, chosen| {
            sink.list(2, |sink| selection(sink, chosen));
        });
    });
}

fn bindings(sink: &mut impl Sink, bindings: &Names<&str>) {
    let bindings: Vec<_> = bindings.iter().collect();
    sink.all(&bindings, |sink, (material, surface)| {
        sink.list(2, |sink| {
            sink.text(material);
            sink.text(surface);
        });
    });
}

fn subject(sink: &mut impl Sink, s: &Subject) {
    sink.list(4, |sink| {
        sink.numbers(&s.min);
        sink.numbers(&s.max);
        sink.number(s.height);
        sink.option(s.market, |sink, market| sink.text(market));
    });
}

impl From<&DrawnTown<'_>> for Hashes {
    fn from(drawn: &DrawnTown) -> Self {
        let hash = |b: &Buffer, narrow| Hash::of(|sink| buffer(sink, b, narrow));
        Self {
            buffers: drawn
                .buffers
                .iter()
                .map(|b| BufferHash {
                    surface: b.surface.to_owned(),
                    corners: b.position.len(),
                    hash: hash(b, |n| n),
                    narrow: hash(b, |n| f64::from(n as f32)),
                })
                .collect(),
            placements: (
                drawn.placements.len(),
                Hash::of(|sink| sink.all(&drawn.placements, placement)),
            ),
            failures: drawn.failures.iter().map(|&id| id.to_owned()).collect(),
            subjects: (
                drawn.subjects.len(),
                Hash::of(|sink| sink.all(&drawn.subjects, subject)),
            ),
        }
    }
}

/// The first place where two values differ. Numbers have to be the same to the last bit.
fn difference(found: &Value, recorded: &Value, place: &str) -> Option<String> {
    match (found, recorded) {
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            let mut pairs = a.iter().zip(b).enumerate();
            pairs.find_map(|(i, (a, b))| difference(a, b, &format!("{place}/{i}")))
        }
        (Value::Number(a), Value::Number(b)) => {
            let bits = [a, b].map(|n| n.as_f64().map(f64::to_bits));
            (bits[0] != bits[1]).then(|| format!("{place}: found {a}, recorded {b}"))
        }
        _ => (found != recorded).then(|| format!("{place}: found {found}, recorded {recorded}")),
    }
}

fn recorded() -> Recorded {
    let other = std::env::var(FOLDER).map(|folder| {
        let path = format!("{folder}/towns.json");
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
    });
    let text = other.as_deref();
    let own = include_str!("../tests/recordings/towns.json");
    read(text.unwrap_or(own)).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn towns_match() {
    let recorded = recorded();
    let mut whole = 0;
    for (i, case) in recorded.cases.into_iter().enumerate() {
        let (package, town) = (&recorded.packages[case.package], &recorded.towns[case.town]);
        let drawn = draw_town(package, town, case.detail.map(Detail::from));
        if let (Some(expected), Ok(drawn)) = (&case.whole, &drawn) {
            let found = Json::of(|sink| {
                sink.list(3, |sink| {
                    sink.all(&drawn.buffers, |sink, b| buffer(sink, b, |n| n));
                    sink.all(&drawn.placements, placement);
                    sink.all(&drawn.subjects, subject);
                });
            });
            assert_eq!(difference(&found, expected, ""), None, "case {i}");
            let bindings = || drawn.placements.iter().map(|p| &p.bindings);
            let apart: BTreeSet<_> = bindings().map(Arc::as_ptr).collect();
            let unlike: BTreeSet<_> = bindings().collect();
            assert_eq!(apart.len(), unlike.len(), "equal bindings are shared");
            whole += 1;
        }
        let found = Outcome::from(drawn.map(|drawn| Hashes::from(&drawn)));
        assert_eq!(found, case.outcome, "case {i}, town {}", case.town);
    }
    assert!(whole > 0 || std::env::var_os(FOLDER).is_some());
}

#[test]
fn the_ends_of_rivers_match() {
    let recorded = recorded();
    let mut heights = BTreeSet::new();
    for (town, walls) in recorded.towns.iter().zip(recorded.walls) {
        let areas = town.works.iter().filter_map(|work| match work {
            Work::Area(area) if area.banks => Some(area),
            _ => None,
        });
        let channels: Vec<_> = areas
            .map(|area| Channel {
                ring: &area.ring,
                level: area.height,
            })
            .collect();
        assert_eq!(channels.len(), walls.len());
        for (i, expected) in walls.into_iter().enumerate() {
            let mut others = channels.clone();
            let channel = others.remove(i);
            let found = end_walls(&channel, &others).map(|walls| {
                heights.extend(walls.iter().map(|wall| wall.top[0].to_bits()));
                Json::of(|sink| {
                    sink.all(&walls, |sink, Wall { p, q, top }| {
                        sink.list(3, |sink| {
                            [p, q, top].into_iter().for_each(|pair| sink.numbers(pair));
                        });
                    });
                })
            });
            match (Outcome::from(found), expected) {
                (Outcome::Result { result }, Outcome::Result { result: expected }) => {
                    assert_eq!(difference(&result, &expected, ""), None, "river {i}");
                }
                (found, expected) => assert_eq!(found, expected, "river {i}"),
            }
        }
    }
    assert!(heights.len() > 1 || std::env::var_os(FOLDER).is_some());
}
