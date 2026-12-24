//! The built-in default styles, keyed on the unresolved ruleset keys of the city document: kinds
//! of water, fortification, street segment and structure, and street ranks. A key the table does
//! not list takes its kind's default. The ruleset's tileset is to supply these styles; until then
//! this table is the only source.

use tenure_core::document::Status;

/// The colour of water of a kind.
#[must_use]
pub fn water(kind: &str) -> &'static str {
    match kind {
        "channel" | "leat" | "drain" => "#86bde0",
        "pond" | "fishpond" | "lake" => "#a8d3ec",
        "well" | "public-well" | "spring" | "fountain" | "cistern" => "#2f74b0",
        _ => "#9cc8e6",
    }
}

/// The darker colour that edges water.
pub const WATER_EDGE: &str = "#3b7fb5";

/// The colour of a fortification of a kind.
#[must_use]
pub fn fortification(kind: &str) -> &'static str {
    match kind {
        "tower" | "bastion" => "#4f4034",
        "gate" => "#b8402a",
        "ditch" | "moat" => "#86bde0",
        _ => "#6b5a4a",
    }
}

/// Whether a street segment of a kind is on water, for boats.
#[must_use]
pub fn is_waterway(kind: &str) -> bool {
    matches!(kind, "canal" | "river")
}

/// The colour a street segment is filled with, by its kind and rank: a segment for boats as
/// water, a main street in yellow, and other streets in light grey.
#[must_use]
pub fn street(kind: &str, rank: Option<&str>) -> &'static str {
    match (kind, rank) {
        _ if is_waterway(kind) => water("canal"),
        ("footpath", _) => "#efe6d2",
        (_, Some("main" | "high")) => "#f6dc8c",
        _ => "#d9d4c9",
    }
}

/// The colour of the casing drawn either side of a street.
pub const STREET_CASING: &str = "#8a7f70";

/// The colour a structure of a kind is filled with.
#[must_use]
pub fn structure(kind: &str) -> &'static str {
    match kind {
        "church" | "cathedral" | "chapel" | "abbey" => "#8c4a3c",
        "guildhall" | "hall" | "town-hall" | "market-hall" => "#a0603c",
        "house" | "row-house" | "town-house" => "#c9a27e",
        "shed" | "barn" | "stable" | "store" => "#b5a48c",
        _ => "#bfa58a",
    }
}

/// The colour open ground of a kind is filled with.
#[must_use]
pub fn open_ground(kind: &str) -> &'static str {
    match kind {
        "market-place" => "#d8c4a4",
        "cemetery" | "churchyard" => "#c9d6ab",
        _ => "#ded8b8",
    }
}

/// The colour a feature's label is written in on the review sheet, by its status.
#[must_use]
pub fn status_colour(status: Status) -> &'static str {
    match status {
        Status::Canon => "#000000",
        Status::Placeholder => "#b35900",
        Status::Generated => "#666666",
    }
}

/// The dashes of a feature's outline on the review sheet, by its status, in hundredths of a
/// millimetre on paper: solid for canon, dashed for placeholder and dotted for generated.
#[must_use]
pub fn status_dashes(status: Status) -> Option<[i64; 2]> {
    match status {
        Status::Canon => None,
        Status::Placeholder => Some([150, 75]),
        Status::Generated => Some([40, 60]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlisted_keys_take_their_kinds_default() {
        assert_eq!(water("river"), water("an-unknown-kind"));
        assert_eq!(fortification("wall"), fortification("palisade"));
        assert_eq!(street("road", Some("lane")), street("road", None));
        assert_eq!(structure("an-unknown-kind"), "#bfa58a");
        assert_ne!(open_ground("an-unknown-kind"), structure("an-unknown-kind"));
    }

    #[test]
    fn listed_keys_differ_from_the_default() {
        assert_ne!(water("well"), water("river"));
        assert_eq!(water("public-well"), water("well"));
        assert_ne!(fortification("gate"), fortification("wall"));
        assert_ne!(street("road", Some("main")), street("road", None));
        assert_eq!(street("canal", None), water("canal"));
        assert_ne!(structure("church"), structure("shed"));
        assert_ne!(open_ground("market-place"), open_ground("cemetery"));
        assert_eq!(status_dashes(Status::Canon), None);
        assert_ne!(
            status_colour(Status::Placeholder),
            status_colour(Status::Generated)
        );
    }
}
