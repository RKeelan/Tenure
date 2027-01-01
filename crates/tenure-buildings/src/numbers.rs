//! Sums that JavaScript does differently from Rust's standard library.

/// The nearest whole number, as `Math.round` has it: a half goes up, even below 0
pub fn round(n: f64) -> f64 {
    let below = n.floor();
    let nearest = if n - below >= 0.5 { below + 1.0 } else { below };
    nearest.copysign(n) // -0.2 becomes -0
}

/// The tangent of an angle in radians, as `Math.tan` works it out in Node 22.22. Other
/// JavaScript engines, and other versions of V8, can differ in the last bit.
pub(crate) fn tan(angle: f64) -> f64 {
    libm::tan(angle)
}

/// The angle in radians that has a tangent, as `Math.atan` works it out in Node 22.22. Others
/// can differ, as with [`tan`].
pub(crate) fn atan(tangent: f64) -> f64 {
    libm::atan(tangent)
}

/// The angle in radians that has a sine, as `Math.asin` works it out in Node 22.22. Others can
/// differ, as with `tan`.
pub fn asin(sine: f64) -> f64 {
    libm::asin(sine)
}

/// The angle in radians from the first axis to a point, as `Math.atan2` works it out in Node 22.22.
/// Others can differ, as with `tan`.
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}

/// The sine of an angle in radians. Checked against Node 22.22 at street junctions.
pub fn sin(angle: f64) -> f64 {
    libm::sin(angle)
}

/// The cosine of an angle in radians. Checked at the same angles as [`sin`].
pub fn cos(angle: f64) -> f64 {
    libm::cos(angle)
}
