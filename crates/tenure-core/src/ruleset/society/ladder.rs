//! Ladders of wants (mechanism M28): the ordered rungs on which a household of a class, or of a
//! grade of one, spends as far as its money goes, lowest first, giving up the highest first when
//! its income falls or prices rise. `docs/specs/ruleset.md` specifies the encoding.
//!
//! A rung that buys or prepares a status transition names it, so a transition prompted by a
//! purchase or an asset, or a competition that weighs the prepared, is refused unless a rung
//! names it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Asset, Class, Prompt, SocietySection, Transition, at_least_one};
use crate::document::Id;
use crate::fixed::{Money, Quantity};
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::positive_quantity;
use crate::ruleset::mechanisms::{Declarations, Declared};
use crate::ruleset::number::Number;
use crate::ruleset::obligation::TermsContext;
use crate::ruleset::switch::at_most;

/// The rungs on which a household spends, lowest first, and the rules for the ladder as a whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ladder {
    /// The rungs, at least one, lowest first.
    pub rungs: Declarations<Rung>,
    /// The rung up to which consumption is protected before rent, dues and levies are paid.
    /// Absent, none is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protected: Option<Id>,
    /// The rung at which the household offers no more day labour (M32). Absent, it never stops.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withhold: Option<Id>,
    /// The mark on which stated durables are written off and bought again. Absent, none are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub renewal: Option<Renewal>,
    /// What the household does with money beyond the top rung; held if absent.
    #[serde(default, skip_serializing_if = "Surplus::is_hold")]
    pub surplus: Surplus,
}

/// A rung of a ladder of wants.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rung {
    /// The rung's identifier, unique in its ladder.
    pub id: Id,
    /// What the household spends on at the rung.
    pub want: Want,
    /// The marks (M1) on which the rung applies, each given once. Absent, it always applies.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<Id>,
    /// The statuses and grades that must meet the rung before any other, such as the attendants
    /// and arms a rank prescribes, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub obligatory: Vec<Obliged>,
    /// The transitions prompted by a competition that the rung prepares for, such as schooling,
    /// each given once; an entrant whose household has reached the rung has the competition's
    /// weight for the prepared.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prepares: Vec<Id>,
}

impl Declared for Rung {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// What a household spends on at a rung, so that the money reaches an establishment, a
/// household, an actor or the outside world.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Want {
    /// A quantity of a need (M11) for each adult-male equivalent a day.
    Need {
        /// The need.
        need: Id,
        /// The quantity, in thousandths of a unit of the need, at least 1.
        quantity: Number<Quantity>,
        /// The share of the period's spending money the household gives the need before it
        /// takes a cheaper member, in thousandths, from 1 to 1000; 1000 if absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        share: Option<Number<u32>>,
    },
    /// A quantity of a good or a flow good in a year.
    Good {
        /// The good.
        good: Id,
        /// The quantity a year, in thousandths of its SI unit or in items, at least 1.
        quantity: Number<Quantity>,
    },
    /// A step of dwelling: one of the dwellings the class seeks.
    Dwelling {
        /// The building type.
        building_type: Id,
        /// The share of it, a declared dwelling share.
        share: Id,
    },
    /// A dependant kept, one of the class's dependants.
    Dependant {
        /// The term of hire (M31) they are kept by. Given if and only if there is no bond.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        hire: Option<Id>,
        /// The bond (M26) they are kept by. Given if and only if there is no term of hire.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bond: Option<Id>,
    },
    /// An asset of a kind, toward which the rung puts a sum a year.
    Asset {
        /// The kind of asset.
        asset: Asset,
        /// The money a year, in base units of the money of account, at least 1.
        amount: Number<Money>,
        /// The transitions prompted by acquiring an asset of the kind that acquiring one at the
        /// rung prompts, each given once.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        transitions: Vec<Id>,
    },
    /// The payment that buys a status transition prompted by a purchase, such as a rank or a
    /// freedom.
    Purchase {
        /// The transition.
        transition: Id,
    },
    /// The premium paid to put a member to a term of hire (M31), such as an apprenticeship.
    Premium {
        /// The term of hire, whose premium is paid.
        hire: Id,
    },
    /// A gift (M47).
    Gift {
        /// The kind of gift.
        gift: Id,
        /// The money a year, in base units of the money of account, at least 1.
        amount: Number<Money>,
    },
    /// Dues to a body (M35).
    Dues {
        /// The kind of actor of the body.
        actor: Id,
        /// The money a year, in base units of the money of account, at least 1.
        amount: Number<Money>,
    },
    /// The payment the household makes to a bride's household at a son's marriage, which the
    /// rule of succession (M41) for its estate gives.
    Marriage {},
}

/// Those who must meet a rung before any other.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Obliged {
    /// Households whose head holds a status.
    Status {
        /// The status.
        status: Id,
    },
    /// Households of a grade of the class.
    Grade {
        /// The grade.
        grade: Id,
    },
}

/// The mark on which stated durables are written off and bought again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Renewal {
    /// The mark (M1).
    pub mark: Id,
    /// The rungs of goods that are renewed, at least one, each given once.
    pub rungs: Vec<Id>,
}

/// What a household does with money beyond the top rung of its ladder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Surplus {
    /// It holds it.
    #[default]
    Hold,
    /// It lends it (M48).
    Lend,
}

impl Surplus {
    fn is_hold(&self) -> bool {
        *self == Self::Hold
    }
}

impl Class {
    /// Whether a household of this class can fall back to the class ladder.
    pub(in crate::ruleset) fn needs_class_ladder(&self) -> bool {
        !self
            .grades
            .iter()
            .last()
            .is_some_and(|last| last.by.is_none())
            || self.grades.iter().any(|grade| grade.ladder.is_none())
    }
}

impl SocietySection {
    /// Every ladder of wants: each class's, then those of its grades.
    pub fn ladders(&self) -> impl Iterator<Item = &Ladder> {
        self.classes.iter().flat_map(|class| {
            class.ladder.iter().chain(
                class
                    .grades
                    .iter()
                    .filter_map(|grade| grade.ladder.as_ref()),
            )
        })
    }

    /// Checks the ladders of the class `class` and its grades, after the transitions: every
    /// household of the class has one.
    pub(super) fn check_ladders(
        &self,
        class: &Class,
        context: &TermsContext<'_>,
    ) -> Result<(), FieldError> {
        if let Some(ladder) = &class.ladder {
            self.check_ladder(class, ladder, context)
                .map_err(|error| error.within("ladder"))?;
        }
        for grade in &class.grades {
            if let Some(ladder) = &grade.ladder {
                self.check_ladder(class, ladder, context)
                    .map_err(|error| error.within(&format!("grades[{}].ladder", grade.id)))?;
            }
        }
        if class.ladder.is_none() && class.needs_class_ladder() {
            return Err(FieldError::new(
                "ladder",
                "the class has no ladder of wants, and not every household of it is in a grade \
                 that has one",
            ));
        }
        Ok(())
    }

    fn check_ladder(
        &self,
        class: &Class,
        ladder: &Ladder,
        context: &TermsContext<'_>,
    ) -> Result<(), FieldError> {
        if ladder.rungs.is_empty() {
            return Err(FieldError::new("rungs", "the ladder has no rung"));
        }
        let rungs: Vec<&Rung> = ladder.rungs.iter().collect();
        for (at, rung) in rungs.iter().enumerate() {
            self.check_rung(class, rung, &rungs[..at], context)
                .map_err(|error| error.within(&format!("rungs[{}]", rung.id)))?;
        }
        for (field, rung) in [
            ("protected", &ladder.protected),
            ("withhold", &ladder.withhold),
        ] {
            if let Some(rung) = rung {
                declared_rung(ladder, rung, field)?;
            }
        }
        if let Some(renewal) = &ladder.renewal {
            check_renewal(ladder, renewal, context).map_err(|error| error.within("renewal"))?;
        }
        Ok(())
    }

    /// Checks the rung `rung` of a ladder of the class `class`, below which are `lower`.
    fn check_rung(
        &self,
        class: &Class,
        rung: &Rung,
        lower: &[&Rung],
        context: &TermsContext<'_>,
    ) -> Result<(), FieldError> {
        self.check_want(class, &rung.want, context)
            .map_err(|error| error.within("want"))?;
        if lower.iter().any(|lower| repeats(&lower.want, &rung.want)) {
            return Err(FieldError::new(
                "want",
                "a lower rung of the ladder already spends on it",
            ));
        }
        check_unique(&rung.marks, "marks")?;
        for (at, mark) in rung.marks.iter().enumerate() {
            if context.calendar.marks.get(mark.as_str()).is_none() {
                return Err(FieldError::new(
                    format!("marks[{at}]"),
                    format!("there is no mark `{mark}`"),
                ));
            }
        }
        for (at, obliged) in rung.obligatory.iter().enumerate() {
            let field = format!("obligatory[{at}]");
            if rung.obligatory[..at].contains(obliged) {
                return Err(FieldError::new(field, "it is given twice"));
            }
            match obliged {
                Obliged::Status { status } => {
                    self.status_within(class, status, &format!("{field}.status"))?;
                }
                Obliged::Grade { grade } => {
                    if class.grades.get(grade.as_str()).is_none() {
                        return Err(FieldError::new(
                            format!("{field}.grade"),
                            format!("the class has no grade `{grade}`"),
                        ));
                    }
                }
            }
        }
        check_unique(&rung.prepares, "prepares")?;
        for (at, id) in rung.prepares.iter().enumerate() {
            let field = format!("prepares[{at}]");
            let transition = self.transition(id, &field)?;
            if !matches!(
                transition.prompt,
                Prompt::Competition {
                    prepared: Some(_),
                    ..
                }
            ) {
                return Err(FieldError::new(
                    field,
                    format!("`{id}` is not a competition with a weight for the prepared"),
                ));
            }
        }
        Ok(())
    }

    fn check_want(
        &self,
        class: &Class,
        want: &Want,
        context: &TermsContext<'_>,
    ) -> Result<(), FieldError> {
        match want {
            Want::Need {
                need,
                quantity,
                share,
            } => {
                if context.goods.needs.get(need.as_str()).is_none() {
                    return Err(FieldError::new(
                        "need",
                        format!("there is no need `{need}`"),
                    ));
                }
                positive_quantity(quantity, "a quantity")
                    .map_err(|error| error.within("quantity"))?;
                if let Some(share) = share {
                    at_least_one(share, "a share").map_err(|error| error.within("share"))?;
                    at_most(share, 1000, "a share in thousandths")
                        .map_err(|error| error.within("share"))?;
                }
            }
            Want::Good { good, quantity } => {
                context.goods.good(good, "good")?;
                positive_quantity(quantity, "a quantity")
                    .map_err(|error| error.within("quantity"))?;
            }
            Want::Dwelling {
                building_type,
                share,
            } => {
                let Some(dwelling) = class
                    .dwellings
                    .iter()
                    .find(|dwelling| dwelling.is(building_type, share))
                else {
                    return Err(FieldError::new(
                        "",
                        format!(
                            "the class does not seek the share `{share}` of a `{building_type}`"
                        ),
                    ));
                };
                if dwelling.by_grant {
                    return Err(FieldError::new(
                        "",
                        format!(
                            "the share `{share}` of a `{building_type}` is had only by grant, so \
                             no money reaches it"
                        ),
                    ));
                }
            }
            Want::Dependant { hire, bond } => {
                if hire.is_some() == bond.is_some() {
                    return Err(FieldError::new(
                        "",
                        "a dependant is kept by a term of hire or by a bond, and not both",
                    ));
                }
                if !class
                    .dependants
                    .iter()
                    .any(|dependant| dependant.hire == *hire && dependant.bond == *bond)
                {
                    return Err(FieldError::new(
                        if hire.is_some() { "hire" } else { "bond" },
                        "the class keeps no such dependant",
                    ));
                }
            }
            Want::Asset {
                asset,
                amount,
                transitions,
            } => {
                positive_amount(amount)?;
                check_unique(transitions, "transitions")?;
                for (at, id) in transitions.iter().enumerate() {
                    let field = format!("transitions[{at}]");
                    let transition = self.transition(id, &field)?;
                    if !matches!(&transition.prompt, Prompt::Asset { asset: kind, .. } if kind == asset)
                    {
                        return Err(FieldError::new(
                            field,
                            format!("`{id}` is not prompted by acquiring an asset of the kind"),
                        ));
                    }
                }
            }
            Want::Purchase { transition: id } => {
                let transition = self.transition(id, "transition")?;
                if transition.prompt != (Prompt::Purchase {}) {
                    return Err(FieldError::new(
                        "transition",
                        format!("`{id}` is not prompted by a purchase"),
                    ));
                }
                self.status_within(class, &transition.from, "transition")
                    .map_err(|_| {
                        FieldError::new(
                            "transition",
                            format!(
                                "`{id}` is from `{}`, which no household of the class holds",
                                transition.from
                            ),
                        )
                    })?;
            }
            Want::Gift { amount, .. } | Want::Dues { amount, .. } => positive_amount(amount)?,
            Want::Premium { .. } | Want::Marriage {} => {}
        }
        Ok(())
    }

    /// Checks that a rung names the transition `transition` where it needs one: a purchase, an
    /// asset, or a competition that weighs the prepared.
    pub(super) fn check_named(&self, transition: &Transition) -> Result<(), FieldError> {
        let rungs = || self.ladders().flat_map(|ladder| ladder.rungs.iter());
        let id = &transition.id;
        match &transition.prompt {
            Prompt::Purchase {}
                if !rungs().any(|rung| {
                    matches!(&rung.want, Want::Purchase { transition } if transition == id)
                }) =>
            {
                Err(FieldError::new(
                    "prompt",
                    "no rung of a ladder of wants purchases the transition",
                ))
            }
            Prompt::Asset { .. }
                if !rungs().any(|rung| {
                    matches!(&rung.want, Want::Asset { transitions, .. } if transitions.contains(id))
                }) =>
            {
                Err(FieldError::new(
                    "prompt",
                    "no asset rung of a ladder of wants names the transition",
                ))
            }
            Prompt::Competition {
                prepared: Some(_), ..
            } if !rungs().any(|rung| rung.prepares.contains(id)) => Err(FieldError::new(
                "prompt.prepared",
                "no rung of a ladder of wants prepares for the competition",
            )),
            _ => Ok(()),
        }
    }
}

/// Whether two rungs spend on the same thing: the same dwelling, dependant, transition or term
/// of hire, or the payment at a marriage. A need, a good, an asset, a gift or dues may be given at
/// more than one rung.
fn repeats(lower: &Want, want: &Want) -> bool {
    matches!(
        (lower, want),
        (Want::Dwelling { .. }, Want::Dwelling { .. })
            | (Want::Dependant { .. }, Want::Dependant { .. })
            | (Want::Purchase { .. }, Want::Purchase { .. })
            | (Want::Premium { .. }, Want::Premium { .. })
            | (Want::Marriage {}, Want::Marriage {})
    ) && lower == want
}

fn positive_amount(amount: &Number<Money>) -> Result<(), FieldError> {
    if amount.get().0 < 1 {
        return Err(FieldError::new("amount", "an amount is at least 1"));
    }
    Ok(())
}

/// The rung `id` of the ladder `ladder`, or an error in the field `field`.
fn declared_rung<'a>(ladder: &'a Ladder, id: &Id, field: &str) -> Result<&'a Rung, FieldError> {
    ladder
        .rungs
        .get(id.as_str())
        .ok_or_else(|| FieldError::new(field, format!("the ladder has no rung `{id}`")))
}

fn check_renewal(
    ladder: &Ladder,
    renewal: &Renewal,
    context: &TermsContext<'_>,
) -> Result<(), FieldError> {
    if context.calendar.marks.get(renewal.mark.as_str()).is_none() {
        return Err(FieldError::new(
            "mark",
            format!("there is no mark `{}`", renewal.mark),
        ));
    }
    if renewal.rungs.is_empty() {
        return Err(FieldError::new("rungs", "it names no rung"));
    }
    check_unique(&renewal.rungs, "rungs")?;
    for (at, id) in renewal.rungs.iter().enumerate() {
        let field = format!("rungs[{at}]");
        let rung = declared_rung(ladder, id, &field)?;
        let Want::Good { good, .. } = &rung.want else {
            return Err(FieldError::new(
                field,
                format!("`{id}` is not a rung of a good, so there is nothing to renew"),
            ));
        };
        if context.goods.good(good, &field)?.is_flow() {
            return Err(FieldError::new(
                field,
                format!("`{good}` is a flow good, which is used the day it is taken"),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
