//! How the heads of a class's households divide among occupations.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Declarations, Declared, FieldError, Id, Mechanisms, Number};
use crate::ruleset::goods::at_least_one;
use crate::ruleset::society::{Access, Class, SocietySection};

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

/// Checks that the head of a household of the class can follow the occupation and stay in the
/// class.
fn check_class(class: &Class, occupation: &Id, society: &SocietySection) -> Result<(), FieldError> {
    let refuse = |message: String| Err(FieldError::new("id", message));
    // For each way into the class that admits the occupation, the statuses it asks for.
    let ways: Vec<&[Id]> = if class.by_birth {
        vec![&[][..]]
    } else {
        let tests = class.tests.iter().filter(|test| {
            !test.idle && (test.occupations.is_empty() || test.occupations.contains(occupation))
        });
        tests.map(|test| test.statuses.as_slice()).collect()
    };
    if ways.is_empty() {
        return refuse(format!(
            "no test of the class `{}` admits a head who follows `{occupation}`",
            class.id
        ));
    }
    if !class.by_birth {
        let mut earlier = society.classes.iter().take_while(|one| one.id != class.id);
        if let Some(earlier) = earlier.find(|one| is_made_by(one, occupation)) {
            return refuse(format!(
                "following `{occupation}` is enough to put a household in the class `{}`, which \
                 comes before `{}`",
                earlier.id, class.id
            ));
        }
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
            .any(|status| match &status.occupations {
                None => true,
                Some(Access::Open(ids)) => ids.contains(occupation),
                Some(Access::Closed(ids)) => !ids.contains(occupation),
            })
    })
}
