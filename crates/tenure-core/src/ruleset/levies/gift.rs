//! Gifts and offerings (M47): transfers from households to actors, to other households or to the
//! outside world, for which nothing is owed in return, with the kind of gift, its occasion, the
//! classes that give it, its recipient and what the recipient does with it, and its amount.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Sections, share};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::actors::{ActorKind, Restriction, Revenue};
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::{at_least_one, is_false};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::society::Want;
use crate::ruleset::switch::SwitchCondition;

/// A kind of gift (M47): a transfer from a household to an actor, to other households or to the
/// outside world, for which nothing is owed in return.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Gift {
    /// Its identifier.
    pub id: Id,
    /// What is given.
    pub kind: GiftKind,
    /// When it is given. Absent, through the year, as the giver's ladder of wants (M28) spends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occasion: Option<GiftOccasion>,
    /// The classes (M27) of the households that give it, each given once. Absent, any; a gift at
    /// a rung of a ladder of wants is given by the classes whose ladders name it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<Id>,
    /// To whom it is given, and what the recipient does with it.
    pub recipient: GiftRecipient,
    /// How much is given.
    pub amount: GiftAmount,
}

impl Declared for Gift {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// What a gift gives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum GiftKind {
    /// An offering of a good, which the giver buys at a market (M17); a share of it is used up in
    /// the rite and the rest goes to the recipient.
    Offering {
        /// The good.
        good: Id,
        /// The share used up in the rite, in thousandths from 1 to 1000.
        used: Number<u32>,
    },
    /// Alms or a collection, in money.
    Alms {},
    /// A payment for a rite.
    Rite {
        /// The rite.
        rite: Rite,
    },
    /// An endowment: money, or a holding, that founds or adds to a restricted fund (M37) of the
    /// recipient with a purpose. One given from an estate's free part is a bequest.
    Endowment {
        /// What the fund pays for.
        purpose: EndowmentPurpose,
        /// How the fund is restricted.
        restriction: Restriction,
        /// Whether a holding (M40) may be given in place of money; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        holding: bool,
    },
    /// A benefaction, in which the giver pays for something of the recipient's.
    Benefaction {
        /// What the giver pays for.
        pays_for: Benefit,
    },
    /// A feast, in which goods are bought, eaten by the guests and given to them.
    Feast {
        /// The goods bought for it, at least one, each given once, none a flow good.
        goods: Vec<Id>,
        /// The status (M25) the feast confers on the giver. Absent, none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        status: Option<Id>,
    },
    /// A lasting gift of a good, which the recipient holds and never spends.
    Lasting {
        /// The good.
        good: Id,
    },
}

/// A rite paid for by a gift.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Rite {
    /// A funeral.
    Funeral,
    /// A memorial of the dead.
    Memorial,
}

/// What the restricted fund that an endowment founds pays for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum EndowmentPurpose {
    /// The pay of an office (M36) of the recipient, such as a chaplain's.
    Office {
        /// The office.
        office: Id,
    },
    /// The support of the recipient's institutional households (M34) of a kind.
    Institution {
        /// The kind of institutional household.
        institution: Id,
    },
    /// The building and upkeep of the recipient's works (M55) of a building type.
    Works {
        /// The building type.
        building_type: Id,
    },
    /// Spending on a mark of the calendar, such as a memorial each year.
    Mark {
        /// The mark.
        mark: Id,
    },
}

/// What the giver of a benefaction pays for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Benefit {
    /// A work (M55) of a building type, built for the recipient.
    Work {
        /// The building type.
        building_type: Id,
    },
    /// The recipient's event on a mark of the calendar, such as games or a procession.
    Mark {
        /// The mark.
        mark: Id,
    },
    /// A measure the recipient takes while a switch (M3) has some values, as one set by a
    /// trigger.
    Measure {
        /// The switch and its values.
        on: SwitchCondition,
    },
}

/// When a gift is given.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum GiftOccasion {
    /// On a mark of the calendar.
    Mark {
        /// The mark.
        mark: Id,
    },
    /// At a birth in the household.
    Birth {},
    /// At a marriage in the household.
    Marriage {},
    /// At the death of the household's head.
    Death {},
    /// When a member of the household takes an office (M36).
    Office {
        /// The office.
        office: Id,
    },
    /// On a vow, which households make at a yearly rate.
    Vow {
        /// The chance a year that a household makes the vow, in thousandths from 1 to 999.
        rate: Number<u32>,
    },
}

/// To whom a gift is given.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum GiftRecipient {
    /// The actor of a kind (M35) to which the household belongs by religion and residence.
    Body {
        /// The kind of actor.
        actor_kind: Id,
        /// What the actor does with the gift; absent for an endowment, which founds a fund of
        /// its own.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        into: Option<GiftUse>,
    },
    /// Kinds of actor, by shares of an estate's free part (M41).
    Shares {
        /// The shares, at least one, each of a different kind of actor, coming to 1000.
        shares: Vec<RecipientShare>,
    },
    /// The households of named classes, as the guests at a feast.
    Classes {
        /// The classes, at least one, each given once.
        classes: Vec<Id>,
    },
    /// The outside world, as a distant shrine is.
    Outside {},
}

/// A kind of actor's share of a gift.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RecipientShare {
    /// The kind of actor.
    pub actor_kind: Id,
    /// Its share, in thousandths from 1 to 1000.
    pub share: Number<u32>,
    /// What the actor does with its share; absent for an endowment, which founds a fund of its
    /// own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub into: Option<GiftUse>,
}

/// What an actor does with a gift it receives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum GiftUse {
    /// It pays the gift into a fund (M37) with a `gifts` revenue.
    Fund {
        /// The fund.
        fund: Id,
    },
    /// It feeds its institutional households (M34) of a kind with it.
    Institution {
        /// The kind of institutional household.
        institution: Id,
    },
    /// It divides the gift among the holders of its offices (M36), by their shares.
    Offices {
        /// The offices' shares, at least one, each of a different office, coming to 1000.
        offices: Vec<OfficeShare>,
    },
}

/// An office's share of a gift.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OfficeShare {
    /// The office.
    pub office: Id,
    /// Its share, in thousandths from 1 to 1000, divided among its holders.
    pub share: Number<u32>,
}

/// How much a gift gives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum GiftAmount {
    /// The money that the rung of the giver's ladder of wants (M28) that names the gift gives.
    Rung {},
    /// A share of the giver's income in the last year.
    Income {
        /// The share, in thousandths from 1 to 1000.
        share: Number<u32>,
    },
    /// The free part of the estate (M41) of a head who dies, divided by the recipient's shares.
    Estate {},
}

impl Gift {
    /// Whether it gives the free part of an estate.
    #[must_use]
    pub fn of_free_part(&self) -> bool {
        matches!(self.amount, GiftAmount::Estate {})
    }

    /// Whether it may be given by a household of the class `class`.
    #[must_use]
    pub fn given_by(&self, class: &Id) -> bool {
        self.classes.is_empty() || self.classes.contains(class)
    }

    /// Whether the kind of actor `kind` pays it, or its share of it, into the fund `fund`.
    #[must_use]
    pub fn paid_into(&self, kind: &Id, fund: &Id) -> bool {
        let into = |actor_kind: &Id, into: &Option<GiftUse>| {
            actor_kind == kind && matches!(into, Some(GiftUse::Fund { fund: id }) if id == fund)
        };
        match &self.recipient {
            GiftRecipient::Body {
                actor_kind,
                into: to,
            } => into(actor_kind, to),
            GiftRecipient::Shares { shares } => shares
                .iter()
                .any(|share| into(&share.actor_kind, &share.into)),
            GiftRecipient::Classes { .. } | GiftRecipient::Outside {} => false,
        }
    }

    /// Whether it is given to households or the outside world rather than to an actor.
    #[must_use]
    pub fn to_households_or_outside(&self) -> bool {
        matches!(
            self.recipient,
            GiftRecipient::Classes { .. } | GiftRecipient::Outside {}
        )
    }
}

/// Checks a gift, in the order of its fields, against the gifts declared before it, `earlier`.
pub(super) fn check_gift(
    gift: &Gift,
    earlier: &[&Gift],
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    check_kind(&gift.kind, sections).map_err(|error| error.within("kind"))?;
    if let Some(occasion) = &gift.occasion {
        check_occasion(occasion, sections).map_err(|error| error.within("occasion"))?;
    }
    check_unique(&gift.classes, "classes")?;
    for (at, class) in gift.classes.iter().enumerate() {
        sections.society.class(class, &format!("classes[{at}]"))?;
    }
    if !gift.classes.is_empty() && matches!(gift.amount, GiftAmount::Rung {}) {
        return Err(FieldError::new(
            "classes",
            "the gift is given at rungs of ladders of wants, so the classes whose ladders name it \
             give it",
        ));
    }
    check_recipient(gift, sections).map_err(|error| error.within("recipient"))?;
    if let GiftKind::Endowment { purpose, .. } = &gift.kind {
        for kind in recipients(gift, sections)? {
            check_purpose(purpose, kind, sections).map_err(|error| error.within("kind.purpose"))?;
        }
    }
    check_amount(gift, earlier, sections).map_err(|error| error.within("amount"))
}

/// Checks what a gift gives: a good that may be held, a share used from 1 to 1000, a term of
/// restriction of at least 1 year, a declared mark, a switch condition that checks, a feast's
/// goods, at least one, each given once and that may be held, and a declared status.
fn check_kind(kind: &GiftKind, sections: &Sections<'_>) -> Result<(), FieldError> {
    match kind {
        GiftKind::Offering { good, used } => {
            check_good(good, sections, "good")?;
            share(used, 1000, "a share", "used")?;
        }
        GiftKind::Alms {} | GiftKind::Rite { .. } => {}
        GiftKind::Endowment {
            purpose,
            restriction,
            ..
        } => {
            if let EndowmentPurpose::Mark { mark } = purpose {
                check_mark(mark, sections, "purpose.mark")?;
            }
            if let Restriction::Term { years, .. } = restriction {
                at_least_one(years, "a number of years")
                    .map_err(|error| error.within("restriction.years"))?;
            }
        }
        GiftKind::Benefaction { pays_for } => match pays_for {
            Benefit::Work { .. } => {}
            Benefit::Mark { mark } => check_mark(mark, sections, "pays_for.mark")?,
            Benefit::Measure { on } => on
                .check(sections.terms.switches)
                .map_err(|error| error.within("pays_for.on"))?,
        },
        GiftKind::Feast { goods, status } => {
            if goods.is_empty() {
                return Err(FieldError::new("goods", "the feast buys no goods"));
            }
            check_unique(goods, "goods")?;
            for (at, good) in goods.iter().enumerate() {
                check_good(good, sections, &format!("goods[{at}]"))?;
            }
            if let Some(status) = status {
                sections.society.status(status, "status")?;
            }
        }
        GiftKind::Lasting { good } => check_good(good, sections, "good")?,
    }
    Ok(())
}

/// Checks that `good` is a declared good that is neither a flow good nor the money good.
fn check_good(good: &Id, sections: &Sections<'_>, field: &str) -> Result<(), FieldError> {
    if sections.terms.goods.good(good, field)?.is_flow() {
        return Err(FieldError::new(
            field,
            format!("`{good}` is a flow good, which is used where it is drawn"),
        ));
    }
    if sections
        .terms
        .money
        .money_good
        .as_ref()
        .is_some_and(|money| money.good == *good)
    {
        return Err(FieldError::new(
            field,
            format!("`{good}` is the money good, which alms give"),
        ));
    }
    Ok(())
}

/// Checks that `mark` is a declared mark of the calendar.
fn check_mark(mark: &Id, sections: &Sections<'_>, field: &str) -> Result<(), FieldError> {
    if sections.terms.calendar.marks.get(mark.as_str()).is_none() {
        return Err(FieldError::new(field, format!("there is no mark `{mark}`")));
    }
    Ok(())
}

/// Checks a gift's occasion: a declared mark, a declared office, or a vow's rate from 1 to 999.
fn check_occasion(occasion: &GiftOccasion, sections: &Sections<'_>) -> Result<(), FieldError> {
    match occasion {
        GiftOccasion::Mark { mark } => check_mark(mark, sections, "mark"),
        GiftOccasion::Office { office } => sections.actors.office(office, "office").map(|_| ()),
        GiftOccasion::Vow { rate } => share(rate, 999, "a rate", "rate"),
        GiftOccasion::Birth {} | GiftOccasion::Marriage {} | GiftOccasion::Death {} => Ok(()),
    }
}

/// Checks a gift's recipient: a feast is given to the households of declared classes, and only
/// a feast is; only offerings, alms and payments for rites go to the outside world; only an
/// estate's free part is divided by shares, which are of declared kinds of actor, each given
/// once, from 1 to 1000 and coming to 1000; and each kind of actor does with the gift what
/// [`check_use`] allows.
fn check_recipient(gift: &Gift, sections: &Sections<'_>) -> Result<(), FieldError> {
    let feast = matches!(gift.kind, GiftKind::Feast { .. });
    match &gift.recipient {
        GiftRecipient::Classes { classes } => {
            if !feast {
                return Err(FieldError::new(
                    "kind",
                    "only a feast is given to households of named classes, as its guests",
                ));
            }
            if classes.is_empty() {
                return Err(FieldError::new("classes", "it gives no class"));
            }
            check_unique(classes, "classes")?;
            for (at, class) in classes.iter().enumerate() {
                sections.society.class(class, &format!("classes[{at}]"))?;
            }
            return Ok(());
        }
        _ if feast => {
            return Err(FieldError::new(
                "kind",
                "a feast is given to its guests, the households of named classes",
            ));
        }
        GiftRecipient::Outside {} => {
            if !matches!(
                gift.kind,
                GiftKind::Offering { .. } | GiftKind::Alms {} | GiftKind::Rite { .. }
            ) {
                return Err(FieldError::new(
                    "kind",
                    "only offerings, alms and payments for rites go to the outside world",
                ));
            }
        }
        GiftRecipient::Body { actor_kind, into } => {
            let kind = sections.actors.actor_kind(actor_kind, "actor_kind")?;
            check_use(gift, kind, into.as_ref(), sections)?;
        }
        GiftRecipient::Shares { shares } => {
            if !gift.of_free_part() {
                return Err(FieldError::new(
                    "kind",
                    "only the free part of an estate is divided by shares among kinds of actor",
                ));
            }
            if shares.is_empty() {
                return Err(FieldError::new("shares", "it gives no share"));
            }
            let mut total = 0;
            for (at, given) in shares.iter().enumerate() {
                let within = |error: FieldError| error.within(&format!("shares[{at}]"));
                let kind = sections
                    .actors
                    .actor_kind(&given.actor_kind, "actor_kind")
                    .map_err(within)?;
                if shares[..at]
                    .iter()
                    .any(|other| other.actor_kind == given.actor_kind)
                {
                    return Err(within(FieldError::new(
                        "actor_kind",
                        format!("`{}` is already given a share", given.actor_kind),
                    )));
                }
                share(&given.share, 1000, "a share", "share").map_err(within)?;
                total += given.share.get();
                check_use(gift, kind, given.into.as_ref(), sections).map_err(within)?;
            }
            if total != 1000 {
                return Err(FieldError::new(
                    "shares",
                    format!("the shares come to {total} thousandths, and they divide the whole"),
                ));
            }
        }
    }
    Ok(())
}

/// Checks what the kind of actor `kind` does with a gift, `into`: nothing, for an endowment,
/// which founds a fund of its own; otherwise a fund of the kind with a `gifts` revenue, a kind of
/// institutional household that the kind keeps, or the kind's offices, at least one, each given
/// once, by shares from 1 to 1000 that come to 1000. A lasting gift is paid into a fund.
fn check_use(
    gift: &Gift,
    kind: &ActorKind,
    into: Option<&GiftUse>,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let endowment = matches!(gift.kind, GiftKind::Endowment { .. });
    let Some(into) = into else {
        if endowment {
            return Ok(());
        }
        return Err(FieldError::new(
            "into",
            "nothing says what the recipient does with the gift",
        ));
    };
    let within = |error: FieldError| error.within("into");
    if endowment {
        return Err(within(FieldError::new(
            "",
            "an endowment founds or adds to a restricted fund of its own, so it names no use",
        )));
    }
    if matches!(gift.kind, GiftKind::Lasting { .. }) && !matches!(into, GiftUse::Fund { .. }) {
        return Err(within(FieldError::new(
            "kind",
            "a lasting gift is held and never spent, so it is paid into a fund",
        )));
    }
    match into {
        GiftUse::Fund { fund } => {
            let Some(found) = kind.funds.get(fund.as_str()) else {
                return Err(within(FieldError::new(
                    "fund",
                    format!("`{}` has no fund `{fund}`", kind.id),
                )));
            };
            if !found.revenues.contains(&Revenue::Gifts {}) {
                return Err(within(FieldError::new(
                    "fund",
                    format!("`{fund}` has no `gifts` revenue, so no gift is paid into it"),
                )));
            }
        }
        GiftUse::Institution { institution } => {
            check_kept(institution, kind, sections, "institution").map_err(within)?;
        }
        GiftUse::Offices { offices } => {
            if offices.is_empty() {
                return Err(within(FieldError::new("offices", "it gives no office")));
            }
            let mut total = 0;
            for (at, given) in offices.iter().enumerate() {
                let within = |error: FieldError| within(error.within(&format!("offices[{at}]")));
                check_office(&given.office, kind, "office").map_err(within)?;
                if offices[..at]
                    .iter()
                    .any(|other| other.office == given.office)
                {
                    return Err(within(FieldError::new(
                        "office",
                        format!("`{}` is already given a share", given.office),
                    )));
                }
                share(&given.share, 1000, "a share", "share").map_err(within)?;
                total += given.share.get();
            }
            if total != 1000 {
                return Err(within(FieldError::new(
                    "offices",
                    format!("the shares come to {total} thousandths, and they divide the whole"),
                )));
            }
        }
    }
    Ok(())
}

/// Checks that the kind of actor `kind` has the office `office`.
fn check_office(office: &Id, kind: &ActorKind, field: &str) -> Result<(), FieldError> {
    if kind.offices.get(office.as_str()).is_none() {
        return Err(FieldError::new(
            field,
            format!("`{}` has no office `{office}`", kind.id),
        ));
    }
    Ok(())
}

/// Checks that the kind of institutional household `institution` is declared and kept by the
/// kind of actor `kind`.
fn check_kept(
    institution: &Id,
    kind: &ActorKind,
    sections: &Sections<'_>,
    field: &str,
) -> Result<(), FieldError> {
    let declared = sections.work.institution_kind(institution, field)?;
    if declared.keeper.as_ref() != Some(&kind.id) {
        return Err(FieldError::new(
            field,
            format!("`{institution}` is not kept by `{}`", kind.id),
        ));
    }
    Ok(())
}

/// The kinds of actor that receive a gift whose recipient has been checked.
fn recipients<'a>(gift: &Gift, sections: &Sections<'a>) -> Result<Vec<&'a ActorKind>, FieldError> {
    match &gift.recipient {
        GiftRecipient::Body { actor_kind, .. } => {
            Ok(vec![sections.actors.actor_kind(actor_kind, "")?])
        }
        GiftRecipient::Shares { shares } => shares
            .iter()
            .map(|share| sections.actors.actor_kind(&share.actor_kind, ""))
            .collect(),
        GiftRecipient::Classes { .. } | GiftRecipient::Outside {} => Ok(Vec::new()),
    }
}

/// Checks the purpose of an endowment to the kind of actor `kind`: an office of the kind, or a
/// kind of institutional household the kind keeps.
fn check_purpose(
    purpose: &EndowmentPurpose,
    kind: &ActorKind,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    match purpose {
        EndowmentPurpose::Office { office } => check_office(office, kind, "office"),
        EndowmentPurpose::Institution { institution } => {
            check_kept(institution, kind, sections, "institution")
        }
        EndowmentPurpose::Works { .. } | EndowmentPurpose::Mark { .. } => Ok(()),
    }
}

/// Checks a gift's amount: one at a rung is named by a rung of a ladder of wants and is not
/// given at death; a share of income is from 1 to 1000; and the free part of an estate is given
/// at death, by some household whose rule of succession leaves a free part, and by no class
/// whose free part an earlier gift gives.
fn check_amount(gift: &Gift, earlier: &[&Gift], sections: &Sections<'_>) -> Result<(), FieldError> {
    let at_death = matches!(gift.occasion, Some(GiftOccasion::Death {}));
    match &gift.amount {
        GiftAmount::Rung {} => {
            if at_death {
                return Err(FieldError::new(
                    "kind",
                    "a ladder of wants is the spending of the living, and the gift is given at \
                     death",
                ));
            }
            let named = sections.society.ladders().any(|ladder| {
                ladder
                    .rungs
                    .iter()
                    .any(|rung| matches!(&rung.want, Want::Gift { gift: id, .. } if *id == gift.id))
            });
            if !named {
                return Err(FieldError::new(
                    "kind",
                    "no rung of a ladder of wants gives the gift",
                ));
            }
        }
        GiftAmount::Income { share: given } => share(given, 1000, "a share", "share")?,
        GiftAmount::Estate {} => {
            if !at_death {
                return Err(FieldError::new(
                    "kind",
                    "the free part of an estate is given at the head's death, and the gift is not",
                ));
            }
            let holdings = sections.holdings;
            let leaves = holdings.succession.iter().enumerate().any(|(at, rule)| {
                rule.free.is_some()
                    && sections.society.classes.iter().any(|class| {
                        gift.given_by(&class.id)
                            && holdings.reaches(at, &class.id, sections.society)
                    })
            });
            if !leaves {
                return Err(FieldError::new(
                    "kind",
                    "no rule of succession that applies to the givers leaves a free part",
                ));
            }
            let overlaps = |other: &&&Gift| {
                other.of_free_part()
                    && (gift.classes.is_empty()
                        || other.classes.is_empty()
                        || gift
                            .classes
                            .iter()
                            .any(|class| other.classes.contains(class)))
            };
            if let Some(other) = earlier.iter().find(overlaps) {
                return Err(FieldError::new(
                    "kind",
                    format!(
                        "the free part of an estate of some household of the gift's classes \
                         already goes by `{}`",
                        other.id
                    ),
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
