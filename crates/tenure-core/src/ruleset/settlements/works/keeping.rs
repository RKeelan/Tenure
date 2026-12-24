//! Who keeps and builds the works of a kind (M55): the keeper, who pays the upkeep; the sources
//! of labour, in order, and of goods; and who, besides a fund's surplus rule and a benefaction,
//! starts a work.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::super::Sections;
use super::{WorkForm, WorkKind};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::actors::Restriction;
use crate::ruleset::levies::{
    CompulsionDirection, EndowmentPurpose, GiftKind, GiftRecipient, LevyBase, LevyEvent, TollPoint,
};
use crate::ruleset::obligation::{Denomination, ObligationTerms};
use crate::ruleset::switch::SwitchCondition;
use crate::ruleset::work::{LabourUse, Period};

/// Who keeps the works of a kind, paying their upkeep.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Keeper {
    /// A fund (M37) of an actor.
    Fund {
        /// The kind of actor.
        actor_kind: Id,
        /// The fund, which the kind of actor declares.
        fund: Id,
        /// The fund that keeps the works in a settlement with no actor of the kind. Absent, no one
        /// keeps them there.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        otherwise: Option<KeeperFund>,
    },
    /// A restricted fund of an actor, which an endowment (M47) restricted to works of the kind
    /// founds during a run.
    Restricted {
        /// The kind of actor.
        actor_kind: Id,
    },
    /// A toll granted for the purpose: a levy (M42) on goods passing works of the kind.
    Toll {
        /// The levy.
        levy: Id,
    },
    /// Those the work serves or fronts, by an apportioned levy (M42).
    Levy {
        /// The levy, which is apportioned.
        levy: Id,
    },
    /// Those the work serves or fronts, by labour owed on the same key (M33).
    Labour {
        /// The labour obligation, which is used on the upkeep of works of the kind.
        obligation: Id,
    },
    /// Each holder, for the stretch of the work along the holder's own land.
    Frontage {},
    /// The holder or tenant of the work, as its tenure names.
    Holder {},
    /// No one.
    None {},
}

/// The fund that keeps works where there is no actor of the kind that keeps them elsewhere.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KeeperFund {
    /// The kind of actor, other than the one it stands in for.
    pub actor_kind: Id,
    /// The fund, which the kind of actor declares.
    pub fund: Id,
}

impl Keeper {
    /// The kinds of actor whose funds keep the works, if funds do.
    fn actor_kinds(&self) -> impl Iterator<Item = &Id> {
        let (first, otherwise) = match self {
            Self::Fund {
                actor_kind,
                otherwise,
                ..
            } => (Some(actor_kind), otherwise.as_ref()),
            Self::Restricted { actor_kind } => (Some(actor_kind), None),
            _ => (None, None),
        };
        first
            .into_iter()
            .chain(otherwise.map(|other| &other.actor_kind))
    }

    /// Whether the fund `of` of the kind of actor `kind` keeps the works in some settlement.
    pub(in crate::ruleset::settlements) fn is_fund(&self, kind: &Id, of: &Id) -> bool {
        match self {
            Self::Fund {
                actor_kind,
                fund,
                otherwise,
            } => {
                (actor_kind, fund) == (kind, of)
                    || otherwise
                        .as_ref()
                        .is_some_and(|other| (&other.actor_kind, &other.fund) == (kind, of))
            }
            _ => false,
        }
    }
}

/// A source of the labour that builds and keeps the works of a kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LabourSupply {
    /// Members of the keeper's institutional household (M34).
    Institution {},
    /// Labour owed (M33) and used on works of the kind, fed or not as the obligation gives.
    Owed {},
    /// Hire by the day or by the job (M31).
    Hire {},
    /// A job let to a contractor, a builder's establishment, which supplies the goods and labour
    /// for a price.
    Contract {
        /// The kind of establishment (M30).
        establishment_kind: Id,
    },
    /// Hire of the hungry, as relief, while a switch (M3) has some values.
    Hungry {
        /// The switch and its values.
        when: SwitchCondition,
    },
}

/// A source of the goods that build and keep the works of a kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum GoodsSupply {
    /// The keeper's own stock, for a keeper that is a fund or the holder.
    Stock {},
    /// Purchase at a market (M17).
    Purchase {},
    /// A compulsory purchase (M43).
    Compulsion {
        /// The compulsory purchase, of a good the works take.
        compulsion: Id,
    },
    /// A levy (M42) in kind, not stated in money.
    Levy {
        /// The levy.
        levy: Id,
    },
    /// A call in kind, as a remittance (M45) neither stated in money nor owed wholly in labour.
    Remittance {
        /// The remittance.
        remittance: Id,
    },
}

/// Who starts a work of a kind, besides the building step of a fund's surplus rule (M37) and a
/// benefaction (M47), which name the kinds they build.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Starter {
    /// A command.
    Command,
    /// A feature the scenario marks as planned, with its builder.
    Planned,
    /// The private building rule (M65), for a building type that holders build to let.
    Private,
    /// The private building rule (M65), for a building type that a household builds to live in
    /// whole.
    OwnHome,
}

impl Starter {
    /// The starter's name, as the ruleset writes it.
    fn name(self) -> &'static str {
        match self {
            Self::Command => "command",
            Self::Planned => "planned",
            Self::Private => "private",
            Self::OwnHome => "own-home",
        }
    }
}

/// Checks who keeps a kind of work, its sources of labour and goods, and who starts it.
pub(super) fn check_keeping(work: &WorkKind, sections: &Sections<'_>) -> Result<(), FieldError> {
    check_keeper(work, sections).map_err(|error| error.within("keeper"))?;
    check_labour_sources(work, sections)?;
    check_goods_sources(work, sections)?;
    for (at, starter) in work.started_by.iter().enumerate() {
        let field = format!("started_by[{at}]");
        if work.started_by[..at].contains(starter) {
            return Err(FieldError::new(
                field,
                format!("`{}` is given twice", starter.name()),
            ));
        }
        if matches!(starter, Starter::Private | Starter::OwnHome) && work.building().is_none() {
            return Err(FieldError::new(
                field,
                "the private building rule builds only building types",
            ));
        }
    }
    Ok(())
}

/// Checks a kind of work's keeper against the funds, levies and labour obligations it names, and
/// the form of the kind.
fn check_keeper(work: &WorkKind, sections: &Sections<'_>) -> Result<(), FieldError> {
    match &work.keeper {
        Keeper::Fund {
            actor_kind,
            fund,
            otherwise,
        } => {
            let actors = sections.actors;
            actors.fund(actor_kind, fund, "actor_kind", "fund")?;
            let Some(other) = otherwise else {
                return Ok(());
            };
            if other.actor_kind == *actor_kind {
                return Err(FieldError::new(
                    "otherwise.actor_kind",
                    format!("`{actor_kind}` is the kind of actor it stands in for"),
                ));
            }
            actors
                .fund(&other.actor_kind, &other.fund, "actor_kind", "fund")
                .map_err(|error| error.within("otherwise"))?;
            Ok(())
        }
        Keeper::Restricted { actor_kind } => {
            sections.actors.actor_kind(actor_kind, "actor_kind")?;
            if endowed(work, actor_kind, sections) {
                Ok(())
            } else {
                Err(FieldError::new(
                    "actor_kind",
                    format!(
                        "no endowment to `{actor_kind}` founds a fund restricted to works of `{}`",
                        work.id
                    ),
                ))
            }
        }
        Keeper::Toll { levy } => {
            let found = sections.levies.levy(levy, "levy")?;
            match &found.base {
                LevyBase::Event(event)
                    if matches!(
                        &event.event,
                        LevyEvent::Passage { point: TollPoint::Work { work: at } } if *at == work.id
                    ) =>
                {
                    Ok(())
                }
                _ => Err(FieldError::new(
                    "levy",
                    format!(
                        "`{levy}` is not a toll on goods passing works of `{}`",
                        work.id
                    ),
                )),
            }
        }
        Keeper::Levy { levy } => match &sections.levies.levy(levy, "levy")?.base {
            LevyBase::Apportioned(_) => Ok(()),
            _ => Err(FieldError::new(
                "levy",
                format!("`{levy}` is not an apportioned levy"),
            )),
        },
        Keeper::Labour { .. } if work.upkeep.is_none() => Err(FieldError::new(
            "obligation",
            "a labour keeper requires yearly upkeep",
        )),
        Keeper::Labour { obligation } => {
            let found = sections.work.labour_obligation(obligation, "obligation")?;
            match &found.use_ {
                LabourUse::Work {
                    work: used,
                    upkeep: true,
                } if *used == work.id => Ok(()),
                _ => Err(FieldError::new(
                    "obligation",
                    format!(
                        "`{obligation}` is not used on the upkeep of works of `{}`",
                        work.id
                    ),
                )),
            }
        }
        Keeper::Frontage {} if work.stands_on_parcel() => Err(FieldError::new(
            "",
            "a work on a parcel has no stretch along its holders' land",
        )),
        Keeper::Frontage {} if work.form == (WorkForm::Point {}) => Err(FieldError::new(
            "",
            "a work at a point has no stretch along its holders' land",
        )),
        Keeper::Frontage {} | Keeper::Holder {} | Keeper::None {} => Ok(()),
    }
}

/// Whether some endowment to actors of the kind `actor_kind` founds a fund restricted to works of
/// the kind `work`: one restricted for a term to such a work, or with fixed purposes that are
/// the works of the kind.
fn endowed(work: &WorkKind, actor_kind: &Id, sections: &Sections<'_>) -> bool {
    sections.levies.gifts.iter().any(|gift| {
        let restricted = match &gift.kind {
            GiftKind::Endowment {
                restriction: Restriction::Term { work: term, .. },
                ..
            } => *term == work.id,
            GiftKind::Endowment {
                restriction: Restriction::Fixed {},
                purpose: EndowmentPurpose::Works { work: purpose },
                ..
            } => *purpose == work.id,
            _ => false,
        };
        let received = match &gift.recipient {
            GiftRecipient::Body { actor_kind: to, .. } => to == actor_kind,
            GiftRecipient::Shares { shares } => {
                shares.iter().any(|share| share.actor_kind == *actor_kind)
            }
            GiftRecipient::Classes { .. } | GiftRecipient::Outside {} => false,
        };
        restricted && received
    })
}

/// Checks that terms of a levy or remittance, `name`, take something in kind: they are not stated
/// in money.
fn in_kind(terms: &ObligationTerms, name: &Id) -> Result<(), FieldError> {
    if terms.denomination == (Denomination::Money {}) {
        return Err(FieldError::new(
            "",
            format!("`{name}` is stated in money, not taken in kind"),
        ));
    }
    Ok(())
}

/// Checks a kind of work's sources of labour: some if the kind needs labour and none if it does
/// not, none given twice, and each one that can supply it.
fn check_labour_sources(work: &WorkKind, sections: &Sections<'_>) -> Result<(), FieldError> {
    let sources = &work.labour_sources;
    let needed = work.labour().next().is_some();
    if needed && sources.is_empty() {
        return Err(FieldError::new(
            "labour_sources",
            "the works need labour, but it gives no source of it",
        ));
    }
    if !needed && !sources.is_empty() {
        return Err(FieldError::new(
            "labour_sources",
            "the works need no labour",
        ));
    }
    for (at, source) in sources.iter().enumerate() {
        let field = format!("labour_sources[{at}]");
        if sources[..at].contains(source) {
            return Err(FieldError::new(field, "the source is given twice"));
        }
        let within = |error: FieldError| error.within(&field);
        match source {
            LabourSupply::Institution {} => {
                let keeps = work.keeper.actor_kinds().any(|actor_kind| {
                    sections
                        .work
                        .institutional_households
                        .iter()
                        .any(|kind| kind.keeper.as_ref() == Some(actor_kind))
                });
                if !keeps {
                    return Err(FieldError::new(
                        field,
                        "the keeper is not an actor that keeps an institutional household",
                    ));
                }
            }
            LabourSupply::Owed {} => {
                let owed = sections.work.labour_obligations.iter().any(|obligation| {
                    matches!(&obligation.use_, LabourUse::Work { work: used, .. } if *used == work.id)
                });
                if !owed {
                    return Err(FieldError::new(
                        field,
                        format!("no labour obligation is used on works of `{}`", work.id),
                    ));
                }
            }
            LabourSupply::Hire {} => {
                if let Some(input) = work.labour().find(|input| {
                    !sections.work.terms_of_hire.iter().any(|term| {
                        term.occupation == input.occupation
                            && matches!(term.period, Period::Day {} | Period::Piece {})
                    })
                }) {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "no term of hire hires `{}` by the day or the piece",
                            input.occupation
                        ),
                    ));
                }
            }
            LabourSupply::Contract { establishment_kind } => {
                sections
                    .work
                    .establishment_kind(establishment_kind, "establishment_kind")
                    .map_err(within)?;
            }
            LabourSupply::Hungry { when } => {
                when.check(sections.terms.switches)
                    .map_err(|error| within(error.within("when")))?;
            }
        }
    }
    Ok(())
}

/// Checks a kind of work's sources of goods: some if the kind takes goods and none if it does
/// not, none given twice, and each declared, a compulsory purchase being of a good it takes.
fn check_goods_sources(work: &WorkKind, sections: &Sections<'_>) -> Result<(), FieldError> {
    let sources = &work.goods_sources;
    let needed = work.goods().next().is_some();
    if needed && sources.is_empty() {
        return Err(FieldError::new(
            "goods_sources",
            "the works take goods, but it gives no source of them",
        ));
    }
    if !needed && !sources.is_empty() {
        return Err(FieldError::new("goods_sources", "the works take no goods"));
    }
    for (at, source) in sources.iter().enumerate() {
        let field = format!("goods_sources[{at}]");
        if sources[..at].contains(source) {
            return Err(FieldError::new(field, "the source is given twice"));
        }
        let within = |error: FieldError| error.within(&field);
        match source {
            GoodsSupply::Stock {} => {
                if !matches!(
                    work.keeper,
                    Keeper::Fund { .. } | Keeper::Restricted { .. } | Keeper::Holder {}
                ) {
                    return Err(FieldError::new(
                        field,
                        "the keeper is not a fund or a holder, so it has no stock",
                    ));
                }
            }
            GoodsSupply::Purchase {} => {}
            GoodsSupply::Compulsion { compulsion } => {
                let found = sections
                    .levies
                    .compulsions
                    .get(compulsion.as_str())
                    .ok_or_else(|| {
                        within(FieldError::new(
                            "compulsion",
                            format!("there is no compulsory purchase `{compulsion}`"),
                        ))
                    })?;
                if found.direction != CompulsionDirection::Purchase {
                    return Err(within(FieldError::new(
                        "compulsion",
                        format!("`{compulsion}` is a compulsory sale, not a purchase"),
                    )));
                }
                if !work.goods().any(|input| input.good == found.good) {
                    return Err(within(FieldError::new(
                        "compulsion",
                        format!(
                            "the works take no `{}`, which `{compulsion}` buys",
                            found.good
                        ),
                    )));
                }
            }
            GoodsSupply::Levy { levy } => {
                let found = sections.levies.levy(levy, "levy").map_err(within)?;
                in_kind(&found.terms, levy).map_err(|error| within(error.within("levy")))?;
            }
            GoodsSupply::Remittance { remittance } => {
                let found = sections
                    .levies
                    .remittance(remittance, "remittance")
                    .map_err(within)?;
                in_kind(&found.terms, remittance)
                    .map_err(|error| within(error.within("remittance")))?;
                if found.in_labour() {
                    return Err(within(FieldError::new(
                        "remittance",
                        format!("`{remittance}` is owed wholly in days of labour"),
                    )));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
