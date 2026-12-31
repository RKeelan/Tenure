//! Sums that JavaScript does differently from Rust's standard library.

/// The nearest whole number, as `Math.round` has it: a half goes up, even below 0
pub fn round(n: f64) -> f64 {
    let below = n.floor();
    let nearest = if n - below >= 0.5 { below + 1.0 } else { below };
    nearest.copysign(n) // -0.2 becomes -0
}

/// The tangent of an angle in radians, as `Math.tan` works it out in V8
pub(crate) fn tan(angle: f64) -> f64 {
    libm::tan(angle)
}

/// The angle in radians that has a tangent, as `Math.atan` works it out in V8
pub(crate) fn atan(tangent: f64) -> f64 {
    libm::atan(tangent)
}
