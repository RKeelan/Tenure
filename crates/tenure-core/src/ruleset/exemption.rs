//! Exemptions and reduced rates, which labour obligations (M33) and levies (M42) share: whom
//! each applies to, and the share of the amount they still owe. `docs/specs/ruleset.md`
//! specifies the encoding.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::goods::at_least_one;
use super::levies::HeirKin;
use super::number::Number;
use super::society::{AgeBounds, Sex, SocietySection, check_bounds};
use super::switch::at_most;
use crate::document::Id;

/// An exemption from a labour obligation or a levy, or a reduced rate of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Exemption {
    /// Whom it applies to.
    pub by: Exempted,
    /// The share of the amount they still owe, in thousandths, from 1 to 999. Absent, they owe
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<Number<u32>>,
}

/// Whom an exemption applies to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Exempted {
    /// The holders of a status (M25).
    Status {
        /// The status.
        status: Id,
    },
    /// The households of a class (M27).
    Class {
        /// The class.
        class: Id,
    },
    /// Persons whose age is within bounds.
    Age {
        /// The bounds, in years.
        age: AgeBounds,
    },
    /// Persons of a sex.
    Sex {
        /// The sex.
        sex: Sex,
    },
    /// Households whose members number within bounds, such as a widow's household with no man
    /// in it: for a labour obligation, its members of the obligation's labour group; for a levy,
    /// all its members.
    Household {
        /// The bounds on the number of members.
        members: AgeBounds,
    },
    /// The holders of an office (M36).
    Office {
        /// The office.
        office: Id,
    },
    /// Those who owe the same service or levy to another creditor.
    OwedElsewhere {},
    /// Heirs of a kinship to the one who died, for a levy on a succession or an estate passing.
    Kin {
        /// The heirs.
        heir: HeirKin,
    },
    /// Estates whose value is below a sum, for a levy on a succession or an estate passing.
    Estate {
        /// The sum, in base units of money, at least 1.
        below: Number<i64>,
    },
}

/// Whether two exemptions apply to some of the same persons: those of the same kind that name
/// the same status, class, sex, office or heirs, whose bounds overlap, or that are both by the
/// size of an estate, which every small estate is below.
fn overlaps(one: &Exempted, other: &Exempted) -> bool {
    let range = |bounds: &AgeBounds| {
        let (at_least, below) = bounds.values();
        (at_least.unwrap_or(0), below.unwrap_or(u32::MAX))
    };
    let ranges_meet = |one: &AgeBounds, other: &AgeBounds| {
        let ((low, high), (other_low, other_high)) = (range(one), range(other));
        low.max(other_low) < high.min(other_high)
    };
    match (one, other) {
        (Exempted::Age { age }, Exempted::Age { age: other }) => ranges_meet(age, other),
        (Exempted::Household { members }, Exempted::Household { members: other }) => {
            ranges_meet(members, other)
        }
        (Exempted::Estate { .. }, Exempted::Estate { .. }) => true,
        _ => one == other,
    }
}

/// Checks an exemption against those before it: its status and class are declared, its bounds
/// admit someone, it is by kinship or the size of an estate only where `passing`, the exemption
/// being from a levy charged as an estate passes to heirs, an estate's sum is at least 1, no
/// earlier exemption applies to some of the same persons, and its rate is from 1 to 999. The
/// offices it names are resolved by the section that holds it.
pub(super) fn check_exemption(
    exemption: &Exemption,
    earlier: &[Exemption],
    society: &SocietySection,
    passing: bool,
) -> Result<(), FieldError> {
    let bounds = |bounds: &AgeBounds, field: &str| {
        let (at_least, below) = bounds.values();
        check_bounds(at_least.map(i64::from), below.map(i64::from))
            .map_err(|error| error.within(field))
    };
    match &exemption.by {
        Exempted::Status { status } => {
            society.status(status, "by.status")?;
        }
        Exempted::Class { class } => {
            society.class(class, "by.class")?;
        }
        Exempted::Age { age } => bounds(age, "by.age")?,
        Exempted::Household { members } => bounds(members, "by.members")?,
        Exempted::Kin { .. } | Exempted::Estate { .. } if !passing => {
            return Err(FieldError::new(
                "by.kind",
                "only a levy on a succession or an estate passing is charged on heirs and estates",
            ));
        }
        Exempted::Estate { below } => {
            if below.get() < 1 {
                return Err(FieldError::new("by.below", "an amount is at least 1"));
            }
        }
        Exempted::Sex { .. }
        | Exempted::Office { .. }
        | Exempted::OwedElsewhere {}
        | Exempted::Kin { .. } => {}
    }
    if earlier
        .iter()
        .any(|other| overlaps(&other.by, &exemption.by))
    {
        return Err(FieldError::new(
            "by",
            "an earlier exemption applies to some of the same persons",
        ));
    }
    if let Some(rate) = &exemption.rate {
        let within = |error: FieldError| error.within("rate");
        at_least_one(rate, "a reduced rate").map_err(within)?;
        at_most(rate, 999, "a reduced rate").map_err(within)?;
    }
    Ok(())
}
