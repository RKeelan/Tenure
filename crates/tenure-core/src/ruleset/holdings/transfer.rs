//! The transfer of a holding (mechanism M40): the conditions on a sale under a tenure, first
//! refusal, the sale of empty property, and the grants of holdings. `docs/specs/ruleset.md`
//! specifies the encoding.
//!
//! Who may buy a holding is who may hold under its tenure, and whether it is sold in parts is
//! the tenure's right to divide, so neither is stated here. Other sellers, and buyers, are the
//! steps of recourse and the rungs of ladders of wants and funds' surplus rules that sell and
//! buy.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{HolderKind, HoldingsSection, ObjectKind, PriceRule, Superior, Tenure, may_be_granted};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::actors::ActorsSection;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::at_least_one;
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::ordered::covers;
use crate::ruleset::production::ProductionSection;
use crate::ruleset::society::{Access, SocietySection};
use crate::ruleset::switch::{Switched, Switches, at_most};

/// The conditions on a sale of a holding under a tenure, at least one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Sale {
    /// The superior's consent to a sale. Absent, a sale needs none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consent: Option<SaleConsent>,
    /// Whether an actor that buys needs a licence from its overlord, which may depend on a
    /// switch. Absent, it needs none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub licence: Option<Switched<bool>>,
}

/// The superior's consent to a sale of a holding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SaleConsent {
    /// The share of sales it refuses, in thousandths, from 1 to 999.
    pub refused: Number<u32>,
}

/// Those who have first refusal of a holding for sale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Refusal {
    /// The seller's kin.
    Kin,
    /// The holders of the holdings that adjoin it.
    Neighbours,
}

/// The owners who offer empty property for sale: vacant lots, ruins and empty buildings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EmptyProperty {
    /// The months for which a building has stood empty before its owner may offer it, at least 1.
    /// The owner of a vacant lot or a ruin may offer it at once.
    pub months: Number<u32>,
    /// The share of those owners who offer their property each month, in thousandths, from 1 to
    /// 1000.
    pub share: Number<u32>,
}

/// A grant (M40): a holding of land that passes without price from an actor's land in hand, or
/// from land an act has made, to a household.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Grant {
    /// The grant's identifier.
    pub id: Id,
    /// The kind of actor (M35) that grants it.
    pub actor: Id,
    /// The kind of land (M14) granted.
    pub land: Id,
    /// The area granted, in square metres, at least 1, for a grant other than of land made,
    /// which is of the area made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<Number<u32>>,
    /// The tenure (M38) under which the grantee holds it: a tenure of land open to households,
    /// held of no one, of any holder or of the kind of actor that grants it.
    pub tenure: Id,
    /// When the grant is made. Absent, the grant is named by a transition, the exit of a kind
    /// of institutional household or a campaign's returns, and is made on that occasion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occasion: Option<Occasion>,
}

impl Declared for Grant {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// When a grant is made, other than with whatever names it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Occasion {
    /// At the foundation of a settlement (M53) by an actor of the kind.
    Foundation {
        /// The statuses (M25) of which the head of a settler household holds one, each given
        /// once. Absent, every settler household.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        statuses: Vec<Id>,
    },
    /// To the holder of an office (M36) of the kind of actor.
    Office {
        /// The office.
        office: Id,
    },
    /// To whoever made the land.
    Made {},
}

impl Occasion {
    /// When the grant is made, as a message says it.
    fn describe(&self) -> &'static str {
        match self {
            Self::Foundation { .. } => "at a foundation",
            Self::Office { .. } => "with an office",
            Self::Made {} => "to whoever made the land",
        }
    }
}

/// Checks the conditions on a sale under the tenure `tenure`.
pub(super) fn check_sale(
    tenure: &Tenure,
    sale: &Sale,
    switches: &Switches,
    actors: &ActorsSection,
) -> Result<(), FieldError> {
    if !may_be_granted(
        tenure
            .rights
            .as_ref()
            .and_then(|rights| rights.sell.as_ref()),
    ) {
        return Err(FieldError::new(
            "",
            "the holders may never sell, so no sale is made on these conditions",
        ));
    }
    if *sale == Sale::default() {
        return Err(FieldError::new("", "it gives no condition"));
    }
    if let Some(consent) = &sale.consent {
        if !tenure.has_superior() {
            return Err(FieldError::new(
                "consent",
                "the tenure is held of no one, so there is no superior to consent",
            ));
        }
        if let Some(body) = super::superior_kinds(&tenure.superior).find(|kind| {
            actors
                .actors
                .get(kind.as_str())
                .and_then(|kind| kind.rules.as_ref())
                .and_then(|rules| rules.entry.as_ref())
                .is_some_and(|entry| entry.consent.is_some())
        }) {
            return Err(FieldError::new(
                "consent",
                format!(
                    "the tenure is held of `{body}`, whose rules give the consent it gives to a \
                     transfer"
                ),
            ));
        }
        let within = |error: FieldError| error.within("consent.refused");
        at_least_one(&consent.refused, "a share refused").map_err(within)?;
        at_most(&consent.refused, 999, "a share refused").map_err(within)?;
    }
    if let Some(licence) = &sale.licence {
        if !tenure.holders.is_empty()
            && !tenure
                .holders
                .iter()
                .any(|holder| matches!(holder, HolderKind::Actor { .. }))
        {
            return Err(FieldError::new(
                "licence",
                "actors may not hold under the tenure, so none buys a holding under it",
            ));
        }
        licence
            .check(switches, |_| Ok(()))
            .map_err(|error| error.within("licence"))?;
        if !may_be_granted(Some(licence)) {
            return Err(FieldError::new(
                "licence",
                "it is false under every value, so a licence is never needed",
            ));
        }
    }
    Ok(())
}

/// Checks first refusal against the tenures `holdings` declares.
pub(super) fn check_refusal(
    refusal: &[Refusal],
    holdings: &HoldingsSection,
) -> Result<(), FieldError> {
    if refusal.is_empty() {
        return Err(FieldError::new("", "it names no one"));
    }
    for (at, refuser) in refusal.iter().enumerate() {
        if refusal[..at].contains(refuser) {
            return Err(FieldError::new(format!("[{at}]"), "it is given twice"));
        }
    }
    if !holdings.tenures.iter().any(|tenure| {
        may_be_granted(
            tenure
                .rights
                .as_ref()
                .and_then(|rights| rights.sell.as_ref()),
        )
    }) {
        return Err(FieldError::new(
            "",
            "no tenure's holders may sell, so no holding is offered to anyone first",
        ));
    }
    Ok(())
}

impl HoldingsSection {
    /// Whether vacant lots, ruins and empty buildings have a price: by their area, since a
    /// property without tenants returns nothing for a number of years' purchase to multiply.
    pub(in crate::ruleset) fn prices_empty_property(&self) -> bool {
        matches!(self.price, Some(PriceRule::Area { .. }))
    }

    /// Whether the holders under some tenure of parcels or dwellings may sell under some value
    /// of a switch.
    pub(in crate::ruleset) fn sells_property(&self) -> bool {
        self.tenures.iter().any(|tenure| {
            (tenure.holds(ObjectKind::Parcel) || tenure.holds(ObjectKind::Dwelling))
                && may_be_granted(
                    tenure
                        .rights
                        .as_ref()
                        .and_then(|rights| rights.sell.as_ref()),
                )
        })
    }
}

/// Checks the sale of empty property against the tenures and price rule `holdings` declares.
pub(super) fn check_empty_property(
    empty: &EmptyProperty,
    holdings: &HoldingsSection,
) -> Result<(), FieldError> {
    at_least_one(&empty.months, "a number of months").map_err(|error| error.within("months"))?;
    at_least_one(&empty.share, "a share")
        .and_then(|()| at_most(&empty.share, 1000, "a share"))
        .map_err(|error| error.within("share"))?;
    if !holdings.prices_empty_property() {
        return Err(FieldError::new(
            "",
            "the price rule is not by area, so empty property has no price",
        ));
    }
    if !holdings.sells_property() {
        return Err(FieldError::new(
            "",
            "no tenure's holders may sell a parcel or a dwelling, so no owner offers one",
        ));
    }
    Ok(())
}

/// The sections a grant is checked against.
pub(super) struct GrantSections<'a> {
    pub(super) holdings: &'a HoldingsSection,
    pub(super) production: &'a ProductionSection,
    pub(super) society: &'a SocietySection,
    pub(super) actors: &'a ActorsSection,
}

impl Grant {
    /// Checks the grant, the one at `at` among the section's grants.
    pub(super) fn check(&self, at: usize, sections: &GrantSections<'_>) -> Result<(), FieldError> {
        sections.actors.actor_kind(&self.actor, "actor")?;
        sections.production.land_kind(&self.land, "land")?;
        let made = self.occasion == Some(Occasion::Made {});
        match &self.area {
            Some(_) if made => {
                return Err(FieldError::new(
                    "area",
                    "the grant is of the land made, whose area is what was made",
                ));
            }
            Some(area) => at_least_one(area, "an area").map_err(|error| error.within("area"))?,
            None if made => {}
            None => {
                return Err(FieldError::new(
                    "area",
                    "a grant other than of land made gives its area",
                ));
            }
        }
        let tenure = sections.holdings.tenure(&self.tenure, "tenure")?;
        self.check_tenure(tenure)?;
        match &self.occasion {
            Some(Occasion::Foundation { statuses }) => self
                .check_foundation(statuses, tenure, at, sections)
                .map_err(|error| error.within("occasion")),
            Some(Occasion::Office { office }) => {
                let (kind, _) = sections.actors.office(office, "occasion.office")?;
                if kind.id != self.actor {
                    return Err(FieldError::new(
                        "occasion.office",
                        format!(
                            "`{office}` is an office of `{}`, not of `{}`, which grants the land",
                            kind.id, self.actor
                        ),
                    ));
                }
                let held = sections.society.statuses.iter().any(|status| {
                    status.holds_property
                        && office_open_to(office, status.offices.as_ref())
                        && tenure.admits_status(&status.id, sections.society)
                });
                if held {
                    Ok(())
                } else {
                    Err(FieldError::new(
                        "occasion.office",
                        format!(
                            "no status that holds property is open both to `{office}` and under \
                             `{}`, so no holder of the office can hold the land",
                            self.tenure
                        ),
                    ))
                }
            }
            Some(Occasion::Made {}) => {
                let made = sections
                    .production
                    .land_use
                    .as_ref()
                    .is_some_and(|land_use| {
                        land_use
                            .conversions
                            .iter()
                            .any(|conversion| conversion.to == self.land)
                    });
                if made {
                    Ok(())
                } else {
                    Err(FieldError::new(
                        "occasion",
                        format!(
                            "no conversion of land makes `{}`, so no one makes land of the kind",
                            self.land
                        ),
                    ))
                }
            }
            None => Ok(()),
        }
    }

    /// Checks the tenure under which the grantee holds the land.
    fn check_tenure(&self, tenure: &Tenure) -> Result<(), FieldError> {
        let refused = if !tenure.holds(ObjectKind::Land) {
            format!(
                "`{}` is not a tenure of land, so no land is granted under it",
                self.tenure
            )
        } else if !tenure.admits_households() {
            format!(
                "households may not hold under `{}`, so no one granted the land holds it",
                self.tenure
            )
        } else if !matches!(tenure.superior, Superior::NoOne {})
            && !tenure.held_of_any_or(&self.actor)
        {
            format!(
                "`{}` is held of another than `{}`, which grants the land from its own",
                self.tenure, self.actor
            )
        } else {
            return Ok(());
        };
        Err(FieldError::new("tenure", refused))
    }

    /// Checks the statuses of the settlers granted land at a foundation, and that no earlier
    /// grant at a foundation by the same kind of actor applies wherever this one does.
    fn check_foundation(
        &self,
        statuses: &[Id],
        tenure: &Tenure,
        at: usize,
        sections: &GrantSections<'_>,
    ) -> Result<(), FieldError> {
        check_unique(statuses, "statuses")?;
        for (index, id) in statuses.iter().enumerate() {
            let field = format!("statuses[{index}]");
            let status = sections.society.status(id, &field)?;
            if !status.holds_property {
                return Err(FieldError::new(
                    field,
                    format!("the holders of `{id}` do not hold property"),
                ));
            }
            if !tenure.admits_status(id, sections.society) {
                return Err(FieldError::new(
                    field,
                    format!(
                        "`{}` is not open to `{id}`, so a settler who holds it cannot hold the land",
                        self.tenure
                    ),
                ));
            }
        }
        // A grant to every settler household is held by any settler whose status holds property.
        if statuses.is_empty()
            && let Some(status) = sections.society.statuses.iter().find(|status| {
                status.holds_property && !tenure.admits_status(&status.id, sections.society)
            })
        {
            return Err(FieldError::new(
                "",
                format!(
                    "the grant is to every settler household, and `{}` is not open to `{}`, \
                     which holds property, so a settler who holds it cannot hold the land",
                    self.tenure, status.id
                ),
            ));
        }
        let earlier =
            sections
                .holdings
                .grants
                .iter()
                .take(at)
                .find(|earlier| match &earlier.occasion {
                    Some(Occasion::Foundation { statuses: before }) => {
                        earlier.actor == self.actor && covers(before, statuses)
                    }
                    _ => false,
                });
        if let Some(earlier) = earlier {
            return Err(FieldError::new(
                "",
                format!(
                    "`{}` applies wherever this grant does, and a settler takes the first grant \
                     of `{}` that applies",
                    earlier.id, self.actor
                ),
            ));
        }
        Ok(())
    }
}

/// Whether the office `office` is open to a status whose offices are `offices`: all are, or it
/// is among those open, or not among those closed.
fn office_open_to(office: &Id, offices: Option<&Access>) -> bool {
    match offices {
        None => true,
        Some(Access::Open(open)) => open.contains(office),
        Some(Access::Closed(closed)) => !closed.contains(office),
    }
}

impl HoldingsSection {
    /// The declared grant `id`, named in the field `field` by what gives it on its own occasion,
    /// with its tenure.
    pub(in crate::ruleset) fn named_grant(
        &self,
        id: &Id,
        field: &str,
    ) -> Result<(&Grant, &Tenure), FieldError> {
        let grant = self
            .grants
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no grant `{id}`")))?;
        if let Some(occasion) = &grant.occasion {
            return Err(FieldError::new(
                field,
                format!(
                    "`{id}` is made {}, so it is not made on this occasion",
                    occasion.describe()
                ),
            ));
        }
        Ok((grant, self.tenure(&grant.tenure, field)?))
    }
}

#[cfg(test)]
mod tests;
