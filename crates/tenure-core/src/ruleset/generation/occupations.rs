//! How the heads of a class's households divide among occupations.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Declarations, Declared, FieldError, Id, Mechanisms, Number};
use crate::ruleset::goods::at_least_one;
use crate::ruleset::society::{Class, SocietySection};

#[cfg(test)]
mod tests;

/// How the heads of a class's households divide among occupations.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClassOccupations {
    /// The class.
    pub id: Id,
    /// The occupations its heads follow, whose shares come to 1000.
    pub shares: Declarations<OccupationShare>,
}

impl Declared for ClassOccupations {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// An occupation's share of the heads of a class's households.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OccupationShare {
    /// The occupation.
    pub id: Id,
    /// The heads who follow it, in thousandths of all the class's heads, at least 1.
    pub share: Number<u32>,
}

impl Declared for OccupationShare {
    fn id(&self) -> &Id {
        &self.id
    }
}

impl ClassOccupations {
    pub(super) fn check(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        let class = sections.society.class(&self.id, "id")?;
        let mut total = 0_u64;
        for row in &self.shares {
            row.check(class, sections)
                .map_err(|error| error.within(&format!("shares[{}]", row.id)))?;
            total += u64::from(row.share.get());
        }
        if total != 1000 {
            return Err(FieldError::new(
                "shares",
                format!("the shares come to {total}, not 1000"),
            ));
        }
        Ok(())
    }
}

impl OccupationShare {
    fn check(&self, class: &Class, sections: &Mechanisms) -> Result<(), FieldError> {
        let occupation = sections.work.occupation(&self.id, "id")?;
        check_class(class, &self.id, &sections.society)?;
        if !sections.work.admits_adults(occupation) {
            return Err(FieldError::new(
                "id",
                format!("no labour group with adults may follow `{}`", self.id),
            ));
        }
        at_least_one(&self.share, "a share").map_err(|error| error.within("share"))
    }
}

impl Class {
    /// Whether the head of one of its households, who holds the statuses `held`, can follow the
    /// occupation and stay in the class: a test of the class that admits it asks for no status or
    /// for one of these, it is not enough to put a household in an earlier class, and each of the
    /// statuses leaves it open. A class taken by birth admits every occupation that the statuses
    /// leave open.
    #[must_use]
    pub fn admits(&self, occupation: &Id, held: &[&Id], society: &SocietySection) -> bool {
        let mut ways = ways_in(self, occupation).into_iter();
        let mut statuses = held
            .iter()
            .filter_map(|id| society.statuses.get(id.as_str()));
        ways.any(|asked| asked.is_empty() || held.iter().any(|id| asked.contains(id)))
            && outranks(self, occupation, society).is_none()
            && statuses.all(|status| status.opens(occupation))
    }
}

/// For each way into the class that admits the occupation, the statuses of which it asks for one,
/// or none if it asks for no status. A class taken by birth has one way, which asks for nothing.
fn ways_in<'a>(class: &'a Class, occupation: &Id) -> Vec<&'a [Id]> {
    if class.by_birth {
        return vec![&[]];
    }
    let tests = class.tests.iter().filter(|test| {
        !test.idle && (test.occupations.is_empty() || test.occupations.contains(occupation))
    });
    tests.map(|test| test.statuses.as_slice()).collect()
}

/// The class before this one that following the occupation is enough to put a household in, if
/// there is one. A class taken by birth is not left for another.
fn outranks<'a>(class: &Class, occupation: &Id, society: &'a SocietySection) -> Option<&'a Class> {
    let mut earlier = society.classes.iter().take_while(|one| one.id != class.id);
    let earlier = earlier.find(|one| is_made_by(one, occupation));
    earlier.filter(|_| !class.by_birth)
}

/// Checks that the head of a household of the class can follow the occupation and stay in the
/// class.
fn check_class(class: &Class, occupation: &Id, society: &SocietySection) -> Result<(), FieldError> {
    let refuse = |message: String| Err(FieldError::new("id", message));
    let ways = ways_in(class, occupation);
    if ways.is_empty() {
        return refuse(format!(
            "no test of the class `{}` admits a head who follows `{occupation}`",
            class.id
        ));
    }
    if let Some(earlier) = outranks(class, occupation, society) {
        return refuse(format!(
            "following `{occupation}` is enough to put a household in the class `{}`, which \
             comes before `{}`",
            earlier.id, class.id
        ));
    }
    if !ways
        .iter()
        .any(|asked| is_open(class, asked, occupation, society))
    {
        return refuse(format!(
            "every head of the class `{}` holds a status that closes `{occupation}`",
            class.id
        ));
    }
    Ok(())
}

/// Whether any household whose head follows the occupation is in the class, or in one before it.
fn is_made_by(class: &Class, occupation: &Id) -> bool {
    class.statuses.is_empty()
        && class.tests.iter().any(|test| {
            test.occupations.contains(occupation)
                && test.statuses.is_empty()
                && test.tenure.is_none()
                && test.wealth.is_none()
        })
}

/// Whether a head of the class who holds one of the statuses `asked`, in each dimension that they
/// are of, can hold a status in every dimension that leaves the occupation open.
fn is_open(class: &Class, asked: &[Id], occupation: &Id, society: &SocietySection) -> bool {
    society.dimensions.iter().all(|dimension| {
        let statuses = || {
            let all = society.statuses.iter();
            all.filter(move |status| status.dimension == dimension.id)
        };
        // A test's statuses are among the class's, so they are the narrower of the two.
        let named = [asked, class.statuses.as_slice()]
            .into_iter()
            .find(|ids| statuses().any(|status| ids.contains(&status.id)));
        statuses()
            .filter(|status| named.is_none_or(|ids| ids.contains(&status.id)))
            .any(|status| status.opens(occupation))
    })
}
