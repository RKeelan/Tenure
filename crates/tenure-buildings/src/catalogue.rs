//! The part of a tileset that the generator uses: its building rules, their library, the parts and
//! the materials. `docs/specs/tileset.md` says what each field means.
//!
//! [`read`] refuses a field that isn't in the format. The exceptions are surfaces and images, of
//! which this keeps only what the generator uses. A package should be checked against
//! `schema/tileset-v1.json` first, which says more about what is wrong and where.

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::failure::Failure;
use crate::names::{Names, Swap};
use crate::whole::{Count, Whole};

pub type Vector = [f64; 3];
/// The least and the greatest, both included
pub type Interval = [f64; 2];
/// The rules for each kind of building, in the order they are tried
pub type Buildings<R = NamedRow> = Names<Vec<Candidate<R>>>;

/// Reads a [`Catalogue`], one of its parts such as [`Materials`], or a
/// [`Site`](crate::site::Site) from JSON. Text that isn't one fails.
///
/// Read them all with this. It keeps every number as JavaScript has it, to the last bit, and every
/// map in JavaScript's order. Converting the text to another form first can lose either.
///
/// The format has no `null`. Here, a field that is `None` when it is absent is also `None` when it is
/// `null`, and in any other field a `null` is refused. The client can take a `null` for 0 or for a
/// number that is given.
pub fn read<T: DeserializeOwned>(text: &str) -> Result<T, Failure> {
    serde_json::from_str(text).map_err(|e| Failure::Faulty(e.to_string()))
}

/// `R` is a row, or in a catalogue as a package gives it, a row or the name of a list of them.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Catalogue<R = NamedRow> {
    pub buildings: Buildings<R>,
    #[serde(default)]
    pub library: Library,
    pub parts: Names<Part>,
    pub materials: Materials,
    pub fallback: Fallback,
    pub limits: Limits,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Library {
    #[serde(default)]
    pub rows: Names<Vec<Row>>,
    #[serde(default)]
    pub finishes: Names<Finish>,
}

/// Replacements for the surfaces and parts that a plan names
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Finish {
    #[serde(default)]
    pub surfaces: Swap,
    #[serde(default)]
    pub parts: Swap,
}

/// The surfaces of the walls, roofs and ground that have none assigned
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Fallback {
    pub roof: String,
    pub wall: String,
    pub ground: String,
}

/// The most triangles at each distance, and the most materials
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Limits {
    pub near: Count,
    pub middle: Count,
    pub materials: Count,
}

/// A plan's own limits in place of the package's
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlanLimits {
    pub near: Option<Count>,
    pub middle: Option<Count>,
    pub materials: Option<Count>,
}

/// One of the rules for a kind of building
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(
    untagged,
    expecting = "expected a rule with a layout, storeys and a roof, or one with grades"
)]
pub enum Candidate<R = NamedRow> {
    Plain(Box<Rule<R>>),
    Graded(Box<GradedRule<R>>),
}

/// A rule that chooses one of several plans by weight
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GradedRule<R = NamedRow> {
    #[serde(default)]
    pub when: When,
    pub grades: Vec<Grade<R>>,
    /// Weights for the grades by band of wealth, each list in place of the grades' own
    #[serde(default)]
    pub weights: Names<Vec<Count>>,
}

impl<R> GradedRule<R> {
    /// The grade for a place that was drawn among the weights, or `None` if there are no grades.
    /// Places past the last grade start again from the first, because a list of `weights` can be
    /// longer than that of the grades.
    pub fn grade(&self, drawn: usize) -> Option<&Grade<R>> {
        self.grades.get(drawn.checked_rem(self.grades.len())?)
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Grade<R = NamedRow> {
    pub weight: Count,
    pub plan: Rule<R>,
}

/// A plan and the sites that it is for
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Rule<R = NamedRow> {
    #[serde(default)]
    pub when: When,
    pub layout: Layout,
    pub ranges: Option<Ranges>,
    pub storeys: Vec<Storey>,
    pub bays: Option<Bays>,
    pub roof: Roof,
    #[serde(default = "Vec::new")]
    pub rows: Vec<R>,
    #[serde(default)]
    pub placements: Vec<Placement>,
    /// The parts of each kind of establishment
    #[serde(default)]
    pub fittings: Names<Vec<Placement>>,
    /// Finishes in the library, of which each structure takes one
    pub finishes: Option<Vec<FinishChoice>>,
    #[serde(default)]
    pub states: States,
    #[serde(default)]
    pub reductions: Vec<Reduction>,
    #[serde(default)]
    pub limits: PlanLimits,
}

/// What a site has to be for a rule to apply. A condition that is absent allows any site.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct When {
    pub shape: Option<Shape>,
    pub party: Option<Party>,
    pub width: Option<Interval>,
    pub length: Option<Interval>,
    pub depth: Option<Interval>,
    pub front: Option<Interval>,
    pub height: Option<Interval>,
    pub storeys: Option<[Count; 2]>,
    pub roof: Option<Vec<String>>,
    pub wall: Option<Vec<String>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Shape {
    Rectangle,
    ConvexQuad,
    Convex,
    Concave,
}

/// Whether a building shares any of its walls
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Party {
    Any,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Layout {
    Single,
    Ranges,
    Hall,
}

/// A size, or the least and the greatest that it can be. The format has no size of 0, which the client
/// would take for one that is absent.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(untagged, expecting = "expected a number or a pair of numbers")]
pub enum Dimension {
    Fixed(f64),
    Between(Interval),
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Ranges {
    pub rear_storeys: Count,
    pub rear_height: Option<Dimension>,
    pub rear_roof: Option<Roof>,
    pub split: Option<Split>,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Split {
    pub minimum_depth: f64,
    pub fraction: Dimension,
    pub front: Interval,
    pub minimum_rear: f64,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Storey {
    pub height: Dimension,
    pub surface: String,
    pub support: Support,
    #[serde(default)]
    pub repeat: bool,
    pub pattern: Option<Pattern>,
    pub jetty: Option<Jetty>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Support {
    Posts,
    Frame,
    Wall,
}

/// The timbers of a framed wall
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Pattern {
    pub surface: String,
    pub base: f64,
    pub cells: Vec<Whole<0, 3>>,
}

/// How far a storey projects over the one below
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Jetty {
    pub edge: JettyEdge,
    pub mode: JettyMode,
    pub distance: Dimension,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JettyEdge {
    Principal,
    Street,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JettyMode {
    AlongSides,
    Perpendicular,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Bays {
    pub axis: BayAxis,
    pub spacing: Dimension,
    pub maximum: f64,
    pub aisle: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BayAxis {
    Long,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Roof {
    pub family: RoofFamily,
    pub ridge: Option<Ridge>,
    /// In degrees
    pub pitch: Option<Dimension>,
    pub surface: String,
    pub maximum_rise: Option<f64>,
    pub thickness: Option<f64>,
    /// The surface of the underside, or that of the roof if this is absent
    pub soffit: Option<String>,
    pub overhang: Option<f64>,
    /// The boards on the sides that overhang
    pub edge: Option<RoofEdge>,
    pub hip_chance: Option<f64>,
    pub hip_fraction: Option<f64>,
    pub opening: Option<[f64; 2]>,
    /// The region of the surface that marks its courses
    pub band: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RoofFamily {
    Flat,
    LeanTo,
    Inward,
    Gable,
    Hip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Ridge {
    Long,
    Short,
    Front,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RoofEdge {
    pub surface: String,
    /// Both gables and eaves if this is absent
    pub at: Option<RoofSide>,
    pub drop: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RoofSide {
    Gable,
    Eave,
}

/// The walls that a row or a placement is for
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Edge {
    Principal,
    Open,
    Street,
    Court,
    Shared,
}

/// A storey, counted from 1, or every storey above the first
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(untagged, expecting = "expected the number of a storey or \"upper\"")]
pub enum Level {
    Storey(Count),
    Group(Group),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Group {
    Upper,
}

/// A row as a package gives it
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(untagged, expecting = "expected a row or the name of a list of rows")]
pub enum NamedRow {
    /// The name of a list in the library
    List(String),
    Row(Box<Row>),
}

/// A row of openings along a wall
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Row {
    pub edge: Edge,
    pub storey: Level,
    pub reserve: Option<Reserve>,
    pub spacing: Dimension,
    pub minimum_count: Option<Whole>,
    pub minimum_width: Option<f64>,
    pub pier: f64,
    pub margin: Option<f64>,
    pub clearance: Option<f64>,
    pub align: Option<Align>,
    pub sill: f64,
    pub head: f64,
    pub shape: Arch,
    pub part: String,
    pub surround: Option<String>,
    #[serde(default)]
    pub shop: bool,
    pub reveal: Option<Reveal>,
    pub gallery: Option<Gallery>,
}

/// Room for a door in a row
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Reserve {
    pub at: ReserveAt,
    pub width: f64,
    pub part: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReserveAt {
    Entrance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Align {
    Below,
    Pairs,
}

/// The shape of an opening's head
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Arch {
    Flat,
    Round,
    Segmental,
    Pointed,
}

/// The sides of an opening that is set back in its wall
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Reveal {
    pub depth: f64,
    pub lining: Vector,
    pub backing: Backing,
    pub panes: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Backing {
    Separate,
    Face,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Gallery {
    pub depth: f64,
    pub support: GallerySupport,
    pub clearance: f64,
    pub inset: f64,
    pub margin: f64,
    pub surface: String,
    pub door: Option<String>,
    pub choices: Vec<GalleryChoice>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GallerySupport {
    Joists,
    Piers,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GalleryChoice {
    pub weight: Count,
    pub form: GalleryForm,
    pub fraction: Option<f64>,
    pub position: Option<Position>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GalleryForm {
    Open,
    Enclosed,
    Partial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Position {
    Left,
    Centre,
    Right,
}

/// Where a part goes
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Placement {
    pub at: Anchor,
    pub part: String,
    pub edge: Option<Edge>,
    pub storey: Option<Level>,
    pub offset: Option<Vector>,
    pub spacing: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Anchor {
    Edge,
    Bay,
    BayBoundary,
    Opening,
    Storey,
    Eave,
    Ridge,
    Ground,
    Roof,
    Shop,
}

/// The weight of a finish
pub type Weight = Whole<1, 65535>;

/// A finish that a plan can take
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FinishChoice {
    pub finish: String,
    /// 1 if this is absent
    pub weight: Option<Weight>,
    /// Weights by band of wealth, each in place of `weight`
    #[serde(default)]
    pub weights: Names<Weight>,
    /// The walls that it suits, or every wall if this is absent
    pub wall: Option<Vec<String>>,
    /// The roofs that it suits, or every roof if this is absent
    pub roof: Option<Vec<String>>,
}

/// What changes with the state of a building
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct States {
    /// Replacements for the parts of a vacant building
    #[serde(default)]
    pub vacant: Swap,
    /// Replacements for the surfaces of a derelict building
    #[serde(default)]
    pub derelict: Swap,
    /// The parts of a building on fire
    #[serde(default)]
    pub fire: Vec<Placement>,
}

/// A way to draw a building with fewer triangles
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reduction {
    Facets,
    Reveals,
    Bands,
    FlatParts,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Part {
    pub size: Vector,
    pub stretch: Vec<Axis>,
    /// The least and the greatest corners of the space it takes
    pub clearance: [Vector; 2],
    pub near: Drawing,
    pub middle: Drawing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Axis {
    X,
    Y,
    Z,
}

/// How a part is drawn at one distance
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(untagged, expecting = "expected a mesh or a region of a surface")]
pub enum Drawing {
    Mesh(Mesh),
    Sprite(Sprite),
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Mesh {
    pub path: String,
    pub triangles: Count,
    /// The surface for each of the mesh's materials
    pub bindings: Swap,
    pub colour_scale: f64,
    pub attributes: Vec<Attribute>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Attribute {
    SkyVis,
    Band,
    Opening,
    Lining,
}

/// A flat panel that shows a region of a surface
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Sprite {
    pub surface: String,
    pub region: String,
    pub size: [f64; 2],
    pub pivot: [f64; 2],
}

/// The surface for each material of a roof or a wall, and the surfaces themselves
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Materials {
    pub roof: Swap,
    pub wall: Swap,
    pub surfaces: Names<Surface>,
}

/// What the generator uses of a surface
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Surface {
    /// The size of one repeat of its images, in metres
    pub repeat: Option<[f64; 2]>,
    pub base_colour: Option<Image>,
    #[serde(default)]
    pub regions: Names<Region>,
}

/// The size of an image in pixels
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct Image {
    pub width: Count,
    pub height: Count,
}

/// A rectangle of an image, in pixels
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Region {
    pub origin: [f64; 2],
    pub size: [f64; 2],
    pub repeat: Option<[f64; 2]>,
}

/// A plan in the building rules
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Plan<'a, R> {
    pub plan: &'a Rule<R>,
    /// Its place in the rules, as a JSON pointer
    pub path: String,
    /// The conditions of its rule
    pub when: &'a When,
}

/// Every plan in the building rules, in order
pub(crate) fn plans<R>(buildings: &Buildings<R>) -> Vec<Plan<'_, R>> {
    let mut plans = Vec::new();
    for (kind, rules) in buildings.iter() {
        for (i, rule) in rules.iter().enumerate() {
            let path = format!("/{kind}/{i}");
            match rule {
                Candidate::Plain(plan) => plans.push(Plan {
                    plan,
                    path,
                    when: &plan.when,
                }),
                Candidate::Graded(rule) => {
                    plans.extend(rule.grades.iter().enumerate().map(|(j, grade)| Plan {
                        plan: &grade.plan,
                        path: format!("{path}/grades/{j}/plan"),
                        when: &rule.when,
                    }));
                }
            }
        }
    }
    plans
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROW: &str = r#"{ "edge": "principal", "storey": 1, "spacing": 2, "pier": 0.3, "sill": 1,
        "head": 2, "shape": "flat", "part": "window" }"#;

    fn rule(fields: &str) -> Result<Candidate, Failure> {
        read(&format!(
            r#"{{ "layout": "single", "storeys": [], "roof": {{ "family": "flat",
                "surface": "tile" }}, {fields} }}"#
        ))
    }

    #[test]
    fn rows_are_read_with_the_names_of_lists() {
        let Candidate::Plain(rule) = rule(&format!(r#""rows": ["shops", {ROW}]"#)).unwrap() else {
            panic!("expected a rule without grades");
        };
        assert_eq!(rule.rows[0], NamedRow::List("shops".to_owned()));
        let NamedRow::Row(row) = &rule.rows[1] else {
            panic!("expected a row");
        };
        assert_eq!(
            (row.storey, row.spacing),
            (Level::Storey(Count::new(1).unwrap()), Dimension::Fixed(2.0))
        );
        let upper: Row = read(&ROW.replace(": 1, \"sp", ": \"upper\", \"sp")).unwrap();
        assert_eq!(upper.storey, Level::Group(Group::Upper));
    }

    #[test]
    fn a_field_that_is_not_in_the_format_is_refused() {
        let expected = "expected a rule with a layout, storeys and a roof, or one with grades";
        for fields in [
            r#""row": []"#,
            r#""grades": []"#,
            r#""finishes": [{ "name": "pink" }]"#,
        ] {
            let error = rule(fields).unwrap_err().to_string();
            assert!(error.starts_with(expected), "{fields}: {error}");
        }
    }

    #[test]
    fn a_null_is_an_absent_field_or_is_refused() {
        let Candidate::Plain(rule) = rule(r#""limits": { "near": null }"#).unwrap() else {
            panic!("expected a rule without grades");
        };
        assert_eq!(rule.limits, PlanLimits::default());
        for text in [
            r#"{ "wall": null, "height": null }"#,
            r#"{ "party": null }"#,
        ] {
            assert_eq!(read(text), Ok(When::default()));
        }
        for text in [r#"{ "rows": null }"#, r#"{ "finishes": null }"#] {
            assert!(read::<Library>(text).is_err(), "{text}");
        }
    }

    #[test]
    fn grades_start_again_after_the_last() {
        let graded = |grades: &str| {
            let text = format!(r#"{{ "grades": [{grades}] }}"#);
            read::<GradedRule>(&text).unwrap()
        };
        let grade = |weight| {
            format!(
                r#"{{ "weight": {weight}, "plan": {{ "layout": "single", "storeys": [],
                    "roof": {{ "family": "flat", "surface": "tile" }} }} }}"#
            )
        };
        let rule = graded(&[grade(5), grade(7)].join(","));
        let weights = [0, 1, 2, 5].map(|i| rule.grade(i).unwrap().weight.get());
        assert_eq!(weights, [5, 7, 5, 7]);
        assert_eq!(graded("").grade(0), None);
    }

    #[test]
    fn a_surface_can_have_fields_that_the_generator_does_not_use() {
        let text = r#"{ "colour": [1, 1, 1], "wrap": "clamp",
            "baseColour": { "path": "oak.ktx2", "width": 1024, "height": 512 } }"#;
        let surface: Surface = read(text).unwrap();
        let image = Image {
            width: Count::new(1024).unwrap(),
            height: Count::new(512).unwrap(),
        };
        assert_eq!(
            (surface.base_colour, surface.regions.len()),
            (Some(image), 0)
        );
    }

    /// A reader that rounds less carefully gives the next number.
    #[test]
    fn numbers_are_read_to_the_last_bit() {
        let Dimension::Fixed(n) = read("0.12345678901234567").unwrap() else {
            panic!("expected one number");
        };
        assert_eq!(n.to_bits(), 0.12345678901234567_f64.to_bits());
    }

    #[test]
    fn text_that_is_not_a_catalogue_is_an_error() {
        for text in [
            "",
            "{",
            "[]",
            "{}",
            "null",
            "{\"buildings\": {}} {}",
            "\u{feff}{}",
        ] {
            let read = read::<Catalogue>(text);
            assert!(matches!(read, Err(Failure::Faulty(_))), "{text:?}");
        }
    }
}
