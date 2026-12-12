//! Writing SVG by hand: lengths in fixed decimals, escaped text, and the few elements the sheets
//! use.
//!
//! A drawing's user unit is the decimetre on the ground, with x east and y south, so a point of
//! the plane at `(x, y)` is drawn at `(x, -y)`. Lengths are held as whole millimetres on the
//! ground ([`Mm`]) and written as decimetres with at most two decimals, so that the output is the
//! same on every platform and a coordinate of the document is written as the same whole number.

use std::fmt::{self, Write};

use tenure_core::geom::Point;

/// A length or coordinate in whole millimetres on the ground, written as decimetres.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Mm(pub i64);

impl Mm {
    /// The length of `dm` decimetres.
    #[must_use]
    pub const fn dm(dm: i64) -> Self {
        Self(dm * 100)
    }
}

impl fmt::Display for Mm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let abs = self.0.unsigned_abs();
        let (whole, hundredths) = (abs / 100, abs % 100);
        if hundredths == 0 {
            write!(f, "{sign}{whole}")
        } else if hundredths % 10 == 0 {
            write!(f, "{sign}{whole}.{}", hundredths / 10)
        } else {
            write!(f, "{sign}{whole}.{hundredths:02}")
        }
    }
}

/// A point of the plane in millimetres on the ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct P {
    /// The distance east of the origin.
    pub x: Mm,
    /// The distance north of the origin.
    pub y: Mm,
}

impl P {
    /// The point `(x, y)`, in millimetres.
    #[must_use]
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x: Mm(x), y: Mm(y) }
    }

    /// The point offset by `(dx, dy)` millimetres.
    #[must_use]
    pub const fn offset(self, dx: i64, dy: i64) -> Self {
        Self::new(self.x.0 + dx, self.y.0 + dy)
    }
}

impl From<Point> for P {
    fn from(p: Point) -> Self {
        Self {
            x: Mm::dm(i64::from(p.x)),
            y: Mm::dm(i64::from(p.y)),
        }
    }
}

/// Escapes text for an SVG text node or attribute value.
#[must_use]
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

/// An SVG document being written, one element to a line.
pub struct Svg {
    out: String,
}

impl Svg {
    /// Starts a document `width_mm` by `height_mm` millimetres on paper, showing the part of the
    /// plane whose top-left corner is `top_left` and which is `width` by `height` on the ground.
    #[must_use]
    pub fn new(
        title: &str,
        width_mm: u32,
        height_mm: u32,
        top_left: P,
        width: Mm,
        height: Mm,
    ) -> Self {
        let mut svg = Self { out: String::new() };
        svg.line(format_args!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
        svg.line(format_args!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width_mm}mm\" \
             height=\"{height_mm}mm\" viewBox=\"{} {} {width} {height}\">",
            top_left.x,
            Mm(-top_left.y.0),
        ));
        svg.line(format_args!("<title>{}</title>", escape(title)));
        svg
    }

    /// Writes one line.
    pub fn line(&mut self, args: fmt::Arguments<'_>) {
        self.out
            .write_fmt(args)
            .expect("writing to a String cannot fail");
        self.out.push('\n');
    }

    /// Opens a group with the attributes `attrs`, written as they are.
    pub fn open(&mut self, id: &str, attrs: &str) {
        if attrs.is_empty() {
            self.line(format_args!("<g id=\"{id}\">"));
        } else {
            self.line(format_args!("<g id=\"{id}\" {attrs}>"));
        }
    }

    /// Closes a group.
    pub fn close(&mut self) {
        self.line(format_args!("</g>"));
    }

    /// A closed polygon through `points`.
    pub fn polygon(&mut self, points: &[P], attrs: &str) {
        let points = points_attr(points);
        self.element("polygon", &format!("points=\"{points}\""), attrs);
    }

    /// An open line through `points`.
    pub fn polyline(&mut self, points: &[P], attrs: &str) {
        let points = points_attr(points);
        self.element("polyline", &format!("points=\"{points}\""), attrs);
    }

    /// A circle of radius `r` about `centre`.
    pub fn circle(&mut self, centre: P, r: Mm, attrs: &str) {
        let geometry = format!("cx=\"{}\" cy=\"{}\" r=\"{r}\"", centre.x, Mm(-centre.y.0));
        self.element("circle", &geometry, attrs);
    }

    /// A rectangle whose top-left corner is `top_left`.
    pub fn rect(&mut self, top_left: P, width: Mm, height: Mm, attrs: &str) {
        let geometry = format!(
            "x=\"{}\" y=\"{}\" width=\"{width}\" height=\"{height}\"",
            top_left.x,
            Mm(-top_left.y.0)
        );
        self.element("rect", &geometry, attrs);
    }

    /// Text whose anchor is at `at`, escaped.
    pub fn text(&mut self, at: P, text: &str, attrs: &str) {
        let geometry = format!("x=\"{}\" y=\"{}\"", at.x, Mm(-at.y.0));
        let sep = if attrs.is_empty() { "" } else { " " };
        self.line(format_args!(
            "<text {geometry}{sep}{attrs}>{}</text>",
            escape(text)
        ));
    }

    fn element(&mut self, name: &str, geometry: &str, attrs: &str) {
        let sep = if attrs.is_empty() { "" } else { " " };
        self.line(format_args!("<{name} {geometry}{sep}{attrs}/>"));
    }

    /// Closes the document and returns it.
    #[must_use]
    pub fn finish(mut self) -> String {
        self.line(format_args!("</svg>"));
        self.out
    }
}

fn points_attr(points: &[P]) -> String {
    let mut out = String::new();
    for (i, p) in points.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        write!(out, "{},{}", p.x, Mm(-p.y.0)).expect("writing to a String cannot fail");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_are_written_as_decimetres_with_at_most_two_decimals() {
        assert_eq!(Mm(0).to_string(), "0");
        assert_eq!(Mm(1200).to_string(), "12");
        assert_eq!(Mm(1250).to_string(), "12.5");
        assert_eq!(Mm(1205).to_string(), "12.05");
        assert_eq!(Mm(-1205).to_string(), "-12.05");
        assert_eq!(Mm(-5).to_string(), "-0.05");
        assert_eq!(Mm(-50).to_string(), "-0.5");
    }

    #[test]
    fn text_is_escaped() {
        assert_eq!(
            escape("a<b & \"c\" > 'd'"),
            "a&lt;b &amp; &quot;c&quot; &gt; &apos;d&apos;"
        );
        assert_eq!(escape("house-17"), "house-17");
        assert_eq!(escape("café"), "café");
    }

    #[test]
    fn elements_flip_the_y_axis() {
        let mut svg = Svg::new("a & b", 10, 20, P::new(-100, 200), Mm(300), Mm(400));
        svg.polygon(&[P::new(0, 0), P::new(100, 50)], "fill=\"red\"");
        svg.circle(P::new(100, 100), Mm(5), "");
        svg.text(P::new(0, 10), "<x>", "");
        let out = svg.finish();
        assert!(out.contains("viewBox=\"-1 -2 3 4\""), "{out}");
        assert!(out.contains("<title>a &amp; b</title>"));
        assert!(out.contains("<polygon points=\"0,0 1,-0.5\" fill=\"red\"/>"));
        assert!(out.contains("<circle cx=\"1\" cy=\"-1\" r=\"0.05\"/>"));
        assert!(out.contains("<text x=\"0\" y=\"-0.1\">&lt;x&gt;</text>"));
        assert!(out.ends_with("</svg>\n"));
    }
}
