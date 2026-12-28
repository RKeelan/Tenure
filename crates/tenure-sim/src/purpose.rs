//! What each of the simulation's random draws is for.
//!
//! Every purpose of the simulation's is listed here, so that no two have the same number. A number
//! is part of every draw made for its purpose, so it never changes and is never given to another.
//! Numbers 1 and 2 are those of `tenure-gen`, which draws the lots of a block and of a quarter.
//! So are 1000 and 1001, which draw the ruleset and the city of a synthetic city.
//!
//! [`FACILITY_LOT`] and [`HERD_YIELD`] are drawn in the steps of a run. The first is keyed by the
//! household's identifier in the run, and the second by who keeps the herd, where, and which herd
//! it is. The other draws are made when a run starts. Each is keyed by the home, or by the
//! household if it has none. Only the birthday of a person whom the document gives, and
//! [`NAMED_AGE`], are keyed by the person, and [`RURAL_AGES`] by the rural unit and the status or
//! bond.

use tenure_core::random::Purpose;

/// The turn in which a household whose class the document does not give takes one.
pub(crate) const CLASS_TURN: Purpose = Purpose(3);
/// Whether the head of a household never marries.
pub(crate) const NEVER_MARRIED: Purpose = Purpose(4);
/// The sex of a head who has not married.
pub(crate) const SINGLE_SEX: Purpose = Purpose(5);
/// The age of a head who has not married.
pub(crate) const SINGLE_AGE: Purpose = Purpose(6);
/// The completed years since the couple of a household married.
pub(crate) const YEARS_MARRIED: Purpose = Purpose(7);
/// Who of the couple still lives, and when the other died.
pub(crate) const SURVIVAL: Purpose = Purpose(8);
/// Whether a child was born, by the year of the marriage, as the next three are.
pub(crate) const BIRTH: Purpose = Purpose(9);
/// A child's sex.
pub(crate) const CHILD_SEX: Purpose = Purpose(10);
/// Whether a child has lived until now.
pub(crate) const CHILD_SURVIVAL: Purpose = Purpose(11);
/// Whether a child is one of those who leave home for service.
pub(crate) const LEAVING: Purpose = Purpose(12);
/// The days since a person's last birthday, by the person's place in the family.
pub(crate) const BIRTHDAY: Purpose = Purpose(13);
/// The age of a child, other kin, dependant or member of an institutional household whom the
/// document gives without a year of birth.
pub(crate) const NAMED_AGE: Purpose = Purpose(14);
/// The sex of a dependant, by their kind and their place among those of the kind, or of a member of
/// an institutional household, by their place among those who are drawn for it.
pub(crate) const STRANGER_SEX: Purpose = Purpose(15);
/// The age of such a person.
pub(crate) const STRANGER_AGE: Purpose = Purpose(16);
/// The turn in which a household has an odd dependant of those that a share of residents allows,
/// by the kind's place among those that its class keeps.
pub(crate) const DEPENDANT_TURN: Purpose = Purpose(17);
/// The turn in which a household takes a status that a share of residents hold, by the status's
/// position among the ruleset's.
pub(crate) const STATUS_TURN: Purpose = Purpose(18);
/// The turn in which a landlord has a lot, among those with as many.
pub(crate) const LANDLORD_TURN: Purpose = Purpose(19);
/// Where the people of a rural unit of one status or bond are cut into bands of age.
pub(crate) const RURAL_AGES: Purpose = Purpose(20);
/// The turn in which the head of a household takes an occupation.
pub(crate) const OCCUPATION_TURN: Purpose = Purpose(21);
/// The lot of the head of a household who may be hired.
pub(crate) const HIRE_LOT: Purpose = Purpose(22);
/// The lot of a household that seeks a facility, by the number of the kind of facility.
pub(crate) const FACILITY_LOT: Purpose = Purpose(23);
/// Whether the part of an animal that a herd yields counts as a whole one, by the herd.
pub(crate) const HERD_YIELD: Purpose = Purpose(24);
