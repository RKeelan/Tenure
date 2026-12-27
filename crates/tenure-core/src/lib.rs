//! The data model: the city document and edits to it, the ruleset, geometry, identifiers, queries
//! and static validation. It holds no simulation.

pub mod directory;
pub mod document;
pub mod edit;
pub mod finding;
pub mod fixed;
pub mod geom;
pub mod height_grid;
pub mod layers;
pub mod place;
pub mod plane;
pub mod query;
pub mod random;
pub mod ruleset;
pub mod table;
pub mod validate;

/// The version of Tenure, shared by every crate in the workspace.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_matches_the_manifest() {
        assert_eq!(VERSION, "0.1.0");
    }
}
